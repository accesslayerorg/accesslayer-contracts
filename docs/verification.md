# Verifying a deployment

This guide lets anyone — a user, auditor or integration partner — check that the
wasm running at a Soroban contract id is the same binary that the published
source commit builds. No account, API key or secret is required.

The check has two halves:

1. **Rebuild**: compile the release commit with the pinned toolchain and record
   the SHA-256 of the wasm.
2. **Compare**: fetch the deployed wasm from a public Soroban RPC endpoint and
   compare its SHA-256 with the rebuild.

If the two hashes match, the deployed bytecode came from that commit and that
toolchain. If they differ, stop and treat the deployment as unverified.

## Pinned build inputs

| Input | Value | Where it is pinned |
|---|---|---|
| Rust | `1.90.0` | [`rust-toolchain.toml`](../rust-toolchain.toml), `Dockerfile.release` |
| Rust target | `wasm32v1-none` | [`rust-toolchain.toml`](../rust-toolchain.toml), `Dockerfile.release` |
| Soroban SDK | `22.0.11` | [`Cargo.toml`](../Cargo.toml), [`Cargo.lock`](../Cargo.lock) |
| Stellar CLI | `22.0.1` | `Dockerfile.release`, [`releases.json`](../releases.json) |
| Base image | `rust:1.90.0-bookworm` by digest | `Dockerfile.release` |
| Dependencies | locked | `Cargo.lock` (`cargo build --locked`) |

[`releases.json`](../releases.json) is the single readable record of these pins
plus every released wasm hash and the contract ids it was deployed to. CI runs
`python3 scripts/release-metadata.py validate`, which fails if the pins drift
between `releases.json`, `rust-toolchain.toml`, `Cargo.toml` and
`Dockerfile.release`.

## Quick verification

```bash
git clone https://github.com/accesslayerorg/accesslayer-contracts.git
cd accesslayer-contracts
git checkout v0.1.0                       # the release being verified
scripts/verify-deployment.sh \
  --ref v0.1.0 \
  --contract-id C... \
  --network testnet
```

The script rebuilds the tag in the pinned container, fetches the deployed wasm
from the public RPC, prints both hashes and ends with one of:

```text
RESULT: MATCH
RESULT: MISMATCH
```

Exit codes:

| Code | Meaning |
|---|---|
| `0` | `MATCH` — deployed wasm hash equals the rebuild |
| `1` | `MISMATCH` — hashes differ; do not trust the deployment |
| `2` | `ERROR` — bad arguments, missing tool, RPC failure or malformed wasm |

## Requirements

- Git, Bash, `python3`, and either Docker or the pinned Rust toolchain.
- For the on-chain lookup: the Stellar CLI `22.0.1` on `PATH`, or `STELLAR_BIN`
  pointing at it. Install it from the official release and verify the tarball:

  ```bash
  curl -fsSLO https://github.com/stellar/stellar-cli/releases/download/v22.0.1/stellar-cli-22.0.1-x86_64-unknown-linux-gnu.tar.gz
  echo "02cb00cf57ce8f432e0cc1653a1b603353a97079c22a8370dac60c21eca18fe3  stellar-cli-22.0.1-x86_64-unknown-linux-gnu.tar.gz" | sha256sum -c -
  tar -xzf stellar-cli-22.0.1-x86_64-unknown-linux-gnu.tar.gz -C "$HOME/.local/bin" stellar
  stellar --version   # stellar 22.0.1
  ```

  The script warns if the CLI version differs and fails under `--strict-tools`.

Nothing in this flow signs a transaction. `stellar contract fetch` only reads
public ledger entries, so a funded identity or network secret is never needed.

## Manual reproduction

The verifier wraps these steps; run them by hand if you want to inspect each
artifact.

### 1. Rebuild the commit

```bash
scripts/build-wasm.sh --ref v0.1.0 --out-dir dist
```

This exports the tag with `git archive` (never the working tree) and builds
inside `Dockerfile.release`. The output is:

```text
dist/creator_keys.wasm
dist/creator_keys.wasm.sha256
dist/build-info.json
```

`build-info.json` records the commit, package, target, rustc/cargo/Stellar CLI
versions and the wasm hash, with no timestamps.

Without Docker, install the pinned toolchain and use the host build:

```bash
rustup toolchain install 1.90.0 --component rustfmt clippy --target wasm32v1-none
scripts/build-wasm.sh --ref v0.1.0 --local --out-dir dist
```

