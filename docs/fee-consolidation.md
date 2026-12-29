# Protocol Fee Collection Consolidation

## Canonical Contract

`treasury-contract` (`TreasuryContract`) is the single documented contract that receives protocol fees, manages fee splits, supports destination withdrawals, and records epoch distribution history.

## Caller Mapping

| Contract | Fee Mechanism | Destination |
| --- | --- | --- |
| `creator-keys` | Direct token transfer + `FeeCollector` | `TreasuryContract` (configured `protocol_fee_recipient`) |
| `presale-reservations` | Direct token transfer | `TreasuryContract` (configured `treasury`) |
| `signed-quote-execution` | Direct token transfer | `TreasuryContract` (configured `treasury`) |
| `protocol-fee-contract` | **Deprecated** `collect_fee` | Migrates balances to `TreasuryContract` via `migrate_to_treasury` |

## Feature Comparison

| Feature | Legacy `treasury-contract` | Legacy `protocol-fee-contract` | Consolidated `treasury-contract` |
| --- | --- | --- | --- |
| Caller auth on `collect_fee` | None | `swap_contract` only | Allow-listed `Collector(Address)` |
| Split configuration (`FeeSplit`) | None | 50% / 25% / 25% (configurable, sum = 10,000 bps) | Configurable `FeeSplit` (default 100% treasury, or 3-way split) |
| Push-payment `withdraw(dest)` | None | `FeeReceiverClient::receive_fee` | `FeeReceiverClient::receive_fee` |
| Epoch distribution (`distribute`) | Admin-only, updates `Balance` | None | Admin-only, updates `Balance` |
| Distribution history | `get_distribution_history(epoch)` | None | `get_distribution_history(epoch)` |
| Balance migration | None | None | `migrate_balance` + `receive_fee` |

## Unified Interface

Defined in `common/src/lib.rs`:

- `FeeCollector::collect_fee(env, caller, key_id, amount)` (`FeeCollectorClient`)
- `FeeReceiver::receive_fee(env, amount)` (`FeeReceiverClient`)
- `FeeSplit { treasury_bps, lp_bps, staking_bps }`

All fee-collecting callers must target `TreasuryContract` using `FeeCollectorClient::collect_fee`.

## Balance Migration Plan

1. Deploy or upgrade `TreasuryContract` and register authorized callers via `set_collector`.
2. Call `protocol-fee-contract::migrate_to_treasury(admin, treasury_contract)`:
   - Sums all unwithdrawn balances across `Treasury`, `LpPool`, and `StakingPool`.
   - Clears those balances in `protocol-fee-contract`.
   - Stores `DataKey::TreasuryContract`, which disables future `protocol-fee-contract::collect_fee` calls (`FeeError::Deprecated`).
   - Invokes `TreasuryContract::receive_fee(total)` so the migrated balance is immediately accounted for in `TreasuryContract`.
3. Optionally call `TreasuryContract::migrate_balance(admin, legacy_contract, amount)` for off-chain or manually reconciled balances, which records `MigratedBalance(source_contract)` and emits `BalanceMigrated`.
4. Verify `get_treasury_balance()` matches the sum of migrated balances plus newly collected fees, and `get_distribution_history(epoch)` remains queryable.
