#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_d5f3462815a7;
pub const ID_d5f3462815a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObjectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectManager*"
);
pub const ABI_d5f3462815a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0xc7, 0x2e, 0x38, 0x0c, 0x01, 0x18, 0x91, 0xad, 0xc9, 0x43, 0x62, 0xf9, 0xcb, 0xd8, 0xb6, 0x23, 0x97, 0x9f,
  0x02, 0x0b, 0x94, 0x11, 0x4c, 0xfe, 0x35, 0x0a, 0xdb, 0x07, 0xf9, 0xf5, 0xbf
]);
pub const SPEC_d5f3462815a7: BindingSpec = BindingSpec::new(
  ID_d5f3462815a7,
  BindingKind::Static,
  ABI_d5f3462815a7,
  super::layouts_004::Layout_ef9b34617288
);
impl Binding for Binding_d5f3462815a7 {
  const SPEC: BindingSpec = SPEC_d5f3462815a7;
}

pub struct Binding_53af02e9a7e3;
pub const ID_53af02e9a7e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ObjectArrays",
  "GetObjectByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectManager.ObjectArrays.GetObjectByEntityId(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_53af02e9a7e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0xa9, 0xcd, 0x5f, 0xae, 0x5b, 0x16, 0xed, 0x23, 0x94, 0x3f, 0xb9, 0x18, 0xaa, 0x44, 0x73, 0x51, 0x21, 0xf6,
  0x47, 0x0d, 0x0f, 0x13, 0x93, 0x91, 0xba, 0x2f, 0xce, 0xdf, 0x4a, 0x3a, 0x92
]);
pub const SPEC_53af02e9a7e3: BindingSpec = BindingSpec::new(
  ID_53af02e9a7e3,
  BindingKind::Direct,
  ABI_53af02e9a7e3,
  super::layouts_004::Layout_1df534e32f11
);
impl Binding for Binding_53af02e9a7e3 {
  const SPEC: BindingSpec = SPEC_53af02e9a7e3;
}

pub struct Binding_b80e0d1ab00e;
pub const ID_b80e0d1ab00e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GatheringPointObject",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GatheringPointObject.Setup"
);
pub const ABI_b80e0d1ab00e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x40, 0x1c, 0x5c, 0xcf, 0xa2, 0x98, 0xb2, 0x0c, 0xc8, 0x93, 0x28, 0x82, 0x17, 0x39, 0xa0, 0x90, 0xed, 0x4f,
  0xa8, 0x64, 0xe5, 0x79, 0xa7, 0xb5, 0xa3, 0x6d, 0x44, 0x68, 0x77, 0x28, 0x07
]);
pub const SPEC_b80e0d1ab00e: BindingSpec = BindingSpec::new(
  ID_b80e0d1ab00e,
  BindingKind::Direct,
  ABI_b80e0d1ab00e,
  super::layouts_004::Layout_79bf6f7fc7c2
);
impl Binding for Binding_b80e0d1ab00e {
  const SPEC: BindingSpec = SPEC_b80e0d1ab00e;
}

pub struct Binding_77a4af91d28c;
pub const ID_77a4af91d28c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ReactionEventObjectManager",
  "CreateObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ReactionEventObjectManager.CreateObject(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Common.Math.Vector3*,System.Single)~System.Int32"
);
pub const ABI_77a4af91d28c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0xbd, 0xc8, 0x69, 0x7a, 0x65, 0x2f, 0xf2, 0x18, 0x3d, 0x5e, 0x3d, 0xe1, 0x70, 0x4a, 0x71, 0x30, 0xe0, 0x5a,
  0x46, 0xc2, 0xb0, 0x30, 0x49, 0x8c, 0xce, 0xf2, 0x3f, 0x96, 0xb5, 0x75, 0x8d
]);
pub const SPEC_77a4af91d28c: BindingSpec = BindingSpec::new(
  ID_77a4af91d28c,
  BindingKind::Direct,
  ABI_77a4af91d28c,
  super::layouts_004::Layout_ed1b981366bb
);
impl Binding for Binding_77a4af91d28c {
  const SPEC: BindingSpec = SPEC_77a4af91d28c;
}

pub struct Binding_6c919425d89c;
pub const ID_6c919425d89c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ReactionEventObjectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ReactionEventObjectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Object.ReactionEventObjectManager*"
);
pub const ABI_6c919425d89c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x96, 0x30, 0x12, 0xc8, 0x00, 0x6d, 0xa3, 0xda, 0x31, 0x34, 0xa2, 0xee, 0xbe, 0xc6, 0xaf, 0x81, 0x6c, 0xb8,
  0xb2, 0x6d, 0x4a, 0xac, 0x10, 0x59, 0x96, 0x06, 0x68, 0x51, 0x01, 0xe8, 0xd1
]);
pub const SPEC_6c919425d89c: BindingSpec = BindingSpec::new(
  ID_6c919425d89c,
  BindingKind::Static,
  ABI_6c919425d89c,
  super::layouts_004::Layout_ed1b981366bb
);
impl Binding for Binding_6c919425d89c {
  const SPEC: BindingSpec = SPEC_6c919425d89c;
}

pub struct Binding_4973973d2f4c;
pub const ID_4973973d2f4c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "StandObjectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.StandObjectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Object.StandObjectManager*"
);
pub const ABI_4973973d2f4c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x53, 0x44, 0x62, 0x5f, 0xb5, 0x5d, 0xe6, 0x2c, 0x97, 0x72, 0x8b, 0xd1, 0x75, 0x15, 0x9c, 0x3e, 0x4e, 0x1a,
  0x5c, 0xb8, 0x6a, 0x10, 0x15, 0x9c, 0x5e, 0xc9, 0xa2, 0x9b, 0x3b, 0x2c, 0x15
]);
pub const SPEC_4973973d2f4c: BindingSpec = BindingSpec::new(
  ID_4973973d2f4c,
  BindingKind::Static,
  ABI_4973973d2f4c,
  super::layouts_004::Layout_6814a27fa442
);
impl Binding for Binding_4973973d2f4c {
  const SPEC: BindingSpec = SPEC_4973973d2f4c;
}

