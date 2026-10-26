#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
launcher="$root/andromeda-entry/scripts/andromeda-launch.py"
target=x86_64-pc-windows-gnu
mode=prepare
bundle=
reuse_run=
umu_runtime=
umu_proton=
umu_data=
loader=
bootstrap=
game_id=
store=
workdir=
artifact_parent=$root/target/launcher-handoff/umu-followup

while [[ $# -gt 0 ]]; do
  case "$1" in
    --run) mode=run ;;
    --prepared|--reuse-run|--umu|--umu-proton|--umu-data|--loader|--bootstrap|--game-id|--store|--workdir)
      option=$1
      shift
      [[ $# -gt 0 ]] || { printf '%s requires a value\n' "$option" >&2; exit 2; }
      case "$option" in
        --prepared) bundle=$1 ;;
        --reuse-run) reuse_run=$1 ;;
        --umu) umu_runtime=$1 ;;
        --umu-proton) umu_proton=$1 ;;
        --umu-data) umu_data=$1 ;;
        --loader) loader=$1 ;;
        --bootstrap) bootstrap=$1 ;;
        --game-id) game_id=$1 ;;
        --store) store=$1 ;;
        --workdir) workdir=$1 ;;
      esac
      ;;
    *)
      printf 'usage: %s [--run] --prepared ABS_BUNDLE --reuse-run ABS_RUN --umu ABS_UMU --umu-proton ABS_DIR --umu-data ABS_DIR --loader ABS_EXE --bootstrap ABS_DLL --game-id ID [--store STORE] [--workdir ABS_DIR]\n' "$0" >&2
      exit 2
      ;;
  esac
  shift
done

for value_name in bundle reuse_run umu_runtime umu_proton umu_data loader bootstrap game_id; do
  [[ -n "${!value_name}" ]] || { printf 'blocked: missing required option for %s\n' "$value_name" >&2; exit 2; }
