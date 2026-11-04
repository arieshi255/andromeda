---
status: implemented-bounded
phase: D
updated: 2026-11-03
---

# Shared FFXIV Game Data Service

This document records the bounded implementation handoff. It is not a native
Windows production-runtime or live-game authorization. The data service is
optional and data-local failure does not veto otherwise authorized native
adapter construction.

## Implemented boundary

The adapter admits data only when the optional, exact reviewed pairing is
available: one selected executable profile, its observed data revision/marker,
and the pinned generated-schema input manifest
`f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f` (see
[`PROVENANCE.md`](../../andromeda-ffxiv-sheets/PROVENANCE.md)). The marker is
read through an anchored read-only handle on the same retained root used by
SqPack. Missing identity, marker, schema admission, or supported assets makes
the data service unavailable while leaving native services alone. A changed
marker or observed archive generation permanently retires that data
generation; it is not silently refreshed.

These are four independent identities:

1. the reviewed executable/profile identity;
2. the observed installation/data revision;
3. the content-sensitive generated schema-bundle identity; and
4. the `game.ffxiv.data` API identity (major `1`, minor `1`).

An EXH structural check is performed for each requested sheet: physical
ordinals, types, fixed-row layout, and field spans must agree with the
generated descriptors before values are published. This requested-sheet check
does not authorize every sheet or convert an EXH match into native profile
authorization.

## Reader behavior

The reader retains anchored, read-only SqPack root/index/dat handles, uses
`ironworks` for on-demand archive decoding and EXH parsing, and validates EXD
rows in its retained reader. It opens `root.exl` to list installed sheet names
deterministically, then reads only the requested EXH and EXD page data. Row
and subrow keys are actual parsed keys;
page overlap, duplicate IDs, malformed layouts, unsupported language/layout,
and positional-subrow failures are rejected. There is no eager all-archive or
all-sheet scan, integer-row probing, path reopen, or output cache.

The requested-page evidence includes default rows and a genuine subrow. The
default-row sentinel is `AN_FFXIV_NO_SUBROW == UINT32_MAX`; subrow keys are
explicit otherwise. The stock compressed inflater's peak allocation is not
bounded and is an accepted implementation risk. The service's copied-output
and concurrency policies do not claim to bound that inflater risk.

## Copied API

The independent C/Rust table is `game.ffxiv.data`, major 1, minor 1. Its
callbacks are:

- `metadata`: generation, schema identity, data revision, profile identity,
  and the installed `root.exl` sheet count;
- `sheet_names`: deterministic installed names;
- `sheet_info`: requested EXH page ranges and supported languages;
- `field_descriptors`: generated names, ordinals, and exact value kinds;
- `row_keys`: requested-page row/subrow keys; and
- `row_values`: copied values for one requested row/subrow.

The ABI is defined in
[`data_abi.rs`](../../andromeda-ffxiv-api/src/data_abi.rs) and the standalone C
declarations are in
[`andromeda_ffxiv_data.h`](../../andromeda-ffxiv-api/include/andromeda_ffxiv_data.h),
which includes the canonical
[`andromeda.h`](../../andromeda-abi/include/andromeda.h). Records and raw
encoded bytes are always copied into caller-owned buffers; no provider or Rust
pointer crosses the boundary. Every callback validates the session and
`expected_generation`.

Each output operation supports a capacity probe. On insufficient capacity it
reports required sizes without copying any records or bytes; successful calls
do not partially copy. Fixed-width tags cover bool, signed/unsigned 8/16/32/64
bits, `f32` bits, and raw encoded SeString bytes. One callback's combined
records-plus-bytes output is capped at 8 MiB. At most 16 operations are
concurrent, and provider output is not cached. Stale generations, revoked or
inactive sessions, unavailable data, unsupported language/layout, schema
mismatch, missing rows, and invalid buffers have explicit status results.

## Rust surface and non-goals

The deterministic generated Rust sheet modules are public source types through
[`andromeda-ffxiv-sheets/src/lib.rs`](../../andromeda-ffxiv-sheets/src/lib.rs).
There is no typed shared-service retrieval client and no Rust row struct across
the C ABI; callers use the copied table when they need runtime rows.

The following executed Wine checks are bounded product-path evidence:

- `World.Name(21) = Ravana`;
- `Addon`, English language 1; and
- `MapMarker`, row 2 with an actual subrow.

The records and review reports are under
[`/tmp/opencode/ffxiv-full-sheet-b1/`](file:///tmp/opencode/ffxiv-full-sheet-b1/),
[`/tmp/opencode/ffxiv-full-sheet-b2/`](file:///tmp/opencode/ffxiv-full-sheet-b2/),
and [`/tmp/opencode/ffxiv-full-sheet-publish/`](file:///tmp/opencode/ffxiv-full-sheet-publish/).
The accepted gate summaries are [`b2-review.md`](../../.slim/deepwork/ffxiv-shared-game-data/b2-review.md)
and [`c-review.md`](../../.slim/deepwork/ffxiv-shared-game-data/c-review.md).

This evidence does **not** establish native Windows production identity,
universal sheet coverage, DLL loading, or live FFXIV execution. It also does
not authorize archive mutation: unchanged markers and a trusted installation
are a limitation of the current admission model. No Rich Presence migration,
deployment, upload, commit, or profile promotion follows from this document.
