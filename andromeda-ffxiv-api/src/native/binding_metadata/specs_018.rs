#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_6a84a77949c9;
pub const ID_6a84a77949c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Map2DArray",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Map2DArray(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.TextureMapResult*)~System.Void*"
);
pub const ABI_6a84a77949c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0xed, 0x82, 0x75, 0xac, 0x2c, 0x0c, 0xf2, 0xaa, 0x2b, 0x7c, 0xa1, 0xa2, 0xb4, 0x6c, 0xdc, 0x28, 0xfa, 0xf4,
  0xe8, 0xec, 0x0a, 0x66, 0x6d, 0xc3, 0xb2, 0x27, 0xe4, 0xb9, 0xb8, 0x50, 0xc4
]);
pub const SPEC_6a84a77949c9: BindingSpec = BindingSpec::new(
  ID_6a84a77949c9,
  BindingKind::Direct,
  ABI_6a84a77949c9,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_6a84a77949c9 {
  const SPEC: BindingSpec = SPEC_6a84a77949c9;
}

pub struct Binding_1998b5c4788e;
pub const ID_1998b5c4788e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Map3D",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Map3D(System.UInt32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.TextureMapResult*)~System.Void*"
);
pub const ABI_1998b5c4788e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x1f, 0xd9, 0x33, 0x18, 0xba, 0xc7, 0xdc, 0x24, 0xe4, 0xf9, 0x84, 0x69, 0xa2, 0x5a, 0x57, 0x83, 0x86, 0x97,
  0x54, 0x6d, 0x38, 0xe8, 0xea, 0x94, 0xb9, 0x85, 0x90, 0x88, 0x57, 0x9c, 0x3a
]);
pub const SPEC_1998b5c4788e: BindingSpec = BindingSpec::new(
  ID_1998b5c4788e,
  BindingKind::Direct,
  ABI_1998b5c4788e,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_1998b5c4788e {
  const SPEC: BindingSpec = SPEC_1998b5c4788e;
}

pub struct Binding_c3aeb7692a7c;
pub const ID_c3aeb7692a7c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "MapCube",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.MapCube(System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.TextureMapResult*)~System.Void*"
);
pub const ABI_c3aeb7692a7c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xe3, 0x7a, 0xdc, 0x54, 0xb5, 0x57, 0xf0, 0xe4, 0xe6, 0x53, 0x9b, 0x0a, 0x2e, 0x0f, 0xf1, 0xb0, 0x9b, 0xda,
  0x22, 0xbb, 0x2d, 0x2c, 0x7c, 0x24, 0x9b, 0x61, 0x43, 0x78, 0x2e, 0xb0, 0x79
]);
pub const SPEC_c3aeb7692a7c: BindingSpec = BindingSpec::new(
  ID_c3aeb7692a7c,
  BindingKind::Direct,
  ABI_c3aeb7692a7c,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_c3aeb7692a7c {
  const SPEC: BindingSpec = SPEC_c3aeb7692a7c;
}

pub struct Binding_0c96947f288a;
pub const ID_0c96947f288a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "MapCubeArray",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.MapCubeArray(System.UInt32,System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.TextureMapResult*)~System.Void*"
);
pub const ABI_0c96947f288a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x3d, 0xe1, 0xbc, 0x36, 0xef, 0x75, 0x7e, 0xa4, 0x10, 0x3f, 0xfc, 0xe1, 0xdf, 0x6d, 0xcc, 0xdc, 0x5b, 0x51,
  0x21, 0xc7, 0x79, 0x1e, 0xe2, 0x2f, 0x19, 0x8e, 0x84, 0xc4, 0xc2, 0x99, 0x81
]);
pub const SPEC_0c96947f288a: BindingSpec = BindingSpec::new(
  ID_0c96947f288a,
  BindingKind::Direct,
  ABI_0c96947f288a,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_0c96947f288a {
  const SPEC: BindingSpec = SPEC_0c96947f288a;
}

pub struct Binding_a3d6f603c638;
pub const ID_a3d6f603c638: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Unmap2D",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Unmap2D(System.UInt32)"
);
pub const ABI_a3d6f603c638: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x74, 0x6d, 0x97, 0x55, 0x85, 0xc6, 0x88, 0xe2, 0xe6, 0x68, 0xea, 0x94, 0xf5, 0x6e, 0x71, 0x66, 0xb4, 0x16,
  0x46, 0x3d, 0xba, 0x20, 0x8e, 0x38, 0x7a, 0x96, 0x98, 0x61, 0xf7, 0x93, 0x3f
]);
pub const SPEC_a3d6f603c638: BindingSpec = BindingSpec::new(
  ID_a3d6f603c638,
  BindingKind::Direct,
  ABI_a3d6f603c638,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_a3d6f603c638 {
  const SPEC: BindingSpec = SPEC_a3d6f603c638;
}

pub struct Binding_01157e28a167;
pub const ID_01157e28a167: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Unmap2DArray",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Unmap2DArray(System.UInt32,System.UInt32)"
);
pub const ABI_01157e28a167: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0xf3, 0x80, 0x67, 0xe7, 0x82, 0x63, 0x36, 0x4e, 0xc4, 0x2d, 0xe0, 0xb0, 0xb8, 0x35, 0xca, 0x3b, 0x7e, 0x62,
  0xd5, 0x09, 0x1c, 0xfd, 0x4d, 0x47, 0x60, 0x97, 0x2f, 0xdb, 0x15, 0x91, 0x80
]);
pub const SPEC_01157e28a167: BindingSpec = BindingSpec::new(
  ID_01157e28a167,
  BindingKind::Direct,
  ABI_01157e28a167,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_01157e28a167 {
  const SPEC: BindingSpec = SPEC_01157e28a167;
}

pub struct Binding_adb5e334a12a;
pub const ID_adb5e334a12a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Unmap3D",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Unmap3D(System.UInt32)"
);
pub const ABI_adb5e334a12a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0x95, 0x1a, 0x33, 0x76, 0xa2, 0x3a, 0x15, 0x3c, 0x23, 0xef, 0x89, 0x05, 0x20, 0xb4, 0x35, 0x73, 0x83, 0xb9,
  0x21, 0x3f, 0x9c, 0xf1, 0x0e, 0xbb, 0xac, 0x48, 0xef, 0x60, 0xe1, 0x8c, 0x28
]);
pub const SPEC_adb5e334a12a: BindingSpec = BindingSpec::new(
  ID_adb5e334a12a,
  BindingKind::Direct,
  ABI_adb5e334a12a,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_adb5e334a12a {
  const SPEC: BindingSpec = SPEC_adb5e334a12a;
}

pub struct Binding_67e760bbe854;
pub const ID_67e760bbe854: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "UnmapCube",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.UnmapCube(System.UInt32,System.UInt32)"
);
pub const ABI_67e760bbe854: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x24, 0xa5, 0xb3, 0x4a, 0xb6, 0xc7, 0x93, 0xd3, 0xc5, 0x19, 0xd6, 0xd4, 0x8b, 0x57, 0xcf, 0xe7, 0x5c, 0x75,
  0x77, 0x42, 0x01, 0x18, 0x2e, 0x5b, 0x8b, 0x26, 0xcd, 0xa8, 0x3f, 0xdf, 0x06
]);
pub const SPEC_67e760bbe854: BindingSpec = BindingSpec::new(
  ID_67e760bbe854,
  BindingKind::Direct,
  ABI_67e760bbe854,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_67e760bbe854 {
  const SPEC: BindingSpec = SPEC_67e760bbe854;
}

pub struct Binding_3a9a6735079c;
pub const ID_3a9a6735079c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "UnmapCubeArray",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.UnmapCubeArray(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_3a9a6735079c: AbiContract = AbiContract::new(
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
  0x40, 0x63, 0x33, 0xbe, 0x34, 0x60, 0xcd, 0xaf, 0x83, 0x7b, 0x61, 0x35, 0x9d, 0x64, 0x0c, 0x2e, 0x96, 0xf4, 0x62,
  0x60, 0x91, 0x77, 0xe0, 0xf4, 0x96, 0xd3, 0x78, 0xee, 0x71, 0x36, 0xfd, 0x9d
]);
pub const SPEC_3a9a6735079c: BindingSpec = BindingSpec::new(
  ID_3a9a6735079c,
  BindingKind::Direct,
  ABI_3a9a6735079c,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_3a9a6735079c {
  const SPEC: BindingSpec = SPEC_3a9a6735079c;
}

pub struct Binding_d4c669fbe0ea;
pub const ID_d4c669fbe0ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "CreateJobData",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.CreateJobData(FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsUpdater*)"
);
pub const ABI_d4c669fbe0ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xf4, 0xdf, 0x07, 0x41, 0x33, 0xb6, 0xe5, 0x1b, 0xfd, 0xed, 0x25, 0x8a, 0x4b, 0xde, 0xe8, 0xec, 0x72, 0x40,
  0x3f, 0xa6, 0x43, 0x93, 0x9e, 0x09, 0x93, 0x22, 0xf8, 0x99, 0xda, 0x3b, 0x0f
]);
pub const SPEC_d4c669fbe0ea: BindingSpec = BindingSpec::new(
  ID_d4c669fbe0ea,
  BindingKind::Direct,
  ABI_d4c669fbe0ea,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_d4c669fbe0ea {
  const SPEC: BindingSpec = SPEC_d4c669fbe0ea;
}

pub struct Binding_ced5616fcf4b;
pub const ID_ced5616fcf4b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "GetForceOverrideSimulationTime",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.GetForceOverrideSimulationTime~System.Boolean*"
);
pub const ABI_ced5616fcf4b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xe1, 0xfb, 0x52, 0x6c, 0xf7, 0x1a, 0xcf, 0xed, 0x0a, 0xec, 0xac, 0x01, 0xa7, 0xe9, 0x9f, 0x46, 0xa5, 0x56,
  0x25, 0xbf, 0x10, 0xd3, 0x66, 0x77, 0x53, 0x73, 0xfe, 0x85, 0xe0, 0x85, 0x5f
]);
pub const SPEC_ced5616fcf4b: BindingSpec = BindingSpec::new(
  ID_ced5616fcf4b,
  BindingKind::Static,
  ABI_ced5616fcf4b,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_ced5616fcf4b {
  const SPEC: BindingSpec = SPEC_ced5616fcf4b;
}

pub struct Binding_daa82067c88f;
pub const ID_daa82067c88f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "GetSimulationTimeInv",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.GetSimulationTimeInv~System.Single"
);
pub const ABI_daa82067c88f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x54, 0x13, 0xa8, 0xd8, 0xce, 0x16, 0x5c, 0xcf, 0x16, 0x40, 0x75, 0xd4, 0x65, 0x9c, 0x00, 0x00, 0xd7, 0x9c,
  0xc5, 0x38, 0xad, 0xb7, 0x53, 0xff, 0x0a, 0xa0, 0xd6, 0x68, 0xb7, 0x7e, 0x19
]);
pub const SPEC_daa82067c88f: BindingSpec = BindingSpec::new(
  ID_daa82067c88f,
  BindingKind::Direct,
  ABI_daa82067c88f,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_daa82067c88f {
  const SPEC: BindingSpec = SPEC_daa82067c88f;
}

pub struct Binding_2bf390976f9a;
pub const ID_2bf390976f9a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "GetSimulationTime",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.GetSimulationTime~System.Single"
);
pub const ABI_2bf390976f9a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x5c, 0xdd, 0x63, 0xb5, 0x07, 0x43, 0x3a, 0xf1, 0x08, 0xde, 0xd4, 0x04, 0x3c, 0xbd, 0x22, 0x3c, 0xc6, 0x7d,
  0xac, 0xcf, 0xae, 0x82, 0x2b, 0xd0, 0x40, 0x0d, 0x79, 0x06, 0x9c, 0x62, 0x74
]);
pub const SPEC_2bf390976f9a: BindingSpec = BindingSpec::new(
  ID_2bf390976f9a,
  BindingKind::Direct,
  ABI_2bf390976f9a,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_2bf390976f9a {
  const SPEC: BindingSpec = SPEC_2bf390976f9a;
}

pub struct Binding_1f79d621619c;
pub const ID_1f79d621619c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.Initialize(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*)~System.Boolean"
);
pub const ABI_1f79d621619c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0x6e, 0x2f, 0x60, 0xab, 0x84, 0xfa, 0x82, 0xc3, 0x4a, 0x31, 0xa3, 0x09, 0xcf, 0xb8, 0x2f, 0x24, 0x2b, 0xca,
  0x19, 0x27, 0xce, 0x0a, 0xbf, 0xba, 0xa2, 0xb7, 0xbe, 0xbd, 0x30, 0xeb, 0xd6
]);
pub const SPEC_1f79d621619c: BindingSpec = BindingSpec::new(
  ID_1f79d621619c,
  BindingKind::Direct,
  ABI_1f79d621619c,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_1f79d621619c {
  const SPEC: BindingSpec = SPEC_1f79d621619c;
}

pub struct Binding_a3f3a0682c58;
pub const ID_a3f3a0682c58: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsModule",
  "Load",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule.Load(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.BonePhysicsResourceHandle*,System.UInt32)"
);
pub const ABI_a3f3a0682c58: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xc3, 0xa7, 0xfe, 0xed, 0x05, 0xd1, 0x1f, 0x28, 0x94, 0x61, 0x42, 0xe8, 0x9a, 0x69, 0x22, 0x49, 0xa6, 0xa5,
  0x9f, 0x6a, 0x14, 0xe0, 0x7c, 0xe0, 0x89, 0x66, 0x27, 0xbc, 0xc4, 0x48, 0x4c
]);
pub const SPEC_a3f3a0682c58: BindingSpec = BindingSpec::new(
  ID_a3f3a0682c58,
  BindingKind::Direct,
  ABI_a3f3a0682c58,
  super::layouts_007::Layout_5c88a92beb9a
);
impl Binding for Binding_a3f3a0682c58 {
  const SPEC: BindingSpec = SPEC_a3f3a0682c58;
}

