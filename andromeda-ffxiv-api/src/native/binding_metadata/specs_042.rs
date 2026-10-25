#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_b4ad634f723d;
pub const ID_b4ad634f723d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "RotateCrossLinkshellHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.RotateCrossLinkshellHistory(System.Int32)~System.Int32"
);
pub const ABI_b4ad634f723d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x8f, 0x16, 0xef, 0x14, 0xf0, 0x7c, 0xea, 0x24, 0xaa, 0xbe, 0x1a, 0x92, 0x8c, 0xe5, 0x70, 0x1a, 0x68, 0x93,
  0xf1, 0xc9, 0xeb, 0x83, 0xc6, 0x5f, 0xd2, 0x3a, 0x35, 0x8d, 0x7a, 0xbe, 0x31
]);
pub const SPEC_b4ad634f723d: BindingSpec = BindingSpec::new(
  ID_b4ad634f723d,
  BindingKind::Virtual,
  ABI_b4ad634f723d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_b4ad634f723d {
  const SPEC: BindingSpec = SPEC_b4ad634f723d;
}

pub struct Binding_30042abbd9e1;
pub const ID_30042abbd9e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "RotateLinkshellHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.RotateLinkshellHistory(System.Int32)~System.Int32"
);
pub const ABI_30042abbd9e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xbb, 0x19, 0x14, 0x76, 0x86, 0xf0, 0xbc, 0xe4, 0xb5, 0xc8, 0x21, 0x4d, 0x50, 0x74, 0xbf, 0xe9, 0xe9, 0x91,
  0x19, 0xa1, 0x71, 0x62, 0x72, 0x57, 0xa0, 0xfa, 0x51, 0x18, 0x90, 0xf2, 0xb7
]);
pub const SPEC_30042abbd9e1: BindingSpec = BindingSpec::new(
  ID_30042abbd9e1,
  BindingKind::Virtual,
  ABI_30042abbd9e1,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_30042abbd9e1 {
  const SPEC: BindingSpec = SPEC_30042abbd9e1;
}

pub struct Binding_6c657e08743b;
pub const ID_6c657e08743b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "SetCrossWorldLinkshellCycle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.SetCrossWorldLinkshellCycle(System.Int32)"
);
pub const ABI_6c657e08743b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x1e, 0x66, 0x1c, 0x00, 0xd2, 0x72, 0x57, 0xf9, 0x2e, 0x33, 0xbf, 0x3e, 0x27, 0x89, 0xc4, 0x40, 0xa8, 0xcb,
  0xfe, 0xf7, 0x35, 0x98, 0xb9, 0x22, 0xf9, 0x00, 0x58, 0xb3, 0xf2, 0x61, 0x09
]);
pub const SPEC_6c657e08743b: BindingSpec = BindingSpec::new(
  ID_6c657e08743b,
  BindingKind::Virtual,
  ABI_6c657e08743b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6c657e08743b {
  const SPEC: BindingSpec = SPEC_6c657e08743b;
}

pub struct Binding_030ec3854e5b;
pub const ID_030ec3854e5b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "SetCursorVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.SetCursorVisibility(System.Boolean)"
);
pub const ABI_030ec3854e5b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x1f, 0x51, 0x21, 0x99, 0x06, 0x8c, 0x8a, 0x4a, 0x81, 0xc4, 0x55, 0x71, 0xd9, 0xab, 0x50, 0x0b, 0xa5, 0xc6,
  0x88, 0xb1, 0x23, 0x66, 0x7c, 0xe9, 0xf1, 0x69, 0x45, 0xb5, 0x1c, 0x4a, 0x00
]);
pub const SPEC_030ec3854e5b: BindingSpec = BindingSpec::new(
  ID_030ec3854e5b,
  BindingKind::Virtual,
  ABI_030ec3854e5b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_030ec3854e5b {
  const SPEC: BindingSpec = SPEC_030ec3854e5b;
}

pub struct Binding_f18638518365;
pub const ID_f18638518365: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "SetLinkshellCycle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.SetLinkshellCycle(System.Int32)"
);
pub const ABI_f18638518365: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x32, 0xe0, 0x45, 0x99, 0x30, 0x35, 0x38, 0x57, 0xe8, 0xd1, 0xac, 0xbf, 0x84, 0xa7, 0x7c, 0xc5, 0xce, 0x9d,
  0x9e, 0xa0, 0xeb, 0x73, 0x3d, 0x1c, 0xaf, 0x09, 0x6a, 0x61, 0x96, 0xc0, 0x04
]);
pub const SPEC_f18638518365: BindingSpec = BindingSpec::new(
  ID_f18638518365,
  BindingKind::Virtual,
  ABI_f18638518365,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_f18638518365 {
  const SPEC: BindingSpec = SPEC_f18638518365;
}

pub struct Binding_70a2fd1bc98c;
pub const ID_70a2fd1bc98c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "SetPadMode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.SetPadMode(System.Boolean)~System.Boolean"
);
pub const ABI_70a2fd1bc98c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0x3c, 0x8d, 0x68, 0xac, 0xef, 0xa2, 0x01, 0xf5, 0xf8, 0xae, 0xaf, 0x9a, 0x36, 0xcc, 0xd3, 0x03, 0x24, 0xfe,
  0xd9, 0x0a, 0x05, 0x5a, 0xea, 0x2c, 0x19, 0xbb, 0x11, 0x59, 0x05, 0x4b, 0x71
]);
pub const SPEC_70a2fd1bc98c: BindingSpec = BindingSpec::new(
  ID_70a2fd1bc98c,
  BindingKind::Virtual,
  ABI_70a2fd1bc98c,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_70a2fd1bc98c {
  const SPEC: BindingSpec = SPEC_70a2fd1bc98c;
}

pub struct Binding_f5b5b5220c8f;
pub const ID_f5b5b5220c8f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShouldLimitFps",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShouldLimitFps~System.Boolean"
);
pub const ABI_f5b5b5220c8f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xc4, 0x25, 0xb6, 0x09, 0x6b, 0xac, 0x4c, 0x16, 0xc0, 0xe8, 0xf5, 0xa6, 0x57, 0xd6, 0x42, 0x5e, 0x7b, 0x83,
  0xc4, 0x2f, 0x9f, 0x0f, 0x0d, 0x00, 0xd0, 0x0a, 0x60, 0x58, 0x11, 0x02, 0x1c
]);
pub const SPEC_f5b5b5220c8f: BindingSpec = BindingSpec::new(
  ID_f5b5b5220c8f,
  BindingKind::Virtual,
  ABI_f5b5b5220c8f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_f5b5b5220c8f {
  const SPEC: BindingSpec = SPEC_f5b5b5220c8f;
}

pub struct Binding_2f87749fd3c2;
pub const ID_2f87749fd3c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowAddonKillStreakForManeuvers",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowAddonKillStreakForManeuvers(System.Int32,System.Int32)"
);
pub const ABI_2f87749fd3c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xa2, 0x8e, 0x5d, 0x07, 0x25, 0xe1, 0x68, 0x3c, 0x0e, 0x80, 0xa3, 0x91, 0x41, 0xe7, 0x67, 0xf8, 0x3c, 0x7c,
  0x62, 0x0d, 0xa3, 0xe8, 0x67, 0xed, 0x53, 0xe8, 0xca, 0x84, 0x62, 0x59, 0x46
]);
pub const SPEC_2f87749fd3c2: BindingSpec = BindingSpec::new(
  ID_2f87749fd3c2,
  BindingKind::Virtual,
  ABI_2f87749fd3c2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_2f87749fd3c2 {
  const SPEC: BindingSpec = SPEC_2f87749fd3c2;
}

pub struct Binding_ef337105d6b8;
pub const ID_ef337105d6b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowAdventureNotice",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowAdventureNotice(System.Int32)"
);
pub const ABI_ef337105d6b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xc4, 0x01, 0xd5, 0xb2, 0x98, 0xf8, 0x79, 0x87, 0x58, 0xfd, 0xe7, 0x4b, 0x1c, 0xf6, 0x24, 0x54, 0x7b, 0xc7,
  0xe1, 0x99, 0x97, 0x9a, 0x05, 0xc1, 0x37, 0x92, 0x5b, 0x00, 0x34, 0x79, 0xc2
]);
pub const SPEC_ef337105d6b8: BindingSpec = BindingSpec::new(
  ID_ef337105d6b8,
  BindingKind::Virtual,
  ABI_ef337105d6b8,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ef337105d6b8 {
  const SPEC: BindingSpec = SPEC_ef337105d6b8;
}

pub struct Binding_f634cf692aa7;
pub const ID_f634cf692aa7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowBalloonMessage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowBalloonMessage(System.Single*,System.Byte,System.UInt32)"
);
pub const ABI_f634cf692aa7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x6d, 0x3d, 0x02, 0x11, 0x26, 0x5f, 0xff, 0x51, 0x22, 0x8f, 0xd1, 0x93, 0x6a, 0xa9, 0x55, 0xd1, 0x1e, 0x39,
  0xcc, 0xcc, 0xcb, 0xe3, 0x0a, 0xd0, 0x79, 0xe0, 0x3b, 0x2f, 0xdb, 0x11, 0x10
]);
pub const SPEC_f634cf692aa7: BindingSpec = BindingSpec::new(
  ID_f634cf692aa7,
  BindingKind::Virtual,
  ABI_f634cf692aa7,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_f634cf692aa7 {
  const SPEC: BindingSpec = SPEC_f634cf692aa7;
}

pub struct Binding_75c7a408841d;
pub const ID_75c7a408841d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowDeepDungeonHud",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowDeepDungeonHud"
);
pub const ABI_75c7a408841d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x84, 0xb6, 0xac, 0xf8, 0xbf, 0x94, 0x40, 0xb3, 0x1d, 0x8b, 0xa9, 0x33, 0x51, 0xa9, 0x4c, 0xb8, 0xd5, 0x1b,
  0x28, 0xc0, 0xea, 0xe8, 0x0c, 0x91, 0xd4, 0x37, 0x25, 0x1c, 0x1e, 0x0e, 0x26
]);
pub const SPEC_75c7a408841d: BindingSpec = BindingSpec::new(
  ID_75c7a408841d,
  BindingKind::Virtual,
  ABI_75c7a408841d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_75c7a408841d {
  const SPEC: BindingSpec = SPEC_75c7a408841d;
}

pub struct Binding_0a1feb0582f8;
pub const ID_0a1feb0582f8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowEurekaHud",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowEurekaHud"
);
pub const ABI_0a1feb0582f8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0x95, 0xf4, 0x53, 0x2c, 0x9b, 0xfb, 0xc5, 0x50, 0x01, 0xc9, 0x0e, 0x32, 0xd8, 0xba, 0xe0, 0x7e, 0x4c, 0x47,
  0xc5, 0xb5, 0xa0, 0xbd, 0xdf, 0x31, 0xa8, 0xd4, 0x93, 0x37, 0x4a, 0xa9, 0x41
]);
pub const SPEC_0a1feb0582f8: BindingSpec = BindingSpec::new(
  ID_0a1feb0582f8,
  BindingKind::Virtual,
  ABI_0a1feb0582f8,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_0a1feb0582f8 {
  const SPEC: BindingSpec = SPEC_0a1feb0582f8;
}

pub struct Binding_fb50d28cd6f0;
pub const ID_fb50d28cd6f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowFateReward",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowFateReward(FFXIVClientStructs.FFXIV.Client.Game.Network.FateRewardPacket*,FFXIVClientStructs.FFXIV.Client.Game.Network.FateRewardPacket.ItemReward*,System.UInt32)"
);
pub const ABI_fb50d28cd6f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0xab, 0xf4, 0x79, 0xc9, 0x34, 0xae, 0x60, 0x04, 0xb9, 0x10, 0xff, 0x21, 0x89, 0x13, 0xf1, 0x8e, 0x07, 0x26,
  0xf9, 0x19, 0xca, 0x90, 0x04, 0xac, 0x2f, 0x57, 0x20, 0xd3, 0x10, 0x2c, 0x2e
]);
pub const SPEC_fb50d28cd6f0: BindingSpec = BindingSpec::new(
  ID_fb50d28cd6f0,
  BindingKind::Virtual,
  ABI_fb50d28cd6f0,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_fb50d28cd6f0 {
  const SPEC: BindingSpec = SPEC_fb50d28cd6f0;
}

pub struct Binding_e40a973c140b;
pub const ID_e40a973c140b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowGoldSaucerReward",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowGoldSaucerReward(System.Byte,System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_e40a973c140b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0xa7, 0x09, 0xa9, 0x18, 0x39, 0xc2, 0xd2, 0x8e, 0xd7, 0x01, 0x80, 0xbe, 0x70, 0x28, 0xff, 0xfd, 0x54, 0xfb,
  0xaf, 0xfb, 0x3a, 0x50, 0xac, 0x6d, 0x39, 0x7d, 0x51, 0x2a, 0x85, 0x9a, 0x66
]);
pub const SPEC_e40a973c140b: BindingSpec = BindingSpec::new(
  ID_e40a973c140b,
  BindingKind::Virtual,
  ABI_e40a973c140b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e40a973c140b {
  const SPEC: BindingSpec = SPEC_e40a973c140b;
}

pub struct Binding_cd842ab94b9f;
pub const ID_cd842ab94b9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowGrandCompanyRankUp",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowGrandCompanyRankUp(System.UInt32,System.UInt32,System.Boolean)"
);
pub const ABI_cd842ab94b9f: AbiContract = AbiContract::new(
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
  0x83, 0xec, 0x51, 0x2f, 0xff, 0xf8, 0x3f, 0x8f, 0xdd, 0xdf, 0x12, 0xc4, 0x4c, 0x41, 0xa2, 0x1c, 0x0e, 0x4f, 0x2c,
  0x2b, 0x57, 0xe2, 0x31, 0xa3, 0xed, 0x69, 0xcb, 0x86, 0xbf, 0x9f, 0x97, 0x2e
]);
pub const SPEC_cd842ab94b9f: BindingSpec = BindingSpec::new(
  ID_cd842ab94b9f,
  BindingKind::Virtual,
  ABI_cd842ab94b9f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_cd842ab94b9f {
  const SPEC: BindingSpec = SPEC_cd842ab94b9f;
}

pub struct Binding_d2a33d185ce7;
pub const ID_d2a33d185ce7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowHousingHarvest",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowHousingHarvest(System.UInt32,System.Int32,System.UInt32)"
);
pub const ABI_d2a33d185ce7: AbiContract = AbiContract::new(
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
  0x21, 0x0a, 0x41, 0xe0, 0x51, 0x93, 0x6e, 0xe0, 0xfb, 0x20, 0xbe, 0xb3, 0x3f, 0xe2, 0xd5, 0x00, 0xa0, 0xf1, 0xfb,
  0x57, 0x28, 0x0a, 0xe0, 0xb7, 0x63, 0xd6, 0x11, 0xbb, 0x03, 0xfa, 0xd9, 0xc5
]);
pub const SPEC_d2a33d185ce7: BindingSpec = BindingSpec::new(
  ID_d2a33d185ce7,
  BindingKind::Virtual,
  ABI_d2a33d185ce7,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d2a33d185ce7 {
  const SPEC: BindingSpec = SPEC_d2a33d185ce7;
}

pub struct Binding_a881128cfc7b;
pub const ID_a881128cfc7b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowImage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowImage(System.UInt32,System.Boolean,System.Int32,System.Boolean)"
);
pub const ABI_a881128cfc7b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0xd0, 0x1f, 0x55, 0xb9, 0x7b, 0x71, 0x06, 0x1f, 0x2a, 0xc3, 0x01, 0x3b, 0x21, 0x64, 0xc0, 0x29, 0x6a, 0x39,
  0x76, 0x54, 0x05, 0x24, 0xc2, 0x55, 0x1c, 0x38, 0x8c, 0x4b, 0x9d, 0x0b, 0x46
]);
pub const SPEC_a881128cfc7b: BindingSpec = BindingSpec::new(
  ID_a881128cfc7b,
  BindingKind::Virtual,
  ABI_a881128cfc7b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_a881128cfc7b {
  const SPEC: BindingSpec = SPEC_a881128cfc7b;
}

pub struct Binding_c97fcb429027;
pub const ID_c97fcb429027: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowLocationTitle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowLocationTitle(System.UInt32,System.Boolean,System.Boolean,System.Int32*)"
);
pub const ABI_c97fcb429027: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x48, 0xd1, 0x21, 0x66, 0x00, 0xb4, 0xb5, 0x33, 0x56, 0x91, 0x58, 0xdc, 0x4b, 0xfd, 0x4a, 0x83, 0xc4, 0x6c,
  0x0d, 0xd3, 0x70, 0xa0, 0x9f, 0xad, 0xce, 0x49, 0xe9, 0x47, 0x54, 0x48, 0x1b
]);
pub const SPEC_c97fcb429027: BindingSpec = BindingSpec::new(
  ID_c97fcb429027,
  BindingKind::Virtual,
  ABI_c97fcb429027,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_c97fcb429027 {
  const SPEC: BindingSpec = SPEC_c97fcb429027;
}

pub struct Binding_8ae247b832f1;
pub const ID_8ae247b832f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowStreak",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowStreak(System.Int32,System.Int32)"
);
pub const ABI_8ae247b832f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x0d, 0x2d, 0xcb, 0xfe, 0x8a, 0x12, 0x36, 0x2b, 0x73, 0xeb, 0xad, 0x90, 0xd6, 0xf7, 0x40, 0xd0, 0x69, 0x2d,
  0x6a, 0x15, 0x86, 0xb2, 0xec, 0x2f, 0x38, 0xa5, 0x40, 0x44, 0x3a, 0x5f, 0x33
]);
pub const SPEC_8ae247b832f1: BindingSpec = BindingSpec::new(
  ID_8ae247b832f1,
  BindingKind::Virtual,
  ABI_8ae247b832f1,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_8ae247b832f1 {
  const SPEC: BindingSpec = SPEC_8ae247b832f1;
}

pub struct Binding_f62f441e0509;
pub const ID_f62f441e0509: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowTalkSubtitle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowTalkSubtitle(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Single)"
);
pub const ABI_f62f441e0509: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0xbd, 0x0d, 0x21, 0x8d, 0xeb, 0x5f, 0x3a, 0xf8, 0x33, 0x9a, 0x12, 0xce, 0x8b, 0x0f, 0x9c, 0x07, 0xa6, 0x36,
  0xc6, 0x3d, 0x3e, 0x0e, 0xd8, 0xc0, 0x63, 0xa9, 0x5f, 0xee, 0xa7, 0x45, 0x5f
]);
pub const SPEC_f62f441e0509: BindingSpec = BindingSpec::new(
  ID_f62f441e0509,
  BindingKind::Virtual,
  ABI_f62f441e0509,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_f62f441e0509 {
  const SPEC: BindingSpec = SPEC_f62f441e0509;
}

pub struct Binding_859d1eebfa25;
pub const ID_859d1eebfa25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowTextChain",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowTextChain(System.Int32,System.Int32)"
);
pub const ABI_859d1eebfa25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0xba, 0x0d, 0x83, 0xfa, 0xc7, 0x07, 0x37, 0x1b, 0x9b, 0xeb, 0x3a, 0xfb, 0xb0, 0xec, 0x74, 0x08, 0x49, 0x02,
  0x77, 0x19, 0x62, 0x57, 0x63, 0x6e, 0x2d, 0xb5, 0x34, 0x35, 0x5b, 0xe9, 0xc5
]);
pub const SPEC_859d1eebfa25: BindingSpec = BindingSpec::new(
  ID_859d1eebfa25,
  BindingKind::Virtual,
  ABI_859d1eebfa25,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_859d1eebfa25 {
  const SPEC: BindingSpec = SPEC_859d1eebfa25;
}

pub struct Binding_1f8ee159737b;
pub const ID_1f8ee159737b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ShowTextClassChange",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ShowTextClassChange(System.UInt32)"
);
pub const ABI_1f8ee159737b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0xa6, 0x52, 0xba, 0xba, 0xca, 0xf8, 0x33, 0xb2, 0x6b, 0x56, 0xbf, 0x89, 0xb8, 0x56, 0x96, 0xee, 0xb3, 0x66,
  0xb6, 0x98, 0x7e, 0x44, 0xcb, 0x60, 0xf8, 0xe6, 0x71, 0x22, 0xa4, 0x9c, 0x18
]);
pub const SPEC_1f8ee159737b: BindingSpec = BindingSpec::new(
  ID_1f8ee159737b,
  BindingKind::Virtual,
  ABI_1f8ee159737b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1f8ee159737b {
  const SPEC: BindingSpec = SPEC_1f8ee159737b;
}

pub struct Binding_87ad4a6bd3d7;
pub const ID_87ad4a6bd3d7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "BGCollisionModule",
  "RaycastMaterialFilter",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.BGCollisionModule.RaycastMaterialFilter(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit*,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Single,System.Int32,System.Int32*)~System.Boolean"
);
pub const ABI_87ad4a6bd3d7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0xca, 0xbd, 0x8d, 0x2e, 0xc4, 0xd1, 0xc9, 0x27, 0x32, 0x4d, 0x56, 0x5a, 0x80, 0x3f, 0x31, 0x34, 0x65, 0x42,
  0x54, 0xa3, 0xb0, 0xd5, 0xa8, 0x38, 0x91, 0x4c, 0xd9, 0x29, 0xe8, 0xf4, 0x90
]);
pub const SPEC_87ad4a6bd3d7: BindingSpec = BindingSpec::new(
  ID_87ad4a6bd3d7,
  BindingKind::Direct,
  ABI_87ad4a6bd3d7,
  super::layouts_020::Layout_b812dfb0a369
);
impl Binding for Binding_87ad4a6bd3d7 {
  const SPEC: BindingSpec = SPEC_87ad4a6bd3d7;
}

