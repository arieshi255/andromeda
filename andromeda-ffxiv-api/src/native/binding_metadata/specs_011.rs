#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_664899c954a6;
pub const ID_664899c954a6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SavedAppearanceManager",
  "IsSlotCreated",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SavedAppearanceManager.IsSlotCreated(System.Byte)~System.Boolean"
);
pub const ABI_664899c954a6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xf9, 0x19, 0xc0, 0x20, 0x89, 0x47, 0x67, 0x04, 0xe3, 0xb6, 0xc4, 0xa9, 0x04, 0xbe, 0x51, 0x2f, 0x08, 0xb7,
  0x71, 0x44, 0x6f, 0x08, 0x29, 0x38, 0x3c, 0x0f, 0x7c, 0x99, 0x39, 0xb0, 0x95
]);
pub const SPEC_664899c954a6: BindingSpec = BindingSpec::new(
  ID_664899c954a6,
  BindingKind::Virtual,
  ABI_664899c954a6,
  super::layouts_004::Layout_5a396a35a279
);
impl Binding for Binding_664899c954a6 {
  const SPEC: BindingSpec = SPEC_664899c954a6;
}

pub struct Binding_8a32f77f9e88;
pub const ID_8a32f77f9e88: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface.Dtor~FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface*"
);
pub const ABI_8a32f77f9e88: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xf4, 0x78, 0xbd, 0x30, 0x07, 0x49, 0xd9, 0xdf, 0xe6, 0x8c, 0x32, 0x84, 0x6f, 0x86, 0xf2, 0xb5, 0xe3, 0x02,
  0xdf, 0x02, 0xca, 0xe1, 0xab, 0xa2, 0x55, 0x9c, 0x0b, 0x64, 0x89, 0x68, 0x8f
]);
pub const SPEC_8a32f77f9e88: BindingSpec = BindingSpec::new(
  ID_8a32f77f9e88,
  BindingKind::Virtual,
  ABI_8a32f77f9e88,
  super::layouts_004::Layout_1fa595fb9c59
);
impl Binding for Binding_8a32f77f9e88 {
  const SPEC: BindingSpec = SPEC_8a32f77f9e88;
}

pub struct Binding_803278b7c004;
pub const ID_803278b7c004: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackInterface",
  "OnReceivePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface.OnReceivePacket(System.Int32,System.Void*,System.UIntPtr)"
);
pub const ABI_803278b7c004: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xba, 0x3f, 0x67, 0xd7, 0x7e, 0x2b, 0xa3, 0xb7, 0x03, 0xe6, 0x8b, 0x85, 0xd9, 0xf5, 0x26, 0x54, 0xf5, 0x76,
  0x90, 0xa0, 0xf4, 0x4a, 0xdf, 0x94, 0x9a, 0xe8, 0xbb, 0xae, 0x5a, 0x11, 0x24
]);
pub const SPEC_803278b7c004: BindingSpec = BindingSpec::new(
  ID_803278b7c004,
  BindingKind::Virtual,
  ABI_803278b7c004,
  super::layouts_004::Layout_1fa595fb9c59
);
impl Binding for Binding_803278b7c004 {
  const SPEC: BindingSpec = SPEC_803278b7c004;
}

pub struct Binding_943cacb9f0b8;
pub const ID_943cacb9f0b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackManager*"
);
pub const ABI_943cacb9f0b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x74, 0x9a, 0x67, 0xb1, 0x08, 0x03, 0x30, 0x68, 0xcf, 0xf6, 0x61, 0x63, 0xa5, 0xfb, 0x89, 0x80, 0x6a, 0x5b,
  0x25, 0xfe, 0x18, 0x72, 0xce, 0x17, 0x91, 0x77, 0xd3, 0xbd, 0x6c, 0x53, 0x07
]);
pub const SPEC_943cacb9f0b8: BindingSpec = BindingSpec::new(
  ID_943cacb9f0b8,
  BindingKind::Static,
  ABI_943cacb9f0b8,
  super::layouts_004::Layout_052241c7de3c
);
impl Binding for Binding_943cacb9f0b8 {
  const SPEC: BindingSpec = SPEC_943cacb9f0b8;
}

pub struct Binding_b3855e0c511d;
pub const ID_b3855e0c511d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackManager",
  "ProcessPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackManager.ProcessPacket(System.Int32,System.Int32,System.Void*,System.UIntPtr)"
);
pub const ABI_b3855e0c511d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x7c, 0x4b, 0x75, 0xaf, 0x5b, 0x23, 0x60, 0xdd, 0x40, 0xf2, 0xcc, 0x48, 0xb1, 0xc4, 0xfe, 0xa3, 0xeb, 0x83,
  0x3d, 0x05, 0x30, 0x0c, 0x92, 0xc9, 0x36, 0x54, 0xfd, 0x41, 0x3e, 0x3b, 0xc7
]);
pub const SPEC_b3855e0c511d: BindingSpec = BindingSpec::new(
  ID_b3855e0c511d,
  BindingKind::Direct,
  ABI_b3855e0c511d,
  super::layouts_004::Layout_052241c7de3c
);
impl Binding for Binding_b3855e0c511d {
  const SPEC: BindingSpec = SPEC_b3855e0c511d;
}

pub struct Binding_ef82bdf399ba;
pub const ID_ef82bdf399ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackManager",
  "Request",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackManager.Request(FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface*,System.Int32,System.Int32*,System.UIntPtr)~System.Boolean"
);
pub const ABI_ef82bdf399ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x19, 0xe4, 0x26, 0x68, 0xfb, 0x25, 0xf7, 0x66, 0x72, 0x57, 0xb6, 0x14, 0x86, 0x9b, 0xa0, 0x44, 0x54, 0x85,
  0xef, 0xe8, 0xa3, 0x46, 0x32, 0x7c, 0x20, 0x8e, 0x7e, 0xea, 0xac, 0x24, 0x74
]);
pub const SPEC_ef82bdf399ba: BindingSpec = BindingSpec::new(
  ID_ef82bdf399ba,
  BindingKind::Direct,
  ABI_ef82bdf399ba,
  super::layouts_004::Layout_052241c7de3c
);
impl Binding for Binding_ef82bdf399ba {
  const SPEC: BindingSpec = SPEC_ef82bdf399ba;
}

