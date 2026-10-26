#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
target=x86_64-pc-windows-gnu
out="${ANDROMEDA_THUNK_REFERENCE_OUT:-$root/target/early-launch-loader/thunk-reference.final}"
mkdir -p "$out"

for command in cargo python3 x86_64-w64-mingw32-as x86_64-w64-mingw32-objcopy x86_64-w64-mingw32-objdump x86_64-w64-mingw32-gcc wine wineboot winepath timeout; do
  command -v "$command" >/dev/null
done
rustup target list --installed | grep -Fx "$target" >/dev/null

prefix="${ANDROMEDA_THUNK_REFERENCE_WINEPREFIX:-$out/wineprefix-reference}"
export WINEPREFIX="$prefix"
export WINEARCH=win64
export WINEDEBUG=-all
wineboot -u >"$out/wineboot.log" 2>&1

build_json="$out/rust-build.json"
dump_log="$out/rust-dump.log"
test_exe=$(cargo test \
  -p andromeda-entry \
  --target "$target" \
  --no-default-features \
  --features loader \
  --lib \
  loader::thunk::tests::dump_thunk_reference_fixture \
  --no-run \
  --message-format=json >"$build_json" && \
  python3 - "$build_json" <<'PY'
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
        break
PY
)
test_exe=${test_exe##*$'\n'}
test -f "$test_exe"

test_exe_win=$(winepath -w "$test_exe")
export ANDROMEDA_THUNK_REFERENCE_DUMP=1
wine "$test_exe_win" \
  --exact \
  loader::thunk::tests::dump_thunk_reference_fixture \
  --nocapture >"$dump_log" 2>&1

python3 "$root/andromeda-entry/tests/loader-reference/reference.py" \
  --dump-log "$dump_log" \
  --work "$out"

mutant_log="$out/mutant-gpr-store.log"
if python3 "$root/andromeda-entry/tests/loader-reference/reference.py" \
  --dump-log "$dump_log" \
  --work "$out/mutant-gpr-store" \
  --mutate-gpr-store >"$mutant_log" 2>&1; then
  echo "thunk reference mutant unexpectedly matched" >&2
  exit 1
fi
grep -Fq "first_difference=" "$mutant_log"
printf '%s\n' "entry thunk reference mutant: PASS (copied-dump GPR displacement mutation was detected)"

harness="$out/state_harness.exe"
x86_64-w64-mingw32-gcc \
  -O2 -Wall -Wextra -Werror -static \
  -o "$harness" \
  "$root/andromeda-entry/tests/loader-reference/state_harness.c" \
  "$root/andromeda-entry/tests/loader-reference/state_harness.S"
harness_win=$(winepath -w "$harness")
blob_win=$(winepath -w "$out/thunk_rust.bin")
state_log="$out/state-preservation.log"
timeout --foreground 120s wine "$harness_win" "$blob_win" >"$state_log" 2>&1
grep -Fq "STATE_PRESERVATION_PASS callbacks=4 caller_abi=nonvol8+fxrstor gprs=16 flags_mask=0xcd5 x87_active=2 xmm=6 avx_ymm=6 xsave_mask=" "$state_log"
grep -F "STATE_PRESERVATION_PASS" "$state_log"

state_mutant_log="$out/state-preservation-mutant.log"
if timeout --foreground 120s wine "$harness_win" "$blob_win" --mutate-gpr-restore >"$state_mutant_log" 2>&1; then
  echo "state-preservation mutant unexpectedly passed" >&2
  exit 1
fi
grep -Fq "STATE_MUTANT mutation=restore_rax_destination" "$state_mutant_log"
grep -Fq "STATE_PRESERVATION_FAIL gpr=rax" "$state_mutant_log"
printf '%s\n' "state-preservation mutant: PASS (valid GPR-restore mutation failed the preservation assertion)"

echo "entry thunk reference: PASS (dump-only Rust unit under Wine matches independent GAS bytes)"
