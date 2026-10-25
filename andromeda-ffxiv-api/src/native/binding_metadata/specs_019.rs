#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_8308708c878f;
pub const ID_8308708c878f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "OffscreenRenderingManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.OffscreenRenderingManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Render.OffscreenRenderingManager*"
);
pub const ABI_8308708c878f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xe4, 0x1c, 0x01, 0x1e, 0xfd, 0x53, 0x5d, 0x29, 0x5f, 0xa6, 0x2d, 0x2e, 0xcc, 0x4a, 0x6e, 0x68, 0x62, 0xbd,
  0x03, 0x06, 0x22, 0xce, 0xb3, 0xb3, 0x19, 0x0c, 0x5a, 0x8a, 0x04, 0x7e, 0xa4
]);
pub const SPEC_8308708c878f: BindingSpec = BindingSpec::new(
  ID_8308708c878f,
  BindingKind::Static,
  ABI_8308708c878f,
  super::layouts_008::Layout_b09bf894cb50
);
impl Binding for Binding_8308708c878f {
  const SPEC: BindingSpec = SPEC_8308708c878f;
}

pub struct Binding_2154bbbb478c;
pub const ID_2154bbbb478c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "RenderTargetManager",
  "GetCharaViewTexture",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager.GetCharaViewTexture(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*"
);
pub const ABI_2154bbbb478c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x16, 0x76, 0xf7, 0x5b, 0x6b, 0xc2, 0xfd, 0x58, 0x66, 0x74, 0x2f, 0xaa, 0xdb, 0xb8, 0x88, 0x6c, 0xe6, 0x5d,
  0xe7, 0x05, 0xd5, 0xb9, 0xad, 0x49, 0x00, 0x18, 0xb7, 0xa7, 0x5e, 0x61, 0xd1
]);
pub const SPEC_2154bbbb478c: BindingSpec = BindingSpec::new(
  ID_2154bbbb478c,
  BindingKind::Direct,
  ABI_2154bbbb478c,
  super::layouts_008::Layout_20fcd3e65bea
);
impl Binding for Binding_2154bbbb478c {
  const SPEC: BindingSpec = SPEC_2154bbbb478c;
}

pub struct Binding_3406fd02f105;
pub const ID_3406fd02f105: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "RenderTargetManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Render.RenderTargetManager*"
);
pub const ABI_3406fd02f105: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x45, 0x68, 0x8b, 0x99, 0xb1, 0xaa, 0xe6, 0x0d, 0x42, 0xa7, 0x26, 0x5c, 0x7e, 0x1e, 0x53, 0x94, 0xcf, 0xcd,
  0xc6, 0x20, 0xca, 0x14, 0x83, 0x14, 0x44, 0x8a, 0x38, 0x20, 0xf2, 0xea, 0xcb
]);
pub const SPEC_3406fd02f105: BindingSpec = BindingSpec::new(
  ID_3406fd02f105,
  BindingKind::Static,
  ABI_3406fd02f105,
  super::layouts_008::Layout_20fcd3e65bea
);
impl Binding for Binding_3406fd02f105 {
  const SPEC: BindingSpec = SPEC_3406fd02f105;
}

pub struct Binding_97e5954a02c7;
pub const ID_97e5954a02c7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "Skeleton",
  "FinishAnimation",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton.FinishAnimation(System.Single)"
);
pub const ABI_97e5954a02c7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0xe1, 0x5d, 0x73, 0xac, 0x57, 0xb3, 0x26, 0x4f, 0x61, 0x03, 0x10, 0x9e, 0x61, 0x1e, 0x72, 0xda, 0xee, 0xaf,
  0x25, 0x30, 0x55, 0x00, 0x78, 0x4e, 0xdc, 0x8e, 0x58, 0xb6, 0xe1, 0x58, 0xfd
]);
pub const SPEC_97e5954a02c7: BindingSpec = BindingSpec::new(
  ID_97e5954a02c7,
  BindingKind::Direct,
  ABI_97e5954a02c7,
  super::layouts_008::Layout_524da16846a5
);
impl Binding for Binding_97e5954a02c7 {
  const SPEC: BindingSpec = SPEC_97e5954a02c7;
}

pub struct Binding_7c05c0505fbc;
pub const ID_7c05c0505fbc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "Skeleton",
  "SortedSkeletonCount",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton.SortedSkeletonCount~System.Int32*"
);
pub const ABI_7c05c0505fbc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0xc7, 0x19, 0x73, 0xf3, 0x0c, 0xf3, 0xd0, 0xbb, 0x4a, 0x05, 0xb1, 0x06, 0x63, 0x2d, 0x16, 0x39, 0x1b, 0xb0,
  0x85, 0xf2, 0x76, 0xc7, 0xa6, 0x30, 0x15, 0x17, 0x8f, 0x9d, 0xef, 0x74, 0x7d
]);
pub const SPEC_7c05c0505fbc: BindingSpec = BindingSpec::new(
  ID_7c05c0505fbc,
  BindingKind::Static,
  ABI_7c05c0505fbc,
  super::layouts_008::Layout_524da16846a5
);
impl Binding for Binding_7c05c0505fbc {
  const SPEC: BindingSpec = SPEC_7c05c0505fbc;
}

pub struct Binding_2c384023bb61;
pub const ID_2c384023bb61: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "Skeleton",
  "SortedSkeletons",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton.SortedSkeletons~FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton.SortedSkeletonList*"
);
pub const ABI_2c384023bb61: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xc1, 0x71, 0x65, 0x7b, 0x33, 0x31, 0x06, 0x0c, 0x57, 0xf9, 0x27, 0xc8, 0x89, 0xf0, 0x12, 0x9d, 0xa5, 0x0a,
  0x95, 0x09, 0xca, 0xab, 0xa4, 0xd1, 0x12, 0x7b, 0xdb, 0x2d, 0xe5, 0xc1, 0xac
]);
pub const SPEC_2c384023bb61: BindingSpec = BindingSpec::new(
  ID_2c384023bb61,
  BindingKind::Static,
  ABI_2c384023bb61,
  super::layouts_008::Layout_524da16846a5
);
impl Binding for Binding_2c384023bb61 {
  const SPEC: BindingSpec = SPEC_2c384023bb61;
}

