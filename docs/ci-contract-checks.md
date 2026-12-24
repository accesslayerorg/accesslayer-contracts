# CI Contract Checks

This document describes the continuous integration (CI) checks that run on every pull request and push to the main branch for Access Layer contracts.

## Overview

The CI pipeline ensures code quality, correctness, and consistency across the contract codebase. All checks must pass before a pull request can be merged.

### Repository & Workspace Hygiene Scripts

In addition to `cargo fmt`, `cargo clippy`, and `cargo test`, the `format` job runs repository-level checks:

- `python3 scripts/check-workspace-members.py` — ensures every crate is listed in `Cargo.toml`, `[workspace].members` and `[workspace].exclude` have no duplicates, `members` is sorted alphabetically, and member manifests contain no duplicate TOML keys.
- `python3 scripts/check-root-files.py` — fails if unexpected files (such as local notes or CI trigger files) are committed at the repository root.
- `python3 scripts/check-crate-readmes.py` — ensures every workspace crate (including `common` and `test-utils`) has a `README.md`.

### Static analysis and dependency policy

[`.github/workflows/static-analysis.yml`](../.github/workflows/static-analysis.yml) runs on every pull request and push to `main`:

- **Scout** (CoinFabrik `cargo-scout-audit`) — Soroban security detectors; fails only on new critical/high findings that are not in the reviewed baseline.
- **cargo-deny** — advisory, license and source policy from [`deny.toml`](../deny.toml).
- **Policy scripts** — every action pinned to a commit SHA, and every suppression has a reason and an unexpired expiry date.

[`.github/workflows/cargo-audit.yml`](../.github/workflows/cargo-audit.yml) runs `cargo audit` weekly and opens or updates one tracking issue when an unreviewed advisory appears.

Reports are uploaded as run artifacts and findings are annotated on the pull request. See [Static Analysis and Dependency Policy](./static-analysis.md) for triage, suppressions and how to run the tools locally.

## CI Workflow

The CI workflow is defined in [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) and runs three primary checks:

### 1. Format Check

**Command**: `cargo fmt --all -- --check`

**Purpose**: Ensures all Rust code follows consistent formatting rules defined by `rustfmt`.

**What it checks**:

- Indentation and spacing
- Line length limits
- Import ordering
- Code structure formatting

**How to fix failures**:

```bash
# Auto-format all code
cargo fmt --all

# Or use the Makefile helper
make fmt
```

**Local verification**:

```bash
# Check formatting without modifying files
cargo fmt --all -- --check

# Or use the Makefile helper
make fmt-check
```

### 2. Clippy Lints

**Command**: `cargo clippy --workspace --all-targets -- -D warnings`

**Purpose**: Catches common mistakes, anti-patterns, and potential bugs using Rust's official linter.

**What it checks**:

- Unused variables and imports
- Inefficient code patterns
- Potential logic errors
- Type conversion issues
- Idiomatic Rust violations

**How to fix failures**:

```bash
# Run clippy and see warnings
cargo clippy --workspace --all-targets

# Or use the Makefile helper
make clippy
```

**Common issues**:

- Unused imports: Remove them or use `#[allow(unused_imports)]` if needed for conditional compilation
- Unnecessary clones: Clippy suggests when cloning can be avoided
- Complex boolean expressions: Simplify or add comments explaining the logic

### 3. Test Suite

**Command**: `cargo test --workspace`

**Purpose**: Runs all unit tests and integration tests to verify contract behavior.

**What it checks**:

- Unit tests in `src/` modules (marked with `#[test]`)
- Integration tests in `tests/` directory
- Doc tests in code comments
- Test snapshots for deterministic behavior

**How to fix failures**:

```bash
# Run all tests
cargo test --workspace

# Run tests for a specific package
cargo test -p creator-keys

# Run a specific test file
cargo test --test buy_quote_monotonicity

# Run a specific test
cargo test test_buy_quote_is_identical_across_consecutive_calls

# Or use the Makefile helper
make test
```

**Test categories**:

- **Unit tests**: Test individual functions and modules in isolation
- **Integration tests**: Test contract behavior end-to-end with mocked Soroban environment
- **Snapshot tests**: Verify deterministic output by comparing against stored snapshots

### 4. Contract Entrypoint Docs

**Command**: `node scripts/check-contract-docs.mjs`

**Purpose**: Makes sure every public contract entrypoint is documented, so integrators can learn who must sign, which errors come back, and which events fire without reading the implementation. It runs in the "Format and generated files" job and writes a per-crate coverage table to the job summary.

