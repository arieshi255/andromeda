#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_403c16ecaa4e;
pub const ID_403c16ecaa4e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventory",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventory.SetTab(System.Int32)"
);
pub const ABI_403c16ecaa4e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0x27, 0x8c, 0x0e, 0x54, 0x8d, 0xc8, 0x5d, 0x91, 0xa4, 0x05, 0x5f, 0x24, 0xbe, 0x33, 0xbc, 0xdb, 0xd7, 0xb8,
  0x7c, 0xa9, 0x95, 0x0a, 0xd8, 0xc2, 0x7e, 0x43, 0x23, 0xe7, 0x6d, 0x84, 0x05
]);
pub const SPEC_403c16ecaa4e: BindingSpec = BindingSpec::new(
  ID_403c16ecaa4e,
  BindingKind::Direct,
  ABI_403c16ecaa4e,
  super::layouts_012::Layout_e93cd7281f6a
);
impl Binding for Binding_403c16ecaa4e {
  const SPEC: BindingSpec = SPEC_403c16ecaa4e;
}

pub struct Binding_2756382f86e7;
pub const ID_2756382f86e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryBuddy",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryBuddy.SetTab(System.Byte)"
);
pub const ABI_2756382f86e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x39, 0xf6, 0x4f, 0xff, 0xba, 0x17, 0x96, 0x06, 0x87, 0xd5, 0x30, 0x2a, 0x83, 0xec, 0x66, 0xcb, 0x63, 0x62,
  0x37, 0x12, 0xab, 0x26, 0x1c, 0xa3, 0x40, 0x22, 0x03, 0x93, 0xbb, 0x75, 0xeb
]);
pub const SPEC_2756382f86e7: BindingSpec = BindingSpec::new(
  ID_2756382f86e7,
  BindingKind::Direct,
  ABI_2756382f86e7,
  super::layouts_012::Layout_af0d7a955cbb
);
impl Binding for Binding_2756382f86e7 {
  const SPEC: BindingSpec = SPEC_2756382f86e7;
}

pub struct Binding_3928afb50581;
pub const ID_3928afb50581: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryEvent",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryEvent.SetTab(System.Int32)"
);
pub const ABI_3928afb50581: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0xfd, 0xec, 0x7f, 0x6d, 0x5b, 0xa8, 0xf2, 0x91, 0x87, 0x91, 0x52, 0xbe, 0x96, 0xc9, 0x68, 0xc1, 0x27, 0xb0,
  0xce, 0xa8, 0xaf, 0x6e, 0x57, 0x09, 0x53, 0xd5, 0x92, 0x0c, 0x3b, 0x40, 0x6f
]);
pub const SPEC_3928afb50581: BindingSpec = BindingSpec::new(
  ID_3928afb50581,
  BindingKind::Direct,
  ABI_3928afb50581,
  super::layouts_012::Layout_8f5a33037f7c
);
impl Binding for Binding_3928afb50581 {
  const SPEC: BindingSpec = SPEC_3928afb50581;
}

pub struct Binding_d04c6494f087;
pub const ID_d04c6494f087: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryExpansion",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryExpansion.SetTab(System.Int32,System.Boolean)"
);
pub const ABI_d04c6494f087: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x72, 0x75, 0x4f, 0x2f, 0x7d, 0xbb, 0x97, 0x07, 0x99, 0x6a, 0x92, 0xba, 0xa9, 0xaf, 0x50, 0xc1, 0x5d, 0x09,
  0xde, 0xf0, 0xb7, 0xda, 0x9b, 0xa6, 0x87, 0x47, 0xd8, 0x3c, 0x70, 0x41, 0x40
]);
pub const SPEC_d04c6494f087: BindingSpec = BindingSpec::new(
  ID_d04c6494f087,
  BindingKind::Direct,
  ABI_d04c6494f087,
  super::layouts_013::Layout_e4d2cdebb805
);
impl Binding for Binding_d04c6494f087 {
  const SPEC: BindingSpec = SPEC_d04c6494f087;
}

pub struct Binding_8fca7fd5c752;
pub const ID_8fca7fd5c752: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryLarge",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryLarge.SetTab(System.Int32)"
);
pub const ABI_8fca7fd5c752: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x5c, 0xec, 0xbf, 0x07, 0x41, 0xda, 0xe3, 0xd1, 0xe0, 0xab, 0xeb, 0x3c, 0x5c, 0x69, 0xbd, 0xb5, 0x26, 0x8a,
  0xb3, 0x34, 0x9a, 0x5b, 0xbf, 0x1c, 0xf6, 0x73, 0x75, 0x8e, 0xc3, 0x85, 0x37
]);
pub const SPEC_8fca7fd5c752: BindingSpec = BindingSpec::new(
  ID_8fca7fd5c752,
  BindingKind::Direct,
  ABI_8fca7fd5c752,
  super::layouts_013::Layout_3c599fc24744
);
impl Binding for Binding_8fca7fd5c752 {
  const SPEC: BindingSpec = SPEC_8fca7fd5c752;
}

pub struct Binding_f1322b44f47b;
pub const ID_f1322b44f47b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryRetainer",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryRetainer.SetTab(System.Int32)"
);
pub const ABI_f1322b44f47b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x1c, 0x5f, 0x51, 0x86, 0xe5, 0x2f, 0x2c, 0x9e, 0xfc, 0xed, 0xf8, 0x64, 0x32, 0x59, 0x44, 0x0e, 0x13, 0xf3,
  0x5d, 0x2e, 0xca, 0x37, 0x73, 0x17, 0x33, 0x65, 0x06, 0x62, 0x58, 0x86, 0xc7
]);
pub const SPEC_f1322b44f47b: BindingSpec = BindingSpec::new(
  ID_f1322b44f47b,
  BindingKind::Direct,
  ABI_f1322b44f47b,
  super::layouts_013::Layout_f20e2f9dae87
);
impl Binding for Binding_f1322b44f47b {
  const SPEC: BindingSpec = SPEC_f1322b44f47b;
}

