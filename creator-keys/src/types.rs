//! types items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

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

/// Stable, non-optional view of the protocol fee configuration.
///
/// Returned by [`CreatorKeysContract::get_cooldown_status`] (issue #974).
/// Describes whether a wallet is currently within the per-wallet trade cooldown
/// window for a creator's key.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CooldownStatus {
    /// `true` when the wallet is inside the cooldown window and trades are blocked.
    pub active: bool,
    /// Unix timestamp at which the cooldown expires and trading resumes.
    /// `0` when no cooldown is active or none is configured for this creator.
    pub expires_at: u64,
}

/// Response for bonding curve price simulation (simulate_buy / simulate_sell).
///
/// Returns both the total cost (or proceeds) and the per-unit price for the
/// requested quantity, computed from the current bonding curve formula without
/// writing to any storage entry.
///
/// # Fields
/// - `total_cost` â€“ total cost (buy) or net proceeds (sell) for `quantity` keys
/// - `per_unit_price` â€“ price per single key (before fees)
/// - `creator_fee` â€“ total creator fee portion for `quantity`
/// - `protocol_fee` â€“ total protocol fee portion for `quantity`
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct SimulateResponse {
    pub total_cost: i128,
    pub per_unit_price: i128,
    pub creator_fee: i128,
    pub protocol_fee: i128,
}

/// Aggregated read-only snapshot of protocol-wide configuration, returned by
/// [`CreatorKeysContract::get_protocol_status`] (issue #792).
///
/// Backs the server's `GET /protocol/status` endpoint so a single RPC call
/// surfaces the global trading-paused flag and the core config values instead
/// of one round trip per field.
///
/// # Field Stability
///
/// Fields are append-only. Do not reorder existing fields; the Soroban XDR
/// encoder serialises struct fields in declaration order and downstream
/// indexers rely on positional stability.
///
/// # Defaults
///
/// Unset config entries report their documented defaults: `false` for
/// `global_trading_paused`, [`DEFAULT_PROTOCOL_FEE_BPS`] for
/// `protocol_fee_bps`, `None` for `treasury_address`,
/// [`DEFAULT_LOCKUP_DURATION_SECS`] for `lockup_duration_seconds`, and `0`
/// for `min_investment_amount`.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct ProtocolStatus {
    /// `true` while the protocol-wide emergency trading halt is active.
    pub global_trading_paused: bool,
    /// Protocol trade fee in basis points.
    pub protocol_fee_bps: u32,
    /// Current treasury address, or `None` when unconfigured.
    pub treasury_address: Option<Address>,
    /// Sell lockup window in seconds.
    pub lockup_duration_seconds: u64,
    /// Minimum investment amount in stroops; `0` when unconfigured.
    pub min_investment_amount: i128,
}

/// Archive partition strategy for retention management.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum PartitionStrategy {
    Daily = 0,
    Weekly = 1,
    Monthly = 2,
    Ledger = 3,
}

/// Archive retention policy configuration.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RetentionPolicy {
    pub retention_days: u32,
    pub partition_strategy: PartitionStrategy,
    pub compression_enabled: bool,
    pub batch_size: u32,
}

/// Lifecycle state of a creator's archive (#709).
///
/// A creator is `Active` until `archive_creator` records a manifest for it.
/// `Archived` means the manifest exists but restoration has not started.
/// `Restoring` is the window in which the archived state is being copied back
/// to active storage: reads keep working and buys are held off until
/// `complete_restore` finishes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum CreatorLifecycle {
    Active = 0,
    Archived = 1,
    Restoring = 2,
}

