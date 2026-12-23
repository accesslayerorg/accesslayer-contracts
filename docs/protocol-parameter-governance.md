# Protocol parameter governance

The protocol admin calls `configure_protocol_governance(admin, key_id,
minimum_balance)` once to select the creator key whose holders constitute the
electorate. The minimum balance must be positive. Configuration cannot be
replaced while proposals are outstanding or used by a proposer to select a
smaller electorate. This path is separate from the older proposal contract in
`acl_dividend_twap_gov`.

`create_proposal(proposer, parameter, new_value, description)` requires the
proposer's authorization and at least the configured balance. `parameter` is
`ProtocolParameter::KeyPrice` (positive value) or `CurveSlope` (nonnegative).
Descriptions must contain 1–1024 bytes. The proposal snapshots total supply
and the balances in the key's holder registry, up to 1000 recorded holders.
Supply includes locked allocations; only recorded holder balances can vote.

The existing poll `cast_vote` API is preserved.
`cast_proposal_vote(voter, proposal_id, support)` requires the voter's authorization and
uses their snapshot balance, never a caller-supplied weight or a later balance.
Each address votes once. Transferring keys after creation does not move the
proposal's voting power. Voting closes exactly 72 hours after creation.

`execute_proposal(proposal_id)` is permissionless after a further 24-hour delay.
At least 10% of snapshot supply must participate, rounded up, and yes votes
must strictly exceed no votes. An executed proposal cannot run twice. Failed
quorum or approval returns `Unauthorized`; early execution returns
`TimelockNotElapsed`. The successful call updates the selected protocol
storage entry atomically with the executed marker. Other existing admin
configuration paths retain their authorization rules.

After `configure_protocol_governance`, the admin may call
`configure_protocol_ragequit(admin, ragequit_window_ledgers,
max_ragequit_bps)`. Both values must be positive and the cap may not exceed
10,000 bps. The window is bounded so the contract instance can remain live
through voting, the configured window, and the execution delay. These settings
apply to proposals created afterward; absent configuration leaves rage-quitting
disabled. A passed proposal opens its window after the 72-hour voting period
and closes it after the configured number of ledgers. The voting period's
ledger estimate uses the repository's five-second planning interval. Execution
still observes the existing 24-hour timestamp delay and waits for the
rage-quit window to close as well.

During the window, a snapshot holder may burn up to their snapshotted balance
if they voted against or abstained. Holders who voted for cannot exit. The
contract pays the floor-rounded pro-rata share of the key's escape reserve
(falling back to a retirement pool when present) into the holder's existing
claimable payout balance without applying trade fees. Exits reduce current
holder balance, supply, and reserve. Total exits for a proposal are capped at
`floor(snapshot_supply * max_ragequit_bps / 10_000)` keys.
`ragequit_open(proposal_id)` reports whether a passed proposal is currently in
that window.

`get_protocol_proposal` returns the parameter, value, description, snapshot
supply, deadlines, tallies and executed marker.

## Storage and events

New persistent `GovernanceKey` entries store configuration, the next ID,
proposals, snapshot weights, vote receipts, vote support, rage-quit terms, and
per-proposal exits. No existing storage variant or error code is changed.
Entries receive the standard full TTL window. Restore
archived governance entries before resuming governance; do not treat archived
configuration as a fresh deployment.

All variants use a `ProtocolGov` prefix: a Rust enum's type name is not part
of the encoded storage key. Regression tests compare the XDR encoding against
the older proposal and leaderboard keys and verify that leaderboard
configuration survives governance operations.

Events use the following topic and payload schemas:

| Meaning | Topics | Data |
| --- | --- | --- |
| ProposalCreated | `gov_new`, proposer | `ProtocolProposal` |
| VoteCast | `gov_vote`, proposal ID, voter | support, snapshot weight |
| Ragequit | `ragequit`, proposal ID, holder | `RagequitEvent` |
| ProposalExecuted | `gov_exec`, proposal ID | executed `ProtocolProposal` |

Regression coverage checks the eligibility threshold, frozen voting weights,
duplicate votes, exact 10% quorum, the 72h plus 24h boundary, all four event
types, parameter persistence and replay rejection. Rage-quit tests cover
vote-side eligibility, abstentions, payout and reserve accounting, the exit
cap, execution blocking, and expiry.
