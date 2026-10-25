#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_a7ed272c2959;
pub const ID_a7ed272c2959: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "AddData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.AddData(System.IntPtr,System.UInt32)~System.IntPtr"
);
pub const ABI_a7ed272c2959: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xdf, 0x89, 0x8f, 0x52, 0xd7, 0xd7, 0x01, 0x0e, 0xe2, 0x6c, 0x7c, 0x60, 0xbf, 0xaf, 0x29, 0xa0, 0xbb, 0x3d,
  0x00, 0x4b, 0x17, 0x1b, 0x94, 0x80, 0xba, 0xbb, 0xea, 0x3d, 0x45, 0x18, 0x91
]);
pub const SPEC_a7ed272c2959: BindingSpec = BindingSpec::new(
  ID_a7ed272c2959,
  BindingKind::Virtual,
  ABI_a7ed272c2959,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_a7ed272c2959 {
  const SPEC: BindingSpec = SPEC_a7ed272c2959;
}

pub struct Binding_584c8557de3a;
pub const ID_584c8557de3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "ClearListData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.ClearListData"
);
pub const ABI_584c8557de3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0xb3, 0xc5, 0x99, 0xa0, 0xf3, 0x21, 0xa4, 0x08, 0x59, 0x31, 0x4a, 0x7b, 0xd3, 0x2d, 0x2f, 0xe6, 0x8a, 0x87,
  0x56, 0xd5, 0x45, 0xf6, 0xc2, 0xf9, 0x36, 0xad, 0xb2, 0xe3, 0x26, 0xd7, 0xce
]);
pub const SPEC_584c8557de3a: BindingSpec = BindingSpec::new(
  ID_584c8557de3a,
  BindingKind::Virtual,
  ABI_584c8557de3a,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_584c8557de3a {
  const SPEC: BindingSpec = SPEC_584c8557de3a;
}

pub struct Binding_63466b1230ba;
pub const ID_63466b1230ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "EndRequest",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.EndRequest"
);
pub const ABI_63466b1230ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x10, 0x6e, 0x94, 0x4f, 0x0f, 0xa7, 0x2b, 0xfc, 0xc4, 0xa9, 0x6f, 0xc7, 0x1e, 0xde, 0xf1, 0xbc, 0x15, 0xb9,
  0x7a, 0xe2, 0x0a, 0xd9, 0x2e, 0x66, 0x9e, 0x91, 0xb2, 0xc5, 0xf2, 0x00, 0xf1
]);
pub const SPEC_63466b1230ba: BindingSpec = BindingSpec::new(
  ID_63466b1230ba,
  BindingKind::Virtual,
  ABI_63466b1230ba,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_63466b1230ba {
  const SPEC: BindingSpec = SPEC_63466b1230ba;
}

pub struct Binding_b80433b32656;
pub const ID_b80433b32656: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "GetEntryCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.GetEntryCount~System.UInt32"
);
pub const ABI_b80433b32656: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x5c, 0x52, 0x15, 0x17, 0x17, 0x94, 0x5c, 0xc4, 0x0b, 0x77, 0x1b, 0x26, 0x17, 0x84, 0x0d, 0x6c, 0xd3, 0xcc,
  0x90, 0x40, 0x0a, 0xd4, 0xba, 0x0b, 0x25, 0x21, 0x1d, 0x54, 0x02, 0x65, 0x54
]);
pub const SPEC_b80433b32656: BindingSpec = BindingSpec::new(
  ID_b80433b32656,
  BindingKind::Virtual,
  ABI_b80433b32656,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_b80433b32656 {
  const SPEC: BindingSpec = SPEC_b80433b32656;
}

pub struct Binding_b5942c56e51e;
pub const ID_b5942c56e51e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "HandleZoneInitPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.HandleZoneInitPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ZoneInitPacket*)"
);
pub const ABI_b5942c56e51e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x80, 0xce, 0xf1, 0x27, 0x6b, 0x32, 0x86, 0x7b, 0x16, 0x99, 0x73, 0xac, 0x2f, 0x9e, 0x10, 0x3e, 0xca, 0xa5,
  0x40, 0xb5, 0x38, 0x09, 0xd8, 0xad, 0xdb, 0x9e, 0x4b, 0x42, 0xe2, 0xaf, 0x84
]);
pub const SPEC_b5942c56e51e: BindingSpec = BindingSpec::new(
  ID_b5942c56e51e,
  BindingKind::Virtual,
  ABI_b5942c56e51e,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_b5942c56e51e {
  const SPEC: BindingSpec = SPEC_b5942c56e51e;
}

pub struct Binding_b78ef8fffba5;
pub const ID_b78ef8fffba5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyInterface",
  "RequestData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyInterface.RequestData~System.Boolean"
);
pub const ABI_b78ef8fffba5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xa5, 0x08, 0x9f, 0x29, 0xda, 0xc5, 0x2e, 0xfe, 0xed, 0x41, 0x0b, 0xf4, 0xe0, 0xdb, 0xdf, 0x8c, 0x3a, 0xbd,
  0x5d, 0x4d, 0xd6, 0x46, 0xc7, 0xd4, 0x91, 0x6a, 0x74, 0xa9, 0x1b, 0x76, 0xab
]);
pub const SPEC_b78ef8fffba5: BindingSpec = BindingSpec::new(
  ID_b78ef8fffba5,
  BindingKind::Virtual,
  ABI_b78ef8fffba5,
  super::layouts_017::Layout_777cd9387c69
);
impl Binding for Binding_b78ef8fffba5 {
  const SPEC: BindingSpec = SPEC_b78ef8fffba5;
}

pub struct Binding_e8699af14b2e;
pub const ID_e8699af14b2e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyLetter",
  "DeleteLetter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyLetter.DeleteLetter(System.UInt32)~System.Boolean"
);
pub const ABI_e8699af14b2e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xc5, 0x92, 0xa2, 0x65, 0xe2, 0x57, 0x8b, 0x12, 0x05, 0x0b, 0xd5, 0x6a, 0xe7, 0x0b, 0x7b, 0x00, 0x99, 0x70,
  0xea, 0x50, 0xb9, 0xa3, 0x66, 0x15, 0x12, 0x16, 0xa4, 0xb9, 0x8a, 0xdb, 0xff
]);
pub const SPEC_e8699af14b2e: BindingSpec = BindingSpec::new(
  ID_e8699af14b2e,
  BindingKind::Direct,
  ABI_e8699af14b2e,
  super::layouts_017::Layout_6e04871e3ad1
);
impl Binding for Binding_e8699af14b2e {
  const SPEC: BindingSpec = SPEC_e8699af14b2e;
}

