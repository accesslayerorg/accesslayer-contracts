#!/usr/bin/env bash
#
# Verify that a deployed Soroban contract matches a source ref.
#
# Rebuilds the requested git ref in the pinned release toolchain, fetches the
# deployed wasm from a public Soroban RPC endpoint, and compares SHA-256 hashes.
# No secret, funded key or signer is involved: `stellar contract fetch` only
# reads public ledger entries.
#
# Usage:
#   scripts/verify-deployment.sh --contract-id C... [options]
#
# Required (one of):
#   --contract-id C...        contract id whose deployed wasm is fetched
#   --deployed-wasm FILE      use an already fetched deployed wasm (offline)
#
# Options:
#   --ref REF                 git commit/tag to rebuild (default: HEAD)
#   --wasm FILE               compare against this local wasm instead of rebuilding
#   --expected-hash SHA256    compare only against this hash (no build, no fetch)
#   --network NAME            network for the RPC lookup (default: testnet)
#   --rpc-url URL             explicit RPC URL instead of --network
#   --release-file FILE       releases.json to cross-check (default: ./releases.json)
#   --local                   rebuild with the host toolchain instead of Docker
#   --strict-tools            fail if stellar CLI is not the pinned version
#   --keep                    keep the temporary work directory
#
# Exit codes:
#   0  MATCH      hashes are identical
#   1  MISMATCH   hashes differ
#   2  ERROR      usage, tool, network or malformed wasm problem

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd)

CONTRACT_ID=""
DEPLOYED_WASM=""
REF="HEAD"
LOCAL_WASM=""
EXPECTED_HASH=""
NETWORK="testnet"
RPC_URL=""
RELEASE_FILE="$REPO_ROOT/releases.json"
BUILD_FLAG=""
STRICT_TOOLS=0
KEEP=0
STELLAR_BIN=${STELLAR_BIN:-stellar}

usage() {
    sed -n '2,37p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

die() {
    printf 'verify-deployment: error: %s\n' "$*" >&2
    exit 2
}

while (($#)); do
    case "$1" in
        --contract-id) CONTRACT_ID=${2:-}; [[ -n "$CONTRACT_ID" ]] || die "--contract-id needs a value"; shift ;;
        --deployed-wasm) DEPLOYED_WASM=${2:-}; [[ -n "$DEPLOYED_WASM" ]] || die "--deployed-wasm needs a value"; shift ;;
        --ref) REF=${2:-}; [[ -n "$REF" ]] || die "--ref needs a value"; shift ;;
        --wasm) LOCAL_WASM=${2:-}; [[ -n "$LOCAL_WASM" ]] || die "--wasm needs a value"; shift ;;
        --expected-hash) EXPECTED_HASH=${2:-}; [[ -n "$EXPECTED_HASH" ]] || die "--expected-hash needs a value"; shift ;;
        --network) NETWORK=${2:-}; [[ -n "$NETWORK" ]] || die "--network needs a value"; shift ;;
        --rpc-url) RPC_URL=${2:-}; [[ -n "$RPC_URL" ]] || die "--rpc-url needs a value"; shift ;;
        --release-file) RELEASE_FILE=${2:-}; [[ -n "$RELEASE_FILE" ]] || die "--release-file needs a value"; shift ;;
        --local) BUILD_FLAG="--local" ;;
        --strict-tools) STRICT_TOOLS=1 ;;
        --keep) KEEP=1 ;;
        -h|--help) usage; exit 0 ;;
        *) die "unknown argument: $1" ;;
    esac
    shift
done

[[ -n "$CONTRACT_ID" || -n "$DEPLOYED_WASM" || -n "$EXPECTED_HASH" ]] ||
    die "provide --contract-id, --deployed-wasm or --expected-hash"

if [[ -n "$CONTRACT_ID" && ! "$CONTRACT_ID" =~ ^C[A-Z2-7]{55}$ ]]; then
    die "malformed contract id '$CONTRACT_ID' (expected C followed by 55 base32 characters)"
fi
if [[ -n "$EXPECTED_HASH" ]]; then
    EXPECTED_HASH=$(printf '%s' "$EXPECTED_HASH" | tr 'A-F' 'a-f')
    [[ "$EXPECTED_HASH" =~ ^[0-9a-f]{64}$ ]] ||
        die "--expected-hash must be a 64-character hex SHA-256 digest"
fi

PACKAGE_WASM_NAME="creator_keys.wasm"
PINNED_STELLAR=$(
    sed -n 's/^ARG STELLAR_CLI_VERSION=\([0-9][0-9.]*\).*/\1/p' "$REPO_ROOT/Dockerfile.release" 2>/dev/null | head -n 1
)

check_wasm() {
    local file=$1
    [[ -f "$file" ]] || die "wasm file not found: $file"
    [[ -s "$file" ]] || die "wasm file is empty: $file"
    local magic
    magic=$(od -An -tx1 -N4 "$file" | tr -d ' \n')
    [[ "$magic" == "0061736d" ]] || die "not a wasm module (magic: $magic): $file"
}

WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/accesslayer-verify.XXXXXX")
if [[ "$KEEP" -eq 1 ]]; then
    printf 'keeping work directory: %s\n' "$WORK_DIR" >&2
else
    trap 'rm -rf "$WORK_DIR"' EXIT
fi

