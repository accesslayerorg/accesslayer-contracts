# Contract lifecycle and economics hardening

This note records the state-transition rules and compatibility limits for the
creator-key merge, trade-volume, batch-trade, and auction surfaces. It is not a
claim that the four systems are interchangeable or that an event represents a
completed token transfer.

## Creator-key merge lifecycle

The vote-based `propose_merge` / `vote_merge` / `execute_merge` flow snapshots
the union of the two holder registries, each holder's voting weight, and each
holder's liquid and aggregate staked balance under both key IDs. It also
snapshots position-based stake records, simple-staking unlock ledgers, simple
stake totals, and staking reward-pool state. Execution requires the existing
66% approval threshold and rechecks these records plus proposal-time supply,
holder membership, and per-key balances before any migration writes. Any
post-proposal buy, sell, transfer, holder change, stake/unstake, stake extension,
reward accrual, or balance redistribution invalidates execution with
`ActionNotPending`; the
creators must make a new proposal and collect votes on the new state. A live
ownership handover on either key also blocks proposal, voting, and execution
until the handover is resolved.

Active vote delegation is an unsupported merge state: both the vote-based and
legacy direct merge reject a key if delegation state is present for a holder
in its holder registry. Revoke delegation on both keys before proposing a
merge. Delegation records are not rewritten or deleted by merge execution.
Subscription tiers and records remain attached to their original key ID;
execution does not delete or rewrite them, and callers must continue to query
the source key for subscription state. They are not implicitly combined with
target-key tiers.

For each eligible position, the configured conversion is rounded down
independently:

$$
\operatorname{scaled}(x,r)=\left\lfloor\frac{x\,r}{10{,}000}\right\rfloor.
$$

No remainder is carried between holders or between the two source keys. Any
fractional remainder is discarded. Position-level stake records and
receipt-NFT metadata use the same floor rule where the existing migration
helper supports them. Simple-staking totals are scaled separately from
position-reward pool totals; a holder's merged simple-staking unlock ledger is
the later of the two source unlock ledgers. Dividends for snapshotted holders
are settled before liquid balances are rewritten. Reward-pool totals are
combined with checked arithmetic; the available pool is not haircut by the key
conversion ratio. Stake rounding dust is not redistributed across holders. Any
overflow aborts the transaction under Soroban transaction rollback semantics.

### Compatibility and unsupported merge state

The new per-proposal liquid/staked balances, stake positions, unlock ledgers,
simple-staking totals, and reward-pool snapshots are additive storage entries;
existing storage variants, public reads, and merge
event topics are unchanged. A proposal created before these snapshots existed has no per-key
balance snapshot and therefore fails closed at execution with `ActionNotPending`;
create a new proposal after the upgrade. No bulk rewrite of existing holder
balances is required.

The repository also exposes a legacy `merge` / `finalize_merge` path. It is not
the same lifecycle as the vote-based flow. It currently does not provide a
complete migration for vote delegations, subscription tiers/subscriptions,
all reward-debt snapshots, the simple-staking aggregate/unlock indexes, or
pending ownership handovers. Do not treat that API as a safe substitute for the
vote-based migration. In particular, subscription records are not enumerable
in the existing layout, so a contract-only migration cannot discover all
legacy subscribers without a separately versioned index/backfill. These states
must be preserved through an explicit alias/index migration or merges must be
operationally blocked until a migration is deployed; silently deleting or
assuming they migrated is unsupported.

A future storage/API migration must specify how conflicting tier IDs and
multiple delegations combine, how reward debt and unlock ledgers are rebased,
and whether pending ownership proposals are cancelled or transferred. Those
choices must be versioned; changing old key encodings or event topics is not an
acceptable migration strategy.

## Eligible volume policy and consumer boundary

The intended canonical reference measure for an executed creator-key trade is
gross quote notional, before fees, in the chain's canonical XLM base unit. A
successful buy or sell contributes once at execution; failed/reverted calls,
non-trade transfers, and self-trades contribute zero. Fees are not subtracted
from eligible volume. The epoch is the execution ledger timestamp, not a
client-submitted timestamp; late indexer/consumer processing must retain that
original epoch and must deduplicate by an execution identifier before applying
incentives. Creator-key trades already use raw curve-price base units, so no
second decimal conversion is applied.

Reference cases (all amounts are canonical base units):

| Executions in epoch | Eligible volume |
| --- | ---: |
| buy 1,000; sell 600 | 1,600 |
| failed buy 5,000; successful transfer 500 | 0 |
| self-trade buy 900 | 0 |
| buy gross 1,000 with 25 fee | 1,000 |
| execution at the epoch boundary, processed by consumer later | count 1,000 in execution epoch, once |

