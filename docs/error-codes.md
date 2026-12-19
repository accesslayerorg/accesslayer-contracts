# Contract Error Codes

This document maps all smart contract error codes defined in the `creator-keys` contract to their numeric discriminants, variant names, human-readable descriptions, and exact source code trigger conditions.

Error codes in Soroban contracts are defined using the `#[contracterror]` attribute on `u32` enums. The numeric values are part of the contract's fixed ABI and are returned directly to callers during transaction simulation and execution.

---

## `ContractError` Reference

Defined in [`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs#L50-L83) as `pub enum ContractError`.

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `1` | `AlreadyRegistered` | Creator address is already registered in contract storage | Triggered in [`register_creator`](../creator-keys/src/lib.rs#L1327) when profile already exists for `creator`. |
| `2` | `NotRegistered` | Creator profile does not exist for the specified address | Triggered in [`read_registered_creator_profile`](../creator-keys/src/lib.rs#L705) when looking up an unregistered creator address across trade, quote, dividend, and management entrypoints. |
| `3` | `Overflow` | Integer arithmetic would exceed storage or type bounds (`u32::MAX` or `i128::MAX`) | Triggered in [`checked_accumulate`](../creator-keys/src/lib.rs#L280), [`increment_creator_supply`](../creator-keys/src/lib.rs#L753), [`increment_key_balance`](../creator-keys/src/lib.rs#L790), [`calculate_buy_quote_fees`](../creator-keys/src/lib.rs#L916), or [`compute_buy_price_for_amount`](../creator-keys/src/lib.rs#L1046) on integer overflow. |
| `4` | `InsufficientPayment` | Payment supplied is less than the required price plus fees | Triggered in [`buy_key`](../creator-keys/src/lib.rs#L1473), [`buy_keys`](../creator-keys/src/lib.rs#L1645), or [`buy_keys_for`](../creator-keys/src/lib.rs#L1780) when provided payment `< total_amount`. |
| `5` | `KeyPriceNotSet` | Pricing or trading attempted before setting a key price | Triggered in [`read_key_price`](../creator-keys/src/lib.rs#L1020) when key price storage is empty for `creator`. |
| `6` | `NotPositiveAmount` | Amount or payment argument is zero or negative | Triggered in [`set_key_price`](../creator-keys/src/lib.rs#L1038), [`register_creator`](../creator-keys/src/lib.rs#L1339), [`buy_key`](../creator-keys/src/lib.rs#L1457), [`airdrop_keys`](../creator-keys/src/lib.rs#L1733), or [`buyback`](../creator-keys/src/lib.rs#L2453) when `amount <= 0` or `payment <= 0`. |
| `7` | `FeeConfigNotSet` | Trade or quote attempted before initializing global protocol fees | Triggered in [`read_protocol_fee_config`](../creator-keys/src/lib.rs#L900) when protocol fee configuration has not been set by an admin. |
| `8` | `InvalidFeeConfig` | Fee basis points sum is invalid (`creator_bps + protocol_bps != 10000`) | Triggered in [`assert_valid_fee_bps`](../creator-keys/src/lib.rs#L126-L129) when basis points do not sum to `10_000` (100%). |
| `9` | `InsufficientBalance` | Seller, sender, or buyback address does not hold enough keys | Triggered in [`sell_key`](../creator-keys/src/lib.rs#L1551), [`sell_keys`](../creator-keys/src/lib.rs#L1654), [`buyback`](../creator-keys/src/lib.rs#L2485), or [`transfer_keys`](../creator-keys/src/lib.rs#L2860) when `balance < requested_amount`. |
| `10` | `SellUnderflow` | Net sell payout subtraction resulted in a negative proceeds value | Triggered in [`calculate_sell_quote_fees`](../creator-keys/src/lib.rs#L971) or [`calculate_quote_response`](../creator-keys/src/lib.rs#L1134) when total fees exceed gross key price. |
| `11` | `ProtocolFeeExceedsCap` | Protocol fee share exceeds the maximum cap (`protocol_bps > 5000`) | Triggered in [`assert_valid_fee_bps`](../creator-keys/src/lib.rs#L132) when `protocol_bps > 5000` (50%). |
| `12` | `HandleTooShort` | Creator handle string length is below minimum bound (`< 3` chars) | Triggered in [`validate_handle`](../creator-keys/src/lib.rs#L832) when `handle.len() < 3`. |
| `13` | `HandleTooLong` | Creator handle string length exceeds maximum bound (`> 32` chars) | Triggered in [`validate_handle`](../creator-keys/src/lib.rs#L835) when `handle.len() > 32`. |
| `14` | `InvalidHandleCharacter` | Handle contains invalid characters (allowed: `a-z`, `0-9`, `_`) | Triggered in [`validate_handle`](../creator-keys/src/lib.rs#L844) when handle contains disallowed characters. |
| `15` | `ZeroAddress` | Target address is the Stellar zero address | Triggered in [`require_non_zero_address`](../creator-keys/src/lib.rs#L894) when configuring target addresses. |
| `16` | `SlippageExceeded` | Execution cost or proceeds violated caller-specified min/max bounds | Triggered in [`buy_key`](../creator-keys/src/lib.rs#L949), [`sell_key`](../creator-keys/src/lib.rs#L961), or [`buy_keys`](../creator-keys/src/lib.rs#L982) when execution price violates slippage parameters. |
| `17` | `ProtocolPaused` | State-changing transaction attempted while contract is paused | Triggered in [`require_not_paused`](../creator-keys/src/lib.rs#L859) when emergency pause mode is enabled. |
| `18` | `Unauthorized` | Caller lacks required authorization (admin, creator, or caller match) | Triggered in [`require_admin`](../creator-keys/src/lib.rs#L869), [`require_creator`](../creator-keys/src/lib.rs#L871), [`buy_keys_for`](../creator-keys/src/lib.rs#L1621), or [`airdrop_keys`](../creator-keys/src/lib.rs#L1727). |
| `19` | `NoDividendClaimable` | Holder has no accumulated dividend balance to claim | Triggered in [`claim_dividend`](../creator-keys/src/lib.rs#L2567) when claimable dividend is `0`. |
| `20` | `ZeroDistributionAmount` | Dividend distribution attempted with an amount of `0` | Triggered in [`distribute_dividend`](../creator-keys/src/lib.rs#L2517) when `amount == 0`. |
| `21` | `NoKeyHolders` | Dividend distribution attempted for creator with zero key holders | Triggered in [`distribute_dividend`](../creator-keys/src/lib.rs#L2523) when holder count or total supply is `0`. |
| `22` | `AllocationLocked` | Creator locked allocation claimed before lockup ledger sequence | Triggered in [`register_creator`](../creator-keys/src/lib.rs#L1336) or [`claim_locked_allocation`](../creator-keys/src/lib.rs#L2668) when current ledger `< lockup_ledger`. |
| `23` | `AlreadyClaimed` | Creator locked allocation was already claimed previously | Triggered in [`claim_locked_allocation`](../creator-keys/src/lib.rs#L2663) when locked allocation flag is true. |
| `24` | `SupplyCapExceeded` | Action would cause total key supply to exceed the creator supply cap | Triggered in [`register_creator`](../creator-keys/src/lib.rs#L1369), [`buy_key`](../creator-keys/src/lib.rs#L1483), or [`airdrop_keys`](../creator-keys/src/lib.rs#L1759) when `supply + amount > supply_cap`. |
| `25` | `InsufficientSupply` | Buyback quantity requested exceeds current circulating total supply | Triggered in [`get_buyback_quote`](../creator-keys/src/lib.rs#L2455) or [`buyback`](../creator-keys/src/lib.rs#L1648) when `amount > total_supply`. |
| `26` | `SelfTransfer` | Attempted key transfer to sender's own address (`from == to`) | Triggered in [`transfer_keys`](../creator-keys/src/lib.rs#L2846) when `from == to`. |
| `27` | `ZeroTransferAmount` | Attempted key transfer with an amount of `0` | Triggered in [`transfer_keys`](../creator-keys/src/lib.rs#L2843) when `amount == 0`. |
| `28` | `InsufficientTreasuryBalance` | Requested withdrawal exceeds protocol or creator treasury balance | Triggered in [`withdraw_protocol_treasury`](../creator-keys/src/lib.rs#L2198) or [`withdraw_creator_treasury`](../creator-keys/src/lib.rs#L2223) when `withdrawal > treasury_balance`. |
| `29` | `BatchClaimExceedsLimit` | Batch dividend claim request exceeds max batch size limit | Triggered in [`batch_claim_dividends`](../creator-keys/src/lib.rs#L2601) when `creators.len() > MAX_BATCH_CLAIM_LIMIT`. |
| `30` | `InvalidCoCreatorShare` | Co-creator revenue split share bps exceeds bounds (`> 10000`) | Triggered in [`validate_co_creator_config`](../creator-keys/src/lib.rs#L768) when `share_bps > 10000`. |
| `31` | `WhitelistOnly` | Buyer address is not in creator whitelist during whitelist window | Triggered in [`check_whitelist`](../creator-keys/src/lib.rs#L683) when whitelist is active and buyer is not allowed. |
| `32` | `WhitelistTooLarge` | Whitelist configuration address count exceeds maximum limit | Triggered in [`validate_whitelist_config`](../creator-keys/src/lib.rs#L637) when address count `> MAX_WHITELIST_SIZE`. |
| `33` | `AirdropRecipientLimitExceeded` | Airdrop recipient list length exceeds max limit per transaction | Triggered in [`airdrop_keys`](../creator-keys/src/lib.rs#L1730) when `recipients.len() > MAX_AIRDROP_RECIPIENT_LIMIT`. |
| `40` | `DisplayNameEmpty` | Creator display handle is blank (empty string or ASCII whitespace only) | Triggered in [`validate_creator_handle`](../creator-keys/src/lib.rs) before the length and character checks when the handle contains no non-whitespace bytes. |
| `97` | `UpgradeApprovalThresholdNotMet` | A timelocked upgrade was executed without enough distinct admin approvals | Triggered in [`apply_timelocked_upgrade`](../creator-keys/src/lib.rs) when the approval count is below `GLOBAL_PAUSE_THRESHOLD` (2). |
| `98` | `InvalidUpgradePayload` | A `TimelockChangeType::Upgrade` payload is not a 32-byte WASM hash | Triggered in [`decode_upgrade_payload`](../creator-keys/src/lib.rs) when the payload does not convert to `BytesN<32>`. |
| `99` | `ContractFrozen` | A timelocked upgrade was attempted while the protocol is frozen | Triggered in [`assert_upgrade_not_frozen`](../creator-keys/src/lib.rs) during a normal pause, or during a global pause with fewer than the required approvals. |
| `100` | `InvalidChangeType` | The supplied timelocked action is not of the change type the caller requires | Triggered in [`approve_upgrade`](../creator-keys/src/lib.rs) when the action is not a `TimelockChangeType::Upgrade`. |

**Backward compatibility for 97-100**: these four codes are appended after the
previously highest code (`96`, `TargetWeightsNotNormalized`). No existing variant
was renumbered, reordered, or reused, so previously deployed clients that decode
`ContractError` numerically keep working unchanged. Codes 47 and 48 remain
intentionally unassigned.

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `107` | `WalletAlertLimitReached` | The wallet already holds the maximum number of active price alerts | Triggered in [`price_alerts::register_alert`](../creator-keys/src/price_alerts.rs) when the wallet has `MAX_ACTIVE_ALERTS_PER_WALLET` (10) active alerts across all keys. Alerts that have fired or been cancelled do not count. |
| `108` | `KeyAlertLimitReached` | The key already has the maximum number of active price alerts | Triggered in [`price_alerts::register_alert`](../creator-keys/src/price_alerts.rs) when the key has `MAX_ACTIVE_ALERTS_PER_KEY` (16) active alerts from any wallets. |
| `109` | `AlertNotFound` | No active price alert with that id belongs to the wallet | Triggered in [`price_alerts::cancel_alert`](../creator-keys/src/price_alerts.rs) when the id never existed, belongs to another wallet, or the alert has already fired or been cancelled. |
| `110` | `AlreadyInitialized` | Protocol configuration has already been initialized | Triggered in [`initialize`](../creator-keys/src/lib.rs) when attempting to re-initialize an already-initialized contract. |
| `111` | `BundleSizeExceeded` | A bundle contains too many items | Triggered by `bundle::buy_bundle` when the number of items exceeds `MAX_BUNDLE_ITEMS`. |
| `112` | `BundleItemUnfilled` | A bundle item could not be filled completely | Triggered by `bundle::buy_bundle` when a requested item is partially filled. |
| `113` | `StateRestoring` | The creator's archived state is being restored | Triggered when buying keys for a creator in the restoring lifecycle state. |
| `114` | `InvalidLifecycleState` | The creator is in the wrong lifecycle state for the requested archive operation | Triggered by archive/restore lifecycle entrypoints when the creator state is incompatible. |
| `115` | `AnnouncementPageSizeExceeded` | The requested announcement page exceeds the supported maximum size | Triggered when announcement pagination requests more records than the supported maximum. |
| `116` | `AnnouncementRecordMissing` | An announcement index points to a record that is no longer available | Triggered when an announcement page references an absent record in stored pagination state. |
| `117` | `LockupActive` | The wallet's keys are still inside an investor lock-up window | Triggered by `swap`, `sell_key`, `batch_sell`, or `batch_sell_v2` before the stored `unlock_timestamp`; call `check_lockup` for remaining seconds. |
| `118` | `LockupNotFound` | No investor lock-up exists for the wallet and key | Triggered by `emergency_unlock` when no lock-up entry exists. |
**Backward compatibility for 107-118**: these twelve codes
are appended after the previously highest code (`106`, `CapTooLow`). Codes
`115` and `116` are reserved for announcement errors; investor lock-up errors
use `117` and `118`. No existing variant was renumbered,
reordered, or reused. `register_alert` reports an unregistered key with
`NotRegistered` (2) and a non-positive target price with `NotPositiveAmount`
(6).

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `119` | `TransferProposalNotFound` | No ownership-transfer proposal has that id | Triggered in [`key_ownership_transfer::read_proposal`](../creator-keys/src/key_ownership_transfer.rs) when the proposal never existed or was already executed or cancelled. |
| `120` | `TransferAlreadyPending` | The key already has a live ownership-transfer proposal | Triggered in [`key_ownership_transfer::propose_transfer`](../creator-keys/src/key_ownership_transfer.rs) when a second proposal is raised while one is still inside its 48h window or already accepted. An expired, never-accepted proposal is replaced instead of rejected. |
| `121` | `TransferWindowExpired` | The proposal was not accepted within 48h | Triggered in [`key_ownership_transfer::accept_transfer`](../creator-keys/src/key_ownership_transfer.rs) when `now >= expires_at` (`proposed_at + 172_800`). |
| `122` | `TransferNotAccepted` | The proposal was executed before the new owner accepted | Triggered in [`key_ownership_transfer::execute_transfer`](../creator-keys/src/key_ownership_transfer.rs) when `accepted_at` is `None`; this is also what an expired, unaccepted proposal reports. |
| `123` | `TransferAlreadyAccepted` | The proposed new owner accepted the proposal twice | Triggered in [`key_ownership_transfer::accept_transfer`](../creator-keys/src/key_ownership_transfer.rs) when `accepted_at` is already set. |

**Backward compatibility for 119-123**: these codes are appended after the
previously highest code (`118`, `LockupNotFound`). No existing variant
was renumbered, reordered, or reused. The ownership-handover flow reuses existing
codes where they already describe the failure: `NotRegistered` (2) for an
unregistered key, `SelfTransfer` (26) for a handover to the wallet that already
manages the key, `Unauthorized` (18) for a caller that is not the current owner,
`TimelockNotElapsed` (74) for execution before the 24h timelock, and `Overflow`
(3) on timestamp arithmetic.

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `124` | `NoDeprecationProposed` | No notice-period deprecation has been proposed for the supplied key | Triggered when attempting to execute or query deprecation for a key without a proposed notice period. |
| `125` | `DeprecationAlreadyProposed` | A notice-period deprecation has already been proposed for the supplied key | Triggered when proposing key deprecation on a key that already has an active deprecation notice. |
| `126` | `DeprecationNoticePeriodActive` | Key deprecation execution was attempted before the notice period elapsed | Triggered in `execute_deprecation` when the current timestamp is earlier than the end of the notice period. |
| `127` | `InvalidNoticePeriod` | The notice period in days is invalid (zero or above protocol ceiling) | Triggered when proposing deprecation with an out-of-range notice period. |
| `128` | `DeprecationAlreadyExecuted` | The key's notice-period deprecation has already been executed | Triggered when attempting an operation on a key whose notice-period deprecation has already finalised. |

**Backward compatibility for 124-128**: these codes are appended after the
previously highest code (`123`, `TransferAlreadyAccepted`). No existing variant
was renumbered, reordered, or reused.

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `129` | `SelfDelegation` | Attempted vote delegation to self | Triggered by `delegate_votes` when `holder == delegate_wallet`. |
| `130` | `AlreadyDelegated` | Key already has an active vote delegation | Triggered by `delegate_votes` when the holder has already delegated voting weight for this key; revoke first to re-delegate. |
| `131` | `NoDelegation` | No active vote delegation found to revoke | Triggered by `revoke_delegation` when the caller has no active delegation for this key. |
| `132` | `CannotReDelegate` | Re-delegation or chained delegation is rejected | Triggered by `delegate_votes` when a delegate tries to delegate their weight or a delegator tries to receive delegation (delegation chain limited to 1 level). |
| `133` | `NotAHolder` | Caller holds zero keys for this creator | Triggered by `delegate_votes` when the caller has no liquid keys for the specified creator key. |

**Backward compatibility for 129-133**: these five codes are appended after the
previously highest code (`128`, `DeprecationAlreadyExecuted`). No existing variant
was renumbered, reordered, or reused. Vote delegation (Issue #1116) reuses
`PollError::Unauthorized` (32) in governance voting when a delegator attempts
to vote directly.

### Atomic swap parity (Issue #1192)

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `138` | `ParityDeviationExceeded` | The two sides of an atomic swap deviate in value by more than the caller's tolerance | Triggered in [`atomic_swap`](../creator-keys/src/lib.rs) when the two sides' values differ by more than `max_parity_deviation_bps` basis points of the larger side; a tolerance of `0` requires an exact match. |

**Backward compatibility for 138**: this code is appended after the previously
highest code (`137`, `InvalidPollOption`). No existing variant was renumbered,
reordered, or reused. The atomic-swap guard reuses existing codes where they
already describe the failure: `SelfTransfer` (26) when both legs name the same
key, `ZeroTransferAmount` (27) for a zero-quantity leg, and `Overflow` (3) on
value arithmetic.

### Key-level freeze / unfreeze (Issue #1174)

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `139` | `KeyFrozen` | The key is frozen and cannot trade | Triggered in every buy, sell and transfer path (including `batch_buy`, `batch_buy_v2`, `batch_sell`, `batch_sell_v2`, `swap`, `transfer_keys`, `batch_transfer_keys` and `reinvest_dividend`) when the key's status is `KeyStatus::Frozen`. |
| `140` | `KeyAlreadyFrozen` | The key is already frozen | Triggered in `freeze` when the key's status is already `KeyStatus::Frozen`. |
| `141` | `KeyNotFrozen` | The key is not frozen | Triggered in `unfreeze` when the key's status is `KeyStatus::Active`. |

**Backward compatibility for 139-141**: these three codes are appended after the
previously highest code (`138`, `ParityDeviationExceeded`). No existing variant
was renumbered, reordered, or reused. `transfer_from` reports the frozen state
through `AllowanceError::KeyFrozen` (12) because that entrypoint returns
`AllowanceError` rather than `ContractError`.

| Code | Variant | Description | Trigger Condition |
| :--- | :--- | :--- | :--- |
| `148` | `CircuitBreakerActive` | Trading for the creator key is suspended by its circuit breaker | Triggered by `swap` when the configured circuit breaker reports the creator key as suspended. |

**Backward compatibility for 148**: this code is appended after the key-retirement
error codes (`142`-`147`). No existing variant was renumbered, reordered, or reused.

---

## `PollError` Reference (Governance Polls)

Defined in [`creator-keys/src/events.rs`](../creator-keys/src/events.rs#L366-L376) as `pub enum PollError`.

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `20` | `NotRegistered` | Poll creation attempted for an unregistered creator address | Triggered in [`create_poll`](../creator-keys/src/events.rs#L464) when creator profile lookup fails. |
| `21` | `Overflow` | Poll counter or vote accumulation integer overflowed | Triggered in [`create_poll`](../creator-keys/src/events.rs#L480) or [`vote_poll`](../creator-keys/src/events.rs#L547) on arithmetic overflow. |
| `22` | `InvalidOptionCount` | Poll options list length is invalid (`< 2` or `> MAX_OPTIONS`) | Triggered in [`validate_poll_options`](../creator-keys/src/events.rs#L435) when options count is out of range. |
| `23` | `QuestionTooLong` | Poll question string exceeds maximum character/byte length | Triggered in [`create_poll`](../creator-keys/src/events.rs#L467) when question string length is too long. |
| `24` | `OptionTooLong` | Poll option text string exceeds maximum character/byte length | Triggered in [`validate_poll_options`](../creator-keys/src/events.rs#L442) when any option text string is too long. |
| `25` | `PollNotFound` | Requested poll ID does not exist for the specified creator | Triggered in [`read_poll`](../creator-keys/src/events.rs#L425) when poll record is missing. |
| `26` | `PollExpired` | Voting attempted at or after the poll's exclusive expiry ledger | Triggered in [`cast_vote`](../creator-keys/src/events.rs#L523) when `current_ledger >= expires_at`. |
| `27` | `NotAHolder` | Voter does not hold any keys for the poll creator (`balance == 0`) | Triggered in [`vote_poll`](../creator-keys/src/events.rs#L532) when voter key balance is zero. |
| `28` | `InvalidOption` | Selected option index is out of bounds for the target poll | Triggered in [`vote_poll`](../creator-keys/src/events.rs#L526) when `option_index >= options.len()`. |
| `29` | `QuorumNotReached` | Proposal close attempted when total voting weight participation is below the creator's configured quorum threshold | Triggered in [`close_poll`](../creator-keys/src/events.rs) when `total_voting_weight * 10_000 < circulating_supply * quorum_bps`. |
| `30` | `QuorumTooHigh` | Quorum threshold basis points exceeds maximum limit (`> 5000` / 50%) | Triggered in [`set_quorum_bps`](../creator-keys/src/lib.rs) when `quorum_bps > 5000`. |
| `31` | `QuorumTooLow` | Quorum threshold basis points is below minimum limit (`< 100` / 1%) | Triggered in [`set_quorum_bps`](../creator-keys/src/lib.rs) when `quorum_bps < 100`. |
| `32` | `Unauthorized` | Caller lacks required creator authorization | Triggered in [`set_quorum_bps`](../creator-keys/src/lib.rs) when caller is not the registered creator. |
| `33` | `AlreadyClosed` | Poll or proposal has already been closed | Triggered in [`close_poll`](../creator-keys/src/events.rs) or [`cast_vote`](../creator-keys/src/events.rs) when `poll.closed == true`. |

---

## `ReputationError` Reference (Creator Reputation)

Defined in [`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs) as `pub enum ReputationError`.

