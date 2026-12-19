//! trading items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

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

/// Returned by [`CreatorKeysContract::get_protocol_fee_view`] for indexer-friendly consumption.
/// When `is_configured` is `false`, both bps fields are `0` and no fee config has been stored.
#[derive(Clone)]
#[contracttype]
pub struct ProtocolFeeView {
    pub creator_bps: u32,
    pub protocol_bps: u32,
    pub is_configured: bool,
}

/// Stable, non-optional view of a creator's fee configuration.
///
/// Returned by [`CreatorKeysContract::get_creator_fee_config`] for indexer-friendly consumption.
/// When `is_registered` is `false`, the creator does not exist and both bps fields are `0`.
/// When `is_configured` is `false`, the creator exists but no global fee config has been set.
#[derive(Clone)]
#[contracttype]
pub struct CreatorFeeView {
    pub creator_bps: u32,
    pub protocol_bps: u32,
    pub is_registered: bool,
    pub is_configured: bool,
}

/// Stable, non-optional view of a buy or sell quote.
///
/// Returned by [`CreatorKeysContract::get_buy_quote`] and [`CreatorKeysContract::get_sell_quote`].
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct QuoteResponse {
    pub price: i128,
    pub creator_fee: i128,
    pub protocol_fee: i128,
    pub total_amount: i128,
}

/// Supply snapshot for a key, returned by [`CreatorKeysContract::get_supply_info`]
/// (issue #997).
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct SupplyInfo {
    /// Current number of keys in circulation.
    pub supply: u32,
    /// Hard supply cap configured at deployment, or `0` when uncapped.
    pub cap: u32,
    /// Keys that can still be minted: `cap - supply`, or `u32::MAX` when uncapped.
    pub remaining: u32,
}

/// Shared result type for read-only quote methods.
pub type QuoteViewResult = Result<QuoteResponse, ContractError>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum CurvePreset {
    Linear = 0,
    Quadratic = 1,
    Flat = 2,
}

/// Direction of a slippage-protected bonding-curve swap.
///
/// Consumed by [`CreatorKeysContract::swap`] and
/// [`CreatorKeysContract::get_price_impact`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum SwapDirection {
    /// Purchase `amount` keys, walking the curve up from the current supply.
    Buy = 0,
    /// Sell `amount` keys, walking the curve down from the current supply.
    Sell = 1,
}

/// Per-key trade size limits enforced inside [`CreatorKeysContract::swap`].
///
/// A value of `0` for `max_buy` or `max_sell` means no limit is configured for
/// that direction, so any swap amount is accepted for that direction.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TradeLimit {
    /// Maximum buy quantity per single swap for this key.
    pub max_buy: u32,
    /// Maximum sell quantity per single swap for this key.
    pub max_sell: u32,
}

/// A single price snapshot stored on every buy or sell trade.
///
/// The ring buffer of these snapshots powers the time-weighted average price
/// (TWAP) oracle inside the bonding curve contract. `cumulative` is the running
/// sum of `price_i * delta_t_i` up to and including this snapshot; it is used
/// by [`CreatorKeysContract::get_twap_seconds`] so the TWAP for an arbitrary
/// window can be computed with two array lookups rather than a full scan.
///
/// Field stability: do not reorder; Soroban XDR serialises struct fields in
/// declaration order and on-chain data would become unreadable for clients.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TwapPriceSnapshot {
    /// Unix timestamp (seconds) when the trade that produced this snapshot
    /// was executed.
    pub timestamp: u64,
    /// Bonding-curve spot price (stroops) at the end of the trade.
    pub price: i128,
    /// Cumulative `sum(price_i * delta_t_i)` up to and including this
    /// snapshot.  Used to compute the TWAP for any window in O(1) after a
    /// binary search.
    pub cumulative: i128,
}

/// Price ceiling configuration for a creator's key to protect against abnormal spikes.
///
/// When a buy would result in a post-trade price exceeding `ceiling`, the buy is
/// rejected and a cool-off period begins. New buys are blocked until the cool-off
/// elapses. Sells are always allowed, even during cool-off.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceCeilingConfig {
    /// Maximum price (in stroops) the key may reach after a buy.
    pub ceiling: i128,
    /// Cool-off duration in ledgers after the first rejected buy.
    pub cooloff_ledgers: u32,
}

