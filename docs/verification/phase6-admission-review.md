# Phase 6: admission review and final verification

## Assessment

**APPROVE for the scoped implementation; no new production admission.**
The parent reviewed the native selection, sheet admission, helper extraction and
handshake boundaries inline. No blocking correctness issue was found in this
scope. Existing executable registrations and generated artifacts were preserved.

Evidence is under `target/phase6/`. `accepted.json` binds commands, CWD/environment,
exits, raw diagnostics, tested-source hashes, binaries and acceptance documents.
Scratch outputs use the checkout disk because the `/tmp` tmpfs is nearly full.

## Native artifact and executable review

Reviewed files: `profiles/{compiled,families,reviewed,mod}.rs`,
`profiles/builds/v2026_10_16.rs`, `native_runtime.rs`, `c_api/mod.rs`, and
`scripts/ffxiv-api-coverage/c-api-schema-promotion.json`.

- One compiled implementation, `Pinned`, selects schema, descriptors, count and
  dispatch through one immutable `SelectedFamilies` tuple. Unsupported API/layout
  identities cannot select that implementation.
- The existing executable record is version `2026.10.16.0000.0000`, SHA-256
  `46a52ab1dbe80b9a8d6c4d4531bf66693904200c5135facacd053ef28a5de14a`.
  Exact fingerprint and observed-version consistency select the record; production
  catalog membership, retained module identity and per-use generation checks remain
  authoritative. No executable was read or newly authorized in this review.
- The native family retains IR identity `f155531e…` and layout identity `cb496659…`.
  Its 2,831-entry profile manifest is byte-identical to the accepted Phase 3 snapshot.
  Canonical binding identity `2214d329…` is retained, not newly reconstructed here.
- The independently promoted C schema remains `731f0929…`, using retained IR
  `f4f1d15b…`. All 1,778 source hashes match the read-only pinned clone, and all
  5,848 generated native files match the Phase 4 manifest `d8ad4d74…`.
  Original frozen routing and native-family provenance remain distinct from C
  schema provenance; the original native IR is not claimed to have been recovered.
- Controlled execution again observes two distinct fixture images: direct results
  1001/2001, C results 1002/2002, virtual slots 0/3 and static markers 2103/2203.
  Wrong layout/ABI/binding and cross-build cached-call/data/hook reuse are rejected.
  These are two fixture executables using one family, not two promoted game builds.

## Independent sheet review

Reviewed files: `profiles/sheets.rs`, `sheet_admission.rs:123–165,220–235`,
`sheet_schema/{mod.rs,PROVENANCE.md}`, the generated descriptor shards,
`andromeda-ffxiv-sheets/PROVENANCE.md`, and the installed-provider fixtures.

- Sheet mapping remains optional. Missing/unsupported schema, mismatched record,
  marker or generation cannot acquire the sheet capability. Native success alone
  does not supply sheet evidence. The executed native fixture records themselves
  have `sheet_schema: None`; sheet-admission negatives independently reject it.
- The admitted reader retains its selected root and marker handles. Local sheet
  failure does not revoke independent native/common/UI services; the combined
  session fixture exercises continued reads, native calls and ordinary frames,
  then verifies revocation and retained ownership after Stop.
- Existing bundle input identity is `f45417d8…`; the current 816-file projected
  output manifest independently recomputes to recorded `5d084b75…`. Parsing all
  descriptor shards reconstructs `7d585dec…`: 21,175 descriptors over 808 sheets.
- The approved read-only installed root supplies marker `2026.10.16.0000.0000`;
  its hash is archived. Five installed-provider tests execute, including positive
  row reads and mismatch/retirement cases. Marker retirement is in-memory only.

**Replay limitation:** `/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets`
and its old projection-evidence directories are absent. The attempted projector
and descriptor `--check` commands fail before generation; their logs are retained
as unavailable gates, not passing evidence. Output integrity checks and installed
resource tests support preservation of the existing bundle, not fresh upstream
generation, universal sheet compatibility, or admission of another bundle/build.
Restoring the exact pinned input is required before claiming source replay.

## Helper and citation review

Both original completed explorer results were retrieved and reviewed:
`ref:ses_e539066d3ffes0BYFXFifUJo1K` and
`ref:ses_e539066cbffe2Dh5UqUQ4KaQvp`.
The first recommends extracting bounded spans/counts, status handling and SeString
decoding while retaining sheet policy and joins. The actual moved-helper diff and
`andromeda-ffxiv-sdk/src/safety.rs` follow that boundary; plugin limits and error
mapping remain equivalent. Locked Windows tests pass: SDK 3, richpresence 53.

The second describes the original singleton-family gap. Its empty-catalog
description is historical, not current authority. Explicit tuple-based dispatch
and the existing reviewed registration are now documented accurately. Its proposed
second complete family remains deferred; no fake family was introduced for tests.
The corrected generic ABI fact is `AnUiV1` size 72, `input_text` offset 64, proven
again by C11/C++17/Rust execution and deliberate mismatch rejection.

## Fresh verification results

| Gate | Result |
| --- | --- |
| Windows GNU workspace and runtime `ffxiv` checks | Pass, offline and locked |
| Common / adapter / runtime Wine suites | 171 / 217 / 252 passed |
| Generic native / optional bootstrap-native Wine suites | 19 / 16 passed |
| Controlled two-image execution / combined session fixture | 1 / 1 passed, body markers observed |
| Installed sheet-provider tests | 5 passed |
| FFXIV SDK / richpresence plugin | 3 / 53 passed, offline and locked |
| C11/C++17/Rust ABI matrix, Linux and Windows GNU/Wine | Pass; 18 Rust tests per target |
| Stale same-size field-offset schema and eight UI compile negatives | Rejected as expected |
| Unrelated C/Rust plugin harness and actual plugin manager | Pass |
| Fresh-process entry handshake matrix, default and `ffxiv` | Pass, including legacy-only and malformed-ack failures |
| Formatting, architecture, isolation, diff checks | Pass |
| Retained native/sheet artifact integrity | Pass with replay limitation above |

Adapter suite: 29 ignored. Runtime suite: one ignored and four filtered. The
explicit native and combined ignored fixtures are counted separately; zero-test
child invocations are not positive evidence. The existing skip list excludes
Discordbridge chat, the unstaged Rust SDK command DLL, publisher/consumer DLL
cases and the feature-dependent broker-lock contention fixture. Discordbridge
staging remains excluded. No source changes occurred during these checks.

## Review conclusion and boundaries

Correctness and authorization: exact immutable selection and independent sheet
admission are preserved. Lifetime/performance: retained owners, generation-bound
contexts and nonblocking drain semantics remain covered by the suites; no new
cache, allocation path or runtime mechanism was introduced in Phase 6.
Maintainability: the original plan is labelled historical where appropriate, and
the stale empty-allowlist statement in startup policy is corrected.

Critical/major findings: none in the reviewed scope. Evidence limitation: missing
historical sheet-generator input, explicitly recorded above. Positive observation:
schema identity, native execution, sheet evidence and production authorization
remain separate claims throughout selection and verification.

This completes Phases 1–6 for the scoped architecture implementation. Production
catalog activation, new executable admission, deployment, injection, hosted CI
execution, MSVC parity and live-game/coexistence validation are not established.
The user's earlier Phase 2 live-game report remains a separate historical report.
