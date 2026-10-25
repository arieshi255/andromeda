#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_71940a1a72e0;
pub const ID_71940a1a72e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "ReleaseSystemFilter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.ReleaseSystemFilter"
);
pub const ABI_71940a1a72e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xbf, 0xbc, 0xef, 0xf3, 0xaf, 0xb1, 0xe6, 0xec, 0x6b, 0x45, 0x77, 0xe5, 0xa0, 0xb0, 0x51, 0x9d, 0xbf, 0x81,
  0x15, 0x93, 0x48, 0x39, 0x15, 0xa1, 0xe6, 0x03, 0x7d, 0x7b, 0x25, 0xb5, 0xb6
]);
pub const SPEC_71940a1a72e0: BindingSpec = BindingSpec::new(
  ID_71940a1a72e0,
  BindingKind::Direct,
  ABI_71940a1a72e0,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_71940a1a72e0 {
  const SPEC: BindingSpec = SPEC_71940a1a72e0;
}

pub struct Binding_cc9ee2ce164a;
pub const ID_cc9ee2ce164a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FilterStruct",
  "SetAdditionalFilterAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkStage.FilterStruct.SetAdditionalFilterAddon(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_cc9ee2ce164a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x4b, 0xe0, 0xc5, 0x06, 0x8d, 0xd5, 0xed, 0x10, 0x1b, 0xba, 0xd9, 0x13, 0xde, 0xe7, 0x63, 0x79, 0xe9, 0x06,
  0x06, 0x3e, 0xd9, 0x94, 0x8a, 0xd5, 0x18, 0x19, 0x25, 0xfd, 0x83, 0x63, 0xcd
]);
pub const SPEC_cc9ee2ce164a: BindingSpec = BindingSpec::new(
  ID_cc9ee2ce164a,
  BindingKind::Direct,
  ABI_cc9ee2ce164a,
  super::layouts_023::Layout_f31bce410381
);
impl Binding for Binding_cc9ee2ce164a {
  const SPEC: BindingSpec = SPEC_cc9ee2ce164a;
}

pub struct Binding_6388cf9e2269;
pub const ID_6388cf9e2269: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextInputEventInterface",
  "GetOwnerNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.AtkTextInputEventInterface.GetOwnerNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_6388cf9e2269: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x0c, 0x9e, 0x1a, 0x36, 0x8b, 0xac, 0xa1, 0xbb, 0x80, 0x96, 0x10, 0xf3, 0x7e, 0xda, 0x13, 0xd9, 0xd1, 0x29,
  0x62, 0x40, 0x4f, 0x71, 0xab, 0x21, 0xb5, 0xdb, 0xdc, 0x84, 0xb5, 0xa6, 0x76
]);
pub const SPEC_6388cf9e2269: BindingSpec = BindingSpec::new(
  ID_6388cf9e2269,
  BindingKind::Virtual,
  ABI_6388cf9e2269,
  super::layouts_023::Layout_5110d888436f
);
impl Binding for Binding_6388cf9e2269 {
  const SPEC: BindingSpec = SPEC_6388cf9e2269;
}

pub struct Binding_d91dd79023cb;
pub const ID_d91dd79023cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextInputEventInterface",
  "UpdateTextSelection",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.AtkTextInputEventInterface.UpdateTextSelection(FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.TextSelectionInfo*)"
);
pub const ABI_d91dd79023cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x97, 0x7d, 0x69, 0xef, 0x69, 0x6e, 0x0a, 0x9b, 0x08, 0x65, 0xab, 0x77, 0x94, 0x05, 0x86, 0x06, 0xba, 0x58,
  0x30, 0x62, 0x74, 0x45, 0x94, 0x7c, 0x0e, 0x38, 0x80, 0x4a, 0x39, 0x90, 0x16
]);
pub const SPEC_d91dd79023cb: BindingSpec = BindingSpec::new(
  ID_d91dd79023cb,
  BindingKind::Virtual,
  ABI_d91dd79023cb,
  super::layouts_023::Layout_5110d888436f
);
impl Binding for Binding_d91dd79023cb {
  const SPEC: BindingSpec = SPEC_d91dd79023cb;
}

pub struct Binding_590d6fe237fd;
pub const ID_590d6fe237fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextInput",
  "OpenCompletion",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextInput.OpenCompletion"
);
pub const ABI_590d6fe237fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x6b, 0x84, 0x6c, 0xc5, 0x62, 0x6f, 0xdf, 0xd2, 0xfb, 0xd4, 0x8a, 0x6e, 0xab, 0x43, 0xc8, 0x51, 0x87, 0x2c,
  0x04, 0x12, 0x99, 0x70, 0xf8, 0xa3, 0x35, 0x89, 0x63, 0x10, 0x4b, 0xf8, 0x06
]);
pub const SPEC_590d6fe237fd: BindingSpec = BindingSpec::new(
  ID_590d6fe237fd,
  BindingKind::Direct,
  ABI_590d6fe237fd,
  super::layouts_023::Layout_2c8aa0608767
);
impl Binding for Binding_590d6fe237fd {
  const SPEC: BindingSpec = SPEC_590d6fe237fd;
}

