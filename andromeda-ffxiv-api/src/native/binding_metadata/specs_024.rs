#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_ae7883992d46;
pub const ID_ae7883992d46: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileHandleManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileHandleManager.Instance~FFXIVClientStructs.FFXIV.Client.System.File.FileHandleManager*"
);
pub const ABI_ae7883992d46: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8b, 0x53, 0xc9, 0x2b, 0xf8, 0xaa, 0xd2, 0x68, 0xfb, 0x2b, 0x37, 0x7f, 0x4d, 0x40, 0xf2, 0xfb, 0xe7, 0x89, 0x6f,
  0x48, 0x30, 0x14, 0xc4, 0xea, 0x95, 0xb9, 0x1e, 0x7f, 0xbc, 0xf9, 0x8e, 0xe1
]);
pub const SPEC_ae7883992d46: BindingSpec = BindingSpec::new(
  ID_ae7883992d46,
  BindingKind::Static,
  ABI_ae7883992d46,
  super::layouts_010::Layout_691e9d7e432a
);
impl Binding for Binding_ae7883992d46 {
  const SPEC: BindingSpec = SPEC_ae7883992d46;
}

pub struct Binding_205f99038d64;
pub const ID_205f99038d64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "Close",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.Close"
);
pub const ABI_205f99038d64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0xc9, 0x37, 0xa9, 0x41, 0x85, 0xa4, 0x2e, 0x22, 0x25, 0xf2, 0xb8, 0x98, 0xe2, 0x3c, 0x83, 0x06, 0x9b, 0x6f,
  0x83, 0x81, 0xc8, 0xcd, 0xa2, 0x46, 0x2a, 0x1a, 0x98, 0x0f, 0x5a, 0x87, 0xf7
]);
pub const SPEC_205f99038d64: BindingSpec = BindingSpec::new(
  ID_205f99038d64,
  BindingKind::Direct,
  ABI_205f99038d64,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_205f99038d64 {
  const SPEC: BindingSpec = SPEC_205f99038d64;
}

pub struct Binding_bd0e9e395e1f;
pub const ID_bd0e9e395e1f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.Ctor~FFXIVClientStructs.FFXIV.Client.System.File.FileInterface*"
);
pub const ABI_bd0e9e395e1f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0xac, 0x49, 0x22, 0xa7, 0x0d, 0x6e, 0x5d, 0x44, 0xc3, 0xc8, 0x2b, 0xe8, 0x43, 0x1f, 0xa9, 0xf3, 0x58, 0x96,
  0xac, 0x2d, 0xeb, 0x6e, 0x0a, 0x30, 0x68, 0x0e, 0x8d, 0x7e, 0xab, 0x9d, 0xca
]);
pub const SPEC_bd0e9e395e1f: BindingSpec = BindingSpec::new(
  ID_bd0e9e395e1f,
  BindingKind::Direct,
  ABI_bd0e9e395e1f,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_bd0e9e395e1f {
  const SPEC: BindingSpec = SPEC_bd0e9e395e1f;
}

pub struct Binding_9650ac528166;
pub const ID_9650ac528166: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.File.FileInterface*"
);
pub const ABI_9650ac528166: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xbd, 0xb4, 0x4b, 0xef, 0xee, 0xc2, 0x32, 0xc2, 0x66, 0x06, 0x4f, 0x17, 0x57, 0xc4, 0x1b, 0x36, 0x9f, 0x18,
  0x93, 0xa0, 0x36, 0x4d, 0xde, 0x80, 0x6d, 0x7a, 0x32, 0x50, 0x38, 0x00, 0x1b
]);
pub const SPEC_9650ac528166: BindingSpec = BindingSpec::new(
  ID_9650ac528166,
  BindingKind::Virtual,
  ABI_9650ac528166,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_9650ac528166 {
  const SPEC: BindingSpec = SPEC_9650ac528166;
}

pub struct Binding_49471a46b39c;
pub const ID_49471a46b39c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "GetFileSize",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.GetFileSize~System.UInt64"
);
pub const ABI_49471a46b39c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x1f, 0x38, 0xa8, 0x79, 0x2e, 0xb8, 0xbb, 0x31, 0x60, 0x4d, 0x2f, 0x3d, 0x20, 0xbb, 0x20, 0x77, 0xe4, 0x24,
  0x75, 0xc3, 0xfe, 0xd9, 0x3e, 0x68, 0x8a, 0x99, 0x01, 0x1e, 0x29, 0xb2, 0xce
]);
pub const SPEC_49471a46b39c: BindingSpec = BindingSpec::new(
  ID_49471a46b39c,
  BindingKind::Direct,
  ABI_49471a46b39c,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_49471a46b39c {
  const SPEC: BindingSpec = SPEC_49471a46b39c;
}

pub struct Binding_bfb33cc92ec9;
pub const ID_bfb33cc92ec9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "Read",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.Read(System.Void*,System.UInt64)~System.SByte"
);
pub const ABI_bfb33cc92ec9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x45, 0xa7, 0x24, 0x8d, 0x09, 0xd9, 0xe9, 0x2e, 0x20, 0xf2, 0x4e, 0x1b, 0x47, 0x57, 0xd9, 0xa6, 0xac, 0x4d, 0x98,
  0x7b, 0xfa, 0x93, 0xdf, 0xd2, 0x60, 0x23, 0x02, 0x3c, 0x6c, 0x42, 0x82, 0xa1
]);
pub const SPEC_bfb33cc92ec9: BindingSpec = BindingSpec::new(
  ID_bfb33cc92ec9,
  BindingKind::Direct,
  ABI_bfb33cc92ec9,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_bfb33cc92ec9 {
  const SPEC: BindingSpec = SPEC_bfb33cc92ec9;
}

pub struct Binding_0fa39cf6a21d;
pub const ID_0fa39cf6a21d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "ReadAt",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.ReadAt(System.Void*,System.UInt64,System.UInt64)~System.SByte"
);
pub const ABI_0fa39cf6a21d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x54, 0xa3, 0x59, 0x15, 0x02, 0xa2, 0x48, 0x71, 0x55, 0x5a, 0xc3, 0x2e, 0x79, 0xed, 0xad, 0x19, 0x9b, 0x53, 0x36,
  0xb1, 0xa6, 0x49, 0x2d, 0xc1, 0x59, 0xb9, 0x89, 0x06, 0x96, 0x98, 0xa4, 0xa6
]);
pub const SPEC_0fa39cf6a21d: BindingSpec = BindingSpec::new(
  ID_0fa39cf6a21d,
  BindingKind::Direct,
  ABI_0fa39cf6a21d,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_0fa39cf6a21d {
  const SPEC: BindingSpec = SPEC_0fa39cf6a21d;
}

pub struct Binding_46135c3fff18;
pub const ID_46135c3fff18: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileInterface",
  "Write",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileInterface.Write(System.Void*,System.UInt64)~System.SByte"
);
pub const ABI_46135c3fff18: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0xe7, 0x61, 0x77, 0xce, 0x80, 0xf3, 0x15, 0xd4, 0x47, 0x1d, 0xb0, 0x7c, 0xce, 0xf9, 0xd8, 0xcd, 0x20, 0x54,
  0x65, 0x9a, 0x57, 0xb3, 0x54, 0x23, 0x19, 0x86, 0x12, 0xea, 0x03, 0xb0, 0x97
]);
pub const SPEC_46135c3fff18: BindingSpec = BindingSpec::new(
  ID_46135c3fff18,
  BindingKind::Direct,
  ABI_46135c3fff18,
  super::layouts_010::Layout_6a752c116277
);
impl Binding for Binding_46135c3fff18 {
  const SPEC: BindingSpec = SPEC_46135c3fff18;
}

