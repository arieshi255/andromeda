#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_62139cec1871;
pub const ID_62139cec1871: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "SetTargetStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.SetTargetStatus(System.Int32)"
);
pub const ABI_62139cec1871: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x2f, 0xbc, 0x70, 0xba, 0x16, 0x3e, 0x66, 0x50, 0x25, 0x88, 0xec, 0xfc, 0xc8, 0xb6, 0x2d, 0x3c, 0x30, 0x43,
  0x5d, 0x92, 0x9f, 0xa3, 0x39, 0xd0, 0x02, 0xdc, 0xe2, 0xaf, 0x2b, 0x8b, 0x7f
]);
pub const SPEC_62139cec1871: BindingSpec = BindingSpec::new(
  ID_62139cec1871,
  BindingKind::Virtual,
  ABI_62139cec1871,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_62139cec1871 {
  const SPEC: BindingSpec = SPEC_62139cec1871;
}

pub struct Binding_6530f4be29bf;
pub const ID_6530f4be29bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "SetTransparency",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.SetTransparency(System.Single)"
);
pub const ABI_6530f4be29bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x0a, 0xcd, 0xc0, 0xf1, 0x3b, 0xfb, 0x35, 0x5b, 0x3b, 0xf4, 0x97, 0x19, 0xcc, 0x13, 0x7c, 0x80, 0x76, 0x16,
  0xb1, 0xfe, 0xba, 0x5a, 0x73, 0x03, 0x6c, 0x2b, 0xfa, 0xfe, 0x6a, 0x52, 0x3c
]);
pub const SPEC_6530f4be29bf: BindingSpec = BindingSpec::new(
  ID_6530f4be29bf,
  BindingKind::Virtual,
  ABI_6530f4be29bf,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_6530f4be29bf {
  const SPEC: BindingSpec = SPEC_6530f4be29bf;
}

pub struct Binding_c2f72439cafb;
pub const ID_c2f72439cafb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "UpdateCulling",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.UpdateCulling"
);
pub const ABI_c2f72439cafb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x91, 0x9c, 0x35, 0xb4, 0x8d, 0x7c, 0x8e, 0x02, 0x90, 0x69, 0xda, 0x95, 0x41, 0xff, 0xc0, 0xa6, 0x41, 0xe2,
  0xf1, 0x4a, 0xe8, 0xc1, 0xf8, 0x66, 0x0e, 0x6c, 0xbf, 0xe9, 0xbb, 0xa7, 0xb2
]);
pub const SPEC_c2f72439cafb: BindingSpec = BindingSpec::new(
  ID_c2f72439cafb,
  BindingKind::Virtual,
  ABI_c2f72439cafb,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_c2f72439cafb {
  const SPEC: BindingSpec = SPEC_c2f72439cafb;
}

pub struct Binding_492f855e11b1;
pub const ID_492f855e11b1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "UpdateMaterials",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.UpdateMaterials"
);
pub const ABI_492f855e11b1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0x30, 0x60, 0x41, 0x6e, 0x3a, 0xc5, 0x17, 0x82, 0x15, 0x45, 0x96, 0x03, 0x08, 0xcd, 0xd6, 0xc4, 0x1b, 0x9c,
  0x91, 0x44, 0x25, 0xb2, 0xb2, 0x0f, 0x34, 0x91, 0xbd, 0x93, 0xde, 0xb9, 0x15
]);
pub const SPEC_492f855e11b1: BindingSpec = BindingSpec::new(
  ID_492f855e11b1,
  BindingKind::Virtual,
  ABI_492f855e11b1,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_492f855e11b1 {
  const SPEC: BindingSpec = SPEC_492f855e11b1;
}

pub struct Binding_62cf08c74c36;
pub const ID_62cf08c74c36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "UpdateTransforms",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.UpdateTransforms(System.Boolean)"
);
pub const ABI_62cf08c74c36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x10, 0x46, 0xb6, 0x76, 0xbe, 0x08, 0xd7, 0x30, 0xe5, 0x13, 0x67, 0x2a, 0x96, 0x1b, 0xa6, 0xb1, 0xfc, 0x32,
  0x4c, 0x13, 0xa0, 0x30, 0xff, 0x15, 0x61, 0x51, 0x20, 0x17, 0xad, 0xf7, 0x25
]);
pub const SPEC_62cf08c74c36: BindingSpec = BindingSpec::new(
  ID_62cf08c74c36,
  BindingKind::Virtual,
  ABI_62cf08c74c36,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_62cf08c74c36 {
  const SPEC: BindingSpec = SPEC_62cf08c74c36;
}

pub struct Binding_5a11b6390626;
pub const ID_5a11b6390626: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "EnvLocation",
  "TryCreate",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation.TryCreate~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation*"
);
pub const ABI_5a11b6390626: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0x30, 0xab, 0x78, 0x6c, 0x91, 0x66, 0x91, 0x1b, 0xee, 0x72, 0xed, 0x60, 0xdc, 0xa0, 0xd7, 0x78, 0x95, 0x58,
  0xea, 0xc0, 0x19, 0x8b, 0x45, 0x56, 0x9e, 0x9c, 0x82, 0xa3, 0x9e, 0x0a, 0x87
]);
pub const SPEC_5a11b6390626: BindingSpec = BindingSpec::new(
  ID_5a11b6390626,
  BindingKind::Direct,
  ABI_5a11b6390626,
  super::layouts_008::Layout_7dea47ca33ea
);
impl Binding for Binding_5a11b6390626 {
  const SPEC: BindingSpec = SPEC_5a11b6390626;
}

pub struct Binding_0e081241d37f;
pub const ID_0e081241d37f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "EnvLocation",
  "TryDestroy",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation.TryDestroy(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation**)"
);
pub const ABI_0e081241d37f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x16, 0x68, 0xd0, 0x62, 0x13, 0x27, 0x90, 0x45, 0x1b, 0x62, 0x8a, 0xb9, 0xee, 0x63, 0x73, 0xf9, 0xb2, 0xb0,
  0xc9, 0xd9, 0xd5, 0x84, 0xad, 0xb2, 0xc3, 0xe1, 0x7f, 0xb5, 0xac, 0x5c, 0x93
]);
pub const SPEC_0e081241d37f: BindingSpec = BindingSpec::new(
  ID_0e081241d37f,
  BindingKind::Direct,
  ABI_0e081241d37f,
  super::layouts_008::Layout_7dea47ca33ea
);
impl Binding for Binding_0e081241d37f {
  const SPEC: BindingSpec = SPEC_0e081241d37f;
}

