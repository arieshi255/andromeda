# Configuration

Andromeda reads its configuration from:

```text
dirs::config_dir()/Andromeda/andromeda_config.json
```

On Windows this is normally the user's application-data directory, followed by
`Andromeda/andromeda_config.json`. Edit that file while Andromeda is stopped;
configuration is read during payload startup and is not live-reloaded. The
payload configures the UI shortcut before hook installation; this does not
change the startup ABI.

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

The bootstrap passes the process name and an empty optional version hint through
the unchanged `StartupConfig` span ABI. It does not read a game version file,
identify a game, or apply process/symbol patches. The selected adapter owns
game-specific version interpretation and reads its own version file only after
its executable identity gate.

The FFXIV runtime feature is optional and off by default. There is no
configuration switch that enables an unverified game build: the production
verified-build allowlist remains empty, and unknown processes receive no game
startup action. The `/andromeda` command and FFXIV-specific support remain
gated integration surfaces. This configuration lane makes no claim of a live
game installation, native Windows hook success, or live FFXIV support.
