#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_4d2a8f9df3a6;
pub const ID_4d2a8f9df3a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsReturner",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsReturner~System.Boolean"
);
pub const ABI_4d2a8f9df3a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x70, 0x01, 0xe0, 0x04, 0x97, 0xf3, 0xb0, 0xdc, 0x90, 0x81, 0x19, 0x8b, 0xfe, 0xe9, 0x40, 0x2f, 0x8b, 0xf3,
  0x49, 0x31, 0x9d, 0x68, 0x73, 0x35, 0xaa, 0xbe, 0x75, 0xb2, 0x5f, 0xc8, 0x68
]);
pub const SPEC_4d2a8f9df3a6: BindingSpec = BindingSpec::new(
  ID_4d2a8f9df3a6,
  BindingKind::Direct,
  ABI_4d2a8f9df3a6,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_4d2a8f9df3a6 {
  const SPEC: BindingSpec = SPEC_4d2a8f9df3a6;
}

pub struct Binding_87b3ab04eef5;
pub const ID_87b3ab04eef5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsSecretRecipeBookUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsSecretRecipeBookUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_87b3ab04eef5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x6e, 0x04, 0xe4, 0x09, 0xa0, 0x40, 0xd1, 0x53, 0xb0, 0x3d, 0x4a, 0x12, 0xc6, 0xdb, 0x46, 0x14, 0xcb, 0x12,
  0xa1, 0x1f, 0xb0, 0x11, 0x74, 0x7e, 0x57, 0x4e, 0x06, 0x5a, 0xc7, 0x01, 0x95
]);
pub const SPEC_87b3ab04eef5: BindingSpec = BindingSpec::new(
  ID_87b3ab04eef5,
  BindingKind::Direct,
  ABI_87b3ab04eef5,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_87b3ab04eef5 {
  const SPEC: BindingSpec = SPEC_87b3ab04eef5;
}

pub struct Binding_e8bb00eb9a08;
pub const ID_e8bb00eb9a08: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsTradeMentor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsTradeMentor~System.Boolean"
);
pub const ABI_e8bb00eb9a08: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xd0, 0xca, 0x09, 0xba, 0x56, 0xde, 0x7e, 0x13, 0xc0, 0x66, 0xbc, 0xbc, 0xf1, 0x92, 0xc9, 0x0f, 0x86, 0x5f,
  0x5c, 0xb1, 0x81, 0x71, 0xb9, 0xc8, 0x70, 0x34, 0x2a, 0x9c, 0x19, 0xc6, 0x73
]);
pub const SPEC_e8bb00eb9a08: BindingSpec = BindingSpec::new(
  ID_e8bb00eb9a08,
  BindingKind::Direct,
  ABI_e8bb00eb9a08,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_e8bb00eb9a08 {
  const SPEC: BindingSpec = SPEC_e8bb00eb9a08;
}

pub struct Binding_25a0607adacd;
pub const ID_25a0607adacd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsWeeklyBingoExpired",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsWeeklyBingoExpired~System.Boolean"
);
pub const ABI_25a0607adacd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x64, 0xd8, 0xe6, 0x1a, 0x0a, 0x50, 0xd7, 0x8a, 0x51, 0x40, 0xf9, 0xb7, 0x0b, 0x79, 0x3e, 0x53, 0xa4, 0x8d,
  0x6e, 0xde, 0x6d, 0x05, 0x74, 0xf2, 0x62, 0xe6, 0xf8, 0x9d, 0xd8, 0x25, 0x7e
]);
pub const SPEC_25a0607adacd: BindingSpec = BindingSpec::new(
  ID_25a0607adacd,
  BindingKind::Direct,
  ABI_25a0607adacd,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_25a0607adacd {
  const SPEC: BindingSpec = SPEC_25a0607adacd;
}

pub struct Binding_4ab123941d17;
pub const ID_4ab123941d17: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsWeeklyBingoStickerPlaced",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsWeeklyBingoStickerPlaced(System.Int32)~System.Boolean"
);
pub const ABI_4ab123941d17: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x11, 0x0e, 0x08, 0x0a, 0x99, 0x5a, 0x8b, 0xcd, 0x8c, 0xf8, 0x03, 0xb1, 0x58, 0x73, 0xa5, 0xbf, 0x27, 0x1a,
  0x9c, 0xc0, 0x3d, 0xc6, 0xbf, 0x31, 0xd3, 0xe6, 0xb7, 0x37, 0xb4, 0x0d, 0xa4
]);
pub const SPEC_4ab123941d17: BindingSpec = BindingSpec::new(
  ID_4ab123941d17,
  BindingKind::Direct,
  ABI_4ab123941d17,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_4ab123941d17 {
  const SPEC: BindingSpec = SPEC_4ab123941d17;
}

pub struct Binding_a36db0e433a2;
pub const ID_a36db0e433a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "SetGlassesStyleUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.SetGlassesStyleUnlocked(System.UInt16,System.Boolean)"
);
pub const ABI_a36db0e433a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x33, 0xc0, 0x4d, 0x80, 0x69, 0x1a, 0x49, 0x9e, 0x34, 0x3a, 0xbc, 0x7a, 0xbf, 0x04, 0xc3, 0x72, 0x0a, 0xd0,
  0x27, 0x07, 0xc8, 0x9e, 0x1a, 0x3f, 0xab, 0x93, 0xee, 0xf2, 0x4e, 0xb5, 0xec
]);
pub const SPEC_a36db0e433a2: BindingSpec = BindingSpec::new(
  ID_a36db0e433a2,
  BindingKind::Direct,
  ABI_a36db0e433a2,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_a36db0e433a2 {
  const SPEC: BindingSpec = SPEC_a36db0e433a2;
}

pub struct Binding_b12bba3498be;
pub const ID_b12bba3498be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "SetOrnamentUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.SetOrnamentUnlocked(System.UInt32,System.Boolean)"
);
pub const ABI_b12bba3498be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x6e, 0x45, 0xeb, 0xf1, 0xef, 0x2e, 0xd3, 0xdf, 0xb2, 0x5f, 0x4d, 0x0d, 0x1f, 0x99, 0x9c, 0xd3, 0x54, 0xfd,
  0x14, 0x7d, 0x00, 0x04, 0x24, 0x94, 0xdc, 0x82, 0x5c, 0x3a, 0xbe, 0x21, 0x03
]);
pub const SPEC_b12bba3498be: BindingSpec = BindingSpec::new(
  ID_b12bba3498be,
  BindingKind::Direct,
  ABI_b12bba3498be,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_b12bba3498be {
  const SPEC: BindingSpec = SPEC_b12bba3498be;
}

pub struct Binding_7667fd9d169c;
pub const ID_7667fd9d169c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PublicInstance",
  "CloseInstanceSelection",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PublicInstance.CloseInstanceSelection"
);
pub const ABI_7667fd9d169c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x58, 0x68, 0xda, 0x4f, 0x60, 0xf6, 0xdc, 0x80, 0xf7, 0x46, 0xc3, 0x2a, 0xa1, 0x8e, 0x7b, 0x58, 0x57, 0xc0,
  0xc1, 0xe6, 0x34, 0xac, 0xbc, 0x6f, 0x5f, 0x62, 0x87, 0xbe, 0x18, 0xf1, 0xc2
]);
pub const SPEC_7667fd9d169c: BindingSpec = BindingSpec::new(
  ID_7667fd9d169c,
  BindingKind::Direct,
  ABI_7667fd9d169c,
  super::layouts_005::Layout_045e38ea72e6
);
impl Binding for Binding_7667fd9d169c {
  const SPEC: BindingSpec = SPEC_7667fd9d169c;
}