pub struct Binding_4e5950536459;
pub const ID_4e5950536459: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ServerRequestCallbackManager",
  "RequestSimple",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackManager.RequestSimple(FFXIVClientStructs.FFXIV.Client.Game.ServerRequestCallbackInterface*,System.Int32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_4e5950536459: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x6c, 0x2e, 0x6c, 0x8f, 0x6a, 0x17, 0x77, 0x43, 0x56, 0x3a, 0x39, 0x4d, 0x5b, 0xff, 0x0b, 0xcc, 0x97, 0x2f,
  0xb9, 0x47, 0x1b, 0x5e, 0x30, 0x4a, 0xed, 0x52, 0xd0, 0x22, 0x2e, 0x55, 0x8f
]);
pub const SPEC_4e5950536459: BindingSpec = BindingSpec::new(
  ID_4e5950536459,
  BindingKind::Direct,
  ABI_4e5950536459,
  super::layouts_004::Layout_052241c7de3c
);
impl Binding for Binding_4e5950536459 {
  const SPEC: BindingSpec = SPEC_4e5950536459;
}

pub struct Binding_f63a31345179;
pub const ID_f63a31345179: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.Initialize(System.UInt32,System.UInt32,System.Byte,System.UInt32)"
);
pub const ABI_f63a31345179: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0xc0, 0x55, 0xed, 0xf7, 0xd2, 0xba, 0x6a, 0x71, 0x21, 0xe5, 0x4c, 0x2a, 0x8a, 0x97, 0x24, 0x67, 0xab, 0xf3,
  0xba, 0x56, 0xf5, 0xa7, 0xcf, 0x48, 0x57, 0xdd, 0x7c, 0x62, 0xf3, 0x20, 0xa8
]);
pub const SPEC_f63a31345179: BindingSpec = BindingSpec::new(
  ID_f63a31345179,
  BindingKind::Direct,
  ABI_f63a31345179,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_f63a31345179 {
  const SPEC: BindingSpec = SPEC_f63a31345179;
}

pub struct Binding_3a4f5d5e1520;
pub const ID_3a4f5d5e1520: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager*"
);
pub const ABI_3a4f5d5e1520: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x5f, 0x62, 0x95, 0x05, 0xda, 0x47, 0x96, 0xc2, 0xc6, 0x86, 0x0b, 0xd8, 0x6b, 0x35, 0x36, 0x48, 0xb3, 0xd4,
  0x9d, 0xd9, 0xce, 0xcd, 0xdf, 0x15, 0x80, 0x6c, 0x6b, 0x8f, 0xdb, 0xb7, 0xf6
]);
pub const SPEC_3a4f5d5e1520: BindingSpec = BindingSpec::new(
  ID_3a4f5d5e1520,
  BindingKind::Static,
  ABI_3a4f5d5e1520,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_3a4f5d5e1520 {
  const SPEC: BindingSpec = SPEC_3a4f5d5e1520;
}

pub struct Binding_19bfbe7f0e9b;
pub const ID_19bfbe7f0e9b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "ReadSpectatorRow",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.ReadSpectatorRow(System.Void*)"
);
pub const ABI_19bfbe7f0e9b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x20, 0xf9, 0x14, 0x42, 0x7a, 0x10, 0xa9, 0x40, 0x58, 0x34, 0xda, 0x69, 0x84, 0x46, 0xf4, 0x94, 0xd1, 0x4a,
  0xa1, 0xd2, 0x30, 0x67, 0x96, 0x5a, 0x78, 0xdc, 0xe4, 0x3b, 0x06, 0x9c, 0xb5
]);
pub const SPEC_19bfbe7f0e9b: BindingSpec = BindingSpec::new(
  ID_19bfbe7f0e9b,
  BindingKind::Direct,
  ABI_19bfbe7f0e9b,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_19bfbe7f0e9b {
  const SPEC: BindingSpec = SPEC_19bfbe7f0e9b;
}

pub struct Binding_0f97a75a152d;
pub const ID_0f97a75a152d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "ShouldShowSpectatorUI",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.ShouldShowSpectatorUI~System.Boolean"
);
pub const ABI_0f97a75a152d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x24, 0xc4, 0x90, 0x30, 0xa3, 0x9e, 0xc2, 0x9a, 0x9f, 0x7e, 0xbe, 0x5f, 0x42, 0x0d, 0x46, 0x00, 0x87, 0x1e,
  0xa9, 0x83, 0xad, 0xfa, 0x26, 0xbb, 0xf5, 0x23, 0xcb, 0x35, 0x06, 0x69, 0x94
]);
pub const SPEC_0f97a75a152d: BindingSpec = BindingSpec::new(
  ID_0f97a75a152d,
  BindingKind::Direct,
  ABI_0f97a75a152d,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_0f97a75a152d {
  const SPEC: BindingSpec = SPEC_0f97a75a152d;
}

pub struct Binding_65236a4b93c1;
pub const ID_65236a4b93c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "ShowSpectatorUI",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.ShowSpectatorUI(System.Single)"
);
pub const ABI_65236a4b93c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x74, 0x80, 0xd4, 0x6e, 0xfd, 0xd0, 0xab, 0x50, 0xe9, 0x2b, 0x3f, 0xb6, 0x06, 0x8e, 0xfd, 0x83, 0x1d, 0x59,
  0x9f, 0x0f, 0xaa, 0x69, 0xbb, 0xde, 0xa6, 0x27, 0xd7, 0xa0, 0x06, 0x50, 0x8b
]);
pub const SPEC_65236a4b93c1: BindingSpec = BindingSpec::new(
  ID_65236a4b93c1,
  BindingKind::Direct,
  ABI_65236a4b93c1,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_65236a4b93c1 {
  const SPEC: BindingSpec = SPEC_65236a4b93c1;
}

pub struct Binding_08c64cfd31be;
pub const ID_08c64cfd31be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "SpectatorManager",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.SpectatorManager.Update"
);
pub const ABI_08c64cfd31be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0xae, 0xf2, 0x80, 0x4d, 0x0f, 0x78, 0xbe, 0xd0, 0x4b, 0x64, 0xae, 0x32, 0x07, 0xd0, 0x2d, 0xdf, 0xa5, 0x48,
  0x13, 0xe3, 0xa2, 0x45, 0xe2, 0x91, 0x45, 0x39, 0x6b, 0x83, 0xff, 0xa1, 0x73
]);
pub const SPEC_08c64cfd31be: BindingSpec = BindingSpec::new(
  ID_08c64cfd31be,
  BindingKind::Direct,
  ABI_08c64cfd31be,
  super::layouts_004::Layout_f0d62100ddda
);
impl Binding for Binding_08c64cfd31be {
  const SPEC: BindingSpec = SPEC_08c64cfd31be;
}

