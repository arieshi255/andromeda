# Selected-game framework delivery

`game.framework` v1.0 is an **optional, game-neutral** interface supplied by the
selected adapter. It is not a rendering callback, timer, worker, or FFXIV-only
namespace. Unsupported adapters publish no such interface. The base host/plugin
ABI and `ffxiv.client_state` remain unchanged.

## Ownership and layering

- `andromeda-abi/src/framework.rs` and `include/andromeda_framework.h` own the
  canonical Rust/C declarations: 32-byte typed handle, 40-byte tick and 64-byte
  table on Windows x64.
- `andromeda-common/src/framework/` owns registration, update/task scheduling,
  thread affinity, admission, failure state and cleanup. It imports no concrete
  game API. `EventDrainGroup` composes independently owned event services for any
  adapter.

Registration/admission ownership is now shared with synchronous interception in
`andromeda-common/src/callbacks.rs`; the framework ABI and behavior are unchanged.
- The generic plugin host binds/activates/closes services and polls quiescence.
  It contains no FFXIV hook, namespace or native data knowledge.
- FFXIV only constructs/publishes the shared service and drives its unsafe Rust
  `tick()` method from the existing verified native Framework.Tick detour. Another
  adapter can drive the same service from its own actual engine update hook.

The unsafe driver contract matters: the first actual update binds the thread;
subsequent drives from another thread and reentrant drives are rejected. A worker
must not drive it and thereby falsely advertise engine-thread affinity. The
driver is not exported through the plugin table.

## Callback contract

`subscribe_update` delivers every eligible update listener synchronously before
the original engine update. `run_on_next_tick` schedules a one-shot callback;
eligible tasks run before update listeners, in registration order within each
class. Both return typed, session/owner/slot-generation-stamped handles.

The registration cutoff is captured when dispatch starts. Registrations
linearized after that cutoff, including tasks queued from a callback, become
eligible on the next update. There is no replay, immediate-execution shortcut,
blocking wait API, task result object or delay scheduler in v1.0. One-shots close
admission when invoked; clients still release their handles after quiescence.
There are 128 outstanding update/task handles per session, including closed but
unreleased entries. This quota is separate from lifecycle/client-state quotas.

The tick contains an owner-local sequence, monotonic elapsed time and delta in
nanoseconds (first delta zero), not a native game pointer or authoritative game
simulation duration. Values may be copied; the packet pointer expires on return.
`is_framework_thread` reports affinity to the bound update thread, not an active
UI frame or permission to use another API outside its normal scope.

These synchronous callbacks do **not** consume the render dispatcher's shared
64-callback budget. There is no deferred update queue to overflow or replay.
No registry/session/clock lock is held across plugin code. Short state mutexes
are not claimed wait-free, and a slow plugin can still stall the game thread;
callbacks cannot be safely preempted.

### Explicit concurrency

Subscribing is an explicit opt-in to engine-thread execution. It can overlap
the same plugin's render callbacks. Plugins must synchronize their own shared
state without waiting for future ticks or introducing engine/render lock cycles.
Existing rendering remains render-owner serialized; existing client-state
notifications remain render-delivered. No new native object-lifetime tracker or
blanket prohibition on game/native APIs is introduced.

### Start, stop and faults

Registration is allowed during entry/start, but delivery activates only after
successful start. Failed start/revocation closes admission. Owned unsubscribe,
quiescence and release remain available for recognized retained contexts after
revocation. Release requires closed admission and physical quiescence; releasing
one's own currently executing callback returns NOT_READY.

The render owner closes all adapter services before stop. If a callback is
already admitted, the record remains Draining and stop is deferred to a later
render pass—neither the game thread nor render thread waits for the other.
Inventory remains Loaded with a pending-disable detail until stop completes.
Healthy plugins continue rendering. If rendering never resumes, stop also stays
pending; resident ownership prevents optimistic unloading or userdata cleanup.

A non-OK framework callback status closes that session's native callbacks and
records a sticky fault. Ordinary host access is rejected; the render owner
quarantines the plugin without calling stop. Already-running callbacks may
finish. Faults in one session do not suppress healthy sessions. Native faults or
unwinding across the C ABI are not made recoverable.

## Evidence and remaining work

The native fixture drives the shared service from actual installed Tick hooks
into an independently compiled C consumer. It proves affinity differs from the
subscription worker, task-before-update ordering, callbacks-before-original,
next-tick cutoff and fresh publication after completed cleanup staying quiet.
The startup no-cold-scan control and existing C event example still pass.

A separate adapter for `fixture.other_engine` publishes the exact same generic
table through the real host registry. With a callback blocked by a test barrier,
rendering continues, stop stays pending, then completes once after callback
return. Its default-feature execution has no FFXIV adapter dependency. Core tests
cover quotas, typed cleanup, failure isolation, 128 listeners independent of the
render budget, thread/reentry rejection and concurrent physical quiescence.

These are Windows GNU/Wine controlled-fixture results, not live-game/native
Windows performance or full Dalamud parity. Evidence and qualifications are in
`.slim/deepwork/plugin-lifecycle-events/framework-result.md`.

The next milestone now supplies [synchronous interception](synchronous-interception.md)
with callback-scoped mutation/suppression, deterministic ordering and original
fallback over the same generic registry. [Filtered object lifecycle](object-lifecycle.md)
now supplies representative native addon refresh/agent show pre/post scopes;
broader phases and agent overrides remain pending. Raw borrowed receivers are
never put into a deferred queue.
