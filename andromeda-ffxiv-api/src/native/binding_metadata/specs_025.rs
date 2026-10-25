#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_893b4d44e76c;
pub const ID_893b4d44e76c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface*"
);
pub const ABI_893b4d44e76c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x42, 0x62, 0x01, 0xc3, 0x37, 0xb7, 0x9e, 0x28, 0x32, 0xd1, 0x3b, 0x75, 0x2f, 0x16, 0x8c, 0x29, 0x2f, 0x98, 0x91,
  0xe2, 0x91, 0xb2, 0x06, 0x81, 0x6a, 0xc7, 0x51, 0x9e, 0x2c, 0x38, 0xbe, 0x3e
]);
pub const SPEC_893b4d44e76c: BindingSpec = BindingSpec::new(
  ID_893b4d44e76c,
  BindingKind::Virtual,
  ABI_893b4d44e76c,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_893b4d44e76c {
  const SPEC: BindingSpec = SPEC_893b4d44e76c;
}

pub struct Binding_72dbc5015c08;
pub const ID_72dbc5015c08: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "GetActiveDeviceIndex",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.GetActiveDeviceIndex~System.Int32"
);
pub const ABI_72dbc5015c08: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x21, 0x08, 0xed, 0x2b, 0x8d, 0x3d, 0x29, 0xc2, 0x11, 0x76, 0xd0, 0x7d, 0x22, 0xf1, 0x2b, 0x79, 0xe5, 0x4f, 0x27,
  0xee, 0x35, 0x1e, 0xa8, 0x8e, 0xec, 0x1f, 0xa3, 0x1b, 0xe0, 0xd2, 0x61, 0xb7
]);
pub const SPEC_72dbc5015c08: BindingSpec = BindingSpec::new(
  ID_72dbc5015c08,
  BindingKind::Virtual,
  ABI_72dbc5015c08,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_72dbc5015c08 {
  const SPEC: BindingSpec = SPEC_72dbc5015c08;
}

pub struct Binding_497be0758486;
pub const ID_497be0758486: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.GetData~FFXIVClientStructs.FFXIV.Client.System.Input.GamepadInputData*"
);
pub const ABI_497be0758486: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x12, 0x89, 0x14, 0xbd, 0x47, 0xa9, 0xd7, 0xe7, 0x24, 0x05, 0xde, 0xc7, 0xe1, 0x33, 0x2f, 0xda, 0xf1, 0xb4, 0x4a,
  0x12, 0x2c, 0xa7, 0x15, 0xf8, 0x82, 0xf9, 0xf8, 0xca, 0x1c, 0x2e, 0x71, 0xf7
]);
pub const SPEC_497be0758486: BindingSpec = BindingSpec::new(
  ID_497be0758486,
  BindingKind::Virtual,
  ABI_497be0758486,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_497be0758486 {
  const SPEC: BindingSpec = SPEC_497be0758486;
}

pub struct Binding_ef5547dee4b9;
pub const ID_ef5547dee4b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "GetNumberOfDevices",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.GetNumberOfDevices~System.Int32"
);
pub const ABI_ef5547dee4b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x62, 0x6f, 0x72, 0x7d, 0x3d, 0x2b, 0x2d, 0x67, 0x85, 0xff, 0x1d, 0x97, 0xcf, 0xe2, 0xc4, 0x84, 0x2b, 0x00, 0x7f,
  0x22, 0x14, 0xcf, 0xb2, 0x96, 0x6e, 0x89, 0xc8, 0xf1, 0x74, 0xe7, 0x22, 0x2b
]);
pub const SPEC_ef5547dee4b9: BindingSpec = BindingSpec::new(
  ID_ef5547dee4b9,
  BindingKind::Virtual,
  ABI_ef5547dee4b9,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_ef5547dee4b9 {
  const SPEC: BindingSpec = SPEC_ef5547dee4b9;
}

pub struct Binding_1f99adc9577d;
pub const ID_1f99adc9577d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "GetPovInputDisabled",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.GetPovInputDisabled~System.Boolean"
);
pub const ABI_1f99adc9577d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0x78, 0x22, 0x04, 0x67, 0x25, 0x15, 0x00, 0xe8, 0x4a, 0xd0, 0x61, 0x98, 0xac, 0x24, 0x95, 0xfc, 0x96, 0xa4,
  0xea, 0xc5, 0xa9, 0x91, 0x90, 0xb1, 0x54, 0x23, 0x53, 0xbe, 0x76, 0x48, 0xf4
]);
pub const SPEC_1f99adc9577d: BindingSpec = BindingSpec::new(
  ID_1f99adc9577d,
  BindingKind::Virtual,
  ABI_1f99adc9577d,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_1f99adc9577d {
  const SPEC: BindingSpec = SPEC_1f99adc9577d;
}

pub struct Binding_af6b8c2a4f16;
pub const ID_af6b8c2a4f16: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.Initialize(FFXIVClientStructs.FFXIV.Client.System.Configuration.SystemConfig*,System.Boolean)~System.Boolean"
);
pub const ABI_af6b8c2a4f16: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xca, 0x8f, 0xe3, 0x3d, 0x08, 0x2e, 0x55, 0xfd, 0xdd, 0x4f, 0x9b, 0xda, 0xa6, 0x87, 0xef, 0x74, 0x12, 0x15,
  0x3c, 0xa9, 0x91, 0x5c, 0x93, 0xec, 0x33, 0x28, 0x55, 0x0f, 0xd1, 0x62, 0xe8
]);
pub const SPEC_af6b8c2a4f16: BindingSpec = BindingSpec::new(
  ID_af6b8c2a4f16,
  BindingKind::Virtual,
  ABI_af6b8c2a4f16,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_af6b8c2a4f16 {
  const SPEC: BindingSpec = SPEC_af6b8c2a4f16;
}

pub struct Binding_39fe0ac76daa;
pub const ID_39fe0ac76daa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "IsDualSense",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.IsDualSense~System.Boolean"
);
pub const ABI_39fe0ac76daa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x4a, 0xf0, 0xfa, 0x9d, 0x4f, 0xd1, 0x7e, 0x50, 0xcb, 0xb1, 0xc9, 0x81, 0x5b, 0xe7, 0x36, 0x4d, 0xd3, 0xe4,
  0x3e, 0xea, 0x3a, 0x5f, 0x9d, 0x5f, 0xc3, 0xcc, 0xb3, 0xfb, 0x4c, 0xc1, 0x40
]);
pub const SPEC_39fe0ac76daa: BindingSpec = BindingSpec::new(
  ID_39fe0ac76daa,
  BindingKind::Virtual,
  ABI_39fe0ac76daa,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_39fe0ac76daa {
  const SPEC: BindingSpec = SPEC_39fe0ac76daa;
}

pub struct Binding_3504156251d1;
pub const ID_3504156251d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "IsDualShock4",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.IsDualShock4~System.Boolean"
);
pub const ABI_3504156251d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x53, 0x41, 0x4d, 0xad, 0xa7, 0x2f, 0x71, 0xa9, 0x1c, 0xf1, 0xb3, 0x62, 0x8c, 0xe2, 0xe5, 0x3c, 0x43, 0x21,
  0x52, 0x29, 0xe9, 0xc0, 0x57, 0xf7, 0x32, 0xca, 0x3d, 0x14, 0x1b, 0x98, 0x83
]);
pub const SPEC_3504156251d1: BindingSpec = BindingSpec::new(
  ID_3504156251d1,
  BindingKind::Virtual,
  ABI_3504156251d1,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_3504156251d1 {
  const SPEC: BindingSpec = SPEC_3504156251d1;
}

pub struct Binding_861aa7d9419b;
pub const ID_861aa7d9419b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "LoadInputMapping",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.LoadInputMapping"
);
pub const ABI_861aa7d9419b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x7e, 0xa7, 0x2a, 0x00, 0x6e, 0xdb, 0x54, 0x30, 0xf3, 0x6b, 0xe8, 0x90, 0x95, 0xe8, 0x4c, 0x03, 0xd3, 0x00,
  0x50, 0x1f, 0x1c, 0x67, 0xf4, 0x64, 0xb5, 0xf6, 0x18, 0x17, 0xf2, 0xbf, 0x6b
]);
pub const SPEC_861aa7d9419b: BindingSpec = BindingSpec::new(
  ID_861aa7d9419b,
  BindingKind::Virtual,
  ABI_861aa7d9419b,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_861aa7d9419b {
  const SPEC: BindingSpec = SPEC_861aa7d9419b;
}

pub struct Binding_9a1e3529cfb5;
pub const ID_9a1e3529cfb5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "Poll",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.Poll~System.IntPtr"
);
pub const ABI_9a1e3529cfb5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x6f, 0xed, 0x8c, 0xc9, 0xc6, 0xe8, 0x61, 0xe2, 0xec, 0x18, 0xeb, 0x87, 0x59, 0x89, 0x5f, 0x50, 0x35, 0x94,
  0xaf, 0x38, 0x09, 0xf1, 0x6d, 0x1a, 0xac, 0x30, 0x16, 0x31, 0x14, 0x92, 0xbc
]);
pub const SPEC_9a1e3529cfb5: BindingSpec = BindingSpec::new(
  ID_9a1e3529cfb5,
  BindingKind::Virtual,
  ABI_9a1e3529cfb5,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_9a1e3529cfb5 {
  const SPEC: BindingSpec = SPEC_9a1e3529cfb5;
}

pub struct Binding_86c1f844864a;
pub const ID_86c1f844864a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "ResetInputMapping",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.ResetInputMapping"
);
pub const ABI_86c1f844864a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xb7, 0x12, 0x2b, 0x53, 0x49, 0x65, 0x40, 0x6e, 0x79, 0xbe, 0x65, 0xf9, 0x49, 0x37, 0xd4, 0x88, 0xd4, 0xad,
  0x05, 0x6f, 0x83, 0x9e, 0x2e, 0xc2, 0xe6, 0x3c, 0xb9, 0x8d, 0x70, 0xde, 0xc8
]);
pub const SPEC_86c1f844864a: BindingSpec = BindingSpec::new(
  ID_86c1f844864a,
  BindingKind::Virtual,
  ABI_86c1f844864a,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_86c1f844864a {
  const SPEC: BindingSpec = SPEC_86c1f844864a;
}

pub struct Binding_b783cdc166b3;
pub const ID_b783cdc166b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "SetActiveDevice",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.SetActiveDevice(System.Int32)"
);
pub const ABI_b783cdc166b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xe2, 0x4a, 0x3d, 0x05, 0x56, 0x61, 0x1a, 0x47, 0xaf, 0xc2, 0x53, 0x70, 0xba, 0x1c, 0x48, 0xab, 0xb9, 0x7c,
  0x74, 0x1d, 0x2f, 0x75, 0xa8, 0x5a, 0xcf, 0x09, 0xb7, 0x66, 0xe9, 0x5d, 0x8d
]);
pub const SPEC_b783cdc166b3: BindingSpec = BindingSpec::new(
  ID_b783cdc166b3,
  BindingKind::Virtual,
  ABI_b783cdc166b3,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_b783cdc166b3 {
  const SPEC: BindingSpec = SPEC_b783cdc166b3;
}

pub struct Binding_8022079d38c1;
pub const ID_8022079d38c1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "SetPovInputDisabled",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.SetPovInputDisabled(System.Boolean)"
);
pub const ABI_8022079d38c1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5b, 0xc8, 0x9e, 0xba, 0x17, 0xd9, 0x4c, 0xb2, 0x22, 0xf4, 0xa8, 0x77, 0x2c, 0xc2, 0x5c, 0xad, 0xfd, 0x1b, 0x60,
  0xeb, 0xf9, 0xd1, 0x34, 0xae, 0x74, 0x29, 0x16, 0x88, 0x70, 0x93, 0xe9, 0xf8
]);
pub const SPEC_8022079d38c1: BindingSpec = BindingSpec::new(
  ID_8022079d38c1,
  BindingKind::Virtual,
  ABI_8022079d38c1,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_8022079d38c1 {
  const SPEC: BindingSpec = SPEC_8022079d38c1;
}

pub struct Binding_ca1a12a559e6;
pub const ID_ca1a12a559e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "SetVibration",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.SetVibration(System.Int32,System.Int32)"
);
pub const ABI_ca1a12a559e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x4c, 0xb6, 0xf8, 0xbf, 0xe4, 0x70, 0xe4, 0x2b, 0xfc, 0xce, 0xd1, 0x18, 0xc3, 0x71, 0xca, 0xab, 0x9f, 0x2c,
  0x8d, 0xcb, 0x18, 0xe5, 0x27, 0x11, 0xb7, 0xc9, 0x69, 0x2e, 0xfd, 0x7c, 0x44
]);
pub const SPEC_ca1a12a559e6: BindingSpec = BindingSpec::new(
  ID_ca1a12a559e6,
  BindingKind::Virtual,
  ABI_ca1a12a559e6,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_ca1a12a559e6 {
  const SPEC: BindingSpec = SPEC_ca1a12a559e6;
}

pub struct Binding_ea2f719ab130;
pub const ID_ea2f719ab130: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.Update"
);
pub const ABI_ea2f719ab130: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x88, 0xa4, 0xec, 0x81, 0x3b, 0x93, 0xfa, 0xed, 0xf3, 0x3a, 0xcb, 0x1a, 0xd5, 0xa2, 0x95, 0xb5, 0xbe, 0xba,
  0x29, 0x73, 0xd2, 0x3f, 0xaf, 0x06, 0x76, 0x35, 0x16, 0xd1, 0xe3, 0x51, 0xd5
]);
pub const SPEC_ea2f719ab130: BindingSpec = BindingSpec::new(
  ID_ea2f719ab130,
  BindingKind::Virtual,
  ABI_ea2f719ab130,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_ea2f719ab130 {
  const SPEC: BindingSpec = SPEC_ea2f719ab130;
}

pub struct Binding_0e74841ae27c;
pub const ID_0e74841ae27c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "CloseSoftKeyboard",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.CloseSoftKeyboard"
);
pub const ABI_0e74841ae27c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaf, 0x32, 0x9f, 0x03, 0xa2, 0x73, 0xf6, 0x22, 0x2a, 0x6e, 0x13, 0x20, 0xad, 0xff, 0x47, 0x24, 0x08, 0x76, 0x15,
  0x47, 0xd6, 0x2e, 0x12, 0x46, 0x71, 0xcf, 0x20, 0x64, 0xf0, 0x57, 0xff, 0xbe
]);
pub const SPEC_0e74841ae27c: BindingSpec = BindingSpec::new(
  ID_0e74841ae27c,
  BindingKind::Virtual,
  ABI_0e74841ae27c,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_0e74841ae27c {
  const SPEC: BindingSpec = SPEC_0e74841ae27c;
}

pub struct Binding_ab7e6efdd70f;
pub const ID_ab7e6efdd70f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "Disable",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.Disable"
);
pub const ABI_ab7e6efdd70f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0xb1, 0x4a, 0x89, 0x58, 0xfa, 0xe0, 0x09, 0xcd, 0x79, 0xbb, 0x0a, 0x00, 0x1e, 0xbd, 0x7c, 0x3e, 0x38, 0xc6,
  0x93, 0x3d, 0xa7, 0x09, 0xe7, 0xe5, 0x33, 0x18, 0x7f, 0x9c, 0x9e, 0xcb, 0xe1
]);
pub const SPEC_ab7e6efdd70f: BindingSpec = BindingSpec::new(
  ID_ab7e6efdd70f,
  BindingKind::Virtual,
  ABI_ab7e6efdd70f,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_ab7e6efdd70f {
  const SPEC: BindingSpec = SPEC_ab7e6efdd70f;
}

pub struct Binding_d211903afab8;
pub const ID_d211903afab8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface*"
);
pub const ABI_d211903afab8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0xe2, 0x38, 0xdb, 0x38, 0xfb, 0x21, 0x81, 0xed, 0xd2, 0xdb, 0x94, 0xfb, 0x46, 0x1b, 0x66, 0xac, 0x3e, 0x7c,
  0xec, 0x53, 0xd8, 0x7b, 0xe1, 0x64, 0xca, 0x85, 0xf3, 0x78, 0xbe, 0xeb, 0x14
]);
pub const SPEC_d211903afab8: BindingSpec = BindingSpec::new(
  ID_d211903afab8,
  BindingKind::Virtual,
  ABI_d211903afab8,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_d211903afab8 {
  const SPEC: BindingSpec = SPEC_d211903afab8;
}

pub struct Binding_735ac2723f53;
pub const ID_735ac2723f53: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "DumpInput",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.DumpInput"
);
pub const ABI_735ac2723f53: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x12, 0xa1, 0x9a, 0x6b, 0xe3, 0xbd, 0xa6, 0x61, 0xe2, 0xaa, 0x91, 0xad, 0x8b, 0x27, 0x27, 0x19, 0x30, 0xcb,
  0x2f, 0x49, 0xb8, 0xd4, 0xe0, 0x73, 0x02, 0x8b, 0x17, 0x13, 0x59, 0x64, 0xca
]);
pub const SPEC_735ac2723f53: BindingSpec = BindingSpec::new(
  ID_735ac2723f53,
  BindingKind::Virtual,
  ABI_735ac2723f53,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_735ac2723f53 {
  const SPEC: BindingSpec = SPEC_735ac2723f53;
}

pub struct Binding_685cf16a65ae;
pub const ID_685cf16a65ae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "Enable",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.Enable~System.Boolean"
);
pub const ABI_685cf16a65ae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x4e, 0x74, 0x9e, 0x98, 0xa1, 0x7a, 0xd4, 0x59, 0x6b, 0x3e, 0x89, 0x47, 0x17, 0x0a, 0x8c, 0xb9, 0xc7, 0x0f,
  0xdb, 0x2a, 0x64, 0x26, 0xd0, 0x97, 0x76, 0xae, 0xd0, 0xe1, 0x59, 0x5b, 0xba
]);
pub const SPEC_685cf16a65ae: BindingSpec = BindingSpec::new(
  ID_685cf16a65ae,
  BindingKind::Virtual,
  ABI_685cf16a65ae,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_685cf16a65ae {
  const SPEC: BindingSpec = SPEC_685cf16a65ae;
}

pub struct Binding_ed47399a2268;
pub const ID_ed47399a2268: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "IsEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.IsEnabled~System.Boolean"
);
pub const ABI_ed47399a2268: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x97, 0x1c, 0x8b, 0x78, 0x07, 0xde, 0x6a, 0x51, 0x7b, 0x8f, 0x7e, 0x93, 0x90, 0x76, 0x16, 0x26, 0x03, 0x46,
  0xba, 0xf4, 0x66, 0x0b, 0x05, 0x89, 0x36, 0xce, 0x10, 0x44, 0xb2, 0x6a, 0x5e
]);
pub const SPEC_ed47399a2268: BindingSpec = BindingSpec::new(
  ID_ed47399a2268,
  BindingKind::Virtual,
  ABI_ed47399a2268,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_ed47399a2268 {
  const SPEC: BindingSpec = SPEC_ed47399a2268;
}

pub struct Binding_78fa63572198;
pub const ID_78fa63572198: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "IsSoftKeyboardOpen",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.IsSoftKeyboardOpen~System.Boolean"
);
pub const ABI_78fa63572198: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0xad, 0x56, 0xce, 0x42, 0xdc, 0x88, 0x06, 0x8c, 0xa4, 0x38, 0xa2, 0x1c, 0x65, 0x67, 0x1a, 0xe4, 0x17, 0xd4,
  0xb2, 0x90, 0x35, 0x2a, 0x6d, 0x3a, 0xdd, 0x26, 0x11, 0x12, 0x50, 0x01, 0x82
]);
pub const SPEC_78fa63572198: BindingSpec = BindingSpec::new(
  ID_78fa63572198,
  BindingKind::Virtual,
  ABI_78fa63572198,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_78fa63572198 {
  const SPEC: BindingSpec = SPEC_78fa63572198;
}

pub struct Binding_885d4cff63bd;
pub const ID_885d4cff63bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardDeviceInterface",
  "OpenSoftKeyboard",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.OpenSoftKeyboard(FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface*)~System.Boolean"
);
pub const ABI_885d4cff63bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x28, 0x38, 0xde, 0xa4, 0x5b, 0x35, 0x7b, 0x39, 0xbb, 0x82, 0x49, 0x47, 0x4d, 0x2f, 0x3f, 0x1b, 0x68, 0xf5,
  0x49, 0x16, 0x53, 0x15, 0x39, 0x0d, 0x8f, 0xdc, 0x58, 0xcf, 0x2b, 0x5c, 0x72
]);
pub const SPEC_885d4cff63bd: BindingSpec = BindingSpec::new(
  ID_885d4cff63bd,
  BindingKind::Virtual,
  ABI_885d4cff63bd,
  super::layouts_011::Layout_09b89d7bf0e3
);
impl Binding for Binding_885d4cff63bd {
  const SPEC: BindingSpec = SPEC_885d4cff63bd;
}

