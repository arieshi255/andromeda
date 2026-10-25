#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_0597fb967b43;
pub const ID_0597fb967b43: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "SetAgent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.SetAgent(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*,System.UInt64)"
);
pub const ABI_0597fb967b43: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xfc, 0x1e, 0x72, 0x49, 0xbf, 0x00, 0x62, 0x5a, 0x91, 0x8a, 0xc9, 0x1f, 0x76, 0xbf, 0xe2, 0x40, 0x58, 0xb2,
  0xfb, 0x54, 0x75, 0x55, 0x97, 0x8f, 0xf2, 0x5f, 0x6e, 0x5f, 0xe8, 0x5d, 0xa6
]);
pub const SPEC_0597fb967b43: BindingSpec = BindingSpec::new(
  ID_0597fb967b43,
  BindingKind::Direct,
  ABI_0597fb967b43,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_0597fb967b43 {
  const SPEC: BindingSpec = SPEC_0597fb967b43;
}

pub struct Binding_db72c1a61e82;
pub const ID_db72c1a61e82: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "AddContextMenuItem2",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.AddContextMenuItem2(System.Int32,System.UInt32,System.Boolean,System.Boolean)"
);
pub const ABI_db72c1a61e82: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0xa1, 0x45, 0xb8, 0xeb, 0x69, 0x55, 0xe4, 0x81, 0x93, 0xa9, 0xd5, 0x6c, 0x07, 0xbe, 0x5b, 0x2e, 0x4f, 0x3a,
  0xe0, 0x87, 0x0c, 0xb0, 0x94, 0xe5, 0x98, 0x76, 0xde, 0xf3, 0x64, 0xba, 0xf8
]);
pub const SPEC_db72c1a61e82: BindingSpec = BindingSpec::new(
  ID_db72c1a61e82,
  BindingKind::Direct,
  ABI_db72c1a61e82,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_db72c1a61e82 {
  const SPEC: BindingSpec = SPEC_db72c1a61e82;
}

pub struct Binding_91c1ee279630;
pub const ID_91c1ee279630: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "AddMenuItem2",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.AddMenuItem2(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface*,System.Int64,System.Boolean,System.Boolean)"
);
pub const ABI_91c1ee279630: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x7c, 0x6e, 0xc1, 0x84, 0x67, 0x5d, 0x3e, 0x98, 0x91, 0xad, 0x29, 0x87, 0x05, 0x0c, 0x02, 0xf2, 0x8a, 0xca,
  0x8f, 0x15, 0x4b, 0xe6, 0xc6, 0x3a, 0xb5, 0x62, 0xcf, 0x65, 0xcf, 0xca, 0x53
]);
pub const SPEC_91c1ee279630: BindingSpec = BindingSpec::new(
  ID_91c1ee279630,
  BindingKind::Direct,
  ABI_91c1ee279630,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_91c1ee279630 {
  const SPEC: BindingSpec = SPEC_91c1ee279630;
}

pub struct Binding_0bd609a3a41e;
pub const ID_0bd609a3a41e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "ClearMenu",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.ClearMenu"
);
pub const ABI_0bd609a3a41e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0xb6, 0xdc, 0x85, 0x47, 0x85, 0x8d, 0x39, 0x89, 0x5c, 0x3b, 0xa5, 0x98, 0xf4, 0x15, 0xd9, 0x72, 0xc3, 0x85,
  0x9c, 0x6f, 0xa5, 0x4f, 0xcb, 0x1e, 0x87, 0x12, 0x85, 0xae, 0xbf, 0x5a, 0x03
]);
pub const SPEC_0bd609a3a41e: BindingSpec = BindingSpec::new(
  ID_0bd609a3a41e,
  BindingKind::Direct,
  ABI_0bd609a3a41e,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_0bd609a3a41e {
  const SPEC: BindingSpec = SPEC_0bd609a3a41e;
}

pub struct Binding_331f1f661b24;
pub const ID_331f1f661b24: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "OpenContextMenu",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.OpenContextMenu(System.Boolean,System.Boolean)"
);
pub const ABI_331f1f661b24: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0xc0, 0x3f, 0x94, 0xa3, 0x86, 0x6b, 0x46, 0x04, 0x4b, 0x9c, 0x4c, 0x7a, 0xa6, 0x5a, 0xc7, 0x5d, 0xab, 0x81,
  0x80, 0x71, 0x30, 0x90, 0xf4, 0x1f, 0xaf, 0x94, 0x1e, 0xf4, 0x93, 0xa0, 0x79
]);
pub const SPEC_331f1f661b24: BindingSpec = BindingSpec::new(
  ID_331f1f661b24,
  BindingKind::Direct,
  ABI_331f1f661b24,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_331f1f661b24 {
  const SPEC: BindingSpec = SPEC_331f1f661b24;
}

pub struct Binding_266edac2461e;
pub const ID_266edac2461e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "OpenContextMenuForAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.OpenContextMenuForAddon(System.UInt32,System.Boolean)"
);
pub const ABI_266edac2461e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x53, 0x02, 0xec, 0x0b, 0x9d, 0xd6, 0x15, 0x86, 0xaa, 0x3c, 0x3c, 0xec, 0x5c, 0x7a, 0x12, 0x74, 0xc4, 0x56,
  0xe5, 0x76, 0x34, 0x9f, 0xc4, 0x23, 0x71, 0x07, 0x4c, 0x0f, 0x98, 0x01, 0x00
]);
pub const SPEC_266edac2461e: BindingSpec = BindingSpec::new(
  ID_266edac2461e,
  BindingKind::Direct,
  ABI_266edac2461e,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_266edac2461e {
  const SPEC: BindingSpec = SPEC_266edac2461e;
}

pub struct Binding_82b3fac3e2f5;
pub const ID_82b3fac3e2f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContext",
  "OpenSubMenu",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContext.OpenSubMenu~System.Boolean"
);
pub const ABI_82b3fac3e2f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0xc0, 0x58, 0xa6, 0x9b, 0x88, 0xa0, 0xbf, 0x42, 0x69, 0x2d, 0x5f, 0x3b, 0xb5, 0xd0, 0xe0, 0xe0, 0xc2, 0xb1,
  0x7c, 0xb5, 0x67, 0x30, 0x28, 0xa8, 0xf3, 0xe0, 0xa9, 0x71, 0x3a, 0x80, 0xae
]);
pub const SPEC_82b3fac3e2f5: BindingSpec = BindingSpec::new(
  ID_82b3fac3e2f5,
  BindingKind::Direct,
  ABI_82b3fac3e2f5,
  super::layouts_014::Layout_8289119db7c8
);
impl Binding for Binding_82b3fac3e2f5 {
  const SPEC: BindingSpec = SPEC_82b3fac3e2f5;
}

