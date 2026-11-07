---
status: complete
phase: 6
updated: 2026-11-06
---

# Game architecture review and staged implementation plan

## Completion — 2026-11-06

Phases 1–6 are complete for the scoped implementation and controlled verification.
The final [Phase 6 acceptance](../verification/phase6-admission-review.md) records
the artifact/admission review, fresh test results, exclusions, and the unavailable
historical sheet-generator input. Existing sheet output integrity was independently
verified; a fresh source-to-sheet regeneration is not claimed.

The architecture analysis below retains the original review context. Statements
under “Original implementation and gap” describe the pre-implementation baseline;
phase acceptance records supersede them. One native family and one sheet bundle
remain compiled. Additional families, production activation, and deployment remain
outside this completion.

This is a revised architecture review, not a production enablement record. It
describes the accepted boundaries that exist in the current tree and proposes
the smallest next changes needed to support a game-neutral core, a generic C
ABI, and multiple exact executable versions. The worktree is already dirty;
this plan does not assume that unrelated changes can be reset or reordered.

## Goal

Keep the framework, plugin transport, rendering host, lifecycle machinery, and
bootstrap contracts game-neutral. Keep FFXIV's generated native API and its
adapter-owned implementation in game-owned packages. Admit an executable only
when its exact identity selects an explicitly reviewed native API/layout/
bindings family. Permit several executable records to share a compiled family
when that reuse is reviewed, while allowing one family to have many executable
records and independent sheet/data schemas.

The target is not “one version enum with a larger allowlist.” The target is an
explicit selection tuple with no implicit version mapping:

```text
exact executable identity
  -> native API family
  -> layout/field-projection family
  -> executable binding/routes family
  -> independently selected sheet/data schema (or unavailable)
```

The tuple is retained by the session and by every capability derived from it.
No item in the tuple authorizes another item merely because a version string,
signature, source label, or successful row lookup appears compatible.

## Context & Decisions

The table separates accepted implementation from this plan's proposals. A
proposal is not an activation decision and must not be read as evidence of live
game support.

| Decision or fact | Status | Rationale and citation |
|---|---|---|
| The core uses stable game IDs, optional builtin factories, exact adapter-owned admission, and no concrete-game branch in generic services or UI. | **Accepted implementation** | [`docs/game-support.md`](../game-support.md), especially the factory and exact-build sections; [`andromeda-lib/src/composition.rs`](../../andromeda-lib/src/composition.rs) is the current composition site. |
| The generic C ABI remains the wire contract. Game-specific C tables are versioned capabilities over that transport, not additions to the generic core. | **Accepted implementation** | [`andromeda-abi/src/lib.rs`](../../andromeda-abi/src/lib.rs), [`andromeda-abi/include/andromeda.h`](../../andromeda-abi/include/andromeda.h), and the accepted bounded transport described in [`docs/plans/game-agnostic-architecture.md`](game-agnostic-architecture.md). |
| FFXIV's generated Rust namespace remains one cohesive generated API family for its source/layout contract. It must not be split into small generated fragments solely to make lightweight plugin consumers compile. | **Decision for this review** | The generated namespace is the canonical surface; [`docs/ffxiv-generated-api-versions.md`](../ffxiv-generated-api-versions.md) requires a real retained family when layouts differ. Lightweight consumers should use the FFXIV Rust SDK, not a forked subset of generated native declarations. |
| A new exact executable record may reuse an unchanged compiled native family, but the record must still select its own reviewed route/binding identity and executable digest. | **Accepted policy; target dispatch is proposed** | [`docs/game-support.md`](../game-support.md) separates executable, native, and sheet decisions. The current catalog supports multiple records but the adapter currently has one compiled family, as documented in [`docs/ffxiv-generated-api-versions.md`](../ffxiv-generated-api-versions.md). |
| RVAs and route addresses normally vary by executable even when the generated API/layout family is reused. | **Decision for this review** | A compiled family describes types and wrappers, not a process address cache. Each profile retains its own route/signature/binding evidence; [`andromeda-adapter-ffxiv/src/native_runtime.rs`](../../andromeda-adapter-ffxiv/src/native_runtime.rs) already retains module identity and generation. |
| Sheet/data schema compatibility is independent of native API compatibility. A native-admitted build may have no admitted sheet reader. | **Accepted policy; dispatch completion proposed** | [`docs/game-support.md`](../game-support.md) and [`andromeda-adapter-ffxiv/src/profiles/mod.rs`](../../andromeda-adapter-ffxiv/src/profiles/mod.rs) define separate `SheetSchemaCompatibility`; the runtime must preserve that separation through capability publication. |
| Move schema-independent richpresence helpers—bounded spans, bounded counts, SeString decoding, and the game-plugin status interpretation—from the plugin's `data_client.rs` into the FFXIV Rust SDK. Keep sheet names, field expectations, manifest/schema checks, joins, and product policy in richpresence. | **Accepted implementation** | The helpers and status extraction now live in [`andromeda-ffxiv-sdk/src/safety.rs`](../../andromeda-ffxiv-sdk/src/safety.rs), and the plugin uses them. The status interpretation is generic ABI behavior used by the FFXIV plugin; it does not create a core-to-game dependency. |
| Capabilities fail locally and retain session/profile/generation attachment. A missing data capability must not disable native, common, UI, or unrelated plugin services. | **Target rule** | Existing status vocabulary and session validation are in [`andromeda-abi/src/lib.rs`](../../andromeda-abi/src/lib.rs), [`andromeda-common/src/adapters`](../../andromeda-common/src/adapters), and the capability negotiation in `data_client.rs`. |
| Lifecycle delivery and rendering are distinct. Present/render-owner readiness is not a game update-thread guarantee and must not become a universal service callback mechanism. | **Accepted boundary; consolidation proposed** | [`docs/design/plugin-lifecycle-events.md`](../design/plugin-lifecycle-events.md), [`docs/design/framework-delivery.md`](../design/framework-delivery.md), and [`docs/design/dx11-render-owner-handoff.md`](../design/dx11-render-owner-handoff.md). |
| Bootstrap and payload need a versioned, generic handshake. Game-specific early compatibility selection remains optional and separate from post-load exact native admission. | **Handshake proposed; separation accepted** | [`andromeda-common/src/config/startup_config.rs`](../../andromeda-common/src/config/startup_config.rs) currently passes borrowed process/version spans; [`docs/design/startup-policy.md`](../design/startup-policy.md) separates early bootstrap from payload composition. |
| This review makes no live-game or deployment claim and does not authorize catalog changes. | **Boundary** | The current worktree registers a reviewed executable in [`andromeda-adapter-ffxiv/src/profiles/reviewed.rs`](../../andromeda-adapter-ffxiv/src/profiles/reviewed.rs); its presence is not proof of live execution. Historical empty-catalog descriptions must not be used as current facts. |

