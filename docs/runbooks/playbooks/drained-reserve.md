# Playbook: drained or insolvent reserve

Use this playbook when reserve balances fall unexpectedly or no longer cover
tracked liabilities. Read the [incident response runbook](../incident.md) first
and assign an incident commander.

## Detection signals

- `ReserveContract.total_reserves()` declines unexpectedly or
  `is_solvent(liabilities)` returns `false`.
- `get_payment_base_reserve`, `get_payment_asset_reserve`,
  `get_escape_reserve`, `get_treasury_balance`, or `get_reward_pool_balance`
  change without a matching authorized accrual or deployment.
- Reserve events (`ReserveAccrued`, `ReserveDeployed`, `LiabilitiesSet`) do not
  reconcile with observed balance changes.
- Repeated payout failures, or a sharp unexplained balance change at a specific
  ledger.

## Actions

1. Apply the narrowest pause that stops the drain. Use
   `scripts/emergency/pause.sh pause` if the drain can continue through
   unrelated entry points; use `scripts/emergency/safe-mode.sh safe-mode` when
   only Risk operations are unsafe.
2. Capture a ledger-consistent snapshot with
   `scripts/emergency/snapshot.sh`, including reserves, treasury and reward
   balances, affected account balances, and pending records. Preserve
   transaction and event identifiers and reconcile liabilities independently.
3. Disable implicated keeper or automation credentials and review admin
   activity. Do not transfer or replenish funds until the root cause and
   authorization are understood.
4. Identify impacted users and amounts and prepare a reviewed remediation plan.
5. Escalate to SEV-0 if an active exploit is draining funds.

## Verification

- Reserve and liability figures reconcile to the same ledger, and every
  discrepancy has a documented cause.
- The vulnerable path fails in a testnet regression, and authorized reserve
  operations still work.
- A second reviewer confirms the deployed fix and recovery amounts before the
  IC considers resuming.
- Post-recovery balances and liabilities remain consistent through the agreed
  observation window.
