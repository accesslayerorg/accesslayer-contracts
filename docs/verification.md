# Verifying Deployed Contracts

Third parties and auditors can verify that any deployed AccessLayer Soroban contract matches the source code at a given Git tag or commit without any secrets or API keys.

## Prerequisites

- Docker
- Stellar CLI (`v30.0.1` or compatible)
- Public Soroban RPC URL (e.g. `https://soroban-testnet.stellar.org` or a public mainnet RPC)

## Pinned Build Environment

- Rust toolchain: pinned in [`rust-toolchain.toml`](../rust-toolchain.toml) (`1.95.0`, target `wasm32v1-none`)
- Stellar CLI & build flags: pinned in [`Dockerfile`](../Dockerfile) (`STELLAR_CLI_VERSION=30.0.1`, `--locked`, `SOURCE_DATE_EPOCH=0`, `--remap-path-prefix`)

## Automated Verification

Run [`scripts/verify-deployment.sh`](../scripts/verify-deployment.sh):

```bash
./scripts/verify-deployment.sh \
  --contract-id <CONTRACT_ID> \
  --package <CRATE_NAME> \
  --tag <GIT_TAG_OR_COMMIT> \
  --rpc-url https://soroban-testnet.stellar.org
```

The script checks out `<GIT_TAG_OR_COMMIT>` into a clean temporary directory, builds the pinned Docker image, compiles `<CRATE_NAME>` with `--locked` and path remapping, fetches the deployed WASM bytecode from the RPC, and prints `RESULT: MATCH` (exit 0) or `RESULT: MISMATCH` (exit 1).

## Manual Verification Against `releases.json`

Every tagged GitHub release (`v*`) attaches `releases.json` containing the `commit`, `rust_version`, `stellar_cli_version`, and `sha256` hash for each contract.

1. Download `releases.json` from the GitHub release.
2. Fetch the on-chain WASM:
   ```bash
   stellar contract fetch \
     --id <CONTRACT_ID> \
     --rpc-url <RPC_URL> \
     --network-passphrase "<PASSPHRASE>" \
     --out-file onchain.wasm
   ```
3. Compare `sha256sum onchain.wasm` against `.contracts.<crate>.sha256` in `releases.json`.
