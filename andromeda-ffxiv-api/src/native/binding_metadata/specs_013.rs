#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_773a14e65dff;
pub const ID_773a14e65dff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsFixedItemLevelSync",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsFixedItemLevelSync~System.Boolean"
);
pub const ABI_773a14e65dff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x47, 0x70, 0x0f, 0xd8, 0xc9, 0xb3, 0x78, 0x96, 0x98, 0xbf, 0x4f, 0xa1, 0x68, 0xdc, 0x24, 0xe0, 0xd2, 0x2a,
  0x4d, 0x7e, 0x2b, 0x8a, 0x20, 0x12, 0xca, 0x6e, 0xb6, 0xc2, 0xc6, 0x99, 0x07
]);
pub const SPEC_773a14e65dff: BindingSpec = BindingSpec::new(
  ID_773a14e65dff,
  BindingKind::Virtual,
  ABI_773a14e65dff,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_773a14e65dff {
  const SPEC: BindingSpec = SPEC_773a14e65dff;
}

pub struct Binding_5fb4bfb5eedc;
pub const ID_5fb4bfb5eedc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsGrandCompanyRequired",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsGrandCompanyRequired~System.Boolean"
);
pub const ABI_5fb4bfb5eedc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x54, 0x6e, 0xe7, 0x6b, 0xb8, 0xd8, 0xcb, 0xbd, 0x98, 0x03, 0xaa, 0x81, 0xaa, 0xd8, 0x7d, 0xe9, 0x98, 0x82,
  0xb3, 0x7b, 0xa4, 0xf9, 0x18, 0xf6, 0x51, 0xa5, 0x05, 0x0e, 0x31, 0xd1, 0x23
]);
pub const SPEC_5fb4bfb5eedc: BindingSpec = BindingSpec::new(
  ID_5fb4bfb5eedc,
  BindingKind::Virtual,
  ABI_5fb4bfb5eedc,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_5fb4bfb5eedc {
  const SPEC: BindingSpec = SPEC_5fb4bfb5eedc;
}

pub struct Binding_34b585bb018d;
pub const ID_34b585bb018d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsHighEndDuty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsHighEndDuty~System.Boolean"
);
pub const ABI_34b585bb018d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x0d, 0x30, 0xa0, 0x33, 0xc1, 0xb9, 0x69, 0x74, 0x9c, 0x72, 0xff, 0x52, 0xa4, 0xd2, 0xa9, 0x42, 0x7f, 0x7d,
  0x0e, 0x28, 0xe3, 0x9c, 0x0a, 0x66, 0x7f, 0x78, 0x1e, 0x8c, 0x00, 0xe4, 0xf9
]);
pub const SPEC_34b585bb018d: BindingSpec = BindingSpec::new(
  ID_34b585bb018d,
  BindingKind::Virtual,
  ABI_34b585bb018d,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_34b585bb018d {
  const SPEC: BindingSpec = SPEC_34b585bb018d;
}

pub struct Binding_420fd12496e2;
pub const ID_420fd12496e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsHighestAverageItemLevelApplied",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsHighestAverageItemLevelApplied~System.Boolean"
);
pub const ABI_420fd12496e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0xce, 0xfd, 0xf2, 0xbf, 0x6e, 0xda, 0xf8, 0x11, 0xda, 0x19, 0xa6, 0x91, 0x9b, 0x92, 0xf2, 0xf6, 0x0c, 0xe2,
  0x93, 0x6a, 0xc8, 0x9b, 0x58, 0xa6, 0x36, 0x7b, 0xb4, 0x6a, 0x84, 0x5f, 0xe2
]);
pub const SPEC_420fd12496e2: BindingSpec = BindingSpec::new(
  ID_420fd12496e2,
  BindingKind::Virtual,
  ABI_420fd12496e2,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_420fd12496e2 {
  const SPEC: BindingSpec = SPEC_420fd12496e2;
}

pub struct Binding_800ae1281638;
pub const ID_800ae1281638: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsInDutyFinderAndIsUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsInDutyFinderAndIsUnlocked~System.Boolean"
);
pub const ABI_800ae1281638: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0x4a, 0x47, 0x63, 0x76, 0xab, 0xe0, 0xef, 0xc1, 0xed, 0xb2, 0xd5, 0x27, 0x7a, 0x30, 0x15, 0x1f, 0x24, 0xde,
  0xae, 0xa4, 0x7c, 0x60, 0xd3, 0x46, 0x77, 0x2d, 0xd7, 0x38, 0x7d, 0x67, 0x8e
]);
pub const SPEC_800ae1281638: BindingSpec = BindingSpec::new(
  ID_800ae1281638,
  BindingKind::Virtual,
  ABI_800ae1281638,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_800ae1281638 {
  const SPEC: BindingSpec = SPEC_800ae1281638;
}

pub struct Binding_09cbe859df3b;
pub const ID_09cbe859df3b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsInDutyFinder",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsInDutyFinder~System.Boolean"
);
pub const ABI_09cbe859df3b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xbe, 0x94, 0xdd, 0x42, 0xdb, 0x57, 0x6c, 0xa3, 0x17, 0x98, 0x18, 0x7a, 0xc5, 0x2b, 0x85, 0x2a, 0xb1, 0x99,
  0x36, 0x24, 0x62, 0x14, 0x20, 0xf2, 0x85, 0xa0, 0x55, 0x6c, 0x7a, 0x88, 0xed
]);
pub const SPEC_09cbe859df3b: BindingSpec = BindingSpec::new(
  ID_09cbe859df3b,
  BindingKind::Virtual,
  ABI_09cbe859df3b,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_09cbe859df3b {
  const SPEC: BindingSpec = SPEC_09cbe859df3b;
}

pub struct Binding_bcbd748aa009;
pub const ID_bcbd748aa009: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsLimitedJobAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsLimitedJobAllowed~System.Boolean"
);
pub const ABI_bcbd748aa009: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x93, 0x4c, 0x09, 0xe2, 0xba, 0xfc, 0x06, 0xf3, 0x64, 0x3f, 0x1d, 0x39, 0xcd, 0xd7, 0x8a, 0xca, 0xa0, 0xeb,
  0x10, 0x4a, 0xf4, 0xb2, 0xa0, 0x92, 0xf8, 0x00, 0xe2, 0x6f, 0xac, 0x02, 0x7c
]);
pub const SPEC_bcbd748aa009: BindingSpec = BindingSpec::new(
  ID_bcbd748aa009,
  BindingKind::Virtual,
  ABI_bcbd748aa009,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_bcbd748aa009 {
  const SPEC: BindingSpec = SPEC_bcbd748aa009;
}

pub struct Binding_5eb4105a0912;
pub const ID_5eb4105a0912: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsLimitedTimeBonus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsLimitedTimeBonus~System.Boolean"
);
pub const ABI_5eb4105a0912: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0x9c, 0xf7, 0x01, 0x43, 0x4e, 0xda, 0x25, 0x3d, 0xcf, 0x26, 0x34, 0x33, 0x9e, 0xd0, 0xf1, 0x1f, 0x9d, 0xea,
  0x56, 0xbe, 0x2c, 0xa8, 0xbf, 0xa9, 0x0f, 0xf7, 0x97, 0x0d, 0xe0, 0x12, 0x3d
]);
pub const SPEC_5eb4105a0912: BindingSpec = BindingSpec::new(
  ID_5eb4105a0912,
  BindingKind::Virtual,
  ABI_5eb4105a0912,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_5eb4105a0912 {
  const SPEC: BindingSpec = SPEC_5eb4105a0912;
}

pub struct Binding_8aa05672991e;
pub const ID_8aa05672991e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsMatchingForAlliancesUnavailable",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsMatchingForAlliancesUnavailable~System.Boolean"
);
pub const ABI_8aa05672991e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0x04, 0xca, 0x1a, 0x9f, 0x04, 0x15, 0x13, 0x31, 0xb1, 0xbc, 0x6d, 0xa3, 0x27, 0x5e, 0x32, 0x1d, 0x21, 0x4b,
  0xaa, 0x64, 0x25, 0x50, 0x36, 0xc4, 0xee, 0x64, 0x0d, 0x6d, 0xb3, 0x77, 0x2f
]);
pub const SPEC_8aa05672991e: BindingSpec = BindingSpec::new(
  ID_8aa05672991e,
  BindingKind::Virtual,
  ABI_8aa05672991e,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_8aa05672991e {
  const SPEC: BindingSpec = SPEC_8aa05672991e;
}

pub struct Binding_1ea8ffc57226;
pub const ID_1ea8ffc57226: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsMemberRequiredInEveryParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsMemberRequiredInEveryParty~System.Boolean"
);
pub const ABI_1ea8ffc57226: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x35, 0x99, 0x1f, 0x53, 0x8d, 0x2f, 0xe9, 0xce, 0xfc, 0xef, 0xe6, 0x26, 0xcf, 0x48, 0x19, 0xa3, 0xad, 0x10,
  0xcc, 0x73, 0xdd, 0xc4, 0xa9, 0x00, 0x00, 0xb1, 0x7a, 0xd7, 0x52, 0xb3, 0x87
]);
pub const SPEC_1ea8ffc57226: BindingSpec = BindingSpec::new(
  ID_1ea8ffc57226,
  BindingKind::Virtual,
  ABI_1ea8ffc57226,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_1ea8ffc57226 {
  const SPEC: BindingSpec = SPEC_1ea8ffc57226;
}

pub struct Binding_224a574adf9a;
pub const ID_224a574adf9a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsMinimumILAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsMinimumILAllowed~System.Boolean"
);
pub const ABI_224a574adf9a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xe9, 0x4c, 0x15, 0xb8, 0xdf, 0x9d, 0xbf, 0xe2, 0xb5, 0xdc, 0x4d, 0x2b, 0xea, 0xb9, 0xb3, 0xca, 0x05, 0x0f,
  0xe6, 0x3a, 0x11, 0x41, 0xcf, 0x11, 0xe8, 0x90, 0x17, 0x26, 0x13, 0x50, 0x94
]);
pub const SPEC_224a574adf9a: BindingSpec = BindingSpec::new(
  ID_224a574adf9a,
  BindingKind::Virtual,
  ABI_224a574adf9a,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_224a574adf9a {
  const SPEC: BindingSpec = SPEC_224a574adf9a;
}

pub struct Binding_829f4a4596b4;
pub const ID_829f4a4596b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsOnlyPvPTeamMembers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsOnlyPvPTeamMembers~System.Boolean"
);
pub const ABI_829f4a4596b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0xee, 0xbe, 0xc9, 0x57, 0x6d, 0xd4, 0xce, 0x1a, 0x57, 0x78, 0x29, 0x14, 0xeb, 0xf5, 0x9d, 0xde, 0xdb, 0x72,
  0xc2, 0x62, 0x40, 0x5c, 0x71, 0xf5, 0x11, 0xe0, 0xea, 0xc8, 0x26, 0xfc, 0x90
]);
pub const SPEC_829f4a4596b4: BindingSpec = BindingSpec::new(
  ID_829f4a4596b4,
  BindingKind::Virtual,
  ABI_829f4a4596b4,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_829f4a4596b4 {
  const SPEC: BindingSpec = SPEC_829f4a4596b4;
}

pub struct Binding_8f609fab1c69;
pub const ID_8f609fab1c69: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsPhoenixDownAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsPhoenixDownAllowed~System.Boolean"
);
pub const ABI_8f609fab1c69: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x04, 0xae, 0xb5, 0x42, 0xed, 0x98, 0x85, 0xf2, 0xa1, 0x97, 0x0d, 0x2d, 0x66, 0x6e, 0x94, 0x81, 0x17, 0x7a,
  0x4b, 0x8d, 0x32, 0xdd, 0x58, 0xfe, 0x53, 0x24, 0xe7, 0x7e, 0xa7, 0x4f, 0xb1
]);
pub const SPEC_8f609fab1c69: BindingSpec = BindingSpec::new(
  ID_8f609fab1c69,
  BindingKind::Virtual,
  ABI_8f609fab1c69,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_8f609fab1c69 {
  const SPEC: BindingSpec = SPEC_8f609fab1c69;
}

pub struct Binding_f24a897ca787;
pub const ID_f24a897ca787: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsPvP",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsPvP~System.Boolean"
);
pub const ABI_f24a897ca787: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x7b, 0x59, 0x64, 0x55, 0xe5, 0x33, 0x6c, 0xcf, 0xca, 0xf5, 0xfa, 0xa5, 0xc4, 0x80, 0x38, 0x23, 0xac, 0x5c,
  0x03, 0x2b, 0xb4, 0xdb, 0xdc, 0x57, 0x9b, 0xb6, 0x40, 0x03, 0xc8, 0x53, 0x1e
]);
pub const SPEC_f24a897ca787: BindingSpec = BindingSpec::new(
  ID_f24a897ca787,
  BindingKind::Virtual,
  ABI_f24a897ca787,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_f24a897ca787 {
  const SPEC: BindingSpec = SPEC_f24a897ca787;
}

pub struct Binding_00d07727179e;
pub const ID_00d07727179e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsRegistrationAllowedFromAnyDataCenter",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsRegistrationAllowedFromAnyDataCenter~System.Boolean"
);
pub const ABI_00d07727179e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x5e, 0x69, 0x69, 0x84, 0xc7, 0xd2, 0x0d, 0x51, 0x5f, 0x73, 0xc0, 0x56, 0xbc, 0x1f, 0x1a, 0x3e, 0xda, 0xb6,
  0xbb, 0x8b, 0x09, 0x2b, 0x58, 0x36, 0x34, 0x9f, 0x6d, 0xd5, 0x88, 0x37, 0x2f
]);
pub const SPEC_00d07727179e: BindingSpec = BindingSpec::new(
  ID_00d07727179e,
  BindingKind::Virtual,
  ABI_00d07727179e,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_00d07727179e {
  const SPEC: BindingSpec = SPEC_00d07727179e;
}

pub struct Binding_ef3bedff45ab;
pub const ID_ef3bedff45ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsRegistrationDataCenterLimited",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsRegistrationDataCenterLimited~System.Boolean"
);
pub const ABI_ef3bedff45ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0x63, 0x05, 0x2d, 0xec, 0xdf, 0xb6, 0x6e, 0xf6, 0xcb, 0x8f, 0x68, 0x7f, 0x7b, 0x3c, 0x47, 0x1d, 0xc8, 0x16,
  0x0e, 0xc5, 0x4f, 0x77, 0x93, 0x92, 0x4e, 0xba, 0xe8, 0x56, 0xb4, 0xaa, 0x34
]);
pub const SPEC_ef3bedff45ab: BindingSpec = BindingSpec::new(
  ID_ef3bedff45ab,
  BindingKind::Virtual,
  ABI_ef3bedff45ab,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_ef3bedff45ab {
  const SPEC: BindingSpec = SPEC_ef3bedff45ab;
}

pub struct Binding_c505209598e3;
pub const ID_c505209598e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsRegistrationHomeWorldLimited",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsRegistrationHomeWorldLimited~System.Boolean"
);
pub const ABI_c505209598e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x2b, 0x98, 0xb4, 0xf6, 0x91, 0x9e, 0xd6, 0x56, 0x03, 0x9e, 0x71, 0x0f, 0x12, 0x21, 0x8d, 0x69, 0x0a, 0x2e,
  0x0b, 0xb6, 0x51, 0x3d, 0x22, 0x13, 0x52, 0x40, 0xc2, 0xb1, 0x22, 0x54, 0x2e
]);
pub const SPEC_c505209598e3: BindingSpec = BindingSpec::new(
  ID_c505209598e3,
  BindingKind::Virtual,
  ABI_c505209598e3,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_c505209598e3 {
  const SPEC: BindingSpec = SPEC_c505209598e3;
}

pub struct Binding_31b5941fa1e8;
pub const ID_31b5941fa1e8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsReplacementAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsReplacementAllowed~System.Boolean"
);
pub const ABI_31b5941fa1e8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0xf5, 0x70, 0xc6, 0x7d, 0x11, 0x0f, 0xee, 0x60, 0x60, 0x5e, 0xf2, 0x26, 0x59, 0xa6, 0x1a, 0xe5, 0x46, 0xde,
  0xe0, 0xc4, 0x44, 0xd6, 0x4c, 0x4a, 0xe9, 0x24, 0xfe, 0x48, 0xcc, 0xf8, 0xa4
]);
pub const SPEC_31b5941fa1e8: BindingSpec = BindingSpec::new(
  ID_31b5941fa1e8,
  BindingKind::Virtual,
  ABI_31b5941fa1e8,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_31b5941fa1e8 {
  const SPEC: BindingSpec = SPEC_31b5941fa1e8;
}

pub struct Binding_71726671d850;
pub const ID_71726671d850: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsRoleIndependent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsRoleIndependent~System.Boolean"
);
pub const ABI_71726671d850: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x94, 0x3f, 0x0f, 0x2c, 0xcc, 0x48, 0xc1, 0xb8, 0x72, 0x08, 0xe2, 0x62, 0x2c, 0x21, 0x16, 0x3e, 0xb3, 0x1f,
  0xfa, 0x72, 0x9a, 0xe6, 0x22, 0xac, 0x00, 0xec, 0x79, 0xf7, 0xca, 0xe1, 0x56
]);
pub const SPEC_71726671d850: BindingSpec = BindingSpec::new(
  ID_71726671d850,
  BindingKind::Virtual,
  ABI_71726671d850,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_71726671d850 {
  const SPEC: BindingSpec = SPEC_71726671d850;
}

pub struct Binding_927014e847e6;
pub const ID_927014e847e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsSeparatedDpsRoles",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsSeparatedDpsRoles~System.Boolean"
);
pub const ABI_927014e847e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x9f, 0x4b, 0x62, 0x31, 0xc6, 0x02, 0xcf, 0x9d, 0x8f, 0x0a, 0x2d, 0xcb, 0x2a, 0xbe, 0x34, 0x32, 0x07, 0x63,
  0x23, 0xec, 0xeb, 0xa4, 0xa0, 0x88, 0x78, 0x44, 0x74, 0x0f, 0x63, 0x98, 0x25
]);
pub const SPEC_927014e847e6: BindingSpec = BindingSpec::new(
  ID_927014e847e6,
  BindingKind::Virtual,
  ABI_927014e847e6,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_927014e847e6 {
  const SPEC: BindingSpec = SPEC_927014e847e6;
}

pub struct Binding_7bb0af2915a8;
pub const ID_7bb0af2915a8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsSeparatedHealerRoles",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsSeparatedHealerRoles~System.Boolean"
);
pub const ABI_7bb0af2915a8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x7a, 0x44, 0x6e, 0x3a, 0xb5, 0xbc, 0x02, 0xdc, 0x72, 0xc6, 0xfe, 0xd8, 0x6a, 0x83, 0xd4, 0xbc, 0x83, 0x54,
  0x96, 0x5c, 0x36, 0x71, 0x9e, 0xbc, 0x6f, 0xd5, 0xa9, 0xc4, 0x01, 0x72, 0xed
]);
pub const SPEC_7bb0af2915a8: BindingSpec = BindingSpec::new(
  ID_7bb0af2915a8,
  BindingKind::Virtual,
  ABI_7bb0af2915a8,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_7bb0af2915a8 {
  const SPEC: BindingSpec = SPEC_7bb0af2915a8;
}

pub struct Binding_0efe29143405;
pub const ID_0efe29143405: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsUnlocked~System.Boolean"
);
pub const ABI_0efe29143405: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x76, 0xb1, 0x8d, 0x60, 0x01, 0x82, 0x4d, 0x08, 0x0a, 0x0b, 0xee, 0x10, 0x0f, 0x4f, 0x8e, 0x62, 0x76, 0x4c,
  0xb8, 0x35, 0x87, 0xa7, 0xef, 0x21, 0x70, 0xff, 0x26, 0x86, 0x11, 0xe8, 0x28
]);
pub const SPEC_0efe29143405: BindingSpec = BindingSpec::new(
  ID_0efe29143405,
  BindingKind::Virtual,
  ABI_0efe29143405,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_0efe29143405 {
  const SPEC: BindingSpec = SPEC_0efe29143405;
}

pub struct Binding_967cfaf4f411;
pub const ID_967cfaf4f411: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsUnrestrictedPartyAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsUnrestrictedPartyAllowed~System.Boolean"
);
pub const ABI_967cfaf4f411: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x82, 0xb4, 0xa5, 0x43, 0xf6, 0xb9, 0x33, 0x02, 0x84, 0xee, 0xda, 0x99, 0xc7, 0x26, 0xb8, 0xf1, 0x1a, 0x1f,
  0x35, 0xe7, 0xd9, 0xc7, 0xa2, 0x2a, 0x52, 0xa5, 0xb4, 0x5b, 0x87, 0xee, 0xa7
]);
pub const SPEC_967cfaf4f411: BindingSpec = BindingSpec::new(
  ID_967cfaf4f411,
  BindingKind::Virtual,
  ABI_967cfaf4f411,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_967cfaf4f411 {
  const SPEC: BindingSpec = SPEC_967cfaf4f411;
}

pub struct Binding_cbed4280e177;
pub const ID_cbed4280e177: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "Unknown63",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.Unknown63~System.Boolean"
);
pub const ABI_cbed4280e177: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xb2, 0x1b, 0x8a, 0x96, 0x5b, 0xfb, 0xd5, 0xad, 0x5d, 0xe3, 0x7c, 0x4a, 0xed, 0x35, 0x13, 0x88, 0x23, 0xe3,
  0xab, 0xfb, 0xb3, 0xf0, 0xd6, 0xd5, 0x8b, 0x7a, 0x38, 0xaa, 0x39, 0x68, 0xd2
]);
pub const SPEC_cbed4280e177: BindingSpec = BindingSpec::new(
  ID_cbed4280e177,
  BindingKind::Virtual,
  ABI_cbed4280e177,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_cbed4280e177 {
  const SPEC: BindingSpec = SPEC_cbed4280e177;
}

pub struct Binding_c87fb6a79247;
pub const ID_c87fb6a79247: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinder",
  "GetQueueInfo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinder.GetQueueInfo~FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo*"
);
pub const ABI_c87fb6a79247: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0xf3, 0x9d, 0x7d, 0x50, 0xa6, 0xee, 0x83, 0x7a, 0x4d, 0x6e, 0x5e, 0x2f, 0xeb, 0x7b, 0xc0, 0x22, 0x1a, 0x86,
  0x7b, 0xd7, 0xe7, 0x40, 0x89, 0xe1, 0xf2, 0xac, 0x89, 0xb3, 0x81, 0x15, 0x80
]);
pub const SPEC_c87fb6a79247: BindingSpec = BindingSpec::new(
  ID_c87fb6a79247,
  BindingKind::Direct,
  ABI_c87fb6a79247,
  super::layouts_005::Layout_71a2d2741df5
);
impl Binding for Binding_c87fb6a79247 {
  const SPEC: BindingSpec = SPEC_c87fb6a79247;
}

