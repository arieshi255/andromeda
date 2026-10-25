#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_73845cd54bfb;
pub const ID_73845cd54bfb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerCreated",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerCreated(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*)"
);
pub const ABI_73845cd54bfb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x49, 0x8e, 0xa8, 0x6c, 0xc6, 0x00, 0xee, 0xc8, 0x93, 0xe3, 0x31, 0x39, 0x08, 0x41, 0x0d, 0xab, 0x28, 0xb8,
  0x59, 0x2d, 0x19, 0x26, 0xba, 0x83, 0xc6, 0x70, 0x5a, 0xe6, 0x5b, 0x0b, 0x34
]);
pub const SPEC_73845cd54bfb: BindingSpec = BindingSpec::new(
  ID_73845cd54bfb,
  BindingKind::Virtual,
  ABI_73845cd54bfb,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_73845cd54bfb {
  const SPEC: BindingSpec = SPEC_73845cd54bfb;
}

pub struct Binding_6982e24907ce;
pub const ID_6982e24907ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerEaseInFinished",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerEaseInFinished(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*)"
);
pub const ABI_6982e24907ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x00, 0xda, 0x4e, 0x0a, 0xdf, 0x4c, 0x5f, 0x31, 0x40, 0x16, 0xab, 0xef, 0xdd, 0xab, 0x0a, 0xc1, 0xb7, 0x8d,
  0x28, 0xf5, 0x44, 0x49, 0x6d, 0x31, 0xdf, 0x29, 0xa7, 0x32, 0xb8, 0xf2, 0x20
]);
pub const SPEC_6982e24907ce: BindingSpec = BindingSpec::new(
  ID_6982e24907ce,
  BindingKind::Virtual,
  ABI_6982e24907ce,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_6982e24907ce {
  const SPEC: BindingSpec = SPEC_6982e24907ce;
}

pub struct Binding_9ec7f5a55504;
pub const ID_9ec7f5a55504: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerEaseOutFinished",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerEaseOutFinished(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*)"
);
pub const ABI_9ec7f5a55504: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x42, 0xf9, 0x01, 0xd8, 0xb2, 0x2e, 0x92, 0x80, 0x50, 0x13, 0xa7, 0x78, 0x74, 0x4d, 0x71, 0x55, 0x2f, 0x8d,
  0xd6, 0x69, 0x6e, 0x98, 0x21, 0x16, 0x2b, 0x9a, 0xb7, 0x53, 0x39, 0x2e, 0x60
]);
pub const SPEC_9ec7f5a55504: BindingSpec = BindingSpec::new(
  ID_9ec7f5a55504,
  BindingKind::Virtual,
  ABI_9ec7f5a55504,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_9ec7f5a55504 {
  const SPEC: BindingSpec = SPEC_9ec7f5a55504;
}

pub struct Binding_0048a3a452a0;
pub const ID_0048a3a452a0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerLoopOverflow",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerLoopOverflow(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*,System.Single,System.UInt32)"
);
pub const ABI_0048a3a452a0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0x60, 0x7a, 0x3b, 0x31, 0xd5, 0xb5, 0x68, 0xd8, 0xd4, 0xbb, 0xdb, 0xd4, 0x11, 0x0e, 0x33, 0xf3, 0x8c, 0x16,
  0x86, 0x6c, 0x57, 0xef, 0x07, 0x09, 0x0a, 0x5f, 0xea, 0x45, 0xbc, 0xd7, 0x1b
]);
pub const SPEC_0048a3a452a0: BindingSpec = BindingSpec::new(
  ID_0048a3a452a0,
  BindingKind::Virtual,
  ABI_0048a3a452a0,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_0048a3a452a0 {
  const SPEC: BindingSpec = SPEC_0048a3a452a0;
}

pub struct Binding_40a1a86a6727;
pub const ID_40a1a86a6727: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerLoopUnderflow",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerLoopUnderflow(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*,System.Single,System.UInt32)"
);
pub const ABI_40a1a86a6727: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Float(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x94, 0xfb, 0x0c, 0x60, 0x3a, 0xac, 0x8a, 0x08, 0x87, 0xe6, 0xc7, 0x21, 0x15, 0xf8, 0xba, 0xb6, 0xbc, 0x98,
  0x59, 0x98, 0x97, 0x4b, 0xb9, 0xad, 0x32, 0xe8, 0x3a, 0x11, 0x28, 0x77, 0x6f
]);
pub const SPEC_40a1a86a6727: BindingSpec = BindingSpec::new(
  ID_40a1a86a6727,
  BindingKind::Virtual,
  ABI_40a1a86a6727,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_40a1a86a6727 {
  const SPEC: BindingSpec = SPEC_40a1a86a6727;
}

pub struct Binding_deac10690dae;
pub const ID_deac10690dae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Animation",
  "IAnimationControllerListener",
  "ControllerStop",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Animation.IAnimationControllerListener.ControllerStop(FFXIVClientStructs.FFXIV.Client.Graphics.Animation.AnimationController*,FFXIVClientStructs.FFXIV.Client.Graphics.Animation.StopControllerParams*)"
);
pub const ABI_deac10690dae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x8c, 0x3d, 0xb3, 0xef, 0x53, 0x23, 0xb5, 0x7c, 0xcd, 0xf9, 0x57, 0x40, 0x16, 0x44, 0x85, 0xd2, 0x76, 0x41,
  0xe0, 0x74, 0x82, 0x10, 0x61, 0x22, 0x33, 0x91, 0xa5, 0xd0, 0xe6, 0x80, 0x69
]);
pub const SPEC_deac10690dae: BindingSpec = BindingSpec::new(
  ID_deac10690dae,
  BindingKind::Virtual,
  ABI_deac10690dae,
  super::layouts_006::Layout_2d4ee25ca1f8
);
impl Binding for Binding_deac10690dae {
  const SPEC: BindingSpec = SPEC_deac10690dae;
}

