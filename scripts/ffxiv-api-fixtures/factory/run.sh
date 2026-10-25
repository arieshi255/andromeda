#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HERE="$ROOT/scripts/ffxiv-api-fixtures/factory"
OUT="$ROOT/target/ffxiv-api-verification/factory-positive"
EVIDENCE="$ROOT/.slim/deepwork/full-ffxiv-api/factory-positive-evidence.md"

for command in cargo rustfmt x86_64-w64-mingw32-gcc wine winepath; do
  command -v "$command" >/dev/null || { echo "missing prerequisite: $command" >&2; exit 1; }
done
rustup target list --installed | grep -qx 'x86_64-pc-windows-gnu' || {
  echo "missing prerequisite: x86_64-pc-windows-gnu target" >&2
  exit 1
}
rustup target list --installed | grep -qx 'x86_64-pc-windows-msvc' || {
  echo "missing prerequisite: x86_64-pc-windows-msvc target" >&2
  exit 1
}

mkdir -p "$OUT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

rustfmt --edition 2024 --check \
  "$ROOT/andromeda-adapter-ffxiv/src/factory_runtime_tests.rs" \
  "$ROOT/andromeda-adapter-ffxiv/src/game_api.rs"

for build in 1 2; do
  x86_64-w64-mingw32-gcc -shared -O2 -static-libgcc -DFIXTURE_BUILD="$build" \
    "$HERE/fixture.c" "$HERE/markers.S" -o "$OUT/factory-$build.dll"
done

test -s "$OUT/factory-1.dll"
test -s "$OUT/factory-2.dll"
sha256sum "$OUT/factory-1.dll" "$OUT/factory-2.dll" | tee "$OUT/fingerprints.txt"
test "$(sha256sum "$OUT/factory-1.dll" | cut -d' ' -f1)" != "$(sha256sum "$OUT/factory-2.dll" | cut -d' ' -f1)"

TEST_LOG="$OUT/gnu-wine.log"
FFXIV_FACTORY_FIXTURE_DIR="$(winepath -w "$OUT")" \
  CARGO_TARGET_DIR="$OUT/cargo-target" \
  CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine \
  cargo test --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-gnu --lib \
    factory_runtime_tests::external_fixture::two_fingerprints_execute_generated_bindings -- \
    --ignored --exact --nocapture --test-threads=1 2>&1 | tee "$TEST_LOG"
grep -Fq 'test factory_runtime_tests::external_fixture::two_fingerprints_execute_generated_bindings ... ok' "$TEST_LOG"
grep -Eq 'test result: ok\. +1 passed; +0 failed' "$TEST_LOG"

# Compile the same test graph for MSVC and emit metadata only. This is a
# compile-contract check; the native execution evidence is the GNU/Wine run.
MSVC_LOG="$OUT/msvc-metadata.log"
CARGO_TARGET_DIR="$OUT/cargo-target" \
  cargo check --offline -p andromeda-adapter-ffxiv --target x86_64-pc-windows-msvc --tests 2>&1 | tee "$MSVC_LOG"
grep -Fq 'Finished' "$MSVC_LOG"

cat > "$EVIDENCE" <<EOF
Verified conclusion: two independently loaded fixture DLLs with distinct SHA-256 fingerprints were selected by one cfg(test) catalog and executed through the real adapter factory; generated direct, virtual, and static wrappers produced asserted native results, mutations, and copied record bytes.

- Fixture build: $OUT/factory-1.dll, $OUT/factory-2.dll
- GNU/Wine exact ignored test: passed with one test executed; wrong ABI/schema/missing-binding and deactivation assertions were included.
- MSVC test-graph metadata check: passed.
- Fingerprints:
EOF
sed 's/^/- /' "$OUT/fingerprints.txt" >> "$EVIDENCE"
