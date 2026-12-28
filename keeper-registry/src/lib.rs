#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
//! Bonded keeper registry with performance tracking, slashing and rewards.
//!
//! Keepers lock a minimum bond before they may act during the exclusive
//! keeper-only window. After that window selected entrypoints fall back to
//! permissionless callers. Misbehaviour proven by evidence can slash a keeper,
//! and protocol fees funded into the contract are shared pro-rata to successful
//! actions each reward period.

#![no_std]
// Soroban's `contractimpl` generates client/args helpers that inherit the
// argument count of configuration entrypoints.
#![allow(clippy::too_many_arguments)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, BytesN, Env, Symbol, Vec,
};

#[cfg(test)]
mod test;

/// `keeper_registered` event topics: `(name, keeper)`.
pub const KEEPER_REGISTERED_EVENT: &str = "keeper_registered";
/// `keeper_slashed` event topics: `(name, keeper)`.
pub const KEEPER_SLASHED_EVENT: &str = "keeper_slashed";
/// `keeper_rewarded` event topics: `(name, keeper)`.
pub const KEEPER_REWARDED_EVENT: &str = "keeper_rewarded";
/// `keeper_initialized` event topics: `(name, admin)`.
pub const KEEPER_INITIALIZED_EVENT: &str = "keeper_initialized";
/// `keeper_unbonding` event topics: `(name, keeper)`.
pub const KEEPER_UNBONDING_EVENT: &str = "keeper_unbonding";
/// `keeper_deregistered` event topics: `(name, keeper)`.
pub const KEEPER_DEREGISTERED_EVENT: &str = "keeper_deregistered";
/// `keeper_action` event topics: `(name, keeper)`.
pub const KEEPER_ACTION_EVENT: &str = "keeper_action";
/// `rewards_funded` event topics: `(name, funder)`.
pub const REWARDS_FUNDED_EVENT: &str = "rewards_funded";
/// `period_advanced` event topics: `(name, admin)`.
pub const PERIOD_ADVANCED_EVENT: &str = "period_advanced";
/// `keeper_only_set` event topics: `(name, admin)`.
pub const KEEPER_ONLY_SET_EVENT: &str = "keeper_only_set";

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum KeeperRegistryError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidAmount = 4,
    BondTooLow = 5,
    AlreadyRegistered = 6,
    NotRegistered = 7,
    UnbondingInProgress = 8,
    UnbondingNotReady = 9,
    InsufficientBond = 10,
    NoRewardPool = 11,
    NoSuccessfulActions = 12,
    // Error code 13 is reserved for ABI compatibility (formerly AlreadyRewarded).
    ArithmeticOverflow = 14,
    InvalidConfiguration = 15,
    UnsupportedToken = 16,
}