pub struct Binding_da0cf19cb8e4;
pub const ID_da0cf19cb8e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "BGCollisionModule",
  "SweepSphereMaterialFilter",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.BGCollisionModule.SweepSphereMaterialFilter(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit*,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Single,System.Int32,System.Int32*)~System.Boolean"
);
pub const ABI_da0cf19cb8e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x28, 0xed, 0x80, 0xe7, 0xfd, 0xe8, 0xdb, 0xea, 0xbf, 0xff, 0xc4, 0x64, 0xf1, 0x2c, 0x4d, 0xae, 0x31, 0x1f,
  0x94, 0xf0, 0x93, 0xb6, 0x9b, 0x1b, 0x90, 0x17, 0x7c, 0x46, 0xa3, 0x5e, 0x48
]);
pub const SPEC_da0cf19cb8e4: BindingSpec = BindingSpec::new(
  ID_da0cf19cb8e4,
  BindingKind::Direct,
  ABI_da0cf19cb8e4,
  super::layouts_020::Layout_b812dfb0a369
);
impl Binding for Binding_da0cf19cb8e4 {
  const SPEC: BindingSpec = SPEC_da0cf19cb8e4;
}

pub struct Binding_2bbb8b775f7c;
pub const ID_2bbb8b775f7c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GatherVertices",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GatherVertices(System.Numerics.Matrix4x4*,System.Numerics.Vector3*)"
);
pub const ABI_2bbb8b775f7c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x54, 0xe3, 0xd2, 0x94, 0x16, 0x31, 0x8a, 0x0b, 0x8d, 0x08, 0x4d, 0x9a, 0x0a, 0x09, 0x9e, 0x8d, 0xef, 0xc3,
  0xc9, 0x55, 0xf1, 0xbe, 0x5c, 0xea, 0x09, 0x8e, 0xa6, 0x0b, 0x19, 0xeb, 0x30
]);
pub const SPEC_2bbb8b775f7c: BindingSpec = BindingSpec::new(
  ID_2bbb8b775f7c,
  BindingKind::Virtual,
  ABI_2bbb8b775f7c,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_2bbb8b775f7c {
  const SPEC: BindingSpec = SPEC_2bbb8b775f7c;
}

pub struct Binding_7bdd8da17370;
pub const ID_7bdd8da17370: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetAABB",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetAABB(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Math.AABB*)"
);
pub const ABI_7bdd8da17370: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x46, 0x45, 0x47, 0xe0, 0x08, 0xf4, 0xd1, 0xef, 0x42, 0x82, 0x9b, 0x8c, 0x71, 0x53, 0x1e, 0x4a, 0x39, 0x38,
  0xb0, 0x29, 0x96, 0xfb, 0x77, 0x9d, 0x92, 0x78, 0x55, 0x79, 0xaa, 0xb7, 0x80
]);
pub const SPEC_7bdd8da17370: BindingSpec = BindingSpec::new(
  ID_7bdd8da17370,
  BindingKind::Virtual,
  ABI_7bdd8da17370,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_7bdd8da17370 {
  const SPEC: BindingSpec = SPEC_7bdd8da17370;
}

pub struct Binding_2916dfa25747;
pub const ID_2916dfa25747: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetBoundsMax",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetBoundsMax~System.Numerics.Vector3*"
);
pub const ABI_2916dfa25747: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x37, 0xad, 0x8c, 0x2f, 0x7d, 0x71, 0x88, 0xbb, 0xb0, 0xb7, 0xe2, 0x8a, 0xa3, 0xf5, 0xc1, 0x4a, 0x4e, 0x68,
  0xfe, 0x81, 0x87, 0x71, 0x97, 0xb2, 0x15, 0x95, 0x72, 0x2c, 0xa5, 0x80, 0xb4
]);
pub const SPEC_2916dfa25747: BindingSpec = BindingSpec::new(
  ID_2916dfa25747,
  BindingKind::Virtual,
  ABI_2916dfa25747,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_2916dfa25747 {
  const SPEC: BindingSpec = SPEC_2916dfa25747;
}

pub struct Binding_054cceb379a6;
pub const ID_054cceb379a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetBoundsMin",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetBoundsMin~System.Numerics.Vector3*"
);
pub const ABI_054cceb379a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0xc1, 0x4e, 0x4e, 0xb4, 0xae, 0xa6, 0x00, 0x34, 0x6c, 0x27, 0xea, 0xe7, 0xba, 0x7c, 0x99, 0x02, 0x8e, 0x5e,
  0xc6, 0xb8, 0x2e, 0x89, 0x66, 0x81, 0x98, 0xae, 0x00, 0xa6, 0x11, 0xe0, 0x32
]);
pub const SPEC_054cceb379a6: BindingSpec = BindingSpec::new(
  ID_054cceb379a6,
  BindingKind::Virtual,
  ABI_054cceb379a6,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_054cceb379a6 {
  const SPEC: BindingSpec = SPEC_054cceb379a6;
}

pub struct Binding_a12356001d8c;
pub const ID_a12356001d8c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetNumPrimitives",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetNumPrimitives~System.UInt16"
);
pub const ABI_a12356001d8c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x51, 0x41, 0x6c, 0x2b, 0x29, 0xe5, 0xa6, 0x6f, 0x7b, 0x52, 0x1d, 0xb8, 0x77, 0x68, 0x3c, 0xbd, 0x72, 0x83,
  0x67, 0xbb, 0x27, 0x70, 0x8a, 0xf8, 0xae, 0x5d, 0x1a, 0xf7, 0x9c, 0x39, 0x44
]);
pub const SPEC_a12356001d8c: BindingSpec = BindingSpec::new(
  ID_a12356001d8c,
  BindingKind::Virtual,
  ABI_a12356001d8c,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_a12356001d8c {
  const SPEC: BindingSpec = SPEC_a12356001d8c;
}

pub struct Binding_e95810abd1ad;
pub const ID_e95810abd1ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetNumVertices",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetNumVertices~System.UInt32"
);
pub const ABI_e95810abd1ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xec, 0x84, 0xe0, 0x61, 0x88, 0x8f, 0xea, 0xe8, 0x9e, 0x06, 0x8c, 0x7e, 0x0f, 0x70, 0xa0, 0x54, 0xe1, 0x25,
  0x42, 0x7b, 0xaa, 0xd9, 0x56, 0xbc, 0x2d, 0x57, 0xf4, 0x04, 0x6c, 0x25, 0xb6
]);
pub const SPEC_e95810abd1ad: BindingSpec = BindingSpec::new(
  ID_e95810abd1ad,
  BindingKind::Virtual,
  ABI_e95810abd1ad,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_e95810abd1ad {
  const SPEC: BindingSpec = SPEC_e95810abd1ad;
}

pub struct Binding_e024378de42b;
pub const ID_e024378de42b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "GetPrimitives",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.GetPrimitives~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.Primitive*"
);
pub const ABI_e024378de42b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xbd, 0xfb, 0x07, 0x6a, 0x0c, 0x27, 0x74, 0x1a, 0x59, 0xa2, 0x5b, 0x0b, 0x34, 0x9f, 0x87, 0x9b, 0x22, 0x78,
  0x7f, 0xac, 0x31, 0x6a, 0x05, 0x1b, 0x59, 0x24, 0xf8, 0x00, 0x98, 0x2a, 0x90
]);
pub const SPEC_e024378de42b: BindingSpec = BindingSpec::new(
  ID_e024378de42b,
  BindingKind::Virtual,
  ABI_e024378de42b,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_e024378de42b {
  const SPEC: BindingSpec = SPEC_e024378de42b;
}

pub struct Binding_4cccd9e8ebb8;
pub const ID_4cccd9e8ebb8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Mesh",
  "Intersect",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Mesh.Intersect(System.Numerics.Matrix4x4*,FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit*,FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastParams*)~System.Boolean"
);
pub const ABI_4cccd9e8ebb8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xc6, 0x12, 0x24, 0x00, 0xdd, 0x7e, 0xc3, 0xec, 0x0a, 0x0c, 0x46, 0xd8, 0x88, 0x07, 0x53, 0xf9, 0x8b, 0xe7,
  0xae, 0x26, 0x76, 0x0d, 0x32, 0x6c, 0xd5, 0x74, 0x37, 0xf1, 0xb7, 0x67, 0x73
]);
pub const SPEC_4cccd9e8ebb8: BindingSpec = BindingSpec::new(
  ID_4cccd9e8ebb8,
  BindingKind::Virtual,
  ABI_4cccd9e8ebb8,
  super::layouts_020::Layout_9ba150eaa489
);
impl Binding for Binding_4cccd9e8ebb8 {
  const SPEC: BindingSpec = SPEC_4cccd9e8ebb8;
}