**What it checks**: every `pub fn` in a `#[contractimpl]` block of a contract crate has a doc comment, names its signers, lists the error variants its body returns, and names only error variants that exist. The rules and the doc layout are described in [Contract Function Contribution Guide](./contract-function-contribution-guide.md#4-document-the-entrypoint).

**How to fix failures**: add or extend the doc comment the failure points at, then run the check again. Changing a doc comment changes the contract spec, so regenerate the bindings with `make bindings` too.

```bash
# Check, and write the coverage table
node scripts/check-contract-docs.mjs --report coverage.md

# Or use the Makefile helper
make contract-docs
```

## Running All Checks Locally

Before pushing code, run all CI checks locally:

```bash
# Run all checks individually
cargo fmt --all -- --check
node scripts/check-contract-docs.mjs
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Or use the Makefile to run all checks
make verify
```

## CI Environment

**Platform**: Ubuntu Latest (GitHub Actions runner)

**Rust toolchain**: Stable channel (specified in `rust-toolchain.toml`)

**Components**: `rustfmt`, `clippy` (installed automatically)

## Troubleshooting CI Failures

### Format Check Failures

**Symptom**: CI shows formatting differences

**Solution**:

1. Run `cargo fmt --all` locally
2. Commit the formatting changes
3. Push the updated code

### Clippy Failures

**Symptom**: CI shows clippy warnings treated as errors

**Solution**:

1. Run `cargo clippy --workspace --all-targets` locally
2. Fix the reported issues
3. If a warning is intentional, add `#[allow(clippy::lint_name)]` with a comment explaining why
4. Commit and push the fixes

**Note**: Never use `#[allow(clippy::all)]` or disable all warnings. Address each warning individually.

### Test Failures

**Symptom**: One or more tests fail in CI

**Solution**:

1. Run the failing test locally: `cargo test <test_name>`
2. Check the test output for assertion failures or panics
3. Review recent changes that might have affected the test
4. Fix the code or update the test if behavior intentionally changed
5. For snapshot tests, regenerate snapshots if the new behavior is correct
6. Commit and push the fixes

**Common causes**:

- Logic errors in contract code
- Incorrect test assertions
- Missing test setup (e.g., fee config not set)
- Outdated test snapshots

## Adding New Tests

When adding new tests, ensure they:

1. **Are deterministic**: Tests should produce the same result every run
2. **Are isolated**: Tests should not depend on execution order
3. **Have clear names**: Use descriptive test function names like `test_buy_quote_monotonic_with_zero_protocol_fee`
4. **Include assertions**: Every test should verify expected behavior with `assert!`, `assert_eq!`, or `assert_ne!`
5. **Use test helpers**: Import from `contract_test_env` to reduce boilerplate

See [docs/deterministic-quote-tests.md](./deterministic-quote-tests.md) for guidance on writing quote tests.

## CI Performance

**Typical run time**: 2-3 minutes for all checks

**Optimization tips**:

- CI uses caching for Rust dependencies
- Tests run in parallel by default
- Format and clippy checks are fast (<30 seconds each)

### Job timeouts

Every workflow job has an explicit `timeout-minutes` limit. A hung build or
test stops within this limit instead of occupying a runner for GitHub's six-hour
default.

Typical durations below are measured over the ten most recent completed runs
per workflow as of 2026-12-18. Each limit leaves wide margin above the slowest
normal run, including cold-cache runs.

| Workflow | Job | Typical duration | Timeout |
| --- | --- | --- | --- |
| `ci.yml` | Format and generated files | 10-30 s | 10 min |
| `ci.yml` | Clippy | 20-50 s | 15 min |
| `ci.yml` | Tests | 20 s-1.4 min | 20 min |
| `bindings.yml` | Verify bindings | 10 s-1.1 min | 15 min |
| `bindings.yml` | Publish bindings | under 1 min | 10 min |
| `kani.yml` | Verify arithmetic | 10 s-45 s (longer on a cold Kani cache) | 25 min |
| `malware-scan.yml` | Scan for malicious payloads | under 10 s | 5 min |
| `security-review.yml` | Security checklist | under 10 s | 5 min |
| `static-analysis.yml` | Pinned actions and suppressions | under 10 s (new, estimated) | 5 min |
| `static-analysis.yml` | cargo-deny | under 1 min (new, estimated) | 10 min |
| `static-analysis.yml` | Scout (Soroban) | not yet measured (new) | 60 min |
| `cargo-audit.yml` | cargo audit (weekly) | under 1 min (new, estimated) | 15 min |
| `release.yml` | Contract release | varies with workspace build | 30 min |
| `reproducible-builds.yml` | Verify reproducible WASM builds | 40 s-1 min | 30 min |
| `reproducible-builds.yml` | Publish reproducible release manifest | under 1 min | 20 min |

### Cancelling superseded runs

Every workflow defines a `concurrency` group per branch or pull request with
`cancel-in-progress: true`. A new push cancels the earlier run for the same
branch or pull request, so superseded work does not hold a runner.

### Fail-fast ordering

In `ci.yml`, the `test` job declares `needs: [format, clippy]`. Formatting,
generated-file checks, and lint must pass before the slower test job starts.

### Per-test timeouts

Kani supports a per-harness timeout, and `kani.yml` sets
`--harness-timeout 3m` for each proof. `cargo test` has no built-in per-test
timeout. The test job is covered by its job-level `timeout-minutes` limit.
The test command runs with `--no-fail-fast` so all failures are reported in
one run.

## CI Badge

The CI status badge is displayed in the README:

```markdown
![CI Status](https://github.com/your-org/accesslayer-contracts/workflows/Contracts%20CI/badge.svg)
```

A green badge indicates all checks are passing.

## Future CI Enhancements

Potential additions to the CI pipeline:

- **Code coverage**: Track test coverage percentage
- **Benchmark tests**: Detect performance regressions
- **Contract size checks**: Ensure WASM output stays within size limits
- **Gas/instruction cost analysis**: Monitor computational costs

## Questions

If CI checks are failing and you're unsure how to fix them:

1. Read the CI log output carefully
2. Run the failing check locally to reproduce
3. Check recent commits for changes that might have caused the failure
4. Ask in pull request comments for help from maintainers
