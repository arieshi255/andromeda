#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_31d1f72c16eb;
pub const ID_31d1f72c16eb: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "transformModelPoseToLocalPose",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.transformModelPoseToLocalPose(System.Int32,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_31d1f72c16eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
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
  0x9e, 0x42, 0xf3, 0x73, 0x57, 0x89, 0xe7, 0x7d, 0xe9, 0xfb, 0xcf, 0xcc, 0x1f, 0x1a, 0x38, 0x99, 0x98, 0xc8, 0xc2,
  0x4c, 0x05, 0xf0, 0x88, 0x5b, 0x5e, 0x37, 0x09, 0xa2, 0x9c, 0xb6, 0xd5, 0xc1
]);
pub const SPEC_31d1f72c16eb: BindingSpec = BindingSpec::new(
  ID_31d1f72c16eb,
  BindingKind::Direct,
  ABI_31d1f72c16eb,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_31d1f72c16eb {
  const SPEC: BindingSpec = SPEC_31d1f72c16eb;
}

pub struct Binding_d6736943d4cb;
pub const ID_d6736943d4cb: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Animation.Rig",
  "hkaSkeletonUtils",
  "transformWorldPoseToLocalPose",
  "M:FFXIVClientStructs.Havok.Animation.Rig.hkaSkeletonUtils.transformWorldPoseToLocalPose(System.Int32,System.Int16*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*)"
);
pub const ABI_d6736943d4cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3e, 0x11, 0xb8, 0xf0, 0x60, 0x89, 0xb2, 0xd1, 0x0e, 0x0c, 0xf4, 0xf4, 0x88, 0x94, 0xfc, 0xf3, 0x3e, 0x42, 0xb7,
  0x71, 0x80, 0x6b, 0xcd, 0x4b, 0x92, 0xd5, 0x82, 0x99, 0xe6, 0xfd, 0x93, 0xc0
]);
pub const SPEC_d6736943d4cb: BindingSpec = BindingSpec::new(
  ID_d6736943d4cb,
  BindingKind::Direct,
  ABI_d6736943d4cb,
  super::layouts_024::Layout_7745b31fc158
);
impl Binding for Binding_d6736943d4cb {
  const SPEC: BindingSpec = SPEC_d6736943d4cb;
}