The architecture and review findings supplied by the explorer are also part of
the input record: `ref:ses_e539066d3ffes0BYFXFifUJo1K` and
`ref:ses_e539066cbffe2Dh5UqUQ4KaQvp`. They are cited here as findings, not as
substitutes for source-level validation.

## Original implementation and gap (historical review baseline)

### What is already true

* The default runtime can be composed without the optional `ffxiv` adapter.
  The builtin registration decision is concentrated in
  `andromeda-lib/src/composition.rs`; the generic registry does not own an
  FFXIV enum or a version switch.
* `andromeda-ffxiv-api` owns generated Rust native declarations, wrapper
  specifications, binding metadata, and generated C dispatch/schema material.
  `andromeda-adapter-ffxiv` owns profile selection, retained module/session
  state, native execution, hooks, and FFXIV service policy.
* `BuildProfile` already distinguishes executable fingerprint, source
  provenance, canonical bindings, execution bindings, projection contracts,
  and sheet compatibility. `native_runtime.rs` checks the selected profile,
  module digest, logical module, generation, and active admission before
  dispatch.
* `AnNativeApiV1` is generic transport. The FFXIV native namespace is a
  game-owned mediated capability, not a generic `player` object or a generic
  offset table.
* The data capability has copied records and bounded output handling. It
  negotiates `game.ffxiv.data` and checks interface/table size, major/minor,
  metadata generation, schema ID, data revision, and profile ID before reads.
* The bounded span/count helpers, SeString decoder, and status interpretation
  used by the FFXIV data plugin are now extracted into
  `andromeda-ffxiv-sdk/src/safety.rs`; the plugin consumes that SDK module.
  The parent reports three SDK tests and 53 plugin Windows GNU tests passing.
  Corrected Cargo.lock/plugin lock inputs make the forthcoming `--locked`
  validation reproducible; this report does not claim that validation has
  already run.
* The generic ABI's `struct_size`, major/minor, status values, session context,
  and per-table validation are the right foundations for independent C and Rust
  consumers. A game capability must use the same discipline.

### What is not yet true

1. The catalog model expresses executable records and one compiled native
   family, but the runtime/C endpoint still directly imports the one generated
   family (`andromeda_ffxiv_api::c_api as generated`). There is no explicit
   runtime object selecting a native API family, layout family, and bindings
   family as separate reviewed identities.
2. The current `BuildProfile::validate` path treats
   `compiled_native_source_sha256` as a compatibility check against the one
   compiled `GENERATED_SOURCE_SHA256`. Replacing that hash would only relabel
   the family; it would not add a second implementation.
3. `FfxivNativeEndpoint::schema`, `binding_count`, `describe`, and
   `typed_dispatch` all use one generated global. A future family must make
   descriptor/schema/dispatch selection atomic; advertising one schema while
   invoking another is forbidden.
4. The generated C schema computation in
   [`tools/ffxiv-api-gen/CApiEmitter.cs`](../../tools/ffxiv-api-gen/CApiEmitter.cs)
   lines 218–237 hashes type ID/kind/effective size/alignment and row contract
   facts. It does not visibly encode every field offset in the type manifest.
   Equal size/alignment can therefore conceal a changed field projection unless
   an additional layout identity is included and independently checked.
5. `richpresence` owns both reusable byte/probe/decoder mechanics and
   product-specific schema policy in one file. This is the first bounded
   extraction opportunity; splitting generated FFXIV native code is not.
6. The common service and capability lifecycle has several owners and
   publication paths. The target needs one generic lifecycle coordinator for
   publication, session attachment, disable/revoke, drain, and retention,
   while capability-specific failure remains local.
7. The bootstrap/payload handoff currently consists of a `StartupConfig` with
   two borrowed spans and no explicit wire version/header. Existing callers
   must remain compatible while a versioned generic handshake is introduced.
8. The parent corrected the stale ABI CI probe mismatch: it was `AnUiV1` size
   64 versus the canonical 72, not `AnRuntimeV1`. The canonical Rust and C
   header declarations agree at 72 bytes, with `input_text` at offset 64, and
   `examples/plugins/c/layout_probe.c` has been corrected. This is now an
   accepted correction; future CI work should improve cross-compiler/layout
   evidence rather than reopen the resolved identity or claim a remaining
   runtime-size ambiguity.