done
[[ "$bundle" == /* && -d "$bundle" ]] || { printf 'blocked: prepared bundle must be an existing absolute directory\n' >&2; exit 2; }
case "$bundle" in
  "$root/target/early-launch-loader/parent-negative-final/run."*) ;;
  *) printf 'blocked: prepared bundle is outside the approved fixture root\n' >&2; exit 2 ;;
esac
[[ "$reuse_run" == /* && -d "$reuse_run" ]] || { printf 'blocked: reuse run must be an existing absolute directory\n' >&2; exit 2; }
case "$reuse_run" in
  "$root/target/launcher-handoff/integration/run."*) ;;
  *) printf 'blocked: reuse run is outside the approved integration root\n' >&2; exit 2 ;;
esac
for selected in "$umu_runtime" "$loader" "$bootstrap"; do
  [[ "$selected" == /* && -f "$selected" && -x "$selected" || "$selected" == "$bootstrap" && -f "$selected" ]] || {
    printf 'blocked: selected loader/runtime path is missing: %s\n' "$selected" >&2
    exit 2
  }
done
[[ "$umu_proton" == /* && -d "$umu_proton" && "$umu_data" == /* && -d "$umu_data" ]] || {
  printf 'blocked: selected UMU paths must be existing absolute paths\n' >&2
  exit 2
}
[[ -f "$launcher" ]] || { printf 'blocked: launcher adapter is missing\n' >&2; exit 2; }
for command in awk cat cmp cp date diff env find grep mkdir mktemp python3 readlink rustup sha256sum stat strings tail timeout wc x86_64-w64-mingw32-gcc; do
  command -v "$command" >/dev/null
done
rustup target list --installed | grep -Fx "$target" >/dev/null || {
  printf 'blocked: required Rust target is not installed; no rustup installation attempted\n' >&2
  exit 2
}

shopt -s nullglob
config_candidates=( "$bundle/positive/prefix/drive_c/users"/*/AppData/Roaming/Andromeda/andromeda_config.json )
[[ ${#config_candidates[@]} -eq 1 ]] || { printf 'blocked: prepared bundle fixture config is ambiguous\n' >&2; exit 2; }
config_path=${config_candidates[0]}
if ! python3 - "$config_path" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    config = json.load(stream)
if config.get("latestVersion") != "fixture" or config.get("devBuild") is not True:
    raise SystemExit(1)
PY
then
  printf 'blocked: prepared bundle config is not the fixture config\n' >&2
  exit 2
fi
payload="${config_path%/andromeda_config.json}/loader/dev/andromeda.dll"
[[ -s "$payload" ]] || { printf 'blocked: prepared bundle payload is missing\n' >&2; exit 2; }

prefix="$reuse_run/umu-compat/pfx"
for required in "$reuse_run/selected-runtimes.log" "$reuse_run/umu-compat" "$prefix/system.reg" "$prefix/user.reg" "$prefix/userdef.reg" "$prefix/dosdevices/z:" "$prefix/drive_c/windows/system32" \
  "$prefix/version" "$prefix/drive_c/users/steamuser/AppData/Roaming/Andromeda/andromeda_config.json" "$prefix/drive_c/users/steamuser/AppData/Roaming/Andromeda/loader/dev/andromeda.dll"; do
  [[ -e "$required" || -L "$required" ]] || { printf 'blocked: reuse UMU prefix is missing an owned fixture path: %s\n' "$required" >&2; exit 2; }
done
[[ "$(cat "$prefix/version")" == 'UMU-Proton-9.0-4e' ]] || { printf 'blocked: reuse prefix has an unexpected UMU-Proton version\n' >&2; exit 2; }
[[ "$(readlink "$prefix/dosdevices/z:")" == '/' ]] || { printf 'blocked: reuse prefix does not expose the controlled host namespace at z:\n' >&2; exit 2; }
python3 - "$prefix/drive_c/users/steamuser/AppData/Roaming/Andromeda/andromeda_config.json" <<'PY'
import json
import sys
with open(sys.argv[1], encoding="utf-8") as stream:
    config = json.load(stream)
if config.get("latestVersion") != "fixture" or config.get("devBuild") is not True:
    raise SystemExit(1)
PY

umu_root="$umu_data/umu"
runtime_root="$umu_root/steamrt3"
umu_required=("$umu_proton/proton" "$umu_proton/version" "$umu_proton/toolmanifest.vdf" "$umu_proton/files/bin/wineserver" "$runtime_root/.installed.ok" "$runtime_root/_v2-entry-point" "$runtime_root/umu" "$runtime_root/VERSIONS.txt" "$runtime_root/pressure-vessel/bin/pressure-vessel-wrap" "$umu_root/umu-shim")
for selected in "${umu_required[@]}"; do [[ -f "$selected" ]] || { printf 'blocked: UMU readiness marker missing: %s\n' "$selected" >&2; exit 2; }; done
for selected in "$umu_proton/proton" "$umu_proton/files/bin/wineserver" "$runtime_root/_v2-entry-point" "$runtime_root/umu" "$runtime_root/pressure-vessel/bin/pressure-vessel-wrap" "$umu_root/umu-shim"; do [[ -x "$selected" ]] || { printf 'blocked: UMU readiness executable missing: %s\n' "$selected" >&2; exit 2; }; done
sniper_platforms=( "$runtime_root"/sniper_platform_* )
[[ ${#sniper_platforms[@]} -gt 0 ]] || { printf 'blocked: UMU sniper platform marker missing\n' >&2; exit 2; }
grep -E '"require_tool_appid"[[:space:]]+"1628350"' "$umu_proton/toolmanifest.vdf" >/dev/null || { printf 'blocked: UMU Proton toolmanifest does not require steamrt3\n' >&2; exit 2; }

if [[ -n "$workdir" ]]; then
  [[ "$workdir" == /* && -d "$workdir" ]] || { printf 'blocked: --workdir must be an existing absolute directory\n' >&2; exit 2; }
  case "$workdir" in
    "$root/target/launcher-handoff/umu-followup/run."*) ;;
    *) printf 'blocked: workdir is outside the UMU follow-up evidence root\n' >&2; exit 2 ;;
  esac
  work=$workdir
else
  mkdir -p "$artifact_parent"
  work=$(mktemp -d -p "$artifact_parent" run.XXXXXX)
fi
printf 'umu lifecycle workdir: %s\n' "$work"

fixture_dir="$work/generic fixture path-雪"
mkdir -p "$fixture_dir"
child="$fixture_dir/generic-child-lifecycle.exe"
if [[ ! -s "$child" ]]; then
  x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -O2 -DFIXTURE_LIFECYCLE_DELAY_MS=1000 \
    -fno-stack-protector -fno-asynchronous-unwind-tables -nostartfiles \
    -Wl,-e,fixture_entry -Wl,--subsystem,console -I"$root/andromeda-entry/include" \
    -o "$child" "$root/andromeda-entry/tests/loader/child_fixture.c" \
    >"$work/build-child.log" 2>&1
fi
[[ -s "$child" ]] || { printf 'blocked: lifecycle child build produced no executable\n' >&2; exit 1; }
strings -a "$child" | grep -F 'child-completed exit=23' >/dev/null || { printf 'blocked: lifecycle child lacks completion marker\n' >&2; exit 1; }
[[ -s "$fixture_dir/andromeda-loader.exe" ]] || cp "$loader" "$fixture_dir/andromeda-loader.exe"
[[ -s "$fixture_dir/andromeda_entry.dll" ]] || cp "$bootstrap" "$fixture_dir/andromeda_entry.dll"
loader_stage="$fixture_dir/andromeda-loader.exe"
bootstrap_stage="$fixture_dir/andromeda_entry.dll"
strings -a "$loader_stage" | grep -F -- '--unix-paths' >/dev/null || { printf 'blocked: selected loader does not advertise --unix-paths\n' >&2; exit 2; }

metadata="$work/selected-runtime.log"
runtime_files=("$umu_proton/proton" "$umu_proton/version" "$umu_proton/toolmanifest.vdf" "$umu_proton/files/bin/wineserver" "$runtime_root/_v2-entry-point" "$runtime_root/umu" "$runtime_root/.installed.ok" "$runtime_root/VERSIONS.txt" "$umu_root/umu-shim")
hash_runtime() { local output=$1; : >"$output"; shift; local selected; for selected in "$@"; do sha256sum "$selected" >>"$output"; done; }
{
  printf 'bundle=%s\nreuse-run=%s\nwork=%s\numu=%s\numu-proton=%s\numu-data=%s\nprefix=%s\nloader=%s\nbootstrap=%s\nchild=%s\n' "$bundle" "$reuse_run" "$work" "$umu_runtime" "$umu_proton" "$umu_data" "$prefix" "$loader_stage" "$bootstrap_stage" "$child"
  printf 'umu-version='; cat "$umu_proton/version"
  sha256sum "$root/andromeda-entry/tests/loader/child_fixture.c"
  sha256sum "$loader" "$bootstrap" "$child"
} >"$metadata"
hash_runtime "$work/runtime-before.sha256" "${runtime_files[@]}"

cat >"$work/prepared.txt" <<EOF
mode=$mode
workdir=$work
prefix=$prefix
loader=$loader_stage
bootstrap=$bootstrap_stage
child=$child
expected-status=23
expected-proof-last=child-completed exit=23
EOF

if [[ "$mode" == prepare ]]; then
  printf 'prepared workdir=%s\n' "$work"
  printf 'prepared command: %q %q --backend umu --runtime %q --loader %q --bootstrap %q --prefix %q --proton %q --umu-data %q --game-id %q --verb runinprefix --cwd %q --timeout-ms 30000 -- %q [opaque fixture args]\n' \
    python3 "$launcher" "$umu_runtime" "$loader_stage" "$bootstrap_stage" "$prefix" "$umu_proton" "$umu_data" "$game_id" "$fixture_dir" "$child"
  printf 'umu lifecycle: PREPARED (no UMU/Wine process, provisioning, or child launch)\n'
  exit 0
fi

proof="$work/umu-lifecycle.proof"
expected_proof="$work/expected-proof"
proof_at_return="$work/umu-lifecycle.proof.at-return"
log="$work/umu-lifecycle.log"
: >"$proof"
printf '%s\n' \
  'payload-entry count=1' \
  'payload-ready-event=1' \
  'child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1' \
  'child-completed exit=23' >"$expected_proof"
proof_win=${proof#/}
proof_win="Z:\\${proof_win//\//\\}"
event_name="Local\\AndromedaUmuLifecycle-$$-$(date +%s%N)"
start_ns=$(date +%s%N)
launcher_args=(
  --backend umu --runtime "$umu_runtime"
  --loader "$loader_stage" --bootstrap "$bootstrap_stage"
  --prefix "$prefix" --proton "$umu_proton" --umu-data "$umu_data"
  --game-id "$game_id" --verb runinprefix --cwd "$fixture_dir" --timeout-ms 30000
)
if [[ -n "$store" ]]; then
  launcher_args+=(--store "$store")
fi
launcher_args+=(
  -- "$child" 'opaque arg with spaces' 'opaque"quote' 'opaque\\slash\\' '' '%opaque%'
)
set +e
env -u SteamGameId -u SteamAppId -u SteamOverlayGameId \
  ANDROMEDA_FIXTURE_PROOF="$proof_win" ANDROMEDA_FIXTURE_READY_EVENT="$event_name" \
  APPDATA='C:\\users\\steamuser\\AppData\\Roaming' PROTONFIXES_DISABLE=1 WINEDEBUG=+loaddll,+seh \
  timeout --foreground 120s python3 "$launcher" "${launcher_args[@]}" \
  >"$log" 2>&1
status=$?
set -e
end_ns=$(date +%s%N)
# Preserve the proof exactly as observed at frontend return. All assertions use
# this snapshot, never the live proof file after runtime cleanup or mutation.
cp -- "$proof" "$proof_at_return"
elapsed_ms=$(( (end_ns - start_ns) / 1000000 ))
hash_runtime "$work/runtime-after.sha256" "${runtime_files[@]}"

proof_ok=0
if [[ $status -eq 23 && $elapsed_ms -ge 1000 ]] && cmp -s "$expected_proof" "$proof_at_return"; then
  proof_ok=1
fi
cleanup_log="$work/wineserver-cleanup.log"
umu_wineserver="$umu_proton/files/bin/wineserver"
set +e
timeout --foreground 20s env WINEPREFIX="$prefix" "$umu_wineserver" -k >"$cleanup_log" 2>&1
cleanup_status=$?
set -e
printf 'status=%s elapsed-ms=%s proof-ok=%s cleanup-status=%s\n' "$status" "$elapsed_ms" "$proof_ok" "$cleanup_status" >>"$work/result.txt"
if [[ $status -eq 23 && $proof_ok -eq 1 ]] && diff -u "$work/runtime-before.sha256" "$work/runtime-after.sha256" >"$work/runtime-state.diff"; then
  printf 'umu lifecycle: PASS (status 23, elapsed-ms=%s, ordered completion proof; artifacts=%s)\n' "$elapsed_ms" "$work"
else
  diff -u "$work/runtime-before.sha256" "$work/runtime-after.sha256" >"$work/runtime-state.diff" || true
  printf 'umu lifecycle: FAIL (status=%s elapsed-ms=%s proof-ok=%s; log=%s proof-at-return=%s live-proof=%s artifacts=%s)\n' "$status" "$elapsed_ms" "$proof_ok" "$log" "$proof_at_return" "$proof" "$work" >&2
  exit 1
fi
