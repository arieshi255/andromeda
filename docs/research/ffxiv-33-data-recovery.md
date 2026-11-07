# FFXIV 3.3 data recovery and agent handoff

Last updated: 2026-11-07. Target: **Windows x64 `2016.07.05.0000.0001`**.

This explains how the native layouts, function routes and sheet semantics were
obtained, where the recoverable work lives, and how to extend it. Read this before
starting another recovery pass. The [worked integration guide](../ffxiv-33-support.md)
explains the architecture; the [verification record](../verification/ffxiv-33-integration.md)
indexes accepted commands, failures and artifacts.

After the full runtime integration and `recovered-33-05` staging, the user
confirmed: **“Yes, it works.”** Record this as user-confirmed live operation of
the latest work. It does not enumerate individual housing, instance, duty or
transition scenarios, nor provide a fresh measurement of the installed DLL hashes.

After checkpoint `bd5ee09`, [party recovery](ffxiv-33-party-recovery.md) added a
fourteen-source research candidate with 22 member fields and four lookup bindings.
The mutable C# source now matches `party-full-01`; the promoted runtime baseline
remains the thirteen-source `richpresence-full-01` described below. Both selected
source sets are preserved under `$RECOVERY/source-snapshots/`.

## 1. Resume here

1. Read `AGENTS.md`, this document, and the **Full presence runtime integration**
   section of the verification record.
2. Choose the runtime baseline below or the newer party research candidate above.
   Use its matching manifest and selected-source snapshot; the mutable declarations
   have advanced past the runtime baseline. Reuse the six-sheet capture below.
3. Inspect existing raw evidence for the field/function being extended before
   reopening a broad search in IDA.
4. Reuse the toolchain and populated caches. Create fresh output/evidence names;
   accepted directories and their ledgers are retained snapshots.
5. For a new observation, establish exact x64 readers/writers/reset behavior,
   add the declaration in the mutable source, regenerate, and execute a genuine
   Windows fixture before integrating it.

### Workspace map

The following shell variables are used in examples. Run repository-relative
commands from `$ROOT`.

```sh
ROOT=/home/mimi/Documents/Projects/andromeda
RECOVERY=/home/mimi/Documents/Projects/ffxiv-3.3-native-layout
INSTALL='/run/media/mimi/T7/final-fantasy-xiv-heavensward/drive_c/Program Files (x86)/SquareEnix2/FINAL FANTASY XIV - A Realm Reborn'
GAME="$INSTALL/game"
PREFIX=/run/media/mimi/T7/final-fantasy-xiv-heavensward/pfx
FCS="$RECOVERY/FFXIVClientStructs"
EVIDENCE="$RECOVERY/evidence"
```

| Location | Purpose |
| --- | --- |
| `$RECOVERY/databases/win64-3.3.i64` | Mutable copy of the target Windows database |
| `$RECOVERY/databases/ps3-2.3.i64` | Mutable copy of the symbol-rich PS3 2.3 database |
| `$FCS/research/ffxiv-33/` | Fourteen recovered C# source files, including the candidate-only party expansion |
| `$RECOVERY/party-full-01/` | New party layout/binding candidate; see the party recovery record |
| `$RECOVERY/source-snapshots/` | Hash-verified selected declarations for both recovery milestones |
| `$RECOVERY/richpresence-full-input-01.json` | Explicit selected-source paths and SHA-256 hashes |
| `$RECOVERY/richpresence-full-01/` | Accepted full IR, binding metadata, generated Rust and fixtures |
| `$RECOVERY/richpresence-full-staged-01/` | Deterministic namespace-transformed family |
| `$RECOVERY/native-family-before-richpresence-full-01/` | Preserved previous generated family |
| `$RECOVERY/presence-sheet-resources-06/` | Current six-sheet EXH/EXDF capture and `root.exl` |
| `$RECOVERY/condition-sheet-resources-01/` | Genuine LogMessage/Permission resources |
| `$RECOVERY/loading-texture-resources-01/` | Eight genuine loading textures |
| `$RECOVERY/fixtures/` | Independent C objects/archives and Rust fixture bodies |
| `$RECOVERY/generator-07/ffxiv-api-gen.dll` | Generator used for accepted recovered captures |
| `$RECOVERY/cargo-target/` | Populated research build cache |
| `$RECOVERY/live/` | Read-only observer, Proton helpers and historical launcher |
| `$RECOVERY/staged/recovered-33-05/` | Latest integration snapshot, artifacts and hash ledger |
| `$EVIDENCE/` | Raw reverse-engineering exports and archived command runs |