pub struct Binding_a02d72818c47;
pub const ID_a02d72818c47: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonInventoryRetainerLarge",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonInventoryRetainerLarge.SetTab(System.Int32)"
);
pub const ABI_a02d72818c47: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x71, 0x10, 0x75, 0xa5, 0xbb, 0x7a, 0x6c, 0x01, 0x17, 0xba, 0x5d, 0x16, 0x54, 0xdb, 0xb0, 0x36, 0xbc, 0x7f,
  0x1c, 0x5c, 0xcc, 0xbc, 0x16, 0xa7, 0xa8, 0x0b, 0x20, 0x60, 0x6d, 0x03, 0xbb
]);
pub const SPEC_a02d72818c47: BindingSpec = BindingSpec::new(
  ID_a02d72818c47,
  BindingKind::Direct,
  ABI_a02d72818c47,
  super::layouts_013::Layout_9d50bc5933e5
);
impl Binding for Binding_a02d72818c47 {
  const SPEC: BindingSpec = SPEC_a02d72818c47;
}

pub struct Binding_2a29225ca4bd;
pub const ID_2a29225ca4bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonItemDetail",
  "GenerateItemTooltip",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonItemDetail.GenerateItemTooltip(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*)"
);
pub const ABI_2a29225ca4bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x3f, 0xe8, 0x6c, 0xc8, 0xd8, 0xd1, 0x1c, 0xf5, 0x89, 0x9f, 0x6f, 0xbe, 0xe4, 0xb2, 0x61, 0x87, 0x14, 0x8c,
  0x4c, 0xd5, 0x22, 0xe1, 0x31, 0x70, 0x22, 0xa5, 0x84, 0x5d, 0x1a, 0x96, 0xfa
]);
pub const SPEC_2a29225ca4bd: BindingSpec = BindingSpec::new(
  ID_2a29225ca4bd,
  BindingKind::Direct,
  ABI_2a29225ca4bd,
  super::layouts_013::Layout_a83d1bdbf013
);
impl Binding for Binding_2a29225ca4bd {
  const SPEC: BindingSpec = SPEC_2a29225ca4bd;
}

pub struct Binding_6795650fe548;
pub const ID_6795650fe548: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonItemDetail",
  "UpdateGroupPositions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonItemDetail.UpdateGroupPositions(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*)"
);
pub const ABI_6795650fe548: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x02, 0x92, 0xb6, 0x67, 0x1d, 0x6d, 0x15, 0x5e, 0xb4, 0x80, 0x30, 0xf2, 0xc5, 0xc8, 0x4a, 0x83, 0xe3, 0xe9,
  0x9d, 0xca, 0xdb, 0x78, 0xb5, 0x40, 0xfd, 0x43, 0xf3, 0x91, 0xef, 0xcf, 0xe4
]);
pub const SPEC_6795650fe548: BindingSpec = BindingSpec::new(
  ID_6795650fe548,
  BindingKind::Direct,
  ABI_6795650fe548,
  super::layouts_013::Layout_a83d1bdbf013
);
impl Binding for Binding_6795650fe548 {
  const SPEC: BindingSpec = SPEC_6795650fe548;
}

pub struct Binding_82c912d8c33e;
pub const ID_82c912d8c33e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonItemSearch",
  "RunSearch",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonItemSearch.RunSearch(System.Boolean)"
);
pub const ABI_82c912d8c33e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xf8, 0x2b, 0x67, 0x84, 0x8e, 0xc1, 0x1e, 0x53, 0x90, 0xca, 0x7e, 0x4c, 0xcc, 0x8c, 0x40, 0xdc, 0x23, 0x68,
  0xc8, 0xde, 0xeb, 0xbf, 0xbb, 0xf7, 0xe2, 0x17, 0x6c, 0xa0, 0xac, 0x36, 0x75
]);
pub const SPEC_82c912d8c33e: BindingSpec = BindingSpec::new(
  ID_82c912d8c33e,
  BindingKind::Direct,
  ABI_82c912d8c33e,
  super::layouts_013::Layout_71fad0703ea2
);
impl Binding for Binding_82c912d8c33e {
  const SPEC: BindingSpec = SPEC_82c912d8c33e;
}

pub struct Binding_c1f0b0d57041;
pub const ID_c1f0b0d57041: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonListIcon",
  "SetPage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonListIcon.SetPage(System.Int32)"
);
pub const ABI_c1f0b0d57041: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0xea, 0xb3, 0xad, 0x53, 0x48, 0xc4, 0x3a, 0x70, 0xf6, 0x0f, 0xbf, 0xa0, 0xcc, 0x74, 0x04, 0xb3, 0xa2, 0xf7,
  0x9d, 0x95, 0x59, 0xf2, 0x8d, 0xd4, 0x37, 0x4d, 0xd6, 0x3f, 0xa6, 0xa0, 0xf7
]);
pub const SPEC_c1f0b0d57041: BindingSpec = BindingSpec::new(
  ID_c1f0b0d57041,
  BindingKind::Direct,
  ABI_c1f0b0d57041,
  super::layouts_013::Layout_75269aac53cd
);
impl Binding for Binding_c1f0b0d57041 {
  const SPEC: BindingSpec = SPEC_c1f0b0d57041;
}

pub struct Binding_405543740324;
pub const ID_405543740324: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonMainCross",
  "RefreshCurrentItemNodes",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.RefreshCurrentItemNodes"
);
pub const ABI_405543740324: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xd1, 0xfe, 0xf2, 0x34, 0xe6, 0xc4, 0xcd, 0xac, 0x64, 0xae, 0x26, 0x1f, 0xf7, 0x3c, 0x61, 0xd0, 0xf4, 0xcf,
  0xd7, 0x5c, 0xc9, 0xfe, 0x74, 0xb4, 0x3c, 0x29, 0xa5, 0x92, 0x8f, 0x2b, 0x48
]);
pub const SPEC_405543740324: BindingSpec = BindingSpec::new(
  ID_405543740324,
  BindingKind::Direct,
  ABI_405543740324,
  super::layouts_013::Layout_40d5ede942c2
);
impl Binding for Binding_405543740324 {
  const SPEC: BindingSpec = SPEC_405543740324;
}

pub struct Binding_beef7949bfcd;
pub const ID_beef7949bfcd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonMainCross",
  "StdVectorCommandDataInsert",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.StdVectorCommandDataInsert(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.CommandData}*,FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.CommandData*,FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.CommandData*)"
);
pub const ABI_beef7949bfcd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0x58, 0x3d, 0x58, 0x74, 0xf8, 0x24, 0x3a, 0x34, 0xe7, 0x97, 0x0a, 0x27, 0xd9, 0x7b, 0x2c, 0x44, 0x47, 0x55,
  0x0b, 0x28, 0x73, 0xb8, 0x40, 0xaf, 0x0a, 0x2f, 0x2d, 0x35, 0x99, 0xf0, 0xb0
]);
pub const SPEC_beef7949bfcd: BindingSpec = BindingSpec::new(
  ID_beef7949bfcd,
  BindingKind::Direct,
  ABI_beef7949bfcd,
  super::layouts_013::Layout_40d5ede942c2
);
impl Binding for Binding_beef7949bfcd {
  const SPEC: BindingSpec = SPEC_beef7949bfcd;
}

