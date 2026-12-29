#!/usr/bin/env bash

set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

usage() {
  cat <<'EOF'
Usage:
  testnet-drill.sh --contract CONTRACT_ID --source KEY_ALIAS --admin ADMIN_ADDRESS [--safe-mode-contract SAFE_MODE_CONTRACT_ID] [--execute]

Runs the emergency pause and recovery flow end to end on Stellar testnet only:
  1. protocol pause -> verify paused -> unpause -> verify resumed;
  2. timed pause_all -> verify active -> resume_all -> verify inactive;
  3. when --safe-mode-contract is given, SafeModeContract SafeMode -> Paused
     -> Normal with a mode check after each change.

Dry-run is the default. --execute runs the drill only after an interactive
confirmation prompt. The source must be a Stellar CLI key alias, not a secret.
On failure the script tries to restore every control it changed.
EOF
}

CONTRACT=""
SOURCE=""
ADMIN=""
SAFE_MODE_CONTRACT=""
EXECUTE=false

while (($#)); do
  case "$1" in
    --contract) CONTRACT="${2:?Missing value for --contract}"; shift 2 ;;
    --source) SOURCE="${2:?Missing value for --source}"; shift 2 ;;
    --admin) ADMIN="${2:?Missing value for --admin}"; shift 2 ;;
    --safe-mode-contract) SAFE_MODE_CONTRACT="${2:?Missing value for --safe-mode-contract}"; shift 2 ;;
    --execute) EXECUTE=true; shift ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$CONTRACT" || -z "$SOURCE" || -z "$ADMIN" ]]; then
  usage >&2
  exit 2
fi
validate_source_alias "$SOURCE"
reject_secret_literal "$CONTRACT"
reject_secret_literal "$ADMIN"
reject_secret_literal "$SAFE_MODE_CONTRACT"
init_incident_log

NETWORK=testnet
DRILL_REASON="testnet emergency drill"
DRILL_DURATION=600

READ_PAUSED=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no -- get_is_paused)
READ_TIMED=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no -- get_platform_pause)
READ_TRADING=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no -- get_global_trading_paused)
PAUSE_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- pause --admin "$ADMIN")
UNPAUSE_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- unpause --admin "$ADMIN")
PAUSE_ALL_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- pause_all --admin "$ADMIN" --reason "$DRILL_REASON" --max_duration_seconds "$DRILL_DURATION")
RESUME_ALL_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- resume_all --admin "$ADMIN")

if [[ -n "$SAFE_MODE_CONTRACT" ]]; then
  READ_MODE=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$SAFE_MODE_CONTRACT" --send=no -- mode)
  SAFE_MODE_ENTER_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$SAFE_MODE_CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 1 --reason "$DRILL_REASON")
  SAFE_MODE_PAUSE_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$SAFE_MODE_CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 2 --reason "$DRILL_REASON")
  SAFE_MODE_NORMAL_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$SAFE_MODE_CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 0 --reason "$DRILL_REASON")
fi

if [[ "$EXECUTE" != true ]]; then
  log_plan "${READ_PAUSED[@]}"
  log_plan "${READ_TRADING[@]}"
  log_plan "${READ_TIMED[@]}"
  log_plan "${PAUSE_CMD[@]}"
  log_plan "${READ_PAUSED[@]}"
  log_plan "${PAUSE_ALL_CMD[@]}"
  log_plan "${READ_TIMED[@]}"
  log_plan "${RESUME_ALL_CMD[@]}"
  log_plan "${READ_TIMED[@]}"
  log_plan "${UNPAUSE_CMD[@]}"
  log_plan "${READ_PAUSED[@]}"
  if [[ -n "$SAFE_MODE_CONTRACT" ]]; then
    log_plan "${READ_MODE[@]}"
    log_plan "${SAFE_MODE_ENTER_CMD[@]}"
    log_plan "${READ_MODE[@]}"
    log_plan "${SAFE_MODE_PAUSE_CMD[@]}"
    log_plan "${READ_MODE[@]}"
    log_plan "${SAFE_MODE_NORMAL_CMD[@]}"
    log_plan "${READ_MODE[@]}"
  fi
  printf 'Testnet dry run only. Re-run with --execute to run the drill after confirmation.\n'
  exit 0
fi

require_stellar_cli
confirm_submission "DRILL $CONTRACT"

PAUSED_PROTOCOL=false
TIMED_PAUSED=false
SAFE_MODE_CHANGED=false

cleanup_on_failure() {
  local status=$?
  if (( status == 0 )); then
    return
  fi
  if [[ "$SAFE_MODE_CHANGED" == true ]]; then
    log_note "Drill failed; attempting to restore SafeModeContract to Normal mode."
    run_logged "${SAFE_MODE_PAUSE_CMD[@]}" || true
    run_logged "${SAFE_MODE_NORMAL_CMD[@]}" || true
  fi
  if [[ "$TIMED_PAUSED" == true ]]; then
    log_note "Drill failed; attempting to resume the timed pause."
    run_logged "${RESUME_ALL_CMD[@]}" || true
  fi
  if [[ "$PAUSED_PROTOCOL" == true ]]; then
    log_note "Drill failed; attempting to unpause the protocol."
    run_logged "${UNPAUSE_CMD[@]}" || true
  fi
}
trap cleanup_on_failure EXIT

initial_paused="$(capture_logged "${READ_PAUSED[@]}")"
assert_bool_result "$initial_paused" false
initial_trading="$(capture_logged "${READ_TRADING[@]}")"
assert_bool_result "$initial_trading" false
initial_timed="$(capture_logged "${READ_TIMED[@]}")"
assert_timed_pause_active "$initial_timed" false

run_logged "${PAUSE_CMD[@]}"
PAUSED_PROTOCOL=true
paused_state="$(capture_logged "${READ_PAUSED[@]}")"
assert_bool_result "$paused_state" true

run_logged "${PAUSE_ALL_CMD[@]}"
TIMED_PAUSED=true
timed_state="$(capture_logged "${READ_TIMED[@]}")"
assert_timed_pause_active "$timed_state" true

run_logged "${RESUME_ALL_CMD[@]}"
TIMED_PAUSED=false
resumed_timed_state="$(capture_logged "${READ_TIMED[@]}")"
assert_timed_pause_active "$resumed_timed_state" false

run_logged "${UNPAUSE_CMD[@]}"
PAUSED_PROTOCOL=false
resumed_state="$(capture_logged "${READ_PAUSED[@]}")"
assert_bool_result "$resumed_state" false

if [[ -n "$SAFE_MODE_CONTRACT" ]]; then
  initial_mode="$(capture_logged "${READ_MODE[@]}")"
  assert_mode_result "$initial_mode" Normal

  run_logged "${SAFE_MODE_ENTER_CMD[@]}"
  SAFE_MODE_CHANGED=true
  safe_mode_state="$(capture_logged "${READ_MODE[@]}")"
  assert_mode_result "$safe_mode_state" SafeMode

  run_logged "${SAFE_MODE_PAUSE_CMD[@]}"
  paused_safe_mode_state="$(capture_logged "${READ_MODE[@]}")"
  assert_mode_result "$paused_safe_mode_state" Paused

  run_logged "${SAFE_MODE_NORMAL_CMD[@]}"
  SAFE_MODE_CHANGED=false
  normal_mode_state="$(capture_logged "${READ_MODE[@]}")"
  assert_mode_result "$normal_mode_state" Normal
fi

printf 'Testnet pause and recovery drill passed for %s.\n' "$CONTRACT"
