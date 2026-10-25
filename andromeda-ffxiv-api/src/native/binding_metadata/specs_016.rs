#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_0c097fcefc9a;
pub const ID_0c097fcefc9a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSModuleBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSModuleBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSModuleBase*"
);
pub const ABI_0c097fcefc9a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xe9, 0x2c, 0xb5, 0xc3, 0x16, 0x14, 0xec, 0xb7, 0x2a, 0x87, 0x46, 0x85, 0xd9, 0x1f, 0x5a, 0x33, 0x8a, 0x94,
  0x32, 0x55, 0x55, 0xdf, 0x77, 0x18, 0x1e, 0x0d, 0xe4, 0xef, 0x59, 0x0e, 0x75
]);
pub const SPEC_0c097fcefc9a: BindingSpec = BindingSpec::new(
  ID_0c097fcefc9a,
  BindingKind::Virtual,
  ABI_0c097fcefc9a,
  super::layouts_006::Layout_dee676e8f9d4
);
impl Binding for Binding_0c097fcefc9a {
  const SPEC: BindingSpec = SPEC_0c097fcefc9a;
}

pub struct Binding_f17b351d7937;
pub const ID_f17b351d7937: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSModuleBase",
  "ProcessPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSModuleBase.ProcessPacket(System.Byte*)~System.Boolean"
);
pub const ABI_f17b351d7937: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xb3, 0xa1, 0x6a, 0x97, 0x73, 0x09, 0xbd, 0x8d, 0x46, 0x1b, 0x24, 0xcc, 0x17, 0x9b, 0x6b, 0x20, 0xbd, 0xec,
  0x8b, 0xb7, 0xfc, 0x7d, 0x55, 0x15, 0xd6, 0x1f, 0xb9, 0x3f, 0x6d, 0x48, 0x55
]);
pub const SPEC_f17b351d7937: BindingSpec = BindingSpec::new(
  ID_f17b351d7937,
  BindingKind::Virtual,
  ABI_f17b351d7937,
  super::layouts_006::Layout_dee676e8f9d4
);
impl Binding for Binding_f17b351d7937 {
  const SPEC: BindingSpec = SPEC_f17b351d7937;
}

pub struct Binding_c45a53a525e9;
pub const ID_c45a53a525e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSModuleBase",
  "SetIntData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSModuleBase.SetIntData(System.Int32,System.Int32,System.Int32,System.Int32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_c45a53a525e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x40, 0x84, 0x44, 0xa7, 0x58, 0xa9, 0x98, 0x73, 0xd2, 0xd5, 0xdf, 0x63, 0xc2, 0xe7, 0xeb, 0x89, 0x82, 0xac,
  0xfc, 0xcd, 0xa6, 0x85, 0x52, 0xdb, 0xfa, 0xb9, 0xfe, 0xa8, 0x57, 0xc7, 0xd0
]);
pub const SPEC_c45a53a525e9: BindingSpec = BindingSpec::new(
  ID_c45a53a525e9,
  BindingKind::Virtual,
  ABI_c45a53a525e9,
  super::layouts_006::Layout_dee676e8f9d4
);
impl Binding for Binding_c45a53a525e9 {
  const SPEC: BindingSpec = SPEC_c45a53a525e9;
}

pub struct Binding_b6f67612a08b;
pub const ID_b6f67612a08b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSResearchModule",
  "GetCurrentAnalysis",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSResearchModule.GetCurrentAnalysis(System.Byte,System.Byte)~System.UInt16"
);
pub const ABI_b6f67612a08b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5e, 0x86, 0x2e, 0xfc, 0x8a, 0x93, 0xed, 0x07, 0x1a, 0x54, 0xfc, 0xe4, 0x5d, 0x6e, 0xdc, 0x2e, 0x62, 0x44, 0xfe,
  0xa7, 0xb7, 0xbc, 0x37, 0xe9, 0x02, 0x03, 0xb5, 0xbb, 0x46, 0x12, 0x53, 0x57
]);
pub const SPEC_b6f67612a08b: BindingSpec = BindingSpec::new(
  ID_b6f67612a08b,
  BindingKind::Direct,
  ABI_b6f67612a08b,
  super::layouts_006::Layout_b39a37be1852
);
impl Binding for Binding_b6f67612a08b {
  const SPEC: BindingSpec = SPEC_b6f67612a08b;
}

pub struct Binding_838636bd3948;
pub const ID_838636bd3948: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSResearchModule",
  "GetMaxAnalysis",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSResearchModule.GetMaxAnalysis(System.Byte,System.Byte)~System.UInt16"
);
pub const ABI_838636bd3948: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x14, 0x47, 0x82, 0xe5, 0xe5, 0x6e, 0x16, 0x0d, 0xa5, 0xdd, 0xad, 0x33, 0xb5, 0x34, 0xb9, 0x52, 0x52, 0x36,
  0x1c, 0x0d, 0x68, 0xb0, 0x92, 0x23, 0xa9, 0xf8, 0xf4, 0x79, 0x44, 0xe1, 0x7c
]);
pub const SPEC_838636bd3948: BindingSpec = BindingSpec::new(
  ID_838636bd3948,
  BindingKind::Direct,
  ABI_838636bd3948,
  super::layouts_006::Layout_b39a37be1852
);
impl Binding for Binding_838636bd3948 {
  const SPEC: BindingSpec = SPEC_838636bd3948;
}

pub struct Binding_0c89be907158;
pub const ID_0c89be907158: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSResearchModule",
  "GetNeededAnalysis",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSResearchModule.GetNeededAnalysis(System.Byte,System.Byte)~System.UInt16"
);
pub const ABI_0c89be907158: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xdb, 0x14, 0x25, 0x1a, 0x65, 0xc6, 0xf2, 0xd4, 0x77, 0xc9, 0x1e, 0xfb, 0x68, 0x2f, 0x29, 0x0d, 0x61, 0xb1,
  0x5e, 0x2c, 0xd9, 0xe3, 0x72, 0xa0, 0xf4, 0x26, 0xbe, 0xaa, 0x43, 0xb2, 0xc1
]);
pub const SPEC_0c89be907158: BindingSpec = BindingSpec::new(
  ID_0c89be907158,
  BindingKind::Direct,
  ABI_0c89be907158,
  super::layouts_006::Layout_b39a37be1852
);
impl Binding for Binding_0c89be907158 {
  const SPEC: BindingSpec = SPEC_0c89be907158;
}

