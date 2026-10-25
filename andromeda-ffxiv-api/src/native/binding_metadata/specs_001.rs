#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_a4aa2020476e;
pub const ID_a4aa2020476e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "UpdateState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.UpdateState"
);
pub const ABI_a4aa2020476e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xe2, 0x76, 0xe7, 0xd7, 0x99, 0xff, 0x76, 0x4d, 0x96, 0xc7, 0x81, 0xe2, 0xfe, 0x18, 0x01, 0xbb, 0x45, 0x79,
  0x8b, 0x0d, 0xf4, 0xa6, 0x34, 0xf5, 0xf9, 0x43, 0x7f, 0xa6, 0x04, 0x35, 0x17
]);
pub const SPEC_a4aa2020476e: BindingSpec = BindingSpec::new(
  ID_a4aa2020476e,
  BindingKind::Virtual,
  ABI_a4aa2020476e,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_a4aa2020476e {
  const SPEC: BindingSpec = SPEC_a4aa2020476e;
}

pub struct Binding_6902abffb848;
pub const ID_6902abffb848: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "ActionEffectHandler",
  "Receive",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.ActionEffectHandler.Receive(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.Numerics.Vector3*,FFXIVClientStructs.FFXIV.Client.Game.Character.ActionEffectHandler.Header*,FFXIVClientStructs.FFXIV.Client.Game.Character.ActionEffectHandler.TargetEffects*,FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectId*)"
);
pub const ABI_6902abffb848: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0x7f, 0x8d, 0x46, 0x6b, 0xbf, 0xff, 0xbb, 0xef, 0xb2, 0x4d, 0x8b, 0xe3, 0x06, 0xe1, 0xb3, 0x7b, 0x5c, 0x6a,
  0xcf, 0xbb, 0x81, 0x53, 0x33, 0x0f, 0x25, 0x94, 0x25, 0x5e, 0x6b, 0xf5, 0x0e
]);
pub const SPEC_6902abffb848: BindingSpec = BindingSpec::new(
  ID_6902abffb848,
  BindingKind::Direct,
  ABI_6902abffb848,
  super::layouts_000::Layout_94692a1887fd
);
impl Binding for Binding_6902abffb848 {
  const SPEC: BindingSpec = SPEC_6902abffb848;
}

pub struct Binding_662ba1f4bd6d;
pub const ID_662ba1f4bd6d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "BattleChara",
  "RidePillion",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara.RidePillion(System.UInt32)"
);
pub const ABI_662ba1f4bd6d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x26, 0x4f, 0x33, 0xa1, 0x74, 0xe2, 0xc1, 0x90, 0xc4, 0xbf, 0x59, 0x03, 0xfe, 0xba, 0x41, 0x66, 0xe9, 0xc1,
  0x2a, 0x3a, 0xe6, 0xea, 0x6f, 0xb3, 0x1d, 0x1b, 0x39, 0x9f, 0xe1, 0xc0, 0x60
]);
pub const SPEC_662ba1f4bd6d: BindingSpec = BindingSpec::new(
  ID_662ba1f4bd6d,
  BindingKind::Direct,
  ABI_662ba1f4bd6d,
  super::layouts_000::Layout_bfd0333fea6e
);
impl Binding for Binding_662ba1f4bd6d {
  const SPEC: BindingSpec = SPEC_662ba1f4bd6d;
}