/// Snapshot of a creator's operational state, written by `archive_creator` and
/// replayed into the live profile by `complete_restore` (#709).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ArchiveManifest {
    pub state: CreatorLifecycle,
    pub supply: u32,
    pub holder_count: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct ReinvestResult {
    pub keys_bought: u32,
    pub remainder_returned: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeprecationWindow {
    pub floor_price: i128,
    pub window_expiry: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WeightedRating {
    pub score: u32,
    pub holder_balance: u32,
    pub total_supply: u32,
    pub timestamp: u64,
    pub ledger: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct SecondarySaleResult {
    pub seller_proceeds: i128,
    pub royalty_amount: i128,
}

/// Metadata recorded for each creator-funded revenue distribution (issue #1135).
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct RevenueDistributionMeta {
    /// Creator / key ID who funded the distribution.
    pub key_id: Address,
    /// Ledger sequence when the snapshot was executed.
    pub snapshot_ledger: u32,
    /// Total requested distribution amount.
    pub total_amount: i128,
    /// Total allocated amount actually debited and claimable by holders.
    pub allocated_amount: i128,
    /// Undistributed remainder from floor-division dust (retained in creator fee balance).
    pub remainder: i128,
    /// Total key supply eligible at the time of distribution.
    pub total_entitled_keys: u32,
}

/// One ranked holder inside a [`LeaderboardSnapshot`].
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LeaderboardEntry {
    /// 1-based rank; `1` is the largest balance in the snapshot.
    pub rank: u32,
    /// Holder the balance belongs to.
    pub holder: Address,
    /// Key balance held at the snapshot ledger.
    pub balance: u32,
}

/// A ranked top-N holder snapshot for one creator at one ledger (issue #924).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LeaderboardSnapshot {
    /// Creator whose key balances were ranked.
    pub creator: Address,
    /// Ledger sequence the snapshot was taken at; also its storage key.
    pub ledger: u32,
    /// Leaderboard size `N` that was in effect when the snapshot was taken.
    pub top_n: u32,
    /// Candidate wallets holding at least one key at snapshot time.
    pub total_candidates: u32,
    /// Ranked holders, largest balance first, truncated to `top_n`.
    pub entries: Vec<LeaderboardEntry>,
}

/// Protocol-wide leaderboard configuration (issue #924).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct LeaderboardConfig {
    /// Number of holders recorded per snapshot.
    pub top_n: u32,
    /// Age in ledgers after which a snapshot is pruned
    /// (`0` disables age-based pruning).
    pub retention_ledgers: u32,
}

/// Time-locked key allocation for creator self-vesting.
///
/// When a creator registers, they may optionally lock a portion of keys
/// that cannot be claimed until a specified ledger height is reached.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct LockedAllocation {
    pub amount: u32,
    pub unlock_ledger: u32,
    pub claimed: bool,
}

/// A single locked staking position held by a holder.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct StakePosition {
    /// Sequential id scoped to the `(creator, holder)` pair.
    pub stake_id: u32,
    /// Number of keys locked in this position.
    pub amount: u32,
    /// Ledger sequence at which the position matures and can be claimed.
    pub unlock_ledger: u32,
    /// Original lock length, including any extensions.
    pub lock_ledgers: u32,
    /// Multiplier fixed for this position in basis points.
    pub multiplier_bps: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct StakingMultiplierTier {
    pub min_lock_ledgers: u32,
    pub multiplier_bps: u32,
}

/// Per-creator staking rewards accounting.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct StakingRewardsState {
    /// Accumulated reward pool, funded from a share of protocol trade fees.
    pub pool: i128,
    /// Total keys currently staked for the creator across all holders.
    pub total_staked: u32,
    /// Sum of amount * multiplier_bps for active locked positions.
    pub total_weight: i128,
}

/// Result of [`CreatorKeysContract::early_unstake`].
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct StakeExit {
    /// Id of the closed position.
    pub stake_id: u32,
    /// Keys released back to the holder's liquid balance.
    pub amount: u32,
    /// Pro-rata reward entitlement removed from the pool.
    pub forgone_reward: i128,
    /// Penalty retained in the pool (added back after the forgone reward is removed).
    pub penalty: i128,
}

/// Result of [`CreatorKeysContract::claim_stake_reward`].
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct StakeRewardClaim {
    /// Id of the closed position.
    pub stake_id: u32,
    /// Keys released back to the holder's liquid balance.
    pub amount: u32,
    /// Reward paid out to the staker from the pool.
    pub reward: i128,
}

/// Optional immutable collaborator split configured at creator registration.
///
/// `share_bps` is the co-creator's share of the creator fee, not of the full
/// trade price. It must be in the inclusive range `1..=9999`.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct CoCreatorConfig {
    pub address: Address,
    pub share_bps: u32,
}

/// Metadata for a completed holder snapshot (issue #778).
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct HolderSnapshotMeta {
    pub snapshot_ledger: u32,
    pub total_holders: u32,
}

/// Required creator identity fields for registration.
///
/// Grouping these fields keeps the public contract entrypoint under Clippy's
/// argument-count threshold without changing validation or storage behavior for
/// any registration option.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RegisterCreatorParams {
    pub creator: Address,
    pub handle: String,
}

