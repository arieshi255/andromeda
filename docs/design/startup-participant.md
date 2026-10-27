# Generic startup participant

**Status: draft design; not an implemented protocol.**

This document defines a future, generic startup-participant boundary. It does
not add an API, export, command-line option, launcher mode, or second injector.
The existing initialization and launcher contracts remain authoritative:

- `docs/design/entry-initialization.md` defines the target-side entry ABI and
  its terminal failure semantics.
- `docs/design/launcher-handoff.md` defines the single controller/child owner,
  runtime selection, namespace conversion, and exit boundary.
- `docs/design/dinput8-proxy.md` defines the separate delayed proxy profile.

## Participant contract

1. A participant is selected by a **versioned, trusted descriptor** containing
   an absolute DLL path and an allowlisted use of the existing
   `AndromedaInitialize(NULL)` / `AndromedaQueryStatus` ABI v1. The descriptor
   is not permission to invent arbitrary plugin exports, a new C struct, or a
   general plugin ABI. The referenced ABI is the one documented by the entry
   initialization contract.
2. The feature is disabled when its enable flag is absent. Disabled means no
   participant DLL load, no participant callback, and no inferred fallback.
3. Once explicitly enabled, a participant is required by default. An optional participant may
   continue after an accepted native failure only after a separately audited
   policy; that policy is not supported by this draft.
4. The descriptor version, absolute path, enable/required policy, and selected
   participant identity are validated against trusted owner configuration before child creation. A malformed,
   untrusted, or mismatched descriptor fails closed.
5. The generic core remains game-neutral. No FFXIV names, files, profiles,
   patch rules, or game-specific readiness assumptions belong here.

## One owner and one child

The launcher/controller is the single owner. It creates the child, owns the
sole entrypoint patch, performs the restore handshake, authorizes entry,
observes termination, and propagates the child exit result. A participant is a
startup dependency inside that owned child, never a second injector or a
competing entrypoint rewriter.

The target-side initialization call occurs outside `DllMain` and outside the
loader lock, using the exact existing ABI v1. `IN_PROGRESS` is an immediate
state observation; a reentrant participant callback must not wait synchronously
for initialization. The owner applies its deadline and reads status outside
the callback. `Ready` means initialization completed; it does not mean
`FrameReady`, Present-hook readiness, plugin-frame readiness, or live-game
readiness.

Accepted native failure is terminal failed-resident state. Owners, trampolines,
and loaded modules remain retained. There is no `FreeLibrary`, retry, or
rollback after acceptance. The child is blocked from entry and terminated;
remote storage is freed only after confirmed child exit. A timeout is not a
permission to unload, reinject, or reinterpret an incomplete handshake as
success.

## Authentication and runtime boundary

Authentication is an opaque argument from the launcher to the selected
runtime. The participant layer must not parse it, rejoin it, normalize it, or
log it. The launcher owns ACLs, security policy, runtime selection, prefix
selection, and credential handling.

Unix-to-Windows path conversion belongs inside the selected Wine, Proton, or
UMU runtime namespace, as specified by the launcher-handoff contract. The
participant design must not predict paths from another namespace or substitute
an internal Wine invocation. Runtime and prefix identity are part of the
trusted owner decision, not participant-discovered metadata.

## Future lifecycle channel

The lifecycle channel is a separate, versioned protocol with a session nonce,
monotonic sequence number, and the actual child PID. Its draft states are:

| State | Meaning |
| --- | --- |
| `Created` | Owner created the session and child identity is recorded. |
| `PreEntryReady` | All required participants returned acceptable ABI results and report `Ready`; ownership checks passed. |
| `Released` | Owner restored the entrypoint and authorized normal entry. |
| `Exited` | The recorded child PID has actually exited. |
| `Failed` | A terminal owner, ABI, authentication, deadline, or native failure. |