pub struct Binding_025fd2ba3b62;
pub const ID_025fd2ba3b62: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager*"
);
pub const ABI_025fd2ba3b62: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x0f, 0x57, 0x3f, 0x99, 0xba, 0xd3, 0x58, 0x6a, 0x0c, 0xd4, 0xe4, 0x55, 0xd9, 0x4f, 0x78, 0xe8, 0x8d, 0x45,
  0xf4, 0x75, 0xd3, 0x01, 0xb0, 0x34, 0xea, 0x27, 0x3a, 0x5f, 0xc9, 0x3b, 0xfa
]);
pub const SPEC_025fd2ba3b62: BindingSpec = BindingSpec::new(
  ID_025fd2ba3b62,
  BindingKind::Static,
  ABI_025fd2ba3b62,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_025fd2ba3b62 {
  const SPEC: BindingSpec = SPEC_025fd2ba3b62;
}

pub struct Binding_8861054f285f;
pub const ID_8861054f285f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "IsInRange",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.IsInRange~System.Boolean"
);
pub const ABI_8861054f285f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x66, 0x24, 0xd4, 0x27, 0xdf, 0xf8, 0xd0, 0x9e, 0xa2, 0xd9, 0x9f, 0x15, 0x7b, 0x17, 0x08, 0x40, 0x08, 0xb2,
  0xbb, 0xde, 0xb5, 0xf6, 0xdd, 0x42, 0x9f, 0x26, 0xf2, 0x32, 0x37, 0xe4, 0x3e
]);
pub const SPEC_8861054f285f: BindingSpec = BindingSpec::new(
  ID_8861054f285f,
  BindingKind::Direct,
  ABI_8861054f285f,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_8861054f285f {
  const SPEC: BindingSpec = SPEC_8861054f285f;
}

pub struct Binding_cd171e4414b9;
pub const ID_cd171e4414b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "PlaySample",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.PlaySample(System.UInt16)"
);
pub const ABI_cd171e4414b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x26, 0xb9, 0xcb, 0xec, 0x7c, 0xcd, 0x4a, 0xab, 0x3a, 0x04, 0xa1, 0x7a, 0x1e, 0x0d, 0x35, 0x3a, 0xe2, 0x59,
  0x93, 0x97, 0x83, 0x52, 0x5d, 0x77, 0x3d, 0x98, 0x8b, 0x4c, 0x0d, 0xa8, 0x9c
]);
pub const SPEC_cd171e4414b9: BindingSpec = BindingSpec::new(
  ID_cd171e4414b9,
  BindingKind::Direct,
  ABI_cd171e4414b9,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_cd171e4414b9 {
  const SPEC: BindingSpec = SPEC_cd171e4414b9;
}

pub struct Binding_e35dc8970bc8;
pub const ID_e35dc8970bc8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "PlayTrack",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.PlayTrack(System.UInt16)"
);
pub const ABI_e35dc8970bc8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x83, 0xb4, 0x36, 0xf5, 0x45, 0xce, 0x76, 0x25, 0x99, 0xb6, 0x05, 0x25, 0x4e, 0x9c, 0x15, 0x79, 0x3d, 0xf7,
  0x2f, 0xbf, 0xe2, 0x6e, 0x4a, 0xf3, 0x7f, 0x00, 0x34, 0x34, 0x53, 0x5f, 0x8e
]);
pub const SPEC_e35dc8970bc8: BindingSpec = BindingSpec::new(
  ID_e35dc8970bc8,
  BindingKind::Direct,
  ABI_e35dc8970bc8,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_e35dc8970bc8 {
  const SPEC: BindingSpec = SPEC_e35dc8970bc8;
}

pub struct Binding_ef2865eddb05;
pub const ID_ef2865eddb05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "StopCurrentTrack",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.StopCurrentTrack"
);
pub const ABI_ef2865eddb05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0x6d, 0xc1, 0xab, 0x78, 0xbf, 0x29, 0x46, 0x4f, 0x2a, 0xae, 0xc6, 0xc4, 0x9a, 0x6d, 0x2a, 0x20, 0x0b, 0xb3,
  0xe5, 0xbe, 0x4c, 0xaf, 0xad, 0xca, 0x3a, 0xee, 0x6f, 0x21, 0x42, 0xfd, 0x0f
]);
pub const SPEC_ef2865eddb05: BindingSpec = BindingSpec::new(
  ID_ef2865eddb05,
  BindingKind::Direct,
  ABI_ef2865eddb05,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_ef2865eddb05 {
  const SPEC: BindingSpec = SPEC_ef2865eddb05;
}

pub struct Binding_1b0ed9c6236c;
pub const ID_1b0ed9c6236c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionManager",
  "StopSample",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionManager.StopSample"
);
pub const ABI_1b0ed9c6236c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x04, 0x0a, 0xfd, 0x61, 0x25, 0x9b, 0x00, 0x6b, 0xf7, 0xd1, 0xa9, 0x05, 0x9d, 0x12, 0xda, 0x00, 0x76, 0xfc,
  0x8d, 0x38, 0xbb, 0x1a, 0xed, 0x01, 0xdf, 0x50, 0x78, 0x36, 0xfc, 0x29, 0x20
]);
pub const SPEC_1b0ed9c6236c: BindingSpec = BindingSpec::new(
  ID_1b0ed9c6236c,
  BindingKind::Direct,
  ABI_1b0ed9c6236c,
  super::layouts_004::Layout_14a9d2d8a4db
);
impl Binding for Binding_1b0ed9c6236c {
  const SPEC: BindingSpec = SPEC_1b0ed9c6236c;
}

pub struct Binding_9bdc4d846ba1;
pub const ID_9bdc4d846ba1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "OrchestrionSampleState",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.OrchestrionSampleState.Instance~FFXIVClientStructs.FFXIV.Client.Game.OrchestrionSampleState*"
);
pub const ABI_9bdc4d846ba1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x49, 0x62, 0x82, 0x29, 0x6f, 0x55, 0x2d, 0xe8, 0x27, 0x8b, 0xd6, 0x3b, 0xa2, 0xc2, 0x4f, 0x48, 0x39, 0x9a,
  0x5d, 0x5e, 0xc2, 0x93, 0x5e, 0x83, 0x08, 0x66, 0x60, 0x13, 0xfd, 0x91, 0x86
]);
pub const SPEC_9bdc4d846ba1: BindingSpec = BindingSpec::new(
  ID_9bdc4d846ba1,
  BindingKind::Static,
  ABI_9bdc4d846ba1,
  super::layouts_004::Layout_83a1170669cc
);
impl Binding for Binding_9bdc4d846ba1 {
  const SPEC: BindingSpec = SPEC_9bdc4d846ba1;
}

