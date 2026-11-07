# Adding game and version support

This guide is for Andromeda runtime/adapter developers. A plugin's `games`
manifest entry declares requirements; it does **not** add an adapter, authorize
an executable, or make incompatible native layouts safe. Plugin package versions
and dependencies are described in [plugin repositories](plugin-repositories.md).

## Choose the workflow

| Change | Start here |
| --- | --- |
| Another executable version of an existing game | [Add a version](#add-a-version-of-an-existing-game); decide native and data compatibility separately |
| New FFXIV sheet definitions | [Sheet bundles](ffxiv-sheet-versions.md); preserve existing bundles and implement selection before admission |
| Changed FFXIV native types, layouts or wrappers | [Native API families](ffxiv-generated-api-versions.md) |
| A different game | [Add a new game](#add-a-new-game); use one optional factory per stable game ID |

The catalog contains the reviewed 2026 build and recovered 2016.07.05 build,
with two separate compiled native families and two independently selected sheet
schemas. [FFXIV 3.3: worked multi-version example](ffxiv-33-support.md) follows
the second family from recovered C# declarations through typed consumers and
controlled execution. Its live integration status is recorded separately.

The completed [architecture review](verification/phase6-admission-review.md)
establishes controlled implementation evidence, not permission to register a new
build. It also records a missing historical sheet-generator input: retained
output hashes and installed-data tests passed, but fresh sheet regeneration was
unavailable. Restore verified inputs before relying on that workflow for a candidate.

FFXIV's `profiles/families.rs` makes those choices explicit. `ProfileArtifacts`
names the native API/layout family and binding manifest/profile identity;
sheet compatibility names its own schema family separately from the installation
revision. `select_families` returns an immutable `SelectedFamilies` only after
exact fingerprint selection and version consistency checks. The registry passes
that same tuple to runtime authorization; production catalog membership remains
required. Runtime preparation uses its executable-owned route table, while
generated descriptors, argument validation, dispatch, and registry projections
select a complete `NativeImplementation`. A new compiled family requires a new
explicit implementation variant and consumer arms, preserving existing ones.

## Keep three compatibility decisions separate

| Decision | Evidence | Owner |
| --- | --- | --- |
| Which executable is this? | Game ID, module/basename, architecture, exact executable SHA-256; adapter-specific version consistency checks | Game adapter's reviewed build catalog |
| Which native bindings/layouts can run? | Source provenance, generated ABI/layout contracts, selected binding profile and retained module/session | Adapter plus game API/native implementation |
| Which sheet/data structs can read this installation? | Explicit profile-to-schema compatibility, generated schema identity, observed data revision and actual resource layout checks | Adapter's data provider |

These mappings are not necessarily one-to-one. For example:

```text
game version A ── native profile A ── sheet schema S1
game version B ── native profile B ── sheet schema S1  (explicitly reviewed reuse)
game version C ── native profile C ── sheet schema S2  (different sheet structs)
game version D ── native profile D ── no admitted sheet schema
```

Different executable versions can share sheet structs. They must not share
them merely because their version strings look similar, signatures still match,
or one row parsed successfully. Conversely, a new executable digest does not
automatically require regenerating otherwise identical sheet structs. Record
compatibility explicitly for each build. A version can have admitted native
services while its data/sheet surface remains unavailable.

## Add a new game

### 1. Choose the identity and crate boundary

Choose a stable lowercase ID such as `game.example`. Keep that ID across game
updates; versions belong in the game's build catalog, not separate factories.
`GameId` accepts dot-separated segments starting with lowercase ASCII letters,
then lowercase letters, digits, `_` or `-`.

Create an adapter crate such as `andromeda-adapter-example` and add it to the
workspace. It depends on generic contracts in
[`andromeda-common/src/adapters`](../andromeda-common/src/adapters/mod.rs) and,
if needed, [`andromeda-native`](../andromeda-native/src/lib.rs). Put game layouts,
generated bindings and data readers in game-owned crates/modules. Do not add
game imports, offsets, executable names or policies to generic UI, services,
plugin loader or native contracts.

The architecture guard recognizes concrete game package prefixes; when adding
a differently named game API/data crate, extend its classification and tests
rather than allowing it to leak into the default generic dependency graph.
Every maintained source file must remain below 2,000 physical lines.

### 2. Implement the factory and exact build selection

Implement these Rust-only contracts (they do not cross a plugin DLL ABI):

- `AdapterFactory::id()` returns the stable game ID.
- `prepare(observation, services)` returns `Unsupported` for another game,
  `Candidate` for a recognizable but unsupported build, `Failed` for a failed
  preparation, or `Verified(Arc<dyn ActiveAdapter>)` only after verification.
- `ActiveAdapter::identity()` reports the selected game/version/fingerprint.
- `matches_requirement()` implements that game's opaque version/fingerprint
  matching policy. A game version need not be a semantic version.
- `interfaces()` returns retained, independently versioned `InterfacePublication`
  providers. `install_hooks()` and `event_drain()` are optional game-owned hooks.
- `optional_attachment()` supplies an `OptionalSessionAttachment` for optional
  capabilities without event delivery; it does not grant a render/game thread or
  add another session authority.
- `deactivate()` revokes new **and cached** callback availability without dropping
  still-reachable native code, hook owners or userdata.

Treat `ProcessObservation` as a hint, not authorization. Obtain the actual
retained process module through `AdapterServices.memory`, verify its identity,
and select exactly one immutable reviewed profile. Generic identity types live
in [`andromeda-native/src/identity.rs`](../andromeda-native/src/identity.rs):
`GenericBuildFingerprint`, `TargetIdentity`, and `GenericBuildProfile`. Unknown
or ambiguous builds must not fall back to the latest profile, a matching version
string, an executable basename, or a zero/wildcard digest.

The host allows one verified active game adapter. Duplicate factory IDs and
multiple verified adapters are rejected, not resolved by registration order.
Build versions therefore belong under one game factory.

### 3. Publish safe game services

Keep native access behind adapter-owned providers. Validate the session, current
admission, module lifetime/generation, receiver, thread/affinity requirements and
typed ABI/layout on each cached call. Resolve signatures within the selected
profile; never use a process-global address cache shared between versions.

Use game-specific namespaces such as `game.example.native`, with table layouts
and namespace major/minor versions in the appropriate API surface. Retain table
backing storage for all outstanding callbacks. Use `AdapterServices.sessions`
and `ui` rather than private payload state. Inter-plugin dependencies do not grant
game interfaces or native execution permission.

If the game has external data, independently bind it to the selected executable,
installation/resource handles, observed revision, and supported compiled schema.
Do not accept a caller-supplied path or schema label as proof. Missing/incompatible
data must not silently fall back to another installation or the newest structs.

### Capability lifecycle and failure scope

Use the existing host session coordinator rather than inventing a parallel one:

- The registry retains the provider, adapter owner and immutable build identity.
  Withdrawing a namespace prevents discovery; the provider must also reject
  callbacks through previously cached tables and contexts.
- Use `EventDrainGroup` for the adapter's event services. Use the optional
  attachment for a no-event data capability, outside mandatory event activation.
  Bind, activate, close and poll through the host's existing lifecycle hooks.
- A route-local failure closes that capability and its dependants. Independent
  native, data, common and UI services remain available. Shared identity or
  admission failures may quarantine the entire adapter.
- Close all service admissions before polling quiescence. Polling must not wait
  on an admitted callback. Hold admission through the final plugin-memory output
  write; Stop occurs only after all relevant operations drain.
- Retain callback-reachable providers, code, trampolines and module leases on
  uncertain native failure. Closing admission is not proof that unloading is safe.

Present/render callbacks do not authorize game-thread work. Schedule game-thread
operations through a reviewed game-owned mechanism, and test lifecycle/service
delivery independently from ordinary frame progress. See the
[capability/lifecycle acceptance](plans/phase2-capability-lifecycle-acceptance.md)
for the existing combined-session fixture and failure observations.

### 4. Register one optional factory

Add an optional path dependency and off-by-default feature to
[`andromeda-lib/Cargo.toml`](../andromeda-lib/Cargo.toml), using the existing
`ffxiv` feature as the pattern. Compose the new factory only in
[`andromeda-lib/src/composition.rs`](../andromeda-lib/src/composition.rs).
Preserve the empty default build and build a factory list supporting combinations
of game features; do not make enabling one game exclude an unrelated game.

Only if pre-payload OS compatibility work is genuinely needed, add a separate
game-owned bootstrap adapter via `andromeda-common::bootstrap`, the entry
package's optional feature and
[`andromeda-entry/src/composition.rs`](../andromeda-entry/src/composition.rs).
Bootstrap executable/architecture selection is **not** exact-build native trust.
Do not move post-load game services into it or initialize from `DllMain`.
See [entry initialization](design/entry-initialization.md) and
[startup policy](design/startup-policy.md). Loader targets stay in the existing
entry package; no additional Rust loader project is needed.

The [versioned startup handshake](design/startup-handshake.md) already conveys
generic gate results. New bootstraps require `andromeda_startup_v1`, complete the
early plan before `LoadLibrary`, and validate the payload acknowledgement before
reporting readiness. Add no game-specific fields or profile hashes to that wire
contract. A successful compatibility gate does not authorize post-load native
calls. The legacy by-value export is for old callers; new bootstraps never
downgrade to it.

### 5. Test and document the new adapter

Use controlled module/memory fixtures to prove positive selection and dispatch,
unknown/ambiguous identity rejection, version/architecture/digest mismatches,
deactivation and cached-call rejection, and session/module lifetime boundaries.
Prove generic plugins still work without a selected game. Add tests for combined
game features and ensure default builds contain no concrete game dependency.

Extend [`scripts/check-core-isolation.sh`](../scripts/check-core-isolation.sh)
with the new game's opt-in graph; run the architecture guard rather than adding
source/edge exemptions. Document requirements, namespaces, supported builds,
data/schema policy and any separately reviewed bootstrap behavior.

Before registering a production record, provide a review packet containing:

| Item | Required observation |
| --- | --- |
| Default, new-game-only and combined-feature builds | Correct factory list and game-free default dependency graph |
| Controlled positive executable | Actual selected-provider operation with asserted result/counter |
| Wrong game, unknown/duplicate build and incompatible family | No native dispatch or capability publication |
| Optional data absent or retired | Independent native/common/UI operations still work |
| Cached call after close; concurrent operation during Stop | Rejection, complete output admission, nonblocking drain and retained owners |
| Optional early compatibility plan | Fresh-process gate-before-load, failure residency and valid acknowledgement |

Use the [verification commands below](#5-verify-before-deployment), replacing the
FFXIV crate/feature with the new adapter's names where appropriate. Also run the
default generic suites and extend the isolation script for every new feature
combination; the current script only knows the FFXIV opt-in graph.

## Add a version of an existing game

### 1. Collect a candidate, not an authorization

Record the exact executable digest, basename, architecture and game version from
the installation being supported. For FFXIV the runtime compares the observed
`ffxivgame.ver` version with the selected profile's opaque version as well as
checking the retained executable identity. A copied version string is not trust.

Record immutable source/tool/input identities: source commit, generated metadata
and manifest hashes, route catalog, ABI/layout/schema facts, and exclusions.
Preserve old records so older supported builds remain selectable. Do not replace
the old global version/digest with a new one or edit all old records in place.

For FFXIV, start at
[`andromeda-adapter-ffxiv/src/profiles`](../andromeda-adapter-ffxiv/src/profiles/mod.rs),
its reviewed catalog, and
[FFXIV build profile promotion](design/ffxiv-build-profiles.md). The generated
API and adapter are separate: binding/source identity is not executable identity.

Concrete executable records live in
[`profiles/builds/`](../andromeda-adapter-ffxiv/src/profiles/builds/v2026_10_16.rs),
with constructors registered in `profiles/reviewed.rs`. The catalog sorts their
numeric FFXIV versions newest first regardless of registration order. It checks
the latest reviewed identity first, then older reviewed identities; an unknown
build never inherits the latest profile. Duplicate executable identities reject.

`BuildProfile.generic`
points to the exact `GenericBuildProfile`/canonical `BindingProfile`, while
`provenance` and `catalog` describe this version's actual artifacts.
`BuildProfile.artifacts` pairs those facts with the canonical table and an
explicit `compiled_native_source_sha256` compatibility declaration. Selectable
production records must have this `ProfileArtifacts` association; copying hashes
from the original record or providing merely valid hexadecimal strings is not
promotion evidence. Keep each version's manifest at its own recorded path.

The executable record's `GenericBuildProfile.opaque_version` is the observed
game-version requirement. `ProfileProvenance.source_version` describes the source
artifacts, not the running game. Compatible executables can share unchanged
source/artifact records without relabeling their source version. Compiled native
identity lives in `profiles/compiled.rs`; compiled sheet identity lives in
`profiles/sheets.rs` without an installation marker. Each build record owns its
own executable version, digest and approved sheet marker.

Prepare an explicit candidate mapping before editing the catalog:

```text
executable: stable game ID + module + architecture + exact digest + observed version
native:     API family + layout/projection family + canonical bindings/profile ID
routes:     this executable's canonical table + optional validated supplements
data:       supported sheet bundle + reviewed installation marker, or unavailable
evidence:   input/output identities + executed positive/negative fixtures
```

Carry this mapping as one retained selection into runtime construction and every
published capability. Do not independently look up a “latest” schema, route table
or projection implementation after selecting the executable.

### 2. Decide native binding compatibility

For the FFXIV generation-to-profile workflow, see
[adding a generated native API version](ffxiv-generated-api-versions.md).

- **Unchanged compiled ABI/layout:** keep the existing typed API where its
  contracts really match; supply the new build's reviewed binding routes and
  provenance. Distinct route sets need distinct binding profile identities.
  Reuse an existing binding set only when it is genuinely identical and reviewed.
- **Changed native ABI/layout:** compile a matching version-specific implementation
  and route the selected profile to it, or leave that build unsupported. Updating
  signatures/profile IDs cannot make old struct field offsets valid. Never remove
  generated layout assertions or compatibility checks to admit a new version.

Generated wrappers may intentionally remain tied to their compiled layout/spec
family. Keep this compatibility identity separate from the currently selected
executable's binding-profile identity. Supplemental event/hook bindings need
the same review as the primary route set.

For the currently compiled FFXIV implementation, the compatibility declaration
must name `profiles::GENERATED_SOURCE_SHA256`. This is the **compiled field
projection family**, not a requirement to falsify the new version's own source
commit or generated-output hash. Review that the candidate's projections really
match before making this declaration. A different compiled family is rejected
until its implementation is added. `ProfileArtifacts` is immutable promotion
metadata, not a runtime signature or a replacement for independent artifact
hash verification.

If adapter-owned event/hook entries are needed, provide the complete
`execution_bindings` table: every canonical entry must remain exactly unchanged
(including route, ABI and layout), with only additional reviewed binding IDs.
It is not an override table. Leave it `None` when canonical bindings suffice.

Use the existing generator/validator workflow in
[`tools/ffxiv-api-gen/README.md`](../tools/ffxiv-api-gen/README.md). Reuse verified
cached inputs, absolute scratch MSBuild output/intermediate paths and the Windows
target. The cloned `FFXIVClientStructs` tree is read-only: do not modify, build,
or wholesale-vendor it. Obtain approval before fetching another source/toolchain.
Successful generation, semantic comparison, compilation, native execution, and
profile authorization are separate gates.

### 3. Decide sheet/schema compatibility independently

For the full generation and reader-integration workflow, see
[adding an FFXIV sheet-schema version](ffxiv-sheet-versions.md).

Compare the new build's data against the generated sheet-schema bundle, not only
its native bindings. For each candidate build explicitly choose:

1. **Share an existing schema.** Record that mapping after reviewing the exact
   generated types/descriptors and input manifest. Several versions may point to
   this one compiled bundle. Each retains its own executable identity and observed
   data revision; sharing structs does not share authorization or resource caches.
2. **Use a different schema.** Preserve the old bundle, compile the new structs,
   descriptors and reader implementation, and dispatch by the admitted schema.
   Readers/cache keys must retain schema identity. A new label with the old reader
   is not a second implementation.
3. **No supported schema yet.** Omit sheet compatibility and keep data unavailable;
   native support alone must not authorize reading with the pinned structs.

The present FFXIV generated types are in
[`andromeda-ffxiv-sheets`](../andromeda-ffxiv-sheets/src/lib.rs); flattened
adapter-side descriptors and their input/content hashes are in
[`sheet_schema/PROVENANCE.md`](../andromeda-adapter-ffxiv/src/sheet_schema/PROVENANCE.md).
Keep the types and descriptors paired. Runtime data revision/marker checks and
actual EXH/field-layout validation still apply even for explicitly shared structs.
Never copy a new digest into an old schema constant to suppress a mismatch.

In `BuildProfile.sheet_schema`, set `Some(SheetSchemaCompatibility { ... })`
only after this data review. `schema_input_manifest_sha256` identifies the entire
generated sheet bundle, shared by World and every other sheet. There is no
separate World struct/source identity. The bundle and API version identify the
supported compiled reader;
`marker_revision` is this profile's separately reviewed installation revision.
Several records can therefore use the same compiled-reader fields with distinct
markers. `uses_compiled_reader()` compares the compiled fields, not the marker;
the admission path separately checks the observed marker against the selected
record. `None` or an unsupported compiled identity denies the data surface.

The separate `world_admission`/`world_resource_capture` lane retains frozen
archive hashes, byte ranges and World resource evidence. Sharing sheet structs
does **not** authorize new archive bytes in that lane. Its resource constants
are not a generic per-version sheet parser; broader resource support needs its
own reviewed resource manifest. The general production sheet provider uses
`sheet_admission`, retaining actual requested-sheet layout validation.

### 4. Register and review the immutable record

Add the candidate to the adapter-owned reviewed catalog only after its identity,
provenance, binding compatibility, and optional sheet mapping have been reviewed
together. A metadata record or test fixture is not a production admission. Runtime
catalog membership must remain authoritative; accepting arbitrary structurally
similar records is not equivalent to reviewing them.

Keep unknown/duplicate identities fail-closed. Report the **selected** version,
source and binding profile in diagnostics, rather than the original pinned record.
Test existing and new versions together so extending the catalog cannot silently
replace old routes, data schemas or metadata.

### 5. Verify before deployment

Minimum regression matrix:

- two distinct build identities select their own version, provenance and routes;
- direct/virtual/static binding dispatch uses the selected profile, not the first;
- unknown digest, wrong version/module/architecture and ambiguous catalog fail
  before unsafe access; malformed provenance and incompatible ABI/layout reject;
- two explicitly mapped builds can share one sheet schema without conflating
  executable identity or data revision;
- missing/unsupported/mismatched schemas cannot read using current sheet structs;
- stale generation, revocation, missing resources and schema-layout failures stay
  unavailable; native capability admission does not bypass the data gate;
- existing reviewed builds and the game-free default continue to pass.

Run from the checkout root using the pinned cached toolchain:

```sh
export CARGO_NET_OFFLINE=true
TARGET=x86_64-pc-windows-gnu
cargo check --workspace --target "$TARGET" --offline --locked
cargo check -p andromeda-lib --features ffxiv --target "$TARGET" --offline --locked
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
  cargo test -p andromeda-native --lib --target "$TARGET" --offline --locked
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER=wine WINEDEBUG=-all \
  cargo test -p andromeda-adapter-ffxiv --lib --target "$TARGET" --offline --locked -- \
  --test-threads=1 --nocapture
python3 scripts/check_architecture.py
CARGO_NET_OFFLINE=true TMPDIR=/tmp/opencode bash scripts/check-core-isolation.sh
cargo fmt --all -- --check
git diff --check
```

For C-facing native changes, enumerate every compiled implementation in
`scripts/ffxiv-api-coverage/c-api-families.json` and extend the corresponding
validator/dispatch tests. Run the existing matrix with a fresh output directory:

```sh
python3 scripts/check-abi-matrix.py --platform all --out target/abi-candidate-new
```

This executes C11/C++17/Rust transport probes, independent schema verification
and deliberate layout rejections. It does not replace generated-wrapper or
new-family execution. The current matrix covers only `NativeImplementation::Pinned`;
a new implementation must have real matching artifacts and explicit coverage.
For unrelated plugin compatibility, run `scripts/check-plugin-abi.sh` with fresh
`ABI_PROBE_OUT` and `ABI_MANAGER_STAGE` directories; on Wine keep managed plugin
staging under `target/` to avoid the known `Z:\\tmp` reparse-path rejection.

If early composition changes, also run `scripts/check-entry-initialization.sh`
and `scripts/check-bootstrap-preload.sh` with fresh `ENTRY_INITIALIZATION_WORKDIR`
and `BOOTSTRAP_PRELOAD_WORKDIR` directories. The shared protocol/real payload
validation probe is `scripts/check-startup-handshake.sh`, which requires a fresh
absolute `STARTUP_HANDSHAKE_OUT`. Use on-disk scratch directories when `/tmp` lacks
space; do not delete historical evidence or weaken path guards to make fixtures run.

The adapter's ignored/external native-DLL fixtures need their documented setup
and a separate explicit run; list exclusions instead of counting skipped bodies
as evidence. Require nonzero test counts and observable execution for positive
native-call claims. Archive exact commands, CWD/environment, exits, raw diagnostics
and input/output/source hashes. `.cargo/config.toml` defaults to Windows GNU even
on Linux. A Linux build is not Windows validation; MSVC is a separate target.

The two-version native positive is
`factory_runtime_tests::external_fixture::two_fingerprints_execute_generated_bindings`.
Its [existing C/assembly fixture setup](../scripts/ffxiv-api-fixtures/factory/run.sh)
builds `factory-1.dll` and `factory-2.dll`. Once those are prepared, set
`FFXIV_FACTORY_FIXTURE_DIR` to their Windows directory and run that exact test
with `--ignored --exact --nocapture --test-threads=1` (and the Wine runner above).
The legacy setup script also runs a separate MSVC check and writes its original
evidence location; use only its fixture compilation steps when collecting new,
isolated GNU/Wine evidence. Do not count a missing fixture or zero-test run as
successful execution.

Use [Phase 6 acceptance](verification/phase6-admission-review.md) as an evidence
format example, not as a passing result for a new candidate. Keep native schema,
sheet bundle, executable authorization and deployment decisions separately
reviewable. Optional data without evidence stays unavailable even if all native
tests pass.

Do not deploy to a running game, replace resident DLLs or claim live-game safety
from these tests. Deployment/launch approval and live validation are separate.
