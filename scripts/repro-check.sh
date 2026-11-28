#!/usr/bin/env bash
#
# Reproducibility gate: build the same commit twice and compare SHA-256 hashes.
#
# Each run builds from a fresh `git archive` export. In the default (Docker)
# mode every run is also a fresh image build with no shared cargo cache, which
# is what CI uses. Any difference in the two wasm binaries exits non-zero.
#
# Usage:
#   scripts/repro-check.sh [--ref <commit-or-tag>] [--local] [--keep]
#
# Exit codes: 0 hashes match, 1 mismatch, 2 usage or environment error.

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd)

REF="HEAD"
MODE_FLAG=""
KEEP=0

usage() {
    sed -n '2,13p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

die() {
    printf 'repro-check: error: %s\n' "$*" >&2
    exit 2
}

while (($#)); do
    case "$1" in
        --ref)
            [[ $# -ge 2 ]] || die "--ref needs a value"
            REF=$2
            shift
            ;;
        --local) MODE_FLAG="--local" ;;
        --keep) KEEP=1 ;;
        -h|--help)
            usage
            exit 0
            ;;
        *) die "unknown argument: $1" ;;
    esac
    shift
done

WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/accesslayer-repro.XXXXXX")
if [[ "$KEEP" -eq 1 ]]; then
    printf 'keeping work directory: %s\n' "$WORK_DIR" >&2
else
    trap 'rm -rf "$WORK_DIR"' EXIT
fi

HASHES=()
for run in 1 2; do
    printf '\n=== reproducible build %d/2 (ref: %s) ===\n' "$run" "$REF" >&2
    "$SCRIPT_DIR/build-wasm.sh" \
        --ref "$REF" \
        --out-dir "$WORK_DIR/run$run" \
        $MODE_FLAG >&2
    HASH=$(sha256sum "$WORK_DIR/run$run/creator_keys.wasm" | awk '{print $1}')
    HASHES+=("$HASH")
    printf 'run %d sha256: %s\n' "$run" "$HASH" >&2
done

printf '\nrun 1: %s\nrun 2: %s\n' "${HASHES[0]}" "${HASHES[1]}"
if [[ "${HASHES[0]}" == "${HASHES[1]}" ]]; then
    printf 'RESULT: REPRODUCIBLE (%s)\n' "${HASHES[0]}"
    exit 0
fi

printf 'RESULT: NOT REPRODUCIBLE\n'
printf 'The two clean builds produced different wasm hashes.\n' >&2
printf 'Inspect with: scripts/repro-check.sh --ref %s --keep\n' "$REF" >&2
exit 1
