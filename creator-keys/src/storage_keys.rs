//! storage_keys items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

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

/// Canonical storage key schema for persistent protocol state.
///
/// For quote-related key usage and invariants, see
/// [`docs/quote-storage-keys.md`](../../docs/quote-storage-keys.md).
#[derive(Clone, Debug, PartialEq)]
#[contracttype(export = false)]
pub enum DataKey {
    Creator(Address),
    FeeConfig,
    KeyPrice,
    KeyBalance(Address, Address),
    /// Legacy append-only vector of wallets that have held a creator's keys.
    /// Kept only to migrate pre-upgrade registries into indexed entries (#1479).
    HolderRegistry(Address),
    /// Total number of wallets recorded in a creator's indexed holder registry (#1479).
    HolderRegistryCount(Address),
    /// Indexed holder registry entry: `(creator, index) -> Address` (#1479).
    HolderRegistryEntry(Address, u32),
    /// O(1) membership index for the holder registry: `(creator, holder) -> index` (#1479).
    HolderRegistrySeen(Address, Address),
    /// Cursor tracking how many entries of a legacy `HolderRegistry` vector have
    /// already been migrated into indexed storage (#1479).
    HolderRegistryMigrationCursor(Address),
    TreasuryAddress,
    AdminAddress,
    CircuitBreakerAddress,
    ProtocolFeeRecipient,
    ProtocolFeeRecipientBalance,
    CreatorFeeBalance(Address),
    ProtocolStateVersion,
    Paused,
    /// Contract upgrade version counter (#884).
    ContractVersion,
    /// Ascending supply thresholds that emit `MilestoneCrossed` events (#887).
    SupplyMilestones,
    DividendPerKeyAccumulated(Address),
    HolderDividendCheckpoint(Address, Address),
    HolderDividendPending(Address, Address),
    /// (creator, holder) -> unclaimed claim-based dividend balance (issue #857).
    UnclaimedDividend(Address, Address),
    LockedAllocation(Address),
    MaxSupply(Address),
    CurveSlope,
    CurvePreset(Address),
    /// Per-key subscription tier configuration, keyed by `(key_id, tier_id)`.
    SubscriptionTier(Address, u32),
    /// Active tier subscription record, keyed by `(key_id, wallet, tier_id)`.
    TierSubscription(Address, Address, u32),
    /// Per-creator royalty configuration (buy/sell fee bps) (PR #795).
    RoyaltyConfig(Address),
    /// Per-creator bonding curve exponent override (PR #795).
    CurveExponent(Address),
    TreasuryBalance,
    CoCreator(Address),
    CoCreatorFeeBalance(Address, Address),
    Whitelist(Address),
    StakedBalance(Address, Address), // (creator, holder) -> staked amount
    MaxKeysPerWallet(Address),
    ReferralFeeBps,
    DiscountTiers,
    CreatorVolume(Address),
    CreatorMetadataV1(Address),
    ApprovedCallers,
    PriceHistory(Address),
    /// Absolute live-until ledger the contract last set for the creator key
    /// via `extend_ttl`. Tracks the TTL extension state so the contract can
    /// decide whether to emit the TTL-extension event without a TTL read
    /// (the Soroban SDK does not expose TTL reads to contract code).
    CreatorTtlLiveUntil(Address),
    /// Wallet addresses the protocol admin has barred from buying, selling,
    /// or registering as a creator.
    Blacklisted(Address),
    /// Archive retention policy configuration.
    RetentionPolicy,
    /// Protocol-wide ledger sequence at (and after) which buys are rejected.
    /// Absent means no deadline is configured and buys are never time-gated.
    GlobalDeadlineLedger,
    MultisigAdmins(Address),
    PauseProposal(Address, Address),
    PauseState(Address),
    VestingSchedule(Address, Address),
    VestingClaimed(Address, Address),
    TimelockProposal(u32),
    TimelockNextId,
    VoteSnapshot(Address, u32, Address),
    CircuitBreakerThreshold,
    ReferralEarnings(Address),
    WhitelistMap(Address, Address),
    WhitelistMode(Address),
    /// Pre-launch auction configuration for a creator's keys.
    AuctionConfig(Address),
    /// (creator, snapshot_id) -> `HolderSnapshotMeta` (issue #778).
    HolderSnapshotMeta(Address, u32),
    /// (creator, snapshot_id, holder) -> balance at snapshot time (issue #778).
    HolderSnapshotBalance(Address, u32, Address),
    /// (creator, snapshot_id, holder) -> staked balance at snapshot time.
    HolderSnapshotStakedBalance(Address, u32, Address),
    /// (creator, snapshot_id) -> holder list captured by the snapshot.
    HolderSnapshotHolders(Address, u32),
    /// (creator) -> on-chain identity metadata set via `initialise_key` (issue #779).
    KeyMetadata(Address),
    /// (creator, holder) -> ledger of the holder's most recent buy (issue #781).
    LastBuyLedger(Address, Address),
    /// (creator, holder) -> timestamp of the holder's most recent buy, used by
    /// the anti-flash-trade sell lockup window (#784).
    LastBuyTimestamp(Address, Address),
    /// Lockup duration in seconds for sell lockup enforcement.
    LockupDurationSecs,
    /// Protocol-wide flash-loan guard window in ledgers.
    FlashLoanGuardLedgers,
    QuorumBps(Address),
    /// Per-creator holder cap in basis points (max % of supply one wallet may hold).
    HolderCapBps(Address),
    /// Protocol fee basis points.
    ProtocolFeeBps,
    /// Monotonic counter for protocol trade fee collection events.
    NextTradeId,
    /// Protocol-wide emergency trading halt flag (#784). When `true`, every
    /// buy and sell is rejected regardless of per-key pause state.
    GlobalTradingPaused,
    GlobalPauseAdmins,
    GlobalPauseVote(Address),
    GlobalResumeVote(Address),
    SelfFrozenBalance(Address, Address),
    /// Per-creator staking position. Keyed `(creator, holder, stake_id)`.
    StakePosition(Address, Address, u32),
    /// Per-creator staking rewards pool and cross-holder staked-key total.
    StakingRewardsPool(Address),
    StakingMultiplierTiers,
    /// Ledger sequence when the first key was bought for a creator.
    CreatedAtLedger(Address),
    /// Custom launch penalty basis points for a creator (0 = use default).
    LaunchPenaltyBps(Address),
    /// Per-(creator, holder) stake unlock ledger sequence.
    StakeUnlockLedger(Address, Address),
    /// Total keys currently staked for a creator across all holders.
    TotalStaked(Address),
    /// Per-creator buy cooldown in ledgers. A value of `0` (or absent) means
    /// no cooldown is configured. Set via `set_buy_cooldown`.
    BuyCooldown(Address),
    /// Marks a creator key as deprecated. Value is the fixed `buyback_price_per_key` (i128).
    DeprecatedKey(Address),
    /// Escrow balance held on behalf of a deprecated key's creator.
    /// Funds are paid out to redeeming holders and any remainder is returned on full redemption.
    DeprecationEscrow(Address),
    /// Rich deprecation metadata written by `deprecate_key` (#973).
    /// Value is a `DeprecationInfo` struct holding reason, optional successor, and timestamp.
    DeprecationInfo(Address),
    /// Configured early exit penalty bps for key.
    EarlyExitPenaltyBps(Address),
    /// Maximum buy quantity per transaction for a creator.
    MaxBuyQuantity(Address),
    /// Admin-defined upper bound for a creator's per-wallet holding cap.
    MaxHoldingBound,
    /// Registered referrer for a referee wallet.
    Referrer(Address),
    /// Set once a referee's first referred trade has paid its referral reward.
    ReferralSettled(Address),
    /// Owner-set freeze flag on a `(key_id, wallet)` position.
    PositionFrozen(Address, Address),
    /// `true` when a key was registered via `register_key` in auction mode.
    AuctionPending(Address),
    /// Age in ledgers after which price snapshots are pruned (`0` = no age limit).
    PriceRetentionLedgers,
    /// Address authorised to publish oracle prices.
    OracleAddress,
    /// Latest oracle price and the timestamp it was published at.
    OraclePrice,
    /// Age in seconds after which the oracle price is flagged stale.
    OracleStalenessSecs,
    /// Timelocked admin action keyed by action id.
    ActionProposal(u32),
    /// Next sequential timelocked action id.
    ActionNextId,
    /// Configured timelock delay in seconds for new actions.
    TimelockDelaySecs,
    /// WASM hash staged for the next timelocked upgrade by `propose_upgrade`.
    PendingUpgradeWasm,
    /// WASM hash applied by the most recent timelocked upgrade. Retained so the
    /// previous logic build stays reachable: an incident is reversed by
    /// proposing a fresh upgrade back to it, never by an ad-hoc setter.
    LastAppliedWasm,
    /// WASM hash that was in effect immediately before `LastAppliedWasm`.
    PreviousWasm,
    /// `(admin, action_id)` -> multi-sig approval vote for a timelocked upgrade.
    UpgradeApprovalVote(Address, u32),
    /// Address of the authorised governance contract that may call `take_snapshot`.
    GovernanceAddress,
    /// Snapshot retention window in ledgers; snapshots older than this are pruned.
    /// `0` means no age-based pruning (the default).
    SnapshotRetentionLedgers,
    /// (creator) -> next sequential snapshot id used to track the oldest snapshot for pruning.
    NextSnapshotId(Address),
    /// (creator) -> oldest snapshot id still present (used for pruning).
    OldestSnapshotId(Address),
    /// (creator, holder) -> keys the holder has deposited in the staking vault.
    VaultShares(Address, Address),
    /// creator -> total keys deposited in the staking vault.
    VaultTotalShares(Address),
    /// creator -> vault reward accumulator per share (scaled).
    VaultRewardAcc(Address),
    /// (creator, holder) -> vault reward accumulator at the last settlement.
    VaultRewardCheckpoint(Address, Address),
    /// (creator, holder) -> settled but unclaimed vault rewards.
    VaultRewardPending(Address, Address),
    /// (creator, delegator) -> delegate wallet for governance.
    Delegate(Address, Address),
    /// Address of the authorised fee router that may call `topup_reward_pool`.
    FeeRouter,
    /// Global staker reward pool balance (in stroops).
    RewardPoolBalance,
    /// Per-creator bid-ask spread in basis points.
    SpreadBps(Address),
    /// Per-creator cumulative trade count (buy + sell).
    TradeCount(Address),
    /// Per-creator count of unique wallets that have ever traded.
    UniqueTraderCount(Address),
    /// Per-creator per-wallet flag: true if this wallet has ever traded.
    HasTraded(Address, Address),
    // ── Hardened governance v2 (additive; v1 keys above are unchanged) ──
    /// Canonical v2 governance action record keyed by its 32-byte hash.
    GovActionRecord(BytesN<32>),
    /// Per-proposer monotonic nonce used to derive collision-free action ids.
    GovActionNonce(Address),
    /// `(target, selector)` allowlist rule; stored value is `bool` (allowed).
    GovPolicyRule(Address, BytesN<4>),
    /// `true` once the first policy update has been executed (enforcement on).
    GovPolicyEnabled,
    /// The single policy update currently awaiting its timelock delay.
    GovPolicyUpdate,
    /// Versioned multisig configuration for v2 governance actions.
    GovMultisigConfig,
    /// `(action_hash, approver)` -> versioned approval snapshot.
    GovMultisigApproval(BytesN<32>, Address),
    /// LP contract address for liquidity pool routing.
    LpContractAddress,
    /// LP allocation percentage in basis points for liquidity pool routing.
    LpAllocationBps,
    /// (creator) -> accumulated reputation score (`i128`, floored at zero).
    ReputationScore(Address),
    /// (creator) -> per-reason contribution breakdown backing the reputation score.
    ReputationBreakdown(Address),
    /// (owner, spender, key_id) -> approved transfer allowance in whole keys (`u32`).
    KeyAllowance(Address, Address, Address),
    /// (creator) -> per-key sell tax in basis points.
    SellTaxBps(Address),
    /// Protocol-wide buyback pool balance in stroops (`i128`).
    BuybackPoolBalance,
    /// Address credited with the buyback pool balance.
    BuybackPoolAddress,
    /// Protocol-wide poll quorum-escalation configuration.
    EscalationConfig,
    /// Per-creator trade cooldown duration in seconds (issue #974).
    /// A value of `0` (or absent) means no cooldown is configured.
    /// Set via `set_cooldown`. Applies to both buy and sell.
    CooldownDuration(Address),
    /// (creator, wallet) -> Unix timestamp of the wallet's most recent trade
    /// (buy or sell) for this creator (issue #974).
    LastTradeTimestamp(Address, Address),
    // --- Staking and stake-receipt NFT ---
    /// (creator, owner) -> total keys staked -> `u32`.
    StakedKeys(Address, Address),
    /// token id -> backing stake position -> `u64`-keyed receipt record.
    StakeNft(u64),
    /// (creator, stake_id, owner) -> token id -> `u64`.
    StakeNftId(Address, u32, Address),
    /// Next token id for a stake receipt mint -> `u64`.
    NextStakeNftId,
    /// Total minted stake receipts in existence -> `i128`.
    StakeNftTotalSupply,
    /// (creator, owner) -> stake receipt balance -> `u32`.
    StakeNftHolderCount(Address),
    /// (owner, spender) -> SEP-41 allowance record.
    StakeNftAllowance(Address, Address),
    /// (burner, token id) -> burn marker -> `bool`.
    StakeNftBurned(Address, u64),
    // --- Vault rebalancing ---
    /// creator -> normalized target weights.
    VaultTargetWeights(Address),
    /// creator -> current vault allocations.
    VaultAllocations(Address),
    /// (creator, key) -> latest reference price -> `i128`.
    VaultKeyPrice(Address, Address),
    /// creator -> rebalance drift tolerance in bps -> `u32`.
    VaultToleranceBps(Address),
    // --- Dynamic fee tiers ---
    /// Protocol-wide dynamic fee tier table.
    FeeTiers,
    /// Rolling volume buckets, oldest first.
    FeeVolumeBuckets,
    /// Index of the active tier in `FeeTiers`.
    ActiveFeeTierIndex,
    // --- Bonding curve reset ---
    /// (creator) -> per-creator curve slope override -> `i128`.
    CreatorCurveSlope(Address),
    /// (creator) -> number of completed curve resets -> `u32`.
    CurveResetCount(Address),
    /// (creator) -> minimum key balance a wallet must hold to subscribe for
    /// gated access (Issue #953). Absent means access gating is not configured
    /// for that creator and `subscribe` rejects.
    MinHoldForAccess(Address),
    /// (creator) -> permanent whitelist disabled marker (Issue #998).
    WhitelistPermanentlyDisabled(Address),
    /// (creator, beneficiary) -> cliff-vesting config (issue #916).
    VestingCliffConfig(Address, Address),
    /// Storage layout version, written once by `migrate` (Issue #1309).
    StorageVersion,
    /// Graduated bonding curve milestones for a creator.
    GraduatedCurve(Address),
    TrustedForwarder,
    ForwarderNonce(Address),
    /// Protocol-wide minimum investment amount in stroops required for a buy
    /// (issue #792). Absent means no minimum is configured.
    MinInvestmentAmount,
    /// (creator) -> `ArchiveManifest` recording archive/restoration state (#709).
    ArchiveManifest(Address),
    /// Per-key graduated supply milestone tiers with automatic fee reduction (#1076).
    KeyMilestones(Address),
    /// Investor lock-up expiry timestamp, keyed by `(wallet, key_id)`.
    InvestorLockup(Address, Address),
    /// Per-key trade size limits (`max_buy` / `max_sell`) set by the protocol
    /// admin via `set_trade_limit` (Issue #1100). A value of `0` for either
    /// field means no limit is configured for that direction.
    TradeLimit(Address),
    // --- TWAP ring-buffer oracle ---
    /// (creator) -> `Vec<TwapPriceSnapshot>` ring buffer of up to
    /// `TwapBufferSize` entries; entries are evicted oldest-first when full.
    TwapSnapshotBuffer(Address),
    /// (creator) -> index of the next write slot in the ring buffer (`u32`).
    TwapBufferHead(Address),
    /// Protocol-wide default ring-buffer capacity (`u32`; default 100).
    TwapBufferSize,
    /// (creator) -> `PriceCeilingConfig` storing ceiling price and cool-off duration in ledgers.
    PriceCeilingConfig(Address),
    /// (creator) -> `PriceCeilingStatus` tracking active cool-off state and end ledger.
    PriceCeilingStatus(Address),
    /// Marks a `transfer_and_call` receiver callback as active.
    KeyReceiverCallbackActive,
    /// Ledger at which the protocol was placed in a prolonged pause.
    PausedSince,
    /// Per-key reserve available to the emergency escape redemption flow.
    EscapeReserve(Address),
    /// (key) -> minimum bonding-curve price in stroops below which sells are blocked.
    PriceFloor(Address),
    /// Global multi-feed oracle configuration.
    OracleSet,
    /// Per-(feed, asset) latest published oracle sample.
    FeedPrice(Address, Address),
    /// (key_id, event_id) -> redeemable event pass configuration (issue #1257).
    EventConfig(Address, u32),
    /// (key_id, event_id, holder) -> whether the holder has redeemed the event (issue #1257).
    EventRedeemed(Address, u32, Address),
    /// (key_id, event_id) -> number of redemptions recorded (issue #1257).
    EventRedeemedCount(Address, u32),
    /// (key_id, holder) -> ledger until which redeemed keys are locked (issue #1257).
    EventLockUntil(Address, Address),
    /// (proposal_id) -> total conviction accumulator for a proposal (fixed-point).
    ConvictionAccumulator(u32),
    /// (proposal_id) -> ledger sequence of the last conviction update.
    ConvictionLastLedger(u32),
    /// (proposal_id, holder) -> stake held by a holder on a proposal.
    ProposalStake(u32, Address),
    /// (holder) -> total stake locked across all proposals.
    TotalProposalStake(Address),
    /// (proposal_id) -> requested amount for the proposal.
    ProposalRequestedAmount(u32),
    /// (proposal_id) -> `true` once the proposal has been executed.
    ProposalExecuted(u32),
    /// (proposal_id) -> `true` once the proposal has been created.
    ProposalExists(u32),
    /// Next sequential conviction proposal id.
    NextProposalId,
    /// Protocol-wide conviction decay factor (fixed-point).
    ConvictionDecayFactor,
}

