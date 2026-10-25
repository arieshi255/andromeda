#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_1e64c8a08481;
pub const ID_1e64c8a08481: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecipeFavoriteModule",
  "AddToFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule.AddToFavorites(System.Byte,System.UInt16)~System.UInt32"
);
pub const ABI_1e64c8a08481: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x0d, 0x75, 0xf0, 0x36, 0xa7, 0x12, 0x25, 0x5e, 0x20, 0xb8, 0x93, 0xc7, 0x9b, 0xbe, 0x1b, 0xa8, 0x42, 0x54,
  0x97, 0x1d, 0x73, 0x31, 0x3e, 0xe3, 0x2f, 0x06, 0xfd, 0x09, 0x55, 0xfe, 0x9b
]);
pub const SPEC_1e64c8a08481: BindingSpec = BindingSpec::new(
  ID_1e64c8a08481,
  BindingKind::Direct,
  ABI_1e64c8a08481,
  super::layouts_019::Layout_0ca78cf61dde
);
impl Binding for Binding_1e64c8a08481 {
  const SPEC: BindingSpec = SPEC_1e64c8a08481;
}

pub struct Binding_599266a0a27f;
pub const ID_599266a0a27f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecipeFavoriteModule",
  "GetEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule.GetEntry(System.Byte,System.UInt16)~FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule.RecipeEntry*"
);
pub const ABI_599266a0a27f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x49, 0xb9, 0x3f, 0xd2, 0xb8, 0xdc, 0xdd, 0x3c, 0x3a, 0x6a, 0x2a, 0x14, 0xd1, 0x1c, 0x4a, 0x93, 0x63, 0x55,
  0x49, 0xa7, 0xf9, 0x33, 0x75, 0x82, 0x2f, 0xc5, 0xa5, 0x7b, 0x28, 0xa0, 0x58
]);
pub const SPEC_599266a0a27f: BindingSpec = BindingSpec::new(
  ID_599266a0a27f,
  BindingKind::Direct,
  ABI_599266a0a27f,
  super::layouts_019::Layout_0ca78cf61dde
);
impl Binding for Binding_599266a0a27f {
  const SPEC: BindingSpec = SPEC_599266a0a27f;
}

pub struct Binding_c60c23a2cebf;
pub const ID_c60c23a2cebf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecipeFavoriteModule",
  "IsFavorited",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule.IsFavorited(System.Byte,System.UInt16)~System.Boolean"
);
pub const ABI_c60c23a2cebf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0x65, 0x49, 0x01, 0xe3, 0x2a, 0x78, 0xc8, 0x5c, 0x5f, 0x53, 0x92, 0x81, 0x13, 0xf1, 0x16, 0x2f, 0xce, 0xba,
  0x97, 0x8f, 0x25, 0x33, 0x20, 0x21, 0x1e, 0x8d, 0x11, 0x32, 0x3d, 0x87, 0xfa
]);
pub const SPEC_c60c23a2cebf: BindingSpec = BindingSpec::new(
  ID_c60c23a2cebf,
  BindingKind::Direct,
  ABI_c60c23a2cebf,
  super::layouts_019::Layout_0ca78cf61dde
);
impl Binding for Binding_c60c23a2cebf {
  const SPEC: BindingSpec = SPEC_c60c23a2cebf;
}

pub struct Binding_d89cc9068f3a;
pub const ID_d89cc9068f3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecipeFavoriteModule",
  "RemoveFromFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule.RemoveFromFavorites(System.Byte,System.UInt16)~System.UInt32"
);
pub const ABI_d89cc9068f3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x3a, 0x89, 0x72, 0x42, 0xef, 0xf0, 0x4f, 0x5b, 0xd5, 0x67, 0x55, 0x7e, 0xa2, 0xe2, 0xc5, 0x9b, 0xbd, 0xf4,
  0x7f, 0x9f, 0x8d, 0x5e, 0xcb, 0xaf, 0x19, 0xee, 0x04, 0x68, 0xf8, 0xd9, 0xe4
]);
pub const SPEC_d89cc9068f3a: BindingSpec = BindingSpec::new(
  ID_d89cc9068f3a,
  BindingKind::Direct,
  ABI_d89cc9068f3a,
  super::layouts_019::Layout_0ca78cf61dde
);
impl Binding for Binding_d89cc9068f3a {
  const SPEC: BindingSpec = SPEC_d89cc9068f3a;
}

pub struct Binding_1eb94c2ce67d;
pub const ID_1eb94c2ce67d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecommendEquipModule",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecommendEquipModule.Clear"
);
pub const ABI_1eb94c2ce67d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x3e, 0xc2, 0xc3, 0x05, 0x89, 0xda, 0xbe, 0xd6, 0x86, 0x69, 0xe9, 0x49, 0x1d, 0x47, 0x74, 0xbc, 0x6a, 0xf4,
  0x48, 0xfe, 0xea, 0x23, 0x2c, 0x23, 0xbd, 0x5e, 0x5b, 0x34, 0x49, 0x07, 0x2f
]);
pub const SPEC_1eb94c2ce67d: BindingSpec = BindingSpec::new(
  ID_1eb94c2ce67d,
  BindingKind::Direct,
  ABI_1eb94c2ce67d,
  super::layouts_019::Layout_4e345ba50cba
);
impl Binding for Binding_1eb94c2ce67d {
  const SPEC: BindingSpec = SPEC_1eb94c2ce67d;
}

pub struct Binding_ad06e9ba9529;
pub const ID_ad06e9ba9529: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecommendEquipModule",
  "EquipRecommendedGear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecommendEquipModule.EquipRecommendedGear"
);
pub const ABI_ad06e9ba9529: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0xee, 0xf5, 0x74, 0xaa, 0x3a, 0xe8, 0x88, 0xca, 0x1c, 0x35, 0x4d, 0xe8, 0x09, 0x13, 0x98, 0xe4, 0x0f, 0x94,
  0xb1, 0xd3, 0xb9, 0xb0, 0x16, 0xa6, 0x4a, 0x25, 0xbe, 0xa6, 0xbc, 0x16, 0x1f
]);
pub const SPEC_ad06e9ba9529: BindingSpec = BindingSpec::new(
  ID_ad06e9ba9529,
  BindingKind::Direct,
  ABI_ad06e9ba9529,
  super::layouts_019::Layout_4e345ba50cba
);
impl Binding for Binding_ad06e9ba9529 {
  const SPEC: BindingSpec = SPEC_ad06e9ba9529;
}

