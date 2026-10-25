#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_b73464920ddc;
pub const ID_b73464920ddc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetCurrentDivision",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetCurrentDivision~System.Byte"
);
pub const ABI_b73464920ddc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x11, 0xc7, 0xaa, 0xac, 0x38, 0xb8, 0x87, 0xb1, 0x17, 0x2b, 0x14, 0x7b, 0x01, 0xe4, 0x74, 0xfc, 0xba, 0x76,
  0xdc, 0x6a, 0x23, 0xf4, 0xea, 0x92, 0x4b, 0xba, 0x79, 0x67, 0x73, 0xc9, 0xe2
]);
pub const SPEC_b73464920ddc: BindingSpec = BindingSpec::new(
  ID_b73464920ddc,
  BindingKind::Direct,
  ABI_b73464920ddc,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_b73464920ddc {
  const SPEC: BindingSpec = SPEC_b73464920ddc;
}

pub struct Binding_4386ab767798;
pub const ID_4386ab767798: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetCurrentPlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetCurrentPlot~System.SByte"
);
pub const ABI_4386ab767798: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x7c, 0x52, 0x82, 0x40, 0x48, 0xd0, 0x64, 0x1e, 0xb8, 0x7d, 0x1d, 0xe6, 0x29, 0x70, 0x5f, 0xb8, 0x31, 0xec,
  0xdf, 0x32, 0xbd, 0x23, 0xa9, 0x72, 0x5d, 0xbb, 0xdc, 0x38, 0x7e, 0x26, 0x07
]);
pub const SPEC_4386ab767798: BindingSpec = BindingSpec::new(
  ID_4386ab767798,
  BindingKind::Direct,
  ABI_4386ab767798,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_4386ab767798 {
  const SPEC: BindingSpec = SPEC_4386ab767798;
}

pub struct Binding_c638d0408332;
pub const ID_c638d0408332: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetCurrentRoom",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetCurrentRoom~System.Int16"
);
pub const ABI_c638d0408332: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x2a, 0x16, 0xbd, 0x96, 0xc7, 0x84, 0x42, 0x71, 0xf8, 0x2f, 0xd6, 0x19, 0x8a, 0x6f, 0x62, 0x3b, 0xa1, 0x7a,
  0x9a, 0x3f, 0xea, 0xe0, 0x3b, 0x44, 0xc2, 0xa1, 0x16, 0x78, 0x0d, 0x6d, 0x27
]);
pub const SPEC_c638d0408332: BindingSpec = BindingSpec::new(
  ID_c638d0408332,
  BindingKind::Direct,
  ABI_c638d0408332,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_c638d0408332 {
  const SPEC: BindingSpec = SPEC_c638d0408332;
}

pub struct Binding_779eaa2985da;
pub const ID_779eaa2985da: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetCurrentWard",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetCurrentWard~System.SByte"
);
pub const ABI_779eaa2985da: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0xec, 0xf5, 0x06, 0x1e, 0xd5, 0xdb, 0x04, 0xe1, 0x02, 0x5e, 0xc5, 0x22, 0x93, 0xab, 0x22, 0x25, 0xab, 0xf5,
  0x2b, 0x8f, 0x53, 0x41, 0x9e, 0xe4, 0x40, 0xaa, 0x69, 0x31, 0xdc, 0x21, 0xf1
]);
pub const SPEC_779eaa2985da: BindingSpec = BindingSpec::new(
  ID_779eaa2985da,
  BindingKind::Direct,
  ABI_779eaa2985da,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_779eaa2985da {
  const SPEC: BindingSpec = SPEC_779eaa2985da;
}

pub struct Binding_d003eba9d1c9;
pub const ID_d003eba9d1c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetFurnitureManager",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetFurnitureManager~FFXIVClientStructs.FFXIV.Client.Game.HousingFurnitureManager*"
);
pub const ABI_d003eba9d1c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x26, 0x87, 0xc3, 0xed, 0xd6, 0xf4, 0xd1, 0x29, 0x2b, 0xef, 0xde, 0x57, 0x6c, 0xca, 0x75, 0xcd, 0x6e, 0x02,
  0xaa, 0x29, 0x26, 0xce, 0x85, 0x62, 0xb0, 0x03, 0x3b, 0xa4, 0x54, 0x37, 0x9a
]);
pub const SPEC_d003eba9d1c9: BindingSpec = BindingSpec::new(
  ID_d003eba9d1c9,
  BindingKind::Direct,
  ABI_d003eba9d1c9,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_d003eba9d1c9 {
  const SPEC: BindingSpec = SPEC_d003eba9d1c9;
}

pub struct Binding_b3e56254b648;
pub const ID_b3e56254b648: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetInvertedBrightness",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetInvertedBrightness~System.Byte"
);
pub const ABI_b3e56254b648: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0xe1, 0xff, 0x15, 0x6a, 0x80, 0xe7, 0x98, 0xb0, 0xa2, 0x26, 0x6a, 0x70, 0xd5, 0x8f, 0xf8, 0x80, 0x1a, 0x93,
  0xa8, 0x46, 0x00, 0x8b, 0x09, 0xb0, 0x75, 0xad, 0xd7, 0x1d, 0xc4, 0x9f, 0x57
]);
pub const SPEC_b3e56254b648: BindingSpec = BindingSpec::new(
  ID_b3e56254b648,
  BindingKind::Direct,
  ABI_b3e56254b648,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_b3e56254b648 {
  const SPEC: BindingSpec = SPEC_b3e56254b648;
}

pub struct Binding_15b1cebd3f31;
pub const ID_15b1cebd3f31: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetOriginalHouseTerritoryTypeId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetOriginalHouseTerritoryTypeId~System.UInt32"
);
pub const ABI_15b1cebd3f31: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0x30, 0xcc, 0xcb, 0xba, 0xb4, 0xcd, 0x39, 0x0c, 0x4b, 0x9a, 0x44, 0xe2, 0x63, 0xf1, 0x84, 0x4b, 0x5c, 0xf2,
  0x59, 0x83, 0x12, 0x6f, 0x84, 0xcd, 0xcd, 0xab, 0x2d, 0x36, 0xd6, 0xa0, 0x10
]);
pub const SPEC_15b1cebd3f31: BindingSpec = BindingSpec::new(
  ID_15b1cebd3f31,
  BindingKind::Direct,
  ABI_15b1cebd3f31,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_15b1cebd3f31 {
  const SPEC: BindingSpec = SPEC_15b1cebd3f31;
}

pub struct Binding_a9c3567c014a;
pub const ID_a9c3567c014a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetSubmarineSurveyDuration",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetSubmarineSurveyDuration(System.Byte,System.Int16)~System.UInt32"
);
pub const ABI_a9c3567c014a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xd7, 0x3a, 0x1c, 0x71, 0x0e, 0xdf, 0xd5, 0x46, 0xb1, 0xe3, 0xb3, 0x56, 0x4c, 0x95, 0x53, 0x75, 0x6d, 0xa4,
  0xa4, 0xdc, 0xdf, 0x5f, 0xad, 0xab, 0x6f, 0xe8, 0xd7, 0x3a, 0xd7, 0x1d, 0xa2
]);
pub const SPEC_a9c3567c014a: BindingSpec = BindingSpec::new(
  ID_a9c3567c014a,
  BindingKind::Direct,
  ABI_a9c3567c014a,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_a9c3567c014a {
  const SPEC: BindingSpec = SPEC_a9c3567c014a;
}

pub struct Binding_cf24715106c2;
pub const ID_cf24715106c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetSubmarineVoyageDistance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetSubmarineVoyageDistance(System.Byte,System.Byte)~System.UInt32"
);
pub const ABI_cf24715106c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0xc5, 0x7a, 0x70, 0x85, 0x32, 0x50, 0xaf, 0x0e, 0x57, 0x19, 0x69, 0x68, 0x32, 0xae, 0x3e, 0x30, 0x89, 0x37,
  0x29, 0x79, 0x47, 0xdd, 0x12, 0x69, 0x56, 0x0a, 0xa4, 0x86, 0xcd, 0x26, 0x77
]);
pub const SPEC_cf24715106c2: BindingSpec = BindingSpec::new(
  ID_cf24715106c2,
  BindingKind::Direct,
  ABI_cf24715106c2,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_cf24715106c2 {
  const SPEC: BindingSpec = SPEC_cf24715106c2;
}

pub struct Binding_2c54687781fd;
pub const ID_2c54687781fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "GetSubmarineVoyageTime",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.GetSubmarineVoyageTime(System.Byte,System.Byte,System.Int16)~System.UInt32"
);
pub const ABI_2c54687781fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xcc, 0x82, 0x5a, 0x41, 0xab, 0x79, 0x46, 0xf5, 0x7e, 0x59, 0x7b, 0xea, 0xd0, 0xfa, 0xab, 0x87, 0x9f, 0x70,
  0xc7, 0xbd, 0xf0, 0x68, 0x2f, 0x76, 0x1c, 0x01, 0xda, 0x16, 0x63, 0xd2, 0x70
]);
pub const SPEC_2c54687781fd: BindingSpec = BindingSpec::new(
  ID_2c54687781fd,
  BindingKind::Direct,
  ABI_2c54687781fd,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_2c54687781fd {
  const SPEC: BindingSpec = SPEC_2c54687781fd;
}

pub struct Binding_35bd93e2d0d3;
pub const ID_35bd93e2d0d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "HasHousePermissions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.HasHousePermissions~System.Boolean"
);
pub const ABI_35bd93e2d0d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x92, 0x38, 0xcf, 0xb5, 0xac, 0x0d, 0x57, 0x9c, 0xe4, 0x61, 0x5c, 0xab, 0xc2, 0x09, 0x3b, 0x32, 0xaa, 0x2e,
  0xcb, 0xac, 0x4f, 0x03, 0xb2, 0xd8, 0x19, 0x7d, 0x90, 0x22, 0xbf, 0x60, 0xfa
]);
pub const SPEC_35bd93e2d0d3: BindingSpec = BindingSpec::new(
  ID_35bd93e2d0d3,
  BindingKind::Direct,
  ABI_35bd93e2d0d3,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_35bd93e2d0d3 {
  const SPEC: BindingSpec = SPEC_35bd93e2d0d3;
}

pub struct Binding_c3af06a5eae5;
pub const ID_c3af06a5eae5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.HousingManager*"
);
pub const ABI_c3af06a5eae5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x9f, 0xe6, 0x38, 0xca, 0x93, 0x27, 0xc3, 0x91, 0x9d, 0xaf, 0x1c, 0x10, 0x92, 0xe3, 0x55, 0x89, 0x20, 0x1d,
  0x5d, 0x98, 0x4c, 0x8f, 0x0e, 0x8e, 0x6c, 0xd9, 0x15, 0xb9, 0xe1, 0xa2, 0xd2
]);
pub const SPEC_c3af06a5eae5: BindingSpec = BindingSpec::new(
  ID_c3af06a5eae5,
  BindingKind::Static,
  ABI_c3af06a5eae5,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_c3af06a5eae5 {
  const SPEC: BindingSpec = SPEC_c3af06a5eae5;
}

pub struct Binding_b97cfac2dfea;
pub const ID_b97cfac2dfea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "IsInWorkshop",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.IsInWorkshop~System.Boolean"
);
pub const ABI_b97cfac2dfea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x93, 0x34, 0x56, 0xb8, 0x61, 0x3d, 0xec, 0x1a, 0x80, 0x53, 0x7a, 0x86, 0xe6, 0x2a, 0x46, 0xf1, 0x56, 0x29,
  0x74, 0x7f, 0x18, 0x97, 0xd3, 0xad, 0x58, 0x05, 0xc5, 0xc3, 0xdb, 0x11, 0x89
]);
pub const SPEC_b97cfac2dfea: BindingSpec = BindingSpec::new(
  ID_b97cfac2dfea,
  BindingKind::Direct,
  ABI_b97cfac2dfea,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_b97cfac2dfea {
  const SPEC: BindingSpec = SPEC_b97cfac2dfea;
}

pub struct Binding_7aa0d7d4cb04;
pub const ID_7aa0d7d4cb04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "IsInside",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.IsInside~System.Boolean"
);
pub const ABI_7aa0d7d4cb04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x77, 0xf5, 0xbb, 0xd1, 0xf6, 0x17, 0x41, 0x2f, 0xb3, 0x19, 0x5a, 0x2c, 0xe3, 0xed, 0x01, 0x21, 0x42, 0xda,
  0x95, 0xc3, 0x80, 0xcc, 0xa1, 0x73, 0x3a, 0x7a, 0xd9, 0x96, 0xa9, 0x82, 0xda
]);
pub const SPEC_7aa0d7d4cb04: BindingSpec = BindingSpec::new(
  ID_7aa0d7d4cb04,
  BindingKind::Direct,
  ABI_7aa0d7d4cb04,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_7aa0d7d4cb04 {
  const SPEC: BindingSpec = SPEC_7aa0d7d4cb04;
}

pub struct Binding_1de08e0c3ae8;
pub const ID_1de08e0c3ae8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "IsOutside",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.IsOutside~System.Boolean"
);
pub const ABI_1de08e0c3ae8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xbd, 0x0b, 0xaf, 0x6e, 0x1b, 0x91, 0xf8, 0x81, 0x64, 0x56, 0x75, 0xa6, 0x43, 0x3f, 0x08, 0x07, 0x59, 0x1c,
  0xf1, 0x5f, 0x5c, 0x19, 0x31, 0xdc, 0x6d, 0x66, 0x93, 0xc4, 0xe1, 0xe5, 0x7d
]);
pub const SPEC_1de08e0c3ae8: BindingSpec = BindingSpec::new(
  ID_1de08e0c3ae8,
  BindingKind::Direct,
  ABI_1de08e0c3ae8,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_1de08e0c3ae8 {
  const SPEC: BindingSpec = SPEC_1de08e0c3ae8;
}

pub struct Binding_f357687e46a8;
pub const ID_f357687e46a8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "IsSubmarineExplorationExplored",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.IsSubmarineExplorationExplored(System.Byte)~System.Boolean"
);
pub const ABI_f357687e46a8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x8b, 0xd4, 0xad, 0x97, 0x62, 0x37, 0x5f, 0xd8, 0xc2, 0xd6, 0xe2, 0x71, 0xb0, 0x9b, 0x93, 0xcf, 0x2c, 0x1a,
  0x49, 0x3c, 0x76, 0xbb, 0xa6, 0xb4, 0x40, 0x07, 0x5b, 0xff, 0x80, 0x79, 0xa0
]);
pub const SPEC_f357687e46a8: BindingSpec = BindingSpec::new(
  ID_f357687e46a8,
  BindingKind::Direct,
  ABI_f357687e46a8,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_f357687e46a8 {
  const SPEC: BindingSpec = SPEC_f357687e46a8;
}

pub struct Binding_807b6ce258b5;
pub const ID_807b6ce258b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "IsSubmarineExplorationUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.IsSubmarineExplorationUnlocked(System.Byte)~System.Boolean"
);
pub const ABI_807b6ce258b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x7a, 0x69, 0x50, 0x4b, 0x62, 0x02, 0x94, 0x25, 0xf2, 0xf0, 0x8a, 0x9b, 0xdc, 0x92, 0x2a, 0x97, 0xff, 0x6d,
  0xd9, 0xb0, 0xee, 0x92, 0x58, 0x49, 0xe6, 0x9f, 0xf7, 0x88, 0xf9, 0xce, 0xda
]);
pub const SPEC_807b6ce258b5: BindingSpec = BindingSpec::new(
  ID_807b6ce258b5,
  BindingKind::Direct,
  ABI_807b6ce258b5,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_807b6ce258b5 {
  const SPEC: BindingSpec = SPEC_807b6ce258b5;
}

pub struct Binding_6ed15d501962;
pub const ID_6ed15d501962: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "MoveToEntry",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.MoveToEntry~System.Boolean"
);
pub const ABI_6ed15d501962: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x1b, 0x38, 0xe5, 0xf8, 0x7e, 0xce, 0x06, 0x79, 0x09, 0xe0, 0x3a, 0xa5, 0x6c, 0xe1, 0x5a, 0x14, 0x7b, 0x8f,
  0x09, 0x95, 0xaf, 0xb6, 0xc4, 0xf2, 0x8b, 0xed, 0xbc, 0x2a, 0xaa, 0x7e, 0xb2
]);
pub const SPEC_6ed15d501962: BindingSpec = BindingSpec::new(
  ID_6ed15d501962,
  BindingKind::Direct,
  ABI_6ed15d501962,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_6ed15d501962 {
  const SPEC: BindingSpec = SPEC_6ed15d501962;
}

pub struct Binding_dd41dac88980;
pub const ID_dd41dac88980: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingManager",
  "RequestWardInfo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingManager.RequestWardInfo(System.UInt16,System.Byte)"
);
pub const ABI_dd41dac88980: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0xdc, 0x13, 0xca, 0x24, 0x80, 0xe0, 0x8c, 0xb2, 0x5d, 0x2c, 0x69, 0xa9, 0xaf, 0xc4, 0x76, 0x3d, 0x82, 0x9f,
  0x4f, 0xa1, 0x16, 0xf0, 0xae, 0xbe, 0xca, 0xcf, 0xfe, 0x6d, 0x6f, 0x7e, 0x25
]);
pub const SPEC_dd41dac88980: BindingSpec = BindingSpec::new(
  ID_dd41dac88980,
  BindingKind::Direct,
  ABI_dd41dac88980,
  super::layouts_003::Layout_39ba88a02ea5
);
impl Binding for Binding_dd41dac88980 {
  const SPEC: BindingSpec = SPEC_dd41dac88980;
}

