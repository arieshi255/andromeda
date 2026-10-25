#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_afefdd4067a5;
pub const ID_afefdd4067a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "ShowBalloonMessage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.ShowBalloonMessage(System.UInt32)"
);
pub const ABI_afefdd4067a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xa4, 0x2f, 0x94, 0xb6, 0x66, 0x72, 0x26, 0x95, 0xa4, 0x7f, 0x3b, 0xfa, 0x3e, 0xc6, 0x5d, 0xdc, 0xfb, 0x3e,
  0x1a, 0xa5, 0x44, 0x58, 0x38, 0x3d, 0x95, 0x76, 0xcf, 0xeb, 0xab, 0x55, 0x9a
]);
pub const SPEC_afefdd4067a5: BindingSpec = BindingSpec::new(
  ID_afefdd4067a5,
  BindingKind::Direct,
  ABI_afefdd4067a5,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_afefdd4067a5 {
  const SPEC: BindingSpec = SPEC_afefdd4067a5;
}

pub struct Binding_e5c361a80ffe;
pub const ID_e5c361a80ffe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "ShowRoundResult",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.ShowRoundResult"
);
pub const ABI_e5c361a80ffe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0xf1, 0xd4, 0xd2, 0x3d, 0xea, 0x23, 0xc8, 0x09, 0x8a, 0x14, 0x0e, 0x96, 0x99, 0xda, 0xac, 0xd5, 0x11, 0xa8,
  0x3e, 0x01, 0xff, 0x38, 0x6b, 0xc9, 0xff, 0xf5, 0xab, 0x74, 0x6b, 0xa7, 0x62
]);
pub const SPEC_e5c361a80ffe: BindingSpec = BindingSpec::new(
  ID_e5c361a80ffe,
  BindingKind::Direct,
  ABI_e5c361a80ffe,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_e5c361a80ffe {
  const SPEC: BindingSpec = SPEC_e5c361a80ffe;
}

pub struct Binding_ea8a901177c6;
pub const ID_ea8a901177c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "StartGame",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.StartGame"
);
pub const ABI_ea8a901177c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x9d, 0x56, 0xf8, 0xf3, 0xcb, 0xb6, 0xae, 0x75, 0x38, 0xdb, 0x01, 0xe6, 0x1f, 0x17, 0x5e, 0x4e, 0x2b, 0x03,
  0x0a, 0x71, 0x7b, 0xf6, 0x0d, 0xc8, 0xca, 0xd7, 0x8a, 0xd7, 0x25, 0x41, 0xdf
]);
pub const SPEC_ea8a901177c6: BindingSpec = BindingSpec::new(
  ID_ea8a901177c6,
  BindingKind::Direct,
  ABI_ea8a901177c6,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_ea8a901177c6 {
  const SPEC: BindingSpec = SPEC_ea8a901177c6;
}

pub struct Binding_1f78d552356f;
pub const ID_1f78d552356f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "UpdateAgentAndDirectorTodo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.UpdateAgentAndDirectorTodo(System.Int32,System.Int32,System.Int32,System.Int32,System.Int32,System.Int32)"
);
pub const ABI_1f78d552356f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x8b, 0x0a, 0x29, 0x6e, 0xbf, 0x91, 0xe8, 0xf5, 0x57, 0x3e, 0x36, 0x1d, 0x67, 0x95, 0xeb, 0xc6, 0x86, 0x46,
  0xa2, 0xd9, 0x6a, 0x20, 0x63, 0xd8, 0x63, 0x19, 0x9d, 0xc4, 0x8e, 0x54, 0xa9
]);
pub const SPEC_1f78d552356f: BindingSpec = BindingSpec::new(
  ID_1f78d552356f,
  BindingKind::Direct,
  ABI_1f78d552356f,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_1f78d552356f {
  const SPEC: BindingSpec = SPEC_1f78d552356f;
}

pub struct Binding_2044d0d422b7;
pub const ID_2044d0d422b7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "ListenItemCallbackInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.ListenItemCallbackInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Event.ListenItemCallbackInterface*"
);
pub const ABI_2044d0d422b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x2d, 0x58, 0x99, 0x3b, 0x7b, 0x64, 0xa5, 0x06, 0xed, 0xb2, 0xb0, 0x90, 0xc4, 0x74, 0x3b, 0xbd, 0x1c, 0x98,
  0xa4, 0xd2, 0x0e, 0xc9, 0xd4, 0xf9, 0x56, 0xb2, 0xbc, 0xaf, 0xed, 0x4a, 0x2e
]);
pub const SPEC_2044d0d422b7: BindingSpec = BindingSpec::new(
  ID_2044d0d422b7,
  BindingKind::Virtual,
  ABI_2044d0d422b7,
  super::layouts_002::Layout_de86adcfb6df
);
impl Binding for Binding_2044d0d422b7 {
  const SPEC: BindingSpec = SPEC_2044d0d422b7;
}

pub struct Binding_55ce4bd6b235;
pub const ID_55ce4bd6b235: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "QuestEventHandler",
  "GetTodoArgs",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.QuestEventHandler.GetTodoArgs(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Byte,System.UInt32*,System.UInt32*,System.UInt32*)"
);
pub const ABI_55ce4bd6b235: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xb1, 0x74, 0x2b, 0x48, 0x3a, 0x6e, 0x4c, 0x91, 0xb5, 0xef, 0x22, 0x71, 0xc3, 0x6c, 0x10, 0x1e, 0x1d, 0x8a,
  0xcf, 0x8d, 0xb6, 0xd5, 0xc1, 0xd4, 0xaf, 0x46, 0xb7, 0xf7, 0x50, 0x6a, 0x6a
]);
pub const SPEC_55ce4bd6b235: BindingSpec = BindingSpec::new(
  ID_55ce4bd6b235,
  BindingKind::Direct,
  ABI_55ce4bd6b235,
  super::layouts_002::Layout_0087e9edba47
);
impl Binding for Binding_55ce4bd6b235 {
  const SPEC: BindingSpec = SPEC_55ce4bd6b235;
}

