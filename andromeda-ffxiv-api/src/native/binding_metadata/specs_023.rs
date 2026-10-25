#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_801d46803009;
pub const ID_801d46803009: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetIsFadingOut",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetIsFadingOut~System.Boolean"
);
pub const ABI_801d46803009: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x99, 0x7e, 0x4f, 0x58, 0xaf, 0xac, 0x20, 0x82, 0xe3, 0xad, 0x08, 0x14, 0x0d, 0x9d, 0x96, 0xe6, 0x01, 0x10,
  0x51, 0xd0, 0xc1, 0xda, 0x63, 0x78, 0x28, 0x7b, 0x21, 0x9e, 0x64, 0xf1, 0xb1
]);
pub const SPEC_801d46803009: BindingSpec = BindingSpec::new(
  ID_801d46803009,
  BindingKind::Virtual,
  ABI_801d46803009,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_801d46803009 {
  const SPEC: BindingSpec = SPEC_801d46803009;
}

pub struct Binding_3f03c4e299aa;
pub const ID_3f03c4e299aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetIsLoadingSoundResource",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetIsLoadingSoundResource~System.Boolean"
);
pub const ABI_3f03c4e299aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x0c, 0x14, 0xe2, 0xdb, 0x1f, 0xf5, 0x3c, 0xd9, 0xfa, 0x13, 0x05, 0xd4, 0x77, 0x92, 0xc3, 0x82, 0x09, 0x88,
  0x74, 0x77, 0x7e, 0xc9, 0x9f, 0x76, 0xba, 0x09, 0x44, 0x23, 0xc7, 0x05, 0x98
]);
pub const SPEC_3f03c4e299aa: BindingSpec = BindingSpec::new(
  ID_3f03c4e299aa,
  BindingKind::Virtual,
  ABI_3f03c4e299aa,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_3f03c4e299aa {
  const SPEC: BindingSpec = SPEC_3f03c4e299aa;
}

pub struct Binding_475a3409d7a3;
pub const ID_475a3409d7a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetIsPositional",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetIsPositional~System.Boolean"
);
pub const ABI_475a3409d7a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x87, 0x8a, 0x1d, 0xc4, 0x68, 0xf9, 0x5d, 0xe9, 0x3e, 0x63, 0x9c, 0xc6, 0x3e, 0x66, 0x4c, 0xeb, 0xc3, 0x1d,
  0xe6, 0x9d, 0x7e, 0xd3, 0xfb, 0xa4, 0x1a, 0x59, 0x54, 0x1c, 0x63, 0x73, 0x93
]);
pub const SPEC_475a3409d7a3: BindingSpec = BindingSpec::new(
  ID_475a3409d7a3,
  BindingKind::Virtual,
  ABI_475a3409d7a3,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_475a3409d7a3 {
  const SPEC: BindingSpec = SPEC_475a3409d7a3;
}

pub struct Binding_369ed3ad4af0;
pub const ID_369ed3ad4af0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetMidiNote",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetMidiNote~System.Int32"
);
pub const ABI_369ed3ad4af0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x2c, 0x18, 0x1c, 0x77, 0xcb, 0x75, 0x9b, 0xdd, 0xab, 0x5e, 0x97, 0x3e, 0x9d, 0x15, 0x6d, 0x53, 0x70, 0xca,
  0x30, 0x61, 0xe0, 0xf3, 0x89, 0x20, 0xcb, 0x10, 0x57, 0xdf, 0x7d, 0xc7, 0x99
]);
pub const SPEC_369ed3ad4af0: BindingSpec = BindingSpec::new(
  ID_369ed3ad4af0,
  BindingKind::Virtual,
  ABI_369ed3ad4af0,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_369ed3ad4af0 {
  const SPEC: BindingSpec = SPEC_369ed3ad4af0;
}

pub struct Binding_1d9d7848e144;
pub const ID_1d9d7848e144: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetPositionX",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetPositionX~System.Single"
);
pub const ABI_1d9d7848e144: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x30, 0xf2, 0x3f, 0xc1, 0xdb, 0xb6, 0x46, 0xa1, 0x6b, 0x2b, 0x29, 0x7d, 0x29, 0xa2, 0x5a, 0x8a, 0x7d, 0xda,
  0x5d, 0x71, 0xf1, 0x49, 0xb0, 0x2d, 0x5c, 0x27, 0x6e, 0x3f, 0x76, 0x4e, 0x58
]);
pub const SPEC_1d9d7848e144: BindingSpec = BindingSpec::new(
  ID_1d9d7848e144,
  BindingKind::Virtual,
  ABI_1d9d7848e144,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_1d9d7848e144 {
  const SPEC: BindingSpec = SPEC_1d9d7848e144;
}

pub struct Binding_4d0a2b10d961;
pub const ID_4d0a2b10d961: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetPositionY",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetPositionY~System.Single"
);
pub const ABI_4d0a2b10d961: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0x58, 0x0c, 0x0b, 0x6a, 0xcd, 0xc4, 0x56, 0x19, 0xbe, 0xcb, 0xd4, 0x38, 0x9d, 0x3d, 0x73, 0xfe, 0xea, 0xc5,
  0x59, 0x46, 0x82, 0x0d, 0xe7, 0x33, 0x65, 0xe0, 0xb5, 0x2e, 0x55, 0xdd, 0xb7
]);
pub const SPEC_4d0a2b10d961: BindingSpec = BindingSpec::new(
  ID_4d0a2b10d961,
  BindingKind::Virtual,
  ABI_4d0a2b10d961,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_4d0a2b10d961 {
  const SPEC: BindingSpec = SPEC_4d0a2b10d961;
}

pub struct Binding_6f2f4e2a374e;
pub const ID_6f2f4e2a374e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetPositionZ",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetPositionZ~System.Single"
);
pub const ABI_6f2f4e2a374e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x7d, 0x1a, 0xae, 0xa9, 0x80, 0xca, 0xd4, 0xd3, 0x37, 0x45, 0x30, 0xcd, 0x9a, 0xeb, 0xb7, 0xcd, 0x07, 0xa0,
  0xe3, 0xa0, 0x09, 0xf0, 0x46, 0xe8, 0x6d, 0x09, 0xe3, 0x80, 0x1e, 0xdb, 0xe4
]);
pub const SPEC_6f2f4e2a374e: BindingSpec = BindingSpec::new(
  ID_6f2f4e2a374e,
  BindingKind::Virtual,
  ABI_6f2f4e2a374e,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_6f2f4e2a374e {
  const SPEC: BindingSpec = SPEC_6f2f4e2a374e;
}

pub struct Binding_b384b33fbd20;
pub const ID_b384b33fbd20: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetSoundController",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetSoundController~FFXIVClientStructs.FFXIV.Client.Sound.SoundDataSoundController*"
);
pub const ABI_b384b33fbd20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xf0, 0x0d, 0xfe, 0x7f, 0xf3, 0x1c, 0x57, 0x72, 0x30, 0x50, 0x8b, 0xab, 0xe1, 0xa0, 0x39, 0x1c, 0x95, 0xa0,
  0xb9, 0xf7, 0xb7, 0x62, 0x33, 0x04, 0xaf, 0xd0, 0xf0, 0xfb, 0x0f, 0xa3, 0x41
]);
pub const SPEC_b384b33fbd20: BindingSpec = BindingSpec::new(
  ID_b384b33fbd20,
  BindingKind::Virtual,
  ABI_b384b33fbd20,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_b384b33fbd20 {
  const SPEC: BindingSpec = SPEC_b384b33fbd20;
}

pub struct Binding_6daf876999da;
pub const ID_6daf876999da: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetSoundNumber",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetSoundNumber~System.UInt32"
);
pub const ABI_6daf876999da: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x0f, 0x95, 0x7c, 0x9f, 0x11, 0x70, 0x0b, 0xf4, 0xc3, 0xf3, 0x8f, 0x6c, 0xe1, 0xdd, 0x9e, 0xc0, 0x02, 0x26,
  0xd9, 0x98, 0x3e, 0x64, 0x35, 0xf2, 0xf4, 0xee, 0xa8, 0x00, 0xa1, 0x12, 0x9f
]);
pub const SPEC_6daf876999da: BindingSpec = BindingSpec::new(
  ID_6daf876999da,
  BindingKind::Virtual,
  ABI_6daf876999da,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_6daf876999da {
  const SPEC: BindingSpec = SPEC_6daf876999da;
}

pub struct Binding_80d2fd994076;
pub const ID_80d2fd994076: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetSoundResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetSoundResourceHandle~FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle*"
);
pub const ABI_80d2fd994076: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0x08, 0xdf, 0x31, 0x06, 0xe3, 0x0e, 0xf5, 0x37, 0x30, 0x10, 0xd8, 0x1f, 0x57, 0xa9, 0x2a, 0x1b, 0x4a, 0xea,
  0x48, 0xd5, 0xd5, 0xb3, 0x5a, 0x8e, 0xcb, 0xf3, 0x75, 0xa7, 0x07, 0x3f, 0x7e
]);
pub const SPEC_80d2fd994076: BindingSpec = BindingSpec::new(
  ID_80d2fd994076,
  BindingKind::Virtual,
  ABI_80d2fd994076,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_80d2fd994076 {
  const SPEC: BindingSpec = SPEC_80d2fd994076;
}

pub struct Binding_5c97f8e50841;
pub const ID_5c97f8e50841: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetSpeed~System.Single"
);
pub const ABI_5c97f8e50841: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x62, 0xb0, 0x98, 0xbb, 0x3d, 0x72, 0xc3, 0x65, 0x0d, 0xfb, 0xd1, 0x0d, 0xcd, 0x57, 0x9f, 0x28, 0x43, 0x8e,
  0x6a, 0xd4, 0xed, 0xf5, 0x29, 0xa9, 0x8d, 0x4a, 0xe4, 0x17, 0xdc, 0xc5, 0xd6
]);
pub const SPEC_5c97f8e50841: BindingSpec = BindingSpec::new(
  ID_5c97f8e50841,
  BindingKind::Virtual,
  ABI_5c97f8e50841,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_5c97f8e50841 {
  const SPEC: BindingSpec = SPEC_5c97f8e50841;
}

pub struct Binding_00be0938e8a2;
pub const ID_00be0938e8a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetVolume",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetVolume~System.Single"
);
pub const ABI_00be0938e8a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x0a, 0x38, 0xd6, 0x64, 0x93, 0xb1, 0xe3, 0xee, 0xe2, 0x5f, 0xda, 0x70, 0x3c, 0x0c, 0xe0, 0xe4, 0x4b, 0x7d,
  0xc9, 0x12, 0x37, 0x6c, 0x63, 0x4f, 0x0f, 0xd1, 0x63, 0xf7, 0xf8, 0x1e, 0xa1
]);
pub const SPEC_00be0938e8a2: BindingSpec = BindingSpec::new(
  ID_00be0938e8a2,
  BindingKind::Virtual,
  ABI_00be0938e8a2,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_00be0938e8a2 {
  const SPEC: BindingSpec = SPEC_00be0938e8a2;
}

pub struct Binding_ebd1943bb7e6;
pub const ID_ebd1943bb7e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "IsPlaying",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.IsPlaying~System.Boolean"
);
pub const ABI_ebd1943bb7e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0xe3, 0x93, 0xa1, 0xc2, 0x8e, 0x4b, 0xe1, 0x11, 0x81, 0xc9, 0x41, 0x73, 0x05, 0x8a, 0xae, 0x29, 0xcd, 0x7a,
  0xf3, 0x81, 0x89, 0x0e, 0xd6, 0xa7, 0x7c, 0x6b, 0x8b, 0x34, 0xfe, 0xec, 0xbe
]);
pub const SPEC_ebd1943bb7e6: BindingSpec = BindingSpec::new(
  ID_ebd1943bb7e6,
  BindingKind::Virtual,
  ABI_ebd1943bb7e6,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_ebd1943bb7e6 {
  const SPEC: BindingSpec = SPEC_ebd1943bb7e6;
}

pub struct Binding_5999c32183d6;
pub const ID_5999c32183d6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "LoadSoundResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.LoadSoundResourceHandle(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle*)"
);
pub const ABI_5999c32183d6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0xf9, 0x11, 0xe1, 0x4c, 0x47, 0x83, 0x3f, 0x1c, 0xf2, 0xfa, 0x7c, 0x05, 0xfb, 0x27, 0xd0, 0x71, 0x40, 0x9b,
  0x4f, 0xbf, 0xdd, 0xbf, 0x31, 0x0e, 0x22, 0x85, 0xd9, 0xec, 0x25, 0xed, 0x46
]);
pub const SPEC_5999c32183d6: BindingSpec = BindingSpec::new(
  ID_5999c32183d6,
  BindingKind::Virtual,
  ABI_5999c32183d6,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_5999c32183d6 {
  const SPEC: BindingSpec = SPEC_5999c32183d6;
}

pub struct Binding_09acbaf2c0cd;
pub const ID_09acbaf2c0cd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetFadeInDuration",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetFadeInDuration(System.UInt32)"
);
pub const ABI_09acbaf2c0cd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x56, 0xed, 0x54, 0x65, 0xff, 0x14, 0xed, 0xbb, 0x53, 0x11, 0x88, 0x6f, 0x07, 0xa1, 0x89, 0x98, 0x26, 0x9f,
  0xe1, 0x66, 0x4d, 0xd1, 0x5a, 0x19, 0xeb, 0xc1, 0xc1, 0x4a, 0x88, 0x38, 0xe7
]);
pub const SPEC_09acbaf2c0cd: BindingSpec = BindingSpec::new(
  ID_09acbaf2c0cd,
  BindingKind::Virtual,
  ABI_09acbaf2c0cd,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_09acbaf2c0cd {
  const SPEC: BindingSpec = SPEC_09acbaf2c0cd;
}

pub struct Binding_843376bdc25d;
pub const ID_843376bdc25d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetFadeInEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetFadeInEnabled(System.Boolean)"
);
pub const ABI_843376bdc25d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0xcc, 0xad, 0x5c, 0xee, 0xcc, 0xed, 0xfc, 0x15, 0x80, 0xe9, 0x40, 0x2e, 0x1f, 0x75, 0xe4, 0x93, 0xe9, 0xb1,
  0xa0, 0xf2, 0x12, 0x40, 0xb3, 0x1b, 0x4d, 0xbe, 0xea, 0x2f, 0x26, 0xe2, 0x68
]);
pub const SPEC_843376bdc25d: BindingSpec = BindingSpec::new(
  ID_843376bdc25d,
  BindingKind::Virtual,
  ABI_843376bdc25d,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_843376bdc25d {
  const SPEC: BindingSpec = SPEC_843376bdc25d;
}

pub struct Binding_89040bb1eda3;
pub const ID_89040bb1eda3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetIsLoadingSoundResource",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetIsLoadingSoundResource(System.Boolean)"
);
pub const ABI_89040bb1eda3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0x8a, 0xd5, 0x05, 0x6b, 0x2c, 0xf9, 0x3a, 0xf9, 0x23, 0xd8, 0x44, 0x0a, 0xec, 0x44, 0x95, 0x00, 0x63, 0x19,
  0xee, 0x50, 0x0f, 0x49, 0xd5, 0xec, 0xab, 0xb4, 0x96, 0xdf, 0x5a, 0x48, 0xd4
]);
pub const SPEC_89040bb1eda3: BindingSpec = BindingSpec::new(
  ID_89040bb1eda3,
  BindingKind::Virtual,
  ABI_89040bb1eda3,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_89040bb1eda3 {
  const SPEC: BindingSpec = SPEC_89040bb1eda3;
}

pub struct Binding_f555bdfd2b9b;
pub const ID_f555bdfd2b9b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetPosition(System.Boolean,System.Single,System.Single,System.Single)"
);
pub const ABI_f555bdfd2b9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xad, 0x8d, 0x84, 0xd3, 0x49, 0xd6, 0xae, 0xf2, 0x1d, 0x01, 0x21, 0xda, 0xb9, 0x0a, 0xdf, 0xe9, 0xce, 0xa3,
  0x0b, 0xd7, 0xcc, 0x81, 0x3f, 0x1c, 0x1d, 0x3f, 0x18, 0x17, 0x69, 0x59, 0x0d
]);
pub const SPEC_f555bdfd2b9b: BindingSpec = BindingSpec::new(
  ID_f555bdfd2b9b,
  BindingKind::Virtual,
  ABI_f555bdfd2b9b,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_f555bdfd2b9b {
  const SPEC: BindingSpec = SPEC_f555bdfd2b9b;
}

pub struct Binding_a456f453ce50;
pub const ID_a456f453ce50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetSoundResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetSoundResourceHandle(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle*)"
);
pub const ABI_a456f453ce50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x45, 0xa3, 0xbe, 0x0e, 0x4e, 0x01, 0xb9, 0xf5, 0xde, 0x90, 0x20, 0x99, 0x2f, 0x36, 0x6c, 0x84, 0x20, 0xae,
  0xd2, 0x52, 0x80, 0x36, 0xc0, 0xaa, 0xa6, 0xdc, 0x6b, 0x94, 0x34, 0x3e, 0xa1
]);
pub const SPEC_a456f453ce50: BindingSpec = BindingSpec::new(
  ID_a456f453ce50,
  BindingKind::Virtual,
  ABI_a456f453ce50,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_a456f453ce50 {
  const SPEC: BindingSpec = SPEC_a456f453ce50;
}

pub struct Binding_45b64c6152c5;
pub const ID_45b64c6152c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetSpeed(System.Single,System.UInt32)"
);
pub const ABI_45b64c6152c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x02, 0x8e, 0x32, 0x13, 0xe4, 0xf6, 0xe0, 0xdb, 0x1b, 0x6e, 0xe9, 0x9c, 0xec, 0x7e, 0x12, 0xdc, 0x94, 0x41,
  0x93, 0x9b, 0xb0, 0x0b, 0x1a, 0x8f, 0xb0, 0x1d, 0x2a, 0xac, 0xde, 0x94, 0x39
]);
pub const SPEC_45b64c6152c5: BindingSpec = BindingSpec::new(
  ID_45b64c6152c5,
  BindingKind::Virtual,
  ABI_45b64c6152c5,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_45b64c6152c5 {
  const SPEC: BindingSpec = SPEC_45b64c6152c5;
}

pub struct Binding_5f1ad8c67b93;
pub const ID_5f1ad8c67b93: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "SetVolume",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.SetVolume(System.Single,System.UInt32)"
);
pub const ABI_5f1ad8c67b93: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x44, 0xd8, 0x0f, 0x52, 0x73, 0x1c, 0x53, 0xa8, 0x56, 0x0c, 0xbd, 0x31, 0x90, 0x26, 0xcc, 0x32, 0x5d, 0x92,
  0xda, 0x8f, 0x83, 0xec, 0x8d, 0x66, 0xc2, 0xa2, 0xc7, 0xba, 0xf9, 0x5b, 0x83
]);
pub const SPEC_5f1ad8c67b93: BindingSpec = BindingSpec::new(
  ID_5f1ad8c67b93,
  BindingKind::Virtual,
  ABI_5f1ad8c67b93,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_5f1ad8c67b93 {
  const SPEC: BindingSpec = SPEC_5f1ad8c67b93;
}

pub struct Binding_1c6585a33744;
pub const ID_1c6585a33744: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "Stop",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.Stop(System.UInt32)"
);
pub const ABI_1c6585a33744: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0x9b, 0x3e, 0xd3, 0x3d, 0xae, 0x55, 0x58, 0xd2, 0x9c, 0x19, 0x12, 0x0e, 0x8b, 0xc9, 0xda, 0xe8, 0xf8, 0x4b,
  0x08, 0x07, 0x0d, 0xa3, 0xef, 0xfc, 0x62, 0x8e, 0x3d, 0x46, 0xd0, 0xe1, 0x3f
]);
pub const SPEC_1c6585a33744: BindingSpec = BindingSpec::new(
  ID_1c6585a33744,
  BindingKind::Virtual,
  ABI_1c6585a33744,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_1c6585a33744 {
  const SPEC: BindingSpec = SPEC_1c6585a33744;
}

pub struct Binding_235a7627d4ba;
pub const ID_235a7627d4ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "TryReset",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.TryReset~System.Boolean"
);
pub const ABI_235a7627d4ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x0e, 0x91, 0x5f, 0xd4, 0xb6, 0x05, 0xfa, 0x9a, 0xcf, 0x0e, 0x0d, 0x27, 0x93, 0x35, 0x71, 0x88, 0x94, 0x56,
  0xf6, 0x47, 0xeb, 0x7f, 0x94, 0x79, 0x09, 0xe4, 0x30, 0x20, 0x0a, 0x83, 0xe1
]);
pub const SPEC_235a7627d4ba: BindingSpec = BindingSpec::new(
  ID_235a7627d4ba,
  BindingKind::Virtual,
  ABI_235a7627d4ba,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_235a7627d4ba {
  const SPEC: BindingSpec = SPEC_235a7627d4ba;
}

pub struct Binding_eca7beb9eccf;
pub const ID_eca7beb9eccf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.Update(System.Single)"
);
pub const ABI_eca7beb9eccf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x7a, 0x27, 0x91, 0x07, 0x39, 0x7e, 0x6f, 0xa0, 0xc5, 0x5e, 0x9a, 0xc4, 0x8e, 0x5f, 0x55, 0x7a, 0x55, 0x1c,
  0xc4, 0xd5, 0x03, 0x15, 0xe8, 0x14, 0x39, 0x51, 0xd6, 0x95, 0xca, 0xbc, 0xcb
]);
pub const SPEC_eca7beb9eccf: BindingSpec = BindingSpec::new(
  ID_eca7beb9eccf,
  BindingKind::Virtual,
  ABI_eca7beb9eccf,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_eca7beb9eccf {
  const SPEC: BindingSpec = SPEC_eca7beb9eccf;
}

pub struct Binding_b2b9bb574829;
pub const ID_b2b9bb574829: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "AcquireSoundData",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.AcquireSoundData~FFXIVClientStructs.FFXIV.Client.Sound.SoundData*"
);
pub const ABI_b2b9bb574829: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x01, 0x30, 0x4e, 0x5a, 0x4c, 0x10, 0xc5, 0x24, 0x87, 0xae, 0xe8, 0x3e, 0xf1, 0x62, 0x4f, 0x10, 0x0b, 0x1f,
  0x13, 0xa3, 0x87, 0x5a, 0x77, 0x09, 0xdf, 0x19, 0x8a, 0x95, 0xbd, 0xe0, 0xc7
]);
pub const SPEC_b2b9bb574829: BindingSpec = BindingSpec::new(
  ID_b2b9bb574829,
  BindingKind::Direct,
  ABI_b2b9bb574829,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_b2b9bb574829 {
  const SPEC: BindingSpec = SPEC_b2b9bb574829;
}

pub struct Binding_44adabe5ab72;
pub const ID_44adabe5ab72: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.Instance~FFXIVClientStructs.FFXIV.Client.Sound.SoundManager*"
);
pub const ABI_44adabe5ab72: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xcb, 0x8e, 0x34, 0x81, 0xe4, 0xe7, 0x58, 0x13, 0xd9, 0x9d, 0x56, 0x9b, 0x3b, 0xe4, 0xd1, 0x98, 0xd6, 0x7b,
  0xd7, 0x95, 0x9c, 0x53, 0xe2, 0xcd, 0x16, 0x99, 0x52, 0xb4, 0xcc, 0x4d, 0xec
]);
pub const SPEC_44adabe5ab72: BindingSpec = BindingSpec::new(
  ID_44adabe5ab72,
  BindingKind::Static,
  ABI_44adabe5ab72,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_44adabe5ab72 {
  const SPEC: BindingSpec = SPEC_44adabe5ab72;
}

pub struct Binding_2f32caf6ecb4;
pub const ID_2f32caf6ecb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "PlayLayoutSound",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.PlayLayoutSound(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.SoundResourceHandle*,FFXIVClientStructs.FFXIV.Client.Sound.SoundLayoutOptions*,System.UInt16)~FFXIVClientStructs.FFXIV.Client.Sound.SoundData*"
);
pub const ABI_2f32caf6ecb4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x02, 0xed, 0x9b, 0xb5, 0xb8, 0xf1, 0x0a, 0xbd, 0xd4, 0xf2, 0xca, 0x34, 0x0b, 0xbb, 0x37, 0xfe, 0xf0, 0xd8,
  0xa7, 0x1e, 0xca, 0xa5, 0xbe, 0xa3, 0xac, 0xae, 0x14, 0xa7, 0x8f, 0xba, 0x11
]);
pub const SPEC_2f32caf6ecb4: BindingSpec = BindingSpec::new(
  ID_2f32caf6ecb4,
  BindingKind::Direct,
  ABI_2f32caf6ecb4,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_2f32caf6ecb4 {
  const SPEC: BindingSpec = SPEC_2f32caf6ecb4;
}

pub struct Binding_0991681ffe8f;
pub const ID_0991681ffe8f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "ReleaseSoundData",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.ReleaseSoundData(FFXIVClientStructs.FFXIV.Client.Sound.SoundData*)"
);
pub const ABI_0991681ffe8f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x8a, 0x2f, 0x19, 0x48, 0x01, 0x60, 0xac, 0xaa, 0x05, 0xac, 0x76, 0xa8, 0xdc, 0x5a, 0xcc, 0x2c, 0xeb, 0xc8,
  0x69, 0xec, 0xc6, 0xc7, 0xed, 0xdd, 0x77, 0xef, 0x03, 0x3f, 0xd9, 0x45, 0x9d
]);
pub const SPEC_0991681ffe8f: BindingSpec = BindingSpec::new(
  ID_0991681ffe8f,
  BindingKind::Direct,
  ABI_0991681ffe8f,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_0991681ffe8f {
  const SPEC: BindingSpec = SPEC_0991681ffe8f;
}

pub struct Binding_7a5a218c088d;
pub const ID_7a5a218c088d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetBgmEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetBgmEnabled(System.Boolean)"
);
pub const ABI_7a5a218c088d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xe5, 0x56, 0x5d, 0xb3, 0xe2, 0x76, 0xc0, 0x21, 0xa3, 0x45, 0x0c, 0xc5, 0x3a, 0x3d, 0xa2, 0x2b, 0xb7, 0x84,
  0x1a, 0xf0, 0x1f, 0xdd, 0x20, 0xaf, 0x6d, 0xbd, 0x4d, 0x33, 0x0e, 0x97, 0x9b
]);
pub const SPEC_7a5a218c088d: BindingSpec = BindingSpec::new(
  ID_7a5a218c088d,
  BindingKind::Direct,
  ABI_7a5a218c088d,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_7a5a218c088d {
  const SPEC: BindingSpec = SPEC_7a5a218c088d;
}

pub struct Binding_23bb382ece8a;
pub const ID_23bb382ece8a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetEnvironmentEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetEnvironmentEnabled(System.Boolean)"
);
pub const ABI_23bb382ece8a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xe9, 0xae, 0xf2, 0x10, 0xd9, 0x8f, 0x64, 0x55, 0xfb, 0x00, 0xf3, 0x74, 0x73, 0x4a, 0x75, 0x8d, 0xd9, 0x43,
  0x0b, 0x68, 0xd3, 0x3d, 0xba, 0xe6, 0x83, 0x63, 0x7e, 0x91, 0x51, 0xaf, 0x2a
]);
pub const SPEC_23bb382ece8a: BindingSpec = BindingSpec::new(
  ID_23bb382ece8a,
  BindingKind::Direct,
  ABI_23bb382ece8a,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_23bb382ece8a {
  const SPEC: BindingSpec = SPEC_23bb382ece8a;
}

pub struct Binding_4a23e61b8ad5;
pub const ID_4a23e61b8ad5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetMasterEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetMasterEnabled(System.Boolean)"
);
pub const ABI_4a23e61b8ad5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0x3a, 0x3f, 0x00, 0x2b, 0x8d, 0xa7, 0x76, 0xe5, 0x21, 0xc3, 0x4d, 0xc3, 0x64, 0x1b, 0x00, 0x22, 0x14, 0xf4,
  0x7c, 0xae, 0x98, 0x14, 0xf1, 0xb9, 0x51, 0xf8, 0x30, 0x8e, 0x73, 0x2c, 0x48
]);
pub const SPEC_4a23e61b8ad5: BindingSpec = BindingSpec::new(
  ID_4a23e61b8ad5,
  BindingKind::Direct,
  ABI_4a23e61b8ad5,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_4a23e61b8ad5 {
  const SPEC: BindingSpec = SPEC_4a23e61b8ad5;
}

pub struct Binding_4bf279b02d97;
pub const ID_4bf279b02d97: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetPerfomEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetPerfomEnabled(System.Boolean)"
);
pub const ABI_4bf279b02d97: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x8a, 0x3b, 0xf6, 0x51, 0x64, 0x7a, 0x2e, 0x6a, 0xa4, 0x4c, 0x9a, 0x11, 0x1b, 0x32, 0x60, 0x9c, 0x9b, 0x59,
  0xd4, 0x42, 0x6c, 0x53, 0xcd, 0x25, 0xf1, 0x98, 0x91, 0x58, 0xa0, 0x3e, 0x25
]);
pub const SPEC_4bf279b02d97: BindingSpec = BindingSpec::new(
  ID_4bf279b02d97,
  BindingKind::Direct,
  ABI_4bf279b02d97,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_4bf279b02d97 {
  const SPEC: BindingSpec = SPEC_4bf279b02d97;
}

pub struct Binding_c1f386f883a8;
pub const ID_c1f386f883a8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetSoundEffectsEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetSoundEffectsEnabled(System.Boolean)"
);
pub const ABI_c1f386f883a8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xb6, 0xac, 0x34, 0x1d, 0xac, 0xaf, 0x8b, 0x20, 0x87, 0x05, 0xda, 0xd3, 0x04, 0x8a, 0xce, 0xc7, 0xb3, 0xa4,
  0xc4, 0x3c, 0x9c, 0xfb, 0xc0, 0x60, 0xfe, 0xe8, 0xba, 0x50, 0x55, 0xe2, 0x69
]);
pub const SPEC_c1f386f883a8: BindingSpec = BindingSpec::new(
  ID_c1f386f883a8,
  BindingKind::Direct,
  ABI_c1f386f883a8,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_c1f386f883a8 {
  const SPEC: BindingSpec = SPEC_c1f386f883a8;
}

pub struct Binding_fe065a85c9bd;
pub const ID_fe065a85c9bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetSystemEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetSystemEnabled(System.Boolean)"
);
pub const ABI_fe065a85c9bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x43, 0x56, 0xf9, 0xde, 0xf8, 0x86, 0x78, 0xf7, 0xf4, 0xbd, 0x07, 0xce, 0x8e, 0xea, 0xeb, 0x5f, 0xed, 0x11,
  0xdd, 0x47, 0x92, 0xd2, 0x1c, 0x5b, 0x40, 0x99, 0x6c, 0x44, 0x33, 0xc5, 0x70
]);
pub const SPEC_fe065a85c9bd: BindingSpec = BindingSpec::new(
  ID_fe065a85c9bd,
  BindingKind::Direct,
  ABI_fe065a85c9bd,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_fe065a85c9bd {
  const SPEC: BindingSpec = SPEC_fe065a85c9bd;
}

pub struct Binding_6deffd2afa0e;
pub const ID_6deffd2afa0e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "SoundManager",
  "SetVoiceEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.SoundManager.SetVoiceEnabled(System.Boolean)"
);
pub const ABI_6deffd2afa0e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0x0e, 0x1c, 0xf2, 0xd3, 0xd1, 0x8d, 0x90, 0x61, 0x24, 0x9a, 0x0c, 0x3d, 0xdc, 0x2a, 0x98, 0x48, 0xa9, 0xf0,
  0x2c, 0x3b, 0x82, 0x0e, 0x48, 0x24, 0x20, 0xd9, 0x34, 0x0e, 0x2d, 0x82, 0xa5
]);
pub const SPEC_6deffd2afa0e: BindingSpec = BindingSpec::new(
  ID_6deffd2afa0e,
  BindingKind::Direct,
  ABI_6deffd2afa0e,
  super::layouts_010::Layout_1bce11cf19e6
);
impl Binding for Binding_6deffd2afa0e {
  const SPEC: BindingSpec = SPEC_6deffd2afa0e;
}