The external workspace is required to reproduce these captures on this machine;
it is not all contained in the Andromeda checkout. Preserve it when moving the
project. The repository contains the promoted generated family, schema, probes,
verification scripts and runtime consumers.

### Original inputs and identities

- Executable: `$GAME/ffxiv_dx11.exe`.
- SHA-256: `d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12`.
- Preferred image base: `0x140000000`; image size: `0x1b63000`.
- Original x64 database: `$GAME/ffxiv_dx11.exe.i64`.
- Original PS3 database: `/home/mimi/Documents/FFXIV data/ffxivgamemonitor.ppu.i64`.
- `$EVIDENCE/inputs.json` records original/copy paths, initial database hashes,
  sizes and timestamps. A mutable database may subsequently differ from that
  initial copy hash; it is distinct from the executable's identity.
- Read-only upstream clone: `$ROOT/.slim/clonedeps/repos/aers__FFXIVClientStructs`,
  pinned to `cbc865fb8a24b434db4437daa565e024e4285f7b`.
- `$FCS` is the mutable copy, on `ffxiv-3.3-recovery`. Recovered declarations
  live under `research/`; upstream generator/runtime inputs remain unchanged.

Only database copies and the mutable source copy were used for recovery edits.
Do not modify the original databases/game files or build the read-only clone.
Native source identity, executable identity and sheet-schema identity are three
separate selections; a source commit or version string alone is not a layout proof.

## 2. How functions and fields were identified

### Search references, then establish the x64 facts

We used the PS3 database's names, types and call relationships to find likely
subsystems: Utf8String, CharacterManager, Framework, shell commands, lobby,
PlayerStatus, Party, Housing and loading UI. The working assumption was that
many 2.3 routines survived in 3.3 with related algorithms. That assumption guided
searches; it did not establish any Windows offset or calling convention.

The earliest available FFXIVClientStructs `main` revision was `2523d470`
(2020-10-17); the tag query returned none. Even this revision postdates 3.3.
Its declarations and signatures supplied comparison hints. The local
`/home/mimi/Documents/Projects/Sapphire` checkout supplied packet meanings,
historical sheet structs and condition-name hypotheses, especially:

- `src/common/Network/PacketDef/Zone/ServerZoneDef.h` — spawn packet fields;
- `deps/datReader/Exd/Structs.h` — historical physical sheet layout/name hints.

Do not substitute current upstream declarations for exact-client evidence.
Sapphire's condition enum includes a “fixed for 3.35” annotation. We verified
the selected meanings against the actual 3.3 code/resources instead of adopting
that enum wholesale.

### IDA working method

IDA/Hex-Rays was used through the IDA tools to enumerate names/types, inspect
cross-references, decompile bounded function sets and export exact disassembly.
The last used instance IDs were x64 `972236ddd7bf` and PS3 `b50038e699c5`.
They are session handles, not durable identities: enumerate current instances
and confirm their database paths before use. Open the copies above if necessary.
Use the available IDA API reference/tool discovery rather than assuming old
IDAPython entrypoints still exist.

The recurring recovery sequence was:

1. Find a named PS3 function or historical semantic clue.
2. Locate an x64 candidate using strings, named Lua accessors, distinctive
   algorithms, constants, caller/callee relationships or instruction patterns.
3. Inspect both consumers and producers: getters alone rarely establish width,
   lifetime, ownership or reset behavior.
4. Confirm allocation size or array stride independently. If only a readable
   prefix is established, name it `*Prefix` and preserve that limitation.
5. Inspect initialization, destruction, logout and transition paths. Determine
   whether a readable value is current, persisted or reset to a sentinel.
6. Check disassembly for operand widths, receiver adjustments, relative targets
   and return registers; decompiler names/types remain hypotheses.
7. Export the supporting functions into a topic-specific JSON evidence file.
   Put the final offsets/signatures in C# with comments naming those x64 sites.

