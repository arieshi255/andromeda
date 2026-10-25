#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_303763dab2c0;
pub const ID_303763dab2c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop*"
);
pub const ABI_303763dab2c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0xd4, 0xd5, 0xd2, 0x3f, 0x7d, 0xd1, 0xf9, 0xaa, 0x3d, 0x3e, 0x47, 0x76, 0x75, 0x94, 0xdd, 0xf1, 0x0d, 0xbc,
  0x30, 0xd0, 0x5e, 0x9e, 0x03, 0x72, 0x8c, 0x73, 0xe7, 0x3d, 0x9f, 0xf5, 0xc5
]);
pub const SPEC_303763dab2c0: BindingSpec = BindingSpec::new(
  ID_303763dab2c0,
  BindingKind::Direct,
  ABI_303763dab2c0,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_303763dab2c0 {
  const SPEC: BindingSpec = SPEC_303763dab2c0;
}

pub struct Binding_80127e0248ec;
pub const ID_80127e0248ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "DetachTooltip",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.DetachTooltip"
);
pub const ABI_80127e0248ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x37, 0x6f, 0x9f, 0x64, 0x1c, 0x2a, 0x61, 0x94, 0xad, 0xbb, 0x9e, 0x75, 0x12, 0xac, 0x0f, 0x2b, 0xe8, 0x4b, 0x9a,
  0xef, 0xcf, 0x8e, 0x7c, 0xd4, 0x6e, 0x6f, 0xc2, 0x5d, 0x33, 0x4b, 0xcd, 0xa1
]);
pub const SPEC_80127e0248ec: BindingSpec = BindingSpec::new(
  ID_80127e0248ec,
  BindingKind::Direct,
  ABI_80127e0248ec,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_80127e0248ec {
  const SPEC: BindingSpec = SPEC_80127e0248ec;
}

pub struct Binding_6276aef11d36;
pub const ID_6276aef11d36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "DispatchCancelEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.DispatchCancelEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*)~System.Boolean"
);
pub const ABI_6276aef11d36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0x55, 0x57, 0xf9, 0xf4, 0x7a, 0x84, 0x0e, 0x9f, 0x8a, 0x54, 0x5d, 0x48, 0x73, 0xb6, 0x86, 0x19, 0x1a, 0xe2,
  0x6f, 0x02, 0x23, 0xb6, 0x9a, 0x76, 0xc3, 0x2a, 0x6a, 0x3e, 0xa2, 0xcf, 0xbc
]);
pub const SPEC_6276aef11d36: BindingSpec = BindingSpec::new(
  ID_6276aef11d36,
  BindingKind::Direct,
  ABI_6276aef11d36,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_6276aef11d36 {
  const SPEC: BindingSpec = SPEC_6276aef11d36;
}

pub struct Binding_c5c247b065fe;
pub const ID_c5c247b065fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "GetIconId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.GetIconId~System.Int32"
);
pub const ABI_c5c247b065fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xc3, 0x00, 0xb5, 0xad, 0xb6, 0xcb, 0x41, 0xdb, 0xa4, 0x7e, 0xa2, 0x97, 0xce, 0x28, 0x55, 0x38, 0x9f, 0x47,
  0x1c, 0x90, 0xaa, 0x75, 0x19, 0x37, 0xb8, 0xcb, 0xbe, 0xf0, 0xdc, 0xf5, 0xba
]);
pub const SPEC_c5c247b065fe: BindingSpec = BindingSpec::new(
  ID_c5c247b065fe,
  BindingKind::Direct,
  ABI_c5c247b065fe,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_c5c247b065fe {
  const SPEC: BindingSpec = SPEC_c5c247b065fe;
}

pub struct Binding_c80f860a03d1;
pub const ID_c80f860a03d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "LoadIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.LoadIcon(System.UInt32)~System.Boolean"
);
pub const ABI_c80f860a03d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0xed, 0x28, 0x94, 0x18, 0x5e, 0x8b, 0x0b, 0xee, 0x2e, 0x87, 0x54, 0x05, 0x5a, 0xc8, 0x79, 0xde, 0xb4, 0xbf,
  0x0f, 0x73, 0xed, 0x05, 0x1b, 0xd8, 0x77, 0x0b, 0x6c, 0x98, 0x0e, 0x9d, 0x84
]);
pub const SPEC_c80f860a03d1: BindingSpec = BindingSpec::new(
  ID_c80f860a03d1,
  BindingKind::Direct,
  ABI_c80f860a03d1,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_c80f860a03d1 {
  const SPEC: BindingSpec = SPEC_c80f860a03d1;
}

pub struct Binding_64076c0ffd15;
pub const ID_64076c0ffd15: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "SetIconDisableState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.SetIconDisableState(System.Boolean)"
);
pub const ABI_64076c0ffd15: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x4b, 0x4f, 0x1e, 0xa9, 0x42, 0xe2, 0x7a, 0x46, 0x4c, 0x7f, 0x52, 0xcd, 0x2f, 0x8c, 0xa6, 0x0d, 0x5f, 0x99,
  0xc1, 0x9c, 0xd8, 0xb3, 0x13, 0x45, 0xa3, 0x20, 0x2b, 0xb0, 0xe4, 0x97, 0xb9
]);
pub const SPEC_64076c0ffd15: BindingSpec = BindingSpec::new(
  ID_64076c0ffd15,
  BindingKind::Direct,
  ABI_64076c0ffd15,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_64076c0ffd15 {
  const SPEC: BindingSpec = SPEC_64076c0ffd15;
}

pub struct Binding_74cd0be9124d;
pub const ID_74cd0be9124d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "SetIconEnabled",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.SetIconEnabled(System.Boolean)"
);
pub const ABI_74cd0be9124d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x73, 0xad, 0x10, 0x69, 0x5d, 0x85, 0x03, 0x41, 0x3c, 0x56, 0xb7, 0x1f, 0x22, 0x42, 0x97, 0x0a, 0xd0, 0x15,
  0x0e, 0xbe, 0x10, 0xe0, 0x33, 0x8c, 0x35, 0x1f, 0xb4, 0xad, 0x3c, 0x98, 0xb8
]);
pub const SPEC_74cd0be9124d: BindingSpec = BindingSpec::new(
  ID_74cd0be9124d,
  BindingKind::Direct,
  ABI_74cd0be9124d,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_74cd0be9124d {
  const SPEC: BindingSpec = SPEC_74cd0be9124d;
}

pub struct Binding_62f6609cff6a;
pub const ID_62f6609cff6a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "SetQuantity",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.SetQuantity(System.Int32)"
);
pub const ABI_62f6609cff6a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0xc9, 0xca, 0xe5, 0x24, 0xe6, 0x21, 0x94, 0x2c, 0xdc, 0x33, 0xb6, 0xa5, 0x58, 0x19, 0x0f, 0x41, 0xdd, 0xd9,
  0x72, 0xa7, 0x56, 0x63, 0x35, 0xd4, 0x74, 0xc4, 0xf9, 0xac, 0xeb, 0x41, 0x0e
]);
pub const SPEC_62f6609cff6a: BindingSpec = BindingSpec::new(
  ID_62f6609cff6a,
  BindingKind::Direct,
  ABI_62f6609cff6a,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_62f6609cff6a {
  const SPEC: BindingSpec = SPEC_62f6609cff6a;
}

pub struct Binding_0831fc6e79b0;
pub const ID_0831fc6e79b0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDropDownList",
  "DeselectItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDropDownList.DeselectItem"
);
pub const ABI_0831fc6e79b0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x92, 0x51, 0x74, 0x0a, 0xfd, 0xc8, 0x6c, 0x33, 0xa0, 0xe2, 0x6e, 0xe5, 0x15, 0xff, 0x9a, 0x59, 0x1b, 0x8f,
  0x02, 0xe0, 0xa8, 0x88, 0xdd, 0xdc, 0x20, 0xa4, 0x01, 0xc0, 0x40, 0x1b, 0x4b
]);
pub const SPEC_0831fc6e79b0: BindingSpec = BindingSpec::new(
  ID_0831fc6e79b0,
  BindingKind::Direct,
  ABI_0831fc6e79b0,
  super::layouts_021::Layout_30a21370a30c
);
impl Binding for Binding_0831fc6e79b0 {
  const SPEC: BindingSpec = SPEC_0831fc6e79b0;
}

