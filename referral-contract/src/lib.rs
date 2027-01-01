#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec,
};

/// Event name emitted when a referrer's tier is upgraded.
pub const REFERRAL_TIER_UPGRADED_EVENT_NAME: Symbol = symbol_short!("tier_upg");

/// Event name emitted when referral rewards are accrued.
pub const REFERRAL_REWARD_ACCRUED_EVENT_NAME: Symbol = symbol_short!("ref_rwd");

/// Event name emitted when a multi-level referral reward is distributed.
pub const REFERRAL_REWARD_DISTRIBUTED_EVENT_NAME: Symbol = symbol_short!("ref_dist");

/// Event name emitted when referral rewards are claimed.
pub const REFERRAL_REWARDS_CLAIMED_EVENT_NAME: Symbol = symbol_short!("ref_clm");

/// Event name emitted when the contract is initialized with an admin.
pub const REFERRAL_INIT_WITH_ADMIN_EVENT_NAME: Symbol = symbol_short!("init_adm");

/// Event name emitted when the contract admin is set or updated.
pub const REFERRAL_ADMIN_SET_EVENT_NAME: Symbol = symbol_short!("admin");

/// Event name emitted when a wallet's direct referrer is registered.
pub const REFERRAL_REGISTERED_EVENT_NAME: Symbol = symbol_short!("ref_reg");

/// Event name emitted when a wallet's first trade is recorded.
pub const REFERRAL_FIRST_TRADE_EVENT_NAME: Symbol = symbol_short!("first_tr");

/// Event name emitted when a tier configuration is set.
pub const REFERRAL_TIER_CONFIG_EVENT_NAME: Symbol = symbol_short!("tier_cfg");

/// Event name emitted when referred trade volume is recorded.
pub const REFERRAL_TRADE_RECORDED_EVENT_NAME: Symbol = symbol_short!("trade");

/// Event name emitted when cumulative referred volume is adjusted.
pub const REFERRAL_VOLUME_ADJUSTED_EVENT_NAME: Symbol = symbol_short!("vol_adj");

/// Event name emitted when expired rewards are swept.
pub const REFERRAL_SWEPT_EVENT_NAME: Symbol = symbol_short!("sweep");

/// Basis points scale (10,000 bps = 100%).
pub const BPS_SCALE: i128 = 10_000; // allow-bps-literal: interfacespec constant, restated here so the published interface hash does not change

/// Default volume threshold for Bronze tier.
pub const DEFAULT_BRONZE_THRESHOLD: i128 = 0;
/// Default reward rate for Bronze tier: 500 bps (5.00%).
pub const DEFAULT_BRONZE_BPS: u32 = 500;

/// Default volume threshold for Silver tier.
pub const DEFAULT_SILVER_THRESHOLD: i128 = 100_000;
/// Default reward rate for Silver tier: 1,000 bps (10.00%).
pub const DEFAULT_SILVER_BPS: u32 = 1_000;

/// Default volume threshold for Gold tier.
pub const DEFAULT_GOLD_THRESHOLD: i128 = 1_000_000;
/// Default reward rate for Gold tier: 1,500 bps (15.00%).
pub const DEFAULT_GOLD_BPS: u32 = 1_500;
pub const MAX_LEVELS: u32 = 5;
pub const DEFAULT_REFERRAL_SHARE_BPS: [u32; MAX_LEVELS as usize] = [5_000, 2_500, 1_250, 625, 312];

// New variants must be appended at the end; discriminants are part of the ABI.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialised = 1,
    Unauthorized = 2,
    InvalidRate = 3,
    InvalidThreshold = 4,
    NotPositiveAmount = 5,
    ArithmeticOverflow = 6,
    NoRewardsPending = 7,
    SelfReferral = 8,
    ReferralAlreadyRegistered = 9,
    InvalidFeeAmount = 10,
    CyclicReferral = 11,
    InvalidReferralConfig = 12,
}

/// Referral tiers in ascending rank and reward rate.
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[contracttype]
#[repr(u32)]
pub enum ReferralTier {
    Bronze = 0,
    Silver = 1,
    Gold = 2,
}

/// Configuration for a referral tier.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TierConfig {
    pub threshold: i128,
    pub reward_rate_bps: u32,
}

/// Information about a referrer's current tier, cumulative volume, and next threshold.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralTierInfo {
    pub tier: ReferralTier,
    pub volume: i128,
    pub next_threshold: Option<i128>,
}

/// Event data payload emitted when a referrer's tier is upgraded.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralTierUpgraded {
    pub referrer: Address,
    pub old_tier: ReferralTier,
    pub new_tier: ReferralTier,
    pub volume: i128,
    pub reward_rate_bps: u32,
}

pub type ReferralTierUpgradedEvent = ReferralTierUpgraded;

/// Event data payload emitted when referral rewards are accrued.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralRewardAccrued {
    pub referrer: Address,
    pub amount: i128,
    pub tier: ReferralTier,
    pub reward_rate_bps: u32,
}

/// Event data payload emitted when a referral reward is distributed to a chain level.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralRewardDistributed {
    pub tier: u32,
    pub referrer: Address,
    pub amount: i128,
}

/// Event data payload emitted when referral rewards are claimed.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralRewardsClaimed {
    pub referrer: Address,
    pub amount: i128,
}

/// Event data payload emitted when a wallet's direct referrer is registered.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralRegistered {
    pub wallet: Address,
    pub referrer: Address,
}

