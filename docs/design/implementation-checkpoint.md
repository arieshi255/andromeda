# Implementation Checkpoint

Status note (2026-10-25): the former FFXIV player C-wire/header plan and typed
snapshot helper are superseded and must not be restored. The active game API is
the generated Rust namespace plus an adapter-owned, versioned opaque context
admitted by an exact-build adapter profile. Gate 4 attempt 2 accepted the
bounded Phase 4 implementation on 2026-10-25: it exposes
`game.ffxiv.native` major 1, minor 0 through generic transport and generated
C/C++ typed shims over the existing Rust API. The runtime catalog is empty and
profiles remain gated. This does not claim live-game injection, production
catalog activation, safe unload, full parity, or MSVC execution. Any older
paragraph below that describes the retired player wire is historical evidence,
not an active contract or implementation instruction.

Status: The pinned FFXIV API remains a frozen **partial full-surface foundation**, not
a complete upstream port. Phase 3 runtime integration and bounded Phase 4 C exposure
are accepted. The 191 rejected source types, 9,110 rejected source members and other
helper/template/proof gaps are deferred by the user-approved coverage freeze, not
unfinished Phase 3 acceptance requirements. Separate architecture Phase 6 work remains pending.

Historical migration status below is not a new Phase 5 authorization:
The earlier plan is superseded by the user-selected order: lifecycle/input,
common services, then a build-gated FFXIV adapter. The extracted runtime remains
separate from the newly restored, optional pre-payload FFXIV bootstrap plan.
The correction is accepted by the parent Gate 1/preload review. Phase 5 may
resume. Phase 5 now separates platform, graphics, and common-service responsibilities. This is not a claim of
native FFXIV injection or live-game activation.

## Historical continuation context

The earlier user-prioritized FFXIV API continuation described mirroring the pinned
upstream API in idiomatic Rust. Its promoted namespace map is
`native/generated/{application,client,common,component,havok,interop,shader,sqex,std}/`.
The maintained `native/std` and `native/support` roots compose the generated declarations without
replacing their explicit allocator or callback contracts. Its native wrapper keeps unstable game
layouts distinct from the stable plugin C wire API. This is a partial full-surface foundation, not
a full client port or complete FFXIV API, and makes no claim of safe native dereference or game
activation. It is historical context for the frozen foundation, not a new
whole-upstream-coverage claim or Phase 5 start.
The `VERIFIED_FFXIV_BUILDS` allowlist remains empty, no game binary has been validated, and
there is no live native game proof. Dalamud remains a behavioral-only reference and is not needed
for this slice.

## Accepted references

- [Plugin API](plugin-api.md) is the accepted ABI, lifecycle, ownership, and
  loader contract.
- [Startup policy](startup-policy.md) is authoritative for bootstrap ownership,
  required early compatibility patches, startup ordering, and evidence limits.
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
- `andromeda-ffxiv-api` owns the pinned generated Rust FFXIV namespace and its
  native layout/call declarations; `andromeda-ffxiv-sdk` is a compatibility
  facade/reexport for generated types and the native-context capability. The
  adapter owns exact-build profile admission and context construction. The
  generated FFXIV C header and C++ typed shims are now an implementation
  accepted bounded implementation over `AnNativeApiV1` and the existing Rust dispatch. The game SDK
  may depend on the generic ABI for canonical
  status/header/protocol values, but no base SDK/common/runtime package depends
  on a concrete game package.
- `andromeda-adapter-ffxiv` owns the build-gated FFXIV provider, identity and
  version policy, resolver/profile fixtures, adapter game behavior, and chat
  hook; it does not restore the retired player C interface or snapshot seam.
  `andromeda-lib/src/composition.rs` is the sole builtin registration point;
  the `ffxiv` feature is optional and off by default, and
  `VERIFIED_FFXIV_BUILDS` remains empty.
- The bounded native layout slice is owned by `andromeda-ffxiv-api/src/native/client/game/`,
  separate from its stable plugin C wire declarations. Its fixtures independently assert sizes,
  alignments, and offsets, and golden-byte reads use `offset_of!`; this is layout evidence only,
  not live native game proof.
