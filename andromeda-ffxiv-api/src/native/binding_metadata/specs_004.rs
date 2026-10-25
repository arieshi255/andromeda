#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_acf0b23d40ad;
pub const ID_acf0b23d40ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetEventItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetEventItemId~System.UInt32"
);
pub const ABI_acf0b23d40ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x03, 0x2d, 0x88, 0x33, 0xad, 0x50, 0x83, 0x9d, 0x69, 0xa4, 0x92, 0xf2, 0x7f, 0xdc, 0x43, 0xdb, 0x3f, 0xfc,
  0x23, 0xc0, 0x51, 0x3f, 0x59, 0x58, 0x77, 0x78, 0x74, 0x5d, 0x20, 0xc8, 0x95
]);
pub const SPEC_acf0b23d40ad: BindingSpec = BindingSpec::new(
  ID_acf0b23d40ad,
  BindingKind::Virtual,
  ABI_acf0b23d40ad,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_acf0b23d40ad {
  const SPEC: BindingSpec = SPEC_acf0b23d40ad;
}

pub struct Binding_6357cdc39624;
pub const ID_6357cdc39624: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetMassivePcContentTodos",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetMassivePcContentTodos(System.Int32)~FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.Event.MassivePcContentTodo}*"
);
pub const ABI_6357cdc39624: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x37, 0xe5, 0x1c, 0x7b, 0xe0, 0xc7, 0xa8, 0x30, 0x08, 0x5c, 0xc3, 0x3e, 0x68, 0x7e, 0x48, 0x9b, 0x71, 0xdb,
  0xbd, 0xf9, 0x67, 0x04, 0xf1, 0x1d, 0x6d, 0xd0, 0x2b, 0x34, 0xa7, 0x23, 0xf1
]);
pub const SPEC_6357cdc39624: BindingSpec = BindingSpec::new(
  ID_6357cdc39624,
  BindingKind::Virtual,
  ABI_6357cdc39624,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_6357cdc39624 {
  const SPEC: BindingSpec = SPEC_6357cdc39624;
}

pub struct Binding_666a64aa0f6e;
pub const ID_666a64aa0f6e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetNameplateIconForObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetNameplateIconForObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.UInt32"
);
pub const ABI_666a64aa0f6e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xab, 0x9a, 0x61, 0xb6, 0x9f, 0x0e, 0xf7, 0x31, 0xc5, 0x5c, 0x44, 0xaf, 0xba, 0x64, 0xbd, 0x27, 0xd0, 0xce,
  0xcc, 0xc6, 0xd1, 0x7c, 0x1d, 0x65, 0x92, 0xae, 0xa3, 0x7d, 0x91, 0xca, 0xce
]);
pub const SPEC_666a64aa0f6e: BindingSpec = BindingSpec::new(
  ID_666a64aa0f6e,
  BindingKind::Virtual,
  ABI_666a64aa0f6e,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_666a64aa0f6e {
  const SPEC: BindingSpec = SPEC_666a64aa0f6e;
}

pub struct Binding_bdd834f669d9;
pub const ID_bdd834f669d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetRecommendedLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetRecommendedLevel~System.Int32"
);
pub const ABI_bdd834f669d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x6a, 0x9d, 0x78, 0x9a, 0x91, 0xe4, 0x72, 0x48, 0x12, 0xf7, 0xee, 0xf0, 0x11, 0x3b, 0xf7, 0xfb, 0x91, 0xfe,
  0xc8, 0x4a, 0x9d, 0x9e, 0x96, 0xa4, 0x60, 0xc5, 0xfa, 0xa8, 0x64, 0x99, 0x75
]);
pub const SPEC_bdd834f669d9: BindingSpec = BindingSpec::new(
  ID_bdd834f669d9,
  BindingKind::Virtual,
  ABI_bdd834f669d9,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_bdd834f669d9 {
  const SPEC: BindingSpec = SPEC_bdd834f669d9;
}

pub struct Binding_670a46a18920;
pub const ID_670a46a18920: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetReliefText",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetReliefText(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_670a46a18920: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x32, 0x67, 0x89, 0x40, 0xd6, 0xbf, 0x28, 0x23, 0xd6, 0x63, 0xa0, 0x5b, 0x84, 0x1c, 0x0a, 0x0c, 0xc0, 0xed,
  0xe9, 0x4c, 0x3c, 0x2b, 0x82, 0x83, 0x75, 0x94, 0xd0, 0x20, 0x7e, 0x6c, 0x13
]);
pub const SPEC_670a46a18920: BindingSpec = BindingSpec::new(
  ID_670a46a18920,
  BindingKind::Virtual,
  ABI_670a46a18920,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_670a46a18920 {
  const SPEC: BindingSpec = SPEC_670a46a18920;
}

pub struct Binding_33957d90133d;
pub const ID_33957d90133d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetTimeRemaining",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetTimeRemaining(System.Int32)~System.Int32"
);
pub const ABI_33957d90133d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0xda, 0xe6, 0x3a, 0x52, 0x29, 0x56, 0x6e, 0xce, 0xe7, 0xf6, 0x66, 0xae, 0x88, 0x24, 0x48, 0xcd, 0x4f, 0x9c,
  0xa5, 0x11, 0x19, 0x0d, 0x4a, 0x48, 0x04, 0x72, 0x63, 0x30, 0x07, 0xc0, 0x15
]);
pub const SPEC_33957d90133d: BindingSpec = BindingSpec::new(
  ID_33957d90133d,
  BindingKind::Virtual,
  ABI_33957d90133d,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_33957d90133d {
  const SPEC: BindingSpec = SPEC_33957d90133d;
}

pub struct Binding_72c28d68fa12;
pub const ID_72c28d68fa12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetTitle",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetTitle(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_72c28d68fa12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x4d, 0x2f, 0x81, 0x9e, 0x13, 0xb3, 0x45, 0x9b, 0x50, 0x6b, 0xce, 0x6d, 0xd9, 0x98, 0x7a, 0xb1, 0x7a, 0x53,
  0xea, 0xf2, 0x55, 0xee, 0x15, 0x8c, 0x19, 0x1f, 0xcb, 0xaf, 0xb3, 0x91, 0xb4
]);
pub const SPEC_72c28d68fa12: BindingSpec = BindingSpec::new(
  ID_72c28d68fa12,
  BindingKind::Virtual,
  ABI_72c28d68fa12,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_72c28d68fa12 {
  const SPEC: BindingSpec = SPEC_72c28d68fa12;
}

pub struct Binding_2fee96bcb2ef;
pub const ID_2fee96bcb2ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "HandleMenuResult",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.HandleMenuResult(System.Int32,System.Int32)"
);
pub const ABI_2fee96bcb2ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xc9, 0xe8, 0x7a, 0x94, 0x5d, 0x80, 0x42, 0xfc, 0xb0, 0x16, 0xb1, 0x98, 0x26, 0xea, 0xdb, 0x8d, 0x0b, 0x80,
  0xe4, 0xaf, 0x6f, 0x45, 0x37, 0x20, 0x82, 0xbc, 0x04, 0x0c, 0x3f, 0xd4, 0x9e
]);
pub const SPEC_2fee96bcb2ef: BindingSpec = BindingSpec::new(
  ID_2fee96bcb2ef,
  BindingKind::Virtual,
  ABI_2fee96bcb2ef,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_2fee96bcb2ef {
  const SPEC: BindingSpec = SPEC_2fee96bcb2ef;
}

pub struct Binding_0833d91ae1f7;
pub const ID_0833d91ae1f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "HandleStartOrEndCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.HandleStartOrEndCommand(System.UInt32)"
);
pub const ABI_0833d91ae1f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xb3, 0x2a, 0x35, 0x67, 0xf6, 0xb3, 0x47, 0xa9, 0xd5, 0x3d, 0x8d, 0xb8, 0x5e, 0x8a, 0xd5, 0xc0, 0x88, 0x09,
  0xc4, 0x30, 0xff, 0xd0, 0x73, 0xc0, 0x20, 0xbf, 0x5d, 0xc3, 0xb4, 0xe8, 0x92
]);
pub const SPEC_0833d91ae1f7: BindingSpec = BindingSpec::new(
  ID_0833d91ae1f7,
  BindingKind::Virtual,
  ABI_0833d91ae1f7,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_0833d91ae1f7 {
  const SPEC: BindingSpec = SPEC_0833d91ae1f7;
}

pub struct Binding_51b405fc7c28;
pub const ID_51b405fc7c28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "HasTimer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.HasTimer~System.Boolean"
);
pub const ABI_51b405fc7c28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x03, 0x19, 0xa5, 0xa2, 0x38, 0x90, 0x43, 0x3d, 0xda, 0x01, 0xa4, 0x0a, 0xd3, 0xa2, 0x1e, 0xe8, 0xb9, 0xb5,
  0x5d, 0x18, 0x6d, 0xb4, 0xdb, 0x61, 0x0d, 0x0e, 0x63, 0x50, 0x9b, 0xe9, 0x7e
]);
pub const SPEC_51b405fc7c28: BindingSpec = BindingSpec::new(
  ID_51b405fc7c28,
  BindingKind::Virtual,
  ABI_51b405fc7c28,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_51b405fc7c28 {
  const SPEC: BindingSpec = SPEC_51b405fc7c28;
}

pub struct Binding_8e175ef40d66;
pub const ID_8e175ef40d66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "IsActive",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.IsActive(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.Boolean"
);
pub const ABI_8e175ef40d66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x8c, 0x71, 0x4c, 0x20, 0x94, 0x2b, 0x35, 0xac, 0x6d, 0x0c, 0xea, 0x64, 0x68, 0xce, 0xe6, 0xb3, 0x0f, 0x68,
  0x14, 0xc9, 0x67, 0x2f, 0x60, 0x09, 0x17, 0x9e, 0xdf, 0x3e, 0x20, 0x26, 0x31
]);
pub const SPEC_8e175ef40d66: BindingSpec = BindingSpec::new(
  ID_8e175ef40d66,
  BindingKind::Virtual,
  ABI_8e175ef40d66,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_8e175ef40d66 {
  const SPEC: BindingSpec = SPEC_8e175ef40d66;
}

pub struct Binding_5c6a22f39bd8;
pub const ID_5c6a22f39bd8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessActionTimelineCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessActionTimelineCallback(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.UInt16,System.UInt64)"
);
pub const ABI_5c6a22f39bd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x31, 0x36, 0x5d, 0x93, 0x7a, 0x93, 0x81, 0xfb, 0xfb, 0x36, 0xc7, 0x01, 0xee, 0xf0, 0x9c, 0x20, 0x57, 0x25,
  0xe1, 0xe8, 0x0a, 0x4a, 0x53, 0x83, 0xcb, 0x83, 0xba, 0xb0, 0x2e, 0x82, 0xcb
]);
pub const SPEC_5c6a22f39bd8: BindingSpec = BindingSpec::new(
  ID_5c6a22f39bd8,
  BindingKind::Virtual,
  ABI_5c6a22f39bd8,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_5c6a22f39bd8 {
  const SPEC: BindingSpec = SPEC_5c6a22f39bd8;
}

pub struct Binding_efec87c4cf61;
pub const ID_efec87c4cf61: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessDirectorUpdate(System.UInt32*)"
);
pub const ABI_efec87c4cf61: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x72, 0x9d, 0x33, 0xee, 0xf3, 0xdd, 0xd1, 0x53, 0x1b, 0xaa, 0xfd, 0x05, 0x5a, 0xbc, 0x0b, 0x9d, 0xa1, 0xf3,
  0x40, 0x3f, 0xbe, 0x7a, 0xc5, 0xef, 0x0c, 0xbe, 0x78, 0xfc, 0x42, 0xd7, 0x2d
]);
pub const SPEC_efec87c4cf61: BindingSpec = BindingSpec::new(
  ID_efec87c4cf61,
  BindingKind::Virtual,
  ABI_efec87c4cf61,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_efec87c4cf61 {
  const SPEC: BindingSpec = SPEC_efec87c4cf61;
}

pub struct Binding_621d6a4b9c04;
pub const ID_621d6a4b9c04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessEnterTerritory",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessEnterTerritory(System.UInt16)"
);
pub const ABI_621d6a4b9c04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xa7, 0xa8, 0x2b, 0x0f, 0x8c, 0x5f, 0x15, 0xba, 0x1d, 0x1f, 0x12, 0x34, 0x5b, 0x63, 0x66, 0xd6, 0x47, 0xd7,
  0x0b, 0x32, 0x94, 0x2e, 0x37, 0xba, 0xec, 0xf1, 0x7b, 0x18, 0xd1, 0x52, 0x15
]);
pub const SPEC_621d6a4b9c04: BindingSpec = BindingSpec::new(
  ID_621d6a4b9c04,
  BindingKind::Virtual,
  ABI_621d6a4b9c04,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_621d6a4b9c04 {
  const SPEC: BindingSpec = SPEC_621d6a4b9c04;
}

pub struct Binding_8802b929d9e2;
pub const ID_8802b929d9e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessEventSceneTask",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessEventSceneTask(System.UInt32)~System.Boolean"
);
pub const ABI_8802b929d9e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x74, 0x58, 0x24, 0xc5, 0x62, 0x20, 0xfd, 0xe3, 0x19, 0x67, 0x7b, 0x76, 0x43, 0x36, 0xc7, 0xbd, 0x1c, 0x5c,
  0x45, 0x88, 0x38, 0x8c, 0xc1, 0x23, 0x57, 0x3c, 0xad, 0x8e, 0xa5, 0x2d, 0xba
]);
pub const SPEC_8802b929d9e2: BindingSpec = BindingSpec::new(
  ID_8802b929d9e2,
  BindingKind::Virtual,
  ABI_8802b929d9e2,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_8802b929d9e2 {
  const SPEC: BindingSpec = SPEC_8802b929d9e2;
}

pub struct Binding_7070c1bc57bf;
pub const ID_7070c1bc57bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessEventSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessEventSpecificDirectorUpdate(System.UInt32,System.UInt32,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_7070c1bc57bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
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
  0x4b, 0xb9, 0xe0, 0x2c, 0x98, 0x0f, 0x3d, 0x5a, 0xe6, 0xe0, 0xb0, 0x6a, 0x79, 0x11, 0x5d, 0xa3, 0x74, 0x5d, 0x36,
  0x0e, 0x24, 0x38, 0xda, 0x95, 0xda, 0xaf, 0x93, 0xbe, 0xd4, 0x4e, 0x3f, 0xa7
]);
pub const SPEC_7070c1bc57bf: BindingSpec = BindingSpec::new(
  ID_7070c1bc57bf,
  BindingKind::Virtual,
  ABI_7070c1bc57bf,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_7070c1bc57bf {
  const SPEC: BindingSpec = SPEC_7070c1bc57bf;
}

pub struct Binding_4e1e91c7180b;
pub const ID_4e1e91c7180b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessFormatStringCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessFormatStringCallback(System.Boolean,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64)"
);
pub const ABI_4e1e91c7180b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0x60, 0x8d, 0xe6, 0xf6, 0x73, 0xe7, 0x1f, 0xe8, 0xaa, 0xd8, 0xce, 0x91, 0xa9, 0xbd, 0x01, 0x00, 0xb0, 0x0d,
  0x29, 0xe6, 0x70, 0x1c, 0x97, 0x28, 0xaf, 0x70, 0xab, 0xa7, 0x13, 0xdb, 0x1e
]);
pub const SPEC_4e1e91c7180b: BindingSpec = BindingSpec::new(
  ID_4e1e91c7180b,
  BindingKind::Virtual,
  ABI_4e1e91c7180b,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_4e1e91c7180b {
  const SPEC: BindingSpec = SPEC_4e1e91c7180b;
}

pub struct Binding_6e2949445336;
pub const ID_6e2949445336: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ProcessYield",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ProcessYield(System.Int16,System.Byte,System.Int32*,System.Byte)"
);
pub const ABI_6e2949445336: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf6, 0xe1, 0x59, 0x0c, 0x0f, 0xc5, 0x33, 0x48, 0xa8, 0x71, 0x90, 0xbf, 0x08, 0x33, 0x8e, 0xb3, 0xee, 0x5f, 0x9e,
  0x58, 0x58, 0xc3, 0xbf, 0x20, 0xc9, 0x68, 0x13, 0x3d, 0x27, 0xb8, 0xf3, 0x48
]);
pub const SPEC_6e2949445336: BindingSpec = BindingSpec::new(
  ID_6e2949445336,
  BindingKind::Virtual,
  ABI_6e2949445336,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_6e2949445336 {
  const SPEC: BindingSpec = SPEC_6e2949445336;
}

pub struct Binding_d3ba7869022b;
pub const ID_d3ba7869022b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "QueueActionTimelineCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.QueueActionTimelineCallback(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.UInt16,System.UInt64)~System.Boolean"
);
pub const ABI_d3ba7869022b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xa9, 0x2f, 0xad, 0x67, 0x30, 0xe7, 0xf9, 0x03, 0x71, 0x1e, 0xbc, 0x48, 0xe9, 0x32, 0x1e, 0x75, 0x48, 0xe8,
  0x4b, 0xe9, 0xfa, 0xa6, 0xa0, 0xff, 0x4a, 0x07, 0x16, 0x3c, 0xdc, 0x35, 0xf5
]);
pub const SPEC_d3ba7869022b: BindingSpec = BindingSpec::new(
  ID_d3ba7869022b,
  BindingKind::Direct,
  ABI_d3ba7869022b,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_d3ba7869022b {
  const SPEC: BindingSpec = SPEC_d3ba7869022b;
}

pub struct Binding_503c2448052b;
pub const ID_503c2448052b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "QueueFormatStringCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.QueueFormatStringCallback(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Component.Text.TextParameter}*,System.UInt64)~System.Boolean"
);
pub const ABI_503c2448052b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x32, 0x4c, 0x19, 0x23, 0x64, 0xc6, 0x33, 0xfb, 0x83, 0x04, 0xcb, 0x6d, 0x2d, 0xb5, 0xeb, 0xb0, 0x32, 0x91,
  0xbb, 0xfc, 0x37, 0xe9, 0x23, 0xe7, 0x2a, 0x0a, 0x47, 0xe6, 0x97, 0x37, 0x84
]);
pub const SPEC_503c2448052b: BindingSpec = BindingSpec::new(
  ID_503c2448052b,
  BindingKind::Direct,
  ABI_503c2448052b,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_503c2448052b {
  const SPEC: BindingSpec = SPEC_503c2448052b;
}

pub struct Binding_c8a3b79400ed;
pub const ID_c8a3b79400ed: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ResetState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ResetState(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_c8a3b79400ed: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xa3, 0x42, 0xd0, 0x13, 0xd9, 0x9d, 0x15, 0xd1, 0x10, 0xb5, 0x55, 0x9a, 0x6a, 0xb6, 0xbb, 0x75, 0xed, 0x34,
  0xf5, 0x68, 0xd9, 0x4f, 0x9d, 0x56, 0xe2, 0x6a, 0xb2, 0xf6, 0x8e, 0x58, 0xba
]);
pub const SPEC_c8a3b79400ed: BindingSpec = BindingSpec::new(
  ID_c8a3b79400ed,
  BindingKind::Virtual,
  ABI_c8a3b79400ed,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_c8a3b79400ed {
  const SPEC: BindingSpec = SPEC_c8a3b79400ed;
}

pub struct Binding_e0f9f5a3c8f2;
pub const ID_e0f9f5a3c8f2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "ShouldDismissOrnament",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.ShouldDismissOrnament~System.Boolean"
);
pub const ABI_e0f9f5a3c8f2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xef, 0xf9, 0x13, 0x58, 0x0c, 0x95, 0xb2, 0xff, 0xac, 0x47, 0xb2, 0x8c, 0x38, 0x64, 0x0f, 0x01, 0x14, 0xed,
  0x96, 0x54, 0x16, 0x7b, 0x0f, 0x92, 0x71, 0x44, 0x0d, 0xbc, 0xeb, 0x50, 0x14
]);
pub const SPEC_e0f9f5a3c8f2: BindingSpec = BindingSpec::new(
  ID_e0f9f5a3c8f2,
  BindingKind::Virtual,
  ABI_e0f9f5a3c8f2,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_e0f9f5a3c8f2 {
  const SPEC: BindingSpec = SPEC_e0f9f5a3c8f2;
}

pub struct Binding_c9dbb07b150c;
pub const ID_c9dbb07b150c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "UpdateSharedTimelineState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.UpdateSharedTimelineState(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.UInt16,System.UInt16,System.UInt64)"
);
pub const ABI_c9dbb07b150c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x6e, 0x1b, 0x60, 0x92, 0x64, 0xab, 0x1b, 0x01, 0x03, 0xe5, 0x34, 0x87, 0x99, 0xec, 0x9d, 0x22, 0xd6, 0x6e,
  0x86, 0x4c, 0x19, 0x14, 0xf7, 0x55, 0x93, 0x38, 0x07, 0xca, 0xc4, 0xd8, 0x9f
]);
pub const SPEC_c9dbb07b150c: BindingSpec = BindingSpec::new(
  ID_c9dbb07b150c,
  BindingKind::Virtual,
  ABI_c9dbb07b150c,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_c9dbb07b150c {
  const SPEC: BindingSpec = SPEC_c9dbb07b150c;
}

pub struct Binding_314a910ece0d;
pub const ID_314a910ece0d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "UpdateTargetableStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.UpdateTargetableStatus"
);
pub const ABI_314a910ece0d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x37, 0x09, 0x61, 0x38, 0x50, 0xd8, 0xa7, 0xfe, 0x51, 0x2a, 0x17, 0xcb, 0x40, 0x52, 0x46, 0x2b, 0x76, 0x49,
  0xe0, 0xaf, 0x0d, 0xa4, 0xd4, 0x4b, 0x93, 0x46, 0x0e, 0x72, 0x13, 0xa2, 0x6d
]);
pub const SPEC_314a910ece0d: BindingSpec = BindingSpec::new(
  ID_314a910ece0d,
  BindingKind::Virtual,
  ABI_314a910ece0d,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_314a910ece0d {
  const SPEC: BindingSpec = SPEC_314a910ece0d;
}

pub struct Binding_a3fd457ab0c0;
pub const ID_a3fd457ab0c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "UpdateTimelinesByBitmask",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.UpdateTimelinesByBitmask(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.UInt32,System.UInt32,System.UInt64)"
);
pub const ABI_a3fd457ab0c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0x74, 0x06, 0x78, 0xe1, 0x3d, 0xe4, 0x72, 0xb4, 0x34, 0x71, 0x6a, 0xa2, 0xfa, 0xd1, 0x75, 0x1f, 0xf7, 0x58,
  0xb6, 0xb7, 0x31, 0x54, 0x14, 0xf2, 0x08, 0x69, 0x0f, 0x95, 0xc8, 0xdf, 0x57
]);
pub const SPEC_a3fd457ab0c0: BindingSpec = BindingSpec::new(
  ID_a3fd457ab0c0,
  BindingKind::Virtual,
  ABI_a3fd457ab0c0,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_a3fd457ab0c0 {
  const SPEC: BindingSpec = SPEC_a3fd457ab0c0;
}

pub struct Binding_0cddee80ba80;
pub const ID_0cddee80ba80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandlerSelector",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandlerSelector.Instance~FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandlerSelector*"
);
pub const ABI_0cddee80ba80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0xf2, 0xb3, 0x1a, 0x54, 0xa2, 0x58, 0x28, 0x0b, 0x19, 0xb7, 0x70, 0x68, 0x6b, 0xbb, 0x7a, 0xba, 0x15, 0x0c,
  0xdf, 0xc6, 0xce, 0x2f, 0x75, 0x17, 0x7b, 0xc5, 0x6e, 0x46, 0xb4, 0xa8, 0xdf
]);
pub const SPEC_0cddee80ba80: BindingSpec = BindingSpec::new(
  ID_0cddee80ba80,
  BindingKind::Static,
  ABI_0cddee80ba80,
  super::layouts_002::Layout_32cd6bde70f8
);
impl Binding for Binding_0cddee80ba80 {
  const SPEC: BindingSpec = SPEC_0cddee80ba80;
}