pub struct Binding_ade9621b32c0;
pub const ID_ade9621b32c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentCutscene",
  "OpenSkipDialog",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCutscene.OpenSkipDialog(FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface*)~System.Boolean"
);
pub const ABI_ade9621b32c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x45, 0xd0, 0x9c, 0x46, 0x39, 0x7c, 0xde, 0x08, 0xa2, 0x2b, 0x7d, 0xd0, 0x64, 0xc8, 0x35, 0x1f, 0xad, 0xa2,
  0x43, 0xae, 0x88, 0x25, 0x75, 0xe7, 0xb1, 0x31, 0xf7, 0x46, 0x1c, 0x1c, 0xca
]);
pub const SPEC_ade9621b32c0: BindingSpec = BindingSpec::new(
  ID_ade9621b32c0,
  BindingKind::Direct,
  ABI_ade9621b32c0,
  super::layouts_014::Layout_90063027c427
);
impl Binding for Binding_ade9621b32c0 {
  const SPEC: BindingSpec = SPEC_ade9621b32c0;
}

pub struct Binding_a9c0081cd81d;
pub const ID_a9c0081cd81d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawn",
  "RegisterForDuty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawn.RegisterForDuty"
);
pub const ABI_a9c0081cd81d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x04, 0xca, 0x6a, 0x51, 0x21, 0x49, 0x12, 0xd1, 0x5e, 0x65, 0x01, 0x2e, 0x6c, 0x88, 0x4e, 0xe5, 0x17, 0x13,
  0x21, 0x81, 0x6c, 0x92, 0xa5, 0x45, 0xfb, 0xc5, 0xc6, 0x61, 0x62, 0x37, 0xf3
]);
pub const SPEC_a9c0081cd81d: BindingSpec = BindingSpec::new(
  ID_a9c0081cd81d,
  BindingKind::Direct,
  ABI_a9c0081cd81d,
  super::layouts_014::Layout_ddff526e0075
);
impl Binding for Binding_a9c0081cd81d {
  const SPEC: BindingSpec = SPEC_a9c0081cd81d;
}

pub struct Binding_ed222c45f6b3;
pub const ID_ed222c45f6b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawn",
  "SelectContentEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawn.SelectContentEntry(System.UInt32)"
);
pub const ABI_ed222c45f6b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x96, 0xec, 0xd5, 0x3f, 0xa1, 0x71, 0xa9, 0xc2, 0x0a, 0x8a, 0x0f, 0x1b, 0xfb, 0x01, 0x7a, 0x00, 0xd9, 0xff,
  0xc7, 0x50, 0xbf, 0x56, 0x65, 0xf8, 0xbe, 0x0a, 0xcc, 0x63, 0x45, 0x05, 0x2f
]);
pub const SPEC_ed222c45f6b3: BindingSpec = BindingSpec::new(
  ID_ed222c45f6b3,
  BindingKind::Direct,
  ABI_ed222c45f6b3,
  super::layouts_014::Layout_ddff526e0075
);
impl Binding for Binding_ed222c45f6b3 {
  const SPEC: BindingSpec = SPEC_ed222c45f6b3;
}

pub struct Binding_75ad9d687ba2;
pub const ID_75ad9d687ba2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawn",
  "SetupDefaultParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawn.SetupDefaultParty"
);
pub const ABI_75ad9d687ba2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xfa, 0x3b, 0x2d, 0x04, 0x59, 0xd6, 0x02, 0x31, 0xee, 0x28, 0x46, 0x5a, 0x7d, 0x5d, 0x97, 0xa9, 0x4a, 0x15,
  0xf1, 0x34, 0x09, 0x37, 0xa8, 0x86, 0x53, 0x8b, 0x3a, 0xc0, 0x31, 0x69, 0xe9
]);
pub const SPEC_75ad9d687ba2: BindingSpec = BindingSpec::new(
  ID_75ad9d687ba2,
  BindingKind::Direct,
  ABI_75ad9d687ba2,
  super::layouts_014::Layout_ddff526e0075
);
impl Binding for Binding_75ad9d687ba2 {
  const SPEC: BindingSpec = SPEC_75ad9d687ba2;
}

pub struct Binding_3f4850efdc08;
pub const ID_3f4850efdc08: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawn",
  "UpdateAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawn.UpdateAddon"
);
pub const ABI_3f4850efdc08: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x7d, 0x7b, 0x12, 0x9b, 0xbf, 0x8b, 0xdf, 0x55, 0x28, 0xf2, 0x5a, 0xab, 0x6e, 0x4c, 0xaa, 0xe5, 0x39, 0x85,
  0xf4, 0x88, 0xb5, 0x4f, 0x73, 0x22, 0x5f, 0xd4, 0xdf, 0x3c, 0xd8, 0xb8, 0x98
]);
pub const SPEC_3f4850efdc08: BindingSpec = BindingSpec::new(
  ID_3f4850efdc08,
  BindingKind::Direct,
  ABI_3f4850efdc08,
  super::layouts_014::Layout_ddff526e0075
);
impl Binding for Binding_3f4850efdc08 {
  const SPEC: BindingSpec = SPEC_3f4850efdc08;
}