pub struct Binding_3507d718e637;
pub const ID_3507d718e637: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PublicInstance",
  "ShowInstanceSelection",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PublicInstance.ShowInstanceSelection(System.UInt32,System.UInt32,System.UInt32*,System.UInt32)"
);
pub const ABI_3507d718e637: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xd6, 0x2d, 0xd3, 0xdb, 0x51, 0xc7, 0xd4, 0x59, 0x1a, 0x7e, 0x97, 0x40, 0xb8, 0x8f, 0xfc, 0xef, 0x1c, 0x24,
  0x19, 0x21, 0xf9, 0xcb, 0xf0, 0xbc, 0x04, 0x4e, 0xd1, 0xb3, 0xaf, 0x8c, 0x1e
]);
pub const SPEC_3507d718e637: BindingSpec = BindingSpec::new(
  ID_3507d718e637,
  BindingKind::Direct,
  ABI_3507d718e637,
  super::layouts_005::Layout_045e38ea72e6
);
impl Binding for Binding_3507d718e637 {
  const SPEC: BindingSpec = SPEC_3507d718e637;
}

pub struct Binding_c0be46dcf442;
pub const ID_c0be46dcf442: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPreviousSeriesClaimedRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPreviousSeriesClaimedRank~System.Byte"
);
pub const ABI_c0be46dcf442: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x4c, 0xb7, 0x37, 0x8d, 0x39, 0x98, 0xa7, 0xb5, 0x7d, 0xc6, 0x03, 0x4c, 0x79, 0x11, 0xf9, 0xfd, 0xea, 0x82,
  0x2c, 0xa6, 0x35, 0xa5, 0x95, 0x5b, 0x0a, 0xc1, 0xd1, 0x41, 0x13, 0x7d, 0x05
]);
pub const SPEC_c0be46dcf442: BindingSpec = BindingSpec::new(
  ID_c0be46dcf442,
  BindingKind::Direct,
  ABI_c0be46dcf442,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_c0be46dcf442 {
  const SPEC: BindingSpec = SPEC_c0be46dcf442;
}

pub struct Binding_37af9b72a325;
pub const ID_37af9b72a325: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPreviousSeriesRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPreviousSeriesRank~System.Byte"
);
pub const ABI_37af9b72a325: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x4e, 0xfa, 0x1e, 0x22, 0x57, 0x2c, 0x92, 0x97, 0x39, 0xcc, 0x76, 0x1f, 0x96, 0x20, 0xb6, 0x8a, 0x0e, 0x19,
  0xdc, 0x42, 0x06, 0xd9, 0xea, 0x59, 0x49, 0xec, 0x24, 0x36, 0x36, 0x9b, 0xb0
]);
pub const SPEC_37af9b72a325: BindingSpec = BindingSpec::new(
  ID_37af9b72a325,
  BindingKind::Direct,
  ABI_37af9b72a325,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_37af9b72a325 {
  const SPEC: BindingSpec = SPEC_37af9b72a325;
}

pub struct Binding_a41bfd0e6ff2;
pub const ID_a41bfd0e6ff2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPvPCurrentRankExperience",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPvPCurrentRankExperience~System.UInt32"
);
pub const ABI_a41bfd0e6ff2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x00, 0x28, 0xad, 0xab, 0x5f, 0xc7, 0x6c, 0xe3, 0xbf, 0x9d, 0x15, 0x7d, 0x05, 0x0f, 0xcf, 0x5f, 0x65, 0x56,
  0x24, 0x00, 0x06, 0x8b, 0x49, 0x8d, 0x4f, 0x24, 0xbd, 0x2a, 0x9d, 0xf1, 0xa6
]);
pub const SPEC_a41bfd0e6ff2: BindingSpec = BindingSpec::new(
  ID_a41bfd0e6ff2,
  BindingKind::Direct,
  ABI_a41bfd0e6ff2,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_a41bfd0e6ff2 {
  const SPEC: BindingSpec = SPEC_a41bfd0e6ff2;
}

pub struct Binding_80f39fc41768;
pub const ID_80f39fc41768: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPvPCurrentRankNeededExperience",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPvPCurrentRankNeededExperience~System.UInt32"
);
pub const ABI_80f39fc41768: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xf1, 0xe3, 0x46, 0x6a, 0x2f, 0xff, 0x46, 0x2a, 0x3c, 0x82, 0xe1, 0x84, 0xa9, 0x89, 0x39, 0xc6, 0xd5, 0x32,
  0x21, 0x98, 0x46, 0xc8, 0xab, 0xf2, 0xeb, 0x42, 0xdf, 0x3f, 0x1c, 0x35, 0xea
]);
pub const SPEC_80f39fc41768: BindingSpec = BindingSpec::new(
  ID_80f39fc41768,
  BindingKind::Direct,
  ABI_80f39fc41768,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_80f39fc41768 {
  const SPEC: BindingSpec = SPEC_80f39fc41768;
}

pub struct Binding_e5acfef01a2b;
pub const ID_e5acfef01a2b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPvPRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPvPRank~System.Byte"
);
pub const ABI_e5acfef01a2b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xa3, 0xa2, 0xee, 0x02, 0xe2, 0x6a, 0x4c, 0xbd, 0xf9, 0xcb, 0x3b, 0x90, 0x5e, 0x25, 0x6e, 0x5e, 0x2b, 0x76,
  0x46, 0xf1, 0x70, 0xa2, 0x12, 0x45, 0xb4, 0xd5, 0x62, 0xe6, 0xf0, 0xa1, 0x5e
]);
pub const SPEC_e5acfef01a2b: BindingSpec = BindingSpec::new(
  ID_e5acfef01a2b,
  BindingKind::Direct,
  ABI_e5acfef01a2b,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_e5acfef01a2b {
  const SPEC: BindingSpec = SPEC_e5acfef01a2b;
}

pub struct Binding_2019ba3d4878;
pub const ID_2019ba3d4878: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetPvPTotalExperience",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetPvPTotalExperience~System.UInt32"
);
pub const ABI_2019ba3d4878: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x51, 0x7c, 0x05, 0x94, 0x4a, 0xa9, 0x2e, 0x73, 0x36, 0x07, 0x5f, 0x3f, 0x5c, 0x03, 0x1c, 0xc9, 0xc8, 0x55,
  0x0c, 0x94, 0xbd, 0x1e, 0xd7, 0xe0, 0xab, 0x8c, 0x0d, 0xdd, 0x8e, 0xa1, 0xdf
]);
pub const SPEC_2019ba3d4878: BindingSpec = BindingSpec::new(
  ID_2019ba3d4878,
  BindingKind::Direct,
  ABI_2019ba3d4878,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_2019ba3d4878 {
  const SPEC: BindingSpec = SPEC_2019ba3d4878;
}

pub struct Binding_ff3390a7cf5e;
pub const ID_ff3390a7cf5e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetSeriesClaimedRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetSeriesClaimedRank~System.Byte"
);
pub const ABI_ff3390a7cf5e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0xb0, 0xb4, 0xe1, 0xd9, 0x92, 0xfa, 0x78, 0xab, 0xfb, 0x2e, 0xea, 0x6e, 0xdc, 0x6a, 0x35, 0x1d, 0xda, 0x73,
  0xd8, 0x22, 0xba, 0xf8, 0x60, 0x88, 0x8b, 0x49, 0x37, 0x55, 0x89, 0x8f, 0x11
]);
pub const SPEC_ff3390a7cf5e: BindingSpec = BindingSpec::new(
  ID_ff3390a7cf5e,
  BindingKind::Direct,
  ABI_ff3390a7cf5e,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_ff3390a7cf5e {
  const SPEC: BindingSpec = SPEC_ff3390a7cf5e;
}

pub struct Binding_52347b139c06;
pub const ID_52347b139c06: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetSeriesCurrentRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetSeriesCurrentRank~System.Byte"
);
pub const ABI_52347b139c06: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0x48, 0x71, 0x6c, 0xa3, 0x1f, 0x73, 0xc4, 0x7b, 0xe7, 0x76, 0xce, 0x5a, 0x29, 0xe8, 0xe8, 0xf2, 0x69, 0x0c,
  0xc0, 0x66, 0x1f, 0xbc, 0xbd, 0x3c, 0x9c, 0x1f, 0x8a, 0x44, 0x80, 0x59, 0x19
]);
pub const SPEC_52347b139c06: BindingSpec = BindingSpec::new(
  ID_52347b139c06,
  BindingKind::Direct,
  ABI_52347b139c06,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_52347b139c06 {
  const SPEC: BindingSpec = SPEC_52347b139c06;
}

pub struct Binding_23bd040ba33f;
pub const ID_23bd040ba33f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "GetSeriesExperience",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.GetSeriesExperience~System.UInt16"
);
pub const ABI_23bd040ba33f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xb6, 0x45, 0xc1, 0xde, 0xb3, 0xcc, 0x9c, 0xac, 0x03, 0x9f, 0xca, 0x34, 0x75, 0x8c, 0x90, 0x58, 0x15, 0x48,
  0x71, 0x78, 0x6e, 0x47, 0xbf, 0x59, 0xb3, 0x52, 0x83, 0x4c, 0xf7, 0x0b, 0xa5
]);
pub const SPEC_23bd040ba33f: BindingSpec = BindingSpec::new(
  ID_23bd040ba33f,
  BindingKind::Direct,
  ABI_23bd040ba33f,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_23bd040ba33f {
  const SPEC: BindingSpec = SPEC_23bd040ba33f;
}

pub struct Binding_4d21a187e10b;
pub const ID_4d21a187e10b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "HasPreviousSeriesRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.HasPreviousSeriesRank~System.Boolean"
);
pub const ABI_4d21a187e10b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x39, 0xed, 0xe8, 0x18, 0xad, 0x52, 0x37, 0x10, 0x71, 0x14, 0x76, 0xa9, 0x78, 0xda, 0x67, 0x12, 0x24, 0xf9,
  0xb5, 0xd5, 0x47, 0x9f, 0x15, 0xb5, 0x1e, 0xa6, 0x4d, 0x4f, 0x88, 0x8d, 0x68
]);
pub const SPEC_4d21a187e10b: BindingSpec = BindingSpec::new(
  ID_4d21a187e10b,
  BindingKind::Direct,
  ABI_4d21a187e10b,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_4d21a187e10b {
  const SPEC: BindingSpec = SPEC_4d21a187e10b;
}

pub struct Binding_966809dd0b71;
pub const ID_966809dd0b71: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PvPProfile",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.PvPProfile*"
);
pub const ABI_966809dd0b71: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x96, 0x0d, 0xf0, 0x23, 0x67, 0xd2, 0x99, 0x3d, 0xc9, 0x13, 0xc3, 0x5d, 0x7a, 0x4a, 0x44, 0x20, 0x23, 0xf8,
  0xf1, 0xd4, 0xe6, 0x8f, 0xc3, 0x62, 0x81, 0x0b, 0x22, 0x43, 0xea, 0x08, 0x29
]);
pub const SPEC_966809dd0b71: BindingSpec = BindingSpec::new(
  ID_966809dd0b71,
  BindingKind::Static,
  ABI_966809dd0b71,
  super::layouts_006::Layout_58fde7ece905
);
impl Binding for Binding_966809dd0b71 {
  const SPEC: BindingSpec = SPEC_966809dd0b71;
}