pub struct Binding_d6851ba61d2a;
pub const ID_d6851ba61d2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileThread",
  "DoFileJob",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileThread.DoFileJob(FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor*,System.Int32,System.Boolean)~System.Byte"
);
pub const ABI_d6851ba61d2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x7f, 0xfa, 0x54, 0x20, 0x83, 0xd1, 0xc6, 0x5c, 0x2c, 0xd1, 0x61, 0x35, 0xc9, 0x6d, 0x07, 0xa8, 0x52, 0x57,
  0x14, 0xd4, 0x6c, 0x83, 0x67, 0xde, 0x29, 0xf4, 0x6e, 0x08, 0x5a, 0xb5, 0x39
]);
pub const SPEC_d6851ba61d2a: BindingSpec = BindingSpec::new(
  ID_d6851ba61d2a,
  BindingKind::Direct,
  ABI_d6851ba61d2a,
  super::layouts_010::Layout_82121e5551b6
);
impl Binding for Binding_d6851ba61d2a {
  const SPEC: BindingSpec = SPEC_d6851ba61d2a;
}

pub struct Binding_69a944100489;
pub const ID_69a944100489: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.File",
  "FileThread",
  "ReadSqPack",
  "M:FFXIVClientStructs.FFXIV.Client.System.File.FileThread.ReadSqPack(FFXIVClientStructs.FFXIV.Client.System.File.FileDescriptor*,System.Int32,System.Boolean)~System.Byte"
);
pub const ABI_69a944100489: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x84, 0x42, 0x30, 0x3a, 0xba, 0x61, 0xe2, 0x67, 0x74, 0xd0, 0x63, 0x79, 0xf4, 0xc1, 0xa2, 0x9f, 0xb2, 0xe8,
  0xce, 0x79, 0x7a, 0xf0, 0x52, 0xdc, 0x59, 0xa6, 0x52, 0xba, 0x2b, 0x53, 0x28
]);
pub const SPEC_69a944100489: BindingSpec = BindingSpec::new(
  ID_69a944100489,
  BindingKind::Direct,
  ABI_69a944100489,
  super::layouts_010::Layout_82121e5551b6
);
impl Binding for Binding_69a944100489 {
  const SPEC: BindingSpec = SPEC_69a944100489;
}

pub struct Binding_e264fa5c3178;
pub const ID_e264fa5c3178: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "EnvironmentManager",
  "SetMasterVolume",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.EnvironmentManager.SetMasterVolume(System.Int32,System.Boolean)"
);
pub const ABI_e264fa5c3178: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x71, 0x29, 0x45, 0x7d, 0xd6, 0x8b, 0x55, 0xce, 0x95, 0xc1, 0x32, 0xcb, 0x25, 0x7c, 0x25, 0x47, 0x7f, 0x89,
  0x92, 0x19, 0x9f, 0xf3, 0x06, 0x0b, 0xa2, 0xea, 0xda, 0xb8, 0x48, 0x36, 0x78
]);
pub const SPEC_e264fa5c3178: BindingSpec = BindingSpec::new(
  ID_e264fa5c3178,
  BindingKind::Direct,
  ABI_e264fa5c3178,
  super::layouts_010::Layout_e63c1db44e69
);
impl Binding for Binding_e264fa5c3178 {
  const SPEC: BindingSpec = SPEC_e264fa5c3178;
}

pub struct Binding_a8d674cdd0c3;
pub const ID_a8d674cdd0c3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "EnvironmentManager",
  "SetVolume",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.EnvironmentManager.SetVolume(System.UInt32,System.Int32,System.Boolean)"
);
pub const ABI_a8d674cdd0c3: AbiContract = AbiContract::new(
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
  0x50, 0x25, 0xa8, 0x7e, 0x83, 0xcc, 0x72, 0x3c, 0xb8, 0x47, 0xd8, 0x80, 0x75, 0xac, 0x06, 0x84, 0x47, 0x9e, 0x1c,
  0xd3, 0xc0, 0xb6, 0x36, 0x4b, 0x07, 0xb8, 0x9b, 0x26, 0x0a, 0x2e, 0x12, 0x4f
]);
pub const SPEC_a8d674cdd0c3: BindingSpec = BindingSpec::new(
  ID_a8d674cdd0c3,
  BindingKind::Direct,
  ABI_a8d674cdd0c3,
  super::layouts_010::Layout_e63c1db44e69
);
impl Binding for Binding_a8d674cdd0c3 {
  const SPEC: BindingSpec = SPEC_a8d674cdd0c3;
}