Returned by [`get_reputation`](../creator-keys/src/lib.rs) and
[`apply_governance_violation`](../creator-keys/src/lib.rs).

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `1` | `Overflow` | Arithmetic overflow while accumulating a reputation delta | Triggered when a score update would exceed `i128` bounds. |
| `2` | `NotRegistered` | The creator address is not registered | Triggered when reading or updating reputation for an unknown creator. |
| `3` | `Unauthorized` | The caller is not the protocol admin | Triggered in `apply_governance_violation` when the caller is not the admin. |
| `4` | `NotPositiveAmount` | The supplied violation penalty is not positive | Triggered in `apply_governance_violation` when `penalty <= 0`. |

The zero floor never surfaces as an error: a negative delta that would push the
score below zero saturates at zero instead of reverting.

---

## `AllowanceError` Reference (Key Transfer Allowances)

Defined in [`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs) as `pub enum AllowanceError`.

Returned by [`approve`](../creator-keys/src/lib.rs) and
[`transfer_from`](../creator-keys/src/lib.rs).

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `1` | `Overflow` | Arithmetic overflow while decrementing a balance or allowance | Triggered on `u32` balance or allowance arithmetic overflow. |
| `2` | `ZeroAmount` | The requested transfer amount was zero | Triggered in `transfer_from` when `amount == 0`. |
| `3` | `SelfTransfer` | The spender attempted to transfer to itself | Triggered in `transfer_from` when `from == to`. |
| `4` | `InsufficientBalance` | The owner's live (non-frozen) key balance is smaller than the amount | Triggered in `transfer_from` when the spendable balance is below `amount`. |
| `5` | `InsufficientAllowance` | The spender's approved allowance is smaller than the amount | Triggered in `transfer_from` when the stored allowance is below `amount`. |
| `6` | `NotRegistered` | The creator address is not registered | Triggered when `key_id` has no creator profile. |
| `7` | `ProtocolPaused` | The contract is paused | Triggered in `transfer_from` when the pause flag is set. |
| `8` | `FrozenPosition` | The sender's keys are frozen and cannot be transferred | Triggered when the live balance is reduced below `amount` by frozen keys. |
| `9` | `HoldingCapExceeded` | The recipient would exceed the creator's per-wallet holding cap | Triggered when the post-transfer recipient balance exceeds the cap. |
| `10` | `ZeroAddress` | The recipient address was the zero address | Triggered in `transfer_from` when `to` is the zero address. |
| `11` | `CooldownActive` | The sender is still inside the creator's post-buy cooldown window | Triggered in `transfer_from` when the sender's last buy is within the creator's `cooldown_ledgers`, mirroring `transfer_keys`. |
| `12` | `KeyFrozen` | The key is frozen and cannot be transferred | Triggered in `transfer_from` when the key's status is `KeyStatus::Frozen` (#1174). |

`transfer_from` enforces the same invariants as the direct `transfer_keys`
path, including the cooldown window, so a spender cannot route keys around a
creator's protections.

---

## `SellTaxError` Reference (Sell Tax / Buyback)

Defined in [`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs) as `pub enum SellTaxError`.

