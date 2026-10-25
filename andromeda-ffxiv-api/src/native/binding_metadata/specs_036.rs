#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_abc4c22df1e7;
pub const ID_abc4c22df1e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetBackground",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetBackground(System.UInt16)"
);
pub const ABI_abc4c22df1e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x25, 0x7a, 0xb1, 0xc2, 0xcb, 0x72, 0xd4, 0x7e, 0x79, 0x86, 0xeb, 0xe0, 0xce, 0x44, 0xdf, 0xac, 0x54, 0xc1,
  0xb0, 0x33, 0xb6, 0xe2, 0xf8, 0x16, 0xc3, 0xec, 0xd6, 0x77, 0x53, 0x6c, 0x5c
]);
pub const SPEC_abc4c22df1e7: BindingSpec = BindingSpec::new(
  ID_abc4c22df1e7,
  BindingKind::Direct,
  ABI_abc4c22df1e7,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_abc4c22df1e7 {
  const SPEC: BindingSpec = SPEC_abc4c22df1e7;
}

pub struct Binding_cfcc2148ed59;
pub const ID_cfcc2148ed59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetCameraPosition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetCameraPosition(FFXIVClientStructs.FFXIV.Common.Math.HalfVector4*,FFXIVClientStructs.FFXIV.Common.Math.HalfVector4*)"
);
pub const ABI_cfcc2148ed59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x43, 0x09, 0x36, 0x79, 0x51, 0xf0, 0xc6, 0xe2, 0x24, 0x4e, 0x7b, 0xa3, 0x86, 0x7c, 0xa6, 0x6f, 0x9d, 0xf6,
  0x37, 0xca, 0xe3, 0x7b, 0x4c, 0x35, 0x1b, 0x22, 0xf5, 0x21, 0x2e, 0xcb, 0x28
]);
pub const SPEC_cfcc2148ed59: BindingSpec = BindingSpec::new(
  ID_cfcc2148ed59,
  BindingKind::Direct,
  ABI_cfcc2148ed59,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_cfcc2148ed59 {
  const SPEC: BindingSpec = SPEC_cfcc2148ed59;
}

pub struct Binding_16d81d5c4e2c;
pub const ID_16d81d5c4e2c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetCameraZoom",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetCameraZoom(System.Byte)"
);
pub const ABI_16d81d5c4e2c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0xbd, 0x3e, 0x57, 0xa6, 0x88, 0xf2, 0x97, 0x1d, 0xe9, 0x2a, 0x83, 0x49, 0xf7, 0x1b, 0x5b, 0xa9, 0xb0, 0x26,
  0x3e, 0xfd, 0x07, 0xcb, 0x83, 0xba, 0x40, 0x07, 0xa1, 0x16, 0xf7, 0x26, 0x4e
]);
pub const SPEC_16d81d5c4e2c: BindingSpec = BindingSpec::new(
  ID_16d81d5c4e2c,
  BindingKind::Direct,
  ABI_16d81d5c4e2c,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_16d81d5c4e2c {
  const SPEC: BindingSpec = SPEC_16d81d5c4e2c;
}

pub struct Binding_2d152d2ff5bd;
pub const ID_2d152d2ff5bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetDirectionalLightingAngle",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetDirectionalLightingAngle(System.Int16,System.Int16)"
);
pub const ABI_2d152d2ff5bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0xd9, 0xfd, 0x1a, 0x6e, 0x2d, 0x01, 0x8d, 0x45, 0x36, 0x8b, 0x9e, 0x37, 0x9f, 0x3a, 0x03, 0x4d, 0xb4, 0x87,
  0xe5, 0xc0, 0x78, 0x31, 0x73, 0x30, 0xc8, 0x71, 0x46, 0x96, 0xc4, 0x3f, 0x51
]);
pub const SPEC_2d152d2ff5bd: BindingSpec = BindingSpec::new(
  ID_2d152d2ff5bd,
  BindingKind::Direct,
  ABI_2d152d2ff5bd,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_2d152d2ff5bd {
  const SPEC: BindingSpec = SPEC_2d152d2ff5bd;
}

pub struct Binding_dbbebbeb02ea;
pub const ID_dbbebbeb02ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetDirectionalLightingBrightness",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetDirectionalLightingBrightness(System.Byte)"
);
pub const ABI_dbbebbeb02ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x42, 0x57, 0xcd, 0x3a, 0x4c, 0xee, 0x5e, 0xef, 0x54, 0xbd, 0x68, 0x71, 0x86, 0x4b, 0x7b, 0xe7, 0x2a, 0x70,
  0xd3, 0xec, 0x93, 0x49, 0x6a, 0x6b, 0x72, 0x23, 0xed, 0x7f, 0x57, 0x0b, 0x0b
]);
pub const SPEC_dbbebbeb02ea: BindingSpec = BindingSpec::new(
  ID_dbbebbeb02ea,
  BindingKind::Direct,
  ABI_dbbebbeb02ea,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_dbbebbeb02ea {
  const SPEC: BindingSpec = SPEC_dbbebbeb02ea;
}

pub struct Binding_76fe1d2ecae2;
pub const ID_76fe1d2ecae2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetDirectionalLightingColor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetDirectionalLightingColor(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_76fe1d2ecae2: AbiContract = AbiContract::new(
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
  0x93, 0xc3, 0xa0, 0x0f, 0x74, 0x46, 0x64, 0xf7, 0x94, 0xc2, 0x8f, 0xa9, 0xec, 0x7a, 0x91, 0x7d, 0x93, 0x01, 0x90,
  0x30, 0x18, 0xac, 0x33, 0xec, 0x82, 0x39, 0xcb, 0xac, 0xb9, 0xa5, 0xb0, 0xf0
]);
pub const SPEC_76fe1d2ecae2: BindingSpec = BindingSpec::new(
  ID_76fe1d2ecae2,
  BindingKind::Direct,
  ABI_76fe1d2ecae2,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_76fe1d2ecae2 {
  const SPEC: BindingSpec = SPEC_76fe1d2ecae2;
}

pub struct Binding_78489ed2d5bf;
pub const ID_78489ed2d5bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetExpression",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetExpression(System.Byte)"
);
pub const ABI_78489ed2d5bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x8a, 0xd3, 0x38, 0xc7, 0x8f, 0x78, 0x0f, 0x3f, 0x16, 0x57, 0x10, 0x32, 0xe8, 0x49, 0x5c, 0x39, 0x16, 0xd7,
  0xdb, 0x3a, 0x40, 0x65, 0x7a, 0x3b, 0xf9, 0xbc, 0x73, 0x5f, 0x33, 0x88, 0xee
]);
pub const SPEC_78489ed2d5bf: BindingSpec = BindingSpec::new(
  ID_78489ed2d5bf,
  BindingKind::Direct,
  ABI_78489ed2d5bf,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_78489ed2d5bf {
  const SPEC: BindingSpec = SPEC_78489ed2d5bf;
}

pub struct Binding_06bb1051ceee;
pub const ID_06bb1051ceee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetEyeDirection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetEyeDirection(System.Single,System.Single)"
);
pub const ABI_06bb1051ceee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0xed, 0x92, 0xb0, 0x0c, 0xfc, 0x6e, 0x8a, 0xf2, 0xc7, 0x2e, 0xfc, 0x79, 0x09, 0xaf, 0x74, 0x96, 0x5d, 0x1c,
  0x95, 0xd9, 0x08, 0x3b, 0xe9, 0x04, 0x0a, 0x6e, 0xfb, 0x28, 0x3d, 0x1d, 0x8d
]);
pub const SPEC_06bb1051ceee: BindingSpec = BindingSpec::new(
  ID_06bb1051ceee,
  BindingKind::Direct,
  ABI_06bb1051ceee,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_06bb1051ceee {
  const SPEC: BindingSpec = SPEC_06bb1051ceee;
}

pub struct Binding_bdc20e7f11a0;
pub const ID_bdc20e7f11a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetHeadDirection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetHeadDirection(System.Single,System.Single)"
);
pub const ABI_bdc20e7f11a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x3e, 0x61, 0xa6, 0x2f, 0x1c, 0x8c, 0x54, 0xa0, 0x38, 0x8b, 0x20, 0x1b, 0xf3, 0x2c, 0xcf, 0xd5, 0x4b, 0x70,
  0x7e, 0x34, 0xe2, 0xfc, 0x56, 0x87, 0x15, 0x55, 0x58, 0x89, 0x84, 0x46, 0xba
]);
pub const SPEC_bdc20e7f11a0: BindingSpec = BindingSpec::new(
  ID_bdc20e7f11a0,
  BindingKind::Direct,
  ABI_bdc20e7f11a0,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_bdc20e7f11a0 {
  const SPEC: BindingSpec = SPEC_bdc20e7f11a0;
}

pub struct Binding_e3d1117d8aa3;
pub const ID_e3d1117d8aa3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetPose",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetPose(System.UInt16)"
);
pub const ABI_e3d1117d8aa3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x83, 0x8f, 0xea, 0xf7, 0xd4, 0x4d, 0xdf, 0x37, 0xd8, 0xf0, 0x50, 0x69, 0x1a, 0xb5, 0xc4, 0x64, 0x0c, 0x89,
  0x76, 0xf3, 0x97, 0x2e, 0xe2, 0xac, 0xa4, 0x4f, 0x72, 0x2b, 0xaf, 0x2e, 0x16
]);
pub const SPEC_e3d1117d8aa3: BindingSpec = BindingSpec::new(
  ID_e3d1117d8aa3,
  BindingKind::Direct,
  ABI_e3d1117d8aa3,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_e3d1117d8aa3 {
  const SPEC: BindingSpec = SPEC_e3d1117d8aa3;
}

pub struct Binding_56f27d7aad5f;
pub const ID_56f27d7aad5f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "SetPoseTimed",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.SetPoseTimed(System.UInt16,System.Single)"
);
pub const ABI_56f27d7aad5f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0xf5, 0x07, 0x5e, 0x42, 0x33, 0x85, 0x98, 0x21, 0xb7, 0xbf, 0x08, 0x89, 0xae, 0x6d, 0xae, 0x51, 0x44, 0x80,
  0xa5, 0x71, 0xd3, 0x90, 0x29, 0x0f, 0x68, 0x4d, 0x71, 0xa9, 0x14, 0x5e, 0x5e
]);
pub const SPEC_56f27d7aad5f: BindingSpec = BindingSpec::new(
  ID_56f27d7aad5f,
  BindingKind::Direct,
  ABI_56f27d7aad5f,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_56f27d7aad5f {
  const SPEC: BindingSpec = SPEC_56f27d7aad5f;
}

pub struct Binding_56309b4fc155;
pub const ID_56309b4fc155: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.Setup(System.UInt32,FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewCharacterData*,FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*,System.Int32,System.UInt64)"
);
pub const ABI_56309b4fc155: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x29, 0x6a, 0xbe, 0x53, 0x76, 0x70, 0xc3, 0x34, 0x1f, 0xbd, 0xd7, 0xa2, 0xff, 0xc1, 0xbe, 0x4a, 0xe5, 0x29,
  0x2f, 0xa5, 0x8a, 0x41, 0x03, 0xbf, 0x7d, 0xd9, 0xbf, 0x42, 0xd7, 0x49, 0xb4
]);
pub const SPEC_56309b4fc155: BindingSpec = BindingSpec::new(
  ID_56309b4fc155,
  BindingKind::Direct,
  ABI_56309b4fc155,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_56309b4fc155 {
  const SPEC: BindingSpec = SPEC_56309b4fc155;
}

pub struct Binding_7551e7fec75e;
pub const ID_7551e7fec75e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ToggleAnimationPlayback",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ToggleAnimationPlayback(System.Boolean)"
);
pub const ABI_7551e7fec75e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xf4, 0x73, 0x74, 0xe8, 0x9c, 0x11, 0xdf, 0xbc, 0x34, 0x66, 0x93, 0x49, 0xb2, 0x0f, 0x52, 0x43, 0x1b, 0x31,
  0xbb, 0x1b, 0x2a, 0x98, 0xac, 0x34, 0x17, 0x65, 0xca, 0x66, 0xef, 0xd1, 0x9f
]);
pub const SPEC_7551e7fec75e: BindingSpec = BindingSpec::new(
  ID_7551e7fec75e,
  BindingKind::Direct,
  ABI_7551e7fec75e,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_7551e7fec75e {
  const SPEC: BindingSpec = SPEC_7551e7fec75e;
}

pub struct Binding_ba484f49c845;
pub const ID_ba484f49c845: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ToggleCharacterVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ToggleCharacterVisibility(System.Boolean)"
);
pub const ABI_ba484f49c845: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xa4, 0xb3, 0xc3, 0x31, 0x3d, 0x0c, 0x09, 0x56, 0x53, 0xf6, 0x45, 0x7a, 0x5d, 0xb8, 0x2a, 0xde, 0x84, 0x69,
  0x2f, 0x0f, 0x09, 0x06, 0xd4, 0x5a, 0xeb, 0xe4, 0x0c, 0xcd, 0x4b, 0x52, 0x2c
]);
pub const SPEC_ba484f49c845: BindingSpec = BindingSpec::new(
  ID_ba484f49c845,
  BindingKind::Direct,
  ABI_ba484f49c845,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_ba484f49c845 {
  const SPEC: BindingSpec = SPEC_ba484f49c845;
}

pub struct Binding_b0d7a315341c;
pub const ID_b0d7a315341c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "CharaViewPortrait",
  "ToggleGearVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.CharaViewPortrait.ToggleGearVisibility(System.Boolean,System.Boolean,System.Boolean,System.Boolean)"
);
pub const ABI_b0d7a315341c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x4c, 0x09, 0xe2, 0x00, 0x0a, 0x6b, 0xbe, 0x36, 0x3f, 0x8f, 0x46, 0xfd, 0x57, 0x06, 0xfe, 0xee, 0xa9, 0x40,
  0xc8, 0x55, 0xe3, 0x6c, 0x57, 0x76, 0xb8, 0x30, 0xbd, 0x7c, 0x81, 0x8d, 0xdc
]);
pub const SPEC_b0d7a315341c: BindingSpec = BindingSpec::new(
  ID_b0d7a315341c,
  BindingKind::Direct,
  ABI_b0d7a315341c,
  super::layouts_018::Layout_285d79b55dbf
);
impl Binding for Binding_b0d7a315341c {
  const SPEC: BindingSpec = SPEC_b0d7a315341c;
}