pub struct Binding_84dd4fcdbd8e;
pub const ID_84dd4fcdbd8e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.WKS",
  "WKSResearchModule",
  "IsTypeAvailable",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WKS.WKSResearchModule.IsTypeAvailable(System.Byte,System.Byte)~System.Boolean"
);
pub const ABI_84dd4fcdbd8e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0xc9, 0x19, 0xb4, 0xb6, 0x6d, 0xf1, 0xa2, 0xf9, 0x92, 0x54, 0xe6, 0x80, 0x3d, 0x85, 0x49, 0x72, 0x8d, 0x3a,
  0x95, 0x88, 0x63, 0xc4, 0x5a, 0x9c, 0x58, 0x60, 0x67, 0xcb, 0x0a, 0xaa, 0xa6
]);
pub const SPEC_84dd4fcdbd8e: BindingSpec = BindingSpec::new(
  ID_84dd4fcdbd8e,
  BindingKind::Direct,
  ABI_84dd4fcdbd8e,
  super::layouts_006::Layout_b39a37be1852
);
impl Binding for Binding_84dd4fcdbd8e {
  const SPEC: BindingSpec = SPEC_84dd4fcdbd8e;
}

pub struct Binding_ee86c8b0140e;
pub const ID_ee86c8b0140e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "GetCurrentWeather",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.GetCurrentWeather~System.Byte"
);
pub const ABI_ee86c8b0140e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x94, 0xcf, 0x2e, 0x81, 0xe7, 0x9e, 0x13, 0xe4, 0x09, 0x6a, 0xe8, 0x9f, 0x8d, 0x4a, 0x52, 0x9c, 0x44, 0xb7,
  0xd5, 0x59, 0x76, 0x00, 0x91, 0x94, 0x7e, 0x66, 0xf7, 0xf9, 0x3e, 0x5e, 0x38
]);
pub const SPEC_ee86c8b0140e: BindingSpec = BindingSpec::new(
  ID_ee86c8b0140e,
  BindingKind::Direct,
  ABI_ee86c8b0140e,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_ee86c8b0140e {
  const SPEC: BindingSpec = SPEC_ee86c8b0140e;
}

pub struct Binding_a79c5c4a2ab6;
pub const ID_a79c5c4a2ab6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "GetIndividualWeather",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.GetIndividualWeather(System.UInt16)~System.Byte"
);
pub const ABI_a79c5c4a2ab6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0xb1, 0xc5, 0x6a, 0x22, 0xd9, 0x2a, 0x2b, 0x15, 0xc5, 0x51, 0x35, 0x49, 0x92, 0x2b, 0xa7, 0x87, 0xad, 0x00,
  0xe3, 0xba, 0x63, 0x8e, 0x1c, 0x87, 0x6e, 0xa7, 0x46, 0x07, 0x57, 0x48, 0x1b
]);
pub const SPEC_a79c5c4a2ab6: BindingSpec = BindingSpec::new(
  ID_a79c5c4a2ab6,
  BindingKind::Direct,
  ABI_a79c5c4a2ab6,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_a79c5c4a2ab6 {
  const SPEC: BindingSpec = SPEC_a79c5c4a2ab6;
}

pub struct Binding_a34c57f47cda;
pub const ID_a34c57f47cda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "GetWeatherForDaytime",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.GetWeatherForDaytime(System.UInt16,System.Int32)~System.Byte"
);
pub const ABI_a34c57f47cda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x83, 0x94, 0xda, 0xc1, 0x14, 0xeb, 0x71, 0x52, 0xf4, 0xdf, 0x76, 0x26, 0x21, 0x7d, 0x42, 0x62, 0xe9, 0xbe,
  0x39, 0x1e, 0xb2, 0xd1, 0x59, 0xcd, 0xc4, 0xbe, 0x80, 0xd0, 0x8e, 0x26, 0x87
]);
pub const SPEC_a34c57f47cda: BindingSpec = BindingSpec::new(
  ID_a34c57f47cda,
  BindingKind::Direct,
  ABI_a34c57f47cda,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_a34c57f47cda {
  const SPEC: BindingSpec = SPEC_a34c57f47cda;
}

pub struct Binding_44ea9f5b56e8;
pub const ID_44ea9f5b56e8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "GetWeatherForHour",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.GetWeatherForHour(System.UInt16,System.Int32)~System.Byte"
);
pub const ABI_44ea9f5b56e8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x60, 0x45, 0x4e, 0xee, 0xeb, 0x5d, 0x7c, 0x78, 0x61, 0xde, 0x57, 0x52, 0xe2, 0x48, 0x45, 0x8c, 0xda, 0x96,
  0xed, 0x28, 0x9e, 0xfe, 0xe3, 0x70, 0xcd, 0xaf, 0xc8, 0x44, 0x83, 0xf5, 0xb8
]);
pub const SPEC_44ea9f5b56e8: BindingSpec = BindingSpec::new(
  ID_44ea9f5b56e8,
  BindingKind::Direct,
  ABI_44ea9f5b56e8,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_44ea9f5b56e8 {
  const SPEC: BindingSpec = SPEC_44ea9f5b56e8;
}

pub struct Binding_14ae1429e34d;
pub const ID_14ae1429e34d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "HasIndividualWeather",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.HasIndividualWeather(System.UInt16)~System.Boolean"
);
pub const ABI_14ae1429e34d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x27, 0x5e, 0x45, 0x0d, 0x1a, 0xad, 0x64, 0x7c, 0xf9, 0xf5, 0x79, 0xce, 0x9d, 0x88, 0x44, 0x0f, 0x31, 0x13,
  0x1e, 0xdf, 0xac, 0xa3, 0x47, 0x42, 0x95, 0xc4, 0x3b, 0x23, 0x22, 0xf2, 0x48
]);
pub const SPEC_14ae1429e34d: BindingSpec = BindingSpec::new(
  ID_14ae1429e34d,
  BindingKind::Direct,
  ABI_14ae1429e34d,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_14ae1429e34d {
  const SPEC: BindingSpec = SPEC_14ae1429e34d;
}

pub struct Binding_0094475eb390;
pub const ID_0094475eb390: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.WeatherManager*"
);
pub const ABI_0094475eb390: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xac, 0x0b, 0x28, 0xfc, 0x65, 0x22, 0x48, 0x9e, 0x21, 0xce, 0x37, 0xd0, 0x05, 0x50, 0x51, 0x2a, 0x4a, 0x14,
  0x45, 0x5f, 0xb3, 0xc5, 0xb7, 0xd0, 0x41, 0xcc, 0x57, 0xa5, 0x8a, 0xd8, 0xea
]);
pub const SPEC_0094475eb390: BindingSpec = BindingSpec::new(
  ID_0094475eb390,
  BindingKind::Static,
  ABI_0094475eb390,
  super::layouts_006::Layout_50a503137295
);
impl Binding for Binding_0094475eb390 {
  const SPEC: BindingSpec = SPEC_0094475eb390;
}

