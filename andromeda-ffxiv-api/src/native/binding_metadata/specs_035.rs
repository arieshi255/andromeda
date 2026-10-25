#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_0f79162792ca;
pub const ID_0f79162792ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_IsCharacterDataOutdated",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_IsCharacterDataOutdated(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,System.Boolean)~System.Boolean"
);
pub const ABI_0f79162792ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xce, 0x9a, 0x45, 0x0f, 0xfa, 0xaf, 0x04, 0x12, 0x3a, 0x14, 0xc8, 0x8e, 0x03, 0x98, 0xc2, 0xde, 0x55, 0xd1,
  0x4b, 0x91, 0xd2, 0x8d, 0x7e, 0x4d, 0x9d, 0x4b, 0xd8, 0xff, 0x75, 0xfa, 0x96
]);
pub const SPEC_0f79162792ca: BindingSpec = BindingSpec::new(
  ID_0f79162792ca,
  BindingKind::Direct,
  ABI_0f79162792ca,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_0f79162792ca {
  const SPEC: BindingSpec = SPEC_0f79162792ca;
}

pub struct Binding_e82661c73131;
pub const ID_e82661c73131: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "BannerModuleEntry_IsCurrentCharaCardBannerOutdated",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.BannerModuleEntry_IsCurrentCharaCardBannerOutdated(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*,System.Boolean)~System.Boolean"
);
pub const ABI_e82661c73131: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x1a, 0x22, 0xed, 0xbd, 0x25, 0x17, 0xc4, 0xfc, 0xb4, 0xb5, 0x54, 0x52, 0xd1, 0x36, 0x40, 0x31, 0xc5, 0x0c,
  0xa2, 0xd5, 0x35, 0x9b, 0x39, 0x82, 0x8e, 0x5a, 0x6b, 0xa3, 0x98, 0x0e, 0x54
]);
pub const SPEC_e82661c73131: BindingSpec = BindingSpec::new(
  ID_e82661c73131,
  BindingKind::Direct,
  ABI_e82661c73131,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_e82661c73131 {
  const SPEC: BindingSpec = SPEC_e82661c73131;
}

pub struct Binding_5e7ead2097e4;
pub const ID_5e7ead2097e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "CharaCardData_ApplyCharaViewCharacterData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.CharaCardData_ApplyCharaViewCharacterData(FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCardData*,FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData*)"
);
pub const ABI_5e7ead2097e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x31, 0x84, 0xcc, 0x5f, 0xb4, 0x9f, 0x28, 0xe7, 0x88, 0x70, 0xff, 0x0e, 0x0e, 0x5b, 0x1e, 0xf4, 0x1b, 0xc6,
  0x66, 0xf9, 0x83, 0x13, 0x5d, 0xce, 0xa8, 0xf4, 0x54, 0x1d, 0xde, 0x7a, 0x85
]);
pub const SPEC_5e7ead2097e4: BindingSpec = BindingSpec::new(
  ID_5e7ead2097e4,
  BindingKind::Direct,
  ABI_5e7ead2097e4,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_5e7ead2097e4 {
  const SPEC: BindingSpec = SPEC_5e7ead2097e4;
}

pub struct Binding_33dbf2064292;
pub const ID_33dbf2064292: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "CharaCardData_ApplyCharaViewCharacterDataAndBannerModuleEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.CharaCardData_ApplyCharaViewCharacterDataAndBannerModuleEntry(FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCardData*,FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData*,FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*)"
);
pub const ABI_33dbf2064292: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x88, 0xc8, 0x3e, 0xb8, 0x78, 0x13, 0x44, 0xfb, 0x8b, 0x94, 0xe1, 0xd1, 0xf9, 0x35, 0xdb, 0xf3, 0x9d, 0xdd,
  0x70, 0xf0, 0x1d, 0x4c, 0x1a, 0xf5, 0xf2, 0xd4, 0x45, 0x89, 0x44, 0x10, 0x25
]);
pub const SPEC_33dbf2064292: BindingSpec = BindingSpec::new(
  ID_33dbf2064292,
  BindingKind::Direct,
  ABI_33dbf2064292,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_33dbf2064292 {
  const SPEC: BindingSpec = SPEC_33dbf2064292;
}

pub struct Binding_506aa5a0a758;
pub const ID_506aa5a0a758: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "CharaViewCharacterData_ApplyCharaCardData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.CharaViewCharacterData_ApplyCharaCardData(FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData*,FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCardData*)"
);
pub const ABI_506aa5a0a758: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x03, 0xd9, 0xa5, 0x0c, 0x6f, 0xaf, 0xa0, 0x0a, 0x5e, 0x4f, 0x35, 0x44, 0x06, 0x9e, 0x66, 0x83, 0x56, 0x4a,
  0xbf, 0x55, 0xb0, 0x06, 0x90, 0x34, 0xa2, 0xf0, 0xcd, 0xdd, 0x15, 0xf1, 0x51
]);
pub const SPEC_506aa5a0a758: BindingSpec = BindingSpec::new(
  ID_506aa5a0a758,
  BindingKind::Direct,
  ABI_506aa5a0a758,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_506aa5a0a758 {
  const SPEC: BindingSpec = SPEC_506aa5a0a758;
}

pub struct Binding_a96b17e7dde8;
pub const ID_a96b17e7dde8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "ExportedPortraitData_ApplyBannerModuleEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.ExportedPortraitData_ApplyBannerModuleEntry(FFXIVClientStructs.FFXIV.Client.UI.Misc.ExportedPortraitData*,FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*)"
);
pub const ABI_a96b17e7dde8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xa8, 0x3b, 0x52, 0x40, 0x46, 0xb7, 0x7e, 0xaf, 0x78, 0x5e, 0x48, 0xae, 0xbc, 0x30, 0xf9, 0x0c, 0x0a, 0x92,
  0x22, 0xba, 0x97, 0x87, 0x64, 0x99, 0xec, 0xd4, 0x6d, 0xd9, 0x98, 0xa1, 0xf7
]);
pub const SPEC_a96b17e7dde8: BindingSpec = BindingSpec::new(
  ID_a96b17e7dde8,
  BindingKind::Direct,
  ABI_a96b17e7dde8,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_a96b17e7dde8 {
  const SPEC: BindingSpec = SPEC_a96b17e7dde8;
}

pub struct Binding_a175801c9407;
pub const ID_a175801c9407: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "HasCharaCardCreated",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.HasCharaCardCreated~System.Boolean"
);
pub const ABI_a175801c9407: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x06, 0x5d, 0xb1, 0x7c, 0x01, 0xd2, 0x0d, 0x4a, 0xb0, 0xec, 0x3a, 0xbd, 0xca, 0x4a, 0xa0, 0x18, 0xcc, 0x0f,
  0x9f, 0x1e, 0x16, 0xba, 0xa5, 0x37, 0x98, 0x5e, 0x88, 0x76, 0x1f, 0x29, 0x51
]);
pub const SPEC_a175801c9407: BindingSpec = BindingSpec::new(
  ID_a175801c9407,
  BindingKind::Direct,
  ABI_a175801c9407,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_a175801c9407 {
  const SPEC: BindingSpec = SPEC_a175801c9407;
}

pub struct Binding_cdb03fbe3fa4;
pub const ID_cdb03fbe3fa4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "HasCurrentBannerData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.HasCurrentBannerData~System.Boolean"
);
pub const ABI_cdb03fbe3fa4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xf4, 0xad, 0x64, 0x1a, 0x6a, 0x0c, 0xd2, 0x71, 0x2f, 0x24, 0x14, 0xb6, 0x81, 0xd1, 0x14, 0x7a, 0x06, 0x06,
  0x9f, 0x31, 0x2b, 0x3b, 0xea, 0xb0, 0x4c, 0x06, 0x55, 0xa4, 0xfe, 0xf8, 0xdd
]);
pub const SPEC_cdb03fbe3fa4: BindingSpec = BindingSpec::new(
  ID_cdb03fbe3fa4,
  BindingKind::Direct,
  ABI_cdb03fbe3fa4,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_cdb03fbe3fa4 {
  const SPEC: BindingSpec = SPEC_cdb03fbe3fa4;
}

pub struct Binding_ed70a233e0bf;
pub const ID_ed70a233e0bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "HasCurrentCharaCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.HasCurrentCharaCard~System.Boolean"
);
pub const ABI_ed70a233e0bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x35, 0x6b, 0x56, 0x2b, 0x66, 0x92, 0xb3, 0x83, 0xe5, 0x43, 0x73, 0x3c, 0xa5, 0x7b, 0x2c, 0xeb, 0x64, 0x6c,
  0x9f, 0x47, 0x7e, 0xe5, 0x74, 0xe6, 0x7a, 0x8f, 0x96, 0x9f, 0x5d, 0x5b, 0x33
]);
pub const SPEC_ed70a233e0bf: BindingSpec = BindingSpec::new(
  ID_ed70a233e0bf,
  BindingKind::Direct,
  ABI_ed70a233e0bf,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_ed70a233e0bf {
  const SPEC: BindingSpec = SPEC_ed70a233e0bf;
}

pub struct Binding_f77fb3525c66;
pub const ID_f77fb3525c66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "RequestCurrentBannerData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.RequestCurrentBannerData"
);
pub const ABI_f77fb3525c66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x3a, 0x90, 0x22, 0x33, 0x16, 0xe4, 0xf9, 0xf6, 0xb0, 0xd8, 0x39, 0x52, 0xbb, 0x72, 0x92, 0xbe, 0xa9, 0x23,
  0x1c, 0x7e, 0x2f, 0x20, 0x69, 0x1e, 0x77, 0xf6, 0x55, 0x00, 0x34, 0xaf, 0x3b
]);
pub const SPEC_f77fb3525c66: BindingSpec = BindingSpec::new(
  ID_f77fb3525c66,
  BindingKind::Direct,
  ABI_f77fb3525c66,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_f77fb3525c66 {
  const SPEC: BindingSpec = SPEC_f77fb3525c66;
}

pub struct Binding_440fcc4434b7;
pub const ID_440fcc4434b7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "RequestCurrentCharaCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.RequestCurrentCharaCard"
);
pub const ABI_440fcc4434b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0xe1, 0xbe, 0xb2, 0xb1, 0xab, 0x68, 0xeb, 0x31, 0x53, 0x9c, 0x6c, 0x42, 0xda, 0x92, 0x35, 0x91, 0x60, 0x23,
  0x25, 0xa0, 0x64, 0xf8, 0xaa, 0x07, 0xb9, 0xb2, 0x77, 0xff, 0xd1, 0x15, 0xab
]);
pub const SPEC_440fcc4434b7: BindingSpec = BindingSpec::new(
  ID_440fcc4434b7,
  BindingKind::Direct,
  ABI_440fcc4434b7,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_440fcc4434b7 {
  const SPEC: BindingSpec = SPEC_440fcc4434b7;
}

pub struct Binding_10df0074cd47;
pub const ID_10df0074cd47: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerHelper",
  "SendBannerData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerHelper.SendBannerData(FFXIVClientStructs.FFXIV.Client.Game.UI.BannerData*)~System.Boolean"
);
pub const ABI_10df0074cd47: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x45, 0xc3, 0xf3, 0xbc, 0xc9, 0xc7, 0x1e, 0xff, 0x7d, 0x95, 0xd9, 0xd7, 0x50, 0x57, 0xd8, 0x80, 0x46, 0x5c,
  0xac, 0x22, 0x18, 0xb2, 0xf5, 0x5f, 0xba, 0x1d, 0x5e, 0x66, 0x74, 0x4c, 0xcf
]);
pub const SPEC_10df0074cd47: BindingSpec = BindingSpec::new(
  ID_10df0074cd47,
  BindingKind::Direct,
  ABI_10df0074cd47,
  super::layouts_018::Layout_083f05620da7
);
impl Binding for Binding_10df0074cd47 {
  const SPEC: BindingSpec = SPEC_10df0074cd47;
}