pub struct Binding_b3d5112d06c7;
pub const ID_b3d5112d06c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigEventInterface",
  "OnConfigChange",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.ConfigEventInterface.OnConfigChange(System.Int32,System.Boolean)"
);
pub const ABI_b3d5112d06c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0x57, 0x57, 0xbf, 0x76, 0xc3, 0xc8, 0xdc, 0x6e, 0xee, 0x1e, 0x5d, 0x8a, 0x83, 0xbf, 0xe9, 0x6f, 0xd1, 0xd9,
  0x0f, 0x18, 0xc1, 0x3d, 0x0c, 0xad, 0x82, 0xab, 0x7f, 0xe5, 0xc7, 0x13, 0x11
]);
pub const SPEC_b3d5112d06c7: BindingSpec = BindingSpec::new(
  ID_b3d5112d06c7,
  BindingKind::Virtual,
  ABI_b3d5112d06c7,
  super::layouts_018::Layout_fc8b86e18514
);
impl Binding for Binding_b3d5112d06c7 {
  const SPEC: BindingSpec = SPEC_b3d5112d06c7;
}

pub struct Binding_0a1d2f5f7a91;
pub const ID_0a1d2f5f7a91: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "GetValueByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.GetValueByIndex(System.Int32,System.Int32)~System.Int32"
);
pub const ABI_0a1d2f5f7a91: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0xde, 0x0b, 0x70, 0x93, 0x54, 0xfd, 0xe3, 0x10, 0xe0, 0xd6, 0xc1, 0x1f, 0x38, 0x98, 0x2f, 0x6c, 0x49, 0x25,
  0xe0, 0x82, 0xe0, 0x7a, 0x82, 0xe7, 0x4f, 0x3e, 0x94, 0x34, 0xf1, 0x51, 0xde
]);
pub const SPEC_0a1d2f5f7a91: BindingSpec = BindingSpec::new(
  ID_0a1d2f5f7a91,
  BindingKind::Direct,
  ABI_0a1d2f5f7a91,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_0a1d2f5f7a91 {
  const SPEC: BindingSpec = SPEC_0a1d2f5f7a91;
}

pub struct Binding_c4aee7056c8a;
pub const ID_c4aee7056c8a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "IsValueChanged",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.IsValueChanged(System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_c4aee7056c8a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x3b, 0x86, 0x0a, 0xfc, 0x91, 0xf7, 0x06, 0xe8, 0x15, 0x3a, 0xff, 0xbb, 0xed, 0xcb, 0xc2, 0xe7, 0x77, 0xe6,
  0x4d, 0x1d, 0x8d, 0x55, 0x61, 0x84, 0xe6, 0x8e, 0x8c, 0x5b, 0x60, 0xca, 0xa9
]);
pub const SPEC_c4aee7056c8a: BindingSpec = BindingSpec::new(
  ID_c4aee7056c8a,
  BindingKind::Direct,
  ABI_c4aee7056c8a,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_c4aee7056c8a {
  const SPEC: BindingSpec = SPEC_c4aee7056c8a;
}

pub struct Binding_5cba4d1ab3f7;
pub const ID_5cba4d1ab3f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "RegisterConfigEvent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.RegisterConfigEvent(FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.ConfigEventInterface*)"
);
pub const ABI_5cba4d1ab3f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x3b, 0x5b, 0x30, 0xbe, 0xd5, 0x2b, 0x25, 0x4b, 0x39, 0xf3, 0xe4, 0xf9, 0xe0, 0x65, 0x69, 0x05, 0x76, 0xc8,
  0x8c, 0xf0, 0x7b, 0x9b, 0xa3, 0x1d, 0x99, 0xba, 0x19, 0xa6, 0x93, 0xe2, 0x7a
]);
pub const SPEC_5cba4d1ab3f7: BindingSpec = BindingSpec::new(
  ID_5cba4d1ab3f7,
  BindingKind::Direct,
  ABI_5cba4d1ab3f7,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_5cba4d1ab3f7 {
  const SPEC: BindingSpec = SPEC_5cba4d1ab3f7;
}

pub struct Binding_4aa904b16e28;
pub const ID_4aa904b16e28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "ResetOptionsByCategoryMask",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.ResetOptionsByCategoryMask(System.UInt32,System.Int32)"
);
pub const ABI_4aa904b16e28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0xb4, 0x0f, 0xce, 0x99, 0x0a, 0x48, 0xbb, 0xae, 0x87, 0xbb, 0xf6, 0x5c, 0xba, 0x4c, 0xa9, 0xde, 0x8e, 0x22,
  0xf7, 0x43, 0xa2, 0x8b, 0x6b, 0x97, 0x88, 0xcf, 0x1f, 0xac, 0x59, 0x19, 0xe7
]);
pub const SPEC_4aa904b16e28: BindingSpec = BindingSpec::new(
  ID_4aa904b16e28,
  BindingKind::Direct,
  ABI_4aa904b16e28,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_4aa904b16e28 {
  const SPEC: BindingSpec = SPEC_4aa904b16e28;
}

pub struct Binding_5259fb482f10;
pub const ID_5259fb482f10: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "SetValueByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.SetValueByIndex(System.Int32,System.Int32,System.Int32,System.Boolean,System.Boolean)~System.Boolean"
);
pub const ABI_5259fb482f10: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x9c, 0x8a, 0x74, 0x2d, 0x61, 0x88, 0x10, 0xf7, 0x03, 0x52, 0xd1, 0x0f, 0xe0, 0xb2, 0xb7, 0xe9, 0x27, 0x18,
  0x81, 0xd8, 0x1d, 0xdc, 0x10, 0x73, 0xb4, 0xc5, 0x86, 0x3c, 0xce, 0x4d, 0x49
]);
pub const SPEC_5259fb482f10: BindingSpec = BindingSpec::new(
  ID_5259fb482f10,
  BindingKind::Direct,
  ABI_5259fb482f10,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_5259fb482f10 {
  const SPEC: BindingSpec = SPEC_5259fb482f10;
}

pub struct Binding_e951820e054a;
pub const ID_e951820e054a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ConfigModule",
  "UnregisterConfigEvent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.UnregisterConfigEvent(FFXIVClientStructs.FFXIV.Client.UI.Misc.ConfigModule.ConfigEventInterface*)"
);
pub const ABI_e951820e054a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0xeb, 0x5a, 0xa1, 0x89, 0x46, 0xae, 0x9f, 0x16, 0x66, 0x45, 0x36, 0x63, 0x08, 0x5f, 0x89, 0x1d, 0x2c, 0x3d,
  0x27, 0x7c, 0xec, 0xcd, 0xc6, 0x84, 0x07, 0x2d, 0x7c, 0x6c, 0xd6, 0xcd, 0xa2
]);
pub const SPEC_e951820e054a: BindingSpec = BindingSpec::new(
  ID_e951820e054a,
  BindingKind::Direct,
  ABI_e951820e054a,
  super::layouts_018::Layout_1d6db4c903e6
);
impl Binding for Binding_e951820e054a {
  const SPEC: BindingSpec = SPEC_e951820e054a;
}

