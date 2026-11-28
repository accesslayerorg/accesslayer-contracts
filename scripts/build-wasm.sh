#!/usr/bin/env bash
#
# Build the creator-keys release wasm reproducibly.
#
# The source is never taken from the working tree: the requested ref is
# exported with `git archive`, so uncommitted files, local changes and the
# checkout path cannot change the result. Dependencies come from Cargo.lock
# (`cargo build --locked`), and RUSTFLAGS remap every build-machine path to a
# fixed virtual path.
#
# Usage:
#   scripts/build-wasm.sh [--ref <commit-or-tag>] [--out-dir DIR] [--local]
#
# Modes:
#   default   build inside the pinned image from Dockerfile.release (Docker required)
#   --local   build with the host toolchain (must match rust-toolchain.toml)
#
# Outputs (in --out-dir, default ./dist):
#   creator_keys.wasm
#   creator_keys.wasm.sha256
#   build-info.json   (no timestamps, stable key order)
#
# Exit codes: 0 success, 2 usage or environment error.

set -euo pipefail

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd)

PACKAGE="creator-keys"
TARGET="wasm32v1-none"
REF="HEAD"
OUT_DIR="$REPO_ROOT/dist"
MODE="docker"

usage() {
    sed -n '2,24p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

die() {
    printf 'build-wasm: error: %s\n' "$*" >&2
    exit 2
}

while (($#)); do
    case "$1" in
        --local) MODE="local" ;;
        --docker) MODE="docker" ;;
        --ref)
            [[ $# -ge 2 ]] || die "--ref needs a value"
            REF=$2
            shift
            ;;
        --out-dir)
            [[ $# -ge 2 ]] || die "--out-dir needs a value"
            OUT_DIR=$2
            shift
            ;;
        --package)
            [[ $# -ge 2 ]] || die "--package needs a value"
            PACKAGE=$2
            shift
            ;;
        --target)
            [[ $# -ge 2 ]] || die "--target needs a value"
            TARGET=$2
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "unknown argument: $1"
            ;;
    esac
    shift
done

command -v git >/dev/null 2>&1 || die "git is required"
command -v python3 >/dev/null 2>&1 || die "python3 is required"

COMMIT=$(git -C "$REPO_ROOT" rev-parse --verify "$REF^{commit}" 2>/dev/null) ||
    die "cannot resolve git ref: $REF"

PINNED_RUST=$(
    git -C "$REPO_ROOT" show "$COMMIT:rust-toolchain.toml" 2>/dev/null |
        sed -n 's/^channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' |
        head -n 1
)
[[ -n "$PINNED_RUST" ]] || die "rust-toolchain.toml at $COMMIT has no pinned channel"

PINNED_STELLAR=$(
    git -C "$REPO_ROOT" show "$COMMIT:Dockerfile.release" 2>/dev/null |
        sed -n 's/^ARG STELLAR_CLI_VERSION=\([0-9][0-9.]*\).*/\1/p' |
        head -n 1
)

if [[ "$OUT_DIR" != /* ]]; then
    OUT_DIR="$PWD/$OUT_DIR"
fi
mkdir -p "$OUT_DIR"
OUT_DIR=$(cd -- "$OUT_DIR" && pwd)

WASM_NAME="${PACKAGE//-/_}.wasm"
WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/accesslayer-wasm.XXXXXX")
trap 'rm -rf "$WORK_DIR"' EXIT
SRC_DIR="$WORK_DIR/src"
mkdir -p "$SRC_DIR"

git -C "$REPO_ROOT" archive --format=tar "$COMMIT" | tar -x -C "$SRC_DIR"
[[ -f "$SRC_DIR/Cargo.lock" ]] || die "Cargo.lock missing at $COMMIT; locked builds are required"

RUSTFLAGS_VALUE="--remap-path-prefix=$SRC_DIR=/accesslayer-contracts"
export CARGO_INCREMENTAL=0
export LC_ALL=C.UTF-8
export SOURCE_DATE_EPOCH=0
export TZ=UTC

if [[ "$MODE" == "local" ]]; then
    command -v cargo >/dev/null 2>&1 || die "cargo is required for --local builds"
    ACTUAL_RUST=$(rustc --version | awk '{print $2}')
    if [[ "$ACTUAL_RUST" != "$PINNED_RUST" ]]; then
        die "host rustc is $ACTUAL_RUST but this ref pins $PINNED_RUST; install it with 'rustup toolchain install $PINNED_RUST' or build with Docker"
    fi
    HOST_CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
    HOST_RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
    export CARGO_TARGET_DIR="$WORK_DIR/target"
    export RUSTFLAGS="$RUSTFLAGS_VALUE --remap-path-prefix=$HOST_CARGO_HOME=/cargo --remap-path-prefix=$HOST_RUSTUP_HOME=/rustup"
    (
        cd "$SRC_DIR"
        cargo build --locked --release --target "$TARGET" --package "$PACKAGE"
    ) >&2
    cp "$WORK_DIR/target/$TARGET/release/$WASM_NAME" "$OUT_DIR/$WASM_NAME"
    RUSTC_VERSION=$(rustc --version)
    CARGO_VERSION=$(cargo --version)
    BUILDER="local ($(basename "$(dirname "$(command -v rustc)")"))"
    if command -v stellar >/dev/null 2>&1; then
        STELLAR_VERSION=$(stellar --version 2>/dev/null | head -n 1 || true)
    else
        STELLAR_VERSION="not installed"
    fi
else
    [[ "$PACKAGE" == "creator-keys" ]] ||
        die "Docker mode builds creator-keys only; use --local for other packages"
    command -v docker >/dev/null 2>&1 ||
        die "docker is required for the container build; install Docker or pass --local"
    IMAGE="accesslayer-wasm-builder:rust${PINNED_RUST}-stellar${PINNED_STELLAR:-unknown}"
    docker build \
        --file "$SRC_DIR/Dockerfile.release" \
        --tag "$IMAGE" \
        --label "org.opencontainers.image.revision=$COMMIT" \
        "$SRC_DIR" >&2
    docker run --rm "$IMAGE" >"$OUT_DIR/$WASM_NAME"
    RUSTC_VERSION=$(docker run --rm --entrypoint rustc "$IMAGE" --version)
    CARGO_VERSION=$(docker run --rm --entrypoint cargo "$IMAGE" --version)
    STELLAR_VERSION=$(docker run --rm --entrypoint stellar "$IMAGE" --version | head -n 1)
    BUILDER="docker:$IMAGE"
fi

MAGIC=$(od -An -tx1 -N4 "$OUT_DIR/$WASM_NAME" | tr -d ' \n')
[[ "$MAGIC" == "0061736d" ]] || die "built file is not a wasm module (magic bytes: $MAGIC)"

WASM_SHA256=$(sha256sum "$OUT_DIR/$WASM_NAME" | awk '{print $1}')
WASM_SIZE=$(wc -c <"$OUT_DIR/$WASM_NAME" | tr -d ' ')
printf '%s  %s\n' "$WASM_SHA256" "$WASM_NAME" >"$OUT_DIR/$WASM_NAME.sha256"

python3 - "$OUT_DIR/build-info.json" \
    "$COMMIT" "$REF" "$PACKAGE" "$TARGET" "$WASM_NAME" \
    "$WASM_SHA256" "$WASM_SIZE" "$RUSTC_VERSION" "$CARGO_VERSION" \
    "${STELLAR_VERSION:-unknown}" "$BUILDER" <<'PY'
import json
import sys

out, commit, ref, package, target, wasm_name, sha256, size, rustc, cargo, stellar, builder = sys.argv[1:]
info = {
    "builder": builder,
    "cargo": cargo,
    "commit": commit,
    "package": package,
    "ref": ref,
    "rustc": rustc,
    "stellarCli": stellar,
    "target": target,
    "wasmFile": wasm_name,
    "wasmSha256": sha256,
    "wasmSize": int(size),
}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(info, handle, indent=2, sort_keys=True)
    handle.write("\n")
PY

printf '\nbuilt %s\n' "$OUT_DIR/$WASM_NAME"
printf '  ref:    %s\n' "$REF"
printf '  commit: %s\n' "$COMMIT"
printf '  rust:   %s\n' "$RUSTC_VERSION"
printf '  size:   %s bytes\n' "$WASM_SIZE"
printf '  sha256: %s\n' "$WASM_SHA256"
printf '  info:   %s\n' "$OUT_DIR/build-info.json"
printf 'SHA256 %s %s\n' "$WASM_SHA256" "$OUT_DIR/$WASM_NAME"