pub struct Binding_6a490f066510;
pub const ID_6a490f066510: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "ApplyTextFlow",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.ApplyTextFlow"
);
pub const ABI_6a490f066510: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0x5e, 0xe8, 0xd8, 0x63, 0xb4, 0x3a, 0x62, 0x05, 0x9b, 0x50, 0xb7, 0x30, 0x58, 0xbf, 0xd9, 0x38, 0x8f, 0x62,
  0xa6, 0x3d, 0x4d, 0x56, 0xfc, 0x96, 0x35, 0xe9, 0x87, 0x38, 0x14, 0xd2, 0x99
]);
pub const SPEC_6a490f066510: BindingSpec = BindingSpec::new(
  ID_6a490f066510,
  BindingKind::Direct,
  ABI_6a490f066510,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_6a490f066510 {
  const SPEC: BindingSpec = SPEC_6a490f066510;
}

pub struct Binding_4de00620c05c;
pub const ID_4de00620c05c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "BuildFontCache",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.BuildFontCache"
);
pub const ABI_4de00620c05c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x43, 0x38, 0x87, 0x6e, 0x04, 0xcd, 0xda, 0x00, 0xa0, 0x24, 0x85, 0x81, 0x8e, 0x08, 0xc5, 0x2f, 0x5b, 0x1f,
  0xb1, 0x47, 0xc5, 0x0b, 0xed, 0x3c, 0x7f, 0xba, 0xad, 0x70, 0x4c, 0x16, 0xbf
]);
pub const SPEC_4de00620c05c: BindingSpec = BindingSpec::new(
  ID_4de00620c05c,
  BindingKind::Direct,
  ABI_4de00620c05c,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_4de00620c05c {
  const SPEC: BindingSpec = SPEC_4de00620c05c;
}

pub struct Binding_7f3c44ef1361;
pub const ID_7f3c44ef1361: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "FreeFontCache",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.FreeFontCache"
);
pub const ABI_7f3c44ef1361: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0x46, 0x96, 0x4b, 0xa9, 0x7e, 0x09, 0x38, 0xd6, 0xef, 0xc0, 0xf3, 0x1d, 0x53, 0xa2, 0xd1, 0xaa, 0xf4, 0x89,
  0xaa, 0xd7, 0x0d, 0x81, 0xb8, 0x24, 0xd8, 0xfd, 0xdb, 0x5d, 0x54, 0x9b, 0x97
]);
pub const SPEC_7f3c44ef1361: BindingSpec = BindingSpec::new(
  ID_7f3c44ef1361,
  BindingKind::Direct,
  ABI_7f3c44ef1361,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_7f3c44ef1361 {
  const SPEC: BindingSpec = SPEC_7f3c44ef1361;
}

pub struct Binding_c3f8ae6ce953;
pub const ID_c3f8ae6ce953: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "GetTextDrawSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.GetTextDrawSize(System.UInt16*,System.UInt16*,System.Byte*,System.Int32,System.Int32,System.Boolean)"
);
pub const ABI_c3f8ae6ce953: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x87, 0x4c, 0x63, 0x39, 0xc3, 0x50, 0xae, 0x8c, 0x8a, 0x1e, 0x8f, 0xbe, 0x35, 0xc3, 0x5d, 0xb2, 0xed, 0xbf,
  0xe9, 0xa5, 0x56, 0xfe, 0x9e, 0xa9, 0x27, 0xd5, 0xb8, 0x29, 0x2d, 0x60, 0x47
]);
pub const SPEC_c3f8ae6ce953: BindingSpec = BindingSpec::new(
  ID_c3f8ae6ce953,
  BindingKind::Direct,
  ABI_c3f8ae6ce953,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_c3f8ae6ce953 {
  const SPEC: BindingSpec = SPEC_c3f8ae6ce953;
}

pub struct Binding_5060dfc8ec7c;
pub const ID_5060dfc8ec7c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "ResizeNodeForCurrentText",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.ResizeNodeForCurrentText"
);
pub const ABI_5060dfc8ec7c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x41, 0x94, 0xd2, 0x2c, 0x28, 0x70, 0x4b, 0xce, 0xd8, 0xec, 0x4b, 0xad, 0x34, 0xe4, 0x0c, 0xed, 0xb6, 0x4b, 0xcb,
  0xda, 0x30, 0x42, 0xff, 0x84, 0xa8, 0xbe, 0xef, 0x8f, 0x00, 0x9d, 0x02, 0x92
]);
pub const SPEC_5060dfc8ec7c: BindingSpec = BindingSpec::new(
  ID_5060dfc8ec7c,
  BindingKind::Direct,
  ABI_5060dfc8ec7c,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_5060dfc8ec7c {
  const SPEC: BindingSpec = SPEC_5060dfc8ec7c;
}

pub struct Binding_acf449b68d9b;
pub const ID_acf449b68d9b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextNode",
  "SetNumber",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode.SetNumber(System.Int32,System.Boolean,System.Boolean,System.Byte,System.Boolean)"
);
pub const ABI_acf449b68d9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x7e, 0xa2, 0xb4, 0x5d, 0xc3, 0x04, 0xd9, 0x74, 0xce, 0x25, 0x99, 0xc3, 0xe8, 0x40, 0x05, 0xb0, 0x59, 0x81,
  0x3a, 0x4c, 0x71, 0x6e, 0xa5, 0x7a, 0xd1, 0x4a, 0x0d, 0x29, 0x7a, 0xc6, 0x45
]);
pub const SPEC_acf449b68d9b: BindingSpec = BindingSpec::new(
  ID_acf449b68d9b,
  BindingKind::Direct,
  ABI_acf449b68d9b,
  super::layouts_023::Layout_05f08db5d698
);
impl Binding for Binding_acf449b68d9b {
  const SPEC: BindingSpec = SPEC_acf449b68d9b;
}