pub struct Binding_0a8d1066f907;
pub const ID_0a8d1066f907: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "EnvScene",
  "AddLocation",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvScene.AddLocation(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation*)~System.Boolean"
);
pub const ABI_0a8d1066f907: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x78, 0x36, 0xfa, 0xc7, 0xb9, 0xf2, 0x36, 0xcf, 0x92, 0xe8, 0xf6, 0xa3, 0xd3, 0xc2, 0xa3, 0x84, 0x8d, 0x8d,
  0xad, 0xf7, 0x08, 0xd5, 0x2a, 0x0f, 0xd3, 0xd8, 0x31, 0xcd, 0x2c, 0x25, 0x79
]);
pub const SPEC_0a8d1066f907: BindingSpec = BindingSpec::new(
  ID_0a8d1066f907,
  BindingKind::Direct,
  ABI_0a8d1066f907,
  super::layouts_008::Layout_1a935a46abc9
);
impl Binding for Binding_0a8d1066f907 {
  const SPEC: BindingSpec = SPEC_0a8d1066f907;
}

pub struct Binding_9ef034582c65;
pub const ID_9ef034582c65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "EnvScene",
  "RemoveLocation",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvScene.RemoveLocation(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.EnvLocation*)~System.Boolean"
);
pub const ABI_9ef034582c65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x8a, 0xf8, 0x51, 0x97, 0x23, 0xf4, 0x32, 0x1a, 0xd3, 0x95, 0x65, 0xe1, 0x2d, 0x96, 0xeb, 0x1d, 0xff, 0x5d,
  0x7e, 0x47, 0x49, 0xb1, 0xa0, 0x86, 0x8f, 0x5c, 0x87, 0x93, 0x1b, 0x5b, 0xae
]);
pub const SPEC_9ef034582c65: BindingSpec = BindingSpec::new(
  ID_9ef034582c65,
  BindingKind::Direct,
  ABI_9ef034582c65,
  super::layouts_008::Layout_1a935a46abc9
);
impl Binding for Binding_9ef034582c65 {
  const SPEC: BindingSpec = SPEC_9ef034582c65;
}

pub struct Binding_fbe598c8e9df;
pub const ID_fbe598c8e9df: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Human",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human*"
);
pub const ABI_fbe598c8e9df: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x0b, 0x89, 0x4f, 0x07, 0xce, 0x6c, 0xd9, 0xbc, 0x2a, 0x29, 0xcb, 0x9f, 0x51, 0xba, 0x09, 0x22, 0xe5, 0xe4,
  0xc9, 0x1f, 0xdb, 0x4f, 0xe4, 0x0f, 0x8e, 0x56, 0x2b, 0x26, 0x5a, 0x03, 0x8a
]);
pub const SPEC_fbe598c8e9df: BindingSpec = BindingSpec::new(
  ID_fbe598c8e9df,
  BindingKind::Direct,
  ABI_fbe598c8e9df,
  super::layouts_008::Layout_d78e65ee3315
);
impl Binding for Binding_fbe598c8e9df {
  const SPEC: BindingSpec = SPEC_fbe598c8e9df;
}

pub struct Binding_ef4d82cb1297;
pub const ID_ef4d82cb1297: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawData",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.DrawData.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.DrawData*"
);
pub const ABI_ef4d82cb1297: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd5, 0x8d, 0x1b, 0x29, 0x10, 0x77, 0xd0, 0x17, 0xa5, 0x5c, 0x06, 0x53, 0xdf, 0x0b, 0xa3, 0x8e, 0x21, 0x31, 0x68,
  0x44, 0xf0, 0x3e, 0x21, 0x73, 0x76, 0xe3, 0x87, 0x07, 0x7c, 0x64, 0xec, 0x37
]);
pub const SPEC_ef4d82cb1297: BindingSpec = BindingSpec::new(
  ID_ef4d82cb1297,
  BindingKind::Direct,
  ABI_ef4d82cb1297,
  super::layouts_008::Layout_94f7cd0b923f
);
impl Binding for Binding_ef4d82cb1297 {
  const SPEC: BindingSpec = SPEC_ef4d82cb1297;
}

pub struct Binding_8b087ec368cf;
pub const ID_8b087ec368cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Human",
  "SetupFromCharacterData",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.SetupFromCharacterData(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.DrawData*)~System.Boolean"
);
pub const ABI_8b087ec368cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0xea, 0x89, 0x48, 0x08, 0x21, 0xdc, 0xe7, 0x76, 0x56, 0x9e, 0x14, 0x5a, 0xdd, 0xbf, 0x47, 0x20, 0x2c, 0x93,
  0x9e, 0xe1, 0x7d, 0x97, 0xff, 0xfa, 0xae, 0x1b, 0x4b, 0x2b, 0xca, 0x52, 0xb0
]);
pub const SPEC_8b087ec368cf: BindingSpec = BindingSpec::new(
  ID_8b087ec368cf,
  BindingKind::Direct,
  ABI_8b087ec368cf,
  super::layouts_008::Layout_d78e65ee3315
);
impl Binding for Binding_8b087ec368cf {
  const SPEC: BindingSpec = SPEC_8b087ec368cf;
}

pub struct Binding_88135d148e0e;
pub const ID_88135d148e0e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Human",
  "SetupVisor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.SetupVisor(System.UInt16,System.Boolean)~System.Byte"
);
pub const ABI_88135d148e0e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0x06, 0x3b, 0x43, 0x88, 0xd4, 0x9d, 0x84, 0x36, 0x86, 0xab, 0x38, 0x5b, 0xa5, 0xa5, 0xa3, 0xdc, 0x3f, 0x97,
  0x0c, 0x25, 0x00, 0x55, 0x98, 0xbd, 0xfa, 0xc2, 0x1f, 0xd7, 0xf5, 0x3a, 0xb3
]);
pub const SPEC_88135d148e0e: BindingSpec = BindingSpec::new(
  ID_88135d148e0e,
  BindingKind::Direct,
  ABI_88135d148e0e,
  super::layouts_008::Layout_d78e65ee3315
);
impl Binding for Binding_88135d148e0e {
  const SPEC: BindingSpec = SPEC_88135d148e0e;
}

