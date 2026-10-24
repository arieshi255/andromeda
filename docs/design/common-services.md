# Common memory and scan services

Status: ABI/SDK contract and Windows host implementation, with Phase 4 evidence
(2026-10-23). This
document defines the `common.memory` and `common.scan` interface tables and
records the runtime implementation boundary. The services are implemented in
`andromeda-common/src/services` and wired through
`andromeda-lib/src/plugins/common_api.rs`; game-specific services remain a
separate gated adapter lane.

The canonical declarations are in `andromeda-abi/include/andromeda.h` and the
dependency-free Rust mirror. Both tables use ABI major/minor `1.0`, nullable
`extern "C"` function pointers, and put `session_context` first in every
callback. Interface names are `COMMON_MEMORY` (`common.memory`) and
`COMMON_SCAN` (`common.scan`). Existing host, plugin, and UI layouts are
unchanged.

## Tables

```c
typedef struct AnMemoryRegionV1 {
    AnHeader header;
    uint64_t base;
    uint64_t size;
    uint32_t protection;
    uint32_t state;
    uint32_t kind;
    uint32_t reserved;
} AnMemoryRegionV1; /* 48 bytes on x64 */

typedef struct AnModuleV1 {
    AnHeader header;
    uint64_t handle;
    uint64_t generation;
    uint64_t base;
    uint64_t size;
    uint32_t timestamp;
    uint32_t machine;
    uint8_t sha256[32];
} AnModuleV1; /* 88 bytes on x64 */

typedef struct AnMemoryV1 {
    AnHeader header;
    AnMemoryQueryFn query;
    AnMemoryReadFn read;
    AnMemoryWriteFn write;
} AnMemoryV1; /* 40 bytes on x64 */

typedef struct AnScanV1 {
    AnHeader header;
    AnModuleOpenFn module_open;
    AnModuleCloseFn module_close;
    AnScanFn scan;
} AnScanV1; /* 40 bytes on x64 */
```

`query`, `read`, `write`, `module_open`, `module_close`, and `scan` are
nullable. Consumers validate the returned prefix and each field end before
reading a callback; they do not assume the newest complete struct.

The callback signatures are:

```c
AnStatus (AN_CALL *AnMemoryQueryFn)(void *, uint64_t, AnMemoryRegionV1 *, uint32_t);
AnStatus (AN_CALL *AnMemoryReadFn)(void *, uint64_t, uint8_t *, uint64_t, uint64_t *);
AnStatus (AN_CALL *AnMemoryWriteFn)(void *, uint64_t, const uint8_t *, uint64_t, uint64_t *);
AnStatus (AN_CALL *AnModuleOpenFn)(void *, AnStr, AnModuleV1 *, uint32_t);
AnStatus (AN_CALL *AnModuleCloseFn)(void *, uint64_t, uint64_t);
AnStatus (AN_CALL *AnScanFn)(
    void *, uint64_t, uint64_t, uint64_t, uint64_t,
    const uint8_t *, const uint8_t *, uint32_t, uint32_t,
    uint64_t *, uint32_t, uint32_t *);
```

The first `void *` in every signature is the session context.

The bounded Windows implementation is exposed by the plugin host through
`host.query_interface`. It uses one process-local `CommonServices` singleton;
the ABI tables themselves are immutable static values. Every callback first
validates the session registry entry and revocation state, and every Rust
callback is panic-guarded before returning across the C boundary.

The implementation facade is `andromeda-common/src/services/mod.rs`; its
single `Arc<Inner>` state owner delegates to cohesive modules: `state.rs`
owns session/module leases and generation state, `memory.rs` owns Win32 memory
transfer and region protection checks, `modules.rs` owns loader handles,
`pe.rs` owns loaded-image validation, `scanner.rs` owns bounded matching and
chunk overlap, `budget.rs` owns active-scan reservations, and `hash.rs` owns
file identity/hash inspection. OS calls occur after the state mutex is
released, and `Arc<ModuleLease>` remains held across in-flight operations.

## Memory semantics

`query` reports the raw Win32 region fields. `read` and `write` preserve the
actual transferred count on every status, including faults and unknown status
values. A partial operation returns `AN_STATUS_PARTIAL` and still reports that
count. The host does not call `VirtualProtect`: it checks the observed region
for a writable, non-guarded protection before writing and rejects regions that
fail that check. Protection can race after the check, and the operating system
write is not an atomicity guarantee. Each operation is capped at 16 MiB. Raw
addresses are an unsafe contract; the ABI makes no memory-safety claim.

## Module leases and scanning

`module_open` only opens an already-loaded host module. It never loads a DLL.
The lease pins the resident Windows module and is identified by a monotonically
unique `(handle, generation)` pair per session. `module_close` invalidates
future operations. Host operations hold the lease while executing, so a
concurrent close cannot unload the image underneath an operation. Revocation
also invalidates leases. The module SHA-256 is the hash of the module file
bytes, not relocated loaded memory or an attestation of memory contents.

Scanning is not cached. The range is an offset and length inside the leased PE
image, with a maximum length of 64 MiB. Patterns contain 1 through 256 bytes;
the mask contains one byte per pattern byte, where `0` is wildcard and `1` is
literal, including literal byte `0`. Expected count is 1 through 8192 and
result capacity is at most 8192.

- More matches than expected: `AN_STATUS_AMBIGUOUS`.
- Fewer matches than expected: `AN_STATUS_NOT_FOUND`.
- Exact expected count but insufficient result capacity: `AN_STATUS_BUFFER_TOO_SMALL`.
- Count errors preserve the observed count, including partial, fault, and
  unknown statuses; results are not usable unless the status is `AN_OK` and the
  reported count is exactly the requested count. A successful count outside
  the result capacity is treated as a host fault.

The Rust SDK exposes `Host::memory()` and `Host::scan()`, unsafe raw-address
operations, a `Module<'host>` RAII lease that is deliberately `!Send`, and
locally owned `Vec<u64>` scan results. Memory errors retain
`MemoryError::transferred()` as `Some(count)` for every callback status;
`ScanError::observed()` behaves likewise, including `Some(0)`. Error results
never expose callback-provided scan addresses. A successful memory operation
must report exactly the requested length (including zero-length operations),
and a successful scan must report exactly the requested count. Drop closes a
lease once through the copied host callback; no cross-allocator ownership
crosses the ABI.

## Runtime evidence boundary

ABI layout assertions cover the C11, C++, and Rust declarations. SDK tests use
schema-faithful callbacks to exercise partial transfers, persisted writes,
module lookup, literal-zero matching, lease close, and revoked failures. These
are contract tests. The Windows GNU/Wine common-service suite reports 20 passing
tests and additionally queries both actual tables, performs runtime
memory/scan/file/fingerprint work, reads and writes a real process buffer,
scans the loaded PE DOS header, exercises gated raw-PE/root/player fixtures,
closes the lease, and confirms revoked calls fail closed. This still is not a
native Windows/game smoke result and does not make a memory-safety claim for
arbitrary caller-provided addresses.

The current Phase 4 evidence is captured in
`/tmp/opencode/andromeda-migration/phase4-check-all.log` and
`/tmp/opencode/andromeda-migration/phase4-core-wine.log`; workspace compilation
is captured in the phase4 check logs. The implementation deliberately
does not claim loaded-memory attestation: module identity is file SHA-256 plus
lease generation, and the protection observation/write path makes no OS
atomicity claim.
