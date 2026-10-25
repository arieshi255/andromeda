#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_787110b102e3;
pub const ID_787110b102e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "IManagerBase",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.IManagerBase.Update(System.Single*)"
);
pub const ABI_787110b102e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0x31, 0x5c, 0x7f, 0x9f, 0xf9, 0x80, 0x71, 0xd8, 0xb1, 0x95, 0xa3, 0xd1, 0x09, 0x00, 0x21, 0x44, 0xea, 0xfa,
  0xa7, 0xe9, 0x3e, 0x0d, 0x6b, 0xd6, 0x3e, 0x55, 0x58, 0xeb, 0x23, 0x6f, 0x68
]);
pub const SPEC_787110b102e3: BindingSpec = BindingSpec::new(
  ID_787110b102e3,
  BindingKind::Virtual,
  ABI_787110b102e3,
  super::layouts_009::Layout_af67014cf576
);
impl Binding for Binding_787110b102e3 {
  const SPEC: BindingSpec = SPEC_787110b102e3;
}

pub struct Binding_223541626207;
pub const ID_223541626207: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "CharacterLayoutInstance",
  "GetBaseId",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.CharacterLayoutInstance.GetBaseId~System.UInt32"
);
pub const ABI_223541626207: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x5b, 0x8a, 0x54, 0xc6, 0x20, 0x18, 0x58, 0xf2, 0x32, 0x4c, 0xe0, 0x5f, 0xb9, 0x63, 0x5b, 0x83, 0x2b, 0xfd,
  0xb6, 0x80, 0xf3, 0x19, 0x0f, 0x59, 0xf1, 0xf0, 0xdf, 0x41, 0xed, 0x7f, 0xd8
]);
pub const SPEC_223541626207: BindingSpec = BindingSpec::new(
  ID_223541626207,
  BindingKind::Virtual,
  ABI_223541626207,
  super::layouts_009::Layout_5dde5751b0d9
);
impl Binding for Binding_223541626207 {
  const SPEC: BindingSpec = SPEC_223541626207;
}

pub struct Binding_5436c050aca1;
pub const ID_5436c050aca1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "CharacterLayoutInstance",
  "GetCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.CharacterLayoutInstance.GetCharacter~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_5436c050aca1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x05, 0x0e, 0xb5, 0x63, 0x92, 0xc3, 0x32, 0x5d, 0x71, 0x8a, 0xea, 0x35, 0xcb, 0x24, 0xf4, 0x7a, 0xf3, 0x82,
  0xee, 0xa9, 0xdb, 0xa1, 0x75, 0x1d, 0x64, 0x4d, 0x0e, 0x32, 0xf6, 0x1e, 0xb1
]);
pub const SPEC_5436c050aca1: BindingSpec = BindingSpec::new(
  ID_5436c050aca1,
  BindingKind::Virtual,
  ABI_5436c050aca1,
  super::layouts_009::Layout_5dde5751b0d9
);
impl Binding for Binding_5436c050aca1 {
  const SPEC: BindingSpec = SPEC_5436c050aca1;
}

pub struct Binding_759ea89f13ba;
pub const ID_759ea89f13ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "CharacterLayoutInstance",
  "GetNameId",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.CharacterLayoutInstance.GetNameId~System.UInt32"
);
pub const ABI_759ea89f13ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcb, 0x74, 0xa3, 0x28, 0x00, 0x90, 0x81, 0xd0, 0x8a, 0x47, 0x0a, 0x24, 0x3f, 0x7d, 0x8b, 0x8d, 0xc0, 0x65, 0xc6,
  0xe6, 0xe5, 0x9f, 0x4f, 0xdb, 0x3b, 0xdf, 0x00, 0x81, 0x4f, 0x63, 0xd7, 0x24
]);
pub const SPEC_759ea89f13ba: BindingSpec = BindingSpec::new(
  ID_759ea89f13ba,
  BindingKind::Virtual,
  ABI_759ea89f13ba,
  super::layouts_009::Layout_5dde5751b0d9
);
impl Binding for Binding_759ea89f13ba {
  const SPEC: BindingSpec = SPEC_759ea89f13ba;
}

pub struct Binding_bec54e347c54;
pub const ID_bec54e347c54: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "CharacterLayoutInstance",
  "GetObjectIndex",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.CharacterLayoutInstance.GetObjectIndex~System.Int32"
);
pub const ABI_bec54e347c54: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xc1, 0xfb, 0x6b, 0x3f, 0x59, 0x82, 0xe6, 0x41, 0x32, 0x20, 0x81, 0x58, 0x9d, 0x2c, 0x0d, 0xf1, 0x5f, 0xd7,
  0xad, 0xa6, 0xbe, 0xf3, 0x06, 0xc3, 0x09, 0x0a, 0x90, 0x3e, 0x04, 0x7a, 0x82
]);
pub const SPEC_bec54e347c54: BindingSpec = BindingSpec::new(
  ID_bec54e347c54,
  BindingKind::Virtual,
  ABI_bec54e347c54,
  super::layouts_009::Layout_5dde5751b0d9
);
impl Binding for Binding_bec54e347c54 {
  const SPEC: BindingSpec = SPEC_bec54e347c54;
}

pub struct Binding_077b5fca1f73;
pub const ID_077b5fca1f73: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "CharacterLayoutInstance",
  "GetQuantizedPosition",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.CharacterLayoutInstance.GetQuantizedPosition~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.QuantizedCharacterPosition*"
);
pub const ABI_077b5fca1f73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0xf8, 0x3e, 0x95, 0x77, 0x0c, 0xc6, 0x55, 0x49, 0xc5, 0xc8, 0x1d, 0xcb, 0x3d, 0xc9, 0xa2, 0x09, 0xf6, 0xfa,
  0x8b, 0xe9, 0xa9, 0x5f, 0xc2, 0xe2, 0x60, 0x4b, 0x23, 0x70, 0x5b, 0x67, 0x25
]);
pub const SPEC_077b5fca1f73: BindingSpec = BindingSpec::new(
  ID_077b5fca1f73,
  BindingKind::Virtual,
  ABI_077b5fca1f73,
  super::layouts_009::Layout_5dde5751b0d9
);
impl Binding for Binding_077b5fca1f73 {
  const SPEC: BindingSpec = SPEC_077b5fca1f73;
}

