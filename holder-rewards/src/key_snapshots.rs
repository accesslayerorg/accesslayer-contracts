//! Key-holder balance snapshots with Merkle balance commitments (issue #1507).
//!
//! A snapshot commits to the non-zero liquid key balances of a creator's key
//! (`key_id`) at a historical ledger `ledger_seq` using a SHA-256 double-hashed
//! Merkle tree. Only the root and aggregate metadata are stored on-chain; proof
//! verification is stateless with respect to individual holder balances.
//!
//! # Merkle specification (off-chain reproduction)
//!
//! * Domain separator: `SNAPSHOT_DOMAIN` = `b"accesslayer.holder_snapshot.v1"`.
//! * Double hash: `dsha256(x) = SHA256(SHA256(x))`.
//! * Wallet encoding: `wallet_xdr = XDR(ScAddress(wallet))` (canonical Soroban
//!   address XDR, as produced by `Address::to_xdr`).
//! * Leaf encoding (tag `0x00`):
//!   `leaf = dsha256(DOMAIN || 0x00 || u32_be(len(wallet_xdr)) || wallet_xdr || u32_be(balance))`.
//! * Included leaves: every wallet in `get_holder_registry(key_id)` whose
//!   checkpointed liquid balance at `ledger_seq` is strictly greater than zero.
//!   Wallets with zero balance at `ledger_seq` (including wallets that acquired
//!   keys only after `ledger_seq`) are excluded from the tree and `holder_count`.
//! * Leaf sort order: ascending by `wallet_xdr` (unsigned byte-lexicographic),
//!   tie-broken by `balance` ascending. Registry wallets are unique, so the
//!   leaf order is deterministic and independent of registry insertion order.
//! * Internal node encoding (tag `0x01`): children are ordered ascending by
//!   their 32-byte hash (`min || max`, commutative order so sibling-only proofs
//!   need no position bits):
//!   `node = dsha256(DOMAIN || 0x01 || min_child || max_child)`.
//! * Odd node count per level: the unpaired last node is carried up unchanged to
//!   the next level (it is never duplicated or re-hashed).
//! * Root for `N` non-zero leaves:
//!   - `N == 0`: `dsha256(DOMAIN || 0x02)` (`total_supply == 0`).
//!   - `N == 1`: the single leaf hash itself (empty proof).
//!   - `N > 1`: root produced by pairing adjacent nodes level by level.
//!
//! # Historical balance semantics
//!
//! Balances are read exclusively through creator-keys `balance_at`, which reads
//! ledger-indexed balance checkpoints and never substitutes live balances.
//! `ledger_seq` may be any ledger at or before the current ledger. Ledgers before
//! a holder's first retained checkpoint (pre-upgrade history before checkpointing
//! existed or was recorded for an operation, or history compacted away) read as
//! `0` per `balance_at` semantics.

use crate::{
    events, read_admin, read_creator_keys, refresh_instance, refresh_persistent, ContractError,
    CreatorKeysReader, DataKey, HolderRewardsContract, HolderRewardsContractArgs,
    HolderRewardsContractClient,
};
use common::guard::ReentrancyGuard;
use soroban_sdk::{contractimpl, contracttype, xdr::ToXdr, Address, Bytes, BytesN, Env, Vec};

/// Maximum number of non-zero holder balances committed per key-holder snapshot.
///
/// Bounded so tree construction (sorting plus hashing at most 100 leaves) and
/// registry iteration complete comfortably within a single Soroban transaction
/// CPU budget. Exceeding the cap returns an error rather than silently dropping
/// holders from the committed tree.
pub const MAX_SNAPSHOT_HOLDERS: u32 = 100;

/// Domain separator for leaf, node, and empty-root preimages.
pub const SNAPSHOT_DOMAIN: &[u8] = b"accesslayer.holder_snapshot.v1";

const LEAF_TAG: u8 = 0x00;
const NODE_TAG: u8 = 0x01;
const EMPTY_TAG: u8 = 0x02;