pub struct Binding_632e5958eee8;
pub const ID_632e5958eee8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "EnvironmentManager",
  "SetWindowMode",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.EnvironmentManager.SetWindowMode(System.UInt32)"
);
pub const ABI_632e5958eee8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x95, 0x52, 0xfb, 0xed, 0xe2, 0x9e, 0x0b, 0x2b, 0xe4, 0xfd, 0x6d, 0xad, 0xbf, 0xcb, 0x72, 0xb0, 0x0c, 0x0e, 0x35,
  0xc8, 0x3f, 0x0b, 0x23, 0x54, 0x61, 0x11, 0xb3, 0x63, 0xbe, 0x1d, 0x65, 0x9d
]);
pub const SPEC_632e5958eee8: BindingSpec = BindingSpec::new(
  ID_632e5958eee8,
  BindingKind::Direct,
  ABI_632e5958eee8,
  super::layouts_010::Layout_e63c1db44e69
);
impl Binding for Binding_632e5958eee8 {
  const SPEC: BindingSpec = SPEC_632e5958eee8;
}

pub struct Binding_a563b12da6e6;
pub const ID_a563b12da6e6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "EnvironmentManager",
  "SetWindowModeFullscreen",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.EnvironmentManager.SetWindowModeFullscreen(System.Int16,System.Int16,System.Int16)"
);
pub const ABI_a563b12da6e6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0xe0, 0x29, 0xc6, 0x50, 0xfb, 0xd7, 0x6f, 0xa9, 0xf1, 0x61, 0x46, 0x5d, 0xd6, 0x34, 0x4d, 0x57, 0x16, 0xe0,
  0xfc, 0x18, 0x15, 0xd6, 0x43, 0x8b, 0xe9, 0x5d, 0x53, 0xdb, 0x6a, 0x61, 0x4c
]);
pub const SPEC_a563b12da6e6: BindingSpec = BindingSpec::new(
  ID_a563b12da6e6,
  BindingKind::Direct,
  ABI_a563b12da6e6,
  super::layouts_010::Layout_e63c1db44e69
);
impl Binding for Binding_a563b12da6e6 {
  const SPEC: BindingSpec = SPEC_a563b12da6e6;
}

pub struct Binding_3d48f4111f38;
pub const ID_3d48f4111f38: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "EnvironmentManager",
  "SetWindowModeWindowed",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.EnvironmentManager.SetWindowModeWindowed(System.Int16,System.Int16)"
);
pub const ABI_3d48f4111f38: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa3, 0x76, 0x2c, 0x29, 0x98, 0x35, 0x93, 0x2f, 0xae, 0xfb, 0x1b, 0xa7, 0x69, 0xe5, 0x75, 0x22, 0x32, 0xfd, 0x76,
  0xca, 0x44, 0xd9, 0x0a, 0xdb, 0xfb, 0xdc, 0x57, 0x52, 0x3a, 0xac, 0x81, 0xa6
]);
pub const SPEC_3d48f4111f38: BindingSpec = BindingSpec::new(
  ID_3d48f4111f38,
  BindingKind::Direct,
  ABI_3d48f4111f38,
  super::layouts_010::Layout_e63c1db44e69
);
impl Binding for Binding_3d48f4111f38 {
  const SPEC: BindingSpec = SPEC_3d48f4111f38;
}

pub struct Binding_5a2edf4bc69f;
pub const ID_5a2edf4bc69f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "GameWindow",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.GameWindow.Instance~FFXIVClientStructs.FFXIV.Client.System.Framework.GameWindow*"
);
pub const ABI_5a2edf4bc69f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7e, 0x86, 0x63, 0x1b, 0x85, 0x63, 0x73, 0xb4, 0x52, 0xa0, 0x5a, 0x85, 0x31, 0x03, 0xc7, 0xcc, 0xfd, 0xac, 0xd8,
  0x60, 0xe7, 0xb5, 0x31, 0xe3, 0x6f, 0x36, 0xe9, 0x76, 0x81, 0x4a, 0x87, 0x6b
]);
pub const SPEC_5a2edf4bc69f: BindingSpec = BindingSpec::new(
  ID_5a2edf4bc69f,
  BindingKind::Static,
  ABI_5a2edf4bc69f,
  super::layouts_010::Layout_5db7ed03632c
);
impl Binding for Binding_5a2edf4bc69f {
  const SPEC: BindingSpec = SPEC_5a2edf4bc69f;
}

pub struct Binding_28ed21252f58;
pub const ID_28ed21252f58: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobListInterface",
  "GetJob",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.GetJob(FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.JobDescriptor*)~FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.JobDescriptor*"
);
pub const ABI_28ed21252f58: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x62, 0x5a, 0x39, 0xe6, 0x74, 0x90, 0xb2, 0xc5, 0x85, 0x9b, 0xde, 0xac, 0xbc, 0x8a, 0x40, 0x5f, 0x2f, 0x01,
  0x07, 0x2d, 0xbf, 0x39, 0xcc, 0xd3, 0x56, 0x06, 0xe1, 0x45, 0x78, 0x8d, 0x47
]);
pub const SPEC_28ed21252f58: BindingSpec = BindingSpec::new(
  ID_28ed21252f58,
  BindingKind::Virtual,
  ABI_28ed21252f58,
  super::layouts_010::Layout_93810d7e69e9
);
impl Binding for Binding_28ed21252f58 {
  const SPEC: BindingSpec = SPEC_28ed21252f58;
}

pub struct Binding_b5c623340d7b;
pub const ID_b5c623340d7b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobListInterface",
  "GetTaskCount",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.GetTaskCount~System.UInt32"
);
pub const ABI_b5c623340d7b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x63, 0x5f, 0xf7, 0xb1, 0x20, 0x99, 0x80, 0xc7, 0x88, 0xc6, 0xe4, 0xf0, 0x60, 0x1f, 0x57, 0x40, 0x61, 0x2c, 0x11,
  0xdc, 0x21, 0x2c, 0x9e, 0x58, 0xc6, 0x9d, 0x49, 0x9e, 0x63, 0xf6, 0x87, 0x8e
]);
pub const SPEC_b5c623340d7b: BindingSpec = BindingSpec::new(
  ID_b5c623340d7b,
  BindingKind::Virtual,
  ABI_b5c623340d7b,
  super::layouts_010::Layout_93810d7e69e9
);
impl Binding for Binding_b5c623340d7b {
  const SPEC: BindingSpec = SPEC_b5c623340d7b;
}