Returned by [`set_sell_tax_bps`](../creator-keys/src/lib.rs).

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `1` | `Unauthorized` | The caller is not the creator owning the key | Triggered when `caller != creator`. |
| `2` | `NotRegistered` | The creator address is not registered | Triggered when the creator has no profile. |
| `3` | `TaxExceedsMax` | The requested tax exceeds the protocol ceiling | Triggered when `tax_bps > MAX_SELL_TAX_BPS`. |
| `4` | `Overflow` | Arithmetic overflow while accruing the tax into the buyback pool | Triggered on `i128` buyback balance overflow. |

---

## `EscalationError` Reference (Poll Quorum Escalation)

Defined in [`creator-keys/src/lib.rs`](../creator-keys/src/lib.rs) as `pub enum EscalationError`.

Returned by [`set_escalation_config`](../creator-keys/src/lib.rs),
[`evaluate_poll_escalation`](../creator-keys/src/lib.rs), and
[`get_escalation_status`](../creator-keys/src/lib.rs).

| Code | Name | Description | Trigger Condition |
|:---:|---|---|---|
| `1` | `Unauthorized` | The caller is not the protocol admin | Triggered in `set_escalation_config`. |
| `2` | `PollNotFound` | The poll does not exist for the creator | Triggered when the poll record is missing. |
| `3` | `AlreadyClosed` | The poll has already been closed | Triggered in `evaluate_poll_escalation` when `poll.closed`. |
| `4` | `Overflow` | Arithmetic overflow while extending a deadline | Triggered when `expires_at + extension_ledgers` overflows `u32`. |
| `5` | `TooEarlyToEscalate` | The proposal is not close enough to its deadline to be evaluated | Triggered when the ledger is more than `ESCALATION_EVALUATION_WINDOW_LEDGERS` before the deadline. |
| `6` | `BelowEscalationThreshold` | Participation is not within the escalation threshold of quorum | Triggered when participation is below `threshold_bps` of the quorum requirement, or when quorum was never configured, or when the proposal has already reached quorum. |
| `7` | `MaxExtensionsReached` | The proposal already consumed its maximum number of extensions | Triggered when `extensions_used >= max_extensions`. |
| `8` | `EscalationDisabled` | Quorum escalation is disabled | Triggered when no config is set, or when `max_extensions == 0`. |
| `9` | `InvalidEscalationConfig` | The supplied escalation configuration is invalid | Triggered when a bound in `EscalationConfig` is violated. |
| `10` | `NotRegistered` | The creator address is not registered | Triggered when the creator has no profile. |

---

## Read-Only Quote Error Identifiers

Read-only quote functions defined in [`creator-keys/src/quote_view_errors.rs`](../creator-keys/src/quote_view_errors.rs) return string error identifiers for off-chain calculation paths:

| String Constant | Value | Context |
|---|---|---|
| `ERR_NOT_REGISTERED` | `"not_registered"` | Creator address is not registered |
| `ERR_FEE_CONFIG_NOT_SET` | `"fee_config_not_set"` | Protocol fee configuration has not been set |
| `ERR_OVERFLOW` | `"overflow"` | Quote math overflowed `i128` bounds |
| `ERR_SELL_UNDERFLOW` | `"sell_underflow"` | Sell quote fee subtraction underflowed proceeds |
| `ERR_ZERO_CLAIMABLE` | `"zero_claimable"` | Dividend claimable quote amount is zero |
| `ERR_NO_HOLDERS` | `"no_holders"` | Creator has no key holders |
| `ERR_DIVIDEND_AMOUNT_ZERO` | `"dividend_amount_zero"` | Dividend distribution quote amount is zero |

---

## Soroban Simulation Error Example

When invoking a contract method via standard Soroban RPC (`simulateTransaction`), contract reverts with a `ContractError` return a JSON response containing `Error(Contract, #<code>)`.

