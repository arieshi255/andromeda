#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_ab334a3ce68e;
pub const ID_ab334a3ce68e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetSpecialItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetSpecialItemId(System.Byte)~System.Int32"
);
pub const ABI_ab334a3ce68e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x7f, 0x43, 0xb1, 0x64, 0x46, 0xdd, 0x61, 0xdc, 0x69, 0xf6, 0x06, 0x53, 0x99, 0x6c, 0x8a, 0x21, 0x24, 0xde,
  0x2b, 0xb9, 0x1e, 0x00, 0xe2, 0xe4, 0x3a, 0x4f, 0x0f, 0x12, 0x4e, 0x67, 0xf9
]);
pub const SPEC_ab334a3ce68e: BindingSpec = BindingSpec::new(
  ID_ab334a3ce68e,
  BindingKind::Direct,
  ABI_ab334a3ce68e,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_ab334a3ce68e {
  const SPEC: BindingSpec = SPEC_ab334a3ce68e;
}

pub struct Binding_b4e9bcf1a8b7;
pub const ID_b4e9bcf1a8b7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetTomestoneCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetTomestoneCount(System.UInt32)~System.UInt32"
);
pub const ABI_b4e9bcf1a8b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x50, 0xe9, 0xdf, 0xf6, 0xee, 0x1a, 0xe7, 0x20, 0xb2, 0x8c, 0x23, 0xb0, 0x4a, 0xaa, 0x14, 0x52, 0xe0, 0xf5,
  0xae, 0xce, 0x3f, 0x97, 0x97, 0x7b, 0x68, 0x8b, 0xab, 0xa4, 0x9f, 0x8d, 0x95
]);
pub const SPEC_b4e9bcf1a8b7: BindingSpec = BindingSpec::new(
  ID_b4e9bcf1a8b7,
  BindingKind::Direct,
  ABI_b4e9bcf1a8b7,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_b4e9bcf1a8b7 {
  const SPEC: BindingSpec = SPEC_b4e9bcf1a8b7;
}

pub struct Binding_7e37b43cd94d;
pub const ID_7e37b43cd94d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetWolfMarks",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetWolfMarks~System.UInt32"
);
pub const ABI_7e37b43cd94d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x2d, 0xeb, 0xa2, 0x68, 0x27, 0x22, 0xe2, 0xa0, 0x40, 0xa5, 0x12, 0x15, 0x85, 0xa9, 0xc6, 0x7a, 0xe1, 0x07,
  0x96, 0x9e, 0xa0, 0x21, 0xc5, 0x6b, 0x28, 0x21, 0x57, 0x16, 0x1a, 0x29, 0xc2
]);
pub const SPEC_7e37b43cd94d: BindingSpec = BindingSpec::new(
  ID_7e37b43cd94d,
  BindingKind::Direct,
  ABI_7e37b43cd94d,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_7e37b43cd94d {
  const SPEC: BindingSpec = SPEC_7e37b43cd94d;
}

pub struct Binding_07d8381eed87;
pub const ID_07d8381eed87: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.InventoryManager*"
);
pub const ABI_07d8381eed87: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xd9, 0x21, 0x22, 0xa4, 0xe6, 0x4f, 0xdf, 0x1e, 0xef, 0xe3, 0x5c, 0xd0, 0x32, 0xf2, 0xd2, 0x85, 0x93, 0x68,
  0x1b, 0x21, 0x4e, 0xed, 0xb6, 0xa2, 0x88, 0x28, 0x4d, 0x0c, 0x7f, 0xeb, 0xc2
]);
pub const SPEC_07d8381eed87: BindingSpec = BindingSpec::new(
  ID_07d8381eed87,
  BindingKind::Static,
  ABI_07d8381eed87,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_07d8381eed87 {
  const SPEC: BindingSpec = SPEC_07d8381eed87;
}

pub struct Binding_d2b747cb5fb0;
pub const ID_d2b747cb5fb0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "RefuseTrade",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.RefuseTrade"
);
pub const ABI_d2b747cb5fb0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0x37, 0xde, 0x8a, 0x64, 0x6b, 0x83, 0xf9, 0x1a, 0xde, 0x8f, 0xe8, 0x35, 0x25, 0xaf, 0xf7, 0x4b, 0xb2, 0x83,
  0xe2, 0x18, 0x48, 0x73, 0x39, 0xe9, 0x42, 0xd9, 0xe7, 0x55, 0x69, 0xe6, 0x15
]);
pub const SPEC_d2b747cb5fb0: BindingSpec = BindingSpec::new(
  ID_d2b747cb5fb0,
  BindingKind::Direct,
  ABI_d2b747cb5fb0,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_d2b747cb5fb0 {
  const SPEC: BindingSpec = SPEC_d2b747cb5fb0;
}

pub struct Binding_41bba697791b;
pub const ID_41bba697791b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "SendTradeRequest",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.SendTradeRequest(System.UInt32)"
);
pub const ABI_41bba697791b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0xb3, 0xb7, 0x8e, 0x2a, 0xbc, 0xbe, 0xb2, 0x51, 0x6a, 0x86, 0x7f, 0x24, 0x07, 0x38, 0x27, 0xca, 0x83, 0x1a,
  0x42, 0x9e, 0x1d, 0x9d, 0x3f, 0x5b, 0xae, 0x71, 0x89, 0x31, 0x25, 0x85, 0x94
]);
pub const SPEC_41bba697791b: BindingSpec = BindingSpec::new(
  ID_41bba697791b,
  BindingKind::Direct,
  ABI_41bba697791b,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_41bba697791b {
  const SPEC: BindingSpec = SPEC_41bba697791b;
}

pub struct Binding_a7f84442b75a;
pub const ID_a7f84442b75a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "SetRetainerMarketPrice",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.SetRetainerMarketPrice(System.Int16,System.UInt32)"
);
pub const ABI_a7f84442b75a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe2, 0x52, 0x8f, 0x7c, 0x3d, 0x0c, 0x59, 0xe8, 0x70, 0xdf, 0x4b, 0x2f, 0xe0, 0x00, 0x7d, 0x19, 0x6d, 0x40, 0xed,
  0x92, 0x17, 0xa9, 0xcd, 0x64, 0x62, 0x7b, 0x1c, 0x60, 0x38, 0x3b, 0x7b, 0xdd
]);
pub const SPEC_a7f84442b75a: BindingSpec = BindingSpec::new(
  ID_a7f84442b75a,
  BindingKind::Direct,
  ABI_a7f84442b75a,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_a7f84442b75a {
  const SPEC: BindingSpec = SPEC_a7f84442b75a;
}

pub struct Binding_055fca2f65f9;
pub const ID_055fca2f65f9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "SetTradeGilAmount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.SetTradeGilAmount(System.UInt32)"
);
pub const ABI_055fca2f65f9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x2a, 0x42, 0x26, 0x9b, 0x81, 0x4a, 0x05, 0x8e, 0xd3, 0xa8, 0xb8, 0x0d, 0x43, 0x58, 0x83, 0x40, 0x7d, 0x92,
  0x0f, 0x83, 0x0e, 0x74, 0x88, 0xc4, 0xa3, 0x7a, 0xca, 0xe1, 0x2f, 0x7e, 0x89
]);
pub const SPEC_055fca2f65f9: BindingSpec = BindingSpec::new(
  ID_055fca2f65f9,
  BindingKind::Direct,
  ABI_055fca2f65f9,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_055fca2f65f9 {
  const SPEC: BindingSpec = SPEC_055fca2f65f9;
}

pub struct Binding_0932a31e2d1c;
pub const ID_0932a31e2d1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "JobGaugeManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.JobGaugeManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.JobGaugeManager*"
);
pub const ABI_0932a31e2d1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0x01, 0x30, 0xd0, 0xb7, 0x59, 0xda, 0xfa, 0x71, 0xab, 0x18, 0xa7, 0x3c, 0x6d, 0x3f, 0xd5, 0x41, 0x87, 0xb6,
  0x21, 0x35, 0x3a, 0xd6, 0x11, 0x11, 0x06, 0x81, 0xda, 0x28, 0x13, 0x91, 0x70
]);
pub const SPEC_0932a31e2d1c: BindingSpec = BindingSpec::new(
  ID_0932a31e2d1c,
  BindingKind::Static,
  ABI_0932a31e2d1c,
  super::layouts_003::Layout_ab893e0fc1ba
);
impl Binding for Binding_0932a31e2d1c {
  const SPEC: BindingSpec = SPEC_0932a31e2d1c;
}