pub struct Binding_36b0786e5fba;
pub const ID_36b0786e5fba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Culling",
  "CullingManager",
  "AddOccluder",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager.AddOccluder(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject*)"
);
pub const ABI_36b0786e5fba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0xc4, 0x52, 0x69, 0x22, 0xbb, 0x88, 0x41, 0x4a, 0x1a, 0x59, 0x3a, 0x3f, 0x63, 0x9b, 0x2b, 0xa0, 0xc5, 0xcc,
  0xab, 0xe9, 0x94, 0x11, 0x38, 0xfb, 0xb6, 0xd3, 0x6c, 0x82, 0x3f, 0x01, 0x94
]);
pub const SPEC_36b0786e5fba: BindingSpec = BindingSpec::new(
  ID_36b0786e5fba,
  BindingKind::Direct,
  ABI_36b0786e5fba,
  super::layouts_006::Layout_e7541f4a585b
);
impl Binding for Binding_36b0786e5fba {
  const SPEC: BindingSpec = SPEC_36b0786e5fba;
}

pub struct Binding_11c8287eb7f0;
pub const ID_11c8287eb7f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Culling",
  "CullingManager",
  "ExecuteRenderCallbackJob",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager.ExecuteRenderCallbackJob(FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager.RenderCallbackJobItem*)~System.Int64"
);
pub const ABI_11c8287eb7f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x03, 0xc5, 0x92, 0xc5, 0xf3, 0x37, 0x5b, 0xd5, 0x33, 0x51, 0x26, 0x8f, 0x0e, 0x21, 0x2c, 0x63, 0xb2, 0x6d,
  0xb6, 0x27, 0x0a, 0xb7, 0x80, 0x25, 0xc8, 0x58, 0x91, 0x21, 0xec, 0x25, 0xf9
]);
pub const SPEC_11c8287eb7f0: BindingSpec = BindingSpec::new(
  ID_11c8287eb7f0,
  BindingKind::Direct,
  ABI_11c8287eb7f0,
  super::layouts_006::Layout_e7541f4a585b
);
impl Binding for Binding_11c8287eb7f0 {
  const SPEC: BindingSpec = SPEC_11c8287eb7f0;
}

pub struct Binding_c32e97ff5462;
pub const ID_c32e97ff5462: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Culling",
  "CullingManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager*"
);
pub const ABI_c32e97ff5462: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbf, 0x65, 0xa6, 0x49, 0xaa, 0xbf, 0x93, 0x99, 0x7f, 0xe2, 0xed, 0x71, 0xf0, 0x7b, 0x70, 0x87, 0x5a, 0xb5, 0x45,
  0x8e, 0x00, 0x68, 0x55, 0x28, 0xad, 0x82, 0x7c, 0xcd, 0xbb, 0x2b, 0xa1, 0x99
]);
pub const SPEC_c32e97ff5462: BindingSpec = BindingSpec::new(
  ID_c32e97ff5462,
  BindingKind::Static,
  ABI_c32e97ff5462,
  super::layouts_006::Layout_e7541f4a585b
);
impl Binding for Binding_c32e97ff5462 {
  const SPEC: BindingSpec = SPEC_c32e97ff5462;
}

pub struct Binding_3086d3011bd9;
pub const ID_3086d3011bd9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Culling",
  "CullingManager",
  "RemoveOccluder",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Culling.CullingManager.RemoveOccluder(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject*)"
);
pub const ABI_3086d3011bd9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xaa, 0x67, 0x10, 0x07, 0xd1, 0xa2, 0x7e, 0xda, 0xa0, 0x82, 0x7b, 0xb0, 0x9a, 0xd6, 0x15, 0x41, 0xee, 0x17,
  0x85, 0x10, 0xa4, 0x7c, 0xa6, 0xe7, 0x0c, 0xd7, 0xcf, 0x37, 0x16, 0x11, 0x80
]);
pub const SPEC_3086d3011bd9: BindingSpec = BindingSpec::new(
  ID_3086d3011bd9,
  BindingKind::Direct,
  ABI_3086d3011bd9,
  super::layouts_006::Layout_e7541f4a585b
);
impl Binding for Binding_3086d3011bd9 {
  const SPEC: BindingSpec = SPEC_3086d3011bd9;
}

pub struct Binding_180d003aae82;
pub const ID_180d003aae82: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Environment",
  "EnvColorFilterParameters",
  "BuildMatrix",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Environment.EnvColorFilterParameters.BuildMatrix(FFXIVClientStructs.FFXIV.Common.Math.Matrix4x4*)"
);
pub const ABI_180d003aae82: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x3e, 0xe1, 0x29, 0x4e, 0x2e, 0x16, 0x42, 0x0f, 0x4b, 0x06, 0xc8, 0x48, 0xd6, 0x72, 0xcb, 0xae, 0xca, 0x1c,
  0x5d, 0x7a, 0x49, 0x12, 0x42, 0xd6, 0xd3, 0x15, 0xfa, 0xf9, 0x3f, 0x82, 0x2b
]);
pub const SPEC_180d003aae82: BindingSpec = BindingSpec::new(
  ID_180d003aae82,
  BindingKind::Direct,
  ABI_180d003aae82,
  super::layouts_006::Layout_3e501525f390
);
impl Binding for Binding_180d003aae82 {
  const SPEC: BindingSpec = SPEC_180d003aae82;
}

pub struct Binding_b6b0426842f0;
pub const ID_b6b0426842f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Environment",
  "EnvManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Environment.EnvManager.Instance~FFXIVClientStructs.FFXIV.Client.Graphics.Environment.EnvManager*"
);
pub const ABI_b6b0426842f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x4b, 0xc9, 0x52, 0x18, 0xaa, 0x47, 0x11, 0xdd, 0x1f, 0x9a, 0x21, 0x59, 0x42, 0xc7, 0x3b, 0x1e, 0xcf, 0xd4,
  0xe7, 0xaf, 0x0a, 0x01, 0x92, 0x67, 0x1b, 0xbc, 0xda, 0xa2, 0xbd, 0xc6, 0xf3
]);
pub const SPEC_b6b0426842f0: BindingSpec = BindingSpec::new(
  ID_b6b0426842f0,
  BindingKind::Static,
  ABI_b6b0426842f0,
  super::layouts_006::Layout_d05592627530
);
impl Binding for Binding_b6b0426842f0 {
  const SPEC: BindingSpec = SPEC_b6b0426842f0;
}