pub struct Binding_376185080c66;
pub const ID_376185080c66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "AddStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.AddStatus(System.UInt16,System.UInt16,System.Void*)"
);
pub const ABI_376185080c66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0xde, 0x6e, 0xae, 0x22, 0x7e, 0x7a, 0xa6, 0x05, 0xeb, 0x2e, 0xf3, 0x67, 0xae, 0x4a, 0x67, 0x5e, 0x2b, 0x7a,
  0x1a, 0xcd, 0x12, 0x82, 0x16, 0x66, 0x92, 0x4c, 0xbe, 0xf9, 0xb6, 0x7c, 0x5a
]);
pub const SPEC_376185080c66: BindingSpec = BindingSpec::new(
  ID_376185080c66,
  BindingKind::Direct,
  ABI_376185080c66,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_376185080c66 {
  const SPEC: BindingSpec = SPEC_376185080c66;
}

pub struct Binding_a4b79b7c214a;
pub const ID_a4b79b7c214a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "ExecuteStatusOff",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.ExecuteStatusOff(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_a4b79b7c214a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x5f, 0x63, 0x84, 0x16, 0x0b, 0xcd, 0xe2, 0xb0, 0xf3, 0xa4, 0x7c, 0x1c, 0x11, 0xba, 0xfe, 0x87, 0x3f, 0x34,
  0xbb, 0xe8, 0x4c, 0xb0, 0xb5, 0x9e, 0x75, 0x37, 0xad, 0x48, 0xe4, 0x2e, 0x44
]);
pub const SPEC_a4b79b7c214a: BindingSpec = BindingSpec::new(
  ID_a4b79b7c214a,
  BindingKind::Direct,
  ABI_a4b79b7c214a,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_a4b79b7c214a {
  const SPEC: BindingSpec = SPEC_a4b79b7c214a;
}

pub struct Binding_9de1e2110df5;
pub const ID_9de1e2110df5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "GetRemainingTime",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.GetRemainingTime(System.Int32)~System.Single"
);
pub const ABI_9de1e2110df5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x99, 0xa7, 0xa7, 0x41, 0x9c, 0x29, 0xe0, 0x7c, 0x47, 0x90, 0x2e, 0xfc, 0x2d, 0xf2, 0x8b, 0xb7, 0x00, 0x35,
  0xcc, 0x6a, 0x63, 0xac, 0x40, 0x5a, 0x97, 0x33, 0x3b, 0x1e, 0xbd, 0x3b, 0xae
]);
pub const SPEC_9de1e2110df5: BindingSpec = BindingSpec::new(
  ID_9de1e2110df5,
  BindingKind::Direct,
  ABI_9de1e2110df5,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_9de1e2110df5 {
  const SPEC: BindingSpec = SPEC_9de1e2110df5;
}

pub struct Binding_cbca8545ede6;
pub const ID_cbca8545ede6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "GetSourceId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.GetSourceId(System.Int32)~System.UInt32"
);
pub const ABI_cbca8545ede6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x5e, 0x2d, 0xea, 0x48, 0xc2, 0x1a, 0xa9, 0xb9, 0xe8, 0x6f, 0x57, 0xce, 0xf9, 0xf7, 0x43, 0x69, 0x59, 0xbf,
  0x31, 0x22, 0xdb, 0xa4, 0x80, 0xa3, 0xc0, 0x7b, 0x20, 0xd1, 0xcd, 0xbd, 0x8e
]);
pub const SPEC_cbca8545ede6: BindingSpec = BindingSpec::new(
  ID_cbca8545ede6,
  BindingKind::Direct,
  ABI_cbca8545ede6,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_cbca8545ede6 {
  const SPEC: BindingSpec = SPEC_cbca8545ede6;
}

pub struct Binding_df7e4fbcf07f;
pub const ID_df7e4fbcf07f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "GetStatusId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.GetStatusId(System.Int32)~System.UInt32"
);
pub const ABI_df7e4fbcf07f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x29, 0x1f, 0x04, 0xba, 0xfa, 0xe2, 0xec, 0x8c, 0x7d, 0xf3, 0x80, 0x29, 0xe0, 0x7d, 0x82, 0x6d, 0xba, 0xaa,
  0x64, 0x4b, 0x22, 0x5b, 0x3f, 0xb8, 0x89, 0xae, 0x7b, 0x5b, 0x7c, 0x3b, 0xd4
]);
pub const SPEC_df7e4fbcf07f: BindingSpec = BindingSpec::new(
  ID_df7e4fbcf07f,
  BindingKind::Direct,
  ABI_df7e4fbcf07f,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_df7e4fbcf07f {
  const SPEC: BindingSpec = SPEC_df7e4fbcf07f;
}

pub struct Binding_e4e85c59361f;
pub const ID_e4e85c59361f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "GetStatusIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.GetStatusIndex(System.UInt32,System.UInt32)~System.Int32"
);
pub const ABI_e4e85c59361f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x01, 0xf0, 0x42, 0x46, 0xcd, 0x00, 0x4a, 0x97, 0xa2, 0xfa, 0x8e, 0xe8, 0x98, 0x65, 0x5d, 0x54, 0x57, 0xa6,
  0x16, 0xfc, 0x9d, 0x08, 0xc7, 0x72, 0xe7, 0xdf, 0xde, 0xec, 0x76, 0x98, 0x1a
]);
pub const SPEC_e4e85c59361f: BindingSpec = BindingSpec::new(
  ID_e4e85c59361f,
  BindingKind::Direct,
  ABI_e4e85c59361f,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_e4e85c59361f {
  const SPEC: BindingSpec = SPEC_e4e85c59361f;
}

pub struct Binding_ea5dd17704f7;
pub const ID_ea5dd17704f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "HasStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.HasStatus(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_ea5dd17704f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0xd8, 0xc0, 0x92, 0xc6, 0xfe, 0x29, 0x52, 0xcf, 0xcf, 0x33, 0x38, 0x65, 0x62, 0x07, 0x8b, 0xa4, 0x27, 0x1d,
  0x8c, 0xd4, 0x66, 0x43, 0xf5, 0x25, 0x32, 0xd5, 0x5b, 0x9a, 0xfd, 0x66, 0x76
]);
pub const SPEC_ea5dd17704f7: BindingSpec = BindingSpec::new(
  ID_ea5dd17704f7,
  BindingKind::Direct,
  ABI_ea5dd17704f7,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_ea5dd17704f7 {
  const SPEC: BindingSpec = SPEC_ea5dd17704f7;
}

pub struct Binding_95d9071a4e9f;
pub const ID_95d9071a4e9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "ProcessHotDot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.ProcessHotDot(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.UInt32,System.Int32,System.UInt32,System.UInt32,System.Int32)"
);
pub const ABI_95d9071a4e9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0xe5, 0xd3, 0x45, 0xf3, 0xc3, 0x7f, 0x73, 0x64, 0x2a, 0xff, 0xa1, 0x54, 0x3b, 0x94, 0x22, 0x71, 0x80, 0xd0,
  0x94, 0xed, 0xc9, 0x3b, 0x7e, 0xd6, 0x1c, 0x5a, 0x53, 0x56, 0x1f, 0xea, 0x73
]);
pub const SPEC_95d9071a4e9f: BindingSpec = BindingSpec::new(
  ID_95d9071a4e9f,
  BindingKind::Direct,
  ABI_95d9071a4e9f,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_95d9071a4e9f {
  const SPEC: BindingSpec = SPEC_95d9071a4e9f;
}

pub struct Binding_6c89e70fe760;
pub const ID_6c89e70fe760: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "StatusManager",
  "RemoveStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.StatusManager.RemoveStatus(System.Int32,System.Byte)"
);
pub const ABI_6c89e70fe760: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x70, 0x0c, 0xd6, 0x2a, 0xa9, 0xb2, 0x5f, 0x3c, 0xc4, 0xa5, 0xa7, 0x7e, 0xef, 0xb1, 0xb0, 0x8e, 0x51, 0x57,
  0x7c, 0x7b, 0xd1, 0x49, 0xaf, 0x97, 0x38, 0x8e, 0x39, 0x72, 0x7e, 0x3a, 0xaa
]);
pub const SPEC_6c89e70fe760: BindingSpec = BindingSpec::new(
  ID_6c89e70fe760,
  BindingKind::Direct,
  ABI_6c89e70fe760,
  super::layouts_004::Layout_1627532a99b8
);
impl Binding for Binding_6c89e70fe760 {
  const SPEC: BindingSpec = SPEC_6c89e70fe760;
}