pub struct Binding_7297a43f3e48;
pub const ID_7297a43f3e48: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardInputInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface*"
);
pub const ABI_7297a43f3e48: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x31, 0xf6, 0xd3, 0xac, 0x90, 0x8a, 0xfe, 0x15, 0x8e, 0x92, 0x9c, 0x65, 0x0f, 0x81, 0x67, 0xe2, 0x2d, 0xbe,
  0xad, 0x70, 0x4e, 0x77, 0x4c, 0xa8, 0x8e, 0x9a, 0xc0, 0x73, 0x68, 0x8e, 0xfd
]);
pub const SPEC_7297a43f3e48: BindingSpec = BindingSpec::new(
  ID_7297a43f3e48,
  BindingKind::Virtual,
  ABI_7297a43f3e48,
  super::layouts_011::Layout_134f750880de
);
impl Binding for Binding_7297a43f3e48 {
  const SPEC: BindingSpec = SPEC_7297a43f3e48;
}

pub struct Binding_caee2ac16b9c;
pub const ID_caee2ac16b9c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardInputInterface",
  "GetInputMaxLength",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface.GetInputMaxLength~System.UInt32"
);
pub const ABI_caee2ac16b9c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xf2, 0xad, 0x0b, 0xd6, 0xbf, 0xdc, 0x82, 0x61, 0x46, 0xfa, 0x44, 0xb1, 0xe9, 0x40, 0xa4, 0x4b, 0xa8, 0xe7,
  0xdb, 0x1a, 0x7c, 0xcc, 0x14, 0x1d, 0x44, 0xb2, 0x76, 0xcc, 0x16, 0x2d, 0xfa
]);
pub const SPEC_caee2ac16b9c: BindingSpec = BindingSpec::new(
  ID_caee2ac16b9c,
  BindingKind::Virtual,
  ABI_caee2ac16b9c,
  super::layouts_011::Layout_134f750880de
);
impl Binding for Binding_caee2ac16b9c {
  const SPEC: BindingSpec = SPEC_caee2ac16b9c;
}

