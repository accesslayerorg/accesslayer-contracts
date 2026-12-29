#!/usr/bin/env bash
#
# Restores archived Soroban contract entries before retrying an operation.
#
# Usage:
#   ./scripts/restore-archived-entries.sh \
#     --contract-id <CONTRACT_ID> \
#     --source <SOURCE_ACCOUNT> \
#     --network <testnet|mainnet|futurenet> \
#     -- <CONTRACT_FN> [ARGS...]
#
# Example:
#   ./scripts/restore-archived-entries.sh \
#     --contract-id CABC... \
#     --source alice \
#     --network testnet \
#     -- claim_vested --vest_id 1
set -euo pipefail

STELLAR_BIN="${STELLAR_BIN:-stellar}"
CONTRACT_ID=""
SOURCE=""
NETWORK="testnet"

while [ $# -gt 0 ]; do
  case "$1" in
    --contract-id) CONTRACT_ID="$2"; shift 2 ;;
    --source) SOURCE="$2"; shift 2 ;;
    --network) NETWORK="$2"; shift 2 ;;
    --) shift; break ;;
    -h|--help)
      sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

if [ -z "$CONTRACT_ID" ] || [ -z "$SOURCE" ] || [ $# -eq 0 ]; then
  echo "error: --contract-id, --source, and -- <fn> [args...] are required" >&2
  exit 2
fi

if ! command -v "$STELLAR_BIN" >/dev/null 2>&1; then
  echo "error: '$STELLAR_BIN' CLI not found" >&2
  exit 1
fi

echo "1. Restoring archived footprint for contract $CONTRACT_ID on $NETWORK..."
"$STELLAR_BIN" contract restore \
  --id "$CONTRACT_ID" \
  --source-account "$SOURCE" \
  --network "$NETWORK" \
  --durability persistent \
  -- "$@"

echo "2. Retrying operation: $*"
"$STELLAR_BIN" contract invoke \
  --id "$CONTRACT_ID" \
  --source-account "$SOURCE" \
  --network "$NETWORK" \
  -- "$@"
