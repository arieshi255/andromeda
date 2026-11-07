# Explicit entry initialization

## Review sequence

Baseline: `b237316`. The user approved loader work with a review pause after each
step. All Rust implementation and targets must remain in `andromeda-entry`; no
new Rust crate or Cargo project is permitted.

1. **Approved and committed:** explicit bootstrap initialization/status contract
   and fixtures (`728c052`).
2. **Approved and committed:** early-launch loader and truthful DX11 capture readiness (`b73e48f`), using Dalamud as a
   design reference without copying its implementation.
3. **Approved and committed:** Wine wrapper using the launcher's exact runtime/prefix/environment (`cc6b4a5`).
4. **Generic handoff committed; controlled ReShade coexistence verified:** actual launcher/Dalamud/game integration remains pending.

Do not begin a later step before the current review pause is approved. No live
game injection, game-file replacement, or launcher configuration changes are
part of Step 1.

## Step 1 contract

This extends `docs/design/startup-policy.md`; the existing pre-payload gate,
native-owner retention, and legacy payload `StartupConfig` ABI remain unchanged.
New bootstraps use the separately exported [versioned handshake](startup-handshake.md)
and require its acknowledgement before reporting readiness.

The Windows x64 C ABI exports are:

```c
uint32_t WINAPI AndromedaInitialize(void *reserved);
uint32_t WINAPI AndromedaQueryStatus(AndromedaStatus *status);
```

`reserved` must be null. Status v1 is four consecutive `uint32_t` fields:
`struct_size`, `abi_version`, `state`, `error_code` (size 16, alignment 4).
Query requires size 16 and version 1 in writable, aligned caller-owned memory.
Neither export retains caller pointers. Null/alignment/size/version are checked;
valid storage remains the caller's responsibility.

Function results: `0=OK`, `1=INVALID_ARGUMENT`, `2=ABI_MISMATCH`,
`3=IN_PROGRESS`, `4=FAILED_RESIDENT`, `5=PIN_FAILED`.

States: `0=Idle`, `1=Initializing`, `2=Ready`, `3=FailedResident`.

Status error codes: `0=None`, `1=PreloadGate`, `2=PayloadLoad`,
`3=MissingPayloadExport`, `4=PayloadRejected`, `5=Panic`, `6=Internal`.

Query returns OK for any valid snapshot, including a failed state. Query never
starts initialization. State/error snapshots must be coherent and promptly
available while initialization is running.

One caller claims Idle -> Initializing. Concurrent/reentrant initialization
returns IN_PROGRESS immediately; terminal calls return OK or FAILED_RESIDENT
without repeating work. No coordinator/payload mutex may span configuration,
native installation, library loading, or a payload callback.

Before accepting initialization, pin this DLL using
`GetModuleHandleExW(FROM_ADDRESS | PIN)` and its own function address. The caller
must retain its module reference throughout calls. Pin rejection returns
PIN_FAILED without accepting initialization or changing Idle; only that
preflight rejection permits retry. All failures after acceptance are terminal:
retain owners/modules, do not unload, retry, or attempt rollback. Catch Rust
unwinding panics at the initialization boundary and report Panic; this does not
catch aborts, access violations, or foreign unwinding.

Winning initialization preserves configured payload discovery, performs the
early compatibility gate before payload LoadLibrary, and calls the existing
payload entrypoint. Ready means only successful completion of that sequence;
it does not certify hooks, rendering, capture, or live game execution.

DllMain records the module and disables thread notifications only. It must not
spawn workers, initialize, log, allocate, perform I/O, or clean up native owners.
Existing forwarding exports remain forwarders but do not auto-activate startup.
Explicit initialization is required outside loader callbacks/loader lock.

The future injector can invoke Initialize through target-side execution and
observe completion/status. Query is an in-process ABI, not cross-process pointer
marshalling. A timeout must not be interpreted as permission to unload/reinject.

## Evidence budget and ownership

The implementation specialist owns Rust coordinator tests and compilation; a
separate fixture specialist owns C ABI/export and actual DLL-load tests. Parent
reconciles artifacts, independently runs the focused checks, and reviews the
unchanged preload/failure boundaries before pausing.

Required observations: actual DLL load remains Idle without a payload; argument
rejections leave state unchanged; success invokes payload exactly once;
concurrent/reentrant calls return promptly and query remains available; accepted
failures (gate/load/export/rejection/panic) remain terminal with retained owners;
pin rejection performs no startup. Check header/Rust layout and both feature
modes. Synthetic failures must not require changes to game files or production
configuration escape hatches.

