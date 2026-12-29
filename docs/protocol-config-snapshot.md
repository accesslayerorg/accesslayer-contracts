# Protocol-Wide Configuration Snapshot (`protocol-config-snapshot`)

The `protocol-config-snapshot` contract provides a single read-only aggregation and incident-triage entrypoint for reconstructing effective pause, fee, role, and limit settings across core Access Layer contracts at a specific ledger.

## Schema & Explicit Versioning

- `SNAPSHOT_SCHEMA_VERSION = 1`
- Every `ProtocolConfigSnapshot` carries `schema_version`, `snapshot_id`, `effective_ledger`, `effective_timestamp`, per-source `SourceRecord` metadata (`source_id`, `contract_address`, `contract_version`, `min_expected_version`, `status`), and `complete: bool`.
- Any incompatible payload or storage layout change must increment `SNAPSHOT_SCHEMA_VERSION` rather than mutating existing v1 fields in place.

## State Machine

1. **Uninitialized**: `Admin` and `Sources` are absent.
   - `get_sources`, `read_live_snapshot`, `capture_snapshot` return `SnapshotError::NotInitialized` (`2`).
   - `initialize(admin, sources)` transitions to **Active**, setting `NextSnapshotId = 1` and `LastSnapshotLedger = 0`.
2. **Active**:
   - `initialize(...)` returns `SnapshotError::AlreadyInitialized` (`1`).
   - `update_sources(caller, sources)` updates the registered source contract addresses and minimum expected versions, emitting `("SourcesUpdated", caller)`.
   - `capture_snapshot(caller, target_key, min_ledger)` queries all configured sources, persists `Snapshot(snapshot_id)` in persistent storage, advances `NextSnapshotId` and `LastSnapshotLedger`, and emits `("SnapshotCaptured", snapshot_id, effective_ledger)` with payload `complete: bool`.
   - `read_live_snapshot(target_key)` aggregates live chain state at the current ledger without mutating contract storage (`snapshot_id = 0`).

## Authorization Boundary

- **Admin-only mutations**: `initialize`, `update_sources`, and `capture_snapshot` require `caller.require_auth()` and `caller == Admin` (returning `SnapshotError::Unauthorized` (`3`) otherwise).
- **Read-only queries**: `read_live_snapshot`, `get_snapshot`, `get_latest_snapshot`, `get_sources`, and `schema_version` require no signer.
- **Nested calls**: Cross-contract queries to `creator_keys`, `safe_mode`, `access_control`, `treasury`, and `circuit_breaker` are strictly read-only (`try_*`) and never forward caller authorization.

## Failure & Missing-Data Behavior

Missing, unconfigured, or incompatible data is **never silently defaulted**:

| `SourceStatus` | Code | Meaning |
|---|---|---|
| `Ok` | `0` | Source responded and met `min_expected_version`. |
| `NotConfigured` | `1` | No contract address was configured for this source. |
| `CallFailed` | `2` | The nested cross-contract call trapped or returned an invocation error. |
| `IncompatibleVersion` | `3` | `contract_version < min_expected_version` or response decoding failed. |
| `MissingData` | `4` | Source responded, but required fields (e.g., `protocol_fee_recipient` or `target_key` for `circuit_breaker`) were unset. |

If any configured source has a status other than `Ok`, `snapshot.complete` is `false` and the affected fields remain `None`.

### `SnapshotError` Codes

- `1`: `AlreadyInitialized`
- `2`: `NotInitialized`
- `3`: `Unauthorized`
- `4`: `StaleLedger` (`current_ledger < min_ledger` or `current_ledger < last_snapshot_ledger`)
- `5`: `InvalidSourceConfig` (all five source addresses are `None`)

## Verifying Snapshots Against Chain State

Operators and incident responders can verify a persisted `ProtocolConfigSnapshot` against live chain state:

1. Fetch the persisted snapshot via `get_snapshot(snapshot_id)` or `get_latest_snapshot()`.
2. Confirm `schema_version == 1` and inspect `complete` plus each `SourceRecord.status` and `contract_address`.
3. For live comparison at the current ledger, call `read_live_snapshot(target_key)` and compare `pause`, `fees`, `roles`, and `limits` against the persisted snapshot or direct RPC queries (`stellar contract invoke`) on each recorded `contract_address`.
4. To verify historical state at `effective_ledger`, query the Soroban RPC archive / ledger entries for each recorded `contract_address` at `effective_ledger` and assert equality with the snapshot fields.
