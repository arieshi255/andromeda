# Plugin developer quickstart

This is the source-tree guide for the local plugin API reference. It describes
the current generic ABI, not a live-game permission or a trusted FFXIV profile.

## Generate local HTML

Requirements are installed `cargo`/`rustdoc` from this repository's
`rust-toolchain.toml`, Cargo's locked cache, and **Doxygen 1.18.x**. The
generator never fetches dependencies (`--locked --offline`), publishes, deploys,
or changes the checked-in sources.

From the repository root, run the exact default invocation:

```sh
python3 scripts/generate-plugin-docs.py --output target/plugin-docs
```

The script records the exact invocation, tool versions, Cargo/Doxygen commands,
and output manifest in `target/plugin-docs/generation.json`. It validates the
root index links before succeeding. An absolute output is also supported, for
example `--output /tmp/opencode/andromeda-plugin-docs`. FFXIV rustdoc is an
optional bounded step (`--ffxiv-timeout 180`); if it times out or cannot build
offline, the generic docs still succeed and the generated index states that the
FFXIV Rust reference was omitted. Use `--require-ffxiv` when omission is not
acceptable. The generated root is `target/plugin-docs/index.html`.

The source of truth for the C surface is
[`andromeda.h`](../andromeda-abi/include/andromeda.h),
[`andromeda_commands.h`](../andromeda-abi/include/andromeda_commands.h), and
[`andromeda_lifecycle.h`](../andromeda-abi/include/andromeda_lifecycle.h).
The canonical Rust wrappers are in
[`andromeda-sdk`](../andromeda-sdk/src/lib.rs) and the dependency-free ABI is
in [`andromeda-abi`](../andromeda-abi/src/lib.rs). The checked-in C consumer
fixture is [`commands_client.c`](../scripts/ffxiv-api-fixtures/commands_client.c)
and the Rust plugin's command registration is in
[`examples/plugins/rust/src/lib.rs`](../examples/plugins/rust/src/lib.rs).

## Quickstart manifest

The loader expects a flat plugin directory. Copy the built DLL and a manifest
next to it; `binary` is relative to that directory. This generic manifest does
not request a game adapter:

```json
{
  "id": "com.example.hello",
  "name": "Hello plugin",
  "binary": "hello.dll",
  "abi_major": 1,
  "required_interfaces": []
}
```

The exported entry is `andromeda_plugin_entry`; it negotiates the versioned
`AnPluginV1` descriptor. A plugin is trusted native code inside the host process:
the ABI is versioned, but it is not a sandbox.

## Registering a command in C

The following is intentionally a small, compilable shape using the exact
types in `andromeda_commands.h`. `AnStr` is a borrowed span; registration
copies the token, while invocation spans remain valid only during the callback.
The host's session context is the first argument to every table operation.

```c
#include "andromeda_commands.h"

static const AnCommandsV1 *commands;
static void *session;
static AnCommandSubscription subscription;

static AnStatus AN_CALL on_command(
    void *userdata, const AnCommandInvocationV1 *invocation)
{
    (void)userdata;
    (void)invocation; /* inspect borrowed token/arguments before returning */
    return AN_OK;
}

AnStatus begin_commands(const AnHostV1 *host)
{
    const void *table = NULL;
    AnStatus status = host->query_interface(
        host->session_context,
        (AnStr){(const uint8_t *)AN_COMMANDS_NAMESPACE,
                sizeof(AN_COMMANDS_NAMESPACE) - 1},
        AN_COMMANDS_MAJOR, 0, sizeof(AnCommandsV1), &table);
    if (status != AN_OK || table == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    commands = (const AnCommandsV1 *)table;
    session = host->session_context;
    return commands->register_command(
        session, (AnStr){(const uint8_t *)"hello", 5},
        on_command, NULL, &subscription, sizeof(subscription));
}

AnStatus end_commands(void)
{
    AnSubscriptionStateV1 state;
    AnStatus status = commands->unregister(
        session, subscription, &state, sizeof(state));
    if (status != AN_OK) {
        return status;
    }
    if ((state.flags & AN_SUBSCRIPTION_CLOSED) == 0) {
        return AN_STATUS_NOT_READY;
    }
    /* quiescence never waits: retry this operation at a safe lifecycle point. */
    status = commands->quiescence(
        session, subscription, &state, sizeof(state));
    if (status != AN_OK) {
        return status;
    }
    if ((state.flags & AN_SUBSCRIPTION_QUIESCENT) == 0) {
        return AN_STATUS_NOT_READY;
    }
    return commands->release(session, subscription);
}
```