pub struct Binding_e5894238ef1b;
pub const ID_e5894238ef1b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinder",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinder.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinder*"
);
pub const ABI_e5894238ef1b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0xe2, 0x8c, 0xac, 0x12, 0x0b, 0x85, 0xaa, 0x7d, 0x93, 0xa5, 0x8d, 0x81, 0xf8, 0x5f, 0xee, 0xec, 0x82, 0xf3,
  0x8a, 0x3f, 0xc5, 0xa5, 0xc9, 0xb3, 0xf1, 0x57, 0xd4, 0xd7, 0x4f, 0x09, 0xc8
]);
pub const SPEC_e5894238ef1b: BindingSpec = BindingSpec::new(
  ID_e5894238ef1b,
  BindingKind::Static,
  ABI_e5894238ef1b,
  super::layouts_005::Layout_71a2d2741df5
);
impl Binding for Binding_e5894238ef1b {
  const SPEC: BindingSpec = SPEC_e5894238ef1b;
}

pub struct Binding_853d4e6912c9;
pub const ID_853d4e6912c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "CancelQueue",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.CancelQueue"
);
pub const ABI_853d4e6912c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0xa5, 0xc9, 0x06, 0x22, 0x87, 0x59, 0xe6, 0xb4, 0x2f, 0x2d, 0xcf, 0x1c, 0x46, 0x69, 0x3c, 0x84, 0x31, 0xca,
  0x83, 0x3e, 0x59, 0xf2, 0x9a, 0xb9, 0xac, 0xe2, 0xdb, 0x6d, 0x57, 0x89, 0x94
]);
pub const SPEC_853d4e6912c9: BindingSpec = BindingSpec::new(
  ID_853d4e6912c9,
  BindingKind::Direct,
  ABI_853d4e6912c9,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_853d4e6912c9 {
  const SPEC: BindingSpec = SPEC_853d4e6912c9;
}

pub struct Binding_9de534f9200f;
pub const ID_9de534f9200f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "OnQueueWithdrawn",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.OnQueueWithdrawn(System.UInt32,System.UInt64)"
);
pub const ABI_9de534f9200f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x25, 0xbc, 0xc2, 0xef, 0x06, 0xe0, 0xd7, 0xaa, 0x8a, 0xe4, 0x68, 0x91, 0xcf, 0x42, 0x64, 0x84, 0x14, 0x29,
  0xfa, 0xbe, 0x60, 0x7a, 0x8f, 0x75, 0xc2, 0x7b, 0x3b, 0xaa, 0x73, 0x23, 0xe4
]);
pub const SPEC_9de534f9200f: BindingSpec = BindingSpec::new(
  ID_9de534f9200f,
  BindingKind::Direct,
  ABI_9de534f9200f,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_9de534f9200f {
  const SPEC: BindingSpec = SPEC_9de534f9200f;
}

pub struct Binding_3a25a010cd34;
pub const ID_3a25a010cd34: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "QueueDuties",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.QueueDuties(System.UInt32*,System.Int32,System.Byte)"
);
pub const ABI_3a25a010cd34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x9c, 0xeb, 0x80, 0x33, 0x19, 0x49, 0x3c, 0xc5, 0x9c, 0xad, 0x50, 0x22, 0x8c, 0x7a, 0x19, 0xa3, 0xda, 0xfd,
  0xa5, 0x3c, 0x5c, 0xd3, 0x63, 0x9b, 0x0c, 0x76, 0xaa, 0x05, 0x6b, 0x4a, 0xc8
]);
pub const SPEC_3a25a010cd34: BindingSpec = BindingSpec::new(
  ID_3a25a010cd34,
  BindingKind::Direct,
  ABI_3a25a010cd34,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_3a25a010cd34 {
  const SPEC: BindingSpec = SPEC_3a25a010cd34;
}

pub struct Binding_d594857e68fc;
pub const ID_d594857e68fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "QueueRoulette",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.QueueRoulette(System.Byte,System.Byte)"
);
pub const ABI_d594857e68fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0x28, 0x1b, 0x7d, 0x51, 0x50, 0x20, 0xe4, 0x20, 0x36, 0x17, 0x9d, 0xae, 0xb0, 0x9e, 0xc1, 0x13, 0x04, 0xcb,
  0xa6, 0x0e, 0x01, 0x0f, 0x03, 0x32, 0x98, 0x08, 0xc8, 0xda, 0xbf, 0xb5, 0x06
]);
pub const SPEC_d594857e68fc: BindingSpec = BindingSpec::new(
  ID_d594857e68fc,
  BindingKind::Direct,
  ABI_d594857e68fc,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_d594857e68fc {
  const SPEC: BindingSpec = SPEC_d594857e68fc;
}

pub struct Binding_2099cef86f5f;
pub const ID_2099cef86f5f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "SetQueuedContentFinderConditions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.SetQueuedContentFinderConditions(System.UInt32,System.Int32*)"
);
pub const ABI_2099cef86f5f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x36, 0x91, 0x30, 0x3a, 0xe1, 0xdd, 0x8d, 0x4a, 0xe2, 0xcb, 0x30, 0x68, 0x7c, 0x7a, 0x26, 0x4a, 0x78, 0x83,
  0x32, 0x90, 0x77, 0xb7, 0x81, 0x38, 0x68, 0x12, 0x69, 0x5d, 0x37, 0xbc, 0x75
]);
pub const SPEC_2099cef86f5f: BindingSpec = BindingSpec::new(
  ID_2099cef86f5f,
  BindingKind::Direct,
  ABI_2099cef86f5f,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_2099cef86f5f {
  const SPEC: BindingSpec = SPEC_2099cef86f5f;
}

pub struct Binding_32412eb281ec;
pub const ID_32412eb281ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "SetQueuedJobAndRoulette",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.SetQueuedJobAndRoulette(System.UInt32,System.Byte,System.Byte,System.Byte)"
);
pub const ABI_32412eb281ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0xcb, 0xbf, 0x91, 0x8e, 0x67, 0x7a, 0x31, 0xe4, 0xe0, 0xb2, 0xd8, 0xbe, 0xf1, 0x55, 0xc8, 0x0b, 0xe3, 0xbd,
  0xdb, 0x32, 0xb4, 0x8a, 0x19, 0x02, 0x8b, 0xbb, 0xe5, 0x88, 0xb5, 0xc5, 0xad
]);
pub const SPEC_32412eb281ec: BindingSpec = BindingSpec::new(
  ID_32412eb281ec,
  BindingKind::Direct,
  ABI_32412eb281ec,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_32412eb281ec {
  const SPEC: BindingSpec = SPEC_32412eb281ec;
}

pub struct Binding_ff79f8a4c4c1;
pub const ID_ff79f8a4c4c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsFinderQueueInfo",
  "SetQueuedLanguages",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsFinderQueueInfo.SetQueuedLanguages(System.Byte)"
);
pub const ABI_ff79f8a4c4c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0xa5, 0xc9, 0xe7, 0xc3, 0xe9, 0xcf, 0xef, 0x92, 0xa4, 0x7b, 0x6c, 0x34, 0x19, 0xf2, 0xb5, 0xb7, 0x1b, 0x0b,
  0x7f, 0xfb, 0xdf, 0xad, 0x2b, 0x40, 0x2a, 0x5d, 0xd1, 0x84, 0x1a, 0x6a, 0xcf
]);
pub const SPEC_ff79f8a4c4c1: BindingSpec = BindingSpec::new(
  ID_ff79f8a4c4c1,
  BindingKind::Direct,
  ABI_ff79f8a4c4c1,
  super::layouts_005::Layout_757db32dfa28
);
impl Binding for Binding_ff79f8a4c4c1 {
  const SPEC: BindingSpec = SPEC_ff79f8a4c4c1;
}

