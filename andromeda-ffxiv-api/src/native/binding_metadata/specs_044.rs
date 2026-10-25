#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_af45a24ab302;
pub const ID_af45a24ab302: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "Clear",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.Clear"
);
pub const ABI_af45a24ab302: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x5e, 0x7b, 0xcc, 0x48, 0x6d, 0x41, 0x09, 0xa5, 0x38, 0x38, 0x8a, 0x12, 0x84, 0x78, 0x09, 0x7a, 0x56, 0xae,
  0xbd, 0x4a, 0x5b, 0xd2, 0x9e, 0xe9, 0xff, 0xf3, 0x18, 0xb4, 0xab, 0x9e, 0x65
]);
pub const SPEC_af45a24ab302: BindingSpec = BindingSpec::new(
  ID_af45a24ab302,
  BindingKind::Virtual,
  ABI_af45a24ab302,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_af45a24ab302 {
  const SPEC: BindingSpec = SPEC_af45a24ab302;
}

pub struct Binding_8d85d02b448c;
pub const ID_8d85d02b448c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver*"
);
pub const ABI_8d85d02b448c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xad, 0x78, 0x8e, 0x89, 0xcf, 0x24, 0x45, 0x39, 0x9d, 0x7b, 0x9c, 0x88, 0x98, 0x92, 0x16, 0x1a, 0xb3, 0x97,
  0xa6, 0x6d, 0xd6, 0xdf, 0x40, 0xce, 0x24, 0xc6, 0xbf, 0x80, 0x0c, 0xa9, 0xb6
]);
pub const SPEC_8d85d02b448c: BindingSpec = BindingSpec::new(
  ID_8d85d02b448c,
  BindingKind::Virtual,
  ABI_8d85d02b448c,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_8d85d02b448c {
  const SPEC: BindingSpec = SPEC_8d85d02b448c;
}

pub struct Binding_56f349dcc3c6;
pub const ID_56f349dcc3c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "GetAllocatedRowCount",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.GetAllocatedRowCount~System.UInt32"
);
pub const ABI_56f349dcc3c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0x05, 0x77, 0x2b, 0x18, 0x67, 0x67, 0x29, 0xd7, 0x9c, 0xbc, 0x17, 0x5d, 0x12, 0x92, 0x36, 0x60, 0x0a, 0x56,
  0xb7, 0xe6, 0xcd, 0x2c, 0xa0, 0x6c, 0x52, 0x47, 0x28, 0x81, 0x75, 0x33, 0x7c
]);
pub const SPEC_56f349dcc3c6: BindingSpec = BindingSpec::new(
  ID_56f349dcc3c6,
  BindingKind::Virtual,
  ABI_56f349dcc3c6,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_56f349dcc3c6 {
  const SPEC: BindingSpec = SPEC_56f349dcc3c6;
}

pub struct Binding_af4cc9908f01;
pub const ID_af4cc9908f01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "GetRowByDescriptor",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.GetRowByDescriptor(FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_af4cc9908f01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0x73, 0x4a, 0x34, 0x2e, 0x57, 0x20, 0xbc, 0x08, 0x03, 0xb5, 0x8e, 0xb2, 0x6d, 0x07, 0xd5, 0x8e, 0xfe, 0x8c,
  0x87, 0x88, 0xbf, 0x02, 0x08, 0xc0, 0x82, 0x3c, 0x73, 0x3f, 0x5a, 0x21, 0x64
]);
pub const SPEC_af4cc9908f01: BindingSpec = BindingSpec::new(
  ID_af4cc9908f01,
  BindingKind::Virtual,
  ABI_af4cc9908f01,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_af4cc9908f01 {
  const SPEC: BindingSpec = SPEC_af4cc9908f01;
}

pub struct Binding_3e9620c3de74;
pub const ID_3e9620c3de74: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "GetRowByIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.GetRowByIndex(System.UInt32,FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_3e9620c3de74: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0xd1, 0x33, 0xac, 0x9c, 0xec, 0xae, 0xab, 0xbd, 0x30, 0x61, 0x50, 0x35, 0xaa, 0x1b, 0xb1, 0xf7, 0x34, 0x12,
  0x8b, 0x39, 0x21, 0x05, 0x5e, 0xa6, 0x89, 0x58, 0xa2, 0x64, 0xe0, 0x4f, 0xd9
]);
pub const SPEC_3e9620c3de74: BindingSpec = BindingSpec::new(
  ID_3e9620c3de74,
  BindingKind::Virtual,
  ABI_3e9620c3de74,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_3e9620c3de74 {
  const SPEC: BindingSpec = SPEC_3e9620c3de74;
}

pub struct Binding_ebc17fc560ab;
pub const ID_ebc17fc560ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "SetDesiredCapacity",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.SetDesiredCapacity(System.UInt32)"
);
pub const ABI_ebc17fc560ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x50, 0x3e, 0x92, 0x6a, 0x9c, 0x13, 0x04, 0xc4, 0xb8, 0x8b, 0x0b, 0x43, 0x0f, 0x17, 0xaa, 0x9a, 0xd1, 0xa1,
  0x5c, 0xb7, 0xbc, 0xca, 0x79, 0xda, 0xf9, 0x7b, 0x2d, 0xe6, 0x85, 0xdb, 0xfb
]);
pub const SPEC_ebc17fc560ab: BindingSpec = BindingSpec::new(
  ID_ebc17fc560ab,
  BindingKind::Virtual,
  ABI_ebc17fc560ab,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_ebc17fc560ab {
  const SPEC: BindingSpec = SPEC_ebc17fc560ab;
}

pub struct Binding_7a638ad36b5b;
pub const ID_7a638ad36b5b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelPageRowResolver",
  "StoreRow",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelPageRowResolver.StoreRow(FFXIVClientStructs.FFXIV.Component.Excel.ExcelRowDescriptor*,FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow*)~System.Boolean"
);
pub const ABI_7a638ad36b5b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x39, 0xe4, 0xe0, 0x74, 0x75, 0x37, 0xd4, 0x63, 0xaa, 0xda, 0x90, 0xf3, 0x55, 0xb3, 0x99, 0xc8, 0x3c, 0x38,
  0x63, 0xf6, 0x1e, 0xc6, 0x43, 0x4f, 0x7b, 0x07, 0xdd, 0x6a, 0xad, 0x5f, 0x6b
]);
pub const SPEC_7a638ad36b5b: BindingSpec = BindingSpec::new(
  ID_7a638ad36b5b,
  BindingKind::Virtual,
  ABI_7a638ad36b5b,
  super::layouts_021::Layout_54a618a66d2a
);
impl Binding for Binding_7a638ad36b5b {
  const SPEC: BindingSpec = SPEC_7a638ad36b5b;
}

