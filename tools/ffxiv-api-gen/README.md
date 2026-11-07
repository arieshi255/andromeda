# FFXIV API generator checks

For the end-to-end developer workflow, see
[adding a generated FFXIV native API version](../../docs/ffxiv-generated-api-versions.md).

Generated candidates can contain the full type universe even when only a few
callables are selected. Their one-shot verification disables incremental Rust
compilation (`CARGO_INCREMENTAL=0`) while retaining `cargo check --tests` and all
emitted layout assertions. The verifier explicitly selects Windows GNU and
uses cached dependencies offline. These settings are local to its subprocess;
they do not change workspace build profiles or authorize generated bindings.

For an external check from the repository root, reuse the populated target
directory and select the Windows target explicitly:

```sh
CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true \
  cargo check --manifest-path "$CANDIDATE/Cargo.toml" --tests \
  --target x86_64-pc-windows-gnu --offline --message-format=json
```

Use a supervised process-group deadline rather than repeated short outer-tool
timeouts. Keep raw output and require both exit status zero and Cargo's
`build-finished` success record. For diagnosis on the installed nightly compiler,
`RUSTFLAGS=-Ztime-passes` records compiler-phase timings; do not replace other
required Rust flags silently.

The maintained supervisor checks the composed candidate with all test-target
layout assertions, offline and locked, and a 600-second deadline:

```sh
python3 tools/ffxiv-api-validation/check_generated.py \
  --manifest "$CANDIDATE/Cargo.toml" --target-dir "$CACHED_TARGET" \
  --output "$NEW_CHECK_EVIDENCE" --timings
```

Use a fresh evidence directory and an existing matching Cargo lockfile/cache.
`--timings` appends the nightly timing flag while preserving existing Rust flags.
A timeout, zero exit without Cargo's success record, or source changes during
the check all fail the gate. Avoid concurrent large IR replays during compilation.

The unchanged selected-binding candidate passed the GNU check in 96.6 seconds
with incremental compilation disabled, including all five previously failing
closed `LinkList` layout assertions. This establishes compile-time checks only:
independent contract/provenance validation, linked/native execution, MSVC and
runtime-profile authorization remain separate gates.

## Recovered source capture

For recovered native declarations, use a **mutable copy** of FFXIVClientStructs
at the pinned upstream commit. Keep the repository's read-only clone intact.
The recovered declarations belong under `research/` in that copy. Select each
file explicitly by relative path and SHA-256 in a manifest:

```json
{
  "schemaVersion": 1,
  "discriminator": "andromeda.recovered-native-input.v1",
  "upstreamCommit": "cbc865fb8a24b434db4437daa565e024e4285f7b",
  "executableSha256": "<exact 64-hex executable digest>",
  "scope": "<bounded recovered declaration set>",
  "apiSources": [{ "path": "research/example/Type.cs", "sha256": "<source digest>" }]
}
```

```sh
dotnet "$GENERATOR" --clone "$MUTABLE_FCS" \
  --recovered-source-manifest "$INPUT" --output "$FRESH_CANDIDATE" --emit
```

The existing source generators and runtime must be unchanged at the pinned
commit. Shadow builds use absolute intermediate/output paths and can reuse
`NUGET_PACKAGES` and `DOTNET_CLI_HOME`. The selected declarations pass through
the ordinary C# capture, layout oracle and Rust emitter. Excluded upstream API
files remain inventory-only. Source bytes and tooling status are rechecked
after capture; the input manifest and its hash are archived beside the IR.

`recovered-bindings.json` and `rust/src/native/binding_metadata.rs` describe the
selected source's own binding set. `candidate_hooks.rs` derives typed arguments
and signed returns from those emitted wrappers. Static-data accessors do not
get callable hook aliases. Explicit-layout descriptors and `*Prefix` types are
readable source extents, not independently measured complete native objects.

This capture mode rejects replay/selection/C-table switches. It does not select
an adapter family or authorize an executable. `--skip-rust-check` defers the
Windows check; execute an independent native fixture before making ABI claims.
The rejection suite records actual CLI exits and raw diagnostics:

```sh
python3 tools/ffxiv-api-validation/check_recovered_input.py \
  --generator "$GENERATOR" --clone "$MUTABLE_FCS" --manifest "$INPUT" \
  --output "$NEW_REJECTION_EVIDENCE"
```

## Isolated legacy-layout repair

This path derives **layout data only**, without changing shipping files or
authorizing a profile. It requires the retained IR, original frozen Rust
metadata, and an explicit plan made by the independent Python reader.