## Ownership and dependency target

The dependency direction is intentionally boring:

```text
andromeda-abi (generic C/Rust wire)
        ^
andromeda-sdk (generic plugin SDK)       andromeda-common (generic services/contracts)
        ^                         ^
andromeda-ffxiv-sdk --------------+       andromeda-lib (generic runtime/composition)
        ^                                     ^
andromeda-ffxiv-api (generated native)  andromeda-adapter-ffxiv (FFXIV policy/runtime)
                                                ^
                                  optional builtin composition only
```

The arrows mean “may depend on”; no generic package may depend on an FFXIV
package. The following ownership is normative for new work:

| Area | Owner | Must not own |
|---|---|---|
| Generic C ABI, table headers, status values, session conventions | `andromeda-abi` | Game IDs, executable names, RVAs, sheet fields |
| Generic host/plugin SDK and common services | `andromeda-sdk`, `andromeda-common` | FFXIV layouts, SeString policy, game version interpretation |
| Generated FFXIV native namespace and generated C dispatch families | `andromeda-ffxiv-api` | Executable admission, module leases, production activation |
| FFXIV Rust SDK | `andromeda-ffxiv-sdk` | Native offset authorization, executable selection, sheet schema policy |
| Exact identity, family selection, route/profile binding, native session, FFXIV services | `andromeda-adapter-ffxiv` | Egui, DX11 implementation, generic plugin manager internals |
| Sheet descriptors/readers and installation/resource admission | FFXIV adapter/sheet-owned crates | Native family assumptions; implicit latest-schema fallback |
| Registration and generic lifecycle/render integration | `andromeda-lib` plus common lifecycle owner | Game-specific match branches or game update-thread claims |
| Pre-payload compatibility plan | optional `andromeda-bootstrap-ffxiv` | Post-load native profile trust, sheet reads, generic ABI changes |

### SDK extraction boundary

The first change is deliberately narrow. Add an FFXIV SDK data utility module
(the exact file split may be `andromeda-ffxiv-sdk/src/data.rs` or a similarly
cohesive module) containing:

* bounded `offset + length` span extraction;
* bounded record/byte count calculation against a caller-supplied maximum;
* SeString-to-owned-text decoding, including packed integer parsing and malformed
  control-sequence rejection; and
* the status interpretation required by this FFXIV data plugin, while retaining
  the underlying generic ABI status definitions in `andromeda-abi`.

The SDK utility exposes SDK-owned errors for malformed data, limits,
unsupported encoding, and the ABI statuses it interprets for the game plugin.
The richpresence client maps those errors to its existing `DataClientError` and
`AnStatus` behavior. This extraction does not create a core-to-game edge and
does not move any product policy. The extraction must not move:

* `DataCapability` negotiation or table copying;
* `INPUT_MANIFEST_SHA256`, schema major/minor, metadata identity, or profile ID
  checks;
* sheet names, expected fields, ordinals, joins, language fallback, or output
  policy;
* richpresence-specific `WorldInfo`, `TerritoryInfo`, and other projections.

This makes the SDK useful to a lightweight plugin without making it an
authorization authority. It also avoids duplicating generated API declarations
or creating a reduced generated family for that plugin.

## Exact admission and family dispatch

### Identity tuple

An adapter may publish a native capability only after selecting one immutable
record by all of the following, as applicable:

1. game ID and case-insensitive executable/module basename;
2. architecture;
3. retained module identity and exact executable SHA-256;
4. the executable's opaque version requirement, checked against the observed
   game version when the game supplies one;
5. a reviewed native API family ID and layout/field-projection family ID;
6. a reviewed executable binding/routes family ID, including module ID, route
   inventory, signatures/RVAs, ABI carriers, and hook supplements;
7. an independently reviewed sheet/data schema ID, or an explicit unavailable
   result.

The first four items identify the executable. The next three select what can
run against it. They are recorded together but are never inferred from one
another. `version_hint` is diagnostic until the retained module and digest have
passed exact admission. Unknown, duplicate, or ambiguous identities fail
closed; there is no latest-profile fallback and no zero/wildcard digest.

### Many-to-one and many-to-many reuse

The mapping is intentionally not one-to-one:

```text
exe A digest ─┐                         ┌─ sheet schema S1
exe B digest ─┼─ native API/layout N1 ──┼─ sheet unavailable
exe C digest ─┘       routes R-A/R-B    └─ sheet schema S2
```

This diagram means each executable record explicitly names its route family;
it does not mean A, B, and C share addresses. A compiled native API/layout
family may be shared when generated types, field offsets, wrappers, and ABI
contracts are identical and reviewed. Route/binding profiles remain per
executable whenever RVAs or signatures differ, which is the normal case.

A changed field offset is a changed layout family even if the Rust type name,
source label, generated function name, or total type size remains unchanged.
A changed route is a changed binding family even if the native layout is
unchanged. A changed sheet descriptor is a changed sheet family even if native
calls remain valid.

### Selected-family runtime shape

The adapter should eventually construct an immutable `SelectedFamilies` value
owned by the admitted session, conceptually:

```text
SelectedFamilies {
  executable: ExactExecutableIdentity,
  native_api: NativeApiFamilyId,
  layout: LayoutFamilyId,
  bindings: BindingFamilyId,
  sheets: Option<SheetSchemaId>,
  provenance: ReviewedArtifactSet,
}
```

The concrete types and names are proposals. The invariants are not:

* `NativeExecutionContext` and every prepared call retain the selected
  bindings/layout identity, module lease, session, and generation;
* native `describe`, argument validation, C schema, and typed dispatch receive
  the same selected family object;
