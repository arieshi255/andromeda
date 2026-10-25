#!/usr/bin/env bash
set -euo pipefail

# Independent coverage check.  Build/extraction output belongs in the
# approved external evidence directory, never in the pinned source clone.
mode=${1:-inventory}
ir=${2:?usage: check.sh <inventory|delivery> <ir.v2.json> [coverage.json]}
root=$(cd "$(dirname "$0")/../.." && pwd)
log_dir=/tmp/opencode/andromeda-full-ffxiv-api/validation
mkdir -p "$log_dir"
args=("$mode" --ir "$ir" --root "$root" --wire-baseline "$root/scripts/ffxiv-api-coverage/wire-abi-baseline.json" --scope-map "$root/tools/ffxiv-api-validation/scope-map.json")
if [[ "$mode" == delivery ]]; then
  args+=(--coverage "${3:?delivery mode requires coverage.json}")
fi
python3 "$root/tools/ffxiv-api-validation/validate.py" "${args[@]}" 2>&1 | tee "$log_dir/$mode.log"
