#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_d8414450a43d;
pub const ID_d8414450a43d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "OpenListing",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.OpenListing(System.UInt64)~System.Boolean"
);
pub const ABI_d8414450a43d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x2b, 0xe8, 0x16, 0x7d, 0xaa, 0xac, 0xef, 0xa4, 0x55, 0x35, 0x2e, 0x65, 0x8c, 0xc7, 0xf1, 0x7b, 0x4a, 0xe1,
  0x29, 0x16, 0xab, 0x22, 0x0a, 0x1f, 0x2a, 0x69, 0xb0, 0x64, 0x88, 0x68, 0xa8
]);
pub const SPEC_d8414450a43d: BindingSpec = BindingSpec::new(
  ID_d8414450a43d,
  BindingKind::Direct,
  ABI_d8414450a43d,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_d8414450a43d {
  const SPEC: BindingSpec = SPEC_d8414450a43d;
}

pub struct Binding_c93ef4d9bbef;
pub const ID_c93ef4d9bbef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "OpenListingByContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.OpenListingByContentId(System.UInt64)~System.Boolean"
);
pub const ABI_c93ef4d9bbef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0xea, 0x11, 0xd3, 0x7e, 0xf5, 0xbc, 0xe8, 0x1c, 0xb8, 0x2b, 0x47, 0xde, 0x65, 0x0d, 0xf7, 0x1e, 0x26, 0xba,
  0x82, 0x18, 0x84, 0x40, 0xb9, 0x8b, 0xd6, 0x2f, 0x10, 0xb1, 0x9c, 0x2a, 0x2e
]);
pub const SPEC_c93ef4d9bbef: BindingSpec = BindingSpec::new(
  ID_c93ef4d9bbef,
  BindingKind::Direct,
  ABI_c93ef4d9bbef,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_c93ef4d9bbef {
  const SPEC: BindingSpec = SPEC_c93ef4d9bbef;
}

pub struct Binding_7f92bce7e33a;
pub const ID_7f92bce7e33a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "PopulateListingData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.PopulateListingData(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.Detailed*)"
);
pub const ABI_7f92bce7e33a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x6f, 0x77, 0x9b, 0x9c, 0x89, 0x4d, 0x8d, 0x03, 0x86, 0xc7, 0xbe, 0x48, 0x66, 0x6e, 0x65, 0xc3, 0x4e, 0x03,
  0x84, 0x39, 0xbc, 0x2f, 0xc4, 0xe4, 0x38, 0x81, 0xe3, 0x72, 0xb3, 0x1f, 0x87
]);
pub const SPEC_7f92bce7e33a: BindingSpec = BindingSpec::new(
  ID_7f92bce7e33a,
  BindingKind::Direct,
  ABI_7f92bce7e33a,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_7f92bce7e33a {
  const SPEC: BindingSpec = SPEC_7f92bce7e33a;
}

pub struct Binding_dfe3281d4bcf;
pub const ID_dfe3281d4bcf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "PopulateRecruitmentCriteriaPopup",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.PopulateRecruitmentCriteriaPopup(System.Boolean,System.Boolean)"
);
pub const ABI_dfe3281d4bcf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x54, 0xd2, 0x17, 0xd6, 0x32, 0xb3, 0xf1, 0x25, 0x93, 0x6f, 0xeb, 0x9d, 0x07, 0x46, 0x1b, 0x58, 0xc1, 0x9c,
  0xd4, 0xc2, 0x6e, 0xdd, 0xb8, 0x65, 0x0a, 0x26, 0xc7, 0x73, 0xbf, 0xfe, 0x14
]);
pub const SPEC_dfe3281d4bcf: BindingSpec = BindingSpec::new(
  ID_dfe3281d4bcf,
  BindingKind::Direct,
  ABI_dfe3281d4bcf,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_dfe3281d4bcf {
  const SPEC: BindingSpec = SPEC_dfe3281d4bcf;
}

pub struct Binding_ff52f5782d80;
pub const ID_ff52f5782d80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "RequestCategoryListings",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.RequestCategoryListings(System.Byte)~System.Boolean"
);
pub const ABI_ff52f5782d80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0xca, 0x85, 0x6b, 0x2a, 0x80, 0xdb, 0x4b, 0x03, 0x66, 0x45, 0x37, 0x5a, 0x6d, 0x9b, 0x9f, 0x0e, 0x97, 0x5a,
  0x90, 0x9e, 0x4d, 0x6b, 0xf2, 0x03, 0xd0, 0x69, 0x0f, 0xba, 0xc1, 0x92, 0xe4
]);
pub const SPEC_ff52f5782d80: BindingSpec = BindingSpec::new(
  ID_ff52f5782d80,
  BindingKind::Direct,
  ABI_ff52f5782d80,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_ff52f5782d80 {
  const SPEC: BindingSpec = SPEC_ff52f5782d80;
}

pub struct Binding_dedfe4da3d8b;
pub const ID_dedfe4da3d8b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLookingForGroup",
  "RequestListingsUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLookingForGroup.RequestListingsUpdate~System.Boolean"
);
pub const ABI_dedfe4da3d8b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x07, 0x34, 0x9c, 0x69, 0xee, 0xc2, 0x02, 0x6a, 0xd2, 0x15, 0x94, 0xca, 0xb2, 0x82, 0xcc, 0xe4, 0x73, 0xe6,
  0x0c, 0x20, 0x54, 0xc1, 0xc3, 0xf5, 0x0b, 0x38, 0x54, 0x4e, 0x55, 0xa2, 0xa8
]);
pub const SPEC_dedfe4da3d8b: BindingSpec = BindingSpec::new(
  ID_dedfe4da3d8b,
  BindingKind::Direct,
  ABI_dedfe4da3d8b,
  super::layouts_015::Layout_e90ab5512533
);
impl Binding for Binding_dedfe4da3d8b {
  const SPEC: BindingSpec = SPEC_dedfe4da3d8b;
}

pub struct Binding_c22bf2c8bcd1;
pub const ID_c22bf2c8bcd1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLotteryDaily",
  "UpdateNumber",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLotteryDaily.UpdateNumber(System.Int32,System.Byte)"
);
pub const ABI_c22bf2c8bcd1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x30, 0x78, 0x06, 0x46, 0xa3, 0x66, 0x0c, 0x61, 0xd6, 0x09, 0xd3, 0xdd, 0xfc, 0x4a, 0x4e, 0x56, 0x0a, 0xbb,
  0x86, 0xf4, 0xdb, 0x8d, 0x6a, 0x1c, 0xb8, 0xeb, 0xd3, 0xe0, 0xf3, 0x18, 0xab
]);
pub const SPEC_c22bf2c8bcd1: BindingSpec = BindingSpec::new(
  ID_c22bf2c8bcd1,
  BindingKind::Direct,
  ABI_c22bf2c8bcd1,
  super::layouts_015::Layout_b452ae31805e
);
impl Binding for Binding_c22bf2c8bcd1 {
  const SPEC: BindingSpec = SPEC_c22bf2c8bcd1;
}