pub struct Binding_28af7e1950ca;
pub const ID_28af7e1950ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Object",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Object.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Object*"
);
pub const ABI_28af7e1950ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x3b, 0xad, 0xf6, 0x40, 0x5a, 0x53, 0x64, 0x7f, 0x03, 0x50, 0x88, 0xae, 0xcd, 0x47, 0xbf, 0x3a, 0x03, 0xb9,
  0x82, 0xfa, 0xc1, 0x7c, 0x48, 0xbe, 0x46, 0xfc, 0x3d, 0x0f, 0x5b, 0x08, 0xe7
]);
pub const SPEC_28af7e1950ca: BindingSpec = BindingSpec::new(
  ID_28af7e1950ca,
  BindingKind::Virtual,
  ABI_28af7e1950ca,
  super::layouts_020::Layout_9a5227f5885d
);
impl Binding for Binding_28af7e1950ca {
  const SPEC: BindingSpec = SPEC_28af7e1950ca;
}

pub struct Binding_5f64c85938cd;
pub const ID_5f64c85938cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Resource",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource*"
);
pub const ABI_5f64c85938cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x2c, 0x7f, 0x95, 0x1e, 0xde, 0x7f, 0x23, 0x22, 0x26, 0x95, 0xf9, 0x2c, 0x1b, 0xba, 0x55, 0x5a, 0xf4, 0xfb,
  0xfa, 0x63, 0x86, 0xf3, 0x12, 0x91, 0xf5, 0x3b, 0x8a, 0x5f, 0xff, 0xd7, 0xa1
]);
pub const SPEC_5f64c85938cd: BindingSpec = BindingSpec::new(
  ID_5f64c85938cd,
  BindingKind::Virtual,
  ABI_5f64c85938cd,
  super::layouts_020::Layout_ec59833797fe
);
impl Binding for Binding_5f64c85938cd {
  const SPEC: BindingSpec = SPEC_5f64c85938cd;
}