pub struct Binding_b156e2421785;
pub const ID_b156e2421785: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "TitleController",
  "SendTitleIdUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.TitleController.SendTitleIdUpdate(System.UInt16)"
);
pub const ABI_b156e2421785: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0x17, 0x84, 0xf4, 0xb5, 0x3d, 0x78, 0xd2, 0xcf, 0x67, 0x27, 0x73, 0x32, 0x79, 0xe6, 0x7d, 0xa5, 0x96, 0xb4,
  0x3f, 0xad, 0x22, 0x8d, 0x4d, 0xe4, 0xa4, 0xe5, 0x60, 0x89, 0x90, 0x04, 0x5e
]);
pub const SPEC_b156e2421785: BindingSpec = BindingSpec::new(
  ID_b156e2421785,
  BindingKind::Direct,
  ABI_b156e2421785,
  super::layouts_005::Layout_771e78f51c50
);
impl Binding for Binding_b156e2421785 {
  const SPEC: BindingSpec = SPEC_b156e2421785;
}

pub struct Binding_3bb145a54a4f;
pub const ID_3bb145a54a4f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "TitleList",
  "IsTitleUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.TitleList.IsTitleUnlocked(System.UInt16)~System.Boolean"
);
pub const ABI_3bb145a54a4f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x2f, 0x83, 0x08, 0x24, 0x51, 0xf0, 0x97, 0x11, 0x42, 0xaa, 0x20, 0x5e, 0xf0, 0x28, 0xc7, 0x3f, 0x78, 0x0d,
  0xdc, 0x39, 0x0d, 0x81, 0x54, 0xa5, 0x44, 0x36, 0x31, 0x44, 0x1f, 0x08, 0x2f
]);
pub const SPEC_3bb145a54a4f: BindingSpec = BindingSpec::new(
  ID_3bb145a54a4f,
  BindingKind::Direct,
  ABI_3bb145a54a4f,
  super::layouts_005::Layout_49fddba4bd59
);
impl Binding for Binding_3bb145a54a4f {
  const SPEC: BindingSpec = SPEC_3bb145a54a4f;
}

pub struct Binding_9b306cb92e5d;
pub const ID_9b306cb92e5d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "TitleList",
  "RequestTitleList",
  "M:FFXIVClientStructs.FFXIV.Client.Game.TitleList.RequestTitleList"
);
pub const ABI_9b306cb92e5d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0x73, 0x25, 0x82, 0xb4, 0x24, 0x9d, 0xc1, 0xeb, 0xad, 0x29, 0x47, 0x7c, 0x4d, 0x29, 0x87, 0xc8, 0xa2, 0x1f,
  0x20, 0xb0, 0xe1, 0x4a, 0x52, 0x1e, 0xf4, 0x53, 0x04, 0xd2, 0xb5, 0xd9, 0xac
]);
pub const SPEC_9b306cb92e5d: BindingSpec = BindingSpec::new(
  ID_9b306cb92e5d,
  BindingKind::Direct,
  ABI_9b306cb92e5d,
  super::layouts_005::Layout_49fddba4bd59
);
impl Binding for Binding_9b306cb92e5d {
  const SPEC: BindingSpec = SPEC_9b306cb92e5d;
}