pub struct Binding_7d0fc193b858;
pub const ID_7d0fc193b858: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "LayerManager",
  "CreateTimelineInstance",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.LayerManager.CreateTimelineInstance(FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.SharedGroupLayoutInstance*,System.Int32,System.Int32,System.Byte,System.Byte,FFXIVClientStructs.FFXIV.Client.LayoutEngine.FileSceneTimeline*,FFXIVClientStructs.FFXIV.Client.System.Scheduler.Instance.LayoutSharedGroupObject*)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Group.TimeLineLayoutInstance*"
);
pub const ABI_7d0fc193b858: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0x21, 0x21, 0xe2, 0x10, 0xb4, 0x07, 0x84, 0x09, 0x32, 0xa5, 0xce, 0x19, 0x19, 0xc7, 0x33, 0xb0, 0x45, 0xa4,
  0xba, 0x09, 0xac, 0xa1, 0x2d, 0x86, 0x7e, 0xc5, 0xa7, 0x51, 0x97, 0x27, 0x8b
]);
pub const SPEC_7d0fc193b858: BindingSpec = BindingSpec::new(
  ID_7d0fc193b858,
  BindingKind::Direct,
  ABI_7d0fc193b858,
  super::layouts_009::Layout_5d47216d23f3
);
impl Binding for Binding_7d0fc193b858 {
  const SPEC: BindingSpec = SPEC_7d0fc193b858;
}

pub struct Binding_456a1cd48512;
pub const ID_456a1cd48512: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer",
  "TriggerBoxLayoutInstance",
  "GetLayerMask",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Layer.TriggerBoxLayoutInstance.GetLayerMask~System.UInt64"
);
pub const ABI_456a1cd48512: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9f, 0xcc, 0x41, 0xd0, 0xf0, 0x44, 0x7d, 0xcd, 0x6f, 0xdb, 0x5d, 0x10, 0x03, 0x26, 0x02, 0x29, 0x85, 0xc6, 0xef,
  0xbe, 0x6b, 0x9f, 0xb6, 0x71, 0xe8, 0x5a, 0x27, 0x1c, 0x5e, 0x94, 0xef, 0x46
]);
pub const SPEC_456a1cd48512: BindingSpec = BindingSpec::new(
  ID_456a1cd48512,
  BindingKind::Virtual,
  ABI_456a1cd48512,
  super::layouts_009::Layout_ac98e7e92151
);
impl Binding for Binding_456a1cd48512 {
  const SPEC: BindingSpec = SPEC_456a1cd48512;
}

pub struct Binding_4d41291a8a04;
pub const ID_4d41291a8a04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutManager",
  "SetActiveFestivals",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutManager.SetActiveFestivals(FFXIVClientStructs.FFXIV.Client.Game.GameMain.Festival*)"
);
pub const ABI_4d41291a8a04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0xc6, 0xd1, 0xd7, 0x22, 0x57, 0x51, 0x72, 0xd0, 0x35, 0x7a, 0xcb, 0x2e, 0x17, 0x9f, 0xbd, 0x6a, 0x2d, 0x2e,
  0x40, 0x58, 0xf0, 0x33, 0xfb, 0x63, 0x00, 0x42, 0xc5, 0x2d, 0x37, 0x20, 0x7f
]);
pub const SPEC_4d41291a8a04: BindingSpec = BindingSpec::new(
  ID_4d41291a8a04,
  BindingKind::Direct,
  ABI_4d41291a8a04,
  super::layouts_009::Layout_c8b4f1a888e3
);
impl Binding for Binding_4d41291a8a04 {
  const SPEC: BindingSpec = SPEC_4d41291a8a04;
}

pub struct Binding_65673ebdf905;
pub const ID_65673ebdf905: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutManager",
  "SetOutdoorPlotExterior",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutManager.SetOutdoorPlotExterior(System.Int32,FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotExteriorData*,)"
);
pub const ABI_65673ebdf905: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[CallbackContract::new(
  2,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0xcc, 0x3a, 0x75, 0x28, 0xee, 0xee, 0x1d, 0x43, 0x31, 0x9b, 0x1a, 0xb6, 0x37, 0x6e, 0x0b, 0xc3, 0x32, 0x34, 0x8f,
  0x0b, 0x28, 0xce, 0x84, 0x8e, 0x11, 0x59, 0x17, 0x33, 0x17, 0xcd, 0x11, 0xa9
]);
pub const SPEC_65673ebdf905: BindingSpec = BindingSpec::new(
  ID_65673ebdf905,
  BindingKind::Direct,
  ABI_65673ebdf905,
  super::layouts_009::Layout_c8b4f1a888e3
);
impl Binding for Binding_65673ebdf905 {
  const SPEC: BindingSpec = SPEC_65673ebdf905;
}

pub struct Binding_c2fc6dc726a3;
pub const ID_c2fc6dc726a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutWorld",
  "AddRsfEntry",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld.AddRsfEntry(System.UInt64,System.Byte*)~System.Boolean"
);
pub const ABI_c2fc6dc726a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x7a, 0x54, 0x33, 0x63, 0x21, 0xcf, 0x65, 0xe8, 0x76, 0xa6, 0x4a, 0x95, 0xd6, 0xcd, 0x50, 0x77, 0x93, 0xdb,
  0x31, 0x6e, 0x7d, 0xf7, 0xcf, 0xe2, 0xe1, 0x1e, 0x14, 0x18, 0x0e, 0x12, 0xd8
]);
pub const SPEC_c2fc6dc726a3: BindingSpec = BindingSpec::new(
  ID_c2fc6dc726a3,
  BindingKind::Direct,
  ABI_c2fc6dc726a3,
  super::layouts_009::Layout_e70ac1e3012e
);
impl Binding for Binding_c2fc6dc726a3 {
  const SPEC: BindingSpec = SPEC_c2fc6dc726a3;
}

pub struct Binding_a93537496b04;
pub const ID_a93537496b04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutWorld",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld.Instance~FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld*"
);
pub const ABI_a93537496b04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0e, 0xd2, 0x49, 0x53, 0x1c, 0x85, 0xd8, 0xb1, 0xf9, 0xef, 0x3f, 0x3b, 0xda, 0x52, 0x56, 0x46, 0x13, 0x71, 0x8e,
  0x6a, 0xc4, 0x63, 0x17, 0xbc, 0x0d, 0x2a, 0xe3, 0x2b, 0x8c, 0x59, 0xc6, 0x7d
]);
pub const SPEC_a93537496b04: BindingSpec = BindingSpec::new(
  ID_a93537496b04,
  BindingKind::Static,
  ABI_a93537496b04,
  super::layouts_009::Layout_e70ac1e3012e
);
impl Binding for Binding_a93537496b04 {
  const SPEC: BindingSpec = SPEC_a93537496b04;
}

