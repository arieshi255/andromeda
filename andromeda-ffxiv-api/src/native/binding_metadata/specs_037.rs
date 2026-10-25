#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_4cbdf9b3a29b;
pub const ID_4cbdf9b3a29b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "HasFreeFavoriteSlots",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.HasFreeFavoriteSlots~System.Boolean"
);
pub const ABI_4cbdf9b3a29b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x41, 0x22, 0x9c, 0xc7, 0x6b, 0x45, 0xe4, 0xad, 0x24, 0xb8, 0xba, 0xf1, 0x18, 0x57, 0xa1, 0xe0, 0x67, 0x94,
  0x5b, 0x98, 0x49, 0x98, 0x19, 0xc5, 0x4a, 0x63, 0x26, 0x9d, 0xe5, 0xff, 0x40
]);
pub const SPEC_4cbdf9b3a29b: BindingSpec = BindingSpec::new(
  ID_4cbdf9b3a29b,
  BindingKind::Direct,
  ABI_4cbdf9b3a29b,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_4cbdf9b3a29b {
  const SPEC: BindingSpec = SPEC_4cbdf9b3a29b;
}

pub struct Binding_c277544315e4;
pub const ID_c277544315e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "IsFavorite",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.IsFavorite(System.UInt16)~System.Boolean"
);
pub const ABI_c277544315e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0x38, 0xae, 0x71, 0x46, 0xa2, 0xcd, 0x12, 0x6c, 0xe9, 0x2e, 0x62, 0xce, 0x50, 0x38, 0xb0, 0x8a, 0x01, 0x12,
  0xa2, 0x61, 0xa5, 0x0b, 0x06, 0x1c, 0xae, 0xef, 0xb5, 0xe1, 0x30, 0xb4, 0x8f
]);
pub const SPEC_c277544315e4: BindingSpec = BindingSpec::new(
  ID_c277544315e4,
  BindingKind::Direct,
  ABI_c277544315e4,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_c277544315e4 {
  const SPEC: BindingSpec = SPEC_c277544315e4;
}

pub struct Binding_67edc808c634;
pub const ID_67edc808c634: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "RemoveFromFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.RemoveFromFavorites(System.UInt16)~System.Boolean"
);
pub const ABI_67edc808c634: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x2a, 0x49, 0xac, 0xbb, 0x5f, 0x46, 0x17, 0x1f, 0x04, 0x15, 0x98, 0x69, 0xe2, 0xef, 0xdd, 0xe4, 0xf9, 0xc9,
  0xf7, 0x3e, 0x47, 0xbc, 0xbe, 0x7f, 0x48, 0x1b, 0x78, 0xb7, 0x8c, 0x0e, 0xea
]);
pub const SPEC_67edc808c634: BindingSpec = BindingSpec::new(
  ID_67edc808c634,
  BindingKind::Direct,
  ABI_67edc808c634,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_67edc808c634 {
  const SPEC: BindingSpec = SPEC_67edc808c634;
}

pub struct Binding_aa82f286f6c1;
pub const ID_aa82f286f6c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "RemoveFromUnseenCompanions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.RemoveFromUnseenCompanions(System.UInt16)~System.Boolean"
);
pub const ABI_aa82f286f6c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0xef, 0xf0, 0x18, 0xe3, 0x31, 0xf8, 0x69, 0x67, 0x32, 0x27, 0xd1, 0x0a, 0x10, 0xf8, 0xc8, 0xb0, 0xf4, 0x74,
  0xda, 0xed, 0xe3, 0x66, 0x8f, 0x0c, 0xf9, 0xaa, 0x08, 0x4a, 0x2e, 0xc0, 0x6d
]);
pub const SPEC_aa82f286f6c1: BindingSpec = BindingSpec::new(
  ID_aa82f286f6c1,
  BindingKind::Direct,
  ABI_aa82f286f6c1,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_aa82f286f6c1 {
  const SPEC: BindingSpec = SPEC_aa82f286f6c1;
}

pub struct Binding_071a1677c8f9;
pub const ID_071a1677c8f9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MinionListModule",
  "SwapFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MinionListModule.SwapFavorites(System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_071a1677c8f9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xc6, 0x14, 0xbd, 0xf2, 0x63, 0x2e, 0x6f, 0xf0, 0xd6, 0x90, 0xd0, 0xff, 0x27, 0x1c, 0xe3, 0x2a, 0x66, 0x46,
  0x9f, 0x13, 0xf9, 0x95, 0xf2, 0xac, 0xeb, 0x65, 0x20, 0x29, 0xa7, 0x94, 0xfe
]);
pub const SPEC_071a1677c8f9: BindingSpec = BindingSpec::new(
  ID_071a1677c8f9,
  BindingKind::Direct,
  ABI_071a1677c8f9,
  super::layouts_018::Layout_c150b4e63464
);
impl Binding for Binding_071a1677c8f9 {
  const SPEC: BindingSpec = SPEC_071a1677c8f9;
}

pub struct Binding_5d2b7af1a1c5;
pub const ID_5d2b7af1a1c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MountListModule",
  "AddToFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MountListModule.AddToFavorites(System.UInt16)~System.Boolean"
);
pub const ABI_5d2b7af1a1c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0xd0, 0xc4, 0x6f, 0x00, 0x32, 0x86, 0x7a, 0x3b, 0xb0, 0x33, 0xb5, 0x59, 0x9c, 0x3e, 0xb1, 0xd2, 0x9b, 0x87,
  0x11, 0x9f, 0xeb, 0x7d, 0x51, 0x14, 0xa3, 0xaa, 0x13, 0x26, 0x80, 0x07, 0xf7
]);
pub const SPEC_5d2b7af1a1c5: BindingSpec = BindingSpec::new(
  ID_5d2b7af1a1c5,
  BindingKind::Direct,
  ABI_5d2b7af1a1c5,
  super::layouts_018::Layout_71fb3e7ba5e3
);
impl Binding for Binding_5d2b7af1a1c5 {
  const SPEC: BindingSpec = SPEC_5d2b7af1a1c5;
}

