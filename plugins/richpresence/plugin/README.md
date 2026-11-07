# Andromeda FFXIV Rich Presence plugin

This loadable AGPL plugin requires `ffxiv.presence_state` ABI 1.2 or newer and the
required `game.ffxiv.data` ABI 1.1 interface. It copies the bounded 336-byte
snapshot on the host frame callback and performs policy-approved metadata and
Discord work from a detached worker. Metadata is copied through the host data
service; the plugin does not open game files or require a game path. A plugin
manifest is provided at [`plugin.json`](plugin.json).

## Build and local staging

Use the checkout-root commands in the [workspace README](../README.md). The
release artifact is:

```text
plugins/richpresence/target/x86_64-pc-windows-gnu/release/andromeda_richpresence.dll
```

For a disposable loader fixture, copy that DLL and `plugin.json` into one flat
directory without renaming either file. The loader manifest's `binary` field
is relative to that directory. See the existing [loader manifest quickstart](../../../docs/plugin-developer.md#quickstart-manifest)
and [plugin loader design](../../../docs/design/plugin-api.md). Documentation
does not install or deploy the DLL.

## Configuration

Publishing is disabled by default. The plugin reads:

- Windows `%APPDATA%/Andromeda/RichPresence/config.json`, falling back to
  `%LOCALAPPDATA%` if needed;
- non-Windows development `$HOME/.config/Andromeda/RichPresence/config.json`.

The core config version is `1`; omitted policy fields receive their defaults,
including `consent_granted: false`. This is a minimal non-publishing example:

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

Publishing requires an explicit valid 17–20 digit Discord application ID,
language, and `policy.consent_granted: true`. The plugin does not
contain an application ID or asset bundle. The core's normal asset keys are
`li_N` for territory loading images, `class_N` for job icons, and `away` for
AFK; upload those keys to the Discord application or set the optional
`assets.large_image`/`assets.small_image` overrides to keys you uploaded.

## UI and `/prp`

The settings surface is implemented in `src/ui.rs` and is drawn during the
host UI frame when open. It edits consent, application ID, language,
asset overrides, templates, and policy toggles. The static `/prp` command
opens or closes this settings window. It only flips the window request; it
does not grant consent or publish by itself.

The UI handles an older host that returns `AN_STATUS_UNSUPPORTED` for
`input_text`: status, checkboxes, buttons, and previews remain usable, and a
visible message directs the user to edit the worker JSON configuration for
text fields. No `UiFrame` or host pointer is retained by the worker.

The worker follows the pinned original plugin's update branches: missing player
and collection exceptions leave presence unchanged, loading is not a gate,
unavailable territory retains the previous location/image/timestamp, and unchanged activity
is not periodically resent. There is no frame/ACK/snapshot-age presence expiry.
Startup publishes `In Menus`; verified logout does likewise on ABI 1.3 hosts.
AFK/cutscene hide, consent/configuration controls, revocation and stop explicitly
clear. Stop remains non-joining by design. See the workspace README for scope.

Render callbacks can overlap worker metadata reads. They coalesce the next copied
snapshot, rather than cancel the in-progress valid update: a render-revision
equality gate formerly starved player publication under continuous frames.
Stop, host revocation and configuration/consent changes still fence publication.

### Diagnosing no Discord activity

After rebuilding and staging the DLL, open `/prp` and read **Latest worker
update**. A rising sequence only means the game snapshot arrived; **publishing
ready** means consent and the application ID passed validation. Neither proves
that Discord received an activity. The same status line now distinguishes
snapshot eligibility, metadata open/lookup failures, policy activity versus
clear, enqueue results, Discord connection/READY handshake, and a prior
activity ACK sequence. Share only that status text if seeking help; it contains
reason categories and sequences but no character names, paths, or application
IDs. An ACK for a previous activity is not proof that the *current* presence
remains active, and an enqueue result is not a Discord acknowledgment.

Default image keys (`li_N`, `class_N`, `away`) require matching assets on your
Discord application unless you choose uploaded override keys. An asset setup
issue cannot be distinguished conclusively from a delivery issue without a
real Discord observation; no client-side asset check is performed.

## Feature parity and boundaries

| Area | Status |
| --- | --- |
| Template tags and defaults | Implemented: `playername`, `fc`, `world`, `homeworld`, `dc`, `ward`, `instance`, `job`, `level`, `location`, and `status`; defaults are bounded and consent-off. |
| AFK and cutscene policy | Implemented, including status/`away` asset handling and optional hide behavior. |
| FC cache and timestamps | Upstream nonempty FC cache until logout; timestamps can reset on zone identity. |
| Shared game data | Implemented worker-only copied reads for World/DC, Territory/Place, ClassJob, and OnlineStatus through required `game.ffxiv.data` ABI 1.1. Language IDs 0–7 are supported; neutral fallback is used only when advertised by a sheet. |
| Settings UI | Implemented, including `/prp` and the older-host text-input fallback. |
| Operational party identity | Not available: the ABI has party count but no authoritative party identifier; no content ID is substituted. |
| Operational public instance | Not established: the ABI has an optional field, but absent/unknown provider data is not fabricated. |
| Menu/login queue and Waitingway ETA | Startup menus implemented; verified logout marker available from ABI 1.3. Queue/Waitingway ETA remain unavailable. |
| Localization and migration | Service language selection and available rows are supported; legacy traditional-Chinese ID 8 is unsupported, absent rows remain absent, and there is no automatic config migration. |
| Discord endpoints | Windows named pipes are compile-checked only; Unix socket tests are not Wine or Windows-DLL tests; a TCP bridge is not implemented. |

The existing IPC review remains deferred. In particular, cancellation may hang
or fail to reach a quiescent worker in an endpoint edge case, and a prior worker
may make a late write after a lifecycle transition. This plugin does not claim
those risks are repaired.

## Native presence-state boundary

The plugin consumes the copied `ffxiv.presence_state` v1.2+ snapshot. The
provider owns sampling and its thread affinity; the plugin invokes the
snapshot function from its host frame callback and copies all 336 bytes before
the callback returns. The ABI exposes producer/state-known flags, field-level
known bits, owner generation, sample sequence, continuity epoch, and sample
age. ABI 1.3 additionally distinguishes verified logout from unknown reads;
the 336-byte body is unchanged. Native pointers and login-queue estimates are
not exposed. Missing/failed reads are never guessed to mean logout.

Generated FFXIV API declarations and source-derived supplement candidates are
compile-time/schema material only. Candidate metadata is not a production
profile, native hook authorization, or proof of live source correspondence.
The Rust/unit and copied-table fixture tests cover bounded mapping, policy,
config, and fake transport exchanges; they are not live-game or native
Windows execution evidence.