pub struct Binding_2080b9957b80;
pub const ID_2080b9957b80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "QuestEventHandler",
  "IsTodoChecked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.QuestEventHandler.IsTodoChecked(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Byte)~System.Boolean"
);
pub const ABI_2080b9957b80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xe8, 0x80, 0x16, 0x99, 0x2d, 0x38, 0x1f, 0x15, 0x13, 0x62, 0xc8, 0x9a, 0x1e, 0x63, 0xaa, 0x89, 0x70, 0x94,
  0x70, 0x51, 0x25, 0xb8, 0x37, 0xeb, 0xac, 0xdd, 0x26, 0x98, 0x5f, 0x44, 0x47
]);
pub const SPEC_2080b9957b80: BindingSpec = BindingSpec::new(
  ID_2080b9957b80,
  BindingKind::Direct,
  ABI_2080b9957b80,
  super::layouts_002::Layout_0087e9edba47
);
impl Binding for Binding_2080b9957b80 {
  const SPEC: BindingSpec = SPEC_2080b9957b80;
}

pub struct Binding_fef865740e0d;
pub const ID_fef865740e0d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "RacingChocoboNameResolver",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver.Ctor~FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver*"
);
pub const ABI_fef865740e0d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0xb2, 0xed, 0x56, 0xa8, 0xe9, 0xaf, 0x92, 0xae, 0xbd, 0x71, 0xfb, 0xb6, 0x58, 0xa5, 0x86, 0xde, 0x01, 0x58,
  0xd4, 0x6d, 0xb3, 0x4a, 0xb5, 0x6f, 0x86, 0x10, 0x7f, 0xae, 0x0d, 0xce, 0xa8
]);
pub const SPEC_fef865740e0d: BindingSpec = BindingSpec::new(
  ID_fef865740e0d,
  BindingKind::Direct,
  ABI_fef865740e0d,
  super::layouts_002::Layout_065314ca4315
);
impl Binding for Binding_fef865740e0d {
  const SPEC: BindingSpec = SPEC_fef865740e0d;
}

pub struct Binding_065f21cf3e2d;
pub const ID_065f21cf3e2d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "RacingChocoboNameResolver",
  "Resolve",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver.Resolve(System.UInt16,System.UInt16)"
);
pub const ABI_065f21cf3e2d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x38, 0xc5, 0x2d, 0x3b, 0x55, 0x8b, 0xba, 0x78, 0x37, 0x79, 0x3f, 0x2b, 0xcb, 0x6e, 0x7b, 0x95, 0xe9, 0xd8,
  0x25, 0xb5, 0x6d, 0x6d, 0x87, 0xc7, 0xb7, 0xca, 0xfa, 0x44, 0xfd, 0x33, 0xec
]);
pub const SPEC_065f21cf3e2d: BindingSpec = BindingSpec::new(
  ID_065f21cf3e2d,
  BindingKind::Direct,
  ABI_065f21cf3e2d,
  super::layouts_002::Layout_065314ca4315
);
impl Binding for Binding_065f21cf3e2d {
  const SPEC: BindingSpec = SPEC_065f21cf3e2d;
}

pub struct Binding_b2d72b077029;
pub const ID_b2d72b077029: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "RacingChocoboNameResolver",
  "SetCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.RacingChocoboNameResolver.SetCallback(,System.Void*,System.Void*)"
);
pub const ABI_b2d72b077029: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[CallbackContract::new(
  0,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0xf9, 0x9a, 0xd4, 0x94, 0x8c, 0x34, 0xcc, 0x95, 0x1f, 0x62, 0x64, 0xf8, 0x49, 0xa2, 0x3f, 0x69, 0x93, 0x4e, 0x30,
  0xe0, 0x8d, 0x5f, 0xe0, 0x84, 0xf9, 0x31, 0xa7, 0xcd, 0x5d, 0x4b, 0x06, 0xdc
]);
pub const SPEC_b2d72b077029: BindingSpec = BindingSpec::new(
  ID_b2d72b077029,
  BindingKind::Direct,
  ABI_b2d72b077029,
  super::layouts_002::Layout_065314ca4315
);
impl Binding for Binding_b2d72b077029 {
  const SPEC: BindingSpec = SPEC_b2d72b077029;
}

pub struct Binding_956ab3c1ceec;
pub const ID_956ab3c1ceec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "AgentProxy",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.ShopEventHandler.AgentProxy.Instance~FFXIVClientStructs.FFXIV.Client.Game.Event.ShopEventHandler.AgentProxy*"
);
pub const ABI_956ab3c1ceec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x7e, 0x8d, 0x1d, 0xd7, 0x0a, 0xde, 0x25, 0x07, 0xfc, 0x9d, 0xb2, 0xf1, 0x27, 0x1f, 0x8e, 0xc1, 0x2b, 0x14,
  0x6d, 0x56, 0xe7, 0xab, 0xa3, 0x20, 0x79, 0x88, 0x7f, 0xa5, 0x29, 0xf4, 0xe0
]);
pub const SPEC_956ab3c1ceec: BindingSpec = BindingSpec::new(
  ID_956ab3c1ceec,
  BindingKind::Static,
  ABI_956ab3c1ceec,
  super::layouts_002::Layout_bc9a317336d1
);
impl Binding for Binding_956ab3c1ceec {
  const SPEC: BindingSpec = SPEC_956ab3c1ceec;
}

pub struct Binding_a96201ed8b0e;
pub const ID_a96201ed8b0e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "ShopEventHandler",
  "ExecuteBuy",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.ShopEventHandler.ExecuteBuy(System.Int32)"
);
pub const ABI_a96201ed8b0e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x2a, 0x25, 0x3c, 0xe7, 0x7e, 0xaa, 0xb9, 0x58, 0x04, 0xa0, 0xd4, 0x3e, 0x18, 0xc5, 0x3a, 0xc9, 0x90, 0x03,
  0x34, 0x1e, 0xee, 0x28, 0x1b, 0xe2, 0x9b, 0x3e, 0xdc, 0x76, 0x6b, 0x30, 0x26
]);
pub const SPEC_a96201ed8b0e: BindingSpec = BindingSpec::new(
  ID_a96201ed8b0e,
  BindingKind::Direct,
  ABI_a96201ed8b0e,
  super::layouts_002::Layout_ffc9cfb7636e
);
impl Binding for Binding_a96201ed8b0e {
  const SPEC: BindingSpec = SPEC_a96201ed8b0e;
}

