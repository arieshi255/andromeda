#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_73426a086f50;
pub const ID_73426a086f50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentSlider",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider*"
);
pub const ABI_73426a086f50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x15, 0xe6, 0xf1, 0xc2, 0x65, 0x65, 0x96, 0x79, 0x81, 0x0a, 0x2e, 0xef, 0x40, 0x38, 0x72, 0xea, 0xe6, 0x47,
  0x14, 0x4c, 0xf2, 0x64, 0x3b, 0xe9, 0xf7, 0xc3, 0xf6, 0x4c, 0xf4, 0x6c, 0x39
]);
pub const SPEC_73426a086f50: BindingSpec = BindingSpec::new(
  ID_73426a086f50,
  BindingKind::Direct,
  ABI_73426a086f50,
  super::layouts_022::Layout_ad44bd9ca996
);
impl Binding for Binding_73426a086f50 {
  const SPEC: BindingSpec = SPEC_73426a086f50;
}

pub struct Binding_4f8dc9053660;
pub const ID_4f8dc9053660: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentSlider",
  "SetMaxValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider.SetMaxValue(System.Int32)"
);
pub const ABI_4f8dc9053660: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x79, 0x49, 0xf8, 0xfd, 0xb7, 0xfe, 0x38, 0x8d, 0x7c, 0x52, 0xa1, 0x16, 0x6f, 0x89, 0xa8, 0x94, 0x89, 0xd2,
  0x82, 0x10, 0x40, 0x94, 0x13, 0xe3, 0x9e, 0xf2, 0xa4, 0xa5, 0x7f, 0xa4, 0x2c
]);
pub const SPEC_4f8dc9053660: BindingSpec = BindingSpec::new(
  ID_4f8dc9053660,
  BindingKind::Direct,
  ABI_4f8dc9053660,
  super::layouts_022::Layout_ad44bd9ca996
);
impl Binding for Binding_4f8dc9053660 {
  const SPEC: BindingSpec = SPEC_4f8dc9053660;
}

pub struct Binding_9c4966cadd36;
pub const ID_9c4966cadd36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentSlider",
  "SetMinValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider.SetMinValue(System.Int32)"
);
pub const ABI_9c4966cadd36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x24, 0x84, 0x91, 0x88, 0x68, 0xd7, 0x24, 0x5e, 0xd9, 0x7b, 0xb5, 0x83, 0xa5, 0x6c, 0x00, 0x06, 0x55, 0x82,
  0xef, 0xa0, 0x7c, 0x24, 0x5f, 0xf4, 0x9a, 0x52, 0x50, 0xb6, 0xf1, 0x82, 0x1e
]);
pub const SPEC_9c4966cadd36: BindingSpec = BindingSpec::new(
  ID_9c4966cadd36,
  BindingKind::Direct,
  ABI_9c4966cadd36,
  super::layouts_022::Layout_ad44bd9ca996
);
impl Binding for Binding_9c4966cadd36 {
  const SPEC: BindingSpec = SPEC_9c4966cadd36;
}

pub struct Binding_9fdd911c4c4e;
pub const ID_9fdd911c4c4e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentSlider",
  "SetValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentSlider.SetValue(System.Int32,System.Boolean)"
);
pub const ABI_9fdd911c4c4e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xd8, 0xad, 0x04, 0x08, 0xb1, 0x2e, 0x69, 0xb8, 0xdf, 0xe9, 0x06, 0x98, 0x5f, 0xa0, 0xc4, 0xd0, 0x5e, 0x5d,
  0xce, 0x18, 0x64, 0xc9, 0x77, 0x52, 0xd9, 0x23, 0x43, 0x30, 0x77, 0x20, 0x9f
]);
pub const SPEC_9fdd911c4c4e: BindingSpec = BindingSpec::new(
  ID_9fdd911c4c4e,
  BindingKind::Direct,
  ABI_9fdd911c4c4e,
  super::layouts_022::Layout_ad44bd9ca996
);
impl Binding for Binding_9fdd911c4c4e {
  const SPEC: BindingSpec = SPEC_9fdd911c4c4e;
}

pub struct Binding_1fc904d65e7e;
pub const ID_1fc904d65e7e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTab",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTab.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTab*"
);
pub const ABI_1fc904d65e7e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0xfc, 0x5b, 0x3c, 0xd8, 0xe1, 0xc8, 0x48, 0xf5, 0x5c, 0xaf, 0x0a, 0xec, 0x5b, 0xf6, 0x68, 0xd9, 0x5a, 0xf9,
  0xd5, 0x47, 0x52, 0x1c, 0x6f, 0x63, 0x6d, 0xef, 0xf6, 0x97, 0x60, 0xa3, 0x2e
]);
pub const SPEC_1fc904d65e7e: BindingSpec = BindingSpec::new(
  ID_1fc904d65e7e,
  BindingKind::Direct,
  ABI_1fc904d65e7e,
  super::layouts_022::Layout_e4f71f2c61ff
);
impl Binding for Binding_1fc904d65e7e {
  const SPEC: BindingSpec = SPEC_1fc904d65e7e;
}

