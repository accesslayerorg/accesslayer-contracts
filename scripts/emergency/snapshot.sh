#!/usr/bin/env bash

set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/common.sh"

usage() {
  cat <<'EOF'
Usage: snapshot.sh --network NETWORK --contract CONTRACT_ID --source KEY_ALIAS --output FILE [--records TSV] [--retries N] [--execute]

Dry-run is the default. --execute performs read-only contract simulations in
parallel and exports JSON only if every observation was collected at the same
ledger. STELLAR_RPC_URL must be the same RPC endpoint configured for the selected
Stellar CLI network.
The optional TSV supports: balance CREATOR WALLET, payment_reserve TOKEN,
escape_reserve KEY_ID, claimable_dividend CREATOR WALLET,
auction_pending CREATOR, and vault_pending_rewards CREATOR WALLET.
Set INCIDENT_LOG to choose a private command log path.
Set STELLAR_BIN to choose a Stellar CLI binary other than "stellar".
EOF
}

NETWORK=""
CONTRACT=""
SOURCE=""
OUTPUT=""
RECORDS=""
EXECUTE=false
RETRIES=5

while (($#)); do
  case "$1" in
    --network) NETWORK="${2:?Missing value for --network}"; shift 2 ;;
    --contract) CONTRACT="${2:?Missing value for --contract}"; shift 2 ;;
    --source) SOURCE="${2:?Missing value for --source}"; shift 2 ;;
    --output) OUTPUT="${2:?Missing value for --output}"; shift 2 ;;
    --records) RECORDS="${2:?Missing value for --records}"; shift 2 ;;
    --retries) RETRIES="${2:?Missing value for --retries}"; shift 2 ;;
    --execute) EXECUTE=true; shift ;;
    -h|--help) usage; exit 0 ;;
    *) printf 'Unknown option: %s\n' "$1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$NETWORK" || -z "$CONTRACT" || -z "$SOURCE" || -z "$OUTPUT" ]]; then
  usage >&2
  exit 2
fi
if ! [[ "$RETRIES" =~ ^[1-9][0-9]*$ ]]; then
  printf '--retries must be a positive integer.\n' >&2
  exit 2
fi
if [[ -n "$RECORDS" && ! -r "$RECORDS" ]]; then
  printf 'Cannot read records file: %s\n' "$RECORDS" >&2
  exit 2
fi
if [[ "$EXECUTE" == true && -e "$OUTPUT" ]]; then
  printf 'Refusing to overwrite existing snapshot: %s\n' "$OUTPUT" >&2
  exit 2
fi
validate_source_alias "$SOURCE"
reject_secret_literal "$CONTRACT"
init_incident_log

RPC_URL="${STELLAR_RPC_URL:-}"
if [[ "$EXECUTE" == true && -z "$RPC_URL" ]]; then
  printf 'Set STELLAR_RPC_URL to the selected CLI network RPC endpoint.\n' >&2
  exit 2
fi
# STELLAR_RPC_URL is also read by the Stellar CLI and then requires a network
# passphrase. Keep it for the curl ledger check only; let the CLI use --network.
unset STELLAR_RPC_URL

READ_BASE=("$STELLAR_BIN" contract invoke --network "$NETWORK" --source "$SOURCE" --id "$CONTRACT" --send=no --)
CORE_METHODS=(
  get_is_paused
  is_paused
  get_platform_pause
  get_treasury_balance
  get_reward_pool_balance
  get_payment_base_reserve
)

work_dir="$(mktemp -d "${TMPDIR:-/tmp}/incident-snapshot.XXXXXX")"
tasks_file="$work_dir/tasks.tsv"
: > "$tasks_file"
cleanup() {
  rm -rf "$work_dir"
}
trap cleanup EXIT

append_task() {
  local IFS=$'\t'
  printf '%s\n' "$*" >> "$tasks_file"
}