`unregister` closes admission but callbacks may still be in flight. Call
`quiescence` again as required by the service until
`AN_SUBSCRIPTION_QUIESCENT` is observed; only then may `release` reclaim the
registration. Do not destroy callback `userdata` before that point. The
reference fixture's shorter `commands_client_end` works because its controlled
host reports both flags from `unregister`; general plugins must not assume that.

## Registering a command in Rust

`Host` and `Commands` are borrowed, session-bound views. `register_static`
requires a `'static` handler that is `Send + Sync`; a function item stored in a
static function pointer satisfies that bound, as in the real Rust example:

```rust
use andromeda_sdk::{CommandInvocation, Host, Result, Status};

fn on_command(invocation: CommandInvocation<'_>) -> Result<()> {
    let _token = invocation.token();
    let _arguments = invocation.arguments();
    Ok(())
}

static HANDLER: fn(CommandInvocation<'_>) -> Result<()> = on_command;

fn register_and_close(host: &Host<'_>) -> Result<()> {
    let commands = host.commands()?;
    let handle = commands.register_static("rust-open", &HANDLER)?;
    let state = commands.unregister(handle)?;
    if !state.is_closed() {
        return Err(Status(-7)); // AN_STATUS_NOT_READY
    }
    let state = commands.quiescence(handle)?;
    if !state.is_quiescent() {
        return Err(Status(-7)); // retry at a later safe lifecycle point
    }
    commands.release(handle)
}
```

For a persistent registration, retain the `CommandHandle` and perform the same
close → quiescence → release sequence while a valid `Commands` view is
available. The current `Plugin::stop(&mut self, reason)` callback does not
provide a `Host`, so it is incorrect to invent a stop-time `Host::commands()`
call or to assume that dropping `CommandHandle` unregisters anything. The
checked-in example registers `rust-open` during `start`; its complete behavior
is linked above and should be kept synchronized with the SDK.

## Lifecycle, threads, and residency

* Entry, start, frame, and stop callbacks follow the host's callback-thread
  contract. `Host`, `Commands`, and borrowed invocation data are not `Send` or
  `Sync`; do not move them or their borrowed spans to worker threads. Copy data
  before queueing work, and synchronize plugin-owned state yourself.
* Command callbacks run synchronously on the native caller's thread, not on a
  guaranteed UI thread. A non-`AN_OK` callback result or Rust panic faults the
  owning session. Keep callbacks short and return an error deliberately.
* Revocation, session closure, and stale handles are normal outcomes. Preserve
  the returned `AnStatus`; do not use an output structure after a failed call.
* Names are process-wide unique, ASCII `[A-Za-z0-9_-]`, one to 64 bytes, and
  `andromeda` is reserved. Invocation token and argument spans are borrowed
  until callback return.
* Plugins are resident for process lifetime; cooperative disable is not DLL
  unload. Never rely on `Drop` to release host resources or on a worker thread
  to outlive the plugin's owned state. See the
  [lifecycle design](design/plugin-lifecycle-events.md) and
  [plugin API contract](design/plugin-api.md) for the full boundary.

The [generated Rust and C reference index](../target/plugin-docs/index.html)
is API documentation only. The optional FFXIV
namespace is generated from the checked-in public crate and headers; it does
not establish executable identity, profile authorization, native execution, or
live-game support.