pub struct Binding_3b6e3e2c4953;
pub const ID_3b6e3e2c4953: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModule",
  "CreateBanner",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule.CreateBanner~FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*"
);
pub const ABI_3b6e3e2c4953: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0xa9, 0x19, 0xe0, 0x7d, 0x8e, 0x6d, 0xe0, 0xf0, 0x20, 0xf1, 0xf6, 0xc6, 0x7b, 0x6f, 0x8d, 0x6c, 0xd7, 0xbb,
  0x8d, 0xc4, 0x58, 0x51, 0xd2, 0x90, 0x39, 0x70, 0xf2, 0xea, 0x09, 0x18, 0x52
]);
pub const SPEC_3b6e3e2c4953: BindingSpec = BindingSpec::new(
  ID_3b6e3e2c4953,
  BindingKind::Direct,
  ABI_3b6e3e2c4953,
  super::layouts_018::Layout_a67d1563fda5
);
impl Binding for Binding_3b6e3e2c4953 {
  const SPEC: BindingSpec = SPEC_3b6e3e2c4953;
}

pub struct Binding_1676dc230ea5;
pub const ID_1676dc230ea5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModule",
  "DeleteBanner",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule.DeleteBanner(System.Int32)~System.Boolean"
);
pub const ABI_1676dc230ea5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0xa7, 0x76, 0x21, 0x13, 0xda, 0x78, 0xdd, 0xb1, 0x29, 0xec, 0x66, 0x1a, 0x54, 0x05, 0x35, 0xed, 0x24, 0x6c,
  0x9a, 0x78, 0x63, 0x95, 0xb2, 0x64, 0xca, 0x1e, 0x86, 0x32, 0x68, 0x5c, 0x66
]);
pub const SPEC_1676dc230ea5: BindingSpec = BindingSpec::new(
  ID_1676dc230ea5,
  BindingKind::Direct,
  ABI_1676dc230ea5,
  super::layouts_018::Layout_a67d1563fda5
);
impl Binding for Binding_1676dc230ea5 {
  const SPEC: BindingSpec = SPEC_1676dc230ea5;
}

