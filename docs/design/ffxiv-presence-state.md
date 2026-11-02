# FFXIV presence state and Rich Presence boundary

Status: **The ABI 1.1 consumer and offline Rich Presence policy are
implemented. This document does not claim live-game, native-Windows, or
deployment validation.**

This document is the user-facing source of truth for the FFXIV Rich Presence
boundary. It describes what the current plugin can publish, what remains
unknown, and which tests do not establish operational parity.

## ABI 1.1 contract

The plugin requests the versioned `ffxiv.presence_state` interface, major 1,
minor 1. Its snapshot operation copies `AnFfxivPresenceStateV1`, a fixed
336-byte structure; the interface table is 24 bytes. The snapshot contains
owned fixed-width bytes and scalars, not native pointers or game-object
references.

Provider flags distinguish producer readiness, state-known status, and
character continuity. Field-level known bits cover character name, FC tag,
current/home world, job, level, online state, conditions, territory/loading,
party count, content ID, housing ward, public instance, and online-status ID.
The plugin never treats a zero value as meaningful unless its known bit is set.

`owner_generation`, `sample_sequence`, `continuity_epoch`, and
`sample_age_millis` are copied with every sample. The worker rejects stale or
out-of-order observations and clears on revoked/not-ready, continuity, age,
configuration, and frame-lapse boundaries. A logout, menu, or login-queue
assertion is not part of this ABI; absent data remains unknown rather than
being inferred.

The adapter samples generated native fields on the existing game Framework
callback, with native runtime admission and logout fencing. The plugin invokes
the copied snapshot function from the host frame callback and copies the
complete value before returning. Its worker receives only copied values; it
never follows native pointers.

## Configuration and assets

The plugin config path is `%APPDATA%/Andromeda/RichPresence/config.json` on
Windows, with the implementation's `%LOCALAPPDATA%` fallback when necessary;
non-Windows development uses `$HOME/.config/Andromeda/RichPresence/config.json`.
Version 1 defaults to consent disabled and an empty application ID:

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

Publishing additionally requires a valid explicit Discord application ID, a
configured game directory/language, and explicit consent. The policy core
uses `li_N` territory assets, `class_N` job assets, and `away` for AFK, with
`li_1` and `class_0` fallbacks. The plugin contains no application ID and no
asset bundle. Users must upload those keys to their Discord application or
configure the optional large/small asset overrides to keys they uploaded.

## Implemented feature parity

| Feature | Current status |
| --- | --- |
| Template tags/defaults | Implemented and bounded: `playername`, `fc`, `world`, `homeworld`, `dc`, `ward`, `instance`, `job`, `level`, `location`, `status`; defaults include consent false, timestamp, zone reset, AFK, party display, login-queue display, abbreviated job, and job icon policy toggles. |
| AFK/cutscene behavior | Implemented. AFK can publish status with `away` or clear entirely; cutscene can clear when configured. |
| FC behavior | Implemented with continuity-scoped caching when FC data is omitted in a duty; no content ID is hashed or used as a party ID. |
| Timestamps | Implemented with bounded sample age and optional reset on zone identity changes. |
| EXD data | Implemented with bounded, read-only physis reads for World, WorldDCGroupType, ClassJob, PlaceName, TerritoryType, OnlineStatus, and ContentFinderCondition. |
| Settings UI | Implemented, including `/prp`, consent/save controls, template previews, asset overrides, and the `input_text` unsupported fallback. |

## Deliberately unavailable or unproven parity

| Feature | Boundary |
| --- | --- |
| Operational party identity | Not available. Party count is present in the ABI, but no authoritative party identifier is supplied. The plugin does not substitute content ID or a local hash. |
| Operational public instance | Not established. The ABI has an optional public-instance field, but without a known provider value the plugin publishes no inferred instance. |
| Menu/logout state | Not available. The ABI does not assert menu or logout state, so the plugin does not infer it from missing or offline fields. |
| Login queue and Waitingway ETA | Not available. The policy model has queue fields, but no operational queue producer or Waitingway ETA integration is present. |
| Localization | Selected physis/EXD languages and available rows are used. Missing localized rows/fields remain missing; no external localization fallback is claimed. |
| Config migration | Not available. Version 1 is validated; future versions are preserved, but no automatic schema migration is supplied. |
| Windows endpoint execution | Not established. Windows named-pipe code is compiled by the Windows GNU target checks only. |
| Unix/Wine/TCP bridge | Unix socket tests are native Unix tests, not Wine tests for the Windows DLL. No TCP bridge is implemented. |

## UI and loader use

The settings UI is drawn during an active host UI frame. `/prp` toggles the
settings-window request; it does not grant consent or publish independently.
Older hosts that return `AN_STATUS_UNSUPPORTED` for `input_text` still receive
status, checkbox, button, and preview controls, with a message directing text
changes to the worker JSON configuration.

To build or test, use the checkout-root commands in the
[Rich Presence workspace README](../../plugins/richpresence/README.md). The
release artifact is:

```text
plugins/richpresence/target/x86_64-pc-windows-gnu/release/andromeda_richpresence.dll
```

For a non-deploying fixture, copy that DLL and
`plugins/richpresence/plugin/plugin.json` into one flat staging directory.
The manifest's `binary` is relative to that directory. The existing loader
layout and manifest rules are documented in the [plugin developer
quickstart](../plugin-developer.md#quickstart-manifest) and [plugin API
design](plugin-api.md); this document does not instruct automatic deployment.

## Deferred IPC risks

The Discord IPC boundary remains a known deferred risk. Cancellation can hang
or fail to reach a quiescent worker in an endpoint edge case, and a previous
worker may issue a late write after a lifecycle transition. The Rich Presence
port does not claim those findings are repaired, and its consent default
remains disabled.

## Native source and evidence boundary

The generated FFXIV API namespace and its source-derived supplement
candidates are compile-time/schema inputs. They do not authorize a production
profile, native hook, or live-game activation. Candidate declarations must not
be read as proof of source correspondence or a trusted executable build.

Current tests cover ABI layout/value handling, policy reduction, configuration,
bounded EXD parsing, text edits, and fake transport exchanges. An exported
callback test exercises frame → mailbox → worker → injected metadata → recording
sink, including activity and clear behavior. The independent C fixture loads
the real production Windows DLL under Wine and exercises lifecycle and interface
negotiation with consent off. It does not establish Discord delivery, live-game
execution, native-Windows endpoint operation, or deployment safety.
