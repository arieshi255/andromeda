#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_302ad1ed6520;
pub const ID_302ad1ed6520: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventDispatcher",
  "RemoveEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventDispatcher.RemoveEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*)"
);
pub const ABI_302ad1ed6520: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0xd9, 0x29, 0x8b, 0x32, 0x44, 0xfc, 0xca, 0xdf, 0x3a, 0x15, 0xae, 0x87, 0x3e, 0x4b, 0x4d, 0xaf, 0x21, 0x7c,
  0xce, 0x36, 0x99, 0x5e, 0x2a, 0xa1, 0xb7, 0xf4, 0x2d, 0x85, 0xc9, 0xa7, 0xce
]);
pub const SPEC_302ad1ed6520: BindingSpec = BindingSpec::new(
  ID_302ad1ed6520,
  BindingKind::Direct,
  ABI_302ad1ed6520,
  super::layouts_022::Layout_d8d0449e3146
);
impl Binding for Binding_302ad1ed6520 {
  const SPEC: BindingSpec = SPEC_302ad1ed6520;
}

pub struct Binding_5cf5d919a4c7;
pub const ID_5cf5d919a4c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventListener",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*"
);
pub const ABI_5cf5d919a4c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xf1, 0x27, 0x46, 0xb3, 0xcd, 0xf1, 0x4f, 0x6c, 0x08, 0x76, 0xce, 0x6c, 0xf7, 0xf6, 0xef, 0x14, 0x66, 0xd5,
  0x10, 0x66, 0xac, 0x36, 0xad, 0xd9, 0x55, 0xd1, 0xe9, 0xb5, 0x53, 0x55, 0x0c
]);
pub const SPEC_5cf5d919a4c7: BindingSpec = BindingSpec::new(
  ID_5cf5d919a4c7,
  BindingKind::Virtual,
  ABI_5cf5d919a4c7,
  super::layouts_022::Layout_c2b3c7a518c3
);
impl Binding for Binding_5cf5d919a4c7 {
  const SPEC: BindingSpec = SPEC_5cf5d919a4c7;
}

pub struct Binding_f137ede4cc41;
pub const ID_f137ede4cc41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventManager",
  "ClearEvents",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventManager.ClearEvents"
);
pub const ABI_f137ede4cc41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xc2, 0x30, 0x47, 0x20, 0xaa, 0xa2, 0x66, 0xaa, 0x80, 0x67, 0x85, 0xb5, 0xd3, 0x98, 0xa4, 0xea, 0xe1, 0x63,
  0x09, 0x8c, 0x4c, 0x4f, 0xf8, 0x24, 0x4f, 0x94, 0x12, 0x68, 0x09, 0x6a, 0xfa
]);
pub const SPEC_f137ede4cc41: BindingSpec = BindingSpec::new(
  ID_f137ede4cc41,
  BindingKind::Direct,
  ABI_f137ede4cc41,
  super::layouts_022::Layout_538dfc9b6ec1
);
impl Binding for Binding_f137ede4cc41 {
  const SPEC: BindingSpec = SPEC_f137ede4cc41;
}

pub struct Binding_8e19d6f3a7f6;
pub const ID_8e19d6f3a7f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkExternalInterface",
  "CallHandler",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkExternalInterface.CallHandler(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_8e19d6f3a7f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x69, 0xd1, 0x3b, 0xcb, 0xab, 0x98, 0x74, 0x3c, 0x63, 0x90, 0xa0, 0xc8, 0x8a, 0x23, 0xec, 0x15, 0x74, 0x97,
  0x94, 0xc5, 0xfc, 0x8d, 0x4c, 0x81, 0xea, 0xf8, 0xc2, 0xcb, 0xb0, 0x41, 0xb2
]);
pub const SPEC_8e19d6f3a7f6: BindingSpec = BindingSpec::new(
  ID_8e19d6f3a7f6,
  BindingKind::Virtual,
  ABI_8e19d6f3a7f6,
  super::layouts_022::Layout_bcd4cacfbff2
);
impl Binding for Binding_8e19d6f3a7f6 {
  const SPEC: BindingSpec = SPEC_8e19d6f3a7f6;
}

pub struct Binding_e9e6e4c10548;
pub const ID_e9e6e4c10548: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkExternalInterface",
  "PlaySoundEffect",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkExternalInterface.PlaySoundEffect(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.Int32)"
);
pub const ABI_e9e6e4c10548: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x89, 0x82, 0x66, 0x44, 0x42, 0x30, 0x59, 0xa5, 0xf8, 0x15, 0x65, 0x8b, 0x23, 0xc9, 0xd4, 0x10, 0x58, 0xcf,
  0x29, 0xe4, 0x59, 0xcf, 0xf3, 0x14, 0x0c, 0x92, 0x67, 0x7a, 0x29, 0x8b, 0x43
]);
pub const SPEC_e9e6e4c10548: BindingSpec = BindingSpec::new(
  ID_e9e6e4c10548,
  BindingKind::Virtual,
  ABI_e9e6e4c10548,
  super::layouts_022::Layout_bcd4cacfbff2
);
impl Binding for Binding_e9e6e4c10548 {
  const SPEC: BindingSpec = SPEC_e9e6e4c10548;
}

pub struct Binding_48202c9ae893;
pub const ID_48202c9ae893: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontAnalyzerBase",
  "LayOutCharacter",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontAnalyzerBase.LayOutCharacter(System.Byte**,FFXIVClientStructs.FFXIV.Component.GUI.AtkFontAnalyzerState*)~System.Byte*"
);
pub const ABI_48202c9ae893: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0xe3, 0x92, 0x1c, 0xfd, 0xf9, 0xc9, 0x7d, 0x53, 0x8c, 0x28, 0xde, 0x81, 0x81, 0x57, 0x95, 0x59, 0x71, 0x13,
  0xfc, 0x09, 0x15, 0x14, 0x3a, 0x61, 0x9d, 0x37, 0x52, 0x0f, 0xf7, 0xf6, 0x56
]);
pub const SPEC_48202c9ae893: BindingSpec = BindingSpec::new(
  ID_48202c9ae893,
  BindingKind::Direct,
  ABI_48202c9ae893,
  super::layouts_022::Layout_17d5c1a4ed30
);
impl Binding for Binding_48202c9ae893 {
  const SPEC: BindingSpec = SPEC_48202c9ae893;
}

