# Bootstrap and startup policy

Status: FFXIV early-bootstrap correction accepted by the parent Gate 1 review
(2026-10-23). This document is authoritative for ownership, ordering,
activation, failure behavior, and evidence limits. It does not claim native
FFXIV injection or live-game validation.

## Ownership and required order

FFXIV's three compatibility patches are required for the intended DLL-injection
path and therefore run **before** the entry DLL calls `LoadLibrary` for the
payload. They are owned by the optional, game-specific
`andromeda-bootstrap-ffxiv` crate, composed into `andromeda-entry` only when the
entry `ffxiv` feature is enabled. That feature is off by default. The generic
entry contract remains neutral; the optional crate implements the shared early
bootstrap adapter/plan contract.

The early selection gate is deliberately narrower than production game trust:

```text
entry feature enabled
-> executable basename is ffxiv_dx11.exe (case-insensitive)
-> architecture is amd64
-> prepare a deferred FFXIV early plan
-> initialize MinHook exactly once
-> install the plan before every payload LoadLibrary path
-> only then load the generic payload
```

An unknown executable, a disabled feature, or a non-FFXIV basename performs
zero FFXIV patch operations. The known basename with the wrong architecture is
an explicit failure and performs no patch operation. This basename/architecture
selection is an OS-compatibility gate, not a verified game-build or trust
decision; it does not read `ffxivgame.ver` or consult the payload allowlist.

The plan installs the exact three policies in this order:

1. globally suppress `dbghelp!SymFromAddr` by returning false and setting
   `ERROR_NOT_SUPPORTED`;
2. globally detour `kernel32!OpenProcess`: a self-process request receives a
   `DuplicateHandle` of the current-process pseudo-handle with the requested
   access and inherit flag, while every other request calls the original once
   with unchanged arguments, result, and last-error behavior;
3. patch the main-image `kernel32!OpenProcess` IAT entry: a self-process
   request containing `PROCESS_VM_WRITE` returns null with
   `ERROR_ACCESS_DENIED`, while all other requests follow the captured import
   pointer chain unchanged.

These are the restored Andromeda policies, independently implemented. Dalamud
is a pinned behavioral reference only; its `xivfixes.cpp` uses
`SymInitialize` and a global-import strategy, not this direct
`SymFromAddr`/main-IAT combination. No Dalamud code, PDB metadata edits, or
silent API substitution is part of this implementation.

## Native lifetime and failure policy

Entry checks the MinHook initialization result before invoking the plan. Native
state is published before direct hooks are enabled or an IAT CAS is attempted.
The IAT writer validates the actual PE64 main image and changes the actual
aligned slot only when its captured original pointer still matches. A competing
pointer leaves the slot untouched. Protection restoration and all native calls
are checked.

The early plan is one-shot. A failure is permanently `FailedResident`: the
payload load is blocked, there is no retry, and no hook, trampoline, module
lease, or partially installed native owner is unloaded. The retained plan and
owners remain alive for the process lifetime. This failure boundary applies to
every payload loading path, not only the normal startup route.

## Payload boundary and separate runtime adapter

After explicit `AndromedaInitialize` succeeds through its preflight pin, the
entry DLL loads `andromeda.dll` and uses the
[versioned handshake](startup-handshake.md), including borrowed UTF-8 spans and
the empty diagnostic version hint. Readiness requires a valid payload acknowledgement.
The legacy by-value export remains available for old callers. The payload's optional `ffxiv` feature and
`andromeda-adapter-ffxiv` are a separate, post-load runtime composition. The
payload build is generic when that feature is disabled; its runtime adapter
uses the exact reviewed executable catalog in
`andromeda-adapter-ffxiv/src/profiles/reviewed.rs`. Its existing registration is
not a live-execution claim or permission to admit additional builds.

Payload adapter failure is not early-bootstrap failure: as covered by the Phase
4 runtime fixtures, it deactivates/unpublishes only the adapter, retains its
native owners, and allows generic common services, UI, graphics, and ordinary
plugin staging to continue. This does not weaken the permanent pre-payload
failure gate.

The intended build boundaries are explicit and must not be conflated:

```text
cargo build -p andromeda-entry --features ffxiv
  -> entry plus optional early FFXIV bootstrap composition

cargo build -p andromeda-lib --features ffxiv
  -> payload plus optional post-load FFXIV API/adapter composition
```

The two optional feature selections do not change the plugin ABI or startup
span contract. With the entry feature disabled, the entry performs no game
patches. With the feature enabled, unknown processes still perform none.

## Evidence and limits

The bootstrap correction artifact is
`.slim/deepwork/bootstrap-patch-restoration/native-patches.md`; its current
fixture record reports 16 Windows-target Wine tests, including actual synthetic
IAT slot dispatch/CAS mismatch/protection checks and an isolated MinHook
continuation probe. Those fixtures establish native-policy and ownership
boundaries, not native FFXIV injection, a deployed game hook, or exact-build
support.

The accepted Gate 1 evidence is captured in
`/tmp/opencode/andromeda-bootstrap-restoration/*.log`, including the resumed
`real-preload.log`. Parent matrix results include 16 native Wine tests, entry
unit suites with 6 passing plus 2 ignored fixture cases in each feature mode,
real payload DLL `DllMain` readiness/export success and failed-gate/no-loader
results across four fresh processes, 17 guard tests over 97 files in 11
members, and dependency-graph checks across four modes. One Wine-prefix host
tool timeout was resumed with the unchanged binary; it does not alter the
recorded passing cases.

The entry preload artifact
`.slim/deepwork/bootstrap-patch-restoration/preload-gate.md` and its script
checks record the generic gate and fresh-process boundaries. Gate acceptance
covers the correction and preload behavior, not native Windows/live-FFXIV
validation. The feature-disabled entry remains generic and does not restore
FFXIV patches; the early compatibility composition is game-scoped and
off-by-default.

The production FFXIV API/adapter allowlist remains empty. A supplied exact
binary, reviewed identity, and native Windows evidence are still required
before production game activation is claimed.