pub struct Binding_87dc42220126;
pub const ID_87dc42220126: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpConnection",
  "CloseSession",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection.CloseSession"
);
pub const ABI_87dc42220126: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x7b, 0x39, 0x36, 0x49, 0xa5, 0x31, 0x62, 0x14, 0x6c, 0xe7, 0xe9, 0xeb, 0xfa, 0x3b, 0x0b, 0xbe, 0x07, 0x13,
  0x5f, 0xb6, 0x28, 0x51, 0x8a, 0x22, 0xa1, 0x97, 0xd2, 0x3f, 0xc2, 0x34, 0x97
]);
pub const SPEC_87dc42220126: BindingSpec = BindingSpec::new(
  ID_87dc42220126,
  BindingKind::Virtual,
  ABI_87dc42220126,
  super::layouts_010::Layout_87c5e1f9cabe
);
impl Binding for Binding_87dc42220126 {
  const SPEC: BindingSpec = SPEC_87dc42220126;
}

pub struct Binding_96101abe4529;
pub const ID_96101abe4529: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpConnection",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest*"
);
pub const ABI_96101abe4529: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xc8, 0x3c, 0x6a, 0x49, 0x6b, 0x63, 0x36, 0x8f, 0x53, 0x89, 0xd9, 0xb2, 0xa6, 0x29, 0x85, 0x36, 0x85, 0xbf,
  0x83, 0x0a, 0x77, 0x08, 0x97, 0xd3, 0x80, 0x95, 0x5e, 0x11, 0x68, 0x77, 0x78
]);
pub const SPEC_96101abe4529: BindingSpec = BindingSpec::new(
  ID_96101abe4529,
  BindingKind::Virtual,
  ABI_96101abe4529,
  super::layouts_010::Layout_87c5e1f9cabe
);
impl Binding for Binding_96101abe4529 {
  const SPEC: BindingSpec = SPEC_96101abe4529;
}

