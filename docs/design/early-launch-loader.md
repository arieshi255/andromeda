# Early-launch loader — Step 2 contract

## Scope and authority

Step 1 (`728c052`) was approved. The user authorized Step 2, with a review pause
before later steps. See `docs/design/entry-initialization.md` for the unchanged
bootstrap ABI. All Rust loader code, features and targets belong to the existing
`andromeda-entry` package. No new Rust/Cargo project, attach mode, Linux wrapper,
XLCore integration, live game launch, or game-file/configuration changes belong
to this step. ReShade's `dxgi.dll` must remain untouched.

Source-design references (not copied implementation): Dalamud
`805421f1ee2350e4e030b4f9c3a88f287e1a9b88`,
`Dalamud.Injector/GameStart.cs`, `Dalamud.Boot/rewrite_entrypoint.cpp`; XLCore
`43529419497f9ce640669271a8b65b44501d1315`,
`src/XIVLauncher.Common.Unix/UnixDalamudRunner.cs`. Those demonstrate suspended
creation, entrypoint rewriting before resume, and Win32 injection inside Wine.
They do not prove our implementation or universal hook coexistence.

## CLI and packaging

Add `rlib` to the entry library's crate types and an off-by-default `loader`
feature with a gated `andromeda-loader` binary target. Reuse dependencies.

```text
andromeda-loader launch --bootstrap ABS_DLL [--cwd ABS_DIR]
  [--timeout-ms N] -- ABS_EXE [ARG...]
```

Support Windows x64 targets only. Correctly quote arguments for Windows process
creation without a shell. Inherit environment unchanged; never print target
arguments or authentication data. Require explicit absolute paths. Timeout is
bounded initialization time; after release, wait for and propagate child exit.
The command owns its newly created child; it does not attach to existing PIDs.

## Target protocol

1. Validate executable/bootstrap PE64 identity and paths. Create the child
   suspended. Discover the mapped main image through a narrowly isolated x64
   PEB read (`NtQueryInformationProcess`); document the internal-layout dependency
   and validate remote headers/entry bounds against the expected executable.
   Do not guess a base address or trust initial RDX as a PEB pointer.
2. Save all 14 overwritten entry bytes and affected page protections. Install a
   register-neutral absolute jump to a separate RX thunk; keep context/state in
   RW memory. Restore protections and flush instruction cache.
3. Resume the primary thread. At executable entry the thunk preserves machine
   state, publishes AtEntry and parks on a shared control word without calling
   unresolved APIs. This is after import/DLL/TLS initialization, not a promise
   of execution before every possible graphics operation.
4. Controller observes AtEntry, enumerates target modules and resolves required
   functions from bounded remote PE export reads, including bounded ordinary
   forwarders. Never transplant local addresses, assume ASLR bases, or execute
   export forwarder strings. Unsupported API-set/mitigation cases fail closed.
5. Restore entry bytes and page protections and flush instruction cache before
   authorizing initialization. Configure target-side completion/release events
   and API pointers in a fixed-width, size/version-validated context.
6. Thunk loads the named bootstrap through LoadLibraryW, resolves both Step 1
   exports, calls Initialize(NULL), then QueryStatus with target-owned storage.
   Publish results, signal completion, and await controller release. Use proper
   Windows x64 call alignment and 32-byte shadow space (Windows has no red zone).
7. Controller requires init OK, query OK, status size 16/version 1/Ready/error 0.
   An event, successful library load, or IN_PROGRESS does not authorize entry.
   Only successful validation releases the thunk to the restored entrypoint.

Preserve original RSP, all GPRs, RFLAGS and floating-point/vector state. Use a
reviewed XSAVE/XRSTOR strategy sized from validated CPU/OS-enabled capabilities;
do not call XMM-only preservation full-vector preservation. Any fallback must
be explicit and justified for the supported CPU. Validate fixed context offsets
against thunk instructions and include state-preservation evidence. Avoid a
general assembly framework or relocation engine: restored entry bytes execute
at their original location. Keep thunk source and reproducible byte validation
readable, independently authored, and compatible with the chosen targets.