/// Stored record of a key-holder balance snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyHolderSnapshot {
    pub snapshot_id: u64,
    pub key_id: Address,
    /// Ledger sequence whose checkpointed balances are committed.
    pub ledger_seq: u32,
    /// Double-SHA-256 Merkle root over sorted non-zero `(wallet, balance)` leaves.
    pub merkle_root: BytesN<32>,
    /// Number of non-zero balance leaves in the tree.
    pub holder_count: u32,
    /// Sum of non-zero balances committed into the tree at `ledger_seq`.
    pub total_supply: u32,
}

/// Public metadata returned by `get_snapshot` for verifying holder balances.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeySnapshotMetadata {
    /// Merkle root against which `verify_balance` checks inclusion proofs.
    pub merkle_root: BytesN<32>,
    /// Number of holders with a non-zero balance at the snapshot ledger.
    pub holder_count: u32,
    /// Sum of non-zero holder balances at the snapshot ledger.
    pub total_supply_at_snapshot: u32,
}

fn double_sha256(env: &Env, data: &Bytes) -> BytesN<32> {
    let first = Bytes::from_array(env, &env.crypto().sha256(data).to_array());
    env.crypto().sha256(&first).to_bytes()
}

fn leaf_hash_from_xdr(env: &Env, wallet_xdr: &Bytes, balance: u32) -> BytesN<32> {
    let mut preimage = Bytes::new(env);
    preimage.extend_from_slice(SNAPSHOT_DOMAIN);
    preimage.extend_from_array(&[LEAF_TAG]);
    preimage.extend_from_array(&wallet_xdr.len().to_be_bytes());
    preimage.append(wallet_xdr);
    preimage.extend_from_array(&balance.to_be_bytes());
    double_sha256(env, &preimage)
}

fn hash_pair(env: &Env, a: &BytesN<32>, b: &BytesN<32>) -> BytesN<32> {
    let (left, right) = if a <= b { (a, b) } else { (b, a) };
    let mut preimage = Bytes::new(env);
    preimage.extend_from_slice(SNAPSHOT_DOMAIN);
    preimage.extend_from_array(&[NODE_TAG]);
    preimage.extend_from_array(&left.to_array());
    preimage.extend_from_array(&right.to_array());
    double_sha256(env, &preimage)
}

fn empty_root(env: &Env) -> BytesN<32> {
    let mut preimage = Bytes::new(env);
    preimage.extend_from_slice(SNAPSHOT_DOMAIN);
    preimage.extend_from_array(&[EMPTY_TAG]);
    double_sha256(env, &preimage)
}

fn merkle_root_from_leaves(env: &Env, leaves: &Vec<BytesN<32>>) -> BytesN<32> {
    if leaves.is_empty() {
        return empty_root(env);
    }
    let mut level = leaves.clone();
    while level.len() > 1 {
        let mut next: Vec<BytesN<32>> = Vec::new(env);
        let len = level.len();
        let mut i = 0u32;
        while i < len {
            if i + 1 < len {
                if let (Some(left), Some(right)) = (level.get(i), level.get(i + 1)) {
                    next.push_back(hash_pair(env, &left, &right));
                }
                i += 2;
            } else {
                if let Some(last) = level.get(i) {
                    next.push_back(last);
                }
                i += 1;
            }
        }
        level = next;
    }
    level.get(0).unwrap_or_else(|| empty_root(env))
}

/// Sorts parallel `(wallet_xdr, balance)` vectors ascending by `wallet_xdr`,
/// tie-breaking by `balance` (insertion sort; `wallet_xdrs.len()` is bounded).
fn sort_leaves(wallet_xdrs: &mut Vec<Bytes>, balances: &mut Vec<u32>) {
    let len = wallet_xdrs.len();
    let mut i = 1u32;
    while i < len {
        if let (Some(key_xdr), Some(key_bal)) = (wallet_xdrs.get(i), balances.get(i)) {
            let mut j = i;
            while j > 0 {
                if let (Some(prev_xdr), Some(prev_bal)) =
                    (wallet_xdrs.get(j - 1), balances.get(j - 1))
                {
                    let in_order = if prev_xdr < key_xdr {
                        true
                    } else if prev_xdr == key_xdr {
                        prev_bal <= key_bal
                    } else {
                        false
                    };
                    if in_order {
                        break;
                    }
                    wallet_xdrs.set(j, prev_xdr);
                    balances.set(j, prev_bal);
                    j -= 1;
                } else {
                    break;
                }
            }
            wallet_xdrs.set(j, key_xdr);
            balances.set(j, key_bal);
        }
        i += 1;
    }
}