pub struct Binding_79fe7427261e;
pub const ID_79fe7427261e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Human",
  "UpdateDrawData",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.UpdateDrawData(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Human.DrawData*,System.Boolean)~System.Boolean"
);
pub const ABI_79fe7427261e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0xbc, 0x46, 0x26, 0x30, 0x0a, 0x3c, 0x82, 0x84, 0x69, 0xf0, 0xd2, 0xd7, 0x0c, 0x21, 0x87, 0x7b, 0x3a, 0x64,
  0x2c, 0x11, 0xf4, 0xa6, 0xc0, 0x71, 0xcb, 0x00, 0xe9, 0xe1, 0x89, 0x9e, 0x7d
]);
pub const SPEC_79fe7427261e: BindingSpec = BindingSpec::new(
  ID_79fe7427261e,
  BindingKind::Direct,
  ABI_79fe7427261e,
  super::layouts_008::Layout_d78e65ee3315
);
impl Binding for Binding_79fe7427261e {
  const SPEC: BindingSpec = SPEC_79fe7427261e;
}

pub struct Binding_517e1cdffda6;
pub const ID_517e1cdffda6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Monster",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster*"
);
pub const ABI_517e1cdffda6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0x82, 0x7b, 0xe9, 0x1e, 0x5b, 0xa7, 0xce, 0x6d, 0x89, 0x94, 0x66, 0xbb, 0xef, 0x7c, 0x30, 0xae, 0x4a, 0xb9,
  0x81, 0x3f, 0xd2, 0xc6, 0xfe, 0x21, 0x88, 0x37, 0x21, 0x5a, 0x68, 0xec, 0x21
]);
pub const SPEC_517e1cdffda6: BindingSpec = BindingSpec::new(
  ID_517e1cdffda6,
  BindingKind::Direct,
  ABI_517e1cdffda6,
  super::layouts_009::Layout_9efa5d7a4b6d
);
impl Binding for Binding_517e1cdffda6 {
  const SPEC: BindingSpec = SPEC_517e1cdffda6;
}

pub struct Binding_db79774bbdce;
pub const ID_db79774bbdce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawData",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.DrawData.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.DrawData*"
);
pub const ABI_db79774bbdce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x8e, 0x1c, 0x22, 0x55, 0x34, 0x73, 0xb2, 0x82, 0xdc, 0x90, 0x13, 0x3f, 0x16, 0x8b, 0x7c, 0x67, 0x07, 0xe9,
  0x7f, 0x81, 0x42, 0xd5, 0x28, 0x57, 0xda, 0x16, 0x9c, 0xe1, 0x6b, 0x62, 0x41
]);
pub const SPEC_db79774bbdce: BindingSpec = BindingSpec::new(
  ID_db79774bbdce,
  BindingKind::Direct,
  ABI_db79774bbdce,
  super::layouts_009::Layout_780b81789a3f
);
impl Binding for Binding_db79774bbdce {
  const SPEC: BindingSpec = SPEC_db79774bbdce;
}

pub struct Binding_e9d98eb97cbb;
pub const ID_e9d98eb97cbb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawData",
  "SetLoadMountAnimations",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.DrawData.SetLoadMountAnimations(System.Boolean)"
);
pub const ABI_e9d98eb97cbb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x63, 0x88, 0xac, 0x30, 0xdc, 0x73, 0xd7, 0xa8, 0xcd, 0x29, 0xde, 0x4d, 0xc7, 0x1e, 0xff, 0xba, 0xf0, 0x0d,
  0xde, 0x3b, 0x43, 0x53, 0x7e, 0xf2, 0xa0, 0x7a, 0xd2, 0x99, 0x04, 0xc6, 0x9b
]);
pub const SPEC_e9d98eb97cbb: BindingSpec = BindingSpec::new(
  ID_e9d98eb97cbb,
  BindingKind::Direct,
  ABI_e9d98eb97cbb,
  super::layouts_009::Layout_780b81789a3f
);
impl Binding for Binding_e9d98eb97cbb {
  const SPEC: BindingSpec = SPEC_e9d98eb97cbb;
}

pub struct Binding_1bbd4a4fec4d;
pub const ID_1bbd4a4fec4d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawData",
  "SetLoadOrnamentAnimations",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.DrawData.SetLoadOrnamentAnimations(System.Boolean)"
);
pub const ABI_1bbd4a4fec4d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x2d, 0xbb, 0x7a, 0xa2, 0x4b, 0xb1, 0x6c, 0x62, 0x5a, 0x7e, 0x96, 0xc2, 0xa0, 0xf7, 0x57, 0x27, 0xb4, 0x52,
  0x6e, 0x4e, 0x1c, 0xb9, 0x57, 0xf9, 0x75, 0xa8, 0xf9, 0x11, 0xba, 0x15, 0xb8
]);
pub const SPEC_1bbd4a4fec4d: BindingSpec = BindingSpec::new(
  ID_1bbd4a4fec4d,
  BindingKind::Direct,
  ABI_1bbd4a4fec4d,
  super::layouts_009::Layout_780b81789a3f
);
impl Binding for Binding_1bbd4a4fec4d {
  const SPEC: BindingSpec = SPEC_1bbd4a4fec4d;
}

pub struct Binding_4c7012fdd403;
pub const ID_4c7012fdd403: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Monster",
  "SetupFromData",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Monster.SetupFromData(System.Byte*)~System.Boolean"
);
pub const ABI_4c7012fdd403: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xe3, 0x11, 0x60, 0x21, 0xf3, 0x82, 0x54, 0x34, 0xfb, 0xd4, 0x5f, 0x6e, 0xc3, 0x04, 0x17, 0xb2, 0x80, 0x9b,
  0xab, 0xf0, 0x3e, 0x8c, 0x87, 0xd6, 0xc9, 0x3c, 0x93, 0x77, 0x59, 0x73, 0x5d
]);
pub const SPEC_4c7012fdd403: BindingSpec = BindingSpec::new(
  ID_4c7012fdd403,
  BindingKind::Direct,
  ABI_4c7012fdd403,
  super::layouts_009::Layout_9efa5d7a4b6d
);
impl Binding for Binding_4c7012fdd403 {
  const SPEC: BindingSpec = SPEC_4c7012fdd403;
}

