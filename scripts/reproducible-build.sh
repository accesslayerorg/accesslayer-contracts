#!/usr/bin/env bash
#
# Deterministically builds Soroban contracts with --locked and --remap-path-prefix
# and writes a releases.json manifest with SHA-256 hashes, tool versions, and commit.
#
# Usage:
#   ./scripts/reproducible-build.sh [--package <crate>] [--out-dir <dir>]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PACKAGE=""
OUT_DIR="$ROOT/dist"
WASM_TARGET="wasm32v1-none"

while [ $# -gt 0 ]; do
  case "$1" in
    --package) PACKAGE="$2"; shift 2 ;;
    --out-dir) OUT_DIR="$2"; shift 2 ;;
    -h|--help)
      sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

export SOURCE_DATE_EPOCH=0
export CARGO_INCREMENTAL=0
export TZ=UTC
export LC_ALL=C.UTF-8
export RUSTFLAGS="--remap-path-prefix=${ROOT}=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo -C debuginfo=0"

mkdir -p "$OUT_DIR"

if [ -n "$PACKAGE" ]; then
  cargo build --release --locked --target "$WASM_TARGET" -p "$PACKAGE"
else
  cargo build --release --locked --target "$WASM_TARGET" --workspace
fi

COMMIT="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
RUST_VER="$(rustc --version)"
STELLAR_VER="$(stellar --version 2>/dev/null | head -n1 || echo unknown)"

MANIFEST="$OUT_DIR/releases.json"
printf '{\n  "commit": "%s",\n  "rust_version": "%s",\n  "stellar_cli_version": "%s",\n  "wasm_target": "%s",\n  "source_date_epoch": 0,\n  "contracts": {\n' \
  "$COMMIT" "$RUST_VER" "$STELLAR_VER" "$WASM_TARGET" > "$MANIFEST"

FIRST=1
for wasm in target/"$WASM_TARGET"/release/*.wasm; do
  [ -f "$wasm" ] || continue
  base="$(basename "$wasm")"
  if [ -n "$PACKAGE" ]; then
    expected="${PACKAGE//-/_}.wasm"
    [ "$base" = "$expected" ] || continue
  fi
  cp "$wasm" "$OUT_DIR/$base"
  if command -v sha256sum >/dev/null 2>&1; then
    hash="$(sha256sum "$OUT_DIR/$base" | awk '{print $1}')"
  else
    hash="$(shasum -a 256 "$OUT_DIR/$base" | awk '{print $1}')"
  fi
  if [ "$FIRST" -eq 0 ]; then
    printf ',\n' >> "$MANIFEST"
  fi
  FIRST=0
  printf '    "%s": { "wasm": "%s", "sha256": "%s" }' \
    "${base%.wasm}" "$base" "$hash" >> "$MANIFEST"
done

printf '\n  }\n}\n' >> "$MANIFEST"
echo "Wrote reproducible build manifest to $MANIFEST"