pub struct Binding_d511f8de78f0;
pub const ID_d511f8de78f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsUpdater",
  "BoneSimulatorTask",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsUpdater.BoneSimulatorTask(FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsUpdater.UpdateBoneSimulatorJobData*)"
);
pub const ABI_d511f8de78f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xa1, 0x3a, 0x2b, 0x59, 0xcd, 0x2c, 0xed, 0xdf, 0x06, 0x54, 0x13, 0xf6, 0x67, 0x3f, 0xdd, 0x56, 0x84, 0xfa,
  0x2d, 0x60, 0x85, 0xe3, 0x07, 0x02, 0xbb, 0xd8, 0xb9, 0xd3, 0xd5, 0xf7, 0x0a
]);
pub const SPEC_d511f8de78f0: BindingSpec = BindingSpec::new(
  ID_d511f8de78f0,
  BindingKind::Direct,
  ABI_d511f8de78f0,
  super::layouts_007::Layout_8c079ca85a91
);
impl Binding for Binding_d511f8de78f0 {
  const SPEC: BindingSpec = SPEC_d511f8de78f0;
}

pub struct Binding_0243f6aab985;
pub const ID_0243f6aab985: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BonePhysicsUpdater",
  "CollisionObjectTask",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsUpdater.CollisionObjectTask(FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsUpdater.CollisionObjectJobData*)"
);
pub const ABI_0243f6aab985: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x91, 0xf4, 0x8d, 0xd8, 0x35, 0xaf, 0x15, 0x09, 0x0f, 0x76, 0xc0, 0xdc, 0x26, 0x0b, 0x33, 0xc0, 0xe3, 0x0a,
  0xde, 0x32, 0xa0, 0xb2, 0xe6, 0x99, 0xfc, 0xa8, 0x28, 0x5d, 0xce, 0x47, 0xa8
]);
pub const SPEC_0243f6aab985: BindingSpec = BindingSpec::new(
  ID_0243f6aab985,
  BindingKind::Direct,
  ABI_0243f6aab985,
  super::layouts_007::Layout_8c079ca85a91
);
impl Binding for Binding_0243f6aab985 {
  const SPEC: BindingSpec = SPEC_0243f6aab985;
}