pub struct Binding_6689c7e03678;
pub const ID_6689c7e03678: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "TitleList",
  "SetTitleUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.Game.TitleList.SetTitleUnlocked(System.UInt16)"
);
pub const ABI_6689c7e03678: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x9e, 0xa9, 0x44, 0x20, 0x21, 0x85, 0xcf, 0x45, 0xa9, 0x79, 0x0e, 0xbb, 0x7e, 0x4a, 0x40, 0x52, 0x16, 0x0d,
  0xb0, 0x14, 0xbb, 0xd2, 0x64, 0x51, 0x24, 0xc9, 0xa9, 0x88, 0x4d, 0xa9, 0x39
]);
pub const SPEC_6689c7e03678: BindingSpec = BindingSpec::new(
  ID_6689c7e03678,
  BindingKind::Direct,
  ABI_6689c7e03678,
  super::layouts_005::Layout_49fddba4bd59
);
impl Binding for Binding_6689c7e03678 {
  const SPEC: BindingSpec = SPEC_6689c7e03678;
}

pub struct Binding_24b6b1b5c2a0;
pub const ID_24b6b1b5c2a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "GetHistoryEntry",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.GetHistoryEntry(System.UInt32)~System.UInt16"
);
pub const ABI_24b6b1b5c2a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xd0, 0xb4, 0x8a, 0x35, 0x55, 0x99, 0x39, 0x67, 0x79, 0xcc, 0x5c, 0xe0, 0x6b, 0xdf, 0xe4, 0x5a, 0xb5, 0xde,
  0xc0, 0x26, 0xc4, 0x0d, 0x12, 0xf4, 0xaf, 0xf2, 0x6c, 0x49, 0xfe, 0xa3, 0x58
]);
pub const SPEC_24b6b1b5c2a0: BindingSpec = BindingSpec::new(
  ID_24b6b1b5c2a0,
  BindingKind::Direct,
  ABI_24b6b1b5c2a0,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_24b6b1b5c2a0 {
  const SPEC: BindingSpec = SPEC_24b6b1b5c2a0;
}

pub struct Binding_b2f1ce003d20;
pub const ID_b2f1ce003d20: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement*"
);
pub const ABI_b2f1ce003d20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xf0, 0x6a, 0x66, 0x00, 0x0c, 0xbd, 0x9a, 0x0f, 0x23, 0x51, 0x79, 0x7c, 0x6e, 0x2c, 0x41, 0xf1, 0x6b, 0x1a,
  0x1f, 0x40, 0x0d, 0x5b, 0x58, 0x3c, 0x17, 0xc5, 0x65, 0x7d, 0xb7, 0xc3, 0xa5
]);
pub const SPEC_b2f1ce003d20: BindingSpec = BindingSpec::new(
  ID_b2f1ce003d20,
  BindingKind::Static,
  ABI_b2f1ce003d20,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_b2f1ce003d20 {
  const SPEC: BindingSpec = SPEC_b2f1ce003d20;
}

pub struct Binding_0a973e068223;
pub const ID_0a973e068223: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "IsComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.IsComplete(System.Int32)~System.Boolean"
);
pub const ABI_0a973e068223: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x27, 0xdc, 0x1f, 0x37, 0x69, 0xa8, 0x99, 0xd3, 0xb4, 0xe7, 0xe1, 0x30, 0x13, 0x11, 0x4e, 0x8d, 0xad, 0x5f,
  0x6a, 0x4d, 0x14, 0x4c, 0x39, 0xc5, 0xc8, 0xc4, 0xab, 0xe9, 0x93, 0x3a, 0x5b
]);
pub const SPEC_0a973e068223: BindingSpec = BindingSpec::new(
  ID_0a973e068223,
  BindingKind::Direct,
  ABI_0a973e068223,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_0a973e068223 {
  const SPEC: BindingSpec = SPEC_0a973e068223;
}

pub struct Binding_a20a4af2fd13;
pub const ID_a20a4af2fd13: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "IsItemBarterWarningAchievementComplete",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.IsItemBarterWarningAchievementComplete(System.UInt32)~System.Boolean"
);
pub const ABI_a20a4af2fd13: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xbe, 0xc9, 0x94, 0xbd, 0x27, 0x6e, 0x3e, 0x8f, 0x21, 0x78, 0x89, 0xd6, 0x61, 0xc3, 0x35, 0x1f, 0x0d, 0xf3,
  0x67, 0x3c, 0xb8, 0xc3, 0xd8, 0xa3, 0x56, 0xec, 0x32, 0x8a, 0xe6, 0xb2, 0x87
]);
pub const SPEC_a20a4af2fd13: BindingSpec = BindingSpec::new(
  ID_a20a4af2fd13,
  BindingKind::Direct,
  ABI_a20a4af2fd13,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_a20a4af2fd13 {
  const SPEC: BindingSpec = SPEC_a20a4af2fd13;
}

pub struct Binding_cd747ccdf5b8;
pub const ID_cd747ccdf5b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "MergeItemBarterWarningCompletedAchievements",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.MergeItemBarterWarningCompletedAchievements(System.Byte*)"
);
pub const ABI_cd747ccdf5b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xf6, 0x87, 0xdb, 0x17, 0x8c, 0x65, 0xdf, 0xf3, 0x80, 0x7b, 0x1e, 0x73, 0xba, 0xde, 0x19, 0xc0, 0x46, 0xe4,
  0x99, 0x63, 0x46, 0xfb, 0x39, 0xb5, 0x89, 0xcf, 0xe8, 0xea, 0x63, 0x8b, 0x60
]);
pub const SPEC_cd747ccdf5b8: BindingSpec = BindingSpec::new(
  ID_cd747ccdf5b8,
  BindingKind::Direct,
  ABI_cd747ccdf5b8,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_cd747ccdf5b8 {
  const SPEC: BindingSpec = SPEC_cd747ccdf5b8;
}

pub struct Binding_e459000d987c;
pub const ID_e459000d987c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "ReceiveAchievementProgress",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.ReceiveAchievementProgress(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_e459000d987c: AbiContract = AbiContract::new(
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
  0x34, 0x30, 0x6b, 0xbe, 0xfc, 0xa8, 0x70, 0xe3, 0xa6, 0xbb, 0xd1, 0x50, 0x6b, 0xc5, 0xc3, 0xce, 0x00, 0x0f, 0xe5,
  0xfb, 0xa0, 0x19, 0xef, 0x25, 0x4a, 0x3f, 0xf3, 0xca, 0x28, 0xf4, 0xe8, 0x92
]);
pub const SPEC_e459000d987c: BindingSpec = BindingSpec::new(
  ID_e459000d987c,
  BindingKind::Direct,
  ABI_e459000d987c,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_e459000d987c {
  const SPEC: BindingSpec = SPEC_e459000d987c;
}

pub struct Binding_830fd5579ec2;
pub const ID_830fd5579ec2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "RequestAchievementProgress",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.RequestAchievementProgress(System.UInt32)"
);
pub const ABI_830fd5579ec2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0xc4, 0x5b, 0x31, 0xcc, 0x9c, 0x51, 0xb6, 0x0b, 0x1c, 0x29, 0xd3, 0x64, 0x85, 0x51, 0x00, 0xe0, 0xe0, 0x47,
  0x9c, 0xf7, 0x3d, 0xd0, 0x95, 0x8d, 0x9d, 0xcb, 0x28, 0x18, 0x06, 0x40, 0xa5
]);
pub const SPEC_830fd5579ec2: BindingSpec = BindingSpec::new(
  ID_830fd5579ec2,
  BindingKind::Direct,
  ABI_830fd5579ec2,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_830fd5579ec2 {
  const SPEC: BindingSpec = SPEC_830fd5579ec2;
}

pub struct Binding_b418ecee226c;
pub const ID_b418ecee226c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "RequestAllNearCompletionAchievements",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.RequestAllNearCompletionAchievements"
);
pub const ABI_b418ecee226c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x52, 0xc4, 0xf9, 0xac, 0x1c, 0x4b, 0xbe, 0xb9, 0x64, 0x93, 0x14, 0xc3, 0x0d, 0x2f, 0x56, 0x21, 0xa2, 0xb7,
  0xeb, 0xee, 0x2d, 0x9b, 0x72, 0x3a, 0xa1, 0x37, 0x75, 0xf4, 0x60, 0xcf, 0x44
]);
pub const SPEC_b418ecee226c: BindingSpec = BindingSpec::new(
  ID_b418ecee226c,
  BindingKind::Direct,
  ABI_b418ecee226c,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_b418ecee226c {
  const SPEC: BindingSpec = SPEC_b418ecee226c;
}

pub struct Binding_07fbea2329af;
pub const ID_07fbea2329af: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "RequestCompletedAchievements",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.RequestCompletedAchievements"
);
pub const ABI_07fbea2329af: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x8e, 0x4a, 0x65, 0x13, 0xcf, 0x2a, 0xcd, 0x07, 0xc4, 0x6c, 0xb6, 0x3c, 0xfe, 0x4f, 0x13, 0x42, 0xa5, 0xc2,
  0xf4, 0x64, 0x04, 0xba, 0xb6, 0x07, 0x0b, 0xf3, 0x36, 0x37, 0x72, 0x3f, 0x64
]);
pub const SPEC_07fbea2329af: BindingSpec = BindingSpec::new(
  ID_07fbea2329af,
  BindingKind::Direct,
  ABI_07fbea2329af,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_07fbea2329af {
  const SPEC: BindingSpec = SPEC_07fbea2329af;
}

pub struct Binding_c1e8482476a3;
pub const ID_c1e8482476a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "RequestFateProgressTab",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.RequestFateProgressTab(System.Byte)~System.Boolean"
);
pub const ABI_c1e8482476a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0x07, 0x72, 0xdf, 0xde, 0xeb, 0x8e, 0x39, 0xc7, 0x2f, 0x66, 0x7f, 0xc5, 0x50, 0x45, 0xb8, 0x8a, 0x8b, 0x45,
  0xa4, 0x9a, 0x5f, 0x58, 0x6f, 0x21, 0xf6, 0x4a, 0xd6, 0xc3, 0x1d, 0xa9, 0x7a
]);
pub const SPEC_c1e8482476a3: BindingSpec = BindingSpec::new(
  ID_c1e8482476a3,
  BindingKind::Direct,
  ABI_c1e8482476a3,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_c1e8482476a3 {
  const SPEC: BindingSpec = SPEC_c1e8482476a3;
}

pub struct Binding_d8e394791346;
pub const ID_d8e394791346: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "ResetLoginNearCompletionAchievements",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.ResetLoginNearCompletionAchievements"
);
pub const ABI_d8e394791346: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0x31, 0x09, 0xa1, 0x9c, 0x51, 0xab, 0x00, 0x41, 0xea, 0x40, 0x5a, 0x84, 0x8a, 0x12, 0x01, 0xf9, 0x73, 0x90,
  0x01, 0xb4, 0xba, 0x50, 0x2a, 0xcd, 0x0c, 0x2b, 0x14, 0x76, 0xb1, 0xfc, 0x86
]);
pub const SPEC_d8e394791346: BindingSpec = BindingSpec::new(
  ID_d8e394791346,
  BindingKind::Direct,
  ABI_d8e394791346,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_d8e394791346 {
  const SPEC: BindingSpec = SPEC_d8e394791346;
}

pub struct Binding_a337d1dcd96d;
pub const ID_a337d1dcd96d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Achievement",
  "SetAchievementCompleted",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Achievement.SetAchievementCompleted(System.UInt32)"
);
pub const ABI_a337d1dcd96d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0xc1, 0x7b, 0x3c, 0xfa, 0x5a, 0x79, 0xbe, 0xae, 0xd1, 0x6a, 0xf6, 0x94, 0xa7, 0x2d, 0x3f, 0x56, 0x84, 0xc2,
  0x4f, 0x36, 0x85, 0x0d, 0x94, 0xf1, 0xac, 0x18, 0x43, 0x6c, 0xd0, 0x22, 0xcb
]);
pub const SPEC_a337d1dcd96d: BindingSpec = BindingSpec::new(
  ID_a337d1dcd96d,
  BindingKind::Direct,
  ABI_a337d1dcd96d,
  super::layouts_005::Layout_6c5b49521b87
);
impl Binding for Binding_a337d1dcd96d {
  const SPEC: BindingSpec = SPEC_a337d1dcd96d;
}

