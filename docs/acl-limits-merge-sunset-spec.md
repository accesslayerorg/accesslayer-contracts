# Specification: Access Control List (ACL), Transaction Buy Limits, Key Merges & Inactivity Sunsetting

## 1. Cross-Contract ACL (#948)
- Maintains dynamic instance storage of authorized contract addresses and permission bitmasks.
- Allows admin-governed add and remove operations without modifying contract bytecode.
- Emits `ACLUpdated` event.

## 2. On-Chain Buy Limits per Transaction (#947)
- Creator-configurable purchase cap per single buy / batch entry to prevent single-block whale accumulation.
- Rejects orders exceeding limit with structured overflow check.
- Emits `BuyLimitConfigured` event.

## 3. Creator Key Merges (#949)
- The vote-based `propose_merge` / `vote_merge` / `execute_merge` lifecycle
	requires both creator authorizations at proposal and the existing 66% holder
	approval threshold at execution. It does not require the separate protocol
	admin authorization described by the older helper-level implementation.
- Execution is rejected with `ActionNotPending` if either key has a pending
	ownership handover or active vote delegation, or if supply, holder membership,
	per-key liquid balance, or aggregate staked balance changed after proposal.
	A new proposal is required; voting weight is never silently reused for a
	different holder state.
- Per-position conversion floors each source position independently; dust is
	discarded rather than carried across holders. Existing `MergeExecuted` event
	topics and payload shape remain unchanged.
- The legacy `merge` / `finalize_merge` API and non-enumerable subscription,
	delegation, and reward-debt state are not yet a complete cross-contract
	migration. See [the lifecycle/economics hardening note](contract-lifecycle-economics-hardening.md#creator-key-merge-lifecycle)
	before using those paths.

## 4. Inactivity Key Sunsetting & Deprecation (#931)
- Tracks `last_trade_ledger` activity across trades.
- Automatically flags keys exceeding inactive ledger threshold with `sunset_pending`.
- Requires admin confirmation to finalize deprecation status.
- Emits `KeySunsetFlagged` and `KeyDeprecated` events.
