# Governance Timelock & Snapshot Voting Weight

Summary of time-locked admin configuration changes and snapshot-based governance voting weight in `creator-keys`.

## Time-Locked Admin Config Changes

- `propose_config_change(admin, change_type, payload)` records a proposal with a 48-hour delay.
- `execute_config_change(admin, proposal_id)` executes a matured proposal (panics with `AllocationLocked` if called before the delay elapses).
- `cancel_config_change(admin, proposal_id)` cancels a pending proposal.
- Supported change types: `UpdateFee`, `UpdateCurveExponent`, `UpdateTreasury`.
- Emitted events: `config_change_proposed`, `config_change_executed`, `config_change_cancelled`.

## Snapshot Voting Weight Capture

- `cast_vote_with_snapshot(creator_id, voter, poll_id, option_index)` votes using a snapshot balance rather than live post-proposal purchases.
- Snapshots are captured lazily on first vote from the holder's live balance at vote time, preventing post-proposal key purchases from inflating vote weight.
- `get_vote_snapshot` exposes the recorded snapshot balance for inspection.