pub struct Binding_b0fedd95d5df;
pub const ID_b0fedd95d5df: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyLetter",
  "RequestRewardDelivery",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyLetter.RequestRewardDelivery~System.Boolean"
);
pub const ABI_b0fedd95d5df: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0xd3, 0xe1, 0xd0, 0x66, 0x10, 0x80, 0x68, 0xde, 0x04, 0x15, 0x31, 0x6d, 0xfe, 0xc2, 0x73, 0xb1, 0x0c, 0xd9,
  0xa9, 0x46, 0x66, 0x61, 0xa4, 0xee, 0xcf, 0x83, 0x5d, 0x63, 0x98, 0x78, 0x69
]);
pub const SPEC_b0fedd95d5df: BindingSpec = BindingSpec::new(
  ID_b0fedd95d5df,
  BindingKind::Direct,
  ABI_b0fedd95d5df,
  super::layouts_017::Layout_6e04871e3ad1
);
impl Binding for Binding_b0fedd95d5df {
  const SPEC: BindingSpec = SPEC_b0fedd95d5df;
}

pub struct Binding_67c0b52865ca;
pub const ID_67c0b52865ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyLetter",
  "TakeAttachments",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyLetter.TakeAttachments(System.UInt32,System.Int32)~System.Boolean"
);
pub const ABI_67c0b52865ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xec, 0xe3, 0x74, 0x2c, 0x6a, 0x6e, 0x57, 0xc1, 0xd6, 0xd9, 0xde, 0x3c, 0xbe, 0xce, 0x80, 0x78, 0xb3, 0x51,
  0xc2, 0x34, 0x46, 0x94, 0x4c, 0x2c, 0x0f, 0x50, 0xfe, 0xa4, 0x57, 0xe9, 0xb7
]);
pub const SPEC_67c0b52865ca: BindingSpec = BindingSpec::new(
  ID_67c0b52865ca,
  BindingKind::Direct,
  ABI_67c0b52865ca,
  super::layouts_017::Layout_6e04871e3ad1
);
impl Binding for Binding_67c0b52865ca {
  const SPEC: BindingSpec = SPEC_67c0b52865ca;
}

pub struct Binding_adf7c8570981;
pub const ID_adf7c8570981: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyLinkshell",
  "GetLinkshellInfo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyLinkshell.GetLinkshellInfo(System.UInt32)~FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyLinkshell.Entry*"
);
pub const ABI_adf7c8570981: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x34, 0xfe, 0x81, 0x17, 0xfd, 0x52, 0xb2, 0xa1, 0x39, 0x7a, 0xe0, 0x88, 0x4e, 0xc0, 0x6a, 0x95, 0x7a, 0x85,
  0x6c, 0x9c, 0x4d, 0xb0, 0xdf, 0xc7, 0xbe, 0x0b, 0x66, 0xf7, 0x70, 0xa3, 0xd6
]);
pub const SPEC_adf7c8570981: BindingSpec = BindingSpec::new(
  ID_adf7c8570981,
  BindingKind::Direct,
  ABI_adf7c8570981,
  super::layouts_017::Layout_1a5ff992460a
);
impl Binding for Binding_adf7c8570981 {
  const SPEC: BindingSpec = SPEC_adf7c8570981;
}

pub struct Binding_5e409dca667d;
pub const ID_5e409dca667d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyNoviceNetwork",
  "Leave",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyNoviceNetwork.Leave"
);
pub const ABI_5e409dca667d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0xa7, 0x8e, 0xc0, 0xfb, 0x9c, 0x0c, 0xd6, 0x7a, 0xe3, 0x0f, 0x46, 0xc2, 0x5f, 0xa1, 0xda, 0x67, 0x49, 0x96,
  0xd1, 0xe3, 0xcb, 0x3b, 0xc7, 0x6f, 0x05, 0x2f, 0x0e, 0x66, 0x5e, 0xaa, 0x29
]);
pub const SPEC_5e409dca667d: BindingSpec = BindingSpec::new(
  ID_5e409dca667d,
  BindingKind::Direct,
  ABI_5e409dca667d,
  super::layouts_017::Layout_2804bd8cb625
);
impl Binding for Binding_5e409dca667d {
  const SPEC: BindingSpec = SPEC_5e409dca667d;
}

pub struct Binding_d2d46973bc60;
pub const ID_d2d46973bc60: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyNoviceNetwork",
  "SendJoinRequest",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyNoviceNetwork.SendJoinRequest"
);
pub const ABI_d2d46973bc60: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0xdc, 0x73, 0x59, 0xe4, 0x15, 0x2e, 0x2c, 0x9d, 0x15, 0xcb, 0x7c, 0xf2, 0xf6, 0xf0, 0xee, 0xc7, 0x97, 0x38,
  0x1e, 0x6a, 0xe8, 0xfe, 0x1a, 0x47, 0xc4, 0x69, 0x1a, 0xa4, 0x47, 0x50, 0x2a
]);
pub const SPEC_d2d46973bc60: BindingSpec = BindingSpec::new(
  ID_d2d46973bc60,
  BindingKind::Direct,
  ABI_d2d46973bc60,
  super::layouts_017::Layout_2804bd8cb625
);
impl Binding for Binding_d2d46973bc60 {
  const SPEC: BindingSpec = SPEC_d2d46973bc60;
}

pub struct Binding_d6671dcd9442;
pub const ID_d6671dcd9442: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPageInterface",
  "AddPage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPageInterface.AddPage(System.IntPtr)"
);
pub const ABI_d6671dcd9442: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0xd7, 0x98, 0x00, 0xd7, 0x7c, 0xde, 0x1e, 0xaf, 0x52, 0x80, 0x5f, 0xd3, 0xc4, 0x84, 0x7a, 0x07, 0x70, 0x3c,
  0x70, 0x96, 0xc6, 0xdd, 0xb2, 0x0b, 0xfa, 0x7f, 0x3f, 0x98, 0x7d, 0x65, 0xc6
]);
pub const SPEC_d6671dcd9442: BindingSpec = BindingSpec::new(
  ID_d6671dcd9442,
  BindingKind::Virtual,
  ABI_d6671dcd9442,
  super::layouts_017::Layout_ac0abe97fa88
);
impl Binding for Binding_d6671dcd9442 {
  const SPEC: BindingSpec = SPEC_d6671dcd9442;
}