pub struct Binding_7c4d42e2323b;
pub const ID_7c4d42e2323b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "AddMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.AddMember(System.Byte,FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnMemberEntry*)~System.Boolean"
);
pub const ABI_7c4d42e2323b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0xdd, 0x64, 0x3d, 0x6b, 0x09, 0xb3, 0x75, 0xa5, 0x25, 0x4c, 0x7c, 0x48, 0x71, 0xa7, 0x5c, 0x2b, 0xa0, 0x01,
  0x31, 0xe3, 0x9f, 0x4a, 0xbe, 0xfd, 0x41, 0x28, 0xa2, 0xa1, 0x92, 0x1d, 0x73
]);
pub const SPEC_7c4d42e2323b: BindingSpec = BindingSpec::new(
  ID_7c4d42e2323b,
  BindingKind::Direct,
  ABI_7c4d42e2323b,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_7c4d42e2323b {
  const SPEC: BindingSpec = SPEC_7c4d42e2323b;
}

pub struct Binding_e583b6782dfd;
pub const ID_e583b6782dfd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "CanAddMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.CanAddMember(System.Byte,FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnMemberEntry*)~System.Boolean"
);
pub const ABI_e583b6782dfd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0xbd, 0x4b, 0x4a, 0x0e, 0x1e, 0x2a, 0x91, 0x7a, 0xd0, 0x44, 0x0e, 0x4a, 0x05, 0x17, 0x2b, 0xc9, 0x8c, 0x75,
  0x5d, 0xb5, 0x52, 0x9f, 0x3e, 0xdd, 0xd3, 0x1d, 0x3b, 0x60, 0x02, 0xac, 0x8c
]);
pub const SPEC_e583b6782dfd: BindingSpec = BindingSpec::new(
  ID_e583b6782dfd,
  BindingKind::Direct,
  ABI_e583b6782dfd,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_e583b6782dfd {
  const SPEC: BindingSpec = SPEC_e583b6782dfd;
}

pub struct Binding_781d8f62f744;
pub const ID_781d8f62f744: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "ClearParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.ClearParty"
);
pub const ABI_781d8f62f744: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0x56, 0xe8, 0xb2, 0x65, 0x21, 0xe0, 0x83, 0xe4, 0x20, 0xf0, 0x3a, 0xb8, 0x8b, 0x04, 0xad, 0x32, 0x78, 0x6e,
  0x9d, 0xea, 0x34, 0xc6, 0xc4, 0x5f, 0x8f, 0x1b, 0x99, 0xf2, 0x64, 0xbe, 0x13
]);
pub const SPEC_781d8f62f744: BindingSpec = BindingSpec::new(
  ID_781d8f62f744,
  BindingKind::Direct,
  ABI_781d8f62f744,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_781d8f62f744 {
  const SPEC: BindingSpec = SPEC_781d8f62f744;
}

pub struct Binding_2473dfae3cce;
pub const ID_2473dfae3cce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "IsFull",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.IsFull~System.Boolean"
);
pub const ABI_2473dfae3cce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x93, 0xe9, 0x12, 0xb0, 0xcd, 0x8f, 0x5f, 0xc2, 0x7f, 0x0a, 0xb9, 0xf8, 0x84, 0x7f, 0xaa, 0x01, 0x80, 0x13,
  0xa5, 0x54, 0xec, 0xcc, 0x91, 0xf3, 0x48, 0x2c, 0x60, 0x30, 0x0f, 0xac, 0xc9
]);
pub const SPEC_2473dfae3cce: BindingSpec = BindingSpec::new(
  ID_2473dfae3cce,
  BindingKind::Direct,
  ABI_2473dfae3cce,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_2473dfae3cce {
  const SPEC: BindingSpec = SPEC_2473dfae3cce;
}

pub struct Binding_191743434b53;
pub const ID_191743434b53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "IsPartyMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.IsPartyMember(System.Byte,System.Byte*)~System.Boolean"
);
pub const ABI_191743434b53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0xe8, 0xf9, 0x0d, 0x18, 0xa0, 0xa9, 0x26, 0x37, 0x63, 0x88, 0x0f, 0x64, 0x15, 0x2d, 0x1d, 0x6d, 0xd4, 0xda,
  0xa8, 0x5f, 0x01, 0x79, 0x72, 0x7c, 0xd0, 0x2b, 0x71, 0x07, 0x20, 0x2e, 0x31
]);
pub const SPEC_191743434b53: BindingSpec = BindingSpec::new(
  ID_191743434b53,
  BindingKind::Direct,
  ABI_191743434b53,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_191743434b53 {
  const SPEC: BindingSpec = SPEC_191743434b53;
}

pub struct Binding_4178093b7029;
pub const ID_4178093b7029: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "DawnPartyData",
  "RemoveMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.DawnPartyData.RemoveMember(System.Byte)"
);
pub const ABI_4178093b7029: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x96, 0xf3, 0x42, 0xd5, 0x87, 0x29, 0xba, 0x6a, 0x00, 0xd6, 0x52, 0xa7, 0xc5, 0x99, 0x0e, 0xee, 0x21, 0x66,
  0x3a, 0x17, 0xed, 0x73, 0xe9, 0xcf, 0xc7, 0xbe, 0xeb, 0x3a, 0x2b, 0xbd, 0x10
]);
pub const SPEC_4178093b7029: BindingSpec = BindingSpec::new(
  ID_4178093b7029,
  BindingKind::Direct,
  ABI_4178093b7029,
  super::layouts_014::Layout_39ad2310139c
);
impl Binding for Binding_4178093b7029 {
  const SPEC: BindingSpec = SPEC_4178093b7029;
}

pub struct Binding_5fb19059ebb9;
pub const ID_5fb19059ebb9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawnInterface",
  "PlayVoiceLine",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnInterface.PlayVoiceLine(System.UInt32)"
);
pub const ABI_5fb19059ebb9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x09, 0x6f, 0x63, 0x75, 0x0c, 0x5b, 0x29, 0xfc, 0xc4, 0xa9, 0xee, 0xb9, 0xad, 0xe2, 0x24, 0xb9, 0xbb, 0x46,
  0x11, 0x87, 0xf8, 0x5c, 0xfb, 0x22, 0xd7, 0xd1, 0x8f, 0xb2, 0x35, 0x9d, 0x0e
]);
pub const SPEC_5fb19059ebb9: BindingSpec = BindingSpec::new(
  ID_5fb19059ebb9,
  BindingKind::Direct,
  ABI_5fb19059ebb9,
  super::layouts_014::Layout_d7f7d6de654b
);
impl Binding for Binding_5fb19059ebb9 {
  const SPEC: BindingSpec = SPEC_5fb19059ebb9;
}

