# test-utils

Shared mock contracts, environment builders, adversarial token mocks, and assertion helpers for Soroban unit and integration tests across the workspace.

## Public Helpers

- `TestEnv` — preconfigured `soroban_sdk::Env` wrapper with mocked auths, ledger setup, and helper accounts.
- `MockToken` (`MockTokenContract`, `MockTokenContractClient`, `MockTokenDataKey`) — lightweight ERC20-like Soroban token mock (`register`, `mint`, `transfer`, `balance`).
- `MockOracle` (`MockOracleContract`, `MockOracleContractClient`, `MockOracleDataKey`) — configurable price/data oracle mock.
- `MockReceiver` (`MockReceiverContract`, `MockReceiverContractClient`, `MockReceiverDataKey`) — callback receiver mock for transfer/hook tests.
- Ledger & account helpers: `advance_ledgers(env, n)`, `set_timestamp(env, ts)`, `fund(env, account, amount)`.
- Event assertions: `assert_event(env, topic, expected_data)` and `assert_event_with_diff(env, topic, expected_data)`.
- `non_standard_tokens` (re-exported at crate root) — adversarial token mocks for defensive testing:
  - `fee_on_transfer`
  - `rebasing`
  - `no_op` (`NoOpTransferToken`)
  - `panicking` (`PanickingToken`)
  - `unusual_decimal`
  - `short_delivering`

## Examples

```rust
let (token_client, token_id) = test_utils::MockToken::register(&env);
token_client.mint(&user, &1_000);
test_utils::advance_ledgers(&env, 10);
```

## What Belongs in Shared Code

- Reusable test-only mocks, fixtures, and assertion helpers shared across multiple crates.
- Never place production contract logic or deployment code in `test-utils`.

## Stability Expectations

- Internal workspace dev-dependency (`publish = false`).
- Helper signatures and mock behaviors may evolve alongside workspace test suites; update affected tests in the same PR when modifying shared mocks.