pub struct Binding_3fc8e315bc3a;
pub const ID_3fc8e315bc3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "AutoAttackState",
  "Get",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.AutoAttackState.Get~System.Boolean"
);
pub const ABI_3fc8e315bc3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0xef, 0xc5, 0x7f, 0x31, 0xd9, 0x4b, 0xe9, 0x08, 0x1f, 0xf3, 0x70, 0xed, 0x24, 0x39, 0xa8, 0x49, 0xea, 0x94,
  0x58, 0x91, 0x1b, 0x9a, 0xd2, 0x14, 0xfb, 0x94, 0x5d, 0x16, 0x7d, 0xbb, 0x20
]);
pub const SPEC_3fc8e315bc3a: BindingSpec = BindingSpec::new(
  ID_3fc8e315bc3a,
  BindingKind::Direct,
  ABI_3fc8e315bc3a,
  super::layouts_005::Layout_2d41158d2f6e
);
impl Binding for Binding_3fc8e315bc3a {
  const SPEC: BindingSpec = SPEC_3fc8e315bc3a;
}

pub struct Binding_052c8614ce59;
pub const ID_052c8614ce59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "AutoAttackState",
  "OnActorControl",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.AutoAttackState.OnActorControl(System.Boolean)"
);
pub const ABI_052c8614ce59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0x6d, 0xb1, 0xfc, 0xa8, 0x53, 0x2a, 0xd5, 0x18, 0x8e, 0x4c, 0x33, 0x66, 0x11, 0xca, 0x6f, 0x6a, 0xda, 0xb2,
  0x39, 0x3b, 0x1d, 0xb0, 0x46, 0x65, 0x24, 0x78, 0x7f, 0x27, 0x22, 0x4b, 0x0e
]);
pub const SPEC_052c8614ce59: BindingSpec = BindingSpec::new(
  ID_052c8614ce59,
  BindingKind::Direct,
  ABI_052c8614ce59,
  super::layouts_005::Layout_2d41158d2f6e
);
impl Binding for Binding_052c8614ce59 {
  const SPEC: BindingSpec = SPEC_052c8614ce59;
}