pub struct Binding_53760e04a5ce;
pub const ID_53760e04a5ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobListInterface",
  "Prepare",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.Prepare"
);
pub const ABI_53760e04a5ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7c, 0xe6, 0x89, 0x36, 0x4d, 0x30, 0x40, 0x49, 0xad, 0xe6, 0xfa, 0xe7, 0x03, 0x80, 0xca, 0xd0, 0x9b, 0xd4, 0x9e,
  0xd8, 0x83, 0xff, 0x6b, 0x4a, 0x50, 0x53, 0x0e, 0xfa, 0x25, 0xcb, 0x5f, 0x75
]);
pub const SPEC_53760e04a5ce: BindingSpec = BindingSpec::new(
  ID_53760e04a5ce,
  BindingKind::Virtual,
  ABI_53760e04a5ce,
  super::layouts_010::Layout_93810d7e69e9
);
impl Binding for Binding_53760e04a5ce {
  const SPEC: BindingSpec = SPEC_53760e04a5ce;
}

pub struct Binding_d7a69947e139;
pub const ID_d7a69947e139: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobListInterface",
  "Wait",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.JobListInterface.Wait"
);
pub const ABI_d7a69947e139: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x51, 0x87, 0x55, 0x6c, 0x31, 0xee, 0xe1, 0xeb, 0x98, 0x8f, 0xe2, 0x04, 0xc7, 0xc5, 0x3c, 0xd6, 0x75, 0x3e,
  0x39, 0x69, 0xa2, 0x93, 0x0e, 0xb7, 0xed, 0xdd, 0xca, 0xe7, 0x07, 0xa4, 0xcf
]);
pub const SPEC_d7a69947e139: BindingSpec = BindingSpec::new(
  ID_d7a69947e139,
  BindingKind::Virtual,
  ABI_d7a69947e139,
  super::layouts_010::Layout_93810d7e69e9
);
impl Binding for Binding_d7a69947e139 {
  const SPEC: BindingSpec = SPEC_d7a69947e139;
}

pub struct Binding_6442f36829cf;
pub const ID_6442f36829cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobQueue",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.JobQueue.Instance~FFXIVClientStructs.FFXIV.Client.System.Framework.JobQueue*"
);
pub const ABI_6442f36829cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x39, 0x91, 0xa8, 0xe7, 0x37, 0x29, 0x1f, 0x9c, 0xc3, 0x18, 0xba, 0xac, 0x1a, 0x5b, 0xb8, 0xbc, 0x34, 0x88,
  0x16, 0x24, 0x26, 0x97, 0xf3, 0x75, 0x68, 0x3b, 0xc7, 0x98, 0xf2, 0x39, 0x9e
]);
pub const SPEC_6442f36829cf: BindingSpec = BindingSpec::new(
  ID_6442f36829cf,
  BindingKind::Static,
  ABI_6442f36829cf,
  super::layouts_010::Layout_598d02d22787
);
impl Binding for Binding_6442f36829cf {
  const SPEC: BindingSpec = SPEC_6442f36829cf;
}

pub struct Binding_666452b7abc9;
pub const ID_666452b7abc9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "Task",
  "Execute",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Task.Execute(System.Void*)"
);
pub const ABI_666452b7abc9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x04, 0x97, 0x77, 0x52, 0x17, 0x83, 0xb6, 0xd3, 0xca, 0x2c, 0x40, 0x87, 0x2c, 0x37, 0x38, 0xb7, 0xe1, 0x33,
  0xff, 0xa6, 0xa4, 0x0c, 0x44, 0x2f, 0x68, 0xcd, 0xe9, 0x0d, 0xd2, 0x92, 0xc3
]);
pub const SPEC_666452b7abc9: BindingSpec = BindingSpec::new(
  ID_666452b7abc9,
  BindingKind::Virtual,
  ABI_666452b7abc9,
  super::layouts_010::Layout_a72814a50c0f
);
impl Binding for Binding_666452b7abc9 {
  const SPEC: BindingSpec = SPEC_666452b7abc9;
}

pub struct Binding_65f520cffb49;
pub const ID_65f520cffb49: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "JobPool",
  "WakeAllThreads",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool.WakeAllThreads"
);
pub const ABI_65f520cffb49: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0xf0, 0x80, 0xe5, 0x24, 0x58, 0x50, 0xb2, 0xf2, 0x3f, 0x9a, 0xe2, 0xed, 0x59, 0xff, 0x55, 0xf4, 0x8b, 0xb3,
  0x79, 0xec, 0x32, 0x23, 0xb6, 0xad, 0x1d, 0xb9, 0xd2, 0x24, 0xf5, 0xb1, 0xf5
]);
pub const SPEC_65f520cffb49: BindingSpec = BindingSpec::new(
  ID_65f520cffb49,
  BindingKind::Direct,
  ABI_65f520cffb49,
  super::layouts_010::Layout_b3ccc7cf79ec
);
impl Binding for Binding_65f520cffb49 {
  const SPEC: BindingSpec = SPEC_65f520cffb49;
}

pub struct Binding_11fe65a6ca10;
pub const ID_11fe65a6ca10: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "ClipBoardInterface",
  "ApplyCopyStagingText",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface.ApplyCopyStagingText"
);
pub const ABI_11fe65a6ca10: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x12, 0xfd, 0xa8, 0x90, 0x96, 0xf4, 0xac, 0x77, 0x90, 0x84, 0x8c, 0x10, 0x16, 0xbd, 0x83, 0x53, 0xdf, 0x9a,
  0xdf, 0x4b, 0x86, 0x67, 0x62, 0xc6, 0x1b, 0x88, 0xfe, 0xcc, 0xd4, 0xa4, 0x8a
]);
pub const SPEC_11fe65a6ca10: BindingSpec = BindingSpec::new(
  ID_11fe65a6ca10,
  BindingKind::Virtual,
  ABI_11fe65a6ca10,
  super::layouts_010::Layout_91766a8f5039
);
impl Binding for Binding_11fe65a6ca10 {
  const SPEC: BindingSpec = SPEC_11fe65a6ca10;
}

