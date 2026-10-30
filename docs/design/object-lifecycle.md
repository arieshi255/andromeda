# Synchronous native object lifecycle

`game.object_lifecycle` v1.0 supplies optional, **game-neutral**, filtered native
PRE/POST callbacks. The selected adapter describes and drives actual operations.
This is not rendering, framework polling, a copied event queue or a universal
native object-lifetime tracker. The base host/plugin ABI and existing framework,
interception and copied client-state interfaces are unchanged.

## Ownership and interface

- Canonical Rust/C wire contract: `andromeda-abi/src/object_lifecycle.rs` and
  `include/andromeda_object_lifecycle.h`. Windows x64 sizes: handle32,
  operation32, filter40, event80, table56 bytes.
- Generic implementation: `andromeda-common/src/object_lifecycle/`. It reuses
  `callbacks::Registry` for start activation, session/owner/generation identity,
  admission, quotas, physical quiescence, sticky faults and revoked cleanup.
  There are no concrete game names, hooks, layouts or types in this core.
- Adapter ownership: operation IDs, payload schemas, native sources and their
  caller/thread/receiver validity requirements. No plugin API installs hooks.
- Existing generic host stop/quarantine and `EventDrainGroup` compose services;
  there is no new game-specific plugin-loading or rendering logic.

The table provides `describe`, `subscribe`, `unsubscribe`, `quiescence` and
`release`. `describe` returns a fixed payload size (0–4096) and capabilities
indicating receiver availability in PRE and/or POST. `PRE_ONLY` operations reject
POST subscription with UNSUPPORTED and never dispatch POST. Unknown operations return
NOT_FOUND. Capability declarations describe schemas, not proof that native setup
has already happened or that a particular game object currently exists.

Each session has 128 outstanding handles for this service, separately from other
services' quotas. Closed but unreleased handles count. Typed owner/session/tag
checks reject foreign handles; release advances the slot generation. Owned
cleanup remains available after ordinary session/runtime access is revoked.

### Subscriber-free source bypass

Open registrations are counted per operation by a generic registry-owned interest
membership. Pending successful start counts for discovery readiness, but does not
activate delivery. Unsubscribe, session close and sticky fault close membership
immediately; release, captured candidate Arcs and repeated close do not keep it
alive or decrement twice. Owner close makes all source hints false.

Adapters may check `has_interest` before reading native identity, and skip source
discovery entirely when `has_any_interest` is false. The hint grants no execution
permission: interested calls still perform the same runtime/provider checks,
filter/cutoff snapshot and physical callback/session admission. Idle resident
routes use `original_only`, retaining same-object/operation reentry exclusion
without inspecting the receiver or locking/scanning the registration registry.
This also blocks a listener registered by the native original from joining a
recursive instance of the current operation.

## Filters and ordering

Each registration selects one operation, one phase and one filter:

| Filter | Meaning |
| --- | --- |
| ALL | Every published object for that operation; no overloaded sentinel ID |
| ID | Exact numeric ID, including 0 |
| NAME | Exact case-sensitive bytes, length 1–128, copied on registration |

Unused fields and reserved bytes must be zero. Filter identity/name are supplied
by the adapter and captured before PRE; native edits do not change which POST
registrations belong to that same operation. The service snapshots one registration
cutoff for both phases, in global registration order. Subscriptions added from
PRE, the original, or POST cannot join the current invocation's POST tail.
Cancellation/release is checked again at admission: a captured closed handle
cannot revive old userdata, even after its slot is reused by a new generation.

After successful plugin start:

1. Matching PRE callbacks execute synchronously on the native caller.
2. The original executes once and its actual return value is preserved.
3. Unless PRE_ONLY, matching POST callbacks execute after the original returns, with
   ORIGINAL_RETURNED and the updated payload.

Lifecycle delivery does **not** suppress the original or transactionally edit
arguments. `game.interception` remains the separate mutable/suppressible protocol.
Lifecycle callbacks may use native pointers/APIs under their normal rules;
their side effects are not rolled back on callback failure. A failed callback
faults/closes its session, blocks its captured POST, and leaves healthy sessions
and the original progressing. The host quarantines without unsafe stop/unload.

Same-owner, same-operation, same-receiver recursion is original-only. Different
objects/operations may nest; independent native threads may overlap. Plugins
must synchronize shared state and must not wait on a future game/render callback.
No service/session/registry lock spans plugin code or the original. Slow plugins
can still stall their native caller. The driver uses an `FnOnce` original and
never catches/retries a failing original; no native-fault recovery is implied.

## Borrowed views and shutdown

Event/name/payload buffers are callback-scoped views. `receiver` is the original
native address only when RECEIVER_VALID is set, otherwise null. Payload schemas
may contain borrowed native pointers, with their existing native thread, count,
type and lifetime obligations. Copying a pointer is not a lifetime extension.
The callback boundary grants no extra receiver validity beyond that scope;
ordinary native API rules still govern any retained address. There is no new
object registration/epoch tracker or blanket ban on using other native APIs.

Destructive operations may use PRE_ONLY to omit the entire POST view, as addon
Finalize does. Other operations that omit post receiver capability but still
publish POST must also omit invalidated pointees from that payload. The generic
service does not inspect native objects to make those adapter promises true.
No borrowed receiver is put into a deferred queue.

