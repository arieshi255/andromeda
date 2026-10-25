#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_01fc62663633;
pub const ID_01fc62663633: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetCharacterDisplayMode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetCharacterDisplayMode(System.Boolean)"
);
pub const ABI_01fc62663633: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0xf8, 0xa4, 0x32, 0x8c, 0x63, 0x2c, 0x9f, 0xce, 0x26, 0x99, 0x7e, 0x3c, 0x6b, 0x50, 0x3e, 0x7a, 0x10, 0x55,
  0xcd, 0xf3, 0x48, 0x21, 0xec, 0x2e, 0x7e, 0x73, 0xc1, 0xcd, 0xe4, 0x03, 0x69
]);
pub const SPEC_01fc62663633: BindingSpec = BindingSpec::new(
  ID_01fc62663633,
  BindingKind::Direct,
  ABI_01fc62663633,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_01fc62663633 {
  const SPEC: BindingSpec = SPEC_01fc62663633;
}

pub struct Binding_3d5d9dea276a;
pub const ID_3d5d9dea276a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetCharacterDisplayModeCheckBox",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetCharacterDisplayModeCheckBox(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentCheckBox*,System.UInt32)"
);
pub const ABI_3d5d9dea276a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x68, 0x63, 0xae, 0x09, 0xd5, 0xae, 0x82, 0xa0, 0xfa, 0xc7, 0x3a, 0x69, 0xec, 0x7c, 0x6b, 0x65, 0xf2, 0x4c,
  0x09, 0x5b, 0x17, 0xed, 0xcd, 0x02, 0xe3, 0x6b, 0x12, 0xe4, 0x1d, 0xe4, 0x56
]);
pub const SPEC_3d5d9dea276a: BindingSpec = BindingSpec::new(
  ID_3d5d9dea276a,
  BindingKind::Direct,
  ABI_3d5d9dea276a,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_3d5d9dea276a {
  const SPEC: BindingSpec = SPEC_3d5d9dea276a;
}

pub struct Binding_191978b4ddcc;
pub const ID_191978b4ddcc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetOwnerAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetOwnerAddon(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,System.Int32)"
);
pub const ABI_191978b4ddcc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x5f, 0x23, 0xab, 0x46, 0x8a, 0xa4, 0xf2, 0xd5, 0x51, 0xc8, 0x6e, 0x78, 0x58, 0x6a, 0x43, 0x2f, 0xa1, 0x01,
  0x1f, 0x7b, 0x0f, 0x0b, 0x9d, 0x1f, 0x90, 0x32, 0x30, 0xe8, 0xe0, 0xbb, 0x52
]);
pub const SPEC_191978b4ddcc: BindingSpec = BindingSpec::new(
  ID_191978b4ddcc,
  BindingKind::Direct,
  ABI_191978b4ddcc,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_191978b4ddcc {
  const SPEC: BindingSpec = SPEC_191978b4ddcc;
}

pub struct Binding_7f760ce28ec0;
pub const ID_7f760ce28ec0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetPortraitComponent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetPortraitComponent(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)"
);
pub const ABI_7f760ce28ec0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x8a, 0xf1, 0x46, 0xcb, 0xdd, 0x5a, 0x54, 0xe7, 0xe8, 0x5d, 0xf8, 0x5f, 0xc4, 0x76, 0x78, 0x46, 0xa2, 0x60,
  0xf9, 0x24, 0xbb, 0xfa, 0x37, 0x2f, 0xd3, 0x17, 0xc1, 0xc3, 0x8e, 0x41, 0x56
]);
pub const SPEC_7f760ce28ec0: BindingSpec = BindingSpec::new(
  ID_7f760ce28ec0,
  BindingKind::Direct,
  ABI_7f760ce28ec0,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_7f760ce28ec0 {
  const SPEC: BindingSpec = SPEC_7f760ce28ec0;
}

pub struct Binding_27d40fff652f;
pub const ID_27d40fff652f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetPreviewComponent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetPreviewComponent(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)"
);
pub const ABI_27d40fff652f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x7f, 0x3d, 0x41, 0x2f, 0x71, 0xa6, 0x17, 0x31, 0x4b, 0x8e, 0x24, 0x85, 0xd8, 0x27, 0x5c, 0x1a, 0x61, 0x68,
  0x51, 0xfe, 0xba, 0x92, 0xde, 0x89, 0x2d, 0xf7, 0xeb, 0x95, 0x9f, 0xdf, 0xf7
]);
pub const SPEC_27d40fff652f: BindingSpec = BindingSpec::new(
  ID_27d40fff652f,
  BindingKind::Direct,
  ABI_27d40fff652f,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_27d40fff652f {
  const SPEC: BindingSpec = SPEC_27d40fff652f;
}

pub struct Binding_6dd8e487dffe;
pub const ID_6dd8e487dffe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetPreviewErrorVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetPreviewErrorVisibility(System.Boolean)"
);
pub const ABI_6dd8e487dffe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x81, 0x4c, 0x0a, 0x18, 0xe7, 0xf1, 0x15, 0x61, 0xa0, 0x32, 0x07, 0x7c, 0x98, 0xbd, 0x1b, 0xdf, 0xe5, 0xaf,
  0xe1, 0xac, 0x8f, 0xd0, 0x38, 0xff, 0xa0, 0x91, 0xd1, 0xfd, 0x5b, 0x3a, 0x69
]);
pub const SPEC_6dd8e487dffe: BindingSpec = BindingSpec::new(
  ID_6dd8e487dffe,
  BindingKind::Direct,
  ABI_6dd8e487dffe,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_6dd8e487dffe {
  const SPEC: BindingSpec = SPEC_6dd8e487dffe;
}

pub struct Binding_ea36b237465c;
pub const ID_ea36b237465c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetPreviewTexture",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetPreviewTexture(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*)"
);
pub const ABI_ea36b237465c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x62, 0x81, 0xb4, 0x7c, 0x41, 0x34, 0x88, 0xd1, 0x25, 0x56, 0xc3, 0x3c, 0x38, 0xb5, 0xe4, 0xc2, 0x74, 0x59,
  0x69, 0x6d, 0x79, 0x04, 0x16, 0xe4, 0x2d, 0x06, 0x60, 0x27, 0x4d, 0xf1, 0x12
]);
pub const SPEC_ea36b237465c: BindingSpec = BindingSpec::new(
  ID_ea36b237465c,
  BindingKind::Direct,
  ABI_ea36b237465c,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_ea36b237465c {
  const SPEC: BindingSpec = SPEC_ea36b237465c;
}

pub struct Binding_9333292855a1;
pub const ID_9333292855a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "PreviewController",
  "SetResetButton",
  "M:FFXIVClientStructs.FFXIV.Client.UI.PreviewController.SetResetButton(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*,System.UInt32)"
);
pub const ABI_9333292855a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x5d, 0x8c, 0x7a, 0x4a, 0x3a, 0x6d, 0xe2, 0x04, 0x79, 0x5a, 0xa7, 0xc0, 0x95, 0xcf, 0x36, 0x39, 0x43, 0xb1,
  0x6e, 0xf0, 0xaf, 0xdf, 0xcc, 0x49, 0x10, 0x8e, 0xff, 0x7d, 0x63, 0x55, 0x9c
]);
pub const SPEC_9333292855a1: BindingSpec = BindingSpec::new(
  ID_9333292855a1,
  BindingKind::Direct,
  ABI_9333292855a1,
  super::layouts_019::Layout_cf61060c493e
);
impl Binding for Binding_9333292855a1 {
  const SPEC: BindingSpec = SPEC_9333292855a1;
}