pub struct Binding_a3e3d999b9a9;
pub const ID_a3e3d999b9a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecommendEquipModule",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecommendEquipModule.Setup(System.Byte,System.Byte,System.UInt16,System.Byte,System.Byte,System.Byte)~System.Boolean"
);
pub const ABI_a3e3d999b9a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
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
  0x5b, 0x00, 0x09, 0x0c, 0xfb, 0x1b, 0x40, 0xe3, 0x8e, 0x23, 0x03, 0xfa, 0xcd, 0x10, 0xa9, 0x34, 0x98, 0xd1, 0x61,
  0x40, 0xf6, 0xe0, 0x81, 0x71, 0x10, 0x02, 0x94, 0x90, 0x43, 0xa5, 0x65, 0x1d
]);
pub const SPEC_a3e3d999b9a9: BindingSpec = BindingSpec::new(
  ID_a3e3d999b9a9,
  BindingKind::Direct,
  ABI_a3e3d999b9a9,
  super::layouts_019::Layout_4e345ba50cba
);
impl Binding for Binding_a3e3d999b9a9 {
  const SPEC: BindingSpec = SPEC_a3e3d999b9a9;
}

pub struct Binding_fed8612ef798;
pub const ID_fed8612ef798: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RecommendEquipModule",
  "SetupForClassJob",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RecommendEquipModule.SetupForClassJob(System.Byte)~System.Boolean"
);
pub const ABI_fed8612ef798: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0xce, 0x37, 0xf4, 0xa2, 0xa2, 0x96, 0x45, 0xdc, 0xb3, 0x86, 0xad, 0x41, 0x4b, 0x8f, 0xd7, 0x62, 0x99, 0x17,
  0xb1, 0x31, 0xd2, 0x63, 0xc7, 0x6e, 0xd9, 0x76, 0xae, 0x68, 0xe0, 0x20, 0xde
]);
pub const SPEC_fed8612ef798: BindingSpec = BindingSpec::new(
  ID_fed8612ef798,
  BindingKind::Direct,
  ABI_fed8612ef798,
  super::layouts_019::Layout_4e345ba50cba
);
impl Binding for Binding_fed8612ef798 {
  const SPEC: BindingSpec = SPEC_fed8612ef798;
}

pub struct Binding_cc62e5f5a9f3;
pub const ID_cc62e5f5a9f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ScreenLog",
  "AddLootedItemScreenLogMessage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLog.AddLootedItemScreenLogMessage(System.UInt32,System.UInt32)"
);
pub const ABI_cc62e5f5a9f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x0e, 0xcc, 0x0f, 0x2a, 0xa5, 0x3a, 0x02, 0x09, 0x9d, 0x82, 0x58, 0x38, 0x74, 0x83, 0x6d, 0xdf, 0xba, 0x05,
  0x56, 0x43, 0x25, 0xf1, 0x43, 0x33, 0x0a, 0x74, 0x43, 0xa7, 0x8f, 0xb6, 0x13
]);
pub const SPEC_cc62e5f5a9f3: BindingSpec = BindingSpec::new(
  ID_cc62e5f5a9f3,
  BindingKind::Direct,
  ABI_cc62e5f5a9f3,
  super::layouts_019::Layout_be612eaa2369
);
impl Binding for Binding_cc62e5f5a9f3 {
  const SPEC: BindingSpec = SPEC_cc62e5f5a9f3;
}

pub struct Binding_2612b0e709e2;
pub const ID_2612b0e709e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ScreenLog",
  "AddScreenLogEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLog.AddScreenLogEntry(FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLogEntry}*,FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLogEntry*)"
);
pub const ABI_2612b0e709e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x8a, 0x3d, 0x51, 0x34, 0xf2, 0xa7, 0x09, 0x19, 0xa0, 0x75, 0xcb, 0xf0, 0xf8, 0x7a, 0x8d, 0x66, 0x05, 0x19,
  0x90, 0x29, 0x42, 0xe4, 0x8a, 0xc0, 0xcc, 0x91, 0x7d, 0xf5, 0xa8, 0x00, 0xd3
]);
pub const SPEC_2612b0e709e2: BindingSpec = BindingSpec::new(
  ID_2612b0e709e2,
  BindingKind::Direct,
  ABI_2612b0e709e2,
  super::layouts_019::Layout_be612eaa2369
);
impl Binding for Binding_2612b0e709e2 {
  const SPEC: BindingSpec = SPEC_2612b0e709e2;
}

pub struct Binding_1bed76da7e0f;
pub const ID_1bed76da7e0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ScreenLog",
  "AddScreenLogMessage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLog.AddScreenLogMessage(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.Int32,System.Int32)"
);
pub const ABI_1bed76da7e0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x48, 0x07, 0xbc, 0xa1, 0x62, 0x11, 0xc0, 0xe7, 0x72, 0x3e, 0x41, 0x0f, 0xc3, 0xcc, 0x18, 0x8f, 0xda, 0xa7,
  0xbd, 0xad, 0x96, 0x49, 0xa4, 0x29, 0xa3, 0xaf, 0xc0, 0xe7, 0xd6, 0xcf, 0x34
]);
pub const SPEC_1bed76da7e0f: BindingSpec = BindingSpec::new(
  ID_1bed76da7e0f,
  BindingKind::Direct,
  ABI_1bed76da7e0f,
  super::layouts_019::Layout_be612eaa2369
);
impl Binding for Binding_1bed76da7e0f {
  const SPEC: BindingSpec = SPEC_1bed76da7e0f;
}

pub struct Binding_d9e0b0029d36;
pub const ID_d9e0b0029d36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ScreenLog",
  "ConvertLogMessageIdToScreenLogKind",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ScreenLog.ConvertLogMessageIdToScreenLogKind(System.Int32,System.Int32*)~System.Int32"
);
pub const ABI_d9e0b0029d36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0xab, 0xf9, 0x39, 0xd3, 0x6a, 0x12, 0x3f, 0xb8, 0xce, 0x3c, 0x98, 0x6b, 0x8a, 0xef, 0xda, 0xa2, 0xcb, 0xcd,
  0x25, 0x6d, 0x08, 0xe8, 0x8a, 0x11, 0xbf, 0x16, 0x03, 0x67, 0x27, 0x46, 0x8c
]);
pub const SPEC_d9e0b0029d36: BindingSpec = BindingSpec::new(
  ID_d9e0b0029d36,
  BindingKind::Direct,
  ABI_d9e0b0029d36,
  super::layouts_019::Layout_be612eaa2369
);
impl Binding for Binding_d9e0b0029d36 {
  const SPEC: BindingSpec = SPEC_d9e0b0029d36;
}