pub use common::keys::keeper_registry::DataKey;

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperRecord {
    pub bond: i128,
    pub slashed: i128,
    pub successful_actions: u64,
    pub failed_submissions: u64,
    pub period_successes: u64,
    pub last_period: u64,
    pub registered_at: u32,
    /// Ledger at which the keeper stops being active. `None` while active.
    pub deregister_at: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperStats {
    pub successful_actions: u64,
    pub failed_submissions: u64,
    pub slashed_amount: i128,
    pub active_bond: i128,
    pub deregister_at: Option<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperRegisteredEvent {
    pub bond: i128,
    pub registered_at: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperSlashedEvent {
    pub amount: i128,
    pub evidence_hash: BytesN<32>,
    pub removed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperRewardedEvent {
    pub period: u64,
    pub amount: i128,
    pub successful_actions: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperInitializedEvent {
    pub governor: Address,
    pub bond_token: Address,
    pub treasury: Address,
    pub min_bond: i128,
    pub unbonding_delay: u32,
    pub exclusive_delay: u32,
    pub keeper_only: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperUnbondingEvent {
    /// Ledger at which `finalize_deregistration` may release the bond.
    pub deregister_at: u32,
    /// Remaining bond (bond minus slashed) held until finalization.
    pub amount: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperDeregisteredEvent {
    /// Bond amount returned to the keeper.
    pub amount: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperActionEvent {
    pub success: bool,
    pub period: u64,
    pub successful_actions: u64,
    pub failed_submissions: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RewardsFundedEvent {
    pub amount: i128,
    /// Reward pool balance after funding.
    pub pool: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PeriodAdvancedEvent {
    pub period: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeeperOnlySetEvent {
    pub enabled: bool,
    pub exclusive_until: u32,
}

#[contract]
pub struct KeeperRegistryContract;

fn refresh_instance(env: &Env) {
    env.storage().instance().extend_ttl(
        common::ttl::INSTANCE_TTL_THRESHOLD,
        common::ttl::INSTANCE_TTL_EXTEND_TO,
    );
}

fn refresh_persistent(env: &Env, key: &DataKey) {
    env.storage().persistent().extend_ttl(
        key,
        common::ttl::PERSISTENT_TTL_THRESHOLD,
        common::ttl::PERSISTENT_TTL_EXTEND_TO,
    );
}

#[contractimpl]
impl KeeperRegistryContract {
    /// Configures the registry. `exclusive_delay` is counted from the
    /// initialization ledger; after it, protected entrypoints accept anyone.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::AlreadyInitialized`
    /// - `KeeperRegistryError::InvalidConfiguration`
    pub fn initialize(
        env: Env,
        admin: Address,
        governor: Address,
        bond_token: Address,
        treasury: Address,
        min_bond: i128,
        unbonding_delay: u32,
        exclusive_delay: u32,
        keeper_only: bool,
    ) -> Result<(), KeeperRegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(KeeperRegistryError::AlreadyInitialized);
        }
        if min_bond <= 0 {
            return Err(KeeperRegistryError::InvalidConfiguration);
        }
        admin.require_auth();

        let now = env.ledger().sequence();
        let instance = env.storage().instance();
        instance.set(&DataKey::Admin, &admin);
        instance.set(&DataKey::Governor, &governor);
        instance.set(&DataKey::BondToken, &bond_token);
        instance.set(&DataKey::Treasury, &treasury);
        instance.set(&DataKey::MinBond, &min_bond);
        instance.set(&DataKey::UnbondingDelay, &unbonding_delay);
        instance.set(&DataKey::KeeperOnly, &keeper_only);
        instance.set(
            &DataKey::ExclusiveUntil,
            &now.saturating_add(if keeper_only { exclusive_delay } else { 0 }),
        );
        instance.set(&DataKey::RewardPool, &0i128);
        instance.set(&DataKey::PeriodSuccesses, &0u64);
        instance.set(&DataKey::RewardPeriod, &0u64);
        instance.set(&DataKey::KeeperList, &Vec::<Address>::new(&env));
        refresh_instance(&env);
        env.events().publish(
            (Symbol::new(&env, KEEPER_INITIALIZED_EVENT), admin),
            KeeperInitializedEvent {
                governor,
                bond_token,
                treasury,
                min_bond,
                unbonding_delay,
                exclusive_delay,
                keeper_only,
            },
        );
        Ok(())
    }

    /// Locks `bond` tokens and adds `keeper` to the active registry.
    ///
    /// # Authorization
    ///
    /// `keeper` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::InvalidAmount`
    /// - `KeeperRegistryError::BondTooLow`
    /// - `KeeperRegistryError::AlreadyRegistered`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::UnsupportedToken`
    pub fn register_keeper(
        env: Env,
        keeper: Address,
        bond: i128,
    ) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        keeper.require_auth();
        if bond <= 0 {
            return Err(KeeperRegistryError::InvalidAmount);
        }
        let min_bond: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinBond)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if bond < min_bond {
            return Err(KeeperRegistryError::BondTooLow);
        }
        let key = DataKey::Keeper(keeper.clone());
        if env.storage().persistent().has(&key) {
            return Err(KeeperRegistryError::AlreadyRegistered);
        }

        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::BondToken)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &token_address,
            &keeper,
            &env.current_contract_address(),
            bond,
        )
        .map_err(|_| KeeperRegistryError::UnsupportedToken)?;

        let now = env.ledger().sequence();
        let record = KeeperRecord {
            bond,
            slashed: 0,
            successful_actions: 0,
            failed_submissions: 0,
            period_successes: 0,
            last_period: Self::current_period(&env),
            registered_at: now,
            deregister_at: None,
        };
        env.storage().persistent().set(&key, &record);
        refresh_persistent(&env, &key);
        let mut keepers: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::KeeperList)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        keepers.push_back(keeper.clone());
        env.storage().instance().set(&DataKey::KeeperList, &keepers);
        refresh_instance(&env);

        env.events().publish(
            (Symbol::new(&env, KEEPER_REGISTERED_EVENT), keeper),
            KeeperRegisteredEvent {
                bond,
                registered_at: now,
            },
        );
        Ok(())
    }

    /// Starts the unbonding delay. The keeper remains active until
    /// `finalize_deregistration` is called after the delay elapses.
    ///
    /// # Authorization
    ///
    /// `keeper` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::NotRegistered`
    /// - `KeeperRegistryError::UnbondingInProgress`
    /// - `KeeperRegistryError::NotInitialized`
    pub fn deregister_keeper(env: Env, keeper: Address) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        keeper.require_auth();
        let key = DataKey::Keeper(keeper.clone());
        let mut record: KeeperRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(KeeperRegistryError::NotRegistered)?;
        if record.deregister_at.is_some() {
            return Err(KeeperRegistryError::UnbondingInProgress);
        }
        let delay: u32 = env
            .storage()
            .instance()
            .get(&DataKey::UnbondingDelay)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let deregister_at = env.ledger().sequence().saturating_add(delay);
        record.deregister_at = Some(deregister_at);
        let amount = record.bond - record.slashed;
        env.storage().persistent().set(&key, &record);
        env.events().publish(
            (Symbol::new(&env, KEEPER_UNBONDING_EVENT), keeper),
            KeeperUnbondingEvent {
                deregister_at,
                amount,
            },
        );
        refresh_persistent(&env, &key);
        Ok(())
    }

    /// Releases the remaining bond once the unbonding delay has elapsed.
    ///
    /// # Authorization
    ///
    /// `keeper` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::NotRegistered`
    /// - `KeeperRegistryError::UnbondingInProgress`
    /// - `KeeperRegistryError::UnbondingNotReady`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::UnsupportedToken`
    pub fn finalize_deregistration(env: Env, keeper: Address) -> Result<i128, KeeperRegistryError> {
        Self::require_initialized(&env)?;
        keeper.require_auth();
        let key = DataKey::Keeper(keeper.clone());
        let record: KeeperRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(KeeperRegistryError::NotRegistered)?;
        let ready_at = record
            .deregister_at
            .ok_or(KeeperRegistryError::UnbondingInProgress)?;
        if env.ledger().sequence() < ready_at {
            return Err(KeeperRegistryError::UnbondingNotReady);
        }
        let remaining = record.bond - record.slashed;
        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::BondToken)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if remaining > 0 {
            common::transfer_exact(
                &env,
                &token_address,
                &env.current_contract_address(),
                &keeper,
                remaining,
            )
            .map_err(|_| KeeperRegistryError::UnsupportedToken)?;
        }
        env.storage().persistent().remove(&key);
        let mut keepers: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::KeeperList)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if let Some(index) = keepers.iter().position(|entry| entry == keeper) {
            keepers.remove(index as u32);
        }
        env.storage().instance().set(&DataKey::KeeperList, &keepers);
        env.events().publish(
            (Symbol::new(&env, KEEPER_DEREGISTERED_EVENT), keeper),
            KeeperDeregisteredEvent { amount: remaining },
        );
        refresh_instance(&env);
        Ok(remaining)
    }

    /// View of a keeper's recorded performance. Unknown keepers return zeros.
    pub fn keeper_stats(env: Env, keeper: Address) -> KeeperStats {
        let record: Option<KeeperRecord> = env.storage().persistent().get(&DataKey::Keeper(keeper));
        match record {
            Some(r) => KeeperStats {
                successful_actions: r.successful_actions,
                failed_submissions: r.failed_submissions,
                slashed_amount: r.slashed,
                active_bond: r.bond - r.slashed,
                deregister_at: r.deregister_at,
            },
            None => KeeperStats {
                successful_actions: 0,
                failed_submissions: 0,
                slashed_amount: 0,
                active_bond: 0,
                deregister_at: None,
            },
        }
    }

    /// Representative keeper-only entrypoint. During the exclusive window only
    /// active bonded keepers may call it; afterwards it is permissionless.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::ArithmeticOverflow`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::NotRegistered`
    pub fn record_action(
        env: Env,
        caller: Address,
        success: bool,
    ) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        let exclusive_until: u32 = env
            .storage()
            .instance()
            .get(&DataKey::ExclusiveUntil)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let keeper_only: bool = env
            .storage()
            .instance()
            .get(&DataKey::KeeperOnly)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if keeper_only && env.ledger().sequence() < exclusive_until {
            Self::require_active_keeper(&env, &caller)?;
        }

        let key = DataKey::Keeper(caller.clone());
        if let Some(mut record) = env.storage().persistent().get::<_, KeeperRecord>(&key) {
            let period = Self::current_period(&env);
            if record.last_period != period {
                record.period_successes = 0;
                record.last_period = period;
            }
            if success {
                record.successful_actions = record
                    .successful_actions
                    .checked_add(1)
                    .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
                record.period_successes = record
                    .period_successes
                    .checked_add(1)
                    .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
                let total: u64 = env
                    .storage()
                    .instance()
                    .get(&DataKey::PeriodSuccesses)
                    .ok_or(KeeperRegistryError::NotInitialized)?;
                env.storage().instance().set(
                    &DataKey::PeriodSuccesses,
                    &total
                        .checked_add(1)
                        .ok_or(KeeperRegistryError::ArithmeticOverflow)?,
                );
                refresh_instance(&env);
            } else {
                record.failed_submissions = record
                    .failed_submissions
                    .checked_add(1)
                    .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
            }
            env.storage().persistent().set(&key, &record);
            env.events().publish(
                (Symbol::new(&env, KEEPER_ACTION_EVENT), caller),
                KeeperActionEvent {
                    success,
                    period,
                    successful_actions: record.successful_actions,
                    failed_submissions: record.failed_submissions,
                },
            );
            refresh_persistent(&env, &key);
        }
        Ok(())
    }

    /// Slashes up to a keeper's remaining bond for provable misbehaviour.
    /// Keepers whose remaining bond falls below the minimum are removed.
    ///
    /// # Authorization
    ///
    /// `governor` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::Unauthorized`
    /// - `KeeperRegistryError::InvalidAmount`
    /// - `KeeperRegistryError::NotRegistered`
    /// - `KeeperRegistryError::ArithmeticOverflow`
    /// - `KeeperRegistryError::InsufficientBond`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::UnsupportedToken`
    pub fn slash_keeper(
        env: Env,
        governor: Address,
        keeper: Address,
        amount: i128,
        evidence_hash: BytesN<32>,
    ) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        governor.require_auth();
        let configured: Address = env
            .storage()
            .instance()
            .get(&DataKey::Governor)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if governor != configured {
            return Err(KeeperRegistryError::Unauthorized);
        }
        if amount <= 0 {
            return Err(KeeperRegistryError::InvalidAmount);
        }

        let key = DataKey::Keeper(keeper.clone());
        let mut record: KeeperRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(KeeperRegistryError::NotRegistered)?;
        let remaining = record
            .bond
            .checked_sub(record.slashed)
            .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
        if amount > remaining {
            return Err(KeeperRegistryError::InsufficientBond);
        }
        record.slashed = record
            .slashed
            .checked_add(amount)
            .ok_or(KeeperRegistryError::ArithmeticOverflow)?;

        let min_bond: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinBond)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let removed = record.bond - record.slashed < min_bond;
        if removed && record.deregister_at.is_none() {
            record.deregister_at = Some(env.ledger().sequence());
        }
        env.storage().persistent().set(&key, &record);
        refresh_persistent(&env, &key);

        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::BondToken)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let treasury: Address = env
            .storage()
            .instance()
            .get(&DataKey::Treasury)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &token_address,
            &env.current_contract_address(),
            &treasury,
            amount,
        )
        .map_err(|_| KeeperRegistryError::UnsupportedToken)?;

        env.events().publish(
            (Symbol::new(&env, KEEPER_SLASHED_EVENT), keeper),
            KeeperSlashedEvent {
                amount,
                evidence_hash,
                removed,
            },
        );
        Ok(())
    }

    /// Adds protocol fees to the reward pool for the current period.
    ///
    /// # Authorization
    ///
    /// `funder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::InvalidAmount`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::ArithmeticOverflow` if a checked arithmetic operation overflows or underflows.
    /// - `KeeperRegistryError::UnsupportedToken`
    pub fn fund_rewards(
        env: Env,
        funder: Address,
        amount: i128,
    ) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        funder.require_auth();
        if amount <= 0 {
            return Err(KeeperRegistryError::InvalidAmount);
        }
        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::BondToken)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        common::transfer_exact(
            &env,
            &token_address,
            &funder,
            &env.current_contract_address(),
            amount,
        )
        .map_err(|_| KeeperRegistryError::UnsupportedToken)?;
        let pool: i128 = env
            .storage()
            .instance()
            .get(&DataKey::RewardPool)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let new_pool = pool
            .checked_add(amount)
            .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
        env.storage()
            .instance()
            .set(&DataKey::RewardPool, &new_pool);
        env.events().publish(
            (Symbol::new(&env, REWARDS_FUNDED_EVENT), funder),
            RewardsFundedEvent {
                amount,
                pool: new_pool,
            },
        );
        refresh_instance(&env);
        Ok(())
    }

    /// Advances the reward period; successful-action counters reset on the
    /// next action or distribution.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::Unauthorized`
    /// - `KeeperRegistryError::ArithmeticOverflow`
    /// - `KeeperRegistryError::NotInitialized`
    pub fn advance_period(env: Env, admin: Address) -> Result<u64, KeeperRegistryError> {
        Self::require_initialized(&env)?;
        admin.require_auth();
        let configured: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if admin != configured {
            return Err(KeeperRegistryError::Unauthorized);
        }
        let period = Self::current_period(&env)
            .checked_add(1)
            .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
        env.storage()
            .instance()
            .set(&DataKey::RewardPeriod, &period);
        env.storage()
            .instance()
            .set(&DataKey::PeriodSuccesses, &0u64);
        env.events().publish(
            (Symbol::new(&env, PERIOD_ADVANCED_EVENT), admin),
            PeriodAdvancedEvent { period },
        );
        refresh_instance(&env);
        Ok(period)
    }

    /// Distributes the current reward pool pro-rata to successful actions.
    /// Integer dust remains in the pool for the next period.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::NoRewardPool`
    /// - `KeeperRegistryError::NoSuccessfulActions`
    /// - `KeeperRegistryError::ArithmeticOverflow`
    /// - `KeeperRegistryError::NotInitialized`
    /// - `KeeperRegistryError::UnsupportedToken`
    pub fn distribute_rewards(env: Env) -> Result<i128, KeeperRegistryError> {
        Self::require_initialized(&env)?;
        let pool: i128 = env
            .storage()
            .instance()
            .get(&DataKey::RewardPool)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if pool <= 0 {
            return Err(KeeperRegistryError::NoRewardPool);
        }
        let total: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PeriodSuccesses)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if total == 0 {
            return Err(KeeperRegistryError::NoSuccessfulActions);
        }
        let period = Self::current_period(&env);
        let keepers: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::KeeperList)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        let token_address: Address = env
            .storage()
            .instance()
            .get(&DataKey::BondToken)
            .ok_or(KeeperRegistryError::NotInitialized)?;

        let mut distributed = 0i128;
        for keeper in keepers.iter() {
            let key = DataKey::Keeper(keeper.clone());
            let Some(mut record) = env.storage().persistent().get::<_, KeeperRecord>(&key) else {
                continue;
            };
            if record.last_period != period {
                record.period_successes = 0;
                record.last_period = period;
                env.storage().persistent().set(&key, &record);
                refresh_persistent(&env, &key);
            }
            if record.period_successes == 0
                || env
                    .storage()
                    .persistent()
                    .has(&DataKey::Rewarded(keeper.clone(), period))
            {
                continue;
            }
            let share = pool
                .checked_mul(record.period_successes as i128)
                .and_then(|v| v.checked_div(total as i128))
                .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
            if share <= 0 {
                continue;
            }
            common::transfer_exact(
                &env,
                &token_address,
                &env.current_contract_address(),
                &keeper,
                share,
            )
            .map_err(|_| KeeperRegistryError::UnsupportedToken)?;
            env.storage()
                .persistent()
                .set(&DataKey::Rewarded(keeper.clone(), period), &true);
            refresh_persistent(&env, &DataKey::Rewarded(keeper.clone(), period));
            distributed = distributed
                .checked_add(share)
                .ok_or(KeeperRegistryError::ArithmeticOverflow)?;
            env.events().publish(
                (Symbol::new(&env, KEEPER_REWARDED_EVENT), keeper),
                KeeperRewardedEvent {
                    period,
                    amount: share,
                    successful_actions: record.period_successes,
                },
            );
        }

        env.storage()
            .instance()
            .set(&DataKey::RewardPool, &(pool - distributed));
        refresh_instance(&env);
        Ok(distributed)
    }

    /// Enables or disables the keeper-only exclusive window.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `KeeperRegistryError::Unauthorized`
    /// - `KeeperRegistryError::NotInitialized`
    pub fn set_keeper_only(
        env: Env,
        admin: Address,
        enabled: bool,
        exclusive_delay: u32,
    ) -> Result<(), KeeperRegistryError> {
        Self::require_initialized(&env)?;
        admin.require_auth();
        let configured: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if admin != configured {
            return Err(KeeperRegistryError::Unauthorized);
        }
        let until =
            env.ledger()
                .sequence()
                .saturating_add(if enabled { exclusive_delay } else { 0 });
        env.storage().instance().set(&DataKey::KeeperOnly, &enabled);
        env.storage()
            .instance()
            .set(&DataKey::ExclusiveUntil, &until);
        env.events().publish(
            (Symbol::new(&env, KEEPER_ONLY_SET_EVENT), admin),
            KeeperOnlySetEvent {
                enabled,
                exclusive_until: until,
            },
        );
        refresh_instance(&env);
        Ok(())
    }

    fn require_initialized(env: &Env) -> Result<(), KeeperRegistryError> {
        if env.storage().instance().has(&DataKey::Admin) {
            Ok(())
        } else {
            Err(KeeperRegistryError::NotInitialized)
        }
    }

    fn current_period(env: &Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::RewardPeriod)
            .unwrap_or(0)
    }

    fn require_active_keeper(
        env: &Env,
        keeper: &Address,
    ) -> Result<KeeperRecord, KeeperRegistryError> {
        let record: KeeperRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Keeper(keeper.clone()))
            .ok_or(KeeperRegistryError::NotRegistered)?;
        let min_bond: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MinBond)
            .ok_or(KeeperRegistryError::NotInitialized)?;
        if record.bond - record.slashed < min_bond {
            return Err(KeeperRegistryError::NotRegistered);
        }
        if let Some(ready_at) = record.deregister_at {
            if env.ledger().sequence() >= ready_at {
                return Err(KeeperRegistryError::NotRegistered);
            }
        }
        Ok(record)
    }
}

