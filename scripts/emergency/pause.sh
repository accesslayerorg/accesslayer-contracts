#!/usr/bin/env bash

set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

usage() {
  cat <<'EOF'
Usage:
  pause.sh [pause|unpause] --network NETWORK --contract CONTRACT_ID --source KEY_ALIAS --admin ADMIN_ADDRESS [--execute]

Actions:
  pause     Call CreatorKeysContract.pause(admin) to halt all state-changing operations. Default.
  unpause   Call CreatorKeysContract.unpause(admin) after recovery checks pass.

Dry-run is the default. --execute submits the transaction only after an
interactive confirmation prompt. The source must be a Stellar CLI key alias,
never a secret key. Set INCIDENT_LOG to choose a private command log path.
Set STELLAR_BIN to choose a Stellar CLI binary other than "stellar".
EOF
}

ACTION=""
if (($#)) && [[ "$1" != -* ]]; then
  ACTION="$1"
  shift
fi
ACTION="${ACTION:-pause}"

NETWORK=""
CONTRACT=""
SOURCE=""
ADMIN=""
EXECUTE=false

while (($#)); do
  case "$1" in
    --action) ACTION="${2:?Missing value for --action}"; shift 2 ;;
    --network) NETWORK="${2:?Missing value for --network}"; shift 2 ;;
    --contract) CONTRACT="${2:?Missing value for --contract}"; shift 2 ;;
    --source) SOURCE="${2:?Missing value for --source}"; shift 2 ;;
    --admin) ADMIN="${2:?Missing value for --admin}"; shift 2 ;;
    --execute) EXECUTE=true; shift ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ "$ACTION" != pause && "$ACTION" != unpause ]]; then
  printf 'Action must be pause or unpause.\n' >&2
  usage >&2
  exit 2
fi
if [[ -z "$NETWORK" || -z "$CONTRACT" || -z "$SOURCE" || -z "$ADMIN" ]]; then
  usage >&2
  exit 2
fi

validate_source_alias "$SOURCE"
reject_secret_literal "$CONTRACT"
reject_secret_literal "$ADMIN"
init_incident_log

READ_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no -- get_is_paused)
if [[ "$ACTION" == pause ]]; then
  MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- pause --admin "$ADMIN")
  EXPECTED_CONFIRMATION="PAUSE $NETWORK $CONTRACT"
  EXPECTED_BEFORE=false
  EXPECTED_AFTER=true
  SUCCESS_MESSAGE="Protocol pause verified for $CONTRACT."
else
  MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- unpause --admin "$ADMIN")
  EXPECTED_CONFIRMATION="UNPAUSE $NETWORK $CONTRACT"
  EXPECTED_BEFORE=true
  EXPECTED_AFTER=false
  SUCCESS_MESSAGE="Protocol unpause verified for $CONTRACT."
fi

if [[ "$EXECUTE" != true ]]; then
  log_plan "${READ_CMD[@]}"
  log_plan "${MUTATION_CMD[@]}"
  log_plan "${READ_CMD[@]}"
  printf 'Dry run only. Re-run with --execute to submit after confirmation.\n'
  exit 0
fi

require_stellar_cli
confirm_submission "$EXPECTED_CONFIRMATION"
current_state="$(capture_logged "${READ_CMD[@]}")"
assert_bool_result "$current_state" "$EXPECTED_BEFORE"
run_logged "${MUTATION_CMD[@]}"
updated_state="$(capture_logged "${READ_CMD[@]}")"
assert_bool_result "$updated_state" "$EXPECTED_AFTER"
printf '%s\n' "$SUCCESS_MESSAGE"