pub struct Binding_c6682f5d28c0;
pub const ID_c6682f5d28c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "EventItemManager",
  "GetTreasureHuntRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.EventItemManager.GetTreasureHuntRank~System.UInt32"
);
pub const ABI_c6682f5d28c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x50, 0xc6, 0x49, 0x38, 0x77, 0x8e, 0x5e, 0xf2, 0xaa, 0x47, 0xbe, 0x69, 0xb8, 0xdb, 0x74, 0x24, 0xa7, 0x08,
  0xaa, 0xf0, 0x03, 0x4e, 0xdc, 0x7e, 0x7c, 0xbe, 0x86, 0x46, 0x95, 0x2a, 0x64
]);
pub const SPEC_c6682f5d28c0: BindingSpec = BindingSpec::new(
  ID_c6682f5d28c0,
  BindingKind::Direct,
  ABI_c6682f5d28c0,
  super::layouts_002::Layout_8b4a5eb128e9
);
impl Binding for Binding_c6682f5d28c0 {
  const SPEC: BindingSpec = SPEC_c6682f5d28c0;
}

pub struct Binding_d889f26157d0;
pub const ID_d889f26157d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "EventItemManager",
  "GetTreasureSpotSubKey",
  "M:FFXIVClientStructs.FFXIV.Client.Game.EventItemManager.GetTreasureSpotSubKey~System.UInt16"
);
pub const ABI_d889f26157d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xc7, 0xec, 0x99, 0x24, 0xdd, 0x90, 0x4e, 0x16, 0x5d, 0x76, 0x87, 0x5a, 0x88, 0x34, 0x33, 0xd5, 0x18, 0x4b,
  0x28, 0x80, 0x22, 0x78, 0xaa, 0x25, 0xfa, 0xba, 0x42, 0x0e, 0xa4, 0x33, 0xd4
]);
pub const SPEC_d889f26157d0: BindingSpec = BindingSpec::new(
  ID_d889f26157d0,
  BindingKind::Direct,
  ABI_d889f26157d0,
  super::layouts_002::Layout_8b4a5eb128e9
);
impl Binding for Binding_d889f26157d0 {
  const SPEC: BindingSpec = SPEC_d889f26157d0;
}

pub struct Binding_0a1216534ff4;
pub const ID_0a1216534ff4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "EventItemManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.EventItemManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.EventItemManager*"
);
pub const ABI_0a1216534ff4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0xf7, 0x4d, 0x31, 0x63, 0xb0, 0x45, 0xf7, 0x1a, 0xf2, 0x2c, 0x74, 0x28, 0xc5, 0x58, 0xc1, 0xc5, 0xc3, 0x7c,
  0xef, 0xc6, 0x60, 0x3c, 0xee, 0xab, 0xb9, 0x8c, 0x4b, 0x6d, 0xfd, 0x2d, 0x31
]);
pub const SPEC_0a1216534ff4: BindingSpec = BindingSpec::new(
  ID_0a1216534ff4,
  BindingKind::Static,
  ABI_0a1216534ff4,
  super::layouts_002::Layout_8b4a5eb128e9
);
impl Binding for Binding_0a1216534ff4 {
  const SPEC: BindingSpec = SPEC_0a1216534ff4;
}

pub struct Binding_fd961d35f263;
pub const ID_fd961d35f263: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "FashionCheckManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.FashionCheckManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.FashionCheckManager*"
);
pub const ABI_fd961d35f263: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x1a, 0x21, 0x34, 0x34, 0x6b, 0x09, 0xb3, 0x47, 0x59, 0xfe, 0xc6, 0x15, 0xce, 0xd4, 0xce, 0x73, 0xa9, 0xab,
  0xe2, 0x5d, 0x24, 0x21, 0x71, 0x83, 0x03, 0xb1, 0xd6, 0x87, 0x4e, 0xef, 0x1f
]);
pub const SPEC_fd961d35f263: BindingSpec = BindingSpec::new(
  ID_fd961d35f263,
  BindingKind::Direct,
  ABI_fd961d35f263,
  super::layouts_002::Layout_fa83a62be4b0
);
impl Binding for Binding_fd961d35f263 {
  const SPEC: BindingSpec = SPEC_fd961d35f263;
}

pub struct Binding_4964eed3963e;
pub const ID_4964eed3963e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateContext",
  "TryGetPositionAndRadius",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateContext.TryGetPositionAndRadius(System.Numerics.Vector3*,System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_4964eed3963e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xf6, 0x3b, 0xd1, 0x8b, 0x8c, 0xb6, 0x10, 0x1b, 0x29, 0x0d, 0xb4, 0xd6, 0x43, 0x3e, 0x21, 0xea, 0x59, 0xf3,
  0xbb, 0xbb, 0xcb, 0x59, 0x34, 0x9f, 0xf1, 0x81, 0x41, 0xd3, 0x0f, 0x8e, 0xa6
]);
pub const SPEC_4964eed3963e: BindingSpec = BindingSpec::new(
  ID_4964eed3963e,
  BindingKind::Direct,
  ABI_4964eed3963e,
  super::layouts_002::Layout_37b17417489a
);
impl Binding for Binding_4964eed3963e {
  const SPEC: BindingSpec = SPEC_4964eed3963e;
}