pub struct Binding_1f173884be01;
pub const ID_1f173884be01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "AutoAttackState",
  "Set",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.AutoAttackState.Set(System.Boolean)~System.Boolean"
);
pub const ABI_1f173884be01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x75, 0xaf, 0xac, 0xdb, 0xa6, 0x7b, 0x31, 0x0d, 0x04, 0x5f, 0x6b, 0x52, 0x96, 0xb7, 0xf1, 0xbb, 0xae, 0x45,
  0x61, 0x6d, 0x7c, 0xd5, 0x64, 0xe4, 0x92, 0xf3, 0xe8, 0x02, 0xdc, 0x2d, 0x51
]);
pub const SPEC_1f173884be01: BindingSpec = BindingSpec::new(
  ID_1f173884be01,
  BindingKind::Direct,
  ABI_1f173884be01,
  super::layouts_005::Layout_2d41158d2f6e
);
impl Binding for Binding_1f173884be01 {
  const SPEC: BindingSpec = SPEC_1f173884be01;
}

pub struct Binding_947eb50889a7;
pub const ID_947eb50889a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "AutoAttackState",
  "SetImpl",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.AutoAttackState.SetImpl(System.Boolean,System.Boolean,System.Boolean)~System.Boolean"
);
pub const ABI_947eb50889a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x36, 0x71, 0x07, 0x3c, 0x4d, 0xfc, 0xf4, 0xf0, 0x19, 0xf9, 0x41, 0xbc, 0x21, 0xa2, 0x18, 0xa6, 0x3c, 0xd2,
  0x70, 0xd2, 0x00, 0x04, 0x6a, 0x32, 0xcd, 0xaf, 0x86, 0x3a, 0xbe, 0x9e, 0x6b
]);
pub const SPEC_947eb50889a7: BindingSpec = BindingSpec::new(
  ID_947eb50889a7,
  BindingKind::Direct,
  ABI_947eb50889a7,
  super::layouts_005::Layout_2d41158d2f6e
);
impl Binding for Binding_947eb50889a7 {
  const SPEC: BindingSpec = SPEC_947eb50889a7;
}

pub struct Binding_65a7749a23b2;
pub const ID_65a7749a23b2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Cabinet",
  "IsItemInCabinet",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Cabinet.IsItemInCabinet(System.UInt32)~System.Boolean"
);
pub const ABI_65a7749a23b2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x46, 0x13, 0x78, 0xea, 0xae, 0x63, 0x65, 0x19, 0xdc, 0x66, 0x7e, 0x6c, 0x56, 0x37, 0x34, 0xae, 0x34, 0x7a,
  0xcf, 0x90, 0x47, 0x17, 0x08, 0x18, 0x08, 0x6a, 0xf4, 0x8e, 0xd6, 0x13, 0xfa
]);
pub const SPEC_65a7749a23b2: BindingSpec = BindingSpec::new(
  ID_65a7749a23b2,
  BindingKind::Direct,
  ABI_65a7749a23b2,
  super::layouts_005::Layout_7f5400e60613
);
impl Binding for Binding_65a7749a23b2 {
  const SPEC: BindingSpec = SPEC_65a7749a23b2;
}

pub struct Binding_063d61453d7a;
pub const ID_063d61453d7a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Cabinet",
  "StoreCabinetItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Cabinet.StoreCabinetItem(System.UInt32)~System.Boolean"
);
pub const ABI_063d61453d7a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe5, 0x53, 0x46, 0xca, 0x42, 0xf9, 0xcb, 0xe8, 0x93, 0xca, 0x59, 0x83, 0x90, 0x13, 0x5b, 0x45, 0x03, 0x36, 0x88,
  0x86, 0x79, 0x30, 0x03, 0xf9, 0x2a, 0xd0, 0x31, 0xcc, 0xe5, 0x6e, 0xbe, 0x1a
]);
pub const SPEC_063d61453d7a: BindingSpec = BindingSpec::new(
  ID_063d61453d7a,
  BindingKind::Direct,
  ABI_063d61453d7a,
  super::layouts_005::Layout_7f5400e60613
);
impl Binding for Binding_063d61453d7a {
  const SPEC: BindingSpec = SPEC_063d61453d7a;
}

