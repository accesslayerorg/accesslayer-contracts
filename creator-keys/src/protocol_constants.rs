//! Protocol constants for creator keys.
//!
//! Moved out of lib.rs (#1413). Values and names are unchanged.

#![allow(unused_imports)]
use crate::*;
use soroban_sdk::{symbol_short, Address, Env, String, Symbol};

/// Initial protocol state version for read-only consumers.
///
/// The actual version is stored in storage and incremented on config updates.
/// This constant is only the starting value.
pub const PROTOCOL_STATE_VERSION_INITIAL: u32 = 1;

/// Decimal precision used by creator key values.
///
/// Matches the standard Soroban token decimal convention (7 decimal places).
pub const KEY_DECIMALS: u32 = 7;

/// TTL extension for creator storage entries on each trade.
///
/// This value is added to the TTL of all creator-related storage keys
/// (creator config, supply, holder map, fee config) after every successful
/// buy or sell operation to prevent active creator state from expiring.
pub const CREATOR_TTL_LEDGERS: u32 = 6311520; // ~2 years at 5s per ledger

/// Maximum staking lock extension from the current ledger (~180 days at 5 seconds per ledger).
pub const MAX_STAKE_LOCK_LEDGERS: u32 = 3_110_400;

/// Minimum remaining TTL (in ledgers) that triggers a TTL extension event.
///
/// When the creator key's remaining TTL drops strictly below this threshold,
/// the next trade will emit a [`events::TTL_EXTENDED_EVENT_NAME`] event.
/// When the remaining TTL is at or above this value, the extension is still
/// performed (via Soroban's `extend_ttl` SDK call, which is a no-op when the
/// entry already has a healthy expiration), but no event is emitted.
pub const TTL_EXTENSION_THRESHOLD: u32 = 100;

/// Minimum TTL extension (in ledgers) applied to persistent storage entries.
///
/// Roughly 30 days at 5 seconds per ledger. [`bump_persistent_ttl`] guarantees
/// that every entry it touches keeps at least this much remaining lifetime, so
/// actively read or written state never expires unexpectedly.
pub const TTL_MIN_EXTENSION_LEDGERS: u32 = 518_400;

/// Default protocol trade fee in basis points (100 = 1%).
///
/// Applied to every buy and sell once the trade fee is configured via
/// `set_protocol_fee`; the admin can override it with an explicit value.
pub const DEFAULT_PROTOCOL_FEE_BPS: u32 = 100;

/// Default per-holder holding cap in basis points (1000 = 10% of supply).
///
/// Applied when a creator enables the holding cap via `set_holder_cap` without
/// requesting a custom percentage; explicit values must fall between
/// [`HOLDER_CAP_MIN_BPS`] and [`HOLDER_CAP_MAX_BPS`].
pub const DEFAULT_HOLDER_CAP_BPS: u32 = 1000;

/// Minimum configurable holding cap in basis points (1%).
pub const HOLDER_CAP_MIN_BPS: u32 = 100;

/// Maximum configurable holding cap in basis points (25%).
pub const HOLDER_CAP_MAX_BPS: u32 = 2500;

/// Default sell lockup duration in seconds (24 hours).
///
/// Enforced once configured via `set_lockup_duration`: a holder cannot sell
/// keys until at least this much time has elapsed since their most recent buy.
pub const DEFAULT_LOCKUP_DURATION_SECS: u64 = 86_400;

/// Default flash-loan guard duration in ledgers.
pub const DEFAULT_FLASH_LOAN_GUARD_LEDGERS: u32 = 1;

/// Maximum flash-loan guard duration in ledgers (~1 hour at 5 s/ledger).
pub const MAX_FLASH_LOAN_GUARD_LEDGERS: u32 = 720;

/// Current client-facing schema version of this contract.
///
/// Increment this constant whenever the contract's ABI or on-chain data layout
/// changes in a way that is incompatible with older clients.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Minimum schema version that clients must present.
///
/// Calls that supply a version strictly below this value are rejected with
/// [`ContractError::SchemaVersionTooOld`] so stale clients are forced to
/// upgrade before interacting with the contract.
pub const MIN_SCHEMA_VERSION: u32 = 1;