Gates: targeted GNU/Wine tests, existing bootstrap preload matrix, GNU workspace
and opt-in checks, MSVC Rust checks, formatting and architecture guards. No new
claim of native Windows or live FFXIV execution follows from Wine fixtures.

## Step 1 verification

Parent verification logs are under `target/entry-initialization/parent/`.

- Default and `ffxiv` Rust tests: 14 passed and 2 external tests ignored per mode;
  the four external preload cases passed separately.
- Actual entry DLL C/Wine hosts passed Idle-on-load, rejected-input, successful
  exactly-once startup, pin residency after releasing the host reference, and
  terminal missing-payload/missing-export/rejected-payload cases in both modes.
- C11/C++17 header probes passed. Both compiled skip-initialization controls
  failed the positive Ready assertion as expected.
- GNU workspace/entry opt-in and MSVC entry test-graph checks passed, as did
  formatting, architecture, isolation, and diff checks.
- Targeted read-only review found no major/medium contract defects.

No new Cargo project or crate was added. DX11 behavior, launcher integration,
and live game deployment have not been changed or tested by this step. Next
action is user review; do not start Step 2 until approved.

The Step 1 review follow-up replaced raw internal state handling with a private
`InitializationState` enum and explicit call-result conversion. Idle remains on
the claim path; invalid encodings fail closed. The C ABI is unchanged. Parent
reran both feature-mode suites (15 passed, 2 ignored each), actual DLL fixtures
and their negative controls, formatting, and diff checks successfully. Follow-up
logs: `target/entry-initialization/enum-parent/`. The user subsequently approved
Step 1 and authorized committing it and proceeding to Step 2.

Step 1 is committed as `728c052`. Step 2 was approved and committed as `b73e48f`. Its
approved repairs, loader positive/negative fixtures, independent assembler and
runtime state-preservation checks, DX11 arming fixtures and real rendering
integration passed parent verification. The payload suite passed serialized;
the earlier parallel clipboard failure remains recorded as a limitation. See
`docs/design/early-launch-loader.md` for evidence and review notes. Step 3 is in
complete and committed as `cc6b4a5` under `docs/design/wine-loader-wrapper.md`.
The user authorized Step 4 and explicitly requires game-agnostic injection
mechanics. Game-specific compatibility policy must remain separate and optional.
Runtime backend selection and launcher handoff may not assume FFXIV paths,
names or metadata. A stock XLCore arbitrary-loader handoff was not found;
source-adapter permission and provisioned runtime availability remain design
gates, not authorization to alter an installed launcher or start a live game.
The user selected Generic first, leaving XLCore patches and actual Dalamud
coexistence pending. See `docs/design/launcher-handoff.md` for the implemented
native/Wine/Proton handoff and its approved UMU lifecycle follow-up. The generic
baseline is committed as `99b8f38`; the single authorized `runinprefix` test
passed blocking completion and exit propagation and was committed as `dc33428`.
The subsequent approved generic-runner ReShade/DXVK creation-handoff repair is
verified and uncommitted, paused for review. See
`docs/design/graphics-coexistence.md` for scope, controls, evidence and limits;
launcher-specific and live-game integration remain pending.

The subsequent optional `proxy-dinput8` profile is implemented and verified in
a controlled Wine/DXVK host, with an activation-disabled control. It schedules
startup asynchronously on a DirectInput call and does not inherit pre-entry or
pre-render guarantees; see `docs/design/dinput8-proxy.md`. The requested generic
startup-participant contract is a design-only draft at
`docs/design/startup-participant.md`, not an implemented XLCore/Dalamud handoff.
Both additions remain uncommitted for review.

Generic late DX11 capture is now implemented and controlled-fixture verified:
a hidden non-target probe discovers Present/Present1 candidates and adopts an
actual existing chain on its Present thread. Late DXVK, copied ReShade/DXVK and
retained early-order cases pass real plugin-frame checks; an archived pre-fix
payload fails that same late-frame requirement despite successful startup.
See `docs/design/late-dx11-capture.md` for ownership, failure policy, evidence
and limitations. After separate user approval, the backed-up candidates were
deployed and the user confirmed F12 opens Andromeda at the FFXIV title UI.
This does not validate the optional FFXIV adapter/native services. All code
changes remain uncommitted pending review.
