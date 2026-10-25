# FFXIV Client Structs — Source Provenance Reference

Declaration owner: `andromeda-ffxiv-api/src/native/generated/`, composed by
`andromeda-ffxiv-api/src/native/mod.rs`; canonical `native/std` and `native/support` remain
separately owned. The gated `andromeda-adapter-ffxiv` consumes this API surface at runtime. This
pinned reference records provenance and the partial full-surface foundation.

Pinned, verified FFXIV client snapshot facts for the **gated FFXIV adapter** (read-only,
fixture-supported). This document is a *source-provenance and layout record* only. It does not
provide game-render integration, and it does not authorize any offsets, signatures, or binary
identity to be used before the adapter's exact-binary gate is satisfied.

## Status

- **Adapter model:** GATED. Runtime reads stay **live-disabled until an exact verified binary is
  supplied** by the user (module file + golden SHA-256, and/or matching `ffxivgame.ver`).
- A read-only clone is available at `.slim/clonedeps/repos/aers__FFXIVClientStructs`, recorded in
  `.slim/clonedeps.json`; it is pinned to the commit below for source verification.
- The promoted output is a partial full-surface native Rust declaration hierarchy, not wholesale C#
  source vendoring or complete API parity. The current foundation retains 191 rejected source types
  and 9,110 rejected source members plus helper, template, callable, and proof gaps. No claim is
  made here that native pointers can be safely dereferenced or that game activation is safe.
- All data below was read from upstream sources at the pinned commit, not inferred.

## Primary source & pinned commit

| Item | Value |
|---|---|
| Repository | `aers/FFXIVClientStructs` |
| Branch / ref | `main` |
| **Pinned commit SHA** | `cbc865fb8a24b434db4437daa565e024e4285f7b` |
| Commit date | `2026-10-23T04:20:01Z` ("Update Format") |
| Upstream assembly version | `7.57.0.$(GitCommits)` (build-derivative; **not** a game-patch label) |
| **Upstream `ida/data.yml` version** | `2026.10.16.0000.0000` (game-data build validated against these structs) |
| License | MIT — see THIRD_PARTY_NOTICES.md |

> Do not substitute or infer an FFXIV patch label from the assembly tag. The authoritative
> game-data key recorded here is `2026.10.16.0000.0000` from `ida/data.yml`.

## Implemented native API hierarchy

The promoted partial full-surface foundation is implemented under the separately owned native
wrapper at `andromeda-ffxiv-api/src/native/generated/`, with roots:

```text
application, client, common, component, havok, interop, shader, sqex, std
```

`native/mod.rs` registers these roots with relative paths so generated references retain their
`crate::native::<namespace>` shape. Canonical `native/std` composes generated STD declarations
without replacing the hand-written operational vector; canonical `native/support` is not copied.
The native wrapper separates unstable game layouts from the stable plugin C wire API and does not
change that ABI. This is a partial full-surface foundation, not the entire FFXIV API or a full
client port; no safe-native-dereference or live-game-activation claim is made.

The layout fixtures independently assert sizes, alignments, and offsets. Golden-byte reads use
`offset_of!`; a temporary one-byte layout shift made the golden test fail, and restoration returned
the positive result. These are offline layout checks, not live native game proof.

## Commit-pinned raw source URLs

Use the SHA-pinned form for reproducibility (replace `<SHA>` with
`cbc865fb8a24b434db4437daa565e024e4285f7b` in each path):

```
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/FFXIVClientStructs/FFXIV/Client/Game/Control/Control.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/FFXIVClientStructs/FFXIV/Client/Game/Character/Character.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/FFXIVClientStructs/FFXIV/Client/Game/Character/CharacterData.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/FFXIVClientStructs/FFXIV/Client/Game/Character/BattleChara.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/FFXIVClientStructs/FFXIV/Client/Game/Object/GameObject.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/InteropGenerator/Generator/InteropGenerator.Rendering.Inheritance.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/InteropGenerator/Models/StaticAddressInfo.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/InteropGenerator/Generator/InteropGenerator.Rendering.cs
https://raw.githubusercontent.com/aers/FFXIVClientStructs/<SHA>/ida/data.yml
```