pub struct Binding_730bd41b3cbc;
pub const ID_730bd41b3cbc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelRowWrapper",
  "DecRef",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper.DecRef"
);
pub const ABI_730bd41b3cbc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0x36, 0x61, 0x7a, 0x85, 0x5f, 0x78, 0xbe, 0xa5, 0xaf, 0xe8, 0x48, 0xe0, 0xc8, 0xd1, 0x5c, 0x84, 0xb9, 0x2a,
  0x27, 0x3c, 0x52, 0x7f, 0x20, 0x74, 0xa4, 0xaf, 0x20, 0xc8, 0xdc, 0xbf, 0x94
]);
pub const SPEC_730bd41b3cbc: BindingSpec = BindingSpec::new(
  ID_730bd41b3cbc,
  BindingKind::Virtual,
  ABI_730bd41b3cbc,
  super::layouts_021::Layout_33f0b37e77f8
);
impl Binding for Binding_730bd41b3cbc {
  const SPEC: BindingSpec = SPEC_730bd41b3cbc;
}

pub struct Binding_56fef9e96a49;
pub const ID_56fef9e96a49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Excel",
  "IExcelRowWrapper",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.Excel.IExcelRowWrapper*"
);
pub const ABI_56fef9e96a49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x2e, 0x36, 0x2d, 0x74, 0x52, 0x35, 0x7a, 0xab, 0xa9, 0x75, 0x62, 0x86, 0x9c, 0x1b, 0x09, 0x69, 0xbe, 0x42,
  0x86, 0x92, 0xc9, 0x86, 0xd9, 0x98, 0xda, 0xca, 0x41, 0x9f, 0x22, 0xfa, 0xda
]);
pub const SPEC_56fef9e96a49: BindingSpec = BindingSpec::new(
  ID_56fef9e96a49,
  BindingKind::Virtual,
  ABI_56fef9e96a49,
  super::layouts_021::Layout_33f0b37e77f8
);
impl Binding for Binding_56fef9e96a49 {
  const SPEC: BindingSpec = SPEC_56fef9e96a49;
}