pub struct Binding_a764c50e08d9;
pub const ID_a764c50e08d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyInvite",
  "InviteToPartyContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyInvite.InviteToPartyContentId(System.UInt64,System.UInt16)~System.Boolean"
);
pub const ABI_a764c50e08d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0x53, 0x01, 0x0e, 0xbb, 0x3a, 0x0f, 0x5e, 0x93, 0xf7, 0x86, 0xee, 0x04, 0x97, 0xdd, 0x88, 0x15, 0x66, 0x90,
  0xd0, 0x77, 0x50, 0x32, 0x53, 0x6a, 0xd1, 0xa7, 0xdf, 0xf9, 0x6f, 0xef, 0x29
]);
pub const SPEC_a764c50e08d9: BindingSpec = BindingSpec::new(
  ID_a764c50e08d9,
  BindingKind::Direct,
  ABI_a764c50e08d9,
  super::layouts_017::Layout_4d7cd63f391d
);
impl Binding for Binding_a764c50e08d9 {
  const SPEC: BindingSpec = SPEC_a764c50e08d9;
}

pub struct Binding_ce7aebed5f0f;
pub const ID_ce7aebed5f0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyInvite",
  "InviteToPartyInInstanceByContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyInvite.InviteToPartyInInstanceByContentId(System.UInt64)~System.Boolean"
);
pub const ABI_ce7aebed5f0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0xa1, 0xf9, 0xc1, 0xd0, 0x65, 0x23, 0xd6, 0xa6, 0x9e, 0xb3, 0x26, 0xaa, 0xcc, 0xe2, 0xf3, 0x5f, 0x0b, 0xd6,
  0x60, 0x78, 0x00, 0x7c, 0xf0, 0x11, 0xdb, 0xe3, 0x4c, 0x57, 0x3e, 0xdc, 0xe1
]);
pub const SPEC_ce7aebed5f0f: BindingSpec = BindingSpec::new(
  ID_ce7aebed5f0f,
  BindingKind::Direct,
  ABI_ce7aebed5f0f,
  super::layouts_017::Layout_4d7cd63f391d
);
impl Binding for Binding_ce7aebed5f0f {
  const SPEC: BindingSpec = SPEC_ce7aebed5f0f;
}

pub struct Binding_ba6abaadfd3d;
pub const ID_ba6abaadfd3d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyInvite",
  "InviteToPartyInInstanceByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyInvite.InviteToPartyInInstanceByEntityId(System.UInt32)~System.Boolean"
);
pub const ABI_ba6abaadfd3d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x18, 0xbd, 0x92, 0x08, 0x54, 0x79, 0xf2, 0x0d, 0xe8, 0xf5, 0x16, 0x15, 0xe4, 0xc5, 0xfb, 0x93, 0xf0, 0x00,
  0xb1, 0x0b, 0xd8, 0x78, 0xc3, 0xa6, 0xe0, 0x92, 0x19, 0xdd, 0xb3, 0x61, 0xe5
]);
pub const SPEC_ba6abaadfd3d: BindingSpec = BindingSpec::new(
  ID_ba6abaadfd3d,
  BindingKind::Direct,
  ABI_ba6abaadfd3d,
  super::layouts_017::Layout_4d7cd63f391d
);
impl Binding for Binding_ba6abaadfd3d {
  const SPEC: BindingSpec = SPEC_ba6abaadfd3d;
}

pub struct Binding_aed937337e36;
pub const ID_aed937337e36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyMember",
  "ChangeOrder",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyMember.ChangeOrder(System.Int32,System.Int32,System.Boolean)"
);
pub const ABI_aed937337e36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x9a, 0xbe, 0x25, 0x33, 0xb5, 0x0a, 0xf1, 0xae, 0xad, 0x48, 0x30, 0xae, 0x35, 0x7b, 0xa6, 0xd3, 0xbb, 0xa0,
  0x61, 0xcc, 0x07, 0xd7, 0x36, 0x3b, 0x07, 0xac, 0x55, 0xe3, 0xa6, 0xd9, 0xed
]);
pub const SPEC_aed937337e36: BindingSpec = BindingSpec::new(
  ID_aed937337e36,
  BindingKind::Direct,
  ABI_aed937337e36,
  super::layouts_017::Layout_3450eae195eb
);
impl Binding for Binding_aed937337e36 {
  const SPEC: BindingSpec = SPEC_aed937337e36;
}

pub struct Binding_c38016b435bb;
pub const ID_c38016b435bb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyMember",
  "DisbandParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyMember.DisbandParty~System.Boolean"
);
pub const ABI_c38016b435bb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0xe0, 0x6d, 0xb0, 0x49, 0x87, 0xe5, 0x48, 0x3e, 0x9e, 0x26, 0xa6, 0xc8, 0x79, 0x3e, 0x77, 0xb0, 0x7b, 0xa2,
  0x0e, 0xee, 0x0c, 0x8e, 0x8a, 0xdd, 0xb1, 0x2b, 0x07, 0xb3, 0x1d, 0x05, 0xf2
]);
pub const SPEC_c38016b435bb: BindingSpec = BindingSpec::new(
  ID_c38016b435bb,
  BindingKind::Direct,
  ABI_c38016b435bb,
  super::layouts_017::Layout_3450eae195eb
);
impl Binding for Binding_c38016b435bb {
  const SPEC: BindingSpec = SPEC_c38016b435bb;
}

pub struct Binding_67c2402a1fdd;
pub const ID_67c2402a1fdd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyPartyMember",
  "LeaveParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyPartyMember.LeaveParty~System.Boolean"
);
pub const ABI_67c2402a1fdd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x5c, 0x36, 0xca, 0xf8, 0xdc, 0x94, 0x28, 0x41, 0x2f, 0xf2, 0xd0, 0x2a, 0x8a, 0xc3, 0xa7, 0x89, 0x65, 0x0a,
  0xa7, 0x3f, 0x07, 0xfe, 0x59, 0xf0, 0x04, 0x08, 0x76, 0x34, 0x27, 0x6c, 0xa1
]);
pub const SPEC_67c2402a1fdd: BindingSpec = BindingSpec::new(
  ID_67c2402a1fdd,
  BindingKind::Direct,
  ABI_67c2402a1fdd,
  super::layouts_017::Layout_3450eae195eb
);
impl Binding for Binding_67c2402a1fdd {
  const SPEC: BindingSpec = SPEC_67c2402a1fdd;
}