pub struct Binding_801146345b5b;
pub const ID_801146345b5b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TeleportHistoryModule",
  "AddToHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TeleportHistoryModule.AddToHistory(System.UInt16,System.Boolean,System.Byte,System.Byte,System.Byte)~System.UInt32"
);
pub const ABI_801146345b5b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0xfb, 0x75, 0xf5, 0x7b, 0x9d, 0x5c, 0xc4, 0xff, 0x0c, 0x30, 0x78, 0xf3, 0x59, 0xbd, 0xa1, 0x12, 0x32, 0x5f,
  0x86, 0x20, 0xc7, 0xb5, 0x78, 0x55, 0x0d, 0x5b, 0xb7, 0x95, 0x3e, 0x59, 0x86
]);
pub const SPEC_801146345b5b: BindingSpec = BindingSpec::new(
  ID_801146345b5b,
  BindingKind::Direct,
  ABI_801146345b5b,
  super::layouts_019::Layout_4c0d3fbc115b
);
impl Binding for Binding_801146345b5b {
  const SPEC: BindingSpec = SPEC_801146345b5b;
}

pub struct Binding_caf5e1763aaf;
pub const ID_caf5e1763aaf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TeleportHistoryModule",
  "IsInHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TeleportHistoryModule.IsInHistory(System.UInt16,System.Byte,System.Byte,System.Byte)~System.Boolean"
);
pub const ABI_caf5e1763aaf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x39, 0xdf, 0x4f, 0xda, 0xb2, 0xc8, 0x74, 0x4d, 0x2b, 0xf0, 0xbb, 0x8e, 0x92, 0xdc, 0x7d, 0xdf, 0x92, 0x0a,
  0x88, 0xf9, 0x6b, 0x51, 0x19, 0x12, 0xd5, 0x7f, 0x60, 0x34, 0x9c, 0x5b, 0x5b
]);
pub const SPEC_caf5e1763aaf: BindingSpec = BindingSpec::new(
  ID_caf5e1763aaf,
  BindingKind::Direct,
  ABI_caf5e1763aaf,
  super::layouts_019::Layout_4c0d3fbc115b
);
impl Binding for Binding_caf5e1763aaf {
  const SPEC: BindingSpec = SPEC_caf5e1763aaf;
}

pub struct Binding_21b4eb96c969;
pub const ID_21b4eb96c969: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TermFilterModule",
  "ClearEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TermFilterModule.ClearEntry(System.Int32)~System.Int32"
);
pub const ABI_21b4eb96c969: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x11, 0xa7, 0x88, 0x87, 0xf2, 0x98, 0xfb, 0x1a, 0xf2, 0x34, 0xf6, 0x68, 0x01, 0xba, 0x30, 0x99, 0x30, 0x54,
  0x04, 0xd7, 0xaf, 0xf0, 0x61, 0x9c, 0x82, 0x9c, 0xd4, 0x03, 0xb8, 0xe0, 0x77
]);
pub const SPEC_21b4eb96c969: BindingSpec = BindingSpec::new(
  ID_21b4eb96c969,
  BindingKind::Direct,
  ABI_21b4eb96c969,
  super::layouts_019::Layout_12cfe4e8758f
);
impl Binding for Binding_21b4eb96c969 {
  const SPEC: BindingSpec = SPEC_21b4eb96c969;
}

pub struct Binding_4af80eb10364;
pub const ID_4af80eb10364: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TermFilterModule",
  "SetEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TermFilterModule.SetEntry(FFXIVClientStructs.FFXIV.Client.UI.Misc.TermFilterModule.TermFilterEntry*,System.Int32,System.Boolean)~System.Int32"
);
pub const ABI_4af80eb10364: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xf2, 0x90, 0x7d, 0xec, 0x20, 0xde, 0xe8, 0xb4, 0x1b, 0xc0, 0x29, 0x72, 0x57, 0xff, 0xe9, 0xda, 0xf5, 0x26,
  0x79, 0x67, 0x58, 0xa3, 0x64, 0xa0, 0xc4, 0x1e, 0xd6, 0x69, 0x4c, 0xce, 0x3f
]);
pub const SPEC_4af80eb10364: BindingSpec = BindingSpec::new(
  ID_4af80eb10364,
  BindingKind::Direct,
  ABI_4af80eb10364,
  super::layouts_019::Layout_12cfe4e8758f
);
impl Binding for Binding_4af80eb10364 {
  const SPEC: BindingSpec = SPEC_4af80eb10364;
}

pub struct Binding_64c6891f263c;
pub const ID_64c6891f263c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuBoardOverview",
  "WriteToUnpackedBoard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuBoardOverview.WriteToUnpackedBoard(FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuUnpackedBoard*,System.Int32,FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkColorDataManager*)~System.UInt32"
);
pub const ABI_64c6891f263c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0xeb, 0xe4, 0x01, 0x88, 0x6b, 0xd1, 0x12, 0x8d, 0xf4, 0x8f, 0x41, 0xa4, 0xa9, 0xa8, 0xa0, 0x7c, 0x70, 0x39,
  0x23, 0x7c, 0xdb, 0x42, 0x87, 0x0b, 0x80, 0x67, 0xa8, 0x62, 0x91, 0x9f, 0x8d
]);
pub const SPEC_64c6891f263c: BindingSpec = BindingSpec::new(
  ID_64c6891f263c,
  BindingKind::Direct,
  ABI_64c6891f263c,
  super::layouts_019::Layout_5a5de980b65d
);
impl Binding for Binding_64c6891f263c {
  const SPEC: BindingSpec = SPEC_64c6891f263c;
}