pub struct Binding_28603368d54d;
pub const ID_28603368d54d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutWorld",
  "ResolveRsfEntry",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld.ResolveRsfEntry(System.UInt64)~System.Byte*"
);
pub const ABI_28603368d54d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x78, 0xfa, 0x6c, 0x8b, 0xef, 0x2d, 0xb4, 0xf7, 0xd0, 0x41, 0x08, 0x16, 0xc8, 0x5e, 0x03, 0x2b, 0x4b, 0xc5,
  0x30, 0xbc, 0x0b, 0xe6, 0xf1, 0x53, 0x19, 0xf0, 0xd9, 0xd7, 0xe9, 0x6b, 0xbe
]);
pub const SPEC_28603368d54d: BindingSpec = BindingSpec::new(
  ID_28603368d54d,
  BindingKind::Direct,
  ABI_28603368d54d,
  super::layouts_009::Layout_e70ac1e3012e
);
impl Binding for Binding_28603368d54d {
  const SPEC: BindingSpec = SPEC_28603368d54d;
}

pub struct Binding_4b3ae6de1522;
pub const ID_4b3ae6de1522: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutWorld",
  "SetInteriorFixture",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld.SetInteriorFixture(System.UInt32,System.UInt32,System.Int16,System.Int32,System.SByte)~System.Int32"
);
pub const ABI_4b3ae6de1522: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x18, 0xaf, 0x99, 0xe9, 0xb1, 0xb6, 0x08, 0xa2, 0x2b, 0x8b, 0x5a, 0xae, 0xef, 0xb0, 0x03, 0x22, 0x8e, 0x0e,
  0xb9, 0x80, 0xb1, 0x03, 0x9f, 0x98, 0x2c, 0x19, 0x6b, 0x05, 0xde, 0xa6, 0xf7
]);
pub const SPEC_4b3ae6de1522: BindingSpec = BindingSpec::new(
  ID_4b3ae6de1522,
  BindingKind::Direct,
  ABI_4b3ae6de1522,
  super::layouts_009::Layout_e70ac1e3012e
);
impl Binding for Binding_4b3ae6de1522 {
  const SPEC: BindingSpec = SPEC_4b3ae6de1522;
}

pub struct Binding_34af4d4566d0;
pub const ID_34af4d4566d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "LayoutWorld",
  "UnloadPrefetchLayout",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.LayoutWorld.UnloadPrefetchLayout"
);
pub const ABI_34af4d4566d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0xad, 0xfb, 0x4a, 0xb7, 0x06, 0xf5, 0x45, 0xc9, 0xab, 0x49, 0x7f, 0x30, 0x90, 0xed, 0x10, 0xc6, 0x07, 0xa9,
  0x6c, 0xfd, 0xd9, 0xfc, 0xf5, 0xd8, 0x66, 0x98, 0x36, 0x3a, 0x29, 0xef, 0xd3
]);
pub const SPEC_34af4d4566d0: BindingSpec = BindingSpec::new(
  ID_34af4d4566d0,
  BindingKind::Direct,
  ABI_34af4d4566d0,
  super::layouts_009::Layout_e70ac1e3012e
);
impl Binding for Binding_34af4d4566d0 {
  const SPEC: BindingSpec = SPEC_34af4d4566d0;
}

pub struct Binding_8587032fd3fb;
pub const ID_8587032fd3fb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node",
  "ChildNodeContainer",
  "ApplyTransforms",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeContainer.ApplyTransforms"
);
pub const ABI_8587032fd3fb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x4d, 0xfb, 0x3d, 0xc0, 0x34, 0x4c, 0x5c, 0x1f, 0x47, 0x2e, 0x89, 0x6c, 0x47, 0x8f, 0x79, 0x4a, 0x37, 0xb1,
  0xf8, 0x2f, 0x42, 0xe3, 0x54, 0x2c, 0x49, 0x70, 0x32, 0xbb, 0x44, 0xdb, 0x6c
]);
pub const SPEC_8587032fd3fb: BindingSpec = BindingSpec::new(
  ID_8587032fd3fb,
  BindingKind::Direct,
  ABI_8587032fd3fb,
  super::layouts_009::Layout_295872d3c25f
);
impl Binding for Binding_8587032fd3fb {
  const SPEC: BindingSpec = SPEC_8587032fd3fb;
}

pub struct Binding_75566dd82882;
pub const ID_75566dd82882: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node",
  "ChildNodeContainer",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeContainer.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeContainer*"
);
pub const ABI_75566dd82882: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0x7f, 0xa1, 0x61, 0x61, 0x54, 0x8e, 0x8b, 0x56, 0x6d, 0xe6, 0x3e, 0x7d, 0x75, 0x95, 0x6c, 0xf1, 0x0c, 0xdf,
  0xb6, 0x1b, 0xb2, 0x29, 0x37, 0xcb, 0x24, 0xc6, 0x2a, 0x2a, 0x0d, 0xa4, 0x3c
]);
pub const SPEC_75566dd82882: BindingSpec = BindingSpec::new(
  ID_75566dd82882,
  BindingKind::Virtual,
  ABI_75566dd82882,
  super::layouts_009::Layout_295872d3c25f
);
impl Binding for Binding_75566dd82882 {
  const SPEC: BindingSpec = SPEC_75566dd82882;
}

pub struct Binding_1ad1ced1ae8c;
pub const ID_1ad1ced1ae8c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node",
  "ChildNodeContainer",
  "SetCollidersActive",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeContainer.SetCollidersActive(System.Boolean)"
);
pub const ABI_1ad1ced1ae8c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x65, 0x82, 0xc0, 0x2b, 0x24, 0x15, 0xd0, 0x70, 0x34, 0xe4, 0x0d, 0xd7, 0x1f, 0x5d, 0x4b, 0x96, 0x68, 0xfc,
  0x21, 0x30, 0xe4, 0xba, 0x37, 0x4e, 0xc6, 0x69, 0x22, 0x96, 0x90, 0x23, 0xa1
]);
pub const SPEC_1ad1ced1ae8c: BindingSpec = BindingSpec::new(
  ID_1ad1ced1ae8c,
  BindingKind::Direct,
  ABI_1ad1ced1ae8c,
  super::layouts_009::Layout_295872d3c25f
);
impl Binding for Binding_1ad1ced1ae8c {
  const SPEC: BindingSpec = SPEC_1ad1ced1ae8c;
}

