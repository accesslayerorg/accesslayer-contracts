#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

docker compose down -v --remove-orphans
rm -rf "$ROOT_DIR/.soroban" "$ROOT_DIR/.env.local"
echo "Local chain, identities, deployments, and seed state removed."
echo "Run scripts/dev-up.sh to rebuild the sandbox."