pub struct Binding_a0bb5bcb9519;
pub const ID_a0bb5bcb9519: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "DeleteAllEmptyFolders",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.DeleteAllEmptyFolders~System.Boolean"
);
pub const ABI_a0bb5bcb9519: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x5f, 0x49, 0x71, 0x77, 0xa3, 0x5a, 0xeb, 0xa4, 0x54, 0x4b, 0x67, 0x1a, 0xf4, 0xc5, 0x3a, 0xf7, 0x6a, 0x33,
  0x0e, 0x24, 0xd0, 0x03, 0xd5, 0x7b, 0x00, 0xc5, 0x4d, 0x64, 0x0e, 0x14, 0xee
]);
pub const SPEC_a0bb5bcb9519: BindingSpec = BindingSpec::new(
  ID_a0bb5bcb9519,
  BindingKind::Direct,
  ABI_a0bb5bcb9519,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_a0bb5bcb9519 {
  const SPEC: BindingSpec = SPEC_a0bb5bcb9519;
}

pub struct Binding_443b484d5089;
pub const ID_443b484d5089: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "DeleteAllItems",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.DeleteAllItems~System.Boolean"
);
pub const ABI_443b484d5089: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0x04, 0xc8, 0x55, 0x46, 0x82, 0xe6, 0x42, 0xb3, 0xe4, 0xeb, 0x67, 0x6a, 0x1a, 0xb3, 0xa6, 0xcf, 0x76, 0x2e,
  0x36, 0x43, 0xef, 0xea, 0xad, 0x11, 0xfe, 0x96, 0xf3, 0xef, 0x10, 0xdb, 0x2f
]);
pub const SPEC_443b484d5089: BindingSpec = BindingSpec::new(
  ID_443b484d5089,
  BindingKind::Virtual,
  ABI_443b484d5089,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_443b484d5089 {
  const SPEC: BindingSpec = SPEC_443b484d5089;
}

pub struct Binding_b875fae7bbff;
pub const ID_b875fae7bbff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "GetItemOrderIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.GetItemOrderIndex(System.Int32)~System.UInt32"
);
pub const ABI_b875fae7bbff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x12, 0x79, 0xa6, 0xc0, 0x36, 0xe8, 0x19, 0x48, 0x54, 0x5e, 0x63, 0x4b, 0x3f, 0xb1, 0xc2, 0xd0, 0xa3, 0xb9,
  0xe0, 0x82, 0x07, 0x1f, 0x6a, 0x5a, 0x5f, 0xa2, 0x65, 0x4c, 0x48, 0x7d, 0x4c
]);
pub const SPEC_b875fae7bbff: BindingSpec = BindingSpec::new(
  ID_b875fae7bbff,
  BindingKind::Virtual,
  ABI_b875fae7bbff,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_b875fae7bbff {
  const SPEC: BindingSpec = SPEC_b875fae7bbff;
}

pub struct Binding_aab4f43a33ea;
pub const ID_aab4f43a33ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "GetItemUIIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.GetItemUIIndex(System.Int32)~System.UInt32"
);
pub const ABI_aab4f43a33ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x45, 0xe4, 0x48, 0x84, 0x65, 0xa8, 0x50, 0x0b, 0x18, 0x27, 0x19, 0x6c, 0x9b, 0x1a, 0xa4, 0xc7, 0xe2, 0x2f,
  0xd0, 0xe5, 0xa2, 0xec, 0x3f, 0x91, 0x6e, 0xe5, 0x57, 0xb3, 0xdd, 0xf5, 0x60
]);
pub const SPEC_aab4f43a33ea: BindingSpec = BindingSpec::new(
  ID_aab4f43a33ea,
  BindingKind::Virtual,
  ABI_aab4f43a33ea,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_aab4f43a33ea {
  const SPEC: BindingSpec = SPEC_aab4f43a33ea;
}

pub struct Binding_30cdbc332da9;
pub const ID_30cdbc332da9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "IsItemValid",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.IsItemValid(System.Int32)~System.Boolean"
);
pub const ABI_30cdbc332da9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x71, 0x0f, 0xc2, 0xa2, 0x97, 0x1d, 0xb1, 0x0b, 0x55, 0xee, 0x70, 0x9a, 0xa7, 0x62, 0x05, 0x67, 0x9d, 0x95,
  0x8c, 0xa6, 0x7b, 0x97, 0x1e, 0xf6, 0xda, 0xb5, 0x6f, 0x82, 0x90, 0x5b, 0xe8
]);
pub const SPEC_30cdbc332da9: BindingSpec = BindingSpec::new(
  ID_30cdbc332da9,
  BindingKind::Virtual,
  ABI_30cdbc332da9,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_30cdbc332da9 {
  const SPEC: BindingSpec = SPEC_30cdbc332da9;
}

pub struct Binding_3179bbb400d8;
pub const ID_3179bbb400d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuData",
  "SwapItems",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuData.SwapItems(System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_3179bbb400d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x9d, 0x91, 0xe9, 0x8a, 0xca, 0x61, 0x0f, 0x18, 0x19, 0x8b, 0xe6, 0xca, 0x72, 0x75, 0x98, 0xe6, 0x5b, 0xdc,
  0x19, 0x18, 0x7c, 0x18, 0xc4, 0x15, 0x1a, 0x33, 0x1d, 0x07, 0x00, 0xe8, 0x5f
]);
pub const SPEC_3179bbb400d8: BindingSpec = BindingSpec::new(
  ID_3179bbb400d8,
  BindingKind::Virtual,
  ABI_3179bbb400d8,
  super::layouts_019::Layout_e80b985d10f7
);
impl Binding for Binding_3179bbb400d8 {
  const SPEC: BindingSpec = SPEC_3179bbb400d8;
}

pub struct Binding_26c06811e321;
pub const ID_26c06811e321: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelper",
  "HandleRealTimeUpdatePacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.HandleRealTimeUpdatePacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.TofuRealTimeUpdatePacket}*)"
);
pub const ABI_26c06811e321: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x1f, 0xab, 0x14, 0xa4, 0x19, 0x5d, 0x8e, 0x94, 0x45, 0x54, 0x59, 0x6e, 0xe2, 0xf5, 0x38, 0x63, 0x56, 0xa0,
  0x0d, 0x5a, 0xd9, 0x46, 0xd5, 0xe4, 0xfe, 0xbd, 0x42, 0xaa, 0x76, 0x0b, 0x0e
]);
pub const SPEC_26c06811e321: BindingSpec = BindingSpec::new(
  ID_26c06811e321,
  BindingKind::Direct,
  ABI_26c06811e321,
  super::layouts_019::Layout_53c92f697e0c
);
impl Binding for Binding_26c06811e321 {
  const SPEC: BindingSpec = SPEC_26c06811e321;
}

pub struct Binding_0fb4fc5bcdd2;
pub const ID_0fb4fc5bcdd2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelper",
  "HandleStartSharingPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.HandleStartSharingPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.TofuStartSharingPacket}*)"
);
pub const ABI_0fb4fc5bcdd2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x21, 0x4e, 0xfe, 0x3b, 0x17, 0x37, 0x90, 0xcc, 0x43, 0x33, 0x44, 0x1e, 0x65, 0xff, 0xf7, 0x65, 0x01, 0xef,
  0xb0, 0xd9, 0x84, 0x6c, 0xdf, 0x89, 0x80, 0xcd, 0xd1, 0xd8, 0xa6, 0x3c, 0x94
]);
pub const SPEC_0fb4fc5bcdd2: BindingSpec = BindingSpec::new(
  ID_0fb4fc5bcdd2,
  BindingKind::Direct,
  ABI_0fb4fc5bcdd2,
  super::layouts_019::Layout_53c92f697e0c
);
impl Binding for Binding_0fb4fc5bcdd2 {
  const SPEC: BindingSpec = SPEC_0fb4fc5bcdd2;
}