pub struct Binding_c00b4cafcf55;
pub const ID_c00b4cafcf55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkHistory",
  "GetCurrent2",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory.GetCurrent2~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_c00b4cafcf55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0x14, 0x73, 0xc0, 0x67, 0x09, 0xc5, 0xcc, 0x9e, 0xab, 0xc2, 0x95, 0x91, 0x07, 0x5a, 0xf8, 0xc3, 0x3c, 0x10,
  0x9d, 0x24, 0xcb, 0xe5, 0x46, 0xaa, 0xcd, 0x34, 0xc1, 0xcb, 0xf7, 0x16, 0x71
]);
pub const SPEC_c00b4cafcf55: BindingSpec = BindingSpec::new(
  ID_c00b4cafcf55,
  BindingKind::Virtual,
  ABI_c00b4cafcf55,
  super::layouts_019::Layout_7a25f2a7a45a
);
impl Binding for Binding_c00b4cafcf55 {
  const SPEC: BindingSpec = SPEC_c00b4cafcf55;
}

pub struct Binding_bec7e325e327;
pub const ID_bec7e325e327: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkHistory",
  "GetCurrent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory.GetCurrent~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_bec7e325e327: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe2, 0xd3, 0x39, 0x5c, 0x46, 0x42, 0x78, 0xf6, 0xb0, 0xe9, 0x09, 0x97, 0xd4, 0x70, 0x2b, 0xf5, 0x1e, 0xce, 0x11,
  0x9f, 0xc2, 0xe5, 0x1d, 0x01, 0x50, 0xc8, 0xb0, 0x47, 0x5d, 0x0a, 0xe1, 0x4e
]);
pub const SPEC_bec7e325e327: BindingSpec = BindingSpec::new(
  ID_bec7e325e327,
  BindingKind::Virtual,
  ABI_bec7e325e327,
  super::layouts_019::Layout_7a25f2a7a45a
);
impl Binding for Binding_bec7e325e327 {
  const SPEC: BindingSpec = SPEC_bec7e325e327;
}

pub struct Binding_9d04518659ce;
pub const ID_9d04518659ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkHistory",
  "Next",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory.Next~System.Boolean"
);
pub const ABI_9d04518659ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x0a, 0xd0, 0x8e, 0x9a, 0x85, 0x66, 0xe2, 0xa7, 0xb5, 0xb1, 0x98, 0xad, 0xfc, 0x33, 0xbc, 0x67, 0x92, 0x13,
  0xde, 0x3a, 0x0a, 0x5f, 0x0f, 0x43, 0xa5, 0x10, 0xd4, 0x23, 0xe8, 0x3c, 0x66
]);
pub const SPEC_9d04518659ce: BindingSpec = BindingSpec::new(
  ID_9d04518659ce,
  BindingKind::Virtual,
  ABI_9d04518659ce,
  super::layouts_019::Layout_7a25f2a7a45a
);
impl Binding for Binding_9d04518659ce {
  const SPEC: BindingSpec = SPEC_9d04518659ce;
}

pub struct Binding_2c4a844d551c;
pub const ID_2c4a844d551c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkHistory",
  "Previous",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory.Previous~System.Boolean"
);
pub const ABI_2c4a844d551c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0xf5, 0xc1, 0xfc, 0x36, 0xbe, 0x78, 0x70, 0x77, 0xa5, 0xc3, 0x43, 0xa9, 0x7b, 0x84, 0x75, 0x9e, 0x71, 0x16,
  0x5a, 0x4f, 0xfb, 0xce, 0xb3, 0x3f, 0xb0, 0x41, 0x35, 0x06, 0x2e, 0x04, 0xd7
]);
pub const SPEC_2c4a844d551c: BindingSpec = BindingSpec::new(
  ID_2c4a844d551c,
  BindingKind::Virtual,
  ABI_2c4a844d551c,
  super::layouts_019::Layout_7a25f2a7a45a
);
impl Binding for Binding_2c4a844d551c {
  const SPEC: BindingSpec = SPEC_2c4a844d551c;
}

pub struct Binding_8f66d8d40fea;
pub const ID_8f66d8d40fea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkHistory",
  "Reset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkHistory.Reset"
);
pub const ABI_8f66d8d40fea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x7b, 0x5e, 0x41, 0xfd, 0x35, 0x9c, 0xe9, 0x3b, 0x2f, 0x46, 0x15, 0x7c, 0xf2, 0x7e, 0x34, 0xcb, 0x0c, 0xa9,
  0xc7, 0xf3, 0xc9, 0x43, 0xfc, 0x72, 0x59, 0x88, 0x77, 0x3c, 0xd9, 0xdb, 0x8c
]);
pub const SPEC_8f66d8d40fea: BindingSpec = BindingSpec::new(
  ID_8f66d8d40fea,
  BindingKind::Virtual,
  ABI_8f66d8d40fea,
  super::layouts_019::Layout_7a25f2a7a45a
);
impl Binding for Binding_8f66d8d40fea {
  const SPEC: BindingSpec = SPEC_8f66d8d40fea;
}

