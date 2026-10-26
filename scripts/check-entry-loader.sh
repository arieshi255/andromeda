#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
mode=prepare
if [[ $# -eq 0 || ( $# -eq 1 && $1 == --prepare-only ) ]]; then
  mode=prepare
elif [[ $# -eq 1 && $1 == --positive-once ]]; then
  mode=positive
elif [[ $# -eq 1 && $1 == --regressions ]]; then
  mode=regressions
else
  printf 'usage: %s [--prepare-only|--positive-once|--regressions]\n' "$0" >&2
  exit 2
fi

artifact_parent=${ENTRY_LOADER_WORKDIR:-$root/target/early-launch-loader/negative-controls}
mkdir -p "$artifact_parent"
work=$(mktemp -d -p "$artifact_parent" run.XXXXXX)
build_tmp=${ENTRY_LOADER_TMPDIR:-$root/target/early-launch-loader/tmp}
cargo_target=${ENTRY_LOADER_CARGO_TARGET_DIR:-$root/target/early-launch-loader/cargo}
mkdir -p "$build_tmp" "$cargo_target"
printf 'entry loader fixture artifacts: %s\n' "$work"

command -v x86_64-w64-mingw32-gcc >/dev/null
command -v wine >/dev/null
command -v wineboot >/dev/null
command -v winepath >/dev/null
command -v timeout >/dev/null
command -v file >/dev/null
command -v x86_64-w64-mingw32-objdump >/dev/null
rustup target list --installed | grep -Fx "$target" >/dev/null

fixture_dir="$root/andromeda-entry/tests/loader"
child="$work/child fixture.exe"
payload="$work/payload_stub.dll"
reject_payload="$work/payload_reject.dll"
hold_payload="$work/payload_hold.dll"
checker="$work/process_checker.exe"
missing_initialize="$work/bootstrap_missing_initialize.dll"
missing_query="$work/bootstrap_missing_query.dll"
skip_bootstrap="$work/bootstrap_skip_initialization.dll"

# All C fixtures are compiled before any controlled launch. The target entry
# remains CRT-free with ordinary linker/ASLR settings, so its mapped first 14
# bytes can be compared with its disk image after the loader restores them.
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 \
  -o "$payload" "$fixture_dir/payload_stub.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -DPAYLOAD_REJECT \
  -o "$reject_payload" "$fixture_dir/payload_stub.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -DPAYLOAD_HOLD_INIT \
  -o "$hold_payload" "$fixture_dir/payload_stub.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -O2 \
  -fno-stack-protector -fno-asynchronous-unwind-tables -nostartfiles \
  -Wl,-e,fixture_entry -Wl,--subsystem,console -I"$root/andromeda-entry/include" \
  -o "$child" "$fixture_dir/child_fixture.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror \
  -o "$checker" "$fixture_dir/process_checker.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 \
  -DMISSING_INITIALIZE -o "$missing_initialize" "$fixture_dir/bootstrap_fixture.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 \
  -DMISSING_QUERY -o "$missing_query" "$fixture_dir/bootstrap_fixture.c"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 \
  -o "$skip_bootstrap" "$fixture_dir/bootstrap_fixture.c"

build_log="$work/build-loader.log"
if ! timeout 300s env TMPDIR="$build_tmp" CARGO_TARGET_DIR="$cargo_target" CARGO_INCREMENTAL=0 cargo build \
  -p andromeda-entry --target "$target" --no-default-features --features loader >"$build_log" 2>&1; then
  tail -100 "$build_log" >&2
  exit 1
fi

entry="$work/andromeda_entry.dll"
loader="$work/andromeda-loader.exe"
cp "$cargo_target/$target/debug/andromeda_entry.dll" "$entry"
cp "$cargo_target/$target/debug/andromeda-loader.exe" "$loader"

test -s "$entry"
test -s "$loader"
file "$child" | grep -F 'PE32+ executable' >/dev/null
file "$entry" | grep -F 'PE32+ executable' >/dev/null
file "$loader" | grep -F 'PE32+ executable' >/dev/null
x86_64-w64-mingw32-objdump -d "$child" | grep -F '<fixture_entry>:' >/dev/null

new_case() {
  local label=$1
  local bootstrap_source=$2
  local payload_mode=$3
  local case_dir="$work/$label"
  local prefix="$case_dir/prefix"
  local appdata="$prefix/drive_c/users/$USER/AppData/Roaming"
  local bootstrap="$case_dir/andromeda_entry.dll"
  local payload_destination="$appdata/Andromeda/loader/dev/andromeda.dll"
  local appdata_win entry_win loader_win child_win checker_win proof_win
  local event_name hold_event

  mkdir -p "$appdata/Andromeda/loader/dev"
  cat >"$appdata/Andromeda/andromeda_config.json" <<'JSON'
{
  "devBuild": true,
  "latestVersion": "fixture",
  "checkForUpdates": false,
  "plugins": [],
  "seenPlugins": [],
  "uiShortcut": "F12"
}
JSON
  if [[ $bootstrap_source != - ]]; then
    cp "$bootstrap_source" "$bootstrap"
  fi
  case "$payload_mode" in
    success) cp "$payload" "$payload_destination" ;;
    reject) cp "$reject_payload" "$payload_destination" ;;
    hold) cp "$hold_payload" "$payload_destination" ;;
    none) rm -f "$payload_destination" ;;
    skip) cp "$skip_bootstrap" "$bootstrap"; rm -f "$payload_destination" ;;
    *) printf 'unknown fixture payload mode: %s\n' "$payload_mode" >&2; exit 2 ;;
  esac

  WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all \
    timeout --foreground 90s wineboot -u >"$case_dir/wineboot.log" 2>&1
  appdata_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$appdata")
  entry_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$bootstrap")
  loader_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$loader")
  child_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$child")
  checker_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$checker")
  proof_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$case_dir/proof")
  : >"$case_dir/proof"
  event_name="Local\\AndromedaEntryLoader-$label-$$-$(date +%s%N)"
  hold_event="Local\\AndromedaEntryLoaderHold-$label-$$-$(date +%s%N)"

  CASE_DIR="$case_dir" PREFIX="$prefix" APPDATA_WIN="$appdata_win" ENTRY_WIN="$entry_win" \
    LOADER_WIN="$loader_win" CHILD_WIN="$child_win" CHECKER_WIN="$checker_win" PROOF_WIN="$proof_win" \
    EVENT_NAME="$event_name" HOLD_EVENT="$hold_event" PAYLOAD_DEST="$payload_destination"
}