pub struct Binding_779f5477c50a;
pub const ID_779f5477c50a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Resource",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource.GetData~System.Byte*"
);
pub const ABI_779f5477c50a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x13, 0x40, 0x19, 0x63, 0xf1, 0xda, 0x1f, 0x8f, 0xa3, 0x16, 0xbf, 0x9c, 0x6f, 0x87, 0xa0, 0xcc, 0x40, 0x3c,
  0xf6, 0xa7, 0xdb, 0x4f, 0xd8, 0x08, 0xba, 0x2e, 0x16, 0x2f, 0xd0, 0x49, 0x2d
]);
pub const SPEC_779f5477c50a: BindingSpec = BindingSpec::new(
  ID_779f5477c50a,
  BindingKind::Virtual,
  ABI_779f5477c50a,
  super::layouts_020::Layout_ec59833797fe
);
impl Binding for Binding_779f5477c50a {
  const SPEC: BindingSpec = SPEC_779f5477c50a;
}

pub struct Binding_a3e6dbaa53c4;
pub const ID_a3e6dbaa53c4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Resource",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource.GetSize~System.UInt32"
);
pub const ABI_a3e6dbaa53c4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0xa6, 0x82, 0xe4, 0xd4, 0x6a, 0xbd, 0xbc, 0xe1, 0xe5, 0x65, 0xae, 0xcd, 0xe1, 0xfb, 0x1d, 0xc9, 0xc6, 0x3a,
  0x17, 0x8a, 0x8e, 0x84, 0xbc, 0x27, 0xd8, 0x04, 0xfa, 0x7d, 0x5b, 0x86, 0x62
]);
pub const SPEC_a3e6dbaa53c4: BindingSpec = BindingSpec::new(
  ID_a3e6dbaa53c4,
  BindingKind::Virtual,
  ABI_a3e6dbaa53c4,
  super::layouts_020::Layout_ec59833797fe
);
impl Binding for Binding_a3e6dbaa53c4 {
  const SPEC: BindingSpec = SPEC_a3e6dbaa53c4;
}