/// Length and format limits for user-supplied strings (#1405). The values live in
/// the `common` crate, so every contract shares one definition; they are listed in
/// `docs/STRING_LIMITS.md`.
pub use common::limits::{
    HANDLE_LEN_MAX, HANDLE_LEN_MIN, METADATA_DESCRIPTION_MAX_LEN, METADATA_IMAGE_CID_MAX_LEN,
    METADATA_NAME_MAX_LEN, METADATA_SYMBOL_MAX_LEN, REASON_MAX_LEN,
};

/// Maximum UTF-8 byte length for optional creator display names.
pub const MAX_CREATOR_DISPLAY_NAME_BYTES: u32 = 80;
/// Maximum UTF-8 byte length for optional creator biographies.
pub const MAX_CREATOR_BIO_BYTES: u32 = 1_000;
/// Maximum UTF-8 byte length for each optional URL/reference field.
pub const MAX_CREATOR_LINK_BYTES: u32 = 256;
/// Maximum number of optional social links stored per creator.
pub const MAX_CREATOR_SOCIAL_LINKS: u32 = 5;

/// Backward-compatible alias for [`METADATA_DESCRIPTION_MAX_LEN`].
pub const METADATA_BIO_MAX_LEN: u32 = METADATA_DESCRIPTION_MAX_LEN;

/// Backward-compatible alias for [`METADATA_IMAGE_CID_MAX_LEN`].
pub const METADATA_AVATAR_URI_MAX_LEN: u32 = METADATA_IMAGE_CID_MAX_LEN;

pub const MAX_WHITELIST_SIZE: u32 = 500;

/// Maximum number of wallets that can be added in a single `set_whitelist` batch call (Issue #998).
pub const MAX_WHITELIST_BATCH_SIZE: u32 = 100;

/// Maximum number of recipient entries accepted by a single
/// [`CreatorKeysContract::airdrop_keys`] call.
///
/// Larger lists revert with [`ContractError::AirdropRecipientLimitExceeded`]
/// so a single airdrop cannot grow unbounded in storage writes.
pub const MAX_AIRDROP_RECIPIENTS: u32 = 50;

/// Default referral fee basis points (20% of protocol fee).
pub const DEFAULT_REFERRAL_FEE_BPS: u32 = 2000;

/// Maximum number of discount tiers allowed.
pub const MAX_DISCOUNT_TIERS: u32 = 5;

/// Maximum number of entries in a single batch buy call.
pub const MAX_BATCH_BUY_SIZE: usize = 5;

/// Maximum number of entries in a single batch sell call.
pub const MAX_BATCH_SELL_SIZE: usize = 5;

/// Maximum number of `(recipient, quantity)` pairs accepted by a single
/// [`CreatorKeysContract::batch_transfer_keys`] call.
///
/// Larger lists revert with [`ContractError::BatchTransferSizeExceeded`].
pub const MAX_BATCH_TRANSFER_SIZE: u32 = 10;

/// Hard bounds for admin-configurable parameters (#1406). Every value here is
/// listed in `docs/PARAMETER_BOUNDS.md`, which must be kept in step with this module.
///
/// The figures are proposals for maintainer review. Changing one is a policy
/// decision, not a refactor.
pub mod bounds {
    /// Maximum protocol fee, in basis points (100%).
    pub const PROTOCOL_FEE_BPS_MAX: u32 = 10_000;
    /// Maximum creator fee plus protocol fee, in basis points (100%).
    pub const COMBINED_FEE_BPS_MAX: u32 = 10_000;
    /// Maximum referral fee, in basis points (100%).
    pub const REFERRAL_FEE_BPS_MAX: u32 = 10_000;
    /// Maximum early-exit penalty, in basis points (50%).
    pub const EARLY_EXIT_PENALTY_BPS_MAX: u32 = 5_000;
    /// Maximum lockup duration, in seconds (365 days). Longer lockups effectively
    /// block exits, so they are refused.
    pub const LOCKUP_DURATION_SECS_MAX: u64 = 31_536_000;
    /// Maximum creator royalty, in basis points (25%). Unchanged value; now named.
    pub const CREATOR_ROYALTY_BPS_MAX: u32 = 2_500;
    /// Maximum secondary-transfer royalty, in basis points (30%). Unchanged value; now named.
    pub const SECONDARY_TRANSFER_ROYALTY_BPS_MAX: u32 = 3_000;
    /// Maximum price-impact limit, in basis points (50%). Unchanged value; now named.
    pub const PRICE_IMPACT_LIMIT_BPS_MAX: u32 = 5_000;
    /// Maximum poll quorum, in basis points (50%). Unchanged value; now named.
    pub const QUORUM_BPS_MAX: u32 = 5_000;
    /// Maximum oracle staleness threshold, in seconds (7 days). Proposed: previously unbounded.
    pub const ORACLE_STALENESS_SECS_MAX: u64 = 604_800;
    /// Maximum LP allocation, in basis points (50%). Proposed: previously 100%.
    pub const LP_ALLOCATION_BPS_MAX: u32 = 5_000;
    /// Maximum vault tolerance, in basis points (50%). Proposed: previously 100%.
    pub const VAULT_TOLERANCE_BPS_MAX: u32 = 5_000;
}

