//! Shared storage-retention policy for contract records.

/// Refresh records before they approach archival.
pub const PERSISTENT_TTL_THRESHOLD: u32 = 100_000;
/// Keep active records available for roughly one year of ledgers.
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 518_400;
/// Refresh instance configuration with the same retention window.
pub const INSTANCE_TTL_THRESHOLD: u32 = 100_000;
/// Target lifetime for instance configuration.
pub const INSTANCE_TTL_EXTEND_TO: u32 = 518_400;
//! Centralized Soroban storage TTL policies and bump helpers.
//!
//! Defines threshold, extension window, and maximum bump limits per storage
//! class and critical entry type, plus a shared `ExpiryEntry` view struct
//! for monitoring entries nearing expiry.

use soroban_sdk::{contracttype, Address, Env, IntoVal, Symbol, Val};

/// TTL policy parameters (in ledgers; ~5s per ledger on Stellar).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TtlPolicy {
    /// Minimum remaining TTL before an access/write triggers an extension.
    pub threshold: u32,
    /// Target TTL window to extend to when below `threshold`.
    pub extend_to: u32,
    /// Maximum allowed TTL bump for permissionless `bump` calls.
    pub max_bump: u32,
}

/// ~1 day at 5s/ledger.
pub const LEDGERS_PER_DAY: u32 = 17_280;

/// Instance storage TTL policy (~1 day threshold, ~30 day extension).
pub const INSTANCE_POLICY: TtlPolicy = TtlPolicy {
    threshold: LEDGERS_PER_DAY,
    extend_to: 30 * LEDGERS_PER_DAY,
    max_bump: 30 * LEDGERS_PER_DAY,
};

/// Persistent balance entry TTL policy (~30 day threshold, ~60 day extension).
pub const BALANCE_POLICY: TtlPolicy = TtlPolicy {
    threshold: 30 * LEDGERS_PER_DAY,
    extend_to: 60 * LEDGERS_PER_DAY,
    max_bump: 60 * LEDGERS_PER_DAY,
};

/// Persistent escrow entry TTL policy (~10 day threshold, ~30 day extension).
pub const ESCROW_POLICY: TtlPolicy = TtlPolicy {
    threshold: 10 * LEDGERS_PER_DAY,
    extend_to: 30 * LEDGERS_PER_DAY,
    max_bump: 30 * LEDGERS_PER_DAY,
};

/// Persistent vesting position TTL policy (~30 day threshold, ~60 day extension).
pub const VESTING_POLICY: TtlPolicy = TtlPolicy {
    threshold: 30 * LEDGERS_PER_DAY,
    extend_to: 60 * LEDGERS_PER_DAY,
    max_bump: 60 * LEDGERS_PER_DAY,
};

/// Persistent claim / insurance / dividend entry TTL policy (~10 day threshold, ~30 day extension).
pub const CLAIM_POLICY: TtlPolicy = TtlPolicy {
    threshold: 10 * LEDGERS_PER_DAY,
    extend_to: 30 * LEDGERS_PER_DAY,
    max_bump: 30 * LEDGERS_PER_DAY,
};

/// Temporary storage TTL policy (~1 day threshold, ~2 day extension).
pub const TEMPORARY_POLICY: TtlPolicy = TtlPolicy {
    threshold: LEDGERS_PER_DAY,
    extend_to: 2 * LEDGERS_PER_DAY,
    max_bump: 2 * LEDGERS_PER_DAY,
};

/// Monitoring summary for an entry nearing TTL expiry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpiryEntry {
    pub entry_type: Symbol,
    pub entry_id: u64,
    pub owner: Address,
    pub last_bumped_ledger: u32,
    pub estimated_expiry_ledger: u32,
}

/// Extends the TTL of an existing persistent `key` according to `policy`,
/// capping `extend_to` at `policy.max_bump`.
///
/// Returns `true` if the key exists and was extended, or `false` if the key
/// does not exist (avoiding an `extend_ttl` trap on missing keys).
pub fn bump_persistent_within_limit<K>(env: &Env, key: &K, policy: TtlPolicy) -> bool
where
    K: IntoVal<Env, Val>,
{
    if !env.storage().persistent().has(key) {
        return false;
    }
    let extend_to = policy.extend_to.min(policy.max_bump);
    let threshold = policy.threshold.min(extend_to);
    env.storage()
        .persistent()
        .extend_ttl(key, threshold, extend_to);
    true
}

/// Extends the contract instance TTL according to [`INSTANCE_POLICY`].
pub fn bump_instance(env: &Env) {
    let extend_to = INSTANCE_POLICY.extend_to.min(INSTANCE_POLICY.max_bump);
    let threshold = INSTANCE_POLICY.threshold.min(extend_to);
    env.storage().instance().extend_ttl(threshold, extend_to);
}