pub struct Binding_e95fc03374ec;
pub const ID_e95fc03374ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelper",
  "HandleStopSharingPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.HandleStopSharingPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.TofuStopSharingPacket}*)"
);
pub const ABI_e95fc03374ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xbc, 0x70, 0xc5, 0x95, 0x95, 0x88, 0x74, 0xa7, 0x9e, 0x1a, 0x48, 0x43, 0x82, 0xae, 0xdf, 0x04, 0x8d, 0xc3,
  0xdc, 0x6a, 0xf8, 0xbc, 0x39, 0x12, 0x0d, 0xc4, 0x83, 0x18, 0xfd, 0x40, 0x6d
]);
pub const SPEC_e95fc03374ec: BindingSpec = BindingSpec::new(
  ID_e95fc03374ec,
  BindingKind::Direct,
  ABI_e95fc03374ec,
  super::layouts_019::Layout_53c92f697e0c
);
impl Binding for Binding_e95fc03374ec {
  const SPEC: BindingSpec = SPEC_e95fc03374ec;
}

pub struct Binding_0ba7a599bb62;
pub const ID_0ba7a599bb62: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelper",
  "HandleTofuConfirmationPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.HandleTofuConfirmationPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.TofuConfirmationPacket}*)"
);
pub const ABI_0ba7a599bb62: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0x8a, 0x88, 0x3e, 0x0f, 0x3f, 0xcb, 0x90, 0xd0, 0x06, 0x94, 0x03, 0x36, 0xd0, 0xf5, 0x9d, 0x8d, 0x1d, 0xcc,
  0xb8, 0xd6, 0x48, 0x17, 0x72, 0x0b, 0x89, 0x1c, 0xf6, 0xa0, 0x63, 0x38, 0xaf
]);
pub const SPEC_0ba7a599bb62: BindingSpec = BindingSpec::new(
  ID_0ba7a599bb62,
  BindingKind::Direct,
  ABI_0ba7a599bb62,
  super::layouts_019::Layout_53c92f697e0c
);
impl Binding for Binding_0ba7a599bb62 {
  const SPEC: BindingSpec = SPEC_0ba7a599bb62;
}

pub struct Binding_98816c225475;
pub const ID_98816c225475: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelperData",
  "HandleSharePacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.TofuHelperData.HandleSharePacket(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.TofuStartSharingPacket}*)~System.Boolean"
);
pub const ABI_98816c225475: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0x4a, 0x18, 0xb9, 0x24, 0x8b, 0x92, 0x6c, 0xe7, 0x6f, 0xc8, 0x99, 0xbc, 0xec, 0xe3, 0xc8, 0x13, 0xb9, 0xf6,
  0xea, 0x39, 0xc8, 0xd3, 0x83, 0x50, 0xf1, 0x14, 0x42, 0x22, 0xeb, 0x00, 0xd9
]);
pub const SPEC_98816c225475: BindingSpec = BindingSpec::new(
  ID_98816c225475,
  BindingKind::Direct,
  ABI_98816c225475,
  super::layouts_019::Layout_52a4cf3db1cc
);
impl Binding for Binding_98816c225475 {
  const SPEC: BindingSpec = SPEC_98816c225475;
}

pub struct Binding_597e2b684cb1;
pub const ID_597e2b684cb1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelperData",
  "SaveBoardAndPlaySound",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.TofuHelperData.SaveBoardAndPlaySound(FFXIVClientStructs.FFXIV.Client.Game.Network.TofuStartSharingPacket*,FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuPackedBoard*,System.UInt32,System.UInt32)"
);
pub const ABI_597e2b684cb1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x2f, 0x06, 0x28, 0xa2, 0xb1, 0x93, 0x96, 0x37, 0x88, 0x00, 0xe2, 0xed, 0xfd, 0xf8, 0x27, 0xf8, 0x34, 0xa0,
  0xf6, 0x12, 0xee, 0x3e, 0x9d, 0x3d, 0xb3, 0xbe, 0x74, 0x37, 0x3a, 0x2e, 0x2c
]);
pub const SPEC_597e2b684cb1: BindingSpec = BindingSpec::new(
  ID_597e2b684cb1,
  BindingKind::Direct,
  ABI_597e2b684cb1,
  super::layouts_019::Layout_52a4cf3db1cc
);
impl Binding for Binding_597e2b684cb1 {
  const SPEC: BindingSpec = SPEC_597e2b684cb1;
}

pub struct Binding_160bb04878a4;
pub const ID_160bb04878a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelperData",
  "SendVerificationPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.TofuHelperData.SendVerificationPacket(System.UInt64,System.UInt32)"
);
pub const ABI_160bb04878a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0x29, 0x24, 0x30, 0xd0, 0x94, 0xac, 0x34, 0x5b, 0x35, 0x13, 0xc4, 0xe3, 0xfb, 0xca, 0x09, 0xb4, 0x2c, 0x72,
  0xec, 0x9b, 0xba, 0xea, 0x93, 0x40, 0x4e, 0x9b, 0xe4, 0xe8, 0x1b, 0x25, 0x40
]);
pub const SPEC_160bb04878a4: BindingSpec = BindingSpec::new(
  ID_160bb04878a4,
  BindingKind::Direct,
  ABI_160bb04878a4,
  super::layouts_019::Layout_52a4cf3db1cc
);
impl Binding for Binding_160bb04878a4 {
  const SPEC: BindingSpec = SPEC_160bb04878a4;
}

pub struct Binding_ad34f8acdb7f;
pub const ID_ad34f8acdb7f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuHelperData",
  "ShowSharedNotification",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuHelper.TofuHelperData.ShowSharedNotification(System.Boolean,System.Boolean)"
);
pub const ABI_ad34f8acdb7f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0xf2, 0x51, 0x41, 0x97, 0x6b, 0x83, 0xe3, 0xb3, 0xde, 0x9a, 0xae, 0x30, 0x38, 0xcd, 0xa0, 0x5c, 0x69, 0x2a,
  0x84, 0xf4, 0x73, 0x9c, 0x50, 0x38, 0x80, 0x78, 0xb7, 0x3e, 0x32, 0x9a, 0x68
]);
pub const SPEC_ad34f8acdb7f: BindingSpec = BindingSpec::new(
  ID_ad34f8acdb7f,
  BindingKind::Direct,
  ABI_ad34f8acdb7f,
  super::layouts_019::Layout_52a4cf3db1cc
);
impl Binding for Binding_ad34f8acdb7f {
  const SPEC: BindingSpec = SPEC_ad34f8acdb7f;
}

