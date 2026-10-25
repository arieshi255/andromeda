#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_a7241d8fedce;
pub const ID_a7241d8fedce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "CheckWindowCollisionAtCoords",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.CheckWindowCollisionAtCoords(System.Int16,System.Int16)~System.Boolean"
);
pub const ABI_a7241d8fedce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xd8, 0xa4, 0x41, 0x75, 0x33, 0x74, 0x4e, 0x6f, 0x2e, 0x35, 0xd3, 0xc2, 0x18, 0x5a, 0x21, 0xe8, 0x4c, 0x67,
  0x94, 0x29, 0x91, 0x08, 0x3a, 0x7e, 0xbf, 0x49, 0x79, 0x69, 0xea, 0x80, 0x67
]);
pub const SPEC_a7241d8fedce: BindingSpec = BindingSpec::new(
  ID_a7241d8fedce,
  BindingKind::Virtual,
  ABI_a7241d8fedce,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a7241d8fedce {
  const SPEC: BindingSpec = SPEC_a7241d8fedce;
}

pub struct Binding_b28c33ed599b;
pub const ID_b28c33ed599b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "ClearOperationGuide",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.ClearOperationGuide(System.Int32)~System.Boolean"
);
pub const ABI_b28c33ed599b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1f, 0x27, 0x88, 0x31, 0x73, 0x87, 0x3a, 0xce, 0xc6, 0x9d, 0xe5, 0xce, 0xe2, 0x66, 0x08, 0x71, 0x51, 0x2b, 0xa3,
  0xf9, 0x28, 0x2a, 0x57, 0x85, 0xa6, 0xa1, 0x84, 0xb3, 0x5d, 0x62, 0x9e, 0x92
]);
pub const SPEC_b28c33ed599b: BindingSpec = BindingSpec::new(
  ID_b28c33ed599b,
  BindingKind::Direct,
  ABI_b28c33ed599b,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_b28c33ed599b {
  const SPEC: BindingSpec = SPEC_b28c33ed599b;
}

pub struct Binding_59c5b4594529;
pub const ID_59c5b4594529: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Close",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Close(System.Boolean)~System.Boolean"
);
pub const ABI_59c5b4594529: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xea, 0x5a, 0x09, 0x30, 0xbc, 0x6c, 0x57, 0x6a, 0xe8, 0x0d, 0xa0, 0xee, 0x2e, 0xe7, 0xdc, 0x1d, 0xb8, 0xa0,
  0x7e, 0x51, 0x09, 0x3d, 0xce, 0xf7, 0x27, 0x10, 0xc7, 0x83, 0xde, 0x14, 0x75
]);
pub const SPEC_59c5b4594529: BindingSpec = BindingSpec::new(
  ID_59c5b4594529,
  BindingKind::Virtual,
  ABI_59c5b4594529,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_59c5b4594529 {
  const SPEC: BindingSpec = SPEC_59c5b4594529;
}

pub struct Binding_4570c70d9573;
pub const ID_4570c70d9573: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "ContainsNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.ContainsNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)~System.Boolean"
);
pub const ABI_4570c70d9573: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x73, 0xf9, 0xe1, 0xc2, 0x99, 0xd6, 0x67, 0x89, 0x97, 0xe3, 0x4e, 0x14, 0xb0, 0x9d, 0xf2, 0xcc, 0x5f, 0x9d,
  0xaa, 0x5f, 0x7c, 0x72, 0x5b, 0x0e, 0xb4, 0x67, 0xf6, 0xaf, 0xd9, 0x65, 0x63
]);
pub const SPEC_4570c70d9573: BindingSpec = BindingSpec::new(
  ID_4570c70d9573,
  BindingKind::Direct,
  ABI_4570c70d9573,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_4570c70d9573 {
  const SPEC: BindingSpec = SPEC_4570c70d9573;
}

pub struct Binding_0ed9c5c971de;
pub const ID_0ed9c5c971de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_0ed9c5c971de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x76, 0xbd, 0xb8, 0xb3, 0x5a, 0xb7, 0x06, 0xac, 0x49, 0x83, 0x99, 0x37, 0xaf, 0x55, 0x70, 0xfc, 0x8e, 0x33,
  0x68, 0x64, 0x66, 0x5e, 0x61, 0xa7, 0xfa, 0xea, 0x1c, 0x36, 0xcf, 0x5f, 0xf9
]);
pub const SPEC_0ed9c5c971de: BindingSpec = BindingSpec::new(
  ID_0ed9c5c971de,
  BindingKind::Direct,
  ABI_0ed9c5c971de,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_0ed9c5c971de {
  const SPEC: BindingSpec = SPEC_0ed9c5c971de;
}

pub struct Binding_d6f61f875713;
pub const ID_d6f61f875713: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Destructor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Destructor"
);
pub const ABI_d6f61f875713: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0xac, 0xcf, 0x32, 0x88, 0xe7, 0xf1, 0x49, 0x46, 0xc4, 0xd7, 0x51, 0x5a, 0x93, 0x3d, 0x9e, 0x9a, 0x2f, 0x1a,
  0xf9, 0xa8, 0x03, 0x7d, 0xc5, 0x08, 0x27, 0x84, 0x0b, 0xb4, 0x24, 0x60, 0x93
]);
pub const SPEC_d6f61f875713: BindingSpec = BindingSpec::new(
  ID_d6f61f875713,
  BindingKind::Direct,
  ABI_d6f61f875713,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_d6f61f875713 {
  const SPEC: BindingSpec = SPEC_d6f61f875713;
}

pub struct Binding_f29b3bfa3588;
pub const ID_f29b3bfa3588: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Draw",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Draw"
);
pub const ABI_f29b3bfa3588: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0x57, 0x66, 0x67, 0x97, 0x43, 0x4f, 0x7c, 0x80, 0x2f, 0x55, 0x7a, 0x6a, 0xdd, 0x97, 0xaa, 0xf3, 0xea, 0x5a,
  0x9d, 0xbb, 0x2a, 0x60, 0x4c, 0xb3, 0x3a, 0xeb, 0x3e, 0xfc, 0xc3, 0x95, 0x7a
]);
pub const SPEC_f29b3bfa3588: BindingSpec = BindingSpec::new(
  ID_f29b3bfa3588,
  BindingKind::Virtual,
  ABI_f29b3bfa3588,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_f29b3bfa3588 {
  const SPEC: BindingSpec = SPEC_f29b3bfa3588;
}

pub struct Binding_007d01a8e9e5;
pub const ID_007d01a8e9e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Finalizer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Finalizer"
);
pub const ABI_007d01a8e9e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0xa6, 0xed, 0x9d, 0x92, 0x1f, 0xd2, 0x30, 0x14, 0x4f, 0x9e, 0xb1, 0x1b, 0x0e, 0x62, 0x36, 0x10, 0x4c, 0x25,
  0x82, 0xae, 0x28, 0xf4, 0x02, 0x0a, 0x17, 0x16, 0x50, 0x47, 0xc6, 0xc1, 0x7d
]);
pub const SPEC_007d01a8e9e5: BindingSpec = BindingSpec::new(
  ID_007d01a8e9e5,
  BindingKind::Virtual,
  ABI_007d01a8e9e5,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_007d01a8e9e5 {
  const SPEC: BindingSpec = SPEC_007d01a8e9e5;
}

pub struct Binding_3804b1774d77;
pub const ID_3804b1774d77: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "FireCallback",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.FireCallback(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.Boolean)~System.Boolean"
);
pub const ABI_3804b1774d77: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0x65, 0x66, 0xdf, 0xa7, 0xe0, 0xc4, 0xa2, 0xdf, 0x44, 0x52, 0x3d, 0xc7, 0xc2, 0xce, 0xf3, 0xfb, 0xaa, 0x17,
  0x7b, 0x92, 0x0c, 0xb4, 0x1c, 0x21, 0x93, 0xbb, 0x0d, 0xb0, 0x41, 0x4e, 0x79
]);
pub const SPEC_3804b1774d77: BindingSpec = BindingSpec::new(
  ID_3804b1774d77,
  BindingKind::Direct,
  ABI_3804b1774d77,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_3804b1774d77 {
  const SPEC: BindingSpec = SPEC_3804b1774d77;
}

pub struct Binding_f366ff23b23b;
pub const ID_f366ff23b23b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "FireCallbackInt",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.FireCallbackInt(System.Int32)~System.Boolean"
);
pub const ABI_f366ff23b23b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x79, 0x87, 0xfe, 0x26, 0x82, 0xc7, 0x6d, 0x66, 0x41, 0x81, 0xb1, 0x74, 0x7a, 0x95, 0x34, 0x32, 0x67, 0x2a,
  0xac, 0xf1, 0x3a, 0x14, 0x01, 0x02, 0x61, 0xa3, 0x9b, 0xa9, 0x90, 0xd5, 0xf4
]);
pub const SPEC_f366ff23b23b: BindingSpec = BindingSpec::new(
  ID_f366ff23b23b,
  BindingKind::Direct,
  ABI_f366ff23b23b,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_f366ff23b23b {
  const SPEC: BindingSpec = SPEC_f366ff23b23b;
}

pub struct Binding_25667c4a8c4a;
pub const ID_25667c4a8c4a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "FireCallbackWithResult",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.FireCallbackWithResult(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_25667c4a8c4a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xc8, 0xd9, 0x52, 0x2b, 0xdb, 0x50, 0x14, 0x8e, 0x18, 0x19, 0xc8, 0xa0, 0x2d, 0x14, 0xb8, 0x2c, 0x4d, 0xe4,
  0xb0, 0xe4, 0x7e, 0x11, 0xb8, 0x90, 0xb6, 0x3e, 0xf7, 0x95, 0x09, 0xaa, 0x82
]);
pub const SPEC_25667c4a8c4a: BindingSpec = BindingSpec::new(
  ID_25667c4a8c4a,
  BindingKind::Direct,
  ABI_25667c4a8c4a,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_25667c4a8c4a {
  const SPEC: BindingSpec = SPEC_25667c4a8c4a;
}

pub struct Binding_cff959c8dde7;
pub const ID_cff959c8dde7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "FireCloseCallback",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.FireCloseCallback"
);
pub const ABI_cff959c8dde7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0xfc, 0x73, 0xb6, 0x47, 0x15, 0x2d, 0xe3, 0x62, 0xce, 0x61, 0x82, 0x56, 0x1f, 0x3d, 0x65, 0x27, 0x2a, 0x88,
  0x93, 0x5f, 0x8e, 0xaa, 0xc2, 0x54, 0x53, 0x03, 0xf1, 0x6c, 0x06, 0xca, 0x5d
]);
pub const SPEC_cff959c8dde7: BindingSpec = BindingSpec::new(
  ID_cff959c8dde7,
  BindingKind::Virtual,
  ABI_cff959c8dde7,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_cff959c8dde7 {
  const SPEC: BindingSpec = SPEC_cff959c8dde7;
}

pub struct Binding_a395fd1c7abf;
pub const ID_a395fd1c7abf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Focus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Focus"
);
pub const ABI_a395fd1c7abf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x47, 0x4e, 0xfa, 0xea, 0xa1, 0x2a, 0x29, 0x03, 0xe7, 0x8a, 0x92, 0xf6, 0x59, 0x28, 0x1a, 0x36, 0xeb, 0x90,
  0x9c, 0x4c, 0x13, 0x50, 0x62, 0x05, 0xf5, 0xde, 0xcb, 0xfe, 0xfa, 0x4e, 0x22
]);
pub const SPEC_a395fd1c7abf: BindingSpec = BindingSpec::new(
  ID_a395fd1c7abf,
  BindingKind::Virtual,
  ABI_a395fd1c7abf,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a395fd1c7abf {
  const SPEC: BindingSpec = SPEC_a395fd1c7abf;
}

pub struct Binding_d8821dce15bf;
pub const ID_d8821dce15bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetComponentButtonById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetComponentButtonById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*"
);
pub const ABI_d8821dce15bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x14, 0x34, 0x21, 0xff, 0xaf, 0xb3, 0x8a, 0xde, 0x08, 0x2d, 0xe8, 0x23, 0xb0, 0x50, 0x25, 0x5b, 0x78, 0x57,
  0xa9, 0xe5, 0x60, 0x9b, 0x84, 0xef, 0x00, 0x59, 0x72, 0x22, 0x32, 0x0f, 0x55
]);
pub const SPEC_d8821dce15bf: BindingSpec = BindingSpec::new(
  ID_d8821dce15bf,
  BindingKind::Direct,
  ABI_d8821dce15bf,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_d8821dce15bf {
  const SPEC: BindingSpec = SPEC_d8821dce15bf;
}

pub struct Binding_a2fd53190ab4;
pub const ID_a2fd53190ab4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetComponentByNodeId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetComponentByNodeId(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_a2fd53190ab4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0xce, 0xe7, 0xda, 0x9f, 0x7a, 0xd8, 0x97, 0x57, 0xb0, 0xaf, 0xce, 0xde, 0x59, 0x36, 0x1d, 0x95, 0x73, 0x70,
  0x95, 0x5b, 0x0b, 0xbe, 0xd4, 0x55, 0xcb, 0x36, 0x25, 0x00, 0x9a, 0xf2, 0x64
]);
pub const SPEC_a2fd53190ab4: BindingSpec = BindingSpec::new(
  ID_a2fd53190ab4,
  BindingKind::Direct,
  ABI_a2fd53190ab4,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_a2fd53190ab4 {
  const SPEC: BindingSpec = SPEC_a2fd53190ab4;
}

pub struct Binding_08c15f5bad30;
pub const ID_08c15f5bad30: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetComponentListById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetComponentListById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList*"
);
pub const ABI_08c15f5bad30: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0xfe, 0x6c, 0x07, 0x38, 0x57, 0x2c, 0xb3, 0x29, 0x00, 0x2f, 0x71, 0x98, 0x45, 0x2e, 0x96, 0x84, 0x20, 0x27,
  0x14, 0x3a, 0x32, 0xf1, 0x12, 0x78, 0xd8, 0x1a, 0xa1, 0x7f, 0x2f, 0x38, 0x6a
]);
pub const SPEC_08c15f5bad30: BindingSpec = BindingSpec::new(
  ID_08c15f5bad30,
  BindingKind::Direct,
  ABI_08c15f5bad30,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_08c15f5bad30 {
  const SPEC: BindingSpec = SPEC_08c15f5bad30;
}

pub struct Binding_c079044cbc08;
pub const ID_c079044cbc08: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetGlobalUIScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetGlobalUIScale~System.Single"
);
pub const ABI_c079044cbc08: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0xdc, 0x39, 0x79, 0x3e, 0x06, 0xba, 0x2b, 0x09, 0x80, 0x7f, 0xca, 0x78, 0xed, 0xfc, 0x63, 0xb3, 0x8a, 0x41,
  0x93, 0xce, 0x42, 0x05, 0x03, 0x4c, 0x0b, 0xc6, 0x9e, 0xb6, 0x57, 0x79, 0x52
]);
pub const SPEC_c079044cbc08: BindingSpec = BindingSpec::new(
  ID_c079044cbc08,
  BindingKind::Direct,
  ABI_c079044cbc08,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_c079044cbc08 {
  const SPEC: BindingSpec = SPEC_c079044cbc08;
}

pub struct Binding_ca17546630ce;
pub const ID_ca17546630ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetImageNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetImageNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkImageNode*"
);
pub const ABI_ca17546630ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x5c, 0x81, 0x6d, 0x3c, 0x39, 0xd3, 0x49, 0x25, 0x26, 0xe6, 0x11, 0x02, 0x23, 0x70, 0xc7, 0x7e, 0xfe, 0xbd,
  0x13, 0x7b, 0x0e, 0x8c, 0x51, 0xf2, 0x99, 0x9c, 0x2f, 0x04, 0x86, 0x36, 0x8c
]);
pub const SPEC_ca17546630ce: BindingSpec = BindingSpec::new(
  ID_ca17546630ce,
  BindingKind::Direct,
  ABI_ca17546630ce,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_ca17546630ce {
  const SPEC: BindingSpec = SPEC_ca17546630ce;
}

pub struct Binding_ba1198762785;
pub const ID_ba1198762785: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_ba1198762785: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0xb4, 0x52, 0x36, 0x80, 0x0d, 0xd7, 0xb3, 0xc3, 0x43, 0x36, 0xd3, 0xda, 0x88, 0x84, 0x2c, 0x9e, 0x26, 0x27,
  0x85, 0xfe, 0xee, 0x13, 0xa4, 0xcf, 0x7f, 0xd5, 0x61, 0xfd, 0x4b, 0x4e, 0xaa
]);
pub const SPEC_ba1198762785: BindingSpec = BindingSpec::new(
  ID_ba1198762785,
  BindingKind::Direct,
  ABI_ba1198762785,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_ba1198762785 {
  const SPEC: BindingSpec = SPEC_ba1198762785;
}

pub struct Binding_7717da1a06a3;
pub const ID_7717da1a06a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetPosition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetPosition(System.Int16*,System.Int16*)"
);
pub const ABI_7717da1a06a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0xc4, 0x06, 0x52, 0x2c, 0xbf, 0xf0, 0x49, 0xa5, 0x5d, 0x28, 0x10, 0x68, 0x55, 0x92, 0xd7, 0x66, 0xc2, 0x0a,
  0xd7, 0xf3, 0x86, 0x77, 0x95, 0xd3, 0xef, 0x76, 0xd9, 0x8a, 0x16, 0x03, 0x93
]);
pub const SPEC_7717da1a06a3: BindingSpec = BindingSpec::new(
  ID_7717da1a06a3,
  BindingKind::Virtual,
  ABI_7717da1a06a3,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_7717da1a06a3 {
  const SPEC: BindingSpec = SPEC_7717da1a06a3;
}

pub struct Binding_fc3340cbef9b;
pub const ID_fc3340cbef9b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetRootBounds",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetRootBounds(FFXIVClientStructs.FFXIV.Common.Math.Bounds*)"
);
pub const ABI_fc3340cbef9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0xed, 0x96, 0xa8, 0x52, 0xe3, 0x41, 0x4b, 0x03, 0x54, 0x62, 0x27, 0xeb, 0xc8, 0x14, 0x52, 0xa5, 0xde, 0xbc,
  0x21, 0xa1, 0x7c, 0x5b, 0x2e, 0x30, 0x41, 0x68, 0x1d, 0xcb, 0xf1, 0xde, 0x10
]);
pub const SPEC_fc3340cbef9b: BindingSpec = BindingSpec::new(
  ID_fc3340cbef9b,
  BindingKind::Virtual,
  ABI_fc3340cbef9b,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_fc3340cbef9b {
  const SPEC: BindingSpec = SPEC_fc3340cbef9b;
}

pub struct Binding_6626206f47af;
pub const ID_6626206f47af: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetRootNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetRootNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_6626206f47af: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x9b, 0x4f, 0x93, 0xfc, 0x72, 0xf1, 0x30, 0x25, 0x11, 0x5a, 0x34, 0x37, 0x98, 0x79, 0xac, 0x84, 0xca, 0x9b,
  0x8d, 0xe4, 0x37, 0x4b, 0xf7, 0x9b, 0xd5, 0x1d, 0x8c, 0x99, 0x24, 0xbf, 0xd0
]);
pub const SPEC_6626206f47af: BindingSpec = BindingSpec::new(
  ID_6626206f47af,
  BindingKind::Virtual,
  ABI_6626206f47af,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_6626206f47af {
  const SPEC: BindingSpec = SPEC_6626206f47af;
}

pub struct Binding_17f384a83603;
pub const ID_17f384a83603: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetScaledHeight",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetScaledHeight(System.Boolean)~System.Single"
);
pub const ABI_17f384a83603: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x39, 0x4c, 0xd0, 0x48, 0xab, 0xa5, 0xda, 0xc6, 0x4a, 0xb0, 0x6d, 0x4a, 0x9c, 0x7d, 0x7c, 0xdb, 0xeb, 0xbc,
  0xf9, 0x3e, 0x17, 0x2e, 0x9b, 0xb1, 0x4c, 0x1c, 0x30, 0xbb, 0x0d, 0x45, 0x93
]);
pub const SPEC_17f384a83603: BindingSpec = BindingSpec::new(
  ID_17f384a83603,
  BindingKind::Direct,
  ABI_17f384a83603,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_17f384a83603 {
  const SPEC: BindingSpec = SPEC_17f384a83603;
}

pub struct Binding_ab0cf87f8aac;
pub const ID_ab0cf87f8aac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetScaledWidth",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetScaledWidth(System.Boolean)~System.Single"
);
pub const ABI_ab0cf87f8aac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x62, 0x38, 0xaa, 0xda, 0xda, 0x1f, 0x48, 0x35, 0x2a, 0x8e, 0xbf, 0x81, 0xa5, 0xcb, 0x3a, 0xc9, 0xc1, 0xf9, 0x50,
  0x1f, 0x78, 0xed, 0x47, 0x16, 0xec, 0x6d, 0x8d, 0x68, 0x57, 0x4e, 0xe0, 0x3e
]);
pub const SPEC_ab0cf87f8aac: BindingSpec = BindingSpec::new(
  ID_ab0cf87f8aac,
  BindingKind::Direct,
  ABI_ab0cf87f8aac,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_ab0cf87f8aac {
  const SPEC: BindingSpec = SPEC_ab0cf87f8aac;
}

pub struct Binding_17b60af06c53;
pub const ID_17b60af06c53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetScale~System.Single"
);
pub const ABI_17b60af06c53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x82, 0xff, 0xa9, 0x8f, 0x4d, 0x4f, 0x0f, 0xb3, 0x6d, 0x61, 0x36, 0xff, 0xae, 0x29, 0x86, 0xe5, 0xae, 0xb2,
  0x52, 0x90, 0x32, 0x76, 0x7d, 0x54, 0x3d, 0xe0, 0x29, 0xee, 0x29, 0xe0, 0xfb
]);
pub const SPEC_17b60af06c53: BindingSpec = BindingSpec::new(
  ID_17b60af06c53,
  BindingKind::Direct,
  ABI_17b60af06c53,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_17b60af06c53 {
  const SPEC: BindingSpec = SPEC_17b60af06c53;
}

pub struct Binding_510a3d56ed70;
pub const ID_510a3d56ed70: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetSize(System.UInt16*,System.UInt16*,System.Boolean)"
);
pub const ABI_510a3d56ed70: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xe6, 0x67, 0x54, 0x19, 0x1a, 0xb7, 0x8c, 0x3e, 0x9c, 0x75, 0x90, 0x8e, 0x0e, 0x71, 0x62, 0x1e, 0xa2, 0x0d,
  0xf6, 0xba, 0xb3, 0xb3, 0x72, 0x31, 0x4e, 0xce, 0x3d, 0xc1, 0xcc, 0x53, 0x94
]);
pub const SPEC_510a3d56ed70: BindingSpec = BindingSpec::new(
  ID_510a3d56ed70,
  BindingKind::Virtual,
  ABI_510a3d56ed70,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_510a3d56ed70 {
  const SPEC: BindingSpec = SPEC_510a3d56ed70;
}

pub struct Binding_6c5cc56fd6d3;
pub const ID_6c5cc56fd6d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetTextNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetTextNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*"
);
pub const ABI_6c5cc56fd6d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0xe0, 0x0a, 0xd5, 0x0e, 0x3f, 0x27, 0x7e, 0x18, 0xdf, 0xe0, 0x22, 0x3b, 0xd7, 0x52, 0xc7, 0xe4, 0x5f, 0xd7,
  0x1d, 0xd9, 0xb7, 0x49, 0x07, 0x1c, 0xcd, 0x65, 0xfc, 0x0b, 0x3b, 0xd0, 0x33
]);
pub const SPEC_6c5cc56fd6d3: BindingSpec = BindingSpec::new(
  ID_6c5cc56fd6d3,
  BindingKind::Direct,
  ABI_6c5cc56fd6d3,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_6c5cc56fd6d3 {
  const SPEC: BindingSpec = SPEC_6c5cc56fd6d3;
}

pub struct Binding_05a6a8b4d9db;
pub const ID_05a6a8b4d9db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetUnitBaseForFocus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetUnitBaseForFocus~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_05a6a8b4d9db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3c, 0x19, 0x3a, 0x2f, 0x93, 0x87, 0xf8, 0x40, 0x55, 0xcf, 0x0e, 0x79, 0xaf, 0x05, 0xb4, 0x55, 0xe7, 0x9a, 0xc0,
  0x1e, 0x1c, 0xe2, 0xdd, 0x14, 0xa9, 0xe4, 0x5e, 0x93, 0x8e, 0x9e, 0xc7, 0x35
]);
pub const SPEC_05a6a8b4d9db: BindingSpec = BindingSpec::new(
  ID_05a6a8b4d9db,
  BindingKind::Virtual,
  ABI_05a6a8b4d9db,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_05a6a8b4d9db {
  const SPEC: BindingSpec = SPEC_05a6a8b4d9db;
}

pub struct Binding_5fdb1d3e67a7;
pub const ID_5fdb1d3e67a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetWindowBounds",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetWindowBounds(FFXIVClientStructs.FFXIV.Common.Math.Bounds*)"
);
pub const ABI_5fdb1d3e67a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0xcb, 0x00, 0xa9, 0x48, 0x32, 0xb8, 0x5f, 0x85, 0xb1, 0x8a, 0x5c, 0x99, 0x59, 0x98, 0x12, 0x6a, 0xd7, 0x2b,
  0xf2, 0x02, 0xa4, 0x13, 0xed, 0x39, 0x65, 0x6d, 0xf3, 0xc8, 0x58, 0x10, 0xe2
]);
pub const SPEC_5fdb1d3e67a7: BindingSpec = BindingSpec::new(
  ID_5fdb1d3e67a7,
  BindingKind::Virtual,
  ABI_5fdb1d3e67a7,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_5fdb1d3e67a7 {
  const SPEC: BindingSpec = SPEC_5fdb1d3e67a7;
}

pub struct Binding_5261e1d57811;
pub const ID_5261e1d57811: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetX",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetX~System.Int16"
);
pub const ABI_5261e1d57811: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x3f, 0x75, 0xbb, 0xc8, 0xf3, 0xb8, 0x4e, 0x4b, 0x29, 0x12, 0x40, 0x56, 0x55, 0x8a, 0xfa, 0x01, 0xbc, 0x54,
  0x81, 0x5d, 0x40, 0xe4, 0x1b, 0x90, 0x19, 0xe4, 0x5e, 0x50, 0x4f, 0x5c, 0xbb
]);
pub const SPEC_5261e1d57811: BindingSpec = BindingSpec::new(
  ID_5261e1d57811,
  BindingKind::Virtual,
  ABI_5261e1d57811,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_5261e1d57811 {
  const SPEC: BindingSpec = SPEC_5261e1d57811;
}

pub struct Binding_157558b3962d;
pub const ID_157558b3962d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "GetY",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.GetY~System.Int16"
);
pub const ABI_157558b3962d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x63, 0xf8, 0xb7, 0x9b, 0x36, 0xb6, 0xaa, 0x83, 0x72, 0xea, 0x04, 0x06, 0x9d, 0xd4, 0x90, 0x42, 0x37, 0x8a,
  0x49, 0x0b, 0x2b, 0x36, 0x1e, 0x71, 0x24, 0xe8, 0xd5, 0x52, 0x7e, 0xca, 0xaa
]);
pub const SPEC_157558b3962d: BindingSpec = BindingSpec::new(
  ID_157558b3962d,
  BindingKind::Virtual,
  ABI_157558b3962d,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_157558b3962d {
  const SPEC: BindingSpec = SPEC_157558b3962d;
}

pub struct Binding_345e6506d4f4;
pub const ID_345e6506d4f4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "HandleBackButtonInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.HandleBackButtonInput(System.Int32,System.Boolean)~System.Boolean"
);
pub const ABI_345e6506d4f4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x04, 0x2b, 0x27, 0xe8, 0xa9, 0x9a, 0x61, 0x5c, 0x7c, 0x97, 0x2e, 0x56, 0xc2, 0x66, 0xef, 0x79, 0x3b, 0x39,
  0xeb, 0x16, 0x2d, 0x3a, 0xa5, 0xb4, 0x3b, 0xd3, 0x87, 0x42, 0xd7, 0x04, 0x10
]);
pub const SPEC_345e6506d4f4: BindingSpec = BindingSpec::new(
  ID_345e6506d4f4,
  BindingKind::Virtual,
  ABI_345e6506d4f4,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_345e6506d4f4 {
  const SPEC: BindingSpec = SPEC_345e6506d4f4;
}

pub struct Binding_1228173f9523;
pub const ID_1228173f9523: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "HandleCursorTypeChange",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.HandleCursorTypeChange~System.Boolean"
);
pub const ABI_1228173f9523: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xe2, 0x2b, 0x03, 0xca, 0x25, 0xf8, 0xe4, 0x1c, 0xb2, 0x80, 0xb7, 0x17, 0x82, 0x48, 0x95, 0xfe, 0xe9, 0xe2,
  0x3c, 0x99, 0x1a, 0xcc, 0xff, 0xd1, 0x47, 0x6e, 0xb4, 0x9b, 0x89, 0x92, 0x17
]);
pub const SPEC_1228173f9523: BindingSpec = BindingSpec::new(
  ID_1228173f9523,
  BindingKind::Virtual,
  ABI_1228173f9523,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_1228173f9523 {
  const SPEC: BindingSpec = SPEC_1228173f9523;
}

pub struct Binding_bc0ada252963;
pub const ID_bc0ada252963: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "HandleCustomInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.HandleCustomInput(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkInputData*)~System.Boolean"
);
pub const ABI_bc0ada252963: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x29, 0x5c, 0x00, 0x13, 0xaa, 0xdc, 0xb5, 0xab, 0x4f, 0x9d, 0xdf, 0x93, 0x17, 0x62, 0xc1, 0x42, 0x04, 0xee,
  0xfd, 0x76, 0xd1, 0x61, 0x70, 0x77, 0xd5, 0xc9, 0x02, 0x55, 0x4a, 0xc7, 0x4f
]);
pub const SPEC_bc0ada252963: BindingSpec = BindingSpec::new(
  ID_bc0ada252963,
  BindingKind::Virtual,
  ABI_bc0ada252963,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_bc0ada252963 {
  const SPEC: BindingSpec = SPEC_bc0ada252963;
}

pub struct Binding_45bab40fc14f;
pub const ID_45bab40fc14f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "HandleDPadInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.HandleDPadInput(System.Int32,System.Boolean)~System.Boolean"
);
pub const ABI_45bab40fc14f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x55, 0x52, 0x7c, 0x19, 0xa1, 0xd3, 0x72, 0xfa, 0x78, 0x97, 0xbd, 0x25, 0x82, 0xab, 0x06, 0x6d, 0xa7, 0x69,
  0xac, 0xe5, 0x70, 0xa8, 0xff, 0xbc, 0x5f, 0xaf, 0x13, 0xc5, 0x82, 0xe3, 0x69
]);
pub const SPEC_45bab40fc14f: BindingSpec = BindingSpec::new(
  ID_45bab40fc14f,
  BindingKind::Virtual,
  ABI_45bab40fc14f,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_45bab40fc14f {
  const SPEC: BindingSpec = SPEC_45bab40fc14f;
}

pub struct Binding_648f5ffb8a3e;
pub const ID_648f5ffb8a3e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Hide",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Hide(System.Boolean,System.Boolean,System.UInt32)"
);
pub const ABI_648f5ffb8a3e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf6, 0x75, 0x01, 0x28, 0xb4, 0x13, 0xa6, 0x80, 0xee, 0x8d, 0x26, 0x7c, 0x9a, 0x53, 0xcf, 0x61, 0x99, 0x09, 0xf4,
  0x65, 0x45, 0xc0, 0x93, 0xaa, 0x62, 0x93, 0x85, 0x4e, 0xa8, 0xb9, 0x92, 0x05
]);
pub const SPEC_648f5ffb8a3e: BindingSpec = BindingSpec::new(
  ID_648f5ffb8a3e,
  BindingKind::Virtual,
  ABI_648f5ffb8a3e,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_648f5ffb8a3e {
  const SPEC: BindingSpec = SPEC_648f5ffb8a3e;
}

pub struct Binding_61afed5b18c6;
pub const ID_61afed5b18c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Hide2",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Hide2"
);
pub const ABI_61afed5b18c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0xd6, 0x14, 0x87, 0x35, 0x7f, 0xb5, 0x07, 0xe2, 0xd4, 0x0e, 0x7d, 0x97, 0xeb, 0x68, 0x68, 0xa3, 0xcb, 0x6c,
  0x56, 0x43, 0xc5, 0x9c, 0xbb, 0x39, 0x52, 0x05, 0x68, 0x54, 0xfb, 0xf9, 0x27
]);
pub const SPEC_61afed5b18c6: BindingSpec = BindingSpec::new(
  ID_61afed5b18c6,
  BindingKind::Virtual,
  ABI_61afed5b18c6,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_61afed5b18c6 {
  const SPEC: BindingSpec = SPEC_61afed5b18c6;
}

pub struct Binding_b1b8f47102d5;
pub const ID_b1b8f47102d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.Initialize"
);
pub const ABI_b1b8f47102d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x3c, 0xed, 0xf2, 0x9c, 0x58, 0xd1, 0x0d, 0x5b, 0x0f, 0xd1, 0x7d, 0x31, 0xec, 0x1c, 0x09, 0x88, 0x5b, 0x35,
  0x92, 0xd5, 0x69, 0xf8, 0xbe, 0x99, 0xb1, 0x82, 0x17, 0x5e, 0x41, 0xde, 0x04
]);
pub const SPEC_b1b8f47102d5: BindingSpec = BindingSpec::new(
  ID_b1b8f47102d5,
  BindingKind::Virtual,
  ABI_b1b8f47102d5,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_b1b8f47102d5 {
  const SPEC: BindingSpec = SPEC_b1b8f47102d5;
}

pub struct Binding_514922f45307;
pub const ID_514922f45307: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "IsFullyLoaded",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.IsFullyLoaded~System.Boolean"
);
pub const ABI_514922f45307: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0x0c, 0x1f, 0x0a, 0xa2, 0xa7, 0x96, 0x4e, 0x89, 0x84, 0x59, 0x57, 0xd3, 0x7d, 0x1d, 0xe4, 0x71, 0x26, 0xd1,
  0xa5, 0x61, 0xd0, 0xc8, 0x1b, 0xed, 0xb6, 0x31, 0xcf, 0x52, 0x94, 0x3a, 0xc0
]);
pub const SPEC_514922f45307: BindingSpec = BindingSpec::new(
  ID_514922f45307,
  BindingKind::Virtual,
  ABI_514922f45307,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_514922f45307 {
  const SPEC: BindingSpec = SPEC_514922f45307;
}

pub struct Binding_3e8d42399c81;
pub const ID_3e8d42399c81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "LoadUldResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.LoadUldResourceHandle~System.Boolean"
);
pub const ABI_3e8d42399c81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0xe4, 0xfd, 0xb9, 0xc7, 0x9e, 0x42, 0xfa, 0xee, 0x6b, 0x0c, 0x8f, 0x31, 0x0a, 0x9b, 0x73, 0xc9, 0xbd, 0x5b,
  0x51, 0x7d, 0x1b, 0x12, 0x1a, 0x9f, 0xd8, 0x53, 0x2b, 0xc0, 0x3d, 0x8f, 0x66
]);
pub const SPEC_3e8d42399c81: BindingSpec = BindingSpec::new(
  ID_3e8d42399c81,
  BindingKind::Virtual,
  ABI_3e8d42399c81,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_3e8d42399c81 {
  const SPEC: BindingSpec = SPEC_3e8d42399c81;
}

pub struct Binding_7c6586ad7f9d;
pub const ID_7c6586ad7f9d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "MoveDelta",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.MoveDelta(System.Int16*,System.Int16*)~System.Boolean"
);
pub const ABI_7c6586ad7f9d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x11, 0x40, 0x8a, 0xbc, 0x76, 0x41, 0x94, 0xc8, 0x07, 0xcc, 0xcb, 0xaf, 0x80, 0x7a, 0xce, 0xbc, 0xe5, 0x11,
  0x37, 0xff, 0x00, 0x08, 0xab, 0xc2, 0xaf, 0xe1, 0x39, 0x09, 0xd5, 0xc1, 0xab
]);
pub const SPEC_7c6586ad7f9d: BindingSpec = BindingSpec::new(
  ID_7c6586ad7f9d,
  BindingKind::Direct,
  ABI_7c6586ad7f9d,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_7c6586ad7f9d {
  const SPEC: BindingSpec = SPEC_7c6586ad7f9d;
}

pub struct Binding_835a8cd8f680;
pub const ID_835a8cd8f680: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnConfigLoaded",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnConfigLoaded(System.Boolean)"
);
pub const ABI_835a8cd8f680: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x18, 0xdc, 0x08, 0xde, 0xf6, 0x63, 0x41, 0x47, 0xda, 0xaf, 0xdb, 0x39, 0xe0, 0x88, 0xe4, 0x11, 0xd3, 0x3f,
  0x21, 0x64, 0xfa, 0x2b, 0x3e, 0x06, 0xa2, 0xd6, 0x89, 0x40, 0xf0, 0xf5, 0x91
]);
pub const SPEC_835a8cd8f680: BindingSpec = BindingSpec::new(
  ID_835a8cd8f680,
  BindingKind::Virtual,
  ABI_835a8cd8f680,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_835a8cd8f680 {
  const SPEC: BindingSpec = SPEC_835a8cd8f680;
}

pub struct Binding_6304efde2e7d;
pub const ID_6304efde2e7d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnFocusChange",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnFocusChange(System.Boolean)"
);
pub const ABI_6304efde2e7d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x54, 0xfd, 0x99, 0x7b, 0xad, 0xf4, 0x33, 0x15, 0x0d, 0x95, 0xee, 0x5e, 0xc5, 0xd5, 0xa4, 0xc6, 0x3e, 0x06,
  0x46, 0x65, 0x7d, 0xa9, 0x9c, 0x00, 0x68, 0x6a, 0x14, 0x34, 0x13, 0xe8, 0x64
]);
pub const SPEC_6304efde2e7d: BindingSpec = BindingSpec::new(
  ID_6304efde2e7d,
  BindingKind::Virtual,
  ABI_6304efde2e7d,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_6304efde2e7d {
  const SPEC: BindingSpec = SPEC_6304efde2e7d;
}

pub struct Binding_716523193b2f;
pub const ID_716523193b2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnMouseOut",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnMouseOut"
);
pub const ABI_716523193b2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x07, 0x81, 0x30, 0x2e, 0x13, 0x0a, 0xc2, 0xb0, 0xc2, 0xc9, 0xd9, 0xf0, 0x2b, 0x68, 0xcf, 0x63, 0xcd, 0xec,
  0x50, 0x06, 0xfb, 0xd3, 0x3a, 0xda, 0x5f, 0xd6, 0xdf, 0x38, 0x40, 0x89, 0x69
]);
pub const SPEC_716523193b2f: BindingSpec = BindingSpec::new(
  ID_716523193b2f,
  BindingKind::Virtual,
  ABI_716523193b2f,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_716523193b2f {
  const SPEC: BindingSpec = SPEC_716523193b2f;
}

pub struct Binding_9c96b961b88e;
pub const ID_9c96b961b88e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnMouseOver",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnMouseOver"
);
pub const ABI_9c96b961b88e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x81, 0xac, 0xca, 0x3e, 0x95, 0x58, 0x0a, 0xcd, 0xad, 0x30, 0x60, 0x98, 0x9b, 0xfb, 0x90, 0x1a, 0xcd, 0xa5,
  0x35, 0x48, 0x09, 0x54, 0x36, 0x83, 0xfb, 0x2b, 0x44, 0x6e, 0x14, 0xb3, 0x29
]);
pub const SPEC_9c96b961b88e: BindingSpec = BindingSpec::new(
  ID_9c96b961b88e,
  BindingKind::Virtual,
  ABI_9c96b961b88e,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_9c96b961b88e {
  const SPEC: BindingSpec = SPEC_9c96b961b88e;
}

pub struct Binding_df762109f5b2;
pub const ID_df762109f5b2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnMove",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnMove"
);
pub const ABI_df762109f5b2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0xbc, 0x5a, 0x85, 0x66, 0x14, 0x2e, 0x11, 0x00, 0x6e, 0x02, 0x8e, 0xfd, 0x19, 0x0e, 0x1f, 0xf9, 0x03, 0x24,
  0x1a, 0xad, 0x53, 0x6b, 0xeb, 0xb7, 0x60, 0xeb, 0x3d, 0x3b, 0x43, 0x4b, 0xfc
]);
pub const SPEC_df762109f5b2: BindingSpec = BindingSpec::new(
  ID_df762109f5b2,
  BindingKind::Virtual,
  ABI_df762109f5b2,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_df762109f5b2 {
  const SPEC: BindingSpec = SPEC_df762109f5b2;
}

pub struct Binding_43515859568f;
pub const ID_43515859568f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnRefresh",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnRefresh(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_43515859568f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x1d, 0x6a, 0xc8, 0x31, 0x35, 0xa6, 0xb6, 0xa5, 0x57, 0x29, 0xcb, 0x98, 0x50, 0x43, 0xbc, 0xde, 0x8a, 0xf1,
  0x7d, 0x0e, 0x2b, 0xd2, 0xd2, 0xbf, 0x43, 0x59, 0x79, 0xfc, 0x2b, 0xa1, 0xed
]);
pub const SPEC_43515859568f: BindingSpec = BindingSpec::new(
  ID_43515859568f,
  BindingKind::Virtual,
  ABI_43515859568f,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_43515859568f {
  const SPEC: BindingSpec = SPEC_43515859568f;
}

pub struct Binding_10a553b57b8b;
pub const ID_10a553b57b8b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnRequestedUpdate",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnRequestedUpdate(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData**,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData**)"
);
pub const ABI_10a553b57b8b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0xa5, 0xac, 0xec, 0xe4, 0x4e, 0x08, 0xc6, 0xc5, 0x08, 0xfd, 0xc5, 0x27, 0x23, 0x35, 0x9a, 0xd0, 0xb3, 0x72,
  0x1f, 0x89, 0x5c, 0x86, 0xaa, 0x11, 0xb6, 0xde, 0x13, 0x3b, 0x7a, 0x02, 0x58
]);
pub const SPEC_10a553b57b8b: BindingSpec = BindingSpec::new(
  ID_10a553b57b8b,
  BindingKind::Virtual,
  ABI_10a553b57b8b,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_10a553b57b8b {
  const SPEC: BindingSpec = SPEC_10a553b57b8b;
}

pub struct Binding_9a575b7b9cba;
pub const ID_9a575b7b9cba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnScreenSizeChange",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnScreenSizeChange(System.Int32,System.Int32)"
);
pub const ABI_9a575b7b9cba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x6a, 0x81, 0xff, 0x2f, 0x1f, 0x3b, 0x1e, 0xe4, 0xae, 0x4e, 0x51, 0xaa, 0xe1, 0xd9, 0x50, 0xa3, 0xdd, 0x4a,
  0xc0, 0xd9, 0x1d, 0xb1, 0x14, 0x77, 0xd2, 0x8e, 0x63, 0x9d, 0xd2, 0xa3, 0x4f
]);
pub const SPEC_9a575b7b9cba: BindingSpec = BindingSpec::new(
  ID_9a575b7b9cba,
  BindingKind::Virtual,
  ABI_9a575b7b9cba,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_9a575b7b9cba {
  const SPEC: BindingSpec = SPEC_9a575b7b9cba;
}

pub struct Binding_0f4d33940035;
pub const ID_0f4d33940035: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUnitBase",
  "OnSetup",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase.OnSetup(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)"
);
pub const ABI_0f4d33940035: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xc7, 0x6d, 0xf6, 0x03, 0x42, 0x87, 0x22, 0xb3, 0x3b, 0x89, 0x35, 0x82, 0xf3, 0x3a, 0x45, 0x48, 0xae, 0x85,
  0x5e, 0x2d, 0xb7, 0x65, 0x65, 0xdd, 0xaa, 0x80, 0x23, 0x20, 0xb8, 0x3b, 0x14
]);
pub const SPEC_0f4d33940035: BindingSpec = BindingSpec::new(
  ID_0f4d33940035,
  BindingKind::Virtual,
  ABI_0f4d33940035,
  super::layouts_023::Layout_86627f47a491
);
impl Binding for Binding_0f4d33940035 {
  const SPEC: BindingSpec = SPEC_0f4d33940035;
}
