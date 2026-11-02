//! Isolated additive candidate metadata; never registered by the frozen profile.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use crate::native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention,
  DirectRoute, FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, RelativeFollow, Signature,
  StaticIndirection, StaticRoute, TargetDomain, ValueCarrier, VirtualRoute
};

pub struct Binding_158ec6b58020;
pub const ID_158ec6b58020: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "GroupManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager*"
);
pub const ABI_158ec6b58020: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x38, 0x74, 0xd0, 0x83, 0x5a, 0x59, 0x55, 0x04, 0xcf, 0x11, 0x45, 0xf3, 0x25, 0x3c, 0xaf, 0x54, 0x7b, 0xfb,
  0xcc, 0xb9, 0xd3, 0x82, 0x58, 0x54, 0xa2, 0x1f, 0xb8, 0x01, 0xe5, 0xc3, 0x79
]);
pub static LAYOUT_158ec6b58020: LayoutContract = LayoutContract::new(7493219371252347458u64, 65536u32, 1u32, 65536u32)
  .with_fields(&[
    FieldContract::new(0u32, 32u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(0u32, 32u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(32u32, 32752u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(32784u32, 32752u32, 1u32, 1u32, FieldKind::Bytes)
  ]);
pub const SPEC_158ec6b58020: BindingSpec = BindingSpec::new(
  ID_158ec6b58020,
  BindingKind::Static,
  ABI_158ec6b58020,
  LAYOUT_158ec6b58020
);
impl Binding for Binding_158ec6b58020 {
  const SPEC: BindingSpec = SPEC_158ec6b58020;
}
pub static ENTRY_158ec6b58020: BindingEntry = BindingEntry::new(
  ID_158ec6b58020,
  ABI_158ec6b58020,
  LAYOUT_158ec6b58020,
  BindingRoute::Static(StaticRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[0x33, 0xd2, 0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x33, 0xdb],
      &[0xff, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[5u16] }),
    indirection: StaticIndirection::Address,
    length: 65536u64
  })
);

pub struct Binding_64793a1c1e85;
pub const ID_64793a1c1e85: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "UIState",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.UIState.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.UIState*"
);
pub const ABI_64793a1c1e85: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x53, 0x06, 0x98, 0xf7, 0x8c, 0xe6, 0x62, 0xb7, 0x9e, 0x2c, 0x7d, 0x27, 0x93, 0x34, 0x44, 0x25, 0x25, 0x3c,
  0xf7, 0xc3, 0x11, 0xd2, 0xb0, 0x7a, 0xcd, 0xc3, 0xed, 0x9d, 0xbc, 0x0b, 0xf8
]);
pub static LAYOUT_64793a1c1e85: LayoutContract =
  LayoutContract::new(14765272245773156551u64, 107520u32, 1u32, 107520u32).with_fields(&[
    FieldContract::new(0u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(8u32, 264u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(272u32, 2312u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(2584u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(2592u32, 24u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(2616u32, 2344u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(4960u32, 48u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(5008u32, 672u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(5680u32, 88u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(5768u32, 32u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(5800u32, 2120u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(7920u32, 9212u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17132u32, 140u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17272u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17280u32, 184u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17464u32, 24u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17488u32, 72u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17560u32, 40u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17600u32, 120u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(17720u32, 1000u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(18720u32, 64u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(18784u32, 1760u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(20544u32, 1832u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(22376u32, 2880u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(25256u32, 224u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(25480u32, 824u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(26304u32, 18280u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(44584u32, 4096u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(48680u32, 1088u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(49768u32, 808u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(50576u32, 328u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(50904u32, 328u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(51232u32, 336u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(51568u32, 16416u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(67984u32, 736u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(68720u32, 16u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(68736u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(68744u32, 160u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(68904u32, 11304u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(80208u32, 120u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(80328u32, 96u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(80424u32, 176u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(80600u32, 104u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(80704u32, 496u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(81200u32, 40u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(81240u32, 6192u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(87432u32, 24u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(87456u32, 7232u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(94688u32, 760u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(95448u32, 40u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(95488u32, 56u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(95544u32, 10320u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(105864u32, 584u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106448u32, 2u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106450u32, 2u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106452u32, 12u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106464u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106472u32, 12u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106484u32, 92u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106576u32, 30u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106606u32, 38u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106644u32, 75u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106719u32, 12u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106731u32, 184u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106915u32, 61u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106976u32, 8u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(106984u32, 18u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107002u32, 4u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107006u32, 1u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107007u32, 1u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107008u32, 1u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107009u32, 2u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107011u32, 5u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107016u32, 497u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107513u32, 2u32, 1u32, 1u32, FieldKind::Bytes),
    FieldContract::new(107515u32, 5u32, 1u32, 1u32, FieldKind::Bytes)
  ]);
pub const SPEC_64793a1c1e85: BindingSpec = BindingSpec::new(
  ID_64793a1c1e85,
  BindingKind::Static,
  ABI_64793a1c1e85,
  LAYOUT_64793a1c1e85
);
impl Binding for Binding_64793a1c1e85 {
  const SPEC: BindingSpec = SPEC_64793a1c1e85;
}
pub static ENTRY_64793a1c1e85: BindingEntry = BindingEntry::new(
  ID_64793a1c1e85,
  ABI_64793a1c1e85,
  LAYOUT_64793a1c1e85,
  BindingRoute::Static(StaticRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x0d, 0x00, 0x00, 0x00, 0x00, 0x45, 0x33, 0xc0, 0xba, 0x00, 0x00, 0x00, 0x00, 0xe8, 0x00, 0x00,
        0x00, 0x00, 0x48, 0x8b, 0x0d, 0x00, 0x00, 0x00, 0x00, 0xba
      ],
      &[
        0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Address,
    length: 107520u64
  })
);

pub static CANDIDATE_ENTRIES: &[BindingEntry] = &[ENTRY_158ec6b58020, ENTRY_64793a1c1e85];