pub struct Binding_32eab424a136;
pub const ID_32eab424a136: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingTemporaryObject",
  "SetData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingTemporaryObject.SetData(System.Byte,System.UInt16,System.Byte,System.Byte,System.Boolean)~System.Boolean"
);
pub const ABI_32eab424a136: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x46, 0x53, 0xe9, 0xca, 0xf0, 0x6b, 0xd9, 0x87, 0x5f, 0x96, 0x0c, 0xf0, 0x81, 0x52, 0x86, 0x9b, 0x19, 0x10,
  0xbe, 0xf4, 0x0e, 0x71, 0x15, 0xe8, 0xec, 0x12, 0xb4, 0xa2, 0x40, 0x08, 0xca
]);
pub const SPEC_32eab424a136: BindingSpec = BindingSpec::new(
  ID_32eab424a136,
  BindingKind::Direct,
  ABI_32eab424a136,
  super::layouts_003::Layout_b97998bf4b48
);
impl Binding for Binding_32eab424a136 {
  const SPEC: BindingSpec = SPEC_32eab424a136;
}

pub struct Binding_de508c969b2e;
pub const ID_de508c969b2e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingTerritory",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory*"
);
pub const ABI_de508c969b2e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0xd8, 0xe9, 0x29, 0xb0, 0x6b, 0x6f, 0x4d, 0xb0, 0xae, 0xe9, 0x0c, 0xd7, 0x15, 0x45, 0xd1, 0x2f, 0xdd, 0xb7,
  0xb8, 0x6e, 0x81, 0xfd, 0x20, 0xa2, 0x70, 0xf5, 0x45, 0xf7, 0x72, 0xc4, 0x26
]);
pub const SPEC_de508c969b2e: BindingSpec = BindingSpec::new(
  ID_de508c969b2e,
  BindingKind::Virtual,
  ABI_de508c969b2e,
  super::layouts_003::Layout_6e8623c029df
);
impl Binding for Binding_de508c969b2e {
  const SPEC: BindingSpec = SPEC_de508c969b2e;
}

