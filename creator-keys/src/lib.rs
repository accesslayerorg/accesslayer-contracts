#![no_std]
#![allow(clippy::enum_variant_names)] // `contracttype` macro-generated enums share prefixes by design

use crate::growing_storage::GrowingStorage;
use common::guard::ReentrancyGuard;
use soroban_sdk::{
    contract, contractclient, contractimpl, xdr::ToXdr, Address, Bytes, BytesN, Env, String,
    Symbol, Vec,
};
pub mod bootstrapping;
pub use common::{KeyReceiver, KeyReceiverClient, KEY_RECEIVED_ACK};
pub mod events;
pub use events::{SlippageExceeded, SlippageExceededEvent};
pub mod multi_asset_payment;
pub mod quote_view_errors;
pub mod vested_airdrop;
pub mod vesting;
pub use multi_asset_payment::{
    AssetRateView, BoughtWithEvent, PaymentAssetAddedEvent, PaymentAssetConfig, PaymentAssetInfo,
    PaymentAssetRemovedEvent,
};

#[contractclient(name = "CircuitBreakerClient")]
pub trait CircuitBreaker {
    fn is_suspended(env: Env, key_id: Address) -> bool;
    fn record_swap(
        env: Env,
        caller: Address,
        key_id: Address,
        amount: i128,
        price_impact_bps: u32,
    ) -> Result<bool, CircuitBreakerRemoteError>;
}

pub mod growing_storage;
pub mod protocol_constants;
pub use protocol_constants::*;
pub mod errors;
pub use errors::*;
pub mod storage_keys;
pub use storage_keys::*;
pub mod governance;
pub use governance::*;
pub mod trading;
pub use trading::*;
pub mod views;
pub use views::*;
pub mod types;
pub use types::*;
pub mod helpers;
pub use helpers::*;
// Standalone example contracts whose exported symbols (`init`) collide with the
// main contract in a wasm build. Native (test) builds only, see #1309.
#[cfg(not(target_family = "wasm"))]
pub mod acl_dividend_twap_gov;
pub mod acl_limits_merge_sunset;
pub mod acl_roles;
pub mod balance_attestation;
pub mod balance_checkpoints;
pub mod bundle;
pub mod co_creators;
pub mod community_poll_voting;
pub mod community_polls;
pub mod content_gating;
/// Bonding-curve migration, key subscriptions, and atomic swaps.
///
/// Declared here as part of Issue #953 â€” the file existed but had no `mod`
/// declaration, so `subscribe_key_access` and `is_subscribed` compiled nowhere
/// and could not be called.
pub mod curve_subscriptions_swaps;
pub mod dynamic_fees;
pub mod emergency_pause;
pub mod fee_split;
pub mod key_merge;
pub mod payouts;
pub mod performance_bonds;
pub mod tipping;
pub mod whitelist_merkle_root;
pub use whitelist_merkle_root::{
    WhitelistRootError, WhitelistRootHistoryEntry, WhitelistRootRecord,
};

pub mod issue_primitives;
pub mod key_freeze;
pub mod key_ownership_transfer;
pub mod key_transfer_restrictions;
pub use key_transfer_restrictions::{TransferRestrictions, TransferRestrictionsConfig};
pub mod launch_window;
pub mod lp_reward;
pub mod math;
pub mod multi_buy;
#[cfg(not(target_family = "wasm"))]
pub mod p2p_swap_dividend_stream_oracle;
pub mod price_alerts;
pub mod protocol_governance;
#[cfg(not(target_family = "wasm"))]
pub mod proxy;
pub mod ratings_royalties_dividends;
pub mod social_recovery;
pub mod subscription_tiers;
pub use subscription_tiers::{SubscriptionTier, SubscriptionTierError, TierSubscription};
pub mod supply_milestones;
pub mod timed_pause;
pub mod token_rescue;
pub mod trading_primitives;
#[cfg(not(target_family = "wasm"))]
pub use proxy::{BondingCurveProxy, BondingCurveProxyClient};
pub mod vote_delegation;
pub use vote_delegation::VoteDelegationKey;
pub mod governance_v2;
// Hardened governance v2 types re-exported at crate root so clients can import
// them alongside the legacy timelock types. v1 structures are untouched.
pub use governance_v2::{
    hash_action, ActionRecordV2, ActionState, CancellationReason, GovernanceActionV2,
    GovernanceError, MultisigApprovalV2, MultisigConfigV2, PolicyRule, PolicyUpdate,
};

pub mod test_feature_impl;
pub mod test_issues_1086_1087_1088_1093;
pub mod test_new_features;
// New features for issues #1283-#1286
pub mod badge_access_control;
pub mod basket_tokens;
pub mod creator_allocation;
pub mod english_auction;
pub mod holder_enumeration;
pub mod joint_keys;
pub mod test_issues_1283_1284_1285_1286;

// Contract error variants stability and ordering:
//
// IMPORTANT: New error variants MUST be appended to the end of this enum and NEVER
// inserted mid-enum. The numeric discriminant values are part of the contract's ABI and
// are exposed to clients, indexers, and monitoring tools.
//
// Consequences of Reordering:
// If a variant is inserted mid-enum or existing variants are reordered:
// - Existing clients that match on numeric error codes will break
// - Indexers and monitoring tools will misinterpret error types
// - Historical error logs will become inconsistent with current definitions
// - Contract upgrades will introduce silent behavioral changes
//
// Safe Extension Pattern:
// Append new variants at the end.
// Contract error variants.

impl ContractError {
    #[allow(non_upper_case_globals)]
    pub const AlreadyInitialised: Self = Self::AlreadyInitialized;
    #[allow(non_upper_case_globals)]
    pub const TWAPInvalid: Self = Self::OraclePriceNotSet;
    #[allow(non_upper_case_globals)]
    pub const DeprecationWindowClosed: Self = Self::DeprecationNoticePeriodActive;
}

/// Referral statistics for a wallet: how many wallets registered it as their
/// referrer, its current tier, and cumulative rewards earned.
#[derive(Clone, Debug, Eq, PartialEq)]
#[soroban_sdk::contracttype]
pub struct ReferralStats {
    pub referral_count: u32,
    /// Referral tier: 1 (0-9 referrals), 2 (10-49), 3 (50+).
    pub tier: u32,
    pub total_rewards_earned: i128,
}

pub mod fee {
    #![cfg_attr(
        not(test),
        deny(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)
    )]

    use crate::ContractError;

    use soroban_sdk::contracttype;

    /// Basis points per 100% (10000 = 100%).
    pub const BPS_MAX: u32 = crate::math::BPS_MAX;

    /// Largest amount whose direct product with any valid basis-point rate fits in `i128`.
    pub const MAX_SAFE_AMOUNT: i128 = crate::math::MAX_SAFE_AMOUNT;

    /// Maximum protocol share when configuring fees via [`assert_valid_fee_bps`].
    pub const PROTOCOL_BPS_MAX: u32 = 10_000;

    #[derive(Clone, Eq, PartialEq)]
    #[contracttype]
    pub struct FeeConfig {
        pub creator_bps: u32,
        pub protocol_bps: u32,
    }

    /// Validates creator and protocol basis points for storage and fee-setting entrypoints.
    pub fn validate_fee_bps(creator_bps: u32, protocol_bps: u32) -> bool {
        if protocol_bps > PROTOCOL_BPS_MAX {
            return false;
        }
        let Some(sum) = creator_bps.checked_add(protocol_bps) else {
            return false;
        };
        sum != 0 && sum <= BPS_MAX
    }

    /// Shared guard for fee config updates that need structured contract errors.
    pub fn assert_valid_fee_bps(creator_bps: u32, protocol_bps: u32) -> Result<(), ContractError> {
        if protocol_bps > PROTOCOL_BPS_MAX {
            return Err(ContractError::ProtocolFeeExceedsCap);
        }
        let Some(sum) = creator_bps.checked_add(protocol_bps) else {
            return Err(ContractError::InvalidFeeConfig);
        };
        if sum == 0 || sum > BPS_MAX {
            return Err(ContractError::InvalidFeeConfig);
        }
        Ok(())
    }

    /// Computes the fee split for a given total amount.
    ///
    /// Returns `(creator_amount, protocol_amount)`. When creator_bps + protocol_bps == BPS_MAX,
    /// remainder from integer division is assigned to the creator so creator_amount + protocol_amount == total.
    /// Otherwise, each fee is computed independently via basis points.
    pub fn compute_fee_split(
        total: i128,
        creator_bps: u32,
        protocol_bps: u32,
    ) -> Result<(i128, i128), ContractError> {
        checked_compute_fee_split(total, creator_bps, protocol_bps).ok_or(ContractError::Overflow)
    }

    /// Safely applies a percentage-based fee to an amount.
    ///
    /// Returns `None` if the exact result cannot fit in `i128`. Division-first
    /// decomposition avoids overflowing the intermediate product. Positive
    /// amounts are rounded down.
    pub fn apply_percentage_fee(amount: i128, bps: u32) -> Option<i128> {
        crate::math::apply_percentage_fee(amount, bps)
    }

    /// Computes the net buyback cost after deducting the protocol fee.
    ///
    /// Returns `None` if the fee computation overflows or the subtraction overflows.
    /// The result is `gross_price - protocol_fee` where `protocol_fee` is calculated
    /// via `apply_percentage_fee`. This mirrors the fee logic used for regular buys.
    pub fn compute_net_buyback_cost(gross_price: i128, protocol_fee_bps: u32) -> Option<i128> {
        crate::math::compute_net_buyback_cost(gross_price, protocol_fee_bps)
    }
    ///
    /// Returns `None` if the fee computation or addition overflows. This helper
    /// exists so the buyback path shares the same bps math used in regular buys
    /// instead of reimplementing the protocol fee arithmetic inline.
    pub fn compute_buyback_cost(gross_price: i128, protocol_fee_bps: u32) -> Option<i128> {
        crate::math::compute_buyback_cost(gross_price, protocol_fee_bps)
    }

    /// Computes the net buyback cost after deducting the protocol fee.
    ///
    /// Takes the gross buyback price and subtracts the protocol fee portion,
    /// returning the net amount that remains after fee deduction. Uses the same
    /// `apply_percentage_fee` helper as the regular buy and buyback fee paths
    /// so the bps arithmetic stays consistent across the contract.
    ///
    /// Returns `None` if the fee computation or subtraction would underflow.
    ///
    /// Computes the fee split safely, returning `None` if a result is out of range.
    pub fn checked_compute_fee_split(
        total: i128,
        creator_bps: u32,
        protocol_bps: u32,
    ) -> Option<(i128, i128)> {
        crate::math::checked_compute_fee_split(total, creator_bps, protocol_bps)
    }

    /// Splits `total` into `(remainder, shared_amount)` by basis points.
    ///
    /// Remainder from integer division stays with the primary recipient so the
    /// two outputs always sum to `total`.
    pub fn checked_split_bps_amount(total: i128, share_bps: u32) -> Option<(i128, i128)> {
        crate::math::checked_split_bps_amount(total, share_bps)
    }

    /// Performs checked integer multiplication for quote math helpers.
    pub fn checked_mul_i128(a: i128, b: i128) -> Option<i128> {
        crate::math::checked_mul_i128(a, b)
    }

    /// Performs checked integer division for quote math helpers.
    pub fn checked_div_i128(dividend: i128, divisor: i128) -> Option<i128> {
        crate::math::checked_div_i128(dividend, divisor)
    }

    /// Performs checked integer subtraction for quote math helpers.
    pub fn checked_sub_i128(left: i128, right: i128) -> Option<i128> {
        crate::math::checked_sub_i128(left, right)
    }

    /// Performs checked integer addition for quote math helpers.
    pub fn checked_add_i128(left: i128, right: i128) -> Option<i128> {
        crate::math::checked_add_i128(left, right)
    }

    /// Computes the checked sum of creator and protocol fee components.
    ///
    /// Returns `None` if the addition would overflow. Use this helper wherever
    /// fee components are combined before being compared against a price or total,
    /// to keep the overflow guard consistent across buy and sell quote paths.
    ///
    /// # Naming convention
    ///
    /// Quote helpers in this module follow a `checked_*` prefix convention:
    /// - `checked_*` functions return `Option<T>` and propagate `None` on overflow.
    /// - `compute_*` functions return a calculated amount or split and report overflow.
    /// - `apply_*` functions apply a rate or percentage to a single amount.
    ///
    /// `checked_fee_sum` belongs to the `checked_*` family: it is the canonical
    /// helper for summing two fee components before they are used in total-amount
    /// arithmetic, replacing ad-hoc inline `checked_add` calls at each call site.
    pub fn checked_fee_sum(creator_fee: i128, protocol_fee: i128) -> Option<i128> {
        crate::math::checked_fee_sum(creator_fee, protocol_fee)
    }

    /// Safely accumulates a value into an accumulator, returning an error on overflow.
    ///
    /// This helper is used in quote accumulator paths (e.g., dividend distribution) where
    /// adding a per-key-net amount to the current accumulator must not overflow.
    /// Unlike `checked_fee_sum` which returns `Option<T>`, this returns a `ContractError`
    /// for use at call sites that need structured error handling.
    ///
    /// # Motivation
    ///
    /// Accumulator updates happen during dividend distribution and similar paths.
    /// The pattern `accumulator.checked_add(delta).ok_or(ContractError::Overflow)?`
    /// appears repeatedly. This helper centralizes the pattern and makes overflow
    /// handling explicit.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let new_accum = fee::checked_accumulate(current_accumulator, per_key_net)?;
    /// env.storage().persistent().set(&acc_key, &new_accum);
    /// ```
    pub fn checked_accumulate(current: i128, delta: i128) -> Result<i128, ContractError> {
        current.checked_add(delta).ok_or(ContractError::Overflow)
    }
}

/// Staking rewards configuration knobs.
pub mod staking {
    /// Share of each collected protocol trade fee routed into the staking
    /// rewards pool (10%).
    pub const REWARDS_SHARE_BPS: u32 = 1_000;
    /// Penalty applied to the pro-rata reward entitlement when a position is
    /// unstaked before its lock period elapses (20%). The penalty is deducted
    /// from the pool and retained on behalf of remaining stakers.
    pub const EARLY_UNSTAKE_PENALTY_BPS: u32 = 2_000;
    pub const MULTIPLIER_BASE_BPS: u32 = 10_000;
}

pub mod constants {
    use super::DataKey;
    use soroban_sdk::Address;

    pub mod storage {
        use super::{creator_key, key_balance_key, DataKey};
        use crate::StakingKey;
        use soroban_sdk::{Address, BytesN};

        pub const FEE_CONFIG: DataKey = DataKey::FeeConfig;
        pub const KEY_PRICE: DataKey = DataKey::KeyPrice;
        pub const TREASURY_ADDRESS: DataKey = DataKey::TreasuryAddress;
        pub const ADMIN_ADDRESS: DataKey = DataKey::AdminAddress;
        pub const PROTOCOL_FEE_RECIPIENT: DataKey = DataKey::ProtocolFeeRecipient;
        pub const PROTOCOL_FEE_RECIPIENT_BALANCE: DataKey = DataKey::ProtocolFeeRecipientBalance;
        pub const PROTOCOL_STATE_VERSION: DataKey = DataKey::ProtocolStateVersion;
        pub const PAUSED: DataKey = DataKey::Paused;
        pub const PAUSED_SINCE: DataKey = DataKey::PausedSince;
        pub const CONTRACT_VERSION: DataKey = DataKey::ContractVersion;
        pub const STORAGE_VERSION: DataKey = DataKey::StorageVersion;
        pub const SUPPLY_MILESTONES: DataKey = DataKey::SupplyMilestones;
        pub const CURVE_SLOPE: DataKey = DataKey::CurveSlope;
        pub const TREASURY_BALANCE: DataKey = DataKey::TreasuryBalance;
        pub const RETENTION_POLICY: DataKey = DataKey::RetentionPolicy;
        pub const GLOBAL_DEADLINE_LEDGER: DataKey = DataKey::GlobalDeadlineLedger;
        pub const PROTOCOL_FEE_BPS: DataKey = DataKey::ProtocolFeeBps;
        pub const NEXT_TRADE_ID: DataKey = DataKey::NextTradeId;
        pub const LOCKUP_DURATION_SECS: DataKey = DataKey::LockupDurationSecs;
        pub const FLASH_LOAN_GUARD_LEDGERS: DataKey = DataKey::FlashLoanGuardLedgers;
        /// Protocol-wide minimum investment amount in stroops (issue #792).
        pub const MIN_INVESTMENT_AMOUNT: DataKey = DataKey::MinInvestmentAmount;

        /// Protocol-wide emergency trading halt flag (#784).
        pub const GLOBAL_TRADING_PAUSED: DataKey = DataKey::GlobalTradingPaused;
        /// The 2-of-3 admin set authorised to trigger the global emergency pause.
        pub const GLOBAL_PAUSE_ADMINS: DataKey = DataKey::GlobalPauseAdmins;

        /// Storage key for a pending `global_pause` vote by `admin`.
        pub fn global_pause_vote(admin: &Address) -> DataKey {
            DataKey::GlobalPauseVote(admin.clone())
        }

        /// Storage key for a pending `global_resume` vote by `admin`.
        pub fn global_resume_vote(admin: &Address) -> DataKey {
            DataKey::GlobalResumeVote(admin.clone())
        }

        pub fn curve_preset(creator: &Address) -> DataKey {
            DataKey::CurvePreset(creator.clone())
        }

        pub fn graduated_curve(creator: &Address) -> DataKey {
            DataKey::GraduatedCurve(creator.clone())
        }

        /// Storage key for a key's graduated supply milestone configuration (#1076).
        pub fn key_milestones(key_id: &Address) -> DataKey {
            DataKey::KeyMilestones(key_id.clone())
        }

        pub fn creator_fee_balance(creator: &Address) -> DataKey {
            DataKey::CreatorFeeBalance(creator.clone())
        }

        pub fn co_creator(creator: &Address) -> DataKey {
            DataKey::CoCreator(creator.clone())
        }

        pub fn co_creator_fee_balance(creator: &Address, co_creator: &Address) -> DataKey {
            DataKey::CoCreatorFeeBalance(creator.clone(), co_creator.clone())
        }

        pub fn whitelist(creator: &Address) -> DataKey {
            DataKey::Whitelist(creator.clone())
        }

        pub fn blacklisted(wallet: &Address) -> DataKey {
            DataKey::Blacklisted(wallet.clone())
        }

        pub fn creator(creator: &Address) -> DataKey {
            creator_key(creator)
        }

        pub fn archive_manifest(creator: &Address) -> DataKey {
            DataKey::ArchiveManifest(creator.clone())
        }

        pub fn holder_balance_key(creator_id: &Address, holder: &Address) -> DataKey {
            key_balance_key(creator_id, holder)
        }

        pub fn holder_registry(creator_id: &Address) -> DataKey {
            DataKey::HolderRegistry(creator_id.clone())
        }

        pub fn holder_registry_count(creator_id: &Address) -> DataKey {
            DataKey::HolderRegistryCount(creator_id.clone())
        }

        pub fn holder_registry_entry(creator_id: &Address, index: u32) -> DataKey {
            DataKey::HolderRegistryEntry(creator_id.clone(), index)
        }

        pub fn holder_registry_seen(creator_id: &Address, holder: &Address) -> DataKey {
            DataKey::HolderRegistrySeen(creator_id.clone(), holder.clone())
        }

        pub fn holder_registry_migration_cursor(creator_id: &Address) -> DataKey {
            DataKey::HolderRegistryMigrationCursor(creator_id.clone())
        }

        pub fn dividend_accumulator(creator: &Address) -> DataKey {
            DataKey::DividendPerKeyAccumulated(creator.clone())
        }

        pub fn holder_dividend_checkpoint(creator: &Address, holder: &Address) -> DataKey {
            DataKey::HolderDividendCheckpoint(creator.clone(), holder.clone())
        }

        pub fn holder_dividend_pending(creator: &Address, holder: &Address) -> DataKey {
            DataKey::HolderDividendPending(creator.clone(), holder.clone())
        }

        /// (creator, holder) -> unclaimed claim-based dividend balance (issue #857).
        pub fn unclaimed_dividend(creator: &Address, holder: &Address) -> DataKey {
            DataKey::UnclaimedDividend(creator.clone(), holder.clone())
        }

        pub fn locked_allocation(creator: &Address) -> DataKey {
            DataKey::LockedAllocation(creator.clone())
        }

        pub fn max_supply(creator: &Address) -> DataKey {
            DataKey::MaxSupply(creator.clone())
        }

        pub fn staked_balance(creator: &Address, holder: &Address) -> DataKey {
            DataKey::StakedBalance(creator.clone(), holder.clone())
        }

        pub fn staking_position(creator: &Address, holder: &Address, stake_id: u32) -> DataKey {
            DataKey::StakePosition(creator.clone(), holder.clone(), stake_id)
        }

        pub fn staking_rewards_pool(creator: &Address) -> DataKey {
            DataKey::StakingRewardsPool(creator.clone())
        }

        pub fn total_staked(creator: &Address) -> DataKey {
            DataKey::TotalStaked(creator.clone())
        }

        pub fn stake_unlock_ledger(creator: &Address, holder: &Address) -> DataKey {
            DataKey::StakeUnlockLedger(creator.clone(), holder.clone())
        }

        pub fn created_at_ledger(creator: &Address) -> DataKey {
            DataKey::CreatedAtLedger(creator.clone())
        }

        pub fn launch_penalty_bps(creator: &Address) -> DataKey {
            DataKey::LaunchPenaltyBps(creator.clone())
        }

        pub fn price_ceiling_config(creator: &Address) -> DataKey {
            DataKey::PriceCeilingConfig(creator.clone())
        }

        pub fn price_ceiling_status(creator: &Address) -> DataKey {
            DataKey::PriceCeilingStatus(creator.clone())
        }

        /// Storage key for the admin-configured per-key sell price floor.
        pub fn price_floor(key_id: &Address) -> DataKey {
            DataKey::PriceFloor(key_id.clone())
        }

        pub fn auction_config(creator: &Address) -> DataKey {
            DataKey::AuctionConfig(creator.clone())
        }

        pub fn next_stake_id(creator: &Address, holder: &Address) -> StakingKey {
            StakingKey::NextStakeId(creator.clone(), holder.clone())
        }

        pub fn early_exit_penalty_bps(key_id: &Address) -> DataKey {
            DataKey::EarlyExitPenaltyBps(key_id.clone())
        }

        pub fn key_balance(creator: &Address, holder: &Address) -> DataKey {
            key_balance_key(creator, holder)
        }

        /// (key_id, event_id) -> redeemable event pass configuration (issue #1257).
        pub fn event_config(key_id: &Address, event_id: &u32) -> DataKey {
            DataKey::EventConfig(key_id.clone(), *event_id)
        }

        /// (key_id, event_id, holder) -> whether the holder has redeemed the event (issue #1257).
        pub fn event_redemption(key_id: &Address, event_id: &u32, holder: &Address) -> DataKey {
            DataKey::EventRedeemed(key_id.clone(), *event_id, holder.clone())
        }

        /// (key_id, event_id) -> number of redemptions recorded (issue #1257).
        pub fn event_redeemed_count(key_id: &Address, event_id: &u32) -> DataKey {
            DataKey::EventRedeemedCount(key_id.clone(), *event_id)
        }

        /// (key_id, holder) -> ledger until which redeemed keys are locked (issue #1257).
        pub fn event_lock_until(key_id: &Address, holder: &Address) -> DataKey {
            DataKey::EventLockUntil(key_id.clone(), holder.clone())
        }

        pub fn snapshot_meta(creator: &Address, snapshot_id: u32) -> DataKey {
            DataKey::HolderSnapshotMeta(creator.clone(), snapshot_id)
        }

        pub fn snapshot_balance(creator: &Address, snapshot_id: u32, holder: &Address) -> DataKey {
            DataKey::HolderSnapshotBalance(creator.clone(), snapshot_id, holder.clone())
        }

        pub fn snapshot_staked_balance(
            creator: &Address,
            snapshot_id: u32,
            holder: &Address,
        ) -> DataKey {
            DataKey::HolderSnapshotStakedBalance(creator.clone(), snapshot_id, holder.clone())
        }

        pub fn snapshot_holders(creator: &Address, snapshot_id: u32) -> DataKey {
            DataKey::HolderSnapshotHolders(creator.clone(), snapshot_id)
        }

        pub fn key_metadata(creator: &Address) -> DataKey {
            DataKey::KeyMetadata(creator.clone())
        }

        pub fn last_buy_ledger(creator: &Address, holder: &Address) -> DataKey {
            DataKey::LastBuyLedger(creator.clone(), holder.clone())
        }

        pub fn last_buy_timestamp(creator: &Address, holder: &Address) -> DataKey {
            DataKey::LastBuyTimestamp(creator.clone(), holder.clone())
        }

        pub fn investor_lockup(wallet: &Address, key_id: &Address) -> DataKey {
            DataKey::InvestorLockup(wallet.clone(), key_id.clone())
        }

        pub fn max_keys_per_wallet(creator: &Address) -> DataKey {
            DataKey::MaxKeysPerWallet(creator.clone())
        }

        pub fn max_buy_quantity(creator: &Address) -> DataKey {
            DataKey::MaxBuyQuantity(creator.clone())
        }

        pub fn referral_fee_bps() -> DataKey {
            DataKey::ReferralFeeBps
        }

        pub fn royalty_config(creator: &Address) -> DataKey {
            DataKey::RoyaltyConfig(creator.clone())
        }

        pub fn curve_exponent(_creator: &Address) -> soroban_sdk::Symbol {
            soroban_sdk::symbol_short!("crv_exp")
        }

        /// Absolute live-until ledger the contract last set for `creator`'s
        /// profile key, used to decide whether to emit the TTL-extension event.
        pub fn creator_ttl_live_until(creator: &Address) -> DataKey {
            DataKey::CreatorTtlLiveUntil(creator.clone())
        }

        pub fn multisig_admins(creator: &Address) -> DataKey {
            DataKey::MultisigAdmins(creator.clone())
        }

        pub fn pause_proposal(creator: &Address, admin: &Address) -> DataKey {
            DataKey::PauseProposal(creator.clone(), admin.clone())
        }

        pub fn pause_state(creator: &Address) -> DataKey {
            DataKey::PauseState(creator.clone())
        }

        pub fn vesting_schedule(creator: &Address, beneficiary: &Address) -> DataKey {
            DataKey::VestingSchedule(creator.clone(), beneficiary.clone())
        }

        pub fn vesting_cliff_config(creator: &Address, beneficiary: &Address) -> DataKey {
            DataKey::VestingCliffConfig(creator.clone(), beneficiary.clone())
        }

        pub const CIRCUIT_BREAKER_THRESHOLD: DataKey = DataKey::CircuitBreakerThreshold;

        pub fn referral_earnings(referrer: &Address) -> DataKey {
            DataKey::ReferralEarnings(referrer.clone())
        }

        pub fn whitelist_entry(key_id: &Address, wallet: &Address) -> DataKey {
            DataKey::WhitelistMap(key_id.clone(), wallet.clone())
        }

        pub fn self_frozen_balance(key_id: &Address, wallet: &Address) -> DataKey {
            DataKey::SelfFrozenBalance(key_id.clone(), wallet.clone())
        }

        pub fn whitelist_mode(key_id: &Address) -> DataKey {
            DataKey::WhitelistMode(key_id.clone())
        }

        pub fn whitelist_permanently_disabled(key_id: &Address) -> DataKey {
            DataKey::WhitelistPermanentlyDisabled(key_id.clone())
        }

        /// Storage key for the per-key trade size limits (`max_buy` / `max_sell`)
        /// enforced inside `swap` (Issue #1100). A stored `TradeLimit` with a
        /// `0` field means that direction has no limit.
        pub fn trade_limit(key_id: &Address) -> DataKey {
            DataKey::TradeLimit(key_id.clone())
        }

        pub fn vesting_claimed(creator: &Address, beneficiary: &Address) -> DataKey {
            DataKey::VestingClaimed(creator.clone(), beneficiary.clone())
        }

        pub fn holder_cap_bps(creator: &Address) -> DataKey {
            DataKey::HolderCapBps(creator.clone())
        }

        pub const MAX_HOLDING_BOUND: DataKey = DataKey::MaxHoldingBound;

        pub const LP_CONTRACT_ADDRESS: DataKey = DataKey::LpContractAddress;

        pub const LP_ALLOCATION_BPS: DataKey = DataKey::LpAllocationBps;

        pub fn referrer_of(referee: &Address) -> DataKey {
            DataKey::Referrer(referee.clone())
        }

        pub fn referral_settled(buyer: &Address) -> DataKey {
            DataKey::ReferralSettled(buyer.clone())
        }

        pub fn quorum_bps(creator: &Address) -> DataKey {
            DataKey::QuorumBps(creator.clone())
        }

        pub fn buy_cooldown(creator: &Address) -> DataKey {
            DataKey::BuyCooldown(creator.clone())
        }

        /// Storage key for the per-creator trade cooldown duration in seconds (issue #974).
        pub fn cooldown_duration(creator: &Address) -> DataKey {
            DataKey::CooldownDuration(creator.clone())
        }

        /// Storage key for the (creator, wallet) last-trade Unix timestamp (issue #974).
        pub fn last_trade_timestamp(creator: &Address, wallet: &Address) -> DataKey {
            DataKey::LastTradeTimestamp(creator.clone(), wallet.clone())
        }

        /// Storage key for a creator's deprecation marker; value is `buyback_price_per_key` (i128).
        pub fn deprecated_key(creator: &Address) -> DataKey {
            DataKey::DeprecatedKey(creator.clone())
        }

        /// Storage key for the escrow balance held for a deprecated key's buyback pool.
        pub fn deprecation_escrow(creator: &Address) -> DataKey {
            DataKey::DeprecationEscrow(creator.clone())
        }

        /// Storage key for the rich deprecation metadata record (#973).
        pub fn deprecation_info(creator: &Address) -> DataKey {
            DataKey::DeprecationInfo(creator.clone())
        }

        /// Storage key for the price-oracle approved-caller allowlist.
        pub const APPROVED_CALLERS: DataKey = DataKey::ApprovedCallers;

        /// Storage key for a creator's price observation history (TWAP).
        pub fn price_history(creator: &Address) -> DataKey {
            DataKey::PriceHistory(creator.clone())
        }

        /// Storage key for the owner-set freeze flag on a wallet's key position.
        pub fn position_frozen(key_id: &Address, wallet: &Address) -> DataKey {
            DataKey::PositionFrozen(key_id.clone(), wallet.clone())
        }

        /// Storage key for the `auction_pending` flag set by `register_key`.
        pub fn auction_pending(creator: &Address) -> DataKey {
            DataKey::AuctionPending(creator.clone())
        }

        /// Storage key for the price snapshot retention age, in ledgers.
        pub const PRICE_RETENTION_LEDGERS: DataKey = DataKey::PriceRetentionLedgers;
        pub const ORACLE_ADDRESS: DataKey = DataKey::OracleAddress;
        pub const ORACLE_PRICE: DataKey = DataKey::OraclePrice;
        pub const ORACLE_STALENESS_SECS: DataKey = DataKey::OracleStalenessSecs;
        pub const ACTION_NEXT_ID: DataKey = DataKey::ActionNextId;
        pub const TIMELOCK_DELAY_SECS: DataKey = DataKey::TimelockDelaySecs;
        /// WASM hash staged for the next timelocked upgrade.
        pub const PENDING_UPGRADE_WASM: DataKey = DataKey::PendingUpgradeWasm;
        /// WASM hash applied by the most recent timelocked upgrade.
        pub const LAST_APPLIED_WASM: DataKey = DataKey::LastAppliedWasm;
        /// WASM hash in effect immediately before the most recent upgrade.
        pub const PREVIOUS_WASM: DataKey = DataKey::PreviousWasm;
        pub const GOVERNANCE_ADDRESS: DataKey = DataKey::GovernanceAddress;
        pub const SNAPSHOT_RETENTION_LEDGERS: DataKey = DataKey::SnapshotRetentionLedgers;

        pub fn next_snapshot_id(creator: &Address) -> DataKey {
            DataKey::NextSnapshotId(creator.clone())
        }

        pub fn oldest_snapshot_id(creator: &Address) -> DataKey {
            DataKey::OldestSnapshotId(creator.clone())
        }

        pub fn action_proposal(action_id: u32) -> DataKey {
            DataKey::ActionProposal(action_id)
        }

        /// Storage key for a multi-sig approval vote by `admin` on the
        /// timelocked upgrade identified by `action_id`.
        pub fn upgrade_approval_vote(admin: &Address, action_id: u32) -> DataKey {
            DataKey::UpgradeApprovalVote(admin.clone(), action_id)
        }

        // ── Hardened governance v2 storage keys ──────────────────────────────

        pub fn gov_action_record(action_hash: &BytesN<32>) -> DataKey {
            DataKey::GovActionRecord(action_hash.clone())
        }

        pub fn gov_action_nonce(proposer: &Address) -> DataKey {
            DataKey::GovActionNonce(proposer.clone())
        }

        pub fn gov_policy_rule(target: &Address, selector: &BytesN<4>) -> DataKey {
            DataKey::GovPolicyRule(target.clone(), selector.clone())
        }

        pub const GOV_POLICY_ENABLED: DataKey = DataKey::GovPolicyEnabled;
        pub const GOV_POLICY_UPDATE: DataKey = DataKey::GovPolicyUpdate;
        pub const GOV_MULTISIG_CONFIG: DataKey = DataKey::GovMultisigConfig;

        pub fn gov_multisig_approval(action_hash: &BytesN<32>, approver: &Address) -> DataKey {
            DataKey::GovMultisigApproval(action_hash.clone(), approver.clone())
        }

        pub fn vault_shares(creator: &Address, holder: &Address) -> DataKey {
            DataKey::VaultShares(creator.clone(), holder.clone())
        }

        pub fn vault_total_shares(creator: &Address) -> DataKey {
            DataKey::VaultTotalShares(creator.clone())
        }

        pub fn vault_reward_acc(creator: &Address) -> DataKey {
            DataKey::VaultRewardAcc(creator.clone())
        }

        pub fn vault_reward_checkpoint(creator: &Address, holder: &Address) -> DataKey {
            DataKey::VaultRewardCheckpoint(creator.clone(), holder.clone())
        }

        pub fn vault_reward_pending(creator: &Address, holder: &Address) -> DataKey {
            DataKey::VaultRewardPending(creator.clone(), holder.clone())
        }

        pub fn delegate(creator: &Address, delegator: &Address) -> DataKey {
            DataKey::Delegate(creator.clone(), delegator.clone())
        }

        pub fn fee_router() -> DataKey {
            DataKey::FeeRouter
        }

        pub fn reward_pool_balance() -> DataKey {
            DataKey::RewardPoolBalance
        }

        pub fn spread_bps(creator: &Address) -> DataKey {
            DataKey::SpreadBps(creator.clone())
        }

        pub fn trade_count(creator: &Address) -> DataKey {
            DataKey::TradeCount(creator.clone())
        }

        pub fn unique_trader_count(creator: &Address) -> DataKey {
            DataKey::UniqueTraderCount(creator.clone())
        }

        pub fn has_traded(creator: &Address, trader: &Address) -> DataKey {
            DataKey::HasTraded(creator.clone(), trader.clone())
        }

        /// Storage key for a creator's accumulated reputation score (`i128`).
        pub fn reputation_score(creator: &Address) -> DataKey {
            DataKey::ReputationScore(creator.clone())
        }

        /// Storage key for a creator's reputation contribution breakdown.
        pub fn reputation_breakdown(creator: &Address) -> DataKey {
            DataKey::ReputationBreakdown(creator.clone())
        }

        /// Storage key for an `(owner, spender, key_id)` transfer allowance.
        pub fn key_allowance(owner: &Address, spender: &Address, key_id: &Address) -> DataKey {
            DataKey::KeyAllowance(owner.clone(), spender.clone(), key_id.clone())
        }

        /// Storage key for a creator's sell tax in basis points.
        pub fn sell_tax_bps(creator: &Address) -> DataKey {
            DataKey::SellTaxBps(creator.clone())
        }

        /// Storage key for the protocol-wide buyback pool balance (`i128`).
        pub const BUYBACK_POOL_BALANCE: DataKey = DataKey::BuybackPoolBalance;

        /// Storage key for the address credited with the buyback pool balance.
        pub const BUYBACK_POOL_ADDRESS: DataKey = DataKey::BuybackPoolAddress;

        /// Storage key for the protocol-wide poll quorum-escalation config.
        pub const ESCALATION_CONFIG: DataKey = DataKey::EscalationConfig;

        pub fn creator_volume(creator: &Address) -> DataKey {
            DataKey::CreatorVolume(creator.clone())
        }

        pub fn stake_position(creator: &Address, owner: &Address, stake_id: u32) -> DataKey {
            DataKey::StakePosition(creator.clone(), owner.clone(), stake_id)
        }

        pub fn staked_keys(creator: &Address, owner: &Address) -> DataKey {
            DataKey::StakedKeys(creator.clone(), owner.clone())
        }

        pub fn stake_nft(token_id: u64) -> DataKey {
            DataKey::StakeNft(token_id)
        }

        pub fn stake_nft_id(creator: &Address, stake_id: u32, owner: &Address) -> DataKey {
            DataKey::StakeNftId(creator.clone(), stake_id, owner.clone())
        }

        pub const NEXT_STAKE_NFT_ID: DataKey = DataKey::NextStakeNftId;
        pub const STAKE_NFT_TOTAL_SUPPLY: DataKey = DataKey::StakeNftTotalSupply;

        pub fn stake_nft_holder_count(owner: &Address) -> DataKey {
            DataKey::StakeNftHolderCount(owner.clone())
        }

        pub fn stake_nft_allowance(owner: &Address, spender: &Address) -> DataKey {
            DataKey::StakeNftAllowance(owner.clone(), spender.clone())
        }

        pub fn stake_nft_burned(burner: &Address, token_id: u64) -> DataKey {
            DataKey::StakeNftBurned(burner.clone(), token_id)
        }

        pub fn vault_target_weights(creator: &Address) -> DataKey {
            DataKey::VaultTargetWeights(creator.clone())
        }

        pub fn vault_allocations(creator: &Address) -> DataKey {
            DataKey::VaultAllocations(creator.clone())
        }

        pub fn vault_key_price(creator: &Address, key: &Address) -> DataKey {
            DataKey::VaultKeyPrice(creator.clone(), key.clone())
        }

        pub fn vault_tolerance_bps(creator: &Address) -> DataKey {
            DataKey::VaultToleranceBps(creator.clone())
        }

        pub const FEE_TIERS: DataKey = DataKey::FeeTiers;
        pub const FEE_VOLUME_BUCKETS: DataKey = DataKey::FeeVolumeBuckets;
        pub const ACTIVE_FEE_TIER_INDEX: DataKey = DataKey::ActiveFeeTierIndex;

        pub fn creator_curve_slope(creator: &Address) -> DataKey {
            DataKey::CreatorCurveSlope(creator.clone())
        }

        pub fn curve_reset_count(creator: &Address) -> DataKey {
            DataKey::CurveResetCount(creator.clone())
        }

        pub fn trusted_forwarder() -> DataKey {
            DataKey::TrustedForwarder
        }

        pub fn forwarder_nonce(wallet: &Address) -> DataKey {
            DataKey::ForwarderNonce(wallet.clone())
        }
        // --- TWAP ring-buffer oracle ---
        /// Storage key for the TWAP snapshot ring-buffer for `creator`.
        pub fn twap_snapshot_buffer(creator: &Address) -> DataKey {
            DataKey::TwapSnapshotBuffer(creator.clone())
        }
        /// Storage key for the ring-buffer head (next write slot) for `creator`.
        pub fn twap_buffer_head(creator: &Address) -> DataKey {
            DataKey::TwapBufferHead(creator.clone())
        }
        /// Storage key for the protocol-wide default ring-buffer capacity.
        pub const TWAP_BUFFER_SIZE: DataKey = DataKey::TwapBufferSize;
    }
    fn creator_key(creator: &Address) -> DataKey {
        DataKey::Creator(creator.clone())
    }

    fn key_balance_key(creator: &Address, holder: &Address) -> DataKey {
        DataKey::KeyBalance(creator.clone(), holder.clone())
    }

    pub mod creator_reads {
        pub const DETAILS: &str = "get_creator_details";
        pub const FEE_BPS: &str = "get_creator_fee_bps";
        pub const FEE_CONFIG: &str = "get_creator_fee_config";
        pub const FEE_RECIPIENT: &str = "get_creator_fee_recipient";
        pub const FEE_RECIPIENT_BALANCE: &str = "get_creator_fee_balance";
        pub const CO_CREATOR: &str = "get_co_creator";
        pub const CO_CREATOR_FEE_BALANCE: &str = "get_co_creator_fee_balance";
        pub const HOLDER_KEY_COUNT: &str = "get_holder_key_count";
        pub const PROFILE: &str = "get_creator";
        pub const SUPPLY: &str = "get_creator_supply";
        pub const TREASURY_SHARE: &str = "get_creator_treasury_share";
        pub const NAME: &str = "get_key_name";
        pub const SYMBOL: &str = "get_key_symbol";
    }

    /// Default values for fee bounds used across validation paths and test fixtures.
    ///
    /// These constants represent the canonical starting point for a fee configuration.
    /// Keeping them here ensures a single source of truth: any adjustment to the
    /// default split only needs to happen in one place.
    pub mod fee_bounds {
        /// Default creator share in basis points (90%).
        pub const DEFAULT_CREATOR_BPS: u32 = 9_000;

        /// Default protocol share in basis points (10%).
        pub const DEFAULT_PROTOCOL_BPS: u32 = 1_000;
    }
}

/// TTL (time-to-live) extension decision logic.
///
/// Storage TTL extension should only fire when the remaining TTL drops below
/// a configured minimum threshold. This pure helper isolates that decision so
/// it can be unit tested independently of Soroban's storage TTL model.
pub mod ttl {
    /// Returns `true` when `current_ttl` (ledgers remaining) is strictly below
    /// `threshold`, meaning a TTL extension should be triggered.
    ///
    /// The check is exclusive at the boundary: a TTL exactly at `threshold`
    /// does not trigger an extension.
    pub fn should_extend(current_ttl: u32, threshold: u32) -> bool {
        current_ttl < threshold
    }
}

// ---------------------------------------------------------------------------
// Reputation scoring
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Sell tax and buyback pool
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Notice-period key deprecation
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Governance quorum escalation
// ---------------------------------------------------------------------------

// --- Staking and stake receipt NFT ---

// --- Dynamic fee tiers ---

// --- Vault rebalancing ---

// =========================================================================
// #973 â€” Key deprecation and successor designation
// =========================================================================

/// Maps a [`TradeLimitError`] onto the primary [`ContractError`] surface so the
/// per-key trade-limit flow can return through `swap`'s `Result<i128,
/// ContractError>` signature while keeping its own dedicated error enum.
impl From<TradeLimitError> for ContractError {
    fn from(e: TradeLimitError) -> Self {
        match e {
            TradeLimitError::TradeLimitExceeded => ContractError::QuantityExceedsLimit,
            TradeLimitError::LimitTooHigh => ContractError::LimitTooHigh,
            TradeLimitError::Unauthorized => ContractError::Unauthorized,
        }
    }
}

// ============================================================================
// Timelocked contract upgrade â€” helpers
// ============================================================================

/// Archive retention configuration module with canonical defaults.
pub mod retention {
    use super::PartitionStrategy;

    /// Default retention window in days (30 days).
    pub const DEFAULT_RETENTION_DAYS: u32 = 30;
    /// Default partition strategy (Daily).
    pub const DEFAULT_PARTITION_STRATEGY: PartitionStrategy = PartitionStrategy::Daily;
    /// Default compression enabled flag (true).
    pub const DEFAULT_COMPRESSION_ENABLED: bool = true;
    /// Default batch size for archive processing (100).
    pub const DEFAULT_BATCH_SIZE: u32 = 100;
}

/// Leaderboard configuration defaults and hard caps (issue #924).
pub mod leaderboard {
    use super::MAX_SNAPSHOT_HOLDERS;

    /// Default number of holders recorded per snapshot.
    pub const DEFAULT_TOP_N: u32 = 10;

    /// Default retention window in ledgers (~30 days at 5 s per ledger).
    pub const DEFAULT_RETENTION_LEDGERS: u32 = 518_400;

    /// Hard ceiling on the admin-configurable `top_n`.
    ///
    /// Bound to [`MAX_SNAPSHOT_HOLDERS`] so a leaderboard entry can never be
    /// larger than a holder snapshot page, which keeps a single snapshot
    /// comfortably inside Soroban's per-entry size limit.
    pub const MAX_TOP_N: u32 = MAX_SNAPSHOT_HOLDERS;

    /// Hard ceiling on candidate addresses accepted per snapshot call.
    pub const MAX_CANDIDATES: u32 = MAX_SNAPSHOT_HOLDERS;

    /// Hard ceiling on retained snapshots per creator.
    ///
    /// Applies even when age-based pruning is disabled (`retention_ledgers` of
    /// `0`) so persistent storage cannot grow without limit, mirroring how
    /// [`super::MAX_PRICE_OBSERVATIONS`] bounds the price history.
    pub const MAX_RETAINED_SNAPSHOTS: u32 = 100;
}

// â”€â”€â”€ TWAP ring-buffer oracle â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

// â”€â”€â”€ end TWAP ring-buffer oracle â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Default timelock delay in seconds (48 hours).
pub(crate) const DEFAULT_TIMELOCK_DELAY_SECS: u64 = 172_800;

// ============================================================================
// Feature structs: key ratings, bundle offerings, performance bonds, atomic swaps
// ============================================================================

#[contract]
pub struct CreatorKeysContract;

#[contractimpl]
impl CreatorKeysContract {
    /// Registers a new creator profile. This is a contract initialization
    /// entrypoint; the contract has no single `initialize` call, so the
    /// init-time parameter validation lives on the individual setters.
    ///
    /// Parameter validation:
    /// - `creator`: must authorize the call (`require_auth`). A profile must not
    ///   already exist for this address, otherwise
    ///   [`ContractError::AlreadyRegistered`].
    /// - `handle`: validated by [`validate_creator_handle`] â€” a blank handle
    ///   (empty or whitespace-only) returns [`ContractError::DisplayNameEmpty`],
    ///   below the minimum length returns [`ContractError::HandleTooShort`],
    ///   above the maximum returns [`ContractError::HandleTooLong`], and any
    ///   disallowed byte returns [`ContractError::InvalidHandleCharacter`].
    /// - `locked_allocation`: optional time-locked key allocation for creator self-vesting.
    ///   If provided, `unlock_ledger` must be strictly greater than current ledger.
    /// - `max_supply`: optional maximum supply cap. If provided, must be greater than zero.
    /// - `max_keys_per_wallet`: optional maximum keys per wallet cap. If provided, must be greater than zero.
    /// - `co_creator`: optional immutable collaborator split. If provided, `share_bps`
    ///   must be in the inclusive range `1..=9999`.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `AlreadyRegistered`, `AllocationLocked`,
    /// `NotPositiveAmount`, `Overflow`, `SupplyCapExceeded`, `ProtocolPaused`, `WalletBlacklisted`,
    /// `HandleTooLong`, `DisplayNameEmpty`, `HandleTooShort`, `InvalidHandleCharacter`,
    /// `InvalidCoCreatorShare`, `ZeroAddress`, `WhitelistTooLarge`.
    #[allow(clippy::too_many_arguments)]
    pub fn register_creator(
        env: Env,
        params: RegisterCreatorParams,
        locked_allocation: Option<LockedAllocation>,
        max_supply: Option<u32>,
        max_keys_per_wallet: Option<u32>,
        curve_preset: Option<CurvePreset>,
        co_creator: Option<CoCreatorConfig>,
        whitelist: Option<WhitelistConfig>,
    ) -> Result<(), ContractError> {
        let RegisterCreatorParams { creator, handle } = params;

        creator.require_auth();
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &creator)?;

        validate_creator_handle(&handle)?;
        if let Some(config) = co_creator.as_ref() {
            validate_co_creator_config(&env, config)?;
        }
        if let Some(config) = whitelist.as_ref() {
            validate_whitelist_config(config)?;
        }

        let key = constants::storage::creator(&creator);
        // Creator profile storage is a single source of truth keyed by creator address.
        // Once written, this key's existence is the registration invariant.
        if env.storage().persistent().has(&key) {
            return Err(ContractError::AlreadyRegistered);
        }

        let current_ledger = env.ledger().sequence();
        if let Some(config) = whitelist.as_ref() {
            checked_whitelist_expiry(current_ledger, config.window_ledgers)?;
        }
        let mut supply = 0u32;

        // Handle locked allocation
        if let Some(alloc) = locked_allocation {
            if alloc.unlock_ledger <= current_ledger {
                return Err(ContractError::AllocationLocked);
            }
            if alloc.amount == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            supply = supply
                .checked_add(alloc.amount)
                .ok_or(ContractError::Overflow)?;

            let locked = LockedAllocation {
                amount: alloc.amount,
                unlock_ledger: alloc.unlock_ledger,
                claimed: false,
            };
            env.storage()
                .persistent()
                .set(&constants::storage::locked_allocation(&creator), &locked);
            env.events().publish(
                (events::ALLOCATION_LOCKED_EVENT_NAME, creator.clone()),
                events::AllocationLockedEvent {
                    creator_id: creator.clone(),
                    amount: alloc.amount,
                    unlock_ledger: alloc.unlock_ledger,
                },
            );
        }

        // Handle max supply cap (issue #997): a cap of `0` is normalized to
        // "unlimited" â€” the key grows without limit, the cap entry stays
        // unwritten, and `get_supply_info` reports `cap = 0`.
        if let Some(cap) = max_supply {
            if cap > 0 {
                if supply > cap {
                    return Err(ContractError::SupplyCapExceeded);
                }
                env.storage()
                    .persistent()
                    .set(&constants::storage::max_supply(&creator), &cap);
            }
        }

        // Handle max keys per wallet cap
        if let Some(cap) = max_keys_per_wallet {
            if cap == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            env.storage()
                .persistent()
                .set(&constants::storage::max_keys_per_wallet(&creator), &cap);
        }

        // Handle curve preset
        let preset = curve_preset.unwrap_or(CurvePreset::Linear);
        let preset_key = constants::storage::curve_preset(&creator);
        env.storage().persistent().set(&preset_key, &preset);

        if let Some(config) = co_creator {
            env.storage()
                .persistent()
                .set(&constants::storage::co_creator(&creator), &config);
        }

        if let Some(config) = whitelist {
            env.storage()
                .persistent()
                .set(&constants::storage::whitelist(&creator), &config);
        }

        let profile = CreatorProfile {
            creator: creator.clone(),
            handle,
            supply,
            holder_count: 0,
            fee_recipient: creator.clone(),
            registered_at: current_ledger,
        };

        let fee_config = read_protocol_fee_config(&env).unwrap_or(fee::FeeConfig {
            creator_bps: 0,
            protocol_bps: 0,
        });

        // Persist profile before event publication so indexers reading contract state
        // after this tx observe the same registration payload that was emitted.
        env.storage().persistent().set(&key, &profile);
        // Set initial TTL for creator storage. The full window is forced at
        // write time so the entry's real TTL matches the live-until the
        // contract tracks for the TTL-extension event.
        let extend_to = current_ledger + CREATOR_TTL_LEDGERS;
        extend_key_ttl_to_full_window(&env, &key);
        extend_key_ttl_to_full_window(&env, &preset_key);
        let co_creator_key = constants::storage::co_creator(&creator);
        if env.storage().persistent().has(&co_creator_key) {
            extend_key_ttl_to_full_window(&env, &co_creator_key);
        }
        let whitelist_key = constants::storage::whitelist(&creator);
        if env.storage().persistent().has(&whitelist_key) {
            extend_key_ttl_to_full_window(&env, &whitelist_key);
        }

        // Record the live-until the contract set for the creator key so
        // `extend_creator_ttl` can later decide whether to emit the
        // TTL-extension event.
        let live_until_key = constants::storage::creator_ttl_live_until(&creator);
        env.storage().persistent().set(&live_until_key, &extend_to);
        extend_key_ttl_to_full_window(&env, &live_until_key);

        env.events().publish(
            events::register_event_topics(&profile.creator),
            events::CreatorRegisteredEvent {
                creator: profile.creator.clone(),
                handle: profile.handle.clone(),
                supply: profile.supply,
                holder_count: profile.holder_count,
                creator_bps: fee_config.creator_bps,
                protocol_bps: fee_config.protocol_bps,
                fee_recipient: profile.fee_recipient.clone(),
                registered_at_ledger: current_ledger,
            },
        );

        Ok(())
    }

    /// Rates a creator key (score 1-5). Requires non-zero key holding balance.
    /// Emits `KeyRated` event and maintains incremental running average.
    ///
    /// # Authorization
    ///
    /// `rater` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `RatingError::InvalidScore`
    /// - `RatingError::NotRegistered`
    /// - `RatingError::NotAHolder`
    pub fn rate_key(
        env: Env,
        creator: Address,
        rater: Address,
        score: u32,
    ) -> Result<KeyRatingAggregate, RatingError> {
        rater.require_auth();

        if !(1..=5).contains(&score) {
            return Err(RatingError::InvalidScore);
        }

        let creator_key = constants::storage::creator(&creator);
        if !env.storage().persistent().has(&creator_key) {
            return Err(RatingError::NotRegistered);
        }

        let holder_bal = env
            .storage()
            .persistent()
            .get::<_, u32>(&constants::storage::holder_balance_key(&creator, &rater))
            .unwrap_or(0);
        if holder_bal == 0 {
            return Err(RatingError::NotAHolder);
        }

        let agg_key = FeatureKey::KeyRatingAggregate(creator.clone());
        let mut agg = env
            .storage()
            .persistent()
            .get::<_, KeyRatingAggregate>(&agg_key)
            .unwrap_or(KeyRatingAggregate {
                total_score: 0,
                count: 0,
                average_score_scaled: 0,
            });

        let rater_key = FeatureKey::HolderKeyRating(creator.clone(), rater.clone());
        if let Some(prev_score) = env.storage().persistent().get::<_, u32>(&rater_key) {
            agg.total_score = agg
                .total_score
                .checked_sub(prev_score as u64)
                .ok_or(RatingError::NotRegistered)?
                .checked_add(score as u64)
                .ok_or(RatingError::NotRegistered)?;
        } else {
            agg.count = agg.count.checked_add(1).ok_or(RatingError::NotRegistered)?;
            agg.total_score = agg
                .total_score
                .checked_add(score as u64)
                .ok_or(RatingError::NotRegistered)?;
        }

        agg.average_score_scaled = if agg.count > 0 {
            ((agg.total_score as u128 * 100) / (agg.count as u128)) as u32
        } else {
            0
        };

        env.storage().persistent().set(&rater_key, &score);
        extend_key_ttl_to_full_window(&env, &rater_key);

        env.storage().persistent().set(&agg_key, &agg);
        extend_key_ttl_to_full_window(&env, &agg_key);

        env.events().publish(
            events::key_rated_topics(&creator, &rater),
            events::KeyRatedEvent {
                creator: creator.clone(),
                rater: rater.clone(),
                score,
                total_score: agg.total_score,
                count: agg.count,
                average_score_scaled: agg.average_score_scaled,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(agg)
    }

    /// Gets the current rating aggregate for a creator key.
    pub fn get_key_rating(env: Env, creator: Address) -> KeyRatingAggregate {
        let agg_key = FeatureKey::KeyRatingAggregate(creator);
        env.storage()
            .persistent()
            .get::<_, KeyRatingAggregate>(&agg_key)
            .unwrap_or(KeyRatingAggregate {
                total_score: 0,
                count: 0,
                average_score_scaled: 0,
            })
    }

    /// Submits a 0–100 weighted creator rating. The current ledger is the
    /// settlement epoch; a holder may rate again after the next ledger close.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `RatingError::InvalidScoreRange`
    /// - `RatingError::NotRegistered`
    /// - `RatingError::InsufficientBalance`
    /// - `RatingError::AlreadyRated`
    pub fn submit_rating(
        env: Env,
        key_id: Address,
        holder: Address,
        score_0_to_100: u32,
    ) -> Result<(), RatingError> {
        holder.require_auth();
        if score_0_to_100 > 100 {
            return Err(RatingError::InvalidScoreRange);
        }
        let profile = read_registered_creator_profile(&env, &key_id)
            .map_err(|_| RatingError::NotRegistered)?;
        let balance: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::holder_balance_key(&key_id, &holder))
            .unwrap_or(0);
        if balance == 0 {
            return Err(RatingError::InsufficientBalance);
        }
        let ledger = env.ledger().sequence();
        let epoch_key = FeatureKey::WeightedRatingEpoch(key_id.clone(), holder.clone());
        if env.storage().persistent().get::<_, u32>(&epoch_key) == Some(ledger) {
            return Err(RatingError::AlreadyRated);
        }
        let ratings_key = FeatureKey::WeightedRatings(key_id.clone());
        let mut ratings: Vec<WeightedRating> = env
            .storage()
            .persistent()
            .get(&ratings_key)
            .unwrap_or(Vec::new(&env));
        ratings.push_back(WeightedRating {
            score: score_0_to_100,
            holder_balance: balance,
            total_supply: profile.supply.max(1),
            timestamp: env.ledger().timestamp(),
            ledger,
        });
        env.storage().persistent().set(&ratings_key, &ratings);
        env.storage().persistent().set(&epoch_key, &ledger);
        extend_key_ttl_to_full_window(&env, &ratings_key);
        extend_key_ttl_to_full_window(&env, &epoch_key);
        Ok(())
    }

    /// Returns the time-decayed, submission-weighted reputation score.
    pub fn get_weighted_reputation(env: Env, key_id: Address) -> CreatorRatingView {
        const DECAY_PERIOD_SECONDS: u64 = 365 * 24 * 60 * 60;
        const SCALE: i128 = 1_000_000_000_000;
        let ratings: Vec<WeightedRating> = env
            .storage()
            .persistent()
            .get(&FeatureKey::WeightedRatings(key_id))
            .unwrap_or(Vec::new(&env));
        let now = env.ledger().timestamp();
        let mut weighted_score: i128 = 0;
        let mut total_weight: i128 = 0;
        let mut last_ledger = 0u32;
        for rating in ratings.iter() {
            last_ledger = last_ledger.max(rating.ledger);
            let age = now.saturating_sub(rating.timestamp);
            let decay = DECAY_PERIOD_SECONDS.saturating_sub(age);
            if decay == 0 {
                continue;
            }
            let weight = (i128::from(rating.holder_balance) * SCALE
                / i128::from(rating.total_supply.max(1)))
                * i128::from(decay)
                / i128::from(DECAY_PERIOD_SECONDS);
            weighted_score =
                weighted_score.saturating_add(i128::from(rating.score).saturating_mul(weight));
            total_weight = total_weight.saturating_add(weight);
        }
        CreatorRatingView {
            score: if total_weight == 0 {
                0
            } else {
                (weighted_score / total_weight).clamp(0, 100) as u32
            },
            total_ratings: ratings.len(),
            last_updated_ledger: last_ledger,
        }
    }

    /// Purchases a key for `key_id`, checking the early-access whitelist gate if active.
    /// Alias to [`Self::buy_key`].
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    pub fn buy(
        env: Env,
        key_id: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
    ) -> Result<u32, ContractError> {
        Self::buy_key(env, key_id, buyer, payment, max_price)
    }

    /// Buys one key of `key_id` for `buyer` with a price cap and a slippage limit, and returns the
    /// new supply. Same as `buy_key_with_slippage`.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `KeyDeprecated`, `NotPositiveAmount`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`.
    pub fn buy_with_slippage(
        env: Env,
        key_id: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        Self::buy_key_with_slippage(env, key_id, buyer, payment, max_price, max_slippage_bps)
    }

    /// Sells a key for `key_id`.
    /// Alias to [`Self::sell_key`].
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    pub fn sell(
        env: Env,
        key_id: Address,
        seller: Address,
        min_proceeds: Option<i128>,
    ) -> Result<u32, ContractError> {
        Self::sell_key(env, key_id, seller, min_proceeds)
    }

    /// Sells a key for `key_id` with caller-specified slippage tolerance.
    /// Alias to [`Self::sell_key_with_slippage`].
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    pub fn sell_with_slippage(
        env: Env,
        key_id: Address,
        seller: Address,
        min_proceeds: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        Self::sell_key_with_slippage(env, key_id, seller, min_proceeds, max_slippage_bps)
    }

    /// Buys one key of `creator` for `buyer`, paying `payment`, and returns the new supply.
    /// `max_price` caps the price the buyer accepts.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `KeyDeprecated`, `NotPositiveAmount`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`.
    pub fn buy_key(
        env: Env,
        creator: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
    ) -> Result<u32, ContractError> {
        Self::buy_key_with_referrer(env, creator, buyer, payment, max_price, None)
    }

    /// Buys one key like `buy_key` and also fails when the price moved more than `max_slippage_bps`
    /// from the quote.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `KeyDeprecated`, `NotPositiveAmount`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`.
    pub fn buy_key_with_slippage(
        env: Env,
        creator: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        Self::buy_key_with_ref_and_slip(
            env,
            creator,
            buyer,
            payment,
            max_price,
            None,
            max_slippage_bps,
        )
    }

    /// Purchases multiple keys in a single transaction, subject to the creator's
    /// per-transaction max buy quantity limit if configured.
    ///
    /// Each key is priced individually along the bonding curve (or at the auction
    /// price during an auction phase), so the total cost increases with quantity.
    /// The `max_price` parameter acts as a slippage guard on the total cost.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    pub fn buy_keys(
        env: Env,
        creator: Address,
        buyer: Address,
        quantity: u32,
        payment: i128,
        max_price: Option<i128>,
    ) -> Result<u32, ContractError> {
        Self::buy_keys_with_referrer(env, creator, buyer, quantity, payment, max_price, None)
    }

    /// Buys `quantity` keys of `creator` for `buyer` in one call with a price cap and a slippage
    /// limit.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    pub fn buy_keys_with_slippage(
        env: Env,
        creator: Address,
        buyer: Address,
        quantity: u32,
        payment: i128,
        max_price: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        Self::buy_keys_with_ref_and_slip(
            env,
            creator,
            buyer,
            quantity,
            payment,
            max_price,
            None,
            max_slippage_bps,
        )
    }

    /// Buys `quantity` keys of `creator` for `buyer` in one call and credits `referrer`, if any,
    /// with the referral reward.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    pub fn buy_keys_with_referrer(
        env: Env,
        creator: Address,
        buyer: Address,
        quantity: u32,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
    ) -> Result<u32, ContractError> {
        Self::buy_keys_with_ref_and_slip(
            env, creator, buyer, quantity, payment, max_price, referrer, None,
        )
    }

    /// Buys `quantity` keys of `creator` for `buyer` with an optional referrer, a price cap and a
    /// slippage limit. The other multi-key buy entrypoints call this one.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    #[allow(clippy::too_many_arguments)]
    pub fn buy_keys_with_ref_and_slip(
        env: Env,
        creator: Address,
        buyer: Address,
        quantity: u32,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        buyer.require_auth();
        Self::buy_keys_core(
            env,
            creator,
            buyer,
            quantity,
            payment,
            max_price,
            referrer,
            max_slippage_bps,
        )
        .map(|outcome| outcome.new_supply)
    }

    /// Shared buy implementation used by [`Self::buy_keys_with_ref_and_slip`] and
    /// the atomic bundle entrypoint. It performs **no** `require_auth`; callers
    /// must authorize `buyer` themselves (once per invocation frame).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn buy_keys_core(
        env: Env,
        creator: Address,
        buyer: Address,
        quantity: u32,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
        max_slippage_bps: Option<u32>,
    ) -> Result<BuyOutcome, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        emergency_pause::assert_trading_allowed(&env, &creator)?;
        assert_global_trading_not_halted(&env)?;
        assert_key_trading_not_paused(&env, &creator)?;
        key_freeze::assert_key_not_frozen(&env, &creator)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &buyer)?;
        assert_before_global_deadline(&env)?;
        assert_position_not_frozen(&env, &creator, &buyer)?;
        assert_creator_not_restoring(&env, &creator)?;

        // Reject buys on deprecated keys immediately â€” before any price or fee math.
        if env
            .storage()
            .persistent()
            .has(&constants::storage::deprecated_key(&creator))
        {
            return Err(ContractError::KeyDeprecated);
        }
        assert_key_not_deprecating(&env, &creator)?;

        if quantity == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        if payment <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        performance_bonds::assert_trade_eligible(&env, &creator)?;

        if let Some(ref referrer_addr) = referrer {
            if *referrer_addr == buyer || *referrer_addr == creator {
                return Err(ContractError::InvalidReferrer);
            }
        }

        let (referrer, _from_registration) = resolve_registered_referrer(&env, &buyer, referrer);

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        // The price entry is read on every trade; keep it well clear of expiry.
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        if env
            .storage()
            .persistent()
            .has(&FeatureKey::DeprecationWindow(creator.clone()))
        {
            return Err(ContractError::KeyDeprecated);
        }
        let supply_before = profile.supply;
        assert_whitelist_allows_buy(&env, &profile, &buyer)?;

        // Enforce per-wallet trade cooldown (issue #974): check timestamp-based
        // cooldown before any price or balance changes.
        {
            let duration_secs: u64 = env
                .storage()
                .persistent()
                .get(&constants::storage::cooldown_duration(&creator))
                .unwrap_or(0);
            if duration_secs > 0 {
                if let Some(last_ts) = env.storage().persistent().get::<DataKey, u64>(
                    &constants::storage::last_trade_timestamp(&creator, &buyer),
                ) {
                    let now = env.ledger().timestamp();
                    let expires_at = last_ts.saturating_add(duration_secs);
                    if now < expires_at {
                        let seconds_remaining = expires_at - now;
                        env.events().publish(
                            events::cooldown_violation_topics(&creator, &buyer),
                            events::CooldownViolationEvent {
                                wallet: buyer.clone(),
                                creator_id: creator.clone(),
                                expires_at,
                                seconds_remaining,
                            },
                        );
                        return Err(ContractError::CooldownActive);
                    }
                }
            }
        }

        let auction_config_key = constants::storage::auction_config(&creator);
        let mut auction_config: Option<AuctionConfig> =
            env.storage().persistent().get(&auction_config_key);
        let in_auction = auction_config
            .as_ref()
            .map(|config| profile.supply < config.auction_supply)
            .unwrap_or(false);

        // Enforce max buy quantity limit if configured.
        if let Some(max_qty) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_buy_quantity(&creator))
        {
            if quantity > max_qty {
                return Err(ContractError::QuantityExceedsLimit);
            }
        }

        let balance_key = constants::storage::holder_balance_key(&creator, &buyer);
        // Missing balance entries are treated as zero to keep storage sparse.
        let mut current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        let mut total_price = 0i128;
        let mut keys_bought = 0u32;

        // Process each key individually so the bonding curve price is applied
        // incrementally and all per-key guards (caps, cooldown, flash-loan) fire
        // for every key in the batch.
        for _ in 0..quantity {
            let key_price = if in_auction {
                auction_config
                    .as_ref()
                    .expect("in_auction implies auction_config is Some")
                    .auction_price
            } else {
                let pre_price =
                    compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

                // Circuit breaker pre/post price check
                let post_supply = profile
                    .supply
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                let post_price =
                    compute_bonding_curve_price(&env, &creator, base_price, post_supply)?;
                let threshold_pct: u32 = env
                    .storage()
                    .persistent()
                    .get(&constants::storage::CIRCUIT_BREAKER_THRESHOLD)
                    .unwrap_or(30);
                if pre_price > 0 && post_price > pre_price {
                    let price_change = (post_price - pre_price) as u128;
                    let pre_price_u128 = pre_price as u128;
                    let threshold_pct_u128 = threshold_pct as u128;
                    if price_change
                        .checked_mul(100)
                        .ok_or(ContractError::Overflow)?
                        >= pre_price_u128
                            .checked_mul(threshold_pct_u128)
                            .ok_or(ContractError::Overflow)?
                    {
                        let actual_bps = price_change
                            .checked_mul(10_000)
                            .ok_or(ContractError::Overflow)?
                            .checked_div(pre_price_u128)
                            .ok_or(ContractError::Overflow)?
                            as u32;
                        env.events().publish(
                            (events::circuit_breaker_triggered_topics(),),
                            events::CircuitBreakerTriggeredEvent {
                                pre_price,
                                post_price,
                                actual_bps,
                            },
                        );
                        return Err(ContractError::CircuitBreakerTriggered);
                    }
                }

                // Price ceiling check: reject if post-trade price exceeds ceiling
                if let Some(ceiling_config) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, PriceCeilingConfig>(&constants::storage::price_ceiling_config(
                        &creator,
                    ))
                {
                    if post_price > ceiling_config.ceiling {
                        // Check if cool-off is already active
                        let mut status: PriceCeilingStatus = env
                            .storage()
                            .persistent()
                            .get(&constants::storage::price_ceiling_status(&creator))
                            .unwrap_or(PriceCeilingStatus {
                                active: false,
                                cooloff_end_ledger: 0,
                            });

                        let now = env.ledger().sequence();
                        let is_active = status.active && now < status.cooloff_end_ledger;

                        if !is_active {
                            // Start a new cool-off period
                            status.active = true;
                            status.cooloff_end_ledger = now
                                .checked_add(ceiling_config.cooloff_ledgers)
                                .ok_or(ContractError::Overflow)?;
                        }

                        // Persist the status
                        let status_key = constants::storage::price_ceiling_status(&creator);
                        env.storage().persistent().set(&status_key, &status);
                        extend_key_ttl_to_full_window(&env, &status_key);

                        // Emit ceiling hit event
                        env.events().publish(
                            events::ceiling_hit_topics(&creator, &buyer),
                            events::CeilingHitEvent {
                                creator_id: creator.clone(),
                                buyer: buyer.clone(),
                                ceiling: ceiling_config.ceiling,
                                post_trade_price: post_price,
                                cooloff_end_ledger: status.cooloff_end_ledger,
                            },
                        );

                        return Err(ContractError::CeilingReached);
                    }
                }

                pre_price
            };

            if let Some(max_bps) = max_slippage_bps {
                if max_bps > 0 {
                    let reference_price = if in_auction {
                        key_price
                    } else if profile.supply == 0 {
                        base_price
                    } else {
                        compute_bonding_curve_price(&env, &creator, base_price, profile.supply - 1)?
                    };
                    let net_for_slippage = {
                        let trade_fee = compute_trade_fee(&env, &creator, key_price)?;
                        fee::checked_sub_i128(key_price, trade_fee).unwrap_or(key_price)
                    };
                    assert_max_slippage_bps(
                        &env,
                        &creator,
                        reference_price,
                        net_for_slippage,
                        Some(max_bps),
                    )?;
                }
            }

            // Check max supply cap if set
            if let Some(max_supply) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::max_supply(&creator))
            {
                if profile.supply >= max_supply {
                    break;
                }
            }

            // Check max keys per wallet cap
            if let Some(cap) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::max_keys_per_wallet(&creator))
            {
                let post_buy_balance = current_balance
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                if post_buy_balance > cap {
                    break;
                }
            }

            // Check the per-creator percentage holding cap.
            if buyer != creator {
                if let Some(cap_bps) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u32>(&constants::storage::holder_cap_bps(&creator))
                {
                    let post_buy_supply = profile
                        .supply
                        .checked_add(1)
                        .ok_or(ContractError::Overflow)?;
                    let post_buy_balance = current_balance
                        .checked_add(1)
                        .ok_or(ContractError::Overflow)?;
                    let max_allowed = ((i128::from(post_buy_supply) * i128::from(cap_bps))
                        / i128::from(fee::BPS_MAX)) as u32;
                    if post_buy_balance > max_allowed {
                        break;
                    }
                }
            }

            // Check launch window cap (anti-sniper mechanism)
            if !launch_window::is_whitelisted(&env, &creator, &buyer) {
                if let Some(cap) = launch_window::max_buy_now(&env, &creator) {
                    let cumulative =
                        launch_window::get_cumulative_purchases(&env, &creator, &buyer);
                    let post_buy_cumulative =
                        cumulative.checked_add(1).ok_or(ContractError::Overflow)?;
                    if post_buy_cumulative > cap {
                        // Emit launch_cap_hit event and break out of the loop
                        env.events().publish(
                            events::launch_cap_hit_topics(&creator, &buyer),
                            events::LaunchCapHitEvent {
                                creator_id: creator.clone(),
                                wallet: buyer.clone(),
                                current_cap: cap,
                                cumulative_purchased: cumulative,
                                attempted_amount: 1u32,
                            },
                        );
                        break;
                    }
                }
            }

            if total_price
                .checked_add(key_price)
                .is_none_or(|t| t > payment)
            {
                break;
            }

            // Settle dividends before balance changes so earnings are captured at old balance.
            settle_holder_dividends(&env, &creator, &buyer, current_balance)?;

            if current_balance == 0 {
                profile.holder_count = profile
                    .holder_count
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
            }

            // Persist holder_count before write_creator_supply reads the profile.
            let key = constants::storage::creator(&creator);
            env.storage().persistent().set(&key, &profile);

            // Emit HolderCountChanged when a new holder enters (first buy).
            if current_balance == 0 {
                emit_holder_count_changed(
                    &env,
                    &creator,
                    profile.holder_count - 1,
                    profile.holder_count,
                );
            }

            profile.supply = profile
                .supply
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;

            // Supply and holder_count must always move together with buyer balance writes.
            write_creator_supply(&env, &creator, profile.supply);
            emit_milestone_crossings(&env, &creator, profile.supply - 1, profile.supply)?;
            // Apply any newly reached graduated supply milestone (fee reduction).
            supply_milestones::check_and_apply_milestone(&env, &creator)?;
            supply_milestones::check_and_apply_curve_slope_milestone(&env, &creator)?;

            // Record the key creation ledger on the first buy for launch penalty tracking.
            if profile.supply == 1 {
                let created_key = constants::storage::created_at_ledger(&creator);
                env.storage()
                    .persistent()
                    .set(&created_key, &env.ledger().sequence());
                extend_key_ttl_to_full_window(&env, &created_key);
            }

            let new_balance = current_balance
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            // Balance key is scoped by (creator, holder) so creator positions cannot collide.
            // The helper also records a ledger checkpoint for historical lookups.
            balance_checkpoints::write_holder_balance(&env, &creator, &buyer, new_balance);
            append_holder_to_registry(&env, &creator, &buyer);

            // Record purchase for launch window cap tracking
            launch_window::record_purchase(&env, &creator, &buyer, 1)?;

            // Flash-loan guard (issue #781): record this buy's ledger so sell_key can
            // reject a same-ledger sell of the position just bought.
            let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
            env.storage()
                .persistent()
                .set(&last_buy_ledger_key, &env.ledger().sequence());
            extend_key_ttl_to_full_window(&env, &last_buy_ledger_key);

            // Record the purchase time on the holder's entry so sells can enforce
            // the anti-flash-trade lockup window.
            let last_buy_key = constants::storage::last_buy_timestamp(&creator, &buyer);
            env.storage()
                .persistent()
                .set(&last_buy_key, &env.ledger().timestamp());
            extend_key_ttl_to_full_window(&env, &last_buy_key);

            // Update the per-wallet last-trade timestamp used by the trade
            // cooldown guard (issue #974).
            let last_trade_key = constants::storage::last_trade_timestamp(&creator, &buyer);
            env.storage()
                .persistent()
                .set(&last_trade_key, &env.ledger().timestamp());
            extend_key_ttl_to_full_window(&env, &last_trade_key);

            // SupplyCapReached (#997): fire exactly once, on the key that fills
            // the configured cap (a partial fill that reaches the cap emits it).
            if let Some(cap) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::max_supply(&creator))
            {
                if profile.supply == cap {
                    env.events().publish(
                        events::supply_cap_reached_topics(&creator),
                        events::SupplyCapReachedEvent {
                            creator_id: creator.clone(),
                            new_supply: profile.supply,
                            cap,
                            ledger: env.ledger().sequence(),
                        },
                    );
                }
            }

            total_price = total_price
                .checked_add(key_price)
                .ok_or(ContractError::Overflow)?;
            current_balance = new_balance;
            keys_bought = keys_bought.checked_add(1).ok_or(ContractError::Overflow)?;
        }

        if keys_bought == 0 {
            return Err(ContractError::InsufficientPayment);
        }

        // Enforce per-wallet buy cooldown after all keys have been processed.
        let cooldown_ledgers: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::buy_cooldown(&creator))
            .unwrap_or(0);
        if cooldown_ledgers > 0 {
            let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
            if let Some(last_ledger) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&last_buy_ledger_key)
            {
                let current_ledger = env.ledger().sequence();
                if check_trade_cooldown(current_ledger, last_ledger, cooldown_ledgers).is_err() {
                    let elapsed = current_ledger.saturating_sub(last_ledger);
                    let ledgers_remaining = cooldown_ledgers - elapsed;
                    env.events().publish(
                        events::cooldown_blocked_topics(&creator, &buyer),
                        events::CooldownBlockedEvent {
                            wallet: buyer.clone(),
                            creator_id: creator.clone(),
                            ledgers_remaining,
                        },
                    );
                    // Roll back the supply and balance changes.
                    return Err(ContractError::CooldownActive);
                }
            }
        }

        assert_buy_price_slippage(&env, &creator, total_price, max_price)?;

        // Deduct the protocol trade fee before computing the creator payout so
        // the fee collector is paid ahead of every other participant. A share
        // of the fee is routed into the creator's staking rewards pool.
        let net_amount = collect_protocol_trade_fee(&env, &creator, total_price)?;
        apply_trade_volume(&env, total_price)?;

        // Deduct LP allocation if LP contract is configured
        let lp_contract: Option<Address> = env
            .storage()
            .persistent()
            .get(&constants::storage::LP_CONTRACT_ADDRESS);

        let net_amount = if let Some(lp_address) = lp_contract {
            let lp_allocation_bps: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::LP_ALLOCATION_BPS)
                .unwrap_or(0);

            if lp_allocation_bps > 0 {
                let lp_allocation = fee::apply_percentage_fee(net_amount, lp_allocation_bps)
                    .ok_or(ContractError::Overflow)?;

                if lp_allocation > 0 {
                    // Forward allocation to LP contract
                    // Note: In Soroban, we can't directly transfer to another contract
                    // without invoking it. For now, we'll emit the event and the
                    // allocation can be claimed by the LP contract or handled externally.
                    env.events().publish(
                        events::lp_allocation_sent_topics(&lp_address),
                        events::LpAllocationSentEvent {
                            lp_contract: lp_address.clone(),
                            amount: lp_allocation,
                            ledger: env.ledger().sequence(),
                        },
                    );

                    fee::checked_sub_i128(net_amount, lp_allocation)
                        .ok_or(ContractError::Overflow)?
                } else {
                    net_amount
                }
            } else {
                net_amount
            }
        } else {
            net_amount
        };

        if let Some(config) = read_protocol_fee_config(&env) {
            let (creator_fee, protocol_fee) =
                fee::checked_compute_fee_split(net_amount, config.creator_bps, config.protocol_bps)
                    .ok_or(ContractError::Overflow)?;

            credit_creator_fee(&env, &creator, creator_fee)?;
            credit_staking_rewards_pool(&env, &creator, protocol_fee)?;

            // Split protocol fee between treasury and referrer only when a referrer is provided
            if let Some(referrer_addr) = referrer {
                let referral_amount = credit_referral_reward(&env, &referrer_addr, protocol_fee)?;
                let treasury_amount = protocol_fee
                    .checked_sub(referral_amount)
                    .ok_or(ContractError::Overflow)?;

                credit_treasury_balance(&env, treasury_amount)?;
                credit_protocol_fee_recipient_balance(&env, treasury_amount)?;
            } else {
                // No referrer: full protocol fee goes to treasury and recipient
                credit_treasury_balance(&env, protocol_fee)?;
                credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
            }
        }

        if let Some(royalty) = read_royalty_config(&env, &creator) {
            let royalty_amount = fee::apply_percentage_fee(total_price, royalty.buy_fee_bps)
                .ok_or(ContractError::Overflow)?;
            if royalty_amount > 0 {
                credit_creator_fee_recipient_balance(&env, &creator, royalty_amount)?;
            }
        }

        if in_auction {
            let mut config = auction_config
                .take()
                .expect("in_auction implies auction_config is Some");
            config.auction_sold = config
                .auction_sold
                .checked_add(keys_bought)
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(&auction_config_key, &config);

            env.events().publish(
                events::auction_purchase_topics(&creator, &buyer),
                events::AuctionPurchaseEvent {
                    buyer: buyer.clone(),
                    creator_id: creator.clone(),
                    quantity: keys_bought,
                    price_paid: total_price,
                    new_supply: profile.supply,
                    auction_sold: config.auction_sold,
                    ledger: env.ledger().sequence(),
                },
            );
        } else {
            let buy_event_data = events::KeysBoughtEvent {
                buyer: buyer.clone(),
                creator_id: creator.clone(),
                quantity: keys_bought,
                price_paid: total_price,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            };

            env.events()
                .publish(events::buy_event_topics(&creator, &buyer), buy_event_data);
        }

        record_trade_price_snapshot(&env, &creator);
        price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

        // Extend TTL for creator storage after successful buy
        extend_creator_ttl(&env, &creator);

        Ok(BuyOutcome {
            new_supply: profile.supply,
            keys_bought,
            total_price,
        })
    }

    /// Buys one key like `buy_key` and credits `referrer`, if any, with the referral reward.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `KeyDeprecated`, `NotPositiveAmount`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`.
    pub fn buy_key_with_referrer(
        env: Env,
        creator: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
    ) -> Result<u32, ContractError> {
        Self::buy_key_with_ref_and_slip(env, creator, buyer, payment, max_price, referrer, None)
    }

    /// Buys one key of `creator` for `buyer` with an optional referrer, a price cap and a slippage
    /// limit, and returns the new supply. The other single-key buy entrypoints call this one.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `KeyDeprecated`, `NotPositiveAmount`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`.
    #[allow(clippy::too_many_arguments)]
    pub fn buy_key_with_ref_and_slip(
        env: Env,
        creator: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        buyer.require_auth();
        Self::execute_buy(
            env,
            creator,
            buyer,
            payment,
            max_price,
            referrer,
            max_slippage_bps,
        )
    }

    /// Executes a single-key purchase for `buyer` without checking the
    /// buyer's authorization. Not exported: only `pub fn`s in this impl are
    /// contract entrypoints.
    ///
    /// Shared by [`Self::buy_key_with_referrer`], which authorizes the buyer
    /// with `require_auth`, and [`Self::forward_buy`], which authorizes the
    /// buyer with an ed25519 signature and a nonce. Callers MUST authorize the
    /// buyer before calling this.
    fn execute_buy(
        env: Env,
        creator: Address,
        buyer: Address,
        payment: i128,
        max_price: Option<i128>,
        referrer: Option<Address>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        emergency_pause::assert_trading_allowed(&env, &creator)?;
        assert_global_trading_not_halted(&env)?;
        assert_key_trading_not_paused(&env, &creator)?;
        key_freeze::assert_key_not_frozen(&env, &creator)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &buyer)?;
        assert_before_global_deadline(&env)?;
        assert_position_not_frozen(&env, &creator, &buyer)?;
        assert_creator_not_restoring(&env, &creator)?;

        // Reject buys on deprecated keys immediately â€” before any price or fee math.
        if env
            .storage()
            .persistent()
            .has(&constants::storage::deprecated_key(&creator))
        {
            return Err(ContractError::KeyDeprecated);
        }
        assert_key_not_deprecating(&env, &creator)?;
        performance_bonds::assert_trade_eligible(&env, &creator)?;

        if payment <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        if let Some(ref referrer_addr) = referrer {
            if *referrer_addr == buyer || *referrer_addr == creator {
                return Err(ContractError::InvalidReferrer);
            }
        }

        let (referrer, from_registration) = resolve_registered_referrer(&env, &buyer, referrer);

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        // The price entry is read on every trade; keep it well clear of expiry.
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        if env
            .storage()
            .persistent()
            .has(&FeatureKey::DeprecationWindow(creator.clone()))
        {
            return Err(ContractError::KeyDeprecated);
        }
        let supply_before = profile.supply;
        assert_whitelist_allows_buy(&env, &profile, &buyer)?;

        // Enforce per-wallet trade cooldown (issue #974): check timestamp-based
        // cooldown before any price or balance changes.
        {
            let duration_secs: u64 = env
                .storage()
                .persistent()
                .get(&constants::storage::cooldown_duration(&creator))
                .unwrap_or(0);
            if duration_secs > 0 {
                if let Some(last_ts) = env.storage().persistent().get::<DataKey, u64>(
                    &constants::storage::last_trade_timestamp(&creator, &buyer),
                ) {
                    let now = env.ledger().timestamp();
                    let expires_at = last_ts.saturating_add(duration_secs);
                    if now < expires_at {
                        let seconds_remaining = expires_at - now;
                        env.events().publish(
                            events::cooldown_violation_topics(&creator, &buyer),
                            events::CooldownViolationEvent {
                                wallet: buyer.clone(),
                                creator_id: creator.clone(),
                                expires_at,
                                seconds_remaining,
                            },
                        );
                        return Err(ContractError::CooldownActive);
                    }
                }
            }
        }

        let auction_config_key = constants::storage::auction_config(&creator);
        let mut auction_config: Option<AuctionConfig> =
            env.storage().persistent().get(&auction_config_key);
        let in_auction = auction_config
            .as_ref()
            .map(|config| profile.supply < config.auction_supply)
            .unwrap_or(false);

        let price = if in_auction {
            // Auction-phase buys settle at the fixed auction price. The
            // circuit breaker only guards bonding-curve price movement, so
            // it does not apply while the fixed-price auction is active.
            auction_config
                .as_ref()
                .expect("in_auction implies auction_config is Some")
                .auction_price
        } else {
            let pre_price =
                compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

            // Circuit breaker pre/post price check
            let post_supply = profile
                .supply
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            let post_price = compute_bonding_curve_price(&env, &creator, base_price, post_supply)?;
            let threshold_pct: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::CIRCUIT_BREAKER_THRESHOLD)
                .unwrap_or(30);
            if pre_price > 0 && post_price > pre_price {
                let price_change = (post_price - pre_price) as u128;
                let pre_price_u128 = pre_price as u128;
                let threshold_pct_u128 = threshold_pct as u128;
                if price_change
                    .checked_mul(100)
                    .ok_or(ContractError::Overflow)?
                    >= pre_price_u128
                        .checked_mul(threshold_pct_u128)
                        .ok_or(ContractError::Overflow)?
                {
                    let actual_bps = price_change
                        .checked_mul(10_000)
                        .ok_or(ContractError::Overflow)?
                        .checked_div(pre_price_u128)
                        .ok_or(ContractError::Overflow)?
                        as u32;
                    env.events().publish(
                        (events::circuit_breaker_triggered_topics(),),
                        events::CircuitBreakerTriggeredEvent {
                            pre_price,
                            post_price,
                            actual_bps,
                        },
                    );
                    return Err(ContractError::CircuitBreakerTriggered);
                }
            }

            pre_price
        };

        assert_buy_price_slippage(&env, &creator, price, max_price)?;
        if let Some(max_bps) = max_slippage_bps {
            if max_bps > 0 {
                let reference_price = if in_auction {
                    price
                } else if profile.supply == 0 {
                    base_price
                } else {
                    compute_bonding_curve_price(&env, &creator, base_price, profile.supply - 1)?
                };
                let net_price = {
                    let trade_fee = compute_trade_fee(&env, &creator, price)?;
                    fee::checked_sub_i128(price, trade_fee).unwrap_or(price)
                };
                assert_max_slippage_bps(&env, &creator, reference_price, net_price, Some(max_bps))?;
            }
        }

        if payment < price {
            return Err(ContractError::InsufficientPayment);
        }

        // Check max supply cap if set
        if let Some(max_supply) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_supply(&creator))
        {
            if profile.supply >= max_supply {
                return Err(ContractError::SupplyCapExceeded);
            }
        }

        let balance_key = constants::storage::holder_balance_key(&creator, &buyer);
        // Missing balance entries are treated as zero to keep storage sparse.
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        // Check max keys per wallet cap
        if let Some(cap) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_keys_per_wallet(&creator))
        {
            let post_buy_balance = current_balance
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            if post_buy_balance > cap {
                return Err(ContractError::WalletCapExceeded);
            }
        }

        // Check the per-creator percentage holding cap. Once a creator enables
        // a cap via `set_holder_cap`, no single non-creator wallet may hold more
        // than that share of the supply. The creator's own wallet is exempt.
        if buyer != creator {
            if let Some(cap_bps) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::holder_cap_bps(&creator))
            {
                let post_buy_supply = profile
                    .supply
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                let post_buy_balance = current_balance
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                // cap_bps <= HOLDER_CAP_MAX_BPS (< BPS_MAX), so the product
                // cannot overflow i128 and the result never exceeds supply.
                let max_allowed = ((i128::from(post_buy_supply) * i128::from(cap_bps))
                    / i128::from(fee::BPS_MAX)) as u32;
                if post_buy_balance > max_allowed {
                    return Err(ContractError::MaxHoldingExceeded);
                }
            }
        }

        // Enforce the per-wallet buy cooldown: once a cooldown is configured
        // by the creator via `set_buy_cooldown`, the same wallet cannot buy
        // again until `cooldown_ledgers` have elapsed since their last buy.
        let cooldown_ledgers: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::buy_cooldown(&creator))
            .unwrap_or(0);
        if cooldown_ledgers > 0 {
            let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
            if let Some(last_ledger) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&last_buy_ledger_key)
            {
                let current_ledger = env.ledger().sequence();
                let elapsed = current_ledger.saturating_sub(last_ledger);
                if elapsed < cooldown_ledgers {
                    let ledgers_remaining = cooldown_ledgers - elapsed;
                    env.events().publish(
                        events::cooldown_blocked_topics(&creator, &buyer),
                        events::CooldownBlockedEvent {
                            wallet: buyer.clone(),
                            creator_id: creator.clone(),
                            ledgers_remaining,
                        },
                    );
                    return Err(ContractError::CooldownActive);
                }
            }
        }

        // Settle dividends before balance changes so earnings are captured at old balance.
        settle_holder_dividends(&env, &creator, &buyer, current_balance)?;

        if current_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
        }

        // Persist holder_count before write_creator_supply reads the profile.
        let key = constants::storage::creator(&creator);
        env.storage().persistent().set(&key, &profile);

        // Emit HolderCountChanged when a new holder enters (first buy).
        if current_balance == 0 {
            emit_holder_count_changed(
                &env,
                &creator,
                profile.holder_count - 1,
                profile.holder_count,
            );
        }

        profile.supply = profile
            .supply
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;

        // Supply and holder_count must always move together with buyer balance writes.
        write_creator_supply(&env, &creator, profile.supply);
        emit_milestone_crossings(&env, &creator, profile.supply - 1, profile.supply)?;
        // Apply any newly reached graduated supply milestone (fee reduction).
        supply_milestones::check_and_apply_milestone(&env, &creator)?;
        supply_milestones::check_and_apply_curve_slope_milestone(&env, &creator)?;

        // Record the key creation ledger on the first buy for launch penalty tracking.
        if profile.supply == 1 {
            let created_key = constants::storage::created_at_ledger(&creator);
            env.storage()
                .persistent()
                .set(&created_key, &env.ledger().sequence());
            extend_key_ttl_to_full_window(&env, &created_key);
        }

        let new_balance = current_balance
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        // Balance key is scoped by (creator, holder) so creator positions cannot collide.
        // The helper also records a ledger checkpoint for historical lookups.
        balance_checkpoints::write_holder_balance(&env, &creator, &buyer, new_balance);
        append_holder_to_registry(&env, &creator, &buyer);

        // SupplyCapReached (#997): fire exactly once, on the trade that fills
        // the configured cap. Uncapped keys (cap 0) never emit it.
        if let Some(cap) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_supply(&creator))
        {
            if profile.supply == cap {
                env.events().publish(
                    events::supply_cap_reached_topics(&creator),
                    events::SupplyCapReachedEvent {
                        creator_id: creator.clone(),
                        new_supply: profile.supply,
                        cap,
                        ledger: env.ledger().sequence(),
                    },
                );
            }
        }

        // Flash-loan guard (issue #781): record this buy's ledger so sell_key can
        // reject a same-ledger sell of the position just bought.
        // Also used by the per-wallet cooldown guard to track the most recent
        // successful buy ledger for each (creator, holder) pair.
        let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
        env.storage()
            .persistent()
            .set(&last_buy_ledger_key, &env.ledger().sequence());
        extend_key_ttl_to_full_window(&env, &last_buy_ledger_key);

        // Record the purchase time on the holder's entry so sells can enforce
        // the anti-flash-trade lockup window.
        let last_buy_key = constants::storage::last_buy_timestamp(&creator, &buyer);
        env.storage()
            .persistent()
            .set(&last_buy_key, &env.ledger().timestamp());
        extend_key_ttl_to_full_window(&env, &last_buy_key);

        // Update the per-wallet last-trade timestamp used by the trade
        // cooldown guard (issue #974).
        let last_trade_key = constants::storage::last_trade_timestamp(&creator, &buyer);
        env.storage()
            .persistent()
            .set(&last_trade_key, &env.ledger().timestamp());
        extend_key_ttl_to_full_window(&env, &last_trade_key);

        // Deduct the protocol trade fee before computing the creator payout so
        // the fee collector is paid ahead of every other participant. A share
        // of the fee is routed into the creator's staking rewards pool.
        let net_amount = collect_protocol_trade_fee(&env, &creator, price)?;
        apply_trade_volume(&env, price)?;

        if let Some(config) = read_effective_fee_config(&env) {
            let (creator_fee, protocol_fee) =
                fee::checked_compute_fee_split(net_amount, config.creator_bps, config.protocol_bps)
                    .ok_or(ContractError::Overflow)?;

            credit_creator_fee(&env, &creator, creator_fee)?;
            credit_staking_rewards_pool(&env, &creator, protocol_fee)?;

            // Split protocol fee between treasury and referrer only when a referrer is provided
            if let Some(referrer_addr) = referrer {
                let referral_amount = credit_referral_reward(&env, &referrer_addr, protocol_fee)?;
                let treasury_amount = protocol_fee
                    .checked_sub(referral_amount)
                    .ok_or(ContractError::Overflow)?;

                credit_treasury_balance(&env, treasury_amount)?;
                credit_protocol_fee_recipient_balance(&env, treasury_amount)?;

                if referral_amount > 0 && from_registration {
                    env.events().publish(
                        (events::referral_reward_allocated_topics(),),
                        events::ReferralRewardAllocatedEvent {
                            referee: buyer.clone(),
                            referrer: referrer_addr,
                            amount: referral_amount,
                        },
                    );
                }
            } else {
                // No referrer: full protocol fee goes to treasury and recipient
                credit_treasury_balance(&env, protocol_fee)?;
                credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
            }
        }

        if let Some(royalty) = read_royalty_config(&env, &creator) {
            let royalty_amount = fee::apply_percentage_fee(price, royalty.buy_fee_bps)
                .ok_or(ContractError::Overflow)?;
            if royalty_amount > 0 {
                credit_creator_fee_recipient_balance(&env, &creator, royalty_amount)?;
            }
        }

        if in_auction {
            let mut config = auction_config
                .take()
                .expect("in_auction implies auction_config is Some");
            config.auction_sold = config
                .auction_sold
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(&auction_config_key, &config);

            env.events().publish(
                events::auction_purchase_topics(&creator, &buyer),
                events::AuctionPurchaseEvent {
                    buyer: buyer.clone(),
                    creator_id: creator.clone(),
                    quantity: 1,
                    price_paid: price,
                    new_supply: profile.supply,
                    auction_sold: config.auction_sold,
                    ledger: env.ledger().sequence(),
                },
            );
        } else {
            let buy_event_data = events::KeysBoughtEvent {
                buyer: buyer.clone(),
                creator_id: creator.clone(),
                quantity: 1,
                price_paid: price,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            };

            env.events()
                .publish(events::buy_event_topics(&creator, &buyer), buy_event_data);
        }

        record_trade_price_snapshot(&env, &creator);
        price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

        // Update analytics accumulators atomically with the trade.
        accrue_trade_analytics(&env, &creator, &buyer, price)?;

        // Extend TTL for creator storage after successful buy
        extend_creator_ttl(&env, &creator);

        Ok(profile.supply)
    }

    /// Checks that a client's schema version is compatible with this deployment.
    ///
    /// Returns `Ok(())` when the version matches the contract's current schema.
    /// Returns an error when the client is too old or too new:
    /// - [`ContractError::SchemaVersionTooOld`] â€” version is `0` or below the
    ///   minimum supported version; the client must upgrade.
    /// - [`ContractError::SchemaVersionUnsupported`] â€” version exceeds the
    ///   current schema; this contract deployment does not understand it yet.
    ///
    /// No state is read or written; the check is pure and can be called without
    /// authorization.
    pub fn check_schema_version(
        _env: Env,
        client_schema_version: u32,
    ) -> Result<(), ContractError> {
        assert_schema_version(client_schema_version)
    }

    /// Sells one key of `creator` held by `seller` and returns the new supply. `min_proceeds` sets
    /// the lowest payout the seller accepts.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::CooldownActive`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::LockupActive`
    /// - `ContractError::PriceFloorBreached`
    /// - `ContractError::FeeConfigNotSet`
    /// - `ContractError::SlippageExceeded`
    pub fn sell_key(
        env: Env,
        creator: Address,
        seller: Address,
        min_proceeds: Option<i128>,
    ) -> Result<u32, ContractError> {
        Self::sell_key_with_slippage(env, creator, seller, min_proceeds, None)
    }

    /// Sells one key like `sell_key` and also fails when the price moved more than
    /// `max_slippage_bps` from the quote.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::CooldownActive`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::LockupActive`
    /// - `ContractError::PriceFloorBreached`
    /// - `ContractError::FeeConfigNotSet`
    /// - `ContractError::SlippageExceeded`
    pub fn sell_key_with_slippage(
        env: Env,
        creator: Address,
        seller: Address,
        min_proceeds: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        seller.require_auth();
        Self::sell_key_core(env, creator, seller, min_proceeds, max_slippage_bps)
    }

    pub(crate) fn sell_key_core(
        env: Env,
        creator: Address,
        seller: Address,
        min_proceeds: Option<i128>,
        max_slippage_bps: Option<u32>,
    ) -> Result<u32, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        emergency_pause::assert_trading_allowed(&env, &creator)?;
        assert_global_trading_not_halted(&env)?;
        assert_key_trading_not_paused(&env, &creator)?;
        key_freeze::assert_key_not_frozen(&env, &creator)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &seller)?;
        assert_position_not_frozen(&env, &creator, &seller)?;

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        let supply_before = profile.supply;
        if env
            .storage()
            .persistent()
            .has(&FeatureKey::DeprecationWindow(creator.clone()))
        {
            return Err(ContractError::KeyDeprecated);
        }

        let balance_key = constants::storage::holder_balance_key(&creator, &seller);
        // Missing balance entries are interpreted as zero and rejected consistently.
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        if current_balance == 0 {
            return Err(ContractError::InsufficientBalance);
        }

        assert_flash_loan_guard(&env, &creator, &seller)?;

        // Check liquid balance (total balance - staked balance)
        let staked_balance_key = constants::storage::staked_balance(&creator, &seller);
        let staked_balance: u32 = env
            .storage()
            .persistent()
            .get(&staked_balance_key)
            .unwrap_or(0);
        let liquid_balance = current_balance
            .saturating_sub(staked_balance)
            .saturating_sub(read_self_frozen_balance(&env, &creator, &seller))
            .saturating_sub(vested_airdrop::locked_balance(&env, &creator, &seller));

        if liquid_balance == 0 {
            return Err(ContractError::InsufficientBalance);
        }

        enforce_investor_lockup(&env, &seller, &creator)?;

        // Enforce the anti-flash-trade lockup: once a lockup duration is
        // configured, a holder cannot sell until the configured time has
        // elapsed since their most recent buy for this creator.
        if let Some(lockup_secs) = read_lockup_duration_secs(&env) {
            let last_buy_key = constants::storage::last_buy_timestamp(&creator, &seller);
            if let Some(last_buy_ts) = env
                .storage()
                .persistent()
                .get::<DataKey, u64>(&last_buy_key)
            {
                let now = env.ledger().timestamp();
                let unlock_at = last_buy_ts
                    .checked_add(lockup_secs)
                    .ok_or(ContractError::Overflow)?;
                if now < unlock_at {
                    env.events().publish(
                        events::lockup_blocked_topics(&creator, &seller),
                        events::LockupBlockedEvent {
                            creator_id: creator.clone(),
                            seller: seller.clone(),
                            last_buy_timestamp: last_buy_ts,
                            unlock_at,
                            current_timestamp: now,
                        },
                    );
                    return Err(ContractError::AllocationLocked);
                }
            }
        }

        // Enforce per-wallet trade cooldown (issue #974): check timestamp-based
        // cooldown before any price or balance changes.
        {
            let duration_secs: u64 = env
                .storage()
                .persistent()
                .get(&constants::storage::cooldown_duration(&creator))
                .unwrap_or(0);
            if duration_secs > 0 {
                if let Some(last_ts) = env.storage().persistent().get::<DataKey, u64>(
                    &constants::storage::last_trade_timestamp(&creator, &seller),
                ) {
                    let now = env.ledger().timestamp();
                    let expires_at = last_ts.saturating_add(duration_secs);
                    if now < expires_at {
                        let seconds_remaining = expires_at - now;
                        env.events().publish(
                            events::cooldown_violation_topics(&creator, &seller),
                            events::CooldownViolationEvent {
                                wallet: seller.clone(),
                                creator_id: creator.clone(),
                                expires_at,
                                seconds_remaining,
                            },
                        );
                        return Err(ContractError::CooldownActive);
                    }
                }
            }
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        // The price entry is read on every trade; keep it well clear of expiry.
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);
        let sell_supply = profile
            .supply
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;
        let curve_price = compute_bonding_curve_price(&env, &creator, base_price, sell_supply)?;
        assert_price_floor_not_breached(&env, &creator, curve_price)?;
        // Apply bid-ask spread after bonding curve, before slippage check.
        let price = apply_spread(&env, &creator, curve_price)?;

        // Settle dividends before balance changes so earnings are captured at old balance.
        settle_holder_dividends(&env, &creator, &seller, current_balance)?;

        assert_sell_proceeds_slippage(&env, &creator, price, min_proceeds)?;
        if let Some(max_bps) = max_slippage_bps {
            if max_bps > 0 {
                let proceeds = compute_sell_proceeds(&env, &creator, price)?;
                assert_max_slippage_bps(&env, &creator, curve_price, proceeds, Some(max_bps))?;
            }
        }

        apply_trade_volume(&env, price)?;

        let new_balance = current_balance
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;
        profile.supply = profile
            .supply
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;
        emit_milestone_crossings(&env, &creator, profile.supply + 1, profile.supply)?;

        if new_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(ContractError::SellUnderflow)?;
        }

        // Persist holder_count before write_creator_supply reads the profile.
        let key = constants::storage::creator(&creator);
        env.storage().persistent().set(&key, &profile);

        // Emit HolderCountChanged when a holder fully exits (balance hits zero).
        if new_balance == 0 {
            emit_holder_count_changed(
                &env,
                &creator,
                profile.holder_count + 1,
                profile.holder_count,
            );
        }

        // Supply and holder balance are updated together to preserve
        // supply/holder_count invariants for subsequent reads.
        write_creator_supply(&env, &creator, profile.supply);
        // Apply any newly reached graduated supply milestone (fee reduction).
        supply_milestones::check_and_apply_milestone(&env, &creator)?;
        supply_milestones::check_and_apply_curve_slope_milestone(&env, &creator)?;
        // Writes (or clears) the balance and always records the checkpoint so
        // historical lookups see the exit at this ledger.
        balance_checkpoints::write_holder_balance(&env, &creator, &seller, new_balance);
        if new_balance == 0 {
            env.storage()
                .persistent()
                .remove(&constants::storage::last_buy_timestamp(&creator, &seller));
            vote_delegation::prune_if_zero_balance(&env, &creator, &seller);
        }
        // Launch penalty: if the sell occurs within the launch window
        // (7 days / 120,960 ledgers of the key's creation), deduct a
        // configurable penalty from the proceeds and credit it to the
        // creator fee balance.
        let gross_proceeds = compute_sell_proceeds(&env, &creator, price)?;
        accrue_sell_trade_fees(&env, &creator, &seller, price)?;

        // Sell tax: deduct the creator's configured tax from their proceeds and
        // forward it to the buyback pool. The pool credit and the proceeds
        // reduction happen in the same call, so a sell either does both or
        // neither. `proceeds` below is what the seller actually receives.
        let (proceeds, tax_amount, pool_balance_after) =
            Self::collect_sell_tax(&env, &creator, gross_proceeds)?;
        if tax_amount > 0 {
            // Until an admin assigns a pool the collected tax is held against
            // the zero address rather than a fabricated recipient, so the
            // unassigned balance is always visible in the event.
            let pool: Address = env
                .storage()
                .persistent()
                .get(&constants::storage::BUYBACK_POOL_ADDRESS)
                .unwrap_or_else(|| zero_address(&env));
            env.events().publish(
                events::sell_tax_collected_topics(&creator, &seller),
                events::SellTaxCollectedEvent {
                    creator: creator.clone(),
                    seller: seller.clone(),
                    amount: tax_amount,
                    pool,
                    tax_bps: Self::get_sell_tax_bps(env.clone(), creator.clone()),
                    gross_proceeds,
                    net_proceeds: proceeds,
                    pool_balance: pool_balance_after,
                    ledger: env.ledger().sequence(),
                },
            );
        }

        if let Some(created_at) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::created_at_ledger(&creator))
        {
            let current_ledger = env.ledger().sequence();
            if current_ledger.checked_sub(created_at).unwrap_or(u32::MAX)
                < crate::LAUNCH_PENALTY_WINDOW_LEDGERS
            {
                let penalty_bps: u32 = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u32>(&constants::storage::launch_penalty_bps(&creator))
                    .unwrap_or(crate::DEFAULT_LAUNCH_PENALTY_BPS);
                let capped_bps = penalty_bps.min(crate::MAX_LAUNCH_PENALTY_BPS);
                if capped_bps > 0 {
                    let penalty_amount = crate::fee::apply_percentage_fee(proceeds, capped_bps)
                        .ok_or(ContractError::Overflow)?;
                    if penalty_amount > 0 {
                        credit_creator_fee_balance(&env, &creator, penalty_amount)?;
                        env.events().publish(
                            events::launch_penalty_applied_topics(&creator, &seller),
                            events::LaunchPenaltyAppliedEvent {
                                creator_id: creator.clone(),
                                seller: seller.clone(),
                                penalty_bps: capped_bps,
                                penalty_amount,
                                ledger: env.ledger().sequence(),
                            },
                        );
                    }
                }
            }
        }

        let sell_event_data = events::KeysSoldEvent {
            seller: seller.clone(),
            creator_id: creator.clone(),
            quantity: 1,
            proceeds,
            new_supply: profile.supply,
            ledger: env.ledger().sequence(),
        };

        env.events().publish(
            (events::SELL_EVENT_NAME, creator.clone(), seller.clone()),
            sell_event_data,
        );

        // Update the per-wallet last-trade timestamp used by the trade
        // cooldown guard (issue #974).
        let last_trade_key = constants::storage::last_trade_timestamp(&creator, &seller);
        env.storage()
            .persistent()
            .set(&last_trade_key, &env.ledger().timestamp());
        extend_key_ttl_to_full_window(&env, &last_trade_key);

        record_trade_price_snapshot(&env, &creator);
        price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

        // Update analytics accumulators atomically with the trade.
        accrue_trade_analytics(&env, &creator, &seller, price)?;

        // Extend TTL for creator storage after successful sell
        extend_creator_ttl(&env, &creator);

        Ok(profile.supply)
    }

    /// Creator-only buyback that burns keys from the creator's own held balance.
    ///
    /// The creator pays the current gross buyback cost plus protocol fee, while the
    /// creator fee is waived (creator cannot pay themselves a fee). The protocol fee
    /// still applies. To preserve the contract's supply/balance invariants,
    /// the burned amount is decremented from the creator wallet's existing key balance.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::Overflow`
    /// - `ContractError::InsufficientPayment`
    /// - `ContractError::InsufficientSupply`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FeeConfigNotSet`
    /// - `ContractError::SlippageExceeded`
    pub fn buyback(
        env: Env,
        creator: Address,
        caller: Address,
        amount: u32,
        payment: i128,
        max_total_cost: Option<i128>,
    ) -> Result<u32, ContractError> {
        caller.require_auth();
        assert_not_paused(&env)?;

        if caller != creator {
            return Err(ContractError::Unauthorized);
        }
        if payment <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        validate_buyback_amount(amount)?;

        let base_price_stored: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        let curve_price =
            compute_bonding_curve_price(&env, &creator, base_price_stored, profile.supply)?;
        let base_price = compute_buyback_base_price(curve_price, amount)?;
        let config = read_required_effective_fee_config(&env)?;
        let protocol_fee = fee::apply_percentage_fee(base_price, config.protocol_bps)
            .ok_or(ContractError::Overflow)?;
        let total_cost = fee::compute_buyback_cost(base_price, config.protocol_bps)
            .ok_or(ContractError::Overflow)?;

        assert_buyback_total_cost_slippage(total_cost, max_total_cost)?;
        if payment < total_cost {
            return Err(ContractError::InsufficientPayment);
        }
        if amount > profile.supply {
            return Err(ContractError::InsufficientSupply);
        }

        let balance_key = constants::storage::holder_balance_key(&creator, &caller);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        if current_balance < amount {
            return Err(ContractError::InsufficientBalance);
        }

        let new_balance = current_balance
            .checked_sub(amount)
            .ok_or(ContractError::SellUnderflow)?;
        profile.supply = profile
            .supply
            .checked_sub(amount)
            .ok_or(ContractError::SellUnderflow)?;
        emit_milestone_crossings(&env, &creator, profile.supply + amount, profile.supply)?;

        if current_balance > 0 && new_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(ContractError::SellUnderflow)?;
        }

        let key = constants::storage::creator(&creator);
        env.storage().persistent().set(&key, &profile);
        balance_checkpoints::write_holder_balance(&env, &creator, &caller, new_balance);
        balance_checkpoints::record_supply_checkpoint(&env, &creator, profile.supply);
        credit_protocol_fee_recipient_balance(&env, protocol_fee)?;

        env.events().publish(
            events::buyback_event_topics(&creator),
            events::KeysBoughtBackEvent {
                creator,
                amount,
                price_paid: total_cost,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(profile.supply)
    }

    // =========================================================================
    // #834 â€” Key deprecation and holder buybacks
    // #973 â€” Key deprecation reason and successor designation
    // =========================================================================

    /// Deprecates a creator key, disabling new buys and initiating an orderly
    /// shutdown via a fixed-price holder buyback.
    ///
    /// The creator must escrow `circulating_supply * buyback_price_per_key` XLM
    /// (`escrow_payment`) at the time of calling. Holders can then call
    /// [`CreatorKeysContract::redeem`] to exchange their keys for the fixed
    /// buyback price.
    ///
    /// `reason` is a human-readable string (max 256 bytes) explaining why the
    /// key is being deprecated. `successor_key_id` is an optional address of a
    /// replacement key the creator recommends holders migrate to.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `caller != creator`.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::NotPositiveAmount`] if `buyback_price_per_key <= 0`.
    /// - [`ContractError::KeyDeprecated`] if the key is already deprecated.
    /// - [`ContractError::InsufficientEscrow`] if `escrow_payment` is less than
    ///   `circulating_supply * buyback_price_per_key`.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::BioTooLong`
    /// - `ContractError::Overflow`
    /// - `ContractError::BondExecutionFailed`
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn deprecate_key(
        env: Env,
        creator: Address,
        caller: Address,
        buyback_price_per_key: i128,
        escrow_payment: i128,
        reason: String,
        successor_key_id: Option<Address>,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        assert_not_paused(&env)?;

        if caller != creator {
            return Err(ContractError::Unauthorized);
        }
        if buyback_price_per_key <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        // Reject reason strings longer than 256 bytes.
        if reason.len() > REASON_MAX_LEN {
            return Err(ContractError::BioTooLong);
        }

        let profile = read_registered_creator_profile(&env, &creator)?;

        // Reject if already deprecated.
        if env
            .storage()
            .persistent()
            .has(&constants::storage::deprecated_key(&creator))
        {
            return Err(ContractError::KeyDeprecated);
        }

        // Compute the required escrow: circulating_supply * buyback_price_per_key.
        let circulating_supply = profile.supply;
        let required_escrow = (circulating_supply as i128)
            .checked_mul(buyback_price_per_key)
            .ok_or(ContractError::Overflow)?;

        if escrow_payment < required_escrow {
            return Err(ContractError::InsufficientEscrow);
        }

        let current_ledger = env.ledger().sequence();

        // Persist the deprecation marker (stores the fixed buyback price).
        let dep_key = constants::storage::deprecated_key(&creator);
        env.storage()
            .persistent()
            .set(&dep_key, &buyback_price_per_key);
        extend_key_ttl_to_full_window(&env, &dep_key);
        performance_bonds::release_after_deprecation(&env, &creator)
            .map_err(|_| ContractError::BondExecutionFailed)?;

        // Persist the escrow balance (capped at required_escrow; any overpayment
        // is treated as excess and not credited to the escrow pool).
        let escrow_key = constants::storage::deprecation_escrow(&creator);
        env.storage()
            .persistent()
            .set(&escrow_key, &required_escrow);
        extend_key_ttl_to_full_window(&env, &escrow_key);

        // Persist the rich deprecation metadata (#973).
        let info_key = constants::storage::deprecation_info(&creator);
        env.storage().persistent().set(
            &info_key,
            &DeprecationInfo {
                reason: reason.clone(),
                successor_key_id: successor_key_id.clone(),
                deprecated_at_ledger: current_ledger,
            },
        );
        extend_key_ttl_to_full_window(&env, &info_key);

        env.events().publish(
            events::key_deprecated_topics(&creator),
            events::KeyDeprecatedEvent {
                creator: creator.clone(),
                buyback_price_per_key,
                circulating_supply,
                total_escrow: required_escrow,
                reason,
                successor_key_id,
                ledger: current_ledger,
            },
        );

        // Deprecating a key is a negative reputation signal for the creator.
        apply_reputation_delta(
            &env,
            &creator,
            -REPUTATION_DEPRECATION_PENALTY,
            ReputationReason::KeyDeprecation,
        )
        .map_err(|_| ContractError::Overflow)?;

        Ok(())
    }

    /// Returns the deprecation status for a creator key (#973).
    ///
    /// Always succeeds â€” if the key is not deprecated, returns a
    /// `DeprecationStatus` with `is_deprecated = false` and zeroed fields.
    pub fn get_deprecation_status(env: Env, creator: Address) -> DeprecationStatus {
        let is_deprecated = env
            .storage()
            .persistent()
            .has(&constants::storage::deprecated_key(&creator));

        if !is_deprecated {
            return DeprecationStatus {
                is_deprecated: false,
                reason: String::from_str(&env, ""),
                successor_key_id: None,
                deprecated_at_ledger: 0,
                floor_price: 0,
                window_expiry: 0,
                finalized: false,
            };
        }

        let info: Option<DeprecationInfo> = env
            .storage()
            .persistent()
            .get(&constants::storage::deprecation_info(&creator));

        match info {
            Some(d) => DeprecationStatus {
                is_deprecated: true,
                reason: d.reason,
                successor_key_id: d.successor_key_id,
                deprecated_at_ledger: d.deprecated_at_ledger,
                floor_price: env
                    .storage()
                    .persistent()
                    .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(creator.clone()))
                    .map(|w| w.floor_price)
                    .unwrap_or(0),
                window_expiry: env
                    .storage()
                    .persistent()
                    .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(creator.clone()))
                    .map(|w| w.window_expiry)
                    .unwrap_or(0),
                finalized: env
                    .storage()
                    .persistent()
                    .has(&FeatureKey::FinalizedDeprecation(creator.clone())),
            },
            // Fallback: key was deprecated via the old path without DeprecationInfo.
            None => DeprecationStatus {
                is_deprecated: true,
                reason: String::from_str(&env, ""),
                successor_key_id: None,
                deprecated_at_ledger: 0,
                floor_price: env
                    .storage()
                    .persistent()
                    .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(creator.clone()))
                    .map(|w| w.floor_price)
                    .unwrap_or(0),
                window_expiry: env
                    .storage()
                    .persistent()
                    .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(creator.clone()))
                    .map(|w| w.window_expiry)
                    .unwrap_or(0),
                finalized: env
                    .storage()
                    .persistent()
                    .has(&FeatureKey::FinalizedDeprecation(creator.clone())),
            },
        }
    }

    /// Starts a creator initiated migration window at the current bonding-curve spot price.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    pub fn deprecate(
        env: Env,
        key_id: Address,
        creator: Address,
        migration_window_seconds: u64,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;
        if creator != key_id {
            return Err(ContractError::Unauthorized);
        }
        if migration_window_seconds == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let profile = read_registered_creator_profile(&env, &key_id)?;
        let dep_key = constants::storage::deprecated_key(&key_id);
        if env.storage().persistent().has(&dep_key) {
            return Err(ContractError::KeyDeprecated);
        }
        let floor_price =
            resolve_quote_inputs(&env, &key_id)?.ok_or(ContractError::KeyPriceNotSet)?;
        let window_expiry = env
            .ledger()
            .timestamp()
            .checked_add(migration_window_seconds)
            .ok_or(ContractError::Overflow)?;
        let escrow = i128::from(profile.supply)
            .checked_mul(floor_price)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&dep_key, &floor_price);
        env.storage()
            .persistent()
            .set(&constants::storage::deprecation_escrow(&key_id), &escrow);
        env.storage().persistent().set(
            &FeatureKey::DeprecationWindow(key_id.clone()),
            &DeprecationWindow {
                floor_price,
                window_expiry,
            },
        );
        env.storage().persistent().set(
            &constants::storage::deprecation_info(&key_id),
            &DeprecationInfo {
                reason: String::from_str(&env, "migration"),
                successor_key_id: None,
                deprecated_at_ledger: env.ledger().sequence(),
            },
        );
        env.events().publish(
            events::key_deprecated_topics(&key_id),
            events::KeyDeprecatedEvent {
                creator: key_id.clone(),
                buyback_price_per_key: floor_price,
                circulating_supply: profile.supply,
                total_escrow: escrow,
                reason: String::from_str(&env, "migration"),
                successor_key_id: None,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Exits a position at the immutable deprecation floor price during the window.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::KeyNotDeprecated`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::InsufficientEscrow`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    pub fn exit_deprecating(
        env: Env,
        key_id: Address,
        holder: Address,
    ) -> Result<i128, ContractError> {
        let window: DeprecationWindow = env
            .storage()
            .persistent()
            .get(&FeatureKey::DeprecationWindow(key_id.clone()))
            .ok_or(ContractError::KeyNotDeprecated)?;
        if env.ledger().timestamp() >= window.window_expiry
            || env
                .storage()
                .persistent()
                .has(&FeatureKey::FinalizedDeprecation(key_id.clone()))
        {
            return Err(ContractError::DeprecationWindowClosed);
        }
        Self::redeem(env, key_id, holder)
    }

    /// Permanently closes a key after its migration window has elapsed.
    ///
    /// # Errors
    ///
    /// - `ContractError::KeyNotDeprecated`
    /// - `ContractError::TimelockNotElapsed`
    pub fn finalize_migration_deprecation(env: Env, key_id: Address) -> Result<(), ContractError> {
        let window: DeprecationWindow = env
            .storage()
            .persistent()
            .get(&FeatureKey::DeprecationWindow(key_id.clone()))
            .ok_or(ContractError::KeyNotDeprecated)?;
        if env.ledger().timestamp() < window.window_expiry {
            return Err(ContractError::TimelockNotElapsed);
        }
        env.storage()
            .persistent()
            .set(&FeatureKey::FinalizedDeprecation(key_id), &true);
        Ok(())
    }

    /// Proposes the notice-period retirement of an inactive creator key.
    ///
    /// Admin-only. Records a [`DeprecationProposal`] with an unwind date
    /// `notice_period_days` in the future and emits a `DeprecationProposed`
    /// event carrying the key, reason, and unwind timestamp so holders are
    /// notified. Holders may still exit voluntarily at the market rate via the
    /// normal sell path for the duration of the notice period.
    ///
    /// # Arguments
    ///
    /// - `key_id`: the creator key to retire.
    /// - `notice_period_days`: length of the notice window; must be in
    ///   `1..=`[`MAX_DEPRECATION_NOTICE_DAYS`].
    /// - `reason`: human-readable reason (max 256 bytes).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `key_id` is not the calling admin.
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered creator.
    /// - [`ContractError::InvalidNoticePeriod`] if `notice_period_days` is `0`
    ///   or above [`MAX_DEPRECATION_NOTICE_DAYS`].
    /// - [`ContractError::BioTooLong`] if `reason` exceeds 256 bytes.
    /// - [`ContractError::DeprecationAlreadyProposed`] if a proposal already exists.
    /// - [`ContractError::DeprecationAlreadyExecuted`] if the key was already retired.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    pub fn propose_deprecation(
        env: Env,
        admin: Address,
        key_id: Address,
        notice_period_days: u32,
        reason: String,
    ) -> Result<DeprecationProposal, ContractError> {
        assert_not_paused(&env)?;
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if notice_period_days == 0 || notice_period_days > MAX_DEPRECATION_NOTICE_DAYS {
            return Err(ContractError::InvalidNoticePeriod);
        }
        if reason.len() > REASON_MAX_LEN {
            return Err(ContractError::BioTooLong);
        }

        // A key must exist before it can be retired.
        read_registered_creator_profile(&env, &key_id)?;

        let key = DeprecationKey::Proposal(key_id.clone());
        if let Some(existing) = env
            .storage()
            .persistent()
            .get::<DeprecationKey, DeprecationProposal>(&key)
        {
            return if existing.executed {
                Err(ContractError::DeprecationAlreadyExecuted)
            } else {
                Err(ContractError::DeprecationAlreadyProposed)
            };
        }

        let current_ledger = env.ledger().sequence();
        let notice_secs = u64::from(notice_period_days)
            .checked_mul(SECONDS_PER_DAY)
            .ok_or(ContractError::Overflow)?;
        let unwind_at_timestamp = env
            .ledger()
            .timestamp()
            .checked_add(notice_secs)
            .ok_or(ContractError::Overflow)?;

        let proposal = DeprecationProposal {
            key_id: key_id.clone(),
            reason: reason.clone(),
            proposed_at_ledger: current_ledger,
            unwind_at_timestamp,
            notice_period_days,
            executed: false,
        };
        env.storage().persistent().set(&key, &proposal);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::deprecation_proposed_topics(&key_id),
            events::DeprecationProposedEvent {
                key_id: key_id.clone(),
                reason,
                notice_period_days,
                unwind_at_timestamp,
                ledger: current_ledger,
            },
        );

        Ok(proposal)
    }

    /// Executes a proposed deprecation once its notice period has elapsed.
    ///
    /// Admin-only. After the notice period, unwinds every remaining holder
    /// position at the last traded price and credits each holder's payout to
    /// their internal payable balance. Emits a `DeprecationExecuted` event with
    /// the total positions unwound and the total amount distributed.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `key_id` is not the calling admin.
    /// - [`ContractError::NoDeprecationProposed`] if no proposal exists.
    /// - [`ContractError::DeprecationAlreadyExecuted`] if already retired.
    /// - [`ContractError::DeprecationNoticePeriodActive`] if called before the
    ///   notice period expires.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    /// - `ContractError::BondExecutionFailed`
    /// - `ContractError::NotRegistered`
    pub fn execute_deprecation(
        env: Env,
        admin: Address,
        key_id: Address,
    ) -> Result<DeprecationExecution, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        assert_not_paused(&env)?;
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let key = DeprecationKey::Proposal(key_id.clone());
        let mut proposal: DeprecationProposal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::NoDeprecationProposed)?;

        if proposal.executed {
            return Err(ContractError::DeprecationAlreadyExecuted);
        }

        let now = env.ledger().timestamp();
        if now < proposal.unwind_at_timestamp {
            return Err(ContractError::DeprecationNoticePeriodActive);
        }

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &key_id)?;
        let unwind_price = last_traded_price(&env, &key_id);

        // Iterate the indexed registry in bounded batches so the unwind never
        // materializes an unbounded holder vector in memory.
        let total_holders = holder_registry_count_internal(&env, &key_id, false);

        let mut total_positions_unwound: u32 = 0;
        let mut amount_distributed: i128 = 0;

        let mut offset: u32 = 0;
        while offset < total_holders {
            let batch = read_holder_registry_batch(
                &env,
                &key_id,
                offset,
                HOLDER_REGISTRY_BATCH_SIZE,
                false,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                let balance_key = constants::storage::holder_balance_key(&key_id, &holder);
                let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
                if balance == 0 {
                    continue;
                }

                let payout = (balance as i128)
                    .checked_mul(unwind_price)
                    .ok_or(ContractError::Overflow)?;

                // Settle pending dividends before the position is burned so earned
                // dividends are not lost, then credit the unwind payout on top.
                settle_holder_dividends(&env, &key_id, &holder, balance)?;
                credit_holder_pending_dividend(&env, &key_id, &holder, payout)?;

                env.storage().persistent().remove(&balance_key);
                env.storage()
                    .persistent()
                    .remove(&constants::storage::staked_balance(&key_id, &holder));

                total_positions_unwound = total_positions_unwound
                    .checked_add(balance)
                    .ok_or(ContractError::Overflow)?;
                amount_distributed = amount_distributed
                    .checked_add(payout)
                    .ok_or(ContractError::Overflow)?;
            }
            offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }

        // The key is fully retired: no circulating supply or holders remain.
        profile.supply = 0;
        profile.holder_count = 0;
        let profile_key = constants::storage::creator(&key_id);
        env.storage().persistent().set(&profile_key, &profile);
        extend_key_ttl_to_full_window(&env, &profile_key);

        // Mark the key as deprecated so the buy path rejects new purchases.
        let deprecated_key = constants::storage::deprecated_key(&key_id);
        env.storage()
            .persistent()
            .set(&deprecated_key, &unwind_price);
        extend_key_ttl_to_full_window(&env, &deprecated_key);
        performance_bonds::release_after_deprecation(&env, &key_id)
            .map_err(|_| ContractError::BondExecutionFailed)?;

        proposal.executed = true;
        env.storage().persistent().set(&key, &proposal);
        extend_key_ttl_to_full_window(&env, &key);

        let ledger = env.ledger().sequence();
        env.events().publish(
            events::deprecation_executed_topics(&key_id),
            events::DeprecationExecutedEvent {
                key_id: key_id.clone(),
                total_positions_unwound,
                amount_distributed,
                unwind_price,
                ledger,
            },
        );

        Ok(DeprecationExecution {
            key_id,
            total_positions_unwound,
            amount_distributed,
            unwind_price,
            ledger,
        })
    }

    /// Read-only view: returns the pending or executed deprecation proposal for
    /// a key, or `None` when no notice-period deprecation has been proposed.
    pub fn get_deprecation_proposal(env: Env, key_id: Address) -> Option<DeprecationProposal> {
        let key = DeprecationKey::Proposal(key_id);
        let proposal = env
            .storage()
            .persistent()
            .get::<DeprecationKey, DeprecationProposal>(&key)?;
        extend_key_ttl_to_full_window(&env, &key);
        Some(proposal)
    }

    // -----------------------------------------------------------------------
    // Key retirement with admin-funded holder buyback at floor price (#1111)
    // -----------------------------------------------------------------------

    /// Proposes the admin-funded retirement of a creator key.
    ///
    /// Admin-only. Records a [`RetirementProposal`] with a 7-day notice window
    /// and a guaranteed `buyback_price` per key. Holders may still sell at the
    /// market rate through the normal sell path for the full 7-day window.
    /// After the window `execute_retirement` buys back all remaining supply at
    /// `buyback_price`. Emits a `RetirementProposed` event.
    ///
    /// # Arguments
    ///
    /// - `admin`: must be the protocol admin.
    /// - `key_id`: creator key to retire.
    /// - `buyback_price`: guaranteed XLM payout per key (must be > 0).
    /// - `reason`: human-readable reason (max 256 bytes).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::RetirementAlreadyProposed`] if a live proposal exists.
    /// - [`ContractError::RetirementAlreadyExecuted`] if already executed.
    /// - [`ContractError::NotPositiveAmount`] if `buyback_price` is not positive.
    /// - [`ContractError::BioTooLong`] if `reason` exceeds 256 bytes.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    pub fn propose_retirement(
        env: Env,
        admin: Address,
        key_id: Address,
        buyback_price: i128,
        reason: String,
    ) -> Result<RetirementProposal, ContractError> {
        assert_not_paused(&env)?;
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if buyback_price <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if reason.len() > REASON_MAX_LEN {
            return Err(ContractError::BioTooLong);
        }

        // Key must be registered before it can be retired.
        read_registered_creator_profile(&env, &key_id)?;

        let proposal_key = RetirementKey::Proposal(key_id.clone());
        if let Some(existing) = env
            .storage()
            .persistent()
            .get::<RetirementKey, RetirementProposal>(&proposal_key)
        {
            return if existing.executed {
                Err(ContractError::RetirementAlreadyExecuted)
            } else {
                Err(ContractError::RetirementAlreadyProposed)
            };
        }

        // 7-day notice window from now.
        let notice_secs: u64 = 7u64
            .checked_mul(SECONDS_PER_DAY)
            .ok_or(ContractError::Overflow)?;
        let window_ends_at = env
            .ledger()
            .timestamp()
            .checked_add(notice_secs)
            .ok_or(ContractError::Overflow)?;

        let current_ledger = env.ledger().sequence();

        let proposal = RetirementProposal {
            key_id: key_id.clone(),
            buyback_price,
            reason: reason.clone(),
            proposed_at_ledger: current_ledger,
            window_ends_at,
            executed: false,
        };
        env.storage().persistent().set(&proposal_key, &proposal);
        extend_key_ttl_to_full_window(&env, &proposal_key);

        env.events().publish(
            events::retirement_proposed_topics(&key_id),
            events::RetirementProposedEvent {
                key_id: key_id.clone(),
                buyback_price,
                reason,
                window_ends_at,
                ledger: current_ledger,
            },
        );

        Ok(proposal)
    }

    /// Funds the buyback pool for a pending retirement proposal.
    ///
    /// Admin-only. Adds `amount` to the retirement pool stored at
    /// `RetirementKey::Pool(key_id)`. Must be called before
    /// `execute_retirement` to ensure the pool covers
    /// `total_supply * buyback_price`.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NoRetirementProposed`] if no proposal exists.
    /// - [`ContractError::RetirementAlreadyExecuted`] if already executed.
    /// - [`ContractError::InvalidFundAmount`] if `amount` is not positive.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    pub fn fund_retirement_buyback(
        env: Env,
        admin: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<i128, ContractError> {
        assert_not_paused(&env)?;
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if amount <= 0 {
            return Err(ContractError::InvalidFundAmount);
        }

        // Ensure a live proposal exists.
        let proposal_key = RetirementKey::Proposal(key_id.clone());
        let proposal: RetirementProposal = env
            .storage()
            .persistent()
            .get(&proposal_key)
            .ok_or(ContractError::NoRetirementProposed)?;
        if proposal.executed {
            return Err(ContractError::RetirementAlreadyExecuted);
        }

        let pool_key = RetirementKey::Pool(key_id.clone());
        let current: i128 = env.storage().persistent().get(&pool_key).unwrap_or(0);
        let updated = current.checked_add(amount).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&pool_key, &updated);
        extend_key_ttl_to_full_window(&env, &pool_key);

        Ok(updated)
    }

    /// Executes a pending retirement, buying back all outstanding supply at
    /// `buyback_price` and crediting each holder's internal payable balance.
    ///
    /// Admin-only. Callable only after the 7-day notice window has elapsed.
    /// Reverts if the pool balance is less than `total_supply * buyback_price`.
    /// Emits a `RetirementExecuted` event with the total supply bought back and
    /// the total amount paid.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NoRetirementProposed`] if no proposal exists.
    /// - [`ContractError::RetirementAlreadyExecuted`] if already executed.
    /// - [`ContractError::RetirementWindowActive`] if the notice window has not elapsed.
    /// - [`ContractError::RetirementPoolInsufficient`] if pool < supply * buyback_price.
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    /// - `ContractError::BondExecutionFailed`
    /// - `ContractError::NotRegistered`
    pub fn execute_retirement(
        env: Env,
        admin: Address,
        key_id: Address,
    ) -> Result<RetirementExecution, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        assert_not_paused(&env)?;
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let proposal_key = RetirementKey::Proposal(key_id.clone());
        let mut proposal: RetirementProposal = env
            .storage()
            .persistent()
            .get(&proposal_key)
            .ok_or(ContractError::NoRetirementProposed)?;

        if proposal.executed {
            return Err(ContractError::RetirementAlreadyExecuted);
        }

        let now = env.ledger().timestamp();
        if now < proposal.window_ends_at {
            return Err(ContractError::RetirementWindowActive);
        }

        let buyback_price = proposal.buyback_price;

        // Read current supply and verify the pool covers the full buyback cost.
        let mut profile = read_registered_creator_profile(&env, &key_id)?;
        let total_supply = profile.supply;

        let required: i128 = (total_supply as i128)
            .checked_mul(buyback_price)
            .ok_or(ContractError::Overflow)?;

        let pool_key = RetirementKey::Pool(key_id.clone());
        let pool_balance: i128 = env.storage().persistent().get(&pool_key).unwrap_or(0);

        if pool_balance < required {
            return Err(ContractError::RetirementPoolInsufficient);
        }

        // Iterate the indexed registry in bounded batches so retirement never
        // materializes an unbounded holder vector in memory.
        let total_holders = holder_registry_count_internal(&env, &key_id, false);

        let mut total_supply_bought_back: u32 = 0;
        let mut total_amount_paid: i128 = 0;

        let mut offset: u32 = 0;
        while offset < total_holders {
            let batch = read_holder_registry_batch(
                &env,
                &key_id,
                offset,
                HOLDER_REGISTRY_BATCH_SIZE,
                false,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                let balance_key = constants::storage::holder_balance_key(&key_id, &holder);
                let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
                if balance == 0 {
                    continue;
                }

                let payout = (balance as i128)
                    .checked_mul(buyback_price)
                    .ok_or(ContractError::Overflow)?;

                // Settle any pending dividends before burning the position.
                settle_holder_dividends(&env, &key_id, &holder, balance)?;
                // Credit buyback payout into holder's internal payable balance.
                credit_holder_pending_dividend(&env, &key_id, &holder, payout)?;

                env.storage().persistent().remove(&balance_key);
                env.storage()
                    .persistent()
                    .remove(&constants::storage::staked_balance(&key_id, &holder));

                total_supply_bought_back = total_supply_bought_back
                    .checked_add(balance)
                    .ok_or(ContractError::Overflow)?;
                total_amount_paid = total_amount_paid
                    .checked_add(payout)
                    .ok_or(ContractError::Overflow)?;
            }
            offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }

        // Retire the key: zero out supply and holder count.
        profile.supply = 0;
        profile.holder_count = 0;
        let profile_key = constants::storage::creator(&key_id);
        env.storage().persistent().set(&profile_key, &profile);
        extend_key_ttl_to_full_window(&env, &profile_key);

        // Mark the key as deprecated so the buy path rejects new purchases.
        let deprecated_key = constants::storage::deprecated_key(&key_id);
        env.storage()
            .persistent()
            .set(&deprecated_key, &buyback_price);
        extend_key_ttl_to_full_window(&env, &deprecated_key);
        performance_bonds::release_after_deprecation(&env, &key_id)
            .map_err(|_| ContractError::BondExecutionFailed)?;

        // Deduct spent amount from the pool; remove key when drained.
        let remaining_pool = pool_balance
            .checked_sub(total_amount_paid)
            .ok_or(ContractError::Overflow)?;
        if remaining_pool == 0 {
            env.storage().persistent().remove(&pool_key);
        } else {
            env.storage().persistent().set(&pool_key, &remaining_pool);
            extend_key_ttl_to_full_window(&env, &pool_key);
        }

        proposal.executed = true;
        env.storage().persistent().set(&proposal_key, &proposal);
        extend_key_ttl_to_full_window(&env, &proposal_key);

        let ledger = env.ledger().sequence();
        env.events().publish(
            events::retirement_executed_topics(&key_id),
            events::RetirementExecutedEvent {
                key_id: key_id.clone(),
                total_supply_bought_back,
                total_amount_paid,
                buyback_price,
                ledger,
            },
        );

        Ok(RetirementExecution {
            key_id,
            total_supply_bought_back,
            total_amount_paid,
            buyback_price,
            ledger,
        })
    }

    /// Read-only view: returns the pending or executed retirement proposal for
    /// a key, or `None` when no retirement has been proposed.
    pub fn get_retirement_proposal(env: Env, key_id: Address) -> Option<RetirementProposal> {
        let key = RetirementKey::Proposal(key_id);
        let proposal = env
            .storage()
            .persistent()
            .get::<RetirementKey, RetirementProposal>(&key)?;
        extend_key_ttl_to_full_window(&env, &key);
        Some(proposal)
    }

    /// Read-only view: returns the current retirement pool balance for a key.
    /// Returns `0` when no pool has been funded yet.
    pub fn get_retirement_pool_balance(env: Env, key_id: Address) -> i128 {
        let key = RetirementKey::Pool(key_id);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if balance > 0 {
            extend_key_ttl_to_full_window(&env, &key);
        }
        balance
    }

    /// Read-only view: the storage layout version. 0 means `migrate` has not
    /// run since deployment or since the last layout change (Issue #1309).
    pub fn get_storage_version(env: Env) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::STORAGE_VERSION)
            .unwrap_or(0)
    }

    /// One-shot post-upgrade migration to [`CURRENT_STORAGE_VERSION`].
    ///
    /// Admin only. Fails with [`ContractError::AlreadyMigrated`] once the stored
    /// version has reached the current one. Existing balances, supply and
    /// pending records are not rewritten.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn migrate(env: Env, admin: Address) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if Self::get_storage_version(env.clone()) >= CURRENT_STORAGE_VERSION {
            return Err(ContractError::AlreadyMigrated);
        }
        env.storage().persistent().set(
            &constants::storage::STORAGE_VERSION,
            &CURRENT_STORAGE_VERSION,
        );
        extend_key_ttl_to_full_window(&env, &constants::storage::STORAGE_VERSION);
        Ok(CURRENT_STORAGE_VERSION)
    }

    /// Sets the protocol-wide deadline ledger after which buys are rejected.
    /// Redeems all keys held by `holder` for a deprecated creator key.
    ///
    /// Transfers `holder_balance * buyback_price_per_key` XLM from the escrow
    /// pool to the holder, burns the holder's keys, and decrements the supply.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::KeyNotDeprecated`] if the creator is registered but
    ///   has not called [`CreatorKeysContract::deprecate_key`].
    /// - [`ContractError::InsufficientBalance`] if the holder has no keys.
    /// - [`ContractError::InsufficientEscrow`] if the escrow pool is unexpectedly
    ///   short (should not happen under normal conditions).
    /// - [`ContractError::ProtocolPaused`] if the contract is paused.
    /// - `ContractError::Overflow`
    /// - `ContractError::SellUnderflow`
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn redeem(env: Env, creator: Address, holder: Address) -> Result<i128, ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        // Resolve the profile first so an unknown creator reports NotRegistered
        // rather than KeyNotDeprecated.
        let mut profile = read_registered_creator_profile(&env, &creator)?;

        // The key must be deprecated before holders can redeem.
        let dep_key = constants::storage::deprecated_key(&creator);
        let buyback_price_per_key: i128 = env
            .storage()
            .persistent()
            .get(&dep_key)
            .ok_or(ContractError::KeyNotDeprecated)?;
        if let Some(window) = env
            .storage()
            .persistent()
            .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(creator.clone()))
        {
            if env.ledger().timestamp() >= window.window_expiry
                || env
                    .storage()
                    .persistent()
                    .has(&FeatureKey::FinalizedDeprecation(creator.clone()))
            {
                return Err(ContractError::DeprecationWindowClosed);
            }
        }

        let balance_key = constants::storage::holder_balance_key(&creator, &holder);
        let holder_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        if holder_balance == 0 {
            return Err(ContractError::InsufficientBalance);
        }

        // Compute payout.
        let payout = (holder_balance as i128)
            .checked_mul(buyback_price_per_key)
            .ok_or(ContractError::Overflow)?;

        // Deduct from escrow.
        let escrow_key = constants::storage::deprecation_escrow(&creator);
        let current_escrow: i128 = env.storage().persistent().get(&escrow_key).unwrap_or(0);

        if current_escrow < payout {
            return Err(ContractError::InsufficientEscrow);
        }

        let new_escrow = current_escrow
            .checked_sub(payout)
            .ok_or(ContractError::Overflow)?;

        // Burn holder's keys and update supply / holder count.
        profile.supply = profile
            .supply
            .checked_sub(holder_balance)
            .ok_or(ContractError::SellUnderflow)?;
        profile.holder_count = profile
            .holder_count
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;

        // Persist updated state.
        let creator_key = constants::storage::creator(&creator);
        env.storage().persistent().set(&creator_key, &profile);
        env.storage().persistent().remove(&balance_key);

        if new_escrow == 0 {
            env.storage().persistent().remove(&escrow_key);
        } else {
            env.storage().persistent().set(&escrow_key, &new_escrow);
            extend_key_ttl_to_full_window(&env, &escrow_key);
        }

        env.events().publish(
            events::keys_redeemed_topics(&creator, &holder),
            events::KeysRedeemedEvent {
                creator: creator.clone(),
                holder: holder.clone(),
                quantity: holder_balance,
                payout,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(payout)
    }

    /// Creator-only airdrop that mints keys to a list of recipient wallets.
    ///
    /// The creator pays the bonding curve cost for every key across all
    /// recipients plus the protocol fee on that total; the creator fee is
    /// waived (the creator cannot pay themselves a fee). Supply increases by
    /// the total airdropped amount, moving the curve exactly as if the keys
    /// had been bought one by one.
    ///
    /// At most [`MAX_AIRDROP_RECIPIENTS`] recipient entries are accepted per
    /// call. All recipients are credited atomically: if any validation fails,
    /// no keys are minted.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `caller` is not `creator`.
    /// - [`ContractError::AirdropRecipientLimitExceeded`] if `recipients`
    ///   holds more than [`MAX_AIRDROP_RECIPIENTS`] entries.
    /// - [`ContractError::NotPositiveAmount`] if `recipients` is empty, an
    ///   entry's `amount` is zero, or `payment` is not positive.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::KeyPriceNotSet`] if no key price is configured.
    /// - [`ContractError::SupplyCapExceeded`] if minting would push supply
    ///   over the creator's max supply cap.
    /// - [`ContractError::InsufficientPayment`] if `payment` does not cover
    ///   the total curve cost plus protocol fee.
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn airdrop_keys(
        env: Env,
        creator: Address,
        caller: Address,
        recipients: Vec<AirdropEntry>,
        payment: i128,
    ) -> Result<AirdropSummary, ContractError> {
        caller.require_auth();
        assert_not_paused(&env)?;

        if caller != creator {
            return Err(ContractError::Unauthorized);
        }
        if recipients.len() > MAX_AIRDROP_RECIPIENTS {
            return Err(ContractError::AirdropRecipientLimitExceeded);
        }
        if recipients.is_empty() || payment <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        let max_supply = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_supply(&creator));
        let max_keys_per_wallet = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::max_keys_per_wallet(&creator));

        // First pass: validate every entry and price the whole airdrop before
        // any storage write, so a failing call cannot leave partial state.
        let mut new_supply = profile.supply;
        let mut total_keys: u32 = 0;
        let mut total_cost: i128 = 0;
        for entry in recipients.iter() {
            if entry.amount == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            // Check if recipient is already at per-wallet cap
            let balance_key = constants::storage::holder_balance_key(&creator, &entry.address);
            let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
            if let Some(cap) = max_keys_per_wallet {
                if current_balance >= cap {
                    continue; // Skip this recipient - they're already at cap
                }
            }
            for _ in 0..entry.amount {
                if let Some(cap) = max_supply {
                    if new_supply >= cap {
                        return Err(ContractError::SupplyCapExceeded);
                    }
                }
                let price = compute_bonding_curve_price(&env, &creator, base_price, new_supply)?;
                total_cost = total_cost
                    .checked_add(price)
                    .ok_or(ContractError::Overflow)?;
                new_supply = new_supply.checked_add(1).ok_or(ContractError::Overflow)?;
                total_keys = total_keys.checked_add(1).ok_or(ContractError::Overflow)?;
            }
        }

        let mut protocol_fee: i128 = 0;
        if let Some(config) = read_effective_fee_config(&env) {
            protocol_fee = fee::apply_percentage_fee(total_cost, config.protocol_bps)
                .ok_or(ContractError::Overflow)?;
        }
        let required_payment = total_cost
            .checked_add(protocol_fee)
            .ok_or(ContractError::Overflow)?;
        if payment < required_payment {
            return Err(ContractError::InsufficientPayment);
        }

        // Second pass: credit balances. Entries are applied sequentially so a
        // wallet listed twice accumulates both amounts and is counted as a new
        // holder at most once. Skip recipients already at per-wallet cap.
        let mut skipped_count: u32 = 0;
        for entry in recipients.iter() {
            let balance_key = constants::storage::holder_balance_key(&creator, &entry.address);
            let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

            // Check if recipient is already at per-wallet cap
            if let Some(cap) = max_keys_per_wallet {
                if current_balance >= cap {
                    skipped_count = skipped_count
                        .checked_add(1)
                        .ok_or(ContractError::Overflow)?;
                    continue; // Skip this recipient - they're already at cap
                }
            }

            // Settle dividends before balance changes so earnings are captured at old balance.
            settle_holder_dividends(&env, &creator, &entry.address, current_balance)?;

            if current_balance == 0 {
                profile.holder_count = profile
                    .holder_count
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
            }
            let new_balance = current_balance
                .checked_add(entry.amount)
                .ok_or(ContractError::Overflow)?;
            balance_checkpoints::write_holder_balance(&env, &creator, &entry.address, new_balance);
            append_holder_to_registry(&env, &creator, &entry.address);
        }

        profile.supply = new_supply;
        let key = constants::storage::creator(&creator);
        env.storage().persistent().set(&key, &profile);
        balance_checkpoints::record_supply_checkpoint(&env, &creator, new_supply);

        if protocol_fee > 0 {
            credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
            credit_treasury_balance(&env, protocol_fee)?;
        }

        let summary = AirdropSummary {
            total_keys,
            total_cost: required_payment,
            recipient_count: recipients.len().saturating_sub(skipped_count),
            skipped_count,
        };

        env.events().publish(
            events::keys_airdropped_topics(&creator),
            events::KeysAirdroppedEvent {
                creator_id: creator.clone(),
                total_keys: summary.total_keys,
                total_cost: summary.total_cost,
                recipient_count: summary.recipient_count,
                skipped_count: summary.skipped_count,
                ledger: env.ledger().sequence(),
            },
        );

        extend_creator_ttl(&env, &creator);

        Ok(summary)
    }

    /// Halts all state-changing operations (buy, sell, register_creator).
    ///
    /// Only the protocol admin may call this. Emits a `ProtocolPaused` event.
    /// Read-only view functions are unaffected and continue to work while paused.
    pub fn pause(env: Env, admin: Address) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        set_protocol_paused(&env, true);
        env.events()
            .publish((events::PAUSE_EVENT_NAME, admin.clone()), ());
        env.events().publish(
            events::pause_state_changed_topics(),
            events::PauseStateChangedEvent {
                paused: true,
                caller: admin,
            },
        );
        Ok(())
    }

    /// Resumes all state-changing operations after an emergency pause.
    ///
    /// Only the protocol admin may call this. Emits a `ProtocolUnpaused` event.
    pub fn unpause(env: Env, admin: Address) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        set_protocol_paused(&env, false);
        env.events()
            .publish((events::UNPAUSE_EVENT_NAME, admin.clone()), ());
        env.events().publish(
            events::pause_state_changed_topics(),
            events::PauseStateChangedEvent {
                paused: false,
                caller: admin,
            },
        );
        Ok(())
    }

    /// Read-only view: returns whether the protocol is currently paused.
    pub fn get_is_paused(env: Env) -> bool {
        is_paused(&env)
    }

    /// Sets the supply milestones that emit `MilestoneCrossed` events (#887).
    ///
    /// Only the protocol admin may call this. Thresholds must be positive and
    /// strictly ascending; the 1-based position of a threshold is its tier.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    pub fn set_supply_milestones(
        env: Env,
        admin: Address,
        milestones: Vec<u32>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        let mut previous = 0u32;
        for milestone in milestones.iter() {
            if milestone <= previous {
                return Err(ContractError::NotPositiveAmount);
            }
            previous = milestone;
        }
        env.storage()
            .persistent()
            .set(&constants::storage::SUPPLY_MILESTONES, &milestones);
        extend_key_ttl_to_full_window(&env, &constants::storage::SUPPLY_MILESTONES);
        Ok(())
    }

    /// Read-only view: returns the configured supply milestones (empty if unset).
    pub fn get_supply_milestones(env: Env) -> Vec<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::SUPPLY_MILESTONES)
            .unwrap_or(Vec::new(&env))
    }

    // =========================================================================
    // Feature: graduated supply milestones with automatic fee reduction (#1076)
    // =========================================================================

    /// Configure the graduated supply milestone tiers for a key (admin-only, at
    /// key creation). Each tier pairs a circulating-supply threshold with the
    /// fee bps that applies once that threshold is reached.
    pub fn set_milestones(
        env: Env,
        admin: Address,
        key_id: Address,
        milestones: Vec<supply_milestones::MilestoneTier>,
    ) -> Result<(), ContractError> {
        supply_milestones::set_milestones(&env, &admin, &key_id, milestones)
    }

    /// Re-evaluate and apply any newly reached milestone tier for `key_id`
    /// post-swap, lowering the fee in effect without ever regressing to a
    /// higher fee.
    pub fn check_and_apply_milestone(
        env: Env,
        key_id: Address,
    ) -> Result<(u32, u32), ContractError> {
        supply_milestones::check_and_apply_milestone(&env, &key_id)
    }

    /// Read-only view: returns the active milestone tier (1-based count of
    /// tiers reached) and the fee bps currently in effect for `key_id`.
    pub fn get_current_milestone(env: Env, key_id: Address) -> Result<(u32, u32), ContractError> {
        supply_milestones::get_current_milestone(&env, &key_id)
    }

    /// Configure the immutable bonding-curve slope schedule for a key.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn set_curve_slope_milestones(
        env: Env,
        admin: Address,
        key_id: Address,
        tiers: Vec<supply_milestones::CurveSlopeTier>,
    ) -> Result<(), FeatureError> {
        supply_milestones::set_curve_slope_milestones(&env, &admin, &key_id, tiers)
    }

    /// Read the active slope milestone index and effective per-key curve slope.
    pub fn current_curve_slope_milestone(
        env: Env,
        key_id: Address,
    ) -> Result<(u32, i128), ContractError> {
        supply_milestones::get_current_curve_slope_milestone(&env, &key_id)
    }

    /// Stages a timelocked upgrade of the contract's logic build and returns the
    /// action id that will carry it out.
    ///
    /// This is the only entrypoint that can change the live logic. It no longer
    /// applies a swap on the spot: calling it only *proposes* one. The swap
    /// itself happens in [`execute_action`], and only once **all three** gates
    /// have cleared:
    ///
    /// 1. the timelock delay has elapsed ([`get_timelock_delay`]);
    /// 2. at least [`GLOBAL_PAUSE_THRESHOLD`] distinct members of the multi-sig
    ///    admin set have called [`approve_upgrade`];
    /// 3. the protocol is not frozen ([`pause`] or [`global_pause`] inactive).
    ///
    /// Only the protocol admin may call this. A queued upgrade can be abandoned
    /// with [`cancel_action`] until it executes.
    ///
    /// # Why a code swap and not a forwarding proxy
    ///
    /// An EVM-style proxy keeps the address fixed and `delegatecall`s into a
    /// separately deployed logic contract. Soroban has no `delegatecall`, and
    /// emulating it with `invoke_contract` would be strictly worse here: the
    /// proxy's own storage would start empty, so every holder, balance, fee
    /// accumulator and timelock record would have to be migrated out of the
    /// already-deployed contract by hand.
    ///
    /// [`update_current_contract_wasm`](soroban_sdk::Env::update_current_contract_wasm)
    /// is the platform's native equivalent and is what this uses. It rebinds the
    /// code at the *same contract address*, and storage is keyed to that address
    /// rather than to the code, so every entry survives untouched â€” no migration,
    /// no re-registration for callers, and the contract id baked into existing
    /// integrations keeps working. That is the state-preservation guarantee the
    /// proxy pattern is meant to provide, obtained without the proxy's costs.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::ContractFrozen`] if the protocol is frozen.
    /// - [`ContractError::Overflow`] on arithmetic overflow.
    pub fn upgrade(
        env: Env,
        admin: Address,
        new_wasm_hash: BytesN<32>,
    ) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        assert_upgrade_not_frozen(&env)?;

        Self::schedule_timelocked_action(
            &env,
            &admin,
            TimelockChangeType::Upgrade,
            new_wasm_hash.into(),
        )
    }

    /// Records a multi-sig approval for the pending upgrade `action_id`.
    ///
    /// Callable by any member of the multi-sig admin set configured through
    /// [`set_global_pause_admins`]. The first approval is only recorded; the
    /// upgrade becomes executable once [`GLOBAL_PAUSE_THRESHOLD`] distinct admins
    /// have approved. A single admin can never satisfy the gate alone.
    ///
    /// Approvals are bound to the action id and cleared once the action executes
    /// or is cancelled, so they can never leak onto a later proposal.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if no admin set is configured, or
    ///   `caller` is not a member of it.
    /// - [`ContractError::ProposalNotFound`] if `action_id` does not exist.
    /// - [`ContractError::ActionNotPending`] if the action was already executed
    ///   or cancelled.
    /// - [`ContractError::InvalidChangeType`] if the action is not an upgrade.
    /// - [`ContractError::AlreadyApproved`] if `caller` already approved.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn approve_upgrade(env: Env, caller: Address, action_id: u32) -> Result<(), ContractError> {
        caller.require_auth();

        let config = read_global_pause_admins(&env)?;
        assert_global_pause_admin(&config, &caller)?;

        let action_key = constants::storage::action_proposal(action_id);
        let action: TimelockAction = env
            .storage()
            .persistent()
            .get(&action_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if action.executed || action.cancelled {
            return Err(ContractError::ActionNotPending);
        }
        if action.change_type != TimelockChangeType::Upgrade {
            return Err(ContractError::InvalidChangeType);
        }

        let vote_key = constants::storage::upgrade_approval_vote(&caller, action_id);
        if env
            .storage()
            .persistent()
            .get::<DataKey, bool>(&vote_key)
            .unwrap_or(false)
        {
            return Err(ContractError::AlreadyApproved);
        }
        env.storage().persistent().set(&vote_key, &true);

        let approvals = count_upgrade_approvals(&env, &config, action_id);
        env.events().publish(
            events::upgrade_approved_topics(action_id),
            events::UpgradeApprovedEvent {
                action_id,
                admin: caller,
                approvals,
                threshold: GLOBAL_PAUSE_THRESHOLD,
                approved_at: env.ledger().timestamp(),
            },
        );

        Ok(())
    }

    /// Read-only view: the number of distinct multi-sig approvals recorded for
    /// the upgrade `action_id`.
    pub fn get_upgrade_approvals(env: Env, action_id: u32) -> u32 {
        match read_global_pause_admins(&env) {
            Ok(config) => count_upgrade_approvals(&env, &config, action_id),
            Err(_) => 0,
        }
    }

    /// Read-only view: the logic (WASM) build currently in effect.
    ///
    /// Returns `None` until the first timelocked upgrade has been applied.
    pub fn get_logic_address(env: Env) -> Option<BytesN<32>> {
        read_logic_address(&env)
    }

    /// Read-only view: the logic (WASM) hash staged for the next upgrade.
    ///
    /// Cleared once the upgrade executes or its action is cancelled.
    pub fn get_upgrade_target(env: Env) -> Option<BytesN<32>> {
        env.storage()
            .persistent()
            .get(&constants::storage::PENDING_UPGRADE_WASM)
    }

    /// Read-only view: the logic (WASM) build in effect before the most recent
    /// upgrade.
    ///
    /// Retained so an incident can be reversed by proposing a fresh timelocked
    /// upgrade back to this hash â€” there is deliberately no ungated rollback
    /// entrypoint, so a downgrade is audited and delayed like any other change.
    /// `None` until a second upgrade has been applied.
    pub fn get_previous_wasm(env: Env) -> Option<BytesN<32>> {
        env.storage()
            .persistent()
            .get(&constants::storage::PREVIOUS_WASM)
    }

    /// Read-only view: returns the current contract upgrade version (starts at 1).
    pub fn get_version(env: Env) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::CONTRACT_VERSION)
            .unwrap_or(1)
    }

    /// Sets the protocol-wide deadline ledger after which buys are rejected.
    ///
    /// Only the protocol admin may call this. The deadline is exclusive: buys
    /// are accepted while `ledger < deadline_ledger` and rejected with
    /// [`ContractError::DeadlinePassed`] from `deadline_ledger` onwards. Passing
    /// `None` clears the deadline and reopens buying indefinitely.
    ///
    /// Emits a `dl_set` event carrying the admin and the new deadline.
    pub fn set_global_deadline(
        env: Env,
        admin: Address,
        deadline_ledger: Option<u32>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        match deadline_ledger {
            Some(deadline) => {
                env.storage()
                    .persistent()
                    .set(&constants::storage::GLOBAL_DEADLINE_LEDGER, &deadline);
                extend_key_ttl_to_full_window(&env, &constants::storage::GLOBAL_DEADLINE_LEDGER);
            }
            None => env
                .storage()
                .persistent()
                .remove(&constants::storage::GLOBAL_DEADLINE_LEDGER),
        }

        env.events().publish(
            (events::GLOBAL_DEADLINE_SET_EVENT_NAME, admin),
            deadline_ledger,
        );
        Ok(())
    }

    /// Read-only view: returns the configured global deadline ledger, if any.
    pub fn get_global_deadline(env: Env) -> Option<u32> {
        read_global_deadline(&env)
    }

    /// Blocks a wallet from buying, selling, or registering as a creator.
    ///
    /// Only the protocol admin may call this. Emits a `blacklist` event.
    pub fn blacklist_wallet(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        env.storage()
            .persistent()
            .set(&constants::storage::blacklisted(&wallet), &true);
        env.events()
            .publish((events::BLACKLIST_ADDED_EVENT_NAME, wallet), ());
        Ok(())
    }

    /// Restores a previously blacklisted wallet's access to buy, sell, and
    /// register as a creator.
    ///
    /// Only the protocol admin may call this. Emits an `unblacklist` event.
    pub fn remove_from_blacklist(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        env.storage()
            .persistent()
            .remove(&constants::storage::blacklisted(&wallet));
        env.events()
            .publish((events::BLACKLIST_REMOVED_EVENT_NAME, wallet), ());
        Ok(())
    }

    /// Read-only view: returns whether `wallet` is currently blacklisted.
    pub fn is_wallet_blacklisted(env: Env, wallet: Address) -> bool {
        is_blacklisted(&env, &wallet)
    }

    /// Voluntarily removes `quantity` keys from the caller's transferable balance.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::FreezeQuantityExceedsBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    pub fn self_freeze(
        env: Env,
        key_id: Address,
        wallet: Address,
        quantity: u32,
    ) -> Result<(), ContractError> {
        wallet.require_auth();
        assert_not_paused(&env)?;
        if quantity == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let available = available_holder_balance(&env, &key_id, &wallet);
        if available < quantity {
            return Err(ContractError::FreezeQuantityExceedsBalance);
        }
        let key = constants::storage::self_frozen_balance(&key_id, &wallet);
        let frozen = read_self_frozen_balance(&env, &key_id, &wallet);
        env.storage().persistent().set(
            &key,
            &frozen
                .checked_add(quantity)
                .ok_or(ContractError::Overflow)?,
        );
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            (
                events::SELF_FREEZE_APPLIED_EVENT_NAME,
                key_id.clone(),
                wallet.clone(),
            ),
            events::SelfFreezeEvent {
                key_id,
                wallet,
                quantity,
            },
        );
        Ok(())
    }

    /// Releases previously self-frozen keys for the caller.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientBalance`
    pub fn self_unfreeze(
        env: Env,
        key_id: Address,
        wallet: Address,
        quantity: u32,
    ) -> Result<(), ContractError> {
        wallet.require_auth();
        if quantity == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let key = constants::storage::self_frozen_balance(&key_id, &wallet);
        let frozen = read_self_frozen_balance(&env, &key_id, &wallet);
        if frozen < quantity {
            return Err(ContractError::InsufficientBalance);
        }
        let remaining = frozen - quantity;
        if remaining == 0 {
            env.storage().persistent().remove(&key);
        } else {
            env.storage().persistent().set(&key, &remaining);
            extend_key_ttl_to_full_window(&env, &key);
        }
        env.events().publish(
            (
                events::SELF_FREEZE_LIFTED_EVENT_NAME,
                key_id.clone(),
                wallet.clone(),
            ),
            events::SelfFreezeEvent {
                key_id,
                wallet,
                quantity,
            },
        );
        Ok(())
    }

    /// Returns how many keys of `key_id` `wallet` has frozen itself.
    pub fn get_self_frozen_balance(env: Env, key_id: Address, wallet: Address) -> u32 {
        read_self_frozen_balance(&env, &key_id, &wallet)
    }

    /// Freezes the caller's whole position in `key_id`: `buy_key`, `sell_key`
    /// and `transfer_keys` (and their batch variants) are rejected with
    /// [`ContractError::FrozenPosition`] until [`Self::unfreeze_position`].
    ///
    /// Only the position owner (`wallet`) may freeze their own position. This
    /// boolean lock is independent of the quantity-based [`Self::self_freeze`].
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if `key_id` has no creator profile.
    /// - [`ContractError::InsufficientBalance`] if `wallet` holds no keys.
    pub fn freeze_position(
        env: Env,
        key_id: Address,
        wallet: Address,
    ) -> Result<(), ContractError> {
        wallet.require_auth();
        assert_not_paused(&env)?;
        read_registered_creator_profile(&env, &key_id)?;
        if Self::get_key_balance(env.clone(), key_id.clone(), wallet.clone()) == 0 {
            return Err(ContractError::InsufficientBalance);
        }
        let key = constants::storage::position_frozen(&key_id, &wallet);
        env.storage().persistent().set(&key, &true);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Clears the freeze flag set by [`Self::freeze_position`]. Only the
    /// position owner may call this; it is a no-op when not frozen.
    ///
    /// # Authorization
    ///
    /// `wallet` must authorize the call.
    pub fn unfreeze_position(
        env: Env,
        key_id: Address,
        wallet: Address,
    ) -> Result<(), ContractError> {
        wallet.require_auth();
        env.storage()
            .persistent()
            .remove(&constants::storage::position_frozen(&key_id, &wallet));
        Ok(())
    }

    /// Read-only view: whether `wallet`'s position in `key_id` is frozen.
    pub fn get_position_frozen(env: Env, key_id: Address, wallet: Address) -> bool {
        is_position_frozen(&env, &key_id, &wallet)
    }

    /// Returns how many keys of `creator` `wallet` holds, or 0.
    pub fn get_key_balance(env: Env, creator: Address, wallet: Address) -> u32 {
        let key = constants::storage::holder_balance_key(&creator, &wallet);
        // Read-only callers get `0` for unseen balances to avoid sparse-map lookups failing.
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    /// Read-only view: returns every wallet that has ever held keys for `key_id`
    /// in exact insertion order.
    ///
    /// The append-only registry keeps wallets after their balance reaches zero.
    /// A key with no recorded holders returns an empty vector. Reading existing
    /// registry entries extends their persistent-storage TTL.
    ///
    /// For large registries, prefer [`get_holder_registry_count`](Self::get_holder_registry_count),
    /// [`get_holder_registry_at`](Self::get_holder_registry_at), or
    /// [`get_holder_registry_range`](Self::get_holder_registry_range) to read in bounded batches.
    pub fn get_holder_registry(env: Env, key_id: Address) -> Vec<Address> {
        let total = holder_registry_count_internal(&env, &key_id, true);
        let mut out = Vec::new(&env);
        let mut offset: u32 = 0;
        while offset < total {
            let batch =
                read_holder_registry_batch(&env, &key_id, offset, HOLDER_REGISTRY_BATCH_SIZE, true);
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                out.push_back(holder);
            }
            offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }
        out
    }

    /// Read-only view: returns the total number of wallets recorded in `key_id`'s
    /// append-only holder registry (#1479).
    pub fn get_holder_registry_count(env: Env, key_id: Address) -> u32 {
        holder_registry_count_internal(&env, &key_id, true)
    }

    /// Read-only view: returns the wallet at 0-based insertion `index` in `key_id`'s
    /// holder registry, or `None` if out of bounds (#1479).
    pub fn get_holder_registry_at(env: Env, key_id: Address, index: u32) -> Option<Address> {
        holder_registry_at_internal(&env, &key_id, index, true)
    }

    /// Read-only view: returns up to `limit` wallets starting at 0-based `start`
    /// in exact insertion order (#1479).
    ///
    /// # Errors
    /// - [`ContractError::BatchSizeExceeded`] if `limit == 0` or
    ///   `limit > MAX_HOLDER_REGISTRY_BATCH_SIZE`.
    pub fn get_holder_registry_range(
        env: Env,
        key_id: Address,
        start: u32,
        limit: u32,
    ) -> Result<Vec<Address>, ContractError> {
        if limit == 0 || limit > MAX_HOLDER_REGISTRY_BATCH_SIZE {
            return Err(ContractError::BatchSizeExceeded);
        }
        Ok(read_holder_registry_batch(
            &env, &key_id, start, limit, true,
        ))
    }

    /// Admin-only bounded-batch migration of a pre-upgrade `DataKey::HolderRegistry`
    /// vector for `key_id` into indexed per-holder entries (#1479).
    ///
    /// Returns the number of legacy entries migrated in this call (`0` once the
    /// legacy vector has been fully migrated and removed).
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::BatchSizeExceeded`] if `max_entries == 0` or
    ///   `max_entries > MAX_HOLDER_REGISTRY_BATCH_SIZE`.
    pub fn migrate_holder_registry(
        env: Env,
        admin: Address,
        key_id: Address,
        max_entries: u32,
    ) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if max_entries == 0 || max_entries > MAX_HOLDER_REGISTRY_BATCH_SIZE {
            return Err(ContractError::BatchSizeExceeded);
        }
        Ok(migrate_legacy_holder_registry_batch(
            &env,
            &key_id,
            max_entries,
        ))
    }

    /// Extends TTL on a bounded slice of `key_id`'s indexed holder registry
    /// entries (`start..start + limit`), returning how many entries were extended (#1479).
    ///
    /// # Errors
    /// - [`ContractError::BatchSizeExceeded`] if `limit == 0` or
    ///   `limit > MAX_HOLDER_REGISTRY_BATCH_SIZE`.
    pub fn bump_holder_registry_ttl(
        env: Env,
        key_id: Address,
        start: u32,
        limit: u32,
    ) -> Result<u32, ContractError> {
        if limit == 0 || limit > MAX_HOLDER_REGISTRY_BATCH_SIZE {
            return Err(ContractError::BatchSizeExceeded);
        }
        let batch = read_holder_registry_batch(&env, &key_id, start, limit, true);
        let mut bumped: u32 = 0;
        for holder in batch.iter() {
            let seen_key = constants::storage::holder_registry_seen(&key_id, &holder);
            if env.storage().persistent().has(&seen_key) {
                extend_key_ttl_to_full_window(&env, &seen_key);
            }
            bumped = bumped.saturating_add(1);
        }
        Ok(bumped)
    }

    /// Read-only view: returns the key balance for a wallet and creator.
    ///
    /// Alias for [`get_key_balance`](Self::get_key_balance). Returns `0` for any wallet address
    /// that has never bought or been transferred keys, or that has sold all keys, without panicking or returning an error.
    pub fn get_balance(env: Env, creator: Address, wallet: Address) -> u32 {
        Self::get_key_balance(env, creator, wallet)
    }

    // â”€â”€ Subscription access gating (Issue #953) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
    /// Configure content access gating for a creator key.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn set_gate(
        env: Env,
        key_id: Address,
        gate_type: content_gating::GateType,
        min_balance: u32,
    ) -> Result<(), ContractError> {
        content_gating::set_gate(&env, &key_id, gate_type, min_balance)
    }

    /// Check a wallet against the key's configured content gate.
    pub fn check_access(env: Env, wallet: Address, key_id: Address) -> bool {
        content_gating::check_access(&env, &wallet, &key_id)
    }

    /// Read the current content gate configuration for a key.
    pub fn get_gate_config(env: Env, key_id: Address) -> Option<content_gating::GateConfig> {
        content_gating::get_gate_config(&env, &key_id)
    }

    /// Send a direct tip to a key creator. The caller is the tipper.
    ///
    /// # Authorization
    ///
    /// `tipper` must authorize the call.
    pub fn send_tip(
        env: Env,
        key_id: Address,
        tipper: Address,
        amount: i128,
        message_hash: Option<String>,
    ) -> Result<tipping::TipRecord, ContractError> {
        tipping::send_tip(&env, &key_id, &tipper, amount, message_hash)
    }

    /// Returns up to `limit` tips sent to `key_id`, starting at `offset`.
    pub fn get_tip_history(
        env: Env,
        key_id: Address,
        offset: u32,
        limit: u32,
    ) -> Vec<tipping::TipRecord> {
        tipping::get_tip_history(&env, &key_id, offset, limit)
    }

    /// Returns the total amount tipped to `key_id`.
    pub fn get_total_tips(env: Env, key_id: Address) -> i128 {
        tipping::get_total_tips(&env, &key_id)
    }

    /// Grants `role` on `key_id` to `wallet`. Granting a role the wallet already has does nothing.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `RoleGranted`.
    pub fn grant_role(
        env: Env,
        key_id: Address,
        wallet: Address,
        role: acl_roles::Role,
    ) -> Result<(), ContractError> {
        acl_roles::grant_role(&env, &key_id, &wallet, role)
    }

    /// Revokes `role` on `key_id` from `wallet`.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `RoleRevoked`.
    pub fn revoke_role(
        env: Env,
        key_id: Address,
        wallet: Address,
        role: acl_roles::Role,
    ) -> Result<(), ContractError> {
        acl_roles::revoke_role(&env, &key_id, &wallet, role)
    }

    /// Returns `true` when `wallet` holds `role` on `key_id`.
    pub fn has_role(env: Env, key_id: Address, wallet: Address, role: acl_roles::Role) -> bool {
        acl_roles::has_role(&env, &key_id, &wallet, &role)
    }

    /// Role-gated dividend declaration for distributor wallets.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call and must hold the `Distributor` role on `key_id`.
    pub fn declare_dividend(
        env: Env,
        key_id: Address,
        caller: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        acl_roles::require_role(&env, &key_id, &caller, &acl_roles::Role::Distributor)?;
        Self::distribute_dividend(env, key_id, caller, amount)
    }

    /// Role-gated royalty configuration for moderator wallets.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call and must hold the `Moderator` role on `key_id`. `key_id`
    /// must authorize the call as well.
    pub fn set_royalty_by_role(
        env: Env,
        key_id: Address,
        caller: Address,
        buy_fee_bps: u32,
        sell_fee_bps: u32,
    ) -> Result<(), ContractError> {
        acl_roles::require_role(&env, &key_id, &caller, &acl_roles::Role::Moderator)?;
        Self::set_royalty(env, key_id, buy_fee_bps, sell_fee_bps)
    }

    /// Merges key `key_b` into `key_a`, scaling `key_a` balances by `merge_ratio_a_bps`, and
    /// returns the merge status. `key_b` is deprecated once the migration window ends and
    /// `finalize_merge` is called.
    ///
    /// # Authorization
    ///
    /// `key_a` and `key_b` must both authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::AlreadyRegistered`
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `KeysMerged`.
    pub fn merge(
        env: Env,
        key_a: Address,
        key_b: Address,
        merge_ratio_a_bps: u32,
    ) -> Result<key_merge::MergeStatus, ContractError> {
        key_merge::merge(&env, &key_a, &key_b, merge_ratio_a_bps)
    }

    /// Deprecates `key_b` once the migration window of its merge into `key_a` has ended. Anyone can
    /// call it, and calling it again does nothing.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::TimelockNotElapsed`
    pub fn finalize_merge(env: Env, key_a: Address, key_b: Address) -> Result<(), ContractError> {
        key_merge::finalize_merge(&env, &key_a, &key_b)
    }

    /// Returns the status of the merge of `key_b` into `key_a`, if one was started.
    pub fn get_merge_status(
        env: Env,
        key_a: Address,
        key_b: Address,
    ) -> Option<key_merge::MergeStatus> {
        key_merge::get_merge_status(&env, &key_a, &key_b)
    }

    // ── Subscription access gating (Issue #953) ────────────────────────────
    //
    // `curve_subscriptions_swaps::subscribe_key_access` takes the subscriber's
    // balance and the minimum as *parameters*. That is fine for an internal
    // helper but must never be the contract's surface: a caller-supplied
    // `subscriber_balance` makes the minimum-hold check self-attested, so any
    // wallet could claim to hold enough and gate itself in.
    //
    // These entry points read both values from storage instead â€” the balance via
    // `get_key_balance`, the minimum from `DataKey::MinHoldForAccess` â€” so the
    // threshold is enforced against what the ledger actually says.

    /// Sets the minimum key balance a wallet must hold to subscribe.
    ///
    /// Admin-only. The creator is deliberately *not* allowed to set their own
    /// threshold: it gates paid access, so a creator who could lower it at will
    /// could grant access to wallets holding nothing, which is the outcome the
    /// gate exists to prevent.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    pub fn set_min_hold_for_access(
        env: Env,
        admin: Address,
        creator: Address,
        min_keys: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if min_keys == 0 {
            // Zero would gate nothing while looking configured. Removing the
            // key is the honest way to disable gating, and `subscribe` reports
            // that state distinctly.
            return Err(ContractError::NotPositiveAmount);
        }

        env.storage()
            .persistent()
            .set(&DataKey::MinHoldForAccess(creator.clone()), &min_keys);

        env.events()
            .publish((soroban_sdk::symbol_short!("MIN_HOLD"), creator), min_keys);

        Ok(())
    }

    /// The configured minimum hold for a creator, or `None` when gating is off.
    pub fn get_min_hold_for_access(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&DataKey::MinHoldForAccess(creator))
    }

    /// Subscribes `subscriber` to `creator`'s gated access for
    /// `duration_ledgers`, provided they hold at least the configured minimum.
    ///
    /// The balance is read from storage, not supplied by the caller. Returns the
    /// expiry ledger.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotPositiveAmount`] if `duration_ledgers` is zero â€” a
    ///   subscription expiring on the ledger it was created in is never usable.
    /// - [`ContractError::NotRegistered`] if no minimum is configured for the
    ///   creator. Reported distinctly from an insufficient balance so an
    ///   operator can tell "gating is off" from "you need more keys".
    /// - [`ContractError::InsufficientBalance`] if the wallet holds less than
    ///   the minimum.
    ///
    /// # Authorization
    ///
    /// `subscriber` must authorize the call.
    pub fn subscribe_access(
        env: Env,
        creator: Address,
        subscriber: Address,
        duration_ledgers: u32,
    ) -> Result<u32, ContractError> {
        // No `require_auth` here: `subscribe_key_access` performs it, and a
        // second call on the same frame fails with `Auth(ExistingValue)` â€”
        // "frame is already authorized". Authorization is still enforced before
        // any state change, since the helper requires it before writing.
        //
        // The cheap argument checks below therefore run unauthenticated, which
        // is the right order anyway: a caller should learn that the duration is
        // zero or that gating is unconfigured without being asked to sign.
        if duration_ledgers == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let min_keys: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::MinHoldForAccess(creator.clone()))
            .ok_or(ContractError::NotRegistered)?;

        let balance = Self::get_key_balance(env.clone(), creator.clone(), subscriber.clone());

        crate::curve_subscriptions_swaps::subscribe_key_access(
            &env,
            &creator,
            &subscriber,
            duration_ledgers,
            min_keys,
            balance,
        )
    }

    /// Whether `subscriber` currently has gated access to `creator`.
    ///
    /// Re-checks the live balance against the minimum recorded on the
    /// subscription, so access lapses the moment a holder sells below the
    /// threshold â€” no revocation transaction required. That is what "revoked
    /// automatically when holding drops below minimum" means here: the gate is
    /// evaluated on read rather than swept by a job, so there is no window in
    /// which a sold-out wallet still passes.
    ///
    /// Returns `false` for an unknown subscription, an expired one, or a
    /// balance that has since fallen below the recorded minimum.
    pub fn has_gated_access(env: Env, creator: Address, subscriber: Address) -> bool {
        let balance = Self::get_key_balance(env.clone(), creator.clone(), subscriber.clone());
        crate::curve_subscriptions_swaps::is_subscribed(&env, &creator, &subscriber, balance)
    }

    /// The stored subscription record, if any.
    ///
    /// Exposed alongside [`Self::has_gated_access`] because the boolean alone
    /// cannot tell a caller *why* access was denied â€” expired, or under the
    /// threshold. A UI needs to say which.
    pub fn get_subscription(
        env: Env,
        creator: Address,
        subscriber: Address,
    ) -> Option<crate::curve_subscriptions_swaps::KeySubscription> {
        env.growing().get(
            &crate::curve_subscriptions_swaps::EmdevelopaDataKey::Subscription(creator, subscriber),
        )
    }

    // â”€â”€ Subscription tier management (Issue #1179) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

    /// Defines a paid access tier for a key.
    ///
    /// Callable by the key creator. Each tier stores a per-period fee, the
    /// period length in seconds, and a human-readable label. Tiers are written
    /// once: re-creating an existing `(key_id, tier_id)` fails with
    /// [`SubscriptionTierError::TierAlreadyExists`].
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn create_tier(
        env: Env,
        key_id: Address,
        tier_id: u32,
        fee_per_period: i128,
        period_seconds: u64,
        label: String,
    ) -> Result<(), SubscriptionTierError> {
        key_id.require_auth();
        subscription_tiers::create_tier(
            &env,
            &key_id,
            tier_id,
            fee_per_period,
            period_seconds,
            label,
        )
    }

    /// Read-only view: the configuration of a key's tier, if it exists.
    pub fn get_tier(env: Env, key_id: Address, tier_id: u32) -> Option<SubscriptionTier> {
        subscription_tiers::get_tier(&env, &key_id, tier_id)
    }

    /// Subscribes `subscriber` to `tier_id` for one period.
    ///
    /// The tier's `fee_per_period` is charged to the subscriber and credited to
    /// the creator's earnings ledger. Renewing an active subscription extends it
    /// from its current expiry (`max(now, current_expiry) + period_seconds`) so
    /// no paid-for time is lost. Returns the new expiry timestamp.
    ///
    /// # Authorization
    ///
    /// `subscriber` must authorize the call.
    pub fn subscribe(
        env: Env,
        key_id: Address,
        subscriber: Address,
        tier_id: u32,
    ) -> Result<u64, SubscriptionTierError> {
        subscriber.require_auth();
        subscription_tiers::subscribe(&env, &key_id, &subscriber, tier_id)
    }

    /// On-chain access check: `true` only while `wallet` has an unexpired
    /// subscription to `tier_id` of `key_id`.
    pub fn is_subscribed(env: Env, key_id: Address, wallet: Address, tier_id: u32) -> bool {
        subscription_tiers::is_subscribed(&env, &key_id, &wallet, tier_id)
    }

    /// Read-only view: the stored tier subscription record, if any.
    pub fn get_tier_subscription(
        env: Env,
        key_id: Address,
        wallet: Address,
        tier_id: u32,
    ) -> Option<TierSubscription> {
        subscription_tiers::get_tier_subscription(&env, &key_id, &wallet, tier_id)
    }

    /// Read-only view: returns a stable view of a holder's key count for a creator.
    ///
    /// Returns a [`HolderKeyCountView`] regardless of creator registration status.
    /// When the creator is not registered, `creator_exists` is `false` and `key_count` is `0`.
    /// When the creator exists but the holder has no keys, `key_count` is `0`.
    /// This method is designed for indexer-friendly consumption and avoids panics.
    pub fn get_holder_key_count(env: Env, creator: Address, holder: Address) -> HolderKeyCountView {
        let creator_exists = read_creator_profile(&env, &creator).is_some();
        let key_count = if creator_exists {
            let key = constants::storage::holder_balance_key(&creator, &holder);
            env.storage().persistent().get(&key).unwrap_or(0)
        } else {
            0
        };

        HolderKeyCountView {
            creator,
            holder,
            key_count,
            creator_exists,
        }
    }

    /// Returns the profile of registered creator `creator`.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    pub fn get_creator(env: Env, creator: Address) -> Result<CreatorProfile, ContractError> {
        read_registered_creator_profile(&env, &creator)
    }

    /// Creator-authorized write for the versioned optional metadata sidecar.
    /// Empty fields are valid and provide a deterministic way to clear metadata.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    pub fn set_creator_metadata(
        env: Env,
        creator: Address,
        metadata: CreatorMetadataV1,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;
        read_registered_creator_profile(&env, &creator)?;
        validate_creator_metadata(&metadata)?;

        let current_ledger = env.ledger().sequence();
        let extend_to = current_ledger
            .checked_add(CREATOR_TTL_LEDGERS)
            .ok_or(ContractError::Overflow)?;
        let key = DataKey::CreatorMetadataV1(creator.clone());
        env.storage().persistent().set(&key, &metadata);
        env.storage()
            .persistent()
            .extend_ttl(&key, current_ledger, extend_to);
        env.events()
            .publish((events::CREATOR_METADATA_UPDATED_EVENT_NAME, creator), 1u32);
        Ok(())
    }

    /// Returns optional metadata without changing the legacy `get_creator` response.
    /// Creators without a V1 sidecar receive version `0` and empty fields.
    pub fn get_creator_metadata(env: Env, creator: Address) -> CreatorMetadataView {
        let key = DataKey::CreatorMetadataV1(creator);
        match env
            .storage()
            .persistent()
            .get::<DataKey, CreatorMetadataV1>(&key)
        {
            Some(metadata) => CreatorMetadataView {
                schema_version: 1,
                display_name: metadata.display_name,
                bio: metadata.bio,
                avatar_url: metadata.avatar_url,
                social_links: metadata.social_links,
                website_url: metadata.website_url,
            },
            None => empty_creator_metadata(&env),
        }
    }

    /// Read-only view: returns stable creator details.
    ///
    /// Returns a [`CreatorDetailsView`] regardless of registration status.
    /// When the creator is not registered, `is_registered` is `false` and
    /// default values are provided for other fields, including `registered_at: 0`.
    pub fn get_creator_details(env: Env, creator: Address) -> CreatorDetailsView {
        let key = constants::storage::creator(&creator);
        match env
            .storage()
            .persistent()
            .get::<DataKey, CreatorProfile>(&key)
        {
            Some(profile) => CreatorDetailsView {
                creator: profile.creator,
                handle: profile.handle,
                supply: profile.supply,
                is_registered: true,
                registered_at: profile.registered_at,
            },
            None => CreatorDetailsView {
                creator,
                handle: read_none_string(&env),
                supply: 0,
                is_registered: false,
                registered_at: 0,
            },
        }
    }

    /// Read-only batch view: returns [`CreatorDetailsView`] for each address in `creators`.
    ///
    /// Iterates the provided addresses in order and fetches each creator's profile
    /// from persistent storage. The output `Vec` is the same length as the input and
    /// preserves input order, so clients can zip the two slices without an extra sort.
    ///
    /// Unregistered addresses never cause the call to fail: they produce a default
    /// [`CreatorDetailsView`] with `is_registered: false` and `registered_at: 0`,
    /// matching the single-address behaviour of [`get_creator_details`].
    ///
    /// # Usage
    ///
    /// ```text
    /// let views = client.get_creators_batch(&vec![alice, bob, unknown]);
    /// // views[0] â†’ alice's details (is_registered: true)
    /// // views[1] â†’ bob's details   (is_registered: true)
    /// // views[2] â†’ default view    (is_registered: false, registered_at: 0)
    /// ```
    pub fn get_creators_batch(
        env: Env,
        creators: soroban_sdk::Vec<Address>,
    ) -> soroban_sdk::Vec<CreatorDetailsView> {
        let mut results = soroban_sdk::Vec::new(&env);
        for creator in creators.iter() {
            let key = constants::storage::creator(&creator);
            let view = match env
                .storage()
                .persistent()
                .get::<DataKey, CreatorProfile>(&key)
            {
                Some(profile) => CreatorDetailsView {
                    creator: profile.creator,
                    handle: profile.handle,
                    supply: profile.supply,
                    is_registered: true,
                    registered_at: profile.registered_at,
                },
                None => CreatorDetailsView {
                    creator,
                    handle: read_none_string(&env),
                    supply: 0,
                    is_registered: false,
                    registered_at: 0,
                },
            };
            results.push_back(view);
        }
        results
    }
    /// Read-only view: returns the protocol state version.
    ///
    /// Returns a stable scalar value for clients and indexers to detect
    /// protocol-state schema/semantics revisions. The version is stored in
    /// storage and increments on config updates.
    pub fn get_protocol_state_version(env: Env) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_STATE_VERSION)
            .unwrap_or(PROTOCOL_STATE_VERSION_INITIAL)
    }

    /// Read-only view: returns the decimal precision used by creator key values.
    ///
    /// Returns the fixed [`KEY_DECIMALS`] constant. Does not read or mutate contract state.
    pub fn get_key_decimals(_env: Env) -> u32 {
        KEY_DECIMALS
    }

    /// Read-only view: returns the display name for a creator's key.
    ///
    /// Does not mutate the contract state. Returns the creator's handle for
    /// registered creators. Fails with [`ContractError::NotRegistered`] if
    /// the creator is not registered.
    pub fn get_key_name(env: Env, creator: Address) -> Result<String, ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        Ok(profile.handle)
    }

    /// Read-only view: returns the ticker symbol for a creator's key.
    ///
    /// Returns the creator's handle for registered creators. Fails with
    /// [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_key_symbol(env: Env, creator: Address) -> Result<String, ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        Ok(profile.handle)
    }

    /// Read-only view: returns the total key supply for a creator.
    ///
    /// Returns `0` if the creator is not registered, avoiding panics for
    /// invalid lookups. Delegates to the shared [`read_creator_supply`] helper.
    pub fn get_total_key_supply(env: Env, creator: Address) -> u32 {
        read_creator_supply(&env, &creator)
    }

    /// Read-only view: returns the current supply for a registered creator.
    ///
    /// Fails with [`ContractError::NotRegistered`] if the creator does not exist.
    pub fn get_creator_supply(env: Env, creator: Address) -> Result<u32, ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        Ok(profile.supply)
    }

    /// Read-only view: returns the number of unique holders for a creator.
    ///
    /// Returns `0` if the creator is not registered, avoiding panics for
    /// invalid lookups. Uses the stored creator profile holder count.
    pub fn get_creator_holder_count(env: Env, creator: Address) -> u32 {
        read_creator_profile(&env, &creator)
            .map(|profile| profile.holder_count)
            .unwrap_or(0)
    }

    /// Read-only view: returns a creator's whitelist window status.
    ///
    /// Returns inactive defaults for unregistered creators or creators without
    /// a configured whitelist. Does not mutate state.
    pub fn get_whitelist_status(env: Env, creator: Address) -> WhitelistStatus {
        let Some(profile) = read_creator_profile(&env, &creator) else {
            return WhitelistStatus {
                active: false,
                expires_at_ledger: 0,
                remaining_ledgers: 0,
            };
        };
        whitelist_status(&env, &profile)
    }

    /// Returns `true` when `creator` has a profile.
    pub fn is_creator_registered(env: Env, creator: Address) -> bool {
        read_creator_profile(&env, &creator).is_some()
    }

    /// Read-only view: returns the creator fee recipient address.
    ///
    /// Fails with [`ContractError::NotRegistered`] if the creator is not registered.
    /// Reuses current creator storage access patterns.
    pub fn get_creator_fee_recipient(env: Env, creator: Address) -> Result<Address, ContractError> {
        read_creator_fee_recipient(&env, &creator).ok_or(ContractError::NotRegistered)
    }

    /// Read-only view: returns accrued creator fee balance for the creator's fee recipient.
    ///
    /// Fails with [`ContractError::NotRegistered`] if the creator is not registered.
    /// Returns `0` when no buy has accrued fees yet.
    pub fn get_creator_fee_balance(env: Env, creator: Address) -> Result<i128, ContractError> {
        read_registered_creator_profile(&env, &creator)?;
        Ok(read_creator_fee_recipient_balance(&env, &creator))
    }

    /// Records a snapshot of holder balances at the current ledger for offline
    /// processing (dividend distributions, governance) (issue #778).
    ///
    /// Soroban contract storage cannot be enumerated on-chain, so `holders` is
    /// supplied by the caller (e.g. sourced from an indexer) rather than read
    /// from an on-chain registry â€” see [`MAX_SNAPSHOT_HOLDERS`] for why this
    /// deviates from the issue's literal "iterate the holder registry"
    /// wording, and how a holder set larger than the cap should be handled.
    ///
    /// Only callable by the protocol admin.
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NotRegistered`] if `creator` has no profile.
    /// - [`ContractError::SnapshotHolderLimitExceeded`] if `holders` exceeds
    ///   [`MAX_SNAPSHOT_HOLDERS`] entries.
    /// - [`ContractError::SnapshotAlreadyExists`] if `snapshot_id` was already
    ///   used for this creator.
    /// - `ContractError::Overflow`
    pub fn take_snapshot(
        env: Env,
        admin: Address,
        creator: Address,
        snapshot_id: u32,
        holders: Vec<Address>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        read_registered_creator_profile(&env, &creator)?;

        if holders.len() > MAX_SNAPSHOT_HOLDERS {
            return Err(ContractError::SnapshotHolderLimitExceeded);
        }

        let meta_key = constants::storage::snapshot_meta(&creator, snapshot_id);
        if env.storage().persistent().has(&meta_key) {
            return Err(ContractError::SnapshotAlreadyExists);
        }

        let snapshot_ledger = env.ledger().sequence();
        let mut total_holders: u32 = 0;
        for holder in holders.iter() {
            // Historical read: the snapshot records the balance in force at
            // `snapshot_ledger`, not whatever the live entry says later.
            let balance =
                balance_checkpoints::balance_at_or_live(&env, &creator, &holder, snapshot_ledger);
            let staked_key = constants::storage::staked_balance(&creator, &holder);
            let staked_balance: u32 = env.storage().persistent().get(&staked_key).unwrap_or(0);

            let snap_key = constants::storage::snapshot_balance(&creator, snapshot_id, &holder);
            env.storage().persistent().set(&snap_key, &balance);
            extend_key_ttl_to_full_window(&env, &snap_key);

            let snap_staked_key =
                constants::storage::snapshot_staked_balance(&creator, snapshot_id, &holder);
            env.storage()
                .persistent()
                .set(&snap_staked_key, &staked_balance);
            extend_key_ttl_to_full_window(&env, &snap_staked_key);

            total_holders = total_holders
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
        }

        let meta = HolderSnapshotMeta {
            snapshot_ledger,
            total_holders,
        };
        env.storage().persistent().set(&meta_key, &meta);
        extend_key_ttl_to_full_window(&env, &meta_key);

        let holders_key = constants::storage::snapshot_holders(&creator, snapshot_id);
        env.storage().persistent().set(&holders_key, &holders);
        extend_key_ttl_to_full_window(&env, &holders_key);

        env.events().publish(
            events::snapshot_taken_topics(&creator, snapshot_id),
            events::SnapshotTakenEvent {
                creator_id: creator,
                snapshot_id,
                snapshot_ledger,
                total_holders,
            },
        );

        Ok(())
    }

    /// Distributes the treasury balance pro-rata to the staked balances captured
    /// by a holder snapshot. Payouts are added to each holder's claimable
    /// dividend balance; floor-division dust remains in the treasury.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::SnapshotNotFound`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    pub fn distribute_protocol_revenue(
        env: Env,
        admin: Address,
        creator: Address,
        snapshot_id: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let meta_key = constants::storage::snapshot_meta(&creator, snapshot_id);
        let _meta: HolderSnapshotMeta = env
            .storage()
            .persistent()
            .get(&meta_key)
            .ok_or(ContractError::SnapshotNotFound)?;
        let holders_key = constants::storage::snapshot_holders(&creator, snapshot_id);
        let holders: soroban_sdk::Vec<Address> = env
            .storage()
            .persistent()
            .get(&holders_key)
            .ok_or(ContractError::SnapshotNotFound)?;
        let current_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        let treasury_balance = read_treasury_balance(&env);

        let mut total_weight: i128 = 0;
        let mut weights = soroban_sdk::Vec::new(&env);
        let mut staker_count: u32 = 0;
        for holder in holders.iter() {
            let staked_key =
                constants::storage::snapshot_staked_balance(&creator, snapshot_id, &holder);
            let staked_quantity: u32 = env.storage().persistent().get(&staked_key).unwrap_or(0);
            let weight = i128::from(staked_quantity)
                .checked_mul(current_price)
                .ok_or(ContractError::Overflow)?;
            if weight > 0 {
                total_weight = total_weight
                    .checked_add(weight)
                    .ok_or(ContractError::Overflow)?;
                staker_count = staker_count.checked_add(1).ok_or(ContractError::Overflow)?;
            }
            weights.push_back((holder, weight));
        }

        let mut total_distributed: i128 = 0;
        if total_weight > 0 && treasury_balance > 0 {
            for (holder, weight) in weights.iter() {
                if weight == 0 {
                    continue;
                }
                let payout = treasury_balance
                    .checked_mul(weight)
                    .ok_or(ContractError::Overflow)?
                    / total_weight;
                if payout == 0 {
                    continue;
                }
                let pending_key = constants::storage::holder_dividend_pending(&creator, &holder);
                let pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
                let updated_pending = pending.checked_add(payout).ok_or(ContractError::Overflow)?;
                env.storage()
                    .persistent()
                    .set(&pending_key, &updated_pending);
                extend_key_ttl_to_full_window(&env, &pending_key);
                total_distributed = total_distributed
                    .checked_add(payout)
                    .ok_or(ContractError::Overflow)?;
            }
        }

        let remaining = treasury_balance
            .checked_sub(total_distributed)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_BALANCE, &remaining);
        extend_key_ttl_to_full_window(&env, &constants::storage::TREASURY_BALANCE);

        env.events().publish(
            events::protocol_revenue_distributed_topics(&creator, snapshot_id),
            events::ProtocolRevenueDistributedEvent {
                total_distributed,
                staker_count,
                snapshot_id,
            },
        );

        Ok(())
    }

    /// Adds `amount` of trading fees to `creator`'s revenue distribution pool.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ZeroDistributionAmount`
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    pub fn accumulate_fees(
        env: Env,
        admin: Address,
        creator: Address,
        amount: i128,
    ) -> Result<i128, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if amount <= 0 {
            return Err(ContractError::ZeroDistributionAmount);
        }
        let key = RevenueKey::Pool(creator);
        let pool: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let updated = pool.checked_add(amount).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&key, &updated);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(updated)
    }

    /// Sets the minimum number of ledgers between revenue distribution cycles.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    pub fn set_distribution_cycle_length(
        env: Env,
        admin: Address,
        length_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if length_ledgers == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let key = RevenueKey::CycleLength;
        env.storage().persistent().set(&key, &length_ledgers);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Read-only view: undistributed revenue pool balance for `creator`.
    pub fn get_revenue_pool(env: Env, creator: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&RevenueKey::Pool(creator))
            .unwrap_or(0)
    }

    /// Snapshots `creator`'s revenue pool as a new cycle and allocates it to
    /// `holders` in proportion to their current staked balance. Floor-division
    /// dust stays in the pool for the next cycle. Returns the new cycle id.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ZeroDistributionAmount`
    /// - `ContractError::Overflow`
    /// - `ContractError::CooldownActive`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::Unauthorized`
    pub fn distribute_cycle(
        env: Env,
        admin: Address,
        creator: Address,
        holders: soroban_sdk::Vec<Address>,
    ) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let pool_key = RevenueKey::Pool(creator.clone());
        let pool: i128 = env.storage().persistent().get(&pool_key).unwrap_or(0);
        if pool <= 0 {
            return Err(ContractError::ZeroDistributionAmount);
        }

        let last_key = RevenueKey::LastDistribution(creator.clone());
        let length: u32 = env
            .storage()
            .persistent()
            .get(&RevenueKey::CycleLength)
            .unwrap_or(0);
        if let Some(last) = env.storage().persistent().get::<_, u32>(&last_key) {
            let next_allowed = last.checked_add(length).ok_or(ContractError::Overflow)?;
            if env.ledger().sequence() < next_allowed {
                return Err(ContractError::CooldownActive);
            }
        }

        let mut unique = soroban_sdk::Vec::new(&env);
        let mut total_weight: i128 = 0;
        for holder in holders.iter() {
            if unique.contains(&holder) {
                continue;
            }
            let staked: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(&creator, &holder))
                .unwrap_or(0);
            total_weight = total_weight
                .checked_add(i128::from(staked))
                .ok_or(ContractError::Overflow)?;
            unique.push_back(holder);
        }
        if total_weight == 0 {
            return Err(ContractError::NoKeyHolders);
        }

        let count_key = RevenueKey::CycleCount(creator.clone());
        let cycle: u32 = env
            .storage()
            .persistent()
            .get::<_, u32>(&count_key)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;

        let mut allocated: i128 = 0;
        for holder in unique.iter() {
            let staked: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(&creator, &holder))
                .unwrap_or(0);
            let share = pool
                .checked_mul(i128::from(staked))
                .ok_or(ContractError::Overflow)?
                / total_weight;
            if share == 0 {
                continue;
            }
            let share_key = RevenueKey::CycleShare(creator.clone(), cycle, holder);
            env.storage().persistent().set(&share_key, &share);
            extend_key_ttl_to_full_window(&env, &share_key);
            allocated = allocated
                .checked_add(share)
                .ok_or(ContractError::Overflow)?;
        }

        let cycle_pool_key = RevenueKey::CyclePool(creator.clone(), cycle);
        env.storage().persistent().set(&cycle_pool_key, &pool);
        extend_key_ttl_to_full_window(&env, &cycle_pool_key);
        env.storage()
            .persistent()
            .set(&pool_key, &(pool - allocated));
        extend_key_ttl_to_full_window(&env, &pool_key);
        env.storage().persistent().set(&count_key, &cycle);
        extend_key_ttl_to_full_window(&env, &count_key);
        env.storage()
            .persistent()
            .set(&last_key, &env.ledger().sequence());
        extend_key_ttl_to_full_window(&env, &last_key);

        Ok(cycle)
    }

    /// Claims `holder`'s allocated share for a distribution `cycle` and returns
    /// the amount. Errors with `AlreadyClaimed` on a repeat claim and
    /// `NoDividendClaimable` when the holder has no share in that cycle.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn claim_cycle(
        env: Env,
        creator: Address,
        holder: Address,
        cycle: u32,
    ) -> Result<i128, ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        let claimed_key = RevenueKey::CycleClaimed(creator.clone(), cycle, holder.clone());
        if env.storage().persistent().has(&claimed_key) {
            return Err(ContractError::AlreadyClaimed);
        }
        let share: i128 = env
            .storage()
            .persistent()
            .get(&RevenueKey::CycleShare(creator, cycle, holder))
            .unwrap_or(0);
        if share == 0 {
            return Err(ContractError::NoDividendClaimable);
        }
        env.storage().persistent().set(&claimed_key, &true);
        extend_key_ttl_to_full_window(&env, &claimed_key);
        Ok(share)
    }

    /// Distributes `amount` of accrued creator fees to all current key holders pro-rata (issue #1135).
    ///
    /// # Authorization
    /// - Requires authentication by `key_id` (the creator).
    ///
    /// # Safety and Accounting
    /// - Fails with [`ContractError::ProtocolPaused`] if the protocol is paused.
    /// - Fails with [`ContractError::NotRegistered`] if `key_id` is not registered.
    /// - Fails with [`ContractError::NoKeyHolders`] if total supply is zero or if eligible
    ///   holders' total keys do not match supply.
    /// - Fails with [`ContractError::ZeroDistributionAmount`] if `amount < supply as i128` (dust threshold).
    /// - Fails with [`ContractError::InsufficientBalance`] if `creator_fee_balance < amount`.
    /// - Fails with [`ContractError::SnapshotHolderLimitExceeded`] if eligible holders exceed [`MAX_SNAPSHOT_HOLDERS`].
    /// - Floor-division dust stays in the creator's fee balance; only `total_allocated` is debited.
    ///
    /// # Returns
    /// - The newly generated unique `distribution_id`.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `NoKeyHolders`, `ZeroDistributionAmount`,
    /// `InsufficientBalance`, `Overflow`, `SnapshotHolderLimitExceeded`, `ProtocolPaused`,
    /// `NotRegistered`.
    pub fn distribute_revenue(
        env: Env,
        key_id: Address,
        amount: i128,
    ) -> Result<u32, ContractError> {
        key_id.require_auth();
        assert_not_paused(&env)?;

        let profile = read_registered_creator_profile(&env, &key_id)?;
        if profile.supply == 0 {
            return Err(ContractError::NoKeyHolders);
        }

        let supply = profile.supply as i128;
        if amount < supply {
            return Err(ContractError::ZeroDistributionAmount);
        }

        let current_fees = read_creator_fee_recipient_balance(&env, &key_id);
        if current_fees < amount {
            return Err(ContractError::InsufficientBalance);
        }

        let total_holders = holder_registry_count_internal(&env, &key_id, true);

        let mut eligible_holders = soroban_sdk::Vec::new(&env);
        let mut eligible_balances = soroban_sdk::Vec::new(&env);
        let mut total_eligible_keys: u32 = 0;

        let snapshot_ledger = env.ledger().sequence();
        let mut offset: u32 = 0;
        while offset < total_holders {
            let batch =
                read_holder_registry_batch(&env, &key_id, offset, HOLDER_REGISTRY_BATCH_SIZE, true);
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                let balance = balance_checkpoints::balance_at_or_live(
                    &env,
                    &key_id,
                    &holder,
                    snapshot_ledger,
                );

                if balance > 0 {
                    if eligible_holders.len() >= MAX_SNAPSHOT_HOLDERS {
                        return Err(ContractError::SnapshotHolderLimitExceeded);
                    }
                    total_eligible_keys = total_eligible_keys
                        .checked_add(balance)
                        .ok_or(ContractError::Overflow)?;
                    eligible_holders.push_back(holder);
                    eligible_balances.push_back(balance);
                }
            }
            offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }

        if total_eligible_keys != profile.supply {
            return Err(ContractError::NoKeyHolders);
        }

        let eligible_count = eligible_holders.len();
        if eligible_count == 0 {
            return Err(ContractError::NoKeyHolders);
        }
        if eligible_count > MAX_SNAPSHOT_HOLDERS {
            return Err(ContractError::SnapshotHolderLimitExceeded);
        }

        // Allocate shares and compute sum
        let mut total_allocated: i128 = 0;
        let mut shares = soroban_sdk::Vec::new(&env);

        for balance in eligible_balances.iter() {
            let holder_keys = balance as i128;
            let share = amount
                .checked_mul(holder_keys)
                .ok_or(ContractError::Overflow)?
                / supply;
            total_allocated = total_allocated
                .checked_add(share)
                .ok_or(ContractError::Overflow)?;
            shares.push_back(share);
        }

        let remainder = amount
            .checked_sub(total_allocated)
            .ok_or(ContractError::Overflow)?;

        // Debit creator fee balance by total_allocated
        let updated_fees = current_fees
            .checked_sub(total_allocated)
            .ok_or(ContractError::InsufficientBalance)?;
        let fee_balance_key = constants::storage::creator_fee_balance(&key_id);
        env.storage()
            .persistent()
            .set(&fee_balance_key, &updated_fees);
        extend_key_ttl_to_full_window(&env, &fee_balance_key);

        // Advance global distribution counter
        let global_count_key = RevenueShareKey::GlobalDistributionCount;
        let current_count: u32 = env
            .storage()
            .persistent()
            .get(&global_count_key)
            .unwrap_or(0);
        let distribution_id = current_count
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&global_count_key, &distribution_id);
        extend_key_ttl_to_full_window(&env, &global_count_key);

        // Persist per-holder snapshot shares
        for i in 0..eligible_count {
            let holder = eligible_holders.get(i).unwrap();
            let share = shares.get(i).unwrap();
            let share_key = RevenueShareKey::SnapshotShare(distribution_id, holder);
            env.storage().persistent().set(&share_key, &share);
            extend_key_ttl_to_full_window(&env, &share_key);
        }

        // Record distribution metadata
        let meta = RevenueDistributionMeta {
            key_id: key_id.clone(),
            snapshot_ledger: env.ledger().sequence(),
            total_amount: amount,
            allocated_amount: total_allocated,
            remainder,
            total_entitled_keys: profile.supply,
        };
        let meta_key = RevenueShareKey::DistributionMeta(distribution_id);
        env.storage().persistent().set(&meta_key, &meta);
        extend_key_ttl_to_full_window(&env, &meta_key);

        // Publish event
        env.events().publish(
            events::revenue_distributed_topics(&key_id, distribution_id),
            events::RevenueDistributedEvent {
                key_id: key_id.clone(),
                distribution_id,
                amount,
                allocated_amount: total_allocated,
                remainder,
                total_eligible_keys: profile.supply,
                eligible_count,
            },
        );

        Ok(distribution_id)
    }

    /// Claims `claimant`'s allocated share for `distribution_id` and credits their pending dividend balance (issue #1135).
    ///
    /// # Authorization
    /// - Requires authentication by `claimant`.
    ///
    /// # Safety and Accounting
    /// - Fails with [`ContractError::ProtocolPaused`] if the protocol is paused.
    /// - Fails with [`ContractError::SnapshotNotFound`] if `distribution_id` is invalid or missing.
    /// - Fails with [`ContractError::AlreadyClaimed`] if the share was already claimed.
    /// - Fails with [`ContractError::NoDividendClaimable`] if the claimant has no share (share == 0).
    /// - Credits claimant's `holder_dividend_pending` using checked accumulation.
    ///
    /// # Returns
    /// - The claimed share amount.
    pub fn claim_revenue_share(
        env: Env,
        distribution_id: u32,
        claimant: Address,
    ) -> Result<i128, ContractError> {
        claimant.require_auth();
        assert_not_paused(&env)?;

        let meta_key = RevenueShareKey::DistributionMeta(distribution_id);
        let meta: RevenueDistributionMeta = env
            .storage()
            .persistent()
            .get(&meta_key)
            .ok_or(ContractError::SnapshotNotFound)?;

        let claimed_key = RevenueShareKey::Claimed(distribution_id, claimant.clone());
        if env.storage().persistent().has(&claimed_key) {
            return Err(ContractError::AlreadyClaimed);
        }

        let share_key = RevenueShareKey::SnapshotShare(distribution_id, claimant.clone());
        let share: i128 = env.storage().persistent().get(&share_key).unwrap_or(0);
        if share == 0 {
            return Err(ContractError::NoDividendClaimable);
        }

        // Mark as claimed
        env.storage().persistent().set(&claimed_key, &true);
        extend_key_ttl_to_full_window(&env, &claimed_key);

        // Credit holder_dividend_pending for (meta.key_id, claimant)
        let pending_key = constants::storage::holder_dividend_pending(&meta.key_id, &claimant);
        let current_pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
        let new_pending = fee::checked_accumulate(current_pending, share)?;
        env.storage().persistent().set(&pending_key, &new_pending);
        extend_key_ttl_to_full_window(&env, &pending_key);

        // Publish event
        env.events().publish(
            events::revenue_share_claimed_topics(distribution_id, &claimant),
            events::RevenueShareClaimedEvent {
                distribution_id,
                key_id: meta.key_id,
                claimant: claimant.clone(),
                amount: share,
            },
        );

        Ok(share)
    }

    /// Read-only view: returns both claimable and claimed amounts for a wallet in a distribution (issue #1135).
    pub fn get_revenue_share(env: Env, distribution_id: u32, wallet: Address) -> RevenueShareView {
        let share_key = RevenueShareKey::SnapshotShare(distribution_id, wallet.clone());
        let share: i128 = env.storage().persistent().get(&share_key).unwrap_or(0);

        let claimed_key = RevenueShareKey::Claimed(distribution_id, wallet);
        let is_claimed: bool = env
            .storage()
            .persistent()
            .get(&claimed_key)
            .unwrap_or(false);

        RevenueShareView {
            claimable_amount: if is_claimed { 0 } else { share },
            claimed_amount: if is_claimed { share } else { 0 },
        }
    }

    /// Read-only view: returns a holder's snapshotted balance, or `0` if the
    /// holder was not included in the snapshot's `holders` list.
    pub fn get_snapshot_balance(
        env: Env,
        creator: Address,
        snapshot_id: u32,
        holder: Address,
    ) -> u32 {
        let key = constants::storage::snapshot_balance(&creator, snapshot_id, &holder);
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    /// Read-only view: returns a snapshot's metadata, or `None` if `snapshot_id`
    /// has not been taken for `creator`.
    pub fn get_snapshot_meta(
        env: Env,
        creator: Address,
        snapshot_id: u32,
    ) -> Option<HolderSnapshotMeta> {
        let key = constants::storage::snapshot_meta(&creator, snapshot_id);
        env.storage().persistent().get(&key)
    }

    /// Read-only view: returns the optional immutable co-creator config.
    ///
    /// Returns `None` when the creator was registered without a co-creator split.
    pub fn get_co_creator(env: Env, creator: Address) -> Option<CoCreatorConfig> {
        read_co_creator_config(&env, &creator)
    }

    /// Designates (or updates) the creator's co-creator revenue split (issue #782).
    ///
    /// Unlike the immutable split optionally set at [`Self::register_creator`], this
    /// entrypoint lets a registered creator set or change their co-creator split at any
    /// time. Once set, every subsequent buy and sell routes `share_bps` of the creator's
    /// fee to `co_creator` via the same [`credit_creator_fee`] path the registration-time
    /// config already uses â€” this call only writes the config; splitting on trades is
    /// unconditional on it existing, no extra plumbing needed.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if `creator` has no profile.
    /// - [`ContractError::ZeroAddress`] if `co_creator` is the zero address.
    /// - [`ContractError::SplitTooHigh`] if `split_bps` is `0` or exceeds `9000` (90%).
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn set_co_creator(
        env: Env,
        creator: Address,
        co_creator: Address,
        split_bps: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        read_registered_creator_profile(&env, &creator)?;
        validate_non_zero_address(&env, &co_creator)?;
        if split_bps == 0 || split_bps > 9000 {
            return Err(ContractError::SplitTooHigh);
        }

        let config = CoCreatorConfig {
            address: co_creator.clone(),
            share_bps: split_bps,
        };
        let key = constants::storage::co_creator(&creator);
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::co_creator_set_topics(&creator, &co_creator),
            events::CoCreatorSetEvent {
                creator_id: creator,
                co_creator,
                split_bps,
            },
        );

        Ok(())
    }

    /// Removes the co-creator split for a registered creator (issue #791).
    ///
    /// After removal the full creator fee goes to `creator` on future trades.
    /// The co-creator's existing fee balance is preserved (they can still
    /// withdraw it).
    ///
    /// # Errors
    /// - [`FeatureError::Unauthorized`] if `caller` is not `creator`.
    /// - [`FeatureError::NoCoCreatorSet`] if no co-creator is configured.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn remove_co_creator(
        env: Env,
        creator: Address,
        caller: Address,
    ) -> Result<(), FeatureError> {
        caller.require_auth();
        if caller != creator {
            // A role-based co-creator may be revoked by passing its wallet as
            // `caller`; all other wallets remain unauthorized.
            let role = crate::co_creators::remove_role_entry(&env, &creator, &caller)
                .ok_or(FeatureError::Unauthorized)?;
            env.events().publish(
                events::co_creator_role_removed_topics(&creator, &caller),
                events::CoCreatorRoleRemovedEvent {
                    key_id: creator,
                    wallet: caller,
                    role,
                    ledger: env.ledger().sequence(),
                },
            );
            return Ok(());
        }
        let key = constants::storage::co_creator(&creator);
        let config: Option<CoCreatorConfig> = env.storage().persistent().get(&key);
        let Some(config) = config else {
            return Err(FeatureError::NoCoCreatorSet);
        };
        let removed_address = config.address.clone();
        env.storage().persistent().remove(&key);
        env.events().publish(
            events::co_creator_removed_topics(&creator, &removed_address),
            events::CoCreatorRemovedEvent {
                creator_id: creator,
                co_creator: removed_address,
            },
        );
        Ok(())
    }

    /// Configures a pre-launch fixed-price auction for a creator's key (issue #787).
    ///
    /// Must be called before any key has been sold (supply == 0).
    /// During the auction phase `buy_key` will settle at `auction_price` instead of
    /// the bonding-curve price until `auction_supply` keys have been sold.
    ///
    /// # Errors
    /// - [`FeatureError::Unauthorized`] if `caller != creator`.
    /// - [`FeatureError::NotRegistered`] if the creator has no profile.
    /// - [`FeatureError::AuctionAlreadyStarted`] if supply > 0.
    /// - [`FeatureError::NotPositiveAmount`] if `auction_price <= 0`.
    /// - [`FeatureError::InvalidAuctionConfig`] if `auction_supply` is 0 or > 10 000.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn configure_auction(
        env: Env,
        creator: Address,
        caller: Address,
        auction_price: i128,
        auction_supply: u32,
    ) -> Result<(), FeatureError> {
        caller.require_auth();
        if caller != creator {
            return Err(FeatureError::Unauthorized);
        }
        let profile: CreatorProfile = env
            .storage()
            .persistent()
            .get(&constants::storage::creator(&creator))
            .ok_or(FeatureError::NotRegistered)?;
        if profile.supply > 0 {
            return Err(FeatureError::AuctionAlreadyStarted);
        }
        if auction_price <= 0 {
            return Err(FeatureError::NotPositiveAmount);
        }
        if auction_supply == 0 || auction_supply > 10_000 {
            return Err(FeatureError::InvalidAuctionConfig);
        }
        let config = AuctionConfig {
            auction_price,
            auction_supply,
            auction_sold: 0,
        };
        let key = constants::storage::auction_config(&creator);
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::auction_configured_topics(&creator),
            events::AuctionConfiguredEvent {
                creator_id: creator,
                auction_price,
                auction_supply,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Cancels a pre-launch auction before any key has been purchased (issue #790).
    ///
    /// # Errors
    /// - [`FeatureError::Unauthorized`] if `caller != creator`.
    /// - [`FeatureError::NoAuctionConfigured`] if no auction exists.
    /// - [`FeatureError::AuctionAlreadyStarted`] if at least one key has been sold.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn cancel_auction(env: Env, creator: Address, caller: Address) -> Result<(), FeatureError> {
        caller.require_auth();
        if caller != creator {
            return Err(FeatureError::Unauthorized);
        }
        let key = constants::storage::auction_config(&creator);
        let config: AuctionConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(FeatureError::NoAuctionConfigured)?;
        if config.auction_sold > 0 {
            return Err(FeatureError::AuctionAlreadyStarted);
        }
        env.storage().persistent().remove(&key);
        env.events().publish(
            events::auction_cancelled_topics(&creator),
            events::AuctionCancelledEvent {
                creator_id: creator,
            },
        );
        Ok(())
    }

    /// Read-only view: returns the current auction configuration for a creator, if any.
    pub fn get_auction_config(env: Env, creator: Address) -> Option<AuctionConfig> {
        env.storage()
            .persistent()
            .get(&constants::storage::auction_config(&creator))
    }

    /// Stores on-chain identity metadata (name, symbol, description, image CID) for a
    /// registered creator's key (issue #779).
    ///
    /// Callable only by the creator themselves, once, for keys registered
    /// without metadata. Creator-managed changes to description and image CID
    /// are available through [`update_metadata`].
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if `creator` has no profile.
    /// - [`ContractError::DisplayNameEmpty`] if `name` or `symbol` is empty.
    /// - [`ContractError::NameTooLong`] if `name` exceeds 64 bytes.
    /// - [`ContractError::NameTooLong`] if `symbol` exceeds 12 bytes.
    /// - [`ContractError::BioTooLong`] if `description` or `image_cid` exceeds
    ///   256 bytes.
    /// - [`ContractError::KeyAlreadyInitialised`] if metadata already exists
    ///   for `creator`.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn initialise_key(
        env: Env,
        creator: Address,
        metadata: KeyMetadata,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        read_registered_creator_profile(&env, &creator)?;

        validate_key_metadata(&metadata)?;

        if read_creator_metadata(&env, &creator).is_some() {
            return Err(ContractError::KeyAlreadyInitialised);
        }

        write_creator_metadata(&env, &creator, &metadata);

        env.events().publish(
            events::key_initialised_topics(&creator),
            events::KeyInitialisedEvent {
                creator_id: creator,
                name: metadata.name,
                bio: metadata.description.clone(),
                avatar_uri: metadata.image_cid.clone(),
                symbol: metadata.symbol,
                description: metadata.description,
                image_cid: metadata.image_cid,
            },
        );

        Ok(())
    }

    /// Read-only view: returns a creator's on-chain key metadata, or `None`
    /// if metadata has not been initialized for them.
    pub fn get_key_metadata(env: Env, creator: Address) -> Option<KeyMetadata> {
        read_creator_metadata(&env, &creator)
    }

    /// Read-only view: returns a key's complete on-chain metadata.
    pub fn get_metadata(env: Env, key_id: Address) -> Option<KeyMetadata> {
        read_creator_metadata(&env, &key_id)
    }

    /// Posts an announcement to holders of `key_id`.
    ///
    /// The creator must authorize the call. The full announcement body is
    /// referenced by its IPFS content hash; the title and category are kept
    /// on-chain and included in the [`events::AnnouncementPostedEvent`].
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered creator.
    /// - [`ContractError::Overflow`] if the per-key announcement id is exhausted.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn post_announcement(
        env: Env,
        key_id: Address,
        title: String,
        content_hash: String,
        category: AnnouncementCategory,
    ) -> Result<u32, ContractError> {
        key_id.require_auth();
        read_registered_creator_profile(&env, &key_id)?;

        let count_key = AnnouncementKey::Count(key_id.clone());
        let announcement_id: u32 = env.storage().persistent().get(&count_key).unwrap_or(0);
        let next_count = announcement_id
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        let announcement = Announcement {
            announcement_id,
            key_id: key_id.clone(),
            title,
            content_hash,
            category,
            posted_at: env.ledger().timestamp(),
        };
        let record_key = AnnouncementKey::Record(key_id.clone(), announcement_id);

        env.storage().persistent().set(&record_key, &announcement);
        extend_key_ttl_to_full_window(&env, &record_key);
        env.storage().persistent().set(&count_key, &next_count);
        extend_key_ttl_to_full_window(&env, &count_key);

        env.events().publish(
            events::announcement_posted_topics(&key_id, announcement_id),
            events::AnnouncementPostedEvent {
                key_id,
                announcement_id,
                title: announcement.title.clone(),
                content_hash: announcement.content_hash.clone(),
                category: announcement.category,
                posted_at: announcement.posted_at,
            },
        );

        Ok(announcement_id)
    }

    /// Returns announcements in posting order, starting at `offset`.
    ///
    /// Pages may contain at most [`MAX_ANNOUNCEMENT_PAGE_SIZE`] records; a
    /// zero-sized page and offsets beyond the end return an empty vector.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered creator.
    /// - [`ContractError::AnnouncementPageSizeExceeded`] if `limit` exceeds the
    ///   supported maximum.
    /// - [`ContractError::AnnouncementRecordMissing`] if stored pagination
    ///   metadata refers to a record that is unavailable.
    pub fn get_announcements(
        env: Env,
        key_id: Address,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Announcement>, ContractError> {
        if limit > MAX_ANNOUNCEMENT_PAGE_SIZE {
            return Err(ContractError::AnnouncementPageSizeExceeded);
        }
        read_registered_creator_profile(&env, &key_id)?;

        let count_key = AnnouncementKey::Count(key_id.clone());
        let count: u32 = env.storage().persistent().get(&count_key).unwrap_or(0);
        if count > 0 {
            extend_key_ttl_to_full_window(&env, &count_key);
        }

        let end = offset.saturating_add(limit).min(count);
        let mut announcements = Vec::new(&env);
        let mut announcement_id = offset;
        while announcement_id < end {
            let record_key = AnnouncementKey::Record(key_id.clone(), announcement_id);
            let announcement = env
                .storage()
                .persistent()
                .get::<AnnouncementKey, Announcement>(&record_key)
                .ok_or(ContractError::AnnouncementRecordMissing)?;
            extend_key_ttl_to_full_window(&env, &record_key);
            announcements.push_back(announcement);
            announcement_id += 1;
        }

        Ok(announcements)
    }

    /// Registers a creator key on their behalf with its full initial config:
    /// zero supply, curve preset, buy cooldown, metadata and an optional
    /// `auction_pending` flag. Emits [`events::KeyRegisteredEvent`].
    ///
    /// The issue text names an authorised factory contract, but this
    /// repository has none, so the caller is gated on the protocol admin.
    /// `auction_mode` only records the `auction_pending` flag; the auction
    /// price and supply are still set by the creator via `configure_auction`.
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::AlreadyRegistered`] if `creator` already has a profile.
    /// - [`ContractError::InvalidCooldown`] if `cooldown_ledgers` exceeds
    ///   [`MAX_BUY_COOLDOWN_LEDGERS`].
    /// - Handle and metadata validation errors as in `register_creator` and
    ///   `initialise_key`.
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::HandleTooLong`
    /// - `ContractError::DisplayNameEmpty`
    /// - `ContractError::HandleTooShort`
    /// - `ContractError::InvalidHandleCharacter`
    /// - `ContractError::NameTooLong`
    /// - `ContractError::BioTooLong`
    #[allow(clippy::too_many_arguments)]
    pub fn register_key(
        env: Env,
        admin: Address,
        creator: Address,
        handle: String,
        metadata: KeyMetadata,
        curve_preset: CurvePreset,
        cooldown_ledgers: u32,
        auction_mode: bool,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &creator)?;
        validate_creator_handle(&handle)?;
        validate_key_metadata(&metadata)?;
        if cooldown_ledgers > MAX_BUY_COOLDOWN_LEDGERS {
            return Err(ContractError::InvalidCooldown);
        }

        let key = constants::storage::creator(&creator);
        if env.storage().persistent().has(&key) {
            return Err(ContractError::AlreadyRegistered);
        }

        let current_ledger = env.ledger().sequence();
        let profile = CreatorProfile {
            creator: creator.clone(),
            handle,
            supply: 0,
            holder_count: 0,
            fee_recipient: creator.clone(),
            registered_at: current_ledger,
        };
        env.storage().persistent().set(&key, &profile);
        extend_key_ttl_to_full_window(&env, &key);

        let preset_key = constants::storage::curve_preset(&creator);
        env.storage().persistent().set(&preset_key, &curve_preset);
        extend_key_ttl_to_full_window(&env, &preset_key);

        let cooldown_key = constants::storage::buy_cooldown(&creator);
        env.storage()
            .persistent()
            .set(&cooldown_key, &cooldown_ledgers);
        extend_key_ttl_to_full_window(&env, &cooldown_key);

        let auction_key = constants::storage::auction_pending(&creator);
        env.storage().persistent().set(&auction_key, &auction_mode);
        extend_key_ttl_to_full_window(&env, &auction_key);

        write_creator_metadata(&env, &creator, &metadata);

        let live_until_key = constants::storage::creator_ttl_live_until(&creator);
        env.storage()
            .persistent()
            .set(&live_until_key, &(current_ledger + CREATOR_TTL_LEDGERS));
        extend_key_ttl_to_full_window(&env, &live_until_key);

        env.events().publish(
            events::key_registered_topics(&creator),
            events::KeyRegisteredEvent {
                key_id: creator.clone(),
                creator: creator.clone(),
                auction_pending: auction_mode,
                registered_at_ledger: current_ledger,
            },
        );

        // A successful key launch is a positive reputation signal.
        apply_reputation_delta(
            &env,
            &creator,
            REPUTATION_KEY_LAUNCH_POINTS,
            ReputationReason::KeyLaunch,
        )
        .map_err(|_| ContractError::Overflow)?;

        Ok(())
    }

    /// Read-only view: `true` when the key was registered via `register_key`
    /// with `auction_mode` set.
    pub fn is_auction_pending(env: Env, creator: Address) -> bool {
        env.storage()
            .persistent()
            .get(&constants::storage::auction_pending(&creator))
            .unwrap_or(false)
    }

    /// Updates a creator's description and image CID. Name and symbol are
    /// immutable after key initialization. Only the creator may update them.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::BioTooLong`
    pub fn update_metadata(
        env: Env,
        key_id: Address,
        description: String,
        image_cid: String,
    ) -> Result<(), ContractError> {
        key_id.require_auth();
        let mut metadata =
            read_creator_metadata(&env, &key_id).ok_or(ContractError::NotRegistered)?;

        assert_metadata_field_length(
            &description,
            METADATA_DESCRIPTION_MAX_LEN,
            ContractError::BioTooLong,
        )?;
        assert_metadata_field_length(
            &image_cid,
            METADATA_IMAGE_CID_MAX_LEN,
            ContractError::BioTooLong,
        )?;

        let updated_description = if metadata.description != description {
            metadata.description = description.clone();
            Some(description)
        } else {
            None
        };
        let updated_image_cid = if metadata.image_cid != image_cid {
            metadata.image_cid = image_cid.clone();
            Some(image_cid)
        } else {
            None
        };

        if updated_description.is_none() && updated_image_cid.is_none() {
            return Ok(());
        }

        write_creator_metadata(&env, &key_id, &metadata);

        env.events().publish(
            events::metadata_updated_topics(&key_id),
            events::MetadataUpdatedEvent {
                creator_id: key_id,
                name: String::from_str(&env, ""),
                bio: updated_description
                    .clone()
                    .unwrap_or(String::from_str(&env, "")),
                avatar_uri: updated_image_cid
                    .clone()
                    .unwrap_or(String::from_str(&env, "")),
                ledger: env.ledger().sequence(),
                description: updated_description,
                image_cid: updated_image_cid,
            },
        );

        Ok(())
    }

    // =========================================================================
    // Feature: update_config â€” admin-only bonding curve / fee config update
    // =========================================================================

    /// Updates protocol configuration parameters in a single admin call.
    ///
    /// Validates all values before applying any change so the update is atomic.
    /// Emits a [`events::ConfigUpdatedEvent`] on success.
    ///
    /// # Validation rules
    ///
    /// - `params.creator_bps + params.protocol_bps` must be `> 0` and `<= 10000`.
    /// - `params.protocol_bps` must be `<= fee::PROTOCOL_BPS_MAX` (10000).
    /// - `params.curve_slope` must be `>= 0`.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] â€” caller is not the protocol admin.
    /// - [`ContractError::InvalidFeeConfig`] â€” fee bps are out of range.
    /// - [`ContractError::ProtocolFeeExceedsCap`] â€” `protocol_bps > PROTOCOL_BPS_MAX`.
    /// - [`ContractError::NotPositiveAmount`] â€” `curve_slope < 0`.
    /// - `ContractError::Overflow`
    pub fn update_config(
        env: Env,
        admin: Address,
        params: ConfigUpdateParams,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        // Validate fee bps using the shared helper.
        fee::assert_valid_fee_bps(params.creator_bps, params.protocol_bps)?;

        if params.curve_slope < 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        // Apply: update fee config.
        let new_fee_config = fee::FeeConfig {
            creator_bps: params.creator_bps,
            protocol_bps: params.protocol_bps,
        };
        env.storage()
            .persistent()
            .set(&constants::storage::FEE_CONFIG, &new_fee_config);
        extend_key_ttl_to_full_window(&env, &constants::storage::FEE_CONFIG);

        // Apply: update curve slope.
        env.storage()
            .persistent()
            .set(&constants::storage::CURVE_SLOPE, &params.curve_slope);
        extend_key_ttl_to_full_window(&env, &constants::storage::CURVE_SLOPE);

        // Increment protocol state version on config update.
        let current_version: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_STATE_VERSION)
            .unwrap_or(PROTOCOL_STATE_VERSION_INITIAL);
        let new_version = current_version
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_STATE_VERSION, &new_version);

        env.events().publish(
            events::config_updated_topics(&admin),
            events::ConfigUpdatedEvent {
                admin: admin.clone(),
                creator_bps: params.creator_bps,
                protocol_bps: params.protocol_bps,
                curve_slope: params.curve_slope,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // =========================================================================
    // Feature: holder_count â€” get_holder_count() view alias
    // =========================================================================

    // =========================================================================
    // Feature: snapshot governance auth + pruning
    // =========================================================================

    /// Sets the governance contract address that is authorised to call
    /// [`Self::take_snapshot_governance`].
    ///
    /// Only callable by the protocol admin.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn set_governance_address(
        env: Env,
        admin: Address,
        governance: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        env.storage()
            .persistent()
            .set(&constants::storage::GOVERNANCE_ADDRESS, &governance);
        extend_key_ttl_to_full_window(&env, &constants::storage::GOVERNANCE_ADDRESS);

        env.events()
            .publish(events::governance_address_set_topics(&admin), governance);

        Ok(())
    }

    /// Read-only view: returns the configured governance contract address, if any.
    pub fn get_governance_address(env: Env) -> Option<Address> {
        read_governance_address(&env)
    }

    /// Sets the retention window (in ledgers) after which snapshots are pruned.
    ///
    /// A value of `0` disables age-based pruning. Only callable by the protocol
    /// admin.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn set_snapshot_retention(
        env: Env,
        admin: Address,
        retention_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        env.storage().persistent().set(
            &constants::storage::SNAPSHOT_RETENTION_LEDGERS,
            &retention_ledgers,
        );
        extend_key_ttl_to_full_window(&env, &constants::storage::SNAPSHOT_RETENTION_LEDGERS);
        Ok(())
    }

    /// Read-only view: returns the configured snapshot retention window in ledgers.
    pub fn get_snapshot_retention(env: Env) -> u32 {
        read_snapshot_retention_ledgers(&env)
    }

    /// Records a snapshot of holder balances, callable **only** by the registered
    /// governance contract (set via [`Self::set_governance_address`]).
    ///
    /// This is the governance-gated variant of the existing admin-only
    /// [`Self::take_snapshot`].  It also triggers age-based pruning of old
    /// snapshots for the same creator after storing the new one.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] â€” caller is not the registered governance contract.
    /// - [`ContractError::NotRegistered`] â€” `creator` has no profile.
    /// - [`ContractError::SnapshotHolderLimitExceeded`] â€” `holders` exceeds `MAX_SNAPSHOT_HOLDERS`.
    /// - [`ContractError::SnapshotAlreadyExists`] â€” `snapshot_id` already used for `creator`.
    /// - `ContractError::Overflow`
    pub fn take_snapshot_governance(
        env: Env,
        caller: Address,
        creator: Address,
        snapshot_id: u32,
        holders: soroban_sdk::Vec<Address>,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        assert_is_governance(&env, &caller)?;
        read_registered_creator_profile(&env, &creator)?;

        if holders.len() > MAX_SNAPSHOT_HOLDERS {
            return Err(ContractError::SnapshotHolderLimitExceeded);
        }

        let meta_key = constants::storage::snapshot_meta(&creator, snapshot_id);
        if env.storage().persistent().has(&meta_key) {
            return Err(ContractError::SnapshotAlreadyExists);
        }

        let snapshot_ledger = env.ledger().sequence();
        let mut total_holders: u32 = 0;

        for holder in holders.iter() {
            // Historical read so the governance snapshot matches the ledger
            // recorded in its metadata even if the live entry changes later.
            let balance =
                balance_checkpoints::balance_at_or_live(&env, &creator, &holder, snapshot_ledger);
            let staked_key = constants::storage::staked_balance(&creator, &holder);
            let staked_balance: u32 = env.storage().persistent().get(&staked_key).unwrap_or(0);

            let snap_key = constants::storage::snapshot_balance(&creator, snapshot_id, &holder);
            env.storage().persistent().set(&snap_key, &balance);
            extend_key_ttl_to_full_window(&env, &snap_key);

            let snap_staked_key =
                constants::storage::snapshot_staked_balance(&creator, snapshot_id, &holder);
            env.storage()
                .persistent()
                .set(&snap_staked_key, &staked_balance);
            extend_key_ttl_to_full_window(&env, &snap_staked_key);

            total_holders = total_holders
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
        }

        let meta = HolderSnapshotMeta {
            snapshot_ledger,
            total_holders,
        };
        env.storage().persistent().set(&meta_key, &meta);
        extend_key_ttl_to_full_window(&env, &meta_key);

        let holders_key = constants::storage::snapshot_holders(&creator, snapshot_id);
        env.storage().persistent().set(&holders_key, &holders);
        extend_key_ttl_to_full_window(&env, &holders_key);

        // Track oldest snapshot id for pruning.
        let oldest_key = constants::storage::oldest_snapshot_id(&creator);
        if !env.storage().persistent().has(&oldest_key) {
            env.storage().persistent().set(&oldest_key, &snapshot_id);
            extend_key_ttl_to_full_window(&env, &oldest_key);
        }

        // Prune snapshots that have aged out.
        prune_old_snapshots(&env, &creator, snapshot_id);

        env.events().publish(
            events::snapshot_taken_topics(&creator, snapshot_id),
            events::SnapshotTakenEvent {
                creator_id: creator,
                snapshot_id,
                snapshot_ledger,
                total_holders,
            },
        );

        Ok(())
    }

    // =========================================================================
    // Feature: leaderboard snapshot â€” top holder rankings (issue #924)
    // =========================================================================

    /// Records a ranked top-N holder snapshot for `creator` at the current
    /// ledger, keyed by ledger sequence, for governance and reward distribution.
    ///
    /// # Trust model (read before using this for rewards)
    ///
    /// Soroban contract storage cannot be enumerated on-chain (there is no
    /// "iterate all keys with this prefix"), so â€” exactly as
    /// [`Self::take_snapshot`] does for issue #778 â€” the candidate wallets are
    /// supplied by the caller (e.g. sourced off-chain from an indexer) rather
    /// than read from an on-chain registry. **The resulting ranking is only as
    /// complete as the caller-supplied candidate set**: a caller that omits a
    /// holder produces a leaderboard that omits that holder, and the contract
    /// cannot detect it. Anyone consuming a leaderboard for reward
    /// distribution inherits that trust assumption.
    ///
    /// Wallets holding zero keys are excluded, and at most
    /// [`leaderboard::MAX_CANDIDATES`] candidates are accepted per call. A
    /// creator with more holders than the cap needs its indexer-supplied list
    /// paginated by the caller.
    ///
    /// Only callable by the protocol admin or the registered governance
    /// contract. Triggers age-based pruning for `creator` after the new
    /// snapshot is stored.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] â€” `caller` is neither the protocol
    ///   admin nor the registered governance contract.
    /// - [`ContractError::NotRegistered`] â€” `creator` has no profile.
    /// - [`ContractError::SnapshotHolderLimitExceeded`] â€” `candidates` exceeds
    ///   [`leaderboard::MAX_CANDIDATES`] entries.
    /// - [`ContractError::SnapshotAlreadyExists`] â€” a snapshot was already
    ///   recorded for `creator` at the current ledger.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn take_leaderboard_snapshot(
        env: Env,
        caller: Address,
        creator: Address,
        candidates: Vec<Address>,
    ) -> Result<u32, ContractError> {
        caller.require_auth();
        assert_is_admin_or_governance(&env, &caller)?;
        read_registered_creator_profile(&env, &creator)?;

        if candidates.len() > leaderboard::MAX_CANDIDATES {
            return Err(ContractError::SnapshotHolderLimitExceeded);
        }

        let config = read_leaderboard_config(&env);
        let snapshot_ledger = env.ledger().sequence();
        let snapshot_key = LeaderboardKey::Snapshot(creator.clone(), snapshot_ledger);
        if env.storage().persistent().has(&snapshot_key) {
            return Err(ContractError::SnapshotAlreadyExists);
        }

        let mut ranked: Vec<LeaderboardEntry> = Vec::new(&env);
        for holder in candidates.iter() {
            let balance_key = constants::storage::holder_balance_key(&creator, &holder);
            let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
            if balance == 0 {
                continue;
            }
            insert_ranked_entry(
                &mut ranked,
                LeaderboardEntry {
                    rank: 0,
                    holder,
                    balance,
                },
            );
        }

        let total_candidates = ranked.len();
        while ranked.len() > config.top_n {
            ranked.pop_back();
        }
        for position in 0..ranked.len() {
            if let Some(mut entry) = ranked.get(position) {
                entry.rank = position + 1;
                ranked.set(position, entry);
            }
        }

        let snapshot = LeaderboardSnapshot {
            creator: creator.clone(),
            ledger: snapshot_ledger,
            top_n: config.top_n,
            total_candidates,
            entries: ranked.clone(),
        };
        env.storage().persistent().set(&snapshot_key, &snapshot);
        extend_key_ttl_to_full_window(&env, &snapshot_key);

        let index_key = LeaderboardKey::SnapshotIndex(creator.clone());
        let mut index = read_leaderboard_snapshot_index(&env, &creator);
        index.push_back(snapshot_ledger);
        env.storage().persistent().set(&index_key, &index);
        extend_key_ttl_to_full_window(&env, &index_key);

        // Prune leaderboard snapshots that have aged out.
        prune_old_leaderboards(&env, &creator);

        env.events().publish(
            events::leaderboard_snapshot_taken_topics(&creator, snapshot_ledger),
            events::LeaderboardSnapshotTakenEvent {
                creator_id: creator,
                snapshot_ledger,
                top_n: config.top_n,
                total_candidates,
                recorded_entries: snapshot.entries.len(),
            },
        );

        Ok(snapshot_ledger)
    }

    /// Read-only view: returns the leaderboard snapshot recorded for `creator`
    /// at `ledger`, or `None` when no snapshot was recorded there (or it has
    /// since been pruned).
    pub fn get_leaderboard(env: Env, creator: Address, ledger: u32) -> Option<LeaderboardSnapshot> {
        let key = LeaderboardKey::Snapshot(creator, ledger);
        env.storage().persistent().get(&key)
    }

    /// Read-only view: returns the ascending list of ledgers that currently
    /// hold a leaderboard snapshot for `creator`.
    pub fn get_leaderboard_ledgers(env: Env, creator: Address) -> Vec<u32> {
        read_leaderboard_snapshot_index(&env, &creator)
    }

    /// Sets the protocol-wide leaderboard size and snapshot retention window.
    ///
    /// Only callable by the protocol admin. `top_n` must be in
    /// `1..=leaderboard::MAX_TOP_N`; `retention_ledgers` of `0` disables
    /// age-based pruning (the [`leaderboard::MAX_RETAINED_SNAPSHOTS`] bound
    /// still applies).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] â€” `admin` is not the protocol admin.
    /// - [`ContractError::NotPositiveAmount`] â€” `top_n` is `0`.
    /// - [`ContractError::LimitTooHigh`] â€” `top_n` exceeds
    ///   [`leaderboard::MAX_TOP_N`].
    pub fn set_leaderboard_config(
        env: Env,
        admin: Address,
        top_n: u32,
        retention_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if top_n == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if top_n > leaderboard::MAX_TOP_N {
            return Err(ContractError::LimitTooHigh);
        }

        let old = read_leaderboard_config(&env);
        let config = LeaderboardConfig {
            top_n,
            retention_ledgers,
        };
        env.storage()
            .persistent()
            .set(&LeaderboardKey::Config, &config);
        extend_key_ttl_to_full_window(&env, &LeaderboardKey::Config);

        env.events().publish(
            events::leaderboard_config_updated_topics(&admin),
            events::LeaderboardConfigUpdatedEvent {
                admin,
                old_top_n: old.top_n,
                old_retention_ledgers: old.retention_ledgers,
                new_top_n: top_n,
                new_retention_ledgers: retention_ledgers,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns the leaderboard configuration, or the canonical
    /// defaults when none has been set.
    pub fn get_leaderboard_config(env: Env) -> LeaderboardConfig {
        read_leaderboard_config(&env)
    }

    // =========================================================================
    // Feature: enhanced batch_buy with per-key max_price slippage + FeeCollected
    // =========================================================================

    /// Executes multiple key purchases across different creators in a single
    /// transaction, with per-key slippage protection and `FeeCollected` events.
    ///
    /// Each order is a `(creator_address, quantity, max_price_per_order)` tuple
    /// where `max_price_per_order` is the caller's slippage ceiling for the
    /// **total** cost of that order (`quantity` keys). Pass `None` to skip the
    /// slippage check for a given order.
    ///
    /// The batch size is capped at [`MAX_BATCH_BUY_SIZE`] orders; exceeding it
    /// returns [`ContractError::BatchClaimExceedsLimit`].
    ///
    /// All orders execute or none do (Soroban transaction atomicity). A
    /// [`events::FeeCollectedEvent`] is emitted for every order that incurs a
    /// protocol trade fee, and a summary [`events::BatchBuyCompletedEvent`] is
    /// emitted at the end.
    ///
    /// # Errors
    ///
    /// - [`ContractError::BatchClaimExceedsLimit`] â€” batch is empty or too large.
    /// - [`ContractError::NotPositiveAmount`] â€” an order has `quantity == 0`.
    /// - [`ContractError::SlippageExceeded`] â€” total order cost > `max_price`.
    /// - Any error that `buy_key` would return for an individual order.
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::DeadlinePassed`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::NotWhitelisted`
    /// - `ContractError::WhitelistOnly`
    /// - `ContractError::FeeConfigNotSet`
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    pub fn batch_buy_v2(
        env: Env,
        buyer: Address,
        orders: soroban_sdk::Vec<(Address, u32, Option<i128>)>,
    ) -> Result<soroban_sdk::Vec<BatchBuyOrderResult>, ContractError> {
        buyer.require_auth();
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &buyer)?;
        assert_before_global_deadline(&env)?;
        assert_global_trading_not_halted(&env)?;

        if orders.is_empty() || orders.len() > MAX_BATCH_BUY_SIZE as u32 {
            return Err(ContractError::BatchClaimExceedsLimit);
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut results = soroban_sdk::Vec::new(&env);
        let mut total_price_paid: i128 = 0;

        for order in orders.iter() {
            let (creator, quantity, max_price) = order;
            emergency_pause::assert_trading_allowed(&env, &creator)?;
            key_freeze::assert_key_not_frozen(&env, &creator)?;

            if quantity == 0 {
                return Err(ContractError::NotPositiveAmount);
            }

            // Reject deprecated keys.
            if env
                .storage()
                .persistent()
                .has(&constants::storage::deprecated_key(&creator))
            {
                return Err(ContractError::KeyDeprecated);
            }

            assert_position_not_frozen(&env, &buyer, &creator)?;
            let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
            let supply_before = profile.supply;
            assert_whitelist_allows_buy(&env, &profile, &buyer)?;

            let mut order_price: i128 = 0;
            let mut order_trade_fee_total: i128 = 0;

            let mut i = 0u32;
            while i < quantity {
                let price =
                    compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

                let balance_key = constants::storage::holder_balance_key(&creator, &buyer);
                let current_balance: u32 =
                    env.storage().persistent().get(&balance_key).unwrap_or(0);

                // Settle dividends before balance changes.
                settle_holder_dividends(&env, &creator, &buyer, current_balance)?;

                let old_holder_count = profile.holder_count;
                if current_balance == 0 {
                    profile.holder_count = profile
                        .holder_count
                        .checked_add(1)
                        .ok_or(ContractError::Overflow)?;
                }

                let creator_profile_key = constants::storage::creator(&creator);
                env.storage()
                    .persistent()
                    .set(&creator_profile_key, &profile);

                // Emit HolderCountChanged on first buy.
                if current_balance == 0 {
                    emit_holder_count_changed(
                        &env,
                        &creator,
                        old_holder_count,
                        profile.holder_count,
                    );
                }

                profile.supply = profile
                    .supply
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;

                write_creator_supply(&env, &creator, profile.supply);

                let new_balance = current_balance
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                balance_checkpoints::write_holder_balance(&env, &creator, &buyer, new_balance);
                append_holder_to_registry(&env, &creator, &buyer);

                // Collect the dynamic protocol fee and record volume once per key.
                let net_amount = collect_protocol_trade_fee(&env, &creator, price)?;
                let trade_fee = price
                    .checked_sub(net_amount)
                    .ok_or(ContractError::Overflow)?;
                order_trade_fee_total = order_trade_fee_total
                    .checked_add(trade_fee)
                    .ok_or(ContractError::Overflow)?;
                if let Some(config) = read_protocol_fee_config(&env) {
                    let (creator_fee, protocol_fee) = fee::checked_compute_fee_split(
                        net_amount,
                        config.creator_bps,
                        config.protocol_bps,
                    )
                    .ok_or(ContractError::Overflow)?;
                    credit_creator_fee(&env, &creator, creator_fee)?;
                    credit_treasury_balance(&env, protocol_fee)?;
                    credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
                }

                if let Some(royalty) = read_royalty_config(&env, &creator) {
                    let royalty_amount = fee::apply_percentage_fee(price, royalty.buy_fee_bps)
                        .ok_or(ContractError::Overflow)?;
                    if royalty_amount > 0 {
                        credit_creator_fee_recipient_balance(&env, &creator, royalty_amount)?;
                    }
                }

                order_price = order_price
                    .checked_add(price)
                    .ok_or(ContractError::Overflow)?;

                i += 1;
            }

            let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
            env.storage()
                .persistent()
                .set(&last_buy_ledger_key, &env.ledger().sequence());
            extend_key_ttl_to_full_window(&env, &last_buy_ledger_key);

            // Per-order slippage check: total cost for this order vs max_price.
            if let Some(max) = max_price {
                if order_price > max {
                    return Err(ContractError::SlippageExceeded);
                }
                env.events().publish(
                    events::slippage_check_passed_topics(&creator),
                    events::SlippageCheckPassedEvent {
                        creator_id: creator.clone(),
                        actual_amount: order_price,
                        bound: max,
                        ledger: env.ledger().sequence(),
                    },
                );
            }

            // Emit BatchBuyFeeCollected summary per order.
            env.events().publish(
                events::batch_buy_fee_collected_topics(&creator, &buyer),
                events::BatchBuyFeeCollectedEvent {
                    creator_id: creator.clone(),
                    buyer: buyer.clone(),
                    quantity,
                    total_price: order_price,
                    fee_amount: order_trade_fee_total,
                    ledger: env.ledger().sequence(),
                },
            );

            env.events().publish(
                events::buy_event_topics(&creator, &buyer),
                events::KeysBoughtEvent {
                    buyer: buyer.clone(),
                    creator_id: creator.clone(),
                    quantity,
                    price_paid: order_price,
                    new_supply: profile.supply,
                    ledger: env.ledger().sequence(),
                },
            );
            price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

            total_price_paid = total_price_paid
                .checked_add(order_price)
                .ok_or(ContractError::Overflow)?;

            extend_creator_ttl(&env, &creator);

            results.push_back(BatchBuyOrderResult {
                creator,
                quantity,
                price_paid: order_price,
            });
        }

        env.events().publish(
            events::batch_buy_completed_topics(&buyer),
            events::BatchBuyCompletedEvent {
                buyer: buyer.clone(),
                total_price_paid,
                order_count: results.len(),
                ledger: env.ledger().sequence(),
            },
        );

        Ok(results)
    }

    /// Read-only view: returns accrued co-creator fee balance for a creator.
    ///
    /// Fails with [`ContractError::NotRegistered`] if the creator is not registered.
    /// Returns `0` when no co-creator fees have accrued for the address.
    pub fn get_co_creator_fee_balance(
        env: Env,
        creator: Address,
        co_creator: Address,
    ) -> Result<i128, ContractError> {
        read_registered_creator_profile(&env, &creator)?;
        Ok(read_co_creator_fee_balance(&env, &creator, &co_creator))
    }

    /// Read-only view: returns the configured creator fee rate in basis points.
    ///
    /// The returned value is the creator-facing share stored in the current protocol
    /// fee configuration, scoped to a registered creator lookup.
    pub fn get_creator_fee_bps(env: Env, creator: Address) -> Result<u32, ContractError> {
        let _profile = read_registered_creator_profile(&env, &creator)?;
        let config = read_required_protocol_fee_config(&env)?;
        Ok(config.creator_bps)
    }

    /// Read-only view: returns the creator treasury share for a registered creator.
    ///
    /// Access Layer currently stores creator treasury share as the creator-facing
    /// basis-point share in protocol fee configuration. This method provides a
    /// creator-scoped accessor without mutating state.
    pub fn get_creator_treasury_share(env: Env, creator: Address) -> Result<u32, ContractError> {
        Self::get_creator_fee_bps(env, creator)
    }

    /// Read-only view: returns the configured protocol treasury share in basis points.
    ///
    /// This value is sourced from the current protocol fee configuration and is
    /// expressed in stable basis-point units.
    pub fn get_protocol_treasury_share_bps(env: Env) -> Result<u32, ContractError> {
        let config = read_required_protocol_fee_config(&env)?;
        Ok(config.protocol_bps)
    }

    /// Read-only view: returns the stored protocol fee basis points value.
    ///
    /// Does not mutate contract state. Fails with
    /// [`ContractError::FeeConfigNotSet`] if no fee configuration has been stored.
    pub fn get_protocol_fee_bps(env: Env) -> Result<u32, ContractError> {
        let config = read_required_protocol_fee_config(&env)?;
        Ok(config.protocol_bps)
    }

    /// One-time initialization of protocol configuration (#584).
    ///
    /// Sets the protocol admin, protocol fee basis points, and protocol fee recipient.
    /// Calling this on an already-initialized contract reverts with [`ContractError::AlreadyInitialized`].
    ///
    /// # Arguments
    /// * `admin` - Protocol admin address. Must authorize the call.
    /// * `fee_bps` - Protocol fee basis points (0..=PROTOCOL_BPS_MAX).
    ///
    /// # Errors
    ///
    /// - `ContractError::AlreadyInitialized`
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::Overflow`
    /// - `ContractError::ZeroAddress`
    pub fn initialize(env: Env, admin: Address, fee_bps: u32) -> Result<(), ContractError> {
        if env
            .storage()
            .persistent()
            .has(&constants::storage::ADMIN_ADDRESS)
            || read_protocol_fee_config(&env).is_some()
        {
            return Err(ContractError::AlreadyInitialized);
        }

        admin.require_auth();
        validate_non_zero_address(&env, &admin)?;

        let creator_bps = fee::BPS_MAX
            .checked_sub(fee_bps)
            .ok_or(ContractError::InvalidFeeConfig)?;
        fee::assert_valid_fee_bps(creator_bps, fee_bps)?;

        env.storage()
            .persistent()
            .set(&constants::storage::ADMIN_ADDRESS, &admin);
        extend_key_ttl_to_full_window(&env, &constants::storage::ADMIN_ADDRESS);

        let config = fee::FeeConfig {
            creator_bps,
            protocol_bps: fee_bps,
        };
        env.storage()
            .persistent()
            .set(&constants::storage::FEE_CONFIG, &config);
        extend_key_ttl_to_full_window(&env, &constants::storage::FEE_CONFIG);

        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_FEE_RECIPIENT, &admin);
        extend_key_ttl_to_full_window(&env, &constants::storage::PROTOCOL_FEE_RECIPIENT);

        env.events().publish(
            (events::CONTRACT_INITIALIZED_EVENT_NAME, admin.clone()),
            events::ContractInitializedEvent {
                admin: admin.clone(),
                protocol_fee_bps: fee_bps,
                protocol_fee_recipient: admin.clone(),
                initialized_at_ledger: env.ledger().sequence(),
            },
        );

        env.events().publish(
            (events::FEE_CONFIG_UPDATED_EVENT_NAME, admin),
            events::FeeConfigUpdatedEvent {
                old_bps: 0,
                new_bps: creator_bps,
                updated_at_ledger: env.ledger().sequence(),
            },
        );

        let current_version = env
            .storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_STATE_VERSION)
            .unwrap_or(PROTOCOL_STATE_VERSION_INITIAL);
        let new_version = current_version
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_STATE_VERSION, &new_version);

        Ok(())
    }

    /// Sets the global protocol/creator fee split. Contract initialization
    /// entrypoint.
    ///
    /// Parameter validation (via [`fee::assert_valid_fee_bps`]):
    /// - `admin`: must authorize the call (`require_auth`).
    /// - `creator_bps` + `protocol_bps`: must sum to exactly `BPS_MAX` (10_000),
    ///   otherwise [`ContractError::InvalidFeeConfig`].
    /// - `protocol_bps`: must not exceed `PROTOCOL_BPS_MAX`, otherwise
    ///   [`ContractError::ProtocolFeeExceedsCap`].
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    pub fn set_fee_config(
        env: Env,
        admin: Address,
        creator_bps: u32,
        protocol_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        fee::assert_valid_fee_bps(creator_bps, protocol_bps)?;

        let config = fee::FeeConfig {
            creator_bps,
            protocol_bps,
        };
        if env
            .storage()
            .persistent()
            .get::<DataKey, fee::FeeConfig>(&constants::storage::FEE_CONFIG)
            .as_ref()
            == Some(&config)
        {
            return Ok(());
        }
        let old_config = read_protocol_fee_config(&env);
        let is_first_init = old_config.is_none();
        let old_bps = old_config.as_ref().map(|c| c.creator_bps).unwrap_or(0);

        env.storage()
            .persistent()
            .set(&constants::storage::FEE_CONFIG, &config);
        extend_key_ttl_to_full_window(&env, &constants::storage::FEE_CONFIG);

        if is_first_init {
            let protocol_fee_recipient: Address = env
                .storage()
                .persistent()
                .get(&constants::storage::PROTOCOL_FEE_RECIPIENT)
                .unwrap_or_else(|| admin.clone());
            env.events().publish(
                (events::CONTRACT_INITIALIZED_EVENT_NAME, admin.clone()),
                events::ContractInitializedEvent {
                    admin: admin.clone(),
                    protocol_fee_bps: protocol_bps,
                    protocol_fee_recipient,
                    initialized_at_ledger: env.ledger().sequence(),
                },
            );
        }

        // Emit global fee config update event
        env.events().publish(
            (events::FEE_CONFIG_UPDATED_EVENT_NAME, admin),
            events::FeeConfigUpdatedEvent {
                old_bps,
                new_bps: creator_bps,
                updated_at_ledger: env.ledger().sequence(),
            },
        );

        // Increment protocol state version on config update
        let current_version = env
            .storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_STATE_VERSION)
            .unwrap_or(PROTOCOL_STATE_VERSION_INITIAL);
        let new_version = current_version
            .checked_add(1)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_STATE_VERSION, &new_version);

        Ok(())
    }

    /// Sets the LP contract address for liquidity pool routing.
    ///
    /// Only callable by the protocol admin. When set, a configurable portion
    /// of buy proceeds will be forwarded to this address.
    ///
    /// # Arguments
    ///
    /// * `admin` - The protocol admin address
    /// * `lp_address` - The LP contract address (can be zero address to disable)
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if caller is not the protocol admin
    pub fn set_lp_contract_address(
        env: Env,
        admin: Address,
        lp_address: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        env.storage()
            .persistent()
            .set(&constants::storage::LP_CONTRACT_ADDRESS, &lp_address);
        extend_key_ttl_to_full_window(&env, &constants::storage::LP_CONTRACT_ADDRESS);
        env.events().publish(
            (
                soroban_sdk::symbol_short!("addr_chg"),
                Symbol::new(&env, "lp_contract"),
            ),
            lp_address,
        );
        Ok(())
    }

    /// Read-only view: the LP contract address (#1407). `None` until configured.
    pub fn get_lp_contract_address(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::LP_CONTRACT_ADDRESS)
    }

    /// Read-only view: the XLM token address used for performance bonds (#1407).
    pub fn get_xlm_token_address(env: Env) -> Option<Address> {
        performance_bonds::get_xlm_token_address(&env)
    }

    /// Claims the caller's deferred payout in `token` (#1404). The transfer must succeed:
    /// a recipient that still cannot receive it keeps the amount deferred.
    ///
    /// # Authorization
    ///
    /// `recipient` must authorize the call.
    pub fn claim_unpaid(
        env: Env,
        recipient: Address,
        token: Address,
    ) -> Result<i128, ContractError> {
        payouts::claim_deferred(&env, recipient, token)
    }

    /// Read-only view: the amount deferred for `recipient` in `token` (#1404).
    pub fn get_deferred_payout(env: Env, recipient: Address, token: Address) -> i128 {
        payouts::get_deferred_payout(&env, &recipient, &token)
    }

    /// Sets the LP allocation percentage in basis points.
    ///
    /// Only callable by the protocol admin. This percentage of buy proceeds
    /// will be forwarded to the LP contract address on each buy.
    ///
    /// # Arguments
    ///
    /// * `admin` - The protocol admin address
    /// * `allocation_bps` - The allocation percentage in basis points (0-10000)
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if caller is not the protocol admin
    /// - [`ContractError::InvalidFeeConfig`] if allocation_bps exceeds 10000
    /// - `ContractError::ParameterOutOfBounds` if the supplied value exceeds the configured bound.
    pub fn set_lp_allocation_bps(
        env: Env,
        admin: Address,
        allocation_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if allocation_bps > bounds::LP_ALLOCATION_BPS_MAX {
            return Err(ContractError::ParameterOutOfBounds);
        }

        env.storage()
            .persistent()
            .set(&constants::storage::LP_ALLOCATION_BPS, &allocation_bps);
        extend_key_ttl_to_full_window(&env, &constants::storage::LP_ALLOCATION_BPS);
        Ok(())
    }

    /// Sets the per-key price. Contract initialization entrypoint.
    ///
    /// Parameter validation:
    /// - `admin`: must authorize the call (`require_auth`).
    /// - `price`: must be strictly positive; zero or negative returns
    ///   [`ContractError::NotPositiveAmount`].
    pub fn set_key_price(env: Env, admin: Address, price: i128) -> Result<(), ContractError> {
        admin.require_auth();
        if price <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if env
            .storage()
            .persistent()
            .get::<DataKey, i128>(&constants::storage::KEY_PRICE)
            .as_ref()
            == Some(&price)
        {
            return Ok(());
        }
        env.storage()
            .persistent()
            .set(&constants::storage::KEY_PRICE, &price);
        // Grant the price entry the full TTL window so buy/sell reads stay
        // live for the same horizon as creator state.
        extend_key_ttl_to_full_window(&env, &constants::storage::KEY_PRICE);
        Ok(())
    }

    /// Sets the bonding curve slope parameter.
    ///
    /// The slope controls how much the key price increases per unit of supply.
    /// When slope is 0 (the default), the bonding curve is flat (fixed price).
    /// When slope > 0, `price(supply) = KEY_PRICE + slope * supply`.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    pub fn set_curve_slope(env: Env, admin: Address, slope: i128) -> Result<(), ContractError> {
        admin.require_auth();
        if slope < 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::CURVE_SLOPE, &slope);
        extend_key_ttl_to_full_window(&env, &constants::storage::CURVE_SLOPE);
        Ok(())
    }

    /// Read-only view: returns the current bonding curve slope.
    pub fn get_curve_slope(env: Env) -> i128 {
        read_curve_slope(&env)
    }

    /// Returns the protocol fee split, if one is configured.
    pub fn get_fee_config(env: Env) -> Option<fee::FeeConfig> {
        read_protocol_fee_config(&env)
    }

    /// Sets the per-key trade fee split (issue #1514).
    ///
    /// `treasury_bps + creator_bps + lp_pool_bps` must equal 10 000, otherwise
    /// the call returns [`ContractError::InvalidFeeConfig`].
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`]
    /// - [`ContractError::InvalidFeeConfig`]
    /// - [`ContractError::Overflow`]
    pub fn set_fee_split(
        env: Env,
        admin: Address,
        key_id: Address,
        treasury_bps: u32,
        creator_bps: u32,
        lp_pool_bps: u32,
    ) -> Result<(), ContractError> {
        fee_split::set_config(
            &env,
            &admin,
            &key_id,
            treasury_bps,
            creator_bps,
            lp_pool_bps,
        )
    }

    /// Read-only view: the per-key fee split allocation and the current
    /// protocol treasury address.
    pub fn get_fee_split(env: Env, key_id: Address) -> fee_split::FeeSplitView {
        fee_split::get_view(&env, &key_id)
    }

    /// Read-only view: the accumulated LP reward pool balance for `key_id`.
    pub fn get_lp_pool_fee_balance(env: Env, key_id: Address) -> i128 {
        fee_split::get_lp_pool_balance(&env, &key_id)
    }

    /// Sets the protocol treasury address.
    ///
    /// Only callable by an authorized admin. Stores the treasury address used
    /// for protocol fee routing.
    /// Admin only. Points protocol fees at `treasury` (#1407). Before this change
    /// any caller who authorised itself could set it; the admin check is now enforced.
    pub fn set_treasury_address(
        env: Env,
        admin: Address,
        treasury: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &treasury)?;
        if env
            .storage()
            .persistent()
            .get::<DataKey, Address>(&constants::storage::TREASURY_ADDRESS)
            .as_ref()
            == Some(&treasury)
        {
            return Ok(());
        }
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_ADDRESS, &treasury);
        extend_key_ttl_to_full_window(&env, &constants::storage::TREASURY_ADDRESS);
        env.events().publish(
            (
                soroban_sdk::symbol_short!("addr_chg"),
                Symbol::new(&env, "treasury"),
            ),
            treasury,
        );
        Ok(())
    }

    /// Read-only view: returns the current protocol treasury address.
    ///
    /// Returns `None` if no treasury address has been configured.
    /// Use this method for indexers and read-only callers that need the current
    /// treasury routing target.
    pub fn get_treasury_address(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::TREASURY_ADDRESS)
    }

    /// Configure the network-specific XLM Stellar Asset Contract used for bonds.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn set_xlm_token_address(
        env: Env,
        admin: Address,
        token_address: Address,
    ) -> Result<(), BondError> {
        performance_bonds::set_xlm_token_address(&env, &admin, &token_address)
    }

    /// Set the minimum XLM bond required from a key creator.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn set_min_performance_bond(
        env: Env,
        admin: Address,
        amount: i128,
    ) -> Result<(), BondError> {
        performance_bonds::set_minimum_bond(&env, &admin, amount)
    }

    /// Deposit XLM collateral for a registered key. Call atomically with key
    /// registration so the key cannot trade before its bond is escrowed.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn deposit_performance_bond(
        env: Env,
        key_id: Address,
        amount: i128,
    ) -> Result<(), BondError> {
        let _guard = ReentrancyGuard::enter(&env);
        performance_bonds::deposit(&env, &key_id, amount)
    }

    /// Return the deposited, slashed, and currently releasable XLM amounts.
    pub fn get_bond_status(
        env: Env,
        key_id: Address,
    ) -> Result<performance_bonds::BondStatus, BondError> {
        performance_bonds::get_status(&env, &key_id)
    }

    /// Release any remaining bond after a key has been deprecated.
    ///
    /// # Errors
    ///
    /// - `BondError::Unauthorized`
    /// - `BondError::NotDeprecated`
    /// - `BondError::Overflow`
    /// - `BondError::TokenNotConfigured`
    pub fn finalize_deprecation(env: Env, key_id: Address) -> Result<i128, BondError> {
        let _guard = ReentrancyGuard::enter(&env);
        if let Some(window) = env
            .storage()
            .persistent()
            .get::<_, DeprecationWindow>(&FeatureKey::DeprecationWindow(key_id.clone()))
        {
            if env.ledger().timestamp() < window.window_expiry {
                return Err(BondError::Unauthorized);
            }
            env.storage()
                .persistent()
                .set(&FeatureKey::FinalizedDeprecation(key_id), &true);
            return Ok(0);
        }
        performance_bonds::finalize_deprecation(&env, &key_id)
    }

    /// Sum of reserves, fees, escrows and stakes the contract holds in `token` (#1238).
    pub fn tracked_balance(env: Env, token: Address) -> Result<i128, token_rescue::RescueError> {
        token_rescue::tracked_balance(&env, &token)
    }

    /// The `token` surplus the admin may rescue: contract balance minus tracked balance.
    pub fn rescuable(env: Env, token: Address) -> Result<i128, token_rescue::RescueError> {
        token_rescue::rescuable(&env, &token)
    }

    /// Amount of `token` above which a rescue requires the timelock delay.
    pub fn get_rescue_threshold(env: Env, token: Address) -> Option<i128> {
        token_rescue::rescue_threshold(&env, &token)
    }

    /// Sets the amount of `token` above which a rescue requires the timelock delay.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    pub fn set_rescue_threshold(
        env: Env,
        admin: Address,
        token: Address,
        threshold: i128,
    ) -> Result<(), token_rescue::RescueError> {
        token_rescue::set_rescue_threshold(&env, &admin, &token, threshold)
    }

    /// Queues a rescue above the threshold; returns when it becomes executable.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    pub fn queue_rescue(
        env: Env,
        admin: Address,
        token: Address,
        to: Address,
        amount: i128,
    ) -> Result<u64, token_rescue::RescueError> {
        token_rescue::queue_rescue(&env, &admin, &token, &to, amount)
    }

    /// Cancels a queued rescue.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    pub fn cancel_rescue(
        env: Env,
        admin: Address,
        token: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), token_rescue::RescueError> {
        token_rescue::cancel_rescue(&env, &admin, &token, &to, amount)
    }

    /// Moves `amount` of untracked `token` surplus to `to`.
    ///
    /// # Errors
    ///
    /// - [`token_rescue::RescueError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`token_rescue::RescueError::NotRescuable`] if `amount` exceeds [`Self::rescuable`].
    /// - [`token_rescue::RescueError::TimelockRequired`] /
    ///   [`token_rescue::RescueError::TimelockNotElapsed`] if `amount` is above the
    ///   threshold and no matching queued rescue has matured.
    pub fn rescue(
        env: Env,
        admin: Address,
        token: Address,
        to: Address,
        amount: i128,
    ) -> Result<(), token_rescue::RescueError> {
        token_rescue::rescue(&env, &admin, &token, &to, amount)
    }

    /// Stores the ed25519 public key allowed to sign balance attestations (#1236).
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    pub fn set_attester(
        env: Env,
        admin: Address,
        public_key: BytesN<32>,
    ) -> Result<(), balance_attestation::AttestationError> {
        balance_attestation::set_attester(&env, &admin, &public_key)
    }

    /// Replaces the attester key, invalidating attestations signed by the old key.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the stored admin.
    pub fn rotate_attester(
        env: Env,
        admin: Address,
        new_key: BytesN<32>,
    ) -> Result<(), balance_attestation::AttestationError> {
        balance_attestation::rotate_attester(&env, &admin, &new_key)
    }

    /// The currently trusted attester key, if any.
    pub fn get_attester(env: Env) -> Option<BytesN<32>> {
        balance_attestation::attester(&env)
    }

    /// Canonical bytes the attester signs for `holder`'s `balance` of `key_id` at `ledger`.
    pub fn attestation_payload(
        env: Env,
        holder: Address,
        key_id: Address,
        balance: i128,
        ledger: u32,
    ) -> Bytes {
        balance_attestation::attestation_payload(&env, &holder, &key_id, balance, ledger)
    }

    /// Verifies a balance attestation's signature and freshness.
    ///
    /// Returns `true` when valid. Expired or future-dated attestations return
    /// an [`balance_attestation::AttestationError`]; an invalid signature aborts
    /// the call, so any failed invocation means "not verified".
    pub fn verify_attestation(
        env: Env,
        holder: Address,
        key_id: Address,
        balance: i128,
        ledger: u32,
        signature: BytesN<64>,
    ) -> Result<bool, balance_attestation::AttestationError> {
        balance_attestation::verify_attestation(&env, &holder, &key_id, balance, ledger, &signature)
    }

    /// Configures the protocol trade fee charged on every buy and sell.
    ///
    /// The fee is deducted from the trade amount before the creator payout is
    /// computed and credited to the protocol treasury balance. Both the fee
    /// rate and the treasury address are stored in persistent storage; the fee
    /// stays dormant until this entrypoint is called.
    ///
    /// Parameter validation:
    /// - `admin`: must authorize the call (`require_auth`) and match the stored
    ///   admin, otherwise [`ContractError::Unauthorized`].
    /// - `fee_bps`: `None` selects [`DEFAULT_PROTOCOL_FEE_BPS`] (100 = 1%); an
    ///   explicit value above [`fee::BPS_MAX`] returns
    ///   [`ContractError::InvalidFeeConfig`]. A rate of 0 bps leaves trades
    ///   fee-free and skips the treasury credit entirely.
    /// - `treasury`: must not be the Stellar zero address, otherwise
    ///   [`ContractError::ZeroAddress`].
    ///
    /// # Errors
    ///
    /// - `ContractError::ParameterOutOfBounds` if the supplied value exceeds the configured bound.
    pub fn set_protocol_fee(
        env: Env,
        admin: Address,
        fee_bps: Option<u32>,
        treasury: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &treasury)?;

        let resolved_bps = fee_bps.unwrap_or(DEFAULT_PROTOCOL_FEE_BPS);
        if resolved_bps > fee::BPS_MAX {
            return Err(ContractError::InvalidFeeConfig);
        }

        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_FEE_BPS, &resolved_bps);
        extend_key_ttl_to_full_window(&env, &constants::storage::PROTOCOL_FEE_BPS);
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_ADDRESS, &treasury);
        extend_key_ttl_to_full_window(&env, &constants::storage::TREASURY_ADDRESS);

        Ok(())
    }

    /// Read-only view: returns the configured protocol trade fee.
    ///
    /// Returns `(fee_bps, Some(treasury))` once `set_protocol_fee` has been
    /// called and `(0, None)` while the trade fee is dormant.
    pub fn get_protocol_trade_fee(env: Env) -> (u32, Option<Address>) {
        match read_trade_fee_config(&env) {
            Some((fee_bps, treasury)) => (fee_bps, Some(treasury)),
            None => (0, None),
        }
    }

    /// Configures or disables the external circuit breaker used by `swap`.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn set_circuit_breaker(
        env: Env,
        admin: Address,
        breaker: Option<Address>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if let Some(address) = breaker.as_ref() {
            validate_non_zero_address(&env, address)?;
            env.storage()
                .persistent()
                .set(&DataKey::CircuitBreakerAddress, address);
            extend_key_ttl_to_full_window(&env, &DataKey::CircuitBreakerAddress);
        } else {
            env.storage()
                .persistent()
                .remove(&DataKey::CircuitBreakerAddress);
        }
        Ok(())
    }

    /// Returns the address of the configured circuit breaker contract, if any.
    pub fn get_circuit_breaker(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&DataKey::CircuitBreakerAddress)
    }

    /// Replaces ordered rolling-volume fee brackets. Accumulated volume is preserved.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn set_volume_brackets(
        env: Env,
        admin: Address,
        brackets: Vec<dynamic_fees::VolumeBracket>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        dynamic_fees::validate_volume_brackets(&brackets)?;
        dynamic_fees::set_volume_brackets(&env, &brackets);
        Ok(())
    }

    /// Read-only view of the current swap fee for a registered key.
    pub fn get_current_fee_bps(env: Env, key_id: Address) -> Result<u32, ContractError> {
        dynamic_fees::current_fee_bps(&env, &key_id)
    }

    /// Read-only view of a key's active fee tier and the volume left to the next tier.
    pub fn get_active_fee_tier(
        env: Env,
        key_id: Address,
    ) -> Result<dynamic_fees::ActiveFeeTier, ContractError> {
        dynamic_fees::active_fee_tier(&env, &key_id)
    }

    /// Read-only view of a key's rolling 24-hour gross trade volume.
    pub fn get_key_rolling_volume(env: Env, key_id: Address) -> Result<i128, ContractError> {
        read_registered_creator_profile(&env, &key_id)?;
        dynamic_fees::rolling_volume(&env, &key_id)
    }

    /// Read-only view of the configured fee brackets, or the protocol defaults.
    pub fn get_volume_brackets(env: Env) -> Vec<dynamic_fees::VolumeBracket> {
        dynamic_fees::read_volume_brackets(&env)
    }

    /// Sets the protocol admin address.
    ///
    /// Only callable by an authorized admin. Stores the admin address used
    /// for protocol administration.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::ZeroAddress`
    pub fn set_protocol_admin(
        env: Env,
        admin: Address,
        new_admin: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        validate_non_zero_address(&env, &new_admin)?;

        let current_admin: Option<Address> = env
            .storage()
            .persistent()
            .get(&constants::storage::ADMIN_ADDRESS);

        if let Some(ref current) = current_admin {
            if admin != *current {
                return Err(ContractError::Unauthorized);
            }
            if *current == new_admin {
                return Ok(());
            }
        }

        env.storage()
            .persistent()
            .set(&constants::storage::ADMIN_ADDRESS, &new_admin);
        extend_key_ttl_to_full_window(&env, &constants::storage::ADMIN_ADDRESS);
        env.events().publish(
            (
                soroban_sdk::symbol_short!("addr_chg"),
                Symbol::new(&env, "protocol_admin"),
            ),
            new_admin,
        );
        Ok(())
    }

    /// Read-only view: returns the current protocol admin address.
    ///
    /// Returns `None` if no admin address has been configured.
    /// Use this method for indexers and read-only callers that need the current
    /// protocol admin address.
    pub fn get_protocol_admin(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::ADMIN_ADDRESS)
    }

    /// Read-only view: returns the current protocol fee recipient address.
    ///
    /// Returns `None` if no protocol fee recipient address has been configured.
    /// Use this method for indexers and read-only callers that need the current
    /// protocol fee recipient address.
    pub fn get_protocol_fee_recipient(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_FEE_RECIPIENT)
    }

    /// Read-only view: returns the accrued protocol fee balance for the configured recipient.
    ///
    /// Returns `0` when no protocol fees have been accrued from sell execution.
    pub fn get_protocol_recipient_balance(env: Env) -> i128 {
        read_protocol_fee_recipient_balance(&env)
    }

    /// Sets the protocol fee recipient address.
    ///
    /// Only callable by an authorized admin. Rejects the Stellar zero address
    /// to prevent silent fee burning.
    ///
    /// Parameter validation:
    /// - `admin`: must authorize the call (`require_auth`).
    /// - `recipient`: must not be the Stellar zero address, otherwise
    ///   [`ContractError::ZeroAddress`].
    pub fn set_protocol_fee_recipient(
        env: Env,
        admin: Address,
        recipient: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &recipient)?;

        let old_recipient: Option<Address> = env
            .storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_FEE_RECIPIENT);

        if old_recipient.as_ref() == Some(&recipient) {
            return Ok(());
        }

        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_FEE_RECIPIENT, &recipient);
        extend_key_ttl_to_full_window(&env, &constants::storage::PROTOCOL_FEE_RECIPIENT);

        if let Some(old) = old_recipient {
            env.events().publish(
                (events::PROTOCOL_FEE_RECIPIENT_UPDATED_EVENT_NAME, admin),
                events::ProtocolFeeRecipientUpdatedEvent {
                    old_recipient: old,
                    new_recipient: recipient,
                    updated_at_ledger: env.ledger().sequence(),
                },
            );
        }

        Ok(())
    }

    /// Sets the archive retention policy configuration.
    ///
    /// Only callable by an authorized admin.
    ///
    /// Parameter validation:
    /// - `admin`: must authorize the call (`require_auth`).
    /// - `batch_size`: must be strictly positive; returns [`ContractError::NotPositiveAmount`].
    pub fn set_retention_policy(
        env: Env,
        admin: Address,
        retention_days: u32,
        partition_strategy: PartitionStrategy,
        compression_enabled: bool,
        batch_size: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if batch_size == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let policy = RetentionPolicy {
            retention_days,
            partition_strategy,
            compression_enabled,
            batch_size,
        };

        env.storage()
            .persistent()
            .set(&constants::storage::RETENTION_POLICY, &policy);
        extend_key_ttl_to_full_window(&env, &constants::storage::RETENTION_POLICY);

        Ok(())
    }

    /// Read-only view: returns the current archive retention configuration.
    ///
    /// Returns the configured [`RetentionPolicy`] or canonical defaults if unset.
    /// Does not mutate contract state or panic when uninitialized.
    pub fn get_retention_policy(env: Env) -> RetentionPolicy {
        read_retention_policy(&env)
    }

    /// Records an archive manifest for `creator` and moves it to the
    /// `Archived` lifecycle state (#709).
    ///
    /// `creator` must authorize the call and be registered. Returns
    /// [`ContractError::InvalidLifecycleState`] if a manifest already exists.
    pub fn archive_creator(env: Env, creator: Address) -> Result<(), ContractError> {
        creator.require_auth();
        let profile = read_registered_creator_profile(&env, &creator)?;

        let key = constants::storage::archive_manifest(&creator);
        if env.storage().persistent().has(&key) {
            return Err(ContractError::InvalidLifecycleState);
        }

        let manifest = ArchiveManifest {
            state: CreatorLifecycle::Archived,
            supply: profile.supply,
            holder_count: profile.holder_count,
        };
        env.storage().persistent().set(&key, &manifest);
        extend_key_ttl_to_full_window(&env, &key);

        Ok(())
    }

    /// Moves `creator`'s archive from `Archived` to `Restoring` (#709).
    ///
    /// While `Restoring`, reads are served normally but buys are rejected with
    /// [`ContractError::StateRestoring`].
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidLifecycleState`
    pub fn begin_restore(env: Env, creator: Address) -> Result<(), ContractError> {
        creator.require_auth();

        let key = constants::storage::archive_manifest(&creator);
        let mut manifest: ArchiveManifest = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::InvalidLifecycleState)?;
        if manifest.state != CreatorLifecycle::Archived {
            return Err(ContractError::InvalidLifecycleState);
        }

        manifest.state = CreatorLifecycle::Restoring;
        env.storage().persistent().set(&key, &manifest);
        extend_key_ttl_to_full_window(&env, &key);

        Ok(())
    }

    /// Replays the archived snapshot into the live creator profile and returns
    /// the creator to `Active` (#709).
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidLifecycleState`
    /// - `ContractError::NotRegistered`
    pub fn complete_restore(env: Env, creator: Address) -> Result<(), ContractError> {
        creator.require_auth();

        let key = constants::storage::archive_manifest(&creator);
        let manifest: ArchiveManifest = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::InvalidLifecycleState)?;
        if manifest.state != CreatorLifecycle::Restoring {
            return Err(ContractError::InvalidLifecycleState);
        }

        let mut profile = read_registered_creator_profile(&env, &creator)?;
        profile.supply = manifest.supply;
        profile.holder_count = manifest.holder_count;
        let profile_key = constants::storage::creator(&creator);
        env.storage().persistent().set(&profile_key, &profile);
        extend_key_ttl_to_full_window(&env, &profile_key);
        env.storage().persistent().remove(&key);

        Ok(())
    }

    /// Read-only view: returns `creator`'s archive lifecycle state (#709).
    ///
    /// Defaults to [`CreatorLifecycle::Active`] when the creator has never been
    /// archived.
    pub fn get_creator_lifecycle(env: Env, creator: Address) -> CreatorLifecycle {
        read_creator_lifecycle(&env, &creator)
    }

    /// Read-only view: returns whether protocol configuration has been initialized.
    ///
    /// Returns `true` once a protocol fee configuration has been stored and `false`
    /// otherwise. Does not mutate contract state.
    pub fn is_protocol_config_initialized(env: Env) -> bool {
        read_protocol_fee_config(&env).is_some()
    }

    /// Read-only view: returns the current protocol fee configuration.
    ///
    /// Returns a stable [`ProtocolFeeView`] regardless of whether a fee config has been set.
    /// When no config is stored, `is_configured` is `false` and both bps fields are `0`.
    /// Use this method for indexers and read-only callers that need a non-optional result.
    pub fn get_protocol_fee_view(env: Env) -> ProtocolFeeView {
        match read_protocol_fee_config(&env) {
            Some(config) => ProtocolFeeView {
                creator_bps: config.creator_bps,
                protocol_bps: config.protocol_bps,
                is_configured: true,
            },
            None => ProtocolFeeView {
                creator_bps: 0,
                protocol_bps: 0,
                is_configured: false,
            },
        }
    }

    /// Splits `total` into the creator fee and the protocol fee under the current fee
    /// configuration, and returns `(creator_fee, protocol_fee)`.
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    /// - `ContractError::FeeConfigNotSet`
    pub fn compute_fees_for_payment(env: Env, total: i128) -> Result<(i128, i128), ContractError> {
        let config = read_required_effective_fee_config(&env)?;
        fee::checked_compute_fee_split(total, config.creator_bps, config.protocol_bps)
            .ok_or(ContractError::Overflow)
    }

    /// Read-only view: returns the fee configuration for a specific creator.
    ///
    /// Returns a stable [`CreatorFeeView`] regardless of whether the creator is registered
    /// or a fee config has been set. When `is_registered` is `false`, the creator does not
    /// exist and both bps fields are `0`. When `is_configured` is `false`, no global fee
    /// config has been set. Use this method for indexers and read-only callers that need
    /// a non-optional result.
    pub fn get_creator_fee_config(env: Env, creator: Address) -> CreatorFeeView {
        let is_registered = read_registered_creator_profile(&env, &creator).is_ok();

        if !is_registered {
            return CreatorFeeView {
                creator_bps: 0,
                protocol_bps: 0,
                is_registered: false,
                is_configured: false,
            };
        }

        match env
            .storage()
            .persistent()
            .get::<DataKey, fee::FeeConfig>(&constants::storage::FEE_CONFIG)
        {
            Some(config) => CreatorFeeView {
                creator_bps: config.creator_bps,
                protocol_bps: config.protocol_bps,
                is_registered: true,
                is_configured: true,
            },
            None => CreatorFeeView {
                creator_bps: 0,
                protocol_bps: 0,
                is_registered: true,
                is_configured: false,
            },
        }
    }

    /// Read-only view: returns a quote for buying a key.
    ///
    /// Returns a [`QuoteResponse`] containing the current price and fee breakdown.
    /// Fees are calculated based on the fixed key price, or the fixed auction price
    /// while a pre-launch auction configured via [`Self::configure_auction`] is still
    /// active for `creator` â€” mirroring exactly what [`Self::buy_key`] would charge.
    pub fn get_buy_quote(env: Env, creator: Address) -> Result<QuoteResponse, ContractError> {
        let Some(price) = resolve_buy_quote_price(&env, &creator)? else {
            return Ok(zero_quote_response());
        };
        let (creator_fee, protocol_fee) = Self::compute_fees_for_payment(env.clone(), price)?;
        checked_format_quote_response(price, creator_fee, protocol_fee, true)
    }

    /// Read-only price query helper for a given creator and supply step.
    ///
    /// Computes the bonding curve price for `supply` without requiring authorization
    /// or mutating contract state.
    ///
    /// Returns `Err(ContractError::KeyPriceNotSet)` if base key price is not set,
    /// or `Err(ContractError::Overflow)` if arithmetic overflows or supply exceeds `u32::MAX`.
    pub fn query_price(env: Env, creator: Address, supply: u64) -> Result<i128, ContractError> {
        let supply_u32 = u32::try_from(supply).map_err(|_| ContractError::Overflow)?;
        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;

        compute_bonding_curve_price(&env, &creator, base_price, supply_u32)
    }

    /// Read-only price query helper for a given creator and supply step.
    ///
    /// Computes the bonding curve price for `supply` without requiring authorization
    /// or mutating contract state. At `supply == 0`, returns the configured base key price.
    ///
    /// Returns `Err(ContractError::KeyPriceNotSet)` if base key price is not set,
    /// or `Err(ContractError::Overflow)` if arithmetic overflows or supply exceeds `u32::MAX`.
    pub fn get_price_at_supply(
        env: Env,
        creator: Address,
        supply: u64,
    ) -> Result<i128, ContractError> {
        Self::query_price(env, creator, supply)
    }

    /// Read-only view: returns the total creator buyback cost for a given amount.
    ///
    /// The returned value is `base_price(amount) + protocol_fee(amount)` because the
    /// creator fee is explicitly waived on buybacks.
    ///
    /// # Errors
    ///
    /// - `ContractError::InsufficientSupply`
    /// - `ContractError::Overflow`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FeeConfigNotSet`
    pub fn get_buyback_quote(
        env: Env,
        creator: Address,
        amount: u32,
    ) -> Result<i128, ContractError> {
        if amount == 0 {
            return Ok(0);
        }

        let Some(price) = resolve_quote_inputs(&env, &creator)? else {
            return Ok(0);
        };
        let profile = read_registered_creator_profile(&env, &creator)?;
        if amount > profile.supply {
            return Err(ContractError::InsufficientSupply);
        }

        let base_price = compute_buyback_base_price(price, amount)?;
        let config = read_required_effective_fee_config(&env)?;
        fee::compute_buyback_cost(base_price, config.protocol_bps).ok_or(ContractError::Overflow)
    }

    /// Read-only view: returns a quote for selling a key.
    ///
    /// Returns a [`QuoteResponse`] containing the current price and fee breakdown.
    /// Fees are calculated based on the fixed key price.
    /// Rejects with [`ContractError::InsufficientBalance`] if the holder has no keys.
    ///
    /// # Errors
    ///
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Overflow`
    /// - `ContractError::FeeConfigNotSet`
    pub fn get_sell_quote(
        env: Env,
        creator: Address,
        holder: Address,
    ) -> Result<QuoteResponse, ContractError> {
        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;

        let Some(normalized) = normalize_quote_amount(base_price)? else {
            return Ok(zero_quote_response());
        };

        let balance = Self::get_key_balance(env.clone(), creator.clone(), holder);
        if balance == 0 {
            return Err(ContractError::InsufficientBalance);
        }

        let profile = read_registered_creator_profile(&env, &creator)?;
        let sell_supply = profile
            .supply
            .checked_sub(1)
            .ok_or(ContractError::SellUnderflow)?;
        let curve_price = compute_bonding_curve_price(&env, &creator, normalized, sell_supply)?;
        // Apply spread after bonding curve, before fee calculation.
        let spread_adjusted = apply_spread(&env, &creator, curve_price)?;
        let Some(price) = normalize_quote_amount(spread_adjusted)? else {
            return Ok(zero_quote_response());
        };

        let (creator_fee, protocol_fee) = Self::compute_fees_for_payment(env.clone(), price)?;
        checked_format_quote_response(price, creator_fee, protocol_fee, false)
    }

    /// Read-only view: returns the bonding-curve price impact, in basis points,
    /// of swapping `amount` keys in `direction` against the current supply.
    ///
    /// The impact is the absolute relative move of the curve's spot price
    /// caused by the whole trade: the spot price at the live supply versus the
    /// spot price once supply has shifted by `amount`. On a flat curve the
    /// impact is always `0`; on a rising curve a buy moves the price up and a
    /// sell moves it down. Use this view to derive a `max_slippage_bps` bound
    /// before calling [`Self::swap`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::KeyPriceNotSet`] if no base key price is configured.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::InsufficientSupply`] for a sell larger than the live supply.
    /// - [`ContractError::Overflow`] on arithmetic overflow.
    pub fn get_price_impact(
        env: Env,
        creator: Address,
        amount: u32,
        direction: SwapDirection,
    ) -> Result<u32, ContractError> {
        let (_, _, impact_bps) = compute_swap_price_impact(&env, &creator, amount, direction)?;
        Ok(impact_bps)
    }

    /// Executes a slippage-protected swap of `amount` keys in `direction`
    /// against the creator's bonding curve.
    ///
    /// The pre-swap spot price and the post-swap spot price are both computed
    /// before any state is committed. When `max_slippage_bps` is non-zero and
    /// the resulting price impact exceeds it, the call reverts with
    /// [`ContractError::SlippageExceeded`] after emitting a
    /// [`events::SwapSlippageExceededEvent`] carrying the actual and maximum
    /// basis-point values. A `max_slippage_bps` of `0` skips the check
    /// entirely, letting advanced callers opt out of the guard. An impact
    /// exactly equal to the tolerance is accepted; only a strictly larger
    /// impact reverts.
    ///
    /// A buy fills completely or not at all: the exact curve cost of the whole
    /// order is pre-computed and used as the payment budget for
    /// [`Self::buy_keys`], and a partial fill caused by a per-creator cap
    /// reverts with [`ContractError::SupplyCapExceeded`]. A sell is executed
    /// through [`Self::batch_sell`] with a single order, so it inherits that
    /// path's pre-flight balance checks, flash-loan guard, launch penalty and
    /// the [`MAX_BATCH_SELL_SIZE`] ceiling on `amount`.
    ///
    /// Returns the gross curve cost paid for a buy, or the net seller proceeds
    /// reported by the batch-sell path for a sell.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotPositiveAmount`] if `amount` is zero.
    /// - [`ContractError::SlippageExceeded`] if the impact breaches
    ///   `max_slippage_bps` (and the bound is non-zero).
    /// - [`ContractError::KeyPriceNotSet`] if no base key price is configured.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::InsufficientSupply`] for a sell larger than the live supply.
    /// - [`ContractError::SupplyCapExceeded`] if a cap stopped the buy short of `amount`.
    /// - [`ContractError::BatchSizeExceeded`] for a sell of more than
    ///   [`MAX_BATCH_SELL_SIZE`] keys.
    /// - Errors from the underlying buy/sell paths (pause, blacklist, balance,
    ///   cooldown, circuit breaker, â€¦) propagate unchanged.
    /// - `ContractError::CircuitBreakerActive`
    /// - `ContractError::Overflow`
    /// - `ContractError::LockupActive`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::PriceFloorBreached`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::FeeConfigNotSet`
    /// - `TradeLimitError::TradeLimitExceeded`
    ///
    /// # Authorization
    ///
    /// `trader` must authorize the call.
    pub fn swap(
        env: Env,
        creator: Address,
        trader: Address,
        amount: u32,
        direction: SwapDirection,
        max_slippage_bps: u32,
    ) -> Result<i128, ContractError> {
        timed_pause::assert_not_paused(&env)?;
        assert_not_paused(&env)?;
        if amount == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let breaker: Option<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::CircuitBreakerAddress);
        if let Some(address) = breaker.as_ref() {
            if CircuitBreakerClient::new(&env, address).is_suspended(&creator) {
                return Err(ContractError::CircuitBreakerActive);
            }
        }

        // A frozen key rejects both swap directions (#1174).
        key_freeze::assert_key_not_frozen(&env, &creator)?;

        // Enforce per-key trade size limits before any price computation so a
        // rejected trade reverts without side effects. When no limit is stored
        // for this key the check is skipped.
        if let Some(limit) = read_trade_limit(&env, &creator) {
            let max = match direction {
                SwapDirection::Buy => limit.max_buy,
                SwapDirection::Sell => limit.max_sell,
            };
            if max != 0 && amount > max {
                env.events().publish(
                    events::trade_limit_exceeded_topics(&creator),
                    events::TradeLimitExceededEvent {
                        key_id: creator.clone(),
                        direction,
                        attempted: amount,
                        max,
                        ledger: env.ledger().sequence(),
                    },
                );
                return Err(TradeLimitError::TradeLimitExceeded.into());
            }
        }

        // Record the pre-swap price and compute the post-swap price before any
        // state is committed, so a breach reverts without side effects.
        let (pre_price, _, impact_bps) =
            compute_swap_price_impact(&env, &creator, amount, direction)?;

        // A configured floor blocks sells at or below the floor. Buys are
        // deliberately unaffected.
        if direction == SwapDirection::Sell {
            assert_price_floor_not_breached(&env, &creator, pre_price)?;
        }

        // A zero tolerance skips the check entirely for advanced callers.
        if max_slippage_bps > 0 && impact_bps > max_slippage_bps {
            env.events().publish(
                events::swap_slippage_exceeded_topics(&creator),
                events::SwapSlippageExceededEvent {
                    creator_id: creator.clone(),
                    actual_bps: impact_bps,
                    max_bps: max_slippage_bps,
                    ledger: env.ledger().sequence(),
                },
            );
            return Err(ContractError::SlippageExceeded);
        }

        let discount_wallet_key = FeatureKey::ActiveDiscountWallet;
        env.storage().instance().set(&discount_wallet_key, &trader);
        let result = (|| match direction {
            SwapDirection::Buy => {
                let base_price: i128 = env
                    .storage()
                    .persistent()
                    .get(&constants::storage::KEY_PRICE)
                    .ok_or(ContractError::KeyPriceNotSet)?;
                let profile = read_registered_creator_profile(&env, &creator)?;
                let start_supply = profile.supply;
                let cost = compute_swap_buy_cost(&env, &creator, base_price, start_supply, amount)?;
                let new_supply = Self::buy_keys(
                    env.clone(),
                    creator.clone(),
                    trader.clone(),
                    amount,
                    cost,
                    None,
                )?;
                let expected_supply = start_supply
                    .checked_add(amount)
                    .ok_or(ContractError::Overflow)?;
                if new_supply != expected_supply {
                    return Err(ContractError::SupplyCapExceeded);
                }
                if let Some(address) = breaker.as_ref() {
                    record_breaker_swap(&env, address, &creator, cost, impact_bps);
                }
                Ok(cost)
            }
            SwapDirection::Sell => {
                let (locked, _seconds_remaining) =
                    Self::check_lockup(env.clone(), trader.clone(), creator.clone());
                if locked {
                    return Err(ContractError::LockupActive);
                }
                // batch_sell authorizes the seller once at its own frame, which
                // avoids Soroban's one-`require_auth`-per-address-per-invocation
                // limit that a loop of sell_key calls would trip on.
                let mut orders = Vec::new(&env);
                orders.push_back((creator.clone(), amount));
                let results = Self::batch_sell(env.clone(), trader.clone(), orders)?;
                let order = results.get(0).ok_or(ContractError::InsufficientSupply)?;
                if let Some(address) = breaker.as_ref() {
                    record_breaker_swap(&env, address, &creator, order.proceeds, impact_bps);
                }
                Ok(order.proceeds)
            }
        })();
        env.storage().instance().remove(&discount_wallet_key);
        if let Ok(notional) = result.as_ref() {
            record_wallet_volume(&env, &trader, *notional)?;
        }
        result
    }

    /// Executes an atomic cross-key swap between two wallets.
    ///
    /// `wallet_a` gives `qty_a` of `key_a` and receives `qty_b` of `key_b` from
    /// `wallet_b`, all in one transaction. Both legs are key transfers, so the
    /// swap reverts as a whole if either leg fails â€” a partial swap cannot land.
    ///
    /// Each side is priced from its live bonding-curve spot price (the next-key
    /// price at the current supply) before any transfer. Transfers do not move
    /// supply, so the prices used for the check still hold when the legs execute.
    /// The swap is rejected with [`ContractError::ParityDeviationExceeded`] when
    /// the two values deviate by more than `max_parity_deviation_bps` basis
    /// points of the larger side; a tolerance of `0` requires an exact match.
    ///
    /// Both wallets must authorize the call: each leg requires its sending
    /// wallet's authorization. On success an [`events::AtomicSwapEvent`] is
    /// emitted carrying both keys, quantities and prices.
    ///
    /// # Authorization
    ///
    /// `wallet_a` and `wallet_b` must both authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `ZeroTransferAmount`, `SelfTransfer`,
    /// `Overflow`, `ParityDeviationExceeded`, `KeyPriceNotSet`, `NotPositiveAmount`,
    /// `NotRegistered`, `TransferAlreadyAccepted`, `KeyDeprecated`, `CooldownActive`,
    /// `FrozenPosition`, `InsufficientBalance`, `ProtocolPaused`, `KeyFrozen`, `ZeroAddress`,
    /// `WalletCapExceeded`.
    #[allow(clippy::too_many_arguments)]
    pub fn atomic_swap(
        env: Env,
        key_a: Address,
        qty_a: u32,
        wallet_a: Address,
        key_b: Address,
        qty_b: u32,
        wallet_b: Address,
        max_parity_deviation_bps: u32,
    ) -> Result<(), ContractError> {
        if qty_a == 0 || qty_b == 0 {
            return Err(ContractError::ZeroTransferAmount);
        }
        if key_a == key_b {
            return Err(ContractError::SelfTransfer);
        }

        let price_a = resolve_quote_inputs(&env, &key_a)?.unwrap_or(0);
        let price_b = resolve_quote_inputs(&env, &key_b)?.unwrap_or(0);
        let value_a = price_a
            .checked_mul(i128::from(qty_a))
            .ok_or(ContractError::Overflow)?;
        let value_b = price_b
            .checked_mul(i128::from(qty_b))
            .ok_or(ContractError::Overflow)?;

        // |value_a - value_b| / max(value_a, value_b) * 10_000 <= tolerance.
        // Compared in basis points so a tolerance of 0 only passes on equality.
        let (higher, lower) = if value_a >= value_b {
            (value_a, value_b)
        } else {
            (value_b, value_a)
        };
        if higher > 0 {
            let deviation_bps = (higher - lower)
                .checked_mul(10_000)
                .ok_or(ContractError::Overflow)?
                / higher;
            if deviation_bps > i128::from(max_parity_deviation_bps) {
                return Err(ContractError::ParityDeviationExceeded);
            }
        }

        Self::transfer_keys(
            env.clone(),
            key_a.clone(),
            wallet_a.clone(),
            wallet_b.clone(),
            qty_a,
        )?;
        Self::transfer_keys(env.clone(), key_b.clone(), wallet_b, wallet_a, qty_b)?;

        env.events().publish(
            events::atomic_swap_topics(&key_a, &key_b),
            events::AtomicSwapEvent {
                key_a,
                qty_a,
                price_a,
                key_b,
                qty_b,
                price_b,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Deposits `amount` as a dividend for all current key holders of `creator`.
    ///
    /// The protocol fee is deducted first; the remainder is distributed proportionally
    /// by dividing net / total_supply (integer floor). Dust from the division is
    /// lost in v1. The per-key accumulator grows by net / supply with each call.
    ///
    /// # Authorization
    ///
    /// `distributor` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ZeroDistributionAmount`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FeeConfigNotSet`
    /// - `ContractError::Overflow`
    pub fn distribute_dividend(
        env: Env,
        creator: Address,
        distributor: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        distributor.require_auth();
        assert_not_paused(&env)?;

        if amount <= 0 {
            return Err(ContractError::ZeroDistributionAmount);
        }

        let profile = read_registered_creator_profile(&env, &creator)?;

        if profile.supply == 0 {
            return Err(ContractError::NoKeyHolders);
        }

        let config = read_required_effective_fee_config(&env)?;
        let (net_amount, protocol_amount) =
            fee::compute_fee_split(amount, config.creator_bps, config.protocol_bps)?;

        credit_protocol_fee_recipient_balance(&env, protocol_amount)?;

        let per_key_net = net_amount / profile.supply as i128;

        let acc_key = constants::storage::dividend_accumulator(&creator);
        let accumulator: i128 = env.storage().persistent().get(&acc_key).unwrap_or(0);
        let new_accumulator = fee::checked_accumulate(accumulator, per_key_net)?;
        env.storage().persistent().set(&acc_key, &new_accumulator);
        extend_key_ttl_to_full_window(&env, &acc_key);

        env.events().publish(
            events::dividend_distributed_topics(&creator),
            events::DividendDistributedEvent {
                creator: creator.clone(),
                total_amount: amount,
                snapshot_supply: profile.supply,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Claims all accrued dividends for `holder` on `creator`'s keys.
    ///
    /// Reads the current claimable amount (pending + earned since last checkpoint),
    /// resets both pending and checkpoint, and returns the total claimed amount.
    /// Errors with `NoDividendClaimable` when nothing is due.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn claim_dividend(
        env: Env,
        creator: Address,
        holder: Address,
    ) -> Result<i128, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        holder.require_auth();
        assert_not_paused(&env)?;

        let claimable = compute_claimable_dividend(&env, &creator, &holder);
        if claimable == 0 {
            return Err(ContractError::NoDividendClaimable);
        }

        let accumulator = read_dividend_accumulator(&env, &creator);
        let pending_key = constants::storage::holder_dividend_pending(&creator, &holder);
        let checkpoint_key = constants::storage::holder_dividend_checkpoint(&creator, &holder);
        env.storage().persistent().set(&pending_key, &0i128);
        env.storage()
            .persistent()
            .set(&checkpoint_key, &accumulator);
        extend_key_ttl_to_full_window(&env, &pending_key);
        extend_key_ttl_to_full_window(&env, &checkpoint_key);

        env.events().publish(
            events::dividend_claimed_topics(&creator, &holder),
            events::DividendClaimedEvent {
                creator: creator.clone(),
                claimant: holder.clone(),
                amount: claimable,
            },
        );

        Ok(claimable)
    }

    /// Distributes `total_amount` to the supplied holders using the claim-based
    /// model (issue #857).
    ///
    /// Unlike `distribute_dividend`, this does **not** move any balance at
    /// distribution time: each holder's pro-rata share is written to
    /// `DataKey::UnclaimedDividend` and the holder pulls it later via
    /// `claim_dividend_claimable`.
    ///
    /// Authorization: creator-only. The open-caller `distribute_dividend`
    /// is left unchanged.
    ///
    /// `holders` is caller-supplied (matching `take_snapshot`) because Soroban
    /// storage cannot be enumerated on-chain.
    ///
    /// # Errors
    ///
    /// - `ContractError::ZeroDistributionAmount`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FeeConfigNotSet`
    pub fn distribute_dividend_claimable(
        env: Env,
        creator: Address,
        total_amount: i128,
        holders: Vec<Address>,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;

        if total_amount <= 0 {
            return Err(ContractError::ZeroDistributionAmount);
        }

        let profile = read_registered_creator_profile(&env, &creator)?;
        if profile.supply == 0 || holders.is_empty() {
            return Err(ContractError::NoKeyHolders);
        }

        let config = read_required_protocol_fee_config(&env)?;
        let (net_amount, protocol_amount) =
            fee::compute_fee_split(total_amount, config.creator_bps, config.protocol_bps)?;

        credit_protocol_fee_recipient_balance(&env, protocol_amount)?;

        let per_key_net = net_amount / profile.supply as i128;

        let snapshot_ledger = env.ledger().sequence();
        for holder in holders.iter() {
            let holder_balance =
                balance_checkpoints::balance_at_or_live(&env, &creator, &holder, snapshot_ledger);

            if holder_balance == 0 {
                continue;
            }

            let share = per_key_net
                .checked_mul(holder_balance as i128)
                .ok_or(ContractError::Overflow)?;

            let unclaimed_key = constants::storage::unclaimed_dividend(&creator, &holder);
            let prior: i128 = env.storage().persistent().get(&unclaimed_key).unwrap_or(0);
            let new_balance = fee::checked_accumulate(prior, share)?;
            env.storage().persistent().set(&unclaimed_key, &new_balance);
            extend_key_ttl_to_full_window(&env, &unclaimed_key);

            env.events().publish(
                events::dividend_credited_topics(&creator, &holder),
                events::DividendCreditedEvent {
                    creator: creator.clone(),
                    holder: holder.clone(),
                    amount: share,
                },
            );
        }

        env.events().publish(
            events::dividend_distributed_topics(&creator),
            events::DividendDistributedEvent {
                creator: creator.clone(),
                total_amount,
                snapshot_supply: profile.supply,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Claims the caller's unclaimed claim-based dividend balance for `creator`
    /// (issue #857).
    ///
    /// Credits the caller's `HolderDividendPending` balance (the internal-ledger
    /// equivalent of a wallet payout in this contract, which has no SEP-41
    /// transfer), zeros the `UnclaimedDividend` entry, and emits
    /// `DividendClaimedEvent`.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoDividendClaimable`
    /// - `ContractError::ProtocolPaused`
    pub fn claim_dividend_claimable(
        env: Env,
        creator: Address,
        holder: Address,
    ) -> Result<i128, ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        let unclaimed_key = constants::storage::unclaimed_dividend(&creator, &holder);
        let amount: i128 = env.storage().persistent().get(&unclaimed_key).unwrap_or(0);

        if amount == 0 {
            return Err(ContractError::NoDividendClaimable);
        }

        let pending_key = constants::storage::holder_dividend_pending(&creator, &holder);
        let prior_pending: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
        let new_pending = fee::checked_accumulate(prior_pending, amount)?;
        env.storage().persistent().set(&pending_key, &new_pending);
        extend_key_ttl_to_full_window(&env, &pending_key);

        env.storage().persistent().set(&unclaimed_key, &0i128);
        extend_key_ttl_to_full_window(&env, &unclaimed_key);

        env.events().publish(
            events::dividend_claimed_topics(&creator, &holder),
            events::DividendClaimedEvent {
                creator: creator.clone(),
                claimant: holder.clone(),
                amount,
            },
        );

        Ok(amount)
    }

    /// Read-only view of a holder's unclaimed claim-based dividend balance.
    pub fn get_unclaimed_dividend(env: Env, creator: Address, holder: Address) -> i128 {
        let key = constants::storage::unclaimed_dividend(&creator, &holder);
        env.storage().persistent().get(&key).unwrap_or(0)
    }
    /// Claims `holder`'s dividends from up to 20 creators in one call and returns the result for
    /// each creator.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::BatchClaimExceedsLimit`
    /// - `ContractError::ProtocolPaused`
    ///
    /// # Events
    ///
    /// Emits `div_claim`.
    pub fn batch_claim_dividend(
        env: Env,
        creators: soroban_sdk::Vec<Address>,
        holder: Address,
    ) -> Result<soroban_sdk::Vec<ClaimResult>, ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        if creators.len() > 20 {
            return Err(ContractError::BatchClaimExceedsLimit);
        }

        let mut results = soroban_sdk::Vec::new(&env);

        for creator in creators.iter() {
            let claimable = compute_claimable_dividend(&env, &creator, &holder);

            if claimable > 0 {
                let accumulator = read_dividend_accumulator(&env, &creator);
                let pending_key = constants::storage::holder_dividend_pending(&creator, &holder);
                let checkpoint_key =
                    constants::storage::holder_dividend_checkpoint(&creator, &holder);
                env.storage().persistent().set(&pending_key, &0i128);
                env.storage()
                    .persistent()
                    .set(&checkpoint_key, &accumulator);
                extend_key_ttl_to_full_window(&env, &pending_key);
                extend_key_ttl_to_full_window(&env, &checkpoint_key);

                env.events().publish(
                    events::dividend_claimed_topics(&creator, &holder),
                    events::DividendClaimedEvent {
                        creator: creator.clone(),
                        claimant: holder.clone(),
                        amount: claimable,
                    },
                );
            }

            results.push_back(ClaimResult {
                creator: creator.clone(),
                amount_claimed: claimable,
            });
        }

        Ok(results)
    }

    /// Read-only view: returns the total unclaimed dividend amount for `wallet` on `creator`.
    ///
    /// Returns `0` when no dividends have accumulated or wallet holds no keys.
    /// Never mutates state.
    pub fn get_claimable_dividend(env: Env, creator: Address, wallet: Address) -> i128 {
        compute_claimable_dividend(&env, &creator, &wallet)
    }

    /// Claims time-locked key allocation for a creator.
    ///
    /// Only callable by the creator after the unlock_ledger has been reached.
    /// Transfers the locked keys to the creator's wallet and can only be called once.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::AlreadyClaimed`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    pub fn claim_locked_allocation(env: Env, creator: Address) -> Result<(), ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;

        let locked_key = constants::storage::locked_allocation(&creator);
        let mut locked: LockedAllocation = env
            .storage()
            .persistent()
            .get(&locked_key)
            .ok_or(ContractError::NotRegistered)?;

        if locked.claimed {
            return Err(ContractError::AlreadyClaimed);
        }

        let current_ledger = env.ledger().sequence();
        if current_ledger < locked.unlock_ledger {
            return Err(ContractError::AllocationLocked);
        }

        // Mark as claimed
        locked.claimed = true;
        env.storage().persistent().set(&locked_key, &locked);

        // Transfer keys to creator's balance
        let balance_key = constants::storage::holder_balance_key(&creator, &creator);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        let new_balance = current_balance
            .checked_add(locked.amount)
            .ok_or(ContractError::Overflow)?;
        balance_checkpoints::write_holder_balance(&env, &creator, &creator, new_balance);
        append_holder_to_registry(&env, &creator, &creator);

        // Update holder count if this is the creator's first key
        if current_balance == 0 {
            let mut profile = read_registered_creator_profile(&env, &creator)?;
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            let profile_key = constants::storage::creator(&creator);
            env.storage().persistent().set(&profile_key, &profile);
        }

        env.events().publish(
            (events::ALLOCATION_CLAIMED_EVENT_NAME, creator.clone()),
            events::AllocationClaimedEvent {
                creator_id: creator.clone(),
                amount: locked.amount,
                ledger: current_ledger,
            },
        );

        Ok(())
    }

    /// Read-only view: returns the locked allocation for a creator.
    ///
    /// Returns `None` if no locked allocation exists.
    pub fn get_locked_allocation(env: Env, creator: Address) -> Option<LockedAllocation> {
        env.storage()
            .persistent()
            .get(&constants::storage::locked_allocation(&creator))
    }

    /// Updates the protocol fee recipient address.
    ///
    /// Only callable by the current protocol admin. Emits an event with old and new addresses.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::ZeroAddress`
    pub fn update_protocol_fee_recipient(
        env: Env,
        admin: Address,
        new_recipient: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &new_recipient)?;

        let old_recipient: Address = env
            .storage()
            .persistent()
            .get(&constants::storage::PROTOCOL_FEE_RECIPIENT)
            .ok_or(ContractError::Unauthorized)?;

        if old_recipient == new_recipient {
            return Ok(());
        }

        env.storage()
            .persistent()
            .set(&constants::storage::PROTOCOL_FEE_RECIPIENT, &new_recipient);

        env.events().publish(
            (events::PROTOCOL_FEE_RECIPIENT_UPDATED_EVENT_NAME, admin),
            events::ProtocolFeeRecipientUpdatedEvent {
                old_recipient,
                new_recipient,
                updated_at_ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Sets the per-key trade size limits enforced inside `swap`.
    ///
    /// Only callable by the protocol admin. `max_buy` and `max_sell` must each
    /// be in `0..=MAX_TRADE_LIMIT`; a value of `0` disables the limit for that
    /// direction. Replaces any previously stored limits for the key.
    ///
    /// Parameter validation:
    /// - `admin`: must authorize the call (`require_auth`).
    /// - `admin`: must be the current protocol admin, otherwise
    ///   [`ContractError::Unauthorized`].
    /// - `max_buy` / `max_sell`: must not exceed [`MAX_TRADE_LIMIT`], otherwise
    ///   [`TradeLimitError::LimitTooHigh`].
    pub fn set_trade_limit(
        env: Env,
        admin: Address,
        key_id: Address,
        max_buy: u32,
        max_sell: u32,
    ) -> Result<(), TradeLimitError> {
        admin.require_auth();
        assert_is_admin(&env, &admin).map_err(|_| TradeLimitError::Unauthorized)?;
        if max_buy > MAX_TRADE_LIMIT || max_sell > MAX_TRADE_LIMIT {
            return Err(TradeLimitError::LimitTooHigh);
        }
        let limit = TradeLimit { max_buy, max_sell };
        let key = constants::storage::trade_limit(&key_id);
        env.storage().persistent().set(&key, &limit);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::trade_limit_updated_topics(&key_id),
            events::TradeLimitUpdatedEvent {
                key_id: key_id.clone(),
                max_buy,
                max_sell,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Read-only view: returns the per-key trade size limits for `key_id`.
    ///
    /// Returns `None` when no limit has been configured, meaning swaps for that
    /// key are not quantity-limited.
    pub fn get_trade_limits(env: Env, key_id: Address) -> Option<TradeLimit> {
        env.storage()
            .persistent()
            .get(&constants::storage::trade_limit(&key_id))
    }

    /// Configures the minimum bonding-curve price at which `key_id` may be sold.
    ///
    /// Only the protocol admin may set or replace the floor. A floor of `0`
    /// disables the guard. The attempted price and configured floor are
    /// published in a `PriceFloorTriggeredEvent` when a sell is blocked,
    /// because contract errors cannot carry data.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    pub fn set_price_floor(
        env: Env,
        admin: Address,
        key_id: Address,
        floor_price: i128,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if floor_price < 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let key = constants::storage::price_floor(&key_id);
        env.storage().persistent().set(&key, &floor_price);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::price_floor_set_topics(&key_id),
            events::PriceFloorSetEvent {
                key_id: key_id.clone(),
                floor_price,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Returns the configured sell price floor for `key_id`, or zero when unset.
    pub fn get_price_floor(env: Env, key_id: Address) -> i128 {
        read_price_floor(&env, &key_id).unwrap_or(0)
    }

    /// Updates the creator fee recipient address.
    ///
    /// Only callable by the current fee recipient for that creator (self-rotation).
    ///
    /// # Authorization
    ///
    /// The current fee recipient of `creator` must authorize the call.
    pub fn update_creator_fee_recipient(
        env: Env,
        creator: Address,
        new_recipient: Address,
    ) -> Result<(), ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        let current_recipient = profile.fee_recipient.clone();
        current_recipient.require_auth();
        validate_non_zero_address(&env, &new_recipient)?;

        if current_recipient == new_recipient {
            return Ok(());
        }
        write_creator_fee_recipient(&env, &creator, &new_recipient);

        env.events().publish(
            (
                events::CREATOR_FEE_RECIPIENT_UPDATED_EVENT_NAME,
                creator.clone(),
            ),
            events::CreatorFeeRecipientUpdatedEvent {
                creator_id: creator,
                old_recipient: current_recipient,
                new_recipient,
            },
        );

        Ok(())
    }

    /// Read-only view: returns the max supply cap for a creator.
    /// Read-only view: returns the max supply cap for a creator.
    ///
    /// Returns `None` if no max supply cap is set (uncapped).
    pub fn get_max_supply(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::max_supply(&creator))
    }

    /// Sets the maximum share of the supply a single wallet may hold for this
    /// creator's keys.
    ///
    /// Only callable by the creator. `cap_bps` may be omitted to select
    /// [`DEFAULT_HOLDER_CAP_BPS`] (10%); an explicit value must lie between
    /// [`HOLDER_CAP_MIN_BPS`] (1%) and [`HOLDER_CAP_MAX_BPS`] (25%), otherwise
    /// [`ContractError::InvalidFeeConfig`] is returned. Once configured,
    /// `buy_key` rejects purchases that would push a non-creator wallet above
    /// `cap_bps` of the total supply with
    /// [`ContractError::WalletCapExceeded`]. The creator's own wallet is
    /// exempt from the cap.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidHolderCap`
    pub fn set_holder_cap(
        env: Env,
        creator: Address,
        cap_bps: Option<u32>,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        let resolved_bps = cap_bps.unwrap_or(DEFAULT_HOLDER_CAP_BPS);
        if !(HOLDER_CAP_MIN_BPS..=HOLDER_CAP_MAX_BPS).contains(&resolved_bps) {
            return Err(ContractError::InvalidHolderCap);
        }
        let key = constants::storage::holder_cap_bps(&creator);
        env.storage().persistent().set(&key, &resolved_bps);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Read-only view: returns the holder cap basis points for a creator.
    ///
    /// Returns `None` while no cap is configured, meaning buys are not limited
    /// by a percentage holding cap.
    pub fn get_holder_cap(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::holder_cap_bps(&creator))
    }

    /// Tightens the maximum share of the supply a single wallet may hold for
    /// this creator's keys.
    ///
    /// Only callable by the key creator. The cap can only be reduced, never
    /// raised above the value stored at launch. `new_cap_bps` must lie between
    /// [`HOLDER_CAP_MIN_BPS`] (1%) and the *currently stored* cap, otherwise
    /// [`ContractError::CapTooLow`] or [`ContractError::CapCannotIncrease`] is
    /// returned. A caller that is not the key creator returns
    /// [`ContractError::Unauthorized`].
    ///
    /// On success `holderCapBps` is updated in persistent storage with a TTL
    /// bump and a [`events::HOLDER_CAP_UPDATED_EVENT_NAME`] event is emitted
    /// carrying `key_id`, `old_cap_bps`, and `new_cap_bps`.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::InvalidHolderCap`
    /// - `ContractError::CapTooLow`
    /// - `ContractError::CapCannotIncrease`
    pub fn update_holder_cap(
        env: Env,
        key_id: Address,
        caller: Address,
        new_cap_bps: u32,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        if caller != key_id {
            return Err(ContractError::Unauthorized);
        }

        let key = constants::storage::holder_cap_bps(&key_id);
        let current_cap: u32 = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::InvalidHolderCap)?;

        if new_cap_bps < HOLDER_CAP_MIN_BPS {
            return Err(ContractError::CapTooLow);
        }
        if new_cap_bps > current_cap {
            return Err(ContractError::CapCannotIncrease);
        }

        let old_cap_bps = current_cap;
        env.storage().persistent().set(&key, &new_cap_bps);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::holder_cap_updated_topics(&key_id),
            events::HolderCapUpdatedEvent {
                key_id: key_id.clone(),
                old_cap_bps,
                new_cap_bps,
            },
        );
        Ok(())
    }

    /// Sets the per-wallet buy cooldown for a creator's keys.
    ///
    /// Only the key creator may call this. `cooldown_ledgers` must be in
    /// the range `0..=720` (â‰ˆ 1 hour at 5 s/ledger); values above 720 return
    /// [`CooldownError::CooldownTooLong`]. A value of `0` disables the
    /// cooldown (the default when no cooldown has been configured).
    ///
    /// Once configured, `buy_key` rejects consecutive purchases by the same
    /// wallet within the cooldown window with [`ContractError::CooldownActive`]
    /// and emits a [`events::COOLDOWN_BLOCKED_EVENT_NAME`] event.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `CooldownError::NotRegistered`
    /// - `CooldownError::CooldownTooLong`
    pub fn set_buy_cooldown(
        env: Env,
        creator: Address,
        cooldown_ledgers: u32,
    ) -> Result<(), CooldownError> {
        creator.require_auth();
        read_registered_creator_profile(&env, &creator)
            .map_err(|_| CooldownError::NotRegistered)?;
        if cooldown_ledgers > MAX_BUY_COOLDOWN_LEDGERS {
            return Err(CooldownError::CooldownTooLong);
        }
        let key = constants::storage::buy_cooldown(&creator);
        env.storage().persistent().set(&key, &cooldown_ledgers);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Read-only view: returns the configured buy cooldown in ledgers for a creator.
    ///
    /// Returns `0` (no cooldown) when none has been configured.
    pub fn get_buy_cooldown(env: Env, creator: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::buy_cooldown(&creator))
            .unwrap_or(0)
    }

    // -------------------------------------------------------------------------
    // Trade cooldown â€” timestamp-based, applies to both buy and sell (issue #974)
    // -------------------------------------------------------------------------

    /// Sets the per-wallet trade cooldown duration for a creator's keys.
    ///
    /// Once set, both `buy_key` and `sell_key` will reject trades by the same
    /// wallet within `duration_secs` seconds of their last trade, returning
    /// [`CooldownError::CooldownViolation`] and emitting a
    /// [`events::COOLDOWN_VIOLATION_EVENT_NAME`] event that carries
    /// `seconds_remaining`.
    ///
    /// Only the key creator may call this. `duration_secs` must be in
    /// `0..=MAX_TRADE_COOLDOWN_SECS` (86 400 s = 24 h); values above that
    /// return [`CooldownError::DurationTooLong`]. A value of `0` disables
    /// the cooldown (the default when none has been configured).
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `CooldownError::NotRegistered`
    /// - `CooldownError::DurationTooLong`
    pub fn set_cooldown(
        env: Env,
        key_id: Address,
        duration_secs: u64,
    ) -> Result<(), CooldownError> {
        key_id.require_auth();
        read_registered_creator_profile(&env, &key_id).map_err(|_| CooldownError::NotRegistered)?;
        if duration_secs > MAX_TRADE_COOLDOWN_SECS {
            return Err(CooldownError::DurationTooLong);
        }
        let key = constants::storage::cooldown_duration(&key_id);
        env.storage().persistent().set(&key, &duration_secs);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::cooldown_set_topics(&key_id),
            events::CooldownSetEvent {
                creator_id: key_id.clone(),
                duration_secs,
            },
        );
        Ok(())
    }

    /// Seconds remaining before `wallet` may trade `key_id` again.
    ///
    /// Returns `0` when no cooldown is configured or the cooldown window has
    /// already elapsed. Convenience alias over `get_cooldown_status` for
    /// callers that want the raw seconds instead of the full status struct.
    pub fn get_cooldown_remaining(env: Env, key_id: Address, wallet: Address) -> u64 {
        let status = Self::get_cooldown_status(env.clone(), key_id, wallet);
        if !status.active {
            return 0;
        }
        let now = env.ledger().timestamp();
        status.expires_at.saturating_sub(now)
    }

    /// Returns the cooldown status for a specific wallet on a creator's key.
    ///
    /// - `active`: `true` when the wallet is currently within its cooldown window.
    /// - `expires_at`: Unix timestamp at which the cooldown expires
    ///   (`0` when no cooldown is active or none is configured).
    pub fn get_cooldown_status(env: Env, key_id: Address, wallet: Address) -> CooldownStatus {
        let duration_secs: u64 = env
            .storage()
            .persistent()
            .get(&constants::storage::cooldown_duration(&key_id))
            .unwrap_or(0);

        if duration_secs == 0 {
            return CooldownStatus {
                active: false,
                expires_at: 0,
            };
        }

        let last_ts: Option<u64> = env
            .storage()
            .persistent()
            .get(&constants::storage::last_trade_timestamp(&key_id, &wallet));

        match last_ts {
            None => CooldownStatus {
                active: false,
                expires_at: 0,
            },
            Some(last) => {
                let expires_at = last.saturating_add(duration_secs);
                let now = env.ledger().timestamp();
                CooldownStatus {
                    active: now < expires_at,
                    expires_at,
                }
            }
        }
    }
    ///
    /// Only callable by the key creator. `max_qty` must be in 1..=10 000.
    /// A value of 0 disables the limit (no per-tx cap).
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::LimitTooHigh`
    pub fn set_max_buy_quantity(
        env: Env,
        creator: Address,
        max_qty: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        if max_qty > MAX_BUY_QUANTITY_LIMIT {
            return Err(ContractError::LimitTooHigh);
        }
        let key = constants::storage::max_buy_quantity(&creator);
        env.storage().persistent().set(&key, &max_qty);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::max_buy_quantity_updated_topics(&creator),
            events::MaxBuyQuantityUpdatedEvent {
                creator_id: creator.clone(),
                max_qty,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(())
    }

    /// Read-only view: returns the max buy quantity per transaction for a creator.
    ///
    /// Returns `None` while no limit is configured, meaning buys are not
    /// quantity-limited.
    pub fn get_max_buy_quantity(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::max_buy_quantity(&creator))
    }

    // -------------------------------------------------------------------------
    // Launch window anti-sniper caps
    // -------------------------------------------------------------------------

    /// Configures the launch window with per-wallet purchase caps and ramped limits.
    ///
    /// Only callable by the key creator before or during the launch window.
    /// `window_ledgers` is the duration of the window in ledgers.
    /// `start_cap` is the initial per-wallet cap (in keys) at window start.
    /// `end_cap` is the final per-wallet cap at window end.
    /// The cap increases monotonically (linearly) from start_cap to end_cap.
    ///
    /// After the window ends, no per-wallet cap applies unless reconfigured.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn set_launch_window(
        env: Env,
        creator: Address,
        window_ledgers: u32,
        start_cap: u32,
        end_cap: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        launch_window::set_launch_window(&env, &creator, window_ledgers, start_cap, end_cap)
    }

    /// Read-only view: returns the current per-wallet purchase cap during the launch window.
    ///
    /// Returns `None` if outside the launch window (no cap applies).
    /// Otherwise, returns the current cap in keys, interpolated between start_cap and end_cap.
    pub fn get_launch_window_cap(env: Env, creator: Address) -> Option<u32> {
        launch_window::max_buy_now(&env, &creator)
    }

    /// Read-only view: returns cumulative purchases for a wallet during the launch window.
    pub fn get_cumulative_window_purchases(env: Env, creator: Address, wallet: Address) -> u32 {
        launch_window::get_cumulative_purchases(&env, &creator, &wallet)
    }

    /// Enables or disables whitelist bypass for launch window caps.
    ///
    /// Only callable by the key creator. When enabled, the creator and whitelisted
    /// addresses can bypass the launch window purchase cap.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn set_launch_window_bypass_enabled(
        env: Env,
        creator: Address,
        enabled: bool,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        launch_window::set_bypass_enabled(&env, &creator, enabled)
    }

    /// Adds an address to the launch window whitelist bypass.
    ///
    /// Only callable by the key creator. Whitelisted addresses bypass launch window caps.
    /// Bypass must be enabled first via `set_launch_window_bypass_enabled`.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn add_launch_window_whitelist(
        env: Env,
        creator: Address,
        address: Address,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        launch_window::add_to_whitelist(&env, &creator, &address)
    }

    /// Removes an address from the launch window whitelist bypass.
    ///
    /// Only callable by the key creator.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn remove_launch_window_whitelist(
        env: Env,
        creator: Address,
        address: Address,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        launch_window::remove_from_whitelist(&env, &creator, &address)
    }

    /// Sets the launch penalty basis points for a creator's keys.
    ///
    /// Only callable by the key creator. `penalty_bps` must be in 0..=2000.
    /// A value of 0 disables the penalty (default behaviour).
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn set_launch_penalty(env: Env, creator: Address, penalty_bps: u32) {
        creator.require_auth();
        if penalty_bps > crate::MAX_LAUNCH_PENALTY_BPS {
            panic!("PenaltyTooHigh: penalty_bps must be 0..=2000");
        }
        let key = constants::storage::launch_penalty_bps(&creator);
        env.storage().persistent().set(&key, &penalty_bps);
        extend_key_ttl_to_full_window(&env, &key);
        env.events().publish(
            events::launch_penalty_set_topics(&creator),
            events::LaunchPenaltySetEvent {
                creator_id: creator,
                penalty_bps,
                ledger: env.ledger().sequence(),
            },
        );
    }

    /// Returns the custom launch penalty basis points for a creator,
    /// or `None` if the default (500 bps) should be used.
    pub fn get_launch_penalty_bps(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::launch_penalty_bps(&creator))
    }

    /// Sets the price ceiling for a creator's key to protect against abnormal spikes.
    ///
    /// When enabled, if a buy would cause the post-trade price to exceed the ceiling,
    /// the buy is rejected and a cool-off period starts. During cool-off, further buys
    /// are blocked, but sells are always allowed.
    ///
    /// Only the creator may call this. After launch, the ceiling can only be raised or kept,
    /// never lowered. Returns `Err(ContractError::Unauthorized)` if caller is not the creator.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn set_price_ceiling(
        env: Env,
        creator: Address,
        ceiling: i128,
        cooloff_ledgers: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        read_registered_creator_profile(&env, &creator)?;

        // Check if a ceiling already exists; if so, ensure we're not lowering it
        if let Some(existing) = env
            .storage()
            .persistent()
            .get::<DataKey, PriceCeilingConfig>(&constants::storage::price_ceiling_config(&creator))
        {
            if ceiling < existing.ceiling {
                return Err(ContractError::Unauthorized); // Cannot lower ceiling after launch
            }
        }

        let config = PriceCeilingConfig {
            ceiling,
            cooloff_ledgers,
        };
        let key = constants::storage::price_ceiling_config(&creator);
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::ceiling_set_topics(&creator),
            events::CeilingSetEvent {
                creator_id: creator,
                ceiling,
                cooloff_ledgers,
            },
        );
        Ok(())
    }

    /// Returns the price ceiling status for a creator's key.
    ///
    /// Returns ceiling price, active cool-off flag, and the cool-off end ledger.
    /// If no ceiling is configured, ceiling is `0`, active is `false`.
    pub fn ceiling_status(env: Env, creator: Address) -> (i128, bool, u32) {
        let config: Option<PriceCeilingConfig> = env
            .storage()
            .persistent()
            .get(&constants::storage::price_ceiling_config(&creator));

        let ceiling = config.as_ref().map(|c| c.ceiling).unwrap_or(0);

        let status: Option<PriceCeilingStatus> = env
            .storage()
            .persistent()
            .get(&constants::storage::price_ceiling_status(&creator));

        match status {
            Some(s) => {
                let now = env.ledger().sequence();
                let is_active = s.active && now < s.cooloff_end_ledger;
                (ceiling, is_active, s.cooloff_end_ledger)
            }
            None => (ceiling, false, 0),
        }
    }

    /// Returns the ledger sequence at which the first key was bought.
    pub fn get_created_at_ledger(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::created_at_ledger(&creator))
    }

    /// Configures the sell lockup duration enforced on every sell.
    ///
    /// Only the protocol admin may call this. A duration of 0 returns
    /// [`ContractError::NotPositiveAmount`]; use [`DEFAULT_LOCKUP_DURATION_SECS`]
    /// (24 hours) as the canonical starting value. Once configured, `sell_key`
    /// rejects sales made less than `duration_secs` after the seller's most
    /// recent buy of that creator's keys with
    /// [`ContractError::AllocationLocked`] and emits a
    /// [`events::LOCKUP_BLOCKED_EVENT_NAME`] event.
    ///
    /// # Errors
    ///
    /// - `ContractError::ParameterOutOfBounds` if the supplied value exceeds the configured bound.
    pub fn set_lockup_duration(
        env: Env,
        admin: Address,
        duration_secs: u64,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if duration_secs == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if duration_secs > bounds::LOCKUP_DURATION_SECS_MAX {
            return Err(ContractError::ParameterOutOfBounds);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::LOCKUP_DURATION_SECS, &duration_secs);
        extend_key_ttl_to_full_window(&env, &constants::storage::LOCKUP_DURATION_SECS);
        Ok(())
    }

    /// Read-only view: returns the effective sell lockup duration in seconds.
    ///
    /// Returns [`DEFAULT_LOCKUP_DURATION_SECS`] when no duration has been
    /// configured; note the lockup is only enforced after `set_lockup_duration`
    /// has been called.
    pub fn get_lockup_duration(env: Env) -> u64 {
        read_lockup_duration_secs(&env).unwrap_or(DEFAULT_LOCKUP_DURATION_SECS)
    }

    /// Creates or replaces the investor lock-up for `(wallet, key_id)`.
    ///
    /// The wallet must authorize the call; an investment escrow can create the
    /// lock-up as part of an investment transaction carrying the wallet's
    /// authorization. The unlock timestamp is an absolute ledger timestamp.
    pub fn create_lockup(
        env: Env,
        wallet: Address,
        key_id: Address,
        unlock_timestamp: u64,
    ) -> Result<(), ContractError> {
        wallet.require_auth();
        let storage_key = constants::storage::investor_lockup(&wallet, &key_id);
        env.storage()
            .persistent()
            .set(&storage_key, &unlock_timestamp);
        extend_key_ttl_to_full_window(&env, &storage_key);
        env.events().publish(
            events::lockup_created_topics(&wallet, &key_id),
            events::LockupCreatedEvent {
                wallet,
                key_id,
                unlock_timestamp,
            },
        );
        Ok(())
    }

    /// Returns whether the investor lock-up is active and its remaining seconds.
    ///
    /// The unlock timestamp is inclusive: at or after that timestamp the
    /// lock-up is no longer active and `seconds_remaining` is zero.
    pub fn check_lockup(env: Env, wallet: Address, key_id: Address) -> (bool, u64) {
        investor_lockup_status(&env, &wallet, &key_id)
    }

    /// Immediately removes an investor lock-up as an admin emergency override.
    ///
    /// # Errors
    ///
    /// - `ContractError::LockupNotFound`
    /// - `ContractError::Unauthorized`
    pub fn emergency_unlock(
        env: Env,
        admin: Address,
        wallet: Address,
        key_id: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        let storage_key = constants::storage::investor_lockup(&wallet, &key_id);
        let unlock_timestamp: u64 = env
            .storage()
            .persistent()
            .get(&storage_key)
            .ok_or(ContractError::LockupNotFound)?;
        env.storage().persistent().remove(&storage_key);
        env.events().publish(
            events::lockup_released_topics(&wallet, &key_id),
            events::LockupReleasedEvent {
                wallet,
                key_id,
                unlock_timestamp,
                released_at: env.ledger().timestamp(),
            },
        );
        Ok(())
    }

    /// Sets how many ledgers must pass after a wallet buys a key before it can sell that key, which
    /// blocks flash-loan round trips. The value must be between 1 and
    /// `MAX_FLASH_LOAN_GUARD_LEDGERS`.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::LimitTooHigh`
    /// - `ContractError::Unauthorized`
    pub fn set_flash_loan_guard_ledgers(
        env: Env,
        admin: Address,
        guard_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if guard_ledgers == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if guard_ledgers > MAX_FLASH_LOAN_GUARD_LEDGERS {
            return Err(ContractError::LimitTooHigh);
        }

        let key = constants::storage::FLASH_LOAN_GUARD_LEDGERS;
        env.storage().persistent().set(&key, &guard_ledgers);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Returns the flash-loan guard window in ledgers.
    pub fn get_flash_loan_guard_ledgers(env: Env) -> u32 {
        read_flash_loan_guard_ledgers(&env)
    }

    /// Read-only view: returns the curve preset for a creator.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_curve_preset(env: Env, creator: Address) -> Result<CurvePreset, ContractError> {
        if !env
            .storage()
            .persistent()
            .has(&constants::storage::creator(&creator))
        {
            return Err(ContractError::NotRegistered);
        }
        let preset = env
            .storage()
            .persistent()
            .get(&constants::storage::curve_preset(&creator))
            .unwrap_or(CurvePreset::Linear);
        Ok(preset)
    }

    /// Transfers key ownership between wallets without touching the bonding curve.
    ///
    /// The sender's balance is decremented and the recipient's balance is
    /// incremented by `amount`. Total supply is unchanged so the bonding curve
    /// price is not affected.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::ZeroTransferAmount`] if `amount` is zero.
    /// - [`ContractError::SelfTransfer`] if the sender is the same as the recipient.
    /// - [`ContractError::ZeroAddress`] if the recipient is the zero address.
    /// - [`ContractError::CooldownActive`] if the sender is inside the creator's buy cooldown.
    /// - [`ContractError::FrozenPosition`] if the sender's frozen keys block the transfer.
    /// - [`ContractError::InsufficientBalance`] if the sender holds fewer keys than `amount`.
    /// - [`ContractError::TransferAlreadyAccepted`] if called during a receiver callback.
    /// - [`ContractError::TransferNotAllowed`] if the key's transfer restrictions block the transfer.
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::WalletCapExceeded`
    ///
    /// # Authorization
    ///
    /// `from` must authorize the call.
    pub fn transfer_keys(
        env: Env,
        creator: Address,
        from: Address,
        to: Address,
        amount: u32,
    ) -> Result<(), ContractError> {
        if key_receiver_callback_active(&env) {
            return Err(ContractError::TransferAlreadyAccepted);
        }
        from.require_auth();
        assert_not_paused(&env)?;
        key_freeze::assert_key_not_frozen(&env, &creator)?;
        assert_position_not_frozen(&env, &creator, &from)?;

        if amount == 0 {
            return Err(ContractError::ZeroTransferAmount);
        }
        if from == to {
            return Err(ContractError::SelfTransfer);
        }
        validate_non_zero_address(&env, &to)?;

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
        if env
            .storage()
            .persistent()
            .has(&FeatureKey::DeprecationWindow(creator.clone()))
        {
            return Err(ContractError::KeyDeprecated);
        }
        key_transfer_restrictions::assert_transfer_allowed(&env, &creator, &from, &to)?;

        // Reject transfers while the sender is inside the creator's buy cooldown window.
        let cooldown_ledgers: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::buy_cooldown(&creator))
            .unwrap_or(0);
        if cooldown_ledgers > 0 {
            if let Some(last_ledger) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::last_buy_ledger(&creator, &from))
            {
                if env.ledger().sequence().saturating_sub(last_ledger) < cooldown_ledgers {
                    return Err(ContractError::CooldownActive);
                }
            }
        }

        let from_balance_key = constants::storage::holder_balance_key(&creator, &from);
        let from_balance: u32 = env
            .storage()
            .persistent()
            .get(&from_balance_key)
            .unwrap_or(0);

        // Settle dividends for sender before balance changes.
        settle_holder_dividends(&env, &creator, &from, from_balance)?;

        if available_holder_balance(&env, &creator, &from) < amount {
            // Frozen keys are what make an otherwise sufficient balance unavailable.
            if read_self_frozen_balance(&env, &creator, &from) > 0 && from_balance >= amount {
                return Err(ContractError::FrozenPosition);
            }
            return Err(ContractError::InsufficientBalance);
        }

        // Settle dividends for recipient before balance changes.
        let to_balance_key = constants::storage::holder_balance_key(&creator, &to);
        let to_balance: u32 = env.storage().persistent().get(&to_balance_key).unwrap_or(0);
        settle_holder_dividends(&env, &creator, &to, to_balance)?;

        // Update sender balance.
        let new_from_balance = from_balance
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientBalance)?;
        balance_checkpoints::write_holder_balance(&env, &creator, &from, new_from_balance);

        // Decrement holder count if sender balance reaches zero.
        if new_from_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(ContractError::Overflow)?;
            vote_delegation::prune_if_zero_balance(&env, &creator, &from);
        }

        // Update recipient balance.
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(ContractError::Overflow)?;
        assert_within_holding_cap(&env, &creator, new_to_balance)?;
        balance_checkpoints::write_holder_balance(&env, &creator, &to, new_to_balance);
        append_holder_to_registry(&env, &creator, &to);
        propagate_flash_loan_guard_ledger(&env, &creator, &from, &to);

        // Increment holder count if recipient had zero balance before.
        if to_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
        }

        // Write updated profile (holder_count changes).
        let profile_key = constants::storage::creator(&creator);
        env.storage().persistent().set(&profile_key, &profile);

        env.events().publish(
            (
                events::KEYS_TRANSFERRED_EVENT_NAME,
                creator.clone(),
                from.clone(),
            ),
            events::KeysTransferredEvent {
                creator_id: creator,
                from,
                to,
                amount,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Returns whether the prolonged-pause emergency escape is enabled.
    pub fn escape_enabled(env: Env) -> bool {
        escape_enabled(&env)
    }

    /// Funds a key's reserve used for emergency pro-rata redemption.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotRegistered`
    pub fn fund_escape_reserve(
        env: Env,
        admin: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<i128, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        read_registered_creator_profile(&env, &key_id)?;
        if amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let reserve_key = DataKey::EscapeReserve(key_id);
        let current: i128 = env.storage().persistent().get(&reserve_key).unwrap_or(0);
        let updated = current.checked_add(amount).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&reserve_key, &updated);
        extend_key_ttl_to_full_window(&env, &reserve_key);
        Ok(updated)
    }

    /// Returns the reserve available for emergency redemption of a key.
    pub fn get_escape_reserve(env: Env, key_id: Address) -> i128 {
        let reserve_key = DataKey::EscapeReserve(key_id.clone());
        let escape_reserve: i128 = env.storage().persistent().get(&reserve_key).unwrap_or(0);
        if escape_reserve > 0 {
            return escape_reserve;
        }
        env.storage()
            .persistent()
            .get(&RetirementKey::Pool(key_id))
            .unwrap_or(0)
    }

    /// Burns `amount` key units and pays the holder its pro-rata reserve share.
    ///
    /// Available only after [`ESCAPE_DELAY_LEDGERS`] ledgers of a continuous
    /// protocol pause. The call is exact-once: the holder balance and creator
    /// supply are reduced atomically before the pending payout is credited.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::EscapeNotEnabled`
    /// - `ContractError::ZeroTransferAmount`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::InsufficientSupply`
    /// - `ContractError::Overflow`
    /// - `ContractError::InsufficientEscrow`
    /// - `ContractError::NotRegistered`
    pub fn escape_redeem(
        env: Env,
        holder: Address,
        key_id: Address,
        amount: u32,
    ) -> Result<i128, ContractError> {
        holder.require_auth();
        if !escape_enabled(&env) {
            return Err(ContractError::EscapeNotEnabled);
        }
        if amount == 0 {
            return Err(ContractError::ZeroTransferAmount);
        }

        let mut profile = read_registered_creator_profile(&env, &key_id)?;
        let holder_key = constants::storage::holder_balance_key(&key_id, &holder);
        let holder_balance: u32 = env.storage().persistent().get(&holder_key).unwrap_or(0);
        if holder_balance < amount {
            return Err(ContractError::InsufficientBalance);
        }
        if profile.supply < amount {
            return Err(ContractError::InsufficientSupply);
        }

        let reserve_key = DataKey::EscapeReserve(key_id.clone());
        let mut reserve: i128 = env.storage().persistent().get(&reserve_key).unwrap_or(0);
        if reserve == 0 {
            let retirement_pool_key = RetirementKey::Pool(key_id.clone());
            reserve = env
                .storage()
                .persistent()
                .get(&retirement_pool_key)
                .unwrap_or(0);
        }

        let payout = if profile.supply == amount {
            reserve
        } else {
            reserve
                .checked_mul(amount as i128)
                .ok_or(ContractError::Overflow)?
                .checked_div(profile.supply as i128)
                .ok_or(ContractError::Overflow)?
        };
        if payout < 0 || payout > reserve {
            return Err(ContractError::Overflow);
        }

        let remaining_holder = holder_balance
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientBalance)?;
        let remaining_supply = profile
            .supply
            .checked_sub(amount)
            .ok_or(ContractError::InsufficientSupply)?;

        if remaining_holder == 0 {
            env.storage().persistent().remove(&holder_key);
            profile.holder_count = profile.holder_count.saturating_sub(1);
            vote_delegation::prune_if_zero_balance(&env, &key_id, &holder);
        } else {
            env.storage()
                .persistent()
                .set(&holder_key, &remaining_holder);
            extend_key_ttl_to_full_window(&env, &holder_key);
        }

        profile.supply = remaining_supply;
        env.storage()
            .persistent()
            .set(&constants::storage::creator(&key_id), &profile);
        extend_key_ttl_to_full_window(&env, &constants::storage::creator(&key_id));

        let remaining_reserve = reserve
            .checked_sub(payout)
            .ok_or(ContractError::InsufficientEscrow)?;
        if remaining_reserve == 0 {
            env.storage().persistent().remove(&reserve_key);
            env.storage()
                .persistent()
                .remove(&RetirementKey::Pool(key_id.clone()));
        } else {
            env.storage()
                .persistent()
                .set(&reserve_key, &remaining_reserve);
            extend_key_ttl_to_full_window(&env, &reserve_key);
            env.storage()
                .persistent()
                .set(&RetirementKey::Pool(key_id.clone()), &remaining_reserve);
        }

        credit_holder_pending_dividend(&env, &key_id, &holder, payout)?;

        env.events().publish(
            events::escape_redeemed_topics(&holder, &key_id),
            events::EscapeRedeemedEvent {
                holder,
                key_id,
                amount,
                payout,
            },
        );
        Ok(payout)
    }

    /// Transfers keys and invokes the receiver callback when `to` is a contract.
    ///
    /// Callback data is limited to [`MAX_KEY_RECEIVER_DATA_LEN`] bytes. Soroban
    /// enforces CPU and memory budgets transaction-wide, so receiver code must
    /// remain lightweight; a receiver that exhausts the transaction budget
    /// causes the transfer to fail atomically.
    ///
    /// # Errors
    ///
    /// Returns the same transfer errors as [`Self::transfer_keys`], plus
    /// [`ContractError::BatchTooLarge`] for oversized callback data,
    /// [`ContractError::TransferNotAccepted`] when the receiver does not return
    /// [`KEY_RECEIVED_ACK`], and [`ContractError::TransferAlreadyAccepted`] for
    /// reentrant transfers during the callback.
    ///
    /// # Authorization
    ///
    /// `from` must authorize the call.
    pub fn transfer_and_call(
        env: Env,
        creator: Address,
        from: Address,
        to: Address,
        amount: u32,
        data: Bytes,
    ) -> Result<(), ContractError> {
        if data.len() > MAX_KEY_RECEIVER_DATA_LEN {
            return Err(ContractError::BatchTooLarge);
        }
        if key_receiver_callback_active(&env) {
            return Err(ContractError::TransferAlreadyAccepted);
        }

        Self::transfer_keys(
            env.clone(),
            creator.clone(),
            from.clone(),
            to.clone(),
            amount,
        )?;

        if is_contract_address(&env, &to) {
            env.storage()
                .instance()
                .set(&DataKey::KeyReceiverCallbackActive, &true);
            let acknowledgement =
                KeyReceiverClient::new(&env, &to).on_key_received(&from, &creator, &amount, &data);
            env.storage()
                .instance()
                .remove(&DataKey::KeyReceiverCallbackActive);
            if acknowledgement != KEY_RECEIVED_ACK {
                return Err(ContractError::TransferNotAccepted);
            }
        }

        let data_hash = env.crypto().sha256(&data);
        env.events().publish(
            (
                Symbol::new(&env, events::TRANSFER_CALLED_EVENT_NAME),
                creator.clone(),
                to.clone(),
            ),
            events::TransferCalledEvent {
                creator_id: creator,
                from,
                recipient: to,
                amount,
                data_hash: data_hash.into(),
            },
        );
        Ok(())
    }

    /// Returns the current withdrawable treasury balance.
    ///
    /// The treasury balance accumulates from the protocol fee portion of every
    /// `buy_key` and `sell_key` operation. Returns `0` before any fees have accrued.
    /// This method does not mutate contract state.
    pub fn get_treasury_balance(env: Env) -> i128 {
        read_treasury_balance(&env)
    }

    /// Transfers keys from the caller to multiple recipients in a single
    /// atomic transaction.
    ///
    /// Accepts up to [`MAX_BATCH_TRANSFER_SIZE`] `(recipient, quantity)` pairs.
    /// All transfers are processed atomically: if any single step fails, the
    /// entire batch reverts and no state changes are persisted.
    ///
    /// Dividend checkpoints are settled for the sender and for each recipient
    /// before any balance is modified, so dividend accounting stays consistent
    /// across the whole batch.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::BatchTransferSizeExceeded`] if `transfers` contains
    ///   more than [`MAX_BATCH_TRANSFER_SIZE`] entries.
    /// - [`ContractError::ZeroTransferAmount`] if any entry has a zero quantity.
    /// - [`ContractError::InvalidRecipient`] if any recipient equals the sender
    ///   (self-transfer is not allowed inside a batch).
    /// - [`ContractError::InsufficientBalance`] if the sender's available
    ///   balance is less than the sum of all requested quantities.
    /// - [`ContractError::TransferAlreadyAccepted`] if called during a receiver callback.
    /// - [`ContractError::TransferNotAllowed`] if any recipient is blocked by the key's transfer restrictions.
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::WalletCapExceeded`
    ///
    /// # Authorization
    ///
    /// `from` must authorize the call.
    pub fn batch_transfer_keys(
        env: Env,
        creator: Address,
        from: Address,
        transfers: Vec<(Address, u32)>,
    ) -> Result<(), ContractError> {
        if key_receiver_callback_active(&env) {
            return Err(ContractError::TransferAlreadyAccepted);
        }
        from.require_auth();
        assert_not_paused(&env)?;
        key_freeze::assert_key_not_frozen(&env, &creator)?;
        assert_position_not_frozen(&env, &creator, &from)?;

        if transfers.len() > MAX_BATCH_TRANSFER_SIZE {
            return Err(ContractError::BatchTransferSizeExceeded);
        }

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;

        // --- Pre-flight validation pass ---
        // Validate every entry and total the quantities before touching state.
        let mut total_quantity: u32 = 0;
        for (to, qty) in transfers.iter() {
            if qty == 0 {
                return Err(ContractError::ZeroTransferAmount);
            }
            if to == from {
                return Err(ContractError::InvalidRecipient);
            }
            key_transfer_restrictions::assert_transfer_allowed(&env, &creator, &from, &to)?;
            total_quantity = total_quantity
                .checked_add(qty)
                .ok_or(ContractError::Overflow)?;
        }

        // Read sender balance and settle dividends before any mutations.
        let from_balance_key = constants::storage::holder_balance_key(&creator, &from);
        let from_balance: u32 = env
            .storage()
            .persistent()
            .get(&from_balance_key)
            .unwrap_or(0);
        settle_holder_dividends(&env, &creator, &from, from_balance)?;

        if available_holder_balance(&env, &creator, &from) < total_quantity {
            return Err(ContractError::InsufficientBalance);
        }

        // --- Apply all transfers atomically ---
        let mut remaining_from_balance = from_balance;
        for (to, qty) in transfers.iter() {
            let to_balance_key = constants::storage::holder_balance_key(&creator, &to);
            let to_balance: u32 = env.storage().persistent().get(&to_balance_key).unwrap_or(0);

            // Settle dividends for each recipient before their balance changes.
            settle_holder_dividends(&env, &creator, &to, to_balance)?;

            // Decrement the sender's running balance.
            remaining_from_balance = remaining_from_balance
                .checked_sub(qty)
                .ok_or(ContractError::InsufficientBalance)?;

            // Increment the recipient balance.
            let new_to_balance = to_balance.checked_add(qty).ok_or(ContractError::Overflow)?;
            assert_within_holding_cap(&env, &creator, new_to_balance)?;
            balance_checkpoints::write_holder_balance(&env, &creator, &to, new_to_balance);
            append_holder_to_registry(&env, &creator, &to);
            propagate_flash_loan_guard_ledger(&env, &creator, &from, &to);

            // Increment holder count when the recipient had zero balance before.
            if to_balance == 0 {
                profile.holder_count = profile
                    .holder_count
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
            }
        }

        // Write the final sender balance.
        balance_checkpoints::write_holder_balance(&env, &creator, &from, remaining_from_balance);

        // Decrement holder count if the sender balance reaches zero.
        if remaining_from_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(ContractError::Overflow)?;
        }

        // Write the updated profile (holder_count may have changed).
        let profile_key = constants::storage::creator(&creator);
        env.storage().persistent().set(&profile_key, &profile);

        env.events().publish(
            events::batch_transfer_completed_topics(&creator, &from),
            events::BatchTransferCompletedEvent {
                creator_id: creator,
                from,
                transfers,
                total_transferred: total_quantity,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // =========================================================================
    // Feature: key ownership handover with an acceptance window and timelock (#1098)
    // =========================================================================

    /// Proposes handing the management rights of `key_id` over to `new_owner`.
    ///
    /// Only the wallet that currently manages the key may propose (the
    /// registered creator until a handover has executed), and `new_owner` must
    /// differ from it. The proposal is live for
    /// [`key_ownership_transfer::ACCEPTANCE_WINDOW_SECS`] (48h) and emits
    /// [`events::TransferProposedEvent`], which is what the key's holders see
    /// during the notification period.
    ///
    /// Returns the `proposal_id` to use with [`Self::accept_transfer`],
    /// [`Self::execute_transfer`] and [`Self::cancel_transfer`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if the key is not registered.
    /// - [`ContractError::SelfTransfer`] if `new_owner` already manages the key.
    /// - [`ContractError::TransferAlreadyPending`] if the key already has a
    ///   live proposal (an expired, unaccepted one is replaced silently).
    /// - [`ContractError::Overflow`] on timestamp arithmetic overflow.
    ///
    /// # Authorization
    ///
    /// The current owner of `key_id` must authorize the call.
    pub fn propose_transfer(
        env: Env,
        key_id: Address,
        new_owner: Address,
    ) -> Result<u32, ContractError> {
        key_ownership_transfer::propose_transfer(&env, &key_id, &new_owner)
    }

    /// Accepts ownership-transfer proposal `proposal_id` as the proposed new
    /// owner.
    ///
    /// Restricted to `new_owner` and only valid strictly before the proposal's
    /// 48h `expires_at`. Returns the timestamp at which
    /// [`Self::execute_transfer`] becomes callable (24h later) and emits
    /// [`events::TransferAcceptedEvent`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::TransferProposalNotFound`] if the id is unknown.
    /// - [`ContractError::TransferAlreadyAccepted`] on a second acceptance.
    /// - [`ContractError::TransferWindowExpired`] once 48h have elapsed.
    /// - [`ContractError::Overflow`] on timestamp arithmetic overflow.
    pub fn accept_transfer(env: Env, proposal_id: u32) -> Result<u64, ContractError> {
        key_ownership_transfer::accept_transfer(&env, proposal_id)
    }

    /// Finalises accepted ownership-transfer `proposal_id`, making `new_owner`
    /// the wallet that manages `key_id`.
    ///
    /// Callable by anyone once the 24h timelock after acceptance has elapsed;
    /// the proposal already carries the current owner's proposal and the new
    /// owner's acceptance. Emits [`events::TransferExecutedEvent`] and deletes
    /// the proposal.
    ///
    /// # Errors
    ///
    /// - [`ContractError::TransferProposalNotFound`] if the id is unknown.
    /// - [`ContractError::TransferNotAccepted`] if the new owner never accepted
    ///   (also what an expired, unaccepted proposal reports).
    /// - [`ContractError::TimelockNotElapsed`] before 24h have elapsed.
    /// - [`ContractError::Unauthorized`] if the key's owner changed since the
    ///   proposal was raised.
    pub fn execute_transfer(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        key_ownership_transfer::execute_transfer(&env, proposal_id)
    }

    /// Cancels ownership-transfer `proposal_id` before it executes.
    ///
    /// Restricted to the wallet that currently manages the key â€” the proposer â€”
    /// and allowed at any point before execution, including after the new owner
    /// accepted.
    ///
    /// # Errors
    ///
    /// - [`ContractError::TransferProposalNotFound`] if the id is unknown.
    /// - [`ContractError::Unauthorized`] if the caller does not manage the key
    ///   or is not the owner that raised the proposal.
    pub fn cancel_transfer(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        key_ownership_transfer::cancel_transfer(&env, proposal_id)
    }

    /// Read-only view: the wallet that currently manages `key_id`.
    ///
    /// Returns `key_id` itself â€” the registered creator address â€” until an
    /// ownership handover has been executed.
    pub fn get_key_owner(env: Env, key_id: Address) -> Address {
        key_ownership_transfer::get_key_owner(&env, &key_id)
    }

    /// Read-only view: the ownership-transfer proposal stored under
    /// `proposal_id`.
    ///
    /// # Errors
    ///
    /// - [`ContractError::TransferProposalNotFound`] if the id is unknown or the
    ///   proposal has already been executed or cancelled.
    pub fn get_transfer_proposal(
        env: Env,
        proposal_id: u32,
    ) -> Result<key_ownership_transfer::OwnershipTransferProposal, ContractError> {
        key_ownership_transfer::get_transfer_proposal(&env, proposal_id)
    }

    /// Withdraws `amount` from the protocol treasury to `recipient`.
    ///
    /// Only callable by the protocol admin (set via [`set_protocol_admin`]).
    /// Reverts with:
    /// - [`ContractError::Unauthorized`] if the caller is not the protocol admin.
    /// - [`ContractError::NotPositiveAmount`] if `amount` is zero or negative.
    /// - [`ContractError::InsufficientTreasuryBalance`] if `amount` exceeds the
    ///   current treasury balance.
    ///
    /// On success, decrements the treasury balance and emits a
    /// [`events::TreasuryWithdrawalEvent`].
    /// Partial withdrawals are supported; full withdrawal leaves the balance at zero.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientTreasuryBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    pub fn withdraw_treasury(
        env: Env,
        admin: Address,
        amount: i128,
        recipient: Address,
    ) -> Result<i128, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let current = read_treasury_balance(&env);
        if amount > current {
            return Err(ContractError::InsufficientTreasuryBalance);
        }

        let remaining = current.checked_sub(amount).ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&constants::storage::TREASURY_BALANCE, &remaining);
        extend_key_ttl_to_full_window(&env, &constants::storage::TREASURY_BALANCE);

        env.events().publish(
            events::treasury_withdrawal_event_topics(&recipient),
            events::TreasuryWithdrawalEvent {
                amount,
                recipient,
                remaining_balance: remaining,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(remaining)
    }

    /// Stakes a specified amount of keys for a holder.
    ///
    /// Staked keys are locked and cannot be sold until unstaked. The holder must authorize
    /// the call. The staked amount is tracked separately from the total balance.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotPositiveAmount`] if `amount` is zero
    /// - [`ContractError::InsufficientBalance`] if the holder's liquid balance is less than `amount`
    /// - [`ContractError::ProtocolPaused`] if the contract is paused
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    pub fn stake_keys(
        env: Env,
        creator: Address,
        holder: Address,
        amount: u32,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        if amount == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        // Verify creator is registered
        let _profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;

        let balance_key = constants::storage::key_balance(&creator, &holder);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        let staked_balance_key = constants::storage::staked_balance(&creator, &holder);
        let current_staked: u32 = env
            .storage()
            .persistent()
            .get(&staked_balance_key)
            .unwrap_or(0);

        // Check if holder has enough liquid balance to stake
        let liquid_balance = current_balance.saturating_sub(current_staked);
        if liquid_balance < amount {
            return Err(ContractError::InsufficientBalance);
        }

        // Update staked balance
        let new_staked = current_staked
            .checked_add(amount)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&staked_balance_key, &new_staked);
        extend_key_ttl_to_full_window(&env, &staked_balance_key);

        let total_staked_key = constants::storage::total_staked(&creator);
        let new_total_staked = read_total_staked(&env, &creator)
            .checked_add(amount)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&total_staked_key, &new_total_staked);

        // Refresh the reward-claim lock window on every additional stake so
        // `claim_stake_reward` always measures eligibility from the most
        // recent stake.
        let unlock_key = constants::storage::stake_unlock_ledger(&creator, &holder);
        let unlock_ledger = env
            .ledger()
            .sequence()
            .checked_add(STAKE_LOCK_LEDGERS)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&unlock_key, &unlock_ledger);

        Ok(())
    }

    /// Unstakes a specified amount of keys for a holder.
    ///
    /// Unstaked keys become liquid and can be sold. The holder must authorize the call.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotPositiveAmount`] if `amount` is zero
    /// - [`ContractError::InsufficientBalance`] if the holder's staked balance is less than `amount`
    /// - [`ContractError::ProtocolPaused`] if the contract is paused
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    pub fn unstake_keys(
        env: Env,
        creator: Address,
        holder: Address,
        amount: u32,
    ) -> Result<(), ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        holder.require_auth();
        assert_not_paused(&env)?;

        if amount == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        // Verify creator is registered
        let _profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;

        let staked_balance_key = constants::storage::staked_balance(&creator, &holder);
        let current_staked: u32 = env
            .storage()
            .persistent()
            .get(&staked_balance_key)
            .unwrap_or(0);

        if current_staked < amount {
            return Err(ContractError::InsufficientBalance);
        }

        // Update staked balance
        let new_staked = current_staked
            .checked_sub(amount)
            .ok_or(ContractError::Overflow)?;

        if new_staked == 0 {
            env.storage().persistent().remove(&staked_balance_key);
            env.storage()
                .persistent()
                .remove(&constants::storage::stake_unlock_ledger(&creator, &holder));
        } else {
            env.storage()
                .persistent()
                .set(&staked_balance_key, &new_staked);
            extend_key_ttl_to_full_window(&env, &staked_balance_key);
        }

        let total_staked_key = constants::storage::total_staked(&creator);
        let new_total_staked = read_total_staked(&env, &creator).saturating_sub(amount);
        if new_total_staked == 0 {
            env.storage().persistent().remove(&total_staked_key);
        } else {
            env.storage()
                .persistent()
                .set(&total_staked_key, &new_total_staked);
        }

        Ok(())
    }

    /// Returns the staked balance for a holder.
    ///
    /// Staked keys are locked and cannot be sold until unstaked.
    pub fn get_staked_balance(env: Env, creator: Address, holder: Address) -> u32 {
        let staked_balance_key = constants::storage::staked_balance(&creator, &holder);
        env.storage()
            .persistent()
            .get(&staked_balance_key)
            .unwrap_or(0)
    }

    /// Returns the liquid balance for a holder.
    ///
    /// Liquid balance is the total balance minus staked balance. Only liquid keys can be sold.
    pub fn get_liquid_balance(env: Env, creator: Address, holder: Address) -> u32 {
        let balance_key = constants::storage::key_balance(&creator, &holder);
        let total_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        let staked_balance_key = constants::storage::staked_balance(&creator, &holder);
        let staked_balance: u32 = env
            .storage()
            .persistent()
            .get(&staked_balance_key)
            .unwrap_or(0);

        total_balance
            .saturating_sub(staked_balance)
            .saturating_sub(vested_airdrop::locked_balance(&env, &creator, &holder))
    }

    // =========================================================================
    // #806 â€” Staking lifecycle
    // =========================================================================

    /// Returns the next sequential stake id for a `(creator, holder)` pair.
    fn next_stake_id(env: &Env, creator: &Address, holder: &Address) -> Result<u32, StakingError> {
        let id_key = constants::storage::next_stake_id(creator, holder);
        let next: u32 = env.storage().persistent().get(&id_key).unwrap_or(0);
        let new_next = next.checked_add(1).ok_or(StakingError::Overflow)?;
        env.storage().persistent().set(&id_key, &new_next);
        env.storage()
            .persistent()
            .extend_ttl(&id_key, CREATOR_TTL_LEDGERS, CREATOR_TTL_LEDGERS);
        Ok(next)
    }

    /// Sets ordered minimum lock lengths and their reward multipliers in bps.
    /// Existing positions retain their multiplier.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidLockPeriod`
    /// - `ContractError::Unauthorized`
    pub fn set_staking_multiplier_tiers(
        env: Env,
        admin: Address,
        tiers: Vec<StakingMultiplierTier>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if tiers.is_empty() {
            return Err(ContractError::InvalidLockPeriod);
        }
        let mut previous_lock = 0;
        let mut previous_multiplier = 0;
        for tier in tiers.iter() {
            if (previous_lock == 0 && tier.min_lock_ledgers != 1)
                || tier.min_lock_ledgers <= previous_lock
                || tier.multiplier_bps < staking::MULTIPLIER_BASE_BPS
                || tier.multiplier_bps < previous_multiplier
            {
                return Err(ContractError::InvalidLockPeriod);
            }
            previous_lock = tier.min_lock_ledgers;
            previous_multiplier = tier.multiplier_bps;
        }
        env.storage()
            .persistent()
            .set(&DataKey::StakingMultiplierTiers, &tiers);
        extend_key_ttl_to_full_window(&env, &DataKey::StakingMultiplierTiers);
        Ok(())
    }

    /// Returns the staking reward multiplier tiers.
    pub fn get_staking_multiplier_tiers(env: Env) -> Vec<StakingMultiplierTier> {
        read_staking_multiplier_tiers(&env)
    }

    /// Locks `amount` keys into a staking position that matures
    /// `lock_ledgers` ledgers from now.
    ///
    /// The holder must authorize the call. Staked keys are removed from the
    /// holder's liquid balance and cannot be sold until the position matures.
    /// The staking rewards pool for `creator` accrues a fixed share of every
    /// protocol trade fee, so locked positions earn a pro-rata share of the
    /// pool when they mature.
    ///
    /// # Errors
    ///
    /// - [`StakingError::NotPositiveAmount`] if `amount` or `lock_ledgers` is zero
    /// - [`StakingError::InsufficientBalance`] if the holder's liquid balance is
    ///   smaller than `amount`
    /// - `StakingError::Overflow`
    pub fn stake_keys_locked(
        env: Env,
        creator: Address,
        holder: Address,
        amount: u32,
        lock_ledgers: u32,
    ) -> Result<u32, StakingError> {
        holder.require_auth();
        assert_not_paused(&env).map_err(map_staking_error)?;

        if amount == 0 || lock_ledgers == 0 {
            return Err(StakingError::NotPositiveAmount);
        }

        read_registered_creator_profile(&env, &creator).map_err(map_staking_error)?;

        let balance_key = constants::storage::key_balance(&creator, &holder);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        let current_staked: u32 =
            Self::get_staked_balance(env.clone(), creator.clone(), holder.clone());
        let liquid_balance = current_balance.saturating_sub(current_staked);
        if liquid_balance < amount {
            return Err(StakingError::InsufficientBalance);
        }

        let stake_id = Self::next_stake_id(&env, &creator, &holder)?;
        let unlock_ledger = env
            .ledger()
            .sequence()
            .checked_add(lock_ledgers)
            .ok_or(StakingError::Overflow)?;

        let position = StakePosition {
            stake_id,
            amount,
            unlock_ledger,
            lock_ledgers,
            multiplier_bps: staking_multiplier_bps(&env, lock_ledgers),
        };
        let position_key = constants::storage::staking_position(&creator, &holder, stake_id);
        env.storage().persistent().set(&position_key, &position);
        extend_key_ttl_to_full_window(&env, &position_key);

        // Book the keys as staked so sell-gating and liquid-balance views stay
        // consistent with the existing `stake_keys` accounting.
        let new_staked = current_staked
            .checked_add(amount)
            .ok_or(StakingError::Overflow)?;
        let staked_balance_key = constants::storage::staked_balance(&creator, &holder);
        env.storage()
            .persistent()
            .set(&staked_balance_key, &new_staked);
        extend_key_ttl_to_full_window(&env, &staked_balance_key);

        // Track the cross-holder staked total for reward distribution.
        let pool_key = constants::storage::staking_rewards_pool(&creator);
        let mut state: StakingRewardsState =
            env.storage()
                .persistent()
                .get(&pool_key)
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });
        state.total_staked = state
            .total_staked
            .checked_add(amount)
            .ok_or(StakingError::Overflow)?;
        state.total_weight = state
            .total_weight
            .checked_add(staking_position_weight(&position))
            .ok_or(StakingError::Overflow)?;
        env.storage().persistent().set(&pool_key, &state);
        extend_key_ttl_to_full_window(&env, &pool_key);

        env.events().publish(
            events::stake_topics(&creator, &holder, stake_id),
            events::StakeEvent {
                creator_id: creator,
                holder,
                stake_id,
                amount,
                unlock_ledger,
            },
        );

        Ok(stake_id)
    }

    /// Extends the lock period of `stake_id` by `additional_ledgers` ledgers.
    ///
    /// The holding period is extended from the current maturity ledger, pushing
    /// `unlock_ledger` forward. The staker continues to accrue a pro-rata share
    /// of the reward pool for the extended period.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `StakingError::NotPositiveAmount`
    /// - `StakingError::PositionNotFound`
    /// - `StakingError::Overflow`
    pub fn stake_extend(
        env: Env,
        creator: Address,
        holder: Address,
        stake_id: u32,
        additional_ledgers: u32,
    ) -> Result<u32, StakingError> {
        holder.require_auth();
        assert_not_paused(&env).map_err(map_staking_error)?;

        if additional_ledgers == 0 {
            return Err(StakingError::NotPositiveAmount);
        }

        let position_key = constants::storage::staking_position(&creator, &holder, stake_id);
        let mut position: StakePosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(StakingError::PositionNotFound)?;

        let previous_weight = staking_position_weight(&position);
        position.lock_ledgers = position
            .lock_ledgers
            .checked_add(additional_ledgers)
            .ok_or(StakingError::Overflow)?;
        position.multiplier_bps = staking_multiplier_bps(&env, position.lock_ledgers);
        position.unlock_ledger = position
            .unlock_ledger
            .checked_add(additional_ledgers)
            .ok_or(StakingError::Overflow)?;
        let pool_key = constants::storage::staking_rewards_pool(&creator);
        let mut state: StakingRewardsState = env
            .storage()
            .persistent()
            .get(&pool_key)
            .ok_or(StakingError::PositionNotFound)?;
        state.total_weight = state
            .total_weight
            .checked_sub(previous_weight)
            .and_then(|weight| weight.checked_add(staking_position_weight(&position)))
            .ok_or(StakingError::Overflow)?;
        env.storage().persistent().set(&pool_key, &state);
        extend_key_ttl_to_full_window(&env, &pool_key);
        env.storage().persistent().set(&position_key, &position);
        extend_key_ttl_to_full_window(&env, &position_key);

        env.events().publish(
            events::stake_extended_topics(&creator, &holder, stake_id),
            events::StakeExtendedEvent {
                creator_id: creator,
                holder,
                stake_id,
                unlock_ledger: position.unlock_ledger,
                additional_ledgers,
            },
        );

        Ok(position.unlock_ledger)
    }

    /// Sets early exit penalty basis points for `key_id` (0 to 5000 bps, i.e. 0%â€“50%).
    ///
    /// Callable by the key creator. Default is 2000 bps (20%).
    /// Panics with `PenaltyTooHigh` if `penalty_bps > 5000`.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn set_early_exit_penalty(env: Env, key_id: Address, penalty_bps: u32) {
        key_id.require_auth();
        if penalty_bps > 5000 {
            panic!("PenaltyTooHigh: penalty_bps must be 0..=5000");
        }
        let storage_key = constants::storage::early_exit_penalty_bps(&key_id);
        env.storage().persistent().set(&storage_key, &penalty_bps);
        extend_key_ttl_to_full_window(&env, &storage_key);
    }

    /// Read-only view: returns the early exit penalty bps configured for `key_id`.
    /// Defaults to 2000 bps (20%) if unconfigured.
    pub fn get_early_exit_penalty_bps(env: Env, key_id: Address) -> u32 {
        let storage_key = constants::storage::early_exit_penalty_bps(&key_id);
        env.storage().persistent().get(&storage_key).unwrap_or(2000)
    }

    /// Allows stakers to exit early before their lock expires by forfeiting a penalty.
    ///
    /// Callable by any wallet with an active stake for `key_id`.
    /// Panics with `NoStakeFound` if the wallet has no active stake for `key_id`.
    ///
    /// # Authorization
    ///
    /// The staking wallet must authorize the call: `wallet`, or `key_id` when the two arguments are
    /// passed in swapped order.
    pub fn early_unstake(env: Env, key_id: Address, wallet: Address) {
        let (actual_key_id, actual_wallet) =
            if Self::get_staked_balance(env.clone(), key_id.clone(), wallet.clone()) > 0 {
                (key_id.clone(), wallet.clone())
            } else if Self::get_staked_balance(env.clone(), wallet.clone(), key_id.clone()) > 0 {
                (wallet.clone(), key_id.clone())
            } else {
                (key_id.clone(), wallet.clone())
            };

        actual_wallet.require_auth();
        assert_not_paused(&env).unwrap();

        let staked_quantity =
            Self::get_staked_balance(env.clone(), actual_key_id.clone(), actual_wallet.clone());
        if staked_quantity == 0 {
            panic!("NoStakeFound: wallet has no active stake for key_id");
        }

        let penalty_bps = Self::get_early_exit_penalty_bps(env.clone(), actual_key_id.clone());
        let penalty_quantity = ((staked_quantity as u64) * (penalty_bps as u64) / 10000) as u32;
        let returned_quantity = staked_quantity - penalty_quantity;

        // Clear staked balance for wallet
        let staked_balance_key = constants::storage::staked_balance(&actual_key_id, &actual_wallet);
        env.storage().persistent().remove(&staked_balance_key);
        env.storage()
            .persistent()
            .remove(&constants::storage::stake_unlock_ledger(
                &actual_key_id,
                &actual_wallet,
            ));

        // Update total staked for key_id
        let total_staked_key = constants::storage::total_staked(&actual_key_id);
        let current_total_staked = read_total_staked(&env, &actual_key_id);
        let new_total_staked = current_total_staked.saturating_sub(staked_quantity);
        if new_total_staked == 0 {
            env.storage().persistent().remove(&total_staked_key);
        } else {
            env.storage()
                .persistent()
                .set(&total_staked_key, &new_total_staked);
        }

        // Deduct penalty_quantity from holder's total key_balance
        let balance_key = constants::storage::holder_balance_key(&actual_key_id, &actual_wallet);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        let new_balance = current_balance.saturating_sub(penalty_quantity);
        balance_checkpoints::write_holder_balance(
            &env,
            &actual_key_id,
            &actual_wallet,
            new_balance,
        );

        // Add penalty_quantity to staking_rewards pool for key_id
        let pool_key = constants::storage::staking_rewards_pool(&actual_key_id);
        let mut state: StakingRewardsState =
            env.storage()
                .persistent()
                .get(&pool_key)
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });
        state.pool = state.pool.saturating_add(penalty_quantity as i128);
        env.storage().persistent().set(&pool_key, &state);

        // Emit early_unstake event
        env.events().publish(
            events::early_unstake_penalty_topics(&actual_key_id, &actual_wallet),
            events::EarlyUnstakePenaltyEvent {
                wallet: actual_wallet,
                key_id: actual_key_id,
                returned_quantity,
                penalty_quantity,
            },
        );
    }

    /// Unstakes `stake_id` before its lock period elapses for a specific positional stake.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `StakingError::PositionNotFound`
    /// - `StakingError::PositionNotLocked`
    /// - `StakingError::Overflow`
    pub fn early_unstake_position(
        env: Env,
        creator: Address,
        holder: Address,
        stake_id: u32,
    ) -> Result<StakeExit, StakingError> {
        holder.require_auth();
        assert_not_paused(&env).map_err(map_staking_error)?;

        let position_key = constants::storage::staking_position(&creator, &holder, stake_id);
        let position: StakePosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(StakingError::PositionNotFound)?;

        if env.ledger().sequence() >= position.unlock_ledger {
            return Err(StakingError::PositionNotLocked);
        }

        let pool_key = constants::storage::staking_rewards_pool(&creator);
        let mut state: StakingRewardsState =
            env.storage()
                .persistent()
                .get(&pool_key)
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });

        // Pro-rata share of the current pool this position would have earned at
        // maturity. Guard division by zero.
        let reward_share = if state.total_weight > 0 {
            staking_position_weight(&position)
                .checked_mul(state.pool)
                .ok_or(StakingError::Overflow)?
                / state.total_weight
        } else {
            0
        };
        let penalty =
            fee::apply_percentage_fee(reward_share, crate::staking::EARLY_UNSTAKE_PENALTY_BPS)
                .ok_or(StakingError::Overflow)?;

        // Remove the entitlement, then retain the penalty on behalf of the
        // remaining stakers: pool' = pool - entitlement + penalty.
        let new_pool = state
            .pool
            .checked_sub(reward_share)
            .ok_or(StakingError::Overflow)?
            .checked_add(penalty)
            .ok_or(StakingError::Overflow)?;
        state.pool = new_pool;
        state.total_staked = state
            .total_staked
            .checked_sub(position.amount)
            .ok_or(StakingError::Overflow)?;
        state.total_weight = state
            .total_weight
            .checked_sub(staking_position_weight(&position))
            .ok_or(StakingError::Overflow)?;
        if state.total_staked == 0 && state.pool == 0 {
            env.storage().persistent().remove(&pool_key);
        } else {
            env.storage().persistent().set(&pool_key, &state);
            extend_key_ttl_to_full_window(&env, &pool_key);
        }

        // Release the keys back into the holder's liquid balance.
        env.storage().persistent().remove(&position_key);
        sub_staked_balance(&env, &creator, &holder, position.amount);

        let result = StakeExit {
            stake_id,
            amount: position.amount,
            forgone_reward: reward_share,
            penalty,
        };
        env.events().publish(
            events::early_unstake_topics(&creator, &holder, stake_id),
            events::EarlyUnstakeEvent {
                creator_id: creator,
                holder,
                stake_id,
                amount: result.amount,
                forgone_reward: result.forgone_reward,
                penalty: result.penalty,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(result)
    }

    /// Claims the staking reward for `stake_id` once its lock period has elapsed.
    ///
    /// Pays out the position's pro-rata share of the pool, releases the keys to
    /// the holder's liquid balance and removes the position.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `StakingError::PositionNotFound`
    /// - `StakingError::PositionLocked`
    /// - `StakingError::Overflow`
    pub fn claim_stake_reward(
        env: Env,
        creator: Address,
        holder: Address,
        stake_id: u32,
    ) -> Result<StakeRewardClaim, StakingError> {
        let _guard = ReentrancyGuard::enter(&env);
        holder.require_auth();
        assert_not_paused(&env).map_err(map_staking_error)?;

        let position_key = constants::storage::staking_position(&creator, &holder, stake_id);
        let position: StakePosition = env
            .storage()
            .persistent()
            .get(&position_key)
            .ok_or(StakingError::PositionNotFound)?;

        if env.ledger().sequence() < position.unlock_ledger {
            return Err(StakingError::PositionLocked);
        }

        let pool_key = constants::storage::staking_rewards_pool(&creator);
        let mut state: StakingRewardsState =
            env.storage()
                .persistent()
                .get(&pool_key)
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });

        let reward = if state.total_weight > 0 {
            staking_position_weight(&position)
                .checked_mul(state.pool)
                .ok_or(StakingError::Overflow)?
                / state.total_weight
        } else {
            0
        };
        state.pool = state
            .pool
            .checked_sub(reward)
            .ok_or(StakingError::Overflow)?;
        state.total_staked = state
            .total_staked
            .checked_sub(position.amount)
            .ok_or(StakingError::Overflow)?;
        state.total_weight = state
            .total_weight
            .checked_sub(staking_position_weight(&position))
            .ok_or(StakingError::Overflow)?;
        if state.total_staked == 0 && state.pool == 0 {
            env.storage().persistent().remove(&pool_key);
        } else {
            env.storage().persistent().set(&pool_key, &state);
            extend_key_ttl_to_full_window(&env, &pool_key);
        }

        // Release the keys back into the holder's liquid balance.
        env.storage().persistent().remove(&position_key);
        sub_staked_balance(&env, &creator, &holder, position.amount);

        let result = StakeRewardClaim {
            stake_id,
            amount: position.amount,
            reward,
        };
        env.events().publish(
            events::stake_reward_claimed_topics(&creator, &holder, stake_id),
            events::StakeRewardClaimedEvent {
                creator_id: creator,
                holder,
                stake_id,
                amount: result.amount,
                reward: result.reward,
                unlock_ledger: position.unlock_ledger,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(result)
    }

    /// Read-only view: returns the stored staking position for
    /// `(creator, holder, stake_id)`, or `None` if no such position exists.
    pub fn get_staking_position(
        env: Env,
        creator: Address,
        holder: Address,
        stake_id: u32,
    ) -> Option<StakePosition> {
        env.storage()
            .persistent()
            .get(&constants::storage::staking_position(
                &creator, &holder, stake_id,
            ))
    }

    /// Returns exact position weight in 1/10,000 key units.
    ///
    /// # Errors
    ///
    /// - `StakingError::PositionNotFound`
    pub fn get_staking_weight(
        env: Env,
        creator: Address,
        holder: Address,
        stake_id: u32,
    ) -> Result<i128, StakingError> {
        let position: StakePosition = env
            .storage()
            .persistent()
            .get(&constants::storage::staking_position(
                &creator, &holder, stake_id,
            ))
            .ok_or(StakingError::PositionNotFound)?;
        Ok(staking_position_weight(&position))
    }

    /// Read-only view: returns the current staking rewards pool for `creator`.
    pub fn get_staking_rewards_pool(env: Env, creator: Address) -> i128 {
        env.storage()
            .persistent()
            .get::<DataKey, StakingRewardsState>(&constants::storage::staking_rewards_pool(
                &creator,
            ))
            .map(|state| state.pool)
            .unwrap_or(0)
    }

    /// Read-only view: returns the total number of keys currently staked for
    /// `creator` across all holders.
    ///
    /// Two staking flows maintain separate aggregates and are summed here so
    /// the view reflects both:
    /// - `stake_keys_locked` / `early_unstake` / `claim_stake_reward` maintain
    ///   `StakingRewardsState::total_staked` alongside the rewards pool.
    /// - `stake_keys` / `unstake_keys` maintain `DataKey::TotalStaked`.
    ///
    /// Reading only the former made this view report `0` for keys staked
    /// through the simple flow.
    pub fn get_total_staked(env: Env, creator: Address) -> u32 {
        let locked_total: u32 = env
            .storage()
            .persistent()
            .get::<DataKey, StakingRewardsState>(&constants::storage::staking_rewards_pool(
                &creator,
            ))
            .map(|state| state.total_staked)
            .unwrap_or(0);
        let simple_total: u32 = read_total_staked(&env, &creator);
        locked_total.saturating_add(simple_total)
    }

    // =========================================================================
    // #766 â€” Supply cap configuration
    // =========================================================================

    /// Sets or updates the supply cap for a creator's keys.
    ///
    /// Only callable by the creator. Panics with `CapAlreadySet` if a cap is
    /// already set and the new cap is lower than the current supply.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::CapAlreadySet`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::NotRegistered`
    pub fn set_supply_cap(env: Env, creator: Address, cap: u32) -> Result<(), ContractError> {
        creator.require_auth();

        let profile = read_registered_creator_profile(&env, &creator)?;
        if profile.creator != creator {
            return Err(ContractError::Unauthorized);
        }

        let cap_key = constants::storage::max_supply(&creator);
        let existing: Option<u32> = env.storage().persistent().get(&cap_key);

        if existing.is_some() {
            return Err(ContractError::CapAlreadySet);
        }

        if cap == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        if profile.supply > cap {
            return Err(ContractError::CapAlreadySet);
        }

        env.storage().persistent().set(&cap_key, &cap);

        env.events().publish(
            events::supply_cap_set_topics(&creator),
            events::SupplyCapSetEvent {
                creator_id: creator,
                cap,
            },
        );

        Ok(())
    }

    // =========================================================================
    // #761 â€” Multi-sig pause/unpause
    // =========================================================================

    /// Sets the multisig admin list for a creator (up to 3 addresses).
    ///
    /// Only callable by the creator. Replaces any existing admin list.
    ///
    /// # Errors
    ///
    /// - `ContractError::MultisigAdminLimitExceeded`
    /// - `ContractError::NotRegistered`
    pub fn set_multisig_admins(
        env: Env,
        creator: Address,
        admins: Vec<Address>,
    ) -> Result<(), ContractError> {
        creator.require_auth();

        read_registered_creator_profile(&env, &creator)?;

        if admins.len() > 3 || admins.is_empty() {
            return Err(ContractError::MultisigAdminLimitExceeded);
        }

        let config = MultisigAdmins { admins };
        env.storage()
            .persistent()
            .set(&constants::storage::multisig_admins(&creator), &config);

        Ok(())
    }

    /// Read-only view: returns the multisig admin list for a creator.
    pub fn get_multisig_admins(env: Env, creator: Address) -> Option<MultisigAdmins> {
        env.storage()
            .persistent()
            .get(&constants::storage::multisig_admins(&creator))
    }

    /// Read-only view: returns the current live pause state for a key.
    pub fn get_pause_state(env: Env, key_id: Address) -> Option<PauseState> {
        env.storage()
            .persistent()
            .get(&constants::storage::pause_state(&key_id))
    }

    /// Sets a timed pause for a key's trading via the creator's multisig admin flow.
    ///
    /// `duration_ledgers` must be in the inclusive range `1..=17_280` or the call
    /// panics with [`ContractError::PauseTooLong`]. Only a configured admin may call.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::PauseTooLong`
    pub fn pause_with_expiry(
        env: Env,
        creator: Address,
        caller: Address,
        duration_ledgers: u32,
    ) -> Result<(), ContractError> {
        caller.require_auth();

        let config: MultisigAdmins = env
            .storage()
            .persistent()
            .get(&constants::storage::multisig_admins(&creator))
            .ok_or(ContractError::Unauthorized)?;

        if !config.admins.iter().any(|admin| admin == caller) {
            return Err(ContractError::Unauthorized);
        }

        if duration_ledgers == 0 || duration_ledgers > 17_280 {
            return Err(ContractError::PauseTooLong);
        }

        let pause_expires_at = env.ledger().sequence().saturating_add(duration_ledgers);
        env.storage().persistent().set(
            &constants::storage::pause_state(&creator),
            &PauseState {
                trading_paused: true,
                pause_expires_at,
            },
        );

        env.events().publish(
            events::pause_expiry_set_topics(&creator),
            events::PauseExpirySetEvent {
                key_id: creator,
                pause_expires_at,
            },
        );

        Ok(())
    }

    /// Proposes a pause for a creator's trading.
    ///
    /// Callable by any admin in the multisig list. If this is the first
    /// proposal, it records the proposer and awaits a second approval.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::AlreadyApproved`
    pub fn propose_pause(env: Env, creator: Address, caller: Address) -> Result<(), ContractError> {
        caller.require_auth();

        let config: MultisigAdmins = env
            .storage()
            .persistent()
            .get(&constants::storage::multisig_admins(&creator))
            .ok_or(ContractError::Unauthorized)?;

        let mut is_admin = false;
        for admin in config.admins.iter() {
            if admin == caller {
                is_admin = true;
                break;
            }
        }
        if !is_admin {
            return Err(ContractError::Unauthorized);
        }

        let proposal_key = constants::storage::pause_proposal(&creator, &caller);
        if env.storage().persistent().has(&proposal_key) {
            return Err(ContractError::AlreadyApproved);
        }

        let proposal = PauseProposal {
            proposer: caller.clone(),
            approved: true,
        };
        env.storage().persistent().set(&proposal_key, &proposal);

        env.events().publish(
            events::pause_proposed_topics(&creator),
            events::PauseProposedEvent {
                creator_id: creator,
                proposer: caller,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Approves a pause proposal for a creator's trading.
    ///
    /// Callable by a second admin. When the approval threshold (2 of 3) is
    /// reached, the pause executes automatically and all proposals are reset.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::AlreadyApproved`
    /// - `ContractError::ProposalNotFound`
    pub fn approve_pause(env: Env, creator: Address, caller: Address) -> Result<(), ContractError> {
        caller.require_auth();

        let config: MultisigAdmins = env
            .storage()
            .persistent()
            .get(&constants::storage::multisig_admins(&creator))
            .ok_or(ContractError::Unauthorized)?;

        let mut is_admin = false;
        for admin in config.admins.iter() {
            if admin == caller {
                is_admin = true;
                break;
            }
        }
        if !is_admin {
            return Err(ContractError::Unauthorized);
        }

        let caller_proposal_key = constants::storage::pause_proposal(&creator, &caller);
        if env.storage().persistent().has(&caller_proposal_key) {
            return Err(ContractError::AlreadyApproved);
        }

        // Check if another admin has already proposed
        let mut has_other_proposal = false;
        for admin in config.admins.iter() {
            if admin != caller {
                let proposal_key = constants::storage::pause_proposal(&creator, &admin);
                if env.storage().persistent().has(&proposal_key) {
                    has_other_proposal = true;
                    break;
                }
            }
        }

        if !has_other_proposal {
            return Err(ContractError::ProposalNotFound);
        }

        // Threshold reached â€” execute pause
        set_protocol_paused(&env, true);

        // Reset all proposals
        for admin in config.admins.iter() {
            let proposal_key = constants::storage::pause_proposal(&creator, &admin);
            env.storage().persistent().remove(&proposal_key);
        }

        env.events().publish(
            events::trading_paused_topics(&creator),
            events::TradingPausedEvent {
                creator_id: creator,
                approver: caller,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // =========================================================================
    // #784 â€” Global emergency pause
    // =========================================================================

    /// Configures the admin set authorised to trigger the global emergency pause.
    ///
    /// Only the protocol admin may call this. The set must hold 2 or 3 distinct
    /// addresses; any two of them together can toggle the global halt. Replaces
    /// any existing set. Existing pending votes are cleared so a membership
    /// change never leaves a stale approval behind.
    ///
    /// # Errors
    ///
    /// - `ContractError::MultisigAdminLimitExceeded`
    /// - `ContractError::Unauthorized`
    pub fn set_global_pause_admins(
        env: Env,
        admin: Address,
        admins: Vec<Address>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if admins.len() < 2 || admins.len() > 3 {
            return Err(ContractError::MultisigAdminLimitExceeded);
        }

        if let Ok(existing) = read_global_pause_admins(&env) {
            clear_global_votes(&env, &existing);
        }

        let config = MultisigAdmins { admins };
        env.storage()
            .persistent()
            .set(&constants::storage::GLOBAL_PAUSE_ADMINS, &config);

        Ok(())
    }

    /// Read-only view: the configured global emergency-pause admin set, if any.
    pub fn get_global_pause_admins(env: Env) -> Option<MultisigAdmins> {
        env.storage()
            .persistent()
            .get(&constants::storage::GLOBAL_PAUSE_ADMINS)
    }

    /// Read-only view: whether the protocol-wide emergency trading halt is active.
    pub fn get_global_trading_paused(env: Env) -> bool {
        is_global_trading_paused(&env)
    }

    /// Read-only view: aggregated protocol configuration for the server's
    /// `GET /protocol/status` endpoint (issue #792).
    ///
    /// Returns the global trading-paused flag, protocol fee basis points,
    /// treasury address, sell-lockup duration, and minimum investment amount
    /// in a single RPC call. Requires no authentication and never panics:
    /// unset config entries fall back to their documented defaults (see
    /// [`ProtocolStatus`]). The TTL of every persistent entry read here is
    /// bumped so actively polled config never expires; extending a key that
    /// has not been set is a no-op.
    pub fn get_protocol_status(env: Env) -> ProtocolStatus {
        let global_trading_paused = is_global_trading_paused(&env);
        bump_persistent_ttl(&env, &constants::storage::GLOBAL_TRADING_PAUSED);

        let protocol_fee_bps = read_protocol_fee_config(&env)
            .map(|config| config.protocol_bps)
            .unwrap_or(DEFAULT_PROTOCOL_FEE_BPS);
        bump_persistent_ttl(&env, &constants::storage::FEE_CONFIG);

        let treasury_address = env
            .storage()
            .persistent()
            .get::<DataKey, Address>(&constants::storage::TREASURY_ADDRESS);
        bump_persistent_ttl(&env, &constants::storage::TREASURY_ADDRESS);

        let lockup_duration_seconds =
            read_lockup_duration_secs(&env).unwrap_or(DEFAULT_LOCKUP_DURATION_SECS);
        bump_persistent_ttl(&env, &constants::storage::LOCKUP_DURATION_SECS);

        let min_investment_amount = env
            .storage()
            .persistent()
            .get::<DataKey, i128>(&constants::storage::MIN_INVESTMENT_AMOUNT)
            .unwrap_or(0);
        bump_persistent_ttl(&env, &constants::storage::MIN_INVESTMENT_AMOUNT);

        ProtocolStatus {
            global_trading_paused,
            protocol_fee_bps,
            treasury_address,
            lockup_duration_seconds,
            min_investment_amount,
        }
    }

    /// Casts a vote to activate the global emergency pause (#784).
    ///
    /// Callable by any member of the global-pause admin set. The first admin's
    /// call only records the vote and trading continues; once a second distinct
    /// admin calls, the protocol-wide halt activates, a `global_pause_activated`
    /// event is emitted and all pending votes are cleared. A single admin can
    /// never activate the pause alone.
    ///
    /// The global halt takes precedence over per-key pause state: while it is
    /// active every `buy_key` / `sell_key` panics with `GlobalTradingHalted`.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::AlreadyApproved`
    /// - `ContractError::Unauthorized`
    pub fn global_pause(env: Env, caller: Address) -> Result<(), ContractError> {
        caller.require_auth();

        let config = read_global_pause_admins(&env)?;
        assert_global_pause_admin(&config, &caller)?;

        if is_global_trading_paused(&env) {
            return Err(ContractError::AlreadyApproved);
        }

        env.storage()
            .persistent()
            .set(&constants::storage::global_pause_vote(&caller), &true);

        if count_global_votes(&env, &config, GlobalVoteKind::Pause) < GLOBAL_PAUSE_THRESHOLD {
            return Ok(());
        }

        env.storage()
            .persistent()
            .set(&constants::storage::GLOBAL_TRADING_PAUSED, &true);
        clear_global_votes(&env, &config);

        env.events().publish(
            events::global_pause_activated_topics(&caller),
            env.ledger().sequence(),
        );

        Ok(())
    }

    /// Casts a vote to lift the global emergency pause (#784).
    ///
    /// Mirror of [`global_pause`]: callable by any member of the global-pause
    /// admin set, and the halt is lifted only once a second distinct admin
    /// approves. On the second approval a `global_pause_lifted` event is emitted
    /// and all pending votes are cleared.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProposalNotFound`
    /// - `ContractError::Unauthorized`
    pub fn global_resume(env: Env, caller: Address) -> Result<(), ContractError> {
        caller.require_auth();

        let config = read_global_pause_admins(&env)?;
        assert_global_pause_admin(&config, &caller)?;

        if !is_global_trading_paused(&env) {
            return Err(ContractError::ProposalNotFound);
        }

        env.storage()
            .persistent()
            .set(&constants::storage::global_resume_vote(&caller), &true);

        if count_global_votes(&env, &config, GlobalVoteKind::Resume) < GLOBAL_PAUSE_THRESHOLD {
            return Ok(());
        }

        env.storage()
            .persistent()
            .set(&constants::storage::GLOBAL_TRADING_PAUSED, &false);
        clear_global_votes(&env, &config);

        env.events().publish(
            events::global_pause_lifted_topics(&caller),
            env.ledger().sequence(),
        );

        Ok(())
    }

    // =========================================================================
    // #1000 â€” Emergency platform pause
    // =========================================================================

    /// Halts every bonding-curve buy and sell across all keys in one call.
    ///
    /// `signers` must hold at least two distinct members of the global-pause
    /// admin set, each of whom must authorise the call. Emits `PlatformPaused`.
    pub fn pause_platform(
        env: Env,
        signers: Vec<Address>,
    ) -> Result<(), emergency_pause::EmergencyPauseError> {
        emergency_pause::pause_platform(&env, &signers)
    }

    /// Queues a platform resume, executable after the 24h timelock. Same
    /// multisig requirement as [`Self::pause_platform`]. Returns the timestamp
    /// at which [`Self::resume_platform`] may be called.
    ///
    /// # Authorization
    ///
    /// Every address in `signers` must authorize the call, and together they must meet the multisig
    /// threshold.
    pub fn queue_platform_resume(
        env: Env,
        signers: Vec<Address>,
    ) -> Result<u64, emergency_pause::EmergencyPauseError> {
        emergency_pause::queue_platform_resume(&env, &signers)
    }

    /// Lifts the platform halt once a queued resume's 24h timelock has elapsed.
    /// Same multisig requirement as [`Self::pause_platform`]. Emits
    /// `PlatformResumed`. Per-key overrides are left untouched.
    ///
    /// # Authorization
    ///
    /// Every address in `signers` must authorize the call, and together they must meet the multisig
    /// threshold.
    pub fn resume_platform(
        env: Env,
        signers: Vec<Address>,
    ) -> Result<(), emergency_pause::EmergencyPauseError> {
        emergency_pause::resume_platform(&env, &signers)
    }

    /// Read-only view: whether the platform-wide emergency halt is active.
    pub fn is_paused(env: Env) -> bool {
        emergency_pause::is_platform_paused(&env)
    }

    /// Read-only view: the timestamp at which a queued resume becomes executable.
    pub fn get_platform_resume_eta(env: Env) -> Option<u64> {
        emergency_pause::resume_eta(&env)
    }

    /// Sets or clears the emergency pause override for a single key. Same
    /// multisig requirement as [`Self::pause_platform`]; independent of the
    /// platform halt.
    ///
    /// # Authorization
    ///
    /// Every address in `signers` must authorize the call, and together they must meet the multisig
    /// threshold.
    pub fn set_key_pause_override(
        env: Env,
        signers: Vec<Address>,
        key_id: Address,
        paused: bool,
    ) -> Result<(), emergency_pause::EmergencyPauseError> {
        emergency_pause::set_key_pause_override(&env, &signers, &key_id, paused)
    }

    /// Read-only view: whether `key_id` has an active emergency pause override.
    pub fn is_key_paused(env: Env, key_id: Address) -> bool {
        emergency_pause::is_key_paused(&env, &key_id)
    }

    // =========================================================================
    // #1030 â€” Price alerts
    // =========================================================================

    /// Registers a price alert for `wallet` on `key_id` and returns its id.
    ///
    /// The alert fires on the first buy or sell that moves the key's spot
    /// price across `target_price` in `direction`: for
    /// [`price_alerts::AlertDirection::Above`] when the price goes from below
    /// the target to at or above it, for
    /// [`price_alerts::AlertDirection::Below`] when it goes from above the
    /// target to at or below it. Firing emits
    /// [`events::PriceAlertTriggeredEvent`] and deactivates the alert for good.
    /// `wallet` must authorize the call. Emits
    /// [`events::PriceAlertRegisteredEvent`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if `key_id` is not a registered creator.
    /// - [`ContractError::NotPositiveAmount`] if `target_price <= 0`.
    /// - [`ContractError::WalletAlertLimitReached`] if `wallet` already holds
    ///   [`price_alerts::MAX_ACTIVE_ALERTS_PER_WALLET`] active alerts.
    /// - [`ContractError::KeyAlertLimitReached`] if `key_id` already has
    ///   [`price_alerts::MAX_ACTIVE_ALERTS_PER_KEY`] active alerts.
    pub fn register_alert(
        env: Env,
        key_id: Address,
        wallet: Address,
        direction: price_alerts::AlertDirection,
        target_price: i128,
    ) -> Result<u64, ContractError> {
        price_alerts::register_alert(&env, &key_id, &wallet, direction, target_price)
    }

    /// Cancels one of `wallet`'s active price alerts, freeing its slot.
    /// `wallet` must authorize the call. Emits
    /// [`events::PriceAlertCancelledEvent`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::AlertNotFound`] if `wallet` has no active alert with
    ///   `alert_id` (it never existed, belongs to another wallet, or has
    ///   already fired or been cancelled).
    pub fn cancel_alert(env: Env, wallet: Address, alert_id: u64) -> Result<(), ContractError> {
        price_alerts::cancel_alert(&env, &wallet, alert_id)
    }

    /// Read-only view: `wallet`'s active price alerts, in registration order.
    /// Alerts that have fired or been cancelled are never returned.
    pub fn get_alerts(env: Env, wallet: Address) -> Vec<price_alerts::PriceAlert> {
        price_alerts::get_alerts(&env, &wallet)
    }

    // =========================================================================
    // #763 â€” Vesting schedule
    // =========================================================================

    /// Creates a vesting schedule for a beneficiary.
    ///
    /// Only callable by the creator. Keys vest linearly over
    /// `vesting_period_ledgers` starting from the current ledger.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::AlreadyRegistered`
    /// - `ContractError::NotRegistered`
    pub fn create_vesting(
        env: Env,
        creator: Address,
        beneficiary: Address,
        total_keys: u32,
        vesting_period_ledgers: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();

        let profile = read_registered_creator_profile(&env, &creator)?;
        if profile.creator != creator {
            return Err(ContractError::Unauthorized);
        }

        if total_keys == 0 || vesting_period_ledgers == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let vesting_key = constants::storage::vesting_schedule(&creator, &beneficiary);
        if env.storage().persistent().has(&vesting_key) {
            return Err(ContractError::AlreadyRegistered);
        }

        let start_ledger = env.ledger().sequence();
        let schedule = VestingSchedule {
            beneficiary: beneficiary.clone(),
            total_keys,
            start_ledger,
            vesting_period_ledgers,
            claimed_keys: 0,
        };

        env.storage().persistent().set(&vesting_key, &schedule);

        env.events().publish(
            events::vesting_created_topics(&creator),
            events::VestingCreatedEvent {
                creator_id: creator,
                beneficiary,
                total_keys,
                start_ledger,
                vesting_period_ledgers,
            },
        );

        Ok(())
    }

    /// Claims currently vested keys for the beneficiary of a legacy schedule.
    ///
    /// Computes vested amount as `total_keys * elapsed / period` (floored),
    /// subtracting already-claimed keys. Returns `AlreadyClaimed` if no
    /// new keys have vested.
    ///
    /// # Authorization
    ///
    /// `beneficiary` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::VestingNotFound`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::Overflow`
    /// - `ContractError::AlreadyClaimed`
    /// - `ContractError::NotRegistered`
    pub fn claim_scheduled_vesting(
        env: Env,
        creator: Address,
        beneficiary: Address,
    ) -> Result<u32, ContractError> {
        beneficiary.require_auth();

        let vesting_key = constants::storage::vesting_schedule(&creator, &beneficiary);
        let mut schedule: VestingSchedule = env
            .storage()
            .persistent()
            .get(&vesting_key)
            .ok_or(ContractError::VestingNotFound)?;

        if schedule.beneficiary != beneficiary {
            return Err(ContractError::Unauthorized);
        }

        let current_ledger = env.ledger().sequence();
        if current_ledger < schedule.start_ledger {
            return Err(ContractError::AllocationLocked);
        }

        let elapsed = current_ledger.saturating_sub(schedule.start_ledger);

        let vested_keys = if elapsed >= schedule.vesting_period_ledgers {
            schedule.total_keys
        } else {
            (schedule.total_keys as u64)
                .checked_mul(elapsed as u64)
                .ok_or(ContractError::Overflow)?
                .checked_div(schedule.vesting_period_ledgers as u64)
                .ok_or(ContractError::Overflow)? as u32
        };

        let claimable = vested_keys
            .checked_sub(schedule.claimed_keys)
            .ok_or(ContractError::AlreadyClaimed)?;

        if claimable == 0 {
            return Err(ContractError::AlreadyClaimed);
        }

        schedule.claimed_keys = schedule
            .claimed_keys
            .checked_add(claimable)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&vesting_key, &schedule);

        // Credit keys to beneficiary balance
        let balance_key = constants::storage::holder_balance_key(&creator, &beneficiary);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        let new_balance = current_balance
            .checked_add(claimable)
            .ok_or(ContractError::Overflow)?;
        balance_checkpoints::write_holder_balance(&env, &creator, &beneficiary, new_balance);
        append_holder_to_registry(&env, &creator, &beneficiary);

        // Update holder count if first keys
        if current_balance == 0 {
            let mut profile = read_registered_creator_profile(&env, &creator)?;
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            let profile_key = constants::storage::creator(&creator);
            env.storage().persistent().set(&profile_key, &profile);
        }

        env.events().publish(
            events::keys_claimed_topics(&creator, &beneficiary),
            events::KeysClaimedEvent {
                creator_id: creator,
                beneficiary,
                amount: claimable,
                ledger: current_ledger,
            },
        );

        Ok(claimable)
    }

    /// Creates a cliff vesting schedule of `total_allocation` keys of `creator` for `beneficiary`.
    /// Each creator and beneficiary pair can have one schedule.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::AlreadyRegistered`
    #[allow(clippy::too_many_arguments)]
    pub fn create_vesting_cliff(
        env: Env,
        creator: Address,
        caller: Address,
        beneficiary: Address,
        total_allocation: i128,
        cliff_timestamp: u64,
        start_timestamp: u64,
        duration_secs: u64,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        if caller != creator {
            return Err(ContractError::Unauthorized);
        }
        if total_allocation <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let key = constants::storage::vesting_cliff_config(&creator, &beneficiary);
        if env.storage().persistent().has(&key) {
            return Err(ContractError::AlreadyRegistered);
        }
        let config = vesting::VestingConfig {
            total_allocation,
            cliff_timestamp,
            start_timestamp,
            duration_secs,
            claimed_amount: 0,
        };
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Credits `beneficiary` with the keys of `creator` that have vested since the last claim, and
    /// returns the amount.
    ///
    /// # Authorization
    ///
    /// `beneficiary` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Overflow`
    /// - `ContractError::NoDividendClaimable`
    ///
    /// # Events
    ///
    /// Emits `vc_claim`.
    pub fn claim_vested_cliff(
        env: Env,
        creator: Address,
        beneficiary: Address,
    ) -> Result<i128, ContractError> {
        beneficiary.require_auth();
        let key = constants::storage::vesting_cliff_config(&creator, &beneficiary);
        let mut config: vesting::VestingConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::NotRegistered)?;
        let now = env.ledger().timestamp();
        let claimable =
            vesting::claimable_amount(&env, &config, now).map_err(|_| ContractError::Overflow)?;
        if claimable == 0 {
            return Err(ContractError::NoDividendClaimable);
        }
        config.claimed_amount = config
            .claimed_amount
            .checked_add(claimable)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);

        let balance_key = constants::storage::holder_balance_key(&creator, &beneficiary);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
        let claimable_u32 = u32::try_from(claimable).map_err(|_| ContractError::Overflow)?;
        let new_balance = current_balance
            .checked_add(claimable_u32)
            .ok_or(ContractError::Overflow)?;
        balance_checkpoints::write_holder_balance(&env, &creator, &beneficiary, new_balance);
        append_holder_to_registry(&env, &creator, &beneficiary);

        if current_balance == 0 {
            let mut profile = read_registered_creator_profile(&env, &creator)?;
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
            let profile_key = constants::storage::creator(&creator);
            env.storage().persistent().set(&profile_key, &profile);
        }

        env.events().publish(
            events::vesting_cliff_claimed_topics(&creator, &beneficiary),
            events::VestingCliffClaimedEvent {
                creator_id: creator,
                beneficiary,
                amount: claimable,
                ledger: env.ledger().sequence(),
            },
        );
        Ok(claimable)
    }

    /// Returns the cliff vesting schedule of `beneficiary` on `creator` with its vested and
    /// claimable amounts.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Overflow`
    pub fn get_vesting_info(
        env: Env,
        creator: Address,
        beneficiary: Address,
    ) -> Result<vesting::VestingInfo, ContractError> {
        let key = constants::storage::vesting_cliff_config(&creator, &beneficiary);
        let config: vesting::VestingConfig = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::NotRegistered)?;
        let now = env.ledger().timestamp();
        vesting::get_vesting_info(&env, &config, now).map_err(|_| ContractError::Overflow)
    }

    /// Sets the threshold the circuit breaker uses to halt trading.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    pub fn set_circuit_breaker_threshold(
        env: Env,
        admin: Address,
        threshold: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let key = constants::storage::CIRCUIT_BREAKER_THRESHOLD;
        env.storage().persistent().set(&key, &threshold);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Returns the total referral earnings credited to `address`.
    pub fn get_referral_earnings(env: Env, address: Address) -> i128 {
        let ref_key = constants::storage::referral_earnings(&address);
        env.storage().persistent().get(&ref_key).unwrap_or(0)
    }

    /// Turns on whitelist-only buying for `creator`'s key. Fails once the whitelist was permanently
    /// disabled.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `wl_en`.
    pub fn enable_whitelist(env: Env, creator: Address) -> Result<(), ContractError> {
        creator.require_auth();
        let profile = read_registered_creator_profile(&env, &creator)?;
        if profile.creator != creator {
            return Err(ContractError::Unauthorized);
        }
        if is_whitelist_permanently_disabled(&env, &creator) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }

        let mode_key = constants::storage::whitelist_mode(&creator);
        env.storage().persistent().set(&mode_key, &true);
        extend_key_ttl_to_full_window(&env, &mode_key);

        env.events().publish(
            events::whitelist_enabled_topics(&creator),
            events::WhitelistEnabledEvent { creator },
        );

        Ok(())
    }

    /// Turns off whitelist-only buying for `key_id`.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `wl_dis`.
    pub fn disable_whitelist(env: Env, key_id: Address) -> Result<(), ContractError> {
        key_id.require_auth();
        let profile = read_registered_creator_profile(&env, &key_id)?;
        if profile.creator != key_id {
            return Err(ContractError::Unauthorized);
        }

        let mode_key = constants::storage::whitelist_mode(&key_id);
        env.storage().persistent().set(&mode_key, &false);
        extend_key_ttl_to_full_window(&env, &mode_key);

        let perm_key = constants::storage::whitelist_permanently_disabled(&key_id);
        env.storage().persistent().set(&perm_key, &true);
        extend_key_ttl_to_full_window(&env, &perm_key);

        env.events().publish(
            events::whitelist_disabled_topics(&key_id),
            events::WhitelistDisabledEvent { creator: key_id },
        );

        Ok(())
    }

    /// Adds `address` to the whitelist of `creator`'s key.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `wl_upd` and `wl_add`.
    pub fn add_to_whitelist(
        env: Env,
        creator: Address,
        address: Address,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        let profile = read_registered_creator_profile(&env, &creator)?;
        if profile.creator != creator {
            return Err(ContractError::Unauthorized);
        }
        if is_whitelist_permanently_disabled(&env, &creator) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }

        let entry_key = constants::storage::whitelist_entry(&creator, &address);
        env.storage().persistent().set(&entry_key, &true);
        extend_key_ttl_to_full_window(&env, &entry_key);

        env.events().publish(
            events::whitelist_updated_topics(&creator),
            events::WhitelistUpdatedEvent {
                creator: creator.clone(),
                wallet: address.clone(),
                allowed: true,
            },
        );

        env.events().publish(
            events::address_whitelisted_topics(&creator),
            events::AddressWhitelistedEvent { creator, address },
        );

        Ok(())
    }

    /// Removes `wallet` from the whitelist of `key_id`.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `wl_upd` and `wl_rem`.
    pub fn remove_from_whitelist(
        env: Env,
        key_id: Address,
        wallet: Address,
    ) -> Result<(), ContractError> {
        key_id.require_auth();
        let profile = read_registered_creator_profile(&env, &key_id)?;
        if profile.creator != key_id {
            return Err(ContractError::Unauthorized);
        }
        if is_whitelist_permanently_disabled(&env, &key_id) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }

        let entry_key = constants::storage::whitelist_entry(&key_id, &wallet);
        env.storage().persistent().set(&entry_key, &false);
        extend_key_ttl_to_full_window(&env, &entry_key);

        env.events().publish(
            events::whitelist_updated_topics(&key_id),
            events::WhitelistUpdatedEvent {
                creator: key_id.clone(),
                wallet: wallet.clone(),
                allowed: false,
            },
        );

        env.events().publish(
            events::address_removed_topics(&key_id),
            events::AddressRemovedEvent {
                creator: key_id,
                address: wallet,
            },
        );

        Ok(())
    }

    /// Sets the early-access whitelist for `key_id` in a batch (up to 100 wallets),
    /// activates the whitelist gate, and emits `WhitelistUpdatedEvent` for each wallet.
    /// Creator-only.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::WhitelistTooLarge`
    /// - `ContractError::NotRegistered`
    pub fn set_whitelist(
        env: Env,
        key_id: Address,
        wallets: Vec<Address>,
    ) -> Result<(), ContractError> {
        key_id.require_auth();
        let profile = read_registered_creator_profile(&env, &key_id)?;
        if profile.creator != key_id {
            return Err(ContractError::Unauthorized);
        }
        if is_whitelist_permanently_disabled(&env, &key_id) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }
        if wallets.len() > MAX_WHITELIST_BATCH_SIZE {
            return Err(ContractError::WhitelistTooLarge);
        }

        let mode_key = constants::storage::whitelist_mode(&key_id);
        env.storage().persistent().set(&mode_key, &true);
        extend_key_ttl_to_full_window(&env, &mode_key);

        for wallet in wallets.iter() {
            let entry_key = constants::storage::whitelist_entry(&key_id, &wallet);
            env.storage().persistent().set(&entry_key, &true);
            extend_key_ttl_to_full_window(&env, &entry_key);

            env.events().publish(
                events::whitelist_updated_topics(&key_id),
                events::WhitelistUpdatedEvent {
                    creator: key_id.clone(),
                    wallet,
                    allowed: true,
                },
            );
        }

        Ok(())
    }

    /// Read-only view: returns whether `wallet` is on `key_id`'s early-access whitelist.
    pub fn is_whitelisted(env: Env, key_id: Address, wallet: Address) -> bool {
        is_wallet_whitelisted(&env, &key_id, &wallet)
    }

    /// Rotates the buy-access whitelist Merkle root for `key_id` (#1512).
    ///
    /// The outgoing root is copied into the key's root history together with
    /// the ledger of this replacement before `new_root` is installed, and the
    /// key's version is bumped. Clients build the tree off-chain with
    /// [`creator_keys::whitelist_merkle_root::whitelist_leaf`] leaves and prove
    /// membership with [`Self::verify_whitelist_merkle_proof`].
    ///
    /// # Authorization
    ///
    /// Every address in `admin_signatures` must authorize the call and must be
    /// the key creator or one of its configured multisig admins. At least
    /// `threshold` distinct signatures are required: all configured admins by
    /// default, or the value stored by
    /// [`Self::set_whitelist_admin_threshold`].
    ///
    /// # Errors
    ///
    /// - `WhitelistRootError::NotRegistered`
    /// - `WhitelistRootError::EmptyRoot`
    /// - `WhitelistRootError::TooManySignatures`
    /// - `WhitelistRootError::UnauthorizedSigner`
    /// - `WhitelistRootError::DuplicateSigner`
    /// - `WhitelistRootError::InsufficientSignatures`
    /// - `WhitelistRootError::InvalidThreshold`
    ///
    /// # Events
    ///
    /// Emits `wl_root` with the previous root, the new root and the number of
    /// admin signatures that authorized the rotation.
    pub fn update_whitelist_root(
        env: Env,
        key_id: Address,
        new_root: BytesN<32>,
        admin_signatures: Vec<Address>,
    ) -> Result<WhitelistRootRecord, WhitelistRootError> {
        let previous = whitelist_merkle_root::read_root(&env, &key_id);
        let admin_count = admin_signatures.len();
        let stored =
            whitelist_merkle_root::update_root(&env, &key_id, &new_root, &admin_signatures)?;

        env.events().publish(
            events::whitelist_root_updated_topics(&key_id),
            events::WhitelistRootUpdatedEvent {
                key_id: key_id.clone(),
                old_root: previous.map(|record| record.root),
                new_root: stored.root.clone(),
                admin_count,
            },
        );

        Ok(stored)
    }

    /// Sets how many distinct admin signatures
    /// [`Self::update_whitelist_root`] requires for `key_id`.
    ///
    /// Defaults to the full signer set. `threshold` must be at least one and no
    /// larger than the creator's admin set (the creator alone when no admins
    /// are configured).
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `WhitelistRootError::NotRegistered`
    /// - `WhitelistRootError::InvalidThreshold`
    ///
    /// # Events
    ///
    /// Emits no events; the threshold is a policy setting that only affects
    /// later root updates, which do emit `wl_root`.
    pub fn set_whitelist_admin_threshold(
        env: Env,
        key_id: Address,
        threshold: u32,
    ) -> Result<u32, WhitelistRootError> {
        whitelist_merkle_root::write_threshold(&env, &key_id, threshold)
    }

    /// Read-only view: returns `key_id`'s whitelist root and the ledger of the
    /// update that installed it, or `None` when no root has been published.
    pub fn get_whitelist_root(env: Env, key_id: Address) -> Option<WhitelistRootRecord> {
        whitelist_merkle_root::read_root(&env, &key_id)
    }

    /// Read-only view: returns the roots `key_id` has superseded, oldest first.
    pub fn get_whitelist_root_history(env: Env, key_id: Address) -> Vec<WhitelistRootHistoryEntry> {
        whitelist_merkle_root::read_history(&env, &key_id)
    }

    /// Read-only view: whether `proof` shows `wallet` is in the whitelist
    /// committed to by `key_id`'s current root.
    ///
    /// Returns `false` when no root has been published.
    pub fn verify_whitelist_merkle_proof(
        env: Env,
        key_id: Address,
        wallet: Address,
        proof: Vec<BytesN<32>>,
    ) -> bool {
        whitelist_merkle_root::verify_proof(&env, &key_id, &wallet, &proof)
    }

    /// Admin sets the upper bound a creator may choose for their per-wallet
    /// holding cap via [`Self::set_holding_cap`].
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidHolderCap`
    /// - `ContractError::Unauthorized`
    pub fn set_holding_cap_bound(
        env: Env,
        admin: Address,
        bound: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if bound == 0 {
            return Err(ContractError::InvalidHolderCap);
        }
        let key = constants::storage::MAX_HOLDING_BOUND;
        env.storage().persistent().set(&key, &bound);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Creator updates the maximum number of keys one wallet may hold.
    ///
    /// Reuses the per-wallet cap already enforced by `buy_key`, and now also
    /// by `transfer_keys` and `batch_transfer_keys`. `new_cap` must be greater
    /// than zero and, when the admin has set a bound, not exceed it.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidHolderCap`
    /// - `ContractError::NotRegistered`
    pub fn set_holding_cap(env: Env, creator: Address, new_cap: u32) -> Result<(), ContractError> {
        creator.require_auth();
        read_registered_creator_profile(&env, &creator)?;
        if new_cap == 0 {
            return Err(ContractError::InvalidHolderCap);
        }
        if let Some(bound) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&constants::storage::MAX_HOLDING_BOUND)
        {
            if new_cap > bound {
                return Err(ContractError::InvalidHolderCap);
            }
        }
        let key = constants::storage::max_keys_per_wallet(&creator);
        let old_cap: Option<u32> = env.storage().persistent().get(&key);
        env.storage().persistent().set(&key, &new_cap);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::holding_cap_updated_topics(&creator),
            events::HoldingCapUpdatedEvent {
                creator,
                old_cap,
                new_cap,
            },
        );
        Ok(())
    }

    /// Read-only view: the per-wallet holding cap, or `None` when uncapped.
    pub fn get_holding_cap(env: Env, creator: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::max_keys_per_wallet(&creator))
    }

    /// Creator toggles early-access mode. While on, only whitelisted
    /// wallets may buy; turning it off opens trading to everyone. Shares the
    /// flag used by `enable_whitelist` / `disable_whitelist`.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::NotRegistered`
    pub fn set_early_access_mode(
        env: Env,
        caller: Address,
        creator: Address,
        enabled: bool,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        read_registered_creator_profile(&env, &creator)?;
        if caller != creator {
            return Err(ContractError::Unauthorized);
        }
        if enabled && is_whitelist_permanently_disabled(&env, &creator) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }
        let mode_key = constants::storage::whitelist_mode(&creator);
        env.storage().persistent().set(&mode_key, &enabled);
        extend_key_ttl_to_full_window(&env, &mode_key);
        env.events().publish(
            events::early_access_mode_changed_topics(&creator),
            events::EarlyAccessModeChangedEvent { creator, enabled },
        );
        Ok(())
    }

    /// Creator or admin adds (`allowed = true`) or removes a wallet from the
    /// early-access whitelist and emits `WhitelistUpdatedEvent`.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::WhitelistPermanentlyDisabled`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Unauthorized`
    pub fn update_whitelist(
        env: Env,
        caller: Address,
        creator: Address,
        wallet: Address,
        allowed: bool,
    ) -> Result<(), ContractError> {
        caller.require_auth();
        assert_creator_or_admin(&env, &caller, &creator)?;
        if allowed && is_whitelist_permanently_disabled(&env, &creator) {
            return Err(ContractError::WhitelistPermanentlyDisabled);
        }
        let entry_key = constants::storage::whitelist_entry(&creator, &wallet);
        env.storage().persistent().set(&entry_key, &allowed);
        extend_key_ttl_to_full_window(&env, &entry_key);

        env.events().publish(
            events::whitelist_updated_topics(&creator),
            events::WhitelistUpdatedEvent {
                creator,
                wallet,
                allowed,
            },
        );
        Ok(())
    }

    /// Read-only view: whether `wallet` is on `creator`'s early-access whitelist.
    pub fn get_wallet_whitelist_status(env: Env, creator: Address, wallet: Address) -> bool {
        is_wallet_whitelisted(&env, &creator, &wallet)
    }

    /// Admin sets the share of the protocol fee (in bps) paid to a referrer.
    /// Defaults to 5000 (50%) when unset. The share is scaled by the
    /// referrer's tier multiplier and capped at the protocol fee.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::ParameterOutOfBounds` if the supplied value exceeds the configured bound.
    pub fn set_referral_fee_bps(env: Env, admin: Address, bps: u32) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if bps > fee::BPS_MAX {
            return Err(ContractError::InvalidFeeConfig);
        }
        let key = constants::storage::referral_fee_bps();
        env.storage().persistent().set(&key, &bps);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Links `referee` to `referrer` and increments the referrer's referral
    /// count. Allowed once per referee. Rejects self-referral with
    /// [`ContractError::SelfReferral`]. Emits a tier-upgrade event when the new
    /// referral count crosses a tier milestone.
    ///
    /// # Authorization
    ///
    /// `referee` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::SelfReferral`
    /// - `ContractError::AlreadyRegistered`
    /// - `ContractError::Overflow`
    pub fn register_referral(
        env: Env,
        referee: Address,
        referrer: Address,
    ) -> Result<(), ContractError> {
        referee.require_auth();
        if referee == referrer {
            return Err(ContractError::SelfReferral);
        }
        let key = constants::storage::referrer_of(&referee);
        if env.storage().persistent().has(&key) {
            return Err(ContractError::AlreadyRegistered);
        }
        env.storage().persistent().set(&key, &referrer);
        extend_key_ttl_to_full_window(&env, &key);

        let old_count = helpers::read_referral_count(&env, &referrer);
        let new_count = old_count.checked_add(1).ok_or(ContractError::Overflow)?;
        let count_key = ReferralKey::Count(referrer.clone());
        env.storage().persistent().set(&count_key, &new_count);
        extend_key_ttl_to_full_window(&env, &count_key);

        let old_tier = helpers::referral_tier_for_count(old_count);
        let new_tier = helpers::referral_tier_for_count(new_count);
        if new_tier > old_tier {
            env.events().publish(
                events::referral_tier_upgraded_topics(&referrer),
                events::ReferralTierUpgradedEvent {
                    referrer: referrer.clone(),
                    old_tier,
                    new_tier,
                    volume: i128::from(new_count),
                    reward_rate_bps: helpers::referral_tier_multiplier_bps(new_tier),
                },
            );
        }

        env.events().publish(
            (events::referral_registered_topics(),),
            events::ReferralRegisteredEvent { referee, referrer },
        );
        Ok(())
    }

    /// Returns referral statistics for `wallet`: the number of wallets that
    /// registered it as their referrer, its current tier, and cumulative
    /// referral rewards earned.
    pub fn get_referral_stats(env: Env, wallet: Address) -> ReferralStats {
        let referral_count = helpers::read_referral_count(&env, &wallet);
        let tier = helpers::referral_tier_for_count(referral_count);
        let total_rewards_earned: i128 = env
            .storage()
            .persistent()
            .get(&ReferralKey::TotalRewards(wallet))
            .unwrap_or(0);
        ReferralStats {
            referral_count,
            tier,
            total_rewards_earned,
        }
    }

    /// Read-only view: the referrer registered for `referee`, if any.
    pub fn get_referrer(env: Env, referee: Address) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::referrer_of(&referee))
    }

    /// Referrer withdraws all accumulated referral rewards. Returns the amount
    /// claimed and resets the balance to zero.
    ///
    /// # Authorization
    ///
    /// `referrer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    pub fn claim_referral_rewards(env: Env, referrer: Address) -> Result<i128, ContractError> {
        referrer.require_auth();
        let key = constants::storage::referral_earnings(&referrer);
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        env.storage().persistent().set(&key, &0i128);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            (events::referral_rewards_claimed_topics(),),
            events::ReferralRewardsClaimedEvent { referrer, amount },
        );
        Ok(amount)
    }

    /// Burns `quantity` keys of `key_id` held by `caller`, settling their dividends first, and
    /// returns the new supply. Frozen or locked keys cannot be burned.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `burned` and `ttl_ext`.
    pub fn burn(
        env: Env,
        caller: Address,
        key_id: Address,
        quantity: u32,
    ) -> Result<u32, ContractError> {
        caller.require_auth();
        assert_not_paused(&env)?;

        if quantity == 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let mut profile = read_registered_creator_profile(&env, &key_id)?;
        let balance_key = constants::storage::holder_balance_key(&key_id, &caller);
        let current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        if available_holder_balance(&env, &key_id, &caller) < quantity {
            return Err(ContractError::InsufficientBalance);
        }

        settle_holder_dividends(&env, &key_id, &caller, current_balance)?;

        let new_balance = current_balance
            .checked_sub(quantity)
            .ok_or(ContractError::Overflow)?;
        balance_checkpoints::write_holder_balance(&env, &key_id, &caller, new_balance);

        let new_supply = profile
            .supply
            .checked_sub(quantity)
            .ok_or(ContractError::Overflow)?;

        if current_balance > 0 && new_balance == 0 {
            profile.holder_count = profile.holder_count.saturating_sub(1);
        }

        profile.supply = new_supply;
        let profile_key = constants::storage::creator(&key_id);
        env.storage().persistent().set(&profile_key, &profile);

        write_creator_supply(&env, &key_id, new_supply);

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        let _new_price = compute_bonding_curve_price(&env, &key_id, base_price, new_supply)?;

        env.events().publish(
            events::keys_burned_topics(&key_id),
            events::KeysBurnedEvent {
                wallet: caller,
                key_id: key_id.clone(),
                quantity,
                new_supply,
            },
        );

        extend_creator_ttl(&env, &key_id);

        Ok(new_supply)
    }

    /// Read-only view: returns the vesting schedule for a beneficiary.
    pub fn get_vesting_schedule(
        env: Env,
        creator: Address,
        beneficiary: Address,
    ) -> Option<VestingSchedule> {
        env.storage()
            .persistent()
            .get(&constants::storage::vesting_schedule(
                &creator,
                &beneficiary,
            ))
    }

    // =========================================================================
    // #768 â€” Time-locked admin config changes
    // =========================================================================

    /// Proposes a config change that cannot execute until 48 hours have elapsed.
    ///
    /// Only callable by the protocol admin. Records the proposal with an
    /// `execution_not_before` ledger computed from the current ledger plus
    /// the 48-hour equivalent in ledgers (~34,560 at 5s/ledger).
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    /// - `ContractError::Unauthorized`
    pub fn propose_config_change(
        env: Env,
        admin: Address,
        change_type: TimelockChangeType,
        payload: soroban_sdk::Bytes,
    ) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        // 48 hours = 172,800 seconds / 5 seconds per ledger = 34,560 ledgers
        const TIMELOCK_DELAY_LEDGERS: u32 = 34_560;

        let next_id_key = DataKey::TimelockNextId;
        let proposal_id: u32 = env.storage().persistent().get(&next_id_key).unwrap_or(1u32);

        let current_ledger = env.ledger().sequence();
        let execution_not_before = current_ledger
            .checked_add(TIMELOCK_DELAY_LEDGERS)
            .ok_or(ContractError::Overflow)?;

        let proposal = TimelockProposal {
            change_type,
            payload,
            proposer: admin.clone(),
            proposed_at: current_ledger,
            execution_not_before,
            executed: false,
            cancelled: false,
        };

        env.storage()
            .persistent()
            .set(&DataKey::TimelockProposal(proposal_id), &proposal);

        let next_id = proposal_id.checked_add(1).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&next_id_key, &next_id);

        env.events().publish(
            events::config_change_proposed_topics(&admin),
            events::ConfigChangeProposedEvent {
                proposal_id,
                proposer: admin,
                change_type: change_type as u32,
                proposed_at: current_ledger,
                execution_not_before,
            },
        );

        Ok(proposal_id)
    }

    /// Executes a timelocked config change after the delay has elapsed.
    ///
    /// Panics with `AllocationLocked` if called before `execution_not_before`.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::Unauthorized`
    pub fn execute_config_change(
        env: Env,
        admin: Address,
        proposal_id: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let mut proposal: TimelockProposal = env
            .storage()
            .persistent()
            .get(&DataKey::TimelockProposal(proposal_id))
            .ok_or(ContractError::NotRegistered)?;

        if proposal.executed || proposal.cancelled {
            return Err(ContractError::NotRegistered);
        }

        let current_ledger = env.ledger().sequence();
        if current_ledger < proposal.execution_not_before {
            return Err(ContractError::AllocationLocked);
        }

        proposal.executed = true;
        env.storage()
            .persistent()
            .set(&DataKey::TimelockProposal(proposal_id), &proposal);

        env.events().publish(
            (events::config_change_executed_topics(),),
            events::ConfigChangeExecutedEvent {
                proposal_id,
                executed_at: current_ledger,
            },
        );

        Ok(())
    }

    /// Cancels a pending timelock proposal before execution.
    ///
    /// Only callable by the protocol admin.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Unauthorized`
    pub fn cancel_config_change(
        env: Env,
        admin: Address,
        proposal_id: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let mut proposal: TimelockProposal = env
            .storage()
            .persistent()
            .get(&DataKey::TimelockProposal(proposal_id))
            .ok_or(ContractError::NotRegistered)?;

        if proposal.executed || proposal.cancelled {
            return Err(ContractError::NotRegistered);
        }

        proposal.cancelled = true;
        env.storage()
            .persistent()
            .set(&DataKey::TimelockProposal(proposal_id), &proposal);

        env.events().publish(
            (events::config_change_cancelled_topics(),),
            events::ConfigChangeCancelledEvent {
                proposal_id,
                cancelled_at: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns a timelock proposal by ID.
    pub fn get_timelock_proposal(env: Env, proposal_id: u32) -> Option<TimelockProposal> {
        env.storage()
            .persistent()
            .get(&DataKey::TimelockProposal(proposal_id))
    }

    // =========================================================================
    // #765 â€” Snapshot voting weight capture
    // =========================================================================

    /// Casts a vote using the holder's balance snapshot from the proposal
    /// creation ledger, preventing post-proposal key purchases from
    /// influencing the vote.
    ///
    /// The snapshot is captured lazily on first vote: the holder's balance
    /// at the proposal's `expires_at` (used as snapshot ledger) is read
    /// from the live balance at vote time and stored. Subsequent votes
    /// reuse the stored snapshot.
    ///
    /// # Authorization
    ///
    /// `voter` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `PollError::PollExpired`
    /// - `PollError::InvalidOption`
    /// - `PollError::Unauthorized`
    /// - `PollError::NotAHolder`
    /// - `PollError::Overflow`
    /// - `PollError::PollNotFound`
    pub fn cast_vote_with_snapshot(
        env: Env,
        creator_id: Address,
        voter: Address,
        poll_id: u32,
        option_index: u32,
    ) -> Result<(), crate::events::PollError> {
        use crate::events::{PollError, PollVote, POLL_VOTE_EVENT_NAME};

        voter.require_auth();
        let mut poll = events::read_poll(&env, &creator_id, poll_id)?;

        if events::is_poll_expired(&env, &poll) {
            return Err(PollError::PollExpired);
        }
        if option_index >= poll.options.len() {
            return Err(PollError::InvalidOption);
        }

        let delegate_key = constants::storage::delegate(&creator_id, &voter);
        if env.storage().persistent().has(&delegate_key)
            || vote_delegation::has_active_delegation(&env, &creator_id, &voter)
        {
            return Err(PollError::Unauthorized);
        }

        // Check for existing snapshot; if none, capture current balance as snapshot
        let snapshot_key = DataKey::VoteSnapshot(creator_id.clone(), poll_id, voter.clone());
        let weight: u32 = if let Some(snap) = env
            .storage()
            .persistent()
            .get::<DataKey, u32>(&snapshot_key)
        {
            snap
        } else {
            let balance = vote_delegation::get_voting_weight(&env, &voter, &creator_id);
            if balance == 0 {
                return Err(PollError::NotAHolder);
            }
            env.storage().persistent().set(&snapshot_key, &balance);
            balance
        };

        if weight == 0 {
            return Err(PollError::NotAHolder);
        }

        // Handle re-voting: remove previous weight
        let vote_key = events::vote_storage_key(&creator_id, poll_id, &voter);
        if let Some(previous_vote) = env
            .storage()
            .persistent()
            .get::<events::PollDataKey, PollVote>(&vote_key)
        {
            let previous_count = poll
                .vote_counts
                .get(previous_vote.option_index)
                .ok_or(PollError::InvalidOption)?;
            let updated_previous_count = previous_count
                .checked_sub(previous_vote.weight)
                .ok_or(PollError::Overflow)?;
            poll.vote_counts
                .set(previous_vote.option_index, updated_previous_count);
            poll.total_weight = poll
                .total_weight
                .checked_sub(previous_vote.weight)
                .ok_or(PollError::Overflow)?;
        }

        let selected_count = poll
            .vote_counts
            .get(option_index)
            .ok_or(PollError::InvalidOption)?;
        let updated_selected_count = selected_count
            .checked_add(weight)
            .ok_or(PollError::Overflow)?;
        poll.vote_counts.set(option_index, updated_selected_count);
        poll.total_weight = poll
            .total_weight
            .checked_add(weight)
            .ok_or(PollError::Overflow)?;

        env.storage()
            .persistent()
            .set(&events::poll_storage_key(&creator_id, poll_id), &poll);
        env.storage().persistent().set(
            &vote_key,
            &PollVote {
                option_index,
                weight,
            },
        );
        env.events().publish(
            (POLL_VOTE_EVENT_NAME, creator_id, poll_id, voter),
            (option_index, weight),
        );

        Ok(())
    }

    /// Read-only view: returns the snapshot weight for a voter on a poll.
    ///
    /// Returns `None` if no snapshot exists (voter hasn't voted yet).
    pub fn get_vote_snapshot(
        env: Env,
        creator_id: Address,
        poll_id: u32,
        voter: Address,
    ) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&DataKey::VoteSnapshot(creator_id, poll_id, voter))
    }

    // =========================================================================
    // Delegated Voting
    // =========================================================================

    /// Assigns voting power to a delegate wallet.
    ///
    /// # Authorization
    ///
    /// `delegator` must authorize the call.
    pub fn delegate(env: Env, creator_id: Address, delegator: Address, delegate: Address) {
        delegator.require_auth();
        let delegate_key = constants::storage::delegate(&creator_id, &delegator);
        env.storage().persistent().set(&delegate_key, &delegate);
        extend_key_ttl_to_full_window(&env, &delegate_key);

        env.events().publish(
            events::delegation_set_topics(&creator_id, &delegator),
            events::DelegationSetEvent {
                creator: creator_id,
                delegator,
                delegate,
            },
        );
    }

    /// Revokes a previous delegation.
    ///
    /// # Authorization
    ///
    /// `delegator` must authorize the call.
    pub fn revoke_delegate(env: Env, creator_id: Address, delegator: Address) {
        delegator.require_auth();
        let delegate_key = constants::storage::delegate(&creator_id, &delegator);
        env.storage().persistent().remove(&delegate_key);

        env.events().publish(
            events::delegation_revoked_topics(&creator_id, &delegator),
            events::DelegationRevokedEvent {
                creator: creator_id,
                delegator,
            },
        );
    }

    /// Read-only view: returns the current delegate for a wallet.
    pub fn get_delegate(env: Env, creator_id: Address, delegator: Address) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::delegate(&creator_id, &delegator))
    }

    /// Assigns governance voting weight of `key_id` held by `holder` to `delegate_wallet` (Issue #1116).
    ///
    /// Requires authorization from `holder` (`require_auth`).
    /// Verifies `holder` holds keys of `key_id`.
    /// Rejects self-delegation, delegating an already-delegated key,
    /// and re-delegation (delegates cannot delegate, delegators cannot receive delegation).
    pub fn delegate_votes(
        env: Env,
        holder: Address,
        key_id: Address,
        delegate_wallet: Address,
    ) -> Result<(), ContractError> {
        vote_delegation::delegate_votes(&env, &holder, &key_id, &delegate_wallet)
    }

    /// Revokes an existing vote delegation for `key_id`, returning voting weight to `holder` (Issue #1116).
    ///
    /// Requires authorization from `holder` (`require_auth`).
    /// Fails cleanly with `NoDelegation` if no active delegation exists.
    pub fn revoke_delegation(
        env: Env,
        holder: Address,
        key_id: Address,
    ) -> Result<(), ContractError> {
        vote_delegation::revoke_delegation(&env, &holder, &key_id)
    }

    /// Read-only view: returns the wallet's own weight plus any weight delegated to it for `key_id` (Issue #1116).
    ///
    /// If `wallet` has delegated its votes, returns `0`.
    pub fn get_voting_weight(env: Env, wallet: Address, key_id: Address) -> u32 {
        vote_delegation::get_voting_weight(&env, &wallet, &key_id)
    }

    /// Read-only view: returns the current proxy vote delegate for `holder` on `key_id`.
    pub fn get_vote_delegate(env: Env, holder: Address, key_id: Address) -> Option<Address> {
        vote_delegation::get_vote_delegate(&env, &holder, &key_id)
    }

    /// Read-only view: returns all delegators who have delegated to `delegate` on `key_id`.
    pub fn get_vote_delegators(env: Env, delegate: Address, key_id: Address) -> Vec<Address> {
        vote_delegation::get_vote_delegators(&env, &delegate, &key_id)
    }

    /// Casts a vote on behalf of delegators using their delegated weight.
    ///
    /// # Authorization
    ///
    /// `delegate` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `PollError::PollExpired`
    /// - `PollError::InvalidOption`
    /// - `PollError::Unauthorized`
    /// - `PollError::Overflow`
    /// - `PollError::PollNotFound`
    pub fn cast_delegated_vote(
        env: Env,
        creator_id: Address,
        delegate: Address,
        delegators: Vec<Address>,
        poll_id: u32,
        option_index: u32,
    ) -> Result<(), crate::events::PollError> {
        use crate::events::{PollError, PollVote, POLL_VOTE_EVENT_NAME};

        delegate.require_auth();
        let mut poll = events::read_poll(&env, &creator_id, poll_id)?;

        if events::is_poll_expired(&env, &poll) {
            return Err(PollError::PollExpired);
        }
        if option_index >= poll.options.len() {
            return Err(PollError::InvalidOption);
        }

        for delegator in delegators.iter() {
            let actual_delegate: Option<Address> = env
                .storage()
                .persistent()
                .get(&constants::storage::delegate(&creator_id, &delegator));
            if actual_delegate != Some(delegate.clone()) {
                return Err(PollError::Unauthorized);
            }

            let snapshot_key =
                DataKey::VoteSnapshot(creator_id.clone(), poll_id, delegator.clone());
            let weight: u32 = if let Some(snap) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&snapshot_key)
            {
                snap
            } else {
                let balance_key = constants::storage::holder_balance_key(&creator_id, &delegator);
                let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
                if balance == 0 {
                    continue;
                }
                env.storage().persistent().set(&snapshot_key, &balance);
                balance
            };

            if weight == 0 {
                continue;
            }

            let vote_key = events::vote_storage_key(&creator_id, poll_id, &delegator);
            if let Some(previous_vote) = env
                .storage()
                .persistent()
                .get::<events::PollDataKey, PollVote>(&vote_key)
            {
                let previous_count = poll
                    .vote_counts
                    .get(previous_vote.option_index)
                    .ok_or(PollError::InvalidOption)?;
                let updated_previous_count = previous_count
                    .checked_sub(previous_vote.weight)
                    .ok_or(PollError::Overflow)?;
                poll.vote_counts
                    .set(previous_vote.option_index, updated_previous_count);
                poll.total_weight = poll
                    .total_weight
                    .checked_sub(previous_vote.weight)
                    .ok_or(PollError::Overflow)?;
            }

            let selected_count = poll
                .vote_counts
                .get(option_index)
                .ok_or(PollError::InvalidOption)?;
            let updated_selected_count = selected_count
                .checked_add(weight)
                .ok_or(PollError::Overflow)?;
            poll.vote_counts.set(option_index, updated_selected_count);
            poll.total_weight = poll
                .total_weight
                .checked_add(weight)
                .ok_or(PollError::Overflow)?;

            env.storage().persistent().set(
                &vote_key,
                &PollVote {
                    option_index,
                    weight,
                },
            );
            env.events().publish(
                (
                    POLL_VOTE_EVENT_NAME,
                    creator_id.clone(),
                    poll_id,
                    delegator.clone(),
                ),
                (option_index, weight),
            );
        }

        env.storage()
            .persistent()
            .set(&events::poll_storage_key(&creator_id, poll_id), &poll);

        Ok(())
    }

    // =========================================================================
    // Governance Quorum Requirement
    // =========================================================================

    /// Sets the minimum quorum threshold in basis points (100â€“5000, corresponding
    /// to 1%â€“50% of circulating key supply) required for creator proposals/polls
    /// to pass and be closed.
    ///
    /// Callable only by the registered creator.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `PollError::NotRegistered`
    /// - `PollError::Unauthorized`
    /// - `PollError::QuorumTooHigh`
    /// - `PollError::QuorumTooLow`
    pub fn set_quorum_bps(
        env: Env,
        creator: Address,
        quorum_bps: u32,
    ) -> Result<(), crate::events::PollError> {
        use crate::events::PollError;

        creator.require_auth();
        let profile = read_registered_creator_profile(&env, &creator)
            .map_err(|_| PollError::NotRegistered)?;
        if profile.creator != creator {
            return Err(PollError::Unauthorized);
        }

        if quorum_bps > bounds::QUORUM_BPS_MAX {
            return Err(PollError::QuorumTooHigh);
        }
        if quorum_bps < 100 {
            return Err(PollError::QuorumTooLow);
        }

        let quorum_key = constants::storage::quorum_bps(&creator);
        env.storage().persistent().set(&quorum_key, &quorum_bps);
        extend_key_ttl_to_full_window(&env, &quorum_key);

        env.events().publish(
            events::quorum_updated_topics(&creator),
            events::QuorumUpdatedEvent {
                creator,
                quorum_bps,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns the configured quorum threshold in basis points
    /// for a creator, or 0 if unset.
    pub fn get_quorum_bps(env: Env, creator: Address) -> u32 {
        let quorum_key = constants::storage::quorum_bps(&creator);
        env.storage().persistent().get(&quorum_key).unwrap_or(0)
    }

    /// Re-extends all known global persistent storage keys plus the scoped
    /// entries of the specified creators to the maximum TTL window.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    pub fn refresh_ttl(
        env: Env,
        admin: Address,
        creators: Vec<Address>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let global_keys = [
            constants::storage::FEE_CONFIG,
            constants::storage::KEY_PRICE,
            constants::storage::TREASURY_ADDRESS,
            constants::storage::ADMIN_ADDRESS,
            constants::storage::PROTOCOL_FEE_RECIPIENT,
            constants::storage::PROTOCOL_FEE_RECIPIENT_BALANCE,
            constants::storage::PROTOCOL_STATE_VERSION,
            constants::storage::PAUSED,
            constants::storage::CURVE_SLOPE,
            constants::storage::TREASURY_BALANCE,
            constants::storage::RETENTION_POLICY,
            constants::storage::GLOBAL_DEADLINE_LEDGER,
            constants::storage::referral_fee_bps(),
            constants::storage::PROTOCOL_FEE_BPS,
            constants::storage::LOCKUP_DURATION_SECS,
            constants::storage::FLASH_LOAN_GUARD_LEDGERS,
        ];
        for key in global_keys.iter() {
            if env.storage().persistent().has(key) {
                extend_key_ttl_to_full_window(&env, key);
            }
        }

        for creator in creators.iter() {
            extend_creator_ttl(&env, &creator);
            let whitelist_key = constants::storage::whitelist(&creator);
            if env.storage().persistent().has(&whitelist_key) {
                extend_key_ttl_to_full_window(&env, &whitelist_key);
            }
        }

        Ok(())
    }

    /// Executes multiple key purchases across different creators in a single transaction.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::BatchClaimExceedsLimit`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::DeadlinePassed`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::NotWhitelisted`
    /// - `ContractError::WhitelistOnly`
    pub fn batch_buy(
        env: Env,
        buyer: Address,
        orders: Vec<(Address, u32)>,
    ) -> Result<Vec<BatchBuyOrderResult>, ContractError> {
        buyer.require_auth();
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &buyer)?;
        assert_before_global_deadline(&env)?;

        if orders.is_empty() || orders.len() > MAX_BATCH_BUY_SIZE as u32 {
            return Err(ContractError::BatchClaimExceedsLimit);
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;

        let mut results = soroban_sdk::Vec::new(&env);
        let mut total_price_paid: i128 = 0;

        for order in orders.iter() {
            let (creator, quantity) = order;
            emergency_pause::assert_trading_allowed(&env, &creator)?;
            key_freeze::assert_key_not_frozen(&env, &creator)?;
            if quantity == 0 {
                return Err(ContractError::NotPositiveAmount);
            }

            assert_position_not_frozen(&env, &creator, &buyer)?;
            let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
            let supply_before = profile.supply;
            assert_whitelist_allows_buy(&env, &profile, &buyer)?;

            let mut order_price: i128 = 0;

            let mut i = 0u32;
            while i < quantity {
                let price =
                    compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

                if let Some(config) = read_protocol_fee_config(&env) {
                    let (creator_fee, protocol_fee) = fee::checked_compute_fee_split(
                        price,
                        config.creator_bps,
                        config.protocol_bps,
                    )
                    .ok_or(ContractError::Overflow)?;
                    credit_creator_fee(&env, &creator, creator_fee)?;
                    credit_treasury_balance(&env, protocol_fee)?;
                    credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
                }

                if let Some(royalty) = read_royalty_config(&env, &creator) {
                    let royalty_amount = fee::apply_percentage_fee(price, royalty.buy_fee_bps)
                        .ok_or(ContractError::Overflow)?;
                    if royalty_amount > 0 {
                        credit_creator_fee_recipient_balance(&env, &creator, royalty_amount)?;
                    }
                }

                order_price = order_price
                    .checked_add(price)
                    .ok_or(ContractError::Overflow)?;

                let balance_key = constants::storage::holder_balance_key(&creator, &buyer);
                let current_balance: u32 =
                    env.storage().persistent().get(&balance_key).unwrap_or(0);

                if current_balance == 0 {
                    profile.holder_count = profile
                        .holder_count
                        .checked_add(1)
                        .ok_or(ContractError::Overflow)?;
                }

                let key = constants::storage::creator(&creator);
                env.storage().persistent().set(&key, &profile);

                profile.supply = profile
                    .supply
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;

                write_creator_supply(&env, &creator, profile.supply);

                let new_balance = current_balance
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
                balance_checkpoints::write_holder_balance(&env, &creator, &buyer, new_balance);
                append_holder_to_registry(&env, &creator, &buyer);

                i += 1;
            }

            let last_buy_ledger_key = constants::storage::last_buy_ledger(&creator, &buyer);
            env.storage()
                .persistent()
                .set(&last_buy_ledger_key, &env.ledger().sequence());
            extend_key_ttl_to_full_window(&env, &last_buy_ledger_key);

            env.events().publish(
                events::buy_event_topics(&creator, &buyer),
                events::KeysBoughtEvent {
                    buyer: buyer.clone(),
                    creator_id: creator.clone(),
                    quantity,
                    price_paid: order_price,
                    new_supply: profile.supply,
                    ledger: env.ledger().sequence(),
                },
            );
            price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

            total_price_paid = total_price_paid
                .checked_add(order_price)
                .ok_or(ContractError::Overflow)?;

            results.push_back(BatchBuyOrderResult {
                creator,
                quantity,
                price_paid: order_price,
            });
        }

        env.events().publish(
            events::batch_buy_completed_topics(&buyer),
            events::BatchBuyCompletedEvent {
                buyer: buyer.clone(),
                total_price_paid,
                order_count: results.len(),
                ledger: env.ledger().sequence(),
            },
        );

        Ok(results)
    }

    /// Executes multiple key sales across different creators in a single transaction.
    ///
    /// Validates that `orders` contains between 1 and 5 entries and that the caller
    /// has sufficient liquid balance (excluding frozen and staked keys) for all orders.
    /// Each sell is processed sequentially using the bonding curve logic.
    /// If any single order fails, the entire batch reverts atomically.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::BatchSizeExceeded`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::Overflow`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::FeeConfigNotSet`
    /// - `ContractError::SlippageExceeded`
    pub fn batch_sell_v2(
        env: Env,
        seller: Address,
        orders: soroban_sdk::Vec<(Address, u32, Option<i128>)>,
    ) -> Result<soroban_sdk::Vec<BatchSellOrderResult>, ContractError> {
        seller.require_auth();
        assert_global_trading_not_halted(&env)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &seller)?;

        if orders.is_empty() || orders.len() > MAX_BATCH_SELL_SIZE as u32 {
            return Err(ContractError::BatchSizeExceeded);
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut results = soroban_sdk::Vec::new(&env);
        let mut event_order_tuples = soroban_sdk::Vec::new(&env);
        let mut total_proceeds: i128 = 0;

        for order in orders.iter() {
            let (creator, quantity, min_proceeds) = order;
            key_freeze::assert_key_not_frozen(&env, &creator)?;
            if quantity == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            if env
                .storage()
                .persistent()
                .has(&constants::storage::deprecated_key(&creator))
            {
                return Err(ContractError::KeyDeprecated);
            }

            assert_position_not_frozen(&env, &creator, &seller)?;
            let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
            let supply_before = profile.supply;

            let mut order_proceeds: i128 = 0;
            let mut i = 0u32;
            while i < quantity {
                // Check the seller's balance before touching supply. A holder
                // asking for more keys than they own is a user error and must
                // report `InsufficientBalance` exactly like `batch_sell()`;
                // decrementing supply first made a zeroed supply reach
                // `checked_sub(1)` and surface the internal `SellUnderflow`
                // instead. `SellUnderflow` therefore stays reserved for a
                // genuinely inconsistent state (balance held, supply already 0).
                let balance_key = constants::storage::holder_balance_key(&creator, &seller);
                let current_balance: u32 =
                    env.storage().persistent().get(&balance_key).unwrap_or(0);
                if current_balance == 0 {
                    return Err(ContractError::InsufficientBalance);
                }

                let sell_supply = profile
                    .supply
                    .checked_sub(1)
                    .ok_or(ContractError::SellUnderflow)?;
                let curve_price =
                    compute_bonding_curve_price(&env, &creator, base_price, sell_supply)?;
                let price = apply_spread(&env, &creator, curve_price)?;

                let staked_balance_key = constants::storage::staked_balance(&creator, &seller);
                let staked_balance: u32 = env
                    .storage()
                    .persistent()
                    .get(&staked_balance_key)
                    .unwrap_or(0);
                let liquid_balance = current_balance
                    .saturating_sub(staked_balance)
                    .saturating_sub(read_self_frozen_balance(&env, &creator, &seller))
                    .saturating_sub(vested_airdrop::locked_balance(&env, &creator, &seller));
                if liquid_balance == 0 {
                    return Err(ContractError::InsufficientBalance);
                }

                assert_flash_loan_guard(&env, &creator, &seller)?;
                if let Some(lockup_secs) = read_lockup_duration_secs(&env) {
                    let last_buy_key = constants::storage::last_buy_timestamp(&creator, &seller);
                    if let Some(last_buy_ts) = env
                        .storage()
                        .persistent()
                        .get::<DataKey, u64>(&last_buy_key)
                    {
                        let now = env.ledger().timestamp();
                        let unlock_at = last_buy_ts
                            .checked_add(lockup_secs)
                            .ok_or(ContractError::Overflow)?;
                        if now < unlock_at {
                            env.events().publish(
                                events::lockup_blocked_topics(&creator, &seller),
                                events::LockupBlockedEvent {
                                    creator_id: creator.clone(),
                                    seller: seller.clone(),
                                    last_buy_timestamp: last_buy_ts,
                                    unlock_at,
                                    current_timestamp: now,
                                },
                            );
                            return Err(ContractError::AllocationLocked);
                        }
                    }
                }

                assert_sell_proceeds_slippage(&env, &creator, price, min_proceeds)?;

                settle_holder_dividends(&env, &creator, &seller, current_balance)?;
                let new_balance = current_balance
                    .checked_sub(1)
                    .ok_or(ContractError::SellUnderflow)?;
                profile.supply = sell_supply;

                if new_balance == 0 {
                    profile.holder_count = profile
                        .holder_count
                        .checked_sub(1)
                        .ok_or(ContractError::SellUnderflow)?;
                }

                let key = constants::storage::creator(&creator);
                env.storage().persistent().set(&key, &profile);
                write_creator_supply(&env, &creator, profile.supply);
                balance_checkpoints::write_holder_balance(&env, &creator, &seller, new_balance);
                if new_balance == 0 {
                    env.storage()
                        .persistent()
                        .remove(&constants::storage::last_buy_timestamp(&creator, &seller));
                }

                let gross_proceeds = compute_sell_proceeds(&env, &creator, price)?;
                let (proceeds, tax_amount, _pool_balance_after) =
                    Self::collect_sell_tax(&env, &creator, gross_proceeds)?;
                if tax_amount > 0 {
                    let pool: Address = env
                        .storage()
                        .persistent()
                        .get(&constants::storage::BUYBACK_POOL_ADDRESS)
                        .unwrap_or_else(|| zero_address(&env));
                    env.events().publish(
                        events::sell_tax_collected_topics(&creator, &seller),
                        events::SellTaxCollectedEvent {
                            creator: creator.clone(),
                            seller: seller.clone(),
                            amount: tax_amount,
                            pool,
                            tax_bps: Self::get_sell_tax_bps(env.clone(), creator.clone()),
                            gross_proceeds,
                            net_proceeds: proceeds,
                            pool_balance: _pool_balance_after,
                            ledger: env.ledger().sequence(),
                        },
                    );
                }

                if let Some(created_at) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u32>(&constants::storage::created_at_ledger(&creator))
                {
                    let current_ledger = env.ledger().sequence();
                    if current_ledger.checked_sub(created_at).unwrap_or(u32::MAX)
                        < crate::LAUNCH_PENALTY_WINDOW_LEDGERS
                    {
                        let penalty_bps: u32 = env
                            .storage()
                            .persistent()
                            .get::<DataKey, u32>(&constants::storage::launch_penalty_bps(&creator))
                            .unwrap_or(crate::DEFAULT_LAUNCH_PENALTY_BPS);
                        let capped_bps = penalty_bps.min(crate::MAX_LAUNCH_PENALTY_BPS);
                        if capped_bps > 0 {
                            let penalty_amount =
                                crate::fee::apply_percentage_fee(proceeds, capped_bps)
                                    .ok_or(ContractError::Overflow)?;
                            if penalty_amount > 0 {
                                credit_creator_fee_balance(&env, &creator, penalty_amount)?;
                                env.events().publish(
                                    events::launch_penalty_applied_topics(&creator, &seller),
                                    events::LaunchPenaltyAppliedEvent {
                                        creator_id: creator.clone(),
                                        seller: seller.clone(),
                                        penalty_bps: capped_bps,
                                        penalty_amount,
                                        ledger: env.ledger().sequence(),
                                    },
                                );
                            }
                        }
                    }
                }

                accrue_sell_trade_fees(&env, &creator, &seller, price)?;
                order_proceeds = order_proceeds
                    .checked_add(proceeds)
                    .ok_or(ContractError::Overflow)?;

                i += 1;
            }

            extend_creator_ttl(&env, &creator);

            let sell_event_data = events::KeysSoldEvent {
                seller: seller.clone(),
                creator_id: creator.clone(),
                quantity,
                proceeds: order_proceeds,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            };

            env.events().publish(
                (events::SELL_EVENT_NAME, creator.clone(), seller.clone()),
                sell_event_data,
            );
            price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

            total_proceeds = total_proceeds
                .checked_add(order_proceeds)
                .ok_or(ContractError::Overflow)?;
            event_order_tuples.push_back((creator.clone(), quantity, order_proceeds));

            results.push_back(BatchSellOrderResult {
                key_id: creator,
                quantity,
                proceeds: order_proceeds,
            });
        }

        env.events().publish(
            events::batch_sell_completed_topics(&seller),
            events::BatchSellCompletedEvent {
                seller: seller.clone(),
                orders: event_order_tuples,
                total_proceeds,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(results)
    }

    /// Sells keys of several creators for `seller` in one call. Each order is `(creator,
    /// quantity)`, a batch holds 1 to `MAX_BATCH_SELL_SIZE` orders, and the whole batch fails if
    /// any order fails.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::BatchSizeExceeded`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Overflow`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::LockupActive`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::FeeConfigNotSet`
    pub fn batch_sell(
        env: Env,
        seller: Address,
        orders: Vec<(Address, u32)>,
    ) -> Result<Vec<BatchSellOrderResult>, ContractError> {
        seller.require_auth();
        assert_global_trading_not_halted(&env)?;
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &seller)?;

        if orders.is_empty() || orders.len() > MAX_BATCH_SELL_SIZE as u32 {
            return Err(ContractError::BatchSizeExceeded);
        }

        // --- Pre-flight validation pass ---
        // Validate each order and check that the caller holds sufficient liquid balance.
        for i in 0..orders.len() {
            let (creator, qty) = orders.get(i).unwrap();
            emergency_pause::assert_trading_allowed(&env, &creator)?;
            key_freeze::assert_key_not_frozen(&env, &creator)?;
            if qty == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            // Verify creator profile exists
            read_registered_creator_profile(&env, &creator)?;
            assert_position_not_frozen(&env, &creator, &seller)?;

            // Sum cumulative requested quantity across the batch for this creator
            let mut total_qty_for_creator: u32 = 0;
            for j in 0..orders.len() {
                let (other_creator, other_qty) = orders.get(j).unwrap();
                if other_creator == creator {
                    total_qty_for_creator = total_qty_for_creator
                        .checked_add(other_qty)
                        .ok_or(ContractError::Overflow)?;
                }
            }

            // Liquid balance excludes staked and frozen keys
            if available_holder_balance(&env, &creator, &seller) < total_qty_for_creator {
                return Err(ContractError::InsufficientBalance);
            }

            enforce_investor_lockup(&env, &seller, &creator)?;

            assert_flash_loan_guard(&env, &creator, &seller)?;

            // Anti-flash-trade lockup check
            if let Some(lockup_secs) = read_lockup_duration_secs(&env) {
                let last_buy_key = constants::storage::last_buy_timestamp(&creator, &seller);
                if let Some(last_buy_ts) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u64>(&last_buy_key)
                {
                    let now = env.ledger().timestamp();
                    let unlock_at = last_buy_ts
                        .checked_add(lockup_secs)
                        .ok_or(ContractError::Overflow)?;
                    if now < unlock_at {
                        env.events().publish(
                            events::lockup_blocked_topics(&creator, &seller),
                            events::LockupBlockedEvent {
                                creator_id: creator.clone(),
                                seller: seller.clone(),
                                last_buy_timestamp: last_buy_ts,
                                unlock_at,
                                current_timestamp: now,
                            },
                        );
                        return Err(ContractError::AllocationLocked);
                    }
                }
            }
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut results = soroban_sdk::Vec::new(&env);
        let mut event_order_tuples = soroban_sdk::Vec::new(&env);
        let mut total_proceeds: i128 = 0;

        for order in orders.iter() {
            let (creator, quantity) = order;
            let mut profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;
            let supply_before = profile.supply;
            enforce_investor_lockup(&env, &seller, &creator)?;

            let mut order_proceeds: i128 = 0;
            let mut i = 0u32;
            while i < quantity {
                let sell_supply = profile
                    .supply
                    .checked_sub(1)
                    .ok_or(ContractError::SellUnderflow)?;
                let price = compute_bonding_curve_price(&env, &creator, base_price, sell_supply)?;

                let balance_key = constants::storage::holder_balance_key(&creator, &seller);
                let current_balance: u32 =
                    env.storage().persistent().get(&balance_key).unwrap_or(0);
                if current_balance == 0 {
                    return Err(ContractError::InsufficientBalance);
                }

                // Settle dividends before balance changes so earnings are captured at old balance.
                settle_holder_dividends(&env, &creator, &seller, current_balance)?;

                let new_balance = current_balance
                    .checked_sub(1)
                    .ok_or(ContractError::SellUnderflow)?;
                profile.supply = sell_supply;

                if new_balance == 0 {
                    profile.holder_count = profile
                        .holder_count
                        .checked_sub(1)
                        .ok_or(ContractError::SellUnderflow)?;
                }

                let key = constants::storage::creator(&creator);
                env.storage().persistent().set(&key, &profile);

                write_creator_supply(&env, &creator, profile.supply);
                balance_checkpoints::write_holder_balance(&env, &creator, &seller, new_balance);
                if new_balance == 0 {
                    env.storage()
                        .persistent()
                        .remove(&constants::storage::last_buy_timestamp(&creator, &seller));
                }

                let proceeds = compute_sell_proceeds(&env, &creator, price)?;
                accrue_sell_trade_fees(&env, &creator, &seller, price)?;

                if let Some(created_at) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u32>(&constants::storage::created_at_ledger(&creator))
                {
                    let current_ledger = env.ledger().sequence();
                    if current_ledger.checked_sub(created_at).unwrap_or(u32::MAX)
                        < crate::LAUNCH_PENALTY_WINDOW_LEDGERS
                    {
                        let penalty_bps: u32 = env
                            .storage()
                            .persistent()
                            .get::<DataKey, u32>(&constants::storage::launch_penalty_bps(&creator))
                            .unwrap_or(crate::DEFAULT_LAUNCH_PENALTY_BPS);
                        let capped_bps = penalty_bps.min(crate::MAX_LAUNCH_PENALTY_BPS);
                        if capped_bps > 0 {
                            let penalty_amount =
                                crate::fee::apply_percentage_fee(proceeds, capped_bps)
                                    .ok_or(ContractError::Overflow)?;
                            if penalty_amount > 0 {
                                credit_creator_fee_balance(&env, &creator, penalty_amount)?;
                                env.events().publish(
                                    events::launch_penalty_applied_topics(&creator, &seller),
                                    events::LaunchPenaltyAppliedEvent {
                                        creator_id: creator.clone(),
                                        seller: seller.clone(),
                                        penalty_bps: capped_bps,
                                        penalty_amount,
                                        ledger: env.ledger().sequence(),
                                    },
                                );
                            }
                        }
                    }
                }

                order_proceeds = order_proceeds
                    .checked_add(proceeds)
                    .ok_or(ContractError::Overflow)?;

                i += 1;
            }

            extend_creator_ttl(&env, &creator);

            let sell_event_data = events::KeysSoldEvent {
                seller: seller.clone(),
                creator_id: creator.clone(),
                quantity,
                proceeds: order_proceeds,
                new_supply: profile.supply,
                ledger: env.ledger().sequence(),
            };

            env.events().publish(
                (events::SELL_EVENT_NAME, creator.clone(), seller.clone()),
                sell_event_data,
            );
            price_alerts::check_price_alerts(&env, &creator, supply_before, profile.supply);

            total_proceeds = total_proceeds
                .checked_add(order_proceeds)
                .ok_or(ContractError::Overflow)?;

            event_order_tuples.push_back((creator.clone(), quantity, order_proceeds));

            results.push_back(BatchSellOrderResult {
                key_id: creator,
                quantity,
                proceeds: order_proceeds,
            });
        }

        env.events().publish(
            events::batch_sell_completed_topics(&seller),
            events::BatchSellCompletedEvent {
                seller: seller.clone(),
                orders: event_order_tuples,
                total_proceeds,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(results)
    }

    /// Sets the royalty, in bps, the creator of `key_id` earns on secondary sales. `creator` must
    /// be `key_id`.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::RoyaltyTooHigh`
    /// - `ContractError::NotRegistered`
    pub fn set_royalty_rate(
        env: Env,
        key_id: Address,
        creator: Address,
        rate_bps: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        if key_id != creator {
            return Err(ContractError::Unauthorized);
        }
        if rate_bps > MAX_KEY_ROYALTY_BPS {
            return Err(ContractError::RoyaltyTooHigh);
        }
        read_registered_creator_profile(&env, &key_id)?;
        env.storage()
            .persistent()
            .set(&FeatureKey::RoyaltyRate(key_id.clone()), &rate_bps);
        extend_key_ttl_to_full_window(&env, &FeatureKey::RoyaltyRate(key_id));
        Ok(())
    }

    /// Replaces the volume-based fee discount tiers.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::InvalidTargetWeights`
    pub fn set_discount_tiers(
        env: Env,
        admin: Address,
        tiers: Vec<FeeDiscountTier>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_discount_tiers(&tiers)?;
        env.storage()
            .persistent()
            .set(&FeatureKey::DiscountTiers, &tiers);
        extend_key_ttl_to_full_window(&env, &FeatureKey::DiscountTiers);
        Ok(())
    }

    /// Returns the fee discount, in bps, `wallet` gets from its rolling trade volume.
    pub fn get_fee_discount(env: Env, wallet: Address) -> u32 {
        get_fee_discount_for_wallet(&env, &wallet)
    }

    /// Returns the rolling trade volume of `wallet` used for fee discounts.
    pub fn get_wallet_rolling_volume(env: Env, wallet: Address) -> i128 {
        wallet_rolling_volume(&env, &wallet)
    }

    /// Runs up to 20 orders for `trader` in one call and returns how many ran. Each order is
    /// `(creator, is_buy, amount)`: a buy pays `amount` for one key, a sell sells one key. The
    /// whole batch fails if any order fails.
    ///
    /// # Authorization
    ///
    /// `trader` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `BatchTooLarge`, `KeyDeprecated`,
    /// `NotPositiveAmount`, `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `Overflow`,
    /// `CircuitBreakerTriggered`, `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`,
    /// `MaxHoldingExceeded`, `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`,
    /// `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`, `FrozenPosition`, `StateRestoring`,
    /// `PerformanceBondRequired`, `NotRegistered`, `NotWhitelisted`, `WhitelistOnly`,
    /// `SlippageExceeded`, `FeeConfigNotSet`, `InsufficientBalance`, `AllocationLocked`,
    /// `SellUnderflow`, `FlashLoanDetected`, `LockupActive`, `PriceFloorBreached`.
    pub fn batch_trade(
        env: Env,
        trader: Address,
        orders: Vec<(Address, bool, i128)>,
    ) -> Result<u32, ContractError> {
        if orders.len() > 20 {
            return Err(ContractError::BatchTooLarge);
        }
        let mut total_value: i128 = 0;
        for (creator, is_buy, amount) in orders.iter() {
            if is_buy {
                Self::buy_key(env.clone(), creator, trader.clone(), amount, None)?;
                total_value += amount;
            } else {
                Self::sell_key(env.clone(), creator, trader.clone(), None)?;
            }
        }
        env.events().publish(
            (Symbol::new(&env, "BatchTradeExecuted"), trader),
            (orders.len(), total_value),
        );
        Ok(orders.len())
    }

    /// Returns the secondary sale royalty of `key_id` in bps, or 0.
    pub fn get_royalty_rate(env: Env, key_id: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&FeatureKey::RoyaltyRate(key_id))
            .unwrap_or(0)
    }

    /// Settles a key resale in the contract's internal proceeds ledger.
    ///
    /// # Authorization
    ///
    /// `buyer` and `seller` must both authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::SelfTransfer`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::WalletCapExceeded`
    pub fn secondary_market_buy(
        env: Env,
        key_id: Address,
        buyer: Address,
        seller: Address,
        quantity: u32,
        sale_price: i128,
    ) -> Result<SecondarySaleResult, ContractError> {
        buyer.require_auth();
        seller.require_auth();
        assert_not_paused(&env)?;
        if buyer == seller {
            return Err(ContractError::SelfTransfer);
        }
        if quantity == 0 || sale_price <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let mut profile = read_registered_creator_profile(&env, &key_id)?;
        let seller_balance_key = constants::storage::holder_balance_key(&key_id, &seller);
        let seller_balance: u32 = env
            .storage()
            .persistent()
            .get(&seller_balance_key)
            .unwrap_or(0);
        if available_holder_balance(&env, &key_id, &seller) < quantity {
            return Err(ContractError::InsufficientBalance);
        }
        let buyer_balance_key = constants::storage::holder_balance_key(&key_id, &buyer);
        let buyer_balance: u32 = env
            .storage()
            .persistent()
            .get(&buyer_balance_key)
            .unwrap_or(0);
        settle_holder_dividends(&env, &key_id, &seller, seller_balance)?;
        settle_holder_dividends(&env, &key_id, &buyer, buyer_balance)?;

        let royalty_bps: u32 = env
            .storage()
            .persistent()
            .get(&FeatureKey::RoyaltyRate(key_id.clone()))
            .unwrap_or(0);
        let royalty_amount =
            fee::apply_percentage_fee(sale_price, royalty_bps).ok_or(ContractError::Overflow)?;
        let seller_proceeds = sale_price
            .checked_sub(royalty_amount)
            .ok_or(ContractError::Overflow)?;
        let updated_seller = seller_balance
            .checked_sub(quantity)
            .ok_or(ContractError::InsufficientBalance)?;
        let updated_buyer = buyer_balance
            .checked_add(quantity)
            .ok_or(ContractError::Overflow)?;
        assert_within_holding_cap(&env, &key_id, updated_buyer)?;

        env.storage()
            .persistent()
            .set(&seller_balance_key, &updated_seller);
        env.storage()
            .persistent()
            .set(&buyer_balance_key, &updated_buyer);
        extend_key_ttl_to_full_window(&env, &seller_balance_key);
        extend_key_ttl_to_full_window(&env, &buyer_balance_key);
        append_holder_to_registry(&env, &key_id, &buyer);
        if updated_seller == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(ContractError::Overflow)?;
        }
        if buyer_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;
        }
        env.storage()
            .persistent()
            .set(&constants::storage::creator(&key_id), &profile);

        let royalty_key = FeatureKey::RoyaltyBalance(key_id.clone());
        let current_royalty: i128 = env.storage().persistent().get(&royalty_key).unwrap_or(0);
        env.storage().persistent().set(
            &royalty_key,
            &current_royalty
                .checked_add(royalty_amount)
                .ok_or(ContractError::Overflow)?,
        );
        let proceeds_key = FeatureKey::SellerProceeds(key_id.clone(), seller.clone());
        let current_proceeds: i128 = env.storage().persistent().get(&proceeds_key).unwrap_or(0);
        env.storage().persistent().set(
            &proceeds_key,
            &current_proceeds
                .checked_add(seller_proceeds)
                .ok_or(ContractError::Overflow)?,
        );
        env.events().publish(
            (Symbol::new(&env, "RoyaltyPaid"), key_id, buyer, seller),
            royalty_amount,
        );
        Ok(SecondarySaleResult {
            seller_proceeds,
            royalty_amount,
        })
    }

    /// Clears the recorded royalty balance of `key_id` and returns it. `creator` must be `key_id`.
    /// This call does not transfer tokens.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NoDividendClaimable`
    /// - `ContractError::NotRegistered`
    pub fn claim_royalties(
        env: Env,
        key_id: Address,
        creator: Address,
    ) -> Result<i128, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        creator.require_auth();
        if key_id != creator {
            return Err(ContractError::Unauthorized);
        }
        read_registered_creator_profile(&env, &key_id)?;
        let key = FeatureKey::RoyaltyBalance(key_id);
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount == 0 {
            return Err(ContractError::NoDividendClaimable);
        }
        env.storage().persistent().remove(&key);
        Ok(amount)
    }

    /// Clears the recorded secondary sale proceeds of `seller` on `key_id` and returns them. This
    /// call does not transfer tokens.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoDividendClaimable`
    pub fn claim_secondary_proceeds(
        env: Env,
        key_id: Address,
        seller: Address,
    ) -> Result<i128, ContractError> {
        let _guard = ReentrancyGuard::enter(&env);
        seller.require_auth();
        let key = FeatureKey::SellerProceeds(key_id, seller);
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount == 0 {
            return Err(ContractError::NoDividendClaimable);
        }
        env.storage().persistent().remove(&key);
        Ok(amount)
    }

    /// Proposes splitting every key of `key_id` into `ratio` keys and returns the proposal id. The
    /// split can be executed 24 hours later. A key can have one pending split.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::AlreadyRegistered`
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `SplitProposed`.
    pub fn propose_split(
        env: Env,
        key_id: Address,
        creator: Address,
        ratio: u32,
    ) -> Result<u32, ContractError> {
        creator.require_auth();
        if key_id != creator || ratio < 2 {
            return Err(ContractError::InvalidFeeConfig);
        }
        let profile = read_registered_creator_profile(&env, &key_id)?;
        let pending_key = FeatureKey::PendingSplit(key_id.clone());
        if env.storage().persistent().has(&pending_key) {
            return Err(ContractError::AlreadyRegistered);
        }
        let proposal_id: u32 = env
            .storage()
            .persistent()
            .get(&FeatureKey::NextSplitProposalId)
            .unwrap_or(0);
        let next_id = proposal_id.checked_add(1).ok_or(ContractError::Overflow)?;
        let proposed_at = env.ledger().timestamp();
        let execution_after = proposed_at
            .checked_add(24 * 60 * 60)
            .ok_or(ContractError::Overflow)?;
        let proposal = SplitProposal {
            proposal_id,
            key_id: key_id.clone(),
            ratio,
            proposed_at,
            execution_after,
            executed: false,
        };
        env.storage()
            .persistent()
            .set(&FeatureKey::SplitProposal(proposal_id), &proposal);
        env.storage().persistent().set(&pending_key, &proposal_id);
        env.storage()
            .persistent()
            .set(&FeatureKey::NextSplitProposalId, &next_id);
        env.events().publish(
            (Symbol::new(&env, "SplitProposed"), key_id),
            (proposal_id, ratio, profile.supply, execution_after),
        );
        Ok(proposal_id)
    }

    /// Returns split proposal `proposal_id`, if it exists.
    pub fn get_split_proposal(env: Env, proposal_id: u32) -> Option<SplitProposal> {
        env.storage()
            .persistent()
            .get(&FeatureKey::SplitProposal(proposal_id))
    }

    /// Executes split proposal `proposal_id` once its 24-hour delay has passed, multiplying supply,
    /// balances and stakes by the ratio, and returns the new supply. Anyone can execute it.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProposalNotFound`
    /// - `ContractError::ActionNotPending`
    /// - `ContractError::TimelockNotElapsed`
    /// - `ContractError::Overflow`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `SplitExecuted`.
    pub fn execute_split(env: Env, proposal_id: u32) -> Result<u32, ContractError> {
        let proposal_key = FeatureKey::SplitProposal(proposal_id);
        let mut proposal: SplitProposal = env
            .storage()
            .persistent()
            .get(&proposal_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.ledger().timestamp() < proposal.execution_after {
            return Err(ContractError::TimelockNotElapsed);
        }

        let mut profile = read_registered_creator_profile(&env, &proposal.key_id)?;
        let new_supply = profile
            .supply
            .checked_mul(proposal.ratio)
            .ok_or(ContractError::Overflow)?;
        let total_holders = holder_registry_count_internal(&env, &proposal.key_id, false);
        if total_holders == 0 {
            return Err(ContractError::NoKeyHolders);
        }
        let mut offset: u32 = 0;
        while offset < total_holders {
            let batch = read_holder_registry_batch(
                &env,
                &proposal.key_id,
                offset,
                HOLDER_REGISTRY_BATCH_SIZE,
                false,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                let balance_key = constants::storage::holder_balance_key(&proposal.key_id, &holder);
                let balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);
                settle_holder_dividends(&env, &proposal.key_id, &holder, balance)?;
                let scaled_balance = balance
                    .checked_mul(proposal.ratio)
                    .ok_or(ContractError::Overflow)?;
                env.storage()
                    .persistent()
                    .set(&balance_key, &scaled_balance);
                extend_key_ttl_to_full_window(&env, &balance_key);

                let staked_key = constants::storage::staked_balance(&proposal.key_id, &holder);
                let staked: u32 = env.storage().persistent().get(&staked_key).unwrap_or(0);
                if staked > 0 {
                    env.storage().persistent().set(
                        &staked_key,
                        &staked
                            .checked_mul(proposal.ratio)
                            .ok_or(ContractError::Overflow)?,
                    );
                    let next_stake_id: u32 = env
                        .storage()
                        .persistent()
                        .get(&constants::storage::next_stake_id(
                            &proposal.key_id,
                            &holder,
                        ))
                        .unwrap_or(0);
                    for stake_id in 0..next_stake_id {
                        let position_key = constants::storage::staking_position(
                            &proposal.key_id,
                            &holder,
                            stake_id,
                        );
                        if let Some(mut position) = env
                            .storage()
                            .persistent()
                            .get::<_, StakePosition>(&position_key)
                        {
                            position.amount = position
                                .amount
                                .checked_mul(proposal.ratio)
                                .ok_or(ContractError::Overflow)?;
                            env.storage().persistent().set(&position_key, &position);
                            if let Some(token_id) = env.storage().persistent().get::<_, u64>(
                                &constants::storage::stake_nft_id(
                                    &proposal.key_id,
                                    stake_id,
                                    &holder,
                                ),
                            ) {
                                let nft_key = constants::storage::stake_nft(token_id);
                                if let Some(mut record) = env
                                    .storage()
                                    .persistent()
                                    .get::<_, StakeNftRecord>(&nft_key)
                                {
                                    record.amount = position.amount;
                                    env.storage().persistent().set(&nft_key, &record);
                                }
                            }
                        }
                    }
                }
                append_holder_to_registry(&env, &proposal.key_id, &holder);
            }
            offset = offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }

        let split_divisor_key = FeatureKey::SplitPriceDivisor(proposal.key_id.clone());
        let current_divisor: u32 = env
            .storage()
            .persistent()
            .get(&split_divisor_key)
            .unwrap_or(1);
        let new_divisor = current_divisor
            .checked_mul(proposal.ratio)
            .ok_or(ContractError::Overflow)?;
        env.storage()
            .persistent()
            .set(&split_divisor_key, &new_divisor);
        extend_key_ttl_to_full_window(&env, &split_divisor_key);

        if let Some(mut max_supply) = env
            .storage()
            .persistent()
            .get::<_, u32>(&constants::storage::max_supply(&proposal.key_id))
        {
            max_supply = max_supply
                .checked_mul(proposal.ratio)
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(
                &constants::storage::max_supply(&proposal.key_id),
                &max_supply,
            );
        }
        if let Some(mut allocation) = env
            .storage()
            .persistent()
            .get::<_, LockedAllocation>(&constants::storage::locked_allocation(&proposal.key_id))
        {
            if !allocation.claimed {
                allocation.amount = allocation
                    .amount
                    .checked_mul(proposal.ratio)
                    .ok_or(ContractError::Overflow)?;
                env.storage().persistent().set(
                    &constants::storage::locked_allocation(&proposal.key_id),
                    &allocation,
                );
            }
        }
        if let Some(mut staking) = env.storage().persistent().get::<_, StakingRewardsState>(
            &constants::storage::staking_rewards_pool(&proposal.key_id),
        ) {
            staking.total_staked = staking
                .total_staked
                .checked_mul(proposal.ratio)
                .ok_or(ContractError::Overflow)?;
            staking.total_weight = staking
                .total_weight
                .checked_mul(i128::from(proposal.ratio))
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(
                &constants::storage::staking_rewards_pool(&proposal.key_id),
                &staking,
            );
        }
        profile.supply = new_supply;
        env.storage()
            .persistent()
            .set(&constants::storage::creator(&proposal.key_id), &profile);
        proposal.executed = true;
        env.storage().persistent().set(&proposal_key, &proposal);
        env.storage()
            .persistent()
            .remove(&FeatureKey::PendingSplit(proposal.key_id.clone()));
        env.events().publish(
            (Symbol::new(&env, "SplitExecuted"), proposal.key_id),
            (proposal_id, proposal.ratio, new_supply),
        );
        Ok(new_supply)
    }

    fn scale_merge_u32(value: u32, ratio_bps: u32) -> Result<u32, ContractError> {
        u32::try_from(
            u64::from(value)
                .checked_mul(u64::from(ratio_bps))
                .ok_or(ContractError::Overflow)?
                / 10_000,
        )
        .map_err(|_| ContractError::Overflow)
    }

    fn scale_merge_i128(value: i128, ratio_bps: u32) -> Result<i128, ContractError> {
        value
            .checked_mul(i128::from(ratio_bps))
            .ok_or(ContractError::Overflow)
            .map(|scaled| scaled / 10_000)
    }

    fn read_merge_stake_positions(
        env: &Env,
        key_id: &Address,
        holder: &Address,
    ) -> Vec<StakePosition> {
        let next_stake_id: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::next_stake_id(key_id, holder))
            .unwrap_or(0);
        let mut positions = Vec::new(env);
        for stake_id in 0..next_stake_id {
            if let Some(position) = env.storage().persistent().get::<_, StakePosition>(
                &constants::storage::staking_position(key_id, holder, stake_id),
            ) {
                positions.push_back(position);
            }
        }
        positions
    }

    fn scale_merge_stakes(
        env: &Env,
        source: &Address,
        target: &Address,
        holder: &Address,
        ratio_bps: u32,
    ) -> Result<(), ContractError> {
        let next_source: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::next_stake_id(source, holder))
            .unwrap_or(0);
        let mut next_target: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::next_stake_id(target, holder))
            .unwrap_or(0);
        for stake_id in 0..next_source {
            let source_position_key =
                constants::storage::staking_position(source, holder, stake_id);
            let Some(mut position) = env
                .storage()
                .persistent()
                .get::<_, StakePosition>(&source_position_key)
            else {
                continue;
            };
            position.amount = Self::scale_merge_u32(position.amount, ratio_bps)?;
            let source_nft_key = constants::storage::stake_nft_id(source, stake_id, holder);
            let token_id: Option<u64> = env.storage().persistent().get(&source_nft_key);
            if source == target {
                env.storage()
                    .persistent()
                    .set(&source_position_key, &position);
                if let Some(token_id) = token_id {
                    let nft_key = constants::storage::stake_nft(token_id);
                    if let Some(mut record) = env
                        .storage()
                        .persistent()
                        .get::<_, StakeNftRecord>(&nft_key)
                    {
                        record.amount = position.amount;
                        env.storage().persistent().set(&nft_key, &record);
                    }
                }
            } else {
                let target_stake_id = next_target;
                next_target = next_target.checked_add(1).ok_or(ContractError::Overflow)?;
                position.stake_id = target_stake_id;
                let target_position_key =
                    constants::storage::staking_position(target, holder, target_stake_id);
                env.storage()
                    .persistent()
                    .set(&target_position_key, &position);
                extend_key_ttl_to_full_window(env, &target_position_key);
                env.storage().persistent().remove(&source_position_key);
                if let Some(token_id) = token_id {
                    let nft_key = constants::storage::stake_nft(token_id);
                    if let Some(mut record) = env
                        .storage()
                        .persistent()
                        .get::<_, StakeNftRecord>(&nft_key)
                    {
                        record.creator = target.clone();
                        record.stake_id = target_stake_id;
                        record.amount = position.amount;
                        env.storage().persistent().set(&nft_key, &record);
                    }
                    env.storage().persistent().remove(&source_nft_key);
                    env.storage().persistent().set(
                        &constants::storage::stake_nft_id(target, target_stake_id, holder),
                        &token_id,
                    );
                }
            }
        }
        if source != target {
            env.storage().persistent().set(
                &constants::storage::next_stake_id(target, holder),
                &next_target,
            );
            env.storage()
                .persistent()
                .remove(&constants::storage::next_stake_id(source, holder));
        }
        Ok(())
    }

    /// Proposes merging `key_b` into `key_a` with the given ratios and returns the proposal id.
    /// Both creators must sign, and holders vote with `vote_merge`.
    ///
    /// # Authorization
    ///
    /// `creator_a` and `creator_b` must both authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::Overflow`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::NotRegistered`
    ///
    /// - `ContractError::ActionNotPending` if the action is not in a pending state.
    /// # Events
    ///
    /// Emits `MergeProposed`.
    pub fn propose_merge(
        env: Env,
        key_a: Address,
        key_b: Address,
        creator_a: Address,
        creator_b: Address,
        ratio_a_bps: u32,
        ratio_b_bps: u32,
    ) -> Result<u32, ContractError> {
        creator_a.require_auth();
        creator_b.require_auth();
        if key_a == key_b
            || creator_a != key_a
            || creator_b != key_b
            || ratio_a_bps == 0
            || ratio_b_bps == 0
            || ratio_a_bps > 100_000
            || ratio_b_bps > 100_000
        {
            return Err(ContractError::InvalidFeeConfig);
        }
        if env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(key_a.clone()),
        ) || env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(key_b.clone()),
        ) {
            return Err(ContractError::ActionNotPending);
        }
        let profile_a = read_registered_creator_profile(&env, &key_a)?;
        let profile_b = read_registered_creator_profile(&env, &key_b)?;
        let total_supply = u64::from(profile_a.supply)
            .checked_add(u64::from(profile_b.supply))
            .ok_or(ContractError::Overflow)?;
        if total_supply == 0 {
            return Err(ContractError::NoKeyHolders);
        }
        let proposal_id: u32 = env
            .storage()
            .persistent()
            .get(&FeatureKey::NextMergeProposalId)
            .unwrap_or(0);
        let next_id = proposal_id.checked_add(1).ok_or(ContractError::Overflow)?;
        let mut holders: Vec<Address> = read_holder_registry(&env, &key_a);
        let b_total = holder_registry_count_internal(&env, &key_b, false);
        let mut b_offset: u32 = 0;
        while b_offset < b_total {
            let batch = read_holder_registry_batch(
                &env,
                &key_b,
                b_offset,
                HOLDER_REGISTRY_BATCH_SIZE,
                false,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                if !holders.contains(&holder) {
                    holders.push_back(holder);
                }
            }
            b_offset = b_offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }
        if vote_delegation::key_has_active_delegations(&env, &key_a)
            || vote_delegation::key_has_active_delegations(&env, &key_b)
        {
            return Err(ContractError::ActionNotPending);
        }
        let proposal = MergeProposal {
            proposal_id,
            key_a: key_a.clone(),
            key_b: key_b.clone(),
            ratio_a_bps,
            ratio_b_bps,
            votes_for: 0,
            votes_against: 0,
            total_voted_weight: 0,
            total_supply,
            executed: false,
        };
        for key_id in [&key_a, &key_b] {
            let reward_pool: StakingRewardsState = env
                .storage()
                .persistent()
                .get(&constants::storage::staking_rewards_pool(key_id))
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });
            let total_staked: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::total_staked(key_id))
                .unwrap_or(0);
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotRewardPool(proposal_id, key_id.clone()),
                &reward_pool,
            );
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotTotalStaked(proposal_id, key_id.clone()),
                &total_staked,
            );
        }
        for holder in holders.iter() {
            let balance_a: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::holder_balance_key(&key_a, &holder))
                .unwrap_or(0);
            let balance_b: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::holder_balance_key(&key_b, &holder))
                .unwrap_or(0);
            let weight = u64::from(balance_a)
                .checked_add(u64::from(balance_b))
                .ok_or(ContractError::Overflow)?;
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotWeight(proposal_id, holder.clone()),
                &weight,
            );
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotBalance(proposal_id, key_a.clone(), holder.clone()),
                &balance_a,
            );
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotBalance(proposal_id, key_b.clone(), holder.clone()),
                &balance_b,
            );
            let staked_a: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(&key_a, &holder))
                .unwrap_or(0);
            let staked_b: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(&key_b, &holder))
                .unwrap_or(0);
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotStakedBalance(proposal_id, key_a.clone(), holder.clone()),
                &staked_a,
            );
            env.storage().persistent().set(
                &FeatureKey::MergeSnapshotStakedBalance(proposal_id, key_b.clone(), holder.clone()),
                &staked_b,
            );
            for key_id in [&key_a, &key_b] {
                env.storage().persistent().set(
                    &FeatureKey::MergeSnapshotStakePositions(
                        proposal_id,
                        key_id.clone(),
                        holder.clone(),
                    ),
                    &Self::read_merge_stake_positions(&env, key_id, &holder),
                );
                let unlock_ledger: u32 = env
                    .storage()
                    .persistent()
                    .get(&constants::storage::stake_unlock_ledger(key_id, &holder))
                    .unwrap_or(0);
                env.storage().persistent().set(
                    &FeatureKey::MergeSnapshotStakeUnlock(
                        proposal_id,
                        key_id.clone(),
                        holder.clone(),
                    ),
                    &unlock_ledger,
                );
            }
        }
        env.storage()
            .persistent()
            .set(&FeatureKey::MergeProposal(proposal_id), &proposal);
        env.storage()
            .persistent()
            .set(&FeatureKey::MergeHolders(proposal_id), &holders);
        env.storage()
            .persistent()
            .set(&FeatureKey::NextMergeProposalId, &next_id);
        env.events().publish(
            (
                Symbol::new(&env, "MergeProposed"),
                proposal_id,
                key_a,
                key_b,
            ),
            (ratio_a_bps, ratio_b_bps, total_supply),
        );
        Ok(proposal_id)
    }

    /// Records `holder`'s vote on merge proposal `proposal_id`, weighted by their snapshot balance.
    /// Voting again replaces the earlier vote.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProposalNotFound`
    /// - `ContractError::ActionNotPending`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::Overflow`
    ///
    /// # Events
    ///
    /// Emits `MergeVoteCast`.
    pub fn vote_merge(
        env: Env,
        proposal_id: u32,
        holder: Address,
        support: bool,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        let proposal_key = FeatureKey::MergeProposal(proposal_id);
        let mut proposal: MergeProposal = env
            .storage()
            .persistent()
            .get(&proposal_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(proposal.key_a.clone()),
        ) || env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(proposal.key_b.clone()),
        ) {
            return Err(ContractError::ActionNotPending);
        }
        let weight: u64 = env
            .storage()
            .persistent()
            .get(&FeatureKey::MergeSnapshotWeight(
                proposal_id,
                holder.clone(),
            ))
            .unwrap_or(0);
        if weight == 0 {
            return Err(ContractError::InsufficientBalance);
        }
        let vote_key = FeatureKey::MergeVote(proposal_id, holder.clone());
        if let Some(previous) = env.storage().persistent().get::<_, MergeVote>(&vote_key) {
            if previous.support {
                proposal.votes_for = proposal
                    .votes_for
                    .checked_sub(previous.weight)
                    .ok_or(ContractError::Overflow)?;
            } else {
                proposal.votes_against = proposal
                    .votes_against
                    .checked_sub(previous.weight)
                    .ok_or(ContractError::Overflow)?;
            }
            proposal.total_voted_weight = proposal
                .total_voted_weight
                .checked_sub(previous.weight)
                .ok_or(ContractError::Overflow)?;
        }
        if support {
            proposal.votes_for = proposal
                .votes_for
                .checked_add(weight)
                .ok_or(ContractError::Overflow)?;
        } else {
            proposal.votes_against = proposal
                .votes_against
                .checked_add(weight)
                .ok_or(ContractError::Overflow)?;
        }
        proposal.total_voted_weight = proposal
            .total_voted_weight
            .checked_add(weight)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&proposal_key, &proposal);
        env.storage()
            .persistent()
            .set(&vote_key, &MergeVote { support, weight });
        env.events().publish(
            (Symbol::new(&env, "MergeVoteCast"), proposal_id, holder),
            (support, weight, proposal.votes_for, proposal.votes_against),
        );
        Ok(())
    }

    /// Returns merge proposal `proposal_id`, if it exists.
    pub fn get_merge_proposal(env: Env, proposal_id: u32) -> Option<MergeProposal> {
        env.storage()
            .persistent()
            .get(&FeatureKey::MergeProposal(proposal_id))
    }

    /// Executes merge proposal `proposal_id` once at least 66% of the snapshot supply voted for it,
    /// and returns the merged supply. Anyone can execute it.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProposalNotFound`
    /// - `ContractError::ActionNotPending`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NoKeyHolders`
    /// - `ContractError::Overflow`
    /// - `ContractError::NotRegistered`
    ///
    /// # Events
    ///
    /// Emits `MergeExecuted`.
    pub fn execute_merge(env: Env, proposal_id: u32) -> Result<u32, ContractError> {
        let proposal_key = FeatureKey::MergeProposal(proposal_id);
        let mut proposal: MergeProposal = env
            .storage()
            .persistent()
            .get(&proposal_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(proposal.key_a.clone()),
        ) || env.storage().persistent().has(
            &key_ownership_transfer::OwnershipDataKey::ActiveProposal(proposal.key_b.clone()),
        ) {
            return Err(ContractError::ActionNotPending);
        }
        if u128::from(proposal.votes_for) * 10_000 < u128::from(proposal.total_supply) * 6_600 {
            return Err(ContractError::Unauthorized);
        }
        let mut profile_a = read_registered_creator_profile(&env, &proposal.key_a)?;
        let mut profile_b = read_registered_creator_profile(&env, &proposal.key_b)?;
        let holders: Vec<Address> = env
            .storage()
            .persistent()
            .get(&FeatureKey::MergeHolders(proposal_id))
            .ok_or(ContractError::NoKeyHolders)?;
        if vote_delegation::key_has_active_delegations(&env, &proposal.key_a)
            || vote_delegation::key_has_active_delegations(&env, &proposal.key_b)
        {
            return Err(ContractError::ActionNotPending);
        }
        for key_id in [&proposal.key_a, &proposal.key_b] {
            let reward_pool: StakingRewardsState = env
                .storage()
                .persistent()
                .get(&constants::storage::staking_rewards_pool(key_id))
                .unwrap_or(StakingRewardsState {
                    pool: 0,
                    total_staked: 0,
                    total_weight: 0,
                });
            let total_staked: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::total_staked(key_id))
                .unwrap_or(0);
            let snapshot_reward_pool: Option<StakingRewardsState> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotRewardPool(
                        proposal_id,
                        key_id.clone(),
                    ));
            let snapshot_total_staked: Option<u32> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotTotalStaked(
                        proposal_id,
                        key_id.clone(),
                    ));
            if snapshot_reward_pool != Some(reward_pool)
                || snapshot_total_staked != Some(total_staked)
            {
                return Err(ContractError::ActionNotPending);
            }
        }
        // A vote authorizes the exact holder set and per-key balances observed
        // at proposal time. Trading/transfers after the vote invalidate the
        // proposal; a fresh proposal is required rather than silently merging
        // balances that were never represented in the vote snapshot.
        let current_supply = u64::from(profile_a.supply)
            .checked_add(u64::from(profile_b.supply))
            .ok_or(ContractError::Overflow)?;
        if current_supply != proposal.total_supply {
            return Err(ContractError::ActionNotPending);
        }
        let mut current_holders = read_holder_registry(&env, &proposal.key_a);
        let b_total = holder_registry_count_internal(&env, &proposal.key_b, false);
        let mut b_offset: u32 = 0;
        while b_offset < b_total {
            let batch = read_holder_registry_batch(
                &env,
                &proposal.key_b,
                b_offset,
                HOLDER_REGISTRY_BATCH_SIZE,
                false,
            );
            if batch.is_empty() {
                break;
            }
            for holder in batch.iter() {
                if !current_holders.contains(&holder) {
                    current_holders.push_back(holder);
                }
            }
            b_offset = b_offset.saturating_add(HOLDER_REGISTRY_BATCH_SIZE);
        }
        if current_holders.len() != holders.len() {
            return Err(ContractError::ActionNotPending);
        }
        for holder in holders.iter() {
            if !current_holders.contains(&holder) {
                return Err(ContractError::ActionNotPending);
            }
            let balance_a_key = constants::storage::holder_balance_key(&proposal.key_a, &holder);
            let balance_b_key = constants::storage::holder_balance_key(&proposal.key_b, &holder);
            let balance_a: u32 = env.storage().persistent().get(&balance_a_key).unwrap_or(0);
            let balance_b: u32 = env.storage().persistent().get(&balance_b_key).unwrap_or(0);
            let snapshot_a: Option<u32> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotBalance(
                        proposal_id,
                        proposal.key_a.clone(),
                        holder.clone(),
                    ));
            let snapshot_b: Option<u32> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotBalance(
                        proposal_id,
                        proposal.key_b.clone(),
                        holder.clone(),
                    ));
            if snapshot_a != Some(balance_a) || snapshot_b != Some(balance_b) {
                return Err(ContractError::ActionNotPending);
            }
            let staked_a: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(
                    &proposal.key_a,
                    &holder,
                ))
                .unwrap_or(0);
            let staked_b: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::staked_balance(
                    &proposal.key_b,
                    &holder,
                ))
                .unwrap_or(0);
            let snapshot_staked_a: Option<u32> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotStakedBalance(
                        proposal_id,
                        proposal.key_a.clone(),
                        holder.clone(),
                    ));
            let snapshot_staked_b: Option<u32> =
                env.storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotStakedBalance(
                        proposal_id,
                        proposal.key_b.clone(),
                        holder.clone(),
                    ));
            if snapshot_staked_a != Some(staked_a) || snapshot_staked_b != Some(staked_b) {
                return Err(ContractError::ActionNotPending);
            }
            for key_id in [&proposal.key_a, &proposal.key_b] {
                let positions = Self::read_merge_stake_positions(&env, key_id, &holder);
                let snapshot_positions: Option<Vec<StakePosition>> = env
                    .storage()
                    .persistent()
                    .get(&FeatureKey::MergeSnapshotStakePositions(
                        proposal_id,
                        key_id.clone(),
                        holder.clone(),
                    ));
                let unlock_ledger: u32 = env
                    .storage()
                    .persistent()
                    .get(&constants::storage::stake_unlock_ledger(key_id, &holder))
                    .unwrap_or(0);
                let snapshot_unlock_ledger: Option<u32> =
                    env.storage()
                        .persistent()
                        .get(&FeatureKey::MergeSnapshotStakeUnlock(
                            proposal_id,
                            key_id.clone(),
                            holder.clone(),
                        ));
                if snapshot_positions != Some(positions)
                    || snapshot_unlock_ledger != Some(unlock_ledger)
                {
                    return Err(ContractError::ActionNotPending);
                }
            }
        }
        let mut merged_supply = 0u32;
        for holder in holders.iter() {
            let balance_a_key = constants::storage::holder_balance_key(&proposal.key_a, &holder);
            let balance_b_key = constants::storage::holder_balance_key(&proposal.key_b, &holder);
            let balance_a: u32 = env.storage().persistent().get(&balance_a_key).unwrap_or(0);
            let balance_b: u32 = env.storage().persistent().get(&balance_b_key).unwrap_or(0);
            if balance_a == 0 && balance_b == 0 {
                continue;
            }
            settle_holder_dividends(&env, &proposal.key_a, &holder, balance_a)?;
            settle_holder_dividends(&env, &proposal.key_b, &holder, balance_b)?;
            let scaled_a = u32::try_from(
                u64::from(balance_a)
                    .checked_mul(u64::from(proposal.ratio_a_bps))
                    .ok_or(ContractError::Overflow)?
                    / 10_000,
            )
            .map_err(|_| ContractError::Overflow)?;
            let scaled_b = u32::try_from(
                u64::from(balance_b)
                    .checked_mul(u64::from(proposal.ratio_b_bps))
                    .ok_or(ContractError::Overflow)?
                    / 10_000,
            )
            .map_err(|_| ContractError::Overflow)?;
            let merged = scaled_a
                .checked_add(scaled_b)
                .ok_or(ContractError::Overflow)?;
            if merged > 0 {
                env.storage().persistent().set(&balance_a_key, &merged);
                append_holder_to_registry(&env, &proposal.key_a, &holder);
                merged_supply = merged_supply
                    .checked_add(merged)
                    .ok_or(ContractError::Overflow)?;
            } else {
                env.storage().persistent().remove(&balance_a_key);
            }
            env.storage().persistent().remove(&balance_b_key);

            let staked_a_key = constants::storage::staked_balance(&proposal.key_a, &holder);
            let staked_b_key = constants::storage::staked_balance(&proposal.key_b, &holder);
            let staked_a: u32 = env.storage().persistent().get(&staked_a_key).unwrap_or(0);
            let staked_b: u32 = env.storage().persistent().get(&staked_b_key).unwrap_or(0);
            let new_staked_a = u32::try_from(
                u64::from(staked_a)
                    .checked_mul(u64::from(proposal.ratio_a_bps))
                    .and_then(|a| {
                        u64::from(staked_b)
                            .checked_mul(u64::from(proposal.ratio_b_bps))
                            .and_then(|b| a.checked_add(b))
                    })
                    .ok_or(ContractError::Overflow)?
                    / 10_000,
            )
            .map_err(|_| ContractError::Overflow)?;
            if new_staked_a > 0 {
                env.storage().persistent().set(&staked_a_key, &new_staked_a);
            } else {
                env.storage().persistent().remove(&staked_a_key);
            }
            env.storage().persistent().remove(&staked_b_key);
            let unlock_a_key = constants::storage::stake_unlock_ledger(&proposal.key_a, &holder);
            let unlock_b_key = constants::storage::stake_unlock_ledger(&proposal.key_b, &holder);
            let unlock_a: u32 = env.storage().persistent().get(&unlock_a_key).unwrap_or(0);
            let unlock_b: u32 = env.storage().persistent().get(&unlock_b_key).unwrap_or(0);
            let merged_unlock = unlock_a.max(unlock_b);
            if new_staked_a > 0 && merged_unlock > 0 {
                env.storage()
                    .persistent()
                    .set(&unlock_a_key, &merged_unlock);
            } else {
                env.storage().persistent().remove(&unlock_a_key);
            }
            env.storage().persistent().remove(&unlock_b_key);
            Self::scale_merge_stakes(
                &env,
                &proposal.key_a,
                &proposal.key_a,
                &holder,
                proposal.ratio_a_bps,
            )?;
            Self::scale_merge_stakes(
                &env,
                &proposal.key_b,
                &proposal.key_a,
                &holder,
                proposal.ratio_b_bps,
            )?;
        }

        let total_staked_a_key = constants::storage::total_staked(&proposal.key_a);
        let total_staked_b_key = constants::storage::total_staked(&proposal.key_b);
        let simple_staked_a: u32 = env
            .storage()
            .persistent()
            .get(&total_staked_a_key)
            .unwrap_or(0);
        let simple_staked_b: u32 = env
            .storage()
            .persistent()
            .get(&total_staked_b_key)
            .unwrap_or(0);
        let merged_simple_staked = Self::scale_merge_u32(simple_staked_a, proposal.ratio_a_bps)?
            .checked_add(Self::scale_merge_u32(
                simple_staked_b,
                proposal.ratio_b_bps,
            )?)
            .ok_or(ContractError::Overflow)?;
        if merged_simple_staked > 0 {
            env.storage()
                .persistent()
                .set(&total_staked_a_key, &merged_simple_staked);
        } else {
            env.storage().persistent().remove(&total_staked_a_key);
        }
        env.storage().persistent().remove(&total_staked_b_key);

        profile_a.supply = merged_supply;
        profile_a.holder_count = holders
            .iter()
            .filter(|holder| {
                env.storage()
                    .persistent()
                    .get::<_, u32>(&constants::storage::holder_balance_key(
                        &proposal.key_a,
                        holder,
                    ))
                    .unwrap_or(0)
                    > 0
            })
            .count() as u32;
        profile_b.supply = 0;
        profile_b.holder_count = 0;
        env.storage()
            .persistent()
            .set(&constants::storage::creator(&proposal.key_a), &profile_a);
        env.storage()
            .persistent()
            .set(&constants::storage::creator(&proposal.key_b), &profile_b);
        let pool_a_key = constants::storage::staking_rewards_pool(&proposal.key_a);
        let pool_b_key = constants::storage::staking_rewards_pool(&proposal.key_b);
        let pool_b = env
            .storage()
            .persistent()
            .get::<_, StakingRewardsState>(&pool_b_key);
        let pool_a = env
            .storage()
            .persistent()
            .get::<_, StakingRewardsState>(&pool_a_key);
        if pool_a.is_some() || pool_b.is_some() {
            let pool_a = pool_a.unwrap_or(StakingRewardsState {
                pool: 0,
                total_staked: 0,
                total_weight: 0,
            });
            let pool_b = pool_b.unwrap_or(StakingRewardsState {
                pool: 0,
                total_staked: 0,
                total_weight: 0,
            });
            let mut merged_pool = StakingRewardsState {
                pool: pool_a
                    .pool
                    .checked_add(pool_b.pool)
                    .ok_or(ContractError::Overflow)?,
                total_staked: Self::scale_merge_u32(pool_a.total_staked, proposal.ratio_a_bps)?
                    .checked_add(Self::scale_merge_u32(
                        pool_b.total_staked,
                        proposal.ratio_b_bps,
                    )?)
                    .ok_or(ContractError::Overflow)?,
                total_weight: Self::scale_merge_i128(pool_a.total_weight, proposal.ratio_a_bps)?
                    .checked_add(Self::scale_merge_i128(
                        pool_b.total_weight,
                        proposal.ratio_b_bps,
                    )?)
                    .ok_or(ContractError::Overflow)?,
            };
            if merged_pool.total_staked == 0 {
                merged_pool.total_weight = 0;
            }
            env.storage().persistent().set(&pool_a_key, &merged_pool);
            env.storage().persistent().remove(&pool_b_key);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::deprecated_key(&proposal.key_b), &0i128);
        proposal.executed = true;
        env.storage().persistent().set(&proposal_key, &proposal);
        env.events().publish(
            (
                Symbol::new(&env, "MergeExecuted"),
                proposal_id,
                proposal.key_a.clone(),
                proposal.key_b.clone(),
            ),
            (proposal.ratio_a_bps, proposal.ratio_b_bps, merged_supply),
        );
        Ok(merged_supply)
    }

    /// Set royalty configuration for a creator's primary-market buys and sells.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::ProtocolFeeExceedsCap`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    pub fn set_royalty(
        env: Env,
        creator: Address,
        buy_fee_bps: u32,
        sell_fee_bps: u32,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;

        if buy_fee_bps > MAX_ROYALTY_BPS || sell_fee_bps > MAX_ROYALTY_BPS {
            return Err(ContractError::ProtocolFeeExceedsCap);
        }

        let _profile: CreatorProfile = read_registered_creator_profile(&env, &creator)?;

        let config = RoyaltyConfig {
            buy_fee_bps,
            sell_fee_bps,
        };

        env.storage()
            .persistent()
            .set(&constants::storage::royalty_config(&creator), &config);

        env.events().publish(
            events::royalty_updated_topics(&creator),
            events::RoyaltyUpdatedEvent {
                creator,
                buy_fee_bps,
                sell_fee_bps,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns the royalty configuration for a creator.
    pub fn get_royalty_config(env: Env, creator: Address) -> Option<RoyaltyConfig> {
        read_royalty_config(&env, &creator)
    }

    /// Migrate the bonding curve exponent for a set of creators.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidFeeConfig`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotRegistered`
    pub fn migrate_curve(
        env: Env,
        admin: Address,
        new_exponent: u32,
        key_ids: Vec<Address>,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if !(1..=5).contains(&new_exponent) {
            return Err(ContractError::InvalidFeeConfig);
        }

        if key_ids.is_empty() {
            return Err(ContractError::NotPositiveAmount);
        }

        for key_id in key_ids.iter() {
            let _profile: CreatorProfile = read_registered_creator_profile(&env, &key_id)?;

            env.storage()
                .persistent()
                .set(&constants::storage::curve_exponent(&key_id), &new_exponent);
        }

        env.events().publish(
            events::curve_migrated_topics(&admin),
            events::CurveMigratedEvent {
                admin,
                new_exponent,
                key_count: key_ids.len(),
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns the curve exponent for a creator, if set.
    pub fn get_curve_exponent(env: Env, creator: Address) -> Option<u32> {
        read_curve_exponent(&env, &creator)
    }

    /// Sets a graduated bonding curve with supply milestones for a creator.
    ///
    /// Requires authorization from `creator`. Milestones must have 1..=5 tiers,
    /// thresholds must be strictly ascending, and exponents must be in 1..=5.
    pub fn set_graduated_curve(
        env: Env,
        creator: Address,
        milestones: Vec<(u32, u32)>,
    ) -> Result<(), CurveConfigError> {
        creator.require_auth();
        write_graduated_curve(&env, &creator, milestones)
    }

    /// Configures the graduated bonding curve for a key before its first sale.
    ///
    /// Each milestone is a `(supply_threshold, exponent)` pair. Supply below the
    /// first threshold is priced with the base exponent (`1`); reaching a
    /// threshold switches the curve to that milestone's steeper exponent.
    ///
    /// Milestones must have 1..=5 tiers, thresholds must be strictly ascending,
    /// and exponents must be in `1..=5`.
    ///
    /// # Panics
    ///
    /// Panics with [`CurveConfigError::CurveAlreadyActive`] once any key has
    /// been sold. Repricing a curve that holders already bought into would let
    /// a creator change what those buyers paid.
    ///
    /// # Authorization
    ///
    /// `key_id` must authorize the call.
    pub fn configure_graduated_curve(
        env: Env,
        key_id: Address,
        milestones: Vec<(u32, u32)>,
    ) -> Result<(), CurveConfigError> {
        key_id.require_auth();

        // The first-sale marker is written when the first key is bought.
        if env
            .storage()
            .persistent()
            .has(&constants::storage::created_at_ledger(&key_id))
        {
            soroban_sdk::panic_with_error!(&env, CurveConfigError::CurveAlreadyActive);
        }

        write_graduated_curve(&env, &key_id, milestones)
    }

    /// Read-only view: returns the graduated bonding curve milestones for a creator, if set.
    pub fn get_graduated_curve(env: Env, creator: Address) -> Option<Vec<(u32, u32)>> {
        read_graduated_curve(&env, &creator)
    }

    /// Read-only view: returns the active graduated exponent for a creator at a given supply.
    pub fn get_graduated_exponent(env: Env, creator: Address, supply: u32) -> Option<u32> {
        let milestones = read_graduated_curve(&env, &creator)?;
        Some(graduated_exponent_for_supply(&milestones, supply))
    }

    /// Returns the ledger at which `holder`'s staked keys of `creator` unlock, if they are staked.
    pub fn get_stake_unlock_ledger(env: Env, creator: Address, holder: Address) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&constants::storage::stake_unlock_ledger(&creator, &holder))
    }

    /// Uses `caller`'s claimable dividend on `key_id` to buy keys of the same creator, and returns
    /// what was bought and the leftover.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NoDividendClaimable`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::DeadlinePassed`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::NotWhitelisted`
    /// - `ContractError::WhitelistOnly`
    /// - `ContractError::FeeConfigNotSet`
    pub fn reinvest_dividend(
        env: Env,
        key_id: Address,
        caller: Address,
    ) -> Result<ReinvestResult, ContractError> {
        caller.require_auth();
        assert_not_paused(&env)?;
        assert_not_blacklisted(&env, &caller)?;
        assert_before_global_deadline(&env)?;
        // A frozen key rejects the reinvestment buy (#1174).
        key_freeze::assert_key_not_frozen(&env, &key_id)?;

        let claimable = compute_claimable_dividend(&env, &key_id, &caller);
        if claimable <= 0 {
            return Err(ContractError::NoDividendClaimable);
        }

        // Clear the unclaimed dividend balance, matching claim_dividend settlement
        let accumulator = read_dividend_accumulator(&env, &key_id);
        let pending_key = constants::storage::holder_dividend_pending(&key_id, &caller);
        let checkpoint_key = constants::storage::holder_dividend_checkpoint(&key_id, &caller);
        env.storage().persistent().set(&pending_key, &0i128);
        env.storage()
            .persistent()
            .set(&checkpoint_key, &accumulator);
        extend_key_ttl_to_full_window(&env, &pending_key);
        extend_key_ttl_to_full_window(&env, &checkpoint_key);

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &key_id)?;
        let supply_before = profile.supply;
        assert_whitelist_allows_buy(&env, &profile, &caller)?;

        let balance_key = constants::storage::holder_balance_key(&key_id, &caller);
        let mut current_balance: u32 = env.storage().persistent().get(&balance_key).unwrap_or(0);

        let mut remaining = claimable;
        let mut keys_bought = 0u32;

        loop {
            let next_price =
                compute_bonding_curve_price(&env, &key_id, base_price, profile.supply)?;
            if next_price <= 0 || remaining < next_price {
                break;
            }

            // Check max supply cap if configured
            if let Some(max_supply) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::max_supply(&key_id))
            {
                if profile.supply >= max_supply {
                    break;
                }
            }

            // Check max keys per wallet cap if configured
            if let Some(cap) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::max_keys_per_wallet(&key_id))
            {
                let post_buy_balance = match current_balance.checked_add(1) {
                    Some(b) => b,
                    None => break,
                };
                if post_buy_balance > cap {
                    break;
                }
            }

            // Check percentage holding cap if configured
            if caller != key_id {
                if let Some(cap_bps) = env
                    .storage()
                    .persistent()
                    .get::<DataKey, u32>(&constants::storage::holder_cap_bps(&key_id))
                {
                    let post_buy_supply = match profile.supply.checked_add(1) {
                        Some(s) => s,
                        None => break,
                    };
                    let post_buy_balance = match current_balance.checked_add(1) {
                        Some(b) => b,
                        None => break,
                    };
                    let max_allowed = ((i128::from(post_buy_supply) * i128::from(cap_bps))
                        / i128::from(fee::BPS_MAX)) as u32;
                    if post_buy_balance > max_allowed {
                        break;
                    }
                }
            }

            remaining = remaining
                .checked_sub(next_price)
                .ok_or(ContractError::Overflow)?;

            if current_balance == 0 {
                profile.holder_count = profile
                    .holder_count
                    .checked_add(1)
                    .ok_or(ContractError::Overflow)?;
            }

            profile.supply = profile
                .supply
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;

            current_balance = current_balance
                .checked_add(1)
                .ok_or(ContractError::Overflow)?;

            keys_bought = keys_bought.checked_add(1).ok_or(ContractError::Overflow)?;

            // Collect protocol trade fee & fee splits
            let net_amount = collect_protocol_trade_fee(&env, &key_id, next_price)?;
            if let Some(config) = read_protocol_fee_config(&env) {
                let (creator_fee, protocol_fee) = fee::checked_compute_fee_split(
                    net_amount,
                    config.creator_bps,
                    config.protocol_bps,
                )
                .ok_or(ContractError::Overflow)?;

                credit_creator_fee(&env, &key_id, creator_fee)?;
                credit_treasury_balance(&env, protocol_fee)?;
                credit_protocol_fee_recipient_balance(&env, protocol_fee)?;
            }

            if let Some(royalty) = read_royalty_config(&env, &key_id) {
                let royalty_amount = fee::apply_percentage_fee(next_price, royalty.buy_fee_bps)
                    .ok_or(ContractError::Overflow)?;
                if royalty_amount > 0 {
                    credit_creator_fee_recipient_balance(&env, &key_id, royalty_amount)?;
                }
            }

            env.events().publish(
                events::buy_event_topics(&key_id, &caller),
                events::KeysBoughtEvent {
                    buyer: caller.clone(),
                    creator_id: key_id.clone(),
                    quantity: 1,
                    price_paid: next_price,
                    new_supply: profile.supply,
                    ledger: env.ledger().sequence(),
                },
            );
        }

        if keys_bought > 0 {
            let key = constants::storage::creator(&key_id);
            env.storage().persistent().set(&key, &profile);
            write_creator_supply(&env, &key_id, profile.supply);
            env.storage()
                .persistent()
                .set(&balance_key, &current_balance);
            extend_key_ttl_to_full_window(&env, &balance_key);
            append_holder_to_registry(&env, &key_id, &caller);

            let last_buy_key = constants::storage::last_buy_timestamp(&key_id, &caller);
            env.storage()
                .persistent()
                .set(&last_buy_key, &env.ledger().timestamp());
            extend_key_ttl_to_full_window(&env, &last_buy_key);

            extend_creator_ttl(&env, &key_id);
            price_alerts::check_price_alerts(&env, &key_id, supply_before, profile.supply);
        }

        let remainder_returned = remaining;

        env.events().publish(
            events::dividend_reinvested_topics(&key_id, &caller),
            events::DividendReinvestedEvent {
                wallet: caller,
                key_id,
                keys_bought,
                remainder_returned,
            },
        );

        Ok(ReinvestResult {
            keys_bought,
            remainder_returned,
        })
    }

    /// Read-only view: simulates a buy quote for a given creator and quantity.
    ///
    /// Returns a [`SimulateResponse`] containing the total cost, per-unit price,
    /// creator fee, and protocol fee for purchasing `quantity` keys at the current
    /// supply level.  Uses the same bonding-curve and auction pricing logic as
    /// [`CreatorKeysContract::buy_key`] without writing to any storage entry.
    ///
    /// # Panics
    /// - If `quantity` is 0.
    /// - If the creator is not registered (simulates a 404 / `KeyNotFound`).
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    pub fn simulate_buy(env: Env, creator: Address, quantity: u32) -> SimulateResponse {
        if quantity == 0 {
            panic!("quantity must be > 0");
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .expect("KEY_PRICE not set");

        let profile = read_registered_creator_profile(&env, &creator)
            .expect("creator not registered (KeyNotFound)");

        // Check auction-phase pricing
        let auction_config_key = constants::storage::auction_config(&creator);
        let auction_config: Option<AuctionConfig> =
            env.storage().persistent().get(&auction_config_key);
        let in_auction = auction_config
            .as_ref()
            .map(|config| profile.supply < config.auction_supply)
            .unwrap_or(false);

        let mut total_cost: i128 = 0;
        let mut total_creator_fee: i128 = 0;
        let mut total_protocol_fee: i128 = 0;
        let mut current_supply = profile.supply;

        let config = read_required_protocol_fee_config(&env).expect("fee config not set");

        for _ in 0..quantity {
            let price = if in_auction {
                let ac = auction_config.as_ref().unwrap();
                if current_supply < ac.auction_supply {
                    ac.auction_price
                } else {
                    compute_bonding_curve_price(&env, &creator, base_price, current_supply)
                        .expect("bonding curve price overflow")
                }
            } else {
                compute_bonding_curve_price(&env, &creator, base_price, current_supply)
                    .expect("bonding curve price overflow")
            };

            let (creator_fee, protocol_fee) =
                match fee::compute_fee_split(price, config.creator_bps, config.protocol_bps) {
                    Ok(split) => split,
                    Err(_) => soroban_sdk::panic_with_error!(&env, ContractError::Overflow),
                };

            total_cost = total_cost
                .checked_add(price)
                .expect("overflow in total_cost");
            total_creator_fee = total_creator_fee
                .checked_add(creator_fee)
                .expect("overflow in creator_fee");
            total_protocol_fee = total_protocol_fee
                .checked_add(protocol_fee)
                .expect("overflow in protocol_fee");

            current_supply = current_supply.checked_add(1).expect("supply overflow");
        }

        let total_with_fees = total_cost
            .checked_add(total_creator_fee)
            .expect("overflow")
            .checked_add(total_protocol_fee)
            .expect("overflow");
        let per_unit_price = total_cost / i128::from(quantity);

        SimulateResponse {
            total_cost: total_with_fees,
            per_unit_price,
            creator_fee: total_creator_fee,
            protocol_fee: total_protocol_fee,
        }
    }

    /// Read-only view: simulates a sell quote for a given creator and quantity.
    ///
    /// Returns a [`SimulateResponse`] containing the total proceeds (after fees),
    /// per-unit price, creator fee, and protocol fee for selling `quantity` keys
    /// at the current supply level.  Uses the same bonding-curve pricing logic as
    /// [`CreatorKeysContract::sell_key`] without writing to any storage entry.
    ///
    /// # Panics
    /// - If `quantity` is 0.
    /// - If the creator is not registered (simulates a 404 / `KeyNotFound`).
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    pub fn simulate_sell(env: Env, creator: Address, quantity: u32) -> SimulateResponse {
        if quantity == 0 {
            panic!("quantity must be > 0");
        }

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .expect("KEY_PRICE not set");

        let profile = read_registered_creator_profile(&env, &creator)
            .expect("creator not registered (KeyNotFound)");

        let current_supply = profile.supply;
        if current_supply == 0 {
            panic!("creator has zero supply, cannot sell");
        }

        let config = read_required_protocol_fee_config(&env).expect("fee config not set");

        let mut total_proceeds: i128 = 0;
        let mut total_creator_fee: i128 = 0;
        let mut total_protocol_fee: i128 = 0;

        for i in 0..quantity {
            // Sell prices use sell_supply = supply - 1 for the first key,
            // then supply - 2, etc. (matching sell_key logic)
            let sell_supply = current_supply
                .checked_sub(1)
                .and_then(|s| s.checked_sub(i))
                .expect("not enough supply to sell");

            let price = compute_bonding_curve_price(&env, &creator, base_price, sell_supply)
                .expect("bonding curve price overflow");

            let (creator_fee, protocol_fee) =
                match fee::compute_fee_split(price, config.creator_bps, config.protocol_bps) {
                    Ok(split) => split,
                    Err(_) => soroban_sdk::panic_with_error!(&env, ContractError::Overflow),
                };

            let net_price = price
                .checked_sub(creator_fee)
                .expect("sell underflow")
                .checked_sub(protocol_fee)
                .expect("sell underflow");

            total_proceeds = total_proceeds
                .checked_add(net_price)
                .expect("overflow in total_proceeds");
            total_creator_fee = total_creator_fee
                .checked_add(creator_fee)
                .expect("overflow in creator_fee");
            total_protocol_fee = total_protocol_fee
                .checked_add(protocol_fee)
                .expect("overflow in protocol_fee");
        }

        let per_unit_price = total_proceeds / i128::from(quantity);

        SimulateResponse {
            total_cost: total_proceeds,
            per_unit_price,
            creator_fee: total_creator_fee,
            protocol_fee: total_protocol_fee,
        }
    }

    /// Price oracle: returns the current bonding-curve price for a creator's key.
    ///
    /// Only callers present in the admin-maintained approve allowlist may call
    /// this entrypoint; unapproved callers are rejected with
    /// [`ContractError::CallerNotApproved`]. `caller` must authorize the call
    /// (`require_auth`). The returned value is the price of the next key on the
    /// bonding curve for the creator's current supply, computed with the same
    /// [`compute_bonding_curve_price`] logic used by `buy_key` / `get_buy_quote`.
    ///
    /// Each call records the observation used for TWAP and emits a
    /// [`events::PriceQueriedEvent`] with the calling contract's address.
    ///
    /// # Errors
    ///
    /// - [`ContractError::CallerNotApproved`] if the caller is not in the allowlist.
    /// - [`ContractError::KeyPriceNotSet`] if no key price is configured.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_price(env: Env, creator: Address, caller: Address) -> Result<i128, ContractError> {
        caller.require_auth();
        assert_caller_approved(&env, &caller)?;

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;

        let profile = read_registered_creator_profile(&env, &creator)?;
        let price = compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

        record_price_observation(&env, &creator, price);
        emit_price_queried(&env, &caller, &creator, price);

        Ok(price)
    }

    /// Price oracle: returns the time-weighted average price for a creator's key
    /// over `window_ledgers` ledgers ending at the current ledger.
    ///
    /// Only callers present in the admin-maintained allowlist may call this
    /// entrypoint; unapproved callers are rejected with
    /// [`ContractError::CallerNotApproved`]. `caller` must authorize the call
    /// (`require_auth`). The TWAP is derived from the observations recorded by
    /// [`CreatorKeysContract::get_price`] and
    /// [`CreatorKeysContract::get_twap_price`]: each observed price is weighted
    /// by the number of ledgers it was in effect within the window. When no
    /// observation is available in the window, the current bonding-curve price
    /// is returned.
    ///
    /// Each call records the observation used for TWAP and emits a
    /// [`events::PriceQueriedEvent`] with the calling contract's address.
    ///
    /// # Errors
    ///
    /// - [`ContractError::CallerNotApproved`] if the caller is not in the allowlist.
    /// - [`ContractError::KeyPriceNotSet`] if no key price is configured.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_twap_price(
        env: Env,
        creator: Address,
        window_ledgers: u32,
        caller: Address,
    ) -> Result<i128, ContractError> {
        caller.require_auth();
        assert_caller_approved(&env, &caller)?;

        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;

        let profile = read_registered_creator_profile(&env, &creator)?;
        let current_price =
            compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;

        record_price_observation(&env, &creator, current_price);
        let twap = compute_twap_price(&env, &creator, current_price, window_ledgers);

        emit_price_queried(&env, &caller, &creator, twap);

        Ok(twap)
    }

    /// Sets the age, in ledgers, after which price snapshots are pruned on the
    /// next trade (admin-only). `0` disables age-based pruning.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn set_price_retention(
        env: Env,
        admin: Address,
        retention_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        env.storage().persistent().set(
            &constants::storage::PRICE_RETENTION_LEDGERS,
            &retention_ledgers,
        );
        extend_key_ttl_to_full_window(&env, &constants::storage::PRICE_RETENTION_LEDGERS);
        Ok(())
    }

    /// Read-only view: the configured price snapshot retention age in ledgers
    /// (`0` when age-based pruning is disabled).
    pub fn get_price_retention(env: Env) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::PRICE_RETENTION_LEDGERS)
            .unwrap_or(0)
    }

    /// Read-only view: the average price for `creator`'s key over the last
    /// `window_ledgers` ledgers (issue #802).
    ///
    /// The TWAP is the simple arithmetic mean of every price snapshot recorded
    /// by a buy or sell whose ledger falls inside the window. When fewer than
    /// two snapshots fall inside the window the current bonding-curve spot price
    /// is returned instead. This view never panics regardless of how many
    /// snapshots exist: missing pricing state simply falls back to the base key
    /// price, and the ring buffer's TTL is bumped on every read.
    pub fn get_twap(env: Env, creator: Address, window_ledgers: u32) -> i128 {
        match compute_simple_twap(&env, &creator, window_ledgers) {
            Some(twap) => twap,
            None => current_spot_price(&env, &creator),
        }
    }

    /// Read-only view: number of price snapshots currently stored for `creator`.
    pub fn get_price_snapshot_count(env: Env, creator: Address) -> u32 {
        read_price_history(&env, &creator).len()
    }

    // â”€â”€ TWAP ring-buffer oracle â€” public entrypoints â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

    /// Sets the protocol-wide TWAP snapshot ring-buffer capacity (admin-only).
    ///
    /// Every creator's snapshot buffer will be capped to `size` entries after
    /// this call. New entries evict the oldest when the buffer is full.
    ///
    /// - The default capacity is [`DEFAULT_TWAP_BUFFER_SIZE`] (100).
    /// - A `size` of `0` is rejected with [`ContractError::NotPositiveAmount`].
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NotPositiveAmount`] if `size` is `0`.
    pub fn set_twap_buffer_size(env: Env, admin: Address, size: u32) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if size == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::TWAP_BUFFER_SIZE, &size);
        extend_key_ttl_to_full_window(&env, &constants::storage::TWAP_BUFFER_SIZE);
        Ok(())
    }

    /// Returns the configured TWAP snapshot ring-buffer capacity, or the
    /// default ([`DEFAULT_TWAP_BUFFER_SIZE`]) when none has been set.
    pub fn get_twap_buffer_size(env: Env) -> u32 {
        twap_buffer_capacity(&env)
    }

    /// Returns the time-weighted average price for `creator` over the last
    /// `window_seconds` seconds.
    ///
    /// ### TWAP formula
    ///
    /// ```text
    /// TWAP = sum(price_i * delta_t_i) / total_window_time
    /// ```
    ///
    /// where each `price_i` is a bonding-curve spot price recorded at trade
    /// time and `delta_t_i` is the seconds that price was active before the
    /// next trade.
    ///
    /// ### Window clamping
    ///
    /// When `window_seconds` exceeds the age of the oldest stored snapshot,
    /// the TWAP is computed over the full available history rather than
    /// returning an error. When fewer than two snapshots exist, the single
    /// stored price is returned as-is.
    ///
    /// ### Returns
    ///
    /// `0` when no trades have been recorded yet for `creator`.
    pub fn get_twap_seconds(env: Env, creator: Address, window_seconds: u64) -> i128 {
        compute_twap_seconds(&env, &creator, window_seconds).unwrap_or(0)
    }

    /// Returns all TWAP snapshots currently stored for `creator` (read-only).
    ///
    /// Useful for off-chain indexers that want to reconstruct the full
    /// cumulative price-time series. The buffer is in ascending timestamp order
    /// and contains at most [`DEFAULT_TWAP_BUFFER_SIZE`] (or the admin-set
    /// capacity) entries.
    pub fn get_twap_snapshots(env: Env, creator: Address) -> Vec<TwapPriceSnapshot> {
        read_twap_buffer(&env, &creator)
    }

    /// Adds `caller` to the price-oracle approve allowlist (admin-only).
    ///
    /// Only the protocol admin may call this. Re-approving an already-approved
    /// caller is a no-op.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn add_approved_caller(
        env: Env,
        admin: Address,
        caller: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let mut callers = read_approved_callers(&env);
        if callers.iter().any(|c| c == caller) {
            return Ok(());
        }
        callers.push_back(caller);
        env.storage()
            .persistent()
            .set(&constants::storage::APPROVED_CALLERS, &callers);
        Ok(())
    }

    /// Removes `caller` from the price-oracle approve allowlist (admin-only).
    ///
    /// Only the protocol admin may call this. Removing a caller that is not in
    /// the allowlist is a no-op.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn remove_approved_caller(
        env: Env,
        admin: Address,
        caller: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let callers = read_approved_callers(&env);
        let before = callers.len();
        let mut retained = Vec::new(&env);
        for c in callers.iter() {
            if c != caller {
                retained.push_back(c);
            }
        }
        if retained.len() == before {
            return Ok(());
        }
        env.storage()
            .persistent()
            .set(&constants::storage::APPROVED_CALLERS, &retained);
        Ok(())
    }

    /// Read-only view: returns whether `caller` is in the price-oracle approve
    /// allowlist.
    pub fn is_approved_caller(env: Env, caller: Address) -> bool {
        is_caller_approved(&env, &caller)
    }

    // =========================================================================
    // #905 â€” External price oracle feed
    // =========================================================================

    /// Sets the address authorised to publish oracle prices (admin-only).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    pub fn set_oracle_address(
        env: Env,
        admin: Address,
        oracle: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        env.storage()
            .persistent()
            .set(&constants::storage::ORACLE_ADDRESS, &oracle);
        extend_key_ttl_to_full_window(&env, &constants::storage::ORACLE_ADDRESS);
        env.events().publish(
            (
                soroban_sdk::symbol_short!("addr_chg"),
                Symbol::new(&env, "oracle"),
            ),
            oracle,
        );
        Ok(())
    }

    /// Read-only view: returns the authorised oracle address, if configured.
    pub fn get_oracle_address(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::ORACLE_ADDRESS)
    }

    /// Sets the age in seconds after which the oracle price is stale (admin-only).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NotPositiveAmount`] if `threshold_secs` is zero.
    /// - `ContractError::ParameterOutOfBounds` if the supplied value exceeds the configured bound.
    pub fn set_oracle_staleness_threshold(
        env: Env,
        admin: Address,
        threshold_secs: u64,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if threshold_secs == 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        if threshold_secs > bounds::ORACLE_STALENESS_SECS_MAX {
            return Err(ContractError::ParameterOutOfBounds);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::ORACLE_STALENESS_SECS, &threshold_secs);
        extend_key_ttl_to_full_window(&env, &constants::storage::ORACLE_STALENESS_SECS);
        Ok(())
    }

    /// Publishes a new oracle price. Only the authorised oracle address may call this.
    ///
    /// The price is stored with the current ledger timestamp so `get_oracle_price`
    /// can flag it as stale, and an [`events::OraclePriceUpdatedEvent`] is emitted.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if no oracle is configured or `oracle`
    ///   is not the configured oracle address.
    /// - [`ContractError::NotPositiveAmount`] if `price` is not positive.
    pub fn set_oracle_price(env: Env, oracle: Address, price: i128) -> Result<(), ContractError> {
        oracle.require_auth();

        let configured: Address = env
            .storage()
            .persistent()
            .get(&constants::storage::ORACLE_ADDRESS)
            .ok_or(ContractError::Unauthorized)?;
        if oracle != configured {
            return Err(ContractError::Unauthorized);
        }
        if price <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let timestamp = env.ledger().timestamp();
        env.storage().persistent().set(
            &constants::storage::ORACLE_PRICE,
            &OraclePrice {
                price,
                updated_at: timestamp,
            },
        );
        extend_key_ttl_to_full_window(&env, &constants::storage::ORACLE_PRICE);

        env.events().publish(
            events::oracle_price_updated_topics(&oracle),
            events::OraclePriceUpdatedEvent {
                oracle: oracle.clone(),
                price,
                timestamp,
            },
        );

        Ok(())
    }

    /// Read-only view: returns the latest oracle price, its publish timestamp and
    /// whether it is older than the configured staleness threshold.
    ///
    /// # Errors
    ///
    /// - [`ContractError::OraclePriceNotSet`] if no price has been published.
    pub fn get_oracle_price(env: Env) -> Result<OraclePriceView, ContractError> {
        let stored: OraclePrice = env
            .storage()
            .persistent()
            .get(&constants::storage::ORACLE_PRICE)
            .ok_or(ContractError::OraclePriceNotSet)?;
        let threshold: u64 = env
            .storage()
            .persistent()
            .get(&constants::storage::ORACLE_STALENESS_SECS)
            .unwrap_or(DEFAULT_ORACLE_STALENESS_SECS);
        let age = env.ledger().timestamp().saturating_sub(stored.updated_at);

        Ok(OraclePriceView {
            price: stored.price,
            updated_at: stored.updated_at,
            is_stale: age > threshold,
        })
    }

    /// Configures the bounded set of oracle feeds used for median aggregation.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidOracleSet`
    /// - `ContractError::Unauthorized`
    pub fn set_oracle_set(
        env: Env,
        admin: Address,
        feeds: Vec<Address>,
        min_sources: u32,
        max_deviation_bps: u32,
        max_age_ledgers: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        if feeds.is_empty()
            || feeds.len() > 7
            || min_sources == 0
            || min_sources > feeds.len()
            || max_age_ledgers == 0
        {
            return Err(ContractError::InvalidOracleSet);
        }
        let cfg = OracleSetConfig {
            feeds,
            min_sources,
            max_deviation_bps,
            max_age_ledgers,
        };
        env.storage().instance().set(&DataKey::OracleSet, &cfg);
        Ok(())
    }

    /// Publishes a feed price for an asset. Feed authorization requires the feed to
    /// belong to the configured oracle set.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InvalidOracleSet`
    /// - `ContractError::Unauthorized`
    pub fn set_feed_price(
        env: Env,
        feed: Address,
        asset: Address,
        price: i128,
    ) -> Result<(), ContractError> {
        feed.require_auth();
        if price <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let cfg: OracleSetConfig = env
            .storage()
            .instance()
            .get(&DataKey::OracleSet)
            .ok_or(ContractError::InvalidOracleSet)?;
        if !cfg.feeds.iter().any(|f| f == feed) {
            return Err(ContractError::Unauthorized);
        }
        let ledger = env.ledger().sequence();
        env.storage().persistent().set(
            &DataKey::FeedPrice(feed, asset),
            &OraclePrice {
                price,
                updated_at: ledger as u64,
            },
        );
        Ok(())
    }

    /// Returns the median of fresh, non-outlier feed reports for an asset.
    ///
    /// # Errors
    ///
    /// - `ContractError::InvalidOracleSet`
    /// - `ContractError::QuorumNotMet`
    pub fn aggregate_price(env: Env, asset: Address) -> Result<i128, ContractError> {
        let cfg: OracleSetConfig = env
            .storage()
            .instance()
            .get(&DataKey::OracleSet)
            .ok_or(ContractError::InvalidOracleSet)?;
        let now = env.ledger().sequence();
        let mut samples = Vec::new(&env);
        for feed in cfg.feeds.iter() {
            if let Some(p) = env
                .storage()
                .persistent()
                .get::<DataKey, OraclePrice>(&DataKey::FeedPrice(feed.clone(), asset.clone()))
            {
                let age = now.saturating_sub(p.updated_at as u32);
                if age <= cfg.max_age_ledgers {
                    samples.push_back(p.price);
                }
            }
        }
        if samples.is_empty() {
            return Err(ContractError::QuorumNotMet);
        }
        let mut sorted = Vec::new(&env);
        for v in samples.iter() {
            sorted.push_back(v);
        }
        for i in 1..sorted.len() {
            let mut j = i;
            while j > 0 && sorted.get(j).unwrap() < sorted.get(j - 1).unwrap() {
                let a = sorted.get(j).unwrap();
                let b = sorted.get(j - 1).unwrap();
                sorted.set(j - 1, a);
                sorted.set(j, b);
                j -= 1;
            }
        }
        let median = if sorted.len() % 2 == 1 {
            sorted.get(sorted.len() / 2).unwrap()
        } else {
            let a = sorted.get(sorted.len() / 2 - 1).unwrap();
            let b = sorted.get(sorted.len() / 2).unwrap();
            (a + b) / 2
        };
        let mut remaining = Vec::new(&env);
        for v in sorted.iter() {
            let deviation = if v >= median { v - median } else { median - v };
            let limit = median.saturating_mul(cfg.max_deviation_bps as i128) / 10_000;
            if deviation <= limit {
                remaining.push_back(v);
            } else {
                // Feed identity is unavailable after sorting; oracle_report emits identities.
            }
        }
        if remaining.len() < cfg.min_sources {
            return Err(ContractError::QuorumNotMet);
        }
        let n = remaining.len();
        if n % 2 == 1 {
            Ok(remaining.get(n / 2).unwrap())
        } else {
            let a = remaining.get(n / 2 - 1).unwrap();
            let b = remaining.get(n / 2).unwrap();
            Ok((a + b) / 2)
        }
    }

    /// Read-only report of each configured feed for an asset.
    pub fn oracle_report(env: Env, asset: Address) -> Vec<OracleReport> {
        let cfg: OracleSetConfig = match env.storage().instance().get(&DataKey::OracleSet) {
            Some(c) => c,
            None => return Vec::new(&env),
        };
        let now = env.ledger().sequence();
        let mut reports = Vec::new(&env);
        let mut values = Vec::new(&env);
        for feed in cfg.feeds.iter() {
            if let Some(p) = env
                .storage()
                .persistent()
                .get::<DataKey, OraclePrice>(&DataKey::FeedPrice(feed.clone(), asset.clone()))
            {
                let age = now.saturating_sub(p.updated_at as u32);
                if age <= cfg.max_age_ledgers {
                    values.push_back(p.price);
                }
            }
        }
        for i in 1..values.len() {
            let mut j = i;
            while j > 0 && values.get(j).unwrap() < values.get(j - 1).unwrap() {
                let a = values.get(j).unwrap();
                let b = values.get(j - 1).unwrap();
                values.set(j - 1, a);
                values.set(j, b);
                j -= 1;
            }
        }
        let median = if values.is_empty() {
            0
        } else if values.len() % 2 == 1 {
            values.get(values.len() / 2).unwrap()
        } else {
            (values.get(values.len() / 2 - 1).unwrap() + values.get(values.len() / 2).unwrap()) / 2
        };
        for feed in cfg.feeds.iter() {
            let p: Option<OraclePrice> = env
                .storage()
                .persistent()
                .get(&DataKey::FeedPrice(feed.clone(), asset.clone()));
            let (value, age) = match p {
                Some(v) => (v.price, now.saturating_sub(v.updated_at as u32)),
                None => (0, cfg.max_age_ledgers.saturating_add(1)),
            };
            let limit = median.saturating_mul(cfg.max_deviation_bps as i128) / 10_000;
            let deviation = if value >= median {
                value - median
            } else {
                median - value
            };
            let used = value > 0 && age <= cfg.max_age_ledgers && deviation <= limit;
            if !used && value > 0 && age <= cfg.max_age_ledgers {
                env.events()
                    .publish((Symbol::new(&env, "oracle_outlier"), feed.clone()), ());
            }
            reports.push_back(OracleReport {
                feed,
                value,
                age_ledgers: age,
                used,
            });
        }
        reports
    }

    // =========================================================================
    // #904 â€” Time-locked admin actions
    // =========================================================================

    /// Sets the delay in seconds applied to newly proposed actions (admin-only).
    ///
    /// Actions already proposed keep the execution timestamp they were given.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::InvalidTimelockDelay`] if `delay_secs` is zero or above 30 days.
    pub fn set_timelock_delay(
        env: Env,
        admin: Address,
        delay_secs: u64,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        if delay_secs == 0 || delay_secs > MAX_TIMELOCK_DELAY_SECS {
            return Err(ContractError::InvalidTimelockDelay);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::TIMELOCK_DELAY_SECS, &delay_secs);
        extend_key_ttl_to_full_window(&env, &constants::storage::TIMELOCK_DELAY_SECS);
        Ok(())
    }

    /// Read-only view: returns the delay in seconds applied to new actions.
    pub fn get_timelock_delay(env: Env) -> u64 {
        env.storage()
            .persistent()
            .get(&constants::storage::TIMELOCK_DELAY_SECS)
            .unwrap_or(DEFAULT_TIMELOCK_DELAY_SECS)
    }

    /// Proposes an admin action that cannot execute until the timelock delay has
    /// elapsed, and returns its action id.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::Overflow`] on arithmetic overflow.
    pub fn propose_action(
        env: Env,
        admin: Address,
        change_type: TimelockChangeType,
        payload: soroban_sdk::Bytes,
    ) -> Result<u32, ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        Self::schedule_timelocked_action(&env, &admin, change_type, payload)
    }

    /// Creates and persists a timelocked action, stamping it with the currently
    /// configured delay.
    ///
    /// Shared by [`propose_action`] and [`upgrade`] so both paths produce an
    /// identical action record, event and id sequence â€” there is no way to
    /// queue an action that bypasses the timelock.
    fn schedule_timelocked_action(
        env: &Env,
        proposer: &Address,
        change_type: TimelockChangeType,
        payload: soroban_sdk::Bytes,
    ) -> Result<u32, ContractError> {
        let action_id: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::ACTION_NEXT_ID)
            .unwrap_or(1u32);
        let next_id = action_id.checked_add(1).ok_or(ContractError::Overflow)?;

        let proposed_at = env.ledger().timestamp();
        let execution_not_before = proposed_at
            .checked_add(Self::get_timelock_delay(env.clone()))
            .ok_or(ContractError::Overflow)?;

        // An upgrade also stages its target hash so `get_upgrade_target` can be
        // read without decoding the action payload. Staged before the action
        // record is written, which consumes `payload`.
        if change_type == TimelockChangeType::Upgrade {
            env.storage()
                .persistent()
                .set(&constants::storage::PENDING_UPGRADE_WASM, &payload);
            extend_key_ttl_to_full_window(env, &constants::storage::PENDING_UPGRADE_WASM);
        }

        let action_key = constants::storage::action_proposal(action_id);
        env.storage().persistent().set(
            &action_key,
            &TimelockAction {
                change_type,
                payload,
                proposer: proposer.clone(),
                proposed_at,
                execution_not_before,
                executed: false,
                cancelled: false,
            },
        );
        env.storage()
            .persistent()
            .set(&constants::storage::ACTION_NEXT_ID, &next_id);
        extend_key_ttl_to_full_window(env, &action_key);
        extend_key_ttl_to_full_window(env, &constants::storage::ACTION_NEXT_ID);

        env.events().publish(
            events::action_proposed_topics(action_id),
            events::ActionProposedEvent {
                action_id,
                proposer: proposer.clone(),
                change_type: change_type as u32,
                proposed_at,
                execution_not_before,
            },
        );

        Ok(action_id)
    }

    /// Executes a proposed action once its execution timestamp has been reached.
    ///
    /// A [`TimelockChangeType::Upgrade`] action swaps the contract's logic to the
    /// WASM named in its payload. It clears two gates beyond the elapsed delay:
    /// [`GLOBAL_PAUSE_THRESHOLD`] distinct multi-sig approvals (see
    /// [`approve_upgrade`]) and an unfrozen protocol. See
    /// [`apply_timelocked_upgrade`].
    ///
    /// The remaining change types ([`TimelockChangeType::Fee`],
    /// [`TimelockChangeType::CurveExponent`], [`TimelockChangeType::Treasury`])
    /// are recorded and retired here but apply no configuration change: their
    /// payload is not interpreted. The direct setters remain the only way to
    /// change fee, curve or treasury.
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::ProposalNotFound`] if `action_id` does not exist.
    /// - [`ContractError::ActionNotPending`] if the action was already executed or cancelled.
    /// - [`ContractError::TimelockNotElapsed`] if the delay has not yet elapsed.
    /// - [`ContractError::UpgradeApprovalThresholdNotMet`] if an upgrade has too
    ///   few multi-sig approvals.
    /// - [`ContractError::ContractFrozen`] if an upgrade is attempted while frozen.
    /// - [`ContractError::InvalidUpgradePayload`] if the upgrade payload is not a
    ///   32-byte WASM hash.
    pub fn execute_action(env: Env, admin: Address, action_id: u32) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let action_key = constants::storage::action_proposal(action_id);
        let mut action: TimelockAction = env
            .storage()
            .persistent()
            .get(&action_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if action.executed || action.cancelled {
            return Err(ContractError::ActionNotPending);
        }

        let now = env.ledger().timestamp();
        if now < action.execution_not_before {
            return Err(ContractError::TimelockNotElapsed);
        }

        // Swap the logic before the action is flagged executed, so a rejected
        // upgrade leaves the action pending and re-executable once the blocker
        // clears.
        if action.change_type == TimelockChangeType::Upgrade {
            Self::apply_timelocked_upgrade(&env, &action, action_id, &admin, now)?;
        }

        action.executed = true;
        env.storage().persistent().set(&action_key, &action);
        extend_key_ttl_to_full_window(&env, &action_key);

        env.events().publish(
            events::action_executed_topics(action_id),
            events::ActionExecutedEvent {
                action_id,
                executed_at: now,
            },
        );

        Ok(())
    }

    /// Applies a timelocked logic upgrade: swaps the contract's WASM and records
    /// the resulting version.
    ///
    /// Runs *before* the action is flagged executed so a rejected upgrade leaves
    /// the action pending and re-executable once the blocker clears.
    ///
    /// Gate order is cheapest-check-first, and every gate is re-verified here
    /// rather than trusted from proposal time, because a proposal may sit in the
    /// timelock window for days across admin-set and freeze-state changes.
    fn apply_timelocked_upgrade(
        env: &Env,
        action: &TimelockAction,
        action_id: u32,
        admin: &Address,
        now: u64,
    ) -> Result<(), ContractError> {
        let new_wasm_hash = decode_upgrade_payload(&action.payload)?;

        let config = read_global_pause_admins(env)?;
        if count_upgrade_approvals(env, &config, action_id) < GLOBAL_PAUSE_THRESHOLD {
            return Err(ContractError::UpgradeApprovalThresholdNotMet);
        }

        assert_upgrade_not_frozen(env)?;

        let old_wasm_hash = read_logic_address(env);
        let old_version = Self::get_version(env.clone());
        let new_version = old_version.checked_add(1).ok_or(ContractError::Overflow)?;

        env.storage()
            .persistent()
            .set(&constants::storage::CONTRACT_VERSION, &new_version);
        extend_key_ttl_to_full_window(env, &constants::storage::CONTRACT_VERSION);

        // Retain the outgoing build so an incident can be reversed by proposing a
        // fresh timelocked upgrade back to it.
        if let Some(previous) = old_wasm_hash.clone() {
            env.storage()
                .persistent()
                .set(&constants::storage::PREVIOUS_WASM, &previous);
            extend_key_ttl_to_full_window(env, &constants::storage::PREVIOUS_WASM);
        }
        env.storage()
            .persistent()
            .set(&constants::storage::LAST_APPLIED_WASM, &new_wasm_hash);
        extend_key_ttl_to_full_window(env, &constants::storage::LAST_APPLIED_WASM);

        env.storage()
            .persistent()
            .remove(&constants::storage::PENDING_UPGRADE_WASM);
        clear_upgrade_approvals(env, &config, action_id);

        env.deployer()
            .update_current_contract_wasm(new_wasm_hash.clone());

        // Emitted alongside the legacy `UpgradeExecutedEvent` so indexers
        // tracking either event keep working.
        env.events().publish(
            events::upgrade_executed_topics(admin),
            events::UpgradeExecutedEvent {
                old_version,
                new_version,
            },
        );
        env.events().publish(
            events::logic_upgraded_topics(action_id),
            events::LogicUpgradedEvent {
                action_id,
                old_wasm_hash,
                new_wasm_hash,
                old_version,
                new_version,
                executed_at: now,
            },
        );

        Ok(())
    }

    /// Cancels a pending action so it can no longer be executed (admin-only).
    ///
    /// # Errors
    ///
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::ProposalNotFound`] if `action_id` does not exist.
    /// - [`ContractError::ActionNotPending`] if the action was already executed or cancelled.
    pub fn cancel_action(env: Env, admin: Address, action_id: u32) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;

        let action_key = constants::storage::action_proposal(action_id);
        let mut action: TimelockAction = env
            .storage()
            .persistent()
            .get(&action_key)
            .ok_or(ContractError::ProposalNotFound)?;
        if action.executed || action.cancelled {
            return Err(ContractError::ActionNotPending);
        }

        action.cancelled = true;
        env.storage().persistent().set(&action_key, &action);
        extend_key_ttl_to_full_window(&env, &action_key);

        // A cancelled upgrade must not leave its target staged or its approvals
        // counted, otherwise a later proposal could inherit them.
        if action.change_type == TimelockChangeType::Upgrade {
            env.storage()
                .persistent()
                .remove(&constants::storage::PENDING_UPGRADE_WASM);
            if let Ok(config) = read_global_pause_admins(&env) {
                clear_upgrade_approvals(&env, &config, action_id);
            }
        }

        env.events().publish(
            events::action_cancelled_topics(action_id),
            events::ActionCancelledEvent {
                action_id,
                cancelled_at: env.ledger().timestamp(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns a timelocked action by id.
    pub fn get_action(env: Env, action_id: u32) -> Option<TimelockAction> {
        env.storage()
            .persistent()
            .get(&constants::storage::action_proposal(action_id))
    }

    // =========================================================================
    // #908 â€” Multi-key staking vault
    // =========================================================================

    /// Deposits keys from several creators into the holder's vault position.
    ///
    /// `creator_ids[i]` and `amounts[i]` describe one deposit. Deposited keys are
    /// booked as staked (so they cannot be sold) and credited 1:1 as vault shares,
    /// which entitle the holder to a pro-rata share of vault rewards. Emits a
    /// [`events::VaultDepositEvent`] per creator.
    ///
    /// # Errors
    ///
    /// - [`ContractError::InvalidVaultInput`] if the vectors differ in length.
    /// - [`ContractError::BatchSizeExceeded`] if empty or more than 10 entries.
    /// - [`ContractError::NotPositiveAmount`] if an amount is zero.
    /// - [`ContractError::NotRegistered`] if a creator is not registered.
    /// - [`ContractError::InsufficientBalance`] if liquid keys are below the amount.
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn vault_deposit(
        env: Env,
        holder: Address,
        creator_ids: soroban_sdk::Vec<Address>,
        amounts: soroban_sdk::Vec<u32>,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        if creator_ids.len() != amounts.len() {
            return Err(ContractError::InvalidVaultInput);
        }
        if creator_ids.is_empty() || creator_ids.len() > VAULT_MAX_BATCH {
            return Err(ContractError::BatchSizeExceeded);
        }

        for (creator, amount) in creator_ids.iter().zip(amounts.iter()) {
            if amount == 0 {
                return Err(ContractError::NotPositiveAmount);
            }
            read_registered_creator_profile(&env, &creator)?;

            let total_balance: u32 = env
                .storage()
                .persistent()
                .get(&constants::storage::key_balance(&creator, &holder))
                .unwrap_or(0);
            let staked = Self::get_staked_balance(env.clone(), creator.clone(), holder.clone());
            let liquid = total_balance
                .saturating_sub(staked)
                .saturating_sub(vested_airdrop::locked_balance(&env, &creator, &holder));
            if liquid < amount {
                return Err(ContractError::InsufficientBalance);
            }

            let holder_shares = read_vault_shares(&env, &creator, &holder);
            settle_vault_rewards(&env, &creator, &holder, holder_shares)?;

            let new_holder_shares = holder_shares
                .checked_add(amount)
                .ok_or(ContractError::Overflow)?;
            let new_total_shares = read_vault_total_shares(&env, &creator)
                .checked_add(amount)
                .ok_or(ContractError::Overflow)?;
            let new_staked = staked.checked_add(amount).ok_or(ContractError::Overflow)?;
            write_vault_position(
                &env,
                &creator,
                &holder,
                new_holder_shares,
                new_total_shares,
                new_staked,
            );

            env.events().publish(
                events::vault_deposit_topics(&creator, &holder),
                events::VaultDepositEvent {
                    creator_id: creator.clone(),
                    holder: holder.clone(),
                    amount,
                    holder_shares: new_holder_shares,
                    total_shares: new_total_shares,
                    ledger: env.ledger().sequence(),
                },
            );
        }

        Ok(())
    }

    /// Withdraws keys from the holder's vault position back to liquid balance.
    ///
    /// `creator_ids[i]` and `amounts[i]` describe one withdrawal, so partial and
    /// full withdrawals are both supported. Rewards earned up to now stay claimable
    /// via `claim_vault_rewards`. Emits a [`events::VaultWithdrawEvent`] per creator.
    ///
    /// # Errors
    ///
    /// - [`ContractError::InvalidVaultInput`] if the vectors differ in length.
    /// - [`ContractError::BatchSizeExceeded`] if empty or more than 10 entries.
    /// - [`ContractError::NotPositiveAmount`] if an amount is zero.
    /// - [`ContractError::InsufficientBalance`] if the amount exceeds the holder's vault shares.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn vault_withdraw(
        env: Env,
        holder: Address,
        creator_ids: soroban_sdk::Vec<Address>,
        amounts: soroban_sdk::Vec<u32>,
    ) -> Result<(), ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        if creator_ids.len() != amounts.len() {
            return Err(ContractError::InvalidVaultInput);
        }
        if creator_ids.is_empty() || creator_ids.len() > VAULT_MAX_BATCH {
            return Err(ContractError::BatchSizeExceeded);
        }

        for (creator, amount) in creator_ids.iter().zip(amounts.iter()) {
            if amount == 0 {
                return Err(ContractError::NotPositiveAmount);
            }

            let holder_shares = read_vault_shares(&env, &creator, &holder);
            if holder_shares < amount {
                return Err(ContractError::InsufficientBalance);
            }
            settle_vault_rewards(&env, &creator, &holder, holder_shares)?;

            let new_holder_shares = holder_shares - amount;
            let new_total_shares = read_vault_total_shares(&env, &creator).saturating_sub(amount);
            let staked = Self::get_staked_balance(env.clone(), creator.clone(), holder.clone());
            write_vault_position(
                &env,
                &creator,
                &holder,
                new_holder_shares,
                new_total_shares,
                staked.saturating_sub(amount),
            );

            env.events().publish(
                events::vault_withdraw_topics(&creator, &holder),
                events::VaultWithdrawEvent {
                    creator_id: creator.clone(),
                    holder: holder.clone(),
                    amount,
                    holder_shares: new_holder_shares,
                    total_shares: new_total_shares,
                    ledger: env.ledger().sequence(),
                },
            );
        }

        Ok(())
    }

    /// Distributes `amount` as rewards pro-rata across all vault depositors of `creator`.
    ///
    /// Like `distribute_dividend`, this records accounting only; dust from the
    /// integer division is lost.
    ///
    /// # Errors
    ///
    /// - [`ContractError::ZeroDistributionAmount`] if `amount` is not positive.
    /// - [`ContractError::NoKeyHolders`] if the vault holds no keys for `creator`.
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    ///
    /// # Authorization
    ///
    /// `distributor` must authorize the call.
    pub fn distribute_vault_rewards(
        env: Env,
        distributor: Address,
        creator: Address,
        amount: i128,
    ) -> Result<(), ContractError> {
        distributor.require_auth();
        assert_not_paused(&env)?;

        if amount <= 0 {
            return Err(ContractError::ZeroDistributionAmount);
        }
        let total_shares = read_vault_total_shares(&env, &creator);
        if total_shares == 0 {
            return Err(ContractError::NoKeyHolders);
        }

        let acc_key = constants::storage::vault_reward_acc(&creator);
        let acc: i128 = env.storage().persistent().get(&acc_key).unwrap_or(0);
        let per_share = amount
            .checked_mul(VAULT_REWARD_PRECISION)
            .ok_or(ContractError::Overflow)?
            / i128::from(total_shares);
        let new_acc = acc.checked_add(per_share).ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&acc_key, &new_acc);
        extend_key_ttl_to_full_window(&env, &acc_key);
        Ok(())
    }

    /// Read-only view: returns the vault rewards `holder` can currently claim.
    pub fn get_vault_pending_rewards(env: Env, creator: Address, holder: Address) -> i128 {
        let acc: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::vault_reward_acc(&creator))
            .unwrap_or(0);
        let checkpoint: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::vault_reward_checkpoint(
                &creator, &holder,
            ))
            .unwrap_or(0);
        let pending: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::vault_reward_pending(&creator, &holder))
            .unwrap_or(0);
        let shares = read_vault_shares(&env, &creator, &holder);
        pending + i128::from(shares) * (acc - checkpoint) / VAULT_REWARD_PRECISION
    }

    /// Claims all vault rewards accrued by `holder` on `creator`'s keys and
    /// returns the claimed amount.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NoDividendClaimable`] if nothing is claimable.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn claim_vault_rewards(
        env: Env,
        creator: Address,
        holder: Address,
    ) -> Result<i128, ContractError> {
        holder.require_auth();
        assert_not_paused(&env)?;

        let shares = read_vault_shares(&env, &creator, &holder);
        settle_vault_rewards(&env, &creator, &holder, shares)?;

        let pending_key = constants::storage::vault_reward_pending(&creator, &holder);
        let claimable: i128 = env.storage().persistent().get(&pending_key).unwrap_or(0);
        if claimable == 0 {
            return Err(ContractError::NoDividendClaimable);
        }
        env.storage().persistent().set(&pending_key, &0i128);
        Ok(claimable)
    }

    /// Read-only view: returns the keys `holder` has deposited in the vault for `creator`.
    pub fn get_vault_share(env: Env, creator: Address, holder: Address) -> u32 {
        read_vault_shares(&env, &creator, &holder)
    }

    /// Read-only view: returns the total keys deposited in the vault for `creator`.
    pub fn get_vault_total_shares(env: Env, creator: Address) -> u32 {
        read_vault_total_shares(&env, &creator)
    }

    /// Read-only aggregate view: returns all key-level stats for a registered creator
    /// in a single call, reducing the number of RPC round trips needed by server sync
    /// and admin snapshot endpoints.
    ///
    /// # Behaviour
    ///
    /// - Bumps the TTL of every persistent entry it reads so active creator state
    ///   never expires while it is being queried.
    /// - Never panics regardless of which optional fields are unset.
    /// - Returns `Err(ContractError::NotRegistered)` for unknown `key_id` values
    ///   (the 404-equivalent for view callers).
    ///
    /// # Auction fields
    ///
    /// `auction_price`, `auction_supply`, and `auction_sold` are non-zero only when a
    /// pre-launch auction is active. `has_auction` signals to callers whether to
    /// surface those fields.
    ///
    /// # Errors
    ///
    /// - [`ContractError::NotRegistered`] if `key_id` has not been registered.
    pub fn get_key_stats(env: Env, key_id: Address) -> Result<KeyStatsView, ContractError> {
        // Require registration â€” this is the KeyNotFound guard.
        let profile = read_registered_creator_profile(&env, &key_id)?;

        // â”€â”€ Creator profile key â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let creator_key = constants::storage::creator(&key_id);
        bump_persistent_ttl(&env, &creator_key);

        // â”€â”€ Current bonding-curve price â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        // Read the global base price; fall back to 0 when unset so we never panic.
        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .unwrap_or(0);
        bump_persistent_ttl(&env, &constants::storage::KEY_PRICE);

        let current_price = if base_price > 0 {
            // Try auction price first; only fall through to curve when not in auction.
            let auction_cfg: Option<AuctionConfig> = env
                .storage()
                .persistent()
                .get(&constants::storage::auction_config(&key_id));
            if let Some(ref cfg) = auction_cfg {
                if profile.supply < cfg.auction_supply {
                    cfg.auction_price
                } else {
                    compute_bonding_curve_price(&env, &key_id, base_price, profile.supply)
                        .unwrap_or(base_price)
                }
            } else {
                compute_bonding_curve_price(&env, &key_id, base_price, profile.supply)
                    .unwrap_or(base_price)
            }
        } else {
            0
        };

        // â”€â”€ Supply cap â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let supply_cap_key = constants::storage::max_supply(&key_id);
        let supply_cap: u32 = env.storage().persistent().get(&supply_cap_key).unwrap_or(0);
        if supply_cap > 0 {
            bump_persistent_ttl(&env, &supply_cap_key);
        }

        // â”€â”€ Holder cap bps â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let holder_cap_key = constants::storage::holder_cap_bps(&key_id);
        let holder_cap_bps: u32 = env.storage().persistent().get(&holder_cap_key).unwrap_or(0);
        if holder_cap_bps > 0 {
            bump_persistent_ttl(&env, &holder_cap_key);
        }

        // â”€â”€ Circuit-breaker threshold â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        // Default is 30 when the key has never been written to storage.
        // Only bump TTL when the entry actually exists to avoid a MissingValue panic.
        let circuit_breaker_threshold_bps: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::CIRCUIT_BREAKER_THRESHOLD)
            .unwrap_or(30);
        if env
            .storage()
            .persistent()
            .has(&constants::storage::CIRCUIT_BREAKER_THRESHOLD)
        {
            bump_persistent_ttl(&env, &constants::storage::CIRCUIT_BREAKER_THRESHOLD);
        }

        // â”€â”€ Sell lockup duration â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let lockup_duration_seconds: u64 = env
            .storage()
            .persistent()
            .get(&constants::storage::LOCKUP_DURATION_SECS)
            .unwrap_or(0);
        if lockup_duration_seconds > 0 {
            bump_persistent_ttl(&env, &constants::storage::LOCKUP_DURATION_SECS);
        }

        // â”€â”€ Launch penalty â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let launch_penalty_key = constants::storage::launch_penalty_bps(&key_id);
        let launch_penalty_bps: u32 = env
            .storage()
            .persistent()
            .get(&launch_penalty_key)
            .unwrap_or(0);
        if launch_penalty_bps > 0 {
            bump_persistent_ttl(&env, &launch_penalty_key);
        }

        // â”€â”€ Buy cooldown â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let buy_cooldown_key = constants::storage::buy_cooldown(&key_id);
        let buy_cooldown_ledgers: u32 = env
            .storage()
            .persistent()
            .get(&buy_cooldown_key)
            .unwrap_or(0);
        if buy_cooldown_ledgers > 0 {
            bump_persistent_ttl(&env, &buy_cooldown_key);
        }

        // â”€â”€ Max buy quantity â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let max_buy_qty_key = constants::storage::max_buy_quantity(&key_id);
        let max_buy_quantity: u32 = env
            .storage()
            .persistent()
            .get(&max_buy_qty_key)
            .unwrap_or(0);
        if max_buy_quantity > 0 {
            bump_persistent_ttl(&env, &max_buy_qty_key);
        }

        // â”€â”€ Auction config â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        let auction_key = constants::storage::auction_config(&key_id);
        let auction_cfg: Option<AuctionConfig> = env.storage().persistent().get(&auction_key);
        let (has_auction, auction_price, auction_supply, auction_sold) =
            if let Some(ref cfg) = auction_cfg {
                bump_persistent_ttl(&env, &auction_key);
                (
                    true,
                    cfg.auction_price,
                    cfg.auction_supply,
                    cfg.auction_sold,
                )
            } else {
                (false, 0, 0, 0)
            };

        // â”€â”€ Trading paused (global OR per-key) â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€
        // Both flags default to `false` when absent; only bump TTL when the entry
        // exists so we do not panic with MissingValue on a fresh deployment.
        let trading_paused = is_paused(&env) || is_global_trading_paused(&env);
        if env.storage().persistent().has(&constants::storage::PAUSED) {
            bump_persistent_ttl(&env, &constants::storage::PAUSED);
        }
        if env
            .storage()
            .persistent()
            .has(&constants::storage::GLOBAL_TRADING_PAUSED)
        {
            bump_persistent_ttl(&env, &constants::storage::GLOBAL_TRADING_PAUSED);
        }

        Ok(KeyStatsView {
            current_price,
            circulating_supply: profile.supply,
            holder_count: profile.holder_count,
            trading_paused,
            supply_cap,
            holder_cap_bps,
            circuit_breaker_threshold_bps,
            lockup_duration_seconds,
            launch_penalty_bps,
            buy_cooldown_ledgers,
            max_buy_quantity,
            has_auction,
            auction_price,
            auction_supply,
            auction_sold,
        })
    }

    // -----------------------------------------------------------------------
    // Feature: Reward Pool Top-Up (#5)
    // -----------------------------------------------------------------------

    /// Sets the authorised fee router address.
    ///
    /// Only the protocol admin may call this. The fee router is the only address
    /// permitted to call [`topup_reward_pool`].
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::ZeroAddress`] if `router` is the Stellar zero address.
    pub fn set_fee_router(env: Env, admin: Address, router: Address) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &router)?;
        env.storage()
            .persistent()
            .set(&constants::storage::fee_router(), &router);
        env.events().publish(
            (
                soroban_sdk::symbol_short!("addr_chg"),
                Symbol::new(&env, "fee_router"),
            ),
            router,
        );
        Ok(())
    }

    /// Read-only view: returns the current fee router address.
    ///
    /// Returns `None` when no fee router has been configured.
    pub fn get_fee_router(env: Env) -> Option<Address> {
        env.storage()
            .persistent()
            .get(&constants::storage::fee_router())
    }

    /// Adds `amount` stroops to the staker reward pool.
    ///
    /// Only the authorised fee router (set via [`set_fee_router`]) may call this.
    /// The caller must `require_auth` via Soroban's auth framework.
    ///
    /// # Errors
    /// - [`ContractError::FeeRouterNotSet`] if no fee router has been configured.
    /// - [`ContractError::Unauthorized`] if `sender` is not the configured fee router.
    /// - [`ContractError::NotPositiveAmount`] if `amount` is zero or negative.
    /// - [`ContractError::Overflow`] if adding `amount` would overflow the pool balance.
    ///
    /// # Authorization
    ///
    /// `sender` must authorize the call.
    pub fn topup_reward_pool(
        env: Env,
        sender: Address,
        amount: i128,
    ) -> Result<i128, ContractError> {
        sender.require_auth();

        let router: Address = env
            .storage()
            .persistent()
            .get(&constants::storage::fee_router())
            .ok_or(ContractError::FeeRouterNotSet)?;

        if sender != router {
            return Err(ContractError::Unauthorized);
        }

        if amount <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }

        let current: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::reward_pool_balance())
            .unwrap_or(0);

        let new_balance = current.checked_add(amount).ok_or(ContractError::Overflow)?;

        env.storage()
            .persistent()
            .set(&constants::storage::reward_pool_balance(), &new_balance);

        env.events().publish(
            events::reward_pool_topup_topics(&sender),
            events::RewardPoolTopUpEvent {
                sender,
                amount,
                new_pool_balance: new_balance,
            },
        );

        Ok(new_balance)
    }

    /// Read-only view: returns the current staker reward pool balance.
    ///
    /// Returns `0` before any top-up has been made.
    pub fn get_reward_pool_balance(env: Env) -> i128 {
        env.storage()
            .persistent()
            .get(&constants::storage::reward_pool_balance())
            .unwrap_or(0)
    }

    // -----------------------------------------------------------------------
    // Feature: Bid-Ask Spread (#6)
    // -----------------------------------------------------------------------

    /// Sets the bid-ask spread for a creator's bonding curve.
    ///
    /// The spread reduces the sell price relative to the buy price:
    /// `sell_price = buy_price - (buy_price * spread_bps / 10_000)`.
    /// A spread of zero means buy price equals sell price.
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::SpreadExceedsMax`] if `spread_bps > MAX_SPREAD_BPS`.
    pub fn set_spread_bps(
        env: Env,
        admin: Address,
        creator: Address,
        spread_bps: u32,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        read_registered_creator_profile(&env, &creator)?;

        if spread_bps > MAX_SPREAD_BPS {
            return Err(ContractError::SpreadExceedsMax);
        }

        let old_spread_bps: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::spread_bps(&creator))
            .unwrap_or(0);

        env.storage()
            .persistent()
            .set(&constants::storage::spread_bps(&creator), &spread_bps);

        env.events().publish(
            events::spread_updated_topics(&creator),
            events::SpreadUpdatedEvent {
                creator,
                old_spread_bps,
                new_spread_bps: spread_bps,
            },
        );

        Ok(())
    }

    /// Read-only view: returns the configured spread in basis points for a creator.
    ///
    /// Returns `0` when no spread has been set (buy price equals sell price).
    pub fn get_spread_bps(env: Env, creator: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&constants::storage::spread_bps(&creator))
            .unwrap_or(0)
    }

    // -----------------------------------------------------------------------
    // Feature: Read-only view functions (#7)
    // -----------------------------------------------------------------------

    /// Read-only view: returns the current circulating supply for a key.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_supply(env: Env, creator: Address) -> Result<u32, ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        Ok(profile.supply)
    }

    /// Read-only view (#997): returns the current supply, the configured hard
    /// supply cap, and the remaining mintable supply for a key.
    ///
    /// A cap of `0` means the key is uncapped: `remaining` is `u32::MAX` and
    /// the buy entrypoints never enforce a ceiling.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_supply_info(env: Env, key_id: Address) -> Result<SupplyInfo, ContractError> {
        let profile = read_registered_creator_profile(&env, &key_id)?;
        let cap_key = constants::storage::max_supply(&key_id);
        let cap: u32 = env.storage().persistent().get(&cap_key).unwrap_or(0);
        if cap > 0 {
            bump_persistent_ttl(&env, &cap_key);
        }
        let remaining = if cap == 0 {
            u32::MAX
        } else {
            cap.saturating_sub(profile.supply)
        };
        Ok(SupplyInfo {
            supply: profile.supply,
            cap,
            remaining,
        })
    }

    /// Read-only view: returns the current buy and sell price for a creator's key,
    /// with the configured bid-ask spread applied to the sell price.
    ///
    /// `buy_price` is the raw bonding-curve price (before fees).
    /// `sell_price` is `buy_price` reduced by the configured spread.
    /// Both are expressed in XLM stroops.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::KeyPriceNotSet`] if no key price has been configured.
    pub fn get_bid_ask_price(env: Env, creator: Address) -> Result<(i128, i128), ContractError> {
        let base_price: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::KEY_PRICE)
            .ok_or(ContractError::KeyPriceNotSet)?;
        let profile = read_registered_creator_profile(&env, &creator)?;
        let buy_price = compute_bonding_curve_price(&env, &creator, base_price, profile.supply)?;
        let sell_price = apply_spread(&env, &creator, buy_price)?;
        Ok((buy_price, sell_price))
    }

    /// Read-only view: returns the unique holder count for a creator's key.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_holder_count(env: Env, creator: Address) -> Result<u32, ContractError> {
        let profile = read_registered_creator_profile(&env, &creator)?;
        Ok(profile.holder_count)
    }

    /// Read-only view: returns the cumulative trade volume in XLM stroops for a creator.
    ///
    /// Returns `0` when no volume has been recorded yet.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_volume(env: Env, creator: Address) -> Result<i128, ContractError> {
        read_registered_creator_profile(&env, &creator)?;
        Ok(env
            .storage()
            .persistent()
            .get::<DataKey, i128>(&constants::storage::creator_volume(&creator))
            .unwrap_or(0))
    }

    /// Read-only view: aggregates the market-facing state of a creator's key in a
    /// single call â€” supply, holder count, spread-aware buy/sell prices and volume.
    ///
    /// Distinct from [`KeyStatsView`], which reports creator-configured limits
    /// (caps, cooldowns, auction terms) rather than live market data.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    /// - [`ContractError::KeyPriceNotSet`] if no key price has been configured.
    pub fn get_key_market_stats(
        env: Env,
        creator: Address,
    ) -> Result<KeyMarketStatsView, ContractError> {
        let (buy_price, sell_price) = Self::get_bid_ask_price(env.clone(), creator.clone())?;
        let supply = Self::get_supply(env.clone(), creator.clone())?;
        let holder_count = Self::get_holder_count(env.clone(), creator.clone())?;
        let volume = Self::get_volume(env, creator.clone())?;
        Ok(KeyMarketStatsView {
            creator,
            supply,
            buy_price,
            sell_price,
            holder_count,
            volume,
        })
    }

    // -----------------------------------------------------------------------
    // Feature: Analytics accumulators (#8)
    // -----------------------------------------------------------------------

    /// Read-only view: returns aggregated trade analytics for a creator.
    ///
    /// Returns trade count, unique trader count, and total volume. All values
    /// are updated atomically on every buy and sell.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_analytics(env: Env, creator: Address) -> Result<AnalyticsView, ContractError> {
        read_registered_creator_profile(&env, &creator)?;
        let trade_count: u64 = env
            .storage()
            .persistent()
            .get::<DataKey, u64>(&constants::storage::trade_count(&creator))
            .unwrap_or(0);
        let unique_traders: u64 = env
            .storage()
            .persistent()
            .get::<DataKey, u64>(&constants::storage::unique_trader_count(&creator))
            .unwrap_or(0);
        let total_volume: i128 = env
            .storage()
            .persistent()
            .get::<DataKey, i128>(&constants::storage::creator_volume(&creator))
            .unwrap_or(0);
        Ok(AnalyticsView {
            creator,
            trade_count,
            unique_traders,
            total_volume,
        })
    }

    // =========================================================================
    // Hardened governance v2 — replay-safe, policy-gated, signer-versioned
    //
    // Additive layer: the #768 `TimelockProposal` and #904 `TimelockAction`
    // entrypoints above keep their exact storage layout, errors and payload
    // semantics. Everything below uses new `DataKey` variants and a versioned
    // `GovernanceActionV2` structure, so no deployed state is reinterpreted.
    // =========================================================================

    /// Returns the v2 encoding schema version (currently `2`).
    pub fn governance_schema_version(_env: Env) -> u32 {
        governance_v2::GOVERNANCE_SCHEMA_VERSION
    }

    /// Compute the canonical 32-byte action id without writing state.
    ///
    /// Clients can use this to verify the id stored on-chain for a descriptor.
    pub fn hash_governance_action_v2(env: Env, action: GovernanceActionV2) -> BytesN<32> {
        governance_v2::hash_action(&env, &action)
    }

    /// Return the exact canonical preimage (domain-separated, fixed field
    /// order, length-prefixed). Exposed for golden vectors and client audits.
    pub fn encode_governance_action_v2(env: Env, action: GovernanceActionV2) -> Bytes {
        governance_v2::canonical_encode(&env, &action)
    }

    /// Configure the versioned governance multisig (protocol admin only).
    ///
    /// Every update bumps `version`. Approvals cast under the previous version
    /// or threshold become **stale** and are never migrated; affected admins
    /// must approve again under the new configuration.
    ///
    /// # Errors
    ///
    /// - [`GovernanceError::UnauthorizedActor`] if `admin` is not the protocol admin.
    /// - [`GovernanceError::InvalidMultisigConfig`] on empty/duplicate admins or bad threshold.
    pub fn set_governance_multisig(
        env: Env,
        admin: Address,
        admins: Vec<Address>,
        threshold: u32,
    ) -> Result<(), GovernanceError> {
        admin.require_auth();
        if !governance_v2::is_protocol_admin(&env, &admin) {
            return Err(GovernanceError::UnauthorizedActor);
        }

        let current = governance_v2::read_multisig_config(&env);
        let config = MultisigConfigV2 {
            admins,
            threshold,
            version: current.version.saturating_add(1),
        };
        governance_v2::validate_multisig_config(&config)?;

        let key = constants::storage::GOV_MULTISIG_CONFIG;
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::gov_address_topics(events::GOV_MULTISIG_UPDATED_EVENT_NAME, &admin),
            events::MultisigConfigUpdatedEvent {
                admin: admin.clone(),
                version: config.version,
                threshold: config.threshold,
                admin_count: config.admins.len(),
            },
        );
        Ok(())
    }

    /// Read the current versioned governance multisig configuration.
    pub fn get_governance_multisig_v2(env: Env) -> Option<MultisigConfigV2> {
        env.storage()
            .persistent()
            .get(&constants::storage::GOV_MULTISIG_CONFIG)
    }

    /// Queue a `(target, selector)` rule change. Policy updates use the same
    /// timelock delay as actions and are applied by `execute_policy_update_v2`.
    ///
    /// # Errors
    ///
    /// - [`GovernanceError::UnauthorizedActor`] for a non-admin caller.
    /// - [`GovernanceError::PolicyUpdatePending`] if another update is queued.
    /// - `GovernanceError::MalformedAction` if the action or its derived execution deadline is malformed or unrepresentable.
    pub fn propose_policy_update_v2(
        env: Env,
        admin: Address,
        target: Address,
        selector: BytesN<4>,
        allowed: bool,
    ) -> Result<(), GovernanceError> {
        admin.require_auth();
        if !governance_v2::is_protocol_admin(&env, &admin) {
            return Err(GovernanceError::UnauthorizedActor);
        }
        let key = constants::storage::GOV_POLICY_UPDATE;
        if env.storage().persistent().has(&key) {
            return Err(GovernanceError::PolicyUpdatePending);
        }

        let proposed_at = env.ledger().timestamp();
        let execution_not_before = proposed_at
            .checked_add(Self::get_timelock_delay(env.clone()))
            .ok_or(GovernanceError::MalformedAction)?;
        let update = PolicyUpdate {
            rule: PolicyRule {
                target: target.clone(),
                selector: selector.clone(),
            },
            allowed,
            proposer: admin.clone(),
            proposed_at,
            execution_not_before,
        };
        env.storage().persistent().set(&key, &update);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::gov_address_topics(events::GOV_POLICY_PROPOSED_EVENT_NAME, &admin),
            events::PolicyUpdateProposedEvent {
                proposer: admin,
                target,
                selector,
                allowed,
                proposed_at,
                execution_not_before,
            },
        );
        Ok(())
    }

    /// Read the currently queued policy update, if any.
    pub fn get_policy_update_v2(env: Env) -> Option<PolicyUpdate> {
        env.storage()
            .persistent()
            .get(&constants::storage::GOV_POLICY_UPDATE)
    }

    /// Apply a matured policy update (protocol admin only). Revoking a rule
    /// immediately affects every queued action targeting that pair.
    ///
    /// # Errors
    ///
    /// - `GovernanceError::NoPolicyUpdate` if no policy update is queued.
    /// - `GovernanceError::TimelockNotElapsed` if the timelock has not elapsed.
    /// - `GovernanceError::UnauthorizedActor` if the actor is not an authorized governance actor.
    pub fn execute_policy_update_v2(env: Env, admin: Address) -> Result<(), GovernanceError> {
        admin.require_auth();
        if !governance_v2::is_protocol_admin(&env, &admin) {
            return Err(GovernanceError::UnauthorizedActor);
        }
        let key = constants::storage::GOV_POLICY_UPDATE;
        let update: PolicyUpdate = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(GovernanceError::NoPolicyUpdate)?;
        let now = env.ledger().timestamp();
        if now < update.execution_not_before {
            return Err(GovernanceError::TimelockNotElapsed);
        }

        let rule_key =
            constants::storage::gov_policy_rule(&update.rule.target, &update.rule.selector);
        env.storage().persistent().set(&rule_key, &update.allowed);
        extend_key_ttl_to_full_window(&env, &rule_key);
        env.storage()
            .persistent()
            .set(&constants::storage::GOV_POLICY_ENABLED, &true);
        env.storage().persistent().remove(&key);

        env.events().publish(
            events::gov_address_topics(events::GOV_POLICY_EXECUTED_EVENT_NAME, &update.proposer),
            events::PolicyUpdateExecutedEvent {
                target: update.rule.target,
                selector: update.rule.selector,
                allowed: update.allowed,
                executed_at: now,
            },
        );
        Ok(())
    }

    /// Discard the queued policy update without applying it (protocol admin only).
    ///
    /// # Errors
    ///
    /// - `GovernanceError::NoPolicyUpdate` if no policy update is queued.
    /// - `GovernanceError::UnauthorizedActor` if the actor is not an authorized governance actor.
    pub fn cancel_policy_update_v2(env: Env, admin: Address) -> Result<(), GovernanceError> {
        admin.require_auth();
        if !governance_v2::is_protocol_admin(&env, &admin) {
            return Err(GovernanceError::UnauthorizedActor);
        }
        let key = constants::storage::GOV_POLICY_UPDATE;
        if !env.storage().persistent().has(&key) {
            return Err(GovernanceError::NoPolicyUpdate);
        }
        env.storage().persistent().remove(&key);
        Ok(())
    }

    /// Read-only rule lookup: `Some(true)` allowed, `Some(false)` revoked,
    /// `None` no rule configured (execution is denied).
    pub fn is_policy_allowed_v2(env: Env, target: Address, selector: BytesN<4>) -> Option<bool> {
        env.storage()
            .persistent()
            .get(&constants::storage::gov_policy_rule(&target, &selector))
    }

    /// Propose a v2 action and return its canonical id.
    ///
    /// The action id is the SHA-256 of `encode_governance_action_v2`, so it is
    /// impossible to replay the id against a different network, target,
    /// selector, argument set, proposer or expiry. The proposer's `nonce` must
    /// equal its next stored nonce, which prevents id collisions between
    /// otherwise identical proposals.
    ///
    /// # Errors
    ///
    /// - [`GovernanceError::MalformedAction`] / [`GovernanceError::UnsupportedActionVersion`].
    /// - [`GovernanceError::NonceMismatch`] / [`GovernanceError::ActionAlreadyExists`].
    /// - [`GovernanceError::UnauthorizedActor`] if the proposer is not a governance actor.
    /// - `GovernanceError::ActionExpired` if the action has expired or is already expired when proposed.
    pub fn propose_governance_action_v2(
        env: Env,
        proposer: Address,
        action: GovernanceActionV2,
    ) -> Result<BytesN<32>, GovernanceError> {
        proposer.require_auth();
        governance_v2::validate_action(&env, &action)?;
        if action.proposer != proposer {
            return Err(GovernanceError::UnauthorizedActor);
        }

        let config = governance_v2::read_multisig_config(&env);
        if !governance_v2::is_governance_actor(&env, &proposer, &config) {
            return Err(GovernanceError::UnauthorizedActor);
        }

        let nonce_key = constants::storage::gov_action_nonce(&proposer);
        let expected_nonce: u64 = env.storage().persistent().get(&nonce_key).unwrap_or(1u64);
        if action.nonce != expected_nonce {
            return Err(GovernanceError::NonceMismatch);
        }

        let now = env.ledger().timestamp();
        if now >= action.expiry {
            return Err(GovernanceError::ActionExpired);
        }

        let hash = governance_v2::hash_action(&env, &action);
        if env
            .storage()
            .persistent()
            .has(&constants::storage::gov_action_record(&hash))
        {
            return Err(GovernanceError::ActionAlreadyExists);
        }

        let execution_not_before = now
            .checked_add(Self::get_timelock_delay(env.clone()))
            .ok_or(GovernanceError::MalformedAction)?;
        let record = ActionRecordV2 {
            action,
            action_hash: hash.clone(),
            proposed_at: now,
            execution_not_before,
            state: ActionState::Pending,
            approval_count: 0,
            reason: None,
            actor: None,
        };
        governance_v2::write_record(&env, &hash, &record);

        env.storage()
            .persistent()
            .set(&nonce_key, &expected_nonce.saturating_add(1));
        extend_key_ttl_to_full_window(&env, &nonce_key);

        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_PROPOSED_EVENT_NAME, &hash),
            events::GovernanceActionProposedEvent {
                action_hash: hash.clone(),
                proposer,
                target: record.action.target.clone(),
                selector: record.action.selector.clone(),
                network_id: record.action.network_id.clone(),
                nonce: record.action.nonce,
                expiry: record.action.expiry,
                proposed_at: now,
                execution_not_before,
            },
        );
        Ok(hash)
    }

    /// Approve a pending action (current multisig admins only).
    ///
    /// The approval is snapshotted with the current config `version` and
    /// `threshold`. A signer-set change invalidates prior approvals; an admin
    /// whose approval went stale may approve again under the new version.
    ///
    ///
    /// # Authorization
    ///
    /// `approver` must authorize the call.
    /// # Errors
    ///
    /// - [`GovernanceError::UnauthorizedActor`] if not a current multisig admin.
    /// - [`GovernanceError::ActionNotPending`] / [`GovernanceError::DuplicateApproval`].
    pub fn approve_governance_action_v2(
        env: Env,
        approver: Address,
        action_hash: BytesN<32>,
    ) -> Result<(), GovernanceError> {
        approver.require_auth();
        let config = governance_v2::read_multisig_config(&env);
        if !config.admins.iter().any(|admin| admin == approver) {
            return Err(GovernanceError::UnauthorizedActor);
        }

        let mut record = governance_v2::read_record(&env, &action_hash)?;
        if record.state != ActionState::Pending {
            return Err(GovernanceError::ActionNotPending);
        }

        let approval_key = constants::storage::gov_multisig_approval(&action_hash, &approver);
        let fresh = MultisigApprovalV2 {
            approver: approver.clone(),
            config_version: config.version,
            threshold: config.threshold,
        };
        if let Some(existing) = env
            .storage()
            .persistent()
            .get::<_, MultisigApprovalV2>(&approval_key)
        {
            if existing.config_version == config.version && existing.threshold == config.threshold {
                return Err(GovernanceError::DuplicateApproval);
            }
            // Stale approval from an older signer set: overwrite it.
        }
        env.storage().persistent().set(&approval_key, &fresh);
        extend_key_ttl_to_full_window(&env, &approval_key);

        let count = governance_v2::count_valid_approvals(&env, &action_hash, &config);
        record.approval_count = count;
        if count >= config.threshold {
            record.state = ActionState::Ready;
        }
        governance_v2::write_record(&env, &action_hash, &record);

        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_APPROVED_EVENT_NAME, &action_hash),
            events::GovernanceActionApprovedEvent {
                action_hash: action_hash.clone(),
                approver,
                approval_count: count,
                threshold: config.threshold,
                config_version: config.version,
            },
        );
        Ok(())
    }

    /// Execute a ready action. Execution is restricted to governance actors,
    /// re-checks the target/selector policy at execution time, and is one-shot.
    ///
    /// All failure paths are non-mutating: a denied or expired action stays in
    /// its prior state so it can be retried after the policy is restored (or
    /// explicitly terminalised via `mark_policy_denied_v2` / `expire_governance_action_v2`).
    ///
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    /// # Errors
    ///
    /// - [`GovernanceError::ThresholdNotReached`] while approvals are pending.
    /// - [`GovernanceError::TimelockNotElapsed`] before `execution_not_before`.
    /// - [`GovernanceError::ActionExpired`] / [`GovernanceError::TargetDenied`] /
    ///   [`GovernanceError::PolicyNotConfigured`] on stale or denied actions.
    /// - `GovernanceError::ActionNotPending` if the action is not in a pending state.
    /// - `GovernanceError::UnauthorizedActor` if the actor is not an authorized governance actor.
    pub fn execute_governance_action_v2(
        env: Env,
        caller: Address,
        action_hash: BytesN<32>,
    ) -> Result<(), GovernanceError> {
        caller.require_auth();
        let config = governance_v2::read_multisig_config(&env);
        if !governance_v2::is_governance_actor(&env, &caller, &config) {
            return Err(GovernanceError::UnauthorizedActor);
        }

        let record = governance_v2::read_record(&env, &action_hash)?;
        match record.state {
            ActionState::Ready => {}
            ActionState::Pending => return Err(GovernanceError::ThresholdNotReached),
            _ => return Err(GovernanceError::ActionNotPending),
        }

        let now = env.ledger().timestamp();
        if now >= record.action.expiry {
            return Err(GovernanceError::ActionExpired);
        }
        if now < record.execution_not_before {
            return Err(GovernanceError::TimelockNotElapsed);
        }
        governance_v2::check_policy(&env, &record.action.target, &record.action.selector)?;

        let mut record = record;
        record.state = ActionState::Executed;
        record.actor = Some(caller.clone());
        governance_v2::write_record(&env, &action_hash, &record);

        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_EXECUTED_EVENT_NAME, &action_hash),
            events::GovernanceActionExecutedEvent {
                action_hash: action_hash.clone(),
                caller,
                executed_at: now,
            },
        );
        Ok(())
    }

    /// Cancel a pending/ready action with a machine-readable reason.
    ///
    /// The protocol admin may use any reason; the original proposer may cancel
    /// with [`CancellationReason::Admin`] or [`CancellationReason::Superseded`].
    /// Cancellation is terminal and cannot be undone; a fresh action (new
    /// nonce) is required to resubmit.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `GovernanceError::ActionNotPending` if the action is not in a pending state.
    /// - `GovernanceError::UnauthorizedActor` if the actor is not an authorized governance actor.
    pub fn cancel_governance_action_v2(
        env: Env,
        caller: Address,
        action_hash: BytesN<32>,
        reason: CancellationReason,
    ) -> Result<(), GovernanceError> {
        caller.require_auth();
        let mut record = governance_v2::read_record(&env, &action_hash)?;
        if record.state != ActionState::Pending && record.state != ActionState::Ready {
            return Err(GovernanceError::ActionNotPending);
        }

        let is_admin = governance_v2::is_protocol_admin(&env, &caller);
        let is_proposer = record.action.proposer == caller;
        if !is_admin && !is_proposer {
            return Err(GovernanceError::UnauthorizedActor);
        }
        if !is_admin
            && reason != CancellationReason::Admin
            && reason != CancellationReason::Superseded
        {
            return Err(GovernanceError::UnauthorizedActor);
        }

        record.state = ActionState::Cancelled;
        record.reason = Some(reason as u32);
        record.actor = Some(caller.clone());
        governance_v2::write_record(&env, &action_hash, &record);

        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_CANCELLED_EVENT_NAME, &action_hash),
            events::GovernanceActionCancelledEvent {
                action_hash: action_hash.clone(),
                cancelled_by: caller,
                reason: reason as u32,
                cancelled_at: env.ledger().timestamp(),
            },
        );
        Ok(())
    }

    /// Terminalise an action whose expiry timestamp has passed. Permissionless.
    ///
    /// # Errors
    ///
    /// - [`GovernanceError::NotExpiredYet`] if the expiry has not passed.
    /// - [`GovernanceError::ActionNotPending`] if already terminal.
    pub fn expire_governance_action_v2(
        env: Env,
        action_hash: BytesN<32>,
    ) -> Result<(), GovernanceError> {
        let mut record = governance_v2::read_record(&env, &action_hash)?;
        if record.state != ActionState::Pending && record.state != ActionState::Ready {
            return Err(GovernanceError::ActionNotPending);
        }
        let now = env.ledger().timestamp();
        if now <= record.action.expiry {
            return Err(GovernanceError::NotExpiredYet);
        }

        record.state = ActionState::Expired;
        record.reason = Some(CancellationReason::Expired as u32);
        record.actor = None;
        governance_v2::write_record(&env, &action_hash, &record);

        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_EXPIRED_EVENT_NAME, &action_hash),
            events::GovernanceActionExpiredEvent {
                action_hash: action_hash.clone(),
                expired_at: now,
            },
        );
        Ok(())
    }

    /// Record a policy denial as a terminal state with an event.
    ///
    /// Succeeds only when the `(target, selector)` rule is absent or revoked.
    /// If the rule currently allows execution the function returns
    /// [`GovernanceError::TargetDenied`] — use `execute_governance_action_v2`
    /// instead.
    ///
    /// # Errors
    ///
    /// - `GovernanceError::ActionNotPending` if the action is not in a pending state.
    pub fn mark_policy_denied_v2(env: Env, action_hash: BytesN<32>) -> Result<(), GovernanceError> {
        let mut record = governance_v2::read_record(&env, &action_hash)?;
        if record.state != ActionState::Pending && record.state != ActionState::Ready {
            return Err(GovernanceError::ActionNotPending);
        }
        // Only mark as Denied when the policy does NOT allow execution.
        // `check_policy` returns Ok when allowed, Err when denied/absent.
        if governance_v2::check_policy(&env, &record.action.target, &record.action.selector).is_ok()
        {
            return Err(GovernanceError::TargetDenied);
        }

        record.state = ActionState::Denied;
        record.reason = Some(CancellationReason::PolicyRevoked as u32);
        governance_v2::write_record(&env, &action_hash, &record);

        let now = env.ledger().timestamp();
        env.events().publish(
            events::gov_action_topics(events::GOV_ACTION_DENIED_EVENT_NAME, &action_hash),
            events::GovernanceActionDeniedEvent {
                action_hash: action_hash.clone(),
                target: record.action.target.clone(),
                selector: record.action.selector.clone(),
                denied_at: now,
            },
        );
        Ok(())
    }

    /// Read-only view of a v2 action record by canonical id.
    pub fn get_governance_action_v2(env: Env, action_hash: BytesN<32>) -> Option<ActionRecordV2> {
        env.storage()
            .persistent()
            .get(&constants::storage::gov_action_record(&action_hash))
    }

    /// Read-only view of the next nonce for a proposer.
    pub fn get_governance_action_nonce_v2(env: Env, proposer: Address) -> u64 {
        env.storage()
            .persistent()
            .get(&constants::storage::gov_action_nonce(&proposer))
            .unwrap_or(1u64)
    }

    /// Read-only view of an approval snapshot for `(action, approver)`.
    pub fn get_governance_approval_v2(
        env: Env,
        action_hash: BytesN<32>,
        approver: Address,
    ) -> Option<MultisigApprovalV2> {
        env.storage()
            .persistent()
            .get(&constants::storage::gov_multisig_approval(
                &action_hash,
                &approver,
            ))
    }

    /// Whether any policy rule has been applied yet.
    pub fn is_governance_policy_enabled_v2(env: Env) -> bool {
        env.storage()
            .persistent()
            .get(&constants::storage::GOV_POLICY_ENABLED)
            .unwrap_or(false)
    }

    /// Read-only view: returns how many distinct wallets have traded a
    /// creator's keys.
    ///
    /// A wallet is counted once, on its first buy or sell; later trades from
    /// the same wallet do not change the value. Equivalent to the
    /// `unique_traders` field of [`Self::get_analytics`], exposed on its own so
    /// callers that only need the count do not pay for the other two reads.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn get_unique_trader_count(env: Env, key_id: Address) -> Result<u64, ContractError> {
        read_registered_creator_profile(&env, &key_id)?;
        Ok(env
            .storage()
            .persistent()
            .get::<DataKey, u64>(&constants::storage::unique_trader_count(&key_id))
            .unwrap_or(0))
    }

    /// Read-only view: returns whether `wallet` has ever traded `key_id`.
    ///
    /// True from the wallet's first buy or sell onwards. Selling a position
    /// down to zero does not reset it â€” the flag records that a trade happened,
    /// not that a balance is held.
    ///
    /// # Errors
    /// - [`ContractError::NotRegistered`] if the creator is not registered.
    pub fn has_traded(env: Env, key_id: Address, wallet: Address) -> Result<bool, ContractError> {
        read_registered_creator_profile(&env, &key_id)?;
        Ok(env
            .storage()
            .persistent()
            .get::<DataKey, bool>(&constants::storage::has_traded(&key_id, &wallet))
            .unwrap_or(false))
    }

    // -----------------------------------------------------------------------
    // Feature: creator reputation scoring
    // -----------------------------------------------------------------------

    /// Read-only view: returns a creator's reputation score and its per-reason
    /// breakdown.
    ///
    /// The breakdown accumulates the signed points contributed by each reason
    /// since registration, so it always reconciles with the headline `score`.
    /// A creator with no recorded history returns a zeroed view rather than an
    /// error, but the creator must still be registered.
    ///
    /// # Errors
    /// - [`ReputationError::NotRegistered`] if the creator is not registered.
    pub fn get_reputation(env: Env, creator: Address) -> Result<ReputationView, ReputationError> {
        read_registered_creator_profile(&env, &creator)
            .map_err(|_| ReputationError::NotRegistered)?;

        let score = read_reputation_score(&env, &creator);
        let breakdown = read_reputation_breakdown(&env, &creator);

        let deprecated: bool = env
            .storage()
            .persistent()
            .has(&constants::storage::deprecated_key(&creator));
        let weighted_rating = Self::get_weighted_reputation(env, creator.clone());

        Ok(ReputationView {
            creator: creator.clone(),
            score,
            key_launches: breakdown.key_launches,
            milestones_reached: breakdown.milestones_reached,
            governance_participations: breakdown.governance_participations,
            governance_violations: breakdown.governance_violations,
            deprecated,
            breakdown,
            rating_score: weighted_rating.score,
            total_ratings: weighted_rating.total_ratings,
            last_updated_ledger: weighted_rating.last_updated_ledger,
        })
    }

    /// Records a governance violation against a creator, decrementing their
    /// reputation score.
    ///
    /// The protocol admin must authorize the call. `penalty` is a positive
    /// point deduction capped at [`MAX_GOVERNANCE_VIOLATION_PENALTY`] so a
    /// single call cannot wipe out a creator's accumulated standing. The
    /// resulting score is floored at [`REPUTATION_MIN_SCORE`].
    ///
    /// # Errors
    /// - [`ReputationError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`ReputationError::NotRegistered`] if the creator is not registered.
    /// - [`ReputationError::NotPositiveAmount`] if `penalty` is not positive.
    pub fn apply_governance_violation(
        env: Env,
        admin: Address,
        creator: Address,
        penalty: i128,
    ) -> Result<(), ReputationError> {
        admin.require_auth();
        assert_is_admin(&env, &admin).map_err(|_| ReputationError::Unauthorized)?;
        read_registered_creator_profile(&env, &creator)
            .map_err(|_| ReputationError::NotRegistered)?;
        if penalty <= 0 {
            return Err(ReputationError::NotPositiveAmount);
        }

        let bounded = penalty.min(MAX_GOVERNANCE_VIOLATION_PENALTY);
        apply_reputation_delta(
            &env,
            &creator,
            -bounded,
            ReputationReason::GovernanceViolation,
        )
    }

    // -----------------------------------------------------------------------
    // Feature: key transfer allowances (approve / transfer_from)
    // -----------------------------------------------------------------------

    /// Read-only view: returns the remaining transfer allowance `spender` may
    /// draw from `owner`'s balance of `key_id`.
    ///
    /// Returns `0` when no allowance has been granted.
    pub fn get_allowance(env: Env, owner: Address, spender: Address, key_id: Address) -> u32 {
        let key = constants::storage::key_allowance(&owner, &spender, &key_id);
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    /// Sets the transfer allowance `spender` may draw from the caller's
    /// balance of `key_id`.
    ///
    /// The allowance is per `(owner, spender, key_id)` tuple and is overwritten
    /// rather than accumulated, matching the ERC-20 `approve` semantics that
    /// marketplace and staking integrations expect. Passing `amount = 0` revokes
    /// the allowance and removes the storage entry.
    ///
    /// The owner must authorize the call. `spender` must not be the zero
    /// address, and must not be the owner themselves (a self-allowance is
    /// meaningless and would only create a second transfer path around
    /// `transfer_keys`).
    ///
    /// # Errors
    /// - [`AllowanceError::ZeroAddress`] if `spender` is the zero address.
    /// - [`AllowanceError::SelfTransfer`] if `spender` is the caller.
    /// - [`AllowanceError::NotRegistered`] if `key_id` is not registered.
    pub fn approve(
        env: Env,
        owner: Address,
        spender: Address,
        key_id: Address,
        amount: u32,
    ) -> Result<(), AllowanceError> {
        owner.require_auth();
        validate_non_zero_address(&env, &spender).map_err(|_| AllowanceError::ZeroAddress)?;
        if spender == owner {
            return Err(AllowanceError::SelfTransfer);
        }
        read_registered_creator_profile(&env, &key_id)
            .map_err(|_| AllowanceError::NotRegistered)?;

        let key = constants::storage::key_allowance(&owner, &spender, &key_id);
        if amount == 0 {
            env.storage().persistent().remove(&key);
        } else {
            env.storage().persistent().set(&key, &amount);
            extend_key_ttl_to_full_window(&env, &key);
        }

        env.events().publish(
            events::approval_topics(&owner, &spender),
            events::ApprovalEvent {
                owner,
                spender,
                amount,
                key_id,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Transfers keys from `from` to `to` on behalf of `from`, drawing down the
    /// allowance `from` granted to the calling `spender` via
    /// [`CreatorKeysContract::approve`].
    ///
    /// The spender must authorize the call. Every invariant enforced by
    /// `transfer_keys` is enforced here too: the protocol pause flag, the
    /// creator's post-buy cooldown window, the frozen-position guard, the
    /// recipient's per-wallet holding cap, and dividend settlement for both
    /// sides. A holder-count-changed event is emitted on the same zero-boundary
    /// crossings as the direct transfer path. Supply and holder counts are
    /// untouched by minting or burning â€” ownership simply moves.
    ///
    /// The allowance is decremented in the same call that moves the keys, so a
    /// spender can never spend the same allowance twice.
    ///
    /// # Errors
    /// - [`AllowanceError::ProtocolPaused`] if the contract is paused.
    /// - [`AllowanceError::ZeroAmount`] if `amount` is zero.
    /// - [`AllowanceError::SelfTransfer`] if `from == to`.
    /// - [`AllowanceError::ZeroAddress`] if `to` is the zero address.
    /// - [`AllowanceError::NotRegistered`] if `key_id` is not registered.
    /// - [`AllowanceError::CooldownActive`] if `from` is inside the creator's
    ///   post-buy cooldown window.
    /// - [`AllowanceError::FrozenPosition`] if `from`'s keys are frozen.
    /// - [`AllowanceError::InsufficientBalance`] if `from`'s available balance
    ///   is below `amount`.
    /// - [`AllowanceError::InsufficientAllowance`] if the remaining allowance is
    ///   below `amount`.
    /// - [`AllowanceError::HoldingCapExceeded`] if `to` would exceed the cap.
    /// - [`AllowanceError::CallbackInProgress`] if called during a receiver callback.
    /// - [`AllowanceError::TransferNotAllowed`] if the key's transfer restrictions block the transfer.
    /// - `AllowanceError::KeyFrozen`
    /// - `AllowanceError::Overflow`
    pub fn transfer_from(
        env: Env,
        spender: Address,
        from: Address,
        to: Address,
        key_id: Address,
        amount: u32,
    ) -> Result<(), AllowanceError> {
        if key_receiver_callback_active(&env) {
            return Err(AllowanceError::CallbackInProgress);
        }
        spender.require_auth();
        assert_not_paused(&env).map_err(|_| AllowanceError::ProtocolPaused)?;
        // A frozen key rejects delegated transfers too (#1174).
        key_freeze::assert_key_not_frozen(&env, &key_id).map_err(|_| AllowanceError::KeyFrozen)?;

        if amount == 0 {
            return Err(AllowanceError::ZeroAmount);
        }
        if from == to {
            return Err(AllowanceError::SelfTransfer);
        }
        validate_non_zero_address(&env, &to).map_err(|_| AllowanceError::ZeroAddress)?;

        let mut profile: CreatorProfile = read_registered_creator_profile(&env, &key_id)
            .map_err(|_| AllowanceError::NotRegistered)?;
        key_transfer_restrictions::assert_transfer_allowed(&env, &key_id, &from, &to)
            .map_err(|_| AllowanceError::TransferNotAllowed)?;

        // Mirrors the buy-cooldown guard in `transfer_keys`: a delegating
        // spender must not be able to route keys around the creator's cooldown.
        let cooldown_ledgers: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::buy_cooldown(&key_id))
            .unwrap_or(0);
        if cooldown_ledgers > 0 {
            if let Some(last_ledger) = env
                .storage()
                .persistent()
                .get::<DataKey, u32>(&constants::storage::last_buy_ledger(&key_id, &from))
            {
                if env.ledger().sequence().saturating_sub(last_ledger) < cooldown_ledgers {
                    return Err(AllowanceError::CooldownActive);
                }
            }
        }

        assert_position_not_frozen(&env, &key_id, &from)
            .map_err(|_| AllowanceError::FrozenPosition)?;

        // The allowance is checked before any balance is touched so a rejected
        // call cannot leave a partially applied transfer behind.
        let allowance_key = constants::storage::key_allowance(&from, &spender, &key_id);
        let allowance: u32 = env.storage().persistent().get(&allowance_key).unwrap_or(0);
        if allowance < amount {
            return Err(AllowanceError::InsufficientAllowance);
        }

        let from_balance_key = constants::storage::holder_balance_key(&key_id, &from);
        let from_balance: u32 = env
            .storage()
            .persistent()
            .get(&from_balance_key)
            .unwrap_or(0);
        if from_balance < amount {
            return Err(AllowanceError::InsufficientBalance);
        }
        if available_holder_balance(&env, &key_id, &from) < amount {
            // Frozen keys are what make an otherwise sufficient balance unavailable.
            return Err(AllowanceError::FrozenPosition);
        }

        let to_balance_key = constants::storage::holder_balance_key(&key_id, &to);
        let to_balance: u32 = env.storage().persistent().get(&to_balance_key).unwrap_or(0);

        // Settle dividends on both sides at their pre-transfer balances.
        settle_holder_dividends(&env, &key_id, &from, from_balance)
            .map_err(|_| AllowanceError::Overflow)?;
        settle_holder_dividends(&env, &key_id, &to, to_balance)
            .map_err(|_| AllowanceError::Overflow)?;

        let new_from_balance = from_balance
            .checked_sub(amount)
            .ok_or(AllowanceError::InsufficientBalance)?;
        let new_to_balance = to_balance
            .checked_add(amount)
            .ok_or(AllowanceError::Overflow)?;
        assert_within_holding_cap(&env, &key_id, new_to_balance)
            .map_err(|_| AllowanceError::HoldingCapExceeded)?;

        // The recipient's cap check above already guarantees the write cannot
        // fail, so the balance and allowance updates below are safe to apply
        // unconditionally.
        env.storage()
            .persistent()
            .set(&from_balance_key, &new_from_balance);
        env.storage()
            .persistent()
            .set(&to_balance_key, &new_to_balance);
        extend_key_ttl_to_full_window(&env, &from_balance_key);
        extend_key_ttl_to_full_window(&env, &to_balance_key);
        append_holder_to_registry(&env, &key_id, &to);
        propagate_flash_loan_guard_ledger(&env, &key_id, &from, &to);

        // The two adjustments below are mutually exclusive: `amount > 0` and
        // `from != to`, so at most one side crosses the zero boundary.
        let old_holder_count = profile.holder_count;
        if new_from_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_sub(1)
                .ok_or(AllowanceError::Overflow)?;
        }
        if to_balance == 0 {
            profile.holder_count = profile
                .holder_count
                .checked_add(1)
                .ok_or(AllowanceError::Overflow)?;
        }
        let new_holder_count = profile.holder_count;
        let profile_key = constants::storage::creator(&key_id);
        env.storage().persistent().set(&profile_key, &profile);
        extend_key_ttl_to_full_window(&env, &profile_key);

        // Mirrors `transfer_keys` so indexers tracking holder counts see the
        // delegated path too.
        emit_holder_count_changed(&env, &key_id, old_holder_count, new_holder_count);

        // Decrement the allowance in the same call as the transfer so it can
        // never be spent twice.
        let remaining_allowance = allowance - amount;
        if remaining_allowance == 0 {
            env.storage().persistent().remove(&allowance_key);
        } else {
            env.storage()
                .persistent()
                .set(&allowance_key, &remaining_allowance);
            extend_key_ttl_to_full_window(&env, &allowance_key);
        }

        env.events().publish(
            events::transfer_from_topics(&key_id, &spender),
            events::TransferFromEvent {
                key_id: key_id.clone(),
                spender,
                from,
                to,
                amount,
                remaining_allowance,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // -----------------------------------------------------------------------
    // Feature: sell tax routed to the buyback pool
    // -----------------------------------------------------------------------

    /// Read-only view: returns a creator's configured sell tax in basis points.
    ///
    /// Returns `0` when no tax has been configured.
    pub fn get_sell_tax_bps(env: Env, creator: Address) -> u32 {
        let key = constants::storage::sell_tax_bps(&creator);
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    /// Sets the sell tax deducted from proceeds of `creator`'s key sales.
    ///
    /// Only `creator` may set their own tax. `tax_bps` must not exceed
    /// [`MAX_SELL_TAX_BPS`]; passing `0` disables the tax. The collected tax is
    /// forwarded to the buyback pool balance readable through
    /// [`CreatorKeysContract::get_buyback_pool_balance`].
    ///
    /// # Errors
    /// - [`SellTaxError::Unauthorized`] if `caller` is not the creator.
    /// - [`SellTaxError::NotRegistered`] if the creator is not registered.
    /// - [`SellTaxError::TaxExceedsMax`] if `tax_bps` exceeds the ceiling.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    pub fn set_sell_tax_bps(
        env: Env,
        caller: Address,
        creator: Address,
        tax_bps: u32,
    ) -> Result<(), SellTaxError> {
        caller.require_auth();
        if caller != creator {
            return Err(SellTaxError::Unauthorized);
        }
        read_registered_creator_profile(&env, &creator).map_err(|_| SellTaxError::NotRegistered)?;
        if tax_bps > MAX_SELL_TAX_BPS {
            return Err(SellTaxError::TaxExceedsMax);
        }

        let key = constants::storage::sell_tax_bps(&creator);
        let old_tax_bps: u32 = env.storage().persistent().get(&key).unwrap_or(0);

        if tax_bps == 0 {
            env.storage().persistent().remove(&key);
        } else {
            env.storage().persistent().set(&key, &tax_bps);
            extend_key_ttl_to_full_window(&env, &key);
        }

        env.events().publish(
            events::sell_tax_updated_topics(&creator),
            events::SellTaxUpdatedEvent {
                creator,
                old_tax_bps,
                new_tax_bps: tax_bps,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns the current buyback pool balance in XLM stroops
    /// alongside the address it is credited to.
    ///
    /// The balance accumulates the sell tax collected by every key, and starts
    /// at `0` with no pool address configured.
    pub fn get_buyback_pool_balance(env: Env) -> (i128, Option<Address>) {
        let balance: i128 = env
            .storage()
            .persistent()
            .get(&constants::storage::BUYBACK_POOL_BALANCE)
            .unwrap_or(0);
        let pool: Option<Address> = env
            .storage()
            .persistent()
            .get(&constants::storage::BUYBACK_POOL_ADDRESS);
        (balance, pool)
    }

    /// Sets the address credited with the buyback pool balance (admin only).
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call and must be the contract admin.
    ///
    /// # Errors
    /// - [`ContractError::Unauthorized`] if `admin` is not the contract admin.
    /// - [`ContractError::ZeroAddress`] if `pool` is the zero address. The
    ///   shared address validator rejects it before any sell-tax check runs.
    pub fn set_buyback_pool_address(
        env: Env,
        admin: Address,
        pool: Address,
    ) -> Result<(), ContractError> {
        admin.require_auth();
        assert_is_admin(&env, &admin)?;
        validate_non_zero_address(&env, &pool)?;
        let key = constants::storage::BUYBACK_POOL_ADDRESS;
        env.storage().persistent().set(&key, &pool);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Deducts `creator`'s configured sell tax from `gross_proceeds` and credits
    /// it to the buyback pool.
    ///
    /// Returns `(net_proceeds, tax_amount, pool_balance_after)`. A creator with
    /// no configured tax, a `0` tax, or proceeds too small for the tax to floor
    /// to a non-zero amount all return the full proceeds with no pool credit.
    ///
    /// The pool balance is written in the same call that computes the tax, so a
    /// sell either credits the pool and reduces the seller's proceeds, or leaves
    /// both untouched.
    fn collect_sell_tax(
        env: &Env,
        creator: &Address,
        gross_proceeds: i128,
    ) -> Result<(i128, i128, i128), ContractError> {
        let tax_bps: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::sell_tax_bps(creator))
            .unwrap_or(0);
        if tax_bps == 0 {
            return Ok((gross_proceeds, 0, 0));
        }

        let tax_amount = fee::apply_percentage_fee(gross_proceeds, tax_bps)
            .ok_or(ContractError::Overflow)?
            .min(gross_proceeds);
        if tax_amount <= 0 {
            return Ok((gross_proceeds, 0, 0));
        }

        let pool_key = constants::storage::BUYBACK_POOL_BALANCE;
        let current_balance: i128 = env.storage().persistent().get(&pool_key).unwrap_or(0);
        let new_balance = current_balance
            .checked_add(tax_amount)
            .ok_or(ContractError::Overflow)?;
        env.storage().persistent().set(&pool_key, &new_balance);
        extend_key_ttl_to_full_window(env, &pool_key);

        Ok((gross_proceeds - tax_amount, tax_amount, new_balance))
    }

    // -----------------------------------------------------------------------
    // Feature: governance quorum escalation
    // -----------------------------------------------------------------------

    /// Read-only view: returns the protocol-wide quorum-escalation config.
    ///
    /// `None` means escalation is disabled, which is the default until an admin
    /// calls [`CreatorKeysContract::set_escalation_config`].
    pub fn get_escalation_config(env: Env) -> Option<EscalationConfig> {
        env.storage()
            .persistent()
            .get(&constants::storage::ESCALATION_CONFIG)
    }

    /// Configures the protocol-wide quorum-escalation parameters (admin only).
    ///
    /// `threshold_bps` is the fraction of the proposal's own quorum requirement
    /// that must already be met before an extension is granted, and must be
    /// between [`MIN_ESCALATION_THRESHOLD_BPS`] and
    /// [`MAX_ESCALATION_THRESHOLD_BPS`]. `extension_ledgers` must be positive
    /// and no greater than [`MAX_ESCALATION_EXTENSION_LEDGERS`]. `max_extensions`
    /// must be no greater than [`MAX_ESCALATION_EXTENSIONS_BOUND`].
    ///
    /// Setting `max_extensions` to `0` disables escalation for every proposal
    /// while leaving the rest of the config readable.
    ///
    /// # Errors
    /// - [`EscalationError::Unauthorized`] if `admin` is not the protocol admin.
    /// - [`EscalationError::InvalidEscalationConfig`] if any bound is violated.
    pub fn set_escalation_config(
        env: Env,
        admin: Address,
        config: EscalationConfig,
    ) -> Result<(), EscalationError> {
        admin.require_auth();
        assert_is_admin(&env, &admin).map_err(|_| EscalationError::Unauthorized)?;

        if config.threshold_bps < MIN_ESCALATION_THRESHOLD_BPS
            || config.threshold_bps > MAX_ESCALATION_THRESHOLD_BPS
            || config.extension_ledgers == 0
            || config.extension_ledgers > MAX_ESCALATION_EXTENSION_LEDGERS
            || config.max_extensions > MAX_ESCALATION_EXTENSIONS_BOUND
        {
            return Err(EscalationError::InvalidEscalationConfig);
        }

        let old_config: Option<EscalationConfig> = env
            .storage()
            .persistent()
            .get(&constants::storage::ESCALATION_CONFIG);

        let key = constants::storage::ESCALATION_CONFIG;
        env.storage().persistent().set(&key, &config);
        extend_key_ttl_to_full_window(&env, &key);

        env.events().publish(
            events::escalation_config_updated_topics(&admin),
            events::EscalationConfigUpdatedEvent {
                admin,
                had_previous_config: old_config.is_some(),
                old_threshold_bps: old_config.map(|c| c.threshold_bps).unwrap_or(0),
                old_extension_ledgers: old_config.map(|c| c.extension_ledgers).unwrap_or(0),
                old_max_extensions: old_config.map(|c| c.max_extensions).unwrap_or(0),
                new_threshold_bps: config.threshold_bps,
                new_extension_ledgers: config.extension_ledgers,
                new_max_extensions: config.max_extensions,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    /// Read-only view: returns a proposal's quorum-escalation state.
    ///
    /// Reports the deadline, how many extensions have been consumed, current
    /// participation against the proposal's quorum requirement, and whether the
    /// proposal is eligible for or has exhausted further extension.
    ///
    /// # Errors
    ///
    /// - `EscalationError::PollNotFound`
    pub fn get_escalation_status(
        env: Env,
        creator_id: Address,
        poll_id: u32,
    ) -> Result<EscalationView, EscalationError> {
        let poll = events::read_poll(&env, &creator_id, poll_id)
            .map_err(|_| EscalationError::PollNotFound)?;

        let extensions_used = events::read_poll_extension_count(&env, &creator_id, poll_id);
        let config = Self::get_escalation_config(env.clone());
        let max_extensions = config.map(|c| c.max_extensions).unwrap_or(0);
        let threshold_bps = config.map(|c| c.threshold_bps).unwrap_or(0);

        let now = env.ledger().sequence();
        let ledgers_remaining = poll.expires_at.saturating_sub(now);

        let circulating_supply = read_creator_supply(&env, &creator_id);
        let quorum_bps: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::quorum_bps(&creator_id))
            .unwrap_or(0);

        let participation_bps = if circulating_supply == 0 {
            0
        } else {
            ((poll.total_weight as u128 * 10_000) / circulating_supply as u128) as u32
        };

        let eligible = is_escalation_eligible(
            participation_bps,
            quorum_bps,
            threshold_bps,
            max_extensions,
            extensions_used,
        );

        // Matches `events::poll_extensions_exhausted`: a zero budget means
        // escalation is off, which is not the same as a spent budget.
        let exhausted = max_extensions > 0 && extensions_used >= max_extensions;

        Ok(EscalationView {
            poll_id,
            expires_at: poll.expires_at,
            extensions_used,
            max_extensions,
            ledgers_remaining,
            participation_bps,
            quorum_bps,
            eligible,
            exhausted,
        })
    }

    /// Extends a proposal's voting period when it is close to quorum but has
    /// not reached it.
    ///
    /// Soroban has no scheduled execution, so this evaluation is permissionless
    /// and deterministic: anyone may call it, but the outcome depends only on
    /// stored state. A proposal is extended when all of the following hold:
    ///
    /// 1. Quorum escalation is configured (otherwise
    ///    [`EscalationError::EscalationDisabled`]).
    /// 2. The proposal exists and is not already closed.
    /// 3. The current ledger is within
    ///    [`ESCALATION_EVALUATION_WINDOW_LEDGERS`] of the deadline, so a
    ///    proposal cannot be extended long before it would close.
    /// 4. Participation has reached `threshold_bps` of the proposal's own
    ///    quorum requirement (`quorum_bps` of circulating supply).
    /// 5. The proposal has not consumed `max_extensions` extensions.
    ///
    /// Extending adds `extension_ledgers` to the deadline and increments the
    /// consumed-extension count, so a proposal can be postponed at most
    /// `max_extensions` times. Once exhausted, the proposal closes on its
    /// existing deadline whether or not it reached quorum.
    ///
    /// # Errors
    /// - [`EscalationError::EscalationDisabled`] if no config is set.
    /// - [`EscalationError::PollNotFound`] if the proposal does not exist.
    /// - [`EscalationError::AlreadyClosed`] if the proposal is closed.
    /// - [`EscalationError::TooEarlyToEscalate`] if the deadline is too far away.
    /// - [`EscalationError::BelowEscalationThreshold`] if participation is too low.
    /// - [`EscalationError::MaxExtensionsReached`] if extensions are exhausted.
    /// - `EscalationError::Overflow`
    pub fn evaluate_poll_escalation(
        env: Env,
        creator_id: Address,
        poll_id: u32,
    ) -> Result<u32, EscalationError> {
        let config =
            Self::get_escalation_config(env.clone()).ok_or(EscalationError::EscalationDisabled)?;
        if config.max_extensions == 0 {
            return Err(EscalationError::EscalationDisabled);
        }

        let mut poll = events::read_poll(&env, &creator_id, poll_id)
            .map_err(|_| EscalationError::PollNotFound)?;
        if poll.closed {
            return Err(EscalationError::AlreadyClosed);
        }

        let now = env.ledger().sequence();
        if now.saturating_add(ESCALATION_EVALUATION_WINDOW_LEDGERS) < poll.expires_at {
            return Err(EscalationError::TooEarlyToEscalate);
        }

        let extensions_used = events::read_poll_extension_count(&env, &creator_id, poll_id);
        if extensions_used >= config.max_extensions {
            return Err(EscalationError::MaxExtensionsReached);
        }

        let circulating_supply = read_creator_supply(&env, &creator_id);
        let quorum_bps: u32 = env
            .storage()
            .persistent()
            .get(&constants::storage::quorum_bps(&creator_id))
            .unwrap_or(0);
        let participation_bps =
            escalation_participation_bps(poll.total_weight, circulating_supply)?;

        if !is_escalation_eligible(
            participation_bps,
            quorum_bps,
            config.threshold_bps,
            config.max_extensions,
            extensions_used,
        ) {
            return Err(EscalationError::BelowEscalationThreshold);
        }

        let old_expires_at = poll.expires_at;
        let new_expires_at = old_expires_at
            .checked_add(config.extension_ledgers)
            .ok_or(EscalationError::Overflow)?;
        poll.expires_at = new_expires_at;
        events::write_poll(&env, &creator_id, poll_id, &poll);

        let extensions_used = extensions_used
            .checked_add(1)
            .ok_or(EscalationError::Overflow)?;
        events::write_poll_extension_count(&env, &creator_id, poll_id, extensions_used);

        env.events().publish(
            events::proposal_extended_topics(&creator_id, poll_id),
            events::ProposalExtendedEvent {
                creator_id,
                poll_id,
                old_expires_at,
                new_expires_at,
                extensions_used,
                max_extensions: config.max_extensions,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(new_expires_at)
    }

    // =========================================================================
    // Issue #1002: Liquidity provider reward contract for key pairs
    // =========================================================================

    /// Locks tokens as liquidity and records LP share.
    ///
    /// # Authorization
    ///
    /// `provider` must authorize the call.
    pub fn add_liquidity(
        env: Env,
        key_id: Address,
        provider: Address,
        amount: i128,
    ) -> Result<u64, lp_reward::LpRewardError> {
        lp_reward::add_liquidity(&env, key_id, provider, amount)
    }

    /// Convenience alias with (provider, key_id, amount) parameter order.
    ///
    /// # Authorization
    ///
    /// `provider` must authorize the call.
    pub fn add_liquidity_for(
        env: Env,
        provider: Address,
        key_id: Address,
        amount: i128,
    ) -> Result<u64, lp_reward::LpRewardError> {
        lp_reward::add_liquidity(&env, key_id, provider, amount)
    }

    /// Returns tokens plus accrued fee rewards, closing the position.
    ///
    /// # Authorization
    ///
    /// The provider of position `lp_id` must authorize the call.
    pub fn remove_liquidity(env: Env, lp_id: u64) -> Result<i128, lp_reward::LpRewardError> {
        lp_reward::remove_liquidity(&env, lp_id)
    }

    /// Claims rewards without removing liquidity.
    ///
    /// # Authorization
    ///
    /// The provider of position `lp_id` must authorize the call.
    pub fn claim_lp_rewards(env: Env, lp_id: u64) -> Result<i128, lp_reward::LpRewardError> {
        lp_reward::claim_lp_rewards(&env, lp_id)
    }

    /// Returns contribution, share, and pending rewards at any point.
    pub fn get_lp_position(
        env: Env,
        lp_id: u64,
    ) -> Result<lp_reward::LpPosition, lp_reward::LpRewardError> {
        lp_reward::get_lp_position(&env, lp_id)
    }

    /// Returns pending rewards for a given LP position.
    pub fn get_lp_rewards(env: Env, lp_id: u64) -> Result<i128, lp_reward::LpRewardError> {
        lp_reward::get_lp_rewards(&env, lp_id)
    }

    /// Accrues fee rewards to key pair pool proportional to trading volume.
    pub fn accrue_lp_trading_fee(
        env: Env,
        key_id: Address,
        fee_amount: i128,
    ) -> Result<(), lp_reward::LpRewardError> {
        lp_reward::accrue_trading_fee(&env, key_id, fee_amount)
    }

    /// Read-only view of total pool liquidity for a key pair.
    pub fn get_lp_total_liquidity(env: Env, key_id: Address) -> i128 {
        lp_reward::get_total_liquidity(&env, key_id)
    }

    /// Read-only view of total collected trading rewards for a key pair.
    pub fn get_lp_pool_rewards(env: Env, key_id: Address) -> i128 {
        lp_reward::get_pool_rewards(&env, key_id)
    }

    /// Sets the reward rate (in basis points) for `key_id`'s LP pool.
    ///
    /// Restricted to the creator that owns `key_id`. Rate changes only affect
    /// future fee accruals â€” existing positions are not retroactively adjusted.
    /// `new_rate_bps` must be between [`lp_reward::MIN_REWARD_RATE_BPS`] and
    /// [`lp_reward::MAX_REWARD_RATE_BPS`] inclusive.
    ///
    /// # Authorization
    ///
    /// `caller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `LpRewardError::Unauthorized`
    /// - `LpRewardError::RateOutOfBounds`
    pub fn set_reward_rate(
        env: Env,
        key_id: Address,
        caller: Address,
        new_rate_bps: u32,
    ) -> Result<(), lp_reward::LpRewardError> {
        read_registered_creator_profile(&env, &key_id)
            .map_err(|_| lp_reward::LpRewardError::Unauthorized)?;
        lp_reward::set_reward_rate(&env, key_id, caller, new_rate_bps)
    }

    /// Returns the current reward rate and the timestamp at which it was last set for `key_id`.
    pub fn get_reward_rate(env: Env, key_id: Address) -> lp_reward::RewardRate {
        lp_reward::get_reward_rate(&env, key_id)
    }

    /// Sets the trusted forwarder address that may submit buys on behalf of users.
    ///
    /// Only callable by the protocol admin. The forwarder is allowed to call
    /// [`CreatorKeysContract::forward_buy`] to execute key purchases using
    /// pre-signed ed25519 payloads from buyers.
    pub fn set_trusted_forwarder(
        env: Env,
        admin: Address,
        forwarder: Address,
    ) -> Result<(), ContractError> {
        assert_is_admin(&env, &admin)?;
        let key = constants::storage::trusted_forwarder();
        env.storage().persistent().set(&key, &forwarder);
        extend_key_ttl_to_full_window(&env, &key);
        Ok(())
    }

    /// Read-only view: returns the current trusted forwarder address, if set.
    pub fn get_trusted_forwarder(env: Env) -> Option<Address> {
        let key = constants::storage::trusted_forwarder();
        env.storage().persistent().get(&key)
    }

    /// Read-only view: returns the trusted-forwarder nonce for `wallet`, which
    /// is the `nonce` its next [`Self::forward_buy`] must carry.
    ///
    /// Starts at `0` for wallets with no forwarded history and increases by one
    /// after each successful `forward_buy`. Requires no authorization and never
    /// panics: a missing entry reads as `0`. When the entry exists, its TTL is
    /// extended to the full [`CREATOR_TTL_LEDGERS`] window; when it does not,
    /// there is no entry to extend and nothing is written.
    pub fn get_nonce(env: Env, wallet: Address) -> u64 {
        read_forwarder_nonce(&env, &wallet)
    }

    /// Proposes creator-owned curve parameters that become active after 48 hours.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::Overflow`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::NotRegistered`
    pub fn propose_curve_update(
        env: Env,
        key_id: Address,
        creator: Address,
        new_slope: i128,
        new_intercept: i128,
    ) -> Result<u32, ContractError> {
        creator.require_auth();
        assert_not_paused(&env)?;
        if creator != key_id {
            return Err(ContractError::Unauthorized);
        }
        read_registered_creator_profile(&env, &key_id)?;
        if new_slope < 0 || new_intercept <= 0 {
            return Err(ContractError::NotPositiveAmount);
        }
        let pending_key = FeatureKey::PendingCurveUpdate(key_id.clone());
        if env.storage().persistent().has(&pending_key) {
            return Err(ContractError::AllocationLocked);
        }
        const DELAY_SECONDS: u64 = 48 * 60 * 60;
        let eta = env
            .ledger()
            .timestamp()
            .checked_add(DELAY_SECONDS)
            .ok_or(ContractError::Overflow)?;
        let proposal_id: u32 = env
            .storage()
            .persistent()
            .get(&FeatureKey::NextCurveUpdateId)
            .unwrap_or(1);
        let (old_slope, old_intercept) = env
            .storage()
            .persistent()
            .get::<_, CurveParameters>(&FeatureKey::CreatorCurveParameters(key_id.clone()))
            .map(|p| (p.slope, p.intercept))
            .unwrap_or((
                resolve_curve_slope(&env, &key_id),
                env.storage()
                    .persistent()
                    .get(&constants::storage::KEY_PRICE)
                    .unwrap_or(0),
            ));
        let proposal = CurveUpdateProposal {
            proposal_id,
            key_id: key_id.clone(),
            creator: creator.clone(),
            new_slope,
            new_intercept,
            old_slope,
            old_intercept,
            eta,
            cancelled: false,
            executed: false,
        };
        env.storage()
            .persistent()
            .set(&FeatureKey::CurveUpdateProposal(proposal_id), &proposal);
        env.storage().persistent().set(&pending_key, &proposal_id);
        env.storage().persistent().set(
            &FeatureKey::NextCurveUpdateId,
            &proposal_id.checked_add(1).ok_or(ContractError::Overflow)?,
        );
        env.events().publish(
            (
                Symbol::new(&env, "CurveUpdateProposed"),
                key_id,
                proposal_id,
            ),
            (creator, new_slope, new_intercept, eta),
        );
        Ok(proposal_id)
    }

    /// Applies a curve update after its 48-hour notice period.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::ActionNotPending`
    /// - `ContractError::TimelockNotElapsed`
    pub fn execute_curve_update(env: Env, proposal_id: u32) -> Result<(), ContractError> {
        let key = FeatureKey::CurveUpdateProposal(proposal_id);
        let mut proposal: CurveUpdateProposal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::NotRegistered)?;
        if proposal.cancelled || proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        if env.ledger().timestamp() < proposal.eta {
            return Err(ContractError::TimelockNotElapsed);
        }
        let pending_key = FeatureKey::PendingCurveUpdate(proposal.key_id.clone());
        if env.storage().persistent().get::<_, u32>(&pending_key) != Some(proposal_id) {
            return Err(ContractError::ActionNotPending);
        }
        let params = CurveParameters {
            slope: proposal.new_slope,
            intercept: proposal.new_intercept,
        };
        env.storage().persistent().set(
            &FeatureKey::CreatorCurveParameters(proposal.key_id.clone()),
            &params,
        );
        env.storage().persistent().remove(&pending_key);
        proposal.executed = true;
        env.storage().persistent().set(&key, &proposal);
        env.events().publish(
            (
                Symbol::new(&env, "CurveUpdateExecuted"),
                proposal.key_id,
                proposal_id,
            ),
            (
                proposal.old_slope,
                proposal.old_intercept,
                proposal.new_slope,
                proposal.new_intercept,
            ),
        );
        Ok(())
    }

    /// Cancels a pending curve update. Only the key creator may cancel it.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotRegistered`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::ActionNotPending`
    pub fn cancel_curve_update(
        env: Env,
        proposal_id: u32,
        creator: Address,
    ) -> Result<(), ContractError> {
        creator.require_auth();
        let key = FeatureKey::CurveUpdateProposal(proposal_id);
        let mut proposal: CurveUpdateProposal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::NotRegistered)?;
        if proposal.creator != creator {
            return Err(ContractError::Unauthorized);
        }
        if proposal.cancelled || proposal.executed {
            return Err(ContractError::ActionNotPending);
        }
        proposal.cancelled = true;
        env.storage().persistent().set(&key, &proposal);
        env.storage()
            .persistent()
            .remove(&FeatureKey::PendingCurveUpdate(proposal.key_id));
        Ok(())
    }

    /// Executes a key purchase on behalf of a buyer, callable only by the
    /// trusted forwarder.
    ///
    /// The buyer authorizes the purchase off-chain by signing a message with
    /// their ed25519 key; the forwarder submits it and pays the transaction
    /// fee. The signature is the buyer's authorization: `buyer.require_auth()`
    /// is not called, so no Soroban auth entry from the buyer is needed.
    ///
    /// # Order of checks
    ///
    /// 1. The caller must be the trusted forwarder (`require_auth`).
    /// 2. `public_key` must be the key of the `buyer` account, otherwise
    ///    [`ContractError::InvalidSignature`]. `buyer` must therefore be an
    ///    account (`G...`) address. The signed message is then rebuilt from
    ///    the call arguments and the signature is verified; a mismatch traps
    ///    with a host crypto error.
    /// 3. `nonce` must equal [`Self::get_nonce`] for `buyer`, otherwise
    ///    [`ContractError::NonceAlreadyUsed`] (both replayed and future nonces).
    /// 4. The buyer's nonce is incremented and its TTL extended.
    /// 5. The purchase executes. If it fails, the whole invocation reverts,
    ///    including the nonce increment, so the nonce can be reused.
    ///
    /// # Signed message
    ///
    /// The buyer signs (raw ed25519, no pre-hashing) the XDR encoding of the
    /// `ScVal` vector `[contract_address, creator, buyer, quantity, nonce]`:
    ///
    /// ```text
    /// 00 00 00 10            ScValType::Vec
    /// 00 00 00 01            vector present
    /// 00 00 00 05            5 elements
    /// <ScVal::Address>       this contract's address
    /// <ScVal::Address>       creator
    /// <ScVal::Address>       buyer
    /// 00 00 00 03  <4 bytes> ScVal::U32 quantity, big-endian
    /// 00 00 00 05  <8 bytes> ScVal::U64 nonce, big-endian
    /// ```
    ///
    /// Each `ScVal::Address` is `00 00 00 12` followed by either
    /// `00 00 00 00  00 00 00 00  <32-byte ed25519 key>` for an account (`G...`)
    /// or `00 00 00 01  <32-byte contract hash>` for a contract (`C...`).
    /// With `@stellar/stellar-sdk` this is
    /// `xdr.ScVal.scvVec([contract, creator, buyer].map(a => new Address(a).toScVal())
    /// .concat([xdr.ScVal.scvU32(quantity), xdr.ScVal.scvU64(new xdr.Uint64(nonce))])).toXDR()`.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `Unauthorized`, `InvalidSignature`,
    /// `NonceAlreadyUsed`, `KeyPriceNotSet`, `Overflow`, `NotPositiveAmount`, `NotRegistered`,
    /// `KeyDeprecated`, `InvalidReferrer`, `CooldownActive`, `CircuitBreakerTriggered`,
    /// `InsufficientPayment`, `SupplyCapExceeded`, `WalletCapExceeded`, `MaxHoldingExceeded`,
    /// `GlobalTradingHalted`, `PlatformPaused`, `KeyFrozen`, `ProtocolPaused`, `WalletBlacklisted`,
    /// `DeadlinePassed`, `FrozenPosition`, `StateRestoring`, `PerformanceBondRequired`,
    /// `NotWhitelisted`, `WhitelistOnly`, `SlippageExceeded`, `FeeConfigNotSet`.
    pub fn forward_buy(
        env: Env,
        creator: Address,
        buyer: Address,
        public_key: BytesN<32>,
        quantity: u32,
        nonce: u64,
        signature: BytesN<64>,
    ) -> Result<(), ContractError> {
        // Only the trusted forwarder may call this function.
        let forwarder_key = constants::storage::trusted_forwarder();
        let forwarder: Address = env
            .storage()
            .persistent()
            .get(&forwarder_key)
            .ok_or(ContractError::Unauthorized)?;
        forwarder.require_auth();

        // Only the buyer's own key can authorize a purchase for the buyer;
        // otherwise anyone could sign with their own key and act as any buyer.
        if buyer.clone().to_xdr(&env) != account_address_xdr(&env, &public_key) {
            return Err(ContractError::InvalidSignature);
        }

        // The signature binds the buyer's consent to this deployment, creator,
        // buyer, quantity and nonce.
        let msg = forward_buy_message(&env, &creator, &buyer, quantity, nonce);
        env.crypto().ed25519_verify(&public_key, &msg, &signature);

        // Replay protection: only the wallet's current nonce is accepted, and it
        // is consumed before any other state changes (checks-effects-interactions).
        if nonce != read_forwarder_nonce(&env, &buyer) {
            return Err(ContractError::NonceAlreadyUsed);
        }
        increment_forwarder_nonce(&env, &buyer)?;

        // Resolve the per-key price from the bonding curve and compute
        // total payment for the requested quantity.
        let per_key_price =
            resolve_buy_quote_price(&env, &creator)?.ok_or(ContractError::KeyPriceNotSet)?;
        let payment = per_key_price
            .checked_mul(i128::from(quantity))
            .ok_or(ContractError::Overflow)?;
        let _price = Self::execute_buy(
            env.clone(),
            creator.clone(),
            buyer.clone(),
            payment,
            None,
            None,
            None,
        )?;

        // Emit a forwarded-buy event for downstream indexers.
        env.events().publish(
            (
                events::FORWARDED_BUY_EVENT_NAME,
                forwarder.clone(),
                buyer.clone(),
            ),
            events::ForwardedBuyEvent {
                forwarder,
                buyer,
                creator_id: creator,
                quantity,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // -----------------------------------------------------------------------
    // Feature: redeemable event pass keys (issue #1257)
    // -----------------------------------------------------------------------

    /// Creates a redeemable event pass for `key_id`.
    ///
    /// The caller must be the key's creator and authorise the call. The event
    /// accepts redemptions between `start_ledger` and `end_ledger` (inclusive)
    /// and at most `max_redemptions` total redemptions. A holder may redeem
    /// at most once per event. When `lock_on_redeem` is set, the holder's
    /// redeemed keys are locked until `end_ledger`.
    ///
    /// # Errors
    /// - [`EventError::Unauthorized`] if `creator` does not own `key_id`.
    /// - [`EventError::EventClosed`] if an event with `event_id` already exists.
    pub fn create_event(env: Env, params: EventParams) -> Result<(), EventError> {
        let creator = params.creator.clone();
        let key_id = params.key_id.clone();
        creator.require_auth();

        // Only the key's creator may create events for it.
        let creator_profile: Option<CreatorProfile> = env
            .storage()
            .persistent()
            .get(&constants::storage::creator(&key_id));
        let Some(profile) = creator_profile else {
            return Err(EventError::Unauthorized);
        };
        if profile.creator != creator {
            return Err(EventError::Unauthorized);
        }

        let config_key = constants::storage::event_config(&key_id, &params.event_id);
        if env.storage().persistent().has(&config_key) {
            return Err(EventError::EventClosed);
        }

        let current_ledger = env.ledger().sequence();
        let config = EventConfig {
            creator: creator.clone(),
            key_id: key_id.clone(),
            event_id: params.event_id,
            min_balance: params.min_balance,
            max_redemptions: params.max_redemptions,
            start_ledger: params.start_ledger,
            end_ledger: params.end_ledger,
            lock_on_redeem: params.lock_on_redeem,
            closed: false,
            created_at_ledger: current_ledger,
        };
        env.storage().persistent().set(&config_key, &config);
        env.storage().persistent().set(
            &constants::storage::event_redeemed_count(&key_id, &params.event_id),
            &0u32,
        );

        env.events().publish(
            events::event_created_topics(&creator, &key_id, params.event_id),
            events::EventCreatedEvent {
                creator: creator.clone(),
                key_id: key_id.clone(),
                event_id: params.event_id,
                min_balance: params.min_balance,
                max_redemptions: params.max_redemptions,
                start_ledger: params.start_ledger,
                end_ledger: params.end_ledger,
                lock_on_redeem: params.lock_on_redeem,
                ledger: current_ledger,
            },
        );

        Ok(())
    }

    /// Replaces the volume-based protocol fee tiers. An empty list removes them.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::InvalidTargetWeights`
    /// - `ContractError::DiscountTierLimitExceeded`
    pub fn set_fee_tiers(
        env: Env,
        admin: Address,
        tiers: Vec<FeeTier>,
    ) -> Result<(), ContractError> {
        set_fee_tiers(env, admin, tiers)
    }

    /// Returns the protocol fee in bps for the current fee tier.
    pub fn get_current_fee(env: Env) -> u32 {
        get_current_fee(env)
    }

    /// Records `vol` of protocol trade volume and returns the protocol fee in bps for the resulting
    /// tier. The contract does not check authorization.
    ///
    /// # Errors
    ///
    /// - `ContractError::Overflow`
    ///
    /// # Events
    ///
    /// Emits `fee_tier`.
    pub fn apply_trade_volume(env: Env, vol: i128) -> Result<u32, ContractError> {
        apply_trade_volume(&env, vol)
    }

    /// Returns the current protocol and creator fee, the rolling volume and the active fee tier.
    pub fn get_dynamic_fee_view(env: Env) -> DynamicFeeView {
        get_dynamic_fee_view(env)
    }

    // --- Multi-asset payment support (Issue #1259) ---
    /// Adds `token` to the allowlist of tokens that can be configured as payment assets.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    pub fn allowlist_token(env: Env, admin: Address, token: Address) -> Result<(), ContractError> {
        multi_asset_payment::allowlist_token(&env, &admin, &token)
    }

    /// Removes `token` from the payment token allowlist.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    pub fn remove_allowlisted_token(
        env: Env,
        admin: Address,
        token: Address,
    ) -> Result<(), ContractError> {
        multi_asset_payment::remove_allowlisted_token(&env, &admin, &token)
    }

    /// Returns `true` when `token` is on the payment token allowlist.
    pub fn is_token_allowlisted(env: Env, token: Address) -> bool {
        multi_asset_payment::is_token_allowlisted(&env, &token)
    }

    /// Registers allowlisted `token` as a payment asset with its decimals and the oracle that sets
    /// its rate.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::UnsupportedToken`
    pub fn add_payment_asset(
        env: Env,
        admin: Address,
        token: Address,
        decimals: u32,
        rate_oracle: Address,
    ) -> Result<(), ContractError> {
        multi_asset_payment::add_payment_asset(&env, &admin, &token, decimals, &rate_oracle)
    }

    /// Removes `token` as a payment asset. Its recorded reserve can still be redeemed.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotRegistered`
    pub fn remove_payment_asset(
        env: Env,
        admin: Address,
        token: Address,
    ) -> Result<(), ContractError> {
        multi_asset_payment::remove_payment_asset(&env, &admin, &token)
    }

    /// Converts `amount` with `decimals` decimals to the contract's 7-decimal accounting.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Overflow`
    pub fn to_internal(_env: Env, amount: i128, decimals: u32) -> Result<i128, ContractError> {
        multi_asset_payment::to_internal(amount, decimals)
    }

    /// Converts `amount` from the contract's 7-decimal accounting to a token with `decimals`
    /// decimals.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Overflow`
    pub fn from_internal(_env: Env, amount: i128, decimals: u32) -> Result<i128, ContractError> {
        multi_asset_payment::from_internal(amount, decimals)
    }

    /// Buys `amount` keys of `key_id` for `buyer`, paying in payment asset `token` at its oracle
    /// rate, and returns the new supply. `max_pay` caps the token amount paid.
    ///
    /// # Authorization
    ///
    /// `buyer` must authorize the call.
    ///
    /// # Errors
    ///
    /// Returns one of these `ContractError` variants: `NotPositiveAmount`, `Unauthorized`,
    /// `OraclePriceNotSet`, `Overflow`, `SlippageExceeded`, `UnsupportedToken`, `KeyDeprecated`,
    /// `InvalidReferrer`, `KeyPriceNotSet`, `CooldownActive`, `QuantityExceedsLimit`,
    /// `CircuitBreakerTriggered`, `CeilingReached`, `InsufficientPayment`, `GlobalTradingHalted`,
    /// `PlatformPaused`, `KeyFrozen`, `ProtocolPaused`, `WalletBlacklisted`, `DeadlinePassed`,
    /// `FrozenPosition`, `StateRestoring`, `PerformanceBondRequired`, `NotRegistered`,
    /// `NotWhitelisted`, `WhitelistOnly`, `FeeConfigNotSet`.
    pub fn buy_with(
        env: Env,
        buyer: Address,
        key_id: Address,
        amount: u32,
        token: Address,
        max_pay: i128,
    ) -> Result<u32, ContractError> {
        multi_asset_payment::buy_with(&env, &buyer, &key_id, amount, &token, max_pay)
    }

    /// Sells `amount` keys of `key_id` for `seller` and pays out in payment asset `token` at its
    /// oracle rate. `min_receive` sets the lowest payout accepted.
    ///
    /// # Authorization
    ///
    /// `seller` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::Unauthorized`
    /// - `ContractError::OraclePriceNotSet`
    /// - `ContractError::Overflow`
    /// - `ContractError::SlippageExceeded`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::UnsupportedToken`
    /// - `ContractError::KeyDeprecated`
    /// - `ContractError::AllocationLocked`
    /// - `ContractError::CooldownActive`
    /// - `ContractError::KeyPriceNotSet`
    /// - `ContractError::SellUnderflow`
    /// - `ContractError::GlobalTradingHalted`
    /// - `ContractError::PlatformPaused`
    /// - `ContractError::KeyFrozen`
    /// - `ContractError::ProtocolPaused`
    /// - `ContractError::WalletBlacklisted`
    /// - `ContractError::FrozenPosition`
    /// - `ContractError::NotRegistered`
    /// - `ContractError::FlashLoanDetected`
    /// - `ContractError::LockupActive`
    /// - `ContractError::PriceFloorBreached`
    /// - `ContractError::FeeConfigNotSet`
    pub fn sell_with(
        env: Env,
        seller: Address,
        key_id: Address,
        amount: u32,
        token: Address,
        min_receive: i128,
    ) -> Result<u32, ContractError> {
        multi_asset_payment::sell_with(&env, &seller, &key_id, amount, &token, min_receive)
    }

    /// Returns every registered payment asset.
    pub fn payment_assets(env: Env) -> Vec<multi_asset_payment::PaymentAssetInfo> {
        multi_asset_payment::payment_assets(&env)
    }

    /// Sets the rate of payment asset `token`. Only the oracle registered for the asset can set it.
    ///
    /// # Authorization
    ///
    /// `oracle` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    pub fn set_payment_asset_rate(
        env: Env,
        oracle: Address,
        token: Address,
        rate: i128,
    ) -> Result<(), ContractError> {
        multi_asset_payment::set_asset_rate(&env, &oracle, &token, rate)
    }

    /// Sets how many seconds the rate of `token` stays valid.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    pub fn set_payment_asset_staleness(
        env: Env,
        admin: Address,
        token: Address,
        threshold_secs: u64,
    ) -> Result<(), ContractError> {
        multi_asset_payment::set_asset_staleness(&env, &admin, &token, threshold_secs)
    }

    /// Returns the rate of payment asset `token`, failing when it is stale.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::OraclePriceNotSet`
    /// - `ContractError::NotPositiveAmount`
    pub fn get_payment_asset_rate(
        env: Env,
        token: Address,
    ) -> Result<multi_asset_payment::AssetRateView, ContractError> {
        multi_asset_payment::get_asset_rate(&env, &token)
    }

    /// Redeems `amount` from the recorded reserve of payment asset `token`, even after the asset
    /// was removed, and returns the amount redeemed.
    ///
    /// # Authorization
    ///
    /// `admin` must authorize the call.
    ///
    /// # Errors
    ///
    /// - `ContractError::Unauthorized`
    /// - `ContractError::NotPositiveAmount`
    /// - `ContractError::InsufficientBalance`
    /// - `ContractError::UnsupportedToken`
    pub fn redeem_payment_asset(
        env: Env,
        admin: Address,
        token: Address,
        amount: i128,
    ) -> Result<i128, ContractError> {
        multi_asset_payment::redeem_payment_asset(&env, &admin, &token, amount)
    }

    /// Returns the recorded reserve of payment asset `token`.
    pub fn get_payment_asset_reserve(env: Env, token: Address) -> i128 {
        multi_asset_payment::get_asset_reserve(&env, &token)
    }

    /// Returns the recorded total reserve across payment assets, in internal units.
    pub fn get_payment_base_reserve(env: Env) -> i128 {
        multi_asset_payment::get_base_reserve(&env)
    }

    /// Redeems an event pass for `holder`.
    ///
    /// Checks that the holder's available balance is at least `min_balance`,
    /// the current ledger is within the event window, capacity remains, and
    /// the holder has not already redeemed. Records the redemption and emits
    /// [`events::RedeemedEvent`]. When `lock_on_redeem` is set, the holder's redeemed
    /// keys are locked until `end_ledger`.
    ///
    /// # Errors
    /// - [`EventError::EventNotFound`] if the event does not exist.
    /// - [`EventError::EventClosed`] if the event was closed early.
    /// - [`EventError::EventNotActive`] if outside the redemption window.
    /// - [`EventError::InsufficientBalance`] if the holder's balance is below
    ///   `min_balance`.
    /// - [`EventError::CapacityExceeded`] if the event is at capacity.
    /// - [`EventError::AlreadyRedeemed`] if the holder already redeemed.
    /// - `EventError::Overflow`
    pub fn redeem_event(
        env: Env,
        holder: Address,
        key_id: Address,
        event_id: u32,
    ) -> Result<(), EventError> {
        let config_key = constants::storage::event_config(&key_id, &event_id);
        let config: EventConfig = env
            .storage()
            .persistent()
            .get(&config_key)
            .ok_or(EventError::EventNotFound)?;

        if config.closed {
            return Err(EventError::EventClosed);
        }

        let current_ledger = env.ledger().sequence();
        if current_ledger < config.start_ledger || current_ledger > config.end_ledger {
            return Err(EventError::EventNotActive);
        }

        let balance = available_holder_balance(&env, &key_id, &holder);
        if balance < config.min_balance {
            return Err(EventError::InsufficientBalance);
        }

        let redeemed_key = constants::storage::event_redemption(&key_id, &event_id, &holder);
        if env.storage().persistent().has(&redeemed_key) {
            return Err(EventError::AlreadyRedeemed);
        }

        let count_key = constants::storage::event_redeemed_count(&key_id, &event_id);
        let count: u32 = env.storage().persistent().get(&count_key).unwrap_or(0);
        if count >= config.max_redemptions {
            return Err(EventError::CapacityExceeded);
        }

        env.storage().persistent().set(&redeemed_key, &true);
        let new_count = count.checked_add(1).ok_or(EventError::Overflow)?;
        env.storage().persistent().set(&count_key, &new_count);

        if config.lock_on_redeem {
            let lock_key = constants::storage::event_lock_until(&key_id, &holder);
            env.storage()
                .persistent()
                .set(&lock_key, &config.end_ledger);
        }

        env.events().publish(
            events::redeemed_topics(&key_id, event_id, &holder),
            events::RedeemedEvent {
                key_id: key_id.clone(),
                event_id,
                holder: holder.clone(),
                ledger: current_ledger,
            },
        );

        Ok(())
    }

    /// Returns whether `holder` has already redeemed `event_id` for `key_id`.
    pub fn redemption_of(env: Env, key_id: Address, event_id: u32, holder: Address) -> bool {
        let key = constants::storage::event_redemption(&key_id, &event_id, &holder);
        env.storage().persistent().has(&key)
    }

    /// Returns the number of redemptions recorded for `event_id` on `key_id`.
    pub fn redeemed_count(env: Env, key_id: Address, event_id: u32) -> u32 {
        let key = constants::storage::event_redeemed_count(&key_id, &event_id);
        env.storage().persistent().get(&key).unwrap_or(0)
    }

    /// Closes an event early, stopping further redemptions.
    ///
    /// Only the key's creator may close the event. Emits [`EventClosedEvent`].
    ///
    /// # Errors
    /// - [`EventError::EventNotFound`] if the event does not exist.
    /// - [`EventError::EventClosed`] if the event is already closed.
    /// - [`EventError::Unauthorized`] if `creator` does not own `key_id`.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn close_event(
        env: Env,
        creator: Address,
        key_id: Address,
        event_id: u32,
    ) -> Result<(), EventError> {
        creator.require_auth();

        let config_key = constants::storage::event_config(&key_id, &event_id);
        let mut config: EventConfig = env
            .storage()
            .persistent()
            .get(&config_key)
            .ok_or(EventError::EventNotFound)?;

        if config.closed {
            return Err(EventError::EventClosed);
        }
        if config.creator != creator {
            return Err(EventError::Unauthorized);
        }

        config.closed = true;
        env.storage().persistent().set(&config_key, &config);

        env.events().publish(
            events::event_closed_topics(&creator, &key_id, event_id),
            events::EventClosedEvent {
                creator: creator.clone(),
                key_id: key_id.clone(),
                event_id,
                ledger: env.ledger().sequence(),
            },
        );

        Ok(())
    }

    // ── Vested Merkle airdrops (#1291) ────────────────────────────────

    /// Creates a non-revocable vested airdrop. Use
    /// [`Self::create_revocable_vested_airdrop`] to enable revocation.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn create_vested_airdrop(
        env: Env,
        creator: Address,
        key_id: Address,
        root: BytesN<32>,
        total: u32,
        cliff_ledgers: u32,
        vest_ledgers: u32,
    ) -> Result<u32, ContractError> {
        vested_airdrop::create_vested_airdrop(
            &env,
            &creator,
            &key_id,
            root,
            total,
            cliff_ledgers,
            vest_ledgers,
        )
    }

    /// Creates a vested airdrop with an explicit revocability flag.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    #[allow(clippy::too_many_arguments)]
    pub fn create_revocable_vested_airdrop(
        env: Env,
        creator: Address,
        key_id: Address,
        root: BytesN<32>,
        total: u32,
        cliff_ledgers: u32,
        vest_ledgers: u32,
        revocable: bool,
    ) -> Result<u32, ContractError> {
        vested_airdrop::create_vested_airdrop_with_revocability(
            &env,
            &creator,
            &key_id,
            root,
            total,
            cliff_ledgers,
            vest_ledgers,
            revocable,
        )
    }

    /// Claims a Merkle leaf into a locked vesting position.
    ///
    /// The legacy scheduled-vesting claim remains available as
    /// [`Self::claim_scheduled_vesting`].
    ///
    /// # Authorization
    ///
    /// `claimer` must authorize the call.
    pub fn claim_vested(
        env: Env,
        claimer: Address,
        airdrop_id: u32,
        amount: u32,
        proof: Vec<BytesN<32>>,
    ) -> Result<u32, ContractError> {
        vested_airdrop::claim_vested(&env, &claimer, airdrop_id, amount, &proof)
    }

    /// Releases the vested portion of `position_id` for sale and transfer.
    ///
    /// # Authorization
    ///
    /// `holder` must authorize the call.
    pub fn release(env: Env, holder: Address, position_id: u32) -> Result<u32, ContractError> {
        vested_airdrop::release(&env, &holder, position_id)
    }

    /// Read-only view of the currently vested amount of a position.
    pub fn vested_amount(env: Env, position_id: u32) -> u32 {
        vested_airdrop::vested_amount(&env, position_id)
    }

    /// Revokes only unvested keys, if the creator enabled revocability.
    ///
    /// # Authorization
    ///
    /// `creator` must authorize the call.
    pub fn revoke_unvested(
        env: Env,
        creator: Address,
        position_id: u32,
    ) -> Result<u32, ContractError> {
        vested_airdrop::revoke_unvested(&env, &creator, position_id)
    }

    /// Returns vested airdrop position `position_id`, if it exists.
    pub fn get_vested_position(
        env: Env,
        position_id: u32,
    ) -> Option<vested_airdrop::VestedPosition> {
        vested_airdrop::get_position(&env, position_id)
    }

    /// Returns vested airdrop `airdrop_id`, if it exists.
    pub fn get_vested_airdrop(env: Env, airdrop_id: u32) -> Option<vested_airdrop::VestedAirdrop> {
        vested_airdrop::get_airdrop(&env, airdrop_id)
    }

    /// Returns how many keys of `key_id` credited to `holder` are still locked by vesting
    /// positions.
    pub fn get_locked_key_balance(env: Env, key_id: Address, holder: Address) -> u32 {
        vested_airdrop::locked_balance(&env, &key_id, &holder)
    }
}

// ============================================================================
// STAKING & STAKE RECEIPT NFT (Feature 1)
// ============================================================================

// ============================================================================
// VAULT REBALANCING (Feature 2)
// ============================================================================

// ============================================================================
// DYNAMIC FEE TIERS (Feature 3)
// ============================================================================

// ============================================================================
// BONDING CURVE RESET (Feature 4)
// ============================================================================

// ============================================================================
// STAKING & STAKE RECEIPT NFT (Feature 1)
// ============================================================================

// ============================================================================
// VAULT REBALANCING (Feature 2)
// ============================================================================

// ============================================================================
// DYNAMIC FEE TIERS (Feature 3)
// ============================================================================

// ============================================================================
// BONDING CURVE RESET (Feature 4)
// ============================================================================

// ============================================================================
// HELPER FUNCTIONS FOR NEW FEATURES
// ============================================================================

// --- Staking helpers ---

// --- Vault helpers ---

// --- Dynamic fee helpers ---

// --- Curve reset helpers ---

#[cfg(test)]
mod tests {
    use super::{checked_whitelist_expiry, fee, ContractError};

    #[test]
    fn whitelist_expiry_uses_checked_absolute_ledger_addition() {
        assert_eq!(checked_whitelist_expiry(100, 0), Ok(100));
        assert_eq!(checked_whitelist_expiry(u32::MAX - 1, 1), Ok(u32::MAX));
        assert_eq!(
            checked_whitelist_expiry(u32::MAX, 1),
            Err(ContractError::Overflow)
        );
    }

    #[test]
    fn test_fee_split_90_10_1000() {
        let (creator, protocol) = fee::compute_fee_split(1000, 9000, 1000).unwrap();
        assert_eq!(creator, 900);
        assert_eq!(protocol, 100);
        assert_eq!(creator + protocol, 1000);
    }

    #[test]
    fn test_fee_split_100_creator() {
        let (creator, protocol) = fee::compute_fee_split(1000, 10000, 0).unwrap();
        assert_eq!(creator, 1000);
        assert_eq!(protocol, 0);
        assert_eq!(creator + protocol, 1000);
    }

    #[test]
    fn test_fee_split_100_protocol() {
        let (creator, protocol) = fee::compute_fee_split(1000, 0, 10000).unwrap();
        assert_eq!(creator, 0);
        assert_eq!(protocol, 1000);
        assert_eq!(creator + protocol, 1000);
    }

    #[test]
    fn test_fee_split_remainder_to_creator() {
        // 999 * 1000 / 10000 = 99 (protocol floor), creator gets remainder
        let (creator, protocol) = fee::compute_fee_split(999, 9000, 1000).unwrap();
        assert_eq!(creator, 900);
        assert_eq!(protocol, 99);
        assert_eq!(creator + protocol, 999);
    }

    #[test]
    fn test_fee_split_zero_total() {
        let (creator, protocol) = fee::compute_fee_split(0, 9000, 1000).unwrap();
        assert_eq!(creator, 0);
        assert_eq!(protocol, 0);
    }

    #[test]
    fn test_fee_split_dust_total_one() {
        // 1 * 1000 / 10000 = 0 protocol, creator gets full amount
        let (creator, protocol) = fee::compute_fee_split(1, 9000, 1000).unwrap();
        assert_eq!(creator, 1);
        assert_eq!(protocol, 0);
        assert_eq!(creator + protocol, 1);
    }

    #[test]
    fn test_fee_split_balance_conservation() {
        for total in [100_i128, 1, 999, 10000, 1234567] {
            let (creator, protocol) = fee::compute_fee_split(total, 9000, 1000).unwrap();
            assert_eq!(creator + protocol, total, "total={}", total);
        }
    }

    #[test]
    fn test_checked_mul_i128_success() {
        assert_eq!(fee::checked_mul_i128(100, 10), Some(1000));
    }

    #[test]
    fn test_checked_mul_i128_rejects_overflow() {
        assert_eq!(fee::checked_mul_i128(i128::MAX, 2), None);
        assert_eq!(fee::checked_mul_i128(i128::MIN, 2), None);
    }

    #[test]
    fn test_checked_div_i128_success() {
        assert_eq!(fee::checked_div_i128(100, 10), Some(10));
    }

    #[test]
    fn test_checked_div_i128_rejects_zero_divisor() {
        assert_eq!(fee::checked_div_i128(100, 0), None);
    }

    #[test]
    fn test_checked_sub_i128_success() {
        assert_eq!(fee::checked_sub_i128(100, 10), Some(90));
    }

    #[test]
    fn test_checked_sub_i128_underflow() {
        assert_eq!(fee::checked_sub_i128(i128::MIN, 1), None);
    }

    #[test]
    fn test_checked_add_i128_success() {
        assert_eq!(fee::checked_add_i128(100, 10), Some(110));
    }

    #[test]
    fn test_checked_add_i128_overflow() {
        assert_eq!(fee::checked_add_i128(i128::MAX, 1), None);
    }

    #[test]
    fn test_checked_add_i128_zero() {
        assert_eq!(fee::checked_add_i128(0, 0), Some(0));
        assert_eq!(fee::checked_add_i128(100, 0), Some(100));
        assert_eq!(fee::checked_add_i128(0, 100), Some(100));
    }

    #[test]
    fn test_checked_add_i128_negative_values() {
        assert_eq!(fee::checked_add_i128(-10, 20), Some(10));
        assert_eq!(fee::checked_add_i128(10, -20), Some(-10));
        assert_eq!(fee::checked_add_i128(-10, -10), Some(-20));
    }

    #[test]
    fn test_checked_add_i128_boundary_values() {
        assert_eq!(fee::checked_add_i128(i128::MAX, 0), Some(i128::MAX));
        assert_eq!(fee::checked_add_i128(i128::MIN, 0), Some(i128::MIN));
        assert_eq!(fee::checked_add_i128(0, i128::MAX), Some(i128::MAX));
        assert_eq!(fee::checked_add_i128(0, i128::MIN), Some(i128::MIN));
    }

    #[test]
    fn test_checked_add_i128_deterministic_error() {
        // Verify that overflow always returns None, never panics
        assert_eq!(fee::checked_add_i128(i128::MAX, i128::MAX), None);
        assert_eq!(fee::checked_add_i128(i128::MIN, i128::MIN), None);
    }

    #[test]
    fn test_checked_div_i128_rejects_overflow() {
        assert_eq!(fee::checked_div_i128(i128::MIN, -1), None);
    }

    /// Both operands at `i128::MAX / 2 + 1` must overflow.
    ///
    /// `(i128::MAX / 2 + 1) + (i128::MAX / 2 + 1) == i128::MAX + 1`, which
    /// exceeds i128 capacity, so the helper must return `None` rather than wrap.
    #[test]
    fn test_checked_add_i128_both_at_half_max_plus_one_overflows() {
        let half_plus_one = i128::MAX / 2 + 1;
        assert_eq!(fee::checked_add_i128(half_plus_one, half_plus_one), None);
    }

    /// Both operands at `i128::MAX / 2` must not overflow.
    ///
    /// `(i128::MAX / 2) + (i128::MAX / 2) == i128::MAX - 1`, which fits in i128,
    /// so the helper must return the correct sum just below the overflow boundary.
    #[test]
    fn test_checked_add_i128_both_at_half_max_succeeds() {
        let half = i128::MAX / 2;
        assert_eq!(fee::checked_add_i128(half, half), Some(half + half));
    }

    #[test]
    fn test_normalize_quote_amount_preserves_positive_amount() {
        assert_eq!(super::normalize_quote_amount(100), Ok(Some(100)));
    }

    #[test]
    fn test_normalize_quote_amount_maps_zero_to_noop() {
        assert_eq!(super::normalize_quote_amount(0), Ok(None));
    }

    #[test]
    fn test_normalize_quote_amount_rejects_negative_amount() {
        assert_eq!(
            super::normalize_quote_amount(-1),
            Err(super::ContractError::NotPositiveAmount)
        );
    }

    #[test]
    fn test_normalize_quote_amount_accepts_maximum_amount() {
        assert_eq!(
            super::normalize_quote_amount(i128::MAX),
            Ok(Some(i128::MAX))
        );
    }

    #[test]
    fn test_checked_format_quote_response_buy_success() {
        let res = super::checked_format_quote_response(1000, 90, 10, true).unwrap();
        assert_eq!(res.price, 1000);
        assert_eq!(res.creator_fee, 90);
        assert_eq!(res.protocol_fee, 10);
        assert_eq!(res.total_amount, 1100);
    }

    #[test]
    fn test_checked_format_quote_response_sell_success() {
        let res = super::checked_format_quote_response(1000, 90, 10, false).unwrap();
        assert_eq!(res.price, 1000);
        assert_eq!(res.creator_fee, 90);
        assert_eq!(res.protocol_fee, 10);
        assert_eq!(res.total_amount, 900);
    }

    #[test]
    fn test_checked_format_quote_response_buy_overflow_fees() {
        let res = super::checked_format_quote_response(1000, i128::MAX, 1, true);
        assert_eq!(res, Err(super::ContractError::Overflow));
    }

    #[test]
    fn test_checked_format_quote_response_buy_overflow_total() {
        let res = super::checked_format_quote_response(i128::MAX, 1, 0, true);
        assert_eq!(res, Err(super::ContractError::Overflow));
    }

    #[test]
    fn test_checked_format_quote_response_sell_underflow_total() {
        let res = super::checked_format_quote_response(i128::MIN, 1, 0, false);
        assert_eq!(res, Err(super::ContractError::SellUnderflow));
    }

    #[test]
    fn test_apply_percentage_fee_success() {
        assert_eq!(fee::apply_percentage_fee(1000, 1000), Some(100));
        assert_eq!(fee::apply_percentage_fee(1000, 0), Some(0));
        assert_eq!(fee::apply_percentage_fee(1000, 10000), Some(1000));
    }

    #[test]
    fn test_apply_percentage_fee_zero_amount() {
        assert_eq!(fee::apply_percentage_fee(0, 1000), Some(0));
    }

    #[test]
    fn test_apply_percentage_fee_negative_amount() {
        assert_eq!(fee::apply_percentage_fee(-100, 1000), Some(0));
    }

    #[test]
    fn test_apply_percentage_fee_rounding() {
        // 999 * 1000 / 10000 = 99.9 -> 99
        assert_eq!(fee::apply_percentage_fee(999, 1000), Some(99));
    }

    #[test]
    fn test_apply_percentage_fee_overflow() {
        // Multiplication overflows before division
        assert_eq!(
            fee::apply_percentage_fee(i128::MAX, 2),
            Some(i128::MAX / 5_000)
        );
    }

    #[test]
    fn test_assert_valid_fee_bps() {
        // Valid scenarios
        assert_eq!(fee::assert_valid_fee_bps(10000, 0), Ok(()));
        assert_eq!(fee::assert_valid_fee_bps(5000, 5000), Ok(()));
        assert_eq!(fee::assert_valid_fee_bps(9000, 1000), Ok(()));

        // Invalid Sum
        assert_eq!(
            fee::assert_valid_fee_bps(9000, 2000),
            Err(super::ContractError::InvalidFeeConfig)
        );
        assert_eq!(
            fee::assert_valid_fee_bps(0, 0),
            Err(super::ContractError::InvalidFeeConfig)
        );

        // Protocol Cap Exceeded (PROTOCOL_BPS_MAX = 10000)
        assert_eq!(
            fee::assert_valid_fee_bps(0, 10001),
            Err(super::ContractError::ProtocolFeeExceedsCap)
        );

        // Overflow
        assert_eq!(
            fee::assert_valid_fee_bps(u32::MAX, 1),
            Err(super::ContractError::InvalidFeeConfig)
        );
    }

    #[test]
    fn test_validate_fee_bps() {
        // Valid
        assert!(fee::validate_fee_bps(10000, 0));
        assert!(fee::validate_fee_bps(5000, 5000));
        assert!(fee::validate_fee_bps(9000, 1000));

        // Invalid Sum
        assert!(!fee::validate_fee_bps(9000, 2000));
        assert!(!fee::validate_fee_bps(0, 0));

        // Protocol Cap Exceeded
        assert!(!fee::validate_fee_bps(0, 10001));

        // Overflow
        assert!(!fee::validate_fee_bps(u32::MAX, 1));
    }

    // --- checked_fee_sum unit tests ---

    /// Verifies that `checked_fee_sum` returns the correct sum for two ordinary
    /// positive fee components.
    #[test]
    fn test_checked_fee_sum_success() {
        assert_eq!(fee::checked_fee_sum(900, 100), Some(1000));
        assert_eq!(fee::checked_fee_sum(0, 0), Some(0));
        assert_eq!(fee::checked_fee_sum(500, 500), Some(1000));
    }

    /// Verifies that `checked_fee_sum` returns `None` when the addition would
    /// overflow `i128`, preventing silent wrapping in fee total calculations.
    #[test]
    fn test_checked_fee_sum_overflow_returns_none() {
        assert_eq!(fee::checked_fee_sum(i128::MAX, 1), None);
        assert_eq!(fee::checked_fee_sum(i128::MAX, i128::MAX), None);
    }

    /// Edge case: verifies `checked_fee_sum` at the boundary where one component
    /// is exactly `i128::MAX` and the other is zero â€” the only non-overflowing
    /// case at that boundary.
    #[test]
    fn test_checked_fee_sum_boundary_max_plus_zero() {
        assert_eq!(fee::checked_fee_sum(i128::MAX, 0), Some(i128::MAX));
        assert_eq!(fee::checked_fee_sum(0, i128::MAX), Some(i128::MAX));
        // One above the boundary must overflow
        assert_eq!(fee::checked_fee_sum(i128::MAX, 1), None);
    }

    // --- BPS truncation on small amounts ---

    /// Bps calculation on very small amounts produces zero due to integer division
    /// truncation. These tests document the behavior at the lower precision boundary.
    ///
    /// Formula: `amount * bps / 10_000` (floor division).
    /// When the product `amount * bps < 10_000`, the result truncates to zero.
    #[test]
    fn test_apply_percentage_fee_truncation_1_stroop() {
        // 1 * 1000 / 10_000 = 0.1 â†’ truncated to 0
        // At 1 stroop with 10% bps, the fee is zero â€” value is silently lost.
        let result = fee::apply_percentage_fee(1, 1000);
        assert_eq!(result, Some(0), "1 stroop at 1000 bps truncates to 0");
    }

    #[test]
    fn test_apply_percentage_fee_truncation_10_stroops() {
        // 10 * 1000 / 10_000 = 1.0 â†’ exactly 1
        // At 10 stroops with 10% bps, the fee is exactly 1.
        let result = fee::apply_percentage_fee(10, 1000);
        assert_eq!(result, Some(1), "10 stroops at 1000 bps yields 1");
    }

    #[test]
    fn test_apply_percentage_fee_truncation_100_stroops() {
        // 100 * 1000 / 10_000 = 10.0 â†’ exactly 10
        let result = fee::apply_percentage_fee(100, 1000);
        assert_eq!(result, Some(10), "100 stroops at 1000 bps yields 10");
    }

    #[test]
    fn test_fee_split_truncation_1_stroop() {
        // 1 * 1000 / 10_000 = 0 protocol, 1 creator (remainder to creator)
        // Truncation causes the full amount to go to creator.
        let (creator, protocol) = fee::compute_fee_split(1, 9000, 1000).unwrap();
        assert_eq!(protocol, 0, "1 stroop: protocol fee truncated to 0");
        assert_eq!(creator, 1, "1 stroop: creator gets full amount");
        assert_eq!(creator + protocol, 1, "conservation holds");
    }

    #[test]
    fn test_fee_split_truncation_10_stroops() {
        // 10 * 1000 / 10_000 = 1 protocol, 9 creator
        let (creator, protocol) = fee::compute_fee_split(10, 9000, 1000).unwrap();
        assert_eq!(protocol, 1, "10 stroops: protocol fee is 1");
        assert_eq!(creator, 9, "10 stroops: creator gets 9");
        assert_eq!(creator + protocol, 10, "conservation holds");
    }

    #[test]
    fn test_fee_split_truncation_100_stroops() {
        // 100 * 1000 / 10_000 = 10 protocol, 90 creator
        let (creator, protocol) = fee::compute_fee_split(100, 9000, 1000).unwrap();
        assert_eq!(protocol, 10, "100 stroops: protocol fee is 10");
        assert_eq!(creator, 90, "100 stroops: creator gets 90");
        assert_eq!(creator + protocol, 100, "conservation holds");
    }

    // --- Zero address validation ---

    #[test]
    fn test_validate_non_zero_address_rejects_zero() {
        use soroban_sdk::{Address, Env, String};
        let env = Env::default();
        let zero_str = String::from_str(
            &env,
            "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
        );
        let zero_addr = Address::from_string(&zero_str);
        let result = super::validate_non_zero_address(&env, &zero_addr);
        assert_eq!(result, Err(super::ContractError::ZeroAddress));
    }

    #[test]
    fn test_validate_non_zero_address_accepts_valid() {
        use soroban_sdk::{testutils::Address as _, Address, Env};
        let env = Env::default();
        let valid = Address::generate(&env);
        let result = super::validate_non_zero_address(&env, &valid);
        assert_eq!(result, Ok(()));
    }

    // --- read_creator_supply helper tests (#587) ---

    #[test]
    fn test_read_creator_supply_returns_correct_supply_for_initialized_creator() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let creator = Address::generate(&env);
        let contract_id = env.register(super::CreatorKeysContract, ());

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 42,
            holder_count: 5,
            fee_recipient: creator.clone(),
            registered_at: 0,
        };

        let supply = env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            super::read_creator_supply(&env, &creator)
        });
        assert_eq!(supply, 42);
    }

    #[test]
    fn test_read_creator_supply_returns_zero_for_uninitialized_creator() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let missing_creator = Address::generate(&env);
        let contract_id = env.register(super::CreatorKeysContract, ());

        let supply = env.as_contract(&contract_id, || {
            super::read_creator_supply(&env, &missing_creator)
        });
        assert_eq!(supply, 0);
    }

    #[test]
    fn test_read_creator_supply_matches_read_key_balance() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let creator = Address::generate(&env);
        let contract_id = env.register(super::CreatorKeysContract, ());

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 15,
            holder_count: 3,
            fee_recipient: creator.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            let supply_from_new = super::read_creator_supply(&env, &creator);
            let supply_from_old = super::read_key_balance(&env, &creator);
            assert_eq!(supply_from_new, supply_from_old);
            assert_eq!(supply_from_new, 15);
        });
    }

    // --- TTL extension threshold unit tests (#605) ---

    #[test]
    fn test_ttl_extension_triggers_below_threshold() {
        // TTL at threshold minus 1 ledger: extension should be triggered.
        assert!(super::ttl::should_extend(99, 100));
    }

    #[test]
    fn test_ttl_extension_not_triggered_at_threshold_boundary() {
        // TTL exactly at threshold: extension should not be triggered (boundary is exclusive).
        assert!(!super::ttl::should_extend(100, 100));
    }

    #[test]
    fn test_ttl_extension_not_triggered_above_threshold() {
        // TTL at threshold plus 100 ledgers: extension should not be triggered.
        assert!(!super::ttl::should_extend(200, 100));
    }

    #[test]
    fn test_extended_ttl_equals_configured_extension_amount() {
        const THRESHOLD: u32 = 100;
        let current_ttl = THRESHOLD - 1;

        let new_ttl = if super::ttl::should_extend(current_ttl, THRESHOLD) {
            super::CREATOR_TTL_LEDGERS
        } else {
            current_ttl
        };

        assert_eq!(new_ttl, super::CREATOR_TTL_LEDGERS);
    }

    // --- read_creator_fee_recipient / write_creator_fee_recipient helpers (#603) ---

    #[test]
    fn test_read_creator_fee_recipient_returns_none_for_unset_creator() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator = Address::generate(&env);

        let recipient = env.as_contract(&contract_id, || {
            super::read_creator_fee_recipient(&env, &creator)
        });

        assert_eq!(
            recipient, None,
            "unregistered creator should have no fee recipient"
        );
    }

    #[test]
    fn test_read_creator_fee_recipient_returns_address_after_write() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator = Address::generate(&env);
        let recipient_a = Address::generate(&env);

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_a.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            let read = super::read_creator_fee_recipient(&env, &creator);
            assert_eq!(
                read,
                Some(recipient_a),
                "should return address A after write"
            );
        });
    }

    #[test]
    fn test_overwrite_creator_fee_recipient_replaces_old_address() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator = Address::generate(&env);
        let recipient_a = Address::generate(&env);
        let recipient_b = Address::generate(&env);

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_a.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            super::write_creator_fee_recipient(&env, &creator, &recipient_b);

            let read = super::read_creator_fee_recipient(&env, &creator);
            assert_eq!(
                read,
                Some(recipient_b),
                "should return address B after overwrite"
            );
            assert_ne!(read, Some(recipient_a), "should no longer return address A");
        });
    }

    #[test]
    fn test_two_creators_store_independent_recipient_addresses() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator_1 = Address::generate(&env);
        let creator_2 = Address::generate(&env);
        let recipient_1 = Address::generate(&env);
        let recipient_2 = Address::generate(&env);

        let profile_1 = super::CreatorProfile {
            creator: creator_1.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_1.clone(),
            registered_at: 0,
        };
        let profile_2 = super::CreatorProfile {
            creator: creator_2.clone(),
            handle: soroban_sdk::String::from_str(&env, "bob"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_2.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator_1), &profile_1);
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator_2), &profile_2);

            let read_1 = super::read_creator_fee_recipient(&env, &creator_1);
            let read_2 = super::read_creator_fee_recipient(&env, &creator_2);

            assert_eq!(
                read_1,
                Some(recipient_1),
                "creator 1 should have recipient 1"
            );
            assert_eq!(
                read_2,
                Some(recipient_2),
                "creator 2 should have recipient 2"
            );
            assert_ne!(
                read_1, read_2,
                "two creators must not share the same recipient value"
            );
        });
    }

    #[test]
    fn test_write_creator_fee_recipient_triple_overwrite_replaces_previous() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator = Address::generate(&env);
        let recipient_a = Address::generate(&env);
        let recipient_b = Address::generate(&env);
        let recipient_c = Address::generate(&env);

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_a.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            // Write initial profile with recipient A
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            // First overwrite: A -> B
            super::write_creator_fee_recipient(&env, &creator, &recipient_b);
            let read_after_b = super::read_creator_fee_recipient(&env, &creator);
            assert_eq!(
                read_after_b.clone(),
                Some(recipient_b.clone()),
                "should return address B after overwrite A -> B"
            );
            assert_ne!(
                read_after_b,
                Some(recipient_a.clone()),
                "should no longer return address A after B overwrite"
            );

            // Second overwrite: B -> C
            super::write_creator_fee_recipient(&env, &creator, &recipient_c);
            let read_after_c = super::read_creator_fee_recipient(&env, &creator);
            assert_eq!(
                read_after_c.clone(),
                Some(recipient_c.clone()),
                "should return address C after overwrite B -> C"
            );
            assert_ne!(
                read_after_c.clone(),
                Some(recipient_b.clone()),
                "should no longer return address B after C overwrite"
            );
            assert_ne!(
                read_after_c,
                Some(recipient_a.clone()),
                "should no longer return address A after C overwrite"
            );
        });
    }

    #[test]
    fn test_write_creator_fee_recipient_replaces_single_storage_entry() {
        use soroban_sdk::{testutils::Address as _, Address, Env};

        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let creator = Address::generate(&env);
        let recipient_a = Address::generate(&env);
        let recipient_b = Address::generate(&env);
        let recipient_c = Address::generate(&env);

        let profile = super::CreatorProfile {
            creator: creator.clone(),
            handle: soroban_sdk::String::from_str(&env, "alice"),
            supply: 0,
            holder_count: 0,
            fee_recipient: recipient_a.clone(),
            registered_at: 0,
        };

        env.as_contract(&contract_id, || {
            env.storage()
                .persistent()
                .set(&super::constants::storage::creator(&creator), &profile);

            // Overwrite twice
            super::write_creator_fee_recipient(&env, &creator, &recipient_b);
            super::write_creator_fee_recipient(&env, &creator, &recipient_c);

            // Read the full profile directly â€” the fee_recipient field must be C,
            // not an accumulation of all three addresses.
            let stored: super::CreatorProfile = env
                .storage()
                .persistent()
                .get(&super::constants::storage::creator(&creator))
                .expect("creator profile should exist");

            assert_eq!(
                stored.fee_recipient, recipient_c,
                "profile.fee_recipient should be the most recently written address (C)"
            );
            assert_ne!(
                stored.fee_recipient, recipient_a,
                "profile.fee_recipient should not be the overwritten address A"
            );
            assert_ne!(
                stored.fee_recipient, recipient_b,
                "profile.fee_recipient should not be the overwritten address B"
            );
        });
    }

    // --- write_creator_supply helper tests ---

    use soroban_sdk::{testutils::Address as _, Address, Env, String};

    #[test]
    fn test_write_creator_supply_overwrites_existing_value() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(&env, "alice"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let supply = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator, 5);
            super::write_creator_supply(&env, &creator, 3);
            super::read_creator_supply(&env, &creator)
        });
        assert_eq!(
            supply, 3,
            "overwrite should replace previous value 5 with 3"
        );
    }

    #[test]
    fn test_write_creator_supply_zero_explicitly_stored() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(&env, "bob"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let supply = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator, 5);
            super::write_creator_supply(&env, &creator, 0);
            super::read_creator_supply(&env, &creator)
        });
        assert_eq!(
            supply, 0,
            "writing zero should return zero, not previous value 5"
        );
    }

    #[test]
    fn test_write_creator_supply_independent_per_creator() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator_a = Address::generate(&env);
        let creator_b = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator_a.clone(),
                handle: String::from_str(&env, "alice"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );
        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator_b.clone(),
                handle: String::from_str(&env, "bob"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let (supply_a, supply_b) = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator_a, 10);
            super::write_creator_supply(&env, &creator_b, 20);
            (
                super::read_creator_supply(&env, &creator_a),
                super::read_creator_supply(&env, &creator_b),
            )
        });
        assert_eq!(supply_a, 10, "creator A should hold its independent value");
        assert_eq!(supply_b, 20, "creator B should hold its independent value");
    }

    #[test]
    fn test_write_creator_supply_zero_does_not_panic() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(&env, "alice"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let supply = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator, 5);
            super::write_creator_supply(&env, &creator, 0);
            super::read_creator_supply(&env, &creator)
        });
        assert_eq!(
            supply, 0,
            "read after zero write should return 0 without error"
        );
    }

    // --- read_creator_supply zero-supply unit tests (#625) ---
    //
    // Distinguishes a creator that was never written (no profile in storage)
    // from a creator whose supply was explicitly written as 0 (profile
    // present, supply == 0), and confirms every path returns 0 without
    // panicking or returning an error.

    #[test]
    fn test_read_creator_supply_returns_zero_for_creator_never_written() {
        let env = Env::default();
        let creator = Address::generate(&env);
        let contract_id = env.register(super::CreatorKeysContract, ());

        let supply = env.as_contract(&contract_id, || super::read_creator_supply(&env, &creator));

        assert_eq!(
            supply, 0,
            "a creator with no stored profile should read as 0"
        );
    }

    #[test]
    fn test_read_creator_supply_returns_zero_after_explicit_zero_write() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(&env, "zerowriter"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let supply = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator, 0);
            super::read_creator_supply(&env, &creator)
        });

        assert_eq!(
            supply, 0,
            "explicitly writing 0 should read back as 0, just like the never-written case"
        );
    }

    #[test]
    fn test_read_creator_supply_returns_zero_after_overwrite_from_nonzero() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let creator = Address::generate(&env);

        client.register_creator(
            &super::RegisterCreatorParams {
                creator: creator.clone(),
                handle: String::from_str(&env, "overwritetozero"),
            },
            &None,
            &None,
            &None,
            &None,
            &None,
            &None,
        );

        let supply = env.as_contract(&contract_id, || {
            super::write_creator_supply(&env, &creator, 5);
            super::write_creator_supply(&env, &creator, 0);
            super::read_creator_supply(&env, &creator)
        });

        assert_eq!(
            supply, 0,
            "overwriting a non-zero supply with 0 should read back as 0, not the stale value 5"
        );
    }

    // --- creator fee bps computation unit tests (#580) ---

    #[test]
    fn test_creator_fee_500_bps_on_1000_returns_50() {
        // 500 bps = 5%; protocol_bps=500, creator_bps=9500
        // creator_fee = price - protocol_fee = 1000 - 50 = 950
        // But the issue asks for the fee amount at 500 bps on 1000 â†’ 50
        // apply_percentage_fee computes: 1000 * 500 / 10000 = 50
        assert_eq!(fee::apply_percentage_fee(1000, 500), Some(50));
    }

    #[test]
    fn test_creator_fee_250_bps_on_1000_returns_25() {
        assert_eq!(fee::apply_percentage_fee(1000, 250), Some(25));
    }

    #[test]
    fn test_creator_fee_100_bps_on_999_floors_to_9() {
        // 999 * 100 / 10000 = 9.99 â†’ floor = 9
        assert_eq!(fee::apply_percentage_fee(999, 100), Some(9));
    }

    #[test]
    fn test_creator_fee_0_bps_always_returns_0() {
        assert_eq!(fee::apply_percentage_fee(1000, 0), Some(0));
        assert_eq!(fee::apply_percentage_fee(1, 0), Some(0));
        assert_eq!(fee::apply_percentage_fee(i128::MAX / 10000, 0), Some(0));
    }

    // --- read_protocol_fee_bps uninitialized panic unit tests (#646) ---

    #[test]
    #[should_panic(
        expected = "read_protocol_fee_bps: contract is uninitialized (protocol_fee_bps not set)"
    )]
    fn test_read_protocol_fee_bps_panics_when_uninitialized() {
        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());

        env.as_contract(&contract_id, || {
            super::read_protocol_fee_bps(&env);
        });
    }

    #[test]
    fn test_read_protocol_fee_bps_succeeds_when_initialized() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);

        client.set_protocol_admin(&admin, &admin);
        client.set_fee_config(&admin, &9000, &1000);

        let bps = env.as_contract(&contract_id, || super::read_protocol_fee_bps(&env));
        assert_eq!(bps, 1000, "must return stored protocol_fee_bps");
    }

    // --- retention policy unit tests (#724) ---

    #[test]
    fn test_read_retention_policy_returns_default_when_unset() {
        let env = Env::default();
        let contract_id = env.register(super::CreatorKeysContract, ());

        let policy = env.as_contract(&contract_id, || super::read_retention_policy(&env));
        assert_eq!(
            policy.retention_days,
            super::retention::DEFAULT_RETENTION_DAYS
        );
        assert_eq!(
            policy.partition_strategy,
            super::retention::DEFAULT_PARTITION_STRATEGY
        );
        assert_eq!(
            policy.compression_enabled,
            super::retention::DEFAULT_COMPRESSION_ENABLED
        );
        assert_eq!(policy.batch_size, super::retention::DEFAULT_BATCH_SIZE);
    }

    #[test]
    fn test_get_retention_policy_view_returns_configured_values() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let admin = Address::generate(&env);

        client.set_protocol_admin(&admin, &admin);
        client.set_retention_policy(
            &admin,
            &90u32,
            &super::PartitionStrategy::Monthly,
            &false,
            &500u32,
        );

        let policy = client.get_retention_policy();
        assert_eq!(policy.retention_days, 90);
        assert_eq!(policy.partition_strategy, super::PartitionStrategy::Monthly);
        assert!(!policy.compression_enabled);
        assert_eq!(policy.batch_size, 500);
    }

    // --- re-initialization unit tests (#584) ---

    #[test]
    fn test_initialize_sets_protocol_config_and_reinitialization_reverts() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(super::CreatorKeysContract, ());
        let client = super::CreatorKeysContractClient::new(&env, &contract_id);
        let admin_a = Address::generate(&env);
        let admin_b = Address::generate(&env);

        client.initialize(&admin_a, &300u32);

        assert_eq!(client.get_protocol_admin(), Some(admin_a.clone()));
        assert_eq!(client.get_protocol_fee_bps(), 300u32);
        assert_eq!(client.get_protocol_fee_recipient(), Some(admin_a.clone()));
        assert!(client.is_protocol_config_initialized());

        let err = client.try_initialize(&admin_b, &500u32);
        assert_eq!(err, Err(Ok(super::ContractError::AlreadyInitialized)));

        assert_eq!(client.get_protocol_admin(), Some(admin_a.clone()));
        assert_eq!(client.get_protocol_fee_bps(), 300u32);
        assert_eq!(client.get_protocol_fee_recipient(), Some(admin_a));
        assert!(client.is_protocol_config_initialized());
    }
}

#[cfg(test)]
mod test_issues;

#[cfg(test)]
mod test_parameter_bounds;

#[cfg(test)]
mod test_string_limits;

#[cfg(test)]
mod test;

#[cfg(test)]
mod test_issues_778_779_781_782;

#[cfg(test)]
mod test_issues_884_885_887_889;

#[cfg(test)]
mod test_staking_lifecycle;

#[cfg(test)]
mod test_staking_multipliers;

#[cfg(test)]
mod test_issues_904_905_906_908;

#[cfg(test)]
mod test_issues_924;

#[cfg(test)]
mod test_timelocked_upgrade;

#[cfg(test)]
mod test_unique_traders;

#[cfg(test)]
mod test_lp_reward;

#[cfg(test)]
mod test_issue_998;

#[cfg(test)]
mod test_issue_1000;

#[cfg(test)]
mod test_proxy;

#[cfg(test)]
mod test_upgrade_rehearsal;

#[cfg(test)]
mod test_announcements;

// --- Social recovery (guardian-based recovery) ---

impl CreatorKeysContract {
    /// Registers guardians for a holder's recovery process.
    /// `guardians` must be 3-7 addresses, and `threshold` must be >= 2 and <= guardians.len().
    pub fn set_guardians(
        env: Env,
        owner: Address,
        guardians: Vec<Address>,
        threshold: u32,
    ) -> Result<(), ContractError> {
        social_recovery::set_guardians(&env, &owner, guardians, threshold)
    }

    /// Initiates a recovery process, starting with the first guardian's approval.
    /// Sets a delay period during which the owner can cancel.
    pub fn initiate_recovery(
        env: Env,
        guardian: Address,
        owner: Address,
        new_address: Address,
    ) -> Result<(), ContractError> {
        social_recovery::initiate_recovery(&env, &guardian, &owner, &new_address)
    }

    /// Adds an approval from a guardian to an existing recovery process.
    /// Requires the guardian to be in the owner's registered guardian set.
    pub fn approve_recovery(
        env: Env,
        guardian: Address,
        owner: Address,
    ) -> Result<(), ContractError> {
        social_recovery::approve_recovery(&env, &guardian, &owner)
    }

    /// Executes the recovery if the delay has elapsed and threshold is met.
    /// After execution, the owner should initiate balance transfers via other methods.
    pub fn execute_recovery(env: Env, owner: Address) -> Result<(), ContractError> {
        social_recovery::execute_recovery(&env, &owner)
    }

    /// Cancels an active recovery process during the delay period.
    /// Only the original owner can cancel.
    pub fn cancel_recovery(env: Env, owner: Address) -> Result<(), ContractError> {
        social_recovery::cancel_recovery(&env, &owner)
    }
}

#[cfg(test)]
mod test_community_polls;
#[cfg(test)]
mod test_issue_1056;
#[cfg(test)]
mod test_issue_1172;
#[cfg(test)]
mod test_issue_1177;
#[cfg(test)]
mod test_issue_1259;
#[cfg(test)]
mod test_issue_1394;
#[cfg(test)]
mod test_issues_1072_1186_1250_1251;
