#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HERE="$ROOT/scripts/ffxiv-api-fixtures"
OUT="${FFXIV_API_FIXTURE_OUT:-$ROOT/target/ffxiv-api-verification/retained-callback}"
mkdir -p "$OUT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

rustfmt --edition 2024 --check "$HERE/harness.rs"

rustc --edition=2024 --test "$HERE/support_tests.rs" -C debuginfo=0 -o "$OUT/support-tests"
"$OUT/support-tests"

if ! command -v dotnet >/dev/null; then
  echo "callable emitter fixture skipped: dotnet is unavailable" >&2
else
  EMITTER_PROJECT="$OUT/callable-emitter-project"
  mkdir -p "$EMITTER_PROJECT"
  printf '%s\n' \
    '<Project Sdk="Microsoft.NET.Sdk">' \
    '  <PropertyGroup>' \
    '    <OutputType>Exe</OutputType>' \
    '    <TargetFramework>net10.0</TargetFramework>' \
    '    <LangVersion>latest</LangVersion>' \
    '    <Nullable>enable</Nullable>' \
    '    <ImplicitUsings>enable</ImplicitUsings>' \
    '    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>' \
    '    <RestoreSources></RestoreSources>' \
    '  </PropertyGroup>' \
    '  <ItemGroup>' \
    "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/Model.cs\" Link=\"Model.cs\" />" \
    "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/Repository.cs\" Link=\"Repository.cs\" />" \
     "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/CallableEmitter.cs\" Link=\"CallableEmitter.cs\" />" \
     "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/FunctionPointerLowering.cs\" Link=\"FunctionPointerLowering.cs\" />" \
    "    <Compile Include=\"$HERE/CallableEmitterTests.cs\" Link=\"CallableEmitterTests.cs\" />" \
    '  </ItemGroup>' \
    '</Project>' > "$EMITTER_PROJECT/test.csproj"
  dotnet restore "$EMITTER_PROJECT/test.csproj" --ignore-failed-sources -v:minimal
  dotnet run --project "$EMITTER_PROJECT/test.csproj" --no-restore -- "$OUT/generated"
fi

if ! command -v x86_64-w64-mingw32-gcc >/dev/null || ! command -v wine >/dev/null; then
  echo "fixture positive run skipped: x86_64-w64-mingw32-gcc or wine is unavailable" >&2
  exit 0
fi

x86_64-w64-mingw32-gcc -shared -O2 -o "$OUT/ffxiv-api-fixture.dll" "$HERE/fixture.c"
FFXIV_API_GENERATED="$OUT/generated/callable.rs" FFXIV_API_CALLS="$OUT/generated/callable_calls.rs" \
rustc --edition=2024 --target x86_64-pc-windows-gnu \
  "$HERE/harness.rs" -L "$OUT" -l dylib=ffxiv-api-fixture \
  -C panic=abort -C debuginfo=0 -o "$OUT/ffxiv-api-harness.exe"
WINEPATH="$OUT" wine "$OUT/ffxiv-api-harness.exe"

if rustup target list --installed | grep -qx 'x86_64-pc-windows-msvc'; then
  FFXIV_API_GENERATED="$OUT/generated/callable.rs" FFXIV_API_CALLS="$OUT/generated/callable_calls.rs" \
    rustc --edition=2024 --target x86_64-pc-windows-msvc --crate-type bin --emit=metadata \
      "$HERE/harness.rs" -C panic=abort -C debuginfo=0 -o "$OUT/msvc-harness.rmeta"
else
  echo "MSVC compile fixture skipped: x86_64-pc-windows-msvc target unavailable" >&2
fi