pub struct Binding_0cb55a1007fe;
pub const ID_0cb55a1007fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Resource",
  "LoadFailed",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource.LoadFailed~System.Boolean"
);
pub const ABI_0cb55a1007fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0xfd, 0xba, 0x4f, 0xb6, 0xd8, 0xbf, 0x02, 0x97, 0x6c, 0xab, 0x42, 0x64, 0x88, 0x12, 0xcb, 0x49, 0x30, 0x72,
  0x35, 0x4a, 0xb9, 0xbc, 0x5b, 0x2d, 0xfe, 0xcf, 0xc7, 0xd0, 0x93, 0x95, 0x40
]);
pub const SPEC_0cb55a1007fe: BindingSpec = BindingSpec::new(
  ID_0cb55a1007fe,
  BindingKind::Virtual,
  ABI_0cb55a1007fe,
  super::layouts_020::Layout_ec59833797fe
);
impl Binding for Binding_0cb55a1007fe {
  const SPEC: BindingSpec = SPEC_0cb55a1007fe;
}

pub struct Binding_64bfef36192d;
pub const ID_64bfef36192d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "Resource",
  "LoadSucceeded",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Resource.LoadSucceeded~System.Boolean"
);
pub const ABI_64bfef36192d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0xa0, 0xdb, 0x7f, 0x6c, 0x26, 0xee, 0x3d, 0x98, 0xaa, 0x7c, 0xc8, 0xb1, 0x50, 0xeb, 0xa9, 0x1c, 0xe5, 0x9b,
  0xbc, 0x61, 0xdb, 0xd1, 0x3a, 0xce, 0xff, 0x81, 0xd5, 0x9c, 0xc3, 0x43, 0x2d
]);
pub const SPEC_64bfef36192d: BindingSpec = BindingSpec::new(
  ID_64bfef36192d,
  BindingKind::Virtual,
  ABI_64bfef36192d,
  super::layouts_020::Layout_ec59833797fe
);
impl Binding for Binding_64bfef36192d {
  const SPEC: BindingSpec = SPEC_64bfef36192d;
}