pub struct Binding_a1943b5c9d1c;
pub const ID_a1943b5c9d1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventSceneModuleTaskManager",
  "AddGroupPoseTask",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventSceneModuleTaskManager.AddGroupPoseTask(FFXIVClientStructs.FFXIV.Client.Game.Event.EventSceneTaskInterface*)"
);
pub const ABI_a1943b5c9d1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x94, 0xc3, 0x9b, 0x92, 0x34, 0x5a, 0x01, 0xc2, 0x3f, 0xe0, 0x7c, 0xf7, 0xbe, 0xb3, 0x2b, 0x30, 0x1f, 0x8d,
  0x97, 0xc8, 0x6c, 0x2d, 0x98, 0x2e, 0x50, 0x00, 0xc2, 0x67, 0x87, 0xdf, 0x43
]);
pub const SPEC_a1943b5c9d1c: BindingSpec = BindingSpec::new(
  ID_a1943b5c9d1c,
  BindingKind::Direct,
  ABI_a1943b5c9d1c,
  super::layouts_002::Layout_25d115192025
);
impl Binding for Binding_a1943b5c9d1c {
  const SPEC: BindingSpec = SPEC_a1943b5c9d1c;
}

pub struct Binding_b5a7cbc0aacf;
pub const ID_b5a7cbc0aacf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventSceneModuleTaskManager",
  "AddTask",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventSceneModuleTaskManager.AddTask(FFXIVClientStructs.FFXIV.Client.Game.Event.EventSceneTaskInterface*)"
);
pub const ABI_b5a7cbc0aacf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x0d, 0x54, 0x04, 0x3d, 0x27, 0x14, 0x78, 0x52, 0x0d, 0xaa, 0xb3, 0x9c, 0x2a, 0xc3, 0x95, 0x1d, 0x05, 0x23,
  0xe7, 0x10, 0xd5, 0x9a, 0xab, 0x5c, 0x06, 0xa0, 0xd7, 0x61, 0x5c, 0x61, 0x1d
]);
pub const SPEC_b5a7cbc0aacf: BindingSpec = BindingSpec::new(
  ID_b5a7cbc0aacf,
  BindingKind::Direct,
  ABI_b5a7cbc0aacf,
  super::layouts_002::Layout_25d115192025
);
impl Binding for Binding_b5a7cbc0aacf {
  const SPEC: BindingSpec = SPEC_b5a7cbc0aacf;
}

