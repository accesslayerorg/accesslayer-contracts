# Supply changes and outstanding claims

Status: proposal for review (issue #1399). No contract behavior changes in this document.

## Supply-decreasing operations

- Sell (key burn back to the curve).
- Merge (`creator-keys/src/key_merge.rs`).
- Retirement and rescue paths (`creator-keys/src/token_rescue.rs`).

Each one lowers the total supply. Snapshot-based claims are recorded in `creator-keys/src/balance_checkpoints.rs` and consumed by dividend and reward eligibility.

## Rule

1. A snapshot at ledger `S` records every holder's balance at the end of ledger `S`.
2. A claim for snapshot `S` is computed from that recorded balance. Later operations never change it.
3. A supply-decreasing operation at ledger `L` must do one of two things for each affected holder:
   - **Settle first:** pay out all accrued but unclaimed allocations up to `L` for that holder, then burn or merge.
   - **Carry:** keep the claim on the holder's record, so it survives the change. The claim is then paid against the surviving position.
4. Cutoff: an operation at ledger `L` affects only snapshots taken after `L`. Snapshots at or before `L` keep the balances they recorded.

The chosen handling must be the same whether the operation runs before or after the snapshot is taken in the same ledger. The tie-break rule must be written down with the implementation.

## Invariants

1. `Σ holder_balance == total_supply` at every ledger.
2. `Σ outstanding_claims <= escrowed_pool` for every distribution.
3. A burn or merge at ledger `L` never reduces a claim for a snapshot taken at or before `L`.
4. Accrued but unclaimed allocations are never lost: after an operation, each one is either paid or still recorded against a holder.

## Test vectors (to implement)

- Burn immediately before a snapshot: the holder is ineligible for that snapshot.
- Burn immediately after a snapshot: the holder keeps the claim for that snapshot.
- Merge before and after a snapshot, with the claim moving to the surviving position.
- Accrued, unclaimed allocation followed by a burn of the full position.
- Reordered operations within one ledger.
- Failed payout during settle-first: the operation must fail with no partial burn.

## Open questions for maintainers

- Is settle-first required for every supply decrease, or only for sells?
- For merges, does the carried claim take the surviving position's snapshot history or the merged position's?