pub struct Binding_ae18b37c481d;
pub const ID_ae18b37c481d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDropDownList",
  "GetSelectedItemIndex",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDropDownList.GetSelectedItemIndex~System.Int32"
);
pub const ABI_ae18b37c481d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x81, 0x95, 0x77, 0x1e, 0x0b, 0xa4, 0xeb, 0x79, 0xdc, 0x0c, 0x97, 0x62, 0x5b, 0xbf, 0xf2, 0x77, 0xc1, 0x32,
  0x15, 0x5a, 0xa7, 0x52, 0x16, 0xc8, 0x9e, 0x6a, 0x7a, 0xfe, 0xc8, 0x10, 0x85
]);
pub const SPEC_ae18b37c481d: BindingSpec = BindingSpec::new(
  ID_ae18b37c481d,
  BindingKind::Direct,
  ABI_ae18b37c481d,
  super::layouts_021::Layout_30a21370a30c
);
impl Binding for Binding_ae18b37c481d {
  const SPEC: BindingSpec = SPEC_ae18b37c481d;
}

pub struct Binding_3674cdb84212;
pub const ID_3674cdb84212: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDropDownList",
  "SelectItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDropDownList.SelectItem(System.Int32)"
);
pub const ABI_3674cdb84212: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1f, 0x99, 0xeb, 0xba, 0xe1, 0x55, 0x2a, 0x6c, 0xe2, 0xed, 0xcf, 0x0d, 0xbd, 0x66, 0xd3, 0x71, 0xa8, 0xd8, 0x58,
  0xf2, 0x5d, 0x85, 0x23, 0xd4, 0xa2, 0x8a, 0x77, 0xc3, 0x4f, 0x72, 0xdc, 0x8c
]);
pub const SPEC_3674cdb84212: BindingSpec = BindingSpec::new(
  ID_3674cdb84212,
  BindingKind::Direct,
  ABI_3674cdb84212,
  super::layouts_021::Layout_30a21370a30c
);
impl Binding for Binding_3674cdb84212 {
  const SPEC: BindingSpec = SPEC_3674cdb84212;
}

pub struct Binding_ef9e0ff3eb7a;
pub const ID_ef9e0ff3eb7a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentGaugeBar",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGaugeBar.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGaugeBar*"
);
pub const ABI_ef9e0ff3eb7a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xa5, 0x80, 0x80, 0xff, 0x2d, 0xfb, 0x2f, 0x0a, 0x36, 0x4b, 0xe1, 0x37, 0x97, 0x28, 0xd2, 0x4e, 0x79, 0xeb,
  0x11, 0xb6, 0x54, 0x04, 0x5f, 0x60, 0x6f, 0x2a, 0xb1, 0xf0, 0xdc, 0x64, 0xa5
]);
pub const SPEC_ef9e0ff3eb7a: BindingSpec = BindingSpec::new(
  ID_ef9e0ff3eb7a,
  BindingKind::Direct,
  ABI_ef9e0ff3eb7a,
  super::layouts_021::Layout_92e7946be42c
);
impl Binding for Binding_ef9e0ff3eb7a {
  const SPEC: BindingSpec = SPEC_ef9e0ff3eb7a;
}

