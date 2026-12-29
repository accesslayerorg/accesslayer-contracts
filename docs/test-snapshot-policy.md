# Test Snapshot Policy

Soroban's test environment (`soroban_sdk::Env::default()`) writes execution snapshots into `<crate>/test_snapshots/` whenever tests run. Committing those raw outputs creates thousands of noisy JSON files that inflate pull request diffs and cause merge conflicts.

## Policy Summary

1. **Disposable `test_snapshots/` are never committed.**
   - `**/test_snapshots/` is listed in [`.gitignore`](../.gitignore), so running `cargo test --workspace` leaves the git working tree clean.
   - CI fails if any file under `test_snapshots/` is tracked in git.

2. **Curated golden snapshots live in [`golden_snapshots/`](../golden_snapshots/).**
   - Only intentionally selected regression snapshots are committed under `golden_snapshots/<crate>/`.
   - All files under `golden_snapshots/**` are marked `linguist-generated=true` in [`.gitattributes`](../.gitattributes) so GitHub collapses them in PR diffs.
   - Every retained snapshot is checksummed in [`golden_snapshots/MANIFEST.sha256`](../golden_snapshots/MANIFEST.sha256) and verified in CI by [`scripts/check-golden-snapshots.py`](../scripts/check-golden-snapshots.py).

## Retained Golden Snapshots

| Snapshot | Purpose |
|---|---|
| `creator-keys/buy_extends_instance_ttl.1.json` | Regression evidence for `buy_key` instance TTL extension and fee/balance state transitions. |
| `creator-keys/contract_current_version_succeeds.1.json` | Regression evidence for current contract version check and initialization state. |
| `timelock/queue_enforces_minimum_delay.1.json` | Regression evidence for timelock minimum delay enforcement on queued governance actions. |
| `creator-keys-factory/only_admin_manages_allowed_creators_and_init_is_once.1.json` | Regression evidence for factory admin authorization and single-initialization guard. |

## Updating Golden Snapshots

If a deliberate contract change alters a retained golden snapshot:

1. Copy the updated snapshot into `golden_snapshots/<crate>/<file>.json`.
2. Regenerate `golden_snapshots/MANIFEST.sha256`:
   ```bash
   (cd golden_snapshots && shasum -a 256 creator-keys/*.json timelock/*.json creator-keys-factory/*.json > MANIFEST.sha256)
   ```
3. Explain in the pull request why the golden snapshot changed, and verify with:
   ```bash
   python3 scripts/check-golden-snapshots.py
   ```
