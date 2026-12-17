# Creator identity and ownership-transition policy

## Current contract model

The deployed `creator-keys` contract has no creator-ownership-transfer entrypoint. A creator address is the canonical identity used by creator profiles, supplies, holder balances, stake positions, rewards, dividend accumulators/checkpoints, polls/votes, and other per-creator keys. `creator-keys-factory` maintains an append-only list of deployed contract addresses; the `creator` field in its deployment event is descriptive and is not an ownership registry. This repository contains no delegation, subscription, or separate vote-escrow/consumer-registry contract to migrate.

Accordingly, the supported policy is **no identity migration**: do not infer a creator change from a key transfer, fee-recipient rotation, or factory event, and do not rewrite the canonical creator address in storage. There is no pending-operation transfer or cancellation behavior because no creator-transfer operation exists.

## Identity and state transition table

| Identity/state | Current transition | Ownership / attachment policy |
| --- | --- | --- |
| Creator profile and canonical creator address | Created by `register_creator`; no transfer method | Remains keyed to the original creator address. |
| Key-holder balances and holder-specific dividend checkpoints | Changed by trading, key transfers, and claims | Remain attached to the holder and creator pair; transferring keys settles dividend accounting before balances move. |
| Stake positions, staking reward pool, vault shares, and reward checkpoints | Changed by staking and reward methods | Remain scoped to the original creator and holder; no owner migration occurs. |
| Polls and recorded votes/snapshots | Changed by governance methods | Remain scoped to the original creator; historical voter identity and weight are immutable. |
| Creator fee recipient | Rotated by `update_creator_fee_recipient` | Only the current fee recipient authorizes the rotation. This changes future fee routing only; it does not change creator authority or reassign accrued balances. The existing `CreatorFeeRecipientUpdated` event records old and new addresses. |
| Factory deployment registry | Appended by `deploy_key` | Contract addresses are not removed or reassigned; the event's creator field does not confer ownership. |
| Delegation, subscriptions, consumer registries, external token liabilities | Not implemented in this workspace | No migration semantics are claimed. Integrations must not assume these identities or liabilities are handled here. |

## Invariants and compatibility

1. Every creator-scoped state key continues to use the original creator address; a recipient rotation is not a storage-key migration.
2. A holder's key, stake, vote, and accrued reward/dividend identities are not silently reassigned when fee routing changes.
3. Fee-recipient rotation requires authorization by the address currently stored as fee recipient, validates the new address, and leaves state unchanged on authorization/validation failure.
4. A same-address rotation is an authorized no-op and emits no transition event. A real rotation emits exactly the existing event schema; no event topic, payload, storage key, or error code is changed.
5. A future creator-ownership feature would require a separately versioned design and explicit migration/consent rules for every state category above. It must not be implemented as an alias change or by reusing the fee-recipient operation.

There are no external token settlement calls in the current trade, dividend, staking, or claim paths. Those paths update contract accounting and return/record amounts. Therefore, a failed external token transfer rollback test is inapplicable to this implementation; introducing token settlement requires a separate integration design and atomicity tests.

## Review checklist for a future transfer feature

Before enabling creator ownership transfer, enumerate all creator-scoped storage keys and downstream registries; decide separately whether accrued and future entitlements migrate; define whether open polls, locked allocations, stakes, claims, and pending distributions block transfer or stay with the original identity; require authorization from both parties (or an explicit governance process); make migration atomic; and emit a versioned event that identifies both canonical identities and the migration policy. Until then, transfer is unsupported by design.