pub struct Binding_7f12456a2fa9;
pub const ID_7f12456a2fa9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface*"
);
pub const ABI_7f12456a2fa9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x7c, 0x92, 0x16, 0x6c, 0xea, 0x40, 0xed, 0xa4, 0x2e, 0x2c, 0xeb, 0x01, 0x08, 0xe2, 0xe5, 0x29, 0xd1, 0x68,
  0xba, 0xe6, 0xae, 0x37, 0x14, 0x57, 0x6e, 0x86, 0x6e, 0x6e, 0x01, 0x84, 0xbe
]);
pub const SPEC_7f12456a2fa9: BindingSpec = BindingSpec::new(
  ID_7f12456a2fa9,
  BindingKind::Virtual,
  ABI_7f12456a2fa9,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_7f12456a2fa9 {
  const SPEC: BindingSpec = SPEC_7f12456a2fa9;
}

pub struct Binding_130f6f2862cd;
pub const ID_130f6f2862cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "GetCurrentWeatherId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.GetCurrentWeatherId~System.Byte"
);
pub const ABI_130f6f2862cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0x1e, 0x26, 0x2b, 0x85, 0x8d, 0x86, 0xeb, 0x37, 0xe2, 0xd9, 0x3a, 0x96, 0x82, 0x3c, 0x28, 0x19, 0xe8, 0xe6,
  0xc8, 0x93, 0x75, 0xf9, 0x48, 0xcb, 0xf3, 0xe2, 0x3b, 0xe1, 0xf4, 0x2d, 0x75
]);
pub const SPEC_130f6f2862cd: BindingSpec = BindingSpec::new(
  ID_130f6f2862cd,
  BindingKind::Virtual,
  ABI_130f6f2862cd,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_130f6f2862cd {
  const SPEC: BindingSpec = SPEC_130f6f2862cd;
}

pub struct Binding_225284de26a5;
pub const ID_225284de26a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "GetDaytimeFadeLength",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.GetDaytimeFadeLength~System.Single"
);
pub const ABI_225284de26a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0xbf, 0xbf, 0x48, 0x10, 0xcb, 0x0c, 0x2d, 0xd8, 0xab, 0xe4, 0x08, 0xb1, 0xb2, 0xc0, 0xc0, 0x8d, 0x09, 0xbe,
  0x68, 0x3d, 0x67, 0x30, 0x0f, 0xa5, 0xa4, 0x12, 0xf1, 0xc6, 0x5e, 0xf0, 0xcc
]);
pub const SPEC_225284de26a5: BindingSpec = BindingSpec::new(
  ID_225284de26a5,
  BindingKind::Virtual,
  ABI_225284de26a5,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_225284de26a5 {
  const SPEC: BindingSpec = SPEC_225284de26a5;
}

pub struct Binding_6962f3157a54;
pub const ID_6962f3157a54: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "GetIsCurrentWeatherForced",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.GetIsCurrentWeatherForced~System.Boolean"
);
pub const ABI_6962f3157a54: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xc4, 0x0b, 0x23, 0x7b, 0x94, 0x86, 0xa1, 0x56, 0x3c, 0x14, 0xf9, 0xd0, 0xc9, 0x4c, 0xba, 0x16, 0xf5, 0x6a,
  0x54, 0x2b, 0x2b, 0xfc, 0xa0, 0xd9, 0x5e, 0x5b, 0x07, 0x51, 0x66, 0x09, 0x1a
]);
pub const SPEC_6962f3157a54: BindingSpec = BindingSpec::new(
  ID_6962f3157a54,
  BindingKind::Virtual,
  ABI_6962f3157a54,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_6962f3157a54 {
  const SPEC: BindingSpec = SPEC_6962f3157a54;
}

pub struct Binding_0f8fa66a325c;
pub const ID_0f8fa66a325c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "GetIsNextWeatherForced",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.GetIsNextWeatherForced~System.Boolean"
);
pub const ABI_0f8fa66a325c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0x78, 0x4d, 0x30, 0xa5, 0xd7, 0xe6, 0xd9, 0x89, 0x0b, 0x5c, 0x36, 0x20, 0x44, 0xd0, 0x65, 0xda, 0x89, 0xfd,
  0x92, 0xfb, 0x1e, 0x90, 0x9e, 0x6e, 0xc4, 0xaf, 0xbe, 0xea, 0x3c, 0x89, 0x56
]);
pub const SPEC_0f8fa66a325c: BindingSpec = BindingSpec::new(
  ID_0f8fa66a325c,
  BindingKind::Virtual,
  ABI_0f8fa66a325c,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_0f8fa66a325c {
  const SPEC: BindingSpec = SPEC_0f8fa66a325c;
}

pub struct Binding_0b715d7d0385;
pub const ID_0b715d7d0385: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "GetNextWeatherId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.GetNextWeatherId~System.Byte"
);
pub const ABI_0b715d7d0385: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xd7, 0xc4, 0xe9, 0x36, 0x5a, 0x75, 0x7c, 0xf7, 0xc0, 0x86, 0x7f, 0x58, 0x1a, 0x40, 0x8c, 0x5f, 0x78, 0x96,
  0xfe, 0x95, 0x00, 0x24, 0x90, 0xf6, 0x4d, 0x73, 0xd9, 0xe8, 0x4f, 0x95, 0x5a
]);
pub const SPEC_0b715d7d0385: BindingSpec = BindingSpec::new(
  ID_0b715d7d0385,
  BindingKind::Virtual,
  ABI_0b715d7d0385,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_0b715d7d0385 {
  const SPEC: BindingSpec = SPEC_0b715d7d0385;
}

pub struct Binding_0d16e1110250;
pub const ID_0d16e1110250: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "IsActive",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.IsActive~System.Boolean"
);
pub const ABI_0d16e1110250: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x27, 0x5d, 0x45, 0xd9, 0x8b, 0x98, 0xaa, 0x47, 0xa0, 0xfd, 0xdf, 0xb3, 0xc0, 0x88, 0x46, 0x59, 0x8e, 0x3c,
  0x4b, 0xf8, 0x14, 0xf0, 0x72, 0x1b, 0xfb, 0x16, 0x08, 0xe8, 0x1b, 0xb7, 0xc8
]);
pub const SPEC_0d16e1110250: BindingSpec = BindingSpec::new(
  ID_0d16e1110250,
  BindingKind::Virtual,
  ABI_0d16e1110250,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_0d16e1110250 {
  const SPEC: BindingSpec = SPEC_0d16e1110250;
}

pub struct Binding_b1bd6cc72bae;
pub const ID_b1bd6cc72bae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "SetNextWeather",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.SetNextWeather(System.Byte,System.Single,System.Boolean)"
);
pub const ABI_b1bd6cc72bae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Float(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0xc8, 0x08, 0x32, 0x22, 0x9c, 0x71, 0x4c, 0x8d, 0x4c, 0x77, 0xa3, 0xd8, 0x4d, 0xef, 0xbc, 0xdd, 0xf9, 0x6a,
  0xb8, 0x60, 0x3d, 0xd6, 0xfe, 0xe2, 0xe4, 0x40, 0x21, 0x9a, 0x18, 0xa7, 0x43
]);
pub const SPEC_b1bd6cc72bae: BindingSpec = BindingSpec::new(
  ID_b1bd6cc72bae,
  BindingKind::Virtual,
  ABI_b1bd6cc72bae,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_b1bd6cc72bae {
  const SPEC: BindingSpec = SPEC_b1bd6cc72bae;
}

pub struct Binding_2b23e757335e;
pub const ID_2b23e757335e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "WeatherInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.WeatherManager.WeatherInterface.Update~System.Boolean"
);
pub const ABI_2b23e757335e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0xb9, 0xd1, 0x90, 0xbc, 0x61, 0x76, 0xa7, 0x51, 0x5b, 0xb8, 0x60, 0xfe, 0x01, 0x07, 0xf3, 0x14, 0x3e, 0x5c,
  0xf9, 0xf1, 0x99, 0x96, 0x21, 0xbb, 0x61, 0x5b, 0x38, 0x0d, 0x55, 0x5d, 0x08
]);
pub const SPEC_2b23e757335e: BindingSpec = BindingSpec::new(
  ID_2b23e757335e,
  BindingKind::Virtual,
  ABI_2b23e757335e,
  super::layouts_006::Layout_82b3b5b189a3
);
impl Binding for Binding_2b23e757335e {
  const SPEC: BindingSpec = SPEC_2b23e757335e;
}

