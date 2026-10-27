#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
launcher="$root/andromeda-entry/scripts/andromeda-launch.py"
target=x86_64-pc-windows-gnu
mode=prepare
check_case=proxy
prepared=
reshade=
wine_runtime=
dxvk=
dxvk_root=
workdir=
artifact_parent="$root/target/graphics-coexistence"
reshade_version=6.6.1.2077
reshade_size=5221888
reshade_sha256=318ee0b7ae7028f5100cc08f7acb194a863c4a037dede4bee6656223518a2604

usage() {
  printf '%s\n' \
    "usage: $0 [--prepare-only|--prepare-reshade-only|--run|--run-proxy|--run-control|--run-reshade-only|--check [proxy|control|reshade-only]]" \
    '--reshade ABS_DLL --prepared ABS_EXISTING_RUNROOT --wine ABS_BINARY [--dxvk ABS_DIR] [--workdir ABS_RUNROOT]' >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prepare-only) mode=prepare ;;
    --prepare-reshade-only) mode=prepare-reshade-only ;;
    --run|--run-proxy) mode=run; check_case=proxy ;;
    --run-control) mode=run; check_case=control ;;
    --run-reshade-only) mode=run-reshade-only; check_case=reshade-only ;;
    --check)
      mode=check
      if [[ $# -gt 1 && "$2" != --* ]]; then
        check_case=$2
        shift
      fi
      ;;
    --reshade|--prepared|--wine|--dxvk|--workdir)
      option=$1
      shift
      [[ $# -gt 0 ]] || { printf '%s requires a value\n' "$option" >&2; usage; exit 2; }
      case "$option" in
        --reshade) reshade=$1 ;;
        --prepared) prepared=$1 ;;
        --wine) wine_runtime=$1 ;;
        --dxvk) dxvk=$1 ;;
        --workdir) workdir=$1 ;;
      esac
      ;;
    *) usage; exit 2 ;;
  esac
  shift
done

case "$check_case" in
  proxy|control|reshade-only) ;;
  *) printf 'blocked: case must be proxy or control\n' >&2; exit 2 ;;
esac
for value_name in reshade prepared wine_runtime; do
  [[ -n "${!value_name}" ]] || { printf 'blocked: missing required option for %s\n' "$value_name" >&2; exit 2; }
