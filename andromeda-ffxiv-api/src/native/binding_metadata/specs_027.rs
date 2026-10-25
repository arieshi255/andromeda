#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_affb00c4f00d;
pub const ID_affb00c4f00d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance",
  "LayoutReferenceObject",
  "GetParentInstance1",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutReferenceObject.GetParentInstance1~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance*"
);
pub const ABI_affb00c4f00d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x5e, 0xe6, 0x9d, 0x68, 0x69, 0x3d, 0xbe, 0x5d, 0x96, 0xc3, 0xa0, 0x06, 0x7b, 0x8d, 0x50, 0xe3, 0xbb, 0x66,
  0x4b, 0xd0, 0x13, 0x9e, 0xae, 0xc1, 0x3d, 0xd7, 0xe6, 0xe5, 0x5b, 0xec, 0x77
]);
pub const SPEC_affb00c4f00d: BindingSpec = BindingSpec::new(
  ID_affb00c4f00d,
  BindingKind::Virtual,
  ABI_affb00c4f00d,
  super::layouts_011::Layout_94f694515e4e
);
impl Binding for Binding_affb00c4f00d {
  const SPEC: BindingSpec = SPEC_affb00c4f00d;
}

pub struct Binding_9cabd4f5f356;
pub const ID_9cabd4f5f356: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance",
  "LayoutReferenceObject",
  "GetParentInstance2",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutReferenceObject.GetParentInstance2~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance*"
);
pub const ABI_9cabd4f5f356: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0xb8, 0x52, 0xd7, 0x87, 0x76, 0x19, 0x70, 0xf0, 0x26, 0xee, 0x9d, 0xed, 0xec, 0xf8, 0xb2, 0xc2, 0xd5, 0x29,
  0x8b, 0x83, 0xed, 0xa8, 0xbd, 0xfa, 0x68, 0x06, 0x97, 0x41, 0x11, 0xb5, 0xa3
]);
pub const SPEC_9cabd4f5f356: BindingSpec = BindingSpec::new(
  ID_9cabd4f5f356,
  BindingKind::Virtual,
  ABI_9cabd4f5f356,
  super::layouts_011::Layout_94f694515e4e
);
impl Binding for Binding_9cabd4f5f356 {
  const SPEC: BindingSpec = SPEC_9cabd4f5f356;
}

pub struct Binding_35e6e8cff0cb;
pub const ID_35e6e8cff0cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance",
  "LayoutSharedGroupObject",
  "InsertObject",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject.InsertObject(FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*)"
);
pub const ABI_35e6e8cff0cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0xcc, 0x26, 0x93, 0x44, 0x82, 0xdf, 0xb5, 0x50, 0xa5, 0x97, 0x5d, 0x25, 0x10, 0xe5, 0x50, 0x31, 0x63, 0x48,
  0xa8, 0xe2, 0xe0, 0x5f, 0x44, 0xf4, 0xb4, 0x3d, 0x5b, 0x77, 0xbd, 0x30, 0x74
]);
pub const SPEC_35e6e8cff0cb: BindingSpec = BindingSpec::new(
  ID_35e6e8cff0cb,
  BindingKind::Direct,
  ABI_35e6e8cff0cb,
  super::layouts_011::Layout_23d51ead2f4e
);
impl Binding for Binding_35e6e8cff0cb {
  const SPEC: BindingSpec = SPEC_35e6e8cff0cb;
}

pub struct Binding_67b3d7a2ee67;
pub const ID_67b3d7a2ee67: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Resource",
  "SchedulerResource",
  "GetResourceData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Resource.SchedulerResource.GetResourceData(System.UInt32*)~System.Byte*"
);
pub const ABI_67b3d7a2ee67: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x13, 0x83, 0xb2, 0x4e, 0x6f, 0x39, 0xe3, 0xa8, 0xf0, 0x12, 0x81, 0x50, 0x80, 0x1d, 0x92, 0x75, 0xe5, 0x7d,
  0x3e, 0xc1, 0x6b, 0xce, 0xed, 0xc1, 0xb0, 0xf9, 0x58, 0x49, 0x16, 0x3b, 0xfe
]);
pub const SPEC_67b3d7a2ee67: BindingSpec = BindingSpec::new(
  ID_67b3d7a2ee67,
  BindingKind::Direct,
  ABI_67b3d7a2ee67,
  super::layouts_012::Layout_1192b567197c
);
impl Binding for Binding_67b3d7a2ee67 {
  const SPEC: BindingSpec = SPEC_67b3d7a2ee67;
}

pub struct Binding_f90e635c9eb8;
pub const ID_f90e635c9eb8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Resource",
  "SchedulerResourceManagement",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Resource.SchedulerResourceManagement.Instance~FFXIVClientStructs.FFXIV.Client.System.Scheduler.Resource.SchedulerResourceManagement*"
);
pub const ABI_f90e635c9eb8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x8d, 0xfe, 0x10, 0x50, 0x57, 0xd2, 0x18, 0xea, 0x0b, 0xce, 0x87, 0xc2, 0x50, 0xe7, 0x39, 0x91, 0x1a, 0xe5,
  0x4c, 0x66, 0x2b, 0xee, 0x71, 0x3a, 0xf6, 0x7c, 0xd2, 0x1c, 0x5f, 0x07, 0xc9
]);
pub const SPEC_f90e635c9eb8: BindingSpec = BindingSpec::new(
  ID_f90e635c9eb8,
  BindingKind::Static,
  ABI_f90e635c9eb8,
  super::layouts_012::Layout_e030e234320e
);
impl Binding for Binding_f90e635c9eb8 {
  const SPEC: BindingSpec = SPEC_f90e635c9eb8;
}

pub struct Binding_d40a22d08eab;
pub const ID_d40a22d08eab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ScheduleManagement",
  "CreateCutSceneController",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ScheduleManagement.CreateCutSceneController(System.Byte*,System.UInt32,System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.CutSceneController*"
);
pub const ABI_d40a22d08eab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x50, 0x57, 0x33, 0x95, 0xdf, 0x2e, 0xa5, 0xb1, 0x0f, 0x9f, 0xdb, 0x72, 0x5a, 0xc9, 0x66, 0x24, 0x07, 0x8d,
  0x57, 0xd5, 0x72, 0x9b, 0x55, 0x6a, 0x82, 0x4f, 0xd9, 0x2c, 0x0c, 0xfd, 0xbf
]);
pub const SPEC_d40a22d08eab: BindingSpec = BindingSpec::new(
  ID_d40a22d08eab,
  BindingKind::Direct,
  ABI_d40a22d08eab,
  super::layouts_012::Layout_9677e68409fa
);
impl Binding for Binding_d40a22d08eab {
  const SPEC: BindingSpec = SPEC_d40a22d08eab;
}