pub struct Binding_2050a71a1296;
pub const ID_2050a71a1296: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetActionEffectHandler",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetActionEffectHandler~FFXIVClientStructs.FFXIV.Client.Game.Character.ActionEffectHandler*"
);
pub const ABI_2050a71a1296: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x77, 0x87, 0x61, 0x85, 0x7d, 0x75, 0xc9, 0x0a, 0x85, 0x72, 0xb6, 0x08, 0x8a, 0x64, 0x85, 0x7f, 0xcf, 0xa8,
  0x0f, 0x8e, 0xff, 0x66, 0x8f, 0x9e, 0x33, 0x4f, 0x73, 0x8f, 0x80, 0x71, 0x4b
]);
pub const SPEC_2050a71a1296: BindingSpec = BindingSpec::new(
  ID_2050a71a1296,
  BindingKind::Virtual,
  ABI_2050a71a1296,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_2050a71a1296 {
  const SPEC: BindingSpec = SPEC_2050a71a1296;
}

pub struct Binding_7fb331a06148;
pub const ID_7fb331a06148: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetCastInfo2",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetCastInfo2~FFXIVClientStructs.FFXIV.Client.Game.Character.CastInfo*"
);
pub const ABI_7fb331a06148: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0x8e, 0x10, 0x96, 0x22, 0x3d, 0xf0, 0x73, 0x2d, 0x14, 0x1f, 0xdb, 0x6a, 0x8c, 0xe0, 0x09, 0xc1, 0x17, 0xd6,
  0xbc, 0xf8, 0xb9, 0x4e, 0xdb, 0x0d, 0x8f, 0x97, 0x16, 0x79, 0x48, 0xd4, 0x8f
]);
pub const SPEC_7fb331a06148: BindingSpec = BindingSpec::new(
  ID_7fb331a06148,
  BindingKind::Virtual,
  ABI_7fb331a06148,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_7fb331a06148 {
  const SPEC: BindingSpec = SPEC_7fb331a06148;
}

pub struct Binding_223a2652f056;
pub const ID_223a2652f056: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetCastInfo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetCastInfo~FFXIVClientStructs.FFXIV.Client.Game.Character.CastInfo*"
);
pub const ABI_223a2652f056: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0x11, 0xbb, 0x53, 0x5b, 0x71, 0x7d, 0x63, 0x69, 0x32, 0x6f, 0x8e, 0xaf, 0x3c, 0x80, 0xf2, 0xc4, 0x53, 0x91,
  0x90, 0x22, 0x62, 0x9c, 0xbf, 0x01, 0x86, 0x05, 0x3a, 0x04, 0x4d, 0xa0, 0x89
]);
pub const SPEC_223a2652f056: BindingSpec = BindingSpec::new(
  ID_223a2652f056,
  BindingKind::Virtual,
  ABI_223a2652f056,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_223a2652f056 {
  const SPEC: BindingSpec = SPEC_223a2652f056;
}

pub struct Binding_6d033ec0865c;
pub const ID_6d033ec0865c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetForayInfo2",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetForayInfo2~FFXIVClientStructs.FFXIV.Client.Game.Character.ForayInfo*"
);
pub const ABI_6d033ec0865c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0xdb, 0x79, 0x95, 0x81, 0x4a, 0xda, 0x89, 0xed, 0x3d, 0xe3, 0x6f, 0x9b, 0x11, 0xb2, 0xb2, 0xf4, 0x44, 0x3b,
  0xcf, 0x32, 0x2b, 0x1b, 0x38, 0xfb, 0xc7, 0x6b, 0xed, 0x62, 0xe8, 0xfb, 0x57
]);
pub const SPEC_6d033ec0865c: BindingSpec = BindingSpec::new(
  ID_6d033ec0865c,
  BindingKind::Virtual,
  ABI_6d033ec0865c,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_6d033ec0865c {
  const SPEC: BindingSpec = SPEC_6d033ec0865c;
}

pub struct Binding_f0f1cb287737;
pub const ID_f0f1cb287737: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetForayInfo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetForayInfo~FFXIVClientStructs.FFXIV.Client.Game.Character.ForayInfo*"
);
pub const ABI_f0f1cb287737: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0xe3, 0x39, 0x39, 0x37, 0x56, 0x09, 0xe9, 0x48, 0xdb, 0x1e, 0xbc, 0xe5, 0x32, 0x3f, 0x74, 0xaf, 0xc5, 0x98,
  0xf1, 0x14, 0xf8, 0x8e, 0x48, 0x49, 0xcb, 0xbb, 0xb1, 0x35, 0xda, 0xe9, 0xad
]);
pub const SPEC_f0f1cb287737: BindingSpec = BindingSpec::new(
  ID_f0f1cb287737,
  BindingKind::Virtual,
  ABI_f0f1cb287737,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_f0f1cb287737 {
  const SPEC: BindingSpec = SPEC_f0f1cb287737;
}

pub struct Binding_3371ce315e7a;
pub const ID_3371ce315e7a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetParentCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetParentCharacter~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_3371ce315e7a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x28, 0x0b, 0xc1, 0x2f, 0x63, 0x7e, 0x5d, 0x9c, 0x7d, 0xca, 0x16, 0xc1, 0x17, 0xf2, 0xf0, 0x27, 0x6b, 0xe5,
  0x81, 0x10, 0x16, 0xa9, 0xf6, 0xa7, 0xac, 0xf8, 0x26, 0x0b, 0x0f, 0x7f, 0x9f
]);
pub const SPEC_3371ce315e7a: BindingSpec = BindingSpec::new(
  ID_3371ce315e7a,
  BindingKind::Direct,
  ABI_3371ce315e7a,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_3371ce315e7a {
  const SPEC: BindingSpec = SPEC_3371ce315e7a;
}

pub struct Binding_389b3bc49bf2;
pub const ID_389b3bc49bf2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetScreenLogManager",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetScreenLogManager~FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLogEntry}*"
);
pub const ABI_389b3bc49bf2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0xf8, 0xf9, 0x86, 0x7e, 0x3f, 0x94, 0xf2, 0xe4, 0xa6, 0xc8, 0x72, 0x99, 0x41, 0x13, 0x28, 0x19, 0x01, 0x2e,
  0x66, 0xce, 0xee, 0xd5, 0x9c, 0xf6, 0xb9, 0x42, 0xb1, 0xd9, 0xb2, 0xa1, 0x4a
]);
pub const SPEC_389b3bc49bf2: BindingSpec = BindingSpec::new(
  ID_389b3bc49bf2,
  BindingKind::Virtual,
  ABI_389b3bc49bf2,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_389b3bc49bf2 {
  const SPEC: BindingSpec = SPEC_389b3bc49bf2;
}

pub struct Binding_fd93c62393ce;
pub const ID_fd93c62393ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetStatusManager2",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetStatusManager2~FFXIVClientStructs.FFXIV.Client.Game.StatusManager*"
);
pub const ABI_fd93c62393ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x8d, 0x56, 0xe9, 0xb7, 0x13, 0x2c, 0x5b, 0x41, 0xf8, 0x1a, 0x32, 0x49, 0x58, 0x14, 0xe5, 0x84, 0xd4, 0x65,
  0x2d, 0x1d, 0x0e, 0xdb, 0x39, 0x76, 0xa6, 0x9e, 0x21, 0x75, 0xf6, 0x86, 0xfc
]);
pub const SPEC_fd93c62393ce: BindingSpec = BindingSpec::new(
  ID_fd93c62393ce,
  BindingKind::Virtual,
  ABI_fd93c62393ce,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_fd93c62393ce {
  const SPEC: BindingSpec = SPEC_fd93c62393ce;
}

pub struct Binding_5c4d2bfe670d;
pub const ID_5c4d2bfe670d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "GetStatusManager",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.GetStatusManager~FFXIVClientStructs.FFXIV.Client.Game.StatusManager*"
);
pub const ABI_5c4d2bfe670d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0xf6, 0x9a, 0x5e, 0x65, 0x5c, 0x68, 0x59, 0xa5, 0xd7, 0x57, 0xdd, 0xf5, 0xee, 0x44, 0x05, 0x3f, 0x86, 0x20,
  0x90, 0xe7, 0x95, 0x61, 0xda, 0xae, 0xe0, 0x6e, 0x3d, 0x1e, 0xd5, 0x0e, 0x8f
]);
pub const SPEC_5c4d2bfe670d: BindingSpec = BindingSpec::new(
  ID_5c4d2bfe670d,
  BindingKind::Virtual,
  ABI_5c4d2bfe670d,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_5c4d2bfe670d {
  const SPEC: BindingSpec = SPEC_5c4d2bfe670d;
}

pub struct Binding_a7b0a2463129;
pub const ID_a7b0a2463129: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "HasStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.HasStatus(System.UInt32)~System.Boolean"
);
pub const ABI_a7b0a2463129: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xb1, 0x16, 0xfe, 0xc9, 0x1d, 0x9e, 0x9e, 0xf3, 0x4c, 0xe6, 0x4b, 0x52, 0xc5, 0x88, 0x85, 0x65, 0xe5, 0xb9,
  0xfb, 0x9a, 0xb4, 0x9e, 0xd3, 0x9a, 0xd3, 0xa4, 0xd3, 0xd8, 0x42, 0x6f, 0x18
]);
pub const SPEC_a7b0a2463129: BindingSpec = BindingSpec::new(
  ID_a7b0a2463129,
  BindingKind::Direct,
  ABI_a7b0a2463129,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_a7b0a2463129 {
  const SPEC: BindingSpec = SPEC_a7b0a2463129;
}

pub struct Binding_6d7964f281a7;
pub const ID_6d7964f281a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "IsInPvP",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.IsInPvP~System.Boolean"
);
pub const ABI_6d7964f281a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x3d, 0xbb, 0x35, 0x43, 0xe4, 0xf7, 0xb1, 0xa2, 0x23, 0xd6, 0x44, 0x68, 0x2f, 0x64, 0xf2, 0x20, 0xc2, 0xe9,
  0x97, 0xb2, 0x54, 0xf8, 0x56, 0xf0, 0x75, 0xbf, 0xc6, 0xe7, 0xae, 0xb2, 0x80
]);
pub const SPEC_6d7964f281a7: BindingSpec = BindingSpec::new(
  ID_6d7964f281a7,
  BindingKind::Direct,
  ABI_6d7964f281a7,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_6d7964f281a7 {
  const SPEC: BindingSpec = SPEC_6d7964f281a7;
}

pub struct Binding_8de216b1d139;
pub const ID_8de216b1d139: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "IsJumping",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.IsJumping~System.Boolean"
);
pub const ABI_8de216b1d139: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0x46, 0x89, 0xb8, 0x62, 0xd6, 0x77, 0x17, 0x2e, 0xcd, 0xc1, 0x21, 0xb1, 0xa7, 0xe7, 0xfa, 0xc6, 0x8e, 0xd8,
  0x5c, 0xeb, 0xa3, 0x50, 0x47, 0x72, 0xf4, 0x53, 0x33, 0x37, 0xbd, 0x22, 0x77
]);
pub const SPEC_8de216b1d139: BindingSpec = BindingSpec::new(
  ID_8de216b1d139,
  BindingKind::Direct,
  ABI_8de216b1d139,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_8de216b1d139 {
  const SPEC: BindingSpec = SPEC_8de216b1d139;
}

pub struct Binding_42a4d1887fb1;
pub const ID_42a4d1887fb1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "IsTraveler",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.IsTraveler~System.Boolean"
);
pub const ABI_42a4d1887fb1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0xf5, 0x42, 0x8f, 0x43, 0x76, 0x30, 0x1a, 0xf1, 0xae, 0x0b, 0x68, 0x9b, 0x27, 0x09, 0xe5, 0xf4, 0xb2, 0x29,
  0xf2, 0xf6, 0x04, 0x7a, 0xe2, 0x4b, 0x3f, 0x82, 0x19, 0x4a, 0x4d, 0x2e, 0xc1
]);
pub const SPEC_42a4d1887fb1: BindingSpec = BindingSpec::new(
  ID_42a4d1887fb1,
  BindingKind::Direct,
  ABI_42a4d1887fb1,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_42a4d1887fb1 {
  const SPEC: BindingSpec = SPEC_42a4d1887fb1;
}

pub struct Binding_be2c063603cc;
pub const ID_be2c063603cc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "IsVoyager",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.IsVoyager~System.Boolean"
);
pub const ABI_be2c063603cc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xb7, 0x66, 0x01, 0xdf, 0xf2, 0x87, 0x2f, 0x6e, 0x71, 0x87, 0xcb, 0xb9, 0x4a, 0x44, 0x0a, 0x25, 0xa8, 0x17,
  0xe1, 0xe7, 0x9c, 0x1a, 0x3c, 0xdc, 0x2d, 0xc2, 0x20, 0xe1, 0x8b, 0x8a, 0x2a
]);
pub const SPEC_be2c063603cc: BindingSpec = BindingSpec::new(
  ID_be2c063603cc,
  BindingKind::Direct,
  ABI_be2c063603cc,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_be2c063603cc {
  const SPEC: BindingSpec = SPEC_be2c063603cc;
}

pub struct Binding_09dd38439c9e;
pub const ID_09dd38439c9e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "IsWanderer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.IsWanderer~System.Boolean"
);
pub const ABI_09dd38439c9e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3c, 0x0b, 0x78, 0xd7, 0x0e, 0x3c, 0x11, 0xac, 0x25, 0x9f, 0x88, 0xce, 0x22, 0xdb, 0xd9, 0x0d, 0xfc, 0x15, 0xf2,
  0x7a, 0xe0, 0x3a, 0x7b, 0x54, 0x62, 0x4b, 0x37, 0xbd, 0xda, 0xa4, 0x87, 0xff
]);
pub const SPEC_09dd38439c9e: BindingSpec = BindingSpec::new(
  ID_09dd38439c9e,
  BindingKind::Direct,
  ABI_09dd38439c9e,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_09dd38439c9e {
  const SPEC: BindingSpec = SPEC_09dd38439c9e;
}

pub struct Binding_714c8c412ecf;
pub const ID_714c8c412ecf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Character",
  "ResolveTargetedEmoteId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Character.ResolveTargetedEmoteId(System.UInt16,FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.PlayEmoteOption*)~System.UInt16"
);
pub const ABI_714c8c412ecf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0x9a, 0x4c, 0x16, 0x6f, 0x3a, 0x52, 0x1a, 0x5f, 0xe8, 0xcb, 0xe0, 0x23, 0x79, 0x44, 0x7d, 0x99, 0xbb, 0xcf,
  0x96, 0x7b, 0x4b, 0x57, 0xb0, 0xd8, 0x64, 0xa9, 0x9a, 0x65, 0xd3, 0x66, 0xd3
]);
pub const SPEC_714c8c412ecf: BindingSpec = BindingSpec::new(
  ID_714c8c412ecf,
  BindingKind::Direct,
  ABI_714c8c412ecf,
  super::layouts_000::Layout_7ecf03a9ce4d
);
impl Binding for Binding_714c8c412ecf {
  const SPEC: BindingSpec = SPEC_714c8c412ecf;
}