pub struct Binding_5dbd412d55c0;
pub const ID_5dbd412d55c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingTerritory",
  "IsLoaded",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory.IsLoaded~System.Boolean"
);
pub const ABI_5dbd412d55c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x36, 0x17, 0x7b, 0xec, 0x3d, 0x3e, 0xf3, 0x0f, 0x7f, 0xb1, 0xdd, 0x36, 0x62, 0x6d, 0xcf, 0x9f, 0x7c, 0xe3,
  0x36, 0x9e, 0x8a, 0x38, 0x85, 0x01, 0xfe, 0x5c, 0x58, 0x77, 0xd5, 0x0f, 0xe5
]);
pub const SPEC_5dbd412d55c0: BindingSpec = BindingSpec::new(
  ID_5dbd412d55c0,
  BindingKind::Virtual,
  ABI_5dbd412d55c0,
  super::layouts_003::Layout_6e8623c029df
);
impl Binding for Binding_5dbd412d55c0 {
  const SPEC: BindingSpec = SPEC_5dbd412d55c0;
}

pub struct Binding_aa99030a6a49;
pub const ID_aa99030a6a49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "HousingTerritory",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.HousingTerritory.Update"
);
pub const ABI_aa99030a6a49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0xef, 0xc4, 0xfa, 0x45, 0xac, 0x72, 0x50, 0xf2, 0x8d, 0x56, 0x82, 0x91, 0x0a, 0x89, 0xaa, 0x80, 0x11, 0xd8,
  0x7e, 0xd7, 0xde, 0x4b, 0x51, 0x0f, 0xf7, 0x3f, 0x14, 0x10, 0x7d, 0xf0, 0x44
]);
pub const SPEC_aa99030a6a49: BindingSpec = BindingSpec::new(
  ID_aa99030a6a49,
  BindingKind::Virtual,
  ABI_aa99030a6a49,
  super::layouts_003::Layout_6e8623c029df
);
impl Binding for Binding_aa99030a6a49 {
  const SPEC: BindingSpec = SPEC_aa99030a6a49;
}