pub struct Binding_44ac436e1715;
pub const ID_44ac436e1715: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MountListModule",
  "AddToUnseenMounts",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MountListModule.AddToUnseenMounts(System.UInt16)~System.Boolean"
);
pub const ABI_44ac436e1715: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x92, 0xd1, 0xad, 0x4d, 0xbd, 0x0b, 0x27, 0xb3, 0x23, 0x60, 0x7a, 0x9b, 0x33, 0xdb, 0xaa, 0x7a, 0xba, 0x09,
  0xe8, 0xe9, 0xd2, 0x4d, 0x3d, 0x52, 0xd2, 0x4f, 0xd6, 0x32, 0x22, 0x08, 0x63
]);
pub const SPEC_44ac436e1715: BindingSpec = BindingSpec::new(
  ID_44ac436e1715,
  BindingKind::Direct,
  ABI_44ac436e1715,
  super::layouts_018::Layout_71fb3e7ba5e3
);
impl Binding for Binding_44ac436e1715 {
  const SPEC: BindingSpec = SPEC_44ac436e1715;
}

pub struct Binding_4b8a71371420;
pub const ID_4b8a71371420: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MountListModule",
  "RemoveFromFavorites",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MountListModule.RemoveFromFavorites(System.UInt16)~System.Boolean"
);
pub const ABI_4b8a71371420: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xdf, 0x97, 0x35, 0xf3, 0xe8, 0xcb, 0x90, 0x5b, 0x4e, 0x5b, 0xc5, 0x85, 0x5d, 0xd0, 0x42, 0x39, 0x03, 0x40,
  0x99, 0x25, 0x18, 0x9c, 0x80, 0x76, 0xce, 0xc3, 0xf4, 0x0b, 0xa9, 0x42, 0x90
]);
pub const SPEC_4b8a71371420: BindingSpec = BindingSpec::new(
  ID_4b8a71371420,
  BindingKind::Direct,
  ABI_4b8a71371420,
  super::layouts_018::Layout_71fb3e7ba5e3
);
impl Binding for Binding_4b8a71371420 {
  const SPEC: BindingSpec = SPEC_4b8a71371420;
}

pub struct Binding_b3e687b2a711;
pub const ID_b3e687b2a711: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "MountListModule",
  "RemoveFromUnseenMounts",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.MountListModule.RemoveFromUnseenMounts(System.UInt16)~System.Boolean"
);
pub const ABI_b3e687b2a711: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0xfa, 0xfa, 0x31, 0xce, 0xe1, 0xd7, 0x5d, 0xb8, 0x61, 0x0c, 0xd6, 0x6d, 0x69, 0x43, 0x22, 0x0a, 0x3a, 0xeb,
  0xa5, 0xd2, 0xff, 0xcd, 0xe9, 0x23, 0x5a, 0x51, 0xff, 0x23, 0x6d, 0x7c, 0xe2
]);
pub const SPEC_b3e687b2a711: BindingSpec = BindingSpec::new(
  ID_b3e687b2a711,
  BindingKind::Direct,
  ABI_b3e687b2a711,
  super::layouts_018::Layout_71fb3e7ba5e3
);
impl Binding for Binding_b3e687b2a711 {
  const SPEC: BindingSpec = SPEC_b3e687b2a711;
}

pub struct Binding_ce39f94c75c1;
pub const ID_ce39f94c75c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "PronounModule",
  "ProcessString",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.PronounModule.ProcessString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean,System.Int32)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_ce39f94c75c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x14, 0x77, 0xbf, 0x24, 0x2e, 0x6b, 0xbd, 0x81, 0xa6, 0x5a, 0x4f, 0x8b, 0xf9, 0x1d, 0x66, 0x66, 0x0e, 0xbf,
  0x3b, 0xae, 0x3a, 0x8f, 0x4f, 0x74, 0x66, 0x0a, 0x21, 0x99, 0xb5, 0xe9, 0x64
]);
pub const SPEC_ce39f94c75c1: BindingSpec = BindingSpec::new(
  ID_ce39f94c75c1,
  BindingKind::Virtual,
  ABI_ce39f94c75c1,
  super::layouts_018::Layout_3ee1c0c79f2c
);
impl Binding for Binding_ce39f94c75c1 {
  const SPEC: BindingSpec = SPEC_ce39f94c75c1;
}