pub struct Binding_f6648b2b6d65;
pub const ID_f6648b2b6d65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonMainCross",
  "UpdateHelpText",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonMainCross.UpdateHelpText(System.Boolean)"
);
pub const ABI_f6648b2b6d65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0x1d, 0x51, 0x38, 0xea, 0x82, 0xd0, 0xee, 0x35, 0x74, 0x5f, 0xd2, 0x81, 0x59, 0xae, 0x35, 0x6d, 0x83, 0x06,
  0xce, 0xa5, 0x58, 0x0f, 0x1c, 0x58, 0x1a, 0x3a, 0x86, 0xef, 0x50, 0x02, 0x42
]);
pub const SPEC_f6648b2b6d65: BindingSpec = BindingSpec::new(
  ID_f6648b2b6d65,
  BindingKind::Direct,
  ABI_f6648b2b6d65,
  super::layouts_013::Layout_40d5ede942c2
);
impl Binding for Binding_f6648b2b6d65 {
  const SPEC: BindingSpec = SPEC_f6648b2b6d65;
}

pub struct Binding_db87edd0f583;
pub const ID_db87edd0f583: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonMinionMountBase",
  "SwitchToFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonMinionMountBase.SwitchToFavorites"
);
pub const ABI_db87edd0f583: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x99, 0x19, 0x4c, 0xa4, 0x3a, 0x64, 0xc2, 0xcb, 0x06, 0x9b, 0xd7, 0x71, 0x99, 0x2f, 0xea, 0x24, 0xbb, 0x70,
  0x7a, 0xf3, 0xf6, 0x11, 0xed, 0xf1, 0x34, 0xad, 0x72, 0x0c, 0xbe, 0x7c, 0x1b
]);
pub const SPEC_db87edd0f583: BindingSpec = BindingSpec::new(
  ID_db87edd0f583,
  BindingKind::Direct,
  ABI_db87edd0f583,
  super::layouts_013::Layout_f2044929375c
);
impl Binding for Binding_db87edd0f583 {
  const SPEC: BindingSpec = SPEC_db87edd0f583;
}

pub struct Binding_425fe1307265;
pub const ID_425fe1307265: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "BakePlateRenderer",
  "AllocateBake",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer.AllocateBake(FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.NamePlateObject*)~System.Boolean"
);
pub const ABI_425fe1307265: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0xdf, 0x00, 0x37, 0x26, 0xd6, 0xe9, 0x8d, 0x9d, 0xfd, 0xbe, 0x9a, 0xe1, 0xcd, 0x14, 0xfb, 0x71, 0xac, 0xee,
  0x84, 0xc4, 0x60, 0x5e, 0x99, 0xce, 0x6e, 0x8e, 0xe0, 0x5e, 0x18, 0x67, 0x25
]);
pub const SPEC_425fe1307265: BindingSpec = BindingSpec::new(
  ID_425fe1307265,
  BindingKind::Direct,
  ABI_425fe1307265,
  super::layouts_013::Layout_85e3b09fd34e
);
impl Binding for Binding_425fe1307265 {
  const SPEC: BindingSpec = SPEC_425fe1307265;
}

pub struct Binding_8d01675612f7;
pub const ID_8d01675612f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "BakePlateRenderer",
  "Draw",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer.Draw(FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*)"
);
pub const ABI_8d01675612f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x23, 0xb3, 0xc9, 0x5a, 0x73, 0x6b, 0x69, 0x0e, 0xa1, 0x70, 0x41, 0xb6, 0x8a, 0x0a, 0x28, 0x0f, 0x32, 0x06,
  0x9d, 0x00, 0x93, 0xa1, 0x35, 0xb1, 0xb7, 0x52, 0x72, 0xac, 0x1d, 0x07, 0xaa
]);
pub const SPEC_8d01675612f7: BindingSpec = BindingSpec::new(
  ID_8d01675612f7,
  BindingKind::Virtual,
  ABI_8d01675612f7,
  super::layouts_013::Layout_85e3b09fd34e
);
impl Binding for Binding_8d01675612f7 {
  const SPEC: BindingSpec = SPEC_8d01675612f7;
}

pub struct Binding_f08039696613;
pub const ID_f08039696613: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "BakePlateRenderer",
  "DrawBaked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer.DrawBaked(FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*,FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakeData*)"
);
pub const ABI_f08039696613: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x82, 0xd1, 0xf8, 0xf3, 0x55, 0xc3, 0x08, 0xd5, 0xac, 0x27, 0xd8, 0x84, 0x00, 0x3d, 0x12, 0x94, 0x77, 0x5d,
  0x56, 0xda, 0x97, 0x7a, 0xcc, 0xe0, 0x24, 0x71, 0x4f, 0xe2, 0x00, 0xb1, 0x27
]);
pub const SPEC_f08039696613: BindingSpec = BindingSpec::new(
  ID_f08039696613,
  BindingKind::Direct,
  ABI_f08039696613,
  super::layouts_013::Layout_85e3b09fd34e
);
impl Binding for Binding_f08039696613 {
  const SPEC: BindingSpec = SPEC_f08039696613;
}

pub struct Binding_973f2fa64000;
pub const ID_973f2fa64000: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "BakePlateRenderer",
  "PrepareNode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.BakePlateRenderer.PrepareNode(FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.TextDrawArea*,FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontSet*,FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*)"
);
pub const ABI_973f2fa64000: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x76, 0x16, 0xa1, 0xf2, 0x97, 0xc0, 0x79, 0x18, 0x70, 0x6b, 0xa4, 0xb4, 0xa2, 0x54, 0x50, 0xbc, 0xc0, 0xda,
  0x39, 0x52, 0xe1, 0x11, 0x92, 0x7b, 0xf4, 0xb2, 0x51, 0xaf, 0x38, 0xa0, 0x19
]);
pub const SPEC_973f2fa64000: BindingSpec = BindingSpec::new(
  ID_973f2fa64000,
  BindingKind::Virtual,
  ABI_973f2fa64000,
  super::layouts_013::Layout_85e3b09fd34e
);
impl Binding for Binding_973f2fa64000 {
  const SPEC: BindingSpec = SPEC_973f2fa64000;
}