run_cli() {
  local label=$1
  local bootstrap_win=$2
  local timeout_ms=$3
  local case_dir=$4
  local prefix=$5
  local appdata_win=$6
  local loader_win=$7
  local child_win=$8
  local proof_win=$9
  local event_name=${10}
  local hold_event=${11}
  local log="$case_dir/loader.log"
  local status

  set +e
  WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all APPDATA="$appdata_win" \
    ANDROMEDA_FIXTURE_PROOF="$proof_win" ANDROMEDA_FIXTURE_READY_EVENT="$event_name" \
    ANDROMEDA_FIXTURE_HOLD_EVENT="$hold_event" \
    timeout --foreground 120s wine "$loader_win" launch --bootstrap "$bootstrap_win" --timeout-ms "$timeout_ms" -- "$child_win" \
    >"$log" 2>&1
  status=$?
  set -e
  printf '%s\n' "$status"
}

assert_no_child_marker() {
  local proof=$1
  if grep -q '^child-entry ' "$proof"; then
    printf 'unexpected child entry marker in %s\n' "$proof" >&2
    return 1
  fi
}

assert_payload_pid_terminated() {
  local proof=$1
  local checker_win=$2
  local prefix=$3
  local pid
  pid=$(awk '/^payload-(reject|hold) pid=/ { sub(/^payload-[^ ]+ pid=/, ""); sub(/ .*/, ""); print; exit }' "$proof")
  test -n "$pid"
  WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all \
    timeout --foreground 20s wine "$checker_win" "$pid"
}

run_positive() {
  local label=positive
  new_case "$label" "$entry" success
  local status
  status=$(run_cli "$label" "$ENTRY_WIN" 30000 "$CASE_DIR" "$PREFIX" "$APPDATA_WIN" "$LOADER_WIN" "$CHILD_WIN" "$PROOF_WIN" "$EVENT_NAME" "$HOLD_EVENT")
  if [[ $status -ne 23 ]]; then
    printf 'positive launch failed with status %s; log: %s/loader.log\n' "$status" "$CASE_DIR" >&2
    cat "$CASE_DIR/loader.log" >&2
    return 1
  fi
  test "$(grep -c '^payload-entry count=1$' "$CASE_DIR/proof")" -eq 1
  test "$(grep -c '^payload-ready-event=1$' "$CASE_DIR/proof")" -eq 1
  test "$(grep -c '^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$' "$CASE_DIR/proof")" -eq 1
  awk '/^payload-entry count=1$/ { p = NR } /^payload-ready-event=1$/ { e = NR } /^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$/ { c = NR } END { exit !(p && e && c && p < e && e < c) }' "$CASE_DIR/proof"
  printf 'positive: PASS (exit 23, Ready/error 0, payload count 1, ordered event, restored RX entry)\n'
}