pub struct Binding_748f8daf2c0e;
pub const ID_748f8daf2c0e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLotteryDaily",
  "UpdatePayout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLotteryDaily.UpdatePayout(System.Int32,System.Int32)"
);
pub const ABI_748f8daf2c0e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xfb, 0xda, 0xbf, 0x43, 0x66, 0x69, 0xc2, 0xb2, 0x17, 0xff, 0x39, 0x98, 0x66, 0x29, 0x24, 0x3d, 0xd7, 0x21,
  0xde, 0x6d, 0x3f, 0xfb, 0x7c, 0xc2, 0x49, 0x60, 0x1c, 0x37, 0xf3, 0x8f, 0x6a
]);
pub const SPEC_748f8daf2c0e: BindingSpec = BindingSpec::new(
  ID_748f8daf2c0e,
  BindingKind::Direct,
  ABI_748f8daf2c0e,
  super::layouts_015::Layout_b452ae31805e
);
impl Binding for Binding_748f8daf2c0e {
  const SPEC: BindingSpec = SPEC_748f8daf2c0e;
}

pub struct Binding_d9e8e80f423a;
pub const ID_d9e8e80f423a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJICraftSchedule",
  "SetDisplayedCycle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJICraftSchedule.SetDisplayedCycle(System.Int32)"
);
pub const ABI_d9e8e80f423a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0xcb, 0xe9, 0x4a, 0x96, 0xc7, 0xdf, 0xc8, 0x40, 0x69, 0x9f, 0x7c, 0xef, 0x1d, 0x1c, 0x2d, 0x72, 0x0e, 0xf4,
  0x0d, 0x6b, 0x03, 0x2f, 0xae, 0x63, 0x47, 0x6c, 0xac, 0xea, 0x83, 0x77, 0x1c
]);
pub const SPEC_d9e8e80f423a: BindingSpec = BindingSpec::new(
  ID_d9e8e80f423a,
  BindingKind::Direct,
  ABI_d9e8e80f423a,
  super::layouts_015::Layout_feebe95e3557
);
impl Binding for Binding_d9e8e80f423a {
  const SPEC: BindingSpec = SPEC_d9e8e80f423a;
}

pub struct Binding_7dcf3347aaba;
pub const ID_7dcf3347aaba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIGatheringHouse",
  "IsExpeditionUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIGatheringHouse.IsExpeditionUnlocked(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIGatheringHouse.ExpeditionData*)~System.Boolean"
);
pub const ABI_7dcf3347aaba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x7b, 0x92, 0xd1, 0xf9, 0x23, 0x8f, 0x45, 0x89, 0x67, 0x48, 0x8f, 0xf6, 0x89, 0x85, 0x76, 0x2b, 0x6e, 0x6e,
  0xc2, 0x3e, 0x92, 0x09, 0x5d, 0x52, 0x29, 0x72, 0x2d, 0x11, 0x43, 0xcc, 0xab
]);
pub const SPEC_7dcf3347aaba: BindingSpec = BindingSpec::new(
  ID_7dcf3347aaba,
  BindingKind::Direct,
  ABI_7dcf3347aaba,
  super::layouts_015::Layout_0144a19a5703
);
impl Binding for Binding_7dcf3347aaba {
  const SPEC: BindingSpec = SPEC_7dcf3347aaba;
}

pub struct Binding_c4a41c47a0f7;
pub const ID_c4a41c47a0f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIGatheringNoteBook",
  "SelectItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIGatheringNoteBook.SelectItem(System.UInt32)"
);
pub const ABI_c4a41c47a0f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x03, 0x5a, 0xdd, 0x6e, 0xd5, 0xbc, 0x21, 0xe4, 0x41, 0x87, 0xbe, 0xa2, 0x77, 0x38, 0x58, 0xa8, 0xa0, 0x0e,
  0x5e, 0xa4, 0xa6, 0x9d, 0x3c, 0x28, 0x00, 0xc3, 0xae, 0x89, 0x75, 0x1a, 0x6f
]);
pub const SPEC_c4a41c47a0f7: BindingSpec = BindingSpec::new(
  ID_c4a41c47a0f7,
  BindingKind::Direct,
  ABI_c4a41c47a0f7,
  super::layouts_015::Layout_70e6d6bb24eb
);
impl Binding for Binding_c4a41c47a0f7 {
  const SPEC: BindingSpec = SPEC_c4a41c47a0f7;
}

pub struct Binding_36a9059876d5;
pub const ID_36a9059876d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIMinionNoteBook",
  "GetSelectedMinionId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIMinionNoteBook.GetSelectedMinionId(System.Byte*,System.Byte*,System.Byte*)~System.UInt16"
);
pub const ABI_36a9059876d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x30, 0x7d, 0xe9, 0xee, 0xf2, 0x1f, 0xd3, 0x8a, 0x1d, 0xbf, 0x4a, 0x97, 0xe0, 0xd6, 0xe0, 0xa6, 0x10, 0xf4,
  0x0e, 0x6f, 0x0a, 0xb4, 0x7b, 0xd1, 0x7d, 0x63, 0xa7, 0x58, 0x7e, 0x0b, 0xa6
]);
pub const SPEC_36a9059876d5: BindingSpec = BindingSpec::new(
  ID_36a9059876d5,
  BindingKind::Direct,
  ABI_36a9059876d5,
  super::layouts_015::Layout_6d97151dd8ec
);
impl Binding for Binding_36a9059876d5 {
  const SPEC: BindingSpec = SPEC_36a9059876d5;
}

pub struct Binding_399f075a7647;
pub const ID_399f075a7647: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIMinionNoteBook",
  "HandleCommand",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIMinionNoteBook.HandleCommand(System.Int32*)"
);
pub const ABI_399f075a7647: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0xa4, 0xe8, 0x51, 0x8b, 0xa0, 0x0c, 0x57, 0x3c, 0xd6, 0x53, 0xab, 0x64, 0xf0, 0x95, 0x6f, 0xbd, 0xca, 0x7a,
  0xda, 0xd1, 0x0c, 0xdd, 0x2d, 0x17, 0xff, 0x12, 0x72, 0xa8, 0x2e, 0xc9, 0xd6
]);
pub const SPEC_399f075a7647: BindingSpec = BindingSpec::new(
  ID_399f075a7647,
  BindingKind::Direct,
  ABI_399f075a7647,
  super::layouts_015::Layout_6d97151dd8ec
);
impl Binding for Binding_399f075a7647 {
  const SPEC: BindingSpec = SPEC_399f075a7647;
}