pub struct Binding_32b950512e65;
pub const ID_32b950512e65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Object",
  "AddChild",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object.AddChild(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object*)"
);
pub const ABI_32b950512e65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xc3, 0x98, 0xad, 0x76, 0x06, 0x3c, 0xf8, 0xdb, 0x01, 0xc0, 0x89, 0xf7, 0x6b, 0xe3, 0xd8, 0x78, 0x31, 0x76,
  0x47, 0xd6, 0x44, 0x61, 0x90, 0xda, 0xfb, 0xa8, 0xa9, 0xe5, 0x8a, 0x20, 0xe8
]);
pub const SPEC_32b950512e65: BindingSpec = BindingSpec::new(
  ID_32b950512e65,
  BindingKind::Direct,
  ABI_32b950512e65,
  super::layouts_009::Layout_6bef37dda572
);
impl Binding for Binding_32b950512e65 {
  const SPEC: BindingSpec = SPEC_32b950512e65;
}

pub struct Binding_7261b62b84bb;
pub const ID_7261b62b84bb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Object",
  "CleanupRender",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object.CleanupRender"
);
pub const ABI_7261b62b84bb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x39, 0x51, 0x5c, 0xef, 0x37, 0x17, 0x1c, 0x07, 0x75, 0x49, 0xd7, 0xcf, 0xe6, 0x9f, 0x3e, 0xdf, 0xde, 0x0a,
  0x57, 0x9c, 0x9e, 0x1e, 0x05, 0xfb, 0xff, 0x7d, 0xda, 0x77, 0x10, 0x6b, 0xca
]);
pub const SPEC_7261b62b84bb: BindingSpec = BindingSpec::new(
  ID_7261b62b84bb,
  BindingKind::Virtual,
  ABI_7261b62b84bb,
  super::layouts_009::Layout_6bef37dda572
);
impl Binding for Binding_7261b62b84bb {
  const SPEC: BindingSpec = SPEC_7261b62b84bb;
}

pub struct Binding_08f4fe292b27;
pub const ID_08f4fe292b27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Object",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object*"
);
pub const ABI_08f4fe292b27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x94, 0xad, 0x26, 0x05, 0xd0, 0x02, 0x20, 0xeb, 0x5a, 0x85, 0x12, 0xa4, 0x58, 0xab, 0xa5, 0x59, 0x6f, 0x70,
  0x74, 0x80, 0x4e, 0xf1, 0x39, 0x8d, 0x34, 0x80, 0x63, 0x88, 0xae, 0x8a, 0xd7
]);
pub const SPEC_08f4fe292b27: BindingSpec = BindingSpec::new(
  ID_08f4fe292b27,
  BindingKind::Virtual,
  ABI_08f4fe292b27,
  super::layouts_009::Layout_6bef37dda572
);
impl Binding for Binding_08f4fe292b27 {
  const SPEC: BindingSpec = SPEC_08f4fe292b27;
}

pub struct Binding_235d452cebf5;
pub const ID_235d452cebf5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Object",
  "OnAddedToWorld",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object.OnAddedToWorld"
);
pub const ABI_235d452cebf5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x98, 0x23, 0x40, 0x17, 0x66, 0x45, 0xfa, 0x46, 0xaf, 0x9a, 0x22, 0x19, 0x7c, 0xc1, 0x80, 0xe8, 0x3a, 0x6f,
  0x22, 0x9a, 0x97, 0x01, 0x98, 0x6b, 0xaa, 0x6e, 0xb2, 0x01, 0x95, 0x1f, 0x4d
]);
pub const SPEC_235d452cebf5: BindingSpec = BindingSpec::new(
  ID_235d452cebf5,
  BindingKind::Direct,
  ABI_235d452cebf5,
  super::layouts_009::Layout_6bef37dda572
);
impl Binding for Binding_235d452cebf5 {
  const SPEC: BindingSpec = SPEC_235d452cebf5;
}

pub struct Binding_acb7ae298d56;
pub const ID_acb7ae298d56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Object",
  "UpdateRender",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Object.UpdateRender"
);
pub const ABI_acb7ae298d56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0x1b, 0x53, 0x46, 0x41, 0x71, 0xfc, 0xdf, 0xcd, 0x1a, 0xa2, 0x83, 0x92, 0x5f, 0x14, 0x5a, 0xbe, 0xd1, 0x8e,
  0xc5, 0x10, 0x5f, 0x5e, 0xef, 0xae, 0xa9, 0xbd, 0x1a, 0x18, 0x99, 0x3a, 0x14
]);
pub const SPEC_acb7ae298d56: BindingSpec = BindingSpec::new(
  ID_acb7ae298d56,
  BindingKind::Virtual,
  ABI_acb7ae298d56,
  super::layouts_009::Layout_6bef37dda572
);
impl Binding for Binding_acb7ae298d56 {
  const SPEC: BindingSpec = SPEC_acb7ae298d56;
}

pub struct Binding_719693e22e1c;
pub const ID_719693e22e1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "ResidentResourceManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.ResidentResourceManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.ResidentResourceManager*"
);
pub const ABI_719693e22e1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x36, 0xe7, 0xf0, 0x70, 0x0a, 0x24, 0xba, 0xcc, 0x33, 0xc9, 0xe5, 0xcd, 0x2f, 0xf9, 0x2d, 0x50, 0xa7, 0x34,
  0xcb, 0xc4, 0x2a, 0x83, 0x83, 0x24, 0x08, 0x6c, 0x0f, 0xaa, 0xd7, 0x10, 0x0c
]);
pub const SPEC_719693e22e1c: BindingSpec = BindingSpec::new(
  ID_719693e22e1c,
  BindingKind::Static,
  ABI_719693e22e1c,
  super::layouts_009::Layout_e2c14e4e94b4
);
impl Binding for Binding_719693e22e1c {
  const SPEC: BindingSpec = SPEC_719693e22e1c;
}