For example, the PS3 database's Utf8String typedef is only 12 bytes. The Windows
object's `0x68` extent came from its own constructor and independent object
strides, not from the PS3 type. Likewise, lobby callbacks receive adjusted
subobject pointers, so a callback-relative offset cannot be used directly as an
AgentLobby offset.

`ps3-2.3-function-identity.json` contains the initial bounded symbol inventory.
Later `ps3-*`, `x64-*` and `richpresence-gaps-{ps3,x64}-*.json` files retain
focused follow-up queries. Existing community signatures sometimes matched and
sometimes did not (`community-signature-scans.json`); a hit was only a search seed.
The read-only `mahmoudimus__ida-sigmaker` clone is review material, not an installed
or executed recovery step. The checked-in signature witnesses below are the
reproducible route evidence.

## 3. Native findings and the evidence behind them

All VAs in this section are preferred-base addresses for the exact executable.
Use RVAs plus the retained module base in a live process. Full byte patterns and
source hashes are in the C# declarations and generated binding manifest.

### Initial character, string, command and login recovery

| Observation | Established x64 facts | Main evidence under `$EVIDENCE` |
| --- | --- | --- |
| Utf8String | Extent `0x68`; pointer `+0`, capacity `+8`, bytes-used `+0x10`, cached character count `+0x18`, validity/inline bytes `+0x20/+0x21`, inline buffer `+0x22` of length 64. Constructor `0x14001DB80`; length leaf `0x14001CCC0` returns unsigned `used - 1`, including wraparound. | `utf8-initial-x64.json`, `utf8-constructors-x64.json`, `utf8-preflight-acceptance.md` |
| Local character | Dedicated pointer slot `0x1415F5A68`, local entity ID `0x1415F5A60`. Spawn `0x140CBE0D0` compares identity before calling setter `0x1409F0DB0`; removal/clear erase the slot. Allocation stride `0x27B0`. | `x64-local-player-confirmation.json`, `x64-character-manager.json`, `x64-character-ctor.json` |
| Character values | Name `+0x30[64]`, entity `+0x74:u32`, kind `+0x8A:u8`, online status `+0x1B0:u8`, job/level `+0x14D8/+0x14D9:u8`, HP/max HP `+0x14E0/+0x14E4:u32`. Named Lua getters corroborate job/level; spawn application and Sapphire packet meanings corroborate the rest. | `x64-apply-spawn.json`, `x64-lua-field-access.json`, `x64-character-fields.json` |
| Shell dispatch | Constructor `0x140C5CB40`, dispatcher `0x140C5CBF0`, caller `0x1409E7860`; readable shell prefix `0x40`. Signed results include `-2` ordinary text, `-1` unknown command and `0` handled. | `x64-shell-confirmation.json`, `x64-shell-map-layout.json`, `x64-shell-command-module-constructor.json` |
| Framework | Singleton slot `0x1415E9400`; allocation `0x2D48`; vtable `0x1411E3380`, slot 4 → `0x140015970`, byte return in AL. UI owner at `+0x2C00`; frame counter `+0x1788`. | `x64-framework-allocation-shell-caller.json`, `x64-framework-vtable.json`, `x64-framework-ui-path.json` |
| Login | Framework `+0x2C00` → UIModule; UIModule `+0x88F98` embeds AgentModule, whose `+0x18` points to AgentLobby. Lobby extent `0x9F30`, UI backpointer `+8`, vtable `0x14126B2E0`, login byte `+0x9EE9`. | `x64-lobby-login-path.json`, `x64-lobby-callback-registration.json`, `x64-lobby-constructor.json` |
| GameMain | Global receiver `0x1415F61F0`, readable prefix `0xAB8`. Load state `+0xA64`, territory `+0xA6C`, transition territory `+0xA80`; update `0x1402B3E10`, teardown `0x1402B4860`. | `x64-gamemain-anchors.json`, `x64-gamemain-name.json` |

The lobby login callback `0x1407C0F20` receives `AgentLobby+0x28` and writes
receiver `+0x9EC1`; logout `0x1407C0F30` receives `+0x20` and clears the word at
receiver `+0x9EC8`. Both reach the same login byte. This established why player
pointer absence is not logout: login can precede player creation, and territory
transitions can temporarily remove the character.

### Additional Richpresence observations

