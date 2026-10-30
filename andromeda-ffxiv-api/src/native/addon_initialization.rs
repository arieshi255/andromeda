//! Generated source-derived static-table data; frozen callable metadata is unchanged.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]
use crate::native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention,
  FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, RelativeFollow, Signature,
  StaticIndirection, StaticRoute, ValueCarrier
};
pub struct Binding_b7d2467b214c;
pub const ID_b7d2467b214c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "StaticVirtualTablePointer",
  "P:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.StaticVirtualTablePointer"
);
pub const ABI_b7d2467b214c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0x84, 0x43, 0xf8, 0x48, 0xf9, 0x1f, 0x7b, 0xac, 0x10, 0x4f, 0x16, 0x49, 0x36, 0x3c, 0x10, 0x72, 0xe5, 0xdc,
  0x42, 0xca, 0x5f, 0x9b, 0x5d, 0x17, 0x08, 0x68, 0x09, 0x84, 0x7e, 0x04, 0x88
]);
pub static LAYOUT_b7d2467b214c: LayoutContract = LayoutContract::new(2839655740623523222u64, 592u32, 8u32, 592u32)
  .with_fields(&[
    FieldContract::new(0, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(8, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(16, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(24, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(32, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(40, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(48, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(56, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(64, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(72, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(80, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(88, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(96, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(104, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(112, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(120, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(128, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(136, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(144, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(160, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(176, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(184, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(192, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(216, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(240, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(248, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(256, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(280, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(296, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(328, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(336, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(344, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(352, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(368, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(376, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(392, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(408, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(416, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(432, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(448, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(456, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(472, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(480, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(488, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(496, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(504, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(528, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(536, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(552, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(568, 8, 8, 8, FieldKind::Pointer)
  ]);
pub const SPEC_b7d2467b214c: BindingSpec = BindingSpec::new(
  ID_b7d2467b214c,
  BindingKind::Static,
  ABI_b7d2467b214c,
  LAYOUT_b7d2467b214c
);
impl Binding for Binding_b7d2467b214c {
  const SPEC: BindingSpec = SPEC_b7d2467b214c;
}
pub static ENTRY_b7d2467b214c: BindingEntry = BindingEntry::new(
  ID_b7d2467b214c,
  ABI_b7d2467b214c,
  LAYOUT_b7d2467b214c,
  BindingRoute::Static(StaticRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[
        0x48, 0x8d, 0x05, 0, 0, 0, 0, 0x48, 0x8b, 0xd9, 0x48, 0x89, 0x01, 0x33, 0xed, 0x48, 0x8b, 0x89, 0, 0, 0, 0,
        0x8b, 0xf2
      ],
      &[
        255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255
      ]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3] }),
    indirection: StaticIndirection::Address,
    length: 592
  })
);
pub static ADDON_INITIALIZATION_ENTRIES: &[BindingEntry] = &[ENTRY_b7d2467b214c];