pub struct Binding_6a77b77e7c34;
pub const ID_6a77b77e7c34: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Terrain",
  "CreateTerrainPlates",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Terrain.CreateTerrainPlates~System.Boolean"
);
pub const ABI_6a77b77e7c34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0x11, 0x8c, 0xfe, 0x20, 0xba, 0x91, 0xea, 0x0f, 0x11, 0x4d, 0xbf, 0x14, 0x7c, 0xf7, 0xa5, 0x22, 0x85, 0x16,
  0x8c, 0x37, 0x10, 0x9d, 0x44, 0x3f, 0x5e, 0xb6, 0x2e, 0xdc, 0x8f, 0x82, 0xbc
]);
pub const SPEC_6a77b77e7c34: BindingSpec = BindingSpec::new(
  ID_6a77b77e7c34,
  BindingKind::Direct,
  ABI_6a77b77e7c34,
  super::layouts_009::Layout_7f486a773503
);
impl Binding for Binding_6a77b77e7c34 {
  const SPEC: BindingSpec = SPEC_6a77b77e7c34;
}

pub struct Binding_bbf5dde814c5;
pub const ID_bbf5dde814c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Terrain",
  "CreateVerticalFogPlates",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Terrain.CreateVerticalFogPlates~System.Boolean"
);
pub const ABI_bbf5dde814c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0xea, 0x74, 0x3e, 0x1b, 0x8a, 0x94, 0x25, 0xa2, 0x0b, 0xc7, 0x86, 0x24, 0xb1, 0x46, 0x21, 0x94, 0xa3, 0xa3,
  0x40, 0xd2, 0x79, 0x81, 0xe4, 0xb7, 0xdf, 0x21, 0x31, 0x8c, 0x54, 0x16, 0x38
]);
pub const SPEC_bbf5dde814c5: BindingSpec = BindingSpec::new(
  ID_bbf5dde814c5,
  BindingKind::Direct,
  ABI_bbf5dde814c5,
  super::layouts_009::Layout_7f486a773503
);
impl Binding for Binding_bbf5dde814c5 {
  const SPEC: BindingSpec = SPEC_bbf5dde814c5;
}

pub struct Binding_e8d86c2922a7;
pub const ID_e8d86c2922a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Terrain",
  "CreateWaterPlates",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Terrain.CreateWaterPlates~System.Boolean"
);
pub const ABI_e8d86c2922a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0x19, 0x9c, 0x50, 0x2f, 0x5d, 0xa2, 0x94, 0x01, 0x40, 0xab, 0x8f, 0x6c, 0x2a, 0x05, 0x53, 0x65, 0xd9, 0x3b,
  0x25, 0x54, 0x5b, 0x8e, 0xbf, 0x2e, 0xc6, 0x17, 0x5e, 0xe8, 0x7f, 0xb7, 0xc3
]);
pub const SPEC_e8d86c2922a7: BindingSpec = BindingSpec::new(
  ID_e8d86c2922a7,
  BindingKind::Direct,
  ABI_e8d86c2922a7,
  super::layouts_009::Layout_7f486a773503
);
impl Binding for Binding_e8d86c2922a7 {
  const SPEC: BindingSpec = SPEC_e8d86c2922a7;
}

pub struct Binding_5e59c4c0d018;
pub const ID_5e59c4c0d018: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Terrain",
  "LoadGrass",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Terrain.LoadGrass"
);
pub const ABI_5e59c4c0d018: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xe2, 0x2c, 0x0a, 0x44, 0xf2, 0xbc, 0xcc, 0x96, 0x7b, 0x78, 0x3d, 0xab, 0x09, 0xc9, 0x9d, 0x5c, 0xc0, 0x5a,
  0x92, 0x17, 0xd8, 0xe2, 0xad, 0x67, 0x33, 0x0b, 0x23, 0x7e, 0x53, 0x20, 0xd5
]);
pub const SPEC_5e59c4c0d018: BindingSpec = BindingSpec::new(
  ID_5e59c4c0d018,
  BindingKind::Direct,
  ABI_5e59c4c0d018,
  super::layouts_009::Layout_7f486a773503
);
impl Binding for Binding_5e59c4c0d018 {
  const SPEC: BindingSpec = SPEC_5e59c4c0d018;
}

pub struct Binding_16faf2bce8de;
pub const ID_16faf2bce8de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Terrain",
  "LoadTileModels",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Terrain.LoadTileModels"
);
pub const ABI_16faf2bce8de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x9e, 0x68, 0x0a, 0xef, 0x46, 0x42, 0x85, 0xb5, 0x5f, 0x7a, 0x71, 0xbc, 0x4f, 0xc8, 0xd7, 0xbc, 0xf1, 0x91,
  0x86, 0x0a, 0x48, 0x7e, 0x18, 0x3d, 0xf5, 0x1a, 0x52, 0xa0, 0x4a, 0xfa, 0x12
]);
pub const SPEC_16faf2bce8de: BindingSpec = BindingSpec::new(
  ID_16faf2bce8de,
  BindingKind::Direct,
  ABI_16faf2bce8de,
  super::layouts_009::Layout_7f486a773503
);
impl Binding for Binding_16faf2bce8de {
  const SPEC: BindingSpec = SPEC_16faf2bce8de;
}

pub struct Binding_e0444e6fe597;
pub const ID_e0444e6fe597: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "VfxObject",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.VfxObject.Update(System.Single,System.Int32)"
);
pub const ABI_e0444e6fe597: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xd4, 0xca, 0x91, 0xfb, 0xf4, 0xa5, 0xcb, 0xe7, 0x68, 0xad, 0x66, 0xbd, 0x46, 0x05, 0x58, 0x3e, 0x20, 0xc0,
  0x67, 0x9c, 0x3d, 0xbc, 0xa5, 0x45, 0x2d, 0x73, 0x31, 0x6d, 0x16, 0xb1, 0x54
]);
pub const SPEC_e0444e6fe597: BindingSpec = BindingSpec::new(
  ID_e0444e6fe597,
  BindingKind::Direct,
  ABI_e0444e6fe597,
  super::layouts_009::Layout_94352ab39687
);
impl Binding for Binding_e0444e6fe597 {
  const SPEC: BindingSpec = SPEC_e0444e6fe597;
}