pub struct Binding_6f040985aca0;
pub const ID_6f040985aca0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpConnection",
  "OpenSession",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpConnection.OpenSession"
);
pub const ABI_6f040985aca0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x4d, 0xac, 0x5c, 0x1f, 0x97, 0x41, 0xe4, 0x86, 0x08, 0xc7, 0x13, 0xd6, 0x2e, 0x0e, 0x81, 0x5a, 0x6c, 0x64,
  0xeb, 0x26, 0x94, 0xcd, 0x6f, 0xd9, 0x29, 0x0b, 0x49, 0x89, 0x9b, 0x3b, 0x1e
]);
pub const SPEC_6f040985aca0: BindingSpec = BindingSpec::new(
  ID_6f040985aca0,
  BindingKind::Virtual,
  ABI_6f040985aca0,
  super::layouts_010::Layout_87c5e1f9cabe
);
impl Binding for Binding_6f040985aca0 {
  const SPEC: BindingSpec = SPEC_6f040985aca0;
}

pub struct Binding_45a2a4d3fb87;
pub const ID_45a2a4d3fb87: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpRequest",
  "CloseHandle",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest.CloseHandle~System.Boolean"
);
pub const ABI_45a2a4d3fb87: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x1b, 0x82, 0x62, 0x33, 0xd1, 0xa1, 0xf2, 0x6c, 0xf0, 0x80, 0xb8, 0xbc, 0xcb, 0xd6, 0x87, 0xc4, 0x9a, 0xa5,
  0xa4, 0x00, 0xa2, 0x29, 0x69, 0xc7, 0xbe, 0x3f, 0xc6, 0x60, 0xf7, 0x1f, 0x1a
]);
pub const SPEC_45a2a4d3fb87: BindingSpec = BindingSpec::new(
  ID_45a2a4d3fb87,
  BindingKind::Virtual,
  ABI_45a2a4d3fb87,
  super::layouts_010::Layout_331f522531cf
);
impl Binding for Binding_45a2a4d3fb87 {
  const SPEC: BindingSpec = SPEC_45a2a4d3fb87;
}