pub struct Binding_953b271c239a;
pub const ID_953b271c239a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonNamePlate",
  "UpdateAllNamePlates",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonNamePlate.UpdateAllNamePlates"
);
pub const ABI_953b271c239a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x4e, 0x93, 0x00, 0xc8, 0xb7, 0xd2, 0xa6, 0xe2, 0x3a, 0xdd, 0x87, 0x49, 0xc7, 0xb7, 0x2e, 0xaf, 0xc8, 0x2c,
  0x4c, 0x8d, 0xd1, 0xc1, 0xed, 0x14, 0xa9, 0xa6, 0x1f, 0x45, 0x60, 0xb4, 0xcf
]);
pub const SPEC_953b271c239a: BindingSpec = BindingSpec::new(
  ID_953b271c239a,
  BindingKind::Direct,
  ABI_953b271c239a,
  super::layouts_013::Layout_2f408639f54d
);
impl Binding for Binding_953b271c239a {
  const SPEC: BindingSpec = SPEC_953b271c239a;
}

pub struct Binding_e662b8093b65;
pub const ID_e662b8093b65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonPvPCharacter",
  "UpdateClasses",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonPvPCharacter.UpdateClasses(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData**,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData**)"
);
pub const ABI_e662b8093b65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x8f, 0x8b, 0x94, 0x50, 0xe2, 0xdc, 0xec, 0xd6, 0xa1, 0x79, 0x41, 0x94, 0x24, 0x62, 0x00, 0xc9, 0x1b, 0xbd,
  0x17, 0x21, 0xd1, 0x41, 0x2b, 0x67, 0x89, 0xaf, 0x23, 0x74, 0xc0, 0x00, 0x8b
]);
pub const SPEC_e662b8093b65: BindingSpec = BindingSpec::new(
  ID_e662b8093b65,
  BindingKind::Direct,
  ABI_e662b8093b65,
  super::layouts_013::Layout_8b6e5e630205
);
impl Binding for Binding_e662b8093b65 {
  const SPEC: BindingSpec = SPEC_e662b8093b65;
}

pub struct Binding_d17baf0d4467;
pub const ID_d17baf0d4467: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonRecipeMaterialList",
  "SetWindowLock",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonRecipeMaterialList.SetWindowLock(System.Boolean)"
);
pub const ABI_d17baf0d4467: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xee, 0x47, 0xf1, 0x66, 0xbb, 0xe8, 0x65, 0x1b, 0x88, 0x1f, 0x7f, 0x46, 0xbc, 0x4e, 0xc8, 0xfe, 0xbc, 0x88,
  0xc4, 0xf9, 0x41, 0x6f, 0x18, 0x20, 0x64, 0x0f, 0x4e, 0x03, 0xbe, 0xa2, 0xa5
]);
pub const SPEC_d17baf0d4467: BindingSpec = BindingSpec::new(
  ID_d17baf0d4467,
  BindingKind::Direct,
  ABI_d17baf0d4467,
  super::layouts_013::Layout_274a5980250e
);
impl Binding for Binding_d17baf0d4467 {
  const SPEC: BindingSpec = SPEC_d17baf0d4467;
}

pub struct Binding_44e5eadc4873;
pub const ID_44e5eadc4873: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonSalvageItemSelector",
  "PopulateSalvageItemListItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonSalvageItemSelector.PopulateSalvageItemListItem(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode**,FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*)"
);
pub const ABI_44e5eadc4873: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xad, 0xea, 0x6c, 0x35, 0x5b, 0x33, 0x05, 0x84, 0x07, 0xdb, 0xb5, 0x08, 0xd6, 0x4a, 0x5b, 0x1a, 0xab, 0x57,
  0x64, 0xb3, 0xb3, 0x67, 0x10, 0x3c, 0x41, 0x6e, 0xd7, 0xda, 0x68, 0xed, 0x70
]);
pub const SPEC_44e5eadc4873: BindingSpec = BindingSpec::new(
  ID_44e5eadc4873,
  BindingKind::Direct,
  ABI_44e5eadc4873,
  super::layouts_013::Layout_c259471039cc
);
impl Binding for Binding_44e5eadc4873 {
  const SPEC: BindingSpec = SPEC_44e5eadc4873;
}

pub struct Binding_308eb5c70d22;
pub const ID_308eb5c70d22: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "AddonSatisfactionList",
  "SetTab",
  "M:FFXIVClientStructs.FFXIV.Client.UI.AddonSatisfactionList.SetTab(System.Int32,System.Boolean)"
);
pub const ABI_308eb5c70d22: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x32, 0x74, 0x6b, 0xcc, 0x24, 0x92, 0xed, 0xe3, 0xef, 0x6a, 0xd9, 0xbe, 0x86, 0xee, 0xbf, 0x29, 0x2f, 0xff,
  0x54, 0x18, 0xec, 0xe1, 0x3a, 0xf6, 0x17, 0x26, 0x85, 0x71, 0x31, 0xf3, 0x99
]);
pub const SPEC_308eb5c70d22: BindingSpec = BindingSpec::new(
  ID_308eb5c70d22,
  BindingKind::Direct,
  ABI_308eb5c70d22,
  super::layouts_013::Layout_23c60623c4ff
);
impl Binding for Binding_308eb5c70d22 {
  const SPEC: BindingSpec = SPEC_308eb5c70d22;
}

pub struct Binding_ee58040b0322;
pub const ID_ee58040b0322: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentAlarm",
  "DeleteAlarm",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAlarm.DeleteAlarm(System.Byte,System.Boolean)"
);
pub const ABI_ee58040b0322: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xd6, 0x39, 0x55, 0x45, 0x04, 0xd1, 0xd8, 0x81, 0x84, 0xd1, 0xb8, 0x3e, 0xcd, 0x15, 0x13, 0x89, 0x82, 0x00,
  0x9b, 0xeb, 0xa8, 0x1a, 0x13, 0x81, 0x9c, 0x0a, 0xd7, 0x4a, 0x7c, 0x78, 0xe1
]);
pub const SPEC_ee58040b0322: BindingSpec = BindingSpec::new(
  ID_ee58040b0322,
  BindingKind::Direct,
  ABI_ee58040b0322,
  super::layouts_013::Layout_f93abbe67392
);
impl Binding for Binding_ee58040b0322 {
  const SPEC: BindingSpec = SPEC_ee58040b0322;
}