#[contractimpl]
impl HolderRewardsContract {
    /// Takes a balance snapshot of `key_id` at `ledger_seq` and commits a Merkle
    /// root over sorted non-zero `(wallet, balance)` leaf pairs.
    ///
    /// Balances are read from creator-keys ledger-indexed checkpoints
    /// (`balance_at`) at `ledger_seq`, never from live balances, so balances
    /// that changed between `ledger_seq` and now are still committed at their
    /// value in force at `ledger_seq` (provided checkpoints were retained).
    /// Wallets with zero balance at `ledger_seq` are excluded from the tree and
    /// from `holder_count`. An empty snapshot (`holder_count == 0`,
    /// `total_supply == 0`) stores the deterministic empty-tree root and never
    /// verifies any proof. At most [`MAX_SNAPSHOT_HOLDERS`] non-zero holders
    /// are supported per snapshot.
    ///
    /// Returns the new monotonic `snapshot_id` (starting at `1`).
    ///
    /// # Authorization
    ///
    /// - `caller` must be the key creator (`key_id`) or the protocol admin, and
    ///   must authorize this call (an authorized caller is required).
    ///
    /// # Errors
    ///
    /// - `ContractError::NotInitialized` if `init` has not been called.
    /// - `ContractError::Unauthorized` if `caller` is neither the key creator
    ///   nor the admin.
    /// - `ContractError::FutureLedger` if `ledger_seq` is after the current
    ///   ledger sequence.
    /// - `ContractError::SnapshotHolderLimitExceeded` if more than
    ///   `MAX_SNAPSHOT_HOLDERS` wallets have a non-zero balance at `ledger_seq`.
    /// - `ContractError::Overflow` if `total_supply` or the id counter overflows.
    pub fn take_snapshot(
        env: Env,
        key_id: Address,
        caller: Address,
        ledger_seq: u32,
    ) -> Result<u64, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        caller.require_auth();

        let admin = read_admin(&env).ok_or(ContractError::NotInitialized)?;
        if caller != key_id && caller != admin {
            return Err(ContractError::Unauthorized);
        }
        if ledger_seq > env.ledger().sequence() {
            return Err(ContractError::FutureLedger);
        }

        let creator_keys_addr = read_creator_keys(&env).ok_or(ContractError::NotInitialized)?;
        let reader = CreatorKeysReader::new(&env, &creator_keys_addr);
        let holders = reader.get_holder_registry(&key_id);

        let mut wallet_xdrs: Vec<Bytes> = Vec::new(&env);
        let mut balances: Vec<u32> = Vec::new(&env);
        for wallet in holders.iter() {
            let balance = reader.balance_at(&wallet, &key_id, &ledger_seq);
            if balance == 0 {
                continue;
            }
            if wallet_xdrs.len() >= MAX_SNAPSHOT_HOLDERS {
                return Err(ContractError::SnapshotHolderLimitExceeded);
            }
            wallet_xdrs.push_back(wallet.to_xdr(&env));
            balances.push_back(balance);
        }

        sort_leaves(&mut wallet_xdrs, &mut balances);

        let mut leaves: Vec<BytesN<32>> = Vec::new(&env);
        let mut total_supply: u32 = 0;
        let mut i = 0u32;
        while i < wallet_xdrs.len() {
            if let (Some(wallet_xdr), Some(balance)) = (wallet_xdrs.get(i), balances.get(i)) {
                total_supply = total_supply
                    .checked_add(balance)
                    .ok_or(ContractError::Overflow)?;
                leaves.push_back(leaf_hash_from_xdr(&env, &wallet_xdr, balance));
            }
            i += 1;
        }

