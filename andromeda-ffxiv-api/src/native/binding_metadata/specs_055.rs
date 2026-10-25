#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_b02b2ba1f8cb;
pub const ID_b02b2ba1f8cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "TextModuleInterface",
  "GetGlobalParameters",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.GetGlobalParameters~FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Component.Text.TextParameter}*"
);
pub const ABI_b02b2ba1f8cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x23, 0xec, 0xbd, 0x9e, 0xe2, 0x89, 0x84, 0x1d, 0xff, 0x72, 0x84, 0x3b, 0xfb, 0x54, 0xad, 0xf3, 0x96, 0x6c,
  0xe7, 0x4f, 0xba, 0x93, 0x36, 0xe3, 0x21, 0xc7, 0x14, 0x7f, 0xbf, 0x46, 0x68
]);
pub const SPEC_b02b2ba1f8cb: BindingSpec = BindingSpec::new(
  ID_b02b2ba1f8cb,
  BindingKind::Virtual,
  ABI_b02b2ba1f8cb,
  super::layouts_024::Layout_a0d26a5eac40
);
impl Binding for Binding_b02b2ba1f8cb {
  const SPEC: BindingSpec = SPEC_b02b2ba1f8cb;
}

pub struct Binding_02447f235c41;
pub const ID_02447f235c41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "TextModuleInterface",
  "SetFixedSheetInterface",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.SetFixedSheetInterface(FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.FixedSheetInterface*)"
);
pub const ABI_02447f235c41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x01, 0xcc, 0x76, 0x4e, 0xb1, 0xc1, 0x6d, 0x6f, 0x79, 0xf4, 0xd1, 0x48, 0x0f, 0xf1, 0x84, 0x41, 0xeb, 0xb2,
  0x32, 0x55, 0x72, 0xf3, 0x18, 0xa0, 0xe2, 0xfb, 0x56, 0xb1, 0xdd, 0x14, 0xec
]);
pub const SPEC_02447f235c41: BindingSpec = BindingSpec::new(
  ID_02447f235c41,
  BindingKind::Virtual,
  ABI_02447f235c41,
  super::layouts_024::Layout_a0d26a5eac40
);
impl Binding for Binding_02447f235c41 {
  const SPEC: BindingSpec = SPEC_02447f235c41;
}

pub struct Binding_b3bd18521b9b;
pub const ID_b3bd18521b9b: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControl",
  "Ctor1",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.Ctor1(FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*)~FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*"
);
pub const ABI_b3bd18521b9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0x27, 0xdc, 0x48, 0x2a, 0x3d, 0x4b, 0x5a, 0x31, 0x52, 0x04, 0x8a, 0xb9, 0xc2, 0x60, 0xdd, 0x07, 0xd3, 0xdc,
  0xea, 0x4e, 0x27, 0xb3, 0x65, 0x7b, 0xca, 0x50, 0xf7, 0xe6, 0x8c, 0x61, 0x53
]);
pub const SPEC_b3bd18521b9b: BindingSpec = BindingSpec::new(
  ID_b3bd18521b9b,
  BindingKind::Direct,
  ABI_b3bd18521b9b,
  super::layouts_024::Layout_0c76f5213129
);
impl Binding for Binding_b3bd18521b9b {
  const SPEC: BindingSpec = SPEC_b3bd18521b9b;
}

pub struct Binding_3c6ea70ac89c;
pub const ID_3c6ea70ac89c: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControlListener",
  "Dtor",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener.Dtor(System.Byte)~FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener*"
);
pub const ABI_3c6ea70ac89c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x5a, 0xd2, 0x0b, 0xfb, 0x32, 0xfe, 0xd0, 0x27, 0x54, 0x81, 0x76, 0x33, 0xbd, 0x03, 0x03, 0x2e, 0x6c, 0xf2,
  0x76, 0xb0, 0xb9, 0xf4, 0xd8, 0xe5, 0xa4, 0xed, 0x7a, 0x20, 0xc6, 0x16, 0xfa
]);
pub const SPEC_3c6ea70ac89c: BindingSpec = BindingSpec::new(
  ID_3c6ea70ac89c,
  BindingKind::Virtual,
  ABI_3c6ea70ac89c,
  super::layouts_024::Layout_df774cb00472
);
impl Binding for Binding_3c6ea70ac89c {
  const SPEC: BindingSpec = SPEC_3c6ea70ac89c;
}

pub struct Binding_b84ff3167fe1;
pub const ID_b84ff3167fe1: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControlListener",
  "EasedInCallback",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener.EasedInCallback(FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*,System.Single)"
);
pub const ABI_b84ff3167fe1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x77, 0xe6, 0xbf, 0x08, 0xe2, 0x16, 0xfc, 0x21, 0x03, 0x5c, 0xfc, 0x83, 0x55, 0xc6, 0x1a, 0xba, 0x0e, 0xb7,
  0x0f, 0x24, 0x64, 0xb0, 0xec, 0x66, 0x30, 0xbd, 0x88, 0xca, 0x44, 0x51, 0x38
]);
pub const SPEC_b84ff3167fe1: BindingSpec = BindingSpec::new(
  ID_b84ff3167fe1,
  BindingKind::Virtual,
  ABI_b84ff3167fe1,
  super::layouts_024::Layout_df774cb00472
);
impl Binding for Binding_b84ff3167fe1 {
  const SPEC: BindingSpec = SPEC_b84ff3167fe1;
}

pub struct Binding_b766d34543b5;
pub const ID_b766d34543b5: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControlListener",
  "EasedOutCallback",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener.EasedOutCallback(FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*,System.Single)"
);
pub const ABI_b766d34543b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x57, 0x8e, 0x9c, 0x71, 0x9d, 0xbf, 0x20, 0x80, 0xbf, 0x9f, 0xb9, 0xa0, 0x08, 0x0f, 0xd2, 0xdc, 0x6c, 0x31,
  0x03, 0xbc, 0x3f, 0x38, 0x47, 0x6f, 0xab, 0x39, 0x93, 0x6f, 0x36, 0xd5, 0x7a
]);
pub const SPEC_b766d34543b5: BindingSpec = BindingSpec::new(
  ID_b766d34543b5,
  BindingKind::Virtual,
  ABI_b766d34543b5,
  super::layouts_024::Layout_df774cb00472
);
impl Binding for Binding_b766d34543b5 {
  const SPEC: BindingSpec = SPEC_b766d34543b5;
}