pub struct Binding_5719bf51d8c9;
pub const ID_5719bf51d8c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "Allocate",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.Allocate(System.IntPtr,System.IntPtr)~System.Void*"
);
pub const ABI_5719bf51d8c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x79, 0xe4, 0x47, 0x28, 0x18, 0x62, 0x19, 0xc2, 0x03, 0xb0, 0x6a, 0x31, 0xd0, 0xb1, 0xae, 0xda, 0xcd, 0xb2,
  0xb3, 0x7c, 0xe6, 0x28, 0x17, 0x64, 0x89, 0xdb, 0xe6, 0xb8, 0xe9, 0xa5, 0xa7
]);
pub const SPEC_5719bf51d8c9: BindingSpec = BindingSpec::new(
  ID_5719bf51d8c9,
  BindingKind::Virtual,
  ABI_5719bf51d8c9,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_5719bf51d8c9 {
  const SPEC: BindingSpec = SPEC_5719bf51d8c9;
}

pub struct Binding_98fb2a0b8e85;
pub const ID_98fb2a0b8e85: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "Cleanup",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.Cleanup"
);
pub const ABI_98fb2a0b8e85: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x4c, 0x9a, 0x41, 0x83, 0x8e, 0x5e, 0x1c, 0x2b, 0xb3, 0x6f, 0x01, 0x35, 0xe0, 0x55, 0x10, 0x09, 0x2c, 0xbe,
  0xea, 0x96, 0x1a, 0x1b, 0x12, 0xf3, 0xe6, 0xb3, 0x17, 0x22, 0xa0, 0xf8, 0x88
]);
pub const SPEC_98fb2a0b8e85: BindingSpec = BindingSpec::new(
  ID_98fb2a0b8e85,
  BindingKind::Virtual,
  ABI_98fb2a0b8e85,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_98fb2a0b8e85 {
  const SPEC: BindingSpec = SPEC_98fb2a0b8e85;
}

pub struct Binding_ab88484aafd8;
pub const ID_ab88484aafd8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator*"
);
pub const ABI_ab88484aafd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x83, 0x8c, 0xac, 0x6b, 0x8a, 0xc2, 0x4c, 0x9d, 0x3a, 0x20, 0x98, 0x84, 0x55, 0xd4, 0x65, 0x44, 0x1e, 0x3e,
  0xd8, 0xb5, 0x02, 0x02, 0x14, 0xcd, 0x5b, 0xca, 0x90, 0xe7, 0x24, 0x94, 0xc7
]);
pub const SPEC_ab88484aafd8: BindingSpec = BindingSpec::new(
  ID_ab88484aafd8,
  BindingKind::Virtual,
  ABI_ab88484aafd8,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_ab88484aafd8 {
  const SPEC: BindingSpec = SPEC_ab88484aafd8;
}

pub struct Binding_e16be109bd56;
pub const ID_e16be109bd56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.Free(System.Void*)"
);
pub const ABI_e16be109bd56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0xb4, 0xda, 0x0b, 0x53, 0xad, 0x37, 0xaa, 0x20, 0xaf, 0xe3, 0x1b, 0xc7, 0xfe, 0x9d, 0x68, 0x1b, 0xf5, 0x90,
  0xde, 0xcf, 0x8f, 0x96, 0x1c, 0xb0, 0xf9, 0x2b, 0xf2, 0x5b, 0x72, 0x86, 0x8f
]);
pub const SPEC_e16be109bd56: BindingSpec = BindingSpec::new(
  ID_e16be109bd56,
  BindingKind::Virtual,
  ABI_e16be109bd56,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_e16be109bd56 {
  const SPEC: BindingSpec = SPEC_e16be109bd56;
}

pub struct Binding_475f896d6bf2;
pub const ID_475f896d6bf2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.GetSize(System.Void*)~System.UInt64"
);
pub const ABI_475f896d6bf2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x49, 0xe2, 0xb8, 0x62, 0xc2, 0x79, 0x1d, 0x75, 0x67, 0x6f, 0xe0, 0x49, 0xf2, 0x12, 0xc7, 0x9f, 0xdb, 0x35,
  0xfa, 0x77, 0xea, 0xf5, 0x60, 0x71, 0xb8, 0x2f, 0xd3, 0x46, 0xc1, 0xc8, 0xc2
]);
pub const SPEC_475f896d6bf2: BindingSpec = BindingSpec::new(
  ID_475f896d6bf2,
  BindingKind::Virtual,
  ABI_475f896d6bf2,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_475f896d6bf2 {
  const SPEC: BindingSpec = SPEC_475f896d6bf2;
}

pub struct Binding_136bbd34215f;
pub const ID_136bbd34215f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics",
  "IAllocator",
  "Reallocate",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.IAllocator.Reallocate(System.Void*,System.IntPtr,System.IntPtr)~System.Void*"
);
pub const ABI_136bbd34215f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xde, 0x4f, 0x9e, 0x37, 0xe6, 0x56, 0xb3, 0x7e, 0x37, 0xc0, 0xd9, 0x86, 0x30, 0x08, 0x6d, 0x8e, 0xb1, 0x29,
  0xf9, 0x1a, 0xdb, 0x65, 0xc4, 0x68, 0x4f, 0x1d, 0xb4, 0x6b, 0x2a, 0xba, 0xa2
]);
pub const SPEC_136bbd34215f: BindingSpec = BindingSpec::new(
  ID_136bbd34215f,
  BindingKind::Virtual,
  ABI_136bbd34215f,
  super::layouts_007::Layout_1f15d523b2f6
);
impl Binding for Binding_136bbd34215f {
  const SPEC: BindingSpec = SPEC_136bbd34215f;
}

pub struct Binding_6016f022e819;
pub const ID_6016f022e819: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ConstantBuffer",
  "LoadSourcePointer",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ConstantBuffer.LoadSourcePointer(System.Int32,System.Int32,System.Byte)~System.Void*"
);
pub const ABI_6016f022e819: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0xeb, 0xed, 0x1e, 0x9a, 0x0e, 0x01, 0x77, 0xf7, 0xba, 0x70, 0x6b, 0x0d, 0x8a, 0x9d, 0x6e, 0xa6, 0x59, 0xaa,
  0xd0, 0xed, 0xc3, 0x62, 0x14, 0xf3, 0x8b, 0x16, 0x5c, 0xd3, 0x38, 0x5c, 0x1d
]);
pub const SPEC_6016f022e819: BindingSpec = BindingSpec::new(
  ID_6016f022e819,
  BindingKind::Direct,
  ABI_6016f022e819,
  super::layouts_007::Layout_2d962a197019
);
impl Binding for Binding_6016f022e819 {
  const SPEC: BindingSpec = SPEC_6016f022e819;
}