pub struct Binding_7c67f636f2b3;
pub const ID_7c67f636f2b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node",
  "ChildNodeInstance",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeInstance.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.LayoutEngine.Node.ChildNodeInstance*"
);
pub const ABI_7c67f636f2b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x3f, 0xee, 0xcf, 0xe0, 0x24, 0x2a, 0x46, 0x42, 0x50, 0x44, 0x63, 0x5e, 0x47, 0xd3, 0xb8, 0x51, 0xc2, 0x61,
  0xe9, 0xf1, 0xa0, 0x7f, 0xfe, 0xec, 0x09, 0xfa, 0x9a, 0x68, 0xf8, 0x15, 0x25
]);
pub const SPEC_7c67f636f2b3: BindingSpec = BindingSpec::new(
  ID_7c67f636f2b3,
  BindingKind::Virtual,
  ABI_7c67f636f2b3,
  super::layouts_009::Layout_6dd716c16591
);
impl Binding for Binding_7c67f636f2b3 {
  const SPEC: BindingSpec = SPEC_7c67f636f2b3;
}

pub struct Binding_d3df26f5d7f7;
pub const ID_d3df26f5d7f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "OutdoorAreaLayoutData",
  "SetFixture",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorAreaLayoutData.SetFixture(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_d3df26f5d7f7: AbiContract = AbiContract::new(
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
  0x74, 0x57, 0xbf, 0x6a, 0xd9, 0xc9, 0x1a, 0x74, 0x7c, 0x34, 0xb7, 0xb2, 0x85, 0xe9, 0x8d, 0xa9, 0x14, 0xa5, 0x6c,
  0x21, 0x94, 0x51, 0x05, 0xb5, 0xa6, 0x07, 0xb4, 0x4f, 0x6a, 0x37, 0x41, 0x55
]);
pub const SPEC_d3df26f5d7f7: BindingSpec = BindingSpec::new(
  ID_d3df26f5d7f7,
  BindingKind::Direct,
  ABI_d3df26f5d7f7,
  super::layouts_009::Layout_d31ececbbcd6
);
impl Binding for Binding_d3df26f5d7f7 {
  const SPEC: BindingSpec = SPEC_d3df26f5d7f7;
}

pub struct Binding_e8e747497b17;
pub const ID_e8e747497b17: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "OutdoorAreaLayoutData",
  "SetFixtureStain",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorAreaLayoutData.SetFixtureStain(System.UInt32,System.UInt32,System.Byte)"
);
pub const ABI_e8e747497b17: AbiContract = AbiContract::new(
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
  0x44, 0xc4, 0x7d, 0xae, 0x86, 0x7a, 0x24, 0x5a, 0xa5, 0x32, 0x55, 0xf7, 0x5f, 0xc0, 0xd8, 0xb6, 0xc4, 0xb2, 0x56,
  0x11, 0x9b, 0xfe, 0x6b, 0x63, 0x32, 0x07, 0x10, 0xc8, 0x9d, 0x59, 0x2d, 0x54
]);
pub const SPEC_e8e747497b17: BindingSpec = BindingSpec::new(
  ID_e8e747497b17,
  BindingKind::Direct,
  ABI_e8e747497b17,
  super::layouts_009::Layout_d31ececbbcd6
);
impl Binding for Binding_e8e747497b17 {
  const SPEC: BindingSpec = SPEC_e8e747497b17;
}

pub struct Binding_2abfd10aed6f;
pub const ID_2abfd10aed6f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "OutdoorPlotLayoutData",
  "SetFixture",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotLayoutData.SetFixture(System.UInt32,System.UInt32,System.UInt32)"
);
pub const ABI_2abfd10aed6f: AbiContract = AbiContract::new(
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
  0x99, 0xab, 0xf4, 0x36, 0x94, 0x69, 0xec, 0xa9, 0x9f, 0x2f, 0xcb, 0xb9, 0xaf, 0x12, 0xc2, 0x4a, 0x22, 0xf6, 0x17,
  0x1a, 0xb9, 0x96, 0xa1, 0x37, 0x43, 0x22, 0xe4, 0xd2, 0xc2, 0x2f, 0xc2, 0x72
]);
pub const SPEC_2abfd10aed6f: BindingSpec = BindingSpec::new(
  ID_2abfd10aed6f,
  BindingKind::Direct,
  ABI_2abfd10aed6f,
  super::layouts_009::Layout_3af09176b2b4
);
impl Binding for Binding_2abfd10aed6f {
  const SPEC: BindingSpec = SPEC_2abfd10aed6f;
}

pub struct Binding_1e6603909881;
pub const ID_1e6603909881: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.LayoutEngine",
  "OutdoorPlotLayoutData",
  "SetFixtureStain",
  "M:FFXIVClientStructs.FFXIV.Client.LayoutEngine.OutdoorPlotLayoutData.SetFixtureStain(System.UInt32,System.Byte)"
);
pub const ABI_1e6603909881: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0xf0, 0x08, 0x97, 0x64, 0x61, 0xbe, 0x38, 0xa6, 0x19, 0x8d, 0x4b, 0xc9, 0xb7, 0xa8, 0xc7, 0x63, 0x0d, 0x85,
  0x3f, 0x6c, 0x59, 0x7d, 0xf6, 0x46, 0x40, 0x51, 0x4b, 0x7f, 0xdb, 0x73, 0x9b
]);
pub const SPEC_1e6603909881: BindingSpec = BindingSpec::new(
  ID_1e6603909881,
  BindingKind::Direct,
  ABI_1e6603909881,
  super::layouts_009::Layout_3af09176b2b4
);
impl Binding for Binding_1e6603909881 {
  const SPEC: BindingSpec = SPEC_1e6603909881;
}

pub struct Binding_043ae168ad73;
pub const ID_043ae168ad73: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "NetworkModuleProxy",
  "GetCurrentInstance",
  "M:FFXIVClientStructs.FFXIV.Client.Network.NetworkModuleProxy.GetCurrentInstance~System.Int16"
);
pub const ABI_043ae168ad73: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0x99, 0x14, 0x93, 0x2e, 0xa0, 0xec, 0xaa, 0x8f, 0x05, 0xac, 0x57, 0xf8, 0xf1, 0x87, 0x43, 0xb4, 0xd1, 0x59,
  0x14, 0x2c, 0x82, 0xc2, 0x49, 0x3a, 0x40, 0xd7, 0xc4, 0x76, 0xcf, 0xd4, 0x4b
]);
pub const SPEC_043ae168ad73: BindingSpec = BindingSpec::new(
  ID_043ae168ad73,
  BindingKind::Direct,
  ABI_043ae168ad73,
  super::layouts_010::Layout_573894eb6546
);
impl Binding for Binding_043ae168ad73 {
  const SPEC: BindingSpec = SPEC_043ae168ad73;
}

