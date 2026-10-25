#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HERE="$ROOT/scripts/native-hook-fixtures"
OUT="$ROOT/target/ffxiv-api-verification/generic-hook-native"
EVIDENCE="$ROOT/.slim/deepwork/full-ffxiv-api/generic-hook-native-evidence.md"

for command in cargo rustfmt x86_64-w64-mingw32-gcc wine winepath; do
  command -v "$command" >/dev/null || { echo "missing prerequisite: $command" >&2; exit 1; }
done
for target in x86_64-pc-windows-gnu x86_64-pc-windows-msvc; do
  rustup target list --installed | grep -qx "$target" || {
    echo "missing prerequisite: $target" >&2
    exit 1
  }
done

mkdir -p "$OUT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

rustfmt --edition 2024 --check "$ROOT/andromeda-common/tests/generic_hooks.rs"

for build in 1 2; do
  x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror -static-libgcc -DFIXTURE_BUILD="$build" \
    "$HERE/fixture.c" "$HERE/markers.S" -o "$OUT/native-hook-$build.dll"
done
test -s "$OUT/native-hook-1.dll"
test -s "$OUT/native-hook-2.dll"
sha256sum "$OUT/native-hook-1.dll" "$OUT/native-hook-2.dll" | tee "$OUT/fingerprints.txt"
sha256sum "$OUT/native-hook-1.dll" | cut -d' ' -f1 > "$OUT/sha-1"
sha256sum "$OUT/native-hook-2.dll" | cut -d' ' -f1 > "$OUT/sha-2"
test "$(cat "$OUT/sha-1")" != "$(cat "$OUT/sha-2")"

TEST_LOG="$OUT/gnu-wine.log"
GENERIC_HOOK_FIXTURE_DIR="$(winepath -w "$OUT")" \
  CARGO_TARGET_DIR="$OUT/cargo-target" \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine \
  env -u GENERIC_HOOK_TEST_SKIP_ENABLE \
  cargo test --offline -p andromeda-common --target x86_64-pc-windows-gnu --test generic_hooks \
    two_dll_min_hook_native_execution -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$TEST_LOG"
grep -Fq 'test two_dll_min_hook_native_execution ... ok' "$TEST_LOG"
grep -Eq 'test result: ok\. +1 passed; +0 failed' "$TEST_LOG"

MUTANT_LOG="$OUT/gnu-wine-skip-enable-mutant.log"
set +e
GENERIC_HOOK_FIXTURE_DIR="$(winepath -w "$OUT")" \
  CARGO_TARGET_DIR="$OUT/cargo-target" \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine \
  GENERIC_HOOK_TEST_SKIP_ENABLE=1 \
  cargo test --offline -p andromeda-common --target x86_64-pc-windows-gnu --test generic_hooks \
    two_dll_min_hook_native_execution -- --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$MUTANT_LOG"
mutant_status=${PIPESTATUS[0]}
set -e
test "$mutant_status" -ne 0
grep -Fq 'running 1 test' "$MUTANT_LOG"
grep -Eq 'test result: FAILED\. +0 passed; +1 failed' "$MUTANT_LOG"

MSVC_LOG="$OUT/msvc-tests-check.log"
CARGO_TARGET_DIR="$OUT/cargo-target" \
  cargo check --offline -p andromeda-common --target x86_64-pc-windows-msvc --tests 2>&1 | tee "$MSVC_LOG"
grep -Fq 'Finished' "$MSVC_LOG"

cat > "$EVIDENCE" <<EOF
Verified conclusion: the game-neutral generic installer executed real MinHook direct and virtual hooks against two independently loaded DLLs with distinct SHA-256 fingerprints; native entry calls reached typed detours, typed originals, policy counters, cancellation, explicit teardown, and failed-resident replacement rejection.

- Exact GNU/Wine integration test: one ignored test executed and passed.
- Skip-enable mutant: executed the same exact test and failed as expected (not a skipped installation false positive).
- MSVC --tests compile check: passed.
- C fixture ABI compile: two DLLs built with -Wall -Wextra -Werror.
- Test count: 1 passed, 0 failed, 0 silently skipped.
- Native assertions: both builds exercised direct and virtual native entries, typed originals, policy counters, cancellation original-only fallback, explicit teardown, caller-drop retention, and failed-resident replacement rejection. Disable/enable/skip-install behavior is covered by result assertions.
- Support limits: this is independent C ABI/MinHook evidence only; it makes no live-game correctness or safe-unload claim. Default MinHook teardown remains failed-resident because no entry-quiescence proof is supplied.
- Source commands:
  - x86_64-w64-mingw32-gcc -shared -O2 -Wall -Wextra -Werror -static-libgcc -DFIXTURE_BUILD=1/2 fixture.c markers.S
  - cargo test --offline -p andromeda-common --target x86_64-pc-windows-gnu --test generic_hooks two_dll_min_hook_native_execution -- --ignored --exact --nocapture --test-threads=1
  - GENERIC_HOOK_TEST_SKIP_ENABLE=1 cargo test --offline -p andromeda-common --target x86_64-pc-windows-gnu --test generic_hooks two_dll_min_hook_native_execution -- --ignored --exact --nocapture --test-threads=1 (expected failure)
  - cargo check --offline -p andromeda-common --target x86_64-pc-windows-msvc --tests
- Output directory: $OUT
- Fingerprints:
EOF
sed 's/^/- /' "$OUT/fingerprints.txt" >> "$EVIDENCE"
