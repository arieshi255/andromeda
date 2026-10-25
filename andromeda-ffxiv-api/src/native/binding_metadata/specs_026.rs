#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_c3bee097f118;
pub const ID_c3bee097f118: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Photo",
  "ScreenShot",
  "ScheduleScreenShot",
  "M:FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot.ScheduleScreenShot(,System.Void*)~System.Boolean"
);
pub const ABI_c3bee097f118: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[CallbackContract::new(
  0,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0xde, 0x38, 0x50, 0x46, 0xd2, 0x87, 0x4e, 0x8b, 0x78, 0xde, 0x7b, 0x7c, 0x20, 0x11, 0x90, 0x07, 0x41, 0x1c, 0x76,
  0x6c, 0x7c, 0xf1, 0x4d, 0x67, 0x33, 0xa1, 0xe9, 0x6a, 0x35, 0x18, 0x7d, 0xf0
]);
pub const SPEC_c3bee097f118: BindingSpec = BindingSpec::new(
  ID_c3bee097f118,
  BindingKind::Direct,
  ABI_c3bee097f118,
  super::layouts_011::Layout_610240564e26
);
impl Binding for Binding_c3bee097f118 {
  const SPEC: BindingSpec = SPEC_c3bee097f118;
}

pub struct Binding_557bd8174cdb;
pub const ID_557bd8174cdb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "MaterialResourceHandle",
  "LoadShpkFiles",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.MaterialResourceHandle.LoadShpkFiles~System.Byte"
);
pub const ABI_557bd8174cdb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x25, 0xe4, 0x44, 0x57, 0x3c, 0x8e, 0xf3, 0x57, 0x45, 0x62, 0x48, 0x90, 0x5a, 0x2f, 0x85, 0x7d, 0x03, 0x3a,
  0xb6, 0x82, 0x70, 0xf1, 0x0b, 0xb9, 0x15, 0x42, 0xa5, 0xc4, 0x27, 0x7a, 0x3e
]);
pub const SPEC_557bd8174cdb: BindingSpec = BindingSpec::new(
  ID_557bd8174cdb,
  BindingKind::Direct,
  ABI_557bd8174cdb,
  super::layouts_011::Layout_368df619515e
);
impl Binding for Binding_557bd8174cdb {
  const SPEC: BindingSpec = SPEC_557bd8174cdb;
}

pub struct Binding_5f8ffdb50dcb;
pub const ID_5f8ffdb50dcb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "MaterialResourceHandle",
  "LoadTexFiles",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.MaterialResourceHandle.LoadTexFiles~System.Byte"
);
pub const ABI_5f8ffdb50dcb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x1b, 0xb5, 0x62, 0x15, 0x1b, 0x32, 0x7e, 0xe0, 0x38, 0x17, 0x3b, 0x20, 0x9c, 0x1e, 0x9f, 0x40, 0xec, 0x54,
  0xca, 0x64, 0x32, 0xd9, 0x72, 0xf2, 0x0d, 0xe7, 0x62, 0x69, 0x86, 0xf8, 0x29
]);
pub const SPEC_5f8ffdb50dcb: BindingSpec = BindingSpec::new(
  ID_5f8ffdb50dcb,
  BindingKind::Direct,
  ABI_5f8ffdb50dcb,
  super::layouts_011::Layout_368df619515e
);
impl Binding for Binding_5f8ffdb50dcb {
  const SPEC: BindingSpec = SPEC_5f8ffdb50dcb;
}

pub struct Binding_879792757a83;
pub const ID_879792757a83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "MaterialResourceHandle",
  "PrepareColorTable",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.MaterialResourceHandle.PrepareColorTable(System.Byte,System.Byte)~FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*"
);
pub const ABI_879792757a83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0xf4, 0xe8, 0x86, 0x50, 0x6f, 0xfc, 0xd4, 0x17, 0x78, 0x27, 0xeb, 0x11, 0xa9, 0x22, 0xd0, 0x1b, 0x63, 0x60,
  0x8b, 0x4d, 0xac, 0x15, 0x09, 0x9a, 0x1d, 0x5b, 0x53, 0x0e, 0xd6, 0x28, 0x5e
]);
pub const SPEC_879792757a83: BindingSpec = BindingSpec::new(
  ID_879792757a83,
  BindingKind::Direct,
  ABI_879792757a83,
  super::layouts_011::Layout_368df619515e
);
impl Binding for Binding_879792757a83 {
  const SPEC: BindingSpec = SPEC_879792757a83;
}

pub struct Binding_48df02a5ca6c;
pub const ID_48df02a5ca6c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "MaterialResourceHandle",
  "ReadStainingTemplate",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.MaterialResourceHandle.ReadStainingTemplate(System.UInt16*,System.Byte,System.Half*,System.UInt32)"
);
pub const ABI_48df02a5ca6c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xb5, 0x60, 0x11, 0x61, 0x8e, 0xa2, 0x09, 0x15, 0xe3, 0x81, 0x33, 0xee, 0xbe, 0xad, 0x59, 0xb2, 0xd8, 0x62,
  0x67, 0xcf, 0x77, 0xfa, 0x86, 0x4f, 0x0f, 0x38, 0x4b, 0x05, 0x3a, 0x99, 0x87
]);
pub const SPEC_48df02a5ca6c: BindingSpec = BindingSpec::new(
  ID_48df02a5ca6c,
  BindingKind::Direct,
  ABI_48df02a5ca6c,
  super::layouts_011::Layout_368df619515e
);
impl Binding for Binding_48df02a5ca6c {
  const SPEC: BindingSpec = SPEC_48df02a5ca6c;
}

pub struct Binding_d4fa9b9192f0;
pub const ID_d4fa9b9192f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ModelResourceHandle",
  "LoadMaterials",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ModelResourceHandle.LoadMaterials~System.Boolean"
);
pub const ABI_d4fa9b9192f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1a, 0x07, 0x08, 0xdf, 0x89, 0x79, 0xca, 0xcd, 0xa8, 0x63, 0xf3, 0xa8, 0xb8, 0xce, 0x33, 0x4c, 0x7d, 0xfd, 0xb2,
  0x8b, 0xe4, 0x8d, 0xca, 0x3d, 0xc7, 0x0e, 0x4e, 0x11, 0x86, 0x8f, 0x0a, 0x4c
]);
pub const SPEC_d4fa9b9192f0: BindingSpec = BindingSpec::new(
  ID_d4fa9b9192f0,
  BindingKind::Direct,
  ABI_d4fa9b9192f0,
  super::layouts_011::Layout_69505cdc277a
);
impl Binding for Binding_d4fa9b9192f0 {
  const SPEC: BindingSpec = SPEC_d4fa9b9192f0;
}