/// Current cool-off state for a key's price ceiling.
///
/// Tracks whether a cool-off is active and when it expires.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceCeilingStatus {
    /// `true` if a cool-off period is currently active.
    pub active: bool,
    /// Ledger sequence when the cool-off period expires (unused if `active` is `false`).
    pub cooloff_end_ledger: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CurveParameters {
    pub slope: i128,
    pub intercept: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeeDiscountTier {
    pub volume_threshold: i128,
    pub discount_bps: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WalletVolumeBucket {
    pub bucket_start: u64,
    pub volume: i128,
}

/// Configuration for a creator's fixed-price pre-launch auction phase.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct AuctionConfig {
    pub auction_price: i128,
    pub auction_supply: u32,
    pub auction_sold: u32,
}

/// Latest price published by the authorised oracle address.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct OraclePrice {
    pub price: i128,
    /// Ledger timestamp (seconds) at which the price was published.
    pub updated_at: u64,
}

/// Oracle price together with its staleness state, returned by `get_oracle_price`.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct OraclePriceView {
    pub price: i128,
    pub updated_at: u64,
    /// `true` when the price is older than the configured staleness threshold.
    pub is_stale: bool,
}

/// Single discount tier definition.
///
/// # Evaluation Order & Tie Resolution (#549)
/// Tiers are evaluated in strictly ascending order of minimum volume threshold (`threshold`).
/// When a creator's cumulative volume qualifies for multiple discount tiers, the last matching
/// tier wins, applying the lowest fee rate.
///
/// ### Worked Example
/// Given three tiers at 1,000, 5,000, and 10,000 XLM volume:
/// A creator at 7,000 XLM qualifies for the first two tiers (1,000 and 5,000 XLM) and receives
/// the tier-2 fee rate (the last matching tier).
///
/// ### Invariants
/// - Tier updates take effect on the next trade and do not apply retroactively.
/// - Once earned, a tier is retained even if volume theoretically drops below a threshold.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DiscountTier {
    /// Volume threshold in stroops; creator must reach or exceed this cumulative volume.
    pub threshold: i128,
    /// Protocol fee basis points applied when threshold is met.
    pub protocol_bps: u32,
}

/// A single price observation recorded for a creator, used to compute TWAP.
///
/// `ledger` is the Soroban ledger sequence number at which the observation was
/// recorded and `price` is the bonding-curve price observed at that ledger.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct PriceObservation {
    pub ledger: u32,
    pub price: i128,
}

/// Internal result of the shared buy implementation.
pub(crate) struct BuyOutcome {
    pub new_supply: u32,
    pub keys_bought: u32,
    pub total_price: i128,
}

/// Result of a single order in a batch buy.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BatchBuyOrderResult {
    pub creator: Address,
    pub quantity: u32,
    pub price_paid: i128,
}

/// Result of a single order in a batch sell.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BatchSellOrderResult {
    pub key_id: Address,
    pub quantity: u32,
    pub proceeds: i128,
}

/// One dynamic fee tier.
///
/// # Evaluation Order & Tie Resolution (#549)
/// Tiers are evaluated in strictly ascending order of `volume_threshold`. When a creator's
/// volume satisfies multiple tiers, the last matching tier wins so the lowest fee rate is applied.
///
/// ### Worked Example
/// Given three tiers at 1,000, 5,000, and 10,000 XLM volume:
/// A creator at 7,000 XLM qualifies for the first two tiers (1,000 and 5,000 XLM) and receives
/// the tier-2 rate (the highest threshold met).
///
/// Updates take effect on the next trade (non-retroactive), and earned tiers are retained.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct FeeTier {
    pub volume_threshold: i128,
    pub protocol_bps: u32,
}

/// One slice of the rolling volume window.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VolumeBucket {
    pub bucket_start: u32,
    pub volume: i128,
}

/// Non-optional view of the active dynamic fee.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DynamicFeeView {
    pub protocol_bps: u32,
    pub creator_bps: u32,
    pub rolling_volume: i128,
    pub tier_index: u32,
    pub is_configured: bool,
}

/// Curve parameters applied from a reset point onwards.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CurveConfig {
    pub preset: CurvePreset,
    pub slope: i128,
}