pub struct Binding_3a8e0dffed50;
pub const ID_3a8e0dffed50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "CollectAll",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.CollectAll(System.Boolean)~System.Boolean"
);
pub const ABI_3a8e0dffed50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0x1e, 0xbe, 0xe2, 0x1c, 0x37, 0x13, 0x99, 0xb0, 0x6f, 0xe7, 0x89, 0x17, 0xe7, 0x0a, 0x09, 0x13, 0x4d, 0x2c,
  0xbb, 0x44, 0x17, 0xab, 0x6b, 0x62, 0x4b, 0x64, 0x0b, 0xe0, 0x24, 0xae, 0x2f
]);
pub const SPEC_3a8e0dffed50: BindingSpec = BindingSpec::new(
  ID_3a8e0dffed50,
  BindingKind::Direct,
  ABI_3a8e0dffed50,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_3a8e0dffed50 {
  const SPEC: BindingSpec = SPEC_3a8e0dffed50;
}

pub struct Binding_98e492b73375;
pub const ID_98e492b73375: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "CollectSingle",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.CollectSingle(System.UInt32)"
);
pub const ABI_98e492b73375: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x70, 0x58, 0x13, 0x1a, 0x47, 0x9f, 0xdf, 0x32, 0x4f, 0x20, 0xf4, 0xe8, 0x84, 0x5c, 0x1a, 0x64, 0xb2, 0x9a,
  0xbe, 0xbd, 0xc5, 0x5a, 0xb3, 0x98, 0x10, 0xb1, 0x07, 0x55, 0x32, 0x22, 0x97
]);
pub const SPEC_98e492b73375: BindingSpec = BindingSpec::new(
  ID_98e492b73375,
  BindingKind::Direct,
  ABI_98e492b73375,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_98e492b73375 {
  const SPEC: BindingSpec = SPEC_98e492b73375;
}

pub struct Binding_9c6d89d26334;
pub const ID_9c6d89d26334: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "CollectSingleAndDismiss",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.CollectSingleAndDismiss(System.UInt32)"
);
pub const ABI_9c6d89d26334: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x5b, 0xf4, 0x3a, 0x00, 0x2f, 0x5d, 0x15, 0x30, 0xad, 0xf9, 0xce, 0x30, 0xda, 0xde, 0x30, 0x25, 0xba, 0x0d,
  0x5b, 0x3e, 0x6a, 0x4a, 0x21, 0x8f, 0x54, 0xd7, 0xf3, 0xfa, 0x10, 0x38, 0xcd
]);
pub const SPEC_9c6d89d26334: BindingSpec = BindingSpec::new(
  ID_9c6d89d26334,
  BindingKind::Direct,
  ABI_9c6d89d26334,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_9c6d89d26334 {
  const SPEC: BindingSpec = SPEC_9c6d89d26334;
}

pub struct Binding_9d963ad82cb8;
pub const ID_9d963ad82cb8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "Dismiss",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.Dismiss(System.UInt32)"
);
pub const ABI_9d963ad82cb8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x29, 0x31, 0xea, 0xc5, 0xac, 0x9b, 0x0a, 0x0e, 0x06, 0x17, 0x15, 0x5a, 0x0f, 0xc1, 0xc5, 0xc9, 0x73, 0x93,
  0xf1, 0xbd, 0xf5, 0x12, 0x59, 0x79, 0xbf, 0x3e, 0x2b, 0xf6, 0x4a, 0xe1, 0xd9
]);
pub const SPEC_9d963ad82cb8: BindingSpec = BindingSpec::new(
  ID_9d963ad82cb8,
  BindingKind::Direct,
  ABI_9d963ad82cb8,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_9d963ad82cb8 {
  const SPEC: BindingSpec = SPEC_9d963ad82cb8;
}

pub struct Binding_644366f578d3;
pub const ID_644366f578d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "Entrust",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.Entrust(System.UInt32,System.UInt32)"
);
pub const ABI_644366f578d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x2d, 0xa0, 0x02, 0x39, 0xe5, 0x6b, 0x84, 0x52, 0xb2, 0xf7, 0x81, 0xf4, 0xc7, 0x2f, 0x91, 0x20, 0xbc, 0x11,
  0x01, 0x3b, 0x05, 0xbf, 0xc0, 0x74, 0x55, 0xeb, 0x4d, 0x9b, 0xbc, 0x80, 0x6e
]);
pub const SPEC_644366f578d3: BindingSpec = BindingSpec::new(
  ID_644366f578d3,
  BindingKind::Direct,
  ABI_644366f578d3,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_644366f578d3 {
  const SPEC: BindingSpec = SPEC_644366f578d3;
}

pub struct Binding_c6b81d169cad;
pub const ID_c6b81d169cad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIFarmState",
  "UpdateExpectedTotalYield",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIFarmState.UpdateExpectedTotalYield"
);
pub const ABI_c6b81d169cad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x21, 0xc2, 0x3f, 0xce, 0x6c, 0x25, 0x29, 0xf5, 0x00, 0xd0, 0x5d, 0x28, 0xad, 0x84, 0x91, 0x3e, 0x67, 0x54,
  0xa0, 0x4d, 0x06, 0xfa, 0xc7, 0xda, 0x02, 0x24, 0xa9, 0x17, 0x54, 0xc5, 0x22
]);
pub const SPEC_c6b81d169cad: BindingSpec = BindingSpec::new(
  ID_c6b81d169cad,
  BindingKind::Direct,
  ABI_c6b81d169cad,
  super::layouts_003::Layout_8668b78fabff
);
impl Binding for Binding_c6b81d169cad {
  const SPEC: BindingSpec = SPEC_c6b81d169cad;
}