pub struct Binding_9b9f0c919f3b;
pub const ID_9b9f0c919f3b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentsNote",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsNote.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.ContentsNote*"
);
pub const ABI_9b9f0c919f3b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x54, 0xda, 0x25, 0x17, 0x33, 0x23, 0x3d, 0xa3, 0x0d, 0x09, 0x64, 0x6e, 0x10, 0x9a, 0xff, 0x32, 0x1b, 0xcb,
  0x13, 0x25, 0x4e, 0x08, 0x94, 0x78, 0x70, 0x6e, 0x3d, 0x8f, 0x1e, 0x1e, 0x09
]);
pub const SPEC_9b9f0c919f3b: BindingSpec = BindingSpec::new(
  ID_9b9f0c919f3b,
  BindingKind::Static,
  ABI_9b9f0c919f3b,
  super::layouts_005::Layout_8bc8466df925
);
impl Binding for Binding_9b9f0c919f3b {
  const SPEC: BindingSpec = SPEC_9b9f0c919f3b;
}

pub struct Binding_d399b1d59242;
pub const ID_d399b1d59242: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Hotbar",
  "CancelCast",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Hotbar.CancelCast"
);
pub const ABI_d399b1d59242: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0xbc, 0x2d, 0xc7, 0x04, 0x1d, 0x60, 0xe0, 0xc1, 0xbc, 0xe5, 0x1b, 0x3e, 0xd7, 0x29, 0x92, 0x1b, 0x1c, 0x54,
  0x9e, 0xd0, 0x25, 0xc7, 0xb3, 0xc6, 0x4a, 0x3c, 0x63, 0x64, 0x69, 0xee, 0x10
]);
pub const SPEC_d399b1d59242: BindingSpec = BindingSpec::new(
  ID_d399b1d59242,
  BindingKind::Direct,
  ABI_d399b1d59242,
  super::layouts_005::Layout_670bb862166a
);
impl Binding for Binding_d399b1d59242 {
  const SPEC: BindingSpec = SPEC_d399b1d59242;
}