/// Event data payload emitted when a tier configuration is set.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralTierConfigured {
    pub tier: ReferralTier,
    pub threshold: i128,
    pub reward_rate_bps: u32,
}

/// Event data payload emitted when referred trade volume is recorded.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralTradeRecorded {
    pub referrer: Address,
    pub trade_volume: i128,
    /// Cumulative volume after this trade.
    pub volume: i128,
    pub tier: ReferralTier,
}

/// Event data payload emitted when cumulative referred volume is adjusted.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralVolumeAdjusted {
    pub referrer: Address,
    pub delta: i128,
    /// Cumulative volume after the adjustment.
    pub volume: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReferralRewardEntry {
    pub amount: i128,
    pub claim_by_ledger: u32,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    FirstTradeStatus(Address),
    Referral(Address),
    RewardBalance(Address),
    Initialised,
    Admin,
    ReferrerVolume(Address),
    ReferrerTier(Address),
    ReferrerRewards(Address),
    TierConfig(ReferralTier),
    PeriodPayout(Address, u32),
    PeriodCap,
    MaxReferralBps,
    PeriodLedgers,
    RewardEntry(Address),
    Treasury,
}

#[contract]
pub struct ReferralContract;

#[contractimpl]
impl ReferralContract {
    /// Initializes the referral contract.
    ///
    /// # Errors
    ///
    /// - `ContractError::AlreadyInitialised`
    pub fn init(env: Env) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Initialised) {
            return Err(ContractError::AlreadyInitialised);
        }

        env.storage().instance().set(&DataKey::Initialised, &true);
        env.events().publish((symbol_short!("init"),), ());

        Ok(())
    }

    /// Initializes the referral contract with a designated admin.
    pub fn init_with_admin(env: Env, admin: Address) -> Result<(), ContractError> {
        Self::init(env.clone())?;
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.events()
            .publish((REFERRAL_INIT_WITH_ADMIN_EVENT_NAME, admin), ());
        Ok(())
    }

    /// Sets or updates the contract admin.
    pub fn set_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        let previous_admin = env.storage().instance().get::<_, Address>(&DataKey::Admin);
        if let Some(admin) = &previous_admin {
            admin.require_auth();
        }
        env.storage().instance().set(&DataKey::Admin, &new_admin);
        env.events()
            .publish((REFERRAL_ADMIN_SET_EVENT_NAME, new_admin), previous_admin);
        Ok(())
    }

    /// Returns the contract admin, if configured.
    pub fn get_admin(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Admin)
    }

    /// Returns true if the contract has been initialised.
    pub fn get_initialised(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Initialised)
            .unwrap_or(false)
    }

    /// Register a wallet's immutable direct referrer.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::SelfReferral`
    /// - `ContractError::CyclicReferral`
    /// - `ContractError::ReferralAlreadyRegistered`
    pub fn register_referral(
        env: Env,
        wallet: Address,
        referrer: Address,
    ) -> Result<(), ContractError> {
        wallet.require_auth();

        if wallet == referrer {
            return Err(ContractError::SelfReferral);
        }
        // Reject cycles, including any existing assignment in the proposed ancestor chain.
        let mut current = referrer.clone();
        for _ in 0..MAX_LEVELS {
            if current == wallet {
                return Err(ContractError::CyclicReferral);
            }
            match env
                .storage()
                .persistent()
                .get::<DataKey, Address>(&DataKey::Referral(current.clone()))
            {
                Some(parent) => current = parent,
                None => break,
            }
        }

        let key = DataKey::Referral(wallet.clone());
        if env.storage().persistent().has(&key) {
            return Err(ContractError::ReferralAlreadyRegistered);
        }

        env.storage().persistent().set(&key, &referrer);
        env.events().publish(
            (
                REFERRAL_REGISTERED_EVENT_NAME,
                wallet.clone(),
                referrer.clone(),
            ),
            ReferralRegistered { wallet, referrer },
        );
        Ok(())
    }

    /// Alias for immutable referrer registration.
    ///
    /// # Authorization
    ///
    /// `user` must authorize the call.
    pub fn register_referrer(
        env: Env,
        user: Address,
        referrer: Address,
    ) -> Result<(), ContractError> {
        Self::register_referral(env, user, referrer)
    }

    /// Returns the direct referrer followed by up to two successive referrers.
    pub fn get_referral_chain(env: Env, wallet: Address) -> Vec<Address> {
        let mut chain = Vec::new(&env);
        let mut current = wallet;

        for _ in 0..3 {
            let Some(referrer) = env
                .storage()
                .persistent()
                .get::<DataKey, Address>(&DataKey::Referral(current))
            else {
                break;
            };
            chain.push_back(referrer.clone());
            current = referrer;
        }

        chain
    }

    /// Returns the chain of referrers above `user`, nearest first. Same result as
    /// `get_referral_chain`.
    pub fn referral_chain(env: Env, user: Address) -> Vec<Address> {
        Self::get_referral_chain(env, user)
    }

    /// Returns the unclaimed referral reward of `referrer`, or 0 once its claim window has passed.
    pub fn pending_rewards(env: Env, referrer: Address) -> i128 {
        let entry: Option<ReferralRewardEntry> = env
            .storage()
            .persistent()
            .get(&DataKey::RewardEntry(referrer));
        match entry {
            Some(v) if v.claim_by_ledger > env.ledger().sequence() => v.amount,
            _ => 0,
        }
    }

    /// Distribute a bounded multi-level referral pool for a trade.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeAmount`
    /// - `ContractError::ArithmeticOverflow`
    pub fn distribute_referral(
        env: Env,
        wallet: Address,
        trade_fee: i128,
    ) -> Result<(), ContractError> {
        if trade_fee < 0 {
            return Err(ContractError::InvalidFeeAmount);
        }
        let chain = Self::get_referral_chain(env.clone(), wallet);
        let period_ledgers: u32 = env
            .storage()
            .instance()
            .get(&DataKey::PeriodLedgers)
            .unwrap_or(17_280);
        let period = env.ledger().sequence() / period_ledgers;
        let period_cap: i128 = env
            .storage()
            .instance()
            .get(&DataKey::PeriodCap)
            .unwrap_or(i128::MAX);
        let max_trade_bps: i128 = env
            .storage()
            .instance()
            .get(&DataKey::MaxReferralBps)
            .unwrap_or(2_000);
        let trade_pool = trade_fee
            .checked_mul(max_trade_bps)
            .ok_or(ContractError::ArithmeticOverflow)?
            / BPS_SCALE;
        let expiry: u32 = env
            .storage()
            .instance()
            .get(&DataKey::PeriodLedgers)
            .unwrap_or(17_280);

        for (level, referrer) in chain.iter().enumerate() {
            if level >= MAX_LEVELS as usize {
                break;
            }
            let amount = trade_pool
                .checked_mul(DEFAULT_REFERRAL_SHARE_BPS[level] as i128)
                .ok_or(ContractError::ArithmeticOverflow)?
                / BPS_SCALE;
            let period_key = DataKey::PeriodPayout(referrer.clone(), period);
            let used: i128 = env.storage().instance().get(&period_key).unwrap_or(0);
            let payable = amount.min(period_cap.saturating_sub(used)).max(0);
            if payable == 0 {
                continue;
            }
            env.storage().instance().set(&period_key, &(used + payable));
            let entry_key = DataKey::RewardEntry(referrer.clone());
            let entry: ReferralRewardEntry =
                env.storage()
                    .persistent()
                    .get(&entry_key)
                    .unwrap_or(ReferralRewardEntry {
                        amount: 0,
                        claim_by_ledger: env.ledger().sequence().saturating_add(expiry),
                    });
            let claim_by = env.ledger().sequence().saturating_add(expiry);
            let updated = ReferralRewardEntry {
                amount: entry.amount.saturating_add(payable),
                claim_by_ledger: if entry.claim_by_ledger > claim_by {
                    entry.claim_by_ledger
                } else {
                    claim_by
                },
            };
            env.storage().persistent().set(&entry_key, &updated);
            env.storage().persistent().set(
                &DataKey::RewardBalance(referrer.clone()),
                &(env
                    .storage()
                    .persistent()
                    .get::<DataKey, i128>(&DataKey::RewardBalance(referrer.clone()))
                    .unwrap_or(0)
                    .saturating_add(payable)),
            );
            env.events().publish(
                (REFERRAL_REWARD_ACCRUED_EVENT_NAME, referrer.clone()),
                ReferralRewardAccrued {
                    referrer,
                    amount: payable,
                    tier: ReferralTier::Bronze,
                    reward_rate_bps: DEFAULT_REFERRAL_SHARE_BPS[level],
                },
            );
        }
        Ok(())
    }

    /// Accrue 40%, 20%, and 10% of the referral fee allocation to tiers 1-3.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeAmount`
    /// - `ContractError::ArithmeticOverflow`
    pub fn on_swap_fee(env: Env, wallet: Address, fee_amount: i128) -> Result<(), ContractError> {
        wallet.require_auth();
        if fee_amount < 0 {
            return Err(ContractError::InvalidFeeAmount);
        }

        let chain = Self::get_referral_chain(env.clone(), wallet);
        let percentages = [40_i128, 20_i128, 10_i128];

        for (index, referrer) in chain.iter().enumerate() {
            let amount = fee_amount
                .checked_mul(percentages[index])
                .ok_or(ContractError::ArithmeticOverflow)?
                / 100;
            let key = DataKey::RewardBalance(referrer.clone());
            let balance = env
                .storage()
                .persistent()
                .get::<DataKey, i128>(&key)
                .unwrap_or(0);
            let updated_balance = balance
                .checked_add(amount)
                .ok_or(ContractError::ArithmeticOverflow)?;

            env.storage().persistent().set(&key, &updated_balance);
            env.events().publish(
                (
                    REFERRAL_REWARD_DISTRIBUTED_EVENT_NAME,
                    referrer.clone(),
                    index as u32 + 1,
                ),
                ReferralRewardDistributed {
                    tier: index as u32 + 1,
                    referrer,
                    amount,
                },
            );
        }

        Ok(())
    }

    /// Returns a referrer's total accrued reward allocation.
    pub fn get_reward_balance(env: Env, referrer: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::RewardBalance(referrer))
            .unwrap_or(0)
    }

    /// Returns true if it was indeed the first trade (and records it as true now).
    pub fn record_first_trade(env: Env, wallet: Address) -> bool {
        let key = DataKey::FirstTradeStatus(wallet.clone());
        if env.storage().persistent().has(&key) {
            false
        } else {
            env.storage().persistent().set(&key, &true);
            env.events()
                .publish((REFERRAL_FIRST_TRADE_EVENT_NAME, wallet), ());
            true
        }
    }

    /// Configures the volume threshold and reward rate bps for a tier.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::InvalidThreshold`
    /// - `ContractError::InvalidRate`
    pub fn set_tier_config(
        env: Env,
        admin: Address,
        tier: ReferralTier,
        threshold: i128,
        reward_rate_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        if let Some(current_admin) = env.storage().instance().get::<_, Address>(&DataKey::Admin) {
            if admin != current_admin {
                return Err(ContractError::Unauthorized);
            }
        } else {
            env.storage().instance().set(&DataKey::Admin, &admin);
        }

        if threshold < 0 {
            return Err(ContractError::InvalidThreshold);
        }
        if reward_rate_bps > BPS_SCALE as u32 {
            return Err(ContractError::InvalidRate);
        }

        let config = TierConfig {
            threshold,
            reward_rate_bps,
        };
        env.storage()
            .instance()
            .set(&DataKey::TierConfig(tier), &config);
        env.events().publish(
            (REFERRAL_TIER_CONFIG_EVENT_NAME, admin),
            ReferralTierConfigured {
                tier,
                threshold,
                reward_rate_bps,
            },
        );

        Ok(())
    }

    /// Returns the configuration for a given tier.
    pub fn get_tier_config(env: Env, tier: ReferralTier) -> TierConfig {
        get_tier_config_internal(&env, tier)
    }

    /// Returns the volume threshold for a given tier.
    pub fn get_tier_threshold(env: Env, tier: ReferralTier) -> i128 {
        get_tier_config_internal(&env, tier).threshold
    }

    /// Returns the reward rate bps for a given tier.
    pub fn get_tier_reward_rate_bps(env: Env, tier: ReferralTier) -> u32 {
        get_tier_config_internal(&env, tier).reward_rate_bps
    }

    /// Returns a referrer's current tier, cumulative volume, and next tier threshold.
    /// Tiers are ratchet-only and never downgrade.
    pub fn get_referral_tier(env: Env, referrer: Address) -> ReferralTierInfo {
        let volume: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::ReferrerVolume(referrer.clone()))
            .unwrap_or(0);

        let stored_ratchet: ReferralTier = env
            .storage()
            .persistent()
            .get(&DataKey::ReferrerTier(referrer))
            .unwrap_or(ReferralTier::Bronze);

        let earned_tier = compute_tier_from_volume(&env, volume);
        let current_tier = if earned_tier > stored_ratchet {
            earned_tier
        } else {
            stored_ratchet
        };

        let next_threshold = match current_tier {
            ReferralTier::Bronze => {
                Some(get_tier_config_internal(&env, ReferralTier::Silver).threshold)
            }
            ReferralTier::Silver => {
                Some(get_tier_config_internal(&env, ReferralTier::Gold).threshold)
            }
            ReferralTier::Gold => None,
        };

        ReferralTierInfo {
            tier: current_tier,
            volume,
            next_threshold,
        }
    }

    /// Returns the cumulative referred trade volume for a referrer.
    pub fn get_referrer_volume(env: Env, referrer: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::ReferrerVolume(referrer))
            .unwrap_or(0)
    }

    /// Records trade volume for a referrer, upgrading the tier if a threshold is crossed.
    /// Emits ReferralTierUpgraded when an upgrade occurs.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::ArithmeticOverflow`
    pub fn record_trade(
        env: Env,
        referrer: Address,
        trade_volume: i128,
    ) -> Result<ReferralTier, ContractError> {
        if trade_volume <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let volume_key = DataKey::ReferrerVolume(referrer.clone());
        let current_volume: i128 = env.storage().persistent().get(&volume_key).unwrap_or(0);
        let new_volume = current_volume
            .checked_add(trade_volume)
            .ok_or(ContractError::ArithmeticOverflow)?;

        env.storage().persistent().set(&volume_key, &new_volume);

        let active_tier = maybe_upgrade_tier(&env, &referrer, new_volume);
        env.events().publish(
            (REFERRAL_TRADE_RECORDED_EVENT_NAME, referrer.clone()),
            ReferralTradeRecorded {
                referrer,
                trade_volume,
                volume: new_volume,
                tier: active_tier,
            },
        );
        Ok(active_tier)
    }

    /// Convenience alias for record_trade.
    pub fn record_trade_volume(
        env: Env,
        referrer: Address,
        trade_volume: i128,
    ) -> Result<ReferralTier, ContractError> {
        Self::record_trade(env, referrer, trade_volume)
    }

    /// Adjusts cumulative volume (e.g. For trade cancellation/refunds).
    /// Guarantees ratchet-only behavior: Tiers NEVER downgrade regardless of volume drop.
    ///
    /// # Errors
    ///
    /// - `ContractError::ArithmeticOverflow`
    /// - `ContractError::NotPositiveAmount`
    pub fn adjust_volume(
        env: Env,
        referrer: Address,
        delta: i128,
    ) -> Result<ReferralTierInfo, ContractError> {
        let volume_key = DataKey::ReferrerVolume(referrer.clone());
        let current_volume: i128 = env.storage().persistent().get(&volume_key).unwrap_or(0);
        let new_volume = current_volume
            .checked_add(delta)
            .ok_or(ContractError::ArithmeticOverflow)?;

        if new_volume < 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        env.storage().persistent().set(&volume_key, &new_volume);
        maybe_upgrade_tier(&env, &referrer, new_volume);
        env.events().publish(
            (REFERRAL_VOLUME_ADJUSTED_EVENT_NAME, referrer.clone()),
            ReferralVolumeAdjusted {
                referrer: referrer.clone(),
                delta,
                volume: new_volume,
            },
        );

        Ok(Self::get_referral_tier(env, referrer))
    }

    /// Accrues referral reward from a fee amount based on the referrer's current tier rate.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::ArithmeticOverflow`
    pub fn accrue_reward(
        env: Env,
        referrer: Address,
        fee_amount: i128,
    ) -> Result<i128, ContractError> {
        if fee_amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let tier_info = Self::get_referral_tier(env.clone(), referrer.clone());
        let rate_bps = get_tier_config_internal(&env, tier_info.tier).reward_rate_bps;

        let reward = (fee_amount
            .checked_mul(rate_bps as i128)
            .ok_or(ContractError::ArithmeticOverflow)?)
            / BPS_SCALE;

        if reward > 0 {
            let rewards_key = DataKey::ReferrerRewards(referrer.clone());
            let current_rewards: i128 = env.storage().persistent().get(&rewards_key).unwrap_or(0);
            let new_rewards = current_rewards
                .checked_add(reward)
                .ok_or(ContractError::ArithmeticOverflow)?;

            env.storage().persistent().set(&rewards_key, &new_rewards);

            env.events().publish(
                (REFERRAL_REWARD_ACCRUED_EVENT_NAME, referrer.clone()),
                ReferralRewardAccrued {
                    referrer,
                    amount: reward,
                    tier: tier_info.tier,
                    reward_rate_bps: rate_bps,
                },
            );
        }

        Ok(reward)
    }

    /// Records trade volume and accrues the referral fee in a single atomic call.
    pub fn accrue_referral_reward(
        env: Env,
        referrer: Address,
        trade_volume: i128,
        fee_amount: i128,
    ) -> Result<i128, ContractError> {
        Self::record_trade(env.clone(), referrer.clone(), trade_volume)?;
        Self::accrue_reward(env, referrer, fee_amount)
    }

    /// Calculates the potential reward for a given fee amount using the referrer's current tier rate.
    pub fn calculate_reward(env: Env, referrer: Address, fee_amount: i128) -> i128 {
        if fee_amount <= 0 {
            return 0;
        }
        let tier_info = Self::get_referral_tier(env.clone(), referrer);
        let rate_bps = get_tier_config_internal(&env, tier_info.tier).reward_rate_bps;
        (fee_amount * rate_bps as i128) / BPS_SCALE
    }

    /// Returns accumulated referral rewards for a referrer.
    pub fn get_referral_earnings(env: Env, referrer: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::ReferrerRewards(referrer))
            .unwrap_or(0)
    }

    /// Referrer claims all accumulated rewards, resetting the pending balance to 0.
    ///
    /// # Authorization
    ///
    /// `referrer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoRewardsPending`
    pub fn claim_referral_rewards(env: Env, referrer: Address) -> Result<i128, ContractError> {
        referrer.require_auth();

        let rewards_key = DataKey::ReferrerRewards(referrer.clone());
        let amount: i128 = env.storage().persistent().get(&rewards_key).unwrap_or(0);
        if amount <= 0 {
            return Err(ContractError::NoRewardsPending);
        }

        env.storage().persistent().set(&rewards_key, &0i128);

        env.events().publish(
            (REFERRAL_REWARDS_CLAIMED_EVENT_NAME, referrer.clone()),
            ReferralRewardsClaimed { referrer, amount },
        );

        Ok(amount)
    }

    /// Claims the pending referral reward of `referrer` and returns the amount. Returns 0 when
    /// nothing is claimable.
    ///
    /// # Authorization
    ///
    /// `referrer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoRewardsPending`
    ///
    /// # Events
    ///
    /// Emits `ref_clm`.
    pub fn claim_referral(env: Env, referrer: Address) -> Result<i128, ContractError> {
        referrer.require_auth();
        let entry_key = DataKey::RewardEntry(referrer.clone());
        let entry: ReferralRewardEntry =
            env.storage()
                .persistent()
                .get(&entry_key)
                .unwrap_or(ReferralRewardEntry {
                    amount: 0,
                    claim_by_ledger: 0,
                });
        if entry.amount <= 0 || entry.claim_by_ledger <= env.ledger().sequence() {
            return Err(ContractError::NoRewardsPending);
        }
        env.storage().persistent().remove(&entry_key);
        env.storage()
            .persistent()
            .set(&DataKey::RewardBalance(referrer.clone()), &0i128);
        env.events().publish(
            (REFERRAL_REWARDS_CLAIMED_EVENT_NAME, referrer.clone()),
            ReferralRewardsClaimed {
                referrer,
                amount: entry.amount,
            },
        );
        Ok(entry.amount)
    }

    /// Reserved for sweeping referral rewards whose claim window has passed. The storage layout
    /// keeps no index of reward entries, so for now it only checks the admin and always returns 0.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    pub fn sweep_expired(env: Env, admin: Address) -> Result<i128, ContractError> {
        admin.require_auth();
        if let Some(stored) = env
            .storage()
            .instance()
            .get::<DataKey, Address>(&DataKey::Admin)
        {
            if stored != admin {
                return Err(ContractError::Unauthorized);
            }
        }
        // Sweep-all requires an index, which this storage layout does not retain.
        let swept = 0i128;
        env.events()
            .publish((REFERRAL_SWEPT_EVENT_NAME, admin), swept);
        Ok(swept)
    }
}