pub struct Binding_4944e936c58c;
pub const ID_4944e936c58c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput*"
);
pub const ABI_4944e936c58c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x78, 0x10, 0x52, 0x01, 0x67, 0x5e, 0xcb, 0x1f, 0x5d, 0x07, 0x6d, 0x12, 0x57, 0xb2, 0x66, 0xa4, 0x27, 0x62,
  0x82, 0x20, 0x21, 0x62, 0x68, 0x5f, 0x80, 0xd0, 0x7d, 0xf9, 0x88, 0x70, 0xe7
]);
pub const SPEC_4944e936c58c: BindingSpec = BindingSpec::new(
  ID_4944e936c58c,
  BindingKind::Direct,
  ABI_4944e936c58c,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_4944e936c58c {
  const SPEC: BindingSpec = SPEC_4944e936c58c;
}

pub struct Binding_fa9e29a6670c;
pub const ID_fa9e29a6670c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "HasEvaluatedText",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.HasEvaluatedText~System.Boolean"
);
pub const ABI_fa9e29a6670c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x0b, 0x07, 0xab, 0x59, 0xe0, 0x52, 0x22, 0x54, 0x9b, 0xda, 0x48, 0xcd, 0x79, 0xb9, 0xb8, 0xe0, 0xe0, 0x9f,
  0xc1, 0x97, 0x8b, 0x9a, 0xdf, 0x37, 0x7e, 0x1b, 0xf5, 0xd1, 0x05, 0xf7, 0x37
]);
pub const SPEC_fa9e29a6670c: BindingSpec = BindingSpec::new(
  ID_fa9e29a6670c,
  BindingKind::Direct,
  ABI_fa9e29a6670c,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_fa9e29a6670c {
  const SPEC: BindingSpec = SPEC_fa9e29a6670c;
}

pub struct Binding_adcda586d9c8;
pub const ID_adcda586d9c8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "SetAtkHistoryIndex",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.SetAtkHistoryIndex(System.Int16)"
);
pub const ABI_adcda586d9c8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0xa4, 0x37, 0x3c, 0x95, 0x1d, 0x38, 0x9a, 0x43, 0x37, 0xc7, 0x0f, 0x92, 0x05, 0x30, 0x5d, 0xb1, 0xe4, 0x2e,
  0xfd, 0xf5, 0x23, 0x35, 0x41, 0xee, 0x99, 0xa3, 0x10, 0xc5, 0x73, 0xb7, 0x82
]);
pub const SPEC_adcda586d9c8: BindingSpec = BindingSpec::new(
  ID_adcda586d9c8,
  BindingKind::Direct,
  ABI_adcda586d9c8,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_adcda586d9c8 {
  const SPEC: BindingSpec = SPEC_adcda586d9c8;
}

pub struct Binding_5f413313c301;
pub const ID_5f413313c301: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "SetFontSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.SetFontSize(System.Byte)"
);
pub const ABI_5f413313c301: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x9d, 0x3a, 0xb3, 0xda, 0xe4, 0xb8, 0x7f, 0x13, 0x96, 0xae, 0x23, 0x2c, 0xac, 0x72, 0xa6, 0x8e, 0xd7, 0x36,
  0x3f, 0xe0, 0xed, 0xaa, 0xde, 0x21, 0x8b, 0xca, 0xde, 0x8f, 0x5b, 0x46, 0x0f
]);
pub const SPEC_5f413313c301: BindingSpec = BindingSpec::new(
  ID_5f413313c301,
  BindingKind::Direct,
  ABI_5f413313c301,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_5f413313c301 {
  const SPEC: BindingSpec = SPEC_5f413313c301;
}

pub struct Binding_9e82c779b1eb;
pub const ID_9e82c779b1eb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "SetMaxByte",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.SetMaxByte(System.Int32)"
);
pub const ABI_9e82c779b1eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x48, 0xd9, 0x76, 0x31, 0x8a, 0x85, 0x50, 0x60, 0xdd, 0x17, 0x18, 0xf0, 0xe2, 0x29, 0xed, 0xee, 0xb4, 0x4e,
  0x38, 0x01, 0xa4, 0x0c, 0x7a, 0x32, 0xbd, 0x84, 0xda, 0x1f, 0xfe, 0x0b, 0xf7
]);
pub const SPEC_9e82c779b1eb: BindingSpec = BindingSpec::new(
  ID_9e82c779b1eb,
  BindingKind::Direct,
  ABI_9e82c779b1eb,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_9e82c779b1eb {
  const SPEC: BindingSpec = SPEC_9e82c779b1eb;
}

pub struct Binding_03260bef0636;
pub const ID_03260bef0636: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "SetMaxChar",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.SetMaxChar(System.Int32)"
);
pub const ABI_03260bef0636: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x6d, 0xb5, 0xb5, 0x66, 0xe3, 0x1a, 0x37, 0xe5, 0x69, 0xb4, 0xe6, 0x13, 0xcc, 0x37, 0xcb, 0x75, 0x74, 0x40,
  0xb6, 0x0c, 0xaf, 0x92, 0x9a, 0xd0, 0x56, 0x59, 0xc9, 0x90, 0x07, 0xa7, 0xf1
]);
pub const SPEC_03260bef0636: BindingSpec = BindingSpec::new(
  ID_03260bef0636,
  BindingKind::Direct,
  ABI_03260bef0636,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_03260bef0636 {
  const SPEC: BindingSpec = SPEC_03260bef0636;
}

pub struct Binding_e3eb4da9cae4;
pub const ID_e3eb4da9cae4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "SetMaxLine",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.SetMaxLine(System.UInt32)"
);
pub const ABI_e3eb4da9cae4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0xf4, 0x6b, 0xa8, 0x4b, 0x2f, 0xcf, 0x1d, 0x7c, 0x3e, 0xe5, 0x1c, 0xe1, 0xa7, 0x1c, 0x22, 0x05, 0xae, 0xb4,
  0xe4, 0xfb, 0xba, 0xe6, 0x3a, 0xcd, 0x66, 0x8c, 0x27, 0x44, 0x85, 0x5e, 0x9f
]);
pub const SPEC_e3eb4da9cae4: BindingSpec = BindingSpec::new(
  ID_e3eb4da9cae4,
  BindingKind::Direct,
  ABI_e3eb4da9cae4,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_e3eb4da9cae4 {
  const SPEC: BindingSpec = SPEC_e3eb4da9cae4;
}

pub struct Binding_b3f4b88d528e;
pub const ID_b3f4b88d528e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleCapitalize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleCapitalize(System.Boolean)"
);
pub const ABI_b3f4b88d528e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x28, 0x98, 0xd8, 0xfb, 0x4e, 0x6d, 0x5e, 0xba, 0xab, 0x89, 0xb5, 0xfe, 0xc7, 0xfb, 0xde, 0x65, 0xab, 0x0c,
  0x17, 0x4e, 0x54, 0x09, 0x6e, 0x02, 0x16, 0x63, 0xd8, 0x46, 0x9f, 0x7f, 0xc8
]);
pub const SPEC_b3f4b88d528e: BindingSpec = BindingSpec::new(
  ID_b3f4b88d528e,
  BindingKind::Direct,
  ABI_b3f4b88d528e,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_b3f4b88d528e {
  const SPEC: BindingSpec = SPEC_b3f4b88d528e;
}

pub struct Binding_395a1509f16b;
pub const ID_395a1509f16b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleDictionary",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleDictionary(System.Boolean)"
);
pub const ABI_395a1509f16b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0x23, 0xfd, 0x88, 0xee, 0x5f, 0x8a, 0x5c, 0xd0, 0x4f, 0xc9, 0x51, 0x9c, 0x98, 0x16, 0x56, 0xde, 0x2b, 0xd4,
  0x0d, 0x4b, 0xd8, 0xdf, 0x27, 0x51, 0xf7, 0x78, 0x51, 0x97, 0x02, 0x9e, 0xfc
]);
pub const SPEC_395a1509f16b: BindingSpec = BindingSpec::new(
  ID_395a1509f16b,
  BindingKind::Direct,
  ABI_395a1509f16b,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_395a1509f16b {
  const SPEC: BindingSpec = SPEC_395a1509f16b;
}

pub struct Binding_0580da3ceb37;
pub const ID_0580da3ceb37: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleEscapeClears",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleEscapeClears(System.Boolean)"
);
pub const ABI_0580da3ceb37: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xe4, 0xa1, 0xe5, 0x1c, 0xd7, 0xac, 0xdf, 0x7a, 0x7d, 0xdc, 0x3a, 0x35, 0xd0, 0x5d, 0xab, 0xc4, 0xe5, 0xd9,
  0x92, 0x2d, 0xf5, 0x26, 0x55, 0xca, 0x79, 0x29, 0xa3, 0xb0, 0x2d, 0xca, 0x4c
]);
pub const SPEC_0580da3ceb37: BindingSpec = BindingSpec::new(
  ID_0580da3ceb37,
  BindingKind::Direct,
  ABI_0580da3ceb37,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_0580da3ceb37 {
  const SPEC: BindingSpec = SPEC_0580da3ceb37;
}

pub struct Binding_b14d141aab2c;
pub const ID_b14d141aab2c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleIME",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleIME(System.Boolean)"
);
pub const ABI_b14d141aab2c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x76, 0xec, 0x01, 0x4c, 0xc0, 0xf4, 0x3d, 0xcc, 0x94, 0xe5, 0xd1, 0xc5, 0xbb, 0xd1, 0xbb, 0xad, 0xcb, 0x89,
  0x74, 0x55, 0xfe, 0x9b, 0x7e, 0x24, 0xf8, 0x7e, 0xca, 0x5f, 0x32, 0xfa, 0xed
]);
pub const SPEC_b14d141aab2c: BindingSpec = BindingSpec::new(
  ID_b14d141aab2c,
  BindingKind::Direct,
  ABI_b14d141aab2c,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_b14d141aab2c {
  const SPEC: BindingSpec = SPEC_b14d141aab2c;
}

pub struct Binding_64450f76f723;
pub const ID_64450f76f723: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleLowerCase",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleLowerCase(System.Boolean)"
);
pub const ABI_64450f76f723: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0xb7, 0xc5, 0xa5, 0xc7, 0x88, 0xff, 0xcd, 0xe0, 0xbe, 0x3c, 0x49, 0xd9, 0x28, 0xcc, 0x9b, 0x41, 0x70, 0x23,
  0xbe, 0xcc, 0xc8, 0xaa, 0xae, 0x20, 0xda, 0xe4, 0x43, 0x99, 0xa2, 0xb4, 0xd9
]);
pub const SPEC_64450f76f723: BindingSpec = BindingSpec::new(
  ID_64450f76f723,
  BindingKind::Direct,
  ABI_64450f76f723,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_64450f76f723 {
  const SPEC: BindingSpec = SPEC_64450f76f723;
}

pub struct Binding_7122f999844a;
pub const ID_7122f999844a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleNumberInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleNumberInput(System.Boolean)"
);
pub const ABI_7122f999844a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xca, 0xf8, 0x16, 0x5f, 0x85, 0x29, 0xf2, 0x86, 0x07, 0x6a, 0x20, 0x12, 0x56, 0x5a, 0x73, 0x71, 0x3f, 0x0e,
  0x2c, 0x17, 0x89, 0x6e, 0x2d, 0xde, 0x99, 0x89, 0x41, 0x64, 0x83, 0x4a, 0xfa
]);
pub const SPEC_7122f999844a: BindingSpec = BindingSpec::new(
  ID_7122f999844a,
  BindingKind::Direct,
  ABI_7122f999844a,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_7122f999844a {
  const SPEC: BindingSpec = SPEC_7122f999844a;
}

pub struct Binding_9849192b7459;
pub const ID_9849192b7459: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleSymbolInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleSymbolInput(System.Boolean)"
);
pub const ABI_9849192b7459: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0xe4, 0x7b, 0x6e, 0x08, 0xb9, 0xd3, 0x2f, 0xde, 0xf8, 0xe6, 0xff, 0x02, 0xc8, 0x0a, 0x10, 0x8e, 0x77, 0xaa,
  0xa7, 0xa4, 0xf7, 0xe7, 0x09, 0x1c, 0xf4, 0x02, 0xc0, 0x0d, 0x18, 0xc9, 0x82
]);
pub const SPEC_9849192b7459: BindingSpec = BindingSpec::new(
  ID_9849192b7459,
  BindingKind::Direct,
  ABI_9849192b7459,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_9849192b7459 {
  const SPEC: BindingSpec = SPEC_9849192b7459;
}

pub struct Binding_b863bbf2ce35;
pub const ID_b863bbf2ce35: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "ToggleUpperCase",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.ToggleUpperCase(System.Boolean)"
);
pub const ABI_b863bbf2ce35: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0x2b, 0x28, 0xf4, 0xc5, 0x16, 0x65, 0x80, 0xeb, 0xb4, 0xb4, 0x5f, 0x13, 0x2f, 0x08, 0x90, 0x14, 0xf9, 0xec,
  0x0d, 0xb6, 0x8e, 0x84, 0xe9, 0xe7, 0xef, 0x93, 0xa8, 0x10, 0x59, 0x29, 0x36
]);
pub const SPEC_b863bbf2ce35: BindingSpec = BindingSpec::new(
  ID_b863bbf2ce35,
  BindingKind::Direct,
  ABI_b863bbf2ce35,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_b863bbf2ce35 {
  const SPEC: BindingSpec = SPEC_b863bbf2ce35;
}

pub struct Binding_e3eeeb09807e;
pub const ID_e3eeeb09807e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextInput",
  "UpdateCharacterCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextInput.UpdateCharacterCount(System.Int32,System.Int32)"
);
pub const ABI_e3eeeb09807e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0xd3, 0x7f, 0x1a, 0xae, 0x02, 0x72, 0x8a, 0x6a, 0xe5, 0xbc, 0xc7, 0xd7, 0x73, 0x9b, 0x46, 0x0b, 0x7b, 0x67,
  0x46, 0xd0, 0xe2, 0x7c, 0x33, 0xfa, 0x95, 0x9e, 0xa9, 0x53, 0x72, 0x37, 0xc3
]);
pub const SPEC_e3eeeb09807e: BindingSpec = BindingSpec::new(
  ID_e3eeeb09807e,
  BindingKind::Direct,
  ABI_e3eeeb09807e,
  super::layouts_022::Layout_969730a3b1e9
);
impl Binding for Binding_e3eeeb09807e {
  const SPEC: BindingSpec = SPEC_e3eeeb09807e;
}

