---
status: in-progress
phase: 6
updated: 2026-10-25
---

# Game-agnostic architecture and source separation plan

> **Phase 4 native-transport note (2026-10-25):** The former FFXIV player C
> header/table and typed snapshot path described in older planning text are
> retired and must not be restored. The accepted bounded implementation
> publishes `game.ffxiv.native` major 1, minor 0 through the generic transport,
> with adapter-owned opaque contexts and generated C/C++ typed shims over the
> existing Rust API. Gate 4 attempt 2 accepted this bounded Phase 4
> implementation on 2026-10-25. It remains profile-gated with an empty
> production runtime catalog: this is not live-game injection, production
> catalog activation, safe unload, full parity, or MSVC execution.

## Goal
Make Andromeda's framework independent of any game, isolate game implementations and public game APIs behind explicit adapter boundaries, and keep every first-party code file at or below 2,000 physical lines.

This began as a refactoring proposal. The earlier Phase 4 runtime extraction
and required early-bootstrap correction are accepted; Gate 4 attempt 2 accepted
the bounded native transport implementation on 2026-10-25. Phase 5 references
below remain historical planning/evidence context; this closure does not claim
a new Phase 5 start. Phase 5 subsystem splits are complete; Phase 6
architecture proof and documentation remains pending.

## Context & Decisions

| Decision | Rationale | Source |
|---|---|---|
| Keep generic bootstrap contracts neutral while allowing an explicitly optional, game-owned early-bootstrap composition for required pre-payload compatibility | Required FFXIV injection behavior cannot be moved after payload loading; the early crate is selected only by feature, basename, and architecture and is not generic game knowledge | [Startup policy](../design/startup-policy.md); `.slim/deepwork/bootstrap-patch-restoration/native-patches.md` |
| Use explicit, optional builtin adapters registered at one composition root | Adding a game must not require new framework enums, namespace branches, or game-specific startup calls | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Separate a game's generated Rust API and host implementation | The generated Rust namespace is the canonical FFXIV native surface; the adapter owns profile admission and the validated native context | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Preserve generic plugin ABI while documenting game API retirement | The generic C header and ABI remain active; the former FFXIV player wire is retired rather than preserved as a second contract | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Make the FFXIV runtime feature off by default | The framework-only build must demonstrably work without linking or registering FFXIV | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Enforce 2,000 physical lines, including comments, blank lines, and tests | This is a conservative, reproducible interpretation of the requested code limit, not a way to discount oversized tests | User requirement; measured by `ref:ses_e98844fcaffeETXWBVvzHNb3jK` |
| Classify historical startup patches before moving them | The pre-extraction game-associated patches ran unconditionally in bootstrap; their timing and activation could not safely be treated as a file move | `andromeda-entry/src/patches.rs:163-174`; `ref:ses_e988e5692ffetJwffCMaJmQF2W` |

Delegation references above identify the read-only repository audit and architecture recommendation used for this plan. The file evidence below was also inspected directly.

## 1. Current problems and measured baseline

These are the historical Phase 1 physical-line counts, including untracked
first-party files, comments, blank lines, and inline tests. They are not estimates
of executable statements and are retained for comparison; the Phase 2 result is
recorded separately below.

The concrete paths and ownership descriptions in this baseline section are
intentionally historical pre-extraction references. They are retained to explain
the migration, not as current source locations.

| Current file | Lines | Responsibilities to separate |
|---|---:|---|
| `andromeda-lib/src/plugins/loader.rs` | **2,219** | Discovery, manifests, validation, DLL loading, inventory, sessions, interface lookup, dispatch, lifecycle, and tests |
| `andromeda-sdk/src/lib.rs` | **2,026** | Generic transport, common services, UI wrappers, plugin export glue, FFXIV API, and tests |
| `andromeda-lib/src/egui_backend/win32_backend.rs` | 1,283 | Window subclassing, shortcuts, capture ownership, input translation, clipboard, IME, output queues, and tests |
| `andromeda-lib/src/hooks/dx11.rs` | 1,109 | API/factory/swapchain interception, original-function registries, lifecycle, and tests |
| `andromeda-common/src/games/mod.rs` | 1,068 | Nominally generic game registry containing one concrete FFXIV implementation and its fixtures |
| `andromeda-common/src/services/mod.rs` | 821 | Memory transfers, module leases, PE inspection, scan budgets, matching, and tests |
| `andromeda-lib/src/ui/mod.rs` | 702 | Backend-neutral egui execution mixed with DX11 GPU state management and tests |