pub struct Binding_bdf021066c53;
pub const ID_bdf021066c53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "AddToFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.AddToFavorites(System.UInt16)~System.Boolean"
);
pub const ABI_bdf021066c53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0xf0, 0x1a, 0x69, 0xfa, 0x1f, 0x29, 0x64, 0x04, 0x8c, 0xb7, 0xab, 0x8d, 0xb7, 0x04, 0x49, 0xc2, 0x46, 0x13,
  0x20, 0x4f, 0xa0, 0x95, 0x0d, 0xaa, 0x2e, 0x5e, 0x72, 0x67, 0x50, 0x53, 0xda
]);
pub const SPEC_bdf021066c53: BindingSpec = BindingSpec::new(
  ID_bdf021066c53,
  BindingKind::Direct,
  ABI_bdf021066c53,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_bdf021066c53 {
  const SPEC: BindingSpec = SPEC_bdf021066c53;
}

pub struct Binding_2d18aba23f28;
pub const ID_2d18aba23f28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "AddToHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.AddToHistory(System.UInt16)~System.Boolean"
);
pub const ABI_2d18aba23f28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xe3, 0xcd, 0xa3, 0xff, 0x16, 0x11, 0xd1, 0x0c, 0x54, 0xb2, 0x0b, 0x48, 0xac, 0x39, 0x5a, 0x4d, 0xce, 0x2a,
  0x27, 0xe2, 0x61, 0x41, 0x3a, 0xe5, 0x59, 0x14, 0x24, 0x40, 0x2b, 0xe0, 0xec
]);
pub const SPEC_2d18aba23f28: BindingSpec = BindingSpec::new(
  ID_2d18aba23f28,
  BindingKind::Direct,
  ABI_2d18aba23f28,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_2d18aba23f28 {
  const SPEC: BindingSpec = SPEC_2d18aba23f28;
}

pub struct Binding_79215854f13b;
pub const ID_79215854f13b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "IsUnseen",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.IsUnseen(System.UInt16)~System.Boolean"
);
pub const ABI_79215854f13b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x41, 0x71, 0xa9, 0xff, 0x9c, 0x4f, 0xb2, 0xcd, 0xe3, 0x9d, 0x70, 0xe0, 0xe9, 0xb9, 0x64, 0xfd, 0x88, 0xcc, 0x32,
  0x25, 0xd4, 0x95, 0x12, 0x8a, 0xd0, 0x2f, 0x86, 0x49, 0x5f, 0x02, 0x46, 0xf9
]);
pub const SPEC_79215854f13b: BindingSpec = BindingSpec::new(
  ID_79215854f13b,
  BindingKind::Direct,
  ABI_79215854f13b,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_79215854f13b {
  const SPEC: BindingSpec = SPEC_79215854f13b;
}

pub struct Binding_bcbc03ea2df8;
pub const ID_bcbc03ea2df8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "RemoveFromHistory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.RemoveFromHistory(System.UInt16)~System.Boolean"
);
pub const ABI_bcbc03ea2df8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xf1, 0x6c, 0x97, 0xa6, 0xbc, 0xda, 0x06, 0x59, 0xee, 0x1d, 0xd7, 0x64, 0x71, 0x54, 0x05, 0x06, 0x29, 0x87,
  0x0a, 0x00, 0xaf, 0x91, 0x05, 0x54, 0x98, 0x33, 0x6d, 0xd3, 0x8b, 0x5f, 0x13
]);
pub const SPEC_bcbc03ea2df8: BindingSpec = BindingSpec::new(
  ID_bcbc03ea2df8,
  BindingKind::Direct,
  ABI_bcbc03ea2df8,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_bcbc03ea2df8 {
  const SPEC: BindingSpec = SPEC_bcbc03ea2df8;
}

pub struct Binding_d16012d92e20;
pub const ID_d16012d92e20: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "SetFavorite",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.SetFavorite(System.Int32,System.UInt16)~System.Boolean"
);
pub const ABI_d16012d92e20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0xda, 0xe4, 0xae, 0x44, 0xd6, 0x63, 0x2d, 0xfd, 0xfd, 0x2d, 0xb5, 0x6b, 0xbb, 0x35, 0xa2, 0xa9, 0x5e, 0x3f,
  0xa7, 0xb3, 0x3b, 0xb8, 0x7e, 0x5c, 0x6e, 0xa2, 0x15, 0x9b, 0x5a, 0xce, 0x87
]);
pub const SPEC_d16012d92e20: BindingSpec = BindingSpec::new(
  ID_d16012d92e20,
  BindingKind::Direct,
  ABI_d16012d92e20,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_d16012d92e20 {
  const SPEC: BindingSpec = SPEC_d16012d92e20;
}

pub struct Binding_6f56870077ce;
pub const ID_6f56870077ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "SetSeen",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.SetSeen(System.UInt16)"
);
pub const ABI_6f56870077ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0xf7, 0xaa, 0x2e, 0x5f, 0x83, 0xc1, 0xbb, 0x16, 0x4b, 0x47, 0xe7, 0x2a, 0xfc, 0xe7, 0xa1, 0x2b, 0x70, 0x53,
  0xd9, 0x2a, 0x5e, 0x70, 0x89, 0x30, 0x26, 0x32, 0x3c, 0x29, 0xa3, 0xe4, 0x3f
]);
pub const SPEC_6f56870077ce: BindingSpec = BindingSpec::new(
  ID_6f56870077ce,
  BindingKind::Direct,
  ABI_6f56870077ce,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_6f56870077ce {
  const SPEC: BindingSpec = SPEC_6f56870077ce;
}

pub struct Binding_20b78a31babb;
pub const ID_20b78a31babb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "EmoteHistoryModule",
  "SwapFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.EmoteHistoryModule.SwapFavorites(System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_20b78a31babb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x89, 0xe1, 0xb0, 0x7b, 0x0d, 0x30, 0x40, 0x75, 0xbf, 0xf9, 0x31, 0x32, 0x19, 0x84, 0xbe, 0xb4, 0x83, 0x91,
  0x2b, 0x50, 0x0a, 0xc3, 0xbf, 0xc7, 0x4c, 0x5b, 0xfe, 0x5a, 0x53, 0x47, 0x67
]);
pub const SPEC_20b78a31babb: BindingSpec = BindingSpec::new(
  ID_20b78a31babb,
  BindingKind::Direct,
  ABI_20b78a31babb,
  super::layouts_018::Layout_96b7d4f4fb62
);
impl Binding for Binding_20b78a31babb {
  const SPEC: BindingSpec = SPEC_20b78a31babb;
}

