#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
work_parent=${ENTRY_INITIALIZATION_WORKDIR:-$root/target/entry-initialization/fixtures}
mkdir -p "$work_parent"
work=$(mktemp -d -p "$work_parent" run.XXXXXX)
build_tmp=${ENTRY_INITIALIZATION_TMPDIR:-$root/target/entry-initialization/tmp}
mkdir -p "$build_tmp"
printf 'entry initialization work directory: %s\n' "$work"

command -v x86_64-w64-mingw32-gcc >/dev/null
command -v x86_64-w64-mingw32-g++ >/dev/null
command -v wine >/dev/null
command -v wineboot >/dev/null
command -v winepath >/dev/null
command -v timeout >/dev/null
rustup target list --installed | grep -Fx "$target" >/dev/null

fixture_dir="$root/andromeda-entry/tests/fixtures"
host="$work/entry_host.exe"
success_payload="$work/payload_success.dll"
reject_payload="$work/payload_reject.dll"
missing_export_payload="$work/payload_missing_export.dll"
legacy_payload="$work/payload_legacy.dll"
bad_ack_payload="$work/payload_bad_ack.dll"

x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror \
  -I"$root/andromeda-entry/include" \
  -c "$fixture_dir/header_probe.c" -o "$work/header_probe.o"
x86_64-w64-mingw32-g++ -std=c++17 -Wall -Wextra -Werror \
  -I"$root/andromeda-entry/include" \
  -c "$fixture_dir/header_probe.cpp" -o "$work/header_probe_cpp.o"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -Wno-cast-function-type \
  -I"$root/andromeda-entry/include" \
  -o "$host" "$fixture_dir/entry_host.c"
host_mutant="$work/entry_host_skip_initialize.exe"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -Wno-cast-function-type -DSKIP_INITIALIZE \
  -I"$root/andromeda-entry/include" \
  -o "$host_mutant" "$fixture_dir/entry_host.c"

x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror \
  -o "$success_payload" "$fixture_dir/payload_fixture.c"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror -DFIXTURE_REJECT \
  -o "$reject_payload" "$fixture_dir/payload_fixture.c"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror -DFIXTURE_LEGACY_ONLY \
  -o "$legacy_payload" "$fixture_dir/payload_fixture.c"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror -DFIXTURE_BAD_ACK \
  -o "$bad_ack_payload" "$fixture_dir/payload_fixture.c"
x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror \
  -o "$missing_export_payload" "$fixture_dir/payload_missing_export.c"

build_entry() {
  local label=$1
  shift
  local build_log="$work/build-$label.log"
  if ! timeout 300s env -u CARGO_TARGET_DIR TMPDIR="$build_tmp" CARGO_INCREMENTAL=0 cargo build \
    -p andromeda-entry --target "$target" --no-default-features "$@" >"$build_log" 2>&1; then
    tail -80 "$build_log" >&2
    return 1
  fi
  local dll="$root/target/$target/debug/andromeda_entry.dll"
  test -f "$dll"
  local copied="$work/entry-$label.dll"
  cp "$dll" "$copied"
  printf '%s\n' "$copied"
}

entry_default=$(build_entry default)
entry_ffxiv=$(build_entry ffxiv --features ffxiv)

run_wine() {
  local prefix=$1
  local appdata_win=$2
  shift 2
  WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all APPDATA="$appdata_win" \
    timeout --foreground 90s wine "$@"
}

run_case() {
  local label=$1
  local entry_dll=$2
  local prefix="$work/prefix-$label"
  local appdata="$prefix/drive_c/users/$USER/AppData/Roaming"
  local appdata_win
  local entry_win
  local payload="$appdata/Andromeda/loader/dev/andromeda.dll"
  local payload_win
  local replacement_win
  local before_config after_config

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

  run_wine "$prefix" "Z:${appdata#/}" wineboot -u >/dev/null
  appdata_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$appdata")
  entry_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$entry_dll")
  payload_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$payload")
  replacement_win=$(WINEPREFIX="$prefix" WINEARCH=win64 winepath -w "$success_payload")

  rm -f "$payload"
  before_config=$(sha256sum "$appdata/Andromeda/andromeda_config.json")
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" idle
  after_config=$(sha256sum "$appdata/Andromeda/andromeda_config.json")
  test "$before_config" = "$after_config"
  test ! -e "$appdata/Andromeda/logs/Andromeda.Entry.log"
  printf '%s idle: PASS (LoadLibrary remains Idle and has no payload/config effect)\n' "$label"

  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" invalid
  test ! -e "$appdata/Andromeda/logs/Andromeda.Entry.log"
  printf '%s invalid-arguments: PASS (state unchanged for all ABI/argument rejections)\n' "$label"

  cp "$success_payload" "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" success "$payload_win"
  printf '%s success/pin-residency: PASS (real payload called once; duplicate init and owner FreeLibrary retain readiness)\n' "$label"

  local mutant_log="$work/${label}-skip-initialize.log"
  if run_wine "$prefix" "$appdata_win" "$host_mutant" "$entry_win" success "$payload_win" >"$mutant_log" 2>&1; then
    printf '%s SKIP_INITIALIZE mutant unexpectedly passed; log: %s\n' "$label" "$mutant_log" >&2
    return 1
  fi
  if ! grep -Fq 'SKIP_INITIALIZE mutant: unexpected status' "$mutant_log"; then
    printf '%s SKIP_INITIALIZE mutant failed without its required status diagnostic; log: %s\n' "$label" "$mutant_log" >&2
    cat "$mutant_log" >&2
    return 1
  fi
  printf '%s SKIP_INITIALIZE negative control: PASS (fresh process rejected with explicit unexpected-status diagnostic; log: %s)\n' "$label" "$mutant_log"

  rm -f "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" failure "$payload_win" 2 -
  printf '%s missing-payload: PASS (FailedResident/PayloadLoad)\n' "$label"

  cp "$missing_export_payload" "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" failure "$payload_win" 3 "$replacement_win"
  printf '%s missing-export: PASS (resident DLL and FailedResident/MissingPayloadExport)\n' "$label"

  cp "$reject_payload" "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" failure "$payload_win" 4 "$replacement_win"
  printf '%s rejected-payload: PASS (resident DLL/count and FailedResident/PayloadRejected)\n' "$label"

  cp "$legacy_payload" "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" failure "$payload_win" 3 "$replacement_win"
  printf '%s legacy-only-payload: PASS (no downgrade; missing versioned export)\n' "$label"

  cp "$bad_ack_payload" "$payload"
  run_wine "$prefix" "$appdata_win" "$host" "$entry_win" failure "$payload_win" 4 "$replacement_win"
  printf '%s malformed-ack: PASS (success return cannot bypass acknowledgement)\n' "$label"
}

run_case default "$entry_default"
if [[ ${RUN_FFXIV:-1} == 1 ]]; then
  run_case ffxiv "$entry_ffxiv"
fi

printf 'entry initialization: PASS (C11/C++ ABI probes, MinGW LoadLibrary boundary, default/ffxiv fresh-process cases)\n'
printf 'entry initialization artifacts preserved at: %s\n' "$work"