pub struct Binding_b9588de298c2;
pub const ID_b9588de298c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterData",
  "ClassJobChanged",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData.ClassJobChanged(System.Byte,System.Byte)"
);
pub const ABI_b9588de298c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xf8, 0x8c, 0xf0, 0xd1, 0x70, 0x5f, 0x54, 0xb8, 0x38, 0x67, 0xcf, 0x3d, 0x68, 0xdc, 0x24, 0x85, 0xf2, 0x64,
  0xff, 0x11, 0x7c, 0x36, 0xd4, 0xc0, 0x74, 0x0e, 0x5c, 0x93, 0xcb, 0xf7, 0xe2
]);
pub const SPEC_b9588de298c2: BindingSpec = BindingSpec::new(
  ID_b9588de298c2,
  BindingKind::Virtual,
  ABI_b9588de298c2,
  super::layouts_000::Layout_a3831b49e37f
);
impl Binding for Binding_b9588de298c2 {
  const SPEC: BindingSpec = SPEC_b9588de298c2;
}

pub struct Binding_89679095c3bf;
pub const ID_89679095c3bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterData",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterData*"
);
pub const ABI_89679095c3bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0x2c, 0x70, 0x5a, 0x50, 0x2b, 0xad, 0x9b, 0xf8, 0xf3, 0x96, 0xbf, 0xde, 0x26, 0x48, 0x1b, 0x03, 0xa6, 0x13,
  0x83, 0x02, 0x19, 0x65, 0xcf, 0x4b, 0x10, 0x62, 0x7d, 0x95, 0x2d, 0x50, 0x4a
]);
pub const SPEC_89679095c3bf: BindingSpec = BindingSpec::new(
  ID_89679095c3bf,
  BindingKind::Virtual,
  ABI_89679095c3bf,
  super::layouts_000::Layout_a3831b49e37f
);
impl Binding for Binding_89679095c3bf {
  const SPEC: BindingSpec = SPEC_89679095c3bf;
}

