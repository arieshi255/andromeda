#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
launcher="$root/andromeda-entry/scripts/andromeda-launch.py"
target=x86_64-pc-windows-gnu
bundle=
backend=all
wine_runtime=
proton_runtime=
umu_runtime=
umu_data=
umu_proton=
steam_client_assets=
reuse_run=
artifact_parent=${LAUNCHER_HANDOFF_WORKDIR:-$root/target/launcher-handoff/integration}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prepared)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--prepared requires an absolute fixture bundle' >&2; exit 2; }
      bundle=$1
      ;;
    --backend)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--backend requires wine, proton, umu, or all' >&2; exit 2; }
      backend=$1
      ;;
    --wine)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--wine requires an absolute executable' >&2; exit 2; }
      wine_runtime=$1
      ;;
    --proton)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--proton requires an absolute Proton script' >&2; exit 2; }
      proton_runtime=$1
      ;;
    --umu)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--umu requires an absolute umu-run executable' >&2; exit 2; }
      umu_runtime=$1
      ;;
    --umu-data)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--umu-data requires an absolute UMU data root' >&2; exit 2; }
      umu_data=$1
      ;;
    --umu-proton)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--umu-proton requires an absolute Proton directory' >&2; exit 2; }
      umu_proton=$1
      ;;
    --steam-client-assets)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--steam-client-assets requires an absolute legacycompat directory' >&2; exit 2; }
      steam_client_assets=$1
      ;;
    --reuse-run)
      shift
      [[ $# -gt 0 ]] || { printf '%s\n' '--reuse-run requires an absolute owned integration run' >&2; exit 2; }
      reuse_run=$1
      ;;
    --run) ;;
    *)
      printf 'usage: %s --prepared ABS_BUNDLE --backend wine|proton|umu|all [explicit runtime options] [--reuse-run ABS_RUN] [--run]\n' "$0" >&2
      exit 2
      ;;
  esac
  shift
done

case "$backend" in
  wine|proton|umu|all) ;;
  *) printf 'blocked: unsupported backend selection: %s\n' "$backend" >&2; exit 2 ;;
esac

if [[ "$backend" == umu || "$backend" == all ]] && [[ -z "$reuse_run" ]]; then
  printf 'blocked: UMU runinprefix requires --reuse-run with an initialized owned Proton prefix; no setup attempted\n' >&2
  exit 2
fi

