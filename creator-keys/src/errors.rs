//! errors items moved out of lib.rs (#1413). Move-only; names and signatures are unchanged.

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

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum CircuitBreakerRemoteError {
    AlreadyInitialized = 1,
    Unauthorized = 2,
    InvalidThreshold = 3,
    CircuitBreakerActive = 4,
    ArithmeticOverflow = 5,
}

#[contracterror(export = false)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyRegistered = 1,
    NotRegistered = 2,
    Overflow = 3,
    InsufficientPayment = 4,
    KeyPriceNotSet = 5,
    NotPositiveAmount = 6,
    FeeConfigNotSet = 7,
    InvalidFeeConfig = 8,
    InsufficientBalance = 9,
    SellUnderflow = 10,
    ProtocolFeeExceedsCap = 11,
    HandleTooShort = 12,
    HandleTooLong = 13,
    InvalidHandleCharacter = 14,
    ZeroAddress = 15,
    SlippageExceeded = 16,
    ProtocolPaused = 17,
    Unauthorized = 18,
    NoDividendClaimable = 19,
    ZeroDistributionAmount = 20,
    NoKeyHolders = 21,
    AllocationLocked = 22,
    AlreadyClaimed = 23,
    SupplyCapExceeded = 24,
    InsufficientSupply = 25,
    SelfTransfer = 26,
    ZeroTransferAmount = 27,
    InsufficientTreasuryBalance = 28,
    BatchClaimExceedsLimit = 29,
    InvalidCoCreatorShare = 30,
    WhitelistOnly = 31,
    WhitelistTooLarge = 32,
    AirdropRecipientLimitExceeded = 33,
    InvalidReferrer = 34,
    WalletCapExceeded = 35,
    CooldownActive = 36,
    WalletBlacklisted = 37,
    SchemaVersionTooOld = 38,
    SchemaVersionUnsupported = 39,
    DisplayNameEmpty = 40,
    DeadlinePassed = 41,
    CapAlreadySet = 42,
    MultisigAdminLimitExceeded = 43,
    AlreadyApproved = 44,
    ProposalNotFound = 45,
    VestingNotFound = 46,
    NotWhitelisted = 49,
    CircuitBreakerTriggered = 50,
    MaxHoldingExceeded = 51,
    LockupPeriodActive = 52,
    InvalidHolderCap = 53,
    GlobalTradingHalted = 54,
    FlashLoanDetected = 55,
    FreezeQuantityExceedsBalance = 56,
    SnapshotHolderLimitExceeded = 57,
    SnapshotAlreadyExists = 58,
    SplitTooHigh = 59,
    NameTooLong = 60,
    BioTooLong = 61,
    KeyAlreadyInitialised = 62,
    /// The key has been deprecated by its creator; new buys are no longer accepted.
    KeyDeprecated = 63,
    /// The creator did not provide enough XLM to cover the full buyback escrow
    /// (`circulating_supply * buyback_price_per_key`).
    InsufficientEscrow = 64,
    /// The requested buy quantity exceeds the per-transaction max set by the creator.
    QuantityExceedsLimit = 65,
    /// The max buy quantity value is above the allowed ceiling (10 000).
    LimitTooHigh = 66,
    /// The caller is not in the approved-caller allowlist for the price oracle.
    CallerNotApproved = 67,
    /// Emitted when a `batch_transfer_keys` call contains more than the allowed
    /// number of `(recipient, quantity)` pairs.
    BatchTransferSizeExceeded = 68,
    /// Emitted when a `batch_transfer_keys` call contains a recipient address
    /// that is the same as the sender (self-transfer inside a batch).
    InvalidRecipient = 69,
    /// Emitted when a `batch_sell` call contains fewer than 1 or more than 5 orders.
    BatchSizeExceeded = 70,
    /// The requested holder snapshot does not exist.
    SnapshotNotFound = 71,
    /// The sender's keys are frozen and cannot be transferred.
    FrozenPosition = 72,
    /// The requested buy cooldown exceeds `MAX_BUY_COOLDOWN_LEDGERS` at registration.
    InvalidCooldown = 73,
    /// `execute_action` was called before the timelock delay elapsed.
    TimelockNotElapsed = 74,
    /// The timelocked action was already executed or cancelled.
    ActionNotPending = 75,
    /// The timelock delay must be between 1 second and 30 days.
    InvalidTimelockDelay = 76,
    /// No oracle price has been published yet.
    OraclePriceNotSet = 77,
    /// Vault deposit or withdraw input vectors differ in length.
    InvalidVaultInput = 78,
    /// The configured spread exceeds the maximum allowed (`MAX_SPREAD_BPS`).
    SpreadExceedsMax = 79,
    /// The fee router address has not been configured.
    FeeRouterNotSet = 80,
    /// The spread basis-points value is invalid (reserved for future validation).
    InvalidSpreadConfig = 81,
    /// `redeem` was called on a key that has not been deprecated by its creator.
    KeyNotDeprecated = 82,
    /// A timed pause duration was invalid: `pause_with_expiry` requires
    /// `duration_ledgers` in the inclusive range `1..=17_280`.
    PauseTooLong = 83,
    /// The requested discount tier is outside the accepted range.
    DiscountTierLimitExceeded = 84,
    // --- Staking and stake-receipt NFT ---
    /// The requested lock period is zero or exceeds the protocol ceiling.
    InvalidLockPeriod = 85,
    /// No stake position exists for `(creator, owner, stake_id)`.
    StakePositionNotFound = 86,
    /// The stake position is still inside its lock window.
    StakeStillLocked = 87,
    /// No stake receipt NFT exists for the supplied token id.
    StakeNftNotFound = 88,
    /// The caller does not own the stake receipt NFT.
    StakeNftNotOwned = 89,
    /// The supplied token amount is zero.
    InvalidTokenAmount = 90,
    /// A stake receipt NFT cannot be transferred to its own owner.
    SelfStakeNftTransfer = 91,
    /// The spender is not authorised for the stake receipt NFT.
    SpenderNotAuthorized = 92,
    /// The spender's stake receipt allowance is too small.
    InsufficientAllowance = 93,
    // --- Vault rebalancing ---
    /// The creator has not configured vault target weights.
    VaultWeightsNotSet = 94,
    /// The supplied target weights are invalid (empty, or a zero-length set).
    InvalidTargetWeights = 95,
    /// The supplied target weights are not normalized to the permitted total.
    TargetWeightsNotNormalized = 96,
    // --- Timelocked contract upgrade ---
    /// A timelocked WASM upgrade was executed before enough members of the
    /// multi-sig admin set had approved it.
    UpgradeApprovalThresholdNotMet = 97,
    /// The payload of a `TimelockChangeType::Upgrade` action is not a 32-byte
    /// WASM hash.
    InvalidUpgradePayload = 98,
    /// A timelocked WASM upgrade was attempted while the protocol is frozen
    /// (either `pause` or the 2-of-N `global_pause` is active).
    ContractFrozen = 99,
    /// The supplied timelocked action is not of the change type the caller
    /// requires (for example approving a non-upgrade action).
    InvalidChangeType = 100,
    // --- Whitelist gate (Issue #998) ---
    /// The whitelist for this key is permanently disabled and cannot be re-enabled.
    WhitelistPermanentlyDisabled = 101,
    // --- Price impact circuit breaker (Issue #996) ---
    /// Price impact circuit breaker tripped.
    CircuitBreakerTripped = 102,
    // --- Storage migration (Issue #1309) ---
    /// `migrate` has already run for this storage layout version.
    AlreadyMigrated = 194,
    InvalidSignature = 103,
    NonceAlreadyUsed = 104,
    /// The requested holder cap is above the currently stored cap; the cap can
    /// only be tightened (reduced), never raised above the value set at launch.
    CapCannotIncrease = 105,
    /// The requested holder cap is below the minimum of 100 bps (1% of supply).
    CapTooLow = 106,
    // --- Price alerts (Issue #1030) ---
    /// The wallet already holds
    /// [`price_alerts::MAX_ACTIVE_ALERTS_PER_WALLET`] active price alerts.
    WalletAlertLimitReached = 107,
    /// The key already has [`price_alerts::MAX_ACTIVE_ALERTS_PER_KEY`] active
    /// price alerts.
    KeyAlertLimitReached = 108,
    /// No active price alert with the given id belongs to the wallet.
    AlertNotFound = 109,
    /// Smart contract protocol configuration is already initialized.
    AlreadyInitialized = 110,
    // --- Atomic bundle purchase (Issue #1057) ---
    /// A bundle contains more than [`bundle::MAX_BUNDLE_ITEMS`] items.
    BundleSizeExceeded = 111,
    /// A bundle item could not be filled in full (for example a supply or
    /// per-wallet cap stopped the purchase early), so the whole bundle reverts.
    BundleItemUnfilled = 112,
    /// A buy was attempted on a creator whose archived state is being restored (#709).
    StateRestoring = 113,
    /// The creator is not in the lifecycle state the archive operation requires (#709).
    InvalidLifecycleState = 114,
    /// The requested announcement page exceeds the supported maximum size.
    AnnouncementPageSizeExceeded = 115,
    /// An announcement index points to a record that is no longer available.
    AnnouncementRecordMissing = 116,
    /// The wallet's keys are still inside an investor lock-up window.
    LockupActive = 117,
    /// No investor lock-up exists for the supplied wallet and key.
    LockupNotFound = 118,
    // --- Key ownership handover (Issue #1098) ---
    /// No ownership-transfer proposal with that id exists (never existed, or it
    /// has already been executed or cancelled).
    TransferProposalNotFound = 119,
    /// The key already has a live ownership-transfer proposal; execute or cancel
    /// it before raising another one.
    TransferAlreadyPending = 120,
    /// The proposal was not accepted within the 48h acceptance window.
    TransferWindowExpired = 121,
    /// `execute_transfer` was called on a proposal the proposed new owner has
    /// not accepted (which is also what an expired, unaccepted proposal reports).
    TransferNotAccepted = 122,
    /// The proposed new owner already accepted this proposal.
    TransferAlreadyAccepted = 123,
    // --- Notice-period key deprecation ---
    /// No notice-period deprecation has been proposed for the supplied key.
    NoDeprecationProposed = 124,
    /// A notice-period deprecation has already been proposed for the supplied key.
    DeprecationAlreadyProposed = 125,
    /// `execute_deprecation` was called before the notice period elapsed.
    DeprecationNoticePeriodActive = 126,
    /// The notice period in days is invalid (zero or above the protocol ceiling).
    InvalidNoticePeriod = 127,
    /// The key's notice-period deprecation has already been executed.
    DeprecationAlreadyExecuted = 128,
    // --- Creator key vote delegation for proxy voting (Issue #1116) ---
    /// Attempted vote delegation to self.
    SelfDelegation = 129,
    /// Vote delegation already active for this key; revoke first to re-delegate.
    AlreadyDelegated = 130,
    /// No active vote delegation found for this key.
    NoDelegation = 131,
    /// Re-delegation not permitted (delegates cannot delegate; delegators cannot receive delegation).
    CannotReDelegate = 132,
    /// Wallet does not hold keys for this creator.
    NotAHolder = 133,
    // --- Key retirement with admin-funded holder buyback at floor price (Issue #1111) ---
    /// No retirement proposal has been made for the supplied key.
    NoRetirementProposed = 142,
    /// A retirement proposal already exists for the supplied key.
    RetirementAlreadyProposed = 143,
    /// `execute_retirement` was called before the 7-day notice window elapsed.
    RetirementWindowActive = 144,
    /// The retirement has already been executed.
    RetirementAlreadyExecuted = 145,
    /// The admin-funded buyback pool does not hold enough XLM to cover
    /// `total_supply * buyback_price`.
    RetirementPoolInsufficient = 146,
    /// `fund_buyback` was called with a zero or negative amount.
    InvalidFundAmount = 147,
    // --- Community polls (snapshot-weighted key-holder voting) ---
    /// No poll with the given id exists.
    PollNotFound = 134,
    /// The poll has already closed, or its voting window has elapsed.
    PollClosed = 135,
    /// The wallet has already voted on this poll.
    AlreadyVoted = 136,
    /// A poll option was invalid: the option list size is outside
    /// `[community_polls::MIN_POLL_OPTIONS, community_polls::MAX_POLL_OPTIONS]`,
    /// an option's text was empty, or a vote's `option_index` was out of range.
    InvalidPollOption = 137,
    /// The two sides of an atomic swap deviate in value by more than the
    /// caller's `max_parity_deviation_bps` tolerance.
    ParityDeviationExceeded = 138,
    // --- Key-level freeze / unfreeze (Issue #1174) ---
    /// The key is frozen, so the attempted buy, sell or transfer is rejected.
    KeyFrozen = 139,
    /// The key is already frozen; unfreeze it before freezing it again.
    KeyAlreadyFrozen = 140,
    /// The key is not frozen, so there is nothing to unfreeze.
    KeyNotFrozen = 141,
    /// Trading for the creator key is suspended by its circuit breaker.
    CircuitBreakerActive = 148,
    /// A passed governance proposal could not complete its bond action.
    BondExecutionFailed = 149,
    /// Trading is disabled until the creator escrows the required performance bond.
    PerformanceBondRequired = 150,
    /// An admin's bounded platform halt is active; query `get_platform_pause` for context.
    PlatformPaused = 151,
    RoyaltyTooHigh = 152,
    BatchTooLarge = 153,
    /// A buy would exceed the configured price ceiling; cool-off is active.
    CeilingReached = 154,
    // --- Social recovery (guardian-based recovery) ---
    /// A recovery is already pending for this owner.
    RecoveryAlreadyPending = 155,
    /// No recovery in progress for this owner.
    NoRecoveryPending = 156,
    /// Guardian threshold not met for recovery execution.
    RecoveryThresholdNotMet = 157,
    /// Invalid threshold or guardian count for recovery setup.
    InvalidThreshold = 158,
    /// No guardians set for the wallet.
    NoGuardians = 159,
    /// Emergency reserve escape is not enabled yet.
    EscapeNotEnabled = 160,
    /// A multi-buy was called without any legs.
    LegsEmpty = 161,
    /// A multi-buy contained more than ten legs.
    TooManyLegs = 162,
    /// The same creator appeared in more than one multi-buy leg.
    DuplicateCreator = 163,
    /// The buyer cannot cover the worst-case cost of a multi-buy.
    InsufficientFunds = 164,
    /// A sell was attempted at or below its configured price floor.
    PriceFloorBreached = 165,
    InvalidVestingSchedule = 189,
    VestedAirdropNotFound = 190,
    InvalidVestedAirdropProof = 191,
    VestedAirdropAlreadyClaimed = 192,
    VestedAirdropExhausted = 193,
    VestedPositionNotFound = 199,
    VestedPositionNotOwned = 195,
    NothingToRelease = 196,
    RevocationNotEnabled = 197,
    NothingToRevoke = 198,
    // --- New error variants for issues #1283-#1286 ---
    /// Badge required for this action (Issue #1286).
    BadgeRequired = 181,
    /// Oracle price is older than the configured max age and no fresh fallback exists.
    StalePrice = 182,
    /// Fresh primary and fallback prices differ by more than the allowed bps.
    PriceDeviation = 183,
    QuorumNotMet = 184,
    InvalidOracleSet = 185,
    InvalidBasket = 166,
    BasketNotFound = 167,
    RebalanceTimelock = 168,
    RebalanceLimitExceeded = 169,
    JointKeyNotFound = 170,
    NotJointOwner = 172,
    JointProposalNotFound = 173,
    ProposalActive = 174,
    ThresholdNotMet = 175,
    InvalidWeights = 186,
    NoticePeriodActive = 187,
    CyclicReferral = 188,
    /// Token transfer received less/more than expected, decimals are unsupported,
    /// or the token is not on the admin allowlist (Issue #1327).
    UnsupportedToken = 200,
    /// A source switch was requested inside the cooldown/hysteresis window.
    OracleTransitionBlocked = 201,
    /// An admin-configurable parameter is outside its hard bounds (#1406).
    /// The bounds are listed in `docs/PARAMETER_BOUNDS.md`.
    ParameterOutOfBounds = 202,
    /// A key symbol contains a character outside ASCII uppercase letters and digits (#1405).
    InvalidSymbolCharacter = 203,
    /// Optional creator metadata exceeded a configured byte or entry bound.
    InvalidCreatorMetadata = 204,
    // --- Conviction voting for continuous proposal funding signals ---
    /// No conviction-voting proposal exists for the supplied id.
    ConvictionProposalNotFound = 205,
    /// The conviction-voting proposal has already been executed.
    ConvictionProposalAlreadyExecuted = 206,
    /// The proposal's conviction has not yet crossed its threshold.
    ConvictionThresholdNotMet = 207,
    /// The holder attempted to stake more than their available key balance.
    ConvictionInsufficientBalance = 208,
    /// The holder attempted to withdraw more stake than they have staked.
    ConvictionInsufficientStake = 209,
    /// The requested stake or withdrawal amount was zero.
    ConvictionNotPositiveAmount = 210,
    /// The requested proposal amount is not positive.
    ConvictionInvalidRequestedAmount = 211,
    /// Arithmetic overflow while computing conviction or threshold.
    ConvictionOverflow = 212,
    /// The caller is not authorised to act on the conviction proposal.
    ConvictionUnauthorized = 213,
}

