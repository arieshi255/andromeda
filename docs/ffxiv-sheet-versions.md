# Adding an FFXIV sheet-schema version

This guide describes adding another **generated sheet bundle** to
Andromeda. For executable
support, see [adding game and version support](game-support.md).

An executable version, a data revision, and a sheet-schema version are different
things. Several FFXIV executable/data revisions may use the same sheet structs;
another revision may need different structs. Review that relationship explicitly.
**World uses the identity of the complete sheet bundle**, just like every other
sheet; do not introduce a separate World struct/source identity.

## Current implementation and the work required

The runtime selects either the pinned full bundle or the recovered 3.3 physical
schema through `SheetImplementation`. The latter covers six sheets, 91
physical descriptors and one explicit derived loading-image field; unnamed
physical fields remain `unknown_N`. Its complete selected
inventory is independently hashed, and unsupported sheets are omitted from
enumeration. See [the 3.3 worked example](ffxiv-33-support.md#independent-sheet-selection).
Profiles may reuse a reviewed schema with different approved data markers;
`uses_compiled_reader()` still rejects unknown bundles.

Data ABI 1.2 reserves ordinals at `0x80000000` and above for reviewed semantic
projections. Both descriptor and value carry `AN_FFXIV_FIELD_DERIVED`; physical
ordinals and EXH validation are unchanged. Consumers match semantic names and
kinds, validate flags on both sides, and invalidate bundles when metadata changes.

The selected executable carries an optional sheet-family identity in
`SelectedFamilies`; adding another bundle requires supported selection and matching reader/descriptor/type
paths. `None` remains a valid native-only build configuration.

The existing tools also verify one pinned source inventory. They are not general
downloaders or upstream generators and have no arbitrary-version switch. Adding
another input requires a reviewed extension of their input specifications, not
replacing the old pins or disabling verification.

### Retained evidence and input availability

The [final architecture review](verification/phase6-admission-review.md) verified
the existing 816-file projected output manifest (`5d084b75…`) and 21,175 descriptors
over 808 sheets (`7d585dec…`). The common input identity is `f45417d8…`; full hashes
are in the provenance documents below. Five installed-provider tests also ran.

At that review, `/tmp/opencode/ffxiv-ironworks-generator/ironworks_sheets` was
absent. The generator replay commands below are therefore **conditional on
restoring the exact verified input**, not a ready-to-run download recipe. A
relocated input is acceptable only if the complete pinned inventory verifies.
Do not reconstruct it from projected output and call that upstream evidence.
Fetching/regenerating replacement inputs or changing toolchains needs approval.
Retained output integrity and a successful World row read cannot establish
compatibility for a new schema or installation revision.

## 1. Decide whether a new bundle is necessary

Compare the candidate's schema definitions with an existing supported bundle:
sheet names, field ordering and ordinals, primitive conversion widths, nested
types, arrays/counts/strides, strings, packed booleans and subrow behavior.
Matching one sheet or successfully reading World.Name is not sufficient.

- **Existing structs are compatible:** reuse that reviewed bundle. Set each
  executable profile's `SheetSchemaCompatibility.marker_revision` to its approved
  data revision while keeping the shared bundle identity. Do not regenerate or
  duplicate structs just because `ffxivgame.ver` changed.
- **Structs differ:** follow the remaining steps to add a distinct compiled bundle.
- **Compatibility is unproven:** leave the profile's `sheet_schema` as `None`.
  Native profile support may remain available; sheet access stays unavailable.

The existing input/output provenance is recorded in
[`andromeda-ffxiv-sheets/PROVENANCE.md`](../andromeda-ffxiv-sheets/PROVENANCE.md) and
[`sheet_schema/PROVENANCE.md`](../andromeda-adapter-ffxiv/src/sheet_schema/PROVENANCE.md).

## 2. Prepare authoritative generated inputs

Obtain or generate the candidate Rust sheet source using a known upstream schema
revision and generator. Record the upstream revision, generator/runtime versions,
exact command, generated Excel marker, dependency identities and license notices.
Fetching new sources, dependencies or toolchains needs approval. Preserve the
existing inputs and evidence; do not modify or build the read-only
`FFXIVClientStructs` clone. Its native-layout provenance is not a sheet-schema
generation workflow.

Build a canonical **whole-input inventory**: sorted relative paths and SHA-256 of
their contents, then SHA-256 of that inventory. The current tools inventory
`src/**/*.rs`, `Cargo.toml`, `Cargo.lock` and `README.md`, excluding `target/`;
they reject unexpected input files. The source lockfile participates in input
identity even though it is not copied into the projected package.

Keep these facts distinct:

| Fact | Purpose |
| --- | --- |
| Whole-input manifest hash | Identity shared by generated types and descriptors |
| Projected output hashes | Reproducibility and integrity of the compiled source |
| Descriptor digest | Integrity of flattened descriptor names, ordinals and types |
| Observed installation marker | Per-profile data revision, not schema identity |

Do not stamp the new inventory hash onto old generated code. If compatible
definitions are deliberately reused, record reuse of the existing bundle rather
than pretending an ungenerated candidate has been compiled.

## 3. Project types and emit matching descriptors

Both outputs must come from the **same verified candidate input**:

1. [`scripts/project-ffxiv-sheets.py`](../scripts/project-ffxiv-sheets.py) projects
   already-generated Rust types, notices and provenance. It verifies source and
   formatter pins and applies reviewed mechanical transformations. The current
   `HairMakeType` split is specific to its pinned input; a new input needs its own
   validated split if necessary. Keep all files below the repository's
   2,000-physical-line cap.
2. [`scripts/emit-ffxiv-sheet-schema.py`](../scripts/emit-ffxiv-sheet-schema.py)
   extracts flattened field descriptors into shards and records the input
   manifest, counts and descriptor digest. Its supported grammar includes literal
   `row.field` conversions, nested `Type::populate`, and literal array count/stride.
   Unsupported or ambiguous syntax must reject the candidate, not silently omit
   fields or sheets.

Extend the tools with immutable input specifications for old and new bundles.
Preserve the old hashes, counts, formatter/generator facts and transformations.
The projector currently also emits a fixed package name, facade and provenance
text: review those outputs when introducing version-specific modules/packages.
Review grammar extensions with positive and rejecting fixtures.

For reference, these are the **existing pinned-bundle** commands. They write only
scratch outputs, but require the retained pinned input and formatter to exist:

```sh
SOURCE=/absolute/path/to/restored/ironworks_sheets
# Fresh destination inside this checkout: required by the current projector.
OUT="$PWD/target/ffxiv-sheet-candidate-new"
test -d "$SOURCE"
test ! -e "$OUT"
python3 scripts/project-ffxiv-sheets.py --input "$SOURCE" --output "$OUT/types"
python3 scripts/emit-ffxiv-sheet-schema.py --source "$SOURCE" --output "$OUT/descriptors"
python3 scripts/emit-ffxiv-sheet-schema.py --source "$SOURCE" --output "$OUT/descriptors" --check
```

Use fresh owned scratch destinations. The current tools reject a different
inventory even when `--input`/`--source` points to it. After extending the tools,
document the actual new-bundle selection and exact commands; do not advertise a
nonexistent `--version` option. Never generate a new bundle over the shipping old
types or descriptor directory.

The projector requires an output beneath the checkout so it inherits the pinned
rustfmt configuration; an arbitrary `/tmp` output is rejected. The paths above
are examples to replace with a verified source and a fresh owned destination.
Archive the original input inventory as well as both candidate output inventories
so a temporary directory's later removal does not erase the reproduction inputs.

Require deterministic regeneration and an independent comparison of the original
field/ordinal/type structure against both projected types and descriptors.
Formatting or source splitting must not change conversion semantics.

## 4. Compile both bundles without changing old behavior

Keep the old types and descriptors available. Add the candidate as a versioned
module tree or game-owned workspace package with its paired descriptor catalog.
For example, `s1` and `s2` can be internal bundle keys; they are not new game IDs
or plugin ABI versions. Review generated `crate::` paths when relocating code.

Keep game-specific dependencies inside game-owned crates and the optional FFXIV
feature graph. Do not import generated sheet types into generic runtime/native
contracts or enable FFXIV by default. Retain notices and per-bundle provenance.

Compilation validates Rust types and assertions only. It does not prove that a
candidate decodes game resources correctly or authorize a profile to use it.

## 5. Make every sheet-data path use the selected bundle

This is required implementation work for a second, different bundle. Audit these
currently single-bundle paths together:

| File | What must become bundle-specific |
| --- | --- |
| [`profiles/mod.rs`](../andromeda-adapter-ffxiv/src/profiles/mod.rs) | Supported compiled bundle selection; keep profile marker separate |
| [`sheet_admission.rs`](../andromeda-adapter-ffxiv/src/sheet_admission.rs) | Carry the selected bundle into `SheetDataLocal` and reader construction |
| [`sheet_schema_gate.rs`](../andromeda-adapter-ffxiv/src/sheet_schema_gate.rs) | Validate requested EXH/rows against that bundle's descriptors, not global shards |
| [`sheet_reader.rs`](../andromeda-adapter-ffxiv/src/sheet_reader.rs) | Retain bundle selection for every read/validation and any typed decoder |
| [`sheet_data_encode.rs`](../andromeda-adapter-ffxiv/src/sheet_data_encode.rs) | Resolve field descriptors and encode values using the same selected bundle |
| [`sheet_data_provider.rs`](../andromeda-adapter-ffxiv/src/sheet_data_provider.rs) | Publish truthful selected schema metadata and keep session/generation checks |
| [`andromeda-ffxiv-sheets/src/lib.rs`](../andromeda-ffxiv-sheets/src/lib.rs) | Any typed facade, including World.Name, must use matching versioned structs |

Use one immutable selection carried by the admitted reader/provider. Avoid
independent global lookups that can validate with one bundle and decode with
another. Include bundle identity in shared cache keys, or keep caches isolated
inside owners permanently bound to a bundle. Retain generation, marker and
resource-handle checks; never reopen an arbitrary path or silently fall back to
another installation/schema after a mismatch.

The resource parser may be reusable if the file format is unchanged; there is
no need to duplicate archive I/O just to select different structs/descriptors.
Unsupported sheets, column kinds, languages or row shapes must still fail closed.
World needs no independent schema identity. The legacy frozen World-resource
checks concern archive bytes/ranges, not an additional identity for its structs.

Bind the data provider to the existing host session using the optional no-event
attachment. Provider-side checks remain authoritative on cached reads; a new
bundle must not add a second generation/session authority. If marker observation,
resource identity or schema validation fails, close that data capability and
retain outstanding owners while independent native/common/UI services continue.
Use the [combined-session fixture](plans/phase2-capability-lifecycle-acceptance.md)
as the regression pattern for this separation.

## 6. Map reviewed executable profiles to bundles

After the new reader path works, assign the appropriate
`SheetSchemaCompatibility` to each reviewed `BuildProfile`:

```text
profile A: bundle S1, approved marker A
profile B: bundle S1, approved marker B
profile C: bundle S2, approved marker C
profile D: no sheet compatibility yet
```

Set the whole-input manifest identity and relevant data API version consistently
with the selected compiled bundle. Preserve A/B and their markers when adding C.
Do not replace the compiled bundle in `profiles/sheets.rs` and make all old
profiles point to S2. Extend the supported-bundle gate and downstream dispatch
together. Executable versions and approved data markers belong to individual
`profiles/builds/` records, not the shared sheet identity.

The data API major/minor describe the public table contract, not the FFXIV game
version or schema inventory. A different sheet bundle does not itself require a
new API major. If public encodings/table semantics change, review API versioning
separately. Sheet compatibility never grants executable or native binding trust.

## 7. Verify, promote and retain evidence

Choose tests for the change being promoted. Reviewed reuse of S1 needs mapping,
resource and regression evidence; an actual S2 additionally needs simultaneous
old/new implementation and changed-layout execution. Do not manufacture a second
family just to satisfy a test count. Require substantive positive and negative tests:

- Old and new bundles coexist; old requests still use old descriptors/structs.
- Two executable profiles share S1 with different matching markers; crossed
  markers reject.
- A third profile selects S2 and reads known rows using S2, including at least
  one sheet with a real S1/S2 layout difference. Add non-World coverage.
- Wrong-bundle validation/decoding, mixed type/descriptor inputs, unsupported
  bundle, missing compatibility and stale generation reject before returning data.
- Strings, packed booleans, arrays and subrows retain bounds/type checks.
- Returned metadata identifies the selected whole bundle and data revision;
  sessions, caches and retained archive handles cannot cross bundle/owner bounds.
- Reproduction, malformed-input/grammar and generated inventory checks pass.

Run the new version-specific tests as well as existing sheet coverage. From the
checkout root, using cached dependencies and the pinned Windows GNU toolchain:

```sh
export CARGO_NET_OFFLINE=true
TARGET=x86_64-pc-windows-gnu
cargo check --workspace --target "$TARGET" --offline --locked
cargo check -p andromeda-lib --features ffxiv --target "$TARGET" --offline --locked
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
  cargo test -p andromeda-adapter-ffxiv --lib --target "$TARGET" --offline --locked -- \
  --test-threads=1 --nocapture
python3 scripts/check_architecture.py
CARGO_NET_OFFLINE=true TMPDIR=/tmp/opencode bash scripts/check-core-isolation.sh
cargo fmt --all -- --check
git diff --check
```

The adapter command executes the non-ignored suite, including profile, admission,
schema, reader, encoding and provider tests. Installed data and ignored fixtures
need approved inputs and separate explicit execution;
a skipped or zero-test body is not a positive decoding result. Synthetic tests
prove only their controlled layouts, not compatibility with all installed data.

For the existing installed-provider fixtures, set `ANDROMEDA_FFXIV_SHEET_ROOT`
to an explicitly approved read-only game root containing `ffxivgame.ver` and
`sqpack/`, then run:

```sh
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
  cargo test -p andromeda-adapter-ffxiv --lib --target x86_64-pc-windows-gnu \
  --offline --locked sheet_data_provider::tests -- \
  --ignored --nocapture --test-threads=1
```

Those fixtures expect the existing reviewed marker and rows. They do not admit
a candidate merely because the environment variable points at its installation;
add separately reviewed candidate fixtures and explicit assertions for any new
bundle/resource contract. Change marker observations in fixture memory, not in
the installed game files.

Archive generator inputs and hashes, source/descriptor manifests, exact commands,
CWD/environment, exits, raw diagnostics, compiled output identities and observed
test results for each accepted gate. Independently review profile/bundle mapping
before promotion. This document adds no schema, executable authorization, game
deployment or launch permission by itself.

The promotion record should state: reused or new bundle; exact input/tool/output
identities; executable-to-bundle/marker mappings; implemented reader selection;
positive decoding and wrong-bundle rejection results; retained old-build behavior;
and any missing evidence. Leave `sheet_schema: None` for candidates whose data
compatibility has not been established.