pub struct Binding_4f6c3519fefb;
pub const ID_4f6c3519fefb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "XBMManager",
  "HandlePetListPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.XBMManager.HandlePetListPacket(System.IntPtr)"
);
pub const ABI_4f6c3519fefb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x53, 0x7e, 0x08, 0x46, 0x8a, 0x83, 0x65, 0xa3, 0x3e, 0xa9, 0x63, 0x16, 0xb4, 0xa3, 0xc9, 0xc7, 0x5b, 0x3d,
  0x74, 0xae, 0x60, 0xd8, 0x18, 0x77, 0x6b, 0x3d, 0x2b, 0x14, 0x67, 0x5c, 0xcd
]);
pub const SPEC_4f6c3519fefb: BindingSpec = BindingSpec::new(
  ID_4f6c3519fefb,
  BindingKind::Direct,
  ABI_4f6c3519fefb,
  super::layouts_006::Layout_83c6dc7aa81b
);
impl Binding for Binding_4f6c3519fefb {
  const SPEC: BindingSpec = SPEC_4f6c3519fefb;
}

pub struct Binding_a046018ddd65;
pub const ID_a046018ddd65: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "XBMManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.XBMManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.XBMManager*"
);
pub const ABI_a046018ddd65: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x6c, 0x39, 0x4c, 0xf6, 0x07, 0x91, 0xed, 0x29, 0xf9, 0x76, 0x64, 0x32, 0xae, 0x76, 0x89, 0xe0, 0x76, 0x98,
  0x0a, 0x57, 0x0e, 0x4b, 0xcb, 0xa9, 0x50, 0x68, 0x33, 0x98, 0xf8, 0x61, 0x30
]);
pub const SPEC_a046018ddd65: BindingSpec = BindingSpec::new(
  ID_a046018ddd65,
  BindingKind::Static,
  ABI_a046018ddd65,
  super::layouts_006::Layout_83c6dc7aa81b
);
impl Binding for Binding_a046018ddd65 {
  const SPEC: BindingSpec = SPEC_a046018ddd65;
}

pub struct Binding_8f7b12f21cf3;
pub const ID_8f7b12f21cf3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "XBMManager",
  "IsPetUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.XBMManager.IsPetUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_8f7b12f21cf3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xf2, 0x5d, 0xb4, 0x35, 0x10, 0x18, 0x78, 0x47, 0xeb, 0xb6, 0x87, 0x69, 0xdd, 0x00, 0xff, 0x75, 0x6a, 0xb3,
  0x74, 0xe1, 0x6d, 0x8f, 0xb4, 0x27, 0xaa, 0xb1, 0x27, 0x2e, 0xb8, 0xc6, 0xe4
]);
pub const SPEC_8f7b12f21cf3: BindingSpec = BindingSpec::new(
  ID_8f7b12f21cf3,
  BindingKind::Direct,
  ABI_8f7b12f21cf3,
  super::layouts_006::Layout_83c6dc7aa81b
);
impl Binding for Binding_8f7b12f21cf3 {
  const SPEC: BindingSpec = SPEC_8f7b12f21cf3;
}