pub struct Binding_bdc5ba85b5d5;
pub const ID_bdc5ba85b5d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawnStory",
  "RegisterForDuty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnStory.RegisterForDuty"
);
pub const ABI_bdc5ba85b5d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0x92, 0x25, 0x24, 0xa4, 0xd7, 0x83, 0x97, 0xf3, 0x6c, 0x44, 0x3a, 0xb6, 0xb3, 0xf6, 0x83, 0x16, 0xb4, 0x19,
  0x0d, 0x46, 0x17, 0x1e, 0x61, 0x24, 0xdb, 0xcc, 0xea, 0xc1, 0xb2, 0x9b, 0x59
]);
pub const SPEC_bdc5ba85b5d5: BindingSpec = BindingSpec::new(
  ID_bdc5ba85b5d5,
  BindingKind::Direct,
  ABI_bdc5ba85b5d5,
  super::layouts_014::Layout_2e46acd66075
);
impl Binding for Binding_bdc5ba85b5d5 {
  const SPEC: BindingSpec = SPEC_bdc5ba85b5d5;
}

pub struct Binding_2b43680cea64;
pub const ID_2b43680cea64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawnStory",
  "SelectContentEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnStory.SelectContentEntry(System.UInt32)"
);
pub const ABI_2b43680cea64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x60, 0x70, 0x54, 0x24, 0xb3, 0x8d, 0xf2, 0x71, 0x9a, 0x6c, 0x84, 0x7e, 0xb8, 0xfd, 0xed, 0x82, 0xb4, 0x5c,
  0x24, 0x47, 0x99, 0x09, 0xe0, 0x6f, 0x91, 0x72, 0xaa, 0x00, 0x75, 0xa6, 0x50
]);
pub const SPEC_2b43680cea64: BindingSpec = BindingSpec::new(
  ID_2b43680cea64,
  BindingKind::Direct,
  ABI_2b43680cea64,
  super::layouts_014::Layout_2e46acd66075
);
impl Binding for Binding_2b43680cea64 {
  const SPEC: BindingSpec = SPEC_2b43680cea64;
}

pub struct Binding_5b18239bca47;
pub const ID_5b18239bca47: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawnStory",
  "SetupDefaultParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnStory.SetupDefaultParty"
);
pub const ABI_5b18239bca47: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xdf, 0xea, 0x07, 0xca, 0xdd, 0x68, 0xe9, 0x50, 0x0e, 0x40, 0x73, 0xdc, 0x27, 0xab, 0xc4, 0xf0, 0xe4, 0xec,
  0x17, 0x6a, 0x5c, 0x62, 0xd2, 0xca, 0x5a, 0x47, 0xce, 0x45, 0x57, 0xb7, 0xcc
]);
pub const SPEC_5b18239bca47: BindingSpec = BindingSpec::new(
  ID_5b18239bca47,
  BindingKind::Direct,
  ABI_5b18239bca47,
  super::layouts_014::Layout_2e46acd66075
);
impl Binding for Binding_5b18239bca47 {
  const SPEC: BindingSpec = SPEC_5b18239bca47;
}

pub struct Binding_99e379aac3ee;
pub const ID_99e379aac3ee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDawnStory",
  "UpdateAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDawnStory.UpdateAddon"
);
pub const ABI_99e379aac3ee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x3c, 0x57, 0x1e, 0x8f, 0x15, 0xef, 0x22, 0x96, 0x2d, 0xc7, 0x53, 0xb7, 0x1c, 0xde, 0xf8, 0x0e, 0x1e, 0xd4,
  0x76, 0xac, 0xe5, 0xe4, 0x8c, 0x25, 0xbd, 0x85, 0x00, 0x57, 0x17, 0x55, 0xbe
]);
pub const SPEC_99e379aac3ee: BindingSpec = BindingSpec::new(
  ID_99e379aac3ee,
  BindingKind::Direct,
  ABI_99e379aac3ee,
  super::layouts_014::Layout_2e46acd66075
);
impl Binding for Binding_99e379aac3ee {
  const SPEC: BindingSpec = SPEC_99e379aac3ee;
}

pub struct Binding_47981e170370;
pub const ID_47981e170370: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentDetail",
  "OpenForCharacterData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentDetail.OpenForCharacterData(FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.CharacterData*,FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.DetailUpdateData*,System.Int32)"
);
pub const ABI_47981e170370: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x17, 0x19, 0xe5, 0x7f, 0xe3, 0x20, 0x09, 0x2f, 0x65, 0x45, 0xcb, 0x33, 0x59, 0x2e, 0x1d, 0x94, 0x51, 0x3a,
  0x4d, 0x89, 0xf2, 0x29, 0xcb, 0x4e, 0xb4, 0xc3, 0xb8, 0x1a, 0x1a, 0x19, 0xf0
]);
pub const SPEC_47981e170370: BindingSpec = BindingSpec::new(
  ID_47981e170370,
  BindingKind::Direct,
  ABI_47981e170370,
  super::layouts_014::Layout_c709a7adac03
);
impl Binding for Binding_47981e170370 {
  const SPEC: BindingSpec = SPEC_47981e170370;
}

pub struct Binding_715128be596f;
pub const ID_715128be596f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "EmjGameMemoryManagerInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface*"
);
pub const ABI_715128be596f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xfe, 0x94, 0xec, 0x35, 0x87, 0x7c, 0xa6, 0x5c, 0x3f, 0xfd, 0xd0, 0x15, 0xd8, 0x05, 0x0f, 0x53, 0x02, 0x72,
  0x16, 0x31, 0x31, 0x0f, 0x69, 0x1f, 0x8c, 0xa4, 0x3e, 0xd0, 0xcf, 0xf4, 0xcd
]);
pub const SPEC_715128be596f: BindingSpec = BindingSpec::new(
  ID_715128be596f,
  BindingKind::Virtual,
  ABI_715128be596f,
  super::layouts_014::Layout_2971c6d55af1
);
impl Binding for Binding_715128be596f {
  const SPEC: BindingSpec = SPEC_715128be596f;
}