pub struct Binding_5ec0c11af03f;
pub const ID_5ec0c11af03f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "FishingEventHandler",
  "PlayAnimation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.FishingEventHandler.PlayAnimation(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.UInt16,System.UInt64)~System.Boolean"
);
pub const ABI_5ec0c11af03f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x7f, 0x2e, 0x19, 0x5d, 0x3d, 0x07, 0x81, 0x43, 0x40, 0xb4, 0x96, 0x0b, 0xa8, 0xba, 0x64, 0x39, 0xbe, 0x7e,
  0x74, 0xa9, 0xc1, 0x2d, 0x3a, 0x60, 0xdf, 0xda, 0x3e, 0x86, 0x2f, 0x19, 0xf0
]);
pub const SPEC_5ec0c11af03f: BindingSpec = BindingSpec::new(
  ID_5ec0c11af03f,
  BindingKind::Virtual,
  ABI_5ec0c11af03f,
  super::layouts_002::Layout_02e8189473d4
);
impl Binding for Binding_5ec0c11af03f {
  const SPEC: BindingSpec = SPEC_5ec0c11af03f;
}

pub struct Binding_28e5133343dc;
pub const ID_28e5133343dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "FormatStringCallbackInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallbackInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallbackInterface*"
);
pub const ABI_28e5133343dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0x34, 0xff, 0xe2, 0xc6, 0x3c, 0x70, 0x5b, 0x51, 0x07, 0x02, 0x9d, 0x9b, 0xc1, 0x98, 0x8a, 0xf7, 0x2f, 0xf0,
  0x4c, 0x7f, 0x36, 0xd1, 0x03, 0x5f, 0x7a, 0xb7, 0x4b, 0x08, 0xbc, 0x3f, 0xbc
]);
pub const SPEC_28e5133343dc: BindingSpec = BindingSpec::new(
  ID_28e5133343dc,
  BindingKind::Virtual,
  ABI_28e5133343dc,
  super::layouts_002::Layout_009de4e1c21d
);
impl Binding for Binding_28e5133343dc {
  const SPEC: BindingSpec = SPEC_28e5133343dc;
}

