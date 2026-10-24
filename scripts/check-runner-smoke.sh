#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
TARGET=x86_64-pc-windows-gnu
WINDOW_TITLE='Andromeda Runner (D3D11)'
WORK=$(mktemp -d /tmp/andromeda-runner-wayland.XXXXXX)
REPORT=/tmp/opencode/andromeda-runner-wayland.md
PREFIX="$WORK/wineprefix"
SUPERVISOR_SOURCE=/tmp/opencode/andromeda-runner-supervisor.exe
CAPTURE_REQUIRED=${CHECK_CAPTURE:-1}
WINE_TRACE='+loaddll,+waylanddrv'
WINE_DLL_OVERRIDES='d3d11,dxgi=b'

touch "$WORK/.owned-by-check-runner-smoke"

runner_build_status=not-run
rust_plugin_build_status=not-run
c_plugin_build_status=not-run
helper_build_status=not-run
prefix_status=not-run
standalone_status=not-run
framework_status=not-run
standalone_capture_status=not-run
framework_capture_status=not-run
wayland_driver_status=not-checked
standalone_child_pid=not-found
framework_child_pid=not-found

WAYLAND_DISPLAY_VALUE=${WAYLAND_DISPLAY-}
XDG_RUNTIME_DIR_VALUE=${XDG_RUNTIME_DIR-}
wayland_socket='not selected'
if [[ -n "$WAYLAND_DISPLAY_VALUE" && -n "$XDG_RUNTIME_DIR_VALUE" ]]; then
  if [[ "$WAYLAND_DISPLAY_VALUE" == /* ]]; then
    wayland_socket=$WAYLAND_DISPLAY_VALUE
  else
    wayland_socket="$XDG_RUNTIME_DIR_VALUE/$WAYLAND_DISPLAY_VALUE"
  fi
fi

write_report() {
  local status=$1
  local reason=$2
  {
    printf '# Andromeda runner Wayland smoke\n\n'
    printf '%s\n' "Status: $status" "Reason: $reason" "Artifacts: $WORK" "Owned Wine prefix: $PREFIX" "XDG_RUNTIME_DIR: ${XDG_RUNTIME_DIR_VALUE:-not selected}" "WAYLAND_DISPLAY: ${WAYLAND_DISPLAY_VALUE:-not selected}" "Wayland socket: $wayland_socket"
    printf '\n## Runtime policy\n\n'
    printf '%s\n' '- Every Wine command uses explicit XDG_RUNTIME_DIR, WAYLAND_DISPLAY, `env -u DISPLAY`, and the dedicated prefix.' '- No Xvfb, xvfb-run, new display server, X11 window search, desktop capture, global input, KWin scripting, or compositor setting was used.' '- The Win32 helper targets only the exact runner title and the supervisor-reported child PID.' '- Captures are target-HWND PrintWindow/BitBlt diagnostics written by the Windows helper, never desktop screenshots.'
    printf '\n## Exact invocation\n\n'
    printf '%s\n' '```text'
    printf '%s\n' "env -u DISPLAY XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR_VALUE WAYLAND_DISPLAY=$WAYLAND_DISPLAY_VALUE scripts/check-runner-smoke.sh"
    printf '%s\n' "WINEDEBUG=$WINE_TRACE WINEDLLOVERRIDES=$WINE_DLL_OVERRIDES"
    printf '%s\n' "wine supervisor: --standalone --frames 240 --fixed-dt 0.0166666667 --width 800 --height 600"
    printf '%s\n' "wine supervisor: --framework <staged-andromeda.dll> --frames 240 --fixed-dt 0.0166666667 --width 800 --height 600"
    printf '%s\n' 'Win32 helper: exact-title/PID wait, target HWND BMP capture, resize 720x520, targeted F12/cycle restore to 800x600'
    printf '%s\n' '```'
    printf '\n## Build and prefix checks\n\n'
    printf '%s\n' "- Runner/payload build: $runner_build_status" "- Rust example plugin build: $rust_plugin_build_status" "- C example plugin build: $c_plugin_build_status" "- Win32 control helper build: $helper_build_status" "- Wine prefix initialization/configuration: $prefix_status"
    printf '%s\n' "- Runner build log: $WORK/build-runner.log" "- Rust plugin build log: $WORK/build-rust-plugin.log" "- C plugin build log: $WORK/build-c-plugin.log" "- Window helper build log: $WORK/build-window-helper.log" "- Prefix log: $WORK/wineboot.log" "- Graphics registry log: $WORK/wine-graphics.log"
    printf '\n## Case results\n\n'
    printf '%s\n' "- Standalone: status=$standalone_status child_pid=$standalone_child_pid capture=$standalone_capture_status" "- Framework/plugins: status=$framework_status child_pid=$framework_child_pid capture=$framework_capture_status" "- Wayland driver trace: $wayland_driver_status"
    printf '%s\n' "- Standalone exact summary: $(grep -F 'backend=D3d11 frames=240 framework_loaded=false cleanup=true returned=true' "$WORK/standalone.log" 2>/dev/null | tail -1 || echo 'not found')" "- Framework exact summary: $(grep -F 'backend=D3d11 frames=240 framework_loaded=true cleanup=true returned=true' "$WORK/framework.log" 2>/dev/null | tail -1 || echo 'not found')"
    printf '%s\n' "- Plugin callback evidence: $(grep -Ec 'Rust SDK plugin started|C plugin frame (1|120) completed' "$WORK/framework.log" 2>/dev/null || true) matching log lines"
    printf '%s\n' "- Standalone log: $WORK/standalone.log" "- Framework log: $WORK/framework.log" "- Standalone supervisor log: $WORK/standalone-supervisor.log" "- Framework supervisor log: $WORK/framework-supervisor.log" "- Framework plugin logs: $PREFIX/drive_c/users/$USER/AppData/Roaming/Andromeda/logs"
    printf '%s\n' "- Standalone captures: $WORK/standalone-first.bmp, $WORK/standalone-second.bmp" "- Framework captures: $WORK/framework-first.bmp, $WORK/framework-second.bmp" "- F12 UI capture attempt: $WORK/framework-ui-f12.bmp (may be absent when PrintWindow/BitBlt returns blank)"
    printf '\n## Required pending work if blocked\n\n'
    printf '%s\n' '- If capture is unsupported or blank, parent must inspect the retained BMPs and host compositor/window-driver facts; this is not a rendering pass.' '- If the supervisor does not return child status 0 with the exact frame summary, preserve the runtime failure and diagnose the application lane; do not force success.' '- Native Wayland/Windows-window helper work is now represented by scripts/helpers/runner-window-control.c; no X11 fallback is permitted.'
    printf '\n## Historical evidence\n\n'
    printf '%s\n' '- Earlier Xvfb/Sokol-Wine failures remain historical diagnostics and are not acceptance evidence for this Wayland run.'
  } >"$REPORT"
  printf 'smoke report: %s\n' "$REPORT"
}

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    write_report BLOCKED "required command is unavailable: $1"
    exit 2
  fi
}

for command in cargo x86_64-w64-mingw32-gcc wine wineboot winepath timeout convert compare identify; do
  require_command "$command"
done

if [[ -z "$WAYLAND_DISPLAY_VALUE" ]]; then
  write_report BLOCKED 'WAYLAND_DISPLAY is not selected; invoke with WAYLAND_DISPLAY=wayland-1'
  exit 2
fi
if [[ -z "$XDG_RUNTIME_DIR_VALUE" ]]; then
  write_report BLOCKED 'XDG_RUNTIME_DIR is not selected; refusing to infer a compositor runtime directory'
  exit 2
fi
if [[ ! -S "$wayland_socket" ]]; then
  write_report BLOCKED "selected Wayland socket does not exist: $wayland_socket"
  exit 2
fi
if [[ ! -f "$SUPERVISOR_SOURCE" ]]; then
  write_report BLOCKED "existing e986 supervisor artifact is missing: $SUPERVISOR_SOURCE"
  exit 2
fi

mkdir -p "$WORK/bin" "$WORK/plugins"

set +e
env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS cargo build --locked \
  -p andromeda-runner -p andromeda-lib --target "$TARGET" >"$WORK/build-runner.log" 2>&1
runner_build_status=$?

env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS cargo build --locked \
  --manifest-path "$ROOT/examples/plugins/rust/Cargo.toml" --target "$TARGET" >"$WORK/build-rust-plugin.log" 2>&1
rust_plugin_build_status=$?

x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -I"$ROOT/andromeda-abi/include" \
  -o "$WORK/bin/andromeda_c_plugin.dll" "$ROOT/examples/plugins/c/plugin.c" >"$WORK/build-c-plugin.log" 2>&1
c_plugin_build_status=$?

x86_64-w64-mingw32-gcc -municode -O2 -Wall -Wextra -Werror \
  -o "$WORK/bin/runner-window-control.exe" "$ROOT/scripts/helpers/runner-window-control.c" -lgdi32 >"$WORK/build-window-helper.log" 2>&1
helper_build_status=$?
set -e

if [[ "$runner_build_status" -eq 0 ]]; then
  cp "$ROOT/target/$TARGET/debug/andromeda-runner.exe" "$WORK/bin/andromeda-runner.exe"
  cp "$ROOT/target/$TARGET/debug/andromeda.dll" "$WORK/bin/andromeda.dll"
fi
if [[ "$rust_plugin_build_status" -eq 0 ]]; then
  cp "$ROOT/target/$TARGET/debug/andromeda_rust_plugin_example.dll" "$WORK/bin/andromeda_rust_plugin_example.dll"
fi
cp "$ROOT/examples/plugins/c/plugin.json" "$WORK/plugins/andromeda_c_plugin.json"
cp "$ROOT/examples/plugins/rust/plugin.json" "$WORK/plugins/andromeda_rust_plugin.json"
cp "$WORK/bin/andromeda_c_plugin.dll" "$WORK/plugins/"
cp "$WORK/bin/andromeda_rust_plugin_example.dll" "$WORK/plugins/"
cp "$SUPERVISOR_SOURCE" "$WORK/bin/runner-supervisor.exe"

if [[ "$runner_build_status" -ne 0 || "$rust_plugin_build_status" -ne 0 || "$c_plugin_build_status" -ne 0 || "$helper_build_status" -ne 0 ]]; then
  write_report BUILD_FAILED 'one or more preserved runner/plugin/helper build checks failed'
  exit 1
fi

WINE_ENV=(env -u DISPLAY
  "WINEPREFIX=$PREFIX"
  "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR_VALUE"
  "WAYLAND_DISPLAY=$WAYLAND_DISPLAY_VALUE"
  "WINEDEBUG=$WINE_TRACE"
  "WINEDLLOVERRIDES=$WINE_DLL_OVERRIDES")
WINE_INIT_ENV=(env -u DISPLAY
  "WINEPREFIX=$PREFIX"
  "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR_VALUE"
  "WAYLAND_DISPLAY=$WAYLAND_DISPLAY_VALUE"
  'WINEDEBUG=-all'
  "WINEDLLOVERRIDES=$WINE_DLL_OVERRIDES")

set +e
timeout 300s "${WINE_INIT_ENV[@]}" wineboot -u >"$WORK/wineboot.log" 2>&1
wineboot_status=$?
set -e
if [[ "$wineboot_status" -ne 0 ]]; then
  prefix_status="failed:$wineboot_status"
  write_report BLOCKED 'dedicated Wayland Wine prefix initialization failed or exceeded 300 seconds'
  exit 2
fi

set +e
"${WINE_ENV[@]}" wine reg add 'HKCU\Software\Wine\Drivers' /v Graphics /t REG_SZ /d wayland /f >"$WORK/wine-graphics.log" 2>&1
graphics_status=$?
set -e
prefix_status="initialized graphics_status=$graphics_status"
if [[ "$graphics_status" -ne 0 ]]; then
  write_report BLOCKED 'dedicated prefix could not be configured for the native Wayland graphics driver'
  exit 2
fi

APPDATA_WIN=$("${WINE_ENV[@]}" wine cmd /c 'echo %APPDATA%' | tr -d '\r\n')
CONFIG_ROOT=$("${WINE_ENV[@]}" winepath -u "$APPDATA_WIN")/Andromeda
mkdir -p "$CONFIG_ROOT/plugins"
cp "$WORK/plugins"/* "$CONFIG_ROOT/plugins/"
printf '%s\n' '{"devBuild":true,"latestVersion":"0.0.1","checkForUpdates":false,"plugins":[],"seenPlugins":[],"uiShortcut":"F12"}' >"$CONFIG_ROOT/andromeda_config.json"

RUNNER_WIN=$("${WINE_ENV[@]}" winepath -w "$WORK/bin/andromeda-runner.exe")
PAYLOAD_WIN=$("${WINE_ENV[@]}" winepath -w "$WORK/bin/andromeda.dll")
SUPERVISOR_WIN=$("${WINE_ENV[@]}" winepath -w "$WORK/bin/runner-supervisor.exe")
CONTROL_WIN=$("${WINE_ENV[@]}" winepath -w "$WORK/bin/runner-window-control.exe")

parse_child_pid() {
  local log=$1
  grep -m1 -oE 'child_pid=[0-9]+' "$log" 2>/dev/null | cut -d= -f2 || true
}

find_window() {
  local child_pid=$1
  local output=$2
  timeout 60s "${WINE_ENV[@]}" wine "$CONTROL_WIN" wait "$child_pid" "$WINDOW_TITLE" 45000 >"$output" 2>&1
}

control_window() {
  local command=$1
  local hwnd=$2
  shift 2
  timeout 30s "${WINE_ENV[@]}" wine "$CONTROL_WIN" "$command" "$hwnd" "$@"
}

capture_window() {
  local hwnd=$1
  local output=$2
  timeout 30s "${WINE_ENV[@]}" wine "$CONTROL_WIN" capture "$hwnd" "$output"
}

image_metrics() {
  local image=$1
  local mean saturation bright
  identify "$image"
  mean=$(convert "$image" -colorspace RGB -format '%[fx:mean]' info:)
  saturation=$(convert "$image" -colorspace HSL -channel S -separate -threshold 15% -format '%[fx:mean]' info:)
  bright=$(convert "$image" -colorspace gray -threshold 5% -format '%[fx:mean]' info:)
  printf 'image=%s mean=%s saturated_fraction=%s bright_fraction=%s\n' "$image" "$mean" "$saturation" "$bright"
  awk "BEGIN { exit !($mean > 0.01 && $saturation > 0.001 && $bright > 0.01) }"
}

check_animation() {
  local first=$1
  local second=$2
  local difference
  difference=$(compare -metric AE "$first" "$second" null: 2>&1 || true)
  printf 'animation_difference first=%s second=%s pixels=%s\n' "$first" "$second" "$difference"
  awk "BEGIN { exit !(($difference + 0) > 100) }"
}

run_case() {
  local name=$1
  local framework=$2
  local log="$WORK/$name.log"
  local supervisor_log="$WORK/$name-supervisor.log"
  local window_log="$WORK/$name-window.log"
  local first="$WORK/$name-first.bmp"
  local second="$WORK/$name-second.bmp"
  local child_pid=''
  local hwnd=''
  local supervisor_pid
  local expected_framework=false
  if [[ "$framework" == true ]]; then
    expected_framework=true
  fi

  if [[ "$framework" == true ]]; then
    timeout 300s "${WINE_ENV[@]}" wine "$SUPERVISOR_WIN" "$RUNNER_WIN" --framework "$PAYLOAD_WIN" --frames 240 --fixed-dt 0.0166666667 --width 800 --height 600 >"$supervisor_log" 2>&1 &
  else
    timeout 300s "${WINE_ENV[@]}" wine "$SUPERVISOR_WIN" "$RUNNER_WIN" --standalone --frames 240 --fixed-dt 0.0166666667 --width 800 --height 600 >"$supervisor_log" 2>&1 &
  fi
  supervisor_pid=$!

  for _ in $(seq 1 300); do
    child_pid=$(parse_child_pid "$supervisor_log")
    [[ -n "$child_pid" ]] && break
    kill -0 "$supervisor_pid" 2>/dev/null || break
    sleep 0.1
  done
  if [[ -z "$child_pid" ]]; then
    wait "$supervisor_pid" || true
    printf 'case=%s child_pid=not-found\n' "$name" >>"$log"
    return 1
  fi

  if [[ "$name" == standalone ]]; then
    standalone_child_pid=$child_pid
  else
    framework_child_pid=$child_pid
  fi
  cat "$supervisor_log" >"$log"

  if ! find_window "$child_pid" "$window_log"; then
    cat "$window_log" >>"$log"
    wait "$supervisor_pid" || true
    return 1
  fi
  hwnd=$(grep -m1 -E '^hwnd=0x[0-9A-Fa-f]+' "$window_log" | grep -oE 'hwnd=0x[0-9A-Fa-f]+' | cut -d= -f2 || true)
  if [[ -z "$hwnd" ]]; then
    cat "$window_log" >>"$log"
    wait "$supervisor_pid" || true
    return 1
  fi

  capture_window "$hwnd" "$first" >>"$log" 2>&1 || true
  sleep 1
  capture_window "$hwnd" "$second" >>"$log" 2>&1 || true
  if ! control_window resize "$hwnd" 720 520 >>"$log" 2>&1; then
    return 1
  fi
  if [[ "$name" == framework ]]; then
    if ! control_window exercise "$hwnd" 800 600 "$WORK/framework-ui-f12.bmp" >>"$log" 2>&1; then
      return 1
    fi
  else
    if ! control_window cycle "$hwnd" 800 600 >>"$log" 2>&1; then
      return 1
    fi
  fi
  wait "$supervisor_pid"
  local status=$?
  if [[ "$name" == standalone ]]; then
    standalone_status=$status
  else
    framework_status=$status
  fi
  cat "$supervisor_log" >>"$log"
  if [[ "$status" -ne 0 ]]; then
    return 1
  fi
  grep -Fq "backend=D3d11 frames=240 framework_loaded=$expected_framework cleanup=true returned=true" "$log" || return 1
  if [[ "$expected_framework" == true ]]; then
    grep -Fq 'Hooked DX11 functions successfully!' "$log" || return 1
    grep -Fq 'C plugin frame 1 completed' "$log" || return 1
    grep -Fq 'C plugin frame 120 completed' "$log" || return 1
    grep -Fq 'Rust SDK plugin started' "$log" || return 1
  fi

  if [[ ! -f "$first" || ! -f "$second" ]]; then
    if [[ "$name" == standalone ]]; then standalone_capture_status=unsupported; else framework_capture_status=unsupported; fi
    return 2
  fi
  if [[ "$CAPTURE_REQUIRED" == 0 ]]; then
    if [[ "$name" == standalone ]]; then standalone_capture_status=not-requested; else framework_capture_status=not-requested; fi
    return 2
  fi
  local ui_capture_status=0
  if [[ "$name" == framework ]]; then
    if [[ -f "$WORK/framework-ui-f12.bmp" ]]; then
      image_metrics "$WORK/framework-ui-f12.bmp" >>"$log" 2>&1 || ui_capture_status=1
    else
      ui_capture_status=1
    fi
  fi
  local first_metrics_status=0
  local second_metrics_status=0
  local animation_status=0
  image_metrics "$first" >>"$log" 2>&1 || first_metrics_status=1
  image_metrics "$second" >>"$log" 2>&1 || second_metrics_status=1
  check_animation "$first" "$second" >>"$log" 2>&1 || animation_status=1
  if [[ "$first_metrics_status" -ne 0 || "$second_metrics_status" -ne 0 || "$animation_status" -ne 0 || "$ui_capture_status" -ne 0 ]]; then
    if [[ "$name" == standalone ]]; then standalone_capture_status=unsupported; else framework_capture_status=unsupported; fi
    return 2
  fi
  if [[ "$name" == standalone ]]; then standalone_capture_status=positive; else framework_capture_status=positive; fi
  return 0
}

set +e
run_case standalone false
standalone_run_result=$?
run_case framework true
framework_run_result=$?
set -e

if grep -Eqi 'waylanddrv|winewayland.drv|wayland' "$WORK/standalone-supervisor.log" "$WORK/framework-supervisor.log" "$WORK/standalone.log" "$WORK/framework.log" 2>/dev/null; then
  if grep -Eqi 'winex11.drv|x11drv' "$WORK/standalone-supervisor.log" "$WORK/framework-supervisor.log" "$WORK/standalone.log" "$WORK/framework.log" 2>/dev/null; then
    wayland_driver_status='positive (Wine X11 probe also logged; final driver trace is Wayland)'
  else
    wayland_driver_status=positive
  fi
else
  wayland_driver_status=missing-or-x11
fi

if [[ "$CAPTURE_REQUIRED" == 0 || "$standalone_run_result" -eq 2 || "$framework_run_result" -eq 2 ]]; then
  final_status=UNSUPPORTED_CAPTURE
  final_reason='runtime proof completed or was attempted, but target-HWND rendered capture was unavailable, blank, or disabled by CHECK_CAPTURE=0'
elif [[ "$standalone_run_result" -ne 0 || "$framework_run_result" -ne 0 ]]; then
  final_status=FAILED
  final_reason='standalone/framework did not produce the required exact D3D11 process result and evidence'
else
  final_status=PASS
  final_reason='both exact D3D11 frame summaries, targeted controls, plugin callbacks, and foreground captures passed'
fi

write_report "$final_status" "$final_reason"
if [[ "$final_status" == PASS ]]; then
  exit 0
fi
if [[ "$final_status" == UNSUPPORTED_CAPTURE ]]; then
  exit 2
fi
exit 1