pub struct Binding_ff1cb78e894f;
pub const ID_ff1cb78e894f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "CreateGearsetInternal",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.CreateGearsetInternal(System.Int32)~System.Int32"
);
pub const ABI_ff1cb78e894f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x68, 0x8f, 0x97, 0xc4, 0xc6, 0x9e, 0xa1, 0x55, 0xfc, 0x90, 0x16, 0x92, 0xcd, 0xf0, 0xe4, 0xd5, 0x84, 0x5c,
  0x10, 0x3a, 0xf4, 0xf0, 0x26, 0x55, 0x25, 0xa1, 0x39, 0x2b, 0xdd, 0x22, 0xa7
]);
pub const SPEC_ff1cb78e894f: BindingSpec = BindingSpec::new(
  ID_ff1cb78e894f,
  BindingKind::Direct,
  ABI_ff1cb78e894f,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_ff1cb78e894f {
  const SPEC: BindingSpec = SPEC_ff1cb78e894f;
}

pub struct Binding_5ae73ba1a64b;
pub const ID_5ae73ba1a64b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "CreateGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.CreateGearset~System.Int32"
);
pub const ABI_5ae73ba1a64b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x57, 0x57, 0x56, 0xf6, 0xdf, 0x62, 0x4d, 0x38, 0x2d, 0x61, 0x27, 0xf8, 0x86, 0x4d, 0x47, 0xac, 0x08, 0x61,
  0x9a, 0x8d, 0x53, 0x00, 0x30, 0xf8, 0x2f, 0x6c, 0x20, 0x9b, 0x81, 0x16, 0x49
]);
pub const SPEC_5ae73ba1a64b: BindingSpec = BindingSpec::new(
  ID_5ae73ba1a64b,
  BindingKind::Direct,
  ABI_5ae73ba1a64b,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_5ae73ba1a64b {
  const SPEC: BindingSpec = SPEC_5ae73ba1a64b;
}

pub struct Binding_23f17b928a84;
pub const ID_23f17b928a84: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "DeleteGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.DeleteGearset(System.Int32)"
);
pub const ABI_23f17b928a84: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x42, 0xa2, 0x27, 0x87, 0xdd, 0xf6, 0xa3, 0x88, 0x1c, 0x15, 0x0e, 0x13, 0x16, 0xd9, 0xc7, 0x5d, 0x85, 0xb2,
  0xf4, 0x91, 0x20, 0xb4, 0x3e, 0x18, 0x20, 0xbf, 0xbc, 0x23, 0xac, 0x54, 0xad
]);
pub const SPEC_23f17b928a84: BindingSpec = BindingSpec::new(
  ID_23f17b928a84,
  BindingKind::Direct,
  ABI_23f17b928a84,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_23f17b928a84 {
  const SPEC: BindingSpec = SPEC_23f17b928a84;
}

pub struct Binding_59ff7d9265a2;
pub const ID_59ff7d9265a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "EquipGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.EquipGearset(System.Int32,System.Byte)~System.Int32"
);
pub const ABI_59ff7d9265a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xb5, 0x8b, 0x30, 0xf2, 0x11, 0x43, 0xb2, 0x8d, 0x8a, 0x03, 0x63, 0x3d, 0xee, 0x02, 0x44, 0xe1, 0xfb, 0x62,
  0x63, 0x46, 0x4d, 0xfa, 0x69, 0x36, 0x0b, 0xcb, 0xd0, 0x47, 0x10, 0x0b, 0xba
]);
pub const SPEC_59ff7d9265a2: BindingSpec = BindingSpec::new(
  ID_59ff7d9265a2,
  BindingKind::Direct,
  ABI_59ff7d9265a2,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_59ff7d9265a2 {
  const SPEC: BindingSpec = SPEC_59ff7d9265a2;
}

pub struct Binding_9db42a74320d;
pub const ID_9db42a74320d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "EquipGearsetInternal",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.EquipGearsetInternal(System.Int32,System.Byte)~System.Int32"
);
pub const ABI_9db42a74320d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0x53, 0x41, 0x6e, 0x5e, 0xb9, 0x0c, 0x6e, 0xab, 0x84, 0x1c, 0x7d, 0x3f, 0xe9, 0xd5, 0x85, 0x9f, 0x14, 0xbf,
  0xa9, 0x84, 0xf6, 0xdb, 0xfd, 0x2f, 0xf2, 0xc0, 0x38, 0x79, 0x72, 0x36, 0x6d
]);
pub const SPEC_9db42a74320d: BindingSpec = BindingSpec::new(
  ID_9db42a74320d,
  BindingKind::Direct,
  ABI_9db42a74320d,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_9db42a74320d {
  const SPEC: BindingSpec = SPEC_9db42a74320d;
}

pub struct Binding_de3c20bea24c;
pub const ID_de3c20bea24c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "FindGearsetIdByName",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.FindGearsetIdByName(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Int32"
);
pub const ABI_de3c20bea24c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x56, 0xa1, 0xff, 0xce, 0x2c, 0xe9, 0xbf, 0x0b, 0xd6, 0xf6, 0x02, 0xb7, 0x76, 0x2b, 0x91, 0x56, 0x72, 0x23,
  0xed, 0xb2, 0x47, 0x78, 0xd4, 0x9e, 0x91, 0x87, 0xed, 0x26, 0x17, 0x5d, 0x8d
]);
pub const SPEC_de3c20bea24c: BindingSpec = BindingSpec::new(
  ID_de3c20bea24c,
  BindingKind::Direct,
  ABI_de3c20bea24c,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_de3c20bea24c {
  const SPEC: BindingSpec = SPEC_de3c20bea24c;
}

pub struct Binding_2be3169f6c20;
pub const ID_2be3169f6c20: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "FirstEmptyGearsetSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.FirstEmptyGearsetSlot~System.Int32"
);
pub const ABI_2be3169f6c20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x80, 0x14, 0xf5, 0x23, 0x23, 0xc1, 0x80, 0x18, 0x29, 0xf5, 0x94, 0xd8, 0xc9, 0x99, 0xba, 0x9c, 0xa1, 0x12,
  0xd9, 0xfa, 0x5e, 0x82, 0x7b, 0x1b, 0x87, 0x45, 0x6c, 0xc2, 0xf2, 0x15, 0x3d
]);
pub const SPEC_2be3169f6c20: BindingSpec = BindingSpec::new(
  ID_2be3169f6c20,
  BindingKind::Direct,
  ABI_2be3169f6c20,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_2be3169f6c20 {
  const SPEC: BindingSpec = SPEC_2be3169f6c20;
}

pub struct Binding_8d681c28baec;
pub const ID_8d681c28baec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "GetBannerIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.GetBannerIndex(System.Byte)~System.SByte"
);
pub const ABI_8d681c28baec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x8a, 0x7d, 0x6a, 0xd9, 0x9b, 0x0d, 0x8b, 0x4a, 0x2e, 0xa6, 0x05, 0x7b, 0x31, 0x25, 0xe7, 0xf8, 0xed, 0x1f,
  0x43, 0x6a, 0xf9, 0x2e, 0x29, 0xa8, 0xcb, 0x12, 0x4a, 0x69, 0xc7, 0xec, 0xa0
]);
pub const SPEC_8d681c28baec: BindingSpec = BindingSpec::new(
  ID_8d681c28baec,
  BindingKind::Direct,
  ABI_8d681c28baec,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_8d681c28baec {
  const SPEC: BindingSpec = SPEC_8d681c28baec;
}

pub struct Binding_a5b264a89819;
pub const ID_a5b264a89819: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "GetClassJobIconForGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.GetClassJobIconForGearset(System.Int32)~System.Int32"
);
pub const ABI_a5b264a89819: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0x2b, 0x3b, 0x2e, 0x34, 0x1c, 0x6f, 0xa2, 0xc3, 0x46, 0x35, 0xda, 0xe4, 0xd0, 0xbe, 0xc4, 0xda, 0x14, 0x25,
  0x97, 0x4c, 0xdd, 0xd6, 0x66, 0x0b, 0x12, 0x2a, 0xf9, 0x26, 0x57, 0xbc, 0x7a
]);
pub const SPEC_a5b264a89819: BindingSpec = BindingSpec::new(
  ID_a5b264a89819,
  BindingKind::Direct,
  ABI_a5b264a89819,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_a5b264a89819 {
  const SPEC: BindingSpec = SPEC_a5b264a89819;
}

pub struct Binding_f76be1466733;
pub const ID_f76be1466733: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "GetGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.GetGearset(System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.GearsetEntry*"
);
pub const ABI_f76be1466733: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0xe7, 0x2a, 0x4a, 0x9a, 0xff, 0xc9, 0x2e, 0x8b, 0xb0, 0xa8, 0x79, 0x88, 0xba, 0xcc, 0x75, 0x13, 0x97, 0x79,
  0x62, 0x6e, 0xd0, 0x26, 0x38, 0x55, 0x62, 0xb5, 0x63, 0xb3, 0x5a, 0x28, 0x6e
]);
pub const SPEC_f76be1466733: BindingSpec = BindingSpec::new(
  ID_f76be1466733,
  BindingKind::Direct,
  ABI_f76be1466733,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_f76be1466733 {
  const SPEC: BindingSpec = SPEC_f76be1466733;
}

pub struct Binding_54045130af26;
pub const ID_54045130af26: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "HasLinkedBanner",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.HasLinkedBanner(System.Byte)~System.Boolean"
);
pub const ABI_54045130af26: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xa7, 0xf2, 0x8c, 0x9b, 0x61, 0xd3, 0xf1, 0x39, 0x48, 0x17, 0x68, 0x37, 0xd4, 0xec, 0x90, 0x17, 0xd3, 0x07,
  0xe1, 0xac, 0x85, 0x53, 0xdc, 0x5a, 0x99, 0xb2, 0xa9, 0xc3, 0xd9, 0x2b, 0x4b
]);
pub const SPEC_54045130af26: BindingSpec = BindingSpec::new(
  ID_54045130af26,
  BindingKind::Direct,
  ABI_54045130af26,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_54045130af26 {
  const SPEC: BindingSpec = SPEC_54045130af26;
}

pub struct Binding_8faea9069a50;
pub const ID_8faea9069a50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "HasLinkedBannerByEnabledIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.HasLinkedBannerByEnabledIndex(System.Byte)~System.Boolean"
);
pub const ABI_8faea9069a50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xa9, 0x54, 0xb2, 0xcf, 0xaa, 0x97, 0xf5, 0xc2, 0x5d, 0x2d, 0x21, 0x59, 0x74, 0xcc, 0x40, 0xad, 0x11, 0xe1,
  0x99, 0x12, 0x1a, 0xb6, 0x7a, 0xc0, 0x90, 0x6c, 0x7e, 0x29, 0xc1, 0xe1, 0x25
]);
pub const SPEC_8faea9069a50: BindingSpec = BindingSpec::new(
  ID_8faea9069a50,
  BindingKind::Direct,
  ABI_8faea9069a50,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_8faea9069a50 {
  const SPEC: BindingSpec = SPEC_8faea9069a50;
}

pub struct Binding_b46eba975115;
pub const ID_b46eba975115: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "HasLinkedGlamourPlate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.HasLinkedGlamourPlate(System.Int32)~System.Boolean"
);
pub const ABI_b46eba975115: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xba, 0x22, 0x04, 0x1a, 0xa7, 0x02, 0x33, 0xc4, 0x58, 0x63, 0xf5, 0x3f, 0xf8, 0xed, 0x80, 0xf9, 0x9c, 0xa4,
  0xa5, 0x18, 0xa1, 0xaa, 0x1e, 0xbf, 0xea, 0x18, 0x08, 0x8c, 0xd2, 0x53, 0xe3
]);
pub const SPEC_b46eba975115: BindingSpec = BindingSpec::new(
  ID_b46eba975115,
  BindingKind::Direct,
  ABI_b46eba975115,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_b46eba975115 {
  const SPEC: BindingSpec = SPEC_b46eba975115;
}

pub struct Binding_ae8815230770;
pub const ID_ae8815230770: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "IsItemRegisteredToGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.IsItemRegisteredToGearset(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.Void*,System.Int32)~System.Boolean"
);
pub const ABI_ae8815230770: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0xd4, 0x83, 0xf6, 0xb5, 0xbe, 0xe8, 0x00, 0x03, 0xf6, 0x76, 0xb7, 0xc2, 0xa3, 0x5a, 0x18, 0xb7, 0x6c, 0xd3,
  0x6e, 0xc9, 0xd7, 0x9b, 0xe4, 0x24, 0x52, 0x35, 0xe1, 0x7f, 0xbb, 0xb9, 0x39
]);
pub const SPEC_ae8815230770: BindingSpec = BindingSpec::new(
  ID_ae8815230770,
  BindingKind::Direct,
  ABI_ae8815230770,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_ae8815230770 {
  const SPEC: BindingSpec = SPEC_ae8815230770;
}

pub struct Binding_6d3a5ed68941;
pub const ID_6d3a5ed68941: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "IsValidGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.IsValidGearset(System.Int32)~System.Boolean"
);
pub const ABI_6d3a5ed68941: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0xb8, 0x42, 0x66, 0xb7, 0x91, 0xbd, 0x2a, 0x76, 0x0c, 0x63, 0x0f, 0xe5, 0x9d, 0xc4, 0xf3, 0x8d, 0x1a, 0x42,
  0x56, 0x9f, 0x9d, 0xa9, 0x6b, 0xda, 0x19, 0xaa, 0xe2, 0xbc, 0x04, 0xed, 0xa4
]);
pub const SPEC_6d3a5ed68941: BindingSpec = BindingSpec::new(
  ID_6d3a5ed68941,
  BindingKind::Direct,
  ABI_6d3a5ed68941,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_6d3a5ed68941 {
  const SPEC: BindingSpec = SPEC_6d3a5ed68941;
}

pub struct Binding_95737d89bed5;
pub const ID_95737d89bed5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "LinkGlamourPlate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.LinkGlamourPlate(System.Int32,System.Byte)"
);
pub const ABI_95737d89bed5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x44, 0xdc, 0x47, 0x29, 0xd1, 0x2a, 0x24, 0x03, 0x83, 0xdb, 0x40, 0x5d, 0x5a, 0x5b, 0xf5, 0xf2, 0x90, 0x56,
  0x07, 0x8a, 0x0a, 0x58, 0x61, 0xa6, 0x1f, 0x6d, 0xd4, 0x5a, 0xda, 0xf1, 0xf1
]);
pub const SPEC_95737d89bed5: BindingSpec = BindingSpec::new(
  ID_95737d89bed5,
  BindingKind::Direct,
  ABI_95737d89bed5,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_95737d89bed5 {
  const SPEC: BindingSpec = SPEC_95737d89bed5;
}

pub struct Binding_7c36611ded73;
pub const ID_7c36611ded73: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "ReassignGearsetId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.ReassignGearsetId(System.Int32,System.Int32)~System.Int32"
);
pub const ABI_7c36611ded73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0xff, 0x30, 0x51, 0xae, 0xf0, 0x89, 0xbb, 0x57, 0x2e, 0x26, 0xd5, 0xfe, 0x9e, 0x6a, 0x92, 0x80, 0x3b, 0x68,
  0xbf, 0xf5, 0x03, 0xdb, 0x92, 0x61, 0x52, 0x8f, 0x12, 0x99, 0x1f, 0x04, 0x5e
]);
pub const SPEC_7c36611ded73: BindingSpec = BindingSpec::new(
  ID_7c36611ded73,
  BindingKind::Direct,
  ABI_7c36611ded73,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_7c36611ded73 {
  const SPEC: BindingSpec = SPEC_7c36611ded73;
}

pub struct Binding_3db40aab2fdf;
pub const ID_3db40aab2fdf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "RenameGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.RenameGearset(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_3db40aab2fdf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x66, 0x3c, 0x4b, 0x87, 0xd0, 0xe5, 0x10, 0x2c, 0xa5, 0x99, 0xcf, 0x98, 0xa7, 0xc2, 0x8f, 0x7d, 0x48, 0x8a,
  0x24, 0xae, 0x94, 0xce, 0x08, 0x11, 0x63, 0xc8, 0x65, 0xea, 0xe4, 0xb9, 0x78
]);
pub const SPEC_3db40aab2fdf: BindingSpec = BindingSpec::new(
  ID_3db40aab2fdf,
  BindingKind::Direct,
  ABI_3db40aab2fdf,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_3db40aab2fdf {
  const SPEC: BindingSpec = SPEC_3db40aab2fdf;
}

pub struct Binding_f78184896428;
pub const ID_f78184896428: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "ResolveIdFromEnabledIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.ResolveIdFromEnabledIndex(System.Byte)~System.Int32"
);
pub const ABI_f78184896428: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0xc5, 0x15, 0x8e, 0x7b, 0x76, 0x9a, 0xb9, 0x96, 0x50, 0x50, 0x13, 0x88, 0x36, 0xc3, 0x53, 0xe1, 0xd8, 0x67,
  0x0d, 0xbe, 0x56, 0x06, 0x5d, 0x7a, 0x35, 0x8f, 0x15, 0xe4, 0xa7, 0x70, 0x39
]);
pub const SPEC_f78184896428: BindingSpec = BindingSpec::new(
  ID_f78184896428,
  BindingKind::Direct,
  ABI_f78184896428,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_f78184896428 {
  const SPEC: BindingSpec = SPEC_f78184896428;
}

pub struct Binding_e1cf34b83953;
pub const ID_e1cf34b83953: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "SetBannerIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.SetBannerIndex(System.Byte,System.SByte)"
);
pub const ABI_e1cf34b83953: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x5e, 0xcd, 0xc6, 0x6f, 0xe1, 0x97, 0x56, 0xde, 0xad, 0xa3, 0xea, 0xef, 0x63, 0xd2, 0xc0, 0x2f, 0xee, 0x94,
  0x52, 0xdb, 0x97, 0x27, 0x5a, 0xba, 0x10, 0x42, 0xf6, 0xd8, 0xd8, 0xa8, 0x84
]);
pub const SPEC_e1cf34b83953: BindingSpec = BindingSpec::new(
  ID_e1cf34b83953,
  BindingKind::Direct,
  ABI_e1cf34b83953,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_e1cf34b83953 {
  const SPEC: BindingSpec = SPEC_e1cf34b83953;
}

pub struct Binding_1c6def721400;
pub const ID_1c6def721400: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureGearsetModule",
  "UpdateGearset",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureGearsetModule.UpdateGearset(System.Int32)~System.Int32"
);
pub const ABI_1c6def721400: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xe5, 0x21, 0x54, 0xd3, 0x2a, 0x2e, 0x1f, 0xe1, 0x70, 0x1a, 0x85, 0xa2, 0xec, 0x9d, 0xd8, 0xb7, 0xae, 0xb7,
  0x41, 0x79, 0x8a, 0x6e, 0xe7, 0x0c, 0x80, 0x83, 0xbd, 0x42, 0xa6, 0x62, 0x8a
]);
pub const SPEC_1c6def721400: BindingSpec = BindingSpec::new(
  ID_1c6def721400,
  BindingKind::Direct,
  ABI_1c6def721400,
  super::layouts_018::Layout_415bef62aeba
);
impl Binding for Binding_1c6def721400 {
  const SPEC: BindingSpec = SPEC_1c6def721400;
}