pub struct Binding_b47c0da6ec17;
pub const ID_b47c0da6ec17: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Context",
  "AllocateCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Context.AllocateCommand(System.UInt64)~System.Void*"
);
pub const ABI_b47c0da6ec17: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x6d, 0x14, 0x57, 0x12, 0x7d, 0x70, 0x2b, 0x83, 0x35, 0x54, 0x44, 0x6f, 0x70, 0xd7, 0x6a, 0xa1, 0xce, 0x09,
  0x9f, 0x04, 0x44, 0x46, 0x65, 0xb2, 0xb0, 0x43, 0xd0, 0x92, 0x88, 0x78, 0x2b
]);
pub const SPEC_b47c0da6ec17: BindingSpec = BindingSpec::new(
  ID_b47c0da6ec17,
  BindingKind::Direct,
  ABI_b47c0da6ec17,
  super::layouts_007::Layout_cb7d59eb167a
);
impl Binding for Binding_b47c0da6ec17 {
  const SPEC: BindingSpec = SPEC_b47c0da6ec17;
}

pub struct Binding_eebfc31bf10d;
pub const ID_eebfc31bf10d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Context",
  "GatherCommands",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Context.GatherCommands(System.UInt32*,System.UInt32,System.Void*)~System.Void*"
);
pub const ABI_eebfc31bf10d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x73, 0x7f, 0x0c, 0x25, 0xff, 0x42, 0xac, 0x3c, 0x7a, 0x4d, 0xaa, 0x95, 0x15, 0xe6, 0xe7, 0xe7, 0xb8, 0x66,
  0x5d, 0x09, 0x8f, 0x06, 0x36, 0x97, 0xea, 0xd7, 0xfe, 0x7d, 0x2e, 0x10, 0xc9
]);
pub const SPEC_eebfc31bf10d: BindingSpec = BindingSpec::new(
  ID_eebfc31bf10d,
  BindingKind::Direct,
  ABI_eebfc31bf10d,
  super::layouts_007::Layout_cb7d59eb167a
);
impl Binding for Binding_eebfc31bf10d {
  const SPEC: BindingSpec = SPEC_eebfc31bf10d;
}

pub struct Binding_e8858f72b167;
pub const ID_e8858f72b167: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Context",
  "PushBackCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Context.PushBackCommand(System.Void*)"
);
pub const ABI_e8858f72b167: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0xfc, 0x14, 0x65, 0x95, 0x5c, 0x4e, 0x43, 0x82, 0x28, 0x1a, 0x3b, 0x63, 0xe7, 0xaf, 0x0d, 0x88, 0x91, 0x60,
  0x36, 0x60, 0x04, 0xb4, 0x0d, 0x29, 0xde, 0x7e, 0xe8, 0xa2, 0xe7, 0x8d, 0x66
]);
pub const SPEC_e8858f72b167: BindingSpec = BindingSpec::new(
  ID_e8858f72b167,
  BindingKind::Direct,
  ABI_e8858f72b167,
  super::layouts_007::Layout_cb7d59eb167a
);
impl Binding for Binding_e8858f72b167 {
  const SPEC: BindingSpec = SPEC_e8858f72b167;
}

pub struct Binding_5f4ce090e6cb;
pub const ID_5f4ce090e6cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Context",
  "SetRenderTargets",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Context.SetRenderTargets(System.Int32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture**,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*,System.Int16,System.Int16,System.Int16,System.Int16)"
);
pub const ABI_5f4ce090e6cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0xd9, 0x96, 0x94, 0xe3, 0x89, 0x06, 0x4f, 0xad, 0x0b, 0x8c, 0x36, 0x67, 0x54, 0x22, 0x78, 0x2c, 0xdf, 0x12,
  0xd4, 0xcb, 0xd0, 0xf8, 0x94, 0x6d, 0xc1, 0x16, 0x0d, 0xa0, 0xca, 0x97, 0x95
]);
pub const SPEC_5f4ce090e6cb: BindingSpec = BindingSpec::new(
  ID_5f4ce090e6cb,
  BindingKind::Direct,
  ABI_5f4ce090e6cb,
  super::layouts_007::Layout_cb7d59eb167a
);
impl Binding for Binding_5f4ce090e6cb {
  const SPEC: BindingSpec = SPEC_5f4ce090e6cb;
}

pub struct Binding_502f10c11ce8;
pub const ID_502f10c11ce8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "CallbackManager",
  "AddCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Device.CallbackManager.AddCallback(,System.Void*)~System.Int32"
);
pub const ABI_502f10c11ce8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[CallbackContract::new(
  0,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)])
.with_compiled_contract_hash([
  0x39, 0xb9, 0x86, 0x93, 0xec, 0xae, 0xbe, 0x79, 0x7a, 0xfc, 0xc0, 0x12, 0x93, 0x72, 0xdc, 0xb9, 0xa7, 0x9a, 0x0b,
  0xf2, 0x35, 0xc5, 0x8a, 0x19, 0xae, 0x56, 0xde, 0xe6, 0x1d, 0x3e, 0xa5, 0x39
]);
pub const SPEC_502f10c11ce8: BindingSpec = BindingSpec::new(
  ID_502f10c11ce8,
  BindingKind::Direct,
  ABI_502f10c11ce8,
  super::layouts_007::Layout_041597a48624
);
impl Binding for Binding_502f10c11ce8 {
  const SPEC: BindingSpec = SPEC_502f10c11ce8;
}

pub struct Binding_475eb5a0af92;
pub const ID_475eb5a0af92: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "CallbackManager",
  "ExecuteCallbacks",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Device.CallbackManager.ExecuteCallbacks~System.Boolean"
);
pub const ABI_475eb5a0af92: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa6, 0xca, 0x57, 0x75, 0xbb, 0xcf, 0x9c, 0xa3, 0x5b, 0x8a, 0xe9, 0xc4, 0x61, 0x1d, 0x12, 0x20, 0x8d, 0xf6, 0xcd,
  0xce, 0x0a, 0x90, 0x4c, 0x7c, 0x78, 0x08, 0x04, 0xae, 0x97, 0xcd, 0xc4, 0x55
]);
pub const SPEC_475eb5a0af92: BindingSpec = BindingSpec::new(
  ID_475eb5a0af92,
  BindingKind::Direct,
  ABI_475eb5a0af92,
  super::layouts_007::Layout_041597a48624
);
impl Binding for Binding_475eb5a0af92 {
  const SPEC: BindingSpec = SPEC_475eb5a0af92;
}