pub struct Binding_bd7600155097;
pub const ID_bd7600155097: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "ApplyMapEffect",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.ApplyMapEffect(System.UInt32,System.UInt16,System.UInt16)"
);
pub const ABI_bd7600155097: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0x9c, 0xa6, 0xe4, 0xf9, 0xaf, 0x05, 0x4d, 0x7b, 0x5c, 0x58, 0x0a, 0x83, 0xda, 0x50, 0xbe, 0x7b, 0x73, 0xbd,
  0xdb, 0xc8, 0x66, 0xf1, 0xd7, 0x27, 0x03, 0xcd, 0x76, 0x3f, 0x7c, 0xb7, 0x26
]);
pub const SPEC_bd7600155097: BindingSpec = BindingSpec::new(
  ID_bd7600155097,
  BindingKind::Direct,
  ABI_bd7600155097,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_bd7600155097 {
  const SPEC: BindingSpec = SPEC_bd7600155097;
}

pub struct Binding_8ea48129d412;
pub const ID_8ea48129d412: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "GetContentTimeMax",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.GetContentTimeMax~System.UInt32"
);
pub const ABI_8ea48129d412: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x6e, 0x3f, 0xe2, 0xeb, 0xe7, 0x6c, 0x60, 0x1e, 0x10, 0x20, 0x98, 0xd4, 0x15, 0x90, 0x73, 0x3f, 0x11, 0xdf,
  0x23, 0x38, 0x31, 0x57, 0x4d, 0x69, 0x6e, 0x36, 0x3f, 0xc8, 0x86, 0xd7, 0x0c
]);
pub const SPEC_8ea48129d412: BindingSpec = BindingSpec::new(
  ID_8ea48129d412,
  BindingKind::Virtual,
  ABI_8ea48129d412,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_8ea48129d412 {
  const SPEC: BindingSpec = SPEC_8ea48129d412;
}

pub struct Binding_122b3eabcddd;
pub const ID_122b3eabcddd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "GetCurrentLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.GetCurrentLevel~System.UInt32"
);
pub const ABI_122b3eabcddd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x24, 0x1c, 0x67, 0xe8, 0x83, 0x6a, 0x01, 0xc4, 0xac, 0xb6, 0x06, 0x76, 0x80, 0xb2, 0x3e, 0x9f, 0x4d, 0xca,
  0x8e, 0x4d, 0x3a, 0x65, 0x4d, 0xd6, 0xe7, 0x66, 0x77, 0x28, 0x3a, 0x4a, 0x85
]);
pub const SPEC_122b3eabcddd: BindingSpec = BindingSpec::new(
  ID_122b3eabcddd,
  BindingKind::Virtual,
  ABI_122b3eabcddd,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_122b3eabcddd {
  const SPEC: BindingSpec = SPEC_122b3eabcddd;
}

pub struct Binding_1e5691c93e2f;
pub const ID_1e5691c93e2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "GetInstanceContentText",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.GetInstanceContentText(System.UInt32)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_1e5691c93e2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0x81, 0xeb, 0x35, 0xaf, 0x56, 0xfb, 0x3c, 0x07, 0x98, 0xb2, 0xc4, 0xc5, 0xf2, 0xdd, 0x7a, 0xf9, 0xe7, 0x89,
  0x59, 0x34, 0x5d, 0x50, 0x80, 0xe6, 0x84, 0xd8, 0xd3, 0xa7, 0x43, 0xbf, 0xca
]);
pub const SPEC_1e5691c93e2f: BindingSpec = BindingSpec::new(
  ID_1e5691c93e2f,
  BindingKind::Virtual,
  ABI_1e5691c93e2f,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_1e5691c93e2f {
  const SPEC: BindingSpec = SPEC_1e5691c93e2f;
}

pub struct Binding_f3ea41f926f2;
pub const ID_f3ea41f926f2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "GetMaxLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.GetMaxLevel~System.UInt32"
);
pub const ABI_f3ea41f926f2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x7c, 0x7f, 0x0f, 0xb3, 0x1c, 0xcd, 0x72, 0x56, 0x2d, 0x76, 0x96, 0x5d, 0x13, 0x83, 0xdf, 0x75, 0x5c, 0xed,
  0x95, 0xd9, 0x1f, 0xbb, 0x18, 0x14, 0x4e, 0xc2, 0xed, 0xcc, 0x4a, 0x29, 0x06
]);
pub const SPEC_f3ea41f926f2: BindingSpec = BindingSpec::new(
  ID_f3ea41f926f2,
  BindingKind::Virtual,
  ABI_f3ea41f926f2,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_f3ea41f926f2 {
  const SPEC: BindingSpec = SPEC_f3ea41f926f2;
}

pub struct Binding_a2ef85fb9798;
pub const ID_a2ef85fb9798: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "LoadInstanceContentTexts",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.LoadInstanceContentTexts(System.UInt32,System.UInt32)~System.Void*"
);
pub const ABI_a2ef85fb9798: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xcd, 0xa8, 0xa7, 0xeb, 0x8b, 0x2f, 0x08, 0xce, 0x99, 0xe3, 0xde, 0xde, 0x6b, 0xfe, 0xfa, 0xd3, 0xca, 0x2e,
  0xe3, 0xd5, 0xb2, 0x11, 0xec, 0xe7, 0x4b, 0x35, 0xb7, 0xaa, 0x43, 0x94, 0xc3
]);
pub const SPEC_a2ef85fb9798: BindingSpec = BindingSpec::new(
  ID_a2ef85fb9798,
  BindingKind::Direct,
  ABI_a2ef85fb9798,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_a2ef85fb9798 {
  const SPEC: BindingSpec = SPEC_a2ef85fb9798;
}

pub struct Binding_15ebbca9bf56;
pub const ID_15ebbca9bf56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "PlayMapEffectTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.PlayMapEffectTimeline(System.UInt32,System.UInt16)~System.Boolean"
);
pub const ABI_15ebbca9bf56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x89, 0xf7, 0x29, 0x70, 0x8e, 0x4b, 0x2b, 0x88, 0xc3, 0x73, 0x68, 0x2a, 0xde, 0xc8, 0xa1, 0xf3, 0xa4, 0x44,
  0xa5, 0x6f, 0x4c, 0x3b, 0xdd, 0xaf, 0x18, 0xa3, 0xa9, 0x75, 0xa9, 0x48, 0xdd
]);
pub const SPEC_15ebbca9bf56: BindingSpec = BindingSpec::new(
  ID_15ebbca9bf56,
  BindingKind::Direct,
  ABI_15ebbca9bf56,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_15ebbca9bf56 {
  const SPEC: BindingSpec = SPEC_15ebbca9bf56;
}

pub struct Binding_a2bfbb712005;
pub const ID_a2bfbb712005: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "ProcessCommonDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.ProcessCommonDirectorUpdate(System.UInt32,System.UInt32,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_a2bfbb712005: AbiContract = AbiContract::new(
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
  0x8a, 0x8b, 0xd2, 0x42, 0x47, 0xe9, 0xd9, 0x96, 0x62, 0xa7, 0x76, 0x21, 0xad, 0x30, 0x1f, 0xe6, 0x75, 0x26, 0x95,
  0xac, 0x43, 0xa8, 0x41, 0xed, 0x61, 0xee, 0x13, 0x89, 0x0f, 0xa5, 0x7b, 0x46
]);
pub const SPEC_a2bfbb712005: BindingSpec = BindingSpec::new(
  ID_a2bfbb712005,
  BindingKind::Direct,
  ABI_a2bfbb712005,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_a2bfbb712005 {
  const SPEC: BindingSpec = SPEC_a2bfbb712005;
}

pub struct Binding_4742bd4c39f6;
pub const ID_4742bd4c39f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "ContentDirector",
  "ProcessDirectorSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector.ProcessDirectorSpecificDirectorUpdate(System.UInt32,System.UInt32*)"
);
pub const ABI_4742bd4c39f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xa3, 0xb4, 0x43, 0x31, 0xb2, 0x96, 0xc9, 0x88, 0x4c, 0xfd, 0x2f, 0x33, 0xfb, 0xfa, 0x70, 0xc7, 0xf7, 0x73,
  0xbb, 0x93, 0xbc, 0xe7, 0x11, 0x36, 0xf4, 0x55, 0x24, 0x8a, 0x05, 0x1d, 0x40
]);
pub const SPEC_4742bd4c39f6: BindingSpec = BindingSpec::new(
  ID_4742bd4c39f6,
  BindingKind::Virtual,
  ABI_4742bd4c39f6,
  super::layouts_003::Layout_6dd44aa367cc
);
impl Binding for Binding_4742bd4c39f6 {
  const SPEC: BindingSpec = SPEC_4742bd4c39f6;
}