pub struct Binding_1b7be7df1b45;
pub const ID_1b7be7df1b45: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "XBMManager",
  "SetPetUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.XBMManager.SetPetUnlocked(System.UInt16)"
);
pub const ABI_1b7be7df1b45: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0x34, 0xc7, 0x37, 0xe4, 0x92, 0xd6, 0xcf, 0x97, 0x85, 0x48, 0x09, 0xeb, 0x4d, 0x15, 0x76, 0xe5, 0x47, 0x99,
  0xdf, 0x69, 0x61, 0x74, 0x8e, 0xff, 0x4a, 0x45, 0x22, 0x3f, 0x4a, 0xee, 0x3a
]);
pub const SPEC_1b7be7df1b45: BindingSpec = BindingSpec::new(
  ID_1b7be7df1b45,
  BindingKind::Direct,
  ABI_1b7be7df1b45,
  super::layouts_006::Layout_83c6dc7aa81b
);
impl Binding for Binding_1b7be7df1b45 {
  const SPEC: BindingSpec = SPEC_1b7be7df1b45;
}

pub struct Binding_05549d8d1897;
pub const ID_05549d8d1897: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ZoneSharedGroupManager",
  "Refresh",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ZoneSharedGroupManager.Refresh"
);
pub const ABI_05549d8d1897: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x28, 0xa6, 0x85, 0xe1, 0x98, 0xc3, 0x97, 0xde, 0x97, 0x52, 0x70, 0x32, 0x30, 0x5c, 0x38, 0xea, 0x47, 0x41,
  0xcb, 0x68, 0x7a, 0xe3, 0xcf, 0x03, 0xe5, 0x2b, 0x39, 0xdf, 0xd4, 0x54, 0xb8
]);
pub const SPEC_05549d8d1897: BindingSpec = BindingSpec::new(
  ID_05549d8d1897,
  BindingKind::Direct,
  ABI_05549d8d1897,
  super::layouts_006::Layout_69e5cf189688
);
impl Binding for Binding_05549d8d1897 {
  const SPEC: BindingSpec = SPEC_05549d8d1897;
}

pub struct Binding_b1ed0dd0db3d;
pub const ID_b1ed0dd0db3d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "AllocatorManager",
  "Cleanup",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager.Cleanup"
);
pub const ABI_b1ed0dd0db3d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0x5c, 0xa7, 0x0a, 0xdf, 0x1c, 0x82, 0x24, 0x38, 0x3d, 0xba, 0x65, 0xb6, 0xdf, 0x0f, 0x78, 0xd1, 0xcd, 0x3e,
  0x48, 0x5c, 0xa5, 0x7c, 0xb2, 0x23, 0x7b, 0xc5, 0xcf, 0x1a, 0x5b, 0x8f, 0x82
]);
pub const SPEC_b1ed0dd0db3d: BindingSpec = BindingSpec::new(
  ID_b1ed0dd0db3d,
  BindingKind::Virtual,
  ABI_b1ed0dd0db3d,
  super::layouts_006::Layout_09c04dedac3c
);
impl Binding for Binding_b1ed0dd0db3d {
  const SPEC: BindingSpec = SPEC_b1ed0dd0db3d;
}

pub struct Binding_fb1f5cc2a150;
pub const ID_fb1f5cc2a150: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "AllocatorManager",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager*"
);
pub const ABI_fb1f5cc2a150: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xfc, 0xb7, 0x16, 0x50, 0x39, 0xa8, 0xf6, 0xa2, 0x10, 0x5b, 0x77, 0x1d, 0x61, 0x63, 0x43, 0x42, 0x64, 0x4b,
  0x10, 0x0c, 0xa0, 0x04, 0xa0, 0x64, 0xab, 0x45, 0x8d, 0x02, 0x8c, 0xfc, 0xd1
]);
pub const SPEC_fb1f5cc2a150: BindingSpec = BindingSpec::new(
  ID_fb1f5cc2a150,
  BindingKind::Virtual,
  ABI_fb1f5cc2a150,
  super::layouts_006::Layout_09c04dedac3c
);
impl Binding for Binding_fb1f5cc2a150 {
  const SPEC: BindingSpec = SPEC_fb1f5cc2a150;
}

pub struct Binding_1905aab17b45;
pub const ID_1905aab17b45: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "AllocatorManager",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager.Initialize~System.Boolean"
);
pub const ABI_1905aab17b45: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x1b, 0x40, 0xa9, 0x1d, 0x37, 0x5c, 0xb6, 0x0c, 0x9d, 0x4f, 0x61, 0x66, 0x0f, 0xac, 0xa4, 0x03, 0xaa, 0xd3,
  0x94, 0x06, 0xf4, 0xc5, 0xac, 0x9d, 0x86, 0xfe, 0xc5, 0x27, 0xef, 0x1d, 0xa5
]);
pub const SPEC_1905aab17b45: BindingSpec = BindingSpec::new(
  ID_1905aab17b45,
  BindingKind::Direct,
  ABI_1905aab17b45,
  super::layouts_006::Layout_09c04dedac3c
);
impl Binding for Binding_1905aab17b45 {
  const SPEC: BindingSpec = SPEC_1905aab17b45;
}

pub struct Binding_cd6226dfe085;
pub const ID_cd6226dfe085: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "AllocatorManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.AllocatorManager*"
);
pub const ABI_cd6226dfe085: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0xc0, 0x5d, 0x30, 0xf2, 0xed, 0x86, 0x24, 0xb8, 0xe6, 0x03, 0x13, 0xdb, 0x82, 0x22, 0x58, 0x16, 0xfc, 0xfd,
  0xe3, 0x05, 0x18, 0x82, 0x4a, 0x54, 0x66, 0xb3, 0xbb, 0x11, 0x77, 0x1e, 0x4a
]);
pub const SPEC_cd6226dfe085: BindingSpec = BindingSpec::new(
  ID_cd6226dfe085,
  BindingKind::Static,
  ABI_cd6226dfe085,
  super::layouts_006::Layout_09c04dedac3c
);
impl Binding for Binding_cd6226dfe085 {
  const SPEC: BindingSpec = SPEC_cd6226dfe085;
}

