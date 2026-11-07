# FFXIV 3.3 party layout and lookup recovery

Recovered after checkpoint **`bd5ee09`**, 2026-11-07. This is a verified
**research candidate** for the exact executable identified in the
[recovery handoff](ffxiv-33-data-recovery.md). The compiled runtime family still
uses `richpresence-full-01`; the new candidate is `party-full-01`.

## Findings

The mutable FFXIVClientStructs copy now contains `PartyMember.cs` and an expanded
`PartyPrefix.cs` under `research/ffxiv-33/`. The member has **22 declared fields**
within a proven **`0x220` stride**. Unrecovered bytes, including StatusManager
storage beginning at `+0x88`, remain opaque. This does not establish the complete
semantic object or its native alignment.

| Member offset | Declaration | Evidence |
| --- | --- | --- |
| `0` | Flags, byte | Valid bit 1 setter `0x1409DB030`; position-valid bit 4 writer `0x140CC04D0`; level-sync bit 8 writer `0x140CC57F0` |
| `0x10/14/18` | Position X/Y/Z, float each | `0x140CC04D0` decodes three network UInt16 coordinates; initialization clears the three floats |
| `0x20/24` | EntityId / ParentEntityId, UInt32 | Packet writer `0x140CC57F0`; lookup comparisons and sentinel initialization |
| `0x28` | ContentId, UInt64 | Full qword write and lookup `0x1409DB150`; PS3 name is CharaId |
| `0x30` | Name, 64 bytes | `strncpy_s` destination capacity 64, maximum copy 63 in `0x140CC57F0` |
| `0x70/71/72/73` | Sex / ClassJob / Role / Level, byte each | Packet writer and historical packet member meanings |
| `0x74/78` | CurrentHp / MaxHp, UInt32 | Party packet writer and independent status update `0x140CBFBD0` |
| `0x7C/7E/80` | CurrentMp / MaxMp / Tp, UInt16 | Both writers above, distinct from the wider character fields |
| `0x82` | TerritoryTypeId, UInt16 | Packet writer; territory comparisons in `0x140546CC0` and `0x14062A670` |
| `0x84/85` | ObjectKind / BuddyCommand, byte each | Packet writer and historical packet meanings |
| `0x208` | CharacterIndex, UInt32 | `0x1409DB410` validates cache `<100`, non-null character and matching entity; otherwise looks up and refreshes |
| `0x20C` | PetEntityId, UInt32 | Packet writer; initializer stores `0xE0000000` |

Party's prefix expands from `0x331D` to a declared **`0x3320`**, including model
padding. It contains eight members at `+0`, sixteen alliance members at `+0x1100`,
PartyId at `+0x3308:u64`, ChatChannelId at `+0x3310:u64`, LeaderIndex at
`+0x3318:i32`, MemberCount at `+0x331C:u8`, and IsAlliance at `+0x331E:u8`.
This remains a prefix, not `sizeof(Party)`.

### Four new native bindings

| Function | Exact x64 entry | Behavior |
| --- | --- | --- |
| GetMemberFromIndex(int) | `0x1409DB0A0` | Signed index must be nonnegative and below count; returns `this + index*0x220` |
| GetMemberFromEntityId(uint) | `0x1409DB050` | Rejects `0xE0000000`; scans count entries comparing UInt32 |
| GetMemberFromCharaId(ulong) | `0x1409DB150` | Scans count entries comparing all 64 bits; zero is not specially rejected |
| GetAllianceMemberFromIndex(int) | `0x1409DB190` | Unsigned comparison rejects outside 0..15; returns `this + (index+8)*0x220` |

These return **storage pointers**, not validated member observations. Party
lookups trust count, so callers must establish `count <= 8` and receiver lifetime.
They do not check the member valid bit. Alliance index lookup does not check
IsAlliance. Native direct-call wrappers rely on caller-owned live receivers;
their contracts do not promise receiver-memory readability checks.

