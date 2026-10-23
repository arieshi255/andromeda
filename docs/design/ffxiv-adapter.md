# FFXIV player adapter

Status: Phase 4 build-gated adapter integration, pending review (2026-10-23).
The canonical ABI, separate FFXIV API, typed Rust SDK extension, common-service
provider, and host query/callback wiring are implemented, but
`VERIFIED_FFXIV_BUILDS` is intentionally empty. The adapter is not advertised
in production and this does not claim a live FFXIV installation, a current patch
match, a verified game binary, or a force-enabled adapter.

The adapter namespace is `game.ffxiv.player`. Its ABI table is versioned
independently at major/minor `1.0` and is added without changing existing host,
runtime, common-service, or UI layouts:

```c
typedef struct AnFfxivPlayerV1 {
    AnHeader header;
    AnFfxivPlayerSnapshotFn snapshot;
} AnFfxivPlayerV1;

typedef AnStatus (AN_CALL *AnFfxivPlayerSnapshotFn)(
    void *session_context,
    AnFfxivPlayerSnapshotV1 *output,
    uint32_t out_capacity);
```

The output record is a complete, naturally aligned `AnFfxivPlayerSnapshotV1`:

```c
typedef struct AnFfxivPlayerSnapshotV1 {
    AnHeader header;
    uint64_t sampled_at_ns;
    uint64_t sequence;
    uint64_t module_generation;
    uint32_t entity_id;
    uint32_t health;
    uint32_t max_health;
    uint32_t mana;
    uint32_t max_mana;
    uint16_t current_world;
    uint16_t home_world;
    uint8_t class_job;
    uint8_t level;
    uint8_t reserved[2];
    uint32_t flags;
    uint32_t name_len;
    uint8_t name_utf8[64];
} AnFfxivPlayerSnapshotV1; /* 144 bytes on x64 */
```

`AN_FFXIV_PLAYER_FLAG_BEST_EFFORT` is `1`. It means the values were copied
best-effort and are not a coherent transaction. `reserved` must be zero.
`name_len` is at most 64 and the first `name_len` bytes of `name_utf8` are
normalized UTF-8; no raw offsets or pointers cross the boundary. Unknown flag
bits are preserved for forward compatibility. Numeric fields are reported as
observed; the contract does not invent a level cap or other game limit.

`sampled_at_ns` is a host-relative monotonic timestamp, not wall-clock time.
`sequence` increments only after a successful snapshot. A failed call returns
its status and must not publish stale output as a successful snapshot. The
initial API provides no game actions or function calls.

The extracted `andromeda-ffxiv-sdk` exposes this through the explicit
`FfxivHostExt` extension trait:

```rust
use andromeda_ffxiv_sdk::FfxivHostExt;

let player = host.ffxiv_player()?;
let snapshot = player.snapshot()?;
println!("{} / {}", snapshot.health, snapshot.max_health);
```

`FfxivPlayer::snapshot` is a safe SDK method that copies and normalizes the
record into `PlayerSnapshot`. It validates the returned table prefix, output
header, field prefixes, reserved bytes, name length, and UTF-8 before exposing
the values. It retains timestamp, sequence, module generation, and flags.
Unavailable interfaces and `AN_STATUS_NOT_READY` remain ordinary SDK status
errors; revocation remains `AN_STATUS_REVOKED`. The SDK does not expose direct
unsafe-build offsets.

## Host gating and initialization

This section describes the post-load payload adapter only. The required
pre-payload compatibility policies belong to the separate optional
`andromeda-bootstrap-ffxiv` entry composition and are selected by the entry
`ffxiv` feature, `ffxiv_dx11.exe` basename, and amd64 architecture before the
payload DLL is loaded. Early-plan failure blocks loading permanently; it is not
converted into a runtime adapter failure.

The payload initializes the adapter once on its bootstrap/control thread after
the startup version span has been copied and before plugin staging. It does not
hash or inspect game files from a render callback or `DllMain`. Initialization
uses the process-local common-services singleton and the reserved session id
`UINT64_MAX`, which is not allocated to normal plugin sessions. The empty
`VERIFIED_FFXIV_BUILDS` allowlist means an observed executable identity is
diagnostic only and can never enable the table. The pinned source commit and
profile version are logged once with the unavailable reason; initialization
failure does not fail payload startup or common/UI services.

When initialization observes a loaded module file, its actual file SHA-256 is
copied as runtime metadata; no hash is presented as verified support. The
startup version is copied into the immutable runtime table before any session
is published. `host.query_interface("game.ffxiv.player", ...)` clears its
output first and returns `AN_STATUS_NOT_FOUND` while the registry is gated.
Only a ready verified registry publishes the static FFXIV table. A published
snapshot callback validates the session, output pointer, and complete output
capacity before locking only the game registry; it performs no plugin or host
manager callbacks.

Plugin manifest `games`/`fingerprint` entries remain a conservative guard in
the current manager: constrained manifests are not wildcard-matched or treated
as verified by this phase and remain inactive until real matching support is
provided. No manifest setting force-enables the FFXIV adapter.

The host integration has a test-only dependency-injection source for schema
and FFI tests. It is clearly separate from production discovery and does not
provide a public force-enable or unsafe offset switch.

The ABI/API/SDK tests cover natural x64 C/Rust layout, C++ and MinGW probes,
successful typed snapshots, unknown trailing table bytes, unavailable and
major-mismatch negotiation, not-ready results, revoked cached tables, and
short-output canaries. The host integration test covers fixture-backed query
and snapshot values, common-table availability while the game table is gated,
revocation, and output canaries. Phase 4 evidence is recorded under
`/tmp/opencode/andromeda-migration/phase4-*`; these are schema, fixture, and
callback-contract results, not live-game or native Windows evidence.

The independent C and Rust example DLLs also exercise the available common
services during plugin start: each reads, modifies, verifies, and restores
plugin-owned sentinel bytes, then opens the current executable, validates its
64-byte `MZ` header, scans the first 64 bytes for the exact `MZ` signature, and
closes the module. The manager integration test counts these cross-DLL
read/write/open/scan/close callbacks and requires both DLLs to perform them.
The native mock host returns `AN_STATUS_NOT_FOUND` for these optional services,
so it continues to validate the UI-only fallback without pretending to be
runtime service evidence.

## Provenance boundary

The adapter API is source-pinned to commit
`cbc865fb8a24b434db4437daa565e024e4285f7b` and IDA database build
`2026.10.16.0000.0000`. This document makes no latest-patch claim. Full
provenance, signatures, offsets, and runtime validation belong to the adapter
implementation lane and must be supplied before enabling a live adapter.