pub struct Binding_c71aed8728aa;
pub const ID_c71aed8728aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpRequest",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest*"
);
pub const ABI_c71aed8728aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x52, 0x4d, 0xb9, 0x27, 0x08, 0x9b, 0xfb, 0xa9, 0x3b, 0xb7, 0xc0, 0xe9, 0xf1, 0x54, 0x07, 0x90, 0x51, 0xbc,
  0x98, 0xd5, 0x4d, 0x01, 0x16, 0x7d, 0x08, 0x63, 0xb7, 0xa9, 0x16, 0x1e, 0xa8
]);
pub const SPEC_c71aed8728aa: BindingSpec = BindingSpec::new(
  ID_c71aed8728aa,
  BindingKind::Virtual,
  ABI_c71aed8728aa,
  super::layouts_010::Layout_331f522531cf
);
impl Binding for Binding_c71aed8728aa {
  const SPEC: BindingSpec = SPEC_c71aed8728aa;
}

pub struct Binding_5592ae9af68a;
pub const ID_5592ae9af68a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpRequest",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequest.Update~System.Boolean"
);
pub const ABI_5592ae9af68a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x8f, 0x2d, 0x6e, 0x23, 0x85, 0x93, 0x1d, 0x24, 0x7c, 0x61, 0xa6, 0x8b, 0xb6, 0x7b, 0xe2, 0xb1, 0xd5, 0x28,
  0xac, 0x17, 0x97, 0x81, 0x67, 0x10, 0x49, 0x58, 0xdf, 0x87, 0x5e, 0x09, 0x78
]);
pub const SPEC_5592ae9af68a: BindingSpec = BindingSpec::new(
  ID_5592ae9af68a,
  BindingKind::Virtual,
  ABI_5592ae9af68a,
  super::layouts_010::Layout_331f522531cf
);
impl Binding for Binding_5592ae9af68a {
  const SPEC: BindingSpec = SPEC_5592ae9af68a;
}

