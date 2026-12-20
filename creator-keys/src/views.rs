//! views items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

#![allow(unused_imports, dead_code)]

use crate::*;
use common::guard::ReentrancyGuard;
use crate::growing_storage::GrowingStorage;
use soroban_sdk::{
    auth::{ContractContext, InvokerContractAuthEntry, SubContractInvocation},
    contract, contractclient, contracterror, contractimpl, contracttype,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Map, String, Symbol, TryFromVal, Val, Vec,
};
pub use common::{KeyReceiver, KeyReceiverClient, KEY_RECEIVED_ACK};
pub use events::{SlippageExceeded, SlippageExceededEvent};
pub use multi_asset_payment::{
    AssetRateView, BoughtWithEvent, PaymentAssetAddedEvent, PaymentAssetConfig, PaymentAssetInfo,
    PaymentAssetRemovedEvent,
};
pub use protocol_constants::*;
pub use subscription_tiers::{SubscriptionTier, SubscriptionTierError, TierSubscription};
#[cfg(not(target_family = "wasm"))]
pub use proxy::{BondingCurveProxy, BondingCurveProxyClient};
pub use vote_delegation::VoteDelegationKey;

/// Stable, non-optional view of creator details.
///
/// Returned by [`CreatorKeysContract::get_creator_details`] and
/// [`CreatorKeysContract::get_creators_batch`] for indexer-friendly consumption.
/// When `is_registered` is `false`, default values are returned for all other fields,
/// including `registered_at: 0`.
///
/// # Field Stability
///
/// Fields are append-only. Do not reorder existing fields; the Soroban XDR encoder
/// serialises struct fields in declaration order and downstream indexers rely on
/// positional stability.
#[derive(Clone)]
#[contracttype]
pub struct CreatorDetailsView {
    pub creator: Address,
    pub handle: String,
    pub supply: u32,
    pub is_registered: bool,
    /// Ledger sequence number at the time the creator registered.
    ///
    /// Set to `env.ledger().sequence()` inside [`CreatorKeysContract::register_creator`].
    /// Returns `0` for unregistered addresses so callers never receive an `Option`.
    /// Clients can use this field to sort a marketplace grid chronologically without
    /// maintaining a separate off-chain index.
    pub registered_at: u32,
}

/// Stable, non-optional view of a holder's key count for a creator.
///
/// Returned by [`CreatorKeysContract::get_holder_key_count`] for indexer-friendly consumption.
/// When `creator_exists` is `false`, the creator is not registered and `key_count` is `0`.
/// When `creator_exists` is `true` but the holder has no keys, `key_count` is `0`.
#[derive(Clone)]
#[contracttype]
pub struct HolderKeyCountView {
    pub creator: Address,
    pub holder: Address,
    pub key_count: u32,
    pub creator_exists: bool,
}

/// Aggregated read-only snapshot of all key-level fields for a registered creator.
///
/// Returned by [`CreatorKeysContract::get_key_stats`] in a single RPC call so server
/// sync and admin snapshot endpoints no longer need multiple round trips.
///
/// # Field Stability
///
/// Fields are append-only. Do not reorder existing fields; the Soroban XDR encoder
/// serialises struct fields in declaration order and downstream indexers rely on
/// positional stability.
///
/// # Auction fields
///
/// `auction_price`, `auction_supply`, and `auction_sold` are populated only when a
/// pre-launch auction is configured for the creator. When no auction is configured,
/// all three fields are `0` and `has_auction` is `false`.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct KeyStatsView {
    /// Current bonding-curve (or auction) price for the next key purchase, in stroops.
    pub current_price: i128,
    /// Number of keys currently in circulation (does not include locked/unclaimed allocation).
    pub circulating_supply: u32,
    /// Number of distinct wallets holding at least one key.
    pub holder_count: u32,
    /// Whether protocol-wide trading is paused (`true` means buys/sells are blocked).
    pub trading_paused: bool,
    /// Hard supply ceiling configured by the creator, or `0` when uncapped.
    pub supply_cap: u32,
    /// Per-wallet holding cap in basis points (e.g. `1000` = 10 % of supply), or `0` when uncapped.
    pub holder_cap_bps: u32,
    /// Circuit-breaker price-jump threshold percentage (default `30`).
    pub circuit_breaker_threshold_bps: u32,
    /// Sell lockup window in seconds; `0` means no lockup is configured.
    pub lockup_duration_seconds: u64,
    /// Launch-penalty basis points applied to early sellers; `0` means no penalty is configured.
    pub launch_penalty_bps: u32,
    /// Per-wallet buy cooldown in ledgers; `0` means no cooldown is configured.
    pub buy_cooldown_ledgers: u32,
    /// Per-transaction maximum buy quantity; `0` means no limit is configured.
    pub max_buy_quantity: u32,
    /// `true` when a pre-launch auction is currently configured for this creator.
    pub has_auction: bool,
    /// Fixed auction price per key, in stroops. `0` when `has_auction` is `false`.
    pub auction_price: i128,
    /// Total keys available at the fixed auction price. `0` when `has_auction` is `false`.
    pub auction_supply: u32,
    /// Keys already sold through the auction. `0` when `has_auction` is `false`.
    pub auction_sold: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CreatorRatingView {
    pub score: u32,
    pub total_ratings: u32,
    pub last_updated_ledger: u32,
}

