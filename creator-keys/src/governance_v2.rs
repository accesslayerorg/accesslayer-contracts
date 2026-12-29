//! Hardened governance (schema v2).
//!
//! This module is an **additive** layer on top of the pre-existing timelock
//! (#768) and multisig-pause (#761) entrypoints. It never mutates the storage
//! layout or payload format of those v1 flows: all v2 state lives under new
//! [`crate::DataKey`] variants and every incompatible structure is versioned
//! explicitly.
//!
//! # Why this exists
//!
//! A v1 timelock action is identified by a sequential `u32` id and carries an
//! opaque `Bytes` payload. Nothing binds the id to the contract/network/method
//! it was created for, so a signed proposal for contract A can be replayed
//! against contract B (or another network), and a signer-set change can silently
//! reinterpret approvals already collected. v2 closes those gaps by:
//!
//! 1. Hashing a **canonical, domain-separated, length-prefixed encoding** of a
//!    fully typed action descriptor (network, target, selector, args, proposer,
//!    expiry, nonce). The 32-byte hash *is* the action id.
//! 2. Gating execution behind a **target/selector allowlist** that is itself
//!    updated through a delayed, admin-only flow.
//! 3. Snapshotting the **multisig version and threshold** on every approval; a
//!    configuration change bumps the version and makes old approvals stale.
//! 4. Giving every action an explicit [`ActionState`] with cancellations,
//!    expiries and policy denials carrying a machine-readable
//!    [`CancellationReason`].
//!
//! # Canonical encoding (golden-vector contract)
//!
//! The preimage hashed to produce an action id is, in this exact field order:
//!
//! ```text
//! DOMAIN (16 bytes ASCII "accesslayer-gov2")
//! || u32_be(version)
//! || network_id (32 raw bytes)
//! || u32_be(len(target_xdr)) || target_xdr
//! || selector (4 raw bytes)
//! || u32_be(len(arguments))  || arguments
//! || u32_be(len(proposer_xdr)) || proposer_xdr
//! || u64_be(expiry)
//! || u64_be(nonce)
//! ```
//!
//! Every variable-length field is length-prefixed, so no two distinct action
//! descriptors can produce the same preimage. The domain separator prevents
//! cross-protocol reuse, `network_id` prevents cross-network replay, and
//! `nonce` prevents collisions between otherwise identical proposals. Changing
//! *any* of these bytes changes the resulting id.

use crate::constants::storage;
use soroban_sdk::{contracterror, contracttype, xdr::ToXdr, Address, Bytes, BytesN, Env, Vec};

/// Current v2 schema version. Bump only when the canonical encoding or a
/// persisted v2 structure changes incompatibly; v1 structures are untouched.
pub const GOVERNANCE_SCHEMA_VERSION: u32 = 2;

/// Domain separator baked into every v2 action preimage.
pub const GOVERNANCE_DOMAIN: &[u8; 16] = b"accesslayer-gov2";

/// Upper bound on the canonical argument blob, keeping the encoding within the
/// Soroban per-transaction budget.
pub const MAX_ACTION_ARGUMENT_BYTES: u32 = 16_384;

/// Errors specific to the hardened governance v2 entrypoints.
///
/// Kept in a dedicated enum so the numeric codes of the legacy
/// [`crate::ContractError`] ABI remain stable.
#[contracterror(export = false)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum GovernanceError {
    /// The action was built for a different schema version.
    UnsupportedActionVersion = 1,
    /// A field failed structural validation (bad selector length, zero nonce, ...).
    MalformedAction = 2,
    /// An identical action id is already registered (hash collision/replay).
    ActionAlreadyExists = 3,
    /// No record exists for the supplied action id.
    ActionNotFound = 4,
    /// The action's expiry timestamp has already passed.
    ActionExpired = 5,
    /// The action is no longer in a cancellable/approvable state.
    ActionNotPending = 6,
    /// The timelock delay has not elapsed yet.
    TimelockNotElapsed = 7,
    /// The configured approval threshold has not been reached.
    ThresholdNotReached = 8,
    /// This admin already approved the action.
    DuplicateApproval = 9,
    /// The approval was recorded under an older multisig version/threshold.
    StaleConfiguration = 10,
    /// The caller is neither the protocol admin nor a current multisig admin.
    UnauthorizedActor = 11,
    /// No allowlist rule is configured for the target/selector pair.
    PolicyNotConfigured = 12,
    /// The target contract is not authorised for this action.
    TargetDenied = 13,
    /// The function selector is not authorised on this target.
    SelectorDenied = 14,
    /// A policy update is already queued.
    PolicyUpdatePending = 15,
    /// There is no queued policy update to execute/cancel.
    NoPolicyUpdate = 16,
    /// The multisig config has no admins, a zero threshold, or duplicates.
    InvalidMultisigConfig = 17,
    /// The supplied nonce does not match the proposer's next nonce.
    NonceMismatch = 18,
    /// `expire` was called before the action's expiry timestamp.
    NotExpiredYet = 19,
}