pub struct Binding_31b4fb14b095;
pub const ID_31b4fb14b095: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ClearCallback",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback*"
);
pub const ABI_31b4fb14b095: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xab, 0x2e, 0x39, 0x8d, 0xa7, 0xea, 0x0f, 0x39, 0x0a, 0x06, 0xb8, 0xc8, 0x84, 0x0b, 0xff, 0xc2, 0x55, 0x9e,
  0x79, 0x0f, 0x61, 0x9a, 0xcc, 0xcd, 0x37, 0x0a, 0xbb, 0xb6, 0xba, 0x87, 0xe1
]);
pub const SPEC_31b4fb14b095: BindingSpec = BindingSpec::new(
  ID_31b4fb14b095,
  BindingKind::Virtual,
  ABI_31b4fb14b095,
  super::layouts_018::Layout_da745bc55106
);
impl Binding for Binding_31b4fb14b095 {
  const SPEC: BindingSpec = SPEC_31b4fb14b095;
}

pub struct Binding_38a33f7263d1;
pub const ID_38a33f7263d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ClearCallback",
  "ResetAllHotbars",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback.ResetAllHotbars(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule*)~System.Boolean"
);
pub const ABI_38a33f7263d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0xa2, 0xad, 0x2a, 0x56, 0x8f, 0x63, 0xd6, 0x97, 0xdd, 0x3e, 0x08, 0xc3, 0xa6, 0x08, 0xcd, 0x33, 0xe9, 0x8d,
  0x39, 0x4a, 0x44, 0xb7, 0x01, 0x9a, 0x56, 0x4e, 0x86, 0xe8, 0x93, 0xa9, 0x0e
]);
pub const SPEC_38a33f7263d1: BindingSpec = BindingSpec::new(
  ID_38a33f7263d1,
  BindingKind::Virtual,
  ABI_38a33f7263d1,
  super::layouts_018::Layout_da745bc55106
);
impl Binding for Binding_38a33f7263d1 {
  const SPEC: BindingSpec = SPEC_38a33f7263d1;
}