pub struct Binding_e78157cb1df3;
pub const ID_e78157cb1df3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontCodeModule",
  "FitUnits",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontCodeModule.FitUnits(System.Byte*,System.Int32,System.Int32,System.Int32*)~System.Int32"
);
pub const ABI_e78157cb1df3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0x0d, 0xb7, 0x00, 0xed, 0x2b, 0x6c, 0x55, 0xe5, 0xaf, 0x26, 0xbe, 0x69, 0x0a, 0x6d, 0xb8, 0x9c, 0xf6, 0x3f,
  0x22, 0x57, 0x97, 0xc1, 0xcf, 0x34, 0x25, 0x53, 0x3e, 0xb7, 0x90, 0x8d, 0x0b
]);
pub const SPEC_e78157cb1df3: BindingSpec = BindingSpec::new(
  ID_e78157cb1df3,
  BindingKind::Direct,
  ABI_e78157cb1df3,
  super::layouts_022::Layout_102b979fe137
);
impl Binding for Binding_e78157cb1df3 {
  const SPEC: BindingSpec = SPEC_e78157cb1df3;
}

pub struct Binding_bb2ffa28bc75;
pub const ID_bb2ffa28bc75: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontCodeModule",
  "SplitWord",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontCodeModule.SplitWord(System.Int32,System.Int32,System.Byte*,System.Byte*,System.Boolean)~System.UInt32"
);
pub const ABI_bb2ffa28bc75: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x09, 0xd9, 0x64, 0x0d, 0x29, 0x5c, 0x9c, 0x7b, 0xe4, 0x7a, 0x67, 0xd5, 0x95, 0x24, 0xb7, 0xf9, 0x19, 0x72,
  0x10, 0x6a, 0x5e, 0x5a, 0xeb, 0x9c, 0x2b, 0x8a, 0x96, 0x9e, 0xcf, 0x3f, 0xd2
]);
pub const SPEC_bb2ffa28bc75: BindingSpec = BindingSpec::new(
  ID_bb2ffa28bc75,
  BindingKind::Direct,
  ABI_bb2ffa28bc75,
  super::layouts_022::Layout_102b979fe137
);
impl Binding for Binding_bb2ffa28bc75 {
  const SPEC: BindingSpec = SPEC_bb2ffa28bc75;
}

pub struct Binding_71c2f3c9b2b6;
pub const ID_71c2f3c9b2b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontManager",
  "BuildFont",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.BuildFont(System.UInt16)~System.Int32"
);
pub const ABI_71c2f3c9b2b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x36, 0x2c, 0x7d, 0x86, 0x6a, 0x98, 0x8a, 0x4d, 0x36, 0x9a, 0xa5, 0xda, 0x83, 0xf9, 0x2d, 0x83, 0x66, 0x7f,
  0x78, 0x9e, 0x9e, 0xf2, 0x82, 0x66, 0x6b, 0x70, 0x1a, 0xb4, 0xc9, 0x40, 0xa5
]);
pub const SPEC_71c2f3c9b2b6: BindingSpec = BindingSpec::new(
  ID_71c2f3c9b2b6,
  BindingKind::Direct,
  ABI_71c2f3c9b2b6,
  super::layouts_022::Layout_6dc1e9f55095
);
impl Binding for Binding_71c2f3c9b2b6 {
  const SPEC: BindingSpec = SPEC_71c2f3c9b2b6;
}

pub struct Binding_c955a61cfcd2;
pub const ID_c955a61cfcd2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FontSet",
  "GetGlyph",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontSet.GetGlyph(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.Font*)~FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.Glyph*"
);
pub const ABI_c955a61cfcd2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xa0, 0xf0, 0x08, 0x7d, 0xc1, 0x07, 0x03, 0x42, 0x67, 0xf0, 0x8f, 0x2a, 0x0a, 0x69, 0xf2, 0x70, 0xf9, 0xc8,
  0x68, 0xf6, 0x52, 0x58, 0x27, 0x06, 0x18, 0x5a, 0xc7, 0xc4, 0x95, 0x48, 0x3b
]);
pub const SPEC_c955a61cfcd2: BindingSpec = BindingSpec::new(
  ID_c955a61cfcd2,
  BindingKind::Direct,
  ABI_c955a61cfcd2,
  super::layouts_022::Layout_7ef553780ea6
);
impl Binding for Binding_c955a61cfcd2 {
  const SPEC: BindingSpec = SPEC_c955a61cfcd2;
}

pub struct Binding_291eb4d27a70;
pub const ID_291eb4d27a70: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "FontSet",
  "PickFont",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontSet.PickFont(System.Boolean)~FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.Font*"
);
pub const ABI_291eb4d27a70: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xbf, 0x4b, 0x39, 0x58, 0xb1, 0xb6, 0xc3, 0xbd, 0x2a, 0x73, 0xe0, 0x2c, 0xff, 0xda, 0x96, 0x2e, 0x9c, 0xce,
  0xe8, 0x72, 0x40, 0xe8, 0xf9, 0x8c, 0x47, 0xc6, 0xe9, 0xd2, 0x2a, 0xa3, 0x84
]);
pub const SPEC_291eb4d27a70: BindingSpec = BindingSpec::new(
  ID_291eb4d27a70,
  BindingKind::Direct,
  ABI_291eb4d27a70,
  super::layouts_022::Layout_7ef553780ea6
);
impl Binding for Binding_291eb4d27a70 {
  const SPEC: BindingSpec = SPEC_291eb4d27a70;
}

pub struct Binding_5cffd538c5d8;
pub const ID_5cffd538c5d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontManager",
  "GameFontTable",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.GameFontTable~FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontTableEntry*"
);
pub const ABI_5cffd538c5d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0xf4, 0x0c, 0x77, 0x84, 0x88, 0x43, 0x92, 0x71, 0x42, 0x67, 0x51, 0x9a, 0xf7, 0x78, 0x48, 0x2a, 0xbe, 0x2d,
  0x81, 0x48, 0xb7, 0x82, 0x98, 0xf4, 0x50, 0xfa, 0xe1, 0x6f, 0x60, 0x9f, 0xaa
]);
pub const SPEC_5cffd538c5d8: BindingSpec = BindingSpec::new(
  ID_5cffd538c5d8,
  BindingKind::Static,
  ABI_5cffd538c5d8,
  super::layouts_022::Layout_6dc1e9f55095
);
impl Binding for Binding_5cffd538c5d8 {
  const SPEC: BindingSpec = SPEC_5cffd538c5d8;
}

