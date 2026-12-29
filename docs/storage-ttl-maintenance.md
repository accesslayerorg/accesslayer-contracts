# Contract storage TTL maintenance (#1409)

TTL extensions triggered only by reads and writes do not protect entries that
nobody touches. Quiet creators can have balances and configuration archived,
forcing a restore before users can act. `scripts/extend-storage-ttl.mjs`
proactively extends critical entries through Stellar RPC.

## Usage

```bash
npm install @stellar/stellar-sdk   # once, outside the repo if preferred
SOURCE_SECRET=<funding-secret> node scripts/extend-storage-ttl.mjs \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test Network ; September 2015" \
  --entries scripts/ttl-entries.testnet.json \
  --threshold-ledgers 1000 \
  --target-ttl-ledgers 10000 \
  --batch-size 10
```

Add `--dry-run` to list entries below the threshold, their live-until ledger,
and the estimated fee without submitting anything. Add `--restore-archived` to
restore already-archived entries before extending them.

The entries manifest is a JSON array (or `{ "entries": [...] }`) of:

```json
[
  {
    "contract": "C...",
    "key": "<base64 XDR LedgerKey>",
    "type": "persistent",
    "label": "creator:alice:balance"
  }
]
```

`type` must be `persistent`, `instance`, or `code`. Enumerate the critical keys
from contract views and emitted events, encode each as a `LedgerKey` XDR, and
store the manifest next to the deployment artifact. Code and instance keys
belong to the deployed contract; persistent keys include creator balances,
config, and distribution history.

## Behavior

- Reads `liveUntilLedgerSeq` for every entry via `getLedgerEntries` and
  compares it with `getLatestLedger()`; no wall-clock is used.
- Extends only entries whose remaining TTL is `<= --threshold-ledgers`.
  Rerunning immediately skips everything and submits no transactions.
- Batches footprint updates at `--batch-size` (max 50) per transaction to stay
  within network resource limits. Per-batch failures are reported per entry and
  do not stop later batches.
- Separate restore transactions are submitted only with `--restore-archived`.
- The funding secret is read from the env var named by `--source-secret-env`
  (default `SOURCE_SECRET`). It is never printed or accepted as an argument.

Dry-run fee estimate is `baseFee * (1 + 1)` per touched entry (one extend or
restore operation per transaction). Actual resource fees are set by the
network; `--base-fee` only controls the estimate shown in dry-run output.

## Recommended schedule and funding

- Run daily with `--threshold-ledgers 1000` (~1.4 hours on a 5-second ledger)
  and `--target-ttl-ledgers 10000`. Start with `--dry-run` and review the list.
- For quiet creators, include their balance/config persistent keys even when
  no activity is expected; that is the failure mode this script addresses.
- Use a dedicated maintenance account funded from the testnet faucet. Keep its
  secret in a secret store and inject it via `SOURCE_SECRET` in CI/runbooks.
  Budget roughly `touched entries * (baseFee + resource fee)` stroops; dry-run
  reports the entry count and a conservative base-fee estimate.

See [STORAGE_EXTENSION_PATTERN.md](./STORAGE_EXTENSION_PATTERN.md) for the
contract-side rules when adding new storage fields to deployed contracts.
