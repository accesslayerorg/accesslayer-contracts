#!/usr/bin/env bash
set -euo pipefail

# Verifies that a local deterministic WASM build matches the on-chain WASM hash
# deployed at a given Soroban contract ID (no secrets required).
#
# Usage:
#   ./scripts/verify-deployment.sh <CONTRACT_ID> <CRATE_NAME> [RPC_URL]

CONTRACT_ID="${1:?Usage: $0 <CONTRACT_ID> <CRATE_NAME> [RPC_URL]}"
CRATE_NAME="${2:?Usage: $0 <CONTRACT_ID> <CRATE_NAME> [RPC_URL]}"
RPC_URL="${3:-https://soroban-testnet.stellar.org}"

export RUSTFLAGS="--remap-path-prefix=$(pwd)=/workspace --remap-path-prefix=${HOME:-/root}=/home/builder"

echo "Building ${CRATE_NAME} deterministically (--locked)..."
cargo build --release --target wasm32-unknown-unknown --locked -p "${CRATE_NAME}"

WASM_PATH="target/wasm32-unknown-unknown/release/${CRATE_NAME//-/_}.wasm"
if [[ ! -f "${WASM_PATH}" ]]; then
  echo "ERROR: Built WASM not found at ${WASM_PATH}" >&2
  exit 1
fi

LOCAL_HASH=$(sha256sum "${WASM_PATH}" | awk '{print $1}')
echo "Local WASM SHA-256: ${LOCAL_HASH}"

if command -v stellar >/dev/null 2>&1; then
  ONCHAIN_WASM=$(mktemp)
  trap 'rm -f "${ONCHAIN_WASM}"' EXIT
  stellar contract fetch --id "${CONTRACT_ID}" --rpc-url "${RPC_URL}" --out-file "${ONCHAIN_WASM}" >/dev/null
  ONCHAIN_HASH=$(sha256sum "${ONCHAIN_WASM}" | awk '{print $1}')
  echo "On-chain WASM SHA-256: ${ONCHAIN_HASH}"
  if [[ "${LOCAL_HASH}" == "${ONCHAIN_HASH}" ]]; then
    echo "MATCH: Local build matches on-chain contract ${CONTRACT_ID}"
    exit 0
  else
    echo "MISMATCH: Local build does NOT match on-chain contract ${CONTRACT_ID}" >&2
    exit 1
  fi
else
  echo "NOTE: 'stellar' CLI not installed; skipping RPC fetch. Compare ${LOCAL_HASH} manually."
fi