This policy is **not yet enforced across all listed consumers**. `key-analytics`
reads creator-keys cumulative gross volume; `lp-reward-contract` accrues a
caller-supplied fee amount (a different metric); `seasonal-rewards` accepts
wallet-submitted stats; and `fee-discount-contract` accepts wallet-submitted
volume. They therefore cannot currently be treated as equal calculations or
trusted volume attestations. A safe integration requires an authenticated
creator-keys source/event and idempotent execution IDs, plus a migration plan
for existing consumer configurations and earned balances. The consumer-boundary
and fee documents should be updated alongside that integration, not by
reinterpreting old cumulative values in place.

## Batch-trade transaction boundary

`batch-trade-contract::batch_swap` is currently a **quote-only** operation: it
reads each market snapshot, computes at most 15 independent quotes, checks each
slippage limit, then emits one batch quote event. It does not call token,
creator-key, fee, or position contracts and does not transfer or write trading
balances. Duplicate keys are allowed and quoted independently against the same
stored market snapshot; they do not simulate sequential fills. Therefore a
failed quote or slippage check returns before the batch event and cannot leave a
partial leg, but this is not proof of atomic multi-contract trade execution.

If execution is later added, the transaction-wide success condition must be
that every leg, fee transfer, position update, and volume update succeeds. Any
external error must propagate (not be caught and treated as success); tests
must inject a failure at each leg and assert that every balance, fee, volume,
position, and event is unchanged. Duplicate legs/repeated assets must be
aggregated or explicitly sequenced against the post-prior-leg state, and the
15-leg limit must remain enforced before external calls.

## Auction settlement ordering and funds

### Launch auction

Rule version 2 bids are eligible only for `timestamp < end_time`; settlement is allowed at
`timestamp >= end_time`. Bids are ranked by amount descending, with `Bid.id`
ascending as the stable tie-break (earliest accepted bid wins a cutoff tie).
The uniform clearing price is the lowest winning bid; each winning bid is
accounted at that price, and losing bids/excess winning escrow are reflected in
the remaining per-bidder escrow record. Repeated settlement fails with
`AlreadySettled`. Arithmetic overflow in counters, escrow, time, or raised
amount fails with the appended `AuctionError::ArithmeticOverflow`.

The launch-auction contract does not invoke a token contract. Its escrow values
and refund counts are internal accounting, not completed external refunds.
Failed external refund handling is therefore not applicable until a token
payout or pull-claim integration exists.

### Sealed launch auction

Commit/reveal windows are ledger-sequence based: bids require
`sequence < bid_end`, reveals require `bid_end <= sequence < reveal_end`, and
settlement requires `sequence >= reveal_end`. A reveal must be at least the
auction minimum price, request nonzero quantity, match its commitment, and be
covered by `deposit >= price * quantity`; absent bidders fail with
`BidNotFound`. Rule version 2 ranks revealed bids by price descending and
preserves original submission order for equal prices. Quantities are allocated
in that order up to supply; the clearing price is the price of the last
accepted (marginal) bid, or zero when no bid is accepted. Per-bidder allocations
are stored additively and exposed by `get_allocation`; the stored `Bid` and
`Auction` shapes and settlement event topics are unchanged. As with
launch-auction, deposits and settlement values are not external token transfers
or claims. Rule version is exposed by `get_auction_rule_version`.

### English auction

The first accepted bidder at a given amount remains the leader: the next bid
must exceed the current bid by at least the greater of one base unit and the
floored configured basis-point increment. This removes equal-price replacement
when the configured increment is zero or rounds to zero. Current English
auction bids/refunds are event/accounting intents only; this module does not
escrow currency or transfer keys/proceeds. Refund failure rollback cannot be
claimed until those interactions exist.

## Event, error, and storage compatibility

Existing public read shapes and event topics remain unchanged in these updates.
The launch-auction and sealed-launch-auction error additions are appended with
new numeric codes; existing codes are not renumbered. The merge's new liquid
and staked `MergeSnapshotBalance` / `MergeSnapshotStakedBalance` entries and
sealed-auction allocation records are additive. No existing record is rewritten
in place. Launch and sealed auction rule version 2 is exposed by an additive
read method; it documents intentional behavior changes without changing
existing event payloads. See also
[error-codes.md](error-codes.md), [storage-layout.md](storage-layout.md),
[fee-assumptions.md](fee-assumptions.md), and
[acl-limits-merge-sunset-spec.md](acl-limits-merge-sunset-spec.md).