1. Build this existing project using verified cached inputs. Execute
   `dotnet "$GENERATOR" --framework-layout-witnesses --output "$EVIDENCE/framework"`.
   This probes `Vector3`, `Vector4` and `Point` with the existing CLR
   size/stride/alignment/field-address oracle. Archive the witness hash and exact
   generator/runtime/assembly identities; these are CLR observations, not game
   memory or native-call evidence.
2. Use `tools/ffxiv-api-validation/legacy_layout_candidate.py plan` with explicit
   `--baseline`, `--ir`, `--witness`, `--generator`, `--witness-sha256` and
   `--output` arguments. No field values are copied from the compatibility
   mapping into expected facts.
3. Execute the cached generator with `--ir "$IR" --emit
   --emit-legacy-layout-candidate --output "$CANDIDATE" --legacy-metadata
   "$BASELINE" --legacy-layout-plan "$PLAN" --legacy-framework-witness
   "$WITNESS"`. The output must be isolated and its `metadata/` destination new.
4. Run the Python tool's `validate` action with the same evidence arguments plus
   `--candidate` and `--plan`. Run `test_legacy_layout_candidate.py` with those
   inputs as the mutation gate. Validation consumes the actual Rust values and
   requires canonical ordered field correspondence, unchanged schemas/owner
   dimensions, and byte-identical non-layout Rust files.

The candidate discriminator is `andromeda.legacy-layout-candidate.v1`, always
with `authorized: false`. Binding IDs, signatures, ABI/hash declarations, routes
and registry/profile files must remain unchanged. Corrected metadata may be
compiled as a data module in the existing generated candidate crate; it must
not be selected by a runtime adapter. Native C/Rust execution, receiver lifetime
and thread/affinity proof, MSVC and profile promotion remain separate gates.

## Selected lifecycle supplement

`scripts/ffxiv-api-coverage/lifecycle-selection.v1.json` uses the existing isolated
candidate path with purpose `lifecycle-events-v1`. This purpose accepts exactly
AgentInterface.OnGameEvent and AtkEventListener.ReceiveEvent; the original
three-ID event selection is unchanged. No frozen metadata/catalog rewrite occurs.

Reuse verified retained `--ir`, cached MSBuild inputs and absolute scratch paths.
Pass `--emit --emit-candidate-metadata`, `--output`, `--candidate-coverage`,
`--candidate-selection`, `--candidate-baseline-routing`,
`--candidate-baseline-semantic` and `--candidate-baseline-metadata`. The independent
`tools/ffxiv-api-validation/validate_candidate_metadata.py` consumes that output
with explicit `--ir`, `--coverage`, `--selection`, `--baseline-routing`,
`--baseline-semantic`, `--baseline-metadata` and read-only `--clone` inputs.
Emission/semantic equality is not compilation, native execution or authorization.

Accepted exact inputs/commands and repeat/mutation diagnostics are retained under
`/tmp/opencode/andromeda-addon-lifecycle/{metadata-gate,metadata-regressions}/`.
Maintained `native::lifecycle_bindings` metadata was compared semantically with
the emitted records; its selected genuine wrapper bodies match the retained
emitter output except metadata namespace, formatting and comments. The existing
API/adapter Windows target compiles those methods and raw typed hooks, and the
ignored `actual_selected_wrappers_and_enum_hook_types_call_c_originals` test
executes the independent `lifecycle_binding_fixture.c` DLL. Its body marker is
required by `scripts/check-ffxiv-event-delivery.py`; zero-test runs cannot pass.
See `docs/design/addon-lifecycle.md` for execution/profile/discovery boundaries.

The separate `addon-initialization-v1` purpose accepts only the source-derived
AtkUnitBase.StaticVirtualTablePointer data entry selected in
`scripts/ffxiv-api-coverage/addon-initialization-selection.v1.json`. It derives
the data signature/follow from the source VirtualTable attribute and uses the
retained measured table geometry; unsupported helper-body coverage is not changed
to callable. The existing Initialize binding supplies ABI/slot41. No source-slot
bypass, new callable or frozen-catalog rewrite. Exact emission/validation commands
and genuine C table→Initialize→Setup execution are under
`/tmp/opencode/andromeda-addon-initialize/`. The same candidate CLI and independent
validator consume explicit IR/coverage/baseline/selection inputs; no clone build.

## Bounded source-member coverage increment