pub struct Binding_04a1e50aa270;
pub const ID_04a1e50aa270: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ExtraCommandHelper",
  "CanExecuteExtraCommand",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ExtraCommandHelper.CanExecuteExtraCommand(System.Int32)~System.Boolean"
);
pub const ABI_04a1e50aa270: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x15, 0x7d, 0x27, 0x89, 0x2c, 0x17, 0x5e, 0xc1, 0xa4, 0x65, 0xb3, 0xb2, 0x35, 0x87, 0x1e, 0xcc, 0x7c, 0xb2,
  0x92, 0x97, 0x0c, 0xf1, 0x8d, 0xbc, 0x75, 0x23, 0x86, 0x23, 0x75, 0xb1, 0x92
]);
pub const SPEC_04a1e50aa270: BindingSpec = BindingSpec::new(
  ID_04a1e50aa270,
  BindingKind::Direct,
  ABI_04a1e50aa270,
  super::layouts_018::Layout_a71b88495aeb
);
impl Binding for Binding_04a1e50aa270 {
  const SPEC: BindingSpec = SPEC_04a1e50aa270;
}

pub struct Binding_0898ca7c1ce9;
pub const ID_0898ca7c1ce9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ExtraCommandHelper",
  "ExecuteExtraCommand",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ExtraCommandHelper.ExecuteExtraCommand(System.Int32)"
);
pub const ABI_0898ca7c1ce9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x02, 0x3b, 0x03, 0xee, 0x64, 0x38, 0xaa, 0x25, 0xfe, 0x00, 0x94, 0x6e, 0xf1, 0xfb, 0x48, 0x20, 0xa3, 0xa8,
  0x95, 0xff, 0x40, 0xb2, 0xa2, 0xe0, 0xe6, 0xbf, 0x63, 0xea, 0xfc, 0x13, 0x6e
]);
pub const SPEC_0898ca7c1ce9: BindingSpec = BindingSpec::new(
  ID_0898ca7c1ce9,
  BindingKind::Direct,
  ABI_0898ca7c1ce9,
  super::layouts_018::Layout_a71b88495aeb
);
impl Binding for Binding_0898ca7c1ce9 {
  const SPEC: BindingSpec = SPEC_0898ca7c1ce9;
}