pub struct Binding_39ad1b6a3d2b;
pub const ID_39ad1b6a3d2b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RecipeNote",
  "GetCraftTypeLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote.GetCraftTypeLevel(System.Byte)~System.UInt16"
);
pub const ABI_39ad1b6a3d2b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x4d, 0xa1, 0x28, 0xcb, 0x8d, 0x6c, 0x16, 0x48, 0x61, 0x28, 0x59, 0xef, 0xc6, 0xad, 0x09, 0x67, 0x82, 0xf5,
  0xfd, 0x9f, 0xa6, 0x61, 0x33, 0x2e, 0x1a, 0xd9, 0xed, 0xef, 0xd6, 0xeb, 0x40
]);
pub const SPEC_39ad1b6a3d2b: BindingSpec = BindingSpec::new(
  ID_39ad1b6a3d2b,
  BindingKind::Direct,
  ABI_39ad1b6a3d2b,
  super::layouts_006::Layout_aa46004a15af
);
impl Binding for Binding_39ad1b6a3d2b {
  const SPEC: BindingSpec = SPEC_39ad1b6a3d2b;
}

pub struct Binding_de02521b57e7;
pub const ID_de02521b57e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RecipeNote",
  "GetNoteBookDivisionIdByRecipe",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote.GetNoteBookDivisionIdByRecipe(System.Void*)~System.UInt32"
);
pub const ABI_de02521b57e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x2e, 0x0f, 0x55, 0x9c, 0xb3, 0xc5, 0x94, 0x96, 0xa7, 0x30, 0x7c, 0x2b, 0x22, 0x54, 0xd1, 0x06, 0x14, 0x90,
  0x32, 0x50, 0xca, 0x0b, 0xf8, 0x3f, 0xc6, 0xab, 0x9b, 0x0f, 0x48, 0xb0, 0xf0
]);
pub const SPEC_de02521b57e7: BindingSpec = BindingSpec::new(
  ID_de02521b57e7,
  BindingKind::Direct,
  ABI_de02521b57e7,
  super::layouts_006::Layout_aa46004a15af
);
impl Binding for Binding_de02521b57e7 {
  const SPEC: BindingSpec = SPEC_de02521b57e7;
}