/// Parameters for [`CreatorKeysContract::create_event`] (issue #1257).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EventParams {
    /// Key's creator, who may create and close the event.
    pub creator: Address,
    /// Key the event is attached to.
    pub key_id: Address,
    /// Sequential event id, scoped to the key.
    pub event_id: u32,
    /// Minimum available key balance a holder must hold to redeem.
    pub min_balance: u32,
    /// Maximum total redemptions allowed for the event.
    pub max_redemptions: u32,
    /// First ledger (inclusive) at which redemptions are accepted.
    pub start_ledger: u32,
    /// Last ledger (inclusive) at which redemptions are accepted.
    pub end_ledger: u32,
    /// When true, redeemed keys are locked until `end_ledger`.
    pub lock_on_redeem: bool,
}

/// Vesting schedule for linear key release over a fixed period.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct VestingSchedule {
    pub beneficiary: Address,
    pub total_keys: u32,
    pub start_ledger: u32,
    pub vesting_period_ledgers: u32,
    pub claimed_keys: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct OracleSetConfig {
    pub feeds: Vec<Address>,
    pub min_sources: u32,
    pub max_deviation_bps: u32,
    pub max_age_ledgers: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct OracleReport {
    pub feed: Address,
    pub value: i128,
    pub age_ledgers: u32,
    pub used: bool,
}

/// Optional whitelist window configured at creator registration.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct WhitelistConfig {
    pub addresses: Vec<Address>,
    pub window_ledgers: u32,
}

/// Read-only status for a creator's whitelist window.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct WhitelistStatus {
    pub active: bool,
    pub expires_at_ledger: u32,
    pub remaining_ledgers: u32,
}

/// Creator royalty configuration for buy and sell fees.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RoyaltyConfig {
    pub buy_fee_bps: u32,
    pub sell_fee_bps: u32,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct CreatorProfile {
    pub creator: Address,
    pub handle: String,
    pub supply: u32,
    pub holder_count: u32,
    pub fee_recipient: Address,
    /// Ledger sequence number captured at registration time via `env.ledger().sequence()`.
    ///
    /// Stored as the last field so existing serialised profiles written before this
    /// field was added deserialise correctly â€” the Soroban persistent storage layer
    /// reads structs by field index, so appending is the only safe extension pattern.
    pub registered_at: u32,
}

/// Optional creator metadata stored separately from the legacy `CreatorProfile` record.
///
/// The storage key and type are explicitly versioned so future additions can coexist
/// with this schema without changing the registered-profile layout or its read ABI.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CreatorMetadataV1 {
    pub display_name: String,
    pub bio: String,
    pub avatar_url: String,
    pub social_links: Vec<String>,
    pub website_url: String,
}

/// Stable metadata view. `schema_version == 0` means no sidecar record exists and
/// every optional field is returned as an empty value; version `1` is the V1 sidecar.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct CreatorMetadataView {
    pub schema_version: u32,
    pub display_name: String,
    pub bio: String,
    pub avatar_url: String,
    pub social_links: Vec<String>,
    pub website_url: String,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct ClaimResult {
    pub creator: Address,
    pub amount_claimed: i128,
}

/// Metadata associated with a creator key. Name and symbol are immutable after
/// initialization; description and image CID can be changed by the creator.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyMetadata {
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub image_cid: String,
}

/// Supported categories for creator announcements to key holders.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum AnnouncementCategory {
    Update = 0,
    Milestone = 1,
    Warning = 2,
    Event = 3,
}

/// On-chain announcement metadata. Full content is stored off-chain at `content_hash`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct Announcement {
    /// Sequential identifier within this creator's announcement history.
    pub announcement_id: u32,
    /// Creator key this announcement belongs to.
    pub key_id: Address,
    /// Short announcement headline.
    pub title: String,
    /// IPFS content identifier for the complete announcement content.
    pub content_hash: String,
    /// Announcement category.
    pub category: AnnouncementCategory,
    /// Ledger timestamp at which the announcement was posted.
    pub posted_at: u64,
}

/// One recipient of a creator key airdrop: the wallet to credit and how many
/// keys it receives.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AirdropEntry {
    pub address: Address,
    pub amount: u32,
}