The two bold entries violate the proposed physical-line guard. Smaller mixed-responsibility files also need separation; merely moving tests until a file is 1,999 lines is not the objective.

Concrete coupling to remove:

- Bootstrap reads FFXIV's version file through a `Game::Ffxiv` branch: `andromeda-entry/src/lib.rs:88-90`.
- Bootstrap applies game-associated process/symbol patches unconditionally: `andromeda-entry/src/patches.rs:36-168`.
- The historical common-game/API paths contained closed game/version enums, FFXIV fingerprints, layouts, signatures, snapshots, and a placeholder player API; those ownership notes are superseded by the extracted adapter and generated Rust API.
- The active adapter owns exact-build profiles and the generated native surface; the generic registry does not dispatch a retired player C interface.
- The generic ABI and SDK remain game-agnostic. The former game declarations and host player helper are retired. The generated FFXIV C header and C++ typed shims now exist as an accepted bounded surface over the generic `AnNativeApiV1` transport; they do not restore the player wire or authorize live-game access.
- The runtime statically depends on the bootstrap (`andromeda-lib/Cargo.toml:12`); the runner also declares a dependency on the payload despite being a DLL-loading probe.

Existing non-game executable/fixture probes are useful common-service evidence, but do not prove architectural independence: the same binaries still include FFXIV code and do not exercise an independently registered second adapter. Native Windows/game validation remains a separate evidence gap.

## 2. Target ownership and dependency structure

Retain the existing framework crates. Add three FFXIV-owned crates, not a new crate for every subsystem:

```text
andromeda-abi/                    Generic C/Rust wire declarations only
  src/{header,status,host,plugin,runtime,memory,scan,ui}.rs
  include/andromeda.h             Generic umbrella header
  include/andromeda/              Generic component headers if needed

andromeda-sdk/                    Generic Rust plugin SDK
  src/{host,interface,status,runtime,memory,scan,plugin}.rs
  src/ui/{frame,scope,widgets}.rs
  tests/                         Tests grouped by public responsibility

andromeda-common/                 Internal framework contracts and services
  src/adapters/{contract,identity,interfaces,requests}.rs
  src/services/{memory,modules,pe,scanner,hash,budget}.rs
  src/{config,platform,...}/

andromeda-lib/                    Payload DLL: andromeda.dll
  src/composition.rs             Sole concrete-adapter registration point
  src/adapters/{registry,lifecycle}.rs
  src/plugins/                   Generic plugin host, detailed below
  src/ui/                        Egui execution, facade, main window, control
  src/platform/win32/            Window/input/clipboard/IME integration
  src/graphics/dx11/             DX11 interception and rendering resources

andromeda-entry/                  Generic proxy/bootstrap DLL
  src/{bootstrap,proxy,...}/     Early-plan gate; load payload; borrowed handoff

andromeda-bootstrap-ffxiv/        Optional FFXIV pre-payload compatibility plan
  src/{lib,plan,native,pe}.rs     Three required policies; resident owners

andromeda-ffxiv-api/              Generated Rust FFXIV native namespace
  src/native/generated/{application,client,common,component,havok,interop,shader,sqex,std}/

andromeda-ffxiv-sdk/              Compatibility facade for generated Rust API
  src/lib.rs

andromeda-adapter-ffxiv/          Native builtin game implementation
  src/{identity,profiles,resolver,player,chat,startup_patches}.rs
  tests/                         Build/profile/memory/native-hook fixtures
```

`lib.rs` and `mod.rs` should primarily declare modules and re-export intentional APIs. They must not become substitute implementation dumps.

Allowed dependency direction:

```text
generic SDK ----------------------> generic ABI
common contracts/services --------> generic ABI
FFXIV API ------------------------> generic ABI
FFXIV SDK ------------------------> generic SDK + generic ABI + FFXIV API
FFXIV adapter --------------------> common contracts/services + FFXIV API
runtime --------------------------> common + generic ABI
runtime composition --------------> optional FFXIV adapter
entry optional composition -------> optional FFXIV early-bootstrap plan
bootstrap ------------------------> generic startup/config/platform contracts
```

Forbidden edges:

- Generic ABI/SDK/common contracts -> any concrete game crate.
- An adapter -> runtime internals, egui, DX11, plugin-manager state, or bootstrap.
- Payload -> bootstrap, or bootstrap -> payload as a Rust library dependency. The DLL boundary is a runtime loading boundary.
- Base SDK -> game SDK -> base SDK cycles.

Where bootstrap and runtime genuinely share Windows export signatures or hook utilities, keep those neutral primitives in narrowly scoped common/platform modules; do not duplicate them or import the other DLL. The runner should load DLLs dynamically and depend only on contracts it actually uses.

## 3. Internal adapter and interface contracts

These are **internal Rust contracts within the payload build**, not a Rust ABI across independently compiled DLLs. Native plugins continue to use the existing C ABI.

- **Identity:** use a stable `GameId` string/newtype, not an expanding `Game` enum. Generic process observations contain executable/module identity, architecture, fingerprint scope/algorithm, and optional diagnostic hints. Each adapter owns its version grammar and acceptance policy.
- **Registration:** the composition root registers adapter factories. The registry does not contain a concrete-game `match`. Initially support statically linked builtins only; runtime adapter DLL discovery is out of scope.
- **Selection:** probes produce unsupported, candidate, verified, or failed outcomes with diagnostics. Ambiguous verified candidates do not silently win by registration order. Common services and UI remain available with no selected adapter.
- **Preparation:** fingerprint verification and module inspection occur on a control worker, outside `DllMain` and the Present callback. An observed hash never becomes a trusted hash automatically.
- **Interfaces:** adapters publish immutable tables with namespace, independent major/minor, initialized size, and retained provider ownership. Generic lookup is by namespace/major and compatibility requirements, not by game name.
- **Session bridge:** adapter callbacks use host-provided session validation/access, not private imports from the plugin loader or casts of arbitrary host context pointers. Preserve the existing leading `session_context` convention; do not add a game-context argument to existing C callbacks.
- **UI requests:** adapters receive a narrow, thread-safe `UiRequest::OpenMainWindow` sink. FFXIV's chat hook signals that sink; it must not import the window implementation or call egui/graphics code.
- **Affinity:** each operation declares its calling requirements. Present is not a universal game-update thread. Game-thread operations remain unavailable until that adapter provides a proven scheduling/hook path.
- **Lifetime:** disable new publication before draining callbacks. Retain table storage, adapter code, trampolines, and module leases while cached calls/hooks remain possible. Session revocation and provider availability are checked on cached calls as well as lookup.
- **Owner loss:** preserve conservative quarantine/restart-required behavior; do not move potentially `!Send` plugin state or call its cleanup on a replacement thread.

The common interface registry can register framework-owned `common.*` and `ui.immediate` tables using the same lookup mechanism. It must reject conflicting namespace/major publications rather than allow a game adapter to replace a common service.

No universal player/character/HP model belongs in the core. The former FFXIV player C interface is retired; generated Rust native access remains game-owned and adapter-profile-gated.

## 4. File responsibility splits