pub struct Binding_9fd1402a36c2;
pub const ID_9fd1402a36c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIGranariesState",
  "CollectResources",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIGranariesState.CollectResources(System.Byte)"
);
pub const ABI_9fd1402a36c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x5b, 0x03, 0x8f, 0xf9, 0x95, 0x17, 0xe4, 0xba, 0x46, 0x63, 0xe3, 0x9a, 0xc7, 0xb6, 0x74, 0x33, 0xbd, 0x89,
  0xed, 0xcc, 0x8b, 0x8c, 0xee, 0x33, 0xad, 0x04, 0xae, 0x9e, 0x5d, 0x94, 0xc9
]);
pub const SPEC_9fd1402a36c2: BindingSpec = BindingSpec::new(
  ID_9fd1402a36c2,
  BindingKind::Direct,
  ABI_9fd1402a36c2,
  super::layouts_003::Layout_c83ad416f518
);
impl Binding for Binding_9fd1402a36c2 {
  const SPEC: BindingSpec = SPEC_9fd1402a36c2;
}

pub struct Binding_471a76821a16;
pub const ID_471a76821a16: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIGranariesState",
  "SelectExpeditionCommit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIGranariesState.SelectExpeditionCommit(System.Byte,System.Byte,System.Byte)"
);
pub const ABI_471a76821a16: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x0b, 0xb8, 0xe3, 0x5f, 0x57, 0x71, 0x6d, 0xa8, 0x93, 0xc5, 0x53, 0x40, 0x6e, 0x02, 0x7a, 0x68, 0x40, 0x5a,
  0xab, 0xbf, 0x47, 0x0a, 0xde, 0x6e, 0x7d, 0xbd, 0x8f, 0x78, 0x2a, 0x08, 0x39
]);
pub const SPEC_471a76821a16: BindingSpec = BindingSpec::new(
  ID_471a76821a16,
  BindingKind::Direct,
  ABI_471a76821a16,
  super::layouts_003::Layout_c83ad416f518
);
impl Binding for Binding_471a76821a16 {
  const SPEC: BindingSpec = SPEC_471a76821a16;
}