pub struct Binding_2af2d2ec78ff;
pub const ID_2af2d2ec78ff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "SoftKeyboardInputInterface",
  "WriteString",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.SoftKeyboardDeviceInterface.SoftKeyboardInputInterface.WriteString(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_2af2d2ec78ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x6f, 0x36, 0xd6, 0xed, 0x37, 0x66, 0x59, 0x49, 0x76, 0xce, 0xda, 0x74, 0x8f, 0x2d, 0xb9, 0x8f, 0x25, 0x27,
  0xa8, 0xe4, 0x16, 0x48, 0x37, 0x48, 0xa5, 0x33, 0x66, 0x41, 0x61, 0x65, 0xeb
]);
pub const SPEC_2af2d2ec78ff: BindingSpec = BindingSpec::new(
  ID_2af2d2ec78ff,
  BindingKind::Virtual,
  ABI_2af2d2ec78ff,
  super::layouts_011::Layout_134f750880de
);
impl Binding for Binding_2af2d2ec78ff {
  const SPEC: BindingSpec = SPEC_2af2d2ec78ff;
}

pub struct Binding_a366c3f13b29;
pub const ID_a366c3f13b29: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemoryModule",
  "AlignedMalloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule.AlignedMalloc(FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*,System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_a366c3f13b29: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0xf6, 0x26, 0xad, 0x0b, 0x13, 0x4d, 0x0e, 0x28, 0xe3, 0xba, 0x01, 0x36, 0xe6, 0x82, 0x19, 0xab, 0x64, 0x4b,
  0xff, 0x93, 0x29, 0x1b, 0x11, 0xba, 0x9b, 0xe6, 0xe2, 0xbb, 0x0e, 0x0c, 0xae
]);
pub const SPEC_a366c3f13b29: BindingSpec = BindingSpec::new(
  ID_a366c3f13b29,
  BindingKind::Virtual,
  ABI_a366c3f13b29,
  super::layouts_011::Layout_75a14dba0854
);
impl Binding for Binding_a366c3f13b29 {
  const SPEC: BindingSpec = SPEC_a366c3f13b29;
}