pub struct Binding_90ae3081fa79;
pub const ID_90ae3081fa79: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "DynamicEvent",
  "IsActive",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.DynamicEvent.IsActive~System.Boolean"
);
pub const ABI_90ae3081fa79: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x5b, 0x39, 0x40, 0xee, 0xbd, 0x22, 0x8d, 0x64, 0x01, 0x82, 0x62, 0x39, 0x60, 0x7f, 0x32, 0x80, 0x7e, 0xa3,
  0x53, 0xe5, 0x49, 0xef, 0x47, 0x2c, 0xa5, 0xa9, 0x96, 0xba, 0xcb, 0xb9, 0xae
]);
pub const SPEC_90ae3081fa79: BindingSpec = BindingSpec::new(
  ID_90ae3081fa79,
  BindingKind::Direct,
  ABI_90ae3081fa79,
  super::layouts_003::Layout_ed8713020bd8
);
impl Binding for Binding_90ae3081fa79 {
  const SPEC: BindingSpec = SPEC_90ae3081fa79;
}

pub struct Binding_47ec08720c80;
pub const ID_47ec08720c80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "DynamicEventContainer",
  "GetCurrentEvent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.DynamicEventContainer.GetCurrentEvent~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.DynamicEvent*"
);
pub const ABI_47ec08720c80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x31, 0xc2, 0xbe, 0xb8, 0x45, 0xb1, 0x8c, 0x9b, 0x01, 0x43, 0x24, 0x90, 0xba, 0x99, 0xa8, 0x32, 0xa2, 0x48,
  0x3d, 0xf0, 0x01, 0x10, 0xa6, 0x43, 0xa3, 0x35, 0x5e, 0xa2, 0x37, 0x7e, 0xc3
]);
pub const SPEC_47ec08720c80: BindingSpec = BindingSpec::new(
  ID_47ec08720c80,
  BindingKind::Direct,
  ABI_47ec08720c80,
  super::layouts_003::Layout_e2f4bf4e2be6
);
impl Binding for Binding_47ec08720c80 {
  const SPEC: BindingSpec = SPEC_47ec08720c80;
}

