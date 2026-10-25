#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_f7b7225f4441;
pub const ID_f7b7225f4441: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "FindContainingCollidersCheckLayer",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.FindContainingCollidersCheckLayer(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.ColliderList*,System.UInt64,System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_f7b7225f4441: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xc8, 0xe0, 0xb1, 0xbf, 0x44, 0xa0, 0xdf, 0xfd, 0xf4, 0x7c, 0x6c, 0x84, 0x43, 0x4f, 0xb6, 0x25, 0x24, 0xac,
  0x2f, 0x1e, 0x01, 0x07, 0x29, 0xc0, 0x12, 0x42, 0xc3, 0x9e, 0xa7, 0x80, 0xad
]);
pub const SPEC_f7b7225f4441: BindingSpec = BindingSpec::new(
  ID_f7b7225f4441,
  BindingKind::Virtual,
  ABI_f7b7225f4441,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_f7b7225f4441 {
  const SPEC: BindingSpec = SPEC_f7b7225f4441;
}

pub struct Binding_a9dce6c5aba3;
pub const ID_a9dce6c5aba3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "HasLoadingColliders",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.HasLoadingColliders~System.Boolean"
);
pub const ABI_a9dce6c5aba3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x61, 0x18, 0x4d, 0x6f, 0x7e, 0xbe, 0x0c, 0x7c, 0x3a, 0xc5, 0x8b, 0xb2, 0x41, 0x0d, 0x3c, 0xcb, 0x75, 0x08,
  0x4d, 0xed, 0xf3, 0x8f, 0xec, 0x6b, 0x55, 0x0b, 0x65, 0xcb, 0xb0, 0x23, 0xa7
]);
pub const SPEC_a9dce6c5aba3: BindingSpec = BindingSpec::new(
  ID_a9dce6c5aba3,
  BindingKind::Virtual,
  ABI_a9dce6c5aba3,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_a9dce6c5aba3 {
  const SPEC: BindingSpec = SPEC_a9dce6c5aba3;
}

pub struct Binding_cc5f7d43b01d;
pub const ID_cc5f7d43b01d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "Raycast",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.Raycast(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastHit*,System.UInt64,FFXIVClientStructs.FFXIV.Common.Component.BGCollision.RaycastParams*)~System.Boolean"
);
pub const ABI_cc5f7d43b01d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x39, 0xfe, 0x63, 0x88, 0xcb, 0xed, 0xa2, 0x7d, 0xd2, 0x28, 0x70, 0xfd, 0x45, 0x67, 0xbf, 0x8f, 0x20, 0xf0,
  0x5d, 0x68, 0x73, 0x8d, 0xe1, 0x81, 0x9c, 0x3e, 0xac, 0x4e, 0xb2, 0xdc, 0x22
]);
pub const SPEC_cc5f7d43b01d: BindingSpec = BindingSpec::new(
  ID_cc5f7d43b01d,
  BindingKind::Virtual,
  ABI_cc5f7d43b01d,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_cc5f7d43b01d {
  const SPEC: BindingSpec = SPEC_cc5f7d43b01d;
}

pub struct Binding_acc51c13db85;
pub const ID_acc51c13db85: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "RemoveCollider",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.RemoveCollider(FFXIVClientStructs.FFXIV.Common.Component.BGCollision.Collider*)"
);
pub const ABI_acc51c13db85: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x08, 0x2c, 0x29, 0x49, 0x5a, 0xd2, 0x6f, 0xdd, 0x54, 0x56, 0xcb, 0xfb, 0xed, 0xd2, 0xf0, 0x08, 0x18, 0xd3,
  0x13, 0xe3, 0xb2, 0x27, 0x4f, 0x08, 0x7e, 0x19, 0xda, 0x29, 0x7c, 0xd3, 0xca
]);
pub const SPEC_acc51c13db85: BindingSpec = BindingSpec::new(
  ID_acc51c13db85,
  BindingKind::Virtual,
  ABI_acc51c13db85,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_acc51c13db85 {
  const SPEC: BindingSpec = SPEC_acc51c13db85;
}

pub struct Binding_1c0e58edddbd;
pub const ID_1c0e58edddbd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "SetStreamingSphere",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.SetStreamingSphere(System.Single,System.Single,System.Single,System.Single)"
);
pub const ABI_1c0e58edddbd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x2c, 0x56, 0xcf, 0x7e, 0xa2, 0xf5, 0x7e, 0x93, 0x84, 0x40, 0xfb, 0x22, 0x8f, 0x51, 0xbe, 0x7c, 0x4f, 0xf2,
  0xbe, 0xb7, 0x73, 0x33, 0xdb, 0x96, 0x34, 0xbc, 0x42, 0x7a, 0x24, 0x66, 0xd3
]);
pub const SPEC_1c0e58edddbd: BindingSpec = BindingSpec::new(
  ID_1c0e58edddbd,
  BindingKind::Virtual,
  ABI_1c0e58edddbd,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_1c0e58edddbd {
  const SPEC: BindingSpec = SPEC_1c0e58edddbd;
}

pub struct Binding_6cc923504f38;
pub const ID_6cc923504f38: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.BGCollision",
  "SceneWrapper",
  "UpdateColliders",
  "M:FFXIVClientStructs.FFXIV.Common.Component.BGCollision.SceneWrapper.UpdateColliders"
);
pub const ABI_6cc923504f38: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x97, 0x15, 0xa2, 0x25, 0x73, 0x82, 0x03, 0x4b, 0x26, 0xae, 0x4e, 0x64, 0x5d, 0x87, 0x80, 0x9f, 0x4a, 0xe1,
  0xec, 0x09, 0xa6, 0xd5, 0xcf, 0xb5, 0x7d, 0x8c, 0x5d, 0x59, 0x22, 0x49, 0xfb
]);
pub const SPEC_6cc923504f38: BindingSpec = BindingSpec::new(
  ID_6cc923504f38,
  BindingKind::Virtual,
  ABI_6cc923504f38,
  super::layouts_020::Layout_0c03747c8d26
);
impl Binding for Binding_6cc923504f38 {
  const SPEC: BindingSpec = SPEC_6cc923504f38;
}