pub struct Binding_684fa120ab68;
pub const ID_684fa120ab68: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationController",
  "ApplyIntroCheck",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController.ApplyIntroCheck"
);
pub const ABI_684fa120ab68: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x9e, 0xf9, 0x0f, 0x3e, 0x3b, 0x26, 0x7a, 0x56, 0x63, 0xdf, 0x74, 0x76, 0x29, 0xc2, 0xb5, 0x45, 0xe6, 0x44,
  0x0b, 0x9b, 0x0c, 0x2e, 0x1f, 0x33, 0xdf, 0xca, 0xc6, 0x94, 0x82, 0x6b, 0xcb
]);
pub const SPEC_684fa120ab68: BindingSpec = BindingSpec::new(
  ID_684fa120ab68,
  BindingKind::Direct,
  ABI_684fa120ab68,
  super::layouts_006::Layout_32e7e5d6cf33
);
impl Binding for Binding_684fa120ab68 {
  const SPEC: BindingSpec = SPEC_684fa120ab68;
}

pub struct Binding_92f3ed80eefe;
pub const ID_92f3ed80eefe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationController",
  "CreateAnimationControl",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController.CreateAnimationControl(FFXIVClientStructs.Havok.Animation.Animation.hkaAnimationBinding*,System.Boolean,System.Int16)"
);
pub const ABI_92f3ed80eefe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0xbf, 0x04, 0x6f, 0x0c, 0xd6, 0xbf, 0x4c, 0xc3, 0xe5, 0xa0, 0x4d, 0xbd, 0x9a, 0x8b, 0x6a, 0x5b, 0xfc, 0xf5,
  0xee, 0x67, 0xb6, 0xd0, 0x71, 0x42, 0xd9, 0x1e, 0x05, 0xb8, 0x2b, 0x0e, 0x5a
]);
pub const SPEC_92f3ed80eefe: BindingSpec = BindingSpec::new(
  ID_92f3ed80eefe,
  BindingKind::Direct,
  ABI_92f3ed80eefe,
  super::layouts_006::Layout_32e7e5d6cf33
);
impl Binding for Binding_92f3ed80eefe {
  const SPEC: BindingSpec = SPEC_92f3ed80eefe;
}

pub struct Binding_fd6996889bdf;
pub const ID_fd6996889bdf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationController",
  "EaseOut",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController.EaseOut(System.Single)"
);
pub const ABI_fd6996889bdf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x27, 0x79, 0x5e, 0xcb, 0x43, 0x91, 0xa9, 0xe3, 0x4d, 0xfd, 0x76, 0x5f, 0x8e, 0x96, 0xb5, 0xd9, 0xbb, 0xb3,
  0xc6, 0x09, 0x11, 0x70, 0xbf, 0x89, 0xdb, 0x40, 0x82, 0x0a, 0x99, 0xf4, 0x01
]);
pub const SPEC_fd6996889bdf: BindingSpec = BindingSpec::new(
  ID_fd6996889bdf,
  BindingKind::Direct,
  ABI_fd6996889bdf,
  super::layouts_006::Layout_32e7e5d6cf33
);
impl Binding for Binding_fd6996889bdf {
  const SPEC: BindingSpec = SPEC_fd6996889bdf;
}

pub struct Binding_304a786466a1;
pub const ID_304a786466a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationController",
  "SetPapResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController.SetPapResourceHandle(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.PartialAnimationPackResourceHandle*)"
);
pub const ABI_304a786466a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x09, 0x42, 0x0d, 0xc5, 0xc6, 0xc9, 0xc8, 0x95, 0x93, 0x7a, 0xab, 0x9c, 0x0f, 0xfc, 0xe9, 0xda, 0xa7, 0x51,
  0xb5, 0xf4, 0xeb, 0x3a, 0x39, 0xbb, 0xb9, 0xb2, 0x10, 0x4a, 0x34, 0x35, 0xcc
]);
pub const SPEC_304a786466a1: BindingSpec = BindingSpec::new(
  ID_304a786466a1,
  BindingKind::Direct,
  ABI_304a786466a1,
  super::layouts_006::Layout_32e7e5d6cf33
);
impl Binding for Binding_304a786466a1 {
  const SPEC: BindingSpec = SPEC_304a786466a1;
}

pub struct Binding_338fbc27c06f;
pub const ID_338fbc27c06f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationController",
  "SetPlayParams",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController.SetPlayParams(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.PlayAnimationParams*)"
);
pub const ABI_338fbc27c06f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x65, 0x55, 0x88, 0xf0, 0x11, 0x3c, 0x2a, 0x79, 0xf2, 0xa6, 0xc6, 0xff, 0xbd, 0x1a, 0xb0, 0xf0, 0xca, 0x22,
  0xe8, 0x0f, 0x67, 0x6c, 0x30, 0x2e, 0x92, 0xd0, 0x24, 0x62, 0xbe, 0xbe, 0xa4
]);
pub const SPEC_338fbc27c06f: BindingSpec = BindingSpec::new(
  ID_338fbc27c06f,
  BindingKind::Direct,
  ABI_338fbc27c06f,
  super::layouts_006::Layout_32e7e5d6cf33
);
impl Binding for Binding_338fbc27c06f {
  const SPEC: BindingSpec = SPEC_338fbc27c06f;
}