# ── 1. Expected hash: explicit, local wasm, or rebuild ───────────────────────
if [[ -n "$EXPECTED_HASH" ]]; then
    EXPECTED_SOURCE="provided (--expected-hash)"
    BUILD_HASH="$EXPECTED_HASH"
elif [[ -n "$LOCAL_WASM" ]]; then
    check_wasm "$LOCAL_WASM"
    BUILD_HASH=$(sha256sum "$LOCAL_WASM" | awk '{print $1}')
    EXPECTED_SOURCE="local wasm: $LOCAL_WASM"
else
    printf 'Rebuilding %s in the pinned toolchain...\n' "$REF" >&2
    "$SCRIPT_DIR/build-wasm.sh" --ref "$REF" --out-dir "$WORK_DIR/build" $BUILD_FLAG >&2
    check_wasm "$WORK_DIR/build/$PACKAGE_WASM_NAME"
    BUILD_HASH=$(sha256sum "$WORK_DIR/build/$PACKAGE_WASM_NAME" | awk '{print $1}')
    EXPECTED_SOURCE="rebuild of $REF"
fi

# ── 2. Deployed hash: fetch from RPC or use a saved wasm ─────────────────────
if [[ -n "$EXPECTED_HASH" && -z "$CONTRACT_ID" && -z "$DEPLOYED_WASM" ]]; then
    printf 'No contract id or deployed wasm supplied; nothing to compare against.\n' >&2
    printf 'EXPECTED: %s\n' "$BUILD_HASH"
    exit 2
fi

if [[ -n "$DEPLOYED_WASM" ]]; then
    check_wasm "$DEPLOYED_WASM"
    DEPLOYED_HASH=$(sha256sum "$DEPLOYED_WASM" | awk '{print $1}')
    DEPLOYED_SOURCE="saved wasm: $DEPLOYED_WASM"
else
    command -v "$STELLAR_BIN" >/dev/null 2>&1 ||
        die "stellar CLI not found (install stellar-cli ${PINNED_STELLAR:-22.0.1} or set STELLAR_BIN)"
    STELLAR_VERSION=$("$STELLAR_BIN" --version 2>/dev/null | head -n 1 || true)
    if [[ -n "$PINNED_STELLAR" && "$STELLAR_VERSION" != *"$PINNED_STELLAR"* ]]; then
        printf 'warning: stellar CLI is "%s"; releases are fetched with %s\n' \
            "$STELLAR_VERSION" "$PINNED_STELLAR" >&2
        if [[ "$STRICT_TOOLS" -eq 1 ]]; then
            die "--strict-tools: expected stellar CLI $PINNED_STELLAR"
        fi
    fi
    FETCH_ARGS=(contract fetch --id "$CONTRACT_ID")
    if [[ -n "$RPC_URL" ]]; then
        FETCH_ARGS+=(--rpc-url "$RPC_URL")
    else
        FETCH_ARGS+=(--network "$NETWORK")
    fi
    printf 'Fetching deployed wasm for %s (%s)...\n' \
        "$CONTRACT_ID" "${RPC_URL:-$NETWORK}" >&2
    "$STELLAR_BIN" "${FETCH_ARGS[@]}" --out-file "$WORK_DIR/deployed.wasm" >&2
    check_wasm "$WORK_DIR/deployed.wasm"
    DEPLOYED_HASH=$(sha256sum "$WORK_DIR/deployed.wasm" | awk '{print $1}')
    DEPLOYED_SOURCE="on-chain $NETWORK"
fi

# ── 3. Optional release metadata cross-check ────────────────────────────────
if [[ -f "$RELEASE_FILE" && -n "$CONTRACT_ID" ]]; then
    RECORDED=$(
        python3 - "$RELEASE_FILE" "$CONTRACT_ID" <<'PY' || true
import json
import sys

path, contract_id = sys.argv[1], sys.argv[2]
try:
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
except (OSError, ValueError):
    sys.exit(0)
for release in data.get("releases", []):
    for contract in release.get("contracts", []):
        if contract.get("id") == contract_id:
            print(f"{release.get('tag', '?')} {release.get('wasmSha256', '?')}")
            sys.exit(0)
PY
    )
    if [[ -n "$RECORDED" ]]; then
        RECORDED_TAG=${RECORDED%% *}
        RECORDED_HASH=${RECORDED##* }
        printf 'releases.json: %s records %s\n' "$RECORDED_TAG" "$RECORDED_HASH"
        if [[ "$RECORDED_HASH" != "$DEPLOYED_HASH" ]]; then
            printf 'warning: releases.json hash differs from the fetched on-chain wasm\n' >&2
        fi
    else
        printf 'releases.json: no entry for %s\n' "$CONTRACT_ID"
    fi
fi

# ── 4. Compare ──────────────────────────────────────────────────────────────
printf '\ncontract:  %s\n' "${CONTRACT_ID:-<not supplied>}"
printf 'expected:  %s  (%s)\n' "$BUILD_HASH" "$EXPECTED_SOURCE"
printf 'deployed:  %s  (%s)\n' "$DEPLOYED_HASH" "$DEPLOYED_SOURCE"

if [[ "$BUILD_HASH" == "$DEPLOYED_HASH" ]]; then
    printf '\nRESULT: MATCH\n'
    exit 0
fi

printf '\nRESULT: MISMATCH\n' >&2
printf 'The deployed wasm does not match the expected build.\n' >&2
exit 1