pub struct Binding_a0359c0fca63;
pub const ID_a0359c0fca63: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "GetCurrentFateId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.GetCurrentFateId~System.UInt16"
);
pub const ABI_a0359c0fca63: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0xf5, 0x9b, 0x6d, 0xeb, 0x12, 0x9a, 0x23, 0x48, 0xae, 0xf5, 0x9f, 0xdb, 0x83, 0x3e, 0x82, 0xdb, 0xf7, 0x4f,
  0xb7, 0xbe, 0xa0, 0x0c, 0x9d, 0x0f, 0xb0, 0xa2, 0x67, 0xef, 0x06, 0x68, 0x78
]);
pub const SPEC_a0359c0fca63: BindingSpec = BindingSpec::new(
  ID_a0359c0fca63,
  BindingKind::Direct,
  ABI_a0359c0fca63,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_a0359c0fca63 {
  const SPEC: BindingSpec = SPEC_a0359c0fca63;
}

pub struct Binding_905517fb78dd;
pub const ID_905517fb78dd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "GetFateById",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.GetFateById(System.UInt16)~FFXIVClientStructs.FFXIV.Client.Game.Fate.FateContext*"
);
pub const ABI_905517fb78dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0xde, 0x64, 0x6a, 0x5b, 0x4c, 0x91, 0xf2, 0x3b, 0x41, 0xfc, 0x0e, 0x6d, 0x40, 0xd4, 0x0a, 0x08, 0x9c, 0x72,
  0x9a, 0xe1, 0x96, 0x1f, 0x1d, 0x7b, 0xf1, 0xd3, 0x2f, 0x5c, 0x62, 0x9d, 0xe5
]);
pub const SPEC_905517fb78dd: BindingSpec = BindingSpec::new(
  ID_905517fb78dd,
  BindingKind::Direct,
  ABI_905517fb78dd,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_905517fb78dd {
  const SPEC: BindingSpec = SPEC_905517fb78dd;
}

pub struct Binding_bb680b5bd11b;
pub const ID_bb680b5bd11b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "HandleFateRewardPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.HandleFateRewardPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.FateRewardPacket*)"
);
pub const ABI_bb680b5bd11b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0x0d, 0x7c, 0xc0, 0x01, 0xd1, 0xb6, 0xc7, 0xca, 0xca, 0xc6, 0xd4, 0xc7, 0x6b, 0x63, 0xab, 0x5c, 0xc6, 0x2d,
  0x78, 0xf6, 0x28, 0x05, 0x7d, 0x50, 0xa4, 0x51, 0xed, 0xb7, 0x5c, 0x71, 0x16
]);
pub const SPEC_bb680b5bd11b: BindingSpec = BindingSpec::new(
  ID_bb680b5bd11b,
  BindingKind::Direct,
  ABI_bb680b5bd11b,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_bb680b5bd11b {
  const SPEC: BindingSpec = SPEC_bb680b5bd11b;
}

pub struct Binding_ba66a65d0578;
pub const ID_ba66a65d0578: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager*"
);
pub const ABI_ba66a65d0578: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x62, 0xd3, 0x02, 0x73, 0x47, 0x1e, 0x44, 0xe1, 0x15, 0x84, 0x55, 0x55, 0x42, 0x4f, 0xc6, 0x92, 0x88, 0x05,
  0x20, 0xa1, 0x32, 0x47, 0x12, 0x80, 0x25, 0x44, 0x5a, 0x6b, 0x00, 0x50, 0xbf
]);
pub const SPEC_ba66a65d0578: BindingSpec = BindingSpec::new(
  ID_ba66a65d0578,
  BindingKind::Static,
  ABI_ba66a65d0578,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_ba66a65d0578 {
  const SPEC: BindingSpec = SPEC_ba66a65d0578;
}

pub struct Binding_acca6572b265;
pub const ID_acca6572b265: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "IsInFateRadius",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.IsInFateRadius(System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_acca6572b265: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x1a, 0xce, 0xf2, 0x1f, 0x64, 0xdd, 0x5d, 0x35, 0x5c, 0x52, 0xb5, 0xd7, 0x21, 0xd5, 0x20, 0x23, 0x3f, 0xd4,
  0x77, 0xdc, 0xcc, 0x25, 0x46, 0x8c, 0x6b, 0xde, 0x75, 0xd0, 0x9a, 0xd9, 0x37
]);
pub const SPEC_acca6572b265: BindingSpec = BindingSpec::new(
  ID_acca6572b265,
  BindingKind::Direct,
  ABI_acca6572b265,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_acca6572b265 {
  const SPEC: BindingSpec = SPEC_acca6572b265;
}

pub struct Binding_952f874aa5f1;
pub const ID_952f874aa5f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "IsSyncedToFate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.IsSyncedToFate(FFXIVClientStructs.FFXIV.Client.Game.Fate.FateContext*)~System.Boolean"
);
pub const ABI_952f874aa5f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xb8, 0x9a, 0x3c, 0xa0, 0xa2, 0x91, 0xd7, 0x61, 0xcd, 0x0d, 0xa0, 0xcc, 0xfe, 0x38, 0x72, 0x7c, 0xb9, 0x5b,
  0x70, 0x67, 0xbe, 0xa2, 0x54, 0x44, 0x48, 0x85, 0x2d, 0x9f, 0xb9, 0x59, 0x07
]);
pub const SPEC_952f874aa5f1: BindingSpec = BindingSpec::new(
  ID_952f874aa5f1,
  BindingKind::Direct,
  ABI_952f874aa5f1,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_952f874aa5f1 {
  const SPEC: BindingSpec = SPEC_952f874aa5f1;
}

pub struct Binding_a97618dfd2a5;
pub const ID_a97618dfd2a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "LevelSync",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.LevelSync~FFXIVClientStructs.FFXIV.Client.Game.Fate.FateContext*"
);
pub const ABI_a97618dfd2a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xd1, 0x25, 0xfe, 0x0b, 0x0b, 0xac, 0xda, 0x9f, 0xa9, 0x63, 0x5d, 0x11, 0x53, 0x38, 0x99, 0x82, 0xb0, 0xdf,
  0x19, 0xcf, 0xaf, 0x54, 0x44, 0x7d, 0x4c, 0x8d, 0x0c, 0x1d, 0x92, 0xb3, 0xea
]);
pub const SPEC_a97618dfd2a5: BindingSpec = BindingSpec::new(
  ID_a97618dfd2a5,
  BindingKind::Direct,
  ABI_a97618dfd2a5,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_a97618dfd2a5 {
  const SPEC: BindingSpec = SPEC_a97618dfd2a5;
}

pub struct Binding_69bc216ca5f0;
pub const ID_69bc216ca5f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Fate",
  "FateManager",
  "TryGetFatePosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Fate.FateManager.TryGetFatePosition(System.UInt16,System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_69bc216ca5f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0xfd, 0x7e, 0x1c, 0x97, 0x22, 0x15, 0x71, 0xa0, 0xa2, 0x9c, 0x29, 0x84, 0xc9, 0x7e, 0x70, 0x17, 0x48, 0x4a,
  0x53, 0xd4, 0x3a, 0xc1, 0x83, 0x29, 0xc2, 0xd6, 0xcb, 0xb6, 0xf3, 0xf2, 0x06
]);
pub const SPEC_69bc216ca5f0: BindingSpec = BindingSpec::new(
  ID_69bc216ca5f0,
  BindingKind::Direct,
  ABI_69bc216ca5f0,
  super::layouts_002::Layout_97636c6c9028
);
impl Binding for Binding_69bc216ca5f0 {
  const SPEC: BindingSpec = SPEC_69bc216ca5f0;
}