pub struct Binding_f79399d91c04;
pub const ID_f79399d91c04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "AddUnseenCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.AddUnseenCard(System.UInt16)~System.Int32"
);
pub const ABI_f79399d91c04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0x27, 0xaa, 0x00, 0x80, 0x53, 0x2c, 0xec, 0xb7, 0x48, 0x38, 0x99, 0x4e, 0x3e, 0x17, 0x0b, 0x05, 0x0e, 0x1c,
  0x35, 0x8a, 0xa1, 0x13, 0x57, 0x6c, 0xc6, 0xe5, 0x69, 0x22, 0x41, 0x27, 0x90
]);
pub const SPEC_f79399d91c04: BindingSpec = BindingSpec::new(
  ID_f79399d91c04,
  BindingKind::Direct,
  ABI_f79399d91c04,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_f79399d91c04 {
  const SPEC: BindingSpec = SPEC_f79399d91c04;
}

pub struct Binding_db17a9c415a9;
pub const ID_db17a9c415a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "GetDeck",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.GetDeck(System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.TripleTriadDeck*"
);
pub const ABI_db17a9c415a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x7f, 0x78, 0xb7, 0xe2, 0x2c, 0xd1, 0x6e, 0x78, 0x2f, 0xa9, 0xd5, 0xd6, 0x08, 0xbd, 0x9d, 0x69, 0x57, 0xfa,
  0x04, 0x17, 0x4f, 0x48, 0xb3, 0xe6, 0xaa, 0xf4, 0x0f, 0x0c, 0x7b, 0xa4, 0x29
]);
pub const SPEC_db17a9c415a9: BindingSpec = BindingSpec::new(
  ID_db17a9c415a9,
  BindingKind::Direct,
  ABI_db17a9c415a9,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_db17a9c415a9 {
  const SPEC: BindingSpec = SPEC_db17a9c415a9;
}

pub struct Binding_2649fa754f9d;
pub const ID_2649fa754f9d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "GetHotbarMinion",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.GetHotbarMinion(System.Int32)~System.UInt16"
);
pub const ABI_2649fa754f9d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x63, 0xfb, 0xee, 0xa6, 0x3a, 0x2a, 0xdc, 0x71, 0x83, 0xc0, 0xee, 0x5c, 0x5b, 0x48, 0x51, 0xa3, 0x0f, 0x25,
  0x23, 0x24, 0xb3, 0xc2, 0x34, 0xbe, 0xba, 0x19, 0xcd, 0xe2, 0x08, 0x09, 0x19
]);
pub const SPEC_2649fa754f9d: BindingSpec = BindingSpec::new(
  ID_2649fa754f9d,
  BindingKind::Direct,
  ABI_2649fa754f9d,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_2649fa754f9d {
  const SPEC: BindingSpec = SPEC_2649fa754f9d;
}

pub struct Binding_ba7bdbd7e953;
pub const ID_ba7bdbd7e953: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "IsUnseenCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.IsUnseenCard(System.UInt16)~System.Boolean"
);
pub const ABI_ba7bdbd7e953: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x4a, 0xc1, 0x59, 0x0f, 0xd7, 0xc2, 0xde, 0x61, 0x51, 0x13, 0xc6, 0x68, 0xf3, 0xb6, 0xe8, 0xd5, 0xa7, 0xdf,
  0xab, 0xf6, 0xb7, 0x80, 0x86, 0xbb, 0x26, 0xeb, 0xba, 0x77, 0x86, 0xdc, 0x2c
]);
pub const SPEC_ba7bdbd7e953: BindingSpec = BindingSpec::new(
  ID_ba7bdbd7e953,
  BindingKind::Direct,
  ABI_ba7bdbd7e953,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_ba7bdbd7e953 {
  const SPEC: BindingSpec = SPEC_ba7bdbd7e953;
}

pub struct Binding_40ae59fb2ba9;
pub const ID_40ae59fb2ba9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "RemoveUnseenCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.RemoveUnseenCard(System.UInt16)~System.Int32"
);
pub const ABI_40ae59fb2ba9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0xd6, 0x36, 0xae, 0x88, 0x2e, 0x31, 0x18, 0x16, 0x89, 0xa8, 0xc4, 0x4c, 0xeb, 0xca, 0x03, 0x35, 0xe3, 0x85,
  0x9b, 0xd2, 0xc2, 0x9c, 0x42, 0xee, 0xcf, 0xdf, 0x21, 0xd8, 0x3a, 0x96, 0xf8
]);
pub const SPEC_40ae59fb2ba9: BindingSpec = BindingSpec::new(
  ID_40ae59fb2ba9,
  BindingKind::Direct,
  ABI_40ae59fb2ba9,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_40ae59fb2ba9 {
  const SPEC: BindingSpec = SPEC_40ae59fb2ba9;
}

pub struct Binding_3beed56baabe;
pub const ID_3beed56baabe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "SetDeckCard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.SetDeckCard(System.Int32,System.Int32,System.UInt16)"
);
pub const ABI_3beed56baabe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x5f, 0x1b, 0x2b, 0xe9, 0x63, 0x17, 0xee, 0x64, 0x24, 0x79, 0x70, 0xfb, 0xd3, 0xe0, 0xdd, 0xd7, 0xaa, 0x2e,
  0x0d, 0xf2, 0xbd, 0x6b, 0x0c, 0xb3, 0x45, 0x4d, 0x1d, 0xc7, 0x67, 0x06, 0x1e
]);
pub const SPEC_3beed56baabe: BindingSpec = BindingSpec::new(
  ID_3beed56baabe,
  BindingKind::Direct,
  ABI_3beed56baabe,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_3beed56baabe {
  const SPEC: BindingSpec = SPEC_3beed56baabe;
}

pub struct Binding_b080e3e0b286;
pub const ID_b080e3e0b286: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "GoldSaucerModule",
  "SetHotbarMinion",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.GoldSaucerModule.SetHotbarMinion(System.Int32,System.UInt16)"
);
pub const ABI_b080e3e0b286: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x60, 0xed, 0x01, 0x65, 0x5c, 0xe1, 0xfa, 0x45, 0xc4, 0xb3, 0xf7, 0x14, 0x8f, 0x01, 0x28, 0x53, 0xc2, 0xb0,
  0x01, 0xcb, 0x12, 0x21, 0x51, 0xc9, 0xea, 0x7f, 0x66, 0x3d, 0xa2, 0x0f, 0xb1
]);
pub const SPEC_b080e3e0b286: BindingSpec = BindingSpec::new(
  ID_b080e3e0b286,
  BindingKind::Direct,
  ABI_b080e3e0b286,
  super::layouts_018::Layout_cc5c87fee1be
);
impl Binding for Binding_b080e3e0b286 {
  const SPEC: BindingSpec = SPEC_b080e3e0b286;
}