pub struct Binding_014190cdcab2;
pub const ID_014190cdcab2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "AddController",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.AddController(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*)"
);
pub const ABI_014190cdcab2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x2f, 0x1f, 0xbf, 0x52, 0x0d, 0x8c, 0xe5, 0x62, 0x31, 0x40, 0x28, 0x06, 0xab, 0x6c, 0x82, 0x99, 0xe6, 0x4b,
  0xce, 0x75, 0x4a, 0xc8, 0x5f, 0xa4, 0xc8, 0x0d, 0xa1, 0x57, 0x9e, 0x3b, 0x1c
]);
pub const SPEC_014190cdcab2: BindingSpec = BindingSpec::new(
  ID_014190cdcab2,
  BindingKind::Direct,
  ABI_014190cdcab2,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_014190cdcab2 {
  const SPEC: BindingSpec = SPEC_014190cdcab2;
}

pub struct Binding_40ae04455849;
pub const ID_40ae04455849: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "EaseOut",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.EaseOut(System.Single)"
);
pub const ABI_40ae04455849: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0xe9, 0x63, 0x2b, 0xac, 0x73, 0xc1, 0xf2, 0x20, 0xa7, 0x43, 0x60, 0x7f, 0xae, 0x30, 0x36, 0xbb, 0x01, 0xeb,
  0x20, 0x99, 0xdd, 0x0f, 0xd5, 0x72, 0x5b, 0x66, 0x7b, 0x83, 0x69, 0x5b, 0xd6
]);
pub const SPEC_40ae04455849: BindingSpec = BindingSpec::new(
  ID_40ae04455849,
  BindingKind::Direct,
  ABI_40ae04455849,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_40ae04455849 {
  const SPEC: BindingSpec = SPEC_40ae04455849;
}

pub struct Binding_ca968a578648;
pub const ID_ca968a578648: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "GetLongestAnimationDuration",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.GetLongestAnimationDuration~System.UInt16"
);
pub const ABI_ca968a578648: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x66, 0x9b, 0x68, 0xf9, 0x11, 0x00, 0x12, 0xd1, 0x95, 0xf0, 0x71, 0x6a, 0xc1, 0x4e, 0xfa, 0xa3, 0x92, 0xed,
  0x96, 0x27, 0x5a, 0x5f, 0x93, 0xb8, 0x0f, 0x39, 0xfd, 0xb5, 0xd6, 0xbe, 0xc4
]);
pub const SPEC_ca968a578648: BindingSpec = BindingSpec::new(
  ID_ca968a578648,
  BindingKind::Direct,
  ABI_ca968a578648,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_ca968a578648 {
  const SPEC: BindingSpec = SPEC_ca968a578648;
}

pub struct Binding_9c00e6a061cb;
pub const ID_9c00e6a061cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "Pause",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.Pause"
);
pub const ABI_9c00e6a061cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xee, 0x5f, 0x86, 0xa7, 0xd1, 0x5d, 0x96, 0x91, 0xcd, 0xa3, 0xb9, 0x46, 0x34, 0x9c, 0x61, 0x1e, 0x57, 0x81,
  0xbe, 0xf0, 0x83, 0x4f, 0x3b, 0xd5, 0xd6, 0xe5, 0x4e, 0x76, 0x22, 0xe8, 0x6a
]);
pub const SPEC_9c00e6a061cb: BindingSpec = BindingSpec::new(
  ID_9c00e6a061cb,
  BindingKind::Direct,
  ABI_9c00e6a061cb,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_9c00e6a061cb {
  const SPEC: BindingSpec = SPEC_9c00e6a061cb;
}

pub struct Binding_34869dce95ca;
pub const ID_34869dce95ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "RemoveController",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.RemoveController(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*)"
);
pub const ABI_34869dce95ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0xac, 0x26, 0x95, 0xa0, 0xb8, 0x36, 0x67, 0xc2, 0x6f, 0x02, 0xc9, 0x20, 0xda, 0x8c, 0x3c, 0x6b, 0x09, 0x24,
  0x6d, 0x36, 0x99, 0x6d, 0xb3, 0x67, 0x86, 0x72, 0x6a, 0x9d, 0x66, 0x75, 0x23
]);
pub const SPEC_34869dce95ca: BindingSpec = BindingSpec::new(
  ID_34869dce95ca,
  BindingKind::Direct,
  ABI_34869dce95ca,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_34869dce95ca {
  const SPEC: BindingSpec = SPEC_34869dce95ca;
}

pub struct Binding_ab57622990fc;
pub const ID_ab57622990fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetEndTime",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetEndTime(System.UInt16)"
);
pub const ABI_ab57622990fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0xfc, 0x65, 0x71, 0x32, 0x22, 0xbd, 0x09, 0xbc, 0x41, 0xdc, 0x71, 0xc8, 0xae, 0xf9, 0x36, 0x55, 0xed, 0xef,
  0xff, 0x9a, 0x6a, 0xc4, 0x76, 0x1f, 0xcd, 0xe5, 0x1e, 0x8f, 0x7a, 0x65, 0x12
]);
pub const SPEC_ab57622990fc: BindingSpec = BindingSpec::new(
  ID_ab57622990fc,
  BindingKind::Direct,
  ABI_ab57622990fc,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_ab57622990fc {
  const SPEC: BindingSpec = SPEC_ab57622990fc;
}

pub struct Binding_c2132ad2bc3b;
pub const ID_c2132ad2bc3b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetInitialParameters",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetInitialParameters(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.PlayAnimationParams*)"
);
pub const ABI_c2132ad2bc3b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x77, 0x4c, 0x41, 0x2f, 0x8c, 0xc2, 0x77, 0x76, 0x5e, 0x62, 0xfd, 0xe3, 0xdd, 0xc3, 0x9c, 0xa9, 0xea, 0x24,
  0x11, 0x04, 0x85, 0x42, 0xb3, 0x3d, 0xcb, 0x25, 0x19, 0x3f, 0xff, 0x0b, 0xa1
]);
pub const SPEC_c2132ad2bc3b: BindingSpec = BindingSpec::new(
  ID_c2132ad2bc3b,
  BindingKind::Direct,
  ABI_c2132ad2bc3b,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_c2132ad2bc3b {
  const SPEC: BindingSpec = SPEC_c2132ad2bc3b;
}

pub struct Binding_7577c4983345;
pub const ID_7577c4983345: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetLocalTime",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetLocalTime(System.UInt16)"
);
pub const ABI_7577c4983345: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x9a, 0x33, 0x49, 0xd0, 0xd1, 0x78, 0xcb, 0x03, 0x5f, 0x43, 0x63, 0xcf, 0x1d, 0xa2, 0x23, 0xce, 0x44, 0x4a,
  0xeb, 0x02, 0x1b, 0xc0, 0xa0, 0x4c, 0x59, 0xa0, 0x47, 0xea, 0x6e, 0x84, 0x60
]);
pub const SPEC_7577c4983345: BindingSpec = BindingSpec::new(
  ID_7577c4983345,
  BindingKind::Direct,
  ABI_7577c4983345,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_7577c4983345 {
  const SPEC: BindingSpec = SPEC_7577c4983345;
}

pub struct Binding_feab01f25c8d;
pub const ID_feab01f25c8d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetOverflowCount",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetOverflowCount(System.UInt32)"
);
pub const ABI_feab01f25c8d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0xe1, 0xc4, 0xcc, 0x44, 0xc1, 0x5f, 0x72, 0xad, 0xd7, 0xc1, 0x1b, 0x7f, 0xb0, 0xfc, 0x03, 0xbc, 0x2f, 0x83,
  0x15, 0x78, 0x7e, 0x52, 0xad, 0xfa, 0x44, 0xd2, 0x19, 0x15, 0x0d, 0x83, 0x35
]);
pub const SPEC_feab01f25c8d: BindingSpec = BindingSpec::new(
  ID_feab01f25c8d,
  BindingKind::Direct,
  ABI_feab01f25c8d,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_feab01f25c8d {
  const SPEC: BindingSpec = SPEC_feab01f25c8d;
}

pub struct Binding_deecf6a9855f;
pub const ID_deecf6a9855f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetPlaybackSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetPlaybackSpeed(System.Single)"
);
pub const ABI_deecf6a9855f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xb4, 0x97, 0x90, 0x40, 0x45, 0x30, 0xf6, 0x0d, 0x12, 0xb5, 0x2c, 0x84, 0xc7, 0x57, 0x97, 0xb8, 0x65, 0x14,
  0xa8, 0xdf, 0x0a, 0xbe, 0xec, 0x88, 0xd3, 0x77, 0x71, 0x81, 0xf5, 0xe5, 0xcf
]);
pub const SPEC_deecf6a9855f: BindingSpec = BindingSpec::new(
  ID_deecf6a9855f,
  BindingKind::Direct,
  ABI_deecf6a9855f,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_deecf6a9855f {
  const SPEC: BindingSpec = SPEC_deecf6a9855f;
}

pub struct Binding_2d1ef0e42385;
pub const ID_2d1ef0e42385: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetStartTime",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetStartTime(System.UInt16)"
);
pub const ABI_2d1ef0e42385: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0xb1, 0x69, 0x00, 0x6c, 0x29, 0x7a, 0x54, 0x1b, 0xe6, 0x55, 0x19, 0x60, 0x5c, 0xc8, 0x15, 0xf6, 0x5e, 0x1f,
  0x42, 0x14, 0x71, 0xc3, 0xd8, 0x8f, 0xd7, 0x85, 0xc5, 0x75, 0x71, 0x35, 0x5a
]);
pub const SPEC_2d1ef0e42385: BindingSpec = BindingSpec::new(
  ID_2d1ef0e42385,
  BindingKind::Direct,
  ABI_2d1ef0e42385,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_2d1ef0e42385 {
  const SPEC: BindingSpec = SPEC_2d1ef0e42385;
}

pub struct Binding_8f49cda81862;
pub const ID_8f49cda81862: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "SetWeight",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.SetWeight(System.Single)"
);
pub const ABI_8f49cda81862: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0xe7, 0x81, 0x7d, 0x89, 0x6d, 0xb3, 0xbc, 0x51, 0x69, 0x1f, 0xd7, 0xfd, 0xb5, 0x5e, 0x4d, 0xcc, 0xac, 0x6f,
  0xd3, 0x62, 0x3c, 0xab, 0x3b, 0xd8, 0x3d, 0xe1, 0x54, 0xf4, 0xb9, 0x4c, 0x28
]);
pub const SPEC_8f49cda81862: BindingSpec = BindingSpec::new(
  ID_8f49cda81862,
  BindingKind::Direct,
  ABI_8f49cda81862,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_8f49cda81862 {
  const SPEC: BindingSpec = SPEC_8f49cda81862;
}

pub struct Binding_3a794e842b77;
pub const ID_3a794e842b77: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "TogglePause",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.TogglePause"
);
pub const ABI_3a794e842b77: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0xed, 0x63, 0xa4, 0xed, 0x99, 0x23, 0x39, 0xde, 0x3a, 0x95, 0x54, 0xcf, 0x90, 0x8b, 0x51, 0xe2, 0x8d, 0xc5,
  0x1f, 0x75, 0x7f, 0x23, 0xe1, 0x0e, 0x8a, 0x7c, 0x6d, 0x5a, 0xe2, 0x16, 0xf2
]);
pub const SPEC_3a794e842b77: BindingSpec = BindingSpec::new(
  ID_3a794e842b77,
  BindingKind::Direct,
  ABI_3a794e842b77,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_3a794e842b77 {
  const SPEC: BindingSpec = SPEC_3a794e842b77;
}

pub struct Binding_640d24cc5c25;
pub const ID_640d24cc5c25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "AnimationControllerHandle",
  "Unpause",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationControllerHandle.Unpause"
);
pub const ABI_640d24cc5c25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0xc3, 0x69, 0x6c, 0xc0, 0x0a, 0x63, 0x84, 0x58, 0x14, 0x47, 0xae, 0x10, 0xc8, 0x86, 0x7c, 0x7f, 0x29, 0x1a,
  0x9e, 0xac, 0xf8, 0xc9, 0xc2, 0x27, 0x74, 0x90, 0x0b, 0x96, 0xba, 0x41, 0x1b
]);
pub const SPEC_640d24cc5c25: BindingSpec = BindingSpec::new(
  ID_640d24cc5c25,
  BindingKind::Direct,
  ABI_640d24cc5c25,
  super::layouts_006::Layout_fa0d212d901a
);
impl Binding for Binding_640d24cc5c25 {
  const SPEC: BindingSpec = SPEC_640d24cc5c25;
}
