#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_6802dc9be2cf;
pub const ID_6802dc9be2cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContainerInterface",
  "GetSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface.GetSlot(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.SavedAppearanceSlot*"
);
pub const ABI_6802dc9be2cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xb4, 0x99, 0xcb, 0x6b, 0xdd, 0x8f, 0xdc, 0x5d, 0x41, 0x0c, 0x03, 0xe6, 0xdf, 0xc4, 0xf8, 0x1f, 0x41, 0x80,
  0xe9, 0x4f, 0xd7, 0x70, 0x75, 0x2d, 0x8d, 0x2d, 0x18, 0x31, 0xe8, 0x78, 0x99
]);
pub const SPEC_6802dc9be2cf: BindingSpec = BindingSpec::new(
  ID_6802dc9be2cf,
  BindingKind::Virtual,
  ABI_6802dc9be2cf,
  super::layouts_001::Layout_6b6e49270d9d
);
impl Binding for Binding_6802dc9be2cf {
  const SPEC: BindingSpec = SPEC_6802dc9be2cf;
}

pub struct Binding_c6d95713957e;
pub const ID_c6d95713957e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContainerInterface",
  "GetValidSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface.GetValidSlotCount~System.UInt32"
);
pub const ABI_c6d95713957e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0x6d, 0x22, 0x3e, 0xed, 0xe7, 0x93, 0xa3, 0xda, 0x17, 0xa6, 0xba, 0x1d, 0x5d, 0xd7, 0x64, 0x3a, 0x9b, 0x39,
  0x9e, 0x72, 0xee, 0xb9, 0xdc, 0xfe, 0x85, 0x33, 0xa6, 0x73, 0xf0, 0xab, 0xb4
]);
pub const SPEC_c6d95713957e: BindingSpec = BindingSpec::new(
  ID_c6d95713957e,
  BindingKind::Virtual,
  ABI_c6d95713957e,
  super::layouts_001::Layout_6b6e49270d9d
);
impl Binding for Binding_c6d95713957e {
  const SPEC: BindingSpec = SPEC_c6d95713957e;
}

pub struct Binding_110507f5707d;
pub const ID_110507f5707d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContainerInterface",
  "IsSlotValid",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface.IsSlotValid(System.Byte)~System.Boolean"
);
pub const ABI_110507f5707d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0xc4, 0xdc, 0xc2, 0x00, 0x30, 0x2d, 0x11, 0x1c, 0x43, 0x04, 0x91, 0x16, 0xbe, 0x29, 0xcc, 0xa8, 0x81, 0x60,
  0x9a, 0x9e, 0x6b, 0xa7, 0x25, 0xed, 0x4f, 0xbb, 0xc4, 0x36, 0xb8, 0xf3, 0xd2
]);
pub const SPEC_110507f5707d: BindingSpec = BindingSpec::new(
  ID_110507f5707d,
  BindingKind::Virtual,
  ABI_110507f5707d,
  super::layouts_001::Layout_6b6e49270d9d
);
impl Binding for Binding_110507f5707d {
  const SPEC: BindingSpec = SPEC_110507f5707d;
}

pub struct Binding_588fcee05e9e;
pub const ID_588fcee05e9e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContainerInterface",
  "UpdateValidSlotCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CharamakeAvatarSaveDataContainer.ContainerInterface.UpdateValidSlotCount~System.UInt32"
);
pub const ABI_588fcee05e9e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x86, 0x1c, 0xba, 0xe3, 0xfd, 0x0c, 0x87, 0x66, 0xb8, 0x58, 0x27, 0x6a, 0xbd, 0xb0, 0x8b, 0x60, 0x5c, 0xd3,
  0x85, 0x5d, 0x6f, 0xc8, 0xeb, 0x9d, 0x88, 0x9d, 0xb4, 0xab, 0x09, 0xb0, 0xd3
]);
pub const SPEC_588fcee05e9e: BindingSpec = BindingSpec::new(
  ID_588fcee05e9e,
  BindingKind::Virtual,
  ABI_588fcee05e9e,
  super::layouts_001::Layout_6b6e49270d9d
);
impl Binding for Binding_588fcee05e9e {
  const SPEC: BindingSpec = SPEC_588fcee05e9e;
}

pub struct Binding_e9bb2d2c6f1d;
pub const ID_e9bb2d2c6f1d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ChocoboTaxiManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ChocoboTaxiManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.ChocoboTaxiManager*"
);
pub const ABI_e9bb2d2c6f1d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xe8, 0xb4, 0xbe, 0xac, 0x0c, 0x8d, 0x16, 0x5d, 0x7b, 0x8d, 0x6b, 0x5b, 0x25, 0xa7, 0x72, 0x4b, 0xc6, 0xe6,
  0xa1, 0x88, 0x68, 0x49, 0x3a, 0x1a, 0xa7, 0xb0, 0xca, 0x9d, 0x7d, 0x87, 0x29
]);
pub const SPEC_e9bb2d2c6f1d: BindingSpec = BindingSpec::new(
  ID_e9bb2d2c6f1d,
  BindingKind::Static,
  ABI_e9bb2d2c6f1d,
  super::layouts_001::Layout_8d52718c8a18
);
impl Binding for Binding_e9bb2d2c6f1d {
  const SPEC: BindingSpec = SPEC_e9bb2d2c6f1d;
}

pub struct Binding_492172921786;
pub const ID_492172921786: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ColliderProvider",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ColliderProvider.Instance~FFXIVClientStructs.FFXIV.Client.Game.ColliderProvider*"
);
pub const ABI_492172921786: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0x35, 0xb1, 0x92, 0xc9, 0x0e, 0xd7, 0x18, 0x23, 0xf6, 0x94, 0x9d, 0x0e, 0x5a, 0xdf, 0x08, 0xb5, 0x84, 0x22,
  0x93, 0x18, 0xab, 0xf2, 0x40, 0xc7, 0xfc, 0xc8, 0x75, 0x60, 0xe8, 0x16, 0xc4
]);
pub const SPEC_492172921786: BindingSpec = BindingSpec::new(
  ID_492172921786,
  BindingKind::Static,
  ABI_492172921786,
  super::layouts_001::Layout_3343782645f2
);
impl Binding for Binding_492172921786 {
  const SPEC: BindingSpec = SPEC_492172921786;
}