pub struct Binding_6a3f77a9ee59;
pub const ID_6a3f77a9ee59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "Skeleton",
  "UpdateAnimations",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton.UpdateAnimations(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*,System.Single)"
);
pub const ABI_6a3f77a9ee59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0xbd, 0xa4, 0xaa, 0xbc, 0x10, 0x95, 0x9c, 0x4e, 0xce, 0xfd, 0x23, 0x8f, 0x91, 0xed, 0xb2, 0xa3, 0xd8, 0xed,
  0xa4, 0x3b, 0x3f, 0x6a, 0x64, 0xaf, 0xa9, 0xbc, 0x72, 0x0e, 0xae, 0xd0, 0x00
]);
pub const SPEC_6a3f77a9ee59: BindingSpec = BindingSpec::new(
  ID_6a3f77a9ee59,
  BindingKind::Direct,
  ABI_6a3f77a9ee59,
  super::layouts_008::Layout_524da16846a5
);
impl Binding for Binding_6a3f77a9ee59 {
  const SPEC: BindingSpec = SPEC_6a3f77a9ee59;
}

pub struct Binding_66bd2545de5d;
pub const ID_66bd2545de5d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "SkeletonHelper",
  "SyncModelSpacePoses",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.SkeletonHelper.SyncModelSpacePoses(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*)"
);
pub const ABI_66bd2545de5d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0xc3, 0xc9, 0x7f, 0xbe, 0x65, 0x29, 0x84, 0x32, 0x0c, 0x30, 0x94, 0xac, 0xa3, 0xaf, 0xc1, 0x8c, 0xb1, 0xf7,
  0x37, 0x97, 0x71, 0xa1, 0x2a, 0x63, 0xe3, 0xf8, 0xf5, 0x0e, 0xf0, 0xf9, 0x28
]);
pub const SPEC_66bd2545de5d: BindingSpec = BindingSpec::new(
  ID_66bd2545de5d,
  BindingKind::Direct,
  ABI_66bd2545de5d,
  super::layouts_008::Layout_a772009ee65f
);
impl Binding for Binding_66bd2545de5d {
  const SPEC: BindingSpec = SPEC_66bd2545de5d;
}

pub struct Binding_61986d980499;
pub const ID_61986d980499: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "SkeletonUpdater",
  "AppendSkeleton",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.SkeletonUpdater.AppendSkeleton(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*)"
);
pub const ABI_61986d980499: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xff, 0xb0, 0xb4, 0x0f, 0xa9, 0xa7, 0xa2, 0x62, 0x37, 0xc9, 0x66, 0xa1, 0x3e, 0x62, 0xb9, 0xfc, 0xa4, 0xbc,
  0x40, 0x83, 0x52, 0xbe, 0x37, 0xdf, 0xd5, 0xa7, 0xce, 0x8f, 0x7f, 0xea, 0x7e
]);
pub const SPEC_61986d980499: BindingSpec = BindingSpec::new(
  ID_61986d980499,
  BindingKind::Direct,
  ABI_61986d980499,
  super::layouts_008::Layout_51128a7a3b67
);
impl Binding for Binding_61986d980499 {
  const SPEC: BindingSpec = SPEC_61986d980499;
}

pub struct Binding_b8ce227b1a70;
pub const ID_b8ce227b1a70: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "SkeletonUpdater",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.SkeletonUpdater.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Render.SkeletonUpdater*"
);
pub const ABI_b8ce227b1a70: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0xa2, 0x25, 0x2c, 0x87, 0x59, 0x4e, 0xaa, 0x4f, 0xc1, 0x62, 0xa9, 0x55, 0x3b, 0x61, 0x8b, 0xcf, 0xcf, 0xdf,
  0x90, 0x64, 0x07, 0xf6, 0x8f, 0x19, 0x13, 0x30, 0xd5, 0xe3, 0xdc, 0xeb, 0x61
]);
pub const SPEC_b8ce227b1a70: BindingSpec = BindingSpec::new(
  ID_b8ce227b1a70,
  BindingKind::Static,
  ABI_b8ce227b1a70,
  super::layouts_008::Layout_51128a7a3b67
);
impl Binding for Binding_b8ce227b1a70 {
  const SPEC: BindingSpec = SPEC_b8ce227b1a70;
}

pub struct Binding_4eefebb21879;
pub const ID_4eefebb21879: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "SkeletonUpdater",
  "SampleAnimations",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.SkeletonUpdater.SampleAnimations(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Skeleton*,System.Single,FFXIVClientStructs.Havok.Common.Base.Container.Array.hkArray{FFXIVClientStructs.Interop.Pointer{FFXIVClientStructs.Havok.Animation.Playback.SampleAndBlend.hkaSampleBlendJob}}*)"
);
pub const ABI_4eefebb21879: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0xa7, 0xeb, 0x44, 0x0a, 0x07, 0x78, 0x36, 0x08, 0xdb, 0x4c, 0x89, 0x55, 0x28, 0xfb, 0x11, 0xdc, 0x74, 0xbf,
  0xdc, 0xed, 0x2f, 0x45, 0xb7, 0x54, 0x5b, 0x9c, 0x0a, 0x4a, 0x22, 0xf0, 0x03
]);
pub const SPEC_4eefebb21879: BindingSpec = BindingSpec::new(
  ID_4eefebb21879,
  BindingKind::Direct,
  ABI_4eefebb21879,
  super::layouts_008::Layout_51128a7a3b67
);
impl Binding for Binding_4eefebb21879 {
  const SPEC: BindingSpec = SPEC_4eefebb21879;
}

pub struct Binding_a504e1919c15;
pub const ID_a504e1919c15: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "TerrainPlate",
  "ComputeAxisAlignedBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.TerrainPlate.ComputeAxisAlignedBounds(FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*"
);
pub const ABI_a504e1919c15: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xff, 0x57, 0x5a, 0x46, 0xbd, 0x86, 0xbf, 0x26, 0x61, 0xfc, 0xa3, 0x1d, 0x49, 0x4f, 0x05, 0x30, 0xec, 0x37,
  0x77, 0x29, 0xbf, 0x29, 0x7a, 0x09, 0x2b, 0x6f, 0xa3, 0x2f, 0x14, 0x5f, 0x0a
]);
pub const SPEC_a504e1919c15: BindingSpec = BindingSpec::new(
  ID_a504e1919c15,
  BindingKind::Direct,
  ABI_a504e1919c15,
  super::layouts_008::Layout_ebb680878cc4
);
impl Binding for Binding_a504e1919c15 {
  const SPEC: BindingSpec = SPEC_a504e1919c15;
}