pub struct Binding_59c4383461d8;
pub const ID_59c4383461d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "AddEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.AddEntry(FFXIVClientStructs.FFXIV.Client.UI.ListPanel.ListPanelEntry*)"
);
pub const ABI_59c4383461d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x5c, 0x96, 0x36, 0xaa, 0x52, 0xab, 0x44, 0x22, 0xf9, 0xce, 0x88, 0xfb, 0x28, 0xe7, 0x85, 0xe4, 0xfe, 0xc8,
  0x90, 0x3c, 0xcc, 0x98, 0xd2, 0xc3, 0x2b, 0x29, 0xad, 0x72, 0x29, 0x1b, 0x77
]);
pub const SPEC_59c4383461d8: BindingSpec = BindingSpec::new(
  ID_59c4383461d8,
  BindingKind::Direct,
  ABI_59c4383461d8,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_59c4383461d8 {
  const SPEC: BindingSpec = SPEC_59c4383461d8;
}

pub struct Binding_b43a57266097;
pub const ID_b43a57266097: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "AddNode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.AddNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,System.UInt16,System.UInt32,System.UInt16)"
);
pub const ABI_b43a57266097: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0x19, 0xdd, 0xe5, 0xd9, 0x15, 0x18, 0x1b, 0xf8, 0x16, 0xa2, 0xe3, 0x9d, 0xd4, 0xa1, 0x7d, 0x5b, 0x6e, 0x79,
  0x3a, 0x76, 0x8d, 0xc3, 0x8f, 0x33, 0x29, 0x90, 0x4a, 0x22, 0x44, 0x13, 0xfa
]);
pub const SPEC_b43a57266097: BindingSpec = BindingSpec::new(
  ID_b43a57266097,
  BindingKind::Direct,
  ABI_b43a57266097,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_b43a57266097 {
  const SPEC: BindingSpec = SPEC_b43a57266097;
}

pub struct Binding_8fb575eeb073;
pub const ID_8fb575eeb073: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.Clear"
);
pub const ABI_8fb575eeb073: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x96, 0xb5, 0x48, 0x30, 0x75, 0xad, 0x64, 0x61, 0x2c, 0x9a, 0x26, 0x34, 0xb0, 0x01, 0x72, 0xf8, 0x78, 0x6e,
  0x65, 0xbe, 0xc1, 0x03, 0x27, 0x71, 0x64, 0x23, 0x83, 0xf3, 0x4a, 0xe2, 0x08
]);
pub const SPEC_8fb575eeb073: BindingSpec = BindingSpec::new(
  ID_8fb575eeb073,
  BindingKind::Direct,
  ABI_8fb575eeb073,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_8fb575eeb073 {
  const SPEC: BindingSpec = SPEC_8fb575eeb073;
}

pub struct Binding_30716933a754;
pub const ID_30716933a754: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.Ctor~FFXIVClientStructs.FFXIV.Client.UI.ListPanel*"
);
pub const ABI_30716933a754: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x9a, 0xf1, 0x9d, 0x7a, 0x31, 0xbb, 0x5c, 0xed, 0xff, 0xf9, 0xb6, 0x7c, 0x53, 0x92, 0xfd, 0xa1, 0xf4, 0xe4,
  0x35, 0xb1, 0x72, 0x39, 0x3c, 0x8d, 0xb4, 0x3a, 0xe0, 0x10, 0x94, 0x06, 0x0b
]);
pub const SPEC_30716933a754: BindingSpec = BindingSpec::new(
  ID_30716933a754,
  BindingKind::Direct,
  ABI_30716933a754,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_30716933a754 {
  const SPEC: BindingSpec = SPEC_30716933a754;
}

pub struct Binding_7a44a9f751fe;
pub const ID_7a44a9f751fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.ListPanel*"
);
pub const ABI_7a44a9f751fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x77, 0xc7, 0xc6, 0x51, 0xbc, 0xd0, 0x33, 0xcd, 0x55, 0x62, 0x54, 0x1e, 0xfd, 0x3f, 0x8b, 0x22, 0xe5, 0x6e,
  0x81, 0x11, 0x7d, 0xd5, 0xa0, 0xef, 0x82, 0x67, 0x48, 0xc2, 0x51, 0x6f, 0x5c
]);
pub const SPEC_7a44a9f751fe: BindingSpec = BindingSpec::new(
  ID_7a44a9f751fe,
  BindingKind::Virtual,
  ABI_7a44a9f751fe,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_7a44a9f751fe {
  const SPEC: BindingSpec = SPEC_7a44a9f751fe;
}

pub struct Binding_3aa68c0f92cc;
pub const ID_3aa68c0f92cc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ListPanel",
  "UpdateLayout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.ListPanel.UpdateLayout"
);
pub const ABI_3aa68c0f92cc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x32, 0x62, 0x08, 0x23, 0x67, 0x12, 0x4f, 0x86, 0x6c, 0x94, 0xa5, 0x7d, 0xf6, 0xc4, 0x68, 0x70, 0x88, 0x19,
  0xc8, 0xd2, 0x1c, 0x51, 0xc5, 0x92, 0x21, 0x79, 0x92, 0xc1, 0xa6, 0x64, 0x30
]);
pub const SPEC_3aa68c0f92cc: BindingSpec = BindingSpec::new(
  ID_3aa68c0f92cc,
  BindingKind::Direct,
  ABI_3aa68c0f92cc,
  super::layouts_017::Layout_8301c42f784d
);
impl Binding for Binding_3aa68c0f92cc {
  const SPEC: BindingSpec = SPEC_3aa68c0f92cc;
}