pub struct Binding_91143e3b8b1a;
pub const ID_91143e3b8b1a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTextNineGrid",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextNineGrid.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTextNineGrid*"
);
pub const ABI_91143e3b8b1a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x56, 0xa9, 0xec, 0xf1, 0x3c, 0xd1, 0x01, 0x80, 0xa9, 0xa3, 0xc6, 0xe0, 0x70, 0x99, 0xca, 0xd0, 0x90, 0x0c,
  0xb6, 0x29, 0x74, 0x51, 0x85, 0xf1, 0xef, 0x65, 0x60, 0xf0, 0xbe, 0xd9, 0x39
]);
pub const SPEC_91143e3b8b1a: BindingSpec = BindingSpec::new(
  ID_91143e3b8b1a,
  BindingKind::Direct,
  ABI_91143e3b8b1a,
  super::layouts_022::Layout_35818e71950a
);
impl Binding for Binding_91143e3b8b1a {
  const SPEC: BindingSpec = SPEC_91143e3b8b1a;
}

pub struct Binding_284bcf094478;
pub const ID_284bcf094478: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "CalculateVisibleItemHeightAndCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.CalculateVisibleItemHeightAndCount(System.UInt32*,System.UInt32*)"
);
pub const ABI_284bcf094478: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x45, 0xcc, 0xad, 0xcc, 0xd1, 0xe9, 0x98, 0x68, 0x55, 0x0c, 0x51, 0x46, 0xdb, 0x7d, 0xc2, 0x95, 0x7c, 0xbb,
  0xd0, 0xfe, 0x8b, 0x7b, 0xc6, 0x5c, 0x91, 0x1d, 0xd4, 0xc2, 0x11, 0x47, 0xd5
]);
pub const SPEC_284bcf094478: BindingSpec = BindingSpec::new(
  ID_284bcf094478,
  BindingKind::Direct,
  ABI_284bcf094478,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_284bcf094478 {
  const SPEC: BindingSpec = SPEC_284bcf094478;
}

pub struct Binding_bfa5c5f8510a;
pub const ID_bfa5c5f8510a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "CreateItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.CreateItem~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeListItem*"
);
pub const ABI_bfa5c5f8510a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0xd2, 0xf2, 0x3f, 0x54, 0x64, 0xdf, 0xfd, 0x08, 0x5c, 0xf3, 0x36, 0xe8, 0x6a, 0xeb, 0x8e, 0xc6, 0xed, 0xf9,
  0x10, 0xa2, 0x52, 0x75, 0xd1, 0x02, 0x16, 0x53, 0xd3, 0x51, 0xd2, 0x4d, 0xd5
]);
pub const SPEC_bfa5c5f8510a: BindingSpec = BindingSpec::new(
  ID_bfa5c5f8510a,
  BindingKind::Direct,
  ABI_bfa5c5f8510a,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_bfa5c5f8510a {
  const SPEC: BindingSpec = SPEC_bfa5c5f8510a;
}

pub struct Binding_aeeb252d7911;
pub const ID_aeeb252d7911: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList*"
);
pub const ABI_aeeb252d7911: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0xa5, 0x05, 0x63, 0xc9, 0xc9, 0xac, 0x53, 0x78, 0xfc, 0x51, 0x39, 0x0d, 0x7d, 0x13, 0x6e, 0x45, 0x3c, 0x4f,
  0x7e, 0xd3, 0xc8, 0xc2, 0x79, 0x55, 0xcb, 0x76, 0xe1, 0x23, 0x83, 0xee, 0x99
]);
pub const SPEC_aeeb252d7911: BindingSpec = BindingSpec::new(
  ID_aeeb252d7911,
  BindingKind::Direct,
  ABI_aeeb252d7911,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_aeeb252d7911 {
  const SPEC: BindingSpec = SPEC_aeeb252d7911;
}

pub struct Binding_f6f11d5ab0d0;
pub const ID_f6f11d5ab0d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "ExpandGroupExclusively",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.ExpandGroupExclusively(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeListItem*,System.Boolean)"
);
pub const ABI_f6f11d5ab0d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0xb8, 0x68, 0xdc, 0x85, 0x65, 0x3b, 0x01, 0x84, 0xc6, 0x9f, 0x98, 0x16, 0x10, 0x56, 0xfe, 0xed, 0x2d, 0x9a,
  0xfa, 0x6f, 0xab, 0x96, 0xe3, 0xc3, 0x6a, 0x77, 0xae, 0xcc, 0xd0, 0x06, 0x73
]);
pub const SPEC_f6f11d5ab0d0: BindingSpec = BindingSpec::new(
  ID_f6f11d5ab0d0,
  BindingKind::Direct,
  ABI_f6f11d5ab0d0,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_f6f11d5ab0d0 {
  const SPEC: BindingSpec = SPEC_f6f11d5ab0d0;
}

pub struct Binding_7bd630e8cf66;
pub const ID_7bd630e8cf66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "FindItemGroup",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.FindItemGroup(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeListItem*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeListItem*"
);
pub const ABI_7bd630e8cf66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x0e, 0x68, 0x5c, 0xa9, 0x91, 0x99, 0xfc, 0xcc, 0xbb, 0x87, 0x60, 0x8f, 0x29, 0x5b, 0xcd, 0x41, 0x0b, 0x29,
  0x8b, 0x26, 0xeb, 0xf9, 0x39, 0x75, 0x6a, 0xa0, 0xcd, 0x41, 0x17, 0x42, 0x3e
]);
pub const SPEC_7bd630e8cf66: BindingSpec = BindingSpec::new(
  ID_7bd630e8cf66,
  BindingKind::Direct,
  ABI_7bd630e8cf66,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_7bd630e8cf66 {
  const SPEC: BindingSpec = SPEC_7bd630e8cf66;
}

pub struct Binding_9745cea89613;
pub const ID_9745cea89613: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "GetItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.GetItem(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeListItem*"
);
pub const ABI_9745cea89613: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xad, 0xf3, 0x0e, 0x4e, 0x62, 0x98, 0x6c, 0xc6, 0xb4, 0xe1, 0xc0, 0xd2, 0xe3, 0xec, 0xf9, 0x6a, 0x68, 0xbc,
  0x6d, 0xc9, 0x0f, 0x89, 0x79, 0x57, 0x1e, 0xb5, 0x67, 0x85, 0xd8, 0x18, 0x31
]);
pub const SPEC_9745cea89613: BindingSpec = BindingSpec::new(
  ID_9745cea89613,
  BindingKind::Direct,
  ABI_9745cea89613,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_9745cea89613 {
  const SPEC: BindingSpec = SPEC_9745cea89613;
}

pub struct Binding_602498bce0b4;
pub const ID_602498bce0b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "IsItemSectionHeader",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.IsItemSectionHeader(System.Int32)~System.Boolean"
);
pub const ABI_602498bce0b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0xaa, 0xf5, 0x71, 0x47, 0x15, 0xce, 0x14, 0x66, 0x25, 0xc9, 0x09, 0x59, 0x6c, 0x8f, 0x7e, 0xaf, 0xb8, 0xd0,
  0x9b, 0xc9, 0x76, 0x43, 0x11, 0x20, 0xf1, 0x2d, 0x99, 0x4d, 0x96, 0x2c, 0x93
]);
pub const SPEC_602498bce0b4: BindingSpec = BindingSpec::new(
  ID_602498bce0b4,
  BindingKind::Direct,
  ABI_602498bce0b4,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_602498bce0b4 {
  const SPEC: BindingSpec = SPEC_602498bce0b4;
}

pub struct Binding_117b788dc734;
pub const ID_117b788dc734: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentTreeList",
  "LoadAtkValues",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentTreeList.LoadAtkValues(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.Int32,System.Int32,System.Int32,System.Int32,System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.ListComponentCallBackInterface*)"
);
pub const ABI_117b788dc734: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x60, 0x28, 0xee, 0x29, 0xb8, 0x4d, 0x5a, 0x52, 0xc7, 0xe7, 0xe3, 0x37, 0x7c, 0x50, 0x6b, 0xa3, 0x26, 0x20,
  0x2b, 0xca, 0x14, 0x0e, 0x75, 0xed, 0x4a, 0x8b, 0xf4, 0xc9, 0xcf, 0x48, 0xd6
]);
pub const SPEC_117b788dc734: BindingSpec = BindingSpec::new(
  ID_117b788dc734,
  BindingKind::Direct,
  ABI_117b788dc734,
  super::layouts_022::Layout_967162e51f6e
);
impl Binding for Binding_117b788dc734 {
  const SPEC: BindingSpec = SPEC_117b788dc734;
}