pub struct Binding_2f64c106bb6b;
pub const ID_2f64c106bb6b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "DynamicEventContainer",
  "GetInstance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.DynamicEventContainer.GetInstance~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.DynamicEventContainer*"
);
pub const ABI_2f64c106bb6b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xdd, 0xdb, 0x3f, 0x1c, 0xfa, 0x91, 0x4d, 0x69, 0x06, 0x56, 0xac, 0x29, 0x51, 0xf5, 0xf9, 0xc4, 0x1b, 0xdc,
  0x27, 0x70, 0x8e, 0x66, 0x24, 0xf2, 0xe9, 0x50, 0x65, 0x13, 0x01, 0x00, 0xe7
]);
pub const SPEC_2f64c106bb6b: BindingSpec = BindingSpec::new(
  ID_2f64c106bb6b,
  BindingKind::Direct,
  ABI_2f64c106bb6b,
  super::layouts_003::Layout_e2f4bf4e2be6
);
impl Binding for Binding_2f64c106bb6b {
  const SPEC: BindingSpec = SPEC_2f64c106bb6b;
}

pub struct Binding_10d3c299c625;
pub const ID_10d3c299c625: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "InstanceContentCrucibleOfTheUnbroken",
  "UseItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentCrucibleOfTheUnbroken.UseItem(System.UInt32,System.Int32)"
);
pub const ABI_10d3c299c625: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x18, 0xc6, 0x65, 0x80, 0x80, 0x10, 0x0b, 0x31, 0x39, 0x62, 0x3e, 0xee, 0x87, 0xe1, 0x2c, 0x36, 0x55, 0x3e,
  0x46, 0x43, 0x64, 0x14, 0x5d, 0x7f, 0x25, 0xbd, 0x67, 0xc8, 0x09, 0x33, 0x34
]);
pub const SPEC_10d3c299c625: BindingSpec = BindingSpec::new(
  ID_10d3c299c625,
  BindingKind::Direct,
  ABI_10d3c299c625,
  super::layouts_003::Layout_271ffed02f18
);
impl Binding for Binding_10d3c299c625 {
  const SPEC: BindingSpec = SPEC_10d3c299c625;
}

pub struct Binding_c60490b8a060;
pub const ID_c60490b8a060: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "InstanceContentDeepDungeon",
  "UsePomander",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentDeepDungeon.UsePomander(System.UInt32)"
);
pub const ABI_c60490b8a060: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x96, 0x7d, 0x38, 0xeb, 0x8b, 0x99, 0x42, 0x27, 0x7c, 0xd1, 0x67, 0x7a, 0xa0, 0xa6, 0x03, 0xba, 0x2e, 0x2e,
  0x0d, 0x67, 0xc8, 0x25, 0xd2, 0xbd, 0x40, 0xb0, 0x84, 0xb6, 0xbd, 0xd1, 0x19
]);
pub const SPEC_c60490b8a060: BindingSpec = BindingSpec::new(
  ID_c60490b8a060,
  BindingKind::Direct,
  ABI_c60490b8a060,
  super::layouts_003::Layout_0534c3c82d52
);
impl Binding for Binding_c60490b8a060 {
  const SPEC: BindingSpec = SPEC_c60490b8a060;
}

pub struct Binding_e949d46248fc;
pub const ID_e949d46248fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "InstanceContentDeepDungeon",
  "UseStone",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentDeepDungeon.UseStone(System.UInt32)"
);
pub const ABI_e949d46248fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x4a, 0xd1, 0xc4, 0xab, 0x5b, 0xbd, 0x04, 0xc3, 0xa7, 0x38, 0x89, 0xa6, 0x55, 0x9f, 0x37, 0xa5, 0x9f, 0x2f,
  0x1f, 0xa4, 0x88, 0x60, 0xec, 0x26, 0x1f, 0xd1, 0x44, 0x38, 0xc8, 0xfd, 0x0b
]);
pub const SPEC_e949d46248fc: BindingSpec = BindingSpec::new(
  ID_e949d46248fc,
  BindingKind::Direct,
  ABI_e949d46248fc,
  super::layouts_003::Layout_0534c3c82d52
);
impl Binding for Binding_e949d46248fc {
  const SPEC: BindingSpec = SPEC_e949d46248fc;
}