pub struct Binding_dff379ce6c49;
pub const ID_dff379ce6c49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentGaugeBar",
  "SetGaugeRange",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGaugeBar.SetGaugeRange(System.Int32)"
);
pub const ABI_dff379ce6c49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xb3, 0xf8, 0x6c, 0xbe, 0xe6, 0x56, 0x5c, 0x49, 0x24, 0x1b, 0x08, 0xde, 0x5f, 0x41, 0x5e, 0x90, 0x2c, 0xff,
  0x3d, 0x0a, 0x2e, 0x74, 0x3c, 0xf0, 0x6f, 0xa3, 0xa9, 0x4b, 0xb0, 0x23, 0x81
]);
pub const SPEC_dff379ce6c49: BindingSpec = BindingSpec::new(
  ID_dff379ce6c49,
  BindingKind::Direct,
  ABI_dff379ce6c49,
  super::layouts_021::Layout_92e7946be42c
);
impl Binding for Binding_dff379ce6c49 {
  const SPEC: BindingSpec = SPEC_dff379ce6c49;
}

pub struct Binding_fd8dd51b43f9;
pub const ID_fd8dd51b43f9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentGaugeBar",
  "SetGaugeValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGaugeBar.SetGaugeValue(System.Int32,System.Int32,System.Boolean)"
);
pub const ABI_fd8dd51b43f9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x76, 0x54, 0x82, 0x2a, 0x64, 0xc4, 0x24, 0x18, 0x09, 0xd0, 0xa7, 0xcc, 0xa9, 0x52, 0xde, 0xa6, 0xdc, 0xad,
  0x21, 0xbe, 0x06, 0xf3, 0x45, 0x3f, 0x15, 0x6c, 0x50, 0xed, 0x71, 0x66, 0x71
]);
pub const SPEC_fd8dd51b43f9: BindingSpec = BindingSpec::new(
  ID_fd8dd51b43f9,
  BindingKind::Direct,
  ABI_fd8dd51b43f9,
  super::layouts_021::Layout_92e7946be42c
);
impl Binding for Binding_fd8dd51b43f9 {
  const SPEC: BindingSpec = SPEC_fd8dd51b43f9;
}

pub struct Binding_03f0c086fd3f;
pub const ID_03f0c086fd3f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentGuildLeveCard",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGuildLeveCard.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGuildLeveCard*"
);
pub const ABI_03f0c086fd3f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x74, 0xbf, 0x2a, 0xf8, 0xfd, 0xe7, 0x32, 0x8b, 0xd6, 0xd2, 0x04, 0xb4, 0x8c, 0x4c, 0x89, 0xb9, 0x45, 0x26,
  0x56, 0xe4, 0xb8, 0x48, 0xaf, 0xc0, 0x42, 0x74, 0xf7, 0x36, 0x1d, 0x28, 0x1e
]);
pub const SPEC_03f0c086fd3f: BindingSpec = BindingSpec::new(
  ID_03f0c086fd3f,
  BindingKind::Direct,
  ABI_03f0c086fd3f,
  super::layouts_021::Layout_dd71ed855a70
);
impl Binding for Binding_03f0c086fd3f {
  const SPEC: BindingSpec = SPEC_03f0c086fd3f;
}

pub struct Binding_ed6b236af083;
pub const ID_ed6b236af083: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentHoldButton",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentHoldButton.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentHoldButton*"
);
pub const ABI_ed6b236af083: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x38, 0x2a, 0x23, 0x32, 0x36, 0x82, 0xb0, 0x12, 0x05, 0xd0, 0xea, 0xeb, 0xd5, 0xdf, 0x9e, 0x1e, 0x5c, 0x98,
  0xc6, 0xfa, 0xb9, 0x67, 0x63, 0x05, 0x76, 0xba, 0xc3, 0x5b, 0x2c, 0x1e, 0x3a
]);
pub const SPEC_ed6b236af083: BindingSpec = BindingSpec::new(
  ID_ed6b236af083,
  BindingKind::Direct,
  ABI_ed6b236af083,
  super::layouts_021::Layout_1c5884e6bc2d
);
impl Binding for Binding_ed6b236af083 {
  const SPEC: BindingSpec = SPEC_ed6b236af083;
}

pub struct Binding_569e2006f7e1;
pub const ID_569e2006f7e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "ProgressState",
  "StartProgress",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentHoldButton.ProgressState.StartProgress(System.Single,System.Single,System.Single)"
);
pub const ABI_569e2006f7e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xa0, 0xe8, 0x11, 0x78, 0x86, 0x05, 0xcd, 0x61, 0x68, 0x59, 0x1a, 0xec, 0x38, 0x7d, 0x9d, 0xbf, 0x9f, 0x0c,
  0xe7, 0x86, 0x80, 0x09, 0x69, 0xb9, 0x6c, 0xdb, 0x33, 0x83, 0x75, 0x65, 0x86
]);
pub const SPEC_569e2006f7e1: BindingSpec = BindingSpec::new(
  ID_569e2006f7e1,
  BindingKind::Direct,
  ABI_569e2006f7e1,
  super::layouts_021::Layout_dc8b7a5e9813
);
impl Binding for Binding_569e2006f7e1 {
  const SPEC: BindingSpec = SPEC_569e2006f7e1;
}