| Observation | Recovery and publication rule | Main evidence files |
| --- | --- | --- |
| FC tag | `0x14002E7C0` copies DWORD+WORD from character `+0x14B8` and appends NUL. Store six native bytes and a separate terminator, not a guessed larger string. | `richpresence-gaps-x64-fctag.json`, `*-fctag-xrefs.json` |
| True content ID | PlayerStatus global `0x1417A3B20`; received byte `+0`, entity `+0x54:u32`, content ID `+0x58:u64`. Receive `0x14057E9B0`; initialize `0x140537280`. Require received==1, matching local entity and nonzero ID. The spawn packet's 32-bit ContentId is not this value. | `richpresence-gaps-x64-playerstatus.json`, `*-playerstatus-methods.json`, `*-status-init-public-update.json` |
| World | StartGameLogin `0x14087E250` writes selected identity/world through Framework's embedded config at `+0x10`. UInt config indices 9/10 are content-ID low/high words, 11 is world. Publish only when this identity agrees with received PlayerStatus. | `richpresence-gaps-x64-login-world-path.json`, `*-config-identity.json`, `*-config-accessors.json`, `*-config-count.json` |
| Config lookup | Config prefix `0xE8`: count `+0x14`, entries `+0x18`, four overrides `+0xC8/+0xD0/+0xD8/+0xE0`. Entry stride `0x38`, type `+0x18`, UInt `+0x20`. Getter `0x1400E0110` checks overrides in order; type 0 is unused, 2 is UInt. Bound depth/work/count and reject cycles, unreadable precedence and wrong nonzero union arms. | `richpresence-gaps-x64-config-accessors.json`, `*-config-base-init.json`, `*-config-count.json` |
| Map | GameMain `+0xA88:u32`; `0x1402B3C60` copies TerritoryType row `+34`. Map changes during loading; the sampler rechecks territory/map/load-state consistency. | `richpresence-gaps-x64-gamemain-small.json`, `*-map-permission.json`, `*-reset-instance-map.json` |
| Party count | Party global `0x1415BA4C0`, count `+0x331C:u8`. Getter `0x1409DB0A0` bounds by count and uses member stride `0x220`. Initialize `0x1409DB770` clears count and initializes eight members plus sixteen alliance members. Publish count only in 0..=8. | `richpresence-gaps-x64-party-accessors.json`, `*-party-reset.json`, `*-party-xrefs.json` |
| Housing | Singleton pointer slot `0x1417C38D8`; outdoor/indoor pointers `+8/+0x10`. Territory LandId `+0x8FD0:u64`; constructors initialize it to all ones. `GetCurrentStreet` equivalent `0x1405DE990` uses bits 16..21; territory getter `0x1405DAA10` uses bits 32..47. Preserve outdoor precedence, reject sentinel/changed pointers and loading observations; zero-based ward 0 is valid. | `richpresence-gaps-x64-housing-landid.json`, `*-housing-accessors.json`, `*-housing-writers.json` |
| Public instance | Global `0x1417A4608`, index `+0x18:u32`. Set/Get/IsPublicInstance at `0x140542F60/70/80`; Packet::Order case 909 supplies updates. UI initialization does not clear the index. Readability alone cannot establish freshness. | `richpresence-gaps-x64-public-callers.json`, `*-instance-setter-bytes.json`, `*-instance-index-status-reset.json` |

Public-instance publication therefore requires a witnessed value change within
one continuously sampled loaded content-ID/territory/map epoch. Missing reads,
loading, logout and identity/epoch changes reset that evidence. A same-valued
network update is indistinguishable from stale storage when polling, so it
remains unknown after reset. To improve this, recover an authoritative update
event or sequence; removing the freshness check would not solve the ambiguity.

### Conditions: recover meanings, not just byte locations

The ConditionManager begins with **80 bytes** at `0x1417A2790`; a timer starts
at `+0x50`. Lua IsCondition `0x14062E950`, setter `0x140501070` and network
application `0x140CBFF50` corroborate the bound. ErrorLog `0x1405011E0` selects
`LogMessage[4500 + ordinal]`, giving a bridge from bytes to genuine resource text.

| Historical ordinal | Evidence | Canonical presence ordinal |
| ---: | --- | ---: |
| 26 | LogMessage 4526: bound by duty | 34 |
| 27 | 4527: occupied; scene task `0x140651E70` sets it under cutscene flag `0x400` | 35 |
| 50 | 4550: watching a cutscene | 58 |
| 70 | 4570: watching a cutscene | 78 |
| 35 | 4535: fishing — explicitly excluded from cutscene mapping | — |