pub struct Binding_313ffcc981ce;
pub const ID_313ffcc981ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "ExecuteCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.ExecuteCommand(System.Int32,System.Int32,System.Int32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_313ffcc981ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xe8, 0x21, 0x5f, 0x8d, 0xd8, 0x4f, 0x97, 0x8a, 0xcf, 0xc9, 0x1b, 0xba, 0xd7, 0xd2, 0xb0, 0x2b, 0x1c, 0x05,
  0x81, 0x2e, 0x5b, 0xb0, 0x66, 0xb5, 0x57, 0x82, 0x97, 0xbd, 0x24, 0xb2, 0xb2
]);
pub const SPEC_313ffcc981ce: BindingSpec = BindingSpec::new(
  ID_313ffcc981ce,
  BindingKind::Direct,
  ABI_313ffcc981ce,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_313ffcc981ce {
  const SPEC: BindingSpec = SPEC_313ffcc981ce;
}

pub struct Binding_5f022b5cd117;
pub const ID_5f022b5cd117: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "ExecuteLocationCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.ExecuteLocationCommand(System.Int32,System.Numerics.Vector3*,System.Int32,System.Int32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_5f022b5cd117: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x88, 0xcb, 0xbf, 0x05, 0x97, 0x0e, 0xd3, 0x37, 0x93, 0xb4, 0x23, 0xa0, 0xc6, 0x5c, 0x76, 0x16, 0xcf, 0xf0,
  0x40, 0x6c, 0xf3, 0xe7, 0xf0, 0xff, 0xa2, 0x73, 0x3b, 0x78, 0x7b, 0xf5, 0x78
]);
pub const SPEC_5f022b5cd117: BindingSpec = BindingSpec::new(
  ID_5f022b5cd117,
  BindingKind::Direct,
  ABI_5f022b5cd117,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_5f022b5cd117 {
  const SPEC: BindingSpec = SPEC_5f022b5cd117;
}

pub struct Binding_3c8ff48a9d28;
pub const ID_3c8ff48a9d28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.Instance~FFXIVClientStructs.FFXIV.Client.Game.GameMain*"
);
pub const ABI_3c8ff48a9d28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0xae, 0xe6, 0x4a, 0xb6, 0x03, 0x87, 0xcd, 0xe4, 0xf2, 0x27, 0xc6, 0x46, 0x4f, 0x84, 0x61, 0xe5, 0xd4, 0x7d,
  0x76, 0x5e, 0x24, 0xda, 0x7d, 0x03, 0xf0, 0xb0, 0xde, 0x1c, 0x2e, 0x30, 0x07
]);
pub const SPEC_3c8ff48a9d28: BindingSpec = BindingSpec::new(
  ID_3c8ff48a9d28,
  BindingKind::Static,
  ABI_3c8ff48a9d28,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_3c8ff48a9d28 {
  const SPEC: BindingSpec = SPEC_3c8ff48a9d28;
}

pub struct Binding_6780a25d6995;
pub const ID_6780a25d6995: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "IsInGPose",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.IsInGPose~System.Boolean"
);
pub const ABI_6780a25d6995: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0xd6, 0x81, 0x57, 0x3d, 0xf2, 0x7c, 0x26, 0xe8, 0x7e, 0x9b, 0x97, 0x79, 0xbf, 0xd1, 0xce, 0x2c, 0xc2, 0xc4,
  0x0d, 0xae, 0xc3, 0x53, 0xf4, 0x66, 0x18, 0x68, 0x6f, 0x68, 0xd0, 0x04, 0x28
]);
pub const SPEC_6780a25d6995: BindingSpec = BindingSpec::new(
  ID_6780a25d6995,
  BindingKind::Direct,
  ABI_6780a25d6995,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_6780a25d6995 {
  const SPEC: BindingSpec = SPEC_6780a25d6995;
}

pub struct Binding_e62a6e8b093c;
pub const ID_e62a6e8b093c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "IsInIdleCam",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.IsInIdleCam~System.Boolean"
);
pub const ABI_e62a6e8b093c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x93, 0x7c, 0x8c, 0xc4, 0x79, 0x3c, 0xa8, 0x8b, 0x51, 0xeb, 0x42, 0x25, 0x5d, 0x40, 0xcc, 0xbd, 0x77, 0x3d,
  0xdd, 0x38, 0x54, 0x18, 0xf9, 0xf5, 0x00, 0x65, 0x70, 0xa2, 0x07, 0x56, 0xa9
]);
pub const SPEC_e62a6e8b093c: BindingSpec = BindingSpec::new(
  ID_e62a6e8b093c,
  BindingKind::Direct,
  ABI_e62a6e8b093c,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_e62a6e8b093c {
  const SPEC: BindingSpec = SPEC_e62a6e8b093c;
}

pub struct Binding_e03dd97d543d;
pub const ID_e03dd97d543d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "IsInInstanceArea",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.IsInInstanceArea~System.Boolean"
);
pub const ABI_e03dd97d543d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x98, 0x7f, 0x71, 0x41, 0x0c, 0xfd, 0x37, 0x45, 0x5a, 0xdd, 0xc1, 0x2a, 0x86, 0x83, 0x7a, 0x6c, 0x81, 0x4a,
  0xf9, 0x7d, 0xa8, 0x00, 0xd4, 0xcf, 0x63, 0x6e, 0x84, 0x67, 0x51, 0x16, 0x9c
]);
pub const SPEC_e03dd97d543d: BindingSpec = BindingSpec::new(
  ID_e03dd97d543d,
  BindingKind::Direct,
  ABI_e03dd97d543d,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_e03dd97d543d {
  const SPEC: BindingSpec = SPEC_e03dd97d543d;
}

pub struct Binding_7cecc6520a1f;
pub const ID_7cecc6520a1f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "IsInPvPArea",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.IsInPvPArea~System.Boolean"
);
pub const ABI_7cecc6520a1f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xb3, 0xff, 0x09, 0xb1, 0xc0, 0x26, 0x3a, 0x83, 0xf7, 0xf7, 0xea, 0x29, 0x10, 0x92, 0x54, 0x59, 0xf5, 0x7e,
  0x8d, 0xdc, 0x02, 0x96, 0x6a, 0xbb, 0x26, 0xee, 0x3a, 0x92, 0x7a, 0xc5, 0x44
]);
pub const SPEC_7cecc6520a1f: BindingSpec = BindingSpec::new(
  ID_7cecc6520a1f,
  BindingKind::Direct,
  ABI_7cecc6520a1f,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_7cecc6520a1f {
  const SPEC: BindingSpec = SPEC_7cecc6520a1f;
}

pub struct Binding_85e22d844c51;
pub const ID_85e22d844c51: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GameMain",
  "IsInPvPInstance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GameMain.IsInPvPInstance~System.Boolean"
);
pub const ABI_85e22d844c51: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x96, 0x23, 0x93, 0xf1, 0x20, 0xe1, 0x33, 0xa8, 0x20, 0x17, 0x5c, 0x68, 0x04, 0xc3, 0xe7, 0x36, 0x03, 0x34,
  0x6e, 0x40, 0xfb, 0xdf, 0xea, 0xe3, 0x91, 0x4f, 0xf1, 0xfb, 0xd8, 0xa5, 0x1c
]);
pub const SPEC_85e22d844c51: BindingSpec = BindingSpec::new(
  ID_85e22d844c51,
  BindingKind::Direct,
  ABI_85e22d844c51,
  super::layouts_002::Layout_ace39ca47dae
);
impl Binding for Binding_85e22d844c51 {
  const SPEC: BindingSpec = SPEC_85e22d844c51;
}

