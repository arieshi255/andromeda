#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_b76a788a7875;
pub const ID_b76a788a7875: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Loot",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Loot.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.Loot*"
);
pub const ABI_b76a788a7875: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xb4, 0x58, 0xbf, 0xad, 0x29, 0x08, 0x80, 0x93, 0x34, 0xf8, 0xd6, 0xdf, 0x88, 0x62, 0xdd, 0xda, 0xb0, 0x36,
  0xe3, 0x05, 0x98, 0x6a, 0xbf, 0x0a, 0x99, 0xc1, 0xb4, 0x8e, 0xe8, 0x3d, 0x5a
]);
pub const SPEC_b76a788a7875: BindingSpec = BindingSpec::new(
  ID_b76a788a7875,
  BindingKind::Static,
  ABI_b76a788a7875,
  super::layouts_005::Layout_86c2d9babd4f
);
impl Binding for Binding_b76a788a7875 {
  const SPEC: BindingSpec = SPEC_b76a788a7875;
}

pub struct Binding_91f14694ae35;
pub const ID_91f14694ae35: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Map",
  "AddHousingMarker",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Map.AddHousingMarker(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.OutdoorTerritory.HousingMapMarkerInfo*,System.UInt16,System.Int32)"
);
pub const ABI_91f14694ae35: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xe2, 0x10, 0x64, 0x72, 0x14, 0x19, 0x4e, 0xf3, 0x51, 0xc4, 0xe3, 0x5b, 0x33, 0x8c, 0x71, 0x3e, 0xb5, 0x42,
  0xa9, 0xc4, 0xc5, 0xfc, 0x3c, 0x59, 0xa3, 0x4d, 0x02, 0x14, 0xed, 0xd1, 0xdd
]);
pub const SPEC_91f14694ae35: BindingSpec = BindingSpec::new(
  ID_91f14694ae35,
  BindingKind::Direct,
  ABI_91f14694ae35,
  super::layouts_005::Layout_06859a66bbff
);
impl Binding for Binding_91f14694ae35 {
  const SPEC: BindingSpec = SPEC_91f14694ae35;
}

pub struct Binding_5900ca00cadd;
pub const ID_5900ca00cadd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Map",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Map.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.Map*"
);
pub const ABI_5900ca00cadd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0xb5, 0xc5, 0x89, 0xb5, 0x2c, 0x66, 0x52, 0x81, 0x58, 0x0a, 0x2d, 0x21, 0x25, 0x1f, 0xdc, 0x12, 0xc0, 0xcc,
  0xae, 0x10, 0x83, 0x85, 0x7a, 0xfc, 0x50, 0xbc, 0xde, 0x33, 0x5f, 0x48, 0xda
]);
pub const SPEC_5900ca00cadd: BindingSpec = BindingSpec::new(
  ID_5900ca00cadd,
  BindingKind::Static,
  ABI_5900ca00cadd,
  super::layouts_005::Layout_06859a66bbff
);
impl Binding for Binding_5900ca00cadd {
  const SPEC: BindingSpec = SPEC_5900ca00cadd;
}

pub struct Binding_f26ca640b6cd;
pub const ID_f26ca640b6cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MapMarkerData",
  "SetData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MapMarkerData.SetData(System.UInt32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt32,System.Single,System.Single,System.Single,System.Single,System.UInt16,System.UInt32,System.UInt32,System.UInt32,System.UInt16,System.SByte)~FFXIVClientStructs.FFXIV.Client.Game.UI.MapMarkerData*"
);
pub const ABI_f26ca640b6cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0xb5, 0x94, 0x46, 0xfa, 0x14, 0x76, 0x0e, 0x06, 0x3f, 0x8c, 0xdd, 0xbf, 0x65, 0xd0, 0x2d, 0x46, 0x27, 0xe3,
  0x3b, 0x17, 0x60, 0x89, 0x04, 0x1d, 0xe1, 0x3d, 0xbf, 0xd9, 0xfa, 0x71, 0x2b
]);
pub const SPEC_f26ca640b6cd: BindingSpec = BindingSpec::new(
  ID_f26ca640b6cd,
  BindingKind::Direct,
  ABI_f26ca640b6cd,
  super::layouts_005::Layout_29e1bb0ad0f1
);
impl Binding for Binding_f26ca640b6cd {
  const SPEC: BindingSpec = SPEC_f26ca640b6cd;
}

pub struct Binding_e48d9ef8dd3a;
pub const ID_e48d9ef8dd3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MarkingController",
  "ClearFieldMarker",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController.ClearFieldMarker(System.UInt32)~System.Byte"
);
pub const ABI_e48d9ef8dd3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x84, 0x4e, 0x2a, 0x78, 0xa2, 0x83, 0x9b, 0x95, 0xda, 0xfb, 0x7f, 0x52, 0x0a, 0xd8, 0x9d, 0xd7, 0x63, 0xd5,
  0x8c, 0xe8, 0xa9, 0x16, 0xe3, 0xad, 0x80, 0x15, 0x42, 0x64, 0x0c, 0xf6, 0x3a
]);
pub const SPEC_e48d9ef8dd3a: BindingSpec = BindingSpec::new(
  ID_e48d9ef8dd3a,
  BindingKind::Direct,
  ABI_e48d9ef8dd3a,
  super::layouts_005::Layout_53b96b6a1923
);
impl Binding for Binding_e48d9ef8dd3a {
  const SPEC: BindingSpec = SPEC_e48d9ef8dd3a;
}

pub struct Binding_4dd87ca594dd;
pub const ID_4dd87ca594dd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MarkingController",
  "ClearFieldMarkers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController.ClearFieldMarkers~System.Byte"
);
pub const ABI_4dd87ca594dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0xaf, 0x89, 0x24, 0x6f, 0x12, 0x93, 0x84, 0x8f, 0x96, 0x94, 0xaf, 0x2e, 0xcd, 0xde, 0x40, 0x96, 0x55, 0xf9,
  0xaa, 0x75, 0x7d, 0x65, 0x7e, 0x05, 0xf1, 0x42, 0xfe, 0xc2, 0xd7, 0xbe, 0x5d
]);
pub const SPEC_4dd87ca594dd: BindingSpec = BindingSpec::new(
  ID_4dd87ca594dd,
  BindingKind::Direct,
  ABI_4dd87ca594dd,
  super::layouts_005::Layout_53b96b6a1923
);
impl Binding for Binding_4dd87ca594dd {
  const SPEC: BindingSpec = SPEC_4dd87ca594dd;
}