pub struct Binding_b9544e60c1cb;
pub const ID_b9544e60c1cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HelperInterface",
  "OnLogin",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.HelperInterface.OnLogin"
);
pub const ABI_b9544e60c1cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x7a, 0xf7, 0x74, 0x52, 0x19, 0x6c, 0xff, 0x51, 0xa3, 0xf7, 0xd8, 0x4f, 0x6d, 0xd2, 0x6b, 0x4c, 0x10, 0xfb,
  0x43, 0xea, 0x9f, 0x71, 0x85, 0x93, 0x65, 0xb3, 0xd4, 0x2b, 0xac, 0x4e, 0x84
]);
pub const SPEC_b9544e60c1cb: BindingSpec = BindingSpec::new(
  ID_b9544e60c1cb,
  BindingKind::Virtual,
  ABI_b9544e60c1cb,
  super::layouts_018::Layout_05b17d19d9f0
);
impl Binding for Binding_b9544e60c1cb {
  const SPEC: BindingSpec = SPEC_b9544e60c1cb;
}

pub struct Binding_942767fcd690;
pub const ID_942767fcd690: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HelperInterface",
  "OnLogout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.HelperInterface.OnLogout"
);
pub const ABI_942767fcd690: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x20, 0x9d, 0x52, 0xeb, 0xc6, 0x4f, 0x86, 0x52, 0xaa, 0xc7, 0x82, 0x4a, 0x18, 0x40, 0x4f, 0x5f, 0x08, 0x46,
  0x64, 0xb7, 0x85, 0x3c, 0x34, 0x1f, 0x90, 0x10, 0x72, 0x18, 0xe4, 0xf3, 0x02
]);
pub const SPEC_942767fcd690: BindingSpec = BindingSpec::new(
  ID_942767fcd690,
  BindingKind::Virtual,
  ABI_942767fcd690,
  super::layouts_018::Layout_05b17d19d9f0
);
impl Binding for Binding_942767fcd690 {
  const SPEC: BindingSpec = SPEC_942767fcd690;
}

