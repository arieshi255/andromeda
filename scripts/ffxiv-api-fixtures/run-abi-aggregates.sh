#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
HERE="$ROOT/scripts/ffxiv-api-fixtures"
OUT="${FFXIV_API_ABI_OUT:-$ROOT/target/ffxiv-api-verification/abi-msvc-members}"
PROJECT="$OUT/abi-projection-project"
mkdir -p "$OUT"
rm -rf "$PROJECT" "$OUT/generated"
mkdir -p "$PROJECT"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

printf '%s\n' \
  '<Project Sdk="Microsoft.NET.Sdk">' \
  '  <PropertyGroup>' \
  '    <OutputType>Exe</OutputType>' \
  '    <TargetFramework>net10.0</TargetFramework>' \
  '    <LangVersion>latest</LangVersion>' \
  '    <Nullable>enable</Nullable>' \
  '    <ImplicitUsings>enable</ImplicitUsings>' \
  '    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>' \
  '    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>' \
  '    <RestoreSources></RestoreSources>' \
  '  </PropertyGroup>' \
  '  <ItemGroup>' \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/Model.cs\" Link=\"Model.cs\" />" \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/Repository.cs\" Link=\"Repository.cs\" />" \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/RustLowering.cs\" Link=\"RustLowering.cs\" />" \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/CallableEmitter.cs\" Link=\"CallableEmitter.cs\" />" \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/FunctionPointerLowering.cs\" Link=\"FunctionPointerLowering.cs\" />" \
  "    <Compile Include=\"$ROOT/tools/ffxiv-api-gen/AbiProjection.cs\" Link=\"AbiProjection.cs\" />" \
  "    <Compile Include=\"$HERE/AbiProjectionTests.cs\" Link=\"AbiProjectionTests.cs\" />" \
  '  </ItemGroup>' \
  '</Project>' > "$PROJECT/test.csproj"

dotnet restore "$PROJECT/test.csproj" --ignore-failed-sources -v:minimal >"$OUT/dotnet-restore.log"
dotnet run --project "$PROJECT/test.csproj" --no-restore -- "$OUT/generated" >"$OUT/projection-tests.log"
rustfmt --edition 2024 "$OUT/generated/projected-callables.rs" "$OUT/generated/abi-calls.rs"

rustfmt --edition 2024 --check "$HERE/abi_aggregates.rs"
if ! command -v x86_64-w64-mingw32-gcc >/dev/null || ! command -v wine >/dev/null; then
  echo "abi aggregate positive run skipped: x86_64-w64-mingw32-gcc or wine unavailable" | tee "$OUT/abi-summary.txt"
  exit 0
fi

if ! command -v clang++ >/dev/null; then
  echo "MSVC C++ ABI fixture blocked: clang++ is unavailable" | tee "$OUT/abi-summary.txt"
  exit 1
fi

clang++ --target=x86_64-pc-windows-msvc -std=c++20 -O0 -fno-rtti -fno-exceptions -S -emit-llvm \
  "$HERE/NEWmsvc_members.cpp" -o "$OUT/msvc-members.ll"
clang++ --target=x86_64-pc-windows-msvc -std=c++20 -O2 -fno-rtti -fno-exceptions -c \
  "$HERE/NEWmsvc_members.cpp" -o "$OUT/msvc-members.o"

# Independent LLVM evidence for real MSVC-target C++ member-return ordering.
grep -Eq 'large_member@Fixture.*\(ptr[^,]*%0, ptr[^,]*sret' "$OUT/msvc-members.ll" || {
  echo "MSVC IR did not prove member this-then-sret ordering" >&2
  exit 1
}
grep -Eq 'small_member@Fixture.*\(ptr[^,]*%0, ptr[^,]*sret' "$OUT/msvc-members.ll" || {
  echo "MSVC IR did not prove small member this-then-sret ordering" >&2
  exit 1
}
grep -Eq 'virtual_large@Fixture.*\(ptr[^,]*%0, ptr[^,]*sret' "$OUT/msvc-members.ll" || {
  echo "MSVC IR did not prove virtual member this-then-sret ordering" >&2
  exit 1
}