/// Return type for `get_revenue_share` showing claimable and claimed amounts (issue #1135).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RevenueShareView {
    /// Amount currently claimable by the wallet.
    pub claimable_amount: i128,
    /// Amount already claimed by the wallet from this distribution.
    pub claimed_amount: i128,
}

/// Aggregated analytics returned by `get_analytics`.
///
/// All fields are read-only accumulators updated on every trade.
/// Fields are append-only â€” do not reorder.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct AnalyticsView {
    /// Creator address.
    pub creator: Address,
    /// Total number of buy and sell operations (all time).
    pub trade_count: u64,
    /// Number of unique wallets that have ever traded this creator's keys.
    pub unique_traders: u64,
    /// Cumulative trade volume in XLM stroops.
    pub total_volume: i128,
}

/// Full reputation state for a creator, returned by `get_reputation`.
///
/// Fields are append-only â€” do not reorder.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ReputationView {
    /// Creator address.
    pub creator: Address,
    /// Current floor-bounded reputation score.
    pub score: i128,
    /// Signed per-reason contribution breakdown.
    pub breakdown: ReputationBreakdown,
    /// Number of key launches credited.
    pub key_launches: u32,
    /// Number of milestones credited.
    pub milestones_reached: u32,
    /// Number of governance votes participated in.
    pub governance_participations: u32,
    /// Number of governance violations recorded.
    pub governance_violations: u32,
    /// `true` when the creator's key has been deprecated.
    pub deprecated: bool,
    /// Current weighted, time-decayed holder rating from zero to one hundred.
    pub rating_score: u32,
    /// Number of submitted holder ratings.
    pub total_ratings: u32,
    /// Ledger of the most recent holder rating.
    pub last_updated_ledger: u32,
}

/// Read-only view of a proposal's quorum-escalation state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EscalationView {
    /// Proposal id, scoped to the creator.
    pub poll_id: u32,
    /// Current deadline ledger.
    pub expires_at: u32,
    /// Extensions already consumed.
    pub extensions_used: u32,
    /// Maximum extensions allowed by the active config.
    pub max_extensions: u32,
    /// Number of ledgers remaining before the deadline.
    pub ledgers_remaining: u32,
    /// Current participation in basis points of circulating supply.
    pub participation_bps: u32,
    /// Quorum requirement in basis points of circulating supply.
    pub quorum_bps: u32,
    /// `true` when participation has reached the escalation threshold.
    pub eligible: bool,
    /// `true` when no further extension is possible.
    pub exhausted: bool,
}

/// Live market-state view for a creator's key, aggregating the individual
/// read-only getters into a single call.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct KeyMarketStatsView {
    /// Creator address.
    pub creator: Address,
    /// Keys currently in circulation.
    pub supply: u32,
    /// Current buy price from the bonding curve, before fees (XLM stroops).
    pub buy_price: i128,
    /// Current sell price after the configured bid-ask spread (XLM stroops).
    pub sell_price: i128,
    /// Distinct wallets holding at least one key.
    pub holder_count: u32,
    /// Cumulative trade volume (XLM stroops).
    pub volume: i128,
}

pub fn get_stake_position(
    env: Env,
    creator: Address,
    owner: Address,
    stake_id: u32,
) -> Option<StakePosition> {
    read_position(&env, &creator, &owner, stake_id)
}

pub fn get_stake_nft(env: Env, token_id: u64) -> Option<StakeNftRecord> {
    read_nft(&env, token_id)
}

pub fn get_staked_keys(env: Env, creator: Address, owner: Address) -> u32 {
    read_staked_keys(&env, &creator, &owner)
}

pub fn get_stake_nft_id(env: Env, creator: Address, stake_id: u32, owner: Address) -> Option<u64> {
    read_nft_id(&env, &creator, stake_id, &owner)
}