* caches and endpoint tokens include family identity and cannot be reused by a
  different executable or session;
* family code remains resident while callbacks, hooks, or cached calls can
  reach it; ordinary deactivation revokes new calls without optimistic unload;
* a test fixture may use multiple families, but a production record cannot be
  promoted by a hash/allowlist entry without an implementation behind it.

### Generated API policy

Do not split the current generated FFXIV API into “small consumer subsets.”
Generated Rust types, layout assertions, wrapper specifications, binding
metadata, C schema, and dispatch are one family artifact. A lightweight plugin
consumer should depend on the FFXIV Rust SDK for copied, policy-free utilities
and on mediated capabilities for data/native access.

When a genuinely different native family is needed, retain the old family and
add the new generated family under an explicit versioned module/package. Audit
all generated `crate::` paths, layout assertions, wrappers, hooks, C schema,
and adapter projections together. A new source hash or profile constant without
that retained implementation is a stop condition.

## C ABI and schema identity risks

The generic C ABI must remain independently consumable by C11/C++17 and Rust
plugins. Generic tables continue to use `AnHeader`, `struct_size`, explicit
major/minor, nullable function pointers, session context, and status results.
The FFXIV native C facade is a capability-specific, generated table over that
generic transport; it must not leak FFXIV fields into `andromeda.h`.

The generated C schema is a safety boundary, not only a discovery checksum.
`CApiEmitter.cs:218-237` currently combines a type manifest with per-row
logical IDs, binding IDs, contract hashes, result kinds, callback flags,
argument count/kinds/widths, and result widths. The review must make field
projection identity explicit:

1. include canonical field/member identity, offset, size, alignment, kind, and
   aggregate/union metadata in a layout manifest, or include a separately
   versioned layout hash in the schema;
2. ensure the generated Rust layout assertions, C header schema, C++ shim, and
   adapter `LayoutContract` values are derived from and checked against the same
   reviewed facts;
3. make `NativeEndpoint::schema`, `describe`, and `typed_dispatch` use the
   selected family, never a global `SCHEMA` from the default generated family;
4. reject a schema/layout mismatch before any native receiver or field offset is
   read; and
5. keep public plugin ABI versioning separate from generated source provenance.

The current `andromeda-ffxiv-api/src/data_abi.rs` test records
`AnFfxivDataV1` as 64 bytes with `sheet_info` at offset 56, while the C header
records the same appended minor-1 table. That data table is independent of the
generated native C schema. Do not use its size as evidence for native layout
compatibility.

### ABI CI correction and remaining improvements

The stale probe was `AnUiV1`, not `AnRuntimeV1`. The parent verified that the
canonical Rust declaration and C header agree on `AnUiV1 == 72` bytes, with
`input_text` at offset 64, and corrected
[`examples/plugins/c/layout_probe.c`](../../examples/plugins/c/layout_probe.c)
accordingly. `AnFfxivDataV1 == 64` remains a separate FFXIV data-capability
layout and is not evidence about `AnUiV1` or generated native layout.

That correction is complete and must not be described as a pending 64/72
identity question. Future ABI CI improvements remain appropriate: run the
corrected Rust/C/C++ layout assertions across native and Windows GNU targets,
archive compiler/target/offset output, and retain deliberate mismatch tests.
Those improvements are a future CI gate, not a request to change the canonical
72-byte contract or to reopen the corrected probe. No generated FFXIV family
promotion may bypass a failing generic ABI probe.

## Capability-local failure, sessions, and lifecycle

### Capability attachment

Every published capability is attached to the host session and to the selected
module generation. Its opaque context must carry or reach:

* session validation and revocation;
* exact executable/family identity;
* retained module lease and generation;
* capability-local active/unavailable state; and
* operation-specific affinity and admission requirements.

Phase 2 record contract: the registry records the namespace/major, a retained
provider/owner, and immutable adapter-supplied profile/provenance and generation
observations. A plugin's host session is attached separately by the provider;
it is not the shared native service session. Common/UI providers need no native
module or family field. The record may report capability-local failure and
quiescence, but **must not** own a second mutable authorization, session-active,
or generation-validity flag. Existing provider gates remain authoritative for
every cached callback. Explicit cross-version family IDs belong to Phase 3.

A data reader may return `NOT_READY`, `STALE`, `REVOKED`, `VERSION`, or
`UNSUPPORTED` for its own capability. That result must not deactivate a valid
native capability or stop ordinary plugin frames. A failed native hook may
unpublish only the affected provider and retain its owner/trampoline according
to the failed-resident rule. A session close revokes cached calls as well as
new lookup; it does not free code still reachable by an admitted callback.

### Lifecycle is not rendering

The common lifecycle table reports host/runtime milestones through its own
versioned publication and render-owner delivery rules. Rendering is a DX11
owner/Present concern. Native game services, data reads, control-worker
admission, and lifecycle snapshots must not assume that Present is the game
thread, a framework tick, or a safe native call site.

The implementation target is:

* render callbacks execute only under the render-owner lease and frame/scope
  tokens;
* lifecycle callbacks use the lifecycle publisher and its delivery budget;
* synchronous service queries use their declared control/service affinity;
* game-thread operations remain unavailable until an adapter supplies a
  reviewed scheduling path; and
* no callback waits on the other lane during shutdown.

### Service lifecycle consolidation

Consolidate generic service lifecycle in one owner/coordinator rather than
allowing each capability to invent publication and teardown rules. The owner
should provide one ordered sequence:

```text
stop new publication
  -> revoke session/capability admission
  -> drain already-admitted calls without waiting from a callback
  -> retain owners, code, tables, and module leases as required
  -> publish local unavailable/failed-resident result
```

Capability implementations provide operation-specific validation and failure
state; they do not own generic plugin-manager state, render locks, or unload
policy. This preserves the current conservative no-native-hot-unload rule.

## Bootstrap–payload handshake

The early entry plan and the post-load payload remain separate phases. The
bootstrap may select an optional game-owned compatibility plan by feature,
basename, and architecture, but that is not exact native build admission. The
payload performs generic initialization, then the optional adapter performs
exact retained-module admission.

The proposed next-generation handoff is a generic `StartupHandoffV1` (name
subject to API review) with:

* a C-compatible header containing `struct_size`, ABI major/minor, and reserved
  fields;
* borrowed UTF-8 spans for process name and diagnostic version, copied by the
  callee during the export call;
* generic bootstrap result/capability bits such as “early plan completed” or
  “payload load permitted,” with no FFXIV fields; and
* an explicit payload acknowledgement/status so a malformed or unsupported
  handoff cannot be mistaken for readiness.

The existing `StartupConfig` span ABI remains the compatibility baseline until
the new export/handshake is implemented and probed. The migration must support
struct-size negotiation and preserve the no-work-from-`DllMain` rule. A
successful handshake proves only startup protocol behavior; it does not prove
native profile trust, executable authorization, hook safety, or live-game
execution.

## Staged implementation plan

Status protocol: **[COMPLETE]** is accepted and finished; **[IN PROGRESS]** is
the sole active phase; **[PENDING]** is ordered future work; **[DEFERRED]** is
outside this review. There is exactly one **CURRENT** task below: 2.2.

### Phase 0 — accepted boundaries and baseline [COMPLETE]

- [x] **0.1** Keep the generic core, generic C ABI, optional composition, exact
  profile admission, independent sheet compatibility, failed-resident native
  lifetime, and no-live-game evidence boundaries.
- [x] **0.2** Preserve the dirty worktree and inspect parent-provided changes;
  do not rewrite historical migration documents to make this report appear
  accepted.
- [x] **0.3** Treat `docs/game-support.md`,
  `docs/ffxiv-generated-api-versions.md`, and
  `docs/plans/game-agnostic-architecture.md` as policy inputs, not proof that
  family-dispatch work is complete.
- [x] **0.4** Record the corrected `AnUiV1` probe fact: canonical Rust/C layout
  is 72 bytes with `input_text` at offset 64; the probe correction is complete.

### Phase 1 — FFXIV SDK helper extraction and status ownership [COMPLETE]

- [x] **1.1** Extract schema-independent bounded data helpers into the FFXIV
  Rust SDK.
  - [x] **1.1.1** Implement bounded span extraction and bounded record/byte
    count calculation.
  - [x] **1.1.2** Implement the SeString decoder, including packed integer
    parsing and malformed control-sequence rejection.
  - [x] **1.1.3** Keep sheet names, expected fields, manifest/schema identity,
    metadata, joins, language policy, projections, and capability negotiation
    in richpresence.
  - [x] **1.1.4** Extract the probe/final status interpretation used by the
    FFXIV data plugin into `andromeda-ffxiv-sdk/src/safety.rs`, while keeping
    generic ABI status definitions in `andromeda-abi`.
  - [x] **1.1.5** Do not split generated FFXIV native API sources for
    lightweight consumers.
- [x] **1.2** Decide and document ownership of reusable probe/final status
  handling.
  - [x] **1.2.1** Distinguish generic ABI status definitions from the
    FFXIV-plugin status interpretation.
  - [x] **1.2.2** Extract the game-plugin status interpretation into the FFXIV
    SDK safety module without adding a core-to-game edge.
  - [x] **1.2.3** Preserve current `AnStatus` mappings; parent reports three
    SDK tests and 53 plugin Windows GNU tests passing.
- [x] **1.3** Audit other FFXIV plugins for duplicate byte/SeString or
  status-safety mechanics; reuse the SDK utility only where the same
  schema-independent contract applies. `discordbridge` has a distinct chat
  span/probe path, not a matching SeString or FFXIV data helper; no reuse needed.
- [x] **1.4** Stop if helper reuse requires richpresence policy, a native
  layout, an executable profile, or a generic-core game edge.

### Phase 2 — capability and service lifecycle consolidation [COMPLETE]

- [x] **2.1** Define the capability attachment record contract without adding
  duplicate authorization state; defer explicit selected-family IDs to Phase 3.
- [x] **2.2** Route publication, lookup, cached-call validation, revocation,
  and failed-resident retention through one generic lifecycle coordinator.
- [x] **2.3** Add fixtures for native failure with data/common success, data
  failure with native/common success, cached-call revocation, generation
  changes, and no callback-thread wait during disable.
- [x] **2.4** Keep lifecycle and render-owner delivery as separate lanes; add no
  implicit game tick or Present-to-native-call bridge.
- [x] **2.5** Exit only with a capability-local failure matrix,
  lifecycle/render thread trace, retained-owner proof, and unchanged ordinary
  plugin frame probe.

Accepted inline on 2026-11-06. The final Windows GNU/Wine run passed common
**164**, adapter **211**, runtime **252**, combined same-session **1**, and
installed-sheet **5** tests. Workspace/opt-in compilation, formatting,
architecture, core isolation, and diff checks passed. See
[Phase 2 acceptance](phase2-capability-lifecycle-acceptance.md) for the matrix,
thread trace, retained-owner proof, exact command archive, and exclusions.
Four unstaged runtime DLL tests remain filtered; ignored tests are not counted
as passing. Controlled native transport/backend evidence does not establish
live FFXIV execution. Explicit selected-family IDs remain Phase 3 work.