[[ -n "$bundle" && "$bundle" == /* && -d "$bundle" ]] || {
  printf 'blocked: --prepared must name an existing absolute fixture bundle\n' >&2
  exit 2
}
case "$bundle" in
  "$root/target/early-launch-loader/parent-negative-final/run."*) ;;
  *)
    printf 'blocked: prepared bundle is outside the approved parent-negative-final fixture root\n' >&2
    exit 2
    ;;
esac

if [[ "$backend" == wine || "$backend" == all ]]; then
  [[ "$wine_runtime" == /* && -f "$wine_runtime" && -x "$wine_runtime" ]] || { printf 'blocked: --wine is required and must be executable\n' >&2; exit 2; }
fi
if [[ "$backend" == proton || "$backend" == all ]]; then
  [[ "$proton_runtime" == /* && -f "$proton_runtime" && -x "$proton_runtime" ]] || { printf 'blocked: --proton is required and must be executable\n' >&2; exit 2; }
  [[ "$steam_client_assets" == /* && -d "$steam_client_assets" ]] || { printf 'blocked: --steam-client-assets is required for Proton\n' >&2; exit 2; }
  for asset in Steam.dll steamclient.dll steamclient64.dll GameOverlayRenderer64.dll iscriptevaluator.exe SteamService.exe; do
    [[ -f "$steam_client_assets/$asset" ]] || { printf 'blocked: required public legacycompat asset is missing: %s\n' "$steam_client_assets/$asset" >&2; exit 2; }
  done
fi
if [[ "$backend" == umu || "$backend" == all ]]; then
  [[ "$umu_runtime" == /* && -f "$umu_runtime" && -x "$umu_runtime" ]] || { printf 'blocked: --umu is required and must be executable\n' >&2; exit 2; }
  [[ "$umu_data" == /* && -d "$umu_data" ]] || { printf 'blocked: --umu-data is required for UMU\n' >&2; exit 2; }
  [[ "$umu_proton" == /* && -d "$umu_proton" ]] || { printf 'blocked: --umu-proton is required for UMU\n' >&2; exit 2; }
fi
if [[ -n "$reuse_run" ]]; then
  [[ "$reuse_run" == /* && -d "$reuse_run" ]] || { printf 'blocked: --reuse-run must name an existing absolute run\n' >&2; exit 2; }
  case "$reuse_run" in
    "$root/target/launcher-handoff/integration/run."*) ;;
    *) printf 'blocked: --reuse-run is outside the approved integration run root\n' >&2; exit 2 ;;
  esac
fi

for command in awk cargo cat cmp cp date diff dirname find grep mkdir mktemp python3 rm sha256sum stat timeout tr; do
  command -v "$command" >/dev/null
done
[[ -f "$launcher" ]] || { printf 'blocked: launcher implementation is missing\n' >&2; exit 2; }
rustup target list --installed | grep -Fx "$target" >/dev/null || {
  printf 'blocked: required Rust target is not installed; no rustup installation attempted\n' >&2
  exit 2
}

work_parent=$artifact_parent
mkdir -p "$work_parent"
work=$(mktemp -d -p "$work_parent" run.XXXXXX)
printf 'launcher handoff artifacts: %s\n' "$work"

shopt -s nullglob
config_candidates=( "$bundle/positive/prefix/drive_c/users"/*/AppData/Roaming/Andromeda/andromeda_config.json )
[[ ${#config_candidates[@]} -eq 1 ]] || {
  printf 'blocked: prepared bundle does not contain exactly one fixture Andromeda config\n' >&2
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
  printf 'blocked: prepared bundle config is not the approved fixture config\n' >&2
  exit 2
fi

positive_prefix="$bundle/positive/prefix"
config_root=${config_path%/andromeda_config.json}
payload="$config_root/loader/dev/andromeda.dll"
required_bundle_files=(
  "$bundle/andromeda-loader.exe"
  "$bundle/andromeda_entry.dll"
  "$bundle/bootstrap_skip_initialization.dll"
  "$bundle/child fixture.exe"
  "$bundle/positive/andromeda_entry.dll"
  "$positive_prefix/system.reg"
  "$positive_prefix/user.reg"
  "$positive_prefix/userdef.reg"
  "$positive_prefix/dosdevices/c:"
  "$positive_prefix/dosdevices/z:"
  "$positive_prefix/drive_c/windows/system32"
  "$payload"
)
for required in "${required_bundle_files[@]}"; do
  [[ -e "$required" || -L "$required" ]] || {
    printf 'blocked: prepared bundle is missing an expected fixture path: %s\n' "$required" >&2
    exit 2
  }
done

build_log="$work/build-entry.log"
if ! timeout --foreground 600s env \
  TMPDIR="$root/target/early-launch-loader/tmp" \
  CARGO_TARGET_DIR="$root/target/early-launch-loader/cargo" \
  CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 \
  cargo build --locked -p andromeda-entry --target "$target" --no-default-features --features loader \
  >"$build_log" 2>&1; then
  printf 'entry build failed; log: %s\n' "$build_log" >&2
  tail -100 "$build_log" >&2
  exit 1
fi

fixture_dir="$work/generic fixture path-雪"
mkdir -p "$fixture_dir"
loader="$fixture_dir/andromeda-loader.exe"
bootstrap="$fixture_dir/andromeda_entry.dll"
target_exe="$fixture_dir/generic-child.exe"
cwd="$fixture_dir"
cp "$root/target/early-launch-loader/cargo/$target/debug/andromeda-loader.exe" "$loader"
cp "$root/target/early-launch-loader/cargo/$target/debug/andromeda_entry.dll" "$bootstrap"
cp "$bundle/child fixture.exe" "$target_exe"
for staged in "$loader" "$bootstrap" "$target_exe"; do
  [[ -s "$staged" ]] || { printf 'blocked: staged fixture is empty: %s\n' "$staged" >&2; exit 1; }
done

appdata=${config_path%/Andromeda/andromeda_config.json}
fixture_user=${appdata%/AppData/Roaming}
fixture_user=${fixture_user##*/}
appdata_win=$(printf 'C:\\users\\%s\\AppData\\Roaming' "$fixture_user")
to_z_path() {
  local path=$1
  local rest=${path#/}
  rest=${rest//\//\\}
  printf 'Z:\\%s' "$rest"
}

metadata="$work/selected-runtimes.log"
{
  printf 'bundle=%s\n' "$bundle"
  printf 'work=%s\n' "$work"
  [[ "$backend" == wine || "$backend" == all ]] && printf 'wine=%s\n' "$wine_runtime"
  [[ "$backend" == proton || "$backend" == all ]] && printf 'proton=%s\n' "$proton_runtime"
  [[ "$backend" == umu || "$backend" == all ]] && printf 'umu=%s\numu-data=%s\numu-proton=%s\n' "$umu_runtime" "$umu_data" "$umu_proton"
  printf 'loader=%s\nbootstrap=%s\ntarget=%s\ncwd=%s\nprefix=%s\n' "$loader" "$bootstrap" "$target_exe" "$cwd" "$positive_prefix"
  if [[ "$backend" == proton || "$backend" == all ]]; then
    printf 'proton-version='; cat "$(dirname "$proton_runtime")/version"
  fi
  if [[ "$backend" == umu || "$backend" == all ]]; then
    printf 'umu-proton-version='; cat "$umu_proton/version"
  fi
} >"$metadata"

control_failure() {
  local label=$1
  local log=$2
  local status=$3
  printf '%s: expected preflight rejection status=%s; log=%s\n' "$label" "$status" "$log" >&2
  exit 1
}

run_control() {
  local label=$1
  shift
  local log="$work/control-$label.log"
  local status
  set +e
  timeout --foreground 30s python3 "$launcher" "$@" >"$log" 2>&1
  status=$?
  set -e
  [[ $status -eq 2 ]] || control_failure "$label" "$log" "$status"
  grep -F 'error:' "$log" >/dev/null || control_failure "$label" "$log" "$status"
  printf '%s: PASS (preflight rejected before runtime execution; log=%s)\n' "$label" "$log"
}

# These controls run before any positive proof file or runtime child is created.
control_args=(--backend "$backend" --loader "$loader")
case "$backend" in
  wine|all)
    control_args=(--backend wine --runtime "$wine_runtime" --prefix "$positive_prefix" --loader "$loader")
    ;;
  proton)
    control_args=(--backend proton --runtime "$proton_runtime" --compat-data "$work/control-compat" --steam-client "$work/control-steam-client" --loader "$loader")
    mkdir -p "$work/control-compat/pfx" "$work/control-steam-client"
    ;;
  umu)
    control_args=(--backend umu --runtime "$umu_runtime" --prefix "$positive_prefix" --proton "$umu_proton" --umu-data "$umu_data" --game-id runtime-fixture --loader "$loader")
    ;;
esac
run_control foreign-owner "${control_args[@]}" --bootstrap "$bootstrap" --foreign-owner another-controller -- "$target_exe"
run_control missing-unix-bootstrap "${control_args[@]}" --bootstrap "$work/missing bootstrap.dll" -- "$target_exe"
run_control missing-unix-target "${control_args[@]}" --bootstrap "$bootstrap" -- "$work/missing target.exe"

if [[ "$backend" == umu || "$backend" == all ]]; then
  malformed_umu="$work/malformed-umu"
  mkdir "$malformed_umu"
  umu_control_args=(--backend umu --runtime "$umu_runtime" --prefix "$positive_prefix" --proton "$umu_proton" --umu-data "$malformed_umu" --game-id runtime-fixture --loader "$loader")
  run_control malformed-umu-root "${umu_control_args[@]}" --bootstrap "$bootstrap" -- "$target_exe"
  [[ -z "$(find "$malformed_umu" -mindepth 1 -print -quit)" ]] || {
    printf 'malformed UMU preflight wrote into its rejected data root\n' >&2
    exit 1
  }
fi

run_positive() {
  local label=$1
  local backend=$2
  local runtime=$3
  shift 3
  local proof="$work/$label.proof"
  local log="$work/$label.log"
  local proof_win
  local event_name="Local\\AndromedaLauncherHandoff-$label-$$-$(date +%s%N)"
  local status
  local runtime_appdata=$appdata_win
  local -a fixture_environment
  if [[ "$backend" != wine ]]; then
    runtime_appdata='C:\\users\\steamuser\\AppData\\Roaming'
  fi
  : >"$proof"
  proof_win=$(to_z_path "$proof")
  fixture_environment=(env -u SteamGameId -u SteamAppId -u SteamOverlayGameId
    "ANDROMEDA_FIXTURE_PROOF=$proof_win"
    "ANDROMEDA_FIXTURE_READY_EVENT=$event_name"
    "APPDATA=$runtime_appdata")
  if [[ "$backend" == proton ]]; then
    mkdir -p "$work/proton-logs"
    fixture_environment+=("WINEDEBUG=+loaddll,+seh" "PROTON_LOG=1" "PROTON_LOG_DIR=$work/proton-logs")
  elif [[ "$backend" == umu ]]; then
    fixture_environment+=("WINEDEBUG=+loaddll,+seh")
    fixture_environment+=("PROTONFIXES_DISABLE=1")
  fi
  if "${fixture_environment[@]}" timeout --foreground 120s python3 "$launcher" \
        --backend "$backend" --runtime "$runtime" --loader "$loader" --bootstrap "$bootstrap" \
        --cwd "$cwd" --timeout-ms 30000 "$@" -- "$target_exe" \
        'opaque arg with spaces' 'opaque"quote' 'opaque\\slash\\' '' '%opaque%' \
        >"$log" 2>&1; then
    status=0
  else
    status=$?
  fi
  if [[ $status -ne 23 ]]; then
    printf '%s: FAIL status=%s log=%s proof=%s\n' "$label" "$status" "$log" "$proof" >&2
    return 1
  fi
  if ! test "$(grep -c '^payload-entry count=1$' "$proof")" -eq 1 || \
    ! test "$(grep -c '^payload-ready-event=1$' "$proof")" -eq 1 || \
    ! test "$(grep -c '^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$' "$proof")" -eq 1 || \
    ! awk '/^payload-entry count=1$/ { p=NR } /^payload-ready-event=1$/ { e=NR } /^child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1$/ { c=NR } END { exit !(p && e && c && p < e && e < c) }' "$proof"; then
    printf '%s: FAIL proof assertions log=%s proof=%s\n' "$label" "$log" "$proof" >&2
    return 1
  fi
  printf '%s: PASS (exit 23, ordered payload/event/Ready/RX proof; log=%s)\n' "$label" "$log"
}

cleanup_wineserver() {
  local label=$1
  local prefix=$2
  local wineserver=$3
  local log="$work/$label-wineserver-cleanup.log"
  [[ "$prefix" == "$positive_prefix" || "$prefix" == "$work/"* || ( -n "$reuse_run" && "$prefix" == "$reuse_run/"* ) ]] || {
    printf '%s: refusing wineserver cleanup outside owned fixture prefixes\n' "$label" >&2
    exit 1
  }
  if [[ ! -x "$wineserver" ]]; then
    printf 'matching wineserver unavailable: %s\n' "$wineserver" >"$log"
    printf '%s: wineserver cleanup skipped; log=%s\n' "$label" "$log"
    return 0
  fi
  local status
  set +e
  timeout --foreground 20s env WINEPREFIX="$prefix" "$wineserver" -k >"$log" 2>&1
  status=$?
  set -e
  printf '%s: wineserver cleanup status=%s log=%s\n' "$label" "$status" "$log"
}

stage_provider_fixture() {
  local prefix=$1
  local destination="$prefix/drive_c/users/steamuser/AppData/Roaming/Andromeda"
  mkdir -p "$destination/loader"
  if [[ -e "$destination/andromeda_config.json" ]]; then
    if ! python3 - "$destination/andromeda_config.json" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    config = json.load(stream)
if config.get("latestVersion") != "fixture" or config.get("devBuild") is not True:
    raise SystemExit(1)
PY
    then
      cp "$config_path" "$destination/andromeda_config.json"
    fi
  else
    cp "$config_path" "$destination/andromeda_config.json"
  fi
  [[ -e "$destination/loader/dev/andromeda.dll" ]] || {
    mkdir -p "$destination/loader/dev"
    cp "$payload" "$destination/loader/dev/andromeda.dll"
  }
}

copy_legacycompat_assets() {
  local destination=$1
  local asset
  local assets=(Steam.dll steamclient.dll steamclient64.dll GameOverlayRenderer64.dll iscriptevaluator.exe SteamService.exe)
  mkdir -p "$destination/legacycompat"
  for asset in "${assets[@]}"; do
    [[ -f "$steam_client_assets/$asset" ]] || {
      printf 'blocked: required public legacycompat asset is missing: %s\n' "$steam_client_assets/$asset" >&2
      exit 2
    }
    if [[ -e "$destination/legacycompat/$asset" ]]; then
      cmp "$steam_client_assets/$asset" "$destination/legacycompat/$asset" >/dev/null || {
        printf 'blocked: owned legacycompat asset differs and will not be overwritten: %s\n' "$destination/legacycompat/$asset" >&2
        exit 2
      }
    else
      cp "$steam_client_assets/$asset" "$destination/legacycompat/$asset"
    fi
  done
}

validate_reuse_run() {
  [[ -f "$reuse_run/selected-runtimes.log" ]] || { printf 'blocked: reuse run lacks selected runtime metadata\n' >&2; exit 2; }
  for source in "$reuse_run/generic fixture path-雪/generic-child.exe" "$reuse_run/generic fixture path-雪/andromeda-loader.exe" \
    "$reuse_run/generic fixture path-雪/andromeda_entry.dll"; do
    [[ -s "$source" ]] || { printf 'blocked: reuse run lacks fixture source: %s\n' "$source" >&2; exit 2; }
  done
}

prepare_proton_prefix() {
  if [[ -n "$reuse_run" ]]; then
    validate_reuse_run
    proton_compat="$reuse_run/proton-compat"
    proton_pfx="$proton_compat/pfx"
    proton_steam_client="$reuse_run/proton-steam-client"
    [[ -d "$proton_compat" && -d "$proton_pfx" && -d "$proton_steam_client" ]] || { printf 'blocked: reuse run Proton ownership markers are incomplete\n' >&2; exit 2; }
  else
    proton_compat="$work/proton-compat"
    proton_pfx="$proton_compat/pfx"
    proton_steam_client="$work/proton-steam-client"
    [[ ! -e "$proton_compat" ]] || { printf 'refusing to overwrite Proton compatibility data: %s\n' "$proton_compat" >&2; exit 1; }
    mkdir -p "$proton_compat" "$proton_steam_client"
    [[ ! -e "$proton_pfx" ]] || { printf 'refusing to overwrite Proton prefix: %s\n' "$proton_pfx" >&2; exit 1; }
    cp -a --reflink=auto "$positive_prefix" "$proton_pfx"
  fi
  stage_provider_fixture "$proton_pfx"
  copy_legacycompat_assets "$proton_steam_client"
}

prepare_umu_prefix() {
  if [[ -n "$reuse_run" ]]; then
    validate_reuse_run
    umu_compat="$reuse_run/umu-compat"
    umu_pfx="$umu_compat/pfx"
    [[ -d "$umu_compat" && -d "$umu_pfx" ]] || { printf 'blocked: reuse run UMU ownership markers are incomplete\n' >&2; exit 2; }
  else
    umu_compat="$work/umu-compat"
    umu_pfx="$umu_compat/pfx"
    [[ ! -e "$umu_compat" ]] || { printf 'refusing to overwrite UMU compatibility data: %s\n' "$umu_compat" >&2; exit 1; }
    mkdir -p "$umu_compat"
    [[ ! -e "$umu_pfx" ]] || { printf 'refusing to overwrite UMU prefix: %s\n' "$umu_pfx" >&2; exit 1; }
    cp -a --reflink=auto "$positive_prefix" "$umu_pfx"
  fi
  stage_provider_fixture "$umu_pfx"
}

hash_runtime_files() {
  local output=$1
  shift
  : >"$output"
  local selected
  for selected in "$@"; do sha256sum "$selected" >>"$output"; done
}

wine_status=0
if [[ "$backend" == wine || "$backend" == all ]]; then
  wine_version=$($wine_runtime --version 2>/dev/null || printf 'version-unavailable')
  printf 'wine-version=%s\n' "$wine_version" >>"$metadata"
  wine_wineserver="$(dirname "$wine_runtime")/wineserver"
  if run_positive wine wine "$wine_runtime" --prefix "$positive_prefix"; then wine_status=0; else wine_status=$?; cleanup_wineserver wine "$positive_prefix" "$wine_wineserver"; exit 1; fi
  cleanup_wineserver wine "$positive_prefix" "$wine_wineserver"
fi

proton_status=0
if [[ "$backend" == proton || "$backend" == all ]]; then
  prepare_proton_prefix
  proton_state_before="$work/proton-state.before"
  proton_state_after="$work/proton-state.after"
  proton_files=("$proton_runtime" "$(dirname "$proton_runtime")/version" "$(dirname "$proton_runtime")/toolmanifest.vdf")
  hash_runtime_files "$proton_state_before" "${proton_files[@]}"
  proton_wineserver="$(dirname "$proton_runtime")/files/bin/wineserver"
  if run_positive proton proton "$proton_runtime" --compat-data "$proton_compat" --steam-client "$proton_steam_client" --verb waitforexitandrun; then proton_status=0; else proton_status=$?; fi
  cleanup_wineserver proton "$proton_pfx" "$proton_wineserver"
  hash_runtime_files "$proton_state_after" "${proton_files[@]}"
  if ! diff -u "$proton_state_before" "$proton_state_after" >"$work/proton-state.diff"; then printf 'Proton selected runtime files changed; diff=%s\n' "$work/proton-state.diff" >&2; proton_status=1; fi
fi

umu_status=0
if [[ "$backend" == umu || "$backend" == all ]]; then
  umu_root="$umu_data/umu"
  umu_runtime_root="$umu_root/steamrt3"
  umu_required=("$umu_proton/proton" "$umu_proton/version" "$umu_proton/toolmanifest.vdf" "$umu_runtime_root/.installed.ok" "$umu_runtime_root/_v2-entry-point" "$umu_runtime_root/umu" "$umu_runtime_root/VERSIONS.txt" "$umu_runtime_root/pressure-vessel/bin/pressure-vessel-wrap" "$umu_root/umu-shim")
  for selected in "${umu_required[@]}"; do [[ -f "$selected" ]] || { printf 'UMU runtime readiness is unverified; missing marker/path: %s\n' "$selected" >&2; exit 2; }; done
  for selected in "$umu_proton/proton" "$umu_runtime_root/_v2-entry-point" "$umu_runtime_root/umu" "$umu_runtime_root/pressure-vessel/bin/pressure-vessel-wrap" "$umu_root/umu-shim"; do [[ -x "$selected" ]] || { printf 'UMU runtime readiness is unverified; non-executable marker/path: %s\n' "$selected" >&2; exit 2; }; done
  sniper_platforms=( "$umu_runtime_root"/sniper_platform_* )
  [[ ${#sniper_platforms[@]} -gt 0 ]] || { printf 'UMU runtime readiness is unverified; sniper platform is missing\n' >&2; exit 2; }
  grep -E '"require_tool_appid"[[:space:]]+"1628350"' "$umu_proton/toolmanifest.vdf" >/dev/null || { printf 'UMU Proton toolmanifest does not require steamrt3\n' >&2; exit 2; }
  prepare_umu_prefix
  umu_files=("$umu_proton/proton" "$umu_proton/version" "$umu_proton/toolmanifest.vdf" "$umu_runtime_root/_v2-entry-point" "$umu_runtime_root/umu" "$umu_runtime_root/.installed.ok")
  hash_runtime_files "$work/umu-state.before" "${umu_files[@]}"
  umu_wineserver="$umu_proton/files/bin/wineserver"
  if run_positive umu umu "$umu_runtime" --prefix "$umu_pfx" --proton "$umu_proton" --umu-data "$umu_data" --game-id runtime-fixture --store runtime-fixture; then umu_status=0; else umu_status=$?; fi
  cleanup_wineserver umu "$umu_pfx" "$umu_wineserver"
  hash_runtime_files "$work/umu-state.after" "${umu_files[@]}"
  if ! diff -u "$work/umu-state.before" "$work/umu-state.after" >"$work/umu-state.diff"; then printf 'UMU selected runtime files changed; diff=%s\n' "$work/umu-state.diff" >&2; umu_status=1; fi
fi

if [[ "$backend" == wine && $wine_status -eq 0 || "$backend" == proton && $proton_status -eq 0 || "$backend" == umu && $umu_status -eq 0 || "$backend" == all && $proton_status -eq 0 && $umu_status -eq 0 ]]; then
  printf 'launcher handoff: PASS (backend=%s; artifacts=%s)\n' "$backend" "$work"
else
  printf 'launcher handoff: FAIL (backend=%s wine=%s proton=%s umu=%s artifacts=%s)\n' "$backend" "${wine_status:-not-run}" "$proton_status" "$umu_status" "$work" >&2
  exit 1
fi