pub struct Binding_145e4612c0b1;
pub const ID_145e4612c0b1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Conditions",
  "HasPermission",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Conditions.HasPermission(System.UInt32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_145e4612c0b1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x43, 0x47, 0xe4, 0x61, 0x6b, 0x75, 0x51, 0x01, 0x96, 0xfe, 0x20, 0x16, 0x97, 0xbe, 0xef, 0x9f, 0x35, 0x13,
  0x44, 0xad, 0x1b, 0x67, 0xc6, 0xfb, 0xca, 0xec, 0x2d, 0x7a, 0xfd, 0x73, 0x42
]);
pub const SPEC_145e4612c0b1: BindingSpec = BindingSpec::new(
  ID_145e4612c0b1,
  BindingKind::Direct,
  ABI_145e4612c0b1,
  super::layouts_001::Layout_3fe33d35846b
);
impl Binding for Binding_145e4612c0b1 {
  const SPEC: BindingSpec = SPEC_145e4612c0b1;
}

pub struct Binding_c55cdb79d3f0;
pub const ID_c55cdb79d3f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Conditions",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Conditions.Instance~FFXIVClientStructs.FFXIV.Client.Game.Conditions*"
);
pub const ABI_c55cdb79d3f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x12, 0x13, 0x46, 0x00, 0x4b, 0xe8, 0x47, 0x36, 0x69, 0xca, 0x99, 0x81, 0x6a, 0x75, 0xf1, 0x71, 0xc6, 0x00,
  0xd2, 0xbc, 0x43, 0x30, 0x55, 0xbe, 0x13, 0x42, 0x64, 0xa3, 0x50, 0x91, 0x5e
]);
pub const SPEC_c55cdb79d3f0: BindingSpec = BindingSpec::new(
  ID_c55cdb79d3f0,
  BindingKind::Static,
  ABI_c55cdb79d3f0,
  super::layouts_001::Layout_3fe33d35846b
);
impl Binding for Binding_c55cdb79d3f0 {
  const SPEC: BindingSpec = SPEC_c55cdb79d3f0;
}

pub struct Binding_3da7c0e142f6;
pub const ID_3da7c0e142f6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryManager",
  "HasItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryManager.HasItemId(System.UInt32)~System.Boolean"
);
pub const ABI_3da7c0e142f6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0xd8, 0xc1, 0x36, 0x25, 0x11, 0xbc, 0x40, 0x97, 0xa9, 0xf7, 0x4c, 0xb1, 0x03, 0x2b, 0x80, 0x3b, 0x1d, 0x51,
  0x29, 0x6c, 0xc0, 0x6e, 0x04, 0xad, 0xa4, 0x63, 0xe5, 0x4e, 0x93, 0x06, 0x73
]);
pub const SPEC_3da7c0e142f6: BindingSpec = BindingSpec::new(
  ID_3da7c0e142f6,
  BindingKind::Direct,
  ABI_3da7c0e142f6,
  super::layouts_001::Layout_899cd9047f3c
);
impl Binding for Binding_3da7c0e142f6 {
  const SPEC: BindingSpec = SPEC_3da7c0e142f6;
}

pub struct Binding_22e2dbe7bbdf;
pub const ID_22e2dbe7bbdf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryManager*"
);
pub const ABI_22e2dbe7bbdf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x98, 0xbc, 0x4f, 0x7e, 0x50, 0xbe, 0x88, 0x48, 0xf5, 0xbb, 0xc6, 0xaa, 0x6e, 0x48, 0x31, 0x1d, 0xd7, 0x1e,
  0x84, 0xa1, 0xa8, 0x06, 0x5b, 0x6b, 0x68, 0xa7, 0x3c, 0x58, 0x34, 0xf0, 0x32
]);
pub const SPEC_22e2dbe7bbdf: BindingSpec = BindingSpec::new(
  ID_22e2dbe7bbdf,
  BindingKind::Static,
  ABI_22e2dbe7bbdf,
  super::layouts_001::Layout_899cd9047f3c
);
impl Binding for Binding_22e2dbe7bbdf {
  const SPEC: BindingSpec = SPEC_22e2dbe7bbdf;
}

pub struct Binding_ca31cba9bf14;
pub const ID_ca31cba9bf14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryProvider",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider*"
);
pub const ABI_ca31cba9bf14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x3d, 0xf4, 0xc3, 0x3a, 0x11, 0x52, 0x3c, 0x1e, 0x3c, 0x1c, 0x82, 0x29, 0x36, 0x80, 0x61, 0xd4, 0x63, 0xc3,
  0xab, 0x27, 0x04, 0x7d, 0xf2, 0x2e, 0x08, 0x71, 0x8f, 0xf0, 0x6d, 0x10, 0x8f
]);
pub const SPEC_ca31cba9bf14: BindingSpec = BindingSpec::new(
  ID_ca31cba9bf14,
  BindingKind::Virtual,
  ABI_ca31cba9bf14,
  super::layouts_001::Layout_d2a794c4e529
);
impl Binding for Binding_ca31cba9bf14 {
  const SPEC: BindingSpec = SPEC_ca31cba9bf14;
}

pub struct Binding_e27c0362153c;
pub const ID_e27c0362153c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryProvider",
  "HasItemId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider.HasItemId(System.UInt32)~System.Boolean"
);
pub const ABI_e27c0362153c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0xd8, 0xea, 0x62, 0x54, 0xe5, 0x9a, 0x05, 0x73, 0x3e, 0xe7, 0x5b, 0xb8, 0x83, 0xdf, 0x99, 0x64, 0x05, 0x50,
  0xaf, 0x19, 0x6a, 0xf9, 0xa5, 0x28, 0x58, 0xdc, 0xde, 0xde, 0x02, 0xd0, 0x8c
]);
pub const SPEC_e27c0362153c: BindingSpec = BindingSpec::new(
  ID_e27c0362153c,
  BindingKind::Direct,
  ABI_e27c0362153c,
  super::layouts_001::Layout_d2a794c4e529
);
impl Binding for Binding_e27c0362153c {
  const SPEC: BindingSpec = SPEC_e27c0362153c;
}