pub struct Binding_fa01ec75b337;
pub const ID_fa01ec75b337: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "fastRenormalizeBatch1",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.fastRenormalizeBatch1(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Single*,System.UInt32)"
);
pub const ABI_fa01ec75b337: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x95, 0x35, 0x5e, 0x0e, 0x73, 0x46, 0x38, 0xd8, 0x96, 0x68, 0xf0, 0x56, 0x34, 0x9d, 0xe6, 0x6f, 0x22, 0x7f,
  0xd1, 0xfb, 0x97, 0x32, 0x3e, 0x33, 0xea, 0x3b, 0xe2, 0xe0, 0x43, 0x0c, 0x12
]);
pub const SPEC_fa01ec75b337: BindingSpec = BindingSpec::new(
  ID_fa01ec75b337,
  BindingKind::Direct,
  ABI_fa01ec75b337,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_fa01ec75b337 {
  const SPEC: BindingSpec = SPEC_fa01ec75b337;
}

pub struct Binding_b6164f46269f;
pub const ID_b6164f46269f: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "fastRenormalizeBatch2",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.fastRenormalizeBatch2(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.Single,System.UInt32)"
);
pub const ABI_b6164f46269f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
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
  0xf2, 0xc1, 0x75, 0xd1, 0x1a, 0xcb, 0x8a, 0x54, 0x67, 0x55, 0xd5, 0x34, 0xce, 0xde, 0x87, 0xe6, 0x8a, 0x19, 0x11,
  0x7a, 0x0e, 0x21, 0xa9, 0x54, 0x13, 0x77, 0x77, 0x66, 0xf3, 0x7f, 0xf6, 0x18
]);
pub const SPEC_b6164f46269f: BindingSpec = BindingSpec::new(
  ID_b6164f46269f,
  BindingKind::Direct,
  ABI_b6164f46269f,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_b6164f46269f {
  const SPEC: BindingSpec = SPEC_b6164f46269f;
}

pub struct Binding_1d4d74ae8dbd;
pub const ID_1d4d74ae8dbd: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "fastRenormalizeQuaternionBatch",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.fastRenormalizeQuaternionBatch(FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf*,System.UInt32)"
);
pub const ABI_1d4d74ae8dbd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x03, 0xb4, 0x38, 0xa6, 0x98, 0x99, 0xd4, 0x16, 0x99, 0x87, 0xbc, 0x1f, 0xce, 0x95, 0x46, 0x14, 0xab, 0x8f,
  0xb2, 0x11, 0x58, 0x88, 0x07, 0x0e, 0x5f, 0x2e, 0xac, 0x4d, 0x74, 0x66, 0xff
]);
pub const SPEC_1d4d74ae8dbd: BindingSpec = BindingSpec::new(
  ID_1d4d74ae8dbd,
  BindingKind::Direct,
  ABI_1d4d74ae8dbd,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_1d4d74ae8dbd {
  const SPEC: BindingSpec = SPEC_1d4d74ae8dbd;
}

pub struct Binding_e56cda70d0dd;
pub const ID_e56cda70d0dd: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "get4x4ColumnMajor",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.get4x4ColumnMajor(System.Single*)"
);
pub const ABI_e56cda70d0dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0xb4, 0x08, 0x42, 0x0d, 0x16, 0xa8, 0x9a, 0x25, 0x30, 0xce, 0x8c, 0x5e, 0xdb, 0x89, 0xd4, 0xdb, 0x75, 0xd3,
  0x72, 0x9a, 0xba, 0xc8, 0x25, 0x63, 0x26, 0xcd, 0x13, 0xa0, 0x44, 0x6d, 0x6a
]);
pub const SPEC_e56cda70d0dd: BindingSpec = BindingSpec::new(
  ID_e56cda70d0dd,
  BindingKind::Direct,
  ABI_e56cda70d0dd,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_e56cda70d0dd {
  const SPEC: BindingSpec = SPEC_e56cda70d0dd;
}

pub struct Binding_b5bcb60768a1;
pub const ID_b5bcb60768a1: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "isOk",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.isOk(System.Single)~System.Boolean"
);
pub const ABI_b5bcb60768a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0xb8, 0xaa, 0x86, 0x6e, 0xfa, 0xeb, 0x1a, 0x38, 0x3d, 0xcd, 0x94, 0x04, 0x89, 0x19, 0x44, 0xf3, 0xdd, 0x2e,
  0xc8, 0x1e, 0xbf, 0x30, 0x0b, 0x4e, 0x5b, 0xd8, 0x43, 0xc6, 0xdd, 0xec, 0x50
]);
pub const SPEC_b5bcb60768a1: BindingSpec = BindingSpec::new(
  ID_b5bcb60768a1,
  BindingKind::Direct,
  ABI_b5bcb60768a1,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_b5bcb60768a1 {
  const SPEC: BindingSpec = SPEC_b5bcb60768a1;
}

pub struct Binding_f31e864d16d8;
pub const ID_f31e864d16d8: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "set",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.set(FFXIVClientStructs.Havok.Common.Base.Math.Matrix.hkMatrix4f*)~System.Boolean"
);
pub const ABI_f31e864d16d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x59, 0xd4, 0x7d, 0xc3, 0xf9, 0x6c, 0xb4, 0xae, 0x01, 0x20, 0xc4, 0x6b, 0x84, 0x17, 0x9f, 0xb3, 0xba, 0x24,
  0xd5, 0xa6, 0xab, 0x73, 0x9a, 0x4b, 0x44, 0x3e, 0x48, 0x7c, 0x8f, 0xa9, 0x9b
]);
pub const SPEC_f31e864d16d8: BindingSpec = BindingSpec::new(
  ID_f31e864d16d8,
  BindingKind::Direct,
  ABI_f31e864d16d8,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_f31e864d16d8 {
  const SPEC: BindingSpec = SPEC_f31e864d16d8;
}

pub struct Binding_91042b311767;
pub const ID_91042b311767: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.QsTransform",
  "hkQsTransformf",
  "set4x4ColumnMajor",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.QsTransform.hkQsTransformf.set4x4ColumnMajor(System.Single*)~System.Boolean"
);
pub const ABI_91042b311767: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa5, 0x4a, 0xed, 0x2b, 0xe2, 0xd9, 0x51, 0x20, 0x91, 0x58, 0x45, 0x96, 0xea, 0x40, 0xb8, 0x9f, 0x71, 0xd3, 0x76,
  0xe2, 0x5f, 0xe9, 0x2f, 0x54, 0xc1, 0x9e, 0xd1, 0x4d, 0xff, 0x25, 0x4e, 0x3b
]);
pub const SPEC_91042b311767: BindingSpec = BindingSpec::new(
  ID_91042b311767,
  BindingKind::Direct,
  ABI_91042b311767,
  super::layouts_025::Layout_8e0f4c10aa10
);
impl Binding for Binding_91042b311767 {
  const SPEC: BindingSpec = SPEC_91042b311767;
}