pub struct Binding_9758da971ee9;
pub const ID_9758da971ee9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "ClearSkeleton",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.ClearSkeleton"
);
pub const ABI_9758da971ee9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0xfa, 0x38, 0x2f, 0x4c, 0x30, 0x65, 0xff, 0xc2, 0x98, 0xec, 0xeb, 0x99, 0x01, 0x62, 0x48, 0x3a, 0x5d, 0xc8,
  0x7c, 0xc2, 0xb1, 0x8c, 0x00, 0xd3, 0x49, 0x83, 0x53, 0x81, 0x29, 0x0c, 0x27
]);
pub const SPEC_9758da971ee9: BindingSpec = BindingSpec::new(
  ID_9758da971ee9,
  BindingKind::Virtual,
  ABI_9758da971ee9,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_9758da971ee9 {
  const SPEC: BindingSpec = SPEC_9758da971ee9;
}

pub struct Binding_f46fe42f7d5a;
pub const ID_f46fe42f7d5a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator*"
);
pub const ABI_f46fe42f7d5a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x25, 0xd7, 0x13, 0x0f, 0x0e, 0x15, 0xfd, 0x9a, 0xfd, 0x9d, 0x4b, 0xb7, 0x56, 0x52, 0xdb, 0xe6, 0x29, 0xa3,
  0x1d, 0xdd, 0x8a, 0xd0, 0x30, 0x16, 0xb0, 0x9b, 0xe2, 0x73, 0xf2, 0xc2, 0xd7
]);
pub const SPEC_f46fe42f7d5a: BindingSpec = BindingSpec::new(
  ID_f46fe42f7d5a,
  BindingKind::Direct,
  ABI_f46fe42f7d5a,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_f46fe42f7d5a {
  const SPEC: BindingSpec = SPEC_f46fe42f7d5a;
}

pub struct Binding_3b5f7a06cb05;
pub const ID_3b5f7a06cb05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator*"
);
pub const ABI_3b5f7a06cb05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xa2, 0x4d, 0xf3, 0xca, 0x87, 0x6e, 0xca, 0xdf, 0x37, 0xbd, 0x29, 0xa7, 0xfb, 0x68, 0x71, 0x7f, 0x54, 0x09,
  0x91, 0x2d, 0x30, 0xfd, 0xe2, 0x30, 0x02, 0x11, 0xe2, 0x3d, 0x38, 0xb5, 0xaf
]);
pub const SPEC_3b5f7a06cb05: BindingSpec = BindingSpec::new(
  ID_3b5f7a06cb05,
  BindingKind::Virtual,
  ABI_3b5f7a06cb05,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_3b5f7a06cb05 {
  const SPEC: BindingSpec = SPEC_3b5f7a06cb05;
}

pub struct Binding_5376ce1df5b7;
pub const ID_5376ce1df5b7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "Finalizer",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.Finalizer"
);
pub const ABI_5376ce1df5b7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x7c, 0xe5, 0xe6, 0xe8, 0xeb, 0xdd, 0x2c, 0x0f, 0xe6, 0x8a, 0x93, 0x0c, 0x52, 0x96, 0xd2, 0x68, 0xa1, 0x38,
  0x7a, 0xf4, 0x5c, 0x06, 0xbf, 0x6e, 0xcb, 0x93, 0xac, 0xc6, 0xa1, 0xf1, 0x6e
]);
pub const SPEC_5376ce1df5b7: BindingSpec = BindingSpec::new(
  ID_5376ce1df5b7,
  BindingKind::Direct,
  ABI_5376ce1df5b7,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_5376ce1df5b7 {
  const SPEC: BindingSpec = SPEC_5376ce1df5b7;
}

pub struct Binding_b93596e247c1;
pub const ID_b93596e247c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "Reset",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.Reset"
);
pub const ABI_b93596e247c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x13, 0x5c, 0x76, 0xdc, 0x0b, 0x14, 0x72, 0x6b, 0xd8, 0x3c, 0x80, 0xe9, 0x42, 0x76, 0x8c, 0x7c, 0xc7, 0x92, 0x0e,
  0xdb, 0x30, 0x98, 0xcf, 0xa9, 0x1e, 0xdd, 0x6a, 0x52, 0x74, 0xbe, 0xf5, 0x2c
]);
pub const SPEC_b93596e247c1: BindingSpec = BindingSpec::new(
  ID_b93596e247c1,
  BindingKind::Direct,
  ABI_b93596e247c1,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_b93596e247c1 {
  const SPEC: BindingSpec = SPEC_b93596e247c1;
}

pub struct Binding_16214e0e4f1e;
pub const ID_16214e0e4f1e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "SetSkeleton",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.SetSkeleton(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*)~System.Boolean"
);
pub const ABI_16214e0e4f1e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xfe, 0x25, 0x89, 0xd4, 0x6d, 0x1b, 0x42, 0xd4, 0xd1, 0x85, 0xbe, 0x13, 0x48, 0xe7, 0xbe, 0xc1, 0x87, 0x3a,
  0xd4, 0x1c, 0x62, 0x21, 0x97, 0xd4, 0x5d, 0xf5, 0x36, 0x63, 0x54, 0x52, 0x2b
]);
pub const SPEC_16214e0e4f1e: BindingSpec = BindingSpec::new(
  ID_16214e0e4f1e,
  BindingKind::Direct,
  ABI_16214e0e4f1e,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_16214e0e4f1e {
  const SPEC: BindingSpec = SPEC_16214e0e4f1e;
}

pub struct Binding_cf98e41a19c0;
pub const ID_cf98e41a19c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.Update(FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule*)"
);
pub const ABI_cf98e41a19c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xdb, 0x68, 0x4e, 0xd9, 0x74, 0x7d, 0x25, 0x8d, 0x0b, 0x00, 0x95, 0xc8, 0x99, 0xd9, 0x55, 0xfe, 0x4a, 0x21,
  0xc1, 0x81, 0x61, 0x45, 0x83, 0x63, 0x2e, 0xe3, 0x79, 0x14, 0xe5, 0x7d, 0xa2
]);
pub const SPEC_cf98e41a19c0: BindingSpec = BindingSpec::new(
  ID_cf98e41a19c0,
  BindingKind::Direct,
  ABI_cf98e41a19c0,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_cf98e41a19c0 {
  const SPEC: BindingSpec = SPEC_cf98e41a19c0;
}

pub struct Binding_04c5cc4b6d86;
pub const ID_04c5cc4b6d86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "BoneSimulator",
  "UpdateWithoutIntegration",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BoneSimulator.UpdateWithoutIntegration(FFXIVClientStructs.FFXIV.Client.Graphics.Physics.BonePhysicsModule*)"
);
pub const ABI_04c5cc4b6d86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x63, 0x1a, 0xf2, 0x14, 0xf7, 0x1d, 0x76, 0x0f, 0xcc, 0x79, 0x69, 0x34, 0x9b, 0x00, 0xa9, 0xe9, 0x4d, 0xcd,
  0x03, 0xde, 0x97, 0x9c, 0x81, 0x79, 0x30, 0x73, 0x8b, 0x4c, 0xf6, 0x0e, 0xc1
]);
pub const SPEC_04c5cc4b6d86: BindingSpec = BindingSpec::new(
  ID_04c5cc4b6d86,
  BindingKind::Direct,
  ABI_04c5cc4b6d86,
  super::layouts_007::Layout_68a04cfdf451
);
impl Binding for Binding_04c5cc4b6d86 {
  const SPEC: BindingSpec = SPEC_04c5cc4b6d86;
}