pub struct Binding_2ee570db3d84;
pub const ID_2ee570db3d84: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ScheduleManagement",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ScheduleManagement.Instance~FFXIVClientStructs.FFXIV.Client.System.Scheduler.ScheduleManagement*"
);
pub const ABI_2ee570db3d84: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0xb0, 0x00, 0x71, 0xca, 0xe6, 0x3d, 0xc2, 0x25, 0x3f, 0x8a, 0x88, 0x8d, 0xf8, 0x29, 0xa4, 0xb2, 0xff, 0x05,
  0x2f, 0x83, 0x01, 0x39, 0xfa, 0xdc, 0xd4, 0x3e, 0x2f, 0xd8, 0x06, 0x95, 0x8b
]);
pub const SPEC_2ee570db3d84: BindingSpec = BindingSpec::new(
  ID_2ee570db3d84,
  BindingKind::Static,
  ABI_2ee570db3d84,
  super::layouts_012::Layout_9677e68409fa
);
impl Binding for Binding_2ee570db3d84 {
  const SPEC: BindingSpec = SPEC_2ee570db3d84;
}

pub struct Binding_743bb7732e78;
pub const ID_743bb7732e78: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ScheduleManagement",
  "IsCutScenePlaying",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ScheduleManagement.IsCutScenePlaying~System.Boolean"
);
pub const ABI_743bb7732e78: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0xbf, 0x2f, 0x64, 0xda, 0x62, 0x04, 0xe8, 0xbb, 0x5f, 0xa8, 0x3d, 0xa2, 0x62, 0x5a, 0xc3, 0xee, 0xb6, 0x6e,
  0xea, 0x95, 0x85, 0x33, 0xe5, 0x99, 0xad, 0x76, 0xda, 0x27, 0x93, 0xa1, 0xac
]);
pub const SPEC_743bb7732e78: BindingSpec = BindingSpec::new(
  ID_743bb7732e78,
  BindingKind::Direct,
  ABI_743bb7732e78,
  super::layouts_012::Layout_9677e68409fa
);
impl Binding for Binding_743bb7732e78 {
  const SPEC: BindingSpec = SPEC_743bb7732e78;
}

pub struct Binding_383a5de8585f;
pub const ID_383a5de8585f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Streaming",
  "StreamingPlayer",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Streaming.StreamingPlayer.Instance~FFXIVClientStructs.FFXIV.Client.System.Streaming.StreamingPlayer*"
);
pub const ABI_383a5de8585f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x19, 0xa8, 0x36, 0xf9, 0x1f, 0xd4, 0xb6, 0xb1, 0x06, 0x7c, 0xe5, 0x76, 0x85, 0xdd, 0x1e, 0x5c, 0x83, 0xa1,
  0x1c, 0xa4, 0xaa, 0x5a, 0x8c, 0xfe, 0x2f, 0xf7, 0xf1, 0x99, 0xff, 0xae, 0x88
]);
pub const SPEC_383a5de8585f: BindingSpec = BindingSpec::new(
  ID_383a5de8585f,
  BindingKind::Static,
  ABI_383a5de8585f,
  super::layouts_012::Layout_56df075a611d
);
impl Binding for Binding_383a5de8585f {
  const SPEC: BindingSpec = SPEC_383a5de8585f;
}

