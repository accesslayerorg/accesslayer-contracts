
# Access Layer Contracts

This repository contains the on-chain smart contracts for Access Layer on Stellar using Soroban.

These contracts hold the trust-sensitive marketplace rules. The goal is to keep pricing, ownership, and fee logic on-chain while leaving general application features to the server and client.

## Purpose

The contracts layer is responsible for:

* registering creators on-chain
* minting and burning creator keys
* enforcing bonding curve pricing
* handling buy and sell execution
* distributing creator and protocol fees
* exposing ownership and supply state to the app

## Tech

* Rust
* Soroban SDK
* Stellar


## Workspace layout

* [Cargo.toml](./Cargo.toml): Rust workspace configuration
* [common](./common/README.md): shared `no_std` Soroban helpers, guards, math, and interfaces
* [test-utils](./test-utils/README.md): shared mock contracts and Soroban test environment helpers
* [creator-keys](./creator-keys): Soroban creator-key contract crate
* [referral-contract](./referral-contract): referral registration and tiered reward accounting
* [bindings](./bindings): generated TypeScript clients, error enums and event decoders for every contract ([docs](./docs/typescript-bindings.md))
* [examples/consumer-contract](./examples/consumer-contract): example integrator contract used by [docs/integration.md](./docs/integration.md)

### Shared workspace crates

* [common](./common/README.md): shared `no_std` helpers, validation guards, math, TTL policies, and cross-contract traits
* [test-utils](./test-utils/README.md): shared mock contracts, `TestEnv`, ledger/event helpers, and adversarial token mocks

### Contract crate index

Each crate README lists its purpose, entrypoints, roles, storage, events,
dependencies, deployment status, and relationship to `creator-keys`. CI checks
that this index remains complete.

* [creator-keys](./creator-keys/README.md)
* [vesting-contract](./vesting-contract/README.md)
* [creator-keys-factory](./creator-keys-factory/README.md)
* [referral-contract](./referral-contract/README.md)
* [lp-reward-contract](./lp-reward-contract/README.md)
* [key-staking-contract](./key-staking-contract/README.md)
* [multisig-admin](./multisig-admin/README.md)
* [nonce-registry](./nonce-registry/README.md)
* [session-nonce](./session-nonce/README.md)
* [launch-auction](./launch-auction/README.md)
* [key-liquidity-depth](./key-liquidity-depth/README.md)
* [seasonal-rewards](./seasonal-rewards/README.md)
* [auto-invest-registry](./auto-invest-registry/README.md)
* [key-analytics](./key-analytics/README.md)
* [dividend-contract](./dividend-contract/README.md)
* [key-dividend-contract](./key-dividend-contract/README.md)
* [subscription-contract](./subscription-contract/README.md)
* [fee-discount-contract](./fee-discount-contract/README.md)
* [batch-trade-contract](./batch-trade-contract/README.md)
* [social-metadata-contract](./social-metadata-contract/README.md)
* [treasury-diversification](./treasury-diversification/README.md)
* [storage-cleanup](./storage-cleanup/README.md)
* [key-health-score](./key-health-score/README.md)
* [personhood-hook](./personhood-hook/README.md)
* [creator-penalty](./creator-penalty/README.md)
* [sponsored-transactions](./sponsored-transactions/README.md)
* [vote-escrow-contract](./vote-escrow-contract/README.md)
* [safe-mode-contract](./safe-mode-contract/README.md)
* [holder-insurance-pool](./holder-insurance-pool/README.md)
* [sealed-launch-auction](./sealed-launch-auction/README.md)
* [keeper-registry](./keeper-registry/README.md)
* [signed-quote-execution](./signed-quote-execution/README.md)
* [presale-reservations](./presale-reservations/README.md)
* [bounty-board](./bounty-board/README.md)

## Current state

The initial `creator-keys` contract is only a starting point. It currently supports:

* simple creator registration
* a basic purchase action that increments creator supply
* reading stored creator data

## Verification

For first-time local setup, install the required Soroban tooling with [docs/local-soroban-prerequisites.md](./docs/local-soroban-prerequisites.md).

### Prerequisites

Before running the full contract test suite locally, ensure you have:

* Rust (stable toolchain)
* Cargo
* rustfmt component
* Clippy component
* Soroban tooling as described in `docs/local-soroban-prerequisites.md`

Install the required Rust components:

```bash
rustup component add rustfmt clippy
```

### Format Check

Verify that all code is properly formatted:

```bash
cargo fmt --all -- --check
```

Or using the Makefile:

```bash
make fmt-check
```

### Linting

Run Clippy with warnings treated as errors:

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

Or:

```bash
make clippy
```

### Unit and Integration Tests

Run the full workspace test suite:

```bash
cargo test --workspace
```

Or:

```bash
make test
```

### Full Local Verification

Run the same checks executed by CI:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Environment Configuration

No additional environment variables are currently required to run the contract verification suite locally. If future contract tests require local configuration, those requirements will be documented alongside the affected tests.

## Testnet deployment

For contributor test deployments and release checks, use the guide in [docs/stellar-testnet-deployment.md](./docs/stellar-testnet-deployment.md). Store and name release wasm files using [docs/deploy-artifacts.md](./docs/deploy-artifacts.md). For client and server integration expectations (read methods, events, version bumps), see [docs/contract-consumer-boundaries.md](./docs/contract-consumer-boundaries.md). For detailed return value semantics of every read-only entrypoint (units, precision, edge-case outputs), see [docs/read-only-methods.md](./docs/read-only-methods.md). For contract event naming conventions and topic format, see [docs/contract-event-conventions.md](./docs/contract-event-conventions.md). For quote-related storage key behavior and invariants, see [docs/quote-storage-keys.md](./docs/quote-storage-keys.md). For caller restrictions and the authorization model for each public function, see [docs/authorization-model.md](./docs/authorization-model.md). For the bonding curve formula, fee application, and worked price examples, see [docs/bonding-curve-formula.md](./docs/bonding-curve-formula.md). For the locked allocation parameter format, unlock ledger constraints, and supply impact, see [docs/locked-allocation-parameter-format.md](./docs/locked-allocation-parameter-format.md). For key staking storage keys and the data model, see [docs/key-staking-storage.md](./docs/key-staking-storage.md).

For referral-chain registration and multi-tier swap-fee reward accounting, see [docs/referral-reward-contract.md](./docs/referral-reward-contract.md).

To build on the protocol from your own contract or client (reading quotes and balances, accepting key transfers, decoding events), follow the integrator guide in [docs/integration.md](./docs/integration.md) and the tested example in [examples/consumer-contract](./examples/consumer-contract).

## Open source workflow

* Read [CONTRIBUTING.md](./CONTRIBUTING.md) before starting work.
* Browse the maintainer issue inventory in [docs/open-source/issue-backlog.md](./docs/open-source/issue-backlog.md).
* Review [SECURITY.md](./SECURITY.md) before reporting vulnerabilities.
* See [docs/security-ci.md](./docs/security-ci.md) for the static analysis, dependency policy and suppression process that runs in CI.
* Use the issue templates in [`.github/ISSUE_TEMPLATE`](./.github/ISSUE_TEMPLATE) for new scoped work.