pub struct Binding_2a1f1083b92c;
pub const ID_2a1f1083b92c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Hotbar",
  "ResetPvEHotbarsForClassAtLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Hotbar.ResetPvEHotbarsForClassAtLevel(System.UInt32,System.UInt32)"
);
pub const ABI_2a1f1083b92c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0xd9, 0xc1, 0x45, 0xb1, 0x25, 0x0f, 0xd6, 0x89, 0xea, 0x02, 0x88, 0xb0, 0x53, 0xb6, 0xc4, 0xe6, 0x9f, 0x49,
  0x16, 0xe1, 0xfb, 0xc7, 0xe0, 0x47, 0x2e, 0xf1, 0xab, 0xf9, 0x8d, 0xb6, 0x48
]);
pub const SPEC_2a1f1083b92c: BindingSpec = BindingSpec::new(
  ID_2a1f1083b92c,
  BindingKind::Direct,
  ABI_2a1f1083b92c,
  super::layouts_005::Layout_670bb862166a
);
impl Binding for Binding_2a1f1083b92c {
  const SPEC: BindingSpec = SPEC_2a1f1083b92c;
}

pub struct Binding_c8b4d8028937;
pub const ID_c8b4d8028937: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Hotbar",
  "ResetPvPHotbarsForClassInner",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Hotbar.ResetPvPHotbarsForClassInner(System.UInt32)"
);
pub const ABI_c8b4d8028937: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x19, 0x2b, 0xdb, 0x0c, 0x93, 0x7d, 0x00, 0xe7, 0x97, 0xee, 0xce, 0x47, 0x11, 0x15, 0x18, 0x94, 0x5f, 0x2c,
  0x8a, 0xe9, 0x24, 0x49, 0x4d, 0x11, 0x90, 0xae, 0xa8, 0xf0, 0xfa, 0xc1, 0x57
]);
pub const SPEC_c8b4d8028937: BindingSpec = BindingSpec::new(
  ID_c8b4d8028937,
  BindingKind::Direct,
  ABI_c8b4d8028937,
  super::layouts_005::Layout_670bb862166a
);
impl Binding for Binding_c8b4d8028937 {
  const SPEC: BindingSpec = SPEC_c8b4d8028937;
}