pub struct Binding_c051529192ad;
pub const ID_c051529192ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModule",
  "GetBannerById",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule.GetBannerById(System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*"
);
pub const ABI_c051529192ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0xb5, 0x45, 0x12, 0xd0, 0x8e, 0xd3, 0xe1, 0x1e, 0x51, 0x93, 0x62, 0xbd, 0x87, 0xa5, 0xcf, 0xcd, 0x81, 0x83,
  0xa3, 0x48, 0x8a, 0xd8, 0x01, 0xc3, 0xe8, 0x19, 0xf9, 0x91, 0xe8, 0x18, 0x4d
]);
pub const SPEC_c051529192ad: BindingSpec = BindingSpec::new(
  ID_c051529192ad,
  BindingKind::Direct,
  ABI_c051529192ad,
  super::layouts_018::Layout_a67d1563fda5
);
impl Binding for Binding_c051529192ad {
  const SPEC: BindingSpec = SPEC_c051529192ad;
}

pub struct Binding_9e4f1bb770b5;
pub const ID_9e4f1bb770b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModule",
  "GetBannerIdByBannerIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule.GetBannerIdByBannerIndex(System.Int32)~System.Int32"
);
pub const ABI_9e4f1bb770b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x6c, 0xa2, 0xdb, 0x9e, 0x66, 0xc0, 0xed, 0xe7, 0x45, 0x56, 0x93, 0x57, 0x30, 0x83, 0x1a, 0x39, 0x31, 0x66,
  0xc9, 0xab, 0xaf, 0xe9, 0x17, 0x1f, 0xee, 0x39, 0xeb, 0xa3, 0xbd, 0xef, 0x6b
]);
pub const SPEC_9e4f1bb770b5: BindingSpec = BindingSpec::new(
  ID_9e4f1bb770b5,
  BindingKind::Direct,
  ABI_9e4f1bb770b5,
  super::layouts_018::Layout_a67d1563fda5
);
impl Binding for Binding_9e4f1bb770b5 {
  const SPEC: BindingSpec = SPEC_9e4f1bb770b5;
}

pub struct Binding_7936dc783f09;
pub const ID_7936dc783f09: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModule",
  "GetNextId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModule.GetNextId~System.Int32"
);
pub const ABI_7936dc783f09: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x88, 0xb9, 0x4f, 0x21, 0xd5, 0xf6, 0x97, 0x0a, 0xe6, 0x9e, 0x6f, 0xf4, 0x85, 0x24, 0x9e, 0xb2, 0x7b, 0xda,
  0x5b, 0xbe, 0xfe, 0x3c, 0x07, 0x74, 0x02, 0x83, 0x89, 0xea, 0xd2, 0xcd, 0x2c
]);
pub const SPEC_7936dc783f09: BindingSpec = BindingSpec::new(
  ID_7936dc783f09,
  BindingKind::Direct,
  ABI_7936dc783f09,
  super::layouts_018::Layout_a67d1563fda5
);
impl Binding for Binding_7936dc783f09 {
  const SPEC: BindingSpec = SPEC_7936dc783f09;
}

pub struct Binding_9bf6579ba9d5;
pub const ID_9bf6579ba9d5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "BannerModuleEntry",
  "EqualTo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry.EqualTo(FFXIVClientStructs.FFXIV.Client.UI.Misc.BannerModuleEntry*)~System.Boolean"
);
pub const ABI_9bf6579ba9d5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x78, 0x83, 0xc7, 0x12, 0xbd, 0xae, 0xda, 0x53, 0x29, 0x66, 0x1a, 0x56, 0x42, 0x66, 0x7b, 0xca, 0x58, 0xce,
  0x23, 0x09, 0xab, 0xba, 0x63, 0xb1, 0xb6, 0x75, 0xb4, 0xee, 0xf1, 0x9c, 0xa4
]);
pub const SPEC_9bf6579ba9d5: BindingSpec = BindingSpec::new(
  ID_9bf6579ba9d5,
  BindingKind::Direct,
  ABI_9bf6579ba9d5,
  super::layouts_018::Layout_64a094a1a228
);
impl Binding for Binding_9bf6579ba9d5 {
  const SPEC: BindingSpec = SPEC_9bf6579ba9d5;
}

