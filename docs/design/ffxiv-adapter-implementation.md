# Historical FFXIV player-placeholder implementation

> **Superseded on 2026-10-24.** This document preserves extraction-era evidence,
> not the current adapter contract. The player snapshot/table/header and root-slot
> provider below are retired. `VERIFIED_FFXIV_BUILDS` is no longer the activation
> authority; the reviewed production profile catalog remains empty.
>
> Current contracts: [generated API and frozen coverage](ffxiv-native-api.md),
> [adapter composition](ffxiv-adapter.md), and the generic `andromeda-native`
> runtime with adapter-owned reviewed profiles. Generated C access is the planned
> next phase, not implemented by this historical placeholder.

## Archived implementation and evidence

Status: Phase 4 adapter extraction complete; still build-gated (2026-10-23).
No supplied game binary is available and
`VERIFIED_FFXIV_BUILDS` is empty, so the adapter is not advertised in production.
The pinned source profile is commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` with IDA database build
`2026.10.16.0000.0000`; neither is a latest-patch label or proof of supported
live runtime identity.

This document covers the post-load payload adapter. Required pre-payload DLL
injection compatibility is documented separately in
[`docs/design/startup-policy.md`](startup-policy.md) and implemented by the
optional `andromeda-bootstrap-ffxiv` entry composition. That early plan's
feature/basename/amd64 selection and permanent failure gate are not a runtime
verified-build decision; `VERIFIED_FFXIV_BUILDS` remains empty here.

## Activation boundary

The adapter is a read-only, best-effort provider. Production composition calls
`andromeda-lib/src/composition.rs::initialize` once on the control thread. That
path creates the generic `ProcessObservation` and `AdapterServices`, then
registers `andromeda-adapter-ffxiv/src/game_api.rs::factory()` with the common
adapter registry. The adapter factory is probed once; it returns `Unsupported` for a
different executable, `Candidate` when the concrete provider is not verified,
and `Verified` only after the existing provider has accepted an exact build.

`GameRegistry::new()` remains an empty/test-state constructor, not a production
activation path. The adapter factory calls:

```rust
GameRegistry::from_services(services, session_id, version, allowlist)
```

The adapter-owned concrete policy requires the case-insensitive `ffxiv_dx11.exe`
name, exact supplied version, AMD64 identity, and a non-zero exact SHA-256 digest
from the common module lease. The profile version must equal the reviewed build
entry version, use the pinned source commit, and retain the reviewed field
offsets. Observed versions or digests are never added automatically;
version-only, forced, or unknown-build activation is not supported. The generic
registry itself has no allowlist activation mechanism; this concrete verified
build table remains empty in production and does not enable live activation.

The neutral UI request sink and opaque session validator are passed in the
`AdapterServices` bundle. The host sink reaches the atomic main-window control
state, while every provider resolve and cached callback path validates the
session and current availability. This boundary changes no C table layout or
wire signature.

The startup chat call remains concrete and gated: after composition has run and
DX11 hooks are installed, `try_install_verified_chat_hook()` asks the extracted
adapter provider for a verified chat target. `AN_STATUS_NOT_READY` is the normal
disabled result. The chat hook and startup wiring are implemented in the adapter;
this is not a live-game activation claim.

The pinned metadata is from FFXIVClientStructs commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` (MIT). The source URL and offsets
are retained in `andromeda-adapter-ffxiv/src/registry.rs`; this implementation does
not copy game code or call game functions.

## Binding and snapshot path

Binding parses the leased module's DOS header, AMD64 PE32+ header, image size,
and section table through `MemoryReader`. It selects exactly one bounded,
readable/executable `.text` virtual range and scans it with the masked
signature using an expected match count of one. The RIP-relative displacement
at instruction offset three is decoded with checked arithmetic. The resulting
eight-byte root slot must be inside the leased image and readable.

The root slot is not dereferenced during binding. A snapshot reads its current
pointer on every call, returning `AN_STATUS_NOT_READY` for a null player. It
copies the required inherited `BattleChara` fields into an owned ABI snapshot,
then rereads the root slot and entity ID. A changed pointer or entity rejects
the sample; a stable player may change between calls for login, logout, or
respawn. No unchecked game pointer dereference or game-thread affinity claim
is made.

Snapshots use a process-monotonic timestamp from a shared `OnceLock<Instant>`
epoch, a monotonic sequence only advanced after a complete successful copy,
and `FFXIV_PLAYER_FLAG_BEST_EFFORT`. Names are validated UTF-8 and all reads
are mediated by the common memory service. Test fixtures inject a clock and
use synthetic PE headers; they do not represent a live FFXIV binary.

## Evidence and enablement boundary

The current adapter fixtures cover gated raw-PE, root-slot, and player
snapshot paths, including login/logout/respawn root changes, monotonic
timestamp/sequence/flag behavior, and the consistency check that rereads the
root and entity before accepting a sample. The snapshot is a plain copied,
best-effort read-only record; the consistency check is not an atomic game
transaction. It provides no game functions, update hook, or actions. Phase 4
Wine/fixture evidence covers the extracted adapter and common services, with 17
native-adapter tests; these remain contract evidence, while no native game
process or native Windows bootstrap-to-payload deployment has been validated.

Enablement next requires a legitimate exact executable SHA-256 and version
check, reviewed signatures, and game-runtime evidence. Version-only or forced
activation remains disabled; this is a verification step, not a manual user
blocker. The adapter's source and provenance references remain
`THIRD_PARTY_NOTICES.md` and `docs/references/ffxiv-client-structs.md`, including
the full MIT provenance.