pub struct Binding_55e5e995f1f7;
pub const ID_55e5e995f1f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestCustomTodoManager",
  "GetProgress",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager.GetProgress(FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoProgress*,System.UInt16,System.Byte)"
);
pub const ABI_55e5e995f1f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x0d, 0x0e, 0x4b, 0x96, 0x19, 0x91, 0xee, 0xbb, 0xaa, 0xbf, 0x4f, 0x2d, 0x54, 0x8f, 0xd7, 0xe8, 0xea, 0x0b,
  0x19, 0x2b, 0x5a, 0xe1, 0xe2, 0xd2, 0xad, 0x51, 0x3e, 0x0e, 0xe8, 0x54, 0xac
]);
pub const SPEC_55e5e995f1f7: BindingSpec = BindingSpec::new(
  ID_55e5e995f1f7,
  BindingKind::Direct,
  ABI_55e5e995f1f7,
  super::layouts_004::Layout_3628ebcd37a4
);
impl Binding for Binding_55e5e995f1f7 {
  const SPEC: BindingSpec = SPEC_55e5e995f1f7;
}

pub struct Binding_19411bec0873;
pub const ID_19411bec0873: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestCustomTodoManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager*"
);
pub const ABI_19411bec0873: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x4d, 0xbc, 0x62, 0xbf, 0xa6, 0x94, 0xf1, 0xe8, 0xdb, 0x03, 0x76, 0xc7, 0x7a, 0x1e, 0xd1, 0xc5, 0x79, 0xd5,
  0x23, 0x1d, 0xf2, 0xbb, 0xac, 0x84, 0x81, 0x0a, 0xa2, 0x82, 0x07, 0xf7, 0x9c
]);
pub const SPEC_19411bec0873: BindingSpec = BindingSpec::new(
  ID_19411bec0873,
  BindingKind::Static,
  ABI_19411bec0873,
  super::layouts_004::Layout_3628ebcd37a4
);
impl Binding for Binding_19411bec0873 {
  const SPEC: BindingSpec = SPEC_19411bec0873;
}

pub struct Binding_e458d974d198;
pub const ID_e458d974d198: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestCustomTodoManager",
  "IsComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestCustomTodoManager.IsComplete(System.UInt16)~System.Boolean"
);
pub const ABI_e458d974d198: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0xc5, 0x7b, 0x05, 0xa3, 0x67, 0xc7, 0xaa, 0x4b, 0xcb, 0xea, 0x7b, 0x7b, 0x73, 0x0b, 0xc5, 0x8a, 0xd7, 0x03,
  0x55, 0xdd, 0x4e, 0x09, 0x83, 0x97, 0xc6, 0xce, 0xed, 0x41, 0x6b, 0x87, 0x08
]);
pub const SPEC_e458d974d198: BindingSpec = BindingSpec::new(
  ID_e458d974d198,
  BindingKind::Direct,
  ABI_e458d974d198,
  super::layouts_004::Layout_3628ebcd37a4
);
impl Binding for Binding_e458d974d198 {
  const SPEC: BindingSpec = SPEC_e458d974d198;
}

pub struct Binding_f50347354aa9;
pub const ID_f50347354aa9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestEffectBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase*"
);
pub const ABI_f50347354aa9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x58, 0x8b, 0xf9, 0xbb, 0xa7, 0x81, 0x70, 0x3f, 0x4f, 0x5e, 0xe7, 0xc0, 0x48, 0x1e, 0x6a, 0x0d, 0xc7, 0x5b,
  0xa6, 0x33, 0x46, 0x8c, 0x2b, 0xbb, 0x6d, 0x63, 0x01, 0x08, 0x54, 0x54, 0x0d
]);
pub const SPEC_f50347354aa9: BindingSpec = BindingSpec::new(
  ID_f50347354aa9,
  BindingKind::Virtual,
  ABI_f50347354aa9,
  super::layouts_004::Layout_ca83427ea54b
);
impl Binding for Binding_f50347354aa9 {
  const SPEC: BindingSpec = SPEC_f50347354aa9;
}

pub struct Binding_6d30c21ebd14;
pub const ID_6d30c21ebd14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestEffectBase",
  "GetLogMessageId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase.GetLogMessageId~System.UInt32"
);
pub const ABI_6d30c21ebd14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x87, 0x23, 0x00, 0x6e, 0x9d, 0xa2, 0x72, 0x90, 0x90, 0x55, 0x28, 0xbc, 0xe7, 0xae, 0xb6, 0xef, 0xf9, 0x96,
  0x4e, 0xba, 0x23, 0xbd, 0xb3, 0x2e, 0x6b, 0xa7, 0xd8, 0x8d, 0x11, 0x1c, 0xfc
]);
pub const SPEC_6d30c21ebd14: BindingSpec = BindingSpec::new(
  ID_6d30c21ebd14,
  BindingKind::Virtual,
  ABI_6d30c21ebd14,
  super::layouts_004::Layout_ca83427ea54b
);
impl Binding for Binding_6d30c21ebd14 {
  const SPEC: BindingSpec = SPEC_6d30c21ebd14;
}

pub struct Binding_51b6857f1617;
pub const ID_51b6857f1617: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestEffectBase",
  "GetResult",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase.GetResult(System.UInt32,System.UInt32,System.UInt16)~System.Int32"
);
pub const ABI_51b6857f1617: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0xa8, 0x0d, 0x1d, 0xaf, 0xf8, 0xbc, 0xa8, 0xc8, 0xdb, 0x3f, 0xe2, 0x2a, 0x1a, 0x01, 0x8b, 0x96, 0x86, 0xee,
  0x5f, 0x4c, 0xe1, 0x6d, 0x65, 0x79, 0x99, 0x3b, 0x12, 0x79, 0x5a, 0xaa, 0xa8
]);
pub const SPEC_51b6857f1617: BindingSpec = BindingSpec::new(
  ID_51b6857f1617,
  BindingKind::Virtual,
  ABI_51b6857f1617,
  super::layouts_004::Layout_ca83427ea54b
);
impl Binding for Binding_51b6857f1617 {
  const SPEC: BindingSpec = SPEC_51b6857f1617;
}