pub struct Binding_261a94d3fb35;
pub const ID_261a94d3fb35: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryProvider",
  "IsValidTerritoryType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider.IsValidTerritoryType(System.UInt16)~System.Boolean"
);
pub const ABI_261a94d3fb35: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0x5a, 0x1e, 0x9a, 0xcb, 0x26, 0x6d, 0x76, 0x0a, 0x94, 0xc9, 0xa7, 0x5e, 0x75, 0xcb, 0x21, 0x50, 0x00, 0x33,
  0x6f, 0xff, 0xab, 0x29, 0xc6, 0x1a, 0x79, 0x71, 0xbb, 0x32, 0xe0, 0x47, 0x7a
]);
pub const SPEC_261a94d3fb35: BindingSpec = BindingSpec::new(
  ID_261a94d3fb35,
  BindingKind::Virtual,
  ABI_261a94d3fb35,
  super::layouts_001::Layout_d2a794c4e529
);
impl Binding for Binding_261a94d3fb35 {
  const SPEC: BindingSpec = SPEC_261a94d3fb35;
}

pub struct Binding_9ef9cbaf62c3;
pub const ID_9ef9cbaf62c3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryProvider",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider.Setup"
);
pub const ABI_9ef9cbaf62c3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x85, 0x4c, 0xf5, 0x1c, 0xb8, 0x9f, 0xc1, 0x46, 0xee, 0x4c, 0x84, 0xd9, 0x65, 0xc3, 0xdc, 0xfc, 0xf6, 0xbd,
  0x5e, 0x70, 0x97, 0x8e, 0xf3, 0x7f, 0xc8, 0xe0, 0x90, 0xa9, 0xaf, 0xed, 0x20
]);
pub const SPEC_9ef9cbaf62c3: BindingSpec = BindingSpec::new(
  ID_9ef9cbaf62c3,
  BindingKind::Virtual,
  ABI_9ef9cbaf62c3,
  super::layouts_001::Layout_d2a794c4e529
);
impl Binding for Binding_9ef9cbaf62c3 {
  const SPEC: BindingSpec = SPEC_9ef9cbaf62c3;
}

pub struct Binding_6aef7c36afdd;
pub const ID_6aef7c36afdd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentInventoryProvider",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentInventoryProvider.Update"
);
pub const ABI_6aef7c36afdd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0xce, 0x3a, 0x61, 0x45, 0x0c, 0x18, 0x56, 0x73, 0xb7, 0x49, 0xf3, 0x87, 0x15, 0xb0, 0x15, 0x31, 0x07, 0x1f,
  0x7d, 0x95, 0x23, 0xad, 0x84, 0x26, 0xee, 0x0a, 0x88, 0x14, 0x04, 0x3c, 0x6a
]);
pub const SPEC_6aef7c36afdd: BindingSpec = BindingSpec::new(
  ID_6aef7c36afdd,
  BindingKind::Virtual,
  ABI_6aef7c36afdd,
  super::layouts_001::Layout_d2a794c4e529
);
impl Binding for Binding_6aef7c36afdd {
  const SPEC: BindingSpec = SPEC_6aef7c36afdd;
}

pub struct Binding_fe68ae202a01;
pub const ID_fe68ae202a01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ContentsReplayManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ContentsReplayManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.ContentsReplayManager*"
);
pub const ABI_fe68ae202a01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0xf9, 0x2d, 0xb4, 0x45, 0x52, 0x0d, 0x8d, 0x2f, 0xc4, 0x91, 0x3d, 0x80, 0xfa, 0x3d, 0x79, 0x6f, 0x21, 0xfb,
  0x9c, 0xe6, 0xe1, 0x5a, 0x30, 0xd1, 0xc9, 0x1b, 0x8d, 0x3d, 0xd1, 0x25, 0x59
]);
pub const SPEC_fe68ae202a01: BindingSpec = BindingSpec::new(
  ID_fe68ae202a01,
  BindingKind::Static,
  ABI_fe68ae202a01,
  super::layouts_001::Layout_74b4d2d602d0
);
impl Binding for Binding_fe68ae202a01 {
  const SPEC: BindingSpec = SPEC_fe68ae202a01;
}

pub struct Binding_ccd912cde0d0;
pub const ID_ccd912cde0d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "ActionTimelineSequencer",
  "GetSlotSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.ActionTimelineSequencer.GetSlotSpeed(System.UInt32)~System.Single"
);
pub const ABI_ccd912cde0d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x44, 0xc6, 0x89, 0x52, 0x5d, 0x4d, 0x73, 0xdf, 0x8b, 0x34, 0x35, 0x10, 0x7d, 0xdf, 0xbf, 0xa7, 0xce, 0x8a,
  0x8e, 0xf0, 0x31, 0x69, 0x2a, 0x38, 0x60, 0x82, 0x74, 0x09, 0x50, 0xbb, 0x23
]);
pub const SPEC_ccd912cde0d0: BindingSpec = BindingSpec::new(
  ID_ccd912cde0d0,
  BindingKind::Direct,
  ABI_ccd912cde0d0,
  super::layouts_001::Layout_18af00004736
);
impl Binding for Binding_ccd912cde0d0 {
  const SPEC: BindingSpec = SPEC_ccd912cde0d0;
}

pub struct Binding_aa7e6390098f;
pub const ID_aa7e6390098f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "ActionTimelineSequencer",
  "GetSlotTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.ActionTimelineSequencer.GetSlotTimeline(System.UInt32)~System.UInt16"
);
pub const ABI_aa7e6390098f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0x2f, 0xed, 0xea, 0xa8, 0x38, 0x35, 0x9b, 0x80, 0x67, 0xfd, 0x07, 0xed, 0xaf, 0x4f, 0x38, 0xfa, 0xe9, 0xd1,
  0x64, 0xbe, 0x6f, 0xd7, 0x8f, 0xf9, 0x6f, 0xac, 0xfc, 0xfc, 0x8b, 0x60, 0xce
]);
pub const SPEC_aa7e6390098f: BindingSpec = BindingSpec::new(
  ID_aa7e6390098f,
  BindingKind::Direct,
  ABI_aa7e6390098f,
  super::layouts_001::Layout_18af00004736
);
impl Binding for Binding_aa7e6390098f {
  const SPEC: BindingSpec = SPEC_aa7e6390098f;
}