pub struct Binding_915a3327cc36;
pub const ID_915a3327cc36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "EmjGameMemoryManagerInterface",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface.Free(System.Void*)"
);
pub const ABI_915a3327cc36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe2, 0xe5, 0xd8, 0x34, 0x8e, 0x36, 0x51, 0x01, 0xd4, 0xc2, 0xa1, 0xa2, 0x55, 0x14, 0xc4, 0x53, 0xf7, 0xa0, 0x5c,
  0xcc, 0xbc, 0xb6, 0x63, 0x09, 0x9b, 0xbe, 0xfa, 0xf4, 0xc8, 0x43, 0xf0, 0xcc
]);
pub const SPEC_915a3327cc36: BindingSpec = BindingSpec::new(
  ID_915a3327cc36,
  BindingKind::Virtual,
  ABI_915a3327cc36,
  super::layouts_014::Layout_2971c6d55af1
);
impl Binding for Binding_915a3327cc36 {
  const SPEC: BindingSpec = SPEC_915a3327cc36;
}

pub struct Binding_ebb9e0129c0f;
pub const ID_ebb9e0129c0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "EmjGameMemoryManagerInterface",
  "Malloc",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmj.EmjGameMemoryManagerInterface.Malloc(System.UIntPtr)~System.Void*"
);
pub const ABI_ebb9e0129c0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0xac, 0x74, 0x92, 0xe6, 0xd5, 0x58, 0x04, 0x51, 0x4a, 0xe3, 0xb0, 0x70, 0xab, 0xa7, 0xde, 0x66, 0x19, 0xd2,
  0x6e, 0x29, 0x33, 0x80, 0x7f, 0xa2, 0x34, 0x5c, 0x03, 0x1d, 0x36, 0x74, 0xb6
]);
pub const SPEC_ebb9e0129c0f: BindingSpec = BindingSpec::new(
  ID_ebb9e0129c0f,
  BindingKind::Virtual,
  ABI_ebb9e0129c0f,
  super::layouts_014::Layout_2971c6d55af1
);
impl Binding for Binding_ebb9e0129c0f {
  const SPEC: BindingSpec = SPEC_ebb9e0129c0f;
}

pub struct Binding_29dc3995e01f;
pub const ID_29dc3995e01f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentEmote",
  "CanUseEmote",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmote.CanUseEmote(System.UInt16)~System.Boolean"
);
pub const ABI_29dc3995e01f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0xff, 0x54, 0x69, 0xfa, 0x3c, 0x9b, 0x9f, 0xd9, 0x73, 0xf4, 0x38, 0xbe, 0x8b, 0x23, 0x8e, 0xba, 0xad, 0x59,
  0x5a, 0xd2, 0xd9, 0x1d, 0x6a, 0x32, 0xcb, 0x96, 0xcd, 0x91, 0xf0, 0x46, 0x88
]);
pub const SPEC_29dc3995e01f: BindingSpec = BindingSpec::new(
  ID_29dc3995e01f,
  BindingKind::Direct,
  ABI_29dc3995e01f,
  super::layouts_014::Layout_a10bf1385e68
);
impl Binding for Binding_29dc3995e01f {
  const SPEC: BindingSpec = SPEC_29dc3995e01f;
}

pub struct Binding_ac2393e0fc63;
pub const ID_ac2393e0fc63: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentEmote",
  "ExecuteEmote",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmote.ExecuteEmote(System.UInt16,FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.PlayEmoteOption*,System.Boolean,System.Boolean)"
);
pub const ABI_ac2393e0fc63: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xed, 0xdf, 0x79, 0xcb, 0x75, 0x66, 0xa8, 0x37, 0xf1, 0x2e, 0x58, 0x4b, 0x4f, 0xfa, 0x9a, 0x15, 0x5a, 0xfe,
  0x2c, 0xbd, 0xaa, 0x8d, 0xbf, 0xc3, 0x2a, 0xde, 0xb7, 0xd1, 0x93, 0x3d, 0xf2
]);
pub const SPEC_ac2393e0fc63: BindingSpec = BindingSpec::new(
  ID_ac2393e0fc63,
  BindingKind::Direct,
  ABI_ac2393e0fc63,
  super::layouts_014::Layout_a10bf1385e68
);
impl Binding for Binding_ac2393e0fc63 {
  const SPEC: BindingSpec = SPEC_ac2393e0fc63;
}

pub struct Binding_e498174ae7cf;
pub const ID_e498174ae7cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentEmote",
  "SearchForEmote",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentEmote.SearchForEmote(System.UInt32)"
);
pub const ABI_e498174ae7cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xdc, 0x62, 0x7e, 0x16, 0x73, 0x9c, 0x66, 0x2b, 0x17, 0x61, 0xa1, 0xab, 0x03, 0x8e, 0xaa, 0xb9, 0x0d, 0xe6,
  0xad, 0xa2, 0x94, 0x8b, 0x1f, 0x59, 0xcc, 0x02, 0x22, 0x54, 0x4e, 0xbf, 0x7b
]);
pub const SPEC_e498174ae7cf: BindingSpec = BindingSpec::new(
  ID_e498174ae7cf,
  BindingKind::Direct,
  ABI_e498174ae7cf,
  super::layouts_014::Layout_a10bf1385e68
);
impl Binding for Binding_e498174ae7cf {
  const SPEC: BindingSpec = SPEC_e498174ae7cf;
}

pub struct Binding_d3fdea16eb41;
pub const ID_d3fdea16eb41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFateReward",
  "EnqueueReward",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFateReward.EnqueueReward(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFateReward.Reward*)"
);
pub const ABI_d3fdea16eb41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xc1, 0x31, 0x19, 0xb7, 0x7d, 0x3c, 0xea, 0x6f, 0xcc, 0x2f, 0x17, 0x36, 0x0e, 0xf0, 0xf0, 0xa9, 0x50, 0x3d,
  0x86, 0xad, 0x01, 0xf8, 0x71, 0x80, 0xa4, 0x66, 0x82, 0xd0, 0x00, 0xae, 0x77
]);
pub const SPEC_d3fdea16eb41: BindingSpec = BindingSpec::new(
  ID_d3fdea16eb41,
  BindingKind::Direct,
  ABI_d3fdea16eb41,
  super::layouts_014::Layout_6ec5f9d8793b
);
impl Binding for Binding_d3fdea16eb41 {
  const SPEC: BindingSpec = SPEC_d3fdea16eb41;
}