pub struct Binding_871568ae1990;
pub const ID_871568ae1990: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentUI",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI.Ctor~FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI*"
);
pub const ABI_871568ae1990: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x51, 0xd2, 0x17, 0x0e, 0x75, 0xb7, 0xdd, 0x56, 0x15, 0x4b, 0x49, 0x46, 0x7a, 0x71, 0x08, 0x42, 0x86, 0x33,
  0x97, 0x8c, 0x19, 0x0d, 0x24, 0xb0, 0x32, 0x81, 0x6b, 0x61, 0x19, 0xf8, 0x3c
]);
pub const SPEC_871568ae1990: BindingSpec = BindingSpec::new(
  ID_871568ae1990,
  BindingKind::Direct,
  ABI_871568ae1990,
  super::layouts_005::Layout_c609823dcf5f
);
impl Binding for Binding_871568ae1990 {
  const SPEC: BindingSpec = SPEC_871568ae1990;
}

pub struct Binding_0a78edcade2a;
pub const ID_0a78edcade2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentUI",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI*"
);
pub const ABI_0a78edcade2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x71, 0xeb, 0xa1, 0xbd, 0x0c, 0xfe, 0xca, 0xa5, 0xad, 0x1a, 0x26, 0xf7, 0x28, 0x5a, 0x49, 0xc2, 0x6d, 0x84,
  0x49, 0x8b, 0x8f, 0x2c, 0x4d, 0x8f, 0x9d, 0xbe, 0x45, 0x8e, 0x77, 0xde, 0xed
]);
pub const SPEC_0a78edcade2a: BindingSpec = BindingSpec::new(
  ID_0a78edcade2a,
  BindingKind::Virtual,
  ABI_0a78edcade2a,
  super::layouts_005::Layout_c609823dcf5f
);
impl Binding for Binding_0a78edcade2a {
  const SPEC: BindingSpec = SPEC_0a78edcade2a;
}