/// Maximum royalty fee basis points (5%).
pub const MAX_ROYALTY_BPS: u32 = 500;

pub const MAX_KEY_ROYALTY_BPS: u32 = 1000;

/// Lock duration for staked keys before a reward claim is permitted (30 days
/// at 5s per ledger).
pub const STAKE_LOCK_LEDGERS: u32 = 518_400;

/// Share of each protocol fee collection routed into a creator's staking
/// rewards pool (10%), on top of the existing treasury/recipient split.
pub const STAKING_REWARD_SHARE_BPS: u32 = 1_000;

/// Launch penalty window in ledgers (~7 days at 5s per ledger).
pub const LAUNCH_PENALTY_WINDOW_LEDGERS: u32 = 120_960;

/// Default launch penalty basis points (5%).
pub const DEFAULT_LAUNCH_PENALTY_BPS: u32 = 500;

/// Maximum launch penalty basis points (20%).
pub const MAX_LAUNCH_PENALTY_BPS: u32 = 2_000;

/// Maximum per-wallet buy cooldown in ledgers (~1 hour at 5 s/ledger).
///
/// Creators cannot configure a cooldown longer than this value via
/// [`CreatorKeysContract::set_buy_cooldown`]. A cooldown of 0 means no
/// restriction (the default when no cooldown has been configured).
pub const MAX_BUY_COOLDOWN_LEDGERS: u32 = 720;

/// Maximum allowed trade cooldown duration in seconds for
/// [`CreatorKeysContract::set_cooldown`] (issue #974).
/// 86 400 seconds = 24 hours.
pub const MAX_TRADE_COOLDOWN_SECS: u64 = 86_400;

/// Maximum allowed per-transaction buy quantity limit.
pub const MAX_BUY_QUANTITY_LIMIT: u32 = 10_000;

/// Maximum allowed per-transaction trade size limit.
///
/// A value of `0` disables the limit (no per-tx cap), matching the semantics
/// of [`MAX_BUY_QUANTITY_LIMIT`].
pub const MAX_TRADE_LIMIT: u32 = 10_000;

/// Maximum number of keys a pre-launch auction can allocate at the fixed
/// auction price before the bonding curve takes over.
pub const MAX_AUCTION_SUPPLY: u32 = 10_000;

/// Reputation awarded for a successful key launch.
pub const REPUTATION_KEY_LAUNCH_POINTS: i128 = 100;

/// Reputation awarded for each supply milestone crossed upward.
pub const REPUTATION_MILESTONE_POINTS: i128 = 25;

/// Reputation awarded for participating in a governance vote.
pub const REPUTATION_GOVERNANCE_PARTICIPATION_POINTS: i128 = 10;

/// Reputation awarded for each completed trade on the creator's own key.
pub const REPUTATION_TRADE_POINTS: i128 = 5;

/// Reputation penalty applied when a creator deprecates their own key.
pub const REPUTATION_DEPRECATION_PENALTY: i128 = 50;

/// Lowest reputation score a creator can hold. Decrements saturate at zero
/// rather than pushing the score negative, so the scale is a floor-bounded
/// `i128` rather than a signed balance.
pub const REPUTATION_MIN_SCORE: i128 = 0;

/// Upper bound on the penalty a single governance violation may apply, so a
/// misconfigured [`CreatorKeysContract::apply_governance_violation`] call cannot
/// wipe out a creator's accumulated standing in one transaction.
pub const MAX_GOVERNANCE_VIOLATION_PENALTY: i128 = 1_000;

