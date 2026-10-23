---
status: in-progress
phase: 4
updated: 2026-10-23
---

# Game-agnostic architecture and source separation plan

## Goal
Make Andromeda's framework independent of any game, isolate game implementations and public game APIs behind explicit adapter boundaries, and keep every first-party code file at or below 2,000 physical lines.

This began as a refactoring proposal. The implementation status and evidence below
are updated as the approved migration proceeds; they do not claim that the target
architecture is complete.

## Context & Decisions

| Decision | Rationale | Source |
|---|---|---|
| Remove game knowledge from bootstrap, generic ABI/SDK, common services, plugin management, graphics, and UI | FFXIV currently leaks through all these layers; moving one registry file would not fix the dependency direction | `ref:ses_e98844fcaffeETXWBVvzHNb3jK`; `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Use explicit, optional builtin adapters registered at one composition root | Adding a game must not require new framework enums, namespace branches, or game-specific startup calls | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Separate a game's wire API, Rust SDK extension, and host implementation | Foreign-language plugins need only a game header; Rust plugins need typed wrappers; neither should depend on a native adapter | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Preserve plugin wire compatibility, document game-specific source API migration | Moving declarations does not require changing layouts or entrypoints; keeping FFXIV in the base SDK would preserve the coupling | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Make the FFXIV runtime feature off by default | The framework-only build must demonstrably work without linking or registering FFXIV | `ref:ses_e988e5692ffetJwffCMaJmQF2W` |
| Enforce 2,000 physical lines, including comments, blank lines, and tests | This is a conservative, reproducible interpretation of the requested code limit, not a way to discount oversized tests | User requirement; measured by `ref:ses_e98844fcaffeETXWBVvzHNb3jK` |
| Classify startup patches before moving them | Existing game-associated patches run unconditionally in bootstrap; their timing and activation cannot safely be treated as a file move | `andromeda-entry/src/patches.rs:163-174`; `ref:ses_e988e5692ffetJwffCMaJmQF2W` |

Delegation references above identify the read-only repository audit and architecture recommendation used for this plan. The file evidence below was also inspected directly.

## 1. Current problems and measured baseline

These are the historical Phase 1 physical-line counts, including untracked
first-party files, comments, blank lines, and inline tests. They are not estimates
of executable statements and are retained for comparison; the Phase 2 result is
recorded separately below.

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
- `andromeda-common/src/api.rs` contains closed game/version enums and FFXIV executable/version matching; `api/plugin_api.rs` contains a second, placeholder FFXIV API path.
- `andromeda-common/src/games/mod.rs` owns FFXIV fingerprints, layouts, signatures, snapshots, and command-target resolution.
- `andromeda-lib/src/plugins/game_api.rs` retains the concrete FFXIV provider state behind the registered factory; the generic registry now dispatches `game.ffxiv.player` through the namespace/major query path.
- `andromeda-abi` contains `AnFfxiv*` declarations, while the generic SDK exposes `Host::ffxiv_player()`.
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
  src/{bootstrap,proxy,...}/     Load payload; borrowed startup handoff

andromeda-ffxiv-api/              Game-owned C/Rust wire declarations
  include/andromeda_ffxiv.h
  src/player.rs

andromeda-ffxiv-sdk/              Typed extension over generic SDK + game API
  src/player.rs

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
FFXIV SDK ------------------------> generic SDK + FFXIV API
FFXIV adapter --------------------> common contracts/services + FFXIV API
runtime --------------------------> common + generic ABI
runtime composition --------------> optional FFXIV adapter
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

No universal player/character/HP model belongs in the core. `game.ffxiv.player` remains a game-owned semantic interface; other games may define completely different APIs.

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

Preserve `andromeda_plugin_entry`, all existing generic table prefixes, status values, calling conventions, and callback ownership/thread rules. Keep the `game.ffxiv.player` namespace, version, and wire layout unchanged when moving its declarations.

New C sources include `andromeda_ffxiv.h` in addition to the generic header. New Rust sources depend on `andromeda-ffxiv-sdk` and import its extension trait rather than calling a game-specific inherent method in the base SDK. Expose a generic version-aware query/validation seam for extension SDKs; it must not force every interface to use the host ABI's version number.

This is an explicit **source API migration**, not a plugin wire break. Do not retain game-specific declarations in default generic builds as a compatibility shortcut. If released consumers later require a transition shim, decide that separately; do not create reverse dependencies or two canonical definitions now.

### Bootstrap and startup patches

Bootstrap observes generic process information and loads the payload; adapters interpret game version files. Do not silently repurpose the existing startup span's meaning. Keep legacy hints optional/deprecated where possible; version the internal bootstrap/payload handoff explicitly if its layout must change, and deploy matching DLLs.

Classify every existing startup patch by ownership, purpose, required timing, and activation condition. The preferred sequence is:

```text
generic bootstrap loads payload
-> runtime initializes generic services/hook infrastructure
-> composition probes and verifies an adapter
-> verified adapter startup actions
-> generic graphics interception
-> plugin discovery and staging
```

Do not assume a patch can move after payload loading. If evidence requires a pre-payload action, stop that migration item and record a separate early-adapter/shim decision. Do not reintroduce a bootstrap dependency on FFXIV or the payload to evade this decision.

The current unconditional process/symbol interception is not a behavior to preserve for unknown games. Requiring explicit, verified adapter activation is an intentional policy correction that must be documented and tested. Patches without an established requirement should remain disabled, not automatically generalized.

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

Phase 3 leaves the concrete FFXIV source in its existing common-game, ABI, SDK,
payload `game_api`, and chat-hook locations. The neutral UI request sink,
atomic main-window request path, and opaque session validator are active runtime
boundaries; they do not by themselves extract the concrete provider or change
the wire contract. The generic registry has no game allowlist activation path.

Current guard output after Phase 3 covers 89 maintained source files in 7
workspace crates. The live ratchet has 86 remaining source allowances and 2
dependency-edge allowances: source allowances `053`, `054`, and `055` were
pruned, while later Phase 3 source additions are recorded by the ratchet. This
count is distinct from the historical Phase 2 evidence above.

Acceptance: the fixture adapter can be added/selected/queried without changing the registry, plugin loader, generic ABI/SDK, graphics, or UI. Rejected/unknown adapters leave common services and ordinary plugins working.

## Phase 4: Extract FFXIV contracts and implementation [IN PROGRESS]

- [ ] **4.1 Move FFXIV wire declarations into `andromeda-ffxiv-api`; move typed wrappers into `andromeda-ffxiv-sdk` using the generic extension seam.** ← CURRENT
- [ ] 4.2 Move identification, version interpretation, reviewed fingerprints, source profiles, resolvers, snapshots, chat hook, and their fixtures/provenance into `andromeda-adapter-ffxiv`.
- [ ] 4.3 Connect chat through the neutral UI-request sink and native hook/service facilities; remove direct dependencies on UI and plugin-manager internals.
- [ ] 4.4 Add the runtime's optional, off-by-default `ffxiv` composition feature. The composition root is the only concrete registration site.
- [ ] 4.5 Complete the patch timing/activation audit; move justified game-owned actions to adapter startup lifecycle and explicitly document disabled legacy behavior. Apply the pre-payload timing stop condition before proceeding.
- [ ] 4.6 Migrate remaining bootstrap consumers: remove game/version detection and game-file reads; remove payload-to-bootstrap dependency and unnecessary runner-to-payload linkage. Keep intermediate builds working before deleting legacy APIs.
- [ ] 4.7 Remove old `Game`/`GameVersion` dispatch and placeholder per-version APIs after a reference audit; update source migration examples/header packaging and remove all remaining legacy dependency allowances.

Acceptance: default generic ABI/SDK/common sources contain no FFXIV API declarations or policy; framework-only runtime builds do not link FFXIV. Opt-in FFXIV fixtures preserve existing wire behavior, parser/forwarding semantics, and the empty production allowlist.

## Phase 5: Remaining subsystem splits [PENDING]

- [ ] 5.1 Separate Win32 input/capture/window/clipboard/IME/output responsibilities, keeping one documented owner and consistent capture-transition logic.
- [ ] 5.2 Separate graphics discovery, continuations, target lifetime, resource management, and DX11 state guards from egui frame execution.
- [ ] 5.3 Split common memory/module/scanner concerns and test fixtures into cohesive modules; remove stale compatibility paths, duplicate abstractions, and abandoned facades after reference checks.

Acceptance: bootstrap can run on an unrecognized executable without any game-owned patch or file access; native hooks preserve arguments/results, resize/backbuffer release ordering, reentry protection, and lifecycle behavior.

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
| Game patches stay out of unknown processes | Bootstrap/adapter lane | Classified patch-order record; no-adapter startup invokes zero game actions; verified-fixture ordering checks; unresolved early requirements explicitly block only that migration item |

Expected post-migration core checks include `cargo check -p andromeda-lib --no-default-features` and explicit generic ABI/SDK/common/entry tests. FFXIV checks use the runtime feature explicitly and select the three game-owned packages. These are planned checks, not commands claimed to prove isolation today.

`cargo check --workspace --no-default-features` alone is **not** isolation proof: workspace selection still includes concrete adapter members. Inspect the selected runtime dependency graph and execute the no-adapter success path. Windows GNU cross-checks and Wine remain supplements, not substitutes for native Windows DLL/hook validation.

## Execution constraints and stop conditions

- Plan approval preceded implementation. Preserve the existing dirty working tree; never reset unrelated work.
- Sequence contract changes before dependent writers; parallel lanes must have disjoint write scopes and one named validation owner.
- Separate mechanical extraction from intentional activation-policy changes, with reviewable commits/checkpoints and fresh-process native probes. Do not attempt rollback by unloading live hooked DLLs.
- Keep default F12/config migration, truthful plugin inventory, common memory/scan semantics, no native hot-unload, and verified-build gating intact.
- A wire-layout change, cross-thread cleanup requirement, unresolved pre-payload patch timing, or reverse dependency is a stop-and-review condition—not permission to hide the issue behind another global singleton or generic `game_api` name.
- No new production game, Vulkan/DX9 implementation, native egui ABI, or FFXIV enablement is included in this refactor.

## Notes

- 2026-10-23: Confirmed the two line-cap violations directly with a first-party workspace/example/script scan; external downloaded packages and build output were excluded explicitly. `ref:ses_e98844fcaffeETXWBVvzHNb3jK`
- 2026-10-23: The approved migration began after baseline commit `319a5bc`. Phase 2 mechanical SDK/loader extraction and Phase 3 generic adapter contracts/registry are implemented. Phase 4.1 is current; extracting the concrete FFXIV API and SDK remains pending. Native Windows/game proof remains unchanged and is not implied by the migration logs.
- 2026-10-23: Plan review identified dependency-guard rollout and bootstrap-consumer migration ordering issues. Reconciled by freezing legacy violations temporarily and migrating bootstrap/patch ownership before deleting legacy APIs or asserting framework-only isolation. `ref:ses_e988e5692ffetJwffCMaJmQF2W`
