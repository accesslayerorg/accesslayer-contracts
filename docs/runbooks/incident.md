# Incident response runbook

Use this runbook for the first hour of a suspected security incident or
production outage. Preserve evidence and limit additional impact before
restoring service quickly. Do not promise that funds are safe until the impact
has been established.

## 1. Severity levels

| Level | Examples | Initial response |
|---|---|---|
| **SEV-0 — Critical** | Active loss of assets, an exploitable write path, confirmed privileged-key compromise, or multiple users at immediate risk | Declare immediately, page the full response group, and evaluate emergency pause controls without waiting for a complete root-cause analysis |
| **SEV-1 — High** | Reserve insolvency, materially incorrect oracle pricing, widespread stuck transactions or keeper work, or sustained failure of a critical protocol function | Declare and page protocol operations and security; mitigate within minutes and escalate to SEV-0 if loss or exploitability is confirmed |
| **SEV-2 — Degraded** | Isolated keeper delay, stale data with no unsafe execution, or a recoverable partial outage | Assign an incident lead, monitor impact, and escalate if scope or risk increases |

When uncertain between levels, use the higher level until evidence rules it
out. Record the declaration time, evidence, and severity changes in the
incident log.

## 2. Roles, contacts, and escalation order

Assign named people in the incident channel. One person may cover more than one
role, but never let a role be assumed by nobody.

| Role | Responsibility | Approved contact channel |
|---|---|---|
| **Incident commander (IC)** | Declares severity, assigns tasks, maintains the timeline, and records pause/continue and recovery decisions after consulting security | On-call paging directory and incident channel |
| **Security lead** | Validates exploit and key-compromise signals, preserves evidence, coordinates independent review, and advises on containment | Security paging rotation and incident channel |
| **Protocol operator / key custodian** | Verifies deployment and network state, executes authorized transactions, confirms each result, and records ledger and transaction identifiers | Key-custodian paging rotation and incident channel |
| **Engineering lead** | Reproduces the failure on local/testnet environments, prepares the fix and regression test, and coordinates second-person review | Engineering paging rotation and incident channel |
| **Communications lead** | Publishes approved internal and public status updates and maintains the next-update time | Communications roster and incident channel |

**Escalation order:** on-call operator -> incident commander -> security lead ->
protocol/key custodian -> engineering lead -> communications lead.

For SEV-0, page the full group at the same time; do not wait for one role to
answer before contacting the next. If the IC or security lead is unreachable,
the first available on-call operator declares the incident and assigns a
temporary IC. Record unanswered contacts and continue containment.

Use the team's approved incident channel and paging directory for real contact
details. Do not put personal contact information, private keys, seed phrases,
or RPC credentials in this document or in the repository.

## 3. First-hour procedure and decision points

### 0–5 minutes: declare and preserve

- Open an incident channel, declare a provisional severity, and assign the IC,
  security, operator, engineering, and communications roles.
- Record UTC time, network, affected contract IDs, observed ledger and
  transaction IDs, alert source, and first known impact.
- Preserve relevant alerts and read-only RPC results. Do not alter or delete
  evidence.
- Stop scheduled deployments, upgrades, nonessential admin operations, and
  keeper retries that may make state harder to reason about.

**Decision point A — is an unsafe write path active now?** If yes, choose
containment immediately instead of waiting for a full diagnosis. Prefer the
narrowest control that stops the unsafe operation.

### 5–15 minutes: contain

Controls available in this repository:

| Control | What it blocks | Script / entry point |
|---|---|---|
| **Protocol pause** | All state-changing `creator-keys` operations; reads still work | `scripts/emergency/pause.sh pause` -> `pause(admin)`; recover with `pause.sh unpause` -> `unpause(admin)` |
| **Safe mode** | Risk actions while allowing Exit and Admin actions | `scripts/emergency/safe-mode.sh safe-mode` -> `SafeModeContract.set_mode(admin, SafeMode, reason)` |
| **Safe mode full pause** | All non-admin actions on `SafeModeContract` | `scripts/emergency/safe-mode.sh pause` -> `SafeModeContract.set_mode(admin, Paused, reason)` |
| **Timed platform pause** | Trading for a bounded period (1 second to 7 days); auto-resumes at expiry | `pause_all(admin, reason, max_duration_seconds)` on `creator-keys`; end early with `resume_all(admin)` |
| **Multisig platform pause** | Bonding-curve buys and sells across all keys | `pause_platform(signers)` on `creator-keys`; recovery uses `queue_platform_resume` then `resume_platform` after the 24-hour timelock |
| **Circuit breaker** | One key after a volume, price-impact, or swap-rate breach | `CircuitBreakerContract`; clear with `resume_trading(admin, key_id)` |

- Verify the deployed contract ID and current admin/control configuration from
  trusted read-only sources before submitting a transaction.
- If an admin key may be compromised, do not use it to transact. Use an
  independent, already-authorized path and escalate to the key custodian and
  security lead. Follow the admin-key-compromise playbook.
- Never unpause or exit safe mode as a test of whether mitigation worked. Use
  the [testnet drill](testnet-drill.md) only against a designated testnet
  deployment.
- Each emergency script is dry-run by default. Review the dry run first. Add
  `--execute` and type the exact confirmation phrase before a transaction is
  submitted.

**Decision point B — which control is sufficient?** Use protocol pause for an
unknown or broad write-path exploit. Use SafeModeContract safe mode when Risk
operations must stop but exits and admin actions must continue. Use timed pause
or the multisig control when the issue is limited to trading and the bounded or
multisig recovery path is acceptable.

### 15–30 minutes: snapshot and scope

- Once containment is verified, run `scripts/emergency/snapshot.sh` to export
  pause state, treasury and reward balances, reserves, and the listed account
  balances and pending records.