pub struct Binding_bc9af0b415d1;
pub const ID_bc9af0b415d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "CallbackManager",
  "RemoveCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Device.CallbackManager.RemoveCallback(System.Int32)"
);
pub const ABI_bc9af0b415d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0xe8, 0xd6, 0x64, 0xaf, 0xff, 0x59, 0x83, 0xf8, 0x89, 0xc8, 0x1e, 0x90, 0x86, 0x2f, 0xee, 0x47, 0x4f, 0x7c,
  0xe7, 0xd1, 0x62, 0xb9, 0x95, 0x8a, 0x13, 0x4b, 0x45, 0x1e, 0xca, 0xa6, 0xa1
]);
pub const SPEC_bc9af0b415d1: BindingSpec = BindingSpec::new(
  ID_bc9af0b415d1,
  BindingKind::Direct,
  ABI_bc9af0b415d1,
  super::layouts_007::Layout_041597a48624
);
impl Binding for Binding_bc9af0b415d1 {
  const SPEC: BindingSpec = SPEC_bc9af0b415d1;
}

pub struct Binding_c0d28ce4cc05;
pub const ID_c0d28ce4cc05: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "DoClearCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.DoClearCommand(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandClear*)"
);
pub const ABI_c0d28ce4cc05: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0xa3, 0xa2, 0x31, 0x01, 0x7c, 0x54, 0x38, 0x9f, 0xca, 0xbe, 0x4a, 0x59, 0x01, 0xa5, 0xc4, 0x54, 0x3e, 0xe9,
  0xbd, 0xa4, 0xc5, 0x89, 0x11, 0x78, 0x16, 0x2d, 0x79, 0x48, 0x84, 0x46, 0x09
]);
pub const SPEC_c0d28ce4cc05: BindingSpec = BindingSpec::new(
  ID_c0d28ce4cc05,
  BindingKind::Direct,
  ABI_c0d28ce4cc05,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_c0d28ce4cc05 {
  const SPEC: BindingSpec = SPEC_c0d28ce4cc05;
}

pub struct Binding_691c4bf8fd34;
pub const ID_691c4bf8fd34: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "DoClearCommandViaDraw",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.DoClearCommandViaDraw(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandClear*)"
);
pub const ABI_691c4bf8fd34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x1f, 0x3f, 0x1d, 0x2f, 0xc4, 0xd0, 0xa2, 0x06, 0x46, 0x50, 0xdb, 0xa5, 0x4d, 0x71, 0xc6, 0x4f, 0x82, 0xb6,
  0xad, 0x51, 0x85, 0x72, 0x20, 0x47, 0x54, 0xc9, 0x6b, 0x3e, 0x34, 0x20, 0x64
]);
pub const SPEC_691c4bf8fd34: BindingSpec = BindingSpec::new(
  ID_691c4bf8fd34,
  BindingKind::Direct,
  ABI_691c4bf8fd34,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_691c4bf8fd34 {
  const SPEC: BindingSpec = SPEC_691c4bf8fd34;
}

pub struct Binding_eb54365098b0;
pub const ID_eb54365098b0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "DoSetTargetCommand",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.DoSetTargetCommand(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandSetTarget*)"
);
pub const ABI_eb54365098b0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0x62, 0x68, 0x85, 0xb5, 0x6f, 0x30, 0x64, 0x06, 0x82, 0x76, 0xed, 0x4a, 0xd5, 0x2a, 0xec, 0xa6, 0x12, 0x8d,
  0xb5, 0x92, 0xdd, 0x76, 0xff, 0x7c, 0x07, 0x6e, 0x75, 0x62, 0xd7, 0xd4, 0x2c
]);
pub const SPEC_eb54365098b0: BindingSpec = BindingSpec::new(
  ID_eb54365098b0,
  BindingKind::Direct,
  ABI_eb54365098b0,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_eb54365098b0 {
  const SPEC: BindingSpec = SPEC_eb54365098b0;
}

pub struct Binding_da8ead6eb506;
pub const ID_da8ead6eb506: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "ExecuteCommands",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.ExecuteCommands(System.UInt32,System.UInt32*,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandBufferGroup*)"
);
pub const ABI_da8ead6eb506: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0xf6, 0x0e, 0x73, 0x52, 0x30, 0x1a, 0x88, 0x3a, 0x3f, 0x43, 0x51, 0xe2, 0x4d, 0x24, 0x40, 0x3a, 0xf2, 0xbf,
  0x21, 0x75, 0xad, 0x74, 0x8e, 0x1a, 0x42, 0xa8, 0xb3, 0xe3, 0x30, 0x8a, 0x6b
]);
pub const SPEC_da8ead6eb506: BindingSpec = BindingSpec::new(
  ID_da8ead6eb506,
  BindingKind::Direct,
  ABI_da8ead6eb506,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_da8ead6eb506 {
  const SPEC: BindingSpec = SPEC_da8ead6eb506;
}

pub struct Binding_a0180a64b782;
pub const ID_a0180a64b782: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "PreprocessCommands",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.PreprocessCommands(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandBufferGroup*,System.UInt32)"
);
pub const ABI_a0180a64b782: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x47, 0xc6, 0x77, 0xa5, 0xf2, 0xf9, 0x69, 0xa3, 0x0f, 0xef, 0xf8, 0x07, 0x3c, 0x71, 0x31, 0x7a, 0xa9, 0x39,
  0xa2, 0xfc, 0xd8, 0x1c, 0x24, 0x80, 0xeb, 0xe5, 0x59, 0x81, 0xc5, 0x91, 0x06
]);
pub const SPEC_a0180a64b782: BindingSpec = BindingSpec::new(
  ID_a0180a64b782,
  BindingKind::Direct,
  ABI_a0180a64b782,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_a0180a64b782 {
  const SPEC: BindingSpec = SPEC_a0180a64b782;
}

pub struct Binding_c8f6fe02822b;
pub const ID_c8f6fe02822b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "ProcessCommands",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.ProcessCommands(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.RenderCommandBufferGroup*,System.UInt32)"
);
pub const ABI_c8f6fe02822b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xe7, 0x52, 0x09, 0x9f, 0x48, 0x7f, 0x13, 0xc3, 0x60, 0x9d, 0x08, 0x47, 0xa4, 0xda, 0x4e, 0x50, 0x47, 0xc9,
  0xdb, 0xa0, 0x74, 0xcf, 0x08, 0xa2, 0x77, 0x09, 0xde, 0xba, 0x3e, 0x27, 0x52
]);
pub const SPEC_c8f6fe02822b: BindingSpec = BindingSpec::new(
  ID_c8f6fe02822b,
  BindingKind::Direct,
  ABI_c8f6fe02822b,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_c8f6fe02822b {
  const SPEC: BindingSpec = SPEC_c8f6fe02822b;
}

pub struct Binding_6e53c45dbe0f;
pub const ID_6e53c45dbe0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "SetDefaultState",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.SetDefaultState"
);
pub const ABI_6e53c45dbe0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x6e, 0xda, 0x53, 0xeb, 0xd9, 0xb6, 0x5a, 0x45, 0x5a, 0xb3, 0xc0, 0xd4, 0x6f, 0xd2, 0xcd, 0x30, 0xf4, 0x63,
  0x97, 0x29, 0xf7, 0xb4, 0xdf, 0x8b, 0x25, 0xc0, 0xcf, 0xa4, 0x9b, 0x6c, 0x4b
]);
pub const SPEC_6e53c45dbe0f: BindingSpec = BindingSpec::new(
  ID_6e53c45dbe0f,
  BindingKind::Direct,
  ABI_6e53c45dbe0f,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_6e53c45dbe0f {
  const SPEC: BindingSpec = SPEC_6e53c45dbe0f;
}

pub struct Binding_aec1c51f34c9;
pub const ID_aec1c51f34c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "SetMultiViewports",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.SetMultiViewports(System.UInt32,FFXIVClientStructs.FFXIV.Common.Math.IntRectangle*,System.Single*,System.Single*)"
);
pub const ABI_aec1c51f34c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x6a, 0x8c, 0xc6, 0x76, 0xa6, 0x6b, 0x64, 0xee, 0x0e, 0x34, 0xbf, 0x74, 0x31, 0x48, 0x58, 0xfa, 0x96, 0xcf,
  0x6c, 0xb7, 0x32, 0x58, 0x6d, 0x0c, 0xf5, 0xd9, 0x01, 0x85, 0x42, 0x18, 0xec
]);
pub const SPEC_aec1c51f34c9: BindingSpec = BindingSpec::new(
  ID_aec1c51f34c9,
  BindingKind::Direct,
  ABI_aec1c51f34c9,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_aec1c51f34c9 {
  const SPEC: BindingSpec = SPEC_aec1c51f34c9;
}

pub struct Binding_481d77a0b428;
pub const ID_481d77a0b428: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "SetPixelShader",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.SetPixelShader(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.PixelShader*,System.Void**)"
);
pub const ABI_481d77a0b428: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0xac, 0x93, 0x6d, 0x43, 0xdf, 0xde, 0x85, 0xf5, 0x15, 0x3d, 0x90, 0x1e, 0xae, 0x70, 0x1b, 0x40, 0x39, 0x3b,
  0x94, 0xc0, 0x61, 0x96, 0x47, 0x10, 0x2f, 0xc2, 0x72, 0xeb, 0xb6, 0x96, 0x9f
]);
pub const SPEC_481d77a0b428: BindingSpec = BindingSpec::new(
  ID_481d77a0b428,
  BindingKind::Direct,
  ABI_481d77a0b428,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_481d77a0b428 {
  const SPEC: BindingSpec = SPEC_481d77a0b428;
}

pub struct Binding_ee4ebc54b672;
pub const ID_ee4ebc54b672: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "SetVertexShader",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.SetVertexShader(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.VertexShader*,System.Void**)"
);
pub const ABI_ee4ebc54b672: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x74, 0x83, 0x37, 0xf9, 0x9a, 0xbf, 0xfd, 0x5c, 0x43, 0xa5, 0x43, 0xb8, 0x8d, 0x5b, 0xa6, 0x8f, 0xe7, 0xd6,
  0x37, 0x1e, 0xce, 0x29, 0x9e, 0x64, 0x0f, 0x58, 0x04, 0xe3, 0x20, 0x79, 0x3b
]);
pub const SPEC_ee4ebc54b672: BindingSpec = BindingSpec::new(
  ID_ee4ebc54b672,
  BindingKind::Direct,
  ABI_ee4ebc54b672,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_ee4ebc54b672 {
  const SPEC: BindingSpec = SPEC_ee4ebc54b672;
}

pub struct Binding_0c84f0f2ad2f;
pub const ID_0c84f0f2ad2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "ImmediateContext",
  "SetViewport",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.ImmediateContext.SetViewport(FFXIVClientStructs.FFXIV.Common.Math.IntRectangle*,System.Single,System.Single)"
);
pub const ABI_0c84f0f2ad2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xfe, 0x1a, 0x40, 0x75, 0x8b, 0x07, 0x93, 0x27, 0x72, 0x59, 0x23, 0xcb, 0xcf, 0x5d, 0x3d, 0xf3, 0xf4, 0x80,
  0x83, 0x96, 0xb7, 0x47, 0x37, 0xa9, 0x5b, 0x18, 0xcc, 0xb1, 0x02, 0x31, 0x14
]);
pub const SPEC_0c84f0f2ad2f: BindingSpec = BindingSpec::new(
  ID_0c84f0f2ad2f,
  BindingKind::Direct,
  ABI_0c84f0f2ad2f,
  super::layouts_007::Layout_1de1e360ca81
);
impl Binding for Binding_0c84f0f2ad2f {
  const SPEC: BindingSpec = SPEC_0c84f0f2ad2f;
}