pub struct Binding_46839fa3d7f3;
pub const ID_46839fa3d7f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Clear"
);
pub const ABI_46839fa3d7f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x20, 0x6b, 0xde, 0x65, 0x7d, 0x8c, 0x95, 0x16, 0x61, 0x04, 0x6a, 0xdd, 0xa9, 0x93, 0xd7, 0xca, 0x29, 0x46,
  0xb0, 0x68, 0x07, 0xce, 0x14, 0x26, 0xbc, 0xb6, 0xa9, 0x8f, 0xf5, 0x65, 0x00
]);
pub const SPEC_46839fa3d7f3: BindingSpec = BindingSpec::new(
  ID_46839fa3d7f3,
  BindingKind::Direct,
  ABI_46839fa3d7f3,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_46839fa3d7f3 {
  const SPEC: BindingSpec = SPEC_46839fa3d7f3;
}

pub struct Binding_40bdb3575ae2;
pub const ID_40bdb3575ae2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Concat",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Concat(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_40bdb3575ae2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xdc, 0x8b, 0xf6, 0x22, 0xbe, 0xaf, 0xb0, 0xea, 0x8e, 0xda, 0x96, 0x27, 0x9e, 0x7c, 0x81, 0x61, 0xd8, 0xe9,
  0x6b, 0x3f, 0xb6, 0xbb, 0x8c, 0x89, 0x42, 0x4d, 0x4e, 0xe9, 0x95, 0x10, 0x74
]);
pub const SPEC_40bdb3575ae2: BindingSpec = BindingSpec::new(
  ID_40bdb3575ae2,
  BindingKind::Direct,
  ABI_40bdb3575ae2,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_40bdb3575ae2 {
  const SPEC: BindingSpec = SPEC_40bdb3575ae2;
}

pub struct Binding_2c5432945dee;
pub const ID_2c5432945dee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Copy",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Copy(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_2c5432945dee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x94, 0x0b, 0xbc, 0xad, 0xb1, 0x58, 0x28, 0x4b, 0x18, 0xdd, 0x7d, 0x42, 0x57, 0x3e, 0x8e, 0x3b, 0x37, 0x83,
  0x38, 0x54, 0x2e, 0x19, 0x10, 0x74, 0x65, 0xd9, 0xf3, 0xa8, 0x81, 0x7f, 0xe6
]);
pub const SPEC_2c5432945dee: BindingSpec = BindingSpec::new(
  ID_2c5432945dee,
  BindingKind::Direct,
  ABI_2c5432945dee,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_2c5432945dee {
  const SPEC: BindingSpec = SPEC_2c5432945dee;
}

pub struct Binding_bb89511d775c;
pub const ID_bb89511d775c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "CopySubStrTo",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.CopySubStrTo(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64,System.Int64)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_bb89511d775c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x7b, 0x10, 0x71, 0x7a, 0xc8, 0xd9, 0x78, 0xfa, 0xc6, 0x25, 0x43, 0x06, 0x74, 0x96, 0xbe, 0xc7, 0xbb, 0xb6,
  0xa0, 0xb3, 0xf1, 0x8d, 0x78, 0xf0, 0xf0, 0x12, 0x94, 0x3d, 0x16, 0x14, 0xbe
]);
pub const SPEC_bb89511d775c: BindingSpec = BindingSpec::new(
  ID_bb89511d775c,
  BindingKind::Direct,
  ABI_bb89511d775c,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_bb89511d775c {
  const SPEC: BindingSpec = SPEC_bb89511d775c;
}

pub struct Binding_468365974658;
pub const ID_468365974658: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Ctor_FromSequence",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Ctor_FromSequence(System.Byte*,System.UIntPtr)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_468365974658: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xcb, 0x73, 0x47, 0xc9, 0x91, 0x2b, 0xb9, 0xd6, 0x14, 0x11, 0xd4, 0xfc, 0x6a, 0x0e, 0x0a, 0x33, 0xc2, 0xc5,
  0x20, 0x8c, 0xb8, 0x2d, 0x1a, 0x23, 0x91, 0x19, 0x62, 0x5e, 0x1c, 0xba, 0x2d
]);
pub const SPEC_468365974658: BindingSpec = BindingSpec::new(
  ID_468365974658,
  BindingKind::Direct,
  ABI_468365974658,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_468365974658 {
  const SPEC: BindingSpec = SPEC_468365974658;
}

pub struct Binding_173e5e4ab584;
pub const ID_173e5e4ab584: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Ctor~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_173e5e4ab584: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x13, 0xe5, 0x38, 0xb1, 0x39, 0xad, 0x8f, 0x2c, 0x5c, 0x1d, 0x98, 0x69, 0xd3, 0x82, 0x96, 0xe4, 0x07, 0x49,
  0x7f, 0x21, 0xe4, 0x89, 0x0d, 0xa4, 0xa3, 0x57, 0xe4, 0x22, 0x1b, 0x7f, 0x6b
]);
pub const SPEC_173e5e4ab584: BindingSpec = BindingSpec::new(
  ID_173e5e4ab584,
  BindingKind::Direct,
  ABI_173e5e4ab584,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_173e5e4ab584 {
  const SPEC: BindingSpec = SPEC_173e5e4ab584;
}

pub struct Binding_4996d130d351;
pub const ID_4996d130d351: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Dtor"
);
pub const ABI_4996d130d351: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x1d, 0xfd, 0x31, 0x5e, 0xd3, 0xab, 0xdd, 0xa3, 0xbf, 0x9e, 0xc6, 0xb0, 0x85, 0xc5, 0xf6, 0x5a, 0xcb, 0x1e,
  0x95, 0x63, 0x15, 0x3a, 0x67, 0xd5, 0x5b, 0x84, 0x2d, 0xd4, 0xbb, 0xd4, 0x25
]);
pub const SPEC_4996d130d351: BindingSpec = BindingSpec::new(
  ID_4996d130d351,
  BindingKind::Direct,
  ABI_4996d130d351,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_4996d130d351 {
  const SPEC: BindingSpec = SPEC_4996d130d351;
}

pub struct Binding_26fbae4abaf1;
pub const ID_26fbae4abaf1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "EqualTo",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.EqualTo(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_26fbae4abaf1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x00, 0x7e, 0xa3, 0x23, 0xae, 0x3f, 0x39, 0x59, 0xbe, 0x53, 0xb5, 0xc6, 0xd4, 0x15, 0x98, 0xf5, 0x12, 0x9e,
  0x39, 0xb0, 0xe5, 0x30, 0x19, 0xd5, 0x06, 0x83, 0xb8, 0xe3, 0x43, 0x0b, 0x2b
]);
pub const SPEC_26fbae4abaf1: BindingSpec = BindingSpec::new(
  ID_26fbae4abaf1,
  BindingKind::Direct,
  ABI_26fbae4abaf1,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_26fbae4abaf1 {
  const SPEC: BindingSpec = SPEC_26fbae4abaf1;
}

pub struct Binding_22c9ad3318eb;
pub const ID_22c9ad3318eb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "FindFirstOf",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.FindFirstOf(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64,System.Boolean)~System.Int64"
);
pub const ABI_22c9ad3318eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0xd1, 0xdb, 0x7e, 0xde, 0x22, 0xc6, 0xaa, 0xe7, 0x2c, 0x8d, 0x67, 0xc7, 0x8e, 0xed, 0x0c, 0x56, 0xb7, 0x81,
  0x70, 0x78, 0x9d, 0x1d, 0xeb, 0xc1, 0x43, 0x31, 0x34, 0xc7, 0x20, 0xe9, 0xfa
]);
pub const SPEC_22c9ad3318eb: BindingSpec = BindingSpec::new(
  ID_22c9ad3318eb,
  BindingKind::Direct,
  ABI_22c9ad3318eb,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_22c9ad3318eb {
  const SPEC: BindingSpec = SPEC_22c9ad3318eb;
}

pub struct Binding_b395dcdde028;
pub const ID_b395dcdde028: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "FindLastOf",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.FindLastOf(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64,System.Boolean)~System.Int64"
);
pub const ABI_b395dcdde028: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x46, 0x16, 0xe1, 0x9d, 0xed, 0xe2, 0x20, 0x0a, 0x06, 0x15, 0x21, 0x39, 0x52, 0xec, 0x03, 0xcb, 0xdc, 0x14,
  0x6e, 0xf1, 0x77, 0xca, 0xa4, 0x68, 0xd3, 0x6b, 0xcf, 0x14, 0x7b, 0xa4, 0xda
]);
pub const SPEC_b395dcdde028: BindingSpec = BindingSpec::new(
  ID_b395dcdde028,
  BindingKind::Direct,
  ABI_b395dcdde028,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_b395dcdde028 {
  const SPEC: BindingSpec = SPEC_b395dcdde028;
}

pub struct Binding_e3838bd1dbb0;
pub const ID_e3838bd1dbb0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "GetCharAt",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.GetCharAt(System.UInt64)~System.Byte"
);
pub const ABI_e3838bd1dbb0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0xad, 0x41, 0x40, 0xd5, 0xe7, 0xa7, 0x37, 0x5f, 0x0b, 0xc3, 0x76, 0x99, 0x6a, 0xb8, 0x2b, 0x15, 0xe8, 0x0b,
  0x0e, 0xa2, 0xa4, 0x53, 0x75, 0xe2, 0x60, 0x92, 0x55, 0xa4, 0xcb, 0x1d, 0x5c
]);
pub const SPEC_e3838bd1dbb0: BindingSpec = BindingSpec::new(
  ID_e3838bd1dbb0,
  BindingKind::Direct,
  ABI_e3838bd1dbb0,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_e3838bd1dbb0 {
  const SPEC: BindingSpec = SPEC_e3838bd1dbb0;
}

pub struct Binding_a08231c5322d;
pub const ID_a08231c5322d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "GetParts",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.GetParts(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.System.String.Utf8StringPart}*)"
);
pub const ABI_a08231c5322d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x62, 0x95, 0x8f, 0x2d, 0x5d, 0x29, 0x9a, 0x90, 0x5a, 0xd8, 0xdd, 0x55, 0xba, 0x00, 0xca, 0x0b, 0xec, 0x4e,
  0x36, 0xec, 0xc8, 0xa6, 0x73, 0xed, 0x7a, 0x68, 0x8b, 0x88, 0xf1, 0xb2, 0xe9
]);
pub const SPEC_a08231c5322d: BindingSpec = BindingSpec::new(
  ID_a08231c5322d,
  BindingKind::Direct,
  ABI_a08231c5322d,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_a08231c5322d {
  const SPEC: BindingSpec = SPEC_a08231c5322d;
}

pub struct Binding_94ab88040f03;
pub const ID_94ab88040f03: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "IndexOf",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.IndexOf(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64)~System.Int64"
);
pub const ABI_94ab88040f03: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x33, 0x12, 0xe9, 0x2f, 0x9f, 0xfd, 0x6f, 0x05, 0xb4, 0x1f, 0xac, 0x76, 0x8e, 0xe5, 0xa5, 0x07, 0xdc, 0x3d,
  0xc2, 0x87, 0x34, 0x16, 0xbc, 0xa8, 0xf1, 0xc1, 0x9a, 0x88, 0xff, 0x68, 0xf6
]);
pub const SPEC_94ab88040f03: BindingSpec = BindingSpec::new(
  ID_94ab88040f03,
  BindingKind::Direct,
  ABI_94ab88040f03,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_94ab88040f03 {
  const SPEC: BindingSpec = SPEC_94ab88040f03;
}

pub struct Binding_6a0997adf087;
pub const ID_6a0997adf087: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "Replace",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.Replace(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_6a0997adf087: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0xed, 0x94, 0x84, 0x15, 0x79, 0xc3, 0x29, 0x4d, 0xf7, 0xbb, 0x3e, 0x0c, 0xc4, 0xbe, 0x4c, 0xca, 0x61, 0x35,
  0xce, 0x05, 0xeb, 0xf3, 0x03, 0x67, 0x4f, 0x60, 0x20, 0x0d, 0xd0, 0x4d, 0x22
]);
pub const SPEC_6a0997adf087: BindingSpec = BindingSpec::new(
  ID_6a0997adf087,
  BindingKind::Direct,
  ABI_6a0997adf087,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_6a0997adf087 {
  const SPEC: BindingSpec = SPEC_6a0997adf087;
}

pub struct Binding_1c5e8d705710;
pub const ID_1c5e8d705710: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "SubStr",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.SubStr(System.IntPtr,System.UInt64,System.Int64)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_1c5e8d705710: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x3b, 0xbc, 0x25, 0xfb, 0xf3, 0xa0, 0x1f, 0xb5, 0xb5, 0xbb, 0xf6, 0x7f, 0x4b, 0xe7, 0xce, 0x92, 0x23, 0xa0,
  0xc6, 0x20, 0xc9, 0xdc, 0x49, 0x9d, 0xef, 0x39, 0xc3, 0x7b, 0x25, 0x08, 0x53
]);
pub const SPEC_1c5e8d705710: BindingSpec = BindingSpec::new(
  ID_1c5e8d705710,
  BindingKind::Direct,
  ABI_1c5e8d705710,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_1c5e8d705710 {
  const SPEC: BindingSpec = SPEC_1c5e8d705710;
}

pub struct Binding_9c6b1f37b129;
pub const ID_9c6b1f37b129: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "ToInteger",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.ToInteger(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32)~System.Int32"
);
pub const ABI_9c6b1f37b129: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0xc4, 0xae, 0xdb, 0x81, 0x68, 0xbc, 0x4a, 0x65, 0x44, 0xe3, 0xbb, 0x60, 0x1b, 0xe0, 0x82, 0xf8, 0x4e, 0xef,
  0x26, 0x12, 0x00, 0x2f, 0x5d, 0x2f, 0xcc, 0x56, 0x53, 0xe6, 0x06, 0xaa, 0x8a
]);
pub const SPEC_9c6b1f37b129: BindingSpec = BindingSpec::new(
  ID_9c6b1f37b129,
  BindingKind::Direct,
  ABI_9c6b1f37b129,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_9c6b1f37b129 {
  const SPEC: BindingSpec = SPEC_9c6b1f37b129;
}

pub struct Binding_7f37c0df76ed;
pub const ID_7f37c0df76ed: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "ToLower",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.ToLower~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_7f37c0df76ed: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xc6, 0x5c, 0x91, 0x6d, 0x3d, 0xb6, 0x84, 0xef, 0xcb, 0xae, 0x15, 0x34, 0x0e, 0x37, 0x41, 0x99, 0x8f, 0x3a,
  0x72, 0x4c, 0x73, 0x42, 0xf9, 0xca, 0x27, 0x8e, 0xfd, 0xa3, 0x13, 0xde, 0xe8
]);
pub const SPEC_7f37c0df76ed: BindingSpec = BindingSpec::new(
  ID_7f37c0df76ed,
  BindingKind::Direct,
  ABI_7f37c0df76ed,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_7f37c0df76ed {
  const SPEC: BindingSpec = SPEC_7f37c0df76ed;
}

pub struct Binding_2cf231a1569f;
pub const ID_2cf231a1569f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.String",
  "Utf8String",
  "ToUpper",
  "M:FFXIVClientStructs.FFXIV.Client.System.String.Utf8String.ToUpper(System.Boolean,System.Boolean,System.Boolean,System.Byte*)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_2cf231a1569f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0xa1, 0xc0, 0x18, 0x75, 0xee, 0xe8, 0x3a, 0x42, 0x95, 0x16, 0xe4, 0x15, 0x82, 0x05, 0x99, 0xf5, 0x15, 0xd6,
  0x2c, 0x6e, 0xbb, 0x00, 0x67, 0x69, 0x2e, 0x17, 0xf5, 0xfd, 0x6b, 0x7b, 0x13
]);
pub const SPEC_2cf231a1569f: BindingSpec = BindingSpec::new(
  ID_2cf231a1569f,
  BindingKind::Direct,
  ABI_2cf231a1569f,
  super::layouts_012::Layout_c1ea784d6eb7
);
impl Binding for Binding_2cf231a1569f {
  const SPEC: BindingSpec = SPEC_2cf231a1569f;
}