pub struct Binding_6291ff9354fc;
pub const ID_6291ff9354fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "GetFarmSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.GetFarmSlotCount~System.Byte"
);
pub const ABI_6291ff9354fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0xb1, 0xff, 0xff, 0xac, 0x30, 0xb6, 0x4f, 0x4a, 0xaf, 0x78, 0xe7, 0xb2, 0xfe, 0x98, 0x8a, 0x17, 0xbe, 0xca,
  0x76, 0x2d, 0x8f, 0x9a, 0x22, 0xd8, 0x87, 0x4f, 0x23, 0x4e, 0x9e, 0x53, 0x2b
]);
pub const SPEC_6291ff9354fc: BindingSpec = BindingSpec::new(
  ID_6291ff9354fc,
  BindingKind::Direct,
  ABI_6291ff9354fc,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_6291ff9354fc {
  const SPEC: BindingSpec = SPEC_6291ff9354fc;
}

pub struct Binding_ae77c42a275c;
pub const ID_ae77c42a275c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "GetPastureSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.GetPastureSlotCount~System.Byte"
);
pub const ABI_ae77c42a275c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x93, 0xab, 0x2b, 0x96, 0x54, 0xbf, 0xcb, 0x75, 0x17, 0x79, 0x30, 0xb4, 0xaa, 0x6f, 0x6d, 0xb4, 0x84, 0x20,
  0xec, 0xea, 0x0b, 0x1d, 0xa9, 0x80, 0xfc, 0x3f, 0xdb, 0xd1, 0x9d, 0xdd, 0x7b
]);
pub const SPEC_ae77c42a275c: BindingSpec = BindingSpec::new(
  ID_ae77c42a275c,
  BindingKind::Direct,
  ABI_ae77c42a275c,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_ae77c42a275c {
  const SPEC: BindingSpec = SPEC_ae77c42a275c;
}

pub struct Binding_d1e76b3af486;
pub const ID_d1e76b3af486: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager*"
);
pub const ABI_d1e76b3af486: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x66, 0xcc, 0x01, 0x59, 0x0f, 0x32, 0x3b, 0xa4, 0xc7, 0x19, 0xde, 0x65, 0xa0, 0x89, 0xd0, 0x6e, 0x65, 0x5f,
  0x60, 0x95, 0x88, 0x8c, 0x93, 0xf4, 0xdc, 0x0e, 0x51, 0x69, 0x5c, 0x97, 0x1d
]);
pub const SPEC_d1e76b3af486: BindingSpec = BindingSpec::new(
  ID_d1e76b3af486,
  BindingKind::Static,
  ABI_d1e76b3af486,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_d1e76b3af486 {
  const SPEC: BindingSpec = SPEC_d1e76b3af486;
}

pub struct Binding_667ac921e11d;
pub const ID_667ac921e11d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "IsFunctionUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.IsFunctionUnlocked(System.Byte)~System.Boolean"
);
pub const ABI_667ac921e11d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x0c, 0xa8, 0x45, 0x31, 0x75, 0x9f, 0x7c, 0x9b, 0xcd, 0x9b, 0xfd, 0xfb, 0x0a, 0xcc, 0x5f, 0x68, 0x3e, 0x9d,
  0x14, 0x3a, 0x88, 0x99, 0x0b, 0x41, 0x1f, 0x1a, 0x49, 0x83, 0xf3, 0xfe, 0xd6
]);
pub const SPEC_667ac921e11d: BindingSpec = BindingSpec::new(
  ID_667ac921e11d,
  BindingKind::Direct,
  ABI_667ac921e11d,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_667ac921e11d {
  const SPEC: BindingSpec = SPEC_667ac921e11d;
}

pub struct Binding_e72267cb030f;
pub const ID_e72267cb030f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "IsItemLocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.IsItemLocked(System.UInt32)~System.Boolean"
);
pub const ABI_e72267cb030f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x34, 0x53, 0xa0, 0xd3, 0x4b, 0xdd, 0xdc, 0x18, 0x09, 0x17, 0xb5, 0xe8, 0x3d, 0x69, 0x07, 0x64, 0x4e, 0xa1,
  0x6e, 0x5b, 0xba, 0x69, 0x75, 0xfc, 0xff, 0xb6, 0xec, 0x14, 0x81, 0xd4, 0x0b
]);
pub const SPEC_e72267cb030f: BindingSpec = BindingSpec::new(
  ID_e72267cb030f,
  BindingKind::Direct,
  ABI_e72267cb030f,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_e72267cb030f {
  const SPEC: BindingSpec = SPEC_e72267cb030f;
}

pub struct Binding_7b355f4416c2;
pub const ID_7b355f4416c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "IsPouchItemLocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.IsPouchItemLocked(System.UInt16)~System.Boolean"
);
pub const ABI_7b355f4416c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xde, 0xe9, 0xc9, 0xa0, 0xb6, 0x66, 0xd7, 0x45, 0x34, 0xb1, 0x69, 0x62, 0xf0, 0xf2, 0x49, 0x78, 0x18, 0x8e,
  0x7e, 0x6e, 0x3f, 0x05, 0x9b, 0xc4, 0x94, 0x58, 0x6a, 0x8b, 0x68, 0x90, 0x32
]);
pub const SPEC_7b355f4416c2: BindingSpec = BindingSpec::new(
  ID_7b355f4416c2,
  BindingKind::Direct,
  ABI_7b355f4416c2,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_7b355f4416c2 {
  const SPEC: BindingSpec = SPEC_7b355f4416c2;
}

pub struct Binding_196aae04ee55;
pub const ID_196aae04ee55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "IsRecipeUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.IsRecipeUnlocked(System.UInt16)~System.Boolean"
);
pub const ABI_196aae04ee55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x56, 0x58, 0x98, 0x67, 0x8a, 0x6d, 0xd2, 0x13, 0xc4, 0x0e, 0x05, 0x48, 0x86, 0x67, 0xc2, 0x09, 0xd9, 0xfe, 0xa2,
  0xc9, 0x8d, 0x04, 0x76, 0x42, 0x10, 0xa6, 0x62, 0xf1, 0xad, 0x75, 0xd3, 0x73
]);
pub const SPEC_196aae04ee55: BindingSpec = BindingSpec::new(
  ID_196aae04ee55,
  BindingKind::Direct,
  ABI_196aae04ee55,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_196aae04ee55 {
  const SPEC: BindingSpec = SPEC_196aae04ee55;
}

pub struct Binding_49663a3138f8;
pub const ID_49663a3138f8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "RequestDemandFull",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.RequestDemandFull"
);
pub const ABI_49663a3138f8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x08, 0x3d, 0x06, 0xb6, 0xcf, 0x64, 0xab, 0xaa, 0x39, 0x68, 0x0d, 0xe7, 0xf3, 0xa7, 0x0d, 0x90, 0xd6, 0xa4,
  0x92, 0xd3, 0x9d, 0x73, 0x71, 0x6f, 0xa4, 0x65, 0x3f, 0x89, 0xb8, 0x17, 0x23
]);
pub const SPEC_49663a3138f8: BindingSpec = BindingSpec::new(
  ID_49663a3138f8,
  BindingKind::Direct,
  ABI_49663a3138f8,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_49663a3138f8 {
  const SPEC: BindingSpec = SPEC_49663a3138f8;
}

pub struct Binding_368ab60c94cb;
pub const ID_368ab60c94cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "RequestFavorData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.RequestFavorData"
);
pub const ABI_368ab60c94cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0x62, 0x6d, 0x59, 0x2a, 0xc7, 0x8c, 0x3d, 0x07, 0x8b, 0x9b, 0xb1, 0xf8, 0x3c, 0x3b, 0x1d, 0xe3, 0x5d, 0x40,
  0xe2, 0x48, 0x8a, 0x21, 0xb3, 0x30, 0xe3, 0xb7, 0x52, 0x2e, 0x57, 0x42, 0x6c
]);
pub const SPEC_368ab60c94cb: BindingSpec = BindingSpec::new(
  ID_368ab60c94cb,
  BindingKind::Direct,
  ABI_368ab60c94cb,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_368ab60c94cb {
  const SPEC: BindingSpec = SPEC_368ab60c94cb;
}

pub struct Binding_47f577740551;
pub const ID_47f577740551: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIManager",
  "ScheduleCraft",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIManager.ScheduleCraft(System.UInt16,System.Byte,System.Byte,System.Byte)"
);
pub const ABI_47f577740551: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x90, 0x4d, 0x1f, 0x89, 0x8c, 0x63, 0xe6, 0x69, 0xda, 0x65, 0x3a, 0x66, 0x07, 0x21, 0x01, 0x3f, 0x93, 0xcf,
  0xe7, 0x52, 0x38, 0xa2, 0xf5, 0xff, 0x7c, 0x1e, 0xb3, 0xda, 0x41, 0x14, 0x30
]);
pub const SPEC_47f577740551: BindingSpec = BindingSpec::new(
  ID_47f577740551,
  BindingKind::Direct,
  ABI_47f577740551,
  super::layouts_003::Layout_8cc6cd7bb827
);
impl Binding for Binding_47f577740551 {
  const SPEC: BindingSpec = SPEC_47f577740551;
}

