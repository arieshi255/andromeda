# Bootstrap/payload handshake v1

The new bootstrap requires `andromeda_startup_v1`, with the C layout in
`andromeda-common/include/andromeda_startup.h` and the system calling convention.
Its arguments are request pointer, readable byte capacity, acknowledgement pointer,
and writable byte capacity; its result is a fixed-width `uint32_t` status.
The request is 48 bytes on x64, acknowledgement 20 bytes. No allocator or Rust
ownership crosses this boundary.

## Compatibility

Major 1/minor 0 is supported. Short requests (including the old 32-byte config)
are rejected. Larger same-version requests are accepted by known prefix only,
provided declared size is within capacity. Unknown majors or newer minors are
rejected before initialization: a newer minor is a semantic requirement, not
permission to ignore new behavior. A caller can explicitly offer minor 0 instead.
Output requires at least 20 bytes; only those bytes are written and trailing
capacity is untouched. The returned size describes initialized output, not capacity.

`inject_andromeda_entrypoint` retains its original by-value signature and bool
result for old callers; it remains a legacy path without versioned gate evidence.
New bootstraps never downgrade to it. An old payload with only that export fails
resident with MissingPayloadExport. Existing bootstrap initialization status codes
and terminal retry/residency rules remain in force.

## Input and acknowledgement

Both UTF-8 spans are borrowed until return and copied before initialization.
Empty spans may be null; nonempty null, excessive lengths and invalid UTF-8 fail.
Callers guarantee accessible storage, valid span lifetimes and disjoint input/output;
this protocol does not probe arbitrary addresses for readability. Wire structures
may be unaligned. No borrowed pointer is retained.

Bootstrap results must be exactly GateComplete plus either PlanInstalled or
PlanNotApplicable. These describe the one-shot compatibility gate, not executable
trust, profile authorization or post-load adapter admission. Optional early
composition stays separate from post-load exact identity/profile selection.
There are no game-specific fields or policy identifiers in this handshake.

The gate finishes before LoadLibrary. Failures block loading. On success the
payload echoes bootstrap results and reports StringsCopied and PayloadReady only
after initialization succeeds. Ready means the existing payload initialization
contract succeeded; it does not promise a rendered frame or game capabilities.
The bootstrap requires OK plus exact supported acknowledgement version, size,
echoed results and both payload bits before setting PAYLOAD_LOADED. Missing,
malformed or failure acknowledgements leave the module resident and the outer
coordinator terminally failed. No retry or unload follows partial hook installation.

Output is zeroed before input validation when capacity permits. Short output is
untouched. Rust panics are caught at the export; the failed status is authoritative.

## Evidence path

Shared receiver tests exercise size/version rejection, prefix extension, output
canaries, copying, both span fields, gate bits and acknowledgement validation.
Fresh-process entry fixtures exercise real DLL loading, success, rejected payload,
missing/legacy-only export and bad acknowledgement, including retry suppression
and residency. The preload fixture observes the gate event from payload DllMain
and proves failed prerequisites never reach the real loader. Real payload invalid
input probes establish validation at its exported boundary before initialization.
Windows GNU/Wine evidence establishes protocol and sequencing only.