pub struct Binding_76c38c7f7ea7;
pub const ID_76c38c7f7ea7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIPouch",
  "GetPouchItemAllocation",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.GetPouchItemAllocation(System.UInt32,System.SByte)~System.UInt32"
);
pub const ABI_76c38c7f7ea7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x12, 0xe1, 0xe4, 0x37, 0x2b, 0x8c, 0x5c, 0x2b, 0x5f, 0x50, 0xa4, 0xcc, 0xe4, 0x3b, 0xf9, 0x22, 0xfd, 0xb0,
  0xaa, 0xbc, 0xd3, 0x06, 0x0f, 0x10, 0x15, 0x84, 0x75, 0x5e, 0xbf, 0xb3, 0x72
]);
pub const SPEC_76c38c7f7ea7: BindingSpec = BindingSpec::new(
  ID_76c38c7f7ea7,
  BindingKind::Direct,
  ABI_76c38c7f7ea7,
  super::layouts_015::Layout_df78e1a5bc62
);
impl Binding for Binding_76c38c7f7ea7 {
  const SPEC: BindingSpec = SPEC_76c38c7f7ea7;
}

pub struct Binding_bc782d16c5f1;
pub const ID_bc782d16c5f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIPouch",
  "GetPouchItemCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.GetPouchItemCount(System.UInt32)~System.Int32"
);
pub const ABI_bc782d16c5f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0x87, 0x3f, 0xd4, 0xa6, 0xac, 0xa0, 0xa5, 0xcf, 0xfb, 0xe0, 0x4b, 0xf1, 0xd2, 0xe9, 0x71, 0x1c, 0xe9, 0x5b,
  0x0d, 0x44, 0xf5, 0x54, 0x25, 0xcb, 0x85, 0x7b, 0xe9, 0xbb, 0x47, 0x8c, 0xed
]);
pub const SPEC_bc782d16c5f1: BindingSpec = BindingSpec::new(
  ID_bc782d16c5f1,
  BindingKind::Direct,
  ABI_bc782d16c5f1,
  super::layouts_015::Layout_df78e1a5bc62
);
impl Binding for Binding_bc782d16c5f1 {
  const SPEC: BindingSpec = SPEC_bc782d16c5f1;
}

pub struct Binding_ad5eb4b56feb;
pub const ID_ad5eb4b56feb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIPouch",
  "HasMaterialDeficit",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.HasMaterialDeficit~System.Boolean"
);
pub const ABI_ad5eb4b56feb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x37, 0x72, 0xa0, 0x7b, 0x7a, 0x60, 0x60, 0x71, 0x19, 0x56, 0x6d, 0xde, 0xf7, 0xea, 0xfa, 0x5e, 0xe3, 0x6c,
  0x2f, 0xc7, 0x81, 0xeb, 0xd5, 0x0c, 0xce, 0x41, 0x55, 0x68, 0xfb, 0xde, 0xd7
]);
pub const SPEC_ad5eb4b56feb: BindingSpec = BindingSpec::new(
  ID_ad5eb4b56feb,
  BindingKind::Direct,
  ABI_ad5eb4b56feb,
  super::layouts_015::Layout_df78e1a5bc62
);
impl Binding for Binding_ad5eb4b56feb {
  const SPEC: BindingSpec = SPEC_ad5eb4b56feb;
}

pub struct Binding_c1b2fe5833c9;
pub const ID_c1b2fe5833c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIPouch",
  "IsItemUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.IsItemUnlocked(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.PouchInventoryItem*,System.Int32*)~System.Boolean"
);
pub const ABI_c1b2fe5833c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xd6, 0x3e, 0x58, 0xfc, 0x71, 0xf9, 0x92, 0x34, 0x14, 0x7e, 0x50, 0xe4, 0x88, 0x6a, 0xe9, 0x59, 0x95, 0x35,
  0x5f, 0x2c, 0x4c, 0x28, 0xe6, 0x61, 0xfa, 0x8c, 0xe4, 0x37, 0x9a, 0xfe, 0x13
]);
pub const SPEC_c1b2fe5833c9: BindingSpec = BindingSpec::new(
  ID_c1b2fe5833c9,
  BindingKind::Direct,
  ABI_c1b2fe5833c9,
  super::layouts_015::Layout_df78e1a5bc62
);
impl Binding for Binding_c1b2fe5833c9 {
  const SPEC: BindingSpec = SPEC_c1b2fe5833c9;
}

pub struct Binding_4aee7494d0ea;
pub const ID_4aee7494d0ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMJIPouch",
  "IsPouchItemUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMJIPouch.IsPouchItemUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_4aee7494d0ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xbc, 0xcf, 0xed, 0x7b, 0xd0, 0x30, 0x9f, 0x8c, 0x02, 0x54, 0x7f, 0xf6, 0xf4, 0xec, 0xec, 0xc2, 0xae, 0x1f,
  0xfe, 0x0c, 0xaa, 0x79, 0x1e, 0x1c, 0x2c, 0x49, 0xc6, 0x56, 0x5b, 0xad, 0x3c
]);
pub const SPEC_4aee7494d0ea: BindingSpec = BindingSpec::new(
  ID_4aee7494d0ea,
  BindingKind::Direct,
  ABI_4aee7494d0ea,
  super::layouts_015::Layout_df78e1a5bc62
);
impl Binding for Binding_4aee7494d0ea {
  const SPEC: BindingSpec = SPEC_4aee7494d0ea;
}

pub struct Binding_e4b48a9fc676;
pub const ID_e4b48a9fc676: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMKDInfo",
  "OpenMapForDynamicEvent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMKDInfo.OpenMapForDynamicEvent(System.UInt32)"
);
pub const ABI_e4b48a9fc676: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x88, 0x6b, 0xa9, 0x56, 0x5b, 0x1f, 0xe0, 0xfc, 0x30, 0x24, 0x4d, 0x52, 0x6d, 0x8b, 0x2c, 0x68, 0xea, 0xfb,
  0x70, 0x92, 0xd4, 0x10, 0x62, 0x25, 0xaa, 0xad, 0xe9, 0xe4, 0x86, 0xbe, 0x37
]);
pub const SPEC_e4b48a9fc676: BindingSpec = BindingSpec::new(
  ID_e4b48a9fc676,
  BindingKind::Direct,
  ABI_e4b48a9fc676,
  super::layouts_015::Layout_d4cf3be36125
);
impl Binding for Binding_e4b48a9fc676 {
  const SPEC: BindingSpec = SPEC_e4b48a9fc676;
}