pub struct Binding_7bdf0d7097fd;
pub const ID_7bdf0d7097fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManager*"
);
pub const ABI_7bdf0d7097fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x24, 0xce, 0x67, 0x48, 0x42, 0xc2, 0xe5, 0x76, 0xa9, 0x09, 0x8c, 0xae, 0x57, 0x2a, 0x8a, 0x6d, 0x3b, 0x09,
  0xce, 0xe6, 0xbe, 0x75, 0xf3, 0xf3, 0x87, 0x57, 0x2f, 0x3e, 0xe3, 0x1d, 0x1a
]);
pub const SPEC_7bdf0d7097fd: BindingSpec = BindingSpec::new(
  ID_7bdf0d7097fd,
  BindingKind::Static,
  ABI_7bdf0d7097fd,
  super::layouts_000::Layout_1bb3d31356e9
);
impl Binding for Binding_7bdf0d7097fd {
  const SPEC: BindingSpec = SPEC_7bdf0d7097fd;
}

pub struct Binding_f2b0d31805ee;
pub const ID_f2b0d31805ee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterManager",
  "LookupBattleCharaByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManager.LookupBattleCharaByEntityId(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*"
);
pub const ABI_f2b0d31805ee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x22, 0x64, 0xa5, 0x28, 0xeb, 0x3a, 0xb4, 0xfc, 0x00, 0xe9, 0x8e, 0xfc, 0x84, 0xcc, 0x6b, 0xfb, 0xcc, 0xb6,
  0x3a, 0x41, 0x11, 0x27, 0x64, 0x10, 0x88, 0x96, 0xfa, 0x5d, 0x21, 0x5e, 0xc8
]);
pub const SPEC_f2b0d31805ee: BindingSpec = BindingSpec::new(
  ID_f2b0d31805ee,
  BindingKind::Direct,
  ABI_f2b0d31805ee,
  super::layouts_000::Layout_1bb3d31356e9
);
impl Binding for Binding_f2b0d31805ee {
  const SPEC: BindingSpec = SPEC_f2b0d31805ee;
}

pub struct Binding_190f6f0badbc;
pub const ID_190f6f0badbc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterManager",
  "LookupBuddyByOwnerObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManager.LookupBuddyByOwnerObject(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*)~FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*"
);
pub const ABI_190f6f0badbc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xea, 0x2d, 0xa7, 0xfd, 0x1e, 0x95, 0x34, 0xf8, 0xb2, 0x89, 0xbf, 0xb1, 0x87, 0x60, 0xbf, 0x87, 0xd2, 0x50,
  0xc8, 0x93, 0xe4, 0xc3, 0x3e, 0xa8, 0xbc, 0x5f, 0x80, 0xd5, 0x5b, 0x51, 0x00
]);
pub const SPEC_190f6f0badbc: BindingSpec = BindingSpec::new(
  ID_190f6f0badbc,
  BindingKind::Direct,
  ABI_190f6f0badbc,
  super::layouts_000::Layout_1bb3d31356e9
);
impl Binding for Binding_190f6f0badbc {
  const SPEC: BindingSpec = SPEC_190f6f0badbc;
}

pub struct Binding_6148e900c904;
pub const ID_6148e900c904: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterManager",
  "LookupPetByOwnerObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManager.LookupPetByOwnerObject(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*)~FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*"
);
pub const ABI_6148e900c904: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0x2a, 0x79, 0xc4, 0xb7, 0x3f, 0x78, 0xde, 0x8a, 0x9e, 0x34, 0x57, 0x5a, 0x81, 0xa1, 0xa4, 0x3e, 0x4a, 0x85,
  0x72, 0x05, 0x15, 0xec, 0xc8, 0x95, 0x70, 0xbe, 0x7e, 0x0a, 0x3e, 0xca, 0xd2
]);
pub const SPEC_6148e900c904: BindingSpec = BindingSpec::new(
  ID_6148e900c904,
  BindingKind::Direct,
  ABI_6148e900c904,
  super::layouts_000::Layout_1bb3d31356e9
);
impl Binding for Binding_6148e900c904 {
  const SPEC: BindingSpec = SPEC_6148e900c904;
}

pub struct Binding_4564ecd13d96;
pub const ID_4564ecd13d96: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterManagerInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManagerInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterManagerInterface*"
);
pub const ABI_4564ecd13d96: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0xf6, 0xab, 0x3c, 0xd5, 0x3c, 0xd9, 0x41, 0x12, 0xfa, 0x55, 0xdd, 0xff, 0x8d, 0xa0, 0xb8, 0x06, 0x8b, 0x09,
  0xf8, 0x8b, 0x8f, 0xea, 0x63, 0xd2, 0xb5, 0xd7, 0x28, 0x62, 0xd1, 0x7e, 0x0c
]);
pub const SPEC_4564ecd13d96: BindingSpec = BindingSpec::new(
  ID_4564ecd13d96,
  BindingKind::Virtual,
  ABI_4564ecd13d96,
  super::layouts_000::Layout_89c7a17b0b82
);
impl Binding for Binding_4564ecd13d96 {
  const SPEC: BindingSpec = SPEC_4564ecd13d96;
}