The current source-only increment is deliberately narrow and non-promotional:
the normal emitter adds only exact, provenance-checked primitive constants as
associated Rust `const` items (not storage or liveness), plus the one exact
copied-byte `bool` field getter `IsPrefixTitle`. The getter uses verified offset
588, returns `None` for a short slice, and maps every nonzero byte to `true`.
Enum constants, generated constants, static nonconstant fields, layouts,
callables and frozen promoted foundation data are unchanged. Three generic source
constants remain withheld; the other 1,257 generated constant rows remain
unchanged.

The retained baseline/current replay comparison under
`/tmp/opencode/andromeda-generator-coverage-20261105/{baseline-full,current-full}`
and `coverage-delta.json` records exactly **43** associated source primitive
constants plus **1** copied-field getter, or **44** source-member gains. Source
required coverage is `26,509/34,712 = 76.3684%` (76.37%) before and
`26,553/34,712 = 76.4952%` (76.50%) after. Type coverage remains
`3,142/3,334 = 94.2412%`; callable coverage remains
`3,374/3,493 = 96.5932%`. These are separate partitions, not one universal
coverage percentage and not an authorization or native-execution claim.

For a reproducible cached generator check, use absolute paths and the existing
no-restore inputs:

```sh
ROOT=/home/mimi/Documents/Projects/andromeda
IR=$ROOT/target/plugin-lifecycle/phase3-generator/baseline/ir.v2.json
CLONE=$ROOT/.slim/clonedeps/repos/aers__FFXIVClientStructs
GENERATOR=$ROOT/target/discordbridge-generator/tool-bin/Debug/net10.0/ffxiv-api-gen.dll
BASELINE_GENERATOR=/tmp/opencode/andromeda-generator-coverage-20261105/baseline-generator/ffxiv-api-gen.dll
EVIDENCE=/tmp/opencode/andromeda-generator-coverage-20261105/constants

DOTNET_CLI_HOME=$ROOT/target/discordbridge-generator/cli-home \
NUGET_PACKAGES=$ROOT/target/discordbridge-generator/nuget \
  dotnet build "$ROOT/tools/ffxiv-api-gen/ffxiv-api-gen.csproj" --no-restore -c Debug \
  -p:BaseOutputPath=$ROOT/target/discordbridge-generator/tool-bin/ \
  -p:BaseIntermediateOutputPath=$ROOT/target/discordbridge-generator/tool-obj/

DOTNET_CLI_HOME=$ROOT/target/discordbridge-generator/cli-home \
NUGET_PACKAGES=$ROOT/target/discordbridge-generator/nuget \
  dotnet "$GENERATOR" --self-test
```

Independent source checks use the same named absolute inputs and fresh, isolated
evidence directories:

```sh
python3 "$ROOT/tools/ffxiv-api-validation/verify_source_constants.py" \
  --ir "$IR" --clone "$CLONE" --generator "$GENERATOR" \
  --baseline-generator "$BASELINE_GENERATOR" --output "$EVIDENCE/constants"
python3 "$ROOT/tools/ffxiv-api-validation/verify_source_aliases.py" \
  --ir "$IR" --clone "$CLONE" --generator "$GENERATOR" \
  --baseline-generator "$BASELINE_GENERATOR" --output "$EVIDENCE/alias"
```

The ordinary uncomposed full `--emit` output contains all callables but no
`binding_metadata`; its Cargo check failed on those missing metadata references.
The initial composed selected chat candidate emitted successfully, but its
Windows GNU `cargo check --tests` reached the 300-second process-group deadline
without a `build-finished` success record. That attempt did not pass; the in-line
diagnosis below records its subsequent successful check. The isolated getter compiled for Windows GNU and executed
under Wine; an inverted generated body failed the same positive assertions.
No full native, profile, MSVC, or 100%-coverage claim follows from this increment.

Accepted independent evidence is recorded in
`/tmp/opencode/andromeda-generator-coverage-20261105/independent-constants8/summary.json`:
43 constants emitted and 3 generic constants withheld; 40 direct source literals
were checked, while 6 complex C# expressions received source-provenance and
IR-value parity only (not independent evaluation). Genuine generated declarations
compiled for Windows GNU; int/float/byte/ushort samples executed under Wine
(`SOURCE_CONSTANTS_EXECUTED count=4`), and an altered constant failed with exit 101. Alias evidence in
`/tmp/opencode/andromeda-generator-coverage-20261105/parent-alias/summary.json`
records exact source-name/FieldOffset checks, five independent-validator rejections, and a
compiled inverted-bool failure. Cached generator build/self-test and the
architecture guard passed. Python reported 55 tests: 49 passed, 3 skipped, and
3 existing failures (two missing retained-helper-evidence cases and one stale
wire-baseline case; no fix applied). Semantic helpers, generic/layout closure,
and 119 callable rejections remain priorities.