pub struct Binding_2ab10c5458ad;
pub const ID_2ab10c5458ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentWindow",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentWindow.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentWindow*"
);
pub const ABI_2ab10c5458ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x19, 0x59, 0x30, 0xaa, 0x3b, 0xfb, 0xed, 0xbb, 0xe2, 0x6d, 0x5c, 0x1b, 0x23, 0xa5, 0x35, 0xcd, 0x0a, 0xf4,
  0x91, 0xc7, 0x25, 0xd8, 0x6f, 0xa7, 0xe8, 0xa5, 0x35, 0xa0, 0x4a, 0xa3, 0xf5
]);
pub const SPEC_2ab10c5458ad: BindingSpec = BindingSpec::new(
  ID_2ab10c5458ad,
  BindingKind::Direct,
  ABI_2ab10c5458ad,
  super::layouts_022::Layout_3f28a04f2cb0
);
impl Binding for Binding_2ab10c5458ad {
  const SPEC: BindingSpec = SPEC_2ab10c5458ad;
}

pub struct Binding_007bbee8eedc;
pub const ID_007bbee8eedc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkCounterNode",
  "SetNumber",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkCounterNode.SetNumber(System.Int32)"
);
pub const ABI_007bbee8eedc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0xa8, 0x62, 0x52, 0x6e, 0x95, 0x34, 0xaa, 0x24, 0x68, 0x98, 0x28, 0xc1, 0x33, 0x0a, 0x7f, 0x0b, 0x5e, 0x97,
  0xac, 0x37, 0x3d, 0x05, 0xd3, 0x05, 0x98, 0xdb, 0x41, 0xe5, 0xb1, 0x6b, 0x1d
]);
pub const SPEC_007bbee8eedc: BindingSpec = BindingSpec::new(
  ID_007bbee8eedc,
  BindingKind::Direct,
  ABI_007bbee8eedc,
  super::layouts_022::Layout_3cc88a34e872
);
impl Binding for Binding_007bbee8eedc {
  const SPEC: BindingSpec = SPEC_007bbee8eedc;
}