#### Historical checkpoints (superseded by the acceptance above)

The following entries preserve the failures and open items at each checkpoint;
their incomplete/NO-GO statements are historical, not the current phase status.

Phase 2 checkpoint (2026-11-05): an optional sheet-attachment wrapper was
tested but rolled back after review found a mandatory bind/close race. No
production lifecycle behavior from that attempt is retained. The next design
must use provider-owned cached-call gates, preserve mandatory transactional
teardown, and prove callback quiescence before plugin stop. This phase is not
complete; an optional data attachment failure currently can still propagate
through the mandatory event group.

First retained Phase 2 slice: `EventDrainGroup::session_quiescent` now polls
every provider, even when an earlier provider is busy. This lets a later
closed, quiet data provider retire its own route while the aggregate remains
non-quiescent until all providers finish. A deterministic two-provider test
observes that cleanup and passes under Windows GNU/Wine; it would fail with
the prior short-circuit poll. This does not change bind/activation failure
isolation, callback authority, or the selected adapter's quarantine policy.

The broader Windows GNU/Wine common-suite check is not a clean baseline: a
parallel run failed two lifecycle/message contention tests (154/156), and a
single-thread rerun failed two different native scan/admission tests (154/156).
These are not Phase 2 acceptance evidence and were not fixed by this attempt.
Reproduce and isolate the environment-sensitive cases before claiming the
capability-local failure matrix or a passing parent suite.
On focused single-test reruns, both lifecycle/message contention cases passed;
the two native signature/scan cases failed individually. Investigate those
native fixture assumptions before treating the full suite as a clean gate.

Phase 2 progress (2026-11-05): the two native scan tests now use two retained
32-byte module anchors instead of the over-broad `MZ` fixture; Wine had found
more than the bounded provider's 8,192-match ceiling. No production scan
semantics changed. The Windows GNU/Wine common suite passes 157/157 serialized.
`EventDrainGroup` also polls every provider for teardown progress while keeping
the aggregate false until all are quiet.

Optional FFXIV sheet data is now attached at the host session boundary, rather
than included in mandatory `EventDrainGroup` bind/activation. Binding completes
before session publication; failed optional bind requires confirmed close and
quiescence or denies publication and retains the owner. Failed activation closes
locally; close errors quarantine instead of permitting plugin stop. Session
quiescence includes optional in-flight calls, and cached calls retain the
provider's existing admission authority. Parent-owned focused Windows GNU/Wine
tests and adapter suite pass; the architecture and isolation guards pass. This
is **not** generic lifecycle consolidation or native-hook failure isolation.
The full runtime test suite remains unaccepted: an unrelated clipboard paste
assertion failed first, poisoning shared UI test state (134 passed, 116 failed,
1 ignored). Do not count the subsequent poisoned failures as independent
Phase 2 regressions or as passing evidence.
The loader-only suite likewise needs a staged
`ANDROMEDA_DISCORDBRIDGE_CHAT_PLUGIN_DIR`; without it the first real-DLL test
fails and poisons the shared loader test lock (14 passed, 58 failed, 1 ignored).
Focused optional-attachment and adapter fixtures pass, but a fully staged
runtime matrix remains a separate exit gate.

Phase 2 inline verification (2026-11-06): the keyboard paste test now supplies
a thread-local clipboard value only while routing its keys, without changing
the real Unicode clipboard round-trip test. The splash fade fixtures now derive
their deadlines from the five-second `IDLE_SECONDS` constant; both previously
failing assertions reproduce independently with the old ten-second timings.
The serialized Windows GNU/Wine runtime suite passes **246 passed, 1 ignored,
4 filtered out**, excluding the unstaged Discordbridge, Rust command SDK,
and two real plugin-message DLL tests; the broker-lock contention DLL test is
already ignored. No fixture was staged, and none of these tests is claimed
passing.

The optional incoming-chat native hook now cancels its own hook group and
withdraws its enriched interface on an install error, rather than propagating
the error into selected-adapter teardown. A focused test proves that failure
closes the producer/table while an independent service remains resolvable;
the Windows GNU/Wine adapter suite passes 209 tests (28 ignored). This is a
capability-local failure slice, not proof of real native detour failure or
isolation of the canonical chat hook, which still gates adapter installation.
The Phase 2 native/data/common failure matrix and lifecycle thread trace
remain open.

Further Phase 2 work (2026-11-06): canonical chat hook installation now
distinguishes typed route-local failures from shared-authority failures. A
local failure cancels the chat group and closes the existing command-service
owner gate, leaving independent providers selected; shared-authority failures
still quarantine the adapter. Incoming/duty outcomes are classified separately,
and callback-reachable hook deactivation/installer rollback retains owners
without synchronous backend teardown. Common/native C calls and host logging/
querying hold the existing per-plugin admission through their final plugin-
memory access; normal stop closes this admission and polls quiescence without
waiting, with a narrow synchronous Stop callback exception for host logging/
querying and cleanup paths. The Windows GNU/Wine suites pass: common 161/161,
adapter 210 passed/28 ignored, runtime 248 passed/1 ignored/4 unstaged DLL
tests filtered. Architecture, core-isolation, and formatting guards pass.
This still does **not** close Phase 2: controlled production installer backend-
fault propagation and the positive same-session native/data/common/frame and
generation matrix remain unproven. Focused tests of the actual host callback
pointers now establish worker admission/denial, untouched denied query output,
and a synchronous same-session Stop exception (9 Windows GNU/Wine tests passed).