| Existing area | Proposed cohesive modules |
|---|---|
| `plugins/loader.rs` | `manifest.rs`, `discovery.rs`, `native_loader.rs`, `catalog.rs`, `session.rs`, `manager.rs`, `dispatch.rs`, `interfaces.rs`; `mod.rs` only exports |
| `andromeda-sdk/src/lib.rs` | Generic modules shown above; game wrappers move to the game SDK; export macro/trampolines stay in `plugin.rs`; tests split by feature |
| Win32 backend | `window.rs`, `input.rs`, `shortcut.rs`, `capture.rs`, `clipboard.rs`, `ime.rs`, `output.rs`; explicit state ownership, not a new global per file |
| DX11 hooks | `discovery.rs`, `factory_hooks.rs`, `swapchain_hooks.rs`, `continuations.rs`, `targets.rs`, `resources.rs`, `state_guard.rs` |
| `ui/mod.rs` | Egui frame execution stays in UI; COM/pipeline backup and restoration move to DX11; input/platform output stay behind the platform boundary |
| Common services | Separate memory transfer, module leases, PE parsing, scanner, hashing, and budget accounting; preserve one deliberate service ownership model |
| Common game registry | Generic contract/registry responsibilities split from the concrete FFXIV implementation, not just renamed into another generic folder |

Prefer roughly 200–600 lines for cohesive implementation modules; smaller wiring modules are fine. This is guidance, not a reason to merge unrelated small modules. Tests may use private sibling modules or integration fixtures, but receive the same hard line cap. Avoid cyclic sibling imports and broad `pub` visibility merely to make extraction compile.

## 5. Compatibility and startup policy

### Plugin wire compatibility

Preserve `andromeda_plugin_entry`, all existing generic table prefixes, status
values, calling conventions, and callback ownership/thread rules. The former
FFXIV player namespace/table/header and snapshot projection are retired; they
are not an active compatibility contract.

The active FFXIV path is generated Rust through the adapter-owned,
versioned opaque context and exact-build profile. Generated FFXIV C headers and
C++ typed shims accompany the generic `AnNativeApiV1` wire declaration. The
accepted bounded implementation remains adapter-profile gated; the generic ABI
remains independent of native adapter-profile identity. Native addresses are
explicitly unsafe in-process values. Context and session checks authorize an
operation but do not establish object-pointer provenance, object lifetime,
exclusivity, or thread affinity. Bounded native copies are performed through
`CommonServices`.

This is an explicit **source API migration**. Do not retain game-specific
declarations in default generic builds as a compatibility shortcut. If released
consumers later require a transition shim, decide that separately; do not create
reverse dependencies or two canonical definitions now.

### Bootstrap and startup patches

The generic entry contract remains neutral, but the user-required FFXIV
compatibility behavior is pre-payload. The optional entry `ffxiv` feature
composes `andromeda-bootstrap-ffxiv`; only `ffxiv_dx11.exe` on amd64 prepares
its plan. Feature-disabled, unknown, and wrong-basename paths perform zero game
patches; the known basename with a wrong architecture fails closed. This is an
OS-compatibility selection gate, not verified game-build trust, and it does not
read `ffxivgame.ver`.

The required sequence is:

```text
entry feature/basename/amd64 selection
-> MinHook initialize exactly once
-> SymFromAddr suppression
-> global OpenProcess self-duplication
-> main-image OpenProcess IAT self-PROCESS_VM_WRITE denial
-> payload LoadLibrary
-> payload generic/runtime initialization
-> optional post-load adapter composition and generic plugin staging
```

The early plan is one-shot. Native state is published before enabling or IAT
CAS; partial failures remain resident and permanently block every payload load
path, with no retry or unload. The separate post-load runtime adapter remains
build-gated by the empty reviewed FFXIV build allowlist; adapter failure
continues generic common/UI startup as covered by Phase 4 runtime fixtures.
See [Startup policy](../design/startup-policy.md) and the native correction
artifact for exact semantics and evidence. No Dalamud source or PDB metadata
change is used.

## Phase 1: Audit and proposal [COMPLETE]

- [x] 1.1 Measure first-party source files and identify both line-cap violations. `ref:ses_e98844fcaffeETXWBVvzHNb3jK`
- [x] 1.2 Trace game leakage through bootstrap, runtime, common services, C declarations, and Rust SDK. `ref:ses_e98844fcaffeETXWBVvzHNb3jK`
- [x] 1.3 Propose dependency direction, adapter ownership, source/wire migration, and startup-order constraints. `ref:ses_e988e5692ffetJwffCMaJmQF2W`