pub struct Binding_74e2f6860f0c;
pub const ID_74e2f6860f0c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RecipeNote",
  "InitializeRecipeList",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote.InitializeRecipeList"
);
pub const ABI_74e2f6860f0c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xc1, 0xb5, 0x86, 0x0b, 0x7a, 0x79, 0xb0, 0xc4, 0xa9, 0x3e, 0xff, 0x5d, 0x8f, 0x3d, 0x03, 0x49, 0x7c, 0x8a,
  0x1d, 0x71, 0xa8, 0x1e, 0x57, 0xb2, 0x4f, 0xfa, 0xe2, 0xd1, 0x13, 0x1b, 0x88
]);
pub const SPEC_74e2f6860f0c: BindingSpec = BindingSpec::new(
  ID_74e2f6860f0c,
  BindingKind::Direct,
  ABI_74e2f6860f0c,
  super::layouts_006::Layout_aa46004a15af
);
impl Binding for Binding_74e2f6860f0c {
  const SPEC: BindingSpec = SPEC_74e2f6860f0c;
}

pub struct Binding_5239051b04c9;
pub const ID_5239051b04c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RecipeNote",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote*"
);
pub const ABI_5239051b04c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0xd0, 0xeb, 0xd9, 0x67, 0x87, 0x96, 0xfe, 0xe2, 0x1a, 0x68, 0xb7, 0xd2, 0x87, 0x1b, 0xde, 0x6a, 0x41, 0x81,
  0xba, 0x14, 0x50, 0xf8, 0x7e, 0x4c, 0xe8, 0x3a, 0x1e, 0x4d, 0xaa, 0x2e, 0x36
]);
pub const SPEC_5239051b04c9: BindingSpec = BindingSpec::new(
  ID_5239051b04c9,
  BindingKind::Static,
  ABI_5239051b04c9,
  super::layouts_006::Layout_aa46004a15af
);
impl Binding for Binding_5239051b04c9 {
  const SPEC: BindingSpec = SPEC_5239051b04c9;
}

pub struct Binding_2e5a6bc09ef9;
pub const ID_2e5a6bc09ef9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RecipeNote",
  "IsRecipeUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RecipeNote.IsRecipeUnlocked(System.UInt16)~System.Boolean"
);
pub const ABI_2e5a6bc09ef9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0xa2, 0x0b, 0xc6, 0xe5, 0x18, 0x1b, 0x21, 0x3d, 0xf4, 0x71, 0x7f, 0x04, 0x12, 0x09, 0x84, 0xca, 0x7a, 0xaa,
  0x93, 0xff, 0xbc, 0xdd, 0xed, 0xce, 0xd2, 0x2f, 0x25, 0x16, 0x94, 0x3d, 0x6f
]);
pub const SPEC_2e5a6bc09ef9: BindingSpec = BindingSpec::new(
  ID_2e5a6bc09ef9,
  BindingKind::Direct,
  ABI_2e5a6bc09ef9,
  super::layouts_006::Layout_aa46004a15af
);
impl Binding for Binding_2e5a6bc09ef9 {
  const SPEC: BindingSpec = SPEC_2e5a6bc09ef9;
}

