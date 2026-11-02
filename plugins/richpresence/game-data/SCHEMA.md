# Rich Presence Excel schema manifest

**Conclusion: all required Rich Presence sheets are enabled using Lumina's
offset/type ordering; runtime EXH mismatches fail closed.**

Authoritative compatibility target: `2026.09.01.0000.0000`,
`xivdev/EXDSchema@e773c41a90aed788cf4c1c48469fa85618ef01fb`.
Lumina pairing source: `NotAdam/Lumina.Excel@f79754d7659243cbc2b2a0d9ec55c66319aa42a9`.

EXH columns are not semantic order. For every sheet, the provider sorts the
raw header by `(row byte offset ascending, ColumnDataType enum value, original
ordinal)` exactly as `SchemaSourceConverter` does. Sorted position is the
semantic ordinal; decoded rows are reordered with the same permutation.

| Sheet | Count | Required semantic fields |
| --- | ---: | --- |
| World | 9 | Name 1 `string@4`; DataCenter 2 `uint8@8` |
| WorldDCGroupType | 5 | Name 0 `string@0` |
| ClassJob | 51 | Name 0 `string@0`; Abbreviation 1 `string@4` |
| PlaceName | 12 | Name 0 `string@0` |
| TerritoryType | 46 | Name 0 `string@0`; PlaceName 9 `uint16@32`; LoadingImage 17 `uint8@47` |
| OnlineStatus | 7 | Name 0 `string@0` |
| ContentFinderCondition | 99 | Name 0 `string@0`; Image 50 `uint32@80`; Icon 51 `uint32@84`; QueueMaxPlayers 64 `uint8@111`; ContentType 71 `uint8@118` |

`TerritoryType.PlaceName` is resolved as a row id through `PlaceName.Name`.
The full expected sorted layout, including every type/offset and raw ordinal,
is encoded in `src/lib.rs` from the proven `columns.yml` source; it is not a
handwritten subset. Mismatched counts, sorted types/offsets, or duplicate
offset/type pairs return `SchemaMismatch`; raw EXH file order itself is not
treated as semantic.

Sources:

- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/.github/columns.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/World.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/ClassJob.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/PlaceName.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/TerritoryType.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/OnlineStatus.yml
- https://raw.githubusercontent.com/xivdev/EXDSchema/e773c41a90aed788cf4c1c48469fa85618ef01fb/ContentFinderCondition.yml
- https://raw.githubusercontent.com/NotAdam/Lumina.Excel/f79754d7659243cbc2b2a0d9ec55c66319aa42a9/src/Lumina.Excel.Generator/SchemaSourceConverter.cs

Pinned hashes from the reviewed schema evidence: `columns.yml`
`c2ddbd3ba5fc7433777eaaafaa796f1098d2876056b30c5f8872960cb32c7081`, World.yml
`7d5bac679933a505f0235c8950cee8708e54a1ddf62c86f77ae645f4c0897453`,
ContentFinderCondition.yml
`c5b7418cff42b309a2227a8572bcf273ead2cb1a1bdbad29fa337a459c5e52ab`, and
SchemaSourceConverter.cs
`cf1936e3a96c67a813b329edb7f421d5a0a109586f1a29b79b6eb18f409705fd`.

Independent permuted EXH/EXD fixtures cover ContentFinderCondition semantic
reordering and TerritoryType → PlaceName cross-row resolution. Fixture hashes:

- `contentfinder.exh`: `b201b090a3102897c0559336f89ffe2b7ce249131baffb9933a12523824d0fb6`
- `contentfinder_181.exd`: `536ddc6c318a43d22a8b2fd33cda2a6d7bb3cee0ae7b28f32ec72b3e28622b3e`
- `territorytype.exh`: `b914375c95a42d2702b306a9ae994fc063f59e6cb9021e71dbd881aee9f9300b`
- `territorytype_128.exd`: `02e0d017623298e5cb1e3bdafbcf12e4ebb4d9d891c02473cb40971fcf9307ed`
- `placename.exh`: `f788e94b62ddc2f3f19a726264c9eb21ad612424903bcfdf7cb2110fdcff2a6e`
- `placename_22.exd`: `2d25ffd336dbd82539aaf1c60dd9acd4a207c7fa5b3ff4b06d06cfe859a1819e`
