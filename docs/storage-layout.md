# Contract Storage Layout

Reference for persistent storage used by the `creator-keys` contract, including
the primary `DataKey` enum and auxiliary feature-key enums: key format, stored
data type, TTL policy, and which entrypoints read or write it.

This document is the exhaustive index. For narrower, topic-specific detail see:

- [storage-key-invariants.md](./storage-key-invariants.md) — invariants that must hold across operations (supply/balance conservation, holder count, etc.)
- [quote-storage-keys.md](./quote-storage-keys.md) — storage keys touched by `get_buy_quote` / `get_sell_quote`
- [creator-state-storage-ttl.md](./creator-state-storage-ttl.md) — TTL/rent-bump background for creator profile and holder balance entries
- [key-staking-storage.md](./key-staking-storage.md) — data model for the key-staking feature (`DataKey::StakePosition`, `DataKey::NextStakeId`); **not yet part of the `DataKey` enum below** — staking storage is a design document for work in progress, not shipped storage

Primary keys are variants of the `DataKey` enum in
[`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs); feature-specific keys
are variants of the auxiliary enums noted below. All entries described here
are written to Soroban **persistent** storage (`env.storage().persistent()`);
the contract does not use `temporary()` or `instance()` storage for them.

Some newer modules use auxiliary contracttype enums (for example `FeatureKey`)
to stay within the Soroban enum-variant cap. Their variants are also persistent
storage entries and do not change the encoding of existing `DataKey` entries.
The merge-snapshot addition is listed separately below.

## Composite key naming convention

Keys that scope data to one creator, or to one (creator, holder) pair, are
modeled as **enum variants carrying the scoping `Address` values as fields**,
not as string concatenation. For example:

```rust
KeyBalance(Address, Address)   // (creator, holder)
CreatorFeeBalance(Address)     // (creator)
```

Two same-shaped variants with different address arguments always encode as
different keys, and the variant name itself becomes part of the on-chain XDR
encoding (as a leading `Symbol` discriminator), so a `KeyBalance(a, b)` key can
never collide with a `Creator(a)` key even though they share the address `a`.

The convention for building these keys is: never construct a `DataKey`
variant directly at a call site. Always go through the matching helper in
`constants::storage` (e.g. `constants::storage::holder_balance_key(creator,
holder)`, `constants::storage::creator_fee_balance(creator)`). This keeps key
construction centralized so a future change to a key's shape only needs to
update one function. See
[`creator-keys/tests/holder_balance_key_format.rs`](../creator-keys/tests/holder_balance_key_format.rs)
for unit tests asserting this helper's output is deterministic and
distinguishable from other key types.

## Full key reference

| Key | Scope | Value type | Written by | Read by |
| --- | --- | --- | --- | --- |
| `Creator(Address)` | Per-creator | `CreatorProfile` | `register_creator`, `buy_key`/`sell_key`/`buyback` (profile updates), `write_creator_supply` | `read_creator_profile`, `read_registered_creator_profile`, `get_creator`, `get_creator_details`, `get_creators_batch`, quote methods |
| `FeeConfig` | Global | `fee::FeeConfig { creator_bps, protocol_bps }` | `set_fee_config` (admin) | `read_protocol_fee_config`, `get_fee_config`, `get_protocol_fee_view`, `get_creator_fee_config`, buy/sell quote paths |
| `KeyPrice` | Global | `i128` | `set_key_price` (admin) | `buy_key`, `sell_key`, `buyback`, `airdrop_keys`, `get_buy_quote`, `get_sell_quote`, `resolve_quote_inputs` |
| `KeyBalance(Address, Address)` | Per-creator-holder (composite) | `u32` | `buy_key`, `sell_key`, `buyback`, `airdrop_keys`, `transfer_keys`, `claim_locked_allocation` | `get_key_balance`, `get_holder_key_count`, `get_sell_quote`, dividend settlement |
| `TreasuryAddress` | Global | `Address` | `set_treasury_address` (admin) | `get_treasury_address` |
| `AdminAddress` | Global | `Address` | `set_protocol_admin` (admin) | `assert_is_admin`, `get_protocol_admin` |
| `ProtocolFeeRecipient` | Global | `Address` | `set_protocol_fee_recipient`, `update_protocol_fee_recipient` (admin) | `get_protocol_fee_recipient`, `get_protocol_fee_view`, fee accrual paths |
| `ProtocolFeeRecipientBalance` | Global | `i128` | `credit_protocol_fee_recipient_balance` (internal, called from buy/sell/buyback fee accrual) | `read_protocol_fee_recipient_balance`, `get_protocol_recipient_balance` |
| `CreatorFeeBalance(Address)` | Per-creator | `i128` | `credit_creator_fee_recipient_balance` (internal fee accrual) | `read_creator_fee_recipient_balance`, `get_creator_fee_balance` |
| `ProtocolStateVersion` | Global | `u32` | `set_fee_config` (incremented on each config update) | `get_protocol_state_version` |
| `Paused` | Global | `bool` | `pause`, `unpause` (admin) | `is_paused`, `assert_not_paused`, `get_is_paused` |
| `DividendPerKeyAccumulated(Address)` | Per-creator | `i128` | `distribute_dividend` | `read_dividend_accumulator`, `settle_holder_dividends`, `compute_claimable_dividend` |
| `HolderDividendCheckpoint(Address, Address)` | Per-creator-holder (composite) | `i128` | `settle_holder_dividends`, `claim_dividend`, `batch_claim_dividend` | `compute_claimable_dividend` |
| `HolderDividendPending(Address, Address)` | Per-creator-holder (composite) | `i128` | `settle_holder_dividends`, `claim_dividend`, `batch_claim_dividend` | `compute_claimable_dividend`, `get_claimable_dividend` |
| `LockedAllocation(Address)` | Per-creator | `LockedAllocation { amount, unlock_ledger, claimed }` | `register_creator` (initial write), `claim_locked_allocation` (marks claimed) | `get_locked_allocation`, `claim_locked_allocation` |
| `MaxSupply(Address)` | Per-creator | `u32` | `register_creator` (optional, if a cap is supplied) | `buy_key`, `airdrop_keys` (cap enforcement), `get_max_supply` |
| `CurveSlope` | Global | `i128` | `set_curve_slope` (admin) | `read_curve_slope`, `compute_bonding_curve_price`, `get_curve_slope` |
| `CurvePreset(Address)` | Per-creator | `CurvePreset` (`Linear` \| `Quadratic` \| `Flat`) | `register_creator` (always set; defaults to `Linear` if not specified — presets are immutable after registration) | `compute_bonding_curve_price`, `get_curve_preset` |
| `TreasuryBalance` | Global | `i128` | `credit_treasury_balance`, `withdraw_treasury` (admin) | `read_treasury_balance`, `get_treasury_balance` |
| `CoCreator(Address)` | Per-creator | `CoCreatorConfig { address, share_bps }` | `register_creator` (optional, immutable once set) | `read_co_creator_config`, `get_co_creator` |
| `CoCreatorFeeBalance(Address, Address)` | Per-creator-cocreator (composite) | `i128` | `credit_co_creator_fee_balance` (internal fee-split accrual) | `read_co_creator_fee_balance`, `get_co_creator_fee_balance` |
| `Whitelist(Address)` | Per-creator | `WhitelistConfig { addresses, window_ledgers }` | `register_creator` (optional) | `read_whitelist_config`, `whitelist_status`, `assert_whitelist_allows_buy`, `get_whitelist_status` |
| `MaxKeysPerWallet(Address)` | Per-creator | `u32` | `register_creator` (optional) | `buy_key`, `airdrop_keys` (cap enforcement), `get_wallet_cap` |
| `ReferralFeeBps` | Global | `u32` (bps, default `5000`, max `10000`) | `set_referral_fee_bps` (admin) | `compute_referral_reward` on every referred buy and sell |
| `Referrer(Address)` | Per-referee | `Address` | `register_referral` (referee-auth only) | `get_referrer`, `resolve_registered_referrer` |
| `ReferralEarnings(Address)` | Per-referrer | `i128` | `credit_referral_reward` adds; `claim_referral_rewards` resets to `0` | `get_referral_earnings`, `claim_referral_rewards`, `credit_referral_reward` |
| `ReferralKey::Count(Address)` | Per-referrer module storage | `u32` | `register_referral` increments by one | `get_referral_stats`, `compute_referral_reward` |
| `ReferralKey::TotalRewards(Address)` | Per-referrer module storage | `i128` | `credit_referral_reward` adds the credited reward | `get_referral_stats` |
| `DiscountTiers` | Global | `Vec<DiscountTier>` | `update_discount_tiers` (admin) | `get_discount_tiers` (volume-based fee discount evaluation) |
| `CreatorVolume(Address)` | Per-creator | `i128` | *(not currently written by any entrypoint)* | `get_creator_volume` |
| `RetentionPolicy` | Global | `RetentionPolicy` | `set_retention_policy` (admin) | `read_retention_policy`, `get_retention_policy` |
| `CreatorTtlLiveUntil(Address)` | Per-creator | `u32` | `register_creator` (initial write), `extend_creator_ttl` (updated after every trade) | `extend_creator_ttl` (TTL-extension event gate) |
| `ProtocolFeeBps` | Global | `u32` (basis points, default 100 = 1%) | `set_protocol_fee` (admin) | `collect_protocol_trade_fee`, `compute_trade_fee`, `get_protocol_trade_fee` |
| Dynamic fee brackets | Global module storage | `Vec<VolumeBracket>` | `set_volume_brackets` (admin) | `get_volume_brackets`, `get_current_fee_bps`, swap fee collection |
| Key volume buckets | Per-key module storage | At most 289 `(bucket_start, volume)` entries | Successful buy/sell fee collection | Fee queries and successful buy/sell fee collection |
| Last observed key fee | Per-key module storage | `u32` | Fee transition detection | Successful buy/sell fee collection |
| `HolderCapBps(Address)` | Per-creator | `u32` (basis points, 1%–25%) | `set_holder_cap` (creator), `update_holder_cap` (creator, tighten only) | `buy_key` (cap enforcement), `get_holder_cap` |
| `LastBuyTimestamp(Address, Address)` | Per-creator-holder (composite) | `u64` (ledger timestamp) | `buy_key` (updated on every purchase) | `sell_key` (lockup enforcement) |
| `LockupDurationSecs` | Global | `u64` (seconds, default 86400 = 24h) | `set_lockup_duration` (admin) | `sell_key` (lockup enforcement), `get_lockup_duration` |
| `InvestorLockup(Address, Address)` | Per-wallet-key (composite) | `u64` (absolute unlock timestamp) | `create_lockup` (wallet-authorized investment flow) | `check_lockup`, sell paths (`swap`, `sell_key`, `batch_sell`, `batch_sell_v2`), `emergency_unlock` (admin) |
| Key freeze status (`key_freeze::KeyFreezeDataKey::Status(Address)`) | Per-key module storage | `KeyStatus` (`Active` \| `Frozen`) | `freeze` (multi-sig admin) | `key_freeze::read_key_status`, `key_freeze::is_key_frozen`, `key_freeze::assert_key_not_frozen`, `get_key_status`, `is_key_frozen` |
| Key freeze log (`key_freeze::KeyFreezeDataKey::Log(Address)`) | Per-key module storage | `Vec<FreezeLogEntry>` (append-only) | `freeze`, `unfreeze` (multi-sig admin) | `key_freeze::read_freeze_log`, `get_freeze_log` |
| Whitelist Merkle root (`WhitelistRootKey::Current(Address)`) | Per-key module storage | `WhitelistRootRecord { root, updated_ledger, version, threshold, signer_count }` | `update_whitelist_root` (#1512) | `get_whitelist_root`, `verify_whitelist_merkle_proof`, `update_whitelist_root` (reads the outgoing root) |
| Whitelist root admin threshold (`WhitelistRootKey::Threshold(Address)`) | Per-key module storage | `u32` | `set_whitelist_admin_threshold` (creator) | `update_whitelist_root` (signature threshold), `set_whitelist_admin_threshold` |
| Whitelist root history (`WhitelistRootKey::History(Address)`) | Per-key module storage | `Vec<WhitelistRootHistoryEntry>`, at most `MAX_ROOT_HISTORY` entries, oldest dropped first | `update_whitelist_root` (copies the superseded root plus the replacing ledger) | `get_whitelist_root_history` |

> **Note:** `CreatorVolume(Address)` is read by `get_creator_volume` but has no
> writer in the current implementation, so it always resolves to its `0`
> default today. Treat it as a reserved key for a not-yet-wired volume-tracking
> feature rather than active state.
>
> `ReferralSettled(Address)` is a legacy one-time referral marker that is no
> longer written or read. It is kept in the key layout for compatibility.
> Missing `ReferralKey::Count` and `ReferralKey::TotalRewards` entries default
> to `0`. See [storage-key-invariants.md](./storage-key-invariants.md) for the
> referral storage invariants.

### Additive merge snapshot entry

| Key | Scope | Value type | Written by | Read by |
| --- | --- | --- | --- | --- |
| `FeatureKey::MergeSnapshotBalance(proposal_id, key_id, holder)` | Per merge proposal and key-holder | `u32` | `propose_merge` | `execute_merge` (compares against the live balance before any migration writes) |
| `FeatureKey::MergeSnapshotStakedBalance(proposal_id, key_id, holder)` | Per merge proposal and key-holder | `u32` | `propose_merge` | `execute_merge` (compares aggregate staked balance against the proposal snapshot) |
| `FeatureKey::MergeSnapshotStakePositions(proposal_id, key_id, holder)` | Per merge proposal and key-holder | `Vec<StakePosition>` | `propose_merge` | `execute_merge` (requires the position vector to be unchanged) |
| `FeatureKey::MergeSnapshotStakeUnlock(proposal_id, key_id, holder)` | Per merge proposal and key-holder | `u32` | `propose_merge` | `execute_merge` (requires the simple-staking unlock ledger to be unchanged) |
| `FeatureKey::MergeSnapshotTotalStaked(proposal_id, key_id)` | Per merge proposal and key | `u32` | `propose_merge` | `execute_merge` (requires the simple-staking aggregate to be unchanged) |
| `FeatureKey::MergeSnapshotRewardPool(proposal_id, key_id)` | Per merge proposal and key | `StakingRewardsState` | `propose_merge` | `execute_merge` (requires reward-pool state to be unchanged) |

This entry is additive. Proposals created before it was introduced have no
per-key balance snapshot and fail closed at execution with the existing
`ContractError::ActionNotPending` code (75); callers must submit a fresh
proposal. No existing storage key encoding or merge event payload is changed.

## TTL extension behavior

`extend_creator_ttl(env, creator)` runs **unconditionally** after every
successful `buy_key`/`buy_key_with_referrer`, `sell_key`, and `buyback` call,
and extends the TTL of every creator-scoped key that is currently present in
storage:

- `Creator(creator)` — always extended (the key that must exist for the call to have succeeded)
- `CreatorFeeBalance(creator)` — extended only if present
- `DividendPerKeyAccumulated(creator)` — extended only if present
- `LockedAllocation(creator)` — extended only if present
- `MaxSupply(creator)` — extended only if present
- `CurvePreset(creator)` — extended only if present
- `CoCreator(creator)` and, if set, `CoCreatorFeeBalance(creator, co_creator)` — extended only if present

Each extension call is `env.storage().persistent().extend_ttl(&key,
threshold, extend_to)` where:

- `threshold = env.ledger().sequence()` (the current ledger)
- `extend_to = env.ledger().sequence() + CREATOR_TTL_LEDGERS`
- `CREATOR_TTL_LEDGERS = 6_311_520` (~2 years at 5s per ledger)

Passing the current ledger sequence as `threshold` means the Soroban runtime's
"only extend if remaining TTL is below `threshold` ledgers" check is
effectively always satisfied for any contract that has been live longer than
`CREATOR_TTL_LEDGERS` ledgers behind its current entries, so in practice every
successful buy/sell/register call re-bumps creator-scoped TTLs by the full
`CREATOR_TTL_LEDGERS` window.

The Soroban SDK does not expose TTL reads to contract code, so the contract
tracks the live-until ledger it last set for the creator profile key under
`CreatorTtlLiveUntil(creator)` (initialised in `register_creator`, updated by
every `extend_creator_ttl` call). The `ttl::should_extend(current_ttl,
threshold)` pure helper is used on that tracked value to decide whether to
emit the TTL-extension event:

- The `extend_ttl` SDK calls still run **unconditionally** on every trade
  (the runtime no-ops when an entry's TTL is already healthy).
- A `TTL_EXTENDED_EVENT_NAME` event (see `events::ttl_extended_topics`) is
  emitted **only when the tracked remaining TTL was below
  `TTL_EXTENSION_THRESHOLD`** before the call — a healthy TTL silently skips
  the event.

New entries get the network-default TTL, which can be much shorter than
`CREATOR_TTL_LEDGERS` on fresh networks. To keep an entry's real TTL aligned
with the value the contract tracks, the contract forces the full
`CREATOR_TTL_LEDGERS` window at write time (via `extend_key_ttl_to_full_window`)
for: the creator profile and curve preset at `register_creator`, `KeyPrice` at
`set_key_price`, holder `KeyBalance(creator, holder)` on buy, the dividend
checkpoint/pending pair on settlement, and `CreatorTtlLiveUntil` itself.
The referral keys `Referrer(referee)`, `ReferralFeeBps`,
`ReferralEarnings(referrer)`, `ReferralKey::Count(referrer)` and
`ReferralKey::TotalRewards(referrer)` also get the full window when they are
written. `ReferralEarnings` and `TotalRewards` are extended again whenever a
trade credits a reward.

Entries **not** covered by `extend_creator_ttl` or a write-time extension
(global config keys such as `FeeConfig`, `AdminAddress`, `TreasuryAddress`,
`ProtocolFeeRecipient`, `CurveSlope`, `DiscountTiers`, and any other per-holder
keys) do not receive automatic TTL bumps from trade activity and should be
covered by an operational maintenance job if long-term persistence is required — see
[creator-state-storage-ttl.md](./creator-state-storage-ttl.md) for the
recommended bump strategy.