See `richpresence-gaps-x64-condition-logs.json`, `*-cutscene27.json`,
`richpresence-gaps-ps3-condition-setters.json` and the resource-witness output.
The modern 112-byte set is not established. Presence ABI 1.4 adds duty/cutscene
subset-knownness bits without changing the 336-byte body; unmarked zero bytes
remain unknown. The full `ffxiv.condition` capability is consequently absent.

## 4. Obtaining and interpreting the sheets

We read the **actual archive** with the community `ironworks` reader, pinned to
`0.4.1` in `scripts/ffxiv-33/probe/Cargo.toml`. The `presence` binary dumps
headers/pages and requested rows; `loading` extracts the texture resources.
These are offline Linux utilities. Their Linux execution is not a substitute
for the Windows compilation/execution gates for the runtime.

The probe takes the installation directory containing `game/`, **not** the
`game/` directory itself. An early capture failed at that distinction. In
contrast, the installed-data Windows test takes the actual `game/` root.

Example fresh capture, after building the existing probe with its cached inputs:

```sh
CARGO_TARGET_DIR="$RECOVERY/cargo-target" CARGO_INCREMENTAL=0 \
  cargo build --manifest-path scripts/ffxiv-33/probe/Cargo.toml \
  --bin presence --target x86_64-unknown-linux-gnu --offline --locked

"$RECOVERY/cargo-target/x86_64-unknown-linux-gnu/debug/presence" \
  "$INSTALL" "$RECOVERY/presence-sheet-resources-NEXT" \
  TerritoryType:132 TerritoryType:418 World:23 World:67 \
  WorldDCGroupType:3 WorldDCGroupType:6 ClassJob:19 \
  OnlineStatus:0 OnlineStatus:17 PlaceName:52 PlaceName:2300
```

`richpresence-gaps-six-sheets-03/command.json` records the accepted invocation.
The native archive lacks a modern `LoadingImage` sheet; it also uses different
physical column layouts. We independently decoded EXH/EXDF headers, fixed-row
sizes, kinds, offsets, string storage and joins in Python rather than trusting a
modern generated row type. Sapphire's structs supplied names to verify against
these bytes and client consumers.

| Sheet | Fixed bytes / columns | Selected physical semantics |
| --- | --- | --- |
| TerritoryType | 56 / 29 | name ordinal 0; Region 3 at offset 28; PlaceName join 5 at offset 32; Map 6 at offset 34 |
| PlaceName | 24 / 10 | display name ordinal 0 |
| ClassJob | 96 / 43 | name 0, abbreviation 1 |
| OnlineStatus | 12 / 4 | name 2; status 0 is known-empty, 17 is AFK |
| World | 8 / 4 | name 0, data-center link 2 |
| WorldDCGroupType | 4 / 1 | name 0 |

Positive witnesses include 132→52→New Gridania (map 2),
418→2300→Foundation (map 218), 23→Asura→3→Mana,
67→Shiva→6→Chaos, and job 19→paladin/PLD.
Territory/World/DC are neutral-language resources; the selected text pages are
English. Retain both header and actual page bytes, including language suffixes.

To recheck the accepted captures without extracting again:

```sh
python3 scripts/ffxiv-33/verify-presence-resources.py \
  "$RECOVERY/presence-sheet-resources-06" \
  "$RECOVERY/condition-sheet-resources-01"
```

The accepted `richpresence-gaps-resource-witness-01/stdout.log` contains resource
hashes and condition-message text. `scripts/ffxiv-33/presence-schema.json` selects
hash-verified headers and semantic names. `emit-ffxiv-physical-sheet-schema.py`
emits 91 physical descriptors; unknown columns retain `unknown_N` names.

### Loading images: following the algorithm filled the missing field

We followed the PS3 `RaptureAtkModule::OpenLoading` and texture-loader relationship
into the x64 code. At `0x140051650`, the x64 caller fetches sheet 94 through
`0x1405C3380`; the actual `root.exl` identifies it as TerritoryType. It reads
Region at row `+0x1C`, selects an index, and forwards through `0x140173D00` to
texture loader `0x140172DD0`. That loader names eight concrete texture paths.

