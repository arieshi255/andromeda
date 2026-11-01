# `ffxiv.condition` public contract

Status: **API, adapter stream/service, and native integration are implemented
in the current working tree; this condition slice is uncommitted.** The public
wire shape remains frozen and unchanged. The implementation includes the
FFXIV API module and header, the adapter-owned condition stream and delivery
service, and Framework-hook sampling. It does not establish live-game or
native-Windows execution.

## Identity and fixed layout

The independently versioned namespace is `ffxiv.condition`, major 1, minor 0.
Its interface tag is `0x4646584956434E31` and is deliberately distinct from
`ffxiv.client_state` and `common.lifecycle`. The canonical declarations are
`andromeda-ffxiv-api/src/condition.rs` and
`andromeda-ffxiv-api/include/andromeda_ffxiv_condition.h`.

The selected build projects exactly 112 condition flags. The wire carries 112
copied bytes, each normalized to `0` or `1`; this is a frozen projection for
this build, not a public dynamic flag count, name table, or enum.

Windows x64 C layout is:

| type | size/alignment | notable offsets |
| --- | --- | --- |
| `AnFfxivConditionSubscription` | 32/8 | tag 0, owner 8, session 16, slot 24, generation 28 |
| `AnFfxivConditionSnapshotV1` | 168/8 | flags 12, owner 24, sequence 32, epoch 40, retention 48, bytes 56 |
| `AnFfxivConditionEventV1` | 184/8 | sequence 24, reason 60, changed index 64, bytes 72 |
| `AnFfxivConditionV1` | 56/8 | snapshot 16, subscribe 24, unsubscribe 32, quiescence 40, release 48 |

The cleanup result is the existing `AnSubscriptionStateV1` (16/4). All table
entries are mandatory. Reserved fields are zero.

## Values and delivery

`SNAPSHOT_PRODUCER_READY` says the producer can provide a trustworthy cached
sample. `SNAPSHOT_STATE_KNOWN` says the 112-byte sample is known. They are
independent: a producer may be ready while its state is unknown. Unknown data
is represented by cleared state-known and zeroed flag bytes, never guessed
bits. The same meaning is carried by event flags.

`snapshot` copies cached data only. It does not read the game, invoke a native
function, or publish an event. `subscribe` atomically captures the head and
returns a complete initial snapshot. That initial sample is quiet: it does not
produce a synthetic CHANGED event and no transitions before the captured head
are replayed. An actual later sample emits CHANGED records only for flag bytes
whose normalized value changed; each record names one index and carries its
new value. `changed_index` is valid only for CHANGED and is in `[0, 112)`.

CHANGED records use `reason == NONE`, `lost_count == 0`, and no replacement
mask. A RESYNC record carries `EVENT_RESYNC_REPLACEMENT`, a complete
replacement mask, the current known/ready flags, and a reason. Its sequence is
the replacement head, not a fabricated flag transition. `lost_count` describes
the replaced gap and `lost_total` is the subscription's cumulative loss.

Reasons distinguish retention `OVERRUN`, an observation `MISSING_SAMPLE`, a
producer `CONTINUITY` break, and owner/provider `RETIREMENT`. Missing samples
advance `continuity_epoch` and require a replacement before ordinary changes
are trusted. Retirement is not a missing sample: it is an owner-generation
boundary and remains a cleanup/availability distinction. Epoch and owner
generation let a consumer reject an old stream even when a sequence value is
otherwise plausible.

No packet contains a native pointer, receiver, borrowed game object, or
synchronous native-hook callback. Callback packet storage is borrowed only
until callback return; a client may copy the fixed values.

## Current adapter implementation and evidence

`andromeda-adapter-ffxiv` owns the `ConditionStream` and its session-bound
condition delivery service. The native integration samples a complete,
copied 112-byte condition state from the installed Framework hook; the native
detour remains quiet with respect to plugin callbacks. The first complete
sample establishes a quiet baseline, and later changes are drained by the
adapter service on the selected host render owner.

The controlled Wine integration runs the installed Framework hook with a real
C consumer. Its positive body verifies the changed callback, selected-render-
owner delivery, callback ordering after the original `Tick`, quiet native
detour, quiet teardown, and participation of all 112 condition flags. The same
installed-hook body now also toggles the fixture's condition singleton: a
missing sample is observed as an unknown zero snapshot, emits a missing-sample
RESYNC on the selected render owner, remains quiet on repeated absence, and
resumes with a complete replacement and ordinary CHANGED delivery after the
singleton is restored. These are controlled fixture assertions only; no live
FFXIV, native Windows, or complete production parity claim is made.

## Handle and argument rules

The five operations are `snapshot`, `subscribe`, `unsubscribe`, `quiescence`,
and `release`. Capacities are byte capacities. Required pointers, complete
output capacities, and the callback are checked before mutation. A null or
short argument returns `INVALID_ARGUMENT` or `BUFFER_TOO_SMALL` using the
existing ABI conventions; no output or subscription state changes. For valid
output storage, the complete output is zeroed before later validation. Only
`AN_OK` supplies a valid record or handle, and returned headers contain the
actual v1 size and version. Larger trailing caller storage is untouched.

The condition handle is not interchangeable with `AnSubscription`. Its tag,
owner generation, session generation, slot, and slot generation are all part
of identity. Unsubscribe closes admission, quiescence observes closed and
physical zero-callback state, and release requires both. Cleanup of a
recognized owned handle remains possible after revocation; snapshot and
subscribe do not. Self-unsubscribe is allowed; self-release waits for callback
return. The public contract defines the ABI semantics; the adapter storage and
delivery implementation are described below.

## Thread and readiness boundary

Callbacks are delivered by the host's selected render owner. That is a host
delivery-affinity statement, not a claim that the callback runs on Dalamud's
main thread or FFXIV's Framework/update thread; the render-owner callback is a
separate delivery context. It also does not grant an active UI frame or scope;
clients must use the normal UI token rules. The native integration copies
observations before leaving its authorized Framework callback and never calls
plugin callbacks synchronously from the native hook.

The ABI does not claim game-world readiness, authentication, lossless native
observation, or safe DLL unload. It does not authorize adding a hook or
changing existing generated/profile data.

## Validation boundary and plan

The Rust module contains size, alignment, offset, zero-default, and positive
body-marker assertions. An independent C probe must compile the canonical
header and assert the same sizes, alignments, offsets, tag, namespace, and 112
byte projection; it is not a generator probe. The parent validation owner may
then run the Windows-target API tests and archive exact commands, working
directory/environment, exit status, raw diagnostics, source/artifact hashes,
and the positive body marker under `/tmp/opencode/andromeda-condition/api/`.

These checks establish declaration/layout agreement. Together with the
controlled installed-hook evidence above, they still do not prove callback
affinity in Dalamud, profile authorization, Windows-native execution,
deployment safety, or live-game behavior.
