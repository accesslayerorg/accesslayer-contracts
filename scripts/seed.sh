#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENV_FILE="${ACCESSLAYER_ENV_FILE:-$ROOT_DIR/.env.local}"
[ -f "$ENV_FILE" ] || { echo "Missing $ENV_FILE; run scripts/dev-up.sh first" >&2; exit 1; }
# shellcheck disable=SC1090
source "$ENV_FILE"

CONFIG_DIR="${STELLAR_CONFIG_DIR:-$ROOT_DIR/.soroban/stellar}"
NETWORK="${STELLAR_NETWORK:-accesslayer-local}"
CONTRACT_ID="${CREATOR_KEYS_CONTRACT_ID:?CREATOR_KEYS_CONTRACT_ID is missing}"
ADMIN_ALIAS="${DEV_ADMIN_ALIAS:-dev-admin}"

public_key() { stellar keys public-key "$1" --config-dir "$CONFIG_DIR"; }
ensure_identity() {
  local alias="$1"
  if ! stellar keys public-key "$alias" --config-dir "$CONFIG_DIR" >/dev/null 2>&1; then
    stellar keys generate "$alias" --config-dir "$CONFIG_DIR" --seed "accesslayer-local-$alias" >/dev/null
  fi
  stellar keys fund "$alias" --config-dir "$CONFIG_DIR" --network "$NETWORK" >/dev/null
}
invoke() {
  stellar contract invoke --config-dir "$CONFIG_DIR" --network "$NETWORK" \
    --source-account "$ADMIN_ALIAS" --contract-id "$CONTRACT_ID" --send=yes -- "$@"
}

ensure_identity dev-alice
ensure_identity dev-bob
ensure_identity dev-carol

ADMIN="$(public_key "$ADMIN_ALIAS")"
ALICE="$(public_key dev-alice)"
BOB="$(public_key dev-bob)"
CAROL="$(public_key dev-carol)"

# These calls are intentionally idempotent so seed.sh can be rerun while iterating.
invoke initialize --admin "$ADMIN" --fee-bps 100 2>/dev/null || true
invoke set_key_price --admin "$ADMIN" --price 10000000 2>/dev/null || true

register_creator() {
  local alias="$1" creator="$2" handle="$3"
  stellar contract invoke --config-dir "$CONFIG_DIR" --network "$NETWORK" \
    --source-account "$alias" --contract-id "$CONTRACT_ID" --send=yes -- \
    register_creator --creator "$creator" --handle "$handle" 2>/dev/null || true
}
register_creator dev-alice "$ALICE" alice
register_creator dev-bob "$BOB" bob
register_creator dev-carol "$CAROL" carol

trade() {
  local buyer_alias="$1" buyer="$2" creator="$3"
  stellar contract invoke --config-dir "$CONFIG_DIR" --network "$NETWORK" \
    --source-account "$buyer_alias" --contract-id "$CONTRACT_ID" --send=yes -- \
    buy_key --creator "$creator" --buyer "$buyer" --payment 10000000 --max-price 20000000
}

# A pair of real on-chain buys gives the seeded environment holder balances and
# trade history. Keep the setup usable if a contract is being upgraded and a
# rerun hits an already-seeded state.
trade dev-bob "$BOB" "$ALICE" 2>/dev/null || true
trade dev-carol "$CAROL" "$ALICE" 2>/dev/null || true

# Funded test accounts and registered creators are the stable seed. The manifest
# makes the intended marketplace fixtures explicit for clients and smoke tests.
cat > "$ROOT_DIR/.soroban/seed.json" <<EOF
{
  "network": "$NETWORK",
  "contract": "$CONTRACT_ID",
  "accounts": {"admin": "$ADMIN", "alice": "$ALICE", "bob": "$BOB", "carol": "$CAROL"},
  "fixtures": {
    "creators": ["alice", "bob", "carol"],
    "holders": ["bob", "carol"],
    "trades": [
      {"buyer": "bob", "creator": "alice", "quantity": 1},
      {"buyer": "carol", "creator": "alice", "quantity": 1}
    ],
    "escrow": {"status": "pending", "note": "Use the escrow contract fixture when enabled"},
    "proposal": {"status": "pending", "note": "Use the protocol governance fixture when enabled"}
  }
}
EOF
echo "Seeded creators: alice, bob, carol"
echo "Wrote $ROOT_DIR/.soroban/seed.json"