pub struct Binding_c52bf449e186;
pub const ID_c52bf449e186: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentAlarm",
  "DeleteAllAlarms",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAlarm.DeleteAllAlarms"
);
pub const ABI_c52bf449e186: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x37, 0xc1, 0x0b, 0x65, 0x30, 0x19, 0xca, 0x84, 0x0a, 0xb4, 0xf3, 0x68, 0x24, 0xd6, 0x45, 0x76, 0xda, 0xba, 0xdc,
  0x67, 0xee, 0x07, 0x2b, 0x71, 0x1b, 0x2d, 0x56, 0x6b, 0xd3, 0x75, 0x80, 0x9f
]);
pub const SPEC_c52bf449e186: BindingSpec = BindingSpec::new(
  ID_c52bf449e186,
  BindingKind::Direct,
  ABI_c52bf449e186,
  super::layouts_013::Layout_f93abbe67392
);
impl Binding for Binding_c52bf449e186 {
  const SPEC: BindingSpec = SPEC_c52bf449e186;
}

pub struct Binding_43a3d4598911;
pub const ID_43a3d4598911: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentAozContentBriefing",
  "IsWeeklyChallengeComplete",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentAozContentBriefing.IsWeeklyChallengeComplete(System.Byte)~System.Boolean"
);
pub const ABI_43a3d4598911: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xf3, 0x4f, 0xe5, 0xb6, 0xb1, 0x85, 0x64, 0x99, 0x3d, 0x3a, 0x5b, 0xc9, 0xcd, 0x83, 0x8b, 0xc6, 0xdd, 0x46,
  0x1d, 0x03, 0x02, 0x76, 0x78, 0xf9, 0x09, 0xb2, 0xf4, 0x2e, 0x45, 0x07, 0x96
]);
pub const SPEC_43a3d4598911: BindingSpec = BindingSpec::new(
  ID_43a3d4598911,
  BindingKind::Direct,
  ABI_43a3d4598911,
  super::layouts_013::Layout_1636beaef1c7
);
impl Binding for Binding_43a3d4598911 {
  const SPEC: BindingSpec = SPEC_43a3d4598911;
}

pub struct Binding_020fc133badf;
pub const ID_020fc133badf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentArchiveItem",
  "ViewArchiveItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentArchiveItem.ViewArchiveItem(System.UInt32)"
);
pub const ABI_020fc133badf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xfd, 0x6d, 0x03, 0x33, 0x44, 0xd7, 0x81, 0x48, 0x8f, 0x21, 0x86, 0xf3, 0x13, 0x78, 0xcb, 0xa1, 0x19, 0x48,
  0xf8, 0x63, 0x24, 0xea, 0xf7, 0x87, 0x26, 0xd1, 0xa5, 0x1f, 0x09, 0xc9, 0x43
]);
pub const SPEC_020fc133badf: BindingSpec = BindingSpec::new(
  ID_020fc133badf,
  BindingKind::Direct,
  ABI_020fc133badf,
  super::layouts_013::Layout_525fb12954dd
);
impl Binding for Binding_020fc133badf {
  const SPEC: BindingSpec = SPEC_020fc133badf;
}

pub struct Binding_3408cdb61bbc;
pub const ID_3408cdb61bbc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditor",
  "OpenForGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditor.OpenForGearset(System.Int32)"
);
pub const ABI_3408cdb61bbc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x3a, 0x02, 0x08, 0xca, 0xfe, 0xb3, 0x5f, 0x8b, 0xbd, 0x75, 0x05, 0xf6, 0x14, 0xa1, 0xad, 0x8e, 0xf3, 0xc1,
  0xbf, 0x5a, 0x59, 0x15, 0x5a, 0xd1, 0x2e, 0x94, 0x06, 0x2d, 0x90, 0xa6, 0xcf
]);
pub const SPEC_3408cdb61bbc: BindingSpec = BindingSpec::new(
  ID_3408cdb61bbc,
  BindingKind::Direct,
  ABI_3408cdb61bbc,
  super::layouts_013::Layout_8f8fa16226c3
);
impl Binding for Binding_3408cdb61bbc {
  const SPEC: BindingSpec = SPEC_3408cdb61bbc;
}

pub struct Binding_7167d8a20225;
pub const ID_7167d8a20225: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditorState",
  "GetPresetIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditorState.GetPresetIndex(System.UInt16,System.UInt16,System.UInt16)~System.Int32"
);
pub const ABI_7167d8a20225: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xd7, 0x10, 0x60, 0x83, 0x46, 0x78, 0x61, 0xb9, 0x76, 0x9b, 0xcc, 0x68, 0x7c, 0x7f, 0x49, 0x8a, 0xe3, 0xc0,
  0x6e, 0xc5, 0xd9, 0xd0, 0x28, 0x84, 0x39, 0x99, 0x5e, 0xb2, 0xbe, 0x30, 0x11
]);
pub const SPEC_7167d8a20225: BindingSpec = BindingSpec::new(
  ID_7167d8a20225,
  BindingKind::Direct,
  ABI_7167d8a20225,
  super::layouts_013::Layout_82139d81229f
);
impl Binding for Binding_7167d8a20225 {
  const SPEC: BindingSpec = SPEC_7167d8a20225;
}

pub struct Binding_dba2c5c92837;
pub const ID_dba2c5c92837: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditorState",
  "Save",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditorState.Save"
);
pub const ABI_dba2c5c92837: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0x35, 0x56, 0xff, 0x5c, 0xfc, 0xd1, 0x6b, 0x4f, 0xba, 0x08, 0xcf, 0x43, 0x84, 0x94, 0xac, 0xb9, 0x5a, 0xc5,
  0xe3, 0x7a, 0xf1, 0x24, 0xef, 0xde, 0x29, 0xa2, 0x42, 0x3f, 0x17, 0x07, 0xb4
]);
pub const SPEC_dba2c5c92837: BindingSpec = BindingSpec::new(
  ID_dba2c5c92837,
  BindingKind::Direct,
  ABI_dba2c5c92837,
  super::layouts_013::Layout_82139d81229f
);
impl Binding for Binding_dba2c5c92837 {
  const SPEC: BindingSpec = SPEC_dba2c5c92837;
}

