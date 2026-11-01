#!/usr/bin/env bash
set -euo pipefail

# Build and launch are deliberately separate.  This script never selects Wine,
# downloads Proton, or uses the user's Andromeda configuration.  --prepare is
# the safe default; --run requires an artifact directory produced by prepare.
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
artifact_root=${DX12_PRESENT_ARTIFACT_ROOT:-/tmp/opencode/andromeda-dx12-present/host}
mode=prepare
case "${1:-}" in
  ""|--prepare) mode=prepare ;;
  --run) mode=run ;;
  *) printf 'usage: %s [--prepare|--run] [--queue-change|--expect-no-marker]\n' "$0" >&2; exit 2 ;;
esac
case "${2:-}" in
  "") fixture_mode=positive ;;
  --queue-change) fixture_mode=queue-change ;;
  --expect-no-marker) fixture_mode=expect-no-marker ;;
  *) printf 'usage: %s [--prepare|--run] [--queue-change|--expect-no-marker]\n' "$0" >&2; exit 2 ;;
esac
if [[ $# -gt 2 ]]; then
  printf 'usage: %s [--prepare|--run] [--queue-change|--expect-no-marker]\n' "$0" >&2
  exit 2
fi

mkdir -p "$artifact_root"
if [[ "$mode" == prepare ]]; then
  work=$(mktemp -d "$artifact_root/run.XXXXXX")
  cargo_target=${DX12_PRESENT_CARGO_TARGET_DIR:-$root/target}
  build_tmp=${DX12_PRESENT_TMPDIR:-$work/tmp}
  mkdir -p "$cargo_target" "$build_tmp" "$work/app/Andromeda/loader/dev" "$work/config"
  exec_log="$work/commands.log"
  : >"$exec_log"
  run_build() {
    local label=$1
    shift
    printf '+ (cd %q && ' "$root" >>"$exec_log"
    printf '%q ' env TMPDIR="$build_tmp" CARGO_TARGET_DIR="$cargo_target" CARGO_INCREMENTAL=0 cargo build --locked --offline --target "$target" "$@" >>"$exec_log"
    printf '\n' >>"$exec_log"
    if ! (cd "$root" && env TMPDIR="$build_tmp" CARGO_TARGET_DIR="$cargo_target" CARGO_INCREMENTAL=0 \
      cargo build --locked --offline --target "$target" "$@" >"$work/build-$label.log" 2>&1); then
      tail -100 "$work/build-$label.log" >&2
      return 1
    fi
  }
  for command in cargo rustup sha256sum file; do command -v "$command" >/dev/null || { printf 'blocked: missing %s\n' "$command" >&2; exit 2; }; done
  rustup target list --installed | grep -Fx "$target" >/dev/null || { printf 'blocked: target %s is not installed\n' "$target" >&2; exit 2; }
  run_build entry -p andromeda-entry --no-default-features --features loader
  run_build payload -p andromeda-lib --no-default-features --features dx12-fixture
  run_build host -p andromeda-runner --no-default-features --features dx12-fixture-host --bin andromeda-dx12-host

  cp "$cargo_target/$target/debug/andromeda_entry.dll" "$work/app/andromeda_entry.dll"
  cp "$cargo_target/$target/debug/andromeda-loader.exe" "$work/app/andromeda-loader.exe"
  cp "$cargo_target/$target/debug/andromeda.dll" "$work/app/Andromeda/loader/dev/andromeda.dll"
  cp "$cargo_target/$target/debug/andromeda-dx12-host.exe" "$work/app/andromeda-dx12-host.exe"
  cat >"$work/app/Andromeda/andromeda_config.json" <<'JSON'
{
  "devBuild": true,
  "latestVersion": "0.0.1",
  "checkForUpdates": false,
  "plugins": [],
  "seenPlugins": [],
  "uiShortcut": "F12"
}
JSON
  {
    printf 'artifact=%s\n' "$work"
    printf 'target=%s\n' "$target"
    printf 'build_cwd=%s\n' "$root"
    printf 'build_tmp=%s\n' "$build_tmp"
    printf 'cargo_target=%s\n' "$cargo_target"
    printf 'entry=%s\nloader=%s\npayload=%s\nhost=%s\n' \
      "$work/app/andromeda_entry.dll" "$work/app/andromeda-loader.exe" \
      "$work/app/Andromeda/loader/dev/andromeda.dll" "$work/app/andromeda-dx12-host.exe"
    printf 'payload_lookup=Andromeda/loader/dev/andromeda.dll\n'
    printf 'fixture_exports=GetModuleHandle(andromeda.dll)+AndromedaDx12FixtureRegister+AndromedaDx12FixtureQuery\n'
    printf 'launch=not-run\n'
  } >"$work/manifest.txt"
  sha256sum "$work/app/andromeda_entry.dll" "$work/app/andromeda-loader.exe" \
    "$work/app/Andromeda/loader/dev/andromeda.dll" "$work/app/andromeda-dx12-host.exe" >"$work/hashes.txt"
  file "$work/app"/* "$work/app/Andromeda/loader/dev/andromeda.dll" >"$work/file-types.txt"
  printf 'DX12 present host prepared: %s\n' "$work"
  printf 'compile evidence: %s\n' "$exec_log"
  exit 0
fi

artifact=${DX12_PRESENT_ARTIFACTS:-}
if [[ -z "$artifact" ]]; then
  printf 'blocked: --run requires DX12_PRESENT_ARTIFACTS=<prepared artifact directory>\n' >&2
  exit 2
fi
test -s "$artifact/app/andromeda_entry.dll"
test -s "$artifact/app/andromeda-loader.exe"
test -s "$artifact/app/Andromeda/loader/dev/andromeda.dll"
test -s "$artifact/app/andromeda-dx12-host.exe"

# These are the exact cached runtime defaults recorded in the parent hardware
# context.  Overrides are explicit so a missing runtime cannot cause a silent
# fallback to system Wine or a new download.
proton=${DX12_PROTON:-/home/mimi/.local/share/Steam/compatibilitytools.d/UMU-Proton-10.0-4/proton}
compat=${DX12_COMPAT_DATA_PATH:-/tmp/opencode/andromeda-dx12/attempt-2-umu-proton/compatdata}
steam_root=${STEAM_COMPAT_CLIENT_INSTALL_PATH:-/home/mimi/.local/share/Steam}
test -x "$proton" || { printf 'blocked: cached Proton runtime is missing or not executable: %s\n' "$proton" >&2; exit 2; }
test -d "$compat/pfx" || {
  printf 'blocked: verified Proton prefix is absent; refusing to runinprefix or handcraft a prefix: %s\n' "$compat/pfx" >&2
  exit 2
}
if [[ -z "${WAYLAND_DISPLAY:-}" || -z "${XDG_RUNTIME_DIR:-}" ]]; then
  printf 'blocked: WAYLAND_DISPLAY and XDG_RUNTIME_DIR must be explicitly selected\n' >&2
  exit 2
fi
wayland_socket="$WAYLAND_DISPLAY"
if [[ "$wayland_socket" != /* ]]; then wayland_socket="$XDG_RUNTIME_DIR/$wayland_socket"; fi
test -S "$wayland_socket" || {
  printf 'blocked: selected Wayland socket is unavailable: %s\n' "$wayland_socket" >&2
  exit 2
}

to_z_path() {
  local path=$1
  case "$path" in
    /*) printf 'Z:%s' "${path//\//\\}" ;;
    *) printf '%s' "$path" ;;
  esac
}

host_win=$(to_z_path "$artifact/app/andromeda-dx12-host.exe")
entry_win=$(to_z_path "$artifact/app/andromeda_entry.dll")
loader_win=$(to_z_path "$artifact/app/andromeda-loader.exe")
window_preflight_log="$artifact/window-preflight.log"
set +e
(cd "$root" && env STEAM_COMPAT_DATA_PATH="$compat" \
  STEAM_COMPAT_CLIENT_INSTALL_PATH="$steam_root" SteamAppId=0 WINEDEBUG=-all \
  timeout --foreground 30s "$proton" runinprefix "$host_win" --window-self-test) \
  >"$window_preflight_log" 2>&1
window_status=$?
set -e
if [[ "$window_status" -ne 0 ]]; then
  printf 'blocked: HWND window preflight failed (%s); log=%s\n' "$window_status" "$window_preflight_log" >&2
  exit 2
fi
config_probe_log="$artifact/config-root-probe.log"
set +e
(cd "$root" && env STEAM_COMPAT_DATA_PATH="$compat" \
  STEAM_COMPAT_CLIENT_INSTALL_PATH="$steam_root" SteamAppId=0 WINEDEBUG=-all \
  "$proton" runinprefix "$host_win" --print-config-root) \
  >"$config_probe_log" 2>&1
probe_status=$?
set -e
if [[ "$probe_status" -ne 0 ]]; then
  printf 'blocked: Windows config-root probe failed (%s); log=%s\n' "$probe_status" "$config_probe_log" >&2
  exit 2
fi
config_win=$(grep -m1 '^DX12_CONFIG_ROOT_WINDOWS=' "$config_probe_log" | cut -d= -f2- || true)
if [[ "${config_win:0:2}" != C: ]]; then
  printf 'blocked: config probe returned an unexpected Windows drive: %s\n' "$config_win" >&2
  exit 2
fi
case "$config_win" in
  *'\AppData\Roaming\Andromeda'|*'\AppData\Roaming\Andromeda\') ;;
  *) printf 'blocked: config probe did not prove Roaming AppData Andromeda root: %s\n' "$config_win" >&2; exit 2 ;;
esac
config_relative=${config_win#C:}
config_relative=${config_relative#\\}
config_relative=${config_relative//\\//}
config_root="$compat/pfx/drive_c/$config_relative"
mkdir -p "$config_root/loader/dev"
cp "$artifact/app/Andromeda/andromeda_config.json" "$config_root/andromeda_config.json"
cp "$artifact/app/Andromeda/loader/dev/andromeda.dll" "$config_root/loader/dev/andromeda.dll"
test -f "$config_root/andromeda_config.json" -a -f "$config_root/loader/dev/andromeda.dll"

user_config=${HOME:-}/.config/Andromeda
before_user_config=absent
if [[ -d "$user_config" ]]; then before_user_config=$(find "$user_config" -type f -print0 | sort -z | xargs -0 sha256sum); fi
isolated_hashes() {
  find "$config_root" -path "$config_root/logs" -prune -o -type f -print0 | sort -z | xargs -0 sha256sum 2>/dev/null || true
}
before_isolated_config=$(isolated_hashes)
run_log="$artifact/dx12-present-${fixture_mode}.log"
args=("$host_win")
case "$fixture_mode" in
  queue-change) args+=(--queue-change) ;;
  expect-no-marker) args+=(--expect-no-marker) ;;
esac
{
  printf 'cwd=%s\n' "$root"
  printf 'runtime_context=/tmp/opencode/andromeda-dx12/parent-hardware-final/context.txt\n'
  printf 'proton=%s\ncompat=%s\nsteam_root=%s\nartifact=%s\n' "$proton" "$compat" "$steam_root" "$artifact"
  printf 'display=%s\nwayland_display=%s\nxdg_runtime_dir=%s\nwayland_socket=%s\nwindow_preflight=%s\nconfig_root_probe=%s\nconfig_isolation=prefix:%s\nuser_config_before=%s\nisolated_hashes_before=%s\n' \
    "${DISPLAY-<unset>}" "$WAYLAND_DISPLAY" "$XDG_RUNTIME_DIR" "$wayland_socket" "$window_preflight_log" "$config_win" "$config_root" "$before_user_config" "$before_isolated_config"
  printf 'windows_paths=loader:%s bootstrap:%s host:%s\n' "$loader_win" "$entry_win" "$host_win"
  printf 'command=cwd=%q env DISPLAY=%q WAYLAND_DISPLAY=%q XDG_RUNTIME_DIR=%q STEAM_COMPAT_DATA_PATH=%q STEAM_COMPAT_CLIENT_INSTALL_PATH=%q SteamAppId=0 WINEDEBUG=-all VKD3D_DEBUG=none WINEDLLOVERRIDES=d3d11,dxgi,d3d12,d3d12core=n,b timeout --foreground %q ' \
    "$root" "${DISPLAY-<unset>}" "$WAYLAND_DISPLAY" "$XDG_RUNTIME_DIR" "$compat" "$steam_root" "${DX12_PRESENT_TIMEOUT:-180}s"
  printf '%q ' "$proton" runinprefix "$loader_win" launch --bootstrap "$entry_win" --timeout-ms 30000 -- "${args[@]}"
  printf '\n'
  start_epoch=$(date +%s)
  set +e
  (cd "$root" && env \
    STEAM_COMPAT_DATA_PATH="$compat" STEAM_COMPAT_CLIENT_INSTALL_PATH="$steam_root" SteamAppId=0 \
    WINEDEBUG=-all VKD3D_DEBUG=none WINEDLLOVERRIDES=d3d11,dxgi,d3d12,d3d12core=n,b \
    timeout --foreground "${DX12_PRESENT_TIMEOUT:-180}s" "$proton" runinprefix "$loader_win" launch \
      --bootstrap "$entry_win" --timeout-ms 30000 -- "${args[@]}")
  run_status=$?
  end_epoch=$(date +%s)
  set -e
  printf 'launch_status=%s\nlaunch_elapsed_seconds=%s\n' "$run_status" "$((end_epoch - start_epoch))"
} >"$run_log" 2>&1

after_user_config=absent
if [[ -d "$user_config" ]]; then after_user_config=$(find "$user_config" -type f -print0 | sort -z | xargs -0 sha256sum); fi
after_isolated_config=$(isolated_hashes)
printf 'user_config_after=%s\nisolated_hashes_after=%s\n' "$after_user_config" "$after_isolated_config" >>"$run_log"
if [[ "$before_user_config" != "$after_user_config" ]]; then
  printf 'FAIL: user config changed; log=%s\n' "$run_log" >&2
  exit 1
fi
if [[ "$before_isolated_config" != "$after_isolated_config" ]]; then
  printf 'FAIL: isolated non-log config changed; log=%s\n' "$run_log" >&2
  exit 1
fi
if [[ "$run_status" -ne 0 ]]; then
  printf 'FAIL: Proton/loader/host returned %s; log=%s\n' "$run_status" "$run_log" >&2
  exit "$run_status"
fi
printf 'DX12 present host launch complete: %s\n' "$run_log"
