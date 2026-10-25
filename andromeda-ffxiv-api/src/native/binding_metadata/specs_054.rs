#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_61b00d726d45;
pub const ID_61b00d726d45: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "SetVectorSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.SetVectorSize(System.UInt32)"
);
pub const ABI_61b00d726d45: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1b, 0xbd, 0xa6, 0x2d, 0x47, 0x91, 0xa6, 0x9a, 0x0b, 0x57, 0x4a, 0xa4, 0x36, 0x97, 0xfe, 0x9f, 0x4d, 0x7b, 0x89,
  0x28, 0x55, 0x16, 0xf8, 0xd5, 0x6d, 0x46, 0xe2, 0x75, 0x58, 0xd2, 0x9a, 0xd7
]);
pub const SPEC_61b00d726d45: BindingSpec = BindingSpec::new(
  ID_61b00d726d45,
  BindingKind::Direct,
  ABI_61b00d726d45,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_61b00d726d45 {
  const SPEC: BindingSpec = SPEC_61b00d726d45;
}

pub struct Binding_b2fa05b73dd7;
pub const ID_b2fa05b73dd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkValue",
  "SetVectorValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkValue.SetVectorValue(System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_b2fa05b73dd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x6b, 0xb9, 0xeb, 0x07, 0x29, 0x48, 0xd4, 0x77, 0x51, 0x62, 0xf7, 0x0c, 0xdf, 0xa1, 0x9a, 0x31, 0xa9, 0x04,
  0x05, 0x42, 0x17, 0x43, 0xf7, 0xd6, 0xfd, 0x09, 0x85, 0x40, 0x25, 0x41, 0xd6
]);
pub const SPEC_b2fa05b73dd7: BindingSpec = BindingSpec::new(
  ID_b2fa05b73dd7,
  BindingKind::Direct,
  ABI_b2fa05b73dd7,
  super::layouts_023::Layout_6750a84d5929
);
impl Binding for Binding_b2fa05b73dd7 {
  const SPEC: BindingSpec = SPEC_b2fa05b73dd7;
}

pub struct Binding_9b6e1de8b759;
pub const ID_9b6e1de8b759: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "ListComponentCallBackInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.ListComponentCallBackInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.GUI.ListComponentCallBackInterface*"
);
pub const ABI_9b6e1de8b759: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x55, 0xb9, 0xeb, 0x73, 0x9d, 0x82, 0x66, 0x69, 0xfd, 0x7a, 0xcb, 0x2f, 0xd4, 0xe8, 0xa0, 0x75, 0xe5, 0x29,
  0x74, 0x7c, 0xfa, 0x33, 0xab, 0xa8, 0xca, 0x9d, 0x66, 0xeb, 0xf7, 0x49, 0x58
]);
pub const SPEC_9b6e1de8b759: BindingSpec = BindingSpec::new(
  ID_9b6e1de8b759,
  BindingKind::Virtual,
  ABI_9b6e1de8b759,
  super::layouts_023::Layout_9cddb04f23c6
);
impl Binding for Binding_9b6e1de8b759 {
  const SPEC: BindingSpec = SPEC_9b6e1de8b759;
}

pub struct Binding_5e2eaa342387;
pub const ID_5e2eaa342387: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "NumberArrayData",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData.Initialize"
);
pub const ABI_5e2eaa342387: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x31, 0xc0, 0x1f, 0x75, 0x84, 0xb2, 0x68, 0x20, 0xc0, 0x31, 0x79, 0xd8, 0xab, 0x91, 0x02, 0x82, 0x15, 0x96,
  0x4f, 0x22, 0x7c, 0xa3, 0xa8, 0x9c, 0x9f, 0x8a, 0x6b, 0x7b, 0x48, 0x4a, 0xc7
]);
pub const SPEC_5e2eaa342387: BindingSpec = BindingSpec::new(
  ID_5e2eaa342387,
  BindingKind::Direct,
  ABI_5e2eaa342387,
  super::layouts_023::Layout_629d6672ff5d
);
impl Binding for Binding_5e2eaa342387 {
  const SPEC: BindingSpec = SPEC_5e2eaa342387;
}

pub struct Binding_6dbad5dcd8d8;
pub const ID_6dbad5dcd8d8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "NumberArrayData",
  "SetValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData.SetValue(System.Int32,System.Int32,System.Boolean,System.Boolean)"
);
pub const ABI_6dbad5dcd8d8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x98, 0x8e, 0x92, 0x75, 0xf7, 0xb5, 0xaa, 0x84, 0xa6, 0x03, 0xd6, 0xec, 0x4f, 0xed, 0xdf, 0x7a, 0x7e, 0x1e,
  0xc3, 0xfb, 0x97, 0x07, 0x60, 0x16, 0x15, 0x44, 0x4a, 0x90, 0xa9, 0x10, 0x0d
]);
pub const SPEC_6dbad5dcd8d8: BindingSpec = BindingSpec::new(
  ID_6dbad5dcd8d8,
  BindingKind::Direct,
  ABI_6dbad5dcd8d8,
  super::layouts_023::Layout_629d6672ff5d
);
impl Binding for Binding_6dbad5dcd8d8 {
  const SPEC: BindingSpec = SPEC_6dbad5dcd8d8;
}

pub struct Binding_403d4ff28278;
pub const ID_403d4ff28278: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "NumberArrayData",
  "SetValueForced",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData.SetValueForced(System.Int32,System.Int32)"
);
pub const ABI_403d4ff28278: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0xcc, 0x89, 0xd4, 0xa4, 0x16, 0x6e, 0x03, 0x80, 0x84, 0x21, 0xda, 0xa6, 0x1a, 0xf9, 0xd9, 0x8b, 0xa5, 0xd5,
  0xc7, 0xd3, 0xd1, 0xb4, 0xb4, 0x1c, 0x19, 0x30, 0xf4, 0xe5, 0x68, 0x93, 0x3c
]);
pub const SPEC_403d4ff28278: BindingSpec = BindingSpec::new(
  ID_403d4ff28278,
  BindingKind::Direct,
  ABI_403d4ff28278,
  super::layouts_023::Layout_629d6672ff5d
);
impl Binding for Binding_403d4ff28278 {
  const SPEC: BindingSpec = SPEC_403d4ff28278;
}