pub struct Binding_a5275d4a8e12;
pub const ID_a5275d4a8e12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MarkingController",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController*"
);
pub const ABI_a5275d4a8e12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xb9, 0xbe, 0xc1, 0x5a, 0xaf, 0x8e, 0x49, 0x75, 0xb0, 0x42, 0xb5, 0x34, 0x8b, 0x7e, 0xe6, 0xc9, 0x5e, 0xa1,
  0xb1, 0x42, 0x7e, 0x7f, 0xba, 0x90, 0x47, 0xf6, 0x11, 0x69, 0xaa, 0x14, 0x90
]);
pub const SPEC_a5275d4a8e12: BindingSpec = BindingSpec::new(
  ID_a5275d4a8e12,
  BindingKind::Static,
  ABI_a5275d4a8e12,
  super::layouts_005::Layout_53b96b6a1923
);
impl Binding for Binding_a5275d4a8e12 {
  const SPEC: BindingSpec = SPEC_a5275d4a8e12;
}

pub struct Binding_156f8d5c76b9;
pub const ID_156f8d5c76b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MarkingController",
  "PlaceFieldMarker",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController.PlaceFieldMarker(System.UInt32,System.Numerics.Vector3*)~System.Byte"
);
pub const ABI_156f8d5c76b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x56, 0x61, 0x15, 0x37, 0x95, 0x27, 0x03, 0x9a, 0x5e, 0x63, 0x35, 0x9b, 0x50, 0xed, 0x85, 0x35, 0x01, 0xc8,
  0xfb, 0x84, 0xfb, 0xba, 0xae, 0x68, 0xb9, 0x13, 0xdf, 0x10, 0x5e, 0xe7, 0xb2
]);
pub const SPEC_156f8d5c76b9: BindingSpec = BindingSpec::new(
  ID_156f8d5c76b9,
  BindingKind::Direct,
  ABI_156f8d5c76b9,
  super::layouts_005::Layout_53b96b6a1923
);
impl Binding for Binding_156f8d5c76b9 {
  const SPEC: BindingSpec = SPEC_156f8d5c76b9;
}

pub struct Binding_7198f767cea9;
pub const ID_7198f767cea9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MarkingController",
  "PlacePreset",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MarkingController.PlacePreset(FFXIVClientStructs.FFXIV.Client.Game.UI.MarkerPresetPlacement*)~System.Byte"
);
pub const ABI_7198f767cea9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x62, 0xdc, 0xa4, 0x23, 0x4a, 0xf7, 0xed, 0xd8, 0x97, 0xb5, 0x8f, 0x0d, 0x0e, 0xb9, 0x5d, 0xc7, 0xce, 0xae, 0xa0,
  0x1f, 0x44, 0xc3, 0xa9, 0xe1, 0xc7, 0xda, 0x27, 0x45, 0x62, 0xbf, 0x51, 0x54
]);
pub const SPEC_7198f767cea9: BindingSpec = BindingSpec::new(
  ID_7198f767cea9,
  BindingKind::Direct,
  ABI_7198f767cea9,
  super::layouts_005::Layout_53b96b6a1923
);
impl Binding for Binding_7198f767cea9 {
  const SPEC: BindingSpec = SPEC_7198f767cea9;
}

