# Adding a version of the generated FFXIV native API

This is the FFXIV example for [adding a version of an existing game](game-support.md).
It covers generated native types, wrappers, binding catalogs and dispatch—not
[sheet-schema versions](ffxiv-sheet-versions.md), which are independent.

## Choose the right kind of update

### Readable native method names

The accepted family exposes readable inherent Rust methods such as
`ShellCommands::try_invoke_debug_command`, `MacroDecoder::get_macro_time`, and
`LobbyRequestCallback::dtor`. Include `andromeda_ffxiv_readable.h` for corresponding
C aliases. Legacy suffixed spellings remain supported. Overloads use readable
parameter-type qualifiers; `_native` distinguishes native calls from existing
copied-field helpers. These names do not replace stable binding IDs or family
authorization/schema checks.

Regenerate aliases from the accepted inventory and wrappers into a fresh directory:

```sh
dotnet /absolute/path/to/ffxiv-api-gen.dll --emit-readable-bindings \
  --readable-inventory scripts/ffxiv-api-coverage/c-api-inventory.json \
  --rust-source andromeda-ffxiv-api/src/native/generated \
  --output /tmp/opencode/readable-candidate
```

Review `names.json`, compile the candidate on Windows, then stage its `rust/` files
into `src/native/readable/` and its headers into `include/`, preserving ownership
checks. Optional `--selected-callables` takes newline-separated logical IDs;
selection does not change the whole-family naming plan.

### Version update scope

The C schema input may be reviewed independently from the original native-family
capture. The current schema-v2 replay uses the retained `f4f1d15b…` IR and
`scripts/ffxiv-api-coverage/c-api-routing.v2.json`; the original frozen routing
baseline remains unchanged. See `c-api-schema-promotion.json` for exact hashes.
Run `python3 tools/ffxiv-api-validation/verify_c_schema.py` after staging a schema.
C clients negotiate with `&ANDROMEDA_FFXIV_SCHEMA` from their generated header,
not the host's schema value.

| Change | Required work |
| --- | --- |
| New executable, identical reviewed native API/routes | Add an executable record reusing the existing artifact family |
| Different routes, compatible compiled ABI and field layouts | Generate/review that build's canonical bindings and provenance; retain compatible compiled accessors |
| Different native layouts, ABI, helpers or generated dispatch contract | Compile another API family and select its implementation explicitly |

Do not infer compatibility from a game version string or matching signatures.
Source version, executable version, binding profile ID, compiled contract/schema
and plugin ABI version have different meanings. Compatible executables may share
one unchanged generated API; a new executable version does not require relabeling
its source provenance.

The adapter now compiles the pinned family and the separate recovered 3.3 family.
See [the worked 3.3 integration](ffxiv-33-support.md) for the second-family example.
Changing `GENERATED_SOURCE_SHA256`, a profile ID, or a catalog constant alone
does not implement another family.

The earlier [completed review](verification/phase6-admission-review.md) verified explicit
selection through `SelectedFamilies` and `NativeImplementation::Pinned`. Two
controlled executable fixtures use distinct routes within that one family; they
are not second-family evidence; the 3.3 integration has its own gates. The original
native IR identity and the newer C schema IR remain separate, as described above.

## 1. Freeze the inputs and preserve the existing family

Record the candidate's authoritative `FFXIVClientStructs` commit, source inventory,
source build label, generator assembly/runtime/toolchain identities and matching
intermediate representation (IR). Record SHA-256 for the inputs, IR, coverage,
semantic/layout metadata, binding manifest and generated outputs.

Keep the shipping source, routing inventories, metadata and evidence immutable
while generating a candidate. Use a fresh owned directory under `/tmp/opencode`.
Do not modify, build, or wholesale-vendor the read-only cloned C# repository.
Reuse verified wrapper/toolchain inputs and caches. Fetching another source
revision or changing dependencies/toolchains requires approval.

The current extraction path is pinned in
[`Repository.cs`](../tools/ffxiv-api-gen/Repository.cs). Passing another checkout
to `--clone` does not bypass that pin. A new source revision requires reviewed
version-specific input/preparation specifications and corresponding validators;
retain support for the old inputs instead of replacing their expected hashes.
Use the verified shadow/wrapper preparation path outside the clone, not a direct
build of the read-only upstream checkout.

Prefer replaying a retained, verified IR when available. Independently establish
its source correspondence: accepting an IR schema number is not proof of its
contents or provenance. Inventory the complete source/type/member universe,
including unsupported members and intentional exclusions.

## 2. Emit an isolated candidate

Use the existing [`ffxiv-api-gen`](../tools/ffxiv-api-gen/README.md) project.
Reuse a verified compiled generator DLL. If rebuilding it is necessary, keep
MSBuild intermediate/output paths absolute and isolated; use `--no-restore` only
when matching prepared assets exist. The generic `run.sh` wrapper is not a
guarantee of offline preparation: its defaults create output-local cache paths.

From the repository root, set these variables to verified absolute paths:

- `GENERATOR`: compiled `ffxiv-api-gen.dll` and its matching runtime/dependencies.
- `IR`: the candidate source revision's retained IR.
- `CANDIDATE`: a fresh candidate output directory, not the shipping API crate.
- `CACHED_TARGET`: an existing matching Cargo target/cache directory.
- `NEW_CHECK_EVIDENCE`: a new, nonexistent compile-evidence directory.

The maintained IR replay interface is:

```sh
dotnet "$GENERATOR" --ir "$IR" --emit --output "$CANDIDATE" \
  --support "$PWD/andromeda-ffxiv-api/src/native/support/mod.rs" \
  --skip-rust-check
```

Here `--skip-rust-check` deliberately makes this **emission only**; the mandatory
supervised Windows check is a separate gate below. It is not compilation success.
The emitted Rust root is `$CANDIDATE/rust`; inspect coverage and diagnostics before
accepting it. Use the version's reviewed helper/semantic mappings when required,
using the existing `--helper-map` and `--semantic-mapping` interfaces as applicable.

Before broad emission, prove a small genuine metadata-to-wrapper path through a
Windows-target compile and positive executed body. A synthetic placeholder or
zero-test compile cannot stand in for a selected wrapper.

Do not treat diagnostic output, `--diagnostic-owner-limit` results, or a
legacy-layout candidate as a complete authorized API. Their purposes and
limitations are described in the generator README.

## 3. Generate and independently validate the complete contract set

Keep these versioned artifacts in agreement:

| Artifact | What to check |
| --- | --- |
| Native types and layout assertions | Size, alignment, offsets, unions, arrays, inheritance and copied views |
| Typed wrappers/specifications | Logical IDs, receiver placement, Win64 carriers, hidden returns and callback ABI |
| Canonical `BindingProfile` and manifest | Direct signatures/following, virtual slots, static indirection, module/profile IDs and exact entry inventory |
| Supplemental hook/event bindings | Additional reviewed IDs without canonical omissions or overrides |
| Generated C dispatch/schema, if exposed | Describe/count/schema, argument validation, marshaling and invoked wrappers agree |
| Coverage/exclusions | Every input member accounted for; unsupported remains explicit, not silently callable |

The existing generation entry points include `--emit-frozen-routing`,
`--emit-c-api` and `--emit-hook-bindings`; see
[`Program.cs`](../tools/ffxiv-api-gen/Program.cs) and the generator README for
required companion inputs. Supply explicit **candidate** output roots and
inventories: C/hook emission defaults can otherwise target shipping paths.

Frozen inventories and candidate purposes currently encode reviewed selections.
Do not assume they accept arbitrary new revisions. Extend version-specific input
and validation specifications first, preserving the old baselines. In particular,
do not force a new API to the old 2,831-entry count or remove exclusions just to
make a check green.

Use independent readers in
[`tools/ffxiv-api-validation`](../tools/ffxiv-api-validation/validate.py), including
the appropriate routing, contract, layout and candidate-metadata checks. Compare
the actual emitted Rust facts to authoritative inputs—not an expected file
copied from that same output. Existing scripts may assume the original frozen
artifact root; adapt their reviewed version inputs rather than validating the
old root and claiming the new output passed.

Source aliases, constants and helpers also need review. Correct signatures do
not prove a helper implementation or raw field projection remained compatible.
Preserve generated assertions and per-call ABI/layout checks; never weaken them
to accept a new source revision.

## 4. Compile and execute before promotion

Prepare the composed candidate, its matching Cargo lockfile and cached
dependencies before invoking the maintained supervisor:

```sh
python3 tools/ffxiv-api-validation/check_generated.py \
  --manifest "$CANDIDATE/rust/Cargo.toml" \
  --target-dir "$CACHED_TARGET" \
  --output "$NEW_CHECK_EVIDENCE" --timings
```

This runs the Windows GNU `cargo check --tests --offline --locked` with
incremental compilation disabled, preserved Rust flags, source hashes and a
deadline. Require `result.json` to report success: a timeout, changed sources,
missing Cargo success record or nonzero exit fails the gate. Test-target layout
assertions must compile. MSVC validation is separate; a native Linux check is not
Windows validation.

Then execute genuine generated wrappers against independently built controlled
native fixtures. Cover direct, virtual and static routes, changed contracts,
copied data and the marshaling/dispatch paths actually being promoted. Require
asserted values/counters or explicit body markers, not merely a loaded DLL.
Prove wrong profile/module/generation, incompatible ABI/layout, missing entries,
ambiguity and revoked/cached-call rejection before the fixture is invoked.

The existing
[`factory fixture`](../scripts/ffxiv-api-fixtures/factory/run.sh) and
`factory_runtime_tests::external_fixture::two_fingerprints_execute_generated_bindings`
provide a two-executable pattern. They are not automatic evidence for new
wrappers: extend the fixture/selection and assert the new bodies and version
differences. Fixtures must stay outside the production catalog.

## 5. Retain both compiled API families when they differ

Preserve old supported declarations and add the new generated family in a
versioned module tree or game-owned API package. Review generated `crate::` paths
and type dependencies; do not merge incompatible struct definitions under one
unchanged public Rust type name. Keep every maintained file below 2,000 lines.