pub struct Binding_d0459813e0b3;
pub const ID_d0459813e0b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture*"
);
pub const ABI_d0459813e0b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xa2, 0x7d, 0xb5, 0x31, 0x21, 0x13, 0xc6, 0x6a, 0x4f, 0x1f, 0xcc, 0xbc, 0x24, 0xe2, 0x6c, 0x2e, 0x67, 0x54,
  0xac, 0x1d, 0xac, 0xfb, 0x28, 0x8a, 0xee, 0x7f, 0xd5, 0xe7, 0xae, 0xd9, 0x33
]);
pub const SPEC_d0459813e0b3: BindingSpec = BindingSpec::new(
  ID_d0459813e0b3,
  BindingKind::Direct,
  ABI_d0459813e0b3,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_d0459813e0b3 {
  const SPEC: BindingSpec = SPEC_d0459813e0b3;
}

pub struct Binding_90b141372b02;
pub const ID_90b141372b02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "Destroy",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.Destroy(System.Boolean)"
);
pub const ABI_90b141372b02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x20, 0x48, 0x4d, 0x84, 0xd4, 0x5b, 0xd0, 0x71, 0x8f, 0x94, 0x28, 0x30, 0xc4, 0x04, 0x4a, 0x36, 0x0b, 0x89,
  0x7b, 0x2e, 0x7b, 0x48, 0x3b, 0x85, 0x95, 0xba, 0x87, 0x26, 0xca, 0xaa, 0xfd
]);
pub const SPEC_90b141372b02: BindingSpec = BindingSpec::new(
  ID_90b141372b02,
  BindingKind::Virtual,
  ABI_90b141372b02,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_90b141372b02 {
  const SPEC: BindingSpec = SPEC_90b141372b02;
}

pub struct Binding_ca338d5f7dd6;
pub const ID_ca338d5f7dd6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "GetKernelTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.GetKernelTexture~FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*"
);
pub const ABI_ca338d5f7dd6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xba, 0x51, 0x5d, 0x49, 0x2c, 0x22, 0xa2, 0x24, 0x92, 0xcd, 0x82, 0x84, 0xc0, 0x89, 0xfa, 0x1d, 0xae, 0x4d,
  0x86, 0x41, 0x00, 0xdd, 0x85, 0x57, 0x7b, 0x0b, 0x29, 0xcb, 0xfa, 0x59, 0x10
]);
pub const SPEC_ca338d5f7dd6: BindingSpec = BindingSpec::new(
  ID_ca338d5f7dd6,
  BindingKind::Direct,
  ABI_ca338d5f7dd6,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_ca338d5f7dd6 {
  const SPEC: BindingSpec = SPEC_ca338d5f7dd6;
}

pub struct Binding_8901b4aec9a1;
pub const ID_8901b4aec9a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "GetLoadState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.GetLoadState~System.Int32"
);
pub const ABI_8901b4aec9a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0xc4, 0xdc, 0xe1, 0x6f, 0xd6, 0x5a, 0x32, 0x0c, 0x0f, 0x3e, 0x2e, 0x2a, 0xed, 0x72, 0x9f, 0x51, 0x82, 0xec,
  0x39, 0x99, 0xfb, 0x56, 0xbb, 0xb5, 0x60, 0x37, 0xbe, 0x4e, 0x66, 0x7a, 0xea
]);
pub const SPEC_8901b4aec9a1: BindingSpec = BindingSpec::new(
  ID_8901b4aec9a1,
  BindingKind::Direct,
  ABI_8901b4aec9a1,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_8901b4aec9a1 {
  const SPEC: BindingSpec = SPEC_8901b4aec9a1;
}

pub struct Binding_b99dc8eeba45;
pub const ID_b99dc8eeba45: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "GetTextureHeight",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.GetTextureHeight~System.UInt32"
);
pub const ABI_b99dc8eeba45: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0x46, 0x43, 0x3e, 0x03, 0x8e, 0xc9, 0xea, 0xce, 0xac, 0xcd, 0xd3, 0xb5, 0xad, 0x75, 0x5b, 0x9a, 0x23, 0xd6,
  0x23, 0xd8, 0xb1, 0x79, 0x34, 0x56, 0xe7, 0x4e, 0xbf, 0x92, 0xe4, 0x42, 0x88
]);
pub const SPEC_b99dc8eeba45: BindingSpec = BindingSpec::new(
  ID_b99dc8eeba45,
  BindingKind::Direct,
  ABI_b99dc8eeba45,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_b99dc8eeba45 {
  const SPEC: BindingSpec = SPEC_b99dc8eeba45;
}

pub struct Binding_0e4d3e71f450;
pub const ID_0e4d3e71f450: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "GetTextureWidth",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.GetTextureWidth~System.UInt32"
);
pub const ABI_0e4d3e71f450: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x13, 0xd6, 0x58, 0x3f, 0xaf, 0x69, 0x08, 0x32, 0x15, 0x0b, 0x92, 0xe3, 0x9f, 0x53, 0xbe, 0x57, 0xb9, 0x57,
  0x9b, 0xd4, 0xd0, 0xe0, 0x37, 0xfb, 0xe5, 0x72, 0x93, 0x7e, 0xd2, 0x83, 0xd4
]);
pub const SPEC_0e4d3e71f450: BindingSpec = BindingSpec::new(
  ID_0e4d3e71f450,
  BindingKind::Direct,
  ABI_0e4d3e71f450,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_0e4d3e71f450 {
  const SPEC: BindingSpec = SPEC_0e4d3e71f450;
}

pub struct Binding_917f39ecae88;
pub const ID_917f39ecae88: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "IsTextureReady",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.IsTextureReady~System.Boolean"
);
pub const ABI_917f39ecae88: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x6a, 0xe9, 0x4f, 0x8b, 0xf0, 0x5e, 0x8f, 0x31, 0x95, 0xbb, 0xae, 0x11, 0x3f, 0x55, 0x83, 0x04, 0x2e, 0x03,
  0x35, 0xbd, 0xc8, 0xa8, 0x7d, 0xce, 0x95, 0x64, 0xe7, 0x73, 0x3e, 0xb8, 0x26
]);
pub const SPEC_917f39ecae88: BindingSpec = BindingSpec::new(
  ID_917f39ecae88,
  BindingKind::Direct,
  ABI_917f39ecae88,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_917f39ecae88 {
  const SPEC: BindingSpec = SPEC_917f39ecae88;
}

pub struct Binding_f581e14f07fc;
pub const ID_f581e14f07fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTexture",
  "ReleaseTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTexture.ReleaseTexture~System.Int32"
);
pub const ABI_f581e14f07fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x80, 0x40, 0x2a, 0x7b, 0x64, 0x44, 0x05, 0x55, 0x6a, 0x2f, 0x0e, 0xb7, 0x38, 0x22, 0x41, 0x6b, 0xf6, 0x6b,
  0x4d, 0xc1, 0x4d, 0x5a, 0xa4, 0xd7, 0x0b, 0x9c, 0x96, 0x52, 0x9e, 0xd9, 0x5c
]);
pub const SPEC_f581e14f07fc: BindingSpec = BindingSpec::new(
  ID_f581e14f07fc,
  BindingKind::Direct,
  ABI_f581e14f07fc,
  super::layouts_023::Layout_50492fb7ec63
);
impl Binding for Binding_f581e14f07fc {
  const SPEC: BindingSpec = SPEC_f581e14f07fc;
}