pub struct Binding_a9f3394074a1;
pub const ID_a9f3394074a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "ClipBoardInterface",
  "GetSystemClipboardText",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface.GetSystemClipboardText~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_a9f3394074a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x6c, 0xad, 0xa1, 0xe8, 0x4c, 0xff, 0x66, 0xde, 0xba, 0x19, 0xf0, 0x92, 0xe3, 0xde, 0xf9, 0xf6, 0x32, 0xb8,
  0x3c, 0xc2, 0x4a, 0x31, 0x44, 0x97, 0xb6, 0xb9, 0xf9, 0x13, 0x6f, 0x96, 0xe2
]);
pub const SPEC_a9f3394074a1: BindingSpec = BindingSpec::new(
  ID_a9f3394074a1,
  BindingKind::Virtual,
  ABI_a9f3394074a1,
  super::layouts_010::Layout_91766a8f5039
);
impl Binding for Binding_a9f3394074a1 {
  const SPEC: BindingSpec = SPEC_a9f3394074a1;
}

pub struct Binding_bbee8529342e;
pub const ID_bbee8529342e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "ClipBoardInterface",
  "SetCopyStagingText",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface.SetCopyStagingText(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_bbee8529342e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x9f, 0x04, 0xb3, 0x94, 0x1b, 0xff, 0x0d, 0xe4, 0xc8, 0x56, 0x45, 0x84, 0xdb, 0x5e, 0x80, 0xe5, 0xbe, 0xd3,
  0xcf, 0xcf, 0x9e, 0x89, 0xe0, 0x8b, 0xc4, 0xea, 0x41, 0xac, 0xe3, 0x49, 0x90
]);
pub const SPEC_bbee8529342e: BindingSpec = BindingSpec::new(
  ID_bbee8529342e,
  BindingKind::Virtual,
  ABI_bbee8529342e,
  super::layouts_010::Layout_91766a8f5039
);
impl Binding for Binding_bbee8529342e {
  const SPEC: BindingSpec = SPEC_bbee8529342e;
}

pub struct Binding_90db73b32b0f;
pub const ID_90db73b32b0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "ClipBoardInterface",
  "WriteToSystemClipboard",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.ClipBoardInterface.WriteToSystemClipboard(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_90db73b32b0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xb4, 0x8b, 0x98, 0x85, 0xfd, 0xa3, 0xd3, 0x66, 0xae, 0x82, 0x9f, 0x00, 0x5a, 0x3b, 0x65, 0xd1, 0x03, 0x2e,
  0xfa, 0xa4, 0xdc, 0xa5, 0x75, 0x86, 0x02, 0xae, 0x4f, 0xd2, 0x32, 0x3c, 0x25
]);
pub const SPEC_90db73b32b0f: BindingSpec = BindingSpec::new(
  ID_90db73b32b0f,
  BindingKind::Virtual,
  ABI_90db73b32b0f,
  super::layouts_010::Layout_91766a8f5039
);
impl Binding for Binding_90db73b32b0f {
  const SPEC: BindingSpec = SPEC_90db73b32b0f;
}

pub struct Binding_cbb0da1a8408;
pub const ID_cbb0da1a8408: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "Cursor",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.Cursor.Instance~FFXIVClientStructs.FFXIV.Client.System.Input.Cursor*"
);
pub const ABI_cbb0da1a8408: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x42, 0xa8, 0x58, 0x6b, 0xfd, 0x34, 0x4a, 0x49, 0x42, 0x3b, 0x72, 0xb8, 0x51, 0x77, 0x30, 0x29, 0x88, 0xcb,
  0x98, 0xce, 0xe9, 0x9b, 0xde, 0x5d, 0x03, 0xb1, 0x0f, 0x85, 0xbb, 0xe6, 0x0c
]);
pub const SPEC_cbb0da1a8408: BindingSpec = BindingSpec::new(
  ID_cbb0da1a8408,
  BindingKind::Static,
  ABI_cbb0da1a8408,
  super::layouts_010::Layout_f23d6d4139d2
);
impl Binding for Binding_cbb0da1a8408 {
  const SPEC: BindingSpec = SPEC_cbb0da1a8408;
}

pub struct Binding_66cbb1411a64;
pub const ID_66cbb1411a64: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "InputDeviceManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.InputDeviceManager.Instance~FFXIVClientStructs.FFXIV.Client.System.Input.InputDeviceManager*"
);
pub const ABI_66cbb1411a64: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xba, 0x8c, 0x16, 0x63, 0x9a, 0x73, 0xf1, 0xc4, 0xdb, 0xc1, 0x46, 0x53, 0x52, 0x3e, 0xea, 0x6c, 0xee, 0x2a, 0x45,
  0xbe, 0xc4, 0x67, 0x10, 0x87, 0xd3, 0x0d, 0xc6, 0xa5, 0x44, 0x0f, 0x75, 0x8e
]);
pub const SPEC_66cbb1411a64: BindingSpec = BindingSpec::new(
  ID_66cbb1411a64,
  BindingKind::Static,
  ABI_66cbb1411a64,
  super::layouts_010::Layout_2bc819aca82b
);
impl Binding for Binding_66cbb1411a64 {
  const SPEC: BindingSpec = SPEC_66cbb1411a64;
}

pub struct Binding_d171493adbe0;
pub const ID_d171493adbe0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDevice",
  "ProcessKeyboardInputMessage",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDevice.ProcessKeyboardInputMessage(System.IntPtr,System.UInt32,System.IntPtr,System.IntPtr)"
);
pub const ABI_d171493adbe0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0xc4, 0x0e, 0x0b, 0xa5, 0xb4, 0x7b, 0x4a, 0x22, 0x7c, 0xfb, 0x11, 0xd2, 0xb0, 0xe2, 0xd6, 0x1e, 0xd1, 0x47,
  0xed, 0xdb, 0x77, 0x78, 0xee, 0xeb, 0x18, 0x2d, 0xdc, 0xa7, 0xa4, 0xf1, 0xe7
]);
pub const SPEC_d171493adbe0: BindingSpec = BindingSpec::new(
  ID_d171493adbe0,
  BindingKind::Direct,
  ABI_d171493adbe0,
  super::layouts_010::Layout_89c0e6045867
);
impl Binding for Binding_d171493adbe0 {
  const SPEC: BindingSpec = SPEC_d171493adbe0;
}

