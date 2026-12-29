# keeper-registry

## Purpose

Soroban contract crate **keeper-registry**. This crate is in development; review its current entrypoints and tests before deployment.

## Entrypoints, roles, storage, and events

The authoritative entrypoints, authorization requirements, storage keys, and event payloads are defined in [src/lib.rs](src/lib.rs) and its modules. State-changing calls require the signer documented by each method. The crate uses the workspace's shared creator-keys interfaces where declared in [Cargo.toml](Cargo.toml).

## Status and testing

Status: in development. Run: `cargo test -p keeper-registry`
## Events

Topics are `(Symbol::new(name), address)`; data is a `#[contracttype]`
struct. Events are published only on the success path, after transfers and
storage writes; failed calls emit nothing.

| Topic | Data | Emitted by |
|---|---|---|
| `("keeper_initialized", admin)` | `KeeperInitializedEvent { governor, bond_token, treasury, min_bond, unbonding_delay, exclusive_delay, keeper_only }` | `initialize` |
| `("keeper_registered", keeper)` | `KeeperRegisteredEvent { bond, registered_at }` | `register_keeper` |
| `("keeper_unbonding", keeper)` | `KeeperUnbondingEvent { deregister_at, amount }` (remaining bond) | `deregister_keeper` |
| `("keeper_deregistered", keeper)` | `KeeperDeregisteredEvent { amount }` (bond returned) | `finalize_deregistration` |
| `("keeper_action", keeper)` | `KeeperActionEvent { success, period, successful_actions, failed_submissions }` | `record_action` (only when a keeper record exists and is updated) |
| `("keeper_slashed", keeper)` | `KeeperSlashedEvent { amount, evidence_hash, removed }` | `slash_keeper` |
| `("rewards_funded", funder)` | `RewardsFundedEvent { amount, pool }` (pool after funding) | `fund_rewards` |
| `("period_advanced", admin)` | `PeriodAdvancedEvent { period }` | `advance_period` |
| `("keeper_rewarded", keeper)` | `KeeperRewardedEvent { period, amount, successful_actions }` | `distribute_rewards` (per rewarded keeper) |
| `("keeper_only_set", admin)` | `KeeperOnlySetEvent { enabled, exclusive_until }` | `set_keeper_only` |

