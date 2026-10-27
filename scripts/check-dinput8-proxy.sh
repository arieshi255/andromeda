#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
script=$(realpath -e "$root/scripts/check-dinput8-proxy.sh")
mode=prepare
workdir=
prepared=
wine_bin=
late_payload_source=
late_reshade_source=
late_proxy_source=
target=x86_64-pc-windows-gnu

usage() {
  printf 'usage: %s [--prepare-only|--prepare-late-c-only|--check-positive|--check-all|--check-early-positive|--check-late-positive|--check-late-reshade|--check-late-baseline|--run-cold-positive|--run-missing-payload|--run-negative|--run-preload-mutant|--run-early-positive|--run-late-positive|--run-late-reshade|--run-late-baseline|--run] --prepared ABS_RUNROOT [--wine ABS_WINE] [--workdir ABS_DIR] [--late-proxy ABS_DLL] [--late-payload ABS_DLL] [--reshade ABS_DLL]\n' "$script" >&2
}

while (($#)); do
  case "$1" in
    --prepare-only) mode=prepare ;;
    --prepare-late-c-only) mode=prepare-late-c-only ;;
    --check-positive) mode=check-positive ;;
    --check-all) mode=check-all ;;
    --check-early-positive) mode=check-early-positive ;;
    --run-cold-positive) mode=run-cold-positive ;;
    --run-missing-payload) mode=run-missing-payload ;;
    --run-negative) mode=run-negative ;;
    --run-preload-mutant) mode=run-preload-mutant ;;
    --run-early-positive) mode=run-early-positive ;;
    --run-late-positive) mode=run-late-positive ;;
    --run-late-reshade) mode=run-late-reshade ;;
    --run-late-baseline) mode=run-late-baseline ;;
    --check-late-positive) mode=check-late-positive ;;
    --check-late-reshade) mode=check-late-reshade ;;
    --check-late-baseline) mode=check-late-baseline ;;
    --run) mode=run ;;
    --prepared|--workdir|--wine|--late-proxy|--late-payload|--reshade)
      (($# >= 2)) || { usage; exit 2; }
      case "$1" in
        --prepared) prepared=$2 ;;
        --workdir) workdir=$2 ;;
        --wine) wine_bin=$2 ;;
        --late-proxy) late_proxy_source=$2 ;;
        --late-payload) late_payload_source=$2 ;;
        --reshade) late_reshade_source=$2 ;;
      esac
      shift ;;
    -h|--help) usage; exit 0 ;;
    *) usage; exit 2 ;;
  esac
  shift
done

for command in awk cargo cat cmp cp env file find grep mkdir mktemp objdump python3 realpath rm sha256sum stat timeout tr wc x86_64-w64-mingw32-gcc; do
  command -v "$command" >/dev/null || { printf 'blocked: missing command %s\n' "$command" >&2; exit 2; }