pub struct Binding_726e1691fcba;
pub const ID_726e1691fcba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "Close",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.Close"
);
pub const ABI_726e1691fcba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x83, 0xa2, 0xf9, 0xf9, 0xa4, 0x45, 0xfc, 0x18, 0xc9, 0x00, 0x98, 0xd2, 0x1b, 0xe4, 0xd6, 0xfd, 0x26, 0x78,
  0xd0, 0xe0, 0x8d, 0x86, 0xe8, 0xac, 0x36, 0xd2, 0x6f, 0x66, 0xb9, 0x7b, 0x8d
]);
pub const SPEC_726e1691fcba: BindingSpec = BindingSpec::new(
  ID_726e1691fcba,
  BindingKind::Virtual,
  ABI_726e1691fcba,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_726e1691fcba {
  const SPEC: BindingSpec = SPEC_726e1691fcba;
}

pub struct Binding_091e36c86edd;
pub const ID_091e36c86edd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "DecRef",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.DecRef~System.Boolean"
);
pub const ABI_091e36c86edd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x4c, 0x53, 0x3f, 0x62, 0x12, 0x92, 0x67, 0x8d, 0x11, 0xf3, 0xf0, 0xa6, 0xd4, 0x5c, 0x4d, 0x06, 0xbc, 0x31,
  0x71, 0xd9, 0xa9, 0xa6, 0xdc, 0x5c, 0x12, 0x05, 0x43, 0x11, 0x97, 0x79, 0x55
]);
pub const SPEC_091e36c86edd: BindingSpec = BindingSpec::new(
  ID_091e36c86edd,
  BindingKind::Direct,
  ABI_091e36c86edd,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_091e36c86edd {
  const SPEC: BindingSpec = SPEC_091e36c86edd;
}

pub struct Binding_36ddfb6c1311;
pub const ID_36ddfb6c1311: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "FinishLoad",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.FinishLoad(FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor*,System.Byte,System.Byte)~System.Boolean"
);
pub const ABI_36ddfb6c1311: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0x6e, 0x26, 0x11, 0xe1, 0x06, 0x9e, 0xff, 0x2e, 0x35, 0x1a, 0x24, 0x45, 0x6e, 0x3f, 0xd0, 0xbe, 0x83, 0xbd,
  0x6d, 0xd0, 0x1b, 0x8b, 0xdb, 0x1b, 0xd8, 0x54, 0x6d, 0x7a, 0x92, 0x7b, 0x32
]);
pub const SPEC_36ddfb6c1311: BindingSpec = BindingSpec::new(
  ID_36ddfb6c1311,
  BindingKind::Direct,
  ABI_36ddfb6c1311,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_36ddfb6c1311 {
  const SPEC: BindingSpec = SPEC_36ddfb6c1311;
}

pub struct Binding_b21f9ab4b286;
pub const ID_b21f9ab4b286: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "GetBlobAlignment",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.GetBlobAlignment~System.UInt64"
);
pub const ABI_b21f9ab4b286: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xe7, 0x31, 0x09, 0x77, 0xc1, 0x3d, 0xb9, 0xe3, 0xaa, 0x4a, 0xf8, 0x53, 0x19, 0x49, 0xf4, 0xab, 0xda, 0x49,
  0xb7, 0x33, 0x84, 0xc7, 0x41, 0xe1, 0x7b, 0x9e, 0x23, 0xee, 0xc5, 0x83, 0x7e
]);
pub const SPEC_b21f9ab4b286: BindingSpec = BindingSpec::new(
  ID_b21f9ab4b286,
  BindingKind::Virtual,
  ABI_b21f9ab4b286,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_b21f9ab4b286 {
  const SPEC: BindingSpec = SPEC_b21f9ab4b286;
}

pub struct Binding_2cc1b2bb26da;
pub const ID_2cc1b2bb26da: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.GetData~System.Byte*"
);
pub const ABI_2cc1b2bb26da: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x91, 0xc6, 0xdc, 0x41, 0x15, 0x22, 0xb9, 0xf9, 0xbe, 0x54, 0x7b, 0x56, 0x62, 0x84, 0xf8, 0x78, 0x83, 0x14,
  0xb6, 0xc5, 0xfc, 0xa5, 0x4c, 0x02, 0x92, 0x70, 0x53, 0xa4, 0x9e, 0xeb, 0xc8
]);
pub const SPEC_2cc1b2bb26da: BindingSpec = BindingSpec::new(
  ID_2cc1b2bb26da,
  BindingKind::Virtual,
  ABI_2cc1b2bb26da,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_2cc1b2bb26da {
  const SPEC: BindingSpec = SPEC_2cc1b2bb26da;
}

pub struct Binding_a0a1d1752781;
pub const ID_a0a1d1752781: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "GetHandleSize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.GetHandleSize~System.UInt64"
);
pub const ABI_a0a1d1752781: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0x43, 0x43, 0x2d, 0x1a, 0x48, 0xd5, 0x58, 0x14, 0xa7, 0xb6, 0x10, 0x9a, 0x78, 0xe8, 0x76, 0x41, 0xbc, 0xf1,
  0x1f, 0x03, 0x7b, 0x87, 0x8e, 0x1e, 0x5b, 0xf8, 0x37, 0x49, 0x48, 0x53, 0x7f
]);
pub const SPEC_a0a1d1752781: BindingSpec = BindingSpec::new(
  ID_a0a1d1752781,
  BindingKind::Virtual,
  ABI_a0a1d1752781,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_a0a1d1752781 {
  const SPEC: BindingSpec = SPEC_a0a1d1752781;
}

pub struct Binding_f9f287aa9548;
pub const ID_f9f287aa9548: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "GetLength",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.GetLength~System.UInt64"
);
pub const ABI_f9f287aa9548: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0xd4, 0xb3, 0x44, 0x23, 0xf6, 0x53, 0x98, 0xb9, 0xd8, 0x16, 0x68, 0xd9, 0xab, 0x70, 0xab, 0x63, 0xbe, 0x0c,
  0x4a, 0x39, 0x3d, 0x0d, 0xbb, 0xdc, 0x4e, 0x4b, 0xe8, 0x6e, 0xda, 0xd0, 0xef
]);
pub const SPEC_f9f287aa9548: BindingSpec = BindingSpec::new(
  ID_f9f287aa9548,
  BindingKind::Virtual,
  ABI_f9f287aa9548,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_f9f287aa9548 {
  const SPEC: BindingSpec = SPEC_f9f287aa9548;
}

pub struct Binding_c1abad251bce;
pub const ID_c1abad251bce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "GetUserData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.GetUserData~System.Byte"
);
pub const ABI_c1abad251bce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x6f, 0xa2, 0xf6, 0xba, 0xfe, 0xbf, 0x36, 0xf6, 0xf4, 0x52, 0xc8, 0x99, 0x04, 0xa3, 0xbf, 0x16, 0x8a, 0x40,
  0xfd, 0xf1, 0xa2, 0xe6, 0xfc, 0xf6, 0x05, 0xe5, 0x94, 0x88, 0xba, 0xd8, 0xcd
]);
pub const SPEC_c1abad251bce: BindingSpec = BindingSpec::new(
  ID_c1abad251bce,
  BindingKind::Virtual,
  ABI_c1abad251bce,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_c1abad251bce {
  const SPEC: BindingSpec = SPEC_c1abad251bce;
}

pub struct Binding_65ba7cb50741;
pub const ID_65ba7cb50741: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "IncRef",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.IncRef~FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle*"
);
pub const ABI_65ba7cb50741: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xc6, 0xa2, 0xc5, 0xd9, 0x20, 0x79, 0xdd, 0xf9, 0x2c, 0xfc, 0xc3, 0xa1, 0xcc, 0x09, 0x0c, 0x14, 0xce, 0x3c,
  0x06, 0x6a, 0xeb, 0xb8, 0x0c, 0x2a, 0x09, 0x15, 0x7a, 0xfe, 0x62, 0x6b, 0xf6
]);
pub const SPEC_65ba7cb50741: BindingSpec = BindingSpec::new(
  ID_65ba7cb50741,
  BindingKind::Direct,
  ABI_65ba7cb50741,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_65ba7cb50741 {
  const SPEC: BindingSpec = SPEC_65ba7cb50741;
}

pub struct Binding_bf7ef1037698;
pub const ID_bf7ef1037698: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "Load",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.Load(System.Void*,System.Byte)~System.Byte"
);
pub const ABI_bf7ef1037698: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xf6, 0xd2, 0xd9, 0xe7, 0x5b, 0x49, 0x16, 0x58, 0x01, 0x96, 0x3d, 0xa0, 0x22, 0x3f, 0x13, 0x66, 0xa7, 0xcb,
  0xfe, 0x45, 0x19, 0x5c, 0x49, 0xa9, 0xa5, 0x7f, 0xd3, 0xa7, 0x0e, 0xea, 0x75
]);
pub const SPEC_bf7ef1037698: BindingSpec = BindingSpec::new(
  ID_bf7ef1037698,
  BindingKind::Virtual,
  ABI_bf7ef1037698,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_bf7ef1037698 {
  const SPEC: BindingSpec = SPEC_bf7ef1037698;
}

pub struct Binding_dc16f46df2c1;
pub const ID_dc16f46df2c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "LoadDependentResources",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.LoadDependentResources(System.Byte)~System.Byte"
);
pub const ABI_dc16f46df2c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0x21, 0x7a, 0x78, 0xe9, 0x3f, 0xb4, 0x1c, 0xb6, 0x05, 0xe3, 0x93, 0x64, 0x36, 0x4f, 0x81, 0x98, 0x13, 0x1d,
  0x7f, 0x94, 0xa2, 0x06, 0xe6, 0x59, 0x9e, 0x21, 0x27, 0xda, 0x9c, 0x42, 0xef
]);
pub const SPEC_dc16f46df2c1: BindingSpec = BindingSpec::new(
  ID_dc16f46df2c1,
  BindingKind::Virtual,
  ABI_dc16f46df2c1,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_dc16f46df2c1 {
  const SPEC: BindingSpec = SPEC_dc16f46df2c1;
}

pub struct Binding_090510351431;
pub const ID_090510351431: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "LoadIntoKernel",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.LoadIntoKernel~System.Boolean"
);
pub const ABI_090510351431: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0xe9, 0x60, 0xa3, 0xe2, 0x72, 0xb4, 0xa3, 0xe4, 0x77, 0x42, 0x98, 0xad, 0x60, 0xe4, 0xb0, 0xf5, 0x8a, 0xd5,
  0xa2, 0xb6, 0xa7, 0x71, 0xe3, 0x29, 0x90, 0x2f, 0x8f, 0xf4, 0x53, 0x8f, 0x5c
]);
pub const SPEC_090510351431: BindingSpec = BindingSpec::new(
  ID_090510351431,
  BindingKind::Virtual,
  ABI_090510351431,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_090510351431 {
  const SPEC: BindingSpec = SPEC_090510351431;
}

pub struct Binding_8c4911c38d42;
pub const ID_8c4911c38d42: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "Read",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.Read(FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor*,System.Boolean)~System.Byte"
);
pub const ABI_8c4911c38d42: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x32, 0xce, 0x72, 0xbe, 0x59, 0xb9, 0x4f, 0xb9, 0x2c, 0x08, 0xfe, 0x29, 0x9e, 0x27, 0x20, 0xb9, 0xa2, 0x89,
  0x72, 0x50, 0xe1, 0x63, 0xb1, 0x16, 0x0e, 0xfd, 0xb2, 0x63, 0xe6, 0x23, 0xeb
]);
pub const SPEC_8c4911c38d42: BindingSpec = BindingSpec::new(
  ID_8c4911c38d42,
  BindingKind::Virtual,
  ABI_8c4911c38d42,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_8c4911c38d42 {
  const SPEC: BindingSpec = SPEC_8c4911c38d42;
}

pub struct Binding_624670d70bd8;
pub const ID_624670d70bd8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "ResourceHandle",
  "Reread",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle.Reread(FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor*,System.Boolean)~System.Byte"
);
pub const ABI_624670d70bd8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x93, 0x6a, 0x71, 0xca, 0xf0, 0xe0, 0xa8, 0xc4, 0x36, 0x58, 0x62, 0xdb, 0x88, 0xbf, 0x97, 0x73, 0x9b, 0x9b,
  0x58, 0x1f, 0x7d, 0x30, 0x3c, 0xa6, 0xe7, 0x84, 0x6d, 0x6c, 0xf5, 0x18, 0x12
]);
pub const SPEC_624670d70bd8: BindingSpec = BindingSpec::new(
  ID_624670d70bd8,
  BindingKind::Virtual,
  ABI_624670d70bd8,
  super::layouts_011::Layout_6abe876385ed
);
impl Binding for Binding_624670d70bd8 {
  const SPEC: BindingSpec = SPEC_624670d70bd8;
}