pub struct Binding_512f1b77d453;
pub const ID_512f1b77d453: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControlListener",
  "LoopOverflowCallback",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener.LoopOverflowCallback(FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*,System.Single,System.UInt32)"
);
pub const ABI_512f1b77d453: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0xa6, 0x08, 0x7c, 0xe2, 0xbd, 0xa4, 0x4e, 0xe8, 0x37, 0x97, 0xee, 0x55, 0x86, 0x34, 0x78, 0x3f, 0x06, 0xc0,
  0x77, 0xe2, 0x43, 0xa7, 0xd4, 0x18, 0x22, 0x1a, 0xdc, 0x59, 0x33, 0xe9, 0x24
]);
pub const SPEC_512f1b77d453: BindingSpec = BindingSpec::new(
  ID_512f1b77d453,
  BindingKind::Virtual,
  ABI_512f1b77d453,
  super::layouts_024::Layout_df774cb00472
);
impl Binding for Binding_512f1b77d453 {
  const SPEC: BindingSpec = SPEC_512f1b77d453;
}

pub struct Binding_2b0cf05e170b;
pub const ID_2b0cf05e170b: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control.Default",
  "hkaDefaultAnimationControlListener",
  "LoopUnderflowCallback",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl.hkaDefaultAnimationControlListener.LoopUnderflowCallback(FFXIVClientStructs.Havok.Animation.Playback.Control.Default.hkaDefaultAnimationControl*,System.Single,System.UInt32)"
);
pub const ABI_2b0cf05e170b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xca, 0x36, 0x9c, 0xa8, 0xc5, 0x61, 0x87, 0x52, 0x48, 0x51, 0xa5, 0xb3, 0xbe, 0xba, 0x99, 0xa1, 0x76, 0x5d,
  0xa4, 0x3b, 0x15, 0xc7, 0xce, 0x65, 0x3b, 0x65, 0x38, 0xc2, 0xfd, 0x73, 0x23
]);
pub const SPEC_2b0cf05e170b: BindingSpec = BindingSpec::new(
  ID_2b0cf05e170b,
  BindingKind::Virtual,
  ABI_2b0cf05e170b,
  super::layouts_024::Layout_df774cb00472
);
impl Binding for Binding_2b0cf05e170b {
  const SPEC: BindingSpec = SPEC_2b0cf05e170b;
}

pub struct Binding_d04adffd79a9;
pub const ID_d04adffd79a9: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control",
  "hkaAnimationControl",
  "Ctor1",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl.Ctor1(FFXIVClientStructs.Havok.Animation.Animation.hkaAnimationBinding*)~FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl*"
);
pub const ABI_d04adffd79a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0xf9, 0xe7, 0x1b, 0x56, 0xa8, 0x3e, 0x97, 0xe1, 0xae, 0x12, 0xbf, 0xb3, 0xbc, 0xdd, 0x33, 0x2f, 0xb4, 0x79,
  0x84, 0x51, 0xc2, 0xba, 0x76, 0x68, 0x6e, 0xca, 0xe8, 0x98, 0x03, 0xb5, 0x52
]);
pub const SPEC_d04adffd79a9: BindingSpec = BindingSpec::new(
  ID_d04adffd79a9,
  BindingKind::Direct,
  ABI_d04adffd79a9,
  super::layouts_024::Layout_b123045bd38b
);
impl Binding for Binding_d04adffd79a9 {
  const SPEC: BindingSpec = SPEC_d04adffd79a9;
}

pub struct Binding_e283ae9360e7;
pub const ID_e283ae9360e7: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control",
  "hkaAnimationControl",
  "RemoveAnimationControlListener",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl.RemoveAnimationControlListener(FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener*)"
);
pub const ABI_e283ae9360e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xb0, 0x31, 0x1d, 0x80, 0x85, 0xb7, 0xe7, 0xa8, 0xb8, 0x16, 0x9c, 0x60, 0x5b, 0x28, 0x8a, 0x71, 0xcc, 0xd6,
  0x28, 0x52, 0x12, 0xf1, 0x47, 0x4c, 0x82, 0x90, 0x44, 0x75, 0x05, 0x72, 0xd0
]);
pub const SPEC_e283ae9360e7: BindingSpec = BindingSpec::new(
  ID_e283ae9360e7,
  BindingKind::Direct,
  ABI_e283ae9360e7,
  super::layouts_024::Layout_b123045bd38b
);
impl Binding for Binding_e283ae9360e7 {
  const SPEC: BindingSpec = SPEC_e283ae9360e7;
}

pub struct Binding_ceca6fb9ee88;
pub const ID_ceca6fb9ee88: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control",
  "hkaAnimationControlListener",
  "ControlDeletedCallback",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener.ControlDeletedCallback(FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl*)"
);
pub const ABI_ceca6fb9ee88: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0xf6, 0x12, 0xc6, 0xd3, 0xfe, 0x40, 0xb3, 0x3e, 0x6d, 0x3f, 0x0d, 0x49, 0xc2, 0xaa, 0x56, 0x51, 0x34, 0xc8,
  0xe5, 0xe8, 0xc2, 0x5a, 0x7b, 0xe3, 0x3e, 0x35, 0x48, 0x62, 0xbe, 0xfb, 0x5e
]);
pub const SPEC_ceca6fb9ee88: BindingSpec = BindingSpec::new(
  ID_ceca6fb9ee88,
  BindingKind::Virtual,
  ABI_ceca6fb9ee88,
  super::layouts_024::Layout_1de802dcb32a
);
impl Binding for Binding_ceca6fb9ee88 {
  const SPEC: BindingSpec = SPEC_ceca6fb9ee88;
}

