# Synchronous native interception

`game.interception` v1.0 is an optional, **game-neutral** service published by a
selected adapter. It executes on the native operation's caller, not a renderer,
worker or assumed framework thread. The base host/plugin ABI, existing copied
notifications and `game.framework` wire contract are unchanged.

## Shared core and game-specific sources

- `andromeda-abi/src/interception.rs` and `include/andromeda_interception.h` own
  the canonical Rust/C declarations: handle32, operation descriptor32, event48,
  decision24 and table56 bytes on Windows x64.
- `andromeda-common/src/callbacks.rs` owns generic session/registration identity,
  activation, admission, quota, physical quiescence, sticky faults and cleanup.
  Both framework delivery and interception now use this same registry.
- `andromeda-common/src/interception/` owns operation descriptions, deterministic
  PRE/original/POST dispatch, invocation cutoff/reentry and scratch transactions.
  It imports no concrete game types, names, offsets or native hook targets.
- Adapters supply stable opaque operation IDs, payload schemas and capability
  declarations, then drive the service from verified native sources. Plugins
  cannot install arbitrary native hooks through this table.
- Host close/stop/quarantine and service composition reuse the generic
  `AdapterEventDrain`/`EventDrainGroup` mechanisms. No concrete game logic was
  added to generic plugin loading or rendering.

## Public operations

`describe(context, operation, ...)` returns the fixed payload size and mutation/
suppression capabilities. Adapter construction rejects zero/duplicate IDs,
unknown capability bits and payload sizes outside 1–4096 bytes. Operation schemas
are adapter-owned; there is no unsafe universal interpretation of these bytes.

`subscribe(context, operation, PRE|POST, callback, userdata, ...)` returns a typed
32-byte handle. Each session has 128 outstanding interception registrations,
independently of its framework/client-state/lifecycle quotas. Closed/unreleased
entries count; release reuses a slot only with an incremented generation.
Tags, owner/session identities and generations reject accidental cross-service,
cross-session or stale cleanup. Recognized owned cleanup survives revocation.

Registration is allowed during entry/start; callbacks activate only after start
returns successfully. There is no replay or render-budget queue. One invocation
captures one registration cutoff shared by PRE and POST; listeners registered
during PRE, the original or POST cannot join that invocation's POST tail.

## Execution and transactional effects

1. PRE listeners execute in registration order across sessions.
2. The original executes exactly once unless a successful, authorized PRE
   listener requests suppression.
3. POST listeners execute with truthful ORIGINAL_CALLED/SUPPRESSED flags.

Each callback receives its own bounded, aligned scratch copy. Edits commit only
when the callback returns OK, its decision/header/reserved fields are valid,
the operation permits that phase's mutations, and its session is still live.
Invalid or failed callbacks lose **their own** edits/suppression and fault their
session; prior healthy edits remain. Later healthy sessions continue.

Suppression is sticky: a later CONTINUE does not undo it. POST cannot suppress
an operation which has already run. Read-only phase mutations are rejected, not
silently accepted. When owner revocation is observed at the before-original
handoff, pending PRE effects are discarded and the original receives baseline
inputs. Already-admitted work is not forcibly interrupted.

The generic driver accepts an `FnOnce` original, never catches and retries it,
and forwards unknown/invalid driver inputs unchanged to that closure. Same-owner,
same-operation recursion is original-only; other operations may nest. Independent
native threads may invoke the service concurrently. No registry/session lock is
held across plugins or originals. A slow callback can still stall its caller;
there is no safe callback preemption or native-fault recovery claim.

### Scope, pointers and shutdown

Event, payload and decision pointers are borrowed only through callback return.
The payload buffer is host-owned scratch, not native game storage. A schema may
define pointer-valued fields under its normal native caller/thread/lifetime
requirements; copying a pointer does not extend its pointee's lifetime. Other
game/native APIs remain usable under their own rules. Rollback covers scratch
bytes, **not** side effects through other APIs or pointers.

Registration admission tracks actual callbacks. Session admission additionally
remains retained through the rest of a native operation in which that session
participated, including the original and POST tail. Normal stop therefore cannot
destroy plugin state while the native original may still consume committed
payload data. The host closes services and polls quiescence across later render
passes, without waiting on the game thread. A closed POST registration cannot
run later from an already-captured candidate list. This is plugin admission/
ownership, not a new native game-object lifetime tracker.

A callback fault closes that session's service and uses the existing sticky
fault/host quarantine handoff. Ordinary host access and peer-service callbacks
are rejected; quarantine does not invoke an unsafe stop or unload the module.
Already-admitted callbacks may finish. Cleanup handles do not grant ownership
of native objects or make native plugins memory-safe.

## First FFXIV source

The representative operation is **class/job-change presentation**, not a player
class/job-state notification and not the full Dalamud toast/chat API.

- Schema: `andromeda-ffxiv-api/{src/interception.rs,include/andromeda_ffxiv_interception.h}`.
- Source: existing generated `UIModuleInterface.ShowTextClassChange`, frozen
  binding `1f8ee159737b`, authoritative virtual slot186, one `u32 classJobId`.
- PRE permits scalar mutation/suppression; POST is read-only.
- `events/presentation.rs` resolves/installs the typed hook during the existing
  native framework setup using the acquired original-address UI interface.
  Its detour keeps the native caller's original receiver, drives the generic
  service over copied scalar bytes and chains its retained trampoline.

Retained hook ownership is not execution authorization: every presentation
callback rechecks the selected runtime and provider admission. Revocation is
original-only immediately, even before a later framework tick notices it and
closes event-owner admission.

There is no new signature scan, generated layout rewrite, profile promotion,
native receiver cache, string-ownership redesign or worker-thread game getter.
All 2,831 frozen bindings and the existing three additive event bindings remain
unchanged. The existing exact-build and per-call runtime checks still apply.

## Evidence and next boundary

The independently compiled C consumer edits/suppresses actual calls behind an
installed MinHook into an independent C original. Its original counters and
observed scalar—not only Rust packet inspection—prove ordered mutation,
zero originals on accepted suppression, one original on rollback/fallback,
truthful POST flags, original receiver preservation and healthy progress after a
subscriber fault. After the original C registrations are released, a new healthy
C control still runs exactly once while the stopped registrations stay quiet.
Separate active-subscriber controls prove provider/runtime revocation immediately
becomes original-only, before another framework tick.

Core tests also execute malformed decisions/readonly rejection, cutoff/reentry,
original panic without retry, concurrent callers, quotas/typed cleanup and
physical quiescence. Another-engine host fixture proves nonblocking stop both
while a callback is blocked and after it returns while the original remains
blocked; pending effects/late POST are discarded and peer-service fault gating
works. This body also runs with the concrete game feature disabled.

Evidence: `/tmp/opencode/andromeda-interception/{preflight,reviewed-authority,native-final,final}/` and
`.slim/deepwork/plugin-lifecycle-events/interception-result.md`. These are
controlled Windows GNU/Wine results, not live-game/native Windows validation.
[Filtered object lifecycle](object-lifecycle.md) now reuses the shared registry
for representative addon refresh/agent show scopes. Broader phases/agent targets
and chat/toast/inventory interception remain separate milestones; their native
sources/schemas are not implied by these representative proofs.
