# Rich Presence

This directory is a standalone Cargo workspace containing the policy core,
Discord transport, EXD game-data reader, and loadable plugin. The plugin is
AGPL-licensed. It does not ship a Discord application ID, a Discord asset
bundle, or any private game path.

## Build, test, and stage from the checkout root

Run these commands from the repository checkout root. They select the shared
workspace at `plugins/richpresence/Cargo.toml` and use its single
`plugins/richpresence/Cargo.lock`:

```sh
cargo test --manifest-path plugins/richpresence/Cargo.toml \
  --workspace --offline --target x86_64-pc-windows-gnu
cargo check --manifest-path plugins/richpresence/Cargo.toml \
  --workspace --offline --target x86_64-pc-windows-gnu
cargo build --manifest-path plugins/richpresence/Cargo.toml \
  -p andromeda-richpresence-plugin --release --offline \
  --target x86_64-pc-windows-gnu
cargo fmt --manifest-path plugins/richpresence/Cargo.toml \
  --package andromeda-richpresence-core \
  --package andromeda-richpresence-transport \
  --package andromeda-richpresence-game-data \
  --package andromeda-richpresence-plugin -- --check
```

The release DLL is emitted at:

```text
plugins/richpresence/target/x86_64-pc-windows-gnu/release/andromeda_richpresence.dll
```

For a local, non-deploying loader fixture, stage the manifest and matching DLL
side by side in a disposable directory:

```sh
stage=target/richpresence-stage
mkdir -p "$stage"
cp plugins/richpresence/plugin/plugin.json "$stage/"
cp plugins/richpresence/target/x86_64-pc-windows-gnu/release/andromeda_richpresence.dll "$stage/"
```

The existing loader expects a flat plugin directory and a manifest whose
`binary` is relative to that directory; see the [plugin developer quickstart](../../docs/plugin-developer.md#quickstart-manifest)
and [loader design](../../docs/design/plugin-api.md). This only stages a
fixture. It does not copy files into the configured plugin directory or deploy
the plugin automatically.

## Configuration and consent

The plugin configuration is:

- Windows: `%APPDATA%/Andromeda/RichPresence/config.json` (the implementation
  falls back to `%LOCALAPPDATA%` if `%APPDATA%` is absent).
- Non-Windows development hosts: `$HOME/.config/Andromeda/RichPresence/config.json`.

The core config version is `1`, and consent defaults to `false`. A minimal
file is therefore safe but does not publish:

```json
{
  "version": 1,
  "app_id": "",
  "policy": {
    "version": 1,
    "consent_granted": false
  }
}
```

To publish, explicitly provide a valid 17–20 digit Discord application ID,
the configured FFXIV `game_path` and language, and
`policy.consent_granted: true`. The optional `assets.large_image` and
`assets.small_image` values override the generated keys. Without overrides,
the core emits `li_N` territory images, `class_N` job images, `away` while
AFK, and safe fallbacks `li_1`/`class_0`. Upload those keys to the Discord
application, or configure replacement keys that you uploaded yourself. No
application ID or asset files are included here.

## UI and command

The settings UI is implemented in `plugin/src/ui.rs`. It edits consent,
application/game settings, optional asset keys,
templates, and policy toggles. `/prp` toggles the settings window; saving is
handled by the worker and the command never changes consent by itself.

On older hosts where `input_text` is unsupported, the UI keeps status,
checkboxes, buttons, and previews available and displays a fallback message;
text can be changed through the worker JSON configuration instead.

## Scope and limitations

Implemented policy coverage includes the documented template tags and defaults,
AFK and cutscene handling, continuity-scoped FC caching when FC data is omitted
in a duty, zone-reset timestamps, bounded EXD lookups, and the settings UI.
The [FFXIV presence-state design](../../docs/design/ffxiv-presence-state.md)
records the boundary and parity matrix.

The ABI does not currently provide an operational authoritative party
identifier, and operational public-instance data is not established unless a
provider supplies a known value. Menu state, login-queue state, and a Waitingway
queue ETA are not inferred or sourced by this plugin. Localization is limited to the
selected physis/EXD language and available rows; absent localized data remains
absent. There is no automatic config-schema migration.

Known Discord IPC cancellation risks remain explicitly deferred: cancellation
can still hang or fail to reach a quiescent worker in an endpoint edge case,
and an old worker may produce a late write after a lifecycle transition. This
port makes no claim that those findings are repaired. Windows named-pipe support is
compile-checked only; Unix socket tests are not Wine tests and do not establish
Windows DLL support. A TCP bridge is not implemented.