pub struct Binding_2895880c35a2;
pub const ID_2895880c35a2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemoryModule",
  "AlignedMalloc2",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule.AlignedMalloc2(FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*,System.UInt64,System.UInt64,System.Byte)~System.Void*"
);
pub const ABI_2895880c35a2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0xc4, 0x6f, 0x83, 0xcf, 0x4c, 0xd0, 0x63, 0xd8, 0xa7, 0xc5, 0x34, 0xe6, 0xf5, 0xfd, 0xa1, 0xcb, 0xcf, 0xb6,
  0x47, 0xa6, 0x78, 0x1e, 0x78, 0xb3, 0x4a, 0xe1, 0xfa, 0x87, 0x2c, 0x56, 0x79
]);
pub const SPEC_2895880c35a2: BindingSpec = BindingSpec::new(
  ID_2895880c35a2,
  BindingKind::Virtual,
  ABI_2895880c35a2,
  super::layouts_011::Layout_75a14dba0854
);
impl Binding for Binding_2895880c35a2 {
  const SPEC: BindingSpec = SPEC_2895880c35a2;
}

pub struct Binding_38491c00e540;
pub const ID_38491c00e540: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemoryModule",
  "AlignedRealloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule.AlignedRealloc(System.Void*,System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_38491c00e540: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0xc3, 0x64, 0x98, 0x90, 0xbe, 0xb0, 0xdb, 0xf8, 0xee, 0xc3, 0xa1, 0x67, 0x5d, 0xb3, 0xc9, 0x8f, 0x5f, 0x54,
  0xc0, 0x33, 0x2e, 0x5c, 0x29, 0xad, 0x00, 0xf3, 0x67, 0xe4, 0x42, 0x11, 0x15
]);
pub const SPEC_38491c00e540: BindingSpec = BindingSpec::new(
  ID_38491c00e540,
  BindingKind::Virtual,
  ABI_38491c00e540,
  super::layouts_011::Layout_75a14dba0854
);
impl Binding for Binding_38491c00e540 {
  const SPEC: BindingSpec = SPEC_38491c00e540;
}

