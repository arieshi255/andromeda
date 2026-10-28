#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out="${ANDROMEDA_LIFECYCLE_OUTPUT_DIR:-$root/target/plugin-lifecycle/phase1/remediation}"
cargo_target="$root/target/plugin-lifecycle/phase1/core/cargo-target"
tmp="$root/target/plugin-lifecycle/phase1/core-tmp"
prefix="${WINEPREFIX:-$root/target/ffxiv-profile-digest-fix/wineprefix}"
cc="${CC:-x86_64-w64-mingw32-gcc}"
wine="${WINE:-wine}"
mkdir -p "$out" "$tmp"

"$cc" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc \
  -I"$root/andromeda-abi/include" \
  "$root/andromeda-common/tests/lifecycle-fixture/lifecycle_plugin.c" \
  -o "$out/lifecycle_plugin.dll"

export CARGO_TARGET_DIR="$cargo_target"
export TMPDIR="$tmp"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$wine"
export ANDROMEDA_LIFECYCLE_FIXTURE_DLL="$out/lifecycle_plugin.dll"
export WINEPREFIX="$prefix"
export WINEDEBUG="${WINEDEBUG:--all}"

cargo test --offline -p andromeda-common --target x86_64-pc-windows-gnu --test lifecycle_fixture \
  -- --nocapture --test-threads=1 | tee "$out/phase1-core.log"

sha256sum \
  "$root/andromeda-common/src/lib.rs" \
  "$root/andromeda-common/src/lifecycle/mod.rs" \
  "$root/andromeda-common/src/lifecycle/subscriptions.rs" \
  "$root/andromeda-common/src/lifecycle/tests.rs" \
  "$root/andromeda-common/tests/lifecycle_fixture.rs" \
  "$root/andromeda-common/tests/lifecycle-fixture/lifecycle_plugin.c" \
  "$root/scripts/check-plugin-lifecycle-phase1.sh" \
  "$out/lifecycle_plugin.dll" > "$out/source-hashes.sha256"

printf 'phase1_core_fixture=passed\nfixture=%s\n' "$out/lifecycle_plugin.dll"