pub struct Binding_acb42f383c14;
pub const ID_acb42f383c14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Notifier",
  "BeginFrame",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier.BeginFrame"
);
pub const ABI_acb42f383c14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x9a, 0x38, 0x0b, 0xfc, 0xb0, 0x84, 0x04, 0x1a, 0x4c, 0xad, 0x91, 0x9a, 0x46, 0x80, 0x71, 0xa0, 0x02, 0x6b,
  0xd7, 0x05, 0x7b, 0xaa, 0x9d, 0x53, 0x3c, 0x88, 0x32, 0x37, 0x8c, 0xa9, 0x62
]);
pub const SPEC_acb42f383c14: BindingSpec = BindingSpec::new(
  ID_acb42f383c14,
  BindingKind::Virtual,
  ABI_acb42f383c14,
  super::layouts_007::Layout_431d6d1ec8fe
);
impl Binding for Binding_acb42f383c14 {
  const SPEC: BindingSpec = SPEC_acb42f383c14;
}

pub struct Binding_dd04dd1a9a33;
pub const ID_dd04dd1a9a33: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Notifier",
  "EndFrame",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier.EndFrame"
);
pub const ABI_dd04dd1a9a33: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0x86, 0x43, 0xaa, 0x56, 0x89, 0x0c, 0xff, 0x51, 0xe3, 0xa0, 0x21, 0xfd, 0x20, 0xc9, 0xe7, 0x78, 0x01, 0x4e,
  0x88, 0xbe, 0xb9, 0x9c, 0xfb, 0xa8, 0x19, 0x1a, 0x25, 0x49, 0x4e, 0xe0, 0xad
]);
pub const SPEC_dd04dd1a9a33: BindingSpec = BindingSpec::new(
  ID_dd04dd1a9a33,
  BindingKind::Virtual,
  ABI_dd04dd1a9a33,
  super::layouts_007::Layout_431d6d1ec8fe
);
impl Binding for Binding_dd04dd1a9a33 {
  const SPEC: BindingSpec = SPEC_dd04dd1a9a33;
}