## Root indirection: `Control::GetLocalPlayer`

From `FFXIVClientStructs/FFXIV/Client/Game/Control/Control.cs` (pinned):

```csharp
[StructLayout(LayoutKind.Explicit, Size = 0x76F0)]
public unsafe partial struct Control {
    [FieldOffset(0x7698)] public uint LocalPlayerEntityId;
    [FieldOffset(0x76A0)] public BattleChara* LocalPlayer;
}
[StaticAddress("48 8B 2D ?? ?? ?? ?? 75", 3, isPointer: true)]
public static partial BattleChara* GetLocalPlayer();
```

- Signature `48 8B 2D ?? ?? ?? ?? 75` is matched in module memory; the `?? ?? ?? ??` are the
  4-byte displacement at byte offset 3 (instruction length 7).
- `isPointer: true` (confirmed by `InteropGenerator/Models/StaticAddressInfo.cs` field `bool
  IsPointer` + `InteropGenerator/Generator/InteropGenerator.Rendering.cs`) means the accessor
  returns the **value stored at** the resolved slot — i.e. **one pointer dereference**. The slot
  value is the `BattleChara*`.
- Must be read via a discrete `ReadProcessMemory`-style copy of the pointed region, **not** an
  unsafe in-process deref. Cross-check identity via `Control.LocalPlayerEntityId` (`0x7698`) if
  needed.

## Inheritance-effective offsets (generator-resolved)

Generator algorithm (`InteropGenerator/Generator/InteropGenerator.Rendering.Inheritance.cs`):
inherited structs lay out **sequentially by each struct's `Size`** unless a nonzero `ParentOffset`
is present. No `[Inherits]` in `Character`/`BattleChara` sets a `ParentOffset`; the emitted
inherited field offset is `baseOffset + field.Offset`.

Chain and base layout (in a `BattleChara*` region):

```
BattleChara (Size 0x3810)          [Inherits<Character>]          base = 0x0
└─ Character (Size 0x2370)         [Inherits<GameObject>, Inherits<CharacterData>]
   ├─ GameObject  (Size 0x1A0)     base = 0x0
   └─ CharacterData (Size 0x50)    base = 0x1A0   (GameObject.Size)
```

Cross-check: `Character`'s own first field `MoveController @ 0x1F0` = `0x1A0 + 0x50` (GameObject +
CharacterData), confirming the sequential base layout.

### Full effective snapshot layout (absolute from `BattleChara*` base)

| Field | Effective offset | Type | Source field (raw offset shown relative to its struct) |
|---|---|---|---|
| Name | `0x30` | `FixedSizeArray64<byte>` (`isString:true`) | `GameObject._name` |
| EntityId | `0x78` | `uint` | `GameObject.EntityId` |
| Health | `0x1AC` | `uint` | `CharacterData.Health` (`0x0C` + base `0x1A0`) |
| MaxHealth | `0x1B0` | `uint` | `CharacterData.MaxHealth` (`0x10` + `0x1A0`) |
| Mana | `0x1B4` | `uint` | `CharacterData.Mana` (`0x14` + `0x1A0`) |
| MaxMana | `0x1B8` | `uint` | `CharacterData.MaxMana` (`0x18` + `0x1A0`) |
| ClassJob | `0x1CA` | `byte` | `CharacterData.ClassJob` (`0x2A` + `0x1A0`) |
| Level | `0x1CB` | `byte` | `CharacterData.Level` (`0x2B` + `0x1A0`) |
| ShieldValue | `0x1CE` | `byte` | `CharacterData.ShieldValue` (`0x2E` + `0x1A0`) |
| AccountId | `0x2350` | `ulong` | `Character.AccountId` |
| ContentId | `0x2358` | `ulong` | `Character.ContentId` |
| CurrentWorld | `0x2360` | `ushort` | `Character.CurrentWorld` |
| HomeWorld | `0x2362` | `ushort` | `Character.HomeWorld` |