pub struct Binding_fcb6f72b88db;
pub const ID_fcb6f72b88db: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "Cabinet",
  "WithdrawCabinetItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.Cabinet.WithdrawCabinetItem(System.UInt32)~System.Boolean"
);
pub const ABI_fcb6f72b88db: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x62, 0xa4, 0xa1, 0xb9, 0x67, 0x2a, 0xe0, 0x6c, 0xa6, 0xf9, 0x3f, 0x50, 0x5c, 0xca, 0x2a, 0xbb, 0x4c, 0x57,
  0xfb, 0xbf, 0x88, 0x64, 0x71, 0x4d, 0x9e, 0x2c, 0x22, 0xd3, 0xeb, 0xc2, 0x57
]);
pub const SPEC_fcb6f72b88db: BindingSpec = BindingSpec::new(
  ID_fcb6f72b88db,
  BindingKind::Direct,
  ABI_fcb6f72b88db,
  super::layouts_005::Layout_7f5400e60613
);
impl Binding for Binding_fcb6f72b88db {
  const SPEC: BindingSpec = SPEC_fcb6f72b88db;
}

pub struct Binding_b97596623155;
pub const ID_b97596623155: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CharaCard",
  "HandleCurrentCharaCardDataPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard.HandleCurrentCharaCardDataPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.CharaCardPacket*)"
);
pub const ABI_b97596623155: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xff, 0x06, 0xc1, 0x80, 0x77, 0x4f, 0xec, 0xad, 0x18, 0x69, 0xec, 0x93, 0x2b, 0x0f, 0x53, 0xd8, 0xc6, 0x6a,
  0x6f, 0x99, 0xae, 0x99, 0xb3, 0xc6, 0xc8, 0xe0, 0x78, 0x29, 0x3f, 0x5d, 0xca
]);
pub const SPEC_b97596623155: BindingSpec = BindingSpec::new(
  ID_b97596623155,
  BindingKind::Direct,
  ABI_b97596623155,
  super::layouts_005::Layout_ae0b351d4074
);
impl Binding for Binding_b97596623155 {
  const SPEC: BindingSpec = SPEC_b97596623155;
}

pub struct Binding_84ac59b975b5;
pub const ID_84ac59b975b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CharaCard",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard.Instance~FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard*"
);
pub const ABI_84ac59b975b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0xcd, 0xf9, 0xac, 0x8e, 0xfa, 0x54, 0xb7, 0xb2, 0x88, 0x99, 0x4a, 0x87, 0x57, 0x4a, 0x85, 0x88, 0xdd, 0xe8,
  0xb5, 0x49, 0x1c, 0x72, 0x51, 0x7b, 0x4e, 0xa5, 0x05, 0x0d, 0x3b, 0x41, 0xc5
]);
pub const SPEC_84ac59b975b5: BindingSpec = BindingSpec::new(
  ID_84ac59b975b5,
  BindingKind::Static,
  ABI_84ac59b975b5,
  super::layouts_005::Layout_ae0b351d4074
);
impl Binding for Binding_84ac59b975b5 {
  const SPEC: BindingSpec = SPEC_84ac59b975b5;
}

pub struct Binding_db5fa7995300;
pub const ID_db5fa7995300: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CharaCard",
  "RequestCharaCardForContentId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard.RequestCharaCardForContentId(System.UInt64)"
);
pub const ABI_db5fa7995300: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xd3, 0x13, 0xee, 0x14, 0x7b, 0x16, 0x5e, 0x56, 0xd2, 0x86, 0x97, 0x08, 0xff, 0x2c, 0xbf, 0x33, 0xba, 0x0e,
  0xe3, 0xd9, 0x0c, 0x41, 0xa8, 0xf6, 0x38, 0x22, 0x55, 0x92, 0x20, 0x05, 0xaf
]);
pub const SPEC_db5fa7995300: BindingSpec = BindingSpec::new(
  ID_db5fa7995300,
  BindingKind::Direct,
  ABI_db5fa7995300,
  super::layouts_005::Layout_ae0b351d4074
);
impl Binding for Binding_db5fa7995300 {
  const SPEC: BindingSpec = SPEC_db5fa7995300;
}

pub struct Binding_a9d4540bea59;
pub const ID_a9d4540bea59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CharaCard",
  "RequestCharaCardForGameObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard.RequestCharaCardForGameObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_a9d4540bea59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0xb3, 0xae, 0xb5, 0x76, 0xc1, 0x49, 0x1d, 0x06, 0x5a, 0xaf, 0xab, 0x3c, 0xd5, 0x61, 0x7b, 0x10, 0x0c, 0x94,
  0x0a, 0xd5, 0x3f, 0xad, 0xb9, 0x9e, 0xc5, 0xb9, 0xcf, 0x53, 0xc5, 0xc6, 0x82
]);
pub const SPEC_a9d4540bea59: BindingSpec = BindingSpec::new(
  ID_a9d4540bea59,
  BindingKind::Direct,
  ABI_a9d4540bea59,
  super::layouts_005::Layout_ae0b351d4074
);
impl Binding for Binding_a9d4540bea59 {
  const SPEC: BindingSpec = SPEC_a9d4540bea59;
}

pub struct Binding_05620931f636;
pub const ID_05620931f636: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.UI",
  "CharaCard",
  "RequestCharaCardUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.UI.CharaCard.RequestCharaCardUpdate"
);
pub const ABI_05620931f636: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xe8, 0x4e, 0x6f, 0xe6, 0x2c, 0x81, 0xe2, 0x4c, 0x05, 0x14, 0xa4, 0x83, 0x47, 0xfa, 0x69, 0x49, 0xcc, 0x67,
  0x26, 0xd5, 0x38, 0x02, 0x51, 0x76, 0x54, 0x85, 0xf9, 0x14, 0xb0, 0x2d, 0x8e
]);
pub const SPEC_05620931f636: BindingSpec = BindingSpec::new(
  ID_05620931f636,
  BindingKind::Direct,
  ABI_05620931f636,
  super::layouts_005::Layout_ae0b351d4074
);
impl Binding for Binding_05620931f636 {
  const SPEC: BindingSpec = SPEC_05620931f636;
}
