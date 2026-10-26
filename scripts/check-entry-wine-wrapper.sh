#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
wrapper="$root/andromeda-entry/scripts/andromeda-loader-wine.py"
mode=run
wine_selection=${WINE:-}
prepared_bundle=
while [[ $# -gt 0 ]]; do
  case "$1" in
    --prepare-only) mode=prepare ;;
    --run) mode=run ;;
    --prepared)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--prepared requires an absolute fixture bundle path' >&2; exit 2; }
      prepared_bundle=$1
      ;;
    --wine)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--wine requires an absolute executable path' >&2; exit 2; }
      wine_selection=$1
      ;;
    *) printf 'usage: %s [--prepare-only|--run] [--prepared ABS_BUNDLE] [--wine ABS_WINE]\n' "$0" >&2; exit 2 ;;
  esac
  shift
done

if [[ -z "$wine_selection" ]]; then
  wine_selection=wine
fi
if [[ "$wine_selection" != /* ]]; then
  wine_selection=$(command -v -- "$wine_selection" || true)
fi
[[ -n "$wine_selection" && "$wine_selection" == /* && -f "$wine_selection" && -x "$wine_selection" ]] || {
  printf 'blocked: selected Wine executable is missing or not executable\n' >&2
  exit 2
}
if [[ -n "$prepared_bundle" && ( "$prepared_bundle" != /* || ! -d "$prepared_bundle" ) ]]; then
  printf 'blocked: prepared fixture bundle must be an existing absolute directory\n' >&2
  exit 2
fi

artifact_parent=${ENTRY_WINE_WRAPPER_WORKDIR:-$root/target/early-launch-loader/wine-wrapper-integration}
mkdir -p "$artifact_parent"
work=$(mktemp -d -p "$artifact_parent" run.XXXXXX)
printf 'wine wrapper fixture artifacts: %s\n' "$work"

for command in awk cp date env grep ln mktemp python3 rm timeout tr; do
  command -v "$command" >/dev/null
done
[[ -f "$wrapper" ]] || {
  # The wrapper is owned by the parallel implementation lane. Still prepare
  # the exact Step 2 fixture, but never duplicate or replace that implementation.
  if [[ -n "$prepared_bundle" ]]; then
    printf 'wrapper not ready; approved prepared bundle was not launched\n' >&2
    exit 2
  fi
  printf 'wrapper not ready; preparing existing entry fixture only\n'
  ENTRY_LOADER_WORKDIR="$work/entry-fixtures" \
  ENTRY_LOADER_TMPDIR="$root/target/early-launch-loader/wine-wrapper-tmp" \
  ENTRY_LOADER_CARGO_TARGET_DIR="$root/target/early-launch-loader/wine-wrapper-entry-cargo" \
    "$root/scripts/check-entry-loader.sh" --prepare-only >"$work/entry-prepare.log" 2>&1
  printf 'wrapper still missing; prepared artifacts/log: %s\n' "$work"
  exit 2
}

if [[ -n "$prepared_bundle" ]]; then
  case "$prepared_bundle" in
    "$root/target/early-launch-loader/parent-negative-final/run."*) ;;
    *)
      printf 'blocked: prepared bundle is outside the approved parent-negative-final fixture root\n' >&2
      exit 2
      ;;
  esac
  prep_work="$prepared_bundle"
  prefix="$prep_work/positive/prefix"
  case_dir="$prep_work/positive"
  entry="$case_dir/andromeda_entry.dll"
  loader="$prep_work/andromeda-loader.exe"
  child="$prep_work/child fixture.exe"
  skip_bootstrap="$prep_work/bootstrap_skip_initialization.dll"
else
  wine_tools="$work/wine-tools"
  mkdir -p "$wine_tools"
  for tool in wine wineboot winepath; do
    tool_path="$(dirname "$wine_selection")/$tool"
    [[ -x "$tool_path" ]] || {
      printf 'blocked: selected Wine install is missing %s beside %s\n' "$tool" "$wine_selection" >&2
      exit 2
    }
    ln -s "$tool_path" "$wine_tools/$tool"
  done
  ENTRY_LOADER_WORKDIR="$work/entry-fixtures" \
  ENTRY_LOADER_TMPDIR="$root/target/early-launch-loader/wine-wrapper-tmp" \
  ENTRY_LOADER_CARGO_TARGET_DIR="$root/target/early-launch-loader/wine-wrapper-entry-cargo" \
    PATH="$wine_tools:$PATH" \
    "$root/scripts/check-entry-loader.sh" --prepare-only >"$work/entry-prepare.log" 2>&1
  prep_work=$(awk -F': ' '/^entry loader fixture artifacts: / { value=$2 } END { print value }' "$work/entry-prepare.log")
  [[ -d "$prep_work" ]] || { printf 'entry fixture preparation did not report an artifact directory\n' >&2; exit 1; }
  prefix="$prep_work/prepare/prefix"
  case_dir="$prep_work/prepare"
  entry="$case_dir/andromeda_entry.dll"
  loader="$prep_work/andromeda-loader.exe"
  child="$case_dir/child fixture.exe"
  skip_bootstrap="$prep_work/bootstrap_skip_initialization.dll"
fi

if [[ -n "$prepared_bundle" ]]; then
  shopt -s nullglob
  config_candidates=( "$prefix/drive_c/users"/*/AppData/Roaming/Andromeda/andromeda_config.json )
  [[ ${#config_candidates[@]} -eq 1 ]] || {
    printf 'blocked: prepared prefix does not contain exactly one fixture Andromeda config\n' >&2
    exit 2
  }
  config_path=${config_candidates[0]}
  if ! python3 - "$config_path" <<'PY'
import json
import sys

try:
    with open(sys.argv[1], encoding="utf-8") as stream:
        config = json.load(stream)
except (OSError, ValueError):
    raise SystemExit(1)
if not isinstance(config, dict) or config.get("latestVersion") != "fixture" or config.get("devBuild") is not True:
    raise SystemExit(1)
PY
  then
    printf 'blocked: prepared prefix config is not the approved fixture config\n' >&2
    exit 2
  fi
  [[ -s "$config_path" ]] || {
    printf 'blocked: prepared prefix config is not a fixture config\n' >&2
    exit 2
  }
  config_root=${config_path%/andromeda_config.json}
  appdata=${config_root%/Andromeda}
  payload_path="$config_root/loader/dev/andromeda.dll"
  [[ -s "$payload_path" ]] || {
    printf 'blocked: prepared positive prefix payload is missing\n' >&2
    exit 2
  }
  for required in \
    "$prep_work/andromeda-loader.exe" \
    "$prep_work/andromeda_entry.dll" \
    "$prep_work/bootstrap_skip_initialization.dll" \
    "$case_dir/andromeda_entry.dll" \
    "$prep_work/child fixture.exe" \
    "$prefix/system.reg" "$prefix/user.reg" "$prefix/userdef.reg" \
    "$prefix/dosdevices/c:" "$prefix/drive_c/windows/system32"; do
    [[ -e "$required" || -L "$required" ]] || {
      printf 'blocked: prepared fixture bundle is missing an expected path: %s\n' "$required" >&2
      exit 2
    }
  done
fi

if [[ -z "${appdata:-}" ]]; then
  shopt -s nullglob
  appdata_candidates=( "$prefix/drive_c/users"/*/AppData/Roaming )
  [[ ${#appdata_candidates[@]} -eq 1 ]] || {
    printf 'blocked: fixture prefix does not contain exactly one AppData/Roaming directory\n' >&2
    exit 2
  }
  appdata=${appdata_candidates[0]}
fi

proof="$work/positive.proof"
: >"$proof"

winepath_w() {
  local selected_prefix=$1
  local operand=$2
  local output
  local status
  set +e
  output=$(timeout --foreground 5s env WINEPREFIX="$selected_prefix" "$wine_selection" \
    'C:\windows\system32\winepath.exe' -w "$operand" 2>"$work/winepath.stderr")
  status=$?
  set -e
  if [[ $status -ne 0 ]]; then
    printf 'winepath conversion failed for an internal fixture operand (status %s); stderr: %s\n' "$status" "$work/winepath.stderr" >&2
    exit 1
  fi
  output=${output//$'\r'/}
  output=${output//$'\n'/}
  [[ "$output" == [A-Za-z]:\\* && "$output" != *$'\n'* ]] || {
    printf 'winepath conversion returned malformed internal output\n' >&2
    exit 1
  }
  printf '%s' "$output"
}

appdata_win=$(winepath_w "$prefix" "$appdata")
proof_win=$(winepath_w "$prefix" "$proof")
event_name="Local\\AndromedaWineWrapper-$$-$(date +%s%N)"
cwd="$case_dir"

run_wrapper() {
  local selected_prefix=$1
  local selected_entry=$2
  local selected_proof=$3
  local selected_appdata=$4
  local selected_cwd=$5
  local log=$6
  local target=$7
  shift 7
  ANDROMEDA_FIXTURE_PROOF="$selected_proof" \
  ANDROMEDA_FIXTURE_READY_EVENT="$event_name" \
  APPDATA="$selected_appdata" \
    python3 "$wrapper" --wine "$wine_selection" --prefix "$selected_prefix" --loader "$loader" \
      --bootstrap "$selected_entry" --cwd "$selected_cwd" --timeout-ms 30000 -- "$target" "$@" >"$log" 2>&1
}

if [[ $mode == prepare ]]; then
  printf 'prepared prefix=%s\n' "$prefix"
  printf 'prepared entry=%s\n' "$entry"
  printf 'prepared loader=%s\n' "$loader"
  printf 'prepared child=%s\n' "$child"
  printf 'wine wrapper fixture: PREPARED (no wrapper launch)\n'
  exit 0
fi

positive_log="$work/wrapper-positive.log"
set +e
run_wrapper "$prefix" "$entry" "$proof_win" "$appdata_win" "$cwd" "$positive_log" "$child" \
  'opaque arg with spaces' 'opaque"quote' 'opaque\backslash\' 'opaque-雪'
positive_status=$?
set -e
if [[ $positive_status -ne 23 ]]; then
  printf 'wrapper positive failed with status %s; log preserved at %s\n' "$positive_status" "$positive_log" >&2
  exit 1
fi
test "$(grep -c '^payload-entry count=1$' "$proof")" -eq 1
test "$(grep -c '^payload-ready-event=1$' "$proof")" -eq 1
test "$(grep -c '^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$' "$proof")" -eq 1
awk '/^payload-entry count=1$/ { p=NR } /^payload-ready-event=1$/ { e=NR } /^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$/ { c=NR } END { exit !(p && e && c && p < e && e < c) }' "$proof"
for opaque in 'opaque arg with spaces' 'opaque"quote' 'opaque\backslash\' 'opaque-雪'; do
  if grep -Fq "$opaque" "$positive_log"; then
    printf 'wrapper log leaked an opaque target argument\n' >&2
    exit 1
  fi
done
printf 'wrapper positive: PASS (exit 23, ordered Ready/payload/entry proof, opaque args not logged)\n'

invalid_proof="$work/invalid-prefix.proof"
invalid_log="$work/invalid-prefix.log"
set +e
ANDROMEDA_FIXTURE_PROOF=$(winepath_w "$prefix" "$invalid_proof") \
  APPDATA="$appdata_win" python3 "$wrapper" --wine "$wine_selection" --prefix "$work/no-such-prefix" \
  --loader "$loader" --bootstrap "$entry" --cwd "$cwd" --timeout-ms 30000 -- "$child" >"$invalid_log" 2>&1
invalid_status=$?
set -e
if [[ $invalid_status -eq 0 || -e "$invalid_proof" ]]; then
  printf 'invalid-prefix control unexpectedly launched or succeeded\n' >&2
  exit 1
fi
printf 'invalid-prefix: PASS (rejected before target launch; log: %s)\n' "$invalid_log"

mutant_prefix="$prefix"
mutant_dir="$work/mutant"
mkdir -p "$mutant_dir"
cp "$prep_work/bootstrap_skip_initialization.dll" "$mutant_dir/andromeda_entry.dll"
mutant_proof="$work/mutant.proof"
: >"$mutant_proof"
mutant_proof_win=$(winepath_w "$mutant_prefix" "$mutant_proof")
mutant_appdata_win="$appdata_win"
mutant_log="$work/mutant.log"
set +e
run_wrapper "$mutant_prefix" "$mutant_dir/andromeda_entry.dll" "$mutant_proof_win" "$mutant_appdata_win" "$mutant_dir" "$mutant_log" "$child" \
  'opaque mutant arg'
mutant_status=$?
set -e
if [[ $mutant_status -ne 31 || "$(grep -c '^child-entry failed: payload-count=0 (payload absent)$' "$mutant_proof")" -ne 1 ]]; then
  printf 'skip-initialization mutant did not fail on the child payload assertion; log/proof preserved at %s/%s\n' "$mutant_log" "$mutant_proof" >&2
  exit 1
fi
printf 'skip-initialization mutant: PASS (wrapper propagated child exit 31 and proof rejected Ready-only fake bootstrap)\n'

printf 'wine wrapper fixture: PASS (artifacts preserved at %s)\n' "$work"