pub struct Binding_c0c69063ffc2;
pub const ID_c0c69063ffc2: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.Quaternion",
  "hkQuaternionf",
  "isOk",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf.isOk(System.Single)~System.Byte"
);
pub const ABI_c0c69063ffc2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x45, 0x1b, 0xa8, 0x0b, 0x9f, 0x67, 0xad, 0xa8, 0xd1, 0xe0, 0x7a, 0xc8, 0xaa, 0x9e, 0x14, 0xbe, 0x64, 0x43,
  0x6b, 0xc3, 0xdf, 0x9d, 0x1c, 0x44, 0xfa, 0x45, 0xfb, 0x5f, 0x31, 0xca, 0x68
]);
pub const SPEC_c0c69063ffc2: BindingSpec = BindingSpec::new(
  ID_c0c69063ffc2,
  BindingKind::Direct,
  ABI_c0c69063ffc2,
  super::layouts_025::Layout_752b8c926afa
);
impl Binding for Binding_c0c69063ffc2 {
  const SPEC: BindingSpec = SPEC_c0c69063ffc2;
}

pub struct Binding_9a715b9f8279;
pub const ID_9a715b9f8279: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.Quaternion",
  "hkQuaternionf",
  "setAxisAngle1",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf.setAxisAngle1(FFXIVClientStructs.Havok.Common.Base.Math.Vector.hkVector4f*,System.Single)"
);
pub const ABI_9a715b9f8279: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0x47, 0xfe, 0xf1, 0x10, 0x4a, 0x05, 0xf1, 0x30, 0x24, 0xb9, 0xa8, 0x85, 0xeb, 0x72, 0xa6, 0x31, 0xda, 0x82,
  0x5f, 0xb8, 0xd6, 0x88, 0x06, 0x96, 0x69, 0xb5, 0x4b, 0x23, 0x60, 0x6e, 0x91
]);
pub const SPEC_9a715b9f8279: BindingSpec = BindingSpec::new(
  ID_9a715b9f8279,
  BindingKind::Direct,
  ABI_9a715b9f8279,
  super::layouts_025::Layout_752b8c926afa
);
impl Binding for Binding_9a715b9f8279 {
  const SPEC: BindingSpec = SPEC_9a715b9f8279;
}

pub struct Binding_2d83ff40770f;
pub const ID_2d83ff40770f: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.Quaternion",
  "hkQuaternionf",
  "setFromEulerAngles1",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf.setFromEulerAngles1(System.Single,System.Single,System.Single)"
);
pub const ABI_2d83ff40770f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Float(32),
    ValueCarrier::Float(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x9e, 0x8e, 0x0c, 0xd6, 0xc0, 0xec, 0x59, 0x1d, 0x51, 0x7f, 0x1a, 0xde, 0x94, 0xa5, 0x07, 0x78, 0xc2, 0xcd,
  0x7e, 0x57, 0xe7, 0x08, 0xd1, 0x94, 0xa6, 0x42, 0x07, 0x7d, 0xa2, 0x90, 0x23
]);
pub const SPEC_2d83ff40770f: BindingSpec = BindingSpec::new(
  ID_2d83ff40770f,
  BindingKind::Direct,
  ABI_2d83ff40770f,
  super::layouts_025::Layout_752b8c926afa
);
impl Binding for Binding_2d83ff40770f {
  const SPEC: BindingSpec = SPEC_2d83ff40770f;
}