pub struct Binding_289f6d4bb47d;
pub const ID_289f6d4bb47d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIPastureHandler",
  "CollectLeavingsAll",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIPastureHandler.CollectLeavingsAll"
);
pub const ABI_289f6d4bb47d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x4e, 0x2e, 0xe9, 0xf0, 0x05, 0xc2, 0x8c, 0xa7, 0x82, 0x87, 0xe2, 0xab, 0x0e, 0xd4, 0x35, 0x2a, 0x88, 0x51,
  0x07, 0x88, 0x99, 0x84, 0x54, 0x5f, 0x70, 0x54, 0xe4, 0x70, 0xdd, 0x6e, 0x24
]);
pub const SPEC_289f6d4bb47d: BindingSpec = BindingSpec::new(
  ID_289f6d4bb47d,
  BindingKind::Direct,
  ABI_289f6d4bb47d,
  super::layouts_003::Layout_c376ae449bb2
);
impl Binding for Binding_289f6d4bb47d {
  const SPEC: BindingSpec = SPEC_289f6d4bb47d;
}

pub struct Binding_5d6b050b5f57;
pub const ID_5d6b050b5f57: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MJI",
  "MJIPastureHandler",
  "GetCurrentRoamingMinionCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MJI.MJIPastureHandler.GetCurrentRoamingMinionCount~System.Byte"
);
pub const ABI_5d6b050b5f57: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0xf6, 0x2b, 0x31, 0xca, 0x04, 0x36, 0x23, 0x53, 0x75, 0xa3, 0xa0, 0x99, 0x9f, 0xf6, 0xda, 0xb6, 0x32, 0x57,
  0x0a, 0xbc, 0xd4, 0x52, 0x34, 0xa5, 0xf6, 0x43, 0x83, 0xdf, 0x0a, 0xc4, 0x25
]);
pub const SPEC_5d6b050b5f57: BindingSpec = BindingSpec::new(
  ID_5d6b050b5f57,
  BindingKind::Direct,
  ABI_5d6b050b5f57,
  super::layouts_003::Layout_c376ae449bb2
);
impl Binding for Binding_5d6b050b5f57 {
  const SPEC: BindingSpec = SPEC_5d6b050b5f57;
}

pub struct Binding_30d6e2767c96;
pub const ID_30d6e2767c96: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MapDiscoveryManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MapDiscoveryManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.MapDiscoveryManager*"
);
pub const ABI_30d6e2767c96: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0x0e, 0x91, 0x74, 0xce, 0xc2, 0x0f, 0x02, 0x1e, 0x2e, 0x25, 0x21, 0x5b, 0x3d, 0x25, 0x54, 0x47, 0x07, 0xa6,
  0x1c, 0x96, 0xc1, 0x68, 0x42, 0xb6, 0xfb, 0x3a, 0x82, 0xcd, 0xe1, 0x71, 0x90
]);
pub const SPEC_30d6e2767c96: BindingSpec = BindingSpec::new(
  ID_30d6e2767c96,
  BindingKind::Static,
  ABI_30d6e2767c96,
  super::layouts_003::Layout_246ea5c3981d
);
impl Binding for Binding_30d6e2767c96 {
  const SPEC: BindingSpec = SPEC_30d6e2767c96;
}

pub struct Binding_7ef3518c4377;
pub const ID_7ef3518c4377: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MapDiscoveryManager",
  "IsDiscoveryEnabledForMap",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MapDiscoveryManager.IsDiscoveryEnabledForMap(System.UInt32)~System.Boolean"
);
pub const ABI_7ef3518c4377: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0xf7, 0x27, 0x76, 0x7d, 0xd4, 0xe7, 0xfe, 0xb8, 0xb8, 0x9d, 0x3d, 0x2f, 0xc7, 0x6b, 0x31, 0xbd, 0x05, 0x3a,
  0x9c, 0xce, 0x3e, 0x21, 0x8a, 0xdc, 0x83, 0x11, 0x70, 0x99, 0x2c, 0xf6, 0x89
]);
pub const SPEC_7ef3518c4377: BindingSpec = BindingSpec::new(
  ID_7ef3518c4377,
  BindingKind::Direct,
  ABI_7ef3518c4377,
  super::layouts_003::Layout_246ea5c3981d
);
impl Binding for Binding_7ef3518c4377 {
  const SPEC: BindingSpec = SPEC_7ef3518c4377;
}

pub struct Binding_7da08fa96d04;
pub const ID_7da08fa96d04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MapDiscoveryManager",
  "IsMapRegionDiscovered",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MapDiscoveryManager.IsMapRegionDiscovered(System.UInt32,System.Byte)~System.Boolean"
);
pub const ABI_7da08fa96d04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xfc, 0x1d, 0x35, 0x72, 0xde, 0xeb, 0x7a, 0x54, 0xf8, 0x3e, 0x64, 0x69, 0x55, 0x35, 0x05, 0x0b, 0x29, 0xec,
  0x2d, 0xf9, 0x37, 0x0a, 0x33, 0x40, 0x2e, 0x7a, 0x74, 0xe3, 0x49, 0xdb, 0x18
]);
pub const SPEC_7da08fa96d04: BindingSpec = BindingSpec::new(
  ID_7da08fa96d04,
  BindingKind::Direct,
  ABI_7da08fa96d04,
  super::layouts_003::Layout_246ea5c3981d
);
impl Binding for Binding_7da08fa96d04 {
  const SPEC: BindingSpec = SPEC_7da08fa96d04;
}

