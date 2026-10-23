# Implementation Checkpoint

Status: current integration and migration checkpoint with reconciled evidence
(2026-10-23).
The earlier plan is superseded by the user-selected order: lifecycle/input,
common services, then a build-gated FFXIV adapter. This is not a claim of full
native Windows/game support, a completed full MVP, or completed game-agnostic
separation.

## Accepted references

- [Plugin API](plugin-api.md) is the accepted ABI, lifecycle, ownership, and
  loader contract.
- [UI subsystem](ui-subsystem.md) is authoritative for the immediate egui
  facade, frame/scope validation, and rendering rules.
- `andromeda-abi` and `andromeda-abi/include/andromeda.h` are the canonical
  dependency-free ABI declarations.

## Current implementation

- The approved game-agnostic migration has started from frozen baseline commit
  `319a5bc`. Phase 2 mechanically split `andromeda-sdk/src/lib.rs` and
  `andromeda-lib/src/plugins/loader.rs` into cohesive modules, added the
  source-size/dependency guard and CI workflow, and retained the existing public
  API, ABI fixtures, and behavior checks. This was not an ABI renegotiation or an
  FFXIV decoupling.
- The historical oversized-file measurements remain in
  `docs/plans/game-agnostic-architecture.md`. Current extracted maxima are
  `andromeda-sdk/src/tests.rs` (851 lines) and
  `andromeda-lib/src/plugins/loader/tests.rs` (1,117 lines); implementation
  maxima are 261 and 337 lines respectively. The hard 2,000-line cap is guarded
  across the maintained source set.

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

### Phase 3 adapter infrastructure

- `andromeda-common/src/adapters` now owns the internal Rust contracts for
  validated lowercase `GameId` namespaces, process observations, adapter-owned
  identities/requirements, opaque session validation, the atomic `OpenMainWindow`
  UI request sink, interface providers/publications, factories, and probe
  outcomes. These are internal contracts, not a DLL ABI.
- `andromeda-lib/src/composition.rs` constructs the observation and neutral
  `AdapterServices` once on the control thread. The production factory list is
  installed once; there is no hot replacement. The registry rejects duplicate
  factory IDs, duplicate namespace/major publications, common namespace
  conflicts, and ambiguous verified candidates. Factory failures and rejected
  providers are retained diagnostically and do not disable common providers.
- Common providers and selected adapter providers use the same namespace/major
  query registry. Providers validate the opaque session on every resolve, and
  cached callbacks retain their provider/backing storage while checking session
  and availability. Deactivation revokes availability without unloading native
  owners. Canonical C table layouts and wire signatures are unchanged.
- The fixture adapter publishes independent interface majors and exercises
  successful query/callback, malformed-table rejection, invalid-context
  revocation, revocation after the initial host check, common-query revocation,
  duplicate/ambiguous selection, and no-adapter common-provider behavior. These
  are fixture-only proofs; they are not production-game trust bypasses or native
  game evidence.

The generic architecture is now registry-based, but it is not yet FFXIV
agnostic. Concrete FFXIV declarations and policy remain in
`andromeda-common/src/games`, `andromeda-abi`, `andromeda-sdk`,
`andromeda-lib/src/plugins/game_api.rs`, and the startup chat hook. The neutral
UI sink reaches the atomic host-window control path and the legacy FFXIV factory
receives the neutral service bundle; extracting the concrete API/SDK and routing
chat through the final adapter-owned boundary remain Phase 4 work. There is no
generic allowlist activation mechanism.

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

### Phase 2 migration evidence

- The frozen baseline logs are `/tmp/opencode/andromeda-migration/baseline-{check,wine,portable,plugin}.log`.
  They passed before migration from commit `319a5bc`; the untracked DLL/libmem
  binary-package directories were excluded from that commit and preserved.
- Phase 2 logs are `/tmp/opencode/andromeda-migration/phase2-{check,wine,portable,plugin,guard-tests,guard,fmt}.log`.
  The captured common suite has 26 passing tests, the portable ABI/SDK suites
  have 4 and 10 passing tests, and the plugin probes pass. The captured host
  suite has 58 passing tests after the loader extraction. The guard self-test
  log records 11 passing tests and the captured repository guard pass covers 84
  maintained source files in 7 workspace crates.
- The baseline fixtures and existing ABI checks were retained; no new golden
  binary artifact was committed or used as evidence. After loader cleanup and
  ratchet reconciliation, the parent independently reran the workspace check,
  26 common and 58 host tests, plugin probes, scoped formatting, and both guard
  checks; all passed. The final ratchet tracks 84 source allowances and 2 edges.

### Phase 3 migration evidence

- Independent Phase 3 evidence is recorded in
  `/tmp/opencode/andromeda-migration/phase3-{check,wine,portable,plugin,guard-tests,guard,fmt}.log`:
  29 common tests, 61 host tests, portable ABI 4 and SDK 10 tests, plugin
  probes, 11 guard self-tests, and a repository guard pass over 89 maintained
  source files in 7 workspace crates. The current ratchet has 86 source
  allowances and 2 dependency edges; allowances `053`–`055` are gone.
- `/tmp/opencode/andromeda-migration/phase3-mutation.log` is deliberate negative
  evidence: changing the generic query result to `AN_STATUS_NOT_FOUND` caused
  the real factory/host-query/callback regression to fail. The original source
  was restored, and the positive fixture passed in
  `/tmp/opencode/andromeda-migration/phase3-restored-fixture.log`.
- The revocation race now returns `AN_STATUS_REVOKED` with a null output after
  the provider revokes the session following the initial host-session check;
  common-provider queries return the same revoked status. This preserves
  session safety without changing the C table layouts or wire signatures.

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

Phase 3 is implemented and independently evidenced. Validate and integrate the
generic registry results, then begin Phase 4.1: extract the concrete FFXIV wire
declarations into the game API and the typed wrappers into the game SDK without
changing their canonical C layouts. Native Windows smoke and exact FFXIV binary
verification remain outstanding; the existing concrete verified-build gate is
unchanged and no generic allowlist activation is claimed.
