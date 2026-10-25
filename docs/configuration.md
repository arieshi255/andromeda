# Configuration

Andromeda reads its configuration from:

```text
dirs::config_dir()/Andromeda/andromeda_config.json
```

On Windows this is normally the user's application-data directory, followed by
`Andromeda/andromeda_config.json`. Edit that file while Andromeda is stopped;
configuration is read during explicit entry initialization/payload startup and
is not live-reloaded. The payload configures the UI shortcut before hook
installation; this does not change the startup ABI.

## UI shortcut

The global UI shortcut is stored as the canonical JSON string `uiShortcut`.
The default is `F12`, replacing the previous Insert-key capture toggle (not the
original main-window toggle):

```json
{
  "devBuild": true,
  "latestVersion": "0.0.1",
  "checkForUpdates": true,
  "plugins": [],
  "seenPlugins": [],
  "uiShortcut": "F12"
}
```

Modifiers are optional and must precede exactly one key. Canonical modifier
order is `Ctrl+Alt+Shift`, regardless of input casing. Examples:

```json
{ "uiShortcut": "Ctrl+F10" }
{ "uiShortcut": "Ctrl+Shift+F10" }
{ "uiShortcut": "Ctrl+Alt+Shift+F10" }
{ "uiShortcut": "Shift+PageUp" }
```

Accepted keys are `F1` through `F24`, `A` through `Z`, `0` through `9`, and
bounded navigation keys: `Backspace`, `Tab`, `Enter`, `Escape`, `Space`,
`PageUp`, `PageDown`, `Home`, `End`, `Left`, `Up`, `Right`, `Down`, `Insert`,
and `Delete`. Key and modifier names are case-insensitive; serialization emits
the canonical spelling. Windows/Win, Meta, Super, and duplicate or misplaced
modifiers are rejected.

Omitting `uiShortcut` from an older configuration preserves the existing
configuration and uses the default `F12` in memory. An unknown or invalid
shortcut is rejected; the existing file is preserved and is never silently
overwritten with a default. If the file is absent, unreadable, or invalid at
startup, the payload logs a warning and uses `F12` in memory.

## Startup and game adapter boundaries

The entry DLL's optional `ffxiv` feature composes the game-owned
`andromeda-bootstrap-ffxiv` plan before every payload `LoadLibrary`. Only the
known `ffxiv_dx11.exe` basename on amd64 selects the OS-compatibility plan;
unknown executables, disabled features, and wrong basenames receive zero game
patches, while the known basename with a wrong architecture fails closed. This
selection does not read a game version file and is not a verified-build trust
decision.

After the early plan succeeds, the bootstrap passes the process name and an
empty optional version hint through the unchanged `StartupConfig` span ABI.
The payload's separate optional `ffxiv` feature composes the post-load adapter,
which owns game-specific version interpretation and reads its own version file
only after its executable identity gate. Its production
`VERIFIED_FFXIV_BUILDS` allowlist remains empty.

The two build boundaries are independent: build the entry with
`cargo build -p andromeda-entry --features ffxiv` for early compatibility, and
build the payload with `cargo build -p andromeda-lib --features ffxiv` for the
optional runtime API/adapter. Neither changes the plugin ABI or startup spans.
The early plan's permanent failed-resident gate blocks payload loading on
partial native failure; post-load adapter failure continues generic common/UI
startup as covered by the Phase 4 runtime fixtures. The `/andromeda` command
and FFXIV-specific support remain gated integration surfaces. This
configuration lane makes no claim of native FFXIV injection or live FFXIV
support.