pub struct Binding_d3bfe61a77de;
pub const ID_d3bfe61a77de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "LogViewer",
  "HandleLinkClick",
  "M:FFXIVClientStructs.FFXIV.Client.UI.LogViewer.HandleLinkClick(FFXIVClientStructs.FFXIV.Component.GUI.LinkData*)"
);
pub const ABI_d3bfe61a77de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x51, 0x87, 0x16, 0xb0, 0xfb, 0x9e, 0xc3, 0xba, 0x73, 0x51, 0x24, 0x1c, 0xf3, 0x3f, 0x8a, 0xff, 0x10, 0xcf,
  0xa0, 0x55, 0xbd, 0x21, 0x27, 0xe8, 0x1d, 0xc3, 0x11, 0x1c, 0x73, 0x01, 0x05
]);
pub const SPEC_d3bfe61a77de: BindingSpec = BindingSpec::new(
  ID_d3bfe61a77de,
  BindingKind::Direct,
  ABI_d3bfe61a77de,
  super::layouts_017::Layout_05e3c9ae793b
);
impl Binding for Binding_d3bfe61a77de {
  const SPEC: BindingSpec = SPEC_d3bfe61a77de;
}

pub struct Binding_ac9cbdb3deb8;
pub const ID_ac9cbdb3deb8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AchievementListModule",
  "AddToWatchlist",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule.AddToWatchlist(System.UInt16)~System.Boolean"
);
pub const ABI_ac9cbdb3deb8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x01, 0x1b, 0xb3, 0xac, 0xfc, 0x85, 0xf2, 0x3e, 0x8b, 0xd7, 0x39, 0x8d, 0x9b, 0x16, 0x2c, 0x41, 0x1b, 0x0f,
  0x22, 0x98, 0x10, 0x34, 0xd9, 0x73, 0xe4, 0xf2, 0xd1, 0x1b, 0xf7, 0xfe, 0x00
]);
pub const SPEC_ac9cbdb3deb8: BindingSpec = BindingSpec::new(
  ID_ac9cbdb3deb8,
  BindingKind::Direct,
  ABI_ac9cbdb3deb8,
  super::layouts_017::Layout_c4845524906e
);
impl Binding for Binding_ac9cbdb3deb8 {
  const SPEC: BindingSpec = SPEC_ac9cbdb3deb8;
}

pub struct Binding_1db63c4b7d31;
pub const ID_1db63c4b7d31: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AchievementListModule",
  "IsOnWatchlist",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule.IsOnWatchlist(System.UInt16)~System.Boolean"
);
pub const ABI_1db63c4b7d31: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x08, 0xee, 0x6b, 0x4e, 0x5e, 0x67, 0x4b, 0x3f, 0x04, 0xde, 0x6f, 0x62, 0x63, 0xf4, 0x85, 0x1b, 0xa1, 0x13,
  0x04, 0x78, 0x9c, 0x16, 0x25, 0x56, 0xaf, 0x0f, 0xfc, 0xa7, 0x93, 0x6b, 0x9d
]);
pub const SPEC_1db63c4b7d31: BindingSpec = BindingSpec::new(
  ID_1db63c4b7d31,
  BindingKind::Direct,
  ABI_1db63c4b7d31,
  super::layouts_017::Layout_c4845524906e
);
impl Binding for Binding_1db63c4b7d31 {
  const SPEC: BindingSpec = SPEC_1db63c4b7d31;
}

pub struct Binding_00c6dd596dd4;
pub const ID_00c6dd596dd4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AchievementListModule",
  "IsWatchlistFull",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule.IsWatchlistFull~System.Boolean"
);
pub const ABI_00c6dd596dd4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0x4e, 0xa2, 0xfa, 0x4c, 0xd7, 0x45, 0x00, 0x74, 0xcb, 0x6a, 0x75, 0xc1, 0xc0, 0x50, 0x9c, 0xb3, 0xe2, 0x37,
  0x9f, 0x01, 0x1d, 0x98, 0x78, 0x93, 0x15, 0x41, 0xc7, 0x50, 0xca, 0x4e, 0x06
]);
pub const SPEC_00c6dd596dd4: BindingSpec = BindingSpec::new(
  ID_00c6dd596dd4,
  BindingKind::Direct,
  ABI_00c6dd596dd4,
  super::layouts_017::Layout_c4845524906e
);
impl Binding for Binding_00c6dd596dd4 {
  const SPEC: BindingSpec = SPEC_00c6dd596dd4;
}

pub struct Binding_5bff1ffb94e9;
pub const ID_5bff1ffb94e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AchievementListModule",
  "RemoveFromWatchlist",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule.RemoveFromWatchlist(System.UInt16)~System.Boolean"
);
pub const ABI_5bff1ffb94e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xff, 0x9d, 0xae, 0x63, 0x0d, 0x6a, 0xd6, 0x2f, 0x49, 0x67, 0x08, 0x00, 0x00, 0x39, 0x4c, 0x45, 0xd6, 0x77,
  0xba, 0xd1, 0x1e, 0x2b, 0xc5, 0xb7, 0x35, 0x8d, 0x3f, 0xa4, 0xd7, 0xa6, 0x4a
]);
pub const SPEC_5bff1ffb94e9: BindingSpec = BindingSpec::new(
  ID_5bff1ffb94e9,
  BindingKind::Direct,
  ABI_5bff1ffb94e9,
  super::layouts_017::Layout_c4845524906e
);
impl Binding for Binding_5bff1ffb94e9 {
  const SPEC: BindingSpec = SPEC_5bff1ffb94e9;
}

pub struct Binding_c24f07cb1e83;
pub const ID_c24f07cb1e83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AchievementListModule",
  "UpdateWatchlistCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule.UpdateWatchlistCount"
);
pub const ABI_c24f07cb1e83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0x57, 0x17, 0x9a, 0x5a, 0xec, 0x8a, 0xc8, 0x8e, 0x3d, 0x71, 0x92, 0x01, 0xfb, 0xa3, 0xaa, 0x5c, 0xd9, 0x64,
  0x8a, 0xb1, 0x9e, 0x1a, 0x24, 0x84, 0xe9, 0x94, 0xe4, 0x6b, 0xcd, 0xab, 0x91
]);
pub const SPEC_c24f07cb1e83: BindingSpec = BindingSpec::new(
  ID_c24f07cb1e83,
  BindingKind::Direct,
  ABI_c24f07cb1e83,
  super::layouts_017::Layout_c4845524906e
);
impl Binding for Binding_c24f07cb1e83 {
  const SPEC: BindingSpec = SPEC_c24f07cb1e83;
}

