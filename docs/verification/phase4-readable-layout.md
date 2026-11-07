# Phase 4: readable bindings and layout evidence

## Status

Phase 4 is complete for the currently compiled family and controlled fixture scope.
This work adds readable names for all 2,831 accepted
native Rust bindings, corresponding C aliases for supported C wrappers, and a
schema-v2 layout/projection encoder. Existing suffixed methods remain available.
Binding IDs, authorization, and executable routing are unchanged by readable-name
emission. The subsequent schema promotion below versions C layout identity separately.

Names are planned across the whole accepted inventory before selection:
unambiguous methods use plain names; overloads use parameter-type qualifiers;
native methods colliding with copied-field helpers use `_native`. Ambiguous
names fail generation. Callback parsing retains trailing userdata arguments.
Aliases currently retain positional parameter names (`arg0`, etc.).

## Schema promotion: newer IR

The previous shipping inventory recorded IR SHA-256
`f155531ec31eed5df5244ed9f607c857405d688276241ef6d07b2c4d8cebaf1f`.
Its recorded `target/ffxiv-api-verification/final-capture/ir.v2.json` is absent.
The retained genuine `target/plugin-lifecycle/phase3-generator/baseline/ir.v2.json`
hashes to `f4f1d15b0f676004f1b71a141c487337fe2d0e9abf565e2d3defdf22bb3841d9`.
The user approved using the newer retained IR. All 1,778 source inventory hashes
match the pinned read-only clone, and replay reproduces all 2,831 original frozen
records exactly: logical IDs, ABI contracts, routes, callback exclusions, and layout
projections. This resolves the input-provenance issue without pretending the two IR
files have the same identity or weakening the emitter's input-hash guard.

The promoted schema is
`731f09297efb99de936dc88e47e0366fd6c82f1efae298a34214ab83b684f2fb`.
The prior schema was
`57fc9100907c63addc9bdf7b075b9039d0d745cb37a6308c01bc57df19e4fc34`.
`scripts/ffxiv-api-coverage/c-api-routing.v2.json` records the fresh replay's actual
IR hash; `frozen-routing.v1.json` and native-family/profile provenance remain intact.
`c-api-schema-promotion.json` records both identities and review evidence. This is
a C schema-input promotion, not a native callable-coverage or executable authorization
promotion; the 5,848 generated native source files are preserved.

`LayoutSchema.cs` includes field offsets, verification state, shapes, fixed arrays,
inheritance, closed generics, reachable framework layouts, and frozen binding
layout projections. Unknown measurements remain null. Frozen JSON object keys
are sorted; array order is preserved. The C schema discriminator advances to v2
and incorporates this manifest hash alongside existing wire/contract inputs.

Retained-IR manifest emission covers 34,190 IR types and produces SHA-256
`adeea9af3a53cc493055c35fd88175152e653ad46d958f5a06c02a0d90a238d8`.
That initial standalone manifest has no frozen bindings. The promoted full manifest
is `andromeda-ffxiv-api/include/andromeda_ffxiv_native.layout.json`, SHA-256
`a80433dad1d311c41596d837541338ec47a2e632af0c9b0bba737cf465b45c3a`, with 34,197
types including seven reachable framework layouts and 2,831 binding projections.
Generator mutation tests reject equal-size
offset, shape, array, and binding-projection changes as identity-equivalent.

## Evidence

Raw commands, CWD, environment, exit codes, diagnostics, and log hashes are archived
under `/tmp/opencode/phase4/`. Each command has a same-stem `.json` record and `.log`.
Failed attempts remain archived; use the accepted labels below.

| Accepted label | Evidence |
| --- | --- |
| `generator-regressions-accepted` | Generator self-tests, including schema mutations and callback parsing |
| `layout-candidate` | Genuine retained-IR manifest emission |
| `readable-api-check-fixed` | All readable Rust methods compile as Windows GNU test targets |
| `readable-native-final` | One executed two-DLL test; both routes, readable calls/data/virtual binding, and cross-build rejection observed |
| `names-style-final`, `names-style-repeat` | Whole-inventory readable emission using repository nightly formatting |
| `artifact-audit-final` | Byte-identical repeated output, staged ownership hashes, every C alias referenced in C11/C++17 on Linux and Windows GNU |
| `cross-language-probes-final` | Four executed C/C++ layout probes; eight deliberate size/offset compilation rejections |
| `rust-abi-linux`, `rust-abi-windows` | 18 Rust ABI tests per target; observable UI size 72 / input offset 64 |
| `workspace` | Default Windows GNU workspace check |
| `architecture`, `isolation` | Source/edge guard and game-neutral dependency boundaries |
| `format-accepted` | Workspace non-writing formatting check |

`style-final-stage.json` records the 180 staged Rust/header files;
`artifact-audit.json` records source/output hashes and C compiler commands.
`probes-results.json` records compiler versions, targets, raw output, and exits.
The generic `andromeda.h` is byte-identical to HEAD. The initial audit found that
`wire-abi-baseline.json` still recorded commit `8f0ae77e…`. The closure review traced
the subsequent committed `panel_ex` and `input_text` additions plus callback-thread
documentation changes. The baseline now records the existing `14c231af…` header,
its exact hash, the previous hash, and the reviewed commits. No generic declaration
was changed by Phase 4. The standalone C host fixture explicitly initializes its
optional `input_text` callback to null.

