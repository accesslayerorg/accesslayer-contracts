# Bounded storage loops

This inventory covers production loops that traverse persistent or instance
collections in the contracts. A loop must either have a fixed maximum, process
a bounded page, or be paginated across entrypoints. New loops over a stored
collection require a `// loop-bound: <reason>` comment and a matching entry in
this document. `python3 scripts/check-unbounded-loops.py` enforces the comment
and `make loops-check` runs the lint and its self-test.

| Collection / operation | Bound | Behavior at the bound |
|---|---:|---|
| Indexed holder registry batch reads | `HOLDER_REGISTRY_BATCH_SIZE = 50` | Read one page; callers advance the offset. |
| Holder registry range / TTL / migration views | `MAX_HOLDER_REGISTRY_BATCH_SIZE = 100` | A page above the limit reverts. |
| Key merge union (`key_merge::merge`, merge proposal and execution) | `MAX_MERGE_HOLDERS = 1_000` | Bounded registry read and union revert with `ContractError::TooManyItems`. |
| Snapshot cleanup ids (`prune_old_snapshots`) | `MAX_SNAPSHOT_PRUNE_BATCH = 100` | Prune one bounded batch; the saved oldest-id cursor resumes on the next call without duplicates. |
| Snapshot holder entries | `MAX_SNAPSHOT_HOLDERS = 100` | The snapshot write rejects a larger holder set; cleanup loops over at most this many per snapshot. |
| Governance / poll holder snapshots | `MAX_GOVERNANCE_HOLDERS` / `MAX_POLL_HOLDERS = 1_000` | Revert with `SnapshotHolderLimitExceeded` before snapshotting. |
| Price alerts per key | `MAX_ACTIVE_ALERTS_PER_KEY = 16` | The alert list is capped before a trade scans it. |
| Price alerts per wallet | `MAX_ACTIVE_ALERTS_PER_WALLET = 10` | The wallet limit is checked before an alert is added. |
| Price observation history | `MAX_PRICE_OBSERVATIONS = 100` | The ring buffer drops old observations. |
| Leaderboard snapshots | `MAX_RETAINED_SNAPSHOTS = 100` | Old snapshots are pruned beyond the retained window. |
| Announcement pages | `MAX_ANNOUNCEMENT_PAGE_SIZE = 100` | A page above the limit reverts. |
| Batch buy / sell / transfer / airdrop | `MAX_BATCH_BUY_SIZE`, `MAX_BATCH_SELL_SIZE`, `MAX_BATCH_TRANSFER_SIZE`, `MAX_AIRDROP_RECIPIENTS` | Input length is checked before iteration. |
| Whitelist batch updates | `MAX_WHITELIST_BATCH_SIZE = 100` | Input length is checked before iteration. |
| Vault batch deposit / withdraw | `VAULT_MAX_BATCH = 10` | Input length is checked before iteration. |
| Poll options | `MAX_POLL_OPTIONS = 4` | Option count is checked before iteration. |

The merge helpers check the bound both before reading and while unioning the two
registries, so two independently valid 1,000-holder registries cannot create a
larger in-memory vector. Snapshot cleanup advances its oldest-id pointer after
each bounded batch, so the next `take_snapshot` call resumes where the last one
stopped. Dividend and revenue payouts credit per-holder pending balances that
holders pull with the existing claim entrypoints, so the caller-controlled
loops stay bounded by the snapshot and registry page limits above.