Below is a representative example of a `simulateTransaction` RPC response when `buy_key` reverts due to `SlippageExceeded` (`ContractError` Code 16):

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "error": "HostError: Error(Contract, #16)",
    "transactionData": "AAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA...",
    "events": [],
    "minResourceFee": "1000",
    "results": [
      {
        "auth": [],
        "xdr": "AAAAAAGAAAAD"
      }
    ]
  }
}
```

### Parsing Error Codes in Client Applications

In JavaScript/TypeScript using `@stellar/stellar-sdk` or Soroban Client libraries, contract error codes are decoded from simulation or submission results:

```typescript
try {
  const simResult = await server.simulateTransaction(tx);
  if (simResult.error) {
    // Extract numeric code from "Error(Contract, #16)" pattern
    const match = simResult.error.match(/Error\(Contract, #(\d+)\)/);
    if (match) {
      const errorCode = parseInt(match[1], 10);
      console.log(`Contract reverted with error code: ${errorCode}`);
      // Mapping to ContractError enum: 16 -> SlippageExceeded
    }
  }
} catch (err) {
  // Handle network or RPC errors
}
```

---

## Integration Notes & Best Practices

### Authorization and Registration
- `AlreadyRegistered` (Code 1) guards against re-registering an existing creator. Off-chain apps should call `is_registered(creator)` or `get_creator(creator)` prior to registration.
- `NotRegistered` (Code 2) applies to trades, quotes, and management. Callers must register creators prior to key trading.
- `HandleTooShort` (12), `HandleTooLong` (13), and `InvalidHandleCharacter` (14) are deterministic handle validation checks. Validate handles client-side (`/^[a-z0-9_]{3,32}$/`) before submission.
- `DisplayNameEmpty` (40) is checked ahead of (12) and (14): a handle that is empty or entirely ASCII whitespace reports this rather than `HandleTooShort` or `InvalidHandleCharacter`.

### Fees and Pricing
- `FeeConfigNotSet` (7) and `KeyPriceNotSet` (5) are initialization gates. Detect these and inform users that pricing/fees are not yet configured.
- `InvalidFeeConfig` (8) requires `creator_bps + protocol_bps == 10000`.
- `ProtocolFeeExceedsCap` (11) enforces `protocol_bps <= 5000` (50% max protocol share).

### Trading & Slippage
- `InsufficientPayment` (4) applies to buys when payment is less than total price + fees.
- `InsufficientBalance` (9) applies to sells, transfers, and buybacks when caller balance is insufficient.
  Both `batch_sell` and `batch_sell_v2` report (9) when an order asks for more keys than the caller
  holds — including when the excess only appears by summing several orders for the same creator —
  and the whole call is rolled back. `SellUnderflow` (10) stays reserved for arithmetic underflow.
- `SlippageExceeded` (16) indicates market movement between quote generation and execution. Refresh quotes and retry with wider slippage bounds.

### Governance Polls
- Poll errors use numeric codes 20–28 under `PollError`.
- `PollExpired` (26) occurs when voting on a poll past its ledger expiration.
- `NotAHolder` (27) requires non-zero creator key ownership to vote.

---

## Version Stability & ABI Rules

1. **Numeric Stability**: Error codes are fixed contract ABI discriminants.
2. **Safe Extension**: New variants MUST be appended at the end of the `ContractError` enum with the next unused numeric value.
3. **No Reordering**: Never insert error variants mid-enum, reorder existing variants, or re-assign retired numbers.
Generated by `python3 scripts/generate-error-codes.py`; do not edit manually.

| Contract | Enum | Code | Variant | Description | Source |
|---|---|---:|---|---|---|
| `access-control` | `AccessControlError` | 1 | `AlreadyInitialized` | — | `access-control/src/lib.rs` |
| `access-control` | `AccessControlError` | 2 | `NotInitialized` | — | `access-control/src/lib.rs` |
| `access-control` | `AccessControlError` | 3 | `Unauthorized` | — | `access-control/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 1 | `NotFound` | The specified rule ID was not found. | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 2 | `MinRatingOutOfRange` | Minimum rating must be between 100 and 500 (scaled by 100, e.g. 450 = 4.50). | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 3 | `MaxPriceInvalid` | Maximum purchase price must be strictly greater than zero. | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 4 | `MaxPerKeyZero` | Maximum keys per key ID must be strictly greater than zero. | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 5 | `Deactivated` | Cannot update a deactivated rule. | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 6 | `AlreadyInactive` | Rule has already been deactivated. | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 7 | `TooManyRules` | Wallet has reached the maximum allowed registered rules (50). | `auto-invest-registry/src/lib.rs` |
| `auto-invest-registry` | `AutoInvestError` | 8 | `ArithmeticOverflow` | Arithmetic overflow while incrementing rule counter. | `auto-invest-registry/src/lib.rs` |
| `badge-contract` | `BadgeError` | 1 | `AlreadyInitialized` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 2 | `NotInitialized` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 3 | `Unauthorized` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 4 | `BadgeAlreadyEarned` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 5 | `ContractAlreadyAuthorized` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 6 | `ContractNotAuthorized` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 7 | `ArithmeticOverflow` | — | `badge-contract/src/lib.rs` |
| `badge-contract` | `BadgeError` | 8 | `NoAuthorisedContract` | — | `badge-contract/src/lib.rs` |
| `batch-trade-contract` | `Error` | 1 | `TooManyItems` | — | `batch-trade-contract/src/lib.rs` |
| `batch-trade-contract` | `Error` | 2 | `InvalidAmount` | — | `batch-trade-contract/src/lib.rs` |
| `batch-trade-contract` | `Error` | 3 | `SlippageExceeded` | — | `batch-trade-contract/src/lib.rs` |
| `batch-trade-contract` | `Error` | 4 | `Overflow` | — | `batch-trade-contract/src/lib.rs` |
| `batch-trade-contract` | `Error` | 5 | `InvalidMarket` | — | `batch-trade-contract/src/lib.rs` |
| `bounty-board` | `ContractError` | 1 | `AlreadyInitialized` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 2 | `NotInitialized` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 3 | `Unauthorized` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 4 | `InvalidReward` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 5 | `InvalidMaxWinners` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 6 | `InvalidDeadline` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 7 | `BountyNotFound` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 8 | `DeadlinePassed` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 9 | `DeadlineNotReached` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 10 | `NotAHolder` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 11 | `AlreadyActiveSubmission` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 12 | `SubmissionNotFound` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 13 | `NoActiveSubmission` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 14 | `MaxWinnersReached` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 15 | `AlreadyReclaimed` | — | `bounty-board/src/lib.rs` |
| `bounty-board` | `ContractError` | 16 | `Overflow` | — | `bounty-board/src/lib.rs` |
| `circuit-breaker` | `CircuitBreakerError` | 1 | `AlreadyInitialized` | — | `circuit-breaker/src/lib.rs` |
| `circuit-breaker` | `CircuitBreakerError` | 2 | `Unauthorized` | — | `circuit-breaker/src/lib.rs` |
| `circuit-breaker` | `CircuitBreakerError` | 3 | `InvalidThreshold` | — | `circuit-breaker/src/lib.rs` |
| `circuit-breaker` | `CircuitBreakerError` | 4 | `CircuitBreakerActive` | — | `circuit-breaker/src/lib.rs` |
| `circuit-breaker` | `CircuitBreakerError` | 5 | `ArithmeticOverflow` | — | `circuit-breaker/src/lib.rs` |
| `common` | `Error` | 1 | `Reentrant` | — | `common/src/guard.rs` |
| `creator-keys` | `AttestationError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 2 | `AttesterNotSet` | No attester key has been configured. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 3 | `AttesterAlreadySet` | An attester key is already configured; use `rotate_attester`. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 4 | `AttestationExpired` | The attestation is older than [`ATTESTATION_TTL_LEDGERS`]. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 5 | `FutureLedger` | The attested ledger is later than the current ledger. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 6 | `SameAttester` | The new attester key equals the current one. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 2 | `AttesterNotSet` | No attester key has been configured. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 3 | `AttesterAlreadySet` | An attester key is already configured; use `rotate_attester`. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 4 | `AttestationExpired` | The attestation is older than [`ATTESTATION_TTL_LEDGERS`]. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 5 | `FutureLedger` | The attested ledger is later than the current ledger. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `AttestationError` | 6 | `SameAttester` | The new attester key equals the current one. | `creator-keys/src/balance_attestation.rs` |
| `creator-keys` | `EmergencyPauseError` | 1 | `Unauthorized` | The admin set is unset or a signer is not a member of it. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 2 | `InsufficientSigners` | Fewer than the required number of distinct signers were supplied. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 3 | `DuplicateSigner` | The same signer appeared more than once. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 4 | `AlreadyPaused` | `pause_platform` was called while the platform is already paused. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 5 | `NotPaused` | A resume action was attempted while the platform is not paused. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 6 | `ResumeAlreadyQueued` | A resume is already queued. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 7 | `ResumeNotQueued` | `resume_platform` was called without a queued resume. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 8 | `TimelockNotElapsed` | `resume_platform` was called before the 24h timelock elapsed. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `EmergencyPauseError` | 9 | `Overflow` | Arithmetic overflow while computing the resume timestamp. | `creator-keys/src/emergency_pause.rs` |
| `creator-keys` | `PollError` | 20 | `NotRegistered` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 21 | `Overflow` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 22 | `InvalidOptionCount` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 23 | `QuestionTooLong` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 24 | `OptionTooLong` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 25 | `PollNotFound` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 26 | `PollExpired` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 27 | `NotAHolder` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 28 | `InvalidOption` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 29 | `QuorumNotReached` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 30 | `QuorumTooHigh` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 31 | `QuorumTooLow` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 32 | `Unauthorized` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `PollError` | 33 | `AlreadyClosed` | — | `creator-keys/src/events.rs` |
| `creator-keys` | `CircuitBreakerRemoteError` | 1 | `AlreadyInitialized` | — | `creator-keys/src/lib.rs` |
| `creator-keys` | `CircuitBreakerRemoteError` | 2 | `Unauthorized` | — | `creator-keys/src/lib.rs` |
| `creator-keys` | `CircuitBreakerRemoteError` | 3 | `InvalidThreshold` | — | `creator-keys/src/lib.rs` |
| `creator-keys` | `CircuitBreakerRemoteError` | 4 | `CircuitBreakerActive` | — | `creator-keys/src/lib.rs` |
| `creator-keys` | `CircuitBreakerRemoteError` | 5 | `ArithmeticOverflow` | — | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 1 | `EventNotFound` | The event does not exist. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 2 | `EventNotActive` | The current ledger is outside `[start_ledger, end_ledger]`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 3 | `EventClosed` | `close_event` was called on an already closed event. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 4 | `InsufficientBalance` | The holder's available balance is below `min_balance`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 5 | `CapacityExceeded` | The event has reached `max_redemptions`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 6 | `AlreadyRedeemed` | The holder has already redeemed this event. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 7 | `Unauthorized` | The caller is not the key's creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 8 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 1 | `EventNotFound` | The event does not exist. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 2 | `EventNotActive` | The current ledger is outside `[start_ledger, end_ledger]`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 3 | `EventClosed` | `close_event` was called on an already closed event. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 4 | `InsufficientBalance` | The holder's available balance is below `min_balance`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 5 | `CapacityExceeded` | The event has reached `max_redemptions`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 6 | `AlreadyRedeemed` | The holder has already redeemed this event. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 7 | `Unauthorized` | The caller is not the key's creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EventError` | 8 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 1 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 2 | `NotPositiveAmount` | The requested amount (or lock period) was zero. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 3 | `InsufficientBalance` | The holder's liquid (non-staked) balance is smaller than the staked amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 4 | `PositionNotFound` | No staking position exists for the given `(creator, holder, stake_id)`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 5 | `PositionNotLocked` | The position is no longer locked, so `early_unstake` cannot be used. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 6 | `PositionLocked` | The position is still locked, so `claim_stake_reward` cannot be used yet. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 7 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 8 | `ProtocolPaused` | The contract is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 1 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 2 | `NotPositiveAmount` | The requested amount (or lock period) was zero. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 3 | `InsufficientBalance` | The holder's liquid (non-staked) balance is smaller than the staked amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 4 | `PositionNotFound` | No staking position exists for the given `(creator, holder, stake_id)`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 5 | `PositionNotLocked` | The position is no longer locked, so `early_unstake` cannot be used. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 6 | `PositionLocked` | The position is still locked, so `claim_stake_reward` cannot be used yet. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 7 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `StakingError` | 8 | `ProtocolPaused` | The contract is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 1 | `Unauthorized` | The `caller` is not the `creator` owning the key. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 2 | `NoCoCreatorSet` | `remove_co_creator` was called but no co-creator is configured. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 3 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 4 | `AuctionAlreadyStarted` | An auction is already in progress (supply > 0) and cannot be configured or cancelled. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 5 | `NotPositiveAmount` | A price or quantity was zero when a positive value was required. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 6 | `InvalidAuctionConfig` | The auction supply was outside the valid range (1..=10_000). | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 7 | `NoAuctionConfigured` | `cancel_auction` or `buy_key` (auction path) but no auction is configured. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 8 | `AlreadyConfigured` | A one-time key configuration has already been stored. | `creator-keys/src/lib.rs` |
| `creator-keys` | `FeatureError` | 9 | `InvalidCurveMilestones` | Supply slope tiers are empty, too numerous, unsorted, or negative. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 1 | `CooldownActive` | The buyer's last purchase was too recent; the per-key cooldown period has not yet elapsed. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 2 | `CooldownTooLong` | The requested cooldown exceeds the maximum of 720 ledgers (~1 hour). | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 3 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 4 | `CooldownViolation` | A trade (buy or sell) was blocked because the per-wallet trade cooldown window has not yet elapsed since the last trade. The number of seconds remaining is emitted in the accompanying `CooldownViolationEvent`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 5 | `DurationTooLong` | The requested cooldown duration exceeds the allowed maximum of [`MAX_TRADE_COOLDOWN_SECS`]. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 1 | `CooldownActive` | The buyer's last purchase was too recent; the per-key cooldown period has not yet elapsed. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 2 | `CooldownTooLong` | The requested cooldown exceeds the maximum of 720 ledgers (~1 hour). | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 3 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 4 | `CooldownViolation` | A trade (buy or sell) was blocked because the per-wallet trade cooldown window has not yet elapsed since the last trade. The number of seconds remaining is emitted in the accompanying `CooldownViolationEvent`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CooldownError` | 5 | `DurationTooLong` | The requested cooldown duration exceeds the allowed maximum of [`MAX_TRADE_COOLDOWN_SECS`]. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 1 | `Overflow` | Arithmetic overflow while accumulating a reputation delta. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 2 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 3 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 4 | `NotPositiveAmount` | The supplied violation penalty is not positive. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 1 | `Overflow` | Arithmetic overflow while accumulating a reputation delta. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 2 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 3 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `ReputationError` | 4 | `NotPositiveAmount` | The supplied violation penalty is not positive. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 1 | `Overflow` | Arithmetic overflow while decrementing a balance or allowance. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 2 | `ZeroAmount` | The requested transfer amount was zero. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 3 | `SelfTransfer` | The spender attempted to transfer to itself. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 4 | `InsufficientBalance` | The owner's live (non-frozen) key balance is smaller than the amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 5 | `InsufficientAllowance` | The spender's approved allowance is smaller than the amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 6 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 7 | `ProtocolPaused` | The contract is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 8 | `FrozenPosition` | The sender's keys are frozen and cannot be transferred. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 9 | `HoldingCapExceeded` | The recipient would exceed the creator's per-wallet holding cap. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 10 | `ZeroAddress` | The spender address was the zero address. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 11 | `CooldownActive` | The sender is still inside the creator's post-buy cooldown window. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 12 | `KeyFrozen` | The key is frozen, so the transfer is rejected. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 13 | `CallbackInProgress` | A receiver callback is in progress, so a nested transfer is rejected. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 1 | `Overflow` | Arithmetic overflow while decrementing a balance or allowance. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 2 | `ZeroAmount` | The requested transfer amount was zero. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 3 | `SelfTransfer` | The spender attempted to transfer to itself. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 4 | `InsufficientBalance` | The owner's live (non-frozen) key balance is smaller than the amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 5 | `InsufficientAllowance` | The spender's approved allowance is smaller than the amount. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 6 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 7 | `ProtocolPaused` | The contract is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 8 | `FrozenPosition` | The sender's keys are frozen and cannot be transferred. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 9 | `HoldingCapExceeded` | The recipient would exceed the creator's per-wallet holding cap. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 10 | `ZeroAddress` | The spender address was the zero address. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 11 | `CooldownActive` | The sender is still inside the creator's post-buy cooldown window. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 12 | `KeyFrozen` | The key is frozen, so the transfer is rejected. | `creator-keys/src/lib.rs` |
| `creator-keys` | `AllowanceError` | 13 | `CallbackInProgress` | A receiver callback is in progress, so a nested transfer is rejected. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 1 | `Unauthorized` | The caller is not the creator owning the key. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 2 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 3 | `TaxExceedsMax` | The requested tax exceeds the protocol ceiling (`MAX_SELL_TAX_BPS`). | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 4 | `Overflow` | Arithmetic overflow while accruing the tax into the buyback pool. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 1 | `Unauthorized` | The caller is not the creator owning the key. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 2 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 3 | `TaxExceedsMax` | The requested tax exceeds the protocol ceiling (`MAX_SELL_TAX_BPS`). | `creator-keys/src/lib.rs` |
| `creator-keys` | `SellTaxError` | 4 | `Overflow` | Arithmetic overflow while accruing the tax into the buyback pool. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 2 | `PollNotFound` | The poll does not exist for the creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 3 | `AlreadyClosed` | The poll has already been closed. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 4 | `Overflow` | Arithmetic overflow while extending a deadline. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 5 | `TooEarlyToEscalate` | The proposal is not close enough to its deadline to be evaluated. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 6 | `BelowEscalationThreshold` | Participation is not within the escalation threshold of quorum. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 7 | `MaxExtensionsReached` | The proposal already consumed its maximum number of extensions. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 8 | `EscalationDisabled` | Quorum escalation is disabled because no config is set. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 9 | `InvalidEscalationConfig` | The supplied escalation configuration is invalid. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 10 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 2 | `PollNotFound` | The poll does not exist for the creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 3 | `AlreadyClosed` | The poll has already been closed. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 4 | `Overflow` | Arithmetic overflow while extending a deadline. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 5 | `TooEarlyToEscalate` | The proposal is not close enough to its deadline to be evaluated. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 6 | `BelowEscalationThreshold` | Participation is not within the escalation threshold of quorum. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 7 | `MaxExtensionsReached` | The proposal already consumed its maximum number of extensions. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 8 | `EscalationDisabled` | Quorum escalation is disabled because no config is set. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 9 | `InvalidEscalationConfig` | The supplied escalation configuration is invalid. | `creator-keys/src/lib.rs` |
| `creator-keys` | `EscalationError` | 10 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 1 | `InvalidMilestoneCount` | Milestones vector is empty or exceeds the maximum of 5. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 2 | `ThresholdNotAscending` | Supply thresholds must be strictly ascending. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 3 | `InvalidExponent` | Exponent must be in the range 1..=5. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 4 | `NotRegistered` | The creator address is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 5 | `Overflow` | Arithmetic overflow occurred during curve calculation. | `creator-keys/src/lib.rs` |
| `creator-keys` | `CurveConfigError` | 6 | `CurveAlreadyActive` | The curve is already in use: keys have been sold, so the configuration can no longer change and would reprice existing holdings. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 1 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 2 | `InvalidScore` | The score is outside the accepted range (1â€“5). | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 3 | `NotAHolder` | The rater holds zero keys for this creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 4 | `AlreadyRated` | The wallet has already rated during the current settlement epoch. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 5 | `InsufficientBalance` | No live key balance is held by the rater. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 6 | `InvalidScoreRange` | The score must be between zero and one hundred. | `creator-keys/src/lib.rs` |
| `creator-keys` | `RatingError` | 7 | `Overflow` | A rating accumulator exceeded its representable range. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 1 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 2 | `BelowPriceFloor` | The discounted price is below the minimum price floor. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 3 | `BundleExpired` | The bundle has expired. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 4 | `BundleNotFound` | The bundle was not found. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 5 | `EmptyBundle` | The bundle entry list is empty. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 6 | `InsufficientBalance` | The buyer has insufficient balance. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 7 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 8 | `Unauthorized` | The caller is not the bundle creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BundleError` | 9 | `ProtocolPaused` | The protocol is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 1 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 2 | `BelowMinimumBond` | The bond amount is below the configured minimum. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 3 | `BondNotFound` | No bond has been staked for this creator. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 4 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 5 | `Overflow` | Arithmetic overflow. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 6 | `NotPositiveAmount` | The bond amount is not positive. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 7 | `TokenNotConfigured` | No XLM Stellar Asset Contract has been configured. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 8 | `TokenAlreadyConfigured` | The XLM token address can only be configured once. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 9 | `AlreadyDeposited` | The creator has already deposited a bond. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 10 | `InvalidSlashBps` | The slash basis points are outside `1..=10_000`. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 11 | `NotDeprecated` | The key has not completed deprecation. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 12 | `TreasuryNotConfigured` | No treasury address has been configured for slashed XLM. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 13 | `AlreadyTrading` | A key has already traded and can no longer make its initial bond deposit. | `creator-keys/src/lib.rs` |
| `creator-keys` | `BondError` | 14 | `UnsupportedToken` | Token transfer received an unexpected amount or token is not allowlisted. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 1 | `NotRegistered` | The creator is not registered. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 2 | `InsufficientBalance` | One side has insufficient liquid balance. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 3 | `FrozenPosition` | One wallet's position is frozen. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 4 | `Overflow` | Arithmetic overflow in fee calculation. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 5 | `ProtocolPaused` | The protocol is paused. | `creator-keys/src/lib.rs` |
| `creator-keys` | `SwapError` | 6 | `ZeroAmount` | Swap amount is zero. | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 1 | `TradeLimitExceeded` | The swap amount exceeded the configured per-key buy or sell limit. | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 2 | `LimitTooHigh` | The requested trade limit is above the allowed ceiling ([`MAX_TRADE_LIMIT`]). | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 3 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 1 | `TradeLimitExceeded` | The swap amount exceeded the configured per-key buy or sell limit. | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 2 | `LimitTooHigh` | The requested trade limit is above the allowed ceiling ([`MAX_TRADE_LIMIT`]). | `creator-keys/src/lib.rs` |
| `creator-keys` | `TradeLimitError` | 3 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/lib.rs` |
| `creator-keys` | `LpRewardError` | 1 | `NotPositiveAmount` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 2 | `PositionNotFound` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 3 | `Unauthorized` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 4 | `NoRewardsPending` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 5 | `ZeroLiquidityPool` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 6 | `PositionAlreadyClosed` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 7 | `ArithmeticOverflow` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `LpRewardError` | 8 | `RateOutOfBounds` | — | `creator-keys/src/lp_reward.rs` |
| `creator-keys` | `ProxyError` | 1 | `AlreadyInitialized` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 2 | `NotInitialized` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 3 | `Unauthorized` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 4 | `InvalidInterface` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 5 | `ContractPaused` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 6 | `NoPendingUpgrade` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `ProxyError` | 7 | `TimelockActive` | — | `creator-keys/src/proxy.rs` |
| `creator-keys` | `SubscriptionTierError` | 1 | `NotRegistered` | The key has not been registered. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `SubscriptionTierError` | 2 | `InvalidFee` | The per-period fee is negative. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `SubscriptionTierError` | 3 | `InvalidPeriod` | The period length is zero seconds. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `SubscriptionTierError` | 4 | `TierAlreadyExists` | A tier already exists for this `(key_id, tier_id)`. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `SubscriptionTierError` | 5 | `TierNotFound` | No tier is configured for this `(key_id, tier_id)`. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `SubscriptionTierError` | 6 | `Overflow` | Arithmetic overflow while storing or extending an expiry. | `creator-keys/src/subscription_tiers.rs` |
| `creator-keys` | `RescueError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 2 | `NotRescuable` | The requested amount exceeds the token's untracked surplus. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 3 | `NotPositiveAmount` | The amount or threshold was not positive. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 4 | `Overflow` | Arithmetic overflow or underflow in the tracked-balance ledger. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 5 | `TimelockRequired` | The amount is above the timelock threshold and no matching rescue is queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 6 | `TimelockNotElapsed` | A matching rescue is queued but its timelock delay has not elapsed. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 7 | `AlreadyQueued` | A matching rescue is already queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 8 | `NotQueued` | No matching rescue is queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 9 | `TrackedBalanceViolated` | The transfer would have left the contract holding less than its tracked balance. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 1 | `Unauthorized` | The caller is not the protocol admin. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 2 | `NotRescuable` | The requested amount exceeds the token's untracked surplus. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 3 | `NotPositiveAmount` | The amount or threshold was not positive. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 4 | `Overflow` | Arithmetic overflow or underflow in the tracked-balance ledger. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 5 | `TimelockRequired` | The amount is above the timelock threshold and no matching rescue is queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 6 | `TimelockNotElapsed` | A matching rescue is queued but its timelock delay has not elapsed. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 7 | `AlreadyQueued` | A matching rescue is already queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 8 | `NotQueued` | No matching rescue is queued. | `creator-keys/src/token_rescue.rs` |
| `creator-keys` | `RescueError` | 9 | `TrackedBalanceViolated` | The transfer would have left the contract holding less than its tracked balance. | `creator-keys/src/token_rescue.rs` |
| `creator-keys-factory` | `FactoryError` | 1 | `AlreadyInitialised` | — | `creator-keys-factory/src/lib.rs` |
| `creator-keys-factory` | `FactoryError` | 2 | `NotInitialised` | — | `creator-keys-factory/src/lib.rs` |
| `creator-keys-factory` | `FactoryError` | 3 | `Unauthorized` | — | `creator-keys-factory/src/lib.rs` |
| `creator-keys-factory` | `FactoryError` | 4 | `InvalidConfig` | — | `creator-keys-factory/src/lib.rs` |
| `creator-keys-factory` | `FactoryError` | 5 | `InitialisationFailed` | — | `creator-keys-factory/src/lib.rs` |
| `creator-penalty` | `Error` | 1 | `AlreadyInitialized` | Contract has already been initialized. | `creator-penalty/src/lib.rs` |
| `creator-penalty` | `Error` | 2 | `Unauthorized` | Caller is not authorized to perform this action. | `creator-penalty/src/lib.rs` |
| `creator-penalty` | `Error` | 3 | `InvalidAmount` | Penalty amount must be greater than zero. | `creator-penalty/src/lib.rs` |
| `creator-penalty` | `Error` | 4 | `NotFound` | Creator or slash record not found. | `creator-penalty/src/lib.rs` |
| `creator-penalty` | `Error` | 5 | `AlreadySlashed` | Creator has already been slashed for this violation. | `creator-penalty/src/lib.rs` |
| `dividend-contract` | `DividendError` | 1 | `NotInitialized` | `initialize` was never called, or the snapshot id does not exist. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 2 | `AlreadyInitialized` | `initialize` was called a second time. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 3 | `Unauthorized` | The caller is not the creator owning the key (or not the snapshot's creator). | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 4 | `NotPositiveAmount` | A supplied amount was zero or negative where a positive value is required. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 5 | `SnapshotNotFound` | No snapshot with that id exists. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 6 | `AlreadyClaimed` | The holder already claimed this snapshot; each snapshot is claimable once. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 7 | `NothingToClaim` | The caller has nothing to claim from the snapshot (zero balance, no funding, or not part of the snapshot). | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 8 | `NoKeyHolders` | The key has no recorded holders, so a snapshot would be empty. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 9 | `HolderLimitExceeded` | The key's holder registry is larger than [`MAX_SNAPSHOT_HOLDERS`]. | `dividend-contract/src/lib.rs` |
| `dividend-contract` | `DividendError` | 10 | `Overflow` | Arithmetic overflow while accumulating balances or amounts. | `dividend-contract/src/lib.rs` |
| `fee-discount-contract` | `Error` | 1 | `AlreadyInitialized` | — | `fee-discount-contract/src/lib.rs` |
| `fee-discount-contract` | `Error` | 2 | `Unauthorized` | — | `fee-discount-contract/src/lib.rs` |
| `fee-discount-contract` | `Error` | 3 | `InvalidTier` | — | `fee-discount-contract/src/lib.rs` |
| `fee-discount-contract` | `Error` | 4 | `Overflow` | — | `fee-discount-contract/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 1 | `Unauthorized` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 2 | `InvalidAmount` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 3 | `CapExceeded` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 4 | `NoTrigger` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 5 | `Expired` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 6 | `AlreadyClaimed` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 7 | `ReserveViolation` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 8 | `InvalidPrice` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 9 | `KeyPriceNotSet` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 10 | `InvalidThresholdBps` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-insurance-pool` | `Error` | 11 | `PriceAboveThreshold` | — | `holder-insurance-pool/src/lib.rs` |
| `holder-milestones` | `ContractError` | 1 | `AdminNotSet` | Admin address has not been set. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 2 | `Unauthorised` | Caller is not the admin. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 3 | `InvalidMilestoneIndex` | milestone_index is ≥ MILESTONE_COUNT. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 4 | `ScheduleNotFound` | The milestone schedule for this key has not been configured. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 5 | `HoldingNotStarted` | The holder has no recorded entry timestamp for this key. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 6 | `DurationNotMet` | The holder has not yet held for the required duration. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 7 | `AlreadyClaimed` | This milestone has already been claimed by the wallet. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 8 | `Overflow` | Arithmetic overflow. | `holder-milestones/src/lib.rs` |
| `holder-milestones` | `ContractError` | 9 | `InvalidSchedule` | A milestone schedule with invalid durations was supplied (must be strictly ascending). | `holder-milestones/src/lib.rs` |
| `holder-rewards` | `ContractError` | 1 | `AlreadyInitialized` | Contract has already been initialized. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 2 | `NotInitialized` | Contract has not been initialized. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 3 | `Unauthorized` | Caller is neither the key creator nor the admin. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 4 | `NotPositiveAmount` | `total_amount` is not greater than zero. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 5 | `AirdropNotFound` | No airdrop exists with the given id. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 6 | `AlreadyClaimed` | The wallet has already claimed this airdrop. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 7 | `NoAllocation` | The wallet held no keys at the snapshot block and can claim nothing. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 8 | `HolderLimitExceeded` | The key has more non-zero holders than [`MAX_AIRDROP_HOLDERS`]. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 9 | `Overflow` | Arithmetic overflow. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 10 | `NoHolders` | The key had no holders with a non-zero balance at the snapshot block. | `holder-rewards/src/lib.rs` |
| `holder-rewards` | `ContractError` | 11 | `UnsupportedToken` | Token transfer received an unexpected amount or token is not allowlisted. | `holder-rewards/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 1 | `AlreadyInitialized` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 2 | `NotInitialized` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 3 | `Unauthorized` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 4 | `InvalidAmount` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 5 | `BondTooLow` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 6 | `AlreadyRegistered` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 7 | `NotRegistered` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 8 | `UnbondingInProgress` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 9 | `UnbondingNotReady` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 10 | `InsufficientBond` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 11 | `NoRewardPool` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 12 | `NoSuccessfulActions` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 13 | `AlreadyRewarded` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 14 | `ArithmeticOverflow` | — | `keeper-registry/src/lib.rs` |
| `keeper-registry` | `KeeperRegistryError` | 15 | `InvalidConfiguration` | — | `keeper-registry/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 1 | `SnapshotExists` | A snapshot for this key and date already exists. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 2 | `SnapshotNotFound` | No snapshot was found for this key and date. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 3 | `InvalidRange` | `from_date` is strictly greater than `to_date`. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 4 | `RangeTooLarge` | Requested date range span exceeds [`MAX_SNAPSHOT_RANGE_DAYS`]. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 5 | `AlreadyInitialized` | Contract is already initialized. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 6 | `NotInitialized` | Contract has not been initialized with the creator-keys address. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 7 | `MetricFetchFailed` | Cross-contract metric fetch failed or metric source returned an error. | `key-analytics/src/lib.rs` |
| `key-analytics` | `AnalyticsSnapshotError` | 8 | `ArithmeticOverflow` | Arithmetic overflow occurred while computing market capitalization. | `key-analytics/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 1 | `AlreadyInitialised` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 2 | `NotInitialised` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 3 | `Unauthorized` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 4 | `AlreadyRegistered` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 5 | `KeyNotRegistered` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 6 | `NotPositiveAmount` | — | `key-discovery-registry/src/lib.rs` |
| `key-discovery-registry` | `DiscoveryError` | 7 | `ArithmeticOverflow` | — | `key-discovery-registry/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 19 | `NoDividendClaimable` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 20 | `ZeroDistributionAmount` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 21 | `NoKeyHolders` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 23 | `AlreadyClaimed` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 3 | `Overflow` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 41 | `DeadlinePassed` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 45 | `ProposalNotFound` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 71 | `SnapshotNotFound` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 74 | `TimelockNotElapsed` | — | `key-dividend-contract/src/lib.rs` |
| `key-dividend-contract` | `KeyDividendError` | 200 | `UnsupportedToken` | — | `key-dividend-contract/src/lib.rs` |
| `key-health-score` | `HealthScoreError` | 1 | `AlreadyInitialized` | — | `key-health-score/src/lib.rs` |
| `key-health-score` | `HealthScoreError` | 2 | `Unauthorized` | — | `key-health-score/src/lib.rs` |
| `key-health-score` | `HealthScoreError` | 3 | `InvalidWeights` | — | `key-health-score/src/lib.rs` |
| `key-health-score` | `HealthScoreError` | 4 | `InsufficientHealth` | — | `key-health-score/src/lib.rs` |
| `key-health-score` | `HealthScoreError` | 5 | `ArithmeticOverflow` | — | `key-health-score/src/lib.rs` |
| `key-insurance` | `ContractError` | 1 | `InvalidCoverageAmount` | coverage_amount must be > 0. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 2 | `InvalidThresholdBps` | threshold_bps must be > 0 and < BPS_MAX. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 3 | `PolicyAlreadyExists` | An active policy already exists for this (wallet, key_id) pair. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 4 | `PolicyNotFound` | No active policy found for this (wallet, key_id) pair. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 5 | `PolicyExpired` | The policy has expired. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 6 | `PriceAboveThreshold` | Current price is at or above the threshold; payout not triggered. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 7 | `Overflow` | Arithmetic overflow during premium or payout calculation. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 8 | `InvalidPrice` | The oracle price must be > 0. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 9 | `AdminNotSet` | Admin address has not been set. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 10 | `Unauthorised` | Caller is not the admin. | `key-insurance/src/lib.rs` |
| `key-insurance` | `ContractError` | 11 | `KeyPriceNotSet` | Key price has not been set via set_key_price. | `key-insurance/src/lib.rs` |
| `key-liquidity-depth` | `LiquidityDepthError` | 1 | `InvalidPrice` | Price must be strictly positive (> 0). | `key-liquidity-depth/src/lib.rs` |
| `key-liquidity-depth` | `LiquidityDepthError` | 2 | `InvalidAmount` | Amount must be strictly positive (> 0). | `key-liquidity-depth/src/lib.rs` |
| `key-liquidity-depth` | `LiquidityDepthError` | 3 | `PriceLevelNotFound` | Price level was not found when attempting to cancel depth. | `key-liquidity-depth/src/lib.rs` |
| `key-liquidity-depth` | `LiquidityDepthError` | 4 | `InsufficientDepth` | Cancellation amount exceeds the available depth volume at the price level. | `key-liquidity-depth/src/lib.rs` |
| `key-liquidity-depth` | `LiquidityDepthError` | 5 | `ArithmeticOverflow` | Arithmetic overflow in volume calculation. | `key-liquidity-depth/src/lib.rs` |
| `key-reputation` | `ContractError` | 1 | `Unauthorised` | Caller is not in the authorised-callers set. | `key-reputation/src/lib.rs` |
| `key-reputation` | `ContractError` | 2 | `MetricOutOfRange` | A metric value was outside the accepted 0–1000 range. | `key-reputation/src/lib.rs` |
| `key-reputation` | `ContractError` | 3 | `UnknownMetric` | The requested metric type discriminant is unknown. | `key-reputation/src/lib.rs` |
| `key-reputation` | `ContractError` | 4 | `WeightOverflow` | A weight update would push the total weight beyond 10_000 bps. | `key-reputation/src/lib.rs` |
| `key-reputation` | `ContractError` | 5 | `AdminNotSet` | Admin address has not been set. | `key-reputation/src/lib.rs` |
| `key-reputation` | `ContractError` | 6 | `Overflow` | Arithmetic overflow during score computation. | `key-reputation/src/lib.rs` |
| `key-spotlight` | `ContractError` | 1 | `AdminNotSet` | Admin address has not been set. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 2 | `Unauthorised` | Caller is not the admin. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 3 | `BidTooLow` | bid_amount is below the minimum or not greater than the current leader. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 4 | `InvalidDuration` | duration_days is zero or exceeds MAX_DURATION_DAYS. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 5 | `StartTimeInPast` | start_time is in the past. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 6 | `TreasuryNotSet` | Treasury address has not been set. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 7 | `Overflow` | Arithmetic overflow. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 8 | `SlotAlreadyStarted` | The slot has already started; no more bids accepted. | `key-spotlight/src/lib.rs` |
| `key-spotlight` | `ContractError` | 9 | `NoActiveSpotlight` | No spotlight is currently active. | `key-spotlight/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 1 | `NotPositiveAmount` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 2 | `InvalidEpochs` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 3 | `StakeNotFound` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 4 | `EpochNotComplete` | The stake's lock period (or the epoch being distributed) has not ended. | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 5 | `StakeAlreadyClosed` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 6 | `AlreadyInitialized` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 7 | `NotInitialized` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 8 | `EpochEnded` | The epoch being funded has already ended. | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 9 | `EpochAlreadyDistributed` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 10 | `ArithmeticOverflow` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 11 | `InvalidEpochDuration` | — | `key-staking-contract/src/lib.rs` |
| `key-staking-contract` | `KeyStakingError` | 12 | `UnbondingNotReady` | — | `key-staking-contract/src/lib.rs` |
| `launch-auction` | `AuctionError` | 1 | `BelowMinimum` | Bid amount is below the auction's minimum required bid. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 2 | `AuctionNotFound` | Specified auction was not found. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 3 | `AuctionExpired` | Auction has closed and no longer accepts bids. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 4 | `AuctionNotClosed` | Auction duration has not ended; cannot settle before close. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 5 | `AlreadySettled` | Auction has already been settled. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 6 | `Unauthorized` | Caller is not authorized to perform this operation. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 7 | `InvalidSupply` | Supply must be strictly greater than zero. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 8 | `InvalidDuration` | Auction duration must be strictly greater than zero. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 9 | `InvalidMinBid` | Minimum bid must be strictly greater than zero. | `launch-auction/src/lib.rs` |
| `launch-auction` | `AuctionError` | 10 | `ArithmeticOverflow` | A bid, escrow, auction counter, or settlement total overflowed. | `launch-auction/src/lib.rs` |
| `leaderboard-contract` | `Error` | 1 | `AlreadyInitialized` | — | `leaderboard-contract/src/lib.rs` |
| `leaderboard-contract` | `Error` | 2 | `Unauthorized` | — | `leaderboard-contract/src/lib.rs` |
| `leaderboard-contract` | `Error` | 3 | `InvalidLimit` | — | `leaderboard-contract/src/lib.rs` |
| `leaderboard-contract` | `Error` | 4 | `InvalidScore` | — | `leaderboard-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 1 | `NotPositiveAmount` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 2 | `PositionNotFound` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 3 | `Unauthorized` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 4 | `NoRewardsPending` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 5 | `ZeroLiquidityPool` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 6 | `PositionAlreadyClosed` | — | `lp-reward-contract/src/lib.rs` |
| `lp-reward-contract` | `LpRewardError` | 7 | `ArithmeticOverflow` | — | `lp-reward-contract/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 1 | `AlreadyInitialized` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 2 | `NotInitialized` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 3 | `Unauthorized` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 4 | `InvalidSignerSet` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 5 | `ProposalNotFound` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 6 | `AlreadyVoted` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 7 | `ProposalRejected` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 8 | `ThresholdNotReached` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 9 | `AlreadyExecuted` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 10 | `InvalidAction` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 11 | `TimelockActive` | — | `multisig-admin/src/lib.rs` |
| `multisig-admin` | `MultisigError` | 12 | `NoPendingUpdate` | — | `multisig-admin/src/lib.rs` |
| `nonce-registry` | `NonceRegistryError` | 1 | `NonceAlreadyUsed` | The nonce has already been consumed for this wallet. | `nonce-registry/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 1 | `AlreadyInitialized` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 2 | `Unauthorized` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 3 | `InvalidAttestation` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 4 | `WalletAlreadyLinked` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 5 | `MaxWalletsReached` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 6 | `CooldownActive` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 7 | `UnverifiedWallet` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 8 | `CapExceeded` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 9 | `AttestationExpired` | — | `personhood-hook/src/lib.rs` |
| `personhood-hook` | `PersonhoodError` | 10 | `ArithmeticOverflow` | — | `personhood-hook/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 1 | `AlreadyInitialized` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 2 | `NotInitialized` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 3 | `Unauthorized` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 4 | `AlreadyOpen` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 5 | `SaleNotFound` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 6 | `InvalidConfiguration` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 7 | `InvalidAmount` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 8 | `ReservationClosed` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 9 | `ReservationExists` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 10 | `NoReservation` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 11 | `CapacityExceeded` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 12 | `WalletCapExceeded` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 13 | `LaunchNotConfigured` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 14 | `ConversionNotOpen` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 15 | `ConversionWindowClosed` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 16 | `InsufficientKeys` | — | `presale-reservations/src/lib.rs` |
| `presale-reservations` | `ReservationError` | 17 | `ArithmeticOverflow` | — | `presale-reservations/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 1 | `AlreadyInitialized` | — | `protocol-fee-contract/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 2 | `Unauthorized` | — | `protocol-fee-contract/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 3 | `InvalidSplit` | — | `protocol-fee-contract/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 4 | `InvalidAmount` | — | `protocol-fee-contract/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 5 | `ArithmeticOverflow` | — | `protocol-fee-contract/src/lib.rs` |
| `protocol-fee-contract` | `FeeError` | 6 | `Deprecated` | — | `protocol-fee-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 1 | `AlreadyInitialized` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 2 | `Unauthorized` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 3 | `InvalidScore` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 4 | `NotAHolder` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 5 | `AlreadyRated` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 6 | `NotRated` | — | `rating-contract/src/lib.rs` |
| `rating-contract` | `RatingError` | 7 | `ArithmeticOverflow` | — | `rating-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 1 | `AlreadyInitialised` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 2 | `Unauthorized` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 3 | `InvalidRate` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 4 | `InvalidThreshold` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 5 | `NotPositiveAmount` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 6 | `ArithmeticOverflow` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 7 | `NoRewardsPending` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 8 | `SelfReferral` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 9 | `ReferralAlreadyRegistered` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 10 | `InvalidFeeAmount` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 11 | `CyclicReferral` | — | `referral-contract/src/lib.rs` |
| `referral-contract` | `ContractError` | 12 | `InvalidReferralConfig` | — | `referral-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 1 | `AlreadyInitialized` | — | `reserve-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 2 | `NotInitialized` | — | `reserve-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 3 | `NotPositiveAmount` | — | `reserve-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 4 | `ArithmeticOverflow` | — | `reserve-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 5 | `InsufficientReserve` | — | `reserve-contract/src/lib.rs` |
| `reserve-contract` | `ReserveError` | 6 | `ExceedsDeploymentCap` | — | `reserve-contract/src/lib.rs` |
| `safe-mode-contract` | `Error` | 1 | `NotInitialized` | — | `safe-mode-contract/src/lib.rs` |
| `safe-mode-contract` | `Error` | 2 | `Unauthorized` | — | `safe-mode-contract/src/lib.rs` |
| `safe-mode-contract` | `Error` | 3 | `SafeMode` | — | `safe-mode-contract/src/lib.rs` |
| `safe-mode-contract` | `Error` | 4 | `Paused` | — | `safe-mode-contract/src/lib.rs` |
| `safe-mode-contract` | `Error` | 5 | `Timelock` | — | `safe-mode-contract/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 1 | `Unauthorized` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 2 | `NotFound` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 3 | `Phase` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 4 | `InvalidCommitment` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 5 | `AlreadySettled` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 6 | `InvalidBid` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 7 | `BidNotFound` | — | `sealed-launch-auction/src/lib.rs` |
| `sealed-launch-auction` | `Error` | 8 | `ArithmeticOverflow` | — | `sealed-launch-auction/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 1 | `AlreadyInitialized` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 2 | `NotInitialized` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 3 | `Unauthorized` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 4 | `CampaignNotFound` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 5 | `InvalidTimeWindow` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 6 | `CampaignActive` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 7 | `NotQualified` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 8 | `AlreadyClaimed` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 9 | `InvalidCriteria` | — | `seasonal-rewards/src/lib.rs` |
| `seasonal-rewards` | `SeasonalError` | 10 | `ArithmeticOverflow` | — | `seasonal-rewards/src/lib.rs` |
| `session-nonce` | `SessionNonceError` | 1 | `NonceAlreadyUsed` | The supplied nonce is not the wallet's current nonce: it was already consumed (replay) or is ahead of the counter (out of order). | `session-nonce/src/lib.rs` |
| `session-nonce` | `SessionNonceError` | 2 | `NonceOverflow` | The wallet's nonce counter cannot be incremented further. | `session-nonce/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 1 | `AlreadyInitialized` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 2 | `NotInitialized` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 3 | `Unauthorized` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 4 | `InvalidConfiguration` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 5 | `InvalidAmount` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 6 | `InvalidSide` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 7 | `QuoterNotConfigured` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 8 | `QuoterNotApproved` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 9 | `Expired` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 10 | `NonceUsed` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 11 | `NotionalLimitExceeded` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 12 | `PriceDeviationTooHigh` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 13 | `InsufficientInventory` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 14 | `QuoteMismatch` | — | `signed-quote-execution/src/lib.rs` |
| `signed-quote-execution` | `QuoteError` | 15 | `ArithmeticOverflow` | — | `signed-quote-execution/src/lib.rs` |
| `social-metadata-contract` | `Error` | 1 | `AlreadyInitialized` | — | `social-metadata-contract/src/lib.rs` |
| `social-metadata-contract` | `Error` | 2 | `Unauthorized` | — | `social-metadata-contract/src/lib.rs` |
| `social-metadata-contract` | `Error` | 3 | `NameTooLong` | — | `social-metadata-contract/src/lib.rs` |
| `social-metadata-contract` | `Error` | 4 | `MissingKey` | — | `social-metadata-contract/src/lib.rs` |
| `sponsored-transactions` | `Error` | 1 | `AlreadyInitialized` | Contract has already been initialized. | `sponsored-transactions/src/lib.rs` |
| `sponsored-transactions` | `Error` | 2 | `Unauthorized` | Caller is not authorized to perform this action. | `sponsored-transactions/src/lib.rs` |
| `sponsored-transactions` | `Error` | 3 | `NonceUsed` | Transaction nonce has already been used. | `sponsored-transactions/src/lib.rs` |
| `sponsored-transactions` | `Error` | 4 | `Expired` | Sponsored transaction has expired. | `sponsored-transactions/src/lib.rs` |
| `sponsored-transactions` | `Error` | 5 | `InvalidFee` | Fee amount is invalid or below the required minimum. | `sponsored-transactions/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 1 | `AlreadyInitialized` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 2 | `Unauthorized` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 3 | `RecordActive` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 4 | `RecordNotFound` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 5 | `InsufficientFund` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 6 | `ReferencedBySnapshot` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 7 | `ReferencedByClaim` | — | `storage-cleanup/src/lib.rs` |
| `storage-cleanup` | `CleanupError` | 8 | `ArithmeticOverflow` | — | `storage-cleanup/src/lib.rs` |
| `subscription-contract` | `ContractError` | 1 | `NotPositiveDuration` | — | `subscription-contract/src/lib.rs` |
| `subscription-contract` | `ContractError` | 2 | `SubscriptionNotFound` | — | `subscription-contract/src/lib.rs` |
| `subscription-contract` | `ContractError` | 3 | `ArithmeticOverflow` | — | `subscription-contract/src/lib.rs` |
| `timelock` | `TimelockError` | 1 | `AlreadyInitialized` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 2 | `NotInitialized` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 3 | `Unauthorized` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 4 | `MinDelayNotMet` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 5 | `TimeRemaining` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 6 | `ActionNotFound` | — | `timelock/src/lib.rs` |
| `timelock` | `TimelockError` | 7 | `InvalidDelay` | — | `timelock/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 1 | `AlreadyInitialized` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 2 | `NotInitialized` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 3 | `Unauthorized` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 4 | `InvalidAmount` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 5 | `InvalidSplit` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 6 | `ArithmeticOverflow` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 7 | `InsufficientBalance` | — | `treasury-contract/src/lib.rs` |
| `treasury-contract` | `TreasuryError` | 8 | `LengthMismatch` | — | `treasury-contract/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 1 | `AlreadyInitialized` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 2 | `Unauthorized` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 3 | `InvalidRoute` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 4 | `InvalidSlippage` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 5 | `CapExceeded` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 6 | `SwapsPaused` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 7 | `InvalidTargets` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 8 | `TimelockActive` | — | `treasury-diversification/src/lib.rs` |
| `treasury-diversification` | `DiversificationError` | 9 | `ArithmeticOverflow` | — | `treasury-diversification/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 1 | `TWAPInvalid` | — | `twap-oracle-contract/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 2 | `NotPositiveAmount` | Swap price must be strictly positive. | `twap-oracle-contract/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 3 | `UnsupportedWindow` | Requested window is outside the supported range or zero. | `twap-oracle-contract/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 4 | `Unauthorized` | Caller is not authorized to perform this operation. | `twap-oracle-contract/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 5 | `ArithmeticOverflow` | Numerical calculation resulted in an arithmetic overflow. | `twap-oracle-contract/src/lib.rs` |
| `twap-oracle-contract` | `TwapOracleError` | 6 | `AlreadyInitialized` | Smart contract is already initialized with an admin. | `twap-oracle-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 1 | `AlreadyInitialized` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 2 | `NotInitialized` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 3 | `Unauthorized` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 4 | `VestNotFound` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 5 | `CliffNotReached` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 6 | `NotPositiveAmount` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 7 | `InvalidDuration` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 8 | `InvalidCliff` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 9 | `NoVestedTokens` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 10 | `ArithmeticOverflow` | — | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 11 | `InvalidAdmin` | The proposed admin is the current admin or a zero-equivalent address. | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 12 | `NoPendingAdmin` | There is no pending admin transfer. | `vesting-contract/src/lib.rs` |
| `vesting-contract` | `ContractError` | 13 | `AdminTransferExpired` | The pending admin transfer expired before it was accepted. | `vesting-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 1 | `InvalidAmount` | — | `vote-escrow-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 2 | `InvalidUnlock` | — | `vote-escrow-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 3 | `LockNotFound` | — | `vote-escrow-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 4 | `LockActive` | — | `vote-escrow-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 5 | `CannotShorten` | — | `vote-escrow-contract/src/lib.rs` |
| `vote-escrow-contract` | `Error` | 6 | `Overflow` | — | `vote-escrow-contract/src/lib.rs` |
