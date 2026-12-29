#!/usr/bin/env bash
#
# Verifies an on-chain Soroban contract deployment against a reproducible
# container build of a tagged commit. Requires no secrets.
#
# Usage:
#   ./scripts/verify-deployment.sh \
#     --contract-id <CONTRACT_ID> \
#     --package <CRATE_NAME> \
#     --tag <GIT_TAG_OR_COMMIT> \
#     --rpc-url <SOROBAN_RPC_URL> \
#     [--network-passphrase <PASSPHRASE>]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CONTRACT_ID=""
PACKAGE=""
TAG="HEAD"
RPC_URL="https://soroban-testnet.stellar.org"
NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
STELLAR_BIN="${STELLAR_BIN:-stellar}"
DOCKER_BIN="${DOCKER_BIN:-docker}"
IMAGE_TAG="accesslayer-reproducible-verify:local"

while [ $# -gt 0 ]; do
  case "$1" in
    --contract-id) CONTRACT_ID="$2"; shift 2 ;;
    --package) PACKAGE="$2"; shift 2 ;;
    --tag) TAG="$2"; shift 2 ;;
    --rpc-url) RPC_URL="$2"; shift 2 ;;
    --network-passphrase) NETWORK_PASSPHRASE="$2"; shift 2 ;;
    -h|--help)
      sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

if [ -z "$CONTRACT_ID" ] || [ -z "$PACKAGE" ]; then
  echo "error: --contract-id and --package are required" >&2
  exit 2
fi

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

echo "1. Checking out $TAG into clean directory..."
git -C "$ROOT" archive "$TAG" | tar -x -C "$WORK_DIR"

echo "2. Building release container image..."
"$DOCKER_BIN" build -t "$IMAGE_TAG" -f "$WORK_DIR/Dockerfile" "$WORK_DIR"

echo "3. Building $PACKAGE inside clean container..."
"$DOCKER_BIN" run --rm -v "$WORK_DIR:/workspace" "$IMAGE_TAG" --package "$PACKAGE" --out-dir /workspace/dist

WASM_NAME="${PACKAGE//-/_}.wasm"
BUILT_WASM="$WORK_DIR/dist/$WASM_NAME"
if [ ! -f "$BUILT_WASM" ]; then
  echo "error: built WASM not found at $BUILT_WASM" >&2
  exit 1
fi
BUILT_HASH="$(sha256_file "$BUILT_WASM")"

echo "4. Fetching deployed WASM from RPC ($RPC_URL)..."
ONCHAIN_WASM="$WORK_DIR/onchain.wasm"
"$STELLAR_BIN" contract fetch \
  --id "$CONTRACT_ID" \
  --rpc-url "$RPC_URL" \
  --network-passphrase "$NETWORK_PASSPHRASE" \
  --out-file "$ONCHAIN_WASM"
ONCHAIN_HASH="$(sha256_file "$ONCHAIN_WASM")"

echo "Built WASM SHA-256:   $BUILT_HASH"
echo "On-chain WASM SHA-256: $ONCHAIN_HASH"

if [ "$BUILT_HASH" = "$ONCHAIN_HASH" ]; then
  echo "RESULT: MATCH"
  exit 0
else
  echo "RESULT: MISMATCH" >&2
  exit 1
fi
