#!/usr/bin/env bash

# Shared helpers for the emergency response scripts.
#
# Safety rules enforced here:
#   * every command is logged with a UTC timestamp before it runs;
#   * a Stellar secret key is never accepted as an argument;
#   * submissions require an interactive confirmation phrase;
#   * dry-run is the default in every entry script.

set -euo pipefail

STELLAR_BIN="${STELLAR_BIN:-stellar}"

init_incident_log() {
  umask 077
  local log_dir
  INCIDENT_LOG="${INCIDENT_LOG:-${HOME:?HOME must be set}/.local/state/accesslayer/incident-commands.log}"
  log_dir="$(dirname "$INCIDENT_LOG")"
  mkdir -p "$log_dir"
  touch "$INCIDENT_LOG"
  chmod 600 "$INCIDENT_LOG" 2>/dev/null || true
}

reject_secret_literal() {
  local value="${1:-}"
  if [[ "$value" =~ ^S[A-Z2-7]{55}$ ]]; then
    printf 'A secret-key-shaped value is not accepted by emergency scripts. Use a Stellar CLI key alias.\n' >&2
    return 1
  fi
}

validate_source_alias() {
  local source="${1:-}"
  if [[ -z "$source" ]]; then
    printf 'Missing --source key alias.\n' >&2
    return 2
  fi
  reject_secret_literal "$source"
  if [[ "$source" == *$'\n'* || "$source" == *" "* ]]; then
    printf 'Pass a Stellar CLI key alias, not a seed phrase or secret key.\n' >&2
    return 2
  fi
}

timestamp_utc() {
  TZ=UTC0 printf '%(%Y-%m-%dT%H:%M:%SZ)T' -1
}

log_command() {
  local rendered line
  printf -v rendered '%q ' "$@"
  line="[$(timestamp_utc)] \$ ${rendered% }"
  printf '%s\n' "$line" >> "$INCIDENT_LOG"
  printf '%s\n' "$line" >&2
}

log_plan() {
  local rendered line
  printf -v rendered '%q ' "$@"
  line="DRY RUN [$(timestamp_utc)] \$ ${rendered% }"
  printf '%s\n' "$line" >> "$INCIDENT_LOG"
  printf '%s\n' "$line"
}

log_note() {
  local line="[$(timestamp_utc)] $*"
  printf '%s\n' "$line" >> "$INCIDENT_LOG"
  printf '%s\n' "$line" >&2
}

run_logged() {
  log_command "$@"
  local command_status=0
  "$@" 2>&1 | tee -a "$INCIDENT_LOG" || command_status="${PIPESTATUS[0]}"
  if (( command_status != 0 )); then
    printf '[%s] command failed with exit code %s\n' \
      "$(timestamp_utc)" "$command_status" | tee -a "$INCIDENT_LOG" >&2
  fi
  return "$command_status"
}

# Runs a command, logs the command, stdout and stderr, and returns its stdout on
# this function's stdout. The command's exit status is returned to the caller.
capture_logged() {
  log_command "$@"
  local err_file status=0 output
  err_file="$(mktemp "${TMPDIR:-/tmp}/incident-capture.XXXXXX")"
  output="$( "$@" 2>"$err_file" )" || status=$?
  if [[ -s "$err_file" ]]; then
    tee -a "$INCIDENT_LOG" < "$err_file" >&2
  fi
  rm -f "$err_file"
  if [[ -n "$output" ]]; then
    printf '%s\n' "$output" | tee -a "$INCIDENT_LOG" >&2
  fi
  if (( status != 0 )); then
    printf '[%s] command failed with exit code %s\n' \
      "$(timestamp_utc)" "$status" | tee -a "$INCIDENT_LOG" >&2
  fi
  printf '%s' "$output"
  return "$status"
}

require_stellar_cli() {
  if ! command -v "$STELLAR_BIN" >/dev/null 2>&1; then
    printf 'The Stellar CLI ("%s") is required for execution. Set STELLAR_BIN to override the binary name.\n' "$STELLAR_BIN" >&2
    return 127
  fi
}

confirm_submission() {
  local expected="$1"
  local response=""
  if [[ ! -t 0 ]]; then
    printf 'Submission requires an interactive terminal for confirmation.\n' >&2
    return 2
  fi
  printf 'Type "%s" to submit: ' "$expected" >&2
  read -r response || true
  if [[ "$response" != "$expected" ]]; then
    printf 'Confirmation did not match; no transaction was submitted.\n' >&2
    return 2
  fi
}

normalize_bool() {
  local value="${1:-}"
  value="${value//[[:space:]]/}"
  value="${value//\"/}"
  value="${value//\'/}"
  printf '%s' "$value"
}

assert_bool_result() {
  local output="${1:-}"
  local expected="$2"
  local normalized
  normalized="$(normalize_bool "$output")"
  if [[ "$normalized" != "$expected" ]]; then
    printf 'Expected contract view to return %s; received: %s\n' "$expected" "$output" >&2
    return 1
  fi
}

assert_mode_result() {
  local output="${1:-}"
  local expected="$2"
  python3 - "$expected" "$output" <<'PY'
import json
import sys

ALIASES = {
    "Normal": {"Normal", "0"},
    "SafeMode": {"SafeMode", "1"},
    "Paused": {"Paused", "2"},
}
expected = sys.argv[1]
raw = sys.argv[2].strip()
accepted = ALIASES.get(expected, {expected})

def normalize(value):
    if isinstance(value, str):
        return value
    if isinstance(value, bool):
        return str(value)
    if isinstance(value, int):
        return str(value)
    if isinstance(value, list) and len(value) == 1:
        return normalize(value[0])
    if isinstance(value, dict) and len(value) == 1:
        key = next(iter(value))
        if key in ("u32", "i32", "u64", "i64"):
            return normalize(value[key])
        return normalize(key)
    return None

try:
    value = json.loads(raw)
    actual = normalize(value)
except json.JSONDecodeError:
    actual = raw.strip("\"'[] ")

if actual not in accepted:
    raise SystemExit(
        f"Expected contract mode {expected} ({'/'.join(sorted(accepted))}); received: {raw}"
    )
PY
}

assert_timed_pause_active() {
  local output="${1:-}"
  local expected="$2"
  python3 - "$expected" "$output" <<'PY'
import json
import sys

expected = sys.argv[1] == "true"
raw = sys.argv[2].strip()
try:
    value = json.loads(raw)
except json.JSONDecodeError as error:
    raise SystemExit(f"Could not parse get_platform_pause output as JSON: {error}")

if value is None:
    active = False
elif isinstance(value, dict) and isinstance(value.get("active"), bool):
    active = value["active"]
else:
    raise SystemExit(f"Unexpected get_platform_pause result: {raw}")

if active != expected:
    raise SystemExit(f"Expected timed pause active={expected}, received active={active}")
PY
}