- Parent continuation evidence passes `cargo check --workspace`, Windows GNU/Wine tests for
  `andromeda-ffxiv-api` (4), `andromeda-ffxiv-sdk` (5), and `andromeda-adapter-ffxiv` (17),
  `cargo fmt`, `check_architecture` over 149 files in 11 crates,
  `check-core-isolation`, and `git diff --check`. Logs are recorded at
  `/tmp/opencode/andromeda-ffxiv-api-continuation/{check-tests,guards}.log`. A temporary one-byte
  layout shift made the golden fixture fail; restoring the layout returned the positive result.
- `andromeda-bootstrap-ffxiv` is a separate optional entry composition. Its
  basename/amd64 gate selects the required early compatibility plan, which
  completes before every payload load. Unknown executables and disabled entry
  features perform no game patches; wrong architecture fails closed. Its
  selection is OS compatibility, not verified-build trust.
- After the early plan succeeds, payload initialization installs DX11 hooks
  and then stages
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
- The adapter-owned FFXIV `/andromeda` path requests the same atomic visibility
  control. It calls the original `TryInvokeDebugCommand` first and once, only
  handles the native `-1` unknown result, and is separately build-gated. This
  is fixture/evidence coverage, not a live-game claim.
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

The generic architecture is now game-agnostic at its maintained core boundary.
Concrete FFXIV declarations, typed wrappers, and native policy live in the
three game-owned crates. The generic registry and composition root contain no
game type or game-specific selection branch; only the composition root names
the optional builtin adapter. There is no generic allowlist activation
mechanism.

### Phase 4 extraction and native transport (superseded player-wire notes)

- The former separate game header, player table, snapshot projection, and
  host-extension path are retired and must not be restored. The generic
  `andromeda-abi` C header remains unchanged. The generated FFXIV header and
  C++ typed shims now expose the accepted bounded `AnNativeApiV1` transport and
  existing Rust dispatch; they do not expose the retired player wire.
- The active Rust path uses the generated namespace with an adapter-owned,
  versioned `NativeExecutionContext` tied to the exact admitted adapter profile.
  Generic plugin ABI identity remains separate from native profile identity.
- The entry bootstrap passes process identity plus an empty version hint only
  after the early plan succeeds. The separate payload adapter interprets its
  own version file only after executable gating; the bootstrap reads no game
  file. The three restored early policies are documented in [Startup policy](startup-policy.md).
- The Phase 4 runtime correction is accepted. Gate 4 attempt 2 accepted the
  bounded native transport implementation on 2026-10-25. It covers 2,831
  descriptors, with 2,824
  lowerable rows and 7 explicit unsupported C callback registrations; frozen
  coverage is unchanged. Hook generation provides 2,714 on-demand typed
  bindings and classifies 117 static-data entries, without adding C callback
  support. Native addresses are explicitly unsafe in-process values: context
  and session checks do not prove object-pointer provenance or thread affinity.
  Bounded native copies use `CommonServices`. The production catalog is empty,
  profiles are gated, and no live FFXIV injection, production catalog
  activation, safe unload, full parity, or MSVC execution is claimed.

### Scoped native transport evidence

The GNU/Wine C/C++ client lane exercised four cases (C11 and C++17 across two
profiles) against the real factory provider, including direct, virtual, and
static rows and rejection of the seven callback-registration rows. The actual
host/session lane separately exercised negotiation, opaque context admission,
session isolation and revocation, stale contexts, re-entrant close/revoke, and
bounded dispatch. MSVC Rust target checks are compile-only; C/C++ MSVC header
compilation is unavailable because the required MSVC headers/runtime are
missing. This is therefore not evidence for all toolchains, native Windows
execution, live FFXIV injection, production catalog activation, safe unload, full
parity, or MSVC execution.

The initial parent matrix covered 227 Wine tests and 4/4 C11/C++17 client/profile
cases. Remediation reran 90 affected Wine tests and the 4 client/profile cases;
137 unchanged runtime/common/native/bootstrap tests were reused and were not
claimed as rerun. The MSVC C/C++ client-validation follow-up remains unchecked;
MSVC evidence accepted here is Rust test-graph compilation only.

