# Static Analysis and Dependency Policy

Access Layer runs three analyzers in CI on top of `cargo fmt`, `cargo clippy` and `cargo test`:

| Tool | What it checks | When it runs | Fails when |
| --- | --- | --- | --- |
| [Scout](https://github.com/CoinFabrik/scout-audit) (`cargo-scout-audit`, CoinFabrik) | Soroban-specific security detectors on contract code | Every pull request and push to `main` ([`static-analysis.yml`](../.github/workflows/static-analysis.yml)) | A **new** critical/high finding appears that is not in the reviewed baseline |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | RustSec advisories, licenses, crate sources and wildcard dependencies, using [`deny.toml`](../deny.toml) | Every pull request and push to `main` | A vulnerable, unmaintained, unsound or yanked crate is not reviewed; a license is not on the allow list; a crate comes from a git repository or registry other than crates.io |
| [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) | `Cargo.lock` against the RustSec advisory database | Weekly, Mondays 06:17 UTC, and on demand ([`cargo-audit.yml`](../.github/workflows/cargo-audit.yml)) | An advisory is not reviewed in `deny.toml`; the run opens or updates one tracking issue |

The same workflow also enforces two repository policies:

- **Pinned actions**: `scripts/static_analysis/check_pinned_actions.py` fails when a workflow `uses:` an action by tag or branch instead of a full commit SHA.
- **Suppression hygiene**: `scripts/static_analysis/check_suppressions.py` fails when a suppression has no reason, no expiry date, or has expired.

### Known limitation: Scout and the pinned toolchain

Scout 0.3.19 (the newest image) bundles `rustc 1.92.0-nightly`, which refuses to build this workspace because its crates declare `rust-version = "1.95.0"`. Scout therefore exits without a `report.json`, and the job records a warning and skips the baseline gate instead of failing. The gate still fails on any new critical/high finding as soon as a Scout image supports the toolchain; update `SCOUT_IMAGE` (tag and digest together) when one is published. The raw `scout.log` in the `scout-report` artifact shows the toolchain error.

## Reports and annotations

Every run uploads its reports as workflow artifacts. Open the workflow run in the **Actions** tab, scroll to **Artifacts**, and download:

| Artifact | Contents |
| --- | --- |
| `scout-report` | `report.json` and `report.md` from Scout, `scout.sarif`, `summary.md`, the raw `scout.log`, and `scout-baseline-candidate.json` (every current finding, for triage) |
| `cargo-deny-report` | `cargo-deny.jsonl` (every diagnostic), `cargo-deny.md` (summary), `licenses.json` (license inventory) |
| `cargo-audit-report` | `cargo-audit.json`, `cargo-audit.txt`, `new-advisories.json` and the tracking issue body |

Findings are also shown on the pull request:

- New Scout findings appear as inline annotations: `error` for a failing severity, `warning` for the rest. On pushes to `main` and pull requests from branches of this repository, Scout results are also uploaded to **Security → Code scanning** (category `scout`). Pull requests from forks get a read-only token, so they rely on the annotations.
- cargo-deny errors and warnings appear as annotations, and both jobs write a summary to the run's summary page.

## Running the checks locally

```bash
# cargo-deny (https://embarkstudios.github.io/cargo-deny/)
cargo install --locked cargo-deny
cargo deny check

# cargo-audit
cargo install --locked cargo-audit
cargo audit

# Scout: needs rustup, a nightly toolchain and dylint; see the Scout README.
cargo install --locked cargo-scout-audit
cargo scout-audit --output-format json,md-gh
python3 scripts/static_analysis/scout_gate.py --report report.json

# Repository policy scripts (Python 3.11+, standard library only)
python3 -m unittest discover -s scripts/static_analysis/tests
python3 scripts/static_analysis/check_pinned_actions.py
python3 scripts/static_analysis/check_suppressions.py
```

Scout is also published as a Docker image (`linux/amd64`). CI runs the same pinned image:

```bash
docker run --rm --platform linux/amd64 \
  -e INPUT_TARGET=/scoutme -e INPUT_SCOUT_ARGS="--output-format json,md-gh" \
  -v "$PWD:/scoutme" coinfabrik/scout:0.3.19
```

## Triage

When a check fails, decide in this order:

1. **Fix it.** Upgrade the dependency (`cargo update -p <crate>`), replace it, or change the contract code. This is the default.
2. **Prove it is a false positive.** Write down why the finding cannot happen here, such as a code path that is unreachable or a crate that only runs in the native test host and never in the contract WASM.
3. **Accept it for a limited time.** If a fix is not available yet, suppress the finding with a reason and an expiry date as described below, and link the issue that tracks the fix in the reason when there is one.

Changes to any suppression are reviewed like code. A reviewer checks that the reason is specific, that the expiry is realistic, and that the suppression is as narrow as possible (one advisory, one crate version, one finding).

### Scout severities

Scout labels each detector `Critical`, `Medium`, `Minor` or `Enhancement`. CI fails on new **critical** findings (and on `high`, should a detector use that label). New findings of other severities show as warnings and do not fail the build; fix them or add them to the baseline when you touch that code.

### The weekly cargo-audit issue

When the weekly run finds an advisory that `deny.toml` does not list, it opens an issue titled **cargo audit: unreviewed RustSec advisories**, or updates the one that is already open; it never opens a second one. A comment is added only when the set of advisories changes. Triage each advisory in the table, then close the issue once a run reports nothing new. The run fails while any advisory is unreviewed, so it stays visible in the Actions tab.

## Suppressing a finding

Every suppression needs a **reason** and an **expiry** date (`YYYY-MM-DD`). The expiry may be at most 180 days ahead. A suppression is valid through its expiry date and fails CI from the next day, which forces a fresh review: fix the finding, or renew the entry with an updated reason. `check_suppressions.py` enforces this for every kind of suppression below.

### RustSec advisories (`deny.toml`)

Add an entry to `[advisories].ignore`, one per line, using cargo-deny's own `reason` and `expiry` keys:

```toml
[advisories]
ignore = [
    { id = "RUSTSEC-2024-0436", reason = "paste is a compile-time proc-macro via soroban-env-host; no known vulnerability. Clears with a soroban-sdk upgrade.", expiry = "2027-03-31" },
    # Yanked crate versions are suppressed by crate and version.
    { crate = "spin@0.9.8", reason = "Pinned by soroban-wasmi in the native test host only.", expiry = "2027-03-31" },
]
```

A bare ID string (`"RUSTSEC-2024-0436"`) is rejected. The weekly cargo-audit run treats the same entries as reviewed, so there is one list for both tools.

### License exceptions, extra sources and duplicate-version skips (`deny.toml`)

cargo-deny has no expiry key for `licenses.exceptions`, `bans.skip`, `bans.skip-tree`, `sources.allow-git` or a registry other than crates.io in `sources.allow-registry`. Write each entry on its own line with a trailing comment:

```toml
[licenses]
exceptions = [
    { crate = "ring", allow = ["OpenSSL"] },  # reason: TLS only in the deploy tooling, not in contracts; expiry: 2027-03-31
]
```

Prefer an exception for one crate over adding a license to `allow`. Adding a license to `allow`, or a new source, changes the policy for every crate and needs its own pull request with maintainer review.

### Scout findings (baseline)

Reviewed Scout findings live in [`scripts/static_analysis/scout-baseline.json`](../scripts/static_analysis/scout-baseline.json). A finding is matched by detector, file and a fingerprint of its code snippet, so it keeps matching when unrelated edits move it to another line, and a new occurrence of the same detector still fails.

To add a finding to the baseline:

1. Download `scout-baseline-candidate.json` from the `scout-report` artifact of the failing run.
2. Copy the entry for the finding into `scout-baseline.json`.
3. Fill in `reason` and `expiry`:

```json
{
  "version": 1,
  "findings": [
    {
      "detector": "unprotected-update-current-contract-wasm",
      "severity": "critical",
      "file": "creator-keys/src/proxy.rs",
      "fingerprint": "3f1c2a9b0d4e5f67",
      "count": 1,
      "reason": "Upgrade is gated by the multisig admin and timelock; see docs/authorization-model.md.",
      "expiry": "2027-03-31"
    }
  ]
}
```

`count` is how many identical occurrences the entry covers (default 1). An expired entry, or one without a reason, no longer matches, so the finding fails again.

### Scout findings (inline)

Scout's `#[scout_allow(detector_name)]` attribute suppresses one finding at the code site. It must be directly preceded by a comment with a reason and an expiry:

```rust
// scout-suppress: reason: value is validated by require_valid_amount above; expiry: 2027-03-31
#[scout_allow(unsafe_unwrap)]
fn settle(env: Env, amount: i128) { /* ... */ }
```

Prefer the baseline for findings you plan to fix, and the inline form for permanent, local false positives that still need a periodic re-check.

## Pinned actions

Every remote action must be pinned to a full 40-character commit SHA, with the version in a comment:

```yaml
- uses: actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4
```

A tag or branch can be moved to new, unreviewed code; a commit SHA cannot. To update an action, look up the commit for the new release tag, replace the SHA and the comment together, and review the action's changes. Local actions (`./path`) are allowed, and `docker://` images must be pinned by `@sha256:` digest. The Scout image in `static-analysis.yml` is pinned by digest the same way.

## Updating the tools

Tool versions are pinned in the workflows: `CARGO_DENY_VERSION`/`CARGO_DENY_SHA256` and `SCOUT_IMAGE` in `static-analysis.yml`, and `CARGO_AUDIT_VERSION`/`CARGO_AUDIT_SHA256` in `cargo-audit.yml`. Update the version and its checksum or digest together, in a pull request of its own, so new findings from a newer tool are triaged separately from code changes.