pub struct Binding_08b81eaf5d0e;
pub const ID_08b81eaf5d0e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "Deinitialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.Deinitialize"
);
pub const ABI_08b81eaf5d0e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5e, 0xd7, 0x1f, 0x78, 0xf0, 0x30, 0xca, 0x51, 0xfb, 0x9b, 0x1a, 0x8e, 0xd7, 0xdc, 0xf5, 0xe2, 0x83, 0xfa, 0xe7,
  0x2c, 0x3d, 0xef, 0x01, 0xda, 0x46, 0x9b, 0x82, 0x20, 0xac, 0x2a, 0xfe, 0x07
]);
pub const SPEC_08b81eaf5d0e: BindingSpec = BindingSpec::new(
  ID_08b81eaf5d0e,
  BindingKind::Virtual,
  ABI_08b81eaf5d0e,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_08b81eaf5d0e {
  const SPEC: BindingSpec = SPEC_08b81eaf5d0e;
}

pub struct Binding_73564559ef91;
pub const ID_73564559ef91: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface*"
);
pub const ABI_73564559ef91: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0x11, 0xaf, 0xa3, 0xf0, 0xed, 0x6e, 0xfb, 0xa9, 0xac, 0x18, 0x7f, 0xb3, 0xcf, 0x9a, 0x16, 0xcb, 0x5a, 0x3d,
  0x23, 0xd1, 0x5a, 0x25, 0x37, 0x0a, 0xc9, 0x48, 0x17, 0x7c, 0xe8, 0x32, 0xfd
]);
pub const SPEC_73564559ef91: BindingSpec = BindingSpec::new(
  ID_73564559ef91,
  BindingKind::Virtual,
  ABI_73564559ef91,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_73564559ef91 {
  const SPEC: BindingSpec = SPEC_73564559ef91;
}

pub struct Binding_b60bbc2b0171;
pub const ID_b60bbc2b0171: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.GetData~FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardInputData*"
);
pub const ABI_b60bbc2b0171: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x0f, 0x6f, 0xe1, 0xef, 0x69, 0xac, 0xdc, 0x07, 0x39, 0x59, 0x4c, 0x17, 0x8d, 0xc7, 0xaa, 0x92, 0xb3, 0xec,
  0xf4, 0xa9, 0x7f, 0x2e, 0xd7, 0x4d, 0x0f, 0x4e, 0x50, 0x4c, 0xf7, 0x3a, 0x14
]);
pub const SPEC_b60bbc2b0171: BindingSpec = BindingSpec::new(
  ID_b60bbc2b0171,
  BindingKind::Virtual,
  ABI_b60bbc2b0171,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_b60bbc2b0171 {
  const SPEC: BindingSpec = SPEC_b60bbc2b0171;
}

pub struct Binding_e56c1d4d5d4c;
pub const ID_e56c1d4d5d4c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "GetIsKeyboardConnected",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.GetIsKeyboardConnected~System.Boolean"
);
pub const ABI_e56c1d4d5d4c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xb3, 0xea, 0x31, 0x76, 0xbe, 0x33, 0xab, 0xfd, 0x34, 0x63, 0x8b, 0x5e, 0x1e, 0xbc, 0x60, 0x2c, 0x5f, 0xb8,
  0xfd, 0x38, 0x0c, 0x9e, 0x05, 0xc4, 0x04, 0xb9, 0xf7, 0x6f, 0x9a, 0xb0, 0xa8
]);
pub const SPEC_e56c1d4d5d4c: BindingSpec = BindingSpec::new(
  ID_e56c1d4d5d4c,
  BindingKind::Virtual,
  ABI_e56c1d4d5d4c,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_e56c1d4d5d4c {
  const SPEC: BindingSpec = SPEC_e56c1d4d5d4c;
}

pub struct Binding_1bac2a4a7e7f;
pub const ID_1bac2a4a7e7f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.Initialize~System.Boolean"
);
pub const ABI_1bac2a4a7e7f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb5, 0x1c, 0x81, 0xdb, 0x0e, 0x2a, 0xa5, 0x36, 0x97, 0xde, 0x52, 0x2e, 0x72, 0x79, 0x16, 0x31, 0xde, 0x41, 0xfb,
  0x03, 0xb7, 0xda, 0xfb, 0xb2, 0x99, 0x59, 0x99, 0xbe, 0x84, 0xdc, 0xfa, 0x62
]);
pub const SPEC_1bac2a4a7e7f: BindingSpec = BindingSpec::new(
  ID_1bac2a4a7e7f,
  BindingKind::Virtual,
  ABI_1bac2a4a7e7f,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_1bac2a4a7e7f {
  const SPEC: BindingSpec = SPEC_1bac2a4a7e7f;
}

pub struct Binding_145f62754c80;
pub const ID_145f62754c80: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "ResetState",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.ResetState(System.Boolean)"
);
pub const ABI_145f62754c80: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x32, 0x7d, 0xd3, 0x1d, 0xe1, 0x85, 0xd4, 0xc8, 0x54, 0x0d, 0xb7, 0x31, 0x30, 0x65, 0x9a, 0x5d, 0xfb, 0xb7, 0x33,
  0x95, 0xc1, 0xa9, 0x71, 0x2f, 0xc0, 0x8a, 0x5a, 0x0c, 0xd6, 0x22, 0xab, 0xdd
]);
pub const SPEC_145f62754c80: BindingSpec = BindingSpec::new(
  ID_145f62754c80,
  BindingKind::Virtual,
  ABI_145f62754c80,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_145f62754c80 {
  const SPEC: BindingSpec = SPEC_145f62754c80;
}

pub struct Binding_b47617344538;
pub const ID_b47617344538: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "KeyboardDeviceInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.KeyboardDeviceInterface.Update(System.Single)"
);
pub const ABI_b47617344538: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x82, 0xb5, 0xb3, 0x48, 0x60, 0x86, 0x86, 0x23, 0x40, 0xee, 0xea, 0x7c, 0xb9, 0xc0, 0x32, 0xc7, 0x29, 0xa5,
  0xb0, 0xfd, 0xba, 0xfe, 0x87, 0xc5, 0x1f, 0x83, 0x23, 0x85, 0x52, 0xc8, 0xdd
]);
pub const SPEC_b47617344538: BindingSpec = BindingSpec::new(
  ID_b47617344538,
  BindingKind::Virtual,
  ABI_b47617344538,
  super::layouts_011::Layout_8a7ecbf67883
);
impl Binding for Binding_b47617344538 {
  const SPEC: BindingSpec = SPEC_b47617344538;
}

