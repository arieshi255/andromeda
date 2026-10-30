# FFXIV events example

Consumes `ffxiv.client_state` v1, the game-neutral `game.framework` v1 service,
and `ui.immediate`. These are optional runtime services but required by this
example's manifest; an unsupported adapter/runtime cannot start the plugin.

## Examples in `plugin.c`

| Function | Usage | Execution context |
| --- | --- | --- |
| `observed` | Login/logout/resync subscription, with a non-transition initial snapshot | Render owner |
| `framework_update` | `subscribe_update`: recurring tick, delta and elapsed time; queues work once | Native framework thread, before the original update |
| `startup_task` | `run_on_next_tick` from start: a one-shot before eligible update listeners | First eligible native tick after successful start |
| `deferred_task` | `run_on_next_tick` from an update callback: deferred work, never inline | The following native tick |
| `frame` / `panel` | Reap completed tasks without blocking; display copied counters and timings | Render callback with active frame/scope tokens |
| `stop` | Close subscriptions, cancel pending tasks, observe quiescence and release owned handles | Render owner after host-managed native quiescence |

For a plugin joining at tick **T**, the example's sequence is:

```text
start: register Update and startup_task (no callback runs during start)
T:     startup_task -> Update queues deferred_task -> original engine update
T+1:   deferred_task -> Update -> original engine update
later: Update only; both one-shots have finished
```

The UI displays the actual owner-local tick numbers, update count, delta/elapsed
milliseconds, completed one-shots and queued/run ticks. These times are monotonic
service measurements, not authoritative game simulation durations.

## Threads and ownership

Framework callbacks explicitly opt into native-thread execution and may overlap
rendering. `is_framework_thread` verifies their affinity. Counters/timings use C11
atomics; the callback-created task handle is published with release/acquire
ordering to the render owner. The displayed statistics are independent reads,
not a coherent multi-field game-state snapshot. Existing client-state counters
remain render-owner-only and need no new cross-thread access.

The example owns at most three framework handles: Update plus two one-shots.
One-shot execution closes admission but does **not** release its quota slot.
`cleanup_framework_handle` polls each task once per frame, releasing it only when
closed and physically quiescent. It never waits for a future tick or releases a
currently executing callback. Stop also cancels tasks that never ran. Partial
start failure rolls back earlier subscriptions without expecting a stop call.

Copying values in these callbacks is this example's design, not an API prohibition on
game/native calls. Other interfaces remain usable subject to their own thread,
scope and lifetime requirements. Render-owner delivery does not grant game-thread
affinity; UI drawing needs an active frame. You may copy and retain the complete
event value, but its borrowed packet pointer expires when the callback returns.
Framework tick pointers are likewise callback-scoped; this example retains only
their scalar values. Do not call frame-only UI from framework callbacks, wait
for rendering, or block a framework callback waiting for a later tick.

## Client-state semantics

Login is a sampled game-framework observation, not authentication or world
readiness. Logout includes native Type/Code when valid. Events are delivered on
the host render owner, not the native hook thread. A late subscriber receives no
synthetic Login or history. FIFO retention is bounded; RESYNC replaces lost
pending transitions with the current baseline and reports cumulative loss.

Build offline with the installed Windows GNU C compiler:

```sh
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -shared -static-libgcc \
  -Iandromeda-abi/include -Iandromeda-ffxiv-api/include \
  examples/plugins/ffxiv-events/plugin.c -o target/andromeda_ffxiv_events.dll
```

The runtime must be built with its optional `ffxiv` feature and select its
supported executable build. Copying/staging the DLL plus `plugin.json` is a
separate manual deployment action; the verification fixture never deploys it.
No dependency on Dalamud, game-object pointers or native bindings is required
by this plugin. The read-only probe export is used by controlled tests to
observe the actual example callbacks; it does not produce events. The separate
framework probe exposes atomic counters/ticks and owned-handle bits only when
built with `ANDROMEDA_EXAMPLE_FIXTURE` by the delivery verifier. Normal builds do
not export it. It is not an application-facing interface or a native producer.

The controlled Windows GNU/Wine delivery fixture executes the actual compiled
plugin through native Tick hooks. It verifies startup-task ordering, callback
deferral, overlapping rendering on a different thread, completed-task release, stop before a
queued task executes, and quota-induced partial-start rollback. No live-game
execution, automatic deployment or unload-safety claim follows from that proof.