pub struct Binding_5745e80fbaee;
pub const ID_5745e80fbaee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MapDiscoveryManager",
  "IsRegionDiscovered",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MapDiscoveryManager.IsRegionDiscovered(System.UInt16,System.Byte,System.Boolean)~System.Boolean"
);
pub const ABI_5745e80fbaee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x5c, 0xb5, 0x8a, 0x5f, 0x5e, 0x14, 0xf6, 0xb8, 0x23, 0xca, 0xa6, 0xa6, 0xd9, 0x8f, 0x03, 0xfc, 0xb1, 0x9b,
  0x66, 0xa3, 0x5e, 0x4e, 0x1c, 0x0b, 0x76, 0x72, 0xf7, 0xef, 0xcb, 0xbb, 0xde
]);
pub const SPEC_5745e80fbaee: BindingSpec = BindingSpec::new(
  ID_5745e80fbaee,
  BindingKind::Direct,
  ABI_5745e80fbaee,
  super::layouts_003::Layout_246ea5c3981d
);
impl Binding for Binding_5745e80fbaee {
  const SPEC: BindingSpec = SPEC_5745e80fbaee;
}

pub struct Binding_feae6de53c02;
pub const ID_feae6de53c02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MassivePcContent",
  "MassivePcContentDirector",
  "ProcessCommonDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MassivePcContent.MassivePcContentDirector.ProcessCommonDirectorUpdate(System.UInt32,System.UInt32,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_feae6de53c02: AbiContract = AbiContract::new(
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
  0xf7, 0xf5, 0x0d, 0xa0, 0xaf, 0x0f, 0x69, 0xcc, 0x1d, 0xe9, 0x4d, 0x53, 0x05, 0x6e, 0x1d, 0x66, 0x34, 0xe9, 0xa4,
  0x5a, 0x26, 0x72, 0xac, 0x86, 0x6d, 0x9f, 0x98, 0xa8, 0x85, 0xef, 0x80, 0x9c
]);
pub const SPEC_feae6de53c02: BindingSpec = BindingSpec::new(
  ID_feae6de53c02,
  BindingKind::Direct,
  ABI_feae6de53c02,
  super::layouts_003::Layout_e8b096e09a86
);
impl Binding for Binding_feae6de53c02 {
  const SPEC: BindingSpec = SPEC_feae6de53c02;
}

pub struct Binding_5f02b1ef8f73;
pub const ID_5f02b1ef8f73: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.MassivePcContent",
  "MassivePcContentDirector",
  "ProcessDirectorSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MassivePcContent.MassivePcContentDirector.ProcessDirectorSpecificDirectorUpdate(System.UInt32,System.UInt32*)"
);
pub const ABI_5f02b1ef8f73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0xf0, 0xec, 0x19, 0xb8, 0x73, 0xe4, 0x24, 0x41, 0x67, 0x8c, 0x28, 0xc3, 0xe1, 0xfe, 0x63, 0x56, 0x77, 0xba,
  0x3b, 0x99, 0xe5, 0xda, 0xb7, 0xce, 0x4b, 0x41, 0x95, 0x60, 0xec, 0x81, 0xf6
]);
pub const SPEC_5f02b1ef8f73: BindingSpec = BindingSpec::new(
  ID_5f02b1ef8f73,
  BindingKind::Virtual,
  ABI_5f02b1ef8f73,
  super::layouts_003::Layout_e8b096e09a86
);
impl Binding for Binding_5f02b1ef8f73 {
  const SPEC: BindingSpec = SPEC_5f02b1ef8f73;
}