pub struct Binding_03ad6ba89b79;
pub const ID_03ad6ba89b79: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "InstanceContentDirector",
  "DispatchContentSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentDirector.DispatchContentSpecificDirectorUpdate(System.UInt32,System.UInt32*)"
);
pub const ABI_03ad6ba89b79: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x9b, 0x88, 0x83, 0x07, 0xe6, 0x0f, 0x1b, 0x07, 0x05, 0xd4, 0x3b, 0xcd, 0x8d, 0x43, 0x56, 0x23, 0xab, 0xc5,
  0xaf, 0xbb, 0x3d, 0xd9, 0xfd, 0xad, 0xaa, 0x6b, 0x69, 0x09, 0xbd, 0xdb, 0xc1
]);
pub const SPEC_03ad6ba89b79: BindingSpec = BindingSpec::new(
  ID_03ad6ba89b79,
  BindingKind::Virtual,
  ABI_03ad6ba89b79,
  super::layouts_003::Layout_2048f80ee7bd
);
impl Binding for Binding_03ad6ba89b79 {
  const SPEC: BindingSpec = SPEC_03ad6ba89b79;
}

pub struct Binding_4db2a0b369c0;
pub const ID_4db2a0b369c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "InstanceContentDirector",
  "ProcessContentSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentDirector.ProcessContentSpecificDirectorUpdate(System.UInt32,System.UInt32,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_4db2a0b369c0: AbiContract = AbiContract::new(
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
  0xf2, 0xbb, 0x59, 0x79, 0xb1, 0x6e, 0x1b, 0xe6, 0x63, 0xad, 0xf8, 0x33, 0xe5, 0x08, 0x04, 0x21, 0x58, 0x54, 0x8a,
  0xce, 0x38, 0x3b, 0x05, 0xfd, 0x6c, 0x95, 0x8f, 0x84, 0x41, 0x37, 0x65, 0x80
]);
pub const SPEC_4db2a0b369c0: BindingSpec = BindingSpec::new(
  ID_4db2a0b369c0,
  BindingKind::Virtual,
  ABI_4db2a0b369c0,
  super::layouts_003::Layout_2048f80ee7bd
);
impl Binding for Binding_4db2a0b369c0 {
  const SPEC: BindingSpec = SPEC_4db2a0b369c0;
}

pub struct Binding_51ce90207f4c;
pub const ID_51ce90207f4c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentBozja",
  "GetInstance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentBozja.GetInstance~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentBozja*"
);
pub const ABI_51ce90207f4c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xb8, 0x51, 0x5f, 0xde, 0x71, 0xee, 0x56, 0xe5, 0xe2, 0xa8, 0x41, 0xf4, 0x93, 0x9f, 0x6e, 0xe1, 0xcc, 0xa7,
  0xc1, 0x08, 0xa1, 0xcc, 0xcb, 0xb4, 0x72, 0xae, 0xb5, 0x87, 0x3e, 0x79, 0x58
]);
pub const SPEC_51ce90207f4c: BindingSpec = BindingSpec::new(
  ID_51ce90207f4c,
  BindingKind::Direct,
  ABI_51ce90207f4c,
  super::layouts_003::Layout_edac4e41b332
);
impl Binding for Binding_51ce90207f4c {
  const SPEC: BindingSpec = SPEC_51ce90207f4c;
}

pub struct Binding_eab8bfcce2b9;
pub const ID_eab8bfcce2b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentBozja",
  "GetState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentBozja.GetState~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.BozjaState*"
);
pub const ABI_eab8bfcce2b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x72, 0xb6, 0xd1, 0x8b, 0x6c, 0x8e, 0x5a, 0x43, 0x86, 0x92, 0x7a, 0xe1, 0x1a, 0x4b, 0x41, 0x7d, 0xc4, 0x47,
  0x82, 0x2b, 0x03, 0x66, 0xc2, 0x66, 0x33, 0x53, 0x50, 0x01, 0xb8, 0x1a, 0x3b
]);
pub const SPEC_eab8bfcce2b9: BindingSpec = BindingSpec::new(
  ID_eab8bfcce2b9,
  BindingKind::Direct,
  ABI_eab8bfcce2b9,
  super::layouts_003::Layout_edac4e41b332
);
impl Binding for Binding_eab8bfcce2b9 {
  const SPEC: BindingSpec = SPEC_eab8bfcce2b9;
}

pub struct Binding_453a5540d964;
pub const ID_453a5540d964: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentBozja",
  "UseFromHolster",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentBozja.UseFromHolster(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_453a5540d964: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0xed, 0xc3, 0x5c, 0x0a, 0x94, 0xd6, 0x33, 0x20, 0x9d, 0x24, 0xbf, 0x6a, 0xe4, 0x33, 0xe4, 0x30, 0xf4, 0x4b,
  0x4b, 0x15, 0x45, 0xea, 0x8a, 0x5f, 0xee, 0x74, 0x2c, 0xc6, 0xc1, 0xca, 0x68
]);
pub const SPEC_453a5540d964: BindingSpec = BindingSpec::new(
  ID_453a5540d964,
  BindingKind::Direct,
  ABI_453a5540d964,
  super::layouts_003::Layout_edac4e41b332
);
impl Binding for Binding_453a5540d964 {
  const SPEC: BindingSpec = SPEC_453a5540d964;
}

pub struct Binding_8693458e6ef3;
pub const ID_8693458e6ef3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentDirector",
  "DispatchContentSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentDirector.DispatchContentSpecificDirectorUpdate(System.UInt32,System.UInt32*)"
);
pub const ABI_8693458e6ef3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xf6, 0x77, 0x96, 0x36, 0x5e, 0xe1, 0x59, 0x23, 0x05, 0x17, 0x4a, 0xad, 0xd5, 0xe9, 0x77, 0x7f, 0xd4, 0x40,
  0xb2, 0xf4, 0xb3, 0xc2, 0xe8, 0x3c, 0x4d, 0x27, 0xc7, 0x21, 0x37, 0x51, 0xb5
]);
pub const SPEC_8693458e6ef3: BindingSpec = BindingSpec::new(
  ID_8693458e6ef3,
  BindingKind::Virtual,
  ABI_8693458e6ef3,
  super::layouts_003::Layout_d933649081e4
);
impl Binding for Binding_8693458e6ef3 {
  const SPEC: BindingSpec = SPEC_8693458e6ef3;
}