pub struct Binding_c4307aeeaaa1;
pub const ID_c4307aeeaaa1: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.Quaternion",
  "hkQuaternionf",
  "setFromEulerAngles2",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf.setFromEulerAngles2(FFXIVClientStructs.Havok.Common.Base.Math.Vector.hkSimdFloat32*,FFXIVClientStructs.Havok.Common.Base.Math.Vector.hkSimdFloat32*,FFXIVClientStructs.Havok.Common.Base.Math.Vector.hkSimdFloat32*)"
);
pub const ABI_c4307aeeaaa1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xe9, 0x55, 0x5d, 0x3f, 0x64, 0x9b, 0x9a, 0x52, 0x4b, 0x8a, 0xc0, 0x3b, 0xde, 0x4a, 0x27, 0xfc, 0xa7, 0xd4,
  0x18, 0x93, 0x37, 0x73, 0xc1, 0xd2, 0x28, 0x68, 0x8f, 0x0d, 0xc3, 0x87, 0x2a
]);
pub const SPEC_c4307aeeaaa1: BindingSpec = BindingSpec::new(
  ID_c4307aeeaaa1,
  BindingKind::Direct,
  ABI_c4307aeeaaa1,
  super::layouts_025::Layout_752b8c926afa
);
impl Binding for Binding_c4307aeeaaa1 {
  const SPEC: BindingSpec = SPEC_c4307aeeaaa1;
}

pub struct Binding_700561b228ea;
pub const ID_700561b228ea: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Math.Quaternion",
  "hkQuaternionf",
  "setSlerp",
  "M:FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf.setSlerp(FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf*,FFXIVClientStructs.Havok.Common.Base.Math.Quaternion.hkQuaternionf*,FFXIVClientStructs.Havok.Common.Base.Math.Vector.hkSimdFloat32*)"
);
pub const ABI_700561b228ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xac, 0xfb, 0xc9, 0xae, 0x27, 0x6a, 0x3e, 0x17, 0xc2, 0xf4, 0xef, 0x90, 0x4f, 0x6f, 0x1d, 0x18, 0x65, 0xe2,
  0x5f, 0x9f, 0x94, 0xcd, 0x65, 0xa6, 0x76, 0x53, 0x02, 0xbb, 0xd3, 0x2d, 0xcf
]);
pub const SPEC_700561b228ea: BindingSpec = BindingSpec::new(
  ID_700561b228ea,
  BindingKind::Direct,
  ABI_700561b228ea,
  super::layouts_025::Layout_752b8c926afa
);
impl Binding for Binding_700561b228ea {
  const SPEC: BindingSpec = SPEC_700561b228ea;
}

pub struct Binding_3929af4a2c34;
pub const ID_3929af4a2c34: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Object",
  "hkBaseObject",
  "VirtDtor",
  "M:FFXIVClientStructs.Havok.Common.Base.Object.hkBaseObject.VirtDtor(System.Byte)~FFXIVClientStructs.Havok.Common.Base.Object.hkBaseObject*"
);
pub const ABI_3929af4a2c34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x96, 0xb0, 0x55, 0xe1, 0x7f, 0x5a, 0xa3, 0x1a, 0x76, 0x9f, 0x22, 0x4c, 0xff, 0x90, 0xce, 0x41, 0x8f, 0x0a,
  0x9a, 0xa2, 0xce, 0x98, 0x3a, 0x1a, 0xcc, 0xe7, 0x08, 0x32, 0x64, 0x6a, 0xbb
]);
pub const SPEC_3929af4a2c34: BindingSpec = BindingSpec::new(
  ID_3929af4a2c34,
  BindingKind::Virtual,
  ABI_3929af4a2c34,
  super::layouts_025::Layout_71759380dc73
);
impl Binding for Binding_3929af4a2c34 {
  const SPEC: BindingSpec = SPEC_3929af4a2c34;
}

pub struct Binding_45e46b790743;
pub const ID_45e46b790743: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Object",
  "hkReferencedObject",
  "RemoveReference",
  "M:FFXIVClientStructs.Havok.Common.Base.Object.hkReferencedObject.RemoveReference"
);
pub const ABI_45e46b790743: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x20, 0xab, 0x24, 0x82, 0x52, 0xe5, 0xb4, 0x5a, 0x82, 0xce, 0x02, 0x23, 0x99, 0x78, 0x2f, 0x9a, 0x13, 0x3b,
  0xa8, 0x59, 0xad, 0xe2, 0xc7, 0x2e, 0xd1, 0x69, 0xa1, 0x58, 0xd2, 0xb1, 0x35
]);
pub const SPEC_45e46b790743: BindingSpec = BindingSpec::new(
  ID_45e46b790743,
  BindingKind::Direct,
  ABI_45e46b790743,
  super::layouts_025::Layout_53c90fe50255
);
impl Binding for Binding_45e46b790743 {
  const SPEC: BindingSpec = SPEC_45e46b790743;
}

