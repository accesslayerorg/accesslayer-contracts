# Soroban SDK & Protocol Upgrade Checklist

Use this checklist whenever upgrading `soroban-sdk`, the pinned Rust toolchain (`rust-toolchain.toml`), the Stellar protocol version, or the pinned `stellar-cli` version.

## Current Pinned Versions

| Component | Version | Where Pinned |
|---|---|---|
| Rust toolchain | `1.95.0` | [`rust-toolchain.toml`](../rust-toolchain.toml), [`Cargo.toml`](../Cargo.toml), [`Dockerfile`](../Dockerfile) |
| WASM target | `wasm32v1-none` | [`rust-toolchain.toml`](../rust-toolchain.toml) |
| `soroban-sdk` | `22.0.11` | [`Cargo.toml`](../Cargo.toml) |
| `stellar-cli` | `30.0.1` | [`Dockerfile`](../Dockerfile), [`.github/workflows/bindings.yml`](../.github/workflows/bindings.yml) |

## 1. Pre-Upgrade Preparation

- [ ] Review the `soroban-sdk` and Stellar protocol release notes for breaking changes, deprecated host functions, and new target requirements.
- [ ] Update `[workspace.dependencies].soroban-sdk` in `Cargo.toml` and run `cargo update -p soroban-sdk` to refresh `Cargo.lock`.
- [ ] If the SDK requires a newer Rust MSRV, update `channel` in `rust-toolchain.toml`, `rust-version` in `Cargo.toml`, `FROM rust:...` in `Dockerfile`, and `docs/local-soroban-prerequisites.md`.
- [ ] If upgrading `stellar-cli`, update `STELLAR_CLI_VERSION` and `STELLAR_CLI_SHA256` in `.github/workflows/bindings.yml`, `STELLAR_CLI_VERSION` in `Dockerfile`, and `docs/local-soroban-prerequisites.md`.

## 2. Storage Compatibility

- [ ] Verify all `#[contracttype]` structs and enums preserve discriminant ordering and field layouts for existing on-chain state (see `docs/storage-key-invariants.md` and `docs/storage-layout.md`).
- [ ] Confirm `common/tests/storage_key_registry.rs` passes without unintended changes to serialized `DataKey` representations.
- [ ] Check TTL extension helpers (`extend_ttl`, instance/persistent/temporary storage thresholds) against any new ledger archival or rent parameters in the target protocol.
- [ ] For any incompatible storage schema change, introduce an explicit versioned migration path rather than mutating existing keys in place.

## 3. Events & Diagnostics

- [ ] Verify emitted event topics and payloads remain backwards-compatible with indexers and `docs/contract-event-conventions.md` / `docs/event-stability-guarantees.md`.
- [ ] Check whether the SDK changed `#[contractevent]` or `env.events().publish(...)` serialization or topic ordering.
- [ ] Confirm `#[contracterror]` discriminants are unchanged and `python3 scripts/generate-error-codes.py --check` passes.

## 4. Budgets, Auth & Execution Limits

- [ ] Profile CPU instructions and memory bytes for critical entrypoints (`buy_key`, `sell_key`, `batch_trade`, `distribute`) under the new SDK/protocol cost model.
- [ ] Verify cross-contract authorization trees (`docs/auth-trees.md` and `creator-keys/tests/auth_trees.rs`) still match strict `mock_auths` expectations.
- [ ] Confirm no contract WASM exceeds Soroban's deployed bytecode size limit after release optimization (`cargo build --release --target wasm32v1-none`).

## 5. TypeScript Bindings & Reproducible Builds

- [ ] Regenerate TypeScript bindings with `./scripts/generate-bindings.sh --strict` and inspect the diff in `bindings/`.
- [ ] Verify `bindings/` builds cleanly (`cd bindings && npm ci && npm run build`).
- [ ] Verify reproducible container builds pass (`docker build` + `scripts/reproducible-build.sh`).
- [ ] Run the full CI suite: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `python3 scripts/check-workspace-members.py`.
