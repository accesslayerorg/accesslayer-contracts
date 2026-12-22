# common

Shared `no_std` utilities, validation guards, math helpers, storage key registries, and cross-contract interfaces used across Access Layer Soroban contracts.

## Modules & Public Helpers

### Root (`common`)
- `transfer_exact(env, token, from, to, expected_amount)` — transfers tokens and checks the recipient's balance delta equals `expected_amount`, returning `Err(UnsupportedTokenError)` on mismatch.
- `require_positive_amount(amount)` / `require_all_positive(amounts)` — validates `amount > 0` (`NonPositiveAmountError`).
- `FeeSplit`, `FeeCollector`, `FeeReceiver` — canonical fee split struct (`treasury_bps`, `lp_bps`, `staking_bps`) and fee-routing traits.
- `KeyReceiver` / `KEY_RECEIVED_ACK` — callback trait and acknowledgement symbol (`"key_ack"`) for key transfers.

### Submodules
- `events` — standardized event publishers (`publish_init`, `publish_config_change`, `publish_mode_change`, `publish_pause_change`, `publish_event`, `publish_event_2`) and topic constants (`INIT_EVENT`, `CONFIG_UPDATED_EVENT`, `MODE_CHANGED_EVENT`, `PAUSE_CHANGED_EVENT`).
- `guard` — `ReentrancyGuard` and `Error` for reentrancy protection around external calls.
- `keys` — `StorageClass`, `RegisteredKey`, and per-contract storage key modules.
- `limits` — shared string/metadata bounds (`HANDLE_LEN_MIN`, `HANDLE_LEN_MAX`, `METADATA_NAME_MAX_LEN`, `METADATA_SYMBOL_MAX_LEN`, `METADATA_DESCRIPTION_MAX_LEN`, `METADATA_IMAGE_CID_MAX_LEN`, `REASON_MAX_LEN`) and `is_valid_symbol_byte`.
- `math` — `checked_add`, `checked_mul_div`, `RoundingDirection`, and `MathError`.
- `time` — ledger timestamp helpers (`is_expired`, `is_unlocked`, `elapsed_since`).
- `ttl` — `TtlPolicy`, `ExpiryEntry`, `LEDGERS_PER_DAY`, preset policies (`INSTANCE_POLICY`, `BALANCE_POLICY`, `ESCROW_POLICY`, `VESTING_POLICY`, `CLAIM_POLICY`, `TEMPORARY_POLICY`), `bump_persistent_within_limit`, and `bump_instance`.

## Examples

```rust
let amount = common::require_positive_amount(raw_amount)?;
common::transfer_exact(&env, &token, &from, &to, amount)?;

let fee = common::math::checked_mul_div(amount, 250, 10_000, common::math::RoundingDirection::Down)?;
common::ttl::bump_instance(&env);
```

## What Belongs in Shared Code

- Pure, contract-agnostic primitives, traits, and constants reused by two or more workspace crates.
- Contract-specific storage schemas, business rules, and entrypoints belong in their own contract crate.

## Stability Expectations

- Internal workspace crate (`publish = false`); not published to crates.io.
- Breaking signature or constant changes are permitted only when all affected workspace callers are updated in the same PR.
