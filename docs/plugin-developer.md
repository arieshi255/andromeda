# Plugin developer quickstart

This is the source-tree guide for the local plugin API reference. It describes
the current generic ABI, not a live-game permission or a trusted FFXIV profile.

To extend the runtime itself, see [adding a game or supported game version](game-support.md),
including the separate native-binding and sheet-schema compatibility decisions.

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
The optional render-owner action service is declared in
[`andromeda_ui_actions.h`](../andromeda-abi/include/andromeda_ui_actions.h).
The canonical Rust wrappers are in
[`andromeda-sdk`](../andromeda-sdk/src/lib.rs) and the dependency-free ABI is
in [`andromeda-abi`](../andromeda-abi/src/lib.rs). The checked-in C consumer
fixture is [`commands_client.c`](../scripts/ffxiv-api-fixtures/commands_client.c)
and the Rust plugin's command registration is in
[`examples/plugins/rust/src/lib.rs`](../examples/plugins/rust/src/lib.rs).

## Quickstart manifest

Repository packages contain a root `plugin.json` and their DLLs/assets. The
runtime installs each package into `Andromeda/plugins/<id>/<version>/`; `binary`
and `logo` are relative to that version directory. This generic manifest does
not request a game adapter:

```json
{
  "id": "com.example.hello",
  "version": "1.0.0",
  "name": "Hello plugin",
  "description": "A short description shown in the installed plugin list.",
  "binary": "hello.dll",
  "abi_major": 1,
  "hot_update": false,
  "required_interfaces": [],
  "dependencies": {}
}
```

`name` and `description` are optional presentation metadata. The host displays
the description independently of load errors; error details are available on
the plugin card's tooltip. Older manifests still load and use a readable name
derived from the ID, with the full ID in the description slot. Open and settings
buttons are enabled only when the loaded plugin registers those UI actions.

`version` is a semantic version (`major.minor.patch`), separate from `abi_major`.
Declare hard plugin dependencies with a map such as
`"dependencies": {"com.example.core": "^1.0.0"}`. Dependencies are resolved and
installed together, and must be Active before the dependent's entry/start runs.
See [repositories and versioned packages](plugin-repositories.md) for the JSON
index format, ZIP layout, hosting, update policy, and controlled verification.

`hot_update` is optional and defaults to `false`, so existing manifests remain
restart-only. A new plugin ID is staged immediately and its first activation is
queued; this is not the resident-update contract described below. To opt an
already resident plugin into hot update, **both the old and new manifests** must
set `hot_update` to `true`, and the package must be a single-DLL package: any
companion/private DLL makes the update restart-only. The host also requires no
active or pending dependents.

The plugin's stop operation must synchronously retire all plugin-owned workers,
callbacks, hooks, and other process-facing resources before it returns. Do not
return while a worker can still execute plugin code or while a host callback or
hook can still enter the plugin. The old DLL is retained resident, not unloaded;
there is no plugin state migration. Replacement loading is asynchronous, and a
stop, load, or activation failure results in restart-required activation. These
are host admission checks and plugin promises, not a guarantee that arbitrary
native code is safe to replace or that state is compatible. Existing
`richpresence` and `discordbridge` packages must remain at the default (`false`)
setting.

### Opt in to hot updates

1. Audit the plugin's stop callback. It must return success only after its own
   workers have exited and its hooks, callbacks, and other process-facing work
   cannot run again. Do not enable this for a plugin that merely signals a
   worker to stop or detaches its thread.
2. Ship an initial **repository-managed**, versioned ZIP with a root
   `plugin.json` containing `"hot_update": true`. Keep its `id` stable. Package
   only the plugin DLL (plus non-DLL assets); a companion DLL in either version
   makes the update restart-only. Existing installations whose manifest omitted
   the flag cannot hot-update to an opted-in release: they must restart once
   after installing the opted-in version.
3. Build the replacement DLL, increment the manifest's semantic `version`, and
   keep `"hot_update": true` in its root `plugin.json`. Publish a new archive
   and repository-index release with its own `download_url` and SHA-256; the
   host installs it under a separate `<id>/<version>` directory. Do not replace
   the files of an installed version.
4. In **All Plugins**, review the new release and confirm the update. If the
   running plugin has no active or pending dependents and the safety checks
   pass, Andromeda queues its stop and loads the new version asynchronously.
   Check the installed plugin's **version and state** afterward: *activation
   queued* is not proof that the new version is Active. If the update reports
   *restart required* or fails, restart the host to activate the selected
   version; do not assume the old DLL was unloaded.

Use the [controlled native two-version test](plugin-repositories.md#controlled-verification) as a
verification example before opting in your own plugin. Hot update does not
preserve in-memory plugin state or guarantee that a plugin's native dependencies
are isolated from older loaded versions.

Legacy flat manifests remain readable for local development and existing
fixtures. A missing version cannot satisfy a versioned dependency, and an
existing flat plugin ID blocks a managed install rather than being overwritten.

### Plugin logos and supported games

Set `"logo": "assets/hello.png"` to ship a logo with your plugin. Paths are relative
to the version directory, just like `binary`; package the image at that path.
Use PNG (recommended for transparency) or JPEG, at most 512 × 512 pixels and
4 MiB. The Windows image decoder reads the first frame once during discovery;
the UI preserves its aspect ratio. Absent, missing, invalid, or out-of-directory
logos fall back to the first letter of the plugin's display name without blocking
plugin loading. Restart to pick up artwork changes.

Cards show the manifest's existing `games` constraints. Each entry can include
an optional display `name`, falling back to its `id`:

```json
"games": [{ "id": "game.ffxiv", "name": "Final Fantasy XIV" }]
```

Multiple games and declared versions are displayed together. The optional name
is presentation-only; IDs, versions, and fingerprints still govern compatibility.
Omitted or empty `games` lists display **Game independent** (or **Game-specific
build** when a top-level fingerprint is present). These labels describe declared
support, not a successful compatibility check; load status is shown separately.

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

## Opening plugin-owned windows

`ui.actions` is an optional capability independent of `ui.immediate`. A Rust
plugin opts in explicitly with `Plugin::HAS_MAIN_UI` and/or
`Plugin::HAS_CONFIG_UI`, then implements `open_main_ui` and/or
`open_config_ui`. The SDK registers its trampolines during `start`; old hosts
that do not publish `ui.actions` continue without action capabilities. The
callbacks run on the render owner immediately before that plugin's normal frame
callback and receive a frame-scoped `UiFrame`. Window open state remains
plugin-owned.

Native consumers query `ui.actions` and call `register_actions` with either
callback or both and plugin-owned userdata. The host never frees userdata and
closes callback admission before stop, revocation, or quarantine. Host-side
`request_open_main_ui(id)` and `request_open_config_ui(id)` target one active
plugin, coalesce duplicate requests, and dispatch on the next render pass.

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
* `hot_update: true` is an explicit native opt-in for an already resident ID,
  and must be set in both old and new manifests. It requires a single-DLL
  package on both sides and no active or pending dependents. Before returning
  from stop, synchronously retire owned workers and hooks. The old DLL is
  retained rather than unloaded, no state is migrated, and asynchronous load or
  activation failure requires a restart; these host checks are not a native
  safety guarantee.

The [generated Rust and C reference index](../target/plugin-docs/index.html)
is API documentation only. The optional FFXIV
namespace is generated from the checked-in public crate and headers; it does
not establish executable identity, profile authorization, native execution, or
live-game support.