pub struct Binding_86550005a3c3;
pub const ID_86550005a3c3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetClipDistance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetClipDistance~System.Single"
);
pub const ABI_86550005a3c3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0xcb, 0xd7, 0xc5, 0x86, 0xfd, 0x30, 0x97, 0xdf, 0x89, 0x27, 0x5e, 0x23, 0xe3, 0x1e, 0x12, 0xaf, 0x2f, 0x56,
  0x63, 0x0e, 0x12, 0x43, 0x94, 0xb6, 0x2f, 0xd8, 0x99, 0xb4, 0x75, 0xba, 0x3f
]);
pub const SPEC_86550005a3c3: BindingSpec = BindingSpec::new(
  ID_86550005a3c3,
  BindingKind::Direct,
  ABI_86550005a3c3,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_86550005a3c3 {
  const SPEC: BindingSpec = SPEC_86550005a3c3;
}

pub struct Binding_4b78f263fcff;
pub const ID_4b78f263fcff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetFileVersion",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetFileVersion~System.UInt32"
);
pub const ABI_4b78f263fcff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xda, 0xe7, 0xd1, 0x3e, 0x88, 0xc4, 0x03, 0x87, 0x3a, 0xce, 0x77, 0x80, 0xe2, 0x27, 0x2e, 0x80, 0x84, 0xfc,
  0x4c, 0xfe, 0x7d, 0x68, 0x1f, 0x1f, 0xdc, 0x27, 0xa2, 0xdf, 0xcb, 0xba, 0x8d
]);
pub const SPEC_4b78f263fcff: BindingSpec = BindingSpec::new(
  ID_4b78f263fcff,
  BindingKind::Direct,
  ABI_4b78f263fcff,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_4b78f263fcff {
  const SPEC: BindingSpec = SPEC_4b78f263fcff;
}

pub struct Binding_817adc0ab311;
pub const ID_817adc0ab311: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetTileCoordinateArray",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetTileCoordinateArray~FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainGridCoordinates*"
);
pub const ABI_817adc0ab311: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0xce, 0xef, 0xce, 0xf7, 0x74, 0x9e, 0x87, 0xe3, 0xa8, 0xe6, 0x7e, 0xfd, 0x77, 0xb5, 0x9f, 0xc3, 0xc9, 0x7c,
  0xbb, 0xda, 0x63, 0xea, 0x7b, 0xf2, 0x4c, 0x33, 0xd1, 0x5c, 0x21, 0x76, 0x54
]);
pub const SPEC_817adc0ab311: BindingSpec = BindingSpec::new(
  ID_817adc0ab311,
  BindingKind::Direct,
  ABI_817adc0ab311,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_817adc0ab311 {
  const SPEC: BindingSpec = SPEC_817adc0ab311;
}

pub struct Binding_d737f67035ae;
pub const ID_d737f67035ae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetTileCount",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetTileCount~System.UInt32"
);
pub const ABI_d737f67035ae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x2a, 0xc4, 0x08, 0x3f, 0xe9, 0xb4, 0x6c, 0xc4, 0x82, 0xb6, 0x56, 0xdb, 0xc2, 0x3e, 0x27, 0x14, 0x4e, 0x64,
  0xb4, 0x92, 0xea, 0x27, 0x70, 0x9f, 0xad, 0x09, 0xc6, 0xea, 0x3b, 0x2f, 0xa8
]);
pub const SPEC_d737f67035ae: BindingSpec = BindingSpec::new(
  ID_d737f67035ae,
  BindingKind::Direct,
  ABI_d737f67035ae,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_d737f67035ae {
  const SPEC: BindingSpec = SPEC_d737f67035ae;
}

pub struct Binding_ed8285619db2;
pub const ID_ed8285619db2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetTileWidth",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetTileWidth~System.UInt32"
);
pub const ABI_ed8285619db2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xce, 0xc4, 0x2d, 0xbd, 0x11, 0xa2, 0xe8, 0x19, 0x9c, 0x3d, 0x7b, 0x9f, 0x9e, 0x61, 0x32, 0x40, 0xf3, 0xba,
  0xdf, 0x10, 0x07, 0xd2, 0xd8, 0xf2, 0x07, 0xef, 0xfd, 0x4e, 0x4d, 0x6b, 0x9d
]);
pub const SPEC_ed8285619db2: BindingSpec = BindingSpec::new(
  ID_ed8285619db2,
  BindingKind::Direct,
  ABI_ed8285619db2,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_ed8285619db2 {
  const SPEC: BindingSpec = SPEC_ed8285619db2;
}

pub struct Binding_d5db8166ecfd;
pub const ID_d5db8166ecfd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource.Handle",
  "TerrainResourceHandle",
  "GetUnk10",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.TerrainResourceHandle.GetUnk10~System.Single"
);
pub const ABI_d5db8166ecfd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xc3, 0xd9, 0xd9, 0xd7, 0x8b, 0x5f, 0x0a, 0x4d, 0x07, 0x7d, 0xac, 0x6d, 0xd3, 0x31, 0x28, 0x98, 0x9a, 0xad,
  0xac, 0xc3, 0xe2, 0xdc, 0x46, 0xac, 0xf0, 0x1c, 0xab, 0xa9, 0xf5, 0x62, 0x8d
]);
pub const SPEC_d5db8166ecfd: BindingSpec = BindingSpec::new(
  ID_d5db8166ecfd,
  BindingKind::Direct,
  ABI_d5db8166ecfd,
  super::layouts_011::Layout_c7c41da4b1bd
);
impl Binding for Binding_d5db8166ecfd {
  const SPEC: BindingSpec = SPEC_d5db8166ecfd;
}