pub struct Binding_592167c0e369;
pub const ID_592167c0e369: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RelicNote",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RelicNote.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.RelicNote*"
);
pub const ABI_592167c0e369: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x06, 0x7c, 0xa2, 0xef, 0xe3, 0x37, 0x2a, 0x4d, 0x1d, 0xee, 0x9e, 0x14, 0x9b, 0x63, 0x04, 0x72, 0xdd, 0x02,
  0xc8, 0xa0, 0xcf, 0x0c, 0x09, 0x3d, 0x90, 0xc9, 0xfd, 0xa0, 0xb9, 0x2d, 0x8f
]);
pub const SPEC_592167c0e369: BindingSpec = BindingSpec::new(
  ID_592167c0e369,
  BindingKind::Static,
  ABI_592167c0e369,
  super::layouts_006::Layout_8eb0fb5e22f6
);
impl Binding for Binding_592167c0e369 {
  const SPEC: BindingSpec = SPEC_592167c0e369;
}

pub struct Binding_179771cd4b12;
pub const ID_179771cd4b12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "RelicNote",
  "IsMonsterNoteTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.RelicNote.IsMonsterNoteTarget(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)~System.Boolean"
);
pub const ABI_179771cd4b12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x2b, 0xd6, 0x87, 0x06, 0x09, 0x3c, 0xe3, 0x93, 0x8f, 0xe7, 0x48, 0x34, 0xa1, 0xdd, 0xdf, 0x92, 0x6d, 0x25,
  0xf2, 0x20, 0x99, 0x98, 0x72, 0x51, 0xa2, 0x97, 0x1a, 0xe9, 0x91, 0x02, 0xad
]);
pub const SPEC_179771cd4b12: BindingSpec = BindingSpec::new(
  ID_179771cd4b12,
  BindingKind::Direct,
  ABI_179771cd4b12,
  super::layouts_006::Layout_8eb0fb5e22f6
);
impl Binding for Binding_179771cd4b12 {
  const SPEC: BindingSpec = SPEC_179771cd4b12;
}

pub struct Binding_7c65cdd06dc8;
pub const ID_7c65cdd06dc8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Telepo",
  "GetTeleportCost",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.GetTeleportCost(System.Void*,System.Int16,System.Boolean,System.Boolean)~System.UInt32"
);
pub const ABI_7c65cdd06dc8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xb2, 0x80, 0xf0, 0x58, 0xc3, 0xa1, 0x3a, 0xc3, 0xc1, 0x38, 0x39, 0x04, 0x7a, 0xf0, 0xf9, 0xb0, 0xc0, 0x34,
  0xef, 0xbf, 0x72, 0xd6, 0x13, 0x72, 0xd9, 0x7c, 0x8f, 0x93, 0xf1, 0xa0, 0x02
]);
pub const SPEC_7c65cdd06dc8: BindingSpec = BindingSpec::new(
  ID_7c65cdd06dc8,
  BindingKind::Direct,
  ABI_7c65cdd06dc8,
  super::layouts_006::Layout_aab9e5815f08
);
impl Binding for Binding_7c65cdd06dc8 {
  const SPEC: BindingSpec = SPEC_7c65cdd06dc8;
}

pub struct Binding_a9048194ff14;
pub const ID_a9048194ff14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Telepo",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo*"
);
pub const ABI_a9048194ff14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x71, 0x5b, 0x05, 0x08, 0xa0, 0x1e, 0x04, 0x31, 0x85, 0x0a, 0x7a, 0xef, 0xef, 0x5d, 0xed, 0xec, 0x02, 0xf8,
  0xa0, 0xac, 0x0c, 0x22, 0x73, 0xb2, 0x56, 0x4f, 0xbe, 0xe9, 0x43, 0xd7, 0x3e
]);
pub const SPEC_a9048194ff14: BindingSpec = BindingSpec::new(
  ID_a9048194ff14,
  BindingKind::Static,
  ABI_a9048194ff14,
  super::layouts_006::Layout_aab9e5815f08
);
impl Binding for Binding_a9048194ff14 {
  const SPEC: BindingSpec = SPEC_a9048194ff14;
}

pub struct Binding_8974fa76518b;
pub const ID_8974fa76518b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "SelectUseTicketInvoker",
  "TeleportWithTickets",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.SelectUseTicketInvoker.TeleportWithTickets(System.UInt32,System.Byte)~System.Boolean"
);
pub const ABI_8974fa76518b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x86, 0x7a, 0xcc, 0x93, 0xd1, 0x56, 0x8d, 0x93, 0x56, 0x27, 0x22, 0xe3, 0x4b, 0x07, 0x41, 0x9f, 0x4a, 0xa3,
  0xef, 0xc8, 0x89, 0xb7, 0x1f, 0x5d, 0xd0, 0xb4, 0x70, 0x36, 0x99, 0x5b, 0x1d
]);
pub const SPEC_8974fa76518b: BindingSpec = BindingSpec::new(
  ID_8974fa76518b,
  BindingKind::Direct,
  ABI_8974fa76518b,
  super::layouts_006::Layout_f087411a7c8c
);
impl Binding for Binding_8974fa76518b {
  const SPEC: BindingSpec = SPEC_8974fa76518b;
}

pub struct Binding_ee5019da10f2;
pub const ID_ee5019da10f2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Telepo",
  "Teleport",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.Teleport(System.UInt32,System.Byte)~System.Boolean"
);
pub const ABI_ee5019da10f2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0xf6, 0x28, 0x56, 0x3c, 0x5f, 0x3c, 0xe4, 0x42, 0xba, 0x8d, 0x36, 0x20, 0x48, 0xd7, 0x42, 0xe7, 0x54, 0xf0,
  0x27, 0x7f, 0xc3, 0x81, 0xee, 0x54, 0x21, 0xbb, 0x80, 0x46, 0xe4, 0x3f, 0x9b
]);
pub const SPEC_ee5019da10f2: BindingSpec = BindingSpec::new(
  ID_ee5019da10f2,
  BindingKind::Direct,
  ABI_ee5019da10f2,
  super::layouts_006::Layout_aab9e5815f08
);
impl Binding for Binding_ee5019da10f2 {
  const SPEC: BindingSpec = SPEC_ee5019da10f2;
}

