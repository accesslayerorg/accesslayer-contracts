# Pro-rata rounding and dust ownership

Status: proposal for review (issue #1391). No contract behavior changes in this document.

## Scope

Pro-rata distributions in the dividend, holder-reward, LP-reward and treasury payout paths. Share-based math in these modules is the source of the residual:
`creator-keys/src/ratings_royalties_dividends.rs`, `creator-keys/src/lp_reward.rs`, `creator-keys/src/creator_allocation.rs`, and the treasury payout path. The protocol-fee rounding rule is already documented in [fee-assumptions.md](../fee-assumptions.md) and is reused here.

## Units

- `pool`: token amount in smallest units (`i128`), fixed when the distribution is opened.
- `weight_i`: the recipient's eligible balance in key units, taken from the snapshot for that distribution (never live balances).
- `total_weight = Σ weight_i`.

## Rounding rule

Each recipient receives `floor(pool * weight_i / total_weight)`, computed with checked `i128` arithmetic. Every recipient rounds down, so no recipient is ever paid more than its exact share.

## Residual and dust ownership

The residual is `r = pool - Σ paid_i`. Because each floor loses less than one unit, `0 <= r < recipient_count`.

Policy: **the residual is carried forward, not swept.** It is added to the next distribution's pool for the same source. Reasons:

- No value is lost or moved without an authorized action.
- The outcome is deterministic and depends only on the snapshot and the carry.
- A sweep to the protocol would need an admin decision and a minimum threshold. That policy is left for maintainers (see open questions).

## State invariants

1. `Σ paid_i + carry_after == pool + carry_before` for every distribution.
2. `0 <= paid_i <= exact_share_i` for every recipient.
3. `total_weight == 0` opens no distribution. The pool is carried unchanged.
4. A distribution is computed from the snapshot, so reordering burns, transfers or merges after the snapshot does not change any share.
5. `pool * weight_i` must fit in `i128`. Otherwise the operation fails with an explicit error and no state changes.

## Failed transfers

A failed transfer to one recipient does not credit that recipient. Its share (`paid_i`) is returned to the carry. The rest of the distribution still completes. The operation must not partially credit a recipient or leave the carry unrecorded.

## Test vectors (to implement)

- Small holder sets (1, 2, 3 recipients) with pools 0, 1, 2 and 99.
- Uneven balances, including one holder with weight 1 of 10^9.
- Repeated epochs, checking that the carry accumulates and invariant 1 holds across the sequence.
- Maximum supported totals: pool and weight near the `i128` limit, plus a case that must be rejected.
- Failed transfer for one recipient, then a retry in a later epoch.
- Reordered operations: transfer or burn before and after the snapshot.

## Open questions for maintainers

- Should the carry ever be swept to the protocol? If yes, what is the minimum residual and who authorizes it?
- What is the maximum supported pool per distribution?