pub struct Binding_c2605c2a5b66;
pub const ID_c2605c2a5b66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource",
  "ResourceEventListener",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceEventListener.Dtor~FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceEventListener*"
);
pub const ABI_c2605c2a5b66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x98, 0x17, 0xbf, 0xf4, 0x7f, 0xd9, 0x86, 0x3b, 0xcb, 0x7d, 0xc6, 0x10, 0xf5, 0x45, 0x55, 0xd5, 0xf0, 0xcd,
  0xe9, 0x86, 0x8c, 0x9b, 0x3d, 0x0a, 0xbc, 0xbf, 0xdd, 0xb5, 0x9a, 0xcf, 0xee
]);
pub const SPEC_c2605c2a5b66: BindingSpec = BindingSpec::new(
  ID_c2605c2a5b66,
  BindingKind::Virtual,
  ABI_c2605c2a5b66,
  super::layouts_011::Layout_11ec381c574a
);
impl Binding for Binding_c2605c2a5b66 {
  const SPEC: BindingSpec = SPEC_c2605c2a5b66;
}

pub struct Binding_9b01a17ceb83;
pub const ID_9b01a17ceb83: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource",
  "ResourceEventListener",
  "Load",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceEventListener.Load(FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle*)"
);
pub const ABI_9b01a17ceb83: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xf5, 0x82, 0x54, 0xb5, 0x09, 0x82, 0xc9, 0xaa, 0x79, 0xd7, 0xa8, 0xaa, 0xa5, 0x95, 0x3c, 0xd7, 0xc0, 0x7f,
  0x4f, 0x15, 0x4f, 0x40, 0x3a, 0xf1, 0x0d, 0xdd, 0x6e, 0xb3, 0xef, 0xfc, 0x30
]);
pub const SPEC_9b01a17ceb83: BindingSpec = BindingSpec::new(
  ID_9b01a17ceb83,
  BindingKind::Virtual,
  ABI_9b01a17ceb83,
  super::layouts_011::Layout_11ec381c574a
);
impl Binding for Binding_9b01a17ceb83 {
  const SPEC: BindingSpec = SPEC_9b01a17ceb83;
}

