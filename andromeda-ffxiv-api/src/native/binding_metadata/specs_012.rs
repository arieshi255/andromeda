#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_c17b6685d624;
pub const ID_c17b6685d624: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CompanionInfo",
  "IsBuddyEquipUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CompanionInfo.IsBuddyEquipUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_c17b6685d624: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0x69, 0x11, 0xe8, 0x67, 0x39, 0x6b, 0x2d, 0x71, 0xb1, 0xf9, 0x40, 0x76, 0xab, 0x90, 0x38, 0xba, 0x52, 0x3d,
  0xe5, 0x35, 0x79, 0xfb, 0x87, 0xee, 0x14, 0xee, 0x9d, 0xa5, 0x8d, 0x8f, 0x97
]);
pub const SPEC_c17b6685d624: BindingSpec = BindingSpec::new(
  ID_c17b6685d624,
  BindingKind::Direct,
  ABI_c17b6685d624,
  super::layouts_005::Layout_7b293212c579
);
impl Binding for Binding_c17b6685d624 {
  const SPEC: BindingSpec = SPEC_c17b6685d624;
}

pub struct Binding_71c72657776b;
pub const ID_71c72657776b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface*"
);
pub const ABI_71c72657776b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x09, 0x41, 0x50, 0x9b, 0x41, 0x1a, 0x8e, 0x6e, 0x6c, 0x8c, 0x42, 0xc7, 0xc4, 0xcc, 0x8e, 0xb1, 0x76, 0xb7,
  0x88, 0x77, 0x6d, 0x5a, 0xbd, 0x50, 0x7e, 0x68, 0x7b, 0x40, 0x18, 0xe5, 0xb7
]);
pub const SPEC_71c72657776b: BindingSpec = BindingSpec::new(
  ID_71c72657776b,
  BindingKind::Virtual,
  ABI_71c72657776b,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_71c72657776b {
  const SPEC: BindingSpec = SPEC_71c72657776b;
}

pub struct Binding_531c2bf0d967;
pub const ID_531c2bf0d967: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetAlliancePartyCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetAlliancePartyCount~System.Byte"
);
pub const ABI_531c2bf0d967: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x81, 0x1e, 0x26, 0xe1, 0x4c, 0x95, 0x25, 0xe9, 0x04, 0xeb, 0x23, 0x54, 0xfa, 0xf9, 0x78, 0x0b, 0xa6, 0x89,
  0xa3, 0x72, 0x7f, 0x32, 0x9d, 0x8f, 0x40, 0x2b, 0x32, 0x30, 0x38, 0xb7, 0x62
]);
pub const SPEC_531c2bf0d967: BindingSpec = BindingSpec::new(
  ID_531c2bf0d967,
  BindingKind::Virtual,
  ABI_531c2bf0d967,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_531c2bf0d967 {
  const SPEC: BindingSpec = SPEC_531c2bf0d967;
}

pub struct Binding_54b22a67475a;
pub const ID_54b22a67475a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetAllianceRegistrationMinPlayers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetAllianceRegistrationMinPlayers~System.UInt32"
);
pub const ABI_54b22a67475a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0x09, 0x28, 0xb1, 0x7a, 0x08, 0x1b, 0x77, 0x88, 0x82, 0xf1, 0x98, 0x01, 0xe7, 0x94, 0xf6, 0xbd, 0x9b, 0xe2,
  0x79, 0xd0, 0x57, 0x90, 0x37, 0x16, 0xa0, 0x53, 0xda, 0xaa, 0x1e, 0x2a, 0x6c
]);
pub const SPEC_54b22a67475a: BindingSpec = BindingSpec::new(
  ID_54b22a67475a,
  BindingKind::Virtual,
  ABI_54b22a67475a,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_54b22a67475a {
  const SPEC: BindingSpec = SPEC_54b22a67475a;
}

pub struct Binding_a68ec89fe840;
pub const ID_a68ec89fe840: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetClassJobCategory",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetClassJobCategory~System.UInt32"
);
pub const ABI_a68ec89fe840: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0x52, 0x47, 0xb8, 0x7b, 0x2d, 0x1e, 0x34, 0x32, 0x01, 0xdb, 0xf4, 0x69, 0x54, 0xfb, 0xa5, 0xc1, 0x5b, 0x5c,
  0x0b, 0xc9, 0xd5, 0xab, 0x35, 0x25, 0xfa, 0x1d, 0x3a, 0x88, 0xef, 0x0c, 0x8c
]);
pub const SPEC_a68ec89fe840: BindingSpec = BindingSpec::new(
  ID_a68ec89fe840,
  BindingKind::Virtual,
  ABI_a68ec89fe840,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_a68ec89fe840 {
  const SPEC: BindingSpec = SPEC_a68ec89fe840;
}

pub struct Binding_123491600a89;
pub const ID_123491600a89: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetContentCloseCycle",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetContentCloseCycle~System.UInt32"
);
pub const ABI_123491600a89: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x53, 0xde, 0x42, 0x66, 0xbc, 0x03, 0x1d, 0x01, 0xfd, 0x2e, 0x8c, 0xeb, 0x6e, 0xaf, 0xbf, 0x3f, 0xbd, 0x00,
  0x03, 0x57, 0xe2, 0xde, 0xad, 0xa0, 0x3e, 0x08, 0xd9, 0x62, 0xf9, 0x9e, 0xb1
]);
pub const SPEC_123491600a89: BindingSpec = BindingSpec::new(
  ID_123491600a89,
  BindingKind::Virtual,
  ABI_123491600a89,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_123491600a89 {
  const SPEC: BindingSpec = SPEC_123491600a89;
}

pub struct Binding_6479ccc82459;
pub const ID_6479ccc82459: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetContentTypeIcon",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetContentTypeIcon~System.UInt32"
);
pub const ABI_6479ccc82459: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xed, 0x47, 0x39, 0x16, 0x5f, 0x97, 0xef, 0x02, 0x29, 0x84, 0xec, 0x40, 0xec, 0x75, 0xa3, 0x5f, 0xbf, 0xe6, 0xd9,
  0x9e, 0x95, 0x68, 0xd0, 0x35, 0x7a, 0x6d, 0x4f, 0xeb, 0x0d, 0xd2, 0x86, 0x6e
]);
pub const SPEC_6479ccc82459: BindingSpec = BindingSpec::new(
  ID_6479ccc82459,
  BindingKind::Virtual,
  ABI_6479ccc82459,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_6479ccc82459 {
  const SPEC: BindingSpec = SPEC_6479ccc82459;
}

pub struct Binding_8367282a27e1;
pub const ID_8367282a27e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetContentType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetContentType~System.UInt32"
);
pub const ABI_8367282a27e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0xf7, 0xd9, 0xf0, 0x5f, 0xee, 0x81, 0xe7, 0xfa, 0x72, 0xc8, 0x11, 0x11, 0x6f, 0x2b, 0x44, 0xd5, 0xc5, 0xf8,
  0x94, 0x5b, 0x07, 0x79, 0x0f, 0x32, 0x17, 0x29, 0xee, 0x82, 0xf8, 0x35, 0x88
]);
pub const SPEC_8367282a27e1: BindingSpec = BindingSpec::new(
  ID_8367282a27e1,
  BindingKind::Virtual,
  ABI_8367282a27e1,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_8367282a27e1 {
  const SPEC: BindingSpec = SPEC_8367282a27e1;
}

pub struct Binding_3dacb8e9a228;
pub const ID_3dacb8e9a228: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetContentUICategory",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetContentUICategory~System.Byte"
);
pub const ABI_3dacb8e9a228: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0xa5, 0xa7, 0x0b, 0x7a, 0xfa, 0x99, 0x74, 0xcb, 0xc6, 0xcd, 0x92, 0x8a, 0x83, 0x12, 0x28, 0x86, 0x40, 0x67,
  0xf6, 0xc3, 0x95, 0x98, 0x81, 0x57, 0x30, 0x6a, 0x2b, 0x9f, 0x13, 0x90, 0xdd
]);
pub const SPEC_3dacb8e9a228: BindingSpec = BindingSpec::new(
  ID_3dacb8e9a228,
  BindingKind::Virtual,
  ABI_3dacb8e9a228,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_3dacb8e9a228 {
  const SPEC: BindingSpec = SPEC_3dacb8e9a228;
}

pub struct Binding_3a8fe96f2c1c;
pub const ID_3a8fe96f2c1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetCrystallineConflictGameplayFeatureAddonId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetCrystallineConflictGameplayFeatureAddonId(System.Int32)~System.UInt32"
);
pub const ABI_3a8fe96f2c1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x27, 0x1d, 0x86, 0x68, 0x4c, 0xe2, 0x4c, 0x71, 0xeb, 0x9b, 0xa7, 0xe2, 0xf1, 0x43, 0x43, 0xdf, 0x5e, 0x97,
  0x50, 0x8b, 0x56, 0xf8, 0x89, 0xdf, 0x92, 0xbd, 0xb4, 0x1b, 0xc7, 0x47, 0xbd
]);
pub const SPEC_3a8fe96f2c1c: BindingSpec = BindingSpec::new(
  ID_3a8fe96f2c1c,
  BindingKind::Virtual,
  ABI_3a8fe96f2c1c,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_3a8fe96f2c1c {
  const SPEC: BindingSpec = SPEC_3a8fe96f2c1c;
}

pub struct Binding_115b60cafeed;
pub const ID_115b60cafeed: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetCrystallineConflictGameplayFeatureCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetCrystallineConflictGameplayFeatureCount~System.UInt32"
);
pub const ABI_115b60cafeed: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0xbf, 0xbf, 0xb9, 0xff, 0xb8, 0x88, 0x05, 0xae, 0x3f, 0x0b, 0xa9, 0x4e, 0x4d, 0x34, 0xd4, 0x6e, 0xc4, 0xad,
  0x19, 0xa1, 0xa4, 0xb4, 0xab, 0x01, 0x53, 0x8e, 0x01, 0x35, 0x33, 0x3c, 0xbe
]);
pub const SPEC_115b60cafeed: BindingSpec = BindingSpec::new(
  ID_115b60cafeed,
  BindingKind::Virtual,
  ABI_115b60cafeed,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_115b60cafeed {
  const SPEC: BindingSpec = SPEC_115b60cafeed;
}

pub struct Binding_979b02ca3db8;
pub const ID_979b02ca3db8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetEchoSetting",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetEchoSetting~System.Byte"
);
pub const ABI_979b02ca3db8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0xf2, 0x7e, 0x70, 0xee, 0xc2, 0x03, 0x49, 0x8e, 0x4d, 0x24, 0x2d, 0xca, 0x6d, 0xa7, 0xcb, 0x51, 0x26, 0x56,
  0x66, 0x14, 0xf4, 0x76, 0xfc, 0x05, 0x3a, 0x70, 0x56, 0xcf, 0x69, 0xf9, 0xd6
]);
pub const SPEC_979b02ca3db8: BindingSpec = BindingSpec::new(
  ID_979b02ca3db8,
  BindingKind::Virtual,
  ABI_979b02ca3db8,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_979b02ca3db8 {
  const SPEC: BindingSpec = SPEC_979b02ca3db8;
}

pub struct Binding_11bfb70015a6;
pub const ID_11bfb70015a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetGoldSaucerRegisterConditionAddonId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetGoldSaucerRegisterConditionAddonId(System.Int32)~System.UInt32"
);
pub const ABI_11bfb70015a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xdd, 0x19, 0x30, 0xa9, 0xad, 0x8c, 0xa2, 0x6d, 0x0e, 0x7a, 0x11, 0x2e, 0x65, 0xca, 0x82, 0x46, 0x3b, 0xe3,
  0x62, 0x60, 0x0d, 0x01, 0x6c, 0xa7, 0x6a, 0x3c, 0x3f, 0xf7, 0xf2, 0xa6, 0x9e
]);
pub const SPEC_11bfb70015a6: BindingSpec = BindingSpec::new(
  ID_11bfb70015a6,
  BindingKind::Virtual,
  ABI_11bfb70015a6,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_11bfb70015a6 {
  const SPEC: BindingSpec = SPEC_11bfb70015a6;
}

pub struct Binding_a7de7f28c0ee;
pub const ID_a7de7f28c0ee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetGoldSaucerRegisterConditionCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetGoldSaucerRegisterConditionCount~System.UInt32"
);
pub const ABI_a7de7f28c0ee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf6, 0xae, 0x93, 0xeb, 0x10, 0xff, 0x52, 0x0d, 0x24, 0x4f, 0x94, 0x7d, 0xad, 0x2d, 0x91, 0xa7, 0x2e, 0xdd, 0x41,
  0x2e, 0x21, 0x04, 0x2f, 0xfb, 0x64, 0x4f, 0x09, 0xea, 0xc5, 0x37, 0x38, 0x34
]);
pub const SPEC_a7de7f28c0ee: BindingSpec = BindingSpec::new(
  ID_a7de7f28c0ee,
  BindingKind::Virtual,
  ABI_a7de7f28c0ee,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_a7de7f28c0ee {
  const SPEC: BindingSpec = SPEC_a7de7f28c0ee;
}

pub struct Binding_01961a54a0dc;
pub const ID_01961a54a0dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetHealersPerParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetHealersPerParty~System.Byte"
);
pub const ABI_01961a54a0dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xc8, 0xc9, 0x45, 0x51, 0x68, 0x71, 0x15, 0xd5, 0x73, 0xcb, 0x79, 0x10, 0x87, 0xef, 0x88, 0xf1, 0xe3, 0xbd,
  0xb8, 0x7f, 0xd3, 0xdd, 0xcd, 0x1e, 0x92, 0x50, 0xe9, 0x0a, 0x12, 0x91, 0x5a
]);
pub const SPEC_01961a54a0dc: BindingSpec = BindingSpec::new(
  ID_01961a54a0dc,
  BindingKind::Virtual,
  ABI_01961a54a0dc,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_01961a54a0dc {
  const SPEC: BindingSpec = SPEC_01961a54a0dc;
}

pub struct Binding_79b02ca6241f;
pub const ID_79b02ca6241f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetIcon",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetIcon~System.UInt32"
);
pub const ABI_79b02ca6241f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x2d, 0xdd, 0xb1, 0x48, 0x81, 0xea, 0x3c, 0x4f, 0xae, 0x28, 0x43, 0x78, 0x68, 0xf9, 0x2e, 0x4a, 0x80, 0xf9,
  0xed, 0xc9, 0x99, 0xe5, 0x1d, 0xb9, 0x62, 0x9c, 0x58, 0x8c, 0xf1, 0x6e, 0x7e
]);
pub const SPEC_79b02ca6241f: BindingSpec = BindingSpec::new(
  ID_79b02ca6241f,
  BindingKind::Virtual,
  ABI_79b02ca6241f,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_79b02ca6241f {
  const SPEC: BindingSpec = SPEC_79b02ca6241f;
}

pub struct Binding_d2f41c4bc66a;
pub const ID_d2f41c4bc66a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetImage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetImage~System.UInt32"
);
pub const ABI_d2f41c4bc66a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0xb3, 0x3e, 0xf9, 0xdb, 0x39, 0x8a, 0x85, 0xec, 0xe1, 0x12, 0x8d, 0x2f, 0x7e, 0xee, 0x46, 0xb4, 0x85, 0x1b,
  0xce, 0x21, 0x1c, 0xce, 0xee, 0x47, 0x7d, 0xf1, 0x0a, 0x25, 0x05, 0xcf, 0xc2
]);
pub const SPEC_d2f41c4bc66a: BindingSpec = BindingSpec::new(
  ID_d2f41c4bc66a,
  BindingKind::Virtual,
  ABI_d2f41c4bc66a,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_d2f41c4bc66a {
  const SPEC: BindingSpec = SPEC_d2f41c4bc66a;
}

pub struct Binding_a70fd5828c92;
pub const ID_a70fd5828c92: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetItemLevelRequired",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetItemLevelRequired~System.UInt16"
);
pub const ABI_a70fd5828c92: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe5, 0x5f, 0x74, 0xb8, 0x21, 0xe4, 0x74, 0x04, 0x62, 0x3c, 0x0a, 0x51, 0x2f, 0x15, 0x01, 0x13, 0xca, 0x22, 0x31,
  0xdb, 0x57, 0xac, 0xea, 0x4a, 0xdb, 0x6a, 0x58, 0x85, 0x58, 0xba, 0x74, 0x58
]);
pub const SPEC_a70fd5828c92: BindingSpec = BindingSpec::new(
  ID_a70fd5828c92,
  BindingKind::Virtual,
  ABI_a70fd5828c92,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_a70fd5828c92 {
  const SPEC: BindingSpec = SPEC_a70fd5828c92;
}

pub struct Binding_149c14360e98;
pub const ID_149c14360e98: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetItemLevelSync",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetItemLevelSync~System.UInt16"
);
pub const ABI_149c14360e98: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0xe9, 0x6b, 0x1f, 0xe4, 0x99, 0x01, 0xfb, 0xbe, 0x02, 0xcd, 0x8a, 0x6a, 0x8a, 0xf2, 0x85, 0x47, 0x5a, 0x6d,
  0x31, 0x91, 0x64, 0x42, 0x1b, 0x2a, 0xb3, 0xe2, 0xd0, 0xed, 0x55, 0x8d, 0xf0
]);
pub const SPEC_149c14360e98: BindingSpec = BindingSpec::new(
  ID_149c14360e98,
  BindingKind::Virtual,
  ABI_149c14360e98,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_149c14360e98 {
  const SPEC: BindingSpec = SPEC_149c14360e98;
}

pub struct Binding_dae70a4c3709;
pub const ID_dae70a4c3709: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetJournalGenre",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetJournalGenre~System.UInt32"
);
pub const ABI_dae70a4c3709: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0xb7, 0x0b, 0xe6, 0xfa, 0xb1, 0x27, 0xdf, 0x09, 0xb8, 0xf9, 0xa2, 0x74, 0x2e, 0x99, 0x67, 0xa2, 0x7f, 0x92,
  0x43, 0x26, 0xd8, 0xe2, 0x37, 0xaa, 0xbb, 0x75, 0x46, 0xb6, 0x50, 0x90, 0xa5
]);
pub const SPEC_dae70a4c3709: BindingSpec = BindingSpec::new(
  ID_dae70a4c3709,
  BindingKind::Virtual,
  ABI_dae70a4c3709,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_dae70a4c3709 {
  const SPEC: BindingSpec = SPEC_dae70a4c3709;
}

pub struct Binding_ad7935ec44bb;
pub const ID_ad7935ec44bb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetLootModeType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetLootModeType~System.Int32"
);
pub const ABI_ad7935ec44bb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0x1d, 0x3c, 0x21, 0x02, 0x79, 0x49, 0xaf, 0x04, 0xd9, 0xa3, 0x0d, 0xf5, 0x1e, 0x4c, 0xf3, 0x7c, 0x34, 0x9b,
  0xc2, 0xb6, 0x43, 0x44, 0x91, 0x84, 0x78, 0x18, 0x3b, 0x35, 0xb2, 0x11, 0xc5
]);
pub const SPEC_ad7935ec44bb: BindingSpec = BindingSpec::new(
  ID_ad7935ec44bb,
  BindingKind::Virtual,
  ABI_ad7935ec44bb,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_ad7935ec44bb {
  const SPEC: BindingSpec = SPEC_ad7935ec44bb;
}

pub struct Binding_898e5daa299d;
pub const ID_898e5daa299d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetMeleesPerParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetMeleesPerParty~System.Byte"
);
pub const ABI_898e5daa299d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0xcd, 0xd2, 0x1d, 0x9d, 0x2d, 0xa4, 0x08, 0x76, 0x3e, 0x1b, 0xc1, 0x13, 0x71, 0x7b, 0xe5, 0xfe, 0xf1, 0x59,
  0xcc, 0xa9, 0xa5, 0x44, 0xaf, 0xab, 0xd9, 0x96, 0xe2, 0x3f, 0xb8, 0xbf, 0xba
]);
pub const SPEC_898e5daa299d: BindingSpec = BindingSpec::new(
  ID_898e5daa299d,
  BindingKind::Virtual,
  ABI_898e5daa299d,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_898e5daa299d {
  const SPEC: BindingSpec = SPEC_898e5daa299d;
}

pub struct Binding_c35baaeb7973;
pub const ID_c35baaeb7973: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetNumParties",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetNumParties~System.Byte"
);
pub const ABI_c35baaeb7973: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x19, 0x57, 0x10, 0xf7, 0x39, 0x49, 0xc2, 0xad, 0x00, 0xb1, 0x2d, 0x20, 0x51, 0x97, 0xe8, 0x95, 0x04, 0x7d,
  0xfc, 0x3a, 0x9a, 0x55, 0xfe, 0x61, 0x6e, 0xd8, 0xff, 0x61, 0x0c, 0xca, 0xc0
]);
pub const SPEC_c35baaeb7973: BindingSpec = BindingSpec::new(
  ID_c35baaeb7973,
  BindingKind::Virtual,
  ABI_c35baaeb7973,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_c35baaeb7973 {
  const SPEC: BindingSpec = SPEC_c35baaeb7973;
}

pub struct Binding_1b67fa57ace4;
pub const ID_1b67fa57ace4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetPartyCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetPartyCount~System.Byte"
);
pub const ABI_1b67fa57ace4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xe1, 0xf3, 0x59, 0xb7, 0x81, 0x2e, 0xca, 0x90, 0xb5, 0x76, 0x31, 0x61, 0x43, 0x29, 0x83, 0xdf, 0x24, 0xd0,
  0xcb, 0x54, 0x25, 0x47, 0x38, 0x6f, 0x73, 0xf4, 0x4e, 0x8c, 0xfb, 0x75, 0xfa
]);
pub const SPEC_1b67fa57ace4: BindingSpec = BindingSpec::new(
  ID_1b67fa57ace4,
  BindingKind::Virtual,
  ABI_1b67fa57ace4,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_1b67fa57ace4 {
  const SPEC: BindingSpec = SPEC_1b67fa57ace4;
}

pub struct Binding_1ec4169a0c61;
pub const ID_1ec4169a0c61: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetPenaltyTimestampArrayIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetPenaltyTimestampArrayIndex~System.Byte"
);
pub const ABI_1ec4169a0c61: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xa7, 0xfb, 0xdd, 0x1f, 0xb3, 0x6a, 0x1c, 0xa5, 0x77, 0x40, 0x0a, 0x41, 0xfa, 0xad, 0x1e, 0x3f, 0x7d, 0x38,
  0xd6, 0xc7, 0x29, 0x27, 0x06, 0x5a, 0x72, 0xef, 0x02, 0x88, 0xba, 0x36, 0xae
]);
pub const SPEC_1ec4169a0c61: BindingSpec = BindingSpec::new(
  ID_1ec4169a0c61,
  BindingKind::Virtual,
  ABI_1ec4169a0c61,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_1ec4169a0c61 {
  const SPEC: BindingSpec = SPEC_1ec4169a0c61;
}

pub struct Binding_a9f9b358c65a;
pub const ID_a9f9b358c65a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetQueueMaxPlayers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetQueueMaxPlayers~System.Byte"
);
pub const ABI_a9f9b358c65a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x4a, 0x6b, 0x3b, 0x91, 0x5f, 0x6f, 0x00, 0x98, 0xf3, 0x45, 0x29, 0xf2, 0x30, 0xdf, 0x7b, 0xe4, 0x5d, 0x9f,
  0x77, 0x14, 0x9e, 0xa0, 0xa2, 0xa4, 0x5d, 0xa4, 0x73, 0x72, 0xd2, 0xda, 0xb6
]);
pub const SPEC_a9f9b358c65a: BindingSpec = BindingSpec::new(
  ID_a9f9b358c65a,
  BindingKind::Virtual,
  ABI_a9f9b358c65a,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_a9f9b358c65a {
  const SPEC: BindingSpec = SPEC_a9f9b358c65a;
}

pub struct Binding_b994fb3cd126;
pub const ID_b994fb3cd126: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetQueueMinPlayers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetQueueMinPlayers~System.Byte"
);
pub const ABI_b994fb3cd126: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x14, 0x3a, 0x43, 0xcd, 0x50, 0xd0, 0x83, 0xc4, 0xf6, 0xe4, 0x36, 0x0b, 0xf6, 0x0b, 0x8b, 0xfd, 0x14, 0xd1,
  0xa4, 0xc0, 0x17, 0xe6, 0xf4, 0xbb, 0x48, 0x19, 0xb0, 0x94, 0x37, 0xe2, 0x91
]);
pub const SPEC_b994fb3cd126: BindingSpec = BindingSpec::new(
  ID_b994fb3cd126,
  BindingKind::Virtual,
  ABI_b994fb3cd126,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_b994fb3cd126 {
  const SPEC: BindingSpec = SPEC_b994fb3cd126;
}

pub struct Binding_a51eb999ca25;
pub const ID_a51eb999ca25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetRangedPerParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetRangedPerParty~System.Byte"
);
pub const ABI_a51eb999ca25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x43, 0xe6, 0x09, 0x9b, 0x14, 0xea, 0x6e, 0x32, 0x1f, 0x44, 0xd3, 0x07, 0x6c, 0x74, 0x31, 0x98, 0x15, 0x26,
  0xaf, 0x66, 0x1c, 0x5c, 0x57, 0x05, 0xc8, 0x59, 0x63, 0x23, 0x44, 0x26, 0x20
]);
pub const SPEC_a51eb999ca25: BindingSpec = BindingSpec::new(
  ID_a51eb999ca25,
  BindingKind::Virtual,
  ABI_a51eb999ca25,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_a51eb999ca25 {
  const SPEC: BindingSpec = SPEC_a51eb999ca25;
}

pub struct Binding_90d2d3299e03;
pub const ID_90d2d3299e03: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetRequiredExVersion",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetRequiredExVersion~System.Byte"
);
pub const ABI_90d2d3299e03: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0xfb, 0x02, 0x17, 0xcc, 0xbc, 0x24, 0x36, 0x0e, 0x15, 0x97, 0xb5, 0x85, 0xcc, 0x14, 0x09, 0xfc, 0xc2, 0xab,
  0x1e, 0x1f, 0x30, 0xa5, 0x2d, 0x49, 0x6a, 0x26, 0xba, 0x16, 0x1c, 0x55, 0x49
]);
pub const SPEC_90d2d3299e03: BindingSpec = BindingSpec::new(
  ID_90d2d3299e03,
  BindingKind::Virtual,
  ABI_90d2d3299e03,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_90d2d3299e03 {
  const SPEC: BindingSpec = SPEC_90d2d3299e03;
}

pub struct Binding_03fa45df6a90;
pub const ID_03fa45df6a90: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetRequiredLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetRequiredLevel~System.UInt16"
);
pub const ABI_03fa45df6a90: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xa2, 0x99, 0x9a, 0x19, 0x49, 0x57, 0xda, 0xd1, 0x7f, 0x7e, 0x3a, 0xd5, 0x0b, 0x8f, 0x30, 0x8f, 0x95, 0xc8,
  0x83, 0x62, 0x13, 0xc4, 0xc0, 0xdd, 0x23, 0x28, 0x23, 0x9c, 0x96, 0x65, 0x9e
]);
pub const SPEC_03fa45df6a90: BindingSpec = BindingSpec::new(
  ID_03fa45df6a90,
  BindingKind::Virtual,
  ABI_03fa45df6a90,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_03fa45df6a90 {
  const SPEC: BindingSpec = SPEC_03fa45df6a90;
}

pub struct Binding_3c1daf146da5;
pub const ID_3c1daf146da5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetRewardResetType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetRewardResetType~System.Byte"
);
pub const ABI_3c1daf146da5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x17, 0x96, 0x7c, 0x49, 0x47, 0xc3, 0x99, 0x37, 0x8f, 0x87, 0x02, 0x2b, 0xe7, 0x8e, 0xb7, 0xd6, 0xc3, 0x2f,
  0x35, 0x2a, 0x84, 0x04, 0xe6, 0x11, 0xa0, 0x37, 0x5c, 0x50, 0x64, 0x38, 0x93
]);
pub const SPEC_3c1daf146da5: BindingSpec = BindingSpec::new(
  ID_3c1daf146da5,
  BindingKind::Virtual,
  ABI_3c1daf146da5,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_3c1daf146da5 {
  const SPEC: BindingSpec = SPEC_3c1daf146da5;
}

pub struct Binding_d453b13d8c5c;
pub const ID_d453b13d8c5c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetSortKey",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetSortKey~System.UInt16"
);
pub const ABI_d453b13d8c5c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x19, 0x17, 0xbb, 0xd3, 0xdf, 0x92, 0x56, 0x87, 0x20, 0x07, 0x92, 0x26, 0x99, 0xd1, 0x16, 0x07, 0xe2, 0x58,
  0x98, 0x31, 0x85, 0xad, 0x5e, 0x02, 0x92, 0xc6, 0x85, 0x89, 0x3c, 0x2f, 0xf4
]);
pub const SPEC_d453b13d8c5c: BindingSpec = BindingSpec::new(
  ID_d453b13d8c5c,
  BindingKind::Virtual,
  ABI_d453b13d8c5c,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_d453b13d8c5c {
  const SPEC: BindingSpec = SPEC_d453b13d8c5c;
}

pub struct Binding_c266d8cd6026;
pub const ID_c266d8cd6026: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetSyncedLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetSyncedLevel~System.UInt16"
);
pub const ABI_c266d8cd6026: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0xaf, 0xfe, 0x90, 0x41, 0x6c, 0xf8, 0x6f, 0x55, 0x41, 0x4c, 0xdc, 0x66, 0xcc, 0x42, 0x5b, 0x25, 0x1e, 0x79,
  0xe2, 0x48, 0xa2, 0x7f, 0x8c, 0x5e, 0x9e, 0x23, 0xaa, 0xe1, 0xeb, 0x96, 0x44
]);
pub const SPEC_c266d8cd6026: BindingSpec = BindingSpec::new(
  ID_c266d8cd6026,
  BindingKind::Virtual,
  ABI_c266d8cd6026,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_c266d8cd6026 {
  const SPEC: BindingSpec = SPEC_c266d8cd6026;
}

pub struct Binding_d4ea6d7e1993;
pub const ID_d4ea6d7e1993: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetTanksPerParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetTanksPerParty~System.Byte"
);
pub const ABI_d4ea6d7e1993: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xab, 0xdc, 0x34, 0xd5, 0x8d, 0xe2, 0xbb, 0x61, 0x97, 0x23, 0x6f, 0xb7, 0x4d, 0xe7, 0x54, 0x33, 0xe8, 0x99,
  0xf6, 0x83, 0x10, 0x29, 0x4c, 0x75, 0x7a, 0xe7, 0x1b, 0x3e, 0x5e, 0x90, 0x25
]);
pub const SPEC_d4ea6d7e1993: BindingSpec = BindingSpec::new(
  ID_d4ea6d7e1993,
  BindingKind::Virtual,
  ABI_d4ea6d7e1993,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_d4ea6d7e1993 {
  const SPEC: BindingSpec = SPEC_d4ea6d7e1993;
}

pub struct Binding_cef8e8b63034;
pub const ID_cef8e8b63034: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetTerritoryType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetTerritoryType~System.UInt16"
);
pub const ABI_cef8e8b63034: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x56, 0xe9, 0x01, 0x4f, 0xe1, 0xe5, 0x8e, 0x67, 0x53, 0x66, 0xbe, 0xb7, 0x61, 0x1c, 0xfd, 0x49, 0xac, 0x3a,
  0x3c, 0xc7, 0x24, 0x32, 0x9c, 0x26, 0x60, 0x6c, 0x67, 0xa1, 0x40, 0x16, 0x30
]);
pub const SPEC_cef8e8b63034: BindingSpec = BindingSpec::new(
  ID_cef8e8b63034,
  BindingKind::Virtual,
  ABI_cef8e8b63034,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_cef8e8b63034 {
  const SPEC: BindingSpec = SPEC_cef8e8b63034;
}

pub struct Binding_75391a096b14;
pub const ID_75391a096b14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetTimeLimitMax",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetTimeLimitMax~System.UInt16"
);
pub const ABI_75391a096b14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x70, 0x08, 0xa2, 0x41, 0xcd, 0x4f, 0x3e, 0xa5, 0x7b, 0x8b, 0x4c, 0x20, 0xa3, 0xb0, 0x81, 0x6f, 0x3b, 0x8d,
  0x9e, 0x01, 0x9c, 0xff, 0x11, 0xe3, 0xc4, 0x5d, 0xae, 0xfa, 0x74, 0x9a, 0x51
]);
pub const SPEC_75391a096b14: BindingSpec = BindingSpec::new(
  ID_75391a096b14,
  BindingKind::Virtual,
  ABI_75391a096b14,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_75391a096b14 {
  const SPEC: BindingSpec = SPEC_75391a096b14;
}

pub struct Binding_b051f2235549;
pub const ID_b051f2235549: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetTimeLimit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetTimeLimit~System.UInt16"
);
pub const ABI_b051f2235549: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xe9, 0xcd, 0x80, 0xd1, 0x1b, 0x0b, 0xe2, 0x24, 0xf6, 0x5b, 0x71, 0xec, 0xd3, 0xe2, 0xa0, 0xf7, 0x08, 0x2d,
  0x6a, 0x2b, 0x5b, 0x57, 0x92, 0xa4, 0x9e, 0x35, 0xdc, 0x7a, 0x98, 0x2c, 0x25
]);
pub const SPEC_b051f2235549: BindingSpec = BindingSpec::new(
  ID_b051f2235549,
  BindingKind::Virtual,
  ABI_b051f2235549,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_b051f2235549 {
  const SPEC: BindingSpec = SPEC_b051f2235549;
}

pub struct Binding_59edc1909fba;
pub const ID_59edc1909fba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetTotalDpsPerParty",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetTotalDpsPerParty~System.Byte"
);
pub const ABI_59edc1909fba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x93, 0x3f, 0x44, 0x05, 0x33, 0xf0, 0xeb, 0x80, 0x26, 0x8e, 0xed, 0x8d, 0x6c, 0x1d, 0x10, 0xe7, 0x6b, 0x5c,
  0xcc, 0xba, 0xb1, 0x93, 0xe9, 0x88, 0x66, 0x58, 0xba, 0xd8, 0xad, 0x4b, 0x98
]);
pub const SPEC_59edc1909fba: BindingSpec = BindingSpec::new(
  ID_59edc1909fba,
  BindingKind::Virtual,
  ABI_59edc1909fba,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_59edc1909fba {
  const SPEC: BindingSpec = SPEC_59edc1909fba;
}

pub struct Binding_991c9860998f;
pub const ID_991c9860998f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetUnlockCriteria",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetUnlockCriteria~System.UInt32"
);
pub const ABI_991c9860998f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xa9, 0xb7, 0x13, 0x0d, 0x7b, 0x3b, 0xa3, 0x99, 0x39, 0xe8, 0xb8, 0x57, 0xf7, 0x74, 0x3b, 0x65, 0x0e, 0x06,
  0x0a, 0x2f, 0x65, 0xb4, 0xd7, 0xa3, 0xb5, 0xbf, 0x01, 0x7e, 0x60, 0x46, 0xe8
]);
pub const SPEC_991c9860998f: BindingSpec = BindingSpec::new(
  ID_991c9860998f,
  BindingKind::Virtual,
  ABI_991c9860998f,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_991c9860998f {
  const SPEC: BindingSpec = SPEC_991c9860998f;
}

pub struct Binding_444616a313fe;
pub const ID_444616a313fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "GetUnlockType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.GetUnlockType~System.Byte"
);
pub const ABI_444616a313fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0xca, 0x09, 0xc8, 0x7f, 0x2b, 0xd3, 0x37, 0xae, 0x51, 0x1f, 0x98, 0x8b, 0x1f, 0x1f, 0x8f, 0xd9, 0x30, 0x1f,
  0x38, 0xc5, 0xa4, 0x22, 0xba, 0xcf, 0xe6, 0xbc, 0xcc, 0x3e, 0x11, 0x3c, 0xc3
]);
pub const SPEC_444616a313fe: BindingSpec = BindingSpec::new(
  ID_444616a313fe,
  BindingKind::Virtual,
  ABI_444616a313fe,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_444616a313fe {
  const SPEC: BindingSpec = SPEC_444616a313fe;
}

pub struct Binding_c32b6e3dd81a;
pub const ID_c32b6e3dd81a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "HasOnePlayerPerJobDetails",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.HasOnePlayerPerJobDetails~System.Boolean"
);
pub const ABI_c32b6e3dd81a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x18, 0x4a, 0x57, 0xc6, 0x4d, 0xe2, 0xba, 0x7c, 0xfd, 0x05, 0x9b, 0xdc, 0x17, 0xbf, 0xd9, 0x07, 0xf9, 0xf1,
  0x08, 0x14, 0xfc, 0x6d, 0x64, 0xfb, 0xee, 0x91, 0x60, 0xff, 0xd6, 0x56, 0x20
]);
pub const SPEC_c32b6e3dd81a: BindingSpec = BindingSpec::new(
  ID_c32b6e3dd81a,
  BindingKind::Virtual,
  ABI_c32b6e3dd81a,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_c32b6e3dd81a {
  const SPEC: BindingSpec = SPEC_c32b6e3dd81a;
}

pub struct Binding_6ba61435c955;
pub const ID_6ba61435c955: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsAdditionalLootRulesAvailable",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsAdditionalLootRulesAvailable~System.Boolean"
);
pub const ABI_6ba61435c955: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x9b, 0x4e, 0x18, 0x79, 0xb6, 0x7d, 0x4c, 0x43, 0x22, 0x77, 0x8a, 0x63, 0x7b, 0xa0, 0xba, 0x05, 0xd1, 0x38,
  0x73, 0x87, 0xc8, 0x87, 0x10, 0xc0, 0x90, 0x39, 0xbf, 0xaf, 0x96, 0x8b, 0x02
]);
pub const SPEC_6ba61435c955: BindingSpec = BindingSpec::new(
  ID_6ba61435c955,
  BindingKind::Virtual,
  ABI_6ba61435c955,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_6ba61435c955 {
  const SPEC: BindingSpec = SPEC_6ba61435c955;
}

pub struct Binding_e201292e82e5;
pub const ID_e201292e82e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsAllianceRegistrationAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsAllianceRegistrationAllowed~System.Boolean"
);
pub const ABI_e201292e82e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x1c, 0xd9, 0x24, 0xf2, 0xdf, 0x7e, 0x05, 0xa6, 0x82, 0xd1, 0x09, 0x73, 0xc7, 0x0d, 0xca, 0x1c, 0xfa, 0x23,
  0xe3, 0xf6, 0xc5, 0x6a, 0x10, 0x41, 0x25, 0x9c, 0x3b, 0x49, 0x90, 0x1f, 0x87
]);
pub const SPEC_e201292e82e5: BindingSpec = BindingSpec::new(
  ID_e201292e82e5,
  BindingKind::Virtual,
  ABI_e201292e82e5,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_e201292e82e5 {
  const SPEC: BindingSpec = SPEC_e201292e82e5;
}

pub struct Binding_2a04b43e47b1;
pub const ID_2a04b43e47b1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsBattleMentorWithCurrentCertificationOnly",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsBattleMentorWithCurrentCertificationOnly~System.Boolean"
);
pub const ABI_2a04b43e47b1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0xd1, 0xc8, 0x9e, 0x21, 0x4b, 0x57, 0xb3, 0x6e, 0x22, 0x2b, 0x91, 0x22, 0x49, 0xb7, 0xc7, 0x94, 0x78, 0xb7,
  0x4f, 0x92, 0xa1, 0x17, 0x9d, 0x13, 0x28, 0x50, 0x4e, 0x57, 0x96, 0xe1, 0x13
]);
pub const SPEC_2a04b43e47b1: BindingSpec = BindingSpec::new(
  ID_2a04b43e47b1,
  BindingKind::Virtual,
  ABI_2a04b43e47b1,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_2a04b43e47b1 {
  const SPEC: BindingSpec = SPEC_2a04b43e47b1;
}

pub struct Binding_e7fd1a75ef78;
pub const ID_e7fd1a75ef78: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsCompleted",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsCompleted~System.Boolean"
);
pub const ABI_e7fd1a75ef78: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x0c, 0xde, 0xbb, 0xb0, 0x57, 0x8a, 0x24, 0xdd, 0xab, 0xb3, 0x4f, 0xb2, 0x7b, 0xff, 0xbc, 0x2a, 0xc4, 0x4b,
  0x8b, 0xa7, 0x97, 0x03, 0x4b, 0xee, 0xfe, 0xa5, 0x74, 0x76, 0x30, 0x5a, 0x3f
]);
pub const SPEC_e7fd1a75ef78: BindingSpec = BindingSpec::new(
  ID_e7fd1a75ef78,
  BindingKind::Virtual,
  ABI_e7fd1a75ef78,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_e7fd1a75ef78 {
  const SPEC: BindingSpec = SPEC_e7fd1a75ef78;
}

pub struct Binding_6c7d20930d37;
pub const ID_6c7d20930d37: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsConsumableItemAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsConsumableItemAllowed~System.Boolean"
);
pub const ABI_6c7d20930d37: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0xc5, 0x95, 0xa7, 0x02, 0x34, 0xd3, 0x5e, 0xca, 0x27, 0x74, 0x5c, 0x5b, 0x3a, 0x77, 0xa2, 0x61, 0xf3, 0xae,
  0xc7, 0xba, 0x60, 0x0d, 0xa1, 0xff, 0x80, 0x98, 0xa7, 0xef, 0xf2, 0x6f, 0x96
]);
pub const SPEC_6c7d20930d37: BindingSpec = BindingSpec::new(
  ID_6c7d20930d37,
  BindingKind::Virtual,
  ABI_6c7d20930d37,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_6c7d20930d37 {
  const SPEC: BindingSpec = SPEC_6c7d20930d37;
}

pub struct Binding_3eb2214f2feb;
pub const ID_3eb2214f2feb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsCrystallineConflict",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsCrystallineConflict~System.Boolean"
);
pub const ABI_3eb2214f2feb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xdd, 0xa5, 0xfb, 0xab, 0x56, 0xf8, 0x9e, 0x66, 0x0d, 0x93, 0x68, 0xea, 0x06, 0xa0, 0xd9, 0x1c, 0x4f, 0xe1,
  0x95, 0x7c, 0xb6, 0xfc, 0x15, 0xb4, 0xeb, 0x17, 0x1f, 0x2d, 0x15, 0x35, 0xe3
]);
pub const SPEC_3eb2214f2feb: BindingSpec = BindingSpec::new(
  ID_3eb2214f2feb,
  BindingKind::Virtual,
  ABI_3eb2214f2feb,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_3eb2214f2feb {
  const SPEC: BindingSpec = SPEC_3eb2214f2feb;
}

pub struct Binding_df00eafdbdde;
pub const ID_df00eafdbdde: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsCurrentUnreal",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsCurrentUnreal~System.Boolean"
);
pub const ABI_df00eafdbdde: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x32, 0x47, 0x68, 0xe0, 0x15, 0xe4, 0x94, 0xa2, 0xf9, 0xd6, 0x9d, 0x4f, 0xb3, 0x7a, 0x97, 0xf7, 0xd6, 0x44,
  0xe9, 0x34, 0x11, 0x7f, 0xde, 0xba, 0x5d, 0x87, 0x33, 0x99, 0xba, 0xff, 0x04
]);
pub const SPEC_df00eafdbdde: BindingSpec = BindingSpec::new(
  ID_df00eafdbdde,
  BindingKind::Virtual,
  ABI_df00eafdbdde,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_df00eafdbdde {
  const SPEC: BindingSpec = SPEC_df00eafdbdde;
}

pub struct Binding_15fbf46cfa14;
pub const ID_15fbf46cfa14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsDutyRecorderAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsDutyRecorderAllowed~System.Boolean"
);
pub const ABI_15fbf46cfa14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x5c, 0x7f, 0xa0, 0x51, 0x16, 0x24, 0xd6, 0xf2, 0x06, 0xf2, 0xb5, 0xc1, 0x56, 0x5b, 0x9a, 0x7c, 0x06, 0x78,
  0x23, 0x50, 0xf0, 0x40, 0x65, 0x41, 0x94, 0x9d, 0xee, 0x13, 0x81, 0xa8, 0x0b
]);
pub const SPEC_15fbf46cfa14: BindingSpec = BindingSpec::new(
  ID_15fbf46cfa14,
  BindingKind::Virtual,
  ABI_15fbf46cfa14,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_15fbf46cfa14 {
  const SPEC: BindingSpec = SPEC_15fbf46cfa14;
}

pub struct Binding_cc1f30fa2905;
pub const ID_cc1f30fa2905: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "ContentInterface",
  "IsExplorerModeAllowed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.ContentInterface.IsExplorerModeAllowed~System.Boolean"
);
pub const ABI_cc1f30fa2905: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0xf6, 0x12, 0x9e, 0x07, 0x41, 0x27, 0x75, 0x3d, 0x47, 0x44, 0x6d, 0xec, 0x93, 0xfa, 0x34, 0x93, 0xea, 0xf3,
  0x86, 0x8b, 0x1e, 0xb9, 0x40, 0x8a, 0x8c, 0xd8, 0x7e, 0x47, 0x2b, 0xb6, 0xc3
]);
pub const SPEC_cc1f30fa2905: BindingSpec = BindingSpec::new(
  ID_cc1f30fa2905,
  BindingKind::Virtual,
  ABI_cc1f30fa2905,
  super::layouts_005::Layout_1cdc96976405
);
impl Binding for Binding_cc1f30fa2905 {
  const SPEC: BindingSpec = SPEC_cc1f30fa2905;
}