pub struct Binding_698636893364;
pub const ID_698636893364: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "AllocatorInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.AllocatorInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Environment.AllocatorInterface*"
);
pub const ABI_698636893364: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0xf1, 0x3d, 0x3d, 0x22, 0x05, 0xd4, 0x26, 0x74, 0xba, 0x66, 0xc5, 0x68, 0x3f, 0xe9, 0x73, 0xef, 0x38, 0xc5,
  0xb7, 0x46, 0x2a, 0x19, 0x33, 0xda, 0x10, 0xbe, 0x5a, 0x77, 0x6b, 0x09, 0x0c
]);
pub const SPEC_698636893364: BindingSpec = BindingSpec::new(
  ID_698636893364,
  BindingKind::Virtual,
  ABI_698636893364,
  super::layouts_020::Layout_94ad53ead042
);
impl Binding for Binding_698636893364 {
  const SPEC: BindingSpec = SPEC_698636893364;
}

pub struct Binding_2061579472d9;
pub const ID_2061579472d9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "AllocatorInterface",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.AllocatorInterface.Free``1(``0*)~``0*"
);
pub const ABI_2061579472d9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xed, 0x53, 0x2d, 0xc7, 0x0f, 0x39, 0xa4, 0x1d, 0xa7, 0xee, 0xc7, 0xae, 0x50, 0x3e, 0x90, 0x4e, 0x36, 0x89, 0x27,
  0x8d, 0xad, 0x0e, 0xcf, 0x28, 0x5e, 0xd4, 0x6f, 0xc7, 0x31, 0x0e, 0x56, 0x79
]);
pub const SPEC_2061579472d9: BindingSpec = BindingSpec::new(
  ID_2061579472d9,
  BindingKind::Virtual,
  ABI_2061579472d9,
  super::layouts_020::Layout_94ad53ead042
);
impl Binding for Binding_2061579472d9 {
  const SPEC: BindingSpec = SPEC_2061579472d9;
}

pub struct Binding_f4686caec33a;
pub const ID_f4686caec33a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "AllocatorInterface",
  "MemAlloc",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.AllocatorInterface.MemAlloc``1(System.UInt64)~``0*"
);
pub const ABI_f4686caec33a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xf1, 0x1c, 0x08, 0x1b, 0xe1, 0xbb, 0xa9, 0x4f, 0xe0, 0xc9, 0x77, 0x26, 0xa1, 0x85, 0x1c, 0x71, 0x17, 0x3a,
  0xa4, 0x13, 0xd5, 0xa5, 0xd2, 0xfd, 0x66, 0xf0, 0x9b, 0x0a, 0x28, 0x38, 0x94
]);
pub const SPEC_f4686caec33a: BindingSpec = BindingSpec::new(
  ID_f4686caec33a,
  BindingKind::Virtual,
  ABI_f4686caec33a,
  super::layouts_020::Layout_94ad53ead042
);
impl Binding for Binding_f4686caec33a {
  const SPEC: BindingSpec = SPEC_f4686caec33a;
}

pub struct Binding_8889d61f5498;
pub const ID_8889d61f5498: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "DebugInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.DebugInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Environment.DebugInterface*"
);
pub const ABI_8889d61f5498: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x64, 0x80, 0x6a, 0xea, 0xb6, 0xf2, 0x24, 0x65, 0x03, 0xb2, 0x15, 0x2f, 0xf0, 0x28, 0xc7, 0xbc, 0xf9, 0xa5,
  0x8e, 0xb4, 0xa4, 0x10, 0x6f, 0x0c, 0xa1, 0xe0, 0x81, 0x78, 0x33, 0xda, 0x62
]);
pub const SPEC_8889d61f5498: BindingSpec = BindingSpec::new(
  ID_8889d61f5498,
  BindingKind::Virtual,
  ABI_8889d61f5498,
  super::layouts_020::Layout_3bf47383c628
);
impl Binding for Binding_8889d61f5498 {
  const SPEC: BindingSpec = SPEC_8889d61f5498;
}

pub struct Binding_9dcb27656ad5;
pub const ID_9dcb27656ad5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface*"
);
pub const ABI_9dcb27656ad5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x6f, 0xfc, 0x12, 0x14, 0xff, 0x96, 0xce, 0xe7, 0x54, 0xa5, 0x5b, 0x40, 0x7c, 0xab, 0x17, 0x2b, 0x7e, 0x7c,
  0x7f, 0x66, 0x92, 0x95, 0xf4, 0xa4, 0xf6, 0x4a, 0x2d, 0x35, 0x3a, 0x8d, 0x57
]);
pub const SPEC_9dcb27656ad5: BindingSpec = BindingSpec::new(
  ID_9dcb27656ad5,
  BindingKind::Virtual,
  ABI_9dcb27656ad5,
  super::layouts_020::Layout_1f7efc695b42
);
impl Binding for Binding_9dcb27656ad5 {
  const SPEC: BindingSpec = SPEC_9dcb27656ad5;
}

pub struct Binding_49acafb5ff0b;
pub const ID_49acafb5ff0b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceHandleInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface*"
);
pub const ABI_49acafb5ff0b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0x56, 0x29, 0xea, 0x0f, 0x0a, 0x26, 0x03, 0x65, 0xa9, 0x4b, 0x80, 0x7e, 0x95, 0xec, 0x99, 0x0f, 0x43, 0xd9,
  0x85, 0x96, 0x15, 0xb3, 0xc8, 0x1e, 0xe5, 0x73, 0xf4, 0xa5, 0xf8, 0x9a, 0x79
]);
pub const SPEC_49acafb5ff0b: BindingSpec = BindingSpec::new(
  ID_49acafb5ff0b,
  BindingKind::Virtual,
  ABI_49acafb5ff0b,
  super::layouts_020::Layout_e9c325958e64
);
impl Binding for Binding_49acafb5ff0b {
  const SPEC: BindingSpec = SPEC_49acafb5ff0b;
}

pub struct Binding_cf830843076e;
pub const ID_cf830843076e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceHandleInterface",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface.GetData~System.Byte*"
);
pub const ABI_cf830843076e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0xa9, 0xbc, 0x09, 0xf4, 0xc4, 0xb8, 0xf9, 0xc0, 0x36, 0x91, 0x03, 0x85, 0x01, 0x77, 0x0f, 0x3d, 0x04, 0x30,
  0xeb, 0x60, 0x45, 0x95, 0x36, 0xf9, 0xd1, 0xd9, 0x8a, 0x20, 0xf0, 0xd2, 0xc0
]);
pub const SPEC_cf830843076e: BindingSpec = BindingSpec::new(
  ID_cf830843076e,
  BindingKind::Virtual,
  ABI_cf830843076e,
  super::layouts_020::Layout_e9c325958e64
);
impl Binding for Binding_cf830843076e {
  const SPEC: BindingSpec = SPEC_cf830843076e;
}