build_tasks() {
  local method
  for method in "${CORE_METHODS[@]}"; do
    append_task "$method"
  done
  if [[ -z "$RECORDS" ]]; then
    return 0
  fi
  local kind first second extra
  while IFS=$'\t' read -r kind first second extra || [[ -n "${kind:-}" ]]; do
    [[ -z "${kind:-}" || "$kind" == \#* ]] && continue
    first="${first:-}"
    second="${second:-}"
    extra="${extra:-}"
    reject_secret_literal "$first"
    reject_secret_literal "$second"
    reject_secret_literal "$extra"
    if [[ -n "$extra" || -z "$first" ]]; then
      printf 'Invalid TSV record: %s %s %s %s\n' "$kind" "$first" "$second" "$extra" >&2
      exit 2
    fi
    case "$kind" in
      balance)
        [[ -n "$second" ]] || { printf 'balance requires CREATOR and WALLET\n' >&2; exit 2; }
        append_task get_key_balance --creator "$first" --wallet "$second"
        ;;
      payment_reserve)
        [[ -z "$second" ]] || { printf 'payment_reserve takes one TOKEN\n' >&2; exit 2; }
        append_task get_payment_asset_reserve --token "$first"
        ;;
      escape_reserve)
        [[ -z "$second" ]] || { printf 'escape_reserve takes one KEY_ID\n' >&2; exit 2; }
        append_task get_escape_reserve --key_id "$first"
        ;;
      claimable_dividend)
        [[ -n "$second" ]] || { printf 'claimable_dividend requires CREATOR and WALLET\n' >&2; exit 2; }
        append_task get_claimable_dividend --creator "$first" --wallet "$second"
        ;;
      auction_pending)
        [[ -z "$second" ]] || { printf 'auction_pending takes one CREATOR\n' >&2; exit 2; }
        append_task is_auction_pending --creator "$first"
        ;;
      vault_pending_rewards)
        [[ -n "$second" ]] || { printf 'vault_pending_rewards requires CREATOR and WALLET\n' >&2; exit 2; }
        append_task get_vault_pending_rewards --creator "$first" --holder "$second"
        ;;
      *)
        printf 'Unsupported record type: %s\n' "$kind" >&2
        exit 2
        ;;
    esac
  done < "$RECORDS"
}

build_tasks

task_line_count="$(wc -l < "$tasks_file" | tr -d ' ')"
if [[ "$task_line_count" == 0 ]]; then
  printf 'No snapshot observations were requested.\n' >&2
  exit 2
fi

if [[ "$EXECUTE" != true ]]; then
  while IFS= read -r line; do
    IFS=$'\t' read -r -a fields <<<"$line"
    log_plan "${READ_BASE[@]}" "${fields[@]}"
  done < "$tasks_file"
  printf 'Dry run only. Re-run with --execute to export a ledger-consistent snapshot.\n'
  exit 0
fi

require_stellar_cli
confirm_submission "SNAPSHOT $NETWORK $CONTRACT"
if ! command -v curl >/dev/null 2>&1; then
  printf 'curl is required to pin the snapshot to an RPC ledger.\n' >&2
  exit 127
fi
if ! command -v python3 >/dev/null 2>&1; then
  printf 'python3 is required to write the snapshot JSON.\n' >&2
  exit 127
fi

log_ledger_query() {
  local line="[$(timestamp_utc)] \$ curl -fsS <STELLAR_RPC_URL> -H Content-Type:application/json -d getLatestLedger"
  printf '%s\n' "$line" >> "$INCIDENT_LOG"
  printf '%s\n' "$line" >&2
}

parse_ledger_file() {
  local ledger_file="$1"
  python3 - "$ledger_file" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    result = json.load(handle)["result"]
print(str(result["sequence"]) + "\t" + result["id"])
PY
}

log_file_to_incident() {
  local file="$1"
  [[ -s "$file" ]] || return 0
  local line
  while IFS= read -r line || [[ -n "$line" ]]; do
    printf '%s\n' "$line" >> "$INCIDENT_LOG"
    printf '%s\n' "$line" >&2
  done < "$file"
}

launch_parallel() {
  local attempt_dir="$1"
  mkdir -p "$attempt_dir"
  local idx=0 line
  COMMAND_PIDS=()
  while IFS= read -r line; do
    IFS=$'\t' read -r -a fields <<<"$line"
    local method="${fields[0]}"
    local args=("${fields[@]:1}")
    local cmd=("${READ_BASE[@]}" "$method" "${args[@]}")
    log_command "${cmd[@]}"
    "${cmd[@]}" >"$attempt_dir/out.$idx" 2>"$attempt_dir/err.$idx" &
    COMMAND_PIDS+=("$!")
    idx=$((idx + 1))
  done < "$tasks_file"
}

wait_commands() {
  COMMAND_FAILURES=0
  COMMAND_STATUSES=()
  local pid status
  for pid in "${COMMAND_PIDS[@]}"; do
    status=0
    wait "$pid" || status=$?
    COMMAND_STATUSES+=("$status")
    if (( status != 0 )); then
      COMMAND_FAILURES=$((COMMAND_FAILURES + 1))
    fi
  done
}

