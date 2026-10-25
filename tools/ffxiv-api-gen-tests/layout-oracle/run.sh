#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
HERE="$ROOT/tools/ffxiv-api-gen-tests/layout-oracle"
OUT="${LAYOUT_ORACLE_OUT:-/tmp/opencode/andromeda-full-ffxiv-api/layout-oracle}"
PROJECT="$OUT/test-project"
mkdir -p "$PROJECT"

cat > "$PROJECT/test.csproj" <<EOF
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <LangVersion>latest</LangVersion>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <RestoreSources></RestoreSources>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="$ROOT/tools/ffxiv-api-gen/LayoutOracle.cs" Link="LayoutOracle.cs" />
    <Compile Include="$HERE/Program.cs" Link="Program.cs" />
    <Reference Include="Microsoft.CodeAnalysis" HintPath="\$(MSBuildToolsPath)/Roslyn/bincore/Microsoft.CodeAnalysis.dll" />
    <Reference Include="Microsoft.CodeAnalysis.CSharp" HintPath="\$(MSBuildToolsPath)/Roslyn/bincore/Microsoft.CodeAnalysis.CSharp.dll" />
  </ItemGroup>
</Project>
EOF

dotnet restore "$PROJECT/test.csproj" --ignore-failed-sources -v:minimal > "$OUT/restore.log" 2>&1
timeout 120s dotnet run --project "$PROJECT/test.csproj" --no-restore > "$OUT/dotnet.log" 2>&1

cc -std=c11 -Wall -Wextra -Werror "$HERE/native_layout_fixture.c" -o "$OUT/native-layout-fixture"
"$OUT/native-layout-fixture" > "$OUT/c-layout.log"
rustc --edition=2024 "$HERE/native_layout_fixture.rs" -o "$OUT/native-layout-fixture-rs"
"$OUT/native-layout-fixture-rs" > "$OUT/rust-layout.log"

grep -F "layout oracle: 23 observations passed" "$OUT/dotnet.log"
if grep -Fq "alignment=16" "$OUT/dotnet.log"; then
  echo "bogus 16-byte alignment evidence detected" >&2
  exit 1
fi
echo "layout-oracle fixtures: CLR/native C/Rust checks passed"
