#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
mode=run
if [[ $# -eq 1 && $1 == --prepare-only ]]; then
  mode=prepare
elif [[ $# -eq 1 && $1 == --run ]]; then
  mode=run
elif [[ $# -ne 0 ]]; then
  printf 'usage: %s [--prepare-only|--run]\n' "$0" >&2
  exit 2
fi

if [[ -z ${WAYLAND_DISPLAY:-} || -z ${XDG_RUNTIME_DIR:-} ]]; then
  printf 'blocked: WAYLAND_DISPLAY and XDG_RUNTIME_DIR are required\n' >&2
  exit 2
fi
wayland_socket="$WAYLAND_DISPLAY"
if [[ $wayland_socket != /* ]]; then
  wayland_socket="$XDG_RUNTIME_DIR/$wayland_socket"
fi
if [[ ! -S $wayland_socket ]]; then
  printf 'blocked: selected Wayland socket does not exist: %s\n' "$wayland_socket" >&2
  exit 2
fi

artifact_parent=${ENTRY_LOADER_RUNNER_WORKDIR:-$root/target/early-launch-loader/integration}
mkdir -p "$artifact_parent"
work=$(mktemp -d -p "$artifact_parent" run.XXXXXX)
build_tmp=${ENTRY_LOADER_RUNNER_TMPDIR:-$root/target/early-launch-loader/integration-tmp}
cargo_target=${ENTRY_LOADER_RUNNER_CARGO_TARGET_DIR:-$root/target/early-launch-loader/integration-cargo}
mkdir -p "$build_tmp" "$cargo_target"
printf 'entry-loader runner integration artifacts: %s\n' "$work"

for command in cargo x86_64-w64-mingw32-gcc wine wineboot winepath timeout file python3 tr; do
  command -v "$command" >/dev/null
done
rustup target list --installed | grep -Fx "$target" >/dev/null

plugin_source="$root/examples/plugins/c/plugin.c"
plugin_manifest="$root/examples/plugins/c/plugin.json"
plugin_binary=$(python3 - "$plugin_manifest" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    print(json.load(stream)["binary"])
PY
)

entry="$work/andromeda_entry.dll"
loader="$work/andromeda-loader.exe"
payload="$work/andromeda.dll"
runner="$work/andromeda-runner.exe"
plugin="$work/$plugin_binary"

build_cargo() {
  local label=$1
  shift
  local log="$work/build-$label.log"
  if ! env TMPDIR="$build_tmp" CARGO_TARGET_DIR="$cargo_target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
    cargo build --locked --target "$target" "$@" >"$log" 2>&1; then
    tail -100 "$log" >&2
    return 1
  fi
}

build_cargo entry -p andromeda-entry --no-default-features --features loader
build_cargo payload -p andromeda-lib --no-default-features
build_cargo runner -p andromeda-runner

x86_64-w64-mingw32-gcc -std=c11 -shared -O2 -Wall -Wextra -Werror \
  -I"$root/andromeda-abi/include" -o "$plugin" "$plugin_source" >"$work/build-c-plugin.log" 2>&1

cp "$cargo_target/$target/debug/andromeda_entry.dll" "$entry"
cp "$cargo_target/$target/debug/andromeda-loader.exe" "$loader"
cp "$cargo_target/$target/debug/andromeda.dll" "$payload"
cp "$cargo_target/$target/debug/andromeda-runner.exe" "$runner"
for file in "$entry" "$loader" "$payload" "$runner" "$plugin"; do
  test -s "$file"
done
file "$entry" "$loader" "$payload" "$runner" "$plugin" | grep -F 'PE32+' >/dev/null

prefix="$work/prefix"
entry_stage="$prefix/drive_c/andromeda_entry.dll"
wine_env=(env -u DISPLAY
  "WINEPREFIX=$prefix"
  "WINEARCH=win64"
  "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
  "WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
  'WINEDEBUG=-all'
  'WINEDLLOVERRIDES=d3d11,dxgi=b')

"${wine_env[@]}" timeout --foreground 90s wineboot -u >"$work/wineboot.log" 2>&1
"${wine_env[@]}" wine reg add 'HKCU\Software\Wine\Drivers' /v Graphics /t REG_SZ /d wayland /f >"$work/wine-graphics.log" 2>&1
cp "$entry" "$entry_stage"

appdata_win=$("${wine_env[@]}" wine cmd /c 'echo %APPDATA%' | tr -d '\r\n')
appdata=$("${wine_env[@]}" winepath -u "$appdata_win")
config_root="$appdata/Andromeda"
plugin_root="$config_root/plugins"
mkdir -p "$plugin_root" "$config_root/loader/dev"
cat >"$config_root/andromeda_config.json" <<'JSON'
{
  "devBuild": true,
  "latestVersion": "0.0.1",
  "checkForUpdates": false,
  "plugins": [],
  "seenPlugins": [],
  "uiShortcut": "F12"
}
JSON
cp "$payload" "$config_root/loader/dev/andromeda.dll"
cp "$plugin_manifest" "$plugin_root/c.json"
cp "$plugin" "$plugin_root/$plugin_binary"

entry_win=$("${wine_env[@]}" winepath -w "$entry_stage")
loader_win=$("${wine_env[@]}" winepath -w "$loader")
runner_win=$("${wine_env[@]}" winepath -w "$runner")

printf 'prepared entry=%s\n' "$entry_stage"
printf 'prepared payload=%s\n' "$config_root/loader/dev/andromeda.dll"
printf 'prepared runner=%s\n' "$runner"
printf 'prepared plugin=%s\n' "$plugin_root/$plugin_binary"
printf 'prepared prefix=%s\n' "$prefix"

if [[ $mode == prepare ]]; then
  printf 'entry-loader runner integration: PREPARED (no CLI launch)\n'
  exit 0
fi

run_log="$work/integration.log"
set +e
"${wine_env[@]}" APPDATA="$appdata_win" timeout --foreground 120s wine "$loader_win" launch \
  --bootstrap "$entry_win" --timeout-ms 30000 -- "$runner_win" --standalone --frames 120 \
  --fixed-dt 0.0166666667 --width 640 --height 480 >"$run_log" 2>&1
run_status=$?
set -e

cat "$config_root/logs/Andromeda.log" >>"$run_log" 2>/dev/null || true
cat "$config_root/logs/Andromeda.Entry.log" >>"$run_log" 2>/dev/null || true

if [[ $run_status -ne 0 ]]; then
  printf 'entry-loader runner integration: FAIL (loader/runner status %s)\n' "$run_status" >&2
  printf 'log: %s\n' "$run_log" >&2
  tail -100 "$run_log" >&2
  exit 1
fi

grep -F 'backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true' "$run_log" >/dev/null
grep -F 'DX11 capture armed:' "$run_log" >/dev/null
grep -F '[HOOK] Swapchain created:' "$run_log" >/dev/null
grep -F 'C plugin frame 1 completed' "$run_log" >/dev/null

printf 'entry-loader runner integration: PASS\n'
printf 'assertions: bootstrap Ready/error 0 gate, DX11 capture armed, swapchain intercepted, C plugin frame 1, exact D3d11 summary, exit 0\n'
printf 'logs preserved at: %s\n' "$work"