pub struct Binding_0b827149bfd3;
pub const ID_0b827149bfd3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "NumberArrayData",
  "SetValueIfDifferent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData.SetValueIfDifferent(System.Int32,System.Int32)"
);
pub const ABI_0b827149bfd3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x00, 0x26, 0xfb, 0x48, 0x8a, 0x96, 0x7b, 0xff, 0x3e, 0x57, 0x66, 0x8f, 0x68, 0x79, 0x5e, 0xfb, 0x4f, 0x32,
  0x3e, 0xf6, 0xb2, 0x3a, 0xd7, 0x4d, 0x39, 0x86, 0x45, 0x86, 0x2f, 0x12, 0x2b
]);
pub const SPEC_0b827149bfd3: BindingSpec = BindingSpec::new(
  ID_0b827149bfd3,
  BindingKind::Direct,
  ABI_0b827149bfd3,
  super::layouts_023::Layout_629d6672ff5d
);
impl Binding for Binding_0b827149bfd3 {
  const SPEC: BindingSpec = SPEC_0b827149bfd3;
}

pub struct Binding_e6cd4f85a8a5;
pub const ID_e6cd4f85a8a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "NumberArrayData",
  "SetValueUnsuppressable",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData.SetValueUnsuppressable(System.Int32,System.Int32,System.Boolean)"
);
pub const ABI_e6cd4f85a8a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xc1, 0xc4, 0xd0, 0xca, 0xe5, 0x69, 0x77, 0x63, 0x01, 0xcb, 0xde, 0x7a, 0x44, 0x9f, 0xc1, 0x1e, 0x44, 0x64,
  0x68, 0x58, 0x14, 0xc1, 0x39, 0x51, 0xa4, 0xb5, 0xab, 0x92, 0xe9, 0x9b, 0xa9
]);
pub const SPEC_e6cd4f85a8a5: BindingSpec = BindingSpec::new(
  ID_e6cd4f85a8a5,
  BindingKind::Direct,
  ABI_e6cd4f85a8a5,
  super::layouts_023::Layout_629d6672ff5d
);
impl Binding for Binding_e6cd4f85a8a5 {
  const SPEC: BindingSpec = SPEC_e6cd4f85a8a5;
}

pub struct Binding_044257f42bf7;
pub const ID_044257f42bf7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueAndUpdateUtf8",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueAndUpdateUtf8(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean,System.Boolean)"
);
pub const ABI_044257f42bf7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x97, 0x7d, 0xd6, 0xf7, 0xed, 0x60, 0x8d, 0xbe, 0xda, 0x6b, 0xf4, 0x92, 0xc2, 0xe8, 0xec, 0x80, 0x4e, 0x0f,
  0x71, 0x5b, 0x0c, 0x8d, 0x9d, 0x56, 0xb8, 0xbe, 0xe9, 0xcc, 0x22, 0x4b, 0x6c
]);
pub const SPEC_044257f42bf7: BindingSpec = BindingSpec::new(
  ID_044257f42bf7,
  BindingKind::Direct,
  ABI_044257f42bf7,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_044257f42bf7 {
  const SPEC: BindingSpec = SPEC_044257f42bf7;
}

pub struct Binding_563043a5268c;
pub const ID_563043a5268c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueForced",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueForced(System.Int32,System.Byte*,System.Boolean)"
);
pub const ABI_563043a5268c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x89, 0x9e, 0xf6, 0x34, 0x00, 0x1c, 0x26, 0xfa, 0x0c, 0x52, 0x4a, 0x7d, 0x61, 0xcf, 0xbe, 0x9e, 0xf4, 0x61,
  0x1c, 0xc2, 0xea, 0x9f, 0xb4, 0xbd, 0x56, 0xa8, 0x29, 0xc9, 0xb1, 0x46, 0x4b
]);
pub const SPEC_563043a5268c: BindingSpec = BindingSpec::new(
  ID_563043a5268c,
  BindingKind::Direct,
  ABI_563043a5268c,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_563043a5268c {
  const SPEC: BindingSpec = SPEC_563043a5268c;
}

pub struct Binding_955f4f50eace;
pub const ID_955f4f50eace: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueForcedUtf8",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueForcedUtf8(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean)"
);
pub const ABI_955f4f50eace: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xbe, 0xa6, 0xe9, 0x7b, 0x32, 0x19, 0x4b, 0x60, 0xa8, 0xb9, 0x76, 0x84, 0xa6, 0x48, 0x69, 0x38, 0x18, 0x2d,
  0xfb, 0x1f, 0x70, 0xda, 0xc8, 0xb8, 0x30, 0x26, 0xa6, 0xed, 0xe1, 0x53, 0xc4
]);
pub const SPEC_955f4f50eace: BindingSpec = BindingSpec::new(
  ID_955f4f50eace,
  BindingKind::Direct,
  ABI_955f4f50eace,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_955f4f50eace {
  const SPEC: BindingSpec = SPEC_955f4f50eace;
}

pub struct Binding_4e05b13be504;
pub const ID_4e05b13be504: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueIfDifferent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueIfDifferent(System.Int32,System.Byte*)"
);
pub const ABI_4e05b13be504: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x51, 0xa2, 0xbd, 0x37, 0x6a, 0x41, 0x3d, 0x03, 0x65, 0xc1, 0xf6, 0x19, 0x70, 0x7e, 0x65, 0x34, 0x89, 0xdf,
  0x80, 0x16, 0x91, 0xbd, 0x35, 0x58, 0x7c, 0x6c, 0x0e, 0x33, 0x3e, 0x61, 0x3a
]);
pub const SPEC_4e05b13be504: BindingSpec = BindingSpec::new(
  ID_4e05b13be504,
  BindingKind::Direct,
  ABI_4e05b13be504,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_4e05b13be504 {
  const SPEC: BindingSpec = SPEC_4e05b13be504;
}

pub struct Binding_087153154eb4;
pub const ID_087153154eb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueIfDifferentUtf8",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueIfDifferentUtf8(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_087153154eb4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x38, 0xb0, 0x7c, 0x0d, 0x85, 0x0c, 0xb6, 0xb3, 0x20, 0xde, 0x68, 0x78, 0x66, 0x56, 0x6d, 0xfd, 0x45, 0xd1,
  0xfa, 0xf6, 0x9f, 0x31, 0x13, 0xa5, 0x79, 0xd6, 0xde, 0xee, 0x27, 0x36, 0x08
]);
pub const SPEC_087153154eb4: BindingSpec = BindingSpec::new(
  ID_087153154eb4,
  BindingKind::Direct,
  ABI_087153154eb4,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_087153154eb4 {
  const SPEC: BindingSpec = SPEC_087153154eb4;
}

pub struct Binding_81caa0392acd;
pub const ID_81caa0392acd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "StringArrayData",
  "SetValueUtf8",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData.SetValueUtf8(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean,System.Boolean,System.Boolean)"
);
pub const ABI_81caa0392acd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xa7, 0x9b, 0x7b, 0x99, 0x7a, 0x1c, 0x1e, 0x82, 0x72, 0xc5, 0x93, 0x51, 0xe6, 0x52, 0x3d, 0x11, 0x29, 0x0f,
  0x6a, 0xb5, 0x53, 0xaf, 0x79, 0x03, 0x13, 0x9f, 0x6d, 0x18, 0x2b, 0xfe, 0x32
]);
pub const SPEC_81caa0392acd: BindingSpec = BindingSpec::new(
  ID_81caa0392acd,
  BindingKind::Direct,
  ABI_81caa0392acd,
  super::layouts_024::Layout_80b9067cd835
);
impl Binding for Binding_81caa0392acd {
  const SPEC: BindingSpec = SPEC_81caa0392acd;
}