pub struct Binding_e57b19d2b212;
pub const ID_e57b19d2b212: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource",
  "ResourceGraph",
  "FindResourceHandle",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceGraph.FindResourceHandle(FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceCategory*,System.UInt32*,System.UInt32*)~FFXIVClientStructs.FFXIV.Client.System.Resource.Handle.ResourceHandle*"
);
pub const ABI_e57b19d2b212: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x48, 0xd3, 0x2c, 0xc4, 0x7c, 0x4c, 0x3e, 0x4f, 0x75, 0x60, 0xca, 0x11, 0x5d, 0xc1, 0xcc, 0x7c, 0x93, 0x03,
  0xb7, 0xe6, 0xb8, 0x82, 0xc0, 0x75, 0xd4, 0x55, 0xcd, 0x71, 0x19, 0xfd, 0x89
]);
pub const SPEC_e57b19d2b212: BindingSpec = BindingSpec::new(
  ID_e57b19d2b212,
  BindingKind::Direct,
  ABI_e57b19d2b212,
  super::layouts_011::Layout_581b6dcbaec1
);
impl Binding for Binding_e57b19d2b212 {
  const SPEC: BindingSpec = SPEC_e57b19d2b212;
}

pub struct Binding_98b96b02d10e;
pub const ID_98b96b02d10e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Resource",
  "ResourceManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceManager.Instance~FFXIVClientStructs.FFXIV.Client.System.Resource.ResourceManager*"
);
pub const ABI_98b96b02d10e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0x90, 0x39, 0x9d, 0x2c, 0xc9, 0xa9, 0xf7, 0xe4, 0xaf, 0x33, 0x98, 0xa7, 0x26, 0x10, 0x9b, 0x4f, 0x3f, 0x36,
  0x7f, 0x9e, 0x4b, 0x55, 0x54, 0x1f, 0x59, 0x81, 0x83, 0xc5, 0x52, 0xfe, 0xab
]);
pub const SPEC_98b96b02d10e: BindingSpec = BindingSpec::new(
  ID_98b96b02d10e,
  BindingKind::Static,
  ABI_98b96b02d10e,
  super::layouts_011::Layout_8bc41391953f
);
impl Binding for Binding_98b96b02d10e {
  const SPEC: BindingSpec = SPEC_98b96b02d10e;
}

pub struct Binding_d90945417efe;
pub const ID_d90945417efe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ActionTimelineManager",
  "AddLayoutTimelineObject",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager.AddLayoutTimelineObject(FFXIVClientStructs.FFXIV.Client.System.Scheduler.SchedulerInstanceObject**,System.Void*,System.Void*)~FFXIVClientStructs.FFXIV.Client.System.Scheduler.SchedulerInstanceObject**"
);
pub const ABI_d90945417efe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0xa1, 0x44, 0xd4, 0x40, 0x24, 0x48, 0x52, 0x00, 0x29, 0x5b, 0x7f, 0x2a, 0xf0, 0xc5, 0x2e, 0x57, 0x4a, 0x4a,
  0x34, 0xce, 0xb6, 0x51, 0x4a, 0xc3, 0x91, 0xff, 0xfb, 0xb7, 0x3a, 0x54, 0x64
]);
pub const SPEC_d90945417efe: BindingSpec = BindingSpec::new(
  ID_d90945417efe,
  BindingKind::Direct,
  ABI_d90945417efe,
  super::layouts_011::Layout_e11d159edbb0
);
impl Binding for Binding_d90945417efe {
  const SPEC: BindingSpec = SPEC_d90945417efe;
}

pub struct Binding_2ec71e0495ef;
pub const ID_2ec71e0495ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ActionTimelineManager",
  "InsertTimelineGroup",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager.InsertTimelineGroup(System.Int32)~FFXIVClientStructs.FFXIV.Client.System.Scheduler.TimelineGroup*"
);
pub const ABI_2ec71e0495ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xab, 0x54, 0x77, 0xc1, 0x1e, 0x9a, 0xaa, 0x66, 0xae, 0xbf, 0x0c, 0x77, 0xa2, 0x35, 0x54, 0x0f, 0xc3, 0x8a,
  0x93, 0xb2, 0x31, 0x0b, 0x1d, 0xee, 0x93, 0x25, 0x7c, 0xfa, 0xcb, 0x1e, 0x65
]);
pub const SPEC_2ec71e0495ef: BindingSpec = BindingSpec::new(
  ID_2ec71e0495ef,
  BindingKind::Direct,
  ABI_2ec71e0495ef,
  super::layouts_011::Layout_e11d159edbb0
);
impl Binding for Binding_2ec71e0495ef {
  const SPEC: BindingSpec = SPEC_2ec71e0495ef;
}