pub struct Binding_f2d9f4c82ef0;
pub const ID_f2d9f4c82ef0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon*"
);
pub const ABI_f2d9f4c82ef0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x08, 0x19, 0xbd, 0x31, 0xf6, 0xea, 0x01, 0x3d, 0xc8, 0xf2, 0x57, 0x25, 0x6d, 0x9b, 0xad, 0xdf, 0x1b, 0x12,
  0x88, 0xf8, 0x05, 0xbf, 0x2a, 0xe3, 0x72, 0x44, 0xa0, 0x4b, 0x94, 0x4a, 0x4e
]);
pub const SPEC_f2d9f4c82ef0: BindingSpec = BindingSpec::new(
  ID_f2d9f4c82ef0,
  BindingKind::Direct,
  ABI_f2d9f4c82ef0,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_f2d9f4c82ef0 {
  const SPEC: BindingSpec = SPEC_f2d9f4c82ef0;
}

pub struct Binding_7e5be6c0dcc7;
pub const ID_7e5be6c0dcc7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "GetFrameLabelId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.GetFrameLabelId~System.Byte"
);
pub const ABI_7e5be6c0dcc7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xc3, 0x10, 0x47, 0x5b, 0xf8, 0xc4, 0xe2, 0xb8, 0x8f, 0xae, 0x9a, 0xe5, 0x42, 0x6e, 0x41, 0xd2, 0xc8, 0xaf,
  0xa9, 0xdf, 0x20, 0xc3, 0x07, 0x7b, 0x84, 0xdb, 0xcd, 0x0c, 0xf9, 0x10, 0xc3
]);
pub const SPEC_7e5be6c0dcc7: BindingSpec = BindingSpec::new(
  ID_7e5be6c0dcc7,
  BindingKind::Direct,
  ABI_7e5be6c0dcc7,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_7e5be6c0dcc7 {
  const SPEC: BindingSpec = SPEC_7e5be6c0dcc7;
}

pub struct Binding_f1e3c2ea89af;
pub const ID_f1e3c2ea89af: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "IsIconLoaded",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.IsIconLoaded~System.Boolean"
);
pub const ABI_f1e3c2ea89af: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x5f, 0xe1, 0xfe, 0xdf, 0x70, 0x43, 0x49, 0x18, 0x87, 0xb8, 0xd8, 0x4d, 0x90, 0xcc, 0x94, 0x8c, 0x84, 0xcf,
  0x99, 0x98, 0xbf, 0xc5, 0xe4, 0x27, 0x4a, 0x96, 0x83, 0x2c, 0x30, 0xba, 0x16
]);
pub const SPEC_f1e3c2ea89af: BindingSpec = BindingSpec::new(
  ID_f1e3c2ea89af,
  BindingKind::Direct,
  ABI_f1e3c2ea89af,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_f1e3c2ea89af {
  const SPEC: BindingSpec = SPEC_f1e3c2ea89af;
}

pub struct Binding_1e58eb47d5d8;
pub const ID_1e58eb47d5d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "LoadIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.LoadIcon(System.UInt32)~System.Boolean"
);
pub const ABI_1e58eb47d5d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x87, 0x74, 0xc4, 0x40, 0x11, 0xeb, 0x2a, 0xd9, 0x03, 0x4b, 0xe8, 0x69, 0x87, 0x11, 0xcb, 0xbc, 0xc1, 0xfe,
  0xdf, 0x54, 0xc6, 0x84, 0x87, 0x23, 0xae, 0x2d, 0x92, 0x07, 0x11, 0xab, 0xd5
]);
pub const SPEC_1e58eb47d5d8: BindingSpec = BindingSpec::new(
  ID_1e58eb47d5d8,
  BindingKind::Direct,
  ABI_1e58eb47d5d8,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_1e58eb47d5d8 {
  const SPEC: BindingSpec = SPEC_1e58eb47d5d8;
}

pub struct Binding_1dabea45740e;
pub const ID_1dabea45740e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "LoadLocalizedIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.LoadLocalizedIcon(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.LocalizedIconInfo*)~System.Boolean"
);
pub const ABI_1dabea45740e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xa5, 0x23, 0x8f, 0xc3, 0x94, 0xfb, 0x0f, 0xff, 0xfa, 0xdd, 0x41, 0x17, 0x31, 0xcf, 0xa6, 0xff, 0x86, 0x2e,
  0xf4, 0x28, 0x09, 0xe6, 0xe5, 0xdc, 0x72, 0x24, 0x3d, 0x44, 0xd3, 0x5c, 0x64
]);
pub const SPEC_1dabea45740e: BindingSpec = BindingSpec::new(
  ID_1dabea45740e,
  BindingKind::Direct,
  ABI_1dabea45740e,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_1dabea45740e {
  const SPEC: BindingSpec = SPEC_1dabea45740e;
}

pub struct Binding_ff3af8d4ff83;
pub const ID_ff3af8d4ff83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetComboBorder",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetComboBorder(System.Boolean,System.Boolean)"
);
pub const ABI_ff3af8d4ff83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x95, 0x58, 0xfc, 0x51, 0xe2, 0x93, 0x3f, 0xe1, 0x82, 0xd0, 0xf8, 0x6b, 0xa5, 0x7a, 0x97, 0x8b, 0x89, 0xa4,
  0x1c, 0x75, 0x3c, 0x69, 0xf4, 0x8e, 0x17, 0x97, 0x21, 0xfb, 0x9d, 0xe5, 0xf3
]);
pub const SPEC_ff3af8d4ff83: BindingSpec = BindingSpec::new(
  ID_ff3af8d4ff83,
  BindingKind::Direct,
  ABI_ff3af8d4ff83,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_ff3af8d4ff83 {
  const SPEC: BindingSpec = SPEC_ff3af8d4ff83;
}

pub struct Binding_226102649cf9;
pub const ID_226102649cf9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetComboLevel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetComboLevel(System.Boolean,System.Byte)"
);
pub const ABI_226102649cf9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x0e, 0x98, 0x37, 0x16, 0x1a, 0x72, 0x85, 0x01, 0xe4, 0x7c, 0xc5, 0x53, 0x60, 0xc6, 0x64, 0x29, 0xef, 0xd9,
  0xad, 0x3e, 0x1d, 0x12, 0x37, 0x21, 0x99, 0x57, 0x22, 0xc3, 0x63, 0xc6, 0x86
]);
pub const SPEC_226102649cf9: BindingSpec = BindingSpec::new(
  ID_226102649cf9,
  BindingKind::Direct,
  ABI_226102649cf9,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_226102649cf9 {
  const SPEC: BindingSpec = SPEC_226102649cf9;
}

pub struct Binding_f6fe37559b41;
pub const ID_f6fe37559b41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetCooldownProgress",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetCooldownProgress(System.Single)"
);
pub const ABI_f6fe37559b41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xad, 0xb8, 0xd8, 0xb5, 0x07, 0x10, 0xf2, 0x73, 0x92, 0x77, 0x82, 0x21, 0xfe, 0xec, 0xba, 0x53, 0x03, 0x07,
  0xd2, 0xa8, 0x59, 0xf8, 0x81, 0xfe, 0xb8, 0xf6, 0xce, 0xc8, 0xf3, 0x5f, 0x65
]);
pub const SPEC_f6fe37559b41: BindingSpec = BindingSpec::new(
  ID_f6fe37559b41,
  BindingKind::Direct,
  ABI_f6fe37559b41,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_f6fe37559b41 {
  const SPEC: BindingSpec = SPEC_f6fe37559b41;
}

pub struct Binding_f66fa08f50e9;
pub const ID_f66fa08f50e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetFrameLabelId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetFrameLabelId(System.Byte)"
);
pub const ABI_f66fa08f50e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0xa9, 0x3b, 0xc8, 0x89, 0x99, 0x33, 0x78, 0x40, 0x82, 0x36, 0x19, 0xc4, 0x50, 0x6c, 0x82, 0xc0, 0x0a, 0x56,
  0xa2, 0x61, 0xc3, 0x0d, 0x40, 0xff, 0x32, 0xf3, 0xc4, 0x85, 0x2d, 0x70, 0xb8
]);
pub const SPEC_f66fa08f50e9: BindingSpec = BindingSpec::new(
  ID_f66fa08f50e9,
  BindingKind::Direct,
  ABI_f66fa08f50e9,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_f66fa08f50e9 {
  const SPEC: BindingSpec = SPEC_f66fa08f50e9;
}

pub struct Binding_a796261abe54;
pub const ID_a796261abe54: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetHasFirstDyeChannel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetHasFirstDyeChannel(System.Boolean)"
);
pub const ABI_a796261abe54: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x76, 0x8d, 0xe4, 0xc2, 0x71, 0xc8, 0x65, 0x78, 0x85, 0x9b, 0x9f, 0xa1, 0x9e, 0xca, 0xea, 0xde, 0xf6, 0x4e,
  0x7b, 0x17, 0xae, 0x71, 0x97, 0xbe, 0x3f, 0x92, 0x87, 0x0f, 0x7f, 0x1c, 0x1e
]);
pub const SPEC_a796261abe54: BindingSpec = BindingSpec::new(
  ID_a796261abe54,
  BindingKind::Direct,
  ABI_a796261abe54,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_a796261abe54 {
  const SPEC: BindingSpec = SPEC_a796261abe54;
}

pub struct Binding_9a0092cfb868;
pub const ID_9a0092cfb868: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetHasSecondDyeChannel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetHasSecondDyeChannel(System.Boolean)"
);
pub const ABI_9a0092cfb868: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0x7a, 0xf6, 0x4d, 0xd0, 0x43, 0x1e, 0x64, 0xf1, 0x35, 0xd9, 0xcc, 0x8e, 0x4d, 0xc3, 0x88, 0x03, 0x5c, 0xdd,
  0x1d, 0xa8, 0xff, 0x7c, 0x46, 0x65, 0x98, 0x1e, 0x37, 0x5b, 0x54, 0x89, 0xce
]);
pub const SPEC_9a0092cfb868: BindingSpec = BindingSpec::new(
  ID_9a0092cfb868,
  BindingKind::Direct,
  ABI_9a0092cfb868,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_9a0092cfb868 {
  const SPEC: BindingSpec = SPEC_9a0092cfb868;
}

pub struct Binding_22325537ee2f;
pub const ID_22325537ee2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIconImageDisableState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIconImageDisableState(System.Boolean)"
);
pub const ABI_22325537ee2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0x79, 0x89, 0x09, 0xfe, 0x06, 0x5d, 0xd1, 0x66, 0x02, 0xc7, 0x59, 0x55, 0x7f, 0xcb, 0xaa, 0xbd, 0x06, 0x78,
  0xea, 0x61, 0x72, 0xcb, 0x7c, 0xf1, 0xbf, 0xfe, 0xb0, 0xeb, 0xa9, 0x85, 0xd5
]);
pub const SPEC_22325537ee2f: BindingSpec = BindingSpec::new(
  ID_22325537ee2f,
  BindingKind::Direct,
  ABI_22325537ee2f,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_22325537ee2f {
  const SPEC: BindingSpec = SPEC_22325537ee2f;
}

pub struct Binding_d8938f29ee54;
pub const ID_d8938f29ee54: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIsCommandPanelShortcut",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIsCommandPanelShortcut(System.Boolean)"
);
pub const ABI_d8938f29ee54: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x09, 0xb3, 0x5a, 0x9b, 0xb3, 0xf9, 0x50, 0xf8, 0x70, 0xcb, 0x06, 0xf6, 0x7d, 0xb0, 0x54, 0x03, 0xa8, 0x02,
  0xf8, 0x2d, 0x7d, 0x75, 0xbc, 0xbd, 0x0d, 0x2d, 0x99, 0xbe, 0xe8, 0xa9, 0x55
]);
pub const SPEC_d8938f29ee54: BindingSpec = BindingSpec::new(
  ID_d8938f29ee54,
  BindingKind::Direct,
  ABI_d8938f29ee54,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_d8938f29ee54 {
  const SPEC: BindingSpec = SPEC_d8938f29ee54;
}

pub struct Binding_a25033c51189;
pub const ID_a25033c51189: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIsDyeLocked",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIsDyeLocked(System.Boolean)"
);
pub const ABI_a25033c51189: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0xea, 0x53, 0x01, 0x4d, 0x02, 0x4e, 0xb3, 0xe6, 0x70, 0x03, 0x83, 0xd9, 0x13, 0xa7, 0x59, 0x30, 0x75, 0x9c,
  0xea, 0x3e, 0x02, 0x17, 0x81, 0x30, 0x5d, 0x1d, 0x4e, 0xd9, 0x2e, 0xef, 0xf6
]);
pub const SPEC_a25033c51189: BindingSpec = BindingSpec::new(
  ID_a25033c51189,
  BindingKind::Direct,
  ABI_a25033c51189,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_a25033c51189 {
  const SPEC: BindingSpec = SPEC_a25033c51189;
}

pub struct Binding_7538ba252ab3;
pub const ID_7538ba252ab3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIsGlamoured",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIsGlamoured(System.Boolean)"
);
pub const ABI_7538ba252ab3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xdc, 0x0f, 0xa2, 0x5f, 0xf8, 0xb6, 0xb7, 0x32, 0x21, 0x2d, 0xeb, 0x8e, 0xb5, 0xbc, 0x94, 0x01, 0x1a, 0xf6,
  0x05, 0xa4, 0xcc, 0x04, 0x6c, 0x2a, 0x77, 0xba, 0x0f, 0x53, 0x73, 0x53, 0x6e
]);
pub const SPEC_7538ba252ab3: BindingSpec = BindingSpec::new(
  ID_7538ba252ab3,
  BindingKind::Direct,
  ABI_7538ba252ab3,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_7538ba252ab3 {
  const SPEC: BindingSpec = SPEC_7538ba252ab3;
}

pub struct Binding_6a629d086c16;
pub const ID_6a629d086c16: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIsMacro",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIsMacro(System.Boolean)"
);
pub const ABI_6a629d086c16: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x4c, 0x95, 0x1a, 0xa7, 0xcf, 0x3f, 0xbc, 0x37, 0x93, 0xfb, 0xa3, 0xf4, 0x39, 0xcc, 0xf0, 0x56, 0xc7, 0xae,
  0xde, 0x82, 0xd6, 0xfe, 0xde, 0x42, 0x76, 0x11, 0x11, 0x6a, 0x41, 0xc8, 0x62
]);
pub const SPEC_6a629d086c16: BindingSpec = BindingSpec::new(
  ID_6a629d086c16,
  BindingKind::Direct,
  ABI_6a629d086c16,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_6a629d086c16 {
  const SPEC: BindingSpec = SPEC_6a629d086c16;
}

pub struct Binding_ff0727328953;
pub const ID_ff0727328953: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetIsRecipe",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetIsRecipe(System.Boolean)"
);
pub const ABI_ff0727328953: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0xfc, 0xde, 0x4d, 0x8e, 0x4c, 0x04, 0xda, 0x54, 0x6e, 0x43, 0x6e, 0xa1, 0x34, 0xb4, 0xbc, 0xb8, 0x38, 0x92,
  0xe9, 0xdd, 0xac, 0x6a, 0x6e, 0xa4, 0xe6, 0x5d, 0x7f, 0x08, 0xa8, 0x7d, 0x39
]);
pub const SPEC_ff0727328953: BindingSpec = BindingSpec::new(
  ID_ff0727328953,
  BindingKind::Direct,
  ABI_ff0727328953,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_ff0727328953 {
  const SPEC: BindingSpec = SPEC_ff0727328953;
}

pub struct Binding_98038c1f6fef;
pub const ID_98038c1f6fef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetOuterResNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetOuterResNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)"
);
pub const ABI_98038c1f6fef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xb3, 0x7d, 0x61, 0xbc, 0x19, 0x49, 0xf2, 0x2e, 0x44, 0xff, 0x1d, 0x38, 0x65, 0xa9, 0x44, 0x4c, 0x85, 0xcd,
  0x96, 0xe1, 0xc8, 0xeb, 0x46, 0x75, 0xb2, 0x49, 0x57, 0x0d, 0x88, 0x26, 0x36
]);
pub const SPEC_98038c1f6fef: BindingSpec = BindingSpec::new(
  ID_98038c1f6fef,
  BindingKind::Direct,
  ABI_98038c1f6fef,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_98038c1f6fef {
  const SPEC: BindingSpec = SPEC_98038c1f6fef;
}

pub struct Binding_8313fd95d85f;
pub const ID_8313fd95d85f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetTimelineState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetTimelineState(System.UInt16)"
);
pub const ABI_8313fd95d85f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x8f, 0x05, 0x8c, 0x68, 0x4e, 0x18, 0x40, 0x8d, 0xac, 0xb0, 0x9d, 0x73, 0x58, 0xc2, 0x46, 0x34, 0x6b, 0xbe,
  0xfe, 0x72, 0xf2, 0xb2, 0x86, 0x76, 0x97, 0x24, 0xf3, 0xe3, 0xd3, 0xf4, 0xfe
]);
pub const SPEC_8313fd95d85f: BindingSpec = BindingSpec::new(
  ID_8313fd95d85f,
  BindingKind::Direct,
  ABI_8313fd95d85f,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_8313fd95d85f {
  const SPEC: BindingSpec = SPEC_8313fd95d85f;
}

pub struct Binding_f2279fe58cb4;
pub const ID_f2279fe58cb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "SetUnk14",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.SetUnk14(System.Boolean)"
);
pub const ABI_f2279fe58cb4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x34, 0x81, 0xe5, 0x0b, 0x20, 0x1d, 0x25, 0x9d, 0x8d, 0x25, 0x23, 0x6f, 0x08, 0xf4, 0x90, 0x0b, 0x09, 0xe6,
  0xfd, 0x19, 0x92, 0xd0, 0x88, 0x9d, 0x7d, 0xce, 0xa2, 0xb5, 0xf0, 0x9b, 0x4a
]);
pub const SPEC_f2279fe58cb4: BindingSpec = BindingSpec::new(
  ID_f2279fe58cb4,
  BindingKind::Direct,
  ABI_f2279fe58cb4,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_f2279fe58cb4 {
  const SPEC: BindingSpec = SPEC_f2279fe58cb4;
}

pub struct Binding_95e64cbb73c2;
pub const ID_95e64cbb73c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "UnloadIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.UnloadIcon"
);
pub const ABI_95e64cbb73c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x89, 0xd5, 0x55, 0xd9, 0x7a, 0xd7, 0x92, 0xf5, 0xcd, 0xb5, 0x34, 0xd9, 0x88, 0xf4, 0x2a, 0x02, 0x91, 0x28,
  0x85, 0x5e, 0x48, 0x64, 0x85, 0xfd, 0xb9, 0x0a, 0x49, 0xe2, 0xe4, 0xb4, 0x5c
]);
pub const SPEC_95e64cbb73c2: BindingSpec = BindingSpec::new(
  ID_95e64cbb73c2,
  BindingKind::Direct,
  ABI_95e64cbb73c2,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_95e64cbb73c2 {
  const SPEC: BindingSpec = SPEC_95e64cbb73c2;
}

pub struct Binding_c82ac9eeebf1;
pub const ID_c82ac9eeebf1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIcon",
  "UpdateIndicator",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon.UpdateIndicator"
);
pub const ABI_c82ac9eeebf1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0xca, 0x8e, 0xb9, 0xbd, 0xa7, 0x8b, 0x62, 0x9f, 0x1a, 0x23, 0x97, 0xa2, 0x86, 0xc1, 0xe9, 0xce, 0x1e, 0xa9,
  0x6f, 0x90, 0x3f, 0xca, 0xe4, 0xce, 0xe0, 0xb2, 0x93, 0x50, 0xdf, 0xe9, 0xa4
]);
pub const SPEC_c82ac9eeebf1: BindingSpec = BindingSpec::new(
  ID_c82ac9eeebf1,
  BindingKind::Direct,
  ABI_c82ac9eeebf1,
  super::layouts_021::Layout_50e70103b4ae
);
impl Binding for Binding_c82ac9eeebf1 {
  const SPEC: BindingSpec = SPEC_c82ac9eeebf1;
}