pub struct Binding_3eab5da7f7dc;
pub const ID_3eab5da7f7dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Threading",
  "Thread",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Threading.Thread.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Threading.Thread*"
);
pub const ABI_3eab5da7f7dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x99, 0xb0, 0xaa, 0xfe, 0x62, 0x5f, 0x8d, 0x09, 0x61, 0x39, 0x56, 0x3d, 0x5b, 0xc4, 0x8a, 0xb6, 0x14, 0x5b,
  0x0c, 0x0b, 0x51, 0x3e, 0xa4, 0xd2, 0xb3, 0xb9, 0xf4, 0xb7, 0xc9, 0x2d, 0x88
]);
pub const SPEC_3eab5da7f7dc: BindingSpec = BindingSpec::new(
  ID_3eab5da7f7dc,
  BindingKind::Virtual,
  ABI_3eab5da7f7dc,
  super::layouts_012::Layout_e32528e9ec03
);
impl Binding for Binding_3eab5da7f7dc {
  const SPEC: BindingSpec = SPEC_3eab5da7f7dc;
}

pub struct Binding_5a0f981ba6a4;
pub const ID_5a0f981ba6a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Threading",
  "Thread",
  "RequestStop",
  "M:FFXIVClientStructs.FFXIV.Client.System.Threading.Thread.RequestStop"
);
pub const ABI_5a0f981ba6a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x6b, 0x63, 0xf7, 0x88, 0x11, 0x3d, 0xc9, 0x56, 0x27, 0x03, 0xa8, 0xf7, 0x8f, 0x31, 0x52, 0xbc, 0xd6, 0xd7,
  0xcd, 0xa6, 0xaf, 0x34, 0xd6, 0x4b, 0x7a, 0x96, 0x72, 0xe7, 0xd5, 0x32, 0xf5
]);
pub const SPEC_5a0f981ba6a4: BindingSpec = BindingSpec::new(
  ID_5a0f981ba6a4,
  BindingKind::Virtual,
  ABI_5a0f981ba6a4,
  super::layouts_012::Layout_e32528e9ec03
);
impl Binding for Binding_5a0f981ba6a4 {
  const SPEC: BindingSpec = SPEC_5a0f981ba6a4;
}