Do not run CreateRemoteThread while the child's primary thread is suspended.
Do not rely on a debugger/manual-mapping/proxy fallback if the early path fails.
Polling handshakes must be bounded at the controller and fail closed. Once
resumed, retain remote allocations and loaded modules until process exit.

On startup failure or timeout, terminate only the child this command created
and confirm exit. If termination fails, report it and never release entry.
No rollback, unload, reinjection, uninitialized continuation, or automatic retry
within a surviving target. Waiting for startup is valid; waiting for a rendered
frame before releasing entry would deadlock.

## DX11 capture arming

Keep ownership in the existing `andromeda-lib/src/graphics/dx11` boundary. Replace
the zero-hook success and retry loop with one-shot, truthful capture arming.
Load DXGI/D3D11 using ordinary application DLL resolution outside loader lock;
retain module references and resolve exports from those exact handles. Preserve
application-local proxies rather than forcing System32. Retain forwarded target
owners where required.

Validate the complete plan before enabling hooks: both D3D11 creators and
CreateDXGIFactory/1 are required for this supported modern DX11 path; hook
CreateDXGIFactory2 when present. Reject incompatible address aliases explicitly.
Create disabled hooks by resolved address, publish immutable originals before
enable, and mark armed only after every required hook is enabled. Never hold a
coordinator mutex across loader/native/callback work. A partial failure is
permanent failed-resident with all owners/trampolines retained; no global
MinHook cleanup or retry loop. Return payload failure when capture cannot arm.

Armed means interception installed, not that a swapchain, frame, overlay or game
API is available. Preserve the Step 1 Ready meaning and status layout.

## Evidence ownership and budget

- Loader writer: entry Cargo/features/modules/binary and entry-owned C fixtures;
  positive before-entry ordering, restored bytes/protections, state preservation,
  argument handling, rejection/timeout/owned-child cleanup, and skip-init mutant.
- DX11 writer: graphics discovery and payload hook-install call site; unit/fake
  backend plan/retention/failure tests and application-local graphics stubs.
- Parent: reconcile both lanes, independent fixture execution, real runner
  integration with positive Present/plugin evidence, final checks and review.

Require Windows GNU/Wine executions; GNU/MSVC compilation where the host permits;
formatting, architecture and isolation guards. Native Windows execution and
actual ReShade/Dalamud/game coexistence are not implied by these fixtures.
After two focused failed attempts at a capability, report the exact blocker;
do not replace the design silently or expand into later steps.

## Current status: Step 2 approved and committed

The bounded header-read repair passed its guarded small-image regressions and
the controlled launch. Subsequent failure-path and real rendering integration
also passed specialist checks; parent verification is in progress. The final
read-only capture review found one preparation-ownership defect described below;
that correction is implemented and the affected evidence passed its reruns.
The user approved Step 2; it is committed as `b73e48f`. Step 3's separate wrapper
contract is `docs/design/wine-loader-wrapper.md`.

### Initial failed implementation (historical)

The initial loader lane added the gated binary, CLI/PE logic, remote process and
export handling, and emitted thunk code inside `andromeda-entry`. Compilation
checks and four parser/thunk unit tests passed, but these do not establish the
early-launch capability. The real Wine fixture failed before bootstrap
initialization with an invalid handshake and an execute access violation.
Evidence is under `target/early-launch-loader/loader/`, including
`fixture/loader.log` and `fixture/loader-debug3.log`. These files are diagnostic
artifacts, not accepted execution evidence or a reproducible fixture suite.

After the capability-attempt budget was exhausted, implementation stopped. A
read-only technical review confirmed the following source defects:

1. GPR saves use register indices as byte displacements and overwrite the
   context header; restores use the proper GPR-array offsets.
2. A whole-context controller write destroys target-saved machine state. The
   current entry jump also clobbers RAX rather than being register-neutral.
3. Remote export-name/ordinal table reads begin past their tables; QueryStatus
   receives status header bytes as a pointer instead of the structure address.
4. Event handles are not duplicated into the existing child. Unchecked event
   waits and missing independent Continue authorization can allow entry after
   failure. Failure result codes are also overwritten with a generic value.
