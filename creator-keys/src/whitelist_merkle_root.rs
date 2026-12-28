//! Key whitelist Merkle root updates gated by admin signatures (#1512).
//!
//! A key's early-access whitelist can be committed to as a single 32-byte
//! Merkle root instead of one persistent entry per wallet. Rotating that root
//! changes who may buy during the whitelist window, so it is a privileged
//! action: the call needs `threshold` distinct signatures from the key
//! creator's multisig admins, falling back to the creator alone when no admins
//! are configured (see [`CreatorKeysContract::set_multisig_admins`]).
//!
//! Every successful rotation copies the outgoing root into
//! [`WhitelistRootKey::History`] together with the ledger that replaced it, so
//! traders can prove which commitment was live at a given ledger. Leaves are
//! [`whitelist_leaf`] hashes, `sha256(xdr(key_id) || xdr(wallet))`, and proofs
//! use the same sorted-pair SHA-256 walk as the airdrop flow, so a client can
//! build the tree off-chain and prove membership with
//! [`CreatorKeysContract::verify_whitelist_merkle_proof`].

use soroban_sdk::{contracterror, contracttype, xdr::ToXdr, Address, BytesN, Env, Vec};

use crate::issue_primitives::verify_merkle_proof;
use crate::{
    constants, extend_key_ttl_to_full_window, read_registered_creator_profile, ContractError,
    MultisigAdmins, WhitelistRootKey,
};

/// Lower bound on the number of admin signatures a root update may carry.
pub const MIN_WHITELIST_SIGNERS: u32 = 1;

/// Upper bound on the number of admin signatures a root update may carry.
///
/// The creator's multisig admin list is capped at three addresses, so this is
/// generous headroom rather than a reachable limit; it keeps a single call's
/// authorization footprint bounded.
pub const MAX_WHITELIST_SIGNERS: u32 = 10;

/// How many superseded roots are kept per key.
///
/// History is bounded so a key cannot grow its footprint without limit; once
/// the window is full the oldest entry is dropped.
pub const MAX_ROOT_HISTORY: u32 = 16;

/// Errors raised by [`CreatorKeysContract::update_whitelist_root`],
/// [`CreatorKeysContract::set_whitelist_admin_threshold`] and
/// [`CreatorKeysContract::verify_whitelist_merkle_proof`].
///
/// Kept separate from [`ContractError`] because that enum is already at the
/// Soroban 50-variant cap.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum WhitelistRootError {
    /// One of `admin_signatures` is neither the key creator nor a configured
    /// multisig admin of that key.
    UnauthorizedSigner = 1,
    /// `admin_signatures` lists the same address more than once.
    DuplicateSigner = 2,
    /// Fewer distinct signatures than the key's required threshold.
    InsufficientSignatures = 3,
    /// The proposed root is all zeros and cannot commit to any whitelist entry.
    EmptyRoot = 4,
    /// The threshold is zero or larger than the key's signer set.
    InvalidThreshold = 5,
    /// More signatures than [`MAX_WHITELIST_SIGNERS`] were supplied.
    TooManySignatures = 6,
    /// The key is not registered.
    NotRegistered = 7,
}

/// The whitelist commitment currently in force for a key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WhitelistRootRecord {
    /// Root of the key's whitelist Merkle tree.
    pub root: BytesN<32>,
    /// Ledger sequence of the update that installed `root`.
    pub updated_ledger: u32,
    /// Monotonic version, bumped on every successful root update.
    pub version: u32,
    /// Distinct admin signatures that were required for this update.
    pub threshold: u32,
    /// Size of the signer set the update was validated against.
    pub signer_count: u32,
}

/// A superseded whitelist root, kept so past commitments stay auditable.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WhitelistRootHistoryEntry {
    /// The root that was in force before the replacement.
    pub root: BytesN<32>,
    /// Ledger sequence of the update that replaced it.
    pub replaced_at_ledger: u32,
    /// Version the superseded root carried.
    pub version: u32,
}

/// `#1512`: leaf hash for a whitelisted wallet,
/// `sha256(xdr(key_id) || xdr(wallet))`.
///
/// Both inputs are XDR encoded, so the concatenation is unambiguous and a
/// wallet cannot be replayed against a different key.
pub fn whitelist_leaf(env: &Env, key_id: &Address, wallet: &Address) -> BytesN<32> {
    let mut data = key_id.clone().to_xdr(env);
    data.append(&wallet.clone().to_xdr(env));
    env.crypto().sha256(&data).to_bytes()
}

/// Returns the signer set for a key's whitelist root: the creator's configured
/// multisig admins, or the creator alone when none are configured.
pub fn admin_signers(env: &Env, key_id: &Address, creator: &Address) -> Vec<Address> {
    match env
        .storage()
        .persistent()
        .get::<_, MultisigAdmins>(&constants::storage::multisig_admins(key_id))
    {
        Some(config) if !config.admins.is_empty() => config.admins,
        _ => Vec::from_array(env, [creator.clone()]),
    }
}

/// Number of distinct admin signatures a root update for `key_id` must carry.
///
/// Defaults to the full signer set (all-of-N) until the creator stores a lower
/// threshold with [`CreatorKeysContract::set_whitelist_admin_threshold`].
pub fn required_threshold(env: &Env, key_id: &Address, signer_count: u32) -> u32 {
    env.storage()
        .persistent()
        .get(&WhitelistRootKey::Threshold(key_id.clone()))
        .unwrap_or(signer_count)
}