pub struct Binding_978815b39bd7;
pub const ID_978815b39bd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "GetAvailableHuntOrderRowId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.GetAvailableHuntOrderRowId(System.Byte)~System.Int32"
);
pub const ABI_978815b39bd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0xde, 0x47, 0xaa, 0x0f, 0xbf, 0x57, 0x07, 0xff, 0xa6, 0xe8, 0xfc, 0x07, 0x4e, 0xd6, 0x9f, 0x74, 0xa9, 0x6d,
  0x36, 0x85, 0x89, 0x15, 0x98, 0xad, 0x83, 0x2f, 0xdf, 0x6e, 0xc4, 0xc3, 0x16
]);
pub const SPEC_978815b39bd7: BindingSpec = BindingSpec::new(
  ID_978815b39bd7,
  BindingKind::Direct,
  ABI_978815b39bd7,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_978815b39bd7 {
  const SPEC: BindingSpec = SPEC_978815b39bd7;
}

pub struct Binding_44bc6c034728;
pub const ID_44bc6c034728: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "GetKillCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.GetKillCount(System.Byte,System.Byte)~System.Int32"
);
pub const ABI_44bc6c034728: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0x92, 0xef, 0x0e, 0xf5, 0x41, 0x51, 0x28, 0xab, 0x74, 0x8b, 0x36, 0x69, 0x0e, 0x4f, 0xb0, 0x6d, 0x6a, 0x83,
  0x2f, 0xbd, 0x61, 0x9b, 0x75, 0x12, 0xe4, 0x81, 0xdc, 0x30, 0x76, 0x84, 0x28
]);
pub const SPEC_44bc6c034728: BindingSpec = BindingSpec::new(
  ID_44bc6c034728,
  BindingKind::Direct,
  ABI_44bc6c034728,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_44bc6c034728 {
  const SPEC: BindingSpec = SPEC_44bc6c034728;
}

pub struct Binding_9df1a53bfea0;
pub const ID_9df1a53bfea0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "GetMarkIndexFromItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.GetMarkIndexFromItemId(System.UInt32)~System.Byte"
);
pub const ABI_9df1a53bfea0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0xae, 0x38, 0x82, 0xc0, 0x6b, 0x5f, 0x32, 0x04, 0x96, 0x11, 0xfa, 0x9f, 0xe8, 0x31, 0xe4, 0xbf, 0xed, 0x0b,
  0x3a, 0x02, 0x25, 0x75, 0x14, 0xd4, 0x2f, 0xd2, 0x41, 0xa1, 0x34, 0x10, 0xcc
]);
pub const SPEC_9df1a53bfea0: BindingSpec = BindingSpec::new(
  ID_9df1a53bfea0,
  BindingKind::Direct,
  ABI_9df1a53bfea0,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_9df1a53bfea0 {
  const SPEC: BindingSpec = SPEC_9df1a53bfea0;
}

pub struct Binding_0120067e71a0;
pub const ID_0120067e71a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "GetObtainedHuntOrderRowId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.GetObtainedHuntOrderRowId(System.Byte)~System.Int32"
);
pub const ABI_0120067e71a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0xab, 0x11, 0xd3, 0xe1, 0x11, 0x7b, 0xd0, 0xa6, 0x22, 0x00, 0xb0, 0x75, 0xf2, 0x68, 0x3a, 0x48, 0x6f, 0xe6,
  0xf7, 0x49, 0x0b, 0xb4, 0xc7, 0x37, 0xc9, 0x51, 0xb7, 0xd9, 0x78, 0x50, 0xce
]);
pub const SPEC_0120067e71a0: BindingSpec = BindingSpec::new(
  ID_0120067e71a0,
  BindingKind::Direct,
  ABI_0120067e71a0,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_0120067e71a0 {
  const SPEC: BindingSpec = SPEC_0120067e71a0;
}

pub struct Binding_f39ce2781205;
pub const ID_f39ce2781205: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt*"
);
pub const ABI_f39ce2781205: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x20, 0xf8, 0x7f, 0xe3, 0xf1, 0x30, 0xd2, 0xb8, 0x91, 0x2a, 0x05, 0xc1, 0x85, 0xa0, 0x49, 0x60, 0x78, 0xde,
  0x9a, 0x92, 0xf0, 0x69, 0xf9, 0x29, 0x1b, 0x15, 0x5e, 0x1a, 0xdd, 0x2e, 0x15
]);
pub const SPEC_f39ce2781205: BindingSpec = BindingSpec::new(
  ID_f39ce2781205,
  BindingKind::Static,
  ABI_f39ce2781205,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_f39ce2781205 {
  const SPEC: BindingSpec = SPEC_f39ce2781205;
}

pub struct Binding_ee47c492238f;
pub const ID_ee47c492238f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "IsHuntTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.IsHuntTarget(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)~System.Boolean"
);
pub const ABI_ee47c492238f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0x50, 0x17, 0xff, 0x10, 0xc6, 0x1b, 0xc5, 0xa4, 0x06, 0x3b, 0x02, 0x24, 0x28, 0x50, 0x43, 0x0e, 0x89, 0xa9,
  0x7a, 0xfc, 0xc0, 0xfb, 0xc8, 0xdb, 0x0a, 0x27, 0x46, 0x6b, 0x16, 0x5f, 0x0a
]);
pub const SPEC_ee47c492238f: BindingSpec = BindingSpec::new(
  ID_ee47c492238f,
  BindingKind::Direct,
  ABI_ee47c492238f,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_ee47c492238f {
  const SPEC: BindingSpec = SPEC_ee47c492238f;
}

pub struct Binding_72f10322c3dc;
pub const ID_72f10322c3dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "MobHunt",
  "IsMarkBillUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.MobHunt.IsMarkBillUnlocked(System.Byte)~System.Boolean"
);
pub const ABI_72f10322c3dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x47, 0x8f, 0x8e, 0x70, 0x7b, 0xc8, 0xda, 0xf6, 0x68, 0xc7, 0x4d, 0x1c, 0xce, 0x83, 0x44, 0x18, 0xaa, 0x91,
  0x9d, 0xf2, 0x6d, 0xee, 0x1c, 0x04, 0x41, 0x26, 0x6f, 0xf2, 0xed, 0xe5, 0xff
]);
pub const SPEC_72f10322c3dc: BindingSpec = BindingSpec::new(
  ID_72f10322c3dc,
  BindingKind::Direct,
  ABI_72f10322c3dc,
  super::layouts_005::Layout_6b367304319b
);
impl Binding for Binding_72f10322c3dc {
  const SPEC: BindingSpec = SPEC_72f10322c3dc;
}

pub struct Binding_ed45cfc4d1d9;
pub const ID_ed45cfc4d1d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "NpcTrade",
  "CanSatisfyRequests",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.NpcTrade.CanSatisfyRequests~System.Boolean"
);
pub const ABI_ed45cfc4d1d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0xbb, 0x68, 0x94, 0x08, 0x78, 0xe3, 0x0c, 0x1c, 0xd4, 0x0f, 0x5b, 0x44, 0x71, 0xe5, 0x0d, 0x2d, 0xac, 0x30,
  0xb5, 0xcb, 0xc8, 0xda, 0xd8, 0xe5, 0xed, 0x59, 0x6c, 0x98, 0x84, 0x0b, 0xf0
]);
pub const SPEC_ed45cfc4d1d9: BindingSpec = BindingSpec::new(
  ID_ed45cfc4d1d9,
  BindingKind::Direct,
  ABI_ed45cfc4d1d9,
  super::layouts_005::Layout_fe23541dffe6
);
impl Binding for Binding_ed45cfc4d1d9 {
  const SPEC: BindingSpec = SPEC_ed45cfc4d1d9;
}

pub struct Binding_30646f68734e;
pub const ID_30646f68734e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "NpcTrade",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.NpcTrade.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.UI.NpcTrade*"
);
pub const ABI_30646f68734e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0xcc, 0xb4, 0x40, 0xa1, 0x26, 0xa5, 0x27, 0xb3, 0x36, 0x8c, 0xa0, 0x36, 0x5d, 0xd9, 0x45, 0xcf, 0x42, 0x67,
  0x39, 0x46, 0x29, 0x1d, 0x78, 0x7b, 0x23, 0xcd, 0x05, 0xb9, 0xd6, 0xf8, 0xce
]);
pub const SPEC_30646f68734e: BindingSpec = BindingSpec::new(
  ID_30646f68734e,
  BindingKind::Virtual,
  ABI_30646f68734e,
  super::layouts_005::Layout_fe23541dffe6
);
impl Binding for Binding_30646f68734e {
  const SPEC: BindingSpec = SPEC_30646f68734e;
}