pub struct Binding_938c92f3c2a9;
pub const ID_938c92f3c2a9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "AddLogMessageRawString",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.AddLogMessageRawString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.UInt32"
);
pub const ABI_938c92f3c2a9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x8a, 0xd2, 0x0b, 0x6d, 0x01, 0x13, 0x6c, 0xad, 0xf9, 0xcb, 0x44, 0xf3, 0x08, 0x15, 0x89, 0x95, 0x08, 0x3a,
  0xc6, 0xa2, 0xb1, 0xda, 0x0b, 0x30, 0xa9, 0xb8, 0xdd, 0x24, 0x68, 0xfa, 0x35
]);
pub const SPEC_938c92f3c2a9: BindingSpec = BindingSpec::new(
  ID_938c92f3c2a9,
  BindingKind::Virtual,
  ABI_938c92f3c2a9,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_938c92f3c2a9 {
  const SPEC: BindingSpec = SPEC_938c92f3c2a9;
}

pub struct Binding_1e1b3d2399fe;
pub const ID_1e1b3d2399fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "ClearLog",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.ClearLog"
);
pub const ABI_1e1b3d2399fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x69, 0xfa, 0x52, 0x4b, 0x91, 0x4f, 0x9a, 0xe1, 0x60, 0x17, 0xa6, 0xbe, 0x81, 0x1d, 0x17, 0x18, 0xb3, 0x86,
  0xfa, 0x23, 0xb0, 0xe0, 0x55, 0xec, 0x78, 0x47, 0x0b, 0x6d, 0xfa, 0x21, 0x6a
]);
pub const SPEC_1e1b3d2399fe: BindingSpec = BindingSpec::new(
  ID_1e1b3d2399fe,
  BindingKind::Virtual,
  ABI_1e1b3d2399fe,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_1e1b3d2399fe {
  const SPEC: BindingSpec = SPEC_1e1b3d2399fe;
}

pub struct Binding_c0be2c9c658d;
pub const ID_c0be2c9c658d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "GetCurrentLogIndex",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.GetCurrentLogIndex~System.UInt32"
);
pub const ABI_c0be2c9c658d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x3f, 0x16, 0x11, 0x7d, 0xb9, 0xb1, 0xba, 0xe1, 0x42, 0xcb, 0x3d, 0xbd, 0x3a, 0x38, 0xaa, 0x34, 0xa2, 0x15,
  0xfb, 0x21, 0x04, 0x67, 0xda, 0x9d, 0x54, 0x63, 0xdc, 0x65, 0x02, 0xfb, 0x8a
]);
pub const SPEC_c0be2c9c658d: BindingSpec = BindingSpec::new(
  ID_c0be2c9c658d,
  BindingKind::Virtual,
  ABI_c0be2c9c658d,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_c0be2c9c658d {
  const SPEC: BindingSpec = SPEC_c0be2c9c658d;
}

pub struct Binding_71c6001be98a;
pub const ID_71c6001be98a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "GetLogMessageCount",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.GetLogMessageCount~System.UInt32"
);
pub const ABI_71c6001be98a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x39, 0xe6, 0x05, 0x78, 0x6e, 0x51, 0x02, 0x7f, 0xc3, 0x38, 0xf3, 0x74, 0xfd, 0xf5, 0xac, 0x50, 0x5a, 0x8b,
  0x70, 0x46, 0xc6, 0x97, 0x3b, 0xf9, 0x8c, 0x7c, 0x5e, 0xd7, 0xe8, 0xfa, 0x65
]);
pub const SPEC_71c6001be98a: BindingSpec = BindingSpec::new(
  ID_71c6001be98a,
  BindingKind::Virtual,
  ABI_71c6001be98a,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_71c6001be98a {
  const SPEC: BindingSpec = SPEC_71c6001be98a;
}

pub struct Binding_afea2b357cf3;
pub const ID_afea2b357cf3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "GetLogMessageOverflow",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.GetLogMessageOverflow~System.Int32"
);
pub const ABI_afea2b357cf3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0xce, 0xa0, 0x26, 0x95, 0x30, 0xb6, 0x2b, 0x08, 0xc0, 0x80, 0xef, 0x9b, 0x84, 0x4c, 0x1d, 0xb0, 0x45, 0xe1,
  0x93, 0x65, 0x41, 0x82, 0xa9, 0x69, 0xbd, 0x4a, 0x32, 0x09, 0xd4, 0x3b, 0x69
]);
pub const SPEC_afea2b357cf3: BindingSpec = BindingSpec::new(
  ID_afea2b357cf3,
  BindingKind::Virtual,
  ABI_afea2b357cf3,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_afea2b357cf3 {
  const SPEC: BindingSpec = SPEC_afea2b357cf3;
}

pub struct Binding_6b3746180040;
pub const ID_6b3746180040: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "GetLogMessageRaw",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.GetLogMessageRaw(System.Int32,System.Int32*)~System.Byte*"
);
pub const ABI_6b3746180040: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0xc5, 0xa4, 0x84, 0x83, 0xc0, 0x8c, 0x07, 0x50, 0x3f, 0x85, 0xe0, 0x67, 0x0f, 0x9b, 0xf5, 0x8a, 0x7c, 0x03,
  0xc9, 0x32, 0x76, 0x68, 0x85, 0xe8, 0xa9, 0xf3, 0xc5, 0xca, 0x57, 0xa3, 0xb7
]);
pub const SPEC_6b3746180040: BindingSpec = BindingSpec::new(
  ID_6b3746180040,
  BindingKind::Virtual,
  ABI_6b3746180040,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_6b3746180040 {
  const SPEC: BindingSpec = SPEC_6b3746180040;
}

pub struct Binding_438946fd9bae;
pub const ID_438946fd9bae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "GetLogMessageRawString",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.GetLogMessageRawString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.UInt32)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_438946fd9bae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0xde, 0x13, 0xbc, 0x39, 0x91, 0x98, 0xda, 0x13, 0x45, 0xf0, 0x63, 0x87, 0xee, 0x8d, 0x8a, 0x6f, 0xe9, 0x34,
  0x26, 0xe8, 0x45, 0xc5, 0x76, 0x5e, 0xf4, 0x7e, 0xfa, 0x8c, 0xa5, 0x8c, 0x72
]);
pub const SPEC_438946fd9bae: BindingSpec = BindingSpec::new(
  ID_438946fd9bae,
  BindingKind::Virtual,
  ABI_438946fd9bae,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_438946fd9bae {
  const SPEC: BindingSpec = SPEC_438946fd9bae;
}

pub struct Binding_4ac776132637;
pub const ID_4ac776132637: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Log",
  "LogModule",
  "SetContentId",
  "M:FFXIVClientStructs.FFXIV.Component.Log.LogModule.SetContentId(System.UInt64)"
);
pub const ABI_4ac776132637: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x3d, 0xea, 0x05, 0x40, 0x53, 0x2e, 0x0c, 0x26, 0x0a, 0x8c, 0xe5, 0xdf, 0x4c, 0x29, 0xb0, 0xbc, 0x96, 0xf4,
  0x2f, 0x0b, 0x49, 0xd2, 0x9a, 0xb4, 0x0e, 0x6f, 0xdd, 0xc8, 0x55, 0xf4, 0x8d
]);
pub const SPEC_4ac776132637: BindingSpec = BindingSpec::new(
  ID_4ac776132637,
  BindingKind::Virtual,
  ABI_4ac776132637,
  super::layouts_024::Layout_ed925e13537f
);
impl Binding for Binding_4ac776132637 {
  const SPEC: BindingSpec = SPEC_4ac776132637;
}