pub struct Binding_deb055d257c7;
pub const ID_deb055d257c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestEffectBase",
  "SuppressLogMessage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestEffectBase.SuppressLogMessage~System.Boolean"
);
pub const ABI_deb055d257c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0xac, 0x05, 0xf6, 0xbe, 0x6b, 0x95, 0x90, 0xad, 0x8d, 0xa4, 0xaf, 0x12, 0xf7, 0x05, 0xfd, 0xab, 0x24, 0x6d,
  0xc5, 0x33, 0xf3, 0x49, 0x48, 0x0d, 0x5c, 0x4d, 0xed, 0xd6, 0xe3, 0xa4, 0x37
]);
pub const SPEC_deb055d257c7: BindingSpec = BindingSpec::new(
  ID_deb055d257c7,
  BindingKind::Virtual,
  ABI_deb055d257c7,
  super::layouts_004::Layout_ca83427ea54b
);
impl Binding for Binding_deb055d257c7 {
  const SPEC: BindingSpec = SPEC_deb055d257c7;
}

pub struct Binding_d3862d053da0;
pub const ID_d3862d053da0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestEffectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestEffectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.QuestEffectManager*"
);
pub const ABI_d3862d053da0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x17, 0x66, 0xab, 0xdf, 0xf6, 0xf4, 0x0f, 0xd8, 0x8d, 0x5c, 0xe7, 0xd5, 0x1c, 0x9c, 0x50, 0x8d, 0xc8, 0x2c,
  0xf4, 0xfd, 0x73, 0x95, 0x1b, 0x40, 0xf5, 0xd3, 0xf7, 0x35, 0xd5, 0xef, 0xfd
]);
pub const SPEC_d3862d053da0: BindingSpec = BindingSpec::new(
  ID_d3862d053da0,
  BindingKind::Static,
  ABI_d3862d053da0,
  super::layouts_004::Layout_7d14f66f434a
);
impl Binding for Binding_d3862d053da0 {
  const SPEC: BindingSpec = SPEC_d3862d053da0;
}