pub struct Binding_0d65fcc8f4d2;
pub const ID_0d65fcc8f4d2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "NpcYell",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.NpcYell.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.NpcYell*"
);
pub const ABI_0d65fcc8f4d2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0xd0, 0x53, 0x41, 0xee, 0xb4, 0x8c, 0xa3, 0x2c, 0xe5, 0xaf, 0xca, 0xbe, 0x7c, 0x12, 0x1f, 0xce, 0x60, 0x89,
  0xdc, 0x2b, 0x62, 0x6d, 0x0e, 0x36, 0x1c, 0x8e, 0x66, 0xce, 0x7c, 0x9c, 0xbc
]);
pub const SPEC_0d65fcc8f4d2: BindingSpec = BindingSpec::new(
  ID_0d65fcc8f4d2,
  BindingKind::Static,
  ABI_0d65fcc8f4d2,
  super::layouts_005::Layout_0d3627399581
);
impl Binding for Binding_0d65fcc8f4d2 {
  const SPEC: BindingSpec = SPEC_0d65fcc8f4d2;
}

pub struct Binding_1604959f28f7;
pub const ID_1604959f28f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetBeastTribeCurrentReputation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetBeastTribeCurrentReputation(System.Byte)~System.UInt16"
);
pub const ABI_1604959f28f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x72, 0x58, 0xe7, 0x60, 0x01, 0x9f, 0xf4, 0xc8, 0xaa, 0x55, 0xc7, 0xe7, 0xe6, 0xd0, 0xd9, 0xf0, 0x35, 0x02,
  0xf7, 0x17, 0x31, 0x29, 0xd0, 0x34, 0x6c, 0x00, 0x2d, 0x11, 0x81, 0xad, 0x19
]);
pub const SPEC_1604959f28f7: BindingSpec = BindingSpec::new(
  ID_1604959f28f7,
  BindingKind::Direct,
  ABI_1604959f28f7,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_1604959f28f7 {
  const SPEC: BindingSpec = SPEC_1604959f28f7;
}

pub struct Binding_0bedf2c3072a;
pub const ID_0bedf2c3072a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetBeastTribeNeededReputation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetBeastTribeNeededReputation(System.Byte)~System.UInt16"
);
pub const ABI_0bedf2c3072a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0x28, 0x29, 0x26, 0x11, 0x38, 0x72, 0x32, 0x2d, 0x44, 0x02, 0xd2, 0xd5, 0x62, 0x68, 0x78, 0x3d, 0x09, 0xcb,
  0x6c, 0x79, 0x61, 0x35, 0x2e, 0xd1, 0x00, 0x40, 0xf7, 0x04, 0xc0, 0xc5, 0x61
]);
pub const SPEC_0bedf2c3072a: BindingSpec = BindingSpec::new(
  ID_0bedf2c3072a,
  BindingKind::Direct,
  ABI_0bedf2c3072a,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_0bedf2c3072a {
  const SPEC: BindingSpec = SPEC_0bedf2c3072a;
}

pub struct Binding_aadb6e6730a9;
pub const ID_aadb6e6730a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetBeastTribeRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetBeastTribeRank(System.Byte)~System.Byte"
);
pub const ABI_aadb6e6730a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x53, 0xea, 0xee, 0xd4, 0x51, 0x28, 0x3c, 0x7b, 0xdb, 0x37, 0xcd, 0x0f, 0xad, 0x79, 0xd8, 0x2c, 0x3a, 0x43,
  0xe0, 0xf1, 0xe4, 0x06, 0x77, 0x11, 0x47, 0xd3, 0x8d, 0xff, 0xfb, 0x76, 0x2e
]);
pub const SPEC_aadb6e6730a9: BindingSpec = BindingSpec::new(
  ID_aadb6e6730a9,
  BindingKind::Direct,
  ABI_aadb6e6730a9,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_aadb6e6730a9 {
  const SPEC: BindingSpec = SPEC_aadb6e6730a9;
}

pub struct Binding_96011246f80a;
pub const ID_96011246f80a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetClassJobExp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetClassJobExp(System.UInt32)~System.UInt32"
);
pub const ABI_96011246f80a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x21, 0xa7, 0xe7, 0x68, 0x97, 0x1b, 0xf9, 0x71, 0xa6, 0x52, 0x16, 0x84, 0x67, 0xe8, 0x84, 0xfa, 0x01, 0x88,
  0xa8, 0xbe, 0x48, 0xba, 0xb6, 0xaa, 0x7e, 0xf2, 0x45, 0xef, 0x9d, 0xd0, 0xa6
]);
pub const SPEC_96011246f80a: BindingSpec = BindingSpec::new(
  ID_96011246f80a,
  BindingKind::Direct,
  ABI_96011246f80a,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_96011246f80a {
  const SPEC: BindingSpec = SPEC_96011246f80a;
}

pub struct Binding_1f9e4869f25e;
pub const ID_1f9e4869f25e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetClassJobLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetClassJobLevel(System.Int32,System.Boolean)~System.UInt16"
);
pub const ABI_1f9e4869f25e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x1d, 0x22, 0x88, 0x5b, 0x58, 0x30, 0x86, 0x87, 0x0c, 0xb4, 0x79, 0x90, 0x8c, 0x82, 0x3b, 0xfe, 0x9d, 0xa0,
  0xfc, 0x4d, 0xdb, 0xd4, 0x5b, 0xe8, 0x41, 0x29, 0xaa, 0x40, 0x08, 0xf2, 0x02
]);
pub const SPEC_1f9e4869f25e: BindingSpec = BindingSpec::new(
  ID_1f9e4869f25e,
  BindingKind::Direct,
  ABI_1f9e4869f25e,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_1f9e4869f25e {
  const SPEC: BindingSpec = SPEC_1f9e4869f25e;
}

pub struct Binding_7253ab207580;
pub const ID_7253ab207580: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetClassJobNeededExp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetClassJobNeededExp(System.Int32)~System.UInt32"
);
pub const ABI_7253ab207580: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xc7, 0xad, 0xfd, 0x66, 0x4c, 0xbf, 0xfa, 0xac, 0x33, 0x21, 0x1c, 0x2e, 0xb9, 0xfe, 0x40, 0xa2, 0x52, 0x26,
  0x37, 0x4a, 0x0d, 0xd7, 0xee, 0x95, 0xb0, 0x30, 0x74, 0x8a, 0x72, 0x6f, 0xd4
]);
pub const SPEC_7253ab207580: BindingSpec = BindingSpec::new(
  ID_7253ab207580,
  BindingKind::Direct,
  ABI_7253ab207580,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_7253ab207580 {
  const SPEC: BindingSpec = SPEC_7253ab207580;
}

pub struct Binding_2e6b3a000354;
pub const ID_2e6b3a000354: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetCurrentClassJobContentMaxLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetCurrentClassJobContentMaxLevel~System.Byte"
);
pub const ABI_2e6b3a000354: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x71, 0xb8, 0x02, 0x4d, 0xff, 0x28, 0xb4, 0x4a, 0x18, 0x84, 0x90, 0x80, 0xff, 0xa6, 0x99, 0x9c, 0x52, 0xe0,
  0xc1, 0xf6, 0xdb, 0x74, 0x5c, 0xd2, 0x92, 0xbe, 0xa6, 0xbc, 0x71, 0x77, 0xa5
]);
pub const SPEC_2e6b3a000354: BindingSpec = BindingSpec::new(
  ID_2e6b3a000354,
  BindingKind::Direct,
  ABI_2e6b3a000354,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_2e6b3a000354 {
  const SPEC: BindingSpec = SPEC_2e6b3a000354;
}

pub struct Binding_ce7a02a852a4;
pub const ID_ce7a02a852a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetCurrentClassJobExp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetCurrentClassJobExp~System.UInt32"
);
pub const ABI_ce7a02a852a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xaa, 0x7e, 0xae, 0x66, 0xd9, 0x2a, 0x66, 0xbd, 0x8a, 0xf3, 0x18, 0x25, 0x90, 0x6d, 0x6d, 0x93, 0xf4, 0x58,
  0x16, 0x75, 0xdb, 0xa5, 0xb6, 0x76, 0x90, 0x25, 0x29, 0x53, 0x1a, 0x5c, 0x76
]);
pub const SPEC_ce7a02a852a4: BindingSpec = BindingSpec::new(
  ID_ce7a02a852a4,
  BindingKind::Direct,
  ABI_ce7a02a852a4,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_ce7a02a852a4 {
  const SPEC: BindingSpec = SPEC_ce7a02a852a4;
}

pub struct Binding_df5fb7be0440;
pub const ID_df5fb7be0440: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetCurrentClassJobMaxLevel",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetCurrentClassJobMaxLevel~System.Byte"
);
pub const ABI_df5fb7be0440: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0xd5, 0xf0, 0xe9, 0x6f, 0x17, 0x44, 0x60, 0xe5, 0x65, 0x41, 0xbf, 0xca, 0x50, 0x8b, 0x1a, 0xa2, 0x02, 0x9d,
  0x65, 0xce, 0x2e, 0xa9, 0x93, 0xf2, 0x67, 0xe2, 0x3e, 0xcb, 0xe5, 0xd2, 0x59
]);
pub const SPEC_df5fb7be0440: BindingSpec = BindingSpec::new(
  ID_df5fb7be0440,
  BindingKind::Direct,
  ABI_df5fb7be0440,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_df5fb7be0440 {
  const SPEC: BindingSpec = SPEC_df5fb7be0440;
}

pub struct Binding_0e57fbccbc2e;
pub const ID_0e57fbccbc2e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetCurrentClassJobNeededExp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetCurrentClassJobNeededExp~System.UInt32"
);
pub const ABI_0e57fbccbc2e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xef, 0xc9, 0x6c, 0xe0, 0xe6, 0x13, 0xdc, 0x14, 0x27, 0x60, 0xcc, 0x04, 0x5e, 0x35, 0x77, 0x84, 0x29, 0xa5,
  0x44, 0x1f, 0x95, 0xc2, 0x72, 0x5f, 0x3a, 0x7f, 0xd2, 0x0b, 0x6a, 0x09, 0x17
]);
pub const SPEC_0e57fbccbc2e: BindingSpec = BindingSpec::new(
  ID_0e57fbccbc2e,
  BindingKind::Direct,
  ABI_0e57fbccbc2e,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_0e57fbccbc2e {
  const SPEC: BindingSpec = SPEC_0e57fbccbc2e;
}

pub struct Binding_940383b52855;
pub const ID_940383b52855: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetGrandCompanyRank",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetGrandCompanyRank~System.Byte"
);
pub const ABI_940383b52855: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0xac, 0x86, 0xbe, 0x9b, 0x08, 0x42, 0x61, 0x43, 0x39, 0x84, 0xec, 0xf6, 0x14, 0xdf, 0xfc, 0x67, 0xca, 0x0e,
  0x3b, 0xf4, 0x51, 0x14, 0xea, 0x00, 0xa4, 0xf8, 0x49, 0x1c, 0xcb, 0x1f, 0x85
]);
pub const SPEC_940383b52855: BindingSpec = BindingSpec::new(
  ID_940383b52855,
  BindingKind::Direct,
  ABI_940383b52855,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_940383b52855 {
  const SPEC: BindingSpec = SPEC_940383b52855;
}

pub struct Binding_e29f41818dbb;
pub const ID_e29f41818dbb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetWeeklyBingoExpMultiplier",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetWeeklyBingoExpMultiplier~System.UInt32"
);
pub const ABI_e29f41818dbb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0xa3, 0x71, 0x1a, 0xb3, 0x31, 0x22, 0xd5, 0x9e, 0xb8, 0x36, 0x52, 0x1a, 0x7b, 0x5d, 0xd7, 0xdd, 0x25, 0xed,
  0x3d, 0x93, 0x06, 0x41, 0xde, 0xbf, 0x28, 0xc4, 0xfe, 0xbf, 0x88, 0xeb, 0xdd
]);
pub const SPEC_e29f41818dbb: BindingSpec = BindingSpec::new(
  ID_e29f41818dbb,
  BindingKind::Direct,
  ABI_e29f41818dbb,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_e29f41818dbb {
  const SPEC: BindingSpec = SPEC_e29f41818dbb;
}

pub struct Binding_0918976cf71e;
pub const ID_0918976cf71e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetWeeklyBingoExpireUnixTimestamp",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetWeeklyBingoExpireUnixTimestamp~System.Int32"
);
pub const ABI_0918976cf71e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x71, 0x85, 0x9e, 0x1e, 0xd4, 0xb4, 0xbe, 0xcb, 0x5f, 0x27, 0xba, 0xd6, 0x8b, 0x3c, 0x41, 0xc5, 0xb2, 0x7b,
  0x89, 0xba, 0x95, 0xba, 0x13, 0x74, 0x8f, 0x71, 0x46, 0x23, 0x7d, 0x71, 0x54
]);
pub const SPEC_0918976cf71e: BindingSpec = BindingSpec::new(
  ID_0918976cf71e,
  BindingKind::Direct,
  ABI_0918976cf71e,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_0918976cf71e {
  const SPEC: BindingSpec = SPEC_0918976cf71e;
}

pub struct Binding_e98aab9511c9;
pub const ID_e98aab9511c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "GetWeeklyBingoFlagsValue",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.GetWeeklyBingoFlagsValue(System.UInt32)~System.UInt32"
);
pub const ABI_e98aab9511c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x55, 0x16, 0x3e, 0xbf, 0x48, 0xff, 0xac, 0x19, 0xd7, 0xa3, 0x52, 0x1c, 0x76, 0x0c, 0xf6, 0x97, 0x07, 0x78,
  0x16, 0x14, 0x82, 0x60, 0x3a, 0x9c, 0x76, 0x5c, 0xa8, 0x2a, 0xa6, 0x2f, 0x71
]);
pub const SPEC_e98aab9511c9: BindingSpec = BindingSpec::new(
  ID_e98aab9511c9,
  BindingKind::Direct,
  ABI_e98aab9511c9,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_e98aab9511c9 {
  const SPEC: BindingSpec = SPEC_e98aab9511c9;
}

pub struct Binding_1b7e53f4bf6e;
pub const ID_1b7e53f4bf6e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState*"
);
pub const ABI_1b7e53f4bf6e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xda, 0x3b, 0xd5, 0x3f, 0xf6, 0x3a, 0x11, 0x19, 0x9f, 0x2b, 0x49, 0x02, 0x14, 0x00, 0xef, 0x69, 0xb8, 0x78,
  0x2f, 0xc9, 0x82, 0xa1, 0xde, 0x67, 0x48, 0xaa, 0xfa, 0x15, 0x72, 0xb9, 0x0c
]);
pub const SPEC_1b7e53f4bf6e: BindingSpec = BindingSpec::new(
  ID_1b7e53f4bf6e,
  BindingKind::Static,
  ABI_1b7e53f4bf6e,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_1b7e53f4bf6e {
  const SPEC: BindingSpec = SPEC_1b7e53f4bf6e;
}

pub struct Binding_b2bb1526db81;
pub const ID_b2bb1526db81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsAdventureComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsAdventureComplete(System.UInt32)~System.Boolean"
);
pub const ABI_b2bb1526db81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0x04, 0xef, 0x47, 0x79, 0xbc, 0xac, 0x86, 0x3d, 0x74, 0xed, 0xe4, 0xa7, 0x48, 0x99, 0xd3, 0xec, 0x44, 0xef,
  0xb0, 0x69, 0x55, 0x67, 0xa9, 0xc6, 0x25, 0xdc, 0x30, 0x9c, 0xbd, 0x3c, 0x63
]);
pub const SPEC_b2bb1526db81: BindingSpec = BindingSpec::new(
  ID_b2bb1526db81,
  BindingKind::Direct,
  ABI_b2bb1526db81,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_b2bb1526db81 {
  const SPEC: BindingSpec = SPEC_b2bb1526db81;
}

pub struct Binding_93914ec7eb60;
pub const ID_93914ec7eb60: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsAetherCurrentZoneComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsAetherCurrentZoneComplete(System.UInt32)~System.Boolean"
);
pub const ABI_93914ec7eb60: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x57, 0xd4, 0x01, 0x2a, 0x89, 0x31, 0x09, 0x11, 0xa8, 0x83, 0xa3, 0x50, 0x28, 0x61, 0xb2, 0x01, 0x62, 0xf3,
  0xad, 0xf1, 0x74, 0xc9, 0xda, 0xf5, 0x78, 0x92, 0xeb, 0xa4, 0xf7, 0xce, 0x35
]);
pub const SPEC_93914ec7eb60: BindingSpec = BindingSpec::new(
  ID_93914ec7eb60,
  BindingKind::Direct,
  ABI_93914ec7eb60,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_93914ec7eb60 {
  const SPEC: BindingSpec = SPEC_93914ec7eb60;
}

pub struct Binding_8cbfb21cdf64;
pub const ID_8cbfb21cdf64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsBattleMentor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsBattleMentor~System.Boolean"
);
pub const ABI_8cbfb21cdf64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0x84, 0xbd, 0x3a, 0x29, 0x1a, 0x30, 0x7e, 0x1d, 0x34, 0x05, 0xaa, 0xf4, 0x8f, 0xb0, 0xe3, 0x7d, 0x46, 0x0d,
  0x99, 0x49, 0x29, 0x27, 0xd1, 0xa8, 0xbc, 0xc6, 0x7a, 0x7a, 0x84, 0x07, 0x8d
]);
pub const SPEC_8cbfb21cdf64: BindingSpec = BindingSpec::new(
  ID_8cbfb21cdf64,
  BindingKind::Direct,
  ABI_8cbfb21cdf64,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_8cbfb21cdf64 {
  const SPEC: BindingSpec = SPEC_8cbfb21cdf64;
}

pub struct Binding_b96aee00e5b3;
pub const ID_b96aee00e5b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsFolkloreBookUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsFolkloreBookUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_b96aee00e5b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0xa2, 0x70, 0x56, 0xe8, 0x73, 0x10, 0xb2, 0xd9, 0xf5, 0x2d, 0x0d, 0x8b, 0x73, 0x17, 0xb0, 0xf8, 0x0e, 0xf0,
  0x72, 0xa5, 0x04, 0x4e, 0x3f, 0xfc, 0xa3, 0x38, 0xc8, 0xf4, 0x86, 0x64, 0xa3
]);
pub const SPEC_b96aee00e5b3: BindingSpec = BindingSpec::new(
  ID_b96aee00e5b3,
  BindingKind::Direct,
  ABI_b96aee00e5b3,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_b96aee00e5b3 {
  const SPEC: BindingSpec = SPEC_b96aee00e5b3;
}

pub struct Binding_2e22590c4019;
pub const ID_2e22590c4019: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsFramersKitUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsFramersKitUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_2e22590c4019: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x70, 0x70, 0x8c, 0xe3, 0x02, 0x1d, 0xab, 0x42, 0xe9, 0x5f, 0x1c, 0x14, 0xae, 0x5b, 0xbf, 0x02, 0xff, 0x55,
  0xea, 0xe9, 0xf8, 0xb3, 0x19, 0xa8, 0x2e, 0x51, 0x6f, 0x4e, 0xbe, 0xb4, 0x9b
]);
pub const SPEC_2e22590c4019: BindingSpec = BindingSpec::new(
  ID_2e22590c4019,
  BindingKind::Direct,
  ABI_2e22590c4019,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_2e22590c4019 {
  const SPEC: BindingSpec = SPEC_2e22590c4019;
}

pub struct Binding_b6a549d45cdd;
pub const ID_b6a549d45cdd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsGlassesStyleUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsGlassesStyleUnlocked(System.UInt16)~System.Boolean"
);
pub const ABI_b6a549d45cdd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x24, 0xae, 0x7c, 0x46, 0x8c, 0x16, 0x83, 0xa7, 0x87, 0xf0, 0xbb, 0xf4, 0x80, 0xd3, 0xa6, 0x12, 0x24, 0x7c,
  0xa8, 0x6e, 0x94, 0xd7, 0x16, 0xa8, 0x02, 0x27, 0x2a, 0x5a, 0xe7, 0xff, 0x9c
]);
pub const SPEC_b6a549d45cdd: BindingSpec = BindingSpec::new(
  ID_b6a549d45cdd,
  BindingKind::Direct,
  ABI_b6a549d45cdd,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_b6a549d45cdd {
  const SPEC: BindingSpec = SPEC_b6a549d45cdd;
}

pub struct Binding_d97426e02b76;
pub const ID_d97426e02b76: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsGlassesUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsGlassesUnlocked(System.UInt16)~System.Boolean"
);
pub const ABI_d97426e02b76: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0xa3, 0x4b, 0x35, 0x63, 0x05, 0xcf, 0x96, 0x67, 0x88, 0x7b, 0x3c, 0x54, 0xa4, 0x38, 0x9e, 0x26, 0x2a, 0x0d,
  0x7d, 0x59, 0x73, 0xd8, 0xf5, 0xa4, 0x80, 0x3c, 0xbf, 0x81, 0x57, 0x8d, 0xa4
]);
pub const SPEC_d97426e02b76: BindingSpec = BindingSpec::new(
  ID_d97426e02b76,
  BindingKind::Direct,
  ABI_d97426e02b76,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_d97426e02b76 {
  const SPEC: BindingSpec = SPEC_d97426e02b76;
}

pub struct Binding_af724f768825;
pub const ID_af724f768825: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMcGuffinUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMcGuffinUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_af724f768825: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0xbe, 0x3e, 0xa5, 0xd7, 0x81, 0x5e, 0x47, 0x65, 0xb6, 0xdb, 0x53, 0xac, 0x12, 0xa5, 0x3f, 0x6e, 0x9a, 0xb2,
  0x62, 0x57, 0xe8, 0x90, 0x63, 0x2b, 0x4f, 0xda, 0xb4, 0x35, 0xb2, 0x8b, 0x30
]);
pub const SPEC_af724f768825: BindingSpec = BindingSpec::new(
  ID_af724f768825,
  BindingKind::Direct,
  ABI_af724f768825,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_af724f768825 {
  const SPEC: BindingSpec = SPEC_af724f768825;
}

pub struct Binding_303ff435d358;
pub const ID_303ff435d358: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMeisterFlag",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMeisterFlag(System.UInt32)~System.Boolean"
);
pub const ABI_303ff435d358: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x1e, 0x77, 0xdc, 0xfd, 0x46, 0x06, 0x7a, 0x8a, 0x88, 0xb2, 0xb7, 0xe4, 0x8c, 0xf9, 0xf9, 0x80, 0xc7, 0x1b,
  0x5f, 0xf8, 0x92, 0x30, 0x8c, 0x96, 0x1d, 0x5b, 0x53, 0x96, 0x3d, 0xd4, 0x01
]);
pub const SPEC_303ff435d358: BindingSpec = BindingSpec::new(
  ID_303ff435d358,
  BindingKind::Direct,
  ABI_303ff435d358,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_303ff435d358 {
  const SPEC: BindingSpec = SPEC_303ff435d358;
}

pub struct Binding_3cc417796edb;
pub const ID_3cc417796edb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMeisterFlagAndHasSoulStoneEquipped",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMeisterFlagAndHasSoulStoneEquipped(System.UInt32)~System.Boolean"
);
pub const ABI_3cc417796edb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0x09, 0xb0, 0xe4, 0x58, 0x51, 0xf1, 0x88, 0x68, 0xbd, 0xee, 0xbe, 0x4e, 0x3c, 0xaa, 0xcc, 0x44, 0xe8, 0x1c,
  0xca, 0x42, 0xb3, 0xa0, 0x60, 0x01, 0xf0, 0x1e, 0x96, 0xb9, 0x81, 0x9b, 0x5d
]);
pub const SPEC_3cc417796edb: BindingSpec = BindingSpec::new(
  ID_3cc417796edb,
  BindingKind::Direct,
  ABI_3cc417796edb,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_3cc417796edb {
  const SPEC: BindingSpec = SPEC_3cc417796edb;
}

pub struct Binding_b86c180c20d3;
pub const ID_b86c180c20d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMeisterFlagMaxCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMeisterFlagMaxCount~System.Boolean"
);
pub const ABI_b86c180c20d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x47, 0xa3, 0x31, 0x57, 0x9a, 0xb1, 0x2e, 0x09, 0xa6, 0x01, 0x14, 0x60, 0x3f, 0x4d, 0xb3, 0x76, 0x57, 0x1b,
  0x44, 0x35, 0xa8, 0xfe, 0xe9, 0x41, 0x55, 0x0b, 0x24, 0x3a, 0x1b, 0x4c, 0xaf
]);
pub const SPEC_b86c180c20d3: BindingSpec = BindingSpec::new(
  ID_b86c180c20d3,
  BindingKind::Direct,
  ABI_b86c180c20d3,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_b86c180c20d3 {
  const SPEC: BindingSpec = SPEC_b86c180c20d3;
}

pub struct Binding_d8ecdbaa19b5;
pub const ID_d8ecdbaa19b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMentor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMentor~System.Boolean"
);
pub const ABI_d8ecdbaa19b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x15, 0x90, 0xfc, 0x97, 0xd6, 0x0c, 0x20, 0x5a, 0x66, 0xbf, 0x92, 0x4a, 0xef, 0x2b, 0x8f, 0xec, 0xe9, 0xe4,
  0x71, 0x22, 0x0f, 0x6c, 0x59, 0xe5, 0xd3, 0x67, 0x07, 0x32, 0xaf, 0x02, 0x4f
]);
pub const SPEC_d8ecdbaa19b5: BindingSpec = BindingSpec::new(
  ID_d8ecdbaa19b5,
  BindingKind::Direct,
  ABI_d8ecdbaa19b5,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_d8ecdbaa19b5 {
  const SPEC: BindingSpec = SPEC_d8ecdbaa19b5;
}

pub struct Binding_d2c86c6d9bd7;
pub const ID_d2c86c6d9bd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsMountUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsMountUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_d2c86c6d9bd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x51, 0x6d, 0x77, 0xb1, 0x00, 0x82, 0x33, 0xa9, 0x64, 0x08, 0x46, 0x8b, 0x78, 0xe3, 0xb0, 0xa7, 0x94, 0xc3,
  0x37, 0x85, 0xcb, 0xb7, 0xf2, 0xcd, 0x49, 0x17, 0x3e, 0x79, 0xe1, 0x4d, 0x57
]);
pub const SPEC_d2c86c6d9bd7: BindingSpec = BindingSpec::new(
  ID_d2c86c6d9bd7,
  BindingKind::Direct,
  ABI_d2c86c6d9bd7,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_d2c86c6d9bd7 {
  const SPEC: BindingSpec = SPEC_d2c86c6d9bd7;
}

pub struct Binding_30a7475ee468;
pub const ID_30a7475ee468: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsNovice",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsNovice~System.Boolean"
);
pub const ABI_30a7475ee468: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x21, 0x40, 0xb4, 0xfe, 0xd8, 0x4f, 0xb6, 0xe5, 0xf3, 0xdd, 0x18, 0x1a, 0xe9, 0x06, 0xef, 0x74, 0x6f, 0x69,
  0x53, 0x3f, 0x15, 0xba, 0xd0, 0x54, 0x69, 0xd2, 0x9c, 0xbb, 0xd6, 0x43, 0x75
]);
pub const SPEC_30a7475ee468: BindingSpec = BindingSpec::new(
  ID_30a7475ee468,
  BindingKind::Direct,
  ABI_30a7475ee468,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_30a7475ee468 {
  const SPEC: BindingSpec = SPEC_30a7475ee468;
}

pub struct Binding_017b1c444c18;
pub const ID_017b1c444c18: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsOrchestrionRollUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsOrchestrionRollUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_017b1c444c18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0xe8, 0xd1, 0x7a, 0xd5, 0xec, 0x05, 0x32, 0xdb, 0x1d, 0x00, 0x8c, 0x62, 0xd9, 0xdb, 0xf1, 0x96, 0xd3, 0x28,
  0xf1, 0x95, 0xdb, 0x04, 0xe9, 0xd4, 0x44, 0xa4, 0x12, 0x2d, 0x10, 0x17, 0xdd
]);
pub const SPEC_017b1c444c18: BindingSpec = BindingSpec::new(
  ID_017b1c444c18,
  BindingKind::Direct,
  ABI_017b1c444c18,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_017b1c444c18 {
  const SPEC: BindingSpec = SPEC_017b1c444c18;
}

pub struct Binding_2de8f7b0bb79;
pub const ID_2de8f7b0bb79: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "PlayerState",
  "IsOrnamentUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState.IsOrnamentUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_2de8f7b0bb79: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x66, 0xc9, 0x99, 0x71, 0x0d, 0xfb, 0xac, 0xfa, 0xa6, 0xa8, 0x01, 0x47, 0xc6, 0x72, 0xc5, 0xbe, 0x64, 0xc0,
  0x6b, 0x50, 0xfd, 0x8c, 0xa0, 0xb0, 0xe4, 0x67, 0xc8, 0x52, 0xc3, 0x4e, 0x59
]);
pub const SPEC_2de8f7b0bb79: BindingSpec = BindingSpec::new(
  ID_2de8f7b0bb79,
  BindingKind::Direct,
  ABI_2de8f7b0bb79,
  super::layouts_005::Layout_41f96857872e
);
impl Binding for Binding_2de8f7b0bb79 {
  const SPEC: BindingSpec = SPEC_2de8f7b0bb79;
}