pub struct Binding_76741cd3c81d;
pub const ID_76741cd3c81d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontManager",
  "LobbyFontTableHighResolution",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.LobbyFontTableHighResolution~FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontTableEntry*"
);
pub const ABI_76741cd3c81d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0xf1, 0x12, 0x7e, 0xa0, 0x2a, 0x41, 0xe0, 0xab, 0x2d, 0x0c, 0x58, 0x40, 0xe3, 0x0f, 0xca, 0xea, 0x63, 0xe4,
  0xda, 0x12, 0xcc, 0x02, 0x05, 0x6b, 0x59, 0xd5, 0x48, 0x1b, 0x33, 0x4e, 0x92
]);
pub const SPEC_76741cd3c81d: BindingSpec = BindingSpec::new(
  ID_76741cd3c81d,
  BindingKind::Static,
  ABI_76741cd3c81d,
  super::layouts_022::Layout_6dc1e9f55095
);
impl Binding for Binding_76741cd3c81d {
  const SPEC: BindingSpec = SPEC_76741cd3c81d;
}

pub struct Binding_07ae4059cfc0;
pub const ID_07ae4059cfc0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontManager",
  "LobbyFontTableStandardResolution",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.LobbyFontTableStandardResolution~FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.FontTableEntry*"
);
pub const ABI_07ae4059cfc0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0xe2, 0x15, 0x8d, 0x60, 0x92, 0x7d, 0xe7, 0x8f, 0xec, 0x74, 0x05, 0xc6, 0x87, 0x42, 0xf4, 0x6a, 0x89, 0xe6,
  0x4c, 0xb8, 0xb7, 0x76, 0xe1, 0x36, 0x40, 0x3c, 0x30, 0x95, 0x58, 0xe5, 0x75
]);
pub const SPEC_07ae4059cfc0: BindingSpec = BindingSpec::new(
  ID_07ae4059cfc0,
  BindingKind::Static,
  ABI_07ae4059cfc0,
  super::layouts_022::Layout_6dc1e9f55095
);
impl Binding for Binding_07ae4059cfc0 {
  const SPEC: BindingSpec = SPEC_07ae4059cfc0;
}

pub struct Binding_fb9b676ba8bb;
pub const ID_fb9b676ba8bb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkFontManager",
  "UnloadFonts",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkFontManager.UnloadFonts~System.Int32"
);
pub const ABI_fb9b676ba8bb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x95, 0x12, 0x6e, 0x4d, 0x73, 0x29, 0xd9, 0x98, 0xc6, 0xcb, 0xe9, 0x9c, 0xa0, 0x5f, 0xdf, 0x51, 0xb7, 0x34,
  0xd6, 0x11, 0x4a, 0x3a, 0x7c, 0x8f, 0x16, 0x92, 0x07, 0xc3, 0x05, 0x9d, 0xa1
]);
pub const SPEC_fb9b676ba8bb: BindingSpec = BindingSpec::new(
  ID_fb9b676ba8bb,
  BindingKind::Direct,
  ABI_fb9b676ba8bb,
  super::layouts_022::Layout_6dc1e9f55095
);
impl Binding for Binding_fb9b676ba8bb {
  const SPEC: BindingSpec = SPEC_fb9b676ba8bb;
}

pub struct Binding_c46d4df553b3;
pub const ID_c46d4df553b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkImageNode",
  "LoadIconTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkImageNode.LoadIconTexture(System.UInt32,System.Int32)"
);
pub const ABI_c46d4df553b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xbf, 0x3b, 0x6b, 0xcc, 0x6c, 0x4b, 0x45, 0xad, 0xd1, 0x74, 0x84, 0xed, 0xff, 0xd0, 0xe8, 0x56, 0xf2, 0xb2,
  0x65, 0x98, 0xe2, 0x25, 0x70, 0x66, 0x53, 0x3d, 0xf8, 0x77, 0x39, 0x50, 0xa3
]);
pub const SPEC_c46d4df553b3: BindingSpec = BindingSpec::new(
  ID_c46d4df553b3,
  BindingKind::Direct,
  ABI_c46d4df553b3,
  super::layouts_022::Layout_733ee526ebff
);
impl Binding for Binding_c46d4df553b3 {
  const SPEC: BindingSpec = SPEC_c46d4df553b3;
}

pub struct Binding_17a31949fcd4;
pub const ID_17a31949fcd4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkImageNode",
  "UnloadTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkImageNode.UnloadTexture"
);
pub const ABI_17a31949fcd4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x03, 0x13, 0xc6, 0x0c, 0x46, 0x18, 0xa2, 0x37, 0xc5, 0xb2, 0xa0, 0x79, 0x1b, 0xf7, 0x82, 0x1e, 0x0c, 0x5c,
  0xf9, 0xef, 0x20, 0xf5, 0x60, 0x18, 0x2d, 0xd5, 0xfd, 0x11, 0x90, 0xba, 0x3c
]);
pub const SPEC_17a31949fcd4: BindingSpec = BindingSpec::new(
  ID_17a31949fcd4,
  BindingKind::Direct,
  ABI_17a31949fcd4,
  super::layouts_022::Layout_733ee526ebff
);
impl Binding for Binding_17a31949fcd4 {
  const SPEC: BindingSpec = SPEC_17a31949fcd4;
}

pub struct Binding_a3941c042ed9;
pub const ID_a3941c042ed9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkInputManager",
  "HandleFocus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkInputManager.HandleFocus(FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkUnitManager*,FFXIVClientStructs.FFXIV.Component.GUI.AtkInputManager.FocusEntry*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventDispatcher.Event*)~System.Boolean"
);
pub const ABI_a3941c042ed9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x4c, 0x72, 0x9a, 0x5c, 0x03, 0xfc, 0x16, 0xcb, 0x9d, 0x2b, 0x30, 0x04, 0xe9, 0xc1, 0x62, 0x90, 0xa9, 0xc4,
  0xde, 0xc0, 0xc6, 0xcc, 0xd5, 0xfe, 0x2b, 0xcd, 0x9e, 0x6d, 0x9f, 0x47, 0x2e
]);
pub const SPEC_a3941c042ed9: BindingSpec = BindingSpec::new(
  ID_a3941c042ed9,
  BindingKind::Direct,
  ABI_a3941c042ed9,
  super::layouts_022::Layout_f01d9ef4b193
);
impl Binding for Binding_a3941c042ed9 {
  const SPEC: BindingSpec = SPEC_a3941c042ed9;
}

