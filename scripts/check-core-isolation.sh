#!/usr/bin/env bash
set -euo pipefail

# Phase 4 evidence: inspect Cargo's resolved normal/build graph without
# compiling or relying on the Windows target.  This is deliberately separate
# from the source guard so a dependency can never be hidden by source naming.
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo is required for core-isolation evidence" >&2
  exit 2
fi

tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/andromeda-core-isolation.XXXXXX")
trap 'rm -rf "$tmp_dir"' EXIT

tree() {
  local output=$1
  shift
  cargo tree --manifest-path "$ROOT/Cargo.toml" -p andromeda-lib "$@" \
    --edges normal,build --prefix none >"$output"
}

assert_absent() {
  local label=$1
  local pattern=$2
  local file=$3
  if grep -Eiq "$pattern" "$file"; then
    echo "$label unexpectedly appears in Cargo graph:" >&2
    grep -Ein "$pattern" "$file" >&2
    exit 1
  fi
}

assert_present() {
  local label=$1
  local pattern=$2
  local file=$3
  if ! grep -Eiq "$pattern" "$file"; then
    echo "$label is missing from Cargo graph" >&2
    exit 1
  fi
}

core_tree="$tmp_dir/core.tree"
tree "$core_tree" --no-default-features
assert_absent "concrete game crates" '(^|[[:space:]])andromeda-(adapter-|ffxiv-)' "$core_tree"
assert_absent "FFXIV provider crates" 'ffxiv' "$core_tree"

opt_in_tree="$tmp_dir/ffxiv.tree"
tree "$opt_in_tree" --no-default-features --features ffxiv
assert_present "FFXIV adapter" '(^|[[:space:]])andromeda-adapter-ffxiv[[:space:]]+v' "$opt_in_tree"
assert_present "FFXIV API" '(^|[[:space:]])andromeda-ffxiv-api[[:space:]]+v' "$opt_in_tree"
assert_absent "FFXIV SDK" '(^|[[:space:]])andromeda-ffxiv-sdk[[:space:]]+v' "$opt_in_tree"

echo "core isolation: PASS (default graph is game-free; opt-in graph contains adapter+API and omits SDK)"