All eight textures were extracted and their 1920×1080 BC1 headers/hashes checked.
Exact filenames were matched to modern `LoadingImage.FileName` rows solely to
normalize the existing Richpresence `li_N` identifiers:

`22→2, 23→3, 24→4, 25→5, 26→6, 497→7, 498→8, default→1`.

Thus New Gridania selects `li_3`, Foundation `li_5`. The modern data does not
prove a historical row layout. The full address/filename table and replay command
are in [loading-image recovery](ffxiv-33-loading-images.md).

Data ABI 1.2 publishes this as derived ordinal `0x80000000`, with
`AN_FFXIV_FIELD_DERIVED` on both descriptor and value. Physical ordinal 7 remains
ExclusiveType. Richpresence negotiates semantic names/kinds/flags with opaque
schema identities; no 3.3 branch or missing-image exception is needed.

## 5. From recovered C# to generated Rust

The declarations were written in the mutable FCS copy using the existing
`GenerateInterop`, explicit `StructLayout`, `FieldOffset`, fixed-array,
`StaticAddress` and `VirtualFunction` mechanisms. No generated Rust offsets were
hand-edited. The selected manifest hashes every source file and records the
upstream tooling commit and target executable digest.

The initial preflight used only the real recovered Utf8String ByteLength path.
Its independent C fixture checked offset/extent and instrumented native calls.
Windows/Wine execution covered `used=1,2,64,65,0,UINT64_MAX` and rejected null,
stale, wrong-profile and closed-admission calls without invoking C. A later small
PlayerStatus/UTF-8 preflight preceded the expanded full emission.

The generator's recovered-source mode uses the existing C# source generators,
layout oracle and Rust emitter; excluded upstream API files remain inventory.
The accepted full capture has thirteen selected source files, 71 types,
386 members, 14 generated and 70 unsupported members. Its binding set has
eleven entries: two direct, one virtual and eight static routes.

Exact build inputs are in `generator-build-07/command.json`. That build reused
`/tmp/opencode/phase4/generator-obj/` for both absolute MSBuild intermediate and
extensions paths, output `$RECOVERY/generator-07/`, `NUGET_PACKAGES=$HOME/.nuget/packages`
and `DOTNET_CLI_HOME=$HOME`. Reuse `--no-restore` only while matching assets exist.

For a new source manifest and fresh destination:

```sh
python3 "$RECOVERY/run-evidence.py" --name new-recovered-capture-01 \
  --cwd "$ROOT" --hash "$NEW_INPUT" -- \
  dotnet "$RECOVERY/generator-07/ffxiv-api-gen.dll" \
  --clone "$FCS" --recovered-source-manifest "$NEW_INPUT" \
  --output "$NEW_CANDIDATE" --emit --skip-rust-check
```

`--skip-rust-check` only separates emission from the subsequent Windows gate.
The accepted full candidate was compiled with `CARGO_INCREMENTAL=0`,
`CARGO_TARGET_DIR=$RECOVERY/cargo-target`, and
`RUSTFLAGS="-L native=$RECOVERY/fixtures"`; independent C archives were linked
into genuine Rust test bodies. See `richpresence-full-build-01/command.json` and
`richpresence-full-{player,utf8}-wine-01/` for exact commands and call markers.
Test executable hashes/names can change; obtain them from Cargo's JSON artifacts.

`tools/ffxiv-api-validation/stage_recovered_family.py` verifies the accepted
IR/source/binding/inventory hashes, rewrites only the native namespace, and emits
`provenance.json`. It intentionally pins the current candidate: a new recovered
family requires reviewed pin updates, not bypassing mismatches. Check current
promotion with:

```sh
python3 tools/ffxiv-api-validation/stage_recovered_family.py \
  --candidate "$RECOVERY/richpresence-full-01" \
  --output andromeda-ffxiv-api/src/native/recovered33 --check

python3 scripts/emit-ffxiv-physical-sheet-schema.py \
  --manifest scripts/ffxiv-33/presence-schema.json \
  --resources "$RECOVERY/presence-sheet-resources-06" \
  --output andromeda-adapter-ffxiv/src/sheet_schema/recovered33.rs --check
```

## 6. Signatures, runtime integration and verification

### Route verification