pub struct Binding_9aff65008e9c;
pub const ID_9aff65008e9c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetBannerConditionByIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetBannerConditionByIndex(System.UInt32)~System.Void*"
);
pub const ABI_9aff65008e9c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x6e, 0xa8, 0x45, 0xfa, 0x12, 0xbc, 0x02, 0x23, 0xd5, 0x01, 0x47, 0xae, 0x56, 0xa8, 0xe4, 0xb4, 0x27, 0x44,
  0x4d, 0x7f, 0x8e, 0x34, 0x53, 0x79, 0xa8, 0xc9, 0xc4, 0x6a, 0xb1, 0x3e, 0x47
]);
pub const SPEC_9aff65008e9c: BindingSpec = BindingSpec::new(
  ID_9aff65008e9c,
  BindingKind::Direct,
  ABI_9aff65008e9c,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_9aff65008e9c {
  const SPEC: BindingSpec = SPEC_9aff65008e9c;
}

pub struct Binding_036ed433268a;
pub const ID_036ed433268a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetBannerConditionUnlockState",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetBannerConditionUnlockState(System.Void*)~System.Int32"
);
pub const ABI_036ed433268a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x25, 0x02, 0x3e, 0xa0, 0x32, 0xdc, 0x89, 0x8a, 0x7e, 0xba, 0xf1, 0xd1, 0xa2, 0x32, 0xec, 0xad, 0x96, 0xc5,
  0x73, 0xa4, 0x77, 0x4c, 0xf3, 0x39, 0x0c, 0x77, 0x9e, 0x61, 0xdd, 0xaa, 0xf0
]);
pub const SPEC_036ed433268a: BindingSpec = BindingSpec::new(
  ID_036ed433268a,
  BindingKind::Direct,
  ABI_036ed433268a,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_036ed433268a {
  const SPEC: BindingSpec = SPEC_036ed433268a;
}

pub struct Binding_c73d9905af34;
pub const ID_c73d9905af34: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetEnabledZoneSharedGroupRequirementIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetEnabledZoneSharedGroupRequirementIndex(System.Void*)~System.UInt32"
);
pub const ABI_c73d9905af34: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0xf0, 0xe9, 0xbb, 0x15, 0x48, 0x85, 0x27, 0x4e, 0x9d, 0x13, 0x1a, 0xa7, 0x98, 0x3a, 0xde, 0x4f, 0xbd, 0xe8,
  0x01, 0xef, 0x9f, 0x66, 0xa4, 0x4f, 0x29, 0xa9, 0xdb, 0x4d, 0x84, 0x02, 0xc5
]);
pub const SPEC_c73d9905af34: BindingSpec = BindingSpec::new(
  ID_c73d9905af34,
  BindingKind::Direct,
  ABI_c73d9905af34,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_c73d9905af34 {
  const SPEC: BindingSpec = SPEC_c73d9905af34;
}

pub struct Binding_a884623c8f2a;
pub const ID_a884623c8f2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetItemRowById",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetItemRowById(System.UInt32)~System.Void*"
);
pub const ABI_a884623c8f2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x8e, 0xb7, 0x42, 0x32, 0xd7, 0x62, 0x4c, 0x92, 0xd0, 0xf2, 0x2e, 0xf4, 0xae, 0xc5, 0x77, 0x71, 0x07, 0xdb,
  0xa5, 0x70, 0xd3, 0xec, 0x73, 0x71, 0x44, 0xda, 0xa4, 0x29, 0x5c, 0x52, 0xe0
]);
pub const SPEC_a884623c8f2a: BindingSpec = BindingSpec::new(
  ID_a884623c8f2a,
  BindingKind::Direct,
  ABI_a884623c8f2a,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_a884623c8f2a {
  const SPEC: BindingSpec = SPEC_a884623c8f2a;
}

pub struct Binding_c73b26887e77;
pub const ID_c73b26887e77: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRoleForClassJobId",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRoleForClassJobId(System.UInt32)~System.UInt32"
);
pub const ABI_c73b26887e77: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x58, 0x1e, 0x20, 0xed, 0x77, 0x0f, 0xba, 0x30, 0x23, 0xfa, 0xa9, 0xd9, 0xdd, 0xde, 0xbf, 0x60, 0x1a, 0xcf, 0x75,
  0xe6, 0x77, 0x99, 0x17, 0x9a, 0x53, 0x94, 0x66, 0x7d, 0x13, 0x77, 0xc4, 0x2e
]);
pub const SPEC_c73b26887e77: BindingSpec = BindingSpec::new(
  ID_c73b26887e77,
  BindingKind::Direct,
  ABI_c73b26887e77,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_c73b26887e77 {
  const SPEC: BindingSpec = SPEC_c73b26887e77;
}

pub struct Binding_e5b0959b9e12;
pub const ID_e5b0959b9e12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowBySheetAndRowId",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowBySheetAndRowId(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*,System.UInt32)~FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow*"
);
pub const ABI_e5b0959b9e12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x48, 0xff, 0xe5, 0xe3, 0x05, 0x9b, 0x75, 0x04, 0xc4, 0x90, 0x4e, 0x8a, 0x60, 0xeb, 0xec, 0x5f, 0x5b, 0x3c,
  0xf8, 0x14, 0x2f, 0x3b, 0x05, 0xf8, 0xe0, 0x61, 0xea, 0x1d, 0x89, 0x9e, 0x4d
]);
pub const SPEC_e5b0959b9e12: BindingSpec = BindingSpec::new(
  ID_e5b0959b9e12,
  BindingKind::Direct,
  ABI_e5b0959b9e12,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_e5b0959b9e12 {
  const SPEC: BindingSpec = SPEC_e5b0959b9e12;
}

pub struct Binding_27bf5b5b9372;
pub const ID_27bf5b5b9372: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowBySheetAndRowIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowBySheetAndRowIndex(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*,System.UInt32)~FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow*"
);
pub const ABI_27bf5b5b9372: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x24, 0xdc, 0x02, 0xfc, 0xd6, 0xf1, 0xa6, 0xfc, 0x2e, 0x2c, 0x3a, 0xf1, 0x38, 0x9c, 0xa2, 0xa0, 0xc8, 0xdd,
  0x60, 0x3c, 0xb3, 0xe9, 0xfb, 0x5f, 0x9f, 0xfe, 0x45, 0x76, 0x69, 0xbf, 0xbf
]);
pub const SPEC_27bf5b5b9372: BindingSpec = BindingSpec::new(
  ID_27bf5b5b9372,
  BindingKind::Direct,
  ABI_27bf5b5b9372,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_27bf5b5b9372 {
  const SPEC: BindingSpec = SPEC_27bf5b5b9372;
}

pub struct Binding_34eecf3ea13c;
pub const ID_34eecf3ea13c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowBySheetIndexAndRowId",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowBySheetIndexAndRowId(System.UInt32,System.UInt32)~FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow*"
);
pub const ABI_34eecf3ea13c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0x58, 0xd9, 0x99, 0xaf, 0x90, 0xe1, 0xa1, 0x9c, 0x48, 0x67, 0x6c, 0xd5, 0xce, 0xca, 0x47, 0x8e, 0x7a, 0x5f,
  0xfd, 0xe1, 0xe4, 0xa5, 0x9f, 0x90, 0x01, 0x5b, 0x6e, 0x84, 0x56, 0x93, 0x80
]);
pub const SPEC_34eecf3ea13c: BindingSpec = BindingSpec::new(
  ID_34eecf3ea13c,
  BindingKind::Direct,
  ABI_34eecf3ea13c,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_34eecf3ea13c {
  const SPEC: BindingSpec = SPEC_34eecf3ea13c;
}

pub struct Binding_a93eef025377;
pub const ID_a93eef025377: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowBySheetIndexAndRowIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowBySheetIndexAndRowIndex(System.UInt32,System.UInt32)~FFXIVClientStructs.FFXIV.Component.Excel.ExcelRow*"
);
pub const ABI_a93eef025377: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0x1b, 0x4d, 0xe8, 0x25, 0xf6, 0xbb, 0xd7, 0xd4, 0x76, 0x8c, 0xbe, 0x87, 0x20, 0xec, 0x48, 0xdc, 0xe8, 0xd1,
  0xb6, 0x70, 0x98, 0x79, 0xeb, 0xe5, 0x7f, 0x3d, 0x1f, 0x52, 0x12, 0x33, 0x1b
]);
pub const SPEC_a93eef025377: BindingSpec = BindingSpec::new(
  ID_a93eef025377,
  BindingKind::Direct,
  ABI_a93eef025377,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_a93eef025377 {
  const SPEC: BindingSpec = SPEC_a93eef025377;
}

pub struct Binding_579a0c82fd15;
pub const ID_579a0c82fd15: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowCountBySheet",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowCountBySheet(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*)~System.Int32"
);
pub const ABI_579a0c82fd15: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2d, 0x04, 0x70, 0x33, 0xdd, 0xcd, 0x9a, 0xf6, 0xa3, 0xd8, 0xba, 0x5e, 0x44, 0xb1, 0xbb, 0x77, 0x1c, 0x59, 0x85,
  0xa2, 0x13, 0x7b, 0xdc, 0x85, 0xe5, 0xe2, 0xe1, 0x56, 0x0e, 0xc2, 0x96, 0x05
]);
pub const SPEC_579a0c82fd15: BindingSpec = BindingSpec::new(
  ID_579a0c82fd15,
  BindingKind::Direct,
  ABI_579a0c82fd15,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_579a0c82fd15 {
  const SPEC: BindingSpec = SPEC_579a0c82fd15;
}

pub struct Binding_8585f0a443dc;
pub const ID_8585f0a443dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetRowCountBySheetIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetRowCountBySheetIndex(System.UInt32)~System.Int32"
);
pub const ABI_8585f0a443dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x7b, 0x8e, 0x78, 0x8a, 0x84, 0xa2, 0x8d, 0xb0, 0x5f, 0xda, 0x88, 0x06, 0xcc, 0xfd, 0xc3, 0x96, 0x03, 0x12,
  0x16, 0xb8, 0x0f, 0x9c, 0x70, 0x8a, 0x2a, 0x5c, 0x95, 0x23, 0x7d, 0x7d, 0x06
]);
pub const SPEC_8585f0a443dc: BindingSpec = BindingSpec::new(
  ID_8585f0a443dc,
  BindingKind::Direct,
  ABI_8585f0a443dc,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_8585f0a443dc {
  const SPEC: BindingSpec = SPEC_8585f0a443dc;
}

pub struct Binding_f180f6866b41;
pub const ID_f180f6866b41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "GetSheetByIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.GetSheetByIndex(System.UInt32)~FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*"
);
pub const ABI_f180f6866b41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xe0, 0x4e, 0x89, 0xd1, 0x85, 0x4f, 0x51, 0xfe, 0xc0, 0x1b, 0xd7, 0xa1, 0x63, 0x95, 0x07, 0xc1, 0x8f, 0xb7,
  0x5f, 0x03, 0xd2, 0x43, 0x9d, 0x27, 0xd5, 0xd8, 0x2c, 0x65, 0xf1, 0x0a, 0xd8
]);
pub const SPEC_f180f6866b41: BindingSpec = BindingSpec::new(
  ID_f180f6866b41,
  BindingKind::Direct,
  ABI_f180f6866b41,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_f180f6866b41 {
  const SPEC: BindingSpec = SPEC_f180f6866b41;
}

pub struct Binding_27550d53380f;
pub const ID_27550d53380f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Exd",
  "ExdModule",
  "IsColumnRsv",
  "M:FFXIVClientStructs.FFXIV.Component.Exd.ExdModule.IsColumnRsv(System.UInt32,System.UInt32,System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_27550d53380f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xa9, 0x83, 0x48, 0xf4, 0xe6, 0x34, 0xbb, 0x12, 0xa7, 0x34, 0x47, 0x77, 0x40, 0x38, 0x29, 0xc3, 0xe6, 0x09,
  0x09, 0xe3, 0x72, 0xc0, 0xda, 0x34, 0xd2, 0xdc, 0x88, 0x7a, 0xfd, 0x87, 0x3f
]);
pub const SPEC_27550d53380f: BindingSpec = BindingSpec::new(
  ID_27550d53380f,
  BindingKind::Direct,
  ABI_27550d53380f,
  super::layouts_021::Layout_9a819685f6c5
);
impl Binding for Binding_27550d53380f {
  const SPEC: BindingSpec = SPEC_27550d53380f;
}