/// Internal staking account keys that are not part of the public data-key ABI.
///
/// Used to keep [`DataKey`] within Soroban's 50-variant `#[contracttype]` cap;
/// `NextStakeId` is keyed per `(creator, holder)` pair.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum StakingKey {
    /// Next sequential stake id for a `(creator, holder)` pair -> `u32`.
    NextStakeId(Address, Address),
}

/// Storage keys for conviction voting (continuous proposal funding signals).
///
/// Kept separate from [`DataKey`] to stay within Soroban's 50-variant
/// `#[contracttype]` cap.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum ConvictionKey {
    /// (proposal_id) -> total conviction accumulator (fixed-point `i128`).
    Conviction(u32),
    /// (proposal_id) -> ledger sequence of the last conviction update (`u32`).
    LastLedger(u32),
    /// (proposal_id, holder) -> stake held by a holder on a proposal (`i128`).
    Stake(u32, Address),
    /// (holder) -> total stake locked across all proposals (`i128`).
    TotalStake(Address),
    /// (proposal_id) -> requested amount for the proposal (`i128`).
    RequestedAmount(u32),
    /// (proposal_id) -> `true` once the proposal has been executed (`bool`).
    Executed(u32),
    /// (proposal_id) -> `true` once the proposal has been created (`bool`).
    Exists(u32),
    /// Next sequential conviction proposal id (`u32`).
    NextProposalId,
    /// Protocol-wide conviction decay factor (fixed-point `i128`).
    DecayFactor,
}