## Phase 2: Baseline, boundaries, and size guard [COMPLETE]

- [x] **2.1 Approve the target boundaries and compatibility/startup policy, then capture fresh baseline evidence before runtime migration.** The frozen baseline is commit `319a5bc`; its four logs are `/tmp/opencode/andromeda-migration/baseline-{check,wine,portable,plugin}.log`. The baseline excludes the untracked DLL/libmem binary-package directories, which were preserved.
- [x] 2.2 Preserve the existing C/Rust layout and negotiation fixtures, compiled example-plugin behavior, F12/main-window behavior, session revocation, native continuation forwarding, and adapter activation boundaries. This freezes the existing checks and historical ABI fixtures; it does **not** create or claim newly committed golden binary artifacts.
- [x] 2.3 Mechanically split the SDK and loader oversized files by responsibility, moving feature-owned tests with their implementation. The Phase 2 extraction is mechanical: it does not renegotiate the ABI or change runtime behavior.
- [x] 2.4 Add `scripts/check_architecture.py` and its CI workflow. The guard discovers maintained first-party sources, enforces the 2,000-physical-line cap, and has positive/negative self-tests. The captured Phase 2 repository scan covered 84 maintained source files in 7 workspace crates.
- [x] 2.5 Add dependency/source-boundary checks with a frozen, explicit legacy-violation ratchet. The Phase 2 evidence recorded 84 remaining FFXIV source allowances and 2 dependency-edge allowances; these are historical migration debt counts, not evidence that the repository is already game-agnostic. No blanket generated-code or test exemption was added.

Phase 2 validation logs are `/tmp/opencode/andromeda-migration/phase2-{check,wine,portable,plugin,guard-tests,guard,fmt}.log`.
The guard self-test log records 11 tests, including positive and negative
boundary/size/ratchet cases, and the captured repository guard log records a pass.
The parent independently reran the workspace check, Windows suites, plugin probes,
scoped formatting, and both guard checks after loader cleanup and ratchet reconciliation;
all passed. Portable ABI/SDK evidence remains valid because that code was unchanged.

The extracted files are within the hard cap. The current measured maxima are
`andromeda-sdk/src/tests.rs` at 851 lines and
`andromeda-lib/src/plugins/loader/tests.rs` at 1,117 lines; the largest
non-test implementation files are `andromeda-sdk/src/ui.rs` at 261 lines and
`andromeda-lib/src/plugins/loader/dispatch.rs` at 337 lines. The old 2,026-line
SDK and 2,219-line loader entries above remain historical baseline measurements.

Acceptance: both current size violations are eliminated with no size exemptions; guards reject deliberate size violations and new dependency violations, and baseline behavior still passes. Existing dependency violations remain individually tracked until their scheduled removal. Merely moving an oversized file into a new directory does not pass.

## Phase 3: Generic adapter and interface infrastructure [COMPLETE]

- [x] 3.1 Introduce neutral adapter IDs, observations, lifecycle outcomes, service access, and UI-request contracts in `andromeda-common/src/adapters`.
- [x] 3.2 Implement the runtime registry and composition path. Factories are registered and probed once on the control thread; duplicate factory IDs, duplicate namespace/major publications, conflicting common publications, and ambiguous verified candidates are rejected. A selected adapter is not hot-replaced, and rejected providers/adapters remain retained without disabling common services.
- [x] 3.3 Route common and adapter interface lookup through the same namespace/major registry. Common providers validate the opaque session on every lookup, while cached callbacks retain their provider and backing table. The canonical C table layouts and wire signatures are unchanged.
- [x] 3.4 Evaluate manifest requirements through the selected adapter's `matches_requirement` policy. Alternatives are OR-ed, fields within one requirement are adapter-owned AND constraints, and a missing adapter disables only constrained plugin work; common providers remain available.
- [x] 3.5 Prove the contract with the `fixture.sandbox` test adapter, independent interface majors, session-revocation races, duplicate/ambiguous selection cases, and the no-adapter/common-provider path. These are fixture tests, not production-game trust or native-game evidence.

