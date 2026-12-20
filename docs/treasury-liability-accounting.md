# Treasury liability accounting (#1392)

This document defines how `treasury-contract` separates **spendable funds**
from funds already owed to other parties. It is the rule used by quote,
execution, and read paths so they cannot silently disagree about an amount.

## Economic rule

- **Units**: all amounts are integer stroops (`i128`). There is no fractional
  token unit and no implicit scaling.
- **Rounding**: no division is performed in the accounting path. Additions and
  subtractions use checked arithmetic; `spendable` uses a saturating
  subtraction floored at zero. There is therefore no remainder to allocate and
  no rounding direction to choose.
- **Balance categories**:
  - `balance` — fees collected and not yet distributed.
  - `liabilities[category, reference]` — amounts already owed to a creator,
    holder, claimant, or pending refund.
  - `total_liabilities` — sum of all reservation entries.
  - `spendable = max(0, balance - total_liabilities)` — the only amount a
    distribution may consume.
- **Reservation rule**: liabilities are only reserved against fees already
  collected, so `total_liabilities <= balance` holds after every successful
  transaction. A reservation that would break this is rejected.
- **Distribution rule**: `distribute` rejects a total above `balance`
  (`Insufficient balance`) or above `spendable`
  (`Insufficient spendable balance`). It never reduces a liability implicitly.
- **Settlement rule**: `release_liability` is called only after the obligation
  has been paid from another account or cancelled. Releasing more than the
  recorded reservation is rejected.

State invariants:

1. `total_liabilities` equals the sum of every `Liability(category, reference)`.
2. `0 <= total_liabilities <= balance`.
3. `spendable == max(0, balance - total_liabilities)`.
4. No successful `distribute` decreases a recorded liability or increases
   `total_liabilities`.

## Failed transfers and stale state

The treasury records fee credits and distributions; token movement happens in
the consumer contract. If an external payout fails, callers **must not** call
`release_liability`: the reservation stays in place, so a retry cannot spend
reserved funds. `get_treasury_position` is the conservative reconciliation
view to use after a failed transfer or after reordered operations (for example
collecting additional fees before releasing a reservation). When state is
stale, the view is recomputed from the stored balance and liabilities on every
read; no cached "available" amount is trusted.

## Read and execution APIs

| Function | Purpose |
| --- | --- |
| `reserve_liability(admin, kind, reference, amount)` | Record an obligation (admin only). |
| `release_liability(admin, kind, reference, amount)` | Clear a settled/cancelled obligation (admin only). |
| `get_liability(kind, reference)` | Reserved amount for one obligation. |
| `get_total_liabilities()` | Sum of all obligations. |
| `get_spendable_balance()` | Conservative distributable amount. |
| `get_treasury_position()` | `{ balance, liabilities, spendable }` in one view. |
| `get_treasury_balance()` | Raw balance; not safe to use for spend decisions. |
| `distribute(recipients, amounts)` | Execution path; bounded by `spendable`. |

Quotes that display "available treasury funds" must read
`get_spendable_balance()` (or `get_treasury_position().spendable`), never
`get_treasury_balance()`.

## Storage compatibility

New `DataKey::Liability` and `DataKey::TotalLiabilities` variants were
appended, so existing `Admin`, `Balance`, `Epoch`, and `EpochHistory` entries
keep their layout. Missing liability data reads as zero.

## Scope note

This change implements the accounting boundary in `treasury-contract`.
Consumers such as `treasury-diversification`, dividend, presale, and reward
modules should treat the treasury's spendable view as their source of truth
when quoting or executing spends; they do not hold a separate reserve ledger.