/// Storage keys for key ratings, bundle offerings, performance bonds and atomic
/// swaps.
///
/// Kept separate from [`DataKey`] to stay within Soroban's 50-variant
/// `#[contracttype]` cap.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum FeatureKey {
    // --- Key ratings ---
    /// (creator) -> aggregate `KeyRatingAggregate` struct.
    KeyRatingAggregate(Address),
    /// (creator, rater) -> individual score submitted by `rater` -> `u32`.
    HolderKeyRating(Address, Address),
    // --- Bundle offerings ---
    /// (bundle_id) -> `KeyBundle` struct.
    KeyBundle(u64),
    /// Next sequential bundle id -> `u64`.
    NextBundleId,
    // --- Performance bonds ---
    /// (creator) -> locked performance bond amount in stroops -> `i128`.
    PerformanceBond(Address),
    /// Protocol-wide minimum performance bond amount configured by admin -> `i128`.
    MinPerformanceBond,
    // --- Secondary royalties, discounts, splits, and merges ---
    RoyaltyRate(Address),
    RoyaltyBalance(Address),
    SellerProceeds(Address, Address),
    DiscountTiers,
    WalletVolume(Address),
    ActiveDiscountWallet,
    NextSplitProposalId,
    SplitProposal(u32),
    PendingSplit(Address),
    SplitPriceDivisor(Address),
    NextMergeProposalId,
    MergeProposal(u32),
    MergeVote(u32, Address),
    MergeSnapshotWeight(u32, Address),
    /// Proposal-time liquid balance per source/target key and holder. Additive
    /// migration key used to reject execution against stale merge snapshots.
    MergeSnapshotBalance(u32, Address, Address),
    /// Proposal-time staked balance per source/target key and holder.
    MergeSnapshotStakedBalance(u32, Address, Address),
    /// Proposal-time lock state for position-based staking per holder/key.
    MergeSnapshotStakePositions(u32, Address, Address),
    /// Proposal-time aggregate reward accounting per key.
    MergeSnapshotRewardPool(u32, Address),
    /// Proposal-time simple-staking aggregate per key.
    MergeSnapshotTotalStaked(u32, Address),
    /// Proposal-time simple-staking unlock ledger per holder/key.
    MergeSnapshotStakeUnlock(u32, Address, Address),
    MergeHolders(u32),
    /// Configured XLM Stellar Asset Contract address.
    XlmTokenAddress,
    /// (creator) -> cumulative slashed bond amount in stroops.
    BondSlashed(Address),
    /// (creator) -> cumulative released bond amount in stroops.
    BondReleased(Address),
    /// (creator) -> immutable supply-triggered curve-slope milestone config.
    CurveSlopeMilestones(Address),
    /// (creator) -> pending curve parameter proposal id.
    PendingCurveUpdate(Address),
    /// Curve parameter proposal keyed by its global id.
    CurveUpdateProposal(u32),
    /// Next curve parameter proposal id.
    NextCurveUpdateId,
    /// (creator) -> active bonding-curve intercept and slope override.
    CreatorCurveParameters(Address),
    /// (key) -> migration-window expiry and guaranteed floor price.
    DeprecationWindow(Address),
    /// (key) -> permanent finalization marker.
    FinalizedDeprecation(Address),
    /// Append-only weighted rating submissions keyed by creator.
    WeightedRatings(Address),
    /// (creator, holder) -> last ledger epoch rated.
    WeightedRatingEpoch(Address, Address),
}

