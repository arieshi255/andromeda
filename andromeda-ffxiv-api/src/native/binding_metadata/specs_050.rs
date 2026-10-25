#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_957bb4215a40;
pub const ID_957bb4215a40: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetScaleX",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetScaleX~System.Single"
);
pub const ABI_957bb4215a40: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xeb, 0x53, 0xfd, 0x36, 0xaf, 0xff, 0x27, 0x4b, 0x01, 0xf1, 0xab, 0x17, 0x11, 0xf3, 0xef, 0x80, 0x29, 0x07,
  0xb4, 0x3c, 0xde, 0x0f, 0x3a, 0x7b, 0x90, 0xe7, 0xc0, 0x16, 0x26, 0x45, 0x1e
]);
pub const SPEC_957bb4215a40: BindingSpec = BindingSpec::new(
  ID_957bb4215a40,
  BindingKind::Direct,
  ABI_957bb4215a40,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_957bb4215a40 {
  const SPEC: BindingSpec = SPEC_957bb4215a40;
}

pub struct Binding_5ab535e030ab;
pub const ID_5ab535e030ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetScaleY",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetScaleY~System.Single"
);
pub const ABI_5ab535e030ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x72, 0x10, 0xaf, 0xf4, 0x90, 0xd9, 0xa5, 0xb3, 0x7c, 0x7f, 0xb4, 0x39, 0x1d, 0x43, 0xc3, 0x4d, 0x24, 0xda,
  0xca, 0xa9, 0xa8, 0x8a, 0xb3, 0x8e, 0x24, 0xd9, 0x28, 0xa7, 0x5f, 0x2e, 0x36
]);
pub const SPEC_5ab535e030ab: BindingSpec = BindingSpec::new(
  ID_5ab535e030ab,
  BindingKind::Direct,
  ABI_5ab535e030ab,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_5ab535e030ab {
  const SPEC: BindingSpec = SPEC_5ab535e030ab;
}

pub struct Binding_535a6c8b6e43;
pub const ID_535a6c8b6e43: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetTimelineLabel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetTimelineLabel~System.UInt16"
);
pub const ABI_535a6c8b6e43: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x53, 0x6a, 0x62, 0xfa, 0xac, 0x16, 0x09, 0x98, 0x7c, 0xb8, 0x60, 0x5d, 0x31, 0xf7, 0xbb, 0xb5, 0xcd, 0x73,
  0x5e, 0xfd, 0x6c, 0xdf, 0x80, 0xdc, 0x4c, 0x4c, 0x09, 0x10, 0xe8, 0x8b, 0xdb
]);
pub const SPEC_535a6c8b6e43: BindingSpec = BindingSpec::new(
  ID_535a6c8b6e43,
  BindingKind::Direct,
  ABI_535a6c8b6e43,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_535a6c8b6e43 {
  const SPEC: BindingSpec = SPEC_535a6c8b6e43;
}

pub struct Binding_37fd78d93eee;
pub const ID_37fd78d93eee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetWidth",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetWidth~System.UInt16"
);
pub const ABI_37fd78d93eee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x5a, 0x35, 0x73, 0xb3, 0x79, 0x04, 0xd5, 0xdf, 0x0e, 0xbe, 0x72, 0xad, 0xd2, 0x9a, 0xe8, 0xb5, 0xe2, 0xfe,
  0x7c, 0xaf, 0xa9, 0x9f, 0xb8, 0xfe, 0x50, 0xb4, 0x13, 0x06, 0x3f, 0x02, 0xb8
]);
pub const SPEC_37fd78d93eee: BindingSpec = BindingSpec::new(
  ID_37fd78d93eee,
  BindingKind::Direct,
  ABI_37fd78d93eee,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_37fd78d93eee {
  const SPEC: BindingSpec = SPEC_37fd78d93eee;
}

pub struct Binding_9749187d96fb;
pub const ID_9749187d96fb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetXFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetXFloat~System.Single"
);
pub const ABI_9749187d96fb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0xb8, 0x30, 0x63, 0xa3, 0xf0, 0xab, 0x2a, 0x7c, 0xef, 0xe0, 0xb7, 0xf0, 0x8d, 0xcd, 0xb9, 0xc9, 0x5b, 0xb7,
  0x7b, 0x21, 0x92, 0xa8, 0x51, 0x2f, 0xf3, 0xea, 0x50, 0x61, 0x34, 0x50, 0xeb
]);
pub const SPEC_9749187d96fb: BindingSpec = BindingSpec::new(
  ID_9749187d96fb,
  BindingKind::Direct,
  ABI_9749187d96fb,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_9749187d96fb {
  const SPEC: BindingSpec = SPEC_9749187d96fb;
}

pub struct Binding_d4e6e6607052;
pub const ID_d4e6e6607052: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetXShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetXShort~System.Int16"
);
pub const ABI_d4e6e6607052: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x12, 0x64, 0x8b, 0x5f, 0x36, 0x29, 0xb9, 0x92, 0xc2, 0xcb, 0xc0, 0x75, 0x67, 0x47, 0xc0, 0x7d, 0xae, 0xee,
  0x4b, 0xb2, 0x0a, 0x5e, 0x0c, 0xb3, 0x26, 0x2e, 0x87, 0xea, 0xbd, 0xd7, 0x57
]);
pub const SPEC_d4e6e6607052: BindingSpec = BindingSpec::new(
  ID_d4e6e6607052,
  BindingKind::Direct,
  ABI_d4e6e6607052,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_d4e6e6607052 {
  const SPEC: BindingSpec = SPEC_d4e6e6607052;
}

pub struct Binding_0e611ee22d7e;
pub const ID_0e611ee22d7e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetYFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetYFloat~System.Single"
);
pub const ABI_0e611ee22d7e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x25, 0x16, 0x53, 0xfc, 0x6c, 0x4f, 0x2c, 0x87, 0x57, 0xad, 0xdc, 0x23, 0x61, 0xea, 0x0a, 0x62, 0x12, 0x35,
  0xbf, 0x6d, 0x52, 0xb3, 0x26, 0x00, 0x0d, 0x7c, 0x58, 0x2f, 0x3c, 0xbf, 0x22
]);
pub const SPEC_0e611ee22d7e: BindingSpec = BindingSpec::new(
  ID_0e611ee22d7e,
  BindingKind::Direct,
  ABI_0e611ee22d7e,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0e611ee22d7e {
  const SPEC: BindingSpec = SPEC_0e611ee22d7e;
}

pub struct Binding_6a02719ffa23;
pub const ID_6a02719ffa23: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetYShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetYShort~System.Int16"
);
pub const ABI_6a02719ffa23: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x02, 0xf0, 0xd2, 0x6e, 0x15, 0x18, 0x20, 0xbb, 0xdc, 0xe6, 0x8e, 0x2e, 0xd5, 0xd3, 0xef, 0x78, 0xb0, 0xdd,
  0x74, 0x1a, 0xbd, 0x3c, 0x1f, 0x6c, 0xe9, 0x90, 0xb2, 0x44, 0x35, 0xf1, 0xc7
]);
pub const SPEC_6a02719ffa23: BindingSpec = BindingSpec::new(
  ID_6a02719ffa23,
  BindingKind::Direct,
  ABI_6a02719ffa23,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_6a02719ffa23 {
  const SPEC: BindingSpec = SPEC_6a02719ffa23;
}

pub struct Binding_6da0c310edaa;
pub const ID_6da0c310edaa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "IsAnimated",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.IsAnimated~System.Boolean"
);
pub const ABI_6da0c310edaa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0x68, 0x0f, 0xbc, 0x43, 0xdb, 0x23, 0xab, 0xac, 0x5e, 0xd5, 0x74, 0xae, 0x49, 0xb0, 0x80, 0xa8, 0x37, 0xa4,
  0x9a, 0x8a, 0x4c, 0x4c, 0x6d, 0xb9, 0xd2, 0x87, 0x53, 0x88, 0x2f, 0xf0, 0x4f
]);
pub const SPEC_6da0c310edaa: BindingSpec = BindingSpec::new(
  ID_6da0c310edaa,
  BindingKind::Direct,
  ABI_6da0c310edaa,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_6da0c310edaa {
  const SPEC: BindingSpec = SPEC_6da0c310edaa;
}

pub struct Binding_0afff685430a;
pub const ID_0afff685430a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "IsDuplicatedNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.IsDuplicatedNode~System.Boolean"
);
pub const ABI_0afff685430a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x20, 0x84, 0x98, 0x74, 0x31, 0x71, 0x25, 0xfd, 0x41, 0x48, 0xff, 0x50, 0x5a, 0x4a, 0x7f, 0xd6, 0x0a, 0x96,
  0x2d, 0x29, 0x84, 0x9e, 0x99, 0xaa, 0xde, 0x13, 0xb0, 0x67, 0xce, 0x80, 0x86
]);
pub const SPEC_0afff685430a: BindingSpec = BindingSpec::new(
  ID_0afff685430a,
  BindingKind::Direct,
  ABI_0afff685430a,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0afff685430a {
  const SPEC: BindingSpec = SPEC_0afff685430a;
}

pub struct Binding_6e29dc38ac6a;
pub const ID_6e29dc38ac6a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "IsVisible",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.IsVisible~System.Boolean"
);
pub const ABI_6e29dc38ac6a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0xfe, 0xae, 0x4d, 0x09, 0x6e, 0x44, 0xa5, 0xed, 0x60, 0xe7, 0x7a, 0xc3, 0x97, 0x88, 0x20, 0x5d, 0xe0, 0x1f,
  0x10, 0x3a, 0x38, 0xe8, 0x61, 0xf1, 0xc2, 0x18, 0x18, 0xa0, 0x4f, 0xf8, 0xc2
]);
pub const SPEC_6e29dc38ac6a: BindingSpec = BindingSpec::new(
  ID_6e29dc38ac6a,
  BindingKind::Direct,
  ABI_6e29dc38ac6a,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_6e29dc38ac6a {
  const SPEC: BindingSpec = SPEC_6e29dc38ac6a;
}

pub struct Binding_9db3804fc251;
pub const ID_9db3804fc251: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "RemoveAllEventsFromListener",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.RemoveAllEventsFromListener(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*)"
);
pub const ABI_9db3804fc251: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xdf, 0xd9, 0xdc, 0x15, 0x67, 0x01, 0x9b, 0x87, 0xae, 0x04, 0x72, 0x13, 0xdf, 0x4c, 0x02, 0xf1, 0xa6, 0x76,
  0x5b, 0xb2, 0x2f, 0x18, 0xa6, 0x05, 0x5f, 0x29, 0xd6, 0xb2, 0x9e, 0x79, 0x6d
]);
pub const SPEC_9db3804fc251: BindingSpec = BindingSpec::new(
  ID_9db3804fc251,
  BindingKind::Direct,
  ABI_9db3804fc251,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_9db3804fc251 {
  const SPEC: BindingSpec = SPEC_9db3804fc251;
}

pub struct Binding_2888ba81900b;
pub const ID_2888ba81900b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetAlpha",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetAlpha(System.Byte)"
);
pub const ABI_2888ba81900b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x20, 0x45, 0x1b, 0x45, 0x1a, 0x6a, 0xaf, 0x55, 0x7b, 0xa7, 0xaf, 0x47, 0xa3, 0xd9, 0xac, 0x4a, 0xd8, 0x57,
  0x78, 0xa6, 0x11, 0x71, 0xe5, 0x70, 0xcd, 0x60, 0x66, 0xb6, 0x27, 0xd8, 0x38
]);
pub const SPEC_2888ba81900b: BindingSpec = BindingSpec::new(
  ID_2888ba81900b,
  BindingKind::Direct,
  ABI_2888ba81900b,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_2888ba81900b {
  const SPEC: BindingSpec = SPEC_2888ba81900b;
}

pub struct Binding_784a1c28e4a6;
pub const ID_784a1c28e4a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetHeight",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetHeight(System.UInt16)"
);
pub const ABI_784a1c28e4a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x10, 0x02, 0x24, 0x9d, 0xd0, 0x83, 0x62, 0xf9, 0x10, 0xda, 0x56, 0x4f, 0xfb, 0xff, 0xf0, 0x49, 0x91, 0x4e,
  0xaa, 0x7e, 0xf2, 0xd2, 0xcb, 0x1f, 0xdc, 0x86, 0xdf, 0x7f, 0x2b, 0xce, 0x9a
]);
pub const SPEC_784a1c28e4a6: BindingSpec = BindingSpec::new(
  ID_784a1c28e4a6,
  BindingKind::Direct,
  ABI_784a1c28e4a6,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_784a1c28e4a6 {
  const SPEC: BindingSpec = SPEC_784a1c28e4a6;
}

pub struct Binding_f9755956b38c;
pub const ID_f9755956b38c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetOrigin",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetOrigin(System.Single,System.Single)"
);
pub const ABI_f9755956b38c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x90, 0x52, 0xa4, 0x63, 0xa4, 0x34, 0x6c, 0x00, 0x4d, 0xe1, 0xa8, 0x9f, 0xf7, 0xc1, 0xe5, 0xad, 0xfa, 0x15,
  0x65, 0x4a, 0xed, 0x2f, 0xa6, 0x90, 0xb7, 0x6f, 0x72, 0x04, 0x36, 0x15, 0x6a
]);
pub const SPEC_f9755956b38c: BindingSpec = BindingSpec::new(
  ID_f9755956b38c,
  BindingKind::Direct,
  ABI_f9755956b38c,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_f9755956b38c {
  const SPEC: BindingSpec = SPEC_f9755956b38c;
}

pub struct Binding_e03680faac05;
pub const ID_e03680faac05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetPositionFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetPositionFloat(System.Single,System.Single)"
);
pub const ABI_e03680faac05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x29, 0x1b, 0xd7, 0x06, 0x62, 0xd3, 0x93, 0xd8, 0x6d, 0xd0, 0x2a, 0x0a, 0x26, 0x6c, 0x5e, 0x94, 0x75, 0x50,
  0x22, 0x4a, 0x57, 0x0d, 0x1a, 0x4e, 0xea, 0x7e, 0x59, 0xdd, 0xfe, 0xd7, 0x78
]);
pub const SPEC_e03680faac05: BindingSpec = BindingSpec::new(
  ID_e03680faac05,
  BindingKind::Direct,
  ABI_e03680faac05,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_e03680faac05 {
  const SPEC: BindingSpec = SPEC_e03680faac05;
}

pub struct Binding_e675e49092d0;
pub const ID_e675e49092d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetPositionShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetPositionShort(System.Int16,System.Int16)"
);
pub const ABI_e675e49092d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0xdb, 0x0b, 0x51, 0x51, 0xdb, 0xd5, 0xaf, 0xa4, 0x04, 0x41, 0x17, 0xb0, 0x62, 0xd1, 0x42, 0xf8, 0xba, 0x09,
  0xc3, 0x23, 0xaf, 0x41, 0x9d, 0xdb, 0x5b, 0xcf, 0xc9, 0xd5, 0x81, 0xee, 0x53
]);
pub const SPEC_e675e49092d0: BindingSpec = BindingSpec::new(
  ID_e675e49092d0,
  BindingKind::Direct,
  ABI_e675e49092d0,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_e675e49092d0 {
  const SPEC: BindingSpec = SPEC_e675e49092d0;
}

pub struct Binding_f3f7a6a43207;
pub const ID_f3f7a6a43207: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetPriority",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetPriority(System.UInt16)"
);
pub const ABI_f3f7a6a43207: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x8f, 0x67, 0x11, 0x0c, 0xcd, 0xad, 0x8a, 0xd4, 0xcf, 0x45, 0x06, 0xe1, 0x3e, 0xe4, 0x40, 0x61, 0x4c, 0xc5,
  0x7a, 0x54, 0x9f, 0xb8, 0x96, 0x13, 0x93, 0xb2, 0x2b, 0xd3, 0x9b, 0x11, 0x5a
]);
pub const SPEC_f3f7a6a43207: BindingSpec = BindingSpec::new(
  ID_f3f7a6a43207,
  BindingKind::Direct,
  ABI_f3f7a6a43207,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_f3f7a6a43207 {
  const SPEC: BindingSpec = SPEC_f3f7a6a43207;
}

pub struct Binding_c4b77dea65c5;
pub const ID_c4b77dea65c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetRotation",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetRotation(System.Single)"
);
pub const ABI_c4b77dea65c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0xda, 0xd1, 0xe1, 0x02, 0x27, 0x52, 0x42, 0xd4, 0x45, 0x06, 0x5e, 0x71, 0x2e, 0x92, 0x4b, 0xe9, 0x43, 0xfe,
  0xc9, 0x80, 0xad, 0xbc, 0x63, 0x43, 0x13, 0xb9, 0x1e, 0xf4, 0xa8, 0x41, 0x1e
]);
pub const SPEC_c4b77dea65c5: BindingSpec = BindingSpec::new(
  ID_c4b77dea65c5,
  BindingKind::Direct,
  ABI_c4b77dea65c5,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_c4b77dea65c5 {
  const SPEC: BindingSpec = SPEC_c4b77dea65c5;
}

pub struct Binding_2a6519c10042;
pub const ID_2a6519c10042: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetRotationDegrees",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetRotationDegrees(System.Single)"
);
pub const ABI_2a6519c10042: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x41, 0xcc, 0xe6, 0x47, 0xed, 0x0d, 0x12, 0x72, 0xdd, 0x95, 0xb9, 0x4c, 0xc5, 0x1a, 0x41, 0x68, 0x88, 0xb7,
  0x96, 0xba, 0x05, 0xdc, 0x06, 0xf7, 0xe2, 0x0e, 0x3f, 0x1d, 0x5f, 0xfb, 0xde
]);
pub const SPEC_2a6519c10042: BindingSpec = BindingSpec::new(
  ID_2a6519c10042,
  BindingKind::Direct,
  ABI_2a6519c10042,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_2a6519c10042 {
  const SPEC: BindingSpec = SPEC_2a6519c10042;
}

pub struct Binding_b4bb632ae2de;
pub const ID_b4bb632ae2de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetScale(System.Single,System.Single)"
);
pub const ABI_b4bb632ae2de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xcb, 0x9f, 0xb8, 0x11, 0x49, 0xae, 0xa6, 0x5b, 0x70, 0x45, 0x2f, 0xf9, 0x64, 0x77, 0x8f, 0x81, 0x03, 0x19,
  0xa8, 0xe2, 0x11, 0x0f, 0x91, 0x6c, 0xdb, 0xe3, 0x10, 0x45, 0x10, 0x53, 0xec
]);
pub const SPEC_b4bb632ae2de: BindingSpec = BindingSpec::new(
  ID_b4bb632ae2de,
  BindingKind::Direct,
  ABI_b4bb632ae2de,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_b4bb632ae2de {
  const SPEC: BindingSpec = SPEC_b4bb632ae2de;
}

pub struct Binding_4677218eaebf;
pub const ID_4677218eaebf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetScaleX",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetScaleX(System.Single)"
);
pub const ABI_4677218eaebf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0xa7, 0x7f, 0x96, 0x30, 0x8f, 0x9e, 0x12, 0x82, 0x8e, 0x95, 0x6c, 0x8e, 0x1d, 0x63, 0x78, 0x6f, 0xb3, 0x83,
  0xf2, 0xc9, 0xbe, 0xba, 0x59, 0x39, 0x86, 0x09, 0x5a, 0xee, 0x16, 0x2c, 0x4f
]);
pub const SPEC_4677218eaebf: BindingSpec = BindingSpec::new(
  ID_4677218eaebf,
  BindingKind::Direct,
  ABI_4677218eaebf,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_4677218eaebf {
  const SPEC: BindingSpec = SPEC_4677218eaebf;
}

pub struct Binding_96bb865396e1;
pub const ID_96bb865396e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetScaleY",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetScaleY(System.Single)"
);
pub const ABI_96bb865396e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0xe2, 0xd3, 0x66, 0xc5, 0x28, 0x6a, 0xe1, 0x26, 0x49, 0x53, 0xd5, 0x8a, 0xd5, 0xea, 0x79, 0x01, 0xa8, 0xc9,
  0x1f, 0xcb, 0xe6, 0x3b, 0x12, 0x55, 0x5d, 0x58, 0xf6, 0xc8, 0xa4, 0xa8, 0x9b
]);
pub const SPEC_96bb865396e1: BindingSpec = BindingSpec::new(
  ID_96bb865396e1,
  BindingKind::Direct,
  ABI_96bb865396e1,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_96bb865396e1 {
  const SPEC: BindingSpec = SPEC_96bb865396e1;
}

pub struct Binding_48ce18b9a641;
pub const ID_48ce18b9a641: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetUseDepthBasedPriority",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetUseDepthBasedPriority(System.Boolean)"
);
pub const ABI_48ce18b9a641: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0x80, 0x5f, 0x86, 0x7a, 0xdb, 0x95, 0x17, 0x87, 0xf8, 0xed, 0x89, 0x5e, 0xbd, 0xcd, 0x01, 0xf9, 0x8f, 0x30,
  0x16, 0x0a, 0x20, 0xf8, 0x04, 0x9b, 0xd8, 0x73, 0x72, 0xe4, 0xec, 0xd7, 0x59
]);
pub const SPEC_48ce18b9a641: BindingSpec = BindingSpec::new(
  ID_48ce18b9a641,
  BindingKind::Direct,
  ABI_48ce18b9a641,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_48ce18b9a641 {
  const SPEC: BindingSpec = SPEC_48ce18b9a641;
}

pub struct Binding_263de84f77e3;
pub const ID_263de84f77e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetWidth",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetWidth(System.UInt16)"
);
pub const ABI_263de84f77e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0xf9, 0x7a, 0x91, 0xb7, 0xeb, 0x60, 0x68, 0xae, 0x30, 0xce, 0xd6, 0xae, 0x52, 0x97, 0x55, 0x22, 0x00, 0x0f,
  0x00, 0x06, 0xef, 0x64, 0x63, 0xe6, 0x40, 0xe2, 0x3a, 0xaf, 0xd7, 0xb2, 0x93
]);
pub const SPEC_263de84f77e3: BindingSpec = BindingSpec::new(
  ID_263de84f77e3,
  BindingKind::Direct,
  ABI_263de84f77e3,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_263de84f77e3 {
  const SPEC: BindingSpec = SPEC_263de84f77e3;
}

pub struct Binding_0c52f878c6c9;
pub const ID_0c52f878c6c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetXFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetXFloat(System.Single)"
);
pub const ABI_0c52f878c6c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xdd, 0xe0, 0x3d, 0x85, 0x8e, 0x8d, 0xa6, 0x0f, 0xeb, 0x62, 0x77, 0x19, 0xe1, 0x9d, 0x86, 0x3a, 0x2c, 0x3d,
  0xdc, 0xe4, 0x78, 0xcd, 0x42, 0xae, 0x92, 0x43, 0xe0, 0xbe, 0x85, 0x17, 0x29
]);
pub const SPEC_0c52f878c6c9: BindingSpec = BindingSpec::new(
  ID_0c52f878c6c9,
  BindingKind::Direct,
  ABI_0c52f878c6c9,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0c52f878c6c9 {
  const SPEC: BindingSpec = SPEC_0c52f878c6c9;
}

pub struct Binding_95cd24710c8e;
pub const ID_95cd24710c8e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetXShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetXShort(System.Int16)"
);
pub const ABI_95cd24710c8e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xcb, 0xa6, 0xa5, 0x5d, 0xec, 0x94, 0x80, 0xe3, 0x72, 0x86, 0x64, 0x8b, 0x04, 0xee, 0x5e, 0x8e, 0xa3, 0xd0,
  0x4a, 0x77, 0xeb, 0xa2, 0x2c, 0x31, 0x6a, 0x9d, 0xf7, 0x1c, 0xd0, 0xdc, 0xf5
]);
pub const SPEC_95cd24710c8e: BindingSpec = BindingSpec::new(
  ID_95cd24710c8e,
  BindingKind::Direct,
  ABI_95cd24710c8e,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_95cd24710c8e {
  const SPEC: BindingSpec = SPEC_95cd24710c8e;
}

pub struct Binding_df65a5fe2850;
pub const ID_df65a5fe2850: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetYFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetYFloat(System.Single)"
);
pub const ABI_df65a5fe2850: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xe2, 0x32, 0xdf, 0x19, 0x4b, 0x20, 0x53, 0xae, 0xd6, 0x18, 0xb3, 0x92, 0x28, 0xdc, 0x57, 0x32, 0xec, 0x41,
  0xa9, 0x03, 0xfc, 0x29, 0xde, 0x39, 0xcb, 0x84, 0xd0, 0x19, 0x32, 0xa5, 0x70
]);
pub const SPEC_df65a5fe2850: BindingSpec = BindingSpec::new(
  ID_df65a5fe2850,
  BindingKind::Direct,
  ABI_df65a5fe2850,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_df65a5fe2850 {
  const SPEC: BindingSpec = SPEC_df65a5fe2850;
}

pub struct Binding_da42ce1478ab;
pub const ID_da42ce1478ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "SetYShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.SetYShort(System.Int16)"
);
pub const ABI_da42ce1478ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0xad, 0xc7, 0xb6, 0x1f, 0xee, 0x7a, 0xce, 0x08, 0x05, 0x95, 0xd8, 0x4f, 0xae, 0x61, 0xee, 0x54, 0x67, 0xfb,
  0xa3, 0xcd, 0x17, 0x62, 0x5f, 0x23, 0x6a, 0xfe, 0x69, 0x31, 0xfd, 0x6c, 0x9c
]);
pub const SPEC_da42ce1478ab: BindingSpec = BindingSpec::new(
  ID_da42ce1478ab,
  BindingKind::Direct,
  ABI_da42ce1478ab,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_da42ce1478ab {
  const SPEC: BindingSpec = SPEC_da42ce1478ab;
}

pub struct Binding_03a19003fd66;
pub const ID_03a19003fd66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "ToggleVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.ToggleVisibility(System.Boolean)"
);
pub const ABI_03a19003fd66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x62, 0x1f, 0xcf, 0x32, 0xaa, 0x99, 0x17, 0x38, 0x44, 0x1c, 0xb5, 0x63, 0x74, 0xc3, 0x0d, 0x10, 0xbd, 0xa3,
  0xc6, 0xfa, 0xc8, 0x6d, 0x94, 0xfd, 0xa4, 0xaa, 0x04, 0xbe, 0x23, 0x3c, 0xf9
]);
pub const SPEC_03a19003fd66: BindingSpec = BindingSpec::new(
  ID_03a19003fd66,
  BindingKind::Direct,
  ABI_03a19003fd66,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_03a19003fd66 {
  const SPEC: BindingSpec = SPEC_03a19003fd66;
}

pub struct Binding_449b3021046f;
pub const ID_449b3021046f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "UpdateFromTimeline",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.UpdateFromTimeline"
);
pub const ABI_449b3021046f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x18, 0x84, 0xf8, 0xe6, 0xf2, 0x8d, 0x12, 0x7b, 0xa2, 0x13, 0x3a, 0x6d, 0x99, 0xf5, 0x08, 0x76, 0x08, 0x6c,
  0xe9, 0x7c, 0x03, 0x65, 0x40, 0x7b, 0x3d, 0x53, 0x50, 0xf4, 0xb0, 0xe5, 0x1f
]);
pub const SPEC_449b3021046f: BindingSpec = BindingSpec::new(
  ID_449b3021046f,
  BindingKind::Virtual,
  ABI_449b3021046f,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_449b3021046f {
  const SPEC: BindingSpec = SPEC_449b3021046f;
}

pub struct Binding_2ee97addc22b;
pub const ID_2ee97addc22b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "Draw",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.Draw(System.Boolean)"
);
pub const ABI_2ee97addc22b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x3c, 0xe7, 0x3c, 0xa0, 0x05, 0xb3, 0xd6, 0x4d, 0xb2, 0x04, 0x66, 0xcf, 0x53, 0x34, 0x5b, 0x94, 0x11, 0x9f,
  0x53, 0x45, 0x81, 0x56, 0xbf, 0x0e, 0xe7, 0x23, 0x3d, 0x56, 0xef, 0xa6, 0xd6
]);
pub const SPEC_2ee97addc22b: BindingSpec = BindingSpec::new(
  ID_2ee97addc22b,
  BindingKind::Direct,
  ABI_2ee97addc22b,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_2ee97addc22b {
  const SPEC: BindingSpec = SPEC_2ee97addc22b;
}

pub struct Binding_d7f6b180b4db;
pub const ID_d7f6b180b4db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.AtkServer*"
);
pub const ABI_d7f6b180b4db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x27, 0xb0, 0x68, 0x46, 0x3d, 0x38, 0xad, 0x7f, 0x7e, 0x7a, 0xd1, 0x87, 0xa5, 0xea, 0x2c, 0x88, 0xe2, 0xcb,
  0xaf, 0x12, 0x88, 0x32, 0x33, 0x7b, 0x35, 0xcd, 0x10, 0x74, 0xbc, 0x35, 0x81
]);
pub const SPEC_d7f6b180b4db: BindingSpec = BindingSpec::new(
  ID_d7f6b180b4db,
  BindingKind::Virtual,
  ABI_d7f6b180b4db,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_d7f6b180b4db {
  const SPEC: BindingSpec = SPEC_d7f6b180b4db;
}

pub struct Binding_e90a3159dd7e;
pub const ID_e90a3159dd7e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "LoadShaders",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.LoadShaders~System.Boolean"
);
pub const ABI_e90a3159dd7e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0xdb, 0x36, 0x94, 0x4c, 0xaf, 0xeb, 0xb3, 0x2f, 0x3f, 0x4f, 0x4c, 0xf9, 0x3f, 0x6f, 0x7f, 0x20, 0x27, 0x3b,
  0x09, 0x00, 0x40, 0x4a, 0x43, 0x3f, 0x69, 0xa4, 0x87, 0x4f, 0x18, 0xc5, 0xc8
]);
pub const SPEC_e90a3159dd7e: BindingSpec = BindingSpec::new(
  ID_e90a3159dd7e,
  BindingKind::Direct,
  ABI_e90a3159dd7e,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_e90a3159dd7e {
  const SPEC: BindingSpec = SPEC_e90a3159dd7e;
}

pub struct Binding_f544fd128492;
pub const ID_f544fd128492: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "ProcessUICommands",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.ProcessUICommands(System.Boolean)"
);
pub const ABI_f544fd128492: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0xd5, 0x1e, 0x83, 0x4f, 0xc6, 0xbc, 0x88, 0xf9, 0x42, 0x34, 0x9b, 0x28, 0x6e, 0xb5, 0xab, 0xc9, 0x66, 0x5a,
  0xa8, 0xe3, 0x97, 0x9c, 0x2f, 0xeb, 0xc9, 0x92, 0xa2, 0xed, 0x67, 0xce, 0x92
]);
pub const SPEC_f544fd128492: BindingSpec = BindingSpec::new(
  ID_f544fd128492,
  BindingKind::Direct,
  ABI_f544fd128492,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_f544fd128492 {
  const SPEC: BindingSpec = SPEC_f544fd128492;
}

pub struct Binding_c58d98440225;
pub const ID_c58d98440225: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "ProcessUICommandsAlt",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.ProcessUICommandsAlt(System.Boolean)"
);
pub const ABI_c58d98440225: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x3b, 0xf5, 0x5d, 0xfb, 0xa7, 0x3e, 0x09, 0xda, 0x77, 0x31, 0x62, 0x21, 0x8b, 0x81, 0x82, 0x34, 0xbd, 0x3f,
  0xb2, 0x51, 0xa7, 0x07, 0x22, 0x05, 0xc6, 0x98, 0x21, 0x16, 0xdb, 0xd1, 0x9f
]);
pub const SPEC_c58d98440225: BindingSpec = BindingSpec::new(
  ID_c58d98440225,
  BindingKind::Direct,
  ABI_c58d98440225,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_c58d98440225 {
  const SPEC: BindingSpec = SPEC_c58d98440225;
}

pub struct Binding_0fdd6ea1510a;
pub const ID_0fdd6ea1510a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkServer",
  "SetDrawState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.SetDrawState(FFXIVClientStructs.FFXIV.Component.GUI.AtkServer.DrawState*,System.Byte)"
);
pub const ABI_0fdd6ea1510a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0x32, 0x50, 0xe8, 0x7d, 0x9c, 0xb6, 0x7e, 0x52, 0xf7, 0x0a, 0x01, 0xa1, 0x93, 0xd4, 0x31, 0xeb, 0xe9, 0x51,
  0x62, 0x04, 0x9c, 0x60, 0x67, 0x71, 0xf6, 0xff, 0x40, 0x0b, 0x12, 0x27, 0x86
]);
pub const SPEC_0fdd6ea1510a: BindingSpec = BindingSpec::new(
  ID_0fdd6ea1510a,
  BindingKind::Direct,
  ABI_0fdd6ea1510a,
  super::layouts_023::Layout_7b68a3db1464
);
impl Binding for Binding_0fdd6ea1510a {
  const SPEC: BindingSpec = SPEC_0fdd6ea1510a;
}