pub struct Binding_33e5316587de;
pub const ID_33e5316587de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentUI",
  "GetContentInterface",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI.GetContentInterface~FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface*"
);
pub const ABI_33e5316587de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x80, 0x4b, 0x55, 0x3d, 0x7f, 0xe4, 0xd1, 0x1b, 0xf6, 0xfa, 0x34, 0x78, 0xba, 0xbf, 0x2d, 0x29, 0xcd, 0x53,
  0x8a, 0x2b, 0x62, 0x3c, 0xbb, 0x84, 0x14, 0x4d, 0x74, 0xe8, 0x1f, 0x61, 0x9d
]);
pub const SPEC_33e5316587de: BindingSpec = BindingSpec::new(
  ID_33e5316587de,
  BindingKind::Direct,
  ABI_33e5316587de,
  super::layouts_005::Layout_c609823dcf5f
);
impl Binding for Binding_33e5316587de {
  const SPEC: BindingSpec = SPEC_33e5316587de;
}

pub struct Binding_e1a1f8302696;
pub const ID_e1a1f8302696: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentUI",
  "LoadByContentFinderConditionId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI.LoadByContentFinderConditionId(System.UInt32)~System.Boolean"
);
pub const ABI_e1a1f8302696: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0x6d, 0xf6, 0x37, 0x06, 0x09, 0x64, 0xc5, 0x1f, 0x42, 0xa3, 0x9c, 0x27, 0x9e, 0x94, 0x3e, 0x23, 0x83, 0x2a,
  0xa6, 0x3c, 0x4b, 0x3d, 0xd5, 0x91, 0x04, 0x9a, 0x41, 0xd5, 0x03, 0xbf, 0xe5
]);
pub const SPEC_e1a1f8302696: BindingSpec = BindingSpec::new(
  ID_e1a1f8302696,
  BindingKind::Direct,
  ABI_e1a1f8302696,
  super::layouts_005::Layout_c609823dcf5f
);
impl Binding for Binding_e1a1f8302696 {
  const SPEC: BindingSpec = SPEC_e1a1f8302696;
}