pub struct Binding_327fe0cfcee8;
pub const ID_327fe0cfcee8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "CollisionCapsule",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionCapsule.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionCapsule*"
);
pub const ABI_327fe0cfcee8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe3, 0xfd, 0x85, 0xb8, 0x53, 0x61, 0xd5, 0xc7, 0xac, 0x76, 0x4b, 0x17, 0x80, 0x51, 0xc2, 0x16, 0x21, 0x70, 0x34,
  0xfc, 0xa6, 0xc8, 0x81, 0xa2, 0xe5, 0x70, 0xad, 0x7c, 0xb2, 0x41, 0xd7, 0xf1
]);
pub const SPEC_327fe0cfcee8: BindingSpec = BindingSpec::new(
  ID_327fe0cfcee8,
  BindingKind::Direct,
  ABI_327fe0cfcee8,
  super::layouts_007::Layout_77b0693f9ed7
);
impl Binding for Binding_327fe0cfcee8 {
  const SPEC: BindingSpec = SPEC_327fe0cfcee8;
}

pub struct Binding_ab92365d8814;
pub const ID_ab92365d8814: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "CollisionEllipsoid",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionEllipsoid.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionEllipsoid*"
);
pub const ABI_ab92365d8814: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0xa5, 0x8b, 0x9b, 0xb5, 0x99, 0x2b, 0x15, 0x24, 0x9d, 0x98, 0x54, 0x67, 0xc7, 0xb8, 0xff, 0xf6, 0x84, 0x7d,
  0xb2, 0xb1, 0x31, 0x87, 0x11, 0xac, 0x1d, 0x38, 0xf8, 0x2a, 0xab, 0x46, 0x89
]);
pub const SPEC_ab92365d8814: BindingSpec = BindingSpec::new(
  ID_ab92365d8814,
  BindingKind::Direct,
  ABI_ab92365d8814,
  super::layouts_007::Layout_034ea0521e03
);
impl Binding for Binding_ab92365d8814 {
  const SPEC: BindingSpec = SPEC_ab92365d8814;
}