pub struct Binding_499a5feaf2bb;
pub const ID_499a5feaf2bb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuModule",
  "DeleteEverything",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuModule.DeleteEverything"
);
pub const ABI_499a5feaf2bb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xf9, 0x4f, 0x6b, 0x24, 0xbf, 0xca, 0x08, 0x0e, 0xce, 0x4a, 0xc6, 0x3b, 0xa0, 0x4b, 0x45, 0x77, 0x6e, 0x9a,
  0x75, 0x13, 0xaa, 0x9c, 0xb0, 0x83, 0xc5, 0x8f, 0x06, 0x39, 0x76, 0x68, 0x24
]);
pub const SPEC_499a5feaf2bb: BindingSpec = BindingSpec::new(
  ID_499a5feaf2bb,
  BindingKind::Virtual,
  ABI_499a5feaf2bb,
  super::layouts_019::Layout_35fc8058bb3a
);
impl Binding for Binding_499a5feaf2bb {
  const SPEC: BindingSpec = SPEC_499a5feaf2bb;
}

pub struct Binding_83e4ca342be7;
pub const ID_83e4ca342be7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "TofuUnpackedBoard",
  "ReadPackedBoard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuUnpackedBoard.ReadPackedBoard(System.Int32*,System.Byte*,System.Int32)~System.Int32"
);
pub const ABI_83e4ca342be7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0xfb, 0x3a, 0xed, 0xe6, 0x39, 0x34, 0x58, 0x33, 0x58, 0x72, 0x80, 0x20, 0xa8, 0x25, 0xb8, 0xb6, 0x81, 0x24,
  0x99, 0xfa, 0x2a, 0x8b, 0x8c, 0xb1, 0xaf, 0x8c, 0x36, 0x7d, 0x6c, 0xee, 0x22
]);
pub const SPEC_83e4ca342be7: BindingSpec = BindingSpec::new(
  ID_83e4ca342be7,
  BindingKind::Direct,
  ABI_83e4ca342be7,
  super::layouts_019::Layout_b6495dcc0894
);
impl Binding for Binding_83e4ca342be7 {
  const SPEC: BindingSpec = SPEC_83e4ca342be7;
}

pub struct Binding_a703afe81c38;
pub const ID_a703afe81c38: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UiDataModule",
  "MjiCreateWorkshopPreset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UiDataModule.MjiCreateWorkshopPreset(System.UInt32,System.UInt32*,System.UInt32)"
);
pub const ABI_a703afe81c38: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0xad, 0xe5, 0x36, 0xf6, 0x2c, 0xcb, 0x33, 0x5d, 0xd7, 0xe6, 0x86, 0x24, 0x16, 0x61, 0x18, 0xc1, 0x29, 0xb1,
  0x2d, 0x86, 0x04, 0x29, 0xc0, 0xbe, 0xb8, 0x1d, 0xd2, 0xbd, 0x51, 0x69, 0xf5
]);
pub const SPEC_a703afe81c38: BindingSpec = BindingSpec::new(
  ID_a703afe81c38,
  BindingKind::Direct,
  ABI_a703afe81c38,
  super::layouts_019::Layout_e63193419853
);
impl Binding for Binding_a703afe81c38 {
  const SPEC: BindingSpec = SPEC_a703afe81c38;
}

pub struct Binding_7bc2af6df3f3;
pub const ID_7bc2af6df3f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MuteList",
  "GetByAccountId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UiDataModule.MuteList.GetByAccountId(System.UInt64)~FFXIVClientStructs.FFXIV.Client.UI.Misc.UiDataModule.MuteList.MuteListEntry*"
);
pub const ABI_7bc2af6df3f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x8c, 0x4f, 0x26, 0x1b, 0xc7, 0xda, 0xfb, 0x51, 0x7d, 0x5d, 0xa5, 0xfb, 0xff, 0x6f, 0x80, 0x03, 0x17, 0xe3,
  0x82, 0x56, 0xdd, 0xd5, 0x63, 0x03, 0xec, 0xf3, 0xaf, 0xf8, 0xdf, 0x1e, 0x61
]);
pub const SPEC_7bc2af6df3f3: BindingSpec = BindingSpec::new(
  ID_7bc2af6df3f3,
  BindingKind::Direct,
  ABI_7bc2af6df3f3,
  super::layouts_019::Layout_f31f09c28244
);
impl Binding for Binding_7bc2af6df3f3 {
  const SPEC: BindingSpec = SPEC_7bc2af6df3f3;
}

pub struct Binding_cfda4888289a;
pub const ID_cfda4888289a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MuteList",
  "Remove",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UiDataModule.MuteList.Remove(System.UInt64)~System.Boolean"
);
pub const ABI_cfda4888289a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0xef, 0x4c, 0xf9, 0x16, 0x63, 0xad, 0xa1, 0x35, 0x48, 0xfd, 0x26, 0x01, 0x9e, 0xe2, 0x07, 0x46, 0x72, 0x5d,
  0xb6, 0x91, 0x20, 0x3f, 0x87, 0x51, 0xd6, 0x91, 0x74, 0x0f, 0x87, 0xbe, 0x83
]);
pub const SPEC_cfda4888289a: BindingSpec = BindingSpec::new(
  ID_cfda4888289a,
  BindingKind::Direct,
  ABI_cfda4888289a,
  super::layouts_019::Layout_f31f09c28244
);
impl Binding for Binding_cfda4888289a {
  const SPEC: BindingSpec = SPEC_cfda4888289a;
}