pub struct Binding_2682eaba7ac2;
pub const ID_2682eaba7ac2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkCounterNode",
  "UpdateWidth",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkCounterNode.UpdateWidth"
);
pub const ABI_2682eaba7ac2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0x56, 0x2b, 0xdf, 0x1a, 0x78, 0xbd, 0x93, 0x5a, 0xe3, 0x26, 0xe9, 0x4f, 0x87, 0xdf, 0xdf, 0x36, 0x01, 0x5e,
  0xf2, 0x63, 0x89, 0x5b, 0xa3, 0x70, 0xc9, 0xa8, 0xb3, 0xf7, 0x1f, 0x78, 0xb5
]);
pub const SPEC_2682eaba7ac2: BindingSpec = BindingSpec::new(
  ID_2682eaba7ac2,
  BindingKind::Direct,
  ABI_2682eaba7ac2,
  super::layouts_022::Layout_3cc88a34e872
);
impl Binding for Binding_2682eaba7ac2 {
  const SPEC: BindingSpec = SPEC_2682eaba7ac2;
}

pub struct Binding_4f8288c23b83;
pub const ID_4f8288c23b83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkCursor",
  "Hide",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkCursor.Hide"
);
pub const ABI_4f8288c23b83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xc2, 0xfa, 0x57, 0x3b, 0xb1, 0xaa, 0xac, 0x7b, 0x18, 0xfa, 0xaf, 0x80, 0xad, 0x19, 0x83, 0x4f, 0x92, 0x41,
  0xb6, 0x9c, 0xf3, 0x32, 0xdc, 0x04, 0x53, 0x53, 0x18, 0xda, 0xc4, 0xc4, 0x9d
]);
pub const SPEC_4f8288c23b83: BindingSpec = BindingSpec::new(
  ID_4f8288c23b83,
  BindingKind::Direct,
  ABI_4f8288c23b83,
  super::layouts_022::Layout_eab481158ca6
);
impl Binding for Binding_4f8288c23b83 {
  const SPEC: BindingSpec = SPEC_4f8288c23b83;
}