After function identity was established, instruction anchors were checked for a
unique match and correct relative target. GameMain and PlayerStatus had similar
thunks; the accepted patterns retain exact-build call displacements to remove
ambiguity. These are exact-build signatures, not evidence of cross-version reuse.

```sh
python3 "$RECOVERY/verify-presence-anchors.py" \
  "$GAME/ffxiv_dx11.exe" "$FCS/research/ffxiv-33"
```

`richpresence-gaps-anchors-01` rejected an ambiguous PlayerStatus pattern;
`-02` passed all eight static anchors. The production Windows test then resolved
all ten instruction signatures and eight static routes from the exact mapped
EXE, without calling game routines.

Search exact PE **`.text`**, using VirtualAddress and VirtualSize, not all
readable spans or the rounded mapped extent. This image has a separate
execute-only `text` section; strict whole-image reads fail there. An intermediate
readable-span workaround was superseded. Explicit module scans still cover the
whole image strictly; text/module caches remain distinct.

### Integrated code map

| Path under the checkout | Responsibility |
| --- | --- |
| `andromeda-ffxiv-api/src/native/recovered33/` | Promoted generated family and provenance |
| `andromeda-adapter-ffxiv/src/profiles/recovered33.rs` | Compiled native artifact identities |
| `andromeda-adapter-ffxiv/src/profiles/builds/v2016_07_05.rs` | Exact executable/version, consumer and independent sheet selection |
| `andromeda-adapter-ffxiv/src/recovered33/native{.rs,/config.rs,/observations.rs}` | Bounded copied observations and identity checks |
| `andromeda-adapter-ffxiv/src/recovered33/instance.rs` | Public-instance freshness |
| `andromeda-adapter-ffxiv/src/events/recovered33.rs` | Typed byte-return Framework hook and shared publication |
| `andromeda-adapter-ffxiv/src/chat/families.rs` | Typed chat-family adapters sharing command policy |
| `andromeda-adapter-ffxiv/src/sheet_families.rs`, `sheet_data_encode.rs` | Schema selection and physical/derived encoding |
| `andromeda-ffxiv-api/src/{presence_state,data_abi}.rs` and `include/` | Rust/C copied ABI contracts |
| `plugins/richpresence/plugin/src/data_client.rs`, `mapping.rs` | Semantic metadata negotiation and knownness consumption |

The recovered and pinned native types remain distinct. Hooks use each family's
generated exact function type; there are no cross-family function-pointer casts.
The new data feeds shared services. Unknown or inconsistent values remain
unknown, and unsupported capabilities are omitted.

### Evidence levels and accepted gates

Each archived command directory contains `command.json`, `result.json`,
`stdout.log` and `stderr.log`. The wrapper records CWD, selected environment,
exit and requested before/after hashes. `richpresence-runtime-acceptance.json`
binds **31 accepted gates** and retained failures to raw evidence and staging.
It reports the state at that gate; its pending-live text predates the later user
confirmation at the top of this document.

- Generated full candidate: genuine PlayerStatus and UTF-8 C/Rust execution.
- Adapter suite: **229 passed, 34 ignored**; positive/rejection cases cover
  config/identity, conditions, housing, party, instance resets and ABI publication.
- Richpresence: **57 plugin + 11 core tests**; semantic metadata, unknowns,
  restored cutscene policy and territory retention.
- Native hooks: independent C DLL through actual MinHook for both chat families
  and recovered Framework, each in a fresh Wine process.
- Captured sheets: six real sheets, joins, eight image examples and mutated
  physical-schema rejection.
- Installed data: `richpresence-installed-sheets-proton-02`, six sheets,
  ten rows, four joins and two images in the existing Proton prefix.
- Public ABI: two data and two presence Rust tests under Wine, plus independent
  Windows C11 compile-time offset/size/flag/version checks.
- Windows workspace/payload/plugin builds, formatting, architecture and graph
  isolation checks pass. Ignored/skipped tests do not count as execution.

The full exact run list is in the verification record. Reuse unchanged evidence;
rerun the relevant gates when sources, inputs or claimed behavior change.
Initial fixture failures (old minor versions/binding counts, a changed condition
type and duplicate-descriptor classification) are preserved, not erased.
The first installed-data run printed a stale four-sheet marker; `-02` corrects
the marker and expands real row checks. An environment supplement explicitly
reconstructs five omitted `ANDROMEDA_*` assignments from original commands;
the wrapper now captures those variables directly.