pub struct Binding_ba8020544381;
pub const ID_ba8020544381: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ActionTimelineManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager.Instance~FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager*"
);
pub const ABI_ba8020544381: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xfc, 0xf2, 0x9c, 0xa3, 0x93, 0x69, 0xc1, 0xc5, 0x8f, 0x39, 0x89, 0xb7, 0x30, 0x37, 0x1a, 0xcf, 0x71, 0x2a,
  0xc4, 0xf2, 0x45, 0xca, 0x07, 0x11, 0x6b, 0x39, 0x2e, 0x82, 0x03, 0xc0, 0x1c
]);
pub const SPEC_ba8020544381: BindingSpec = BindingSpec::new(
  ID_ba8020544381,
  BindingKind::Static,
  ABI_ba8020544381,
  super::layouts_011::Layout_e11d159edbb0
);
impl Binding for Binding_ba8020544381 {
  const SPEC: BindingSpec = SPEC_ba8020544381;
}

pub struct Binding_6f5cef5d5e5b;
pub const ID_6f5cef5d5e5b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler",
  "ActionTimelineManager",
  "PreloadActionTmb",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager.PreloadActionTmb(FFXIVClientStructs.FFXIV.Client.System.Scheduler.ActionTimelineManager.PreloadActionTmbInfo*)~System.Boolean"
);
pub const ABI_6f5cef5d5e5b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0x66, 0x81, 0xee, 0x44, 0xd4, 0xfb, 0xca, 0x89, 0x45, 0x0a, 0xe5, 0xa2, 0x70, 0xfb, 0x11, 0xc4, 0xee, 0x17,
  0x3f, 0x4c, 0x33, 0xd9, 0x68, 0xd2, 0xfb, 0xef, 0x10, 0xad, 0x36, 0x09, 0xd2
]);
pub const SPEC_6f5cef5d5e5b: BindingSpec = BindingSpec::new(
  ID_6f5cef5d5e5b,
  BindingKind::Direct,
  ABI_6f5cef5d5e5b,
  super::layouts_011::Layout_e11d159edbb0
);
impl Binding for Binding_6f5cef5d5e5b {
  const SPEC: BindingSpec = SPEC_6f5cef5d5e5b;
}

pub struct Binding_1991fecf5a57;
pub const ID_1991fecf5a57: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base",
  "SchedulerState",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerState*"
);
pub const ABI_1991fecf5a57: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0x79, 0x05, 0x16, 0xc7, 0xa0, 0x23, 0xe8, 0xd8, 0xb6, 0x6e, 0xf7, 0xb0, 0x52, 0x63, 0x98, 0x3f, 0x0f, 0x2d,
  0x84, 0x9c, 0xac, 0x99, 0xa2, 0xf1, 0x4b, 0xe3, 0xfa, 0x65, 0x64, 0x4d, 0x1a
]);
pub const SPEC_1991fecf5a57: BindingSpec = BindingSpec::new(
  ID_1991fecf5a57,
  BindingKind::Virtual,
  ABI_1991fecf5a57,
  super::layouts_011::Layout_a4632c144b94
);
impl Binding for Binding_1991fecf5a57 {
  const SPEC: BindingSpec = SPEC_1991fecf5a57;
}

pub struct Binding_4a828d0e4ba9;
pub const ID_4a828d0e4ba9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base",
  "SchedulerTimeline",
  "GetOwningGameObjectIndex",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline.GetOwningGameObjectIndex~System.Int32"
);
pub const ABI_4a828d0e4ba9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x87, 0xfa, 0x21, 0x4c, 0x5b, 0x7b, 0x7a, 0xe5, 0xc6, 0x8f, 0x7e, 0x10, 0xe7, 0x07, 0xad, 0xd1, 0xba, 0xf1,
  0x73, 0x2a, 0xfc, 0xd1, 0xb4, 0xfe, 0x7b, 0xdd, 0x18, 0x51, 0x6c, 0xfc, 0xe2
]);
pub const SPEC_4a828d0e4ba9: BindingSpec = BindingSpec::new(
  ID_4a828d0e4ba9,
  BindingKind::Virtual,
  ABI_4a828d0e4ba9,
  super::layouts_011::Layout_9be03633e06d
);
impl Binding for Binding_4a828d0e4ba9 {
  const SPEC: BindingSpec = SPEC_4a828d0e4ba9;
}

pub struct Binding_dedd406cb2f0;
pub const ID_dedd406cb2f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base",
  "SchedulerTimeline",
  "LoadTimelineResources",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline.LoadTimelineResources~System.UInt64"
);
pub const ABI_dedd406cb2f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x1a, 0x3e, 0xd3, 0x19, 0x92, 0xeb, 0x46, 0x0e, 0x0b, 0xd5, 0x5f, 0x94, 0x23, 0xf7, 0x9c, 0x2e, 0x83, 0xd8,
  0x1d, 0x92, 0x29, 0xe2, 0xef, 0x2d, 0x25, 0x61, 0x4d, 0xf3, 0x14, 0xe0, 0x78
]);
pub const SPEC_dedd406cb2f0: BindingSpec = BindingSpec::new(
  ID_dedd406cb2f0,
  BindingKind::Direct,
  ABI_dedd406cb2f0,
  super::layouts_011::Layout_9be03633e06d
);
impl Binding for Binding_dedd406cb2f0 {
  const SPEC: BindingSpec = SPEC_dedd406cb2f0;
}

