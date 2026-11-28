#!/usr/bin/env bash
#
# Hermetic tests for scripts/release-metadata.py.
#
# A small fixture repository mirrors the real pin locations, so the tests do
# not depend on or modify the workspace files.

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/../.." && pwd)
TOOL="$REPO_ROOT/scripts/release-metadata.py"

WORK=$(mktemp -d "${TMPDIR:-/tmp}/release-metadata-test.XXXXXX")
trap 'rm -rf "$WORK"' EXIT

PASS=0
FAIL=0
CONTRACT_ID="CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"
COMMIT="0123456789abcdef0123456789abcdef01234567"

pass() {
    PASS=$((PASS + 1))
    printf 'ok %d - %s\n' "$PASS" "$1"
}

fail() {
    FAIL=$((FAIL + 1))
    printf 'not ok - %s\n' "$1"
    [[ -n "${2:-}" ]] && printf '  %s\n' "$2"
}

make_fixture() {
    local dir=$1
    mkdir -p "$dir"
    cat >"$dir/rust-toolchain.toml" <<'TOML'
[toolchain]
channel = "1.90.0"
components = ["clippy", "rustfmt"]
targets = ["wasm32v1-none"]
TOML
    cat >"$dir/Cargo.toml" <<'TOML'
[workspace]
members = ["creator-keys"]

[workspace.dependencies]
soroban-sdk = "22.0.11"
TOML
    cat >"$dir/Dockerfile.release" <<'DOCKER'
ARG RUST_VERSION=1.90.0
ARG STELLAR_CLI_VERSION=22.0.1
ARG STELLAR_CLI_SHA256=02cb00cf57ce8f432e0cc1653a1b603353a97079c22a8370dac60c21eca18fe3
ARG WASM_TARGET=wasm32v1-none
RUN rustup target add "${WASM_TARGET}"
DOCKER
    cat >"$dir/releases.json" <<'JSON'
{
  "schemaVersion": 1,
  "build": {
    "rust": "1.90.0",
    "rustTarget": "wasm32v1-none",
    "stellarCli": "22.0.1",
    "stellarCliSha256": "02cb00cf57ce8f432e0cc1653a1b603353a97079c22a8370dac60c21eca18fe3",
    "sorobanSdk": "22.0.11",
    "dockerfile": "Dockerfile.release",
    "buildScript": "scripts/build-wasm.sh"
  },
  "releases": []
}
JSON
    printf '\0asm\1\0\0\0' >"$dir/creator_keys.wasm"
}

expect_status() {
    local name=$1 expected=$2
    shift 2
    local output status
    set +e
    output=$("$@" 2>&1)
    status=$?
    set -e
    if [[ "$status" -eq "$expected" ]]; then
        pass "$name"
    else
        fail "$name" "expected exit $expected, got $status: $output"
    fi
}

run_validate() {
    python3 "$TOOL" --repo-root "$1" validate
}

FIXTURE="$WORK/fixture"
make_fixture "$FIXTURE"

expect_status "valid fixture passes validation" 0 run_validate "$FIXTURE"

python3 "$TOOL" --repo-root "$FIXTURE" add \
    --tag v0.1.0 --commit "$COMMIT" --wasm "$FIXTURE/creator_keys.wasm" \
    --contract-id "$CONTRACT_ID" --network testnet >/dev/null
if [[ $? -eq 0 ]] && python3 "$TOOL" --repo-root "$FIXTURE" validate >/dev/null; then
    pass "add records a verifiable release entry"
else
    fail "add records a verifiable release entry"
fi

HASH=$(sha256sum "$FIXTURE/creator_keys.wasm" | awk '{print $1}')
RECORDED=$(python3 - "$FIXTURE/releases.json" <<'PY'
import json, sys
data = json.load(open(sys.argv[1]))
entry = data["releases"][0]
print(entry["wasmSha256"], entry["contracts"][0]["id"], entry["commit"])
PY
)
if [[ "$RECORDED" == "$HASH $CONTRACT_ID $COMMIT" ]]; then
    pass "recorded hash, contract and commit are exact"
else
    fail "recorded hash, contract and commit are exact" "got: $RECORDED"
fi

expect_status "duplicate tag is rejected" 1 \
    python3 "$TOOL" --repo-root "$FIXTURE" add \
    --tag v0.1.0 --commit "$COMMIT" --wasm "$FIXTURE/creator_keys.wasm"

BEFORE=$(sha256sum "$FIXTURE/releases.json" | awk '{print $1}')
python3 "$TOOL" --repo-root "$FIXTURE" add \
    --tag v0.2.0 --commit "$COMMIT" --wasm "$FIXTURE/creator_keys.wasm" >/dev/null
AFTER=$(sha256sum "$FIXTURE/releases.json" | awk '{print $1}')
[[ "$BEFORE" != "$AFTER" ]] && pass "add appends a second release" || fail "add appends a second release"

DRIFT="$WORK/drift"
make_fixture "$DRIFT"
sed -i 's/channel = "1.90.0"/channel = "1.90.1"/' "$DRIFT/rust-toolchain.toml"
expect_status "rust pin drift fails validation" 1 run_validate "$DRIFT"

DRIFT2="$WORK/drift2"
make_fixture "$DRIFT2"
sed -i 's/soroban-sdk = "22.0.11"/soroban-sdk = "22.0.12"/' "$DRIFT2/Cargo.toml"
expect_status "soroban-sdk pin drift fails validation" 1 run_validate "$DRIFT2"

DRIFT3="$WORK/drift3"
make_fixture "$DRIFT3"
sed -i 's/STELLAR_CLI_VERSION=22.0.1/STELLAR_CLI_VERSION=22.0.2/' "$DRIFT3/Dockerfile.release"
expect_status "stellar CLI pin drift fails validation" 1 run_validate "$DRIFT3"

BROKEN="$WORK/broken"
make_fixture "$BROKEN"
python3 - "$BROKEN/releases.json" <<'PY'
import json, sys
path = sys.argv[1]
data = json.load(open(path))
data["releases"].append({"tag": "v1", "commit": "short", "package": "x", "wasmFile": "a.wasm", "wasmSha256": "abc", "wasmSize": 0})
json.dump(data, open(path, "w"))
PY
expect_status "malformed release entry fails validation" 1 run_validate "$BROKEN"

expect_status "real repository metadata is valid" 0 \
    python3 "$TOOL" --repo-root "$REPO_ROOT" validate

printf '\n%d passed, %d failed\n' "$PASS" "$FAIL"
[[ "$FAIL" -eq 0 ]]
