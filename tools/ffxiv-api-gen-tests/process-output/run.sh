#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HERE="$ROOT/tools/ffxiv-api-gen-tests/process-output"
OUT="${PROCESS_OUTPUT_OUT:-$ROOT/target/ffxiv-api-verification/process-output}"
mkdir -p "$OUT"

dotnet restore "$HERE/ProcessOutputTests.csproj" --ignore-failed-sources -v:minimal >"$OUT/restore.log" 2>&1
timeout 30s dotnet run --project "$HERE/ProcessOutputTests.csproj" --no-restore -- "$HERE/fixture.sh" "$OUT" >"$OUT/dotnet.log" 2>&1
grep -F "process-output regression: sequential timeout; concurrent drained" "$OUT/dotnet.log"
grep -Fx "sequential_timeout=true" "$OUT/result.log"
grep -Fx "concurrent_exit=23" "$OUT/result.log"