pub struct Binding_00fb7f9d1b4e;
pub const ID_00fb7f9d1b4e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HelperInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.HelperInterface.Update"
);
pub const ABI_00fb7f9d1b4e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x40, 0x09, 0xc2, 0xb4, 0x8b, 0x5a, 0x67, 0x5d, 0xf5, 0xa6, 0x88, 0x1c, 0xc9, 0xc0, 0x7e, 0xf1, 0xcd, 0x10,
  0x95, 0xf9, 0xca, 0x4e, 0xf4, 0xd3, 0xc4, 0x2f, 0x73, 0xa0, 0x3e, 0x6f, 0x0a
]);
pub const SPEC_00fb7f9d1b4e: BindingSpec = BindingSpec::new(
  ID_00fb7f9d1b4e,
  BindingKind::Virtual,
  ABI_00fb7f9d1b4e,
  super::layouts_018::Layout_05b17d19d9f0
);
impl Binding for Binding_00fb7f9d1b4e {
  const SPEC: BindingSpec = SPEC_00fb7f9d1b4e;
}

pub struct Binding_46ca719cd905;
pub const ID_46ca719cd905: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HudLayoutAddon",
  "GetArrayPointer",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.HudLayoutAddon.GetArrayPointer~FFXIVClientStructs.FFXIV.Client.UI.Misc.HudLayoutAddon*"
);
pub const ABI_46ca719cd905: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x8a, 0xd9, 0xf5, 0x60, 0xdc, 0xf2, 0xda, 0x3c, 0x88, 0xf9, 0xdd, 0x35, 0x88, 0x19, 0xcf, 0x2b, 0xff, 0x32,
  0x3b, 0x5d, 0x3d, 0x33, 0x2d, 0x53, 0x3e, 0x42, 0x02, 0x90, 0x42, 0xac, 0x3a
]);
pub const SPEC_46ca719cd905: BindingSpec = BindingSpec::new(
  ID_46ca719cd905,
  BindingKind::Static,
  ABI_46ca719cd905,
  super::layouts_018::Layout_1e76ea4407a9
);
impl Binding for Binding_46ca719cd905 {
  const SPEC: BindingSpec = SPEC_46ca719cd905;
}

pub struct Binding_e1e5105828a0;
pub const ID_e1e5105828a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HudLayoutAddon",
  "GetLength",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.HudLayoutAddon.GetLength~System.Int32"
);
pub const ABI_e1e5105828a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x97, 0xac, 0xe2, 0x7c, 0x3e, 0x60, 0x11, 0xc5, 0x2d, 0x6f, 0xc4, 0xb5, 0xeb, 0x80, 0x52, 0xa7, 0xf4, 0x3c,
  0xce, 0xb3, 0x31, 0xac, 0x86, 0xc0, 0x7f, 0xbe, 0xa4, 0x52, 0x68, 0x48, 0xa6
]);
pub const SPEC_e1e5105828a0: BindingSpec = BindingSpec::new(
  ID_e1e5105828a0,
  BindingKind::Direct,
  ABI_e1e5105828a0,
  super::layouts_018::Layout_1e76ea4407a9
);
impl Binding for Binding_e1e5105828a0 {
  const SPEC: BindingSpec = SPEC_e1e5105828a0;
}

pub struct Binding_26cba908bb13;
pub const ID_26cba908bb13: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ItemContextCustomizeModule",
  "ResetAll",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemContextCustomizeModule.ResetAll"
);
pub const ABI_26cba908bb13: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xf2, 0x1e, 0xec, 0xda, 0x76, 0xc3, 0x82, 0x90, 0x76, 0x98, 0x79, 0xba, 0x3d, 0x7d, 0x03, 0x45, 0xe8, 0xd9,
  0x5c, 0x22, 0x45, 0x4f, 0x41, 0xf8, 0x64, 0x91, 0xb1, 0x6c, 0x70, 0x92, 0x3d
]);
pub const SPEC_26cba908bb13: BindingSpec = BindingSpec::new(
  ID_26cba908bb13,
  BindingKind::Direct,
  ABI_26cba908bb13,
  super::layouts_018::Layout_95a53e4561d8
);
impl Binding for Binding_26cba908bb13 {
  const SPEC: BindingSpec = SPEC_26cba908bb13;
}