pub struct Binding_a8c399e76535;
pub const ID_a8c399e76535: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AcquaintanceModule",
  "ClearTellHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AcquaintanceModule.ClearTellHistory(System.Boolean)"
);
pub const ABI_a8c399e76535: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xea, 0xd8, 0xe5, 0xae, 0xf8, 0x43, 0xaf, 0x8f, 0x24, 0x3a, 0xb4, 0x4d, 0x45, 0x38, 0xc6, 0xb6, 0xf9, 0xb8,
  0x9d, 0x04, 0x82, 0x75, 0xaa, 0x9f, 0xb2, 0xf1, 0xde, 0x02, 0x4d, 0x6b, 0x5c
]);
pub const SPEC_a8c399e76535: BindingSpec = BindingSpec::new(
  ID_a8c399e76535,
  BindingKind::Direct,
  ABI_a8c399e76535,
  super::layouts_017::Layout_ed50468e051f
);
impl Binding for Binding_a8c399e76535 {
  const SPEC: BindingSpec = SPEC_a8c399e76535;
}

pub struct Binding_e340f4e8e237;
pub const ID_e340f4e8e237: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AcquaintanceModule",
  "GetTellHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AcquaintanceModule.GetTellHistory(System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Misc.AcquaintanceModule.Acquaintance*"
);
pub const ABI_e340f4e8e237: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x52, 0x2c, 0x1e, 0x0a, 0xfd, 0xa6, 0x40, 0xb3, 0x47, 0x71, 0x00, 0x2c, 0x5e, 0x6d, 0x4f, 0x1c, 0x98, 0x7f,
  0x0d, 0xa3, 0x97, 0x6c, 0x77, 0xa4, 0x17, 0x87, 0xda, 0xdb, 0x84, 0x8d, 0x1d
]);
pub const SPEC_e340f4e8e237: BindingSpec = BindingSpec::new(
  ID_e340f4e8e237,
  BindingKind::Direct,
  ABI_e340f4e8e237,
  super::layouts_017::Layout_ed50468e051f
);
impl Binding for Binding_e340f4e8e237 {
  const SPEC: BindingSpec = SPEC_e340f4e8e237;
}

pub struct Binding_71c8959d89ea;
pub const ID_71c8959d89ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "ApplyHudLayout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.ApplyHudLayout"
);
pub const ABI_71c8959d89ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x17, 0x5c, 0x7c, 0xe2, 0x55, 0x5b, 0x2c, 0x26, 0xa1, 0x4b, 0xb2, 0x25, 0x10, 0x51, 0x91, 0x3c, 0x75, 0xc3,
  0x16, 0x77, 0x75, 0x98, 0xc6, 0xcd, 0x98, 0x9c, 0x20, 0xb8, 0x26, 0xaf, 0x16
]);
pub const SPEC_71c8959d89ea: BindingSpec = BindingSpec::new(
  ID_71c8959d89ea,
  BindingKind::Direct,
  ABI_71c8959d89ea,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_71c8959d89ea {
  const SPEC: BindingSpec = SPEC_71c8959d89ea;
}

pub struct Binding_7dbb39db3e7d;
pub const ID_7dbb39db3e7d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "ChangeHudLayout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.ChangeHudLayout(System.UInt32,System.Boolean,System.Boolean)"
);
pub const ABI_7dbb39db3e7d: AbiContract = AbiContract::new(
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
  0x86, 0xe0, 0x1b, 0xa7, 0x5e, 0x56, 0x26, 0x25, 0x5a, 0x31, 0x3d, 0x36, 0x68, 0x1d, 0x49, 0x03, 0xc2, 0x92, 0x67,
  0x99, 0xb8, 0xec, 0x78, 0x63, 0xab, 0x69, 0x49, 0x9f, 0x92, 0xe6, 0x7a, 0xb6
]);
pub const SPEC_7dbb39db3e7d: BindingSpec = BindingSpec::new(
  ID_7dbb39db3e7d,
  BindingKind::Direct,
  ABI_7dbb39db3e7d,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_7dbb39db3e7d {
  const SPEC: BindingSpec = SPEC_7dbb39db3e7d;
}

pub struct Binding_95de1a8a6e06;
pub const ID_95de1a8a6e06: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "ContainsDataSet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.ContainsDataSet(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_95de1a8a6e06: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x6a, 0x87, 0xd4, 0xec, 0x61, 0x49, 0x31, 0x1f, 0xea, 0xfa, 0x99, 0x3f, 0xdd, 0xee, 0xae, 0xd7, 0x0a, 0x99,
  0x10, 0x82, 0x94, 0xbc, 0x65, 0xfd, 0x69, 0x9b, 0x84, 0x2f, 0xa7, 0xde, 0x19
]);
pub const SPEC_95de1a8a6e06: BindingSpec = BindingSpec::new(
  ID_95de1a8a6e06,
  BindingKind::Direct,
  ABI_95de1a8a6e06,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_95de1a8a6e06 {
  const SPEC: BindingSpec = SPEC_95de1a8a6e06;
}

pub struct Binding_298ff2a1f792;
pub const ID_298ff2a1f792: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "GetOrCreateDataSet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.GetOrCreateDataSet(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfigDataSet*"
);
pub const ABI_298ff2a1f792: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0xbb, 0xbc, 0x67, 0xda, 0x2e, 0xf6, 0x1f, 0xc8, 0x98, 0x89, 0x99, 0xde, 0x36, 0xf2, 0xeb, 0x98, 0xf0, 0xfd,
  0x4a, 0x26, 0x48, 0x9b, 0xb4, 0xf9, 0x4a, 0x6f, 0x84, 0xc5, 0xb5, 0xaf, 0x90
]);
pub const SPEC_298ff2a1f792: BindingSpec = BindingSpec::new(
  ID_298ff2a1f792,
  BindingKind::Direct,
  ABI_298ff2a1f792,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_298ff2a1f792 {
  const SPEC: BindingSpec = SPEC_298ff2a1f792;
}

pub struct Binding_418496653888;
pub const ID_418496653888: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "SwitchToDataSet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.SwitchToDataSet(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_418496653888: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0x04, 0x08, 0xb9, 0xa5, 0x6e, 0x8a, 0xa4, 0xbb, 0xce, 0xe3, 0xbf, 0x5d, 0xd2, 0xa6, 0xae, 0x0b, 0x72, 0x95,
  0x3e, 0xc6, 0xa1, 0x25, 0x72, 0xfe, 0xb3, 0x25, 0x16, 0x1e, 0xa9, 0xc5, 0x74
]);
pub const SPEC_418496653888: BindingSpec = BindingSpec::new(
  ID_418496653888,
  BindingKind::Direct,
  ABI_418496653888,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_418496653888 {
  const SPEC: BindingSpec = SPEC_418496653888;
}

pub struct Binding_e2ce65b7163a;
pub const ID_e2ce65b7163a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AddonConfig",
  "SwitchToDefaultSet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig.SwitchToDefaultSet"
);
pub const ABI_e2ce65b7163a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0xfa, 0xac, 0x62, 0x5c, 0x18, 0x13, 0xb4, 0x23, 0xef, 0xcb, 0xe6, 0xbb, 0xd4, 0xaf, 0xbe, 0xc3, 0xb1, 0x6d,
  0x01, 0xfb, 0xa2, 0xb9, 0x06, 0x18, 0x8b, 0x32, 0x9b, 0xa5, 0x7e, 0x84, 0x04
]);
pub const SPEC_e2ce65b7163a: BindingSpec = BindingSpec::new(
  ID_e2ce65b7163a,
  BindingKind::Direct,
  ABI_e2ce65b7163a,
  super::layouts_017::Layout_3d3865f131f3
);
impl Binding for Binding_e2ce65b7163a {
  const SPEC: BindingSpec = SPEC_e2ce65b7163a;
}