Callback registration admission measures actual callback execution. Participant
session admission additionally survives through original/POST completion, so
normal stop cannot destroy plugin state while the original may consume native
effects of PRE. Stop closes admission and polls across later render frames;
neither game nor renderer waits for the other. Closed POST callbacks do not run.
Handle cleanup/quiescence does not confer native object ownership or make
premature native frees safe. A loaded/faulted module remains resident as before.

## FFXIV routes and staged expansion

Schemas live in `andromeda-ffxiv-api/src/object_lifecycle.rs` and
`include/andromeda_ffxiv_object_lifecycle.h`; native sources are in
`andromeda-adapter-ffxiv/src/events/lifecycle.rs` and `addon_initialization.rs`.

| Operation | Genuine source | View |
| --- | --- | --- |
| ADDON_REFRESH | AtkUnitManager.RefreshAddon binding9050f3def796, slot10, and routed OnRefresh slot51 | Original AtkUnitBase receiver, fixed32-byte name snapshot/ID, borrowed AtkValue pointer/count, native bool result in POST; nested manager→virtual yields one pair |
| Addon operations | 16 virtual operations /31 phases; see [addon lifecycle](addon-lifecycle.md) | Borrowed receiver/pointees, operation-specific scalars/results; Finalize is PRE-only |
| Agent operations | Eight inherited/base virtual methods /16 phases; see [agent lifecycle](agent-lifecycle.md) | Original receiver/current AgentModule ID, operation-specific borrowed payloads |

Existing-object discovery runs from the native framework callback, using current
UI interfaces. A selected shared AtkUnitBase.Initialize hook enrolls new/recreated
addons before the original can dispatch their first Setup, without a tick/refresh.
The bootstrap worker installs it with data/code resolution only. The addon
manager is acquired through the existing GetRaptureAtkModule
binding319d284805d3 and the generated AtkModule base pointer field. The authoritative
source's offset0 inheritance is used without inventing/building a new Rapture
layout. The initial representative milestone resolved one Show implementation
from AgentLobby. Resident per-vtable copies now cover current/recreated agents
and loaded addons, preserving concrete overrides and aliased-slot identity.
OnGameEvent and addon ReceiveEvent use a narrow two-ID generated supplement;
frozen metadata/layouts/catalog profiles are unchanged. See
[agent-lifecycle.md](agent-lifecycle.md) and [addon-lifecycle.md](addon-lifecycle.md)
for discovery timing, table ownership, generated-original-call behavior and
unsupported foreign-vptr coexistence. First Setup through the shared native
initialization path is covered before discovery; past events and arbitrary
initialization overrides bypassing that entry are not reconstructed.
Identity is resolved on the native caller from the current UI/AgentModule array;
no native receiver/ID cache survives for later delivery.

Each source rechecks runtime authorization/provider admission on native entry.
Provider-only revocation, runtime revocation, unknown identity or failed reads
chain the original without new plugin callbacks. Admitted operations are not
forcibly interrupted. Hooks, modules and trampolines retain their existing
resident ownership/cancellation policy.

One bootstrap data-table signature lookup is added for initialization; no new
per-tick scan, source clone/build or renewed native-object lifetime policy is
introduced. Only the selected additive supplements change the
internal execution profile; it does not replace/promote the frozen catalog.
The31/16 phase inventories concern routed native virtual calls, **not complete
Dalamud event/interception parity** or events from every possible direct/generated
call path. Generated wrappers bypass table events for their directly requested
method; native subcalls retain ordinary routed/hooked behavior.

## Initial representative evidence

`/tmp/opencode/andromeda-object-lifecycle/{preflight-fixed,reviewed,final}/`
archives exact commands, environment/CWD, exits, diagnostics, source/input and
binary hashes. The original failed preflight is retained separately (one missing
test constant import, fixed before the positive bodies).

The independent C consumer executes through actual installed MinHooks into
independently compiled C originals. Native originals observe edits to the real
addon X/AtkValue and agent AddonId fields; POST reads updated values/results.
Exact name/ID filtering, shared-target identity, unknown receiver fallback,
faulted-session/no-late-POST behavior, cleanup with a live healthy control, and
immediate provider/runtime-revoked original-only fallback are positively observed.
Another-engine fixture exercises the real generic host with no FFXIV feature,
including stop while PRE and then the original are independently blocked,
healthy rendering, fresh post-cleanup publication and peer-service fault gating.

Windows GNU/Wine results: 10 ABI, 87 common, 52 adapter (4 ignored) and 31 opt-in
host-loader tests, plus separately executed native/C bodies; final default-feature
loader tests and workspace/focused-format/architecture/isolation/diff guards pass.
Framework/interception/native example regression bodies also execute. Unrelated
Wine clipboard/UI full-suite failures are neither rerun nor relabeled passing.
These fixtures are not native Windows/MSVC, live-game, deployment, coexistence or
safe-unload validation. No new commit or live launch occurred.

Later expanded-agent/addon evidence supersedes the original two-route limit but
does not relabel those original fixtures; see [agent-lifecycle.md](agent-lifecycle.md)
and [addon-lifecycle.md](addon-lifecycle.md).