pub struct Binding_423523063359;
pub const ID_423523063359: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkArrayDataHolder",
  "GetExtendArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkArrayDataHolder.GetExtendArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.ExtendArrayData*"
);
pub const ABI_423523063359: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0xda, 0x3a, 0x52, 0x56, 0x7b, 0xca, 0x3d, 0xa8, 0x82, 0xc1, 0x39, 0xd0, 0x46, 0xab, 0xb1, 0xf9, 0x14, 0x62,
  0xbe, 0x7e, 0x54, 0xa9, 0x89, 0x46, 0xb0, 0x51, 0x53, 0x3c, 0x54, 0x31, 0x30
]);
pub const SPEC_423523063359: BindingSpec = BindingSpec::new(
  ID_423523063359,
  BindingKind::Direct,
  ABI_423523063359,
  super::layouts_021::Layout_d55c69f43097
);
impl Binding for Binding_423523063359 {
  const SPEC: BindingSpec = SPEC_423523063359;
}

pub struct Binding_a06392f2ad5c;
pub const ID_a06392f2ad5c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkArrayDataHolder",
  "GetNumberArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkArrayDataHolder.GetNumberArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*"
);
pub const ABI_a06392f2ad5c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0xb2, 0x6c, 0xc5, 0x56, 0x43, 0xcd, 0xb4, 0x78, 0xa7, 0x51, 0xa2, 0x9e, 0x12, 0x14, 0xba, 0x21, 0x57, 0xe0,
  0xdd, 0x6d, 0xbe, 0x75, 0x92, 0x11, 0xba, 0xcd, 0x9d, 0xeb, 0x07, 0xda, 0xcf
]);
pub const SPEC_a06392f2ad5c: BindingSpec = BindingSpec::new(
  ID_a06392f2ad5c,
  BindingKind::Direct,
  ABI_a06392f2ad5c,
  super::layouts_021::Layout_d55c69f43097
);
impl Binding for Binding_a06392f2ad5c {
  const SPEC: BindingSpec = SPEC_a06392f2ad5c;
}