pub struct Binding_851bbc7dd785;
pub const ID_851bbc7dd785: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Shell",
  "ShellCommandInterface",
  "ExecuteCommand",
  "M:FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface.ExecuteCommand(FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface.CommandContext*,System.Void*)~System.Int32"
);
pub const ABI_851bbc7dd785: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x9a, 0xd9, 0x88, 0x11, 0x2d, 0x71, 0x0d, 0xa2, 0x56, 0xcb, 0x22, 0xdc, 0x44, 0xe4, 0x0d, 0xb9, 0x37, 0xb6,
  0x9a, 0x9f, 0x82, 0xa7, 0x10, 0x04, 0x5f, 0x81, 0xa5, 0xda, 0x55, 0x53, 0xb4
]);
pub const SPEC_851bbc7dd785: BindingSpec = BindingSpec::new(
  ID_851bbc7dd785,
  BindingKind::Virtual,
  ABI_851bbc7dd785,
  super::layouts_024::Layout_4911bbdf9885
);
impl Binding for Binding_851bbc7dd785 {
  const SPEC: BindingSpec = SPEC_851bbc7dd785;
}

pub struct Binding_80d338fa2542;
pub const ID_80d338fa2542: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Shell",
  "ShellCommandModule",
  "EvaluateTextCommand",
  "M:FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandModule.EvaluateTextCommand(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandInterface.CommandContext*,System.Int16)~System.Int32"
);
pub const ABI_80d338fa2542: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0xb9, 0x6b, 0x85, 0x6d, 0xeb, 0x58, 0x34, 0xd4, 0x36, 0x60, 0x91, 0x92, 0xba, 0x1b, 0x9d, 0x6b, 0xa1, 0x65,
  0x6e, 0xd6, 0xe1, 0xb0, 0x56, 0xeb, 0x09, 0xa1, 0x02, 0xf2, 0x04, 0x72, 0xd6
]);
pub const SPEC_80d338fa2542: BindingSpec = BindingSpec::new(
  ID_80d338fa2542,
  BindingKind::Direct,
  ABI_80d338fa2542,
  super::layouts_024::Layout_11a2ebf0aaca
);
impl Binding for Binding_80d338fa2542 {
  const SPEC: BindingSpec = SPEC_80d338fa2542;
}

pub struct Binding_d3421df55cbf;
pub const ID_d3421df55cbf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Shell",
  "ShellCommandModule",
  "ExecuteCommandInner",
  "M:FFXIVClientStructs.FFXIV.Component.Shell.ShellCommandModule.ExecuteCommandInner(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.UI.UIModule*)"
);
pub const ABI_d3421df55cbf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa7, 0xea, 0x1f, 0x03, 0xfa, 0xfa, 0x3e, 0xd8, 0xc6, 0x6f, 0x47, 0x3e, 0x77, 0x92, 0xfc, 0xc7, 0x04, 0xc8, 0xb6,
  0x00, 0x2e, 0x17, 0x0c, 0xfb, 0x8a, 0x57, 0x1d, 0x34, 0x71, 0x03, 0xf1, 0xc0
]);
pub const SPEC_d3421df55cbf: BindingSpec = BindingSpec::new(
  ID_d3421df55cbf,
  BindingKind::Direct,
  ABI_d3421df55cbf,
  super::layouts_024::Layout_11a2ebf0aaca
);
impl Binding for Binding_d3421df55cbf {
  const SPEC: BindingSpec = SPEC_d3421df55cbf;
}

pub struct Binding_6a5bf4ede911;
pub const ID_6a5bf4ede911: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Shell",
  "ShellCommands",
  "TryInvokeDebugCommand",
  "M:FFXIVClientStructs.FFXIV.Component.Shell.ShellCommands.TryInvokeDebugCommand(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.UI.UIModule*)~System.Int32"
);
pub const ABI_6a5bf4ede911: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x28, 0xca, 0x62, 0x28, 0x9e, 0xf4, 0x5c, 0x5d, 0x80, 0x05, 0xda, 0x5f, 0xaa, 0xc7, 0xab, 0x78, 0x03, 0x08,
  0xe1, 0x67, 0x9d, 0x7c, 0xe3, 0x47, 0xbc, 0xa6, 0x19, 0x52, 0x75, 0xf0, 0xc6
]);
pub const SPEC_6a5bf4ede911: BindingSpec = BindingSpec::new(
  ID_6a5bf4ede911,
  BindingKind::Direct,
  ABI_6a5bf4ede911,
  super::layouts_024::Layout_30fc4db1ad86
);
impl Binding for Binding_6a5bf4ede911 {
  const SPEC: BindingSpec = SPEC_6a5bf4ede911;
}