pub struct Binding_8fac6c78e6cb;
pub const ID_8fac6c78e6cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Gauge",
  "JobGauge",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Gauge.JobGauge.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Gauge.JobGauge*"
);
pub const ABI_8fac6c78e6cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0x3f, 0xf7, 0xdc, 0xea, 0x88, 0x73, 0x51, 0xfc, 0x50, 0x3a, 0x04, 0x74, 0x41, 0x0f, 0x24, 0x1b, 0x61, 0x80,
  0xe6, 0x55, 0x1d, 0x98, 0x7a, 0xeb, 0xba, 0x0c, 0xef, 0x4a, 0x26, 0x9d, 0x3c
]);
pub const SPEC_8fac6c78e6cb: BindingSpec = BindingSpec::new(
  ID_8fac6c78e6cb,
  BindingKind::Virtual,
  ABI_8fac6c78e6cb,
  super::layouts_002::Layout_0c397a090941
);
impl Binding for Binding_8fac6c78e6cb {
  const SPEC: BindingSpec = SPEC_8fac6c78e6cb;
}

pub struct Binding_c18cdf8196c5;
pub const ID_c18cdf8196c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GcArmyManager",
  "GetMember",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GcArmyManager.GetMember(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.GcArmyMember*"
);
pub const ABI_c18cdf8196c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x9b, 0x04, 0x2e, 0x7f, 0x10, 0x1b, 0xb8, 0xc8, 0xb4, 0xc9, 0xa1, 0x5a, 0x7e, 0x0f, 0x8e, 0xce, 0x78, 0x13,
  0xca, 0x6b, 0x2b, 0xea, 0x7b, 0x74, 0x4a, 0x11, 0xb8, 0x85, 0x3a, 0xcb, 0x3e
]);
pub const SPEC_c18cdf8196c5: BindingSpec = BindingSpec::new(
  ID_c18cdf8196c5,
  BindingKind::Direct,
  ABI_c18cdf8196c5,
  super::layouts_002::Layout_6325aa28650f
);
impl Binding for Binding_c18cdf8196c5 {
  const SPEC: BindingSpec = SPEC_c18cdf8196c5;
}

pub struct Binding_b6b9a62f5f95;
pub const ID_b6b9a62f5f95: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GcArmyManager",
  "GetMemberCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GcArmyManager.GetMemberCount~System.UInt32"
);
pub const ABI_b6b9a62f5f95: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xce, 0xb7, 0x34, 0x33, 0x6b, 0xfe, 0x8f, 0xbc, 0x53, 0x27, 0xb8, 0xde, 0x01, 0x1f, 0xdf, 0x9d, 0x4a, 0x7e,
  0x8d, 0x13, 0xe2, 0x0e, 0x23, 0x5d, 0xca, 0x80, 0x64, 0xb5, 0x0e, 0xda, 0x8c
]);
pub const SPEC_b6b9a62f5f95: BindingSpec = BindingSpec::new(
  ID_b6b9a62f5f95,
  BindingKind::Direct,
  ABI_b6b9a62f5f95,
  super::layouts_002::Layout_6325aa28650f
);
impl Binding for Binding_b6b9a62f5f95 {
  const SPEC: BindingSpec = SPEC_b6b9a62f5f95;
}

pub struct Binding_743919ccd278;
pub const ID_743919ccd278: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "GcArmyManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GcArmyManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.GcArmyManager*"
);
pub const ABI_743919ccd278: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0xb0, 0x17, 0x09, 0xb9, 0x16, 0x03, 0xbb, 0xc5, 0xb2, 0x14, 0x34, 0xc9, 0x68, 0x32, 0x2e, 0x15, 0xfc, 0x83,
  0xf2, 0x25, 0xaf, 0x6e, 0xb5, 0xa1, 0xf2, 0xf4, 0x2b, 0xd5, 0x89, 0x80, 0x8a
]);
pub const SPEC_743919ccd278: BindingSpec = BindingSpec::new(
  ID_743919ccd278,
  BindingKind::Static,
  ABI_743919ccd278,
  super::layouts_002::Layout_6325aa28650f
);
impl Binding for Binding_743919ccd278 {
  const SPEC: BindingSpec = SPEC_743919ccd278;
}

pub struct Binding_09358749528b;
pub const ID_09358749528b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.GoldSaucer",
  "GoldSaucerManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.GoldSaucer.GoldSaucerManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.GoldSaucer.GoldSaucerManager*"
);
pub const ABI_09358749528b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xe5, 0x04, 0x8b, 0x3d, 0xdb, 0x13, 0x8e, 0x52, 0x3c, 0x8e, 0xa5, 0xa2, 0xc6, 0x5d, 0x52, 0xdd, 0x1d, 0xa3,
  0x22, 0x43, 0x7a, 0xac, 0xa0, 0x40, 0x74, 0x4b, 0x1a, 0x31, 0x84, 0x04, 0xe1
]);
pub const SPEC_09358749528b: BindingSpec = BindingSpec::new(
  ID_09358749528b,
  BindingKind::Static,
  ABI_09358749528b,
  super::layouts_002::Layout_0c2b562899a8
);
impl Binding for Binding_09358749528b {
  const SPEC: BindingSpec = SPEC_09358749528b;
}