Authorized read-only Wine data input at
`/home/mimi/.xlcore/ffxiv/game/sqpack/` (fixture root is its parent `game/`)
also passed real sheet-row and same-session generation/marker-revocation
callbacks. A one-shot test backend produced a controlled no-change chat hook
creation failure through the actual adapter install path, with command owner
closure and native provider continuity. The current loader fixture proves
optional failure leaves common operations and ordinary frames usable, but it
does not instantiate that same real FFXIV sheet provider and native endpoint in
one host session. Keep 2.2–2.5 open until that combined acceptance path and
thread/retention evidence have been established; do not treat independent
positive tests as the combined matrix.

### Phase 3 — explicit native family selection [COMPLETE]

User reports live-game execution working after Phase 2. This is additional
user-confirmed execution evidence; the archived Phase 2 controlled-fixture
results retain their original scope.

Phase 3 verification path: first make reviewed API/layout identities explicit
and reject inconsistent family/artifact records; then thread an immutable
selection through runtime consumers after exact identity/version checks.
Use the existing two-module Windows fixture for executed route/cache evidence,
extend it with distinct route markers and wrong-layout negatives, and retain
all generated artifacts. Final gates are adapter/common/runtime Wine tests,
Windows workspace/opt-in checks, architecture/isolation/format checks, and
selected-family/provenance traces. Inline implementation owns each gate.

- [x] **3.1** Introduce explicit reviewed identities for native API family,
  layout family, binding/routes family, and sheet schema while preserving old
  profile records and source provenance.
- [x] **3.2** Make profile selection return one immutable selected-family tuple
  only after exact executable identity and version consistency checks; a version
  string alone remains diagnostic.
- [x] **3.3** Refactor `FfxivNativeRuntime`, endpoint description, argument
  validation, prepared calls, hooks, and field projections to use that tuple.
  Keep RVA/signature data in executable binding records, not global family state.
- [x] **3.4** Add two-executable fixtures: shared compiled API/layout with
  distinct reviewed routes, and a genuinely different layout family. Prove
  many-to-one reuse, wrong-family rejection, stale-cache rejection, and no
  latest-profile fallback.
- [x] **3.5** Retain every complete generated family. If a second family is
  required, dispatch it explicitly; never change a hash constant in place.
- [x] **3.6** Exit with selected-family traces, per-executable route markers,
  wrong-layout negatives, and artifact/provenance manifest hashes.

Accepted inline on 2026-11-06. Runtime authorization now consumes the registry's
immutable tuple; provider routes and explicit implementation dispatch reach
generated metadata, validation, calls/hooks, and registry projections. Two cached
independently built DLL fixtures execute distinct routes through the actual
factory and generated Rust/C surfaces. Cross-build cached preparations and a
physically shifted receiver layout fail before native mutation. Unsupported
families remain rejected; the complete existing generated family is retained.
Final Windows GNU/Wine results: common **164**, adapter **216**, runtime **252**,
executed-family **1**, same-session **1**. All build/architecture/isolation/format
gates passed. See [Phase 3 acceptance](phase3-native-families-acceptance.md) and
`/tmp/opencode/phase3-completion/` for exact commands, hashes, traces, and limits.

Historical initial slice (2026-11-06): reviewed artifacts now name typed native API,
layout, binding, and sheet-schema families. `select_families` checks exact
fingerprint and observed version before returning a private-field immutable
tuple retaining the selected record and its executable-owned route table.
`GameRegistry` retains that tuple. Existing source/provenance records and the
complete generated family are preserved. Wrong compiled API/layout identities
and inconsistent binding-family provenance fail validation.

Windows GNU/Wine adapter suite: **214 passed, 29 ignored**;
`/tmp/opencode/phase3-family-records.log` includes selected-family body traces.
Windows workspace and opt-in compilation, architecture, core isolation, and
format checks pass. Record-level reuse is established, but distinct executed
routes, runtime-wide tuple consumption, and genuinely different-layout/cache
fixtures remained 3.3–3.6 work at that checkpoint. The acceptance above supersedes
that incomplete status.

### Phase 4 — C schema/layout identity and ABI CI [COMPLETE]

Implementation/evidence: [Phase 4 readable bindings and layout checks](../verification/phase4-readable-layout.md).
Readable Rust methods and C aliases are staged for all 2,831 accepted bindings.
Schema v2 is promoted using the user-approved newer IR, after verifying all pinned
source hashes and exact replay of the 2,831 frozen records. The original frozen
baseline and native-family provenance are retained; the C inventory records the
new input separately. The reusable ABI matrix is wired into CI and passes locally
on Linux and Windows GNU/Wine for every currently compiled family (one: `Pinned`).
The generic header baseline was reviewed against committed history and refreshed;
independent C/Rust plugins pass both the host harness and real plugin manager.

- [x] **4.1** Extend generated schema/layout identity so field offsets and
  projection contracts cannot be hidden by equal type size/alignment; review
  `CApiEmitter.cs:218-237` inputs and outputs.
- [x] **4.2** Make generated C describe/count/schema and dispatch select one
  family as a unit; add C11/C++17/Rust cross-layout checks for each family.
- [x] **4.3** Run the corrected `AnUiV1` 72-byte/offset-64 probe across native
  and Windows GNU targets, archive compiler/target/offset output, and retain a
  deliberate mismatch test. Do not reopen the resolved 64-versus-72 identity.
- [x] **4.4** Prove the generic ABI remains unchanged for unrelated plugins
  while the FFXIV capability schema is versioned independently.