pub struct Binding_a754b88835f6;
pub const ID_a754b88835f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ItemCache",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache.Clear"
);
pub const ABI_a754b88835f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x32, 0x21, 0x20, 0x72, 0x79, 0xd2, 0x42, 0xa1, 0xbb, 0x58, 0x62, 0x47, 0x98, 0x7b, 0x35, 0x1d, 0x2b, 0x47,
  0x66, 0x17, 0x22, 0x99, 0x82, 0xe3, 0x95, 0x07, 0xe6, 0xeb, 0x8c, 0x82, 0xf3
]);
pub const SPEC_a754b88835f6: BindingSpec = BindingSpec::new(
  ID_a754b88835f6,
  BindingKind::Virtual,
  ABI_a754b88835f6,
  super::layouts_019::Layout_5ea67d632760
);
impl Binding for Binding_a754b88835f6 {
  const SPEC: BindingSpec = SPEC_a754b88835f6;
}

pub struct Binding_148a41839985;
pub const ID_148a41839985: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ItemCache",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache*"
);
pub const ABI_148a41839985: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x90, 0x2d, 0x78, 0x6c, 0x00, 0xb5, 0xbe, 0xa3, 0xa2, 0xf5, 0xca, 0x23, 0xbc, 0x1b, 0x14, 0xca, 0xda, 0xfd,
  0x40, 0xf0, 0xe4, 0xd9, 0xef, 0xbf, 0xa7, 0x3e, 0x72, 0x29, 0x1f, 0xac, 0x9c
]);
pub const SPEC_148a41839985: BindingSpec = BindingSpec::new(
  ID_148a41839985,
  BindingKind::Virtual,
  ABI_148a41839985,
  super::layouts_019::Layout_5ea67d632760
);
impl Binding for Binding_148a41839985 {
  const SPEC: BindingSpec = SPEC_148a41839985;
}

pub struct Binding_5431f7b5c471;
pub const ID_5431f7b5c471: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ItemCache",
  "SetFromInventoryItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache.SetFromInventoryItem(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)~System.Boolean"
);
pub const ABI_5431f7b5c471: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0x64, 0xf3, 0x64, 0x16, 0xf0, 0x40, 0x80, 0x7b, 0x0c, 0xba, 0x88, 0xa8, 0x2c, 0x07, 0x10, 0xbf, 0x94, 0xf7,
  0x6e, 0x84, 0x32, 0xce, 0xe9, 0xc2, 0xe3, 0xbb, 0x8c, 0x66, 0x16, 0x23, 0x02
]);
pub const SPEC_5431f7b5c471: BindingSpec = BindingSpec::new(
  ID_5431f7b5c471,
  BindingKind::Virtual,
  ABI_5431f7b5c471,
  super::layouts_019::Layout_5ea67d632760
);
impl Binding for Binding_5431f7b5c471 {
  const SPEC: BindingSpec = SPEC_5431f7b5c471;
}

pub struct Binding_b49e47b46599;
pub const ID_b49e47b46599: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "ItemCache",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.ItemCache.Update(System.UInt32,System.Void*,System.UInt32,System.Void*)"
);
pub const ABI_b49e47b46599: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x01, 0x53, 0x5a, 0x3e, 0x3a, 0x46, 0x7f, 0x73, 0x16, 0xd0, 0x73, 0x20, 0x86, 0x67, 0x59, 0x60, 0x09, 0xf2,
  0xae, 0x18, 0xf5, 0xe1, 0x3e, 0xc0, 0x72, 0x30, 0x47, 0xeb, 0xf4, 0xa6, 0x07
]);
pub const SPEC_b49e47b46599: BindingSpec = BindingSpec::new(
  ID_b49e47b46599,
  BindingKind::Virtual,
  ABI_b49e47b46599,
  super::layouts_019::Layout_5ea67d632760
);
impl Binding for Binding_b49e47b46599 {
  const SPEC: BindingSpec = SPEC_b49e47b46599;
}

pub struct Binding_426b8f3bdbb9;
pub const ID_426b8f3bdbb9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "RaptureAtkUnitManager",
  "GetAddonByNameHash",
  "M:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager.GetAddonByNameHash(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_426b8f3bdbb9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x3b, 0xce, 0x4e, 0xc5, 0x8c, 0x47, 0xf3, 0x66, 0x92, 0x25, 0xaa, 0xcc, 0x09, 0x46, 0xfd, 0x8e, 0x63, 0x7b,
  0xa7, 0x64, 0x87, 0x2c, 0x99, 0xbb, 0xe8, 0x0f, 0x61, 0x71, 0xe7, 0x64, 0x52
]);
pub const SPEC_426b8f3bdbb9: BindingSpec = BindingSpec::new(
  ID_426b8f3bdbb9,
  BindingKind::Direct,
  ABI_426b8f3bdbb9,
  super::layouts_019::Layout_dee3946dd377
);
impl Binding for Binding_426b8f3bdbb9 {
  const SPEC: BindingSpec = SPEC_426b8f3bdbb9;
}