/// Storage keys for creator announcement records and their sequential index.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum AnnouncementKey {
    /// Creator -> number of announcements posted -> `u32`.
    Count(Address),
    /// (creator, announcement_id) -> `Announcement`.
    Record(Address, u32),
}

/// Storage keys for the notice-period deprecation flow.
///
/// Kept separate from [`DataKey`] to stay within Soroban's 50-variant
/// `#[contracttype]` cap.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum DeprecationKey {
    /// Creator -> `DeprecationProposal` for a key awaiting its unwind date.
    Proposal(Address),
}

/// Storage keys for the admin-funded key retirement flow (Issue #1111).
///
/// Kept separate from [`DataKey`] to stay within Soroban's 50-variant
/// `#[contracttype]` cap.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum RetirementKey {
    /// Creator -> `RetirementProposal` pending execution.
    Proposal(Address),
    /// Creator -> `i128` buyback pool balance funded by the admin.
    Pool(Address),
}

/// Storage keys for the cycle-based protocol revenue distribution (#877).
///
/// Kept separate from [`DataKey`] to stay within Soroban's 50-variant cap.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum RevenueKey {
    /// Admin-configured cycle length in ledgers -> `u32`.
    CycleLength,
    /// creator -> undistributed pool balance (`i128`).
    Pool(Address),
    /// creator -> number of cycles distributed so far (`u32`).
    CycleCount(Address),
    /// creator -> ledger sequence of the last distribution (`u32`).
    LastDistribution(Address),
    /// (creator, cycle) -> pool balance snapshotted for that cycle (`i128`).
    CyclePool(Address, u32),
    /// (creator, cycle, holder) -> allocated share (`i128`).
    CycleShare(Address, u32, Address),
    /// (creator, cycle, holder) -> `true` once the share has been claimed.
    CycleClaimed(Address, u32, Address),
}

