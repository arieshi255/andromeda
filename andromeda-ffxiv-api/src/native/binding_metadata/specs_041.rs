#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_af4e1b1f2ec4;
pub const ID_af4e1b1f2ec4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetMycNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetMycNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.MycNoteModule*"
);
pub const ABI_af4e1b1f2ec4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x78, 0xb0, 0xaa, 0xb7, 0x67, 0x99, 0x58, 0xd5, 0xed, 0x4b, 0xc8, 0x38, 0x4d, 0x94, 0xea, 0x19, 0xb3, 0x5f,
  0x86, 0x75, 0xa3, 0xdc, 0x3a, 0x83, 0x52, 0x7f, 0xd7, 0x10, 0x67, 0xae, 0x43
]);
pub const SPEC_af4e1b1f2ec4: BindingSpec = BindingSpec::new(
  ID_af4e1b1f2ec4,
  BindingKind::Virtual,
  ABI_af4e1b1f2ec4,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_af4e1b1f2ec4 {
  const SPEC: BindingSpec = SPEC_af4e1b1f2ec4;
}

pub struct Binding_27f1d7c2ee36;
pub const ID_27f1d7c2ee36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetOrnamentListModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetOrnamentListModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.OrnamentListModule*"
);
pub const ABI_27f1d7c2ee36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0xae, 0x2c, 0xfe, 0xef, 0x16, 0x72, 0x6a, 0xa8, 0x88, 0x7c, 0xfa, 0x6d, 0x10, 0x98, 0xf7, 0x29, 0xaa, 0xeb,
  0xd5, 0xf7, 0x67, 0xd7, 0x3a, 0xc0, 0x2d, 0x97, 0xe8, 0x0f, 0xb3, 0x50, 0x39
]);
pub const SPEC_27f1d7c2ee36: BindingSpec = BindingSpec::new(
  ID_27f1d7c2ee36,
  BindingKind::Virtual,
  ABI_27f1d7c2ee36,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_27f1d7c2ee36 {
  const SPEC: BindingSpec = SPEC_27f1d7c2ee36;
}

pub struct Binding_51f88d5538e1;
pub const ID_51f88d5538e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetPartyRoleListModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetPartyRoleListModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.PartyRoleListModule*"
);
pub const ABI_51f88d5538e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x73, 0x23, 0x92, 0x2c, 0x51, 0xd8, 0x9f, 0xc8, 0x95, 0x89, 0xfe, 0x8e, 0x20, 0x6e, 0x42, 0x1c, 0x5a, 0xf6,
  0x22, 0xc2, 0x7e, 0xad, 0x42, 0x1f, 0xb9, 0xd7, 0x80, 0x7d, 0xbb, 0xff, 0xbc
]);
pub const SPEC_51f88d5538e1: BindingSpec = BindingSpec::new(
  ID_51f88d5538e1,
  BindingKind::Virtual,
  ABI_51f88d5538e1,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_51f88d5538e1 {
  const SPEC: BindingSpec = SPEC_51f88d5538e1;
}

pub struct Binding_0e3b2a894dc6;
pub const ID_0e3b2a894dc6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetPerformanceModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetPerformanceModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.PerformanceModule*"
);
pub const ABI_0e3b2a894dc6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xb5, 0xfc, 0xa0, 0xf9, 0x66, 0x08, 0xc6, 0xd2, 0x36, 0xe8, 0x1a, 0xb9, 0xa7, 0x51, 0x0b, 0x95, 0xd1, 0x9a,
  0x40, 0x1b, 0xb8, 0xf2, 0xc3, 0x53, 0xa4, 0x5a, 0x84, 0x2d, 0xc0, 0x8d, 0xa9
]);
pub const SPEC_0e3b2a894dc6: BindingSpec = BindingSpec::new(
  ID_0e3b2a894dc6,
  BindingKind::Virtual,
  ABI_0e3b2a894dc6,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_0e3b2a894dc6 {
  const SPEC: BindingSpec = SPEC_0e3b2a894dc6;
}

pub struct Binding_1d60e0ff21d6;
pub const ID_1d60e0ff21d6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetPronounModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetPronounModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.PronounModule*"
);
pub const ABI_1d60e0ff21d6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x96, 0x0e, 0x96, 0x7a, 0x0c, 0x7d, 0x82, 0xb3, 0x5a, 0xb1, 0xd4, 0xf2, 0xcc, 0xc7, 0xbc, 0xeb, 0x61, 0x23,
  0xd3, 0x0d, 0x08, 0xf2, 0x6c, 0x8f, 0xfc, 0x5d, 0x86, 0xad, 0xb1, 0xa1, 0x8e
]);
pub const SPEC_1d60e0ff21d6: BindingSpec = BindingSpec::new(
  ID_1d60e0ff21d6,
  BindingKind::Virtual,
  ABI_1d60e0ff21d6,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1d60e0ff21d6 {
  const SPEC: BindingSpec = SPEC_1d60e0ff21d6;
}

pub struct Binding_c100b0a7835e;
pub const ID_c100b0a7835e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetPvpSetModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetPvpSetModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.PvpSetModule*"
);
pub const ABI_c100b0a7835e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xc2, 0xa5, 0xd3, 0x14, 0x88, 0x36, 0x1e, 0xab, 0xcd, 0x19, 0x67, 0x95, 0x85, 0x6f, 0x24, 0xfd, 0xb2, 0x1b,
  0x46, 0xe6, 0x51, 0xae, 0x6a, 0xeb, 0xff, 0x5f, 0x79, 0x59, 0x7e, 0xbc, 0x94
]);
pub const SPEC_c100b0a7835e: BindingSpec = BindingSpec::new(
  ID_c100b0a7835e,
  BindingKind::Virtual,
  ABI_c100b0a7835e,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_c100b0a7835e {
  const SPEC: BindingSpec = SPEC_c100b0a7835e;
}

pub struct Binding_248adf32b7ef;
pub const ID_248adf32b7ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetQuickPanelModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetQuickPanelModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.QuickPanelModule*"
);
pub const ABI_248adf32b7ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x07, 0x0b, 0xc3, 0x48, 0xd2, 0xf8, 0xb5, 0x43, 0x0d, 0x45, 0xa2, 0xb7, 0xb0, 0x29, 0x45, 0x11, 0x6f, 0x80,
  0x5e, 0x93, 0x95, 0x82, 0xed, 0x61, 0xa3, 0xbf, 0xdb, 0x8e, 0xd8, 0x8f, 0xeb
]);
pub const SPEC_248adf32b7ef: BindingSpec = BindingSpec::new(
  ID_248adf32b7ef,
  BindingKind::Virtual,
  ABI_248adf32b7ef,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_248adf32b7ef {
  const SPEC: BindingSpec = SPEC_248adf32b7ef;
}

pub struct Binding_837eb52db96c;
pub const ID_837eb52db96c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureAtkModule2",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureAtkModule2~FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule*"
);
pub const ABI_837eb52db96c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x07, 0x54, 0x6d, 0xf9, 0xa5, 0x3a, 0x72, 0xf5, 0x74, 0xfa, 0x72, 0xe6, 0xa9, 0xdc, 0x8a, 0xf8, 0xda, 0x0f,
  0xbd, 0x5f, 0xe8, 0xf5, 0x8b, 0xc8, 0xc9, 0xe1, 0xc8, 0x70, 0xf3, 0xe5, 0x96
]);
pub const SPEC_837eb52db96c: BindingSpec = BindingSpec::new(
  ID_837eb52db96c,
  BindingKind::Virtual,
  ABI_837eb52db96c,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_837eb52db96c {
  const SPEC: BindingSpec = SPEC_837eb52db96c;
}

pub struct Binding_319d284805d3;
pub const ID_319d284805d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureAtkModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureAtkModule~FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule*"
);
pub const ABI_319d284805d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x63, 0xcb, 0x13, 0xd5, 0x44, 0x8a, 0x64, 0x88, 0xcf, 0x28, 0xc0, 0xf4, 0xea, 0xc9, 0xa9, 0x5b, 0x85, 0xbb,
  0xa1, 0xe8, 0xd6, 0x58, 0x57, 0xa1, 0x7c, 0xa7, 0x62, 0x9a, 0xa1, 0x4e, 0xcd
]);
pub const SPEC_319d284805d3: BindingSpec = BindingSpec::new(
  ID_319d284805d3,
  BindingKind::Virtual,
  ABI_319d284805d3,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_319d284805d3 {
  const SPEC: BindingSpec = SPEC_319d284805d3;
}

pub struct Binding_b697ca33899f;
pub const ID_b697ca33899f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureGearsetModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureGearsetModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule*"
);
pub const ABI_b697ca33899f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xdd, 0x89, 0x02, 0x32, 0x1b, 0x99, 0x30, 0xbe, 0x80, 0x3c, 0x30, 0x18, 0x64, 0xb4, 0x56, 0xcb, 0xc2, 0x14,
  0x4a, 0x66, 0x91, 0xef, 0x20, 0x24, 0x35, 0xed, 0x2e, 0x51, 0x0c, 0xda, 0xc7
]);
pub const SPEC_b697ca33899f: BindingSpec = BindingSpec::new(
  ID_b697ca33899f,
  BindingKind::Virtual,
  ABI_b697ca33899f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_b697ca33899f {
  const SPEC: BindingSpec = SPEC_b697ca33899f;
}

pub struct Binding_544aa128625f;
pub const ID_544aa128625f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureHotbarModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureHotbarModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule*"
);
pub const ABI_544aa128625f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0x96, 0x99, 0xac, 0x7e, 0xdb, 0x1a, 0x08, 0xba, 0xf5, 0x4c, 0x50, 0xf6, 0x0e, 0x40, 0x9c, 0x57, 0xe9, 0x46,
  0x5a, 0x52, 0xd0, 0xe4, 0xce, 0x1c, 0xd1, 0x35, 0x9f, 0x08, 0x2f, 0x8d, 0xde
]);
pub const SPEC_544aa128625f: BindingSpec = BindingSpec::new(
  ID_544aa128625f,
  BindingKind::Virtual,
  ABI_544aa128625f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_544aa128625f {
  const SPEC: BindingSpec = SPEC_544aa128625f;
}

pub struct Binding_6c632c509363;
pub const ID_6c632c509363: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureLogModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureLogModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule*"
);
pub const ABI_6c632c509363: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x28, 0x07, 0x68, 0x30, 0xec, 0x65, 0xc6, 0x64, 0xf4, 0x2c, 0xb8, 0x02, 0x04, 0xd1, 0x97, 0xb9, 0xd5, 0x54,
  0x18, 0x86, 0xa8, 0xf3, 0x56, 0xf8, 0xff, 0x16, 0x21, 0x8e, 0x71, 0x5f, 0xbe
]);
pub const SPEC_6c632c509363: BindingSpec = BindingSpec::new(
  ID_6c632c509363,
  BindingKind::Virtual,
  ABI_6c632c509363,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6c632c509363 {
  const SPEC: BindingSpec = SPEC_6c632c509363;
}

pub struct Binding_439945b46db9;
pub const ID_439945b46db9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureMacroModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureMacroModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule*"
);
pub const ABI_439945b46db9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0xf7, 0x1a, 0x1b, 0xdc, 0x90, 0x23, 0x8f, 0x6e, 0x6b, 0x90, 0x38, 0x36, 0x75, 0xa8, 0xf0, 0xb2, 0x1a, 0x8b,
  0x71, 0xfa, 0x40, 0x26, 0x4d, 0x69, 0xca, 0xdc, 0x65, 0x5e, 0xbd, 0xd4, 0xf5
]);
pub const SPEC_439945b46db9: BindingSpec = BindingSpec::new(
  ID_439945b46db9,
  BindingKind::Virtual,
  ABI_439945b46db9,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_439945b46db9 {
  const SPEC: BindingSpec = SPEC_439945b46db9;
}

pub struct Binding_7795409685df;
pub const ID_7795409685df: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureShellModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureShellModule~FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule*"
);
pub const ABI_7795409685df: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x2e, 0x79, 0x7c, 0x0b, 0x3e, 0x32, 0xfd, 0xc6, 0xfa, 0x24, 0x74, 0xd2, 0x79, 0x01, 0xbd, 0x85, 0x31, 0x1a,
  0xe7, 0x7f, 0xf4, 0xc8, 0x80, 0xd7, 0x92, 0xeb, 0x46, 0x97, 0x03, 0x73, 0x6a
]);
pub const SPEC_7795409685df: BindingSpec = BindingSpec::new(
  ID_7795409685df,
  BindingKind::Virtual,
  ABI_7795409685df,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7795409685df {
  const SPEC: BindingSpec = SPEC_7795409685df;
}

pub struct Binding_6b986b1c3a53;
pub const ID_6b986b1c3a53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRaptureTextModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRaptureTextModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule*"
);
pub const ABI_6b986b1c3a53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x6b, 0x66, 0xf8, 0x33, 0x97, 0xeb, 0x5b, 0x65, 0x0e, 0x80, 0x15, 0x2b, 0x85, 0x20, 0xf6, 0xc0, 0x30, 0x15,
  0x5f, 0x80, 0xa9, 0x1c, 0xc2, 0x08, 0x32, 0xf4, 0xc8, 0x27, 0x5d, 0xe3, 0xcf
]);
pub const SPEC_6b986b1c3a53: BindingSpec = BindingSpec::new(
  ID_6b986b1c3a53,
  BindingKind::Virtual,
  ABI_6b986b1c3a53,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_6b986b1c3a53 {
  const SPEC: BindingSpec = SPEC_6b986b1c3a53;
}

pub struct Binding_5eebd1bb83c2;
pub const ID_5eebd1bb83c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetReadyCheckModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetReadyCheckModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.ReadyCheckModule*"
);
pub const ABI_5eebd1bb83c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0xf6, 0xf3, 0xa2, 0x7f, 0xbd, 0xd4, 0x83, 0x51, 0x71, 0x65, 0x62, 0xfe, 0x6b, 0x69, 0xf2, 0x8e, 0xdc, 0x88,
  0x85, 0x91, 0x6c, 0x5f, 0xf9, 0xb4, 0x42, 0xd0, 0x7c, 0x2f, 0x42, 0x53, 0xd7
]);
pub const SPEC_5eebd1bb83c2: BindingSpec = BindingSpec::new(
  ID_5eebd1bb83c2,
  BindingKind::Virtual,
  ABI_5eebd1bb83c2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_5eebd1bb83c2 {
  const SPEC: BindingSpec = SPEC_5eebd1bb83c2;
}

pub struct Binding_fd238b88f3ca;
pub const ID_fd238b88f3ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRecipeFavoriteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRecipeFavoriteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RecipeFavoriteModule*"
);
pub const ABI_fd238b88f3ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x8d, 0x93, 0xbd, 0x28, 0xf6, 0x43, 0x9e, 0x54, 0xea, 0xb7, 0x6a, 0x8d, 0xf4, 0x3f, 0xf9, 0xf1, 0xf7, 0x06,
  0xa5, 0x56, 0xbf, 0xf0, 0x20, 0x1a, 0xf0, 0x6c, 0xe0, 0x58, 0x11, 0x9c, 0x5d
]);
pub const SPEC_fd238b88f3ca: BindingSpec = BindingSpec::new(
  ID_fd238b88f3ca,
  BindingKind::Virtual,
  ABI_fd238b88f3ca,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_fd238b88f3ca {
  const SPEC: BindingSpec = SPEC_fd238b88f3ca;
}

pub struct Binding_ede98104c30e;
pub const ID_ede98104c30e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRecommendEquipModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRecommendEquipModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RecommendEquipModule*"
);
pub const ABI_ede98104c30e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x4d, 0xee, 0x1f, 0xb1, 0x9e, 0xb5, 0x72, 0x7b, 0xb1, 0x2d, 0x4e, 0x08, 0x63, 0x0d, 0x0b, 0xf9, 0x07, 0x4d,
  0xe0, 0x04, 0x33, 0x0e, 0x8d, 0xe0, 0x48, 0x50, 0xe0, 0xfe, 0x7d, 0xed, 0xd2
]);
pub const SPEC_ede98104c30e: BindingSpec = BindingSpec::new(
  ID_ede98104c30e,
  BindingKind::Virtual,
  ABI_ede98104c30e,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ede98104c30e {
  const SPEC: BindingSpec = SPEC_ede98104c30e;
}

pub struct Binding_234b2152256c;
pub const ID_234b2152256c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRetainerCommentModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRetainerCommentModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RetainerCommentModule*"
);
pub const ABI_234b2152256c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x9c, 0x0c, 0x33, 0xf4, 0x2e, 0x13, 0x65, 0x21, 0x3e, 0x7f, 0x5f, 0xea, 0x05, 0xfe, 0x97, 0x97, 0xe6, 0xfa,
  0x6f, 0x82, 0x65, 0x5a, 0xab, 0x48, 0x80, 0x54, 0x87, 0xba, 0xd5, 0x26, 0xbd
]);
pub const SPEC_234b2152256c: BindingSpec = BindingSpec::new(
  ID_234b2152256c,
  BindingKind::Virtual,
  ABI_234b2152256c,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_234b2152256c {
  const SPEC: BindingSpec = SPEC_234b2152256c;
}

pub struct Binding_a03017db6323;
pub const ID_a03017db6323: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetRetainerTaskDataModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetRetainerTaskDataModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.RetainerTaskDataModule*"
);
pub const ABI_a03017db6323: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0xa8, 0x02, 0xb3, 0x10, 0xec, 0x4c, 0xf9, 0x17, 0x89, 0xe2, 0xff, 0xce, 0x7f, 0x4d, 0x95, 0x26, 0x83, 0xa0,
  0x15, 0xfc, 0x4b, 0xcf, 0x44, 0x54, 0x93, 0xee, 0x81, 0xd1, 0x61, 0x77, 0xe5
]);
pub const SPEC_a03017db6323: BindingSpec = BindingSpec::new(
  ID_a03017db6323,
  BindingKind::Virtual,
  ABI_a03017db6323,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_a03017db6323 {
  const SPEC: BindingSpec = SPEC_a03017db6323;
}

pub struct Binding_7571f5b33027;
pub const ID_7571f5b33027: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetTeleportHistoryModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetTeleportHistoryModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.TeleportHistoryModule*"
);
pub const ABI_7571f5b33027: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x8b, 0xed, 0x2a, 0x98, 0x6c, 0xab, 0xb1, 0x17, 0x77, 0x36, 0x36, 0xf8, 0xec, 0xa1, 0x45, 0x1d, 0xcd, 0xb9,
  0x87, 0xe5, 0xa6, 0x51, 0x28, 0xa0, 0xa7, 0x91, 0x5a, 0xbd, 0x8c, 0xc9, 0xe4
]);
pub const SPEC_7571f5b33027: BindingSpec = BindingSpec::new(
  ID_7571f5b33027,
  BindingKind::Virtual,
  ABI_7571f5b33027,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7571f5b33027 {
  const SPEC: BindingSpec = SPEC_7571f5b33027;
}

pub struct Binding_ccdf32481feb;
pub const ID_ccdf32481feb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetTermFilterModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetTermFilterModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.TermFilterModule*"
);
pub const ABI_ccdf32481feb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0xe5, 0x19, 0xa9, 0x6d, 0x49, 0xa1, 0x72, 0xcb, 0xa9, 0x3f, 0x38, 0xf1, 0x1a, 0xa4, 0x32, 0x02, 0x94, 0x54,
  0x82, 0xb8, 0x5b, 0x6e, 0x60, 0xab, 0xb2, 0xf3, 0x91, 0x8b, 0xcd, 0x8d, 0xcf
]);
pub const SPEC_ccdf32481feb: BindingSpec = BindingSpec::new(
  ID_ccdf32481feb,
  BindingKind::Virtual,
  ABI_ccdf32481feb,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_ccdf32481feb {
  const SPEC: BindingSpec = SPEC_ccdf32481feb;
}

pub struct Binding_dd26e0b87f82;
pub const ID_dd26e0b87f82: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetTofuModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetTofuModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.TofuModule*"
);
pub const ABI_dd26e0b87f82: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0xba, 0xa2, 0x0d, 0xb4, 0x41, 0x84, 0xa6, 0xb5, 0xf3, 0x15, 0xc8, 0x51, 0x04, 0x40, 0xb6, 0x43, 0xb8, 0x87,
  0x72, 0x56, 0x5a, 0xe2, 0x44, 0xaf, 0xc3, 0x81, 0x60, 0x0e, 0x92, 0xac, 0x29
]);
pub const SPEC_dd26e0b87f82: BindingSpec = BindingSpec::new(
  ID_dd26e0b87f82,
  BindingKind::Virtual,
  ABI_dd26e0b87f82,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_dd26e0b87f82 {
  const SPEC: BindingSpec = SPEC_dd26e0b87f82;
}

pub struct Binding_4e5944d8fad2;
pub const ID_4e5944d8fad2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUI3DModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUI3DModule~FFXIVClientStructs.FFXIV.Client.UI.UI3DModule*"
);
pub const ABI_4e5944d8fad2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0b, 0xbb, 0x04, 0xe2, 0xa1, 0x71, 0x8e, 0x12, 0x28, 0x12, 0xea, 0x3c, 0xd8, 0x8c, 0xca, 0x88, 0xa3, 0x6a, 0xaa,
  0xf8, 0x04, 0xd3, 0x0d, 0x5a, 0x2c, 0xe8, 0xfc, 0x17, 0xd6, 0xe0, 0x92, 0xdf
]);
pub const SPEC_4e5944d8fad2: BindingSpec = BindingSpec::new(
  ID_4e5944d8fad2,
  BindingKind::Virtual,
  ABI_4e5944d8fad2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_4e5944d8fad2 {
  const SPEC: BindingSpec = SPEC_4e5944d8fad2;
}

pub struct Binding_74531c83628e;
pub const ID_74531c83628e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUIInputData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUIInputData~FFXIVClientStructs.FFXIV.Client.UI.UIInputData*"
);
pub const ABI_74531c83628e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x44, 0x24, 0x4a, 0xc5, 0xfa, 0xda, 0xe6, 0x1f, 0xba, 0x42, 0x7f, 0xbc, 0x31, 0x7f, 0xa6, 0x97, 0x93, 0x98,
  0x36, 0x61, 0xa9, 0x66, 0x84, 0xc9, 0xca, 0xd7, 0x5e, 0x34, 0xf9, 0x05, 0x5f
]);
pub const SPEC_74531c83628e: BindingSpec = BindingSpec::new(
  ID_74531c83628e,
  BindingKind::Virtual,
  ABI_74531c83628e,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_74531c83628e {
  const SPEC: BindingSpec = SPEC_74531c83628e;
}

pub struct Binding_e683a238a90d;
pub const ID_e683a238a90d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUIInputModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUIInputModule~FFXIVClientStructs.FFXIV.Client.UI.UIInputModule*"
);
pub const ABI_e683a238a90d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x74, 0x33, 0x0d, 0xa7, 0x63, 0xa3, 0x15, 0x9c, 0xc8, 0xb4, 0x5e, 0x08, 0x52, 0x44, 0xe5, 0x0f, 0xfb, 0x5a,
  0x16, 0xd4, 0x4d, 0xef, 0x5f, 0xad, 0x5f, 0xda, 0x4e, 0xe1, 0x01, 0x2b, 0x3a
]);
pub const SPEC_e683a238a90d: BindingSpec = BindingSpec::new(
  ID_e683a238a90d,
  BindingKind::Virtual,
  ABI_e683a238a90d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e683a238a90d {
  const SPEC: BindingSpec = SPEC_e683a238a90d;
}

pub struct Binding_1a98f66e131a;
pub const ID_1a98f66e131a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUIModuleHelpers",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUIModuleHelpers~FFXIVClientStructs.FFXIV.Client.UI.Misc.UIModuleHelpers*"
);
pub const ABI_1a98f66e131a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xf3, 0xf3, 0x85, 0x2d, 0x40, 0x03, 0x91, 0x8b, 0xb0, 0x6e, 0xd0, 0x75, 0xbb, 0xd3, 0xe7, 0xf6, 0x24, 0xac,
  0xe6, 0x63, 0x6e, 0x1c, 0x2d, 0x7c, 0xd4, 0xe8, 0x6c, 0x1b, 0xbe, 0xc3, 0x2f
]);
pub const SPEC_1a98f66e131a: BindingSpec = BindingSpec::new(
  ID_1a98f66e131a,
  BindingKind::Virtual,
  ABI_1a98f66e131a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_1a98f66e131a {
  const SPEC: BindingSpec = SPEC_1a98f66e131a;
}

pub struct Binding_4742dae0e56b;
pub const ID_4742dae0e56b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUiDataModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUiDataModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.UiDataModule*"
);
pub const ABI_4742dae0e56b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0xb7, 0x3a, 0x75, 0x98, 0xf5, 0x6e, 0xdb, 0x12, 0x8f, 0x53, 0x5d, 0x92, 0x58, 0x8f, 0xfd, 0xf4, 0x3f, 0xf8,
  0x3c, 0x6a, 0x52, 0x0b, 0x66, 0xcd, 0xd8, 0xa3, 0x4d, 0x1a, 0x25, 0x1d, 0xa6
]);
pub const SPEC_4742dae0e56b: BindingSpec = BindingSpec::new(
  ID_4742dae0e56b,
  BindingKind::Virtual,
  ABI_4742dae0e56b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_4742dae0e56b {
  const SPEC: BindingSpec = SPEC_4742dae0e56b;
}

pub struct Binding_4fabb0689cd7;
pub const ID_4fabb0689cd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetUiSavePackModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetUiSavePackModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.UiSavePackModule*"
);
pub const ABI_4fabb0689cd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0xcc, 0x6f, 0x7f, 0x89, 0x28, 0xd2, 0x91, 0xbd, 0xd6, 0x26, 0xfe, 0x63, 0xe2, 0xc3, 0x9c, 0xc7, 0xaa, 0xc2,
  0x7f, 0x3f, 0x5f, 0x63, 0xab, 0x1b, 0x7e, 0x28, 0x00, 0xd0, 0xcd, 0xae, 0x82
]);
pub const SPEC_4fabb0689cd7: BindingSpec = BindingSpec::new(
  ID_4fabb0689cd7,
  BindingKind::Virtual,
  ABI_4fabb0689cd7,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_4fabb0689cd7 {
  const SPEC: BindingSpec = SPEC_4fabb0689cd7;
}

pub struct Binding_20010d8e3e05;
pub const ID_20010d8e3e05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetVVDActionModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetVVDActionModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.VVDActionModule*"
);
pub const ABI_20010d8e3e05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x5f, 0xcd, 0x8c, 0xed, 0x77, 0x45, 0x36, 0xee, 0xb2, 0xdb, 0xe0, 0x1b, 0xec, 0x51, 0x28, 0xef, 0x06, 0x9d,
  0xc7, 0x9e, 0xcf, 0xc5, 0x9e, 0xe5, 0xf9, 0x5e, 0xaa, 0x74, 0x5c, 0x10, 0x67
]);
pub const SPEC_20010d8e3e05: BindingSpec = BindingSpec::new(
  ID_20010d8e3e05,
  BindingKind::Virtual,
  ABI_20010d8e3e05,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_20010d8e3e05 {
  const SPEC: BindingSpec = SPEC_20010d8e3e05;
}

pub struct Binding_fdc9d6dd5a8a;
pub const ID_fdc9d6dd5a8a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetVVDNotebookModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetVVDNotebookModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.VVDNotebookModule*"
);
pub const ABI_fdc9d6dd5a8a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x7a, 0x2c, 0x47, 0x80, 0x42, 0x23, 0xda, 0xed, 0x42, 0xce, 0x1e, 0xd6, 0x51, 0xed, 0xdb, 0xbc, 0x3a, 0xff,
  0x56, 0x88, 0xdb, 0xf1, 0xec, 0x42, 0xfc, 0xae, 0x18, 0x1c, 0xb7, 0xad, 0xbe
]);
pub const SPEC_fdc9d6dd5a8a: BindingSpec = BindingSpec::new(
  ID_fdc9d6dd5a8a,
  BindingKind::Virtual,
  ABI_fdc9d6dd5a8a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_fdc9d6dd5a8a {
  const SPEC: BindingSpec = SPEC_fdc9d6dd5a8a;
}

pub struct Binding_9c3fe57a783a;
pub const ID_9c3fe57a783a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetWorldHelper",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetWorldHelper~FFXIVClientStructs.FFXIV.Client.UI.Misc.WorldHelper*"
);
pub const ABI_9c3fe57a783a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x92, 0xf1, 0x62, 0x94, 0xc0, 0x3f, 0x16, 0x5c, 0x76, 0x99, 0xdf, 0x29, 0x11, 0xbd, 0x51, 0x38, 0xf9, 0x35,
  0x77, 0x2f, 0xb8, 0xc3, 0xf6, 0x58, 0x7f, 0xd1, 0x31, 0x76, 0x2c, 0x95, 0x9b
]);
pub const SPEC_9c3fe57a783a: BindingSpec = BindingSpec::new(
  ID_9c3fe57a783a,
  BindingKind::Virtual,
  ABI_9c3fe57a783a,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_9c3fe57a783a {
  const SPEC: BindingSpec = SPEC_9c3fe57a783a;
}

pub struct Binding_9c6ba2189283;
pub const ID_9c6ba2189283: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetXBMModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetXBMModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.XBMModule*"
);
pub const ABI_9c6ba2189283: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x22, 0x6c, 0x12, 0x4d, 0x3f, 0x70, 0xe4, 0x3a, 0x8d, 0xd6, 0x91, 0xe8, 0x76, 0x62, 0x33, 0x17, 0x98, 0x5b,
  0xd7, 0xcf, 0x9a, 0x52, 0x3a, 0x04, 0xa5, 0x73, 0x71, 0xe8, 0x3c, 0x51, 0x11
]);
pub const SPEC_9c6ba2189283: BindingSpec = BindingSpec::new(
  ID_9c6ba2189283,
  BindingKind::Virtual,
  ABI_9c6ba2189283,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_9c6ba2189283 {
  const SPEC: BindingSpec = SPEC_9c6ba2189283;
}

pub struct Binding_d292466a64d5;
pub const ID_d292466a64d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "GetXBMNoteModule",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.GetXBMNoteModule~FFXIVClientStructs.FFXIV.Client.UI.Misc.XBMNoteModule*"
);
pub const ABI_d292466a64d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0xde, 0xf0, 0x68, 0x90, 0xf1, 0x6c, 0xa0, 0xa0, 0x42, 0x9f, 0x19, 0x28, 0xcd, 0x55, 0x1c, 0x62, 0x56, 0xb5,
  0x09, 0xaa, 0xc0, 0xc9, 0xe8, 0x2a, 0xf7, 0xd8, 0x64, 0x2d, 0xa2, 0x95, 0x32
]);
pub const SPEC_d292466a64d5: BindingSpec = BindingSpec::new(
  ID_d292466a64d5,
  BindingKind::Virtual,
  ABI_d292466a64d5,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_d292466a64d5 {
  const SPEC: BindingSpec = SPEC_d292466a64d5;
}

pub struct Binding_3b04fe3ef01d;
pub const ID_3b04fe3ef01d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideDeepDungeonHud",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideDeepDungeonHud"
);
pub const ABI_3b04fe3ef01d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x6e, 0xc7, 0x31, 0xcd, 0xc8, 0x51, 0x12, 0x15, 0x9f, 0x44, 0xca, 0xdd, 0xd0, 0xb2, 0xf1, 0x8d, 0x10, 0xc2,
  0xc4, 0xe7, 0x78, 0xa1, 0x3e, 0x7e, 0x02, 0x8c, 0x20, 0xaa, 0xe9, 0x0f, 0x77
]);
pub const SPEC_3b04fe3ef01d: BindingSpec = BindingSpec::new(
  ID_3b04fe3ef01d,
  BindingKind::Virtual,
  ABI_3b04fe3ef01d,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_3b04fe3ef01d {
  const SPEC: BindingSpec = SPEC_3b04fe3ef01d;
}

pub struct Binding_87e446ce5b79;
pub const ID_87e446ce5b79: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideEurekaHud",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideEurekaHud"
);
pub const ABI_87e446ce5b79: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xc2, 0x57, 0xde, 0x37, 0xa1, 0xa8, 0xb8, 0x2a, 0x3b, 0xf2, 0x73, 0x52, 0xb6, 0x91, 0xb2, 0xd6, 0xd5, 0xca,
  0xe8, 0xe0, 0xa8, 0x7c, 0xd9, 0x41, 0xb8, 0x43, 0xb2, 0x8d, 0x7a, 0xeb, 0x08
]);
pub const SPEC_87e446ce5b79: BindingSpec = BindingSpec::new(
  ID_87e446ce5b79,
  BindingKind::Virtual,
  ABI_87e446ce5b79,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_87e446ce5b79 {
  const SPEC: BindingSpec = SPEC_87e446ce5b79;
}

pub struct Binding_4bab5fb36574;
pub const ID_4bab5fb36574: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideFateReward",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideFateReward"
);
pub const ABI_4bab5fb36574: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x57, 0x2b, 0x58, 0x22, 0x64, 0x30, 0xcb, 0xa7, 0x40, 0xb0, 0x96, 0x97, 0x1a, 0xbd, 0xe5, 0x91, 0xc7, 0x92,
  0xba, 0x96, 0x91, 0xae, 0x9d, 0xbc, 0x07, 0xa0, 0xb9, 0x23, 0xea, 0x7b, 0xb2
]);
pub const SPEC_4bab5fb36574: BindingSpec = BindingSpec::new(
  ID_4bab5fb36574,
  BindingKind::Virtual,
  ABI_4bab5fb36574,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_4bab5fb36574 {
  const SPEC: BindingSpec = SPEC_4bab5fb36574;
}

pub struct Binding_246c2904f6e3;
pub const ID_246c2904f6e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideGoldSaucerReward",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideGoldSaucerReward"
);
pub const ABI_246c2904f6e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0xd6, 0xa2, 0xe8, 0xcd, 0xa1, 0x1c, 0x48, 0x1d, 0xb5, 0xfd, 0xd9, 0x2d, 0xb3, 0x0b, 0xe6, 0x49, 0xed, 0xa6,
  0x6a, 0xc9, 0x29, 0xca, 0xaa, 0x2d, 0x20, 0xef, 0x5d, 0xbe, 0x4f, 0xb8, 0x08
]);
pub const SPEC_246c2904f6e3: BindingSpec = BindingSpec::new(
  ID_246c2904f6e3,
  BindingKind::Virtual,
  ABI_246c2904f6e3,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_246c2904f6e3 {
  const SPEC: BindingSpec = SPEC_246c2904f6e3;
}

pub struct Binding_7b9019a7d3ff;
pub const ID_7b9019a7d3ff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideHowTo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideHowTo"
);
pub const ABI_7b9019a7d3ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0xe4, 0x90, 0x2e, 0x73, 0x48, 0xf5, 0x56, 0x26, 0xd3, 0x34, 0x1b, 0x9d, 0x95, 0xc5, 0xc0, 0xa7, 0xe5, 0x9e,
  0xed, 0x37, 0xe9, 0xa7, 0xda, 0x58, 0xcb, 0xf5, 0xe5, 0xd7, 0x2b, 0x73, 0xa8
]);
pub const SPEC_7b9019a7d3ff: BindingSpec = BindingSpec::new(
  ID_7b9019a7d3ff,
  BindingKind::Virtual,
  ABI_7b9019a7d3ff,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_7b9019a7d3ff {
  const SPEC: BindingSpec = SPEC_7b9019a7d3ff;
}

pub struct Binding_485adf16f030;
pub const ID_485adf16f030: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "HideTalkSubtitle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.HideTalkSubtitle"
);
pub const ABI_485adf16f030: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x3c, 0x8d, 0xec, 0x14, 0x94, 0xc6, 0x4a, 0x60, 0x00, 0x49, 0xf5, 0xa5, 0x3e, 0xd4, 0xfb, 0x10, 0x67, 0x22,
  0x5c, 0x21, 0xd8, 0x94, 0xd8, 0x29, 0xf4, 0x6c, 0xa1, 0xd3, 0xf8, 0xbf, 0xf8
]);
pub const SPEC_485adf16f030: BindingSpec = BindingSpec::new(
  ID_485adf16f030,
  BindingKind::Virtual,
  ABI_485adf16f030,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_485adf16f030 {
  const SPEC: BindingSpec = SPEC_485adf16f030;
}

pub struct Binding_e8e10f2a0fa2;
pub const ID_e8e10f2a0fa2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "InContentsReplay",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.InContentsReplay~System.Boolean"
);
pub const ABI_e8e10f2a0fa2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0x4d, 0xa3, 0xb7, 0xc1, 0x22, 0x9b, 0x11, 0xb2, 0x83, 0xd4, 0x8c, 0x7c, 0x98, 0x9e, 0x76, 0xe0, 0x17, 0x21,
  0x2a, 0xcc, 0x9c, 0x56, 0x48, 0x24, 0xf1, 0x85, 0xb2, 0x50, 0x5a, 0x2d, 0x11
]);
pub const SPEC_e8e10f2a0fa2: BindingSpec = BindingSpec::new(
  ID_e8e10f2a0fa2,
  BindingKind::Virtual,
  ABI_e8e10f2a0fa2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e8e10f2a0fa2 {
  const SPEC: BindingSpec = SPEC_e8e10f2a0fa2;
}

pub struct Binding_e606817f808e;
pub const ID_e606817f808e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsInGPose",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsInGPose~System.Boolean"
);
pub const ABI_e606817f808e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x15, 0x5b, 0xa1, 0xb1, 0x6d, 0xde, 0x5b, 0x51, 0x6e, 0x83, 0x29, 0x5e, 0x21, 0xab, 0x11, 0x5e, 0x5f, 0xd7,
  0x88, 0x43, 0x73, 0x0f, 0xe6, 0x15, 0xab, 0xfa, 0x39, 0xa6, 0x51, 0x7f, 0xfc
]);
pub const SPEC_e606817f808e: BindingSpec = BindingSpec::new(
  ID_e606817f808e,
  BindingKind::Virtual,
  ABI_e606817f808e,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_e606817f808e {
  const SPEC: BindingSpec = SPEC_e606817f808e;
}

pub struct Binding_5d5eee83c283;
pub const ID_5d5eee83c283: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsInIdleCam",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsInIdleCam~System.Boolean"
);
pub const ABI_5d5eee83c283: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x87, 0xa9, 0x02, 0x47, 0x8c, 0x84, 0xed, 0xd4, 0x10, 0x83, 0xca, 0x51, 0xbe, 0xf2, 0x26, 0xfc, 0x27, 0xa5,
  0xa6, 0x32, 0xe7, 0x2d, 0x04, 0xac, 0xc7, 0xbe, 0xe0, 0x28, 0xff, 0xa7, 0x4f
]);
pub const SPEC_5d5eee83c283: BindingSpec = BindingSpec::new(
  ID_5d5eee83c283,
  BindingKind::Virtual,
  ABI_5d5eee83c283,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_5d5eee83c283 {
  const SPEC: BindingSpec = SPEC_5d5eee83c283;
}

pub struct Binding_54a0cfcba588;
pub const ID_54a0cfcba588: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsInventoryOpen",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsInventoryOpen~System.Boolean"
);
pub const ABI_54a0cfcba588: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0x59, 0x26, 0x94, 0x3c, 0x8a, 0xaa, 0x1d, 0x8b, 0x8d, 0xb3, 0x49, 0xfd, 0x57, 0xee, 0x73, 0x73, 0xa2, 0xfe,
  0xf2, 0xb7, 0x98, 0x74, 0x72, 0xbd, 0x37, 0x08, 0x35, 0xa0, 0xe4, 0xbf, 0xa0
]);
pub const SPEC_54a0cfcba588: BindingSpec = BindingSpec::new(
  ID_54a0cfcba588,
  BindingKind::Virtual,
  ABI_54a0cfcba588,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_54a0cfcba588 {
  const SPEC: BindingSpec = SPEC_54a0cfcba588;
}

pub struct Binding_08fa0a76b43b;
pub const ID_08fa0a76b43b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsMainCommandUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsMainCommandUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_08fa0a76b43b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x71, 0x20, 0xa3, 0x15, 0xa6, 0x11, 0x85, 0x5a, 0xad, 0x0d, 0x98, 0x85, 0x0e, 0x17, 0x8e, 0xb3, 0xa7, 0xb1,
  0x78, 0x22, 0x44, 0xc4, 0x4a, 0x05, 0xf9, 0x4b, 0x5e, 0x5d, 0x9d, 0x1e, 0x45
]);
pub const SPEC_08fa0a76b43b: BindingSpec = BindingSpec::new(
  ID_08fa0a76b43b,
  BindingKind::Virtual,
  ABI_08fa0a76b43b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_08fa0a76b43b {
  const SPEC: BindingSpec = SPEC_08fa0a76b43b;
}

pub struct Binding_fb6d5069be2b;
pub const ID_fb6d5069be2b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsPadModeEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsPadModeEnabled~System.Boolean"
);
pub const ABI_fb6d5069be2b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0xeb, 0x94, 0xf8, 0x6b, 0xc5, 0x9b, 0x31, 0xa4, 0xf9, 0x97, 0xf1, 0x3d, 0x9f, 0xaa, 0x73, 0x56, 0xc1, 0xfb,
  0xb2, 0x9c, 0xe4, 0x2a, 0x5e, 0x01, 0x49, 0x9c, 0xb0, 0xaf, 0x91, 0xa4, 0x29
]);
pub const SPEC_fb6d5069be2b: BindingSpec = BindingSpec::new(
  ID_fb6d5069be2b,
  BindingKind::Virtual,
  ABI_fb6d5069be2b,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_fb6d5069be2b {
  const SPEC: BindingSpec = SPEC_fb6d5069be2b;
}

pub struct Binding_462cc2040d57;
pub const ID_462cc2040d57: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsPadMouseModeEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsPadMouseModeEnabled~System.Boolean"
);
pub const ABI_462cc2040d57: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x20, 0x04, 0xd4, 0x69, 0x45, 0x86, 0x32, 0x2e, 0x3a, 0x6e, 0xa1, 0xad, 0xdf, 0x1f, 0xa7, 0x93, 0x8c, 0x74,
  0x3d, 0x57, 0x72, 0x70, 0xf6, 0xc6, 0xf2, 0xe7, 0x82, 0x45, 0x81, 0xc0, 0x91
]);
pub const SPEC_462cc2040d57: BindingSpec = BindingSpec::new(
  ID_462cc2040d57,
  BindingKind::Virtual,
  ABI_462cc2040d57,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_462cc2040d57 {
  const SPEC: BindingSpec = SPEC_462cc2040d57;
}

pub struct Binding_b56eb0470fb2;
pub const ID_b56eb0470fb2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsPerforming",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsPerforming~System.Boolean"
);
pub const ABI_b56eb0470fb2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0x8e, 0x18, 0xc0, 0x40, 0x3b, 0xf1, 0xf9, 0x95, 0x41, 0x82, 0xda, 0x22, 0xad, 0x0d, 0x49, 0x46, 0x52, 0x22,
  0x0c, 0x30, 0x02, 0xfc, 0xb0, 0x84, 0x2f, 0xe6, 0x99, 0xee, 0x53, 0xe8, 0x7e
]);
pub const SPEC_b56eb0470fb2: BindingSpec = BindingSpec::new(
  ID_b56eb0470fb2,
  BindingKind::Virtual,
  ABI_b56eb0470fb2,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_b56eb0470fb2 {
  const SPEC: BindingSpec = SPEC_b56eb0470fb2;
}

pub struct Binding_37e8775c5764;
pub const ID_37e8775c5764: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "IsUIReady",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.IsUIReady(System.Boolean)~System.Boolean"
);
pub const ABI_37e8775c5764: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x11, 0x76, 0x2a, 0x3e, 0xce, 0xe7, 0x29, 0x17, 0x65, 0xcc, 0xe4, 0xa0, 0x6f, 0xb9, 0x02, 0x33, 0x5f, 0xe0,
  0x84, 0xb1, 0x4a, 0xb2, 0x21, 0x9b, 0x45, 0xf0, 0xef, 0x49, 0x8a, 0xef, 0x17
]);
pub const SPEC_37e8775c5764: BindingSpec = BindingSpec::new(
  ID_37e8775c5764,
  BindingKind::Virtual,
  ABI_37e8775c5764,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_37e8775c5764 {
  const SPEC: BindingSpec = SPEC_37e8775c5764;
}

pub struct Binding_192514a01370;
pub const ID_192514a01370: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "OpenInventory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.OpenInventory(System.Byte)"
);
pub const ABI_192514a01370: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x4a, 0x57, 0x6b, 0x85, 0x06, 0x9e, 0x47, 0xb4, 0xa9, 0xab, 0xaa, 0x02, 0xbd, 0xef, 0xc0, 0xdb, 0x76, 0xc0,
  0x52, 0x77, 0xfe, 0xf4, 0x41, 0xd4, 0x62, 0xc1, 0xff, 0x99, 0xb5, 0x74, 0x81
]);
pub const SPEC_192514a01370: BindingSpec = BindingSpec::new(
  ID_192514a01370,
  BindingKind::Virtual,
  ABI_192514a01370,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_192514a01370 {
  const SPEC: BindingSpec = SPEC_192514a01370;
}