- [x] **4.5** Exit with schema hash inputs, field-offset manifest,
  generated-output hashes, C/C++/Rust probe logs, and deliberate stale-layout
  rejection.

### Phase 5 — versioned bootstrap/payload handshake [COMPLETE]

Protocol: [versioned startup handshake](../design/startup-handshake.md).
Evidence: [Phase 5 acceptance](../verification/phase5-startup-handshake.md).

- [x] **5.1** Specify a generic versioned handoff with struct-size negotiation,
  borrowed span rules, bootstrap result bits, and payload acknowledgement.
- [x] **5.2** Add compatibility tests for old/new handoff sizes, null/empty
  spans, invalid UTF-8, unsupported minor, early-plan failure, and payload-load
  gating.
- [x] **5.3** Keep optional FFXIV bootstrap composition separate from post-load
  exact profile selection; add no game fields to the generic handshake.
- [x] **5.4** Exit with a fresh-process handshake matrix and raw entry/payload
  logs, making no claim beyond protocol and startup sequencing.

### Phase 6 — review-gated admission and documentation [COMPLETE]

Review and evidence: [Phase 6 acceptance](../verification/phase6-admission-review.md).

- [x] **6.1** Review independent native API/layout/bindings family artifacts
  and exact executable records.
- [x] **6.2** Review independent sheet schema/resource evidence; admit no sheet
  capability when that evidence is absent, even if native admission succeeds.
- [x] **6.3** Run parent-owned workspace, Windows-target, C ABI,
  architecture/isolation, format, fixture, and controlled native tests using
  fresh evidence directories.
- [x] **6.4** Keep production catalog activation, deployment, injection, and
  live-game execution outside this plan unless separately authorized.

### Explicitly deferred [DEFERRED]

- [ ] **D.1** Split generated FFXIV native declarations into consumer-specific
  subsets.
- [ ] **D.2** Add a generic game/player/character model to core.
- [ ] **D.3** Map semantic version labels implicitly to native or sheet families.
- [ ] **D.4** Add native hot-unload, unsafe retry after failed-resident hook
  setup, or a render-thread substitute for a reviewed game-thread scheduler.
- [ ] **D.5** Claim production FFXIV catalog activation, live-game validation,
  MSVC parity, or coexistence with external injectors.

## Verification ownership and evidence budget

The parent session owns validation and citation review for this document. Each
implementation phase has a narrow evidence budget; a passing command must not
be reused as evidence for a different claim.

| Claim/gate | Owner | Minimum evidence | Budget/stop condition |
|---|---|---|---|
| SDK helpers preserve richpresence behavior | FFXIV SDK + plugin lane; parent validates | Focused Rust tests for bounded helpers, SeString decoding, and extracted FFXIV-plugin status interpretation plus richpresence projection/status tests | Parent reports 3 SDK tests and 53 plugin Windows GNU tests passing; corrected lockfiles make `--locked` validation forthcoming. Stop on changed status, text decoding, or schema behavior. |
| Generic core remains game-neutral | Architecture lane | Selected dependency graph, default build/test, source-boundary guard, no new generic-to-FFXIV edge | One graph and one guard log. Any new edge is a stop. |
| Capability failure is local and session-bound | Common/service lane | Positive/negative fixture matrix, cached-call revocation, generation mismatch, retained owner trace | One deterministic fixture matrix. Stop on global failure or unsafe drop. |
| Exact family dispatch is real | Native adapter lane | Two executable identities, selected family IDs, distinct route execution markers, wrong-family/layout negatives | One fresh fixture directory per family. Hash-only admission is a failure. |
| C schema matches dispatch/layout | Generator + ABI lane | Generator inputs/outputs, field-offset schema evidence, C11/C++17/Rust probes, corrected `AnUiV1` 72-byte/offset-64 probe, deliberate mismatch rejection | One candidate emission and one independent validation run. Stop on a probe failure or any regression of the corrected canonical layout; the old 64/72 identity ambiguity is resolved. |
| Lifecycle is not rendering | Runtime/render lane | Thread/owner trace for lifecycle, service, and render callbacks; no-wait shutdown fixture | One focused trace run. Stop if Present is treated as game-thread permission. |
| Bootstrap/payload handoff is versioned | Entry/runtime lane | Fresh-process old/new handoff cases and raw status logs | One matrix across supported feature modes. Stop on malformed-span acceptance or readiness overclaim. |
| Production authorization | Release/review owner | Exact executable digest, source/provenance/artifact manifests, native controlled execution, independent sheet evidence | Not part of this plan. Preserve the currently registered reviewed profile; no live-game/deployment claim follows from registration. |

## Stop conditions and review rules

Stop and request architectural review if any change:

* adds a game-specific dependency to generic ABI/SDK/common code;
* uses a version string, basename, signature match, or changed hash as a
  substitute for exact executable admission;
* maps one executable's RVAs or sheet reader through a global cache to another;
* advertises one C schema while dispatching another family;
* changes a generated field projection without a layout/schema identity change;
* turns a local capability failure into global adapter or render failure;
* conflates lifecycle delivery, Present/render ownership, and game-thread
  scheduling;
* drops retained code, tables, trampolines, or module leases while callbacks may
  still be reachable;
* modifies the generic handshake with FFXIV-specific fields; or
* treats emission, semantic comparison, compilation, fixture execution,
  executable authorization, or deployment as the same claim.

The plan is complete only when the parent has reviewed the moved-helper diff,
the exact explorer citation, the corrected `AnUiV1` probe fact, and the
distinction between accepted implementation and proposed future work. No
commit is requested by this document.
