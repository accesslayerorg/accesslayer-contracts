# Mutation Testing Baseline & Guide

This document records the baseline mutation testing results for `accesslayer-contracts`, lists all excluded mutants with rationale, and explains how to run mutation tests locally and act on surviving mutants.

## Target Scope

Configured in [`.cargo/mutants.toml`](../../.cargo/mutants.toml) and executed via [`scripts/mutants.sh`](../../scripts/mutants.sh):

| Category | Module File | Package | Active Mutants |
| --- | --- | --- | ---: |
| **Fee** | [`fee-discount-contract/src/lib.rs`](../../fee-discount-contract/src/lib.rs) | `fee-discount-contract` | 29 |
| **Fee** | [`creator-keys/src/dynamic_fees.rs`](../../creator-keys/src/dynamic_fees.rs) | `creator-keys` | 56 |
| **Fee / Curve** | [`creator-keys/src/math.rs`](../../creator-keys/src/math.rs) | `creator-keys` | 72 |
| **Curve** | [`creator-keys/src/curve_subscriptions_swaps.rs`](../../creator-keys/src/curve_subscriptions_swaps.rs) | `creator-keys` | 36 |
| **Reserve** | [`reserve-contract/src/lib.rs`](../../reserve-contract/src/lib.rs) | `reserve-contract` | 44 |
| **Reserve** | [`holder-insurance-pool/src/lib.rs`](../../holder-insurance-pool/src/lib.rs) | `holder-insurance-pool` | 70 |
| **Vesting** | [`vesting-contract/src/lib.rs`](../../vesting-contract/src/lib.rs) | `vesting-contract` | 45 |
| **Vesting** | [`creator-keys/src/vesting.rs`](../../creator-keys/src/vesting.rs) | `creator-keys` | 15 |
| **Authorization** | [`common/src/guard.rs`](../../common/src/guard.rs) | `common` | 3 (1 excluded) |
| **Authorization** | [`multisig-admin/src/lib.rs`](../../multisig-admin/src/lib.rs) | `multisig-admin` | 56 |
| **Authorization** | [`timelock/src/lib.rs`](../../timelock/src/lib.rs) | `timelock` | 29 |
| **Authorization** | [`creator-keys/src/acl_roles.rs`](../../creator-keys/src/acl_roles.rs) | `creator-keys` | 9 |
| **Authorization** | [`creator-keys/src/badge_access_control.rs`](../../creator-keys/src/badge_access_control.rs) | `creator-keys` | 18 |
| **Total** | **13 target files** | **8 crates** | **482 active (483 raw)** |

## Baseline vs. Post-Hardening Results

### Fee & Reserve Modules (Hardened — 0 Unexplained Surviving Mutants)

Measured with `cargo-mutants` 27.1.0 on Rust 1.95.0:

| Module | Baseline (Before) | After Hardening | Summary of Changes |
| --- | --- | --- | --- |
| `fee-discount-contract/src/lib.rs` | 14 caught, **13 missed**, 0 timeout, 2 unviable | **27 caught, 0 missed**, 0 timeout, 2 unviable | Added `[dev-dependencies]` `soroban-sdk/testutils` so standalone package tests compile, and added boundary tests in `fee-discount-contract/src/test.rs` for the literal 30-day (`2_592_000`s) window, `discount_bps == 10_000`, zero volume (`0`), and `get_discount` tier index / threshold re-validation. |
| `reserve-contract/src/lib.rs` | 41 caught, **3 missed**, 0 timeout, 0 unviable | **44 caught, 0 missed**, 0 timeout, 0 unviable | Added boundary tests in `reserve-contract/src/test.rs` separating `ExceedsDeploymentCap` (`amount == balance`) from `InsufficientReserve` (`amount > balance`), and confirming `set_outstanding_liabilities(0)` succeeds. |
| `holder-insurance-pool/src/lib.rs` | 19 caught, **50 missed**, 0 timeout, 1 unviable | **69 caught, 0 missed**, 0 timeout, 1 unviable | Wired the existing `#[cfg(test)] mod test;` module into `holder-insurance-pool/src/lib.rs` (eliminating 42 missed mutants immediately) and added boundary tests in `holder-insurance-pool/src/test.rs` covering each `buy_cover` validation condition independently, `premium_rate_bps == 10_000`, exact cover cap equality, and negative/zero `withdraw_premium_surplus` bounds. |

#### Baseline Surviving Mutants Killed in Fee & Reserve Modules