pub struct Binding_8431ad4e0d09;
pub const ID_8431ad4e0d09: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Notifier",
  "Link",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier.Link"
);
pub const ABI_8431ad4e0d09: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x7b, 0x20, 0x34, 0xec, 0x1a, 0x88, 0xcc, 0x22, 0x49, 0xb0, 0x57, 0x78, 0x96, 0x8c, 0xbc, 0x1b, 0x8a, 0xfd,
  0x67, 0x54, 0xc8, 0xdc, 0xe2, 0x5f, 0xb3, 0x7e, 0x49, 0xee, 0xea, 0x04, 0xa0
]);
pub const SPEC_8431ad4e0d09: BindingSpec = BindingSpec::new(
  ID_8431ad4e0d09,
  BindingKind::Direct,
  ABI_8431ad4e0d09,
  super::layouts_007::Layout_431d6d1ec8fe
);
impl Binding for Binding_8431ad4e0d09 {
  const SPEC: BindingSpec = SPEC_8431ad4e0d09;
}

pub struct Binding_a20e2eed4158;
pub const ID_a20e2eed4158: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Notifier",
  "ListHead",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier.ListHead~FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier*"
);
pub const ABI_a20e2eed4158: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x1b, 0x0a, 0x9a, 0x69, 0xb2, 0xc3, 0x09, 0xeb, 0x5b, 0x0d, 0x5b, 0xc5, 0xe5, 0x6a, 0x55, 0x51, 0x04, 0x9a,
  0xe1, 0x66, 0x0f, 0x34, 0xb4, 0x0a, 0xae, 0x60, 0x00, 0x50, 0xf9, 0xc0, 0x6b
]);
pub const SPEC_a20e2eed4158: BindingSpec = BindingSpec::new(
  ID_a20e2eed4158,
  BindingKind::Static,
  ABI_a20e2eed4158,
  super::layouts_007::Layout_431d6d1ec8fe
);
impl Binding for Binding_a20e2eed4158 {
  const SPEC: BindingSpec = SPEC_a20e2eed4158;
}

pub struct Binding_dafdad8c0531;
pub const ID_dafdad8c0531: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Notifier",
  "Unlink",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Notifier.Unlink"
);
pub const ABI_dafdad8c0531: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x2c, 0x93, 0x87, 0x6a, 0xfb, 0x83, 0x5b, 0xf7, 0x7e, 0x46, 0x60, 0x2e, 0xfe, 0xa6, 0xe1, 0xa0, 0x30, 0x65,
  0x88, 0xc1, 0xe9, 0x49, 0x37, 0x67, 0x95, 0x16, 0x77, 0xf2, 0x99, 0xc7, 0x4d
]);
pub const SPEC_dafdad8c0531: BindingSpec = BindingSpec::new(
  ID_dafdad8c0531,
  BindingKind::Direct,
  ABI_dafdad8c0531,
  super::layouts_007::Layout_431d6d1ec8fe
);
impl Binding for Binding_dafdad8c0531 {
  const SPEC: BindingSpec = SPEC_dafdad8c0531;
}

pub struct Binding_23dd9ea36200;
pub const ID_23dd9ea36200: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "NotifierBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.NotifierBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.NotifierBase*"
);
pub const ABI_23dd9ea36200: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x03, 0x1f, 0x7d, 0xac, 0xb2, 0x54, 0x3c, 0x68, 0xd0, 0xf1, 0xe1, 0xd2, 0xf8, 0x3a, 0x76, 0x02, 0x31, 0x35,
  0xa6, 0xa2, 0xea, 0x66, 0x6f, 0xf6, 0x3b, 0x34, 0x11, 0x66, 0x88, 0x9e, 0x2e
]);
pub const SPEC_23dd9ea36200: BindingSpec = BindingSpec::new(
  ID_23dd9ea36200,
  BindingKind::Virtual,
  ABI_23dd9ea36200,
  super::layouts_007::Layout_ae1890330f6f
);
impl Binding for Binding_23dd9ea36200 {
  const SPEC: BindingSpec = SPEC_23dd9ea36200;
}