pub struct Binding_9e8eaa84969b;
pub const ID_9e8eaa84969b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UiSavePackModule",
  "GetSegment",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule.GetSegment(System.Byte)~System.IntPtr"
);
pub const ABI_9e8eaa84969b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x77, 0x2a, 0x73, 0x89, 0x96, 0x75, 0x57, 0x4c, 0xda, 0xb5, 0x70, 0xcc, 0x48, 0x65, 0x58, 0x31, 0x44, 0x56,
  0x19, 0x8e, 0x94, 0xa2, 0x00, 0x1f, 0x66, 0x07, 0x46, 0x06, 0x1b, 0xfe, 0x32
]);
pub const SPEC_9e8eaa84969b: BindingSpec = BindingSpec::new(
  ID_9e8eaa84969b,
  BindingKind::Virtual,
  ABI_9e8eaa84969b,
  super::layouts_019::Layout_dfb2541a9fcc
);
impl Binding for Binding_9e8eaa84969b {
  const SPEC: BindingSpec = SPEC_9e8eaa84969b;
}

pub struct Binding_ed8eac470028;
pub const ID_ed8eac470028: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetDataSize",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetDataSize~System.UInt32"
);
pub const ABI_ed8eac470028: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x88, 0xb1, 0xdb, 0x9f, 0x5c, 0x18, 0x9b, 0xd5, 0x07, 0x12, 0xc1, 0x8f, 0x2c, 0x7e, 0xe2, 0xb7, 0xa2, 0x29,
  0xf4, 0xfd, 0x09, 0xe2, 0x51, 0x5b, 0x0e, 0x03, 0x9e, 0x2c, 0x42, 0x20, 0xc6
]);
pub const SPEC_ed8eac470028: BindingSpec = BindingSpec::new(
  ID_ed8eac470028,
  BindingKind::Virtual,
  ABI_ed8eac470028,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_ed8eac470028 {
  const SPEC: BindingSpec = SPEC_ed8eac470028;
}

pub struct Binding_e6b01af5ddbd;
pub const ID_e6b01af5ddbd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetFileSize",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetFileSize~System.UInt32"
);
pub const ABI_e6b01af5ddbd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x0a, 0x78, 0x0f, 0xb6, 0x24, 0x59, 0x2d, 0xbd, 0x31, 0x7c, 0xa1, 0xe7, 0xa9, 0x12, 0x3b, 0x02, 0x46, 0x3f,
  0x83, 0x92, 0xd0, 0xa4, 0x8d, 0x22, 0x70, 0xaa, 0x10, 0xe6, 0xf0, 0x5a, 0x48
]);
pub const SPEC_e6b01af5ddbd: BindingSpec = BindingSpec::new(
  ID_e6b01af5ddbd,
  BindingKind::Virtual,
  ABI_e6b01af5ddbd,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_e6b01af5ddbd {
  const SPEC: BindingSpec = SPEC_e6b01af5ddbd;
}

pub struct Binding_f23561b7a527;
pub const ID_f23561b7a527: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetFileType",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetFileType~System.UInt16"
);
pub const ABI_f23561b7a527: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x47, 0xd7, 0xce, 0xdc, 0xad, 0x57, 0x48, 0x67, 0x2c, 0x28, 0x86, 0xfc, 0xcc, 0x52, 0x8d, 0xc3, 0x44, 0x35,
  0x8e, 0x6f, 0x73, 0xbc, 0x64, 0x2b, 0xe6, 0x6f, 0x72, 0xdb, 0x7b, 0x99, 0x84
]);
pub const SPEC_f23561b7a527: BindingSpec = BindingSpec::new(
  ID_f23561b7a527,
  BindingKind::Virtual,
  ABI_f23561b7a527,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_f23561b7a527 {
  const SPEC: BindingSpec = SPEC_f23561b7a527;
}

pub struct Binding_9c8842bceb95;
pub const ID_9c8842bceb95: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetFileVersion",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetFileVersion~System.UInt16"
);
pub const ABI_9c8842bceb95: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0x73, 0x31, 0x11, 0x8b, 0x2f, 0xea, 0xd6, 0xbe, 0x79, 0x54, 0x58, 0x07, 0x54, 0x72, 0x15, 0x46, 0x67, 0x99,
  0x28, 0x1f, 0xaf, 0xde, 0x30, 0x44, 0x7a, 0xc2, 0xe3, 0xf3, 0x31, 0x6f, 0x36
]);
pub const SPEC_9c8842bceb95: BindingSpec = BindingSpec::new(
  ID_9c8842bceb95,
  BindingKind::Virtual,
  ABI_9c8842bceb95,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_9c8842bceb95 {
  const SPEC: BindingSpec = SPEC_9c8842bceb95;
}

pub struct Binding_474bbd210604;
pub const ID_474bbd210604: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetHasChanges",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetHasChanges~System.Boolean"
);
pub const ABI_474bbd210604: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x27, 0x9b, 0x55, 0x56, 0x54, 0x9d, 0x88, 0x76, 0xac, 0x0b, 0x02, 0x61, 0x21, 0x63, 0xe3, 0xad, 0x13, 0xad,
  0x4e, 0x38, 0x68, 0x8b, 0x67, 0xeb, 0x98, 0xef, 0x5a, 0x3b, 0x38, 0xd0, 0x0e
]);
pub const SPEC_474bbd210604: BindingSpec = BindingSpec::new(
  ID_474bbd210604,
  BindingKind::Virtual,
  ABI_474bbd210604,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_474bbd210604 {
  const SPEC: BindingSpec = SPEC_474bbd210604;
}

pub struct Binding_184cfccf59ad;
pub const ID_184cfccf59ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "GetIsSavePending",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.GetIsSavePending~System.Boolean"
);
pub const ABI_184cfccf59ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0xe2, 0xf8, 0x0a, 0x66, 0xce, 0x1a, 0xaa, 0x0b, 0x51, 0x15, 0xaf, 0xbf, 0x50, 0x33, 0xde, 0xd4, 0x86, 0x03,
  0xc5, 0x73, 0xb8, 0xfb, 0x9e, 0x09, 0x80, 0x55, 0x97, 0x33, 0x1c, 0x46, 0xc5
]);
pub const SPEC_184cfccf59ad: BindingSpec = BindingSpec::new(
  ID_184cfccf59ad,
  BindingKind::Virtual,
  ABI_184cfccf59ad,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_184cfccf59ad {
  const SPEC: BindingSpec = SPEC_184cfccf59ad;
}

pub struct Binding_1e59ff81d778;
pub const ID_1e59ff81d778: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "ReadFile",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.ReadFile(System.Boolean,System.Byte*,System.UInt16,System.UInt32)~System.Boolean"
);
pub const ABI_1e59ff81d778: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0x14, 0xa0, 0xc3, 0xf8, 0x31, 0xdd, 0x5c, 0x7a, 0xa9, 0x0b, 0x67, 0xdd, 0x5a, 0xd8, 0xe1, 0x1f, 0x7c, 0x90,
  0xfd, 0x51, 0x25, 0x27, 0x10, 0x63, 0x2a, 0x15, 0x37, 0xc0, 0xe1, 0x5d, 0x3c
]);
pub const SPEC_1e59ff81d778: BindingSpec = BindingSpec::new(
  ID_1e59ff81d778,
  BindingKind::Virtual,
  ABI_1e59ff81d778,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_1e59ff81d778 {
  const SPEC: BindingSpec = SPEC_1e59ff81d778;
}

pub struct Binding_2e8ebfb9b1f1;
pub const ID_2e8ebfb9b1f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "SaveFile",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.SaveFile(System.Boolean)"
);
pub const ABI_2e8ebfb9b1f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xf6, 0x21, 0x39, 0xf8, 0xf5, 0x70, 0x1a, 0x15, 0x3e, 0xf9, 0x56, 0x58, 0x95, 0xd7, 0xcc, 0x24, 0x24, 0xd9,
  0xe8, 0xfa, 0x0b, 0xb7, 0xeb, 0x3a, 0xd4, 0xad, 0x16, 0x2e, 0x7a, 0x6c, 0xa4
]);
pub const SPEC_2e8ebfb9b1f1: BindingSpec = BindingSpec::new(
  ID_2e8ebfb9b1f1,
  BindingKind::Virtual,
  ABI_2e8ebfb9b1f1,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_2e8ebfb9b1f1 {
  const SPEC: BindingSpec = SPEC_2e8ebfb9b1f1;
}

pub struct Binding_4eaa2a416eff;
pub const ID_4eaa2a416eff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "SetCharacterContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.SetCharacterContentId(System.UInt64)"
);
pub const ABI_4eaa2a416eff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0xa1, 0x71, 0xf4, 0xc9, 0x59, 0x5c, 0x8e, 0x45, 0x67, 0x7e, 0x4a, 0x5c, 0x24, 0x3f, 0xe3, 0xdd, 0x80, 0x87,
  0x8c, 0x8d, 0xd3, 0x9e, 0xe9, 0xaa, 0xf0, 0xa2, 0xfc, 0xbe, 0x4b, 0x15, 0xf9
]);
pub const SPEC_4eaa2a416eff: BindingSpec = BindingSpec::new(
  ID_4eaa2a416eff,
  BindingKind::Virtual,
  ABI_4eaa2a416eff,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_4eaa2a416eff {
  const SPEC: BindingSpec = SPEC_4eaa2a416eff;
}

pub struct Binding_5d15a4f28668;
pub const ID_5d15a4f28668: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "UserFileEvent",
  "WriteFile",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.UserFileManager.UserFileEvent.WriteFile(System.Byte*,System.UInt32)~System.UInt32"
);
pub const ABI_5d15a4f28668: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0x08, 0x8d, 0x74, 0x6d, 0x63, 0x9d, 0x58, 0x7a, 0x94, 0x1d, 0xd2, 0x64, 0x3a, 0x90, 0xef, 0xd1, 0x8a, 0xfa,
  0x8e, 0xa9, 0x1e, 0x1a, 0x19, 0x4d, 0x50, 0xad, 0x68, 0xb1, 0xc2, 0x2a, 0x61
]);
pub const SPEC_5d15a4f28668: BindingSpec = BindingSpec::new(
  ID_5d15a4f28668,
  BindingKind::Virtual,
  ABI_5d15a4f28668,
  super::layouts_019::Layout_24541b2ca56f
);
impl Binding for Binding_5d15a4f28668 {
  const SPEC: BindingSpec = SPEC_5d15a4f28668;
}

