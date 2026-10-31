#!/usr/bin/env bash
set -euo pipefail

# Controlled production-DLL fixture.  The fixture build enables only the
# private cursor test module; the normal payload build is checked for its
# absence before the real HWND/EXE/DLL run.
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out="$root/target/cursor-settings/revision-4/fixture"
cargo_target="${CARGO_TARGET_DIR:-$root/target/ffxiv-profile-digest-fix/cargo-target}"
mkdir -p "$out"

: "${CC:=x86_64-w64-mingw32-gcc}"
: "${NM:=x86_64-w64-mingw32-nm}"
: "${WINE:=wine}"
: "${WINEPREFIX:=$root/target/ffxiv-profile-digest-fix/wineprefix}"
: "${WINEDEBUG:=-all}"

export CARGO_TARGET_DIR="$cargo_target" CARGO_INCREMENTAL=0 TMPDIR="$root/target/early-launch-loader/integration-tmp"
mkdir -p "$TMPDIR"

base_rustflags="${RUSTFLAGS:-}"
RUSTFLAGS="$base_rustflags --check-cfg=cfg(andromeda_cursor_fixture)" \
  cargo build --offline -p andromeda-lib --target x86_64-pc-windows-gnu --lib
normal_dll="$cargo_target/x86_64-pc-windows-gnu/debug/andromeda.dll"
cp "$normal_dll" "$out/andromeda-normal.dll"
if "$NM" -g "$out/andromeda-normal.dll" | grep 'cursor_fixture_' >/dev/null; then
  echo "normal DLL unexpectedly contains private cursor fixture exports" >&2
  exit 1
fi
printf 'normal_dll_fixture_exports=absent\n'

RUSTFLAGS="$base_rustflags --cfg=andromeda_cursor_fixture --check-cfg=cfg(andromeda_cursor_fixture)" \
  cargo build --offline -p andromeda-lib --target x86_64-pc-windows-gnu --lib
fixture_dll="$cargo_target/x86_64-pc-windows-gnu/debug/andromeda.dll"
cp "$fixture_dll" "$out/cursor_production_fixture.dll"
if ! "$NM" -g "$out/cursor_production_fixture.dll" | grep 'cursor_fixture_' >/dev/null; then
  echo "private cursor fixture exports were not present in isolated fixture DLL" >&2
  exit 1
fi
printf 'fixture_dll_exports=present\n'

"$CC" -O0 -g -Wall -Wextra -shared \
  "$root/andromeda-lib/tests/cursor-fixture/cursor_competing.c" \
  -o "$out/cursor_competing.dll" -luser32
"$CC" -O0 -g -Wall -Wextra \
  "$root/andromeda-lib/tests/cursor-fixture/cursor_host.c" \
  -o "$out/cursor_host.exe" -luser32

set +e
(cd "$out" && WINEPREFIX="$WINEPREFIX" WINEDEBUG="$WINEDEBUG" "$WINE" ./cursor_host.exe --negative-control) \
  >"$out/negative-control.log" 2>&1
negative_status=$?
set -e
printf 'negative_control_status=%s\n' "$negative_status"
if [[ "$negative_status" -ne 3 ]]; then
  echo "negative control returned unexpected status: $negative_status" >&2
  exit 1
fi

(cd "$out" && WINEPREFIX="$WINEPREFIX" WINEDEBUG="$WINEDEBUG" "$WINE" ./cursor_host.exe ./cursor_production_fixture.dll) \
  >"$out/positive-run.log" 2>&1
printf 'positive_fixture_status=0\nfixture_host=%s\nfixture_dll=%s\n' \
  "$out/cursor_host.exe" "$out/cursor_production_fixture.dll"