x86_64-w64-mingw32-gcc -shared -O2 -o "$OUT/abi-aggregates.dll" "$HERE/abi_aggregates.c" "$OUT/msvc-members.o"
x86_64-w64-mingw32-gcc -O2 -c "$HERE/abi_aggregates.c" -o "$OUT/abi-aggregates-c.o"
FFXIV_API_PROJECTED_CALLABLES="$OUT/generated/projected-callables.rs" \
FFXIV_API_PROJECTED_CALLS="$OUT/generated/abi-calls.rs" \
rustc --edition=2024 --target x86_64-pc-windows-gnu "$HERE/abi_aggregates.rs" \
  -C link-arg="$OUT/abi-aggregates-c.o" -C link-arg="$OUT/msvc-members.o" \
  -C panic=abort -C debuginfo=0 -o "$OUT/abi-aggregates.exe" >"$OUT/gnu-compile.log" 2>&1
WINEPATH="$OUT" wine "$OUT/abi-aggregates.exe" | tee "$OUT/wine.log"

# Mutate only the generated member call's receiver/sret order in an isolated
# output copy. The real MSVC C++ thunk must reject this ABI mutation at
# runtime (assertion or non-zero/crash).
mkdir -p "$OUT/mutation"
cp "$OUT/generated/projected-callables.rs" "$OUT/mutation/projected-callables.rs"
cp "$OUT/generated/abi-calls.rs" "$OUT/mutation/abi-calls.rs"
python3 - "$OUT/mutation/projected-callables.rs" <<'PY'
from pathlib import Path
import re
import sys

path = Path(sys.argv[1])
text = path.read_text()
old_type = re.compile(r'unsafe extern "win64" fn\(\s+\*mut Self,\s+\*mut crate::fixture::Large,\s+\*const crate::fixture::Large\s+\) -> \(\)')
old_call = re.compile(r'__andromeda_function\(\s+__andromeda_receiver,\s+__andromeda_return\.0\.as_mut_ptr\(\),\s+__andromeda_value_abi\s+\)')
if not old_type.search(text) or not old_call.search(text):
    raise SystemExit("member ABI mutation pattern missing")
text = old_type.sub('unsafe extern "win64" fn(*mut crate::fixture::Large, *mut Self, *const crate::fixture::Large) -> ()', text, count=1)
text = old_call.sub('__andromeda_function(__andromeda_return.0.as_mut_ptr(), __andromeda_receiver, __andromeda_value_abi)', text, count=1)
path.write_text(text)
PY
rustfmt --edition 2024 "$OUT/mutation/projected-callables.rs" "$OUT/mutation/abi-calls.rs"
FFXIV_API_PROJECTED_CALLABLES="$OUT/mutation/projected-callables.rs" \
FFXIV_API_PROJECTED_CALLS="$OUT/mutation/abi-calls.rs" \
rustc --edition=2024 --target x86_64-pc-windows-gnu "$HERE/abi_aggregates.rs" \
  -C link-arg="$OUT/abi-aggregates-c.o" -C link-arg="$OUT/msvc-members.o" \
  -C panic=abort -C debuginfo=0 -o "$OUT/mutation/abi-aggregates-mutated.exe" >"$OUT/mutation/compile.log" 2>&1
set +e
WINEPATH="$OUT" wine "$OUT/mutation/abi-aggregates-mutated.exe" >"$OUT/mutation/wine.log" 2>&1
mutation_status=$?
set -e
if [[ "$mutation_status" -eq 0 ]]; then
  echo "wrong receiver/sret mutation unexpectedly passed" >&2
  exit 1
fi

if rustup target list --installed | grep -qx 'x86_64-pc-windows-msvc'; then
  FFXIV_API_PROJECTED_CALLABLES="$OUT/generated/projected-callables.rs" \
  FFXIV_API_PROJECTED_CALLS="$OUT/generated/abi-calls.rs" \
  rustc --edition=2024 --target x86_64-pc-windows-msvc --crate-type bin --emit=metadata \
    "$HERE/abi_aggregates.rs" -C panic=abort -C debuginfo=0 -o "$OUT/abi-aggregates-msvc.rmeta" >"$OUT/msvc-compile.log" 2>&1
  msvc_status=passed
else
  msvc_status=skipped
fi
printf 'projection_tests=passed\nmsvc_cpp_ir=passed\ngnu_wine=passed\nmsvc=%s\nwrong_receiver_sret_mutation=failed-as-expected\n' "$msvc_status" | tee "$OUT/abi-summary.txt"
