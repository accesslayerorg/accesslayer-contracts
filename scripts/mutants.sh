#!/usr/bin/env bash
# Run mutation tests with cargo-mutants for a single module or the full target set.
#
# Usage:
#   scripts/mutants.sh [module|file|all] [options] [-- <extra cargo-mutants args>]
#
# Modules:
#   all           Run mutation tests across the full target set in .cargo/mutants.toml (default)
#   fee           Fee modules (fee-discount-contract, creator-keys/src/dynamic_fees.rs, creator-keys/src/math.rs)
#   curve         Curve modules (creator-keys/src/math.rs, creator-keys/src/curve_subscriptions_swaps.rs)
#   reserve       Reserve modules (reserve-contract, holder-insurance-pool)
#   vesting       Vesting modules (vesting-contract, creator-keys/src/vesting.rs)
#   auth          Authorization modules (common/src/guard.rs, multisig-admin, timelock, acl_roles.rs, badge_access_control.rs)
#   <path.rs>     Any specific Rust source file in the workspace
#
# Options:
#   -o, --output <dir>    Parent directory for cargo-mutants output (creates <dir>/mutants.out, default: .)
#   -j, --jobs <n>        Number of parallel mutation test jobs
#   --in-diff <file>      Only test mutants intersecting the given unified diff file
#   --list                List mutants without executing tests
#   --no-fail             Exit 0 even when surviving (missed) mutants are found
#   -h, --help            Show this help message

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${REPO_ROOT}"

usage() {
    sed -n '2,23p' "$0" | sed 's/^# \{0,1\}//'
}

if ! cargo mutants --version >/dev/null 2>&1; then
    echo "Error: cargo-mutants is not installed." >&2
    echo "Install it with: cargo install --locked cargo-mutants" >&2
    exit 1
fi

TARGET="all"
OUTPUT_DIR="."
JOBS=""
IN_DIFF=""
LIST_ONLY=0
NO_FAIL=0
EXTRA_ARGS=()

while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help)
            usage
            exit 0
            ;;
        -o|--output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        -j|--jobs)
            JOBS="$2"
            shift 2
            ;;
        --in-diff)
            IN_DIFF="$2"
            shift 2
            ;;
        --list)
            LIST_ONLY=1
            shift
            ;;
        --no-fail)
            NO_FAIL=1
            shift
            ;;
        --)
            shift
            EXTRA_ARGS+=("$@")
            break
            ;;
        -*)
            echo "Unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
        *)
            TARGET="$1"
            shift
            ;;
    esac
done

PKG_ARGS=()
FILE_ARGS=()
FILTER_RE=""

case "${TARGET}" in
    all)
        PKG_ARGS=(
            -p fee-discount-contract
            -p reserve-contract
            -p holder-insurance-pool
            -p vesting-contract
            -p common
            -p multisig-admin
            -p timelock
            -p creator-keys
        )
        ;;
    fee)
        PKG_ARGS=(-p fee-discount-contract -p creator-keys)
        FILTER_RE='^(fee-discount-contract/src/lib\.rs|creator-keys/src/dynamic_fees\.rs|creator-keys/src/math\.rs):'
        ;;
    curve)
        PKG_ARGS=(-p creator-keys)
        FILTER_RE='^creator-keys/src/(math|curve_subscriptions_swaps)\.rs:'
        ;;
    reserve)
        PKG_ARGS=(-p reserve-contract -p holder-insurance-pool)
        FILTER_RE='^(reserve-contract/src/lib\.rs|holder-insurance-pool/src/lib\.rs):'
        ;;
    vesting)
        PKG_ARGS=(-p vesting-contract -p creator-keys)
        FILTER_RE='^(vesting-contract/src/lib\.rs|creator-keys/src/vesting\.rs):'
        ;;
    auth|authorization)
        PKG_ARGS=(-p common -p multisig-admin -p timelock -p creator-keys)
        FILTER_RE='^(common/src/guard\.rs|multisig-admin/src/lib\.rs|timelock/src/lib\.rs|creator-keys/src/(acl_roles|badge_access_control)\.rs):'
        ;;
    *)
        if [[ ! -f "${TARGET}" ]]; then
            echo "Error: unknown module or missing file '${TARGET}'." >&2
            echo "Run 'scripts/mutants.sh --help' for valid modules." >&2
            exit 2
        fi
        # Normalize leading "./" so the regex matches cargo-mutants relative paths.
        NORMALIZED_TARGET="${TARGET#./}"
        ESCAPED_TARGET="$(printf '%s' "${NORMALIZED_TARGET}" | sed 's/[][\\.^$*+?(){}|]/\\&/g')"
        FILE_ARGS=(-f "${NORMALIZED_TARGET}")
        FILTER_RE="^${ESCAPED_TARGET}:"
        CRATE_DIR="${NORMALIZED_TARGET%%/*}"
        if [[ -f "${CRATE_DIR}/Cargo.toml" ]]; then
            PKG_ARGS=(-p "${CRATE_DIR}")
        fi
        ;;
