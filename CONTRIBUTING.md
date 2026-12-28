# Contributing to Access Layer Contracts

Thanks for contributing to the Soroban contracts behind Access Layer, a Stellar-native creator keys marketplace.

## Before you start

- Read the [README](./README.md) for context.
- Review the scoped backlog in [docs/open-source/issue-backlog.md](./docs/open-source/issue-backlog.md).
- Keep pull requests limited to one contract concern at a time.
- Do not commit local assistant/tool folders (e.g. `.freebuff/`, `.claude/`, `.cursor/`, `.codex/`) or root-level PR/CI trigger notes (`pr.md`, `doc.md`, `ci-trigger.txt`); CI enforces root file hygiene via `scripts/check-root-files.py`.
- Keep `[workspace].members` in `Cargo.toml` unique and sorted alphabetically (enforced by `scripts/check-workspace-members.py`).
- Start a discussion before changing pricing, supply, authorization, or storage-model assumptions.

## Local setup

Follow [docs/local-soroban-prerequisites.md](./docs/local-soroban-prerequisites.md) before running the contract checks for the first time. It covers the required Rust components, Soroban wasm target, Stellar CLI version, setup health checks, and common troubleshooting notes.

## Standard check sequence

Before pushing changes or opening a pull request, run the full verification workflow:

```bash
# Option 1: Using the Makefile (recommended)
make ci

# Option 2: Using Cargo aliases (requires .cargo/config.toml)
cargo ci

# Option 3: Running commands individually
cargo fmt --all -- --check
node scripts/check-contract-docs.mjs
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
```

### Available targets and aliases