pub struct Binding_78c3f3a5f6fe;
pub const ID_78c3f3a5f6fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkInputManager",
  "HandleInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkInputManager.HandleInput(FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitManager*,FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionManager*)"
);
pub const ABI_78c3f3a5f6fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x6e, 0x01, 0x24, 0x9d, 0x3e, 0xbd, 0x69, 0xe8, 0xc3, 0xf6, 0xf8, 0x9f, 0x97, 0x3c, 0x76, 0xff, 0x43, 0x34,
  0x31, 0xa1, 0x59, 0xc4, 0x90, 0xae, 0xcd, 0x7d, 0x59, 0xa1, 0xc4, 0x95, 0x83
]);
pub const SPEC_78c3f3a5f6fe: BindingSpec = BindingSpec::new(
  ID_78c3f3a5f6fe,
  BindingKind::Direct,
  ABI_78c3f3a5f6fe,
  super::layouts_022::Layout_f01d9ef4b193
);
impl Binding for Binding_78c3f3a5f6fe {
  const SPEC: BindingSpec = SPEC_78c3f3a5f6fe;
}

pub struct Binding_d218e08f0bde;
pub const ID_d218e08f0bde: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkInputManager",
  "SetFocus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkInputManager.SetFocus(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*,System.Int32)~System.Boolean"
);
pub const ABI_d218e08f0bde: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x41, 0x3e, 0xc7, 0x60, 0x5b, 0x7c, 0xd2, 0x31, 0x0f, 0x12, 0xf4, 0x3b, 0x74, 0x39, 0x03, 0x42, 0x72, 0xb1, 0x5a,
  0x70, 0x6a, 0xf6, 0xc1, 0x43, 0x52, 0x88, 0x2b, 0xc0, 0xa2, 0x94, 0x6c, 0xe7
]);
pub const SPEC_d218e08f0bde: BindingSpec = BindingSpec::new(
  ID_d218e08f0bde,
  BindingKind::Direct,
  ABI_d218e08f0bde,
  super::layouts_022::Layout_f01d9ef4b193
);
impl Binding for Binding_d218e08f0bde {
  const SPEC: BindingSpec = SPEC_d218e08f0bde;
}

pub struct Binding_445cde7d4947;
pub const ID_445cde7d4947: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkManagedInterface",
  "GetManagedUnitBase",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface.GetManagedUnitBase~FFXIVClientStructs.FFXIV.Component.GUI.AtkUnitBase*"
);
pub const ABI_445cde7d4947: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe2, 0x2f, 0x56, 0x63, 0x72, 0x4b, 0xec, 0xd4, 0x34, 0xdd, 0xcf, 0x8e, 0x6b, 0xc6, 0x33, 0xb4, 0x10, 0x7b, 0xd1,
  0xaf, 0x55, 0x51, 0xa9, 0x3d, 0xc4, 0xdf, 0xab, 0x9f, 0x67, 0x32, 0x5b, 0xac
]);
pub const SPEC_445cde7d4947: BindingSpec = BindingSpec::new(
  ID_445cde7d4947,
  BindingKind::Virtual,
  ABI_445cde7d4947,
  super::layouts_022::Layout_c66f5dea53d2
);
impl Binding for Binding_445cde7d4947 {
  const SPEC: BindingSpec = SPEC_445cde7d4947;
}

pub struct Binding_dd02d60008f3;
pub const ID_dd02d60008f3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkManagedInterface",
  "ManagedHide",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface.ManagedHide"
);
pub const ABI_dd02d60008f3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x6f, 0xe3, 0xbc, 0x8f, 0xba, 0x62, 0xab, 0xae, 0x97, 0x25, 0xf6, 0xd6, 0xb5, 0x01, 0x7e, 0xf3, 0x56, 0x71,
  0x84, 0xca, 0xb9, 0x23, 0x40, 0x3c, 0x5b, 0x00, 0x82, 0xf2, 0x00, 0xca, 0xd9
]);
pub const SPEC_dd02d60008f3: BindingSpec = BindingSpec::new(
  ID_dd02d60008f3,
  BindingKind::Virtual,
  ABI_dd02d60008f3,
  super::layouts_022::Layout_c66f5dea53d2
);
impl Binding for Binding_dd02d60008f3 {
  const SPEC: BindingSpec = SPEC_dd02d60008f3;
}

pub struct Binding_1243c5d1f4ea;
pub const ID_1243c5d1f4ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkManagedInterface",
  "ManagedInvoke",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkManagedInterface.ManagedInvoke(System.Int32,System.Void*,FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)~System.Boolean"
);
pub const ABI_1243c5d1f4ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x88, 0xa6, 0x79, 0xfa, 0xdd, 0x9e, 0x95, 0xe1, 0x60, 0x05, 0x18, 0xe6, 0x5f, 0xbf, 0x54, 0x52, 0x0b, 0xff,
  0x4b, 0x3c, 0xda, 0x12, 0x34, 0x08, 0x43, 0x33, 0x2d, 0x53, 0xad, 0x34, 0x55
]);
pub const SPEC_1243c5d1f4ea: BindingSpec = BindingSpec::new(
  ID_1243c5d1f4ea,
  BindingKind::Virtual,
  ABI_1243c5d1f4ea,
  super::layouts_022::Layout_c66f5dea53d2
);
impl Binding for Binding_1243c5d1f4ea {
  const SPEC: BindingSpec = SPEC_1243c5d1f4ea;
}