/// Maximum per-key sell tax in basis points (10%).
///
/// Creators configure their own sell tax via
/// [`CreatorKeysContract::set_sell_tax_bps`] but cannot exceed this ceiling,
/// which keeps the tax bounded relative to the creator's own payout.
pub const MAX_SELL_TAX_BPS: u32 = 1_000;

/// Maximum notice period, in days, accepted by `propose_deprecation`.
///
/// Bounds the window during which holders can exit voluntarily so a retirement
/// cannot be scheduled arbitrarily far in the future.
pub const MAX_DEPRECATION_NOTICE_DAYS: u32 = 365;

/// Number of seconds in a day, used to convert notice-period days to a Unix
/// timestamp deadline.
pub const SECONDS_PER_DAY: u64 = 86_400;

/// Default quorum-escalation threshold in basis points (50% of the required
/// quorum). A proposal whose participation has reached this fraction of its
/// quorum requirement inside the evaluation window is eligible for an extension.
pub const DEFAULT_ESCALATION_THRESHOLD_BPS: u32 = 5_000;

/// Default number of ledgers added per quorum-escalation extension (~12 hours
/// at 5 s per ledger).
pub const DEFAULT_ESCALATION_EXTENSION_LEDGERS: u32 = 8_640;

/// Default maximum number of times a single proposal may be extended.
pub const DEFAULT_MAX_ESCALATION_EXTENSIONS: u32 = 3;

/// Floor on the escalation threshold (1% of quorum).
pub const MIN_ESCALATION_THRESHOLD_BPS: u32 = 100;

/// Ceiling on the escalation threshold (100% of quorum). A threshold of
/// 10 000 means "extend only once the proposal has fully reached quorum",
/// which effectively disables the mechanism without turning it off.
pub const MAX_ESCALATION_THRESHOLD_BPS: u32 = 10_000;

/// Upper bound on the number of extensions a single proposal may consume,
/// preventing indefinite postponement of a vote.
pub const MAX_ESCALATION_EXTENSIONS_BOUND: u32 = 10;

/// Upper bound on a single extension duration in ledgers (~30 days at 5 s
/// per ledger) so a configured extension cannot stall governance forever.
pub const MAX_ESCALATION_EXTENSION_LEDGERS: u32 = 518_400;

/// How many ledgers before the deadline a proposal becomes eligible for
/// escalation evaluation.
pub const ESCALATION_EVALUATION_WINDOW_LEDGERS: u32 = 1_080;

/// Token name reported by the SEP-41 `name` view for stake receipt NFTs.
pub const STAKE_NFT_NAME: &str = "Staked Creator Key Receipt";

/// Token symbol reported by the SEP-41 `symbol` view for stake receipt NFTs.
pub const STAKE_NFT_SYMBOL: &str = "stkKEY";

/// Stake receipt NFTs are indivisible, so the SEP-41 `decimals` view returns `0`.
pub const STAKE_NFT_DECIMALS: u32 = 0;

/// TTL extension for stake position and stake receipt storage on every mutation.
pub const STAKE_TTL_LEDGERS: u32 = CREATOR_TTL_LEDGERS;

/// Ledgers in the rolling volume window. 24h at ~5s per ledger.
pub const ROLLING_WINDOW_LEDGERS: u32 = 17_280;

/// Width of one volume bucket. 360 ledgers is ~30 minutes, so the 24h window
/// spans at most `ROLLING_WINDOW_LEDGERS / VOLUME_BUCKET_LEDGERS` (48) buckets.
pub const VOLUME_BUCKET_LEDGERS: u32 = 360;

/// Maximum number of dynamic fee tiers accepted by `set_fee_tiers`.
pub const MAX_FEE_TIERS: u32 = 5;

/// Maximum number of pool keys tracked by one creator's staking vault.
pub const MAX_VAULT_KEYS: u32 = 20;

/// Default rebalance drift tolerance in basis points (0.5% of vault value).
pub const DEFAULT_VAULT_TOLERANCE_BPS: u32 = 50;

/// Current storage layout version. Bump when `DataKey` or stored types change.
pub const CURRENT_STORAGE_VERSION: u32 = 1;