**Make targets** (in `Makefile`):
- `make fmt` — Format code in-place
- `make fmt-check` — Check code formatting without changes
- `make clippy` — Run linter with strict warnings-as-errors
- `make test` — Run all tests
- `make check` — Run compilation check
- `make contract-docs` — Check that every contract entrypoint is documented (see the [Contract Function Contribution Guide](./docs/contract-function-contribution-guide.md#4-document-the-entrypoint))
- `make ci` — Run the full check sequence (format check + entrypoint docs + lint + tests + compile)
- `make all-checks` — Alias for `ci`

**Cargo aliases** (defined in `.cargo/config.toml`):
- `cargo fmt-check` — Format check
- `cargo lint` — Run clippy
- `cargo quick-check` — Format check + lint + compile (skip tests)
- `cargo ci` — Full CI workflow (same as `make ci`)
- `cargo test-all` — Run all tests
- `cargo fix-fmt` — Format code in-place

## Verification commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

You can also use the helper targets from the `Makefile` at the repo root (`make fmt-check`, `make clippy`, `make test`).

## Integration test helpers

Shared setup for `creator-keys` integration tests lives in `creator-keys/tests/contract_test_env/`. Import the module with `mod contract_test_env;` and call the small helpers (env with mocked auths, register contract, set key price, set fees, register a test creator) instead of duplicating boilerplate in every file.

### Creator-keys test organization

Keep `creator-keys` tests organized by the feature they exercise, rather than by
the issue that originally introduced them. Use descriptive `test_<feature>.rs`
filenames and matching `test_<feature>` modules in `creator-keys/src/lib.rs`.
When a file covers several closely related features, use a concise descriptive
umbrella name. Issue numbers may remain in comments for historical context, but
must not be used in test filenames or module names. New tests should be added to
the existing feature file when one exists; otherwise create a feature-named
file. The CI filename check prevents regressions to issue-numbered test files.

For the minimum test categories expected when adding a new contract function (happy path, error cases, state assertions), see [docs/minimum-viable-test-structure.md](./docs/minimum-viable-test-structure.md).

For guidance on writing deterministic quote tests, see [docs/deterministic-quote-tests.md](./docs/deterministic-quote-tests.md).

## Test snapshots

Soroban's test runner writes disposable snapshots to `**/test_snapshots/`, which are ignored by `.gitignore` and must never be committed. Curated regression snapshots live under [`golden_snapshots/`](./golden_snapshots/) and are verified against [`golden_snapshots/MANIFEST.sha256`](./golden_snapshots/MANIFEST.sha256) in CI. See [docs/test-snapshot-policy.md](./docs/test-snapshot-policy.md) for the full policy and update workflow.

## Documentation for contributors

- **[CI Contract Checks](./docs/ci-contract-checks.md)**: Understanding the CI pipeline, running checks locally, and troubleshooting failures
- **[Static Analysis and Dependency Policy](./docs/static-analysis.md)**: Scout, cargo-deny and cargo-audit in CI, how to triage a finding, and how to suppress one with a reason and an expiry date
- **[Contract Function Contribution Guide](./docs/contract-function-contribution-guide.md)**: How new contract entrypoints should be placed, authorized, and emitted in the repo's existing patterns
- **[Storage Key Invariants](./docs/storage-key-invariants.md)**: Storage model, key structure, and invariants that must be maintained across all operations
- **[Storage Key Registry](./docs/storage-key-registry.md)**: Where storage keys are declared, how their encodings are locked by tests, and how to add a key safely
- **[Minimum Viable Test Structure](./docs/minimum-viable-test-structure.md)**: Required test categories and example structures for new contract entrypoints
- **[Deterministic Quote Tests](./docs/deterministic-quote-tests.md)**: Guide for writing tests for quote operations with the fixed price model
- **[Quote Math Refactor Guidelines](./docs/quote-math-refactor-guidelines.md)**: Checklist for preserving quote invariants and required regression coverage during quote-path refactors
- **[Fee Assumptions](./docs/fee-assumptions.md)**: Fee split logic, rounding behavior, and integration points
- **[Read-only Methods](./docs/read-only-methods.md)**: Return value semantics, units, and edge-case behaviour for every `get_*` / `is_*` entrypoint including all bps fields
- **[Review Process](./docs/review.md)**: Code owners, the security review checklist, approvals required per path, and branch protection
- **[Error Codes](./docs/error-codes.md)**: Contract error reference with causes and expected caller behavior
- **[Safely Extending Contract Error Codes](./docs/error-extension-guide.md)**: Rules for naming new error variants, preserving discriminants, and updating error tables

For testnet deployment steps, required CLI setup, and the release checklist used for contract updates, see [docs/stellar-testnet-deployment.md](./docs/stellar-testnet-deployment.md). For **wasm artifact** naming, retention, and metadata, see [docs/deploy-artifacts.md](./docs/deploy-artifacts.md). For how **clients and servers** should depend on contract read surfaces and events, see [docs/contract-consumer-boundaries.md](./docs/contract-consumer-boundaries.md).

## Contract contribution rules

- Document storage and event changes clearly.
- Treat buy, sell, fee, and supply logic as high-sensitivity areas.
- Complete the **Security review** checklist in the pull request template when you touch a sensitive path (see [docs/review.md](./docs/review.md)); CI fails until every item is ticked.
- Prefer incremental contract changes over sweeping redesigns.
- Pin every GitHub Action to a full commit SHA, and give every static-analysis suppression a reason and an expiry date (see [docs/static-analysis.md](./docs/static-analysis.md)); CI enforces both.
- Add or update tests for every behavior change.
- Keep names and comments specific to Access Layer and Stellar, not generic template wording.

## Cross-contract call checklist

Every new or changed call into another contract (token transfers, callbacks, oracle reads, `invoke_contract`) must:

- [ ] Add the call and its expected authorization tree to [docs/auth-trees.md](./docs/auth-trees.md).
- [ ] Add a test that uses strict `env.mock_auths(...)` with exactly that tree and asserts `env.auths()` equals it (see `creator-keys/tests/auth_trees.rs`).
- [ ] Use `authorize_as_current_contract` only with a single named function, its full argument list, and no `sub_invocations` unless a nested call is strictly required and documented.
- [ ] Add a negative test with a malicious mock contract (token, receiver, breaker, or target) that requests an extra authorization, and assert the call fails without moving funds.

## Good first issue guidance

Good first issues in this repo should:

- avoid protocol-level economic changes
- have narrow storage or event scope
- include explicit acceptance criteria
- be testable in isolation

## Questions

If a change touches client UX or backend indexing, split that work into the appropriate repository instead of expanding contract scope.