pub struct Binding_ddfec8800118;
pub const ID_ddfec8800118: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CatalogSearchBookmarkModule",
  "AddToWishlist",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CatalogSearchBookmarkModule.AddToWishlist(System.UInt32)~System.Boolean"
);
pub const ABI_ddfec8800118: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x9c, 0xc1, 0x68, 0x53, 0x99, 0x3f, 0x80, 0x49, 0x31, 0x84, 0x92, 0x70, 0xc0, 0x4a, 0x1d, 0xff, 0xea, 0xe1,
  0x36, 0x2c, 0xa7, 0x1c, 0x1c, 0xc1, 0x06, 0x7b, 0x5d, 0x1d, 0xc6, 0x0a, 0x53
]);
pub const SPEC_ddfec8800118: BindingSpec = BindingSpec::new(
  ID_ddfec8800118,
  BindingKind::Direct,
  ABI_ddfec8800118,
  super::layouts_018::Layout_67971ea8170c
);
impl Binding for Binding_ddfec8800118 {
  const SPEC: BindingSpec = SPEC_ddfec8800118;
}

pub struct Binding_46fcde669ee7;
pub const ID_46fcde669ee7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CatalogSearchBookmarkModule",
  "RemoveFromWishlist",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CatalogSearchBookmarkModule.RemoveFromWishlist(System.UInt32)"
);
pub const ABI_46fcde669ee7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x15, 0x83, 0x1d, 0xdb, 0x14, 0x01, 0xeb, 0xf2, 0x78, 0xd4, 0xc7, 0x8b, 0x53, 0xc9, 0x44, 0x01, 0xcc, 0x75,
  0xe3, 0x30, 0x28, 0x6b, 0x7d, 0x91, 0xb8, 0xbb, 0x9c, 0xfc, 0x47, 0x96, 0xe7
]);
pub const SPEC_46fcde669ee7: BindingSpec = BindingSpec::new(
  ID_46fcde669ee7,
  BindingKind::Direct,
  ABI_46fcde669ee7,
  super::layouts_018::Layout_67971ea8170c
);
impl Binding for Binding_46fcde669ee7 {
  const SPEC: BindingSpec = SPEC_46fcde669ee7;
}