/// Maximum callback payload size accepted by `transfer_and_call`.
///
/// Soroban applies its CPU and memory resource limits to the complete
/// transaction, including receiver execution. This payload limit bounds the
/// caller-controlled input; receivers should keep callback logic lightweight.
pub const MAX_KEY_RECEIVER_DATA_LEN: u32 = 256;

/// Ledgers a protocol pause must persist before emergency reserve escape is enabled.
pub const ESCAPE_DELAY_LEDGERS: u32 = 17_280;

/// Maximum number of holder addresses accepted per `take_snapshot` call.
///
/// Soroban contract storage cannot be enumerated on-chain (there is no
/// "iterate all keys with this prefix"), so unlike the issue's literal
/// wording, `take_snapshot` takes the holder list as a caller-supplied
/// argument (sourced off-chain, e.g. from an indexer) rather than iterating
/// a registry internally. This cap bounds the batch the same way
/// [`MAX_AIRDROP_RECIPIENTS`] already bounds `airdrop_keys` â€” without it, a
/// popular key's full holder set could exceed the per-transaction
/// instruction budget in one call. A key with more holders than this needs
/// its indexer-supplied list paginated by the caller across a fresh
/// `snapshot_id` per page â€” `take_snapshot` itself is a one-shot operation
/// per `snapshot_id` (a second call with the same id fails with
/// [`ContractError::SnapshotAlreadyExists`], per the acceptance criteria).
pub const MAX_SNAPSHOT_HOLDERS: u32 = 100;

/// Default batch size used for bounded iteration over indexed holder registries (#1479).
pub const HOLDER_REGISTRY_BATCH_SIZE: u32 = 50;

/// Maximum batch/page size accepted by holder registry range, TTL, and migration views (#1479).
pub const MAX_HOLDER_REGISTRY_BATCH_SIZE: u32 = 100;

/// Maximum number of announcements returned in a single page.
pub const MAX_ANNOUNCEMENT_PAGE_SIZE: u32 = 100;

/// Maximum number of unique holders a key merge may combine.
///
/// The merge union reads both holder registries into memory. This cap keeps the
/// worst-case loop and storage work inside the Soroban resource limits; larger
/// merges revert with [`crate::ContractError::TooManyItems`].
/// See `docs/loops.md`.
pub const MAX_MERGE_HOLDERS: u32 = 1_000;

/// Maximum number of snapshot ids `prune_old_snapshots` processes per call.
///
/// The cleanup cursor is persisted, so later calls resume from the next id.
/// See `docs/loops.md`.
pub const MAX_SNAPSHOT_PRUNE_BATCH: u32 = 100;

/// Number of distinct admin approvals required to toggle the global pause (#784).
pub const GLOBAL_PAUSE_THRESHOLD: u32 = 2;

/// Maximum number of price observations retained per creator for TWAP.
///
/// Bounding the history prevents unbounded persistent storage growth while a
/// creator's `get_price` / `get_twap_price` is queried over time. Older
/// observations beyond this limit are pruned from the front.
pub const MAX_PRICE_OBSERVATIONS: u32 = 100;

/// Default ring-buffer capacity when none has been configured via
/// [`CreatorKeysContract::set_twap_buffer_size`].
pub const DEFAULT_TWAP_BUFFER_SIZE: u32 = 100;

/// Scaling factor for the per-share vault reward accumulator.
pub const VAULT_REWARD_PRECISION: i128 = 1_000_000;

/// Maximum number of creator keys accepted by one vault deposit or withdraw.
pub const VAULT_MAX_BATCH: u32 = 10;

/// Default age in seconds after which an oracle price is flagged stale.
pub const DEFAULT_ORACLE_STALENESS_SECS: u64 = 3_600;

/// Maximum configurable timelock delay in seconds (30 days).
pub const MAX_TIMELOCK_DELAY_SECS: u64 = 2_592_000;

/// Maximum bid-ask spread in basis points (50%).
///
/// Caps the on-chain spread setting so the sell price is never forced below
/// 50% of the buy price.
pub const MAX_SPREAD_BPS: u32 = 5_000;

pub const WALLET_VOLUME_WINDOW_SECS: u64 = 30 * 24 * 60 * 60;

pub const WALLET_VOLUME_BUCKET_SECS: u64 = 60 * 60;

pub const NO_INDEX: i128 = -1;