        let merkle_root = merkle_root_from_leaves(&env, &leaves);
        let holder_count = leaves.len();

        let snapshot_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::NextKeySnapshotId)
            .unwrap_or(1);
        let next_id = snapshot_id.checked_add(1).ok_or(ContractError::Overflow)?;
        env.storage()
            .instance()
            .set(&DataKey::NextKeySnapshotId, &next_id);
        refresh_instance(&env);

        let record = KeyHolderSnapshot {
            snapshot_id,
            key_id: key_id.clone(),
            ledger_seq,
            merkle_root: merkle_root.clone(),
            holder_count,
            total_supply,
        };
        let storage_key = DataKey::KeyHolderSnapshot(snapshot_id);
        env.storage().persistent().set(&storage_key, &record);
        refresh_persistent(&env, &storage_key);

        env.events().publish(
            events::key_snapshot_created_topics(&key_id),
            events::KeySnapshotCreatedEvent {
                snapshot_id,
                key_id,
                ledger_seq,
                merkle_root,
                holder_count,
                total_supply,
            },
        );

        Ok(snapshot_id)
    }

    /// Returns verification metadata for key-holder snapshot `snapshot_id`:
    /// `merkle_root`, `holder_count`, and `total_supply_at_snapshot`.
    ///
    /// # Errors
    ///
    /// - `ContractError::SnapshotNotFound` if no snapshot exists with `snapshot_id`.
    pub fn get_snapshot(env: Env, snapshot_id: u64) -> Result<KeySnapshotMetadata, ContractError> {
        let key = DataKey::KeyHolderSnapshot(snapshot_id);
        let record: KeyHolderSnapshot = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::SnapshotNotFound)?;
        refresh_persistent(&env, &key);
        Ok(KeySnapshotMetadata {
            merkle_root: record.merkle_root,
            holder_count: record.holder_count,
            total_supply_at_snapshot: record.total_supply,
        })
    }

    /// Returns the full stored snapshot record for `snapshot_id` (including
    /// `key_id` and `ledger_seq`).
    ///
    /// # Errors
    ///
    /// - `ContractError::SnapshotNotFound` if no snapshot exists with `snapshot_id`.
    pub fn get_key_snapshot(
        env: Env,
        snapshot_id: u64,
    ) -> Result<KeyHolderSnapshot, ContractError> {
        let key = DataKey::KeyHolderSnapshot(snapshot_id);
        let record: KeyHolderSnapshot = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::SnapshotNotFound)?;
        refresh_persistent(&env, &key);
        Ok(record)
    }

    /// Verifies that `(wallet, balance)` is one of the committed non-zero leaf
    /// pairs in key-holder snapshot `snapshot_id` using a sibling-hash `proof`.
    ///
    /// `proof` contains sibling hashes from the leaf's level up to (but not
    /// including) the root. Each sibling is hashed with the running node via
    /// commutative double-SHA-256 pair hashing (smaller 32-byte hash first).
    ///
    /// Returns `true` for a valid proof and `false` for an invalid proof, a zero
    /// `balance` (zero-balance wallets are never leaves), an unknown
    /// `snapshot_id`, or an empty snapshot (`holder_count == 0`).
    pub fn verify_balance(
        env: Env,
        snapshot_id: u64,
        wallet: Address,
        balance: u32,
        proof: Vec<BytesN<32>>,
    ) -> bool {
        if balance == 0 {
            return false;
        }
        let key = DataKey::KeyHolderSnapshot(snapshot_id);
        let record: KeyHolderSnapshot = match env.storage().persistent().get(&key) {
            Some(record) => record,
            None => return false,
        };
        if record.holder_count == 0 {
            return false;
        }
        refresh_persistent(&env, &key);

        let wallet_xdr = wallet.to_xdr(&env);
        let mut node = leaf_hash_from_xdr(&env, &wallet_xdr, balance);
        for sibling in proof.iter() {
            node = hash_pair(&env, &node, &sibling);
        }
        node == record.merkle_root
    }
}