pub struct Binding_8563d7033d49;
pub const ID_8563d7033d49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.SupportDesk",
  "HttpRequestImpl",
  "StatusCallback",
  "M:FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequestImpl.StatusCallback(System.Void*,FFXIVClientStructs.FFXIV.Client.SupportDesk.HttpRequestImpl*,System.UInt32,System.Void*,System.UInt32)"
);
pub const ABI_8563d7033d49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7f, 0x1e, 0x6c, 0x80, 0xd1, 0xcd, 0x75, 0x48, 0x57, 0x49, 0x29, 0xbb, 0x78, 0x8f, 0x8e, 0x89, 0xe6, 0x92, 0xd9,
  0xc8, 0x32, 0x6d, 0xd9, 0xb0, 0xdc, 0x28, 0x0e, 0xab, 0x77, 0xa0, 0xec, 0xa3
]);
pub const SPEC_8563d7033d49: BindingSpec = BindingSpec::new(
  ID_8563d7033d49,
  BindingKind::Direct,
  ABI_8563d7033d49,
  super::layouts_010::Layout_a2e67016a01f
);
impl Binding for Binding_8563d7033d49 {
  const SPEC: BindingSpec = SPEC_8563d7033d49;
}

pub struct Binding_d55255398991;
pub const ID_d55255398991: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Configuration",
  "SystemConfig",
  "GetLastWorldId",
  "M:FFXIVClientStructs.FFXIV.Client.System.Configuration.SystemConfig.GetLastWorldId~System.UInt32"
);
pub const ABI_d55255398991: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x8a, 0x93, 0x03, 0x02, 0xba, 0x5a, 0x01, 0xa5, 0xeb, 0xcb, 0x92, 0x56, 0x67, 0x6a, 0x21, 0x94, 0x06, 0x1f,
  0x88, 0x1a, 0x23, 0x60, 0x84, 0x92, 0xab, 0xc1, 0xc5, 0xea, 0xaf, 0x5e, 0xd5
]);
pub const SPEC_d55255398991: BindingSpec = BindingSpec::new(
  ID_d55255398991,
  BindingKind::Direct,
  ABI_d55255398991,
  super::layouts_010::Layout_7fc7447440cf
);
impl Binding for Binding_d55255398991 {
  const SPEC: BindingSpec = SPEC_d55255398991;
}