pub struct Binding_7d03b82980d6;
pub const ID_7d03b82980d6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Threading",
  "Thread",
  "Run",
  "M:FFXIVClientStructs.FFXIV.Client.System.Threading.Thread.Run"
);
pub const ABI_7d03b82980d6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0xfd, 0x99, 0x5c, 0x8b, 0x22, 0x8d, 0xc2, 0xf5, 0x29, 0x3a, 0xaf, 0x1f, 0x51, 0xed, 0x1a, 0x8c, 0xec, 0x85,
  0x0b, 0x33, 0xe3, 0x7b, 0x1c, 0x04, 0xb1, 0x85, 0xf3, 0xa7, 0xd1, 0x8d, 0x28
]);
pub const SPEC_7d03b82980d6: BindingSpec = BindingSpec::new(
  ID_7d03b82980d6,
  BindingKind::Virtual,
  ABI_7d03b82980d6,
  super::layouts_012::Layout_e32528e9ec03
);
impl Binding for Binding_7d03b82980d6 {
  const SPEC: BindingSpec = SPEC_7d03b82980d6;
}

pub struct Binding_6ca76d7b1b69;
pub const ID_6ca76d7b1b69: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Threading",
  "ThreadManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Threading.ThreadManager.Instance~FFXIVClientStructs.FFXIV.Client.System.Threading.ThreadManager*"
);
pub const ABI_6ca76d7b1b69: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xa7, 0x43, 0x54, 0xf2, 0xb2, 0xfc, 0x36, 0xce, 0xa1, 0x65, 0xfc, 0xd0, 0xca, 0xba, 0x78, 0xfa, 0xd0, 0xa8,
  0x48, 0xfb, 0x38, 0x06, 0x2c, 0x45, 0xa6, 0x9d, 0xd7, 0x22, 0xc6, 0x0e, 0x44
]);
pub const SPEC_6ca76d7b1b69: BindingSpec = BindingSpec::new(
  ID_6ca76d7b1b69,
  BindingKind::Static,
  ABI_6ca76d7b1b69,
  super::layouts_012::Layout_c50d5bd11827
);
impl Binding for Binding_6ca76d7b1b69 {
  const SPEC: BindingSpec = SPEC_6ca76d7b1b69;
}

pub struct Binding_caf703468ce3;
pub const ID_caf703468ce3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonAOZNotebook",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonAOZNotebook.SetTab(System.Int32,System.Boolean)"
);
pub const ABI_caf703468ce3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x56, 0x79, 0xe6, 0x96, 0x2a, 0x2f, 0x1d, 0x11, 0xfb, 0x85, 0x62, 0x8a, 0xb1, 0xe1, 0x24, 0xc9, 0x54, 0x8b, 0xd5,
  0x88, 0xee, 0x99, 0x8d, 0xab, 0x55, 0x9f, 0x92, 0xb9, 0xb3, 0xdf, 0xb8, 0x96
]);
pub const SPEC_caf703468ce3: BindingSpec = BindingSpec::new(
  ID_caf703468ce3,
  BindingKind::Direct,
  ABI_caf703468ce3,
  super::layouts_012::Layout_2bb7b02177ed
);
impl Binding for Binding_caf703468ce3 {
  const SPEC: BindingSpec = SPEC_caf703468ce3;
}