pub struct Binding_868fa7382487;
pub const ID_868fa7382487: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceHandleInterface",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface.GetSize~System.UInt32"
);
pub const ABI_868fa7382487: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x70, 0x2a, 0x64, 0xe7, 0xd7, 0xb1, 0x25, 0x93, 0x28, 0xff, 0xa0, 0xae, 0x86, 0x8a, 0xeb, 0x53, 0x08, 0x34,
  0xf5, 0xe0, 0x04, 0xff, 0xc6, 0xd5, 0x57, 0x87, 0xc5, 0xb7, 0xc8, 0x78, 0xc2
]);
pub const SPEC_868fa7382487: BindingSpec = BindingSpec::new(
  ID_868fa7382487,
  BindingKind::Virtual,
  ABI_868fa7382487,
  super::layouts_020::Layout_e9c325958e64
);
impl Binding for Binding_868fa7382487 {
  const SPEC: BindingSpec = SPEC_868fa7382487;
}

pub struct Binding_12f5d3f6a35f;
pub const ID_12f5d3f6a35f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceHandleInterface",
  "IsLoadFail",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface.IsLoadFail~System.Boolean"
);
pub const ABI_12f5d3f6a35f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x75, 0xb6, 0x07, 0x43, 0x7c, 0x55, 0xf5, 0x1d, 0x24, 0x79, 0x17, 0xc6, 0x93, 0x55, 0xc0, 0x10, 0x4c, 0x4a,
  0x17, 0x8b, 0x9d, 0x2d, 0x5a, 0xfd, 0xf1, 0xe1, 0xaa, 0x97, 0x50, 0x2a, 0xbe
]);
pub const SPEC_12f5d3f6a35f: BindingSpec = BindingSpec::new(
  ID_12f5d3f6a35f,
  BindingKind::Virtual,
  ABI_12f5d3f6a35f,
  super::layouts_020::Layout_e9c325958e64
);
impl Binding for Binding_12f5d3f6a35f {
  const SPEC: BindingSpec = SPEC_12f5d3f6a35f;
}

pub struct Binding_f16b96e5b4fa;
pub const ID_f16b96e5b4fa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Environment",
  "ResourceHandleInterface",
  "IsLoadSucceed",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Environment.ResourceInterface.ResourceHandleInterface.IsLoadSucceed~System.Boolean"
);
pub const ABI_f16b96e5b4fa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0xd2, 0x8c, 0x22, 0xc8, 0xdd, 0x92, 0x98, 0x11, 0xb5, 0x83, 0x85, 0xb2, 0x08, 0xda, 0xc6, 0xd7, 0xea, 0xc5,
  0x77, 0x87, 0x47, 0xae, 0xce, 0xea, 0xaf, 0xc8, 0x04, 0x34, 0xc3, 0x41, 0x6a
]);
pub const SPEC_f16b96e5b4fa: BindingSpec = BindingSpec::new(
  ID_f16b96e5b4fa,
  BindingKind::Virtual,
  ABI_f16b96e5b4fa,
  super::layouts_020::Layout_e9c325958e64
);
impl Binding for Binding_f16b96e5b4fa {
  const SPEC: BindingSpec = SPEC_f16b96e5b4fa;
}

pub struct Binding_137a517170ec;
pub const ID_137a517170ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelResourceListener",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelResourceListener.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelResourceListener*"
);
pub const ABI_137a517170ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0xc3, 0xc5, 0x68, 0x0d, 0x0e, 0x35, 0xcc, 0xc2, 0x43, 0x38, 0x4b, 0x77, 0xc5, 0x7e, 0x8a, 0xb6, 0x62, 0x4f,
  0xb3, 0x49, 0xf9, 0xb9, 0xab, 0xb3, 0x56, 0x90, 0x13, 0x5e, 0x20, 0x08, 0xdf
]);
pub const SPEC_137a517170ec: BindingSpec = BindingSpec::new(
  ID_137a517170ec,
  BindingKind::Virtual,
  ABI_137a517170ec,
  super::layouts_020::Layout_7e03f0480374
);
impl Binding for Binding_137a517170ec {
  const SPEC: BindingSpec = SPEC_137a517170ec;
}

pub struct Binding_29ef8b8429c8;
pub const ID_29ef8b8429c8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelResourceListener",
  "OnResourceLoad",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelResourceListener.OnResourceLoad(System.IntPtr)"
);
pub const ABI_29ef8b8429c8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0xd0, 0x5c, 0x97, 0xdf, 0xd1, 0x81, 0x27, 0x4b, 0x8f, 0xe2, 0x91, 0x9d, 0x2e, 0xd3, 0xb5, 0xff, 0xe2, 0x0d,
  0xc6, 0x3f, 0x19, 0x93, 0xe3, 0x84, 0xc0, 0xda, 0xe0, 0x60, 0x18, 0x50, 0xff
]);
pub const SPEC_29ef8b8429c8: BindingSpec = BindingSpec::new(
  ID_29ef8b8429c8,
  BindingKind::Virtual,
  ABI_29ef8b8429c8,
  super::layouts_020::Layout_7e03f0480374
);
impl Binding for Binding_29ef8b8429c8 {
  const SPEC: BindingSpec = SPEC_29ef8b8429c8;
}