pub struct Binding_b458155b0962;
pub const ID_b458155b0962: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Crypt",
  "Crc32",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Crypt.Crc32.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Crypt.Crc32*"
);
pub const ABI_b458155b0962: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0x5e, 0x71, 0x62, 0x31, 0xb1, 0xe6, 0x8f, 0x63, 0x06, 0x89, 0x06, 0xa5, 0x03, 0xdb, 0x21, 0x13, 0xd2, 0x30,
  0xaf, 0xdc, 0xec, 0x65, 0x3c, 0x60, 0xfb, 0x3f, 0x9b, 0x9d, 0x54, 0x8c, 0x7f
]);
pub const SPEC_b458155b0962: BindingSpec = BindingSpec::new(
  ID_b458155b0962,
  BindingKind::Virtual,
  ABI_b458155b0962,
  super::layouts_010::Layout_aba0ec14b33a
);
impl Binding for Binding_b458155b0962 {
  const SPEC: BindingSpec = SPEC_b458155b0962;
}

pub struct Binding_743f292eab86;
pub const ID_743f292eab86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Crypt",
  "Crc32",
  "FromBuffer",
  "M:FFXIVClientStructs.FFXIV.Client.System.Crypt.Crc32.FromBuffer(System.Void*,System.UInt64)~FFXIVClientStructs.FFXIV.Client.System.Crypt.Crc32*"
);
pub const ABI_743f292eab86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0xea, 0x26, 0x3d, 0xa2, 0xf7, 0x88, 0x06, 0x69, 0x3e, 0x92, 0x85, 0xcf, 0x12, 0x7e, 0xbe, 0xa6, 0x12, 0xad,
  0xd1, 0x64, 0x49, 0x4a, 0x42, 0x4f, 0x63, 0x85, 0x84, 0x61, 0x92, 0x86, 0x13
]);
pub const SPEC_743f292eab86: BindingSpec = BindingSpec::new(
  ID_743f292eab86,
  BindingKind::Direct,
  ABI_743f292eab86,
  super::layouts_010::Layout_aba0ec14b33a
);
impl Binding for Binding_743f292eab86 {
  const SPEC: BindingSpec = SPEC_743f292eab86;
}