pub struct Binding_7d704eea46cf;
pub const ID_7d704eea46cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Clear"
);
pub const ABI_7d704eea46cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x35, 0x46, 0x1d, 0x80, 0x06, 0x61, 0xcd, 0xa5, 0xd6, 0xf4, 0x49, 0xcc, 0xe3, 0x84, 0x5e, 0x8b, 0x40, 0xb9,
  0x27, 0x16, 0x02, 0xc8, 0x04, 0x14, 0x0a, 0xfa, 0xf3, 0xea, 0x2c, 0x36, 0x04
]);
pub const SPEC_7d704eea46cf: BindingSpec = BindingSpec::new(
  ID_7d704eea46cf,
  BindingKind::Direct,
  ABI_7d704eea46cf,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_7d704eea46cf {
  const SPEC: BindingSpec = SPEC_7d704eea46cf;
}

pub struct Binding_673cb576e5ff;
pub const ID_673cb576e5ff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween*"
);
pub const ABI_673cb576e5ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0x48, 0x40, 0x3e, 0xc9, 0x5c, 0x67, 0x97, 0x22, 0xae, 0x73, 0xb5, 0x85, 0xa6, 0x15, 0x57, 0x15, 0x60, 0x7d,
  0xff, 0x62, 0xd8, 0x60, 0x54, 0xa0, 0x6a, 0xf8, 0xf7, 0xbd, 0x8e, 0x7e, 0xf8
]);
pub const SPEC_673cb576e5ff: BindingSpec = BindingSpec::new(
  ID_673cb576e5ff,
  BindingKind::Direct,
  ABI_673cb576e5ff,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_673cb576e5ff {
  const SPEC: BindingSpec = SPEC_673cb576e5ff;
}

pub struct Binding_8cac63f825f6;
pub const ID_8cac63f825f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween*"
);
pub const ABI_8cac63f825f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x43, 0xc8, 0xf4, 0x98, 0x3f, 0xea, 0xfd, 0x9d, 0x95, 0x4a, 0x8e, 0x54, 0xd4, 0x51, 0x89, 0xfa, 0xa7, 0x91,
  0x05, 0xf0, 0x8f, 0x52, 0x47, 0x2a, 0x3f, 0x81, 0xdb, 0x2a, 0x7f, 0x41, 0xfd
]);
pub const SPEC_8cac63f825f6: BindingSpec = BindingSpec::new(
  ID_8cac63f825f6,
  BindingKind::Virtual,
  ABI_8cac63f825f6,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_8cac63f825f6 {
  const SPEC: BindingSpec = SPEC_8cac63f825f6;
}

pub struct Binding_c892425c0c11;
pub const ID_c892425c0c11: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Execute",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Execute"
);
pub const ABI_c892425c0c11: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x41, 0x55, 0x33, 0xdd, 0x32, 0x41, 0x52, 0xdf, 0x18, 0xb0, 0x6b, 0x9b, 0x1d, 0xa2, 0x43, 0xd3, 0x6b, 0x6c, 0x6b,
  0x34, 0x05, 0x13, 0x60, 0x56, 0x74, 0x49, 0xd0, 0x40, 0x7b, 0x6f, 0xe0, 0x28
]);
pub const SPEC_c892425c0c11: BindingSpec = BindingSpec::new(
  ID_c892425c0c11,
  BindingKind::Direct,
  ABI_c892425c0c11,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_c892425c0c11 {
  const SPEC: BindingSpec = SPEC_c892425c0c11;
}

pub struct Binding_15b0654866b5;
pub const ID_15b0654866b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Prepare",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Prepare(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,FFXIVClientStructs.FFXIV.Component.GUI.SimpleTweenValue*,System.UInt32,System.Single)"
);
pub const ABI_15b0654866b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0xb9, 0x03, 0xdf, 0xa6, 0x87, 0x10, 0x3c, 0x80, 0x98, 0xfb, 0x25, 0x94, 0xf9, 0x10, 0x3b, 0x5b, 0x79, 0x72,
  0x3f, 0x19, 0xd3, 0x2f, 0x0d, 0x74, 0xf6, 0xef, 0xec, 0xac, 0xbc, 0x1f, 0x24
]);
pub const SPEC_15b0654866b5: BindingSpec = BindingSpec::new(
  ID_15b0654866b5,
  BindingKind::Direct,
  ABI_15b0654866b5,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_15b0654866b5 {
  const SPEC: BindingSpec = SPEC_15b0654866b5;
}

pub struct Binding_3827b11a2a3f;
pub const ID_3827b11a2a3f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkSimpleTween",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkSimpleTween.Update(System.Single)"
);
pub const ABI_3827b11a2a3f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xf1, 0xff, 0x79, 0x11, 0x45, 0x15, 0xce, 0xfe, 0x8a, 0xdd, 0x5a, 0xa0, 0x67, 0x27, 0x50, 0x3b, 0x5c, 0xbf,
  0x66, 0xfb, 0xc4, 0x54, 0xca, 0xd0, 0xd5, 0x8a, 0xa4, 0x9b, 0x50, 0x49, 0xb4
]);
pub const SPEC_3827b11a2a3f: BindingSpec = BindingSpec::new(
  ID_3827b11a2a3f,
  BindingKind::Direct,
  ABI_3827b11a2a3f,
  super::layouts_023::Layout_e8f7e23b94d2
);
impl Binding for Binding_3827b11a2a3f {
  const SPEC: BindingSpec = SPEC_3827b11a2a3f;
}