pub struct Binding_c06a808c64c8;
pub const ID_c06a808c64c8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "AddWaiter",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.AddWaiter(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter*)~System.Boolean"
);
pub const ABI_c06a808c64c8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0xf2, 0xc7, 0xa7, 0xcd, 0x78, 0xf8, 0x53, 0xb6, 0x39, 0x52, 0x7e, 0xd0, 0x0e, 0xeb, 0xd0, 0x1e, 0x6d, 0x51,
  0x00, 0xa3, 0xb0, 0xb5, 0x99, 0x21, 0x56, 0x1e, 0x84, 0x89, 0x5a, 0xe0, 0x2e
]);
pub const SPEC_c06a808c64c8: BindingSpec = BindingSpec::new(
  ID_c06a808c64c8,
  BindingKind::Direct,
  ABI_c06a808c64c8,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_c06a808c64c8 {
  const SPEC: BindingSpec = SPEC_c06a808c64c8;
}

pub struct Binding_e34373e3df49;
pub const ID_e34373e3df49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "GetAllocatedRowCount",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.GetAllocatedRowCount~System.UInt32"
);
pub const ABI_e34373e3df49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xd7, 0xbb, 0xfc, 0x8f, 0xe0, 0x14, 0xe0, 0xc0, 0xbd, 0xe4, 0xe8, 0x8e, 0xf4, 0x0e, 0x01, 0xb1, 0x33, 0x57,
  0xa4, 0x4d, 0x3d, 0x24, 0x0d, 0xe5, 0x9c, 0xd3, 0xa5, 0x93, 0x9c, 0xd8, 0xb6
]);
pub const SPEC_e34373e3df49: BindingSpec = BindingSpec::new(
  ID_e34373e3df49,
  BindingKind::Direct,
  ABI_e34373e3df49,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_e34373e3df49 {
  const SPEC: BindingSpec = SPEC_e34373e3df49;
}

pub struct Binding_8d70b6c67911;
pub const ID_8d70b6c67911: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "GetRowByDescriptor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.GetRowByDescriptor(FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*,System.UInt32*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_8d70b6c67911: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0xcc, 0x4f, 0x0d, 0x4a, 0x84, 0xa5, 0xf8, 0x2a, 0xf8, 0x7b, 0x26, 0x9a, 0x50, 0x40, 0x8d, 0x28, 0x8f, 0xfc,
  0x5d, 0x2f, 0xbb, 0x2a, 0x20, 0x3c, 0x1a, 0x21, 0x0d, 0x1d, 0x5a, 0xb4, 0x98
]);
pub const SPEC_8d70b6c67911: BindingSpec = BindingSpec::new(
  ID_8d70b6c67911,
  BindingKind::Direct,
  ABI_8d70b6c67911,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_8d70b6c67911 {
  const SPEC: BindingSpec = SPEC_8d70b6c67911;
}

pub struct Binding_52a0373ad661;
pub const ID_52a0373ad661: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "GetRowById",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.GetRowById(System.UInt32,System.UInt32*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_52a0373ad661: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x90, 0x54, 0x06, 0xa3, 0xf3, 0x2c, 0x41, 0xec, 0xbd, 0xec, 0x39, 0x22, 0xeb, 0x26, 0x85, 0x4a, 0x3e, 0xe2,
  0xf3, 0x98, 0xac, 0x01, 0xf1, 0xc8, 0x80, 0x3e, 0x7d, 0x89, 0x21, 0xda, 0x78
]);
pub const SPEC_52a0373ad661: BindingSpec = BindingSpec::new(
  ID_52a0373ad661,
  BindingKind::Direct,
  ABI_52a0373ad661,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_52a0373ad661 {
  const SPEC: BindingSpec = SPEC_52a0373ad661;
}

pub struct Binding_02545cace1f5;
pub const ID_02545cace1f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "GetRowByIndex",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.GetRowByIndex(System.UInt32,FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_02545cace1f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0x6e, 0xa2, 0x51, 0x5b, 0x5f, 0x08, 0x1e, 0x88, 0x6d, 0x29, 0xfa, 0x4d, 0x57, 0x89, 0x0d, 0xcd, 0x82, 0x48,
  0x70, 0x50, 0x5f, 0x87, 0x2a, 0xdd, 0x7f, 0x96, 0x3f, 0x29, 0x6f, 0xac, 0xd8
]);
pub const SPEC_02545cace1f5: BindingSpec = BindingSpec::new(
  ID_02545cace1f5,
  BindingKind::Direct,
  ABI_02545cace1f5,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_02545cace1f5 {
  const SPEC: BindingSpec = SPEC_02545cace1f5;
}

pub struct Binding_284be1415f75;
pub const ID_284be1415f75: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "GetSubRowByDescriptor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.GetSubRowByDescriptor(FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*,System.UInt32*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_284be1415f75: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8a, 0x9f, 0xee, 0x40, 0xe1, 0x78, 0x67, 0x40, 0xc3, 0xaa, 0x2c, 0x23, 0x85, 0xaa, 0x4e, 0x97, 0x03, 0x5b, 0xa0,
  0xf0, 0xea, 0x4e, 0xd3, 0x63, 0xee, 0xac, 0x4e, 0x70, 0x16, 0x3c, 0x30, 0x8d
]);
pub const SPEC_284be1415f75: BindingSpec = BindingSpec::new(
  ID_284be1415f75,
  BindingKind::Direct,
  ABI_284be1415f75,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_284be1415f75 {
  const SPEC: BindingSpec = SPEC_284be1415f75;
}

pub struct Binding_cd5347871e3e;
pub const ID_cd5347871e3e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheet",
  "RemoveWaiter",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet.RemoveWaiter(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter*)"
);
pub const ABI_cd5347871e3e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xa6, 0x07, 0x46, 0x79, 0x45, 0xee, 0x60, 0xf8, 0x18, 0x48, 0xbd, 0xa3, 0x9c, 0x52, 0x8e, 0x57, 0xc5, 0xf4,
  0xd3, 0xf7, 0x65, 0x2a, 0xb5, 0xf8, 0x05, 0xb3, 0xe0, 0x55, 0x38, 0xd2, 0xf1
]);
pub const SPEC_cd5347871e3e: BindingSpec = BindingSpec::new(
  ID_cd5347871e3e,
  BindingKind::Direct,
  ABI_cd5347871e3e,
  super::layouts_020::Layout_63ace1483792
);
impl Binding for Binding_cd5347871e3e {
  const SPEC: BindingSpec = SPEC_cd5347871e3e;
}