## In-line timeout diagnosis and bitmask getters

The previously timed-out composed candidate passed unchanged in 236.2 seconds
with compiler-phase timings enabled. Samples observed about 4.7 GiB of compiler
swap; type checking took 49.9 seconds, MIR borrow checking 88.1 seconds, and final
checks 43.0 seconds. The old 300-second deadline had insufficient headroom for
this workload's observed variability; it was not evidence of a compiler deadlock.
The maintained supervisor above retains the complete declaration universe and
uses a 600-second process-group budget. Evidence is under
`/tmp/opencode/andromeda-generator-coverage-inline/diagnostic-*` and `resources.jsonl`.

`SourceBitmaskEmitter` additionally handles six source-derived copied-byte getters:
`GraphicsConfig.ResetTemporalHistory`, `DrawObject.IsVisible`, and the four
`SocialListMemberNumberArray` language predicates. It accepts only byte/ulong
field reads, proven primitive promotions, constant masks/right shifts and
equality comparisons; calls, narrowing conversions and malformed graphs remain
rejected. Source/body hashes, exact field declarations and offsets are checked
independently by `tools/ffxiv-api-validation/verify_bitmask_predicates.py` using
explicit `--ir`, `--clone`, `--generator` and fresh `--output` arguments.
All six genuine generated bodies passed Windows GNU compilation and Wine tests
over all 256 byte values plus high-bit ulong cases and short buffers. Six
malformed-input variants were rejected by the production emitter. An inverted
generated comparison compiled successfully and failed the same positive tests.
The full normal replay changed exactly these six source-member rows:
`26,553 → 26,559 / 34,712` (76.5124%). Type rows, callable rows, generated
scaffolding, selected binding metadata and support composition were unchanged.
Detailed evidence: `coverage-delta.json`, `final-invariants.json`,
`composition-invariants.json` and `bitmask-mutation-proof/summary.json` under the
in-line evidence directory above. These copied-byte helpers do not invoke native
functions or authorize a runtime profile.

The final composed candidate, including these six additions, passed the maintained
Windows GNU supervisor in **229.4 seconds**: exit zero, exactly one successful
Cargo `build-finished` record, unchanged generated-source hashes and no compiler
errors. All test-target layout assertions remained enabled. See
`/tmp/opencode/andromeda-generator-coverage-inline/final-gnu-check/{invocation,result}.json`
and its raw Cargo output. This supersedes the earlier timeout, while remaining
compile-time evidence for the full candidate; Wine execution covers the bounded
copied-byte fixtures described above.

## Copied-byte integer getters

`SourceIntegerGetterEmitter` lowers primitive integer field reads, comparisons,
lazy conditionals, unchecked integer conversions, wrapping arithmetic, bitwise
AND/OR and bounded literal right shifts. It requires source/body correspondence,
verified in-bounds field offsets and a fully consumed expression graph. Checked
operations, floating-point/enum values, calls and pointer traversal are rejected.
Existing alias and bitmask lowerings retain precedence.

The source-bound fixture is reproducible with existing cached inputs:

```sh
python3 tools/ffxiv-api-validation/verify_integer_getters.py \
  --ir "$IR" --clone "$READ_ONLY_CLONE" --generator "$GENERATOR" \
  --output "$FRESH_INTEGER_EVIDENCE"
```

Allow at least 300 seconds for the complete fixture workflow. The retained
`/tmp/opencode/andromeda-integer-getters/proof-final/summary.json` records 15
generated Windows GNU tests executed through Wine: Black Mage stacks, Eukrasia,
expanded cross-hotbar selection, field-marker/return/company/marketboard/hotbar
predicates, history indexing, three tint channels and link background color.
Independent expectations are bound to exact source expressions and field
declarations. Cases cover every signed/unsigned byte, every packed tint-channel
value, integer boundary combinations, lazy branch reads and empty buffers.
A corrupted generated history calculation compiled but failed execution;
six malformed production-input variants were rejected (checked arithmetic,
missing wrapping intent, cyclic/unreachable nodes, unverified offset and body
hash mismatch). These fixtures establish copied-byte calculation behavior.