pub struct Binding_330faadbd84e;
pub const ID_330faadbd84e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "GetAllianceMemberByGroupAndIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.GetAllianceMemberByGroupAndIndex(System.Int32,System.Int32)~FFXIVClientStructs.FFXIV.Client.Game.Group.PartyMember*"
);
pub const ABI_330faadbd84e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x39, 0xee, 0x22, 0xe8, 0x1c, 0xa7, 0x70, 0x3b, 0x07, 0x13, 0x66, 0x9e, 0x94, 0x19, 0x4c, 0x89, 0x5c, 0x49,
  0xde, 0x63, 0x33, 0x79, 0xc8, 0xf2, 0x5a, 0xf9, 0x60, 0x36, 0xbc, 0x6f, 0x3d
]);
pub const SPEC_330faadbd84e: BindingSpec = BindingSpec::new(
  ID_330faadbd84e,
  BindingKind::Direct,
  ABI_330faadbd84e,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_330faadbd84e {
  const SPEC: BindingSpec = SPEC_330faadbd84e;
}

pub struct Binding_e82dbf6fc9b6;
pub const ID_e82dbf6fc9b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "GetAllianceMemberByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.GetAllianceMemberByIndex(System.Int32)~FFXIVClientStructs.FFXIV.Client.Game.Group.PartyMember*"
);
pub const ABI_e82dbf6fc9b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x83, 0x5f, 0xf6, 0xdc, 0x33, 0x6d, 0xb0, 0xb7, 0x1a, 0x3f, 0x81, 0xb9, 0xd9, 0x5f, 0xd5, 0xde, 0x74, 0xa6,
  0x0f, 0x52, 0x21, 0x0e, 0xa3, 0x40, 0x76, 0xe6, 0x6a, 0x1f, 0xb9, 0x7d, 0x21
]);
pub const SPEC_e82dbf6fc9b6: BindingSpec = BindingSpec::new(
  ID_e82dbf6fc9b6,
  BindingKind::Direct,
  ABI_e82dbf6fc9b6,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_e82dbf6fc9b6 {
  const SPEC: BindingSpec = SPEC_e82dbf6fc9b6;
}

pub struct Binding_50dc4cd91ebb;
pub const ID_50dc4cd91ebb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "GetPartyMemberByContentId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.GetPartyMemberByContentId(System.UInt64)~FFXIVClientStructs.FFXIV.Client.Game.Group.PartyMember*"
);
pub const ABI_50dc4cd91ebb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x4b, 0xdd, 0x40, 0x8a, 0xf5, 0xf2, 0xe8, 0x5d, 0x71, 0xfa, 0xd7, 0xeb, 0xac, 0xbd, 0x40, 0xf3, 0x8f, 0x1e,
  0xc1, 0xdc, 0x9b, 0x87, 0xac, 0x3b, 0xdf, 0x85, 0x3e, 0xb3, 0x4a, 0x3b, 0x59
]);
pub const SPEC_50dc4cd91ebb: BindingSpec = BindingSpec::new(
  ID_50dc4cd91ebb,
  BindingKind::Direct,
  ABI_50dc4cd91ebb,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_50dc4cd91ebb {
  const SPEC: BindingSpec = SPEC_50dc4cd91ebb;
}

pub struct Binding_7fc66f407d96;
pub const ID_7fc66f407d96: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "GetPartyMemberByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.GetPartyMemberByEntityId(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.Group.PartyMember*"
);
pub const ABI_7fc66f407d96: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x7d, 0x17, 0xe3, 0x2c, 0x34, 0xcc, 0x89, 0x7a, 0x74, 0x0e, 0x6d, 0x57, 0x4e, 0x43, 0x71, 0xa2, 0xd8, 0xd0,
  0x30, 0x9c, 0xc7, 0xfa, 0x93, 0x98, 0x99, 0x61, 0x30, 0x6b, 0xec, 0xd1, 0x32
]);
pub const SPEC_7fc66f407d96: BindingSpec = BindingSpec::new(
  ID_7fc66f407d96,
  BindingKind::Direct,
  ABI_7fc66f407d96,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_7fc66f407d96 {
  const SPEC: BindingSpec = SPEC_7fc66f407d96;
}

pub struct Binding_d5360875ab5c;
pub const ID_d5360875ab5c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "GetPartyMemberByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.GetPartyMemberByIndex(System.Int32)~FFXIVClientStructs.FFXIV.Client.Game.Group.PartyMember*"
);
pub const ABI_d5360875ab5c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0b, 0x34, 0x9e, 0x78, 0x4a, 0x2f, 0x0f, 0xd6, 0x9f, 0x50, 0x6a, 0x46, 0x87, 0x56, 0xa2, 0xc3, 0x9e, 0xd8, 0x01,
  0xc8, 0x63, 0xab, 0x5f, 0xd6, 0xe3, 0x3e, 0x1c, 0x9b, 0xe2, 0xe5, 0x65, 0x70
]);
pub const SPEC_d5360875ab5c: BindingSpec = BindingSpec::new(
  ID_d5360875ab5c,
  BindingKind::Direct,
  ABI_d5360875ab5c,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_d5360875ab5c {
  const SPEC: BindingSpec = SPEC_d5360875ab5c;
}

pub struct Binding_2ada00a4444c;
pub const ID_2ada00a4444c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "IsCharacterInPartyByName",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.IsCharacterInPartyByName(System.Byte*)~System.Boolean"
);
pub const ABI_2ada00a4444c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x04, 0x28, 0xb7, 0xb5, 0x51, 0x2e, 0xae, 0x3e, 0x28, 0xff, 0x1d, 0x85, 0x16, 0x1c, 0x51, 0xb3, 0x41, 0xfe,
  0x3c, 0xff, 0xd3, 0xf9, 0x3b, 0x63, 0xbd, 0x9d, 0xe5, 0x5e, 0xca, 0x49, 0xd1
]);
pub const SPEC_2ada00a4444c: BindingSpec = BindingSpec::new(
  ID_2ada00a4444c,
  BindingKind::Direct,
  ABI_2ada00a4444c,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_2ada00a4444c {
  const SPEC: BindingSpec = SPEC_2ada00a4444c;
}

pub struct Binding_80a1a85d3f15;
pub const ID_80a1a85d3f15: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "IsEntityIdInAlliance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.IsEntityIdInAlliance(System.UInt32)~System.Boolean"
);
pub const ABI_80a1a85d3f15: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0xa8, 0x9b, 0xf3, 0xb9, 0x1c, 0x48, 0x0a, 0x2d, 0x84, 0xd6, 0x28, 0x50, 0x10, 0x9c, 0x84, 0x06, 0xac, 0x85,
  0x09, 0x0a, 0xb1, 0x66, 0xf6, 0xac, 0xa1, 0x91, 0x1d, 0x96, 0x12, 0x03, 0xdb
]);
pub const SPEC_80a1a85d3f15: BindingSpec = BindingSpec::new(
  ID_80a1a85d3f15,
  BindingKind::Direct,
  ABI_80a1a85d3f15,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_80a1a85d3f15 {
  const SPEC: BindingSpec = SPEC_80a1a85d3f15;
}

pub struct Binding_66e5883a48ad;
pub const ID_66e5883a48ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "IsEntityIdInParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.IsEntityIdInParty(System.UInt32)~System.Boolean"
);
pub const ABI_66e5883a48ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0x33, 0xb3, 0x2a, 0x11, 0x8f, 0xeb, 0xd8, 0xee, 0xc3, 0xa5, 0xba, 0x58, 0x43, 0x65, 0xbb, 0xf0, 0xa9, 0x23,
  0x81, 0x62, 0x4f, 0xe4, 0x40, 0x6d, 0xbc, 0x34, 0x2a, 0x80, 0xc8, 0x0c, 0x40
]);
pub const SPEC_66e5883a48ad: BindingSpec = BindingSpec::new(
  ID_66e5883a48ad,
  BindingKind::Direct,
  ABI_66e5883a48ad,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_66e5883a48ad {
  const SPEC: BindingSpec = SPEC_66e5883a48ad;
}

pub struct Binding_34c092366b4d;
pub const ID_34c092366b4d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Group",
  "Group",
  "IsEntityIdPartyLeader",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Group.GroupManager.Group.IsEntityIdPartyLeader(System.UInt32)~System.Boolean"
);
pub const ABI_34c092366b4d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x98, 0x03, 0xb7, 0x8f, 0x8d, 0xf9, 0xff, 0x4d, 0x52, 0x1c, 0x02, 0xcd, 0xd4, 0x14, 0x0a, 0xaf, 0x03, 0xd4,
  0x3b, 0xa4, 0xab, 0xd6, 0x56, 0x14, 0x17, 0xc8, 0xa2, 0x89, 0xd0, 0xec, 0x96
]);
pub const SPEC_34c092366b4d: BindingSpec = BindingSpec::new(
  ID_34c092366b4d,
  BindingKind::Direct,
  ABI_34c092366b4d,
  super::layouts_002::Layout_0a661b0d3a12
);
impl Binding for Binding_34c092366b4d {
  const SPEC: BindingSpec = SPEC_34c092366b4d;
}

