#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_f8badcf1e6ef;
pub const ID_f8badcf1e6ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Open",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Open(System.UInt32)~System.Boolean"
);
pub const ABI_f8badcf1e6ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xc0, 0xde, 0x5f, 0xf6, 0xdf, 0x18, 0x61, 0x77, 0x6b, 0x9e, 0xa3, 0xc4, 0x17, 0x33, 0x5b, 0xcc, 0xb0, 0xea,
  0x2f, 0x15, 0x78, 0x39, 0x1e, 0x67, 0x1c, 0x58, 0xac, 0x28, 0x78, 0xbf, 0x38
]);
pub const SPEC_f8badcf1e6ef: BindingSpec = BindingSpec::new(
  ID_f8badcf1e6ef,
  BindingKind::Virtual,
  ABI_f8badcf1e6ef,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_f8badcf1e6ef {
  const SPEC: BindingSpec = SPEC_f8badcf1e6ef;
}

pub struct Binding_a44e4d0e6a6d;
pub const ID_a44e4d0e6a6d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "PlaySoundEffect",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.PlaySoundEffect(System.Int32)"
);
pub const ABI_a44e4d0e6a6d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x30, 0x11, 0x81, 0x22, 0x38, 0x8f, 0xa8, 0xa9, 0x5e, 0x96, 0xa4, 0x04, 0x3f, 0xae, 0x62, 0x3a, 0xb5, 0xa0,
  0x20, 0x44, 0xf3, 0xf7, 0xa4, 0x7e, 0xa0, 0xf0, 0x0c, 0x36, 0x62, 0x2f, 0x8e
]);
pub const SPEC_a44e4d0e6a6d: BindingSpec = BindingSpec::new(
  ID_a44e4d0e6a6d,
  BindingKind::Virtual,
  ABI_a44e4d0e6a6d,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a44e4d0e6a6d {
  const SPEC: BindingSpec = SPEC_a44e4d0e6a6d;
}

pub struct Binding_8a202a2a8f03;
pub const ID_8a202a2a8f03: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetAlpha",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetAlpha(System.Byte)"
);
pub const ABI_8a202a2a8f03: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0xfb, 0x0d, 0xad, 0xcf, 0x88, 0xc1, 0x55, 0xef, 0x01, 0x57, 0x50, 0x2f, 0x10, 0xf5, 0xd0, 0xff, 0x16, 0xc9,
  0xa1, 0x4c, 0xee, 0xf4, 0xc5, 0x3d, 0xaa, 0x01, 0x85, 0xbd, 0x95, 0x50, 0x31
]);
pub const SPEC_8a202a2a8f03: BindingSpec = BindingSpec::new(
  ID_8a202a2a8f03,
  BindingKind::Virtual,
  ABI_8a202a2a8f03,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_8a202a2a8f03 {
  const SPEC: BindingSpec = SPEC_8a202a2a8f03;
}

pub struct Binding_b203684f52f5;
pub const ID_b203684f52f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetAtkValues",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetAtkValues(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_b203684f52f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0xca, 0x81, 0x76, 0xf4, 0x77, 0x59, 0xdb, 0xfd, 0xdc, 0x79, 0x92, 0x1c, 0x64, 0x5a, 0x60, 0xee, 0xfc, 0x5e,
  0x5b, 0x7c, 0xc2, 0x6d, 0x85, 0x54, 0x8b, 0xf7, 0xe5, 0x9d, 0x1e, 0x1a, 0xf8
]);
pub const SPEC_b203684f52f5: BindingSpec = BindingSpec::new(
  ID_b203684f52f5,
  BindingKind::Direct,
  ABI_b203684f52f5,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_b203684f52f5 {
  const SPEC: BindingSpec = SPEC_b203684f52f5;
}

pub struct Binding_405de7ea5594;
pub const ID_405de7ea5594: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetCloseTransition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetCloseTransition(System.Single,System.Int16,System.Int16,System.Single)"
);
pub const ABI_405de7ea5594: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Float(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0x94, 0xb7, 0x2b, 0xd8, 0x89, 0x56, 0xac, 0x93, 0xe2, 0x39, 0x3d, 0xc4, 0x56, 0x89, 0x69, 0xbe, 0x10, 0x47,
  0x18, 0xf0, 0x8c, 0x21, 0xab, 0x7b, 0xfd, 0x27, 0x2e, 0xf0, 0xb5, 0xb4, 0x5e
]);
pub const SPEC_405de7ea5594: BindingSpec = BindingSpec::new(
  ID_405de7ea5594,
  BindingKind::Direct,
  ABI_405de7ea5594,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_405de7ea5594 {
  const SPEC: BindingSpec = SPEC_405de7ea5594;
}

pub struct Binding_7996753c8069;
pub const ID_7996753c8069: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetComponentFocusNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetComponentFocusNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*)"
);
pub const ABI_7996753c8069: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0x2f, 0x06, 0x50, 0xe1, 0x9d, 0x13, 0x83, 0x14, 0xc6, 0x5d, 0x23, 0x24, 0xae, 0x7e, 0xe1, 0x62, 0xdb, 0xb4,
  0xec, 0xda, 0xd1, 0xb1, 0x96, 0x54, 0x71, 0x86, 0x8a, 0xfe, 0x32, 0xc8, 0x5b
]);
pub const SPEC_7996753c8069: BindingSpec = BindingSpec::new(
  ID_7996753c8069,
  BindingKind::Direct,
  ABI_7996753c8069,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_7996753c8069 {
  const SPEC: BindingSpec = SPEC_7996753c8069;
}

pub struct Binding_350cddcad8ab;
pub const ID_350cddcad8ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetDepthLayer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetDepthLayer(System.UInt32)~System.Boolean"
);
pub const ABI_350cddcad8ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x87, 0x70, 0x11, 0xcc, 0x14, 0xa4, 0x49, 0x9c, 0xf5, 0x2a, 0xc6, 0xb0, 0x1c, 0xe9, 0x1d, 0xbf, 0xf8, 0x5c,
  0xef, 0xb0, 0x99, 0xe0, 0xd8, 0x6a, 0x80, 0x12, 0xda, 0x5c, 0x1d, 0x59, 0x48
]);
pub const SPEC_350cddcad8ab: BindingSpec = BindingSpec::new(
  ID_350cddcad8ab,
  BindingKind::Virtual,
  ABI_350cddcad8ab,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_350cddcad8ab {
  const SPEC: BindingSpec = SPEC_350cddcad8ab;
}

pub struct Binding_3bbe4911140d;
pub const ID_3bbe4911140d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetFocusNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetFocusNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,System.Boolean,System.UInt32)~System.Boolean"
);
pub const ABI_3bbe4911140d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x31, 0x6f, 0x04, 0x0e, 0xb3, 0xcf, 0x6b, 0x71, 0x00, 0xa1, 0x15, 0xad, 0x22, 0x6e, 0x89, 0xdc, 0x1d, 0x0f,
  0xc8, 0xc9, 0x16, 0x06, 0x40, 0x77, 0x07, 0xc6, 0x90, 0x34, 0x7a, 0xa4, 0x0b
]);
pub const SPEC_3bbe4911140d: BindingSpec = BindingSpec::new(
  ID_3bbe4911140d,
  BindingKind::Direct,
  ABI_3bbe4911140d,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_3bbe4911140d {
  const SPEC: BindingSpec = SPEC_3bbe4911140d;
}

pub struct Binding_a8a6c51f83a3;
pub const ID_a8a6c51f83a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetOpenTransition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetOpenTransition(System.Single,System.Int16,System.Int16,System.Single)"
);
pub const ABI_a8a6c51f83a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Float(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xc2, 0xf5, 0x0f, 0x53, 0x09, 0xb3, 0x02, 0x9e, 0xfc, 0x53, 0x64, 0x89, 0xd7, 0xc1, 0x6f, 0x08, 0x81, 0x97,
  0xa3, 0xef, 0x5d, 0xf3, 0x99, 0xf4, 0x34, 0x66, 0x68, 0x99, 0x2e, 0x47, 0x33
]);
pub const SPEC_a8a6c51f83a3: BindingSpec = BindingSpec::new(
  ID_a8a6c51f83a3,
  BindingKind::Direct,
  ABI_a8a6c51f83a3,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a8a6c51f83a3 {
  const SPEC: BindingSpec = SPEC_a8a6c51f83a3;
}

pub struct Binding_bb5f42df499e;
pub const ID_bb5f42df499e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetOperationGuide",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetOperationGuide(FFXIVClientStructs.FFXIV.Component.GUI.OperationGuide*)~System.Boolean"
);
pub const ABI_bb5f42df499e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xcc, 0xf3, 0xf0, 0xa3, 0x97, 0xcb, 0xcf, 0xd1, 0x7b, 0x53, 0xae, 0x1e, 0xac, 0x73, 0xad, 0x26, 0xb1, 0x9e,
  0x4d, 0x90, 0xd2, 0x3e, 0x36, 0xbf, 0x67, 0x19, 0x49, 0x73, 0xde, 0x71, 0x22
]);
pub const SPEC_bb5f42df499e: BindingSpec = BindingSpec::new(
  ID_bb5f42df499e,
  BindingKind::Direct,
  ABI_bb5f42df499e,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_bb5f42df499e {
  const SPEC: BindingSpec = SPEC_bb5f42df499e;
}

pub struct Binding_46a45a7593fb;
pub const ID_46a45a7593fb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetPosition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetPosition(System.Int16,System.Int16)"
);
pub const ABI_46a45a7593fb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x74, 0x29, 0x2f, 0x14, 0x4f, 0x9c, 0x90, 0x75, 0x72, 0xef, 0x16, 0xe4, 0xf3, 0x33, 0xfe, 0x03, 0x7c, 0x2e,
  0x99, 0xf2, 0xfb, 0xfa, 0xdb, 0x5d, 0x79, 0xef, 0x36, 0x5d, 0x82, 0xee, 0x2d
]);
pub const SPEC_46a45a7593fb: BindingSpec = BindingSpec::new(
  ID_46a45a7593fb,
  BindingKind::Virtual,
  ABI_46a45a7593fb,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_46a45a7593fb {
  const SPEC: BindingSpec = SPEC_46a45a7593fb;
}

pub struct Binding_b3dc08baba4b;
pub const ID_b3dc08baba4b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetScale(System.Single,System.Boolean)"
);
pub const ABI_b3dc08baba4b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x02, 0xdc, 0x6f, 0xe2, 0x9a, 0x98, 0x58, 0xa0, 0xe7, 0x90, 0xb9, 0xb0, 0x69, 0x66, 0x28, 0xd5, 0x78, 0xe2,
  0x1f, 0xdb, 0x83, 0x6b, 0x9c, 0x18, 0x1e, 0xdb, 0x86, 0x29, 0x50, 0x1e, 0x84
]);
pub const SPEC_b3dc08baba4b: BindingSpec = BindingSpec::new(
  ID_b3dc08baba4b,
  BindingKind::Virtual,
  ABI_b3dc08baba4b,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_b3dc08baba4b {
  const SPEC: BindingSpec = SPEC_b3dc08baba4b;
}

pub struct Binding_0f31d83b85d5;
pub const ID_0f31d83b85d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetScaleToHudLayoutScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetScaleToHudLayoutScale~System.SByte"
);
pub const ABI_0f31d83b85d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x12, 0x83, 0xfd, 0x1f, 0x35, 0xce, 0xcd, 0x3d, 0x9e, 0x2c, 0xdc, 0x8e, 0xbe, 0x95, 0xda, 0x4d, 0x8d, 0xa7,
  0x88, 0x12, 0x66, 0x5a, 0xd1, 0x0c, 0x12, 0x6f, 0x2b, 0xe8, 0x56, 0x50, 0xc5
]);
pub const SPEC_0f31d83b85d5: BindingSpec = BindingSpec::new(
  ID_0f31d83b85d5,
  BindingKind::Virtual,
  ABI_0f31d83b85d5,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_0f31d83b85d5 {
  const SPEC: BindingSpec = SPEC_0f31d83b85d5;
}

pub struct Binding_d53b2499b5b3;
pub const ID_d53b2499b5b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetSize(System.UInt16,System.UInt16)"
);
pub const ABI_d53b2499b5b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x44, 0x77, 0xa5, 0xa9, 0x73, 0x86, 0x44, 0x9f, 0xfa, 0x82, 0x5d, 0x0f, 0x68, 0xea, 0x9c, 0x67, 0x50, 0xae,
  0xf4, 0xac, 0x0b, 0x00, 0x94, 0x55, 0x7c, 0x44, 0x84, 0x30, 0x1f, 0xad, 0x3e
]);
pub const SPEC_d53b2499b5b3: BindingSpec = BindingSpec::new(
  ID_d53b2499b5b3,
  BindingKind::Direct,
  ABI_d53b2499b5b3,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_d53b2499b5b3 {
  const SPEC: BindingSpec = SPEC_d53b2499b5b3;
}

pub struct Binding_74d0c79dfd20;
pub const ID_74d0c79dfd20: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetSizeFromConfig",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetSizeFromConfig(System.Single,System.Single)"
);
pub const ABI_74d0c79dfd20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0xf5, 0x39, 0x2e, 0xe5, 0xa2, 0x05, 0xb7, 0xae, 0x20, 0x53, 0xba, 0x5d, 0x84, 0x8c, 0xff, 0x90, 0x5c, 0xd6,
  0x09, 0xdd, 0xdb, 0x00, 0x33, 0xec, 0xfa, 0x2f, 0x4e, 0x65, 0xd6, 0x40, 0x52
]);
pub const SPEC_74d0c79dfd20: BindingSpec = BindingSpec::new(
  ID_74d0c79dfd20,
  BindingKind::Virtual,
  ABI_74d0c79dfd20,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_74d0c79dfd20 {
  const SPEC: BindingSpec = SPEC_74d0c79dfd20;
}

pub struct Binding_794f50d37902;
pub const ID_794f50d37902: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetX",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetX(System.Int16)"
);
pub const ABI_794f50d37902: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0xa0, 0x44, 0x4a, 0x0c, 0xfd, 0x15, 0x0f, 0x9a, 0x8f, 0x0a, 0x06, 0xc0, 0x45, 0x2d, 0x2d, 0x32, 0xde, 0x40,
  0x58, 0xe4, 0xf9, 0x74, 0xe8, 0xa7, 0xd9, 0xf1, 0x2a, 0xe1, 0x5b, 0x98, 0xae
]);
pub const SPEC_794f50d37902: BindingSpec = BindingSpec::new(
  ID_794f50d37902,
  BindingKind::Virtual,
  ABI_794f50d37902,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_794f50d37902 {
  const SPEC: BindingSpec = SPEC_794f50d37902;
}

pub struct Binding_9013c4d1bd90;
pub const ID_9013c4d1bd90: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SetY",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SetY(System.Int16)"
);
pub const ABI_9013c4d1bd90: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xde, 0x84, 0x4f, 0x6b, 0x86, 0x9a, 0xfa, 0xd0, 0x41, 0x3b, 0xb1, 0x81, 0xf3, 0x08, 0x4d, 0x02, 0x2e, 0x74,
  0x2d, 0xeb, 0x72, 0x07, 0xb2, 0xee, 0xef, 0xc5, 0x2d, 0xb0, 0x0c, 0xdc, 0x30
]);
pub const SPEC_9013c4d1bd90: BindingSpec = BindingSpec::new(
  ID_9013c4d1bd90,
  BindingKind::Virtual,
  ABI_9013c4d1bd90,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_9013c4d1bd90 {
  const SPEC: BindingSpec = SPEC_9013c4d1bd90;
}

pub struct Binding_7809479aae50;
pub const ID_7809479aae50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "ShouldAllowCursorFocus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.ShouldAllowCursorFocus~System.Boolean"
);
pub const ABI_7809479aae50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0xe5, 0x4f, 0xab, 0x72, 0x37, 0x0f, 0x9b, 0xd3, 0x34, 0xbf, 0x90, 0x62, 0xec, 0xd7, 0xf9, 0x5b, 0x1f, 0xca,
  0xa4, 0x51, 0x6a, 0x93, 0x07, 0x3f, 0x49, 0xca, 0x4d, 0xbf, 0xbb, 0x28, 0xe5
]);
pub const SPEC_7809479aae50: BindingSpec = BindingSpec::new(
  ID_7809479aae50,
  BindingKind::Virtual,
  ABI_7809479aae50,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_7809479aae50 {
  const SPEC: BindingSpec = SPEC_7809479aae50;
}

pub struct Binding_a6ccc6cc5aa3;
pub const ID_a6ccc6cc5aa3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "ShouldCollideWithWindow",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.ShouldCollideWithWindow(FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionNode*)~System.Boolean"
);
pub const ABI_a6ccc6cc5aa3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0xa4, 0x27, 0x4e, 0x48, 0x6e, 0x6b, 0x41, 0x62, 0xfe, 0xf4, 0x97, 0xde, 0x38, 0x9c, 0x00, 0x92, 0x30, 0x04,
  0xe9, 0x70, 0x2c, 0x09, 0x21, 0x79, 0xeb, 0x7e, 0x0d, 0xdb, 0x0c, 0x4e, 0xf4
]);
pub const SPEC_a6ccc6cc5aa3: BindingSpec = BindingSpec::new(
  ID_a6ccc6cc5aa3,
  BindingKind::Virtual,
  ABI_a6ccc6cc5aa3,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a6ccc6cc5aa3 {
  const SPEC: BindingSpec = SPEC_a6ccc6cc5aa3;
}

pub struct Binding_bb7c8853b3e5;
pub const ID_bb7c8853b3e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "ShouldIgnoreInputs",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.ShouldIgnoreInputs~System.Boolean"
);
pub const ABI_bb7c8853b3e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x2f, 0xef, 0x86, 0x0a, 0xe7, 0xad, 0x39, 0xe8, 0x67, 0x03, 0x23, 0xd0, 0xc4, 0x15, 0x66, 0xa5, 0x5a, 0x6b,
  0xff, 0xa3, 0xac, 0xc8, 0x13, 0xd6, 0x90, 0x3e, 0x62, 0x16, 0xde, 0xdc, 0x45
]);
pub const SPEC_bb7c8853b3e5: BindingSpec = BindingSpec::new(
  ID_bb7c8853b3e5,
  BindingKind::Virtual,
  ABI_bb7c8853b3e5,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_bb7c8853b3e5 {
  const SPEC: BindingSpec = SPEC_bb7c8853b3e5;
}

pub struct Binding_e3de768ee37e;
pub const ID_e3de768ee37e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Show",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Show(System.Boolean,System.UInt32)"
);
pub const ABI_e3de768ee37e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x6b, 0x12, 0x41, 0x10, 0xa2, 0x89, 0xef, 0xb6, 0x73, 0xae, 0xa2, 0xf9, 0x4e, 0x8d, 0xdc, 0xd8, 0xc9, 0xb4,
  0xe1, 0x14, 0xd3, 0x51, 0xcd, 0xe7, 0x53, 0x81, 0xf9, 0xc1, 0x2f, 0x72, 0x73
]);
pub const SPEC_e3de768ee37e: BindingSpec = BindingSpec::new(
  ID_e3de768ee37e,
  BindingKind::Virtual,
  ABI_e3de768ee37e,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_e3de768ee37e {
  const SPEC: BindingSpec = SPEC_e3de768ee37e;
}

pub struct Binding_fbd29e8f31ac;
pub const ID_fbd29e8f31ac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "SubscribeAtkArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.SubscribeAtkArrayData(System.Byte,System.Byte)"
);
pub const ABI_fbd29e8f31ac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x24, 0xe9, 0xe1, 0x12, 0x71, 0x2e, 0xf8, 0x8e, 0x75, 0xc9, 0x2c, 0x11, 0xa2, 0xf2, 0x70, 0x1b, 0x9a, 0xf1,
  0xcd, 0x2a, 0xd5, 0x7b, 0xbd, 0xcf, 0x6a, 0x85, 0x6a, 0xdc, 0x2b, 0x82, 0x30
]);
pub const SPEC_fbd29e8f31ac: BindingSpec = BindingSpec::new(
  ID_fbd29e8f31ac,
  BindingKind::Direct,
  ABI_fbd29e8f31ac,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_fbd29e8f31ac {
  const SPEC: BindingSpec = SPEC_fbd29e8f31ac;
}

pub struct Binding_930e0365d7fa;
pub const ID_930e0365d7fa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "UnsubscribeAtkArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.UnsubscribeAtkArrayData(System.Byte,System.Byte,System.Boolean)"
);
pub const ABI_930e0365d7fa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x05, 0xdc, 0xf6, 0xc1, 0xc5, 0x67, 0x92, 0x0b, 0xa5, 0x35, 0x71, 0x16, 0x36, 0x5f, 0x07, 0xc0, 0xcf, 0xb6,
  0x55, 0x6e, 0x1d, 0x7b, 0xa7, 0xe1, 0xd6, 0x25, 0x07, 0xad, 0x32, 0x44, 0xff
]);
pub const SPEC_930e0365d7fa: BindingSpec = BindingSpec::new(
  ID_930e0365d7fa,
  BindingKind::Direct,
  ABI_930e0365d7fa,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_930e0365d7fa {
  const SPEC: BindingSpec = SPEC_930e0365d7fa;
}

pub struct Binding_1b5c86c313cb;
pub const ID_1b5c86c313cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Update(System.Single)"
);
pub const ABI_1b5c86c313cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x4b, 0x7c, 0x60, 0xd7, 0x16, 0x0d, 0x23, 0x67, 0xd9, 0xee, 0x4f, 0x1d, 0xc7, 0xa5, 0x5b, 0x04, 0x81, 0xc9,
  0x8f, 0x9f, 0x39, 0x1a, 0x6f, 0xa6, 0x03, 0xf2, 0x83, 0x64, 0x5d, 0x9b, 0x97
]);
pub const SPEC_1b5c86c313cb: BindingSpec = BindingSpec::new(
  ID_1b5c86c313cb,
  BindingKind::Virtual,
  ABI_1b5c86c313cb,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_1b5c86c313cb {
  const SPEC: BindingSpec = SPEC_1b5c86c313cb;
}

pub struct Binding_0edf18c0d283;
pub const ID_0edf18c0d283: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "UpdateAppliedVisibilityState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.UpdateAppliedVisibilityState~System.Boolean"
);
pub const ABI_0edf18c0d283: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x38, 0xfd, 0x8d, 0x26, 0x3d, 0xf7, 0x9b, 0x4c, 0x60, 0x7d, 0xa2, 0x39, 0x58, 0xdf, 0xb6, 0x64, 0x1a, 0x7b,
  0x05, 0x78, 0xbf, 0x66, 0xc3, 0xb0, 0xa4, 0x36, 0x2e, 0x92, 0x34, 0x11, 0x23
]);
pub const SPEC_0edf18c0d283: BindingSpec = BindingSpec::new(
  ID_0edf18c0d283,
  BindingKind::Direct,
  ABI_0edf18c0d283,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_0edf18c0d283 {
  const SPEC: BindingSpec = SPEC_0edf18c0d283;
}

pub struct Binding_044583921f18;
pub const ID_044583921f18: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "UpdateCollisionNodeList",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.UpdateCollisionNodeList(System.Boolean)"
);
pub const ABI_044583921f18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0x26, 0xa7, 0xf2, 0x00, 0xe8, 0xd5, 0x9a, 0x6a, 0x74, 0x19, 0xe7, 0x40, 0x7c, 0xc3, 0x19, 0xd0, 0xb5, 0x57,
  0x66, 0x9a, 0x60, 0x1a, 0xde, 0x73, 0xc4, 0xf0, 0xae, 0x58, 0x4f, 0x50, 0x3c
]);
pub const SPEC_044583921f18: BindingSpec = BindingSpec::new(
  ID_044583921f18,
  BindingKind::Direct,
  ABI_044583921f18,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_044583921f18 {
  const SPEC: BindingSpec = SPEC_044583921f18;
}

pub struct Binding_7372997d9667;
pub const ID_7372997d9667: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "AddonRequestUpdateById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.AddonRequestUpdateById(System.UInt16,FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData**,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData**,System.Boolean)"
);
pub const ABI_7372997d9667: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0x4f, 0xa3, 0x54, 0x1e, 0x4c, 0x87, 0x4f, 0xc2, 0xbe, 0x44, 0x00, 0x7b, 0xff, 0xdd, 0xa9, 0xb1, 0x40, 0xce,
  0xc6, 0x58, 0x8d, 0xe7, 0xae, 0x60, 0xbd, 0xc5, 0xab, 0xea, 0x1d, 0x81, 0x1c
]);
pub const SPEC_7372997d9667: BindingSpec = BindingSpec::new(
  ID_7372997d9667,
  BindingKind::Virtual,
  ABI_7372997d9667,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_7372997d9667 {
  const SPEC: BindingSpec = SPEC_7372997d9667;
}

pub struct Binding_67252051c198;
pub const ID_67252051c198: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "GetAddonById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.GetAddonById(System.UInt16)~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_67252051c198: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xfe, 0x4d, 0x59, 0xb4, 0x98, 0x9d, 0x5e, 0x9e, 0xe1, 0x13, 0x68, 0x6a, 0xe6, 0x6e, 0x85, 0x1d, 0xe6, 0x8a,
  0xa7, 0x48, 0xc7, 0x3a, 0x9e, 0xcd, 0x3d, 0xaf, 0xc3, 0x1e, 0xda, 0x5f, 0x62
]);
pub const SPEC_67252051c198: BindingSpec = BindingSpec::new(
  ID_67252051c198,
  BindingKind::Direct,
  ABI_67252051c198,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_67252051c198 {
  const SPEC: BindingSpec = SPEC_67252051c198;
}

pub struct Binding_3151eb11ed0b;
pub const ID_3151eb11ed0b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "GetAddonByNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.GetAddonByNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_3151eb11ed0b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0xa5, 0x24, 0x6f, 0x5c, 0xe0, 0xbe, 0x02, 0x95, 0x3c, 0x15, 0xac, 0x07, 0x2a, 0x69, 0xdb, 0x7f, 0xf4, 0x22,
  0x31, 0x23, 0x67, 0xf8, 0x5f, 0x65, 0x15, 0x6e, 0x71, 0x89, 0x5d, 0x2c, 0xa9
]);
pub const SPEC_3151eb11ed0b: BindingSpec = BindingSpec::new(
  ID_3151eb11ed0b,
  BindingKind::Direct,
  ABI_3151eb11ed0b,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_3151eb11ed0b {
  const SPEC: BindingSpec = SPEC_3151eb11ed0b;
}

pub struct Binding_e963c4cf4bfd;
pub const ID_e963c4cf4bfd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "GetAddonCollision",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.GetAddonCollision(FFXIVClientStructs.FFXIV.Component.GUI.AddonCollision*,System.Int16,System.Int16)"
);
pub const ABI_e963c4cf4bfd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x6d, 0xc2, 0xae, 0x00, 0x48, 0xf8, 0x3c, 0xcb, 0xab, 0xbb, 0x61, 0x90, 0x30, 0x6f, 0xe0, 0x65, 0xc5, 0x6f,
  0x8c, 0xad, 0x8f, 0x67, 0x25, 0xde, 0xf4, 0xd0, 0x39, 0x7b, 0xce, 0xa9, 0xae
]);
pub const SPEC_e963c4cf4bfd: BindingSpec = BindingSpec::new(
  ID_e963c4cf4bfd,
  BindingKind::Virtual,
  ABI_e963c4cf4bfd,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_e963c4cf4bfd {
  const SPEC: BindingSpec = SPEC_e963c4cf4bfd;
}

pub struct Binding_9050f3def796;
pub const ID_9050f3def796: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "RefreshAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.RefreshAddon(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_9050f3def796: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x19, 0x9a, 0xed, 0x3f, 0x9d, 0x1f, 0xf7, 0x40, 0xb8, 0x4b, 0xc3, 0x92, 0x85, 0x18, 0xa6, 0x61, 0xd4, 0x78,
  0x7b, 0x30, 0x5e, 0x25, 0x03, 0x05, 0x1f, 0x10, 0xd0, 0x14, 0xe7, 0x59, 0x1f
]);
pub const SPEC_9050f3def796: BindingSpec = BindingSpec::new(
  ID_9050f3def796,
  BindingKind::Virtual,
  ABI_9050f3def796,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_9050f3def796 {
  const SPEC: BindingSpec = SPEC_9050f3def796;
}

pub struct Binding_ec0ea78ea97f;
pub const ID_ec0ea78ea97f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "SetAddonDepthLayer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.SetAddonDepthLayer(System.UInt16,System.UInt32)~System.Boolean"
);
pub const ABI_ec0ea78ea97f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x5e, 0x33, 0x77, 0x2b, 0x44, 0xc7, 0x9a, 0x17, 0x27, 0xbf, 0x2f, 0x8d, 0xe9, 0x18, 0x5f, 0xcf, 0xff, 0x7f,
  0xfa, 0x8d, 0x70, 0xb8, 0x25, 0x4d, 0xb6, 0x66, 0xa7, 0x0d, 0xf8, 0xe2, 0x88
]);
pub const SPEC_ec0ea78ea97f: BindingSpec = BindingSpec::new(
  ID_ec0ea78ea97f,
  BindingKind::Direct,
  ABI_ec0ea78ea97f,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_ec0ea78ea97f {
  const SPEC: BindingSpec = SPEC_ec0ea78ea97f;
}

pub struct Binding_aa8ddcd3e477;
pub const ID_aa8ddcd3e477: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "SetAddonDepthLayerAndOrder",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.SetAddonDepthLayerAndOrder(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,System.UInt32,System.UInt16,System.UInt16)~System.Boolean"
);
pub const ABI_aa8ddcd3e477: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x49, 0x0f, 0xde, 0xd0, 0x9d, 0x0e, 0x75, 0x6d, 0x98, 0xc5, 0xd9, 0x7d, 0x55, 0xa2, 0x1c, 0x39, 0xa7, 0x5f,
  0x9b, 0x04, 0x33, 0xb8, 0x5d, 0xa4, 0x1b, 0xe2, 0xc2, 0xf1, 0xcd, 0x2d, 0x09
]);
pub const SPEC_aa8ddcd3e477: BindingSpec = BindingSpec::new(
  ID_aa8ddcd3e477,
  BindingKind::Direct,
  ABI_aa8ddcd3e477,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_aa8ddcd3e477 {
  const SPEC: BindingSpec = SPEC_aa8ddcd3e477;
}

pub struct Binding_c1534cd446a0;
pub const ID_c1534cd446a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "SetAddonOrderAfter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.SetAddonOrderAfter(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,System.Boolean)~System.Boolean"
);
pub const ABI_c1534cd446a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x3d, 0x99, 0x7a, 0xc8, 0x66, 0x75, 0x7a, 0xdf, 0x65, 0xe3, 0x05, 0x38, 0x8e, 0xe9, 0xca, 0x91, 0x5a, 0x31,
  0x9d, 0x8b, 0x72, 0x53, 0x7f, 0xad, 0xa1, 0x7f, 0xd1, 0xf6, 0x67, 0xb4, 0x49
]);
pub const SPEC_c1534cd446a0: BindingSpec = BindingSpec::new(
  ID_c1534cd446a0,
  BindingKind::Direct,
  ABI_c1534cd446a0,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_c1534cd446a0 {
  const SPEC: BindingSpec = SPEC_c1534cd446a0;
}

pub struct Binding_c48073bc28be;
pub const ID_c48073bc28be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "SetAddonVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.SetAddonVisibility(System.UInt16,System.Boolean)~System.Boolean"
);
pub const ABI_c48073bc28be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0x00, 0x93, 0x01, 0x5d, 0xb1, 0x83, 0x89, 0xa0, 0xe9, 0xfa, 0x03, 0x11, 0xd2, 0xa2, 0xbc, 0xce, 0xde, 0x1d,
  0x63, 0xd3, 0xbb, 0x24, 0x22, 0x08, 0xc8, 0xf0, 0x31, 0x39, 0x3e, 0x72, 0xe5
]);
pub const SPEC_c48073bc28be: BindingSpec = BindingSpec::new(
  ID_c48073bc28be,
  BindingKind::Virtual,
  ABI_c48073bc28be,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_c48073bc28be {
  const SPEC: BindingSpec = SPEC_c48073bc28be;
}

pub struct Binding_db1d7081a14f;
pub const ID_db1d7081a14f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "ShouldApplyScreenTextBaseScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.ShouldApplyScreenTextBaseScale(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)~System.Boolean"
);
pub const ABI_db1d7081a14f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0xa8, 0xff, 0x36, 0x23, 0xb1, 0xa3, 0x56, 0xde, 0x0d, 0x6b, 0x0a, 0xb5, 0xc5, 0xaa, 0xa1, 0x40, 0x4f, 0xe4,
  0x59, 0xf4, 0xa9, 0x7e, 0x67, 0xaf, 0xff, 0xa7, 0x4d, 0xe7, 0x5f, 0x1d, 0x8e
]);
pub const SPEC_db1d7081a14f: BindingSpec = BindingSpec::new(
  ID_db1d7081a14f,
  BindingKind::Virtual,
  ABI_db1d7081a14f,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_db1d7081a14f {
  const SPEC: BindingSpec = SPEC_db1d7081a14f;
}

pub struct Binding_a633b34b7656;
pub const ID_a633b34b7656: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "ShouldApplyUiBaseScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.ShouldApplyUiBaseScale(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)~System.Boolean"
);
pub const ABI_a633b34b7656: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x24, 0x14, 0x14, 0xfd, 0x45, 0xe9, 0x5d, 0xef, 0xff, 0x74, 0xf1, 0x48, 0x59, 0x3b, 0xc7, 0x84, 0x7e, 0xda,
  0x7e, 0xb5, 0xf4, 0x36, 0x39, 0xde, 0xe9, 0x14, 0xc4, 0x44, 0xb7, 0xb4, 0x8d
]);
pub const SPEC_a633b34b7656: BindingSpec = BindingSpec::new(
  ID_a633b34b7656,
  BindingKind::Virtual,
  ABI_a633b34b7656,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_a633b34b7656 {
  const SPEC: BindingSpec = SPEC_a633b34b7656;
}

pub struct Binding_1f3b38d5edbc;
pub const ID_1f3b38d5edbc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "UpdateCursor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.UpdateCursor"
);
pub const ABI_1f3b38d5edbc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0xf0, 0x82, 0x50, 0x82, 0x06, 0x9d, 0x36, 0xbb, 0xc9, 0x6a, 0x17, 0xd2, 0x1c, 0x07, 0xbc, 0x9b, 0xee, 0x3c,
  0xbb, 0xb5, 0xf3, 0x60, 0x09, 0x95, 0x66, 0x70, 0x73, 0xbf, 0xed, 0x03, 0x83
]);
pub const SPEC_1f3b38d5edbc: BindingSpec = BindingSpec::new(
  ID_1f3b38d5edbc,
  BindingKind::Direct,
  ABI_1f3b38d5edbc,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_1f3b38d5edbc {
  const SPEC: BindingSpec = SPEC_1f3b38d5edbc;
}

pub struct Binding_95e9e4f77136;
pub const ID_95e9e4f77136: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitManager",
  "UpdateDrawOrderIndexes",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager.UpdateDrawOrderIndexes"
);
pub const ABI_95e9e4f77136: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe5, 0x60, 0x89, 0xfd, 0x39, 0xb3, 0x69, 0xed, 0x6f, 0x4a, 0x87, 0xbc, 0x5a, 0x09, 0x42, 0x64, 0x02, 0x66, 0x72,
  0x2f, 0xe3, 0x20, 0x89, 0xfd, 0xb7, 0x61, 0x8f, 0x3a, 0x03, 0xac, 0xd4, 0x4a
]);
pub const SPEC_95e9e4f77136: BindingSpec = BindingSpec::new(
  ID_95e9e4f77136,
  BindingKind::Direct,
  ABI_95e9e4f77136,
  super::layouts_023::Layout_be6999b83907
);
impl Binding for Binding_95e9e4f77136 {
  const SPEC: BindingSpec = SPEC_95e9e4f77136;
}

