# FFXIV native adapter

Status: Phase 4 build-gated adapter integration, pending review (2026-10-24).
The canonical generated FFXIV Rust API and generic native-context capability are
the current foundation. `VERIFIED_FFXIV_BUILDS` is intentionally empty, so the
adapter profile is not advertised in production and this does not claim a live
FFXIV installation, a current patch match, a verified game binary, or a
force-enabled adapter.

There is no plugin-facing game-player table or handwritten player snapshot
contract. The former placeholder wire/API/provider/session path is retired.
Player access, when an exact reviewed adapter profile is admitted, is through the generated
`andromeda_ffxiv_api::native` namespace: `Control::local_player` supplies the
generated `BattleChara` pointer, while generated `Character`, `BattleChara`,
and `GameObject` storage/accessors define the native layout surface. The SDK
crate is only a compatibility facade/reexport and does not add a parallel
player model.

Generated native calls require an adapter-owned, versioned
`NativeExecutionContext` tied to the admitted exact-build adapter profile;
callers do not cast arbitrary addresses to Rust references. The context
validates module identity, generation, route, ABI, and memory bounds immediately
before each call. No generated FFXIV C header or mediated FFXIV C ABI is
implemented in this phase; those are planned separately and must not be inferred
from the Rust namespace.

The chat hook uses the generated `ShellCommands::TryInvokeDebugCommand`
callable signature. The pinned source was checked for `ProcessChatInput`; that
symbol is absent, so no duplicate generated chat signature is claimed. The
adapter retains the generated target's trampoline and module lease for the
hook generation.

## Host gating and initialization

This section describes the post-load payload adapter only. The required
pre-payload compatibility policies belong to the separate optional
`andromeda-bootstrap-ffxiv` entry composition and are selected by the entry
`ffxiv` feature, `ffxiv_dx11.exe` basename, and amd64 architecture before the
payload DLL is loaded. Early-plan failure blocks loading permanently; it is not
converted into a runtime adapter failure.

The payload initializes the adapter once on its bootstrap/control thread after
the startup version span has been copied and before plugin staging. It does not
hash or inspect game files from a render callback or `DllMain`. Initialization
uses the process-local common-services singleton and the reserved session id
`UINT64_MAX`, which is not allocated to normal plugin sessions. The empty
`VERIFIED_FFXIV_BUILDS` allowlist means an observed executable identity is
diagnostic only and can never enable the table. The pinned source commit and
profile version are logged once with the unavailable reason; initialization
failure does not fail payload startup or common/UI services.

When initialization observes a loaded module file, its actual file SHA-256 is
copied as runtime metadata; no hash is presented as verified support. The
startup version is copied into the immutable runtime state before any native
context is published. With the empty production allowlist, no native runtime
or chat hook is enabled.

Plugin manifest `games`/`fingerprint` entries remain a conservative guard in
the current manager: constrained manifests are not wildcard-matched or treated
as verified by this phase and remain inactive until real matching support is
provided. No manifest setting force-enables the FFXIV adapter.

The host integration has a test-only dependency-injection source for schema
and FFI tests. It is clearly separate from production discovery and does not
provide a public force-enable or unsafe offset switch.

The profile and native-runtime tests cover exact identity, provenance, route,
ABI/schema rejection, generation admission, retained module ownership, and
unknown-build fail-closed behavior. Phase 4 evidence is recorded under
`/tmp/opencode/andromeda-migration/phase4-*`; these are schema, fixture, and
contract results, not live-game or native Windows evidence.

The independent C and Rust example DLLs also exercise the available common
services during plugin start: each reads, modifies, verifies, and restores
plugin-owned sentinel bytes, then opens the current executable, validates its
64-byte `MZ` header, scans the first 64 bytes for the exact `MZ` signature, and
closes the module. The manager integration test counts these cross-DLL
read/write/open/scan/close callbacks and requires both DLLs to perform them.
The native mock host returns `AN_STATUS_NOT_FOUND` for these optional services,
so it continues to validate the UI-only fallback without pretending to be
runtime service evidence.

## Provenance boundary

The adapter API is source-pinned to commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` and IDA database build
`2026.10.16.0000.0000`. This document makes no latest-patch claim. Full
provenance, signatures, offsets, and runtime validation belong to the adapter
implementation lane and must be supplied before enabling a live adapter.

## Phase 4 wire-boundary retirement

The former FFXIV C header/table and snapshot contract are retired. The generic
`andromeda-abi` C header remains the only active C wire surface here. Any future
generated FFXIV C headers or mediated ABI would be a separately reviewed,
versioned design; it is planned, not implemented, and cannot provide access to
the generated native API today.