pub struct Binding_38a1da9582c6;
pub const ID_38a1da9582c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "GetBeastTribeAllowance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.GetBeastTribeAllowance~System.UInt32"
);
pub const ABI_38a1da9582c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0xdb, 0x4c, 0xc3, 0xef, 0x33, 0x4a, 0x9f, 0x14, 0xfc, 0x83, 0x3a, 0x99, 0x95, 0x4b, 0x26, 0x4b, 0x9f, 0x14,
  0x99, 0xb2, 0xd6, 0xd0, 0x92, 0xf3, 0x1f, 0x4d, 0x8c, 0x84, 0xe5, 0x37, 0x5c
]);
pub const SPEC_38a1da9582c6: BindingSpec = BindingSpec::new(
  ID_38a1da9582c6,
  BindingKind::Direct,
  ABI_38a1da9582c6,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_38a1da9582c6 {
  const SPEC: BindingSpec = SPEC_38a1da9582c6;
}

pub struct Binding_555058c72522;
pub const ID_555058c72522: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "GetNextLeveAllowancesTimestamp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.GetNextLeveAllowancesTimestamp~System.Int32"
);
pub const ABI_555058c72522: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xd6, 0x54, 0x77, 0xc7, 0x3f, 0x55, 0x0a, 0x4b, 0x16, 0x96, 0xb7, 0x5e, 0x8b, 0x30, 0xb2, 0x27, 0x73, 0x62,
  0x82, 0x73, 0x26, 0xd2, 0xe6, 0xdb, 0xdf, 0x7b, 0x38, 0xb3, 0xbd, 0x47, 0x3f
]);
pub const SPEC_555058c72522: BindingSpec = BindingSpec::new(
  ID_555058c72522,
  BindingKind::Direct,
  ABI_555058c72522,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_555058c72522 {
  const SPEC: BindingSpec = SPEC_555058c72522;
}

pub struct Binding_34a68adcc577;
pub const ID_34a68adcc577: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "GetQuestSequence",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.GetQuestSequence(System.UInt16)~System.Byte"
);
pub const ABI_34a68adcc577: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x48, 0x03, 0xc3, 0xa2, 0x35, 0x5d, 0xe0, 0x5c, 0xaa, 0x5b, 0xc0, 0x56, 0x28, 0x00, 0x99, 0x50, 0x10, 0x68,
  0xa0, 0x71, 0xf3, 0x12, 0x20, 0x44, 0xc8, 0x1f, 0x6c, 0xdc, 0x7e, 0xba, 0xb6
]);
pub const SPEC_34a68adcc577: BindingSpec = BindingSpec::new(
  ID_34a68adcc577,
  BindingKind::Direct,
  ABI_34a68adcc577,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_34a68adcc577 {
  const SPEC: BindingSpec = SPEC_34a68adcc577;
}

pub struct Binding_3c0235a001ef;
pub const ID_3c0235a001ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.QuestManager*"
);
pub const ABI_3c0235a001ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x64, 0xc5, 0x81, 0x33, 0x8f, 0xbe, 0x91, 0x2b, 0x69, 0x0f, 0x9c, 0x2c, 0x0d, 0xe4, 0x6c, 0x15, 0xd1, 0x32,
  0x39, 0x18, 0xcf, 0x6d, 0x0e, 0xfe, 0x07, 0x2a, 0xfd, 0x36, 0x1d, 0x6f, 0x44
]);
pub const SPEC_3c0235a001ef: BindingSpec = BindingSpec::new(
  ID_3c0235a001ef,
  BindingKind::Static,
  ABI_3c0235a001ef,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_3c0235a001ef {
  const SPEC: BindingSpec = SPEC_3c0235a001ef;
}

pub struct Binding_0a4b39cfa3d8;
pub const ID_0a4b39cfa3d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsGatheringItemGathered",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsGatheringItemGathered(System.UInt16)~System.Boolean"
);
pub const ABI_0a4b39cfa3d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0x7f, 0xf7, 0x84, 0xdc, 0x31, 0x08, 0x87, 0xd9, 0x27, 0x0f, 0xfe, 0x01, 0x3d, 0xb1, 0x97, 0xe1, 0xb7, 0x96,
  0x4f, 0x4e, 0xc7, 0xe3, 0x00, 0x42, 0xcc, 0xb2, 0xf7, 0x9f, 0xdd, 0xa4, 0x44
]);
pub const SPEC_0a4b39cfa3d8: BindingSpec = BindingSpec::new(
  ID_0a4b39cfa3d8,
  BindingKind::Direct,
  ABI_0a4b39cfa3d8,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_0a4b39cfa3d8 {
  const SPEC: BindingSpec = SPEC_0a4b39cfa3d8;
}

pub struct Binding_bb8e3a9bd0ea;
pub const ID_bb8e3a9bd0ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsLevequestComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsLevequestComplete(System.UInt16)~System.Boolean"
);
pub const ABI_bb8e3a9bd0ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xd2, 0x86, 0xc1, 0xf6, 0x33, 0xa5, 0x7a, 0x2f, 0x72, 0xba, 0xf8, 0x32, 0xb6, 0xff, 0x57, 0x92, 0xcd, 0x3b,
  0x22, 0xfc, 0x91, 0x46, 0x3d, 0xc4, 0x2d, 0xe6, 0x57, 0x62, 0xd5, 0x26, 0x80
]);
pub const SPEC_bb8e3a9bd0ea: BindingSpec = BindingSpec::new(
  ID_bb8e3a9bd0ea,
  BindingKind::Direct,
  ABI_bb8e3a9bd0ea,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_bb8e3a9bd0ea {
  const SPEC: BindingSpec = SPEC_bb8e3a9bd0ea;
}

pub struct Binding_2c2bd44be899;
pub const ID_2c2bd44be899: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsQuestAccepted",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsQuestAccepted(System.UInt16)~System.Boolean"
);
pub const ABI_2c2bd44be899: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x46, 0x5a, 0x8d, 0xd8, 0xfc, 0xbe, 0x87, 0x95, 0x5d, 0xce, 0xff, 0x3c, 0x7f, 0x9e, 0x9a, 0x46, 0x1e, 0x60,
  0x4a, 0xb4, 0x86, 0x72, 0xb3, 0xf5, 0xa7, 0x45, 0x9a, 0x3d, 0xda, 0x60, 0x04
]);
pub const SPEC_2c2bd44be899: BindingSpec = BindingSpec::new(
  ID_2c2bd44be899,
  BindingKind::Direct,
  ABI_2c2bd44be899,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_2c2bd44be899 {
  const SPEC: BindingSpec = SPEC_2c2bd44be899;
}

pub struct Binding_2ff3c1e7ab43;
pub const ID_2ff3c1e7ab43: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsQuestComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsQuestComplete(System.UInt16)~System.Boolean"
);
pub const ABI_2ff3c1e7ab43: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xe4, 0x2a, 0x2c, 0x13, 0xb0, 0x77, 0x05, 0x7a, 0x41, 0x62, 0xfd, 0xd4, 0xfd, 0x53, 0xda, 0x63, 0x24, 0xcb,
  0x91, 0x91, 0xec, 0x16, 0x87, 0x98, 0x8f, 0x46, 0xf0, 0x41, 0x27, 0xbd, 0x61
]);
pub const SPEC_2ff3c1e7ab43: BindingSpec = BindingSpec::new(
  ID_2ff3c1e7ab43,
  BindingKind::Direct,
  ABI_2ff3c1e7ab43,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_2ff3c1e7ab43 {
  const SPEC: BindingSpec = SPEC_2ff3c1e7ab43;
}

pub struct Binding_7bc1e4d781e6;
pub const ID_7bc1e4d781e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsQuestRepeatFlagSet",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsQuestRepeatFlagSet(System.Byte)~System.Boolean"
);
pub const ABI_7bc1e4d781e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x39, 0xec, 0x46, 0xed, 0x98, 0x76, 0x1e, 0xd9, 0x49, 0xec, 0x0f, 0x7a, 0xae, 0xbf, 0x43, 0x53, 0x55, 0x96,
  0xd4, 0xd8, 0xb0, 0xc0, 0xb5, 0x29, 0x97, 0x96, 0xd9, 0xed, 0xf4, 0xd9, 0x8a
]);
pub const SPEC_7bc1e4d781e6: BindingSpec = BindingSpec::new(
  ID_7bc1e4d781e6,
  BindingKind::Direct,
  ABI_7bc1e4d781e6,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_7bc1e4d781e6 {
  const SPEC: BindingSpec = SPEC_7bc1e4d781e6;
}

pub struct Binding_05d9025f7968;
pub const ID_05d9025f7968: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "QuestManager",
  "IsRecipeComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.QuestManager.IsRecipeComplete(System.UInt32)~System.Boolean"
);
pub const ABI_05d9025f7968: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x59, 0x20, 0x3b, 0x9e, 0xaf, 0x03, 0x0a, 0xa9, 0x3a, 0x93, 0x5a, 0x68, 0x0b, 0xa2, 0x78, 0xdc, 0x16, 0x07,
  0xef, 0xf3, 0x30, 0x22, 0xb0, 0xea, 0x1f, 0xfd, 0x75, 0xdf, 0xb0, 0x69, 0x26
]);
pub const SPEC_05d9025f7968: BindingSpec = BindingSpec::new(
  ID_05d9025f7968,
  BindingKind::Direct,
  ABI_05d9025f7968,
  super::layouts_004::Layout_64760ed38f87
);
impl Binding for Binding_05d9025f7968 {
  const SPEC: BindingSpec = SPEC_05d9025f7968;
}