pub struct Binding_5d547ed8f76b;
pub const ID_5d547ed8f76b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "ActionTimelineSequencer",
  "PlayTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.ActionTimelineSequencer.PlayTimeline(System.UInt16,System.Void*)"
);
pub const ABI_5d547ed8f76b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0x3f, 0x58, 0x8d, 0xd4, 0x1f, 0xd8, 0xb4, 0x6f, 0x24, 0x2d, 0x95, 0xcd, 0x3e, 0x05, 0x1f, 0x38, 0x53, 0xdb,
  0xbc, 0xe5, 0x44, 0x97, 0xce, 0x2d, 0x4f, 0xfc, 0xf0, 0x33, 0x3c, 0xa2, 0xcb
]);
pub const SPEC_5d547ed8f76b: BindingSpec = BindingSpec::new(
  ID_5d547ed8f76b,
  BindingKind::Direct,
  ABI_5d547ed8f76b,
  super::layouts_001::Layout_18af00004736
);
impl Binding for Binding_5d547ed8f76b {
  const SPEC: BindingSpec = SPEC_5d547ed8f76b;
}

pub struct Binding_710a002737b7;
pub const ID_710a002737b7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "ActionTimelineSequencer",
  "SetSlotSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.ActionTimelineSequencer.SetSlotSpeed(System.UInt32,System.Single)"
);
pub const ABI_710a002737b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x12, 0xcc, 0x03, 0xd4, 0x41, 0xbe, 0x23, 0x63, 0xa5, 0xde, 0x54, 0x6f, 0x55, 0x8c, 0x73, 0x6a, 0x6a, 0xdb,
  0x6f, 0x98, 0x81, 0x58, 0x08, 0x6e, 0x76, 0xb5, 0x5b, 0x11, 0x9e, 0x57, 0x47
]);
pub const SPEC_710a002737b7: BindingSpec = BindingSpec::new(
  ID_710a002737b7,
  BindingKind::Direct,
  ABI_710a002737b7,
  super::layouts_001::Layout_18af00004736
);
impl Binding for Binding_710a002737b7 {
  const SPEC: BindingSpec = SPEC_710a002737b7;
}

pub struct Binding_e864c6ade8d1;
pub const ID_e864c6ade8d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "ActionTimelineSequencer",
  "SetSlotTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.ActionTimelineSequencer.SetSlotTimeline(System.UInt32,System.UInt16)"
);
pub const ABI_e864c6ade8d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xc9, 0x15, 0x31, 0xc4, 0xe2, 0x31, 0xb9, 0xb1, 0xf7, 0xa7, 0xe8, 0x8a, 0x52, 0x71, 0xbb, 0x98, 0x2d, 0x75,
  0x93, 0x26, 0xdc, 0x67, 0x35, 0xc3, 0x59, 0x4a, 0xb7, 0x35, 0xde, 0x33, 0x93
]);
pub const SPEC_e864c6ade8d1: BindingSpec = BindingSpec::new(
  ID_e864c6ade8d1,
  BindingKind::Direct,
  ABI_e864c6ade8d1,
  super::layouts_001::Layout_18af00004736
);
impl Binding for Binding_e864c6ade8d1 {
  const SPEC: BindingSpec = SPEC_e864c6ade8d1;
}

pub struct Binding_e3f072e39df9;
pub const ID_e3f072e39df9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "CameraManager",
  "GetActiveCamera",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.CameraManager.GetActiveCamera~FFXIVClientStructs.FFXIV.Client.Game.Camera*"
);
pub const ABI_e3f072e39df9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x44, 0xb0, 0x1a, 0x67, 0x07, 0x0c, 0xa3, 0xe2, 0xac, 0x7e, 0x56, 0xc9, 0xaf, 0xf1, 0x17, 0x46, 0x0c, 0xaa,
  0x21, 0x35, 0x74, 0x84, 0x26, 0xe0, 0xec, 0xdc, 0x0d, 0x64, 0x5a, 0x60, 0x06
]);
pub const SPEC_e3f072e39df9: BindingSpec = BindingSpec::new(
  ID_e3f072e39df9,
  BindingKind::Direct,
  ABI_e3f072e39df9,
  super::layouts_001::Layout_b48e5d9011ca
);
impl Binding for Binding_e3f072e39df9 {
  const SPEC: BindingSpec = SPEC_e3f072e39df9;
}

pub struct Binding_cf74d9b555fc;
pub const ID_cf74d9b555fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "Control",
  "CreateSpectatorControl",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.Control.CreateSpectatorControl"
);
pub const ABI_cf74d9b555fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xe3, 0xef, 0x4d, 0x12, 0x3f, 0x67, 0x9d, 0xfa, 0x8e, 0xcc, 0x8f, 0x84, 0xde, 0x46, 0x16, 0xc5, 0xda, 0x5e,
  0x57, 0x30, 0x07, 0x74, 0x26, 0xee, 0x50, 0xc3, 0xd5, 0x86, 0xfa, 0x30, 0x54
]);
pub const SPEC_cf74d9b555fc: BindingSpec = BindingSpec::new(
  ID_cf74d9b555fc,
  BindingKind::Direct,
  ABI_cf74d9b555fc,
  super::layouts_001::Layout_6e802c0ba7ac
);
impl Binding for Binding_cf74d9b555fc {
  const SPEC: BindingSpec = SPEC_cf74d9b555fc;
}

pub struct Binding_14c22c60e2f1;
pub const ID_14c22c60e2f1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "Control",
  "FreeSpectatorControl",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.Control.FreeSpectatorControl"
);
pub const ABI_14c22c60e2f1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xf8, 0xff, 0xbd, 0x36, 0x61, 0x3a, 0x10, 0x68, 0xf2, 0x36, 0x0c, 0x62, 0x69, 0xee, 0x85, 0x2f, 0xf4, 0x5d,
  0x9b, 0x0a, 0x65, 0x84, 0x0c, 0x4e, 0x56, 0xb8, 0x26, 0x89, 0x93, 0x0b, 0x34
]);
pub const SPEC_14c22c60e2f1: BindingSpec = BindingSpec::new(
  ID_14c22c60e2f1,
  BindingKind::Direct,
  ABI_14c22c60e2f1,
  super::layouts_001::Layout_6e802c0ba7ac
);
impl Binding for Binding_14c22c60e2f1 {
  const SPEC: BindingSpec = SPEC_14c22c60e2f1;
}