pub struct Binding_0e8b8d9a7cd5;
pub const ID_0e8b8d9a7cd5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "FormatStringCallbackInterface",
  "HandleCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.FormatStringCallbackInterface.HandleCallback(System.Boolean,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt64)"
);
pub const ABI_0e8b8d9a7cd5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0x77, 0x66, 0xdc, 0x41, 0x63, 0xae, 0xc7, 0x6c, 0x79, 0x77, 0xb2, 0xee, 0x9b, 0x7f, 0x8e, 0x54, 0xab, 0x56,
  0xeb, 0x28, 0x32, 0x01, 0x17, 0x2c, 0xb6, 0xe2, 0xf5, 0x53, 0xbd, 0x76, 0x07
]);
pub const SPEC_0e8b8d9a7cd5: BindingSpec = BindingSpec::new(
  ID_0e8b8d9a7cd5,
  BindingKind::Virtual,
  ABI_0e8b8d9a7cd5,
  super::layouts_002::Layout_009de4e1c21d
);
impl Binding for Binding_0e8b8d9a7cd5 {
  const SPEC: BindingSpec = SPEC_0e8b8d9a7cd5;
}

pub struct Binding_e57ed33d5b04;
pub const ID_e57ed33d5b04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GatheringEventHandler",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GatheringEventHandler.Setup(System.UInt32,System.Void*,FFXIVClientStructs.FFXIV.Client.Game.Object.GatheringPointObject*)"
);
pub const ABI_e57ed33d5b04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x04, 0xf9, 0x49, 0xda, 0x6e, 0xb0, 0x3b, 0x72, 0xe1, 0x42, 0x1b, 0x6f, 0x1b, 0x01, 0x85, 0x27, 0x0f, 0x65,
  0xe0, 0xda, 0x58, 0x1b, 0x63, 0x81, 0xaa, 0x1c, 0x2e, 0x36, 0xda, 0x23, 0x14
]);
pub const SPEC_e57ed33d5b04: BindingSpec = BindingSpec::new(
  ID_e57ed33d5b04,
  BindingKind::Direct,
  ABI_e57ed33d5b04,
  super::layouts_002::Layout_b34096b4bffa
);
impl Binding for Binding_e57ed33d5b04 {
  const SPEC: BindingSpec = SPEC_e57ed33d5b04;
}

