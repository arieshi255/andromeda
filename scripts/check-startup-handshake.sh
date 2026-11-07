#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
out=${STARTUP_HANDSHAKE_OUT:?set a fresh absolute evidence directory}
mkdir "$out"
export CARGO_NET_OFFLINE=true
cargo test -p andromeda-common --offline --locked startup -- --nocapture >"$out/common.log" 2>&1
grep -Eq 'test result: ok\. [1-9][0-9]* passed' "$out/common.log"
cargo test -p andromeda-entry --offline --locked --lib -- --nocapture >"$out/entry.log" 2>&1
grep -Eq 'test result: ok\. [1-9][0-9]* passed' "$out/entry.log"
cargo build -p andromeda-lib --offline --locked >"$out/payload-build.log" 2>&1
cp "$root/target/x86_64-pc-windows-gnu/debug/andromeda.dll" "$out/andromeda.dll"
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -Wno-cast-function-type \
  "$root/andromeda-entry/tests/fixtures/handshake_host.c" -o "$out/handshake_host.exe"
payload=$(winepath -w "$out/andromeda.dll")
for scenario in {0..10}; do
  WINEDEBUG=-all timeout --foreground 60s wine "$out/handshake_host.exe" "$payload" "$scenario" >"$out/payload-$scenario.log" 2>&1
  grep -Eq 'REAL_PAYLOAD_(HANDSHAKE|LEGACY_REJECTION)_BODY_DONE' "$out/payload-$scenario.log"
done
sha256sum "$out/andromeda.dll" "$out/handshake_host.exe" >"$out/binaries.sha256"
printf 'STARTUP_HANDSHAKE_DONE shared receiver, entry tests, 11 fresh-process real-payload rejection cases\n'