pub struct Binding_0b187b8dc769;
pub const ID_0b187b8dc769: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMKDInfo",
  "SyncKnowledgeLevel",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMKDInfo.SyncKnowledgeLevel(System.Byte)"
);
pub const ABI_0b187b8dc769: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xa5, 0x6f, 0xa2, 0xcd, 0x24, 0xcb, 0x71, 0x63, 0xa4, 0xbb, 0x5a, 0x53, 0xbd, 0xcd, 0x7d, 0x87, 0x01, 0xa9,
  0x33, 0xb7, 0x21, 0x99, 0x57, 0xf2, 0x62, 0x84, 0xef, 0x01, 0xc0, 0x02, 0x22
]);
pub const SPEC_0b187b8dc769: BindingSpec = BindingSpec::new(
  ID_0b187b8dc769,
  BindingKind::Direct,
  ABI_0b187b8dc769,
  super::layouts_015::Layout_d4cf3be36125
);
impl Binding for Binding_0b187b8dc769 {
  const SPEC: BindingSpec = SPEC_0b187b8dc769;
}

pub struct Binding_b20ac80f0cba;
pub const ID_b20ac80f0cba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMKDSupportJob",
  "GetJobSettings",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMKDSupportJob.GetJobSettings(System.Byte,System.Byte*,System.Byte*)~System.Boolean"
);
pub const ABI_b20ac80f0cba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x27, 0xda, 0x82, 0xf5, 0x01, 0x8f, 0x32, 0x36, 0x74, 0xab, 0x7b, 0x0f, 0x77, 0x96, 0xef, 0x04, 0x87, 0x41,
  0x78, 0xbc, 0x6d, 0x4d, 0x5d, 0xaa, 0x18, 0x4c, 0xb7, 0xc8, 0xb8, 0x06, 0xd0
]);
pub const SPEC_b20ac80f0cba: BindingSpec = BindingSpec::new(
  ID_b20ac80f0cba,
  BindingKind::Direct,
  ABI_b20ac80f0cba,
  super::layouts_015::Layout_aa8e8db5234f
);
impl Binding for Binding_b20ac80f0cba {
  const SPEC: BindingSpec = SPEC_b20ac80f0cba;
}

pub struct Binding_7ae8fd0ef72f;
pub const ID_7ae8fd0ef72f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMKDSupportJob",
  "UpdateJobSettings",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMKDSupportJob.UpdateJobSettings(System.Byte,System.Byte,System.Byte)"
);
pub const ABI_7ae8fd0ef72f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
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
  0x74, 0x67, 0x07, 0x2d, 0x1c, 0x01, 0x58, 0xb9, 0x87, 0x99, 0x25, 0xdb, 0xe5, 0xf5, 0xf6, 0x3f, 0x56, 0x74, 0x27,
  0x4b, 0xa1, 0x87, 0x73, 0x73, 0x69, 0xde, 0xb2, 0x6c, 0x80, 0x04, 0x78, 0xc6
]);
pub const SPEC_7ae8fd0ef72f: BindingSpec = BindingSpec::new(
  ID_7ae8fd0ef72f,
  BindingKind::Direct,
  ABI_7ae8fd0ef72f,
  super::layouts_015::Layout_aa8e8db5234f
);
impl Binding for Binding_7ae8fd0ef72f {
  const SPEC: BindingSpec = SPEC_7ae8fd0ef72f;
}

pub struct Binding_64b6ed554110;
pub const ID_64b6ed554110: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMKDSupportJobList",
  "ChangeSupportJob",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMKDSupportJobList.ChangeSupportJob(System.Byte)"
);
pub const ABI_64b6ed554110: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x05, 0x3a, 0xd0, 0x9a, 0xef, 0x59, 0xc2, 0xb5, 0x97, 0xe2, 0xee, 0xa2, 0x4a, 0x1b, 0xbb, 0xf0, 0xf3, 0xe4,
  0x96, 0x87, 0xf8, 0x8b, 0xc1, 0xfd, 0x38, 0x46, 0xdc, 0x4f, 0x06, 0xe7, 0x2c
]);
pub const SPEC_64b6ed554110: BindingSpec = BindingSpec::new(
  ID_64b6ed554110,
  BindingKind::Direct,
  ABI_64b6ed554110,
  super::layouts_015::Layout_125d1b7d078f
);
impl Binding for Binding_64b6ed554110 {
  const SPEC: BindingSpec = SPEC_64b6ed554110;
}

pub struct Binding_a802ffc9abb3;
pub const ID_a802ffc9abb3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMacro",
  "OpenMacro",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMacro.OpenMacro(System.UInt32,System.UInt32)"
);
pub const ABI_a802ffc9abb3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0xc7, 0xb4, 0xf9, 0x50, 0xe3, 0x99, 0x3a, 0x22, 0xfe, 0x35, 0x35, 0xa4, 0x3a, 0xfd, 0x4e, 0x5e, 0x4a, 0x33,
  0xc7, 0x66, 0xcc, 0x27, 0x3f, 0x3f, 0xc1, 0xb6, 0x01, 0xff, 0x79, 0xfd, 0x5b
]);
pub const SPEC_a802ffc9abb3: BindingSpec = BindingSpec::new(
  ID_a802ffc9abb3,
  BindingKind::Direct,
  ABI_a802ffc9abb3,
  super::layouts_015::Layout_42a807de2687
);
impl Binding for Binding_a802ffc9abb3 {
  const SPEC: BindingSpec = SPEC_a802ffc9abb3;
}

pub struct Binding_0ae36f54f431;
pub const ID_0ae36f54f431: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMcGuffin",
  "CanOpenMcGuffin",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMcGuffin.CanOpenMcGuffin(System.UInt32)~System.Boolean"
);
pub const ABI_0ae36f54f431: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0xbe, 0x5a, 0x5a, 0xa2, 0xc9, 0x59, 0x9d, 0xd6, 0xdd, 0xed, 0x07, 0x2d, 0x9f, 0x8a, 0x35, 0x3d, 0xf9, 0x5f,
  0xd3, 0x85, 0x7f, 0x89, 0x6c, 0x9b, 0x1a, 0x48, 0xce, 0x37, 0xb9, 0xb4, 0x0e
]);
pub const SPEC_0ae36f54f431: BindingSpec = BindingSpec::new(
  ID_0ae36f54f431,
  BindingKind::Direct,
  ABI_0ae36f54f431,
  super::layouts_015::Layout_4d8b9cd50f20
);
impl Binding for Binding_0ae36f54f431 {
  const SPEC: BindingSpec = SPEC_0ae36f54f431;
}

