# Buy Fee Split Verification (`creator-keys`)

Reference summary for buy-transaction fee splitting between the protocol treasury and creator fee recipients in `creator-keys`.

## Fee Split Invariants

- **Fee configuration:** `client.set_fee_config(&admin, &creator_bps, &protocol_bps)` validates non-zero basis points bounded by `BPS_MAX` (`10_000`).
- **Treasury & creator credits:** `treasury_delta == gross_cost * protocol_bps / 10_000` and `creator_delta == gross_cost * creator_bps / 10_000`.
- **Conservation of funds:** `gross_cost + treasury_delta + creator_delta == buyer_charge` with zero stroop rounding discrepancy.
- **Independent vs. full split:** `compute_fee_split` and `checked_compute_fee_split` compute independent basis-point fees when `creator_bps + protocol_bps < 10_000`, while preserving remainder conservation when the sum equals `10_000`.

## Relevant Files & Tests

- `creator-keys/src/lib.rs` (`validate_fee_bps`, `assert_valid_fee_bps`, `compute_fee_split`, `checked_compute_fee_split`)
- `creator-keys/tests/buy_fee_split_treasury_and_creator.rs`
- `creator-keys/tests/fee_split.rs` (`test_set_fee_config_invalid_sum_fails`)

## Verification Commands

```bash
cargo test -p creator-keys --test buy_fee_split_treasury_and_creator
cargo test -p creator-keys --test fee_split
```