pub struct Binding_047581e92825;
pub const ID_047581e92825: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDevice",
  "ProcessMouseInputMessage",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice.ProcessMouseInputMessage(System.IntPtr,System.UInt32,System.IntPtr)"
);
pub const ABI_047581e92825: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x6c, 0x57, 0x36, 0x4a, 0x45, 0x23, 0x2d, 0x22, 0xc7, 0xc7, 0xa6, 0xeb, 0xd0, 0x95, 0x54, 0x72, 0xca, 0x63,
  0x48, 0x55, 0xb8, 0x48, 0xcd, 0x80, 0xf9, 0xdc, 0xcd, 0x2c, 0xc0, 0x41, 0x17
]);
pub const SPEC_047581e92825: BindingSpec = BindingSpec::new(
  ID_047581e92825,
  BindingKind::Direct,
  ABI_047581e92825,
  super::layouts_011::Layout_69ec6cc1a3be
);
impl Binding for Binding_047581e92825 {
  const SPEC: BindingSpec = SPEC_047581e92825;
}

pub struct Binding_fcfe49a33ba5;
pub const ID_fcfe49a33ba5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDevice",
  "ScheduleCursorMove",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDevice.ScheduleCursorMove(System.Int32,System.Int32)"
);
pub const ABI_fcfe49a33ba5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0xc4, 0x38, 0x1c, 0x74, 0x16, 0x35, 0x29, 0xd3, 0x4c, 0xe0, 0x25, 0xd7, 0x6f, 0xc3, 0xe4, 0x7a, 0xf6, 0x7e,
  0xae, 0x27, 0xe5, 0xa3, 0xb5, 0xac, 0x41, 0x5a, 0x9b, 0x54, 0xd3, 0xe0, 0x49
]);
pub const SPEC_fcfe49a33ba5: BindingSpec = BindingSpec::new(
  ID_fcfe49a33ba5,
  BindingKind::Direct,
  ABI_fcfe49a33ba5,
  super::layouts_011::Layout_69ec6cc1a3be
);
impl Binding for Binding_fcfe49a33ba5 {
  const SPEC: BindingSpec = SPEC_fcfe49a33ba5;
}

pub struct Binding_c09d247f9106;
pub const ID_c09d247f9106: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "Deinitialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.Deinitialize"
);
pub const ABI_c09d247f9106: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xd5, 0xe4, 0x40, 0xe1, 0x87, 0x41, 0xfd, 0x72, 0x13, 0xc5, 0x64, 0x04, 0xf3, 0xe9, 0xfe, 0xa3, 0xc8, 0xed,
  0x23, 0x71, 0x0c, 0x34, 0x3f, 0xff, 0x23, 0x76, 0x6d, 0x87, 0x2b, 0x3e, 0xdb
]);
pub const SPEC_c09d247f9106: BindingSpec = BindingSpec::new(
  ID_c09d247f9106,
  BindingKind::Virtual,
  ABI_c09d247f9106,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_c09d247f9106 {
  const SPEC: BindingSpec = SPEC_c09d247f9106;
}

pub struct Binding_e2c6566c5e28;
pub const ID_e2c6566c5e28: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface*"
);
pub const ABI_e2c6566c5e28: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0x2a, 0x81, 0x83, 0xca, 0x4c, 0x2a, 0x53, 0x5c, 0xdd, 0xa4, 0x8d, 0xf0, 0x1c, 0x08, 0xfb, 0x4a, 0x67, 0xfa,
  0xe0, 0x07, 0x03, 0xd8, 0xa2, 0xa3, 0xc2, 0xb1, 0xa3, 0x75, 0xda, 0x4c, 0x72
]);
pub const SPEC_e2c6566c5e28: BindingSpec = BindingSpec::new(
  ID_e2c6566c5e28,
  BindingKind::Virtual,
  ABI_e2c6566c5e28,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_e2c6566c5e28 {
  const SPEC: BindingSpec = SPEC_e2c6566c5e28;
}

pub struct Binding_aeea3ad76ba6;
pub const ID_aeea3ad76ba6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "GetData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.GetData~FFXIVClientStructs.FFXIV.Client.System.Input.CursorInputData*"
);
pub const ABI_aeea3ad76ba6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0b, 0xae, 0xb2, 0x36, 0x41, 0x1a, 0x57, 0xbb, 0x01, 0xeb, 0x11, 0x54, 0xe1, 0xb2, 0x2e, 0x17, 0x32, 0x56, 0x7f,
  0xf7, 0xbb, 0x02, 0x65, 0xde, 0x42, 0x31, 0x68, 0x75, 0x90, 0x36, 0x89, 0xf6
]);
pub const SPEC_aeea3ad76ba6: BindingSpec = BindingSpec::new(
  ID_aeea3ad76ba6,
  BindingKind::Virtual,
  ABI_aeea3ad76ba6,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_aeea3ad76ba6 {
  const SPEC: BindingSpec = SPEC_aeea3ad76ba6;
}

pub struct Binding_106a7db8615f;
pub const ID_106a7db8615f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "Initialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.Initialize~System.Boolean"
);
pub const ABI_106a7db8615f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xdb, 0xb3, 0x65, 0xe8, 0xd7, 0x0d, 0x12, 0xae, 0x10, 0x9e, 0x0f, 0xd5, 0x83, 0xec, 0x35, 0x8c, 0x52, 0xb4,
  0x31, 0x1c, 0xd5, 0xb1, 0x2f, 0x90, 0x74, 0x6b, 0x5d, 0x7d, 0x99, 0x85, 0x6e
]);
pub const SPEC_106a7db8615f: BindingSpec = BindingSpec::new(
  ID_106a7db8615f,
  BindingKind::Virtual,
  ABI_106a7db8615f,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_106a7db8615f {
  const SPEC: BindingSpec = SPEC_106a7db8615f;
}

pub struct Binding_f7c874eec46a;
pub const ID_f7c874eec46a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "ResetState",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.ResetState"
);
pub const ABI_f7c874eec46a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x99, 0xb0, 0x4b, 0x77, 0x21, 0x3c, 0x94, 0xf9, 0x48, 0xd4, 0x9e, 0xda, 0xd4, 0xd3, 0x74, 0xd9, 0xd0, 0x2f,
  0xf2, 0x18, 0xa3, 0x57, 0x0d, 0x0a, 0x40, 0x87, 0x09, 0xb8, 0xb8, 0xc7, 0x0d
]);
pub const SPEC_f7c874eec46a: BindingSpec = BindingSpec::new(
  ID_f7c874eec46a,
  BindingKind::Virtual,
  ABI_f7c874eec46a,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_f7c874eec46a {
  const SPEC: BindingSpec = SPEC_f7c874eec46a;
}

pub struct Binding_1ad7ea27f02f;
pub const ID_1ad7ea27f02f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "SetAcquired",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.SetAcquired(System.Boolean)"
);
pub const ABI_1ad7ea27f02f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0xca, 0xa0, 0xd1, 0xb9, 0xbb, 0x7b, 0xd7, 0x89, 0x7b, 0x1b, 0x26, 0x38, 0x32, 0xb8, 0x26, 0xad, 0xe7, 0x36,
  0x8d, 0xa0, 0x2b, 0xf5, 0x0a, 0x11, 0x4d, 0xa9, 0x9d, 0x0e, 0xe3, 0xeb, 0xfa
]);
pub const SPEC_1ad7ea27f02f: BindingSpec = BindingSpec::new(
  ID_1ad7ea27f02f,
  BindingKind::Virtual,
  ABI_1ad7ea27f02f,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_1ad7ea27f02f {
  const SPEC: BindingSpec = SPEC_1ad7ea27f02f;
}

pub struct Binding_57bdfc08e027;
pub const ID_57bdfc08e027: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "MouseDeviceInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.MouseDeviceInterface.Update(System.Single)"
);
pub const ABI_57bdfc08e027: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x3e, 0xe3, 0xeb, 0xfc, 0x9f, 0xa0, 0x5a, 0x98, 0x62, 0x25, 0xf4, 0x7f, 0x33, 0xe7, 0xb2, 0x65, 0xb7, 0x65,
  0x59, 0xe9, 0x5e, 0x30, 0x50, 0xfd, 0x13, 0x80, 0x2b, 0x24, 0x1a, 0x24, 0xc5
]);
pub const SPEC_57bdfc08e027: BindingSpec = BindingSpec::new(
  ID_57bdfc08e027,
  BindingKind::Virtual,
  ABI_57bdfc08e027,
  super::layouts_011::Layout_9ff56e322c0a
);
impl Binding for Binding_57bdfc08e027 {
  const SPEC: BindingSpec = SPEC_57bdfc08e027;
}

