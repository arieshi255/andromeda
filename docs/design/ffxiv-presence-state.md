# FFXIV presence state and Rich Presence boundary

Status: **The ABI 1.2 baseline / 1.3 logout consumer and upstream-derived policy are
implemented. This document does not claim live-game, native-Windows, or
deployment validation.**

This document is the user-facing source of truth for the FFXIV Rich Presence
boundary. It describes what the current plugin can publish, what remains
unknown, and which tests do not establish operational parity.

## Upstream behavior (supersedes the custom hold policies)

Reference: `Bronya-Rand/Dalamud.RichPresence` at
`c6b414d4d860c548a563f3eb152a04b858e1ad04`: `Plugin.cs`, `CollectContext.cs`,
`PresenceBuilder.cs`, `DiscordService.cs` and `ParserService.cs`. Production uses
`plugin/src/upstream.rs`; the restrictive worker is now test-only historical
coverage, not production behavior or evidence of current upstream parity.

- Startup and verified logout publish the default `In Menus` activity.
- No local player returns without changing presence. Collection/mapping errors
  are reported and leave presence unchanged, matching upstream's exception catch.
- There is no loading predicate, input-age expiry, ACK-qualified hold, or
  silence/absence renewal requirement. Desired presence persists until replaced,
  explicitly cleared or stopped; reconnect replays the current intent.
- A zero/unknown territory or absent TerritoryType row preserves the previous
  activity, including its location text, image and zone timestamp. Once a real
  nonzero destination resolves, updates resume normally. Initial login stays in
  menus until then. AFK/cutscene hiding still applies; no cleared activity is
  republished solely from retained territory. Other metadata faults remain
  exceptions/no-ops, not fabricated rows or automatic clears.
- Equality follows upstream's compared fields, not a one-second resend timer.
  AFK/cutscene rules can clear visible player presence. Nonempty FC tags cache
  before metadata collection and clear on logout.
- Render callbacks coalesce future work without cancelling an admitted copied
  update merely because another frame arrives during metadata lookup. Requiring
  an unchanged render revision here starved player updates under continuous
  callbacks and skipped UI progress reporting. Explicit lifecycle revocation,
  stop and configuration/consent checks still fence publication.

Consent/configuration and host lifecycle revocation remain independent controls.
Ordinary failed reads are not guessed to mean logout. Operational party identity
and Waitingway queue/ETA remain unavailable; no service signals are invented and
complete Dalamud service parity is not claimed. Menu/queue strings currently use
the English reference.

## ABI 1.2 baseline / 1.3 logout / 1.4 condition subsets

The plugin requests the versioned `ffxiv.presence_state` interface, major 1,
minor 2. Its snapshot operation copies `AnFfxivPresenceStateV1`, a fixed
336-byte structure; the interface table is 24 bytes. The snapshot contains
owned fixed-width bytes and scalars, not native pointers or game-object
references.

Provider flags distinguish producer readiness, state-known status, and
character continuity. Field-level known bits cover character name, FC tag,
current/home world, job, level, online state, conditions, territory/loading,
party count, content ID, housing ward, public instance, and online-status ID.
The plugin never treats a zero value as meaningful unless its known bit is set.

ABI 1.4 adds `KNOWN_DUTY_CONDITION` (canonical ordinal 34) and
`KNOWN_CUTSCENE_CONDITIONS` (35/58/78) without changing the 336-byte layout.
`KNOWN_CONDITIONS` continues to mean the complete 112-byte semantic set.
Recovered 3.3 maps only its four independently established meanings; other
zero bytes remain unknown. Richpresence accepts either complete or relevant
subset knownness and requires known cutscene state even when hiding is disabled.

`owner_generation`, `sample_sequence`, `continuity_epoch`, and
`sample_age_millis` are copied with every sample. Native sampling owns
continuity; the consumer does not add loading/frame-lapse predicates. ABI 1.3
adds a zero-personal-data `LOGGED_OUT` observation from verified lobby-offline or
logout signals. It is NOT_READY but distinguishable from unknown/failed reads;
ABI 1.2 hosts remain usable without this optional logout distinction. A login
queue assertion is not available. ABI 1.2 added an observation discriminator and
provenance in existing alignment bytes, without changing the 336-byte body.

When the adapter has a successful condition sample, a successful lobby sample
whose `logged_in` bit is true, a matching captured sample epoch, and a live
native context, a missing local character produces a distinct
`LOCAL_CHARACTER_ABSENT` observation. It advances `sample_sequence`, carries
the owner and continuity epochs and a fresh age anchor, and returns
`AN_STATUS_NOT_READY`. All character, world, job, condition, and other
personal fields are zero, so this envelope cannot create activity. Repeated
qualifying observations continue to advance the sequence; a ready sample in
the same epoch recovers the prior continuity. Verified lobby-offline/logout
produce the separate logout marker. Native errors, other missing stages, stale
epochs and revocation retain the unknown zero NOT_READY result. Prior identity is retained only internally while that
eligible epoch remains live and is reset by a hard clear.

The original plugin's missing-player branch is a no-op, not a separately
authorized transport hold. The last desired presence persists regardless of
callbacks or ACK timing. An absent player cannot create new character data.
Unobserved logout or update exceptions can therefore leave stale presence,
exactly the tradeoff of the requested original update behavior. Explicit host
revocation, consent/configuration controls and shutdown remain authoritative.

The adapter samples generated native fields on the existing game Framework
callback, with native runtime admission and logout fencing. The plugin invokes
the copied snapshot function from the host frame callback and copies the
complete value before returning. Its worker receives only copied values; it
never follows native pointers.