Full replay increased source-member emission from **26,559 to 26,574 / 34,712
(76.5557%)**. Exactly the 15 executed getters changed coverage status; source-type
and callable rows and generated scaffolding stayed identical. Generated Rust
changed only by inserting these methods into ten files. Selected binding metadata
and support composition were byte-identical. Evidence is retained under
`/tmp/opencode/andromeda-integer-getters/` in `coverage-delta.json`,
`output-invariants.json`, `composition-and-fixture-hashes.json` and
`replay-evidence.json`.

The composed full candidate passed Windows GNU `cargo check --tests` in **109.9
seconds**, with all layout assertions enabled, exit zero, a successful Cargo
completion record and unchanged generated-source hashes. Raw diagnostics and
invocation/result records are in `final-gnu-check/` beneath that evidence root.
This is full-candidate compilation evidence; execution evidence remains the
15 genuine copied-byte fixtures above.

## Copied-byte binary32 getters

`SourceFloatGetterEmitter` handles source-derived `float` calculations over copied
`float`/`uint` fields, integer-to-float conversions and binary32 addition,
multiplication and division. It preserves the typed expression tree and rejects
checked operations, calls, malformed graphs and unverified/out-of-bounds fields.
It emits ordinary `f32` operations without reassociation or fused multiply-add.
NaN classification is supported; NaN payload identity is not promised.

The source-bound verification command is:

```sh
python3 tools/ffxiv-api-validation/verify_float_getters.py \
  --ir "$IR" --clone "$READ_ONLY_CLONE" --generator "$GENERATOR" \
  --output "$FRESH_FLOAT_EVIDENCE"
```

The fixture covers `AddonExp.CurrentExpPercent` and the four `SqrMagnitude`
getters on `Vector2`, `Vector3`, `Vector4` and `Quaternion`. Source expressions,
body hashes and field declarations are checked independently against the pinned
clone. Python binary32-rounded expectations include integer rounding boundaries,
zero divisors, signed zeros, subnormals, overflow, infinities, NaNs and seeded
random bit patterns. Generated Windows tests check finite/infinite result bits
and NaN classification at Rust optimization levels 0 and 3. A corrupted generated
division and seven malformed-IR variants serve as negative controls.

The five binary32 getters passed both Wine runs and the negative controls. Full
source-member coverage increased to **26,579 / 34,712 (76.5701%)**, with exactly
five changed rows. The composed Windows GNU test-target check passed in **109.7
seconds**. Evidence is under `/tmp/opencode/andromeda-float-getters/`.

## Implicit value-type constructor byte images

Use `--verify-default-constructors "$READ_ONLY_CLONE"` with an IR replay to enable
source-verified default initialization. This performs read-only Roslyn semantic
inspection of hash-matched source declarations; it does not emit an assembly or
run the cloned project's build. The proof is recomputed per invocation and is
not deserialized from IR. The same flag is needed for composed candidate emission.

Only source structs with an implicit parameterless constructor, an emitted owner
and positive layout-size evidence receive `default_initialize_<id>_bytes`.
Explicit parameterless constructors and instance field/property initializers are
excluded. Static fields and constants do not constitute instance initialization.
The helper clears the exact storage prefix, preserves trailing bytes, and returns
`None` without mutation when the destination is too short. It initializes a
copied byte image; it does not create a live native object or install a vtable.

`tools/ffxiv-api-validation/verify_default_initializers.py` takes `--ir`, `--clone`,
`--generator` and a fresh `--output`. For `--ir`, use the retained genuine four-owner
slice at `/tmp/opencode/andromeda-default-init/slice.json` (quaternion/vector
constructors, storage fields and layout dependencies). This fixture tests
zero initialization, trailing-byte preservation and atomic short-buffer rejection
through Windows GNU and Wine. Corrupted generated bodies and missing/forged proof,
body, source-line and layout-size mutations are negative controls. Generator
self-tests separately cover explicit constructors, instance initializers, constants
and classes in the semantic verifier.

The source-verified replay adds **2,728 implicit constructor byte initializers**,
raising source-member emission to **29,307 / 34,712 (84.4290%)**. The denominator
is unchanged: these constructor rows already existed in the retained IR. All
changed coverage rows correspond to newly generated initializer methods; type
rows, callable rows and generated scaffolding remain unchanged. This metric
includes copied-byte helpers and implicit initialization, not just native calls.

Evidence is under `/tmp/opencode/andromeda-default-init-final/`:
`workflow.json` archives the build, generator hashes, input hashes and commands;
`proof/summary.json` records four genuine Windows/Wine fixtures and five rejected
input mutations; `coverage-delta.json` records every newly emitted constructor.
The semantic-verifier self-tests reject explicit constructor bodies and instance
initializers and accept constant-only declarations. Source verification is opt-in
and must be included when reproducing the 84.4290% candidate.