/// Lifecycle state of a v2 governance action.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActionState {
    /// Proposed, collecting approvals.
    Pending = 0,
    /// Threshold reached and timelock elapsed; ready to execute.
    Ready = 1,
    /// Executed successfully. Terminal.
    Executed = 2,
    /// Explicitly cancelled by an authorised actor. Terminal.
    Cancelled = 3,
    /// Expiry timestamp passed. Terminal.
    Expired = 4,
    /// Denied by the target/selector policy at execution time. Terminal.
    Denied = 5,
}

/// Machine-readable reason attached to a terminal, non-executed action.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CancellationReason {
    /// Explicitly cancelled by an authorised actor.
    Admin = 0,
    /// Superseded by a competing proposal.
    Superseded = 1,
    /// Expiry timestamp passed.
    Expired = 2,
    /// Target/selector policy revoked the action before execution.
    PolicyRevoked = 3,
}

/// Fully typed description of a governance action to be executed.
///
/// Every field participates in [`hash_action`], which yields the canonical
/// action id. Versioning this struct keeps the v1 opaque-payload proposal
/// format intact.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceActionV2 {
    /// Encoding schema version; must be [`GOVERNANCE_SCHEMA_VERSION`].
    pub version: u32,
    /// Hash of the Stellar network passphrase (or an equivalent domain id).
    pub network_id: BytesN<32>,
    /// Contract the action will invoke.
    pub target: Address,
    /// Four-byte function selector invoked on `target`.
    pub selector: BytesN<4>,
    /// Typed, canonically encoded arguments for the selector.
    pub arguments: Bytes,
    /// Address that proposed the action; bound into the id.
    pub proposer: Address,
    /// Unix timestamp (seconds) after which the action is no longer valid.
    pub expiry: u64,
    /// Per-proposer monotonic counter; guarantees collision-free ids.
    pub nonce: u64,
}

/// Persisted state for a proposed v2 action.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionRecordV2 {
    pub action: GovernanceActionV2,
    /// Canonical id (SHA-256 of the encoded action).
    pub action_hash: BytesN<32>,
    /// Unix timestamp (seconds) at which the action was proposed.
    pub proposed_at: u64,
    /// Earliest Unix timestamp (seconds) at which execution is allowed.
    pub execution_not_before: u64,
    pub state: ActionState,
    /// Number of approvals under the current multisig version/threshold.
    pub approval_count: u32,
    /// Numeric `CancellationReason` discriminant for a cancellation, expiry
    /// or policy denial (if any). Stored as `u32` because this SDK version
    /// cannot encode `Option<CustomEnum>` inside a `#[contracttype]` struct.
    pub reason: Option<u32>,
    /// Actor who last transitioned the record (canceller/executor/denier).
    pub actor: Option<Address>,
}

/// A `(target, selector)` allowlist entry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyRule {
    pub target: Address,
    pub selector: BytesN<4>,
}

/// A queued allowlist change, delayed by the same timelock as actions.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyUpdate {
    pub rule: PolicyRule,
    /// `true` = allow, `false` = revoke.
    pub allowed: bool,
    pub proposer: Address,
    pub proposed_at: u64,
    pub execution_not_before: u64,
}

/// Versioned multisig configuration for v2 governance actions.
///
/// `version` is bumped on every update so approvals captured under an older
/// signer set/threshold become stale instead of silently changing meaning.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultisigConfigV2 {
    pub admins: Vec<Address>,
    pub threshold: u32,
    pub version: u32,
}

/// An approval bound to the exact signer-set version and threshold it was cast under.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultisigApprovalV2 {
    pub approver: Address,
    pub config_version: u32,
    pub threshold: u32,
}

/// Append an arbitrary byte blob with a `u32` big-endian length prefix.
fn append_length_prefixed(out: &mut Bytes, data: &Bytes) {
    out.extend_from_array(&data.len().to_be_bytes());
    out.append(data);
}

/// Append an `Address` using its canonical XDR representation, length-prefixed.
fn append_address(env: &Env, out: &mut Bytes, address: &Address) {
    let xdr: Bytes = address.clone().to_xdr(env);
    append_length_prefixed(out, &xdr);
}

/// Produce the deterministic canonical preimage for `action`.
///
/// Pure with respect to contract state: it only uses `env` for XDR address
/// serialization. Two distinct actions can never share a preimage.
pub fn canonical_encode(env: &Env, action: &GovernanceActionV2) -> Bytes {
    let mut out = Bytes::new(env);
    out.extend_from_array(GOVERNANCE_DOMAIN);
    out.extend_from_array(&action.version.to_be_bytes());
    out.append(&Bytes::from(action.network_id.clone()));
    append_address(env, &mut out, &action.target);
    out.append(&Bytes::from(action.selector.clone()));
    append_length_prefixed(&mut out, &action.arguments);
    append_address(env, &mut out, &action.proposer);
    out.extend_from_array(&action.expiry.to_be_bytes());
    out.extend_from_array(&action.nonce.to_be_bytes());
    out
}