pub struct Binding_8c30c53586a2;
pub const ID_8c30c53586a2: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.System.IO.IStream",
  "hkIstream",
  "Ctor1",
  "M:FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream.Ctor1(FFXIVClientStructs.Havok.Common.Base.System.IO.Reader.hkStreamReader*)~FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream*"
);
pub const ABI_8c30c53586a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0x8d, 0xf7, 0xde, 0xd0, 0x6c, 0x80, 0x57, 0xa4, 0x15, 0x7d, 0xca, 0xd2, 0xd5, 0x17, 0x89, 0x84, 0xd2, 0x8c,
  0x53, 0xee, 0x38, 0xc0, 0x64, 0x34, 0x1c, 0x93, 0x2d, 0x84, 0x91, 0x18, 0xef
]);
pub const SPEC_8c30c53586a2: BindingSpec = BindingSpec::new(
  ID_8c30c53586a2,
  BindingKind::Direct,
  ABI_8c30c53586a2,
  super::layouts_025::Layout_d2a5e036b624
);
impl Binding for Binding_8c30c53586a2 {
  const SPEC: BindingSpec = SPEC_8c30c53586a2;
}

pub struct Binding_7efd61190c18;
pub const ID_7efd61190c18: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.System.IO.IStream",
  "hkIstream",
  "Ctor3",
  "M:FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream.Ctor3(System.Void*,System.Int32)~FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream*"
);
pub const ABI_7efd61190c18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x70, 0xf7, 0xff, 0xa3, 0x2f, 0x75, 0xfa, 0xf7, 0xc2, 0xb6, 0x50, 0xc5, 0xe2, 0xb3, 0xde, 0x91, 0xb0, 0xc9,
  0xcd, 0x2c, 0xb8, 0xf8, 0x52, 0x23, 0x25, 0xc0, 0xfe, 0x2b, 0x5f, 0x3e, 0x5d
]);
pub const SPEC_7efd61190c18: BindingSpec = BindingSpec::new(
  ID_7efd61190c18,
  BindingKind::Direct,
  ABI_7efd61190c18,
  super::layouts_025::Layout_d2a5e036b624
);
impl Binding for Binding_7efd61190c18 {
  const SPEC: BindingSpec = SPEC_7efd61190c18;
}

pub struct Binding_4e8947526391;
pub const ID_4e8947526391: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.System.IO.IStream",
  "hkIstream",
  "Dtor",
  "M:FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream.Dtor"
);
pub const ABI_4e8947526391: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0x7d, 0xa8, 0x4b, 0x20, 0x7d, 0x5b, 0xbe, 0x60, 0xd5, 0x55, 0xdf, 0x4b, 0x04, 0x08, 0x86, 0xa0, 0xce, 0xbc,
  0x50, 0xc4, 0xe6, 0x39, 0xf0, 0x13, 0x43, 0xb8, 0x31, 0x92, 0x82, 0xda, 0x53
]);
pub const SPEC_4e8947526391: BindingSpec = BindingSpec::new(
  ID_4e8947526391,
  BindingKind::Direct,
  ABI_4e8947526391,
  super::layouts_025::Layout_d2a5e036b624
);
impl Binding for Binding_4e8947526391 {
  const SPEC: BindingSpec = SPEC_4e8947526391;
}

pub struct Binding_073633536e73;
pub const ID_073633536e73: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.System.IO.IStream",
  "hkIstream",
  "isOk",
  "M:FFXIVClientStructs.Havok.Common.Base.System.IO.IStream.hkIstream.isOk~System.Byte"
);
pub const ABI_073633536e73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0xf5, 0x07, 0xb4, 0x09, 0x8a, 0x54, 0xc1, 0xa5, 0x3e, 0xa9, 0x03, 0x4b, 0xb0, 0x34, 0xe6, 0x9a, 0xea, 0xac,
  0x80, 0x2d, 0x1b, 0x90, 0x2c, 0x68, 0x4f, 0x7f, 0x06, 0x54, 0x4f, 0x35, 0x2b
]);
pub const SPEC_073633536e73: BindingSpec = BindingSpec::new(
  ID_073633536e73,
  BindingKind::Direct,
  ABI_073633536e73,
  super::layouts_025::Layout_d2a5e036b624
);
impl Binding for Binding_073633536e73 {
  const SPEC: BindingSpec = SPEC_073633536e73;
}