pub struct Binding_520fe615836c;
pub const ID_520fe615836c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "BeginAgentGame",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.BeginAgentGame"
);
pub const ABI_520fe615836c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xd0, 0xa2, 0x60, 0xda, 0x01, 0xf1, 0x08, 0x88, 0x96, 0x6e, 0x76, 0xb8, 0x95, 0x7e, 0xf2, 0x96, 0xa2, 0xae,
  0x5f, 0x68, 0x30, 0xd8, 0x57, 0xef, 0xbf, 0xbc, 0x7f, 0xf1, 0x6c, 0xc3, 0xdb
]);
pub const SPEC_520fe615836c: BindingSpec = BindingSpec::new(
  ID_520fe615836c,
  BindingKind::Direct,
  ABI_520fe615836c,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_520fe615836c {
  const SPEC: BindingSpec = SPEC_520fe615836c;
}

pub struct Binding_b9ffa26db6b3;
pub const ID_b9ffa26db6b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "ClearEventSceneTasks",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.ClearEventSceneTasks"
);
pub const ABI_b9ffa26db6b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0xd5, 0xf7, 0xf0, 0x8a, 0x9c, 0x58, 0xe8, 0x8d, 0xa0, 0xb9, 0x13, 0xb0, 0xea, 0xf3, 0x63, 0x9f, 0x1b, 0x81,
  0xd7, 0x87, 0xb5, 0x3b, 0xbb, 0x0e, 0xee, 0x36, 0x7c, 0x88, 0x3d, 0x9a, 0xb7
]);
pub const SPEC_b9ffa26db6b3: BindingSpec = BindingSpec::new(
  ID_b9ffa26db6b3,
  BindingKind::Direct,
  ABI_b9ffa26db6b3,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_b9ffa26db6b3 {
  const SPEC: BindingSpec = SPEC_b9ffa26db6b3;
}

pub struct Binding_14b976f5c5f3;
pub const ID_14b976f5c5f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "CloseGameUI",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.CloseGameUI"
);
pub const ABI_14b976f5c5f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x9f, 0xd0, 0xac, 0x84, 0x9d, 0x2b, 0x79, 0x4e, 0x41, 0x01, 0xff, 0x31, 0x19, 0xed, 0x57, 0xcf, 0x00, 0x20,
  0x3e, 0xe7, 0x5b, 0x07, 0x88, 0x88, 0x78, 0xdb, 0xba, 0xdc, 0xf8, 0x81, 0x71
]);
pub const SPEC_14b976f5c5f3: BindingSpec = BindingSpec::new(
  ID_14b976f5c5f3,
  BindingKind::Direct,
  ABI_14b976f5c5f3,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_14b976f5c5f3 {
  const SPEC: BindingSpec = SPEC_14b976f5c5f3;
}

pub struct Binding_e9d897577ee6;
pub const ID_e9d897577ee6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "Create",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.Create(System.UInt16)~FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler*"
);
pub const ABI_e9d897577ee6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0xa5, 0xdf, 0x1a, 0xd8, 0x0a, 0x7a, 0x01, 0xf5, 0x2b, 0x0a, 0x43, 0xf7, 0x01, 0x94, 0xee, 0xb9, 0xa5, 0xff,
  0x04, 0xbe, 0xa8, 0x93, 0xfe, 0x6e, 0x9c, 0xcd, 0x62, 0x05, 0x49, 0x4d, 0x48
]);
pub const SPEC_e9d897577ee6: BindingSpec = BindingSpec::new(
  ID_e9d897577ee6,
  BindingKind::Direct,
  ABI_e9d897577ee6,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_e9d897577ee6 {
  const SPEC: BindingSpec = SPEC_e9d897577ee6;
}

pub struct Binding_0669650be9c9;
pub const ID_0669650be9c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.Ctor(System.UInt16)~FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler*"
);
pub const ABI_0669650be9c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0xdf, 0x53, 0x04, 0x6c, 0x89, 0xb2, 0x17, 0xe0, 0x38, 0x84, 0x54, 0x81, 0xdf, 0xe9, 0xdb, 0xee, 0x1a, 0xdb,
  0x6b, 0xb1, 0x73, 0x1c, 0xb2, 0x99, 0xf0, 0xe6, 0xab, 0xd7, 0x76, 0x44, 0xc3
]);
pub const SPEC_0669650be9c9: BindingSpec = BindingSpec::new(
  ID_0669650be9c9,
  BindingKind::Direct,
  ABI_0669650be9c9,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_0669650be9c9 {
  const SPEC: BindingSpec = SPEC_0669650be9c9;
}

pub struct Binding_d8b81c61b468;
pub const ID_d8b81c61b468: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "FinalizeGame",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.FinalizeGame"
);
pub const ABI_d8b81c61b468: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0x30, 0xa9, 0x68, 0x2c, 0xd6, 0x97, 0x6e, 0x8a, 0x88, 0xca, 0xc6, 0x97, 0xb2, 0x31, 0xb6, 0xd1, 0x17, 0x4b,
  0x08, 0xdb, 0x87, 0x5d, 0x2b, 0x08, 0x13, 0xd2, 0x08, 0xe4, 0x92, 0xd0, 0xa0
]);
pub const SPEC_d8b81c61b468: BindingSpec = BindingSpec::new(
  ID_d8b81c61b468,
  BindingKind::Direct,
  ABI_d8b81c61b468,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_d8b81c61b468 {
  const SPEC: BindingSpec = SPEC_d8b81c61b468;
}

pub struct Binding_42eed877e83c;
pub const ID_42eed877e83c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "Finalizer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.Finalizer"
);
pub const ABI_42eed877e83c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x1e, 0x01, 0x30, 0xe9, 0xd0, 0xdc, 0xda, 0x8a, 0x51, 0xb2, 0xac, 0xfa, 0x5c, 0x20, 0xcd, 0x5b, 0xdf, 0xa5,
  0xb0, 0xc6, 0xf1, 0x45, 0xad, 0x2c, 0x79, 0x6f, 0x2f, 0xdf, 0x55, 0x82, 0xfa
]);
pub const SPEC_42eed877e83c: BindingSpec = BindingSpec::new(
  ID_42eed877e83c,
  BindingKind::Direct,
  ABI_42eed877e83c,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_42eed877e83c {
  const SPEC: BindingSpec = SPEC_42eed877e83c;
}

pub struct Binding_96d24e94b48f;
pub const ID_96d24e94b48f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "GetOrCreateDirectorTodo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.GetOrCreateDirectorTodo(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.Event.DirectorTodo*"
);
pub const ABI_96d24e94b48f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0xa5, 0x77, 0x18, 0x31, 0x4d, 0xf1, 0xef, 0x52, 0xdd, 0xf1, 0xc7, 0x7e, 0xfc, 0x8c, 0xde, 0xe7, 0x9a, 0x9d,
  0x2a, 0x57, 0x75, 0xbe, 0x6e, 0x27, 0x13, 0xd0, 0xab, 0xb0, 0x95, 0xec, 0xbd
]);
pub const SPEC_96d24e94b48f: BindingSpec = BindingSpec::new(
  ID_96d24e94b48f,
  BindingKind::Direct,
  ABI_96d24e94b48f,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_96d24e94b48f {
  const SPEC: BindingSpec = SPEC_96d24e94b48f;
}

pub struct Binding_af538eaf1606;
pub const ID_af538eaf1606: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "OnExcelSheetLoaded",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.OnExcelSheetLoaded(System.Void*,System.Void***,System.UInt64)"
);
pub const ABI_af538eaf1606: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x6d, 0x7a, 0xb0, 0x89, 0x4a, 0xad, 0x9f, 0xf6, 0xda, 0xa2, 0xa1, 0x9f, 0xed, 0x27, 0x51, 0xa6, 0xd4, 0xb0,
  0x48, 0x3f, 0x55, 0x2e, 0xab, 0x1b, 0x88, 0xcc, 0x21, 0xe1, 0x07, 0x2f, 0x29
]);
pub const SPEC_af538eaf1606: BindingSpec = BindingSpec::new(
  ID_af538eaf1606,
  BindingKind::Direct,
  ABI_af538eaf1606,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_af538eaf1606 {
  const SPEC: BindingSpec = SPEC_af538eaf1606;
}

pub struct Binding_725117c5fa64;
pub const ID_725117c5fa64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "OpenGameUI",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.OpenGameUI"
);
pub const ABI_725117c5fa64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0xb1, 0x0e, 0x07, 0xdd, 0x31, 0xfb, 0x2f, 0x40, 0xac, 0xe5, 0x1c, 0xae, 0xac, 0x24, 0x46, 0x10, 0x6e, 0xab,
  0xb9, 0xe2, 0xd9, 0x52, 0xc2, 0x73, 0x3f, 0xa0, 0xde, 0x4d, 0x21, 0xa5, 0x8d
]);
pub const SPEC_725117c5fa64: BindingSpec = BindingSpec::new(
  ID_725117c5fa64,
  BindingKind::Direct,
  ABI_725117c5fa64,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_725117c5fa64 {
  const SPEC: BindingSpec = SPEC_725117c5fa64;
}

pub struct Binding_f9fbe61486cb;
pub const ID_f9fbe61486cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "PauseTimer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.PauseTimer"
);
pub const ABI_f9fbe61486cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x40, 0x09, 0xe0, 0xb7, 0xa7, 0xdb, 0x09, 0x0e, 0x98, 0x52, 0x6a, 0xe5, 0x51, 0x21, 0x49, 0xb1, 0x91, 0x5d,
  0xa2, 0xf1, 0x87, 0x5b, 0x7c, 0x94, 0xb0, 0x78, 0x78, 0xb8, 0xc6, 0x9b, 0x37
]);
pub const SPEC_f9fbe61486cb: BindingSpec = BindingSpec::new(
  ID_f9fbe61486cb,
  BindingKind::Direct,
  ABI_f9fbe61486cb,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_f9fbe61486cb {
  const SPEC: BindingSpec = SPEC_f9fbe61486cb;
}

pub struct Binding_7b9fcaaaf70b;
pub const ID_7b9fcaaaf70b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "PrepareNextRound",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.PrepareNextRound"
);
pub const ABI_7b9fcaaaf70b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x71, 0x21, 0xce, 0x56, 0x78, 0xba, 0x23, 0xaf, 0x90, 0xc3, 0xb5, 0x79, 0x47, 0xf9, 0x72, 0x72, 0x57, 0x9f,
  0xc5, 0xb5, 0x57, 0xc0, 0x65, 0x70, 0xc5, 0xcb, 0xb2, 0x6b, 0xd5, 0x2c, 0xd0
]);
pub const SPEC_7b9fcaaaf70b: BindingSpec = BindingSpec::new(
  ID_7b9fcaaaf70b,
  BindingKind::Direct,
  ABI_7b9fcaaaf70b,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_7b9fcaaaf70b {
  const SPEC: BindingSpec = SPEC_7b9fcaaaf70b;
}

pub struct Binding_dd358180bbf7;
pub const ID_dd358180bbf7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "ResetAgentAndSharedTimelines",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.ResetAgentAndSharedTimelines"
);
pub const ABI_dd358180bbf7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x94, 0xbf, 0x87, 0x7e, 0xab, 0xc8, 0x0b, 0xf7, 0x2e, 0x70, 0xbf, 0x67, 0xed, 0x3b, 0x4c, 0x09, 0x7c, 0x19,
  0xd4, 0xb0, 0x90, 0x35, 0xa8, 0x57, 0x3d, 0x7b, 0x74, 0x0a, 0xd4, 0x60, 0x89
]);
pub const SPEC_dd358180bbf7: BindingSpec = BindingSpec::new(
  ID_dd358180bbf7,
  BindingKind::Direct,
  ABI_dd358180bbf7,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_dd358180bbf7 {
  const SPEC: BindingSpec = SPEC_dd358180bbf7;
}

pub struct Binding_2737afe781dd;
pub const ID_2737afe781dd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "ResetAgentStatesExcept",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.ResetAgentStatesExcept(System.UInt32)"
);
pub const ABI_2737afe781dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x49, 0xf3, 0x9d, 0x9d, 0x6e, 0xb3, 0xea, 0xa0, 0x70, 0xb9, 0xc5, 0xe7, 0x17, 0x21, 0x4b, 0x1a, 0xc6, 0x8a,
  0x75, 0x5c, 0x4e, 0x90, 0x99, 0x15, 0xa2, 0xe0, 0x81, 0x02, 0x2e, 0xb3, 0x21
]);
pub const SPEC_2737afe781dd: BindingSpec = BindingSpec::new(
  ID_2737afe781dd,
  BindingKind::Direct,
  ABI_2737afe781dd,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_2737afe781dd {
  const SPEC: BindingSpec = SPEC_2737afe781dd;
}

pub struct Binding_56c903f59c2f;
pub const ID_56c903f59c2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "SendAgentPhaseMessage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.SendAgentPhaseMessage(System.Int32,System.Int32,System.Int32)"
);
pub const ABI_56c903f59c2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xff, 0x6f, 0xf2, 0x7f, 0xc8, 0x6e, 0xcf, 0x73, 0x11, 0xe6, 0x2f, 0x2e, 0xb3, 0xaf, 0xff, 0x1e, 0x1f, 0xf7,
  0x3b, 0xb0, 0xac, 0x99, 0xaf, 0xac, 0x0d, 0xe1, 0x70, 0x8b, 0x57, 0x52, 0xb2
]);
pub const SPEC_56c903f59c2f: BindingSpec = BindingSpec::new(
  ID_56c903f59c2f,
  BindingKind::Direct,
  ABI_56c903f59c2f,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_56c903f59c2f {
  const SPEC: BindingSpec = SPEC_56c903f59c2f;
}

pub struct Binding_21eeec6e2289;
pub const ID_21eeec6e2289: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "SendAgentResultUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.SendAgentResultUpdate(System.Int32,System.Int32,System.UInt32)"
);
pub const ABI_21eeec6e2289: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xc8, 0x68, 0xec, 0x0d, 0x56, 0xac, 0x1d, 0x97, 0xc7, 0xc7, 0x9f, 0xdb, 0xe5, 0xdd, 0x8c, 0xee, 0x37, 0xb9,
  0xb6, 0x0f, 0x24, 0xda, 0x52, 0x6e, 0x6b, 0x37, 0x4d, 0xe0, 0xcf, 0x1e, 0x9c
]);
pub const SPEC_21eeec6e2289: BindingSpec = BindingSpec::new(
  ID_21eeec6e2289,
  BindingKind::Direct,
  ABI_21eeec6e2289,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_21eeec6e2289 {
  const SPEC: BindingSpec = SPEC_21eeec6e2289;
}

pub struct Binding_a049b4c4a6db;
pub const ID_a049b4c4a6db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "SendMachineAction",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.SendMachineAction(System.UInt32)"
);
pub const ABI_a049b4c4a6db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x28, 0x9b, 0xca, 0xa2, 0x67, 0x60, 0x88, 0xda, 0x0a, 0xcc, 0x17, 0xe4, 0x83, 0x4a, 0xa1, 0x87, 0x99, 0x5e,
  0x7f, 0xc8, 0x03, 0xd0, 0x10, 0xc3, 0x1c, 0xb9, 0xc3, 0x56, 0xfa, 0xb5, 0xdc
]);
pub const SPEC_a049b4c4a6db: BindingSpec = BindingSpec::new(
  ID_a049b4c4a6db,
  BindingKind::Direct,
  ABI_a049b4c4a6db,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_a049b4c4a6db {
  const SPEC: BindingSpec = SPEC_a049b4c4a6db;
}

pub struct Binding_6c93ebc24ce7;
pub const ID_6c93ebc24ce7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "GoldSaucerArcadeMachineEventHandler",
  "SetProgress",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.GoldSaucerArcadeMachineEventHandler.SetProgress(System.UInt16)"
);
pub const ABI_6c93ebc24ce7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xa8, 0x36, 0x54, 0x6e, 0xa7, 0x8b, 0x1e, 0xfb, 0xb5, 0xec, 0xda, 0x24, 0x3c, 0xee, 0x5d, 0xc5, 0xa4, 0x0c,
  0xfb, 0x85, 0x60, 0x4d, 0xd6, 0xa0, 0x8f, 0x88, 0x16, 0x22, 0x59, 0x18, 0xea
]);
pub const SPEC_6c93ebc24ce7: BindingSpec = BindingSpec::new(
  ID_6c93ebc24ce7,
  BindingKind::Direct,
  ABI_6c93ebc24ce7,
  super::layouts_002::Layout_9fc79a0088db
);
impl Binding for Binding_6c93ebc24ce7 {
  const SPEC: BindingSpec = SPEC_6c93ebc24ce7;
}