/// Storage keys for creator-funded revenue sharing (issue #1135).
///
/// Kept separate from [`DataKey`] to follow the same convention as
/// [`RevenueKey`] and [`LeaderboardKey`] and avoid expanding [`DataKey`].
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum RevenueShareKey {
    /// Global auto-incrementing distribution ID counter -> `u32`.
    GlobalDistributionCount,
    /// Metadata for a specific distribution: `distribution_id` -> `RevenueDistributionMeta`.
    DistributionMeta(u32),
    /// Allocated share for a holder in a distribution: `(distribution_id, holder)` -> `i128`.
    SnapshotShare(u32, Address),
    /// Marker indicating whether a holder has claimed their share: `(distribution_id, holder)` -> `bool`.
    Claimed(u32, Address),
}

/// Storage keys for the per-creator holder leaderboard (issue #924).
///
/// Kept separate from [`DataKey`] to follow the same convention as
/// [`RevenueKey`] and [`StakingKey`]: new feature keys live in their own
/// `#[contracttype]` enum instead of growing the main key enum.
#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum LeaderboardKey {
    /// (creator, ledger) -> `LeaderboardSnapshot`.
    Snapshot(Address, u32),
    /// creator -> ascending `Vec<u32>` of recorded snapshot ledgers.
    ///
    /// Snapshots are keyed by ledger sequence, which is not an ordinal id, so
    /// the contract cannot walk ids to find what to prune. This index is the
    /// only way to enumerate which ledgers hold a snapshot for a creator.
    SnapshotIndex(Address),
    /// Protocol-wide leaderboard configuration -> `LeaderboardConfig`.
    Config,
}