pub struct Binding_eefd38d6cba6;
pub const ID_eefd38d6cba6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CharacterSetupContainer",
  "SetupBNpc",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CharacterSetupContainer.SetupBNpc(System.UInt32,System.UInt32)"
);
pub const ABI_eefd38d6cba6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x77, 0x9a, 0x72, 0x97, 0xda, 0xea, 0x46, 0x8f, 0x67, 0x3e, 0xda, 0xfb, 0x92, 0x31, 0x66, 0x84, 0xbc, 0x2c,
  0x4d, 0x30, 0xdc, 0xb8, 0xf8, 0x77, 0xfc, 0xcb, 0x0d, 0xfd, 0xeb, 0x62, 0x1b
]);
pub const SPEC_eefd38d6cba6: BindingSpec = BindingSpec::new(
  ID_eefd38d6cba6,
  BindingKind::Direct,
  ABI_eefd38d6cba6,
  super::layouts_000::Layout_388374991ae8
);
impl Binding for Binding_eefd38d6cba6 {
  const SPEC: BindingSpec = SPEC_eefd38d6cba6;
}

pub struct Binding_902c052d6a86;
pub const ID_902c052d6a86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Companion",
  "PlaceCompanion",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Companion.PlaceCompanion"
);
pub const ABI_902c052d6a86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0xa5, 0x0b, 0xf7, 0xcf, 0x47, 0xdb, 0x79, 0x87, 0x2e, 0x8f, 0x38, 0xb1, 0xda, 0x6e, 0x2d, 0x78, 0x33, 0xba,
  0xa2, 0x8f, 0xbd, 0xcf, 0x09, 0xae, 0xe4, 0x7c, 0x2e, 0xda, 0xf8, 0x69, 0xed
]);
pub const SPEC_902c052d6a86: BindingSpec = BindingSpec::new(
  ID_902c052d6a86,
  BindingKind::Direct,
  ABI_902c052d6a86,
  super::layouts_000::Layout_8d974fa34f25
);
impl Binding for Binding_902c052d6a86 {
  const SPEC: BindingSpec = SPEC_902c052d6a86;
}

pub struct Binding_aeaa7b1a1490;
pub const ID_aeaa7b1a1490: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "Companion",
  "UpdateFollow",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.Companion.UpdateFollow"
);
pub const ABI_aeaa7b1a1490: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x60, 0x42, 0x64, 0x48, 0xee, 0x43, 0x31, 0x91, 0xf7, 0x9c, 0x37, 0x11, 0x61, 0x4a, 0x7e, 0xee, 0x3a, 0x9f,
  0xc8, 0xb6, 0x56, 0x19, 0xbd, 0xca, 0x1c, 0x89, 0x4d, 0xfb, 0xd3, 0x5b, 0x49
]);
pub const SPEC_aeaa7b1a1490: BindingSpec = BindingSpec::new(
  ID_aeaa7b1a1490,
  BindingKind::Direct,
  ABI_aeaa7b1a1490,
  super::layouts_000::Layout_8d974fa34f25
);
impl Binding for Binding_aeaa7b1a1490 {
  const SPEC: BindingSpec = SPEC_aeaa7b1a1490;
}

pub struct Binding_5479f5955776;
pub const ID_5479f5955776: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CompanionContainer",
  "SetupCompanion",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CompanionContainer.SetupCompanion(System.Int16,System.UInt32)"
);
pub const ABI_5479f5955776: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xdb, 0x25, 0x0b, 0x90, 0x92, 0xd9, 0xbb, 0xe4, 0xa7, 0x87, 0xe2, 0x12, 0x46, 0x26, 0x5c, 0xe1, 0x1e, 0x8b,
  0x68, 0xba, 0x47, 0x00, 0x48, 0x8b, 0x66, 0xa9, 0x8d, 0xc0, 0x00, 0xce, 0x13
]);
pub const SPEC_5479f5955776: BindingSpec = BindingSpec::new(
  ID_5479f5955776,
  BindingKind::Direct,
  ABI_5479f5955776,
  super::layouts_000::Layout_037d03f294b7
);
impl Binding for Binding_5479f5955776 {
  const SPEC: BindingSpec = SPEC_5479f5955776;
}

pub struct Binding_7aee83840f01;
pub const ID_7aee83840f01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "CustomizeData",
  "Normalize",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.CustomizeData.Normalize(FFXIVClientStructs.FFXIV.Client.Game.Character.CustomizeData*)~System.Boolean"
);
pub const ABI_7aee83840f01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x30, 0x23, 0xe8, 0x48, 0x80, 0xf8, 0xbc, 0x0d, 0x36, 0xb8, 0x40, 0x66, 0x3e, 0x2f, 0x29, 0xaa, 0x83, 0xd7,
  0x98, 0x91, 0x49, 0x05, 0x0b, 0x7b, 0x7c, 0xf8, 0xa1, 0x45, 0x1a, 0xe2, 0x0a
]);
pub const SPEC_7aee83840f01: BindingSpec = BindingSpec::new(
  ID_7aee83840f01,
  BindingKind::Direct,
  ABI_7aee83840f01,
  super::layouts_000::Layout_2093207c665d
);
impl Binding for Binding_7aee83840f01 {
  const SPEC: BindingSpec = SPEC_7aee83840f01;
}