pub struct Binding_840d00bde4be;
pub const ID_840d00bde4be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "Control",
  "GetLocalPlayer",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.Control.GetLocalPlayer~FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*"
);
pub const ABI_840d00bde4be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0xce, 0xf6, 0xe2, 0xc6, 0xa5, 0x25, 0xe3, 0x17, 0xee, 0x24, 0x52, 0x2d, 0xbe, 0xfa, 0x06, 0xc0, 0xc8, 0x83,
  0x09, 0xdf, 0xff, 0x74, 0xe4, 0x09, 0x70, 0xaf, 0x4c, 0x97, 0xca, 0x2e, 0xe5
]);
pub const SPEC_840d00bde4be: BindingSpec = BindingSpec::new(
  ID_840d00bde4be,
  BindingKind::Static,
  ABI_840d00bde4be,
  super::layouts_001::Layout_6e802c0ba7ac
);
impl Binding for Binding_840d00bde4be {
  const SPEC: BindingSpec = SPEC_840d00bde4be;
}

pub struct Binding_a24b1984104c;
pub const ID_a24b1984104c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "Control",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.Control.Instance~FFXIVClientStructs.FFXIV.Client.Game.Control.Control*"
);
pub const ABI_a24b1984104c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0xcb, 0xcd, 0xad, 0x73, 0x2d, 0xbf, 0xe8, 0xf4, 0xd1, 0x94, 0x03, 0xca, 0xbe, 0x7f, 0x15, 0x12, 0x15, 0x86,
  0x6a, 0xfe, 0x4f, 0x33, 0x2d, 0x69, 0xf4, 0x46, 0x5f, 0x4d, 0x3f, 0x7e, 0x9c
]);
pub const SPEC_a24b1984104c: BindingSpec = BindingSpec::new(
  ID_a24b1984104c,
  BindingKind::Static,
  ABI_a24b1984104c,
  super::layouts_001::Layout_6e802c0ba7ac
);
impl Binding for Binding_a24b1984104c {
  const SPEC: BindingSpec = SPEC_a24b1984104c;
}

pub struct Binding_dc87ad0ef70b;
pub const ID_dc87ad0ef70b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteController",
  "GetPoseKind",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.GetPoseKind~System.Int32"
);
pub const ABI_dc87ad0ef70b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xa2, 0x31, 0xeb, 0x7d, 0x73, 0x27, 0x9f, 0xe9, 0x62, 0xe7, 0x0a, 0x05, 0xce, 0x65, 0x0b, 0xa6, 0xfc, 0xbf,
  0xc2, 0x20, 0x57, 0x56, 0xe7, 0xca, 0x25, 0xc1, 0xdc, 0xce, 0xf1, 0x85, 0x47
]);
pub const SPEC_dc87ad0ef70b: BindingSpec = BindingSpec::new(
  ID_dc87ad0ef70b,
  BindingKind::Direct,
  ABI_dc87ad0ef70b,
  super::layouts_001::Layout_6ff3d0788dbf
);
impl Binding for Binding_dc87ad0ef70b {
  const SPEC: BindingSpec = SPEC_dc87ad0ef70b;
}

pub struct Binding_92bd4cb5ba07;
pub const ID_92bd4cb5ba07: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteController",
  "IsEmoting",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.IsEmoting~System.Boolean"
);
pub const ABI_92bd4cb5ba07: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xea, 0x89, 0xca, 0x95, 0xc8, 0x3b, 0x68, 0x81, 0x57, 0x95, 0x96, 0x3d, 0xaf, 0x02, 0x93, 0x81, 0x6d, 0x96,
  0x66, 0xb0, 0xb3, 0xa1, 0xc3, 0xf5, 0x25, 0xd9, 0x35, 0xb5, 0xe3, 0xe5, 0x8d
]);
pub const SPEC_92bd4cb5ba07: BindingSpec = BindingSpec::new(
  ID_92bd4cb5ba07,
  BindingKind::Direct,
  ABI_92bd4cb5ba07,
  super::layouts_001::Layout_6ff3d0788dbf
);
impl Binding for Binding_92bd4cb5ba07 {
  const SPEC: BindingSpec = SPEC_92bd4cb5ba07;
}

pub struct Binding_74d2d23c0de9;
pub const ID_74d2d23c0de9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteController",
  "IsInEmoteLoop",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.IsInEmoteLoop~System.Boolean"
);
pub const ABI_74d2d23c0de9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x2c, 0x7d, 0x55, 0xf1, 0xf6, 0x21, 0x1f, 0x78, 0x84, 0x05, 0x0a, 0x38, 0xad, 0x53, 0xb3, 0xd3, 0x25, 0xe1,
  0xa1, 0x77, 0xd5, 0xbe, 0x48, 0xfe, 0xbe, 0xa4, 0xf4, 0x79, 0x35, 0xbe, 0xb9
]);
pub const SPEC_74d2d23c0de9: BindingSpec = BindingSpec::new(
  ID_74d2d23c0de9,
  BindingKind::Direct,
  ABI_74d2d23c0de9,
  super::layouts_001::Layout_6ff3d0788dbf
);
impl Binding for Binding_74d2d23c0de9 {
  const SPEC: BindingSpec = SPEC_74d2d23c0de9;
}

pub struct Binding_94c2a7848d1f;
pub const ID_94c2a7848d1f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteController",
  "PlayEmote",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.PlayEmote(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.PlayEmoteOption*)~System.Boolean"
);
pub const ABI_94c2a7848d1f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x42, 0x23, 0x97, 0x30, 0x2f, 0x59, 0x09, 0x33, 0xba, 0x28, 0xb5, 0xab, 0x4d, 0x2e, 0x6c, 0x08, 0x51, 0x77,
  0x9b, 0x89, 0xd6, 0x50, 0xde, 0x95, 0x85, 0x6d, 0x9b, 0x3e, 0x2e, 0x3d, 0xfc
]);
pub const SPEC_94c2a7848d1f: BindingSpec = BindingSpec::new(
  ID_94c2a7848d1f,
  BindingKind::Direct,
  ABI_94c2a7848d1f,
  super::layouts_001::Layout_6ff3d0788dbf
);
impl Binding for Binding_94c2a7848d1f {
  const SPEC: BindingSpec = SPEC_94c2a7848d1f;
}