pub struct Binding_6acde312f105;
pub const ID_6acde312f105: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter*"
);
pub const ABI_6acde312f105: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0xa0, 0x4a, 0x5f, 0x9e, 0x43, 0x9a, 0x97, 0x88, 0x86, 0x2b, 0xf0, 0x65, 0x17, 0x9d, 0xd5, 0x01, 0xa3, 0x82,
  0x5d, 0x41, 0x75, 0x4b, 0xd8, 0x62, 0xc2, 0xa3, 0x35, 0xf6, 0xf2, 0x77, 0x3b
]);
pub const SPEC_6acde312f105: BindingSpec = BindingSpec::new(
  ID_6acde312f105,
  BindingKind::Virtual,
  ABI_6acde312f105,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_6acde312f105 {
  const SPEC: BindingSpec = SPEC_6acde312f105;
}

pub struct Binding_af4e5bf1a21c;
pub const ID_af4e5bf1a21c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "EnqueueRowLookup",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.EnqueueRowLookup(System.UInt32,System.UInt32)"
);
pub const ABI_af4e5bf1a21c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x67, 0xbe, 0x8a, 0x64, 0xd8, 0xaa, 0x67, 0xa1, 0xd3, 0xa4, 0x3b, 0xff, 0xca, 0x4c, 0x1d, 0x5a, 0x8f, 0xa0,
  0x17, 0x33, 0x70, 0x10, 0xa3, 0x2a, 0x46, 0xcc, 0x6e, 0xae, 0xb2, 0x66, 0xb2
]);
pub const SPEC_af4e5bf1a21c: BindingSpec = BindingSpec::new(
  ID_af4e5bf1a21c,
  BindingKind::Direct,
  ABI_af4e5bf1a21c,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_af4e5bf1a21c {
  const SPEC: BindingSpec = SPEC_af4e5bf1a21c;
}

pub struct Binding_f8044f547e51;
pub const ID_f8044f547e51: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "Prepare",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.Prepare(System.UInt32,System.UInt32)"
);
pub const ABI_f8044f547e51: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x9b, 0xca, 0xdc, 0xa9, 0x5f, 0x70, 0x6a, 0x18, 0x0a, 0xdc, 0xe6, 0xff, 0x8d, 0x25, 0x1e, 0x51, 0xd0, 0x90,
  0xe4, 0xb4, 0x90, 0xb9, 0xc7, 0x59, 0xf9, 0xa6, 0xb7, 0x6e, 0x02, 0xd3, 0xa3
]);
pub const SPEC_f8044f547e51: BindingSpec = BindingSpec::new(
  ID_f8044f547e51,
  BindingKind::Direct,
  ABI_f8044f547e51,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_f8044f547e51 {
  const SPEC: BindingSpec = SPEC_f8044f547e51;
}

pub struct Binding_99ffd796ce01;
pub const ID_99ffd796ce01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "Reset",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.Reset"
);
pub const ABI_99ffd796ce01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x7c, 0x39, 0x9d, 0x08, 0x96, 0x01, 0x74, 0x14, 0xe8, 0x22, 0x2d, 0xfa, 0x57, 0x85, 0xc6, 0x83, 0x75, 0x69,
  0x61, 0xf4, 0x66, 0xff, 0x4d, 0x74, 0x37, 0x06, 0xcc, 0xe4, 0x5d, 0x65, 0xf8
]);
pub const SPEC_99ffd796ce01: BindingSpec = BindingSpec::new(
  ID_99ffd796ce01,
  BindingKind::Direct,
  ABI_99ffd796ce01,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_99ffd796ce01 {
  const SPEC: BindingSpec = SPEC_99ffd796ce01;
}

pub struct Binding_ffed31ec588d;
pub const ID_ffed31ec588d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "SetRowDescriptor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.SetRowDescriptor(System.UInt32,FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*)"
);
pub const ABI_ffed31ec588d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x44, 0x23, 0x65, 0x1d, 0xb6, 0x58, 0x61, 0x72, 0xcf, 0x38, 0xcd, 0xe4, 0x17, 0xc2, 0x08, 0x3c, 0xf4, 0xe7,
  0x1a, 0xf4, 0x6e, 0xc0, 0xc8, 0xf4, 0x34, 0x52, 0x7c, 0xdb, 0x5b, 0xce, 0xfd
]);
pub const SPEC_ffed31ec588d: BindingSpec = BindingSpec::new(
  ID_ffed31ec588d,
  BindingKind::Direct,
  ABI_ffed31ec588d,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_ffed31ec588d {
  const SPEC: BindingSpec = SPEC_ffed31ec588d;
}

pub struct Binding_fab37a9ee342;
pub const ID_fab37a9ee342: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "ExcelSheetWaiter",
  "SetSheetIndex",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheetWaiter.SetSheetIndex(System.Int64)"
);
pub const ABI_fab37a9ee342: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x63, 0x54, 0x6c, 0x92, 0x46, 0xff, 0x50, 0x62, 0xa2, 0x68, 0x0b, 0xc3, 0xa6, 0x43, 0xa2, 0x04, 0xde, 0x30,
  0x6d, 0x8d, 0xa0, 0xb7, 0x48, 0x41, 0x76, 0xb2, 0xbf, 0x08, 0x6c, 0x0f, 0x70
]);
pub const SPEC_fab37a9ee342: BindingSpec = BindingSpec::new(
  ID_fab37a9ee342,
  BindingKind::Direct,
  ABI_fab37a9ee342,
  super::layouts_020::Layout_03146ff56199
);
impl Binding for Binding_fab37a9ee342 {
  const SPEC: BindingSpec = SPEC_fab37a9ee342;
}

pub struct Binding_1b10b7acc882;
pub const ID_1b10b7acc882: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Component.Excel",
  "LinkList",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Common.Component.Excel.LinkList.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Common.Component.Excel.LinkList*"
);
pub const ABI_1b10b7acc882: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0xba, 0x1e, 0x0c, 0xbb, 0xa8, 0x99, 0xc5, 0x2a, 0x2f, 0xeb, 0xe7, 0x41, 0x42, 0x61, 0x5f, 0x31, 0x15, 0x18,
  0x88, 0xcf, 0x29, 0xa2, 0x91, 0x3f, 0xb4, 0x92, 0xa2, 0xe9, 0x94, 0xb4, 0x54
]);
pub const SPEC_1b10b7acc882: BindingSpec = BindingSpec::new(
  ID_1b10b7acc882,
  BindingKind::Virtual,
  ABI_1b10b7acc882,
  super::layouts_020::Layout_ee793e6cc0f6
);
impl Binding for Binding_1b10b7acc882 {
  const SPEC: BindingSpec = SPEC_1b10b7acc882;
}

pub struct Binding_44857b4841b2;
pub const ID_44857b4841b2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Configuration",
  "ConfigBase",
  "GetConfigOption",
  "M:FFXIVClientStructs.FFXIV.Common.Configuration.ConfigBase.GetConfigOption(System.UInt32)~FFXIVClientStructs.FFXIV.Common.Configuration.ConfigEntry*"
);
pub const ABI_44857b4841b2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x38, 0x0e, 0xb7, 0x36, 0xd3, 0x76, 0x78, 0x3b, 0x71, 0xf1, 0x74, 0x3c, 0x51, 0x9b, 0x3a, 0x5f, 0x5d, 0x4a,
  0x4a, 0x0b, 0x27, 0x76, 0x25, 0xc9, 0xba, 0xc8, 0x46, 0xc7, 0xda, 0xe4, 0x46
]);
pub const SPEC_44857b4841b2: BindingSpec = BindingSpec::new(
  ID_44857b4841b2,
  BindingKind::Direct,
  ABI_44857b4841b2,
  super::layouts_020::Layout_c448dd47448f
);
impl Binding for Binding_44857b4841b2 {
  const SPEC: BindingSpec = SPEC_44857b4841b2;
}