pub struct Binding_54fbb8aec2de;
pub const ID_54fbb8aec2de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ClearCallback",
  "ResetPvEHotbarsForClass",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback.ResetPvEHotbarsForClass(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule*,System.UInt32)~System.Boolean"
);
pub const ABI_54fbb8aec2de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0xef, 0x9d, 0xcc, 0x0e, 0x39, 0x9e, 0xfa, 0x42, 0xee, 0x70, 0xe5, 0x0d, 0x23, 0x1a, 0x5e, 0x36, 0xfa, 0xbb,
  0x9e, 0x6f, 0xfb, 0x5b, 0xbf, 0x35, 0x9e, 0x3a, 0xaa, 0x2e, 0x19, 0x08, 0xc9
]);
pub const SPEC_54fbb8aec2de: BindingSpec = BindingSpec::new(
  ID_54fbb8aec2de,
  BindingKind::Virtual,
  ABI_54fbb8aec2de,
  super::layouts_018::Layout_da745bc55106
);
impl Binding for Binding_54fbb8aec2de {
  const SPEC: BindingSpec = SPEC_54fbb8aec2de;
}

pub struct Binding_01cae68b2088;
pub const ID_01cae68b2088: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "ClearCallback",
  "ResetPvPHotbarsForClass",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.ClearCallback.ResetPvPHotbarsForClass(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule*,System.UInt32)~System.Byte"
);
pub const ABI_01cae68b2088: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8e, 0xbe, 0x9b, 0xbe, 0x98, 0x21, 0x94, 0x8e, 0xe3, 0x0b, 0x40, 0x0e, 0x59, 0x07, 0x28, 0x6c, 0xc2, 0x6d, 0xf6,
  0x4e, 0x6a, 0x3f, 0x43, 0xb1, 0x11, 0x7e, 0xe7, 0x91, 0x4a, 0xc9, 0x5b, 0x84
]);
pub const SPEC_01cae68b2088: BindingSpec = BindingSpec::new(
  ID_01cae68b2088,
  BindingKind::Virtual,
  ABI_01cae68b2088,
  super::layouts_018::Layout_da745bc55106
);
impl Binding for Binding_01cae68b2088 {
  const SPEC: BindingSpec = SPEC_01cae68b2088;
}