/// Internal helper: Reads tier config from instance storage, falling back to canonical defaults.
fn get_tier_config_internal(env: &Env, tier: ReferralTier) -> TierConfig {
    if let Some(config) = env.storage().instance().get(&DataKey::TierConfig(tier)) {
        config
    } else {
        match tier {
            ReferralTier::Bronze => TierConfig {
                threshold: DEFAULT_BRONZE_THRESHOLD,
                reward_rate_bps: DEFAULT_BRONZE_BPS,
            },
            ReferralTier::Silver => TierConfig {
                threshold: DEFAULT_SILVER_THRESHOLD,
                reward_rate_bps: DEFAULT_SILVER_BPS,
            },
            ReferralTier::Gold => TierConfig {
                threshold: DEFAULT_GOLD_THRESHOLD,
                reward_rate_bps: DEFAULT_GOLD_BPS,
            },
        }
    }
}

/// Computes the earned tier from cumulative trade volume.
fn compute_tier_from_volume(env: &Env, volume: i128) -> ReferralTier {
    let gold_threshold = get_tier_config_internal(env, ReferralTier::Gold).threshold;
    let silver_threshold = get_tier_config_internal(env, ReferralTier::Silver).threshold;

    if volume >= gold_threshold {
        ReferralTier::Gold
    } else if volume >= silver_threshold {
        ReferralTier::Silver
    } else {
        ReferralTier::Bronze
    }
}

