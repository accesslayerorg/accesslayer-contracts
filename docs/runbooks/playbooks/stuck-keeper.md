# Playbook: stuck keeper or delayed work

Use this playbook when keeper work stops, lags, or submits unsafe or duplicate
operations. Read the [incident response runbook](../incident.md) first.

## Detection signals

- Expected keeper heartbeat or ledger progress stops, or pending work remains
  unchanged beyond its documented processing window.
- Retries produce duplicate submissions, sequence errors, or a growing backlog.
- `keeper_action`, `period_advanced`, or reward events stop while pending work
  exists, or keeper stats show a growing failed-submission count.
- A keeper is deregistering, unbonding, or slashed while work is still pending.

## Actions

1. Determine whether the keeper is only delayed or is submitting unsafe or
   duplicate operations. A delay alone does not justify a protocol-wide pause.
2. Stop automated retries if they may duplicate state changes. Preserve logs,
   pending identifiers, and the last successful ledger.
3. Check network/RPC health and signer availability without exposing
   credentials. Restart only after identifying the stuck operation and
   confirming idempotency and replay behavior.
4. If the stuck work can cause loss or unsafe state changes, apply the narrowest
   effective control with `scripts/emergency/safe-mode.sh safe-mode` or
   `scripts/emergency/pause.sh pause`.
5. Capture a ledger-consistent snapshot with
   `scripts/emergency/snapshot.sh` that includes pending records and balances.

## Verification

- The keeper resumes from the last confirmed state without duplicate effects.
- Pending work is resolved or has a documented owner and retry plan.
- Heartbeat and ledger progress remain healthy through the agreed observation
  window, and balances and pending records match the snapshot.
- If a pause was applied, the IC records the decision and the control is lifted
  only after the keeper is verified healthy.