pub struct Binding_dfe12f8517eb;
pub const ID_dfe12f8517eb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Weapon",
  "Create",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Weapon.Create(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.WeaponCreateInfo*)~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Weapon*"
);
pub const ABI_dfe12f8517eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x8a, 0x91, 0x95, 0xc4, 0x23, 0xf0, 0xc8, 0xe9, 0x8a, 0x7f, 0x22, 0x40, 0x55, 0x8f, 0x24, 0x88, 0xb8, 0x1b,
  0xf7, 0xa3, 0x99, 0x50, 0x0e, 0x50, 0x71, 0x87, 0xc1, 0xd7, 0xdb, 0xdc, 0x24
]);
pub const SPEC_dfe12f8517eb: BindingSpec = BindingSpec::new(
  ID_dfe12f8517eb,
  BindingKind::Direct,
  ABI_dfe12f8517eb,
  super::layouts_009::Layout_7f89d291de2c
);
impl Binding for Binding_dfe12f8517eb {
  const SPEC: BindingSpec = SPEC_dfe12f8517eb;
}

pub struct Binding_458a747cec18;
pub const ID_458a747cec18: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Weapon",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Weapon.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Weapon*"
);
pub const ABI_458a747cec18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x50, 0x2f, 0xeb, 0x33, 0xb6, 0x25, 0xbf, 0x88, 0x65, 0x3b, 0x25, 0x84, 0x79, 0x5e, 0x24, 0xf9, 0x3f, 0x09,
  0x50, 0x89, 0x7c, 0xd1, 0x76, 0xed, 0x20, 0xf4, 0x4b, 0xaf, 0x12, 0x08, 0x26
]);
pub const SPEC_458a747cec18: BindingSpec = BindingSpec::new(
  ID_458a747cec18,
  BindingKind::Direct,
  ABI_458a747cec18,
  super::layouts_009::Layout_7f89d291de2c
);
impl Binding for Binding_458a747cec18 {
  const SPEC: BindingSpec = SPEC_458a747cec18;
}

pub struct Binding_a855f6568f3a;
pub const ID_a855f6568f3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Weapon",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Weapon.Initialize(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.WeaponCreateInfo*)~System.Boolean"
);
pub const ABI_a855f6568f3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xc8, 0xa9, 0x33, 0xa4, 0x07, 0x1a, 0x33, 0xbc, 0x69, 0x36, 0xeb, 0xbd, 0x32, 0xbf, 0xbe, 0xab, 0x5d, 0xf5,
  0xf8, 0xbd, 0xf4, 0xed, 0x13, 0xbd, 0x45, 0x9f, 0x19, 0x8a, 0xea, 0x7a, 0x95
]);
pub const SPEC_a855f6568f3a: BindingSpec = BindingSpec::new(
  ID_a855f6568f3a,
  BindingKind::Direct,
  ABI_a855f6568f3a,
  super::layouts_009::Layout_7f89d291de2c
);
impl Binding for Binding_a855f6568f3a {
  const SPEC: BindingSpec = SPEC_a855f6568f3a;
}

pub struct Binding_fd980b339253;
pub const ID_fd980b339253: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "World",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.World.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.World*"
);
pub const ABI_fd980b339253: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x40, 0xb4, 0x80, 0x48, 0x88, 0x03, 0xba, 0xe7, 0x67, 0x7b, 0xa5, 0xec, 0xf3, 0x3e, 0x97, 0x95, 0x47, 0x0d,
  0x0d, 0x8a, 0x4e, 0xf4, 0xd8, 0x3b, 0x4d, 0x2c, 0x5e, 0x10, 0xf8, 0xdb, 0x22
]);
pub const SPEC_fd980b339253: BindingSpec = BindingSpec::new(
  ID_fd980b339253,
  BindingKind::Static,
  ABI_fd980b339253,
  super::layouts_009::Layout_9ed3e00d5748
);
impl Binding for Binding_fd980b339253 {
  const SPEC: BindingSpec = SPEC_fd980b339253;
}

pub struct Binding_8022b0e6251a;
pub const ID_8022b0e6251a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "Singleton",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Singleton.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Singleton*"
);
pub const ABI_8022b0e6251a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x31, 0x6c, 0xce, 0x7b, 0x22, 0x20, 0x50, 0x24, 0x0b, 0xb4, 0x31, 0xa1, 0x1b, 0x28, 0xe0, 0x22, 0x5e, 0xd0,
  0xe6, 0x5d, 0x79, 0xe0, 0x83, 0x32, 0x98, 0xd0, 0x28, 0x3c, 0xd6, 0x07, 0xf0
]);
pub const SPEC_8022b0e6251a: BindingSpec = BindingSpec::new(
  ID_8022b0e6251a,
  BindingKind::Virtual,
  ABI_8022b0e6251a,
  super::layouts_009::Layout_20282fd77499
);
impl Binding for Binding_8022b0e6251a {
  const SPEC: BindingSpec = SPEC_8022b0e6251a;
}

pub struct Binding_a2bd5c679365;
pub const ID_a2bd5c679365: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "FileSceneTimelineDescription",
  "GetC010Data",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileSceneTimelineDescription.GetC010Data~System.Byte*"
);
pub const ABI_a2bd5c679365: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x8f, 0x0a, 0xff, 0x2d, 0x6d, 0x16, 0x36, 0x3e, 0x8c, 0xec, 0x5c, 0x4d, 0x1d, 0xb9, 0x46, 0x49, 0x8e, 0x8f,
  0x44, 0xbc, 0x9b, 0x3e, 0x28, 0x12, 0x35, 0xdf, 0x01, 0xcc, 0xf9, 0x0e, 0x69
]);
pub const SPEC_a2bd5c679365: BindingSpec = BindingSpec::new(
  ID_a2bd5c679365,
  BindingKind::Direct,
  ABI_a2bd5c679365,
  super::layouts_009::Layout_2ce316840916
);
impl Binding for Binding_a2bd5c679365 {
  const SPEC: BindingSpec = SPEC_a2bd5c679365;
}