pub struct Binding_bf5833f10857;
pub const ID_bf5833f10857: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "XBMNoteModule",
  "IsNewPetSeen",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.XBMNoteModule.IsNewPetSeen(System.Byte)~System.Boolean"
);
pub const ABI_bf5833f10857: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0xfd, 0x95, 0x0f, 0x0a, 0xaa, 0x21, 0x9a, 0x84, 0x03, 0x5e, 0xaf, 0xc8, 0x5f, 0x40, 0x80, 0xe5, 0x1b, 0x00,
  0x11, 0x46, 0xe0, 0x89, 0x52, 0xcd, 0x26, 0xc1, 0xc0, 0xbc, 0xfc, 0x90, 0x16
]);
pub const SPEC_bf5833f10857: BindingSpec = BindingSpec::new(
  ID_bf5833f10857,
  BindingKind::Direct,
  ABI_bf5833f10857,
  super::layouts_019::Layout_5beb57d30696
);
impl Binding for Binding_bf5833f10857 {
  const SPEC: BindingSpec = SPEC_bf5833f10857;
}

pub struct Binding_c9bb690c4352;
pub const ID_c9bb690c4352: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.Ctor(FFXIVClientStructs.FFXIV.Component.GUI.AtkStage*)~FFXIVClientStructs.FFXIV.Client.UI.PreviewController*"
);
pub const ABI_c9bb690c4352: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x05, 0x3a, 0x25, 0x08, 0xa3, 0xfd, 0x59, 0x4c, 0x63, 0x23, 0x26, 0xfa, 0x6f, 0x75, 0xcd, 0x1c, 0x8d, 0xaf,
  0x1c, 0x41, 0xe1, 0x6d, 0x03, 0xd9, 0xea, 0xc7, 0x4b, 0xfe, 0x97, 0x85, 0x8e
]);
pub const SPEC_c9bb690c4352: BindingSpec = BindingSpec::new(
  ID_c9bb690c4352,
  BindingKind::Direct,
  ABI_c9bb690c4352,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_c9bb690c4352 {
  const SPEC: BindingSpec = SPEC_c9bb690c4352;
}

pub struct Binding_acfe7c98b43d;
pub const ID_acfe7c98b43d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "Detach",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.Detach"
);
pub const ABI_acfe7c98b43d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xc3, 0x15, 0xbf, 0x94, 0x22, 0x7a, 0x8b, 0x1a, 0x25, 0xce, 0xcf, 0xac, 0x36, 0x01, 0xba, 0xe6, 0x37, 0x3b,
  0x3a, 0x2e, 0xbd, 0xd8, 0xf7, 0x31, 0xc9, 0x04, 0x6d, 0x5e, 0xbf, 0x65, 0x0a
]);
pub const SPEC_acfe7c98b43d: BindingSpec = BindingSpec::new(
  ID_acfe7c98b43d,
  BindingKind::Direct,
  ABI_acfe7c98b43d,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_acfe7c98b43d {
  const SPEC: BindingSpec = SPEC_acfe7c98b43d;
}