pub struct Binding_a968adc729e1;
pub const ID_a968adc729e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "ApplyForceFeedback",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.ApplyForceFeedback"
);
pub const ABI_a968adc729e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x28, 0x02, 0x1e, 0xce, 0x74, 0x75, 0x92, 0xa2, 0x91, 0xcc, 0x07, 0x1a, 0x0a, 0x6d, 0x4a, 0x8f, 0xe0, 0xda,
  0x78, 0x6c, 0x63, 0x66, 0x1d, 0xbf, 0xa6, 0x70, 0xaf, 0xdc, 0x9e, 0x4d, 0xe2
]);
pub const SPEC_a968adc729e1: BindingSpec = BindingSpec::new(
  ID_a968adc729e1,
  BindingKind::Virtual,
  ABI_a968adc729e1,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_a968adc729e1 {
  const SPEC: BindingSpec = SPEC_a968adc729e1;
}

pub struct Binding_60924713e18c;
pub const ID_60924713e18c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "ApplySettings",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.ApplySettings"
);
pub const ABI_60924713e18c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x20, 0x80, 0x4a, 0xfc, 0x01, 0xdc, 0x05, 0xc1, 0xcb, 0x84, 0xf6, 0xb3, 0xe3, 0xdb, 0x4c, 0x42, 0xa7, 0xe8,
  0x2b, 0xfa, 0x91, 0x42, 0xc1, 0x5b, 0x25, 0x1a, 0xa2, 0x38, 0xed, 0x03, 0xcf
]);
pub const SPEC_60924713e18c: BindingSpec = BindingSpec::new(
  ID_60924713e18c,
  BindingKind::Virtual,
  ABI_60924713e18c,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_60924713e18c {
  const SPEC: BindingSpec = SPEC_60924713e18c;
}

pub struct Binding_80710d2432e9;
pub const ID_80710d2432e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "ClearPadData",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.ClearPadData"
);
pub const ABI_80710d2432e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x42, 0x3e, 0x6b, 0xd8, 0xd2, 0xd8, 0x5f, 0xd9, 0xa5, 0x62, 0x5b, 0xac, 0x23, 0x0d, 0x6e, 0x4e, 0x74, 0x44,
  0x57, 0xa9, 0x6f, 0x54, 0x2f, 0xf6, 0xa5, 0xad, 0xb8, 0x0f, 0x30, 0x16, 0x19
]);
pub const SPEC_80710d2432e9: BindingSpec = BindingSpec::new(
  ID_80710d2432e9,
  BindingKind::Virtual,
  ABI_80710d2432e9,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_80710d2432e9 {
  const SPEC: BindingSpec = SPEC_80710d2432e9;
}

pub struct Binding_81457e5f140b;
pub const ID_81457e5f140b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Input",
  "PadDeviceInterface",
  "Deinitialize",
  "M:FFXIVClientStructs.FFXIV.Client.System.Input.PadDeviceInterface.Deinitialize"
);
pub const ABI_81457e5f140b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0xff, 0xc6, 0xc6, 0x82, 0xcf, 0xc9, 0x54, 0x46, 0xeb, 0xea, 0xfc, 0xc0, 0x1a, 0x46, 0xea, 0xab, 0x3c, 0xa3,
  0x0c, 0x7c, 0xe2, 0x75, 0xc1, 0x25, 0xf5, 0xcc, 0x66, 0x7c, 0xfd, 0x1c, 0x9f
]);
pub const SPEC_81457e5f140b: BindingSpec = BindingSpec::new(
  ID_81457e5f140b,
  BindingKind::Virtual,
  ABI_81457e5f140b,
  super::layouts_011::Layout_90c72c3fffcd
);
impl Binding for Binding_81457e5f140b {
  const SPEC: BindingSpec = SPEC_81457e5f140b;
}
