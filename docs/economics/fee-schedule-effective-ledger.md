# Fee-schedule transitions: effective ledger and quote safety

Status: proposal for review (issue #1393). No contract behavior changes in this document.

## Current behavior

`set_fee_config` replaces the global split (`creator_bps`, `protocol_bps`) immediately. Validation rules stay as documented in [fee-assumptions.md](../fee-assumptions.md): the two values must sum to 10,000 bps, and `protocol_bps` is capped at 5,000. A quote made before a change can settle under a different split, and nothing marks which split applies.

## Proposed model

Each fee configuration is a versioned record:

```
FeeSchedule { version: u32, effective_ledger: u32, creator_bps: u32, protocol_bps: u32 }
```

- **Scheduling.** `schedule_fee_config(admin, creator_bps, protocol_bps, effective_ledger)` stores one pending schedule per fee key. `effective_ledger` must be greater than the current ledger. Bps validation is unchanged.
- **Activation.** A schedule applies to any operation whose settlement ledger is `>= effective_ledger`. Before that ledger, the previous active schedule applies. This is the boundary rule: `effective_ledger - 1` uses the old split, `effective_ledger` uses the new one.
- **Supersede and cancel.** A new schedule replaces the pending one. `cancel_fee_config(admin)` removes it. Only the active and at most one pending schedule exist at any time.
- **Quote binding.** A quote records the `version` and the split it used. Execution compares the active version at settlement. If they differ, execution fails with an explicit `FeeScheduleChanged` error. It never silently re-prices.
- **Signed payloads.** Signed quote payloads include `version`. A payload signed for version `n` cannot execute under version `n+1`.
- **Reads.** `get_fee_config` returns the active schedule, the pending schedule (if any), and its `effective_ledger`, so clients can show what will change.

## Invariants

1. `creator_bps + protocol_bps == 10,000` for every version.
2. `protocol_bps <= 5,000` for every version.
3. Versions increase by exactly 1 per accepted schedule or immediate change.
4. At any ledger, at most one schedule is pending per key.
5. A quote's split and its executed split are equal, or execution fails.

## Relation to existing rules

Volume discount tiers already apply non-retroactively to the next trade ([fee-assumptions.md](../fee-assumptions.md)). This model follows the same rule for the global split.

## Test vectors (to implement)

- Boundary: settlement at `effective_ledger - 1`, `effective_ledger`, and `effective_ledger + 1`.
- Stale quote: quote at version n, change to n+1 scheduled before settlement, execution must fail.
- Supersede: two schedules before activation; only the second applies.
- Cancel: a cancelled schedule never applies.
- Signed payload for the wrong version is rejected.
- Bps limits: sum != 10,000 and protocol > 5,000 are rejected at schedule time, not at activation.

## Open questions for maintainers

- Should an immediate change (no delay) remain allowed, or must every change be scheduled?
- Should the minimum delay be a fixed number of ledgers?