pub struct Binding_4b32007dd96c;
pub const ID_4b32007dd96c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonActionBarBase",
  "PulseActionBarSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonActionBarBase.PulseActionBarSlot(System.Int32)"
);
pub const ABI_4b32007dd96c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0xff, 0xa9, 0xe1, 0xd3, 0x75, 0xc7, 0xa5, 0xce, 0x29, 0xed, 0x52, 0xde, 0xa8, 0x0b, 0x99, 0xfc, 0x04, 0xe4,
  0xa5, 0x44, 0x55, 0x76, 0x7a, 0x23, 0x9d, 0x27, 0x55, 0x9b, 0xe6, 0xc0, 0x23
]);
pub const SPEC_4b32007dd96c: BindingSpec = BindingSpec::new(
  ID_4b32007dd96c,
  BindingKind::Virtual,
  ABI_4b32007dd96c,
  super::layouts_012::Layout_c68fd8b9081f
);
impl Binding for Binding_4b32007dd96c {
  const SPEC: BindingSpec = SPEC_4b32007dd96c;
}

pub struct Binding_98e2cdb91db2;
pub const ID_98e2cdb91db2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonActionBarBase",
  "ShowTooltip",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonActionBarBase.ShowTooltip(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*,System.Int32,System.Int32)"
);
pub const ABI_98e2cdb91db2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0x9e, 0x95, 0x2c, 0xa3, 0x5d, 0x25, 0x15, 0x78, 0xf8, 0x5f, 0x11, 0xfe, 0x6c, 0xba, 0xfa, 0x50, 0x8b, 0x4c,
  0x4a, 0x8d, 0xc7, 0x72, 0x2a, 0x3b, 0x4b, 0xa5, 0x86, 0xe9, 0x85, 0x7d, 0x01
]);
pub const SPEC_98e2cdb91db2: BindingSpec = BindingSpec::new(
  ID_98e2cdb91db2,
  BindingKind::Direct,
  ABI_98e2cdb91db2,
  super::layouts_012::Layout_c68fd8b9081f
);
impl Binding for Binding_98e2cdb91db2 {
  const SPEC: BindingSpec = SPEC_98e2cdb91db2;
}

pub struct Binding_97c4ce9a9cf8;
pub const ID_97c4ce9a9cf8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonActionBarBase",
  "UpdateHotbarSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonActionBarBase.UpdateHotbarSlot(FFXIVClientStructs.FFXIV.Client.UI.ActionBarSlot*,FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*,System.Int32,System.Int32)"
);
pub const ABI_97c4ce9a9cf8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x31, 0x3a, 0xa8, 0x10, 0x97, 0x0e, 0xa9, 0x5a, 0x99, 0x6f, 0x6f, 0xd2, 0xfd, 0x0e, 0x6d, 0x99, 0x12, 0xb1,
  0xfe, 0x25, 0x3a, 0xfb, 0x8f, 0x31, 0x1f, 0x1b, 0x28, 0x5a, 0xe2, 0x08, 0x62
]);
pub const SPEC_97c4ce9a9cf8: BindingSpec = BindingSpec::new(
  ID_97c4ce9a9cf8,
  BindingKind::Direct,
  ABI_97c4ce9a9cf8,
  super::layouts_012::Layout_c68fd8b9081f
);
impl Binding for Binding_97c4ce9a9cf8 {
  const SPEC: BindingSpec = SPEC_97c4ce9a9cf8;
}

pub struct Binding_ccb17e8940b3;
pub const ID_ccb17e8940b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonActionCross",
  "GetBarTarget",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonActionCross.GetBarTarget(System.UInt32,System.Boolean*)~System.UInt32"
);
pub const ABI_ccb17e8940b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x01, 0x90, 0xda, 0xc1, 0xca, 0xaa, 0x50, 0xb1, 0xc3, 0x71, 0x1f, 0x46, 0xce, 0xdc, 0x2a, 0xfd, 0xe8, 0xc2,
  0x2f, 0x57, 0x36, 0xb2, 0x18, 0xd6, 0xf9, 0xc6, 0x9b, 0x4e, 0x9b, 0xf2, 0x01
]);
pub const SPEC_ccb17e8940b3: BindingSpec = BindingSpec::new(
  ID_ccb17e8940b3,
  BindingKind::Direct,
  ABI_ccb17e8940b3,
  super::layouts_012::Layout_c448a7fabd1d
);
impl Binding for Binding_ccb17e8940b3 {
  const SPEC: BindingSpec = SPEC_ccb17e8940b3;
}

pub struct Binding_4ae29cab24d3;
pub const ID_4ae29cab24d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonAetherCurrent",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonAetherCurrent.SetTab(System.Int32)~System.Boolean"
);
pub const ABI_4ae29cab24d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xcf, 0x21, 0xd1, 0x6f, 0xa0, 0xcd, 0x2a, 0xf3, 0x9e, 0x3b, 0x7a, 0xc7, 0xe3, 0x07, 0x5e, 0x6e, 0x9d, 0x5f,
  0x33, 0xec, 0x59, 0x2b, 0x2a, 0x79, 0x21, 0x85, 0xf7, 0x5b, 0x9c, 0xa3, 0x04
]);
pub const SPEC_4ae29cab24d3: BindingSpec = BindingSpec::new(
  ID_4ae29cab24d3,
  BindingKind::Direct,
  ABI_4ae29cab24d3,
  super::layouts_012::Layout_8f8420095aae
);
impl Binding for Binding_4ae29cab24d3 {
  const SPEC: BindingSpec = SPEC_4ae29cab24d3;
}

pub struct Binding_103e013f5d39;
pub const ID_103e013f5d39: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonArmouryBoard",
  "NextTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonArmouryBoard.NextTab(System.Byte)"
);
pub const ABI_103e013f5d39: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0xe3, 0x42, 0xfb, 0x53, 0xfc, 0xb8, 0xc8, 0x85, 0x4d, 0xbe, 0x20, 0xc6, 0xf3, 0x69, 0x22, 0xd8, 0xde, 0x11,
  0x16, 0xbb, 0x62, 0xaa, 0x8b, 0xf2, 0x81, 0x59, 0x40, 0x8e, 0x73, 0xb8, 0xf7
]);
pub const SPEC_103e013f5d39: BindingSpec = BindingSpec::new(
  ID_103e013f5d39,
  BindingKind::Direct,
  ABI_103e013f5d39,
  super::layouts_012::Layout_1d6e04db7626
);
impl Binding for Binding_103e013f5d39 {
  const SPEC: BindingSpec = SPEC_103e013f5d39;
}