The final composed Windows GNU `cargo check --tests` passed in **71.7 seconds**,
with a non-fresh test artifact, all layout assertions enabled, a successful Cargo
completion record and unchanged generated-source hashes. See `completion.json`,
`output-hashes.json` and `final-gnu-check/` beneath the same evidence root. Selected
binding metadata and support composition remain byte-identical. Execution covers
the four representative genuine initializer fixtures; the full universe is
compile-checked. No generated-output promotion is part of this increment.

## Progress toward 90% source-member emission

The unchanged denominator requires **31,241 / 34,712** emitted source members to
reach 90%. Two subsequent increments have passed the full Windows GNU check:

* Enum default initialization adds **435** constructors, reaching **29,742**.
  The verifier checks the source enum declaration and its exact integral
  underlying type. Zero is a valid C# enum value even when no enumerator names
  it; Rust receives a zeroed copied storage image, not a Rust enum discriminant.
  All eight integral underlying types have semantic-verifier regression checks;
  four genuine enum widths execute through Wine. The composed check passed in
  **162.5 seconds**. Evidence: `/tmp/opencode/andromeda-to90/enum-pass/`.
* Packed-bit properties add **136** source property/accessor rows, reaching
  **29,878 / 34,712 (86.0740%)**. `SourceBitfieldAccessorEmitter` lowers the pinned
  `BitFieldAttribute`/`BitOps` mask semantics into checked copied-byte reads and
  writes. Setters preserve unrelated bits and reject short buffers without
  mutation. A property row requires both declared accessors; each accessor also
  has its own emitted operation. The genuine `PackedDepthStencilDesc` fixture
  executes 27 source rows, rejects four malformed-input families and detects
  corrupted generated writes. The composed Windows GNU check passed in **83.3
  seconds**. Evidence: `/tmp/opencode/andromeda-to90/bitfield-full/`.

Both increments retain type/callable coverage and generated scaffolding. They
are candidate-generation results; 90% has not yet been reached.

The source-view dependency correction adds another **480 source members**,
reaching **30,358 / 34,712 (87.4568%)**; **883** more are needed for 90%.
Source views now require nested-type readiness only where a typed projection
actually references that nested Rust type or its transport. Unused dependencies
from helper return types and bounded raw accessors no longer block the view.
Native by-value representations retain their existing dependency checks.

The replay adds 402 source field/helper/initializer rows and 78 callable rows.
Another 23 source fields remain rejected with the more precise
`source-field-raw-byte-pending` reason. Types reach 3,160 emitted; 129 remain
rejected and 45 have other classifications. No previously emitted member was
lost. The `SGDoorActionController` fixture demonstrates the rejected-to-emitted
transition, executes primitive and array reads through Windows/Wine, rejects a
short view and malformed offset, and detects a corrupted generated field offset.

The full **selected chat candidate** passed Windows GNU `cargo check --tests`
in **87.9 seconds** with unchanged source hashes and a non-fresh test artifact.
This compiles the declaration universe and selected chat wrapper; it is not
execution or ABI proof for the 78 newly emitted unselected callable wrappers.
Evidence: `/tmp/opencode/andromeda-to90/view-runtime-final/summary.json` and
`view-full/{coverage-delta,completion,output-hashes}.json` under the same root.
Selected binding metadata and support composition remain byte-identical.

A temporary-filesystem capacity failure interrupted the first composed replay.
Generated duplicate IR copies were losslessly gzip-archived and hash-verified;
`/tmp/opencode/andromeda-to90/ir-archive-manifest.json` maps original paths to
archives. The failed partial selection was similarly archived before retrying.
Input IR, raw diagnostics, generated Rust and accepted compile evidence were
preserved. The retry passed. Remaining work includes broader semantic-helper
translation, property composition and generic/container layout closure; the
unsupported rows are not counted as implemented.

Computed packed-bit scalar helpers subsequently add **30 source accessors**,
reaching **30,388 / 34,712 (87.5432%)**. The genuine packed depth/stencil and
blend-state fixture exercises all byte inputs, preservation of unrelated bits,
short-buffer rejection, six malformed semantic-input families, and a corrupted
subtraction mutation. The composed Windows GNU check passed in **126.9 seconds**.
Evidence is under `target/ffxiv-api-coverage-to90/scalar/` (`proof/summary.json`,
`coverage-delta.json`, `workflow.json`, and `final-gnu-check/result.json`).