pub struct Binding_222e05b36e67;
pub const ID_222e05b36e67: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteController",
  "TryGetEmoteDetails",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.TryGetEmoteDetails(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.EmoteDetails*)~System.Boolean"
);
pub const ABI_222e05b36e67: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0x48, 0x16, 0xc5, 0x62, 0xfb, 0xd6, 0xd8, 0x5d, 0x37, 0xee, 0x1b, 0xf2, 0xea, 0xa8, 0x3c, 0x32, 0xc1, 0xe8,
  0x8a, 0x75, 0xd9, 0x9f, 0x1c, 0xe0, 0xad, 0xd3, 0x00, 0x8b, 0x3f, 0x77, 0xc2
]);
pub const SPEC_222e05b36e67: BindingSpec = BindingSpec::new(
  ID_222e05b36e67,
  BindingKind::Direct,
  ABI_222e05b36e67,
  super::layouts_001::Layout_6ff3d0788dbf
);
impl Binding for Binding_222e05b36e67 {
  const SPEC: BindingSpec = SPEC_222e05b36e67;
}

pub struct Binding_288666412fda;
pub const ID_288666412fda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteManager",
  "CanExecuteEmote",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteManager.CanExecuteEmote(System.UInt16)~System.Boolean"
);
pub const ABI_288666412fda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x26, 0x88, 0x80, 0x1c, 0x57, 0x4f, 0x4b, 0xda, 0x53, 0x46, 0x18, 0xd6, 0x37, 0x23, 0xd2, 0xe2, 0xb9, 0x0a,
  0xec, 0x63, 0x89, 0x07, 0x83, 0xbc, 0x08, 0x7f, 0x0e, 0x55, 0x47, 0xcd, 0xc9
]);
pub const SPEC_288666412fda: BindingSpec = BindingSpec::new(
  ID_288666412fda,
  BindingKind::Direct,
  ABI_288666412fda,
  super::layouts_001::Layout_2df5e222ef2f
);
impl Binding for Binding_288666412fda {
  const SPEC: BindingSpec = SPEC_288666412fda;
}

pub struct Binding_5a73e28f4a90;
pub const ID_5a73e28f4a90: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteManager",
  "ExecuteEmote",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteManager.ExecuteEmote(System.UInt16,FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteController.PlayEmoteOption*)~System.Boolean"
);
pub const ABI_5a73e28f4a90: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x10, 0xeb, 0x33, 0x63, 0xbb, 0x76, 0xa3, 0xac, 0x08, 0x96, 0xc0, 0x19, 0xc6, 0x49, 0xd1, 0x19, 0x6e, 0x62,
  0x78, 0x43, 0x01, 0x98, 0x75, 0x3c, 0x98, 0xa8, 0x6e, 0xd8, 0x73, 0xd3, 0x42
]);
pub const SPEC_5a73e28f4a90: BindingSpec = BindingSpec::new(
  ID_5a73e28f4a90,
  BindingKind::Direct,
  ABI_5a73e28f4a90,
  super::layouts_001::Layout_2df5e222ef2f
);
impl Binding for Binding_5a73e28f4a90 {
  const SPEC: BindingSpec = SPEC_5a73e28f4a90;
}

pub struct Binding_fab799df3b12;
pub const ID_fab799df3b12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "EmoteManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Control.EmoteManager*"
);
pub const ABI_fab799df3b12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x60, 0x84, 0xa6, 0x37, 0xe3, 0x1c, 0xf0, 0x5e, 0x2d, 0x23, 0xe8, 0x3b, 0xff, 0x32, 0x1d, 0x3a, 0x98, 0x05,
  0xa2, 0x22, 0x38, 0xbd, 0xcf, 0xbc, 0x29, 0x86, 0x48, 0x06, 0xcd, 0xb9, 0x9b
]);
pub const SPEC_fab799df3b12: BindingSpec = BindingSpec::new(
  ID_fab799df3b12,
  BindingKind::Static,
  ABI_fab799df3b12,
  super::layouts_001::Layout_2df5e222ef2f
);
impl Binding for Binding_fab799df3b12 {
  const SPEC: BindingSpec = SPEC_fab799df3b12;
}

pub struct Binding_05f1494e86c9;
pub const ID_05f1494e86c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "InputManager",
  "GetMouseButtonHoldState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.InputManager.GetMouseButtonHoldState~FFXIVClientStructs.FFXIV.Client.Game.Control.InputManager.MouseButtonHoldState*"
);
pub const ABI_05f1494e86c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x7a, 0x2f, 0x9c, 0x20, 0x5a, 0xc0, 0xb7, 0x1c, 0x73, 0x3b, 0xd1, 0xc4, 0x45, 0xa9, 0x56, 0xd1, 0x76, 0xd9,
  0x9b, 0x5d, 0xfe, 0x4e, 0x43, 0x94, 0x3b, 0xea, 0x3b, 0x42, 0xd0, 0x4e, 0xdf
]);
pub const SPEC_05f1494e86c9: BindingSpec = BindingSpec::new(
  ID_05f1494e86c9,
  BindingKind::Static,
  ABI_05f1494e86c9,
  super::layouts_001::Layout_cbc44d0a1c56
);
impl Binding for Binding_05f1494e86c9 {
  const SPEC: BindingSpec = SPEC_05f1494e86c9;
}

pub struct Binding_862ad92bc4b6;
pub const ID_862ad92bc4b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "InputManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.InputManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Control.InputManager*"
);
pub const ABI_862ad92bc4b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x6f, 0xc7, 0x37, 0x63, 0x7a, 0xdc, 0x26, 0x20, 0xa9, 0x1f, 0x4d, 0xd2, 0x55, 0xb2, 0xa3, 0x34, 0xf2, 0x0b,
  0xf0, 0x0b, 0x8a, 0xe1, 0x22, 0xd2, 0x2a, 0x29, 0x0a, 0xa1, 0x7c, 0x07, 0xbc
]);
pub const SPEC_862ad92bc4b6: BindingSpec = BindingSpec::new(
  ID_862ad92bc4b6,
  BindingKind::Static,
  ABI_862ad92bc4b6,
  super::layouts_001::Layout_cbc44d0a1c56
);
impl Binding for Binding_862ad92bc4b6 {
  const SPEC: BindingSpec = SPEC_862ad92bc4b6;
}

pub struct Binding_415cae627fea;
pub const ID_415cae627fea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "InputManager",
  "IsAutoRunning",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.InputManager.IsAutoRunning~System.Boolean"
);
pub const ABI_415cae627fea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x42, 0xe0, 0x41, 0x8e, 0x2d, 0x35, 0x43, 0xbf, 0x0e, 0xf3, 0x3d, 0xac, 0x32, 0x28, 0x27, 0xe8, 0x32, 0xc7,
  0xbf, 0xde, 0xa0, 0x4c, 0x8c, 0x63, 0x0c, 0x90, 0x74, 0xf7, 0xb9, 0x66, 0xe8
]);
pub const SPEC_415cae627fea: BindingSpec = BindingSpec::new(
  ID_415cae627fea,
  BindingKind::Direct,
  ABI_415cae627fea,
  super::layouts_001::Layout_cbc44d0a1c56
);
impl Binding for Binding_415cae627fea {
  const SPEC: BindingSpec = SPEC_415cae627fea;
}

