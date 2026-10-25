#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HERE="$ROOT/tools/ffxiv-api-gen-tests/semantic-helpers"
OUT="${SEMANTIC_HELPER_OUT:-$ROOT/target/ffxiv-api-verification/semantic-helper-tests}"
mkdir -p "$OUT"
dotnet restore "$HERE/SemanticHelpersTests.csproj" --ignore-failed-sources -v:minimal >"$OUT/restore.log" 2>&1
ANDROMEDA_SEMANTIC_TEST_ROOT="$OUT/rust" timeout 120s dotnet run --project "$HERE/SemanticHelpersTests.csproj" --no-restore >"$OUT/dotnet.log" 2>&1
rustc --version >"$OUT/rustc.log"
rustc --print target-list | grep -Fx 'x86_64-pc-windows-gnu' >>"$OUT/rustc.log"
rustc --print target-list | grep -Fx 'x86_64-pc-windows-msvc' >>"$OUT/rustc.log"
command -v wine >"$OUT/wine.log" || true
grep -F "semantic helpers: 14 bodies captured; supported=12" "$OUT/dotnet.log"
