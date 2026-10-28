#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out="${ANDROMEDA_LIFECYCLE_PHASE2_OUTPUT_DIR:-$root/target/plugin-lifecycle/phase2}"
cargo_target="$root/target/plugin-lifecycle/phase1/core/cargo-target"
tmp="$root/target/plugin-lifecycle/phase1/core-tmp"
prefix="${WINEPREFIX:-$root/target/ffxiv-profile-digest-fix/wineprefix}"
cc="${CC:-x86_64-w64-mingw32-gcc}"
wine="${WINE:-wine}"
mkdir -p "$out/plugin-dir" "$tmp"

"$cc" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc \
  -I"$root/andromeda-abi/include" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.c" \
  -o "$out/plugin-dir/phase2_plugin.dll"
"$cc" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc -DPHASE2_FAIL_START \
  -I"$root/andromeda-abi/include" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.c" \
  -o "$out/plugin-dir/phase2_failed.dll"
"$cc" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc -DPHASE2_FAIL_CALLBACK \
  -I"$root/andromeda-abi/include" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.c" \
  -o "$out/plugin-dir/phase2_callback_fail.dll"
"$cc" -std=c11 -Wall -Wextra -Werror -shared -static-libgcc -DPHASE2_CONTROL \
  -I"$root/andromeda-abi/include" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.c" \
  -o "$out/plugin-dir/phase2_control.dll"
cp "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.json" "$out/plugin-dir/phase2_plugin.json"
cp "$root/andromeda-lib/tests/lifecycle-fixture/phase2_failed.json" "$out/plugin-dir/phase2_failed.json"
cp "$root/andromeda-lib/tests/lifecycle-fixture/phase2_callback_fail.json" "$out/plugin-dir/phase2_callback_fail.json"
cp "$root/andromeda-lib/tests/lifecycle-fixture/phase2_control.json" "$out/plugin-dir/phase2_control.json"

export CARGO_TARGET_DIR="$cargo_target"
export TMPDIR="$tmp"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER="$wine"
export WINEPREFIX="$prefix"
export WINEDEBUG="${WINEDEBUG:--all}"
export ANDROMEDA_PHASE2_PLUGIN_DIR="$out/plugin-dir"
cargo test --offline -p andromeda-lib \
  --target x86_64-pc-windows-gnu -- --nocapture --test-threads=1 | tee "$out/full-lib.log"

mkdir -p "$out/child-execution"
grep 'PHASE2_CHILD_COMMAND=' "$out/full-lib.log" > "$out/child-execution/exact-commands.log"
grep -E 'PHASE2_CHILD_(BODY_DONE|DONE|ZERO_TEST_REJECTED|STDOUT_|STDERR_)|running [01] tests|test result: ok\. [01] passed' \
  "$out/full-lib.log" > "$out/child-execution/child-proof.log"
cp "$out/full-lib.log" "$out/child-execution/parent-full-lib.log"

sha256sum \
  "$root/andromeda-lib/src/plugins/loader.rs" \
  "$root/andromeda-lib/src/plugins/loader/catalog.rs" \
  "$root/andromeda-lib/src/plugins/mod.rs" \
  "$root/andromeda-lib/src/plugins/loader/model.rs" \
  "$root/andromeda-lib/src/plugins/loader/session.rs" \
  "$root/andromeda-lib/src/plugins/loader/dispatch.rs" \
  "$root/andromeda-lib/src/plugins/loader/interfaces.rs" \
  "$root/andromeda-lib/src/plugins/loader/tests.rs" \
  "$root/andromeda-lib/src/adapters/mod.rs" \
  "$root/andromeda-lib/src/adapters/registry.rs" \
  "$root/andromeda-lib/src/host_publication.rs" \
  "$root/andromeda-lib/src/lib.rs" \
  "$root/andromeda-lib/src/internal/interfaces.rs" \
  "$root/andromeda-lib/src/ui/mod.rs" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.c" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_plugin.json" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_failed.json" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_callback_fail.json" \
  "$root/andromeda-lib/tests/lifecycle-fixture/phase2_control.json" \
  "$root/scripts/check-plugin-lifecycle-phase2.sh" \
  "$out/plugin-dir/phase2_plugin.dll" \
  "$out/plugin-dir/phase2_failed.dll" \
  "$out/plugin-dir/phase2_callback_fail.dll" \
  "$out/plugin-dir/phase2_control.dll" > "$out/sourcehash.sha256"
cp "$out/sourcehash.sha256" "$out/child-execution/sourcehash.sha256"

printf 'phase2_fixture=passed\nfixture=%s\n' "$out/plugin-dir/phase2_plugin.dll"