pub struct Binding_6cd6885178c7;
pub const ID_6cd6885178c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "Copy",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.Copy(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)"
);
pub const ABI_6cd6885178c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x68, 0x01, 0xd7, 0x2a, 0xa4, 0xfd, 0x21, 0x12, 0x44, 0xef, 0xc8, 0x59, 0x6e, 0x07, 0x6c, 0x91, 0x73, 0xa4,
  0xeb, 0xba, 0x41, 0x26, 0x39, 0x4e, 0x0c, 0xb7, 0x0e, 0x9a, 0xce, 0x77, 0x77
]);
pub const SPEC_6cd6885178c7: BindingSpec = BindingSpec::new(
  ID_6cd6885178c7,
  BindingKind::Direct,
  ABI_6cd6885178c7,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_6cd6885178c7 {
  const SPEC: BindingSpec = SPEC_6cd6885178c7;
}

pub struct Binding_679981d5a0f8;
pub const ID_679981d5a0f8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "CopyVectorValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.CopyVectorValue(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_679981d5a0f8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0xb6, 0xc7, 0x86, 0xd1, 0xbc, 0x52, 0x84, 0xa1, 0xd2, 0xf7, 0x70, 0x66, 0x37, 0xa7, 0xe1, 0xd7, 0xfd, 0x78,
  0x38, 0x3b, 0xb6, 0x3f, 0x1a, 0x6a, 0x8f, 0x38, 0x40, 0x1a, 0x60, 0x5c, 0x1b
]);
pub const SPEC_679981d5a0f8: BindingSpec = BindingSpec::new(
  ID_679981d5a0f8,
  BindingKind::Direct,
  ABI_679981d5a0f8,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_679981d5a0f8 {
  const SPEC: BindingSpec = SPEC_679981d5a0f8;
}

pub struct Binding_45c4a2111e56;
pub const ID_45c4a2111e56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "CreateVector",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.CreateVector(System.UInt32)"
);
pub const ABI_45c4a2111e56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x77, 0x3a, 0x18, 0x04, 0x01, 0xbe, 0x6e, 0x44, 0x9d, 0xea, 0x8e, 0x27, 0x5c, 0x74, 0xf1, 0xe9, 0xc4, 0xbb,
  0xf2, 0xe6, 0x55, 0xb5, 0xf0, 0x31, 0x15, 0x1b, 0x2a, 0x48, 0xfd, 0x5f, 0x7c
]);
pub const SPEC_45c4a2111e56: BindingSpec = BindingSpec::new(
  ID_45c4a2111e56,
  BindingKind::Direct,
  ABI_45c4a2111e56,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_45c4a2111e56 {
  const SPEC: BindingSpec = SPEC_45c4a2111e56;
}

pub struct Binding_b6d6fa62e9e0;
pub const ID_b6d6fa62e9e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "CtorCopy",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.CtorCopy(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_b6d6fa62e9e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0xb2, 0x19, 0xd7, 0xce, 0xa5, 0x7e, 0x8a, 0xfc, 0x31, 0xdd, 0x97, 0xdd, 0x1e, 0xb5, 0x1e, 0x1a, 0x23, 0x36,
  0xec, 0xcf, 0x73, 0xfb, 0x91, 0x00, 0x2f, 0x5f, 0x4b, 0x4d, 0xbc, 0xbc, 0x4a
]);
pub const SPEC_b6d6fa62e9e0: BindingSpec = BindingSpec::new(
  ID_b6d6fa62e9e0,
  BindingKind::Direct,
  ABI_b6d6fa62e9e0,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_b6d6fa62e9e0 {
  const SPEC: BindingSpec = SPEC_b6d6fa62e9e0;
}

pub struct Binding_b63eac2bfbc8;
pub const ID_b63eac2bfbc8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.Dtor"
);
pub const ABI_b63eac2bfbc8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x5b, 0xf1, 0xb2, 0xe8, 0xbe, 0x97, 0x79, 0x77, 0x18, 0x5c, 0x2e, 0x91, 0xa4, 0x5f, 0x2e, 0xb7, 0xd4, 0xf7,
  0xef, 0xbe, 0xc1, 0xed, 0xc9, 0x0e, 0x03, 0x7e, 0xbc, 0xc5, 0x09, 0x42, 0x5d
]);
pub const SPEC_b63eac2bfbc8: BindingSpec = BindingSpec::new(
  ID_b63eac2bfbc8,
  BindingKind::Direct,
  ABI_b63eac2bfbc8,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_b63eac2bfbc8 {
  const SPEC: BindingSpec = SPEC_b63eac2bfbc8;
}

pub struct Binding_4b28631fbc9f;
pub const ID_4b28631fbc9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "EqualTo",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.EqualTo(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_4b28631fbc9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x74, 0x1b, 0x77, 0xd2, 0xda, 0x04, 0x8e, 0x49, 0x2e, 0x55, 0x87, 0x7c, 0x30, 0x16, 0xd8, 0xdf, 0x36, 0xaf,
  0x5c, 0x20, 0xba, 0xf0, 0xe3, 0x49, 0xc6, 0x4c, 0x10, 0xbe, 0xf8, 0x52, 0xd8
]);
pub const SPEC_4b28631fbc9f: BindingSpec = BindingSpec::new(
  ID_4b28631fbc9f,
  BindingKind::Direct,
  ABI_4b28631fbc9f,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_4b28631fbc9f {
  const SPEC: BindingSpec = SPEC_4b28631fbc9f;
}

pub struct Binding_18d67cd747ce;
pub const ID_18d67cd747ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "GetInt",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.GetInt~System.Int32"
);
pub const ABI_18d67cd747ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xcf, 0x18, 0x4b, 0x9e, 0xe2, 0xed, 0x46, 0x58, 0xd1, 0x91, 0xd4, 0xad, 0x49, 0x7b, 0xee, 0x15, 0xc9, 0xea,
  0x58, 0x9c, 0x42, 0x65, 0x75, 0xb7, 0x64, 0x85, 0x3a, 0x55, 0x9d, 0x0a, 0x63
]);
pub const SPEC_18d67cd747ce: BindingSpec = BindingSpec::new(
  ID_18d67cd747ce,
  BindingKind::Direct,
  ABI_18d67cd747ce,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_18d67cd747ce {
  const SPEC: BindingSpec = SPEC_18d67cd747ce;
}

pub struct Binding_73499fd918e9;
pub const ID_73499fd918e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "GetVectorSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.GetVectorSize~System.UInt32"
);
pub const ABI_73499fd918e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0x00, 0x13, 0x0b, 0x8a, 0x91, 0xf9, 0xc7, 0x41, 0x80, 0x1f, 0x2b, 0xaf, 0xfb, 0x6b, 0xa4, 0x9f, 0x5c, 0x96,
  0x1a, 0x6c, 0x93, 0x14, 0x19, 0xab, 0xfa, 0x6b, 0xba, 0x65, 0x04, 0xb1, 0x21
]);
pub const SPEC_73499fd918e9: BindingSpec = BindingSpec::new(
  ID_73499fd918e9,
  BindingKind::Direct,
  ABI_73499fd918e9,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_73499fd918e9 {
  const SPEC: BindingSpec = SPEC_73499fd918e9;
}

pub struct Binding_2b0dc371014f;
pub const ID_2b0dc371014f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "GetVectorValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.GetVectorValue(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_2b0dc371014f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0xe0, 0x6f, 0x5c, 0x9f, 0x6f, 0x7d, 0x09, 0xf4, 0x2c, 0x35, 0x7b, 0x1e, 0xe0, 0xb2, 0xb0, 0xb2, 0x5c, 0x05,
  0x6c, 0xcb, 0x71, 0xd3, 0x2a, 0xd0, 0x88, 0xc2, 0xef, 0x1a, 0xa4, 0x54, 0xac
]);
pub const SPEC_2b0dc371014f: BindingSpec = BindingSpec::new(
  ID_2b0dc371014f,
  BindingKind::Direct,
  ABI_2b0dc371014f,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_2b0dc371014f {
  const SPEC: BindingSpec = SPEC_2b0dc371014f;
}

pub struct Binding_f8fed2a9c94f;
pub const ID_f8fed2a9c94f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "ReleaseManagedMemoryInternal",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.ReleaseManagedMemoryInternal"
);
pub const ABI_f8fed2a9c94f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x37, 0x65, 0xa7, 0x46, 0x21, 0x4c, 0x0f, 0x62, 0xc8, 0xda, 0x51, 0x9a, 0xb8, 0xba, 0xfa, 0xad, 0x58, 0x06, 0x5a,
  0x8e, 0x4a, 0x9e, 0xaa, 0xb7, 0x5b, 0xa9, 0x8f, 0x7b, 0xaf, 0xd9, 0xb7, 0xb4
]);
pub const SPEC_f8fed2a9c94f: BindingSpec = BindingSpec::new(
  ID_f8fed2a9c94f,
  BindingKind::Direct,
  ABI_f8fed2a9c94f,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_f8fed2a9c94f {
  const SPEC: BindingSpec = SPEC_f8fed2a9c94f;
}

pub struct Binding_0165f36cf3a4;
pub const ID_0165f36cf3a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "SetString",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.SetString(System.Byte*)"
);
pub const ABI_0165f36cf3a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xcc, 0x65, 0x83, 0xab, 0x59, 0x5b, 0xe6, 0x2c, 0x13, 0x25, 0x57, 0xd3, 0x69, 0x81, 0xb9, 0xd6, 0x53, 0xc7,
  0xa8, 0xd7, 0x7e, 0xda, 0x37, 0x06, 0xd9, 0x3a, 0xa2, 0x47, 0x13, 0x70, 0x57
]);
pub const SPEC_0165f36cf3a4: BindingSpec = BindingSpec::new(
  ID_0165f36cf3a4,
  BindingKind::Direct,
  ABI_0165f36cf3a4,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_0165f36cf3a4 {
  const SPEC: BindingSpec = SPEC_0165f36cf3a4;
}
