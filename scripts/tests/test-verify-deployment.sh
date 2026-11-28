#!/usr/bin/env bash
#
# Hermetic tests for scripts/verify-deployment.sh.
#
# No network, Docker, Rust or real contract is required: a fake `stellar` puts a
# fixture wasm where `contract fetch --out-file` would, and the script is
# exercised through its hash-comparison and error paths.

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/../.." && pwd)
VERIFY="$REPO_ROOT/scripts/verify-deployment.sh"

WORK=$(mktemp -d "${TMPDIR:-/tmp}/verify-deployment-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

PASS=0
FAIL=0
CONTRACT_ID="CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"

pass() {
    PASS=$((PASS + 1))
    printf 'ok %d - %s\n' "$PASS" "$1"
}

fail() {
    FAIL=$((FAIL + 1))
    printf 'not ok - %s\n' "$1"
    if [[ -n "${2:-}" ]]; then
        printf '  %s\n' "$2"
    fi
}

# Minimal valid wasm module header (magic + version). Enough for the script's
# format check and for SHA-256 comparison.
printf '\0asm\1\0\0\0' >"$WORK/a.wasm"
printf '\0asm\1\0\0\0' >"$WORK/a-copy.wasm"
printf '\0asm\1\0\0\0\0\0\0\0' >"$WORK/b.wasm"
printf 'not a wasm file' >"$WORK/bad.wasm"

mkdir -p "$WORK/bin"
cat >"$WORK/bin/stellar" <<'FAKE'
#!/usr/bin/env bash
set -euo pipefail
if [[ "${1:-}" == "--version" ]]; then
    echo "stellar 22.0.1 (fake)"
    exit 0
fi
if [[ "${1:-}" != "contract" || "${2:-}" != "fetch" ]]; then
    echo "fake stellar: unsupported command: $*" >&2
    exit 2
fi
out=""
while (($#)); do
    case "$1" in
        --out-file|-o) out=${2:-}; shift ;;
        --id|--network|--rpc-url) shift ;;
    esac
    shift
done
[[ -n "$out" ]] || exit 2
cp "${FAKE_WASM:?FAKE_WASM must be set}" "$out"
FAKE
chmod +x "$WORK/bin/stellar"
export PATH="$WORK/bin:$PATH"
export STELLAR_BIN="$WORK/bin/stellar"

run_case() {
    local name=$1 expected_status=$2 expected_text=$3
    shift 3
    local output status
    set +e
    output=$("$@" 2>&1)
    status=$?
    set -e
    if [[ "$status" -eq "$expected_status" && "$output" == *"$expected_text"* ]]; then
        pass "$name"
    else
        fail "$name" "expected exit $expected_status containing '$expected_text', got $status: $output"
    fi
}

run_case "match with expected hash and saved wasm" 0 "RESULT: MATCH" \
    "$VERIFY" --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')" \
    --deployed-wasm "$WORK/a-copy.wasm"

run_case "mismatch with expected hash and saved wasm" 1 "RESULT: MISMATCH" \
    "$VERIFY" --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')" \
    --deployed-wasm "$WORK/b.wasm"

run_case "match via local wasm and saved wasm" 0 "RESULT: MATCH" \
    "$VERIFY" --wasm "$WORK/a.wasm" --deployed-wasm "$WORK/a-copy.wasm"

run_case "mismatch via local wasm and saved wasm" 1 "RESULT: MISMATCH" \
    "$VERIFY" --wasm "$WORK/a.wasm" --deployed-wasm "$WORK/b.wasm"

run_case "match via fetched on-chain wasm (fake RPC)" 0 "RESULT: MATCH" \
    env FAKE_WASM="$WORK/a-copy.wasm" \
    "$VERIFY" --contract-id "$CONTRACT_ID" --network testnet \
    --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')"

run_case "mismatch via fetched on-chain wasm (fake RPC)" 1 "RESULT: MISMATCH" \
    env FAKE_WASM="$WORK/b.wasm" \
    "$VERIFY" --contract-id "$CONTRACT_ID" --rpc-url https://example.invalid/rpc \
    --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')"

run_case "rejects malformed contract id" 2 "malformed contract id" \
    "$VERIFY" --contract-id "C123" --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')"

run_case "rejects malformed expected hash" 2 "64-character hex" \
    "$VERIFY" --contract-id "$CONTRACT_ID" --expected-hash "abc"

run_case "rejects non-wasm saved artifact" 2 "not a wasm module" \
    "$VERIFY" --deployed-wasm "$WORK/bad.wasm" \
    --expected-hash "$(sha256sum "$WORK/a.wasm" | awk '{print $1}')"

run_case "requires an input" 2 "provide --contract-id" "$VERIFY"

run_case "rejects missing --expected-hash value" 2 "--expected-hash needs a value" \
    "$VERIFY" --expected-hash

run_case "help exits zero" 0 "Usage:" "$VERIFY" --help

printf '\n%d passed, %d failed\n' "$PASS" "$FAIL"
[[ "$FAIL" -eq 0 ]]