pub struct Binding_05f2c0a8462c;
pub const ID_05f2c0a8462c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMcGuffin",
  "OpenMcGuffin",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMcGuffin.OpenMcGuffin(System.UInt32)~System.Boolean"
);
pub const ABI_05f2c0a8462c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x65, 0xcf, 0x4d, 0x9e, 0xe2, 0x21, 0x62, 0x88, 0xa4, 0xa4, 0x37, 0x11, 0x23, 0xf2, 0x41, 0x21, 0x31, 0xc4,
  0x3b, 0x94, 0x9d, 0x27, 0x72, 0x25, 0x38, 0x51, 0xd5, 0xe5, 0x9c, 0xbc, 0x8f
]);
pub const SPEC_05f2c0a8462c: BindingSpec = BindingSpec::new(
  ID_05f2c0a8462c,
  BindingKind::Direct,
  ABI_05f2c0a8462c,
  super::layouts_015::Layout_4d8b9cd50f20
);
impl Binding for Binding_05f2c0a8462c {
  const SPEC: BindingSpec = SPEC_05f2c0a8462c;
}

pub struct Binding_d45476dc0c24;
pub const ID_d45476dc0c24: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismMiragePlate",
  "ClearItemData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.ClearItemData(System.UInt32)"
);
pub const ABI_d45476dc0c24: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0x2e, 0x43, 0x80, 0x3b, 0x86, 0x00, 0x81, 0x6c, 0x11, 0xe0, 0xcf, 0x09, 0x5f, 0x83, 0x58, 0xe1, 0x50, 0xb0,
  0x00, 0xaf, 0xfe, 0xf3, 0x5f, 0x83, 0xaf, 0x4a, 0x0f, 0x33, 0xb1, 0x2d, 0x44
]);
pub const SPEC_d45476dc0c24: BindingSpec = BindingSpec::new(
  ID_d45476dc0c24,
  BindingKind::Direct,
  ABI_d45476dc0c24,
  super::layouts_015::Layout_d510231b7224
);
impl Binding for Binding_d45476dc0c24 {
  const SPEC: BindingSpec = SPEC_d45476dc0c24;
}

pub struct Binding_5ce941fefaba;
pub const ID_5ce941fefaba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismMiragePlate",
  "OpenForGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.OpenForGearset(System.Int32,System.Int32,System.UInt16)"
);
pub const ABI_5ce941fefaba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x5f, 0x12, 0xb3, 0x79, 0x23, 0x6a, 0x8a, 0xf5, 0x3f, 0xf7, 0x3b, 0x60, 0x86, 0x68, 0x8e, 0x2b, 0xf0, 0xe0,
  0xad, 0x7e, 0x25, 0xbf, 0x06, 0xf5, 0x83, 0x64, 0xef, 0x86, 0x7b, 0x6d, 0x20
]);
pub const SPEC_5ce941fefaba: BindingSpec = BindingSpec::new(
  ID_5ce941fefaba,
  BindingKind::Direct,
  ABI_5ce941fefaba,
  super::layouts_015::Layout_d510231b7224
);
impl Binding for Binding_5ce941fefaba {
  const SPEC: BindingSpec = SPEC_5ce941fefaba;
}

pub struct Binding_42abfca9492c;
pub const ID_42abfca9492c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismMiragePlate",
  "SetItemStain",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.SetItemStain(System.UInt32,System.Byte,FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.UInt32,System.Int32)"
);
pub const ABI_42abfca9492c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x43, 0x5f, 0xc5, 0x3a, 0x39, 0x6a, 0xfd, 0xc1, 0x69, 0xb2, 0xcf, 0x0c, 0x95, 0x5f, 0x6c, 0x83, 0xf5, 0x62,
  0x16, 0x36, 0xb0, 0x7f, 0x1e, 0x66, 0xc1, 0x1c, 0xfa, 0x0a, 0xab, 0x04, 0x6b
]);
pub const SPEC_42abfca9492c: BindingSpec = BindingSpec::new(
  ID_42abfca9492c,
  BindingKind::Direct,
  ABI_42abfca9492c,
  super::layouts_015::Layout_d510231b7224
);
impl Binding for Binding_42abfca9492c {
  const SPEC: BindingSpec = SPEC_42abfca9492c;
}

pub struct Binding_5ad8c8f351d4;
pub const ID_5ad8c8f351d4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismMiragePlate",
  "SetSelectedItemStains",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismMiragePlate.SetSelectedItemStains(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.Byte,System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.Byte,System.UInt32)"
);
pub const ABI_5ad8c8f351d4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x19, 0x9c, 0x4d, 0xd5, 0xbd, 0x90, 0xee, 0x1c, 0x0e, 0x90, 0x3a, 0xf9, 0x94, 0xfb, 0x72, 0xdb, 0xe8, 0x7b,
  0x29, 0xd7, 0x2d, 0xd4, 0xd0, 0xb9, 0xe1, 0x99, 0x68, 0x10, 0x33, 0xb2, 0xdf
]);
pub const SPEC_5ad8c8f351d4: BindingSpec = BindingSpec::new(
  ID_5ad8c8f351d4,
  BindingKind::Direct,
  ABI_5ad8c8f351d4,
  super::layouts_015::Layout_d510231b7224
);
impl Binding for Binding_5ad8c8f351d4 {
  const SPEC: BindingSpec = SPEC_5ad8c8f351d4;
}

pub struct Binding_3f363c3483ba;
pub const ID_3f363c3483ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismPrismBox",
  "PopulateCrystallizeAndFireRefresh",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismPrismBox.PopulateCrystallizeAndFireRefresh~System.Boolean"
);
pub const ABI_3f363c3483ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x2a, 0x89, 0x32, 0x3b, 0xe9, 0xff, 0xf3, 0xe6, 0xb1, 0x94, 0x65, 0x14, 0xa2, 0x08, 0xc8, 0x93, 0xeb, 0xf5,
  0x2a, 0x2a, 0xb7, 0x68, 0x64, 0x3b, 0xba, 0x10, 0x86, 0xa0, 0x21, 0xf1, 0xe7
]);
pub const SPEC_3f363c3483ba: BindingSpec = BindingSpec::new(
  ID_3f363c3483ba,
  BindingKind::Direct,
  ABI_3f363c3483ba,
  super::layouts_015::Layout_a8da65287ef5
);
impl Binding for Binding_3f363c3483ba {
  const SPEC: BindingSpec = SPEC_3f363c3483ba;
}

