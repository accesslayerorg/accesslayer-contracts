# Holder Rewards (`holder-rewards`)

Reward distribution logic for token holders.

## Purpose

Soroban contract crate **holder-rewards**. This crate is in development; review its current entrypoints and tests before deployment.

## Entrypoints, roles, storage, and events

The authoritative entrypoints, authorization requirements, storage keys, and event payloads are defined in [src/lib.rs](src/lib.rs) and its modules. State-changing calls require the signer documented by each method. The crate uses the workspace's shared creator-keys interfaces where declared in [Cargo.toml](Cargo.toml).

## Status and testing

Status: in development. Run: `cargo test -p holder-rewards`