log_command_outputs() {
  local attempt_dir="$1"
  local i=0
  for _ in "${COMMAND_PIDS[@]}"; do
    log_file_to_incident "$attempt_dir/err.$i"
    log_file_to_incident "$attempt_dir/out.$i"
    if (( COMMAND_STATUSES[i] != 0 )); then
      local failure="[$(timestamp_utc)] command failed with exit code ${COMMAND_STATUSES[i]}"
      printf '%s\n' "$failure" >> "$INCIDENT_LOG"
      printf '%s\n' "$failure" >&2
    fi
    i=$((i + 1))
  done
}

attempt=1
while true; do
  attempt_dir="$work_dir/attempt-$attempt"
  mkdir -p "$attempt_dir"
  # Start the first ledger query at the same time as the parallel reads so the
  # total window stays close to one ledger close interval.
  log_ledger_query
  curl -fsS "$RPC_URL" \
    -H 'Content-Type: application/json' \
    --data '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger","params":{}}' \
    > "$attempt_dir/ledger_before.json" &
  ledger_before_pid=$!
  launch_parallel "$attempt_dir"
  # Wait for the reads, then start the second ledger query immediately so its
  # network latency overlaps output logging.
  wait_commands
  if (( COMMAND_FAILURES != 0 )); then
    log_command_outputs "$attempt_dir"
    wait "$ledger_before_pid" || true
    printf 'One or more snapshot reads failed; no snapshot was written.\n' >&2
    exit 1
  fi
  log_ledger_query
  curl -fsS "$RPC_URL" \
    -H 'Content-Type: application/json' \
    --data '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger","params":{}}' \
    > "$attempt_dir/ledger_after.json" &
  ledger_after_pid=$!
  log_command_outputs "$attempt_dir"
  wait "$ledger_before_pid"
  wait "$ledger_after_pid"
  ledger_before="$(parse_ledger_file "$attempt_dir/ledger_before.json")"
  ledger_after="$(parse_ledger_file "$attempt_dir/ledger_after.json")"
  ledger_sequence="${ledger_before%%$'\t'*}"
  ledger_hash="${ledger_before#*$'\t'*}"
  if [[ "$ledger_after" == "$ledger_before" ]]; then
    break
  fi
  if (( attempt >= RETRIES )); then
    printf 'Ledger advanced during collection (%s -> %s) after %s attempts; no snapshot was written. Retry later.\n' \
      "$ledger_sequence" "${ledger_after%%$'\t'*}" "$attempt" >&2
    exit 1
  fi
  printf 'Ledger advanced during collection (%s -> %s); retrying (%s/%s).\n' \
    "$ledger_sequence" "${ledger_after%%$'\t'*}" "$((attempt + 1))" "$RETRIES" >&2
  attempt=$((attempt + 1))
done

output_dir="$(dirname "$OUTPUT")"
mkdir -p "$output_dir"
json_file="$(mktemp "$output_dir/.incident-snapshot-json.XXXXXX")"
trap 'rm -rf "$work_dir"; rm -f "$json_file"' EXIT

python3 - "$NETWORK" "$CONTRACT" "$ledger_sequence" "$ledger_hash" "$tasks_file" "$attempt_dir" > "$json_file" <<'PY'
import json
import sys
from datetime import datetime, timezone

network, contract, sequence, ledger_hash, tasks_path, results_dir = sys.argv[1:]
observations = []
with open(tasks_path, encoding="utf-8") as tasks_file:
    tasks = [line.rstrip("\n").split("\t") for line in tasks_file if line.strip()]
for idx, task in enumerate(tasks):
    method = task[0]
    arguments = task[1:]
    with open(f"{results_dir}/out.{idx}", encoding="utf-8") as result_file:
        raw = result_file.read().strip()
    try:
        result = json.loads(raw)
    except json.JSONDecodeError:
        result = raw
    observations.append({"method": method, "arguments": arguments, "result": result})

json.dump({
    "network": network,
    "contract": contract,
    "ledger": {"sequence": int(sequence), "hash": ledger_hash},
    "captured_at": datetime.now(timezone.utc).isoformat(),
    "observations": observations,
}, sys.stdout, indent=2)
sys.stdout.write("\n")
PY
mv "$json_file" "$OUTPUT"
printf 'Snapshot written to %s at ledger %s (%s).\n' "$OUTPUT" "$ledger_sequence" "$ledger_hash"