pub struct Binding_7582e342e25d;
pub const ID_7582e342e25d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "GetAttributesCurrent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.GetAttributesCurrent(FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboAttributeValues*)"
);
pub const ABI_7582e342e25d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0xc7, 0xd5, 0xfc, 0x96, 0x6e, 0xd2, 0x1c, 0x23, 0xe8, 0x17, 0xae, 0xde, 0xad, 0xef, 0x3e, 0x0b, 0x4e, 0x66,
  0x8a, 0xd3, 0xd0, 0xf2, 0xcd, 0x67, 0xbf, 0x82, 0x35, 0x7f, 0xb4, 0x85, 0x48
]);
pub const SPEC_7582e342e25d: BindingSpec = BindingSpec::new(
  ID_7582e342e25d,
  BindingKind::Direct,
  ABI_7582e342e25d,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_7582e342e25d {
  const SPEC: BindingSpec = SPEC_7582e342e25d;
}

pub struct Binding_547da864b578;
pub const ID_547da864b578: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "GetAttributesMaximum",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.GetAttributesMaximum(FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboAttributeValues*)"
);
pub const ABI_547da864b578: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xd2, 0xbd, 0x0d, 0x55, 0x86, 0x51, 0xb9, 0x7d, 0xeb, 0x25, 0x03, 0xda, 0xa0, 0xaa, 0xf0, 0x3e, 0x70, 0xcc,
  0xf9, 0x27, 0x3c, 0xbc, 0x52, 0x94, 0x95, 0x2f, 0x7b, 0x46, 0x4b, 0x15, 0x14
]);
pub const SPEC_547da864b578: BindingSpec = BindingSpec::new(
  ID_547da864b578,
  BindingKind::Direct,
  ABI_547da864b578,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_547da864b578 {
  const SPEC: BindingSpec = SPEC_547da864b578;
}

pub struct Binding_28647b721529;
pub const ID_28647b721529: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "GetAttributesStars",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.GetAttributesStars(FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboAttributeValues*)"
);
pub const ABI_28647b721529: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x90, 0x23, 0x79, 0x21, 0x08, 0x1e, 0x68, 0xb6, 0xa1, 0x70, 0xbc, 0x8a, 0x3f, 0x8a, 0x0e, 0xab, 0xc9, 0x90,
  0xaa, 0x3c, 0x6b, 0xc3, 0x5b, 0xd1, 0xe6, 0x0a, 0x66, 0x3c, 0x44, 0x34, 0x11
]);
pub const SPEC_28647b721529: BindingSpec = BindingSpec::new(
  ID_28647b721529,
  BindingKind::Direct,
  ABI_28647b721529,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_28647b721529 {
  const SPEC: BindingSpec = SPEC_28647b721529;
}

pub struct Binding_8dd5edb9bbb7;
pub const ID_8dd5edb9bbb7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "GetPedigreeLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.GetPedigreeLevel~System.Int32"
);
pub const ABI_8dd5edb9bbb7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0x33, 0x3c, 0xfa, 0x67, 0x42, 0x05, 0x3e, 0x91, 0xf9, 0x16, 0x00, 0xad, 0xc7, 0x61, 0x29, 0xfe, 0xca, 0xbe,
  0x1b, 0xe7, 0xa1, 0xc9, 0x35, 0x4d, 0xf1, 0x31, 0x3e, 0xfa, 0xda, 0x63, 0x22
]);
pub const SPEC_8dd5edb9bbb7: BindingSpec = BindingSpec::new(
  ID_8dd5edb9bbb7,
  BindingKind::Direct,
  ABI_8dd5edb9bbb7,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_8dd5edb9bbb7 {
  const SPEC: BindingSpec = SPEC_8dd5edb9bbb7;
}

pub struct Binding_227129b652c7;
pub const ID_227129b652c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "GetRating",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.GetRating~System.Int32"
);
pub const ABI_227129b652c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0x43, 0x45, 0xba, 0xa9, 0xe4, 0xef, 0x4d, 0xca, 0x19, 0xaa, 0x66, 0x3d, 0x2f, 0x3b, 0xc0, 0xcd, 0x99, 0x0a,
  0xf0, 0x2d, 0x7b, 0xc9, 0x61, 0xd4, 0xc7, 0xb1, 0xc5, 0x8f, 0x07, 0x86, 0xc7
]);
pub const SPEC_227129b652c7: BindingSpec = BindingSpec::new(
  ID_227129b652c7,
  BindingKind::Direct,
  ABI_227129b652c7,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_227129b652c7 {
  const SPEC: BindingSpec = SPEC_227129b652c7;
}

pub struct Binding_cb70fe121662;
pub const ID_cb70fe121662: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RaceChocoboManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.RaceChocoboManager*"
);
pub const ABI_cb70fe121662: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0x97, 0x74, 0x64, 0x63, 0x06, 0xe1, 0x81, 0x7b, 0x88, 0x8b, 0x79, 0x0b, 0xc9, 0x87, 0x7e, 0xba, 0x0e, 0x77,
  0xac, 0x2d, 0xb1, 0x3a, 0xe3, 0xda, 0x63, 0x43, 0x9d, 0x38, 0xa2, 0x34, 0x3d
]);
pub const SPEC_cb70fe121662: BindingSpec = BindingSpec::new(
  ID_cb70fe121662,
  BindingKind::Static,
  ABI_cb70fe121662,
  super::layouts_004::Layout_8fc1455d9c92
);
impl Binding for Binding_cb70fe121662 {
  const SPEC: BindingSpec = SPEC_cb70fe121662;
}

pub struct Binding_e1b0f7c739e7;
pub const ID_e1b0f7c739e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RepairManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RepairManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.RepairManager*"
);
pub const ABI_e1b0f7c739e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x7f, 0x49, 0x39, 0xeb, 0x81, 0x6e, 0x88, 0x14, 0x8c, 0x15, 0xdd, 0x1b, 0x6a, 0x4b, 0x37, 0x7f, 0xaa, 0x21,
  0xab, 0x4b, 0x1e, 0x4a, 0x07, 0xf8, 0x77, 0x62, 0xc4, 0xcd, 0xd3, 0x56, 0xc7
]);
pub const SPEC_e1b0f7c739e7: BindingSpec = BindingSpec::new(
  ID_e1b0f7c739e7,
  BindingKind::Static,
  ABI_e1b0f7c739e7,
  super::layouts_004::Layout_4e90c75401ff
);
impl Binding for Binding_e1b0f7c739e7 {
  const SPEC: BindingSpec = SPEC_e1b0f7c739e7;
}