1. **`fee-discount-contract/src/lib.rs:6` (`const WINDOW: u64 = 30 * 24 * 60 * 60`)** — 6 arithmetic mutations (`*` -> `+` / `/`). Existing tests jumped past `30 * 24 * 60 * 60 + 1` without asserting accumulation just before the window elapsed. Killed by asserting accumulation at `start + 2_591_999` and reset at `start + 2_592_000`.
2. **`fee-discount-contract/src/lib.rs:85` (`t.discount_bps > 10_000`)** — `>` -> `>=`. Killed by testing `discount_bps == 10_000` succeeds.
3. **`fee-discount-contract/src/lib.rs:110` (`amount < 0`)** — `<` -> `<=`. Killed by testing `record_volume(&wallet, &0)` succeeds.
4. **`fee-discount-contract/src/lib.rs:195` (`v.amount >= t.threshold && (i + 1) as u32 == v.tier` in `get_discount`)** — 5 mutations (`&&` -> `||`, `>=` -> `<`, `==` -> `!=`, `+` -> `-`, `+` -> `*`). `get_discount` had no test coverage. Killed by asserting unknown wallets, tier 1, tier 2, and threshold-raised stale volume lookups.
5. **`reserve-contract/src/lib.rs:102` (`amount > balance` in `deploy_reserve`)** — 2 mutations (`>` -> `==`, `>` -> `>=`). Killed by testing `amount == balance` returns `ExceedsDeploymentCap` while `amount == balance + 1` returns `InsufficientReserve`.
6. **`reserve-contract/src/lib.rs:143` (`amount < 0` in `set_outstanding_liabilities`)** — `<` -> `<=`. Killed by testing `set_outstanding_liabilities(&0)` succeeds and emits `LiabilitiesSetEvent` with `amount == 0`.
7. **`holder-insurance-pool/src/lib.rs` (unwired `test.rs` + 8 boundary mutants)** — `holder-insurance-pool/src/test.rs` was not declared with `#[cfg(test)] mod test;` in `lib.rs`, leaving 50 mutants surviving at baseline (`price_below_threshold`, `set_key_price`, `get_key_price`, `declare_trigger`, `trigger_price_drop`, `claim`, view getters, and reserve ratio checks). Wiring `mod test;` dropped surviving mutants from 50 to 8; the final 8 (`buy_cover` lines 122–124 `||` -> `&&` and `>` -> `==`/`>=`, line 143 `>` -> `>=`, and `withdraw_premium_surplus` line 320 `<` -> `==`/`<=`) were killed by testing each invalid input independently, `premium_rate_bps == 10_000`, exact 50% cover cap, and `-1` vs `0` surplus withdrawals.

### Other Target Modules (Measured Baseline)

| Module | Baseline Result | Surviving Mutants / Notes |
| --- | --- | --- |
| `common/src/guard.rs` | 1 caught, **0 missed**, 0 timeout, 2 unviable | 1 equivalent mutant (`ReentrancyGuard::exit`) excluded with rationale below. |
| `vesting-contract/src/lib.rs` | 38 caught, **0 missed**, 0 timeout, 7 unviable | Full coverage of cliff, linear release, and admin rotation logic. |
| `timelock/src/lib.rs` | 23 caught, **2 missed**, 0 timeout, 4 unviable | `TimelockContract::remove_active` (lines 239 and 246: body replacement with `()` and `!=` -> `==`). |
| `multisig-admin/src/lib.rs` | 24 caught, **22 missed**, 0 timeout, 10 unviable | `validate_signers` bounds/boolean conditions (8), `emit_action_event` (1), and timelocked threshold update lifecycle (`propose_threshold_update`, `execute_threshold_update`, `cancel_threshold_update`, `get_pending_threshold_update`: 13). |
| `creator-keys` modules (`math.rs`, `dynamic_fees.rs`, `curve_subscriptions_swaps.rs`, `vesting.rs`, `acl_roles.rs`, `badge_access_control.rs`) | Tracked via `.cargo/mutants.toml` (206 active mutants) | Pre-existing upstream compile error in `creator-keys/src/test_string_limits.rs` (`assert_symbol_format` visibility) currently blocks `cargo test -p creator-keys --lib`. `creator-keys/src/math.rs` can still be run directly against its integration suites (see command below); full `creator-keys` tracking activates automatically once upstream fixes `--lib` test compilation. |

## Excluded Mutants & Deferred Targets

Every exclusion in [`.cargo/mutants.toml`](../../.cargo/mutants.toml) must be listed below with an explicit reason:

| Exclusion / Deferral | Location | Reason |
| --- | --- | --- |
| `**/test.rs`, `**/test_*.rs`, `**/tests/**`, `**/*_tests.rs` | `.cargo/mutants.toml` (`exclude_globs`) | Test suites and test harnesses should not be mutated; only production contract code is under test. |
| `replace ReentrancyGuard::exit with \(\)` | `.cargo/mutants.toml` (`exclude_re`), `common/src/guard.rs:29` | **Equivalent mutant.** `ReentrancyGuard::exit(self)` consumes `self` by value and calls `drop(self)`. Replacing its body with `()` still drops `self` immediately when `exit` returns, producing identical storage and runtime behavior. |
| `access-control/src/lib.rs` | Deferred from `examine_globs` | Pre-existing failing unit test on `main` (`many_grants_leave_admin_role_readable_from_instance` expects `Admin` role in instance storage after migration to persistent storage). Re-add to `examine_globs` once that test is fixed upstream. |