pub struct Binding_8cf846090343;
pub const ID_8cf846090343: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback.Control",
  "hkaAnimationControlListener",
  "Dtor",
  "M:FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener.Dtor(System.Byte)~FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControlListener*"
);
pub const ABI_8cf846090343: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x61, 0x03, 0xe5, 0x2e, 0x20, 0xc6, 0x97, 0x41, 0x89, 0x17, 0x40, 0x89, 0x81, 0xdb, 0xa2, 0x13, 0xaa, 0x8d,
  0x9a, 0x77, 0xa4, 0x13, 0x17, 0x00, 0x5f, 0xb8, 0xc5, 0x18, 0xf1, 0xc1, 0xb9
]);
pub const SPEC_8cf846090343: BindingSpec = BindingSpec::new(
  ID_8cf846090343,
  BindingKind::Virtual,
  ABI_8cf846090343,
  super::layouts_024::Layout_1de802dcb32a
);
impl Binding for Binding_8cf846090343 {
  const SPEC: BindingSpec = SPEC_8cf846090343;
}

pub struct Binding_89f40c81f564;
pub const ID_89f40c81f564: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "Ctor1",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.Ctor1(FFXIVClientStructs.Havok.Animation.Rig.hkaSkeleton*)~FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton*"
);
pub const ABI_89f40c81f564: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0xa7, 0xb3, 0x1f, 0x4d, 0x17, 0xb0, 0x9e, 0x88, 0x47, 0x70, 0x3a, 0x21, 0x31, 0x8d, 0xfb, 0xed, 0x27, 0x7c,
  0xba, 0xea, 0x63, 0x30, 0x6c, 0xbd, 0xe5, 0x34, 0xce, 0xdd, 0x81, 0xe7, 0xe3
]);
pub const SPEC_89f40c81f564: BindingSpec = BindingSpec::new(
  ID_89f40c81f564,
  BindingKind::Direct,
  ABI_89f40c81f564,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_89f40c81f564 {
  const SPEC: BindingSpec = SPEC_89f40c81f564;
}

pub struct Binding_580172d0400d;
pub const ID_580172d0400d: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "Dtor",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.Dtor"
);
pub const ABI_580172d0400d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xe0, 0xb0, 0x55, 0x83, 0x11, 0x41, 0xac, 0xeb, 0x25, 0xd2, 0xa4, 0x90, 0x3c, 0x36, 0x2c, 0x17, 0x06, 0xac,
  0xfc, 0x4a, 0x5d, 0x39, 0x84, 0x5a, 0xe5, 0x6e, 0x4f, 0x03, 0x2f, 0xa2, 0xae
]);
pub const SPEC_580172d0400d: BindingSpec = BindingSpec::new(
  ID_580172d0400d,
  BindingKind::Direct,
  ABI_580172d0400d,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_580172d0400d {
  const SPEC: BindingSpec = SPEC_580172d0400d;
}

pub struct Binding_c240befbdc70;
pub const ID_c240befbdc70: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "addAnimationControl",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.addAnimationControl(FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl*)"
);
pub const ABI_c240befbdc70: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x27, 0x6d, 0x08, 0x97, 0x60, 0x31, 0x9d, 0x5b, 0x98, 0x61, 0x4f, 0x78, 0x8f, 0xa2, 0x18, 0x4e, 0x52, 0xa7,
  0x7b, 0x1b, 0xb1, 0x4e, 0x65, 0x4d, 0xf5, 0x3e, 0x20, 0xbc, 0xef, 0x6b, 0x91
]);
pub const SPEC_c240befbdc70: BindingSpec = BindingSpec::new(
  ID_c240befbdc70,
  BindingKind::Direct,
  ABI_c240befbdc70,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_c240befbdc70 {
  const SPEC: BindingSpec = SPEC_c240befbdc70;
}

pub struct Binding_b2ac69443924;
pub const ID_b2ac69443924: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "getDeltaReferenceFrame",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.getDeltaReferenceFrame(System.Single,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_b2ac69443924: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x01, 0xf7, 0xe3, 0x36, 0xe7, 0xa2, 0x16, 0x9c, 0x63, 0x95, 0x88, 0x99, 0x4b, 0xd7, 0x20, 0xcf, 0x44, 0xf6,
  0xf2, 0xe8, 0xe4, 0x93, 0x6e, 0x8f, 0x26, 0x1f, 0xca, 0x1d, 0x8c, 0x6a, 0xe5
]);
pub const SPEC_b2ac69443924: BindingSpec = BindingSpec::new(
  ID_b2ac69443924,
  BindingKind::Direct,
  ABI_b2ac69443924,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_b2ac69443924 {
  const SPEC: BindingSpec = SPEC_b2ac69443924;
}

pub struct Binding_307e8605b6c2;
pub const ID_307e8605b6c2: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "removeAnimationControl",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.removeAnimationControl(FFXIVClientStructs.Havok.Animation.Playback.Control.hkaAnimationControl*)"
);
pub const ABI_307e8605b6c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x80, 0xac, 0xb4, 0x51, 0xdd, 0x1b, 0x26, 0xc8, 0x4e, 0x7c, 0xf6, 0x14, 0xbe, 0xf1, 0xad, 0xea, 0x6f, 0x48,
  0x37, 0x22, 0xd9, 0x4a, 0x13, 0x8c, 0xa9, 0xf5, 0x7f, 0xb8, 0xbf, 0x12, 0x6e
]);
pub const SPEC_307e8605b6c2: BindingSpec = BindingSpec::new(
  ID_307e8605b6c2,
  BindingKind::Direct,
  ABI_307e8605b6c2,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_307e8605b6c2 {
  const SPEC: BindingSpec = SPEC_307e8605b6c2;
}

pub struct Binding_294e4698baa0;
pub const ID_294e4698baa0: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineAnimations",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineAnimations(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Single*)"
);
pub const ABI_294e4698baa0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0xc9, 0x8c, 0x76, 0x9c, 0xff, 0xad, 0x70, 0x08, 0x5d, 0x1e, 0x48, 0x05, 0x40, 0x6d, 0x2b, 0xc9, 0x09, 0xe7,
  0xd6, 0xc3, 0x8e, 0xe9, 0x43, 0xd9, 0xc9, 0x09, 0x51, 0xd3, 0xbb, 0xf4, 0x84
]);
pub const SPEC_294e4698baa0: BindingSpec = BindingSpec::new(
  ID_294e4698baa0,
  BindingKind::Direct,
  ABI_294e4698baa0,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_294e4698baa0 {
  const SPEC: BindingSpec = SPEC_294e4698baa0;
}

pub struct Binding_ee44aee153ee;
pub const ID_ee44aee153ee: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineIndividual",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineIndividual(System.UInt32,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.UInt32,System.Int16*,System.Single*)"
);
pub const ABI_ee44aee153ee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0xc1, 0x2b, 0x4d, 0xe9, 0x02, 0x96, 0x9a, 0x2f, 0xc2, 0x1b, 0xc2, 0x5e, 0xc6, 0xd4, 0x7d, 0x5a, 0x37, 0xed,
  0x10, 0x94, 0x91, 0x18, 0xd5, 0x4b, 0xde, 0x88, 0xa6, 0x88, 0x4b, 0xbf, 0x5b
]);
pub const SPEC_ee44aee153ee: BindingSpec = BindingSpec::new(
  ID_ee44aee153ee,
  BindingKind::Direct,
  ABI_ee44aee153ee,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_ee44aee153ee {
  const SPEC: BindingSpec = SPEC_ee44aee153ee;
}

pub struct Binding_7c2dbce8694c;
pub const ID_7c2dbce8694c: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineIndividualBones",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineIndividualBones(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Int16*,System.UInt32)"
);
pub const ABI_7c2dbce8694c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xd1, 0x89, 0xab, 0x7b, 0xb3, 0x87, 0x8f, 0x99, 0xa7, 0xd9, 0x47, 0xfc, 0xd3, 0xa6, 0x37, 0x6c, 0x72, 0xe9,
  0xe7, 0x06, 0x31, 0xd2, 0xaf, 0x67, 0xd5, 0x4e, 0x90, 0xed, 0x59, 0x3b, 0x76
]);
pub const SPEC_7c2dbce8694c: BindingSpec = BindingSpec::new(
  ID_7c2dbce8694c,
  BindingKind::Direct,
  ABI_7c2dbce8694c,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_7c2dbce8694c {
  const SPEC: BindingSpec = SPEC_7c2dbce8694c;
}

pub struct Binding_419d827b6073;
pub const ID_419d827b6073: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineIndividualSlots",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineIndividualSlots(System.Single*,System.Int16*,System.UInt32)"
);
pub const ABI_419d827b6073: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0xde, 0xeb, 0xc0, 0x8e, 0x32, 0xeb, 0x55, 0x6f, 0x58, 0x9d, 0x91, 0x48, 0xf1, 0x75, 0x90, 0xbf, 0x4c, 0xaf,
  0x75, 0x1f, 0x79, 0xc8, 0xc3, 0x74, 0xc5, 0xc5, 0x6a, 0x24, 0xa8, 0x84, 0x65
]);
pub const SPEC_419d827b6073: BindingSpec = BindingSpec::new(
  ID_419d827b6073,
  BindingKind::Direct,
  ABI_419d827b6073,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_419d827b6073 {
  const SPEC: BindingSpec = SPEC_419d827b6073;
}

pub struct Binding_9b6107c5446d;
pub const ID_9b6107c5446d: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineInternal",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineInternal(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.UInt32,System.Single*,System.UInt32,System.Boolean)"
);
pub const ABI_9b6107c5446d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0x38, 0x7d, 0x4d, 0xa2, 0xdb, 0xbf, 0x24, 0x8b, 0xb9, 0xad, 0xa4, 0xd9, 0x57, 0xa2, 0x19, 0x17, 0x85, 0x67,
  0x86, 0xec, 0xe6, 0x2d, 0xf1, 0xbc, 0x77, 0x96, 0xf6, 0x4d, 0xc5, 0x3d, 0x0a
]);
pub const SPEC_9b6107c5446d: BindingSpec = BindingSpec::new(
  ID_9b6107c5446d,
  BindingKind::Direct,
  ABI_9b6107c5446d,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_9b6107c5446d {
  const SPEC: BindingSpec = SPEC_9b6107c5446d;
}

pub struct Binding_92fdfcde4e9f;
pub const ID_92fdfcde4e9f: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombinePartialAnimations",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombinePartialAnimations(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.UInt32,System.Single*,System.UInt32)"
);
pub const ABI_92fdfcde4e9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0xfc, 0xea, 0x24, 0x30, 0x5f, 0xc6, 0xcb, 0x83, 0x3f, 0x62, 0xaf, 0x8f, 0x5e, 0xfa, 0xee, 0xb5, 0x95, 0x21,
  0x6d, 0xcc, 0x98, 0x29, 0xf2, 0xdb, 0xb7, 0x1d, 0x43, 0xcc, 0x8c, 0x89, 0x21
]);
pub const SPEC_92fdfcde4e9f: BindingSpec = BindingSpec::new(
  ID_92fdfcde4e9f,
  BindingKind::Direct,
  ABI_92fdfcde4e9f,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_92fdfcde4e9f {
  const SPEC: BindingSpec = SPEC_92fdfcde4e9f;
}

pub struct Binding_6cb54acdc32c;
pub const ID_6cb54acdc32c: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineSingleBone",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineSingleBone(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Int16)"
);
pub const ABI_6cb54acdc32c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0xfe, 0xaf, 0x25, 0x23, 0xf5, 0xe3, 0x4b, 0xbd, 0x93, 0xdd, 0xcb, 0x7a, 0xb6, 0xc9, 0xd1, 0xa2, 0x0e, 0x16,
  0x47, 0x44, 0x3d, 0x9c, 0x15, 0xe0, 0x9a, 0x48, 0xb5, 0x55, 0x56, 0xd3, 0x4a
]);
pub const SPEC_6cb54acdc32c: BindingSpec = BindingSpec::new(
  ID_6cb54acdc32c,
  BindingKind::Direct,
  ABI_6cb54acdc32c,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_6cb54acdc32c {
  const SPEC: BindingSpec = SPEC_6cb54acdc32c;
}

pub struct Binding_7768e1b1508e;
pub const ID_7768e1b1508e: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "sampleAndCombineSingleSlot",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.sampleAndCombineSingleSlot(System.Single*,System.Int16)"
);
pub const ABI_7768e1b1508e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x7b, 0xd4, 0x8b, 0x8b, 0x80, 0x47, 0x34, 0x61, 0x17, 0x14, 0x3b, 0xfc, 0x03, 0xff, 0x38, 0x63, 0xb2, 0x46,
  0x57, 0x24, 0xd6, 0xd4, 0xb0, 0x76, 0x7c, 0xee, 0xc4, 0x49, 0x14, 0xa4, 0x10
]);
pub const SPEC_7768e1b1508e: BindingSpec = BindingSpec::new(
  ID_7768e1b1508e,
  BindingKind::Direct,
  ABI_7768e1b1508e,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_7768e1b1508e {
  const SPEC: BindingSpec = SPEC_7768e1b1508e;
}

pub struct Binding_87bb0fa0939e;
pub const ID_87bb0fa0939e: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Playback",
  "hkaAnimatedSkeleton",
  "stepDeltaTime",
  "M:FFXIVClientStructs.Havok.Animation.Playback.hkaAnimatedSkeleton.stepDeltaTime(System.Single)"
);
pub const ABI_87bb0fa0939e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x3d, 0xfa, 0x31, 0x66, 0x74, 0xbc, 0xbd, 0xc2, 0x2e, 0x59, 0xb9, 0x98, 0xf3, 0xa4, 0x3a, 0x50, 0xcf, 0x92,
  0x25, 0x3c, 0x7e, 0xf0, 0x73, 0xe0, 0x91, 0xb1, 0x6e, 0x0d, 0x00, 0x05, 0xe9
]);
pub const SPEC_87bb0fa0939e: BindingSpec = BindingSpec::new(
  ID_87bb0fa0939e,
  BindingKind::Direct,
  ABI_87bb0fa0939e,
  super::layouts_024::Layout_45b0d85b7fa4
);
impl Binding for Binding_87bb0fa0939e {
  const SPEC: BindingSpec = SPEC_87bb0fa0939e;
}