pub struct Binding_5886ac5ab0df;
pub const ID_5886ac5ab0df: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.System.IO.OStream",
  "hkOstream",
  "Dtor",
  "M:FFXIVClientStructs.Havok.Common.Base.System.IO.OStream.hkOstream.Dtor"
);
pub const ABI_5886ac5ab0df: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0xb3, 0xeb, 0xfa, 0x37, 0x15, 0xa3, 0x5e, 0xd9, 0xed, 0x12, 0xf1, 0x26, 0xda, 0xd7, 0xdd, 0xfa, 0x3f, 0x66,
  0x7d, 0x86, 0x1e, 0x5b, 0xe5, 0xce, 0x82, 0xb6, 0xf8, 0xa6, 0xe7, 0x2e, 0x6e
]);
pub const SPEC_5886ac5ab0df: BindingSpec = BindingSpec::new(
  ID_5886ac5ab0df,
  BindingKind::Direct,
  ABI_5886ac5ab0df,
  super::layouts_025::Layout_980745fb507a
);
impl Binding for Binding_5886ac5ab0df {
  const SPEC: BindingSpec = SPEC_5886ac5ab0df;
}

pub struct Binding_98bb1d125cfe;
pub const ID_98bb1d125cfe: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Types",
  "hkRefVariant",
  "getClass",
  "M:FFXIVClientStructs.Havok.Common.Base.Types.hkRefVariant.getClass~FFXIVClientStructs.Havok.Common.Base.Reflection.hkClass*"
);
pub const ABI_98bb1d125cfe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x3c, 0xa7, 0x18, 0x5b, 0x8f, 0x59, 0x33, 0x80, 0x7a, 0xb9, 0x9b, 0xae, 0xf0, 0xd9, 0x8f, 0x4f, 0x8d, 0x34,
  0x4a, 0x17, 0x6b, 0xa9, 0x58, 0x2e, 0xff, 0x28, 0x3c, 0x82, 0xd5, 0x2f, 0x25
]);
pub const SPEC_98bb1d125cfe: BindingSpec = BindingSpec::new(
  ID_98bb1d125cfe,
  BindingKind::Direct,
  ABI_98bb1d125cfe,
  super::layouts_025::Layout_80afe9e5e282
);
impl Binding for Binding_98bb1d125cfe {
  const SPEC: BindingSpec = SPEC_98bb1d125cfe;
}

pub struct Binding_819395476e20;
pub const ID_819395476e20: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Base.Types",
  "hkRefVariant",
  "set",
  "M:FFXIVClientStructs.Havok.Common.Base.Types.hkRefVariant.set(System.Void*,FFXIVClientStructs.Havok.Common.Base.Reflection.hkClass*)"
);
pub const ABI_819395476e20: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x9c, 0x4b, 0x69, 0xb8, 0xd5, 0x61, 0xda, 0x1c, 0x87, 0xa4, 0xe9, 0xa9, 0xce, 0x3d, 0x4a, 0x48, 0x92, 0x1c,
  0xd2, 0x41, 0x55, 0x78, 0x9c, 0x59, 0x7d, 0x0d, 0x97, 0x3f, 0x92, 0x06, 0xf8
]);
pub const SPEC_819395476e20: BindingSpec = BindingSpec::new(
  ID_819395476e20,
  BindingKind::Direct,
  ABI_819395476e20,
  super::layouts_025::Layout_80afe9e5e282
);
impl Binding for Binding_819395476e20 {
  const SPEC: BindingSpec = SPEC_819395476e20;
}

pub struct Binding_9500e2e8a984;
pub const ID_9500e2e8a984: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkBuiltinTypeRegistry",
  "GetClassNameRegistry",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry.GetClassNameRegistry~FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkClassNameRegistry*"
);
pub const ABI_9500e2e8a984: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x53, 0xb9, 0x58, 0x7e, 0x16, 0xb0, 0xd4, 0x15, 0x22, 0xb5, 0x6b, 0xe6, 0xe0, 0x6b, 0xe1, 0xa6, 0xc2, 0x03,
  0xcf, 0x01, 0xd8, 0x3e, 0x1a, 0x37, 0x72, 0x0b, 0x84, 0x4e, 0xd5, 0x4b, 0x80
]);
pub const SPEC_9500e2e8a984: BindingSpec = BindingSpec::new(
  ID_9500e2e8a984,
  BindingKind::Virtual,
  ABI_9500e2e8a984,
  super::layouts_025::Layout_d6f1c0d493c6
);
impl Binding for Binding_9500e2e8a984 {
  const SPEC: BindingSpec = SPEC_9500e2e8a984;
}

