#!/usr/bin/env bash
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
output="${ANDROMEDA_FFXIV_API_OUTPUT:-/tmp/opencode/andromeda-full-ffxiv-api/run}"
mkdir -p "$output/tool-bin" "$output/tool-obj" "$output/cli-home" "$output/nuget"
export DOTNET_CLI_HOME="${DOTNET_CLI_HOME:-$output/cli-home}"
export NUGET_PACKAGES="${NUGET_PACKAGES:-$output/nuget}"
exec dotnet run --project "$repo_root/tools/ffxiv-api-gen/ffxiv-api-gen.csproj" \
  -p:BaseOutputPath="$output/tool-bin/" \
  -p:BaseIntermediateOutputPath="$output/tool-obj/" \
  -- "$@"
