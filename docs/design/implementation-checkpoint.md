# Implementation Checkpoint

Status: current integration checkpoint with reconciled evidence (2026-10-23).
The earlier plan is superseded by the user-selected order: lifecycle/input,
common services, then a build-gated FFXIV adapter. This is not a claim of full
native Windows/game support or a completed full MVP.

## Accepted references

- [Plugin API](plugin-api.md) is the accepted ABI, lifecycle, ownership, and
  loader contract.
- [UI subsystem](ui-subsystem.md) is authoritative for the immediate egui
  facade, frame/scope validation, and rendering rules.
- `andromeda-abi` and `andromeda-abi/include/andromeda.h` are the canonical
  dependency-free ABI declarations.

## Current implementation

- `andromeda-common/src/services` owns the runtime common-service
  implementation, and `andromeda-lib/src/plugins/common_api.rs` owns the C ABI
  wiring for `common.memory` and `common.scan`.
- `andromeda-common/src/games` owns the build-gated FFXIV provider, while
  `andromeda-lib/src/plugins/game_api.rs` owns its C ABI wiring. The provider is
  typed and host-wired but is not advertised in production while
  `VERIFIED_FFXIV_BUILDS` is empty.
- Payload initialization installs DX11 hooks first, then stages
  `%CONFIG%/Andromeda/plugins` through the bounded plugin loader. Directory
  creation is best-effort, and the loader's once-only gate prevents duplicate
  worker threads.
- Payload startup reads `andromeda_config.json` and applies the typed
  `uiShortcut` before hook installation; there is no startup-ABI change and no
  live configuration reload. Missing legacy fields deserialize as F12,
  canonical modifier chords serialize as strings, and invalid/unreadable files
  are preserved while a warning-backed in-memory F12 fallback is used.
- The host control window starts closed and is game-agnostic. Atomic,
  idempotent, thread-safe visibility control supports the configured F12
  whole-chord open/close cycle and title-bar X close. Plugin frame callbacks
  remain independent of control-window visibility.
- The control window's Installed, Loaded, and Unloaded tabs render a truthful
  inventory snapshot, including manifest failures, duplicate IDs, incompatible
  and game-gated entries, and resident modules. Loaded means active; Unloaded
  is inactive and does not hot-unload a DLL. The UI states: “DLL remains
  resident until the game restarts.”
- The alternate FFXIV `/andromeda` path requests the same atomic visibility
  control. It calls the original `TryInvokeDebugCommand` first and once, only
  handles the native `-1` unknown result, and is separately documented and
  build-gated.
- Plugin loading and export resolution run on the loader worker, outside
  `DllMain`. The loader validates Windows AMD64 PE images, manifest ABI
  versions, descriptor prefixes, required interfaces, sessions, revocation,
  cooperative stop, and quarantine paths.
- The current host exposes `common.runtime`, `common.memory`,
  `common.scan`, and `ui.immediate`; plugin draw calls are wired into the
  existing UI path. Native plugin DLLs remain resident rather than being
  unsafely unloaded.

## Evidence

- `cargo check --workspace` exits zero. The current captured log is
  `/tmp/opencode/andromeda-main-ui-check.log`.
- The common-service Windows GNU/Wine suite reports 26 passing tests, including
  runtime memory/scan/file/fingerprint behavior and gated raw-PE/root/player
  fixtures. The current captured log is
  `/tmp/opencode/andromeda-main-ui-common.log`.
- The reconciled host Windows GNU/Wine suite reports 58 passing tests,
  including lifecycle/input, platform fixtures, host services, snapshot FFI,
  configured-shortcut chord cycling, truthful inventory tabs, pointer-click
  filtering, resident copy, and X-close behavior. The independently rerun log is
  `/tmp/opencode/andromeda-main-ui-host.log`.
- Portable ABI 4 and SDK 10 tests remain passing without contract changes. The
  captured log is `/tmp/opencode/andromeda-main-ui-portable.log`.
- `./scripts/check-plugin-abi.sh` passes with independently compiled native and
  Windows GNU C/Rust plugins. The actual manager exercises UI plus common
  memory owned read/write/verify/restore, module lease, MZ scan/close, and
  positive counters for both plugins. The captured log is
  `/tmp/opencode/andromeda-main-ui-plugins.log`.
- Owned formatting passes in `/tmp/opencode/andromeda-main-ui-owned-fmt.log`.
  The full format check remains blocked only by the pre-existing
  `andromeda-common/src/utils/win32.rs` chain, which was not changed. Scoped
  diff/whitespace checks pass. The previously raised librarian credit issue is
  resolved; no documentation credit blocker remains.

## Reproduction commands

```text
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all cargo test -p andromeda-common --lib
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all cargo test -p andromeda-lib --lib
./scripts/check-plugin-abi.sh
```

These commands use the checked-in fixtures and runner configuration; they do
not require a user-supplied game binary. The ABI and plugin reproduction
contracts remain documented at their existing shared paths rather than being
duplicated in this checkpoint.

## Known gaps

- Common services are implemented and fixture-verified, but host protection
  observation can race the OS and `WriteProcessMemory` is not an atomicity
  claim. Module identity is file SHA-256 plus lease generation, not loaded-memory
  attestation.
- The FFXIV adapter is typed and wired but build-gated: no supplied game binary
  is available, `VERIFIED_FFXIV_BUILDS` is empty, and the pinned commit
  `cbc865fb8a24b434db4437daa565e024e4285f7b` plus IDA build
  `2026.10.16.0000.0000` is not a latest-patch support claim. Native chat is
  not active or live-tested until a user-selected exact binary is verified.
  Unknown identity disables only the game interface; common/UI continue to
  work.
- Native IME-provider composition/candidate end-to-end and delayed clipboard
  render/reentrant fixtures remain untested. The OS paths and current fixtures
  exist, but key-repeat and full cursor variants are not broad platform claims.
  Callback-owner changes quarantine/revoke and require restart; same-owner
  recreation resumes. Full device replacement remains under investigation.
- There is no real native Windows/game smoke result and no full deployed
  bootstrap-to-payload DLL hook end-to-end result. Wine cannot establish FFXIV
  behavior. WARP render-result and lease-before-original coverage is fixture
  evidence only; Vulkan and DX9 remain deferred, as does native egui Rust access.

## Next step

The user's game-agnostic separation request supersedes the prior implementation
next step. Review `docs/plans/game-agnostic-architecture.md` before further
runtime changes; it covers dependency isolation, adapter ownership, and the
2,000-line code-file limit. Implementation is not yet approved or started.
Native Windows smoke and exact FFXIV binary verification remain outstanding;
the empty verified-build gate is unchanged.