pub struct Binding_02f1f0033db5;
pub const ID_02f1f0033db5: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkBuiltinTypeRegistry",
  "GetTypeInfoRegistry",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry.GetTypeInfoRegistry~FFXIVClientStructs.Havok.Common.Base.Reflection.Registry.hkTypeInfoRegistry*"
);
pub const ABI_02f1f0033db5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0x05, 0x09, 0xef, 0x7a, 0xd5, 0xee, 0xcb, 0xe8, 0x9c, 0xad, 0xec, 0x7f, 0x8f, 0xe9, 0x02, 0x62, 0xbb, 0xd0,
  0xd8, 0xc0, 0xd7, 0x65, 0x0d, 0xc2, 0x46, 0xf5, 0x5c, 0x56, 0x42, 0x88, 0x5a
]);
pub const SPEC_02f1f0033db5: BindingSpec = BindingSpec::new(
  ID_02f1f0033db5,
  BindingKind::Virtual,
  ABI_02f1f0033db5,
  super::layouts_025::Layout_d6f1c0d493c6
);
impl Binding for Binding_02f1f0033db5 {
  const SPEC: BindingSpec = SPEC_02f1f0033db5;
}

pub struct Binding_adf29a3074d8;
pub const ID_adf29a3074d8: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkBuiltinTypeRegistry",
  "Instance",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry.Instance~FFXIVClientStructs.Havok.Common.Serialize.Util.hkBuiltinTypeRegistry*"
);
pub const ABI_adf29a3074d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x91, 0x81, 0x89, 0x9d, 0x7a, 0x5c, 0x2f, 0xc6, 0x50, 0xf3, 0xa2, 0xb2, 0x59, 0xe0, 0x3a, 0x25, 0xc7, 0x6d,
  0x40, 0xeb, 0xda, 0x0a, 0xa1, 0x95, 0xe2, 0x7b, 0xd6, 0xb5, 0xaf, 0xf2, 0xa5
]);
pub const SPEC_adf29a3074d8: BindingSpec = BindingSpec::new(
  ID_adf29a3074d8,
  BindingKind::Static,
  ABI_adf29a3074d8,
  super::layouts_025::Layout_d6f1c0d493c6
);
impl Binding for Binding_adf29a3074d8 {
  const SPEC: BindingSpec = SPEC_adf29a3074d8;
}

pub struct Binding_de3e2c33306e;
pub const ID_de3e2c33306e: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkLoader",
  "load",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkLoader.load(FFXIVClientStructs.Havok.Common.Base.System.IO.Reader.hkStreamReader*)~FFXIVClientStructs.Havok.Common.Serialize.Util.hkRootLevelContainer*"
);
pub const ABI_de3e2c33306e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0x1a, 0x9e, 0x0d, 0x8a, 0x93, 0x9b, 0x81, 0x03, 0x41, 0x61, 0xae, 0xe1, 0x92, 0xfe, 0x23, 0x0e, 0x5a, 0xba,
  0xf8, 0xe3, 0xd6, 0xa1, 0xce, 0x58, 0x2b, 0xb6, 0xe8, 0x52, 0xd4, 0xee, 0x5d
]);
pub const SPEC_de3e2c33306e: BindingSpec = BindingSpec::new(
  ID_de3e2c33306e,
  BindingKind::Direct,
  ABI_de3e2c33306e,
  super::layouts_025::Layout_5fa0a097c513
);
impl Binding for Binding_de3e2c33306e {
  const SPEC: BindingSpec = SPEC_de3e2c33306e;
}

pub struct Binding_19142839aed8;
pub const ID_19142839aed8: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkSerializeUtil",
  "Load",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.Load(FFXIVClientStructs.Havok.Common.Base.System.IO.Reader.hkStreamReader*,FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.ErrorDetails*,FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.LoadOptions*)~FFXIVClientStructs.Havok.Common.Serialize.Resource.hkResource*"
);
pub const ABI_19142839aed8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xad, 0x9f, 0x20, 0xae, 0xbc, 0xf5, 0xc6, 0x28, 0x61, 0x60, 0x5d, 0xd8, 0x96, 0x45, 0x02, 0x94, 0xaa, 0x06,
  0x2d, 0x3e, 0x8e, 0xd8, 0xd5, 0xcd, 0xc4, 0x1e, 0x13, 0x51, 0x21, 0x29, 0x43
]);
pub const SPEC_19142839aed8: BindingSpec = BindingSpec::new(
  ID_19142839aed8,
  BindingKind::Direct,
  ABI_19142839aed8,
  super::layouts_025::Layout_01217ddd963e
);
impl Binding for Binding_19142839aed8 {
  const SPEC: BindingSpec = SPEC_19142839aed8;
}