pub struct Binding_6a9118e12283;
pub const ID_6a9118e12283: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "VerticalFogPlate",
  "ComputeAxisAlignedBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.VerticalFogPlate.ComputeAxisAlignedBounds(FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*"
);
pub const ABI_6a9118e12283: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x41, 0x20, 0x31, 0xc1, 0xb4, 0x96, 0x5e, 0xf7, 0x97, 0xab, 0x91, 0x0f, 0x52, 0xa2, 0x04, 0x24, 0xdc, 0x23, 0x81,
  0x13, 0x3d, 0x91, 0xef, 0xe7, 0x86, 0x5d, 0x51, 0xa8, 0x9a, 0x37, 0x9b, 0x14
]);
pub const SPEC_6a9118e12283: BindingSpec = BindingSpec::new(
  ID_6a9118e12283,
  BindingKind::Direct,
  ABI_6a9118e12283,
  super::layouts_008::Layout_8439f03fc84d
);
impl Binding for Binding_6a9118e12283 {
  const SPEC: BindingSpec = SPEC_6a9118e12283;
}

pub struct Binding_ef5bfded312a;
pub const ID_ef5bfded312a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Render",
  "WaterPlate",
  "ComputeAxisAlignedBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Render.WaterPlate.ComputeAxisAlignedBounds(FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*"
);
pub const ABI_ef5bfded312a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0xe3, 0x76, 0x5d, 0x3a, 0x31, 0x54, 0xd2, 0x32, 0x0e, 0xeb, 0x10, 0xa4, 0x29, 0xae, 0x1a, 0x8b, 0x0c, 0x6f,
  0xbc, 0xd7, 0xdd, 0xdc, 0x5c, 0xee, 0x96, 0x2b, 0x6f, 0x35, 0xe0, 0xac, 0x22
]);
pub const SPEC_ef5bfded312a: BindingSpec = BindingSpec::new(
  ID_ef5bfded312a,
  BindingKind::Direct,
  ABI_ef5bfded312a,
  super::layouts_008::Layout_6985af381673
);
impl Binding for Binding_ef5bfded312a {
  const SPEC: BindingSpec = SPEC_ef5bfded312a;
}

pub struct Binding_b2761219a6e3;
pub const ID_b2761219a6e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "BgObject",
  "ResetFlags",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.BgObject.ResetFlags"
);
pub const ABI_b2761219a6e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0xcc, 0xc8, 0x6d, 0xe6, 0xc5, 0x26, 0x39, 0xb2, 0x71, 0x33, 0x6d, 0xc2, 0x04, 0x0d, 0xc7, 0x90, 0xf1, 0xc2,
  0xb9, 0x7b, 0x56, 0xd6, 0x76, 0x01, 0xca, 0x3e, 0xab, 0x83, 0x5a, 0xd2, 0x75
]);
pub const SPEC_b2761219a6e3: BindingSpec = BindingSpec::new(
  ID_b2761219a6e3,
  BindingKind::Direct,
  ABI_b2761219a6e3,
  super::layouts_008::Layout_e4b0ec44a0d1
);
impl Binding for Binding_b2761219a6e3 {
  const SPEC: BindingSpec = SPEC_b2761219a6e3;
}

pub struct Binding_c0925a2eefa7;
pub const ID_c0925a2eefa7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "BgObjectStainBuffer",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.BgObjectStainBuffer.Initialize(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ModelResourceHandle*)~System.Boolean"
);
pub const ABI_c0925a2eefa7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0xa5, 0x13, 0x8a, 0x9a, 0x1e, 0xed, 0x8e, 0x24, 0xa0, 0x30, 0xa6, 0x76, 0xd6, 0xad, 0xa6, 0x93, 0xb2, 0x9e,
  0x3a, 0x88, 0x0a, 0x69, 0xec, 0xbf, 0x2c, 0xec, 0xc1, 0x74, 0x89, 0x0d, 0xfd
]);
pub const SPEC_c0925a2eefa7: BindingSpec = BindingSpec::new(
  ID_c0925a2eefa7,
  BindingKind::Direct,
  ABI_c0925a2eefa7,
  super::layouts_008::Layout_155a4ee447e9
);
impl Binding for Binding_c0925a2eefa7 {
  const SPEC: BindingSpec = SPEC_c0925a2eefa7;
}

pub struct Binding_c83fd479edec;
pub const ID_c83fd479edec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Camera",
  "ScreenPointToRay",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Camera.ScreenPointToRay(FFXIVClientStructs.FFXIV.Client.Graphics.Ray*,System.Int32,System.Int32)~FFXIVClientStructs.FFXIV.Client.Graphics.Ray*"
);
pub const ABI_c83fd479edec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x80, 0xa9, 0x7b, 0x25, 0xf8, 0x7e, 0xa3, 0x86, 0x10, 0xec, 0x86, 0xaf, 0xf7, 0x37, 0x20, 0xc9, 0x53, 0xc5,
  0xd7, 0xc5, 0xfd, 0xdf, 0xc1, 0xb7, 0x31, 0xcb, 0x61, 0xf1, 0x1a, 0xcd, 0x80
]);
pub const SPEC_c83fd479edec: BindingSpec = BindingSpec::new(
  ID_c83fd479edec,
  BindingKind::Direct,
  ABI_c83fd479edec,
  super::layouts_008::Layout_b0739c327b59
);
impl Binding for Binding_c83fd479edec {
  const SPEC: BindingSpec = SPEC_c83fd479edec;
}

pub struct Binding_95edb80877a9;
pub const ID_95edb80877a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Camera",
  "WorldToScreenPoint",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Camera.WorldToScreenPoint(FFXIVClientStructs.FFXIV.Common.Math.Vector2*,FFXIVClientStructs.FFXIV.Common.Math.Vector3*)~FFXIVClientStructs.FFXIV.Common.Math.Vector2*"
);
pub const ABI_95edb80877a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x01, 0xf6, 0x5e, 0xb6, 0xe8, 0x19, 0x87, 0x46, 0x3a, 0x68, 0x5d, 0x75, 0xfa, 0x7c, 0xe3, 0xbc, 0x99, 0x07,
  0x9e, 0xfc, 0x49, 0x24, 0x5a, 0xb3, 0x8c, 0x5c, 0xd5, 0xc2, 0x1d, 0xfa, 0x14
]);
pub const SPEC_95edb80877a9: BindingSpec = BindingSpec::new(
  ID_95edb80877a9,
  BindingKind::Direct,
  ABI_95edb80877a9,
  super::layouts_008::Layout_b0739c327b59
);
impl Binding for Binding_95edb80877a9 {
  const SPEC: BindingSpec = SPEC_95edb80877a9;
}

