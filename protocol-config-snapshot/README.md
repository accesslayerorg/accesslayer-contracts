# protocol-config-snapshot

Read-only aggregation and incident-triage snapshot contract for Access Layer.

Captures effective pause, fee, role, and limit configuration across core protocol contracts at a specific ledger without silently defaulting missing or incompatible values.

See [`docs/protocol-config-snapshot.md`](../docs/protocol-config-snapshot.md) for the state machine, authorization boundary, error behavior, and chain-state verification guide.