pub struct Binding_ee17f7a53bf5;
pub const ID_ee17f7a53bf5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonArmouryBoard",
  "PreviousTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonArmouryBoard.PreviousTab(System.Byte)"
);
pub const ABI_ee17f7a53bf5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xe9, 0xdd, 0x11, 0xcf, 0x35, 0xcd, 0x2d, 0x0e, 0xfe, 0xa0, 0x19, 0xdd, 0x05, 0x40, 0x7c, 0x1b, 0x84, 0xbf,
  0x04, 0xb5, 0xad, 0x55, 0x36, 0x0e, 0xbe, 0xca, 0x83, 0xe9, 0x20, 0x24, 0x2f
]);
pub const SPEC_ee17f7a53bf5: BindingSpec = BindingSpec::new(
  ID_ee17f7a53bf5,
  BindingKind::Direct,
  ABI_ee17f7a53bf5,
  super::layouts_012::Layout_1d6e04db7626
);
impl Binding for Binding_ee17f7a53bf5 {
  const SPEC: BindingSpec = SPEC_ee17f7a53bf5;
}

pub struct Binding_045d86718353;
pub const ID_045d86718353: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonBuddy",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonBuddy.SetTab(System.Int32)"
);
pub const ABI_045d86718353: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0x1d, 0x71, 0xc1, 0x7d, 0x9b, 0x09, 0xd6, 0x1f, 0x67, 0x14, 0x47, 0xf2, 0xcf, 0xf1, 0x2a, 0xe9, 0xc6, 0x06,
  0x64, 0x73, 0x55, 0x29, 0x37, 0xda, 0x50, 0x38, 0x33, 0x79, 0x0d, 0x19, 0xf9
]);
pub const SPEC_045d86718353: BindingSpec = BindingSpec::new(
  ID_045d86718353,
  BindingKind::Direct,
  ABI_045d86718353,
  super::layouts_012::Layout_56017b078812
);
impl Binding for Binding_045d86718353 {
  const SPEC: BindingSpec = SPEC_045d86718353;
}

pub struct Binding_27a65d92fc2f;
pub const ID_27a65d92fc2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonCharaSelectWorldServer",
  "OnWorldListItemPopulate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonCharaSelectWorldServer.OnWorldListItemPopulate(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode**,FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*)"
);
pub const ABI_27a65d92fc2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x6d, 0xab, 0xa7, 0xe8, 0xd0, 0x68, 0x75, 0xff, 0x7e, 0xb9, 0x28, 0x19, 0x69, 0x9e, 0xf3, 0xfb, 0x35, 0x3a,
  0x6e, 0x5f, 0x94, 0xd8, 0x41, 0x78, 0xd1, 0xe2, 0x9a, 0xa7, 0x9d, 0xd3, 0xbf
]);
pub const SPEC_27a65d92fc2f: BindingSpec = BindingSpec::new(
  ID_27a65d92fc2f,
  BindingKind::Direct,
  ABI_27a65d92fc2f,
  super::layouts_012::Layout_bdcae56d201e
);
impl Binding for Binding_27a65d92fc2f {
  const SPEC: BindingSpec = SPEC_27a65d92fc2f;
}

pub struct Binding_71eab134ae8e;
pub const ID_71eab134ae8e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonCharacter",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonCharacter.SetTab(System.Int32)"
);
pub const ABI_71eab134ae8e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x1a, 0x37, 0x9a, 0x4f, 0x91, 0x28, 0x15, 0x8a, 0xcb, 0x2f, 0x81, 0x2c, 0x3a, 0xa1, 0xaa, 0xb5, 0xdd, 0x13,
  0xd2, 0x7f, 0x6a, 0xa4, 0x3d, 0x52, 0x4d, 0x65, 0xc4, 0x54, 0xab, 0xe9, 0x82
]);
pub const SPEC_71eab134ae8e: BindingSpec = BindingSpec::new(
  ID_71eab134ae8e,
  BindingKind::Direct,
  ABI_71eab134ae8e,
  super::layouts_012::Layout_7f63603c251a
);
impl Binding for Binding_71eab134ae8e {
  const SPEC: BindingSpec = SPEC_71eab134ae8e;
}

pub struct Binding_d5ea7429a468;
pub const ID_d5ea7429a468: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonCharacterClass",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonCharacterClass.SetTab(System.Int32)"
);
pub const ABI_d5ea7429a468: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0x95, 0x5c, 0xb3, 0xf1, 0x2e, 0x50, 0x37, 0x96, 0x1c, 0xcf, 0x01, 0x63, 0xf8, 0xd5, 0x55, 0xe3, 0x22, 0x74,
  0x8c, 0x71, 0xd1, 0xa3, 0x2e, 0x7f, 0xb9, 0x0a, 0x60, 0x7a, 0xd5, 0x49, 0x3f
]);
pub const SPEC_d5ea7429a468: BindingSpec = BindingSpec::new(
  ID_d5ea7429a468,
  BindingKind::Direct,
  ABI_d5ea7429a468,
  super::layouts_012::Layout_2aaf9e45c9c2
);
impl Binding for Binding_d5ea7429a468 {
  const SPEC: BindingSpec = SPEC_d5ea7429a468;
}

pub struct Binding_5cc0a7f40e9e;
pub const ID_5cc0a7f40e9e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonChatLog",
  "ChangeTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonChatLog.ChangeTab(System.Int32)"
);
pub const ABI_5cc0a7f40e9e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x44, 0xc8, 0x19, 0xbc, 0x84, 0x47, 0xf8, 0xf3, 0x04, 0xa5, 0xf2, 0xea, 0xce, 0x09, 0x9c, 0xbe, 0x26, 0xff,
  0x3f, 0x10, 0x58, 0x82, 0x8c, 0x3f, 0x76, 0x0b, 0xb4, 0x72, 0x0c, 0x14, 0xac
]);
pub const SPEC_5cc0a7f40e9e: BindingSpec = BindingSpec::new(
  ID_5cc0a7f40e9e,
  BindingKind::Direct,
  ABI_5cc0a7f40e9e,
  super::layouts_012::Layout_369d3c2bc30b
);
impl Binding for Binding_5cc0a7f40e9e {
  const SPEC: BindingSpec = SPEC_5cc0a7f40e9e;
}