pub struct Binding_734118410874;
pub const ID_734118410874: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base",
  "SchedulerTimeline",
  "UpdateBanner",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.SchedulerTimeline.UpdateBanner(System.Single,System.Byte)"
);
pub const ABI_734118410874: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x83, 0x2d, 0xc2, 0x52, 0x55, 0x79, 0xe5, 0xae, 0xc2, 0xad, 0x51, 0xf0, 0xbb, 0xee, 0x72, 0x26, 0x0c, 0x49,
  0xfb, 0xd3, 0x06, 0x1b, 0x6b, 0x71, 0xb3, 0xb4, 0x58, 0xca, 0x7f, 0x55, 0xde
]);
pub const SPEC_734118410874: BindingSpec = BindingSpec::new(
  ID_734118410874,
  BindingKind::Direct,
  ABI_734118410874,
  super::layouts_011::Layout_9be03633e06d
);
impl Binding for Binding_734118410874 {
  const SPEC: BindingSpec = SPEC_734118410874;
}

pub struct Binding_f76c7c306059;
pub const ID_f76c7c306059: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base",
  "TimelineController",
  "ProcessAll",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Base.TimelineController.ProcessAll(System.Int32,System.Byte*)"
);
pub const ABI_f76c7c306059: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0x60, 0xee, 0xc0, 0x84, 0x5d, 0x9b, 0xbb, 0x01, 0x7d, 0xf8, 0x30, 0x41, 0x33, 0x3e, 0xe0, 0xbe, 0xd5, 0x89,
  0xc2, 0x46, 0x62, 0x08, 0xbd, 0x3e, 0x7c, 0xd1, 0x2a, 0xe1, 0x18, 0xcb, 0x98
]);
pub const SPEC_f76c7c306059: BindingSpec = BindingSpec::new(
  ID_f76c7c306059,
  BindingKind::Virtual,
  ABI_f76c7c306059,
  super::layouts_011::Layout_7065ded72d14
);
impl Binding for Binding_f76c7c306059 {
  const SPEC: BindingSpec = SPEC_f76c7c306059;
}

pub struct Binding_dda2c045323d;
pub const ID_dda2c045323d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "Event10",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.Event10(System.Void*)"
);
pub const ABI_dda2c045323d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x27, 0x5a, 0xc6, 0xd9, 0x1c, 0xbe, 0xa8, 0x2f, 0x0c, 0x58, 0xa4, 0x83, 0x51, 0x15, 0xc5, 0x56, 0xe7, 0x6d,
  0x84, 0x15, 0xc7, 0x9c, 0x70, 0x77, 0x22, 0x8d, 0x2a, 0x33, 0x60, 0xa4, 0xdb
]);
pub const SPEC_dda2c045323d: BindingSpec = BindingSpec::new(
  ID_dda2c045323d,
  BindingKind::Virtual,
  ABI_dda2c045323d,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_dda2c045323d {
  const SPEC: BindingSpec = SPEC_dda2c045323d;
}

pub struct Binding_2978af6b2ef3;
pub const ID_2978af6b2ef3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "Event15",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.Event15(System.Single)"
);
pub const ABI_2978af6b2ef3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x65, 0xf1, 0xdc, 0x10, 0x1e, 0x8f, 0x88, 0x96, 0xc8, 0x8f, 0x7d, 0x5c, 0xc0, 0xbf, 0x7a, 0x0f, 0x05, 0x20,
  0xe9, 0xf8, 0xe5, 0xe3, 0x59, 0x93, 0x51, 0x68, 0x75, 0x73, 0xf8, 0xcf, 0xe9
]);
pub const SPEC_2978af6b2ef3: BindingSpec = BindingSpec::new(
  ID_2978af6b2ef3,
  BindingKind::Virtual,
  ABI_2978af6b2ef3,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_2978af6b2ef3 {
  const SPEC: BindingSpec = SPEC_2978af6b2ef3;
}

pub struct Binding_d3d28aeaa6b6;
pub const ID_d3d28aeaa6b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "Event16",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.Event16(System.Single)"
);
pub const ABI_d3d28aeaa6b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x11, 0xb8, 0xfc, 0xc0, 0xe1, 0xb3, 0x32, 0xf5, 0x7e, 0xf8, 0xd9, 0xa1, 0x9b, 0x41, 0x71, 0x98, 0xbd, 0xf5,
  0xfc, 0xde, 0x7c, 0x92, 0xdb, 0x3f, 0x0b, 0x89, 0x95, 0x04, 0xe0, 0xc3, 0xde
]);
pub const SPEC_d3d28aeaa6b6: BindingSpec = BindingSpec::new(
  ID_d3d28aeaa6b6,
  BindingKind::Virtual,
  ABI_d3d28aeaa6b6,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_d3d28aeaa6b6 {
  const SPEC: BindingSpec = SPEC_d3d28aeaa6b6;
}

pub struct Binding_dffd6f696c10;
pub const ID_dffd6f696c10: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "IsFinished",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.IsFinished~System.Boolean"
);
pub const ABI_dffd6f696c10: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x2f, 0x21, 0x1b, 0xdc, 0x64, 0x60, 0x5d, 0x05, 0xef, 0x7f, 0x83, 0x33, 0xfc, 0x36, 0xb7, 0xd2, 0x36, 0xab,
  0xff, 0xee, 0x64, 0x06, 0xcd, 0x3e, 0x00, 0xd7, 0x1e, 0x16, 0xa7, 0x74, 0x4d
]);
pub const SPEC_dffd6f696c10: BindingSpec = BindingSpec::new(
  ID_dffd6f696c10,
  BindingKind::Virtual,
  ABI_dffd6f696c10,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_dffd6f696c10 {
  const SPEC: BindingSpec = SPEC_dffd6f696c10;
}

pub struct Binding_d76d760a6a25;
pub const ID_d76d760a6a25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "ProcessEvent",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.ProcessEvent(System.Int32,System.Void*)"
);
pub const ABI_d76d760a6a25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0xad, 0x47, 0x27, 0xe9, 0xf5, 0xe4, 0x2e, 0x18, 0xc1, 0x10, 0xf8, 0x64, 0xce, 0xdd, 0x77, 0x3c, 0x70, 0xaf,
  0x51, 0xdb, 0x3a, 0xf2, 0xc9, 0x80, 0x90, 0x7d, 0x32, 0x0e, 0xd2, 0x0b, 0xd3
]);
pub const SPEC_d76d760a6a25: BindingSpec = BindingSpec::new(
  ID_d76d760a6a25,
  BindingKind::Virtual,
  ABI_d76d760a6a25,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_d76d760a6a25 {
  const SPEC: BindingSpec = SPEC_d76d760a6a25;
}

pub struct Binding_0c4af3039ad3;
pub const ID_0c4af3039ad3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "Publish",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.Publish"
);
pub const ABI_0c4af3039ad3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x8c, 0x8c, 0x2b, 0xac, 0x45, 0xc8, 0x07, 0x16, 0x59, 0x45, 0xee, 0xe7, 0xd6, 0x82, 0xaa, 0x60, 0x70, 0x80,
  0x5c, 0xa5, 0x19, 0xae, 0xc7, 0x3b, 0x82, 0xb3, 0xa4, 0x59, 0x06, 0x63, 0x3e
]);
pub const SPEC_0c4af3039ad3: BindingSpec = BindingSpec::new(
  ID_0c4af3039ad3,
  BindingKind::Virtual,
  ABI_0c4af3039ad3,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_0c4af3039ad3 {
  const SPEC: BindingSpec = SPEC_0c4af3039ad3;
}

pub struct Binding_6025031643c9;
pub const ID_6025031643c9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "BaseClip",
  "ResolveText",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.BaseClip.ResolveText~System.Boolean"
);
pub const ABI_6025031643c9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xa9, 0x64, 0x77, 0xd9, 0x4b, 0xea, 0xf3, 0xeb, 0xbc, 0xb9, 0x26, 0xef, 0xf8, 0xbb, 0x65, 0xf2, 0xd5, 0xdb,
  0x87, 0xfe, 0x43, 0xb5, 0x6c, 0x2c, 0x3a, 0x3a, 0xe3, 0x84, 0x3a, 0x35, 0x6a
]);
pub const SPEC_6025031643c9: BindingSpec = BindingSpec::new(
  ID_6025031643c9,
  BindingKind::Virtual,
  ABI_6025031643c9,
  super::layouts_011::Layout_191126b439bc
);
impl Binding for Binding_6025031643c9 {
  const SPEC: BindingSpec = SPEC_6025031643c9;
}