pub struct Binding_b13c3fd10f64;
pub const ID_b13c3fd10f64: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "AccessBoneLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.AccessBoneLocalSpace(System.Int32)~FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*"
);
pub const ABI_b13c3fd10f64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x4f, 0xcc, 0x48, 0xff, 0xdd, 0x4c, 0x70, 0x38, 0x55, 0xd0, 0x31, 0xc3, 0x35, 0x14, 0x89, 0xe8, 0x47, 0xf9,
  0x33, 0x15, 0x85, 0xd4, 0x9a, 0xa2, 0xf1, 0xf4, 0xc4, 0x9c, 0xa4, 0x83, 0xc4
]);
pub const SPEC_b13c3fd10f64: BindingSpec = BindingSpec::new(
  ID_b13c3fd10f64,
  BindingKind::Direct,
  ABI_b13c3fd10f64,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_b13c3fd10f64 {
  const SPEC: BindingSpec = SPEC_b13c3fd10f64;
}

pub struct Binding_824feb5e15b7;
pub const ID_824feb5e15b7: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "AccessSyncedPoseLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.AccessSyncedPoseLocalSpace~FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*"
);
pub const ABI_824feb5e15b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x8e, 0x55, 0x55, 0xe1, 0x17, 0x03, 0x70, 0xaf, 0x42, 0xc2, 0x82, 0x1e, 0xbe, 0xd8, 0x47, 0x05, 0x8d, 0x12,
  0xf5, 0x7e, 0x0c, 0x43, 0x5b, 0x68, 0xc1, 0x9c, 0x44, 0x02, 0x48, 0x2b, 0xd3
]);
pub const SPEC_824feb5e15b7: BindingSpec = BindingSpec::new(
  ID_824feb5e15b7,
  BindingKind::Direct,
  ABI_824feb5e15b7,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_824feb5e15b7 {
  const SPEC: BindingSpec = SPEC_824feb5e15b7;
}

pub struct Binding_bb990af4bfb2;
pub const ID_bb990af4bfb2: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "AccessSyncedPoseModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.AccessSyncedPoseModelSpace~FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*"
);
pub const ABI_bb990af4bfb2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0xeb, 0xa1, 0x32, 0x25, 0xd2, 0xea, 0x71, 0x53, 0x3c, 0x54, 0xb2, 0x33, 0x5b, 0xd1, 0x3b, 0x06, 0x4c, 0x3c,
  0x93, 0xda, 0x76, 0x07, 0x46, 0xcb, 0xc6, 0xcc, 0x8b, 0x04, 0x82, 0x0b, 0x52
]);
pub const SPEC_bb990af4bfb2: BindingSpec = BindingSpec::new(
  ID_bb990af4bfb2,
  BindingKind::Direct,
  ABI_bb990af4bfb2,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_bb990af4bfb2 {
  const SPEC: BindingSpec = SPEC_bb990af4bfb2;
}

pub struct Binding_fd3da27759e4;
pub const ID_fd3da27759e4: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "AccessUnsyncedPoseLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.AccessUnsyncedPoseLocalSpace~FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*"
);
pub const ABI_fd3da27759e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0x75, 0x0c, 0x50, 0x18, 0x97, 0x31, 0x48, 0x9e, 0x0d, 0xa4, 0xcb, 0x6c, 0xfa, 0x4e, 0x12, 0x49, 0x20, 0x5b,
  0xc1, 0xd6, 0x5b, 0xa3, 0xb9, 0xff, 0x06, 0xab, 0x1a, 0xf7, 0x16, 0x75, 0x01
]);
pub const SPEC_fd3da27759e4: BindingSpec = BindingSpec::new(
  ID_fd3da27759e4,
  BindingKind::Direct,
  ABI_fd3da27759e4,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_fd3da27759e4 {
  const SPEC: BindingSpec = SPEC_fd3da27759e4;
}

pub struct Binding_dcffd844cfde;
pub const ID_dcffd844cfde: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "CalculateBoneModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.CalculateBoneModelSpace(System.Int32)~FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*"
);
pub const ABI_dcffd844cfde: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0xe6, 0x77, 0xfb, 0x97, 0x46, 0x0a, 0xfa, 0x17, 0xbf, 0x1a, 0x6e, 0xfd, 0xed, 0x6b, 0xc7, 0xcf, 0xc0, 0xf4,
  0xb2, 0xd8, 0x3c, 0x6a, 0xfe, 0x4f, 0x75, 0x2b, 0x50, 0xb9, 0xab, 0x31, 0x68
]);
pub const SPEC_dcffd844cfde: BindingSpec = BindingSpec::new(
  ID_dcffd844cfde,
  BindingKind::Direct,
  ABI_dcffd844cfde,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_dcffd844cfde {
  const SPEC: BindingSpec = SPEC_dcffd844cfde;
}

pub struct Binding_f39914ec5891;
pub const ID_f39914ec5891: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "CheckPoseTransformsValidity",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.CheckPoseTransformsValidity~System.Byte"
);
pub const ABI_f39914ec5891: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0xb5, 0x71, 0x7b, 0xa7, 0xcd, 0x16, 0x27, 0x30, 0x98, 0x7f, 0xa2, 0x51, 0xe6, 0x47, 0xe3, 0x03, 0x90, 0x50,
  0x21, 0x3f, 0x6e, 0x10, 0x0d, 0xae, 0xbb, 0xce, 0xa6, 0xc8, 0x6d, 0x4e, 0x23
]);
pub const SPEC_f39914ec5891: BindingSpec = BindingSpec::new(
  ID_f39914ec5891,
  BindingKind::Direct,
  ABI_f39914ec5891,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_f39914ec5891 {
  const SPEC: BindingSpec = SPEC_f39914ec5891;
}

pub struct Binding_df2b6060f01b;
pub const ID_df2b6060f01b: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "CheckPoseValidity",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.CheckPoseValidity~System.Byte"
);
pub const ABI_df2b6060f01b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x19, 0x77, 0x6f, 0xe9, 0xe4, 0x36, 0xea, 0x16, 0x13, 0xf3, 0x8a, 0xa4, 0x47, 0xba, 0x0a, 0x3a, 0x1b, 0x0b,
  0xe1, 0x12, 0x01, 0xb3, 0x3c, 0x28, 0x46, 0x28, 0xf8, 0x38, 0xfa, 0x0a, 0x95
]);
pub const SPEC_df2b6060f01b: BindingSpec = BindingSpec::new(
  ID_df2b6060f01b,
  BindingKind::Direct,
  ABI_df2b6060f01b,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_df2b6060f01b {
  const SPEC: BindingSpec = SPEC_df2b6060f01b;
}

pub struct Binding_1c31f12a8692;
pub const ID_1c31f12a8692: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "EnforceSkeletonConstraintsLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.EnforceSkeletonConstraintsLocalSpace"
);
pub const ABI_1c31f12a8692: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xe5, 0x26, 0x10, 0xd9, 0x38, 0x28, 0x14, 0x8b, 0x41, 0x75, 0x39, 0x8f, 0x53, 0x7f, 0xcc, 0x78, 0xd3, 0x64,
  0x6c, 0x44, 0xee, 0xa9, 0x6e, 0x24, 0x7f, 0x15, 0x80, 0x32, 0x44, 0x57, 0x07
]);
pub const SPEC_1c31f12a8692: BindingSpec = BindingSpec::new(
  ID_1c31f12a8692,
  BindingKind::Direct,
  ABI_1c31f12a8692,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_1c31f12a8692 {
  const SPEC: BindingSpec = SPEC_1c31f12a8692;
}

pub struct Binding_886e65c4e779;
pub const ID_886e65c4e779: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "EnforceSkeletonConstraintsModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.EnforceSkeletonConstraintsModelSpace"
);
pub const ABI_886e65c4e779: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0xff, 0x8f, 0x40, 0x53, 0x60, 0x0f, 0x6e, 0xfe, 0xc8, 0xa6, 0x8e, 0x5f, 0x7c, 0xaf, 0xad, 0x14, 0x3d, 0xb7,
  0xbc, 0x26, 0xf8, 0xe4, 0x74, 0x25, 0x05, 0xe5, 0xc7, 0x78, 0xe2, 0xf2, 0xdb
]);
pub const SPEC_886e65c4e779: BindingSpec = BindingSpec::new(
  ID_886e65c4e779,
  BindingKind::Direct,
  ABI_886e65c4e779,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_886e65c4e779 {
  const SPEC: BindingSpec = SPEC_886e65c4e779;
}

pub struct Binding_f8c2e4ca8290;
pub const ID_f8c2e4ca8290: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "GetModelSpaceAabb",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.GetModelSpaceAabb(FFXIVClientStructs.Havok.Common.Base.Types.Geometry.hkAabb*)"
);
pub const ABI_f8c2e4ca8290: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0x43, 0xbc, 0x13, 0x1d, 0x7a, 0x7c, 0x64, 0x74, 0x82, 0xe7, 0xa8, 0x63, 0x7e, 0x3f, 0x68, 0xe9, 0x47, 0xeb,
  0xbc, 0x2b, 0x0e, 0x2f, 0x6f, 0x56, 0x0a, 0x49, 0x54, 0x70, 0xd7, 0x8c, 0x38
]);
pub const SPEC_f8c2e4ca8290: BindingSpec = BindingSpec::new(
  ID_f8c2e4ca8290,
  BindingKind::Direct,
  ABI_f8c2e4ca8290,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_f8c2e4ca8290 {
  const SPEC: BindingSpec = SPEC_f8c2e4ca8290;
}

pub struct Binding_52b802163c63;
pub const ID_52b802163c63: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "GetSyncedPoseLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.GetSyncedPoseLocalSpace~FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*"
);
pub const ABI_52b802163c63: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x4f, 0xcb, 0xa7, 0xea, 0xfb, 0x0b, 0x05, 0xc7, 0x23, 0x6a, 0x45, 0x96, 0x08, 0x75, 0x87, 0x9e, 0x9b, 0x2e,
  0x4e, 0xaf, 0x8b, 0x2f, 0x95, 0x8a, 0x00, 0x10, 0x44, 0xe3, 0xfb, 0xa6, 0x0a
]);
pub const SPEC_52b802163c63: BindingSpec = BindingSpec::new(
  ID_52b802163c63,
  BindingKind::Direct,
  ABI_52b802163c63,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_52b802163c63 {
  const SPEC: BindingSpec = SPEC_52b802163c63;
}

pub struct Binding_4a45e31726ff;
pub const ID_4a45e31726ff: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "GetSyncedPoseModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.GetSyncedPoseModelSpace~FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*"
);
pub const ABI_4a45e31726ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x63, 0x8b, 0xab, 0x9a, 0x07, 0xa7, 0xd7, 0x9a, 0x30, 0x14, 0xff, 0x55, 0xe1, 0x7b, 0xe9, 0xfc, 0x52, 0x19,
  0xce, 0x81, 0xfa, 0xef, 0xbc, 0x96, 0x18, 0x2d, 0x29, 0x14, 0x40, 0x18, 0x0f
]);
pub const SPEC_4a45e31726ff: BindingSpec = BindingSpec::new(
  ID_4a45e31726ff,
  BindingKind::Direct,
  ABI_4a45e31726ff,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_4a45e31726ff {
  const SPEC: BindingSpec = SPEC_4a45e31726ff;
}

pub struct Binding_73450403ecd8;
pub const ID_73450403ecd8: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "SetPoseLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.SetPoseLocalSpace(FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*)"
);
pub const ABI_73450403ecd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0xd6, 0x9b, 0xab, 0x51, 0x04, 0xad, 0x39, 0xc1, 0xaa, 0xb8, 0x53, 0x45, 0xb6, 0xae, 0x8b, 0x78, 0xe0, 0x72,
  0x33, 0xb4, 0x7e, 0xaa, 0xad, 0x16, 0xe3, 0x13, 0xe0, 0x1b, 0xbd, 0x03, 0x5e
]);
pub const SPEC_73450403ecd8: BindingSpec = BindingSpec::new(
  ID_73450403ecd8,
  BindingKind::Direct,
  ABI_73450403ecd8,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_73450403ecd8 {
  const SPEC: BindingSpec = SPEC_73450403ecd8;
}

pub struct Binding_30e4d66d1caa;
pub const ID_30e4d66d1caa: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "SetPoseModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.SetPoseModelSpace(FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf}*)"
);
pub const ABI_30e4d66d1caa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0xbe, 0x76, 0x1e, 0x23, 0x4d, 0x6a, 0x6d, 0x69, 0xd7, 0x59, 0x83, 0xa3, 0x68, 0xc0, 0x7d, 0x4b, 0xaf, 0x89,
  0x9c, 0xb2, 0x5d, 0x13, 0xfd, 0x93, 0x0e, 0x56, 0x99, 0x34, 0x84, 0x90, 0xdc
]);
pub const SPEC_30e4d66d1caa: BindingSpec = BindingSpec::new(
  ID_30e4d66d1caa,
  BindingKind::Direct,
  ABI_30e4d66d1caa,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_30e4d66d1caa {
  const SPEC: BindingSpec = SPEC_30e4d66d1caa;
}

pub struct Binding_00669fc7a39b;
pub const ID_00669fc7a39b: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "SetToReferencePose",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.SetToReferencePose"
);
pub const ABI_00669fc7a39b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0xbe, 0x58, 0x97, 0xbb, 0x27, 0x26, 0xd0, 0xed, 0x86, 0xdb, 0x3f, 0xf5, 0x60, 0x75, 0x4e, 0x28, 0xa7, 0xbd,
  0xcd, 0x1e, 0x94, 0xf4, 0x70, 0xea, 0x01, 0xa9, 0x5f, 0xf8, 0x0e, 0xdb, 0x8e
]);
pub const SPEC_00669fc7a39b: BindingSpec = BindingSpec::new(
  ID_00669fc7a39b,
  BindingKind::Direct,
  ABI_00669fc7a39b,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_00669fc7a39b {
  const SPEC: BindingSpec = SPEC_00669fc7a39b;
}

pub struct Binding_4cdad164396f;
pub const ID_4cdad164396f: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "SyncLocalSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.SyncLocalSpace"
);
pub const ABI_4cdad164396f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x19, 0xa2, 0xb2, 0x0b, 0x14, 0xe9, 0x46, 0x86, 0x04, 0xd2, 0x8e, 0x21, 0xf5, 0x53, 0x62, 0xbf, 0x9f, 0xca,
  0xc6, 0xa5, 0xbd, 0x87, 0x2f, 0x08, 0xfc, 0x14, 0x70, 0x2d, 0x66, 0x1c, 0x8d
]);
pub const SPEC_4cdad164396f: BindingSpec = BindingSpec::new(
  ID_4cdad164396f,
  BindingKind::Direct,
  ABI_4cdad164396f,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_4cdad164396f {
  const SPEC: BindingSpec = SPEC_4cdad164396f;
}

pub struct Binding_f7b98b7d9306;
pub const ID_f7b98b7d9306: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaPose",
  "SyncModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaPose.SyncModelSpace"
);
pub const ABI_f7b98b7d9306: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x12, 0x7e, 0x99, 0x85, 0x87, 0xff, 0xab, 0xdd, 0x7c, 0x63, 0x68, 0x62, 0xdc, 0x1c, 0xb4, 0x81, 0xad, 0x0c,
  0xac, 0x60, 0xce, 0x5c, 0x95, 0x9d, 0x78, 0x12, 0x61, 0x70, 0x64, 0x2a, 0x52
]);
pub const SPEC_f7b98b7d9306: BindingSpec = BindingSpec::new(
  ID_f7b98b7d9306,
  BindingKind::Direct,
  ABI_f7b98b7d9306,
  super::layouts_024::Layout_14da3b370cce
);
impl Binding for Binding_f7b98b7d9306 {
  const SPEC: BindingSpec = SPEC_f7b98b7d9306;
}

