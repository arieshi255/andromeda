#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_8459a95d9e52;
pub const ID_8459a95d9e52: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryContainer",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer.Clear"
);
pub const ABI_8459a95d9e52: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x12, 0x00, 0xcf, 0x08, 0xb4, 0xb6, 0xa2, 0xf5, 0xb4, 0x20, 0x5b, 0x8f, 0x0c, 0x16, 0xa4, 0x16, 0x57, 0x53,
  0x34, 0x66, 0x3e, 0x16, 0xa3, 0x5b, 0x8a, 0x90, 0x32, 0x76, 0x06, 0x1d, 0xc8
]);
pub const SPEC_8459a95d9e52: BindingSpec = BindingSpec::new(
  ID_8459a95d9e52,
  BindingKind::Virtual,
  ABI_8459a95d9e52,
  super::layouts_003::Layout_aa379b379630
);
impl Binding for Binding_8459a95d9e52 {
  const SPEC: BindingSpec = SPEC_8459a95d9e52;
}

pub struct Binding_8e2fe0f74ca5;
pub const ID_8e2fe0f74ca5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryContainer",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer*"
);
pub const ABI_8e2fe0f74ca5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x7b, 0xec, 0x9e, 0x05, 0x97, 0x1e, 0x46, 0x3b, 0x58, 0xd5, 0x44, 0x16, 0xd6, 0x7f, 0x28, 0x9b, 0x2d, 0xac,
  0x93, 0xc4, 0x7f, 0xee, 0xa0, 0xf7, 0x32, 0x67, 0x40, 0x4a, 0x74, 0xcd, 0x21
]);
pub const SPEC_8e2fe0f74ca5: BindingSpec = BindingSpec::new(
  ID_8e2fe0f74ca5,
  BindingKind::Virtual,
  ABI_8e2fe0f74ca5,
  super::layouts_003::Layout_aa379b379630
);
impl Binding for Binding_8e2fe0f74ca5 {
  const SPEC: BindingSpec = SPEC_8e2fe0f74ca5;
}

pub struct Binding_097db3520583;
pub const ID_097db3520583: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryContainer",
  "GetInventorySlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer.GetInventorySlot(System.Int32)~FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*"
);
pub const ABI_097db3520583: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x37, 0xb5, 0x32, 0xa7, 0x28, 0x43, 0xaf, 0xed, 0x99, 0xd2, 0x80, 0x75, 0x18, 0x36, 0xa4, 0x3a, 0x05, 0xe2,
  0x37, 0x1b, 0x32, 0xee, 0xef, 0x74, 0x74, 0x2c, 0x19, 0xa1, 0x1b, 0xf3, 0x87
]);
pub const SPEC_097db3520583: BindingSpec = BindingSpec::new(
  ID_097db3520583,
  BindingKind::Virtual,
  ABI_097db3520583,
  super::layouts_003::Layout_aa379b379630
);
impl Binding for Binding_097db3520583 {
  const SPEC: BindingSpec = SPEC_097db3520583;
}

pub struct Binding_dcccc5a3cdcd;
pub const ID_dcccc5a3cdcd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryContainer",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryContainer.GetSize~System.Int32"
);
pub const ABI_dcccc5a3cdcd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xc2, 0x8f, 0x72, 0x5f, 0x6f, 0x82, 0x92, 0x84, 0xa2, 0x42, 0xc9, 0x96, 0x84, 0x7b, 0x84, 0x4c, 0x9b, 0x62,
  0x3c, 0x2d, 0xab, 0x77, 0xf0, 0x0d, 0x9e, 0xa1, 0x01, 0x98, 0xbc, 0x76, 0x13
]);
pub const SPEC_dcccc5a3cdcd: BindingSpec = BindingSpec::new(
  ID_dcccc5a3cdcd,
  BindingKind::Virtual,
  ABI_dcccc5a3cdcd,
  super::layouts_003::Layout_aa379b379630
);
impl Binding for Binding_dcccc5a3cdcd {
  const SPEC: BindingSpec = SPEC_dcccc5a3cdcd;
}