pub struct Binding_b4c77b009be0;
pub const ID_b4c77b009be0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Lua",
  "LuaThread",
  "ResumeWithBool",
  "M:FFXIVClientStructs.FFXIV.Common.Lua.LuaThread.ResumeWithBool(System.Boolean)~System.Int32"
);
pub const ABI_b4c77b009be0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0x80, 0x72, 0x52, 0x18, 0x4b, 0x9b, 0x27, 0x50, 0x8f, 0x2e, 0x70, 0xf4, 0x9d, 0xd1, 0xac, 0xc2, 0x1b, 0x62,
  0xf4, 0xb7, 0xfd, 0x9b, 0xf5, 0x92, 0x07, 0x2d, 0x36, 0x10, 0x7c, 0xd5, 0x7f
]);
pub const SPEC_b4c77b009be0: BindingSpec = BindingSpec::new(
  ID_b4c77b009be0,
  BindingKind::Direct,
  ABI_b4c77b009be0,
  super::layouts_020::Layout_284ef359dcd1
);
impl Binding for Binding_b4c77b009be0 {
  const SPEC: BindingSpec = SPEC_b4c77b009be0;
}

pub struct Binding_57864fc40902;
pub const ID_57864fc40902: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Math",
  "QuantizedTransform",
  "Dequantize",
  "M:FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform.Dequantize(FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform*,FFXIVClientStructs.FFXIV.Client.Graphics.Transform*)"
);
pub const ABI_57864fc40902: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0x5c, 0x5d, 0x54, 0xb3, 0xd4, 0xc9, 0x1d, 0x3b, 0x06, 0x14, 0x39, 0xcd, 0x96, 0x76, 0xfe, 0xf8, 0x26, 0xfd,
  0x07, 0xe9, 0xe5, 0x51, 0x35, 0x11, 0xef, 0xd2, 0x86, 0x72, 0xe5, 0x7a, 0x02
]);
pub const SPEC_57864fc40902: BindingSpec = BindingSpec::new(
  ID_57864fc40902,
  BindingKind::Direct,
  ABI_57864fc40902,
  super::layouts_020::Layout_6f9fcd629f03
);
impl Binding for Binding_57864fc40902 {
  const SPEC: BindingSpec = SPEC_57864fc40902;
}

pub struct Binding_de5b79a43438;
pub const ID_de5b79a43438: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Math",
  "QuantizedTransform",
  "DequantizeRotation",
  "M:FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform.DequantizeRotation(FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform*,FFXIVClientStructs.FFXIV.Common.Math.Quaternion*)"
);
pub const ABI_de5b79a43438: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x25, 0x2d, 0xe8, 0x0e, 0xdd, 0xe6, 0x85, 0x31, 0xbb, 0x41, 0x37, 0xdf, 0xa2, 0x15, 0xca, 0x6e, 0x5d, 0xe0, 0xb4,
  0x77, 0x3c, 0xe9, 0xd9, 0xc7, 0x75, 0x5d, 0x34, 0x12, 0x16, 0x87, 0x98, 0x83
]);
pub const SPEC_de5b79a43438: BindingSpec = BindingSpec::new(
  ID_de5b79a43438,
  BindingKind::Direct,
  ABI_de5b79a43438,
  super::layouts_020::Layout_6f9fcd629f03
);
impl Binding for Binding_de5b79a43438 {
  const SPEC: BindingSpec = SPEC_de5b79a43438;
}

pub struct Binding_e48306f44b25;
pub const ID_e48306f44b25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Math",
  "QuantizedTransform",
  "Quantize",
  "M:FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform.Quantize(FFXIVClientStructs.FFXIV.Common.Math.QuantizedTransform*,FFXIVClientStructs.FFXIV.Client.Graphics.Transform*)"
);
pub const ABI_e48306f44b25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xa2, 0x5c, 0xad, 0x14, 0xba, 0x58, 0x9c, 0xb6, 0xd9, 0x52, 0xa3, 0xfc, 0x03, 0xd4, 0xa6, 0x83, 0x12, 0xd3,
  0x28, 0x59, 0x09, 0xb9, 0x7f, 0xb3, 0xf4, 0xa7, 0x03, 0x26, 0x19, 0xdd, 0x10
]);
pub const SPEC_e48306f44b25: BindingSpec = BindingSpec::new(
  ID_e48306f44b25,
  BindingKind::Direct,
  ABI_e48306f44b25,
  super::layouts_020::Layout_6f9fcd629f03
);
impl Binding for Binding_e48306f44b25 {
  const SPEC: BindingSpec = SPEC_e48306f44b25;
}

pub struct Binding_3858029aa817;
pub const ID_3858029aa817: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Math",
  "QuantizedValue",
  "DequantizeAngleValue",
  "M:FFXIVClientStructs.FFXIV.Common.Math.QuantizedValue.DequantizeAngleValue(System.UInt16)~System.Single"
);
pub const ABI_3858029aa817: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0x50, 0xbe, 0x76, 0xb8, 0x33, 0x9c, 0x2f, 0x8d, 0xfc, 0x89, 0xc5, 0xca, 0x1c, 0xf1, 0x6b, 0xd5, 0x7e, 0x79,
  0x8a, 0xb2, 0x97, 0x91, 0x88, 0x69, 0x1b, 0xa2, 0xee, 0x45, 0xbf, 0xb4, 0x04
]);
pub const SPEC_3858029aa817: BindingSpec = BindingSpec::new(
  ID_3858029aa817,
  BindingKind::Direct,
  ABI_3858029aa817,
  super::layouts_020::Layout_daa6f822625d
);
impl Binding for Binding_3858029aa817 {
  const SPEC: BindingSpec = SPEC_3858029aa817;
}

