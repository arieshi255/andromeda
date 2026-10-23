# FFXIV adapter implementation

Status: typed and host-wired, but build-gated (2026-10-23). No supplied game
binary is available and `VERIFIED_FFXIV_BUILDS` is empty, so the adapter is not
advertised in production. The pinned source profile is commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` with IDA database build
`2026.10.16.0000.0000`; neither is a latest-patch label or proof of supported
live runtime identity.

## Activation boundary

The adapter is a read-only, best-effort provider. `GameRegistry::new()` and
the empty `VERIFIED_FFXIV_BUILDS` table are unavailable by default. A host may
pass a separately reviewed `VerifiedBuild` table to:

```rust
GameRegistry::from_services(services, session_id, version, allowlist)
```

Activation requires the case-insensitive `ffxiv_dx11.exe` name, exact supplied
version, AMD64 identity, and a non-zero exact SHA-256 digest from the common
module lease. The profile version must equal the allowlist entry version, use
the pinned source commit, and retain the reviewed field offsets. Observed
versions or digests are never added automatically; version-only, forced, or
unknown-build activation is not supported.

The pinned metadata is from FFXIVClientStructs commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` (MIT). The source URL and offsets
are retained in `andromeda-common/src/games/mod.rs`; this implementation does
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

The current common/game fixtures cover gated raw-PE, root-slot, and player
snapshot paths, including login/logout/respawn root changes, monotonic
timestamp/sequence/flag behavior, and the consistency check that rereads the
root and entity before accepting a sample. The snapshot is a plain copied,
best-effort read-only record; the consistency check is not an atomic game
transaction. It provides no game functions, update hook, or actions. The
Windows GNU/Wine host suite reports 43 passing tests, while no
native game process or native Windows bootstrap-to-payload deployment has been
validated.

Enablement next requires a legitimate exact executable SHA-256 and version
check, reviewed signatures, and game-runtime evidence. Version-only or forced
activation remains disabled; this is a verification step, not a manual user
blocker. The adapter's source and provenance references remain
`THIRD_PARTY_NOTICES.md` and `docs/references/ffxiv-client-structs.md`, including
the full MIT provenance.