pub struct Binding_e1e851b2b832;
pub const ID_e1e851b2b832: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "NetworkModuleProxy",
  "IsInCrossWorldDuty",
  "M:FFXIVClientStructs.FFXIV.Client.Network.NetworkModuleProxy.IsInCrossWorldDuty~System.Boolean"
);
pub const ABI_e1e851b2b832: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0x39, 0x85, 0x94, 0xf1, 0x43, 0xf7, 0x3c, 0x0f, 0x67, 0xc9, 0xa3, 0xff, 0xd0, 0x58, 0xd7, 0x94, 0xe4, 0x06,
  0x59, 0x22, 0x75, 0xb6, 0x15, 0xf0, 0xec, 0xf2, 0x2b, 0x1b, 0xbb, 0x03, 0xb8
]);
pub const SPEC_e1e851b2b832: BindingSpec = BindingSpec::new(
  ID_e1e851b2b832,
  BindingKind::Direct,
  ABI_e1e851b2b832,
  super::layouts_010::Layout_573894eb6546
);
impl Binding for Binding_e1e851b2b832 {
  const SPEC: BindingSpec = SPEC_e1e851b2b832;
}

pub struct Binding_2dc04b951760;
pub const ID_2dc04b951760: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleAchievementsPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleAchievementsPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.AchievementsPacket*)"
);
pub const ABI_2dc04b951760: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0x2e, 0x16, 0x8c, 0x3b, 0xfa, 0xae, 0x9e, 0x31, 0xf4, 0x57, 0x65, 0xe1, 0xf9, 0x61, 0x6e, 0x88, 0x5c, 0x4b,
  0x79, 0xd8, 0x04, 0xcf, 0x9d, 0x41, 0x7c, 0x4f, 0x4f, 0xe3, 0xc8, 0x41, 0xf4
]);
pub const SPEC_2dc04b951760: BindingSpec = BindingSpec::new(
  ID_2dc04b951760,
  BindingKind::Direct,
  ABI_2dc04b951760,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_2dc04b951760 {
  const SPEC: BindingSpec = SPEC_2dc04b951760;
}

pub struct Binding_69045ac4c313;
pub const ID_69045ac4c313: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleActorCastPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleActorCastPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.ActorCastPacket*)"
);
pub const ABI_69045ac4c313: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0xdb, 0x4e, 0xd2, 0x41, 0x6e, 0xc9, 0xfb, 0x41, 0xa7, 0xda, 0x4f, 0x47, 0x1d, 0xe3, 0x31, 0xc4, 0x23, 0x28,
  0xcb, 0x83, 0xd7, 0x41, 0xc4, 0x5d, 0xbb, 0xb0, 0x27, 0xaa, 0x40, 0xf3, 0xd8
]);
pub const SPEC_69045ac4c313: BindingSpec = BindingSpec::new(
  ID_69045ac4c313,
  BindingKind::Direct,
  ABI_69045ac4c313,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_69045ac4c313 {
  const SPEC: BindingSpec = SPEC_69045ac4c313;
}

pub struct Binding_f619f72999f5;
pub const ID_f619f72999f5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleContentsFinderNotificationPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleContentsFinderNotificationPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.ContentsFinderNotificationPacket*)"
);
pub const ABI_f619f72999f5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xa8, 0xf6, 0x98, 0xf5, 0x07, 0x29, 0x4b, 0xd6, 0x1b, 0x20, 0x2d, 0xbf, 0x34, 0xac, 0x3e, 0xfa, 0x22, 0xcd,
  0x6b, 0x7f, 0x16, 0x8b, 0x6c, 0x04, 0x53, 0x03, 0xf5, 0xd7, 0x6c, 0xcd, 0x05
]);
pub const SPEC_f619f72999f5: BindingSpec = BindingSpec::new(
  ID_f619f72999f5,
  BindingKind::Direct,
  ABI_f619f72999f5,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_f619f72999f5 {
  const SPEC: BindingSpec = SPEC_f619f72999f5;
}

pub struct Binding_ab5c23b9f282;
pub const ID_ab5c23b9f282: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleInventoryItemCurrencyPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleInventoryItemCurrencyPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.InventoryItemCurrencyPacket*)"
);
pub const ABI_ab5c23b9f282: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x74, 0x66, 0xfc, 0x65, 0xce, 0xd5, 0x9e, 0x07, 0x92, 0xab, 0x61, 0x7b, 0x36, 0x72, 0xf2, 0xed, 0xa7, 0xdb, 0xc7,
  0xda, 0x7e, 0x02, 0xbe, 0x7d, 0x7e, 0x9c, 0x9e, 0x5b, 0xc6, 0xd8, 0x0c, 0xb5
]);
pub const SPEC_ab5c23b9f282: BindingSpec = BindingSpec::new(
  ID_ab5c23b9f282,
  BindingKind::Direct,
  ABI_ab5c23b9f282,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_ab5c23b9f282 {
  const SPEC: BindingSpec = SPEC_ab5c23b9f282;
}

pub struct Binding_435226e26346;
pub const ID_435226e26346: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleInventoryItemPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleInventoryItemPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.InventoryItemPacket*)"
);
pub const ABI_435226e26346: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0xca, 0x03, 0x45, 0x15, 0xff, 0x56, 0xa7, 0x14, 0x7c, 0xd8, 0x30, 0x59, 0xdf, 0x8b, 0xc5, 0x1b, 0x97, 0x55,
  0xbd, 0x54, 0x37, 0x8d, 0x6c, 0x29, 0x39, 0x57, 0x4b, 0x6a, 0xa1, 0x31, 0xa5
]);
pub const SPEC_435226e26346: BindingSpec = BindingSpec::new(
  ID_435226e26346,
  BindingKind::Direct,
  ABI_435226e26346,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_435226e26346 {
  const SPEC: BindingSpec = SPEC_435226e26346;
}

pub struct Binding_0919ba96a402;
pub const ID_0919ba96a402: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleInventoryItemSymbolicPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleInventoryItemSymbolicPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.InventoryItemSymbolicPacket*)"
);
pub const ABI_0919ba96a402: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0xaf, 0x19, 0x5e, 0x0a, 0x7d, 0x8c, 0xf7, 0x3a, 0x34, 0x72, 0x7a, 0x88, 0x66, 0x4e, 0x39, 0xdc, 0xb5, 0x0b,
  0x91, 0x04, 0x1d, 0x1b, 0x73, 0x65, 0x22, 0xaa, 0xb2, 0xd3, 0x12, 0xa9, 0x17
]);
pub const SPEC_0919ba96a402: BindingSpec = BindingSpec::new(
  ID_0919ba96a402,
  BindingKind::Direct,
  ABI_0919ba96a402,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_0919ba96a402 {
  const SPEC: BindingSpec = SPEC_0919ba96a402;
}

pub struct Binding_9465a3185581;
pub const ID_9465a3185581: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleInventoryItemUpdatePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleInventoryItemUpdatePacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.InventoryItemPacket*)"
);
pub const ABI_9465a3185581: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0x9a, 0x29, 0x5b, 0x4d, 0x61, 0x1b, 0x48, 0xfa, 0xb5, 0x96, 0x3e, 0xe5, 0xe0, 0x90, 0xd1, 0x32, 0x88, 0x30,
  0xf5, 0x8d, 0xb5, 0x5b, 0x98, 0xa2, 0xe3, 0xf7, 0xd3, 0x23, 0x65, 0xaf, 0xeb
]);
pub const SPEC_9465a3185581: BindingSpec = BindingSpec::new(
  ID_9465a3185581,
  BindingKind::Direct,
  ABI_9465a3185581,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_9465a3185581 {
  const SPEC: BindingSpec = SPEC_9465a3185581;
}

pub struct Binding_446705b523b2;
pub const ID_446705b523b2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleMapEffectPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleMapEffectPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.MapEffectPacket*)"
);
pub const ABI_446705b523b2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x19, 0xff, 0x4a, 0x16, 0x6c, 0x62, 0xf3, 0x2f, 0x45, 0x6b, 0xcf, 0x07, 0x8b, 0x1a, 0x94, 0x09, 0xe9, 0xe6,
  0x42, 0x75, 0xea, 0xfd, 0xa1, 0x5a, 0xa3, 0x95, 0x03, 0x85, 0xe3, 0x61, 0xad
]);
pub const SPEC_446705b523b2: BindingSpec = BindingSpec::new(
  ID_446705b523b2,
  BindingKind::Direct,
  ABI_446705b523b2,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_446705b523b2 {
  const SPEC: BindingSpec = SPEC_446705b523b2;
}

pub struct Binding_e5b7f8291caf;
pub const ID_e5b7f8291caf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleMarketBoardItemRequestStartPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleMarketBoardItemRequestStartPacket(System.UInt32,System.IntPtr)"
);
pub const ABI_e5b7f8291caf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x78, 0xc6, 0x8f, 0x34, 0x4e, 0x9f, 0x08, 0xc5, 0x0d, 0xf9, 0xf6, 0xa6, 0x02, 0xd7, 0x4f, 0x0f, 0xaf, 0xd0,
  0xf9, 0xa6, 0x9d, 0x43, 0xb9, 0x66, 0x9a, 0x54, 0x87, 0xe5, 0x35, 0xf2, 0x47
]);
pub const SPEC_e5b7f8291caf: BindingSpec = BindingSpec::new(
  ID_e5b7f8291caf,
  BindingKind::Direct,
  ABI_e5b7f8291caf,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_e5b7f8291caf {
  const SPEC: BindingSpec = SPEC_e5b7f8291caf;
}

pub struct Binding_9c67d9517973;
pub const ID_9c67d9517973: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleMarketBoardPurchasePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleMarketBoardPurchasePacket(System.UInt32,System.IntPtr)"
);
pub const ABI_9c67d9517973: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x0f, 0x92, 0x5a, 0x68, 0x06, 0xb0, 0xf2, 0x5e, 0xdb, 0x67, 0xc6, 0xc8, 0x93, 0x03, 0x20, 0x8d, 0x2a, 0xe4,
  0xdd, 0x6e, 0x18, 0xd1, 0x63, 0x4c, 0x97, 0x61, 0x78, 0x91, 0x16, 0x8b, 0x49
]);
pub const SPEC_9c67d9517973: BindingSpec = BindingSpec::new(
  ID_9c67d9517973,
  BindingKind::Direct,
  ABI_9c67d9517973,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_9c67d9517973 {
  const SPEC: BindingSpec = SPEC_9c67d9517973;
}

pub struct Binding_bb92e98d171e;
pub const ID_bb92e98d171e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandlePrepareZoningPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandlePrepareZoningPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.PrepareZoningPacket*,System.Byte)"
);
pub const ABI_bb92e98d171e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0x0f, 0xad, 0xe0, 0x94, 0xf2, 0x90, 0x88, 0x51, 0x14, 0x0c, 0x93, 0x6a, 0xf8, 0x70, 0xdf, 0x94, 0x4a, 0x5b,
  0x4b, 0x6d, 0x1c, 0xb8, 0xc2, 0x7c, 0xd9, 0x28, 0xf5, 0x12, 0x01, 0x44, 0x0d
]);
pub const SPEC_bb92e98d171e: BindingSpec = BindingSpec::new(
  ID_bb92e98d171e,
  BindingKind::Direct,
  ABI_bb92e98d171e,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_bb92e98d171e {
  const SPEC: BindingSpec = SPEC_bb92e98d171e;
}

pub struct Binding_42ae46725d9a;
pub const ID_42ae46725d9a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleQueueInfoStatePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleQueueInfoStatePacket(FFXIVClientStructs.FFXIV.Client.Game.Network.QueueInfoStatePacket*)"
);
pub const ABI_42ae46725d9a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe7, 0xe8, 0x02, 0xdf, 0x5e, 0x72, 0x81, 0x7f, 0x17, 0x02, 0xa0, 0xb4, 0xc3, 0xe5, 0xd6, 0xc6, 0xf0, 0x6c, 0xbc,
  0x0c, 0x50, 0x38, 0xc1, 0x47, 0x8b, 0xd8, 0x79, 0xf3, 0xb1, 0xc9, 0xff, 0xc0
]);
pub const SPEC_42ae46725d9a: BindingSpec = BindingSpec::new(
  ID_42ae46725d9a,
  BindingKind::Direct,
  ABI_42ae46725d9a,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_42ae46725d9a {
  const SPEC: BindingSpec = SPEC_42ae46725d9a;
}

pub struct Binding_a3c68f009dc2;
pub const ID_a3c68f009dc2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleQueueUpdatePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleQueueUpdatePacket(FFXIVClientStructs.FFXIV.Client.Game.Network.QueueUpdatePacket*)"
);
pub const ABI_a3c68f009dc2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd8, 0x52, 0xd1, 0x43, 0xdd, 0x2f, 0xe1, 0x22, 0x56, 0x4a, 0x89, 0x39, 0x7e, 0x89, 0x8c, 0x09, 0x65, 0x33, 0x3b,
  0x17, 0x85, 0x5e, 0x9e, 0x0e, 0xf4, 0xf6, 0x10, 0x00, 0x0c, 0xd0, 0xa8, 0x0a
]);
pub const SPEC_a3c68f009dc2: BindingSpec = BindingSpec::new(
  ID_a3c68f009dc2,
  BindingKind::Direct,
  ABI_a3c68f009dc2,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_a3c68f009dc2 {
  const SPEC: BindingSpec = SPEC_a3c68f009dc2;
}

pub struct Binding_da2f01171aa7;
pub const ID_da2f01171aa7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSocialPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSocialPacket(System.UInt32,System.IntPtr)"
);
pub const ABI_da2f01171aa7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xc9, 0x27, 0xb0, 0xae, 0xf0, 0x8d, 0x0d, 0x0d, 0xb3, 0xba, 0xd3, 0xd5, 0x1a, 0x0d, 0x3d, 0xd2, 0xb1, 0xb1,
  0xc7, 0x7d, 0xd1, 0xed, 0xb3, 0x12, 0x49, 0x5f, 0xd2, 0x27, 0x76, 0x20, 0xdd
]);
pub const SPEC_da2f01171aa7: BindingSpec = BindingSpec::new(
  ID_da2f01171aa7,
  BindingKind::Direct,
  ABI_da2f01171aa7,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_da2f01171aa7 {
  const SPEC: BindingSpec = SPEC_da2f01171aa7;
}

pub struct Binding_7e4134e7611b;
pub const ID_7e4134e7611b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSpawnNpcPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSpawnNpcPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.SpawnNpcPacket*)"
);
pub const ABI_7e4134e7611b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x34, 0xcf, 0x14, 0x29, 0xc2, 0xc1, 0x59, 0xac, 0x19, 0xdb, 0xfc, 0x32, 0x17, 0xf6, 0xde, 0xd9, 0x5b, 0x51,
  0xad, 0x88, 0xcb, 0xf7, 0x1a, 0xcc, 0xf6, 0xbe, 0x35, 0xdc, 0x35, 0x74, 0x92
]);
pub const SPEC_7e4134e7611b: BindingSpec = BindingSpec::new(
  ID_7e4134e7611b,
  BindingKind::Direct,
  ABI_7e4134e7611b,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_7e4134e7611b {
  const SPEC: BindingSpec = SPEC_7e4134e7611b;
}

pub struct Binding_9ebd0b7b0dda;
pub const ID_9ebd0b7b0dda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSpawnObjectPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSpawnObjectPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.SpawnObjectPacket*)"
);
pub const ABI_9ebd0b7b0dda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x47, 0xb8, 0x46, 0x6d, 0xad, 0x29, 0xb6, 0xe5, 0xd6, 0xee, 0x43, 0x31, 0x91, 0xb6, 0xab, 0x1a, 0x3b, 0xc4,
  0x2e, 0x2e, 0xfe, 0x15, 0xfe, 0x57, 0xe2, 0x7f, 0xac, 0xc0, 0xca, 0x19, 0xab
]);
pub const SPEC_9ebd0b7b0dda: BindingSpec = BindingSpec::new(
  ID_9ebd0b7b0dda,
  BindingKind::Direct,
  ABI_9ebd0b7b0dda,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_9ebd0b7b0dda {
  const SPEC: BindingSpec = SPEC_9ebd0b7b0dda;
}

pub struct Binding_8520a287d693;
pub const ID_8520a287d693: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSpawnPlayerPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSpawnPlayerPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.SpawnPlayerPacket*)"
);
pub const ABI_8520a287d693: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x05, 0x14, 0x64, 0xfb, 0xb4, 0xcb, 0x36, 0xde, 0x39, 0xc1, 0xb0, 0xa2, 0xb0, 0xd8, 0x1a, 0xd5, 0x3c, 0x4e, 0x75,
  0x5f, 0x27, 0x07, 0x37, 0x7d, 0xd4, 0x1b, 0x31, 0x9e, 0x60, 0xf8, 0x3b, 0x4f
]);
pub const SPEC_8520a287d693: BindingSpec = BindingSpec::new(
  ID_8520a287d693,
  BindingKind::Direct,
  ABI_8520a287d693,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_8520a287d693 {
  const SPEC: BindingSpec = SPEC_8520a287d693;
}

pub struct Binding_0e301fe3b0f4;
pub const ID_0e301fe3b0f4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSpawnTreasurePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSpawnTreasurePacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.SpawnTreasurePacket*)"
);
pub const ABI_0e301fe3b0f4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x29, 0xcd, 0xff, 0x74, 0x9b, 0x47, 0x50, 0xa9, 0x6a, 0xe5, 0xff, 0x56, 0x15, 0xdb, 0x77, 0x94, 0x0b, 0x50,
  0x55, 0xe9, 0x56, 0x51, 0x41, 0x22, 0x45, 0x02, 0xb9, 0x85, 0x49, 0x84, 0x60
]);
pub const SPEC_0e301fe3b0f4: BindingSpec = BindingSpec::new(
  ID_0e301fe3b0f4,
  BindingKind::Direct,
  ABI_0e301fe3b0f4,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_0e301fe3b0f4 {
  const SPEC: BindingSpec = SPEC_0e301fe3b0f4;
}

pub struct Binding_66d8f1bdab56;
pub const ID_66d8f1bdab56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleSpectatorListPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleSpectatorListPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.SpectatorListPacket*)"
);
pub const ABI_66d8f1bdab56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0x72, 0xfc, 0x9e, 0x8a, 0xa2, 0x99, 0xb1, 0x47, 0x53, 0xf7, 0x3f, 0xb9, 0x68, 0x2c, 0x5d, 0x8c, 0x0b, 0x9e,
  0x2d, 0x12, 0xd2, 0xdd, 0x23, 0x49, 0xa1, 0xff, 0xe0, 0xb7, 0x19, 0xc6, 0x8a
]);
pub const SPEC_66d8f1bdab56: BindingSpec = BindingSpec::new(
  ID_66d8f1bdab56,
  BindingKind::Direct,
  ABI_66d8f1bdab56,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_66d8f1bdab56 {
  const SPEC: BindingSpec = SPEC_66d8f1bdab56;
}

pub struct Binding_7e9045b45fc0;
pub const ID_7e9045b45fc0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "HandleZoneInitPacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.HandleZoneInitPacket(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Network.ZoneInitPacket*,System.Byte)"
);
pub const ABI_7e9045b45fc0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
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
  0xdc, 0xeb, 0x6d, 0x2a, 0x56, 0x08, 0x5a, 0xfc, 0x6d, 0x41, 0x5e, 0xf1, 0xd3, 0xe2, 0xd0, 0x57, 0x5b, 0x63, 0x32,
  0x88, 0x76, 0x5e, 0xd4, 0x5c, 0x22, 0xe4, 0x95, 0x5c, 0xca, 0xc1, 0xea, 0xad
]);
pub const SPEC_7e9045b45fc0: BindingSpec = BindingSpec::new(
  ID_7e9045b45fc0,
  BindingKind::Direct,
  ABI_7e9045b45fc0,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_7e9045b45fc0 {
  const SPEC: BindingSpec = SPEC_7e9045b45fc0;
}

pub struct Binding_4848d835d158;
pub const ID_4848d835d158: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Network",
  "PacketDispatcher",
  "OnReceivePacket",
  "M:FFXIVClientStructs.FFXIV.Client.Network.PacketDispatcher.OnReceivePacket(System.UInt32,System.IntPtr)"
);
pub const ABI_4848d835d158: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfe, 0x21, 0xee, 0x49, 0x5c, 0x48, 0x54, 0x8d, 0x46, 0xc6, 0xea, 0xd5, 0x4f, 0xe4, 0x27, 0x35, 0x7b, 0xa5, 0x66,
  0xf3, 0xd3, 0x2a, 0x35, 0x37, 0xe1, 0xa1, 0xa5, 0x1b, 0x08, 0x1c, 0xd5, 0xdb
]);
pub const SPEC_4848d835d158: BindingSpec = BindingSpec::new(
  ID_4848d835d158,
  BindingKind::Virtual,
  ABI_4848d835d158,
  super::layouts_010::Layout_216a5fc03823
);
impl Binding for Binding_4848d835d158 {
  const SPEC: BindingSpec = SPEC_4848d835d158;
}