pub struct Binding_3c9bc44e0f32;
pub const ID_3c9bc44e0f32: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkArrayDataHolder",
  "GetStringArrayData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkArrayDataHolder.GetStringArrayData(System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*"
);
pub const ABI_3c9bc44e0f32: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x9a, 0x79, 0x63, 0x08, 0x04, 0xfb, 0x76, 0x8a, 0x09, 0x54, 0xbc, 0x58, 0x8c, 0x62, 0x37, 0x89, 0xbd, 0x65,
  0x34, 0xfb, 0x5c, 0xbb, 0x8c, 0x2a, 0x9c, 0x78, 0x03, 0x9b, 0x86, 0x00, 0x0b
]);
pub const SPEC_3c9bc44e0f32: BindingSpec = BindingSpec::new(
  ID_3c9bc44e0f32,
  BindingKind::Direct,
  ABI_3c9bc44e0f32,
  super::layouts_021::Layout_d55c69f43097
);
impl Binding for Binding_3c9bc44e0f32 {
  const SPEC: BindingSpec = SPEC_3c9bc44e0f32;
}

pub struct Binding_3cfc4355b19f;
pub const ID_3cfc4355b19f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "ClearCursorNavigationInfo",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.ClearCursorNavigationInfo(System.Boolean)"
);
pub const ABI_3cfc4355b19f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf0, 0x2b, 0xf0, 0xb1, 0xfa, 0x9d, 0x4e, 0x20, 0x48, 0x0a, 0x21, 0xf6, 0x2c, 0x07, 0x28, 0xc0, 0xec, 0x6f, 0xe6,
  0x92, 0x12, 0xb2, 0x25, 0x5a, 0xe3, 0x05, 0x62, 0xf6, 0x2e, 0xb6, 0x24, 0x88
]);
pub const SPEC_3cfc4355b19f: BindingSpec = BindingSpec::new(
  ID_3cfc4355b19f,
  BindingKind::Direct,
  ABI_3cfc4355b19f,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_3cfc4355b19f {
  const SPEC: BindingSpec = SPEC_3cfc4355b19f;
}

pub struct Binding_f36b268a2e25;
pub const ID_f36b268a2e25: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "CopyCursorNavigationInfoFrom",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.CopyCursorNavigationInfoFrom(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*)"
);
pub const ABI_f36b268a2e25: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0xb8, 0xc0, 0x54, 0xf1, 0xf9, 0x68, 0x92, 0x6c, 0xa5, 0x79, 0xde, 0xd8, 0x37, 0xba, 0x82, 0xc7, 0x6f, 0x0c,
  0x99, 0xc6, 0x9d, 0x7e, 0x2c, 0xd6, 0x2f, 0xbd, 0x30, 0x4a, 0x2f, 0x19, 0xc8
]);
pub const SPEC_f36b268a2e25: BindingSpec = BindingSpec::new(
  ID_f36b268a2e25,
  BindingKind::Direct,
  ABI_f36b268a2e25,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_f36b268a2e25 {
  const SPEC: BindingSpec = SPEC_f36b268a2e25;
}

pub struct Binding_6929a55d0ff8;
pub const ID_6929a55d0ff8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_6929a55d0ff8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xac, 0x41, 0xe5, 0xb2, 0x7e, 0x1d, 0x5a, 0x14, 0x9e, 0x9b, 0x83, 0xb6, 0x6b, 0x19, 0x6a, 0x45, 0xd9, 0x18, 0xdd,
  0x2a, 0xb5, 0xcc, 0xa4, 0x0b, 0x85, 0xb7, 0x80, 0xec, 0x9e, 0x01, 0x0f, 0xba
]);
pub const SPEC_6929a55d0ff8: BindingSpec = BindingSpec::new(
  ID_6929a55d0ff8,
  BindingKind::Direct,
  ABI_6929a55d0ff8,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_6929a55d0ff8 {
  const SPEC: BindingSpec = SPEC_6929a55d0ff8;
}

pub struct Binding_d3f710c38cae;
pub const ID_d3f710c38cae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Deinitialize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Deinitialize"
);
pub const ABI_d3f710c38cae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0x0c, 0xdb, 0x10, 0x44, 0x6e, 0xaf, 0x05, 0xa2, 0x9f, 0xfd, 0x78, 0xe9, 0x72, 0xec, 0xde, 0x61, 0x4a, 0x40,
  0x69, 0xf7, 0xe9, 0xc2, 0x20, 0x8d, 0x5f, 0x22, 0x9b, 0x97, 0x96, 0x67, 0x82
]);
pub const SPEC_d3f710c38cae: BindingSpec = BindingSpec::new(
  ID_d3f710c38cae,
  BindingKind::Virtual,
  ABI_d3f710c38cae,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_d3f710c38cae {
  const SPEC: BindingSpec = SPEC_d3f710c38cae;
}

pub struct Binding_49816d0043ab;
pub const ID_49816d0043ab: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Draw",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Draw"
);
pub const ABI_49816d0043ab: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x45, 0xd3, 0x43, 0x7b, 0x45, 0x36, 0xb0, 0xc9, 0x24, 0xef, 0xc6, 0x9c, 0x29, 0x65, 0x6b, 0xcb, 0x0f, 0xa0,
  0xe6, 0x58, 0x73, 0x87, 0x23, 0x8a, 0xd4, 0x4a, 0xc1, 0x52, 0x47, 0x08, 0xd0
]);
pub const SPEC_49816d0043ab: BindingSpec = BindingSpec::new(
  ID_49816d0043ab,
  BindingKind::Virtual,
  ABI_49816d0043ab,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_49816d0043ab {
  const SPEC: BindingSpec = SPEC_49816d0043ab;
}

pub struct Binding_d2ed1a38a76b;
pub const ID_d2ed1a38a76b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetAtkResNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetAtkResNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_d2ed1a38a76b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x8c, 0x15, 0x86, 0x80, 0x61, 0x36, 0xb9, 0xeb, 0x0e, 0x31, 0x67, 0x5a, 0xa2, 0x4e, 0xe5, 0x35, 0xb7, 0x36,
  0x33, 0xcf, 0xa3, 0x6d, 0x00, 0x00, 0x88, 0xd5, 0xae, 0xe1, 0x95, 0x6f, 0x3d
]);
pub const SPEC_d2ed1a38a76b: BindingSpec = BindingSpec::new(
  ID_d2ed1a38a76b,
  BindingKind::Virtual,
  ABI_d2ed1a38a76b,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_d2ed1a38a76b {
  const SPEC: BindingSpec = SPEC_d2ed1a38a76b;
}

pub struct Binding_ca0d91d6915d;
pub const ID_ca0d91d6915d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetCollisionNodeAtCoords",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetCollisionNodeAtCoords(System.Int16,System.Int16)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_ca0d91d6915d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0x44, 0x02, 0x31, 0x71, 0xfb, 0x35, 0xac, 0xc6, 0xe7, 0x9e, 0xc7, 0xf6, 0x3d, 0x19, 0x6b, 0x7e, 0x90, 0xc6,
  0xcd, 0x86, 0x83, 0xf8, 0x59, 0x29, 0x2c, 0x6d, 0x2d, 0xaf, 0x20, 0xe3, 0x2d
]);
pub const SPEC_ca0d91d6915d: BindingSpec = BindingSpec::new(
  ID_ca0d91d6915d,
  BindingKind::Virtual,
  ABI_ca0d91d6915d,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_ca0d91d6915d {
  const SPEC: BindingSpec = SPEC_ca0d91d6915d;
}

pub struct Binding_4801b5e0119a;
pub const ID_4801b5e0119a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetComponentById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetComponentById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase*"
);
pub const ABI_4801b5e0119a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x01, 0x83, 0x6f, 0x77, 0x64, 0xe4, 0x93, 0xfb, 0x32, 0xb1, 0xa9, 0xac, 0x9d, 0x50, 0xb9, 0x05, 0x47, 0x56, 0xba,
  0xbb, 0x0a, 0x70, 0xc8, 0xe3, 0x97, 0xc1, 0x34, 0x75, 0x12, 0x96, 0x0f, 0x1c
]);
pub const SPEC_4801b5e0119a: BindingSpec = BindingSpec::new(
  ID_4801b5e0119a,
  BindingKind::Direct,
  ABI_4801b5e0119a,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_4801b5e0119a {
  const SPEC: BindingSpec = SPEC_4801b5e0119a;
}

pub struct Binding_df9d22e08375;
pub const ID_df9d22e08375: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetComponentItemRendererById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetComponentItemRendererById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*"
);
pub const ABI_df9d22e08375: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x6d, 0x6d, 0x99, 0xd0, 0xf8, 0xb7, 0xd7, 0x03, 0xe7, 0x01, 0x12, 0x60, 0x26, 0x4f, 0x47, 0x7e, 0xdf, 0xaa,
  0xb9, 0x2e, 0xc9, 0x87, 0x3b, 0x33, 0x11, 0x1e, 0x5f, 0x66, 0x59, 0x84, 0x5b
]);
pub const SPEC_df9d22e08375: BindingSpec = BindingSpec::new(
  ID_df9d22e08375,
  BindingKind::Direct,
  ABI_df9d22e08375,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_df9d22e08375 {
  const SPEC: BindingSpec = SPEC_df9d22e08375;
}

pub struct Binding_2e12bbd6c1a7;
pub const ID_2e12bbd6c1a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetFocusNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetFocusNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_2e12bbd6c1a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x93, 0x01, 0x5c, 0x4f, 0x55, 0x06, 0x4c, 0x3d, 0xa0, 0xa8, 0x74, 0xdb, 0xbe, 0xd4, 0x2f, 0x00, 0xb6, 0x79,
  0x05, 0xa5, 0x21, 0xec, 0xdc, 0x34, 0xf9, 0x77, 0xab, 0x43, 0xa9, 0x71, 0x94
]);
pub const SPEC_2e12bbd6c1a7: BindingSpec = BindingSpec::new(
  ID_2e12bbd6c1a7,
  BindingKind::Virtual,
  ABI_2e12bbd6c1a7,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_2e12bbd6c1a7 {
  const SPEC: BindingSpec = SPEC_2e12bbd6c1a7;
}

pub struct Binding_03e8c34631cb;
pub const ID_03e8c34631cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetImageNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetImageNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkImageNode*"
);
pub const ABI_03e8c34631cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0xac, 0xa5, 0xe1, 0x6a, 0xd8, 0xe6, 0xdd, 0xcc, 0x25, 0x14, 0x71, 0xff, 0x48, 0x19, 0xb8, 0x51, 0x29, 0x8e,
  0x31, 0x71, 0xc1, 0x5f, 0x40, 0xba, 0x30, 0x92, 0x91, 0xe1, 0x62, 0x65, 0xec
]);
pub const SPEC_03e8c34631cb: BindingSpec = BindingSpec::new(
  ID_03e8c34631cb,
  BindingKind::Direct,
  ABI_03e8c34631cb,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_03e8c34631cb {
  const SPEC: BindingSpec = SPEC_03e8c34631cb;
}

pub struct Binding_1753cc98be42;
pub const ID_1753cc98be42: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*"
);
pub const ABI_1753cc98be42: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x31, 0x3f, 0x10, 0xfd, 0xf8, 0xfa, 0x18, 0xf4, 0x48, 0x54, 0xc9, 0x7f, 0x88, 0x20, 0xda, 0xde, 0x8e, 0x95,
  0x99, 0xf9, 0xd7, 0xed, 0x65, 0xe4, 0xec, 0x26, 0x8a, 0xab, 0xc9, 0x61, 0x81
]);
pub const SPEC_1753cc98be42: BindingSpec = BindingSpec::new(
  ID_1753cc98be42,
  BindingKind::Direct,
  ABI_1753cc98be42,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_1753cc98be42 {
  const SPEC: BindingSpec = SPEC_1753cc98be42;
}

pub struct Binding_3cac3e8251fe;
pub const ID_3cac3e8251fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetTextNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetTextNodeById(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkTextNode*"
);
pub const ABI_3cac3e8251fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc6, 0xea, 0x6f, 0x5d, 0x38, 0xad, 0xf8, 0xd0, 0xd0, 0x78, 0xc2, 0x12, 0xd6, 0xf7, 0xd1, 0xca, 0x10, 0xd0, 0xc6,
  0x42, 0xde, 0xf7, 0x75, 0x8f, 0xa6, 0x2e, 0x51, 0xfa, 0x79, 0xe6, 0x80, 0x69
]);
pub const SPEC_3cac3e8251fe: BindingSpec = BindingSpec::new(
  ID_3cac3e8251fe,
  BindingKind::Direct,
  ABI_3cac3e8251fe,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_3cac3e8251fe {
  const SPEC: BindingSpec = SPEC_3cac3e8251fe;
}

pub struct Binding_d107142701bd;
pub const ID_d107142701bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "GetUldAssetByImageNodeId",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.GetUldAssetByImageNodeId(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkUldAsset*"
);
pub const ABI_d107142701bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xe6, 0xf6, 0x1f, 0x3f, 0x78, 0xe9, 0x9f, 0x1f, 0xea, 0xc0, 0xc3, 0x5b, 0x72, 0xc6, 0xfd, 0xde, 0x84, 0xee,
  0xe7, 0x35, 0x53, 0xd0, 0xaa, 0xd8, 0xa8, 0xe0, 0xff, 0x86, 0xeb, 0xac, 0x6b
]);
pub const SPEC_d107142701bd: BindingSpec = BindingSpec::new(
  ID_d107142701bd,
  BindingKind::Direct,
  ABI_d107142701bd,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_d107142701bd {
  const SPEC: BindingSpec = SPEC_d107142701bd;
}

pub struct Binding_02d105579bc3;
pub const ID_02d105579bc3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Initialize"
);
pub const ABI_02d105579bc3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0x76, 0x72, 0x11, 0x15, 0x91, 0x3a, 0x9b, 0x23, 0x3a, 0x04, 0x1f, 0xd4, 0xb7, 0xa9, 0xf0, 0xf0, 0x3e, 0x93,
  0x7f, 0xd3, 0x79, 0x48, 0x62, 0x86, 0x9c, 0xd9, 0x52, 0xdc, 0x53, 0x19, 0x6c
]);
pub const SPEC_02d105579bc3: BindingSpec = BindingSpec::new(
  ID_02d105579bc3,
  BindingKind::Virtual,
  ABI_02d105579bc3,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_02d105579bc3 {
  const SPEC: BindingSpec = SPEC_02d105579bc3;
}

pub struct Binding_378485d51797;
pub const ID_378485d51797: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "InitializeFromComponentData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.InitializeFromComponentData(System.Void*)"
);
pub const ABI_378485d51797: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xa5, 0xf4, 0x3c, 0x42, 0x7f, 0x93, 0x67, 0x5b, 0x47, 0x57, 0xe6, 0x58, 0xc9, 0x54, 0x12, 0xfb, 0x81, 0x84,
  0xcc, 0x7f, 0x5f, 0x96, 0x3c, 0x35, 0xc8, 0x37, 0x63, 0xfa, 0x1c, 0x14, 0x41
]);
pub const SPEC_378485d51797: BindingSpec = BindingSpec::new(
  ID_378485d51797,
  BindingKind::Virtual,
  ABI_378485d51797,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_378485d51797 {
  const SPEC: BindingSpec = SPEC_378485d51797;
}

pub struct Binding_0fd640e19daf;
pub const ID_0fd640e19daf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "IsOwnerNodeAncestorOf",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.IsOwnerNodeAncestorOf(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*)~System.Boolean"
);
pub const ABI_0fd640e19daf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0x8a, 0x2d, 0x48, 0xa4, 0x48, 0xe2, 0x49, 0xd3, 0x04, 0x46, 0x89, 0x24, 0x4c, 0x11, 0xb2, 0x64, 0xf1, 0x3f,
  0xc7, 0xbf, 0x9e, 0x88, 0xab, 0x44, 0x53, 0x85, 0x67, 0x5e, 0x5b, 0x28, 0x61
]);
pub const SPEC_0fd640e19daf: BindingSpec = BindingSpec::new(
  ID_0fd640e19daf,
  BindingKind::Direct,
  ABI_0fd640e19daf,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_0fd640e19daf {
  const SPEC: BindingSpec = SPEC_0fd640e19daf;
}

pub struct Binding_06a637d6ff58;
pub const ID_06a637d6ff58: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "PlaySoundEffect",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.PlaySoundEffect"
);
pub const ABI_06a637d6ff58: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0d, 0xad, 0x28, 0x35, 0xe3, 0x3b, 0x95, 0xb4, 0x1a, 0x36, 0x0a, 0xf5, 0xe1, 0x12, 0xd0, 0xd4, 0xff, 0xeb, 0xb4,
  0xeb, 0x89, 0x5b, 0x8f, 0x1c, 0xfc, 0x07, 0x41, 0xb5, 0x11, 0x5a, 0x08, 0xae
]);
pub const SPEC_06a637d6ff58: BindingSpec = BindingSpec::new(
  ID_06a637d6ff58,
  BindingKind::Virtual,
  ABI_06a637d6ff58,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_06a637d6ff58 {
  const SPEC: BindingSpec = SPEC_06a637d6ff58;
}

pub struct Binding_8478d9cd0874;
pub const ID_8478d9cd0874: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "SetAtkResNodeById",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.SetAtkResNodeById(System.UInt32)"
);
pub const ABI_8478d9cd0874: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7a, 0xe3, 0xa6, 0x0c, 0x7c, 0x05, 0x0c, 0x98, 0x99, 0x60, 0x84, 0x26, 0x6c, 0xc7, 0x66, 0xa7, 0x74, 0x19, 0x87,
  0x8f, 0xde, 0x0f, 0x5e, 0x0d, 0xbe, 0xcb, 0xc5, 0xbe, 0x4b, 0x52, 0xe7, 0xd3
]);
pub const SPEC_8478d9cd0874: BindingSpec = BindingSpec::new(
  ID_8478d9cd0874,
  BindingKind::Direct,
  ABI_8478d9cd0874,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_8478d9cd0874 {
  const SPEC: BindingSpec = SPEC_8478d9cd0874;
}

pub struct Binding_cbe2654fe651;
pub const ID_cbe2654fe651: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "SetEnabledState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.SetEnabledState(System.Boolean)"
);
pub const ABI_cbe2654fe651: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x99, 0x1a, 0x7c, 0x1d, 0xa1, 0x30, 0xba, 0x9b, 0xb3, 0xc4, 0x9a, 0xb1, 0x31, 0xbe, 0x9a, 0x87, 0xd4, 0x2a,
  0x2f, 0xfd, 0x30, 0x72, 0xfd, 0xac, 0xaf, 0xe4, 0xd3, 0x50, 0x2e, 0x09, 0x91
]);
pub const SPEC_cbe2654fe651: BindingSpec = BindingSpec::new(
  ID_cbe2654fe651,
  BindingKind::Virtual,
  ABI_cbe2654fe651,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_cbe2654fe651 {
  const SPEC: BindingSpec = SPEC_cbe2654fe651;
}

pub struct Binding_1c905937d852;
pub const ID_1c905937d852: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Setup",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Setup"
);
pub const ABI_1c905937d852: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x33, 0xb2, 0x15, 0x64, 0x8b, 0x61, 0x4e, 0xb9, 0x75, 0xd2, 0x74, 0xb7, 0x12, 0x63, 0xb1, 0xb1, 0x2d, 0x99,
  0x20, 0x63, 0x6d, 0x0c, 0x2c, 0xd0, 0x48, 0x25, 0x9b, 0x54, 0x17, 0x48, 0xd4
]);
pub const SPEC_1c905937d852: BindingSpec = BindingSpec::new(
  ID_1c905937d852,
  BindingKind::Virtual,
  ABI_1c905937d852,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_1c905937d852 {
  const SPEC: BindingSpec = SPEC_1c905937d852;
}

pub struct Binding_d629bfaeef71;
pub const ID_d629bfaeef71: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentBase",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentBase.Update(System.Single)"
);
pub const ABI_d629bfaeef71: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xd3, 0xb2, 0x3c, 0x0d, 0xb3, 0x5a, 0x6d, 0x7a, 0xc0, 0x78, 0xae, 0x68, 0xba, 0xd0, 0x0d, 0xed, 0x3d, 0x95,
  0xc0, 0x5f, 0xe1, 0x77, 0x0a, 0x0b, 0x9c, 0xb9, 0x4a, 0x5d, 0x2e, 0x53, 0x70
]);
pub const SPEC_d629bfaeef71: BindingSpec = BindingSpec::new(
  ID_d629bfaeef71,
  BindingKind::Virtual,
  ABI_d629bfaeef71,
  super::layouts_021::Layout_1bb540e93ae4
);
impl Binding for Binding_d629bfaeef71 {
  const SPEC: BindingSpec = SPEC_d629bfaeef71;
}