pub struct Binding_3aa8c6e4b627;
pub const ID_3aa8c6e4b627: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "SwapChain",
  "Present",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.SwapChain.Present"
);
pub const ABI_3aa8c6e4b627: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0xaa, 0xb3, 0xa3, 0x1c, 0x41, 0x67, 0x1e, 0x64, 0x4d, 0x59, 0x81, 0xe1, 0x42, 0x26, 0x52, 0x2b, 0x68, 0xbe,
  0xef, 0x6b, 0x7f, 0xaf, 0x50, 0xea, 0x77, 0xd1, 0x23, 0x80, 0x23, 0x5b, 0x7a
]);
pub const SPEC_3aa8c6e4b627: BindingSpec = BindingSpec::new(
  ID_3aa8c6e4b627,
  BindingKind::Direct,
  ABI_3aa8c6e4b627,
  super::layouts_007::Layout_37b09c29eedd
);
impl Binding for Binding_3aa8c6e4b627 {
  const SPEC: BindingSpec = SPEC_3aa8c6e4b627;
}

pub struct Binding_d3f54ef95106;
pub const ID_d3f54ef95106: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "DecRef",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.DecRef"
);
pub const ABI_d3f54ef95106: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x90, 0x83, 0xdd, 0x39, 0x52, 0x39, 0x0f, 0xc7, 0x90, 0x7c, 0x95, 0x49, 0x5e, 0x2e, 0xa9, 0xd7, 0x92, 0x10,
  0xd5, 0x68, 0x3d, 0x09, 0x2f, 0xcf, 0xe1, 0x15, 0x68, 0x51, 0x60, 0x0b, 0x17
]);
pub const SPEC_d3f54ef95106: BindingSpec = BindingSpec::new(
  ID_d3f54ef95106,
  BindingKind::Virtual,
  ABI_d3f54ef95106,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_d3f54ef95106 {
  const SPEC: BindingSpec = SPEC_d3f54ef95106;
}

pub struct Binding_4420b146190b;
pub const ID_4420b146190b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "GetDepthPitch",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.GetDepthPitch(System.UInt32)~System.UInt32"
);
pub const ABI_4420b146190b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x44, 0x55, 0x0d, 0xb6, 0x0d, 0xca, 0x7f, 0x59, 0x8a, 0x43, 0x95, 0x68, 0x23, 0xff, 0x2d, 0x9c, 0xe1, 0xe5,
  0xc8, 0x70, 0x04, 0xe1, 0xf5, 0x62, 0x33, 0xf5, 0x88, 0x17, 0x95, 0xde, 0x97
]);
pub const SPEC_4420b146190b: BindingSpec = BindingSpec::new(
  ID_4420b146190b,
  BindingKind::Direct,
  ABI_4420b146190b,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_4420b146190b {
  const SPEC: BindingSpec = SPEC_4420b146190b;
}

pub struct Binding_f8c817658db1;
pub const ID_f8c817658db1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "GetRowPitch",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.GetRowPitch(System.UInt32)~System.UInt32"
);
pub const ABI_f8c817658db1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x3a, 0x57, 0xf0, 0xc3, 0x40, 0x38, 0x3e, 0xb0, 0x3d, 0xeb, 0x60, 0x9a, 0x7a, 0xc1, 0x15, 0xa8, 0xbe, 0x47,
  0xe4, 0x82, 0xa8, 0x4c, 0x79, 0x49, 0x13, 0x13, 0x3e, 0x29, 0xfc, 0xd3, 0xc0
]);
pub const SPEC_f8c817658db1: BindingSpec = BindingSpec::new(
  ID_f8c817658db1,
  BindingKind::Direct,
  ABI_f8c817658db1,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_f8c817658db1 {
  const SPEC: BindingSpec = SPEC_f8c817658db1;
}

pub struct Binding_71afdac62288;
pub const ID_71afdac62288: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "IncRef",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.IncRef"
);
pub const ABI_71afdac62288: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0xa2, 0x24, 0x64, 0x72, 0x97, 0x1e, 0x81, 0x9f, 0x7f, 0x9c, 0x2c, 0x2d, 0xda, 0x24, 0x22, 0xd6, 0x91, 0xd5,
  0x34, 0x8c, 0xd8, 0x0e, 0x73, 0x15, 0x8e, 0x86, 0x1d, 0x7a, 0x76, 0x15, 0x62
]);
pub const SPEC_71afdac62288: BindingSpec = BindingSpec::new(
  ID_71afdac62288,
  BindingKind::Virtual,
  ABI_71afdac62288,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_71afdac62288 {
  const SPEC: BindingSpec = SPEC_71afdac62288;
}

pub struct Binding_6dab33ea7618;
pub const ID_6dab33ea7618: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "InitializeContents",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.InitializeContents(System.Void*)~System.Boolean"
);
pub const ABI_6dab33ea7618: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0x90, 0x1e, 0xdd, 0xac, 0x09, 0x78, 0x07, 0x51, 0xe6, 0xac, 0xba, 0x80, 0x39, 0xe2, 0x6d, 0xca, 0xc4, 0xaf,
  0xd3, 0x77, 0xf6, 0x4f, 0x8f, 0x94, 0x75, 0x6c, 0x07, 0x9b, 0x04, 0xe0, 0xc5
]);
pub const SPEC_6dab33ea7618: BindingSpec = BindingSpec::new(
  ID_6dab33ea7618,
  BindingKind::Direct,
  ABI_6dab33ea7618,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_6dab33ea7618 {
  const SPEC: BindingSpec = SPEC_6dab33ea7618;
}

pub struct Binding_684b0af8da55;
pub const ID_684b0af8da55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Graphics.Kernel",
  "Texture",
  "Map2D",
  "M:FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture.Map2D(System.UInt32,FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.TextureMapResult*)~System.Void*"
);
pub const ABI_684b0af8da55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x7a, 0x8f, 0x61, 0x41, 0xad, 0x6a, 0xce, 0xa9, 0xc4, 0x90, 0x14, 0x31, 0x98, 0xc3, 0xd8, 0xa5, 0xdc, 0x6c,
  0x02, 0xaf, 0x72, 0xa1, 0x12, 0xbc, 0xdb, 0x33, 0x1e, 0x38, 0x5d, 0x5c, 0x41
]);
pub const SPEC_684b0af8da55: BindingSpec = BindingSpec::new(
  ID_684b0af8da55,
  BindingKind::Direct,
  ABI_684b0af8da55,
  super::layouts_007::Layout_6eeb916833e4
);
impl Binding for Binding_684b0af8da55 {
  const SPEC: BindingSpec = SPEC_684b0af8da55;
}
