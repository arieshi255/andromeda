# FFXIV API generator checks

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

The unchanged selected-binding candidate passed the GNU check in 96.6 seconds
with incremental compilation disabled, including all five previously failing
closed `LinkList` layout assertions. This establishes compile-time checks only:
independent contract/provenance validation, linked/native execution, MSVC and
runtime-profile authorization remain separate gates.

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