pub struct Binding_4da708f30bb6;
pub const ID_4da708f30bb6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.MirageManager*"
);
pub const ABI_4da708f30bb6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0xa5, 0xd2, 0x30, 0x5f, 0xfd, 0x3b, 0x2e, 0x0a, 0x23, 0xc9, 0x08, 0xfb, 0x9c, 0xa8, 0xc5, 0x9a, 0xf6, 0x33,
  0x36, 0x5f, 0x1c, 0xb9, 0xb9, 0xa6, 0x3f, 0x57, 0xf6, 0x78, 0x86, 0xdd, 0x13
]);
pub const SPEC_4da708f30bb6: BindingSpec = BindingSpec::new(
  ID_4da708f30bb6,
  BindingKind::Static,
  ABI_4da708f30bb6,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_4da708f30bb6 {
  const SPEC: BindingSpec = SPEC_4da708f30bb6;
}

pub struct Binding_27e684e44e81;
pub const ID_27e684e44e81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "IsSetSlotUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.IsSetSlotUnlocked(System.UInt32,System.Int32)~System.Boolean"
);
pub const ABI_27e684e44e81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xf0, 0x89, 0xce, 0x18, 0xec, 0xa1, 0x1f, 0xe9, 0x6a, 0xb6, 0x18, 0x4f, 0x45, 0xa4, 0xe4, 0xa5, 0xa3, 0xc0,
  0xf6, 0x82, 0x2c, 0xa2, 0x68, 0x77, 0x42, 0xad, 0x57, 0xc4, 0x61, 0x10, 0xcc
]);
pub const SPEC_27e684e44e81: BindingSpec = BindingSpec::new(
  ID_27e684e44e81,
  BindingKind::Direct,
  ABI_27e684e44e81,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_27e684e44e81 {
  const SPEC: BindingSpec = SPEC_27e684e44e81;
}

pub struct Binding_54c108165b22;
pub const ID_54c108165b22: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "RestorePrismBoxItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.RestorePrismBoxItem(System.UInt32)~System.Boolean"
);
pub const ABI_54c108165b22: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0xc2, 0x64, 0x1d, 0x54, 0xad, 0x71, 0x69, 0x3b, 0xc8, 0xeb, 0xc0, 0x7b, 0x18, 0x1e, 0x08, 0x68, 0xbc, 0xa4,
  0xc6, 0xc2, 0x71, 0x78, 0x34, 0x91, 0xb2, 0x24, 0xcc, 0xfb, 0x56, 0x40, 0xc4
]);
pub const SPEC_54c108165b22: BindingSpec = BindingSpec::new(
  ID_54c108165b22,
  BindingKind::Direct,
  ABI_54c108165b22,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_54c108165b22 {
  const SPEC: BindingSpec = SPEC_54c108165b22;
}

pub struct Binding_772ce70b0099;
pub const ID_772ce70b0099: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "RestorePrismBoxSetItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.RestorePrismBoxSetItem(System.UInt32,System.Byte*)~System.Boolean"
);
pub const ABI_772ce70b0099: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xd0, 0x4f, 0x7c, 0x67, 0x56, 0x9b, 0x1e, 0xfc, 0xa6, 0x9d, 0xe7, 0xb5, 0xf5, 0x44, 0x22, 0x58, 0xa3, 0x10,
  0x6e, 0xd9, 0xb0, 0xd8, 0x00, 0xce, 0xe6, 0x29, 0xb4, 0x14, 0xc8, 0x29, 0x7b
]);
pub const SPEC_772ce70b0099: BindingSpec = BindingSpec::new(
  ID_772ce70b0099,
  BindingKind::Direct,
  ABI_772ce70b0099,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_772ce70b0099 {
  const SPEC: BindingSpec = SPEC_772ce70b0099;
}

pub struct Binding_14cd3a5c93b3;
pub const ID_14cd3a5c93b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "StoreExistingOutfit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.StoreExistingOutfit(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.InventoryType*,System.UInt16*)~System.Boolean"
);
pub const ABI_14cd3a5c93b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x7f, 0xc7, 0x0f, 0xa4, 0x6c, 0x98, 0x7a, 0xa4, 0x2b, 0xe5, 0x57, 0x2c, 0xdc, 0xfa, 0x79, 0x96, 0xf5, 0x3a,
  0x8c, 0xfd, 0xf8, 0x1d, 0x86, 0x10, 0xb0, 0x4e, 0x77, 0x3a, 0x4d, 0x35, 0x87
]);
pub const SPEC_14cd3a5c93b3: BindingSpec = BindingSpec::new(
  ID_14cd3a5c93b3,
  BindingKind::Direct,
  ABI_14cd3a5c93b3,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_14cd3a5c93b3 {
  const SPEC: BindingSpec = SPEC_14cd3a5c93b3;
}

pub struct Binding_3868eab44ea6;
pub const ID_3868eab44ea6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MirageManager",
  "StoreNewOutfit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MirageManager.StoreNewOutfit(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.InventoryType*,System.UInt16*)~System.Boolean"
);
pub const ABI_3868eab44ea6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0xb4, 0xe2, 0x1f, 0x8f, 0xd6, 0x76, 0x8b, 0x28, 0xd7, 0x66, 0xe1, 0x78, 0x8a, 0xf1, 0x92, 0x88, 0x4f, 0xa9,
  0x73, 0xa1, 0xb3, 0xf3, 0x25, 0x3c, 0x0a, 0x79, 0xa0, 0x7f, 0xde, 0x37, 0x8e
]);
pub const SPEC_3868eab44ea6: BindingSpec = BindingSpec::new(
  ID_3868eab44ea6,
  BindingKind::Direct,
  ABI_3868eab44ea6,
  super::layouts_003::Layout_6f35180b37d9
);
impl Binding for Binding_3868eab44ea6 {
  const SPEC: BindingSpec = SPEC_3868eab44ea6;
}

pub struct Binding_0602010fafee;
pub const ID_0602010fafee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "MonsterNoteManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.MonsterNoteManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.MonsterNoteManager*"
);
pub const ABI_0602010fafee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x3a, 0x61, 0xd2, 0x01, 0xa1, 0x75, 0x31, 0x30, 0xbe, 0x3b, 0x72, 0x01, 0xd7, 0x92, 0xb8, 0x21, 0x3b, 0x1d,
  0x15, 0xdb, 0xd1, 0xa8, 0x78, 0x97, 0xce, 0xc8, 0x6f, 0x48, 0x89, 0xb9, 0xee
]);
pub const SPEC_0602010fafee: BindingSpec = BindingSpec::new(
  ID_0602010fafee,
  BindingKind::Static,
  ABI_0602010fafee,
  super::layouts_003::Layout_f923392bed61
);
impl Binding for Binding_0602010fafee {
  const SPEC: BindingSpec = SPEC_0602010fafee;
}

pub struct Binding_967c274dd427;
pub const ID_967c274dd427: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "NameCache",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.NameCache.Instance~FFXIVClientStructs.FFXIV.Client.Game.NameCache*"
);
pub const ABI_967c274dd427: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0xd0, 0x49, 0xd8, 0xa6, 0xb7, 0x11, 0xe6, 0xb4, 0x53, 0xcc, 0x00, 0x85, 0x57, 0x79, 0x7a, 0xab, 0x6b, 0xd6,
  0x5d, 0xf0, 0x03, 0x83, 0x2f, 0x02, 0x24, 0xbf, 0xc8, 0xd7, 0xb3, 0x65, 0x69
]);
pub const SPEC_967c274dd427: BindingSpec = BindingSpec::new(
  ID_967c274dd427,
  BindingKind::Static,
  ABI_967c274dd427,
  super::layouts_003::Layout_22215edd67ed
);
impl Binding for Binding_967c274dd427 {
  const SPEC: BindingSpec = SPEC_967c274dd427;
}

pub struct Binding_105a38a1aea9;
pub const ID_105a38a1aea9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "NameCache",
  "SaveCharacterInfoForEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.NameCache.SaveCharacterInfoForEntityId(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.NameCache.CharacterInfo*)"
);
pub const ABI_105a38a1aea9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x88, 0x05, 0xcd, 0xf2, 0x1c, 0x40, 0xc3, 0x42, 0x61, 0xcb, 0x0e, 0x5d, 0xc5, 0xdf, 0xc5, 0x69, 0x4d, 0x75,
  0xc8, 0x3e, 0xc5, 0xf5, 0xd5, 0x6c, 0x00, 0xff, 0x3e, 0x1b, 0xbb, 0xb5, 0xec
]);
pub const SPEC_105a38a1aea9: BindingSpec = BindingSpec::new(
  ID_105a38a1aea9,
  BindingKind::Direct,
  ABI_105a38a1aea9,
  super::layouts_003::Layout_22215edd67ed
);
impl Binding for Binding_105a38a1aea9 {
  const SPEC: BindingSpec = SPEC_105a38a1aea9;
}