pub struct Binding_f21f4d514fa7;
pub const ID_f21f4d514fa7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFishGuide",
  "OpenForItemId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFishGuide.OpenForItemId(System.UInt32,System.Boolean)"
);
pub const ABI_f21f4d514fa7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x86, 0x70, 0xa6, 0x02, 0x35, 0x8a, 0x52, 0x3e, 0x34, 0x2e, 0xe6, 0x76, 0x4c, 0xac, 0x2a, 0x5d, 0x9b, 0xf9,
  0xb2, 0x63, 0x0c, 0x0e, 0xd3, 0xc0, 0x1d, 0xb7, 0xff, 0x0b, 0xce, 0x86, 0x85
]);
pub const SPEC_f21f4d514fa7: BindingSpec = BindingSpec::new(
  ID_f21f4d514fa7,
  BindingKind::Direct,
  ABI_f21f4d514fa7,
  super::layouts_014::Layout_b4f88a6aaa4a
);
impl Binding for Binding_f21f4d514fa7 {
  const SPEC: BindingSpec = SPEC_f21f4d514fa7;
}

pub struct Binding_262b61f716f7;
pub const ID_262b61f716f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFishGuide",
  "UpdateFishList",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFishGuide.UpdateFishList"
);
pub const ABI_262b61f716f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x07, 0x1d, 0xf8, 0xf7, 0xd7, 0x38, 0xb2, 0x89, 0xbd, 0x18, 0x05, 0xc9, 0xc4, 0xd9, 0xb9, 0x76, 0x8e, 0x99,
  0xf9, 0x97, 0x1b, 0xf7, 0x69, 0xb7, 0x8c, 0xc1, 0x23, 0xdf, 0x8c, 0x43, 0x5b
]);
pub const SPEC_262b61f716f7: BindingSpec = BindingSpec::new(
  ID_262b61f716f7,
  BindingKind::Direct,
  ABI_262b61f716f7,
  super::layouts_014::Layout_b4f88a6aaa4a
);
impl Binding for Binding_262b61f716f7 {
  const SPEC: BindingSpec = SPEC_262b61f716f7;
}

pub struct Binding_802c00837e62;
pub const ID_802c00837e62: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFreeCompany",
  "OpenContextMenuForMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFreeCompany.OpenContextMenuForMember(System.Byte)"
);
pub const ABI_802c00837e62: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x1a, 0x88, 0x60, 0x20, 0x3d, 0x8b, 0xe0, 0x02, 0xec, 0x1c, 0x1e, 0xe8, 0xff, 0x03, 0x1e, 0x9c, 0xcb, 0x6b,
  0x60, 0x11, 0x62, 0x4e, 0x9a, 0x9a, 0x73, 0x2a, 0x7e, 0xb1, 0xfb, 0x2a, 0x88
]);
pub const SPEC_802c00837e62: BindingSpec = BindingSpec::new(
  ID_802c00837e62,
  BindingKind::Direct,
  ABI_802c00837e62,
  super::layouts_014::Layout_a56d792fcb9e
);
impl Binding for Binding_802c00837e62 {
  const SPEC: BindingSpec = SPEC_802c00837e62;
}

pub struct Binding_9eeb387feafc;
pub const ID_9eeb387feafc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFreeShop",
  "RefreshAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFreeShop.RefreshAddon"
);
pub const ABI_9eeb387feafc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x1c, 0x97, 0xb7, 0xc9, 0x51, 0xe2, 0x37, 0x5b, 0xb2, 0x9c, 0x50, 0xff, 0x02, 0x24, 0xc1, 0x4b, 0x34, 0x7c,
  0x78, 0x0e, 0x31, 0x94, 0xc0, 0x4d, 0xa7, 0x94, 0x07, 0x60, 0xe8, 0x1f, 0xfa
]);
pub const SPEC_9eeb387feafc: BindingSpec = BindingSpec::new(
  ID_9eeb387feafc,
  BindingKind::Direct,
  ABI_9eeb387feafc,
  super::layouts_014::Layout_215d806e4625
);
impl Binding for Binding_9eeb387feafc {
  const SPEC: BindingSpec = SPEC_9eeb387feafc;
}

pub struct Binding_a31317cd34fd;
pub const ID_a31317cd34fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFriendlist",
  "OpenFriendEstateTeleportation",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFriendlist.OpenFriendEstateTeleportation(System.UInt64)"
);
pub const ABI_a31317cd34fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0x03, 0xe7, 0xd6, 0x7f, 0x17, 0x99, 0x21, 0x1d, 0x19, 0x4a, 0xbf, 0xa4, 0xfd, 0x93, 0xd6, 0x1c, 0xc6, 0xdb,
  0x14, 0x23, 0xb4, 0xc9, 0xa9, 0xca, 0xfb, 0x0f, 0x27, 0x9d, 0xca, 0xd9, 0x95
]);
pub const SPEC_a31317cd34fd: BindingSpec = BindingSpec::new(
  ID_a31317cd34fd,
  BindingKind::Direct,
  ABI_a31317cd34fd,
  super::layouts_014::Layout_87b3d640a329
);
impl Binding for Binding_a31317cd34fd {
  const SPEC: BindingSpec = SPEC_a31317cd34fd;
}

pub struct Binding_fc5bae4e8874;
pub const ID_fc5bae4e8874: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentFriendlist",
  "RequestFriendInfo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentFriendlist.RequestFriendInfo(System.UInt64)"
);
pub const ABI_fc5bae4e8874: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0xd3, 0x3e, 0x27, 0xf0, 0x3c, 0x4f, 0x16, 0x57, 0x12, 0x08, 0x65, 0x82, 0xe4, 0x83, 0x11, 0xb1, 0xfb, 0x6e,
  0x61, 0xd1, 0x2d, 0xb0, 0x1c, 0xa2, 0xce, 0x30, 0x7a, 0xf5, 0x32, 0x7e, 0x10
]);
pub const SPEC_fc5bae4e8874: BindingSpec = BindingSpec::new(
  ID_fc5bae4e8874,
  BindingKind::Direct,
  ABI_fc5bae4e8874,
  super::layouts_014::Layout_87b3d640a329
);
impl Binding for Binding_fc5bae4e8874 {
  const SPEC: BindingSpec = SPEC_fc5bae4e8874;
}