pub struct Binding_d41d46ffaf52;
pub const ID_d41d46ffaf52: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismPrismBox",
  "UpdateItems",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismPrismBox.UpdateItems(System.Boolean,System.Boolean)"
);
pub const ABI_d41d46ffaf52: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xb6, 0xbd, 0xc0, 0x70, 0x85, 0x16, 0xce, 0xf1, 0x12, 0xba, 0x1e, 0xeb, 0x3c, 0xe3, 0x25, 0xd7, 0xab, 0xc7,
  0x84, 0x2d, 0x65, 0x16, 0x2f, 0x60, 0xfe, 0xc0, 0xab, 0xb0, 0xcf, 0xc1, 0x55
]);
pub const SPEC_d41d46ffaf52: BindingSpec = BindingSpec::new(
  ID_d41d46ffaf52,
  BindingKind::Direct,
  ABI_d41d46ffaf52,
  super::layouts_015::Layout_a8da65287ef5
);
impl Binding for Binding_d41d46ffaf52 {
  const SPEC: BindingSpec = SPEC_d41d46ffaf52;
}

pub struct Binding_62528ec89224;
pub const ID_62528ec89224: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMiragePrismPrismSetConvert",
  "ValidateItems",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMiragePrismPrismSetConvert.ValidateItems"
);
pub const ABI_62528ec89224: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x8e, 0x31, 0xfd, 0xc0, 0xa5, 0xf3, 0xf7, 0x62, 0x5d, 0x4b, 0xd7, 0x8a, 0xb6, 0x76, 0x04, 0xbe, 0x0b, 0x9f,
  0x69, 0x7f, 0x1e, 0x4a, 0x22, 0x8c, 0x7a, 0x0a, 0xa1, 0x9d, 0x05, 0xb1, 0x49
]);
pub const SPEC_62528ec89224: BindingSpec = BindingSpec::new(
  ID_62528ec89224,
  BindingKind::Direct,
  ABI_62528ec89224,
  super::layouts_015::Layout_5ea8a15bbcad
);
impl Binding for Binding_62528ec89224 {
  const SPEC: BindingSpec = SPEC_62528ec89224;
}

pub struct Binding_88bd0c8b2dd7;
pub const ID_88bd0c8b2dd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentModule",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule.Ctor(FFXIVClientStructs.FFXIV.Client.UI.UIModule*)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule*"
);
pub const ABI_88bd0c8b2dd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xda, 0xbe, 0xfe, 0xf3, 0x2d, 0xbe, 0x98, 0xe2, 0x8d, 0x61, 0x0b, 0xb2, 0x27, 0x97, 0xcf, 0xfb, 0x99, 0xb9,
  0xd0, 0x9d, 0x52, 0x0f, 0x6e, 0x97, 0x19, 0x78, 0x1c, 0xe5, 0x3e, 0x52, 0xdc
]);
pub const SPEC_88bd0c8b2dd7: BindingSpec = BindingSpec::new(
  ID_88bd0c8b2dd7,
  BindingKind::Direct,
  ABI_88bd0c8b2dd7,
  super::layouts_015::Layout_b0b1f0ada449
);
impl Binding for Binding_88bd0c8b2dd7 {
  const SPEC: BindingSpec = SPEC_88bd0c8b2dd7;
}

pub struct Binding_59db0bf2d52f;
pub const ID_59db0bf2d52f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMonsterNote",
  "OpenWithData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMonsterNote.OpenWithData(System.Byte,System.Byte,System.Byte,System.Byte)"
);
pub const ABI_59db0bf2d52f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xed, 0x52, 0x93, 0x9d, 0xe5, 0x08, 0x96, 0x83, 0x39, 0xb1, 0x01, 0xa0, 0x87, 0xa8, 0x14, 0xd6, 0xc0, 0x79, 0x7a,
  0xa9, 0xf6, 0x5d, 0x08, 0xb4, 0x75, 0xb3, 0xee, 0xf2, 0x9f, 0xcf, 0x24, 0x15
]);
pub const SPEC_59db0bf2d52f: BindingSpec = BindingSpec::new(
  ID_59db0bf2d52f,
  BindingKind::Direct,
  ABI_59db0bf2d52f,
  super::layouts_015::Layout_6ab20537c79a
);
impl Binding for Binding_59db0bf2d52f {
  const SPEC: BindingSpec = SPEC_59db0bf2d52f;
}

pub struct Binding_5899ce95ed75;
pub const ID_5899ce95ed75: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMutelist",
  "IsMuted",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMutelist.IsMuted(System.UInt64)~System.Boolean"
);
pub const ABI_5899ce95ed75: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0xbd, 0x56, 0x2f, 0xc4, 0x6f, 0x7a, 0xaa, 0x61, 0x56, 0x52, 0x47, 0x2f, 0xdd, 0x45, 0x1a, 0xdc, 0x0b, 0x10,
  0x60, 0x5e, 0xf7, 0xba, 0xc6, 0x78, 0xa9, 0xa6, 0xdb, 0x73, 0x95, 0x11, 0xee
]);
pub const SPEC_5899ce95ed75: BindingSpec = BindingSpec::new(
  ID_5899ce95ed75,
  BindingKind::Direct,
  ABI_5899ce95ed75,
  super::layouts_015::Layout_194bce658667
);
impl Binding for Binding_5899ce95ed75 {
  const SPEC: BindingSpec = SPEC_5899ce95ed75;
}

pub struct Binding_c08f3b3270c2;
pub const ID_c08f3b3270c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentMutelist",
  "Remove",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMutelist.Remove(System.UInt64,System.Boolean)~System.Boolean"
);
pub const ABI_c08f3b3270c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x77, 0xe5, 0xb0, 0x46, 0xca, 0xe2, 0xf6, 0x2d, 0xb0, 0x11, 0xe4, 0x87, 0x2a, 0x19, 0x3f, 0x9d, 0x0d, 0x58,
  0xa3, 0x74, 0x3e, 0xdc, 0x34, 0xcf, 0x5e, 0x61, 0x7e, 0xc2, 0x5d, 0xe4, 0x63
]);
pub const SPEC_c08f3b3270c2: BindingSpec = BindingSpec::new(
  ID_c08f3b3270c2,
  BindingKind::Direct,
  ABI_c08f3b3270c2,
  super::layouts_015::Layout_194bce658667
);
impl Binding for Binding_c08f3b3270c2 {
  const SPEC: BindingSpec = SPEC_c08f3b3270c2;
}

