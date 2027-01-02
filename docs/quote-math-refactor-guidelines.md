# Quote Math Refactor Guidelines

Use this checklist when changing buy/sell quote math paths.

## Invariants Checklist

1. For identical inputs and unchanged state, return the same four fields on every read. Recompute after a supply, spread or fee change; the new quote need not equal the old one.
2. Keep totals bounded: buy quote `total_amount >= price`, sell quote `total_amount <= price`.
3. Preserve fee accounting identity:
   - Buy path: `total_amount = price + creator_fee + protocol_fee`
   - Sell path: `total_amount = price - creator_fee - protocol_fee`
4. Maintain zero-supply boundary behavior:
   - Buy quote at zero supply is valid and deterministic.
   - For a positive base price, a sell quote without holder balance returns `InsufficientBalance`.
5. Preserve the [fee split](../creator-keys/src/math.rs): for a positive price, floor each fee independently unless the rates sum to 10,000 bps. Only for a full split does the creator receive the remainder after the protocol fee.

## Reviewing a quote result

Compare all four fields returned by [the formatter](../creator-keys/src/helpers.rs),
not just the total. For example, with `price = 1000`, `creator_fee = 90`
and `protocol_fee = 10`:

| Change | Expected result |
| --- | --- |
| Extract the fee sum into a checked helper without changing either component | Valid: the buy total stays `1100` and the sell total stays `900`. |
| Swap the two fees | Invalid: both totals still match, but the recipients are wrong. |
| Subtract only the creator fee on sale | Invalid: `910` satisfies the upper bound but violates the sell identity. |

Keep arithmetic errors observable: an overflowing fee sum or buy total returns
`Overflow`; a sell subtraction below `i128::MIN` returns `SellUnderflow`.
Neither is a zero quote. Run the success and boundary examples from the workspace root:

```sh
cargo test --locked -p creator-keys --lib test_checked_format_quote_response
```

## Test Update Checklist

1. Add or update regression tests that cross supply edges (`0 -> 1 -> 0`).
2. Include at least one zero-supply boundary case.
3. Cover both quote determinism and boundedness assertions.
4. Update snapshot tests when expected outputs intentionally change.

## Implementation Notes

1. Reuse shared helpers (`normalize_quote_amount`, fee helpers) instead of duplicating math.
2. Keep error mapping stable for callers and indexers.
3. Document externally visible quote behavior changes in docs and PR notes.