pub struct Binding_4a337374421e;
pub const ID_4a337374421e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditorState",
  "SetAccent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditorState.SetAccent(System.Int32)~System.Boolean"
);
pub const ABI_4a337374421e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0xf5, 0x8c, 0xce, 0xe4, 0x82, 0xe1, 0x0a, 0xe7, 0x51, 0x09, 0xc8, 0xc4, 0x8f, 0x5d, 0x03, 0xc8, 0xdb, 0xb3,
  0x4c, 0xe9, 0x4f, 0x6b, 0x7c, 0x36, 0x9a, 0xaf, 0xf5, 0xca, 0x95, 0x32, 0x79
]);
pub const SPEC_4a337374421e: BindingSpec = BindingSpec::new(
  ID_4a337374421e,
  BindingKind::Direct,
  ABI_4a337374421e,
  super::layouts_013::Layout_82139d81229f
);
impl Binding for Binding_4a337374421e {
  const SPEC: BindingSpec = SPEC_4a337374421e;
}

pub struct Binding_725fb6c6d4e9;
pub const ID_725fb6c6d4e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditorState",
  "SetFrame",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditorState.SetFrame(System.Int32)~System.Boolean"
);
pub const ABI_725fb6c6d4e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x82, 0xe3, 0x6d, 0x93, 0xcd, 0x50, 0x8b, 0x08, 0x2f, 0xc1, 0x89, 0xc0, 0x05, 0x3b, 0x27, 0x53, 0xae, 0x09,
  0xd7, 0x1a, 0x88, 0x26, 0xf4, 0x74, 0xb5, 0x86, 0x0a, 0x04, 0x5c, 0xd5, 0xb6
]);
pub const SPEC_725fb6c6d4e9: BindingSpec = BindingSpec::new(
  ID_725fb6c6d4e9,
  BindingKind::Direct,
  ABI_725fb6c6d4e9,
  super::layouts_013::Layout_82139d81229f
);
impl Binding for Binding_725fb6c6d4e9 {
  const SPEC: BindingSpec = SPEC_725fb6c6d4e9;
}

pub struct Binding_793f07894b86;
pub const ID_793f07894b86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentBannerEditorState",
  "SetHasChanged",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentBannerEditorState.SetHasChanged(System.Boolean)"
);
pub const ABI_793f07894b86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0xfd, 0xcc, 0xb8, 0xc9, 0x8b, 0xa0, 0xeb, 0x70, 0xd1, 0x48, 0xa0, 0xca, 0x31, 0x47, 0xf6, 0x51, 0x2f, 0x07,
  0xfe, 0x5d, 0x0d, 0x56, 0x38, 0xc6, 0x19, 0x83, 0x4a, 0xd4, 0x15, 0x51, 0x8b
]);
pub const SPEC_793f07894b86: BindingSpec = BindingSpec::new(
  ID_793f07894b86,
  BindingKind::Direct,
  ABI_793f07894b86,
  super::layouts_013::Layout_82139d81229f
);
impl Binding for Binding_793f07894b86 {
  const SPEC: BindingSpec = SPEC_793f07894b86;
}

pub struct Binding_3ba89899315a;
pub const ID_3ba89899315a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentCatch",
  "UpdateCatch",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCatch.UpdateCatch(System.UInt32,System.Boolean,System.UInt16,System.Byte,System.Byte,System.Byte,System.Byte,System.Boolean,System.Boolean,System.Byte,System.Byte)"
);
pub const ABI_3ba89899315a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x9b, 0x3c, 0x1f, 0xbf, 0x12, 0x96, 0xa9, 0xfc, 0x88, 0xbf, 0x01, 0x2c, 0x3c, 0xa0, 0x86, 0x60, 0x1b, 0xb8,
  0x4f, 0x01, 0xd7, 0x05, 0xcc, 0xc9, 0xbd, 0x87, 0xee, 0x4e, 0xe4, 0x0d, 0xa1
]);
pub const SPEC_3ba89899315a: BindingSpec = BindingSpec::new(
  ID_3ba89899315a,
  BindingKind::Direct,
  ABI_3ba89899315a,
  super::layouts_013::Layout_1ef49740fb57
);
impl Binding for Binding_3ba89899315a {
  const SPEC: BindingSpec = SPEC_3ba89899315a;
}

pub struct Binding_4d2417a08655;
pub const ID_4d2417a08655: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentCharaCard",
  "OpenCharaCardForContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCharaCard.OpenCharaCardForContentId(System.UInt64)"
);
pub const ABI_4d2417a08655: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x80, 0xca, 0x96, 0x0f, 0x90, 0xfc, 0x29, 0x0e, 0xe3, 0x11, 0xcc, 0x94, 0xcf, 0xfc, 0x5f, 0x7a, 0xa4, 0x0e,
  0xec, 0x71, 0xe9, 0x7d, 0x9a, 0x74, 0x30, 0x10, 0x94, 0x0a, 0x4c, 0x9c, 0x0a
]);
pub const SPEC_4d2417a08655: BindingSpec = BindingSpec::new(
  ID_4d2417a08655,
  BindingKind::Direct,
  ABI_4d2417a08655,
  super::layouts_013::Layout_4c269acd40cd
);
impl Binding for Binding_4d2417a08655 {
  const SPEC: BindingSpec = SPEC_4d2417a08655;
}

pub struct Binding_1cec028729d9;
pub const ID_1cec028729d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentCharaCard",
  "OpenCharaCardForObject",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCharaCard.OpenCharaCardForObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_1cec028729d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x96, 0xe2, 0xee, 0xc1, 0xdd, 0x40, 0x74, 0xc8, 0x3d, 0x26, 0x90, 0xd5, 0x8d, 0xf5, 0x8e, 0xe5, 0xb8, 0xc8,
  0xe3, 0xe8, 0xa1, 0x22, 0xcf, 0x24, 0x37, 0xca, 0xf1, 0xf2, 0x63, 0xbc, 0x7a
]);
pub const SPEC_1cec028729d9: BindingSpec = BindingSpec::new(
  ID_1cec028729d9,
  BindingKind::Direct,
  ABI_1cec028729d9,
  super::layouts_013::Layout_4c269acd40cd
);
impl Binding for Binding_1cec028729d9 {
  const SPEC: BindingSpec = SPEC_1cec028729d9;
}