Phase 3 left the concrete FFXIV source in its then-current common-game, ABI,
SDK, payload, and chat-hook locations. That was a historical checkpoint, not
the Phase 4 ownership model. The neutral UI request sink, atomic main-window
request path, and opaque session validator became the boundaries used by the
extracted adapter. The generic registry has no game allowlist activation path.

The Phase 4 guard retires every source and dependency allowance. Its enforced
state is zero legacy debt, with no remaining source-cleanup blocker or ratchet
exception.

Acceptance: the fixture adapter can be added/selected/queried without changing the registry, plugin loader, generic ABI/SDK, graphics, or UI. Rejected/unknown adapters leave common services and ordinary plugins working.

## Phase 4: Extract FFXIV contracts and implementation [BOUNDED ACCEPTANCE 2026-10-25]

- [x] **4.1 Reconcile the retired FFXIV player wire with the generated native transport.** The generated Rust namespace in `andromeda-ffxiv-api` remains canonical; the SDK is a compatibility facade, and adapter-owned opaque context/profile admission is the mediated path. The bounded implementation exposes `game.ffxiv.native` major 1, minor 0, generated C/C++ typed shims, and the existing Rust dispatch. Gate 4 attempt 2 accepted this bounded Phase 4 implementation on 2026-10-25.
- [x] 4.2 Move identification, version interpretation, reviewed fingerprints, source profiles, resolvers, chat hook, and their fixtures/provenance into `andromeda-adapter-ffxiv`; the retired player snapshot seam is not restored.
- [x] 4.3 Connect chat through the neutral UI-request sink and native hook/service facilities; remove direct dependencies on UI and plugin-manager internals.
- [x] 4.4 Add the runtime's optional, off-by-default `ffxiv` composition feature. `andromeda-lib/src/composition.rs` is the only concrete registration site.
- [x] 4.5 Restore the user-required pre-payload policies behind the optional game-owned `andromeda-bootstrap-ffxiv` entry composition. The exact order, feature/basename/amd64 gate, failed-resident behavior, and evidence limits are recorded in [Startup policy](../design/startup-policy.md).
- [x] 4.6 Migrate remaining bootstrap consumers: remove game/version detection and game-file reads, payload-to-bootstrap linkage, and runner-to-payload linkage. Startup spans remain ABI-compatible and the bootstrap passes an empty version hint.
- [x] **4.7 Remove stale source references in maintained documentation/examples and complete integration review.** The second Oracle gate is accepted; the maintained source guard has zero allowances.

The extraction implementation and runtime review evidence are retained, and
the early-bootstrap correction is accepted by the Gate 1 review. Gate 4 attempt
2 accepted the bounded native transport implementation on 2026-10-25. The
default core runtime graph remains game-free; the entry's optional early crate
and the payload's optional runtime adapter are distinct feature selections. The
native implementation covers 2,831 generated descriptors: 2,824 lowerable rows and 7
explicitly unsupported callback registrations. The frozen coverage is
unchanged. Hook generation covers 2,714 on-demand typed bindings plus 117
static-data classifications; this is not C callback support. The production
runtime catalog remains empty and profiles remain gated, so no native FFXIV
injection, production catalog activation, safe unload, live-game claim,
full-parity claim, or MSVC execution claim is made.

The initial parent matrix covered 227 Wine tests and 4/4 C11/C++17 client/profile
cases. Remediation reran 90 affected Wine tests and the 4 client/profile cases;
137 unchanged runtime/common/native/bootstrap tests were reused and were not
claimed as rerun. MSVC evidence is Rust test-graph compilation only, and the
MSVC C/C++ client-validation follow-up remains unchecked.