`0x1409DB570` clears the valid bit of removed slots when shrinking count, retaining
identity/name storage. `0x1409DB770` initializes eight party and sixteen alliance
records, clears count, sets leader to -1, zeroes content IDs and sets entity,
parent and pet IDs to `0xE0000000`. `0x1409DB6C0` initializes alliance records when
alliance mode is disabled. A previously copied record remains readable after
these changes and must not be treated as a current membership observation.

## Recovery evidence

All paths below are relative to
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout` (`$RECOVERY`).

- `evidence/party-layout-ps3-symbols-02.json` and `*-ps3-methods-01.json`:
  named Party algorithms, including Initialize, lookups and GetCharacter. The
  first symbol query returned no matches because names were mangled; `-02`
  demangles them. PS3 flag bit positions are not imported into x64 declarations.
- `evidence/party-layout-x64-lookups-01.json`: complete bytes, disassembly and
  pseudocode for the four lookups and initialization.
- `evidence/party-layout-x64-lifecycle-01.json`: count shrink, alliance reset,
  position writer and related readers.
- `evidence/party-layout-x64-writers-01.json`: UpdateParty `0x140CC57F0`,
  transition caller `0x1405CB960` and independent status update `0x140CBFBD0`.
- `evidence/party-layout-x64-character-cache-01.json`: cached-character checks.
- Sapphire `src/common/Network/PacketDef/Zone/ServerZoneDef.h`, lines 2168–2213:
  PartyMember/UpdateParty/PartyPos packet meaning hints, matched to x64 writes.
  Its exact file hash is in the acceptance ledger. The oldest FCS revision
  `2523d470` contains no party declaration.

The copied IDBs were verified by path before analysis. Copy instance handles
were x64 `caf664787bf6` and PS3 `6ac09c88a4ec`; enumerate again when resuming.
Original databases were not edited.

The route witness verifies exact executable identity, unique `.text` matches and
byte equality between the four complete IDA function exports and the executable:

```sh
python3 scripts/ffxiv-33/verify-party-bindings.py \
  "$GAME/ffxiv_dx11.exe" \
  "$RECOVERY/FFXIVClientStructs/research/ffxiv-33/PartyPrefix.cs" \
  "$RECOVERY/evidence/party-layout-x64-lookups-01.json"