pub struct Binding_c78d6b312d98;
pub const ID_c78d6b312d98: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkCursor",
  "SetVisible",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkCursor.SetVisible(System.Boolean)"
);
pub const ABI_c78d6b312d98: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0xcf, 0xad, 0x0c, 0x14, 0x80, 0x32, 0x5d, 0x94, 0x8f, 0x08, 0x1c, 0x11, 0x7e, 0xba, 0xbe, 0x70, 0x50, 0xf9,
  0x99, 0x8d, 0x9f, 0xd9, 0x4f, 0x0c, 0x55, 0x3d, 0x44, 0xcd, 0x91, 0xf2, 0x84
]);
pub const SPEC_c78d6b312d98: BindingSpec = BindingSpec::new(
  ID_c78d6b312d98,
  BindingKind::Direct,
  ABI_c78d6b312d98,
  super::layouts_022::Layout_eab481158ca6
);
impl Binding for Binding_c78d6b312d98 {
  const SPEC: BindingSpec = SPEC_c78d6b312d98;
}

pub struct Binding_d7cf29f6a184;
pub const ID_d7cf29f6a184: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkCursor",
  "Show",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkCursor.Show"
);
pub const ABI_d7cf29f6a184: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x49, 0x4c, 0xc5, 0x43, 0x88, 0x1c, 0xe6, 0x24, 0x56, 0x2a, 0x2b, 0x32, 0x96, 0x3d, 0x8f, 0xb9, 0xc3, 0x55,
  0xb1, 0x6d, 0xbc, 0x0c, 0x04, 0xbb, 0x58, 0x24, 0x57, 0x4d, 0x96, 0x5a, 0x7f
]);
pub const SPEC_d7cf29f6a184: BindingSpec = BindingSpec::new(
  ID_d7cf29f6a184,
  BindingKind::Direct,
  ABI_d7cf29f6a184,
  super::layouts_022::Layout_eab481158ca6
);
impl Binding for Binding_d7cf29f6a184 {
  const SPEC: BindingSpec = SPEC_d7cf29f6a184;
}