pub struct Binding_80f5ce202c55;
pub const ID_80f5ce202c55: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "InstanceContentTextClip",
  "OpenOrUpdateTalkSubtitle",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip.OpenOrUpdateTalkSubtitle(System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32)"
);
pub const ABI_80f5ce202c55: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x3c, 0x29, 0x18, 0x60, 0x30, 0x28, 0xbe, 0x1d, 0xb7, 0x08, 0xed, 0x53, 0x1b, 0xc0, 0x62, 0x98, 0xf9, 0x39,
  0xf6, 0xab, 0x98, 0x93, 0xc1, 0xed, 0xea, 0xb9, 0x8b, 0x04, 0x8d, 0xcf, 0x16
]);
pub const SPEC_80f5ce202c55: BindingSpec = BindingSpec::new(
  ID_80f5ce202c55,
  BindingKind::Direct,
  ABI_80f5ce202c55,
  super::layouts_011::Layout_99840e667418
);
impl Binding for Binding_80f5ce202c55 {
  const SPEC: BindingSpec = SPEC_80f5ce202c55;
}

pub struct Binding_7c7900729d82;
pub const ID_7c7900729d82: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip",
  "InstanceContentTextClip",
  "UpdateTalkSubtitleLayout",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Clip.InstanceContentTextClip.UpdateTalkSubtitleLayout(System.Single*,System.Single*,System.Single*,System.Single*)~System.Boolean"
);
pub const ABI_7c7900729d82: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0x03, 0xf5, 0x70, 0xca, 0x76, 0x2c, 0xd6, 0x45, 0xd4, 0x21, 0x5f, 0x09, 0x3a, 0xf3, 0xd8, 0xad, 0xcf, 0xee,
  0x85, 0x2f, 0x81, 0xc9, 0xe4, 0x82, 0xaf, 0x0c, 0x82, 0x89, 0x69, 0xe8, 0xae
]);
pub const SPEC_7c7900729d82: BindingSpec = BindingSpec::new(
  ID_7c7900729d82,
  BindingKind::Direct,
  ABI_7c7900729d82,
  super::layouts_011::Layout_99840e667418
);
impl Binding for Binding_7c7900729d82 {
  const SPEC: BindingSpec = SPEC_7c7900729d82;
}

pub struct Binding_4fb94b3c1454;
pub const ID_4fb94b3c1454: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance",
  "LayoutReferenceObject",
  "GetLayoutInstance1",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutReferenceObject.GetLayoutInstance1~FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*"
);
pub const ABI_4fb94b3c1454: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x20, 0xd1, 0xff, 0x55, 0x9c, 0xd3, 0x17, 0xd1, 0x42, 0x2a, 0xf4, 0x77, 0x04, 0x8e, 0x74, 0x33, 0xfc, 0xb9, 0x24,
  0x21, 0x53, 0xc0, 0xe1, 0x32, 0xfa, 0x5c, 0x80, 0x63, 0x2d, 0xf7, 0xdf, 0xa7
]);
pub const SPEC_4fb94b3c1454: BindingSpec = BindingSpec::new(
  ID_4fb94b3c1454,
  BindingKind::Virtual,
  ABI_4fb94b3c1454,
  super::layouts_011::Layout_94f694515e4e
);
impl Binding for Binding_4fb94b3c1454 {
  const SPEC: BindingSpec = SPEC_4fb94b3c1454;
}

pub struct Binding_de7b0fbbe8ef;
pub const ID_de7b0fbbe8ef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance",
  "LayoutReferenceObject",
  "GetLayoutInstance2",
  "M:FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutReferenceObject.GetLayoutInstance2~FFXIVClientStructs.FFXIV.Client.LayoutEngine.ILayoutInstance*"
);
pub const ABI_de7b0fbbe8ef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x3f, 0x65, 0xcc, 0xec, 0x5c, 0x00, 0xf4, 0x27, 0xd8, 0x17, 0xce, 0x07, 0x0e, 0xfe, 0xa2, 0xc5, 0x8f, 0xc2,
  0xe5, 0x0e, 0x62, 0xf5, 0x19, 0x2c, 0x56, 0xe9, 0xd1, 0x70, 0x38, 0x24, 0xf9
]);
pub const SPEC_de7b0fbbe8ef: BindingSpec = BindingSpec::new(
  ID_de7b0fbbe8ef,
  BindingKind::Virtual,
  ABI_de7b0fbbe8ef,
  super::layouts_011::Layout_94f694515e4e
);
impl Binding for Binding_de7b0fbbe8ef {
  const SPEC: BindingSpec = SPEC_de7b0fbbe8ef;
}
