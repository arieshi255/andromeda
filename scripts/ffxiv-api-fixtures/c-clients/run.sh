#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HERE="$ROOT/scripts/ffxiv-api-fixtures/c-clients"
OUT="${FFXIV_C_CLIENT_OUT:-$ROOT/target/ffxiv-api-verification/c-api-clients}"
EVIDENCE="$ROOT/.slim/deepwork/full-ffxiv-api/c-api-clients.md"

for command in cargo rustfmt x86_64-w64-mingw32-gcc x86_64-w64-mingw32-g++ wine winepath sha256sum; do
  command -v "$command" >/dev/null || { echo "missing prerequisite: $command" >&2; exit 1; }
done
for target in x86_64-pc-windows-gnu x86_64-pc-windows-msvc; do
  rustup target list --installed | grep -qx "$target" || {
    echo "missing prerequisite: $target target" >&2
    exit 1
  }
done

mkdir -p "$OUT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

rustfmt --edition 2024 --check \
  "$ROOT/andromeda-adapter-ffxiv/src/c_api_client_tests.rs" \
  "$ROOT/andromeda-adapter-ffxiv/src/factory_runtime_tests.rs"

# The factory source is intentionally read from the published fixture lane but
# every binary is emitted below this lane's private output directory.
for build in 1 2; do
  x86_64-w64-mingw32-gcc -shared -O2 -static-libgcc -DFIXTURE_BUILD="$build" \
    "$ROOT/scripts/ffxiv-api-fixtures/factory/fixture.c" \
    "$ROOT/scripts/ffxiv-api-fixtures/factory/markers.S" \
    -o "$OUT/factory-$build.dll"
done

INCLUDES=("-I$ROOT/andromeda-abi/include" "-I$ROOT/andromeda-ffxiv-api/include")
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -static-libgcc \
  "${INCLUDES[@]}" "$HERE/client.c" -o "$OUT/client-c.dll"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -O2 -static-libgcc \
  -DANDROMEDA_C_CLIENT_SKIP_GENERATED_INVOKE "${INCLUDES[@]}" "$HERE/client.c" -o "$OUT/client-c-mutant.dll"
x86_64-w64-mingw32-g++ -std=c++17 -Wall -Wextra -Werror -shared -O2 -static-libgcc -static-libstdc++ \
  "${INCLUDES[@]}" "$HERE/client.cpp" -o "$OUT/client-cpp.dll"

test -s "$OUT/factory-1.dll"
test -s "$OUT/factory-2.dll"
test -s "$OUT/client-c.dll"
test -s "$OUT/client-c-mutant.dll"
test -s "$OUT/client-cpp.dll"
sha256sum "$OUT/factory-1.dll" "$OUT/factory-2.dll" "$OUT/client-c.dll" "$OUT/client-c-mutant.dll" "$OUT/client-cpp.dll" \
  | tee "$OUT/fingerprints.txt"
test "$(sha256sum "$OUT/factory-1.dll" | cut -d' ' -f1)" != "$(sha256sum "$OUT/factory-2.dll" | cut -d' ' -f1)"

WINE_DIR="$(winepath -w "$OUT")"
TEST_LOG="$OUT/gnu-wine.log"
FFXIV_FACTORY_FIXTURE_DIR="$WINE_DIR" \
  CARGO_TARGET_DIR="$OUT/cargo-target" \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine \
  cargo test --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-gnu --lib \
    c_api_client_tests::windows::c_and_cpp_clients_execute_factory_profiles -- \
    --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$TEST_LOG"
grep -Fq 'test c_api_client_tests::windows::c_and_cpp_clients_execute_factory_profiles ... ok' "$TEST_LOG"
grep -Eq 'test result: ok\. +1 passed; +0 failed' "$TEST_LOG"

MUTANT_LOG="$OUT/mutant.log"
set +e
FFXIV_C_CLIENT_MUTANT=1 FFXIV_FACTORY_FIXTURE_DIR="$WINE_DIR" \
  CARGO_TARGET_DIR="$OUT/cargo-target" \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine \
  cargo test --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-gnu --lib \
    c_api_client_tests::windows::c_and_cpp_clients_execute_factory_profiles -- \
    --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$MUTANT_LOG"
MUTANT_STATUS=${PIPESTATUS[0]}
set -e
test "$MUTANT_STATUS" -ne 0
grep -Fq 'C11 client failed to run' "$MUTANT_LOG"

MSVC_LOG="$OUT/msvc-metadata.log"
CARGO_TARGET_DIR="$OUT/cargo-target" \
  cargo check --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-msvc --tests 2>&1 | tee "$MSVC_LOG"
grep -Fq 'Finished' "$MSVC_LOG"

if command -v cl.exe >/dev/null; then
  MSVC_C_STATUS="cl.exe available; C/C++ metadata compile not attempted (no configured MSVC environment claim)"
elif command -v clang-cl >/dev/null; then
  if clang-cl /nologo /std:c11 /W4 /WX /c \
      "/I$ROOT/andromeda-abi/include" "/I$ROOT/andromeda-ffxiv-api/include" \
      "$HERE/client.c" "/Fo$OUT/client-c-msvc.obj" \
      && clang-cl /nologo /std:c++17 /W4 /WX /c \
      "/I$ROOT/andromeda-abi/include" "/I$ROOT/andromeda-ffxiv-api/include" \
      "$HERE/client.cpp" "/Fo$OUT/client-cpp-msvc.obj"; then
    MSVC_C_STATUS="clang-cl C/C++ wire compilation passed; execution not attempted"
  else
    MSVC_C_STATUS="clang-cl found but MSVC headers/runtime unavailable; C/C++ compile blocked"
  fi
else
  MSVC_C_STATUS="no MSVC C compiler in environment; Rust target metadata check passed"
fi

cat > "$EVIDENCE" <<EOF
Actual outcome: PASSED — one exact ignored GNU/Wine test executed all four C11/C++17 client/profile cases (4/4 passed); native execution used the real factory provider and no prerequisite was skipped.

Commands:
- $HERE/run.sh
- GNU/Wine: cargo test --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-gnu --lib c_api_client_tests::windows::c_and_cpp_clients_execute_factory_profiles -- --ignored --exact --nocapture --test-threads=1
- MSVC compile graph: cargo check --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-msvc --tests (no MSVC execution claim)

Artifacts: $OUT
Test count: 1 exact ignored Rust test; 4 client/profile cases (C11+A, C11+B, C++17+A, C++17+B).
Mutant: generated direct dispatch disabled in client-c-mutant.dll; the same positive test failed as required before any false success could be recorded.
Supported rows: direct, virtual, static; seven callback rows described and rejected as UNSUPPORTED.
Negative coverage: query/version/min-size, schema, wire contract, tags/counts/reserved, unknown binding, stale context, cross-session, close, cached revoke/deactivate; all precede any counter change.
MSVC C/C++ status: $MSVC_C_STATUS. MSVC execution: unsupported/not claimed.

SHA-256 digests:
EOF
sed 's/^/- /' "$OUT/fingerprints.txt" >> "$EVIDENCE"