done
[[ "$reshade" == /* && -f "$reshade" ]] || { printf 'blocked: --reshade must name an absolute regular file\n' >&2; exit 2; }
[[ "$wine_runtime" == /* && -x "$wine_runtime" ]] || { printf 'blocked: --wine must name an absolute executable\n' >&2; exit 2; }
[[ "$prepared" == /* && -d "$prepared" ]] || { printf 'blocked: --prepared must name an existing absolute directory\n' >&2; exit 2; }
case "$prepared" in
  "$root/target/early-launch-loader/parent-integration-final/run."*) ;;
  *) printf 'blocked: --prepared is outside the approved integration fixture root\n' >&2; exit 2 ;;
esac
[[ -f "$launcher" ]] || { printf 'blocked: launcher adapter is missing\n' >&2; exit 2; }
runner_cli_source="$root/andromeda-runner/src/cli.rs"
runner_app_source="$root/andromeda-runner/src/app.rs"
grep -F -- '--standalone       render without loading the neighboring payload' "$runner_cli_source" >/dev/null || {
  printf 'blocked: runner standalone CLI contract is missing\n' >&2
  exit 2
}
grep -F 'FrameworkMode::Standalone => None' "$runner_app_source" >/dev/null || {
  printf 'blocked: runner standalone mode is not payload-free\n' >&2
  exit 2
}

for command in awk cargo cat cp df diff dirname env file find grep mkdir mktemp ps python3 realpath rustup sha256sum stat strings tail timeout x86_64-w64-mingw32-gcc; do
  command -v "$command" >/dev/null || { printf 'blocked: required command is missing: %s\n' "$command" >&2; exit 2; }
done
rustup target list --installed | grep -Fx "$target" >/dev/null || {
  printf 'blocked: required Rust target is not installed; no installation attempted\n' >&2
  exit 2
}

reshade_size_actual=$(stat -c '%s' "$reshade")
reshade_hash_actual=$(sha256sum "$reshade" | awk '{print $1}')
[[ "$reshade_size_actual" == "$reshade_size" && "$reshade_hash_actual" == "$reshade_sha256" ]] || {
  printf 'blocked: ReShade source does not match the approved 6.6.1 artifact\n' >&2
  exit 2
}
file "$reshade" | grep -F 'PE32+' >/dev/null || { printf 'blocked: ReShade source is not AMD64 PE32+\n' >&2; exit 2; }

if [[ -n "$dxvk" ]]; then
  [[ "$dxvk" == /* && -d "$dxvk" ]] || { printf 'blocked: --dxvk must name an absolute directory\n' >&2; exit 2; }
  for dxvk_name in dxgi.dll d3d11.dll; do
    [[ -f "$dxvk/$dxvk_name" ]] || { printf 'blocked: DXVK pair member is missing: %s\n' "$dxvk/$dxvk_name" >&2; exit 2; }
    file "$dxvk/$dxvk_name" | grep -F 'PE32+' >/dev/null || { printf 'blocked: DXVK pair member is not AMD64 PE32+: %s\n' "$dxvk_name" >&2; exit 2; }
  done
  [[ "$(sha256sum "$dxvk/dxgi.dll" | awk '{print $1}')" == f08d9c7e57814b951641da44c35ccc5c143d76c5ace9f36fd5c9de629c47bf32 ]] || {
    printf 'blocked: DXVK dxgi.dll hash is not the approved source pair\n' >&2
    exit 2
  }
  [[ "$(sha256sum "$dxvk/d3d11.dll" | awk '{print $1}')" == 8fcc8aec834723d49bb4befcb197c744fbaee30dd0edd7264e2d3ce53b0fd408 ]] || {
    printf 'blocked: DXVK d3d11.dll hash is not the approved source pair\n' >&2
    exit 2
  }
fi
wine_dll_overrides='dxgi=n,b;d3d11=b'
dxvk_log_level=disabled
if [[ -n "$dxvk" ]]; then
  wine_dll_overrides='dxgi=n,b;d3d11=n,b'
  dxvk_log_level=info
fi

prefix="$prepared/prefix"
[[ -d "$prefix" && -d "$prefix/drive_c/users" ]] || { printf 'blocked: prepared fixture prefix is missing\n' >&2; exit 2; }
shopt -s nullglob
config_candidates=( "$prefix/drive_c/users"/*/AppData/Roaming/Andromeda/andromeda_config.json )
[[ ${#config_candidates[@]} -eq 1 ]] || { printf 'blocked: prepared prefix config is ambiguous\n' >&2; exit 2; }
config_path=${config_candidates[0]}
config_root=${config_path%/andromeda_config.json}
appdata_root=${config_root%/Andromeda}
fixture_user=${appdata_root%/AppData/Roaming}
fixture_user=${fixture_user##*/}
appdata_win=$(printf 'C:\\users\\%s\\AppData\\Roaming' "$fixture_user")
payload_existing="$config_root/loader/dev/andromeda.dll"
plugin_manifest_existing="$config_root/plugins/c.json"
plugin_existing="$config_root/plugins/andromeda_c_plugin.dll"
for required in "$prefix/system.reg" "$prefix/user.reg" "$prefix/userdef.reg" "$prefix/dosdevices" "$payload_existing" "$plugin_manifest_existing" "$plugin_existing"; do
  [[ -e "$required" ]] || { printf 'blocked: prepared owned fixture path is missing: %s\n' "$required" >&2; exit 2; }
done

python3 - "$config_path" "$plugin_manifest_existing" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as stream:
    config = json.load(stream)
if config.get("devBuild") is not True or config.get("checkForUpdates") is not False:
    raise SystemExit("invalid owned fixture config")
for key in ("latestVersion", "plugins", "seenPlugins", "uiShortcut"):
    if key not in config:
        raise SystemExit("incomplete owned fixture config")
if not isinstance(config["plugins"], list) or not isinstance(config["seenPlugins"], list):
    raise SystemExit("invalid owned fixture plugin schema")

with open(sys.argv[2], encoding="utf-8") as stream:
    manifest = json.load(stream)
if manifest.get("id") != "andromeda.example.c" or manifest.get("binary") != "andromeda_c_plugin.dll":
    raise SystemExit("invalid owned C plugin manifest")
PY
plugin_binary=$(python3 - "$plugin_manifest_existing" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    print(json.load(stream)["binary"])
PY
)
if [[ "$mode" == run || "$mode" == run-control || "$mode" == run-reshade-only ]]; then
  [[ -n "${WAYLAND_DISPLAY:-}" && -n "${XDG_RUNTIME_DIR:-}" ]] || {
    printf 'blocked: WAYLAND_DISPLAY and XDG_RUNTIME_DIR are required\n' >&2
    exit 2
  }
  wayland_socket=$WAYLAND_DISPLAY
  if [[ "$wayland_socket" != /* ]]; then
    wayland_socket="$XDG_RUNTIME_DIR/$wayland_socket"
  fi
  [[ -S "$wayland_socket" ]] || { printf 'blocked: selected Wayland socket does not exist\n' >&2; exit 2; }
fi

if [[ -n "$workdir" ]]; then
  [[ "$workdir" == /* && -d "$workdir" ]] || { printf 'blocked: --workdir must be an existing absolute directory\n' >&2; exit 2; }
  case "$workdir" in
    "$artifact_parent/run."*) ;;
    *) printf 'blocked: --workdir is outside the graphics coexistence evidence root\n' >&2; exit 2 ;;
  esac
  work=$workdir
else
  [[ "$mode" == prepare ]] || { printf 'blocked: --workdir is required for run/check/diagnostic preparation; use the existing workdir\n' >&2; exit 2; }
  available_kb=$(df -Pk "$root/target" | awk 'NR == 2 {print $4}')
  [[ "$available_kb" =~ ^[0-9]+$ && "$available_kb" -ge 200000 ]] || {
    printf 'blocked: insufficient target filesystem space for owned fixture preparation\n' >&2
    exit 2
  }
  mkdir -p "$artifact_parent"
  work=$(mktemp -d -p "$artifact_parent" run.XXXXXX)
fi
printf 'graphics coexistence workdir: %s\n' "$work"

snapshot_reshade_only_config() {
  local suffix=$1
  local diagnostic_root="$work/reshade-only/generic fixture path-雪"
  local manifest="$work/reshade-only-config.$suffix.sha256"
  local source
  local snapshot
  : >"$manifest"
  for name in ReShade.ini andromeda-empty.ini; do
    source="$diagnostic_root/$name"
    snapshot="$work/reshade-only-$name.$suffix"
    if [[ -f "$source" ]]; then
      cp -L "$source" "$snapshot"
    else
      printf 'MISSING %s\n' "$source" >"$snapshot"
    fi
    sha256sum "$snapshot" >>"$manifest"
  done
}

verify_dxvk_prefix_scope() {
  local target_root
  local prefix_real
  local system32_real
  local active
  target_root=$(realpath -e "$root/target")
  prefix_real=$(realpath -e "$prefix")
  system32_real=$(realpath -e "$prefix/drive_c/windows/system32")
  case "$prefix_real" in
    "$target_root"/*) ;;
    *) printf 'blocked: DXVK prefix escapes the project target root: %s\n' "$prefix_real" >&2; exit 2 ;;
  esac
  case "$system32_real" in
    "$prefix_real"/*) ;;
    *) printf 'blocked: DXVK system32 escapes the owned prefix: %s\n' "$system32_real" >&2; exit 2 ;;
  esac
  active=$(ps eww -eo pid=,args= | grep -F "$prefix_real" | grep -vE "grep|^[[:space:]]*$$[[:space:]]" || true)
  [[ -z "$active" ]] || {
    printf 'blocked: an active process references the owned DXVK prefix; no DLL copy performed\n%s\n' "$active" >&2
    exit 2
  }
}

verify_installed_dxvk() {
  [[ -n "$dxvk" ]] || return 0
  local system32="$prefix/drive_c/windows/system32"
  for dxvk_name in dxgi.dll d3d11.dll; do
    [[ -f "$system32/$dxvk_name" ]] || { printf 'blocked: installed DXVK member is missing: %s\n' "$system32/$dxvk_name" >&2; exit 2; }
  done
  [[ "$(sha256sum "$system32/dxgi.dll" | awk '{print $1}')" == f08d9c7e57814b951641da44c35ccc5c143d76c5ace9f36fd5c9de629c47bf32 ]] || {
    printf 'blocked: owned prefix dxgi.dll does not match selected DXVK source\n' >&2
    exit 2
  }
  [[ "$(sha256sum "$system32/d3d11.dll" | awk '{print $1}')" == 8fcc8aec834723d49bb4befcb197c744fbaee30dd0edd7264e2d3ce53b0fd408 ]] || {
    printf 'blocked: owned prefix d3d11.dll does not match selected DXVK source\n' >&2
    exit 2
  }
}

install_dxvk() {
  [[ -n "$dxvk" ]] || return 0
  verify_dxvk_prefix_scope
  dxvk_root=$(mktemp -d -p "$artifact_parent" dxvk-XXXXXX)
  local backup_root="$dxvk_root/original-system32"
  local system32="$prefix/drive_c/windows/system32"
  local manifest="$dxvk_root/source-target-manifest.txt"
  mkdir -p "$backup_root"
  : >"$manifest"
  for dxvk_name in dxgi.dll d3d11.dll; do
    local source_file="$dxvk/$dxvk_name"
    local target_file="$system32/$dxvk_name"
    local backup_file="$backup_root/$dxvk_name"
    local temporary="$system32/.andromeda-dxvk-$dxvk_name.$$"
    [[ -f "$target_file" && ! -L "$target_file" ]] || { printf 'blocked: owned prefix original is not a regular DLL: %s\n' "$target_file" >&2; exit 2; }
    cp -a -- "$target_file" "$backup_file"
    printf 'source=%s\ntarget=%s\nbackup=%s\n' "$source_file" "$target_file" "$backup_file" >>"$manifest"
    sha256sum "$source_file" "$backup_file" >>"$manifest"
    cp --preserve=mode,ownership,timestamps -- "$source_file" "$temporary"
    chmod --reference="$target_file" "$temporary"
    mv -f -- "$temporary" "$target_file"
    sha256sum "$target_file" >>"$manifest"
  done
  [[ "$(sha256sum "$dxvk/dxgi.dll" | awk '{print $1}')" == f08d9c7e57814b951641da44c35ccc5c143d76c5ace9f36fd5c9de629c47bf32 ]] || { printf 'blocked: DXVK source changed during installation\n' >&2; exit 1; }
  [[ "$(sha256sum "$dxvk/d3d11.dll" | awk '{print $1}')" == 8fcc8aec834723d49bb4befcb197c744fbaee30dd0edd7264e2d3ce53b0fd408 ]] || { printf 'blocked: DXVK source changed during installation\n' >&2; exit 1; }
  verify_installed_dxvk
  printf 'DXVK installed in owned prefix; manifest=%s\n' "$manifest"
}

if [[ "$mode" != prepare && "$mode" != prepare-reshade-only ]]; then
  verify_installed_dxvk
fi

if [[ "$mode" == prepare-reshade-only ]]; then
  if [[ -n "$dxvk" ]]; then
    verify_dxvk_prefix_scope
    verify_installed_dxvk
  fi
  source_root="$work/proxy/generic fixture path-雪"
  diagnostic_root="$work/reshade-only/generic fixture path-雪"
  [[ -d "$source_root" ]] || { printf 'blocked: approved proxy staging root is missing\n' >&2; exit 2; }
  for source_file in "$source_root/andromeda-runner.exe" "$source_root/dxgi.dll" "$source_root/ReShade.ini" "$source_root/andromeda-empty.ini"; do
    [[ -f "$source_file" ]] || { printf 'blocked: approved proxy staging file is missing: %s\n' "$source_file" >&2; exit 2; }
  done
  [[ "$(stat -c '%s' "$source_root/dxgi.dll")" == "$reshade_size" ]] || { printf 'blocked: approved staged proxy size mismatch\n' >&2; exit 2; }
  [[ "$(sha256sum "$source_root/dxgi.dll" | awk '{print $1}')" == "$reshade_sha256" ]] || { printf 'blocked: approved staged proxy hash mismatch\n' >&2; exit 2; }
  [[ ! -e "$diagnostic_root" ]] || { printf 'blocked: refusing to overwrite existing ReShade-only staging\n' >&2; exit 2; }
  mkdir -p "$diagnostic_root" "$diagnostic_root/Shaders" "$diagnostic_root/Textures" "$diagnostic_root/Addons" "$diagnostic_root/Screenshots"
  cp -L "$source_root/andromeda-runner.exe" "$diagnostic_root/andromeda-runner.exe"
  cp -L "$source_root/dxgi.dll" "$diagnostic_root/dxgi.dll"
  cat >"$diagnostic_root/ReShade.ini" <<'INI'
[GENERAL]
PreprocessorDefinitions=
EffectSearchPaths=.\Shaders
TextureSearchPaths=.\Textures
PerformanceMode=1
NoEffectCache=1
PresetPath=.\andromeda-empty.ini

[ADDON]
AddonPath=.\Addons

[SCREENSHOT]
SavePath=.\Screenshots
INI
  cp -L "$source_root/andromeda-empty.ini" "$diagnostic_root/andromeda-empty.ini"
  [[ ! -e "$diagnostic_root/andromeda.dll" && ! -e "$diagnostic_root/andromeda_entry.dll" && ! -e "$diagnostic_root/andromeda-loader.exe" ]] || {
    printf 'blocked: ReShade-only staging contains an Andromeda loader/payload artifact\n' >&2
    exit 1
  }
  sha256sum "$diagnostic_root/andromeda-runner.exe" "$diagnostic_root/dxgi.dll" >"$work/reshade-only-artifacts.before.sha256"
  snapshot_reshade_only_config before
  {
    printf 'source-root=%s\ndiagnostic-root=%s\nrunner=%s\nreshade=%s\nini=%s\nini-source=owned frozen minimal fixture template; prior proxy INI preserved\nstandalone-cli-source=%s\nstandalone-source=%s\n' \
      "$source_root" "$diagnostic_root" "$diagnostic_root/andromeda-runner.exe" "$diagnostic_root/dxgi.dll" "$diagnostic_root/ReShade.ini" "$runner_cli_source" "$runner_app_source"
    printf 'prefix=%s\nwayland-env=validated only for runtime; no Wine process in preparation\n' "$prefix"
    printf 'expected=direct standalone runner status 0; exact backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true; no Andromeda signals\n'
  } >"$work/reshade-only-prepared.txt"
  if [[ -n "$dxvk" ]]; then
    printf 'prepared command (ReShade-only): %s --run-reshade-only --workdir %q --prepared %q --reshade %q --wine %q --dxvk %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime" "$dxvk"
  else
    printf 'prepared command (ReShade-only): %s --run-reshade-only --workdir %q --prepared %q --reshade %q --wine %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime"
  fi
  printf 'graphics coexistence: ReShade-only diagnostic PREPARED (no Wine, DLL, runner, or provider execution)\n'
  exit 0
fi

if [[ "$mode" == prepare ]]; then
  install_dxvk
  cargo_target="$root/target/early-launch-loader/integration-cargo"
  build_log() { printf '%s/build-%s.log' "$work" "$1"; }
  build_cargo() {
    local label=$1
    shift
    if ! env TMPDIR="$root/target/early-launch-loader/integration-tmp" \
      CARGO_TARGET_DIR="$cargo_target" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
      cargo build --locked --target "$target" "$@" >"$(build_log "$label")" 2>&1; then
      tail -100 "$(build_log "$label")" >&2
      exit 1
    fi
  }
  mkdir -p "$root/target/early-launch-loader/integration-tmp" "$cargo_target"
  build_cargo entry -p andromeda-entry --no-default-features --features loader
  build_cargo payload -p andromeda-lib --no-default-features
  build_cargo runner -p andromeda-runner

  plugin_binary=$(python3 - "$root/examples/plugins/c/plugin.json" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    print(json.load(stream)["binary"])
PY
  )
  plugin_source="$root/examples/plugins/c/plugin.c"
  plugin_manifest="$root/examples/plugins/c/plugin.json"
  plugin_build="$work/$plugin_binary"
  x86_64-w64-mingw32-gcc -std=c11 -shared -O2 -Wall -Wextra -Werror \
    -I"$root/andromeda-abi/include" -o "$plugin_build" "$plugin_source" >"$work/build-c-plugin.log" 2>&1

  entry_source="$cargo_target/$target/debug/andromeda_entry.dll"
  loader_source="$cargo_target/$target/debug/andromeda-loader.exe"
  payload_source="$cargo_target/$target/debug/andromeda.dll"
  runner_source="$cargo_target/$target/debug/andromeda-runner.exe"
  for artifact in "$entry_source" "$loader_source" "$payload_source" "$runner_source" "$plugin_build"; do
    [[ -s "$artifact" ]] || { printf 'blocked: compiled artifact is missing: %s\n' "$artifact" >&2; exit 1; }
  done
  file "$entry_source" "$loader_source" "$payload_source" "$runner_source" "$plugin_build" | grep -F 'PE32+' >/dev/null || {
    printf 'blocked: compiled fixture artifact is not AMD64 PE32+\n' >&2
    exit 1
  }
  strings -a "$loader_source" | grep -F -- '--unix-paths' >/dev/null || {
    printf 'blocked: compiled loader does not advertise --unix-paths\n' >&2
    exit 1
  }

  backup="$work/prefix-backup"
  mkdir -p "$backup"
  for old in "$config_path" "$payload_existing" "$plugin_manifest_existing" "$plugin_existing" \
    "$config_root/logs/Andromeda.log" "$config_root/logs/Andromeda.Entry.log"; do
    if [[ -f "$old" ]]; then
      relative=${old#"$prefix/"}
      mkdir -p "$backup/$(dirname "$relative")"
      cp -L "$old" "$backup/$relative"
    fi
  done

  app_root="$work/proxy/generic fixture path-雪"
  control_root="$work/control/generic fixture path-雪"
  stage_case() {
    local case_root=$1
    local with_proxy=$2
    mkdir -p "$case_root" "$case_root/Shaders" "$case_root/Textures" "$case_root/Addons" "$case_root/Screenshots"
    cp -L "$entry_source" "$case_root/andromeda_entry.dll"
    cp -L "$loader_source" "$case_root/andromeda-loader.exe"
    cp -L "$payload_source" "$case_root/andromeda.dll"
    cp -L "$runner_source" "$case_root/andromeda-runner.exe"
    cp -L "$plugin_build" "$case_root/$plugin_binary"
    : >"$case_root/andromeda-empty.ini"
    cat >"$case_root/ReShade.ini" <<'INI'
[GENERAL]
PreprocessorDefinitions=
EffectSearchPaths=.\Shaders
TextureSearchPaths=.\Textures
PerformanceMode=1
NoEffectCache=1
PresetPath=.\andromeda-empty.ini

[ADDON]
AddonPath=.\Addons

[SCREENSHOT]
SavePath=.\Screenshots
INI
    if [[ "$with_proxy" == 1 ]]; then
      cp -L "$reshade" "$case_root/dxgi.dll"
    fi
    if [[ -n "$dxvk" ]]; then
      mkdir -p "$case_root/DXVK-logs"
    fi
  }
  stage_case "$app_root" 1
  stage_case "$control_root" 0
  [[ ! -e "$control_root/dxgi.dll" ]] || { printf 'blocked: no-proxy control unexpectedly contains dxgi.dll\n' >&2; exit 1; }

  diagnostic_root="$work/reshade-only/generic fixture path-雪"
  mkdir -p "$diagnostic_root" "$diagnostic_root/Shaders" "$diagnostic_root/Textures" "$diagnostic_root/Addons" "$diagnostic_root/Screenshots"
  cp -L "$app_root/andromeda-runner.exe" "$diagnostic_root/andromeda-runner.exe"
  cp -L "$app_root/dxgi.dll" "$diagnostic_root/dxgi.dll"
  cat >"$diagnostic_root/ReShade.ini" <<'INI'
[GENERAL]
PreprocessorDefinitions=
EffectSearchPaths=.\Shaders
TextureSearchPaths=.\Textures
PerformanceMode=1
NoEffectCache=1
PresetPath=.\andromeda-empty.ini

[ADDON]
AddonPath=.\Addons

[SCREENSHOT]
SavePath=.\Screenshots
INI
  : >"$diagnostic_root/andromeda-empty.ini"
  if [[ -n "$dxvk" ]]; then
    mkdir -p "$diagnostic_root/DXVK-logs"
  fi
  [[ ! -e "$diagnostic_root/andromeda.dll" && ! -e "$diagnostic_root/andromeda_entry.dll" && ! -e "$diagnostic_root/andromeda-loader.exe" ]] || {
    printf 'blocked: ReShade-only staging contains an Andromeda loader/payload artifact\n' >&2
    exit 1
  }
  sha256sum "$diagnostic_root/andromeda-runner.exe" "$diagnostic_root/dxgi.dll" >"$work/reshade-only-artifacts.before.sha256"
  snapshot_reshade_only_config before
  {
    printf 'source-root=%s\ndiagnostic-root=%s\nrunner=%s\nreshade=%s\nini=%s\nini-source=owned frozen minimal fixture template\nstandalone-cli-source=%s\nstandalone-source=%s\n' \
      "$app_root" "$diagnostic_root" "$diagnostic_root/andromeda-runner.exe" "$diagnostic_root/dxgi.dll" "$diagnostic_root/ReShade.ini" "$runner_cli_source" "$runner_app_source"
    printf 'prefix=%s\nexpected=direct standalone runner status 0; exact backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true; no Andromeda signals\n' "$prefix"
  } >"$work/reshade-only-prepared.txt"

  mkdir -p "$config_root/loader/dev" "$config_root/plugins" "$config_root/logs"
  cp -L "$payload_source" "$payload_existing"
  cp -L "$plugin_manifest" "$plugin_manifest_existing"
  cp -L "$plugin_build" "$plugin_existing"
  : >"$config_root/logs/Andromeda.log"
  : >"$config_root/logs/Andromeda.Entry.log"

  source_hashes="$work/source-artifacts.sha256"
  : >"$source_hashes"
  sha256sum "$reshade" "$entry_source" "$loader_source" "$payload_source" "$runner_source" "$plugin_source" "$plugin_manifest" "$plugin_build" >>"$source_hashes"
  sha256sum "$config_path" >"$work/prefix-config.before.sha256"
  staged_hashes="$work/staged-artifacts.sha256"
  : >"$staged_hashes"
  sha256sum "$app_root/dxgi.dll" "$app_root/andromeda_entry.dll" "$app_root/andromeda-loader.exe" "$app_root/andromeda.dll" "$app_root/andromeda-runner.exe" "$app_root/$plugin_binary" \
    "$control_root/andromeda_entry.dll" "$control_root/andromeda-loader.exe" "$control_root/andromeda.dll" "$control_root/andromeda-runner.exe" "$control_root/$plugin_binary" >>"$staged_hashes"
  printf '%s %s\n' "$reshade_size" "$reshade_sha256" >"$work/reshade-approved.txt"
  {
    printf 'prepared=%s\nprefix=%s\nfixture-user=%s\nappdata=%s\nentry-source=%s\nloader-source=%s\npayload-source=%s\nrunner-source=%s\nplugin-source=%s\nreshade-source=%s\nreshade-version=%s\nreshade-size=%s\nreshade-sha256=%s\ndxvk-source=%s\ndxvk-install-root=%s\nwine-dll-overrides=%s\ncargo-target=%s\n' \
      "$prepared" "$prefix" "$fixture_user" "$appdata_win" "$entry_source" "$loader_source" "$payload_source" "$runner_source" "$plugin_source" "$reshade" "$reshade_version" "$reshade_size" "$reshade_sha256" "${dxvk:-not-selected}" "${dxvk_root:-not-installed}" "$wine_dll_overrides" "$cargo_target"
    printf 'proxy-root=%s\ncontrol-root=%s\n' "$app_root" "$control_root"
    printf 'config=%s\npayload-installed=%s\nplugin-installed=%s\nplugin-manifest-installed=%s\n' "$config_path" "$payload_existing" "$plugin_existing" "$plugin_manifest_existing"
    printf 'environment=DISPLAY unset; WINEDLLOVERRIDES=%s; DXVK_LOG_LEVEL=%s; DXVK_LOG_PATH=DXVK-logs relative to case cwd; UMU/Proton not used\n' "$wine_dll_overrides" "$dxvk_log_level"
    printf 'evidence-patterns=ReShade 6.6.1.2077 loaded from dxgi.dll; D3D11CreateDeviceAndSwapChain redirect; DX11 capture armed: 5; Swapchain created; C plugin frame 1 completed; backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true\n'
  } >"$work/prepared.txt"
  if [[ -n "$dxvk" ]]; then
    printf 'prepared command (positive): %s --run --workdir %q --prepared %q --reshade %q --wine %q --dxvk %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime" "$dxvk"
    printf 'prepared command (control): %s --run-control --workdir %q --prepared %q --reshade %q --wine %q --dxvk %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime" "$dxvk"
  else
    printf 'prepared command (positive): %s --run --workdir %q --prepared %q --reshade %q --wine %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime"
    printf 'prepared command (control): %s --run-control --workdir %q --prepared %q --reshade %q --wine %q\n' "$0" "$work" "$prepared" "$reshade" "$wine_runtime"
  fi
  printf 'graphics coexistence: PREPARED (no Wine, DLL, runner, or provider execution)\n'
  exit 0
fi

[[ -d "$work/proxy/generic fixture path-雪" && -d "$work/control/generic fixture path-雪" ]] || {
  printf 'blocked: prepared graphics fixture directories are missing\n' >&2
  exit 2
}
case_root="$work/$check_case/generic fixture path-雪"
run_log="$case_root/launcher.stdout.log"

assert_pattern() {
  local label=$1
  local pattern=$2
  local source=$3
  grep -E "$pattern" "$source" >/dev/null || {
    printf 'graphics coexistence: FAIL missing %s (source=%s)\n' "$label" "$source" >&2
    return 1
  }
}

assert_reshade_source_unchanged() {
  [[ "$(stat -c '%s' "$reshade")" == "$reshade_size" ]] || { printf 'source proxy size changed\n' >&2; return 1; }
  [[ "$(sha256sum "$reshade" | awk '{print $1}')" == "$reshade_sha256" ]] || { printf 'source proxy changed\n' >&2; return 1; }
}

windows_display_path() {
  local path=$1
  local relative=${path#/}
  relative=${relative//\//\\}
  printf 'Z:\\%s' "$relative"
}

windows_forward_path() {
  local path=$1
  printf 'Z:/%s' "${path#/}"
}

assert_addon_scope() {
  local source=$1
  local expected_root=$2
  local addons_posix="$expected_root/Addons"
  local addons_windows
  local addons_forward
  local case_windows
  local case_forward
  local line
  addons_windows=$(windows_display_path "$addons_posix")
  addons_forward=$(windows_forward_path "$addons_posix")
  case_windows=$(windows_display_path "$expected_root")
  case_forward=$(windows_forward_path "$expected_root")
  while IFS= read -r line; do
    [[ -z "$line" ]] && continue
    if [[ "$line" == *"$addons_posix"* || "$line" == *"$addons_windows"* || "$line" == *"$addons_forward"* || \
      "$line" == *"$case_windows\\.\\Addons"* || "$line" == *"$case_forward/./Addons"* || \
      "$line" == *GenericDepth* || "$line" == *EffectRuntimeSync* ]]; then
      continue
    fi
    printf 'graphics coexistence: addon load/search escaped the owned fixture: %s\n' "$line" >&2
    return 1
  done < <(grep -Ei 'Searching for add[- ]?ons?|Loading add[- ]?ons?|Loaded add[- ]?ons?|load(ing|ed)? add[- ]?ons?' "$source" || true)
}

assert_reshade_runtime() {
  local source=$1
  local expected_root=$2
  local proxy_posix="$expected_root/dxgi.dll"
  local runner_posix="$expected_root/andromeda-runner.exe"
  local proxy_windows
  local proxy_forward
  local runner_windows
  local runner_forward
  local startup_line
  proxy_windows=$(windows_display_path "$proxy_posix")
  proxy_forward=$(windows_forward_path "$proxy_posix")
  runner_windows=$(windows_display_path "$runner_posix")
  runner_forward=$(windows_forward_path "$runner_posix")
  startup_line=$(grep -F "Initializing crosire's ReShade version '$reshade_version'" "$source" || true)
  [[ -n "$startup_line" ]] || {
    printf 'graphics coexistence: missing ReShade startup version evidence\n' >&2
    return 1
  }
  if [[ "$startup_line" != *"$proxy_windows"* && "$startup_line" != *"$proxy_forward"* ]]; then
    printf 'graphics coexistence: ReShade startup did not name the staged proxy path\n' >&2
    return 1
  fi
  if [[ "$startup_line" != *"$runner_windows"* && "$startup_line" != *"$runner_forward"* ]]; then
    printf 'graphics coexistence: ReShade startup did not name the staged runner path\n' >&2
    return 1
  fi
  assert_pattern 'ReShade runtime reconstruction' 'Recreated runtime environment on runtime' "$source" || return 1
  assert_pattern 'ReShade runtime constructor' 'Running on ' "$source" || return 1
  if grep -Eq 'D3D11CreateDeviceAndSwapChain failed|D3D11 device initialization failed' "$source"; then
    printf 'graphics coexistence: ReShade D3D11 initialization reported failure\n' >&2
    return 1
  fi
  assert_addon_scope "$source" "$expected_root" || return 1
}

assert_dxvk_runtime() {
  [[ -n "$dxvk" ]] || return 0
  local source=$1
  local expected_root=$2
  grep -E 'DXVK: v[0-9]+([.][0-9]+)?' "$source" >/dev/null || {
    printf 'graphics coexistence: captured stdout lacks an actual DXVK version line\n' >&2
    return 1
  }
  grep -F 'D3D11InternalCreateDevice: Using feature level' "$source" >/dev/null || {
    printf 'graphics coexistence: captured stdout lacks DXVK D3D11 device-create/init evidence\n' >&2
    return 1
  }
}

assert_proxy() {
  local source="$1"
  local status_file="$case_root/exit-status.txt"
  [[ -f "$status_file" ]] || { printf 'missing exit status\n' >&2; return 1; }
  [[ "$(cat "$status_file")" == 0 ]] || { printf 'runner exit status is not zero\n' >&2; return 1; }
  [[ -f "$case_root/dxgi.dll" ]] || { printf 'staged proxy is missing\n' >&2; return 1; }
  [[ "$(stat -c '%s' "$case_root/dxgi.dll")" == "$reshade_size" ]] || { printf 'staged proxy size mismatch\n' >&2; return 1; }
  [[ "$(sha256sum "$case_root/dxgi.dll" | awk '{print $1}')" == "$reshade_sha256" ]] || { printf 'staged proxy hash mismatch\n' >&2; return 1; }
  assert_reshade_source_unchanged
  assert_reshade_runtime "$source" "$case_root"
  assert_dxvk_runtime "$source" "$case_root"
  assert_pattern 'Andromeda five-hook arming' 'DX11 capture armed: 5 export hooks enabled' "$source"
  assert_pattern 'Andromeda swapchain interception' '\[HOOK\] Swapchain created:' "$source"
  assert_pattern 'C plugin frame callback' 'C plugin frame 1 completed' "$source"
  assert_pattern 'exact runner summary' 'backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true' "$source"
}

assert_control() {
  local source="$1"
  local status_file="$case_root/exit-status.txt"
  [[ -f "$status_file" && "$(cat "$status_file")" == 0 ]] || { printf 'control runner exit status is not zero\n' >&2; return 1; }
  [[ ! -e "$case_root/dxgi.dll" ]] || { printf 'control unexpectedly contains dxgi.dll\n' >&2; return 1; }
  assert_reshade_source_unchanged
  assert_pattern 'ordinary Andromeda five-hook arming' 'DX11 capture armed: 5 export hooks enabled' "$source"
  assert_pattern 'ordinary Andromeda swapchain interception' '\[HOOK\] Swapchain created:' "$source"
  assert_pattern 'ordinary runner summary' 'backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true' "$source"
  assert_pattern 'ordinary C plugin frame callback' 'C plugin frame 1 completed' "$source"
  assert_dxvk_runtime "$source" "$case_root"
  if assert_reshade_runtime "$source" "$case_root"; then
    printf 'graphics coexistence: no-proxy control unexpectedly passed ReShade runtime evidence\n' >&2
    return 1
  fi
}

assert_reshade_only_artifacts_unchanged() {
  local case_root_check="$work/reshade-only/generic fixture path-雪"
  local after="$work/reshade-only-artifacts.after.sha256"
  [[ -f "$work/reshade-only-artifacts.before.sha256" ]] || { printf 'ReShade-only artifact baseline is missing\n' >&2; return 1; }
  [[ ! -e "$case_root_check/andromeda.dll" && ! -e "$case_root_check/andromeda_entry.dll" && ! -e "$case_root_check/andromeda-loader.exe" ]] || {
    printf 'ReShade-only diagnostic staging contains an Andromeda loader/payload artifact\n' >&2
    return 1
  }
  sha256sum "$case_root_check/andromeda-runner.exe" "$case_root_check/dxgi.dll" >"$after"
  diff -u "$work/reshade-only-artifacts.before.sha256" "$after" >/dev/null || {
    printf 'ReShade-only diagnostic artifact changed during run\n' >&2
    return 1
  }
}

assert_reshade_only_config_snapshots() {
  for suffix in before after; do
    for name in ReShade.ini andromeda-empty.ini; do
      [[ -f "$work/reshade-only-$name.$suffix" ]] || {
        printf 'ReShade-only %s config snapshot is missing: %s\n' "$suffix" "$name" >&2
        return 1
      }
    done
    [[ -f "$work/reshade-only-config.$suffix.sha256" ]] || {
      printf 'ReShade-only %s config hash manifest is missing\n' "$suffix" >&2
      return 1
    }
  done
}

assert_reshade_only() {
  local source="$1"
  local status_file="$case_root/exit-status.txt"
  [[ -f "$status_file" && "$(cat "$status_file")" == 0 ]] || { printf 'ReShade-only runner exit status is not zero\n' >&2; return 1; }
  assert_reshade_only_artifacts_unchanged
  assert_reshade_only_config_snapshots
  assert_prefix_config_unchanged
  assert_reshade_source_unchanged
  assert_dxvk_runtime "$source" "$case_root"
  assert_pattern 'exact standalone runner summary' 'backend=D3d11 frames=120 framework_loaded=false cleanup=true returned=true' "$source"
  if grep -Eiq '\[Andromeda\]|andromeda\.dll|andromeda_entry\.dll|DX11 capture armed|C plugin frame|Hooked DX11 functions successfully|\[HOOK\] Swapchain created:' "$source"; then
    printf 'ReShade-only diagnostic: unexpected Andromeda load/dispatch signal\n' >&2
    return 1
  fi
  if assert_reshade_runtime "$source" "$case_root"; then
    printf 'ReShade-only diagnostic OBSERVATION PASS (ReShade runtime evidence collected; coexistence is not claimed)\n'
    return 0
  fi
  if grep -Eiq 'failed.*(texture|render target)|(texture|render target).*failed|D3D11CreateDeviceAndSwapChain failed' "$source"; then
    printf 'ReShade-only diagnostic FAIL: explicit texture/runtime resource failure (coexistence is not claimed)\n' >&2
  else
    printf 'ReShade-only diagnostic FAIL: ReShade runtime proof missing or unclassified (coexistence is not claimed)\n' >&2
  fi
  return 1
}

assert_staged_artifacts_unchanged() {
  local after="$work/staged-artifacts.after.sha256"
  local app_root_check="$work/proxy/generic fixture path-雪"
  local control_root_check="$work/control/generic fixture path-雪"
  [[ -f "$work/staged-artifacts.sha256" ]] || { printf 'staged artifact baseline is missing\n' >&2; return 1; }
  sha256sum "$app_root_check/dxgi.dll" "$app_root_check/andromeda_entry.dll" "$app_root_check/andromeda-loader.exe" "$app_root_check/andromeda.dll" "$app_root_check/andromeda-runner.exe" "$app_root_check/$plugin_binary" \
    "$control_root_check/andromeda_entry.dll" "$control_root_check/andromeda-loader.exe" "$control_root_check/andromeda.dll" "$control_root_check/andromeda-runner.exe" "$control_root_check/$plugin_binary" >"$after"
  diff -u "$work/staged-artifacts.sha256" "$after" >/dev/null || {
    printf 'staged fixture artifact changed during run\n' >&2
    return 1
  }
}

assert_prefix_config_unchanged() {
  [[ -f "$work/prefix-config.before.sha256" ]] || { printf 'prefix config baseline is missing\n' >&2; return 1; }
  sha256sum "$config_path" >"$work/prefix-config.after.sha256"
  diff -u "$work/prefix-config.before.sha256" "$work/prefix-config.after.sha256" >/dev/null || {
    printf 'owned fixture config changed during run\n' >&2
    return 1
  }
}

if [[ "$mode" == check ]]; then
  [[ -f "$run_log" ]] || { printf 'blocked: case log is missing: %s\n' "$run_log" >&2; exit 2; }
  assert_staged_artifacts_unchanged
  assert_prefix_config_unchanged
  if [[ "$check_case" == proxy ]]; then
    assert_proxy "$run_log"
  elif [[ "$check_case" == control ]]; then
    assert_control "$run_log"
  else
    assert_reshade_only "$run_log"
  fi
  printf 'graphics coexistence: %s evidence PASS (artifacts=%s)\n' "$check_case" "$work"
  exit 0
fi

run_case() {
  local selected_case=$1
  local selected_root="$work/$selected_case/generic fixture path-雪"
  local selected_log="$selected_root/launcher.stdout.log"
  local status
  local -a wine_env
  [[ -e "$selected_root/andromeda-runner.exe" && -e "$selected_root/andromeda-loader.exe" && -e "$selected_root/andromeda_entry.dll" ]] || {
    printf 'blocked: staged runner inputs are missing for %s\n' "$selected_case" >&2
    exit 2
  }
  wine_env=(env -u DISPLAY
    "WINEPREFIX=$prefix"
    'WINEARCH=win64'
    "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
    "WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
    'WINEDEBUG=-all'
    "WINEDLLOVERRIDES=$wine_dll_overrides"
    "APPDATA=$appdata_win")
  if [[ -n "$dxvk" ]]; then
    wine_env+=(DXVK_LOG_LEVEL=info DXVK_LOG_PATH=DXVK-logs)
  fi
  : >"$config_root/logs/Andromeda.log"
  : >"$config_root/logs/Andromeda.Entry.log"
  : >"$selected_root/ReShade.log"
  : >"$selected_log"
  set +e
  "${wine_env[@]}" timeout --foreground 120s python3 "$launcher" \
    --backend wine --runtime "$wine_runtime" --prefix "$prefix" \
    --loader "$selected_root/andromeda-loader.exe" --bootstrap "$selected_root/andromeda_entry.dll" \
    --cwd "$selected_root" --timeout-ms 30000 -- "$selected_root/andromeda-runner.exe" \
    --standalone --frames 120 --fixed-dt 0.0166666667 --width 640 --height 480 >"$selected_log" 2>&1
  status=$?
  set -e
  printf '%s\n' "$status" >"$selected_root/exit-status.txt"
  {
    printf '\n[fixture] launcher-exit-status=%s\n' "$status"
    printf '[fixture] Andromeda.Entry.log\n'
    cat "$config_root/logs/Andromeda.Entry.log" 2>/dev/null || true
    printf '[fixture] Andromeda.log\n'
    cat "$config_root/logs/Andromeda.log" 2>/dev/null || true
    printf '[fixture] ReShade.log\n'
    cat "$selected_root/ReShade.log" 2>/dev/null || true
  } >>"$selected_log"
  assert_staged_artifacts_unchanged
  assert_prefix_config_unchanged
  if [[ "$selected_case" == proxy ]]; then
    assert_proxy "$selected_log"
  else
    assert_control "$selected_log"
  fi
  printf 'graphics coexistence: %s PASS (artifacts=%s)\n' "$selected_case" "$work"
}

run_reshade_only() {
  local selected_root="$work/reshade-only/generic fixture path-雪"
  local selected_log="$selected_root/launcher.stdout.log"
  local status
  local -a wine_env
  [[ -e "$selected_root/andromeda-runner.exe" && -e "$selected_root/dxgi.dll" && -e "$selected_root/ReShade.ini" ]] || {
    printf 'blocked: ReShade-only staging is incomplete\n' >&2
    exit 2
  }
  [[ ! -e "$selected_root/andromeda.dll" && ! -e "$selected_root/andromeda_entry.dll" && ! -e "$selected_root/andromeda-loader.exe" ]] || {
    printf 'blocked: ReShade-only staging contains an Andromeda loader/payload artifact\n' >&2
    exit 2
  }
  wine_env=(env -u DISPLAY
    "WINEPREFIX=$prefix"
    'WINEARCH=win64'
    "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
    "WAYLAND_DISPLAY=$WAYLAND_DISPLAY"
    'WINEDEBUG=+d3d11'
    "WINEDLLOVERRIDES=$wine_dll_overrides"
    "APPDATA=$appdata_win")
  if [[ -n "$dxvk" ]]; then
    wine_env+=(DXVK_LOG_LEVEL=info DXVK_LOG_PATH=DXVK-logs)
  fi
  : >"$selected_root/ReShade.log"
  : >"$selected_log"
  set +e
  (
    cd "$selected_root"
    "${wine_env[@]}" timeout --foreground 30s "$wine_runtime" "$selected_root/andromeda-runner.exe" \
      --standalone --frames 120 --fixed-dt 0.0166666667 --width 640 --height 480
  ) >"$selected_log" 2>&1
  status=$?
  set -e
  printf '%s\n' "$status" >"$selected_root/exit-status.txt"
  {
    printf '\n[fixture] direct-standalone-exit-status=%s\n' "$status"
    printf '[fixture] ReShade.log\n'
    cat "$selected_root/ReShade.log" 2>/dev/null || true
  } >>"$selected_log"
  snapshot_reshade_only_config after
  assert_reshade_only "$selected_log"
}

if [[ "$mode" == run-reshade-only ]]; then
  run_reshade_only
else
  run_case "$check_case"
fi
