#!/usr/bin/env bash
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
OUT="$ROOT/target/ffxiv-api-verification/ffxiv-clock-example"
FIXTURE_SRC="$ROOT/scripts/ffxiv-api-fixtures/factory"
PLUGIN_SRC="$ROOT/examples/plugins/ffxiv-clock/plugin.c"
SCHEMA_HELPER="$ROOT/examples/plugins/ffxiv-clock/generate_schema.py"
SCHEMA_INVENTORY="$ROOT/scripts/ffxiv-api-coverage/c-api-inventory.json"
SCHEMA_HEADER="$OUT/ffxiv_clock_schema.h"
HEADER="$ROOT/andromeda-abi/include"
WIN_TARGET=x86_64-pc-windows-gnu
CC=x86_64-w64-mingw32-gcc
WINE=${WINE:-wine}

need() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "missing prerequisite: $1" >&2
    exit 1
  }
}

for command in cargo rustfmt python3 "$CC" "$WINE" winepath sha256sum; do
  need "$command"
done
rustup target list --installed | grep -qx "$WIN_TARGET" || {
  echo "missing prerequisite: $WIN_TARGET target" >&2
  exit 1
}
[[ -f "$PLUGIN_SRC" ]] || {
  echo "missing prerequisite: $PLUGIN_SRC (designer plugin is not present)" >&2
  exit 1
}
[[ -f "$SCHEMA_HELPER" && -f "$SCHEMA_INVENTORY" ]] || {
  echo "missing schema helper or authoritative C API inventory" >&2
  exit 1
}

# This lane owns a separate build tree. It deliberately neither removes nor
# reuses the positive factory cache owned by scripts/ffxiv-api-fixtures/factory.
mkdir -p "$OUT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

rustfmt --edition 2024 --check \
  "$ROOT/andromeda-adapter-ffxiv/src/clock_example_tests.rs" \
  "$ROOT/andromeda-adapter-ffxiv/src/lib.rs"

python3 "$SCHEMA_HELPER" "$SCHEMA_INVENTORY" "$SCHEMA_HEADER"

for build in 1 2; do
  "$CC" -shared -O2 -static-libgcc -DFIXTURE_BUILD="$build" \
    "$FIXTURE_SRC/fixture.c" "$FIXTURE_SRC/markers.S" \
    -o "$OUT/factory-$build.dll"
done

"$CC" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc -I"$HEADER" \
  -I"$ROOT/andromeda-ffxiv-api/include" -I"$OUT" \
  "$PLUGIN_SRC" -o "$OUT/andromeda_ffxiv_clock.dll"

test -s "$OUT/factory-1.dll"
test -s "$OUT/factory-2.dll"
test -s "$OUT/andromeda_ffxiv_clock.dll"
sha256sum "$OUT/factory-1.dll" "$OUT/factory-2.dll" "$OUT/andromeda_ffxiv_clock.dll" \
  | tee "$OUT/digests.txt"
test "$(sha256sum "$OUT/factory-1.dll" | cut -d' ' -f1)" != \
  "$(sha256sum "$OUT/factory-2.dll" | cut -d' ' -f1)"

TEST_LOG="$OUT/gnu-wine.log"
FFXIV_FACTORY_FIXTURE_DIR="$(winepath -w "$OUT")" \
FFXIV_CLOCK_PLUGIN_DLL="$(winepath -w "$OUT/andromeda_ffxiv_clock.dll")" \
CARGO_TARGET_DIR="$OUT/cargo-target" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$WINE" \
cargo test --offline -p andromeda-adapter-ffxiv --target "$WIN_TARGET" --lib \
  clock_example_tests::compiled_clock_dll_uses_real_factory_and_fails_closed -- \
  --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$TEST_LOG"
grep -Fq 'test clock_example_tests::compiled_clock_dll_uses_real_factory_and_fails_closed ... ok' "$TEST_LOG"
grep -Eq 'test result: ok\. +1 passed; +0 failed' "$TEST_LOG"
if grep -Eq 'test result: ok\. +0 passed;|running 0 tests' "$TEST_LOG"; then
  echo "clock verification did not execute its required ignored test" >&2
  exit 1
fi

# MSVC is a compile-only check when an existing target is available. No MSVC
# C compiler or DLL execution claim is made by this script.
if rustup target list --installed | grep -qx 'x86_64-pc-windows-msvc'; then
  MSVC_LOG="$OUT/msvc-check.log"
  CARGO_TARGET_DIR="$OUT/cargo-target" cargo check --offline -p andromeda-adapter-ffxiv \
    --target x86_64-pc-windows-msvc --tests 2>&1 | tee "$MSVC_LOG"
  grep -Fq 'Finished' "$MSVC_LOG"
else
  echo 'MSVC Rust target unavailable; skipped optional MSVC compile check' | tee "$OUT/msvc-check.log"
fi

MUTANT_SRC="$OUT/plugin-mutant.c"
if python3 - "$PLUGIN_SRC" "$MUTANT_SRC" <<'PY'
import re
import sys

source = open(sys.argv[1], encoding="utf-8").read()
mutant, count = re.subn(
    r"status = andromeda_ffxiv_m_[^(]+\([^;]+;",
    "status = AN_STATUS_FAULT; /* mutation: bypass generated GetMacroTime */",
    source,
    count=1,
    flags=re.S,
)
if count != 1:
    raise SystemExit(1)
open(sys.argv[2], "w", encoding="utf-8").write(mutant)
PY
then
  "$CC" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc -I"$HEADER" \
    -I"$ROOT/andromeda-ffxiv-api/include" -I"$OUT" "$MUTANT_SRC" \
    -o "$OUT/andromeda_ffxiv_clock_mutant.dll"
  MUTANT_LOG="$OUT/mutant.log"
  if FFXIV_FACTORY_FIXTURE_DIR="$(winepath -w "$OUT")" \
    FFXIV_CLOCK_PLUGIN_DLL="$(winepath -w "$OUT/andromeda_ffxiv_clock_mutant.dll")" \
    CARGO_TARGET_DIR="$OUT/cargo-target" \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$WINE" \
    cargo test --offline -p andromeda-adapter-ffxiv --target "$WIN_TARGET" --lib \
      clock_example_tests::compiled_clock_dll_uses_real_factory_and_fails_closed -- \
      --ignored --exact --nocapture --test-threads=1 >"$MUTANT_LOG" 2>&1; then
    echo 'mutant DLL unexpectedly passed the positive clock assertions' >&2
    cat "$MUTANT_LOG" >&2
    exit 1
  fi
  grep -Fq 'clock label' "$MUTANT_LOG"
  echo 'mutant DLL positive-assertion check: failed as expected' | tee -a "$MUTANT_LOG"
else
  echo 'mutant DLL positive-assertion check: not run (generated-copy call shape was not identified)' \
    | tee "$OUT/mutant.log"
fi
echo "FFXIV clock example verification passed; artifacts are under $OUT"