pub struct Binding_a7ad0b3b5707;
pub const ID_a7ad0b3b5707: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetElapsedTime",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetElapsedTime~System.Single"
);
pub const ABI_a7ad0b3b5707: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0x59, 0x14, 0xae, 0x31, 0xce, 0xa3, 0x3f, 0xe7, 0xd5, 0x8d, 0x5c, 0xc7, 0x67, 0x09, 0xe5, 0xcf, 0x23, 0x0f,
  0xba, 0xec, 0x9c, 0xc9, 0x0a, 0xd5, 0xd8, 0x77, 0x00, 0x8e, 0xd2, 0x6b, 0x84
]);
pub const SPEC_a7ad0b3b5707: BindingSpec = BindingSpec::new(
  ID_a7ad0b3b5707,
  BindingKind::Virtual,
  ABI_a7ad0b3b5707,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_a7ad0b3b5707 {
  const SPEC: BindingSpec = SPEC_a7ad0b3b5707;
}

pub struct Binding_fd348c043d8f;
pub const ID_fd348c043d8f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetFadeInDuration",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetFadeInDuration~System.UInt32"
);
pub const ABI_fd348c043d8f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x00, 0xf7, 0x2a, 0x2e, 0xe7, 0xa6, 0x4a, 0x89, 0x87, 0x7b, 0x9d, 0x42, 0xe5, 0xa8, 0x31, 0x8c, 0x39, 0xdb,
  0x28, 0x76, 0x11, 0x44, 0xfd, 0xad, 0x89, 0xf7, 0x90, 0xd8, 0xfc, 0xf4, 0x5b
]);
pub const SPEC_fd348c043d8f: BindingSpec = BindingSpec::new(
  ID_fd348c043d8f,
  BindingKind::Virtual,
  ABI_fd348c043d8f,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_fd348c043d8f {
  const SPEC: BindingSpec = SPEC_fd348c043d8f;
}

pub struct Binding_fdbba6a46dea;
pub const ID_fdbba6a46dea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetFadeInEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetFadeInEnabled~System.Boolean"
);
pub const ABI_fdbba6a46dea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0x26, 0xe9, 0x25, 0x9d, 0x39, 0xd8, 0x6c, 0xde, 0xe3, 0x59, 0x32, 0x94, 0x38, 0xe6, 0x99, 0xdb, 0x53, 0x35,
  0x88, 0xeb, 0x6b, 0xdf, 0x17, 0x66, 0x1c, 0x77, 0x4c, 0x7f, 0x60, 0x13, 0x68
]);
pub const SPEC_fdbba6a46dea: BindingSpec = BindingSpec::new(
  ID_fdbba6a46dea,
  BindingKind::Virtual,
  ABI_fdbba6a46dea,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_fdbba6a46dea {
  const SPEC: BindingSpec = SPEC_fdbba6a46dea;
}

pub struct Binding_5f8ce0615aec;
pub const ID_5f8ce0615aec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Sound",
  "ISoundData",
  "GetIsAutoReleaseEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Sound.ISoundData.GetIsAutoReleaseEnabled~System.Boolean"
);
pub const ABI_5f8ce0615aec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x6c, 0x6d, 0xa2, 0x84, 0x6d, 0x1d, 0x4e, 0x01, 0xbd, 0x05, 0x8a, 0x19, 0xfb, 0xee, 0xb4, 0xb2, 0x3b, 0xf9,
  0x94, 0x21, 0x5e, 0xfa, 0xd4, 0x32, 0x82, 0x87, 0x77, 0x92, 0xf6, 0x9c, 0xcf
]);
pub const SPEC_5f8ce0615aec: BindingSpec = BindingSpec::new(
  ID_5f8ce0615aec,
  BindingKind::Virtual,
  ABI_5f8ce0615aec,
  super::layouts_010::Layout_9b68db7981df
);
impl Binding for Binding_5f8ce0615aec {
  const SPEC: BindingSpec = SPEC_5f8ce0615aec;
}