pub struct Binding_dbbf27c4960c;
pub const ID_dbbf27c4960c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentButton",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton*"
);
pub const ABI_dbbf27c4960c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x75, 0x63, 0xaf, 0x1d, 0x6d, 0xae, 0xec, 0x59, 0x6b, 0x2b, 0xc5, 0xd4, 0x0e, 0xef, 0x8e, 0x76, 0x29, 0xdd, 0xd2,
  0x2d, 0x41, 0x0c, 0x4e, 0xcc, 0xdf, 0x06, 0x7f, 0x8c, 0x0b, 0x2a, 0x35, 0xda
]);
pub const SPEC_dbbf27c4960c: BindingSpec = BindingSpec::new(
  ID_dbbf27c4960c,
  BindingKind::Direct,
  ABI_dbbf27c4960c,
  super::layouts_021::Layout_4ac17485e3e4
);
impl Binding for Binding_dbbf27c4960c {
  const SPEC: BindingSpec = SPEC_dbbf27c4960c;
}

pub struct Binding_b3596d757946;
pub const ID_b3596d757946: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentButton",
  "SetChecked",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentButton.SetChecked(System.Boolean)"
);
pub const ABI_b3596d757946: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x1c, 0xef, 0xce, 0x7a, 0xd4, 0xbc, 0x93, 0x90, 0x66, 0xca, 0xa7, 0xeb, 0x8a, 0xa1, 0xeb, 0x88, 0x32, 0xe3,
  0xfa, 0xf5, 0x94, 0x54, 0x04, 0x97, 0x90, 0x3f, 0x85, 0xbc, 0x0b, 0x62, 0xec
]);
pub const SPEC_b3596d757946: BindingSpec = BindingSpec::new(
  ID_b3596d757946,
  BindingKind::Direct,
  ABI_b3596d757946,
  super::layouts_021::Layout_4ac17485e3e4
);
impl Binding for Binding_b3596d757946 {
  const SPEC: BindingSpec = SPEC_b3596d757946;
}

pub struct Binding_1d2278c51496;
pub const ID_1d2278c51496: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentDragDrop",
  "BeginDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop.BeginDragDrop(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*)"
);
pub const ABI_1d2278c51496: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x9d, 0x99, 0x03, 0xc6, 0x49, 0xb1, 0x36, 0x45, 0xa2, 0x14, 0x68, 0xe2, 0xff, 0x57, 0xe0, 0x79, 0x59, 0x84,
  0x80, 0xc0, 0x2c, 0x30, 0x86, 0x7d, 0x52, 0x1a, 0xde, 0xec, 0x10, 0x45, 0xda
]);
pub const SPEC_1d2278c51496: BindingSpec = BindingSpec::new(
  ID_1d2278c51496,
  BindingKind::Direct,
  ABI_1d2278c51496,
  super::layouts_021::Layout_2056689aa014
);
impl Binding for Binding_1d2278c51496 {
  const SPEC: BindingSpec = SPEC_1d2278c51496;
}
