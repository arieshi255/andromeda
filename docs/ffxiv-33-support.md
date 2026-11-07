# FFXIV 3.3: worked multi-version example

The recovered `2016.07.05.0000.0001` build is a second compiled native family,
selected by exact executable identity. It uses the existing FFXIV factory,
runtime, hook ownership, copied presence service and plugin ABI.

Controlled Windows GNU/Wine execution is established. After the Proton profile
alias fix, the user confirmed live plugin loading, the chat command handler,
and Richpresence working;
see [the evidence record](verification/ffxiv-33-integration.md).
The user also confirmed the full-observation runtime integration working after
the `recovered-33-05` staging. For recovery methods, source evidence and resumption
instructions, see the [data-recovery handoff](research/ffxiv-33-data-recovery.md).

## 1. Separate executable, source and schema identities

| Identity | Recovered build |
| --- | --- |
| Executable | `ffxiv_dx11.exe`, AMD64 |
| Version | `2016.07.05.0000.0001` |
| Executable SHA-256 | `d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12` |
| Native IR | `0def465b6bfafe327cb81c767af439b1c87622db4a2edb4dd296f368c4231162` |
| Staged native source | `c2c06fdebe7293bb0aec1f5e9e8af4262be9a61b42de60f2d89c7c086b6322b5` |
| Binding manifest | `636ac77af15759050b31c5a00741a94eed594f22ecfb8d53223c2ac71e396077` |
| Sheet schema | `a7593590045cf21cac5f8e502002aaee416ae3ace9dde1c92d166e79d946a6ca` |

The upstream commit in the source manifest identifies the unchanged generator
infrastructure. It is **not** a claim that modern upstream declarations describe
the 2016 client. Thirteen explicitly selected recovered C# files, identified by
path and hash in `native/recovered33/recovered-source-input.json`, supply those
layouts. PS3 symbols, the earliest available FFXIVClientStructs revision
(`2523d470`, 2020-10-17), and Sapphire informed recovery; Windows x64 offsets
were established independently. Prefix extents are readable regions, not claims
of complete object size.

## 2. Capture and stage a distinct generated namespace

Recovery lives in the mutable `ffxiv-3.3-native-layout/FFXIVClientStructs` copy
on branch `ffxiv-3.3-recovery`. Original game files, original IDA databases and
Andromeda's read-only dependency clone are preserved.