pub struct Binding_6ed89513a3ae;
pub const ID_6ed89513a3ae: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "calcAabb",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.calcAabb(System.UInt32,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Types.Geometry.hkAabb*)"
);
pub const ABI_6ed89513a3ae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0xa3, 0x29, 0x56, 0x6c, 0x3c, 0xc8, 0xb6, 0x7b, 0xbb, 0x0a, 0xa6, 0x93, 0xb3, 0x76, 0xe4, 0x83, 0xc3, 0x74,
  0x6a, 0x88, 0xe6, 0x63, 0x36, 0x90, 0x5c, 0x6f, 0xd2, 0xb2, 0x10, 0x67, 0x76
]);
pub const SPEC_6ed89513a3ae: BindingSpec = BindingSpec::new(
  ID_6ed89513a3ae,
  BindingKind::Direct,
  ABI_6ed89513a3ae,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_6ed89513a3ae {
  const SPEC: BindingSpec = SPEC_6ed89513a3ae;
}

pub struct Binding_7ddafb642936;
pub const ID_7ddafb642936: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "enforcePoseConstraintsModelSpace",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.enforcePoseConstraintsModelSpace(FFXIVClientStructs.Havok.Animation.Rig.hkaSkeleton*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_7ddafb642936: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xc8, 0x5a, 0xc2, 0xe8, 0x42, 0x54, 0xe5, 0xe6, 0x68, 0xff, 0x92, 0x6c, 0x60, 0x10, 0x37, 0x50, 0x3d, 0x1d,
  0x9f, 0x10, 0x8b, 0xf2, 0x1f, 0x95, 0xf9, 0x17, 0xd5, 0x49, 0xce, 0xd5, 0xea
]);
pub const SPEC_7ddafb642936: BindingSpec = BindingSpec::new(
  ID_7ddafb642936,
  BindingKind::Direct,
  ABI_7ddafb642936,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_7ddafb642936 {
  const SPEC: BindingSpec = SPEC_7ddafb642936;
}

pub struct Binding_eb1db7ce4c35;
pub const ID_eb1db7ce4c35: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "getAncestors",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.getAncestors(FFXIVClientStructs.Havok.Animation.Rig.hkaSkeleton*,System.Int16,FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{System.Int16}*)"
);
pub const ABI_eb1db7ce4c35: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xe9, 0xab, 0x07, 0x6f, 0xe8, 0x1f, 0xc6, 0x7b, 0x28, 0x0c, 0x72, 0x05, 0x58, 0xe3, 0xa1, 0x8c, 0xe7, 0xae,
  0xba, 0x7c, 0xb3, 0x8a, 0x34, 0x29, 0xa3, 0x83, 0x26, 0xde, 0x68, 0xae, 0x43
]);
pub const SPEC_eb1db7ce4c35: BindingSpec = BindingSpec::new(
  ID_eb1db7ce4c35,
  BindingKind::Direct,
  ABI_eb1db7ce4c35,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_eb1db7ce4c35 {
  const SPEC: BindingSpec = SPEC_eb1db7ce4c35;
}

pub struct Binding_ef480ab82ec8;
pub const ID_ef480ab82ec8: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "hasValidPartitions",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.hasValidPartitions(FFXIVClientStructs.Havok.Animation.Rig.hkaSkeleton*)~System.Byte"
);
pub const ABI_ef480ab82ec8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0xd8, 0x77, 0x21, 0x37, 0x1d, 0xf0, 0xd9, 0xd1, 0x70, 0xa7, 0x4f, 0x58, 0x4f, 0x51, 0x2a, 0x9f, 0xd7, 0xcb,
  0x5d, 0x24, 0x08, 0x2d, 0x79, 0xcc, 0x7e, 0x09, 0x1f, 0xe2, 0x42, 0xc8, 0xae
]);
pub const SPEC_ef480ab82ec8: BindingSpec = BindingSpec::new(
  ID_ef480ab82ec8,
  BindingKind::Direct,
  ABI_ef480ab82ec8,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_ef480ab82ec8 {
  const SPEC: BindingSpec = SPEC_ef480ab82ec8;
}

pub struct Binding_c3c932953eb9;
pub const ID_c3c932953eb9: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "markDescendants",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.markDescendants(FFXIVClientStructs.Havok.Animation.Rig.hkaSkeleton*,System.Int32,System.Boolean*,System.Boolean)"
);
pub const ABI_c3c932953eb9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x20, 0x6f, 0xb8, 0x70, 0xf8, 0x0d, 0x48, 0x9b, 0x01, 0xe0, 0x63, 0x97, 0x1d, 0x3d, 0xe9, 0x18, 0xe8, 0x26,
  0x4c, 0x0a, 0xe1, 0xf1, 0x85, 0xa9, 0x5d, 0xbe, 0x54, 0xdf, 0x07, 0x84, 0x8b
]);
pub const SPEC_c3c932953eb9: BindingSpec = BindingSpec::new(
  ID_c3c932953eb9,
  BindingKind::Direct,
  ABI_c3c932953eb9,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_c3c932953eb9 {
  const SPEC: BindingSpec = SPEC_c3c932953eb9;
}

pub struct Binding_cb9b9aa70a1d;
pub const ID_cb9b9aa70a1d: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "transformLocalPoseToModelPose",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.transformLocalPoseToModelPose(System.Int32,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_cb9b9aa70a1d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x37, 0x55, 0x7c, 0xc9, 0xe3, 0x27, 0xba, 0x73, 0xec, 0xb3, 0x7e, 0xac, 0xc6, 0xbe, 0x4a, 0x90, 0x09, 0x59, 0xe0,
  0xff, 0x78, 0x3f, 0xaa, 0x36, 0x21, 0xb6, 0xb4, 0xa1, 0xa4, 0xce, 0x05, 0x4c
]);
pub const SPEC_cb9b9aa70a1d: BindingSpec = BindingSpec::new(
  ID_cb9b9aa70a1d,
  BindingKind::Direct,
  ABI_cb9b9aa70a1d,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_cb9b9aa70a1d {
  const SPEC: BindingSpec = SPEC_cb9b9aa70a1d;
}

pub struct Binding_09264dc9c755;
pub const ID_09264dc9c755: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "transformLocalPoseToWorldPose",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.transformLocalPoseToWorldPose(System.Int32,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_09264dc9c755: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x06, 0xfc, 0xa9, 0x85, 0xb5, 0x54, 0xa9, 0x8f, 0x65, 0x84, 0x19, 0x3f, 0x4b, 0x18, 0x5b, 0x2a, 0xd7, 0x1f,
  0x30, 0xff, 0x75, 0xab, 0xb1, 0xd3, 0x04, 0x2c, 0xea, 0xd6, 0xc0, 0x12, 0x7d
]);
pub const SPEC_09264dc9c755: BindingSpec = BindingSpec::new(
  ID_09264dc9c755,
  BindingKind::Direct,
  ABI_09264dc9c755,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_09264dc9c755 {
  const SPEC: BindingSpec = SPEC_09264dc9c755;
}