pub struct Binding_d00ec6f11a57;
pub const ID_d00ec6f11a57: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentCharaCard",
  "OpenCharaCardForPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentCharaCard.OpenCharaCardForPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.CharaCardPacket*,System.Boolean)"
);
pub const ABI_d00ec6f11a57: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x46, 0x3c, 0x08, 0xba, 0xb3, 0x5e, 0x18, 0x43, 0xe8, 0xbe, 0x32, 0xba, 0x4f, 0xeb, 0x41, 0x90, 0x53, 0xc2,
  0x06, 0xe6, 0x9c, 0xf5, 0xbf, 0x2a, 0x80, 0xff, 0xab, 0xab, 0xb8, 0x62, 0x8a
]);
pub const SPEC_d00ec6f11a57: BindingSpec = BindingSpec::new(
  ID_d00ec6f11a57,
  BindingKind::Direct,
  ABI_d00ec6f11a57,
  super::layouts_013::Layout_4c269acd40cd
);
impl Binding for Binding_d00ec6f11a57 {
  const SPEC: BindingSpec = SPEC_d00ec6f11a57;
}

pub struct Binding_3d93b185b85f;
pub const ID_3d93b185b85f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentChatLog",
  "HideLogWindow",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.HideLogWindow"
);
pub const ABI_3d93b185b85f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x42, 0x7e, 0x20, 0xc5, 0xb6, 0x50, 0x5e, 0xfb, 0x18, 0x90, 0xa9, 0x79, 0xc9, 0x53, 0x2a, 0x0f, 0xce, 0xab,
  0xed, 0xab, 0xc9, 0x4d, 0x3d, 0xe0, 0x0d, 0xe2, 0x93, 0x9c, 0x89, 0x04, 0x6f
]);
pub const SPEC_3d93b185b85f: BindingSpec = BindingSpec::new(
  ID_3d93b185b85f,
  BindingKind::Direct,
  ABI_3d93b185b85f,
  super::layouts_013::Layout_9e2357c0c602
);
impl Binding for Binding_3d93b185b85f {
  const SPEC: BindingSpec = SPEC_3d93b185b85f;
}

pub struct Binding_ed657a945612;
pub const ID_ed657a945612: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentChatLog",
  "InsertTextCommandParam",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.InsertTextCommandParam(System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_ed657a945612: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xb8, 0xae, 0xb0, 0x37, 0x01, 0x7f, 0x03, 0xe5, 0x02, 0xcf, 0x66, 0x5c, 0x02, 0x90, 0x45, 0xf6, 0x7d, 0xb9,
  0x22, 0x0b, 0x77, 0x5b, 0x3e, 0xa4, 0x82, 0x49, 0x4f, 0x51, 0x03, 0xd2, 0xe8
]);
pub const SPEC_ed657a945612: BindingSpec = BindingSpec::new(
  ID_ed657a945612,
  BindingKind::Direct,
  ABI_ed657a945612,
  super::layouts_013::Layout_9e2357c0c602
);
impl Binding for Binding_ed657a945612 {
  const SPEC: BindingSpec = SPEC_ed657a945612;
}

pub struct Binding_1ac6249eb156;
pub const ID_1ac6249eb156: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentChatLog",
  "LinkItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentChatLog.LinkItem(System.UInt32)"
);
pub const ABI_1ac6249eb156: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x32, 0x43, 0x33, 0x8d, 0xc0, 0xa6, 0xd8, 0xd8, 0x0c, 0x4c, 0x0b, 0xfa, 0x51, 0xb6, 0x14, 0x62, 0x03, 0xb3,
  0x7c, 0xa1, 0xd8, 0x2a, 0xb4, 0x3a, 0x14, 0xfd, 0xa7, 0xe3, 0xf8, 0x48, 0x59
]);
pub const SPEC_1ac6249eb156: BindingSpec = BindingSpec::new(
  ID_1ac6249eb156,
  BindingKind::Direct,
  ABI_1ac6249eb156,
  super::layouts_013::Layout_9e2357c0c602
);
impl Binding for Binding_1ac6249eb156 {
  const SPEC: BindingSpec = SPEC_1ac6249eb156;
}

pub struct Binding_7c2a98b847e0;
pub const ID_7c2a98b847e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinder",
  "OpenRegularDuty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinder.OpenRegularDuty(System.UInt32,System.Boolean)"
);
pub const ABI_7c2a98b847e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x91, 0xfb, 0xc2, 0x5d, 0xce, 0xf0, 0x24, 0x93, 0x12, 0x32, 0x8b, 0x9e, 0xa7, 0x55, 0x93, 0xec, 0xf5, 0xc0,
  0x46, 0x76, 0x8a, 0x34, 0xfc, 0x15, 0x96, 0x1e, 0xf2, 0x0c, 0x5d, 0xdf, 0xd4
]);
pub const SPEC_7c2a98b847e0: BindingSpec = BindingSpec::new(
  ID_7c2a98b847e0,
  BindingKind::Direct,
  ABI_7c2a98b847e0,
  super::layouts_013::Layout_305929c47c1e
);
impl Binding for Binding_7c2a98b847e0 {
  const SPEC: BindingSpec = SPEC_7c2a98b847e0;
}

pub struct Binding_dcb4a7d8220d;
pub const ID_dcb4a7d8220d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinder",
  "OpenRouletteDuty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinder.OpenRouletteDuty(System.Byte,System.Boolean)"
);
pub const ABI_dcb4a7d8220d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xa5, 0x49, 0xbd, 0x07, 0x32, 0x6d, 0xc2, 0x8c, 0xbc, 0x49, 0x7d, 0x4d, 0xef, 0xdf, 0xd7, 0xcc, 0xd0, 0xf1,
  0xb4, 0x95, 0x88, 0x80, 0xba, 0x32, 0x81, 0x14, 0x99, 0x15, 0xda, 0xae, 0xb1
]);
pub const SPEC_dcb4a7d8220d: BindingSpec = BindingSpec::new(
  ID_dcb4a7d8220d,
  BindingKind::Direct,
  ABI_dcb4a7d8220d,
  super::layouts_013::Layout_305929c47c1e
);
impl Binding for Binding_dcb4a7d8220d {
  const SPEC: BindingSpec = SPEC_dcb4a7d8220d;
}