run_expected_failure() {
  local label=$1
  local bootstrap_source=$2
  local payload_mode=$3
  local expected_status=$4
  local timeout_ms=$5
  new_case "$label" "$bootstrap_source" "$payload_mode"
  local status
  status=$(run_cli "$label" "$ENTRY_WIN" "$timeout_ms" "$CASE_DIR" "$PREFIX" "$APPDATA_WIN" "$LOADER_WIN" "$CHILD_WIN" "$PROOF_WIN" "$EVENT_NAME" "$HOLD_EVENT")
  if [[ $status -ne $expected_status ]]; then
    printf '%s unexpected CLI status %s (expected %s); log: %s/loader.log\n' "$label" "$status" "$expected_status" "$CASE_DIR" >&2
    cat "$CASE_DIR/loader.log" >&2
    return 1
  fi
  case "$label" in
    missing-bootstrap)
      assert_no_child_marker "$CASE_DIR/proof"
      test ! -s "$CASE_DIR/proof"
      grep -F 'bootstrap must be an existing absolute file' "$CASE_DIR/loader.log" >/dev/null
      ;;
    missing-initialize|missing-query)
      assert_no_child_marker "$CASE_DIR/proof"
      test ! -s "$CASE_DIR/proof"
      grep -F 'bootstrap did not report status Ready with error 0' "$CASE_DIR/loader.log" >/dev/null
      ;;
    missing-payload)
      assert_no_child_marker "$CASE_DIR/proof"
      test ! -s "$CASE_DIR/proof"
      grep -F 'bootstrap did not report status Ready with error 0' "$CASE_DIR/loader.log" >/dev/null
      ;;
    payload-reject)
      assert_no_child_marker "$CASE_DIR/proof"
      grep -F 'payload-reject pid=' "$CASE_DIR/proof" >/dev/null
      assert_payload_pid_terminated "$CASE_DIR/proof" "$CHECKER_WIN" "$PREFIX"
      ;;
    initialization-timeout)
      assert_no_child_marker "$CASE_DIR/proof"
      grep -F 'payload-hold pid=' "$CASE_DIR/proof" >/dev/null
      assert_payload_pid_terminated "$CASE_DIR/proof" "$CHECKER_WIN" "$PREFIX"
      grep -F 'loader initialization timed out' "$CASE_DIR/loader.log" >/dev/null
      ;;
    skip-initialization)
      test "$(grep -c '^child-entry failed: payload-count=0 (payload absent)$' "$CASE_DIR/proof")" -eq 1
      grep -F 'child-entry failed: payload-count=0' "$CASE_DIR/proof" >/dev/null
      ;;
    *) printf 'unhandled expected-failure case: %s\n' "$label" >&2; return 1 ;;
  esac
  if [[ $label == skip-initialization ]]; then
    printf '%s: PASS (expected status %s, child reached entry only to fail the payload-count assertion; evidence: %s)\n' "$label" "$expected_status" "$CASE_DIR"
  else
    printf '%s: PASS (expected status %s, no unauthorized child entry; evidence: %s)\n' "$label" "$expected_status" "$CASE_DIR"
  fi
}

if [[ $mode == prepare ]]; then
  new_case prepare "$entry" success
  printf 'prepared entry=%s\n' "$entry"
  printf 'prepared loader=%s\n' "$loader"
  printf 'prepared child=%s\n' "$child"
  printf 'prepared prefix=%s\n' "$PREFIX"
  printf 'entry loader fixture: PREPARED (no CLI launch and no controlled child execution)\n'
  exit 0
fi

run_positive
if [[ $mode == positive ]]; then
  printf 'entry loader fixture: PASS (positive-only run; artifacts preserved at %s)\n' "$work"
  exit 0
fi

run_expected_failure missing-bootstrap - none 1 30000
run_expected_failure missing-initialize "$missing_initialize" none 1 30000
run_expected_failure missing-query "$missing_query" none 1 30000
run_expected_failure missing-payload "$entry" none 1 30000
run_expected_failure payload-reject "$entry" reject 1 30000
run_expected_failure initialization-timeout "$entry" hold 1 200
run_expected_failure skip-initialization "$skip_bootstrap" skip 31 30000

printf 'entry loader fixture: PASS (positive baseline plus 7 expected negative controls; artifacts preserved at %s)\n' "$work"