pub struct Binding_42d0e0e9f57d;
pub const ID_42d0e0e9f57d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentIconText",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIconText.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIconText*"
);
pub const ABI_42d0e0e9f57d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0x2d, 0x72, 0xfc, 0x2e, 0xea, 0x64, 0xc2, 0x02, 0x57, 0x63, 0x6e, 0x0d, 0xa3, 0xb0, 0xf7, 0xc1, 0xae, 0xe5,
  0x4f, 0xe2, 0x83, 0x00, 0x63, 0x24, 0x01, 0x7a, 0xf5, 0x43, 0x45, 0x1d, 0xa5
]);
pub const SPEC_42d0e0e9f57d: BindingSpec = BindingSpec::new(
  ID_42d0e0e9f57d,
  BindingKind::Direct,
  ABI_42d0e0e9f57d,
  super::layouts_021::Layout_0cfe989d7ac1
);
impl Binding for Binding_42d0e0e9f57d {
  const SPEC: BindingSpec = SPEC_42d0e0e9f57d;
}

pub struct Binding_cb65fc0d28f6;
pub const ID_cb65fc0d28f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentJournalCanvas",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentJournalCanvas.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentJournalCanvas*"
);
pub const ABI_cb65fc0d28f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x9d, 0x08, 0x48, 0x8c, 0x8c, 0x9d, 0x9a, 0x48, 0x65, 0xe0, 0xae, 0xd4, 0x8b, 0x6a, 0x07, 0x90, 0x4a, 0x90,
  0x5a, 0xcc, 0x3d, 0xbc, 0x44, 0x03, 0x66, 0xf9, 0x39, 0x26, 0x14, 0x98, 0x9c
]);
pub const SPEC_cb65fc0d28f6: BindingSpec = BindingSpec::new(
  ID_cb65fc0d28f6,
  BindingKind::Direct,
  ABI_cb65fc0d28f6,
  super::layouts_021::Layout_7e3cd5b3cb3a
);
impl Binding for Binding_cb65fc0d28f6 {
  const SPEC: BindingSpec = SPEC_cb65fc0d28f6;
}