pub struct Binding_2a0b44376c50;
pub const ID_2a0b44376c50: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Common.Math",
  "QuantizedValue",
  "DequantizePositionValue",
  "M:FFXIVClientStructs.FFXIV.Common.Math.QuantizedValue.DequantizePositionValue(System.UInt16)~System.Single"
);
pub const ABI_2a0b44376c50: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0x0b, 0x2d, 0x61, 0x7d, 0x23, 0xa3, 0x57, 0x56, 0xb4, 0xb8, 0x9c, 0xed, 0xcf, 0xf4, 0xaa, 0x34, 0x15, 0xd5,
  0xd6, 0xbe, 0xe4, 0xe6, 0xe1, 0x35, 0x90, 0x69, 0xe4, 0xd2, 0x7d, 0xd8, 0x1f
]);
pub const SPEC_2a0b44376c50: BindingSpec = BindingSpec::new(
  ID_2a0b44376c50,
  BindingKind::Direct,
  ABI_2a0b44376c50,
  super::layouts_020::Layout_daa6f822625d
);
impl Binding for Binding_2a0b44376c50 {
  const SPEC: BindingSpec = SPEC_2a0b44376c50;
}

pub struct Binding_d9834c4d74b5;
pub const ID_d9834c4d74b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Completion",
  "CategoryData",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.Completion.CategoryData.Ctor(System.Byte,System.Byte)~FFXIVClientStructs.FFXIV.Component.Completion.CategoryData*"
);
pub const ABI_d9834c4d74b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x1a, 0xcd, 0x1c, 0x19, 0xe7, 0x04, 0x57, 0x82, 0x49, 0x3f, 0xe8, 0x43, 0xdd, 0xdc, 0xaa, 0x2e, 0x80, 0x35,
  0x41, 0xbc, 0x76, 0x85, 0x67, 0x69, 0x9b, 0x7c, 0x49, 0xf5, 0xb6, 0x50, 0x07
]);
pub const SPEC_d9834c4d74b5: BindingSpec = BindingSpec::new(
  ID_d9834c4d74b5,
  BindingKind::Direct,
  ABI_d9834c4d74b5,
  super::layouts_020::Layout_c03615ffdaae
);
impl Binding for Binding_d9834c4d74b5 {
  const SPEC: BindingSpec = SPEC_d9834c4d74b5;
}

pub struct Binding_77c598e1b3c0;
pub const ID_77c598e1b3c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Completion",
  "CategoryData",
  "SortEntries",
  "M:FFXIVClientStructs.FFXIV.Component.Completion.CategoryData.SortEntries"
);
pub const ABI_77c598e1b3c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x31, 0xbf, 0xf0, 0xe2, 0xc2, 0xfc, 0x51, 0xaf, 0xb2, 0x04, 0x69, 0xb5, 0x6a, 0x9e, 0x08, 0xb3, 0x26, 0x0a,
  0xec, 0x96, 0xbc, 0xb3, 0x48, 0xf2, 0x0e, 0x06, 0x4b, 0xc7, 0xb2, 0xb5, 0xa0
]);
pub const SPEC_77c598e1b3c0: BindingSpec = BindingSpec::new(
  ID_77c598e1b3c0,
  BindingKind::Direct,
  ABI_77c598e1b3c0,
  super::layouts_020::Layout_c03615ffdaae
);
impl Binding for Binding_77c598e1b3c0 {
  const SPEC: BindingSpec = SPEC_77c598e1b3c0;
}

pub struct Binding_bdec7bea7569;
pub const ID_bdec7bea7569: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Completion",
  "CompletionModule",
  "ClearCompletionData",
  "M:FFXIVClientStructs.FFXIV.Component.Completion.CompletionModule.ClearCompletionData"
);
pub const ABI_bdec7bea7569: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x56, 0x6c, 0x33, 0xbf, 0xf6, 0x0d, 0xc5, 0x8e, 0x5e, 0x4d, 0x5d, 0xfb, 0xe5, 0xd7, 0xae, 0x18, 0x9e, 0x81,
  0x66, 0x15, 0xfe, 0xbb, 0x07, 0x88, 0xed, 0x80, 0xb8, 0x55, 0x60, 0xbe, 0x9b
]);
pub const SPEC_bdec7bea7569: BindingSpec = BindingSpec::new(
  ID_bdec7bea7569,
  BindingKind::Direct,
  ABI_bdec7bea7569,
  super::layouts_020::Layout_ce85c6282102
);
impl Binding for Binding_bdec7bea7569 {
  const SPEC: BindingSpec = SPEC_bdec7bea7569;
}

pub struct Binding_0c0e4b615899;
pub const ID_0c0e4b615899: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Completion",
  "CompletionModule",
  "GetSelection",
  "M:FFXIVClientStructs.FFXIV.Component.Completion.CompletionModule.GetSelection(FFXIVClientStructs.FFXIV.Component.Completion.CategoryData.CompletionDataStruct*,System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Int32"
);
pub const ABI_0c0e4b615899: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x29, 0x02, 0x59, 0x66, 0x58, 0xea, 0x0c, 0x38, 0x55, 0xd9, 0x5d, 0x6c, 0xcd, 0xba, 0x69, 0x4f, 0x33, 0xb2,
  0x57, 0xd7, 0x87, 0x64, 0xb9, 0x9c, 0x8c, 0x24, 0x79, 0x3b, 0xfe, 0xf1, 0x58
]);
pub const SPEC_0c0e4b615899: BindingSpec = BindingSpec::new(
  ID_0c0e4b615899,
  BindingKind::Virtual,
  ABI_0c0e4b615899,
  super::layouts_020::Layout_ce85c6282102
);
impl Binding for Binding_0c0e4b615899 {
  const SPEC: BindingSpec = SPEC_0c0e4b615899;
}

pub struct Binding_0f48881e0765;
pub const ID_0f48881e0765: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Completion",
  "CompletionModule",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Component.Completion.CompletionModule.Update(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.IntPtr)"
);
pub const ABI_0f48881e0765: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0x2a, 0xad, 0x8a, 0x56, 0x4c, 0xd5, 0x32, 0x9e, 0xda, 0x02, 0x0f, 0x16, 0x90, 0x47, 0x21, 0x09, 0x14, 0xfd,
  0x5b, 0xca, 0x81, 0x5a, 0x05, 0x2e, 0x04, 0xf4, 0xc7, 0x9c, 0x5a, 0x32, 0x1d
]);
pub const SPEC_0f48881e0765: BindingSpec = BindingSpec::new(
  ID_0f48881e0765,
  BindingKind::Direct,
  ABI_0f48881e0765,
  super::layouts_020::Layout_ce85c6282102
);
impl Binding for Binding_0f48881e0765 {
  const SPEC: BindingSpec = SPEC_0f48881e0765;
}

