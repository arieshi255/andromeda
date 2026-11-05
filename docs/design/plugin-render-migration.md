# Serialized plugin render-owner migration

## Accepted intent and scope

KH3 changes Present threads during startup. Keep exclusive render callbacks,
session validation and callback-scoped host discovery, but do not permanently
pin plugin callbacks to the first thread. The user explicitly accepts the
compatibility caveat for plugins relying on a stable OS thread, TLS or affine
resources. Movable serialized callbacks are the default, including existing
descriptor layouts: no opt-in ABI or startup activation gate. This supersedes
the earlier optional migration-capability proposal. No timing heuristic,
DLL reload, start replay, deployment or commit is authorized by this change.
The existing DX11 lease contract remains in `dx11-render-owner-handoff.md`.

## Callback contract

Preserve `AnPluginV1` byte layout, ABI versions and `export_plugin!`. Do not add
capability fields, flags, migration traits or alternate exports. Document that
persistent state may be accessed by serialized entry/start/frame/UI-action/
lifecycle/normal-stop callbacks on different OS threads. Plugin authors must
not rely on thread-local initialization or retain thread-affine state across
callbacks. Callback-local borrowed Host/UiFrame values remain neither Send nor
Sync. Independent worker and native command callbacks retain their existing
service-specific concurrency contracts. SDK safety implications must be made
explicit rather than silently asserting arbitrary plugin state is portable.

## Host invariants

- Use an exclusive, nonblocking render-dispatch guard across owner changes and
  every render-owned plugin invocation, including lifecycle and adapter events.
  Overlap/reentrancy must defer/forward, never concurrently invoke plugin state.
- On handoff, authorize replacement-thread callbacks only after the render lane
  drains. Do not quarantine solely for an owner change. Faulted/revoked sessions
  cannot be resurrected; draining sessions retain their existing close protocol.
  Orphaned sessions must not acquire callback authority accidentally.
- Remove the global permanent restart veto. Both active and pending plugins
  remain eligible after handoff without restarting or replaying entry/start.
- A scoped callback authorization names session and callback kind. Host query
  requires a matching authorized callback; render operations additionally retain
  frame/UI checks. Wrong-session, worker, stale, nested and revoked attempts fail
  without poisoning a valid session. Scope unwinds on every callback exit.
- Do not turn general SessionAccess validation into a universal render-scope
  check. Previously acquired explicitly worker-safe APIs retain their admission,
  synchronization, revocation and lifetime rules across migration.
- Lifecycle and adapter-event passes must support serialized owner rebinding,
  authorize each actual callback's session, and exclude revoked/orphaned callbacks
  from replacement-thread delivery. Unsupported routing fails closed.
- Native commands still execute synchronously on their native caller thread;
  migration must not queue them, stop workers or introduce UI authority there.

## Bundled plugins and evidence ownership

Audit persistent state rather than treating callback-local !Send wrappers or
opaque retained contexts as inherently thread-affine. RichPresence and fixture
DiscordBridge appear eligible. Production DiscordBridge requires auditing the
existing detached worker/process lease: migration must not replay start or
replace/release the worker. Report unsupported actual affinity if discovered.

ABI/SDK writer owns unchanged-layout checks and callback-contract documentation,
including removal of the now-obsolete opt-in implementation. Host writer owns
positive A-to-B-to-A frame/lifecycle/UI/stop dispatch, revocation isolation,
pending activation, serialization/reentrancy, scope denial and worker-safe API
continuity tests. Plugin audit lane owns source-based portability assessment.
Parent reads all diffs, reconciles contracts, runs workspace/format/architecture/
isolation checks, and reviews test-body evidence. Use cached Windows GNU/Wine
inputs and existing prepared prefixes; no dependency/toolchain changes. Archive
commands, exits and raw results under `/tmp/opencode/plugin-render-migration`.
Positive tests must fail when migration is deliberately disabled where practical.
No native/live-game or deployment claim follows from these checks.

## Implemented verification

The loader uses a nonblocking exclusive lane and FIFO owner-transition retries;
callbacks stay fenced until lifecycle and service routing are consistent.
Callbacks use current-session/kind scopes, including masking native-command UI
authority. Native framework update affinity is independent and is not rebound.
The bundled RichPresence/DiscordBridge source audit found no required plugin
changes when entry/start are not replayed and detached workers remain retained.

Evidence is under `/tmp/opencode/plugin-render-migration/`: parent verification
passed 74 non-fixture loader tests, 147 common tests excluding native-service
tests, and six actual retainer/notification routing tests. The broader common
run encountered two native-scan failures; those are not a full-suite pass.
The real DiscordBridge DLL fixture passed via the prepared Wine C-drive staging
path; the script's Z-drive path was rejected. The ordinary migration regression
failed under a deliberate disable-migration mutant and passed after restoration.
Workspace and FFXIV/DX12 feature checks, formatting, architecture, isolation and
diff checks passed. The user subsequently confirmed KH3 works with the changes.
That live confirmation does not establish native Windows or other-game support.
Lifecycle/activity, handoff and resize diagnostics now log at DEBUG; genuine
observer-start failures remain warnings.