Current parent evidence reports 21 common-service tests and 0 entry tests in the
core run, 56 runtime tests in both default and opt-in runs, 17 native-adapter
tests, and 18 portable tests: ABI 4, generic SDK 8, game API 1, and game SDK 5.
The guard reports 14 self-tests, zero production source/edge allowances, and 87
maintained code files across 10 workspace members. The accepted Oracle review
confirmed failed adapter hook installation deactivates/unpublishes the adapter
while retaining owners and continues generic startup, and that snapshot prefix
validation precedes all uninitialized header/field reads. One-shot installation,
revocation, ordinary plugin frames, and common/UI availability remain covered.
The early bootstrap correction reports 16 Windows-target Wine tests in
`.slim/deepwork/bootstrap-patch-restoration/native-patches.md`; this proves
native policy fixtures, valid trailing/repeated-DLL PE layouts, and
continuation boundaries, not live FFXIV injection.

The accepted parent Gate 1 matrix is captured in
`/tmp/opencode/andromeda-bootstrap-restoration/*.log`, including
`real-preload.log`: entry unit suites report 6 passing and 2 ignored fixture
cases in each feature mode; real payload readiness/export success and
failed-gate/no-loader behavior pass in four fresh processes; 17 guard tests
pass over 97 files in 11 members; and dependency graphs pass in four modes.
A Wine-prefix host-tool timeout was resumed with the unchanged binary and does
not alter the passing cases.

## Phase 5: Remaining subsystem splits [COMPLETE]

- [x] **5.1 Separate Win32 input/capture/window/clipboard/IME/output responsibilities, keeping one documented owner and consistent capture-transition logic.** Canonical modules now live under `andromeda-lib/src/platform/win32/`; the former backend is removed. Windows GNU/Wine default and opt-in runtime suites pass 64 tests each, common passes 21, and the same-target snapshot regression includes a failing deliberate mutation. Gate 1's snapshot invalidation finding was corrected and independently verified; structure, formatting, architecture, and isolation checks pass.
- [x] 5.2 Separate graphics discovery, continuations, target lifetime, resource management, and DX11 state guards from egui frame execution. Canonical `graphics/dx11/` modules own the native paths and resources; `UiHost` delegates through one resource owner. Gate 2 and the structure scan accept the extraction; parent reran 64 runtime/21 common Wine tests and workspace/format/architecture checks. Default and opt-in runtime suites each pass 64 tests.
- [x] 5.3 Split common memory/module/scanner concerns and test fixtures into cohesive modules; remove stale compatibility paths, duplicate abstractions, and abandoned facades after reference checks. `CommonServices` remains the live facade over single-owner state, memory, modules, PE, scanner, budget, and hash responsibilities. Reference checks found no additional safe facade deletion. Gate 3's moved-test import error was fixed; parent freshly compiled and ran 21 common, 64 default/64 opt-in runtime, and 17 adapter tests. C/Rust ABI/plugin probes, formatting, architecture/isolation, and supplier checks pass.

Final Phase 5 runtime evidence uses the existing Wayland session and an owned
Wine prefix: freshly built standalone/framework runners each completed 240
D3D11 frames, normal cleanup/return, and a signaled child exit of zero. The
framework run logged C plugin frames 1/120 and Rust plugin startup. Targeted
framework resize/minimize/restore/F12 commands succeeded; this is not a fresh
visual or UI-click proof. A cold-prefix attempt hit temporary-storage capacity;
reusing the existing owned prefix completed runtime validation. Logs are under
`/tmp/opencode/andromeda-phase5/`. No native Windows/live-game claim is made.

Acceptance: bootstrap can run on an unrecognized executable without any game-owned patch or file access; the selected early plan gates payload loading permanently on failure; native hooks preserve arguments/results, resize/backbuffer release ordering, reentry protection, and lifecycle behavior.

## Phase 6: Architecture proof and documentation [PENDING]

- [ ] 6.1 Run framework-only Windows-target checks/tests with `ffxiv` disabled, using explicit package selection and dependency-tree assertions.
- [ ] 6.2 Run opt-in adapter and game-SDK checks/tests separately, including source-pinned FFXIV fixtures and ABI cross-layout checks.
- [ ] 6.3 Run successful C/Rust plugin probes on a no-adapter executable, plus fixture-adapter discovery/query/version routing and independent failure/revocation cases.
- [ ] 6.4 Run the file-size and dependency guards in CI; verify deliberate violations fail and all first-party code remains within the cap.
- [ ] 6.5 Update the accepted design documents, configuration/packaging instructions, third-party provenance, and implementation checkpoint to the actual migrated structure.

