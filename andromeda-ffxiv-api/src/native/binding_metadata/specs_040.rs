#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_debec2e6fa55;
pub const ID_debec2e6fa55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "CloseInventory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.CloseInventory"
);
pub const ABI_debec2e6fa55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x89, 0xbf, 0x16, 0x87, 0xeb, 0x03, 0x1c, 0xf0, 0xf3, 0xa7, 0xf5, 0x7e, 0xd1, 0xa0, 0xe9, 0x67, 0x15, 0x4d,
  0x07, 0x9c, 0xe4, 0x96, 0xb3, 0x5a, 0xcf, 0xb4, 0x2b, 0xfa, 0xe5, 0xf2, 0x3d
]);
pub const SPEC_debec2e6fa55: BindingSpec = BindingSpec::new(
  ID_debec2e6fa55,
  BindingKind::Virtual,
  ABI_debec2e6fa55,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_debec2e6fa55 {
  const SPEC: BindingSpec = SPEC_debec2e6fa55;
}

pub struct Binding_828371a2695c;
pub const ID_828371a2695c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "EnterGPose",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.EnterGPose~System.Boolean"
);
pub const ABI_828371a2695c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x42, 0x14, 0xd6, 0x14, 0x6c, 0x88, 0xab, 0xb4, 0x8e, 0xe6, 0x09, 0x3a, 0x6f, 0x61, 0x61, 0x7e, 0x83, 0x62,
  0x36, 0x16, 0xca, 0x14, 0x75, 0xee, 0xc5, 0x99, 0x79, 0x11, 0x79, 0x1e, 0x0a
]);
pub const SPEC_828371a2695c: BindingSpec = BindingSpec::new(
  ID_828371a2695c,
  BindingKind::Virtual,
  ABI_828371a2695c,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_828371a2695c {
  const SPEC: BindingSpec = SPEC_828371a2695c;
}

pub struct Binding_5c5261177f61;
pub const ID_5c5261177f61: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "EnterIdleCam",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.EnterIdleCam(System.Byte,System.UInt64)"
);
pub const ABI_5c5261177f61: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xe4, 0xde, 0xfb, 0xb4, 0x70, 0xec, 0x68, 0xfb, 0xc1, 0x2b, 0xbb, 0xea, 0x0f, 0x66, 0x59, 0xb9, 0x28, 0xf9,
  0xef, 0x09, 0xf5, 0x91, 0x55, 0xdb, 0x38, 0x7b, 0xfd, 0x61, 0xc8, 0x1d, 0x39
]);
pub const SPEC_5c5261177f61: BindingSpec = BindingSpec::new(
  ID_5c5261177f61,
  BindingKind::Virtual,
  ABI_5c5261177f61,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_5c5261177f61 {
  const SPEC: BindingSpec = SPEC_5c5261177f61;
}

pub struct Binding_0e9143f570a1;
pub const ID_0e9143f570a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ExecuteMainCommand",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ExecuteMainCommand(System.UInt32)"
);
pub const ABI_0e9143f570a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0x9f, 0xce, 0x9a, 0x8a, 0x03, 0x99, 0xe9, 0xc6, 0x89, 0x3b, 0x6d, 0x96, 0x3a, 0x02, 0x61, 0xe9, 0xea, 0x15,
  0x0d, 0x53, 0xe7, 0xea, 0x16, 0xa6, 0xbc, 0x58, 0xe9, 0x1a, 0xa9, 0xde, 0x24
]);
pub const SPEC_0e9143f570a1: BindingSpec = BindingSpec::new(
  ID_0e9143f570a1,
  BindingKind::Virtual,
  ABI_0e9143f570a1,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_0e9143f570a1 {
  const SPEC: BindingSpec = SPEC_0e9143f570a1;
}

pub struct Binding_d33f38621a04;
pub const ID_d33f38621a04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ExitGPose",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ExitGPose"
);
pub const ABI_d33f38621a04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xa2, 0xff, 0x53, 0xa4, 0x04, 0x7b, 0xdc, 0x38, 0xca, 0x59, 0x6f, 0x6e, 0x4e, 0x6b, 0xba, 0x05, 0x6f, 0xc2,
  0x03, 0xec, 0x85, 0xb0, 0xf3, 0xea, 0x2b, 0x75, 0x9a, 0x3c, 0xa8, 0x0c, 0x2b
]);
pub const SPEC_d33f38621a04: BindingSpec = BindingSpec::new(
  ID_d33f38621a04,
  BindingKind::Virtual,
  ABI_d33f38621a04,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d33f38621a04 {
  const SPEC: BindingSpec = SPEC_d33f38621a04;
}

pub struct Binding_321d5241c70d;
pub const ID_321d5241c70d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ExitGame",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ExitGame"
);
pub const ABI_321d5241c70d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0xbf, 0x9a, 0xd3, 0xc4, 0x7e, 0x3d, 0xfe, 0x37, 0x3b, 0x4e, 0x66, 0x27, 0x68, 0xe0, 0x9a, 0xcd, 0x30, 0xe8,
  0x25, 0x8f, 0xea, 0xff, 0xf9, 0xcd, 0x41, 0x0e, 0x01, 0xda, 0x60, 0xe3, 0xc6
]);
pub const SPEC_321d5241c70d: BindingSpec = BindingSpec::new(
  ID_321d5241c70d,
  BindingKind::Virtual,
  ABI_321d5241c70d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_321d5241c70d {
  const SPEC: BindingSpec = SPEC_321d5241c70d;
}

pub struct Binding_d7f9cc16f8c8;
pub const ID_d7f9cc16f8c8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ExitIdleCam",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ExitIdleCam"
);
pub const ABI_d7f9cc16f8c8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0x09, 0x23, 0x8d, 0xf8, 0xe5, 0x45, 0x80, 0x57, 0x7e, 0xc2, 0x47, 0xb6, 0xe9, 0xdb, 0xc4, 0x54, 0x8f, 0x8f,
  0xf2, 0xaf, 0xd0, 0x81, 0x4b, 0x19, 0xc9, 0xe9, 0xef, 0x98, 0x72, 0x90, 0xf0
]);
pub const SPEC_d7f9cc16f8c8: BindingSpec = BindingSpec::new(
  ID_d7f9cc16f8c8,
  BindingKind::Virtual,
  ABI_d7f9cc16f8c8,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d7f9cc16f8c8 {
  const SPEC: BindingSpec = SPEC_d7f9cc16f8c8;
}

pub struct Binding_fae8df8c6cd2;
pub const ID_fae8df8c6cd2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAchievementListModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAchievementListModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.AchievementListModule*"
);
pub const ABI_fae8df8c6cd2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x46, 0x92, 0xd7, 0x50, 0xd4, 0x61, 0x26, 0xf1, 0x39, 0x72, 0xca, 0xb4, 0xe3, 0xc8, 0xfd, 0x64, 0x17, 0x0e,
  0xa7, 0xdb, 0xe0, 0x14, 0xee, 0x7e, 0x4f, 0x08, 0xde, 0x25, 0x7a, 0x64, 0x34
]);
pub const SPEC_fae8df8c6cd2: BindingSpec = BindingSpec::new(
  ID_fae8df8c6cd2,
  BindingKind::Virtual,
  ABI_fae8df8c6cd2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_fae8df8c6cd2 {
  const SPEC: BindingSpec = SPEC_fae8df8c6cd2;
}

pub struct Binding_03634c5cd43a;
pub const ID_03634c5cd43a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAcquaintanceModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAcquaintanceModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.AcquaintanceModule*"
);
pub const ABI_03634c5cd43a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xd7, 0x99, 0x73, 0xdd, 0xf0, 0xd8, 0xc6, 0xad, 0x71, 0xed, 0x1d, 0x84, 0x5f, 0x93, 0x60, 0x25, 0xf9, 0x3c,
  0x49, 0xa8, 0xea, 0x33, 0x9b, 0x77, 0x9e, 0x5b, 0x43, 0xa1, 0x3a, 0x08, 0x34
]);
pub const SPEC_03634c5cd43a: BindingSpec = BindingSpec::new(
  ID_03634c5cd43a,
  BindingKind::Virtual,
  ABI_03634c5cd43a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_03634c5cd43a {
  const SPEC: BindingSpec = SPEC_03634c5cd43a;
}

pub struct Binding_0d30eefa0125;
pub const ID_0d30eefa0125: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetActionModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetActionModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ActionModule*"
);
pub const ABI_0d30eefa0125: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x59, 0x27, 0xf1, 0x52, 0xfe, 0xa8, 0x92, 0xa7, 0x81, 0xd6, 0xee, 0x92, 0x27, 0x3b, 0xe8, 0x6a, 0x88, 0xca,
  0xf9, 0xd2, 0x5f, 0x3f, 0x07, 0x57, 0xa0, 0x20, 0x59, 0xdf, 0x5a, 0x97, 0x3d
]);
pub const SPEC_0d30eefa0125: BindingSpec = BindingSpec::new(
  ID_0d30eefa0125,
  BindingKind::Virtual,
  ABI_0d30eefa0125,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_0d30eefa0125 {
  const SPEC: BindingSpec = SPEC_0d30eefa0125;
}

pub struct Binding_6ea59ff9c565;
pub const ID_6ea59ff9c565: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAddonConfig",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAddonConfig~FFXIVClientStructs.FFXIV.Client.UI.Misc.AddonConfig*"
);
pub const ABI_6ea59ff9c565: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0xcf, 0x23, 0x31, 0xfb, 0x3b, 0xaa, 0xe1, 0xef, 0x9c, 0xfa, 0x67, 0xe8, 0xdb, 0x32, 0x4c, 0xe9, 0xd3, 0xfd,
  0x63, 0x17, 0xc5, 0x58, 0xf3, 0x77, 0xd6, 0xd7, 0x91, 0x51, 0x4b, 0x14, 0x6b
]);
pub const SPEC_6ea59ff9c565: BindingSpec = BindingSpec::new(
  ID_6ea59ff9c565,
  BindingKind::Virtual,
  ABI_6ea59ff9c565,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6ea59ff9c565 {
  const SPEC: BindingSpec = SPEC_6ea59ff9c565;
}

pub struct Binding_d1e7d55bf04d;
pub const ID_d1e7d55bf04d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAdventureNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAdventureNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.AdventureNoteModule*"
);
pub const ABI_d1e7d55bf04d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xf7, 0x2d, 0x4a, 0x75, 0x9d, 0xb7, 0x1f, 0xd5, 0x34, 0x63, 0xa6, 0xb5, 0xbc, 0x44, 0x07, 0xde, 0xb2, 0xdb,
  0xec, 0x65, 0x92, 0x17, 0xe2, 0x67, 0xbd, 0xe5, 0xf7, 0x97, 0xbf, 0x3c, 0xa9
]);
pub const SPEC_d1e7d55bf04d: BindingSpec = BindingSpec::new(
  ID_d1e7d55bf04d,
  BindingKind::Virtual,
  ABI_d1e7d55bf04d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d1e7d55bf04d {
  const SPEC: BindingSpec = SPEC_d1e7d55bf04d;
}

pub struct Binding_9f23851e84b6;
pub const ID_9f23851e84b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAgentHelpers",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAgentHelpers~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHelpers*"
);
pub const ABI_9f23851e84b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0xba, 0x3f, 0x94, 0x9a, 0x76, 0xe7, 0x48, 0xab, 0x20, 0xf2, 0xbd, 0x91, 0x18, 0x2b, 0x3a, 0x65, 0xd3, 0xce,
  0x86, 0x94, 0xd8, 0x2f, 0xcd, 0xb5, 0x42, 0x79, 0xb6, 0xfe, 0xf2, 0x35, 0x44
]);
pub const SPEC_9f23851e84b6: BindingSpec = BindingSpec::new(
  ID_9f23851e84b6,
  BindingKind::Virtual,
  ABI_9f23851e84b6,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_9f23851e84b6 {
  const SPEC: BindingSpec = SPEC_9f23851e84b6;
}

pub struct Binding_84451f1ff796;
pub const ID_84451f1ff796: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAgentModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAgentModule~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule*"
);
pub const ABI_84451f1ff796: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0x05, 0xec, 0x29, 0xad, 0xc2, 0x9d, 0x08, 0x60, 0x03, 0x27, 0x26, 0x6b, 0x3e, 0x40, 0x66, 0x0d, 0x5f, 0xce,
  0x48, 0x19, 0x5f, 0x9a, 0xa3, 0xb2, 0x69, 0xd2, 0xcb, 0xf9, 0x2b, 0xbd, 0x48
]);
pub const SPEC_84451f1ff796: BindingSpec = BindingSpec::new(
  ID_84451f1ff796,
  BindingKind::Virtual,
  ABI_84451f1ff796,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_84451f1ff796 {
  const SPEC: BindingSpec = SPEC_84451f1ff796;
}

pub struct Binding_e13d8bbe1268;
pub const ID_e13d8bbe1268: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAkatsukiNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAkatsukiNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.AkatsukiNoteModule*"
);
pub const ABI_e13d8bbe1268: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xc2, 0xc2, 0xf4, 0xfb, 0x05, 0x5e, 0x38, 0x19, 0x22, 0x7a, 0xce, 0x17, 0x3f, 0x86, 0x08, 0x17, 0xc5, 0x8c,
  0x4c, 0xaa, 0xee, 0xfc, 0x3c, 0xc4, 0xf7, 0xd1, 0x03, 0xfe, 0xce, 0x6f, 0x5c
]);
pub const SPEC_e13d8bbe1268: BindingSpec = BindingSpec::new(
  ID_e13d8bbe1268,
  BindingKind::Virtual,
  ABI_e13d8bbe1268,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e13d8bbe1268 {
  const SPEC: BindingSpec = SPEC_e13d8bbe1268;
}

pub struct Binding_9d9b9aab9709;
pub const ID_9d9b9aab9709: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetAozNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetAozNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.AozNoteModule*"
);
pub const ABI_9d9b9aab9709: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0xc6, 0xaf, 0x67, 0xaa, 0x29, 0xd0, 0x56, 0xfa, 0xb6, 0xf4, 0x24, 0xfd, 0x2c, 0x92, 0x0e, 0xd7, 0x42, 0x20,
  0xf2, 0xbd, 0xbf, 0x3a, 0x4e, 0x98, 0xa0, 0x8c, 0xff, 0xae, 0x65, 0xd7, 0xd5
]);
pub const SPEC_9d9b9aab9709: BindingSpec = BindingSpec::new(
  ID_9d9b9aab9709,
  BindingKind::Virtual,
  ABI_9d9b9aab9709,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_9d9b9aab9709 {
  const SPEC: BindingSpec = SPEC_9d9b9aab9709;
}

pub struct Binding_a5d59713fa70;
pub const ID_a5d59713fa70: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetBannerModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetBannerModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule*"
);
pub const ABI_a5d59713fa70: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x0c, 0x28, 0x54, 0xd2, 0x7c, 0x5b, 0x7e, 0x87, 0x32, 0xd3, 0xb5, 0x03, 0x33, 0x8c, 0xf4, 0x81, 0xdf, 0x19,
  0xf9, 0xa0, 0xfa, 0x9d, 0x27, 0xf3, 0xb0, 0x07, 0x64, 0x51, 0xec, 0x86, 0x0f
]);
pub const SPEC_a5d59713fa70: BindingSpec = BindingSpec::new(
  ID_a5d59713fa70,
  BindingKind::Virtual,
  ABI_a5d59713fa70,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_a5d59713fa70 {
  const SPEC: BindingSpec = SPEC_a5d59713fa70;
}

pub struct Binding_7c26b7bf4f28;
pub const ID_7c26b7bf4f28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetCatalogSearchBookmarkModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetCatalogSearchBookmarkModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.CatalogSearchBookmarkModule*"
);
pub const ABI_7c26b7bf4f28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x85, 0x39, 0x81, 0x00, 0xf4, 0x64, 0x2b, 0x10, 0x08, 0x07, 0x69, 0xdf, 0x25, 0xc9, 0xfe, 0x37, 0x23, 0xc4,
  0x38, 0xf8, 0x6d, 0x15, 0xb1, 0xb4, 0x1c, 0xd3, 0xdf, 0x90, 0x4d, 0xc2, 0x15
]);
pub const SPEC_7c26b7bf4f28: BindingSpec = BindingSpec::new(
  ID_7c26b7bf4f28,
  BindingKind::Virtual,
  ABI_7c26b7bf4f28,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7c26b7bf4f28 {
  const SPEC: BindingSpec = SPEC_7c26b7bf4f28;
}

pub struct Binding_c899b246b030;
pub const ID_c899b246b030: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetConfigModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetConfigModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule*"
);
pub const ABI_c899b246b030: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x50, 0x51, 0xb0, 0x73, 0x33, 0xe4, 0x78, 0xfb, 0x3e, 0xe4, 0xa3, 0xc6, 0xd4, 0xc1, 0xf2, 0x06, 0x1a, 0x55,
  0xa6, 0x9c, 0xe9, 0x34, 0xb1, 0x49, 0x9a, 0x89, 0xc2, 0x4b, 0x4c, 0xf5, 0xf7
]);
pub const SPEC_c899b246b030: BindingSpec = BindingSpec::new(
  ID_c899b246b030,
  BindingKind::Virtual,
  ABI_c899b246b030,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_c899b246b030 {
  const SPEC: BindingSpec = SPEC_c899b246b030;
}

pub struct Binding_2b250eab8704;
pub const ID_2b250eab8704: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetCraftModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetCraftModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.CraftModule*"
);
pub const ABI_2b250eab8704: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0x61, 0x7b, 0xa6, 0xac, 0x1b, 0x86, 0xb0, 0xca, 0xd8, 0xcd, 0xe6, 0x10, 0x64, 0x04, 0x90, 0xa3, 0x76, 0x8c,
  0xfa, 0x5b, 0x5b, 0x6d, 0x68, 0xde, 0x96, 0xd6, 0xc1, 0x15, 0x0c, 0x29, 0x29
]);
pub const SPEC_2b250eab8704: BindingSpec = BindingSpec::new(
  ID_2b250eab8704,
  BindingKind::Virtual,
  ABI_2b250eab8704,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_2b250eab8704 {
  const SPEC: BindingSpec = SPEC_2b250eab8704;
}

pub struct Binding_374bfa1fa77f;
pub const ID_374bfa1fa77f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetCrossWorldLinkShellModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetCrossWorldLinkShellModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.CrossWorldLinkShellModule*"
);
pub const ABI_374bfa1fa77f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x62, 0x31, 0x49, 0xbd, 0x09, 0x00, 0x7e, 0x73, 0x74, 0x78, 0x42, 0xce, 0x61, 0x34, 0x81, 0xc0, 0x26, 0x17,
  0xbd, 0x7f, 0x3a, 0xb3, 0xb6, 0xcb, 0xb9, 0xf3, 0x49, 0x12, 0xed, 0x9d, 0xef
]);
pub const SPEC_374bfa1fa77f: BindingSpec = BindingSpec::new(
  ID_374bfa1fa77f,
  BindingKind::Virtual,
  ABI_374bfa1fa77f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_374bfa1fa77f {
  const SPEC: BindingSpec = SPEC_374bfa1fa77f;
}

pub struct Binding_2a0edf64845b;
pub const ID_2a0edf64845b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetDataCenterHelper",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetDataCenterHelper~FFXIVClientStructs.FFXIV.Client.UI.Misc.DataCenterHelper*"
);
pub const ABI_2a0edf64845b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x5d, 0xd6, 0x18, 0x14, 0x72, 0x18, 0x41, 0xa8, 0xff, 0x75, 0x64, 0x33, 0x3b, 0xaf, 0xba, 0x1d, 0x7a, 0xae,
  0x65, 0xd7, 0xed, 0xc5, 0x89, 0x57, 0xa2, 0x5a, 0xea, 0xf1, 0x0a, 0xd9, 0x68
]);
pub const SPEC_2a0edf64845b: BindingSpec = BindingSpec::new(
  ID_2a0edf64845b,
  BindingKind::Virtual,
  ABI_2a0edf64845b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_2a0edf64845b {
  const SPEC: BindingSpec = SPEC_2a0edf64845b;
}

pub struct Binding_6e3ba2ed3d72;
pub const ID_6e3ba2ed3d72: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetDescriptionModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetDescriptionModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.DescriptionModule*"
);
pub const ABI_6e3ba2ed3d72: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xe3, 0x51, 0x27, 0xfb, 0xb6, 0xfc, 0x14, 0x9b, 0x97, 0xfa, 0xbc, 0x1c, 0xf7, 0xdb, 0x4e, 0xb2, 0x8b, 0xf1,
  0xd7, 0x3a, 0xe9, 0x41, 0x2f, 0x45, 0xe8, 0x3b, 0x3d, 0x96, 0x9f, 0x50, 0xf5
]);
pub const SPEC_6e3ba2ed3d72: BindingSpec = BindingSpec::new(
  ID_6e3ba2ed3d72,
  BindingKind::Virtual,
  ABI_6e3ba2ed3d72,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6e3ba2ed3d72 {
  const SPEC: BindingSpec = SPEC_6e3ba2ed3d72;
}

pub struct Binding_9f40456548b3;
pub const ID_9f40456548b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetEmjModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetEmjModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.EmjModule*"
);
pub const ABI_9f40456548b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0xea, 0x70, 0x16, 0x71, 0xfd, 0xe9, 0xcc, 0x89, 0x7b, 0xc5, 0x3b, 0x64, 0x3e, 0xed, 0xb6, 0x26, 0x36, 0xc1,
  0x5b, 0xbd, 0xfb, 0x3e, 0x20, 0x54, 0xaf, 0xb6, 0x62, 0xf8, 0x7d, 0x31, 0xc5
]);
pub const SPEC_9f40456548b3: BindingSpec = BindingSpec::new(
  ID_9f40456548b3,
  BindingKind::Virtual,
  ABI_9f40456548b3,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_9f40456548b3 {
  const SPEC: BindingSpec = SPEC_9f40456548b3;
}

pub struct Binding_e08d44d5fd36;
pub const ID_e08d44d5fd36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetEmoteHistoryModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetEmoteHistoryModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule*"
);
pub const ABI_e08d44d5fd36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x60, 0x41, 0xfc, 0xcd, 0x01, 0x1e, 0xa9, 0x0a, 0x67, 0x9f, 0x65, 0x3e, 0x50, 0x33, 0x26, 0x51, 0x7e, 0xab,
  0xd3, 0xdf, 0x16, 0x10, 0x48, 0x4d, 0x0f, 0xf6, 0x1c, 0x7a, 0x2e, 0x64, 0xc8
]);
pub const SPEC_e08d44d5fd36: BindingSpec = BindingSpec::new(
  ID_e08d44d5fd36,
  BindingKind::Virtual,
  ABI_e08d44d5fd36,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e08d44d5fd36 {
  const SPEC: BindingSpec = SPEC_e08d44d5fd36;
}

pub struct Binding_58621ffe13cd;
pub const ID_58621ffe13cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetExcelModuleInterface",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetExcelModuleInterface~FFXIVClientStructs.FFXIV.Component.Excel.ExcelModuleInterface*"
);
pub const ABI_58621ffe13cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x96, 0xe4, 0xdd, 0x09, 0x2d, 0x81, 0x27, 0xaa, 0x91, 0x56, 0xf1, 0xf4, 0xdd, 0x5c, 0x14, 0x29, 0x99, 0xde,
  0xfa, 0x93, 0xf2, 0xf1, 0x18, 0xf1, 0xd2, 0x97, 0x76, 0x7c, 0xc8, 0xfe, 0x7a
]);
pub const SPEC_58621ffe13cd: BindingSpec = BindingSpec::new(
  ID_58621ffe13cd,
  BindingKind::Virtual,
  ABI_58621ffe13cd,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_58621ffe13cd {
  const SPEC: BindingSpec = SPEC_58621ffe13cd;
}

pub struct Binding_babecc311b00;
pub const ID_babecc311b00: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetExtraCommandHelper",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetExtraCommandHelper~FFXIVClientStructs.FFXIV.Client.UI.Misc.ExtraCommandHelper*"
);
pub const ABI_babecc311b00: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xc5, 0x5f, 0x8a, 0x96, 0x2c, 0xa2, 0x63, 0x80, 0x3c, 0x59, 0x7c, 0x4f, 0x6e, 0x24, 0x65, 0xc3, 0x72, 0x88,
  0xab, 0x06, 0x20, 0x24, 0xd6, 0x4f, 0x3a, 0x71, 0xa2, 0xb8, 0xbb, 0x02, 0xa9
]);
pub const SPEC_babecc311b00: BindingSpec = BindingSpec::new(
  ID_babecc311b00,
  BindingKind::Virtual,
  ABI_babecc311b00,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_babecc311b00 {
  const SPEC: BindingSpec = SPEC_babecc311b00;
}

pub struct Binding_ca7e08a0f4f5;
pub const ID_ca7e08a0f4f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetFieldMarkerModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetFieldMarkerModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.FieldMarkerModule*"
);
pub const ABI_ca7e08a0f4f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xe7, 0xa5, 0x19, 0xbf, 0x98, 0x81, 0xf9, 0x83, 0x21, 0x8a, 0x40, 0x7c, 0xf2, 0x3e, 0xdb, 0xe8, 0x05, 0x77,
  0x18, 0x6d, 0xf4, 0x22, 0xcb, 0xfb, 0xdc, 0x4d, 0x5e, 0x8d, 0x53, 0x84, 0xd8
]);
pub const SPEC_ca7e08a0f4f5: BindingSpec = BindingSpec::new(
  ID_ca7e08a0f4f5,
  BindingKind::Virtual,
  ABI_ca7e08a0f4f5,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ca7e08a0f4f5 {
  const SPEC: BindingSpec = SPEC_ca7e08a0f4f5;
}

pub struct Binding_1bfae05bd8e6;
pub const ID_1bfae05bd8e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetFishingModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetFishingModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.FishingModule*"
);
pub const ABI_1bfae05bd8e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0xc6, 0xff, 0x94, 0xe3, 0x6c, 0xcd, 0x41, 0xd2, 0x13, 0x88, 0x44, 0xa9, 0x9e, 0x8e, 0x3e, 0xd1, 0x4f, 0xad,
  0xf3, 0x02, 0xe1, 0xd9, 0xa5, 0x2b, 0x52, 0x95, 0xe5, 0x05, 0x35, 0x60, 0xc6
]);
pub const SPEC_1bfae05bd8e6: BindingSpec = BindingSpec::new(
  ID_1bfae05bd8e6,
  BindingKind::Virtual,
  ABI_1bfae05bd8e6,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1bfae05bd8e6 {
  const SPEC: BindingSpec = SPEC_1bfae05bd8e6;
}

pub struct Binding_5e9d4505ac0d;
pub const ID_5e9d4505ac0d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetFlagStatusModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetFlagStatusModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.FlagStatusModule*"
);
pub const ABI_5e9d4505ac0d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0xb7, 0x29, 0x04, 0xa3, 0x62, 0xc7, 0xf1, 0x51, 0xac, 0xb4, 0xe2, 0xb5, 0x10, 0x1a, 0x3e, 0xef, 0xb4, 0x20,
  0x24, 0xdc, 0xb0, 0xdf, 0x7e, 0x60, 0xe3, 0xd5, 0xe1, 0xaa, 0xa4, 0x6c, 0x62
]);
pub const SPEC_5e9d4505ac0d: BindingSpec = BindingSpec::new(
  ID_5e9d4505ac0d,
  BindingKind::Virtual,
  ABI_5e9d4505ac0d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_5e9d4505ac0d {
  const SPEC: BindingSpec = SPEC_5e9d4505ac0d;
}

pub struct Binding_006b17216409;
pub const ID_006b17216409: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetGlassesModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetGlassesModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.GlassesModule*"
);
pub const ABI_006b17216409: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x7b, 0xd9, 0x29, 0xdb, 0x46, 0x86, 0xf3, 0x4a, 0x6a, 0xc9, 0x1d, 0x6b, 0xb8, 0xe9, 0x94, 0xe4, 0x08, 0xc1,
  0x47, 0xa1, 0xf3, 0x1a, 0x44, 0x78, 0xb4, 0xbe, 0x75, 0xec, 0x14, 0x1d, 0xf1
]);
pub const SPEC_006b17216409: BindingSpec = BindingSpec::new(
  ID_006b17216409,
  BindingKind::Virtual,
  ABI_006b17216409,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_006b17216409 {
  const SPEC: BindingSpec = SPEC_006b17216409;
}

pub struct Binding_5f42bcd2ad51;
pub const ID_5f42bcd2ad51: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetGoldSaucerModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetGoldSaucerModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule*"
);
pub const ABI_5f42bcd2ad51: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x61, 0xf6, 0x0a, 0x48, 0xa3, 0x2e, 0x3b, 0x68, 0xb7, 0x10, 0x5d, 0x11, 0xaa, 0xd7, 0xab, 0x67, 0xc1, 0xbb,
  0xe4, 0x3a, 0x04, 0xd6, 0xf0, 0x51, 0x61, 0x8a, 0xcb, 0x01, 0x6a, 0x0f, 0x7b
]);
pub const SPEC_5f42bcd2ad51: BindingSpec = BindingSpec::new(
  ID_5f42bcd2ad51,
  BindingKind::Virtual,
  ABI_5f42bcd2ad51,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_5f42bcd2ad51 {
  const SPEC: BindingSpec = SPEC_5f42bcd2ad51;
}

pub struct Binding_25baa95a78a1;
pub const ID_25baa95a78a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetGroupPoseModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetGroupPoseModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseModule*"
);
pub const ABI_25baa95a78a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xb5, 0x43, 0x29, 0xd1, 0x4a, 0x5c, 0x6a, 0x43, 0xc1, 0x39, 0x44, 0x94, 0x24, 0xa9, 0x9f, 0x2a, 0x6d, 0x01,
  0x0d, 0xa6, 0x0c, 0xf2, 0x8e, 0x44, 0x19, 0xa0, 0xda, 0x49, 0x5d, 0x17, 0x66
]);
pub const SPEC_25baa95a78a1: BindingSpec = BindingSpec::new(
  ID_25baa95a78a1,
  BindingKind::Virtual,
  ABI_25baa95a78a1,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_25baa95a78a1 {
  const SPEC: BindingSpec = SPEC_25baa95a78a1;
}

pub struct Binding_ad5af22060e8;
pub const ID_ad5af22060e8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetGroupPoseStampModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetGroupPoseStampModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.GroupPoseStampModule*"
);
pub const ABI_ad5af22060e8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xa9, 0xea, 0x7b, 0x92, 0x7f, 0xc7, 0x8d, 0x83, 0x2f, 0x01, 0x24, 0xe5, 0xda, 0xd3, 0xc6, 0x00, 0xf6, 0xc7,
  0x73, 0xa8, 0xd8, 0x32, 0xb7, 0x67, 0xa1, 0xb6, 0x6d, 0x79, 0x39, 0xdb, 0x6a
]);
pub const SPEC_ad5af22060e8: BindingSpec = BindingSpec::new(
  ID_ad5af22060e8,
  BindingKind::Virtual,
  ABI_ad5af22060e8,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ad5af22060e8 {
  const SPEC: BindingSpec = SPEC_ad5af22060e8;
}

pub struct Binding_0aaa9e0781c5;
pub const ID_0aaa9e0781c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetInfoModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetInfoModule~FFXIVClientStructs.FFXIV.Client.UI.Info.InfoModule*"
);
pub const ABI_0aaa9e0781c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xcb, 0x19, 0x33, 0xf1, 0x76, 0xd9, 0x2d, 0x99, 0x5f, 0x15, 0xea, 0xd3, 0x36, 0x8b, 0x92, 0xd9, 0xb0, 0xaf,
  0x18, 0x13, 0x1f, 0x01, 0x6a, 0xc7, 0x7b, 0x91, 0xfd, 0x39, 0x8d, 0xe3, 0x3c
]);
pub const SPEC_0aaa9e0781c5: BindingSpec = BindingSpec::new(
  ID_0aaa9e0781c5,
  BindingKind::Virtual,
  ABI_0aaa9e0781c5,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_0aaa9e0781c5 {
  const SPEC: BindingSpec = SPEC_0aaa9e0781c5;
}

pub struct Binding_6324376afc69;
pub const ID_6324376afc69: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetInputTimerModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetInputTimerModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.InputTimerModule*"
);
pub const ABI_6324376afc69: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x8a, 0x34, 0xb3, 0xca, 0xf3, 0xdf, 0x6a, 0x5d, 0x22, 0x0b, 0x5b, 0xd9, 0xc8, 0xb5, 0x6d, 0x7d, 0xec, 0xea,
  0x6a, 0x55, 0x1f, 0xeb, 0x84, 0x65, 0x2a, 0xab, 0x93, 0x6f, 0xea, 0xf8, 0x76
]);
pub const SPEC_6324376afc69: BindingSpec = BindingSpec::new(
  ID_6324376afc69,
  BindingKind::Virtual,
  ABI_6324376afc69,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6324376afc69 {
  const SPEC: BindingSpec = SPEC_6324376afc69;
}

pub struct Binding_36b9203d741a;
pub const ID_36b9203d741a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetItemContextCustomizeModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetItemContextCustomizeModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemContextCustomizeModule*"
);
pub const ABI_36b9203d741a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x24, 0x7a, 0xf3, 0x06, 0x55, 0x09, 0x90, 0x8f, 0x4d, 0x57, 0xab, 0xc4, 0x73, 0x4e, 0x65, 0xdc, 0x43, 0xb9,
  0x1f, 0x06, 0x31, 0x7c, 0xc4, 0x95, 0xa4, 0x08, 0x77, 0xc7, 0x59, 0x8b, 0x82
]);
pub const SPEC_36b9203d741a: BindingSpec = BindingSpec::new(
  ID_36b9203d741a,
  BindingKind::Virtual,
  ABI_36b9203d741a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_36b9203d741a {
  const SPEC: BindingSpec = SPEC_36b9203d741a;
}

pub struct Binding_d770298c7e11;
pub const ID_d770298c7e11: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetItemFinderModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetItemFinderModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemFinderModule*"
);
pub const ABI_d770298c7e11: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x28, 0xd5, 0xa6, 0x37, 0xee, 0x1d, 0x74, 0x38, 0x2c, 0x4a, 0x81, 0x9d, 0x7e, 0x83, 0xd6, 0xae, 0x7d, 0x04,
  0xf3, 0x3e, 0x08, 0xb5, 0xc8, 0xd8, 0x24, 0xa0, 0x13, 0x17, 0x34, 0xba, 0x86
]);
pub const SPEC_d770298c7e11: BindingSpec = BindingSpec::new(
  ID_d770298c7e11,
  BindingKind::Virtual,
  ABI_d770298c7e11,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d770298c7e11 {
  const SPEC: BindingSpec = SPEC_d770298c7e11;
}

pub struct Binding_7390b27123cd;
pub const ID_7390b27123cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetItemOrderModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetItemOrderModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemOrderModule*"
);
pub const ABI_7390b27123cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x78, 0x17, 0xb3, 0x18, 0xb1, 0xfa, 0x29, 0x76, 0xbd, 0xb0, 0xfa, 0x88, 0x24, 0x21, 0x77, 0xa4, 0xb6, 0xc0,
  0x4b, 0xe3, 0x25, 0xe6, 0xc1, 0x23, 0x70, 0x15, 0x34, 0xb6, 0x7a, 0x32, 0x05
]);
pub const SPEC_7390b27123cd: BindingSpec = BindingSpec::new(
  ID_7390b27123cd,
  BindingKind::Virtual,
  ABI_7390b27123cd,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7390b27123cd {
  const SPEC: BindingSpec = SPEC_7390b27123cd;
}

pub struct Binding_1549f507df19;
pub const ID_1549f507df19: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetJobHudManualHelper",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetJobHudManualHelper~FFXIVClientStructs.FFXIV.Client.UI.Misc.JobHudManualHelper*"
);
pub const ABI_1549f507df19: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x17, 0x43, 0xa6, 0xb7, 0xe1, 0xe4, 0xa3, 0xce, 0x2d, 0x0f, 0x61, 0xde, 0xe3, 0xff, 0xb7, 0x16, 0xb4, 0x70,
  0x14, 0x04, 0x57, 0xfb, 0x75, 0x1a, 0xce, 0xdf, 0xd3, 0x00, 0xb5, 0x40, 0xf4
]);
pub const SPEC_1549f507df19: BindingSpec = BindingSpec::new(
  ID_1549f507df19,
  BindingKind::Virtual,
  ABI_1549f507df19,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1549f507df19 {
  const SPEC: BindingSpec = SPEC_1549f507df19;
}

pub struct Binding_3d309b9a6a68;
pub const ID_3d309b9a6a68: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetLetterDataModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetLetterDataModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.LetterDataModule*"
);
pub const ABI_3d309b9a6a68: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x80, 0xd8, 0x81, 0x60, 0x6d, 0x06, 0x47, 0xfe, 0xac, 0xf7, 0x99, 0x00, 0x5b, 0x09, 0x34, 0x2e, 0x6f, 0x76,
  0x63, 0xa7, 0xe3, 0x29, 0xec, 0x8b, 0x1b, 0x47, 0x7f, 0x70, 0x4c, 0xf2, 0xfe
]);
pub const SPEC_3d309b9a6a68: BindingSpec = BindingSpec::new(
  ID_3d309b9a6a68,
  BindingKind::Virtual,
  ABI_3d309b9a6a68,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_3d309b9a6a68 {
  const SPEC: BindingSpec = SPEC_3d309b9a6a68;
}

pub struct Binding_7177d16f4186;
pub const ID_7177d16f4186: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetLogFilterConfig",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetLogFilterConfig~FFXIVClientStructs.FFXIV.Client.UI.Misc.LogFilterConfig*"
);
pub const ABI_7177d16f4186: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x14, 0x9e, 0x39, 0x54, 0x97, 0x3c, 0x7e, 0x1c, 0xff, 0xd8, 0x51, 0x43, 0xd3, 0x83, 0xb1, 0x89, 0x8f, 0xfd,
  0xbc, 0xc6, 0xb5, 0x77, 0x9d, 0x38, 0x1c, 0xfe, 0x29, 0xc2, 0x86, 0x67, 0x22
]);
pub const SPEC_7177d16f4186: BindingSpec = BindingSpec::new(
  ID_7177d16f4186,
  BindingKind::Virtual,
  ABI_7177d16f4186,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7177d16f4186 {
  const SPEC: BindingSpec = SPEC_7177d16f4186;
}

pub struct Binding_45f1e5192015;
pub const ID_45f1e5192015: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMJICraftworksPresetModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMJICraftworksPresetModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MJICraftworksPresetModule*"
);
pub const ABI_45f1e5192015: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x69, 0x52, 0x5b, 0xdd, 0xba, 0x35, 0x1c, 0x63, 0x6c, 0xa7, 0x4d, 0x3b, 0x85, 0xe8, 0x0a, 0x47, 0x74, 0x79,
  0x42, 0x9c, 0x4a, 0x66, 0x8a, 0x60, 0x96, 0xba, 0x03, 0x62, 0x15, 0x1f, 0xeb
]);
pub const SPEC_45f1e5192015: BindingSpec = BindingSpec::new(
  ID_45f1e5192015,
  BindingKind::Virtual,
  ABI_45f1e5192015,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_45f1e5192015 {
  const SPEC: BindingSpec = SPEC_45f1e5192015;
}

pub struct Binding_3a955105d07d;
pub const ID_3a955105d07d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMKDLoreModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMKDLoreModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MKDLoreModule*"
);
pub const ABI_3a955105d07d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0xa4, 0x86, 0xa6, 0x53, 0xb5, 0x90, 0x97, 0x29, 0xf1, 0x6c, 0x34, 0x48, 0x1f, 0x18, 0x91, 0xb1, 0x04, 0x21,
  0xe4, 0xf9, 0x10, 0xeb, 0xaa, 0xf9, 0x61, 0x6d, 0xe2, 0x3e, 0x26, 0x3d, 0x5a
]);
pub const SPEC_3a955105d07d: BindingSpec = BindingSpec::new(
  ID_3a955105d07d,
  BindingKind::Virtual,
  ABI_3a955105d07d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_3a955105d07d {
  const SPEC: BindingSpec = SPEC_3a955105d07d;
}

pub struct Binding_1d529fe2a8f9;
pub const ID_1d529fe2a8f9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMKDSupportJobModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMKDSupportJobModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MKDSupportJobModule*"
);
pub const ABI_1d529fe2a8f9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0xa6, 0x34, 0x8c, 0x43, 0xfc, 0x3c, 0x7b, 0x02, 0xd6, 0x3b, 0xa8, 0x16, 0x28, 0xaf, 0x07, 0xcf, 0x2a, 0xfc,
  0x01, 0xda, 0x2a, 0x97, 0xb1, 0x13, 0x6e, 0xf9, 0x1b, 0x1a, 0x15, 0x9f, 0x95
]);
pub const SPEC_1d529fe2a8f9: BindingSpec = BindingSpec::new(
  ID_1d529fe2a8f9,
  BindingKind::Virtual,
  ABI_1d529fe2a8f9,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1d529fe2a8f9 {
  const SPEC: BindingSpec = SPEC_1d529fe2a8f9;
}

pub struct Binding_6833c1af98aa;
pub const ID_6833c1af98aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMKDSupportJobNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMKDSupportJobNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MKDSupportJobNoteModule*"
);
pub const ABI_6833c1af98aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x3c, 0x99, 0x9b, 0x34, 0xd7, 0x15, 0x6d, 0x1e, 0xbb, 0xa5, 0x97, 0x14, 0x9a, 0x76, 0x6d, 0xfb, 0xb7, 0xee,
  0x14, 0xbb, 0x49, 0x4e, 0x10, 0x2d, 0xfb, 0x13, 0x34, 0x23, 0x14, 0xf0, 0x91
]);
pub const SPEC_6833c1af98aa: BindingSpec = BindingSpec::new(
  ID_6833c1af98aa,
  BindingKind::Virtual,
  ABI_6833c1af98aa,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6833c1af98aa {
  const SPEC: BindingSpec = SPEC_6833c1af98aa;
}

pub struct Binding_ddceb32afe8a;
pub const ID_ddceb32afe8a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMcAggreModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMcAggreModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.McAggreModule*"
);
pub const ABI_ddceb32afe8a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x2d, 0xa7, 0x3e, 0xfa, 0xe1, 0xf2, 0x44, 0xcd, 0xb2, 0x81, 0x7d, 0x49, 0xd0, 0x0f, 0xac, 0xf6, 0xd5, 0x64,
  0xda, 0xa0, 0x75, 0xc0, 0x52, 0x66, 0x3c, 0xa4, 0x43, 0xea, 0xf5, 0x94, 0xb8
]);
pub const SPEC_ddceb32afe8a: BindingSpec = BindingSpec::new(
  ID_ddceb32afe8a,
  BindingKind::Virtual,
  ABI_ddceb32afe8a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ddceb32afe8a {
  const SPEC: BindingSpec = SPEC_ddceb32afe8a;
}

pub struct Binding_491f969024db;
pub const ID_491f969024db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMinionListModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMinionListModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule*"
);
pub const ABI_491f969024db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0xbe, 0x75, 0x44, 0xaa, 0x28, 0xe0, 0x1a, 0x1f, 0x5c, 0xe4, 0x45, 0x0a, 0x70, 0xfc, 0x73, 0x37, 0xc0, 0x68,
  0x4a, 0x13, 0x61, 0x96, 0xcd, 0xab, 0xbc, 0xad, 0x0a, 0x4b, 0x08, 0x17, 0x40
]);
pub const SPEC_491f969024db: BindingSpec = BindingSpec::new(
  ID_491f969024db,
  BindingKind::Virtual,
  ABI_491f969024db,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_491f969024db {
  const SPEC: BindingSpec = SPEC_491f969024db;
}

pub struct Binding_ff7f09eca0d4;
pub const ID_ff7f09eca0d4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMountListModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMountListModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MountListModule*"
);
pub const ABI_ff7f09eca0d4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0xef, 0x0c, 0xdd, 0xb8, 0x22, 0x99, 0x9f, 0x2e, 0x93, 0x6b, 0xe9, 0x5f, 0x38, 0xbd, 0x1c, 0xe1, 0x05, 0xc3,
  0x0d, 0xb6, 0x73, 0xe1, 0xa4, 0x7d, 0xce, 0x59, 0xd8, 0x78, 0xce, 0x48, 0x5c
]);
pub const SPEC_ff7f09eca0d4: BindingSpec = BindingSpec::new(
  ID_ff7f09eca0d4,
  BindingKind::Virtual,
  ABI_ff7f09eca0d4,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ff7f09eca0d4 {
  const SPEC: BindingSpec = SPEC_ff7f09eca0d4;
}

pub struct Binding_6b29f1c4cd80;
pub const ID_6b29f1c4cd80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMycItemModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMycItemModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MycItemModule*"
);
pub const ABI_6b29f1c4cd80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xe9, 0xf0, 0x4d, 0x45, 0x49, 0x5b, 0x63, 0x1c, 0xe7, 0xe9, 0x9c, 0xfc, 0xc3, 0xad, 0x33, 0x95, 0xfa, 0x2e,
  0x0b, 0x93, 0x12, 0x5d, 0x42, 0x94, 0x4e, 0xc4, 0x4b, 0x55, 0x77, 0x96, 0x80
]);
pub const SPEC_6b29f1c4cd80: BindingSpec = BindingSpec::new(
  ID_6b29f1c4cd80,
  BindingKind::Virtual,
  ABI_6b29f1c4cd80,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6b29f1c4cd80 {
  const SPEC: BindingSpec = SPEC_6b29f1c4cd80;
}