pub struct Binding_5bd0fd7772c6;
pub const ID_5bd0fd7772c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi.Interface",
  "ISteamApps",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamApps.Instance~FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamApps*"
);
pub const ABI_5bd0fd7772c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xe6, 0x06, 0x82, 0x4b, 0x64, 0xfc, 0x09, 0x41, 0x39, 0xd4, 0x62, 0x11, 0x8b, 0x2d, 0x97, 0xcf, 0xb7, 0xa2,
  0x9a, 0x09, 0x1e, 0xff, 0xd7, 0x43, 0x90, 0xb9, 0x49, 0x4f, 0x04, 0x2a, 0x96
]);
pub const SPEC_5bd0fd7772c6: BindingSpec = BindingSpec::new(
  ID_5bd0fd7772c6,
  BindingKind::Static,
  ABI_5bd0fd7772c6,
  super::layouts_024::Layout_8f213773285e
);
impl Binding for Binding_5bd0fd7772c6 {
  const SPEC: BindingSpec = SPEC_5bd0fd7772c6;
}

pub struct Binding_2a30f54fcad1;
pub const ID_2a30f54fcad1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi.Interface",
  "ISteamFriends",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamFriends.Instance~FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamFriends*"
);
pub const ABI_2a30f54fcad1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4a, 0xa9, 0xc3, 0x17, 0xa7, 0x16, 0xcd, 0xf5, 0x81, 0x58, 0x8e, 0xcf, 0x6b, 0x64, 0xd8, 0x33, 0xa2, 0xdf, 0x0a,
  0x82, 0x7f, 0x7d, 0xd3, 0x1e, 0xee, 0x0b, 0x67, 0x1a, 0x01, 0xf5, 0xf1, 0x91
]);
pub const SPEC_2a30f54fcad1: BindingSpec = BindingSpec::new(
  ID_2a30f54fcad1,
  BindingKind::Static,
  ABI_2a30f54fcad1,
  super::layouts_024::Layout_2f33eedf05ab
);
impl Binding for Binding_2a30f54fcad1 {
  const SPEC: BindingSpec = SPEC_2a30f54fcad1;
}

pub struct Binding_b5bc5c30a1b5;
pub const ID_b5bc5c30a1b5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi.Interface",
  "ISteamUser",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamUser.Instance~FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamUser*"
);
pub const ABI_b5bc5c30a1b5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xdf, 0x45, 0x88, 0xca, 0x14, 0x17, 0x47, 0x9d, 0x7c, 0x9a, 0xb8, 0xf9, 0x7a, 0x35, 0xec, 0x9f, 0xae, 0xc4,
  0x0b, 0x53, 0xd6, 0x1b, 0x00, 0xad, 0x0b, 0xca, 0xc3, 0xa9, 0xa1, 0x31, 0x30
]);
pub const SPEC_b5bc5c30a1b5: BindingSpec = BindingSpec::new(
  ID_b5bc5c30a1b5,
  BindingKind::Static,
  ABI_b5bc5c30a1b5,
  super::layouts_024::Layout_3db81d32d2d3
);
impl Binding for Binding_b5bc5c30a1b5 {
  const SPEC: BindingSpec = SPEC_b5bc5c30a1b5;
}

pub struct Binding_a01957d5d14d;
pub const ID_a01957d5d14d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi.Interface",
  "ISteamUtils",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamUtils.Instance~FFXIVClientStructs.FFXIV.Component.SteamApi.Interface.ISteamUtils*"
);
pub const ABI_a01957d5d14d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xa7, 0xf6, 0x4b, 0xec, 0x77, 0x57, 0x1c, 0x70, 0x2c, 0x5d, 0xb9, 0x74, 0xc3, 0x6e, 0xe0, 0x67, 0x71, 0x91,
  0x68, 0x84, 0x96, 0x96, 0xbd, 0xaa, 0x4d, 0x16, 0xed, 0x78, 0x57, 0xbd, 0xc4
]);
pub const SPEC_a01957d5d14d: BindingSpec = BindingSpec::new(
  ID_a01957d5d14d,
  BindingKind::Static,
  ABI_a01957d5d14d,
  super::layouts_024::Layout_abe8ea5589cf
);
impl Binding for Binding_a01957d5d14d {
  const SPEC: BindingSpec = SPEC_a01957d5d14d;
}