pub struct Binding_74e34cb1cde8;
pub const ID_74e34cb1cde8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "HandleAddonAgentCallback",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.HandleAddonAgentCallback(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_74e34cb1cde8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0xd0, 0xca, 0xc6, 0x69, 0x62, 0x6a, 0x65, 0x9a, 0x44, 0x1f, 0xaf, 0xd0, 0x95, 0xf2, 0xc9, 0x76, 0x4b, 0x9c,
  0x35, 0x47, 0xcc, 0x19, 0xfe, 0x08, 0x0e, 0x0a, 0x65, 0xc8, 0xe9, 0xd5, 0x33
]);
pub const SPEC_74e34cb1cde8: BindingSpec = BindingSpec::new(
  ID_74e34cb1cde8,
  BindingKind::Direct,
  ABI_74e34cb1cde8,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_74e34cb1cde8 {
  const SPEC: BindingSpec = SPEC_74e34cb1cde8;
}

pub struct Binding_f873051ad85a;
pub const ID_f873051ad85a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "HandleInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.HandleInput(FFXIVClientStructs.FFXIV.Client.UI.UIInputData*,System.Boolean)~System.Byte"
);
pub const ABI_f873051ad85a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x21, 0xc9, 0x0c, 0x82, 0x2b, 0xab, 0xc3, 0x18, 0x7b, 0xc0, 0x03, 0x33, 0x65, 0x92, 0xb5, 0x53, 0xa1, 0x44,
  0x5a, 0x1f, 0x0e, 0x32, 0xf8, 0x68, 0xcf, 0xf8, 0x22, 0xca, 0xe0, 0x08, 0x08
]);
pub const SPEC_f873051ad85a: BindingSpec = BindingSpec::new(
  ID_f873051ad85a,
  BindingKind::Direct,
  ABI_f873051ad85a,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_f873051ad85a {
  const SPEC: BindingSpec = SPEC_f873051ad85a;
}

pub struct Binding_01e3b0cfdfe6;
pub const ID_01e3b0cfdfe6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "IsAddonFocused",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.IsAddonFocused(System.UInt32)~System.Boolean"
);
pub const ABI_01e3b0cfdfe6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xba, 0x85, 0xbc, 0xce, 0xff, 0x07, 0x0a, 0x7d, 0x86, 0x08, 0xb9, 0xe4, 0x98, 0x0c, 0xea, 0xab, 0xc5, 0xf7,
  0x93, 0x87, 0x60, 0xe7, 0x79, 0xff, 0x11, 0xcf, 0x2d, 0x1f, 0x09, 0x2a, 0xd7
]);
pub const SPEC_01e3b0cfdfe6: BindingSpec = BindingSpec::new(
  ID_01e3b0cfdfe6,
  BindingKind::Virtual,
  ABI_01e3b0cfdfe6,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_01e3b0cfdfe6 {
  const SPEC: BindingSpec = SPEC_01e3b0cfdfe6;
}

pub struct Binding_e688e87390e1;
pub const ID_e688e87390e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "IsTextInputActive",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.IsTextInputActive~System.Boolean"
);
pub const ABI_e688e87390e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0xa3, 0xf7, 0x02, 0x06, 0x06, 0x01, 0xd3, 0xfd, 0x91, 0xd0, 0xfd, 0x5e, 0x7b, 0x5b, 0x84, 0x5b, 0x60, 0x88,
  0xd7, 0xf4, 0x2e, 0x76, 0xfa, 0xc6, 0x8d, 0x4a, 0xfa, 0x5f, 0xf7, 0xed, 0xb0
]);
pub const SPEC_e688e87390e1: BindingSpec = BindingSpec::new(
  ID_e688e87390e1,
  BindingKind::Direct,
  ABI_e688e87390e1,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_e688e87390e1 {
  const SPEC: BindingSpec = SPEC_e688e87390e1;
}

pub struct Binding_6e17ecfe70a5;
pub const ID_6e17ecfe70a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "SetAddonDepthLayer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.SetAddonDepthLayer(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_6e17ecfe70a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x9d, 0x09, 0x74, 0x1c, 0x4e, 0x19, 0xf2, 0xec, 0xbc, 0x7a, 0x9f, 0xe4, 0x85, 0xb5, 0xcd, 0x73, 0x16, 0x2c,
  0xf2, 0x44, 0xdc, 0x6c, 0xae, 0x47, 0xee, 0xf3, 0x44, 0x16, 0x42, 0x60, 0x7e
]);
pub const SPEC_6e17ecfe70a5: BindingSpec = BindingSpec::new(
  ID_6e17ecfe70a5,
  BindingKind::Virtual,
  ABI_6e17ecfe70a5,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_6e17ecfe70a5 {
  const SPEC: BindingSpec = SPEC_6e17ecfe70a5;
}

pub struct Binding_0675bd500ca0;
pub const ID_0675bd500ca0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModule",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModule.Update(System.Single)"
);
pub const ABI_0675bd500ca0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x8e, 0xfc, 0xde, 0x0e, 0x03, 0x87, 0x12, 0x05, 0x0e, 0x97, 0x7c, 0x9b, 0x40, 0x1b, 0x0c, 0x19, 0x93, 0xd7,
  0xf3, 0x07, 0x57, 0x09, 0x5c, 0xe2, 0x59, 0x44, 0x18, 0xc3, 0x98, 0xc7, 0x31
]);
pub const SPEC_0675bd500ca0: BindingSpec = BindingSpec::new(
  ID_0675bd500ca0,
  BindingKind::Virtual,
  ABI_0675bd500ca0,
  super::layouts_023::Layout_34ec7b8fe97d
);
impl Binding for Binding_0675bd500ca0 {
  const SPEC: BindingSpec = SPEC_0675bd500ca0;
}

pub struct Binding_b0b2b16ba211;
pub const ID_b0b2b16ba211: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleEvent",
  "CallHandler",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleEvent.CallHandler(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_b0b2b16ba211: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0xb5, 0x84, 0x75, 0x09, 0xa9, 0x09, 0xfb, 0x25, 0xd6, 0xf6, 0x89, 0x3e, 0xc8, 0x9b, 0xcf, 0x10, 0x4a, 0x09,
  0x28, 0x12, 0x7a, 0x26, 0xd6, 0x5c, 0x52, 0x6c, 0xe9, 0xda, 0x28, 0xa5, 0x13
]);
pub const SPEC_b0b2b16ba211: BindingSpec = BindingSpec::new(
  ID_b0b2b16ba211,
  BindingKind::Virtual,
  ABI_b0b2b16ba211,
  super::layouts_023::Layout_027155ce2413
);
impl Binding for Binding_b0b2b16ba211 {
  const SPEC: BindingSpec = SPEC_b0b2b16ba211;
}