pub struct Binding_00d450d7f64c;
pub const ID_00d450d7f64c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CameraManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CameraManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CameraManager*"
);
pub const ABI_00d450d7f64c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xd4, 0x1e, 0xfd, 0x67, 0x11, 0x51, 0x42, 0xe4, 0x22, 0x7e, 0x64, 0xa9, 0x1e, 0xc6, 0x7d, 0xb1, 0xa0, 0x0e,
  0x33, 0x95, 0x71, 0xce, 0xa8, 0x27, 0x99, 0x32, 0xbc, 0x58, 0x42, 0x81, 0x46
]);
pub const SPEC_00d450d7f64c: BindingSpec = BindingSpec::new(
  ID_00d450d7f64c,
  BindingKind::Static,
  ABI_00d450d7f64c,
  super::layouts_008::Layout_76b97c0166bd
);
impl Binding for Binding_00d450d7f64c {
  const SPEC: BindingSpec = SPEC_00d450d7f64c;
}

pub struct Binding_09471c71c8aa;
pub const ID_09471c71c8aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "Create",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.Create(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.CustomizeData*,FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId*,System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase*"
);
pub const ABI_09471c71c8aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x70, 0x8c, 0x14, 0x24, 0x7b, 0x60, 0xff, 0xff, 0x13, 0x6a, 0xa2, 0x6d, 0xa4, 0x6c, 0x06, 0x19, 0x4a, 0xfc, 0xdb,
  0x53, 0x42, 0xed, 0x45, 0xc4, 0x82, 0xd1, 0xa7, 0xb5, 0xbb, 0x77, 0x15, 0xf8
]);
pub const SPEC_09471c71c8aa: BindingSpec = BindingSpec::new(
  ID_09471c71c8aa,
  BindingKind::Direct,
  ABI_09471c71c8aa,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_09471c71c8aa {
  const SPEC: BindingSpec = SPEC_09471c71c8aa;
}

pub struct Binding_5ae5e126819b;
pub const ID_5ae5e126819b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "CreateDeformer",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.CreateDeformer(System.UInt32)~System.IntPtr"
);
pub const ABI_5ae5e126819b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x01, 0xa6, 0x69, 0xa6, 0x74, 0x65, 0x7d, 0xb0, 0x33, 0x0b, 0x98, 0x82, 0xb8, 0xe2, 0x0f, 0xa7, 0xbf, 0x7e,
  0x12, 0x73, 0x35, 0x00, 0xda, 0xb0, 0x6a, 0x8b, 0xad, 0x2a, 0x2e, 0x5f, 0x15
]);
pub const SPEC_5ae5e126819b: BindingSpec = BindingSpec::new(
  ID_5ae5e126819b,
  BindingKind::Virtual,
  ABI_5ae5e126819b,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_5ae5e126819b {
  const SPEC: BindingSpec = SPEC_5ae5e126819b;
}

pub struct Binding_da23291b08d3;
pub const ID_da23291b08d3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "CreateRenderModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.CreateRenderModel(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ModelResourceHandle*,System.IntPtr)~FFXIVClientStructs.FFXIV.Client.Graphics.Render.Model*"
);
pub const ABI_da23291b08d3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0x8a, 0xd9, 0x9f, 0x56, 0x60, 0x7b, 0x1d, 0xf3, 0x11, 0xf3, 0x21, 0x32, 0x4b, 0x51, 0x64, 0xa8, 0x31, 0x68,
  0xf0, 0x9d, 0x7b, 0xb3, 0x7f, 0x0c, 0x12, 0x7f, 0xee, 0xc9, 0xeb, 0xd1, 0xf4
]);
pub const SPEC_da23291b08d3: BindingSpec = BindingSpec::new(
  ID_da23291b08d3,
  BindingKind::Virtual,
  ABI_da23291b08d3,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_da23291b08d3 {
  const SPEC: BindingSpec = SPEC_da23291b08d3;
}

pub struct Binding_6adb9b363fac;
pub const ID_6adb9b363fac: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "Destroy",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.Destroy"
);
pub const ABI_6adb9b363fac: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0xfe, 0x51, 0xbd, 0x94, 0x2d, 0x88, 0x49, 0xd0, 0x01, 0xd6, 0x92, 0xb5, 0x34, 0xf9, 0x04, 0x53, 0xb0, 0x78,
  0x9b, 0xca, 0x8f, 0x63, 0x7c, 0x2b, 0x9e, 0x31, 0x13, 0x43, 0xbd, 0xf4, 0xba
]);
pub const SPEC_6adb9b363fac: BindingSpec = BindingSpec::new(
  ID_6adb9b363fac,
  BindingKind::Direct,
  ABI_6adb9b363fac,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_6adb9b363fac {
  const SPEC: BindingSpec = SPEC_6adb9b363fac;
}

pub struct Binding_0a5aeee6d415;
pub const ID_0a5aeee6d415: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "GetDyeForSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.GetDyeForSlot(System.UInt32,System.UInt32)~System.Byte"
);
pub const ABI_0a5aeee6d415: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x5c, 0xcf, 0x98, 0xb6, 0x2b, 0xcd, 0xb1, 0x15, 0xd5, 0x18, 0xc9, 0xa6, 0xcc, 0x6e, 0xe3, 0x58, 0xb6, 0x0c,
  0x90, 0x26, 0x8c, 0x3a, 0x2f, 0x0d, 0x6b, 0xe0, 0xf9, 0x8c, 0xa3, 0xb0, 0xd8
]);
pub const SPEC_0a5aeee6d415: BindingSpec = BindingSpec::new(
  ID_0a5aeee6d415,
  BindingKind::Virtual,
  ABI_0a5aeee6d415,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_0a5aeee6d415 {
  const SPEC: BindingSpec = SPEC_0a5aeee6d415;
}

pub struct Binding_a2778e577ba4;
pub const ID_a2778e577ba4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "GetEquipmentSlotModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.GetEquipmentSlotModel(FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId*,System.UInt32)"
);
pub const ABI_a2778e577ba4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0xed, 0xcf, 0x03, 0xe3, 0xdc, 0xc5, 0xc6, 0xab, 0x60, 0x21, 0x49, 0x72, 0x90, 0x8f, 0x16, 0x23, 0x96, 0xa4,
  0x6d, 0x9e, 0x6e, 0xe3, 0xc9, 0xfc, 0x1c, 0xdd, 0x72, 0xa7, 0x62, 0xe9, 0x03
]);
pub const SPEC_a2778e577ba4: BindingSpec = BindingSpec::new(
  ID_a2778e577ba4,
  BindingKind::Virtual,
  ABI_a2778e577ba4,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_a2778e577ba4 {
  const SPEC: BindingSpec = SPEC_a2778e577ba4;
}

pub struct Binding_c3f029bbbce1;
pub const ID_c3f029bbbce1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "GetGlassesSlotModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.GetGlassesSlotModel(FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId*,System.UInt32)"
);
pub const ABI_c3f029bbbce1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x05, 0x24, 0x73, 0x4b, 0x97, 0x0b, 0x3e, 0xec, 0xaa, 0xf1, 0x8f, 0x60, 0x1a, 0x0f, 0xc3, 0x10, 0xd5, 0x71,
  0xe0, 0x25, 0xdf, 0xac, 0x64, 0x29, 0xfb, 0x22, 0x2e, 0x36, 0xdf, 0xd3, 0x55
]);
pub const SPEC_c3f029bbbce1: BindingSpec = BindingSpec::new(
  ID_c3f029bbbce1,
  BindingKind::Virtual,
  ABI_c3f029bbbce1,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_c3f029bbbce1 {
  const SPEC: BindingSpec = SPEC_c3f029bbbce1;
}

pub struct Binding_4c1716b46852;
pub const ID_4c1716b46852: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "IsFreeCompanyCrestVisibleOnSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.IsFreeCompanyCrestVisibleOnSlot(System.Byte)~System.Boolean"
);
pub const ABI_4c1716b46852: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0x3b, 0x24, 0xee, 0x8c, 0xdd, 0x58, 0x1b, 0x10, 0x18, 0x94, 0xef, 0x35, 0x6a, 0x66, 0x50, 0x69, 0x74, 0x18,
  0xfd, 0xef, 0x96, 0x73, 0x70, 0x35, 0xbf, 0x21, 0xaf, 0x2c, 0x96, 0x94, 0xa7
]);
pub const SPEC_4c1716b46852: BindingSpec = BindingSpec::new(
  ID_4c1716b46852,
  BindingKind::Virtual,
  ABI_4c1716b46852,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_4c1716b46852 {
  const SPEC: BindingSpec = SPEC_4c1716b46852;
}

pub struct Binding_411d6f98730e;
pub const ID_411d6f98730e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "LoadSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.LoadSlot(System.UInt32)"
);
pub const ABI_411d6f98730e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xcc, 0xf3, 0x49, 0xe8, 0x55, 0x8e, 0x71, 0x98, 0xaf, 0x4d, 0x20, 0x5c, 0x58, 0x0e, 0xc5, 0x99, 0x18, 0xdc,
  0x33, 0xe3, 0x1c, 0x99, 0xc3, 0x55, 0x8f, 0x82, 0x6f, 0x36, 0x9b, 0x4e, 0xd3
]);
pub const SPEC_411d6f98730e: BindingSpec = BindingSpec::new(
  ID_411d6f98730e,
  BindingKind::Virtual,
  ABI_411d6f98730e,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_411d6f98730e {
  const SPEC: BindingSpec = SPEC_411d6f98730e;
}

pub struct Binding_8256ed90a125;
pub const ID_8256ed90a125: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "OnRenderMaterial",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.OnRenderMaterial(FFXIVClientStructs.FFXIV.Client.Graphics.Render.ModelRenderer.OnRenderMaterialParams*)"
);
pub const ABI_8256ed90a125: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xc1, 0x4c, 0x62, 0xdf, 0xe7, 0xbe, 0x63, 0x44, 0x90, 0x88, 0x2f, 0xa0, 0x14, 0x35, 0x14, 0xed, 0x1f, 0x8c,
  0xa4, 0x39, 0xde, 0x5e, 0x4b, 0x7f, 0x6a, 0xd9, 0x33, 0x28, 0xba, 0xfa, 0xe0
]);
pub const SPEC_8256ed90a125: BindingSpec = BindingSpec::new(
  ID_8256ed90a125,
  BindingKind::Virtual,
  ABI_8256ed90a125,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_8256ed90a125 {
  const SPEC: BindingSpec = SPEC_8256ed90a125;
}

pub struct Binding_ba05a687cc8c;
pub const ID_ba05a687cc8c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "OnRenderModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.OnRenderModel(FFXIVClientStructs.FFXIV.Client.Graphics.Render.Model*)"
);
pub const ABI_ba05a687cc8c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0x14, 0x6d, 0xb4, 0xd1, 0xef, 0x70, 0x1e, 0xd2, 0xe8, 0x9e, 0x18, 0x01, 0x28, 0xc0, 0x0c, 0x68, 0x62, 0x64,
  0xd1, 0x5e, 0xf8, 0x0d, 0xe4, 0xfc, 0xaf, 0xa5, 0xd7, 0x5d, 0x51, 0x0b, 0x00
]);
pub const SPEC_ba05a687cc8c: BindingSpec = BindingSpec::new(
  ID_ba05a687cc8c,
  BindingKind::Virtual,
  ABI_ba05a687cc8c,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_ba05a687cc8c {
  const SPEC: BindingSpec = SPEC_ba05a687cc8c;
}

pub struct Binding_6130f79ab847;
pub const ID_6130f79ab847: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "PopulateAnimationsFromStaging",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.PopulateAnimationsFromStaging"
);
pub const ABI_6130f79ab847: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0xdf, 0x3c, 0x38, 0xed, 0x9e, 0x3b, 0x91, 0x44, 0xc9, 0x5c, 0xb5, 0xd3, 0x21, 0xf6, 0x8e, 0xa2, 0x1a, 0x89,
  0xc4, 0xed, 0xb3, 0xd6, 0xc2, 0xf7, 0x8b, 0xee, 0xee, 0x0d, 0x6b, 0x16, 0x7e
]);
pub const SPEC_6130f79ab847: BindingSpec = BindingSpec::new(
  ID_6130f79ab847,
  BindingKind::Direct,
  ABI_6130f79ab847,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_6130f79ab847 {
  const SPEC: BindingSpec = SPEC_6130f79ab847;
}

pub struct Binding_64272c063730;
pub const ID_64272c063730: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "SetEquipmentSlotModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.SetEquipmentSlotModel(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId*)~System.Boolean"
);
pub const ABI_64272c063730: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0x2f, 0x0e, 0xde, 0xd7, 0x9d, 0x60, 0xaa, 0x52, 0x1d, 0xc6, 0x3c, 0xaa, 0x7e, 0xc1, 0xd6, 0xf0, 0x7e, 0x10,
  0x7f, 0x73, 0x4d, 0xd1, 0xa4, 0x3b, 0xbd, 0xc0, 0x0e, 0xad, 0x4d, 0xa2, 0x0f
]);
pub const SPEC_64272c063730: BindingSpec = BindingSpec::new(
  ID_64272c063730,
  BindingKind::Virtual,
  ABI_64272c063730,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_64272c063730 {
  const SPEC: BindingSpec = SPEC_64272c063730;
}

pub struct Binding_94722321d3ab;
pub const ID_94722321d3ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "SetFreeCompanyCrest",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.SetFreeCompanyCrest(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*)"
);
pub const ABI_94722321d3ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x06, 0x98, 0xd7, 0x99, 0x9b, 0x06, 0xbb, 0x46, 0xc5, 0x04, 0x21, 0x09, 0x94, 0xfc, 0x71, 0x4f, 0xfe, 0x7f, 0x94,
  0xa7, 0x76, 0x78, 0x99, 0x73, 0xa0, 0x47, 0x67, 0x4b, 0x99, 0x23, 0x26, 0x9c
]);
pub const SPEC_94722321d3ab: BindingSpec = BindingSpec::new(
  ID_94722321d3ab,
  BindingKind::Virtual,
  ABI_94722321d3ab,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_94722321d3ab {
  const SPEC: BindingSpec = SPEC_94722321d3ab;
}

pub struct Binding_878e5a5c0fae;
pub const ID_878e5a5c0fae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "SetFreeCompanyCrestVisibleOnSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.SetFreeCompanyCrestVisibleOnSlot(System.Byte,System.Boolean)"
);
pub const ABI_878e5a5c0fae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0x45, 0x97, 0x65, 0x7b, 0xfa, 0xb5, 0x77, 0x94, 0x84, 0x36, 0xaa, 0x8b, 0xaf, 0x7a, 0x65, 0x6d, 0x34, 0x23,
  0xc5, 0x02, 0x41, 0x92, 0xf5, 0x55, 0x6b, 0xb3, 0x59, 0xbd, 0xc2, 0xc7, 0x23
]);
pub const SPEC_878e5a5c0fae: BindingSpec = BindingSpec::new(
  ID_878e5a5c0fae,
  BindingKind::Virtual,
  ABI_878e5a5c0fae,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_878e5a5c0fae {
  const SPEC: BindingSpec = SPEC_878e5a5c0fae;
}

pub struct Binding_68395dcb1aa0;
pub const ID_68395dcb1aa0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "SetGlassesSlotModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.SetGlassesSlotModel(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.EquipmentModelId*)~System.Boolean"
);
pub const ABI_68395dcb1aa0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0xb8, 0x11, 0xe0, 0x82, 0xde, 0xb2, 0x72, 0x33, 0xe7, 0xd6, 0x82, 0x99, 0xb5, 0x40, 0xaf, 0x02, 0x2c, 0x93,
  0xaf, 0x8b, 0x5c, 0xbe, 0xd4, 0x58, 0x1f, 0xe3, 0xe3, 0x5a, 0x71, 0xa4, 0x28
]);
pub const SPEC_68395dcb1aa0: BindingSpec = BindingSpec::new(
  ID_68395dcb1aa0,
  BindingKind::Virtual,
  ABI_68395dcb1aa0,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_68395dcb1aa0 {
  const SPEC: BindingSpec = SPEC_68395dcb1aa0;
}

pub struct Binding_565d224e3386;
pub const ID_565d224e3386: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterBase",
  "SetupSlotModel",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase.SetupSlotModel(System.UInt32)~System.IntPtr"
);
pub const ABI_565d224e3386: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0x99, 0x82, 0x10, 0x03, 0x58, 0x65, 0x3a, 0xdd, 0x61, 0x51, 0xef, 0x5c, 0x0f, 0x4a, 0x85, 0xcb, 0xb4, 0x24,
  0xa6, 0x21, 0x50, 0x9c, 0xbd, 0x45, 0x18, 0x2b, 0xdf, 0xc6, 0x59, 0x37, 0xf5
]);
pub const SPEC_565d224e3386: BindingSpec = BindingSpec::new(
  ID_565d224e3386,
  BindingKind::Direct,
  ABI_565d224e3386,
  super::layouts_008::Layout_b6fed7db79d9
);
impl Binding for Binding_565d224e3386 {
  const SPEC: BindingSpec = SPEC_565d224e3386;
}