pub struct Binding_b533b4384b58;
pub const ID_b533b4384b58: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Ctor~FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView*"
);
pub const ABI_b533b4384b58: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0xe9, 0x45, 0xdb, 0x73, 0xc7, 0x7e, 0xc9, 0x47, 0xbf, 0x2e, 0xfb, 0x7b, 0xea, 0x67, 0x2c, 0x58, 0x90, 0x8e,
  0xaa, 0xac, 0x13, 0x47, 0xa5, 0x74, 0xcb, 0x7f, 0xf5, 0xdb, 0x14, 0x26, 0xe5
]);
pub const SPEC_b533b4384b58: BindingSpec = BindingSpec::new(
  ID_b533b4384b58,
  BindingKind::Direct,
  ABI_b533b4384b58,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_b533b4384b58 {
  const SPEC: BindingSpec = SPEC_b533b4384b58;
}

pub struct Binding_42c207e1c904;
pub const ID_42c207e1c904: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView*"
);
pub const ABI_42c207e1c904: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0xa8, 0xa5, 0xc0, 0x79, 0xb3, 0x5e, 0x88, 0x0e, 0x7e, 0x1e, 0x20, 0xaa, 0x80, 0x30, 0xdf, 0x1b, 0x12, 0x7f,
  0x68, 0xcd, 0x56, 0xe7, 0x87, 0x09, 0x0a, 0xdd, 0x2a, 0x62, 0x39, 0xa0, 0x96
]);
pub const SPEC_42c207e1c904: BindingSpec = BindingSpec::new(
  ID_42c207e1c904,
  BindingKind::Virtual,
  ABI_42c207e1c904,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_42c207e1c904 {
  const SPEC: BindingSpec = SPEC_42c207e1c904;
}

pub struct Binding_0ad8902f3fae;
pub const ID_0ad8902f3fae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "GetCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.GetCharacter~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_0ad8902f3fae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0xba, 0x31, 0x2a, 0xb5, 0xfd, 0xad, 0xc6, 0x1f, 0xf4, 0xd6, 0x64, 0x5e, 0xc0, 0xd7, 0xa7, 0x83, 0x7a, 0x95,
  0xbc, 0x3b, 0xad, 0xdb, 0x44, 0xf9, 0x90, 0x63, 0x5d, 0x7b, 0xe3, 0x4a, 0x85
]);
pub const SPEC_0ad8902f3fae: BindingSpec = BindingSpec::new(
  ID_0ad8902f3fae,
  BindingKind::Direct,
  ABI_0ad8902f3fae,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_0ad8902f3fae {
  const SPEC: BindingSpec = SPEC_0ad8902f3fae;
}

pub struct Binding_827b74cc7af6;
pub const ID_827b74cc7af6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Initialize(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*,System.UInt32,System.IntPtr)"
);
pub const ABI_827b74cc7af6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xa1, 0x79, 0xc8, 0x1c, 0x6b, 0x8d, 0x0b, 0xcb, 0x12, 0x0b, 0xcf, 0xfd, 0x8d, 0xe1, 0xa2, 0xc2, 0xcb, 0x1d,
  0x10, 0x75, 0x23, 0xee, 0x9d, 0xe8, 0x5a, 0x73, 0xea, 0xa1, 0x7c, 0x25, 0xc5
]);
pub const SPEC_827b74cc7af6: BindingSpec = BindingSpec::new(
  ID_827b74cc7af6,
  BindingKind::Virtual,
  ABI_827b74cc7af6,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_827b74cc7af6 {
  const SPEC: BindingSpec = SPEC_827b74cc7af6;
}

pub struct Binding_cb0f9767aa97;
pub const ID_cb0f9767aa97: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "OnReady",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.OnReady"
);
pub const ABI_cb0f9767aa97: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xfd, 0x33, 0x3e, 0xc6, 0xd9, 0x9a, 0xfe, 0xfa, 0x95, 0x1a, 0xaa, 0x77, 0xcd, 0x3c, 0x0c, 0x6d, 0x3c, 0x2f,
  0x96, 0x8f, 0xdc, 0xe2, 0x5d, 0xc1, 0xa1, 0x6d, 0x7e, 0xde, 0x66, 0x3e, 0x22
]);
pub const SPEC_cb0f9767aa97: BindingSpec = BindingSpec::new(
  ID_cb0f9767aa97,
  BindingKind::Virtual,
  ABI_cb0f9767aa97,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_cb0f9767aa97 {
  const SPEC: BindingSpec = SPEC_cb0f9767aa97;
}

pub struct Binding_418801983545;
pub const ID_418801983545: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Release",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Release"
);
pub const ABI_418801983545: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xeb, 0xb2, 0x83, 0xe6, 0x7c, 0xa1, 0xc0, 0x36, 0x71, 0x39, 0xbe, 0x7b, 0x1a, 0xc5, 0xb8, 0xaa, 0xd5, 0xaf,
  0xd1, 0x18, 0x40, 0x1c, 0x56, 0xb1, 0xda, 0x59, 0x51, 0xba, 0x34, 0x36, 0x45
]);
pub const SPEC_418801983545: BindingSpec = BindingSpec::new(
  ID_418801983545,
  BindingKind::Virtual,
  ABI_418801983545,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_418801983545 {
  const SPEC: BindingSpec = SPEC_418801983545;
}

pub struct Binding_29ab7c617098;
pub const ID_29ab7c617098: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Render",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Render(System.UInt32)"
);
pub const ABI_29ab7c617098: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x33, 0x79, 0x15, 0x1a, 0x91, 0xed, 0x2e, 0xef, 0xb3, 0xbb, 0x61, 0x32, 0xf1, 0xf0, 0xf9, 0xd4, 0x67, 0xb6,
  0x2a, 0x87, 0x98, 0x54, 0xb2, 0x3f, 0xc5, 0x88, 0xde, 0xdc, 0x7b, 0xda, 0x6b
]);
pub const SPEC_29ab7c617098: BindingSpec = BindingSpec::new(
  ID_29ab7c617098,
  BindingKind::Direct,
  ABI_29ab7c617098,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_29ab7c617098 {
  const SPEC: BindingSpec = SPEC_29ab7c617098;
}

pub struct Binding_f7cb867b3aa3;
pub const ID_f7cb867b3aa3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "ResetPositions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.ResetPositions"
);
pub const ABI_f7cb867b3aa3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0xf3, 0x42, 0x82, 0x4e, 0xd4, 0x1b, 0xc8, 0x32, 0x00, 0xbb, 0x76, 0x01, 0xaa, 0xc0, 0x3d, 0x2b, 0x5f, 0x92,
  0xe4, 0xe3, 0x88, 0x5f, 0x0a, 0x1b, 0xf6, 0x6b, 0xda, 0xf4, 0xfc, 0x5f, 0x73
]);
pub const SPEC_f7cb867b3aa3: BindingSpec = BindingSpec::new(
  ID_f7cb867b3aa3,
  BindingKind::Virtual,
  ABI_f7cb867b3aa3,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_f7cb867b3aa3 {
  const SPEC: BindingSpec = SPEC_f7cb867b3aa3;
}

pub struct Binding_9360ba92db92;
pub const ID_9360ba92db92: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "SetCameraDistance",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.SetCameraDistance(System.Single)"
);
pub const ABI_9360ba92db92: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xf5, 0xa8, 0x1b, 0x4d, 0x9f, 0x2f, 0x27, 0xff, 0x9a, 0x8f, 0xd0, 0x43, 0x64, 0x5a, 0xf3, 0x35, 0x9e, 0xfe,
  0x40, 0x9d, 0x1a, 0x9f, 0x05, 0xf6, 0x1e, 0x0a, 0x3e, 0x9c, 0x98, 0x07, 0x51
]);
pub const SPEC_9360ba92db92: BindingSpec = BindingSpec::new(
  ID_9360ba92db92,
  BindingKind::Virtual,
  ABI_9360ba92db92,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_9360ba92db92 {
  const SPEC: BindingSpec = SPEC_9360ba92db92;
}

pub struct Binding_4d486bb302e4;
pub const ID_4d486bb302e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "SetCameraXAndY",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.SetCameraXAndY(System.Single,System.Single)"
);
pub const ABI_4d486bb302e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0xcf, 0x23, 0x34, 0x8d, 0x1a, 0x24, 0xe3, 0x29, 0xfe, 0x4d, 0xb6, 0x96, 0xb7, 0x8e, 0x86, 0xc7, 0x29, 0x98,
  0xa3, 0xbd, 0x9e, 0x95, 0xa2, 0xc1, 0x5a, 0x99, 0xe7, 0x4b, 0x2e, 0x47, 0x5d
]);
pub const SPEC_4d486bb302e4: BindingSpec = BindingSpec::new(
  ID_4d486bb302e4,
  BindingKind::Virtual,
  ABI_4d486bb302e4,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_4d486bb302e4 {
  const SPEC: BindingSpec = SPEC_4d486bb302e4;
}

pub struct Binding_53d86cd56cf0;
pub const ID_53d86cd56cf0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "SetCameraYawAndPitch",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.SetCameraYawAndPitch(System.Single,System.Single)"
);
pub const ABI_53d86cd56cf0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x12, 0x59, 0x27, 0xb2, 0x9d, 0x8e, 0xb1, 0x3c, 0x7b, 0x25, 0x90, 0xc1, 0x1b, 0xf7, 0x0a, 0x84, 0x0b, 0x35,
  0x7f, 0xf1, 0x4d, 0x2d, 0x85, 0x53, 0x8e, 0x87, 0x81, 0xc8, 0xd2, 0x67, 0xa7
]);
pub const SPEC_53d86cd56cf0: BindingSpec = BindingSpec::new(
  ID_53d86cd56cf0,
  BindingKind::Virtual,
  ABI_53d86cd56cf0,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_53d86cd56cf0 {
  const SPEC: BindingSpec = SPEC_53d86cd56cf0;
}

pub struct Binding_079474628d9e;
pub const ID_079474628d9e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "SetItemSlotData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.SetItemSlotData(System.Byte,System.UInt32,System.Byte,System.Byte,System.UInt32,System.Boolean)"
);
pub const ABI_079474628d9e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x63, 0xe7, 0xa5, 0x02, 0xb0, 0xd0, 0x06, 0x79, 0x4b, 0x24, 0xcc, 0x56, 0x55, 0x6f, 0x8e, 0x6d, 0x32, 0xf5,
  0x5b, 0x2f, 0xa8, 0xf2, 0x58, 0x89, 0x89, 0x68, 0x63, 0x3f, 0x7c, 0x64, 0x21
]);
pub const SPEC_079474628d9e: BindingSpec = BindingSpec::new(
  ID_079474628d9e,
  BindingKind::Direct,
  ABI_079474628d9e,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_079474628d9e {
  const SPEC: BindingSpec = SPEC_079474628d9e;
}

pub struct Binding_32034b42d8ec;
pub const ID_32034b42d8ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "SetModelData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.SetModelData(FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewModelData*)"
);
pub const ABI_32034b42d8ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xfa, 0x6a, 0x5d, 0x37, 0xcb, 0x89, 0xdb, 0x8d, 0xd4, 0xb5, 0xd8, 0xa0, 0x99, 0x04, 0x79, 0x0a, 0xc9, 0xf3,
  0x0f, 0x88, 0x4f, 0x9d, 0xb2, 0xe6, 0xd5, 0x57, 0xcf, 0xb1, 0x02, 0x85, 0x7d
]);
pub const SPEC_32034b42d8ec: BindingSpec = BindingSpec::new(
  ID_32034b42d8ec,
  BindingKind::Direct,
  ABI_32034b42d8ec,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_32034b42d8ec {
  const SPEC: BindingSpec = SPEC_32034b42d8ec;
}

pub struct Binding_182d36831229;
pub const ID_182d36831229: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "ToggleDrawWeapon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.ToggleDrawWeapon(System.Boolean)"
);
pub const ABI_182d36831229: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xdb, 0x72, 0x20, 0x37, 0xcd, 0x95, 0x9e, 0xe5, 0x7a, 0xc2, 0x96, 0xe3, 0x0b, 0x1f, 0xef, 0x15, 0x18, 0x27,
  0x1c, 0xba, 0x14, 0x16, 0x45, 0x86, 0xb6, 0xc9, 0x23, 0x75, 0x52, 0xe7, 0x9e
]);
pub const SPEC_182d36831229: BindingSpec = BindingSpec::new(
  ID_182d36831229,
  BindingKind::Direct,
  ABI_182d36831229,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_182d36831229 {
  const SPEC: BindingSpec = SPEC_182d36831229;
}

pub struct Binding_d018ed6d5299;
pub const ID_d018ed6d5299: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "UnequipGear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.UnequipGear(System.Boolean,System.Boolean)"
);
pub const ABI_d018ed6d5299: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x5d, 0x17, 0xaf, 0x8a, 0xd9, 0x4a, 0xc4, 0x3f, 0x4d, 0xfe, 0xb8, 0x1e, 0x7d, 0x81, 0x37, 0xca, 0x50, 0x23,
  0x91, 0x17, 0xb4, 0xef, 0xc4, 0x9a, 0x47, 0xb6, 0x39, 0xc2, 0xe0, 0xa6, 0x9e
]);
pub const SPEC_d018ed6d5299: BindingSpec = BindingSpec::new(
  ID_d018ed6d5299,
  BindingKind::Direct,
  ABI_d018ed6d5299,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_d018ed6d5299 {
  const SPEC: BindingSpec = SPEC_d018ed6d5299;
}

pub struct Binding_40242c15c8b0;
pub const ID_40242c15c8b0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaView",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaView.Update(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)"
);
pub const ABI_40242c15c8b0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0x1e, 0x38, 0x19, 0xce, 0xc9, 0x45, 0x80, 0xce, 0xdc, 0x56, 0x9e, 0x70, 0x65, 0xc4, 0xa7, 0xea, 0xab, 0x5e,
  0x07, 0xb8, 0xc0, 0x38, 0x06, 0xf3, 0xc4, 0x65, 0x39, 0xaf, 0x5c, 0x51, 0x69
]);
pub const SPEC_40242c15c8b0: BindingSpec = BindingSpec::new(
  ID_40242c15c8b0,
  BindingKind::Virtual,
  ABI_40242c15c8b0,
  super::layouts_018::Layout_58016313e4f9
);
impl Binding for Binding_40242c15c8b0 {
  const SPEC: BindingSpec = SPEC_40242c15c8b0;
}