pub struct Binding_1f0bcd196bfc;
pub const ID_1f0bcd196bfc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.Clear"
);
pub const ABI_1f0bcd196bfc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x67, 0xec, 0x78, 0x4b, 0x35, 0x17, 0xab, 0x60, 0xca, 0xbf, 0xd4, 0x63, 0x45, 0x2c, 0x62, 0x1f, 0x53, 0xf0,
  0x55, 0x1d, 0xbd, 0xf0, 0x3d, 0x44, 0x96, 0xe0, 0xdd, 0x61, 0x26, 0x7e, 0x57
]);
pub const SPEC_1f0bcd196bfc: BindingSpec = BindingSpec::new(
  ID_1f0bcd196bfc,
  BindingKind::Virtual,
  ABI_1f0bcd196bfc,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_1f0bcd196bfc {
  const SPEC: BindingSpec = SPEC_1f0bcd196bfc;
}

pub struct Binding_cfd1b20d1dac;
pub const ID_cfd1b20d1dac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "Copy",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.Copy(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)"
);
pub const ABI_cfd1b20d1dac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x5a, 0xf9, 0x94, 0xe2, 0xc4, 0xaa, 0x97, 0xb5, 0x4a, 0x83, 0xc9, 0xbf, 0xda, 0x71, 0xbc, 0xf9, 0x95, 0xad,
  0xc9, 0x6b, 0xac, 0x7e, 0xf6, 0xac, 0x6d, 0xd8, 0x0a, 0x94, 0x0b, 0x7e, 0x8a
]);
pub const SPEC_cfd1b20d1dac: BindingSpec = BindingSpec::new(
  ID_cfd1b20d1dac,
  BindingKind::Virtual,
  ABI_cfd1b20d1dac,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_cfd1b20d1dac {
  const SPEC: BindingSpec = SPEC_cfd1b20d1dac;
}

pub struct Binding_327715ec5028;
pub const ID_327715ec5028: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.Ctor~FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*"
);
pub const ABI_327715ec5028: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xd7, 0x94, 0x93, 0x73, 0x52, 0x07, 0xa2, 0x6d, 0xaa, 0x35, 0x59, 0x61, 0xf8, 0xe4, 0x98, 0x61, 0x80, 0xa5,
  0x1c, 0xe0, 0xfb, 0x93, 0x10, 0xfb, 0x1e, 0xf9, 0x6e, 0x79, 0xa7, 0xef, 0xba
]);
pub const SPEC_327715ec5028: BindingSpec = BindingSpec::new(
  ID_327715ec5028,
  BindingKind::Direct,
  ABI_327715ec5028,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_327715ec5028 {
  const SPEC: BindingSpec = SPEC_327715ec5028;
}

pub struct Binding_419c87541eb1;
pub const ID_419c87541eb1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*"
);
pub const ABI_419c87541eb1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xa0, 0x30, 0x33, 0xb3, 0x48, 0x06, 0xb9, 0x9f, 0x4d, 0x82, 0x05, 0x4a, 0x42, 0xb5, 0x92, 0x86, 0x4d, 0x09,
  0x91, 0xa1, 0xce, 0x56, 0x5d, 0xc0, 0x59, 0x33, 0x19, 0x65, 0x20, 0x41, 0x02
]);
pub const SPEC_419c87541eb1: BindingSpec = BindingSpec::new(
  ID_419c87541eb1,
  BindingKind::Virtual,
  ABI_419c87541eb1,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_419c87541eb1 {
  const SPEC: BindingSpec = SPEC_419c87541eb1;
}

pub struct Binding_176d09132ea9;
pub const ID_176d09132ea9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "EqualTo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.EqualTo(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)~System.Boolean"
);
pub const ABI_176d09132ea9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0xac, 0x05, 0xaf, 0x59, 0xeb, 0x7d, 0xa4, 0xa5, 0x31, 0x51, 0x05, 0x4a, 0x6f, 0x96, 0x88, 0x51, 0xd9, 0xd1,
  0xd0, 0x30, 0x55, 0x5b, 0xd3, 0x0a, 0x90, 0x63, 0xab, 0x3b, 0x17, 0xe1, 0x3d
]);
pub const SPEC_176d09132ea9: BindingSpec = BindingSpec::new(
  ID_176d09132ea9,
  BindingKind::Virtual,
  ABI_176d09132ea9,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_176d09132ea9 {
  const SPEC: BindingSpec = SPEC_176d09132ea9;
}

pub struct Binding_a5d97fffbcb7;
pub const ID_a5d97fffbcb7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetBaseItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetBaseItemId~System.UInt32"
);
pub const ABI_a5d97fffbcb7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x87, 0x6e, 0x08, 0x9a, 0x96, 0xb3, 0x70, 0x68, 0xe1, 0x24, 0xe2, 0x35, 0x1c, 0x11, 0x55, 0x32, 0xf0, 0x48,
  0xb3, 0x8b, 0x85, 0xab, 0x00, 0x1e, 0xde, 0xc5, 0xfb, 0xd5, 0xa0, 0x48, 0x70
]);
pub const SPEC_a5d97fffbcb7: BindingSpec = BindingSpec::new(
  ID_a5d97fffbcb7,
  BindingKind::Virtual,
  ABI_a5d97fffbcb7,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_a5d97fffbcb7 {
  const SPEC: BindingSpec = SPEC_a5d97fffbcb7;
}

pub struct Binding_7b633b47eab0;
pub const ID_7b633b47eab0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetCollectability",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetCollectability~System.UInt16"
);
pub const ABI_7b633b47eab0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x71, 0x6f, 0xf2, 0xeb, 0xaf, 0xc3, 0x63, 0x52, 0x1f, 0x6a, 0xfa, 0xb0, 0x6d, 0xce, 0xfa, 0xa1, 0x5a, 0xee,
  0xe4, 0x6a, 0x2a, 0xb9, 0xd2, 0x9f, 0x43, 0x46, 0xb5, 0x24, 0x0a, 0x12, 0x46
]);
pub const SPEC_7b633b47eab0: BindingSpec = BindingSpec::new(
  ID_7b633b47eab0,
  BindingKind::Virtual,
  ABI_7b633b47eab0,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_7b633b47eab0 {
  const SPEC: BindingSpec = SPEC_7b633b47eab0;
}

pub struct Binding_cc66ab9759e7;
pub const ID_cc66ab9759e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetConditionPercentage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetConditionPercentage~System.Byte"
);
pub const ABI_cc66ab9759e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x7e, 0xe3, 0xf1, 0x86, 0x88, 0x92, 0x03, 0x7e, 0x61, 0x4a, 0xea, 0xe2, 0xc7, 0x9c, 0xe1, 0xfa, 0xc3, 0x8a,
  0x90, 0xf7, 0x64, 0xd9, 0x8f, 0xc8, 0xe8, 0x04, 0x6f, 0xeb, 0x51, 0xfb, 0xe8
]);
pub const SPEC_cc66ab9759e7: BindingSpec = BindingSpec::new(
  ID_cc66ab9759e7,
  BindingKind::Direct,
  ABI_cc66ab9759e7,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_cc66ab9759e7 {
  const SPEC: BindingSpec = SPEC_cc66ab9759e7;
}

pub struct Binding_aba4361eb1cb;
pub const ID_aba4361eb1cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetCondition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetCondition~System.UInt16"
);
pub const ABI_aba4361eb1cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0x81, 0x22, 0xa7, 0x8a, 0x7a, 0x83, 0xd4, 0xd5, 0x21, 0xe7, 0x5b, 0xef, 0xfa, 0xa2, 0x1f, 0x6d, 0x38, 0x54,
  0xb3, 0x68, 0x5a, 0xe3, 0x0a, 0xca, 0x17, 0xb3, 0x6f, 0x92, 0x08, 0x2e, 0x08
]);
pub const SPEC_aba4361eb1cb: BindingSpec = BindingSpec::new(
  ID_aba4361eb1cb,
  BindingKind::Direct,
  ABI_aba4361eb1cb,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_aba4361eb1cb {
  const SPEC: BindingSpec = SPEC_aba4361eb1cb;
}

pub struct Binding_271a2aa34aa0;
pub const ID_271a2aa34aa0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetCrafterContentId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetCrafterContentId~System.UInt64"
);
pub const ABI_271a2aa34aa0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x10, 0xd4, 0x76, 0x5d, 0x00, 0xd0, 0xee, 0xe9, 0x0c, 0x21, 0x64, 0x11, 0x22, 0x75, 0x0d, 0x28, 0xe9, 0xe1,
  0x53, 0x2e, 0x7e, 0x89, 0x5a, 0x14, 0xa1, 0x3e, 0xa4, 0x71, 0x25, 0xa8, 0x3f
]);
pub const SPEC_271a2aa34aa0: BindingSpec = BindingSpec::new(
  ID_271a2aa34aa0,
  BindingKind::Direct,
  ABI_271a2aa34aa0,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_271a2aa34aa0 {
  const SPEC: BindingSpec = SPEC_271a2aa34aa0;
}

pub struct Binding_5936e88690f0;
pub const ID_5936e88690f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetGlamourId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetGlamourId~System.UInt32"
);
pub const ABI_5936e88690f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x6a, 0x7b, 0x7a, 0xee, 0x7c, 0x33, 0xe6, 0xf3, 0xbb, 0x58, 0x94, 0x05, 0x46, 0x69, 0xb4, 0x13, 0x3f, 0xdd,
  0xc3, 0x42, 0xfd, 0xff, 0x6d, 0x72, 0xc1, 0xa6, 0xad, 0x77, 0x98, 0x12, 0x0c
]);
pub const SPEC_5936e88690f0: BindingSpec = BindingSpec::new(
  ID_5936e88690f0,
  BindingKind::Direct,
  ABI_5936e88690f0,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_5936e88690f0 {
  const SPEC: BindingSpec = SPEC_5936e88690f0;
}

pub struct Binding_f905a6869a5b;
pub const ID_f905a6869a5b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetItemId~System.UInt32"
);
pub const ABI_f905a6869a5b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0xf0, 0x55, 0x16, 0x3c, 0xd8, 0x3a, 0xc5, 0xfc, 0x11, 0x40, 0x4f, 0xbe, 0x47, 0x22, 0x75, 0xb7, 0xef, 0x52,
  0xd2, 0xaf, 0xc9, 0xd6, 0x8e, 0xdb, 0xd9, 0xd8, 0xd7, 0xa7, 0x18, 0xfd, 0xd3
]);
pub const SPEC_f905a6869a5b: BindingSpec = BindingSpec::new(
  ID_f905a6869a5b,
  BindingKind::Virtual,
  ABI_f905a6869a5b,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_f905a6869a5b {
  const SPEC: BindingSpec = SPEC_f905a6869a5b;
}

pub struct Binding_077d0f31343d;
pub const ID_077d0f31343d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetLinkedItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetLinkedItem~FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*"
);
pub const ABI_077d0f31343d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0xa8, 0x41, 0xc3, 0x85, 0x64, 0x92, 0x90, 0x13, 0x93, 0x79, 0x5a, 0x5a, 0xba, 0x61, 0x58, 0x90, 0x7a, 0xde,
  0xb1, 0xf7, 0xfe, 0xeb, 0x13, 0x64, 0x6a, 0x2a, 0xfc, 0x23, 0x49, 0xc7, 0xbb
]);
pub const SPEC_077d0f31343d: BindingSpec = BindingSpec::new(
  ID_077d0f31343d,
  BindingKind::Direct,
  ABI_077d0f31343d,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_077d0f31343d {
  const SPEC: BindingSpec = SPEC_077d0f31343d;
}

pub struct Binding_4752385cecd7;
pub const ID_4752385cecd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetMateriaCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetMateriaCount~System.Byte"
);
pub const ABI_4752385cecd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x3a, 0x0a, 0x87, 0x20, 0x0d, 0x6b, 0x63, 0xee, 0x7f, 0x84, 0x53, 0x16, 0x59, 0x69, 0x0a, 0x22, 0x9d, 0xce,
  0x96, 0x56, 0x99, 0xbc, 0xd0, 0x14, 0x60, 0xa7, 0x6f, 0x1e, 0x26, 0x7f, 0xf2
]);
pub const SPEC_4752385cecd7: BindingSpec = BindingSpec::new(
  ID_4752385cecd7,
  BindingKind::Direct,
  ABI_4752385cecd7,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_4752385cecd7 {
  const SPEC: BindingSpec = SPEC_4752385cecd7;
}

pub struct Binding_7828c236f9b3;
pub const ID_7828c236f9b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetMateriaGrade",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetMateriaGrade(System.Byte)~System.Byte"
);
pub const ABI_7828c236f9b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0x2b, 0xb1, 0xa6, 0x91, 0x83, 0x7e, 0xbf, 0xc1, 0x4d, 0x8a, 0x6c, 0x5b, 0xef, 0xcb, 0x29, 0x5e, 0x42, 0x34,
  0x47, 0x08, 0x8e, 0xc8, 0x9d, 0xaa, 0x1b, 0x1e, 0x89, 0x32, 0xcb, 0xad, 0xde
]);
pub const SPEC_7828c236f9b3: BindingSpec = BindingSpec::new(
  ID_7828c236f9b3,
  BindingKind::Direct,
  ABI_7828c236f9b3,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_7828c236f9b3 {
  const SPEC: BindingSpec = SPEC_7828c236f9b3;
}

pub struct Binding_f7ce2924923c;
pub const ID_f7ce2924923c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetMateriaId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetMateriaId(System.Byte)~System.UInt16"
);
pub const ABI_f7ce2924923c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0x1c, 0x8f, 0xfa, 0xd3, 0xde, 0x39, 0xf4, 0x6e, 0xff, 0x61, 0x03, 0x03, 0x3d, 0x94, 0x08, 0x4c, 0xc8, 0x89,
  0xac, 0x7d, 0xe1, 0xd4, 0xf9, 0xa3, 0xbf, 0x14, 0x4d, 0xb2, 0xb4, 0x5e, 0x59
]);
pub const SPEC_f7ce2924923c: BindingSpec = BindingSpec::new(
  ID_f7ce2924923c,
  BindingKind::Direct,
  ABI_f7ce2924923c,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_f7ce2924923c {
  const SPEC: BindingSpec = SPEC_f7ce2924923c;
}

pub struct Binding_f1b346c4bdcc;
pub const ID_f1b346c4bdcc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetParameterMaxValue",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetParameterMaxValue(System.UInt32,System.Void*)~System.UInt32"
);
pub const ABI_f1b346c4bdcc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0xbc, 0x60, 0xae, 0xa8, 0x8d, 0x3f, 0x5d, 0xf3, 0xa2, 0xb5, 0xc4, 0x96, 0xc5, 0x0e, 0x83, 0x49, 0xad, 0x34,
  0x3a, 0x18, 0x14, 0x8e, 0xad, 0x45, 0x4c, 0xe2, 0xe2, 0x36, 0xfb, 0xf4, 0x3b
]);
pub const SPEC_f1b346c4bdcc: BindingSpec = BindingSpec::new(
  ID_f1b346c4bdcc,
  BindingKind::Direct,
  ABI_f1b346c4bdcc,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_f1b346c4bdcc {
  const SPEC: BindingSpec = SPEC_f1b346c4bdcc;
}

pub struct Binding_b8e4222f1410;
pub const ID_b8e4222f1410: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetParameterValue",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetParameterValue(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.Boolean,System.Boolean,System.Boolean,System.Boolean)~System.UInt32"
);
pub const ABI_b8e4222f1410: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xd8, 0x93, 0x5e, 0xbd, 0xd4, 0xcc, 0xbf, 0x7c, 0x02, 0xf1, 0x86, 0x11, 0x05, 0xc8, 0x12, 0x36, 0x73, 0x49,
  0x7b, 0x8b, 0x6a, 0xb5, 0x82, 0x0c, 0xfe, 0xe6, 0x1d, 0x55, 0x7d, 0x44, 0x31
]);
pub const SPEC_b8e4222f1410: BindingSpec = BindingSpec::new(
  ID_b8e4222f1410,
  BindingKind::Direct,
  ABI_b8e4222f1410,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_b8e4222f1410 {
  const SPEC: BindingSpec = SPEC_b8e4222f1410;
}

pub struct Binding_d2f2a2827261;
pub const ID_d2f2a2827261: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetQuantity",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetQuantity~System.UInt32"
);
pub const ABI_d2f2a2827261: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x70, 0xd5, 0x7b, 0x3a, 0xbc, 0x11, 0x4d, 0xd8, 0x56, 0x38, 0xeb, 0x65, 0x5b, 0xda, 0x0a, 0xa1, 0xa4, 0x26,
  0xca, 0x11, 0x0e, 0xd2, 0x2b, 0x33, 0x6d, 0xc2, 0x3e, 0x36, 0xa4, 0x81, 0xb2
]);
pub const SPEC_d2f2a2827261: BindingSpec = BindingSpec::new(
  ID_d2f2a2827261,
  BindingKind::Virtual,
  ABI_d2f2a2827261,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_d2f2a2827261 {
  const SPEC: BindingSpec = SPEC_d2f2a2827261;
}

pub struct Binding_0e7ca221f821;
pub const ID_0e7ca221f821: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetSlot~System.UInt16"
);
pub const ABI_0e7ca221f821: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xb5, 0xfd, 0x9c, 0xf6, 0x18, 0x11, 0xbe, 0xdd, 0x82, 0x52, 0x8e, 0xad, 0x97, 0x60, 0x84, 0x45, 0x8e, 0xe2,
  0x86, 0xd9, 0x48, 0x2b, 0xc6, 0x8e, 0xa2, 0x1e, 0x68, 0x34, 0x96, 0x89, 0xd1
]);
pub const SPEC_0e7ca221f821: BindingSpec = BindingSpec::new(
  ID_0e7ca221f821,
  BindingKind::Virtual,
  ABI_0e7ca221f821,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_0e7ca221f821 {
  const SPEC: BindingSpec = SPEC_0e7ca221f821;
}

pub struct Binding_34749be768cb;
pub const ID_34749be768cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetSpiritbondOrCollectability",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetSpiritbondOrCollectability~System.UInt16"
);
pub const ABI_34749be768cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x4a, 0x91, 0xff, 0xf2, 0x9f, 0x8e, 0xed, 0x2e, 0x1b, 0xe4, 0x8e, 0x9e, 0xf6, 0x5e, 0x21, 0x87, 0xd9, 0xf9,
  0x56, 0x36, 0xd0, 0x21, 0x98, 0xde, 0x15, 0x9b, 0x80, 0xa8, 0x7a, 0x36, 0x10
]);
pub const SPEC_34749be768cb: BindingSpec = BindingSpec::new(
  ID_34749be768cb,
  BindingKind::Virtual,
  ABI_34749be768cb,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_34749be768cb {
  const SPEC: BindingSpec = SPEC_34749be768cb;
}

pub struct Binding_04a65832ffe6;
pub const ID_04a65832ffe6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "GetStain",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.GetStain(System.Int32)~System.Byte"
);
pub const ABI_04a65832ffe6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x4b, 0x5f, 0xf2, 0x04, 0x23, 0x90, 0xdf, 0xcc, 0xc2, 0xa5, 0x21, 0x12, 0xcd, 0x56, 0xa0, 0x92, 0x95, 0x1b,
  0x10, 0x23, 0xc7, 0x32, 0xca, 0xfb, 0x22, 0x39, 0x83, 0x00, 0x41, 0x17, 0x3c
]);
pub const SPEC_04a65832ffe6: BindingSpec = BindingSpec::new(
  ID_04a65832ffe6,
  BindingKind::Direct,
  ABI_04a65832ffe6,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_04a65832ffe6 {
  const SPEC: BindingSpec = SPEC_04a65832ffe6;
}

pub struct Binding_e00efb76583d;
pub const ID_e00efb76583d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "IsCollectable",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.IsCollectable~System.Boolean"
);
pub const ABI_e00efb76583d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe2, 0xec, 0xdb, 0x3c, 0xc2, 0xb5, 0x05, 0xc3, 0xd1, 0x17, 0x3c, 0x99, 0x33, 0x92, 0xa6, 0x79, 0xf7, 0x17, 0x7c,
  0xd8, 0x24, 0xa0, 0x8a, 0x27, 0xa1, 0x07, 0x3f, 0x35, 0xe9, 0x18, 0xfb, 0xc5
]);
pub const SPEC_e00efb76583d: BindingSpec = BindingSpec::new(
  ID_e00efb76583d,
  BindingKind::Virtual,
  ABI_e00efb76583d,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_e00efb76583d {
  const SPEC: BindingSpec = SPEC_e00efb76583d;
}

pub struct Binding_71115de5e07b;
pub const ID_71115de5e07b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "IsEmpty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.IsEmpty~System.Boolean"
);
pub const ABI_71115de5e07b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xd1, 0x1c, 0x14, 0x5f, 0x32, 0xc7, 0x9e, 0xd4, 0xf5, 0x45, 0xd5, 0x76, 0xf2, 0x25, 0xa6, 0xf6, 0xa8, 0x0f,
  0x45, 0x51, 0xad, 0xc4, 0x01, 0xb0, 0xbb, 0xe3, 0xc0, 0xeb, 0x4f, 0x1c, 0x90
]);
pub const SPEC_71115de5e07b: BindingSpec = BindingSpec::new(
  ID_71115de5e07b,
  BindingKind::Virtual,
  ABI_71115de5e07b,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_71115de5e07b {
  const SPEC: BindingSpec = SPEC_71115de5e07b;
}

pub struct Binding_9957548a4edf;
pub const ID_9957548a4edf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "IsHighQuality",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.IsHighQuality~System.Boolean"
);
pub const ABI_9957548a4edf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x01, 0xbd, 0x77, 0xbd, 0xbc, 0x06, 0x41, 0x4a, 0x38, 0x2d, 0x44, 0xa6, 0x02, 0x44, 0x9f, 0x85, 0xae, 0x96,
  0x84, 0x56, 0xfc, 0xbd, 0x13, 0xe0, 0xb4, 0x27, 0x45, 0x08, 0x88, 0x60, 0x04
]);
pub const SPEC_9957548a4edf: BindingSpec = BindingSpec::new(
  ID_9957548a4edf,
  BindingKind::Virtual,
  ABI_9957548a4edf,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_9957548a4edf {
  const SPEC: BindingSpec = SPEC_9957548a4edf;
}

pub struct Binding_9d5e1ca717c9;
pub const ID_9d5e1ca717c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetCollectability",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetCollectability(System.UInt16)"
);
pub const ABI_9d5e1ca717c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0xf1, 0xbe, 0x8f, 0x6c, 0x31, 0x9c, 0x9f, 0xf6, 0x39, 0x36, 0xc3, 0x70, 0x8d, 0xa3, 0xc6, 0xcf, 0x57, 0x75,
  0x60, 0x67, 0x28, 0xa9, 0xca, 0xd3, 0x1d, 0x0a, 0xda, 0xfb, 0xdf, 0xa3, 0x12
]);
pub const SPEC_9d5e1ca717c9: BindingSpec = BindingSpec::new(
  ID_9d5e1ca717c9,
  BindingKind::Virtual,
  ABI_9d5e1ca717c9,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_9d5e1ca717c9 {
  const SPEC: BindingSpec = SPEC_9d5e1ca717c9;
}

pub struct Binding_85a89430baec;
pub const ID_85a89430baec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetIsHighQuality",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetIsHighQuality(System.Boolean)"
);
pub const ABI_85a89430baec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x88, 0x92, 0x72, 0xd1, 0x42, 0x85, 0x11, 0xe4, 0xc5, 0x93, 0x0c, 0x94, 0x22, 0x28, 0x16, 0xb6, 0x98, 0x16,
  0x9b, 0xe7, 0x4e, 0x5b, 0x9e, 0x2a, 0xb4, 0x18, 0x24, 0xbd, 0xa4, 0x97, 0xfc
]);
pub const SPEC_85a89430baec: BindingSpec = BindingSpec::new(
  ID_85a89430baec,
  BindingKind::Virtual,
  ABI_85a89430baec,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_85a89430baec {
  const SPEC: BindingSpec = SPEC_85a89430baec;
}

pub struct Binding_55ec1c4f233b;
pub const ID_55ec1c4f233b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetItemId(System.UInt32,System.Boolean)"
);
pub const ABI_55ec1c4f233b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x81, 0x72, 0x41, 0xcf, 0x99, 0xda, 0x22, 0x39, 0x52, 0xcd, 0x1c, 0x41, 0x61, 0x7c, 0xed, 0xc0, 0xdb, 0x16,
  0xc5, 0x67, 0x52, 0xe5, 0xb0, 0x27, 0x28, 0x68, 0xb7, 0x77, 0xc0, 0xc5, 0x9a
]);
pub const SPEC_55ec1c4f233b: BindingSpec = BindingSpec::new(
  ID_55ec1c4f233b,
  BindingKind::Virtual,
  ABI_55ec1c4f233b,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_55ec1c4f233b {
  const SPEC: BindingSpec = SPEC_55ec1c4f233b;
}

pub struct Binding_97897b1fad22;
pub const ID_97897b1fad22: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetQuantity",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetQuantity(System.UInt32)"
);
pub const ABI_97897b1fad22: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xd0, 0x19, 0xad, 0xb0, 0xbb, 0xc5, 0xfe, 0x50, 0xb9, 0x83, 0x0c, 0xfb, 0xf5, 0x4c, 0xb2, 0x11, 0xaa, 0x39,
  0x4a, 0x1e, 0x7f, 0x0a, 0x90, 0x70, 0x19, 0xaa, 0xae, 0x54, 0x08, 0x87, 0x57
]);
pub const SPEC_97897b1fad22: BindingSpec = BindingSpec::new(
  ID_97897b1fad22,
  BindingKind::Virtual,
  ABI_97897b1fad22,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_97897b1fad22 {
  const SPEC: BindingSpec = SPEC_97897b1fad22;
}

pub struct Binding_f5609e636afa;
pub const ID_f5609e636afa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetSlot(System.UInt16)"
);
pub const ABI_f5609e636afa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xb1, 0xf1, 0xf8, 0x69, 0xa3, 0x7a, 0x3c, 0x59, 0x9e, 0x7c, 0xea, 0xce, 0xed, 0x2c, 0xa9, 0x5b, 0x53, 0x37,
  0xaa, 0xb4, 0x48, 0x9c, 0xa8, 0x41, 0x89, 0x90, 0xbd, 0x3f, 0x4d, 0x59, 0x76
]);
pub const SPEC_f5609e636afa: BindingSpec = BindingSpec::new(
  ID_f5609e636afa,
  BindingKind::Virtual,
  ABI_f5609e636afa,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_f5609e636afa {
  const SPEC: BindingSpec = SPEC_f5609e636afa;
}

pub struct Binding_99162680d190;
pub const ID_99162680d190: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryItem",
  "SetSpiritbondOrCollectability",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryItem.SetSpiritbondOrCollectability(System.UInt16)"
);
pub const ABI_99162680d190: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x3a, 0x9d, 0x9b, 0xbd, 0xba, 0x6d, 0x4d, 0x8f, 0x1d, 0x8c, 0x0e, 0x54, 0x0c, 0x57, 0x28, 0xe1, 0xab, 0x9c,
  0xbc, 0x7f, 0x05, 0xd6, 0xbd, 0xda, 0xd5, 0x97, 0xfb, 0x10, 0x3b, 0xde, 0xa4
]);
pub const SPEC_99162680d190: BindingSpec = BindingSpec::new(
  ID_99162680d190,
  BindingKind::Virtual,
  ABI_99162680d190,
  super::layouts_003::Layout_203d97603be1
);
impl Binding for Binding_99162680d190 {
  const SPEC: BindingSpec = SPEC_99162680d190;
}

