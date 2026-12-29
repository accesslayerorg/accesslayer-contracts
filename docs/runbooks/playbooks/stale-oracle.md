# Playbook: stale or suspect oracle

Use this playbook when the TWAP oracle feed or a dependent price source may be
stale or manipulated. Read the [incident response runbook](../incident.md)
first and assign an incident commander.

## Detection signals

- `TwapOracleContract` observations stop updating, or the latest observation
  timestamp exceeds the configured freshness expectation.
- `get_twap` / `get_twap_1h` / `get_twap_4h` / `get_twap_24h` fail with
  `TWAPInvalid` or `UnsupportedWindow`, or the latest spot price diverges from
  independent market references beyond the agreed tolerance.
- Quotes move sharply without matching market activity, or swap recordings
  revert or repeat without new observations.
- `TWAPUpdated` events are missing or show prices that do not match trades.

## Actions

1. Confirm ledger timestamps and feed health from independent read-only sources.
   Rule out delayed indexing before changing contract state.
2. Stop keeper retries or automation that could publish or consume stale
   values. Preserve queue contents and last successful ledger.
3. If an unsafe quote can still be consumed, apply the narrowest effective
   control:
   - `scripts/emergency/safe-mode.sh safe-mode` to block Risk actions while
     keeping Exit and Admin actions available; or
   - `scripts/emergency/pause.sh pause` if unrelated writes are also unsafe.
4. Capture a ledger-consistent snapshot with
   `scripts/emergency/snapshot.sh` and preserve feed payloads, update
   transactions, and affected quote/trade identifiers.
5. Restore the oracle only from a trusted source through the documented
   authorization and review process. Do not manually inject a price without a
   second reviewer and the IC's approval.
6. Escalate to SEV-0 if loss or active exploitation is confirmed.

## Verification

- The latest observation timestamp is current and independent sources are
  within the configured tolerance through the agreed observation window.
- A read-only quote matches the expected calculation, and a stale update is
  rejected rather than accepted.
- A testnet regression reproduces the stale case and confirms rejection.
- Security and engineering sign off, and the IC records the resume decision.