pub struct Binding_7256fabb812e;
pub const ID_7256fabb812e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewCharacterData",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData.Ctor~FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData*"
);
pub const ABI_7256fabb812e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x96, 0x42, 0xe9, 0xb8, 0xc9, 0x8b, 0x4b, 0xfe, 0x58, 0x9b, 0x95, 0x7a, 0x3f, 0x33, 0xd9, 0xa0, 0x92, 0xa7,
  0x42, 0x71, 0x18, 0xd4, 0x9f, 0xcd, 0xb9, 0xa9, 0x8e, 0x92, 0xdd, 0xb1, 0x77
]);
pub const SPEC_7256fabb812e: BindingSpec = BindingSpec::new(
  ID_7256fabb812e,
  BindingKind::Direct,
  ABI_7256fabb812e,
  super::layouts_018::Layout_8a8dbf54a025
);
impl Binding for Binding_7256fabb812e {
  const SPEC: BindingSpec = SPEC_7256fabb812e;
}

pub struct Binding_2fd6a31b86ef;
pub const ID_2fd6a31b86ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewCharacterData",
  "ImportLocalPlayerEquipment",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData.ImportLocalPlayerEquipment"
);
pub const ABI_2fd6a31b86ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x46, 0x95, 0x64, 0x8b, 0x1c, 0x80, 0x3c, 0x04, 0x64, 0x42, 0xae, 0x95, 0x9f, 0x33, 0x9d, 0x46, 0xfd, 0x52,
  0x22, 0xf6, 0x3e, 0xc0, 0x17, 0xd3, 0xf2, 0x7d, 0xd8, 0x4b, 0x55, 0xd9, 0x85
]);
pub const SPEC_2fd6a31b86ef: BindingSpec = BindingSpec::new(
  ID_2fd6a31b86ef,
  BindingKind::Direct,
  ABI_2fd6a31b86ef,
  super::layouts_018::Layout_8a8dbf54a025
);
impl Binding for Binding_2fd6a31b86ef {
  const SPEC: BindingSpec = SPEC_2fd6a31b86ef;
}