pub struct Binding_2b003dfd3f2a;
pub const ID_2b003dfd3f2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "CollisionNormalPlane",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionNormalPlane.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionNormalPlane*"
);
pub const ABI_2b003dfd3f2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x0a, 0xc2, 0x0d, 0xe9, 0xfc, 0xaf, 0x9a, 0x5a, 0x97, 0x0e, 0xa9, 0x3b, 0x1d, 0x7c, 0xf5, 0xce, 0x78, 0x8d,
  0x92, 0xe2, 0x53, 0xce, 0x72, 0x12, 0x2a, 0x1b, 0xa6, 0x3d, 0x07, 0x08, 0x77
]);
pub const SPEC_2b003dfd3f2a: BindingSpec = BindingSpec::new(
  ID_2b003dfd3f2a,
  BindingKind::Direct,
  ABI_2b003dfd3f2a,
  super::layouts_007::Layout_238450d7b14a
);
impl Binding for Binding_2b003dfd3f2a {
  const SPEC: BindingSpec = SPEC_2b003dfd3f2a;
}

pub struct Binding_d0b87251d8e5;
pub const ID_d0b87251d8e5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "CollisionSphere",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionSphere.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionSphere*"
);
pub const ABI_d0b87251d8e5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0xb3, 0x83, 0xa3, 0x81, 0xf1, 0xae, 0x4c, 0x98, 0xfa, 0x4f, 0xf0, 0x63, 0xa7, 0x7f, 0xef, 0xdd, 0x4c, 0x2c,
  0x80, 0x6c, 0x42, 0xcf, 0xac, 0x32, 0x53, 0xa8, 0xca, 0xed, 0x07, 0xa8, 0x42
]);
pub const SPEC_d0b87251d8e5: BindingSpec = BindingSpec::new(
  ID_d0b87251d8e5,
  BindingKind::Direct,
  ABI_d0b87251d8e5,
  super::layouts_007::Layout_1adbd5704661
);
impl Binding for Binding_d0b87251d8e5 {
  const SPEC: BindingSpec = SPEC_d0b87251d8e5;
}

pub struct Binding_14d878abd843;
pub const ID_14d878abd843: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "CollisionThreePointPlane",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionThreePointPlane.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.CollisionThreePointPlane*"
);
pub const ABI_14d878abd843: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xe5, 0xf5, 0x8e, 0x06, 0x69, 0x7b, 0x3a, 0x8d, 0x01, 0x60, 0x3e, 0xba, 0x24, 0xba, 0x6e, 0x71, 0x5e, 0x4e,
  0x16, 0xc9, 0xa1, 0x80, 0xb3, 0x75, 0x9e, 0x0f, 0xf9, 0xb7, 0xf4, 0x36, 0x0f
]);
pub const SPEC_14d878abd843: BindingSpec = BindingSpec::new(
  ID_14d878abd843,
  BindingKind::Direct,
  ABI_14d878abd843,
  super::layouts_007::Layout_27f4a306113c
);
impl Binding for Binding_14d878abd843 {
  const SPEC: BindingSpec = SPEC_14d878abd843;
}

pub struct Binding_d3a033d1682f;
pub const ID_d3a033d1682f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintAttract",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintAttract.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintAttract*"
);
pub const ABI_d3a033d1682f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x4e, 0x96, 0x47, 0xf6, 0x42, 0x32, 0xa5, 0x60, 0xd1, 0x6c, 0xfa, 0x0d, 0xe3, 0x6d, 0x3a, 0x54, 0x21, 0x15,
  0xd5, 0x5f, 0x3e, 0xa8, 0x2d, 0x25, 0x8e, 0x81, 0x8d, 0x63, 0x6c, 0xa3, 0xa5
]);
pub const SPEC_d3a033d1682f: BindingSpec = BindingSpec::new(
  ID_d3a033d1682f,
  BindingKind::Direct,
  ABI_d3a033d1682f,
  super::layouts_007::Layout_b65cbc3dca25
);
impl Binding for Binding_d3a033d1682f {
  const SPEC: BindingSpec = SPEC_d3a033d1682f;
}

pub struct Binding_35b17aa5f432;
pub const ID_35b17aa5f432: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase*"
);
pub const ABI_35b17aa5f432: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0xcb, 0xe0, 0x70, 0x90, 0x39, 0x05, 0x4c, 0x2d, 0xd5, 0x4d, 0xd5, 0x26, 0x6f, 0xb4, 0x2e, 0xf2, 0xd1, 0xfd,
  0x3b, 0xf1, 0xd8, 0x9f, 0x7a, 0xb3, 0x05, 0x6c, 0x93, 0x61, 0x26, 0x99, 0x11
]);
pub const SPEC_35b17aa5f432: BindingSpec = BindingSpec::new(
  ID_35b17aa5f432,
  BindingKind::Virtual,
  ABI_35b17aa5f432,
  super::layouts_007::Layout_abff872a3412
);
impl Binding for Binding_35b17aa5f432 {
  const SPEC: BindingSpec = SPEC_35b17aa5f432;
}