pub struct Binding_193c14a44162;
pub const ID_193c14a44162: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.Clear"
);
pub const ABI_193c14a44162: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x8c, 0x59, 0x61, 0x1a, 0xb3, 0xad, 0xea, 0xe5, 0xdb, 0x7e, 0x06, 0x0c, 0xca, 0xf6, 0xe4, 0xb5, 0x2e, 0xd1,
  0x8a, 0x6a, 0xd5, 0x26, 0x57, 0xf0, 0xc8, 0x2e, 0xff, 0x62, 0xa9, 0x7d, 0x0e
]);
pub const SPEC_193c14a44162: BindingSpec = BindingSpec::new(
  ID_193c14a44162,
  BindingKind::Direct,
  ABI_193c14a44162,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_193c14a44162 {
  const SPEC: BindingSpec = SPEC_193c14a44162;
}

pub struct Binding_64f4490954db;
pub const ID_64f4490954db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "GetApparentIconRecastCharges",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.GetApparentIconRecastCharges~System.UInt32"
);
pub const ABI_64f4490954db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0xda, 0x9c, 0xc3, 0x02, 0x14, 0x9d, 0x47, 0xa2, 0x93, 0x73, 0xe5, 0x9d, 0x9b, 0xd9, 0x4d, 0x5c, 0x9c, 0xe1,
  0x04, 0xa6, 0xcf, 0x58, 0xa6, 0x57, 0xd4, 0x95, 0x58, 0x8e, 0xf3, 0x16, 0xc0
]);
pub const SPEC_64f4490954db: BindingSpec = BindingSpec::new(
  ID_64f4490954db,
  BindingKind::Direct,
  ABI_64f4490954db,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_64f4490954db {
  const SPEC: BindingSpec = SPEC_64f4490954db;
}

pub struct Binding_5d9de4f96311;
pub const ID_5d9de4f96311: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "GetSlotActionCooldownPercentage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.GetSlotActionCooldownPercentage(System.Int32*,System.Int32)~System.Int32"
);
pub const ABI_5d9de4f96311: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0xf9, 0xa3, 0xd9, 0xe4, 0x73, 0x3b, 0x69, 0x81, 0xd3, 0xc7, 0x67, 0xcb, 0xba, 0xc4, 0x83, 0x9d, 0xed, 0xc8,
  0x6a, 0x16, 0x07, 0xa3, 0x1a, 0xd5, 0x64, 0x28, 0x3b, 0xe1, 0x7b, 0x31, 0x1a
]);
pub const SPEC_5d9de4f96311: BindingSpec = BindingSpec::new(
  ID_5d9de4f96311,
  BindingKind::Direct,
  ABI_5d9de4f96311,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_5d9de4f96311 {
  const SPEC: BindingSpec = SPEC_5d9de4f96311;
}

pub struct Binding_5a0ac9f0f7ea;
pub const ID_5a0ac9f0f7ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.Initialize~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot*"
);
pub const ABI_5a0ac9f0f7ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x7f, 0x86, 0x63, 0xfe, 0xf9, 0x63, 0xf2, 0xf3, 0xd4, 0x23, 0xc9, 0x20, 0xa5, 0x73, 0x6e, 0xc9, 0xcb, 0xec,
  0x0b, 0xca, 0xa6, 0x6a, 0x71, 0xa9, 0x68, 0xa3, 0x47, 0x2c, 0xf2, 0xf9, 0x4b
]);
pub const SPEC_5a0ac9f0f7ea: BindingSpec = BindingSpec::new(
  ID_5a0ac9f0f7ea,
  BindingKind::Direct,
  ABI_5a0ac9f0f7ea,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_5a0ac9f0f7ea {
  const SPEC: BindingSpec = SPEC_5a0ac9f0f7ea;
}

pub struct Binding_9328766bfc64;
pub const ID_9328766bfc64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "IsSlotActionTargetInRange",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.IsSlotActionTargetInRange~System.Boolean"
);
pub const ABI_9328766bfc64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xe8, 0x8b, 0x0f, 0x2f, 0xb1, 0x51, 0xa8, 0x26, 0x62, 0x9e, 0x62, 0x1f, 0x5e, 0x22, 0x11, 0xf5, 0x3c, 0xc1,
  0x49, 0xc4, 0xd5, 0xf1, 0x0b, 0xe3, 0x39, 0xd5, 0x54, 0x1a, 0xd8, 0x11, 0x15
]);
pub const SPEC_9328766bfc64: BindingSpec = BindingSpec::new(
  ID_9328766bfc64,
  BindingKind::Direct,
  ABI_9328766bfc64,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_9328766bfc64 {
  const SPEC: BindingSpec = SPEC_9328766bfc64;
}

pub struct Binding_fc08a86745e7;
pub const ID_fc08a86745e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "LoadCostDataForSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.LoadCostDataForSlot(System.Boolean)~System.Boolean"
);
pub const ABI_fc08a86745e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0x81, 0xf0, 0x44, 0xc4, 0xa7, 0x9f, 0x57, 0xa4, 0xce, 0x9c, 0x18, 0x9b, 0x61, 0xe4, 0xbd, 0xa9, 0x01, 0x4f,
  0x49, 0xb9, 0xe6, 0xcd, 0x75, 0x3c, 0x32, 0xd0, 0x46, 0xe1, 0x07, 0x3a, 0x36
]);
pub const SPEC_fc08a86745e7: BindingSpec = BindingSpec::new(
  ID_fc08a86745e7,
  BindingKind::Direct,
  ABI_fc08a86745e7,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_fc08a86745e7 {
  const SPEC: BindingSpec = SPEC_fc08a86745e7;
}

pub struct Binding_ddd334532afe;
pub const ID_ddd334532afe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarSlot",
  "LoadIconId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarSlot.LoadIconId~System.Boolean"
);
pub const ABI_ddd334532afe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x4b, 0xeb, 0x3a, 0x5c, 0xcd, 0x41, 0xb8, 0x05, 0xed, 0xea, 0xc2, 0x0a, 0x03, 0x8e, 0x1b, 0xb2, 0x0a, 0x54,
  0x63, 0x40, 0xe4, 0x7d, 0xc3, 0x88, 0xcd, 0x0f, 0x8b, 0x16, 0x34, 0x65, 0xe5
]);
pub const SPEC_ddd334532afe: BindingSpec = BindingSpec::new(
  ID_ddd334532afe,
  BindingKind::Direct,
  ABI_ddd334532afe,
  super::layouts_018::Layout_e041123bf056
);
impl Binding for Binding_ddd334532afe {
  const SPEC: BindingSpec = SPEC_ddd334532afe;
}