pub struct Binding_4c27dc250afb;
pub const ID_4c27dc250afb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "AcquireFilter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.AcquireFilter(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_4c27dc250afb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0xb7, 0x20, 0xac, 0xc8, 0x72, 0xdb, 0x3a, 0x66, 0xf7, 0xc2, 0xab, 0xf0, 0xf6, 0x52, 0x42, 0x95, 0x28, 0x5a,
  0xd2, 0xa2, 0x54, 0x1f, 0x53, 0x3d, 0x0b, 0x15, 0x96, 0x3e, 0x0c, 0x90, 0xcf
]);
pub const SPEC_4c27dc250afb: BindingSpec = BindingSpec::new(
  ID_4c27dc250afb,
  BindingKind::Direct,
  ABI_4c27dc250afb,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_4c27dc250afb {
  const SPEC: BindingSpec = SPEC_4c27dc250afb;
}

pub struct Binding_548fc60f4d5d;
pub const ID_548fc60f4d5d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "AcquireScreenFrame",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.AcquireScreenFrame"
);
pub const ABI_548fc60f4d5d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x6c, 0x99, 0x13, 0x06, 0x13, 0x6d, 0xf6, 0x11, 0xe0, 0x7e, 0xad, 0xfc, 0x8b, 0x47, 0x45, 0xfb, 0x39, 0x79,
  0x6c, 0x09, 0xbe, 0xda, 0xc3, 0xf3, 0xd4, 0xb0, 0xb0, 0xc2, 0xe3, 0xe4, 0x37
]);
pub const SPEC_548fc60f4d5d: BindingSpec = BindingSpec::new(
  ID_548fc60f4d5d,
  BindingKind::Direct,
  ABI_548fc60f4d5d,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_548fc60f4d5d {
  const SPEC: BindingSpec = SPEC_548fc60f4d5d;
}

pub struct Binding_dfc06056f6e5;
pub const ID_dfc06056f6e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "AcquireSystemFilter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.AcquireSystemFilter"
);
pub const ABI_dfc06056f6e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x0a, 0x4d, 0x1d, 0x0e, 0xe5, 0x2b, 0x15, 0x01, 0x2e, 0x18, 0x15, 0xb1, 0x0c, 0x47, 0xc4, 0xf0, 0xba, 0xad,
  0x6e, 0xd3, 0xe3, 0x31, 0xf3, 0xab, 0x75, 0x8c, 0xbd, 0xfb, 0x86, 0x8b, 0x43
]);
pub const SPEC_dfc06056f6e5: BindingSpec = BindingSpec::new(
  ID_dfc06056f6e5,
  BindingKind::Direct,
  ABI_dfc06056f6e5,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_dfc06056f6e5 {
  const SPEC: BindingSpec = SPEC_dfc06056f6e5;
}

pub struct Binding_a4a3d446b948;
pub const ID_a4a3d446b948: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "CanAddonReceiveInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.CanAddonReceiveInput(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)~System.Boolean"
);
pub const ABI_a4a3d446b948: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x4f, 0x77, 0x18, 0x7d, 0x48, 0xe7, 0x1d, 0x3e, 0x06, 0x74, 0x0d, 0xd9, 0xc3, 0xb5, 0xa7, 0x8f, 0x76, 0x31,
  0xd9, 0xfc, 0x1d, 0xe5, 0x6c, 0xe7, 0x3a, 0x4d, 0xf1, 0x28, 0xc3, 0x80, 0x5d
]);
pub const SPEC_a4a3d446b948: BindingSpec = BindingSpec::new(
  ID_a4a3d446b948,
  BindingKind::Direct,
  ABI_a4a3d446b948,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_a4a3d446b948 {
  const SPEC: BindingSpec = SPEC_a4a3d446b948;
}

pub struct Binding_c3bb418e66d5;
pub const ID_c3bb418e66d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "ClearAdditionalFilterAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.ClearAdditionalFilterAddon(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_c3bb418e66d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xf2, 0x23, 0xce, 0xb4, 0x96, 0x42, 0x90, 0xa1, 0x27, 0x14, 0x20, 0x4f, 0x82, 0xdb, 0x94, 0x0a, 0x53, 0x80,
  0xe0, 0xef, 0x78, 0x41, 0xfd, 0x9a, 0x7b, 0xed, 0x9a, 0xe1, 0x39, 0x01, 0xe4
]);
pub const SPEC_c3bb418e66d5: BindingSpec = BindingSpec::new(
  ID_c3bb418e66d5,
  BindingKind::Direct,
  ABI_c3bb418e66d5,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_c3bb418e66d5 {
  const SPEC: BindingSpec = SPEC_c3bb418e66d5;
}

pub struct Binding_385db50646be;
pub const ID_385db50646be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "ReleaseFilter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.ReleaseFilter(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_385db50646be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0xc0, 0x30, 0x70, 0xf9, 0xcf, 0x48, 0xad, 0xc4, 0x99, 0xa1, 0xe2, 0x36, 0x7a, 0x93, 0x7d, 0x6a, 0xd9, 0x4c,
  0x50, 0xab, 0x4b, 0xdd, 0xdd, 0x44, 0x03, 0x8f, 0x87, 0xaf, 0xe0, 0xdd, 0xb4
]);
pub const SPEC_385db50646be: BindingSpec = BindingSpec::new(
  ID_385db50646be,
  BindingKind::Direct,
  ABI_385db50646be,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_385db50646be {
  const SPEC: BindingSpec = SPEC_385db50646be;
}

pub struct Binding_927d24838ccd;
pub const ID_927d24838ccd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "ReleaseScreenFrame",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.ReleaseScreenFrame"
);
pub const ABI_927d24838ccd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0xbd, 0xc7, 0x8f, 0xd8, 0x09, 0x1a, 0x30, 0xa4, 0xd6, 0xcf, 0xa2, 0x12, 0x61, 0x40, 0x26, 0x79, 0x16, 0xdf,
  0x23, 0x51, 0xa3, 0xad, 0x1e, 0x9d, 0xdb, 0x84, 0x7b, 0x18, 0x18, 0xbc, 0x9d
]);
pub const SPEC_927d24838ccd: BindingSpec = BindingSpec::new(
  ID_927d24838ccd,
  BindingKind::Direct,
  ABI_927d24838ccd,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_927d24838ccd {
  const SPEC: BindingSpec = SPEC_927d24838ccd;
}