pub struct Binding_9032f7c7ade4;
pub const ID_9032f7c7ade4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "HandleGearsetDrawDataPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.HandleGearsetDrawDataPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.GearsetDrawDataPacket*)"
);
pub const ABI_9032f7c7ade4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x0d, 0xf0, 0x9c, 0x51, 0x63, 0xfc, 0x5f, 0xb0, 0x30, 0xd8, 0x99, 0xf6, 0xdd, 0xbc, 0xc7, 0x77, 0x10, 0xac,
  0xf0, 0x91, 0x68, 0xf8, 0x95, 0x58, 0x74, 0xc2, 0x7d, 0x1b, 0x18, 0x7f, 0x4c
]);
pub const SPEC_9032f7c7ade4: BindingSpec = BindingSpec::new(
  ID_9032f7c7ade4,
  BindingKind::Direct,
  ABI_9032f7c7ade4,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_9032f7c7ade4 {
  const SPEC: BindingSpec = SPEC_9032f7c7ade4;
}

pub struct Binding_215dd517071b;
pub const ID_215dd517071b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "HideHeadgear",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.HideHeadgear(System.UInt32,System.Boolean)"
);
pub const ABI_215dd517071b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x3f, 0x86, 0xee, 0x6f, 0x99, 0x63, 0x98, 0x4b, 0x5b, 0x51, 0x2d, 0xdd, 0x01, 0x3e, 0xa0, 0xec, 0x35, 0xfb,
  0xa8, 0x31, 0x2a, 0x64, 0x9b, 0x96, 0x2a, 0x94, 0xe0, 0xad, 0xeb, 0x72, 0xe3
]);
pub const SPEC_215dd517071b: BindingSpec = BindingSpec::new(
  ID_215dd517071b,
  BindingKind::Direct,
  ABI_215dd517071b,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_215dd517071b {
  const SPEC: BindingSpec = SPEC_215dd517071b;
}

pub struct Binding_b65ed7e67907;
pub const ID_b65ed7e67907: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "HideLegacyTattoo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.HideLegacyTattoo(System.Boolean)"
);
pub const ABI_b65ed7e67907: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0x6d, 0x72, 0xa2, 0xd5, 0x1e, 0x9e, 0x24, 0xa6, 0xf7, 0xfa, 0xa3, 0x7f, 0xf8, 0xc3, 0x20, 0x05, 0x56, 0xa8,
  0x65, 0x68, 0x18, 0x03, 0xee, 0x51, 0xe8, 0x65, 0x65, 0x19, 0x6a, 0xa3, 0xda
]);
pub const SPEC_b65ed7e67907: BindingSpec = BindingSpec::new(
  ID_b65ed7e67907,
  BindingKind::Direct,
  ABI_b65ed7e67907,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_b65ed7e67907 {
  const SPEC: BindingSpec = SPEC_b65ed7e67907;
}

pub struct Binding_ded9d01d3b4f;
pub const ID_ded9d01d3b4f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "HideVieraEars",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.HideVieraEars(System.Boolean)"
);
pub const ABI_ded9d01d3b4f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x73, 0xde, 0xfb, 0x1b, 0x36, 0x15, 0xb9, 0x69, 0x21, 0x76, 0x40, 0x87, 0xfc, 0x89, 0xca, 0x73, 0x20, 0xeb,
  0x56, 0x89, 0x6f, 0xb2, 0x9e, 0xa9, 0xa8, 0x4c, 0x8c, 0x7b, 0x48, 0x74, 0x9b
]);
pub const SPEC_ded9d01d3b4f: BindingSpec = BindingSpec::new(
  ID_ded9d01d3b4f,
  BindingKind::Direct,
  ABI_ded9d01d3b4f,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_ded9d01d3b4f {
  const SPEC: BindingSpec = SPEC_ded9d01d3b4f;
}

pub struct Binding_9e9fa1fc651d;
pub const ID_9e9fa1fc651d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "HideWeapons",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.HideWeapons(System.Boolean)"
);
pub const ABI_9e9fa1fc651d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0xe5, 0x1b, 0x8c, 0x7b, 0xe7, 0x9a, 0x18, 0x9a, 0xde, 0xdd, 0x37, 0x33, 0xca, 0xf7, 0xad, 0x9c, 0xc7, 0x47,
  0x21, 0xa4, 0xc2, 0x81, 0xff, 0xc1, 0xff, 0x31, 0x54, 0x98, 0xde, 0x52, 0x2b
]);
pub const SPEC_9e9fa1fc651d: BindingSpec = BindingSpec::new(
  ID_9e9fa1fc651d,
  BindingKind::Direct,
  ABI_9e9fa1fc651d,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_9e9fa1fc651d {
  const SPEC: BindingSpec = SPEC_9e9fa1fc651d;
}

pub struct Binding_4c8acda7884a;
pub const ID_4c8acda7884a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "SetGlasses",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.SetGlasses(System.Int32,System.UInt16)"
);
pub const ABI_4c8acda7884a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x97, 0x4b, 0xbc, 0xcd, 0x96, 0xa5, 0x25, 0x64, 0xcc, 0xd2, 0xe0, 0xe7, 0xce, 0x22, 0x11, 0xa7, 0xce, 0xed,
  0x74, 0x79, 0xc6, 0x95, 0x14, 0xc9, 0x8b, 0x46, 0xf0, 0x52, 0x2c, 0xb3, 0x81
]);
pub const SPEC_4c8acda7884a: BindingSpec = BindingSpec::new(
  ID_4c8acda7884a,
  BindingKind::Direct,
  ABI_4c8acda7884a,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_4c8acda7884a {
  const SPEC: BindingSpec = SPEC_4c8acda7884a;
}

pub struct Binding_efb2520532a8;
pub const ID_efb2520532a8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "DrawDataContainer",
  "SetVisor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.DrawDataContainer.SetVisor(System.Boolean)"
);
pub const ABI_efb2520532a8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0x53, 0x74, 0xbd, 0xa9, 0x3e, 0xb3, 0x03, 0x58, 0x55, 0x5b, 0xbf, 0x85, 0x63, 0x44, 0xeb, 0x2d, 0x67, 0x09,
  0x93, 0xfc, 0x65, 0x69, 0x98, 0x4f, 0x43, 0xaa, 0x97, 0x60, 0x83, 0x0b, 0xf6
]);
pub const SPEC_efb2520532a8: BindingSpec = BindingSpec::new(
  ID_efb2520532a8,
  BindingKind::Direct,
  ABI_efb2520532a8,
  super::layouts_000::Layout_989f6cb7fd1a
);
impl Binding for Binding_efb2520532a8 {
  const SPEC: BindingSpec = SPEC_efb2520532a8;
}