## Evidence

- Current parent evidence reports 21 common-service tests and 0 entry tests in
  the core run, 56 runtime tests in both default and opt-in runs, and 17
  native-adapter tests. The corresponding phase4 logs are
  `phase4-core-wine.log`, `phase4-optin-wine.log`, and
  `phase4-adapter-wine.log`.
- The early bootstrap crate reports 16 Windows-target Wine tests in
  `.slim/deepwork/bootstrap-patch-restoration/native-patches.md`, including
  actual IAT CAS/dispatch/protection fixtures, valid trailing/repeated-DLL PE
  layouts, and an isolated MinHook continuation probe. This is native-policy
  evidence, not native FFXIV injection evidence.
- The accepted parent Gate 1 matrix is captured in
  `/tmp/opencode/andromeda-bootstrap-restoration/*.log`, including
  `real-preload.log`: entry unit suites report 6 passing and 2 ignored fixture
  cases in each feature mode; real payload `DllMain` readiness/export success
  and failed-gate/no-loader behavior pass in four fresh processes; 17 guard
  tests pass over 97 files in 11 members; and dependency graphs pass in four
  modes. A Wine-prefix host-tool timeout was resumed with the unchanged binary
  and does not alter the passing cases.
- Portable evidence reports 18 tests: ABI 4, generic SDK 8, game API 1, and
  game SDK 5 in `phase4-portable.log`.
- `phase4-plugin.log` records independently compiled C/Rust plugin probes and
  the manager integration. The old compiled plugin-manager compatibility run
  is separately recorded in `phase4-old-plugin-manager.log`, with its old Rust
  release build in `phase4-old-rust-build.log`.
- `phase4-isolation.log` proves the default `andromeda-lib` graph is game-free;
  the opt-in graph contains the adapter and game API but not the game SDK.
- `phase4-guard-tests.log` records 14 passing guard self-tests, including
  deliberate negative size/source/dependency fixtures; `phase4-guard.log`
  records the positive repository guard scanning 87 maintained code files in 10
  workspace members, with zero production source or edge allowances. The small
  FFXIV SDK import-order fix is complete; the parent will rerun the full
  workspace format check. No old common-formatting gap remains.
- The generic C/Rust probes and the old `20a5611` C/Rust DLL compatibility run
  remain passing through the current manager path. Miri is unavailable, and no
  native Windows or live-game smoke evidence exists.
- No evidence above is a native Windows/game smoke result. Wine, fixtures, and
  old compiled plugin probes establish compatibility and behavior boundaries,
  not a deployed hook or exact live FFXIV build.

### Phase 2 migration evidence (historical)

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

### Phase 3 migration evidence (historical)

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

## Correction checkpoint and next step

The historical Phase 4 patch-removal policy is withdrawn: the required early
behavior is restored behind the game-owned optional entry composition. The exact order
is SymFromAddr suppression, global OpenProcess self-duplication, then
main-image OpenProcess IAT self-`PROCESS_VM_WRITE` denial. Dalamud is only a
pinned behavioral reference; the implementation is independent and does not
copy AGPL source.

The parent Gate 1 review accepted the two entry builds and fresh-process
preload probes, with the feature-disabled and feature-enabled paths, and
confirmed the retained failed-resident owner behavior. Phase 5 may now resume
from its planned 5.1 task, now completed below. Native
Windows smoke, Miri, and exact FFXIV binary verification remain outstanding;
the payload game-API verified-build allowlist must remain unchanged.

## Runner milestone (completed in `dec403f`)