/// Return the canonical 32-byte action id for `action`.
pub fn hash_action(env: &Env, action: &GovernanceActionV2) -> BytesN<32> {
    let preimage = canonical_encode(env, action);
    env.crypto().sha256(&preimage).into()
}

/// Validate the structural invariants every v2 action must satisfy.
pub fn validate_action(env: &Env, action: &GovernanceActionV2) -> Result<(), GovernanceError> {
    if action.version != GOVERNANCE_SCHEMA_VERSION {
        return Err(GovernanceError::UnsupportedActionVersion);
    }
    if action.selector.len() != 4 || action.nonce == 0 || action.expiry == 0 {
        return Err(GovernanceError::MalformedAction);
    }
    if action.arguments.len() > MAX_ACTION_ARGUMENT_BYTES {
        return Err(GovernanceError::MalformedAction);
    }
    // Force XDR serialization so malformed addresses are rejected here rather
    // than surfacing as a host error later.
    let _: Bytes = action.target.clone().to_xdr(env);
    let _: Bytes = action.proposer.clone().to_xdr(env);
    Ok(())
}

/// Read the v2 multisig config, defaulting to an unconfigured (empty) set.
/// An empty admin list means only the protocol admin may act.
pub fn read_multisig_config(env: &Env) -> MultisigConfigV2 {
    env.storage()
        .persistent()
        .get(&storage::GOV_MULTISIG_CONFIG)
        .unwrap_or_else(|| MultisigConfigV2 {
            admins: Vec::new(env),
            threshold: 0,
            version: 0,
        })
}

/// Return `true` when `address` is the configured protocol admin.
pub fn is_protocol_admin(env: &Env, address: &Address) -> bool {
    let admin: Option<Address> = env
        .storage()
        .persistent()
        .get(&crate::constants::storage::ADMIN_ADDRESS);
    admin.as_ref() == Some(address)
}

/// Enforce the target/selector allowlist at execution time.
///
/// A rule is either explicitly allowed (`true`), explicitly revoked (`false`),
/// or absent. Absence is denied so an unconfigured rule can never authorize an
/// arbitrary call — this is what makes a compromised proposal harmless.
pub fn check_policy(
    env: &Env,
    target: &Address,
    selector: &BytesN<4>,
) -> Result<(), GovernanceError> {
    let key = storage::gov_policy_rule(target, selector);
    match env.storage().persistent().get::<_, bool>(&key) {
        None => Err(GovernanceError::PolicyNotConfigured),
        Some(true) => Ok(()),
        Some(false) => Err(GovernanceError::TargetDenied),
    }
}

/// Read a record, mapping a missing key to [`GovernanceError::ActionNotFound`].
pub fn read_record(env: &Env, hash: &BytesN<32>) -> Result<ActionRecordV2, GovernanceError> {
    env.storage()
        .persistent()
        .get::<_, ActionRecordV2>(&storage::gov_action_record(hash))
        .ok_or(GovernanceError::ActionNotFound)
}

/// Persist a record and refresh its TTL.
pub fn write_record(env: &Env, hash: &BytesN<32>, record: &ActionRecordV2) {
    let key = storage::gov_action_record(hash);
    env.storage().persistent().set(&key, record);
    crate::extend_key_ttl_to_full_window(env, &key);
}

/// Return `true` if `address` may act on governance (protocol admin or a
/// current multisig admin).
pub fn is_governance_actor(env: &Env, address: &Address, config: &MultisigConfigV2) -> bool {
    let protocol_admin: Option<Address> = env
        .storage()
        .persistent()
        .get(&crate::constants::storage::ADMIN_ADDRESS);
    if protocol_admin.as_ref() == Some(address) {
        return true;
    }
    config.admins.iter().any(|admin| admin == *address)
}

/// Count approvals that match the *current* signer-set version and threshold.
/// Approvals cast under a previous config are ignored, never migrated.
pub fn count_valid_approvals(env: &Env, hash: &BytesN<32>, config: &MultisigConfigV2) -> u32 {
    let mut count = 0u32;
    for admin in config.admins.iter() {
        let key = storage::gov_multisig_approval(hash, &admin);
        if let Some(approval) = env
            .storage()
            .persistent()
            .get::<_, MultisigApprovalV2>(&key)
        {
            if approval.config_version == config.version && approval.threshold == config.threshold {
                count += 1;
            }
        }
    }
    count
}

/// Validate a multisig config: at least one admin, no zero/oversized threshold,
/// and no duplicate addresses.
pub fn validate_multisig_config(config: &MultisigConfigV2) -> Result<(), GovernanceError> {
    if config.admins.is_empty() || config.threshold == 0 || config.threshold > config.admins.len() {
        return Err(GovernanceError::InvalidMultisigConfig);
    }
    for (i, admin) in config.admins.iter().enumerate() {
        for other in config.admins.iter().skip(i + 1) {
            if admin == other {
                return Err(GovernanceError::InvalidMultisigConfig);
            }
        }
    }
    Ok(())
}