pub struct Binding_702cd41e83aa;
pub const ID_702cd41e83aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "CancelMacro",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.CancelMacro"
);
pub const ABI_702cd41e83aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0xe9, 0x81, 0x38, 0xc6, 0x62, 0x82, 0x48, 0xdf, 0x33, 0xfc, 0x00, 0xad, 0x0e, 0x44, 0x72, 0x8c, 0xea, 0xd8,
  0x03, 0x49, 0xd0, 0x8f, 0x9a, 0x7a, 0xdd, 0x53, 0xf6, 0x33, 0x64, 0x34, 0x77
]);
pub const SPEC_702cd41e83aa: BindingSpec = BindingSpec::new(
  ID_702cd41e83aa,
  BindingKind::Direct,
  ABI_702cd41e83aa,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_702cd41e83aa {
  const SPEC: BindingSpec = SPEC_702cd41e83aa;
}

pub struct Binding_bdda169ff19e;
pub const ID_bdda169ff19e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "ChangeChatChannel",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.ChangeChatChannel(System.Int32,System.UInt32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean)~System.Boolean"
);
pub const ABI_bdda169ff19e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x40, 0x2d, 0x81, 0xe4, 0xe4, 0x4b, 0x9c, 0x3f, 0xc5, 0xc6, 0x80, 0xed, 0xeb, 0x3a, 0x71, 0x05, 0x26, 0x75,
  0x61, 0xf2, 0x28, 0x21, 0x78, 0xe4, 0xd4, 0x8c, 0x2a, 0x9f, 0xd7, 0x94, 0xb1
]);
pub const SPEC_bdda169ff19e: BindingSpec = BindingSpec::new(
  ID_bdda169ff19e,
  BindingKind::Direct,
  ABI_bdda169ff19e,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_bdda169ff19e {
  const SPEC: BindingSpec = SPEC_bdda169ff19e;
}

pub struct Binding_66ea42f1e389;
pub const ID_66ea42f1e389: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "ExecuteMacro",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.ExecuteMacro(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro*)"
);
pub const ABI_66ea42f1e389: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0xb7, 0x78, 0xa1, 0x0e, 0xf9, 0x99, 0xf8, 0xbb, 0x83, 0x60, 0xe5, 0x8c, 0xc6, 0x49, 0xf8, 0x84, 0x61, 0x04,
  0x74, 0xcb, 0x92, 0xac, 0x4e, 0x88, 0xab, 0x70, 0x18, 0x82, 0x92, 0x3b, 0x29
]);
pub const SPEC_66ea42f1e389: BindingSpec = BindingSpec::new(
  ID_66ea42f1e389,
  BindingKind::Direct,
  ABI_66ea42f1e389,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_66ea42f1e389 {
  const SPEC: BindingSpec = SPEC_66ea42f1e389;
}

pub struct Binding_96d408f2cd9c;
pub const ID_96d408f2cd9c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "ReplyInSelectedChatMode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.ReplyInSelectedChatMode"
);
pub const ABI_96d408f2cd9c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0xf6, 0x7a, 0xfe, 0xb2, 0xcd, 0xe7, 0x98, 0xf0, 0xcd, 0x55, 0xa2, 0x89, 0xd0, 0x7a, 0xb2, 0x71, 0xf5, 0xcb,
  0xde, 0xc5, 0x00, 0x1c, 0x59, 0xbf, 0x62, 0x9f, 0x2a, 0x4c, 0x5f, 0x9b, 0x22
]);
pub const SPEC_96d408f2cd9c: BindingSpec = BindingSpec::new(
  ID_96d408f2cd9c,
  BindingKind::Direct,
  ABI_96d408f2cd9c,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_96d408f2cd9c {
  const SPEC: BindingSpec = SPEC_96d408f2cd9c;
}

pub struct Binding_810de1c75001;
pub const ID_810de1c75001: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "SetContextTellTarget",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.SetContextTellTarget(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt16,System.UInt64,System.UInt64,System.UInt16,System.Boolean)~System.Boolean"
);
pub const ABI_810de1c75001: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xaf, 0x08, 0x2f, 0xfb, 0xaf, 0xfb, 0x3b, 0x82, 0x3a, 0xde, 0xa1, 0x68, 0xd7, 0xe4, 0x75, 0xc9, 0x59, 0x97,
  0x08, 0x6b, 0x1d, 0xb2, 0x75, 0x8d, 0x99, 0xe2, 0xc6, 0xc3, 0x25, 0x51, 0xef
]);
pub const SPEC_810de1c75001: BindingSpec = BindingSpec::new(
  ID_810de1c75001,
  BindingKind::Direct,
  ABI_810de1c75001,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_810de1c75001 {
  const SPEC: BindingSpec = SPEC_810de1c75001;
}

pub struct Binding_d8cce7b14435;
pub const ID_d8cce7b14435: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "SetContextTellTargetInForay",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.SetContextTellTargetInForay(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt16,System.UInt64,System.UInt64,System.UInt16)"
);
pub const ABI_d8cce7b14435: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x92, 0x9f, 0x0d, 0x31, 0x42, 0xb1, 0xf8, 0xbc, 0x16, 0x1c, 0x66, 0x7b, 0x4a, 0x79, 0x4f, 0x75, 0xe4, 0x5a,
  0x41, 0xf0, 0x23, 0xc6, 0x10, 0x15, 0xd9, 0x24, 0x6c, 0xb6, 0x5b, 0xf6, 0x8c
]);
pub const SPEC_d8cce7b14435: BindingSpec = BindingSpec::new(
  ID_d8cce7b14435,
  BindingKind::Direct,
  ABI_d8cce7b14435,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_d8cce7b14435 {
  const SPEC: BindingSpec = SPEC_d8cce7b14435;
}

pub struct Binding_cfd3990a85fe;
pub const ID_cfd3990a85fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "SetTellTargetInForay",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.SetTellTargetInForay(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt16,System.UInt64,System.UInt64,System.UInt16,System.Boolean)~System.Boolean"
);
pub const ABI_cfd3990a85fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xce, 0x8c, 0x2e, 0xab, 0x51, 0xfe, 0x57, 0xf2, 0x52, 0xab, 0x1f, 0x00, 0xdf, 0xac, 0xcc, 0x74, 0xa6, 0x42,
  0x39, 0x6d, 0x2b, 0x3d, 0x69, 0xbf, 0x21, 0x84, 0xbb, 0xcf, 0x6d, 0x36, 0xba
]);
pub const SPEC_cfd3990a85fe: BindingSpec = BindingSpec::new(
  ID_cfd3990a85fe,
  BindingKind::Direct,
  ABI_cfd3990a85fe,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_cfd3990a85fe {
  const SPEC: BindingSpec = SPEC_cfd3990a85fe;
}

pub struct Binding_3f160c508d2f;
pub const ID_3f160c508d2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Shell",
  "RaptureShellModule",
  "TryGetMacroIconCommand",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Shell.RaptureShellModule.TryGetMacroIconCommand(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro*,System.Void*)~System.Boolean"
);
pub const ABI_3f160c508d2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x80, 0xd1, 0x3d, 0xf6, 0x9c, 0x2f, 0x4e, 0xa1, 0xea, 0x3a, 0x92, 0xb3, 0x12, 0x62, 0x06, 0x6b, 0xbc, 0x4b,
  0xa8, 0xcd, 0x3d, 0x54, 0x24, 0x7b, 0x95, 0x81, 0x73, 0x11, 0x74, 0xff, 0x40
]);
pub const SPEC_3f160c508d2f: BindingSpec = BindingSpec::new(
  ID_3f160c508d2f,
  BindingKind::Direct,
  ABI_3f160c508d2f,
  super::layouts_019::Layout_7eec835052a1
);
impl Binding for Binding_3f160c508d2f {
  const SPEC: BindingSpec = SPEC_3f160c508d2f;
}