pub struct Binding_2d34c9cf0194;
pub const ID_2d34c9cf0194: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.Ctor~FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi*"
);
pub const ABI_2d34c9cf0194: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0x2b, 0x26, 0x16, 0xbc, 0xdb, 0x86, 0x2d, 0x7d, 0xce, 0x4b, 0xdc, 0xb0, 0x16, 0x60, 0x00, 0x96, 0x23, 0xab,
  0xfe, 0x1d, 0xa3, 0xfc, 0xa8, 0x59, 0x5a, 0x8a, 0xd7, 0x59, 0xed, 0x8d, 0x93
]);
pub const SPEC_2d34c9cf0194: BindingSpec = BindingSpec::new(
  ID_2d34c9cf0194,
  BindingKind::Direct,
  ABI_2d34c9cf0194,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_2d34c9cf0194 {
  const SPEC: BindingSpec = SPEC_2d34c9cf0194;
}

pub struct Binding_a0593378ad66;
pub const ID_a0593378ad66: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.Dtor"
);
pub const ABI_a0593378ad66: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0xb7, 0xdb, 0x39, 0x4d, 0xd8, 0xcc, 0xe0, 0x4f, 0xab, 0x67, 0x00, 0xe0, 0x0c, 0x6c, 0x84, 0x37, 0x10, 0xf4,
  0x3b, 0xe9, 0x33, 0x9c, 0xc1, 0xa2, 0x3b, 0x86, 0x45, 0xec, 0xb2, 0xfc, 0xe9
]);
pub const SPEC_a0593378ad66: BindingSpec = BindingSpec::new(
  ID_a0593378ad66,
  BindingKind::Direct,
  ABI_a0593378ad66,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_a0593378ad66 {
  const SPEC: BindingSpec = SPEC_a0593378ad66;
}

pub struct Binding_d0b8b7165a7f;
pub const ID_d0b8b7165a7f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "GetSteamServerTime",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.GetSteamServerTime~System.UInt32"
);
pub const ABI_d0b8b7165a7f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0xda, 0x88, 0x6e, 0xe0, 0xd5, 0xef, 0x8b, 0x1f, 0x98, 0xa6, 0x07, 0xaa, 0xf4, 0x8c, 0x09, 0x92, 0xcc, 0xe0,
  0x5f, 0x1e, 0x48, 0x01, 0x1a, 0x38, 0x02, 0x82, 0x26, 0x09, 0x2f, 0x81, 0xa6
]);
pub const SPEC_d0b8b7165a7f: BindingSpec = BindingSpec::new(
  ID_d0b8b7165a7f,
  BindingKind::Direct,
  ABI_d0b8b7165a7f,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_d0b8b7165a7f {
  const SPEC: BindingSpec = SPEC_d0b8b7165a7f;
}

pub struct Binding_fdec2001971f;
pub const ID_fdec2001971f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "IsRunningOnSteamDeck",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.IsRunningOnSteamDeck~System.Boolean"
);
pub const ABI_fdec2001971f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb0, 0x9d, 0x9f, 0x0a, 0x7f, 0x26, 0xab, 0x38, 0xc0, 0x68, 0x27, 0xcf, 0xe6, 0x1e, 0x74, 0x61, 0x44, 0xad, 0x8e,
  0x61, 0x6f, 0xd1, 0xf8, 0x34, 0xa2, 0xd3, 0x51, 0x74, 0x46, 0x1e, 0xf4, 0x4b
]);
pub const SPEC_fdec2001971f: BindingSpec = BindingSpec::new(
  ID_fdec2001971f,
  BindingKind::Direct,
  ABI_fdec2001971f,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_fdec2001971f {
  const SPEC: BindingSpec = SPEC_fdec2001971f;
}

pub struct Binding_933cf445dcb4;
pub const ID_933cf445dcb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "ShowFloatingGamepadTextInput",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.ShowFloatingGamepadTextInput(System.Int32,System.Int32,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_933cf445dcb4: AbiContract = AbiContract::new(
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
  0xeb, 0xc6, 0x10, 0x3d, 0x6e, 0xb2, 0x62, 0xd6, 0x88, 0x13, 0x14, 0xcc, 0xd0, 0xb4, 0xf1, 0x14, 0xe1, 0xb9, 0xb0,
  0xd9, 0x2b, 0x73, 0x87, 0xcc, 0x3c, 0x38, 0x74, 0x07, 0xe5, 0x25, 0x25, 0xda
]);
pub const SPEC_933cf445dcb4: BindingSpec = BindingSpec::new(
  ID_933cf445dcb4,
  BindingKind::Direct,
  ABI_933cf445dcb4,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_933cf445dcb4 {
  const SPEC: BindingSpec = SPEC_933cf445dcb4;
}

pub struct Binding_f401bf5995da;
pub const ID_f401bf5995da: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamApi",
  "ShowGamepadTextInput",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamApi.ShowGamepadTextInput(System.Int32)~System.Boolean"
);
pub const ABI_f401bf5995da: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0xcc, 0x8a, 0x5c, 0x46, 0xc5, 0xd5, 0xca, 0x0b, 0x1a, 0x70, 0x89, 0xfe, 0x51, 0xc4, 0x8b, 0xf0, 0xf1, 0xdb,
  0xc4, 0xba, 0x15, 0xc7, 0x28, 0x45, 0xa8, 0x77, 0x1d, 0x9e, 0x26, 0xdd, 0x91
]);
pub const SPEC_f401bf5995da: BindingSpec = BindingSpec::new(
  ID_f401bf5995da,
  BindingKind::Direct,
  ABI_f401bf5995da,
  super::layouts_024::Layout_12b35a5209bc
);
impl Binding for Binding_f401bf5995da {
  const SPEC: BindingSpec = SPEC_f401bf5995da;
}

pub struct Binding_e85d17135f96;
pub const ID_e85d17135f96: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamCallbackBase",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase*"
);
pub const ABI_e85d17135f96: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0xdf, 0xd0, 0x89, 0xae, 0x1e, 0xc0, 0xf7, 0x2a, 0x3d, 0x67, 0x64, 0x19, 0x84, 0x4f, 0xd7, 0xbb, 0xdc, 0x61,
  0xd7, 0x65, 0x5e, 0x09, 0x6e, 0xf0, 0x5b, 0x2a, 0xd6, 0xff, 0x95, 0x88, 0x71
]);
pub const SPEC_e85d17135f96: BindingSpec = BindingSpec::new(
  ID_e85d17135f96,
  BindingKind::Virtual,
  ABI_e85d17135f96,
  super::layouts_024::Layout_21f6f3af8d49
);
impl Binding for Binding_e85d17135f96 {
  const SPEC: BindingSpec = SPEC_e85d17135f96;
}

pub struct Binding_6db5ce63e8ec;
pub const ID_6db5ce63e8ec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamCallbackBase",
  "GetSize",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase.GetSize~System.IntPtr"
);
pub const ABI_6db5ce63e8ec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x88, 0x43, 0xb8, 0x83, 0x10, 0x8c, 0xef, 0x84, 0xa3, 0xfb, 0x24, 0x00, 0xd1, 0xdf, 0xa4, 0x7a, 0xb8, 0x5d,
  0x04, 0x01, 0xb3, 0x76, 0xea, 0xfd, 0xcc, 0x6c, 0x2c, 0x60, 0xfd, 0x2d, 0x4b
]);
pub const SPEC_6db5ce63e8ec: BindingSpec = BindingSpec::new(
  ID_6db5ce63e8ec,
  BindingKind::Virtual,
  ABI_6db5ce63e8ec,
  super::layouts_024::Layout_21f6f3af8d49
);
impl Binding for Binding_6db5ce63e8ec {
  const SPEC: BindingSpec = SPEC_6db5ce63e8ec;
}

