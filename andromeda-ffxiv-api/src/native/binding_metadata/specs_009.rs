#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_9fb6a93e08d1;
pub const ID_9fb6a93e08d1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "GetObjectByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.GetObjectByIndex(System.UInt16)~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_9fb6a93e08d1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x1a, 0xc2, 0xfc, 0x3c, 0x9a, 0x80, 0x44, 0xb9, 0x27, 0x50, 0x9e, 0x19, 0xdc, 0x9a, 0xc4, 0x3e, 0x3d, 0xa2,
  0x44, 0x4c, 0x35, 0xfa, 0x2b, 0x9e, 0x9c, 0x4e, 0xf4, 0x12, 0x45, 0xb7, 0x52
]);
pub const SPEC_9fb6a93e08d1: BindingSpec = BindingSpec::new(
  ID_9fb6a93e08d1,
  BindingKind::Direct,
  ABI_9fb6a93e08d1,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_9fb6a93e08d1 {
  const SPEC: BindingSpec = SPEC_9fb6a93e08d1;
}

pub struct Binding_eea647596b8b;
pub const ID_eea647596b8b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "ClientObjectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Object.ClientObjectManager*"
);
pub const ABI_eea647596b8b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe8, 0x17, 0x6a, 0x32, 0xc8, 0xd1, 0xe0, 0xd7, 0x95, 0xb0, 0xb4, 0x34, 0xcd, 0x56, 0x7f, 0x93, 0x7c, 0x79, 0xf8,
  0x70, 0x00, 0x31, 0xff, 0xf6, 0x2d, 0x6a, 0x9e, 0x73, 0xe8, 0xe2, 0xe3, 0x87
]);
pub const SPEC_eea647596b8b: BindingSpec = BindingSpec::new(
  ID_eea647596b8b,
  BindingKind::Static,
  ABI_eea647596b8b,
  super::layouts_004::Layout_76eb42ac65dc
);
impl Binding for Binding_eea647596b8b {
  const SPEC: BindingSpec = SPEC_eea647596b8b;
}

pub struct Binding_bfd21ffe6134;
pub const ID_bfd21ffe6134: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "EventObject",
  "GetEventHandlers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.EventObject.GetEventHandlers(FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler**)~System.Int32"
);
pub const ABI_bfd21ffe6134: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x1d, 0xfe, 0xa4, 0x19, 0x38, 0x67, 0xb5, 0x78, 0xe5, 0xb7, 0x3b, 0x6f, 0xa9, 0xf6, 0x80, 0x94, 0x32, 0x24,
  0x3b, 0x58, 0xa5, 0xf6, 0x24, 0x7e, 0xd7, 0x41, 0xbe, 0xa9, 0x6d, 0x67, 0xc2
]);
pub const SPEC_bfd21ffe6134: BindingSpec = BindingSpec::new(
  ID_bfd21ffe6134,
  BindingKind::Direct,
  ABI_bfd21ffe6134,
  super::layouts_004::Layout_d24a59230677
);
impl Binding for Binding_bfd21ffe6134 {
  const SPEC: BindingSpec = SPEC_bfd21ffe6134;
}

pub struct Binding_4c85281431fe;
pub const ID_4c85281431fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "EventObject",
  "PlayAnimation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.EventObject.PlayAnimation(System.UInt32,System.UInt32,System.UInt64)"
);
pub const ABI_4c85281431fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x88, 0x7b, 0xb3, 0xb0, 0xab, 0x5a, 0x86, 0x6b, 0xd0, 0xa7, 0x70, 0x35, 0x6f, 0x58, 0x82, 0x60, 0xfe, 0x7d,
  0x99, 0x41, 0xa3, 0x58, 0x8e, 0x21, 0xa7, 0x53, 0xb9, 0xca, 0x6e, 0x6d, 0x89
]);
pub const SPEC_4c85281431fe: BindingSpec = BindingSpec::new(
  ID_4c85281431fe,
  BindingKind::Direct,
  ABI_4c85281431fe,
  super::layouts_004::Layout_d24a59230677
);
impl Binding for Binding_4c85281431fe {
  const SPEC: BindingSpec = SPEC_4c85281431fe;
}

pub struct Binding_dfa7e4189ad5;
pub const ID_dfa7e4189ad5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "EventObject",
  "SetSharedTimelineState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.EventObject.SetSharedTimelineState(System.UInt16,System.Boolean,System.UInt64)"
);
pub const ABI_dfa7e4189ad5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0x03, 0x03, 0x56, 0xb1, 0xb5, 0x69, 0x83, 0x92, 0x0a, 0x9d, 0x67, 0x14, 0xd2, 0x35, 0x99, 0x51, 0x09, 0x40,
  0x1b, 0x94, 0xf8, 0x65, 0x5a, 0xfb, 0x1f, 0xff, 0x84, 0x28, 0x84, 0x9b, 0x64
]);
pub const SPEC_dfa7e4189ad5: BindingSpec = BindingSpec::new(
  ID_dfa7e4189ad5,
  BindingKind::Direct,
  ABI_dfa7e4189ad5,
  super::layouts_004::Layout_d24a59230677
);
impl Binding for Binding_dfa7e4189ad5 {
  const SPEC: BindingSpec = SPEC_dfa7e4189ad5;
}

pub struct Binding_14a362f316b3;
pub const ID_14a362f316b3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "EventObject",
  "UpdateTimelinesByBitmask",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.EventObject.UpdateTimelinesByBitmask(System.UInt16,System.UInt32)"
);
pub const ABI_14a362f316b3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x93, 0x85, 0xc0, 0xa3, 0xd3, 0x8d, 0x01, 0x00, 0xe5, 0xf0, 0x8a, 0xa1, 0xe5, 0xe7, 0x11, 0xe9, 0x0d, 0x6a,
  0x89, 0x1a, 0x93, 0x66, 0x21, 0xa9, 0x47, 0xbc, 0x6d, 0x18, 0x79, 0x7d, 0xcb
]);
pub const SPEC_14a362f316b3: BindingSpec = BindingSpec::new(
  ID_14a362f316b3,
  BindingKind::Direct,
  ABI_14a362f316b3,
  super::layouts_004::Layout_d24a59230677
);
impl Binding for Binding_14a362f316b3 {
  const SPEC: BindingSpec = SPEC_14a362f316b3;
}