The user prioritized `andromeda-runner` before Phase 5 and authorized maintained
rendering crates instead of raw DirectX. bgfx-rs failed the Windows GNU build;
the maintained Sokol fallback initialized D3D11 in an isolated patched-build
probe. Implement the consumer under `docs/design/runner.md`: a verified supplier
snapshot with a narrow portability patch, backend-neutral cube scene, explicit
payload loading, normal teardown, and positive rendering/interop evidence.
The feasibility probe forced process exit during cleanup; do not treat that as
clean application shutdown. Normal return and runtime proof are still gates.
The user prohibits Xvfb: validate GUI behavior on the existing Wayland session
(`wayland-1`, `/run/user/1000`, confirmed socket). Do not start a new display
server or silently switch display paths; historical Xvfb probes are not current
acceptance evidence.

Native Wayland runtime smoke now passes standalone and framework modes at 240
D3D11 frames with normal process exit and real C/Rust plugin callback evidence.
Wine's target-window GDI captures were black. The user supplied a screenshot
and confirmed the cube and framework UI look good on the existing Wayland
session. It shows the cube, Andromeda's main tabs, and both example plugin panels.
The user found a routing bug: plugin UI receives no input until F12 opens the
main window. Fix capture independently of main-window visibility, retaining
game input outside interactive UI and balanced key/button ownership. The fix now
publishes generation-tagged interactive regions and keyboard intent independently
of main-window visibility. Parent verification: 63 Windows GNU/Wine core tests
pass, including actual hidden-main plugin button/checkbox outcomes and text-focus
dismissal, plus workspace check/build, formatting, and architecture guard.
The user confirmed the rebuilt runner's plugin controls work before pressing
F12 and after opening and hiding the main menu on `wayland-1`. Live input
verification is accepted; the manual runner has exited.
Retest log: `/tmp/opencode/andromeda-runner-verification/manual-input-retest.log`.
Logs: `/tmp/opencode/andromeda-runner-verification/manual-wayland.log`.

## Phase 5 subsystem splits (complete)

Phase 5.1 is complete: `platform/win32/` owns cohesive window, input, shortcut,
capture, clipboard, IME, and output modules backed by one documented state owner.
All callers use the canonical platform facade; the old Win32 backend is removed.
The review caught over-eager snapshot invalidation during repeated Present target
acceptance. The correction preserves same-target snapshots and includes a
positive routing regression that fails when unconditional invalidation is restored.
Default and opt-in Windows GNU/Wine runtime suites each pass 64 tests; common
passes 21. Parent independently reran default runtime/common suites, isolation,
formatting, and architecture checks. Evidence: `/tmp/opencode/andromeda-phase5/`.
Phase 5.2 is also complete: `graphics/dx11/` owns discovery, factory/swapchain
hooks, immutable continuations, target/resource lifetimes, and pipeline state
guards. `UiHost` retains egui execution and delegates graphics through one
resource owner. Old hook/swapchain modules are removed. Gate 2 and the structure
scan accepted the extraction; parent independently reran the 64 runtime/21 common
Wine suites, workspace check, formatting, and architecture guard.
Phase 5.3 separates common state, memory, modules, loaded-image PE, scanner,
budget, and hash concerns while retaining the live `CommonServices` facade.
Reference checks found no additional safe obsolete facade deletion. Gate 3 found
a moved-test import error; parent corrected it and freshly compiled/ran 21 common,
64 default runtime, 64 opt-in runtime, and 17 adapter tests. C/Rust layout and
plugin probes pass, as do formatting, architecture/self-tests, isolation, and
supplier provenance/self-tests.

Fresh standalone and framework runners each completed 240 D3D11 frames on the
existing Wayland session with cleanup/return true and Windows child exit zero.
Framework C plugin frames 1/120 and Rust startup were observed; targeted framework
resize/minimize/restore/F12 commands succeeded. No new screenshot or UI-click
claim is made. The cold-prefix smoke attempt hit temporary-storage capacity;
runtime proof completed using the existing owned prefix. Logs remain under
`/tmp/opencode/andromeda-phase5/`.

The previously planned Phase 6 architecture proof and documentation remains pending and is not
implied complete. The current task is the full pinned FFXIV API port, not another isolated
player-sized slice. Phase 5 evidence is not a blanket Phase 6 completion claim.
ABI, resident ownership, runner input,
early FFXIV policies, and the empty verified-build allowlist remain unchanged.