5. Remote-allocation destructors free live thunk/context storage before owned
   child termination is confirmed. This is consistent with the reported
   execute fault; the logs do not establish a Wine or XSAVE implementation bug.

The review additionally found insufficient executable-entry/14-byte range
validation and an RWX-to-RX allocation path rather than the intended RW-to-RX.
No workaround, graphics implementation, live game launch, installation change,
or additional Cargo project was introduced. The loader is not safe to use yet.

### First approved bounded repair (historical)

The user approved this repair plan after reviewing the failed capability run.
It authorized the repair and deterministic validation below, then one controlled
positive Wine attempt. It did not authorize a live-game test or later steps.

Repair the existing loader files only: fix offsets/table spans/address formation
and the neutral jump; separate controller/target-owned writes; duplicate target
handles and require checked waits plus a distinct Continue command; retain
remote storage until confirmed exit; strengthen entry bounds/protections.

Before another capability run, independently validate emitted instructions
against a small assembler reference, including register offsets, MOV/LEA,
branch targets, shadow space/alignment, and jump encoding. Add deterministic
export-table and failure/cleanup-order regressions. Then allow one controlled
positive Wine attempt proving bootstrap completion before executable entry.
If it fails, stop again. Only after a positive outcome should negative controls,
DX11 changes and combined runner integration proceed. Pause again if the
controlled positive attempt fails, or when Step 2 is ready for review.

### Repair evidence and the controlled attempt

The approved repair corrected the defects above. Pre-launch review also removed
the synthetic RET continuation (replaced by a register-neutral tail JMP) and
selected XSAVE64/XRSTOR64 to preserve full-width x87 pointer state. The independent
GAS reference exactly matches all 666 emitted bytes (118 instructions plus the
entry literal); a copied-dump GPR-offset mutation fails comparison. Parent
evidence: `target/early-launch-loader/parent/thunk-reference.log`, SHA-256
`4e558f8d87d00bff6a65647b00079f313efcf57b18d87e70f2da855c2b017864`.
This validates encodings, not successful target execution or runtime preservation.

The single approved controlled positive attempt then failed. Parent log:
`target/early-launch-loader/parent/controlled-positive.log`; artifacts:
`target/early-launch-loader/parent-fixtures/run.hBlg9N/`. The loader returned 1
with `Read/WriteProcessMemory partially completed (0x8007012B)` instead of the
fixture's expected child exit 23. The proof file is empty. No retry was run.

Static inspection identifies an unconditional 64 KiB remote main-image header
read in `process.rs`, while this CRT-free fixture has SizeOfImage `0x5000`
(20 KiB) and SizeOfHeaders `0x400`. That request extends beyond the mapped image
and is consistent with the reported partial-read failure. Current diagnostics
do not identify the failing address/phase, so this is not a claim of a captured
runtime stack trace. The fixture kept ordinary ASLR/relocation flags; no
mitigations were disabled to get it running.

The user approved the next bounded change: read
only validated PE header/table spans (not a fixed 64 KiB block), add phase/address
diagnostics without logging target arguments, and add a fake-reader regression
that rejects any request beyond a small mapped image. One further controlled
positive launch is authorized after those regressions pass; stop again if it
fails. No graphics integration, live game test, commit, or later-step
implementation has occurred.

## Additional graphics reference findings

Current Dalamud graphics references at the source pin above are
`Dalamud/Interface/Internal/SwapChainHelper.cs`, `InterfaceManager.AsHook.cs`,
and `InterfaceManager.AsReShadeAddon.cs`, not its optional boot debug hooks.
They locate the real FFXIV swapchain via authoritative game structures, filter
non-game presentation targets, and have explicit ReShade hook/addon paths.
That game-specific discovery should not be transplanted into Andromeda's
generic DX11 core. Their coexistence strategy is a reference, not proof that
export hooks alone guarantee ReShade compatibility. ReShade/Dalamud integration
remains a later validation step. Wine DLL overrides select or disable DLL
resolution; they do not load an arbitrary unrequested library.

## Current verification and remaining correction