pub struct Binding_99f67476dbce;
pub const ID_99f67476dbce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentUI",
  "LoadByContentLookupInfo",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ContentUI.LoadByContentLookupInfo(FFXIVClientStructs.FFXIV.Client.UI.Agent.ContentsId*)~System.Boolean"
);
pub const ABI_99f67476dbce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0x7e, 0x14, 0x27, 0x3a, 0x51, 0x47, 0x02, 0xdf, 0xe4, 0x25, 0xcf, 0x3b, 0xd0, 0x1a, 0xbc, 0x07, 0x25, 0xed,
  0x3c, 0x59, 0xcb, 0x0b, 0xde, 0xe3, 0x0b, 0x27, 0xef, 0x43, 0x78, 0x63, 0x10
]);
pub const SPEC_99f67476dbce: BindingSpec = BindingSpec::new(
  ID_99f67476dbce,
  BindingKind::Direct,
  ABI_99f67476dbce,
  super::layouts_005::Layout_c609823dcf5f
);
impl Binding for Binding_99f67476dbce {
  const SPEC: BindingSpec = SPEC_99f67476dbce;
}

pub struct Binding_84f77175ee27;
pub const ID_84f77175ee27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "InstanceContent",
  "GetPenaltyRemainingInMinutes",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.GetPenaltyRemainingInMinutes(System.Byte)~System.UInt32"
);
pub const ABI_84f77175ee27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0x22, 0x27, 0x06, 0x7f, 0x7c, 0xec, 0x15, 0x76, 0x29, 0x49, 0xf6, 0x0e, 0xf4, 0xec, 0x24, 0x42, 0x2b, 0x19,
  0xea, 0x25, 0xe2, 0xc5, 0xd8, 0x00, 0x43, 0x1f, 0xb1, 0x8a, 0x3c, 0x74, 0x64
]);
pub const SPEC_84f77175ee27: BindingSpec = BindingSpec::new(
  ID_84f77175ee27,
  BindingKind::Direct,
  ABI_84f77175ee27,
  super::layouts_005::Layout_1e90245c68f6
);
impl Binding for Binding_84f77175ee27 {
  const SPEC: BindingSpec = SPEC_84f77175ee27;
}

pub struct Binding_044eb1d0f681;
pub const ID_044eb1d0f681: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "InstanceContent",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent*"
);
pub const ABI_044eb1d0f681: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0xe7, 0xe4, 0x01, 0xbb, 0x1a, 0x34, 0x0c, 0x25, 0xfe, 0x37, 0x89, 0x9a, 0x91, 0xb5, 0x2d, 0x61, 0x39, 0x53,
  0xad, 0xc1, 0xf7, 0x16, 0x95, 0xf7, 0x8e, 0x33, 0x36, 0x65, 0x74, 0x9c, 0x3f
]);
pub const SPEC_044eb1d0f681: BindingSpec = BindingSpec::new(
  ID_044eb1d0f681,
  BindingKind::Static,
  ABI_044eb1d0f681,
  super::layouts_005::Layout_1e90245c68f6
);
impl Binding for Binding_044eb1d0f681 {
  const SPEC: BindingSpec = SPEC_044eb1d0f681;
}