pub struct Binding_c6e0df493907;
pub const ID_c6e0df493907: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "Cancel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.Cancel"
);
pub const ABI_c6e0df493907: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xc6, 0x69, 0x7d, 0xa4, 0x78, 0x18, 0x33, 0xbf, 0x88, 0x6b, 0xe3, 0x2f, 0xd2, 0x8e, 0x3a, 0x94, 0x60, 0xda,
  0x9f, 0xa9, 0xe9, 0x71, 0xb8, 0xdb, 0xf3, 0x61, 0x0e, 0xd4, 0x79, 0x91, 0x85
]);
pub const SPEC_c6e0df493907: BindingSpec = BindingSpec::new(
  ID_c6e0df493907,
  BindingKind::Virtual,
  ABI_c6e0df493907,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_c6e0df493907 {
  const SPEC: BindingSpec = SPEC_c6e0df493907;
}

pub struct Binding_37e87ae2c27f;
pub const ID_37e87ae2c27f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "GetActiveNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.GetActiveNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_37e87ae2c27f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xf7, 0xd7, 0xa0, 0xe9, 0xe4, 0x75, 0x24, 0x7f, 0x51, 0xa1, 0x07, 0xe1, 0xad, 0x7f, 0x16, 0x25, 0xd8, 0xcc,
  0xd7, 0x43, 0x3b, 0x5d, 0xc0, 0xc4, 0xb0, 0xab, 0x82, 0x34, 0x44, 0x09, 0x52
]);
pub const SPEC_37e87ae2c27f: BindingSpec = BindingSpec::new(
  ID_37e87ae2c27f,
  BindingKind::Virtual,
  ABI_37e87ae2c27f,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_37e87ae2c27f {
  const SPEC: BindingSpec = SPEC_37e87ae2c27f;
}

pub struct Binding_60d86f375edb;
pub const ID_60d86f375edb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "GetComponentNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.GetComponentNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode*"
);
pub const ABI_60d86f375edb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x11, 0xb9, 0x9c, 0x2e, 0xa3, 0x49, 0xf5, 0xf4, 0xdf, 0x9e, 0x62, 0xdd, 0x94, 0x5a, 0xed, 0x44, 0xf3, 0xe7,
  0xc7, 0xd0, 0xc4, 0xcd, 0x2f, 0xd2, 0x24, 0x48, 0xe4, 0x76, 0x79, 0x27, 0x80
]);
pub const SPEC_60d86f375edb: BindingSpec = BindingSpec::new(
  ID_60d86f375edb,
  BindingKind::Virtual,
  ABI_60d86f375edb,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_60d86f375edb {
  const SPEC: BindingSpec = SPEC_60d86f375edb;
}

pub struct Binding_a053456cfcfd;
pub const ID_a053456cfcfd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "GetComponent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.GetComponent~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_a053456cfcfd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x76, 0x3d, 0x76, 0xaf, 0xd2, 0x31, 0xe7, 0x62, 0x90, 0xe4, 0xb8, 0xe2, 0xe9, 0xbd, 0x04, 0xea, 0xcc, 0xa4,
  0x59, 0x93, 0x59, 0x7d, 0xdf, 0xac, 0xf7, 0x7a, 0xa6, 0xd2, 0x72, 0xa1, 0x7e
]);
pub const SPEC_a053456cfcfd: BindingSpec = BindingSpec::new(
  ID_a053456cfcfd,
  BindingKind::Virtual,
  ABI_a053456cfcfd,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_a053456cfcfd {
  const SPEC: BindingSpec = SPEC_a053456cfcfd;
}

pub struct Binding_1e0e4164ce85;
pub const ID_1e0e4164ce85: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "GetPayloadContainer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.GetPayloadContainer~FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropPayloadContainer*"
);
pub const ABI_1e0e4164ce85: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x07, 0x19, 0xab, 0x7e, 0x08, 0xbe, 0x00, 0x95, 0x32, 0x28, 0xfc, 0x5e, 0xbf, 0xa1, 0x5e, 0x31, 0x07, 0xa3,
  0x68, 0x7a, 0x97, 0xea, 0xaf, 0xed, 0x9b, 0x20, 0x6a, 0x3e, 0xa7, 0x37, 0x61
]);
pub const SPEC_1e0e4164ce85: BindingSpec = BindingSpec::new(
  ID_1e0e4164ce85,
  BindingKind::Virtual,
  ABI_1e0e4164ce85,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_1e0e4164ce85 {
  const SPEC: BindingSpec = SPEC_1e0e4164ce85;
}

pub struct Binding_6fa75d8de604;
pub const ID_6fa75d8de604: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "GetScreenPosition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.GetScreenPosition(System.Single*,System.Single*)"
);
pub const ABI_6fa75d8de604: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xd6, 0x9e, 0x85, 0x91, 0x4e, 0x4c, 0x3c, 0x25, 0x1d, 0x89, 0x40, 0x1d, 0x6c, 0x73, 0xc5, 0x68, 0x2e, 0x9f,
  0x7b, 0x72, 0xf8, 0x32, 0x3a, 0xc3, 0x97, 0xb9, 0x9e, 0xae, 0x48, 0x2e, 0x5d
]);
pub const SPEC_6fa75d8de604: BindingSpec = BindingSpec::new(
  ID_6fa75d8de604,
  BindingKind::Virtual,
  ABI_6fa75d8de604,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_6fa75d8de604 {
  const SPEC: BindingSpec = SPEC_6fa75d8de604;
}

pub struct Binding_5f78f8edf2f0;
pub const ID_5f78f8edf2f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "HandleMouseUpEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.HandleMouseUpEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*)~System.Boolean"
);
pub const ABI_5f78f8edf2f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x51, 0x65, 0xe5, 0x34, 0xa7, 0x47, 0x73, 0x88, 0xf6, 0x4f, 0xf6, 0x14, 0x31, 0xa8, 0xc1, 0xf4, 0x96, 0x64,
  0x71, 0xac, 0x11, 0xb8, 0x04, 0xe7, 0x15, 0x0e, 0x3e, 0x3e, 0xf6, 0x10, 0x90
]);
pub const SPEC_5f78f8edf2f0: BindingSpec = BindingSpec::new(
  ID_5f78f8edf2f0,
  BindingKind::Virtual,
  ABI_5f78f8edf2f0,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_5f78f8edf2f0 {
  const SPEC: BindingSpec = SPEC_5f78f8edf2f0;
}

pub struct Binding_9a24f4e39cf4;
pub const ID_9a24f4e39cf4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropInterface",
  "SetComponentNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface.SetComponentNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode*)"
);
pub const ABI_9a24f4e39cf4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x95, 0xfc, 0xd5, 0x7c, 0x2f, 0xf1, 0x62, 0x49, 0x16, 0x8c, 0x80, 0x4b, 0xfd, 0xe3, 0x0c, 0x3c, 0xf5, 0x92,
  0x6b, 0xcf, 0x81, 0xdc, 0xea, 0x08, 0xb6, 0x56, 0xad, 0x55, 0xbc, 0x14, 0x1e
]);
pub const SPEC_9a24f4e39cf4: BindingSpec = BindingSpec::new(
  ID_9a24f4e39cf4,
  BindingKind::Virtual,
  ABI_9a24f4e39cf4,
  super::layouts_022::Layout_2bc0d45f1a98
);
impl Binding for Binding_9a24f4e39cf4 {
  const SPEC: BindingSpec = SPEC_9a24f4e39cf4;
}