```

All four matched exactly once. Their lengths are 32, 66, 56 and 26 bytes,
respectively. This establishes routing and byte provenance, not game execution.

## Generation and Windows execution

The small `party-preflight-input-01.json` selects only PartyMember and PartyPrefix.
Generator build 07 emitted `party-preflight-01`. Its genuine generated wrappers
were compiled for Windows GNU and executed under Wine **before** broad emission.

The expanded `party-full-input-01.json` selects **14 sources** and emits
`party-full-01`: 82 captured types, 460 captured members and **15 native binding
records** (six direct, one virtual, eight static). All ten pre-existing non-Party
binding records are byte-for-byte equivalent as JSON values; Party's Instance
record changes its layout/readable extent and source metadata. The four direct
lookups are new. Capture coverage and Rust-emission counts measure different
things; inspect `coverage.json` and `emission-summary.json` for unsupported items.

Independent fixtures are checked in as:

- `scripts/ffxiv-33/party-fixture.c`: C11 offset/extent assertions, distinct field
  values, lookup implementation and call/receiver/argument counters.
- `scripts/ffxiv-33/recovered-party-fixture.rs`: copied views and calls through
  the actual emitted wrappers. Only routing is substituted with the C fixture;
  generated ABI/layout contracts are retained.

Both preflight and full-candidate execution entered and completed one real test:
**24 records × 22 fields**, **28 native fixture calls** (`8/6/7/7` by lookup),
and **20 rejected calls** with no additional native invocation. Cases include
negative/maximum indices, inactive storage, zero and same-low-word 64-bit IDs,
the entity sentinel, shrunk/empty count, disabled alliance, stable prior copies,
short byte views, null receiver, stale generation, wrong profile, missing
bindings and closed admission. The full candidate also passed the existing
PlayerStatus and UTF-8 tests, one observed body each.

Exact commands, environment, exits and diagnostics are archived under `evidence/`:

| Gate | Run directory |
| --- | --- |
| Exact-image routes | `party-layout-routes-02` |
| Small source capture | `party-preflight-capture-01` |
| Independent C compile/archive | `party-fixture-c-build-01`, `party-fixture-c-archive-01` |
| Small Windows compile/execution | `party-preflight-windows-build-02`, `party-preflight-wine-02` |
| Expanded capture/Windows compile | `party-full-capture-01`, `party-full-windows-build-01` |
| Expanded Wine execution | `party-full-{party,player,utf8}-wine-01` |
| Fixture format / architecture | `party-fixture-format-01`, `party-recovery-architecture-01` |
| Runtime baseline provenance | `party-baseline-family-check-01` |

Use each run's `command.json` for replay with fresh evidence/output names. Builds
reuse `$RECOVERY/cargo-target`, `CARGO_INCREMENTAL=0`,
`RUSTFLAGS="-L native=$RECOVERY/fixtures"`, the existing lockfile, `--offline`,
`--locked` and explicit `--target x86_64-pc-windows-gnu`. The Rust fixture is copied
to the candidate's `rust/tests/recovered_party.rs`; C is compiled with
`x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -O0`, then archived as
`libparty_fixture.a`. Wine uses `WINEPREFIX=/home/mimi/.wine WINEDEBUG=-all`.

Retained diagnostics:

- `party-preflight-wine-01` failed because the fixture incorrectly required
  admission during signature scanning. Direct-call preparation scans retained
  code before taking admission for invocation. The fixture was corrected;
  production code was not changed. Short receiver readability was also removed
  as an assumed rejection contract; short copied views are checked instead.
- Preflight compilation has an unused generated VirtualRoute import; the full
  candidate compiles without that warning.
- `party-recovery-format-01` reports workspace formatting differences in 22
  package-loader files. `party-format-baseline.json` proves every affected file
  is byte-identical to checkpoint `bd5ee09`. The new fixture's format check and
  the architecture guard pass. This is not a new workspace-format success claim.

## Frozen handoff and next step

`evidence/party-layout-acceptance-01.json` binds **14 accepted gates**, 130 input
hashes, 181 output hashes and three preserved full-candidate test executables.
`record-party-acceptance.py` records the checks and snapshot construction.

| Artifact | SHA-256 |
| --- | --- |
| Full IR | `772037d0351ab093e5055d63646b619e881bf82f8625e021711b97fa4d3cf8f1` |
| Source specification | `3e93b97a2caa8a1da9cb10335c7adfc2ad1647a7a2d9205e2aaed7dacc572ddf` |
| Binding manifest | `f1b50e8bedee7206174a020bb157983e24f2a8f5440205af4910a2a2ad174626` |
| Acceptance ledger | `e529a7d1e0f08e2ad647b9a0ea03abf6f11c4ea01b78bc55a97828d87bacaeac` |

`source-snapshots/richpresence-full-01/` preserves the previous thirteen selected
C# declarations with their original hashes. `source-snapshots/party-full-01/`
preserves the fourteen new declarations and manifest. The mutable source now
matches the party candidate, so use the earlier snapshot when replaying the
runtime baseline. Executables are retained in `party-full-01/artifacts/`; Cargo
can reuse the same artifact filename across different candidate directories.

The next bounded extension is the member's embedded StatusManager at `+0x88`,
starting from initializer `0x1409E5DC0` and status writer `0x1409E4D80`. For runtime
party publication, first establish coherent membership/validity/transition policy
and then perform explicit family promotion and runtime tests. The current result
establishes generated candidate compilation and controlled C/Rust ABI execution.