#[cfg(test)]
mod event_tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Events, Ledger as _},
        token, TryFromVal,
    };

    struct Fixture {
        env: Env,
        client: KeeperRegistryContractClient<'static>,
        admin: Address,
        keeper: Address,
    }

    fn setup() -> Fixture {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let governor = Address::generate(&env);
        let treasury = Address::generate(&env);
        let keeper = Address::generate(&env);
        let token_admin = Address::generate(&env);
        let token = env
            .register_stellar_asset_contract_v2(token_admin)
            .address();
        let contract_id = env.register(KeeperRegistryContract, ());
        let client = KeeperRegistryContractClient::new(&env, &contract_id);
        client.initialize(&admin, &governor, &token, &treasury, &100, &10, &0, &false);
        token::StellarAssetClient::new(&env, &token).mint(&keeper, &10_000);
        Fixture {
            env,
            client,
            admin,
            keeper,
        }
    }

    fn topic_count(env: &Env, name: &str) -> u32 {
        let expected = Symbol::new(env, name);
        let mut count = 0;
        for (_, topics, _) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(env, &first) == Ok(expected.clone()) {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn test_initialize_emits_event() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let token = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        let contract_id = env.register(KeeperRegistryContract, ());
        let client = KeeperRegistryContractClient::new(&env, &contract_id);
        client.initialize(
            &admin,
            &Address::generate(&env),
            &token,
            &Address::generate(&env),
            &100,
            &10,
            &5,
            &true,
        );
        assert_eq!(topic_count(&env, KEEPER_INITIALIZED_EVENT), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        let event = KeeperInitializedEvent::try_from_val(&env, &data).unwrap();
        assert_eq!(event.min_bond, 100);
        assert!(event.keeper_only);
    }

    #[test]
    fn test_action_fund_advance_and_keeper_only_emit_events() {
        let f = setup();
        f.client.register_keeper(&f.keeper, &1_000);

        f.client.record_action(&f.keeper, &true);
        assert_eq!(topic_count(&f.env, KEEPER_ACTION_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = KeeperActionEvent::try_from_val(&f.env, &data).unwrap();
        assert!(event.success);
        assert_eq!(event.successful_actions, 1);

        f.client.fund_rewards(&f.keeper, &500);
        assert_eq!(topic_count(&f.env, REWARDS_FUNDED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = RewardsFundedEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!((event.amount, event.pool), (500, 500));

        let period = f.client.advance_period(&f.admin);
        assert_eq!(topic_count(&f.env, PERIOD_ADVANCED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = PeriodAdvancedEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.period, period);

        f.client.set_keeper_only(&f.admin, &true, &25);
        assert_eq!(topic_count(&f.env, KEEPER_ONLY_SET_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = KeeperOnlySetEvent::try_from_val(&f.env, &data).unwrap();
        assert!(event.enabled);
    }

    #[test]
    fn test_deregistration_emits_events_with_bond_amount() {
        let f = setup();
        f.client.register_keeper(&f.keeper, &1_000);

        f.client.deregister_keeper(&f.keeper);
        assert_eq!(topic_count(&f.env, KEEPER_UNBONDING_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = KeeperUnbondingEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.amount, 1_000);

        f.env.ledger().with_mut(|li| li.sequence_number += 10);
        let returned = f.client.finalize_deregistration(&f.keeper);
        assert_eq!(returned, 1_000);
        assert_eq!(topic_count(&f.env, KEEPER_DEREGISTERED_EVENT), 1);
        let (_, _, data) = f
            .env
            .events()
            .all()
            .get(f.env.events().all().len() - 1)
            .unwrap();
        let event = KeeperDeregisteredEvent::try_from_val(&f.env, &data).unwrap();
        assert_eq!(event.amount, 1_000);
    }

    #[test]
    fn test_failed_call_emits_no_event() {
        let f = setup();
        let result = f.client.try_fund_rewards(&f.keeper, &0);
        assert_eq!(result, Err(Ok(KeeperRegistryError::InvalidAmount)));
        assert_eq!(topic_count(&f.env, REWARDS_FUNDED_EVENT), 0);
    }
}