pub struct Binding_7b173f432135;
pub const ID_7b173f432135: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "GetFirstButton",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.GetFirstButton~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*"
);
pub const ABI_7b173f432135: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x5d, 0x35, 0x3b, 0xb4, 0xe4, 0x23, 0x41, 0x66, 0x8e, 0x0f, 0x44, 0x69, 0xfb, 0x71, 0xa7, 0x08, 0xa4, 0x13,
  0x6c, 0xa7, 0xef, 0xfa, 0x60, 0x22, 0xe5, 0x7a, 0x11, 0x0d, 0x1d, 0xf0, 0xb5
]);
pub const SPEC_7b173f432135: BindingSpec = BindingSpec::new(
  ID_7b173f432135,
  BindingKind::Direct,
  ABI_7b173f432135,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_7b173f432135 {
  const SPEC: BindingSpec = SPEC_7b173f432135;
}

pub struct Binding_4d25a9316458;
pub const ID_4d25a9316458: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "GetLastButton",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.GetLastButton~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*"
);
pub const ABI_4d25a9316458: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x26, 0xd6, 0x8b, 0xfe, 0x47, 0x50, 0xc7, 0x8e, 0xc1, 0xfa, 0xc1, 0x9a, 0xd9, 0x34, 0x0b, 0xbe, 0xa6, 0x92,
  0x0d, 0x57, 0x09, 0x9d, 0xc5, 0x11, 0xe3, 0xf1, 0xb4, 0x11, 0x0b, 0x0e, 0xf4
]);
pub const SPEC_4d25a9316458: BindingSpec = BindingSpec::new(
  ID_4d25a9316458,
  BindingKind::Direct,
  ABI_4d25a9316458,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_4d25a9316458 {
  const SPEC: BindingSpec = SPEC_4d25a9316458;
}

pub struct Binding_afc6ec12b189;
pub const ID_afc6ec12b189: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "GetTabIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.GetTabIndex~System.Int32"
);
pub const ABI_afc6ec12b189: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x81, 0xe7, 0x2c, 0x13, 0x7d, 0x26, 0x37, 0x84, 0x67, 0x5e, 0x52, 0x3d, 0xb8, 0x8e, 0xc0, 0xf8, 0xb3, 0x22,
  0x83, 0x8c, 0x15, 0x8f, 0x9a, 0x3b, 0x04, 0x12, 0x1d, 0x17, 0xdd, 0x63, 0xfe
]);
pub const SPEC_afc6ec12b189: BindingSpec = BindingSpec::new(
  ID_afc6ec12b189,
  BindingKind::Direct,
  ABI_afc6ec12b189,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_afc6ec12b189 {
  const SPEC: BindingSpec = SPEC_afc6ec12b189;
}

pub struct Binding_357f702019a2;
pub const ID_357f702019a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "RegisterCallback",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.RegisterCallback(,FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_357f702019a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[CallbackContract::new(
  0,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0x5d, 0x87, 0xc8, 0xc9, 0x86, 0x86, 0x13, 0xbf, 0xe1, 0x0c, 0x58, 0x49, 0x1e, 0x16, 0x17, 0x15, 0xbd, 0xa6, 0x44,
  0x4f, 0x16, 0x7a, 0x75, 0x40, 0x44, 0xc8, 0x87, 0x23, 0x3b, 0x5a, 0x8f, 0xd3
]);
pub const SPEC_357f702019a2: BindingSpec = BindingSpec::new(
  ID_357f702019a2,
  BindingKind::Direct,
  ABI_357f702019a2,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_357f702019a2 {
  const SPEC: BindingSpec = SPEC_357f702019a2;
}

pub struct Binding_d57a274bf7ba;
pub const ID_d57a274bf7ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "RegisterInputReceivedEvent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.RegisterInputReceivedEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*)"
);
pub const ABI_d57a274bf7ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0x61, 0x7a, 0xfa, 0x43, 0xf0, 0xaf, 0xb0, 0x83, 0x70, 0x9b, 0x1f, 0xde, 0x09, 0x91, 0x60, 0x3a, 0xe3, 0x1b,
  0xa4, 0x72, 0x28, 0xde, 0x3c, 0x5c, 0xe1, 0x21, 0xdd, 0x67, 0x0b, 0xb2, 0x2f
]);
pub const SPEC_d57a274bf7ba: BindingSpec = BindingSpec::new(
  ID_d57a274bf7ba,
  BindingKind::Direct,
  ABI_d57a274bf7ba,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_d57a274bf7ba {
  const SPEC: BindingSpec = SPEC_d57a274bf7ba;
}

pub struct Binding_7c7e6d5805f3;
pub const ID_7c7e6d5805f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "SetTabCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.SetTabCount(System.Int32)"
);
pub const ABI_7c7e6d5805f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x44, 0x86, 0x21, 0x6e, 0xbc, 0x5d, 0xc8, 0x92, 0x53, 0xe2, 0x5d, 0xa8, 0x0d, 0xeb, 0x64, 0x81, 0xa0, 0x76,
  0x44, 0x4e, 0xb9, 0x93, 0x73, 0x72, 0xa9, 0xf7, 0xa2, 0xdf, 0xae, 0xc4, 0x25
]);
pub const SPEC_7c7e6d5805f3: BindingSpec = BindingSpec::new(
  ID_7c7e6d5805f3,
  BindingKind::Direct,
  ABI_7c7e6d5805f3,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_7c7e6d5805f3 {
  const SPEC: BindingSpec = SPEC_7c7e6d5805f3;
}

pub struct Binding_fbe5f9d266b8;
pub const ID_fbe5f9d266b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "SetTabIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.SetTabIndex(System.Int32)"
);
pub const ABI_fbe5f9d266b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x90, 0x89, 0xd3, 0x0b, 0xa7, 0xc7, 0x39, 0x29, 0xc5, 0x95, 0x10, 0x65, 0x64, 0x3f, 0x29, 0x91, 0xaf, 0x44,
  0xd1, 0x3f, 0xfd, 0xed, 0x3c, 0x75, 0x9d, 0x1f, 0x0f, 0x38, 0x54, 0x99, 0x48
]);
pub const SPEC_fbe5f9d266b8: BindingSpec = BindingSpec::new(
  ID_fbe5f9d266b8,
  BindingKind::Direct,
  ABI_fbe5f9d266b8,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_fbe5f9d266b8 {
  const SPEC: BindingSpec = SPEC_fbe5f9d266b8;
}

pub struct Binding_c3bccc407f94;
pub const ID_c3bccc407f94: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "SetTabIndexAndCallBack",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.SetTabIndexAndCallBack(System.Int32)"
);
pub const ABI_c3bccc407f94: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xac, 0x00, 0x37, 0xdb, 0xc1, 0x3e, 0x8d, 0xa1, 0xd9, 0xa4, 0x15, 0xcf, 0xc7, 0xdc, 0xf7, 0xe1, 0xa7, 0x84,
  0x62, 0x67, 0x37, 0x0e, 0x8b, 0x39, 0x28, 0x68, 0xec, 0x2f, 0x9b, 0xbe, 0xe8
]);
pub const SPEC_c3bccc407f94: BindingSpec = BindingSpec::new(
  ID_c3bccc407f94,
  BindingKind::Direct,
  ABI_c3bccc407f94,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_c3bccc407f94 {
  const SPEC: BindingSpec = SPEC_c3bccc407f94;
}

pub struct Binding_995e60a729ff;
pub const ID_995e60a729ff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.Setup(FFXIVClientStructs.FFXIV.Client.UI.TabController.NodeInfoContainer*)"
);
pub const ABI_995e60a729ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x19, 0x12, 0xb5, 0x31, 0x97, 0x88, 0xbc, 0xd9, 0xfe, 0xbd, 0xda, 0xff, 0x31, 0x70, 0x07, 0xd3, 0xab, 0x02,
  0x9f, 0xaf, 0xdf, 0x6e, 0xb2, 0xa4, 0x9f, 0x7f, 0xfe, 0x8c, 0x43, 0x36, 0x24
]);
pub const SPEC_995e60a729ff: BindingSpec = BindingSpec::new(
  ID_995e60a729ff,
  BindingKind::Direct,
  ABI_995e60a729ff,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_995e60a729ff {
  const SPEC: BindingSpec = SPEC_995e60a729ff;
}

pub struct Binding_c3d74895ed04;
pub const ID_c3d74895ed04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "TabController",
  "UpdateButtons",
  "M:FFXIVClientStructs.FFXIV.Client.UI.TabController.UpdateButtons"
);
pub const ABI_c3d74895ed04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xf3, 0xd8, 0x0c, 0x29, 0xa0, 0xd0, 0x2e, 0x82, 0x01, 0xab, 0xf7, 0xe7, 0x16, 0x01, 0x17, 0xb3, 0xa0, 0x21,
  0x23, 0xf8, 0x6c, 0xdf, 0xcd, 0x1c, 0x65, 0x7b, 0x75, 0x7a, 0xd6, 0x6e, 0xa8
]);
pub const SPEC_c3d74895ed04: BindingSpec = BindingSpec::new(
  ID_c3d74895ed04,
  BindingKind::Direct,
  ABI_c3d74895ed04,
  super::layouts_019::Layout_a4102164b10e
);
impl Binding for Binding_c3d74895ed04 {
  const SPEC: BindingSpec = SPEC_c3d74895ed04;
}