pub struct Binding_560fcf3e4885;
pub const ID_560fcf3e4885: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropManager",
  "CancelDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager.CancelDragDrop(System.Boolean,System.Boolean)"
);
pub const ABI_560fcf3e4885: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x17, 0xff, 0x58, 0xa4, 0x75, 0x63, 0xda, 0xb5, 0x6c, 0xa1, 0xf9, 0x61, 0x7d, 0x3b, 0xe8, 0x52, 0xf5, 0x06,
  0xdc, 0x0b, 0x13, 0x1c, 0x42, 0x78, 0x57, 0x49, 0x57, 0x3e, 0x27, 0x3b, 0x09
]);
pub const SPEC_560fcf3e4885: BindingSpec = BindingSpec::new(
  ID_560fcf3e4885,
  BindingKind::Direct,
  ABI_560fcf3e4885,
  super::layouts_022::Layout_add493ffb5ec
);
impl Binding for Binding_560fcf3e4885 {
  const SPEC: BindingSpec = SPEC_560fcf3e4885;
}

pub struct Binding_a7936862e3cb;
pub const ID_a7936862e3cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropManager",
  "EndDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager.EndDragDrop(System.Boolean,System.Boolean,System.Int32)"
);
pub const ABI_a7936862e3cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0x43, 0x23, 0xc0, 0x70, 0x79, 0x89, 0x04, 0x68, 0x1f, 0xe2, 0x92, 0x8c, 0xaa, 0x0f, 0xdf, 0xc7, 0x1f, 0x3b,
  0xd6, 0x97, 0x7b, 0x66, 0x72, 0xda, 0xde, 0xc6, 0xcf, 0x62, 0xc6, 0xb7, 0x3f
]);
pub const SPEC_a7936862e3cb: BindingSpec = BindingSpec::new(
  ID_a7936862e3cb,
  BindingKind::Direct,
  ABI_a7936862e3cb,
  super::layouts_022::Layout_add493ffb5ec
);
impl Binding for Binding_a7936862e3cb {
  const SPEC: BindingSpec = SPEC_a7936862e3cb;
}

pub struct Binding_a5980492e026;
pub const ID_a5980492e026: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropManager",
  "StartDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropManager.StartDragDrop(FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropInterface*,System.Int16,System.Int16)"
);
pub const ABI_a5980492e026: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xaa, 0x02, 0xba, 0x10, 0xbc, 0x0c, 0xac, 0xf4, 0x68, 0x76, 0x00, 0x26, 0xdf, 0x4d, 0x76, 0x82, 0x96, 0xed,
  0x14, 0xe4, 0x88, 0x12, 0x5e, 0x4f, 0xb3, 0xe5, 0x5c, 0x11, 0x76, 0x89, 0x74
]);
pub const SPEC_a5980492e026: BindingSpec = BindingSpec::new(
  ID_a5980492e026,
  BindingKind::Direct,
  ABI_a5980492e026,
  super::layouts_022::Layout_add493ffb5ec
);
impl Binding for Binding_a5980492e026 {
  const SPEC: BindingSpec = SPEC_a5980492e026;
}

pub struct Binding_e619d1d36297;
pub const ID_e619d1d36297: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkDragDropPayloadContainer",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkDragDropPayloadContainer.Clear"
);
pub const ABI_e619d1d36297: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x0a, 0x4e, 0xe2, 0x32, 0xf4, 0xcf, 0xa2, 0xb9, 0x7d, 0x2a, 0xcf, 0xc7, 0xd1, 0x71, 0x5c, 0xd7, 0x97, 0x55,
  0x86, 0xfa, 0x4c, 0x0a, 0xdd, 0x5e, 0xf5, 0x9e, 0x72, 0x55, 0x19, 0x67, 0xc4
]);
pub const SPEC_e619d1d36297: BindingSpec = BindingSpec::new(
  ID_e619d1d36297,
  BindingKind::Direct,
  ABI_e619d1d36297,
  super::layouts_022::Layout_65eadc27b80a
);
impl Binding for Binding_e619d1d36297 {
  const SPEC: BindingSpec = SPEC_e619d1d36297;
}

pub struct Binding_747ee3d72b44;
pub const ID_747ee3d72b44: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEvent",
  "SetEventIsHandled",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent.SetEventIsHandled(System.Boolean)"
);
pub const ABI_747ee3d72b44: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x8a, 0x83, 0xab, 0x45, 0x74, 0x04, 0xf1, 0xe2, 0x41, 0x2c, 0xa6, 0x52, 0x67, 0x5a, 0xc0, 0xd8, 0x64, 0xf0,
  0x67, 0xa4, 0x77, 0x21, 0x1e, 0x15, 0xd7, 0xd5, 0x04, 0xb3, 0xfa, 0xba, 0x02
]);
pub const SPEC_747ee3d72b44: BindingSpec = BindingSpec::new(
  ID_747ee3d72b44,
  BindingKind::Direct,
  ABI_747ee3d72b44,
  super::layouts_022::Layout_6eb255bb66df
);
impl Binding for Binding_747ee3d72b44 {
  const SPEC: BindingSpec = SPEC_747ee3d72b44;
}

pub struct Binding_4de64f9bc715;
pub const ID_4de64f9bc715: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventDispatcher",
  "DispatchEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventDispatcher.DispatchEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventDispatcher.Event*)~System.Boolean"
);
pub const ABI_4de64f9bc715: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x9d, 0x87, 0x3d, 0xee, 0x9e, 0xa0, 0x28, 0xc9, 0x4d, 0xb0, 0x1e, 0x01, 0x01, 0xab, 0x84, 0x5b, 0x14, 0xca,
  0x96, 0x01, 0xb5, 0xfa, 0xcc, 0x76, 0xa2, 0xbd, 0x19, 0xb7, 0x11, 0xa6, 0x49
]);
pub const SPEC_4de64f9bc715: BindingSpec = BindingSpec::new(
  ID_4de64f9bc715,
  BindingKind::Direct,
  ABI_4de64f9bc715,
  super::layouts_022::Layout_d8d0449e3146
);
impl Binding for Binding_4de64f9bc715 {
  const SPEC: BindingSpec = SPEC_4de64f9bc715;
}