pub struct Binding_f03c66878419;
pub const ID_f03c66878419: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintBase",
  "ResetSkeleton",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase.ResetSkeleton"
);
pub const ABI_f03c66878419: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xf5, 0xb0, 0x79, 0x4f, 0x42, 0x0e, 0xd4, 0x76, 0xb1, 0x42, 0xd8, 0x20, 0xa0, 0xdb, 0x17, 0xc0, 0xae, 0x1b,
  0x7e, 0x9d, 0xb6, 0x3a, 0xe1, 0xc9, 0xd7, 0x34, 0x93, 0x4e, 0xe6, 0xb4, 0x23
]);
pub const SPEC_f03c66878419: BindingSpec = BindingSpec::new(
  ID_f03c66878419,
  BindingKind::Virtual,
  ABI_f03c66878419,
  super::layouts_007::Layout_abff872a3412
);
impl Binding for Binding_f03c66878419 {
  const SPEC: BindingSpec = SPEC_f03c66878419;
}

pub struct Binding_f08b9a0454ac;
pub const ID_f08b9a0454ac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintBase",
  "SetSkeleton",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintBase.SetSkeleton(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*)~System.Boolean"
);
pub const ABI_f08b9a0454ac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x66, 0x39, 0xc7, 0xac, 0x61, 0xe4, 0xee, 0x63, 0x1e, 0x09, 0x89, 0xef, 0x10, 0x5c, 0xd0, 0x06, 0xda, 0xd0,
  0x3d, 0x28, 0x2b, 0x32, 0xdb, 0x7d, 0x37, 0x07, 0x84, 0x70, 0x7b, 0x5b, 0x5a
]);
pub const SPEC_f08b9a0454ac: BindingSpec = BindingSpec::new(
  ID_f08b9a0454ac,
  BindingKind::Direct,
  ABI_f08b9a0454ac,
  super::layouts_007::Layout_abff872a3412
);
impl Binding for Binding_f08b9a0454ac {
  const SPEC: BindingSpec = SPEC_f08b9a0454ac;
}

pub struct Binding_af8fbf481318;
pub const ID_af8fbf481318: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintPin",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintPin.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintPin*"
);
pub const ABI_af8fbf481318: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xea, 0x9d, 0x2f, 0x92, 0x00, 0xb5, 0xa8, 0x73, 0x83, 0x90, 0xa9, 0x99, 0x50, 0x58, 0xc4, 0xad, 0x85, 0x3c,
  0xcf, 0x7f, 0xc7, 0x93, 0x93, 0xa5, 0x66, 0xbb, 0x1d, 0x3f, 0x62, 0x96, 0xf9
]);
pub const SPEC_af8fbf481318: BindingSpec = BindingSpec::new(
  ID_af8fbf481318,
  BindingKind::Direct,
  ABI_af8fbf481318,
  super::layouts_007::Layout_243b7eeb1557
);
impl Binding for Binding_af8fbf481318 {
  const SPEC: BindingSpec = SPEC_af8fbf481318;
}

pub struct Binding_c0bdedee29a4;
pub const ID_c0bdedee29a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Physics",
  "ConstraintSpring",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintSpring.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Physics.ConstraintSpring*"
);
pub const ABI_c0bdedee29a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0x91, 0x33, 0xb2, 0xad, 0x70, 0xdb, 0x7b, 0x61, 0x9a, 0x6a, 0xb9, 0xe5, 0x9b, 0x4e, 0x71, 0x88, 0x0e, 0x1a,
  0x16, 0x91, 0x2d, 0x32, 0x9b, 0xf8, 0x04, 0x4a, 0x9b, 0xb4, 0xe7, 0xfc, 0x63
]);
pub const SPEC_c0bdedee29a4: BindingSpec = BindingSpec::new(
  ID_c0bdedee29a4,
  BindingKind::Direct,
  ABI_c0bdedee29a4,
  super::layouts_007::Layout_445e614d38b5
);
impl Binding for Binding_c0bdedee29a4 {
  const SPEC: BindingSpec = SPEC_c0bdedee29a4;
}

pub struct Binding_c36c0f1ccec7;
pub const ID_c36c0f1ccec7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectColorFilterDarkBlend",
  "UpdateLut",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectColorFilterDarkBlend.UpdateLut"
);
pub const ABI_c36c0f1ccec7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x7f, 0xcc, 0x7d, 0x71, 0x62, 0xda, 0x4a, 0xa8, 0x42, 0x59, 0xf2, 0xf0, 0x67, 0x6d, 0x56, 0x71, 0x60, 0x76,
  0x6a, 0xa3, 0x28, 0x3a, 0x45, 0xde, 0x11, 0x2c, 0xa1, 0xb5, 0x3b, 0xb6, 0xf4
]);
pub const SPEC_c36c0f1ccec7: BindingSpec = BindingSpec::new(
  ID_c36c0f1ccec7,
  BindingKind::Direct,
  ABI_c36c0f1ccec7,
  super::layouts_007::Layout_9f0b1a155753
);
impl Binding for Binding_c36c0f1ccec7 {
  const SPEC: BindingSpec = SPEC_c36c0f1ccec7;
}

pub struct Binding_f35531e0bdb4;
pub const ID_f35531e0bdb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectManager*"
);
pub const ABI_f35531e0bdb4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x82, 0x21, 0x69, 0xcd, 0x60, 0xb2, 0x70, 0xf0, 0xcb, 0x5a, 0x26, 0xed, 0x4c, 0xd0, 0x13, 0x2c, 0x6c, 0x5c,
  0x7b, 0xcb, 0x58, 0xa3, 0xd5, 0x48, 0x41, 0xd1, 0x76, 0xda, 0xd6, 0x36, 0x14
]);
pub const SPEC_f35531e0bdb4: BindingSpec = BindingSpec::new(
  ID_f35531e0bdb4,
  BindingKind::Static,
  ABI_f35531e0bdb4,
  super::layouts_007::Layout_0772d85826d5
);
impl Binding for Binding_f35531e0bdb4 {
  const SPEC: BindingSpec = SPEC_f35531e0bdb4;
}