pub struct Binding_ac913848f798;
pub const ID_ac913848f798: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentNpcTrade",
  "SelectTurnInSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentNpcTrade.SelectTurnInSlot(System.UInt16,System.UInt32,System.UInt32)"
);
pub const ABI_ac913848f798: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xcd, 0xf7, 0xbf, 0xc8, 0x9c, 0x43, 0x64, 0x42, 0x9b, 0x2c, 0xe8, 0xd9, 0xfd, 0x45, 0xdf, 0x17, 0x7c, 0x9a,
  0x68, 0xa9, 0x7a, 0x8f, 0x42, 0x54, 0xde, 0x9c, 0x95, 0xae, 0x04, 0x6f, 0x99
]);
pub const SPEC_ac913848f798: BindingSpec = BindingSpec::new(
  ID_ac913848f798,
  BindingKind::Direct,
  ABI_ac913848f798,
  super::layouts_015::Layout_373b963e6fcd
);
impl Binding for Binding_ac913848f798 {
  const SPEC: BindingSpec = SPEC_ac913848f798;
}

pub struct Binding_db3983024729;
pub const ID_db3983024729: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentPointMenu",
  "CreateContext",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentPointMenu.CreateContext(System.Int32,System.Int32)"
);
pub const ABI_db3983024729: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0xa7, 0xdf, 0xa6, 0xb3, 0x83, 0x58, 0x69, 0x1e, 0x3e, 0x5b, 0x4f, 0xaa, 0xeb, 0x67, 0x42, 0xf7, 0x1e, 0x62,
  0x56, 0x73, 0x59, 0x81, 0x61, 0xae, 0x3c, 0xe5, 0x86, 0xdd, 0x0f, 0x66, 0x53
]);
pub const SPEC_db3983024729: BindingSpec = BindingSpec::new(
  ID_db3983024729,
  BindingKind::Direct,
  ABI_db3983024729,
  super::layouts_016::Layout_c37ff5569f8a
);
impl Binding for Binding_db3983024729 {
  const SPEC: BindingSpec = SPEC_db3983024729;
}

pub struct Binding_99a067ebe4dc;
pub const ID_99a067ebe4dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentPointMenu",
  "SendEntryToAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentPointMenu.SendEntryToAddon(System.UInt32)"
);
pub const ABI_99a067ebe4dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x11, 0xb9, 0x9c, 0x8c, 0xf8, 0x4a, 0xa3, 0xa0, 0x83, 0x0f, 0xc0, 0x85, 0xf5, 0x27, 0x67, 0x23, 0x1c, 0x1c,
  0x44, 0x2a, 0x88, 0x03, 0x02, 0x87, 0xc7, 0x4d, 0x9c, 0xb7, 0x92, 0xcc, 0x31
]);
pub const SPEC_99a067ebe4dc: BindingSpec = BindingSpec::new(
  ID_99a067ebe4dc,
  BindingKind::Direct,
  ABI_99a067ebe4dc,
  super::layouts_016::Layout_c37ff5569f8a
);
impl Binding for Binding_99a067ebe4dc {
  const SPEC: BindingSpec = SPEC_99a067ebe4dc;
}

pub struct Binding_b3f5f569f96a;
pub const ID_b3f5f569f96a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentPurify",
  "ReduceItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentPurify.ReduceItem(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)"
);
pub const ABI_b3f5f569f96a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xbd, 0x4a, 0x1a, 0xaa, 0x7f, 0xac, 0xd9, 0x58, 0x6b, 0x8f, 0xa9, 0xe7, 0x7e, 0x35, 0x4b, 0xec, 0x09, 0x9f,
  0x00, 0xe3, 0x45, 0xa8, 0x3d, 0xaf, 0x36, 0x2b, 0xcc, 0x3c, 0xeb, 0x4f, 0xd9
]);
pub const SPEC_b3f5f569f96a: BindingSpec = BindingSpec::new(
  ID_b3f5f569f96a,
  BindingKind::Direct,
  ABI_b3f5f569f96a,
  super::layouts_016::Layout_fb18c411933f
);
impl Binding for Binding_b3f5f569f96a {
  const SPEC: BindingSpec = SPEC_b3f5f569f96a;
}

pub struct Binding_74c4a82db028;
pub const ID_74c4a82db028: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentPvPSpectator",
  "UpdateAddonVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentPvPSpectator.UpdateAddonVisibility"
);
pub const ABI_74c4a82db028: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x94, 0xa7, 0xf7, 0xb7, 0xd1, 0x0e, 0xe7, 0x36, 0xe7, 0x07, 0xd6, 0x75, 0xe1, 0x72, 0xbe, 0x33, 0x2d, 0xa4,
  0xba, 0x47, 0x07, 0x05, 0xb0, 0x12, 0x95, 0x7f, 0x3b, 0xf4, 0x5d, 0xca, 0x32
]);
pub const SPEC_74c4a82db028: BindingSpec = BindingSpec::new(
  ID_74c4a82db028,
  BindingKind::Direct,
  ABI_74c4a82db028,
  super::layouts_016::Layout_ab9d33a3e713
);
impl Binding for Binding_74c4a82db028 {
  const SPEC: BindingSpec = SPEC_74c4a82db028;
}

pub struct Binding_881bb4e412f6;
pub const ID_881bb4e412f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentQuestJournal",
  "OpenForQuest",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentQuestJournal.OpenForQuest(System.UInt32,System.UInt32,System.UInt16,System.Boolean)"
);
pub const ABI_881bb4e412f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x72, 0x70, 0x29, 0xec, 0x32, 0x37, 0x07, 0xcd, 0x1f, 0x10, 0x05, 0x1f, 0x91, 0x7e, 0xee, 0x3e, 0x05, 0xf5,
  0x4a, 0x48, 0x22, 0xbc, 0xc8, 0x36, 0x74, 0xbc, 0x91, 0xde, 0x82, 0x7f, 0x82
]);
pub const SPEC_881bb4e412f6: BindingSpec = BindingSpec::new(
  ID_881bb4e412f6,
  BindingKind::Direct,
  ABI_881bb4e412f6,
  super::layouts_016::Layout_40b2d18e71e9
);
impl Binding for Binding_881bb4e412f6 {
  const SPEC: BindingSpec = SPEC_881bb4e412f6;
}

pub struct Binding_cdfdddb2a726;
pub const ID_cdfdddb2a726: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentQuestJournal",
  "ShowOnMap",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentQuestJournal.ShowOnMap(System.Int32)"
);
pub const ABI_cdfdddb2a726: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x31, 0xd3, 0x43, 0xdc, 0x90, 0x11, 0x78, 0xf1, 0x7d, 0x2d, 0xa7, 0x6c, 0xba, 0xe0, 0x78, 0x2c, 0x2d, 0x0b,
  0x85, 0xf4, 0x37, 0x96, 0x16, 0xc9, 0xf9, 0x78, 0x62, 0x20, 0x69, 0xa5, 0xb7
]);
pub const SPEC_cdfdddb2a726: BindingSpec = BindingSpec::new(
  ID_cdfdddb2a726,
  BindingKind::Direct,
  ABI_cdfdddb2a726,
  super::layouts_016::Layout_40b2d18e71e9
);
impl Binding for Binding_cdfdddb2a726 {
  const SPEC: BindingSpec = SPEC_cdfdddb2a726;
}