pub struct Binding_e28ec0ada55d;
pub const ID_e28ec0ada55d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "EffectContainer",
  "LoadMountTiltData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.EffectContainer.LoadMountTiltData"
);
pub const ABI_e28ec0ada55d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x86, 0xaf, 0x98, 0x6a, 0xb8, 0xde, 0x49, 0x08, 0xdb, 0x00, 0xf3, 0xf3, 0xb3, 0xda, 0xce, 0xe0, 0x42, 0x1a,
  0x3a, 0xe3, 0xac, 0x93, 0x60, 0xea, 0xec, 0x5e, 0x4d, 0xcb, 0x2a, 0x50, 0x9d
]);
pub const SPEC_e28ec0ada55d: BindingSpec = BindingSpec::new(
  ID_e28ec0ada55d,
  BindingKind::Direct,
  ABI_e28ec0ada55d,
  super::layouts_000::Layout_d98d4e691a1f
);
impl Binding for Binding_e28ec0ada55d {
  const SPEC: BindingSpec = SPEC_e28ec0ada55d;
}

pub struct Binding_b524f8bc39ca;
pub const ID_b524f8bc39ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "EffectContainer",
  "LoadPlayerTiltData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.EffectContainer.LoadPlayerTiltData"
);
pub const ABI_b524f8bc39ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0x23, 0x7e, 0xe9, 0x87, 0x15, 0xaa, 0x95, 0xbf, 0x95, 0x3d, 0xd8, 0x1c, 0x9a, 0xfa, 0x2d, 0xaf, 0x74, 0xfa,
  0xa2, 0xc7, 0xe0, 0x76, 0x5f, 0xd1, 0x79, 0xe6, 0x7a, 0xb3, 0xb0, 0x1d, 0xe7
]);
pub const SPEC_b524f8bc39ca: BindingSpec = BindingSpec::new(
  ID_b524f8bc39ca,
  BindingKind::Direct,
  ABI_b524f8bc39ca,
  super::layouts_000::Layout_d98d4e691a1f
);
impl Binding for Binding_b524f8bc39ca {
  const SPEC: BindingSpec = SPEC_b524f8bc39ca;
}

pub struct Binding_29af35d9dc2a;
pub const ID_29af35d9dc2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "ModelContainer",
  "CalculateHeight",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.ModelContainer.CalculateHeight~System.Single"
);
pub const ABI_29af35d9dc2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x75, 0x89, 0xbe, 0xc5, 0x1b, 0xa9, 0x0d, 0xcc, 0xc7, 0x24, 0xc8, 0xa3, 0x5d, 0x53, 0x27, 0xe9, 0xef, 0x2f,
  0x92, 0xbe, 0x6e, 0xa7, 0x66, 0x61, 0xee, 0xde, 0x10, 0x86, 0x97, 0x8c, 0x06
]);
pub const SPEC_29af35d9dc2a: BindingSpec = BindingSpec::new(
  ID_29af35d9dc2a,
  BindingKind::Direct,
  ABI_29af35d9dc2a,
  super::layouts_000::Layout_6cc3b273f080
);
impl Binding for Binding_29af35d9dc2a {
  const SPEC: BindingSpec = SPEC_29af35d9dc2a;
}

pub struct Binding_e9b4ab0b96ba;
pub const ID_e9b4ab0b96ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "MountContainer",
  "CreateAndSetupMount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.MountContainer.CreateAndSetupMount(System.Int16,System.UInt32,System.UInt32,System.UInt32,System.Byte,System.Byte,System.Byte)"
);
pub const ABI_e9b4ab0b96ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x49, 0x15, 0xad, 0xf9, 0x5b, 0xd4, 0xc1, 0xe0, 0x52, 0x0d, 0x36, 0x62, 0x8f, 0xd5, 0x48, 0xa3, 0x6a, 0x21,
  0x1d, 0x19, 0xad, 0xee, 0x44, 0xbb, 0x5b, 0x6b, 0xd9, 0xf5, 0x51, 0x9d, 0xd7
]);
pub const SPEC_e9b4ab0b96ba: BindingSpec = BindingSpec::new(
  ID_e9b4ab0b96ba,
  BindingKind::Direct,
  ABI_e9b4ab0b96ba,
  super::layouts_000::Layout_f2c5e0e809d3
);
impl Binding for Binding_e9b4ab0b96ba {
  const SPEC: BindingSpec = SPEC_e9b4ab0b96ba;
}

pub struct Binding_a8baefbd865a;
pub const ID_a8baefbd865a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "MountContainer",
  "SetupMount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.MountContainer.SetupMount(System.Int16,System.UInt32,System.UInt32,System.UInt32,System.Byte)"
);
pub const ABI_a8baefbd865a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x9d, 0x66, 0x82, 0x88, 0xe3, 0x68, 0x3e, 0x8e, 0x11, 0x37, 0x75, 0xa2, 0x77, 0xfd, 0x9b, 0x2c, 0x32, 0x6a,
  0xcf, 0x97, 0xf6, 0x5f, 0xa8, 0x84, 0xed, 0x41, 0x37, 0x7a, 0xa9, 0x93, 0xd0
]);
pub const SPEC_a8baefbd865a: BindingSpec = BindingSpec::new(
  ID_a8baefbd865a,
  BindingKind::Direct,
  ABI_a8baefbd865a,
  super::layouts_000::Layout_f2c5e0e809d3
);
impl Binding for Binding_a8baefbd865a {
  const SPEC: BindingSpec = SPEC_a8baefbd865a;
}

pub struct Binding_efc52959e255;
pub const ID_efc52959e255: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "OrnamentContainer",
  "SetupOrnament",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.OrnamentContainer.SetupOrnament(System.Int16,System.UInt32)"
);
pub const ABI_efc52959e255: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x66, 0x3f, 0xb2, 0x87, 0x6b, 0x1e, 0x3b, 0xe7, 0xe6, 0xcb, 0xcb, 0xcf, 0x01, 0x5d, 0x9c, 0x95, 0x61, 0x1f,
  0x52, 0x9f, 0x24, 0x47, 0x76, 0x51, 0x1d, 0xde, 0x3f, 0x41, 0x8d, 0x18, 0x2f
]);
pub const SPEC_efc52959e255: BindingSpec = BindingSpec::new(
  ID_efc52959e255,
  BindingKind::Direct,
  ABI_efc52959e255,
  super::layouts_000::Layout_f8089d7792be
);
impl Binding for Binding_efc52959e255 {
  const SPEC: BindingSpec = SPEC_efc52959e255;
}