The subsequent property-projection candidate forwards only when every declared
accessor has a supported copied-byte implementation. Its replay adds 41 property
rows, reaching **30,429 / 34,712**, with 812 remaining to reach 90%. The 60-case
computed-property/accessor Wine fixture and negative controls pass; full composed
selected-chat Windows GNU compilation passed in **95.3 seconds**, with Cargo's
successful completion record and unchanged generated-source hashes. Evidence is under
`target/ffxiv-api-coverage-to90/properties-v2/`. The preceding `properties/`
attempt preserves the self-test failure from the outdated assertion that a
read-only companion property must remain rejected.

## Scalar helpers and generated-bitfield consumers

The next isolated candidate adds **23 source members**, replaying to
**30,452 / 34,712 (87.7276%)**; **789** more are needed for 90%. These are seven
ordinary scalar methods, eight getters and eight complete property projections.
The full composed selected-chat Windows GNU check passed in **136.0 seconds**,
with Cargo's successful completion record, unchanged source hashes and a
non-fresh test artifact. The source-bound Windows/Wine fixtures and replay delta
checks also passed.

`SourceIntegerGetterEmitter` now also admits pure scalar methods with at most
one by-value primitive argument, boolean/integer constant getters, boolean NOT,
and 32/64-bit left shifts with C# shift-count masking. Static helpers cannot read
receiver storage. `SourceGeneratedBitfieldReader` consumes only an exact
generated getter identity backed by a unique source `BitField` declaration and
verified unsigned storage. It reads the copied backing bytes directly; it does
not emit or count the unsupported generated helper body. Arbitrary getter calls,
pointer traversal, native calls and unverified layouts remain rejected.

The main fixture executes 22 source rows: alliance-size, workshop and Tofu-angle
properties; minion, instance, hunt and marker predicates; sampler flags; UTF-8
capability constants; and the nameplate count. It exhausts all 65,536 packed
housing values, byte flag values and angle magnitudes, checks negative/oversized
shift counts, short buffers, constant results on empty buffers, and input
immutability. Separate corrupted shifts and packed masks compile but fail their
tests; twelve malformed metadata/semantic variants are rejected. A supplemental
genuine Quadtree fixture executes `NumNodesAtLevel` over negative, oversized and
boundary inputs and detects a corrupted multiplication.

```sh
python3 tools/ffxiv-api-validation/verify_scalar_helpers.py \
  --ir "$IR" --clone "$READ_ONLY_CLONE" --generator "$GENERATOR" \
  --output "$FRESH_SCALAR_EVIDENCE"
```

Evidence is under `target/ffxiv-api-coverage-to90/scalar-helpers-final/`:
`proof/summary.json`, `levels-proof/summary.json`, `coverage-delta.json`,
`workflow.json`, `inputs-environment.json`, and the supplemental
`verify-levels.py` reproduction script. The delta contains exactly those 23
executed source rows; source types and generated scaffolding remain identical.
`completion.json` and `output-hashes.json` close the compile and composition
checks; selected binding metadata and support remain byte-identical. Matching
generator and maintained fixture sources are archived in `source-snapshot/`.
This establishes copied-byte scalar behavior, not live-game execution,
executable authorization or native-call ABI proof. No shipping generated output
or runtime authorization is promoted.

## Source-verified copied-value math

The next candidate adds **121 source members**, reaching
**30,573 / 34,712 (88.0762%)**; **668** remain to reach 90%. The denominator,
type coverage, generated scaffolding and native-callable rows are unchanged.
These implementations cover vector/quaternion constructors and operators,
component equality, dot/cross products, interpolation, projections, transforms,
normalization, selected matrix helpers and read-only property projections.

`SourceValueMath` is an opt-in, bounded Roslyn operation consumer for six pinned
math value types. It reads source without modifying or building the clone. File
and body hashes, declaration identities, parameter shapes, source field offsets
and declared extents must agree with the retained IR. The source inspection is
separate from `nativeHelperBodies`: unsupported retained captures are not
relabelled as supported. The new path binds the genuine source operations and
emits an independently inspectable `value-math.json` plan/refusal report.

The finite language supports float components, value construction, constructor
chains, pure helper/operator composition, immutable expression evaluation,
sequenced local assignments, pure conditionals, and reviewed float equality,
square-root and min/max semantics. Reordered named arguments, expression-local
side effects, recursive/deep graphs, loops, by-reference parameters, native calls
and pointer traversal are rejected. Dedicated self-tests execute the purity and
stale-plan rejection paths. No native object or vtable is constructed.