pub struct Binding_fbf300b8dc9f;
pub const ID_fbf300b8dc9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectPart",
  "Draw",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectPart.Draw"
);
pub const ABI_fbf300b8dc9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x4b, 0x99, 0xc2, 0x14, 0x97, 0x9a, 0x89, 0x2d, 0x18, 0xb1, 0xe9, 0xf9, 0xa5, 0xb9, 0xd9, 0xb3, 0xa8, 0x38,
  0xbe, 0x44, 0x23, 0x13, 0x25, 0x95, 0x06, 0xb0, 0x14, 0x64, 0x25, 0xb5, 0x55
]);
pub const SPEC_fbf300b8dc9f: BindingSpec = BindingSpec::new(
  ID_fbf300b8dc9f,
  BindingKind::Virtual,
  ABI_fbf300b8dc9f,
  super::layouts_007::Layout_1b0d9bd0355d
);
impl Binding for Binding_fbf300b8dc9f {
  const SPEC: BindingSpec = SPEC_fbf300b8dc9f;
}

pub struct Binding_23889f21cc53;
pub const ID_23889f21cc53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectPart",
  "IsValid",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectPart.IsValid~System.Boolean"
);
pub const ABI_23889f21cc53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xf4, 0xd1, 0xd8, 0xa4, 0x6e, 0x41, 0xe0, 0x46, 0x32, 0xbe, 0xa4, 0xe7, 0xe3, 0xae, 0xa0, 0xe6, 0x51, 0x24,
  0x49, 0x3f, 0xb9, 0x79, 0x39, 0x37, 0xd8, 0x09, 0x09, 0x9f, 0x76, 0xa0, 0x08
]);
pub const SPEC_23889f21cc53: BindingSpec = BindingSpec::new(
  ID_23889f21cc53,
  BindingKind::Virtual,
  ABI_23889f21cc53,
  super::layouts_007::Layout_1b0d9bd0355d
);
impl Binding for Binding_23889f21cc53 {
  const SPEC: BindingSpec = SPEC_23889f21cc53;
}

pub struct Binding_46ada289c6e4;
pub const ID_46ada289c6e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectPart",
  "Resolve",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectPart.Resolve~System.Boolean"
);
pub const ABI_46ada289c6e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xef, 0x41, 0x0c, 0xf3, 0x30, 0x9b, 0x62, 0x63, 0x48, 0x21, 0xd6, 0xc2, 0xed, 0xe6, 0x6c, 0x8e, 0xf3, 0xeb,
  0xa3, 0x18, 0x65, 0xb7, 0xee, 0xd8, 0xdb, 0xf3, 0x80, 0x38, 0x16, 0xa9, 0xd2
]);
pub const SPEC_46ada289c6e4: BindingSpec = BindingSpec::new(
  ID_46ada289c6e4,
  BindingKind::Virtual,
  ABI_46ada289c6e4,
  super::layouts_007::Layout_1b0d9bd0355d
);
impl Binding for Binding_46ada289c6e4 {
  const SPEC: BindingSpec = SPEC_46ada289c6e4;
}

pub struct Binding_4132fa113851;
pub const ID_4132fa113851: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect",
  "PostEffectResources",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectResources.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.PostEffect.PostEffectResources*"
);
pub const ABI_4132fa113851: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x61, 0x5b, 0x9e, 0xac, 0x76, 0xc2, 0xe6, 0x54, 0xdc, 0xc6, 0x47, 0x99, 0x06, 0x77, 0xa4, 0xba, 0x52, 0x84,
  0x09, 0x9c, 0x90, 0xac, 0x23, 0x3f, 0xa4, 0x2a, 0xf2, 0x15, 0xa2, 0x23, 0xf9
]);
pub const SPEC_4132fa113851: BindingSpec = BindingSpec::new(
  ID_4132fa113851,
  BindingKind::Static,
  ABI_4132fa113851,
  super::layouts_007::Layout_0db3e1d05932
);
impl Binding for Binding_4132fa113851 {
  const SPEC: BindingSpec = SPEC_4132fa113851;
}

pub struct Binding_d2d11561fa3a;
pub const ID_d2d11561fa3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Primitive",
  "Release",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Primitive.Release.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Primitive.Release*"
);
pub const ABI_d2d11561fa3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0x4e, 0x1a, 0x07, 0x55, 0xa2, 0xd6, 0x74, 0x38, 0x82, 0x11, 0x29, 0x86, 0xaf, 0xc1, 0xb2, 0x88, 0x17, 0x6b,
  0x76, 0xcd, 0x42, 0xa7, 0x10, 0xf0, 0xbe, 0x65, 0x76, 0x4c, 0x51, 0x8d, 0xb7
]);
pub const SPEC_d2d11561fa3a: BindingSpec = BindingSpec::new(
  ID_d2d11561fa3a,
  BindingKind::Static,
  ABI_d2d11561fa3a,
  super::layouts_008::Layout_ec10d302daaf
);
impl Binding for Binding_d2d11561fa3a {
  const SPEC: BindingSpec = SPEC_d2d11561fa3a;
}

pub struct Binding_de3f0502f54c;
pub const ID_de3f0502f54c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "ReferencedClassBase",
  "Cleanup",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase.Cleanup"
);
pub const ABI_de3f0502f54c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x3e, 0x85, 0x3c, 0x7d, 0x09, 0x5a, 0xea, 0x26, 0x81, 0x73, 0x78, 0xf2, 0xff, 0x11, 0x79, 0x48, 0x8b, 0xe8,
  0x78, 0xdf, 0x87, 0xa9, 0xc4, 0x71, 0x63, 0x73, 0x6f, 0x74, 0x00, 0xee, 0x13
]);
pub const SPEC_de3f0502f54c: BindingSpec = BindingSpec::new(
  ID_de3f0502f54c,
  BindingKind::Virtual,
  ABI_de3f0502f54c,
  super::layouts_008::Layout_ff374d655755
);
impl Binding for Binding_de3f0502f54c {
  const SPEC: BindingSpec = SPEC_de3f0502f54c;
}

