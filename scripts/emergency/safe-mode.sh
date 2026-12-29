#!/usr/bin/env bash

set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

usage() {
  cat <<'EOF'
Usage:
  safe-mode.sh safe-mode|pause|recover|activate-normal --network NETWORK --contract SAFE_MODE_CONTRACT_ID --source KEY_ALIAS --admin ADMIN_ADDRESS [--reason TEXT] [--execute]

Actions:
  safe-mode        Call set_mode(admin, Mode::SafeMode, reason). Blocks Risk
                   actions; Exit and Admin actions stay allowed. Mode value 1.
  pause            Call set_mode(admin, Mode::Paused, reason). Blocks all
                   non-admin actions. Mode value 2.
  recover          Call set_mode(admin, Mode::Normal, reason). From SafeMode
                   this starts the contract's 100-ledger recovery timelock.
                   Mode value 0.
  activate-normal  Call activate_normal(admin) after the 100-ledger timelock
                   has elapsed to finish returning to Normal mode.

Dry-run is the default. --execute submits the transaction only after an
interactive confirmation prompt. The source must be a Stellar CLI key alias,
never a secret key. Set INCIDENT_LOG to choose a private command log path.
Set STELLAR_BIN to choose a Stellar CLI binary other than "stellar".
EOF
}

ACTION="${1:-}"
if [[ -z "$ACTION" ]]; then
  usage >&2
  exit 2
fi
if [[ "$ACTION" == -h || "$ACTION" == --help ]]; then
  usage
  exit 0
fi
shift
if [[ "$ACTION" != safe-mode && "$ACTION" != pause && "$ACTION" != recover && "$ACTION" != activate-normal ]]; then
  printf 'Action must be safe-mode, pause, recover, or activate-normal.\n' >&2
  usage >&2
  exit 2
fi

NETWORK=""
CONTRACT=""
SOURCE=""
ADMIN=""
REASON=""
EXECUTE=false

while (($#)); do
  case "$1" in
    --network) NETWORK="${2:?Missing value for --network}"; shift 2 ;;
    --contract) CONTRACT="${2:?Missing value for --contract}"; shift 2 ;;
    --source) SOURCE="${2:?Missing value for --source}"; shift 2 ;;
    --admin) ADMIN="${2:?Missing value for --admin}"; shift 2 ;;
    --reason) REASON="${2:?Missing value for --reason}"; shift 2 ;;
    --execute) EXECUTE=true; shift ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$NETWORK" || -z "$CONTRACT" || -z "$SOURCE" || -z "$ADMIN" ]]; then
  usage >&2
  exit 2
fi
if [[ "$ACTION" != activate-normal ]]; then
  if [[ -z "$REASON" ]]; then
    printf 'Action %s requires --reason TEXT.\n' "$ACTION" >&2
    exit 2
  fi
  if [[ ${#REASON} -gt 512 ]]; then
    printf '--reason must be 1-512 characters.\n' >&2
    exit 2
  fi
fi

validate_source_alias "$SOURCE"
reject_secret_literal "$CONTRACT"
reject_secret_literal "$ADMIN"
reject_secret_literal "$REASON"
init_incident_log

READ_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no -- mode)

case "$ACTION" in
  safe-mode)
    MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 1 --reason "$REASON")
    EXPECTED_CONFIRMATION="SAFE-MODE $NETWORK $CONTRACT"
    EXPECTED_MODE_AFTER=SafeMode
    ;;
  pause)
    MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 2 --reason "$REASON")
    EXPECTED_CONFIRMATION="SAFE-PAUSE $NETWORK $CONTRACT"
    EXPECTED_MODE_AFTER=Paused
    ;;
  recover)
    MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- set_mode --admin "$ADMIN" --mode 0 --reason "$REASON")
    EXPECTED_CONFIRMATION="SAFE-RECOVER $NETWORK $CONTRACT"
    ;;
  activate-normal)
    MUTATION_CMD=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=yes -- activate_normal --admin "$ADMIN")
    EXPECTED_CONFIRMATION="SAFE-NORMAL $NETWORK $CONTRACT"
    ;;
esac

if [[ "$EXECUTE" != true ]]; then
  log_plan "${READ_CMD[@]}"
  log_plan "${MUTATION_CMD[@]}"
  log_plan "${READ_CMD[@]}"
  printf 'Dry run only. Re-run with --execute to submit after confirmation.\n'
  exit 0
fi

require_stellar_cli
confirm_submission "$EXPECTED_CONFIRMATION"
current_mode="$(capture_logged "${READ_CMD[@]}")"

if [[ "$ACTION" == safe-mode || "$ACTION" == pause ]]; then
  if assert_mode_result "$current_mode" "$EXPECTED_MODE_AFTER" 2>/dev/null; then
    log_note "SafeModeContract is already in $EXPECTED_MODE_AFTER mode; no transaction submitted."
    exit 0
  fi
  run_logged "${MUTATION_CMD[@]}"
  updated_mode="$(capture_logged "${READ_CMD[@]}")"
  assert_mode_result "$updated_mode" "$EXPECTED_MODE_AFTER"
  printf 'Safe mode action %s verified for %s.\n' "$ACTION" "$CONTRACT"
  exit 0
fi

if [[ "$ACTION" == recover ]]; then
  if assert_mode_result "$current_mode" Normal 2>/dev/null; then
    log_note "SafeModeContract is already in Normal mode; no transaction submitted."
    exit 0
  fi
  # SafeMode -> Normal intentionally returns Error::Timelock (code 5) while it
  # records the pending normal mode. Accept only that error as success.
  log_command "${MUTATION_CMD[@]}"
  set +e
  mutation_output="$("${MUTATION_CMD[@]}" 2>&1)"
  mutation_status=$?
  set -e
  printf '%s\n' "$mutation_output" | tee -a "$INCIDENT_LOG" >&2
  if (( mutation_status != 0 )); then
    if [[ "$mutation_output" == *"#5"* || "$mutation_output" == *"Timelock"* ]]; then
      log_note "Contract reported the expected Timelock while scheduling Normal mode."
    else
      printf '[%s] recover failed with exit code %s\n' "$(timestamp_utc)" "$mutation_status" | tee -a "$INCIDENT_LOG" >&2
      exit "$mutation_status"
    fi
  fi
  updated_mode="$(capture_logged "${READ_CMD[@]}")"
  if assert_mode_result "$updated_mode" Normal 2>/dev/null; then
    printf 'Safe mode recovery completed for %s.\n' "$CONTRACT"
  elif assert_mode_result "$updated_mode" SafeMode 2>/dev/null; then
    printf 'Recovery timelock started. Run "safe-mode.sh activate-normal" after 100 ledgers.\n'
  else
    printf 'Unexpected mode after recovery request: %s\n' "$updated_mode" >&2
    exit 1
  fi
  exit 0
fi

# activate-normal
if assert_mode_result "$current_mode" Normal 2>/dev/null; then
  log_note "SafeModeContract is already in Normal mode; no transaction submitted."
  exit 0
fi
assert_mode_result "$current_mode" SafeMode
run_logged "${MUTATION_CMD[@]}"
updated_mode="$(capture_logged "${READ_CMD[@]}")"
assert_mode_result "$updated_mode" Normal
printf 'Safe mode recovery activation verified for %s.\n' "$CONTRACT"