pub struct Binding_9af6a753ddfe;
pub const ID_9af6a753ddfe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "CharacterUtility",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterUtility.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterUtility*"
);
pub const ABI_9af6a753ddfe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x4b, 0x1b, 0x10, 0x93, 0x6a, 0x01, 0x44, 0x42, 0x9f, 0xbc, 0x19, 0x0e, 0x34, 0x71, 0x6d, 0xde, 0x8f, 0xcd,
  0xab, 0xfc, 0x5f, 0x14, 0xcd, 0xc8, 0x90, 0xc4, 0x2c, 0x37, 0x3b, 0x32, 0x2a
]);
pub const SPEC_9af6a753ddfe: BindingSpec = BindingSpec::new(
  ID_9af6a753ddfe,
  BindingKind::Static,
  ABI_9af6a753ddfe,
  super::layouts_008::Layout_24daf306b56a
);
impl Binding for Binding_9af6a753ddfe {
  const SPEC: BindingSpec = SPEC_9af6a753ddfe;
}

pub struct Binding_e55bf0928d8b;
pub const ID_e55bf0928d8b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Demihuman",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Demihuman.Ctor~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Demihuman*"
);
pub const ABI_e55bf0928d8b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x7f, 0x80, 0x91, 0x4e, 0x88, 0x13, 0x86, 0x51, 0x03, 0x8d, 0x4b, 0x6a, 0x33, 0x79, 0xb8, 0x2f, 0x16, 0x5c,
  0x5f, 0x0b, 0x27, 0xbf, 0x88, 0xda, 0xec, 0xa9, 0x4e, 0x99, 0x3f, 0x6a, 0xdb
]);
pub const SPEC_e55bf0928d8b: BindingSpec = BindingSpec::new(
  ID_e55bf0928d8b,
  BindingKind::Direct,
  ABI_e55bf0928d8b,
  super::layouts_008::Layout_a840e42b2aa8
);
impl Binding for Binding_e55bf0928d8b {
  const SPEC: BindingSpec = SPEC_e55bf0928d8b;
}