The controlled two-DLL fixture exercises readable direct, virtual, and static-data
bindings, distinguishes both executable routes, and rejects cross-build prepared
operations. Windows execution here uses Wine, not a live game. Phase 2's
user-reported live success remains a separate claim. Discordbridge fixture staging
is excluded.

## Closure: compiled-family and generic ABI gates

`FfxivNativeEndpoint` selects schema, count, descriptors and dispatch through the
same immutable runtime `SelectedFamilies::implementation()`. Currently there is
one compiled implementation, `Pinned`; two fixture executables exercise distinct
routes through that family. Unsupported family/layout identities fail admission.
Publication tests validate the table, and the C11/C++17 two-DLL tests prove both
descriptor negotiation and actual typed dispatch after schema negotiation.

`scripts/ffxiv-api-coverage/c-api-families.json` enumerates the compiled families.
`scripts/check-abi-matrix.py` fails if its entries diverge from the exhaustive
`NativeImplementation` variants. For each family it verifies schema provenance and
the generated pair, then executes the same C11/C++17 transport layout checks on
Linux and Windows GNU/Wine. Rust executes all 18 dependency-free ABI crate tests
on both targets. These check the transport types; game layouts remain bound by the
generated manifest, frozen projections, compiled wrappers and their layout checks.

The matrix retains eight deliberate UI size/offset compilation failures. It also
moves one real `MacroDecoder` field within an unchanged-size/alignment type,
refreshes manifest file hashes, and requires independent schema reconstruction to
reject the unchanged schema. Byte-identical serialization is checked before the
mutation, so formatting changes cannot masquerade as field-offset sensitivity.

Run from the repository root with a fresh output directory:

```sh
python3 scripts/check-abi-matrix.py --platform all --out /tmp/opencode/abi-matrix-new
```

`.github/workflows/abi-matrix.yml` runs Linux and Windows GNU/Wine jobs and uploads
commands, raw diagnostics and artifact hashes even on failure. CI wiring is present;
the equivalent commands passed locally. No hosted CI run is claimed here.

Closure evidence under `/tmp/opencode/phase4/`:

- `closure-abi-matrix-accepted`: full C11/C++17/Rust matrix and deliberate failures;
  detailed records under `closure/matrix-accepted/`.
- `closure-plugin-abi-accepted`: independent C/Rust shared libraries execute on
  Linux and Windows GNU/Wine; both actual plugin-manager tests execute successfully,
  including egui frame negotiation and real-process common memory/module tables.
- `closure-wire-baseline`: all 23 validator tests pass, including generic header
  baseline validation and intentional hash-change rejection.
- `closure-workspace`, `closure-format`, `closure-architecture`, `closure-isolation`:
  final Windows workspace, formatting, source/edge, and dependency checks pass.
- `closure-evidence`: `closure/accepted.json` indexes the seven accepted closure
  gates and hashes the workflow, harness sources, generic headers and plugin binaries;
  `closure/header-history.diff` retains the reviewed historical header changes.

The earlier plugin-harness attempts exposed a missing optional-field initializer
and Wine's rejection of a reparse path under `Z:\\tmp`. The accepted run stages only
the C/Rust example plugins in a fresh directory under `target/phase4-abi-stage/`;
the path guard remains enabled and Discordbridge staging is excluded.

## Promotion checks and reproduction

`tools/ffxiv-api-validation/verify_c_schema.py` independently reconstructs the binary
schema hash, checks all generated output hashes and C/Rust constants, and compares
the replay with the untouched frozen baseline. Run it from the repository root.

The C header now supplies `ANDROMEDA_FFXIV_SCHEMA` and
`ANDROMEDA_FFXIV_BINDING_COUNT`. Clients must pass their **compiled** schema to
`open`, rather than echoing the host's advertised schema. The C fixture exercises
the exact prior schema as its rejected input, then executes the new schema.

Additional evidence labels under `/tmp/opencode/phase4/`:

- `promotion-source-review`: all 1,778 pinned source files match.
- `promotion-routing-replay`, `promotion-candidate-review-qualified`: exact frozen
  replay; C semantic inventory preserved. Seven unsupported callback rows only gain
  the explicit `core::option::Option` spelling. Dispatch regeneration only qualifies
  standard `Result`/`Option` names beyond the schema constant.
- `promotion-candidate`, `promotion-independent-schema`: full manifest emission and
  independently reproduced schema identity.
- `promotion-publication-tests`: four executed Windows/Wine tests, including exact
  prior-schema rejection and current-schema acceptance.
- `promotion-client-build`, `promotion-c-clients`: rebuilt C11/C++17 clients execute
  through both retained fixture DLLs, negotiating the compiled header schema and
  rejecting the exact previous schema before native calls.
- `promotion-staged-schema`, `promotion-workspace`, `promotion-format-final`,
  `promotion-architecture`: staged independent verification, Windows GNU workspace
  check, formatting, and architecture guard pass.
- `promotion-artifacts`: all 5,848 generated native files and the original frozen
  routing baseline retain their pre-promotion hashes; final source/output hashes
  are in `schema-promotion/accepted-artifacts.json`.

Full source/output hash maps and pre-stage backups are retained under
`/tmp/opencode/phase4/schema-promotion/`; no read-only dependency source was built
or modified.