pub struct Binding_ddb6b8b77bf0;
pub const ID_ddb6b8b77bf0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventInterface",
  "ReceiveEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface.ReceiveEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,System.UInt64)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_ddb6b8b77bf0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x73, 0xb8, 0x68, 0xa6, 0x3d, 0xee, 0xe4, 0x9f, 0x7a, 0xd1, 0x77, 0xd4, 0xf4, 0xb6, 0x16, 0xdf, 0x38, 0x7b,
  0x19, 0x23, 0xfa, 0x7c, 0xc9, 0x06, 0xcf, 0x8a, 0x59, 0x26, 0x07, 0x0e, 0x6c
]);
pub const SPEC_ddb6b8b77bf0: BindingSpec = BindingSpec::new(
  ID_ddb6b8b77bf0,
  BindingKind::Virtual,
  ABI_ddb6b8b77bf0,
  super::layouts_023::Layout_f21f224ade32
);
impl Binding for Binding_ddb6b8b77bf0 {
  const SPEC: BindingSpec = SPEC_ddb6b8b77bf0;
}

pub struct Binding_f4558cc479a0;
pub const ID_f4558cc479a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventInterface",
  "ReceiveEventWithResult",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface.ReceiveEventWithResult(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,System.UInt64)~FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*"
);
pub const ABI_f4558cc479a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x49, 0x95, 0xbd, 0xf8, 0x09, 0x6b, 0x45, 0x75, 0x19, 0xa5, 0x09, 0xae, 0x79, 0xd5, 0x19, 0x38, 0xb6, 0xa3,
  0x13, 0x6f, 0x37, 0x63, 0x4c, 0x0d, 0x70, 0x3a, 0xae, 0xcd, 0x78, 0x06, 0x86
]);
pub const SPEC_f4558cc479a0: BindingSpec = BindingSpec::new(
  ID_f4558cc479a0,
  BindingKind::Virtual,
  ABI_f4558cc479a0,
  super::layouts_023::Layout_f21f224ade32
);
impl Binding for Binding_f4558cc479a0 {
  const SPEC: BindingSpec = SPEC_f4558cc479a0;
}

