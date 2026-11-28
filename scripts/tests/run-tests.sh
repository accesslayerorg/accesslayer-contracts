#!/usr/bin/env bash
#
# Run the hermetic tooling tests for the reproducible-build release flow.
#
# These do not need Docker, Rust, a network or a deployed contract. The wasm
# build itself is covered by `scripts/repro-check.sh` in CI.

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/../.." && pwd)

echo "== shell syntax =="
for script in "$REPO_ROOT"/scripts/*.sh "$REPO_ROOT"/scripts/tests/*.sh; do
    bash -n "$script"
    echo "ok: ${script#"$REPO_ROOT"/}"
done

echo
echo "== verify-deployment.sh =="
bash "$SCRIPT_DIR/test-verify-deployment.sh"

echo
echo "== release-metadata.py =="
bash "$SCRIPT_DIR/test-release-metadata.sh"

echo
echo "All tooling tests passed."