- Configure `STELLAR_RPC_URL` to the same RPC endpoint used by the selected
  Stellar CLI network. The snapshot script reads the latest ledger before and
  after collection and refuses to write the file if the ledger changes. It
  retries up to `--retries` times; never label partial output as a consistent
  snapshot.
- Identify affected contracts, creators, wallets, reserves, transactions, and
  the earliest potentially affected ledger. Preserve the raw command log and
  snapshot with restricted access.
- Reconcile observed balances and liabilities against a known-good prior
  state. Separate verified facts from hypotheses in the timeline.

### 30–60 minutes: choose the recovery path

- Engineering reproduces the issue locally or on testnet and prepares a
  regression test. Do not probe a live contract with exploit transactions.
- Security and a second engineer review the mitigation and affected-state
  analysis. Decide whether a contract upgrade, key rotation, keeper restart, or
  user remediation is required.
- Keep the protocol paused or in safe mode if the cause, impact, or fix remains
  uncertain.

**Decision point C — is recovery safe to start?** All of these must be true
before lifting a control:

- [ ] The vulnerability is fully understood and the root cause is identified.
- [ ] A fix is deployed or the unsafe condition is resolved and independently
      verified by a second engineer.
- [ ] Affected users and amounts are identified, and a remediation plan exists.
- [ ] Key rotation is complete if any privileged key may have been exposed.
- [ ] The IC records the go/no-go decision and the communications lead has the
      next status update ready.

For `SafeModeContract`, returning from `SafeMode` to `Normal` starts a
100-ledger timelock. Use `safe-mode.sh recover` to start it and
`safe-mode.sh activate-normal` after the timelock has elapsed. Verify the mode
after every change.

## 4. Communication steps

1. **Open the incident channel** and post the declaration message: UTC time,
   severity, IC name, affected network and contract IDs, known user impact, and
   next update time.
2. **Internal updates** happen at each decision point: containment chosen,
   containment verified, snapshot complete, root cause found, fix deployed, and
   recovery started. Include transaction and ledger identifiers, not secrets.
3. **Public updates** are posted by the communications lead on approved
   channels. State which functions are affected and what users should do. Do
   not claim funds are safe until verified. Do not publish exploit details that
   would increase user risk before a fix is deployed.
4. **Maintain the next-update time.** If there is no new information, still post
   a short update at the promised time.
5. **Closeout:** schedule a post-incident review, publish a post-mortem, and
   preserve the incident log and snapshot under restricted access.

## 5. Playbooks

Each playbook lists detection signals, actions, and verification steps:

- [Stale or suspect oracle](playbooks/stale-oracle.md)
- [Drained or insolvent reserve](playbooks/drained-reserve.md)
- [Admin key compromise](playbooks/admin-key-compromise.md)
- [Stuck keeper or delayed work](playbooks/stuck-keeper.md)

## 6. Script safety, logging, and secrets

All scripts are in [`scripts/emergency/`](../../scripts/emergency):

- Every script is dry-run by default and logs the commands it would run.
- `--execute` requires an interactive terminal and the exact confirmation
  phrase shown by the script. A mismatch exits without submitting anything.
  `snapshot.sh --execute` also requires the `SNAPSHOT <network> <contract>`
  confirmation phrase before it reads and writes the export.
- Every executed command, its output, and its exit status are appended to
  `$HOME/.local/state/accesslayer/incident-commands.log` with owner-only file
  permissions. Set `INCIDENT_LOG` to choose another restricted path.
- Pass a Stellar CLI key alias with `--source`. Scripts reject values that look
  like a Stellar secret key and reject seed phrases. Never pass a secret key,
  seed phrase, or RPC credential as an argument or environment value.
- Do not commit logs, snapshots containing sensitive data, or any key material.

Examples (replace IDs and the alias with approved testnet values):

```sh
# Dry run: show the commands without submitting.
bash scripts/emergency/pause.sh \
  --network testnet --contract <CONTRACT_ID> \
  --source incident-testnet --admin <ADMIN_ADDRESS>

# Submit after reviewing the dry run and typing the confirmation phrase.
bash scripts/emergency/pause.sh pause \
  --network testnet --contract <CONTRACT_ID> \
  --source incident-testnet --admin <ADMIN_ADDRESS> --execute

bash scripts/emergency/safe-mode.sh safe-mode \
  --network testnet --contract <SAFE_MODE_CONTRACT_ID> \
  --source incident-testnet --admin <ADMIN_ADDRESS> \
  --reason "incident containment" --execute

bash scripts/emergency/snapshot.sh \
  --network testnet --contract <CONTRACT_ID> \
  --source incident-testnet --output incident-snapshot.json \
  --records incident-records.tsv --execute
```

The snapshot `--records` TSV accepts these rows (tab-separated):

| Row | Contract read | Meaning |
|---|---|---|
| `balance CREATOR WALLET` | `get_key_balance` | Key balance for a wallet |
| `payment_reserve TOKEN` | `get_payment_asset_reserve` | Payment-asset reserve |
| `escape_reserve KEY_ID` | `get_escape_reserve` | Escape reserve for a key |
| `claimable_dividend CREATOR WALLET` | `get_claimable_dividend` | Pending dividend |
| `auction_pending CREATOR` | `is_auction_pending` | Pending auction state |
| `vault_pending_rewards CREATOR WALLET` | `get_vault_pending_rewards` | Pending vault rewards |

## 7. Testnet drill

Run the [testnet drill](testnet-drill.md) against a designated testnet
deployment before relying on these scripts during an incident. It exercises
protocol pause, timed pause, recovery, and optional SafeModeContract mode
changes, and records the result.