esac

CMD=(cargo mutants)
if [[ ${#PKG_ARGS[@]} -gt 0 ]]; then
    CMD+=("${PKG_ARGS[@]}")
fi
if [[ ${#FILE_ARGS[@]} -gt 0 ]]; then
    CMD+=("${FILE_ARGS[@]}")
fi
if [[ -n "${FILTER_RE}" ]]; then
    CMD+=(--re "${FILTER_RE}")
fi
if [[ -n "${IN_DIFF}" ]]; then
    CMD+=(--in-diff "${IN_DIFF}")
fi
if [[ -n "${JOBS}" ]]; then
    CMD+=(-j "${JOBS}")
fi
if [[ ${LIST_ONLY} -eq 1 ]]; then
    CMD+=(--list)
    if [[ ${#EXTRA_ARGS[@]} -gt 0 ]]; then
        CMD+=("${EXTRA_ARGS[@]}")
    fi
    echo "Listing mutants for target '${TARGET}':"
    "${CMD[@]}"
    exit 0
fi

mkdir -p "${OUTPUT_DIR}"
CMD+=(-o "${OUTPUT_DIR}")
if [[ ${#EXTRA_ARGS[@]} -gt 0 ]]; then
    CMD+=("${EXTRA_ARGS[@]}")
fi

echo "Running mutation tests for target '${TARGET}'..."
echo "Command: ${CMD[*]}"

set +e
"${CMD[@]}"
MUTANTS_EXIT=$?
set -e

RESULTS_DIR="${OUTPUT_DIR}/mutants.out"
if [[ ! -d "${RESULTS_DIR}" ]]; then
    RESULTS_DIR="${OUTPUT_DIR}"
fi

count_lines() {
    local file="$1"
    if [[ -f "${file}" ]]; then
        grep -c '[^[:space:]]' "${file}" 2>/dev/null || true
    else
        echo 0
    fi
}

CAUGHT=$(count_lines "${RESULTS_DIR}/caught.txt")
MISSED=$(count_lines "${RESULTS_DIR}/missed.txt")
TIMEOUT=$(count_lines "${RESULTS_DIR}/timeout.txt")
UNVIABLE=$(count_lines "${RESULTS_DIR}/unviable.txt")
TESTED=$((CAUGHT + MISSED + TIMEOUT))

echo ""
echo "=== Mutation Testing Summary (${TARGET}) ==="
echo "  Caught:   ${CAUGHT}"
echo "  Missed:   ${MISSED}"
echo "  Timeout:  ${TIMEOUT}"
echo "  Unviable: ${UNVIABLE}"
echo "  Total:    $((TESTED + UNVIABLE))"

if [[ ${MISSED} -gt 0 && -f "${RESULTS_DIR}/missed.txt" ]]; then
    echo ""
    echo "Surviving (missed) mutants:"
    sed 's/^/  - /' "${RESULTS_DIR}/missed.txt"
fi

if [[ ${NO_FAIL} -eq 1 ]]; then
    exit 0
fi

exit "${MUTANTS_EXIT}"
