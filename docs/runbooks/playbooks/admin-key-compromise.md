# Playbook: admin key compromise

Use this playbook when an admin or privileged signer key may be exposed or
misused. Read the [incident response runbook](../incident.md) first; this case
is normally SEV-0.

## Detection signals

- An unrecognized admin-authenticated transaction, an unexpected admin or
  configuration change, or unexpected signing activity.
- Secret material appears in a system, log, device, or message accessible to an
  unauthorized person.
- The key custodian cannot establish exclusive control of the signing
  environment.
- Signing occurs from an unexpected IP, device, or time window.

## Actions

1. Declare SEV-0. Do not use the suspected key and do not copy it into a CLI
   command, log, issue, or chat. Preserve the transaction and access evidence.
2. Use an independent, already-authorized multisig or emergency control to stop
   unsafe activity. Do not call `pause.sh` or `safe-mode.sh` with the suspected
   key. If no independent authority exists, escalate to security and governance
   immediately; do not assume the compromised key is safe.
3. Review recent admin actions and affected contracts. Rotate or revoke the key
   only through the documented governance process and only after confirming the
   replacement authority is independent and available.
4. Keep affected operations paused or in safe mode while reviewing deployments,
   signers, automation, and any external system that held the credential.
5. Preserve evidence, then remove the exposed credential from every system that
   held it.

## Verification

- The compromised key is no longer authorized on every affected control path.
  Verify on-chain admin and multisig membership from a trusted read-only source.
- New signing authority is independently tested on testnet and protected by the
  approved custody process.
- Security confirms there are no unexplained admin transactions after rotation.
- The IC approves resumption only after the new authority and all affected
  contracts are verified.
