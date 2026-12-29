# holder-insurance-pool

## Purpose

Soroban contract crate **holder-insurance-pool**. This crate is in development; review its current entrypoints and tests before deployment.

## Entrypoints, roles, storage, and events

The authoritative entrypoints, authorization requirements, storage keys, and event payloads are defined in [src/lib.rs](src/lib.rs) and its modules. State-changing calls require the signer documented by each method. The crate uses the workspace's shared creator-keys interfaces where declared in [Cargo.toml](Cargo.toml).

## Status and testing

Status: in development. Run: `cargo test -p holder-insurance-pool`
## Events

All events use `symbol_short!` topics. Events are published only on the
success path, after storage writes; failed calls emit nothing.

| Topic | Data | Emitted by |
|---|---|---|
| `("init", admin)` | `()` | `initialize` |
| `("fund", from)` | `(amount: i128, pool_balance: i128)` | `fund` |
| `("cover", holder, key_id)` | `(cover_id: u64, amount: i128, premium: i128, expiry: u32)` | `buy_cover` |
| `("buy_cov", holder, key_id)` | `(cover_id: u64, amount: i128, premium: i128)` | `buy_cover` |
| `("trigger", key_id)` | `trigger_type: u32` | `declare_trigger` |
| `("claim", holder)` | `payout: i128` | `claim` |
| `("surplus", admin)` | `(amount: i128, pool_balance: i128)` | `withdraw_premium_surplus` |