pub struct Binding_26066375e383;
pub const ID_26066375e383: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIClipboard",
  "OnClipboardDataChanged",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIClipboard.OnClipboardDataChanged"
);
pub const ABI_26066375e383: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x79, 0xb1, 0x15, 0xf6, 0x86, 0xea, 0x7d, 0x02, 0xbb, 0xbd, 0x5b, 0xdf, 0xd4, 0x94, 0x37, 0xc9, 0x89, 0xf0,
  0x05, 0xe6, 0x12, 0xe1, 0xa2, 0x9e, 0x2b, 0xab, 0xed, 0x0e, 0x85, 0x80, 0xa1
]);
pub const SPEC_26066375e383: BindingSpec = BindingSpec::new(
  ID_26066375e383,
  BindingKind::Direct,
  ABI_26066375e383,
  super::layouts_019::Layout_2f4b77df71c2
);
impl Binding for Binding_26066375e383 {
  const SPEC: BindingSpec = SPEC_26066375e383;
}

pub struct Binding_1f3a3aface02;
pub const ID_1f3a3aface02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIClipboard",
  "OnClipboardViewerChainChanged",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIClipboard.OnClipboardViewerChainChanged(System.IntPtr,System.IntPtr)"
);
pub const ABI_1f3a3aface02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xf0, 0xfe, 0x32, 0xd3, 0xe8, 0x57, 0x42, 0x26, 0xc3, 0x55, 0x65, 0xa1, 0x52, 0xfa, 0xa6, 0xc9, 0xf7, 0x51,
  0x09, 0xed, 0x7c, 0x32, 0x32, 0xed, 0x03, 0xed, 0x01, 0x0c, 0x11, 0xe6, 0x18
]);
pub const SPEC_1f3a3aface02: BindingSpec = BindingSpec::new(
  ID_1f3a3aface02,
  BindingKind::Direct,
  ABI_1f3a3aface02,
  super::layouts_019::Layout_2f4b77df71c2
);
impl Binding for Binding_1f3a3aface02 {
  const SPEC: BindingSpec = SPEC_1f3a3aface02;
}

