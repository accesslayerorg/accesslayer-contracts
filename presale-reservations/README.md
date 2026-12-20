# presale-reservations

## Purpose

Soroban contract crate **presale-reservations**. This crate is in development; review its current entrypoints and tests before deployment.

## Entrypoints, roles, storage, and events

The authoritative entrypoints, authorization requirements, storage keys, and event payloads are defined in [src/lib.rs](src/lib.rs) and its modules. State-changing calls require the signer documented by each method. The crate uses the workspace's shared creator-keys interfaces where declared in [Cargo.toml](Cargo.toml).

## Status and testing

Status: in development. Run: `cargo test -p presale-reservations`
## Events

Topics are `(Symbol::new(name), address[, key_id])`; data is a
`#[contracttype]` struct. Events are published only on the success path,
after transfers and storage writes; failed calls emit nothing.

| Topic | Data | Emitted by |
|---|---|---|
| `("initialized", admin)` | `InitializedEvent { payment_token, key_token, treasury, royalty_recipient }` | `initialize` |
| `("reservations_opened", creator, key_id)` | `ReservationsOpenedEvent { max_reservations, deposit_per_key, end_ledger }` | `open_reservations` |
| `("launch_configured", creator, key_id)` | `LaunchConfiguredEvent { launch_price, max_per_wallet, public_open_ledger, cancellation_fee_bps, protocol_fee_bps, royalty_bps }` | `configure_launch` |
| `("keys_funded", creator, key_id)` | `KeysFundedEvent { amount, available_keys }` | `fund_keys` |
| `("reserved", buyer, key_id)` | `ReservationEvent { quantity, amount }` (deposit) | `reserve` |
| `("reservation_cancelled", buyer, key_id)` | `ReservationEvent { quantity, amount }` (refund) | `cancel_reservation` |
| `("reservation_converted", buyer, key_id)` | `ReservationEvent { quantity, amount }` (amount due) | `convert` |
| `("reservation_refunded", buyer, key_id)` | `ReservationEvent { quantity, amount }` (deposit refunded) | `refund_unconverted` |
| `("public_purchase", buyer, key_id)` | `ReservationEvent { quantity, amount }` (gross paid) | `public_buy` |
| `("proceeds_withdrawn", creator, key_id)` | `ProceedsWithdrawnEvent { amount }` | `withdraw_proceeds` |