pub struct Binding_e7053c969a2b;
pub const ID_e7053c969a2b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamCallbackBase",
  "Run",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase.Run(System.Void*)"
);
pub const ABI_e7053c969a2b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x60, 0xb1, 0x9f, 0xda, 0xb9, 0xab, 0x7c, 0xe1, 0xd2, 0x53, 0x8a, 0x25, 0x0d, 0xe8, 0x59, 0xa3, 0x24, 0x1f,
  0x53, 0x5f, 0xa0, 0xac, 0x5d, 0x12, 0xa5, 0xd8, 0xb8, 0x90, 0xfd, 0x13, 0xc3
]);
pub const SPEC_e7053c969a2b: BindingSpec = BindingSpec::new(
  ID_e7053c969a2b,
  BindingKind::Virtual,
  ABI_e7053c969a2b,
  super::layouts_024::Layout_21f6f3af8d49
);
impl Binding for Binding_e7053c969a2b {
  const SPEC: BindingSpec = SPEC_e7053c969a2b;
}

pub struct Binding_444392e9cf3e;
pub const ID_444392e9cf3e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.SteamApi",
  "SteamCallbackBase",
  "RunExtended",
  "M:FFXIVClientStructs.FFXIV.Component.SteamApi.SteamCallbackBase.RunExtended(System.Void*,System.Boolean,System.Int64)"
);
pub const ABI_444392e9cf3e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0x3c, 0xce, 0xfc, 0xbb, 0x5e, 0xcb, 0xd3, 0x68, 0x54, 0x49, 0xbe, 0x7b, 0xb0, 0x4e, 0x36, 0x0c, 0x29, 0xfd,
  0x39, 0x65, 0xc0, 0x41, 0x15, 0xb6, 0xef, 0xae, 0xe5, 0xda, 0xd4, 0x26, 0xeb
]);
pub const SPEC_444392e9cf3e: BindingSpec = BindingSpec::new(
  ID_444392e9cf3e,
  BindingKind::Virtual,
  ABI_444392e9cf3e,
  super::layouts_024::Layout_21f6f3af8d49
);
impl Binding for Binding_444392e9cf3e {
  const SPEC: BindingSpec = SPEC_444392e9cf3e;
}

pub struct Binding_fcb667bc91dc;
pub const ID_fcb667bc91dc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "Noun",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Component.Text.Localize.Noun.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Component.Text.Localize.Noun*"
);
pub const ABI_fcb667bc91dc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0x9d, 0x62, 0xf3, 0xc2, 0xd9, 0x84, 0xf5, 0x64, 0xea, 0x68, 0x85, 0x08, 0x85, 0xcd, 0x4c, 0x54, 0x3b, 0xd8,
  0x27, 0xd0, 0x2a, 0x6f, 0x6f, 0x9a, 0x6d, 0x54, 0x1d, 0xf3, 0xae, 0xce, 0x74
]);
pub const SPEC_fcb667bc91dc: BindingSpec = BindingSpec::new(
  ID_fcb667bc91dc,
  BindingKind::Virtual,
  ABI_fcb667bc91dc,
  super::layouts_024::Layout_1b08c717cd7c
);
impl Binding for Binding_fcb667bc91dc {
  const SPEC: BindingSpec = SPEC_fcb667bc91dc;
}

pub struct Binding_b9e338c3506c;
pub const ID_b9e338c3506c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "Noun",
  "GetColumnOffset",
  "M:FFXIVClientStructs.FFXIV.Component.Text.Localize.Noun.GetColumnOffset(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Int32"
);
pub const ABI_b9e338c3506c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x87, 0x8a, 0x48, 0xbb, 0x57, 0x6f, 0x4e, 0xf0, 0x5c, 0x3a, 0x86, 0xe9, 0x4f, 0xc8, 0xde, 0x4e, 0x6c, 0xba,
  0xc4, 0x05, 0xd5, 0xd5, 0x53, 0xf7, 0x8e, 0xd5, 0xa9, 0x20, 0xe2, 0xdd, 0x96
]);
pub const SPEC_b9e338c3506c: BindingSpec = BindingSpec::new(
  ID_b9e338c3506c,
  BindingKind::Direct,
  ABI_b9e338c3506c,
  super::layouts_024::Layout_1b08c717cd7c
);
impl Binding for Binding_b9e338c3506c {
  const SPEC: BindingSpec = SPEC_b9e338c3506c;
}

pub struct Binding_bdad795339ca;
pub const ID_bdad795339ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "Noun",
  "Resolve",
  "M:FFXIVClientStructs.FFXIV.Component.Text.Localize.Noun.Resolve(FFXIVClientStructs.FFXIV.Component.Text.Localize.NounParams*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_bdad795339ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0x7a, 0xdf, 0x2c, 0x48, 0x16, 0xf5, 0x22, 0x60, 0xb1, 0x0f, 0x04, 0x8d, 0x53, 0x64, 0xb7, 0x4e, 0x0d, 0xa0,
  0x94, 0xbc, 0xea, 0xad, 0x06, 0xd5, 0xb5, 0x72, 0x2d, 0x97, 0x72, 0x6d, 0x62
]);
pub const SPEC_bdad795339ca: BindingSpec = BindingSpec::new(
  ID_bdad795339ca,
  BindingKind::Virtual,
  ABI_bdad795339ca,
  super::layouts_024::Layout_1b08c717cd7c
);
impl Binding for Binding_bdad795339ca {
  const SPEC: BindingSpec = SPEC_bdad795339ca;
}

pub struct Binding_46c9f8538817;
pub const ID_46c9f8538817: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "Localize",
  "ProcessNoun",
  "M:FFXIVClientStructs.FFXIV.Component.Text.Localize.ProcessNoun(FFXIVClientStructs.FFXIV.Component.Text.Localize.NounParams*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_46c9f8538817: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x7d, 0xb1, 0x97, 0x34, 0x10, 0x90, 0x94, 0x30, 0xa1, 0x34, 0x50, 0x34, 0xba, 0x76, 0x84, 0x1b, 0x74, 0xdb,
  0x3b, 0x77, 0xb9, 0xfa, 0x57, 0x44, 0x75, 0x13, 0x52, 0x61, 0x93, 0xfd, 0x85
]);
pub const SPEC_46c9f8538817: BindingSpec = BindingSpec::new(
  ID_46c9f8538817,
  BindingKind::Direct,
  ABI_46c9f8538817,
  super::layouts_024::Layout_3b2663277012
);
impl Binding for Binding_46c9f8538817 {
  const SPEC: BindingSpec = SPEC_46c9f8538817;
}