/// Checks if a new volume qualifies for a tier upgrade.
/// Ratchet-only: Tiers never downgrade. Emits ReferralTierUpgraded on upgrade.
fn maybe_upgrade_tier(env: &Env, referrer: &Address, volume: i128) -> ReferralTier {
    let tier_key = DataKey::ReferrerTier(referrer.clone());
    let stored_tier: ReferralTier = env
        .storage()
        .persistent()
        .get(&tier_key)
        .unwrap_or(ReferralTier::Bronze);

    let earned_tier = compute_tier_from_volume(env, volume);

    if earned_tier > stored_tier {
        env.storage().persistent().set(&tier_key, &earned_tier);
        let rate_bps = get_tier_config_internal(env, earned_tier).reward_rate_bps;

        env.events().publish(
            (REFERRAL_TIER_UPGRADED_EVENT_NAME, referrer.clone()),
            ReferralTierUpgraded {
                referrer: referrer.clone(),
                old_tier: stored_tier,
                new_tier: earned_tier,
                volume,
                reward_rate_bps: rate_bps,
            },
        );

        earned_tier
    } else {
        stored_tier
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Events},
        Env,
    };

    #[test]
    fn test_initialisation() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        assert!(!client.get_initialised());
        client.init();
        assert!(client.get_initialised());
    }

    #[test]
    fn test_double_initialisation() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        client.init();
        let result = client.try_init();
        assert_eq!(result, Err(Ok(ContractError::AlreadyInitialised)));
    }

    #[test]
    fn test_record_first_trade() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let user = Address::generate(&env);
        assert!(client.record_first_trade(&user));
        assert!(!client.record_first_trade(&user));
    }

    #[test]
    fn test_default_tier_is_bronze() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);
        let info = client.get_referral_tier(&referrer);

        assert_eq!(info.tier, ReferralTier::Bronze);
        assert_eq!(info.volume, 0);
        assert_eq!(info.next_threshold, Some(DEFAULT_SILVER_THRESHOLD));
    }

    #[test]
    fn test_tier_computed_from_cumulative_volume() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);

        // Sub-silver volume stays Bronze
        client.record_trade(&referrer, &50_000);
        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Bronze);
        assert_eq!(info.volume, 50_000);
        assert_eq!(info.next_threshold, Some(DEFAULT_SILVER_THRESHOLD));

        // Reaching silver threshold upgrades to Silver
        client.record_trade(&referrer, &50_000);
        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Silver);
        assert_eq!(info.volume, 100_000);
        assert_eq!(info.next_threshold, Some(DEFAULT_GOLD_THRESHOLD));

        // Volume between silver and gold stays Silver
        client.record_trade(&referrer, &400_000);
        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Silver);
        assert_eq!(info.volume, 500_000);
        assert_eq!(info.next_threshold, Some(DEFAULT_GOLD_THRESHOLD));

        // Crossing gold threshold upgrades to Gold
        client.record_trade(&referrer, &500_000);
        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Gold);
        assert_eq!(info.volume, 1_000_000);
        assert_eq!(info.next_threshold, None);
    }

    #[test]
    fn test_tier_direct_jump_from_bronze_to_gold() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);
        // Single trade of 2,000,000 jumps directly to Gold
        let tier = client.record_trade(&referrer, &2_000_000);
        assert_eq!(tier, ReferralTier::Gold);

        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Gold);
        assert_eq!(info.volume, 2_000_000);
        assert_eq!(info.next_threshold, None);
    }

    #[test]
    fn test_tiers_never_downgrade_regardless_of_volume_drop() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);
        client.record_trade(&referrer, &1_500_000);

        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Gold);

        // Volume drops below gold and below silver via adjustment (e.g. Refund/cancellation)
        client.adjust_volume(&referrer, &-1_450_000);
        let info_after = client.get_referral_tier(&referrer);

        assert_eq!(info_after.volume, 50_000);
        // Ratchet-only: Tier remains Gold even with volume at 50,000!
        assert_eq!(info_after.tier, ReferralTier::Gold);
        assert_eq!(info_after.next_threshold, None);
    }

    #[test]
    fn test_reward_rate_applied_correctly_per_tier_on_accrual() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);
        let fee = 10_000i128;

        // Bronze tier: 500 bps = 5% of 10,000 = 500
        let reward1 = client.accrue_reward(&referrer, &fee);
        assert_eq!(reward1, 500);
        assert_eq!(client.get_referral_earnings(&referrer), 500);

        // Upgrade to Silver
        client.record_trade(&referrer, &100_000);
        // Silver tier: 1000 bps = 10% of 10,000 = 1000
        let reward2 = client.accrue_reward(&referrer, &fee);
        assert_eq!(reward2, 1_000);
        assert_eq!(client.get_referral_earnings(&referrer), 1_500);

        // Upgrade to Gold
        client.record_trade(&referrer, &900_000);
        // Gold tier: 1500 bps = 15% of 10,000 = 1500
        let reward3 = client.accrue_reward(&referrer, &fee);
        assert_eq!(reward3, 1_500);
        assert_eq!(client.get_referral_earnings(&referrer), 3_000);
    }

    #[test]
    fn test_accrue_referral_reward_combined_flow() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);

        // Trade volume: 150_000 (crosses Silver threshold)
        // Fee: 20_000
        // Because volume crosses Silver before reward calculation, Silver rate (10%) applies: 2,000
        let reward = client.accrue_referral_reward(&referrer, &150_000, &20_000);
        assert_eq!(reward, 2_000);
        assert_eq!(client.get_referral_earnings(&referrer), 2_000);

        let tier_info = client.get_referral_tier(&referrer);
        assert_eq!(tier_info.tier, ReferralTier::Silver);
        assert_eq!(tier_info.volume, 150_000);
    }

    #[test]
    fn test_claim_referral_rewards() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);
        client.accrue_reward(&referrer, &10_000);

        assert_eq!(client.get_referral_earnings(&referrer), 500);
        let claimed = client.claim_referral_rewards(&referrer);
        assert_eq!(claimed, 500);
        assert_eq!(client.get_referral_earnings(&referrer), 0);

        // Second claim fails when no rewards pending
        let err = client.try_claim_referral_rewards(&referrer);
        assert_eq!(err, Err(Ok(ContractError::NoRewardsPending)));
    }

    #[test]
    fn test_custom_tier_configuration() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let referrer = Address::generate(&env);

        // Custom config: Silver at 50,000 volume with 2,000 bps (20%)
        client.set_tier_config(&admin, &ReferralTier::Silver, &50_000, &2_000);

        let cfg = client.get_tier_config(&ReferralTier::Silver);
        assert_eq!(cfg.threshold, 50_000);
        assert_eq!(cfg.reward_rate_bps, 2_000);

        // 50,000 now unlocks Silver
        client.record_trade(&referrer, &50_000);
        let info = client.get_referral_tier(&referrer);
        assert_eq!(info.tier, ReferralTier::Silver);

        // Reward uses 2,000 bps (20%)
        let reward = client.accrue_reward(&referrer, &10_000);
        assert_eq!(reward, 2_000);
    }

    #[test]
    fn test_input_validations() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let referrer = Address::generate(&env);

        // Zero or negative trade volume
        assert_eq!(
            client.try_record_trade(&referrer, &0),
            Err(Ok(ContractError::NotPositiveAmount))
        );
        assert_eq!(
            client.try_record_trade(&referrer, &-100),
            Err(Ok(ContractError::NotPositiveAmount))
        );

        // Zero or negative fee
        assert_eq!(
            client.try_accrue_reward(&referrer, &0),
            Err(Ok(ContractError::NotPositiveAmount))
        );
        assert_eq!(
            client.try_accrue_reward(&referrer, &-50),
            Err(Ok(ContractError::NotPositiveAmount))
        );

        // Negative threshold
        assert_eq!(
            client.try_set_tier_config(&admin, &ReferralTier::Silver, &-1, &1000),
            Err(Ok(ContractError::InvalidThreshold))
        );

        // Rate > 10,000 bps
        assert_eq!(
            client.try_set_tier_config(&admin, &ReferralTier::Silver, &100_000, &10_001),
            Err(Ok(ContractError::InvalidRate))
        );
    }

    #[test]
    fn test_tier_upgrade_emits_event() {
        use soroban_sdk::TryFromVal;

        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);

        let referrer = Address::generate(&env);

        // Sub-threshold trade does not trigger tier upgrade, so no tier_upg event
        client.record_trade(&referrer, &50_000);
        let mut count = 0;
        for (_, topics, _) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(REFERRAL_TIER_UPGRADED_EVENT_NAME) {
                    count += 1;
                }
            }
        }
        assert_eq!(count, 0);

        // Crossing Silver threshold triggers upgrade and emits ReferralTierUpgraded
        client.record_trade(&referrer, &50_000);
        let mut matching = soroban_sdk::Vec::new(&env);
        for (_, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(REFERRAL_TIER_UPGRADED_EVENT_NAME) {
                    if let Ok(event) = ReferralTierUpgraded::try_from_val(&env, &data) {
                        matching.push_back(event);
                    }
                }
            }
        }

        assert_eq!(matching.len(), 1);
        let event = matching.get(0).unwrap();
        assert_eq!(event.referrer, referrer);
        assert_eq!(event.old_tier, ReferralTier::Bronze);
        assert_eq!(event.new_tier, ReferralTier::Silver);
        assert_eq!(event.volume, 100_000);
        assert_eq!(event.reward_rate_bps, DEFAULT_SILVER_BPS);

        // Upgrading to Gold emits an upgrade event for the latest invocation
        client.record_trade(&referrer, &900_000);
        let mut gold_matching = soroban_sdk::Vec::new(&env);
        for (_, topics, data) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(&env, &first) == Ok(REFERRAL_TIER_UPGRADED_EVENT_NAME) {
                    if let Ok(event) = ReferralTierUpgraded::try_from_val(&env, &data) {
                        gold_matching.push_back(event);
                    }
                }
            }
        }

        assert_eq!(gold_matching.len(), 1);
        let gold_event = gold_matching.get(0).unwrap();
        assert_eq!(gold_event.referrer, referrer);
        assert_eq!(gold_event.old_tier, ReferralTier::Silver);
        assert_eq!(gold_event.new_tier, ReferralTier::Gold);
        assert_eq!(gold_event.volume, 1_000_000);
        assert_eq!(gold_event.reward_rate_bps, DEFAULT_GOLD_BPS);
    }

    fn event_topic_count(env: &Env, name: Symbol) -> u32 {
        use soroban_sdk::TryFromVal;
        let mut count = 0;
        for (_, topics, _) in env.events().all().iter() {
            if let Some(first) = topics.get(0) {
                if Symbol::try_from_val(env, &first) == Ok(name.clone()) {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn test_init_with_admin_and_set_admin_emit_events() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let new_admin = Address::generate(&env);

        client.init_with_admin(&admin);
        assert_eq!(
            event_topic_count(&env, REFERRAL_INIT_WITH_ADMIN_EVENT_NAME),
            1
        );

        client.set_admin(&new_admin);
        assert_eq!(event_topic_count(&env, REFERRAL_ADMIN_SET_EVENT_NAME), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        use soroban_sdk::TryFromVal;
        let previous = Option::<Address>::try_from_val(&env, &data).unwrap();
        assert_eq!(previous, Some(admin));
    }

    #[test]
    fn test_register_referral_emits_event_once_via_wrapper() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);
        let wallet = Address::generate(&env);
        let referrer = Address::generate(&env);

        client.register_referrer(&wallet, &referrer);
        assert_eq!(event_topic_count(&env, REFERRAL_REGISTERED_EVENT_NAME), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        use soroban_sdk::TryFromVal;
        let event = ReferralRegistered::try_from_val(&env, &data).unwrap();
        assert_eq!(event.wallet, wallet);
        assert_eq!(event.referrer, referrer);
    }

    #[test]
    fn test_record_first_trade_emits_event_only_once() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);
        let wallet = Address::generate(&env);

        assert!(client.record_first_trade(&wallet));
        assert_eq!(event_topic_count(&env, REFERRAL_FIRST_TRADE_EVENT_NAME), 1);
        assert!(!client.record_first_trade(&wallet));
        assert_eq!(event_topic_count(&env, REFERRAL_FIRST_TRADE_EVENT_NAME), 0);
    }

    #[test]
    fn test_tier_config_trade_adjust_and_sweep_emit_events() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let referrer = Address::generate(&env);

        client.set_tier_config(&admin, &ReferralTier::Silver, &50_000, &2_000);
        assert_eq!(event_topic_count(&env, REFERRAL_TIER_CONFIG_EVENT_NAME), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        use soroban_sdk::TryFromVal;
        let event = ReferralTierConfigured::try_from_val(&env, &data).unwrap();
        assert_eq!(event.threshold, 50_000);
        assert_eq!(event.reward_rate_bps, 2_000);

        // Sub-threshold trade: trade event, no tier upgrade event.
        client.record_trade(&referrer, &10_000);
        assert_eq!(
            event_topic_count(&env, REFERRAL_TRADE_RECORDED_EVENT_NAME),
            1
        );
        assert_eq!(
            event_topic_count(&env, REFERRAL_TIER_UPGRADED_EVENT_NAME),
            0
        );
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        let event = ReferralTradeRecorded::try_from_val(&env, &data).unwrap();
        assert_eq!((event.trade_volume, event.volume), (10_000, 10_000));

        client.adjust_volume(&referrer, &-4_000);
        assert_eq!(
            event_topic_count(&env, REFERRAL_VOLUME_ADJUSTED_EVENT_NAME),
            1
        );
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        let event = ReferralVolumeAdjusted::try_from_val(&env, &data).unwrap();
        assert_eq!((event.delta, event.volume), (-4_000, 6_000));

        let swept = client.sweep_expired(&admin);
        assert_eq!(swept, 0);
        assert_eq!(event_topic_count(&env, REFERRAL_SWEPT_EVENT_NAME), 1);
        let (_, _, data) = env
            .events()
            .all()
            .get(env.events().all().len() - 1)
            .unwrap();
        assert_eq!(i128::try_from_val(&env, &data).unwrap(), 0);
    }

    #[test]
    fn test_failed_calls_emit_no_event() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReferralContract, ());
        let client = ReferralContractClient::new(&env, &contract_id);
        let wallet = Address::generate(&env);
        let referrer = Address::generate(&env);

        client.register_referral(&wallet, &referrer);
        // Self-referral fails and must not emit a registration event.
        let result = client.try_register_referral(&wallet, &wallet);
        assert_eq!(result, Err(Ok(ContractError::SelfReferral)));
        assert_eq!(event_topic_count(&env, REFERRAL_REGISTERED_EVENT_NAME), 0);

        let result = client.try_record_trade(&referrer, &0);
        assert_eq!(result, Err(Ok(ContractError::NotPositiveAmount)));
        assert_eq!(
            event_topic_count(&env, REFERRAL_TRADE_RECORDED_EVENT_NAME),
            0
        );
    }
}