pub struct Binding_a89feaa47fbd;
pub const ID_a89feaa47fbd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "HotbarUIIntermediate",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarUIIntermediate.Ctor~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureHotbarModule.HotbarUIIntermediate*"
);
pub const ABI_a89feaa47fbd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0xa6, 0x6e, 0x8a, 0xc9, 0x99, 0x63, 0x6e, 0xa0, 0x45, 0xf5, 0x20, 0xb7, 0xf6, 0x90, 0x64, 0x12, 0xa0, 0x1c,
  0xcb, 0x1c, 0xa1, 0x4e, 0x53, 0xc8, 0x21, 0xc8, 0xc9, 0xe4, 0xad, 0xaa, 0xba
]);
pub const SPEC_a89feaa47fbd: BindingSpec = BindingSpec::new(
  ID_a89feaa47fbd,
  BindingKind::Direct,
  ABI_a89feaa47fbd,
  super::layouts_018::Layout_164d3f8f76ad
);
impl Binding for Binding_a89feaa47fbd {
  const SPEC: BindingSpec = SPEC_a89feaa47fbd;
}

pub struct Binding_56a126df601f;
pub const ID_56a126df601f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "Macro",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro.Clear"
);
pub const ABI_56a126df601f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x30, 0x82, 0x14, 0x3d, 0x6d, 0x11, 0xad, 0x76, 0xe5, 0x2d, 0xe4, 0xa8, 0xd3, 0x1f, 0xfa, 0x9e, 0xec, 0xfe,
  0x4e, 0xce, 0xb1, 0x6d, 0xa1, 0x94, 0x24, 0xb8, 0xbc, 0x53, 0x42, 0x9b, 0xe8
]);
pub const SPEC_56a126df601f: BindingSpec = BindingSpec::new(
  ID_56a126df601f,
  BindingKind::Direct,
  ABI_56a126df601f,
  super::layouts_019::Layout_78ce438aba95
);
impl Binding for Binding_56a126df601f {
  const SPEC: BindingSpec = SPEC_56a126df601f;
}