These names describe a future protocol, not an implemented stdout API. A
stdout first-line convention is not a lifecycle channel. Any legacy XLCore
JSON first-line exchange must be handled by an explicit negotiated adapter;
the generic owner must not impersonate it or treat its different ABI as the
Andromeda initialization ABI.

Raw Windows handles must not be passed as Unix capabilities. The channel carries
opaque authenticated identifiers and owner-controlled records, not borrowed
window handles or ambient process authority. Session nonce, sequence, child
PID, descriptor version, and participant identity must be checked together.

## Ordering and ownership audit

Every participant integration requires a written audit of this table before
implementation:

| Phase | Sole owner | Required observation |
| --- | --- | --- |
| Child creation | Launcher/controller | Actual child PID and session nonce. |
| Pre-entry patch | Launcher/controller | Original bytes and protection recorded. |
| Participant load | Target-side owned startup | Absolute allowlisted DLL only. |
| Initialization | Existing Andromeda ABI owner | Exact v1 status; no new ABI. |
| Restore/handshake | Launcher/controller | One restore, one authorization, ordered sequence. |
| Normal entry/render | Child and existing runtime | No claim that `Ready` is frame readiness. |
| Termination | Launcher/controller | Confirmed PID exit before remote cleanup. |

No two owners may rewrite the entrypoint. Dalamud-internal trust and the
Andromeda initialization ABI are not the same contract. A public upstream
extension is needed for an honest shared handoff; generic code must not infer
or impersonate private XLCore behavior. No FFXIV integration is added to the
generic core.

## Relation to the DInput8 proxy

`proxy-dinput8` is a separate, delayed profile. Its asynchronous scheduling is
triggered by the first ordinary `DirectInput8Create` call, not before entry and
not from render startup. Its worker does not wait, and its profile conflicts
with the early FFXIV bootstrap profile. Its contract is documented separately.

The proxy is not a participant-required synchronous-readiness guarantee. It
must not be used to redefine `Ready`, to make a participant callback blocking,
or to claim capture of devices created before the delayed call.

## Staged verification

Verification uses a fake launcher and a real controlled child PID, never a live
game. The positive fixture must prove the child identity, pre-entry marker,
payload count `1`, successful v1 status, a real participant-triggered frame
callback, and child exit `23` before storage reclamation.

Negative fixtures must cover duplicate owner, skipped initialization with a
fake `Ready`, accepted native failed-resident state, wrong ABI, session nonce
or sequence mismatch, deadline expiry, and authentication redaction. They
must also prove that remote storage is retained until confirmed child death.
No result establishes live-game, XLCore, Dalamud, ReShade, or universal runtime
compatibility.

## Review status and open work

This remains a draft for the next shared-owner/upstream discussion. The
preferred path is a public upstream Dalamud extension. An MVP alternative is a
declared Dalamud/XLCore adapter with explicit limitations; it is not authorized
by this draft. There is currently no implementation of an external handoff
protocol and no XLCore patch.

Open items are the actual upstream extension, hook ordering, ACL policy, and
the versioned channel wire format. They are review gates, not reasons to invent
more infrastructure in the generic core.

Source references are pinned review inputs only:
- [XLCore UnixDalamudRunner](https://github.com/goatcorp/XIVLauncher.Core/blob/43529419/src/XIVLauncher.Common.Unix/UnixDalamudRunner.cs): maps the game Wine PID to a Unix PID.
- [Common runner interface](https://github.com/goatcorp/FFXIVQuickLauncher/blob/40ed6e93e7eb73e1c18f4d4871e05f32ab5fd2c6/src/XIVLauncher.Common/PlatformAbstractions/IDalamudRunner.cs): no additional injector arguments at this pin.
- [Dalamud injector](https://github.com/goatcorp/Dalamud/blob/805421f1ee2350e4e030b4f9c3a88f287e1a9b88/Dalamud.Injector/Program.cs): existing child creation and entrypoint handoff.
Existing proxy, `GetdfDIJoystick`, and owned ReShade documents remain separate
contracts and are not merged into this participant design.