pub struct Binding_91e0e3161c4f;
pub const ID_91e0e3161c4f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Telepo",
  "UpdateAetheryteList",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Telepo.UpdateAetheryteList~FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.UI.TeleportInfo}*"
);
pub const ABI_91e0e3161c4f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0x5f, 0x59, 0x8b, 0x38, 0xbc, 0x34, 0x0c, 0x19, 0xfa, 0x5a, 0x7f, 0xdd, 0x0d, 0x14, 0xa2, 0xcf, 0x0c, 0xde,
  0x4e, 0xf1, 0x6c, 0x2b, 0x47, 0x11, 0x7a, 0x5e, 0x8d, 0x4e, 0x06, 0x3b, 0x68
]);
pub const SPEC_91e0e3161c4f: BindingSpec = BindingSpec::new(
  ID_91e0e3161c4f,
  BindingKind::Direct,
  ABI_91e0e3161c4f,
  super::layouts_006::Layout_aab9e5815f08
);
impl Binding for Binding_91e0e3161c4f {
  const SPEC: BindingSpec = SPEC_91e0e3161c4f;
}

pub struct Binding_fae1954e2cda;
pub const ID_fae1954e2cda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "TerritoryInfo",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.TerritoryInfo.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.TerritoryInfo*"
);
pub const ABI_fae1954e2cda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0xc1, 0x65, 0x73, 0xa9, 0xa6, 0x4f, 0x95, 0x72, 0x08, 0x62, 0x57, 0x77, 0xfd, 0x14, 0x8f, 0xa3, 0xa3, 0x53,
  0xfb, 0xab, 0x85, 0x86, 0xf6, 0xdb, 0x02, 0xf2, 0x02, 0x1e, 0x3c, 0x36, 0x46
]);
pub const SPEC_fae1954e2cda: BindingSpec = BindingSpec::new(
  ID_fae1954e2cda,
  BindingKind::Static,
  ABI_fae1954e2cda,
  super::layouts_006::Layout_fe1ae03e6689
);
impl Binding for Binding_fae1954e2cda {
  const SPEC: BindingSpec = SPEC_fae1954e2cda;
}

pub struct Binding_924a135055d5;
pub const ID_924a135055d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "TerritoryInfo",
  "LoadAreaVFXToLocalPlayer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.TerritoryInfo.LoadAreaVFXToLocalPlayer(System.UInt32)"
);
pub const ABI_924a135055d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0xec, 0x3e, 0x2d, 0xe7, 0xed, 0xa8, 0x37, 0x36, 0xd9, 0x2f, 0x5e, 0x71, 0xdf, 0xc9, 0x06, 0x6c, 0x64, 0x5f,
  0xba, 0x15, 0x57, 0xdf, 0x1d, 0xac, 0x43, 0x26, 0xf8, 0x6f, 0x20, 0x4d, 0xf0
]);
pub const SPEC_924a135055d5: BindingSpec = BindingSpec::new(
  ID_924a135055d5,
  BindingKind::Direct,
  ABI_924a135055d5,
  super::layouts_006::Layout_fe1ae03e6689
);
impl Binding for Binding_924a135055d5 {
  const SPEC: BindingSpec = SPEC_924a135055d5;
}

pub struct Binding_d50f41f610ab;
pub const ID_d50f41f610ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WarpInfo",
  "CompleteWarp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WarpInfo.CompleteWarp(System.Int32,System.Int32)"
);
pub const ABI_d50f41f610ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x08, 0x98, 0x04, 0xa7, 0x87, 0x9f, 0x9d, 0x1e, 0xe2, 0x26, 0xd0, 0x72, 0xcf, 0x55, 0x74, 0xef, 0x55, 0xae,
  0xd0, 0x8a, 0x1b, 0x85, 0x1d, 0x0b, 0xaf, 0xfd, 0x8b, 0xca, 0x27, 0xe6, 0xd6
]);
pub const SPEC_d50f41f610ab: BindingSpec = BindingSpec::new(
  ID_d50f41f610ab,
  BindingKind::Direct,
  ABI_d50f41f610ab,
  super::layouts_006::Layout_4e879bd75500
);
impl Binding for Binding_d50f41f610ab {
  const SPEC: BindingSpec = SPEC_d50f41f610ab;
}

pub struct Binding_76c7ac8b7bc4;
pub const ID_76c7ac8b7bc4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WarpInfo",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WarpInfo.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.WarpInfo*"
);
pub const ABI_76c7ac8b7bc4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x62, 0xc8, 0xcf, 0xac, 0x09, 0xb0, 0x16, 0x39, 0xbf, 0x25, 0x73, 0x52, 0x2a, 0x0c, 0x81, 0xc7, 0xf7, 0xf6, 0x28,
  0xba, 0x0d, 0xd0, 0x3f, 0x90, 0xaa, 0x60, 0x72, 0xab, 0xd5, 0x5c, 0x1a, 0x9b
]);
pub const SPEC_76c7ac8b7bc4: BindingSpec = BindingSpec::new(
  ID_76c7ac8b7bc4,
  BindingKind::Static,
  ABI_76c7ac8b7bc4,
  super::layouts_006::Layout_4e879bd75500
);
impl Binding for Binding_76c7ac8b7bc4 {
  const SPEC: BindingSpec = SPEC_76c7ac8b7bc4;
}