/// Result of a successful [`CreatorKeysContract::airdrop_keys`] call.
///
/// `total_cost` is the full amount charged to the creator: the bonding curve
/// cost for every minted key plus the protocol fee on that cost.
/// `skipped_count` is the number of recipients skipped due to per-wallet cap.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct AirdropSummary {
    pub total_keys: u32,
    pub total_cost: i128,
    pub recipient_count: u32,
    pub skipped_count: u32,
}

/// Persistent storage record written by `deprecate_key` (#973).
///
/// Stored at `DataKey::DeprecationInfo(creator)` in addition to the existing
/// `DataKey::DeprecatedKey` marker used by the escrow-buyback path (#834).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeprecationInfo {
    /// Human-readable reason supplied by the creator (max 256 bytes).
    pub reason: String,
    /// Optional address of the successor key the creator recommends holders
    /// migrate to. `None` means no successor has been designated.
    pub successor_key_id: Option<Address>,
    /// Ledger sequence at which `deprecate_key` was called.
    pub deprecated_at_ledger: u32,
}

/// Return type for `get_deprecation_status` (#973).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeprecationStatus {
    /// `true` if the key has been deprecated.
    pub is_deprecated: bool,
    /// Human-readable reason (empty string when `is_deprecated` is `false`).
    pub reason: String,
    /// Optional successor key address; `None` when not deprecated or not set.
    pub successor_key_id: Option<Address>,
    /// Ledger sequence of deprecation; `0` when not deprecated.
    pub deprecated_at_ledger: u32,
    /// Guaranteed floor price for the migration window, or zero for legacy deprecations.
    pub floor_price: i128,
    /// Unix timestamp when the migration window closes, or zero when absent.
    pub window_expiry: u64,
    /// Whether the key's deprecation has been finalized permanently.
    pub finalized: bool,
}

/// Return value for `execute_deprecation`.
///
/// Captures the outcome of an unwind so callers and indexers see the exact
/// totals without a follow-up read.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct DeprecationExecution {
    /// Key that was retired.
    pub key_id: Address,
    /// Total number of key positions (across all holders) unwound.
    pub total_positions_unwound: u32,
    /// Total XLM distributed to holders during the unwind.
    pub amount_distributed: i128,
    /// Per-key price used for the unwind (last traded price).
    pub unwind_price: i128,
    /// Ledger sequence at which the unwind executed.
    pub ledger: u32,
}

/// Return value for `execute_retirement` (Issue #1111).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct RetirementExecution {
    /// Key that was retired.
    pub key_id: Address,
    /// Total supply bought back across all holders.
    pub total_supply_bought_back: u32,
    /// Total XLM paid out to holders.
    pub total_amount_paid: i128,
    /// Per-key buyback price.
    pub buyback_price: i128,
    /// Ledger sequence at execution.
    pub ledger: u32,
}

/// Parameters accepted by `update_config` for validating and applying
/// protocol configuration changes in a single call.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct ConfigUpdateParams {
    /// New creator fee basis points (0..=10000). Must sum with `protocol_bps` to â‰¤ 10000.
    pub creator_bps: u32,
    /// New protocol fee basis points (0..=10000). Must sum with `creator_bps` to â‰¤ 10000.
    pub protocol_bps: u32,
    /// New bonding curve slope (â‰¥ 0).
    pub curve_slope: i128,
}

/// Identifies which on-chain action produced a reputation change.
///
/// Append-only: new variants must be added at the end so the serialized
/// discriminant stays stable for indexers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub enum ReputationReason {
    /// A key was launched successfully.
    KeyLaunch = 0,
    /// A configured supply milestone was crossed upward.
    Milestone = 1,
    /// The creator participated in a governance vote.
    GovernanceParticipation = 2,
    /// A trade executed against the creator's key.
    Trade = 3,
    /// The creator deprecated their own key.
    KeyDeprecation = 4,
    /// A governance violation was recorded against the creator.
    GovernanceViolation = 5,
}