## CI Automation

Defined in [`.github/workflows/mutants.yml`](../../.github/workflows/mutants.yml):

- **Pull Request Job (`mutants-pr`)**: Generates `pr.diff` against the base branch, detects changed workspace crates, and runs `cargo mutants --in-diff pr.diff` only on lines changed in the PR. Reports caught, missed, timeout, and unviable counts in the GitHub Actions job summary, emits a warning annotation for surviving mutants, and uploads the `mutants-pr-report` artifact (14-day retention).
- **Weekly Full Run (`mutants-weekly`)**: Scheduled every Monday at `03:00 UTC` (and manually via `workflow_dispatch`). Runs `./scripts/mutants.sh all`, writes the full report to the job summary, and uploads the `mutants-weekly-report` artifact (`mutants.out/`, 30-day retention).

## Running Mutation Tests Locally

Install `cargo-mutants`:

```bash
cargo install --locked cargo-mutants
```

Run against a single module, a single file, or the full target set:

```bash
# Single module
./scripts/mutants.sh fee
./scripts/mutants.sh curve
./scripts/mutants.sh reserve
./scripts/mutants.sh vesting
./scripts/mutants.sh auth

# Single file
./scripts/mutants.sh fee-discount-contract/src/lib.rs
./scripts/mutants.sh reserve-contract/src/lib.rs
./scripts/mutants.sh holder-insurance-pool/src/lib.rs

# Full target set
./scripts/mutants.sh all

# List mutants without executing tests
./scripts/mutants.sh all --list

# Test only mutants intersecting a local diff
git diff main...HEAD > pr.diff
./scripts/mutants.sh all --in-diff pr.diff

# Run creator-keys/src/math.rs directly against its integration test targets
./scripts/mutants.sh creator-keys/src/math.rs -- \
  -C --test -C math_parity \
  -C --test -C bonding_curve_reference \
  -C --test -C fee_rounding_invariants
```

The script prints a summary of **Caught**, **Missed**, **Timeout**, and **Unviable** mutants and lists every surviving mutant from `mutants.out/missed.txt`.

## How to Act on a Surviving Mutant

When [`scripts/mutants.sh`](../../scripts/mutants.sh) or the PR CI job reports a surviving (`MISSED`) mutant, follow this triage workflow:

1. **Inspect the mutant diff.**
   Open the generated diff in `mutants.out/diff/` (or download the `mutants-pr-report` / `mutants-weekly-report` artifact from GitHub Actions) to see the exact source change that went undetected.

2. **Check for a missing test assertion or boundary check (most common).**
   - Did a test call the function without asserting its return value, error variant, emitted event, or resulting storage state?
   - Did a boundary test miss an off-by-one comparison (`<` vs `<=`, `>` vs `>=`, `==` vs `!=`)?
   - Did a compound boolean guard (`a || b`) only get tested with both clauses invalid at once instead of each clause independently?
   - Did a test reference a production constant (e.g., `WINDOW` or `BPS_MAX`) instead of an independent expected value, hiding mutations to the constant itself?
   - **Action:** Write or strengthen a focused unit test that fails when the mutation is applied, then re-run `./scripts/mutants.sh <file>` to confirm the mutant becomes `CAUGHT`.

3. **Check for dead or redundant code.**
   - If no caller can ever reach or observe the mutated branch (for example, a duplicate guard already guaranteed by an earlier check), the branch may be dead code.
   - **Action:** Remove or simplify the redundant branch if safe, or document the defense-in-depth invariant and explain why it cannot be observed directly.

4. **Check for an equivalent mutant.**
   - A mutant is *equivalent* if the mutated program has identical observable behavior for all valid inputs (for example, `ReentrancyGuard::exit(self)` calling `drop(self)` explicitly versus implicitly dropping `self` on return).
   - **Action:** Add a narrow regex to `exclude_re` in [`.cargo/mutants.toml`](../../.cargo/mutants.toml) with an inline comment explaining why it is equivalent, **and** add a row to the [Excluded Mutants & Deferred Targets](#excluded-mutants--deferred-targets) table above.

5. **Handle timeouts.**
   - A `TIMEOUT` outcome usually means a loop counter or termination condition was mutated into an infinite loop (a caught bug). If a legitimate test is simply slow, inspect `mutants.out/timeout.txt` and optimize slow test setup or adjust `minimum_test_timeout` in [`.cargo/mutants.toml`](../../.cargo/mutants.toml).