The local script refuses to run when the host `rustc` is not exactly the pinned
version.

### 2. Note the rebuilt hash

```bash
sha256sum dist/creator_keys.wasm
```

Compare it with the entry for the tag in
[`releases.json`](../releases.json) or the `.sha256` file attached to the GitHub
release. They must be identical.

### 3. Fetch the deployed wasm

```bash
stellar contract fetch \
  --id C... \
  --network testnet \
  --out-file deployed.wasm
sha256sum deployed.wasm
```

For a custom RPC endpoint, replace `--network testnet` with
`--rpc-url https://your-rpc.example`.

### 4. Compare

Both digests must be the same 64-character hex string. `scripts/verify-deployment.sh`
does exactly this and exits non-zero on a difference.

## What makes the build reproducible

- The source is a `git archive` of the requested commit. Uncommitted changes,
  the checkout path and the build user cannot influence the result.
- Dependencies are resolved by the committed `Cargo.lock` and
  `cargo build --locked` refuses to update them.
- The release image pins the Rust version and the Stellar CLI tarball checksum.
- `--remap-path-prefix` rewrites the build directory, `CARGO_HOME` and
  `RUSTUP_HOME` to fixed virtual paths, so the artifact does not depend on where
  it was built.
- `CARGO_INCREMENTAL=0`, `SOURCE_DATE_EPOCH=0`, `TZ=UTC` and `LC_ALL=C.UTF-8`
  remove remaining environment inputs.
- The release profile in [`Cargo.toml`](../Cargo.toml) already fixes
  `codegen-units = 1`, `lto = true`, `opt-level = "z"` and `strip = "symbols"`.

CI enforces this with the `Reproducible WASM build (two clean containers)` job,
which runs `scripts/repro-check.sh`: two independent image builds from a fresh
export, and a failure if the two hashes differ. Locally the same check runs with:

```bash
scripts/repro-check.sh --ref <commit-or-tag>
```

### Known limits

- Reproducibility is guaranteed for the same architecture (the release image is
  `linux/amd64`). A wasm build on another host architecture or with a patched
  compiler is expected to differ; rebuild in the pinned container to get the
  published hash.
- `cargo build` needs network access the first time to download locked crates.
- If a contract is upgraded, its on-chain wasm changes: verify the contract id
  and the release entry for the commit that was actually deployed.

## releases.json

```json
{
  "schemaVersion": 1,
  "build": {
    "rust": "1.90.0",
    "rustTarget": "wasm32v1-none",
    "stellarCli": "22.0.1",
    "stellarCliSha256": "02cb...",
    "sorobanSdk": "22.0.11",
    "dockerfile": "Dockerfile.release",
    "buildScript": "scripts/build-wasm.sh"
  },
  "releases": [
    {
      "tag": "v0.1.0",
      "commit": "<40-character sha>",
      "package": "creator-keys",
      "wasmFile": "creator_keys.wasm",
      "wasmSha256": "<64-character sha256>",
      "wasmSize": 123456,
      "rust": "1.90.0",
      "rustTarget": "wasm32v1-none",
      "stellarCli": "22.0.1",
      "stellarCliSha256": "02cb...",
      "sorobanSdk": "22.0.11",
      "contracts": [
        { "id": "C...", "network": "testnet" }
      ]
    }
  ]
}
```

The release workflow builds a `v*` tag, cross-checks two clean builds, appends
the entry with `scripts/release-metadata.py add`, and attaches
`creator_keys.wasm`, `creator_keys.wasm.sha256`, `build-info.json` and the
updated `releases.json` to the GitHub release. The ledger is attached rather
than pushed to a protected branch; the repository copy remains the source of the
pins and prior entries.

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `docker is required for the container build` | Install Docker, or pass `--local` with the pinned toolchain installed. |
| `host rustc is X but this ref pins 1.90.0` | `rustup toolchain install 1.90.0 --target wasm32v1-none`, then rerun. |
| `not a wasm module (magic: ...)` | The RPC or file returned an error payload instead of bytecode; check the contract id, network and RPC URL. |
| `stellar CLI not found` | Install `stellar-cli 22.0.1` or set `STELLAR_BIN`. |
| `MISMATCH` with the reference hash | Wrong tag/commit, a contract upgraded after release, or a build outside the pinned toolchain. Re-run in a clean clone with Docker before drawing conclusions. |
| RPC rejects the request | Use `--rpc-url` with a public endpoint for that network, or retry later. |
