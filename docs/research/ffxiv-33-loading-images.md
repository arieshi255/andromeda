# FFXIV 3.3 loading-image selection

For executable SHA-256
`d818584c782bbe3cacbc2b306391e6f3246bc3065c517a3324784e49d572ba12`
and archive `2016.07.05.0000.0001`, the loading background is selected by:

1. `RaptureAtkModule::OpenLoading` equivalent at **`0x140051650`** receives a
   territory ID and calls `0x1405c3380`.
2. That getter reads sheet **94**, identified as **`TerritoryType`** by the
   exact archive's `root.exl`.
3. The caller reads a UInt16 at row offset **`0x1c`**, physical ordinal **3**:
   **Region**, a `PlaceName` row ID. A hard-coded switch chooses a native image
   index; zero/missing territory or an unlisted region selects index 5.
4. `0x140173d00` forwards the index to the texture loader **`0x140172dd0`**,
   which selects a literal resource under `common/graphics/texture/`.

| Region | Native index | Texture basename | Equivalent `li_N` |
| --- | ---: | --- | --- |
| 22 — La Noscea | 1 | `-nowloading_base01.tex` | `li_2` |
| 23 — The Black Shroud | 0 | `-nowloading_base.tex` | `li_3` |
| 24 — Thanalan | 2 | `-nowloading_base02.tex` | `li_4` |
| 25 — Coerthas | 3 | `-nowloading_base03.tex` | `li_5` |
| 26 — Mor Dhona | 4 | `-nowloading_base04.tex` | `li_6` |
| 497 — Abalathia's Spine | 6 | `-nowloading_base06.tex` | `li_7` |
| 498 — Dravania | 7 | `-nowloading_base07.tex` | `li_8` |
| Other/default | 5 | `-nowloading_base05.tex` | `li_1` |

The `li_N` identities are normalized by matching the exact filenames to the
modern `LoadingImage.FileName` rows. They are **not** physical 3.3 row links.
In particular, Foundation (territory 418) has region 25 in this archive and
selects `li_5`; New Gridania (132) has region 23 and selects `li_3`.

The PS3 2.3 symbolized `RaptureAtkModule::OpenLoading` at `0x231860` and
`Release::LoadNowLoadingResourceInner` at `0xb8deac` corroborate the relationship
and the original six image names. The Windows x64 functions independently
establish the two Heavensward additions and exact offsets.

## Reproduction and evidence

`scripts/ffxiv-33/loading-images.json` records the recovered selection and
filename normalization. `probe/src/bin/loading.rs` captures the eight genuine
textures read-only; all eight exist and have 1920×1080 BC1 headers.
`verify-loading-images.py` checks the physical region joins, all filenames,
normalized IDs and captured texture headers/hashes.

Evidence is under
`/home/mimi/Documents/Projects/ffxiv-3.3-native-layout/evidence/`:

- `richpresence-gaps-x64-loading-proof.json`: exact disassembly and pseudocode
  for selection, sheet getter and forwarding thunk.
- `richpresence-gaps-x64-loading-textures.json`: texture loader and its literal paths.
- `richpresence-gaps-ps3-loading-functions.json` and `*-loading-enums.json`:
  historical symbol/algorithm corroboration.
- `richpresence-gaps-loading-textures-01/`: actual archive capture.
- `richpresence-gaps-loading-modern-filenames-01/`: versioned public filename
  witness, used only for normalization, never as evidence of the historical layout.
- `richpresence-gaps-loading-path-witness-01/`: passing independent checks for
  eight territory examples, all eight texture files and filename normalization.

```sh
python3 scripts/ffxiv-33/verify-loading-images.py \
  "$RECOVERY/presence-sheet-resources-06" \
  "$RECOVERY/loading-texture-resources-01" \
  "$RECOVERY/evidence/richpresence-gaps-loading-modern-filenames-01/stdout.log"
```

The absence of a `LoadingImage` sheet in 3.3 does not mean loading images are
unavailable. The field is recoverable from `TerritoryType.Region` plus the
client’s selection algorithm. Physical ordinal 7 remains `ExclusiveType`.