pub struct Binding_579491ac681d;
pub const ID_579491ac681d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "InstanceContent",
  "IsRouletteIncomplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.IsRouletteIncomplete(System.Byte)~System.Boolean"
);
pub const ABI_579491ac681d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x69, 0x8e, 0x64, 0x97, 0xf9, 0x59, 0x06, 0x5e, 0x13, 0xfa, 0xed, 0xdf, 0xda, 0x46, 0x9e, 0x30, 0x6c, 0x0b,
  0xd9, 0x28, 0xee, 0x46, 0x33, 0xab, 0x70, 0x8d, 0xaf, 0x90, 0xe1, 0x50, 0xdc
]);
pub const SPEC_579491ac681d: BindingSpec = BindingSpec::new(
  ID_579491ac681d,
  BindingKind::Direct,
  ABI_579491ac681d,
  super::layouts_005::Layout_1e90245c68f6
);
impl Binding for Binding_579491ac681d {
  const SPEC: BindingSpec = SPEC_579491ac681d;
}

pub struct Binding_e6644003fec5;
pub const ID_e6644003fec5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "InstanceContent",
  "ProcessSpectatorListPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.InstanceContent.ProcessSpectatorListPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.SpectatorListPacket*)"
);
pub const ABI_e6644003fec5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xef, 0x99, 0x96, 0x56, 0xcb, 0x2e, 0xf7, 0x65, 0x27, 0xbd, 0x2d, 0x16, 0xb6, 0x85, 0xe8, 0xbf, 0xc4, 0x7a,
  0x43, 0x70, 0x11, 0x26, 0x9d, 0x6f, 0x49, 0xa6, 0x53, 0xa3, 0xb1, 0x09, 0x84
]);
pub const SPEC_e6644003fec5: BindingSpec = BindingSpec::new(
  ID_e6644003fec5,
  BindingKind::Direct,
  ABI_e6644003fec5,
  super::layouts_005::Layout_1e90245c68f6
);
impl Binding for Binding_e6644003fec5 {
  const SPEC: BindingSpec = SPEC_e6644003fec5;
}

pub struct Binding_c9fff6f665a2;
pub const ID_c9fff6f665a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Journal",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Journal.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.Journal*"
);
pub const ABI_c9fff6f665a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x55, 0x8c, 0x60, 0x67, 0xc3, 0x1b, 0x68, 0xdb, 0x39, 0xa0, 0x43, 0xfd, 0x43, 0xac, 0xcb, 0x1b, 0x70, 0x2f,
  0xcf, 0xc2, 0x66, 0xa4, 0xf5, 0x93, 0x6b, 0x7d, 0xcd, 0x2d, 0x76, 0x00, 0x04
]);
pub const SPEC_c9fff6f665a2: BindingSpec = BindingSpec::new(
  ID_c9fff6f665a2,
  BindingKind::Static,
  ABI_c9fff6f665a2,
  super::layouts_005::Layout_91b2c3f51677
);
impl Binding for Binding_c9fff6f665a2 {
  const SPEC: BindingSpec = SPEC_c9fff6f665a2;
}

pub struct Binding_ea007788861a;
pub const ID_ea007788861a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Journal",
  "IsQuestAccepted",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Journal.IsQuestAccepted(System.UInt16)~System.Boolean"
);
pub const ABI_ea007788861a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x25, 0x44, 0x97, 0x6b, 0xee, 0xf9, 0x82, 0x00, 0x0b, 0xf5, 0xc9, 0xd2, 0xcd, 0xa2, 0x3c, 0x0c, 0xa4, 0x09,
  0x8a, 0xb6, 0x7c, 0xcc, 0xbd, 0x61, 0x51, 0x37, 0xf5, 0x4a, 0x71, 0x42, 0x94
]);
pub const SPEC_ea007788861a: BindingSpec = BindingSpec::new(
  ID_ea007788861a,
  BindingKind::Direct,
  ABI_ea007788861a,
  super::layouts_005::Layout_91b2c3f51677
);
impl Binding for Binding_ea007788861a {
  const SPEC: BindingSpec = SPEC_ea007788861a;
}

pub struct Binding_41195842b489;
pub const ID_41195842b489: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "LimitBreakController",
  "GetActionId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.LimitBreakController.GetActionId(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.Byte)~System.UInt32"
);
pub const ABI_41195842b489: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x93, 0x8f, 0x6f, 0xca, 0x86, 0x6b, 0xe1, 0x81, 0xe8, 0x3e, 0x96, 0xf3, 0xa6, 0xb9, 0x31, 0x6f, 0x1e, 0xc8,
  0x7f, 0x15, 0x2f, 0x4e, 0xc9, 0x70, 0xb7, 0x1b, 0xda, 0x5b, 0xf8, 0x8f, 0x6d
]);
pub const SPEC_41195842b489: BindingSpec = BindingSpec::new(
  ID_41195842b489,
  BindingKind::Direct,
  ABI_41195842b489,
  super::layouts_005::Layout_5784733f5519
);
impl Binding for Binding_41195842b489 {
  const SPEC: BindingSpec = SPEC_41195842b489;
}

pub struct Binding_5271154f3bc3;
pub const ID_5271154f3bc3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "LimitBreakController",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.LimitBreakController.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.LimitBreakController*"
);
pub const ABI_5271154f3bc3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xd1, 0xa6, 0x36, 0x56, 0xda, 0xf8, 0x41, 0xf3, 0xf4, 0x2e, 0x30, 0x5e, 0x31, 0x97, 0xcd, 0x78, 0x45, 0xc8,
  0xc9, 0xcc, 0x10, 0x62, 0xde, 0x53, 0xb4, 0xaf, 0xe5, 0xe0, 0xaf, 0xb9, 0xd8
]);
pub const SPEC_5271154f3bc3: BindingSpec = BindingSpec::new(
  ID_5271154f3bc3,
  BindingKind::Static,
  ABI_5271154f3bc3,
  super::layouts_005::Layout_5784733f5519
);
impl Binding for Binding_5271154f3bc3 {
  const SPEC: BindingSpec = SPEC_5271154f3bc3;
}
