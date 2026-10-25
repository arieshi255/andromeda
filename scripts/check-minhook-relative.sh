#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="$ROOT/target/runner-panic-fix"
HARNESS="$OUT/minhook-old-harness"
RUNNER="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER:-wine}"

for command in cargo "$RUNNER"; do
  command -v "$command" >/dev/null || { echo "missing prerequisite: $command" >&2; exit 1; }
done
rustup target list --installed | grep -qx 'x86_64-pc-windows-gnu' || {
  echo 'missing prerequisite: x86_64-pc-windows-gnu' >&2
  exit 1
}

mkdir -p "$OUT"
mkdir -p "$HARNESS"

# This is an independent Cargo workspace. It points at the checked-in test
# source but never edits the repository manifest, lockfile, registry, or cache.
cat > "$HARNESS/Cargo.toml" <<EOF
[package]
name = "minhook-relative-old-harness"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
min_hook_rs = "=2.1.0"
windows = { version = "0.61.3", features = ["Win32_System_Memory"] }

[[test]]
name = "minhook_relative"
path = "$ROOT/andromeda-common/tests/minhook_relative.rs"
EOF

OLD_LOG="$OUT/minhook-2.1.0.log"
set +e
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$RUNNER" \
  CARGO_TARGET_DIR="$OUT/old-target" \
  cargo test --manifest-path "$HARNESS/Cargo.toml" --offline \
    --target x86_64-pc-windows-gnu --test minhook_relative -- --nocapture \
    >"$OLD_LOG" 2>&1
old_status=$?
set -e
test "$old_status" -ne 0
grep -Fq 'attempt to add with overflow' "$OLD_LOG"

NEW_LOG="$OUT/minhook-2.2.1.log"
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$RUNNER" \
  CARGO_TARGET_DIR="$OUT/new-target" \
  cargo test --manifest-path "$ROOT/Cargo.toml" --offline \
    -p andromeda-common --target x86_64-pc-windows-gnu --test minhook_relative \
    -- --nocapture >"$NEW_LOG" 2>&1
grep -Fq 'test negative_rip_relative_function_hooks_and_restores ... ok' "$NEW_LOG"
grep -Eq 'test result: ok\. +1 passed; +0 failed' "$NEW_LOG"

printf '%s\n' \
  "MinHook 2.1.0 isolated harness: expected overflow failure (see $OLD_LOG)" \
  "MinHook 2.2.1 workspace fixture: passed (see $NEW_LOG)" \
  "Generated harness and target files: $OUT"