pub struct Binding_82b12d6d07ad;
pub const ID_82b12d6d07ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "TimelineContainer",
  "CalculateAndApplyOverallSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.TimelineContainer.CalculateAndApplyOverallSpeed~System.Boolean"
);
pub const ABI_82b12d6d07ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x2f, 0x1d, 0xed, 0xa2, 0x8b, 0x37, 0xfa, 0xb4, 0x28, 0x47, 0xfe, 0x2e, 0x33, 0xb9, 0xc9, 0x35, 0xe6, 0xb8,
  0x6c, 0x4e, 0x94, 0xe2, 0x1f, 0x96, 0x11, 0xa2, 0x4f, 0x01, 0xd4, 0x9f, 0xfa
]);
pub const SPEC_82b12d6d07ad: BindingSpec = BindingSpec::new(
  ID_82b12d6d07ad,
  BindingKind::Direct,
  ABI_82b12d6d07ad,
  super::layouts_001::Layout_a8ce2c56b78b
);
impl Binding for Binding_82b12d6d07ad {
  const SPEC: BindingSpec = SPEC_82b12d6d07ad;
}

pub struct Binding_4c9c2dd3951b;
pub const ID_4c9c2dd3951b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "TimelineContainer",
  "PlayActionTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.TimelineContainer.PlayActionTimeline(System.UInt16,System.UInt16,System.Void*)"
);
pub const ABI_4c9c2dd3951b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xdd, 0xd3, 0x97, 0x35, 0xb3, 0xc7, 0x7f, 0xe8, 0xc8, 0x51, 0x2f, 0xd8, 0xb4, 0xfc, 0xd6, 0x84, 0x4a, 0xc7,
  0x2c, 0x62, 0x9e, 0x57, 0xb7, 0xa0, 0xd0, 0x5f, 0xdc, 0x55, 0x3b, 0x99, 0x44
]);
pub const SPEC_4c9c2dd3951b: BindingSpec = BindingSpec::new(
  ID_4c9c2dd3951b,
  BindingKind::Direct,
  ABI_4c9c2dd3951b,
  super::layouts_001::Layout_a8ce2c56b78b
);
impl Binding for Binding_4c9c2dd3951b {
  const SPEC: BindingSpec = SPEC_4c9c2dd3951b;
}

pub struct Binding_a1100c178ed7;
pub const ID_a1100c178ed7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "TimelineContainer",
  "SetLipsOverrideTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.TimelineContainer.SetLipsOverrideTimeline(System.UInt16)"
);
pub const ABI_a1100c178ed7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xe9, 0xed, 0x78, 0x92, 0x8a, 0xa8, 0xe0, 0x8e, 0x62, 0xaf, 0x31, 0xb6, 0x0a, 0xd7, 0xe3, 0x3e, 0x95, 0x5b,
  0xde, 0x5e, 0x9d, 0x9c, 0x84, 0xdd, 0x43, 0x32, 0xf5, 0x28, 0x1b, 0x9a, 0x4e
]);
pub const SPEC_a1100c178ed7: BindingSpec = BindingSpec::new(
  ID_a1100c178ed7,
  BindingKind::Direct,
  ABI_a1100c178ed7,
  super::layouts_001::Layout_a8ce2c56b78b
);
impl Binding for Binding_a1100c178ed7 {
  const SPEC: BindingSpec = SPEC_a1100c178ed7;
}

pub struct Binding_dc9cf568561c;
pub const ID_dc9cf568561c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "TransformationContainer",
  "SetTransformation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.TransformationContainer.SetTransformation(System.UInt32,System.Boolean,System.Boolean)"
);
pub const ABI_dc9cf568561c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0xdd, 0xd5, 0x68, 0x0b, 0xae, 0xf8, 0x6e, 0xb4, 0xfe, 0x52, 0xf5, 0xbc, 0x75, 0xf8, 0x2c, 0x8d, 0x73, 0xad,
  0x2c, 0x61, 0x8f, 0xf0, 0x28, 0x7b, 0x03, 0xd9, 0xa1, 0xf7, 0x38, 0x00, 0x77
]);
pub const SPEC_dc9cf568561c: BindingSpec = BindingSpec::new(
  ID_dc9cf568561c,
  BindingKind::Direct,
  ABI_dc9cf568561c,
  super::layouts_001::Layout_fa55c66629be
);
impl Binding for Binding_dc9cf568561c {
  const SPEC: BindingSpec = SPEC_dc9cf568561c;
}

pub struct Binding_2d7e881c3f02;
pub const ID_2d7e881c3f02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Character",
  "VfxContainer",
  "LoadCharacterSound",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Character.VfxContainer.LoadCharacterSound(System.Int32,System.Int32,System.IntPtr,System.UInt64,System.Int32,System.Int32,System.UInt64)~System.IntPtr"
);
pub const ABI_2d7e881c3f02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x73, 0x0e, 0x42, 0x76, 0xe7, 0x5f, 0xdc, 0x2e, 0xb5, 0x9d, 0xb0, 0x2c, 0x63, 0xe5, 0xbc, 0xfc, 0x6b, 0x55,
  0xde, 0x39, 0xc1, 0xd5, 0x67, 0x5d, 0xe7, 0x1f, 0x61, 0x4f, 0x42, 0x5d, 0x33
]);
pub const SPEC_2d7e881c3f02: BindingSpec = BindingSpec::new(
  ID_2d7e881c3f02,
  BindingKind::Direct,
  ABI_2d7e881c3f02,
  super::layouts_001::Layout_1150bbde2729
);
impl Binding for Binding_2d7e881c3f02 {
  const SPEC: BindingSpec = SPEC_2d7e881c3f02;
}

pub struct Binding_1689b23e613c;
pub const ID_1689b23e613c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContainerInterface",
  "GetMaxSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface.GetMaxSlotCount~System.UInt32"
);
pub const ABI_1689b23e613c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0xf3, 0x9b, 0x6a, 0x10, 0x0a, 0x27, 0x0b, 0xfc, 0x09, 0xf8, 0xd1, 0xbf, 0xf1, 0x99, 0x8a, 0xcb, 0x11, 0x3c,
  0x53, 0x24, 0xb2, 0x66, 0x22, 0xff, 0xd1, 0x6b, 0xa6, 0xf4, 0xc0, 0x6a, 0x7e
]);
pub const SPEC_1689b23e613c: BindingSpec = BindingSpec::new(
  ID_1689b23e613c,
  BindingKind::Virtual,
  ABI_1689b23e613c,
  super::layouts_001::Layout_6b6e49270d9d
);
impl Binding for Binding_1689b23e613c {
  const SPEC: BindingSpec = SPEC_1689b23e613c;
}