pub struct Binding_51c4bd0b75c2;
pub const ID_51c4bd0b75c2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "EventObjectManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.EventObjectManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.Object.EventObjectManager*"
);
pub const ABI_51c4bd0b75c2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0x81, 0xf2, 0xc4, 0x83, 0x6f, 0xb4, 0x3d, 0xb0, 0x14, 0x44, 0x34, 0x0e, 0x0c, 0xd4, 0xd2, 0x8c, 0xbe, 0x06,
  0xbe, 0xec, 0x62, 0x36, 0xee, 0x73, 0x3a, 0x47, 0xc4, 0x80, 0xd8, 0x6b, 0xe0
]);
pub const SPEC_51c4bd0b75c2: BindingSpec = BindingSpec::new(
  ID_51c4bd0b75c2,
  BindingKind::Static,
  ABI_51c4bd0b75c2,
  super::layouts_004::Layout_316c2049c7b6
);
impl Binding for Binding_51c4bd0b75c2 {
  const SPEC: BindingSpec = SPEC_51c4bd0b75c2;
}

pub struct Binding_d5514046f723;
pub const ID_d5514046f723: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "DisableDraw",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.DisableDraw"
);
pub const ABI_d5514046f723: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcf, 0xd1, 0x04, 0x39, 0x0a, 0x8b, 0x3a, 0x31, 0x73, 0x96, 0x58, 0x20, 0x00, 0xa4, 0x6f, 0x32, 0xb7, 0x0c, 0xaf,
  0x5a, 0x74, 0x59, 0x3e, 0x6e, 0x0c, 0x09, 0x31, 0xef, 0x22, 0xfe, 0x8c, 0xc8
]);
pub const SPEC_d5514046f723: BindingSpec = BindingSpec::new(
  ID_d5514046f723,
  BindingKind::Virtual,
  ABI_d5514046f723,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_d5514046f723 {
  const SPEC: BindingSpec = SPEC_d5514046f723;
}

pub struct Binding_223e27e7b886;
pub const ID_223e27e7b886: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_223e27e7b886: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0x97, 0x97, 0x8d, 0x21, 0x42, 0x81, 0xe1, 0xba, 0x82, 0x99, 0x1f, 0x71, 0x81, 0x05, 0xf2, 0x5c, 0x59, 0x84,
  0xfa, 0xa1, 0xd8, 0x06, 0x95, 0xa1, 0x36, 0x5e, 0x96, 0xbf, 0xcd, 0x3a, 0xaa
]);
pub const SPEC_223e27e7b886: BindingSpec = BindingSpec::new(
  ID_223e27e7b886,
  BindingKind::Virtual,
  ABI_223e27e7b886,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_223e27e7b886 {
  const SPEC: BindingSpec = SPEC_223e27e7b886;
}

pub struct Binding_e2bc2a151fe1;
pub const ID_e2bc2a151fe1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "EnableDraw",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.EnableDraw"
);
pub const ABI_e2bc2a151fe1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2b, 0xd6, 0xe9, 0x9c, 0x26, 0x1b, 0x92, 0x21, 0x35, 0x66, 0xd8, 0xa0, 0x9c, 0xc7, 0x06, 0x35, 0xa8, 0xeb, 0x00,
  0x49, 0xd2, 0xd7, 0xf8, 0x4b, 0x9f, 0x20, 0x30, 0x96, 0x99, 0xfe, 0x29, 0x57
]);
pub const SPEC_e2bc2a151fe1: BindingSpec = BindingSpec::new(
  ID_e2bc2a151fe1,
  BindingKind::Virtual,
  ABI_e2bc2a151fe1,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_e2bc2a151fe1 {
  const SPEC: BindingSpec = SPEC_e2bc2a151fe1;
}

pub struct Binding_4e79abc36a14;
pub const ID_4e79abc36a14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetAsCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetAsCharacter~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_4e79abc36a14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0xc0, 0x2e, 0xe7, 0x36, 0x3e, 0xcd, 0xc0, 0xe3, 0x82, 0xae, 0xda, 0x0d, 0xd3, 0x42, 0xf3, 0x67, 0x99, 0x03,
  0xa7, 0xcd, 0x49, 0x68, 0xff, 0x20, 0x59, 0x80, 0x87, 0xe6, 0xf6, 0x61, 0xbd
]);
pub const SPEC_4e79abc36a14: BindingSpec = BindingSpec::new(
  ID_4e79abc36a14,
  BindingKind::Direct,
  ABI_4e79abc36a14,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_4e79abc36a14 {
  const SPEC: BindingSpec = SPEC_4e79abc36a14;
}

pub struct Binding_a7e13b8e29a7;
pub const ID_a7e13b8e29a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetCenterPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetCenterPosition(FFXIVClientStructs.FFXIV.Common.Math.Vector3*)"
);
pub const ABI_a7e13b8e29a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x81, 0x61, 0xf7, 0xc8, 0x44, 0xa7, 0x3a, 0x04, 0xee, 0xe9, 0x69, 0xc3, 0x24, 0x58, 0x26, 0x72, 0x7e, 0x0a, 0x43,
  0xbc, 0x96, 0xe8, 0xa0, 0x98, 0x31, 0xf3, 0xd6, 0x1a, 0x54, 0x8e, 0xcb, 0x78
]);
pub const SPEC_a7e13b8e29a7: BindingSpec = BindingSpec::new(
  ID_a7e13b8e29a7,
  BindingKind::Virtual,
  ABI_a7e13b8e29a7,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_a7e13b8e29a7 {
  const SPEC: BindingSpec = SPEC_a7e13b8e29a7;
}

pub struct Binding_87f740aab8cb;
pub const ID_87f740aab8cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetCharacterBase",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetCharacterBase~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.CharacterBase*"
);
pub const ABI_87f740aab8cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x29, 0xb2, 0x66, 0x8a, 0xbe, 0x6b, 0x56, 0xb0, 0x82, 0xc3, 0x95, 0x9d, 0xd5, 0x1c, 0xdf, 0x62, 0x09, 0xb8, 0x0d,
  0xa6, 0x11, 0x9c, 0x12, 0xf2, 0x2a, 0x08, 0x50, 0xb0, 0x8f, 0x83, 0x47, 0x45
]);
pub const SPEC_87f740aab8cb: BindingSpec = BindingSpec::new(
  ID_87f740aab8cb,
  BindingKind::Virtual,
  ABI_87f740aab8cb,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_87f740aab8cb {
  const SPEC: BindingSpec = SPEC_87f740aab8cb;
}

pub struct Binding_5ae9e9baa3ce;
pub const ID_5ae9e9baa3ce: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetDrawObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetDrawObject~FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject*"
);
pub const ABI_5ae9e9baa3ce: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd2, 0xb1, 0x9b, 0x68, 0xd6, 0xc3, 0x8b, 0x41, 0xc9, 0xb3, 0x5e, 0x85, 0x2d, 0x6d, 0x7e, 0x4d, 0x73, 0x52, 0xc4,
  0x97, 0xec, 0x95, 0x45, 0x46, 0x9b, 0x9a, 0x2f, 0x93, 0xb5, 0x63, 0xa4, 0x52
]);
pub const SPEC_5ae9e9baa3ce: BindingSpec = BindingSpec::new(
  ID_5ae9e9baa3ce,
  BindingKind::Virtual,
  ABI_5ae9e9baa3ce,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_5ae9e9baa3ce {
  const SPEC: BindingSpec = SPEC_5ae9e9baa3ce;
}

pub struct Binding_8191fe7f7fd1;
pub const ID_8191fe7f7fd1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetEventHandlersImpl",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetEventHandlersImpl(FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler**)~System.Int32"
);
pub const ABI_8191fe7f7fd1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0xe3, 0x75, 0xc4, 0x6d, 0xf3, 0x63, 0x5f, 0xe5, 0xf7, 0x06, 0xb9, 0x70, 0x23, 0xfd, 0x7b, 0xe7, 0x82, 0x25,
  0xc4, 0x89, 0xa7, 0x83, 0x94, 0x51, 0xe2, 0xa6, 0x4b, 0x27, 0xde, 0x7f, 0x46
]);
pub const SPEC_8191fe7f7fd1: BindingSpec = BindingSpec::new(
  ID_8191fe7f7fd1,
  BindingKind::Virtual,
  ABI_8191fe7f7fd1,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_8191fe7f7fd1 {
  const SPEC: BindingSpec = SPEC_8191fe7f7fd1;
}

pub struct Binding_7642c6ce548b;
pub const ID_7642c6ce548b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetHeight",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetHeight~System.Single"
);
pub const ABI_7642c6ce548b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0xec, 0xe5, 0x02, 0xbb, 0x51, 0xfe, 0x4f, 0x96, 0xcb, 0x95, 0x4b, 0xa6, 0x10, 0x19, 0x68, 0xf5, 0xfa, 0xcf,
  0xc7, 0xf6, 0x66, 0x4c, 0x3c, 0xb6, 0x7e, 0x50, 0xac, 0x14, 0xd5, 0xaf, 0xf5
]);
pub const SPEC_7642c6ce548b: BindingSpec = BindingSpec::new(
  ID_7642c6ce548b,
  BindingKind::Virtual,
  ABI_7642c6ce548b,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_7642c6ce548b {
  const SPEC: BindingSpec = SPEC_7642c6ce548b;
}

pub struct Binding_e9215b3273be;
pub const ID_e9215b3273be: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetIsTargetable",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetIsTargetable~System.Boolean"
);
pub const ABI_e9215b3273be: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xde, 0x02, 0x9e, 0xc9, 0x13, 0x5f, 0x5d, 0xad, 0xe2, 0x37, 0xba, 0xd9, 0x7f, 0xcc, 0xbc, 0x5c, 0x94, 0x2f,
  0x57, 0x67, 0xaa, 0x3f, 0x2f, 0xa3, 0x9d, 0x6c, 0x1d, 0x0f, 0xd7, 0x9c, 0x0e
]);
pub const SPEC_e9215b3273be: BindingSpec = BindingSpec::new(
  ID_e9215b3273be,
  BindingKind::Virtual,
  ABI_e9215b3273be,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_e9215b3273be {
  const SPEC: BindingSpec = SPEC_e9215b3273be;
}

pub struct Binding_c1db5a25c631;
pub const ID_c1db5a25c631: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetNameId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetNameId~System.UInt32"
);
pub const ABI_c1db5a25c631: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x03, 0xe3, 0x47, 0x33, 0xd9, 0x91, 0xbc, 0x24, 0x84, 0xaa, 0x50, 0x27, 0xb6, 0xe6, 0x93, 0x2c, 0x7d, 0x21,
  0x8b, 0x33, 0xe9, 0xf8, 0xe6, 0xa4, 0xb1, 0x50, 0x6d, 0xb6, 0xe0, 0x52, 0x22
]);
pub const SPEC_c1db5a25c631: BindingSpec = BindingSpec::new(
  ID_c1db5a25c631,
  BindingKind::Virtual,
  ABI_c1db5a25c631,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_c1db5a25c631 {
  const SPEC: BindingSpec = SPEC_c1db5a25c631;
}

pub struct Binding_d7da04b30392;
pub const ID_d7da04b30392: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetNamePlateColorType",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetNamePlateColorType~System.Byte"
);
pub const ABI_d7da04b30392: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xc8, 0x7b, 0xe5, 0x61, 0x41, 0x54, 0x85, 0xb9, 0x92, 0xbb, 0x6a, 0x4b, 0x3d, 0xc5, 0x87, 0x2c, 0x15, 0x68,
  0x5d, 0x4b, 0x80, 0x64, 0xf6, 0xcb, 0x42, 0x88, 0xad, 0xc1, 0x95, 0xb0, 0x8b
]);
pub const SPEC_d7da04b30392: BindingSpec = BindingSpec::new(
  ID_d7da04b30392,
  BindingKind::Direct,
  ABI_d7da04b30392,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_d7da04b30392 {
  const SPEC: BindingSpec = SPEC_d7da04b30392;
}

pub struct Binding_7addb16d031a;
pub const ID_7addb16d031a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetNamePlateWorldPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetNamePlateWorldPosition(FFXIVClientStructs.FFXIV.Common.Math.Vector3*)~FFXIVClientStructs.FFXIV.Common.Math.Vector3*"
);
pub const ABI_7addb16d031a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0xe0, 0xe2, 0x57, 0x17, 0x67, 0x74, 0xf6, 0xc8, 0x48, 0xc5, 0xcd, 0xdb, 0x15, 0xef, 0x4c, 0x1e, 0x6a, 0x52,
  0xb4, 0x88, 0x27, 0xed, 0x34, 0x61, 0xa5, 0x84, 0xbe, 0xec, 0xad, 0x5f, 0xa0
]);
pub const SPEC_7addb16d031a: BindingSpec = BindingSpec::new(
  ID_7addb16d031a,
  BindingKind::Direct,
  ABI_7addb16d031a,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_7addb16d031a {
  const SPEC: BindingSpec = SPEC_7addb16d031a;
}

pub struct Binding_9179d54df536;
pub const ID_9179d54df536: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetObjStrId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetObjStrId~System.UInt32"
);
pub const ABI_9179d54df536: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0x53, 0x0f, 0xa1, 0x4e, 0x52, 0xda, 0x01, 0x16, 0x95, 0x69, 0xac, 0x50, 0xd1, 0x9f, 0x83, 0x9f, 0xc0, 0xed,
  0xf5, 0x61, 0xe8, 0x3b, 0xe8, 0x17, 0x1b, 0x68, 0x09, 0xc5, 0xd8, 0xa1, 0x3f
]);
pub const SPEC_9179d54df536: BindingSpec = BindingSpec::new(
  ID_9179d54df536,
  BindingKind::Direct,
  ABI_9179d54df536,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_9179d54df536 {
  const SPEC: BindingSpec = SPEC_9179d54df536;
}

pub struct Binding_96d78e30c514;
pub const ID_96d78e30c514: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetPosition~FFXIVClientStructs.FFXIV.Common.Math.Vector3*"
);
pub const ABI_96d78e30c514: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xdc, 0x7c, 0xf9, 0x84, 0xb3, 0x5f, 0x8d, 0x83, 0xc2, 0x9a, 0xe0, 0x3f, 0xa6, 0x06, 0xb0, 0x3d, 0x2a, 0x78,
  0x87, 0xd0, 0xfc, 0x22, 0x2d, 0xa7, 0x8f, 0x5e, 0x4b, 0xfc, 0x83, 0xbe, 0x78
]);
pub const SPEC_96d78e30c514: BindingSpec = BindingSpec::new(
  ID_96d78e30c514,
  BindingKind::Direct,
  ABI_96d78e30c514,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_96d78e30c514 {
  const SPEC: BindingSpec = SPEC_96d78e30c514;
}

pub struct Binding_a43c28590bc6;
pub const ID_a43c28590bc6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetRadius",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetRadius(System.Boolean)~System.Single"
);
pub const ABI_a43c28590bc6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0xc9, 0x3d, 0x5d, 0x6f, 0x6f, 0x39, 0xbc, 0x5f, 0x05, 0xe9, 0x86, 0x89, 0x96, 0x9c, 0xb6, 0x46, 0x76, 0x3d,
  0x00, 0x44, 0x93, 0xe4, 0x1a, 0x9b, 0xbf, 0x47, 0xed, 0x68, 0xde, 0xb2, 0x42
]);
pub const SPEC_a43c28590bc6: BindingSpec = BindingSpec::new(
  ID_a43c28590bc6,
  BindingKind::Virtual,
  ABI_a43c28590bc6,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_a43c28590bc6 {
  const SPEC: BindingSpec = SPEC_a43c28590bc6;
}

pub struct Binding_45d4d5df0afb;
pub const ID_45d4d5df0afb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "GetSex",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.GetSex~System.Byte"
);
pub const ABI_45d4d5df0afb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x6a, 0xb3, 0xaf, 0x70, 0x5e, 0x1d, 0xf9, 0x14, 0x44, 0x3f, 0xa7, 0x0f, 0x30, 0x7e, 0xb3, 0x47, 0xeb, 0x5e,
  0xda, 0x73, 0xc3, 0x15, 0x26, 0x2e, 0xfa, 0x40, 0x9a, 0x56, 0xb4, 0x56, 0x58
]);
pub const SPEC_45d4d5df0afb: BindingSpec = BindingSpec::new(
  ID_45d4d5df0afb,
  BindingKind::Virtual,
  ABI_45d4d5df0afb,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_45d4d5df0afb {
  const SPEC: BindingSpec = SPEC_45d4d5df0afb;
}

pub struct Binding_cec4b996dcb4;
pub const ID_cec4b996dcb4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IntersectsRay",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IntersectsRay(FFXIVClientStructs.FFXIV.Client.Graphics.Ray*,FFXIVClientStructs.FFXIV.Common.Math.Vector3*,System.Boolean*)~System.Boolean"
);
pub const ABI_cec4b996dcb4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0x84, 0xf6, 0xa5, 0x4b, 0xc8, 0x4d, 0x73, 0xbf, 0x03, 0xf5, 0xd8, 0x96, 0x25, 0x09, 0x04, 0x11, 0x25, 0x2c,
  0x37, 0x79, 0x5b, 0x43, 0x84, 0x8b, 0x3c, 0x0c, 0x3a, 0xdf, 0x7d, 0x02, 0x25
]);
pub const SPEC_cec4b996dcb4: BindingSpec = BindingSpec::new(
  ID_cec4b996dcb4,
  BindingKind::Virtual,
  ABI_cec4b996dcb4,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_cec4b996dcb4 {
  const SPEC: BindingSpec = SPEC_cec4b996dcb4;
}

pub struct Binding_4cb4b3a54f94;
pub const ID_4cb4b3a54f94: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsCharacter~System.Boolean"
);
pub const ABI_4cb4b3a54f94: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xcf, 0x4e, 0x62, 0x1d, 0xb9, 0x8c, 0xfc, 0xe9, 0x40, 0x1a, 0x33, 0xdd, 0x44, 0x9f, 0xc7, 0x73, 0xa4, 0x25,
  0x3b, 0xc3, 0x55, 0x66, 0xef, 0x2c, 0xe0, 0xc4, 0x94, 0x60, 0x9c, 0x09, 0x5e
]);
pub const SPEC_4cb4b3a54f94: BindingSpec = BindingSpec::new(
  ID_4cb4b3a54f94,
  BindingKind::Virtual,
  ABI_4cb4b3a54f94,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_4cb4b3a54f94 {
  const SPEC: BindingSpec = SPEC_4cb4b3a54f94;
}

pub struct Binding_608efeba16eb;
pub const ID_608efeba16eb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsDead",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsDead~System.Boolean"
);
pub const ABI_608efeba16eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0x16, 0x8d, 0x70, 0x7c, 0x68, 0xa6, 0x19, 0x56, 0x3f, 0xa0, 0xe0, 0x82, 0x2b, 0x03, 0x48, 0xb8, 0x46, 0xda,
  0x92, 0xef, 0x0f, 0xf5, 0x52, 0xf3, 0xc9, 0xf9, 0x7e, 0x31, 0x5d, 0x61, 0xd9
]);
pub const SPEC_608efeba16eb: BindingSpec = BindingSpec::new(
  ID_608efeba16eb,
  BindingKind::Virtual,
  ABI_608efeba16eb,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_608efeba16eb {
  const SPEC: BindingSpec = SPEC_608efeba16eb;
}

pub struct Binding_ecb8de7def12;
pub const ID_ecb8de7def12: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsNotMounted",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsNotMounted~System.Boolean"
);
pub const ABI_ecb8de7def12: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x8e, 0x8b, 0xf7, 0xbf, 0x18, 0xb6, 0x1f, 0xdc, 0x7b, 0xca, 0x90, 0x2c, 0x8d, 0x01, 0xda, 0x74, 0x5d, 0x35,
  0x31, 0x32, 0x06, 0xb8, 0xb5, 0xff, 0x4a, 0x14, 0xa6, 0xd4, 0xe7, 0x50, 0xa7
]);
pub const SPEC_ecb8de7def12: BindingSpec = BindingSpec::new(
  ID_ecb8de7def12,
  BindingKind::Virtual,
  ABI_ecb8de7def12,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_ecb8de7def12 {
  const SPEC: BindingSpec = SPEC_ecb8de7def12;
}

pub struct Binding_86d5d9d9fe1e;
pub const ID_86d5d9d9fe1e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsReadyToDraw",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsReadyToDraw~System.Boolean"
);
pub const ABI_86d5d9d9fe1e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0x3b, 0xb6, 0xf9, 0x04, 0x3e, 0x17, 0x2e, 0x50, 0xf8, 0x77, 0x17, 0x95, 0x5c, 0x2e, 0x09, 0x42, 0x84, 0x71,
  0x0b, 0x40, 0x66, 0x09, 0x82, 0xb4, 0x15, 0x48, 0x83, 0x4d, 0x52, 0x23, 0x12
]);
pub const SPEC_86d5d9d9fe1e: BindingSpec = BindingSpec::new(
  ID_86d5d9d9fe1e,
  BindingKind::Direct,
  ABI_86d5d9d9fe1e,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_86d5d9d9fe1e {
  const SPEC: BindingSpec = SPEC_86d5d9d9fe1e;
}

pub struct Binding_2ffde339cd02;
pub const ID_2ffde339cd02: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsSharedGroupLoaded",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsSharedGroupLoaded~System.Boolean"
);
pub const ABI_2ffde339cd02: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x22, 0xbf, 0x4d, 0x3d, 0x84, 0x8b, 0xf8, 0x8a, 0xd3, 0xbf, 0xed, 0xae, 0xe8, 0xbb, 0x98, 0x1f, 0xe3, 0x0d, 0x4f,
  0x3f, 0x68, 0x23, 0x1a, 0x0e, 0xd8, 0x2b, 0x38, 0xe2, 0x38, 0xcd, 0x73, 0x99
]);
pub const SPEC_2ffde339cd02: BindingSpec = BindingSpec::new(
  ID_2ffde339cd02,
  BindingKind::Direct,
  ABI_2ffde339cd02,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_2ffde339cd02 {
  const SPEC: BindingSpec = SPEC_2ffde339cd02;
}

pub struct Binding_8bf7f04ec945;
pub const ID_8bf7f04ec945: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "IsTimelinePlaying",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.IsTimelinePlaying(System.UInt32)~System.Boolean"
);
pub const ABI_8bf7f04ec945: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x84, 0x3e, 0x73, 0x3e, 0xa2, 0xb7, 0x74, 0x7d, 0xe0, 0x08, 0x18, 0xef, 0x4c, 0x9c, 0x26, 0xf3, 0x61, 0x74,
  0xbb, 0x8e, 0x47, 0xef, 0x26, 0xa7, 0x7b, 0xc4, 0x4d, 0xc7, 0xe1, 0xa8, 0xda
]);
pub const SPEC_8bf7f04ec945: BindingSpec = BindingSpec::new(
  ID_8bf7f04ec945,
  BindingKind::Virtual,
  ABI_8bf7f04ec945,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_8bf7f04ec945 {
  const SPEC: BindingSpec = SPEC_8bf7f04ec945;
}

pub struct Binding_306ba1755b2e;
pub const ID_306ba1755b2e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "OnInitialize",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.OnInitialize"
);
pub const ABI_306ba1755b2e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x3f, 0x98, 0xac, 0xb9, 0xb6, 0x5f, 0x80, 0x5b, 0xd9, 0x0f, 0x5f, 0x82, 0x45, 0x29, 0x11, 0x03, 0xea, 0xc5,
  0xa6, 0x29, 0x07, 0x64, 0x77, 0x02, 0x21, 0xb2, 0x5d, 0x08, 0x2f, 0xb0, 0x81
]);
pub const SPEC_306ba1755b2e: BindingSpec = BindingSpec::new(
  ID_306ba1755b2e,
  BindingKind::Virtual,
  ABI_306ba1755b2e,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_306ba1755b2e {
  const SPEC: BindingSpec = SPEC_306ba1755b2e;
}

pub struct Binding_ea5823727234;
pub const ID_ea5823727234: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "PlayTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.PlayTimeline(System.UInt32,System.UInt32)~System.Boolean"
);
pub const ABI_ea5823727234: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0xdd, 0x04, 0xea, 0x65, 0xd5, 0xb1, 0x26, 0x60, 0xae, 0xd8, 0x83, 0x49, 0x40, 0xf1, 0xac, 0xfb, 0xe8, 0x17,
  0xc1, 0x5c, 0x8c, 0xfb, 0x92, 0x88, 0xfe, 0x49, 0xdd, 0xd8, 0xf6, 0xbb, 0x7f
]);
pub const SPEC_ea5823727234: BindingSpec = BindingSpec::new(
  ID_ea5823727234,
  BindingKind::Virtual,
  ABI_ea5823727234,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_ea5823727234 {
  const SPEC: BindingSpec = SPEC_ea5823727234;
}

pub struct Binding_d66bc1497465;
pub const ID_d66bc1497465: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "PositionModified",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.PositionModified"
);
pub const ABI_d66bc1497465: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0xbe, 0x7d, 0x4d, 0xb0, 0x05, 0x30, 0x41, 0x1c, 0xe3, 0x68, 0x43, 0xbc, 0xdb, 0xf2, 0x07, 0x81, 0xa8, 0x51,
  0x70, 0xb8, 0x14, 0xc3, 0x73, 0x25, 0xcf, 0xc4, 0xf9, 0xe8, 0x77, 0x71, 0x08
]);
pub const SPEC_d66bc1497465: BindingSpec = BindingSpec::new(
  ID_d66bc1497465,
  BindingKind::Virtual,
  ABI_d66bc1497465,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_d66bc1497465 {
  const SPEC: BindingSpec = SPEC_d66bc1497465;
}

pub struct Binding_d4a9a7363a2d;
pub const ID_d4a9a7363a2d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "RotationModified",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.RotationModified"
);
pub const ABI_d4a9a7363a2d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x77, 0x08, 0xe0, 0x79, 0x51, 0x32, 0xde, 0x00, 0xed, 0xd2, 0xcb, 0x67, 0x42, 0x7f, 0xf1, 0x81, 0x8e, 0x01, 0x46,
  0xe1, 0x63, 0x0e, 0x7b, 0xd0, 0x7a, 0xf8, 0xba, 0x2b, 0xe1, 0xcd, 0x6d, 0x22
]);
pub const SPEC_d4a9a7363a2d: BindingSpec = BindingSpec::new(
  ID_d4a9a7363a2d,
  BindingKind::Virtual,
  ABI_d4a9a7363a2d,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_d4a9a7363a2d {
  const SPEC: BindingSpec = SPEC_d4a9a7363a2d;
}

pub struct Binding_cd3eba0f6058;
pub const ID_cd3eba0f6058: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetDistance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetDistance(System.Byte)"
);
pub const ABI_cd3eba0f6058: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0x35, 0xd1, 0x57, 0xb8, 0x1b, 0x6a, 0x4c, 0xe4, 0xb9, 0x8a, 0xe3, 0x60, 0x2d, 0x1f, 0x7e, 0xe2, 0xb4, 0x19,
  0x6a, 0xb3, 0x46, 0xad, 0xff, 0xd4, 0xa5, 0x81, 0xc5, 0xe5, 0x10, 0x72, 0xec
]);
pub const SPEC_cd3eba0f6058: BindingSpec = BindingSpec::new(
  ID_cd3eba0f6058,
  BindingKind::Virtual,
  ABI_cd3eba0f6058,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_cd3eba0f6058 {
  const SPEC: BindingSpec = SPEC_cd3eba0f6058;
}

pub struct Binding_1e67d8694391;
pub const ID_1e67d8694391: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetDrawObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetDrawObject(FFXIVClientStructs.FFXIV.Client.Graphics.Scene.DrawObject*)"
);
pub const ABI_1e67d8694391: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8f, 0xf6, 0x10, 0xb7, 0x91, 0x14, 0xeb, 0xf7, 0x99, 0x2b, 0x17, 0x30, 0xa3, 0x48, 0x40, 0xdb, 0x7a, 0x11, 0x30,
  0x73, 0x6f, 0x70, 0x95, 0x7e, 0xc2, 0x00, 0x02, 0x8b, 0x3a, 0x5e, 0xb6, 0xce
]);
pub const SPEC_1e67d8694391: BindingSpec = BindingSpec::new(
  ID_1e67d8694391,
  BindingKind::Virtual,
  ABI_1e67d8694391,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_1e67d8694391 {
  const SPEC: BindingSpec = SPEC_1e67d8694391;
}

pub struct Binding_46f9f515f391;
pub const ID_46f9f515f391: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetDrawOffset",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetDrawOffset(System.Single,System.Single,System.Single)"
);
pub const ABI_46f9f515f391: AbiContract = AbiContract::new(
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
  0xb4, 0xe1, 0xec, 0x56, 0x15, 0xd0, 0xa7, 0xc6, 0xc6, 0x3b, 0x02, 0x84, 0x1a, 0xc7, 0x7f, 0xb0, 0xb7, 0x82, 0x00,
  0x87, 0xc9, 0x7b, 0x2a, 0x37, 0x0f, 0xf0, 0xb9, 0xc3, 0x00, 0xd3, 0x8c, 0x8f
]);
pub const SPEC_46f9f515f391: BindingSpec = BindingSpec::new(
  ID_46f9f515f391,
  BindingKind::Direct,
  ABI_46f9f515f391,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_46f9f515f391 {
  const SPEC: BindingSpec = SPEC_46f9f515f391;
}

pub struct Binding_8b6656a3c947;
pub const ID_8b6656a3c947: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetEventState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetEventState(System.Byte)"
);
pub const ABI_8b6656a3c947: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0xc8, 0xfc, 0x58, 0x06, 0x3e, 0x74, 0x7d, 0x31, 0xef, 0xa1, 0x79, 0x0f, 0x60, 0x8f, 0x58, 0x55, 0xa2, 0x40,
  0xcc, 0x00, 0x42, 0xc5, 0x4f, 0x8b, 0x09, 0x63, 0xef, 0x63, 0x5f, 0x78, 0x99
]);
pub const SPEC_8b6656a3c947: BindingSpec = BindingSpec::new(
  ID_8b6656a3c947,
  BindingKind::Direct,
  ABI_8b6656a3c947,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_8b6656a3c947 {
  const SPEC: BindingSpec = SPEC_8b6656a3c947;
}

pub struct Binding_68871cf45184;
pub const ID_68871cf45184: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetPosition(System.Single,System.Single,System.Single)"
);
pub const ABI_68871cf45184: AbiContract = AbiContract::new(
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
  0xfb, 0xd2, 0x5c, 0xf2, 0x49, 0x94, 0x40, 0xfa, 0xf3, 0x15, 0x60, 0xed, 0x55, 0x53, 0xd7, 0x2a, 0xcc, 0x5f, 0x36,
  0xc7, 0x95, 0x23, 0xd4, 0x67, 0x88, 0x81, 0xac, 0xd5, 0x2d, 0xb1, 0x0f, 0xc7
]);
pub const SPEC_68871cf45184: BindingSpec = BindingSpec::new(
  ID_68871cf45184,
  BindingKind::Direct,
  ABI_68871cf45184,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_68871cf45184 {
  const SPEC: BindingSpec = SPEC_68871cf45184;
}

pub struct Binding_167971190315;
pub const ID_167971190315: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetReadyToDraw",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetReadyToDraw"
);
pub const ABI_167971190315: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0xbf, 0x68, 0xa5, 0xa6, 0x88, 0x01, 0x05, 0x52, 0xe2, 0x2d, 0x95, 0x07, 0x43, 0xde, 0xc0, 0xec, 0x04, 0xbb,
  0x7e, 0x30, 0x65, 0x14, 0x60, 0xd8, 0xc6, 0xcc, 0x2e, 0x2a, 0x85, 0xf1, 0x1c
]);
pub const SPEC_167971190315: BindingSpec = BindingSpec::new(
  ID_167971190315,
  BindingKind::Virtual,
  ABI_167971190315,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_167971190315 {
  const SPEC: BindingSpec = SPEC_167971190315;
}

pub struct Binding_0c4fe4b01723;
pub const ID_0c4fe4b01723: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetRotation",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetRotation(System.Single)"
);
pub const ABI_0c4fe4b01723: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x11, 0xe8, 0xc4, 0xa1, 0xff, 0x08, 0x02, 0x17, 0x78, 0x59, 0xac, 0xc1, 0x8e, 0xa0, 0xb7, 0xc8, 0x41, 0xd3,
  0x10, 0x22, 0x2e, 0x17, 0xd6, 0x8c, 0xa8, 0xf5, 0x03, 0x34, 0x64, 0x78, 0x8a
]);
pub const SPEC_0c4fe4b01723: BindingSpec = BindingSpec::new(
  ID_0c4fe4b01723,
  BindingKind::Direct,
  ABI_0c4fe4b01723,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_0c4fe4b01723 {
  const SPEC: BindingSpec = SPEC_0c4fe4b01723;
}

pub struct Binding_157fc01e89b4;
pub const ID_157fc01e89b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetTargetStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetTargetStatus(System.Byte)"
);
pub const ABI_157fc01e89b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x87, 0x7b, 0x98, 0xed, 0x8b, 0xea, 0xab, 0xc8, 0x89, 0x8c, 0x03, 0xdc, 0x96, 0xce, 0x0d, 0x8e, 0x30, 0x2f,
  0xa3, 0xf9, 0x02, 0x22, 0xb2, 0x2b, 0x8c, 0xc0, 0x3b, 0x63, 0x19, 0x04, 0x2e
]);
pub const SPEC_157fc01e89b4: BindingSpec = BindingSpec::new(
  ID_157fc01e89b4,
  BindingKind::Virtual,
  ABI_157fc01e89b4,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_157fc01e89b4 {
  const SPEC: BindingSpec = SPEC_157fc01e89b4;
}

pub struct Binding_e29083a07ba5;
pub const ID_e29083a07ba5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "SetVisibility",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.SetVisibility(System.Byte)"
);
pub const ABI_e29083a07ba5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0xab, 0x62, 0xd9, 0xd8, 0x3e, 0x3d, 0xd6, 0x5e, 0xd0, 0x9f, 0x3f, 0x5e, 0x9e, 0x48, 0x2c, 0x32, 0x99, 0x66,
  0xc7, 0xef, 0x89, 0xd1, 0x8d, 0x0d, 0xaf, 0x28, 0x35, 0x6d, 0x46, 0xa4, 0x62
]);
pub const SPEC_e29083a07ba5: BindingSpec = BindingSpec::new(
  ID_e29083a07ba5,
  BindingKind::Direct,
  ABI_e29083a07ba5,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_e29083a07ba5 {
  const SPEC: BindingSpec = SPEC_e29083a07ba5;
}

pub struct Binding_df1c8afba716;
pub const ID_df1c8afba716: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "StopTimeline",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.StopTimeline(System.UInt32)~System.Boolean"
);
pub const ABI_df1c8afba716: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0xf0, 0x14, 0x21, 0xf5, 0xa2, 0x50, 0xdc, 0x57, 0xa8, 0x63, 0x47, 0x6e, 0xe9, 0x45, 0x5d, 0xea, 0x60, 0x09,
  0x55, 0x24, 0x25, 0x5a, 0x5a, 0xbc, 0x0f, 0x0c, 0xb7, 0xfb, 0x53, 0xa8, 0x8d
]);
pub const SPEC_df1c8afba716: BindingSpec = BindingSpec::new(
  ID_df1c8afba716,
  BindingKind::Virtual,
  ABI_df1c8afba716,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_df1c8afba716 {
  const SPEC: BindingSpec = SPEC_df1c8afba716;
}

pub struct Binding_0e328d158c61;
pub const ID_0e328d158c61: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "Terminate",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.Terminate"
);
pub const ABI_0e328d158c61: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4b, 0x62, 0x0e, 0xe9, 0x13, 0x18, 0x40, 0x55, 0x3f, 0x0c, 0x32, 0x1a, 0x5e, 0x69, 0x97, 0x38, 0xa0, 0x79, 0x68,
  0x07, 0x47, 0xda, 0xed, 0x5e, 0xdc, 0x2d, 0xe7, 0x67, 0xb7, 0x6b, 0x85, 0x2e
]);
pub const SPEC_0e328d158c61: BindingSpec = BindingSpec::new(
  ID_0e328d158c61,
  BindingKind::Virtual,
  ABI_0e328d158c61,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_0e328d158c61 {
  const SPEC: BindingSpec = SPEC_0e328d158c61;
}

pub struct Binding_0fe2f26b8348;
pub const ID_0fe2f26b8348: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.Update"
);
pub const ABI_0fe2f26b8348: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x49, 0x92, 0xbe, 0x47, 0xcb, 0x08, 0xe0, 0x1a, 0x6e, 0xa4, 0x17, 0x2d, 0x64, 0xc9, 0x31, 0xd8, 0xd8, 0xdb,
  0x17, 0xdd, 0x64, 0x30, 0x40, 0x7b, 0x8f, 0x7a, 0xa5, 0xdf, 0x2b, 0x41, 0xf5
]);
pub const SPEC_0fe2f26b8348: BindingSpec = BindingSpec::new(
  ID_0fe2f26b8348,
  BindingKind::Virtual,
  ABI_0fe2f26b8348,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_0fe2f26b8348 {
  const SPEC: BindingSpec = SPEC_0fe2f26b8348;
}

pub struct Binding_43fcf97c8590;
pub const ID_43fcf97c8590: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "UpdateNextDistanceAndTargetStatus",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.UpdateNextDistanceAndTargetStatus"
);
pub const ABI_43fcf97c8590: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x7f, 0x6d, 0x1d, 0x17, 0x64, 0x58, 0xa9, 0x34, 0xdf, 0xe6, 0x20, 0xa6, 0x01, 0x59, 0x2a, 0x79, 0xb2, 0x6e,
  0x65, 0xb0, 0xb9, 0x11, 0x3e, 0xf9, 0xd5, 0x32, 0x02, 0xf1, 0xdb, 0x0b, 0xe1
]);
pub const SPEC_43fcf97c8590: BindingSpec = BindingSpec::new(
  ID_43fcf97c8590,
  BindingKind::Virtual,
  ABI_43fcf97c8590,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_43fcf97c8590 {
  const SPEC: BindingSpec = SPEC_43fcf97c8590;
}

pub struct Binding_dedf2b8e3360;
pub const ID_dedf2b8e3360: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObject",
  "UpdateSharedTimelineState",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject.UpdateSharedTimelineState(System.UInt16,System.UInt16)"
);
pub const ABI_dedf2b8e3360: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0xec, 0xbe, 0x06, 0x02, 0x6a, 0x60, 0x32, 0xca, 0xc9, 0xfd, 0x3a, 0xb2, 0xe0, 0x5f, 0xe7, 0x40, 0xb9, 0xf1,
  0xa2, 0x34, 0x3d, 0x62, 0x89, 0xc6, 0xb2, 0x21, 0xba, 0x5e, 0xbc, 0x17, 0x1a
]);
pub const SPEC_dedf2b8e3360: BindingSpec = BindingSpec::new(
  ID_dedf2b8e3360,
  BindingKind::Virtual,
  ABI_dedf2b8e3360,
  super::layouts_004::Layout_30b8ab87bc9e
);
impl Binding for Binding_dedf2b8e3360 {
  const SPEC: BindingSpec = SPEC_dedf2b8e3360;
}

pub struct Binding_0bcf66239cae;
pub const ID_0bcf66239cae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Object",
  "GameObjectManager",
  "GetDrawLimit",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Object.GameObjectManager.GetDrawLimit~System.UInt32"
);
pub const ABI_0bcf66239cae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xca, 0x53, 0xd8, 0x13, 0xd3, 0xef, 0xb1, 0xe9, 0xbb, 0x2e, 0xd2, 0xb5, 0x10, 0x0b, 0x10, 0xaa, 0x91, 0x7f, 0x3c,
  0x80, 0xb6, 0x28, 0x95, 0xb0, 0xd8, 0xd5, 0x0a, 0x8e, 0x76, 0x1f, 0x82, 0xa1
]);
pub const SPEC_0bcf66239cae: BindingSpec = BindingSpec::new(
  ID_0bcf66239cae,
  BindingKind::Direct,
  ABI_0bcf66239cae,
  super::layouts_004::Layout_ef9b34617288
);
impl Binding for Binding_0bcf66239cae {
  const SPEC: BindingSpec = SPEC_0bcf66239cae;
}