pub struct Binding_f78e30ea9743;
pub const ID_f78e30ea9743: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIGlobals",
  "CanApplyGlamourPlates",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIGlobals.CanApplyGlamourPlates(System.Boolean)~System.Boolean"
);
pub const ABI_f78e30ea9743: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x18, 0xd5, 0x76, 0x25, 0xf1, 0x7a, 0x2e, 0x04, 0x16, 0x69, 0xc8, 0xd1, 0xa2, 0xa4, 0xf9, 0xf5, 0x6b, 0x9e,
  0xee, 0x6e, 0x53, 0xbf, 0xcb, 0x69, 0xae, 0x2a, 0x4e, 0x5d, 0x60, 0x19, 0x75
]);
pub const SPEC_f78e30ea9743: BindingSpec = BindingSpec::new(
  ID_f78e30ea9743,
  BindingKind::Direct,
  ABI_f78e30ea9743,
  super::layouts_020::Layout_25317ab480bc
);
impl Binding for Binding_f78e30ea9743 {
  const SPEC: BindingSpec = SPEC_f78e30ea9743;
}

pub struct Binding_2dcb0104454b;
pub const ID_2dcb0104454b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIGlobals",
  "GenerateEquippedItemsChecksum",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIGlobals.GenerateEquippedItemsChecksum~System.UInt32"
);
pub const ABI_2dcb0104454b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xb9, 0xc4, 0x36, 0x70, 0x3e, 0xa2, 0xa2, 0xe3, 0x5b, 0xae, 0xb1, 0x76, 0xfc, 0x9a, 0x37, 0x06, 0x43, 0x46,
  0x0f, 0xbc, 0x3c, 0xff, 0x44, 0x56, 0x96, 0xe2, 0x9a, 0xbb, 0x45, 0x04, 0xd8
]);
pub const SPEC_2dcb0104454b: BindingSpec = BindingSpec::new(
  ID_2dcb0104454b,
  BindingKind::Direct,
  ABI_2dcb0104454b,
  super::layouts_020::Layout_25317ab480bc
);
impl Binding for Binding_2dcb0104454b {
  const SPEC: BindingSpec = SPEC_2dcb0104454b;
}

pub struct Binding_4bf8f21a725f;
pub const ID_4bf8f21a725f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIGlobals",
  "GetUIConst",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIGlobals.GetUIConst(System.UInt32,System.Int32)~System.Int32"
);
pub const ABI_4bf8f21a725f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0x4d, 0xef, 0x02, 0x1a, 0xac, 0x5c, 0xcd, 0x38, 0x33, 0x2c, 0x2f, 0x64, 0x5b, 0x4d, 0x23, 0x09, 0xe2, 0xbb,
  0x8f, 0x91, 0x9c, 0x06, 0x78, 0xf0, 0x7a, 0x70, 0xe1, 0x3e, 0x43, 0x0a, 0x59
]);
pub const SPEC_4bf8f21a725f: BindingSpec = BindingSpec::new(
  ID_4bf8f21a725f,
  BindingKind::Direct,
  ABI_4bf8f21a725f,
  super::layouts_020::Layout_25317ab480bc
);
impl Binding for Binding_4bf8f21a725f {
  const SPEC: BindingSpec = SPEC_4bf8f21a725f;
}

pub struct Binding_61128154ec65;
pub const ID_61128154ec65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIGlobals",
  "IsExportedGatheringPointTimed",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIGlobals.IsExportedGatheringPointTimed(System.Byte)~System.Boolean"
);
pub const ABI_61128154ec65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0xf7, 0x85, 0x29, 0xb9, 0x70, 0x31, 0x56, 0xea, 0x85, 0x7b, 0x36, 0x70, 0x41, 0xf0, 0xbf, 0x72, 0xfe, 0x96,
  0xd8, 0x11, 0xc6, 0x91, 0x55, 0xfa, 0x42, 0x35, 0x00, 0x7b, 0xa4, 0x55, 0x9a
]);
pub const SPEC_61128154ec65: BindingSpec = BindingSpec::new(
  ID_61128154ec65,
  BindingKind::Direct,
  ABI_61128154ec65,
  super::layouts_020::Layout_25317ab480bc
);
impl Binding for Binding_61128154ec65 {
  const SPEC: BindingSpec = SPEC_61128154ec65;
}

pub struct Binding_e3b3a906bda5;
pub const ID_e3b3a906bda5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIGlobals",
  "PlaySoundEffect",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIGlobals.PlaySoundEffect(System.UInt32,FFXIVClientStructs.FFXIV.Client.Sound.SoundData**,FFXIVClientStructs.FFXIV.Client.Sound.SoundData**,System.Byte)"
);
pub const ABI_e3b3a906bda5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0xf8, 0xad, 0x3b, 0x1c, 0xa9, 0xf8, 0x6c, 0xb5, 0xd9, 0x13, 0xd4, 0x7b, 0x6f, 0xd3, 0xf9, 0x84, 0xa9, 0x85,
  0xff, 0x9d, 0x64, 0x11, 0x12, 0xe8, 0xa9, 0x51, 0xc1, 0x37, 0x70, 0x42, 0x2f
]);
pub const SPEC_e3b3a906bda5: BindingSpec = BindingSpec::new(
  ID_e3b3a906bda5,
  BindingKind::Direct,
  ABI_e3b3a906bda5,
  super::layouts_020::Layout_25317ab480bc
);
impl Binding for Binding_e3b3a906bda5 {
  const SPEC: BindingSpec = SPEC_e3b3a906bda5;
}

pub struct Binding_1f17aeaad5c4;
pub const ID_1f17aeaad5c4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIInputData",
  "FilterDragInputs",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIInputData.FilterDragInputs"
);
pub const ABI_1f17aeaad5c4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x3e, 0xef, 0x64, 0x90, 0x4b, 0x68, 0xd8, 0xb6, 0x46, 0xe1, 0x7b, 0x30, 0xa8, 0xfd, 0x51, 0xf3, 0xd8, 0x43,
  0xce, 0xff, 0x54, 0xb0, 0x95, 0xf5, 0xfd, 0x0a, 0x0a, 0x93, 0x1d, 0xb0, 0x4f
]);
pub const SPEC_1f17aeaad5c4: BindingSpec = BindingSpec::new(
  ID_1f17aeaad5c4,
  BindingKind::Direct,
  ABI_1f17aeaad5c4,
  super::layouts_020::Layout_e4952bf29122
);
impl Binding for Binding_1f17aeaad5c4 {
  const SPEC: BindingSpec = SPEC_1f17aeaad5c4;
}