pub struct Binding_fc1acb3b8f9d;
pub const ID_fc1acb3b8f9d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ItemFinderModule",
  "IsRetainerCurrent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemFinderModule.IsRetainerCurrent(System.UInt64)~System.Boolean"
);
pub const ABI_fc1acb3b8f9d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x56, 0xcb, 0x46, 0x6d, 0xbc, 0xd3, 0x88, 0x6c, 0xd2, 0xc8, 0x9c, 0x72, 0xaa, 0xf7, 0x22, 0x6e, 0xc7, 0x68,
  0xb3, 0x46, 0x93, 0x25, 0x2d, 0xa6, 0x4d, 0xb3, 0x63, 0x31, 0xd7, 0xaf, 0xa9
]);
pub const SPEC_fc1acb3b8f9d: BindingSpec = BindingSpec::new(
  ID_fc1acb3b8f9d,
  BindingKind::Direct,
  ABI_fc1acb3b8f9d,
  super::layouts_018::Layout_6e1cbbc39830
);
impl Binding for Binding_fc1acb3b8f9d {
  const SPEC: BindingSpec = SPEC_fc1acb3b8f9d;
}

pub struct Binding_2c529cdf9b73;
pub const ID_2c529cdf9b73: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ItemFinderModule",
  "SearchForItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemFinderModule.SearchForItem(System.UInt32,System.Boolean)"
);
pub const ABI_2c529cdf9b73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0xbc, 0x63, 0x8c, 0xfc, 0x20, 0x6e, 0xd9, 0x7e, 0x19, 0xbf, 0x2c, 0xcc, 0x8c, 0x08, 0xa5, 0x90, 0xfb, 0x3a,
  0xb6, 0x05, 0xe2, 0x6f, 0x3b, 0x82, 0x51, 0xa8, 0x10, 0xa3, 0xcc, 0xf8, 0x45
]);
pub const SPEC_2c529cdf9b73: BindingSpec = BindingSpec::new(
  ID_2c529cdf9b73,
  BindingKind::Direct,
  ABI_2c529cdf9b73,
  super::layouts_018::Layout_6e1cbbc39830
);
impl Binding for Binding_2c529cdf9b73 {
  const SPEC: BindingSpec = SPEC_2c529cdf9b73;
}

pub struct Binding_6ce179af789f;
pub const ID_6ce179af789f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ItemOrderModule",
  "GetActiveRetainerSorter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemOrderModule.GetActiveRetainerSorter~FFXIVClientStructs.FFXIV.Client.UI.Misc.ItemOrderModuleSorter*"
);
pub const ABI_6ce179af789f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x12, 0x41, 0x5f, 0x3d, 0xf2, 0xfc, 0xca, 0xe3, 0x52, 0x86, 0x16, 0xfd, 0xe7, 0xbc, 0x29, 0x06, 0xe9, 0x98,
  0xb0, 0x14, 0x91, 0x71, 0xaa, 0x27, 0x3a, 0xe1, 0xf4, 0xaf, 0x02, 0xfd, 0xa3
]);
pub const SPEC_6ce179af789f: BindingSpec = BindingSpec::new(
  ID_6ce179af789f,
  BindingKind::Direct,
  ABI_6ce179af789f,
  super::layouts_018::Layout_774aa7453301
);
impl Binding for Binding_6ce179af789f {
  const SPEC: BindingSpec = SPEC_6ce179af789f;
}

pub struct Binding_b4f4348af795;
pub const ID_b4f4348af795: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "AddToFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.AddToFavorites(System.UInt16)~System.Boolean"
);
pub const ABI_b4f4348af795: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xc1, 0x2f, 0x53, 0xa9, 0xbe, 0x87, 0x62, 0x58, 0x64, 0xf3, 0x18, 0x8c, 0x0d, 0xef, 0x7f, 0xc4, 0x09, 0x56,
  0xa6, 0x20, 0xd2, 0x6d, 0xcd, 0x6b, 0x28, 0xa7, 0x94, 0x8e, 0x59, 0x2d, 0x5a
]);
pub const SPEC_b4f4348af795: BindingSpec = BindingSpec::new(
  ID_b4f4348af795,
  BindingKind::Direct,
  ABI_b4f4348af795,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_b4f4348af795 {
  const SPEC: BindingSpec = SPEC_b4f4348af795;
}

pub struct Binding_73c43dec5472;
pub const ID_73c43dec5472: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "AddToUnseenCompanions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.AddToUnseenCompanions(System.UInt16)~System.Boolean"
);
pub const ABI_73c43dec5472: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x6f, 0x56, 0xf2, 0x9a, 0x7f, 0x77, 0x5f, 0x15, 0x99, 0x18, 0x74, 0xa9, 0xe9, 0xe5, 0xc0, 0xfa, 0xfb, 0xc0,
  0x9f, 0x5b, 0xc7, 0x3c, 0x47, 0x80, 0xb9, 0xcc, 0x79, 0x84, 0xb9, 0x2e, 0x17
]);
pub const SPEC_73c43dec5472: BindingSpec = BindingSpec::new(
  ID_73c43dec5472,
  BindingKind::Direct,
  ABI_73c43dec5472,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_73c43dec5472 {
  const SPEC: BindingSpec = SPEC_73c43dec5472;
}

pub struct Binding_e42233a3f19a;
pub const ID_e42233a3f19a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "HasAnyFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.HasAnyFavorites~System.Boolean"
);
pub const ABI_e42233a3f19a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x68, 0x09, 0x02, 0xeb, 0xd4, 0x9e, 0x8e, 0x46, 0x0b, 0x70, 0xe5, 0x5f, 0x06, 0x4f, 0x12, 0x07, 0x8b, 0x7a,
  0xd3, 0x3a, 0xbd, 0xc9, 0x4b, 0x48, 0x16, 0xca, 0x83, 0x78, 0x93, 0x3a, 0x7c
]);
pub const SPEC_e42233a3f19a: BindingSpec = BindingSpec::new(
  ID_e42233a3f19a,
  BindingKind::Direct,
  ABI_e42233a3f19a,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_e42233a3f19a {
  const SPEC: BindingSpec = SPEC_e42233a3f19a;
}