pub struct Binding_62c32cbb556d;
pub const ID_62c32cbb556d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTextureResourceManager",
  "UnloadTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTextureResourceManager.UnloadTexture(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TextureResourceHandle*)~System.Int32"
);
pub const ABI_62c32cbb556d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x02, 0xae, 0xf9, 0x5e, 0x65, 0x3f, 0xf2, 0x19, 0x30, 0x44, 0xbc, 0xd8, 0x50, 0x3a, 0xe8, 0x1d, 0xe8, 0x4c,
  0xcf, 0x90, 0x08, 0xa8, 0x96, 0xb7, 0x6e, 0xc4, 0x0f, 0x39, 0x04, 0x86, 0x1f
]);
pub const SPEC_62c32cbb556d: BindingSpec = BindingSpec::new(
  ID_62c32cbb556d,
  BindingKind::Direct,
  ABI_62c32cbb556d,
  super::layouts_023::Layout_ec66fe829098
);
impl Binding for Binding_62c32cbb556d {
  const SPEC: BindingSpec = SPEC_62c32cbb556d;
}

pub struct Binding_c8cad3012361;
pub const ID_c8cad3012361: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTimeline",
  "UpdateChildTimelines",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTimeline.UpdateChildTimelines(System.Single)"
);
pub const ABI_c8cad3012361: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x11, 0x26, 0x8d, 0x3b, 0x1d, 0x8b, 0x96, 0xee, 0x0e, 0x35, 0x19, 0x7b, 0x7e, 0xc9, 0x93, 0x81, 0x82, 0x7d,
  0x06, 0xfd, 0x52, 0x25, 0x20, 0x5b, 0xdc, 0x87, 0x9a, 0x53, 0xd1, 0x8c, 0x7d
]);
pub const SPEC_c8cad3012361: BindingSpec = BindingSpec::new(
  ID_c8cad3012361,
  BindingKind::Direct,
  ABI_c8cad3012361,
  super::layouts_023::Layout_9068aa092aea
);
impl Binding for Binding_c8cad3012361 {
  const SPEC: BindingSpec = SPEC_c8cad3012361;
}

pub struct Binding_2b221f80a199;
pub const ID_2b221f80a199: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTimer",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer*"
);
pub const ABI_2b221f80a199: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0xb8, 0xda, 0xfc, 0x54, 0x52, 0x4b, 0x95, 0xf6, 0x6d, 0xf1, 0x02, 0x2c, 0x95, 0x42, 0x5b, 0xd2, 0x60, 0x35,
  0x0e, 0x8a, 0x5d, 0xd1, 0x21, 0xb9, 0x77, 0x84, 0x6d, 0x3b, 0xee, 0x44, 0x47
]);
pub const SPEC_2b221f80a199: BindingSpec = BindingSpec::new(
  ID_2b221f80a199,
  BindingKind::Direct,
  ABI_2b221f80a199,
  super::layouts_023::Layout_f01f07ead58a
);
impl Binding for Binding_2b221f80a199 {
  const SPEC: BindingSpec = SPEC_2b221f80a199;
}

pub struct Binding_3fa306fdd2d6;
pub const ID_3fa306fdd2d6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTimer",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer*"
);
pub const ABI_3fa306fdd2d6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x96, 0x28, 0x12, 0xff, 0x37, 0x74, 0x5f, 0xe1, 0xa2, 0xf9, 0x7c, 0x72, 0x8b, 0xb1, 0x14, 0xa8, 0x0c, 0x14,
  0xe3, 0x29, 0x69, 0xa4, 0x90, 0xaa, 0xf0, 0xc6, 0xa1, 0xe2, 0xc0, 0xc2, 0x66
]);
pub const SPEC_3fa306fdd2d6: BindingSpec = BindingSpec::new(
  ID_3fa306fdd2d6,
  BindingKind::Direct,
  ABI_3fa306fdd2d6,
  super::layouts_023::Layout_f01f07ead58a
);
impl Binding for Binding_3fa306fdd2d6 {
  const SPEC: BindingSpec = SPEC_3fa306fdd2d6;
}

pub struct Binding_b482d71fc8aa;
pub const ID_b482d71fc8aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTimer",
  "Start",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer.Start(System.Boolean)"
);
pub const ABI_b482d71fc8aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xfb, 0xf1, 0x65, 0x34, 0x56, 0xc2, 0x6f, 0xa0, 0x84, 0x1d, 0x82, 0x00, 0xb5, 0xd0, 0xc3, 0x3a, 0x6d, 0x49,
  0x30, 0x75, 0x39, 0xe9, 0x67, 0x92, 0xfd, 0x19, 0x9c, 0x6f, 0x66, 0x17, 0xb7
]);
pub const SPEC_b482d71fc8aa: BindingSpec = BindingSpec::new(
  ID_b482d71fc8aa,
  BindingKind::Direct,
  ABI_b482d71fc8aa,
  super::layouts_023::Layout_f01f07ead58a
);
impl Binding for Binding_b482d71fc8aa {
  const SPEC: BindingSpec = SPEC_b482d71fc8aa;
}

pub struct Binding_654c61482b94;
pub const ID_654c61482b94: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTimerHolder",
  "RegisterTimer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTimerHolder.RegisterTimer(FFXIVClientStructs.FFXIV.Component.GUI.AtkTimer*)~System.Boolean"
);
pub const ABI_654c61482b94: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xca, 0x17, 0xce, 0xc2, 0x9d, 0x45, 0xcc, 0xf6, 0x25, 0x4a, 0xcc, 0x77, 0x73, 0xcd, 0x39, 0x9b, 0x44, 0x6c,
  0x88, 0x3a, 0x21, 0x06, 0x00, 0xc4, 0x62, 0x5f, 0x97, 0xd2, 0x86, 0x4f, 0xb2
]);
pub const SPEC_654c61482b94: BindingSpec = BindingSpec::new(
  ID_654c61482b94,
  BindingKind::Direct,
  ABI_654c61482b94,
  super::layouts_023::Layout_10c8f35b8161
);
impl Binding for Binding_654c61482b94 {
  const SPEC: BindingSpec = SPEC_654c61482b94;
}