pub struct Binding_e803678ac1a5;
pub const ID_e803678ac1a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control.MoveControl",
  "MoveController",
  "IsDiving",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.MoveControl.MoveController.IsDiving~System.Boolean"
);
pub const ABI_e803678ac1a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xbc, 0x5b, 0x10, 0x5e, 0x56, 0x4a, 0x3f, 0xc4, 0x0f, 0xe7, 0xe7, 0xf6, 0xce, 0xd0, 0xa2, 0xae, 0x83, 0x6c,
  0x6e, 0xd8, 0x08, 0xac, 0x2c, 0xed, 0x5a, 0xc5, 0x7a, 0xb3, 0x7f, 0xb7, 0x98
]);
pub const SPEC_e803678ac1a5: BindingSpec = BindingSpec::new(
  ID_e803678ac1a5,
  BindingKind::Direct,
  ABI_e803678ac1a5,
  super::layouts_001::Layout_c0a4a2a2d59f
);
impl Binding for Binding_e803678ac1a5 {
  const SPEC: BindingSpec = SPEC_e803678ac1a5;
}

pub struct Binding_bae027c35d34;
pub const ID_bae027c35d34: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control.MoveControl",
  "MoveController",
  "IsFlying",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.MoveControl.MoveController.IsFlying~System.Boolean"
);
pub const ABI_bae027c35d34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x28, 0xef, 0x78, 0x16, 0xae, 0xc7, 0x6c, 0xcd, 0xa1, 0x1b, 0xb2, 0x90, 0x92, 0x49, 0x0e, 0x06, 0x24, 0x00,
  0x06, 0x43, 0xcb, 0xc5, 0x2c, 0xba, 0x82, 0xdc, 0x79, 0x07, 0xdb, 0xc3, 0xf7
]);
pub const SPEC_bae027c35d34: BindingSpec = BindingSpec::new(
  ID_bae027c35d34,
  BindingKind::Direct,
  ABI_bae027c35d34,
  super::layouts_001::Layout_c0a4a2a2d59f
);
impl Binding for Binding_bae027c35d34 {
  const SPEC: BindingSpec = SPEC_bae027c35d34;
}

pub struct Binding_690420417676;
pub const ID_690420417676: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "SpectatorSystem",
  "FocusOnObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.SpectatorSystem.FocusOnObject(System.UInt32)"
);
pub const ABI_690420417676: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0xbc, 0xfb, 0x2f, 0xcd, 0xf2, 0x5f, 0x56, 0x16, 0x50, 0x24, 0xa7, 0x00, 0xef, 0xd5, 0x4a, 0x10, 0x04, 0x78,
  0x01, 0xf5, 0xfe, 0xab, 0x70, 0xd6, 0x97, 0x55, 0x55, 0x54, 0x66, 0xd3, 0x05
]);
pub const SPEC_690420417676: BindingSpec = BindingSpec::new(
  ID_690420417676,
  BindingKind::Direct,
  ABI_690420417676,
  super::layouts_001::Layout_2194a29137a7
);
impl Binding for Binding_690420417676 {
  const SPEC: BindingSpec = SPEC_690420417676;
}

pub struct Binding_1025229f0d80;
pub const ID_1025229f0d80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "SpectatorSystem",
  "FocusOnSpot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.SpectatorSystem.FocusOnSpot(System.UInt32,System.Boolean)"
);
pub const ABI_1025229f0d80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x79, 0x6d, 0x64, 0x1a, 0xe5, 0x5d, 0x5a, 0x5e, 0x9a, 0xaf, 0xd6, 0x10, 0x8c, 0x5f, 0xaa, 0x1b, 0x85, 0x4d,
  0xc6, 0xe8, 0x20, 0xe7, 0x88, 0x7b, 0x4e, 0xe4, 0xa3, 0xc6, 0x74, 0x61, 0x13
]);
pub const SPEC_1025229f0d80: BindingSpec = BindingSpec::new(
  ID_1025229f0d80,
  BindingKind::Direct,
  ABI_1025229f0d80,
  super::layouts_001::Layout_2194a29137a7
);
impl Binding for Binding_1025229f0d80 {
  const SPEC: BindingSpec = SPEC_1025229f0d80;
}