Record arguments are complete borrowed byte images. Results are primitive
scalars or owned byte arrays with explicitly written float components. Padding
is initialized for transport but is **not** asserted to reproduce C# padding or
establish native ABI compatibility. Component comparisons require exact bits for
non-NaN values, including signed zero; NaN payload identity is unspecified.

Reproduce with the cached wrapper assembly and existing toolchain:

```sh
VALUE_MATH_REFERENCE=$ROOT/target/plugin-lifecycle/phase3-generator/baseline/shadow/bin/Api/Api.dll
python3 tools/ffxiv-api-validation/verify_value_math.py \
  --ir "$IR" --clone "$READ_ONLY_CLONE" --generator "$GENERATOR" \
  --reference "$VALUE_MATH_REFERENCE" --output "$FRESH_VALUE_EVIDENCE"

# Add these to both full and composed selected-chat emission commands:
# --verify-value-math "$READ_ONLY_CLONE" --value-math-reference "$VALUE_MATH_REFERENCE"
# Retain --verify-default-constructors "$READ_ONLY_CLONE" for earlier coverage.
```

The differential fixture actually executes the cached FFXIVClientStructs math
implementations through a small C# reflection oracle, then executes all 121 Rust
helpers through Windows GNU/Wine: **4,840 cases**, including finite values, NaNs,
infinities, subnormals, signed zero, short buffers and input immutability. It
detects corrupted generated multiplication and rejects seven malformed metadata
families. Compiler/runtime/reference hashes and commands are archived; no NuGet
fetch or clone build is needed. The source reader uses metadata from the
already-running generator runtime rather than attempting to restore the
historical reference-pack path recorded in the immutable IR.

Evidence is under `target/ffxiv-api-coverage-to90/value-math/`. `v5/proof/` holds
the differential execution evidence; `v5/final-gnu-check/` records the full
selected-chat Windows GNU check passing in **163.0 seconds**, with layout
assertions enabled, unchanged generated sources and Cargo's successful
completion record. The final guard-tightened generator is in `v6/`: its self-tests
pass and its full/selected Rust files and lockfiles are byte-identical to the
executed and compiled candidate, with identical resolved Cargo dependencies.
`v6/{completion,output-equivalence,fixture-output-equivalence}.json` records why
the compile/execution evidence remains applicable; `v6/source-snapshot/` archives
the final generator and maintained oracle/fixture sources. The pinned clone
remains clean at its original commit. This remains copied-value behavior and compilation
evidence, not live-game execution or executable/profile authorization.

### Structured records, `with`, and bounded clamp

The subsequent candidate adds **30 source members**, reaching
**30,603 / 34,712 (88.1626%)** with **638** remaining to reach 90%. Its differential
fixture and full replay pass. The full composed selected-chat Windows GNU check
passed in **249.1 seconds**, with layout assertions enabled, unchanged source
hashes, a non-fresh test artifact and Cargo's successful completion record.

The same optional source-value path now handles nested, non-overlapping record
components with verified child extents. This admits bounding-box/sphere and ray
calculations without reading pointers. Struct `with` expressions make a deep
component copy before applying updates. `Math.Clamp` is admitted only for float
overloads with statically known, ordered, non-NaN bounds, so eager intermediate
evaluation cannot introduce a source exception from an untaken branch.

Five `System.Numerics` types have separately labelled framework **component
images**, based on the running runtime's checked field offsets and sizes. Only
exact, float-component constructors and source-declared conversions are admitted;
framework operators or arbitrary framework methods are not enabled. These images
do not promote framework declarations, change type coverage, or prove native ABI.

The extended oracle handles nested/private components and framework values. It
executes 151 source helpers across **6,342 cases**, including both orders of mixed
signed zeros. New self-tests check `with` copy isolation and reject dynamic or
invalid clamp bounds. Four additional negative-input families exercise parent
offset/type/extent failures and missing child witnesses. The 30-member candidate
is preserved under `target/ffxiv-api-coverage-to90/value-records/`; accepted evidence
is under `v2/` in `proof/summary.json`, `coverage-delta.json`, `completion.json`,
`output-hashes.json`, and `final-gnu-check/`. Final generator/oracle sources are
archived in `source-snapshot/`. Type coverage, generated scaffolding and selected
metadata/support composition are unchanged. The pinned source clone is unchanged.