pub struct Binding_1a369a9026e6;
pub const ID_1a369a9026e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Crypt",
  "Crc32",
  "GetDigest",
  "M:FFXIVClientStructs.FFXIV.Client.System.Crypt.Crc32.GetDigest~System.UInt32"
);
pub const ABI_1a369a9026e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xf5, 0x7d, 0x89, 0xef, 0x2f, 0x44, 0xa1, 0x22, 0x89, 0x3a, 0xff, 0xa1, 0x74, 0xa8, 0x5b, 0xe2, 0x3d, 0x57,
  0x40, 0x44, 0x86, 0xce, 0x77, 0xc0, 0x8f, 0x4c, 0x57, 0xb1, 0xed, 0xb3, 0xf9
]);
pub const SPEC_1a369a9026e6: BindingSpec = BindingSpec::new(
  ID_1a369a9026e6,
  BindingKind::Direct,
  ABI_1a369a9026e6,
  super::layouts_010::Layout_aba0ec14b33a
);
impl Binding for Binding_1a369a9026e6 {
  const SPEC: BindingSpec = SPEC_1a369a9026e6;
}

pub struct Binding_f35c250196a4;
pub const ID_f35c250196a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileDescriptor",
  "Read",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor.Read(System.Byte*,System.UInt64,System.UInt64,System.Boolean)~System.Byte"
);
pub const ABI_f35c250196a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x70, 0x53, 0xe3, 0x04, 0x9e, 0xf9, 0x32, 0x37, 0x43, 0xbd, 0xf1, 0x69, 0x79, 0x8f, 0x8a, 0xc5, 0x86, 0x26,
  0x8b, 0x38, 0x67, 0xcb, 0x87, 0xa6, 0xc3, 0xe5, 0xd8, 0x6a, 0xa3, 0xcb, 0x48
]);
pub const SPEC_f35c250196a4: BindingSpec = BindingSpec::new(
  ID_f35c250196a4,
  BindingKind::Direct,
  ABI_f35c250196a4,
  super::layouts_010::Layout_f7c4cf582ecb
);
impl Binding for Binding_f35c250196a4 {
  const SPEC: BindingSpec = SPEC_f35c250196a4;
}