pub struct Binding_5996c0ac53d1;
pub const ID_5996c0ac53d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonChatLog",
  "IsZoomed",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonChatLog.IsZoomed~System.Boolean"
);
pub const ABI_5996c0ac53d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xc3, 0x7e, 0xfd, 0xc0, 0x20, 0x3e, 0xd9, 0x80, 0xe4, 0x5f, 0x5e, 0x20, 0xf2, 0x31, 0x79, 0x07, 0x95, 0x1d,
  0xdd, 0xac, 0x2a, 0xfd, 0x77, 0xff, 0x25, 0xcc, 0x81, 0x02, 0x35, 0x50, 0xd4
]);
pub const SPEC_5996c0ac53d1: BindingSpec = BindingSpec::new(
  ID_5996c0ac53d1,
  BindingKind::Direct,
  ABI_5996c0ac53d1,
  super::layouts_012::Layout_369d3c2bc30b
);
impl Binding for Binding_5996c0ac53d1 {
  const SPEC: BindingSpec = SPEC_5996c0ac53d1;
}

pub struct Binding_3c6362ce13de;
pub const ID_3c6362ce13de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonContextMenu",
  "OnMenuSelected",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonContextMenu.OnMenuSelected(System.Int32,System.Byte)~System.Boolean"
);
pub const ABI_3c6362ce13de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x76, 0xef, 0x87, 0x2d, 0x6d, 0x47, 0x2d, 0x9a, 0x0a, 0xb3, 0x37, 0xc6, 0x55, 0x98, 0xd0, 0x8e, 0x3a, 0xc7,
  0x80, 0x77, 0xd9, 0x2d, 0x15, 0x34, 0xb5, 0x56, 0x76, 0xd2, 0x96, 0xc4, 0x9d
]);
pub const SPEC_3c6362ce13de: BindingSpec = BindingSpec::new(
  ID_3c6362ce13de,
  BindingKind::Virtual,
  ABI_3c6362ce13de,
  super::layouts_012::Layout_87d343ef41da
);
impl Binding for Binding_3c6362ce13de {
  const SPEC: BindingSpec = SPEC_3c6362ce13de;
}

pub struct Binding_9b8607513759;
pub const ID_9b8607513759: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonFateProgress",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonFateProgress.SetTab(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*)"
);
pub const ABI_9b8607513759: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0xb1, 0x25, 0xcc, 0xe3, 0x5e, 0x73, 0x30, 0xcb, 0xb7, 0xd3, 0xd9, 0xf5, 0xc7, 0x50, 0xae, 0x6c, 0x81, 0x2d,
  0xc8, 0xf4, 0x64, 0x14, 0x0c, 0xb5, 0x57, 0x3c, 0x65, 0xa7, 0x82, 0x1b, 0xe0
]);
pub const SPEC_9b8607513759: BindingSpec = BindingSpec::new(
  ID_9b8607513759,
  BindingKind::Direct,
  ABI_9b8607513759,
  super::layouts_012::Layout_498f4d00f8c0
);
impl Binding for Binding_9b8607513759 {
  const SPEC: BindingSpec = SPEC_9b8607513759;
}

pub struct Binding_dd9b86187006;
pub const ID_dd9b86187006: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonFlyText",
  "AddFlyText",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonFlyText.AddFlyText(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*,System.UInt32,System.UInt32,System.Int32)"
);
pub const ABI_dd9b86187006: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0xff, 0x11, 0xa6, 0x1f, 0x95, 0xd8, 0xf6, 0x3e, 0xc6, 0xd7, 0x8c, 0x41, 0x95, 0x47, 0xea, 0x82, 0x80, 0x34,
  0x8e, 0xb2, 0x80, 0x79, 0x8b, 0x36, 0x97, 0x9f, 0x42, 0x06, 0x46, 0xbd, 0xb9
]);
pub const SPEC_dd9b86187006: BindingSpec = BindingSpec::new(
  ID_dd9b86187006,
  BindingKind::Direct,
  ABI_dd9b86187006,
  super::layouts_012::Layout_1e88705cf160
);
impl Binding for Binding_dd9b86187006 {
  const SPEC: BindingSpec = SPEC_dd9b86187006;
}

pub struct Binding_5aa7b5b52cbb;
pub const ID_5aa7b5b52cbb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonGSInfoEditDeck",
  "SetSelectedCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonGSInfoEditDeck.SetSelectedCard(System.Int32)"
);
pub const ABI_5aa7b5b52cbb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x3b, 0x67, 0xc8, 0xbb, 0x0c, 0xfd, 0x27, 0x7e, 0x9b, 0x57, 0xd1, 0x8a, 0xcd, 0x40, 0x7b, 0xae, 0xd8, 0x8f,
  0xb0, 0x40, 0xc2, 0x7b, 0xe1, 0x22, 0xfd, 0xa0, 0xf9, 0x07, 0x26, 0x2d, 0xff
]);
pub const SPEC_5aa7b5b52cbb: BindingSpec = BindingSpec::new(
  ID_5aa7b5b52cbb,
  BindingKind::Direct,
  ABI_5aa7b5b52cbb,
  super::layouts_012::Layout_1cd07e0f6558
);
impl Binding for Binding_5aa7b5b52cbb {
  const SPEC: BindingSpec = SPEC_5aa7b5b52cbb;
}

pub struct Binding_31fb2dc7f2d8;
pub const ID_31fb2dc7f2d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonGathering",
  "NotifyQuickGatherState",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonGathering.NotifyQuickGatherState"
);
pub const ABI_31fb2dc7f2d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0xbc, 0x7c, 0x01, 0x3f, 0xca, 0x66, 0xda, 0xcd, 0x2c, 0xc6, 0xe1, 0x99, 0xff, 0x16, 0x9b, 0xeb, 0xe0, 0x31,
  0xf5, 0x8a, 0x51, 0x9a, 0xfc, 0x28, 0x0b, 0xd3, 0x40, 0x1a, 0x5e, 0x4f, 0x69
]);
pub const SPEC_31fb2dc7f2d8: BindingSpec = BindingSpec::new(
  ID_31fb2dc7f2d8,
  BindingKind::Direct,
  ABI_31fb2dc7f2d8,
  super::layouts_012::Layout_9740d65a1997
);
impl Binding for Binding_31fb2dc7f2d8 {
  const SPEC: BindingSpec = SPEC_31fb2dc7f2d8;
}