pub struct Binding_ccaad929aa3d;
pub const ID_ccaad929aa3d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIInputData",
  "FilterGamepadInputs",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIInputData.FilterGamepadInputs"
);
pub const ABI_ccaad929aa3d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x36, 0x15, 0x85, 0xd0, 0xc6, 0xdb, 0xcd, 0x3a, 0x1f, 0x93, 0xd6, 0xc6, 0xea, 0x6f, 0x86, 0x43, 0x9a, 0x11,
  0x99, 0xdf, 0x4e, 0x3d, 0xa6, 0x52, 0x1d, 0x7c, 0x65, 0xf9, 0x86, 0x2c, 0x83
]);
pub const SPEC_ccaad929aa3d: BindingSpec = BindingSpec::new(
  ID_ccaad929aa3d,
  BindingKind::Direct,
  ABI_ccaad929aa3d,
  super::layouts_020::Layout_e4952bf29122
);
impl Binding for Binding_ccaad929aa3d {
  const SPEC: BindingSpec = SPEC_ccaad929aa3d;
}

pub struct Binding_2a804fe0f02c;
pub const ID_2a804fe0f02c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIInputModule",
  "DisablePadMouseMode",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIInputModule.DisablePadMouseMode(System.Boolean)"
);
pub const ABI_2a804fe0f02c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0x65, 0x70, 0xc9, 0x2c, 0x5f, 0xf1, 0x8f, 0x7c, 0x0f, 0x81, 0xff, 0x65, 0xe5, 0x74, 0xc9, 0x4e, 0x88, 0x54,
  0x88, 0x2c, 0x70, 0xe5, 0x34, 0xa4, 0x0d, 0x6a, 0xd0, 0x0f, 0xc7, 0xf1, 0x3c
]);
pub const SPEC_2a804fe0f02c: BindingSpec = BindingSpec::new(
  ID_2a804fe0f02c,
  BindingKind::Direct,
  ABI_2a804fe0f02c,
  super::layouts_020::Layout_ae2538dbee6a
);
impl Binding for Binding_2a804fe0f02c {
  const SPEC: BindingSpec = SPEC_2a804fe0f02c;
}

pub struct Binding_362828139042;
pub const ID_362828139042: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIInputModule",
  "HandleTargetingKeybinds",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIInputModule.HandleTargetingKeybinds"
);
pub const ABI_362828139042: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0xe9, 0x12, 0xef, 0xa9, 0x54, 0x18, 0xcc, 0xbd, 0x18, 0xac, 0x2a, 0x7d, 0xf8, 0x29, 0x35, 0x0a, 0x7b, 0x5a,
  0xa9, 0xee, 0x42, 0x3f, 0xc6, 0x48, 0x0c, 0x53, 0x23, 0xf7, 0x3a, 0x21, 0x8d
]);
pub const SPEC_362828139042: BindingSpec = BindingSpec::new(
  ID_362828139042,
  BindingKind::Direct,
  ABI_362828139042,
  super::layouts_020::Layout_ae2538dbee6a
);
impl Binding for Binding_362828139042 {
  const SPEC: BindingSpec = SPEC_362828139042;
}

pub struct Binding_c1febf5444ac;
pub const ID_c1febf5444ac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "AddAtkHistoryEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.AddAtkHistoryEntry(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32)"
);
pub const ABI_c1febf5444ac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x92, 0xe0, 0xd2, 0x38, 0x67, 0xba, 0xd0, 0x1e, 0x62, 0xd4, 0x2d, 0x1b, 0xfc, 0xe0, 0x43, 0xdc, 0x17, 0x7e,
  0x79, 0x7b, 0x7e, 0x0f, 0x3b, 0x96, 0xff, 0xbe, 0x29, 0xea, 0x96, 0x87, 0x06
]);
pub const SPEC_c1febf5444ac: BindingSpec = BindingSpec::new(
  ID_c1febf5444ac,
  BindingKind::Virtual,
  ABI_c1febf5444ac,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_c1febf5444ac {
  const SPEC: BindingSpec = SPEC_c1febf5444ac;
}

pub struct Binding_b7279d59648f;
pub const ID_b7279d59648f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "CancelDragDrop",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.CancelDragDrop(System.Boolean)"
);
pub const ABI_b7279d59648f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0xbb, 0x9e, 0xc5, 0xf9, 0x3e, 0xfc, 0x36, 0xed, 0x36, 0xfa, 0xda, 0x10, 0x0d, 0x83, 0x97, 0x95, 0xb0, 0xfc,
  0x70, 0x05, 0x85, 0x48, 0x0b, 0xe8, 0xdf, 0xcb, 0xbb, 0x5f, 0x39, 0xd3, 0xeb
]);
pub const SPEC_b7279d59648f: BindingSpec = BindingSpec::new(
  ID_b7279d59648f,
  BindingKind::Virtual,
  ABI_b7279d59648f,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_b7279d59648f {
  const SPEC: BindingSpec = SPEC_b7279d59648f;
}

pub struct Binding_233f6f96bcf0;
pub const ID_233f6f96bcf0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "UIModuleInterface",
  "ClearAtkHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.UIModuleInterface.ClearAtkHistory(System.Int32)"
);
pub const ABI_233f6f96bcf0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0xc8, 0x29, 0x75, 0x28, 0x76, 0xb4, 0xe4, 0x7e, 0x56, 0x02, 0x58, 0x74, 0x72, 0xf1, 0xa7, 0x87, 0xe2, 0x55,
  0x7c, 0x87, 0x90, 0xaf, 0x2a, 0x54, 0x74, 0x5e, 0x01, 0x4a, 0xb0, 0x3f, 0x4c
]);
pub const SPEC_233f6f96bcf0: BindingSpec = BindingSpec::new(
  ID_233f6f96bcf0,
  BindingKind::Virtual,
  ABI_233f6f96bcf0,
  super::layouts_020::Layout_4ec95d60556a
);
impl Binding for Binding_233f6f96bcf0 {
  const SPEC: BindingSpec = SPEC_233f6f96bcf0;
}