pub struct Binding_9b500120bf72;
pub const ID_9b500120bf72: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "CancelDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.CancelDragDrop"
);
pub const ABI_9b500120bf72: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x56, 0x28, 0x21, 0x90, 0xd4, 0x0c, 0x6e, 0x5b, 0x52, 0x85, 0x01, 0xff, 0x3c, 0x2c, 0xa9, 0x90, 0x56, 0x6c,
  0x47, 0x0a, 0xd0, 0x91, 0x66, 0x0e, 0x07, 0xf4, 0x69, 0x67, 0xee, 0x70, 0x65
]);
pub const SPEC_9b500120bf72: BindingSpec = BindingSpec::new(
  ID_9b500120bf72,
  BindingKind::Direct,
  ABI_9b500120bf72,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_9b500120bf72 {
  const SPEC: BindingSpec = SPEC_9b500120bf72;
}

pub struct Binding_8a17a4745284;
pub const ID_8a17a4745284: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "CenterScrollOnItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.CenterScrollOnItem(System.Int16)"
);
pub const ABI_8a17a4745284: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x16, 0xe8, 0xd9, 0x56, 0xf3, 0x8b, 0x7c, 0x11, 0x1d, 0xeb, 0x74, 0xa6, 0x57, 0x69, 0x50, 0x16, 0xd1, 0xf4,
  0x6c, 0xd9, 0x70, 0xc6, 0x9b, 0x5f, 0xb9, 0x7a, 0xe0, 0x10, 0x6a, 0x14, 0xe0
]);
pub const SPEC_8a17a4745284: BindingSpec = BindingSpec::new(
  ID_8a17a4745284,
  BindingKind::Virtual,
  ABI_8a17a4745284,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_8a17a4745284 {
  const SPEC: BindingSpec = SPEC_8a17a4745284;
}

pub struct Binding_0e3b9e30e31a;
pub const ID_0e3b9e30e31a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList*"
);
pub const ABI_0e3b9e30e31a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0x7e, 0xb4, 0x04, 0x1a, 0x91, 0xad, 0xab, 0x7c, 0xd1, 0x1e, 0x8d, 0x8b, 0x8a, 0xe9, 0x6c, 0x4e, 0x18, 0xea,
  0x16, 0x3c, 0xd3, 0x2b, 0x59, 0x85, 0xff, 0xf0, 0x4a, 0x4a, 0xf0, 0xa0, 0x48
]);
pub const SPEC_0e3b9e30e31a: BindingSpec = BindingSpec::new(
  ID_0e3b9e30e31a,
  BindingKind::Direct,
  ABI_0e3b9e30e31a,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_0e3b9e30e31a {
  const SPEC: BindingSpec = SPEC_0e3b9e30e31a;
}

pub struct Binding_e606c18d2437;
pub const ID_e606c18d2437: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "DeselectItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.DeselectItem"
);
pub const ABI_e606c18d2437: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xbf, 0x13, 0xda, 0x6e, 0x71, 0x5a, 0x3a, 0xb8, 0xd1, 0x7d, 0xf8, 0xc9, 0x52, 0xb3, 0x62, 0x9a, 0x5d, 0x2d,
  0xd6, 0x85, 0x43, 0x84, 0xa5, 0x28, 0x80, 0x34, 0x36, 0x87, 0xa2, 0x56, 0xa2
]);
pub const SPEC_e606c18d2437: BindingSpec = BindingSpec::new(
  ID_e606c18d2437,
  BindingKind::Virtual,
  ABI_e606c18d2437,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_e606c18d2437 {
  const SPEC: BindingSpec = SPEC_e606c18d2437;
}

pub struct Binding_c93565512b55;
pub const ID_c93565512b55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "GetItemCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.GetItemCount~System.Int32"
);
pub const ABI_c93565512b55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xdd, 0xf2, 0x79, 0xb9, 0x0b, 0xf3, 0x41, 0x08, 0x33, 0xb8, 0xed, 0x63, 0x20, 0x11, 0xae, 0x6b, 0xcf, 0x96,
  0xc8, 0x23, 0x73, 0x11, 0x8c, 0xe7, 0xbb, 0xc7, 0xe5, 0x6b, 0x95, 0x78, 0x96
]);
pub const SPEC_c93565512b55: BindingSpec = BindingSpec::new(
  ID_c93565512b55,
  BindingKind::Virtual,
  ABI_c93565512b55,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_c93565512b55 {
  const SPEC: BindingSpec = SPEC_c93565512b55;
}

pub struct Binding_220b4cb80298;
pub const ID_220b4cb80298: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "GetItemDisabledState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.GetItemDisabledState(System.Int32)~System.Boolean"
);
pub const ABI_220b4cb80298: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0xc6, 0x43, 0x87, 0x88, 0x95, 0x00, 0x10, 0x43, 0xa4, 0x37, 0x13, 0x33, 0x1e, 0xf6, 0xae, 0xd3, 0xc2, 0xa6,
  0x20, 0x3e, 0xe6, 0xa7, 0x28, 0x5f, 0x52, 0xbc, 0x21, 0xe1, 0xce, 0xab, 0x80
]);
pub const SPEC_220b4cb80298: BindingSpec = BindingSpec::new(
  ID_220b4cb80298,
  BindingKind::Virtual,
  ABI_220b4cb80298,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_220b4cb80298 {
  const SPEC: BindingSpec = SPEC_220b4cb80298;
}

pub struct Binding_38600da9b16a;
pub const ID_38600da9b16a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "GetItemHighlightedState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.GetItemHighlightedState(System.Int32)~System.Boolean"
);
pub const ABI_38600da9b16a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0xf8, 0x4a, 0xe0, 0xb1, 0x58, 0x68, 0x40, 0x32, 0xdd, 0xb1, 0x84, 0x39, 0xbc, 0x2a, 0xa0, 0xcb, 0x49, 0x46,
  0x82, 0x05, 0xd1, 0xee, 0x43, 0x7c, 0x17, 0xa6, 0x68, 0xe7, 0x68, 0x94, 0x8e
]);
pub const SPEC_38600da9b16a: BindingSpec = BindingSpec::new(
  ID_38600da9b16a,
  BindingKind::Virtual,
  ABI_38600da9b16a,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_38600da9b16a {
  const SPEC: BindingSpec = SPEC_38600da9b16a;
}

pub struct Binding_46f5a5ae1289;
pub const ID_46f5a5ae1289: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "GetItemRenderer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.GetItemRenderer(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*"
);
pub const ABI_46f5a5ae1289: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0xee, 0xce, 0x1f, 0x91, 0xe9, 0xd5, 0x64, 0xc3, 0x36, 0x97, 0x41, 0x0c, 0xfb, 0x69, 0x6d, 0xfa, 0x71, 0xbf,
  0x58, 0x6e, 0x3c, 0x2b, 0x95, 0x9e, 0xcb, 0x91, 0x93, 0x02, 0x4a, 0x20, 0x65
]);
pub const SPEC_46f5a5ae1289: BindingSpec = BindingSpec::new(
  ID_46f5a5ae1289,
  BindingKind::Virtual,
  ABI_46f5a5ae1289,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_46f5a5ae1289 {
  const SPEC: BindingSpec = SPEC_46f5a5ae1289;
}

pub struct Binding_849a4d7566db;
pub const ID_849a4d7566db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "GetSelectedItemAtkResNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.GetSelectedItemAtkResNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_849a4d7566db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x30, 0xbe, 0x8c, 0xe0, 0xa3, 0xb2, 0x5b, 0x65, 0x8e, 0x03, 0x3d, 0xc9, 0x60, 0xd7, 0x13, 0x7a, 0x18, 0xf6,
  0x9b, 0x8d, 0x41, 0x93, 0x3e, 0x30, 0x32, 0x9e, 0x38, 0x43, 0x9c, 0x8b, 0x37
]);
pub const SPEC_849a4d7566db: BindingSpec = BindingSpec::new(
  ID_849a4d7566db,
  BindingKind::Virtual,
  ABI_849a4d7566db,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_849a4d7566db {
  const SPEC: BindingSpec = SPEC_849a4d7566db;
}