pub struct Binding_ffade75fcf19;
pub const ID_ffade75fcf19: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTooltipArgs",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTooltipManager.AtkTooltipArgs.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkTooltipManager.AtkTooltipArgs*"
);
pub const ABI_ffade75fcf19: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xe5, 0xe7, 0xcc, 0xec, 0x7b, 0x98, 0xfe, 0xb4, 0xc3, 0xb7, 0x4b, 0xf1, 0xaf, 0x57, 0xd4, 0x8f, 0x24, 0x37,
  0x94, 0x43, 0x97, 0xae, 0xfa, 0x0f, 0xba, 0x27, 0x84, 0x56, 0xe9, 0x88, 0x00
]);
pub const SPEC_ffade75fcf19: BindingSpec = BindingSpec::new(
  ID_ffade75fcf19,
  BindingKind::Direct,
  ABI_ffade75fcf19,
  super::layouts_023::Layout_f4278be14652
);
impl Binding for Binding_ffade75fcf19 {
  const SPEC: BindingSpec = SPEC_ffade75fcf19;
}

pub struct Binding_63a2aa4cd6d0;
pub const ID_63a2aa4cd6d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTooltipManager",
  "DetachTooltip",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTooltipManager.DetachTooltip(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)"
);
pub const ABI_63a2aa4cd6d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x92, 0x15, 0xa9, 0x9b, 0x7e, 0xc2, 0x0d, 0xbf, 0x62, 0x5b, 0x89, 0x79, 0x2c, 0x8a, 0x81, 0xdd, 0x68, 0x7b,
  0xa7, 0x25, 0x50, 0x8e, 0x8c, 0xc4, 0x29, 0x08, 0x79, 0xd6, 0x7a, 0x24, 0x2a
]);
pub const SPEC_63a2aa4cd6d0: BindingSpec = BindingSpec::new(
  ID_63a2aa4cd6d0,
  BindingKind::Direct,
  ABI_63a2aa4cd6d0,
  super::layouts_023::Layout_6dc81aaf832e
);
impl Binding for Binding_63a2aa4cd6d0 {
  const SPEC: BindingSpec = SPEC_63a2aa4cd6d0;
}

pub struct Binding_1c38c2dccca2;
pub const ID_1c38c2dccca2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTooltipManager",
  "DetachTooltipByAddonId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTooltipManager.DetachTooltipByAddonId(System.UInt16,System.Boolean)"
);
pub const ABI_1c38c2dccca2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x3f, 0x38, 0xbc, 0x1c, 0xfb, 0x32, 0x36, 0x3c, 0x27, 0x54, 0x4c, 0x76, 0xce, 0x66, 0xab, 0xe4, 0xc8, 0xcd,
  0x93, 0xb8, 0x0b, 0x44, 0x01, 0x32, 0xa3, 0x75, 0xab, 0x6a, 0xa3, 0xd0, 0x6c
]);
pub const SPEC_1c38c2dccca2: BindingSpec = BindingSpec::new(
  ID_1c38c2dccca2,
  BindingKind::Direct,
  ABI_1c38c2dccca2,
  super::layouts_023::Layout_6dc81aaf832e
);
impl Binding for Binding_1c38c2dccca2 {
  const SPEC: BindingSpec = SPEC_1c38c2dccca2;
}

pub struct Binding_cde7a0e0b17c;
pub const ID_cde7a0e0b17c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkTooltipManager",
  "HideTooltip",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkTooltipManager.HideTooltip(System.UInt16,System.Boolean)"
);
pub const ABI_cde7a0e0b17c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x30, 0x1e, 0x1d, 0x90, 0xb9, 0x36, 0xab, 0x61, 0x49, 0x82, 0x50, 0x06, 0x77, 0x82, 0x15, 0x85, 0xfc, 0x25,
  0x92, 0x9e, 0x5a, 0x61, 0xcd, 0x3a, 0x15, 0x5e, 0x50, 0x39, 0x9b, 0xbb, 0x60
]);
pub const SPEC_cde7a0e0b17c: BindingSpec = BindingSpec::new(
  ID_cde7a0e0b17c,
  BindingKind::Direct,
  ABI_cde7a0e0b17c,
  super::layouts_023::Layout_6dc81aaf832e
);
impl Binding for Binding_cde7a0e0b17c {
  const SPEC: BindingSpec = SPEC_cde7a0e0b17c;
}

pub struct Binding_9bdf5bbc4e02;
pub const ID_9bdf5bbc4e02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUIColorHolder",
  "GetColor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUIColorHolder.GetColor(System.Boolean,System.UInt32)~System.UInt32"
);
pub const ABI_9bdf5bbc4e02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0x52, 0xe0, 0xbc, 0xa7, 0xe0, 0xb8, 0x54, 0xdf, 0xac, 0x67, 0x03, 0x37, 0x4e, 0x46, 0x0e, 0x3f, 0xe4, 0xf6,
  0xa0, 0x44, 0x99, 0xd0, 0xfd, 0xc4, 0x44, 0x04, 0xd0, 0x4b, 0x0a, 0x6e, 0x15
]);
pub const SPEC_9bdf5bbc4e02: BindingSpec = BindingSpec::new(
  ID_9bdf5bbc4e02,
  BindingKind::Direct,
  ABI_9bdf5bbc4e02,
  super::layouts_023::Layout_ec32ef1f04d9
);
impl Binding for Binding_9bdf5bbc4e02 {
  const SPEC: BindingSpec = SPEC_9bdf5bbc4e02;
}

pub struct Binding_9bf3831e8fb3;
pub const ID_9bf3831e8fb3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUIColorHolder",
  "SetActiveColorThemeType",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUIColorHolder.SetActiveColorThemeType(System.Byte)"
);
pub const ABI_9bf3831e8fb3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x7a, 0xf1, 0x43, 0xf5, 0xed, 0xb3, 0x1d, 0x1f, 0x45, 0x0d, 0xfe, 0xc9, 0x5e, 0x70, 0x87, 0x63, 0x2f, 0x39,
  0xe2, 0x18, 0xa0, 0x15, 0x7a, 0xc6, 0xbc, 0x87, 0xfe, 0x01, 0xc3, 0x12, 0x3a
]);
pub const SPEC_9bf3831e8fb3: BindingSpec = BindingSpec::new(
  ID_9bf3831e8fb3,
  BindingKind::Direct,
  ABI_9bf3831e8fb3,
  super::layouts_023::Layout_ec32ef1f04d9
);
impl Binding for Binding_9bf3831e8fb3 {
  const SPEC: BindingSpec = SPEC_9bf3831e8fb3;
}