/// Checks that `signatures` are distinct, all belong to `signers`, and that
/// each one authorized the current call. Returns the number of distinct
/// signers.
pub fn count_verified_signers(
    env: &Env,
    signatures: &Vec<Address>,
    signers: &Vec<Address>,
) -> Result<u32, WhitelistRootError> {
    if signatures.len() > MAX_WHITELIST_SIGNERS {
        return Err(WhitelistRootError::TooManySignatures);
    }
    if signatures.len() < MIN_WHITELIST_SIGNERS {
        return Err(WhitelistRootError::InsufficientSignatures);
    }

    let mut seen: Vec<Address> = Vec::new(env);
    for signer in signatures.iter() {
        if !signers.iter().any(|candidate| candidate == signer) {
            return Err(WhitelistRootError::UnauthorizedSigner);
        }
        if seen.iter().any(|previous| previous == signer) {
            return Err(WhitelistRootError::DuplicateSigner);
        }
        seen.push_back(signer.clone());
        signer.require_auth();
    }
    Ok(seen.len())
}

/// Reads the whitelist commitment currently stored for `key_id`.
pub fn read_root(env: &Env, key_id: &Address) -> Option<WhitelistRootRecord> {
    env.storage()
        .persistent()
        .get(&WhitelistRootKey::Current(key_id.clone()))
}

/// Reads the superseded roots kept for `key_id`, oldest first.
pub fn read_history(env: &Env, key_id: &Address) -> Vec<WhitelistRootHistoryEntry> {
    env.storage()
        .persistent()
        .get(&WhitelistRootKey::History(key_id.clone()))
        .unwrap_or_else(|| Vec::new(env))
}

/// Appends `entry` to `key_id`'s history, dropping the oldest entry once
/// [`MAX_ROOT_HISTORY`] is reached.
fn push_history(env: &Env, key_id: &Address, entry: WhitelistRootHistoryEntry) {
    let key = WhitelistRootKey::History(key_id.clone());
    let mut history = read_history(env, key_id);
    if history.len() >= MAX_ROOT_HISTORY {
        history.remove(0);
    }
    history.push_back(entry);
    env.storage().persistent().set(&key, &history);
    extend_key_ttl_to_full_window(env, &key);
}

/// Validates and stores a new whitelist root for `key_id`, returning the stored
/// commitment with its bumped version.
///
/// The outgoing root, if any, is moved into
/// [`WhitelistRootKey::History`] before the new one is written.
pub fn update_root(
    env: &Env,
    key_id: &Address,
    new_root: &BytesN<32>,
    admin_signatures: &Vec<Address>,
) -> Result<WhitelistRootRecord, WhitelistRootError> {
    let profile = read_registered_creator_profile(env, key_id)
        .map_err(|_: ContractError| WhitelistRootError::NotRegistered)?;
    if profile.creator != *key_id {
        return Err(WhitelistRootError::NotRegistered);
    }
    if new_root.to_array().iter().all(|byte| *byte == 0) {
        return Err(WhitelistRootError::EmptyRoot);
    }

    let signers = admin_signers(env, key_id, &profile.creator);
    let signer_count = signers.len();
    let threshold = required_threshold(env, key_id, signer_count);
    if threshold == 0 || threshold > signer_count {
        return Err(WhitelistRootError::InvalidThreshold);
    }

    let provided = count_verified_signers(env, admin_signatures, &signers)?;
    if provided < threshold {
        return Err(WhitelistRootError::InsufficientSignatures);
    }

    let ledger = env.ledger().sequence();
    let version = match read_root(env, key_id) {
        Some(current) => {
            push_history(
                env,
                key_id,
                WhitelistRootHistoryEntry {
                    root: current.root.clone(),
                    replaced_at_ledger: ledger,
                    version: current.version,
                },
            );
            current
                .version
                .checked_add(1)
                .ok_or(WhitelistRootError::InvalidThreshold)?
        }
        None => 1,
    };

    let stored = WhitelistRootRecord {
        root: new_root.clone(),
        updated_ledger: ledger,
        version,
        threshold,
        signer_count,
    };
    let key = WhitelistRootKey::Current(key_id.clone());
    env.storage().persistent().set(&key, &stored);
    extend_key_ttl_to_full_window(env, &key);
    Ok(stored)
}

/// Validates and stores the signature threshold for `key_id`'s root updates,
/// returning the size of the signer set it was validated against.
pub fn write_threshold(
    env: &Env,
    key_id: &Address,
    threshold: u32,
) -> Result<u32, WhitelistRootError> {
    let profile = read_registered_creator_profile(env, key_id)
        .map_err(|_: ContractError| WhitelistRootError::NotRegistered)?;
    if profile.creator != *key_id {
        return Err(WhitelistRootError::NotRegistered);
    }
    profile.creator.require_auth();

    let signer_count = admin_signers(env, key_id, &profile.creator).len();
    if threshold == 0 || threshold > signer_count {
        return Err(WhitelistRootError::InvalidThreshold);
    }

    let key = WhitelistRootKey::Threshold(key_id.clone());
    env.storage().persistent().set(&key, &threshold);
    extend_key_ttl_to_full_window(env, &key);
    Ok(signer_count)
}

/// Returns whether `proof` shows `wallet` is in the whitelist committed to by
/// `key_id`'s stored root. Returns `false` when no root has been published, so
/// a stale whitelist cannot be proven against an empty tree.
pub fn verify_proof(
    env: &Env,
    key_id: &Address,
    wallet: &Address,
    proof: &Vec<BytesN<32>>,
) -> bool {
    match read_root(env, key_id) {
        Some(stored) => verify_merkle_proof(
            env,
            &stored.root,
            whitelist_leaf(env, key_id, wallet),
            proof,
        ),
        None => false,
    }
}