pub fn get_target_weights(env: Env, creator: Address) -> Vec<TargetWeight> {
    read_target_weights(&env, &creator)
}

pub fn get_vault_allocations(env: Env, creator: Address) -> Vec<VaultAllocation> {
    read_allocations(&env, &creator)
}

pub fn get_vault_total_value(env: Env, creator: Address) -> i128 {
    let w = read_target_weights(&env, &creator);
    if w.is_empty() {
        return 0;
    }
    let Ok(p) = resolve_prices(&env, &creator, &w) else {
        return 0;
    };
    let a = read_allocations(&env, &creator);
    let mut t: i128 = 0;
    for (i, al) in a.iter().enumerate() {
        t = t
            .checked_add(
                al.units
                    .checked_mul(p.get(i as u32).unwrap_or(0))
                    .unwrap_or(0),
            )
            .unwrap_or(0);
    }
    t
}

pub fn get_vault_key_price(env: Env, creator: Address, key: Address) -> Option<i128> {
    read_key_price(&env, &creator, &key)
}

pub fn get_vault_tolerance_bps(env: Env, creator: Address) -> u32 {
    read_tolerance_bps(&env, &creator)
}

pub fn get_vault_drift(env: Env, creator: Address) -> Vec<VaultDrift> {
    let w = read_target_weights(&env, &creator);
    if w.is_empty() {
        return Vec::new(&env);
    }
    let Ok(p) = resolve_prices(&env, &creator, &w) else {
        return Vec::new(&env);
    };
    let Ok(u) = resolve_units(&env, &w, &read_allocations(&env, &creator)) else {
        return Vec::new(&env);
    };
    let Ok(a) = value_allocations(&env, &w, &u, &p) else {
        return Vec::new(&env);
    };
    let tv = total_value_of(&a).unwrap_or(0);
    let Ok(tgt) = compute_target_values(&env, &w, tv) else {
        return Vec::new(&env);
    };
    let mut d = Vec::new(&env);
    for (i, w) in w.iter().enumerate() {
        let cv = a.get(i as u32).map(|x| x.value).unwrap_or(0);
        let tv = tgt.get(i as u32).unwrap_or(0);
        let diff = cv - tv;
        let mag = if diff < 0 { -diff } else { diff };
        let drift = if tv > 0 {
            mag.checked_mul(i128::from(fee::BPS_MAX)).unwrap_or(0) / tv
        } else {
            0
        };
        d.push_back(VaultDrift {
            key: w.key,
            weight_bps: w.weight_bps,
            target_value: tv,
            current_value: cv,
            drift_bps: drift,
        });
    }
    d
}

pub fn get_governance_address(env: Env) -> Option<Address> {
    read_governance_address(&env)
}

pub fn get_fee_discount_for_wallet(env: &Env, wallet: &Address) -> u32 {
    let volume = wallet_rolling_volume(env, wallet);
    let mut discount = 0;
    for tier in read_discount_tiers(env).iter() {
        if volume >= tier.volume_threshold {
            discount = tier.discount_bps;
        } else {
            break;
        }
    }
    discount
}

pub fn get_current_fee(env: Env) -> u32 {
    current_protocol_bps(&env)
}

pub fn get_dynamic_fee_view(env: Env) -> DynamicFeeView {
    let s = read_protocol_fee_config(&env);
    let p = current_protocol_bps(&env);
    let t = read_fee_tiers(&env);
    DynamicFeeView {
        protocol_bps: p,
        creator_bps: if s.is_some() { fee::BPS_MAX - p } else { 0 },
        rolling_volume: rolling_volume(&env),
        tier_index: active_tier_index(&t, rolling_volume(&env)),
        is_configured: !t.is_empty(),
    }
}

pub fn get_fee_tiers(env: Env) -> Vec<FeeTier> {
    read_fee_tiers(&env)
}

pub fn get_rolling_volume(env: Env) -> i128 {
    rolling_volume(&env)
}

pub fn get_volume_buckets(env: Env) -> Vec<VolumeBucket> {
    read_volume_buckets(&env)
}

pub fn get_curve_reset_count(env: Env, creator: Address) -> u32 {
    read_reset_count(&env, &creator)
}

pub fn get_creator_curve_slope(env: Env, creator: Address) -> Option<i128> {
    read_creator_slope(&env, &creator)
}

/// Returns current bootstrap price or None if bootstrap period has ended.
pub fn get_bootstrap_price(env: Env, key_id: Address) -> Option<i128> {
    bootstrapping::get_bootstrap_price_internal(&env, &key_id)
}