pub struct Binding_e061c7b55ead;
pub const ID_e061c7b55ead: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "MacroDecoder",
  "GetMacroTime",
  "M:FFXIVClientStructs.FFXIV.Component.Text.MacroDecoder.GetMacroTime~FFXIVClientStructs.STD.Tm*"
);
pub const ABI_e061c7b55ead: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0x62, 0x7f, 0xd9, 0xc0, 0xb6, 0x51, 0x5a, 0xf4, 0x97, 0x7d, 0x5a, 0x46, 0x98, 0x32, 0xc8, 0xd1, 0xe0, 0xd2,
  0xc9, 0xf1, 0x90, 0x05, 0x2e, 0xcf, 0xb9, 0x18, 0x63, 0x60, 0x91, 0xbc, 0x6e
]);
pub const SPEC_e061c7b55ead: BindingSpec = BindingSpec::new(
  ID_e061c7b55ead,
  BindingKind::Static,
  ABI_e061c7b55ead,
  super::layouts_024::Layout_acd5eb16fd6c
);
impl Binding for Binding_e061c7b55ead {
  const SPEC: BindingSpec = SPEC_e061c7b55ead;
}

pub struct Binding_7bd551529050;
pub const ID_7bd551529050: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "MacroEncoder",
  "EncodeParameter",
  "M:FFXIVClientStructs.FFXIV.Component.Text.MacroEncoder.EncodeParameter(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Byte,System.Int32*)~System.Int32"
);
pub const ABI_7bd551529050: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x83, 0xb0, 0x43, 0x45, 0xd4, 0x12, 0x51, 0x78, 0xfe, 0xbc, 0xd1, 0x3b, 0xd8, 0x09, 0x7f, 0x94, 0x56, 0xb8,
  0x6d, 0x7f, 0x81, 0xe0, 0x5a, 0x69, 0x82, 0x4f, 0xe7, 0x3b, 0xe1, 0xec, 0xb6
]);
pub const SPEC_7bd551529050: BindingSpec = BindingSpec::new(
  ID_7bd551529050,
  BindingKind::Direct,
  ABI_7bd551529050,
  super::layouts_024::Layout_29b26747f553
);
impl Binding for Binding_7bd551529050 {
  const SPEC: BindingSpec = SPEC_7bd551529050;
}

pub struct Binding_abca9d271be8;
pub const ID_abca9d271be8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "ExecNonMacroFunc",
  "ProcessString",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextChecker.ExecNonMacroFunc.ProcessString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_abca9d271be8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x9c, 0xca, 0xbe, 0x3c, 0xe5, 0xce, 0x00, 0x0e, 0xad, 0xd6, 0xb8, 0x51, 0xc5, 0xb2, 0x7c, 0xea, 0x03, 0x27,
  0xe9, 0x19, 0x62, 0xab, 0xcf, 0x23, 0xc4, 0xc5, 0x01, 0xf7, 0xba, 0x0d, 0xe4
]);
pub const SPEC_abca9d271be8: BindingSpec = BindingSpec::new(
  ID_abca9d271be8,
  BindingKind::Virtual,
  ABI_abca9d271be8,
  super::layouts_024::Layout_b66c720d2b96
);
impl Binding for Binding_abca9d271be8 {
  const SPEC: BindingSpec = SPEC_abca9d271be8;
}

pub struct Binding_7c5378c0c433;
pub const ID_7c5378c0c433: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "TextModule",
  "FormatSheetValue",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextModule.FormatSheetValue(FFXIVClientStructs.FFXIV.Common.Component.Excel.ExcelSheet*,System.Int32,System.Int32,FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Component.Text.TextParameter}*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Boolean)~System.Int32"
);
pub const ABI_7c5378c0c433: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x99, 0xeb, 0x1e, 0x2b, 0x23, 0x6f, 0x56, 0x30, 0x21, 0x00, 0x0a, 0xe0, 0x90, 0xe7, 0x73, 0xcf, 0xf2, 0x2e,
  0x21, 0xe9, 0x12, 0xe0, 0x2b, 0x33, 0xb7, 0x38, 0xe0, 0x3b, 0x84, 0x50, 0x84
]);
pub const SPEC_7c5378c0c433: BindingSpec = BindingSpec::new(
  ID_7c5378c0c433,
  BindingKind::Virtual,
  ABI_7c5378c0c433,
  super::layouts_024::Layout_86406c9dd907
);
impl Binding for Binding_7c5378c0c433 {
  const SPEC: BindingSpec = SPEC_7c5378c0c433;
}

pub struct Binding_2f24205a907a;
pub const ID_2f24205a907a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "TextModuleInterface",
  "EncodeString",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.EncodeString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_2f24205a907a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x51, 0x78, 0x71, 0x22, 0x4b, 0x3e, 0xef, 0xdb, 0x94, 0xe9, 0x3a, 0x28, 0xf9, 0x14, 0x50, 0x1b, 0x2c, 0x4e,
  0xde, 0x1b, 0x83, 0x2d, 0x58, 0xe5, 0x7f, 0x03, 0x64, 0xa4, 0x61, 0x56, 0x41
]);
pub const SPEC_2f24205a907a: BindingSpec = BindingSpec::new(
  ID_2f24205a907a,
  BindingKind::Virtual,
  ABI_2f24205a907a,
  super::layouts_024::Layout_a0d26a5eac40
);
impl Binding for Binding_2f24205a907a {
  const SPEC: BindingSpec = SPEC_2f24205a907a;
}

pub struct Binding_5e0e947d6d13;
pub const ID_5e0e947d6d13: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.Text",
  "TextModuleInterface",
  "FormatUtf8String",
  "M:FFXIVClientStructs.FFXIV.Component.Text.TextModuleInterface.FormatUtf8String(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.STD.StdDeque{FFXIVClientStructs.FFXIV.Component.Text.TextParameter}*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)~System.Boolean"
);
pub const ABI_5e0e947d6d13: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x50, 0xbd, 0xe8, 0x31, 0x7e, 0xd8, 0xa4, 0x2a, 0x2c, 0x56, 0x9a, 0x89, 0xa9, 0x24, 0x40, 0xce, 0x7e, 0x91,
  0xc9, 0x2b, 0x65, 0x90, 0x94, 0xf6, 0xe3, 0xea, 0x62, 0xb4, 0x6b, 0x70, 0xb9
]);
pub const SPEC_5e0e947d6d13: BindingSpec = BindingSpec::new(
  ID_5e0e947d6d13,
  BindingKind::Virtual,
  ABI_5e0e947d6d13,
  super::layouts_024::Layout_a0d26a5eac40
);
impl Binding for Binding_5e0e947d6d13 {
  const SPEC: BindingSpec = SPEC_5e0e947d6d13;
}