pub struct Binding_f34329bcd7a6;
pub const ID_f34329bcd7a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HWDManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HWDManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.HWDManager*"
);
pub const ABI_f34329bcd7a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0x48, 0x7b, 0x85, 0xc8, 0xd8, 0x9b, 0xf2, 0x64, 0xe4, 0xb7, 0xe8, 0x2b, 0x82, 0xf7, 0x3c, 0xe0, 0xe5, 0x6f,
  0x64, 0xfe, 0x50, 0xfc, 0xe7, 0xda, 0xea, 0x2b, 0x65, 0x73, 0xcd, 0x16, 0x62
]);
pub const SPEC_f34329bcd7a6: BindingSpec = BindingSpec::new(
  ID_f34329bcd7a6,
  BindingKind::Static,
  ABI_f34329bcd7a6,
  super::layouts_002::Layout_ea0139b74135
);
impl Binding for Binding_f34329bcd7a6 {
  const SPEC: BindingSpec = SPEC_f34329bcd7a6;
}

pub struct Binding_971f8c4e9214;
pub const ID_971f8c4e9214: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetAirshipSurveyDuration",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetAirshipSurveyDuration(System.Byte,System.Int16)~System.UInt32"
);
pub const ABI_971f8c4e9214: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0xb4, 0x3b, 0x94, 0xaf, 0x8c, 0x96, 0xdb, 0x8a, 0xef, 0x46, 0x94, 0xe3, 0x8e, 0x67, 0x2f, 0x9e, 0x3c, 0x4a,
  0xb0, 0x67, 0x01, 0x8f, 0x63, 0x7d, 0xb9, 0xb2, 0xbf, 0x22, 0x63, 0x9f, 0x7a
]);
pub const SPEC_971f8c4e9214: BindingSpec = BindingSpec::new(
  ID_971f8c4e9214,
  BindingKind::Direct,
  ABI_971f8c4e9214,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_971f8c4e9214 {
  const SPEC: BindingSpec = SPEC_971f8c4e9214;
}

pub struct Binding_4cf1fdff9f36;
pub const ID_4cf1fdff9f36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetAirshipVoyageTimeAndDistance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetAirshipVoyageTimeAndDistance(System.Byte,System.Byte,System.Int16,System.UInt32*,System.UInt32*)~System.Int32"
);
pub const ABI_4cf1fdff9f36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0x8f, 0x1b, 0x9f, 0xc8, 0xaa, 0xbe, 0xee, 0x38, 0xf5, 0x8b, 0x1c, 0xd3, 0xb7, 0x59, 0x5b, 0x86, 0xb7, 0x1b,
  0x13, 0xa8, 0x53, 0xcf, 0x34, 0x90, 0x9c, 0xc2, 0xef, 0xfa, 0xa4, 0x82, 0xa3
]);
pub const SPEC_4cf1fdff9f36: BindingSpec = BindingSpec::new(
  ID_4cf1fdff9f36,
  BindingKind::Direct,
  ABI_4cf1fdff9f36,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_4cf1fdff9f36 {
  const SPEC: BindingSpec = SPEC_4cf1fdff9f36;
}
