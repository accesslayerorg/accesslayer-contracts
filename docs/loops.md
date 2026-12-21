# Bounded storage loops

This inventory covers production loops that traverse persistent or instance
collections. A loop must either have a fixed maximum, process a bounded page,
or be paginated across entrypoints. New loops require a `// loop-bound:` note
and a matching entry here.

| Collection / operation | Bound | Behavior at the bound |
|---|---:|---|
| Indexed holder registry batch | `HOLDER_REGISTRY_BATCH_SIZE = 50` | Read one page; callers advance the offset. |
| Holder registry migration page | `MAX_HOLDER_REGISTRY_BATCH_SIZE = 100` | Process one page per migration call. |
| Key merge union | `MAX_MERGE_HOLDERS = 1_000` | Revert with `ContractError::TooManyItems`. |
| Governance / poll holder snapshots | `MAX_GOVERNANCE_HOLDERS` / `MAX_POLL_HOLDERS = 1_000` | Revert before snapshotting. |
| Snapshot cleanup ids | `MAX_SNAPSHOT_PRUNE_BATCH = 100` | Prune one bounded batch and resume on the next call. |
| Snapshot holders | `MAX_SNAPSHOT_HOLDERS = 100` | The snapshot write rejects a larger holder set. |
| Price alerts per key | `MAX_ACTIVE_ALERTS_PER_KEY = 16` | The alert list is capped before a trade read. |
| Price observation history | `MAX_PRICE_OBSERVATIONS = 100` | Old observations are removed from the ring buffer. |
| Announcement pages | `MAX_ANNOUNCEMENT_PAGE_SIZE = 100` | A page above the limit reverts. |
| Batch buy / sell / transfer | `MAX_BATCH_BUY_SIZE`, `MAX_BATCH_SELL_SIZE`, `MAX_BATCH_TRANSFER_SIZE` | Input length is checked before iteration. |
| Vault batch | `VAULT_MAX_BATCH = 10` | Input length is checked before iteration. |

The merge helper performs a second bound check after unioning both registries,
so two independently valid 1,000-holder registries cannot create a larger
in-memory vector. Snapshot cleanup advances its oldest-id pointer after each
bounded batch, so a later snapshot call resumes without duplicates.