pub struct Binding_f7e58b746a76;
pub const ID_f7e58b746a76: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGActionController",
  "SetRotation",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGActionController.SetRotation(FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*,System.Numerics.Quaternion*)"
);
pub const ABI_f7e58b746a76: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x40, 0xeb, 0xab, 0xb7, 0x79, 0x96, 0x06, 0xb5, 0x1d, 0xc7, 0x66, 0xbb, 0x3c, 0xc8, 0xfc, 0xad, 0x6a, 0x25,
  0x16, 0x22, 0x54, 0x00, 0xa8, 0xb6, 0x0b, 0xa4, 0x71, 0xa3, 0xf2, 0x41, 0x6c
]);
pub const SPEC_f7e58b746a76: BindingSpec = BindingSpec::new(
  ID_f7e58b746a76,
  BindingKind::Direct,
  ABI_f7e58b746a76,
  super::layouts_009::Layout_4421c41cc8b4
);
impl Binding for Binding_f7e58b746a76 {
  const SPEC: BindingSpec = SPEC_f7e58b746a76;
}

pub struct Binding_772886b0d9fe;
pub const ID_772886b0d9fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGActionController",
  "SetScale",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGActionController.SetScale(FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*,System.Numerics.Vector3*)"
);
pub const ABI_772886b0d9fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0x86, 0xe0, 0x95, 0xba, 0x70, 0xe5, 0x28, 0x2b, 0x71, 0x70, 0x6f, 0xa0, 0xdf, 0x79, 0xd8, 0x41, 0x1c, 0xb9,
  0x2e, 0xbc, 0x94, 0xe6, 0x32, 0xee, 0x18, 0x3a, 0x9c, 0x31, 0x74, 0x03, 0x79
]);
pub const SPEC_772886b0d9fe: BindingSpec = BindingSpec::new(
  ID_772886b0d9fe,
  BindingKind::Direct,
  ABI_772886b0d9fe,
  super::layouts_009::Layout_4421c41cc8b4
);
impl Binding for Binding_772886b0d9fe {
  const SPEC: BindingSpec = SPEC_772886b0d9fe;
}

pub struct Binding_f48b34c5c845;
pub const ID_f48b34c5c845: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGActionController",
  "SetTransform",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGActionController.SetTransform(FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*,FFXIVClientStructs.FFXIV.Client.LayoutEngine.Transform*)"
);
pub const ABI_f48b34c5c845: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x26, 0xb1, 0x09, 0xc9, 0x82, 0x38, 0x2c, 0x8b, 0x3f, 0xfa, 0xa7, 0x67, 0x68, 0x71, 0x87, 0x8a, 0x2d, 0xaa,
  0x87, 0x1a, 0xc2, 0x05, 0x83, 0x6b, 0x60, 0x17, 0x4e, 0x7c, 0x18, 0xe6, 0xf3
]);
pub const SPEC_f48b34c5c845: BindingSpec = BindingSpec::new(
  ID_f48b34c5c845,
  BindingKind::Direct,
  ABI_f48b34c5c845,
  super::layouts_009::Layout_4421c41cc8b4
);
impl Binding for Binding_f48b34c5c845 {
  const SPEC: BindingSpec = SPEC_f48b34c5c845;
}

pub struct Binding_312d4380f474;
pub const ID_312d4380f474: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGActionController",
  "SetTranslation",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGActionController.SetTranslation(FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*,System.Numerics.Vector3*)"
);
pub const ABI_312d4380f474: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0xb4, 0xcf, 0x5d, 0x08, 0x11, 0x83, 0xff, 0x41, 0x40, 0x73, 0x4b, 0xac, 0x9e, 0x2e, 0x17, 0x97, 0xf4, 0x2e,
  0x1b, 0x3c, 0x1b, 0x92, 0xc1, 0x4d, 0x68, 0xca, 0x2f, 0x3f, 0xaf, 0x77, 0x90
]);
pub const SPEC_312d4380f474: BindingSpec = BindingSpec::new(
  ID_312d4380f474,
  BindingKind::Direct,
  ABI_312d4380f474,
  super::layouts_009::Layout_4421c41cc8b4
);
impl Binding for Binding_312d4380f474 {
  const SPEC: BindingSpec = SPEC_312d4380f474;
}

pub struct Binding_b31d4d4341f0;
pub const ID_b31d4d4341f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGActionController",
  "Tick",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGActionController.Tick(System.Single)"
);
pub const ABI_b31d4d4341f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x46, 0xce, 0xf4, 0x6a, 0x6b, 0x89, 0xf8, 0x77, 0xa8, 0x8a, 0xca, 0x28, 0xbf, 0x57, 0x32, 0x61, 0xdc, 0x09,
  0x32, 0xc8, 0x73, 0x7e, 0x08, 0x2a, 0xab, 0xf7, 0x95, 0xe4, 0xd2, 0x02, 0x5b
]);
pub const SPEC_b31d4d4341f0: BindingSpec = BindingSpec::new(
  ID_b31d4d4341f0,
  BindingKind::Virtual,
  ABI_b31d4d4341f0,
  super::layouts_009::Layout_4421c41cc8b4
);
impl Binding for Binding_b31d4d4341f0 {
  const SPEC: BindingSpec = SPEC_b31d4d4341f0;
}

pub struct Binding_330471056502;
pub const ID_330471056502: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SGTransformActionController",
  "LoadFromFile",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SGTransformActionController.LoadFromFile(System.Byte*)"
);
pub const ABI_330471056502: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0x84, 0x07, 0x59, 0x85, 0x23, 0xda, 0xca, 0x47, 0x10, 0xa6, 0x50, 0x40, 0x13, 0xb3, 0x37, 0x85, 0xfc, 0x23,
  0xaa, 0xc1, 0x0d, 0x1d, 0x63, 0x3d, 0x2e, 0x64, 0xb4, 0x62, 0xc6, 0x36, 0x74
]);
pub const SPEC_330471056502: BindingSpec = BindingSpec::new(
  ID_330471056502,
  BindingKind::Direct,
  ABI_330471056502,
  super::layouts_009::Layout_f95763359e5a
);
impl Binding for Binding_330471056502 {
  const SPEC: BindingSpec = SPEC_330471056502;
}