### Live observations and Proton details

Before hook integration, `$RECOVERY/live/read_only_probe.c` verified the image
hash and loaded route bytes, then sampled through query/read-only process access.
A 6,000-sample run observed login→logout→login→logout and the interval where
lobby login was true while the player was absent. A later fresh capture showed
territory 132 after the user's relogin. These reads were non-atomic; frame and
pointer consistency were logged. See `live-read-only-acceptance.md`.

The observer helper enters the existing client's user/mount namespace with
`nsenter`, uses its Proton runtime/prefix and a whitelisted environment. Do not
reuse old PIDs or process-private loader/socket variables. Standalone installed
data tests used `/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/files/bin/wine`;
ordinary independent fixtures used `/home/mimi/.wine`.

Live integration exposed two issues outside layout recovery: instruction scans
needed `.text`, and plugin-store ancestor validation rejected Proton's normal
`C:\users\steamuser` symlink. Both were corrected without weakening descendant
package-path checks. The synthetic “Managed plugin selection” row was replaced
by a separate discovery diagnostic. Earlier live acceptance followed those fixes;
the latest confirmation followed the expanded data integration.

## 7. Current identities, preservation and remaining work

| Artifact | SHA-256 |
| --- | --- |
| Native IR | `0def465b6bfafe327cb81c767af439b1c87622db4a2edb4dd296f368c4231162` |
| Source specification | `8e698406c16965b176ebb0aa75b9e311e88e515d1358079b2607356298f71515` |
| Binding manifest | `636ac77af15759050b31c5a00741a94eed594f22ecfb8d53223c2ac71e396077` |
| Namespace-staged native source | `c2c06fdebe7293bb0aec1f5e9e8af4262be9a61b42de60f2d89c7c086b6322b5` |
| Sheet schema | `a7593590045cf21cac5f8e502002aaee416ae3ace9dde1c92d166e79d946a6ca` |
| `recovered-33-05/ledger.json` | `c0b857f074f6f02ad4c5d1fcfbea6cff2c8aac2485806bb5048d551096387c14` |
| Runtime acceptance JSON | `9205d9cececed341be03b5d1801803ac329649887d94656841640aac621cbb71` |

The native profile ID is `0x0def_465b_6bfa_fe32`. The staged ledger records
9,765 source/recovery-input hashes and the exact DLLs. Documentation written
after staging, including this handoff, naturally postdates that inventory.

At staging, the user-managed installed payload symlink pointed exactly to
`$ROOT/target/x86_64-pc-windows-gnu/debug/andromeda.dll`; rebuilding updated its
resolved bytes. The installed differing Richpresence DLL, manifest and config
were preserved. The new plugin and `plugin.json` were stage-only; the installed
manifest filename is `richpresence.json`. Inspect the actual installation before
future deployment rather than treating pre-confirmation hashes as current.

`stage-integration.py` has an installing default. Use **`--stage-only`** for a
new evidence snapshot. Its `--previous-stage` option requires unchanged plugin
build inputs, so it is inappropriate when intentionally changing Richpresence.
`live/launch_staged_33.py` still references `recovered-33-04` and checks historical
observed installation hashes; review its stage/context before reusing it. It is
not a current turnkey launcher for `-05`. Private launch context must come from
a fresh Sapphire session, not fabricated or copied expired arguments.

Remaining recovery boundaries:

- Complete historical condition semantics are not mapped; only four presence
  meanings are established.
- Same-valued public-instance updates cannot establish polling freshness.
- Prefix declarations do not claim complete native objects.
- Native C dispatch, general condition delivery, object lifecycle, interception,
  enriched chat and notifications are not promoted for this family.
- The latest user confirmation is broad live acceptance. It does not expand the
  exact field-by-field transition evidence in the archived runs.

Historical files such as `presence-layout-findings.md`, `presence-sheet-findings.md`,
`recovered-33-acceptance.md` and the mutable source README describe earlier
milestones. Their “not yet recovered,” four-sheet and eight-source statements
are superseded by this handoff and the full runtime verification section. Keep
those records as history. The thirteen-source/six-sheet state is the integrated
baseline; newer native recovery continues from the linked party candidate.