pub struct Binding_909fbf0ab35f;
pub const ID_909fbf0ab35f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneManager",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneManager.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneManager*"
);
pub const ABI_909fbf0ab35f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x88, 0x89, 0xe1, 0x2d, 0x09, 0xb4, 0xc3, 0x92, 0x7d, 0x84, 0x14, 0xcc, 0x22, 0x1b, 0xad, 0xf2, 0x79, 0x81,
  0xfc, 0xff, 0x13, 0x3e, 0xd0, 0xe5, 0x15, 0x8b, 0x74, 0x6b, 0x62, 0xe3, 0x7e
]);
pub const SPEC_909fbf0ab35f: BindingSpec = BindingSpec::new(
  ID_909fbf0ab35f,
  BindingKind::Virtual,
  ABI_909fbf0ab35f,
  super::layouts_020::Layout_fa10467bef4f
);
impl Binding for Binding_909fbf0ab35f {
  const SPEC: BindingSpec = SPEC_909fbf0ab35f;
}

pub struct Binding_277bd88c1699;
pub const ID_277bd88c1699: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderBox",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderBox(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderBox*"
);
pub const ABI_277bd88c1699: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0xd4, 0xec, 0xa4, 0x4e, 0x60, 0x6d, 0xa0, 0x33, 0xde, 0x58, 0x87, 0x69, 0x97, 0x34, 0x40, 0xc2, 0xa7, 0x5f,
  0xd6, 0x8b, 0x87, 0x6f, 0xa0, 0x65, 0x5e, 0x38, 0x9b, 0xa3, 0x2f, 0xeb, 0x55
]);
pub const SPEC_277bd88c1699: BindingSpec = BindingSpec::new(
  ID_277bd88c1699,
  BindingKind::Virtual,
  ABI_277bd88c1699,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_277bd88c1699 {
  const SPEC: BindingSpec = SPEC_277bd88c1699;
}

pub struct Binding_09b28b62acd2;
pub const ID_09b28b62acd2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderCylinder",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderCylinder(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderCylinder*"
);
pub const ABI_09b28b62acd2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0x59, 0xbe, 0x2b, 0x8c, 0x4e, 0xa8, 0x02, 0x8c, 0xbd, 0xb4, 0xdf, 0x97, 0x24, 0x04, 0xa4, 0xab, 0x8a, 0x13,
  0x42, 0x90, 0x52, 0x3c, 0x44, 0x08, 0xce, 0x98, 0x9e, 0x24, 0xed, 0xea, 0x6a
]);
pub const SPEC_09b28b62acd2: BindingSpec = BindingSpec::new(
  ID_09b28b62acd2,
  BindingKind::Virtual,
  ABI_09b28b62acd2,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_09b28b62acd2 {
  const SPEC: BindingSpec = SPEC_09b28b62acd2;
}

pub struct Binding_cea4d491a890;
pub const ID_cea4d491a890: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderMesh",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderMesh(System.UInt64,System.Byte*,System.Boolean,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh*"
);
pub const ABI_cea4d491a890: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xac, 0x03, 0xda, 0xa2, 0x9f, 0x15, 0x8f, 0xf5, 0xe9, 0x8f, 0x0d, 0xd1, 0xf8, 0x99, 0x3b, 0x76, 0xb7, 0xa0,
  0x43, 0xc6, 0xca, 0xec, 0x5c, 0xb5, 0x47, 0xa4, 0xdd, 0x12, 0x4f, 0x0f, 0xa2
]);
pub const SPEC_cea4d491a890: BindingSpec = BindingSpec::new(
  ID_cea4d491a890,
  BindingKind::Virtual,
  ABI_cea4d491a890,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_cea4d491a890 {
  const SPEC: BindingSpec = SPEC_cea4d491a890;
}

pub struct Binding_0bb8fdc30777;
pub const ID_0bb8fdc30777: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderMeshCylinder",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderMeshCylinder(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderMesh*"
);
pub const ABI_0bb8fdc30777: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0xd8, 0xd8, 0x1a, 0xdd, 0x53, 0xbb, 0x91, 0xff, 0xea, 0x04, 0x55, 0xfa, 0xa2, 0xec, 0x89, 0x46, 0xb8, 0xfe,
  0x57, 0xe4, 0x38, 0x20, 0x90, 0x8b, 0xe0, 0x95, 0x25, 0x8d, 0x94, 0xc2, 0x52
]);
pub const SPEC_0bb8fdc30777: BindingSpec = BindingSpec::new(
  ID_0bb8fdc30777,
  BindingKind::Virtual,
  ABI_0bb8fdc30777,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_0bb8fdc30777 {
  const SPEC: BindingSpec = SPEC_0bb8fdc30777;
}

pub struct Binding_94c1a0bf203e;
pub const ID_94c1a0bf203e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderPlane",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderPlane(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane*"
);
pub const ABI_94c1a0bf203e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0xfd, 0x59, 0x36, 0x32, 0x9f, 0x96, 0x83, 0xd0, 0x34, 0xdb, 0xbf, 0x13, 0x85, 0xab, 0xb8, 0x1b, 0x1a, 0xd3,
  0xd5, 0x77, 0x74, 0xb3, 0xd2, 0x23, 0x0c, 0xe5, 0xf1, 0xd3, 0xc8, 0xa9, 0x60
]);
pub const SPEC_94c1a0bf203e: BindingSpec = BindingSpec::new(
  ID_94c1a0bf203e,
  BindingKind::Virtual,
  ABI_94c1a0bf203e,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_94c1a0bf203e {
  const SPEC: BindingSpec = SPEC_94c1a0bf203e;
}

pub struct Binding_076bd7066994;
pub const ID_076bd7066994: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderPlaneTwoSided",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderPlaneTwoSided(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderPlane*"
);
pub const ABI_076bd7066994: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0x7b, 0x79, 0x28, 0x78, 0x95, 0xa0, 0x26, 0x7c, 0x20, 0x4b, 0x58, 0x40, 0x03, 0xfa, 0x40, 0xfc, 0xa2, 0x0e,
  0x33, 0xe0, 0x4e, 0xf4, 0x9e, 0x86, 0xe4, 0x83, 0x4e, 0xd1, 0xae, 0xd2, 0x82
]);
pub const SPEC_076bd7066994: BindingSpec = BindingSpec::new(
  ID_076bd7066994,
  BindingKind::Virtual,
  ABI_076bd7066994,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_076bd7066994 {
  const SPEC: BindingSpec = SPEC_076bd7066994;
}

pub struct Binding_b52efc285635;
pub const ID_b52efc285635: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderSphere",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderSphere(System.UInt64,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Numerics.Vector3*)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderSphere*"
);
pub const ABI_b52efc285635: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x45, 0xb7, 0x2a, 0xfb, 0xf8, 0x58, 0xf9, 0x9c, 0x29, 0x81, 0xf1, 0x5d, 0xba, 0x31, 0xf5, 0xef, 0xe9, 0x20,
  0xb6, 0xe3, 0xe7, 0x91, 0xad, 0x60, 0xd2, 0x4f, 0x9f, 0xa2, 0x4d, 0xf4, 0xc1
]);
pub const SPEC_b52efc285635: BindingSpec = BindingSpec::new(
  ID_b52efc285635,
  BindingKind::Virtual,
  ABI_b52efc285635,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_b52efc285635 {
  const SPEC: BindingSpec = SPEC_b52efc285635;
}

pub struct Binding_cd897169789e;
pub const ID_cd897169789e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "AddColliderStreamed",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.AddColliderStreamed(System.UInt64,System.Byte*,System.Boolean)~FFXIVClientStructs.FFXIV.Common.Component.BGCollision.ColliderStreamed*"
);
pub const ABI_cd897169789e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x93, 0xcd, 0xc5, 0x0b, 0x89, 0xf2, 0x2c, 0x49, 0xaa, 0xb2, 0xae, 0x20, 0xc7, 0xd9, 0x8b, 0xa1, 0x3a, 0x01,
  0xc2, 0x59, 0x75, 0x5a, 0x24, 0xd7, 0x85, 0xad, 0xc8, 0x96, 0x77, 0x30, 0x86
]);
pub const SPEC_cd897169789e: BindingSpec = BindingSpec::new(
  ID_cd897169789e,
  BindingKind::Virtual,
  ABI_cd897169789e,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_cd897169789e {
  const SPEC: BindingSpec = SPEC_cd897169789e;
}

pub struct Binding_2752bd989857;
pub const ID_2752bd989857: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.Clear"
);
pub const ABI_2752bd989857: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0xea, 0x1a, 0xa2, 0x40, 0x46, 0xef, 0x95, 0xcc, 0xbe, 0x72, 0x65, 0x03, 0x93, 0xa2, 0x77, 0x5c, 0x09, 0x5a,
  0xbe, 0x9f, 0xc9, 0xd2, 0x79, 0xfe, 0xc9, 0x25, 0x34, 0x2b, 0x60, 0x66, 0xcd
]);
pub const SPEC_2752bd989857: BindingSpec = BindingSpec::new(
  ID_2752bd989857,
  BindingKind::Virtual,
  ABI_2752bd989857,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_2752bd989857 {
  const SPEC: BindingSpec = SPEC_2752bd989857;
}

pub struct Binding_82da705de974;
pub const ID_82da705de974: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "ExecuteForEachIntersecting",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.ExecuteForEachIntersecting(System.Void*,System.UInt64,FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastMaterialFilter*,System.Numerics.Vector3*,System.Numerics.Vector3*,System.Single)~System.Boolean"
);
pub const ABI_82da705de974: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x39, 0x66, 0xe0, 0x45, 0x67, 0xc7, 0x06, 0x74, 0x86, 0x6f, 0x50, 0xaa, 0xcf, 0x95, 0xb5, 0x1d, 0x75, 0xc5,
  0xaa, 0xa5, 0x38, 0xeb, 0x4d, 0xbb, 0xec, 0x14, 0xd0, 0x0e, 0x75, 0x77, 0x96
]);
pub const SPEC_82da705de974: BindingSpec = BindingSpec::new(
  ID_82da705de974,
  BindingKind::Virtual,
  ABI_82da705de974,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_82da705de974 {
  const SPEC: BindingSpec = SPEC_82da705de974;
}

pub struct Binding_84dd94b08e4c;
pub const ID_84dd94b08e4c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "FindContainingColliders",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.FindContainingColliders(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.ColliderList*,System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_84dd94b08e4c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x64, 0x6d, 0x80, 0x7d, 0x7d, 0xb5, 0x6d, 0x01, 0x73, 0x28, 0x55, 0x5a, 0x89, 0x86, 0xf6, 0x33, 0x7d, 0x70,
  0x67, 0xb8, 0x6a, 0x79, 0x16, 0xba, 0xc7, 0x17, 0x41, 0x47, 0x1b, 0xaf, 0x31
]);
pub const SPEC_84dd94b08e4c: BindingSpec = BindingSpec::new(
  ID_84dd94b08e4c,
  BindingKind::Virtual,
  ABI_84dd94b08e4c,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_84dd94b08e4c {
  const SPEC: BindingSpec = SPEC_84dd94b08e4c;
}