done
[[ -n "$prepared" && "$prepared" == /* ]] || { printf 'blocked: --prepared must be absolute\n' >&2; exit 2; }
prepared=$(realpath -e "$prepared")
if [[ "$mode" == prepare-late-c-only || "$mode" == run-late-reshade ]]; then
  [[ -n "$late_reshade_source" && "$late_reshade_source" == /* ]] || {
    printf 'blocked: %s requires explicit --reshade ABS_DLL\n' "$mode" >&2; exit 2;
  }
  [[ -f "$late_reshade_source" && ! -L "$late_reshade_source" ]] || {
    printf 'blocked: ReShade source is not an owned regular file: %s\n' "$late_reshade_source" >&2; exit 2;
  }
  late_reshade_source=$(realpath -e "$late_reshade_source")
fi
if [[ "$mode" == prepare-late-c-only ]]; then
  [[ -n "$late_proxy_source" && "$late_proxy_source" == /* ]] || {
    printf 'blocked: prepare-late-c-only requires explicit --late-proxy ABS_DLL\n' >&2; exit 2;
  }
  [[ -f "$late_proxy_source" && ! -L "$late_proxy_source" ]] || {
    printf 'blocked: late proxy is not an owned regular file: %s\n' "$late_proxy_source" >&2; exit 2;
  }
  late_proxy_source=$(realpath -e "$late_proxy_source")
fi
if [[ "$mode" != check-positive && "$mode" != check-all && "$mode" != check-early-positive && "$mode" != check-late-positive &&
  "$mode" != check-late-reshade && "$mode" != check-late-baseline ]]; then
  [[ -n "$wine_bin" && "$wine_bin" == /* ]] || { printf 'blocked: --wine must be an absolute executable path\n' >&2; exit 2; }
  wine_bin=$(realpath -e "$wine_bin")
  [[ -x "$wine_bin" ]] || { printf 'blocked: --wine is not executable: %s\n' "$wine_bin" >&2; exit 2; }
fi
target_root=$(realpath -e "$root/target")
global_entry="$root/target/$target/debug/andromeda_entry.dll"
fixture_cargo_target="$root/target/early-launch-loader/integration-cargo"
fixture_cargo_tmp="$root/target/early-launch-loader/integration-tmp"
late_proxy_sha=
late_baseline_payload_sha=730f0de8c121bba8e9d74d3f6757a847904b6344ed3a254eb83cb91134ff0ef3
late_reshade_sha=318ee0b7ae7028f5100cc08f7acb194a863c4a037dede4bee6656223518a2604
late_reshade_version=6.6.1.2077
if [[ "$mode" == prepare-late-c-only ]]; then
  case "$late_proxy_source" in "$target_root"/*) ;; *) printf 'blocked: late proxy escapes target root\n' >&2; exit 2 ;; esac
fi
case "$prepared" in "$target_root"/*) ;; *) printf 'blocked: prepared run root escapes target root\n' >&2; exit 2 ;; esac
prefix=$(realpath -e "$prepared/prefix")
case "$prefix" in "$target_root"/*) ;; *) printf 'blocked: prefix escapes target root\n' >&2; exit 2 ;; esac
[[ -d "$prefix/drive_c" ]] || { printf 'blocked: prepared prefix is incomplete\n' >&2; exit 2; }

if [[ -z "$workdir" ]]; then
  [[ "$mode" == prepare || "$mode" == prepare-late-c-only ]] || { printf 'blocked: --workdir is required for this mode\n' >&2; exit 2; }
  mkdir -p "$root/target/dinput8-proxy"
  if [[ "$mode" == prepare-late-c-only ]]; then
    workdir=$(mktemp -d -p "$root/target/dinput8-proxy" late-evidence.XXXXXX)
  else
    workdir=$(mktemp -d -p "$root/target/dinput8-proxy" run.XXXXXX)
  fi
else
  [[ "$workdir" == /* ]] || { printf 'blocked: --workdir must be absolute\n' >&2; exit 2; }
  workdir=$(realpath -e "$workdir")
fi
case "$workdir" in "$target_root"/*) ;; *) printf 'blocked: workdir escapes target root\n' >&2; exit 2 ;; esac
if [[ "$mode" == prepare ]]; then
  mkdir -p "$workdir/positive" "$workdir/missing-payload" "$workdir/negative" "$workdir/preload-mutant" "$workdir/logs"
fi
if [[ "$mode" == prepare-late-c-only ]]; then
  mkdir -p "$workdir/early-positive" "$workdir/late-positive" "$workdir/late-reshade" "$workdir/late-baseline" \
    "$workdir/baseline-payload" "$workdir/logs"
fi

prefix_user=$(find "$prefix/drive_c/users" -mindepth 1 -maxdepth 1 -type d ! -name Public -print -quit)
[[ -n "$prefix_user" ]] || { printf 'blocked: prepared prefix has no user profile\n' >&2; exit 2; }
config_root="$prefix_user/AppData/Roaming/Andromeda"
payload="$config_root/loader/dev/andromeda.dll"
plugin="$config_root/plugins/andromeda_c_plugin.dll"
config="$config_root/andromeda_config.json"
log_root="$config_root/logs"
[[ "$log_root" == "$config_root/logs" ]] || { printf 'blocked: invalid owned log path\n' >&2; exit 2; }
for artifact in "$payload" "$plugin" "$config"; do
  [[ -s "$artifact" ]] || { printf 'blocked: prepared prefix artifact missing: %s\n' "$artifact" >&2; exit 2; }
done

hash_artifacts() {
  sha256sum "$payload" "$plugin" "$config"
}

validate_wayland_socket() {
  if [[ -n "${WAYLAND_DISPLAY:-}" ]]; then
    [[ -n "${XDG_RUNTIME_DIR:-}" ]] || { printf 'blocked: WAYLAND_DISPLAY set without XDG_RUNTIME_DIR\n' >&2; exit 2; }
    local socket="$WAYLAND_DISPLAY"
    [[ "$socket" == /* ]] || socket="$XDG_RUNTIME_DIR/$socket"
    [[ -S "$socket" ]] || { printf 'blocked: Wayland socket is not present: %s\n' "$socket" >&2; exit 2; }
  fi
}

clear_owned_logs() {
  local case_root=$1
  rm -rf -- "$case_root/logs-before" "$case_root/logs-after"
  if [[ -d "$log_root" ]]; then
    cp -a "$log_root" "$case_root/logs-before"
  fi
  rm -rf -- "$log_root"
  mkdir -p "$log_root"
}

snapshot_owned_logs() {
  local case_root=$1
  if [[ -d "$log_root" ]]; then
    cp -a "$log_root" "$case_root/logs-after"
  else
    mkdir -p "$case_root/logs-after"
  fi
}

require_one_line() {
  local file=$1
  local needle=$2
  local count
  count=$({ grep -F "$needle" "$file" || true; } | wc -l | tr -d ' ')
  [[ "$count" == 1 ]] || {
    printf 'positive evidence missing or duplicated: file=%s text=%s count=%s\n' "$file" "$needle" "$count" >&2
    exit 1
  }
}

require_matching_hresult() {
  local file=$1
  local genuine_label=$2
  local proxy_label=$3
  local genuine proxy
  require_one_line "$file" "$genuine_label"
  require_one_line "$file" "$proxy_label"
  genuine=$(grep -F "$genuine_label" "$file" | awk -F'hr=' '{print $2}')
  proxy=$(grep -F "$proxy_label" "$file" | awk -F'hr=' '{print $2}')
  [[ -n "$genuine" && "$genuine" == "$proxy" ]] || {
    printf 'forwarding HRESULT mismatch: genuine=%s proxy=%s\n' "$genuine" "$proxy" >&2
    exit 1
  }
}

require_getdf_failure() {
  local file=$1
  require_one_line "$file" 'GetdfDIJoystick genuine=0000000000000000/127 proxy=0000000000000000/127'
}

require_cold_first_success() {
  local file=$1
  local line
  require_one_line "$file" 'cold-first-proxy DirectInput8Create hr=0x00000000 interface='
  line=$(grep -F 'cold-first-proxy DirectInput8Create hr=0x00000000 interface=' "$file")
  [[ "$line" != *'interface=(nil)'* ]] || {
    printf 'cold first proxy DirectInput8Create returned a null interface\n' >&2
    exit 1
  }
}

check_positive_offline() {
  local case_root="$workdir/positive"
  local stdout="$case_root/host.stdout.log"
  local status_file="$case_root/exit-status.txt"
  local logs="$case_root/logs-after"
  local status active_count frame_one_count file_frame_count
  [[ -s "$stdout" && -s "$status_file" && -d "$logs" ]] || {
    printf 'positive captured evidence is incomplete: %s\n' "$case_root" >&2
    exit 1
  }
  [[ "$(tr -d '[:space:]' <"$status_file")" == 0 ]] || {
    printf 'positive captured host status was not zero\n' >&2
    exit 1
  }
  cmp -- "$workdir/artifacts-before.sha256" <(hash_artifacts) || {
    printf 'positive payload/plugin/config hash changed after runtime\n' >&2
    exit 1
  }
  [[ -s "$case_root/artifacts.sha256" ]] || {
    printf 'positive artifact hash record is missing\n' >&2
    exit 1
  }
  (cd "$case_root" && sha256sum -c artifacts.sha256 >/dev/null) || {
    printf 'positive staged artifact hash verification failed\n' >&2
    exit 1
  }
  require_one_line "$stdout" 'cold-backend-absent expected='
  require_one_line "$stdout" 'pre-directinput status result=0 state=0'
  require_cold_first_success "$stdout"
  require_matching_hresult "$stdout" 'genuine DirectInput8Create valid' 'proxy DirectInput8Create valid'
  require_matching_hresult "$stdout" 'genuine DirectInput8Create invalid-version' 'proxy DirectInput8Create invalid-version'
  require_matching_hresult "$stdout" 'genuine DirectInput8Create bad-IID' 'proxy DirectInput8Create bad-IID'
  require_matching_hresult "$stdout" 'genuine DllGetClassObject' 'proxy DllGetClassObject'
  require_one_line "$stdout" 'backend=D3D11 frames=120 presents=120 directinput=true startup=ready'
  require_one_line "$stdout" 'post-present status result=0 state=2 error=0'
  require_one_line "$stdout" 'C plugin frame 1 completed'
  active_count=$({ grep -F '[plugins] plugin andromeda.example.c active' "$stdout" || true; } | wc -l | tr -d ' ')
  [[ "$active_count" == 1 ]] || {
    printf 'positive stdout activation evidence count=%s, expected 1\n' "$active_count" >&2
    exit 1
  }
  frame_one_count=$({ grep -F 'C plugin frame 1 completed' "$stdout" || true; } | wc -l | tr -d ' ')
  [[ "$frame_one_count" == 1 ]] || {
    printf 'positive stdout frame-1 evidence count=%s, expected 1\n' "$frame_one_count" >&2
    exit 1
  }
  [[ -s "$logs/Andromeda.log" ]] || {
    printf 'positive fresh Andromeda.log is missing\n' >&2
    exit 1
  }
  file_frame_count=$({ grep -F 'C plugin frame 1 completed' "$logs/Andromeda.log" || true; } | wc -l | tr -d ' ')
  [[ "$file_frame_count" == 1 ]] || {
    printf 'positive file frame-1 evidence count=%s, expected 1\n' "$file_frame_count" >&2
    exit 1
  }
  require_getdf_failure "$stdout"
  printf 'positive offline evidence PASS (payload activation count is callback evidence, not an export-call counter)\nworkdir=%s\n' "$workdir"
}

check_early_positive_offline() {
  local case_root=$1
  local stdout="$case_root/host.stdout.log"
  local logs="$case_root/logs-after"
  local frame_one_count file_frame_count
  [[ -s "$stdout" && -s "$case_root/exit-status.txt" && -d "$logs" ]] || {
    printf 'early-positive evidence is incomplete: %s\n' "$case_root" >&2; exit 1;
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'early-positive host status was not zero\n' >&2; exit 1;
  }
  require_one_line "$stdout" 'cold-backend-absent expected='
  require_one_line "$stdout" 'pre-directinput status result=0 state=0'
  require_cold_first_success "$stdout"
  require_matching_hresult "$stdout" 'genuine DirectInput8Create valid' 'proxy DirectInput8Create valid'
  require_matching_hresult "$stdout" 'genuine DirectInput8Create invalid-version' 'proxy DirectInput8Create invalid-version'
  require_matching_hresult "$stdout" 'genuine DirectInput8Create bad-IID' 'proxy DirectInput8Create bad-IID'
  require_matching_hresult "$stdout" 'genuine DllGetClassObject' 'proxy DllGetClassObject'
  require_getdf_failure "$stdout"
  [[ "$(grep -Ec $'^status result=0 state=2 error=0\r?$' "$stdout" || true)" == 1 ]] || {
    printf 'early startup did not report exactly one initial Ready result\n' >&2; exit 1;
  }
  require_one_line "$stdout" 'backend=D3D11 frames=120 presents=120 directinput=true startup=ready'
  require_one_line "$stdout" 'post-present status result=0 state=2 error=0'
  require_one_line "$stdout" 'C plugin frame 1 completed'
  frame_one_count=$({ grep -F 'C plugin frame 1 completed' "$stdout" || true; } | wc -l | tr -d ' ')
  [[ "$frame_one_count" == 1 ]] || { printf 'early-positive stdout frame callback count=%s\n' "$frame_one_count" >&2; exit 1; }
  [[ -s "$logs/Andromeda.log" ]] || { printf 'early-positive fresh Andromeda.log is missing\n' >&2; exit 1; }
  file_frame_count=$({ grep -F 'C plugin frame 1 completed' "$logs/Andromeda.log" || true; } | wc -l | tr -d ' ')
  [[ "$file_frame_count" == 1 ]] || { printf 'early-positive file frame callback count=%s\n' "$file_frame_count" >&2; exit 1; }
  printf 'early-positive evidence PASS (existing early-order activation and 120 Presents)\ncase=%s\n' "$case_root"
}

check_missing_offline() {
  local case_root="$workdir/missing-payload"
  local stdout="$case_root/host.stdout.log"
  local logs="$case_root/logs-after"
  [[ -s "$stdout" && -s "$case_root/exit-status.txt" && -d "$logs" ]] || {
    printf 'missing-payload captured evidence is incomplete: %s\n' "$case_root" >&2
    exit 1
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'missing-payload host status was not zero\n' >&2
    exit 1
  }
  cmp -- "$workdir/artifacts-before.sha256" <(hash_artifacts) || {
    printf 'missing-payload did not restore payload/plugin/config hashes\n' >&2
    exit 1
  }
  require_one_line "$stdout" 'cold-backend-absent expected='
  require_one_line "$stdout" 'pre-directinput status result=0 state=0'
  require_cold_first_success "$stdout"
  require_matching_hresult "$stdout" 'genuine DirectInput8Create valid' 'proxy DirectInput8Create valid'
  require_one_line "$stdout" 'post-present status result=0 state=3 error=2'
  require_one_line "$stdout" 'backend=D3D11 frames=120 presents=120 directinput=true startup=failed-resident payload=absent'
  ! grep -F '[plugins] plugin andromeda.example.c active' "$stdout" >/dev/null 2>&1 || {
    printf 'missing-payload stdout shows plugin activation\n' >&2; exit 1;
  }
  [[ ! -e "$logs/Andromeda.log" ]] || {
    printf 'missing-payload fresh logs contain payload log\n' >&2; exit 1;
  }
  ! grep -R -F 'C plugin frame 1 completed' "$logs" >/dev/null 2>&1 || {
    printf 'missing-payload fresh logs show a plugin callback\n' >&2; exit 1;
  }
  printf 'missing-payload offline evidence PASS (native graphics succeeded while payload failed resident)\nworkdir=%s\n' "$workdir"
}

check_negative_offline() {
  local case_root="$workdir/negative"
  local stdout="$case_root/host.stdout.log"
  [[ -s "$stdout" && -s "$case_root/exit-status.txt" ]] || {
    printf 'negative captured evidence is incomplete: %s\n' "$case_root" >&2
    exit 1
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'negative host status was not zero\n' >&2
    exit 1
  }
  require_one_line "$stdout" 'cold-backend-absent expected='
  require_one_line "$stdout" 'pre-directinput status result=0 state=0'
  require_one_line "$stdout" 'baseline DirectInput8Create #1 hr=0x00000000'
  require_one_line "$stdout" 'baseline DirectInput8Create #2 hr=0x00000000'
  require_one_line "$stdout" 'startup=idle-no-activation directinput=true payload=absent'
}

check_preload_offline() {
  local case_root="$workdir/preload-mutant"
  local stdout="$case_root/host.stdout.log"
  [[ -s "$stdout" && -s "$case_root/exit-status.txt" ]] || {
    printf 'preload-mutant captured evidence is incomplete: %s\n' "$case_root" >&2
    exit 1
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 41 ]] || {
    printf 'preload-mutant did not fail cold precondition with status 41\n' >&2
    exit 1
  }
  require_one_line "$stdout" 'cold-backend-present actual='
  ! grep -F 'cold-first-proxy DirectInput8Create' "$stdout" >/dev/null 2>&1 || {
    printf 'preload-mutant reached proxy DirectInput8Create despite failed cold precondition\n' >&2; exit 1;
  }
}

late_require_one_line() {
  local file=$1
  local needle=$2
  local count
  count=$({ grep -F "$needle" "$file" || true; } | wc -l | tr -d ' ')
  [[ "$count" == 1 ]] || {
    printf 'late evidence missing or duplicated: file=%s text=%s count=%s\n' "$file" "$needle" "$count" >&2
    exit 1
  }
}

check_late_positive_offline() {
  local case_root=$1
  local stdout="$case_root/host.stdout.log"
  local logs="$case_root/logs-after"
  local frame_one_count file_frame_count
  [[ -s "$stdout" && -s "$case_root/exit-status.txt" && -d "$logs" ]] || {
    printf 'late evidence is incomplete: %s\n' "$case_root" >&2; exit 1;
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'late host status was not zero: %s\n' "$case_root" >&2; exit 1;
  }
  late_require_one_line "$stdout" 'cold-backend-absent expected='
  late_require_one_line "$stdout" 'pre-directinput status result=0 state=0'
  late_require_one_line "$stdout" 'real-swapchain-before-activation swapchain='
  late_require_one_line "$stdout" 'late pre-create status result=0 state=0 error=0'
  late_require_one_line "$stdout" 'pre-activation-present hr=0x00000000'
  late_require_one_line "$stdout" 'late first-present status result=0 state=0 error=0'
  late_require_one_line "$stdout" 'late-first-present-idle'
  require_cold_first_success "$stdout"
  late_require_one_line "$stdout" 'late-directinput-first-activation'
  late_require_one_line "$stdout" 'startupReadyexistingChain state=2'
  late_require_one_line "$stdout" 'backend=D3D11 frames=120 presents=120 directinput=true startup=ready late=true'
  late_require_one_line "$stdout" 'post-present status result=0 state=2 error=0'
  late_require_one_line "$stdout" 'C plugin frame 1 completed'
  frame_one_count=$({ grep -F 'C plugin frame 1 completed' "$stdout" || true; } | wc -l | tr -d ' ')
  [[ "$frame_one_count" == 1 ]] || { printf 'late stdout frame callback count=%s\n' "$frame_one_count" >&2; exit 1; }
  [[ -s "$logs/Andromeda.log" ]] || { printf 'late fresh Andromeda.log is missing\n' >&2; exit 1; }
  file_frame_count=$({ grep -F 'C plugin frame 1 completed' "$logs/Andromeda.log" || true; } | wc -l | tr -d ' ')
  [[ "$file_frame_count" == 1 ]] || { printf 'late file frame callback count=%s\n' "$file_frame_count" >&2; exit 1; }
  printf 'late positive evidence PASS (real swapchain existed before activation and 120 post-ready Presents completed)\ncase=%s\n' "$case_root"
}

check_late_reshade_log() {
  local case_root=$1
  local reshade_log="$case_root/ReShade.log"
  local startup_line normalized expected_prefix
  [[ -s "$reshade_log" ]] || { printf 'late ReShade.log is missing: %s\n' "$reshade_log" >&2; exit 1; }
  late_require_one_line "$reshade_log" "Initializing crosire's ReShade version '6.6.1.2077'"
  startup_line=$(grep -F "Initializing crosire's ReShade version '6.6.1.2077'" "$reshade_log")
  normalized=${startup_line//\\//}
  expected_prefix="Z:$case_root"
  [[ "$normalized" == *"loaded from '$expected_prefix/dxgi.dll' into '$expected_prefix/dinput8-host.exe'"* ]] || {
    printf 'late ReShade startup path did not identify the staged dxgi.dll and host: %s\n' "$startup_line" >&2; exit 1;
  }
  grep -F 'Recreated runtime environment on runtime' "$reshade_log" >/dev/null || {
    printf 'late ReShade runtime reconstruction evidence missing\n' >&2; exit 1;
  }
  grep -F 'Destroyed runtime environment on runtime' "$reshade_log" >/dev/null || {
    printf 'late ReShade runtime destruction evidence missing\n' >&2; exit 1;
  }
  grep -F 'Running on ' "$reshade_log" >/dev/null || {
    printf 'late ReShade runtime constructor evidence missing\n' >&2; exit 1;
  }
  ! grep -Eq 'D3D11CreateDeviceAndSwapChain failed|D3D11 device initialization failed' "$reshade_log" || {
    printf 'late ReShade runtime reported D3D11 initialization failure\n' >&2; exit 1;
  }
  python3 - "$case_root" "$reshade_log" <<'PY'
import ntpath
import re
import sys

case_root, log_path = sys.argv[1:]
owned_absolute = ntpath.normcase(ntpath.normpath("Z:" + case_root.replace("/", "\\") + r"\Addons"))
owned_relative = ntpath.normcase(ntpath.normpath(r".\Addons"))
builtin_names = {"genericdepth", "effectruntimesync"}
addon_pattern = re.compile(r"searching for add[- ]?ons?|loading add[- ]?ons?|loaded add[- ]?ons?|load(?:ing|ed)? add[- ]?ons?", re.I)
token_pattern = re.compile(r"'([^']*)'|\"([^\"]*)\"|([^\s,;()]+)")
path_suffixes = (".addon", ".addon64")
matched_owned_search = False
matched_lines = 0

def tokens(line):
    return [next(part for part in match.groups() if part is not None) for match in token_pattern.finditer(line)]

def normalized_path(value):
    return ntpath.normcase(ntpath.normpath(value.strip("[]{}<>.,")))

def is_owned(value):
    normalized = normalized_path(value)
    return normalized == owned_absolute or normalized == owned_relative

with open(log_path, encoding="utf-8", errors="replace") as stream:
    for line_number, line in enumerate(stream, 1):
        if not addon_pattern.search(line):
            continue
        matched_lines += 1
        line_tokens = tokens(line)
        if any(is_owned(value) for value in line_tokens):
            matched_owned_search = True
            continue
        exact_builtins = {
            value.strip("[]{}<>.,").casefold()
            for value in line_tokens
            if value.strip("[]{}<>.,").casefold() in builtin_names
        }
        external_path = any(
            ("\\" in value or "/" in value or value.casefold().endswith(path_suffixes))
            and not is_owned(value)
            for value in line_tokens
        )
        if exact_builtins and not external_path:
            continue
        print(f"late ReShade addon load/search escaped owned empty Addons path at line {line_number}: {line.rstrip()}", file=sys.stderr)
        raise SystemExit(1)

if matched_lines == 0 or not matched_owned_search:
    print("late ReShade Addons search evidence did not name the exact owned Addons path", file=sys.stderr)
    raise SystemExit(1)
PY
}

check_late_reshade_offline() {
  local case_root=$1
  check_late_positive_offline "$case_root"
  [[ -f "$case_root/dxgi.dll" && ! -L "$case_root/dxgi.dll" ]] || { printf 'late ReShade proxy is not a regular file\n' >&2; exit 1; }
  [[ "$(sha256sum "$case_root/dxgi.dll" | awk '{print $1}')" == 318ee0b7ae7028f5100cc08f7acb194a863c4a037dede4bee6656223518a2604 ]] || {
    printf 'late ReShade proxy hash mismatch\n' >&2; exit 1;
  }
  for directory in Shaders Textures Addons; do
    [[ -d "$case_root/$directory" ]] || { printf 'late ReShade owned directory missing: %s\n' "$directory" >&2; exit 1; }
    [[ -z "$(find "$case_root/$directory" -mindepth 1 -print -quit)" ]] || {
      printf 'late ReShade owned directory is not empty: %s\n' "$directory" >&2; exit 1;
    }
  done
  check_late_reshade_log "$case_root"
  printf 'late ReShade evidence PASS (runtime initialization and C plugin callback)\ncase=%s\n' "$case_root"
}

check_late_baseline_offline() {
  local case_root=$1
  local positive_check_status
  local record_result=${2:-1}
  local positive_check_output
  [[ -s "$case_root/exit-status.txt" && "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'candidate-disabled baseline did not complete controlled graphics before negative check\n' >&2; exit 1;
  }
  late_require_one_line "$case_root/host.stdout.log" 'cold-backend-absent expected='
  late_require_one_line "$case_root/host.stdout.log" 'pre-directinput status result=0 state=0'
  late_require_one_line "$case_root/host.stdout.log" 'real-swapchain-before-activation swapchain='
  late_require_one_line "$case_root/host.stdout.log" 'late pre-create status result=0 state=0 error=0'
  late_require_one_line "$case_root/host.stdout.log" 'pre-activation-present hr=0x00000000'
  late_require_one_line "$case_root/host.stdout.log" 'late first-present status result=0 state=0 error=0'
  late_require_one_line "$case_root/host.stdout.log" 'late-first-present-idle'
  require_cold_first_success "$case_root/host.stdout.log"
  late_require_one_line "$case_root/host.stdout.log" 'late-directinput-first-activation'
  late_require_one_line "$case_root/host.stdout.log" 'startupReadyexistingChain state=2'
  late_require_one_line "$case_root/host.stdout.log" 'backend=D3D11 frames=120 presents=120 directinput=true startup=ready late=true'
  late_require_one_line "$case_root/host.stdout.log" 'post-present status result=0 state=2 error=0'
  require_getdf_failure "$case_root/host.stdout.log"
  ! grep -F 'C plugin frame 1 completed' "$case_root/host.stdout.log" >/dev/null 2>&1 || {
    printf 'candidate-disabled baseline unexpectedly produced a plugin callback\n' >&2; exit 1;
  }
  if positive_check_output=$( (check_late_positive_offline "$case_root") 2>&1 ); then
    positive_check_status=0
  else
    positive_check_status=$?
  fi
  [[ "$positive_check_status" != 0 ]] || {
    printf 'candidate-disabled baseline unexpectedly passed the same late-positive checker\n' >&2; exit 1;
  }
  grep -F 'text=C plugin frame 1 completed' <<<"$positive_check_output" >/dev/null || {
    printf 'candidate-disabled baseline failed the late-positive checker for an unexpected reason\n' >&2; exit 1;
  }
  [[ "$(tr -d '[:space:]' <"$case_root/exit-status.txt")" == 0 ]] || {
    printf 'candidate-disabled baseline host did not complete controlled graphics\n' >&2; exit 1;
  }
  if [[ "$record_result" == 1 ]]; then
    printf '%s\n' "$positive_check_status" >"$case_root/late-positive-check.status"
    printf '%s\n' "$positive_check_output" >"$case_root/late-positive-check.out"
  fi
  printf 'late candidate-disabled baseline PASS (same late-positive checker rejected it)\ncase=%s\n' "$case_root"
}

if [[ "$mode" == prepare-late-c-only ]]; then
  validate_wayland_socket
  [[ -f "$global_entry" && ! -L "$global_entry" ]] || {
    printf 'blocked: global Cargo entry artifact is not a regular file: %s\n' "$global_entry" >&2; exit 2;
  }
  [[ -f "$late_proxy_source" && ! -L "$late_proxy_source" ]] || {
    printf 'blocked: approved immutable late proxy source is missing or linked: %s\n' "$late_proxy_source" >&2; exit 2;
  }
  late_proxy_sha=$(sha256sum "$late_proxy_source" | awk '{print $1}')
  [[ -f "$payload" && ! -L "$payload" ]] || {
    printf 'blocked: prepared prefix payload is not a regular file\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$payload" | awk '{print $1}')" == "$late_baseline_payload_sha" ]] || {
    printf 'blocked: pre-late payload archive source hash mismatch\n' >&2; exit 2;
  }
  [[ -f "$late_reshade_source" && ! -L "$late_reshade_source" ]] || {
    printf 'blocked: approved ReShade source is missing or linked: %s\n' "$late_reshade_source" >&2; exit 2;
  }
  [[ "$(sha256sum "$late_reshade_source" | awk '{print $1}')" == "$late_reshade_sha" ]] || {
    printf 'blocked: approved ReShade source hash mismatch\n' >&2; exit 2;
  }
  sha256sum "$global_entry" >"$workdir/logs/global-entry-before.sha256"
  sha256sum "$script" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" >"$workdir/logs/source-hashes-before.sha256"
  sha256sum "$late_proxy_source" >"$workdir/logs/late-proxy-source-before.sha256"
  sha256sum "$late_reshade_source" >"$workdir/logs/reshade-source-before.sha256"
  cp -p -- "$payload" "$workdir/baseline-payload/andromeda.dll"
  chmod a-w -- "$workdir/baseline-payload/andromeda.dll"
  sha256sum "$workdir/baseline-payload/andromeda.dll" >"$workdir/baseline-payload.sha256"
  sha256sum "$plugin" "$config" >"$workdir/late-static-before.sha256"
  mkdir -p "$workdir/c-compile-tmp"
  TMPDIR="$workdir/c-compile-tmp" x86_64-w64-mingw32-gcc -municode -DUNICODE -D_UNICODE -std=c11 -O2 -Wall -Wextra -Werror \
    -o "$workdir/late-positive/dinput8-host.exe" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" \
    -ldinput8 -ld3d11 -ldxgi -luser32 -ldxguid -luuid >"$workdir/logs/build-host-late.log" 2>&1
  for case_root in "$workdir/late-positive" "$workdir/late-reshade" "$workdir/late-baseline"; do
    cp -p -- "$late_proxy_source" "$case_root/dinput8.dll"
    if [[ "$case_root" != "$workdir/late-positive" ]]; then
      cp -p -- "$workdir/late-positive/dinput8-host.exe" "$case_root/dinput8-host.exe"
    fi
    file "$case_root/dinput8.dll" "$case_root/dinput8-host.exe" | grep -F 'PE32+' >/dev/null || {
      printf 'blocked: late staged artifacts are not AMD64 PE files\n' >&2; exit 2;
    }
    [[ "$(sha256sum "$case_root/dinput8.dll" | awk '{print $1}')" == "$late_proxy_sha" ]] || {
      printf 'blocked: copied late proxy hash differs from caller source\n' >&2; exit 2;
    }
  done
  cp -p -- "$late_proxy_source" "$workdir/early-positive/dinput8.dll"
  cp -p -- "$workdir/late-positive/dinput8-host.exe" "$workdir/early-positive/dinput8-host.exe"
  file "$workdir/early-positive/dinput8.dll" "$workdir/early-positive/dinput8-host.exe" | grep -F 'PE32+' >/dev/null || {
    printf 'blocked: early-positive staged artifacts are not AMD64 PE files\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$workdir/early-positive/dinput8.dll" | awk '{print $1}')" == "$late_proxy_sha" ]] || {
    printf 'blocked: early-positive proxy hash differs from caller source\n' >&2; exit 2;
  }
  cp -L -- "$late_reshade_source" "$workdir/late-reshade/dxgi.dll"
  mkdir -p "$workdir/late-reshade/Shaders" "$workdir/late-reshade/Textures" "$workdir/late-reshade/Addons"
  cat >"$workdir/late-reshade/ReShade.ini" <<'INI'
[GENERAL]
PreprocessorDefinitions=
EffectSearchPaths=.\Shaders
TextureSearchPaths=.\Textures
PerformanceMode=1
NoEffectCache=1

[ADDON]
AddonPath=.\Addons
INI
  sha256sum "$workdir/late-reshade/ReShade.ini" >"$workdir/logs/reshade-ini-before.sha256"
  [[ "$(sha256sum "$workdir/late-reshade/dxgi.dll" | awk '{print $1}')" == "$late_reshade_sha" ]] || {
    printf 'blocked: copied ReShade staging hash mismatch\n' >&2; exit 2;
  }
  objdump -p "$workdir/late-positive/dinput8-host.exe" >"$workdir/logs/host-imports.txt"
  grep -i -E 'DLL Name: dinput8\.dll' "$workdir/logs/host-imports.txt" >/dev/null || {
    printf 'blocked: late host PE import table lacks dinput8.dll\n' >&2; exit 2;
  }
  grep -F 'DirectInput8Create' "$workdir/logs/host-imports.txt" >/dev/null || {
    printf 'blocked: late host PE import table lacks DirectInput8Create\n' >&2; exit 2;
  }
  objdump -p "$late_proxy_source" >"$workdir/logs/proxy-exports.txt"
  while read -r ordinal name; do
    grep -E "\\+base\\[[[:space:]]*${ordinal}\\].*[[:space:]]${name}$" "$workdir/logs/proxy-exports.txt" >/dev/null || {
      printf 'blocked: required late proxy export/ordinal missing: %s %s\n' "$ordinal" "$name" >&2; exit 2;
    }
  done <<'EXPORTS'
1 DirectInput8Create
2 DllCanUnloadNow
3 DllGetClassObject
4 DllRegisterServer
5 DllUnregisterServer
6 GetdfDIJoystick
100 AndromedaInitialize
101 AndromedaQueryStatus
EXPORTS
  for case_root in "$workdir/late-positive" "$workdir/late-reshade" "$workdir/late-baseline"; do
    sha256sum "$case_root/dinput8.dll" "$case_root/dinput8-host.exe" >"$case_root/artifacts.sha256"
  done
  sha256sum "$workdir/early-positive/dinput8.dll" "$workdir/early-positive/dinput8-host.exe" >"$workdir/early-positive/artifacts.sha256"
  sha256sum "$workdir/late-reshade/dxgi.dll" >>"$workdir/late-reshade/artifacts.sha256"
  sha256sum "$global_entry" >"$workdir/logs/global-entry-after.sha256"
  cmp -- "$workdir/logs/global-entry-before.sha256" "$workdir/logs/global-entry-after.sha256" || {
    printf 'blocked: C-only late preparation changed global Cargo artifact\n' >&2; exit 2;
  }
  sha256sum "$script" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" >"$workdir/logs/source-hashes-after.sha256"
  cmp -- "$workdir/logs/source-hashes-before.sha256" "$workdir/logs/source-hashes-after.sha256" || {
    printf 'blocked: late fixture source changed during preparation\n' >&2; exit 2;
  }
  sha256sum "$late_reshade_source" >"$workdir/logs/reshade-source-after.sha256"
  cmp -- "$workdir/logs/reshade-source-before.sha256" "$workdir/logs/reshade-source-after.sha256" || {
    printf 'blocked: ReShade source changed during preparation\n' >&2; exit 2;
  }
  sha256sum "$late_proxy_source" >"$workdir/logs/late-proxy-source-after.sha256"
  cmp -- "$workdir/logs/late-proxy-source-before.sha256" "$workdir/logs/late-proxy-source-after.sha256" || {
    printf 'blocked: caller late proxy changed during preparation\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$late_proxy_source" | awk '{print $1}')" == "$late_proxy_sha" ]] || {
    printf 'blocked: caller late proxy changed during preparation\n' >&2; exit 2;
  }
  {
    printf 'prepared=%s\nprefix=%s\nlate-proxy=%s\nearly-positive=%s\nlate-positive=%s\nlate-reshade=%s\nlate-baseline=%s\nbaseline-payload=%s\nplugin=%s\nconfig=%s\n' \
      "$prepared" "$prefix" "$late_proxy_source" "$workdir/early-positive" "$workdir/late-positive" "$workdir/late-reshade" \
      "$workdir/late-baseline" "$workdir/baseline-payload/andromeda.dll" "$plugin" "$config"
    printf 'wine=%s\nlate-host-mode=--late-activation\nlate-proxy-sha256=%s\nbaseline-payload-sha256=%s\nreshade-source=%s\nreshade-sha256=%s\nreshade-ini-snapshot=%s\n' \
      "$wine_bin" "$late_proxy_sha" "$late_baseline_payload_sha" "$late_reshade_source" "$late_reshade_sha" "$workdir/logs/reshade-ini-before.sha256"
    printf 'expected-late-positive=real-swapchain-before-activation; pre-activation-present hr=0x00000000; startupReadyexistingChain state=2; 120 checked Presents; C plugin frame 1 completed\n'
    printf 'expected-late-baseline=same late-positive checker must reject archived pre-late payload\n'
  } >"$workdir/prepared.txt"
  printf 'late DInput8 capture fixture PREPARED C-only (no Cargo, Wine, or Windows process execution)\nworkdir=%s\n' "$workdir"
  printf 'run early positive: %q --run-early-positive --workdir %q --prepared %q --wine %q --late-payload ABS_NEW_PAYLOAD\n' "$script" "$workdir" "$prepared" "$wine_bin"
  printf 'run late positive: %q --run-late-positive --workdir %q --prepared %q --wine %q --late-payload ABS_NEW_PAYLOAD\n' "$script" "$workdir" "$prepared" "$wine_bin"
  printf 'run late ReShade: %q --run-late-reshade --workdir %q --prepared %q --wine %q --late-payload ABS_NEW_PAYLOAD\n' "$script" "$workdir" "$prepared" "$wine_bin"
  printf 'run archived baseline: %q --run-late-baseline --workdir %q --prepared %q --wine %q\n' "$script" "$workdir" "$prepared" "$wine_bin"
  exit 0
fi

if [[ "$mode" == prepare ]]; then
  validate_wayland_socket
  [[ -f "$global_entry" ]] || {
    printf 'blocked: global Cargo entry artifact is missing; refusing ambiguous fixture build: %s\n' "$global_entry" >&2
    exit 2
  }
  global_entry_real=$(realpath -e "$global_entry")
  [[ "$global_entry_real" == "$global_entry" || -f "$global_entry_real" ]] || {
    printf 'blocked: global Cargo entry artifact cannot be resolved safely: %s\n' "$global_entry" >&2
    exit 2
  }
  sha256sum "$global_entry" >"$workdir/logs/global-entry-before.sha256"
  sha256sum "$script" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" >"$workdir/logs/source-hashes-before.sha256"
  mkdir -p "$fixture_cargo_target" "$fixture_cargo_tmp"
  {
    printf 'target=%s\nCARGO_TARGET_DIR=%s\nTMPDIR=%s\nCARGO_PROFILE_DEV_DEBUG=0\nCARGO_INCREMENTAL=0\n' \
      "$target" "$fixture_cargo_target" "$fixture_cargo_tmp"
    printf 'proxy-features=--no-default-features --features proxy-dinput8\nbaseline-features=--no-default-features\n'
  } >"$workdir/logs/fixture-build-provenance.txt"
  env TMPDIR="$fixture_cargo_tmp" CARGO_TARGET_DIR="$fixture_cargo_target" \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
    cargo build --locked -p andromeda-entry --no-default-features --features proxy-dinput8 --target "$target" \
    >"$workdir/logs/build-entry-proxy.log" 2>&1
  fixture_entry_source="$fixture_cargo_target/$target/debug/andromeda_entry.dll"
  [[ -f "$fixture_entry_source" ]] || { printf 'blocked: isolated proxy entry output missing: %s\n' "$fixture_entry_source" >&2; exit 2; }
  cp "$fixture_entry_source" "$workdir/positive/dinput8.dll"
  env TMPDIR="$fixture_cargo_tmp" CARGO_TARGET_DIR="$fixture_cargo_target" \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
    cargo build --locked -p andromeda-entry --no-default-features --target "$target" \
    >"$workdir/logs/build-entry-baseline.log" 2>&1
  [[ -f "$fixture_entry_source" ]] || { printf 'blocked: isolated baseline entry output missing: %s\n' "$fixture_entry_source" >&2; exit 2; }
  cp "$fixture_entry_source" "$workdir/negative/dinput8.dll"
  sha256sum "$global_entry" >"$workdir/logs/global-entry-after.sha256"
  cmp -- "$workdir/logs/global-entry-before.sha256" "$workdir/logs/global-entry-after.sha256" || {
    printf 'blocked: fixture build modified global Cargo entry artifact: %s\n' "$global_entry" >&2
    exit 2
  }
  sha256sum "$script" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" >"$workdir/logs/source-hashes-after.sha256"
  cmp -- "$workdir/logs/source-hashes-before.sha256" "$workdir/logs/source-hashes-after.sha256" || {
    printf 'blocked: fixture source changed during prepare\n' >&2
    exit 2
  }
  x86_64-w64-mingw32-gcc -municode -DUNICODE -D_UNICODE -std=c11 -O2 -Wall -Wextra -Werror \
    -o "$workdir/positive/dinput8-host.exe" "$root/andromeda-entry/tests/dinput8-proxy/dinput8_host.c" \
    -ldinput8 -ld3d11 -ldxgi -luser32 -ldxguid -luuid >"$workdir/logs/build-host.log" 2>&1
  cp "$workdir/positive/dinput8-host.exe" "$workdir/negative/dinput8-host.exe"
  cp "$workdir/positive/dinput8.dll" "$workdir/missing-payload/dinput8.dll"
  cp "$workdir/positive/dinput8-host.exe" "$workdir/missing-payload/dinput8-host.exe"
  cp "$workdir/positive/dinput8.dll" "$workdir/preload-mutant/dinput8.dll"
  cp "$workdir/positive/dinput8-host.exe" "$workdir/preload-mutant/dinput8-host.exe"
  objdump -p "$workdir/positive/dinput8-host.exe" >"$workdir/logs/host-imports.txt"
  grep -i -E 'DLL Name: dinput8\.dll' "$workdir/logs/host-imports.txt" >/dev/null || {
    printf 'blocked: host PE import table lacks dinput8.dll\n' >&2; exit 2;
  }
  grep -F 'DirectInput8Create' "$workdir/logs/host-imports.txt" >/dev/null || {
    printf 'blocked: host PE import table lacks DirectInput8Create\n' >&2; exit 2;
  }
  for case_root in "$workdir/positive" "$workdir/missing-payload" "$workdir/negative" "$workdir/preload-mutant"; do
    file "$case_root/dinput8.dll" "$case_root/dinput8-host.exe" | grep -F 'PE32+' >/dev/null || {
      printf 'blocked: staged artifacts are not AMD64 PE files\n' >&2; exit 2;
    }
    sha256sum "$case_root/dinput8.dll" "$case_root/dinput8-host.exe" >"$case_root/artifacts.sha256"
  done
  positive_dll_sha=$(sha256sum "$workdir/positive/dinput8.dll" | awk '{print $1}')
  baseline_dll_sha=$(sha256sum "$workdir/negative/dinput8.dll" | awk '{print $1}')
  [[ "$positive_dll_sha" != "$baseline_dll_sha" ]] || { printf 'blocked: proxy and baseline DLLs are identical\n' >&2; exit 2; }
  objdump -p "$workdir/positive/dinput8.dll" >"$workdir/logs/proxy-exports.txt"
  while read -r ordinal name; do
    grep -E "\\+base\\[[[:space:]]*${ordinal}\\].*[[:space:]]${name}$" "$workdir/logs/proxy-exports.txt" >/dev/null || {
      printf 'blocked: required proxy export/ordinal missing: %s %s\n' "$ordinal" "$name" >&2; exit 2;
    }
  done <<'EXPORTS'
1 DirectInput8Create
2 DllCanUnloadNow
3 DllGetClassObject
4 DllRegisterServer
5 DllUnregisterServer
6 GetdfDIJoystick
100 AndromedaInitialize
101 AndromedaQueryStatus
EXPORTS
  hash_artifacts >"$workdir/artifacts-before.sha256"
  {
    printf 'prepared=%s\nprefix=%s\nfixture-cargo-target=%s\npositive=%s\nmissing-payload=%s\nnegative=%s\npreload-mutant=%s\nhost=%s\npayload=%s\nplugin=%s\nconfig=%s\n' \
      "$prepared" "$prefix" "$fixture_cargo_target" "$workdir/positive/dinput8.dll" "$workdir/missing-payload/dinput8.dll" \
      "$workdir/negative/dinput8.dll" "$workdir/preload-mutant/dinput8.dll" \
      "$workdir/positive/dinput8-host.exe" "$payload" "$plugin" "$config"
    printf 'wine=%s\npositive-profile=proxy-dinput8 from isolated fixture Cargo target\nbaseline-profile=no-default-features from isolated fixture Cargo target\npositive-sha256=%s\nbaseline-sha256=%s\nexpected-positive=DirectInput8 forwards controls, reaches Ready, presents 120 checked frames, and logs C plugin frame 1\nexpected-negative=baseline DirectInput8 succeeds twice, status remains Idle, and fresh logs contain no payload startup\n' \
      "$wine_bin" "$positive_dll_sha" "$baseline_dll_sha"
    cat "$workdir/artifacts-before.sha256"
  } >"$workdir/prepared.txt"
  printf 'DInput8 proxy PREPARED (no Wine or Windows process execution)\nworkdir=%s\n' "$workdir"
  printf 'run command: %q --run --workdir %q --prepared %q --wine %q\n' "$script" "$workdir" "$prepared" "$wine_bin"
  exit 0
fi

if [[ "$mode" == check-positive ]]; then
  check_positive_offline
  exit 0
fi
if [[ "$mode" == check-all ]]; then
  check_positive_offline
  check_missing_offline
  check_negative_offline
  check_preload_offline
  printf 'all offline cold-start evidence PASS\nworkdir=%s\n' "$workdir"
  exit 0
fi
if [[ "$mode" == check-early-positive ]]; then
  check_early_positive_offline "$workdir/early-positive"
  exit 0
fi
if [[ "$mode" == check-late-positive ]]; then
  check_late_positive_offline "$workdir/late-positive"
  exit 0
fi
if [[ "$mode" == check-late-reshade ]]; then
  check_late_reshade_offline "$workdir/late-reshade"
  exit 0
fi
if [[ "$mode" == check-late-baseline ]]; then
  check_late_baseline_offline "$workdir/late-baseline" 0
  exit 0
fi

if [[ "$mode" == run-early-positive || "$mode" == run-late-positive || "$mode" == run-late-reshade || "$mode" == run-late-baseline ]]; then
  validate_wayland_socket
  [[ -s "$workdir/baseline-payload.sha256" && -s "$workdir/late-static-before.sha256" ]] || {
    printf 'blocked: late C-only preparation metadata is missing\n' >&2; exit 2;
  }
  [[ -f "$workdir/baseline-payload/andromeda.dll" && ! -L "$workdir/baseline-payload/andromeda.dll" ]] || {
    printf 'blocked: immutable late baseline payload is missing\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$workdir/baseline-payload/andromeda.dll" | awk '{print $1}')" == "$late_baseline_payload_sha" ]] || {
    printf 'blocked: immutable late baseline payload changed\n' >&2; exit 2;
  }
  if [[ "$mode" != run-late-baseline ]]; then
    [[ -n "$late_payload_source" && "$late_payload_source" == /* ]] || {
      printf 'blocked: late positive cases require --late-payload ABS_DLL\n' >&2; exit 2;
    }
    late_payload_source=$(realpath -e "$late_payload_source")
    case "$late_payload_source" in "$target_root"/*) ;; *) printf 'blocked: late payload source escapes target root\n' >&2; exit 2 ;; esac
    [[ -f "$late_payload_source" && ! -L "$late_payload_source" ]] || {
      printf 'blocked: late payload source is not an owned regular file\n' >&2; exit 2;
    }
  else
    late_payload_source="$workdir/baseline-payload/andromeda.dll"
  fi
  case "$mode" in
    run-early-positive) late_case=early-positive ;;
    run-late-positive) late_case=late-positive ;;
    run-late-reshade) late_case=late-reshade ;;
    run-late-baseline) late_case=late-baseline ;;
  esac
  late_case_root="$workdir/$late_case"
  [[ -s "$late_case_root/dinput8.dll" && -s "$late_case_root/dinput8-host.exe" ]] || {
    printf 'blocked: late case is not prepared: %s\n' "$late_case_root" >&2; exit 2;
  }
  if [[ "$mode" == run-late-reshade ]]; then
    [[ -f "$late_case_root/dxgi.dll" && ! -L "$late_case_root/dxgi.dll" ]] || {
      printf 'blocked: late ReShade case proxy is missing\n' >&2; exit 2;
    }
    [[ "$(sha256sum "$late_case_root/dxgi.dll" | awk '{print $1}')" == "$late_reshade_sha" ]] || {
      printf 'blocked: late ReShade case proxy changed\n' >&2; exit 2;
    }
    cmp -- "$workdir/logs/reshade-ini-before.sha256" <(sha256sum "$late_case_root/ReShade.ini") || {
      printf 'blocked: staged ReShade INI differs from the prepared owned-config snapshot\n' >&2; exit 2;
    }
  fi
  [[ "$(realpath -e "$payload")" == "$payload" && -f "$payload" && ! -L "$payload" ]] || {
    printf 'blocked: prepared prefix payload is not an owned regular file\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$payload" | awk '{print $1}')" == "$late_baseline_payload_sha" ]] || {
    printf 'blocked: prepared prefix payload is not the archived pre-late candidate\n' >&2; exit 2;
  }
  late_payload_backup="$workdir/$late_case/andromeda.dll.before"
  [[ ! -e "$late_payload_backup" ]] || { printf 'blocked: late payload backup already exists\n' >&2; exit 2; }
  late_restore_payload() {
    if [[ -n "${late_payload_backup:-}" && -e "$late_payload_backup" ]]; then
      mv -T -- "$late_payload_backup" "$payload"
    fi
  }
  late_abort() { local rc=$1; late_restore_payload; exit "$rc"; }
  trap 'late_abort 130' INT
  trap 'late_abort 143' TERM
  trap 'rc=$?; late_restore_payload; exit "$rc"' EXIT
  cp -p -- "$payload" "$late_payload_backup"
  sha256sum "$late_payload_source" >"$late_case_root/late-payload-source-before.sha256"
  late_payload_tmp=$(mktemp "$config_root/loader/dev/.andromeda.dll.late.XXXXXX")
  cp -p -- "$late_payload_source" "$late_payload_tmp"
  [[ "$(sha256sum "$late_payload_tmp" | awk '{print $1}')" == "$(sha256sum "$late_payload_source" | awk '{print $1}')" ]] || {
    printf 'blocked: late payload temporary hash mismatch\n' >&2; exit 2;
  }
  mv -T -- "$late_payload_tmp" "$payload"
  clear_owned_logs "$late_case_root"
  status=0
  host_args=()
  [[ "$mode" == run-early-positive ]] || host_args+=(--late-activation)
  (
    cd "$late_case_root"
    env -u DISPLAY WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all \
      WINEDLLOVERRIDES='dinput8=n,b;dxgi=n,b;d3d11=n,b' \
      timeout --foreground 60s "$wine_bin" ./dinput8-host.exe "${host_args[@]}"
  ) >"$late_case_root/host.stdout.log" 2>&1 || status=$?
  printf '%s\n' "$status" >"$late_case_root/exit-status.txt"
  snapshot_owned_logs "$late_case_root"
  late_restore_payload
  late_payload_backup=
  cmp -- "$workdir/late-static-before.sha256" <(sha256sum "$plugin" "$config") || {
    printf 'late payload/plugin/config hashes changed after runtime\n' >&2; exit 2;
  }
  [[ "$(sha256sum "$payload" | awk '{print $1}')" == "$late_baseline_payload_sha" ]] || {
    printf 'late payload was not restored after runtime\n' >&2; exit 2;
  }
  cmp -- "$late_case_root/late-payload-source-before.sha256" <(sha256sum "$late_payload_source") || {
    printf 'late candidate payload source changed during runtime\n' >&2; exit 2;
  }
  cmp -- "$workdir/logs/global-entry-before.sha256" <(sha256sum "$global_entry") || {
    printf 'late runtime changed global Cargo artifact\n' >&2; exit 2;
  }
  if [[ "$mode" == run-early-positive ]]; then
    check_early_positive_offline "$late_case_root"
  elif [[ "$mode" == run-late-positive ]]; then
    check_late_positive_offline "$late_case_root"
  elif [[ "$mode" == run-late-reshade ]]; then
    cmp -- "$workdir/logs/reshade-source-before.sha256" <(sha256sum "$late_reshade_source") || {
      printf 'late ReShade source changed after runtime\n' >&2; exit 2;
    }
    check_late_reshade_offline "$late_case_root"
  else
    check_late_baseline_offline "$late_case_root"
  fi
  printf 'late DInput8 selected case PASS\ncase=%s\nworkdir=%s\n' "$late_case" "$workdir"
  exit 0
fi

validate_wayland_socket
[[ -s "$workdir/artifacts-before.sha256" ]] || { printf 'blocked: prepared artifact manifest missing\n' >&2; exit 2; }
cmp -- "$workdir/artifacts-before.sha256" <(hash_artifacts) || {
  printf 'blocked: prepared payload/plugin/config hash changed before runtime\n' >&2; exit 2;
}

if [[ "$mode" == run-negative ]]; then
  check_positive_offline
  case_names=(negative)
elif [[ "$mode" == run-cold-positive ]]; then
  case_names=(positive)
elif [[ "$mode" == run-missing-payload ]]; then
  case_names=(missing-payload)
elif [[ "$mode" == run-preload-mutant ]]; then
  case_names=(preload-mutant)
else
  case_names=(positive negative)
fi

missing_backup=
restore_missing_payload() {
  if [[ -n "$missing_backup" && -e "$missing_backup" ]]; then
    mv -- "$missing_backup" "$payload"
  fi
}
if [[ "$mode" == run-missing-payload ]]; then
  payload_real=$(realpath -e "$payload")
  [[ "$payload_real" == "$payload" && -f "$payload" && ! -L "$payload" ]] || {
    printf 'blocked: missing-payload source is not an owned regular file: %s\n' "$payload" >&2; exit 2;
  }
  case "$payload_real" in "$target_root"/*) ;; *) printf 'blocked: payload escapes target root\n' >&2; exit 2 ;; esac
  missing_backup="$workdir/missing-payload/andromeda.dll.backup"
  [[ ! -e "$missing_backup" ]] || { printf 'blocked: missing-payload backup already exists\n' >&2; exit 2; }
  trap 'exit 130' INT
  trap 'exit 143' TERM
  trap 'rc=$?; restore_missing_payload; exit "$rc"' EXIT
  mv -- "$payload" "$missing_backup"
fi

for case_name in "${case_names[@]}"; do
  case_root="$workdir/$case_name"
  [[ -s "$case_root/dinput8.dll" && -s "$case_root/dinput8-host.exe" ]] || {
    printf 'blocked: workdir is not prepared: %s\n' "$case_root" >&2; exit 2;
  }
  clear_owned_logs "$case_root"
  status=0
  args=()
  [[ "$case_name" == negative ]] && args+=(--expect-idle)
  [[ "$case_name" == missing-payload ]] && args+=(--expect-payload-missing)
  [[ "$case_name" == preload-mutant ]] && args+=(--preload-backend)
  (
    cd "$case_root"
    env -u DISPLAY WINEPREFIX="$prefix" WINEARCH=win64 WINEDEBUG=-all \
      WINEDLLOVERRIDES='dinput8=n,b;dxgi=n,b;d3d11=n,b' \
      timeout --foreground 60s "$wine_bin" ./dinput8-host.exe "${args[@]}"
  ) >"$case_root/host.stdout.log" 2>&1 || status=$?
  printf '%s\n' "$status" >"$case_root/exit-status.txt"
  snapshot_owned_logs "$case_root"
  if [[ "$mode" == run-missing-payload ]]; then
    restore_missing_payload
    missing_backup=
  fi
  cmp -- "$workdir/artifacts-before.sha256" <(hash_artifacts) || {
    printf 'blocked: payload/plugin/config hash changed after %s\n' "$case_name" >&2; exit 2;
  }
  if [[ "$case_name" == positive ]]; then
    check_positive_offline
  elif [[ "$case_name" == missing-payload ]]; then
    check_missing_offline
  elif [[ "$case_name" == preload-mutant ]]; then
    check_preload_offline
  else
    check_negative_offline
    [[ ! -e "$case_root/logs-after/Andromeda.log" && ! -e "$case_root/logs-after/Andromeda.Entry.log" ]] || {
      printf 'negative fresh logs show payload or entry startup\n' >&2; exit 1;
    }
    ! grep -R -F 'C plugin frame 1 completed' "$case_root/logs-after" >/dev/null 2>&1 || {
      printf 'negative fresh logs show a plugin callback\n' >&2; exit 1;
    }
  fi
done
case "$mode" in
  run) result_label='cold-positive and activation-disabled cases' ;;
  run-cold-positive) result_label='cold-positive case' ;;
  run-missing-payload) result_label='missing-payload case' ;;
  run-negative) result_label='activation-disabled case' ;;
  run-preload-mutant) result_label='preload-mutant case' ;;
  *) result_label='selected runtime cases' ;;
esac
printf 'DInput8 proxy %s PASS\nworkdir=%s\n' "$result_label" "$workdir"