/// Errors raised by the redeemable event-pass key entrypoints
/// ([`CreatorKeysContract::create_event`], [`CreatorKeysContract::redeem_event`],
/// [`CreatorKeysContract::close_event`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum EventError {
    /// The event does not exist.
    EventNotFound = 1,
    /// The current ledger is outside `[start_ledger, end_ledger]`.
    EventNotActive = 2,
    /// `close_event` was called on an already closed event.
    EventClosed = 3,
    /// The holder's available balance is below `min_balance`.
    InsufficientBalance = 4,
    /// The event has reached `max_redemptions`.
    CapacityExceeded = 5,
    /// The holder has already redeemed this event.
    AlreadyRedeemed = 6,
    /// The caller is not the key's creator.
    Unauthorized = 7,
    /// Arithmetic overflow.
    Overflow = 8,
}

/// Errors raised by the conviction-voting entrypoints
/// ([`CreatorKeysContract::stake_on`], [`CreatorKeysContract::withdraw_stake`],
/// [`CreatorKeysContract::conviction_of`], [`CreatorKeysContract::threshold_for`]
/// and [`CreatorKeysContract::execute`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionError {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the staking entrypoints
/// ([`CreatorKeysContract::stake_keys_locked`], [`CreatorKeysContract::stake_extend`],
/// [`CreatorKeysContract::early_unstake`] and [`CreatorKeysContract::claim_stake_reward`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum StakingError {
    /// Arithmetic overflow.
    Overflow = 1,
    /// The requested amount (or lock period) was zero.
    NotPositiveAmount = 2,
    /// The holder's liquid (non-staked) balance is smaller than the staked amount.
    InsufficientBalance = 3,
    /// No staking position exists for the given `(creator, holder, stake_id)`.
    PositionNotFound = 4,
    /// The position is no longer locked, so `early_unstake` cannot be used.
    PositionNotLocked = 5,
    /// The position is still locked, so `claim_stake_reward` cannot be used yet.
    PositionLocked = 6,
    /// The creator is not registered.
    NotRegistered = 7,
    /// The contract is paused.
    ProtocolPaused = 8,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingError {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by co-creator and auction lifecycle entrypoints.
///
/// Kept separate from [`ContractError`] because that enum is already at the
/// Soroban 50-variant cap.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum FeatureError {
    /// The `caller` is not the `creator` owning the key.
    Unauthorized = 1,
    /// `remove_co_creator` was called but no co-creator is configured.
    NoCoCreatorSet = 2,
    /// The creator is not registered.
    NotRegistered = 3,
    /// An auction is already in progress (supply > 0) and cannot be configured or cancelled.
    AuctionAlreadyStarted = 4,
    /// A price or quantity was zero when a positive value was required.
    NotPositiveAmount = 5,
    /// The auction supply was outside the valid range (1..=10_000).
    InvalidAuctionConfig = 6,
    /// `cancel_auction` or `buy_key` (auction path) but no auction is configured.
    NoAuctionConfigured = 7,
    /// A one-time key configuration has already been stored.
    AlreadyConfigured = 8,
    /// Supply slope tiers are empty, too numerous, unsorted, or negative.
    InvalidCurveMilestones = 9,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrors {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the buy-cooldown entrypoints
/// ([`CreatorKeysContract::set_buy_cooldown`], [`CreatorKeysContract::buy_key`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CooldownError {
    /// The buyer's last purchase was too recent; the per-key cooldown period
    /// has not yet elapsed.
    CooldownActive = 1,
    /// The requested cooldown exceeds the maximum of 720 ledgers (~1 hour).
    CooldownTooLong = 2,
    /// The creator address is not registered.
    NotRegistered = 3,
    /// A trade (buy or sell) was blocked because the per-wallet trade cooldown
    /// window has not yet elapsed since the last trade. The number of seconds
    /// remaining is emitted in the accompanying `CooldownViolationEvent`.
    CooldownViolation = 4,
    /// The requested cooldown duration exceeds the allowed maximum of
    /// [`MAX_TRADE_COOLDOWN_SECS`].
    DurationTooLong = 5,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorSet {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the reputation-scoring entrypoints
/// ([`CreatorKeysContract::get_reputation`], [`CreatorKeysContract::apply_governance_violation`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ReputationError {
    /// Arithmetic overflow while accumulating a reputation delta.
    Overflow = 1,
    /// The creator address is not registered.
    NotRegistered = 2,
    /// The caller is not the protocol admin.
    Unauthorized = 3,
    /// The supplied violation penalty is not positive.
    NotPositiveAmount = 4,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorKind {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the allowance entrypoints
/// ([`CreatorKeysContract::approve`], [`CreatorKeysContract::transfer_from`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum AllowanceError {
    /// Arithmetic overflow while decrementing a balance or allowance.
    Overflow = 1,
    /// The requested transfer amount was zero.
    ZeroAmount = 2,
    /// The spender attempted to transfer to itself.
    SelfTransfer = 3,
    /// The owner's live (non-frozen) key balance is smaller than the amount.
    InsufficientBalance = 4,
    /// The spender's approved allowance is smaller than the amount.
    InsufficientAllowance = 5,
    /// The creator address is not registered.
    NotRegistered = 6,
    /// The contract is paused.
    ProtocolPaused = 7,
    /// The sender's keys are frozen and cannot be transferred.
    FrozenPosition = 8,
    /// The recipient would exceed the creator's per-wallet holding cap.
    HoldingCapExceeded = 9,
    /// The spender address was the zero address.
    ZeroAddress = 10,
    /// The sender is still inside the creator's post-buy cooldown window.
    CooldownActive = 11,
    /// The key is frozen, so the transfer is rejected.
    KeyFrozen = 12,
    /// A receiver callback is in progress, so a nested transfer is rejected.
    CallbackInProgress = 13,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorType {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the sell-tax entrypoints
/// ([`CreatorKeysContract::set_sell_tax_bps`], [`CreatorKeysContract::get_sell_tax_bps`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SellTaxError {
    /// The caller is not the creator owning the key.
    Unauthorized = 1,
    /// The creator address is not registered.
    NotRegistered = 2,
    /// The requested tax exceeds the protocol ceiling (`MAX_SELL_TAX_BPS`).
    TaxExceedsMax = 3,
    /// Arithmetic overflow while accruing the tax into the buyback pool.
    Overflow = 4,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorCategory {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the poll quorum-escalation entrypoints
/// ([`CreatorKeysContract::evaluate_poll_escalation`],
/// [`CreatorKeysContract::set_escalation_config`]).
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum EscalationError {
    /// The caller is not the protocol admin.
    Unauthorized = 1,
    /// The poll does not exist for the creator.
    PollNotFound = 2,
    /// The poll has already been closed.
    AlreadyClosed = 3,
    /// Arithmetic overflow while extending a deadline.
    Overflow = 4,
    /// The proposal is not close enough to its deadline to be evaluated.
    TooEarlyToEscalate = 5,
    /// Participation is not within the escalation threshold of quorum.
    BelowEscalationThreshold = 6,
    /// The proposal already consumed its maximum number of extensions.
    MaxExtensionsReached = 7,
    /// Quorum escalation is disabled because no config is set.
    EscalationDisabled = 8,
    /// The supplied escalation configuration is invalid.
    InvalidEscalationConfig = 9,
    /// The creator address is not registered.
    NotRegistered = 10,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorGroup {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by graduated bonding curve configuration entrypoints.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CurveConfigError {
    /// Milestones vector is empty or exceeds the maximum of 5.
    InvalidMilestoneCount = 1,
    /// Supply thresholds must be strictly ascending.
    ThresholdNotAscending = 2,
    /// Exponent must be in the range 1..=5.
    InvalidExponent = 3,
    /// The creator address is not registered.
    NotRegistered = 4,
    /// Arithmetic overflow occurred during curve calculation.
    Overflow = 5,
    /// The curve is already in use: keys have been sold, so the configuration
    /// can no longer change and would reprice existing holdings.
    CurveAlreadyActive = 6,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorClass {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by [`CreatorKeysContract::rate_key`].
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RatingError {
    /// The creator is not registered.
    NotRegistered = 1,
    /// The score is outside the accepted range (1â€“5).
    InvalidScore = 2,
    /// The rater holds zero keys for this creator.
    NotAHolder = 3,
    /// The wallet has already rated during the current settlement epoch.
    AlreadyRated = 4,
    /// No live key balance is held by the rater.
    InsufficientBalance = 5,
    /// The score must be between zero and one hundred.
    InvalidScoreRange = 6,
    /// A rating accumulator exceeded its representable range.
    Overflow = 7,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorFamily {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by bundle entrypoints.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BundleError {
    /// The creator is not registered.
    NotRegistered = 1,
    /// The discounted price is below the minimum price floor.
    BelowPriceFloor = 2,
    /// The bundle has expired.
    BundleExpired = 3,
    /// The bundle was not found.
    BundleNotFound = 4,
    /// The bundle entry list is empty.
    EmptyBundle = 5,
    /// The buyer has insufficient balance.
    InsufficientBalance = 6,
    /// Arithmetic overflow.
    Overflow = 7,
    /// The caller is not the bundle creator.
    Unauthorized = 8,
    /// The protocol is paused.
    ProtocolPaused = 9,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorSeries {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by performance bond entrypoints.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BondError {
    /// The creator is not registered.
    NotRegistered = 1,
    /// The bond amount is below the configured minimum.
    BelowMinimumBond = 2,
    /// No bond has been staked for this creator.
    BondNotFound = 3,
    /// The caller is not the protocol admin.
    Unauthorized = 4,
    /// Arithmetic overflow.
    Overflow = 5,
    /// The bond amount is not positive.
    NotPositiveAmount = 6,
    /// No XLM Stellar Asset Contract has been configured.
    TokenNotConfigured = 7,
    /// The XLM token address can only be configured once.
    TokenAlreadyConfigured = 8,
    /// The creator has already deposited a bond.
    AlreadyDeposited = 9,
    /// The slash basis points are outside `1..=10_000`.
    InvalidSlashBps = 10,
    /// The key has not completed deprecation.
    NotDeprecated = 11,
    /// No treasury address has been configured for slashed XLM.
    TreasuryNotConfigured = 12,
    /// A key has already traded and can no longer make its initial bond deposit.
    AlreadyTrading = 13,
    /// Token transfer received an unexpected amount or token is not allowlisted.
    UnsupportedToken = 14,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorSet2 {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by [`CreatorKeysContract::atomic_swap`].
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SwapError {
    /// The creator is not registered.
    NotRegistered = 1,
    /// One side has insufficient liquid balance.
    InsufficientBalance = 2,
    /// One wallet's position is frozen.
    FrozenPosition = 3,
    /// Arithmetic overflow in fee calculation.
    Overflow = 4,
    /// The protocol is paused.
    ProtocolPaused = 5,
    /// Swap amount is zero.
    ZeroAmount = 6,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorSet3 {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

/// Errors raised by the per-key trade size limit entrypoints
/// ([`CreatorKeysContract::set_trade_limit`],
/// [`CreatorKeysContract::get_trade_limits`], and the limit check inside
/// [`CreatorKeysContract::swap`]).
///
/// Kept separate from [`ContractError`] because that enum is already at the
/// Soroban 50-variant cap. Because `#[contracterror]` only supports unit
/// variants (no data fields), the attempted and permitted amounts for a
/// rejected trade are published in the accompanying
/// [`events::TRADE_LIMIT_EXCEEDED_EVENT_NAME`] event rather than carried on
/// the error itself.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TradeLimitError {
    /// The swap amount exceeded the configured per-key buy or sell limit.
    TradeLimitExceeded = 1,
    /// The requested trade limit is above the allowed ceiling
    /// ([`MAX_TRADE_LIMIT`]).
    LimitTooHigh = 2,
    /// The caller is not the protocol admin.
    Unauthorized = 3,
}

/// Errors raised by conviction-voting entrypoints.
///
/// Kept separate from [`ContractError`] because Soroban caps `#[contracterror]`
/// enums at 50 variants and `ContractError` is already at that limit.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ConvictionVotingErrorSet4 {
    /// No conviction-voting proposal exists for the supplied id.
    ProposalNotFound = 1,
    /// The proposal has already been executed.
    AlreadyExecuted = 2,
    /// The proposal's conviction has not yet crossed its threshold.
    ThresholdNotMet = 3,
    /// The holder attempted to stake more than their available key balance.
    InsufficientBalance = 4,
    /// The holder attempted to withdraw more stake than they have staked.
    InsufficientStake = 5,
    /// The requested stake or withdrawal amount was zero.
    NotPositiveAmount = 6,
    /// Arithmetic overflow while computing conviction or threshold.
    Overflow = 7,
}