pub struct Binding_dee50e72f715;
pub const ID_dee50e72f715: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinder",
  "Refresh",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinder.Refresh"
);
pub const ABI_dee50e72f715: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x9d, 0xe6, 0x93, 0x4b, 0x4f, 0xa7, 0x1c, 0x71, 0x6f, 0xa3, 0x79, 0xc5, 0xc9, 0x3f, 0x6b, 0x35, 0x24, 0xc2,
  0x73, 0xcf, 0x03, 0x55, 0x88, 0x8b, 0x75, 0x29, 0x4d, 0x4f, 0xd4, 0x63, 0x84
]);
pub const SPEC_dee50e72f715: BindingSpec = BindingSpec::new(
  ID_dee50e72f715,
  BindingKind::Direct,
  ABI_dee50e72f715,
  super::layouts_013::Layout_305929c47c1e
);
impl Binding for Binding_dee50e72f715 {
  const SPEC: BindingSpec = SPEC_dee50e72f715;
}

pub struct Binding_6070050b67c8;
pub const ID_6070050b67c8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinder",
  "UpdateAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinder.UpdateAddon"
);
pub const ABI_6070050b67c8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1f, 0xb5, 0x9c, 0xb6, 0x4c, 0xe9, 0xbd, 0x00, 0x8e, 0x20, 0xc8, 0x69, 0x0c, 0x1b, 0xd3, 0x9b, 0x53, 0xf5, 0xb1,
  0x81, 0xc4, 0xbe, 0xd1, 0x0e, 0xa1, 0x31, 0xe7, 0x4e, 0xca, 0xb2, 0x8f, 0x9d
]);
pub const SPEC_6070050b67c8: BindingSpec = BindingSpec::new(
  ID_6070050b67c8,
  BindingKind::Direct,
  ABI_6070050b67c8,
  super::layouts_013::Layout_305929c47c1e
);
impl Binding for Binding_6070050b67c8 {
  const SPEC: BindingSpec = SPEC_6070050b67c8;
}

pub struct Binding_2d33689fb965;
pub const ID_2d33689fb965: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "GetMaxReceivedRewardCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.GetMaxReceivedRewardCount~System.Int32"
);
pub const ABI_2d33689fb965: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x61, 0xf3, 0x9c, 0x6a, 0xf6, 0xf2, 0x21, 0xed, 0x5f, 0x76, 0xf1, 0x88, 0xab, 0xd7, 0xc9, 0x1f, 0x18, 0xfe,
  0x81, 0x86, 0xec, 0x17, 0xd4, 0x49, 0x2c, 0x4e, 0xa3, 0xad, 0xec, 0x6e, 0x72
]);
pub const SPEC_2d33689fb965: BindingSpec = BindingSpec::new(
  ID_2d33689fb965,
  BindingKind::Direct,
  ABI_2d33689fb965,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_2d33689fb965 {
  const SPEC: BindingSpec = SPEC_2d33689fb965;
}

pub struct Binding_54326e45b728;
pub const ID_54326e45b728: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "GetReceivedRewardCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.GetReceivedRewardCount~System.Int32"
);
pub const ABI_54326e45b728: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0xf6, 0x58, 0xfa, 0x9c, 0x15, 0x36, 0x8a, 0xa0, 0x22, 0x0e, 0x8e, 0xe3, 0xf6, 0x06, 0xc1, 0xb5, 0xde, 0xff,
  0xf6, 0x2d, 0xcd, 0x8b, 0x97, 0x73, 0x25, 0x2f, 0x6b, 0x92, 0x3d, 0x8b, 0x08
]);
pub const SPEC_54326e45b728: BindingSpec = BindingSpec::new(
  ID_54326e45b728,
  BindingKind::Direct,
  ABI_54326e45b728,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_54326e45b728 {
  const SPEC: BindingSpec = SPEC_54326e45b728;
}

pub struct Binding_4a6f9e79c2f3;
pub const ID_4a6f9e79c2f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "LoadContentFinderCondition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.LoadContentFinderCondition(System.Byte)~System.Boolean"
);
pub const ABI_4a6f9e79c2f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xbe, 0x2e, 0x08, 0x87, 0xc1, 0xf0, 0xde, 0xde, 0x96, 0xec, 0x9a, 0x92, 0xaf, 0x75, 0xfe, 0xd5, 0x9b, 0x3c,
  0x95, 0x48, 0xd2, 0x4f, 0x0f, 0x43, 0x4c, 0x83, 0xc4, 0x9c, 0xc5, 0x0e, 0x76
]);
pub const SPEC_4a6f9e79c2f3: BindingSpec = BindingSpec::new(
  ID_4a6f9e79c2f3,
  BindingKind::Direct,
  ABI_4a6f9e79c2f3,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_4a6f9e79c2f3 {
  const SPEC: BindingSpec = SPEC_4a6f9e79c2f3;
}

pub struct Binding_6bdae5d931da;
pub const ID_6bdae5d931da: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "LoadContentRoulette",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.LoadContentRoulette(System.Byte)~System.Boolean"
);
pub const ABI_6bdae5d931da: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0x44, 0x9c, 0x2b, 0x9e, 0x94, 0x3a, 0x10, 0xb8, 0xf8, 0xbb, 0xeb, 0x90, 0x00, 0x5b, 0x07, 0x10, 0x60, 0x08,
  0xee, 0xcb, 0xd8, 0x04, 0xab, 0x64, 0x15, 0xa0, 0xaf, 0xb9, 0x2c, 0x5e, 0xeb
]);
pub const SPEC_6bdae5d931da: BindingSpec = BindingSpec::new(
  ID_6bdae5d931da,
  BindingKind::Direct,
  ABI_6bdae5d931da,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_6bdae5d931da {
  const SPEC: BindingSpec = SPEC_6bdae5d931da;
}

pub struct Binding_69e846871894;
pub const ID_69e846871894: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentContentsFinderInterface",
  "LoadInstanceContent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentContentsFinderInterface.LoadInstanceContent(System.Byte)~System.Boolean"
);
pub const ABI_69e846871894: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xce, 0xaf, 0x7e, 0x02, 0x15, 0xe0, 0x33, 0x0e, 0xc8, 0x2d, 0xf8, 0x8d, 0x0a, 0x4a, 0x3b, 0x8d, 0xf5, 0x9b,
  0xfa, 0x64, 0x8f, 0x79, 0x7f, 0xf4, 0x8e, 0x95, 0xf0, 0x69, 0xa9, 0x0d, 0xa3
]);
pub const SPEC_69e846871894: BindingSpec = BindingSpec::new(
  ID_69e846871894,
  BindingKind::Direct,
  ABI_69e846871894,
  super::layouts_013::Layout_2066ce34a6aa
);
impl Binding for Binding_69e846871894 {
  const SPEC: BindingSpec = SPEC_69e846871894;
}