pub struct Binding_38adbe46bf0b;
pub const ID_38adbe46bf0b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AozNoteModule",
  "HasActiveSetCustomName",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AozNoteModule.HasActiveSetCustomName(System.Int32)~System.Boolean"
);
pub const ABI_38adbe46bf0b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0x8b, 0x32, 0x80, 0x12, 0x3a, 0xf1, 0x8e, 0x9f, 0x37, 0xfe, 0xd4, 0x41, 0x26, 0x16, 0xb1, 0xac, 0xda, 0xd7,
  0x7e, 0x5f, 0x04, 0xb1, 0xaf, 0x59, 0xcc, 0xd1, 0xe6, 0x65, 0xb0, 0x75, 0x42
]);
pub const SPEC_38adbe46bf0b: BindingSpec = BindingSpec::new(
  ID_38adbe46bf0b,
  BindingKind::Direct,
  ABI_38adbe46bf0b,
  super::layouts_017::Layout_30d2c57778d1
);
impl Binding for Binding_38adbe46bf0b {
  const SPEC: BindingSpec = SPEC_38adbe46bf0b;
}

pub struct Binding_03a17525a68f;
pub const ID_03a17525a68f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AozNoteModule",
  "LoadActiveSetHotBars",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AozNoteModule.LoadActiveSetHotBars(System.Int32)"
);
pub const ABI_03a17525a68f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xbe, 0x3f, 0xf7, 0x8a, 0xd7, 0x0a, 0x15, 0xee, 0x1f, 0x6a, 0x01, 0xc1, 0x57, 0xe7, 0x6d, 0x74, 0x97, 0x17,
  0x84, 0x36, 0xbe, 0x5b, 0x2e, 0xf7, 0xaa, 0x23, 0xe9, 0x4e, 0xf7, 0x66, 0xcf
]);
pub const SPEC_03a17525a68f: BindingSpec = BindingSpec::new(
  ID_03a17525a68f,
  BindingKind::Direct,
  ABI_03a17525a68f,
  super::layouts_017::Layout_30d2c57778d1
);
impl Binding for Binding_03a17525a68f {
  const SPEC: BindingSpec = SPEC_03a17525a68f;
}

pub struct Binding_8f06d8cf9a37;
pub const ID_8f06d8cf9a37: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "AozNoteModule",
  "SaveActiveSetHotBars",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.AozNoteModule.SaveActiveSetHotBars(System.Int32)"
);
pub const ABI_8f06d8cf9a37: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xea, 0xad, 0x6c, 0x41, 0x62, 0xcf, 0xba, 0x26, 0x4b, 0x4e, 0x71, 0x43, 0x38, 0xfa, 0xb1, 0x11, 0x30, 0x99,
  0xfe, 0x69, 0xa6, 0x3e, 0x28, 0xa3, 0x2a, 0x0b, 0x97, 0x23, 0xf5, 0x00, 0x15
]);
pub const SPEC_8f06d8cf9a37: BindingSpec = BindingSpec::new(
  ID_8f06d8cf9a37,
  BindingKind::Direct,
  ABI_8f06d8cf9a37,
  super::layouts_017::Layout_30d2c57778d1
);
impl Binding for Binding_8f06d8cf9a37 {
  const SPEC: BindingSpec = SPEC_8f06d8cf9a37;
}