Audit these integration points together:

- [`profiles/families.rs`](../andromeda-adapter-ffxiv/src/profiles/families.rs):
  extend supported API/layout identities and the exhaustive `NativeImplementation`
  dispatch. Retain the executable-owned binding identity/routes and optional
  sheet family in the same immutable selection; no latest-family fallback.
- [`andromeda-ffxiv-api/src/native`](../andromeda-ffxiv-api/src/native/mod.rs):
  matching types, wrappers, specifications, metadata, hooks and assertions.
- [`profiles/compiled.rs`](../andromeda-adapter-ffxiv/src/profiles/compiled.rs) and
  [`profiles/mod.rs`](../andromeda-adapter-ffxiv/src/profiles/mod.rs): register
  explicit supported compiled families and their artifact declarations. Replace
  a single-family equality gate with selection of a real matching implementation,
   not an allowlist of hashes with no implementation behind them.
- [`native_runtime.rs`](../andromeda-adapter-ffxiv/src/native_runtime.rs): bind the
  selected canonical/execution tables to the retained module, admission owner
  and matching typed operations. Supplements must retain canonical entries exactly.
- Adapter services, hooks and raw field projections: select the appropriate
  version-specific implementation too. A correct new table cannot fix old offsets
  in handwritten projections or old generated helpers.
- [`c_api/mod.rs`](../andromeda-adapter-ffxiv/src/c_api/mod.rs): select generated
  schema, inventory, description, argument validation and dispatch as one family.
  Do not advertise the old global `SCHEMA` while invoking a different API family.
- [`c-api-families.json`](../scripts/ffxiv-api-coverage/c-api-families.json):
  enumerate the new implementation and its actual API, inventory, routing and
  frozen baseline. Extend validator assumptions and probes for its contracts;
  the current matrix is implemented for the single pinned family.

Cached resolutions and endpoint tokens must remain bound to their selected
family, executable, retained module/session and generation. Keep game API
dependencies opt-in and game-owned; do not put FFXIV versions in generic contracts.

The public plugin/namespace ABI is a separate contract. A new generated source
revision does not automatically bump its major version, nor allow incompatible
dispatch behind an unchanged advertised contract. Review public changes and
clients independently. The compatibility SDK is not an authorization authority.

## 6. Add the reviewed executable record

After artifact and implementation review:

1. Create the appropriate `ProfileArtifacts`: actual source provenance, canonical
   manifest/catalog and exact binding table, plus the matching compiled-family
   declaration. Do not rewrite old provenance to imitate the new game version.
2. Add a sibling record under
   [`profiles/builds/`](../andromeda-adapter-ffxiv/src/profiles/builds/v2026_10_16.rs)
   with the exact executable digest, executable version and reviewed artifact
   association. Keep sheet compatibility/marker selection independent.
3. Register its constructor in
   [`profiles/reviewed.rs`](../andromeda-adapter-ffxiv/src/profiles/reviewed.rs).
   Numeric executable versions sort newest first, then older reviewed identities
   are checked. Unknown identities never inherit the latest API. Duplicate
   executable identities fail closed.
4. Keep all earlier supported records, source families, schemas and evidence.

At present `ProfileArtifacts.compiled_native_source_sha256` must match the single
supported family. For a truly different generated family, step 5 is required
before this record can be admitted; do not simply replace that shared constant.

## Acceptance checklist

- [ ] Source/IR/toolchain/output identities and complete coverage are independently verified.
- [ ] Windows test-target assertions compile; genuine new wrapper bodies execute.
- [ ] Old and new API paths coexist and select the correct wrappers/field projections.
- [ ] Source provenance can remain unchanged when compatible executable versions share it.
- [ ] Latest reviewed selection, older exact fallback, unknown and duplicate rejection pass.
- [ ] C dispatch metadata, schema and implementations match the selected family.
- [ ] Negative contracts, revocation, lifetime/generation and cache isolation tests pass.
- [ ] Workspace/default and opt-in FFXIV builds, architecture/isolation, formatting and diff checks pass.
- [ ] Exact commands, CWD/environment, exits, raw diagnostics and source/output hashes are archived.

Run the verification commands in [game support](game-support.md#5-verify-before-deployment),
plus the new API family's tests and generator/validator regressions. Explicitly
list ignored fixtures and unrelated exclusions. Emission, semantic equality,
compilation, controlled native execution, executable/profile authorization and
deployment are separate claims. This guide does not authorize fetching sources,
promoting another executable, replacing a live DLL or launching a game.

For the currently supported family, the reusable ABI gate is:

```sh
python3 scripts/check-abi-matrix.py --platform all --out target/native-abi-candidate-new
```

Use a fresh destination. The matrix checks that every `NativeImplementation`
variant is enumerated, independently verifies the C schema, executes C11/C++17
and Rust probes on Linux and Windows GNU/Wine, and rejects deliberate UI layout
and same-size field-offset/schema mutations. Its CI workflow is
`.github/workflows/abi-matrix.yml`; a local pass is not a hosted CI result.
These transport/schema probes complement actual wrapper execution, rather than
proving a new native calling convention or executable authorization on their own.