pub struct Binding_d4b3fd93a1e9;
pub const ID_d4b3fd93a1e9: BindingId = BindingId::new(
  "FFXIVClientStructs.Havok.Common.Serialize.Util",
  "hkSerializeUtil",
  "LoadFromBuffer",
  "M:FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.LoadFromBuffer(System.Void*,System.Int32,FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.ErrorDetails*,FFXIVClientStructs.Havok.Common.Serialize.Util.hkSerializeUtil.LoadOptions*)~FFXIVClientStructs.Havok.Common.Serialize.Resource.hkResource*"
);
pub const ABI_d4b3fd93a1e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x03, 0x3b, 0x15, 0x45, 0x09, 0xed, 0x1d, 0x2c, 0x62, 0xb0, 0xe6, 0x4f, 0x91, 0xa1, 0x36, 0x87, 0x30, 0x99,
  0xa9, 0xb3, 0x57, 0x5e, 0x2e, 0x6c, 0x9b, 0x82, 0x03, 0x76, 0xda, 0x3a, 0xe5
]);
pub const SPEC_d4b3fd93a1e9: BindingSpec = BindingSpec::new(
  ID_d4b3fd93a1e9,
  BindingKind::Direct,
  ABI_d4b3fd93a1e9,
  super::layouts_025::Layout_01217ddd963e
);
impl Binding for Binding_d4b3fd93a1e9 {
  const SPEC: BindingSpec = SPEC_d4b3fd93a1e9;
}

pub struct Binding_c7646d0d29eb;
pub const ID_c7646d0d29eb: BindingId = BindingId::new(
  "FFXIVClientStructs.SQEX.CDev.Engine.Sd.Driver",
  "SoundController",
  "SetIsNonPositional",
  "M:FFXIVClientStructs.SQEX.CDev.Engine.Sd.Driver.SoundController.SetIsNonPositional(System.Boolean)"
);
pub const ABI_c7646d0d29eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xea, 0x63, 0x19, 0x79, 0xa6, 0xa8, 0xdb, 0x6f, 0xa9, 0xeb, 0x5e, 0x4d, 0x74, 0x5f, 0x9e, 0xc6, 0xf0, 0x63, 0x80,
  0xab, 0x9b, 0x23, 0xf8, 0x32, 0xbe, 0x47, 0x67, 0x1b, 0x5d, 0xdd, 0x6c, 0xb8
]);
pub const SPEC_c7646d0d29eb: BindingSpec = BindingSpec::new(
  ID_c7646d0d29eb,
  BindingKind::Direct,
  ABI_c7646d0d29eb,
  super::layouts_025::Layout_680d5b182350
);
impl Binding for Binding_c7646d0d29eb {
  const SPEC: BindingSpec = SPEC_c7646d0d29eb;
}

pub struct Binding_2a22fb2be863;
pub const ID_2a22fb2be863: BindingId = BindingId::new(
  "FFXIVClientStructs.SQEX.CDev.Engine.Sd.Driver",
  "SoundController",
  "SetPosition",
  "M:FFXIVClientStructs.SQEX.CDev.Engine.Sd.Driver.SoundController.SetPosition(FFXIVClientStructs.FFXIV.Common.Math.Vector4*)"
);
pub const ABI_2a22fb2be863: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x30, 0xe3, 0xc7, 0x94, 0x74, 0x2d, 0x5e, 0x9f, 0xcf, 0x3f, 0x65, 0x1a, 0x9e, 0x2d, 0x4d, 0x37, 0x51, 0xda, 0x95,
  0xba, 0x1d, 0x64, 0xcb, 0xaf, 0x88, 0x05, 0xfe, 0xfc, 0x20, 0xd1, 0xeb, 0x7d
]);
pub const SPEC_2a22fb2be863: BindingSpec = BindingSpec::new(
  ID_2a22fb2be863,
  BindingKind::Direct,
  ABI_2a22fb2be863,
  super::layouts_025::Layout_680d5b182350
);
impl Binding for Binding_2a22fb2be863 {
  const SPEC: BindingSpec = SPEC_2a22fb2be863;
}