pub struct Binding_301aed00ced9;
pub const ID_301aed00ced9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewModelData",
  "CopyFromCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewModelData.CopyFromCharacter(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)"
);
pub const ABI_301aed00ced9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x03, 0x17, 0x3b, 0x95, 0x5a, 0x3f, 0x66, 0xbb, 0x67, 0x48, 0xc7, 0x28, 0xda, 0x97, 0x01, 0xfe, 0x15, 0xde,
  0xf8, 0xaa, 0x13, 0xa2, 0x6a, 0x61, 0xc9, 0x59, 0xdc, 0xe1, 0x7b, 0x96, 0x58
]);
pub const SPEC_301aed00ced9: BindingSpec = BindingSpec::new(
  ID_301aed00ced9,
  BindingKind::Direct,
  ABI_301aed00ced9,
  super::layouts_018::Layout_22cd11a3fba9
);
impl Binding for Binding_301aed00ced9 {
  const SPEC: BindingSpec = SPEC_301aed00ced9;
}

pub struct Binding_681cb2c0dcd8;
pub const ID_681cb2c0dcd8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ApplyCameraPositions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ApplyCameraPositions"
);
pub const ABI_681cb2c0dcd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x6c, 0x72, 0x3b, 0x8c, 0x5d, 0x7e, 0xf0, 0x70, 0xb8, 0xe3, 0x28, 0xc4, 0xe4, 0xe4, 0x4f, 0xd1, 0xbc, 0x50,
  0xd0, 0x9e, 0x15, 0xb0, 0x8b, 0xdb, 0xc3, 0x5a, 0x30, 0xe1, 0x2e, 0x0c, 0x75
]);
pub const SPEC_681cb2c0dcd8: BindingSpec = BindingSpec::new(
  ID_681cb2c0dcd8,
  BindingKind::Direct,
  ABI_681cb2c0dcd8,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_681cb2c0dcd8 {
  const SPEC: BindingSpec = SPEC_681cb2c0dcd8;
}

pub struct Binding_2d8f01685bac;
pub const ID_2d8f01685bac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.Ctor~FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait*"
);
pub const ABI_2d8f01685bac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0xe6, 0xc5, 0x6d, 0x1e, 0xfc, 0xd9, 0x76, 0xb5, 0x9f, 0x42, 0x31, 0x27, 0x7f, 0x85, 0xe5, 0x6f, 0x31, 0x3c,
  0x8e, 0x0c, 0x8b, 0x02, 0x95, 0x1f, 0x63, 0xc0, 0x6b, 0x03, 0xd3, 0x4a, 0x57
]);
pub const SPEC_2d8f01685bac: BindingSpec = BindingSpec::new(
  ID_2d8f01685bac,
  BindingKind::Direct,
  ABI_2d8f01685bac,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_2d8f01685bac {
  const SPEC: BindingSpec = SPEC_2d8f01685bac;
}

pub struct Binding_528411ceb6e4;
pub const ID_528411ceb6e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ExportPortraitData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ExportPortraitData(FFXIVClientStructs.FFXIV.Client.UI.Misc.ExportedPortraitData*)"
);
pub const ABI_528411ceb6e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x56, 0x59, 0xda, 0xd9, 0xc5, 0x0d, 0x1e, 0x2c, 0x15, 0xc0, 0xc3, 0x1e, 0x51, 0x8f, 0x72, 0x60, 0x9a, 0xf5,
  0x01, 0x9a, 0x7a, 0xd5, 0x58, 0x59, 0x2b, 0xcc, 0x94, 0xdd, 0xfc, 0x9f, 0xc8
]);
pub const SPEC_528411ceb6e4: BindingSpec = BindingSpec::new(
  ID_528411ceb6e4,
  BindingKind::Direct,
  ABI_528411ceb6e4,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_528411ceb6e4 {
  const SPEC: BindingSpec = SPEC_528411ceb6e4;
}

pub struct Binding_6b944656151b;
pub const ID_6b944656151b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "GetAnimationTime",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.GetAnimationTime~System.Single"
);
pub const ABI_6b944656151b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x8c, 0xe6, 0x33, 0x11, 0x02, 0xf6, 0x40, 0x4a, 0xdd, 0x25, 0xc7, 0x66, 0x54, 0x72, 0xf4, 0xd5, 0xeb, 0x3d,
  0x46, 0x63, 0xe9, 0xdf, 0x90, 0x64, 0xfc, 0xa5, 0x24, 0x9b, 0xb4, 0xfd, 0x14
]);
pub const SPEC_6b944656151b: BindingSpec = BindingSpec::new(
  ID_6b944656151b,
  BindingKind::Direct,
  ABI_6b944656151b,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_6b944656151b {
  const SPEC: BindingSpec = SPEC_6b944656151b;
}

pub struct Binding_7db97087a210;
pub const ID_7db97087a210: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ImportPortraitData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ImportPortraitData(FFXIVClientStructs.FFXIV.Client.UI.Misc.ExportedPortraitData*)"
);
pub const ABI_7db97087a210: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xb4, 0x0a, 0x39, 0x5e, 0xd5, 0x89, 0x4d, 0x42, 0xca, 0x6b, 0x03, 0x3a, 0xa0, 0xbc, 0x99, 0x83, 0xbd, 0xdf,
  0x92, 0x3b, 0x30, 0x02, 0xff, 0x84, 0x92, 0x2c, 0xc2, 0xf8, 0xb9, 0xd7, 0x6e
]);
pub const SPEC_7db97087a210: BindingSpec = BindingSpec::new(
  ID_7db97087a210,
  BindingKind::Direct,
  ABI_7db97087a210,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_7db97087a210 {
  const SPEC: BindingSpec = SPEC_7db97087a210;
}

pub struct Binding_7c186189637f;
pub const ID_7c186189637f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "IsAnimationPaused",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.IsAnimationPaused~System.Boolean"
);
pub const ABI_7c186189637f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x90, 0x4c, 0xe4, 0xf4, 0x34, 0xd4, 0x37, 0x43, 0x45, 0xd5, 0x7b, 0xe1, 0x15, 0x36, 0xfa, 0xfe, 0x7b, 0x76,
  0xb3, 0xfd, 0x45, 0xf9, 0xfe, 0xcf, 0xfc, 0xf4, 0xb2, 0x6b, 0x06, 0xf4, 0xae
]);
pub const SPEC_7c186189637f: BindingSpec = BindingSpec::new(
  ID_7c186189637f,
  BindingKind::Direct,
  ABI_7c186189637f,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_7c186189637f {
  const SPEC: BindingSpec = SPEC_7c186189637f;
}

pub struct Binding_4721e4da364d;
pub const ID_4721e4da364d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ResetCamera",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ResetCamera"
);
pub const ABI_4721e4da364d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x91, 0x7d, 0xfc, 0xb6, 0x94, 0xee, 0x11, 0x97, 0x3b, 0xfd, 0xc1, 0x6e, 0x65, 0xad, 0xf1, 0x5f, 0xb4, 0x15,
  0x47, 0x06, 0x2f, 0x00, 0xc1, 0xc6, 0x0b, 0xc6, 0x24, 0x9a, 0x8d, 0x3c, 0xc0
]);
pub const SPEC_4721e4da364d: BindingSpec = BindingSpec::new(
  ID_4721e4da364d,
  BindingKind::Direct,
  ABI_4721e4da364d,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_4721e4da364d {
  const SPEC: BindingSpec = SPEC_4721e4da364d;
}

pub struct Binding_e939b0613d12;
pub const ID_e939b0613d12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ResetEyeDirection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ResetEyeDirection"
);
pub const ABI_e939b0613d12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x83, 0xbc, 0x6a, 0x81, 0x80, 0x16, 0x5a, 0xe4, 0xfe, 0x03, 0x8f, 0xa5, 0x1f, 0x2f, 0x83, 0x33, 0x04, 0x5d,
  0x1b, 0xb5, 0x11, 0xa0, 0xcd, 0x18, 0x17, 0x69, 0x23, 0x14, 0x11, 0x5c, 0xbb
]);
pub const SPEC_e939b0613d12: BindingSpec = BindingSpec::new(
  ID_e939b0613d12,
  BindingKind::Direct,
  ABI_e939b0613d12,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_e939b0613d12 {
  const SPEC: BindingSpec = SPEC_e939b0613d12;
}

pub struct Binding_ec01e66bf4a5;
pub const ID_ec01e66bf4a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ResetHeadDirection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ResetHeadDirection"
);
pub const ABI_ec01e66bf4a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0xdb, 0xdf, 0x9f, 0xb5, 0x0a, 0xe4, 0xbe, 0x8a, 0x24, 0x34, 0x7e, 0x2b, 0xde, 0xf2, 0x34, 0xfa, 0x50, 0x75,
  0xae, 0xde, 0x14, 0xc2, 0x89, 0xd8, 0x8f, 0x09, 0x91, 0x01, 0xd4, 0x9a, 0x3b
]);
pub const SPEC_ec01e66bf4a5: BindingSpec = BindingSpec::new(
  ID_ec01e66bf4a5,
  BindingKind::Direct,
  ABI_ec01e66bf4a5,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_ec01e66bf4a5 {
  const SPEC: BindingSpec = SPEC_ec01e66bf4a5;
}

pub struct Binding_2eb131fee3ed;
pub const ID_2eb131fee3ed: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetAmbientLightingBrightness",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetAmbientLightingBrightness(System.Byte)"
);
pub const ABI_2eb131fee3ed: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0x18, 0x5c, 0xab, 0x84, 0x55, 0xf5, 0xbc, 0x43, 0xce, 0xbc, 0x76, 0xb3, 0xe3, 0x4e, 0x8a, 0x1b, 0x0c, 0x97,
  0x89, 0x01, 0xb6, 0xe0, 0xc5, 0xe9, 0xca, 0x41, 0x09, 0x1a, 0x03, 0x70, 0x5b
]);
pub const SPEC_2eb131fee3ed: BindingSpec = BindingSpec::new(
  ID_2eb131fee3ed,
  BindingKind::Direct,
  ABI_2eb131fee3ed,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_2eb131fee3ed {
  const SPEC: BindingSpec = SPEC_2eb131fee3ed;
}

pub struct Binding_82013b45851b;
pub const ID_82013b45851b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetAmbientLightingColor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetAmbientLightingColor(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_82013b45851b: AbiContract = AbiContract::new(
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
  0x9c, 0x21, 0x6c, 0x7f, 0xe3, 0xae, 0x1e, 0xef, 0xda, 0x2a, 0xb3, 0xd9, 0x99, 0x46, 0x72, 0x43, 0x15, 0xf6, 0x4b,
  0xfa, 0x55, 0xa9, 0x47, 0xc7, 0x81, 0x45, 0x32, 0xc4, 0x54, 0x21, 0xb5, 0x5b
]);
pub const SPEC_82013b45851b: BindingSpec = BindingSpec::new(
  ID_82013b45851b,
  BindingKind::Direct,
  ABI_82013b45851b,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_82013b45851b {
  const SPEC: BindingSpec = SPEC_82013b45851b;
}
