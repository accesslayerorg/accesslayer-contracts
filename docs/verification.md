# Reproducible Builds & On-Chain WASM Verification

This guide explains how any user or auditor can independently rebuild a contract from source and verify that its SHA-256 hash matches the WASM deployed on Stellar/Soroban — **no secrets or API keys required**.

## 1. Prerequisites
- Rust toolchain pinned in `rust-toolchain.toml` (`wasm32-unknown-unknown` target)
- `stellar` CLI (for fetching on-chain contract WASM)

## 2. Deterministic Build Flags
To eliminate local path and timestamp differences:
```bash
export RUSTFLAGS="--remap-path-prefix=$(pwd)=/workspace --remap-path-prefix=$HOME=/home/builder"
cargo build --release --target wasm32-unknown-unknown --locked -p <crate_name>
```

## 3. Automated Verification Script
Run:
```bash
./scripts/verify-deployment.sh <CONTRACT_ID> <CRATE_NAME> [RPC_URL]
```
The script prints both the local WASM SHA-256 and the on-chain WASM SHA-256, exiting `0` on **MATCH** and `1` on **MISMATCH**.