pub struct Binding_d5602496c08d;
pub const ID_d5602496c08d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileHandle",
  "Reset",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileHandle.Reset(System.Byte)"
);
pub const ABI_d5602496c08d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0x5d, 0xd1, 0xdd, 0xc6, 0xa5, 0xc7, 0xb9, 0xeb, 0xef, 0x67, 0x47, 0x4e, 0xd0, 0xbe, 0x7a, 0x56, 0x84, 0x4f,
  0xea, 0x9d, 0xff, 0xf3, 0xdb, 0x05, 0x4f, 0x75, 0xf7, 0x75, 0x69, 0xcb, 0x79
]);
pub const SPEC_d5602496c08d: BindingSpec = BindingSpec::new(
  ID_d5602496c08d,
  BindingKind::Direct,
  ABI_d5602496c08d,
  super::layouts_010::Layout_b19f90f5b0ad
);
impl Binding for Binding_d5602496c08d {
  const SPEC: BindingSpec = SPEC_d5602496c08d;
}

pub struct Binding_370dd58da8c5;
pub const ID_370dd58da8c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileHandleIndex",
  "Reset",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileHandleIndex.Reset~System.Byte"
);
pub const ABI_370dd58da8c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xd1, 0x86, 0xc9, 0xab, 0x41, 0x82, 0x10, 0x0f, 0xa4, 0x79, 0xf2, 0x59, 0xe9, 0x49, 0x19, 0x48, 0x06, 0xaa,
  0x66, 0x3b, 0x32, 0x87, 0xef, 0x94, 0xc4, 0x58, 0x4c, 0x46, 0xdf, 0xdd, 0x8e
]);
pub const SPEC_370dd58da8c5: BindingSpec = BindingSpec::new(
  ID_370dd58da8c5,
  BindingKind::Direct,
  ABI_370dd58da8c5,
  super::layouts_010::Layout_6540da293811
);
impl Binding for Binding_370dd58da8c5 {
  const SPEC: BindingSpec = SPEC_370dd58da8c5;
}

pub struct Binding_80e222c1aec2;
pub const ID_80e222c1aec2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileHandleIndex",
  "Return",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileHandleIndex.Return"
);
pub const ABI_80e222c1aec2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x74, 0x23, 0x16, 0x28, 0x0d, 0x37, 0xea, 0x22, 0xc6, 0xd8, 0xcc, 0x09, 0x37, 0xfe, 0xba, 0xfa, 0x4c, 0x1c,
  0x30, 0x31, 0xdf, 0xbd, 0xe3, 0x6c, 0xf1, 0x60, 0xc1, 0xb1, 0x32, 0x51, 0x09
]);
pub const SPEC_80e222c1aec2: BindingSpec = BindingSpec::new(
  ID_80e222c1aec2,
  BindingKind::Direct,
  ABI_80e222c1aec2,
  super::layouts_010::Layout_6540da293811
);
impl Binding for Binding_80e222c1aec2 {
  const SPEC: BindingSpec = SPEC_80e222c1aec2;
}
