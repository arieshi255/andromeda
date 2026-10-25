# FFXIV Macro Clock

This is a small, original clean-room Andromeda example: a single panel renders
the `STD.Tm` snapshot returned by generated `MacroDecoder.GetMacroTime`.

The generated helper negotiates the exact binding and wire contract. The result
is copied into plugin-owned storage, bounded to 36 bytes, and interpreted as
nine sequential `int32` values (`sec, min, hour, mday, mon, year, wday, yday,
isdst`). Only `HH:MM:SS` is displayed after range checks. It is a potentially
stale macro-clock snapshot, not server UTC, Eorzea time, or proof of a live
native game connection.

## Build and stage

First materialize the build-local schema header from the authoritative C API
inventory, then build `plugin.c` as C11 with the repository ABI/generated API
include directories and that output directory:

```sh
python3 examples/plugins/ffxiv-clock/generate_schema.py \
  scripts/ffxiv-api-coverage/c-api-inventory.json \
  target/ffxiv-api-verification/ffxiv-clock-example/ffxiv_clock_schema.h
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -static-libgcc \
  -Iandromeda-abi/include -Iandromeda-ffxiv-api/include \
  -Itarget/ffxiv-api-verification/ffxiv-clock-example \
  examples/plugins/ffxiv-clock/plugin.c \
  -o target/ffxiv-api-verification/ffxiv-clock-example/andromeda_ffxiv_clock.dll
```

Stage the DLL beside this flat `plugin.json` using the normal example-plugin
loader workflow. No additional dependencies are needed. The schema header is
verification/build output, not a new public native API contract.

The manifest requires only `ui.immediate`. FFXIV native access is optional, so
the plugin loads on the intentionally empty production catalog and shows a
clear unavailable state. A profile-gated fixture can provide
`game.ffxiv.native` major 1/minor 0. The repository's
`scripts/check-ffxiv-clock-example.sh` is the focused example check.

Transient snapshot problems clear the displayed clock but retain the validated
native context for the next frame, so a later null/static-data restoration can
recover without reopening another endpoint. Revoked, stale, version, terminal
endpoint, or stop failures permanently retire that context; the example does
not silently reopen or substitute another native endpoint.

This is not a Dalamud port and does not claim live FFXIV injection. The stable
Dalamud plugin index was consulted as general inspiration for a compact clock
utility; no upstream source was copied and no upstream license is asserted.

SPDX-License-Identifier: MIT; see the project license.