pub struct Binding_ce2d6c95a145;
pub const ID_ce2d6c95a145: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "GetObjectStainColorByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.GetObjectStainColorByIndex(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.ByteColor*"
);
pub const ABI_ce2d6c95a145: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x35, 0x8c, 0xa1, 0xa0, 0xc0, 0x5c, 0x23, 0x46, 0x5e, 0x96, 0x05, 0x38, 0xf7, 0x91, 0x25, 0x17, 0x20, 0x09,
  0x7f, 0x13, 0xa8, 0x0b, 0x74, 0xb6, 0x30, 0x3f, 0xc6, 0x19, 0x76, 0x38, 0xf2
]);
pub const SPEC_ce2d6c95a145: BindingSpec = BindingSpec::new(
  ID_ce2d6c95a145,
  BindingKind::Direct,
  ABI_ce2d6c95a145,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_ce2d6c95a145 {
  const SPEC: BindingSpec = SPEC_ce2d6c95a145;
}

pub struct Binding_f51cd6563717;
pub const ID_f51cd6563717: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "InitAnimationHandlers",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.InitAnimationHandlers(System.Void*)~System.Boolean"
);
pub const ABI_f51cd6563717: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x44, 0xf2, 0xa2, 0x93, 0x54, 0xfd, 0x1a, 0x39, 0x82, 0x70, 0x81, 0x8b, 0xe4, 0xc2, 0x50, 0x94, 0x5f, 0xe7,
  0xa6, 0xcc, 0x6c, 0xd4, 0x00, 0x18, 0xae, 0xdd, 0xdf, 0x91, 0xd5, 0x42, 0xf9
]);
pub const SPEC_f51cd6563717: BindingSpec = BindingSpec::new(
  ID_f51cd6563717,
  BindingKind::Direct,
  ABI_f51cd6563717,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_f51cd6563717 {
  const SPEC: BindingSpec = SPEC_f51cd6563717;
}

pub struct Binding_ade5b90218d6;
pub const ID_ade5b90218d6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "InitTimelines",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.InitTimelines(System.Void*)"
);
pub const ABI_ade5b90218d6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0x25, 0xc5, 0x55, 0x24, 0x02, 0xd7, 0x1d, 0x80, 0xd0, 0xc3, 0x79, 0xe7, 0xe7, 0xce, 0x73, 0xa6, 0x22, 0x3a,
  0xa7, 0xd3, 0xe4, 0x72, 0x53, 0xae, 0xbf, 0xa9, 0x8b, 0xbc, 0xbf, 0x55, 0x2b
]);
pub const SPEC_ade5b90218d6: BindingSpec = BindingSpec::new(
  ID_ade5b90218d6,
  BindingKind::Direct,
  ABI_ade5b90218d6,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_ade5b90218d6 {
  const SPEC: BindingSpec = SPEC_ade5b90218d6;
}

pub struct Binding_3b5c4725bc31;
pub const ID_3b5c4725bc31: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "IsTimelineIndexValid",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.IsTimelineIndexValid(System.UInt32)~System.Boolean"
);
pub const ABI_3b5c4725bc31: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x41, 0xdf, 0x96, 0x86, 0xc8, 0x2d, 0x61, 0xf4, 0x2f, 0x69, 0x99, 0x64, 0xa8, 0xdb, 0x71, 0x7f, 0xa2, 0xca,
  0xd0, 0x63, 0x10, 0x90, 0xb3, 0x88, 0x28, 0xa3, 0x15, 0x2c, 0x0a, 0x46, 0xc3
]);
pub const SPEC_3b5c4725bc31: BindingSpec = BindingSpec::new(
  ID_3b5c4725bc31,
  BindingKind::Direct,
  ABI_3b5c4725bc31,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_3b5c4725bc31 {
  const SPEC: BindingSpec = SPEC_3b5c4725bc31;
}

pub struct Binding_4f193928b946;
pub const ID_4f193928b946: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "IsTimelinePlaying",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.IsTimelinePlaying(System.UInt32)~System.Boolean"
);
pub const ABI_4f193928b946: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x9f, 0x6e, 0x70, 0xe2, 0x96, 0xb2, 0x61, 0x97, 0xde, 0xb5, 0x2d, 0xd4, 0xd5, 0x65, 0xea, 0x9f, 0x29, 0x38,
  0x80, 0x88, 0x0d, 0xf9, 0x69, 0xb5, 0x0c, 0xe2, 0x3a, 0x02, 0x5d, 0xa0, 0x0c
]);
pub const SPEC_4f193928b946: BindingSpec = BindingSpec::new(
  ID_4f193928b946,
  BindingKind::Direct,
  ABI_4f193928b946,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_4f193928b946 {
  const SPEC: BindingSpec = SPEC_4f193928b946;
}

pub struct Binding_205121d71cde;
pub const ID_205121d71cde: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "PlayTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.PlayTimeline(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_205121d71cde: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xfb, 0xa5, 0x4e, 0xb7, 0x4e, 0x10, 0xce, 0x70, 0x23, 0xaf, 0xe3, 0xf5, 0xd8, 0x62, 0xec, 0x83, 0x02, 0x53,
  0xe5, 0x3e, 0xda, 0xec, 0x7d, 0xd5, 0xc9, 0xe5, 0x55, 0x4f, 0x06, 0x4e, 0xc1
]);
pub const SPEC_205121d71cde: BindingSpec = BindingSpec::new(
  ID_205121d71cde,
  BindingKind::Direct,
  ABI_205121d71cde,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_205121d71cde {
  const SPEC: BindingSpec = SPEC_205121d71cde;
}

pub struct Binding_07a8f9fa658a;
pub const ID_07a8f9fa658a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group",
  "SharedGroupLayoutInstance",
  "ReapplyStain",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance.ReapplyStain"
);
pub const ABI_07a8f9fa658a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x2a, 0x36, 0x59, 0x72, 0x7d, 0x18, 0xf7, 0xad, 0x9f, 0x1a, 0xf0, 0xe2, 0x27, 0x82, 0x9d, 0xec, 0x50, 0xd4,
  0x09, 0x2c, 0x0a, 0xa9, 0xc8, 0xde, 0x7f, 0x4b, 0x0a, 0x56, 0xf0, 0x16, 0xbd
]);
pub const SPEC_07a8f9fa658a: BindingSpec = BindingSpec::new(
  ID_07a8f9fa658a,
  BindingKind::Direct,
  ABI_07a8f9fa658a,
  super::layouts_009::Layout_9baf4bf6dac6
);
impl Binding for Binding_07a8f9fa658a {
  const SPEC: BindingSpec = SPEC_07a8f9fa658a;
}