/// Per-reason contribution breakdown backing a creator's reputation score.
///
/// Each points field accumulates the signed points contributed by that reason
/// since registration, and each count field records how many times that reason
/// fired. `score` is the floor-bounded sum of every points field, so the
/// breakdown always reconciles with the headline score.
///
/// Fields are append-only â€” do not reorder.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[contracttype]
pub struct ReputationBreakdown {
    /// Points from successful key launches.
    pub key_launch_points: i128,
    /// Points from supply milestones crossed.
    pub milestone_points: i128,
    /// Points from governance participation.
    pub governance_points: i128,
    /// Points from trading activity.
    pub trade_points: i128,
    /// Penalty points from key deprecation (negative).
    pub deprecation_penalty: i128,
    /// Penalty points from governance violations (negative).
    pub violation_penalty: i128,
    /// Number of key launches credited.
    pub key_launches: u32,
    /// Number of milestones credited.
    pub milestones_reached: u32,
    /// Number of governance votes participated in.
    pub governance_participations: u32,
    /// Number of trades credited.
    pub trades: u32,
    /// Number of governance violations recorded.
    pub governance_violations: u32,
    /// Number of times the score changed.
    pub update_count: u32,
    /// Ledger of the most recent score change.
    pub last_updated_ledger: u32,
}

/// Protocol-wide poll quorum-escalation configuration.
///
/// `threshold_bps` is measured against the proposal's own quorum requirement,
/// so a creator-configured `quorum_bps` and this value compose cleanly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EscalationConfig {
    /// Fraction of the quorum requirement that must already be met to qualify
    /// for an extension, in basis points.
    pub threshold_bps: u32,
    /// Ledgers added to the proposal deadline per extension.
    pub extension_ledgers: u32,
    /// Maximum number of extensions a single proposal may consume.
    pub max_extensions: u32,
}

/// Aggregated rating summary for a creator key.
///
/// `total_score` is the sum of all individual scores, `count` is the number of
/// unique raters, and `average_score_scaled` is `(total_score * 100) / count`
/// (e.g. 450 == 4.50 stars).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyRatingAggregate {
    pub total_score: u64,
    pub count: u32,
    /// Running average Ã— 100 (e.g. 450 == 4.50 stars).
    pub average_score_scaled: u32,
}

/// A single entry inside a key bundle (key ID + quantity).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct BundleEntry {
    pub key_id: Address,
    pub quantity: u32,
}

/// A creator-defined bundle of multiple keys sold at a discounted combined price.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct KeyBundle {
    pub bundle_id: u64,
    pub creator: Address,
    pub entries: Vec<BundleEntry>,
    /// Discounted total price in stroops; must be â‰¥ `min_price_floor`.
    pub discounted_price: i128,
    /// Ledger at which the bundle expires (inclusive).
    pub expires_at_ledger: u32,
}

/// On-chain configuration for a redeemable event pass (issue #1257).
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct EventConfig {
    /// Key's creator, who may create and close the event.
    pub creator: Address,
    /// Key the event is attached to (identical to `creator` in practice).
    pub key_id: Address,
    /// Sequential event id, scoped to the key.
    pub event_id: u32,
    /// Minimum available key balance a holder must hold to redeem.
    pub min_balance: u32,
    /// Maximum total redemptions allowed for the event.
    pub max_redemptions: u32,
    /// First ledger (inclusive) at which redemptions are accepted.
    pub start_ledger: u32,
    /// Last ledger (inclusive) at which redemptions are accepted.
    pub end_ledger: u32,
    /// When true, redeemed keys are locked until `end_ledger`.
    pub lock_on_redeem: bool,
    /// Set to `true` by `close_event` to stop further redemptions early.
    pub closed: bool,
    /// Ledger at which the event was created.
    pub created_at_ledger: u32,
}

/// A minted stake receipt NFT record.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct StakeNftRecord {
    pub token_id: u64,
    pub creator: Address,
    pub stake_id: u32,
    pub owner: Address,
    pub amount: u32,
    pub unlock_ledger: u32,
}

/// A token-level allowance created by the SEP-41 `approve` entrypoint.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TokenAllowance {
    pub amount: i128,
    pub expiration_ledger: u32,
}

/// One key's target share of vault value.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct TargetWeight {
    pub key: Address,
    pub weight_bps: u32,
}

/// One key's current holding in the vault.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VaultAllocation {
    pub key: Address,
    pub units: i128,
    pub value: i128,
}

/// Per-key divergence between current and target value.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VaultDrift {
    pub key: Address,
    pub weight_bps: u32,
    pub target_value: i128,
    pub current_value: i128,
    pub drift_bps: i128,
}

/// Result of a successful rebalance call.
#[derive(Clone, Debug, Eq, PartialEq)]
#[contracttype]
pub struct VaultRebalanceSummary {
    pub creator: Address,
    pub trades: Vec<events::RebalanceTrade>,
    pub allocations: Vec<VaultAllocation>,
    pub total_value: i128,
    pub max_slippage_bps: u32,
}