pub struct Binding_952dab9eeb29;
pub const ID_952dab9eeb29: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemoryModule",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule*"
);
pub const ABI_952dab9eeb29: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0xe4, 0x88, 0x9e, 0x27, 0xde, 0x57, 0xfa, 0xb3, 0x39, 0xa5, 0xed, 0xf0, 0x88, 0xe8, 0xa6, 0x01, 0x5b, 0x4d,
  0xbd, 0x04, 0x75, 0x4a, 0xd7, 0x74, 0x82, 0x6f, 0x11, 0x61, 0x1b, 0x10, 0xb3
]);
pub const SPEC_952dab9eeb29: BindingSpec = BindingSpec::new(
  ID_952dab9eeb29,
  BindingKind::Virtual,
  ABI_952dab9eeb29,
  super::layouts_011::Layout_75a14dba0854
);
impl Binding for Binding_952dab9eeb29 {
  const SPEC: BindingSpec = SPEC_952dab9eeb29;
}

pub struct Binding_f643ed3d863f;
pub const ID_f643ed3d863f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemoryModule",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule.Free(System.Void*)"
);
pub const ABI_f643ed3d863f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xdd, 0xa2, 0x63, 0xda, 0x3a, 0x9b, 0x44, 0x2f, 0x1c, 0x19, 0x9a, 0x54, 0xcd, 0xf3, 0xb9, 0x02, 0xa7, 0xf0,
  0x85, 0x49, 0x36, 0x1d, 0x93, 0xaf, 0x74, 0x0b, 0xe3, 0x73, 0xf1, 0xde, 0x77
]);
pub const SPEC_f643ed3d863f: BindingSpec = BindingSpec::new(
  ID_f643ed3d863f,
  BindingKind::Virtual,
  ABI_f643ed3d863f,
  super::layouts_011::Layout_75a14dba0854
);
impl Binding for Binding_f643ed3d863f {
  const SPEC: BindingSpec = SPEC_f643ed3d863f;
}