pub struct Binding_4d73f30ad51c;
pub const ID_4d73f30ad51c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentQuickPanel",
  "OpenPanel",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentQuickPanel.OpenPanel(System.UInt32,System.Boolean,System.Boolean)"
);
pub const ABI_4d73f30ad51c: AbiContract = AbiContract::new(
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
  0xb7, 0x27, 0x4e, 0xc9, 0x6d, 0xf8, 0xf6, 0xd8, 0xf3, 0xff, 0x6a, 0xa9, 0x2c, 0xf7, 0xcd, 0x26, 0x9b, 0x0a, 0xd3,
  0x4b, 0x86, 0x15, 0x44, 0x73, 0x47, 0x68, 0x93, 0xd4, 0xa7, 0x33, 0xda, 0xd6
]);
pub const SPEC_4d73f30ad51c: BindingSpec = BindingSpec::new(
  ID_4d73f30ad51c,
  BindingKind::Direct,
  ABI_4d73f30ad51c,
  super::layouts_016::Layout_ca19862d3cfa
);
impl Binding for Binding_4d73f30ad51c {
  const SPEC: BindingSpec = SPEC_4d73f30ad51c;
}

pub struct Binding_b8c55cf5893e;
pub const ID_b8c55cf5893e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentReadyCheck",
  "EndReadyCheck",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentReadyCheck.EndReadyCheck"
);
pub const ABI_b8c55cf5893e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x25, 0x5a, 0x17, 0x50, 0x77, 0x8f, 0x68, 0xe0, 0x71, 0xcb, 0xf6, 0xa5, 0x28, 0xfe, 0x48, 0xd8, 0xfa, 0xec,
  0x0f, 0xa8, 0xee, 0x40, 0x99, 0xcb, 0x4f, 0xbe, 0xa5, 0x57, 0x20, 0xde, 0x5e
]);
pub const SPEC_b8c55cf5893e: BindingSpec = BindingSpec::new(
  ID_b8c55cf5893e,
  BindingKind::Direct,
  ABI_b8c55cf5893e,
  super::layouts_016::Layout_e25fc89ae7f2
);
impl Binding for Binding_b8c55cf5893e {
  const SPEC: BindingSpec = SPEC_b8c55cf5893e;
}

pub struct Binding_41214604c873;
pub const ID_41214604c873: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentReadyCheck",
  "InitiateReadyCheck",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentReadyCheck.InitiateReadyCheck"
);
pub const ABI_41214604c873: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xee, 0x33, 0xd5, 0x35, 0x65, 0xf6, 0x95, 0x09, 0xba, 0xcd, 0xf5, 0xcb, 0x76, 0x34, 0x0c, 0xc7, 0x06, 0x79,
  0xba, 0xce, 0x31, 0xc7, 0x4b, 0xeb, 0xc1, 0x27, 0xe1, 0xe4, 0x0d, 0x82, 0x62
]);
pub const SPEC_41214604c873: BindingSpec = BindingSpec::new(
  ID_41214604c873,
  BindingKind::Direct,
  ABI_41214604c873,
  super::layouts_016::Layout_e25fc89ae7f2
);
impl Binding for Binding_41214604c873 {
  const SPEC: BindingSpec = SPEC_41214604c873;
}

pub struct Binding_44da0091a5ea;
pub const ID_44da0091a5ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeItemContext",
  "AddItemContextMenuEntries",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeItemContext.AddItemContextMenuEntries(System.UInt32,System.Byte,System.Byte*,System.Byte,System.Byte)"
);
pub const ABI_44da0091a5ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x2b, 0x0a, 0x12, 0xfa, 0xae, 0x4e, 0xdf, 0x76, 0x54, 0x7f, 0x57, 0x1b, 0xaf, 0xf4, 0xa3, 0x90, 0x6e, 0x42,
  0xc8, 0x47, 0xd6, 0x5e, 0xa5, 0x51, 0x43, 0x68, 0xc5, 0x0f, 0xec, 0xd9, 0x92
]);
pub const SPEC_44da0091a5ea: BindingSpec = BindingSpec::new(
  ID_44da0091a5ea,
  BindingKind::Direct,
  ABI_44da0091a5ea,
  super::layouts_016::Layout_0a6729d7445d
);
impl Binding for Binding_44da0091a5ea {
  const SPEC: BindingSpec = SPEC_44da0091a5ea;
}

pub struct Binding_ce15371f764f;
pub const ID_ce15371f764f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeMaterialList",
  "OpenByRecipeId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeMaterialList.OpenByRecipeId(System.UInt16,System.UInt32)"
);
pub const ABI_ce15371f764f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0x41, 0x12, 0xb3, 0x1a, 0x8e, 0xcc, 0x46, 0x1c, 0x15, 0x5f, 0x51, 0xbf, 0xf6, 0xb3, 0x34, 0x38, 0xdc, 0x14,
  0xb7, 0xb2, 0x59, 0x3b, 0x79, 0xf9, 0x3f, 0xea, 0xda, 0x3c, 0x67, 0x64, 0xd5
]);
pub const SPEC_ce15371f764f: BindingSpec = BindingSpec::new(
  ID_ce15371f764f,
  BindingKind::Direct,
  ABI_ce15371f764f,
  super::layouts_016::Layout_8e8c08035726
);
impl Binding for Binding_ce15371f764f {
  const SPEC: BindingSpec = SPEC_ce15371f764f;
}

pub struct Binding_31aec965b603;
pub const ID_31aec965b603: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeNote",
  "IsNoteBookDivisionUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeNote.IsNoteBookDivisionUnlocked(System.UInt32,System.Int32)~System.Boolean"
);
pub const ABI_31aec965b603: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x58, 0xc8, 0x4d, 0xdc, 0x18, 0x7f, 0xe3, 0x6e, 0x39, 0x4b, 0xb1, 0x00, 0x9a, 0x41, 0x9a, 0x89, 0x22, 0xfe,
  0x74, 0x0d, 0x27, 0x9f, 0xad, 0xcc, 0x0d, 0xc6, 0x6c, 0x02, 0xc5, 0xaf, 0xd0
]);
pub const SPEC_31aec965b603: BindingSpec = BindingSpec::new(
  ID_31aec965b603,
  BindingKind::Direct,
  ABI_31aec965b603,
  super::layouts_016::Layout_451b1aec951a
);
impl Binding for Binding_31aec965b603 {
  const SPEC: BindingSpec = SPEC_31aec965b603;
}