pub struct Binding_8628b84d0c9a;
pub const ID_8628b84d0c9a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "CanEquip",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.CanEquip(System.UInt32,System.Byte,System.Byte,System.UInt16,System.Byte,System.Byte,System.Byte,System.Void*)~System.Int32"
);
pub const ABI_8628b84d0c9a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xa8, 0x20, 0x43, 0x1b, 0x35, 0x11, 0x8d, 0x76, 0x88, 0x35, 0xcc, 0x9c, 0x8e, 0xc7, 0xed, 0x82, 0xb7, 0x08,
  0xe7, 0x35, 0x72, 0x84, 0xb5, 0x1d, 0x64, 0x50, 0x1e, 0x6b, 0xae, 0xbc, 0x7d
]);
pub const SPEC_8628b84d0c9a: BindingSpec = BindingSpec::new(
  ID_8628b84d0c9a,
  BindingKind::Direct,
  ABI_8628b84d0c9a,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_8628b84d0c9a {
  const SPEC: BindingSpec = SPEC_8628b84d0c9a;
}

pub struct Binding_75a2f2769bb7;
pub const ID_75a2f2769bb7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetAlliedSeals",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetAlliedSeals~System.UInt32"
);
pub const ABI_75a2f2769bb7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0xd4, 0x34, 0x99, 0xb2, 0xd9, 0x01, 0x43, 0xbc, 0x84, 0x6b, 0x3d, 0x71, 0x85, 0x24, 0x42, 0x0e, 0x80, 0x82,
  0x05, 0xfd, 0x0b, 0x96, 0xc3, 0xcf, 0x96, 0x17, 0xe4, 0x0d, 0xd1, 0x4e, 0x79
]);
pub const SPEC_75a2f2769bb7: BindingSpec = BindingSpec::new(
  ID_75a2f2769bb7,
  BindingKind::Direct,
  ABI_75a2f2769bb7,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_75a2f2769bb7 {
  const SPEC: BindingSpec = SPEC_75a2f2769bb7;
}

pub struct Binding_3e7e926d0459;
pub const ID_3e7e926d0459: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetCompanySeals",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetCompanySeals(System.Byte)~System.UInt32"
);
pub const ABI_3e7e926d0459: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x70, 0xca, 0x65, 0xb9, 0x7e, 0xa7, 0xc1, 0xf2, 0x52, 0x3f, 0x84, 0xb2, 0x85, 0xe4, 0xe2, 0x61, 0xb1, 0xca,
  0x7a, 0xa4, 0x69, 0x0e, 0xf2, 0x56, 0x79, 0xf6, 0xb1, 0xb5, 0xd9, 0xc4, 0xfd
]);
pub const SPEC_3e7e926d0459: BindingSpec = BindingSpec::new(
  ID_3e7e926d0459,
  BindingKind::Direct,
  ABI_3e7e926d0459,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_3e7e926d0459 {
  const SPEC: BindingSpec = SPEC_3e7e926d0459;
}

pub struct Binding_c684fef6801b;
pub const ID_c684fef6801b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetEmptySlotsInBag",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetEmptySlotsInBag~System.UInt32"
);
pub const ABI_c684fef6801b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0xc3, 0xda, 0xf7, 0xbf, 0x98, 0xfb, 0x8f, 0x48, 0x76, 0xe3, 0xbd, 0xb8, 0xfb, 0xec, 0x85, 0x65, 0x62, 0xf9,
  0xdd, 0x92, 0x1f, 0x00, 0x8c, 0xec, 0x6a, 0x7f, 0x08, 0x14, 0x36, 0x46, 0xbb
]);
pub const SPEC_c684fef6801b: BindingSpec = BindingSpec::new(
  ID_c684fef6801b,
  BindingKind::Direct,
  ABI_c684fef6801b,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_c684fef6801b {
  const SPEC: BindingSpec = SPEC_c684fef6801b;
}

pub struct Binding_a49e84d8b53d;
pub const ID_a49e84d8b53d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetEquippedItemIdForSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetEquippedItemIdForSlot(System.Int32)~System.UInt32"
);
pub const ABI_a49e84d8b53d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0xee, 0xb5, 0xa3, 0x3a, 0xff, 0x81, 0xa7, 0x6d, 0x46, 0x1e, 0xd0, 0x5a, 0x89, 0x9f, 0xc5, 0x90, 0xdf, 0x21,
  0xed, 0xcb, 0x7e, 0xce, 0xce, 0x6d, 0x63, 0x54, 0xea, 0xe7, 0x21, 0x34, 0x9f
]);
pub const SPEC_a49e84d8b53d: BindingSpec = BindingSpec::new(
  ID_a49e84d8b53d,
  BindingKind::Direct,
  ABI_a49e84d8b53d,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_a49e84d8b53d {
  const SPEC: BindingSpec = SPEC_a49e84d8b53d;
}

pub struct Binding_a5afcdb38af4;
pub const ID_a5afcdb38af4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetFreeCompanyGil",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetFreeCompanyGil~System.UInt32"
);
pub const ABI_a5afcdb38af4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0xb5, 0x91, 0xca, 0xc5, 0x10, 0xdd, 0x89, 0x7f, 0xbf, 0x36, 0x78, 0x35, 0x44, 0xb6, 0x11, 0xd1, 0xbb, 0xda,
  0x3d, 0x3f, 0x94, 0x24, 0xa6, 0xff, 0x87, 0xa1, 0x8f, 0xff, 0x83, 0x68, 0x7c
]);
pub const SPEC_a5afcdb38af4: BindingSpec = BindingSpec::new(
  ID_a5afcdb38af4,
  BindingKind::Direct,
  ABI_a5afcdb38af4,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_a5afcdb38af4 {
  const SPEC: BindingSpec = SPEC_a5afcdb38af4;
}

pub struct Binding_d7bb7bb682a3;
pub const ID_d7bb7bb682a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetGil",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetGil~System.UInt32"
);
pub const ABI_d7bb7bb682a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0xde, 0x68, 0x94, 0x7a, 0xd6, 0x46, 0xb1, 0x4f, 0x55, 0x11, 0x74, 0xf3, 0xf0, 0xc3, 0xdd, 0x87, 0xdb, 0xf8,
  0xe0, 0x9d, 0x84, 0xbd, 0x0c, 0x17, 0xa6, 0x4f, 0x1f, 0xed, 0xde, 0x96, 0xb4
]);
pub const SPEC_d7bb7bb682a3: BindingSpec = BindingSpec::new(
  ID_d7bb7bb682a3,
  BindingKind::Direct,
  ABI_d7bb7bb682a3,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_d7bb7bb682a3 {
  const SPEC: BindingSpec = SPEC_d7bb7bb682a3;
}

pub struct Binding_03ab3711f5ba;
pub const ID_03ab3711f5ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetGoldSaucerCoin",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetGoldSaucerCoin~System.UInt32"
);
pub const ABI_03ab3711f5ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xf5, 0x05, 0x3c, 0xa7, 0x60, 0x3b, 0x50, 0x5b, 0x76, 0x87, 0x82, 0x29, 0x96, 0x9e, 0xe0, 0xe6, 0x06, 0x68,
  0x68, 0x1f, 0xd6, 0x04, 0x15, 0xa0, 0xec, 0x18, 0xc2, 0xc5, 0xd1, 0x4f, 0x3e
]);
pub const SPEC_03ab3711f5ba: BindingSpec = BindingSpec::new(
  ID_03ab3711f5ba,
  BindingKind::Direct,
  ABI_03ab3711f5ba,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_03ab3711f5ba {
  const SPEC: BindingSpec = SPEC_03ab3711f5ba;
}

pub struct Binding_2ca0c5a57c36;
pub const ID_2ca0c5a57c36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetInventoryItemCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetInventoryItemCount(System.UInt32,System.Boolean,System.Boolean,System.Boolean,System.Int16)~System.Int32"
);
pub const ABI_2ca0c5a57c36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x77, 0x00, 0x5f, 0x83, 0x9f, 0x33, 0x61, 0x17, 0x63, 0xe1, 0xda, 0xd1, 0x48, 0x43, 0xb2, 0x75, 0xa6, 0x36,
  0x50, 0x2a, 0xf9, 0x91, 0xbc, 0x06, 0xd0, 0xc1, 0xc3, 0xc0, 0xbd, 0xf1, 0xd0
]);
pub const SPEC_2ca0c5a57c36: BindingSpec = BindingSpec::new(
  ID_2ca0c5a57c36,
  BindingKind::Direct,
  ABI_2ca0c5a57c36,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_2ca0c5a57c36 {
  const SPEC: BindingSpec = SPEC_2ca0c5a57c36;
}

pub struct Binding_be20416ec6c6;
pub const ID_be20416ec6c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetLimitedTomestoneCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetLimitedTomestoneCount(System.Int32)~System.Int32"
);
pub const ABI_be20416ec6c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x95, 0xb8, 0x35, 0x9e, 0xee, 0x8f, 0x27, 0xa0, 0xe6, 0xff, 0xd9, 0x87, 0xaf, 0x6e, 0x7d, 0x2b, 0x1b, 0xc1,
  0xba, 0x73, 0x6d, 0x98, 0x56, 0x1f, 0xd0, 0xa8, 0xe7, 0x85, 0x4e, 0x18, 0xb0
]);
pub const SPEC_be20416ec6c6: BindingSpec = BindingSpec::new(
  ID_be20416ec6c6,
  BindingKind::Direct,
  ABI_be20416ec6c6,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_be20416ec6c6 {
  const SPEC: BindingSpec = SPEC_be20416ec6c6;
}

pub struct Binding_4673c60ffc94;
pub const ID_4673c60ffc94: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetLimitedTomestoneWeeklyLimit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetLimitedTomestoneWeeklyLimit~System.Int32"
);
pub const ABI_4673c60ffc94: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x16, 0xb6, 0x52, 0x83, 0x33, 0xb1, 0xa7, 0xb0, 0x17, 0x85, 0xc7, 0xf8, 0x17, 0x85, 0xe3, 0xf0, 0x8f, 0xf1,
  0x51, 0x4d, 0x5c, 0x6d, 0x19, 0x3c, 0x82, 0x59, 0x3f, 0x04, 0x9e, 0x4f, 0xd1
]);
pub const SPEC_4673c60ffc94: BindingSpec = BindingSpec::new(
  ID_4673c60ffc94,
  BindingKind::Direct,
  ABI_4673c60ffc94,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_4673c60ffc94 {
  const SPEC: BindingSpec = SPEC_4673c60ffc94;
}

pub struct Binding_737b8e7b6e8e;
pub const ID_737b8e7b6e8e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetMaxCompanySeals",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetMaxCompanySeals(System.Byte)~System.UInt32"
);
pub const ABI_737b8e7b6e8e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0xf2, 0x33, 0xd8, 0x36, 0x97, 0xfd, 0x2d, 0xa3, 0x55, 0x77, 0x6a, 0x82, 0x8f, 0xb5, 0xac, 0x0d, 0xc9, 0xc8,
  0x28, 0x33, 0x8a, 0x7e, 0xf1, 0x8e, 0xe5, 0x1d, 0x28, 0x68, 0x48, 0xd8, 0xf2
]);
pub const SPEC_737b8e7b6e8e: BindingSpec = BindingSpec::new(
  ID_737b8e7b6e8e,
  BindingKind::Direct,
  ABI_737b8e7b6e8e,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_737b8e7b6e8e {
  const SPEC: BindingSpec = SPEC_737b8e7b6e8e;
}

pub struct Binding_094b06839e86;
pub const ID_094b06839e86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetPermittedGearsetCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetPermittedGearsetCount~System.Byte"
);
pub const ABI_094b06839e86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0x54, 0x53, 0x0e, 0xaf, 0x04, 0xbd, 0x14, 0x9f, 0xb6, 0xb5, 0x9a, 0xc7, 0x6f, 0x59, 0x1d, 0xa3, 0xc9, 0x11,
  0xb2, 0x4b, 0x36, 0x46, 0x5e, 0xdc, 0x50, 0x52, 0x45, 0x36, 0x72, 0x1a, 0xe0
]);
pub const SPEC_094b06839e86: BindingSpec = BindingSpec::new(
  ID_094b06839e86,
  BindingKind::Direct,
  ABI_094b06839e86,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_094b06839e86 {
  const SPEC: BindingSpec = SPEC_094b06839e86;
}

pub struct Binding_dbec970e63e0;
pub const ID_dbec970e63e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetRetainerGil",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetRetainerGil~System.UInt32"
);
pub const ABI_dbec970e63e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0x18, 0x37, 0x48, 0x34, 0xd6, 0xdd, 0xa2, 0xf2, 0x5b, 0xf3, 0x48, 0xc3, 0x5e, 0x79, 0xb1, 0x6f, 0xdf, 0xcc,
  0xe7, 0x3c, 0x18, 0x4e, 0x2a, 0x96, 0x54, 0xcf, 0xe6, 0xaf, 0x84, 0xc3, 0x51
]);
pub const SPEC_dbec970e63e0: BindingSpec = BindingSpec::new(
  ID_dbec970e63e0,
  BindingKind::Direct,
  ABI_dbec970e63e0,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_dbec970e63e0 {
  const SPEC: BindingSpec = SPEC_dbec970e63e0;
}

pub struct Binding_ede9b1459f3a;
pub const ID_ede9b1459f3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "InventoryManager",
  "GetRetainerMarketPrice",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InventoryManager.GetRetainerMarketPrice(System.Int16)~System.UInt64"
);
pub const ABI_ede9b1459f3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xd6, 0x36, 0x2d, 0xb6, 0xb9, 0x24, 0x12, 0x01, 0x2d, 0x89, 0x98, 0x55, 0x95, 0x07, 0x0d, 0x6f, 0xda, 0xde,
  0x6f, 0xe6, 0xae, 0x1c, 0x80, 0x80, 0xdd, 0x77, 0xde, 0xed, 0xf9, 0x3d, 0x9e
]);
pub const SPEC_ede9b1459f3a: BindingSpec = BindingSpec::new(
  ID_ede9b1459f3a,
  BindingKind::Direct,
  ABI_ede9b1459f3a,
  super::layouts_003::Layout_4df4015a1285
);
impl Binding for Binding_ede9b1459f3a {
  const SPEC: BindingSpec = SPEC_ede9b1459f3a;
}