pub struct Binding_ff9ad04a351b;
pub const ID_ff9ad04a351b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "AlignedFree",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.AlignedFree(System.Void*)"
);
pub const ABI_ff9ad04a351b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0x4a, 0xe7, 0xd3, 0x73, 0xcb, 0x83, 0x4e, 0xfa, 0x8f, 0x3d, 0x29, 0x8c, 0x02, 0x5f, 0x22, 0x59, 0x24, 0x9b,
  0x9f, 0xfc, 0xdb, 0xc9, 0x4f, 0x1b, 0x88, 0xdf, 0x4d, 0xd7, 0x58, 0xa9, 0x98
]);
pub const SPEC_ff9ad04a351b: BindingSpec = BindingSpec::new(
  ID_ff9ad04a351b,
  BindingKind::Virtual,
  ABI_ff9ad04a351b,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_ff9ad04a351b {
  const SPEC: BindingSpec = SPEC_ff9ad04a351b;
}

pub struct Binding_89d22f02ac14;
pub const ID_89d22f02ac14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "AlignedMalloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.AlignedMalloc(System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_89d22f02ac14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xe6, 0x22, 0xdf, 0x21, 0xc5, 0x0f, 0xa0, 0x9b, 0xef, 0xa4, 0x70, 0x1e, 0xdc, 0x88, 0xae, 0x4a, 0x3b, 0x27,
  0x1e, 0xb6, 0x4d, 0xe0, 0x08, 0x0a, 0xab, 0x75, 0x92, 0xb7, 0x4c, 0x66, 0x24
]);
pub const SPEC_89d22f02ac14: BindingSpec = BindingSpec::new(
  ID_89d22f02ac14,
  BindingKind::Virtual,
  ABI_89d22f02ac14,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_89d22f02ac14 {
  const SPEC: BindingSpec = SPEC_89d22f02ac14;
}

pub struct Binding_99f97fb6db74;
pub const ID_99f97fb6db74: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "AlignedRealloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.AlignedRealloc(System.Void*,System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_99f97fb6db74: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x92, 0xad, 0xaa, 0x39, 0x90, 0x58, 0x23, 0x97, 0x15, 0x8e, 0x7b, 0xb4, 0xa6, 0x20, 0x79, 0x5e, 0xd8, 0x6d,
  0x26, 0xd7, 0x9c, 0x4b, 0x00, 0xaa, 0xc8, 0x44, 0xae, 0x5e, 0x00, 0xcb, 0x90
]);
pub const SPEC_99f97fb6db74: BindingSpec = BindingSpec::new(
  ID_99f97fb6db74,
  BindingKind::Virtual,
  ABI_99f97fb6db74,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_99f97fb6db74 {
  const SPEC: BindingSpec = SPEC_99f97fb6db74;
}

pub struct Binding_ef75aef6ff9f;
pub const ID_ef75aef6ff9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "CreateMemorySpaces",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.CreateMemorySpaces"
);
pub const ABI_ef75aef6ff9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0xa9, 0x6b, 0x96, 0x4e, 0x0a, 0x52, 0x2c, 0x48, 0x89, 0x01, 0x6f, 0x22, 0x1a, 0xc8, 0x61, 0x22, 0x48, 0xea,
  0x29, 0x94, 0x19, 0xa7, 0x68, 0xa9, 0xa3, 0xf9, 0x03, 0xc2, 0x6d, 0x1d, 0x3d
]);
pub const SPEC_ef75aef6ff9f: BindingSpec = BindingSpec::new(
  ID_ef75aef6ff9f,
  BindingKind::Direct,
  ABI_ef75aef6ff9f,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_ef75aef6ff9f {
  const SPEC: BindingSpec = SPEC_ef75aef6ff9f;
}

pub struct Binding_9e002d02551f;
pub const ID_9e002d02551f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_9e002d02551f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xe7, 0xe8, 0x01, 0x9e, 0x85, 0x68, 0x55, 0xf4, 0xdb, 0x68, 0x5d, 0x9c, 0x09, 0xdf, 0xe5, 0x72, 0xed, 0x34,
  0x62, 0xa0, 0xc4, 0x9c, 0x4e, 0xb0, 0xa4, 0x97, 0x9c, 0xb2, 0x6e, 0x16, 0xda
]);
pub const SPEC_9e002d02551f: BindingSpec = BindingSpec::new(
  ID_9e002d02551f,
  BindingKind::Virtual,
  ABI_9e002d02551f,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_9e002d02551f {
  const SPEC: BindingSpec = SPEC_9e002d02551f;
}

pub struct Binding_1d6e58579724;
pub const ID_1d6e58579724: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.Free(System.Void*,System.UInt64)"
);
pub const ABI_1d6e58579724: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x0a, 0x51, 0x7b, 0x41, 0x09, 0x60, 0xe6, 0x18, 0x13, 0x78, 0xe7, 0x62, 0x33, 0x08, 0xcc, 0x7a, 0xe8, 0x5b,
  0xe9, 0xd5, 0x0b, 0xcc, 0x15, 0x73, 0x04, 0x2f, 0x09, 0xee, 0x91, 0x79, 0xa1
]);
pub const SPEC_1d6e58579724: BindingSpec = BindingSpec::new(
  ID_1d6e58579724,
  BindingKind::Direct,
  ABI_1d6e58579724,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_1d6e58579724 {
  const SPEC: BindingSpec = SPEC_1d6e58579724;
}

pub struct Binding_db8fa736491a;
pub const ID_db8fa736491a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetAnimationSpace",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetAnimationSpace~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_db8fa736491a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x2a, 0x23, 0x08, 0xd5, 0x14, 0xd5, 0xf6, 0x3a, 0xa4, 0x48, 0x4e, 0x33, 0x2e, 0x05, 0xa1, 0x0b, 0x89, 0x26,
  0x27, 0x63, 0x6a, 0xb6, 0x46, 0x85, 0x7a, 0x74, 0x19, 0xed, 0xef, 0xc7, 0xac
]);
pub const SPEC_db8fa736491a: BindingSpec = BindingSpec::new(
  ID_db8fa736491a,
  BindingKind::Direct,
  ABI_db8fa736491a,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_db8fa736491a {
  const SPEC: BindingSpec = SPEC_db8fa736491a;
}

pub struct Binding_52727d9a57d0;
pub const ID_52727d9a57d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetApricotSpace",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetApricotSpace~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_52727d9a57d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x7c, 0x5c, 0x1d, 0x9d, 0xcb, 0x50, 0xe1, 0x29, 0x73, 0xdb, 0x54, 0x2a, 0x41, 0x2b, 0x42, 0xc0, 0x2d, 0x7f,
  0xcc, 0x9c, 0x87, 0x79, 0x72, 0x6d, 0x09, 0xac, 0xc1, 0x70, 0x8b, 0x17, 0x12
]);
pub const SPEC_52727d9a57d0: BindingSpec = BindingSpec::new(
  ID_52727d9a57d0,
  BindingKind::Direct,
  ABI_52727d9a57d0,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_52727d9a57d0 {
  const SPEC: BindingSpec = SPEC_52727d9a57d0;
}

pub struct Binding_27a94206925c;
pub const ID_27a94206925c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetDefaultSpace",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetDefaultSpace~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_27a94206925c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd3, 0x32, 0x10, 0xe9, 0xf2, 0xe9, 0xfd, 0xa6, 0xcc, 0x1b, 0x75, 0x3c, 0xad, 0x87, 0xa6, 0xda, 0x3d, 0x2e, 0x2c,
  0x21, 0xd2, 0x93, 0x50, 0x72, 0x17, 0xc8, 0x61, 0x59, 0x51, 0x6e, 0xd3, 0x8e
]);
pub const SPEC_27a94206925c: BindingSpec = BindingSpec::new(
  ID_27a94206925c,
  BindingKind::Direct,
  ABI_27a94206925c,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_27a94206925c {
  const SPEC: BindingSpec = SPEC_27a94206925c;
}

pub struct Binding_8bf38f8b9eea;
pub const ID_8bf38f8b9eea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetMemoryModule",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetMemoryModule~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemoryModule*"
);
pub const ABI_8bf38f8b9eea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x94, 0x6a, 0x1e, 0x9b, 0xb7, 0x83, 0xa4, 0x37, 0xe6, 0xdb, 0xb7, 0xcb, 0x53, 0x02, 0xdd, 0x97, 0x9a, 0x8a,
  0xf5, 0xe2, 0x5e, 0xab, 0x6c, 0x8e, 0x34, 0xf2, 0xc6, 0x7c, 0xe9, 0x19, 0x0c
]);
pub const SPEC_8bf38f8b9eea: BindingSpec = BindingSpec::new(
  ID_8bf38f8b9eea,
  BindingKind::Virtual,
  ABI_8bf38f8b9eea,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_8bf38f8b9eea {
  const SPEC: BindingSpec = SPEC_8bf38f8b9eea;
}

pub struct Binding_a7521fec2afa;
pub const ID_a7521fec2afa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetSoundSpace",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetSoundSpace~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_a7521fec2afa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x8f, 0x08, 0x6c, 0x43, 0x61, 0x40, 0x8e, 0xbf, 0xf5, 0x6c, 0x42, 0xa0, 0x7c, 0x95, 0xb5, 0x8c, 0x1f, 0xfb,
  0xbb, 0xd2, 0x3b, 0xfd, 0xe8, 0x15, 0xc0, 0x59, 0x5d, 0x16, 0xbd, 0xda, 0xda
]);
pub const SPEC_a7521fec2afa: BindingSpec = BindingSpec::new(
  ID_a7521fec2afa,
  BindingKind::Direct,
  ABI_a7521fec2afa,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_a7521fec2afa {
  const SPEC: BindingSpec = SPEC_a7521fec2afa;
}

pub struct Binding_593cab33c8a3;
pub const ID_593cab33c8a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "GetUISpace",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.GetUISpace~FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace*"
);
pub const ABI_593cab33c8a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x64, 0x02, 0x7f, 0x2e, 0xcb, 0xbf, 0x2c, 0x4a, 0xe4, 0x1b, 0xbd, 0x96, 0x05, 0xa0, 0x25, 0xb6, 0xa1, 0xc6,
  0x65, 0x87, 0x5b, 0xe2, 0xd1, 0x42, 0xd2, 0x46, 0xed, 0x07, 0x7e, 0xf9, 0x3a
]);
pub const SPEC_593cab33c8a3: BindingSpec = BindingSpec::new(
  ID_593cab33c8a3,
  BindingKind::Direct,
  ABI_593cab33c8a3,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_593cab33c8a3 {
  const SPEC: BindingSpec = SPEC_593cab33c8a3;
}

pub struct Binding_0ab99268227d;
pub const ID_0ab99268227d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "Malloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.Malloc(System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_0ab99268227d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x59, 0x4d, 0x6f, 0xb0, 0x00, 0xa9, 0x38, 0xfc, 0xf5, 0x02, 0x10, 0x18, 0xd5, 0x07, 0x9e, 0x99, 0xe2, 0xa2,
  0x9a, 0xd2, 0x92, 0x2e, 0x7d, 0x65, 0xdf, 0xd2, 0x4a, 0x55, 0xe9, 0x3d, 0x44
]);
pub const SPEC_0ab99268227d: BindingSpec = BindingSpec::new(
  ID_0ab99268227d,
  BindingKind::Virtual,
  ABI_0ab99268227d,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_0ab99268227d {
  const SPEC: BindingSpec = SPEC_0ab99268227d;
}

pub struct Binding_f7b260cba37b;
pub const ID_f7b260cba37b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "Memset",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.Memset(System.Void*,System.Int32,System.UInt64)"
);
pub const ABI_f7b260cba37b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x1d, 0xe1, 0xe3, 0x94, 0xd3, 0x12, 0x75, 0xa1, 0xcb, 0xda, 0x74, 0x44, 0xfe, 0xb2, 0x38, 0x1f, 0x77, 0x16,
  0x0c, 0x43, 0x25, 0xba, 0x9d, 0x64, 0x66, 0x8d, 0xd3, 0xb3, 0x84, 0xb2, 0x43
]);
pub const SPEC_f7b260cba37b: BindingSpec = BindingSpec::new(
  ID_f7b260cba37b,
  BindingKind::Direct,
  ABI_f7b260cba37b,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_f7b260cba37b {
  const SPEC: BindingSpec = SPEC_f7b260cba37b;
}

pub struct Binding_98cc25876c22;
pub const ID_98cc25876c22: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "StaticAlignedFree",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.StaticAlignedFree(System.Void*)"
);
pub const ABI_98cc25876c22: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x72, 0x5c, 0x9b, 0xbe, 0x97, 0x26, 0x4d, 0x31, 0xdb, 0xe3, 0x44, 0x1e, 0xad, 0xe7, 0x5e, 0x5c, 0xfd, 0xa0,
  0xfe, 0x73, 0x36, 0x30, 0xeb, 0xa3, 0x2e, 0x77, 0x30, 0xbb, 0x92, 0x2b, 0x3f
]);
pub const SPEC_98cc25876c22: BindingSpec = BindingSpec::new(
  ID_98cc25876c22,
  BindingKind::Direct,
  ABI_98cc25876c22,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_98cc25876c22 {
  const SPEC: BindingSpec = SPEC_98cc25876c22;
}

pub struct Binding_254bef74269c;
pub const ID_254bef74269c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "IMemorySpace",
  "StaticAlignedMalloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.IMemorySpace.StaticAlignedMalloc(System.UInt64,System.UInt64)~System.Void*"
);
pub const ABI_254bef74269c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0xcb, 0xd1, 0x89, 0x03, 0x99, 0x14, 0x20, 0x79, 0xf6, 0x2f, 0x64, 0x1c, 0x2d, 0x82, 0x2c, 0x6e, 0x3e, 0x57,
  0xe6, 0x52, 0xd5, 0xcf, 0x7d, 0xc2, 0x60, 0x8e, 0xb3, 0x17, 0x2d, 0xf3, 0xec
]);
pub const SPEC_254bef74269c: BindingSpec = BindingSpec::new(
  ID_254bef74269c,
  BindingKind::Direct,
  ABI_254bef74269c,
  super::layouts_011::Layout_46133772b417
);
impl Binding for Binding_254bef74269c {
  const SPEC: BindingSpec = SPEC_254bef74269c;
}