pub struct Binding_27614a49eb2c;
pub const ID_27614a49eb2c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelModuleInterface",
  "GetLanguage",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelModuleInterface.GetLanguage~FFXIVClientStructs.FFXIV.Component.Excel.ExcelModuleInterface.ExcelLanguage*"
);
pub const ABI_27614a49eb2c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0xb7, 0x31, 0x93, 0xbc, 0x39, 0x9f, 0x2e, 0x0a, 0x33, 0x55, 0x8c, 0xc1, 0x83, 0x61, 0x43, 0xd0, 0x3e, 0x55,
  0x4d, 0x3d, 0xf0, 0x2e, 0x1b, 0x98, 0xb9, 0xb2, 0x1d, 0x8c, 0x8f, 0xed, 0xed
]);
pub const SPEC_27614a49eb2c: BindingSpec = BindingSpec::new(
  ID_27614a49eb2c,
  BindingKind::Direct,
  ABI_27614a49eb2c,
  super::layouts_020::Layout_558cd2800e94
);
impl Binding for Binding_27614a49eb2c {
  const SPEC: BindingSpec = SPEC_27614a49eb2c;
}

pub struct Binding_f97fcfced008;
pub const ID_f97fcfced008: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelPage",
  "ContainsRowId",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelPage.ContainsRowId(FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*)~System.Boolean"
);
pub const ABI_f97fcfced008: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xb3, 0xf9, 0x79, 0xa8, 0x78, 0xd1, 0xf7, 0x16, 0xe9, 0xe0, 0xcc, 0x11, 0x92, 0x72, 0xe6, 0xb1, 0x04, 0xc0,
  0x33, 0x36, 0xc6, 0x1c, 0x85, 0x1e, 0x03, 0x51, 0xa4, 0xc1, 0x23, 0xc0, 0x39
]);
pub const SPEC_f97fcfced008: BindingSpec = BindingSpec::new(
  ID_f97fcfced008,
  BindingKind::Direct,
  ABI_f97fcfced008,
  super::layouts_021::Layout_f77a8c79a096
);
impl Binding for Binding_f97fcfced008 {
  const SPEC: BindingSpec = SPEC_f97fcfced008;
}

pub struct Binding_21ab737ee221;
pub const ID_21ab737ee221: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelRow",
  "GetColumnPtr",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow.GetColumnPtr(System.UInt32)~System.Void*"
);
pub const ABI_21ab737ee221: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0x64, 0x37, 0xf4, 0xc7, 0x33, 0xc6, 0x14, 0xaa, 0xb4, 0x8e, 0xce, 0xe8, 0x22, 0x6a, 0x0d, 0xb3, 0x3d, 0xa0,
  0xb7, 0xf9, 0xd9, 0xd9, 0x58, 0x76, 0x33, 0x9b, 0xc4, 0x05, 0x81, 0x9a, 0x76
]);
pub const SPEC_21ab737ee221: BindingSpec = BindingSpec::new(
  ID_21ab737ee221,
  BindingKind::Direct,
  ABI_21ab737ee221,
  super::layouts_021::Layout_484392972203
);
impl Binding for Binding_21ab737ee221 {
  const SPEC: BindingSpec = SPEC_21ab737ee221;
}

pub struct Binding_fc1d06deb675;
pub const ID_fc1d06deb675: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelRow",
  "IsColumnRsv",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow.IsColumnRsv(System.UInt32)~System.Boolean"
);
pub const ABI_fc1d06deb675: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0xe0, 0x47, 0x4a, 0xa7, 0x92, 0xc7, 0xe4, 0xc7, 0xc5, 0x1a, 0xda, 0x8a, 0xc0, 0x92, 0x87, 0x4f, 0x33, 0xe6,
  0xf9, 0x82, 0x3f, 0x84, 0x5f, 0x35, 0xa8, 0xa4, 0x78, 0xb7, 0x61, 0x2d, 0xc0
]);
pub const SPEC_fc1d06deb675: BindingSpec = BindingSpec::new(
  ID_fc1d06deb675,
  BindingKind::Direct,
  ABI_fc1d06deb675,
  super::layouts_021::Layout_484392972203
);
impl Binding for Binding_fc1d06deb675 {
  const SPEC: BindingSpec = SPEC_fc1d06deb675;
}

pub struct Binding_ad5bb4bec9dd;
pub const ID_ad5bb4bec9dd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelRow",
  "ResolveStringColumnIndirection",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow.ResolveStringColumnIndirection(System.Void*)~System.Void*"
);
pub const ABI_ad5bb4bec9dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0xff, 0x9d, 0x57, 0xfc, 0x85, 0xba, 0x0d, 0xb8, 0x95, 0x3d, 0x74, 0x40, 0x50, 0x72, 0xa6, 0x0e, 0x8b, 0x59,
  0x0f, 0x55, 0x18, 0x4c, 0x7f, 0x0a, 0x17, 0x54, 0x21, 0xf2, 0x05, 0x12, 0x50
]);
pub const SPEC_ad5bb4bec9dd: BindingSpec = BindingSpec::new(
  ID_ad5bb4bec9dd,
  BindingKind::Direct,
  ABI_ad5bb4bec9dd,
  super::layouts_021::Layout_484392972203
);
impl Binding for Binding_ad5bb4bec9dd {
  const SPEC: BindingSpec = SPEC_ad5bb4bec9dd;
}

pub struct Binding_f9ae726c708f;
pub const ID_f9ae726c708f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "ExcelRowDescriptor",
  "AssignIndividual",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor.AssignIndividual(System.Int32,System.Int16*,System.Int16)"
);
pub const ABI_f9ae726c708f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x7f, 0x13, 0xb6, 0x30, 0x4c, 0xba, 0x10, 0xc3, 0x33, 0x18, 0xbc, 0x19, 0xf9, 0x57, 0x7c, 0x00, 0x4c, 0x42,
  0x80, 0x61, 0x4f, 0xda, 0x48, 0xb2, 0xbf, 0xb0, 0x02, 0x14, 0xe9, 0xc8, 0xb8
]);
pub const SPEC_f9ae726c708f: BindingSpec = BindingSpec::new(
  ID_f9ae726c708f,
  BindingKind::Direct,
  ABI_f9ae726c708f,
  super::layouts_021::Layout_4c4e30d22690
);
impl Binding for Binding_f9ae726c708f {
  const SPEC: BindingSpec = SPEC_f9ae726c708f;
}