The successful parent controlled run is under
`target/early-launch-loader/parent/header-repair/controlled-positive.log`, with
proof in `target/early-launch-loader/parent-fixtures/run.l4tutI/`. It records
payload initialization exactly once before child entry, Ready/error 0, restored
14-byte entry/protection, and propagated child exit 23.

Specialist failure-path checks cover missing bootstrap/exports/payload,
rejection, timeout, and a fake-ready/skip-initialization control. The rejecting
and timed-out payload process IDs are confirmed terminated. Independent
in-process execution of the actual thunk checks 16 GPRs, RSP, selected flags,
x87 and six XMM/YMM registers; a valid RAX-restore mutation fails that positive
check. This does not prove every optional CPU state component.

The real runner integration uses the early loader with a standalone Sokol host,
real payload and C example plugin in an isolated Wine prefix. It observed five
armed export hooks, swapchain interception, plugin frame callbacks and the
120-frame D3D11 summary with normal cleanup/return. These are not visual-pixel,
native Windows, live FFXIV, ReShade or Dalamud coexistence acceptance.

Final review found MinHook/adapter preparation still occurs before capture's
one-shot ownership claim, so duplicate failed/in-progress calls can repeat
preparation. The separate failure marker can race an active installer. The
required correction is to reserve the existing coordinator before all native
preparation, run preparation outside locks, and allow only that owner to publish
success/failure. Duplicate Armed/Installing/FailedResident calls must perform
zero preparation/backend work. Do not introduce a second coordinator. Parent
is rerunning the affected evidence after this correction before the review pause.
The corrected entrypoint claims the existing coordinator before invoking its
MinHook/adapter preparation closure; no external failure marker remains.

## Build and controlled checks

```sh
cargo build -p andromeda-entry --features loader
./scripts/check-entry-thunk-reference.sh
./scripts/check-entry-loader.sh --regressions
./scripts/check-dx11-arming.sh --fixture
./scripts/check-entry-loader-runner.sh --run
```

The entry package produces both `andromeda_entry.dll` and
`andromeda-loader.exe`; there is no additional Cargo package. Its `loader`
feature is off by default. Add `ffxiv` only when explicitly building the optional
bootstrap policy; the payload's independent feature remains separately selected.
The runner integration requires the current native Wayland session and uses a
dedicated Wine prefix. Scripts preserve evidence under
`target/early-launch-loader/`; they do not configure XLCore or deploy into FFXIV.

The loader owns a newly created child and waits for its exit after initialization.
It offers no attach mode, hot unload, automatic retry, Linux wrapper, or stock
XLCore integration. PEB layout assumptions, supported PE/CPU bounds, and ordinary
loader dependencies remain explicit limitations. The Step 1 Ready status and
graphics Armed status do not certify a rendered frame or game API availability.

## Parent verification record

The preparation-ownership correction is implemented: the existing coordinator
claims Installing before any MinHook, adapter, module or backend preparation;
duplicate/pending/terminal calls do not repeat it. Parent reran the affected
graphics fixtures and real runner integration successfully. Main evidence:

- `target/early-launch-loader/parent/final/`: exact assembler comparison, runtime
  state-preservation positive/mutant, entry suites (25 passed and 2 external
  tests ignored in each feature mode), and real Step 1 DLL fixture rechecks.
- `target/early-launch-loader/parent/final-reconciled/`: eight production DX11
  tests; app-local 5-hook, optional 4-hook and missing-required cases; early-loader
  runner integration with Present-driven plugin callbacks; 75 payload tests
  serialized; GNU workspace/opt-in and MSVC entry/payload checks; formatting,
  architecture and isolation guards.

An earlier full parallel payload run failed the clipboard Paste test and then
poisoned the shared UI test lock. The serialized rerun passed all 75 tests. No
platform/UI source was changed and no baseline run established that the parallel
failure predated Step 2; do not claim the default parallel full suite is green.

The loader failure-control PID checker was additionally tightened so access
denial cannot masquerade as process termination. The final failure-control
rerun passed its positive baseline and all seven controls; see
`target/early-launch-loader/parent/final-reconciled/loader-regressions.log`.
The user subsequently approved committing Step 2 and proceeding to Step 3.
No live deployment or launcher/coexistence integration is included in Step 2.