Acceptance: adding a new game means adding its adapter/API/optional SDK and a composition registration, not modifying bootstrap, common services, base SDK/ABI, plugin management, UI, or graphics.

## Verification ownership and evidence budget

| Claim | Owner | Minimum evidence |
|---|---|---|
| Core has no concrete-game dependency | Architecture/integration lane | Explicit core-package build/test without `ffxiv`; dependency graph plus scoped source-boundary check |
| Every first-party code file respects the cap | Structure/CI lane | Reproducible repository scan, including tests/examples/headers; deliberately oversized fixture rejected |
| Plugin wire contract survives extraction | ABI/SDK lane | Old compiled C/Rust plugin probes; golden size/alignment/offset/status checks; migrated game header and SDK query the same namespace/table |
| Registry truly supports unrelated games | Adapter-contract lane | Successful no-adapter common/UI probe and a distinct test-only adapter with its own ID, versions, and interface; unknown/conflicting/failing providers do not disable common services |
| Native lifetime/thread semantics survive | Platform/runtime lane | Existing positive input/window/resize/continuation and quarantine/revocation regressions, re-run after affected changes; F12 and tab interactions still work |
| Game patches stay out of unknown processes | Bootstrap/adapter lane | Feature/basename/architecture gate; fresh-process no-patch and preload probes; exact three-policy order; retained-owner failure evidence; runtime adapter failure remains generic-startup safe |

Required correction checks include `cargo build -p andromeda-entry --features ffxiv` and `cargo build -p andromeda-lib --features ffxiv`, plus the feature-disabled entry build and fresh-process preload probes. The entry feature composes only the optional early compatibility plan; the payload feature independently composes the optional post-load adapter/API. These commands and probes prove compilation and fixture boundaries, not native FFXIV injection.

`cargo check --workspace --no-default-features` alone is **not** isolation proof: workspace selection still includes concrete adapter members. Inspect the selected runtime dependency graph and execute the no-adapter success path. Windows GNU cross-checks and Wine remain supplements, not substitutes for native Windows DLL/hook validation.

## Execution constraints and stop conditions

- Plan approval preceded implementation. Preserve the existing dirty working tree; never reset unrelated work.
- Sequence contract changes before dependent writers; parallel lanes must have disjoint write scopes and one named validation owner.
- Separate mechanical extraction from intentional activation-policy changes, with reviewable commits/checkpoints and fresh-process native probes. Do not attempt rollback by unloading live hooked DLLs.
- Keep default F12/config migration, truthful plugin inventory, common memory/scan semantics, no native hot-unload, and verified-build gating intact.
- A wire-layout change, cross-thread cleanup requirement, unresolved pre-payload patch timing, or reverse dependency is a stop-and-review condition—not permission to hide the issue behind another global singleton or generic `game_api` name.
- No production verified-build activation, Vulkan/DX9 implementation, or native egui ABI is included in this refactor. The early FFXIV compatibility crate is optional OS-compatibility composition, not production game trust.

## Notes

- 2026-10-23: Confirmed the two line-cap violations directly with a first-party workspace/example/script scan; external downloaded packages and build output were excluded explicitly. `ref:ses_e98844fcaffeETXWBVvzHNb3jK`
- 2026-10-23: The approved migration began after baseline commit `319a5bc`. Phase 2 mechanical SDK/loader extraction, Phase 3 generic adapter contracts, and the Phase 4 contract/runtime extraction remain recorded. The user correction restored the optional pre-payload FFXIV plan; Gate 1 accepted the correction and Phase 5 may resume at its planned boundary. Native FFXIV injection proof remains absent.
- 2026-10-23: Plan review identified dependency-guard rollout and bootstrap-consumer migration ordering issues. Reconciled by freezing legacy violations temporarily and migrating bootstrap/patch ownership before deleting legacy APIs or asserting framework-only isolation. `ref:ses_e988e5692ffetJwffCMaJmQF2W`
