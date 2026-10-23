#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
work_parent=${BOOTSTRAP_PRELOAD_WORKDIR:-/tmp/opencode/andromeda-bootstrap-preload}
mkdir -p "$work_parent"
work=$(mktemp -d -p "$work_parent" run.XXXXXX)

command -v x86_64-w64-mingw32-gcc >/dev/null
command -v wine >/dev/null
command -v winepath >/dev/null
rustup target list --installed | grep -Fx "$target" >/dev/null

fixture="$work/andromeda_payload_fixture.dll"
x86_64-w64-mingw32-gcc \
  -shared \
  -O2 \
  -Wall \
  -Wextra \
  -o "$fixture" \
  "$root/andromeda-entry/tests/fixtures/payload_fixture.c"

run_case() {
  local label=$1
  shift
  local build_json="$work/${label}-build.json"
  local fixture_win
  local test_exe
  local test_exe_win

  cargo test \
    -p andromeda-entry \
    --target "$target" \
    --lib \
    --no-default-features \
    "$@" \
    --no-run \
    --message-format=json >"$build_json"

  test_exe=$(python3 - "$build_json" <<'PY'
import json
import sys

for line in open(sys.argv[1], encoding="utf-8"):
    try:
        message = json.loads(line)
    except json.JSONDecodeError:
        continue
    target = message.get("target", {})
    if (
        message.get("reason") == "compiler-artifact"
        and target.get("name") in {"andromeda-entry", "andromeda_entry"}
        and target.get("test") is True
        and message.get("executable")
    ):
        print(message["executable"])
PY
  )
  test_exe=${test_exe##*$'\n'}
  export WINEPREFIX="$work/wineprefix-$label"
  export WINEDEBUG=-all
  test_exe_win=$(winepath -w "$test_exe")
  fixture_win=$(winepath -w "$fixture")
  export ANDROMEDA_TEST_FIXTURE_DLL="$fixture_win"

  ANDROMEDA_TEST_BOOTSTRAP_READY_EVENT="Local\\AndromedaBootstrapReady-${label}-failure-$$" \
    wine "$test_exe_win" --ignored --exact tests::prerequisite_failure_never_reaches_real_payload_loader --nocapture

  ANDROMEDA_TEST_BOOTSTRAP_READY_EVENT="Local\\AndromedaBootstrapReady-${label}-success-$$" \
    wine "$test_exe_win" --ignored --exact tests::real_payload_fixture_loads_after_preload_gate --nocapture
}

run_case default
if [[ ${RUN_FFXIV:-1} == 1 ]]; then
  run_case ffxiv --features ffxiv
fi

printf 'bootstrap preload: PASS (real MinGW DLL load/export boundary and failed-gate load suppression)\n'