Local-player acquisition uses the existing generated
`Control::get_local_player_840d00bde4` static-data accessor for both presence
sampling and login detection, not `GameObjectManager.Objects.IndexSorted[0]`.
The bootstrap warms that same binding. Each access rereads the profiled pointer
slot, so null at menus or during a transition does not latch permanent absence.
Character bytes are copied through the admitted provider and context liveness is
checked after copying; null, unreadable data and revoked/stale access remain
distinct outcomes. No native function call or new profile route is involved.

The native acquisition regressions exercise the real generated accessor under
the unchanged execution profile, with controlled pointer and memory reads through
missing -> character -> missing -> character, copied presence ABI recovery and
logout epoch rejection. The plugin worker separately tests ready recovery after
missing-player observations. These do not prove live signature resolution,
Framework polling, native FFXIV execution or Discord display.

### Diagnosing a frozen sample sequence

The user reported that the Control accessor change did not resolve login and
that the `/prp` sample sequence stays fixed. A fixed consumer sequence does not
distinguish a stopped producer from repeated unknown/failed snapshots: the
upstream worker intentionally retains the previous presence and message.
The startup `lobby-logged-out` warning alone is normal at the title screen.

User-authorized host diagnostics use the marker `[presence-sampler-v1]`:

- `stage=local-player`, `character-copy`, `game-main`, `territory-read`,
  `map-read`, or `loading-read` includes the exact typed error, even without a
  preceding ready sample. Conditions, lobby, epoch and setup failures also report
  their stage. `native-sample-ready` means successful native collection, not
  Discord delivery or acceptance by a concurrent logout fence.
- `sampler-stopped` includes the last observed stage/error and Framework tick
  count. Caught observation panics are reported once, without panic payloads,
  while preserving original-call chaining.
- Unchanged states/errors are quiet apart from at most 12 sampler-status
  heartbeats, ten seconds apart, to reveal whether Framework ticks advance.
  These are log messages, not Discord heartbeats. All ordinary trace output is
  capped at 96 reports per producer; shutdown reporting remains enabled.

The trace logs no character fields, memory contents or native addresses. It does
not change sampling/clear/stop policy, native trust gates or the plugin ABI.
It is diagnostic evidence, not a further claimed fix. Use the rebuilt host on a
fresh user-controlled launch and capture marked lines from startup through login.

The subsequent user log showed `native-sample-ready` continuing from tick 4486
through 5532, while Discord still showed menus. A plugin regression then forced
the real exported frame callback to run during every metadata mapping. Before
removing the exact render-revision equality gate, 14,502 overlapping callbacks
produced only the startup menu. After correction, the same controlled path
publishes the character and deduplicates unchanged activity; revocation, stop and
on-disk consent changes during mapping still block publication. This establishes
a plugin starvation bug. On 2026-11-04, the user confirmed that the updated plugin
resolves the reported symptom. This is user-observed validation, not agent-side
game execution or a claim of universal operational parity.

### Territory availability during transitions

The pinned collector contains empty/unknown territory fallbacks, but reads
Dalamud's client-state territory, not our raw `GameMain` projection. On
2026-11-05 the user reported the original keeps the prior territory during zone
transitions while this port published an empty key. The consumer now distinguishes
a resolved territory row from the raw zero/unknown or missing-row fallback and
does not commit an activity or reducer clock/zone mutation for that fallback.
It still evaluates hiding rules, so unavailable territory cannot bypass AFK or
cutscene privacy. There is no extra metadata cache or timer/lease for retention.

Worker/IPC tests cover A -> zero/unknown/missing-row -> A recovery -> B, exact
prior activity/assets/time retention, initial menus, hiding, logout and consent
revocation. The original failure was reproduced before the correction as an
extra empty-location/`li_1` SET and a reset timestamp. These are controlled tests,
not a new live-game validation claim.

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

Publishing additionally requires a valid explicit Discord application ID,
configured language and explicit consent. The policy core
uses `li_N` territory assets, `class_N` job assets, and `away` for AFK, with
`li_1` and `class_0` fallbacks. The plugin contains no application ID and no
asset bundle. Users must upload those keys to their Discord application or
configure the optional large/small asset overrides to keys they uploaded.

## Implemented feature parity

| Feature | Current status |
| --- | --- |
| Template tags/defaults | Implemented and bounded: `playername`, `fc`, `world`, `homeworld`, `dc`, `ward`, `instance`, `job`, `level`, `location`, `status`; defaults include consent false, timestamp, zone reset, AFK, party display, login-queue display, abbreviated job, and job icon policy toggles. |
| AFK/cutscene behavior | Implemented. AFK can publish status with `away` or clear entirely; cutscene can clear when configured. |
| FC behavior | Upstream nonempty-tag cache until logout, including collection before a later metadata exception; no content ID is used as a party ID. |
| Timestamps | Upstream plugin clock and optional reset on observed zone identity changes; no presence-age expiry. |
| EXD data | Bounded copied metadata through the shared data service; unavailable territory preserves prior activity until a resolved destination. The plugin does not open game files. |
| Settings UI | Implemented, including `/prp`, consent/save controls, template previews, asset overrides, and the `input_text` unsupported fallback. |

## Deliberately unavailable or unproven parity

| Feature | Boundary |
| --- | --- |
| Operational party identity | Not available. Party count is present in the ABI, but no authoritative party identifier is supplied. The plugin does not substitute content ID or a local hash. |
| Operational public instance | Not established. The ABI has an optional public-instance field, but without a known provider value the plugin publishes no inferred instance. |
| Menu/logout state | Startup menus implemented. Verified logout requires the ABI 1.3 host marker; no inference from a failed/missing read on older hosts. |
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