pub struct Binding_426b20138afe;
pub const ID_426b20138afe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "BindTimeline",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.BindTimeline(System.Byte*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUldObjectInfo*,System.Byte*,FFXIVClientStructs.FFXIV.Component.GUI.AtkTimelineManager*)"
);
pub const ABI_426b20138afe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xda, 0xe6, 0x11, 0xe2, 0x9f, 0x90, 0x8b, 0x62, 0x7e, 0xef, 0x4a, 0x72, 0xb5, 0x77, 0x37, 0x3e, 0x87, 0xb4,
  0x2a, 0xc3, 0x9c, 0xab, 0xef, 0x0c, 0x78, 0x98, 0x02, 0xc1, 0xa4, 0x88, 0x88
]);
pub const SPEC_426b20138afe: BindingSpec = BindingSpec::new(
  ID_426b20138afe,
  BindingKind::Direct,
  ABI_426b20138afe,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_426b20138afe {
  const SPEC: BindingSpec = SPEC_426b20138afe;
}

pub struct Binding_c9a6b2b9acad;
pub const ID_c9a6b2b9acad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "CreateAtkComponent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.CreateAtkComponent(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_c9a6b2b9acad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xa3, 0x0f, 0x74, 0x72, 0x05, 0x4f, 0x66, 0xda, 0x98, 0x43, 0xf6, 0xab, 0xb2, 0x7b, 0xaa, 0x4e, 0x5a, 0xb1,
  0x20, 0x5d, 0xa5, 0x55, 0x39, 0xeb, 0x8c, 0xfd, 0xf5, 0x1c, 0x9e, 0x32, 0x05
]);
pub const SPEC_c9a6b2b9acad: BindingSpec = BindingSpec::new(
  ID_c9a6b2b9acad,
  BindingKind::Direct,
  ABI_c9a6b2b9acad,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_c9a6b2b9acad {
  const SPEC: BindingSpec = SPEC_c9a6b2b9acad;
}

pub struct Binding_954406bbb808;
pub const ID_954406bbb808: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "CreateAtkNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.CreateAtkNode(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_954406bbb808: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xfb, 0x90, 0x34, 0x22, 0x81, 0x94, 0x1c, 0x07, 0xa0, 0x2f, 0x4a, 0xfd, 0x1a, 0x96, 0x19, 0x42, 0xd6, 0xff,
  0x7d, 0x37, 0x17, 0xa7, 0xb1, 0xe4, 0x03, 0x0b, 0x10, 0x03, 0xf9, 0x1f, 0x14
]);
pub const SPEC_954406bbb808: BindingSpec = BindingSpec::new(
  ID_954406bbb808,
  BindingKind::Direct,
  ABI_954406bbb808,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_954406bbb808 {
  const SPEC: BindingSpec = SPEC_954406bbb808;
}

pub struct Binding_936b2d2e5eec;
pub const ID_936b2d2e5eec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "DuplicateComponentNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.DuplicateComponentNode(System.UInt32,System.UInt32,System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_936b2d2e5eec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xc0, 0x56, 0x15, 0x16, 0xde, 0xce, 0x99, 0x04, 0xf6, 0xa8, 0x05, 0xc9, 0x0e, 0xda, 0x44, 0x59, 0x10, 0x7a,
  0x58, 0x02, 0xfd, 0x72, 0x97, 0x77, 0x8c, 0x58, 0x45, 0xbd, 0x4b, 0xec, 0xe7
]);
pub const SPEC_936b2d2e5eec: BindingSpec = BindingSpec::new(
  ID_936b2d2e5eec,
  BindingKind::Direct,
  ABI_936b2d2e5eec,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_936b2d2e5eec {
  const SPEC: BindingSpec = SPEC_936b2d2e5eec;
}

pub struct Binding_28dea83e8d21;
pub const ID_28dea83e8d21: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "ExpandNodeListSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.ExpandNodeListSize(System.UInt16)"
);
pub const ABI_28dea83e8d21: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0xdd, 0xe8, 0xa1, 0x29, 0x19, 0xce, 0xbb, 0x84, 0xae, 0x75, 0x9b, 0x79, 0x41, 0xc6, 0xeb, 0x62, 0xb5, 0x87,
  0x28, 0xe3, 0xa9, 0x79, 0x75, 0x0f, 0xad, 0x6a, 0x5a, 0x2c, 0x8f, 0x95, 0x2a
]);
pub const SPEC_28dea83e8d21: BindingSpec = BindingSpec::new(
  ID_28dea83e8d21,
  BindingKind::Direct,
  ABI_28dea83e8d21,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_28dea83e8d21 {
  const SPEC: BindingSpec = SPEC_28dea83e8d21;
}

pub struct Binding_adbd5346e1b3;
pub const ID_adbd5346e1b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "Finalizer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.Finalizer"
);
pub const ABI_adbd5346e1b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xb5, 0xd1, 0xa7, 0xd0, 0x8a, 0x14, 0x41, 0xea, 0x51, 0x6e, 0xa4, 0xbc, 0x0d, 0xba, 0x29, 0xe0, 0x72, 0x98,
  0xf6, 0xb5, 0xe6, 0x14, 0x44, 0x0d, 0x4b, 0x37, 0x34, 0xd5, 0x52, 0x6a, 0xd3
]);
pub const SPEC_adbd5346e1b3: BindingSpec = BindingSpec::new(
  ID_adbd5346e1b3,
  BindingKind::Direct,
  ABI_adbd5346e1b3,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_adbd5346e1b3 {
  const SPEC: BindingSpec = SPEC_adbd5346e1b3;
}

pub struct Binding_d33d69820f16;
pub const ID_d33d69820f16: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "GetDuplicatedNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.GetDuplicatedNode(System.UInt32,System.UInt32,System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_d33d69820f16: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x72, 0xb9, 0x90, 0x50, 0x68, 0xc8, 0x16, 0x0f, 0x36, 0xec, 0x70, 0xe8, 0xd5, 0x9b, 0xff, 0x17, 0x87, 0x68,
  0x5b, 0xfc, 0xd6, 0xa4, 0x56, 0xc2, 0x75, 0x37, 0x4b, 0x7e, 0x4b, 0x96, 0x33
]);
pub const SPEC_d33d69820f16: BindingSpec = BindingSpec::new(
  ID_d33d69820f16,
  BindingKind::Direct,
  ABI_d33d69820f16,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_d33d69820f16 {
  const SPEC: BindingSpec = SPEC_d33d69820f16;
}

pub struct Binding_8bffa8e22d6d;
pub const ID_8bffa8e22d6d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "GetNodeCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.GetNodeCount(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)~System.Int32"
);
pub const ABI_8bffa8e22d6d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xbf, 0x9e, 0x52, 0xec, 0xdd, 0xc7, 0x34, 0xf6, 0x6a, 0x18, 0x50, 0x38, 0xdd, 0x08, 0x67, 0xd7, 0x4e, 0xc2,
  0xfe, 0xae, 0x26, 0xb9, 0xe8, 0x32, 0xd1, 0xde, 0x12, 0xb8, 0x76, 0x23, 0x43
]);
pub const SPEC_8bffa8e22d6d: BindingSpec = BindingSpec::new(
  ID_8bffa8e22d6d,
  BindingKind::Direct,
  ABI_8bffa8e22d6d,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_8bffa8e22d6d {
  const SPEC: BindingSpec = SPEC_8bffa8e22d6d;
}

pub struct Binding_4ff03bc65845;
pub const ID_4ff03bc65845: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "InitializeResourceRendererManager",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.InitializeResourceRendererManager"
);
pub const ABI_4ff03bc65845: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0x47, 0x01, 0xae, 0x5d, 0xed, 0xf3, 0x82, 0xea, 0x6b, 0x16, 0xa3, 0x33, 0x05, 0x5c, 0x7f, 0xc7, 0x58, 0x8f,
  0x82, 0x17, 0xe1, 0x1b, 0xec, 0x4d, 0x7d, 0xe3, 0x70, 0xec, 0x19, 0xe5, 0x4e
]);
pub const SPEC_4ff03bc65845: BindingSpec = BindingSpec::new(
  ID_4ff03bc65845,
  BindingKind::Direct,
  ABI_4ff03bc65845,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_4ff03bc65845 {
  const SPEC: BindingSpec = SPEC_4ff03bc65845;
}

pub struct Binding_f565bc5cada3;
pub const ID_f565bc5cada3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "ReadAtkTextNodeData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.ReadAtkTextNodeData(FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*,System.Byte*,System.Boolean)"
);
pub const ABI_f565bc5cada3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x08, 0x9e, 0x0b, 0xa7, 0x2f, 0x12, 0x2b, 0x92, 0x57, 0x2f, 0x37, 0xaa, 0xb7, 0xc3, 0x3c, 0xf9, 0x9c, 0xbb,
  0x29, 0x27, 0xad, 0xa8, 0x74, 0x2f, 0xa8, 0x43, 0xcd, 0x70, 0xe2, 0x7b, 0xbb
]);
pub const SPEC_f565bc5cada3: BindingSpec = BindingSpec::new(
  ID_f565bc5cada3,
  BindingKind::Direct,
  ABI_f565bc5cada3,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_f565bc5cada3 {
  const SPEC: BindingSpec = SPEC_f565bc5cada3;
}

pub struct Binding_37bc2d1de4a5;
pub const ID_37bc2d1de4a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SearchNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SearchNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_37bc2d1de4a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xc6, 0x7a, 0x9a, 0x6f, 0xde, 0xc4, 0x77, 0xb4, 0xae, 0xaa, 0x79, 0x0b, 0x9c, 0x19, 0xd5, 0x19, 0x82, 0x5d,
  0xc9, 0x51, 0xf1, 0x6e, 0x73, 0x02, 0x2f, 0x11, 0x33, 0xcc, 0x3e, 0xe5, 0xf2
]);
pub const SPEC_37bc2d1de4a5: BindingSpec = BindingSpec::new(
  ID_37bc2d1de4a5,
  BindingKind::Direct,
  ABI_37bc2d1de4a5,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_37bc2d1de4a5 {
  const SPEC: BindingSpec = SPEC_37bc2d1de4a5;
}

pub struct Binding_52bd293637f1;
pub const ID_52bd293637f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupComponentFromULDResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupComponentFromULDResourceHandle(System.Byte*,System.UInt32,System.UInt16*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUldAsset*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUldPartsList*,System.UInt16,System.UInt16,FFXIVClientStructs.FFXIV.Component.GUI.AtkResourceRendererManager*,System.Boolean,System.Boolean)"
);
pub const ABI_52bd293637f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x06, 0x54, 0x92, 0xd4, 0x0e, 0x54, 0xa8, 0x0b, 0x1e, 0xbc, 0x10, 0x6d, 0xb2, 0xbb, 0x20, 0x10, 0x07, 0x1e,
  0x74, 0xc1, 0xe6, 0xea, 0x51, 0xc7, 0x81, 0x72, 0x76, 0xc7, 0xea, 0xf4, 0x18
]);
pub const SPEC_52bd293637f1: BindingSpec = BindingSpec::new(
  ID_52bd293637f1,
  BindingKind::Direct,
  ABI_52bd293637f1,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_52bd293637f1 {
  const SPEC: BindingSpec = SPEC_52bd293637f1;
}

pub struct Binding_eae8a9f79416;
pub const ID_eae8a9f79416: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupComponentTimelineFromULDResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupComponentTimelineFromULDResourceHandle(System.Byte*,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkTimelineManager*,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)"
);
pub const ABI_eae8a9f79416: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x7e, 0xe0, 0xf9, 0xef, 0x2d, 0xcb, 0xa4, 0xc9, 0xeb, 0x9f, 0x0a, 0x36, 0xbf, 0x90, 0xd4, 0x5d, 0x5f, 0xb8,
  0x1c, 0xdb, 0xc8, 0xb4, 0x15, 0xab, 0x8e, 0x44, 0xdd, 0xff, 0xe1, 0xaf, 0x04
]);
pub const SPEC_eae8a9f79416: BindingSpec = BindingSpec::new(
  ID_eae8a9f79416,
  BindingKind::Direct,
  ABI_eae8a9f79416,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_eae8a9f79416 {
  const SPEC: BindingSpec = SPEC_eae8a9f79416;
}

pub struct Binding_20a2e4cf0f52;
pub const ID_20a2e4cf0f52: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupFromULDResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupFromULDResourceHandle(System.Byte*,System.Byte*)"
);
pub const ABI_20a2e4cf0f52: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0x0e, 0x9f, 0x38, 0xbc, 0x4a, 0x6e, 0xfa, 0x0f, 0x7e, 0xc6, 0x9b, 0x4a, 0x94, 0x0a, 0xd9, 0x56, 0x6c, 0xbb,
  0xf1, 0x53, 0x01, 0x26, 0x0c, 0xe6, 0xe8, 0xd1, 0x82, 0xcd, 0x75, 0x8b, 0x26
]);
pub const SPEC_20a2e4cf0f52: BindingSpec = BindingSpec::new(
  ID_20a2e4cf0f52,
  BindingKind::Direct,
  ABI_20a2e4cf0f52,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_20a2e4cf0f52 {
  const SPEC: BindingSpec = SPEC_20a2e4cf0f52;
}

pub struct Binding_ac4b4c3cd308;
pub const ID_ac4b4c3cd308: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupText",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupText"
);
pub const ABI_ac4b4c3cd308: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0xfd, 0x6d, 0xf7, 0xbf, 0xd7, 0xfa, 0x58, 0xb2, 0x98, 0xba, 0x3c, 0x00, 0x01, 0xe0, 0x0b, 0x3e, 0x06, 0x9f,
  0xa6, 0x00, 0xd9, 0xa3, 0x80, 0x7f, 0x31, 0x13, 0x2d, 0xe2, 0x67, 0x8e, 0x1d
]);
pub const SPEC_ac4b4c3cd308: BindingSpec = BindingSpec::new(
  ID_ac4b4c3cd308,
  BindingKind::Direct,
  ABI_ac4b4c3cd308,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_ac4b4c3cd308 {
  const SPEC: BindingSpec = SPEC_ac4b4c3cd308;
}

pub struct Binding_7dc7c17a402d;
pub const ID_7dc7c17a402d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupTextRecursive",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupTextRecursive"
);
pub const ABI_7dc7c17a402d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x69, 0xa8, 0xba, 0x50, 0x72, 0x58, 0x1a, 0x61, 0xb4, 0x5a, 0xbc, 0x2c, 0x2e, 0x6d, 0xbd, 0xf5, 0xbc, 0xbe,
  0x8f, 0xb2, 0x9d, 0x7a, 0xa6, 0x5e, 0xe7, 0xbc, 0x66, 0x47, 0x55, 0x67, 0x49
]);
pub const SPEC_7dc7c17a402d: BindingSpec = BindingSpec::new(
  ID_7dc7c17a402d,
  BindingKind::Direct,
  ABI_7dc7c17a402d,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_7dc7c17a402d {
  const SPEC: BindingSpec = SPEC_7dc7c17a402d;
}

pub struct Binding_49e6cae5cd9b;
pub const ID_49e6cae5cd9b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupTexture(FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUldPartsList**,System.UInt32)"
);
pub const ABI_49e6cae5cd9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0x2b, 0x8f, 0x73, 0xa8, 0x1d, 0x4f, 0x21, 0xc1, 0xe7, 0xaa, 0x85, 0x8c, 0xb5, 0x2e, 0x0e, 0x83, 0xfc, 0x24,
  0x67, 0xc1, 0x71, 0xa8, 0xe0, 0x37, 0x33, 0x9a, 0x48, 0xa8, 0xe4, 0xfa, 0x43
]);
pub const SPEC_49e6cae5cd9b: BindingSpec = BindingSpec::new(
  ID_49e6cae5cd9b,
  BindingKind::Direct,
  ABI_49e6cae5cd9b,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_49e6cae5cd9b {
  const SPEC: BindingSpec = SPEC_49e6cae5cd9b;
}

pub struct Binding_ba6d0c5b8994;
pub const ID_ba6d0c5b8994: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "SetupTimelineFromULDResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.SetupTimelineFromULDResourceHandle(FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*,System.Byte*,System.Byte*,System.UInt16)"
);
pub const ABI_ba6d0c5b8994: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0xac, 0x12, 0xa7, 0x9b, 0xed, 0x85, 0x31, 0xb9, 0x63, 0x89, 0xa8, 0xf7, 0xe7, 0x5b, 0xb7, 0xe2, 0x86, 0x0b,
  0xd2, 0xde, 0x89, 0x43, 0x71, 0x94, 0x15, 0xd4, 0x55, 0x18, 0xd9, 0xd2, 0xc1
]);
pub const SPEC_ba6d0c5b8994: BindingSpec = BindingSpec::new(
  ID_ba6d0c5b8994,
  BindingKind::Direct,
  ABI_ba6d0c5b8994,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_ba6d0c5b8994 {
  const SPEC: BindingSpec = SPEC_ba6d0c5b8994;
}

pub struct Binding_5a795c1b9610;
pub const ID_5a795c1b9610: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkUldManager",
  "UpdateDrawNodeList",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkUldManager.UpdateDrawNodeList"
);
pub const ABI_5a795c1b9610: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0xd9, 0x22, 0x76, 0x16, 0x04, 0xc1, 0x04, 0x0e, 0x00, 0xbd, 0x1a, 0x0f, 0x5b, 0x93, 0x18, 0x50, 0xd3, 0xc9,
  0x79, 0x7f, 0x83, 0xc6, 0x8c, 0xcb, 0xb9, 0x54, 0xee, 0x19, 0xec, 0xc6, 0x0f
]);
pub const SPEC_5a795c1b9610: BindingSpec = BindingSpec::new(
  ID_5a795c1b9610,
  BindingKind::Direct,
  ABI_5a795c1b9610,
  super::layouts_023::Layout_af8031cb2ed3
);
impl Binding for Binding_5a795c1b9610 {
  const SPEC: BindingSpec = SPEC_5a795c1b9610;
}