pub struct Binding_c661730bf13d;
pub const ID_c661730bf13d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "MemoryPool",
  "Alloc",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.MemoryPool.Alloc(System.UInt64)~System.Void*"
);
pub const ABI_c661730bf13d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x75, 0x62, 0x4f, 0xab, 0x00, 0x16, 0xf3, 0x68, 0x4c, 0x21, 0xab, 0x64, 0x00, 0x1b, 0xca, 0x88, 0x19, 0x81,
  0x01, 0x82, 0xc3, 0xa5, 0x07, 0x3c, 0x12, 0xa5, 0x6c, 0x8a, 0x64, 0xe2, 0x9a
]);
pub const SPEC_c661730bf13d: BindingSpec = BindingSpec::new(
  ID_c661730bf13d,
  BindingKind::Direct,
  ABI_c661730bf13d,
  super::layouts_011::Layout_274dcdf739c6
);
impl Binding for Binding_c661730bf13d {
  const SPEC: BindingSpec = SPEC_c661730bf13d;
}

pub struct Binding_fe398ef45f11;
pub const ID_fe398ef45f11: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Memory",
  "MemoryPool",
  "Free",
  "M:FFXIVClientStructs.FFXIV.Client.System.Memory.MemoryPool.Free(System.Void*)"
);
pub const ABI_fe398ef45f11: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xfe, 0x98, 0x17, 0x5e, 0xf7, 0xf2, 0x3e, 0x3e, 0x46, 0xcf, 0x25, 0xf0, 0x9c, 0x7e, 0x7e, 0x0b, 0x09, 0x94,
  0x26, 0x9f, 0x7c, 0x68, 0x28, 0x10, 0xb9, 0x16, 0x98, 0x24, 0x90, 0x80, 0x37
]);
pub const SPEC_fe398ef45f11: BindingSpec = BindingSpec::new(
  ID_fe398ef45f11,
  BindingKind::Direct,
  ABI_fe398ef45f11,
  super::layouts_011::Layout_274dcdf739c6
);
impl Binding for Binding_fe398ef45f11 {
  const SPEC: BindingSpec = SPEC_fe398ef45f11;
}

pub struct Binding_15939208c70d;
pub const ID_15939208c70d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Photo",
  "ScreenShot",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot.Instance~FFXIVClientStructs.FFXIV.Client.System.Photo.ScreenShot*"
);
pub const ABI_15939208c70d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0xa8, 0xf6, 0x98, 0x4a, 0x12, 0xfe, 0x0c, 0x7c, 0xd5, 0xc1, 0x7b, 0x95, 0x0f, 0x9a, 0xa5, 0x81, 0xd6, 0x4b,
  0x39, 0x2a, 0x0b, 0xf5, 0x55, 0x9c, 0xcc, 0x66, 0x12, 0xa8, 0x05, 0x8a, 0xdd
]);
pub const SPEC_15939208c70d: BindingSpec = BindingSpec::new(
  ID_15939208c70d,
  BindingKind::Static,
  ABI_15939208c70d,
  super::layouts_011::Layout_610240564e26
);
impl Binding for Binding_15939208c70d {
  const SPEC: BindingSpec = SPEC_15939208c70d;
}