pub struct Binding_7cf5f27aad4c;
pub const ID_7cf5f27aad4c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "Demihuman",
  "SetupFromData",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.Demihuman.SetupFromData(System.Byte*)~System.Boolean"
);
pub const ABI_7cf5f27aad4c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0b, 0x87, 0xf9, 0x8f, 0xe2, 0x40, 0x0e, 0xe9, 0xa4, 0xa6, 0x7f, 0xd7, 0x09, 0xff, 0x86, 0x80, 0xf2, 0x68, 0x3d,
  0x90, 0x24, 0x0f, 0x11, 0x62, 0xf9, 0xd3, 0x12, 0xce, 0x3e, 0xab, 0x69, 0x3e
]);
pub const SPEC_7cf5f27aad4c: BindingSpec = BindingSpec::new(
  ID_7cf5f27aad4c,
  BindingKind::Direct,
  ABI_7cf5f27aad4c,
  super::layouts_008::Layout_a840e42b2aa8
);
impl Binding for Binding_7cf5f27aad4c {
  const SPEC: BindingSpec = SPEC_7cf5f27aad4c;
}

pub struct Binding_fd902fa2e7bf;
pub const ID_fd902fa2e7bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "ComputeAxisAlignedBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.ComputeAxisAlignedBounds(FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.AxisAlignedBounds*"
);
pub const ABI_fd902fa2e7bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0x5e, 0x26, 0x19, 0xd3, 0x94, 0x27, 0xeb, 0xd7, 0x41, 0xd7, 0xdb, 0x69, 0xca, 0xb2, 0x80, 0xe9, 0x73, 0xd4,
  0x50, 0x37, 0xe8, 0x97, 0xa1, 0x10, 0x33, 0x0b, 0x69, 0xb0, 0x6f, 0x9f, 0x7d
]);
pub const SPEC_fd902fa2e7bf: BindingSpec = BindingSpec::new(
  ID_fd902fa2e7bf,
  BindingKind::Virtual,
  ABI_fd902fa2e7bf,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_fd902fa2e7bf {
  const SPEC: BindingSpec = SPEC_fd902fa2e7bf;
}

pub struct Binding_472be4f22334;
pub const ID_472be4f22334: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "ComputeOrientedBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.ComputeOrientedBounds(FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds*)~FFXIVClientStructs.FFXIV.Common.Math.OrientedBounds*"
);
pub const ABI_472be4f22334: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x32, 0xf3, 0x8a, 0xaf, 0x12, 0xb4, 0x32, 0x4d, 0x40, 0xc7, 0x2b, 0x65, 0xc0, 0xa2, 0xd0, 0x74, 0xa9, 0x65,
  0x20, 0x0d, 0x19, 0x90, 0xf4, 0xee, 0xc6, 0x2c, 0x5f, 0xbc, 0x08, 0x1a, 0xcc
]);
pub const SPEC_472be4f22334: BindingSpec = BindingSpec::new(
  ID_472be4f22334,
  BindingKind::Virtual,
  ABI_472be4f22334,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_472be4f22334 {
  const SPEC: BindingSpec = SPEC_472be4f22334;
}

pub struct Binding_1c62793ffc6c;
pub const ID_1c62793ffc6c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "ComputeSphereBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.ComputeSphereBounds(FFXIVClientStructs.FFXIV.Common.Math.SphereBounds*)~FFXIVClientStructs.FFXIV.Common.Math.SphereBounds*"
);
pub const ABI_1c62793ffc6c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x79, 0x90, 0xd6, 0x29, 0xb9, 0x3a, 0x26, 0x16, 0xac, 0x0b, 0xad, 0x33, 0x14, 0xc6, 0x2f, 0xc7, 0x93, 0xe5,
  0x12, 0xb0, 0x5e, 0xe0, 0x9a, 0x21, 0xac, 0x10, 0x4e, 0x2b, 0xe2, 0xb9, 0x38
]);
pub const SPEC_1c62793ffc6c: BindingSpec = BindingSpec::new(
  ID_1c62793ffc6c,
  BindingKind::Virtual,
  ABI_1c62793ffc6c,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_1c62793ffc6c {
  const SPEC: BindingSpec = SPEC_1c62793ffc6c;
}

pub struct Binding_c2e7152dca0b;
pub const ID_c2e7152dca0b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "GetAttachBoneLocalLocation",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.GetAttachBoneLocalLocation(FFXIVClientStructs.FFXIV.Common.Math.Vector3*,System.Int32)~FFXIVClientStructs.FFXIV.Common.Math.Vector3*"
);
pub const ABI_c2e7152dca0b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc1, 0x06, 0xc5, 0x28, 0x48, 0x61, 0x18, 0xc2, 0x4f, 0x92, 0x9c, 0xb1, 0x92, 0x05, 0x32, 0x29, 0x03, 0xc1, 0xef,
  0x1d, 0xdc, 0xf4, 0x23, 0x91, 0xea, 0x27, 0x98, 0x3b, 0xe5, 0x28, 0x82, 0xff
]);
pub const SPEC_c2e7152dca0b: BindingSpec = BindingSpec::new(
  ID_c2e7152dca0b,
  BindingKind::Virtual,
  ABI_c2e7152dca0b,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_c2e7152dca0b {
  const SPEC: BindingSpec = SPEC_c2e7152dca0b;
}

pub struct Binding_a447845c9788;
pub const ID_a447845c9788: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "GetAttachBoneWorldLocation",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.GetAttachBoneWorldLocation(System.Int32)~FFXIVClientStructs.FFXIV.Common.Math.Vector3*"
);
pub const ABI_a447845c9788: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xc8, 0x3a, 0x5d, 0x19, 0x78, 0x64, 0x42, 0x0c, 0x07, 0xe8, 0xbd, 0x70, 0x49, 0x92, 0x73, 0x53, 0xc5, 0x00,
  0x05, 0xa0, 0x25, 0x67, 0xea, 0x54, 0xbe, 0xc1, 0x75, 0x5d, 0xaa, 0xa1, 0x5f
]);
pub const SPEC_a447845c9788: BindingSpec = BindingSpec::new(
  ID_a447845c9788,
  BindingKind::Virtual,
  ABI_a447845c9788,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_a447845c9788 {
  const SPEC: BindingSpec = SPEC_a447845c9788;
}

pub struct Binding_2993ef37b538;
pub const ID_2993ef37b538: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "GetAttachBoneWorldTransform",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.GetAttachBoneWorldTransform(FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4*,System.Int32)~FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4*"
);
pub const ABI_2993ef37b538: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xf5, 0x87, 0x45, 0x05, 0xdc, 0x58, 0xe0, 0xe5, 0x39, 0x27, 0xc4, 0x0b, 0x1d, 0xef, 0x5b, 0x05, 0xd8, 0x41,
  0x3b, 0x14, 0x18, 0xb4, 0xff, 0x15, 0x8b, 0x32, 0xde, 0x4b, 0xfd, 0xad, 0x6c
]);
pub const SPEC_2993ef37b538: BindingSpec = BindingSpec::new(
  ID_2993ef37b538,
  BindingKind::Virtual,
  ABI_2993ef37b538,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_2993ef37b538 {
  const SPEC: BindingSpec = SPEC_2993ef37b538;
}

pub struct Binding_b643520fb326;
pub const ID_b643520fb326: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "GetTargetStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.GetTargetStatus~System.Int32"
);
pub const ABI_b643520fb326: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0xb2, 0x2c, 0xb7, 0x5e, 0xcb, 0xae, 0x85, 0x3a, 0x48, 0x7e, 0xc2, 0x05, 0x02, 0x3d, 0x43, 0x8c, 0x45, 0x8b,
  0x48, 0x0f, 0x04, 0xc3, 0x77, 0x6b, 0x14, 0x96, 0x9f, 0xf6, 0xd8, 0x65, 0x84
]);
pub const SPEC_b643520fb326: BindingSpec = BindingSpec::new(
  ID_b643520fb326,
  BindingKind::Virtual,
  ABI_b643520fb326,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_b643520fb326 {
  const SPEC: BindingSpec = SPEC_b643520fb326;
}

pub struct Binding_fb7ec22f6ce0;
pub const ID_fb7ec22f6ce0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "GetTransparency",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.GetTransparency~System.Single"
);
pub const ABI_fb7ec22f6ce0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0x13, 0xde, 0xf3, 0x5d, 0xfa, 0xd2, 0x38, 0xd5, 0x49, 0x8f, 0x89, 0x4b, 0x0d, 0xd2, 0x14, 0x32, 0x04, 0x1a,
  0xc0, 0x5d, 0x5f, 0xdb, 0xb2, 0x3d, 0xe8, 0x43, 0xe4, 0x9b, 0x41, 0x77, 0xdf
]);
pub const SPEC_fb7ec22f6ce0: BindingSpec = BindingSpec::new(
  ID_fb7ec22f6ce0,
  BindingKind::Virtual,
  ABI_fb7ec22f6ce0,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_fb7ec22f6ce0 {
  const SPEC: BindingSpec = SPEC_fb7ec22f6ce0;
}

pub struct Binding_919ec7978ff4;
pub const ID_919ec7978ff4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "HasAttachBone",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.HasAttachBone(System.Int32)~System.Boolean"
);
pub const ABI_919ec7978ff4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x86, 0xcb, 0x02, 0x20, 0x85, 0xe5, 0x77, 0x37, 0x1a, 0x02, 0xe1, 0xf8, 0xaf, 0x6c, 0x06, 0xd3, 0x1c, 0x49,
  0x74, 0x1d, 0x20, 0x93, 0x2e, 0x19, 0x7a, 0x34, 0xe1, 0x35, 0xb9, 0xfe, 0x59
]);
pub const SPEC_919ec7978ff4: BindingSpec = BindingSpec::new(
  ID_919ec7978ff4,
  BindingKind::Virtual,
  ABI_919ec7978ff4,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_919ec7978ff4 {
  const SPEC: BindingSpec = SPEC_919ec7978ff4;
}

pub struct Binding_af6bf982d76c;
pub const ID_af6bf982d76c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "HitTestBounds",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.HitTestBounds(FFXIVClientStructs.FFXIV.Client.Graphics.Ray*,FFXIVClientStructs.FFXIV.Common.Math.Vector3*)~System.Boolean"
);
pub const ABI_af6bf982d76c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0x7f, 0xac, 0x8d, 0xbb, 0x19, 0x2b, 0x8e, 0xb7, 0x6a, 0xc7, 0x70, 0x97, 0x7c, 0xc0, 0x8d, 0x51, 0x75, 0x41,
  0x99, 0xe7, 0x55, 0xb3, 0x1c, 0xd0, 0x7f, 0x02, 0x62, 0x4e, 0x59, 0xe3, 0x05
]);
pub const SPEC_af6bf982d76c: BindingSpec = BindingSpec::new(
  ID_af6bf982d76c,
  BindingKind::Virtual,
  ABI_af6bf982d76c,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_af6bf982d76c {
  const SPEC: BindingSpec = SPEC_af6bf982d76c;
}

pub struct Binding_0246b38739b4;
pub const ID_0246b38739b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Scene",
  "DrawObject",
  "HitTestBoundsNoOutput",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject.HitTestBoundsNoOutput(FFXIVClientStructs.FFXIV.Client.Graphics.Ray*)~System.Boolean"
);
pub const ABI_0246b38739b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0x3c, 0x73, 0x16, 0x02, 0x07, 0xde, 0xb5, 0x35, 0x37, 0x5f, 0x6b, 0x16, 0xed, 0x32, 0x7a, 0xc8, 0x0d, 0xab,
  0xcd, 0x31, 0xd6, 0x4d, 0xc5, 0xd1, 0xc7, 0x52, 0x29, 0xad, 0x2a, 0xc0, 0xbc
]);
pub const SPEC_0246b38739b4: BindingSpec = BindingSpec::new(
  ID_0246b38739b4,
  BindingKind::Virtual,
  ABI_0246b38739b4,
  super::layouts_008::Layout_d3188ef52870
);
impl Binding for Binding_0246b38739b4 {
  const SPEC: BindingSpec = SPEC_0246b38739b4;
}