pub struct Binding_418578f4e239;
pub const ID_418578f4e239: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentDirector",
  "ProcessContentSpecificDirectorUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentDirector.ProcessContentSpecificDirectorUpdate(System.UInt32,System.UInt32,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_418578f4e239: AbiContract = AbiContract::new(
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
  0x7a, 0x00, 0x6e, 0x35, 0x72, 0xc2, 0x13, 0x3e, 0xc9, 0x1d, 0xbc, 0xeb, 0x20, 0x76, 0x56, 0xdc, 0xd8, 0xe6, 0x45,
  0x6e, 0xaa, 0x39, 0x09, 0x57, 0x33, 0x0e, 0xb1, 0x05, 0xfd, 0x6a, 0xc0, 0x6d
]);
pub const SPEC_418578f4e239: BindingSpec = BindingSpec::new(
  ID_418578f4e239,
  BindingKind::Virtual,
  ABI_418578f4e239,
  super::layouts_003::Layout_d933649081e4
);
impl Binding for Binding_418578f4e239 {
  const SPEC: BindingSpec = SPEC_418578f4e239;
}

pub struct Binding_f662583ee74a;
pub const ID_f662583ee74a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentOccultCrescent",
  "ChangeSupportJob",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent.ChangeSupportJob(System.Byte)~System.Boolean"
);
pub const ABI_f662583ee74a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xfe, 0x01, 0xfc, 0x4f, 0x29, 0x9e, 0x1f, 0x7d, 0x4c, 0x4b, 0x92, 0xb7, 0xc9, 0xb8, 0xf3, 0x4f, 0x9d, 0x52,
  0x2d, 0xd2, 0xfd, 0xff, 0xab, 0x3e, 0xa7, 0x8b, 0x38, 0xa5, 0x4f, 0x4d, 0xd8
]);
pub const SPEC_f662583ee74a: BindingSpec = BindingSpec::new(
  ID_f662583ee74a,
  BindingKind::Direct,
  ABI_f662583ee74a,
  super::layouts_003::Layout_d744f8c1a19c
);
impl Binding for Binding_f662583ee74a {
  const SPEC: BindingSpec = SPEC_f662583ee74a;
}

pub struct Binding_b790fa57c48f;
pub const ID_b790fa57c48f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentOccultCrescent",
  "GetInstance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent.GetInstance~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent*"
);
pub const ABI_b790fa57c48f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x8b, 0xc7, 0xa2, 0xfe, 0xb4, 0x90, 0xc1, 0x84, 0x98, 0x7d, 0xef, 0xbc, 0xf1, 0xc1, 0xcf, 0xfe, 0x45, 0xc2,
  0x60, 0xfc, 0x18, 0xe9, 0x5e, 0x48, 0x09, 0x09, 0x79, 0xf0, 0x1a, 0xae, 0x71
]);
pub const SPEC_b790fa57c48f: BindingSpec = BindingSpec::new(
  ID_b790fa57c48f,
  BindingKind::Direct,
  ABI_b790fa57c48f,
  super::layouts_003::Layout_d744f8c1a19c
);
impl Binding for Binding_b790fa57c48f {
  const SPEC: BindingSpec = SPEC_b790fa57c48f;
}

pub struct Binding_030003182b0a;
pub const ID_030003182b0a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentOccultCrescent",
  "GetMKDData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent.GetMKDData~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.OccultCrescentMKDData*"
);
pub const ABI_030003182b0a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0xe2, 0xe0, 0x6f, 0x2d, 0xc6, 0x19, 0x21, 0x35, 0x4e, 0x42, 0x69, 0x55, 0xc1, 0x06, 0xfa, 0xa4, 0xaa, 0x12,
  0x42, 0xe7, 0x82, 0x18, 0xec, 0xe8, 0x37, 0x55, 0xc2, 0x20, 0x0a, 0xb0, 0xf9
]);
pub const SPEC_030003182b0a: BindingSpec = BindingSpec::new(
  ID_030003182b0a,
  BindingKind::Direct,
  ABI_030003182b0a,
  super::layouts_003::Layout_d744f8c1a19c
);
impl Binding for Binding_030003182b0a {
  const SPEC: BindingSpec = SPEC_030003182b0a;
}

pub struct Binding_406c41801e11;
pub const ID_406c41801e11: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentOccultCrescent",
  "GetState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent.GetState~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.OccultCrescentState*"
);
pub const ABI_406c41801e11: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x89, 0xdd, 0xd7, 0xc1, 0x52, 0x70, 0x74, 0x6a, 0x29, 0x4f, 0x08, 0xe7, 0xb2, 0x81, 0x51, 0x7d, 0xe8, 0x46,
  0x4a, 0x68, 0x20, 0x21, 0x2a, 0x2a, 0x25, 0x6a, 0xc3, 0x9a, 0xe7, 0x30, 0x83
]);
pub const SPEC_406c41801e11: BindingSpec = BindingSpec::new(
  ID_406c41801e11,
  BindingKind::Direct,
  ABI_406c41801e11,
  super::layouts_003::Layout_d744f8c1a19c
);
impl Binding for Binding_406c41801e11 {
  const SPEC: BindingSpec = SPEC_406c41801e11;
}

pub struct Binding_3742f58bb3d1;
pub const ID_3742f58bb3d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.InstanceContent",
  "PublicContentOccultCrescent",
  "IsChainTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentOccultCrescent.IsChainTarget(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)~System.Boolean"
);
pub const ABI_3742f58bb3d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x87, 0xa6, 0xaa, 0x28, 0x90, 0x16, 0xd7, 0x03, 0x81, 0x91, 0xa9, 0xa2, 0xe7, 0xc7, 0xd7, 0x80, 0x6d, 0x72,
  0xd4, 0x27, 0xbb, 0x3a, 0x2b, 0x18, 0xa6, 0xa2, 0x8f, 0x60, 0x63, 0x1d, 0xe5
]);
pub const SPEC_3742f58bb3d1: BindingSpec = BindingSpec::new(
  ID_3742f58bb3d1,
  BindingKind::Direct,
  ABI_3742f58bb3d1,
  super::layouts_003::Layout_d744f8c1a19c
);
impl Binding for Binding_3742f58bb3d1 {
  const SPEC: BindingSpec = SPEC_3742f58bb3d1;
}