`CharacterData` source (relative offsets), pinned:

```csharp
// FFXIV/Client/Game/Character/CharacterData.cs
[StructLayout(LayoutKind.Explicit, Size = 0x50)]
public unsafe partial struct CharacterData {
    [FieldOffset(0x0C)] public uint Health;
    [FieldOffset(0x10)] public uint MaxHealth;
    [FieldOffset(0x14)] public uint Mana;
    [FieldOffset(0x18)] public uint MaxMana;
    [FieldOffset(0x2A)] public byte ClassJob;
    [FieldOffset(0x2B)] public byte Level;
    [FieldOffset(0x2E)] public byte ShieldValue;
    [FieldOffset(0x30)] public byte OnlineStatus;
    [FieldOffset(0x38)] public GameObjectId CombatTaggerId;
}
```

## Corrections & explicit non-claims

- **No level cap is asserted.** Earlier drafts proposed a `Level<=90` sanity rail from stale
  knowledge; that is **retracted**. No invented maximum is encoded here. Any validation rail must
  come from the user's verified game-data inputs.
- **No binary identity (PE hash / SHA-256) is claimed.** Upstream identifies the executable only
  by filename `ffxiv_dx11.exe`; **no upstream hash allowlist exists**. The adapter stays
  gated/live-disabled until the user supplies an exact verified binary.
- **No offsets, signatures, or fingerprints beyond those quoted from the pinned commit are
  included.** Nothing here is invented.
- **Thread affinity is not asserted.** Fields are written during object-manager updates; a
  discrete snapshot may observe mid-update skew. Tag snapshot time and do not report partial
  coherence as authoritative.

## Fixture guidance (offline)

- Store a golden byte buffer simulating the read-only copy of the `BattleChara*` region laid out
  per the table above, tagged with build `2026.10.16.0000.0000` + pinned SHA.
- Validate the generator-resolved offsets (e.g. `CharacterData` base `0x1A0` => `Health 0x1AC`)
  against a freshly generated fixture before trusting the numbers at runtime.

## Attribution

Derived from `aers/FFXIVClientStructs` (MIT). Layout constants, effective offsets, sizes, and
signature masks above are derived from that MIT-licensed project. See `THIRD_PARTY_NOTICES.md`.

## Supersession of the former player placeholder

This provenance record describes the generated native Rust namespace only. It supersedes the
former game-player wire placeholder: its C header, table, snapshot projection, and SDK host
extension are retired and are not part of the canonical API. Generated `Control` and `GameObject`
types retain their pinned source identity and layout evidence without introducing a second C ABI.

The adapter owns exact-build admission and the validated
`native::support::NativeExecutionContext` used by generated call wrappers. The SDK is a thin
reexport facade and cannot be used to manufacture an unvalidated provider. The accepted coverage
freeze and generated membership are unchanged; this retirement removes only the obsolete
placeholder surface.

## Shell command hook reference (pinned source append)

The chat target uses the same pinned FFXIVClientStructs commit and is resolved
from the verified leased image; it is not a standalone game-version gate. The
source reference for the member-function shape is:

```text
https://raw.githubusercontent.com/aers/FFXIVClientStructs/cbc865fb8a24b434db4437daa565e024e4285f7b/FFXIVClientStructs/FFXIV/Component/Shell/ShellCommands.cs
```

The related native `Utf8String` layout and signature metadata are retained as
source evidence only. Runtime inspection copies the pinned `0x20`-byte header
and then a bounded `BufUsed` byte span through `ReadProcessMemory`; it does not
construct a Rust or C-string view over game memory.