pub struct Binding_955157ec411d;
pub const ID_955157ec411d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGatheringNote",
  "OpenGatherableByItemId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGatheringNote.OpenGatherableByItemId(System.UInt16)"
);
pub const ABI_955157ec411d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x8b, 0x7a, 0x32, 0xd7, 0xcb, 0xd6, 0xf4, 0xc3, 0x2a, 0x6b, 0xc3, 0x1f, 0x09, 0x97, 0xdb, 0x7c, 0xea, 0x14,
  0x05, 0xba, 0x5b, 0x84, 0xd9, 0x77, 0x2c, 0x64, 0x4a, 0x8e, 0x8a, 0x51, 0x29
]);
pub const SPEC_955157ec411d: BindingSpec = BindingSpec::new(
  ID_955157ec411d,
  BindingKind::Direct,
  ABI_955157ec411d,
  super::layouts_014::Layout_a8925b7fdd8a
);
impl Binding for Binding_955157ec411d {
  const SPEC: BindingSpec = SPEC_955157ec411d;
}

pub struct Binding_0f5f12b980c6;
pub const ID_0f5f12b980c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "CreateGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.CreateGearset(System.Int32,System.Boolean)~System.Int32"
);
pub const ABI_0f5f12b980c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x0d, 0x0d, 0x8a, 0xf8, 0x3c, 0xd8, 0x3d, 0x8c, 0x01, 0xd2, 0xf6, 0x5c, 0xf4, 0xce, 0x7d, 0xf6, 0x7a, 0xec,
  0xf6, 0xe4, 0x46, 0x2a, 0x89, 0x57, 0x52, 0x93, 0xcc, 0xb8, 0x27, 0x26, 0xe7
]);
pub const SPEC_0f5f12b980c6: BindingSpec = BindingSpec::new(
  ID_0f5f12b980c6,
  BindingKind::Direct,
  ABI_0f5f12b980c6,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_0f5f12b980c6 {
  const SPEC: BindingSpec = SPEC_0f5f12b980c6;
}

pub struct Binding_065c86ea75c0;
pub const ID_065c86ea75c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "CreateGearsetInternal",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.CreateGearsetInternal~System.Boolean"
);
pub const ABI_065c86ea75c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x69, 0xbf, 0xbf, 0xa4, 0x17, 0x59, 0xc4, 0xe9, 0x1a, 0xda, 0x86, 0x59, 0x30, 0x70, 0x0c, 0xe6, 0x96, 0x89,
  0xbe, 0xbd, 0x0f, 0x46, 0x3b, 0xbb, 0x95, 0x67, 0x9b, 0x96, 0xbc, 0xb2, 0x2c
]);
pub const SPEC_065c86ea75c0: BindingSpec = BindingSpec::new(
  ID_065c86ea75c0,
  BindingKind::Direct,
  ABI_065c86ea75c0,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_065c86ea75c0 {
  const SPEC: BindingSpec = SPEC_065c86ea75c0;
}

pub struct Binding_eefbc65c8fcf;
pub const ID_eefbc65c8fcf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "DeleteGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.DeleteGearset(System.Int32)~System.Boolean"
);
pub const ABI_eefbc65c8fcf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0xd3, 0xd0, 0xb0, 0x5b, 0x9e, 0x31, 0x19, 0xaa, 0x91, 0x81, 0x7a, 0x2f, 0x59, 0x8b, 0x70, 0x99, 0xb9, 0x9c,
  0x47, 0x4c, 0x1f, 0x6a, 0x16, 0xf0, 0xf2, 0x18, 0xcb, 0xd7, 0x4d, 0x94, 0xb6
]);
pub const SPEC_eefbc65c8fcf: BindingSpec = BindingSpec::new(
  ID_eefbc65c8fcf,
  BindingKind::Direct,
  ABI_eefbc65c8fcf,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_eefbc65c8fcf {
  const SPEC: BindingSpec = SPEC_eefbc65c8fcf;
}

pub struct Binding_0452c420a50f;
pub const ID_0452c420a50f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "MoveGearsetUpOrDown",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.MoveGearsetUpOrDown(System.Int32,System.Boolean)~System.Boolean"
);
pub const ABI_0452c420a50f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0xca, 0x6a, 0xc4, 0xfb, 0x34, 0x47, 0x7b, 0x81, 0x37, 0xed, 0x81, 0x01, 0x0b, 0x79, 0xfb, 0xdd, 0xe2, 0x42,
  0x9a, 0xb4, 0x11, 0x17, 0xda, 0x76, 0x9e, 0xca, 0x47, 0x88, 0x93, 0xb2, 0x70
]);
pub const SPEC_0452c420a50f: BindingSpec = BindingSpec::new(
  ID_0452c420a50f,
  BindingKind::Direct,
  ABI_0452c420a50f,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_0452c420a50f {
  const SPEC: BindingSpec = SPEC_0452c420a50f;
}

pub struct Binding_023969d3d61a;
pub const ID_023969d3d61a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "OpenBannerEditorForGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.OpenBannerEditorForGearset(System.Int32)"
);
pub const ABI_023969d3d61a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x9e, 0x69, 0x6f, 0xa8, 0xb5, 0xd7, 0x36, 0x6a, 0x76, 0xa4, 0x87, 0x14, 0xa8, 0x4d, 0x7f, 0x57, 0xa5, 0x8e,
  0x52, 0xc5, 0x5f, 0x1d, 0x25, 0xb3, 0xea, 0xe2, 0xc2, 0xd9, 0x6c, 0x92, 0x40
]);
pub const SPEC_023969d3d61a: BindingSpec = BindingSpec::new(
  ID_023969d3d61a,
  BindingKind::Direct,
  ABI_023969d3d61a,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_023969d3d61a {
  const SPEC: BindingSpec = SPEC_023969d3d61a;
}

pub struct Binding_4696f328edcd;
pub const ID_4696f328edcd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "OpenDeleteDialog",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.OpenDeleteDialog(System.Int32)"
);
pub const ABI_4696f328edcd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x9b, 0xaf, 0x9e, 0x4c, 0x55, 0xb3, 0x1c, 0x5c, 0x00, 0x19, 0x54, 0xd5, 0xfd, 0x16, 0x5a, 0x42, 0xb1, 0x10,
  0x96, 0xb4, 0x6a, 0x83, 0xe2, 0xd7, 0xf8, 0x94, 0x78, 0xf6, 0x6c, 0x90, 0xec
]);
pub const SPEC_4696f328edcd: BindingSpec = BindingSpec::new(
  ID_4696f328edcd,
  BindingKind::Direct,
  ABI_4696f328edcd,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_4696f328edcd {
  const SPEC: BindingSpec = SPEC_4696f328edcd;
}

pub struct Binding_843742d54b5a;
pub const ID_843742d54b5a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "OpenGearsetViewer",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.OpenGearsetViewer(System.Int32)"
);
pub const ABI_843742d54b5a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x44, 0x1c, 0x93, 0xc0, 0x8b, 0x9f, 0xec, 0xd4, 0xf8, 0x3b, 0xcc, 0x6c, 0x06, 0x26, 0x62, 0x48, 0xb1, 0x6b,
  0xc0, 0x5a, 0x47, 0x41, 0x4a, 0x1d, 0x1e, 0x2a, 0x8f, 0xae, 0xfe, 0x72, 0xb1
]);
pub const SPEC_843742d54b5a: BindingSpec = BindingSpec::new(
  ID_843742d54b5a,
  BindingKind::Direct,
  ABI_843742d54b5a,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_843742d54b5a {
  const SPEC: BindingSpec = SPEC_843742d54b5a;
}

pub struct Binding_6683f6f05dcf;
pub const ID_6683f6f05dcf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "ReassignGear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.ReassignGear(System.Int32)"
);
pub const ABI_6683f6f05dcf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0xcc, 0xe5, 0xf4, 0x3e, 0x7e, 0xea, 0x09, 0x02, 0xbd, 0x5c, 0x02, 0x37, 0xa0, 0x0e, 0x64, 0x9f, 0x45, 0xc7,
  0xbd, 0x24, 0xad, 0xa2, 0xec, 0xc1, 0xe2, 0xc1, 0x7a, 0x7f, 0x72, 0x25, 0x9f
]);
pub const SPEC_6683f6f05dcf: BindingSpec = BindingSpec::new(
  ID_6683f6f05dcf,
  BindingKind::Direct,
  ABI_6683f6f05dcf,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_6683f6f05dcf {
  const SPEC: BindingSpec = SPEC_6683f6f05dcf;
}

pub struct Binding_39c460e103cc;
pub const ID_39c460e103cc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "ReassignGearsetId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.ReassignGearsetId(System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_39c460e103cc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x65, 0x1d, 0xf2, 0x70, 0x7f, 0xfd, 0x59, 0x78, 0xe6, 0x09, 0x57, 0xc1, 0xc1, 0xe1, 0x68, 0x04, 0x57, 0xad,
  0x6b, 0x06, 0x44, 0xdd, 0x34, 0xf4, 0xb4, 0xd7, 0xf0, 0x54, 0x10, 0x8b, 0x00
]);
pub const SPEC_39c460e103cc: BindingSpec = BindingSpec::new(
  ID_39c460e103cc,
  BindingKind::Direct,
  ABI_39c460e103cc,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_39c460e103cc {
  const SPEC: BindingSpec = SPEC_39c460e103cc;
}

pub struct Binding_581df9e54e0f;
pub const ID_581df9e54e0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "ReassignSetNumber",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.ReassignSetNumber(System.Int32)~System.Boolean"
);
pub const ABI_581df9e54e0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x00, 0x48, 0x1c, 0x5c, 0x33, 0x8d, 0xe3, 0x16, 0xb6, 0xf7, 0x7f, 0x66, 0x5a, 0x15, 0xff, 0xf8, 0xdd, 0x62,
  0xb9, 0xd9, 0x50, 0x02, 0x99, 0xec, 0x22, 0xf8, 0x5a, 0x16, 0xd9, 0x21, 0x2b
]);
pub const SPEC_581df9e54e0f: BindingSpec = BindingSpec::new(
  ID_581df9e54e0f,
  BindingKind::Direct,
  ABI_581df9e54e0f,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_581df9e54e0f {
  const SPEC: BindingSpec = SPEC_581df9e54e0f;
}

pub struct Binding_431fcf6b8b7f;
pub const ID_431fcf6b8b7f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "UpdateGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.UpdateGearset(System.Int32)~System.Boolean"
);
pub const ABI_431fcf6b8b7f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xd4, 0x35, 0xea, 0xff, 0xf5, 0x81, 0x02, 0x85, 0xbf, 0xd0, 0xab, 0x4a, 0xd9, 0x54, 0x36, 0x1e, 0xc3, 0xa6,
  0xc3, 0x19, 0xcf, 0x0f, 0x75, 0x4a, 0x68, 0x11, 0x80, 0x2f, 0xc2, 0xa3, 0xf6
]);
pub const SPEC_431fcf6b8b7f: BindingSpec = BindingSpec::new(
  ID_431fcf6b8b7f,
  BindingKind::Direct,
  ABI_431fcf6b8b7f,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_431fcf6b8b7f {
  const SPEC: BindingSpec = SPEC_431fcf6b8b7f;
}

pub struct Binding_c0a7951827f5;
pub const ID_c0a7951827f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGearSet",
  "UpdateGearsetIfExistsOrCreateNew",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGearSet.UpdateGearsetIfExistsOrCreateNew(System.Int32)"
);
pub const ABI_c0a7951827f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x9e, 0xe8, 0x59, 0x9a, 0x08, 0x79, 0x12, 0xfd, 0xf1, 0x69, 0x67, 0x8b, 0x1c, 0x78, 0xcd, 0x03, 0x31, 0xed,
  0x30, 0xcf, 0x19, 0xda, 0xda, 0xde, 0x4f, 0x23, 0xd2, 0xdd, 0x1e, 0xc8, 0x75
]);
pub const SPEC_c0a7951827f5: BindingSpec = BindingSpec::new(
  ID_c0a7951827f5,
  BindingKind::Direct,
  ABI_c0a7951827f5,
  super::layouts_014::Layout_e18ef4de6eb2
);
impl Binding for Binding_c0a7951827f5 {
  const SPEC: BindingSpec = SPEC_c0a7951827f5;
}