pub struct Binding_48762be823ec;
pub const ID_48762be823ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "NameCache",
  "TryGetCharacterInfoByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.NameCache.TryGetCharacterInfoByEntityId(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.NameCache.CharacterInfo*)~System.Boolean"
);
pub const ABI_48762be823ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0x50, 0x19, 0xb2, 0xf3, 0xf7, 0xa9, 0xe2, 0x2a, 0x15, 0x72, 0x2b, 0x1b, 0xdc, 0x1f, 0x55, 0xe8, 0xd1, 0x77,
  0x38, 0x0b, 0x64, 0x05, 0xa3, 0x0f, 0x9c, 0x05, 0x4c, 0x22, 0x46, 0x47, 0x2c
]);
pub const SPEC_48762be823ec: BindingSpec = BindingSpec::new(
  ID_48762be823ec,
  BindingKind::Direct,
  ABI_48762be823ec,
  super::layouts_003::Layout_22215edd67ed
);
impl Binding for Binding_48762be823ec {
  const SPEC: BindingSpec = SPEC_48762be823ec;
}

pub struct Binding_80ca2d8152f6;
pub const ID_80ca2d8152f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "NpcYellBalloon",
  "CloseBalloon",
  "M:FFXIVClientStructs.FFXIV.Client.Game.NpcYellBalloon.CloseBalloon"
);
pub const ABI_80ca2d8152f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xb3, 0x1f, 0x81, 0xb1, 0xcc, 0x46, 0x8b, 0xc1, 0x0e, 0xa4, 0x2f, 0xee, 0x33, 0xa6, 0x10, 0x31, 0x23, 0x93,
  0x3d, 0xe5, 0xab, 0xec, 0xc2, 0x96, 0x6b, 0xdd, 0x22, 0x5e, 0x6d, 0x17, 0x35
]);
pub const SPEC_80ca2d8152f6: BindingSpec = BindingSpec::new(
  ID_80ca2d8152f6,
  BindingKind::Direct,
  ABI_80ca2d8152f6,
  super::layouts_004::Layout_dda8de0fa025
);
impl Binding for Binding_80ca2d8152f6 {
  const SPEC: BindingSpec = SPEC_80ca2d8152f6;
}

pub struct Binding_df4bad154474;
pub const ID_df4bad154474: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "CalculateNextAvailableIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.CalculateNextAvailableIndex(System.Boolean)~System.Int32"
);
pub const ABI_df4bad154474: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0xe4, 0xf8, 0xc4, 0x72, 0x37, 0x82, 0x67, 0x46, 0x8a, 0xfb, 0x48, 0xe1, 0xa2, 0x56, 0x88, 0x09, 0x34, 0x0c,
  0x49, 0xa3, 0x76, 0x57, 0x97, 0xdf, 0x2e, 0x5d, 0x44, 0xa9, 0xaf, 0x69, 0x68
]);
pub const SPEC_df4bad154474: BindingSpec = BindingSpec::new(
  ID_df4bad154474,
  BindingKind::Direct,
  ABI_df4bad154474,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_df4bad154474 {
  const SPEC: BindingSpec = SPEC_df4bad154474;
}

pub struct Binding_2221bdd9ee80;
pub const ID_2221bdd9ee80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "CreateBattleCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.CreateBattleCharacter(System.UInt32,System.Byte)~System.UInt32"
);
pub const ABI_2221bdd9ee80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0xd6, 0xdd, 0xef, 0xff, 0x05, 0x00, 0x9c, 0x4e, 0x7f, 0x72, 0x56, 0xd7, 0x9f, 0xb7, 0x6f, 0xaa, 0x99, 0xb3,
  0x96, 0xff, 0x6b, 0x44, 0x97, 0x00, 0x8b, 0xcc, 0x25, 0x2e, 0xd5, 0x39, 0x85
]);
pub const SPEC_2221bdd9ee80: BindingSpec = BindingSpec::new(
  ID_2221bdd9ee80,
  BindingKind::Direct,
  ABI_2221bdd9ee80,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_2221bdd9ee80 {
  const SPEC: BindingSpec = SPEC_2221bdd9ee80;
}

pub struct Binding_08fb636ec1db;
pub const ID_08fb636ec1db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "DeleteObjectByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.DeleteObjectByIndex(System.UInt16,System.Byte)"
);
pub const ABI_08fb636ec1db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x24, 0xbb, 0xdf, 0x2e, 0xdd, 0x0a, 0x4c, 0x0f, 0xba, 0x62, 0x0b, 0xc8, 0xf1, 0x72, 0xf7, 0x16, 0xc9, 0x35,
  0x9d, 0xe6, 0x15, 0xfd, 0x0a, 0xcc, 0x34, 0x8a, 0xe4, 0x38, 0xa0, 0x0e, 0x9d
]);
pub const SPEC_08fb636ec1db: BindingSpec = BindingSpec::new(
  ID_08fb636ec1db,
  BindingKind::Direct,
  ABI_08fb636ec1db,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_08fb636ec1db {
  const SPEC: BindingSpec = SPEC_08fb636ec1db;
}

pub struct Binding_ca5845988274;
pub const ID_ca5845988274: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "GetIndexByObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.GetIndexByObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.UInt32"
);
pub const ABI_ca5845988274: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0x85, 0x93, 0x20, 0x0b, 0x30, 0xe3, 0xca, 0x88, 0xed, 0xa0, 0xa5, 0xae, 0x98, 0x47, 0x3f, 0xb9, 0x13, 0x2c,
  0x2c, 0xfd, 0xaa, 0x95, 0xfd, 0xe0, 0x5d, 0x30, 0xcf, 0x73, 0x6a, 0xc2, 0xa8
]);
pub const SPEC_ca5845988274: BindingSpec = BindingSpec::new(
  ID_ca5845988274,
  BindingKind::Direct,
  ABI_ca5845988274,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_ca5845988274 {
  const SPEC: BindingSpec = SPEC_ca5845988274;
}