pub struct Binding_acae3b655e04;
pub const ID_acae3b655e04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "GetHardTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.GetHardTarget~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_acae3b655e04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x94, 0xe4, 0x72, 0xaa, 0xd8, 0x33, 0x85, 0xdc, 0x5f, 0x01, 0x94, 0x6b, 0x96, 0x9c, 0x62, 0xf1, 0xb7, 0xd6,
  0xa7, 0xf9, 0x87, 0x40, 0x6d, 0x08, 0xb1, 0xcd, 0x99, 0xee, 0x81, 0x61, 0xc7
]);
pub const SPEC_acae3b655e04: BindingSpec = BindingSpec::new(
  ID_acae3b655e04,
  BindingKind::Direct,
  ABI_acae3b655e04,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_acae3b655e04 {
  const SPEC: BindingSpec = SPEC_acae3b655e04;
}

pub struct Binding_09054905370a;
pub const ID_09054905370a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "GetMouseOverObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.GetMouseOverObject(System.Int32,System.Int32,FFXIVClientStructs.FFXIV.Client.Game.Control.GameObjectArray*,FFXIVClientStructs.FFXIV.Client.Game.Camera*)~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_09054905370a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0xff, 0x8c, 0x20, 0xe3, 0xe5, 0x8b, 0xcc, 0x03, 0x86, 0x9c, 0xa2, 0xb3, 0xf2, 0xec, 0xcb, 0xf6, 0x0e, 0x8e,
  0xc0, 0x9e, 0xac, 0xd8, 0xec, 0xc1, 0x4a, 0x95, 0x0a, 0x74, 0x10, 0xad, 0x27
]);
pub const SPEC_09054905370a: BindingSpec = BindingSpec::new(
  ID_09054905370a,
  BindingKind::Direct,
  ABI_09054905370a,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_09054905370a {
  const SPEC: BindingSpec = SPEC_09054905370a;
}

pub struct Binding_85315db80e10;
pub const ID_85315db80e10: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "GetSoftTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.GetSoftTarget~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_85315db80e10: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x17, 0xa5, 0x46, 0x93, 0xee, 0x91, 0xee, 0x27, 0xd2, 0xc1, 0xde, 0xa0, 0xc9, 0xa2, 0x94, 0x69, 0x4c, 0x45,
  0x09, 0xd9, 0xb0, 0xe9, 0x9e, 0x52, 0x59, 0x0e, 0xb8, 0xdb, 0x55, 0x82, 0x5c
]);
pub const SPEC_85315db80e10: BindingSpec = BindingSpec::new(
  ID_85315db80e10,
  BindingKind::Direct,
  ABI_85315db80e10,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_85315db80e10 {
  const SPEC: BindingSpec = SPEC_85315db80e10;
}

pub struct Binding_92ee26719f50;
pub const ID_92ee26719f50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "GetTargetObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.GetTargetObject~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_92ee26719f50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd5, 0xfd, 0x42, 0xdb, 0x1f, 0xf2, 0x8f, 0x7a, 0xb2, 0x55, 0x2b, 0x1e, 0x62, 0x80, 0xb8, 0x84, 0xe5, 0x7c, 0xdb,
  0x41, 0x3c, 0xbf, 0xd4, 0x3f, 0xf8, 0x94, 0x75, 0xa8, 0x82, 0xca, 0xb8, 0x2b
]);
pub const SPEC_92ee26719f50: BindingSpec = BindingSpec::new(
  ID_92ee26719f50,
  BindingKind::Direct,
  ABI_92ee26719f50,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_92ee26719f50 {
  const SPEC: BindingSpec = SPEC_92ee26719f50;
}

pub struct Binding_6bf4c46fef02;
pub const ID_6bf4c46fef02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "HandleTargetingKeybinds",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.HandleTargetingKeybinds"
);
pub const ABI_6bf4c46fef02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0xc7, 0x64, 0x08, 0xff, 0xec, 0x2f, 0xfe, 0xbe, 0xdc, 0x17, 0x89, 0x1c, 0x25, 0x6c, 0xad, 0x5d, 0x87, 0x11,
  0xac, 0xf7, 0x50, 0x8b, 0xc2, 0x94, 0x6f, 0xdc, 0xe6, 0x27, 0xaa, 0x71, 0x4c
]);
pub const SPEC_6bf4c46fef02: BindingSpec = BindingSpec::new(
  ID_6bf4c46fef02,
  BindingKind::Direct,
  ABI_6bf4c46fef02,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_6bf4c46fef02 {
  const SPEC: BindingSpec = SPEC_6bf4c46fef02;
}

pub struct Binding_a8b898120684;
pub const ID_a8b898120684: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.Instance~FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem*"
);
pub const ABI_a8b898120684: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x23, 0x99, 0xd8, 0x7d, 0x06, 0x5d, 0x6a, 0x5a, 0x61, 0xf7, 0x10, 0x9a, 0xa4, 0xc0, 0x8b, 0x53, 0xc3, 0x22,
  0x9b, 0xfb, 0x77, 0x92, 0x4a, 0x25, 0x48, 0x59, 0x5a, 0xa5, 0x9a, 0xdd, 0xd6
]);
pub const SPEC_a8b898120684: BindingSpec = BindingSpec::new(
  ID_a8b898120684,
  BindingKind::Static,
  ABI_a8b898120684,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_a8b898120684 {
  const SPEC: BindingSpec = SPEC_a8b898120684;
}

pub struct Binding_cca40b6461b9;
pub const ID_cca40b6461b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "InteractWithObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.InteractWithObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.Boolean)~System.UInt64"
);
pub const ABI_cca40b6461b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xd4, 0x80, 0x5d, 0x99, 0xe8, 0x3d, 0x05, 0x1a, 0xd4, 0x06, 0xa8, 0x14, 0x28, 0x88, 0xa9, 0x45, 0x66, 0xe2,
  0xe0, 0x80, 0x61, 0x51, 0xf5, 0x5f, 0x75, 0xf3, 0xc9, 0x79, 0x7d, 0x68, 0xff
]);
pub const SPEC_cca40b6461b9: BindingSpec = BindingSpec::new(
  ID_cca40b6461b9,
  BindingKind::Direct,
  ABI_cca40b6461b9,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_cca40b6461b9 {
  const SPEC: BindingSpec = SPEC_cca40b6461b9;
}

pub struct Binding_7bf319022b9f;
pub const ID_7bf319022b9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "IsObjectInViewRange",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.IsObjectInViewRange(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.Boolean"
);
pub const ABI_7bf319022b9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x64, 0x58, 0x9c, 0x28, 0xb7, 0x59, 0xed, 0x7b, 0xe9, 0x9c, 0x73, 0xed, 0x32, 0x4d, 0x54, 0x79, 0x59, 0xf5,
  0xfa, 0x07, 0xa0, 0x92, 0x0c, 0x17, 0x0e, 0xe8, 0x4e, 0x53, 0xbd, 0x97, 0x84
]);
pub const SPEC_7bf319022b9f: BindingSpec = BindingSpec::new(
  ID_7bf319022b9f,
  BindingKind::Direct,
  ABI_7bf319022b9f,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_7bf319022b9f {
  const SPEC: BindingSpec = SPEC_7bf319022b9f;
}

pub struct Binding_bb3ffb18117a;
pub const ID_bb3ffb18117a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "IsObjectOnScreen",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.IsObjectOnScreen(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.Boolean"
);
pub const ABI_bb3ffb18117a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x16, 0x9c, 0x3d, 0x7d, 0xed, 0x8a, 0x8e, 0xe3, 0xc9, 0x05, 0x1c, 0xd7, 0xe1, 0x19, 0x50, 0xf7, 0x8d, 0x08,
  0xf7, 0x12, 0xd1, 0x05, 0x57, 0xc3, 0xc0, 0x1e, 0xda, 0x36, 0xa5, 0x46, 0x1e
]);
pub const SPEC_bb3ffb18117a: BindingSpec = BindingSpec::new(
  ID_bb3ffb18117a,
  BindingKind::Direct,
  ABI_bb3ffb18117a,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_bb3ffb18117a {
  const SPEC: BindingSpec = SPEC_bb3ffb18117a;
}
