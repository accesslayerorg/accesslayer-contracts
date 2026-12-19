# Storage TTL Policy and Archival Restoration

## Overview

Soroban persistent storage entries expire if their Time-To-Live (TTL) is not extended before the network ledger advances past their `live_until_ledger`. Expired persistent entries are moved to archival storage and must be restored before any contract operation can read or update them.

## Centralized TTL Policies (`common/src/ttl.rs`)

All storage class and entry-type TTL constants live in `common/src/ttl.rs`:

| Entry / Storage Class | Policy Constant | Threshold (Ledgers) | Extend To (Ledgers) | Max Bump (Ledgers) |
| --- | --- | --- | --- | --- |
| Contract Instance | `INSTANCE_POLICY` | `17,280` (~1 day) | `518,400` (~30 days) | `518,400` |
| Persistent Balances | `BALANCE_POLICY` | `518,400` (~30 days) | `1,036,800` (~60 days) | `1,036,800` |
| Persistent Escrows | `ESCROW_POLICY` | `172,800` (~10 days) | `518,400` (~30 days) | `518,400` |
| Persistent Vesting | `VESTING_POLICY` | `518,400` (~30 days) | `1,036,800` (~60 days) | `1,036,800` |
| Persistent Claims | `CLAIM_POLICY` | `172,800` (~10 days) | `518,400` (~30 days) | `518,400` |
| Temporary Entries | `TEMPORARY_POLICY` | `17,280` (~1 day) | `34,560` (~2 days) | `34,560` |

## Permissionless `bump(keys)` and Monitoring View

- `bump(keys)` extends only existing valid keys within the configured `max_bump` and safely ignores missing keys.
- `entries_nearing_expiry(address, threshold)` returns `ExpiryEntry` records for entries owned by `address` whose `estimated_expiry_ledger <= current_ledger + threshold`.

## End-to-End Archival Restoration Steps

1. **Detect**: Query `entries_nearing_expiry(address, threshold)` or inspect Soroban RPC `getLedgerEntries` for expired persistent keys.
2. **Restore**: Submit a `RestoreFootprintOp` via Stellar CLI:
   ```bash
   stellar contract restore \
     --id <CONTRACT_ID> \
     --source-account <SOURCE> \
     --network <testnet|mainnet> \
     --durability persistent \
     -- <METHOD> [ARGS...]
   ```
3. **Retry**: Re-invoke the failed contract operation (e.g. `claim_vested`, `withdraw`, `claim`), or use the automated helper:
   ```bash
   ./scripts/restore-archived-entries.sh \
     --contract-id <CONTRACT_ID> \
     --source <SOURCE> \
     --network testnet \
     -- claim_vested --vest_id 1
   ```
4. **Prevent Future Expiry**: Call `bump(keys)` periodically before `threshold` is reached.