pub struct Binding_92529a1195e1;
pub const ID_92529a1195e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "ReferencedClassBase",
  "DecRef",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase.DecRef~System.Int32"
);
pub const ABI_92529a1195e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0xa9, 0xd6, 0x09, 0x93, 0xe3, 0xd3, 0xb0, 0x0c, 0xb3, 0xed, 0x54, 0x00, 0x7c, 0x64, 0x05, 0x5e, 0x0d, 0x8b,
  0xdd, 0x79, 0x3d, 0x2b, 0x49, 0x69, 0xe0, 0xde, 0x9f, 0x40, 0xe9, 0xe0, 0x91
]);
pub const SPEC_92529a1195e1: BindingSpec = BindingSpec::new(
  ID_92529a1195e1,
  BindingKind::Virtual,
  ABI_92529a1195e1,
  super::layouts_008::Layout_ff374d655755
);
impl Binding for Binding_92529a1195e1 {
  const SPEC: BindingSpec = SPEC_92529a1195e1;
}

pub struct Binding_3274c71b1191;
pub const ID_3274c71b1191: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "ReferencedClassBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase*"
);
pub const ABI_3274c71b1191: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0x37, 0x3c, 0x53, 0xdb, 0x29, 0x7e, 0xb9, 0x67, 0x47, 0x97, 0xf0, 0x03, 0xf3, 0xd4, 0xc1, 0xd1, 0x25, 0x23,
  0x0f, 0xd0, 0x18, 0xfb, 0xd4, 0x3b, 0x4e, 0xf9, 0xb9, 0xb3, 0x46, 0x6d, 0x70
]);
pub const SPEC_3274c71b1191: BindingSpec = BindingSpec::new(
  ID_3274c71b1191,
  BindingKind::Virtual,
  ABI_3274c71b1191,
  super::layouts_008::Layout_ff374d655755
);
impl Binding for Binding_3274c71b1191 {
  const SPEC: BindingSpec = SPEC_3274c71b1191;
}

pub struct Binding_024ac1d59f1b;
pub const ID_024ac1d59f1b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "ReferencedClassBase",
  "IncRef",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.ReferencedClassBase.IncRef~System.Int32"
);
pub const ABI_024ac1d59f1b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xed, 0x9b, 0x8c, 0x13, 0x2e, 0xd0, 0xb2, 0xaa, 0x07, 0x23, 0x07, 0xbd, 0xdd, 0x18, 0x0b, 0x30, 0xca, 0xa1,
  0x9e, 0xe4, 0xb1, 0xe5, 0x19, 0xef, 0xa7, 0xe9, 0x37, 0x10, 0x79, 0xb1, 0xf8
]);
pub const SPEC_024ac1d59f1b: BindingSpec = BindingSpec::new(
  ID_024ac1d59f1b,
  BindingKind::Virtual,
  ABI_024ac1d59f1b,
  super::layouts_008::Layout_ff374d655755
);
impl Binding for Binding_024ac1d59f1b {
  const SPEC: BindingSpec = SPEC_024ac1d59f1b;
}

pub struct Binding_68ca36df764c;
pub const ID_68ca36df764c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "GraphicsConfig",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.GraphicsConfig.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Render.GraphicsConfig*"
);
pub const ABI_68ca36df764c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xe6, 0x33, 0xff, 0xab, 0x9f, 0x32, 0xc0, 0x1f, 0x5a, 0x61, 0x76, 0xc4, 0xd8, 0x08, 0x4b, 0x4c, 0xae, 0x01,
  0x49, 0x6b, 0xc8, 0x21, 0x32, 0x5d, 0x13, 0x1a, 0xd7, 0x30, 0x84, 0xa9, 0xea
]);
pub const SPEC_68ca36df764c: BindingSpec = BindingSpec::new(
  ID_68ca36df764c,
  BindingKind::Static,
  ABI_68ca36df764c,
  super::layouts_008::Layout_81cf249bad9e
);
impl Binding for Binding_68ca36df764c {
  const SPEC: BindingSpec = SPEC_68ca36df764c;
}

pub struct Binding_5c3e82f20871;
pub const ID_5c3e82f20871: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "Model",
  "ModelDrawInit",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Model.ModelDrawInit(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ModelResourceHandle*,FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.Callback*,FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.Callback*)~System.Boolean"
);
pub const ABI_5c3e82f20871: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0xad, 0xde, 0xe0, 0x0d, 0x4f, 0x88, 0x34, 0x89, 0xde, 0x1a, 0xc0, 0x98, 0xfd, 0x6b, 0x23, 0x57, 0x55, 0x34,
  0x64, 0xd2, 0xdd, 0x78, 0xa1, 0x63, 0xbf, 0xb9, 0x1b, 0x5b, 0xee, 0x98, 0xa8
]);
pub const SPEC_5c3e82f20871: BindingSpec = BindingSpec::new(
  ID_5c3e82f20871,
  BindingKind::Direct,
  ABI_5c3e82f20871,
  super::layouts_008::Layout_c80c4dd04695
);
impl Binding for Binding_5c3e82f20871 {
  const SPEC: BindingSpec = SPEC_5c3e82f20871;
}

pub struct Binding_2913f06f02ab;
pub const ID_2913f06f02ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "ModelRenderer",
  "OnRenderMaterial",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.OnRenderMaterial(FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.OnRenderMaterialParams2*,FFXIVClientStructs.FFXIV.Client.Graphics.Render.Material*,System.UInt32)~System.UInt16*"
);
pub const ABI_2913f06f02ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x3d, 0x4d, 0x90, 0x16, 0x6d, 0x49, 0x2e, 0xf4, 0x48, 0x05, 0x2b, 0x68, 0x0d, 0xfb, 0x93, 0x9b, 0xfb, 0x76,
  0x84, 0x41, 0xf3, 0x68, 0xbe, 0x6c, 0x22, 0x87, 0xac, 0x46, 0xb9, 0xfa, 0x63
]);
pub const SPEC_2913f06f02ab: BindingSpec = BindingSpec::new(
  ID_2913f06f02ab,
  BindingKind::Direct,
  ABI_2913f06f02ab,
  super::layouts_008::Layout_9af5c251b7b3
);
impl Binding for Binding_2913f06f02ab {
  const SPEC: BindingSpec = SPEC_2913f06f02ab;
}