pub struct Binding_2116f4ef9616;
pub const ID_2116f4ef9616: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "CanAutoSheathe",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.CanAutoSheathe~System.Boolean"
);
pub const ABI_2116f4ef9616: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x30, 0x53, 0x4c, 0xc4, 0xcc, 0xb9, 0xf6, 0x4c, 0x39, 0x29, 0x04, 0xda, 0x50, 0xd9, 0xdc, 0xf9, 0xe2, 0xcd,
  0xb6, 0x4d, 0x69, 0x0a, 0xc0, 0x8f, 0x2f, 0xac, 0x74, 0xbb, 0x86, 0xbb, 0xf6
]);
pub const SPEC_2116f4ef9616: BindingSpec = BindingSpec::new(
  ID_2116f4ef9616,
  BindingKind::Direct,
  ABI_2116f4ef9616,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_2116f4ef9616 {
  const SPEC: BindingSpec = SPEC_2116f4ef9616;
}

pub struct Binding_96b9c8f77d19;
pub const ID_96b9c8f77d19: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "ExtendAutoSheatheTimer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.ExtendAutoSheatheTimer"
);
pub const ABI_96b9c8f77d19: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0xda, 0x24, 0x00, 0xbe, 0x97, 0xca, 0x85, 0x4c, 0xd8, 0x2e, 0x37, 0x83, 0x63, 0x95, 0x15, 0x74, 0xae, 0xb5,
  0x5d, 0x72, 0xe8, 0x06, 0x9b, 0x75, 0xd2, 0x2e, 0x36, 0xa4, 0x15, 0x0a, 0xd7
]);
pub const SPEC_96b9c8f77d19: BindingSpec = BindingSpec::new(
  ID_96b9c8f77d19,
  BindingKind::Direct,
  ABI_96b9c8f77d19,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_96b9c8f77d19 {
  const SPEC: BindingSpec = SPEC_96b9c8f77d19;
}

pub struct Binding_1721e207ab80;
pub const ID_1721e207ab80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "OnActorControlWeaponDrawn",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.OnActorControlWeaponDrawn(System.Boolean,System.Boolean)"
);
pub const ABI_1721e207ab80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0xd7, 0xea, 0x8c, 0xb5, 0x17, 0x42, 0x36, 0x1f, 0xc1, 0x96, 0xc9, 0x7f, 0x01, 0x1f, 0xdb, 0xc8, 0x48, 0xa4,
  0x52, 0x7c, 0x66, 0xa3, 0x44, 0x2f, 0x34, 0xc0, 0xd0, 0x83, 0x32, 0x51, 0x50
]);
pub const SPEC_1721e207ab80: BindingSpec = BindingSpec::new(
  ID_1721e207ab80,
  BindingKind::Direct,
  ABI_1721e207ab80,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_1721e207ab80 {
  const SPEC: BindingSpec = SPEC_1721e207ab80;
}

pub struct Binding_2e4e3b75859c;
pub const ID_2e4e3b75859c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "SetUnsheathed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.SetUnsheathed(System.Boolean,System.Boolean,System.Boolean)~System.Boolean"
);
pub const ABI_2e4e3b75859c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0xf7, 0x75, 0x52, 0x45, 0x10, 0x3f, 0x4c, 0x31, 0x47, 0x49, 0xc5, 0xdb, 0x7b, 0x9e, 0x91, 0x06, 0x0a, 0xf5,
  0x0b, 0x35, 0x29, 0x7c, 0x69, 0xd0, 0x18, 0x6e, 0xff, 0xe1, 0x76, 0x19, 0x47
]);
pub const SPEC_2e4e3b75859c: BindingSpec = BindingSpec::new(
  ID_2e4e3b75859c,
  BindingKind::Direct,
  ABI_2e4e3b75859c,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_2e4e3b75859c {
  const SPEC: BindingSpec = SPEC_2e4e3b75859c;
}

pub struct Binding_1c05ea798a81;
pub const ID_1c05ea798a81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "SetUnsheathed2",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.SetUnsheathed2(System.Boolean)~System.Boolean"
);
pub const ABI_1c05ea798a81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0x97, 0x15, 0xa3, 0xba, 0xae, 0x80, 0x5b, 0x39, 0x4a, 0x6b, 0x65, 0xbd, 0xe7, 0x43, 0xdd, 0x87, 0x1e, 0xc4,
  0x2f, 0xe6, 0x49, 0x97, 0xdb, 0x70, 0x1a, 0xb8, 0x52, 0xb5, 0x1d, 0x3e, 0x44
]);
pub const SPEC_1c05ea798a81: BindingSpec = BindingSpec::new(
  ID_1c05ea798a81,
  BindingKind::Direct,
  ABI_1c05ea798a81,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_1c05ea798a81 {
  const SPEC: BindingSpec = SPEC_1c05ea798a81;
}

pub struct Binding_2bebbc046a7b;
pub const ID_2bebbc046a7b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "WeaponState",
  "Tick",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.WeaponState.Tick"
);
pub const ABI_2bebbc046a7b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0xea, 0xee, 0x0d, 0xb2, 0x01, 0x74, 0x6e, 0xfa, 0xa5, 0x8c, 0x58, 0x75, 0x45, 0xd6, 0x2c, 0x60, 0x59, 0x28,
  0x1a, 0x34, 0x69, 0x6e, 0x78, 0xec, 0x8d, 0x9f, 0xa0, 0x0a, 0x22, 0xaa, 0x11
]);
pub const SPEC_2bebbc046a7b: BindingSpec = BindingSpec::new(
  ID_2bebbc046a7b,
  BindingKind::Direct,
  ABI_2bebbc046a7b,
  super::layouts_006::Layout_b63867d364fc
);
impl Binding for Binding_2bebbc046a7b {
  const SPEC: BindingSpec = SPEC_2bebbc046a7b;
}

pub struct Binding_1275691998b8;
pub const ID_1275691998b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSContentInventoryContainer",
  "ClearItems",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSContentInventoryContainer.ClearItems"
);
pub const ABI_1275691998b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0xbf, 0x78, 0xfb, 0xc1, 0xf8, 0x39, 0x45, 0x43, 0x33, 0xee, 0xba, 0x2c, 0xd5, 0x5b, 0x0d, 0x2c, 0x71, 0x1d,
  0x89, 0x90, 0xe9, 0x72, 0x01, 0x00, 0x4b, 0x35, 0xea, 0xa8, 0xf3, 0xc1, 0x25
]);
pub const SPEC_1275691998b8: BindingSpec = BindingSpec::new(
  ID_1275691998b8,
  BindingKind::Virtual,
  ABI_1275691998b8,
  super::layouts_006::Layout_aa03057dd7c2
);
impl Binding for Binding_1275691998b8 {
  const SPEC: BindingSpec = SPEC_1275691998b8;
}

pub struct Binding_634756dbae05;
pub const ID_634756dbae05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSManager*"
);
pub const ABI_634756dbae05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xe6, 0xe7, 0xf7, 0x56, 0xa8, 0xde, 0x17, 0xf9, 0x2a, 0xd5, 0xfb, 0x49, 0xa2, 0x6b, 0x6d, 0x60, 0x20, 0xaa,
  0xe4, 0x18, 0xc3, 0x7b, 0x30, 0x95, 0x2d, 0xf5, 0xad, 0xd9, 0x3d, 0xbb, 0xea
]);
pub const SPEC_634756dbae05: BindingSpec = BindingSpec::new(
  ID_634756dbae05,
  BindingKind::Static,
  ABI_634756dbae05,
  super::layouts_006::Layout_2304dba1b065
);
impl Binding for Binding_634756dbae05 {
  const SPEC: BindingSpec = SPEC_634756dbae05;
}