pub struct Binding_212567703540;
pub const ID_212567703540: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerData_ApplyBannerModuleEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerData_ApplyBannerModuleEntry(FFXIVClientStructs.FFXIV.Client.Game.UI.BannerData*,FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*)"
);
pub const ABI_212567703540: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0x36, 0x7d, 0x6e, 0x5f, 0x67, 0xaa, 0x4e, 0x6f, 0x12, 0xb9, 0x39, 0x6b, 0x67, 0x4c, 0x32, 0x38, 0xec, 0xe9,
  0x8d, 0x02, 0xb7, 0xce, 0xc1, 0xf4, 0x60, 0x51, 0x5f, 0x09, 0x66, 0x34, 0x42
]);
pub const SPEC_212567703540: BindingSpec = BindingSpec::new(
  ID_212567703540,
  BindingKind::Direct,
  ABI_212567703540,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_212567703540 {
  const SPEC: BindingSpec = SPEC_212567703540;
}

pub struct Binding_d6c677119484;
pub const ID_d6c677119484: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerGearData_ApplyClassJobIdAndGearVisibilityFromGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerGearData_ApplyClassJobIdAndGearVisibilityFromGearset(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerGearData*)"
);
pub const ABI_d6c677119484: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x62, 0x5c, 0x6d, 0x40, 0xd2, 0x8b, 0x6b, 0xcf, 0x1c, 0x58, 0x5d, 0x85, 0x95, 0x50, 0x13, 0x9c, 0x1a, 0x26, 0xc8,
  0x3a, 0xef, 0x5c, 0x22, 0x71, 0xe8, 0x8f, 0xc7, 0xc2, 0xdb, 0x36, 0xc5, 0x7b
]);
pub const SPEC_d6c677119484: BindingSpec = BindingSpec::new(
  ID_d6c677119484,
  BindingKind::Direct,
  ABI_d6c677119484,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_d6c677119484 {
  const SPEC: BindingSpec = SPEC_d6c677119484;
}

pub struct Binding_8aff3fb0aa66;
pub const ID_8aff3fb0aa66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerGearData_ApplyGearFromGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerGearData_ApplyGearFromGearset(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerGearData*)~System.Boolean"
);
pub const ABI_8aff3fb0aa66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0x88, 0x60, 0x51, 0x00, 0x44, 0x69, 0x46, 0xac, 0x4a, 0x7b, 0x2e, 0xcb, 0x9c, 0x5c, 0x92, 0xe7, 0x15, 0x31,
  0x64, 0xb9, 0x17, 0x00, 0xe6, 0x0f, 0xd2, 0xf9, 0xd0, 0xcf, 0x76, 0xee, 0x7f
]);
pub const SPEC_8aff3fb0aa66: BindingSpec = BindingSpec::new(
  ID_8aff3fb0aa66,
  BindingKind::Direct,
  ABI_8aff3fb0aa66,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_8aff3fb0aa66 {
  const SPEC: BindingSpec = SPEC_8aff3fb0aa66;
}

pub struct Binding_fcad223da6f0;
pub const ID_fcad223da6f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerGearData_UpdateGearsetChecksum",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerGearData_UpdateGearsetChecksum(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerGearData*)"
);
pub const ABI_fcad223da6f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0x77, 0xba, 0xda, 0xc4, 0x62, 0x4e, 0x59, 0x61, 0xf9, 0x94, 0x26, 0xdc, 0xa5, 0x9a, 0x9d, 0xa3, 0x94, 0xc8,
  0xdd, 0x9e, 0x7f, 0xdf, 0x0b, 0xa2, 0xf1, 0xea, 0x51, 0xad, 0x61, 0x35, 0x8b
]);
pub const SPEC_fcad223da6f0: BindingSpec = BindingSpec::new(
  ID_fcad223da6f0,
  BindingKind::Direct,
  ABI_fcad223da6f0,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_fcad223da6f0 {
  const SPEC: BindingSpec = SPEC_fcad223da6f0;
}

pub struct Binding_f747f0e99ebf;
pub const ID_f747f0e99ebf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_ApplyBannerData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_ApplyBannerData(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,FFXIVClientStructs.FFXIV.Client.Game.UI.BannerData*)"
);
pub const ABI_f747f0e99ebf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0xda, 0xd0, 0x58, 0x6a, 0x05, 0x38, 0x46, 0xa2, 0xfc, 0x86, 0xfc, 0xd2, 0xbf, 0x5c, 0x59, 0x7e, 0xd4, 0x9e,
  0x2e, 0x96, 0xaf, 0xbb, 0x53, 0x15, 0xed, 0xd4, 0xe9, 0x3d, 0xc8, 0x6a, 0x3d
]);
pub const SPEC_f747f0e99ebf: BindingSpec = BindingSpec::new(
  ID_f747f0e99ebf,
  BindingKind::Direct,
  ABI_f747f0e99ebf,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_f747f0e99ebf {
  const SPEC: BindingSpec = SPEC_f747f0e99ebf;
}

pub struct Binding_7c7ae9e26a13;
pub const ID_7c7ae9e26a13: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_ApplyCharaCardData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_ApplyCharaCardData(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCardData*)"
);
pub const ABI_7c7ae9e26a13: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x07, 0x4d, 0xf8, 0x4c, 0xf5, 0x2b, 0xe8, 0x1f, 0x4f, 0x80, 0x27, 0xfd, 0x6c, 0x9d, 0xc9, 0xbe, 0x37, 0x05,
  0x23, 0x31, 0x95, 0xc4, 0xd3, 0xf5, 0x9f, 0xfe, 0x1f, 0x17, 0x7b, 0xfa, 0x6d
]);
pub const SPEC_7c7ae9e26a13: BindingSpec = BindingSpec::new(
  ID_7c7ae9e26a13,
  BindingKind::Direct,
  ABI_7c7ae9e26a13,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_7c7ae9e26a13 {
  const SPEC: BindingSpec = SPEC_7c7ae9e26a13;
}

pub struct Binding_da64df94589e;
pub const ID_da64df94589e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_ApplyDefaultBannerPreset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_ApplyDefaultBannerPreset(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,FFXIVClientStructs.FFXIV.Client.UI.Misc.DefaultBannerPreset*)"
);
pub const ABI_da64df94589e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xe2, 0x23, 0x0f, 0xb4, 0x43, 0xd3, 0x8b, 0xeb, 0xb3, 0xab, 0x1e, 0x74, 0x93, 0x8b, 0x9c, 0x98, 0x76, 0x04,
  0x2a, 0xed, 0x9c, 0x38, 0xc8, 0x1b, 0xc5, 0x07, 0x0e, 0x58, 0xa8, 0x29, 0xee
]);
pub const SPEC_da64df94589e: BindingSpec = BindingSpec::new(
  ID_da64df94589e,
  BindingKind::Direct,
  ABI_da64df94589e,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_da64df94589e {
  const SPEC: BindingSpec = SPEC_da64df94589e;
}

pub struct Binding_85ddf49f3944;
pub const ID_85ddf49f3944: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_ApplyRaceGenderHeightTribe",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_ApplyRaceGenderHeightTribe(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)"
);
pub const ABI_85ddf49f3944: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xe9, 0x9c, 0x69, 0x1a, 0x5e, 0x56, 0x97, 0xf5, 0x92, 0xd1, 0x82, 0xf3, 0x52, 0x12, 0x8c, 0x21, 0x29, 0xf6,
  0xcb, 0x9b, 0x77, 0xfc, 0xfb, 0x61, 0xce, 0x4f, 0xa8, 0xa7, 0x45, 0x88, 0x64
]);
pub const SPEC_85ddf49f3944: BindingSpec = BindingSpec::new(
  ID_85ddf49f3944,
  BindingKind::Direct,
  ABI_85ddf49f3944,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_85ddf49f3944 {
  const SPEC: BindingSpec = SPEC_85ddf49f3944;
}