The existing generator accepts the explicit recovered source manifest. Follow
[its capture instructions](../tools/ffxiv-api-gen/README.md#recovered-source-capture)
with verified toolchain inputs and absolute scratch build paths. The current
capture is `ffxiv-3.3-native-layout/richpresence-full-01`; its PlayerStatus and
UTF-8 fixtures compile for Windows and positively execute under Wine.

```sh
python3 tools/ffxiv-api-validation/stage_recovered_family.py \
  --candidate "$ACCEPTED_CAPTURE" --output "$FRESH_FAMILY"
```

This verifies the accepted IR, source specification, binding manifest and
generated Rust inventory. It rewrites only `crate::native::` to
`crate::native::recovered33::`, adds the family module/layout-test envelope,
and records original/transformed hashes in `provenance.json`. Use `--check`
with `--output andromeda-ffxiv-api/src/native/recovered33` to verify staging.
Do not hand-edit generated offsets or replace the pinned family.

The generated family retains paths such as
`native::recovered33::client::client::system::framework::Framework`; these are
distinct types even when their names resemble the pinned types.

## 3. Register artifacts and an executable record

- `profiles/recovered33.rs` names the compiled API/layout and binding identities.
- `recovered33/mod.rs` assembles eleven generated bindings: two direct,
  one virtual and eight static routes.
- `profiles/builds/v2016_07_05.rs` binds the exact executable digest/version,
  artifact family, chat route and independently chosen sheet schema.
- `NativeImplementation::Recovered33 { lobby_vtable_rva }` selects the consumer.
  The lobby vtable RVA belongs to this executable record, not a shared layout.
- `profiles/reviewed.rs::REGISTERED_BUILDS` registers it after verification.
  Catalog order is newest first; matching still requires exact identity and
  consistent version. An unknown build never inherits the newest record.

`BuildProfile::validate` rejects a consumer paired with the other family's
artifacts. `SelectedFamilies` carries that immutable choice into the retained
runtime. Each operation continues to check module identity, generation,
admission, binding ABI/layout and route validity.

Instruction-signature resolution uses the retained PE image's exact `.text`
section, taking its `VirtualAddress` and `VirtualSize` as
[Dalamud does](references/dalamud-memory-permissions-and-scanning.md). This
applies to hooks, callable bindings and static-address instruction anchors;
following a relative instruction can still resolve data outside `.text`.
Missing or malformed section metadata rejects text scanning. The search range
is derived from the loaded module, without per-build profile fields.

`CommonServices::scan_text` and `NativeServicesProvider::find_text_signature`
provide this path; `NativeProvider::find_signature` selects it for generated
bindings. Explicit `find_module_signature` scans the whole image, and the public
range API retains its requested bounds. Text and module cache keys are separate.
All scan ranges are strict: unreadable bytes fail the scan. Scanning neither
filters readable regions nor changes protections. This client's separate
execute-only `text` section therefore still rejects a whole-image scan, while
instruction resolution succeeds inside `.text`.

## 4. Connect typed consumers to shared services

`chat/families.rs` wraps each family's exact generated function pointer,
hook access, lease and installed owner. The command policy is shared, but no
function pointer is cast between families. Both originals return signed `i32`;
only `-1` permits Andromeda command dispatch. Cancellation is rechecked after
the original returns, reentry chains the original, and retained late callbacks
remain original-only.

`events/recovered33.rs` installs the generated Framework `u8` hook. The sampler
copies fields using generated offsets; it creates no Rust references to native
objects. Framework → UI → lobby ownership and the selected lobby vtable are
checked. The lobby byte determines login even when the player disappears or
has not appeared yet. Logout advances the shared presence epoch, so an old
sample cannot restore a logged-out character.

The sampler now copies FC tag, true 64-bit PlayerStatus identity, config world,
map, party count and housing observations. Config traversal follows the native
four-override precedence, rejects cycles/unreadable precedence/wrong union arms,
and bounds depth/work/count. World publication requires received PlayerStatus,
matching local entity and config character identity; persisted WorldId alone is
insufficient. Housing rejects constructor sentinels, changed pointers and loading
transitions. Party count is bounded to eight.

Presence ABI 1.4 marks duty (canonical 34) and cutscene (35/58/78) separately.
The historical 80-byte flags never claim the full modern 112-byte condition set;
historical 35 is fishing. The raw public-instance index is retained by the game
across transitions: it remains unknown until a value change is witnessed inside
one stable loaded character/territory/map epoch. Missing reads, loading, logout,
identity or territory changes reset that evidence. Same-valued network updates
cannot be distinguished by polling and remain unknown after a reset.

Only implemented capabilities are published: client state, Framework callbacks,
commands, presence and, when admitted, sheet data. This family has no promoted
native C dispatch schema; `game.ffxiv.native` is absent. Conditions, object
lifecycle, interception, enriched chat and notifications are also absent.
Generated Rust wrappers do not imply any of these capabilities exist.

## Independent sheet selection

`scripts/ffxiv-33/presence-schema.json` selects hash-verified EXH inputs and the
reviewed semantic field names. Generate or verify the family with:

```sh
python3 scripts/emit-ffxiv-physical-sheet-schema.py \
  --manifest scripts/ffxiv-33/presence-schema.json \
  --resources "$CAPTURED_RESOURCES" \
  --output andromeda-adapter-ffxiv/src/sheet_schema/recovered33.rs --check
```

Remove `--check` only when emitting into a fresh path. `SheetImplementation`
selects by schema hash, independently from the native family. Admission binds
the selected profile, observed `ffxivgame.ver` and retained installation root.
The reader, descriptor encoder, value encoder and public metadata all carry
the same selected schema. Recovered headers must match every physical kind,
offset, fixed-row size and sheet kind before row values are exposed.

| Sheet | Fixed bytes / columns | Semantic ordinals |
| --- | --- | --- |
| TerritoryType | 56 / 29 | name 0, region 3, PlaceName join 5, map 6 |
| PlaceName | 24 / 10 | name 0 |
| ClassJob | 96 / 43 | name 0, abbreviation 1 |
| OnlineStatus | 12 / 4 | name 2 |
| World | 8 / 4 | name 0, data_center 2 |
| WorldDCGroupType | 4 / 1 | name 0 |

The separate derived ordinal `0x80000000` publishes `loading_image` with the
derived flag on both descriptors and values (data ABI 1.2). It follows
[TerritoryType.Region → client switch → texture filename](research/ffxiv-33-loading-images.md)
and normalizes by exact filename to modern image IDs. Physical ordinal 7 remains
ExclusiveType. Gridania resolves to `li_3`; Foundation to `li_5`.

## 5. Adapt consumers by capability and schema

Richpresence matches semantic descriptor names/kinds and validates flags; schema
identity is opaque and retained for staleness checks. It contains no native-family
or 3.3 schema branches. Loading-image metadata is required again. Known cutscene
state is required regardless of the hiding setting, restoring the original
policy; the partial-knownness bits supply that observation for recovered clients.
Generic copied-data safety, truthful unknown FC/status values and territory
transition retention remain in force.

## 6. Reproduce the gates before adding another build

```sh
cargo check --workspace --offline --locked
cargo check -p andromeda-lib --features ffxiv --offline --locked
cargo test -p andromeda-adapter-ffxiv --lib --no-run --offline --locked
python3 scripts/check-ffxiv-chat-commands.py --out "$NEW_EVIDENCE" \
  --cargo-target "$MATCHING_CACHE" --wine-prefix "$PREPARED_PREFIX"
```

The native driver executes each chat family in its own process and the recovered
Framework fixture. Bodies assert real installed hooks, a separately compiled C
command consumer, copied fields, signed/byte results, reentry and cancellation.
Unit tests cover exact selection, omitted capabilities and family rejection.

Run the ignored
`recovered33::scan_tests::installed_recovered_image_resolves_all_ten_signatures`
test with `ANDROMEDA_FFXIV_33_EXE` set to the exact executable's Windows path.
It maps the EXE without executing it, resolves ten signatures through the
production `.text` provider, and prepares chat and eight static routes. Whole-image
controls retain the strict-read failure, including after text-cache hits.
The fresh-process common test
`services::text_scan_tests::text_and_module_scans_keep_distinct_domains_caches_and_strict_reads`
also checks duplicate handling, cache isolation, protections and revocation.
These gates separate image scanning from live game execution and bootstrap patches.

Run the ignored `sheet_families::tests::captured_recovered_rows_encode_and_reject_cross_family_physical_changes`
test with `ANDROMEDA_FFXIV_33_RESOURCES` set to the Windows path of the verified
EXH/EXDF capture. It verifies New Gridania/Foundation joins, job/status text and
mutated physical contracts. The ignored
`sheet_admission::recovered33_tests::installed_recovered_schema_reads_rows_and_publishes_selected_identity`
test takes `ANDROMEDA_FFXIV_33_SHEET_ROOT` and exercises the production
installed-data path against the actual installation, including public schema
metadata. It uses production handle identity checks; it does not authorize
the test process as a game module. Richpresence is a separate workspace: build its
tests using `--manifest-path plugins/richpresence/Cargo.toml`, then execute the
Windows test binaries. Require positive test-body markers, not zero-test success.

For a third family, repeat these boundaries: recover source, generate distinct
types/contracts, implement typed consumers, select data independently, publish
only implemented capabilities, then register the exact executable. Fixture
success and read-only live sampling do not substitute for a live loader and
user-facing command/Discord check.