pub struct Binding_9a79f5b54c1b;
pub const ID_9a79f5b54c1b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RepairManager",
  "RepairAllItems",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RepairManager.RepairAllItems(System.Boolean,System.Int32,System.Byte)~System.Boolean"
);
pub const ABI_9a79f5b54c1b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xcf, 0x22, 0x88, 0xbb, 0x7c, 0x6f, 0x93, 0xc3, 0xf1, 0x3a, 0x75, 0x66, 0x2a, 0xa1, 0xd1, 0xdf, 0x3d, 0x10,
  0xe9, 0x5e, 0x2a, 0x29, 0x0c, 0xb9, 0x27, 0xe2, 0xa2, 0x3d, 0x2b, 0xa8, 0x6e
]);
pub const SPEC_9a79f5b54c1b: BindingSpec = BindingSpec::new(
  ID_9a79f5b54c1b,
  BindingKind::Direct,
  ABI_9a79f5b54c1b,
  super::layouts_004::Layout_4e90c75401ff
);
impl Binding for Binding_9a79f5b54c1b {
  const SPEC: BindingSpec = SPEC_9a79f5b54c1b;
}

pub struct Binding_ca5567d35e40;
pub const ID_ca5567d35e40: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RepairManager",
  "RepairEquipped",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RepairManager.RepairEquipped(System.Int32,System.Boolean,System.Byte)~System.Boolean"
);
pub const ABI_ca5567d35e40: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xfa, 0x57, 0xbf, 0x4a, 0xd8, 0xee, 0x12, 0x0f, 0x14, 0xf0, 0x3b, 0x4c, 0x3a, 0xa7, 0x50, 0x7f, 0x7a, 0x0f,
  0x33, 0x09, 0x8b, 0x6d, 0xfe, 0x69, 0x74, 0x03, 0xee, 0x25, 0x3f, 0xf1, 0xd4
]);
pub const SPEC_ca5567d35e40: BindingSpec = BindingSpec::new(
  ID_ca5567d35e40,
  BindingKind::Direct,
  ABI_ca5567d35e40,
  super::layouts_004::Layout_4e90c75401ff
);
impl Binding for Binding_ca5567d35e40 {
  const SPEC: BindingSpec = SPEC_ca5567d35e40;
}

pub struct Binding_696b58970f5a;
pub const ID_696b58970f5a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RetainerManager",
  "GetActiveRetainer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.GetActiveRetainer~FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.Retainer*"
);
pub const ABI_696b58970f5a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0x16, 0x2a, 0xe7, 0x89, 0x77, 0x57, 0xe7, 0x30, 0x06, 0xe0, 0x3b, 0xe0, 0x41, 0x37, 0x0e, 0x49, 0x41, 0x96,
  0x6a, 0x4c, 0xa5, 0x9c, 0x98, 0xac, 0x8f, 0x39, 0xf2, 0xfb, 0xc9, 0xbf, 0x24
]);
pub const SPEC_696b58970f5a: BindingSpec = BindingSpec::new(
  ID_696b58970f5a,
  BindingKind::Direct,
  ABI_696b58970f5a,
  super::layouts_004::Layout_7333e0af9712
);
impl Binding for Binding_696b58970f5a {
  const SPEC: BindingSpec = SPEC_696b58970f5a;
}

pub struct Binding_ca408698751b;
pub const ID_ca408698751b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RetainerManager",
  "GetRetainerBySortedIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.GetRetainerBySortedIndex(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.Retainer*"
);
pub const ABI_ca408698751b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0xc0, 0x06, 0x74, 0xdb, 0x47, 0x42, 0x8f, 0x79, 0xe2, 0x8f, 0x0c, 0x8d, 0xed, 0x10, 0x7e, 0x7e, 0x0c, 0xc6,
  0x0e, 0x44, 0xa8, 0x8e, 0x34, 0xc8, 0xe7, 0xb4, 0x70, 0x61, 0xca, 0x5a, 0x82
]);
pub const SPEC_ca408698751b: BindingSpec = BindingSpec::new(
  ID_ca408698751b,
  BindingKind::Direct,
  ABI_ca408698751b,
  super::layouts_004::Layout_7333e0af9712
);
impl Binding for Binding_ca408698751b {
  const SPEC: BindingSpec = SPEC_ca408698751b;
}

pub struct Binding_9407107aba27;
pub const ID_9407107aba27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RetainerManager",
  "GetRetainerCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.GetRetainerCount~System.Byte"
);
pub const ABI_9407107aba27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x0b, 0xd1, 0x65, 0x16, 0x22, 0x2b, 0x07, 0x5d, 0xf4, 0x83, 0xbf, 0xce, 0x00, 0x4c, 0xb7, 0x39, 0xa7, 0x36,
  0xdb, 0x50, 0xaf, 0x84, 0xc8, 0xa2, 0x85, 0xf6, 0x74, 0x06, 0xae, 0x6d, 0x9a
]);
pub const SPEC_9407107aba27: BindingSpec = BindingSpec::new(
  ID_9407107aba27,
  BindingKind::Direct,
  ABI_9407107aba27,
  super::layouts_004::Layout_7333e0af9712
);
impl Binding for Binding_9407107aba27 {
  const SPEC: BindingSpec = SPEC_9407107aba27;
}

pub struct Binding_ad4355029b71;
pub const ID_ad4355029b71: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RetainerManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.RetainerManager*"
);
pub const ABI_ad4355029b71: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xee, 0xf5, 0x32, 0x9a, 0xfe, 0x54, 0xa3, 0xa1, 0xf2, 0x12, 0x54, 0x8d, 0x43, 0x53, 0x6d, 0x9a, 0xbb, 0x02,
  0xd7, 0xa4, 0x07, 0x38, 0x8b, 0xb5, 0xe7, 0x8e, 0x99, 0x0b, 0x68, 0xa3, 0x33
]);
pub const SPEC_ad4355029b71: BindingSpec = BindingSpec::new(
  ID_ad4355029b71,
  BindingKind::Static,
  ABI_ad4355029b71,
  super::layouts_004::Layout_7333e0af9712
);
impl Binding for Binding_ad4355029b71 {
  const SPEC: BindingSpec = SPEC_ad4355029b71;
}

