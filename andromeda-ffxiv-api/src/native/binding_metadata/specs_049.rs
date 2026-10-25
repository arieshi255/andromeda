#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_e810e106bc92;
pub const ID_e810e106bc92: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "SetUiVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.SetUiVisibility(System.Boolean)"
);
pub const ABI_e810e106bc92: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x16, 0x7e, 0xcc, 0x5a, 0xb0, 0x59, 0xa5, 0x6f, 0xb9, 0xb3, 0x3b, 0x97, 0x13, 0x6e, 0x27, 0xb1, 0x51, 0x70,
  0x8d, 0xa3, 0xbe, 0x58, 0x6d, 0xb0, 0x1b, 0x57, 0xda, 0x91, 0xd2, 0x47, 0x50
]);
pub const SPEC_e810e106bc92: BindingSpec = BindingSpec::new(
  ID_e810e106bc92,
  BindingKind::Virtual,
  ABI_e810e106bc92,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_e810e106bc92 {
  const SPEC: BindingSpec = SPEC_e810e106bc92;
}

pub struct Binding_6d52eb3fbe41;
pub const ID_6d52eb3fbe41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "CheckCollisionAtCoords",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.CheckCollisionAtCoords(System.Int16,System.Int16,System.Boolean)~System.Boolean"
);
pub const ABI_6d52eb3fbe41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0x68, 0x2d, 0x73, 0xf5, 0x26, 0x1c, 0xbc, 0x53, 0x34, 0xbd, 0x46, 0x01, 0xed, 0xbf, 0x0f, 0x48, 0xad, 0xfc,
  0x1d, 0x6b, 0x74, 0x95, 0xb3, 0x28, 0x8a, 0x89, 0x3c, 0xa1, 0x61, 0x25, 0xda
]);
pub const SPEC_6d52eb3fbe41: BindingSpec = BindingSpec::new(
  ID_6d52eb3fbe41,
  BindingKind::Direct,
  ABI_6d52eb3fbe41,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_6d52eb3fbe41 {
  const SPEC: BindingSpec = SPEC_6d52eb3fbe41;
}

pub struct Binding_b5a3e6b8d95d;
pub const ID_b5a3e6b8d95d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "ClearEvents",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.ClearEvents"
);
pub const ABI_b5a3e6b8d95d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0x1c, 0x68, 0x98, 0x49, 0x49, 0xe0, 0x0d, 0xa9, 0x7c, 0x98, 0xe7, 0x95, 0x6e, 0xa8, 0xc3, 0x05, 0xb8, 0x0d,
  0x05, 0xf3, 0x6a, 0x87, 0x28, 0x61, 0x3e, 0x0b, 0xcb, 0x13, 0xad, 0xe5, 0x90
]);
pub const SPEC_b5a3e6b8d95d: BindingSpec = BindingSpec::new(
  ID_b5a3e6b8d95d,
  BindingKind::Direct,
  ABI_b5a3e6b8d95d,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_b5a3e6b8d95d {
  const SPEC: BindingSpec = SPEC_b5a3e6b8d95d;
}

pub struct Binding_c3d9d1d691cd;
pub const ID_c3d9d1d691cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_c3d9d1d691cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x02, 0xc5, 0xab, 0xdc, 0x90, 0x20, 0x25, 0x1c, 0xdf, 0x5a, 0xa3, 0xda, 0xc7, 0x5d, 0x76, 0x6d, 0xa3, 0x28,
  0x0d, 0x1d, 0x5e, 0x54, 0xc3, 0x66, 0x51, 0x37, 0x9c, 0xcc, 0x6f, 0x6a, 0x2c
]);
pub const SPEC_c3d9d1d691cd: BindingSpec = BindingSpec::new(
  ID_c3d9d1d691cd,
  BindingKind::Direct,
  ABI_c3d9d1d691cd,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_c3d9d1d691cd {
  const SPEC: BindingSpec = SPEC_c3d9d1d691cd;
}

pub struct Binding_3aabbb9ccc26;
pub const ID_3aabbb9ccc26: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "Destroy",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.Destroy(System.Boolean)"
);
pub const ABI_3aabbb9ccc26: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0xbc, 0x37, 0xa9, 0x15, 0x0c, 0xbb, 0x67, 0x79, 0xf2, 0x55, 0x8e, 0x27, 0x3a, 0xe1, 0xb2, 0x1e, 0x0e, 0x54,
  0x28, 0x2e, 0x5c, 0xc9, 0x29, 0xf4, 0x2a, 0x61, 0xe6, 0x2d, 0xbb, 0xac, 0x58
]);
pub const SPEC_3aabbb9ccc26: BindingSpec = BindingSpec::new(
  ID_3aabbb9ccc26,
  BindingKind::Virtual,
  ABI_3aabbb9ccc26,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_3aabbb9ccc26 {
  const SPEC: BindingSpec = SPEC_3aabbb9ccc26;
}

pub struct Binding_e03124d9b8fe;
pub const ID_e03124d9b8fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "DisableTimeline",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.DisableTimeline"
);
pub const ABI_e03124d9b8fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x52, 0x85, 0xf6, 0x2a, 0x40, 0x3e, 0xf0, 0x6c, 0x20, 0x5b, 0x34, 0xa8, 0x41, 0xf0, 0x37, 0xf1, 0x03, 0xe6,
  0xd0, 0xb7, 0x5a, 0x6a, 0x4d, 0x01, 0x55, 0x5f, 0xb7, 0xe4, 0x4f, 0xaf, 0x4b
]);
pub const SPEC_e03124d9b8fe: BindingSpec = BindingSpec::new(
  ID_e03124d9b8fe,
  BindingKind::Direct,
  ABI_e03124d9b8fe,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_e03124d9b8fe {
  const SPEC: BindingSpec = SPEC_e03124d9b8fe;
}

pub struct Binding_4bdc00e262b3;
pub const ID_4bdc00e262b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "DispatchEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.DispatchEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventDispatcher.Event*)~System.Boolean"
);
pub const ABI_4bdc00e262b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x87, 0xd8, 0x86, 0x6c, 0xe2, 0x98, 0xb4, 0x17, 0x9c, 0x5d, 0xf3, 0x41, 0xf4, 0xdf, 0x4a, 0xbc, 0x28, 0x9b,
  0xe0, 0xca, 0x78, 0x8f, 0x65, 0xd7, 0x59, 0x95, 0x45, 0x76, 0xde, 0x05, 0xe7
]);
pub const SPEC_4bdc00e262b3: BindingSpec = BindingSpec::new(
  ID_4bdc00e262b3,
  BindingKind::Direct,
  ABI_4bdc00e262b3,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_4bdc00e262b3 {
  const SPEC: BindingSpec = SPEC_4bdc00e262b3;
}

pub struct Binding_b0f9192aa853;
pub const ID_b0f9192aa853: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "EnableTimeline",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.EnableTimeline"
);
pub const ABI_b0f9192aa853: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0xc0, 0x3b, 0xf4, 0x4c, 0x92, 0x5f, 0x50, 0x98, 0x33, 0x3a, 0x10, 0x3b, 0x10, 0x56, 0xff, 0x45, 0x55, 0x37,
  0x4b, 0x23, 0x1f, 0x8a, 0xbe, 0x40, 0x89, 0xc6, 0x0f, 0xd1, 0x59, 0x0e, 0x87
]);
pub const SPEC_b0f9192aa853: BindingSpec = BindingSpec::new(
  ID_b0f9192aa853,
  BindingKind::Direct,
  ABI_b0f9192aa853,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_b0f9192aa853 {
  const SPEC: BindingSpec = SPEC_b0f9192aa853;
}

pub struct Binding_bf8c955ca4af;
pub const ID_bf8c955ca4af: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkClippingMaskNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkClippingMaskNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkClippingMaskNode*"
);
pub const ABI_bf8c955ca4af: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe5, 0x7f, 0xc4, 0x4f, 0xaa, 0xe1, 0xb2, 0x6f, 0x04, 0x17, 0x7d, 0x87, 0x0e, 0xb4, 0xdf, 0x3c, 0x56, 0xe7, 0x77,
  0x6a, 0x07, 0x0e, 0x03, 0x4d, 0xa2, 0xbf, 0x87, 0xcd, 0x10, 0xed, 0xc7, 0x43
]);
pub const SPEC_bf8c955ca4af: BindingSpec = BindingSpec::new(
  ID_bf8c955ca4af,
  BindingKind::Direct,
  ABI_bf8c955ca4af,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_bf8c955ca4af {
  const SPEC: BindingSpec = SPEC_bf8c955ca4af;
}

pub struct Binding_21ca9165bbe3;
pub const ID_21ca9165bbe3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkCollisionNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkCollisionNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionNode*"
);
pub const ABI_21ca9165bbe3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x77, 0x0d, 0x60, 0x68, 0x19, 0xd4, 0xe1, 0x06, 0x84, 0x29, 0xc5, 0x9e, 0x63, 0xf4, 0x7a, 0x72, 0xf4, 0x51,
  0xd0, 0x8d, 0xaa, 0x6a, 0xcf, 0x7d, 0x7e, 0x34, 0x28, 0x35, 0xa2, 0xc8, 0x33
]);
pub const SPEC_21ca9165bbe3: BindingSpec = BindingSpec::new(
  ID_21ca9165bbe3,
  BindingKind::Direct,
  ABI_21ca9165bbe3,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_21ca9165bbe3 {
  const SPEC: BindingSpec = SPEC_21ca9165bbe3;
}

pub struct Binding_0ed2fc2e9f55;
pub const ID_0ed2fc2e9f55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentButton",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentButton~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*"
);
pub const ABI_0ed2fc2e9f55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0xec, 0x3b, 0x1d, 0x16, 0x61, 0x59, 0xe7, 0xc0, 0x36, 0xdc, 0x60, 0xc9, 0x1a, 0xd9, 0xfe, 0xa7, 0x27, 0xfe,
  0x8a, 0xb7, 0x3c, 0x19, 0xe1, 0x89, 0x1e, 0x66, 0x4b, 0xa8, 0x89, 0x78, 0x68
]);
pub const SPEC_0ed2fc2e9f55: BindingSpec = BindingSpec::new(
  ID_0ed2fc2e9f55,
  BindingKind::Direct,
  ABI_0ed2fc2e9f55,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0ed2fc2e9f55 {
  const SPEC: BindingSpec = SPEC_0ed2fc2e9f55;
}

pub struct Binding_56dd09f6db27;
pub const ID_56dd09f6db27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentCheckBox",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentCheckBox~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentCheckBox*"
);
pub const ABI_56dd09f6db27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x4b, 0xcf, 0xb0, 0xbd, 0x60, 0xcf, 0xc0, 0x51, 0x38, 0x6e, 0x58, 0xe7, 0xe7, 0x1d, 0xcc, 0x03, 0x0e, 0xc1,
  0x12, 0x07, 0x59, 0x77, 0xe2, 0x25, 0x9d, 0x3d, 0x1b, 0xc0, 0xf0, 0xdc, 0x83
]);
pub const SPEC_56dd09f6db27: BindingSpec = BindingSpec::new(
  ID_56dd09f6db27,
  BindingKind::Direct,
  ABI_56dd09f6db27,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_56dd09f6db27 {
  const SPEC: BindingSpec = SPEC_56dd09f6db27;
}

pub struct Binding_c8ea0fa5b75c;
pub const ID_c8ea0fa5b75c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentDragDrop~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop*"
);
pub const ABI_c8ea0fa5b75c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xcf, 0x60, 0x57, 0x09, 0x48, 0x6d, 0x45, 0x3e, 0x16, 0x47, 0x5a, 0x27, 0x92, 0x87, 0x3d, 0x9c, 0x84, 0xbe,
  0xf4, 0x96, 0x32, 0x35, 0x54, 0xe7, 0xdc, 0x2a, 0x27, 0x52, 0x44, 0x88, 0xec
]);
pub const SPEC_c8ea0fa5b75c: BindingSpec = BindingSpec::new(
  ID_c8ea0fa5b75c,
  BindingKind::Direct,
  ABI_c8ea0fa5b75c,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_c8ea0fa5b75c {
  const SPEC: BindingSpec = SPEC_c8ea0fa5b75c;
}

pub struct Binding_7db7c6d9a388;
pub const ID_7db7c6d9a388: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentDropdownList",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentDropdownList~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDropDownList*"
);
pub const ABI_7db7c6d9a388: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x75, 0x79, 0x40, 0x1d, 0xd4, 0xa7, 0xdf, 0xee, 0x3f, 0xe7, 0xc8, 0x4c, 0x4d, 0x6e, 0xf4, 0xc9, 0x98, 0x72,
  0xd5, 0x03, 0x40, 0x87, 0x15, 0xe6, 0x13, 0x59, 0xda, 0x81, 0xe1, 0x68, 0x8d
]);
pub const SPEC_7db7c6d9a388: BindingSpec = BindingSpec::new(
  ID_7db7c6d9a388,
  BindingKind::Direct,
  ABI_7db7c6d9a388,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_7db7c6d9a388 {
  const SPEC: BindingSpec = SPEC_7db7c6d9a388;
}

pub struct Binding_3f004a2c6137;
pub const ID_3f004a2c6137: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentGaugeBar",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentGaugeBar~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGaugeBar*"
);
pub const ABI_3f004a2c6137: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x48, 0xfa, 0x50, 0x2f, 0x1b, 0xd2, 0x97, 0x06, 0x1c, 0x92, 0xcf, 0x7e, 0xa8, 0x46, 0x95, 0x57, 0xec, 0xb1,
  0x96, 0x40, 0x18, 0xd6, 0x5d, 0xff, 0x39, 0x94, 0x5e, 0xfd, 0xe4, 0x81, 0xae
]);
pub const SPEC_3f004a2c6137: BindingSpec = BindingSpec::new(
  ID_3f004a2c6137,
  BindingKind::Direct,
  ABI_3f004a2c6137,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_3f004a2c6137 {
  const SPEC: BindingSpec = SPEC_3f004a2c6137;
}

pub struct Binding_dba1f7de71a2;
pub const ID_dba1f7de71a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentGuildLeveCard",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentGuildLeveCard~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentGuildLeveCard*"
);
pub const ABI_dba1f7de71a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1f, 0x74, 0xeb, 0x9b, 0x7e, 0x15, 0x39, 0x4b, 0xea, 0xd4, 0xe8, 0x85, 0xd1, 0x4a, 0x8a, 0x32, 0xdd, 0xdb, 0xc0,
  0x4f, 0xcd, 0xc7, 0xab, 0x97, 0x96, 0x3b, 0x17, 0x2b, 0x3f, 0xa6, 0x75, 0x47
]);
pub const SPEC_dba1f7de71a2: BindingSpec = BindingSpec::new(
  ID_dba1f7de71a2,
  BindingKind::Direct,
  ABI_dba1f7de71a2,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_dba1f7de71a2 {
  const SPEC: BindingSpec = SPEC_dba1f7de71a2;
}

pub struct Binding_323382b4f7dc;
pub const ID_323382b4f7dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentHoldButton",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentHoldButton~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentHoldButton*"
);
pub const ABI_323382b4f7dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x39, 0x18, 0x42, 0xbb, 0x32, 0x48, 0x38, 0x65, 0xe3, 0xf2, 0xd4, 0xd9, 0x9c, 0x04, 0xb1, 0xa5, 0xf9, 0x2c,
  0xa3, 0x25, 0xe0, 0x22, 0xa3, 0xee, 0xb8, 0xa9, 0x2f, 0x66, 0x99, 0xf0, 0x66
]);
pub const SPEC_323382b4f7dc: BindingSpec = BindingSpec::new(
  ID_323382b4f7dc,
  BindingKind::Direct,
  ABI_323382b4f7dc,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_323382b4f7dc {
  const SPEC: BindingSpec = SPEC_323382b4f7dc;
}

pub struct Binding_80746a4ca260;
pub const ID_80746a4ca260: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentIconText",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentIconText~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIconText*"
);
pub const ABI_80746a4ca260: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x78, 0x7e, 0xcf, 0x90, 0xfe, 0xf4, 0x62, 0x7e, 0x32, 0x65, 0xaa, 0xfa, 0x20, 0xd0, 0xd3, 0xce, 0x45, 0xad,
  0x2a, 0x1c, 0xb2, 0x82, 0xf9, 0xde, 0x8e, 0x18, 0x6f, 0xad, 0xba, 0x85, 0x41
]);
pub const SPEC_80746a4ca260: BindingSpec = BindingSpec::new(
  ID_80746a4ca260,
  BindingKind::Direct,
  ABI_80746a4ca260,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_80746a4ca260 {
  const SPEC: BindingSpec = SPEC_80746a4ca260;
}

pub struct Binding_4dd80251a84a;
pub const ID_4dd80251a84a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentIcon~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentIcon*"
);
pub const ABI_4dd80251a84a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x32, 0xe2, 0x99, 0x74, 0x63, 0x8e, 0x3c, 0xb2, 0x6a, 0xca, 0x30, 0x2a, 0x06, 0x60, 0xb0, 0x67, 0xf8, 0xba,
  0xc6, 0xaf, 0x77, 0x8d, 0xcb, 0x63, 0x7b, 0x6d, 0xd0, 0x49, 0x2f, 0xe2, 0xbc
]);
pub const SPEC_4dd80251a84a: BindingSpec = BindingSpec::new(
  ID_4dd80251a84a,
  BindingKind::Direct,
  ABI_4dd80251a84a,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_4dd80251a84a {
  const SPEC: BindingSpec = SPEC_4dd80251a84a;
}

pub struct Binding_c7f15a0d3f98;
pub const ID_c7f15a0d3f98: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentJournalCanvas",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentJournalCanvas~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentJournalCanvas*"
);
pub const ABI_c7f15a0d3f98: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x12, 0xc3, 0xb8, 0xca, 0x0b, 0xb6, 0xe9, 0x3a, 0xf2, 0xcc, 0x34, 0xb6, 0xe9, 0x86, 0x7b, 0x7a, 0x86, 0xf6,
  0x7f, 0xdc, 0x06, 0xf6, 0x77, 0x0f, 0x14, 0x28, 0x6a, 0x21, 0x89, 0x26, 0x9b
]);
pub const SPEC_c7f15a0d3f98: BindingSpec = BindingSpec::new(
  ID_c7f15a0d3f98,
  BindingKind::Direct,
  ABI_c7f15a0d3f98,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_c7f15a0d3f98 {
  const SPEC: BindingSpec = SPEC_c7f15a0d3f98;
}

pub struct Binding_483a65fba689;
pub const ID_483a65fba689: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentListItemRenderer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentListItemRenderer~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*"
);
pub const ABI_483a65fba689: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x7f, 0xd2, 0x21, 0x2a, 0xc9, 0xe4, 0xaa, 0xf9, 0x04, 0x4d, 0xd3, 0xe8, 0x54, 0x97, 0x95, 0x13, 0x8b, 0x70,
  0x57, 0x80, 0xd7, 0x46, 0x22, 0x12, 0xaa, 0xdd, 0x30, 0x73, 0x9c, 0x0d, 0x93
]);
pub const SPEC_483a65fba689: BindingSpec = BindingSpec::new(
  ID_483a65fba689,
  BindingKind::Direct,
  ABI_483a65fba689,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_483a65fba689 {
  const SPEC: BindingSpec = SPEC_483a65fba689;
}

pub struct Binding_10c107b35430;
pub const ID_10c107b35430: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentList",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentList~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList*"
);
pub const ABI_10c107b35430: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x48, 0x82, 0x77, 0x56, 0x34, 0x49, 0x5e, 0x81, 0x78, 0x8c, 0xd7, 0xcc, 0xc3, 0x8a, 0x13, 0x70, 0x7a, 0x1e,
  0xb5, 0x5b, 0x62, 0x7c, 0xa7, 0xce, 0xca, 0x51, 0xcd, 0x7a, 0x42, 0x26, 0xe0
]);
pub const SPEC_10c107b35430: BindingSpec = BindingSpec::new(
  ID_10c107b35430,
  BindingKind::Direct,
  ABI_10c107b35430,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_10c107b35430 {
  const SPEC: BindingSpec = SPEC_10c107b35430;
}

pub struct Binding_5390ce80f1f3;
pub const ID_5390ce80f1f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentMap",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentMap~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap*"
);
pub const ABI_5390ce80f1f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x1a, 0xce, 0xf8, 0x1c, 0xcb, 0x69, 0x56, 0xf0, 0x00, 0x6d, 0x58, 0x43, 0xfd, 0x4d, 0xad, 0xd2, 0x62, 0x41,
  0x44, 0x1b, 0xbf, 0xc6, 0x12, 0xab, 0x52, 0x0c, 0x41, 0x46, 0x5f, 0x10, 0x1b
]);
pub const SPEC_5390ce80f1f3: BindingSpec = BindingSpec::new(
  ID_5390ce80f1f3,
  BindingKind::Direct,
  ABI_5390ce80f1f3,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_5390ce80f1f3 {
  const SPEC: BindingSpec = SPEC_5390ce80f1f3;
}

pub struct Binding_eca62b3e1f18;
pub const ID_eca62b3e1f18: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentMultipurpose",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentMultipurpose~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMultipurpose*"
);
pub const ABI_eca62b3e1f18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0xe8, 0x37, 0x89, 0x85, 0x7e, 0xdf, 0x2f, 0x68, 0x4c, 0xbd, 0x6f, 0xad, 0xa3, 0xda, 0x70, 0xfb, 0xf4, 0x11,
  0x9c, 0x4a, 0xa8, 0xb0, 0xf6, 0x4e, 0xb1, 0x9f, 0x7f, 0xf5, 0xaa, 0x5b, 0x97
]);
pub const SPEC_eca62b3e1f18: BindingSpec = BindingSpec::new(
  ID_eca62b3e1f18,
  BindingKind::Direct,
  ABI_eca62b3e1f18,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_eca62b3e1f18 {
  const SPEC: BindingSpec = SPEC_eca62b3e1f18;
}

pub struct Binding_24e4b7e644d1;
pub const ID_24e4b7e644d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode*"
);
pub const ABI_24e4b7e644d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x7c, 0x34, 0xae, 0x55, 0x7d, 0x98, 0x90, 0xe9, 0x6a, 0x36, 0x7f, 0xc3, 0x4d, 0x8f, 0x6b, 0x0d, 0x33, 0xfd,
  0x34, 0x1e, 0xd3, 0xd6, 0x1e, 0xec, 0xfe, 0x5a, 0xe9, 0x6d, 0xbd, 0x09, 0xba
]);
pub const SPEC_24e4b7e644d1: BindingSpec = BindingSpec::new(
  ID_24e4b7e644d1,
  BindingKind::Direct,
  ABI_24e4b7e644d1,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_24e4b7e644d1 {
  const SPEC: BindingSpec = SPEC_24e4b7e644d1;
}

pub struct Binding_6e3f853154d7;
pub const ID_6e3f853154d7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentNumericInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentNumericInput~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput*"
);
pub const ABI_6e3f853154d7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0xe0, 0x84, 0x5d, 0x30, 0xd6, 0x36, 0xb6, 0x1b, 0x01, 0x2f, 0x2b, 0xc1, 0x7e, 0x56, 0x41, 0x8c, 0x31, 0x96,
  0xf9, 0xeb, 0x96, 0x2f, 0x61, 0x49, 0x22, 0x9c, 0x11, 0x74, 0xe9, 0x0a, 0x60
]);
pub const SPEC_6e3f853154d7: BindingSpec = BindingSpec::new(
  ID_6e3f853154d7,
  BindingKind::Direct,
  ABI_6e3f853154d7,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_6e3f853154d7 {
  const SPEC: BindingSpec = SPEC_6e3f853154d7;
}

pub struct Binding_cb10cdf9e013;
pub const ID_cb10cdf9e013: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentPortrait",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentPortrait~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPortrait*"
);
pub const ABI_cb10cdf9e013: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x33, 0xb7, 0xe9, 0x28, 0xc8, 0x5c, 0xf2, 0x19, 0xdc, 0xbe, 0x92, 0x16, 0xa5, 0xca, 0xc3, 0x8e, 0x3a, 0x5b,
  0x85, 0x4c, 0x27, 0x14, 0xdf, 0x83, 0x93, 0x50, 0x2a, 0x16, 0x8d, 0x7d, 0x56
]);
pub const SPEC_cb10cdf9e013: BindingSpec = BindingSpec::new(
  ID_cb10cdf9e013,
  BindingKind::Direct,
  ABI_cb10cdf9e013,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_cb10cdf9e013 {
  const SPEC: BindingSpec = SPEC_cb10cdf9e013;
}

pub struct Binding_2131afc4ec1c;
pub const ID_2131afc4ec1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentPreview",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentPreview~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPreview*"
);
pub const ABI_2131afc4ec1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x7a, 0x1b, 0x49, 0x0a, 0x22, 0x6c, 0xbb, 0xdb, 0xe9, 0x4d, 0xac, 0x22, 0xd9, 0xe9, 0xd6, 0x38, 0x50, 0x3a,
  0x8e, 0xf5, 0xab, 0x4a, 0x47, 0x1f, 0x6b, 0xa9, 0x7a, 0x2c, 0x53, 0x55, 0x5d
]);
pub const SPEC_2131afc4ec1c: BindingSpec = BindingSpec::new(
  ID_2131afc4ec1c,
  BindingKind::Direct,
  ABI_2131afc4ec1c,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_2131afc4ec1c {
  const SPEC: BindingSpec = SPEC_2131afc4ec1c;
}

pub struct Binding_8497b7ac7560;
pub const ID_8497b7ac7560: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentRadioButton",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentRadioButton~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentRadioButton*"
);
pub const ABI_8497b7ac7560: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x0b, 0x4c, 0x99, 0x8e, 0xa4, 0xbc, 0x52, 0x62, 0xc4, 0x8e, 0x8e, 0xcd, 0x47, 0x95, 0xb1, 0x69, 0x88, 0x9c,
  0xcd, 0x10, 0x1d, 0xd4, 0x74, 0xac, 0x57, 0x49, 0x59, 0x31, 0x6f, 0x1f, 0x4f
]);
pub const SPEC_8497b7ac7560: BindingSpec = BindingSpec::new(
  ID_8497b7ac7560,
  BindingKind::Direct,
  ABI_8497b7ac7560,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_8497b7ac7560 {
  const SPEC: BindingSpec = SPEC_8497b7ac7560;
}

pub struct Binding_ee1f6bf582ba;
pub const ID_ee1f6bf582ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentScrollBar",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentScrollBar~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar*"
);
pub const ABI_ee1f6bf582ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xec, 0x82, 0x32, 0xeb, 0x54, 0x20, 0xa0, 0xbf, 0x0e, 0x6d, 0x3d, 0xdb, 0xa0, 0x4c, 0xd9, 0xbf, 0x9f, 0x05,
  0x32, 0xba, 0x75, 0x8a, 0x6a, 0x60, 0x9a, 0xe8, 0xfa, 0x17, 0x8f, 0x39, 0xc3
]);
pub const SPEC_ee1f6bf582ba: BindingSpec = BindingSpec::new(
  ID_ee1f6bf582ba,
  BindingKind::Direct,
  ABI_ee1f6bf582ba,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_ee1f6bf582ba {
  const SPEC: BindingSpec = SPEC_ee1f6bf582ba;
}

pub struct Binding_a3a46e28ac26;
pub const ID_a3a46e28ac26: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentSlider",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentSlider~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider*"
);
pub const ABI_a3a46e28ac26: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3c, 0xde, 0x14, 0xfc, 0x89, 0x81, 0x05, 0xde, 0x0b, 0xdb, 0x6a, 0x9a, 0x8f, 0xd8, 0xba, 0x98, 0x0a, 0x88, 0x84,
  0x66, 0x33, 0xea, 0xa4, 0x21, 0xc8, 0x0d, 0x32, 0x74, 0x57, 0x20, 0xde, 0x15
]);
pub const SPEC_a3a46e28ac26: BindingSpec = BindingSpec::new(
  ID_a3a46e28ac26,
  BindingKind::Direct,
  ABI_a3a46e28ac26,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_a3a46e28ac26 {
  const SPEC: BindingSpec = SPEC_a3a46e28ac26;
}

pub struct Binding_88497bb446e5;
pub const ID_88497bb446e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentTab",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentTab~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTab*"
);
pub const ABI_88497bb446e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0x14, 0x95, 0x90, 0xf5, 0x0e, 0x14, 0xef, 0x9e, 0x95, 0x55, 0x89, 0xb3, 0x58, 0xb1, 0x36, 0x20, 0xf4, 0x64,
  0xc3, 0xed, 0xbf, 0xd4, 0x44, 0xfd, 0x13, 0x12, 0x67, 0xbd, 0x05, 0x84, 0x5f
]);
pub const SPEC_88497bb446e5: BindingSpec = BindingSpec::new(
  ID_88497bb446e5,
  BindingKind::Direct,
  ABI_88497bb446e5,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_88497bb446e5 {
  const SPEC: BindingSpec = SPEC_88497bb446e5;
}

pub struct Binding_894120081114;
pub const ID_894120081114: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentTextInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentTextInput~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput*"
);
pub const ABI_894120081114: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xfb, 0x7e, 0x9e, 0xe3, 0x33, 0x7a, 0xde, 0x55, 0xe8, 0xee, 0xe8, 0xdd, 0xa6, 0xbb, 0x1f, 0x69, 0xa7, 0xab,
  0xa4, 0x70, 0x39, 0x7b, 0x58, 0xed, 0x09, 0x0a, 0xda, 0xab, 0xd4, 0x0e, 0x14
]);
pub const SPEC_894120081114: BindingSpec = BindingSpec::new(
  ID_894120081114,
  BindingKind::Direct,
  ABI_894120081114,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_894120081114 {
  const SPEC: BindingSpec = SPEC_894120081114;
}

pub struct Binding_7a08690ef77c;
pub const ID_7a08690ef77c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentTextNineGrid",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentTextNineGrid~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextNineGrid*"
);
pub const ABI_7a08690ef77c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x8c, 0x0e, 0x2b, 0x5a, 0x80, 0xc2, 0x04, 0x66, 0xe7, 0x22, 0x1c, 0x4a, 0xb4, 0x5e, 0x90, 0x3a, 0x77, 0x64,
  0x67, 0x70, 0xd2, 0xe8, 0x1d, 0x4c, 0x1a, 0x57, 0x55, 0x09, 0xa5, 0xb2, 0xd4
]);
pub const SPEC_7a08690ef77c: BindingSpec = BindingSpec::new(
  ID_7a08690ef77c,
  BindingKind::Direct,
  ABI_7a08690ef77c,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_7a08690ef77c {
  const SPEC: BindingSpec = SPEC_7a08690ef77c;
}

pub struct Binding_0dfc3d612af5;
pub const ID_0dfc3d612af5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentTreeList",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentTreeList~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList*"
);
pub const ABI_0dfc3d612af5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x81, 0xa8, 0x12, 0x72, 0x2a, 0x25, 0xab, 0xfd, 0x0d, 0x2d, 0xfa, 0x8c, 0x30, 0x34, 0xa1, 0x7c, 0x84, 0x24,
  0x4a, 0xdb, 0xa9, 0x6f, 0x8a, 0x60, 0x00, 0xe4, 0x2f, 0x9a, 0xb6, 0x9b, 0x94
]);
pub const SPEC_0dfc3d612af5: BindingSpec = BindingSpec::new(
  ID_0dfc3d612af5,
  BindingKind::Direct,
  ABI_0dfc3d612af5,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0dfc3d612af5 {
  const SPEC: BindingSpec = SPEC_0dfc3d612af5;
}

pub struct Binding_2bf66e190488;
pub const ID_2bf66e190488: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkComponentWindow",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkComponentWindow~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentWindow*"
);
pub const ABI_2bf66e190488: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x2e, 0x5b, 0x13, 0x1c, 0xbd, 0x0b, 0x7c, 0xf9, 0x50, 0xdb, 0x94, 0xc6, 0x9f, 0xab, 0xfe, 0x74, 0x37, 0xc7,
  0x1e, 0x27, 0x89, 0xba, 0x1b, 0x31, 0xf3, 0xdf, 0x60, 0xf8, 0x6b, 0xec, 0x00
]);
pub const SPEC_2bf66e190488: BindingSpec = BindingSpec::new(
  ID_2bf66e190488,
  BindingKind::Direct,
  ABI_2bf66e190488,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_2bf66e190488 {
  const SPEC: BindingSpec = SPEC_2bf66e190488;
}

pub struct Binding_e740e8688880;
pub const ID_e740e8688880: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkCounterNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkCounterNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkCounterNode*"
);
pub const ABI_e740e8688880: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x6c, 0xbe, 0xc4, 0xff, 0x3d, 0x1b, 0x83, 0xbc, 0x4c, 0x03, 0x45, 0x5b, 0x47, 0x90, 0x7f, 0xf3, 0xbc, 0xfd,
  0x89, 0x9e, 0x3c, 0x9d, 0xdd, 0x03, 0x05, 0x41, 0x08, 0x08, 0xeb, 0xd3, 0x95
]);
pub const SPEC_e740e8688880: BindingSpec = BindingSpec::new(
  ID_e740e8688880,
  BindingKind::Direct,
  ABI_e740e8688880,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_e740e8688880 {
  const SPEC: BindingSpec = SPEC_e740e8688880;
}

pub struct Binding_a93ac45fc5d3;
pub const ID_a93ac45fc5d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkImageNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkImageNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkImageNode*"
);
pub const ABI_a93ac45fc5d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x60, 0x0a, 0x1a, 0xfe, 0xfb, 0xc5, 0x99, 0x57, 0x51, 0x49, 0xda, 0xd0, 0x56, 0x89, 0xe0, 0x84, 0x58, 0xf0,
  0x9f, 0xda, 0x53, 0xe8, 0xc9, 0x0d, 0x90, 0x86, 0x90, 0x51, 0xfe, 0xd8, 0x78
]);
pub const SPEC_a93ac45fc5d3: BindingSpec = BindingSpec::new(
  ID_a93ac45fc5d3,
  BindingKind::Direct,
  ABI_a93ac45fc5d3,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_a93ac45fc5d3 {
  const SPEC: BindingSpec = SPEC_a93ac45fc5d3;
}

pub struct Binding_49d70e6bd11f;
pub const ID_49d70e6bd11f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkNineGridNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkNineGridNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkNineGridNode*"
);
pub const ABI_49d70e6bd11f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0xe5, 0x9d, 0x50, 0x49, 0xd3, 0xca, 0x71, 0xc3, 0x9a, 0xd7, 0x64, 0x06, 0x70, 0x51, 0x3e, 0x4d, 0x63, 0x66,
  0xd2, 0xeb, 0xc6, 0x6d, 0xa3, 0x77, 0xb1, 0x95, 0x25, 0xb1, 0xf5, 0xb1, 0x1d
]);
pub const SPEC_49d70e6bd11f: BindingSpec = BindingSpec::new(
  ID_49d70e6bd11f,
  BindingKind::Direct,
  ABI_49d70e6bd11f,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_49d70e6bd11f {
  const SPEC: BindingSpec = SPEC_49d70e6bd11f;
}

pub struct Binding_f998ef0db1fa;
pub const ID_f998ef0db1fa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetAsAtkTextNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetAsAtkTextNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*"
);
pub const ABI_f998ef0db1fa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x2f, 0xa6, 0xd6, 0xf9, 0x21, 0x31, 0x97, 0x8f, 0x4e, 0x39, 0x81, 0xac, 0x78, 0x4a, 0x28, 0x07, 0x9c, 0x13,
  0xe9, 0x48, 0x91, 0xc5, 0xd0, 0xbd, 0x0c, 0xff, 0x64, 0x16, 0x82, 0x92, 0x98
]);
pub const SPEC_f998ef0db1fa: BindingSpec = BindingSpec::new(
  ID_f998ef0db1fa,
  BindingKind::Direct,
  ABI_f998ef0db1fa,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_f998ef0db1fa {
  const SPEC: BindingSpec = SPEC_f998ef0db1fa;
}

pub struct Binding_693f7cae9921;
pub const ID_693f7cae9921: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetBaseNodeId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetBaseNodeId~System.UInt32"
);
pub const ABI_693f7cae9921: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x55, 0x50, 0x61, 0xfb, 0x3f, 0x38, 0x7b, 0x98, 0x8a, 0x96, 0x2e, 0xa7, 0x48, 0xf8, 0xa0, 0x42, 0x71, 0x6e,
  0x3b, 0x4f, 0x02, 0x96, 0x2b, 0xba, 0xbc, 0xd2, 0x7c, 0xda, 0xd0, 0x6a, 0x4b
]);
pub const SPEC_693f7cae9921: BindingSpec = BindingSpec::new(
  ID_693f7cae9921,
  BindingKind::Direct,
  ABI_693f7cae9921,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_693f7cae9921 {
  const SPEC: BindingSpec = SPEC_693f7cae9921;
}

pub struct Binding_224259b603ab;
pub const ID_224259b603ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetBounds",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetBounds(FFXIVClientStructs.FFXIV.Common.Math.Bounds*)"
);
pub const ABI_224259b603ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0xc5, 0x3e, 0x56, 0x31, 0xe2, 0xe6, 0x48, 0xad, 0x9d, 0x29, 0xff, 0x80, 0x7b, 0x08, 0x7a, 0xf6, 0x9f, 0x98,
  0xcb, 0xea, 0x47, 0xa1, 0x85, 0x64, 0xf6, 0x99, 0xa3, 0x4b, 0x2b, 0x17, 0x7c
]);
pub const SPEC_224259b603ab: BindingSpec = BindingSpec::new(
  ID_224259b603ab,
  BindingKind::Direct,
  ABI_224259b603ab,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_224259b603ab {
  const SPEC: BindingSpec = SPEC_224259b603ab;
}

pub struct Binding_f3ea0027218c;
pub const ID_f3ea0027218c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetComponent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetComponent~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_f3ea0027218c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x97, 0x34, 0x78, 0xc0, 0x37, 0xd5, 0x9d, 0xb0, 0x69, 0x32, 0x58, 0x73, 0x8b, 0xef, 0xe6, 0x0d, 0xd7, 0x25,
  0x29, 0x76, 0x5a, 0xd6, 0xbe, 0x49, 0x89, 0xc5, 0x91, 0x01, 0xa7, 0x1d, 0x29
]);
pub const SPEC_f3ea0027218c: BindingSpec = BindingSpec::new(
  ID_f3ea0027218c,
  BindingKind::Direct,
  ABI_f3ea0027218c,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_f3ea0027218c {
  const SPEC: BindingSpec = SPEC_f3ea0027218c;
}

pub struct Binding_26f733a5741a;
pub const ID_26f733a5741a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetHeight",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetHeight~System.UInt16"
);
pub const ABI_26f733a5741a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0x4f, 0xa8, 0x06, 0x0c, 0x23, 0xeb, 0x85, 0xed, 0xd5, 0xd3, 0xab, 0xbb, 0xd5, 0x55, 0x16, 0x8d, 0x6e, 0x3d,
  0x95, 0x37, 0x1a, 0x8d, 0x1d, 0x2a, 0x16, 0xbf, 0x95, 0xb7, 0xb6, 0xeb, 0xf7
]);
pub const SPEC_26f733a5741a: BindingSpec = BindingSpec::new(
  ID_26f733a5741a,
  BindingKind::Direct,
  ABI_26f733a5741a,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_26f733a5741a {
  const SPEC: BindingSpec = SPEC_26f733a5741a;
}

pub struct Binding_3fe274032e4b;
pub const ID_3fe274032e4b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetPositionFloat",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetPositionFloat(System.Single*,System.Single*)"
);
pub const ABI_3fe274032e4b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x43, 0xf3, 0x0c, 0x6f, 0x77, 0xb4, 0x86, 0xdc, 0xc3, 0x29, 0x8b, 0xc0, 0x99, 0x44, 0xce, 0xe7, 0x5d, 0x9b,
  0x51, 0xbc, 0xe7, 0x06, 0xa4, 0x84, 0x12, 0xf6, 0x7b, 0xa2, 0x3c, 0xcf, 0x8d
]);
pub const SPEC_3fe274032e4b: BindingSpec = BindingSpec::new(
  ID_3fe274032e4b,
  BindingKind::Direct,
  ABI_3fe274032e4b,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_3fe274032e4b {
  const SPEC: BindingSpec = SPEC_3fe274032e4b;
}

pub struct Binding_0eb719b2e50d;
pub const ID_0eb719b2e50d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetPositionShort",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetPositionShort(System.Int16*,System.Int16*)"
);
pub const ABI_0eb719b2e50d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x2b, 0xbd, 0xc3, 0x80, 0x49, 0xa5, 0xf7, 0x46, 0x29, 0xb4, 0x4c, 0xaf, 0x01, 0xff, 0x51, 0xf3, 0x14, 0x14,
  0x70, 0xa3, 0x5c, 0xe8, 0x7b, 0x78, 0xad, 0x6c, 0x45, 0x7d, 0xb3, 0xf2, 0xf2
]);
pub const SPEC_0eb719b2e50d: BindingSpec = BindingSpec::new(
  ID_0eb719b2e50d,
  BindingKind::Direct,
  ABI_0eb719b2e50d,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0eb719b2e50d {
  const SPEC: BindingSpec = SPEC_0eb719b2e50d;
}

pub struct Binding_f98d5760b2a5;
pub const ID_f98d5760b2a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetPriority",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetPriority~System.UInt16"
);
pub const ABI_f98d5760b2a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xb6, 0x08, 0x50, 0x27, 0xd0, 0x86, 0x58, 0xc5, 0x2f, 0xfd, 0x8b, 0x3d, 0xc6, 0x9c, 0x00, 0x66, 0x22, 0xc6,
  0xe5, 0x47, 0x95, 0x04, 0xa6, 0x97, 0xfb, 0x61, 0xb3, 0xb5, 0xe8, 0x6c, 0x28
]);
pub const SPEC_f98d5760b2a5: BindingSpec = BindingSpec::new(
  ID_f98d5760b2a5,
  BindingKind::Direct,
  ABI_f98d5760b2a5,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_f98d5760b2a5 {
  const SPEC: BindingSpec = SPEC_f98d5760b2a5;
}

pub struct Binding_30a327b2853a;
pub const ID_30a327b2853a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetRotationDegrees",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetRotationDegrees~System.Single"
);
pub const ABI_30a327b2853a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x20, 0x09, 0x46, 0xf2, 0x41, 0xe0, 0x35, 0xd9, 0xc1, 0x23, 0xf8, 0x2d, 0xe9, 0xc9, 0xda, 0x06, 0x37, 0x00,
  0x6a, 0xd2, 0x42, 0xd3, 0xe8, 0xcc, 0xa5, 0x36, 0x7f, 0x91, 0x25, 0x92, 0xee
]);
pub const SPEC_30a327b2853a: BindingSpec = BindingSpec::new(
  ID_30a327b2853a,
  BindingKind::Direct,
  ABI_30a327b2853a,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_30a327b2853a {
  const SPEC: BindingSpec = SPEC_30a327b2853a;
}

pub struct Binding_a5ec451180fa;
pub const ID_a5ec451180fa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetRotation",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetRotation~System.Single"
);
pub const ABI_a5ec451180fa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x10, 0x03, 0xf6, 0xb1, 0xc1, 0xff, 0x55, 0x49, 0x64, 0x34, 0xe8, 0x83, 0x40, 0x70, 0xe3, 0xb4, 0xed, 0x79,
  0xc0, 0x6b, 0x00, 0x66, 0xb1, 0xe2, 0xbf, 0xf0, 0x96, 0x0b, 0x9a, 0x9e, 0x08
]);
pub const SPEC_a5ec451180fa: BindingSpec = BindingSpec::new(
  ID_a5ec451180fa,
  BindingKind::Direct,
  ABI_a5ec451180fa,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_a5ec451180fa {
  const SPEC: BindingSpec = SPEC_a5ec451180fa;
}

pub struct Binding_0ef665373060;
pub const ID_0ef665373060: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkResNode",
  "GetScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode.GetScale(System.Single*,System.Single*)"
);
pub const ABI_0ef665373060: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x6d, 0x46, 0xb2, 0x39, 0x23, 0x9e, 0xaa, 0x39, 0xa5, 0xe5, 0x87, 0x17, 0xa6, 0x1a, 0xe9, 0x3c, 0x71, 0x3f,
  0x24, 0x5b, 0x8c, 0x89, 0x97, 0xd7, 0xe2, 0x53, 0xfc, 0x2f, 0xad, 0x37, 0xe9
]);
pub const SPEC_0ef665373060: BindingSpec = BindingSpec::new(
  ID_0ef665373060,
  BindingKind::Direct,
  ABI_0ef665373060,
  super::layouts_023::Layout_b7eaf5007eb6
);
impl Binding for Binding_0ef665373060 {
  const SPEC: BindingSpec = SPEC_0ef665373060;
}