pub struct Binding_02ee569aa067;
pub const ID_02ee569aa067: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ClearExtendArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ClearExtendArrayData(System.Int32)"
);
pub const ABI_02ee569aa067: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x94, 0xf6, 0xbc, 0x94, 0xb6, 0xdb, 0x14, 0x46, 0x87, 0x2a, 0x28, 0x78, 0x2b, 0x70, 0xe7, 0xa3, 0x7d, 0x3a,
  0x70, 0xce, 0x31, 0xda, 0x6b, 0x84, 0x61, 0x09, 0x49, 0xd1, 0x12, 0xd6, 0xe9
]);
pub const SPEC_02ee569aa067: BindingSpec = BindingSpec::new(
  ID_02ee569aa067,
  BindingKind::Virtual,
  ABI_02ee569aa067,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_02ee569aa067 {
  const SPEC: BindingSpec = SPEC_02ee569aa067;
}

pub struct Binding_9192008e061a;
pub const ID_9192008e061a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ClearFocus",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ClearFocus"
);
pub const ABI_9192008e061a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0xea, 0xb8, 0xe0, 0xf2, 0xc4, 0x43, 0x33, 0x77, 0xe8, 0xa8, 0x99, 0x88, 0x53, 0xb0, 0x06, 0xf3, 0x45, 0x7b,
  0x3f, 0x9d, 0x1b, 0xfb, 0x52, 0x2d, 0x53, 0xfb, 0x49, 0x5c, 0x75, 0x0d, 0x30
]);
pub const SPEC_9192008e061a: BindingSpec = BindingSpec::new(
  ID_9192008e061a,
  BindingKind::Virtual,
  ABI_9192008e061a,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_9192008e061a {
  const SPEC: BindingSpec = SPEC_9192008e061a;
}

pub struct Binding_490b68ac53f7;
pub const ID_490b68ac53f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ClearNumberArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ClearNumberArrayData(System.Int32)"
);
pub const ABI_490b68ac53f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x24, 0xcc, 0xdb, 0xc5, 0x36, 0x88, 0x5c, 0x7b, 0x97, 0x4a, 0xc3, 0xff, 0xe9, 0x0a, 0xfc, 0xfa, 0xd1, 0x88,
  0x74, 0x07, 0xcb, 0x38, 0x91, 0x41, 0x32, 0xfc, 0x1a, 0x23, 0x8c, 0xa9, 0xc3
]);
pub const SPEC_490b68ac53f7: BindingSpec = BindingSpec::new(
  ID_490b68ac53f7,
  BindingKind::Virtual,
  ABI_490b68ac53f7,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_490b68ac53f7 {
  const SPEC: BindingSpec = SPEC_490b68ac53f7;
}

pub struct Binding_19fce569bba2;
pub const ID_19fce569bba2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ClearStringArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ClearStringArrayData(System.Int32)"
);
pub const ABI_19fce569bba2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xdf, 0x44, 0x58, 0xf0, 0x63, 0x3a, 0x4e, 0xa4, 0xa0, 0xe9, 0xd5, 0x8d, 0x2c, 0xbd, 0xef, 0x33, 0x0d, 0xff,
  0x04, 0x86, 0xac, 0x79, 0x26, 0xd8, 0x81, 0x96, 0xf4, 0xf2, 0xdc, 0x2f, 0x9b
]);
pub const SPEC_19fce569bba2: BindingSpec = BindingSpec::new(
  ID_19fce569bba2,
  BindingKind::Virtual,
  ABI_19fce569bba2,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_19fce569bba2 {
  const SPEC: BindingSpec = SPEC_19fce569bba2;
}

pub struct Binding_2293a4a2ea90;
pub const ID_2293a4a2ea90: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "CloseAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.CloseAddon(System.UInt32)~System.Boolean"
);
pub const ABI_2293a4a2ea90: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0x4b, 0x0a, 0x07, 0x80, 0x98, 0x45, 0x9a, 0xe4, 0x56, 0x76, 0xab, 0xb4, 0x6d, 0x07, 0x53, 0x6a, 0xcf, 0x7c,
  0xc5, 0x67, 0x0f, 0x2b, 0x88, 0x8c, 0x08, 0x76, 0x49, 0x6d, 0x9f, 0x4a, 0x3d
]);
pub const SPEC_2293a4a2ea90: BindingSpec = BindingSpec::new(
  ID_2293a4a2ea90,
  BindingKind::Virtual,
  ABI_2293a4a2ea90,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_2293a4a2ea90 {
  const SPEC: BindingSpec = SPEC_2293a4a2ea90;
}

pub struct Binding_e73b1d61b93b;
pub const ID_e73b1d61b93b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface*"
);
pub const ABI_e73b1d61b93b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x95, 0xb8, 0x76, 0x9e, 0xd7, 0x9f, 0xa6, 0x8c, 0x98, 0x05, 0x8c, 0x18, 0x5b, 0x70, 0xc6, 0x04, 0xa9, 0xeb,
  0x05, 0xdf, 0x24, 0xc9, 0x18, 0x10, 0x7a, 0xcf, 0xd5, 0x01, 0x84, 0x65, 0x64
]);
pub const SPEC_e73b1d61b93b: BindingSpec = BindingSpec::new(
  ID_e73b1d61b93b,
  BindingKind::Virtual,
  ABI_e73b1d61b93b,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_e73b1d61b93b {
  const SPEC: BindingSpec = SPEC_e73b1d61b93b;
}

pub struct Binding_06a7ae334ccc;
pub const ID_06a7ae334ccc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "FocusAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.FocusAddon(System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_06a7ae334ccc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0x4b, 0xba, 0xb6, 0xf0, 0x08, 0x3d, 0x1e, 0xc5, 0x6c, 0x9b, 0xae, 0x8b, 0xb5, 0x59, 0x92, 0xe2, 0xf9, 0xa2,
  0xbd, 0x66, 0x69, 0x56, 0x12, 0xbc, 0x4b, 0x8c, 0xc0, 0xe2, 0xb1, 0x82, 0xce
]);
pub const SPEC_06a7ae334ccc: BindingSpec = BindingSpec::new(
  ID_06a7ae334ccc,
  BindingKind::Virtual,
  ABI_06a7ae334ccc,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_06a7ae334ccc {
  const SPEC: BindingSpec = SPEC_06a7ae334ccc;
}

pub struct Binding_1f26ae60f295;
pub const ID_1f26ae60f295: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "GetExtendArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.GetExtendArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.ExtendArrayData*"
);
pub const ABI_1f26ae60f295: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe5, 0x3e, 0xb4, 0x21, 0x71, 0x56, 0x7d, 0xcd, 0x0f, 0x38, 0xe4, 0x79, 0x93, 0x4e, 0xfb, 0x7a, 0x11, 0xb6, 0x47,
  0x3d, 0x55, 0x3d, 0x24, 0x18, 0x7d, 0x99, 0x3f, 0x71, 0x42, 0xa1, 0x27, 0x25
]);
pub const SPEC_1f26ae60f295: BindingSpec = BindingSpec::new(
  ID_1f26ae60f295,
  BindingKind::Virtual,
  ABI_1f26ae60f295,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_1f26ae60f295 {
  const SPEC: BindingSpec = SPEC_1f26ae60f295;
}

pub struct Binding_d3eabbc48cee;
pub const ID_d3eabbc48cee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "GetNumberArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.GetNumberArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*"
);
pub const ABI_d3eabbc48cee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x9c, 0x99, 0x98, 0xd0, 0x48, 0x4e, 0x5c, 0x4f, 0x25, 0xd1, 0x62, 0x58, 0xd0, 0xe9, 0x91, 0x01, 0xb7, 0xdc,
  0xe7, 0x26, 0xfb, 0x3c, 0x6f, 0x94, 0x39, 0x87, 0x70, 0x14, 0x86, 0x5a, 0x08
]);
pub const SPEC_d3eabbc48cee: BindingSpec = BindingSpec::new(
  ID_d3eabbc48cee,
  BindingKind::Virtual,
  ABI_d3eabbc48cee,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_d3eabbc48cee {
  const SPEC: BindingSpec = SPEC_d3eabbc48cee;
}

pub struct Binding_43d0793527e4;
pub const ID_43d0793527e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "GetSoftKeyboardDeviceInterface",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.GetSoftKeyboardDeviceInterface~FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface*"
);
pub const ABI_43d0793527e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0x68, 0xd7, 0x31, 0xaf, 0x29, 0x60, 0xbc, 0x27, 0x4f, 0x23, 0x49, 0x78, 0xc4, 0x22, 0xe5, 0x4c, 0xbf, 0x37,
  0x0a, 0x18, 0x9e, 0xeb, 0x73, 0xe1, 0xe3, 0xe0, 0x83, 0x39, 0x59, 0x80, 0x68
]);
pub const SPEC_43d0793527e4: BindingSpec = BindingSpec::new(
  ID_43d0793527e4,
  BindingKind::Virtual,
  ABI_43d0793527e4,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_43d0793527e4 {
  const SPEC: BindingSpec = SPEC_43d0793527e4;
}

pub struct Binding_627c8ed4918d;
pub const ID_627c8ed4918d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "GetStringArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.GetStringArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*"
);
pub const ABI_627c8ed4918d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0x78, 0xc1, 0xad, 0x7a, 0x96, 0x48, 0xaf, 0xdd, 0xaf, 0x8b, 0x84, 0x09, 0xca, 0x3d, 0x49, 0xbb, 0x2c, 0x68,
  0x2a, 0x47, 0x5d, 0xa4, 0xae, 0xa2, 0x54, 0x5d, 0x08, 0x8f, 0x2e, 0x35, 0x99
]);
pub const SPEC_627c8ed4918d: BindingSpec = BindingSpec::new(
  ID_627c8ed4918d,
  BindingKind::Virtual,
  ABI_627c8ed4918d,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_627c8ed4918d {
  const SPEC: BindingSpec = SPEC_627c8ed4918d;
}

pub struct Binding_63ebd8ac883d;
pub const ID_63ebd8ac883d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "IsAddonReady",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.IsAddonReady(System.UInt32)~System.Boolean"
);
pub const ABI_63ebd8ac883d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0xb2, 0xfc, 0x95, 0xdc, 0x98, 0x1c, 0x39, 0x12, 0x1b, 0xf7, 0xbd, 0x2c, 0xa5, 0xea, 0x7a, 0x02, 0x0c, 0xfe,
  0x07, 0xb8, 0x63, 0x01, 0xeb, 0xf5, 0xdd, 0x5f, 0xc3, 0xe7, 0x04, 0x62, 0x12
]);
pub const SPEC_63ebd8ac883d: BindingSpec = BindingSpec::new(
  ID_63ebd8ac883d,
  BindingKind::Virtual,
  ABI_63ebd8ac883d,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_63ebd8ac883d {
  const SPEC: BindingSpec = SPEC_63ebd8ac883d;
}

pub struct Binding_e3ba47fe7632;
pub const ID_e3ba47fe7632: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "IsCursorVisible",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.IsCursorVisible~System.Boolean"
);
pub const ABI_e3ba47fe7632: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xe3, 0x89, 0xee, 0xe1, 0xad, 0xb6, 0xa0, 0x5f, 0xad, 0x51, 0x8d, 0x09, 0x3b, 0xea, 0xc7, 0x74, 0x9b, 0xde,
  0x53, 0x5a, 0x13, 0xf0, 0xc0, 0x6b, 0xd6, 0xa6, 0x80, 0x3a, 0x03, 0x80, 0xe7
]);
pub const SPEC_e3ba47fe7632: BindingSpec = BindingSpec::new(
  ID_e3ba47fe7632,
  BindingKind::Virtual,
  ABI_e3ba47fe7632,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_e3ba47fe7632 {
  const SPEC: BindingSpec = SPEC_e3ba47fe7632;
}

pub struct Binding_156cea06011e;
pub const ID_156cea06011e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "IsUIReady",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.IsUIReady(System.Boolean)~System.Boolean"
);
pub const ABI_156cea06011e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3c, 0x4f, 0x6f, 0x33, 0x7a, 0xa1, 0x62, 0xa2, 0xb5, 0xdc, 0x9a, 0xd9, 0x38, 0xff, 0xc0, 0x24, 0x2f, 0xf7, 0x80,
  0x36, 0x22, 0x6c, 0x01, 0x82, 0xea, 0xdf, 0x31, 0xf0, 0x33, 0x5a, 0x15, 0x19
]);
pub const SPEC_156cea06011e: BindingSpec = BindingSpec::new(
  ID_156cea06011e,
  BindingKind::Virtual,
  ABI_156cea06011e,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_156cea06011e {
  const SPEC: BindingSpec = SPEC_156cea06011e;
}

pub struct Binding_dd235fa39054;
pub const ID_dd235fa39054: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "RefreshAddon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.RefreshAddon(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_dd235fa39054: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x27, 0xf2, 0xba, 0xfd, 0xf4, 0xc0, 0x3a, 0xd9, 0xdc, 0x13, 0x23, 0x1c, 0x3c, 0xed, 0xb4, 0x2c, 0x9e, 0xaa,
  0xad, 0x21, 0x6a, 0xfd, 0xb7, 0xef, 0x7c, 0x79, 0xa7, 0x23, 0xda, 0x97, 0x49
]);
pub const SPEC_dd235fa39054: BindingSpec = BindingSpec::new(
  ID_dd235fa39054,
  BindingKind::Virtual,
  ABI_dd235fa39054,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_dd235fa39054 {
  const SPEC: BindingSpec = SPEC_dd235fa39054;
}

pub struct Binding_ffbe0d3ebe43;
pub const ID_ffbe0d3ebe43: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ResetNumberArrayDataSubscribers",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ResetNumberArrayDataSubscribers(System.Int32)"
);
pub const ABI_ffbe0d3ebe43: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0x18, 0x16, 0x24, 0xa9, 0x0e, 0xf1, 0xd0, 0xaf, 0x0c, 0x24, 0x3f, 0x24, 0xe0, 0xca, 0xd3, 0x54, 0x2a, 0x7a,
  0xc2, 0xf3, 0x24, 0x4f, 0xae, 0xa8, 0x9a, 0x8d, 0x4d, 0xdf, 0x01, 0x19, 0x77
]);
pub const SPEC_ffbe0d3ebe43: BindingSpec = BindingSpec::new(
  ID_ffbe0d3ebe43,
  BindingKind::Virtual,
  ABI_ffbe0d3ebe43,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_ffbe0d3ebe43 {
  const SPEC: BindingSpec = SPEC_ffbe0d3ebe43;
}

pub struct Binding_c5621f4afe5a;
pub const ID_c5621f4afe5a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "ResetStringArrayDataSubscribers",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.ResetStringArrayDataSubscribers(System.Int32)"
);
pub const ABI_c5621f4afe5a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x5d, 0xdd, 0xb3, 0x06, 0xdf, 0x3b, 0x15, 0xb3, 0x44, 0xd8, 0x02, 0x5e, 0xd9, 0xd2, 0xe2, 0xac, 0xd8, 0x4e,
  0x58, 0x33, 0x81, 0x6f, 0x78, 0x00, 0x81, 0x98, 0x0c, 0x03, 0x78, 0xa9, 0xae
]);
pub const SPEC_c5621f4afe5a: BindingSpec = BindingSpec::new(
  ID_c5621f4afe5a,
  BindingKind::Virtual,
  ABI_c5621f4afe5a,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_c5621f4afe5a {
  const SPEC: BindingSpec = SPEC_c5621f4afe5a;
}

pub struct Binding_7447cb6f5073;
pub const ID_7447cb6f5073: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkModuleInterface",
  "SetAddonVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.SetAddonVisibility(System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_7447cb6f5073: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0xe8, 0x13, 0x62, 0x5c, 0x71, 0x2f, 0x3b, 0x35, 0xbf, 0x4a, 0x78, 0x08, 0x67, 0x7b, 0x58, 0x75, 0xfe, 0x86,
  0x7a, 0x1c, 0x06, 0x6b, 0x77, 0x53, 0x59, 0xa2, 0x83, 0xfc, 0xf9, 0xac, 0xc8
]);
pub const SPEC_7447cb6f5073: BindingSpec = BindingSpec::new(
  ID_7447cb6f5073,
  BindingKind::Virtual,
  ABI_7447cb6f5073,
  super::layouts_023::Layout_d0c37d0c793b
);
impl Binding for Binding_7447cb6f5073 {
  const SPEC: BindingSpec = SPEC_7447cb6f5073;
}