pub struct Binding_2e030fd637ea;
pub const ID_2e030fd637ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSManager",
  "IsFunctionUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSManager.IsFunctionUnlocked(System.Byte)~System.Boolean"
);
pub const ABI_2e030fd637ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x78, 0x54, 0x3c, 0x8e, 0x2f, 0x4c, 0xe2, 0x12, 0x40, 0x35, 0x66, 0x55, 0xc7, 0xbc, 0xbb, 0x28, 0xf6, 0x6f,
  0xab, 0x38, 0x76, 0xd3, 0x99, 0xe3, 0xef, 0x5a, 0xd8, 0xac, 0xce, 0xe6, 0xd9
]);
pub const SPEC_2e030fd637ea: BindingSpec = BindingSpec::new(
  ID_2e030fd637ea,
  BindingKind::Direct,
  ABI_2e030fd637ea,
  super::layouts_006::Layout_2304dba1b065
);
impl Binding for Binding_2e030fd637ea {
  const SPEC: BindingSpec = SPEC_2e030fd637ea;
}

pub struct Binding_30bdaa480aed;
pub const ID_30bdaa480aed: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSManager",
  "Load",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSManager.Load(System.UInt16)"
);
pub const ABI_30bdaa480aed: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x7b, 0x94, 0x34, 0x47, 0x67, 0x00, 0xec, 0x1f, 0x80, 0x3a, 0x46, 0xd5, 0x2a, 0x66, 0xd6, 0x0a, 0x92, 0x11,
  0x88, 0xef, 0x3d, 0xc0, 0x3d, 0x57, 0xcc, 0xe2, 0xb3, 0xcf, 0x09, 0x12, 0xd1
]);
pub const SPEC_30bdaa480aed: BindingSpec = BindingSpec::new(
  ID_30bdaa480aed,
  BindingKind::Direct,
  ABI_30bdaa480aed,
  super::layouts_006::Layout_2304dba1b065
);
impl Binding for Binding_30bdaa480aed {
  const SPEC: BindingSpec = SPEC_30bdaa480aed;
}

pub struct Binding_c7211ff9f159;
pub const ID_c7211ff9f159: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSMechaEventStageHandlerBase",
  "GetStageIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMechaEventStageHandlerBase.GetStageIndex~System.Int32"
);
pub const ABI_c7211ff9f159: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x1f, 0x91, 0xd3, 0x86, 0xe2, 0xc8, 0x3b, 0x4a, 0x3c, 0xdb, 0x28, 0x13, 0xe0, 0x8b, 0x3e, 0x9b, 0x2c, 0x2e,
  0xcd, 0xc5, 0x8c, 0xb8, 0x43, 0xe6, 0x99, 0x67, 0xfd, 0x42, 0xbd, 0xb8, 0x7c
]);
pub const SPEC_c7211ff9f159: BindingSpec = BindingSpec::new(
  ID_c7211ff9f159,
  BindingKind::Virtual,
  ABI_c7211ff9f159,
  super::layouts_006::Layout_8f2bd71cc348
);
impl Binding for Binding_c7211ff9f159 {
  const SPEC: BindingSpec = SPEC_c7211ff9f159;
}

pub struct Binding_349db367389a;
pub const ID_349db367389a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSMissionModule",
  "AbandonMission",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMissionModule.AbandonMission"
);
pub const ABI_349db367389a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0xca, 0x49, 0x47, 0xfd, 0x15, 0xeb, 0xa8, 0xfa, 0x09, 0x64, 0x88, 0xa4, 0x19, 0x91, 0xa4, 0x56, 0xa4, 0x88,
  0xc5, 0xe4, 0xc1, 0x30, 0xda, 0x0d, 0xfd, 0x71, 0x51, 0x98, 0xbf, 0x83, 0x20
]);
pub const SPEC_349db367389a: BindingSpec = BindingSpec::new(
  ID_349db367389a,
  BindingKind::Direct,
  ABI_349db367389a,
  super::layouts_006::Layout_1e1d53855d18
);
impl Binding for Binding_349db367389a {
  const SPEC: BindingSpec = SPEC_349db367389a;
}

pub struct Binding_01a7b37197aa;
pub const ID_01a7b37197aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSMissionModule",
  "InitiateMission",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMissionModule.InitiateMission(System.UInt16)"
);
pub const ABI_01a7b37197aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0x7c, 0x80, 0x1f, 0xb2, 0xf8, 0xbb, 0x55, 0x20, 0xf8, 0xe6, 0x50, 0xb5, 0x2f, 0x19, 0x8c, 0x21, 0xc9, 0xae,
  0xb7, 0x96, 0x95, 0xd9, 0xea, 0xff, 0x54, 0xf9, 0x5d, 0xb9, 0x65, 0x6b, 0x06
]);
pub const SPEC_01a7b37197aa: BindingSpec = BindingSpec::new(
  ID_01a7b37197aa,
  BindingKind::Direct,
  ABI_01a7b37197aa,
  super::layouts_006::Layout_1e1d53855d18
);
impl Binding for Binding_01a7b37197aa {
  const SPEC: BindingSpec = SPEC_01a7b37197aa;
}

pub struct Binding_58aadf1e82b8;
pub const ID_58aadf1e82b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSMissionModule",
  "ReportMission",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSMissionModule.ReportMission"
);
pub const ABI_58aadf1e82b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x1a, 0x10, 0x08, 0xe0, 0xd3, 0xd8, 0x98, 0x49, 0xff, 0xb0, 0xd9, 0x50, 0x7b, 0x52, 0xf6, 0x26, 0x39, 0xb4,
  0x0e, 0xd5, 0xfd, 0xd5, 0x36, 0x7a, 0x47, 0x73, 0x37, 0x59, 0x87, 0x9f, 0x41
]);
pub const SPEC_58aadf1e82b8: BindingSpec = BindingSpec::new(
  ID_58aadf1e82b8,
  BindingKind::Direct,
  ABI_58aadf1e82b8,
  super::layouts_006::Layout_1e1d53855d18
);
impl Binding for Binding_58aadf1e82b8 {
  const SPEC: BindingSpec = SPEC_58aadf1e82b8;
}