pub struct Binding_ebac38a805bc;
pub const ID_ebac38a805bc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "Macro",
  "Copy",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro.Copy(FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro*)~FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro*"
);
pub const ABI_ebac38a805bc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9e, 0xaf, 0x42, 0x06, 0x34, 0x6e, 0x93, 0x2b, 0xe0, 0xb7, 0x21, 0x50, 0x49, 0xcd, 0xa9, 0x48, 0xc8, 0xfc, 0x2d,
  0x4d, 0xa8, 0xea, 0x27, 0xa3, 0x13, 0x79, 0x5b, 0xcd, 0xea, 0xb5, 0xde, 0xa4
]);
pub const SPEC_ebac38a805bc: BindingSpec = BindingSpec::new(
  ID_ebac38a805bc,
  BindingKind::Direct,
  ABI_ebac38a805bc,
  super::layouts_019::Layout_78ce438aba95
);
impl Binding for Binding_ebac38a805bc {
  const SPEC: BindingSpec = SPEC_ebac38a805bc;
}

pub struct Binding_d247150d7330;
pub const ID_d247150d7330: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "Macro",
  "IsNotEmpty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro.IsNotEmpty~System.Boolean"
);
pub const ABI_d247150d7330: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xf2, 0xdd, 0xf1, 0x91, 0xf2, 0x5c, 0xa1, 0xc8, 0x04, 0xfc, 0x43, 0x11, 0xd3, 0x15, 0x36, 0xb6, 0x5b, 0x55,
  0x93, 0x8f, 0xf5, 0xa8, 0x68, 0xcf, 0x7f, 0xb5, 0xf4, 0x8a, 0xc5, 0xc9, 0x59
]);
pub const SPEC_d247150d7330: BindingSpec = BindingSpec::new(
  ID_d247150d7330,
  BindingKind::Direct,
  ABI_d247150d7330,
  super::layouts_019::Layout_78ce438aba95
);
impl Binding for Binding_d247150d7330 {
  const SPEC: BindingSpec = SPEC_d247150d7330;
}

pub struct Binding_1b05587c64f2;
pub const ID_1b05587c64f2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "Macro",
  "SetIcon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureMacroModule.Macro.SetIcon(System.UInt32)"
);
pub const ABI_1b05587c64f2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x22, 0xe1, 0xdc, 0x2b, 0xee, 0xfa, 0xce, 0x2c, 0x6d, 0xbe, 0xf3, 0x74, 0x1f, 0x64, 0x6d, 0x68, 0x90, 0x38,
  0xeb, 0xa3, 0xef, 0x99, 0x43, 0x40, 0xa1, 0x64, 0x7a, 0x60, 0x3f, 0x0a, 0x25
]);
pub const SPEC_1b05587c64f2: BindingSpec = BindingSpec::new(
  ID_1b05587c64f2,
  BindingKind::Direct,
  ABI_1b05587c64f2,
  super::layouts_019::Layout_78ce438aba95
);
impl Binding for Binding_1b05587c64f2 {
  const SPEC: BindingSpec = SPEC_1b05587c64f2;
}

pub struct Binding_c7b468176226;
pub const ID_c7b468176226: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureTextModule",
  "CreateSheetLink",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule.CreateSheetLink(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Int32)"
);
pub const ABI_c7b468176226: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x0d, 0x58, 0xc1, 0x90, 0xaf, 0xa8, 0x9a, 0x2b, 0x36, 0x04, 0x5d, 0x5a, 0x2a, 0xbf, 0xdc, 0x0f, 0xf8, 0x77,
  0x55, 0xe3, 0xc1, 0x2f, 0x49, 0xfa, 0x86, 0x27, 0x04, 0x43, 0xf8, 0x9d, 0xce
]);
pub const SPEC_c7b468176226: BindingSpec = BindingSpec::new(
  ID_c7b468176226,
  BindingKind::Direct,
  ABI_c7b468176226,
  super::layouts_019::Layout_6d1b024c2aeb
);
impl Binding for Binding_c7b468176226 {
  const SPEC: BindingSpec = SPEC_c7b468176226;
}

pub struct Binding_70d531b28522;
pub const ID_70d531b28522: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureTextModule",
  "SetGlobalTempEntity1Utf8",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule.SetGlobalTempEntity1Utf8(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.UInt32)"
);
pub const ABI_70d531b28522: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x37, 0x03, 0x53, 0x96, 0x30, 0x92, 0xa6, 0x0c, 0xf1, 0xdf, 0x16, 0x68, 0x14, 0xeb, 0x65, 0x1b, 0x76, 0xf2, 0x87,
  0xd4, 0x3a, 0x1a, 0xe7, 0xc1, 0xe5, 0x93, 0xd2, 0xef, 0x83, 0x05, 0x7b, 0xd0
]);
pub const SPEC_70d531b28522: BindingSpec = BindingSpec::new(
  ID_70d531b28522,
  BindingKind::Direct,
  ABI_70d531b28522,
  super::layouts_019::Layout_6d1b024c2aeb
);
impl Binding for Binding_70d531b28522 {
  const SPEC: BindingSpec = SPEC_70d531b28522;
}

pub struct Binding_8b6161018824;
pub const ID_8b6161018824: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureTextModule",
  "SetGlobalTempEntity2Utf8",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureTextModule.SetGlobalTempEntity2Utf8(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.UInt32)"
);
pub const ABI_8b6161018824: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0x88, 0x66, 0x08, 0x50, 0xa0, 0x1a, 0xeb, 0x4d, 0x20, 0xaa, 0x36, 0x0d, 0xac, 0xa2, 0x69, 0xda, 0x8b, 0x3c,
  0xc5, 0x30, 0x18, 0x9b, 0x75, 0x88, 0xfc, 0x88, 0x8a, 0x4a, 0x49, 0xa6, 0x2b
]);
pub const SPEC_8b6161018824: BindingSpec = BindingSpec::new(
  ID_8b6161018824,
  BindingKind::Direct,
  ABI_8b6161018824,
  super::layouts_019::Layout_6d1b024c2aeb
);
impl Binding for Binding_8b6161018824 {
  const SPEC: BindingSpec = SPEC_8b6161018824;
}