pub struct Binding_bf0381190a12;
pub const ID_bf0381190a12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "RetainerManager",
  "RequestVenturesTimers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.RetainerManager.RequestVenturesTimers(System.IntPtr)"
);
pub const ABI_bf0381190a12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x2e, 0x79, 0x34, 0x3a, 0x6c, 0xaf, 0xa1, 0x1c, 0xa8, 0x58, 0xa4, 0x99, 0xc8, 0x11, 0x42, 0xfe, 0x5b, 0x23,
  0xdb, 0xd4, 0xe9, 0xd4, 0xdc, 0xa9, 0x4d, 0x76, 0xc8, 0xca, 0x9f, 0x10, 0x53
]);
pub const SPEC_bf0381190a12: BindingSpec = BindingSpec::new(
  ID_bf0381190a12,
  BindingKind::Direct,
  ABI_bf0381190a12,
  super::layouts_004::Layout_7333e0af9712
);
impl Binding for Binding_bf0381190a12 {
  const SPEC: BindingSpec = SPEC_bf0381190a12;
}

pub struct Binding_9aa4d4ed02b5;
pub const ID_9aa4d4ed02b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SatisfactionSupplyManager",
  "GetResetTimestamp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SatisfactionSupplyManager.GetResetTimestamp~System.Int32"
);
pub const ABI_9aa4d4ed02b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xc1, 0x0c, 0xe9, 0xbb, 0x8b, 0xf7, 0x81, 0xd1, 0xb9, 0x73, 0xcf, 0x1a, 0x43, 0xc7, 0xf9, 0x33, 0x3f, 0x0f,
  0x80, 0x50, 0x61, 0xc3, 0xf4, 0x51, 0x2d, 0x9c, 0x5b, 0xd4, 0xcd, 0x6e, 0x3f
]);
pub const SPEC_9aa4d4ed02b5: BindingSpec = BindingSpec::new(
  ID_9aa4d4ed02b5,
  BindingKind::Direct,
  ABI_9aa4d4ed02b5,
  super::layouts_004::Layout_0931aa2304c6
);
impl Binding for Binding_9aa4d4ed02b5 {
  const SPEC: BindingSpec = SPEC_9aa4d4ed02b5;
}

pub struct Binding_753ea74b28e2;
pub const ID_753ea74b28e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SatisfactionSupplyManager",
  "GetUsedAllowances",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SatisfactionSupplyManager.GetUsedAllowances~System.Int32"
);
pub const ABI_753ea74b28e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x56, 0xf7, 0x95, 0xbc, 0x3a, 0xeb, 0x3d, 0x25, 0x7e, 0x60, 0xbc, 0x83, 0x81, 0x5b, 0x96, 0x08, 0xae, 0x3e,
  0x4b, 0x7b, 0xe0, 0x5b, 0x03, 0x34, 0x76, 0x12, 0xd5, 0x38, 0x4e, 0xc2, 0xd3
]);
pub const SPEC_753ea74b28e2: BindingSpec = BindingSpec::new(
  ID_753ea74b28e2,
  BindingKind::Direct,
  ABI_753ea74b28e2,
  super::layouts_004::Layout_0931aa2304c6
);
impl Binding for Binding_753ea74b28e2 {
  const SPEC: BindingSpec = SPEC_753ea74b28e2;
}

pub struct Binding_b4257413e5b5;
pub const ID_b4257413e5b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SatisfactionSupplyManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SatisfactionSupplyManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.SatisfactionSupplyManager*"
);
pub const ABI_b4257413e5b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x11, 0x1e, 0x51, 0xee, 0x83, 0xbf, 0x0c, 0x8b, 0x0c, 0xa7, 0x4f, 0xfa, 0xd7, 0x86, 0xa2, 0x9d, 0x40, 0xe3,
  0xc0, 0x80, 0x4a, 0x1a, 0x23, 0x7a, 0xdd, 0x93, 0xae, 0xda, 0x6b, 0x6f, 0x56
]);
pub const SPEC_b4257413e5b5: BindingSpec = BindingSpec::new(
  ID_b4257413e5b5,
  BindingKind::Static,
  ABI_b4257413e5b5,
  super::layouts_004::Layout_0931aa2304c6
);
impl Binding for Binding_b4257413e5b5 {
  const SPEC: BindingSpec = SPEC_b4257413e5b5;
}

pub struct Binding_f158b13b5e2b;
pub const ID_f158b13b5e2b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SavedAppearanceManager",
  "GetSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager.GetSlot(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceSlot*"
);
pub const ABI_f158b13b5e2b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0x93, 0x06, 0x70, 0x9b, 0x59, 0xc8, 0x53, 0x4f, 0x24, 0x09, 0x13, 0x71, 0x92, 0x39, 0x24, 0x8a, 0xf7, 0x35,
  0xa9, 0xac, 0xd8, 0x46, 0xe4, 0x5e, 0xc3, 0x72, 0xf4, 0xe0, 0x6a, 0xf2, 0x4e
]);
pub const SPEC_f158b13b5e2b: BindingSpec = BindingSpec::new(
  ID_f158b13b5e2b,
  BindingKind::Virtual,
  ABI_f158b13b5e2b,
  super::layouts_004::Layout_5a396a35a279
);
impl Binding for Binding_f158b13b5e2b {
  const SPEC: BindingSpec = SPEC_f158b13b5e2b;
}

pub struct Binding_bb2216899a83;
pub const ID_bb2216899a83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SavedAppearanceManager",
  "GetSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager.GetSlotCount~System.UInt32"
);
pub const ABI_bb2216899a83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x3a, 0x65, 0xc9, 0x88, 0xab, 0xb1, 0x28, 0xac, 0xae, 0x9b, 0x4a, 0xa6, 0x6c, 0x6e, 0x5c, 0x3c, 0x99, 0x3f,
  0xb8, 0x53, 0xcc, 0x73, 0xb9, 0x59, 0xa9, 0x78, 0x92, 0x23, 0x9e, 0x9e, 0x90
]);
pub const SPEC_bb2216899a83: BindingSpec = BindingSpec::new(
  ID_bb2216899a83,
  BindingKind::Virtual,
  ABI_bb2216899a83,
  super::layouts_004::Layout_5a396a35a279
);
impl Binding for Binding_bb2216899a83 {
  const SPEC: BindingSpec = SPEC_bb2216899a83;
}
