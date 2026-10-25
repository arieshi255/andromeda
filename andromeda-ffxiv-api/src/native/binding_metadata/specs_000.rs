#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_d008b05ce903;
pub const ID_d008b05ce903: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Application.Network.LobbyClient",
  "LobbyRequestCallback",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback*"
);
pub const ABI_d008b05ce903: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x38, 0x28, 0x9a, 0x96, 0xd4, 0xce, 0xe7, 0xe7, 0x97, 0x1d, 0xcb, 0xeb, 0x0c, 0x0d, 0xee, 0x82, 0x66, 0x43, 0xc6,
  0xe1, 0x5b, 0x8e, 0x0a, 0x5d, 0x92, 0x73, 0x91, 0x79, 0x96, 0x1f, 0x44, 0xcf
]);
pub const SPEC_d008b05ce903: BindingSpec = BindingSpec::new(
  ID_d008b05ce903,
  BindingKind::Virtual,
  ABI_d008b05ce903,
  super::layouts_000::Layout_1a74dae1d2f3
);
impl Binding for Binding_d008b05ce903 {
  const SPEC: BindingSpec = SPEC_d008b05ce903;
}

pub struct Binding_a03f77a815e1;
pub const ID_a03f77a815e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Application.Network.LobbyClient",
  "LobbyRequestCallback",
  "ReportError",
  "M:FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyRequestCallback.ReportError(FFXIVClientStructs.FFXIV.Application.Network.LobbyClient.LobbyStatusCode*)"
);
pub const ABI_a03f77a815e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0xa7, 0xad, 0x64, 0x51, 0x8f, 0x5d, 0x70, 0xe8, 0xd2, 0x70, 0x20, 0x3e, 0xa3, 0xba, 0xa7, 0x5b, 0x16, 0xf0,
  0x20, 0x7b, 0x63, 0x6e, 0x9d, 0x53, 0xf8, 0xa6, 0xf0, 0x65, 0x0f, 0x66, 0x5e
]);
pub const SPEC_a03f77a815e1: BindingSpec = BindingSpec::new(
  ID_a03f77a815e1,
  BindingKind::Virtual,
  ABI_a03f77a815e1,
  super::layouts_000::Layout_1a74dae1d2f3
);
impl Binding for Binding_a03f77a815e1 {
  const SPEC: BindingSpec = SPEC_a03f77a815e1;
}

pub struct Binding_aaf5ef350894;
pub const ID_aaf5ef350894: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Application.Network",
  "LogoutCallbackInterface",
  "OnLogout",
  "M:FFXIVClientStructs.FFXIV.Application.Network.LogoutCallbackInterface.OnLogout(FFXIVClientStructs.FFXIV.Application.Network.LogoutCallbackInterface.LogoutParams*)"
);
pub const ABI_aaf5ef350894: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0xff, 0x1d, 0x93, 0x77, 0x67, 0xd4, 0xf2, 0xfe, 0xbf, 0x16, 0x8a, 0x45, 0x7e, 0xe6, 0x15, 0x39, 0xfa, 0x7b,
  0x79, 0xaa, 0xd7, 0xa0, 0xde, 0xdd, 0x79, 0x7b, 0x0a, 0xdb, 0x34, 0xce, 0x37
]);
pub const SPEC_aaf5ef350894: BindingSpec = BindingSpec::new(
  ID_aaf5ef350894,
  BindingKind::Virtual,
  ABI_aaf5ef350894,
  super::layouts_000::Layout_7fa74b4e7145
);
impl Binding for Binding_aaf5ef350894 {
  const SPEC: BindingSpec = SPEC_aaf5ef350894;
}

pub struct Binding_e518dca0fd1c;
pub const ID_e518dca0fd1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Application.Network",
  "ZoneClient",
  "SendPacket",
  "M:FFXIVClientStructs.FFXIV.Application.Network.ZoneClient.SendPacket(System.IntPtr,System.UInt32,System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_e518dca0fd1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfc, 0x77, 0x2b, 0xaf, 0xc6, 0xc9, 0x44, 0xc1, 0xbf, 0x33, 0x02, 0x39, 0xe1, 0x78, 0xdd, 0xf7, 0x0d, 0x7e, 0x2b,
  0x97, 0x92, 0xef, 0x2c, 0x7f, 0x11, 0xbc, 0x4e, 0x1c, 0xab, 0x7b, 0x07, 0xee
]);
pub const SPEC_e518dca0fd1c: BindingSpec = BindingSpec::new(
  ID_e518dca0fd1c,
  BindingKind::Direct,
  ABI_e518dca0fd1c,
  super::layouts_000::Layout_5b07bb265a5f
);
impl Binding for Binding_e518dca0fd1c {
  const SPEC: BindingSpec = SPEC_e518dca0fd1c;
}

pub struct Binding_1db594fa2b27;
pub const ID_1db594fa2b27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Application.Network",
  "ZoneLoginCallbackInterface",
  "OnZoneLogin",
  "M:FFXIVClientStructs.FFXIV.Application.Network.ZoneLoginCallbackInterface.OnZoneLogin"
);
pub const ABI_1db594fa2b27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0xce, 0x28, 0x7b, 0x0b, 0x6a, 0x34, 0xa5, 0xfb, 0x37, 0x32, 0xbb, 0xfc, 0xe9, 0xaa, 0x3c, 0x6c, 0xd3, 0x91,
  0x70, 0x00, 0x16, 0x2c, 0x37, 0x1f, 0xd8, 0xa0, 0xc0, 0x4c, 0x91, 0x6e, 0x65
]);
pub const SPEC_1db594fa2b27: BindingSpec = BindingSpec::new(
  ID_1db594fa2b27,
  BindingKind::Virtual,
  ABI_1db594fa2b27,
  super::layouts_000::Layout_809835c893d3
);
impl Binding for Binding_1db594fa2b27 {
  const SPEC: BindingSpec = SPEC_1db594fa2b27;
}

pub struct Binding_a63edad40360;
pub const ID_a63edad40360: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "AssignBlueMageActionToSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.AssignBlueMageActionToSlot(System.Int32,System.UInt32)"
);
pub const ABI_a63edad40360: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x34, 0xc1, 0xf0, 0x71, 0x82, 0x62, 0xbb, 0x9c, 0x20, 0x34, 0x57, 0x74, 0x00, 0xfa, 0x7f, 0x90, 0x3c, 0xcc, 0x3f,
  0xda, 0xbf, 0x9f, 0x84, 0x57, 0xe0, 0xc9, 0x51, 0x3e, 0x77, 0x08, 0x26, 0xee
]);
pub const SPEC_a63edad40360: BindingSpec = BindingSpec::new(
  ID_a63edad40360,
  BindingKind::Direct,
  ABI_a63edad40360,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_a63edad40360 {
  const SPEC: BindingSpec = SPEC_a63edad40360;
}

pub struct Binding_188bb0d4265d;
pub const ID_188bb0d4265d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "AutoFaceTargetPosition",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.AutoFaceTargetPosition(System.Numerics.Vector3*,System.UInt64)"
);
pub const ABI_188bb0d4265d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0xc8, 0x97, 0x79, 0x34, 0x65, 0xbf, 0x7e, 0x97, 0x88, 0x52, 0xf3, 0x80, 0x42, 0x5b, 0x17, 0xce, 0x67, 0xe4,
  0x99, 0x8b, 0x54, 0xca, 0xb2, 0xda, 0x29, 0xe7, 0x6c, 0xb2, 0x11, 0xa2, 0x1a
]);
pub const SPEC_188bb0d4265d: BindingSpec = BindingSpec::new(
  ID_188bb0d4265d,
  BindingKind::Direct,
  ABI_188bb0d4265d,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_188bb0d4265d {
  const SPEC: BindingSpec = SPEC_188bb0d4265d;
}

pub struct Binding_f8d74cc5fc2f;
pub const ID_f8d74cc5fc2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "CanUseActionOnTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.CanUseActionOnTarget(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.Boolean"
);
pub const ABI_f8d74cc5fc2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0xa4, 0xea, 0xb7, 0xb7, 0xd9, 0x75, 0x0f, 0x80, 0x6a, 0x6e, 0xfb, 0x57, 0x06, 0x09, 0x0d, 0x33, 0x41, 0x4b,
  0x5c, 0x53, 0x6d, 0x39, 0x87, 0x37, 0x41, 0x72, 0x45, 0x51, 0xbf, 0x12, 0xd5
]);
pub const SPEC_f8d74cc5fc2f: BindingSpec = BindingSpec::new(
  ID_f8d74cc5fc2f,
  BindingKind::Direct,
  ABI_f8d74cc5fc2f,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_f8d74cc5fc2f {
  const SPEC: BindingSpec = SPEC_f8d74cc5fc2f;
}

pub struct Binding_35af922e132c;
pub const ID_35af922e132c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetActionInRangeOrLoS",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetActionInRangeOrLoS(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.UInt32"
);
pub const ABI_35af922e132c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x62, 0x63, 0xc2, 0xc1, 0xae, 0x2e, 0x66, 0x03, 0x92, 0x0d, 0x3c, 0x80, 0xc1, 0x3c, 0xcc, 0x8e, 0xe0, 0x5d,
  0xc4, 0xf3, 0x23, 0x4a, 0xf2, 0x7d, 0x33, 0x75, 0xf6, 0xae, 0x02, 0xd7, 0xc1
]);
pub const SPEC_35af922e132c: BindingSpec = BindingSpec::new(
  ID_35af922e132c,
  BindingKind::Direct,
  ABI_35af922e132c,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_35af922e132c {
  const SPEC: BindingSpec = SPEC_35af922e132c;
}

pub struct Binding_c47af653cbea;
pub const ID_c47af653cbea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetActionRange",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetActionRange(System.UInt32)~System.Single"
);
pub const ABI_c47af653cbea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xed, 0x56, 0xe5, 0x52, 0x0e, 0x2b, 0xbc, 0xa8, 0xcd, 0x0d, 0xe4, 0x81, 0x19, 0x1a, 0xdb, 0x16, 0x6b, 0xfe, 0x1d,
  0x86, 0x36, 0x77, 0x73, 0x39, 0x07, 0x7c, 0x52, 0x9c, 0x36, 0x76, 0x4a, 0x85
]);
pub const SPEC_c47af653cbea: BindingSpec = BindingSpec::new(
  ID_c47af653cbea,
  BindingKind::Direct,
  ABI_c47af653cbea,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_c47af653cbea {
  const SPEC: BindingSpec = SPEC_c47af653cbea;
}

pub struct Binding_e42761e8d18e;
pub const ID_e42761e8d18e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetActiveBlueMageActionInSlot",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetActiveBlueMageActionInSlot(System.Int32)~System.UInt32"
);
pub const ABI_e42761e8d18e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x8a, 0x29, 0x6f, 0x76, 0xe8, 0x92, 0x56, 0x63, 0xa1, 0x31, 0xd3, 0xc1, 0x82, 0x35, 0x08, 0xb9, 0x79, 0x16,
  0xee, 0xcc, 0xbb, 0x5c, 0x72, 0x25, 0x68, 0x80, 0xcd, 0x6b, 0x0a, 0xe0, 0x68
]);
pub const SPEC_e42761e8d18e: BindingSpec = BindingSpec::new(
  ID_e42761e8d18e,
  BindingKind::Direct,
  ABI_e42761e8d18e,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_e42761e8d18e {
  const SPEC: BindingSpec = SPEC_e42761e8d18e;
}

pub struct Binding_21fb2f3969fd;
pub const ID_21fb2f3969fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetAdjustedActionId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetAdjustedActionId(System.UInt32)~System.UInt32"
);
pub const ABI_21fb2f3969fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x04, 0x49, 0x85, 0xff, 0xbd, 0x70, 0x6e, 0xc8, 0x49, 0x8f, 0x0a, 0xac, 0x65, 0x5e, 0x34, 0x36, 0x9e, 0xd5,
  0xb6, 0x1b, 0x25, 0x0d, 0x3c, 0x63, 0x49, 0x04, 0xf9, 0xcf, 0x00, 0x3e, 0x7a
]);
pub const SPEC_21fb2f3969fd: BindingSpec = BindingSpec::new(
  ID_21fb2f3969fd,
  BindingKind::Direct,
  ABI_21fb2f3969fd,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_21fb2f3969fd {
  const SPEC: BindingSpec = SPEC_21fb2f3969fd;
}

pub struct Binding_a60f1f51f7e2;
pub const ID_a60f1f51f7e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetCurrentCharges",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetCurrentCharges(System.UInt32)~System.UInt32"
);
pub const ABI_a60f1f51f7e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf7, 0x23, 0x23, 0x17, 0x02, 0x67, 0x2b, 0x67, 0x1e, 0x55, 0xd5, 0xff, 0x28, 0x9d, 0xda, 0x89, 0xd6, 0x43, 0x8a,
  0x8a, 0xf1, 0xcd, 0xb4, 0x0e, 0x25, 0x07, 0xb5, 0x2e, 0xc6, 0xec, 0x07, 0x36
]);
pub const SPEC_a60f1f51f7e2: BindingSpec = BindingSpec::new(
  ID_a60f1f51f7e2,
  BindingKind::Direct,
  ABI_a60f1f51f7e2,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_a60f1f51f7e2 {
  const SPEC: BindingSpec = SPEC_a60f1f51f7e2;
}

pub struct Binding_6f18dc62b62a;
pub const ID_6f18dc62b62a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetExtraParamForSummonAction",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetExtraParamForSummonAction(System.UInt32)~System.Byte"
);
pub const ABI_6f18dc62b62a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0xe9, 0x87, 0x2e, 0xe9, 0x73, 0x60, 0x06, 0xb1, 0xfc, 0xf0, 0x7c, 0x8c, 0xa7, 0x62, 0xb4, 0x54, 0xd0, 0x78,
  0xa5, 0x93, 0x6f, 0xa3, 0x6f, 0xba, 0xb0, 0x12, 0x1b, 0xa2, 0x92, 0xf8, 0x89
]);
pub const SPEC_6f18dc62b62a: BindingSpec = BindingSpec::new(
  ID_6f18dc62b62a,
  BindingKind::Direct,
  ABI_6f18dc62b62a,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_6f18dc62b62a {
  const SPEC: BindingSpec = SPEC_6f18dc62b62a;
}

pub struct Binding_18a1aebae562;
pub const ID_18a1aebae562: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetGroundPositionForCursor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetGroundPositionForCursor(System.Numerics.Vector3*)~System.Boolean"
);
pub const ABI_18a1aebae562: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x2a, 0x56, 0x25, 0x14, 0x44, 0xea, 0x5c, 0xea, 0xca, 0x26, 0xa3, 0x8b, 0xb0, 0xdc, 0xca, 0x11, 0x3d, 0xa6,
  0x61, 0x19, 0xb6, 0x1b, 0xf3, 0x94, 0x1e, 0xdc, 0xa3, 0x3d, 0x22, 0xa8, 0x14
]);
pub const SPEC_18a1aebae562: BindingSpec = BindingSpec::new(
  ID_18a1aebae562,
  BindingKind::Direct,
  ABI_18a1aebae562,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_18a1aebae562 {
  const SPEC: BindingSpec = SPEC_18a1aebae562;
}

pub struct Binding_878755d64d41;
pub const ID_878755d64d41: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetMaxCharges",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetMaxCharges(System.UInt32,System.UInt32)~System.UInt16"
);
pub const ABI_878755d64d41: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(16)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x60, 0x06, 0xee, 0xf2, 0x44, 0xc8, 0x51, 0xb3, 0x5b, 0x00, 0x27, 0x0f, 0xff, 0x07, 0x30, 0xcf, 0xd4, 0xac, 0x1e,
  0x96, 0x46, 0x08, 0x6b, 0xfc, 0xf1, 0x4c, 0x81, 0x78, 0x1a, 0xb3, 0xf8, 0x66
]);
pub const SPEC_878755d64d41: BindingSpec = BindingSpec::new(
  ID_878755d64d41,
  BindingKind::Direct,
  ABI_878755d64d41,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_878755d64d41 {
  const SPEC: BindingSpec = SPEC_878755d64d41;
}

pub struct Binding_7102db5aa317;
pub const ID_7102db5aa317: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetRecastGroup",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetRecastGroup(System.Int32,System.UInt32)~System.Int32"
);
pub const ABI_7102db5aa317: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x3b, 0xce, 0x71, 0x8c, 0x00, 0x1d, 0xc0, 0xc8, 0xb3, 0xaf, 0x03, 0xc5, 0x9a, 0xd7, 0xc7, 0x89, 0x31, 0xb0,
  0xb2, 0xd1, 0x3b, 0x11, 0xaf, 0x6b, 0x41, 0x30, 0xe6, 0xb8, 0x0a, 0x11, 0x9a
]);
pub const SPEC_7102db5aa317: BindingSpec = BindingSpec::new(
  ID_7102db5aa317,
  BindingKind::Direct,
  ABI_7102db5aa317,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_7102db5aa317 {
  const SPEC: BindingSpec = SPEC_7102db5aa317;
}

pub struct Binding_21be38c63a60;
pub const ID_21be38c63a60: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetRecastGroupDetail",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetRecastGroupDetail(System.Int32)~FFXIVClientStructs.FFXIV.Client.Game.RecastDetail*"
);
pub const ABI_21be38c63a60: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcc, 0xf8, 0xd9, 0x4c, 0xe9, 0x1c, 0x7e, 0x29, 0x5a, 0x8e, 0x8f, 0x40, 0x4e, 0x90, 0xb1, 0x1f, 0x30, 0xd8, 0xc4,
  0x8d, 0xc3, 0xbf, 0x49, 0x20, 0x00, 0xbd, 0xf5, 0xae, 0x86, 0xa2, 0x4a, 0xd9
]);
pub const SPEC_21be38c63a60: BindingSpec = BindingSpec::new(
  ID_21be38c63a60,
  BindingKind::Direct,
  ABI_21be38c63a60,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_21be38c63a60 {
  const SPEC: BindingSpec = SPEC_21be38c63a60;
}

pub struct Binding_096e20ee48b8;
pub const ID_096e20ee48b8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "GetRecastTimeForGroup",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.GetRecastTimeForGroup(System.Int32)~System.Single"
);
pub const ABI_096e20ee48b8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0xdc, 0x15, 0x76, 0x7e, 0x4a, 0xce, 0x47, 0xd5, 0x19, 0xf8, 0xfc, 0x54, 0x19, 0x93, 0x65, 0x52, 0xee, 0x75,
  0x47, 0x12, 0xa8, 0xb1, 0x1d, 0xdc, 0x2c, 0xf7, 0xf8, 0x25, 0x74, 0x27, 0x29
]);
pub const SPEC_096e20ee48b8: BindingSpec = BindingSpec::new(
  ID_096e20ee48b8,
  BindingKind::Direct,
  ABI_096e20ee48b8,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_096e20ee48b8 {
  const SPEC: BindingSpec = SPEC_096e20ee48b8;
}

pub struct Binding_e7c41fa3bcea;
pub const ID_e7c41fa3bcea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.ActionManager*"
);
pub const ABI_e7c41fa3bcea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x84, 0xc5, 0xc3, 0x48, 0x13, 0x94, 0xca, 0x73, 0xc2, 0xd6, 0xbd, 0x9f, 0xbc, 0x8b, 0x18, 0x27, 0x95, 0x26,
  0x11, 0xf8, 0xd6, 0x84, 0x97, 0xca, 0x32, 0x7e, 0x16, 0xf3, 0x7d, 0xb0, 0x81
]);
pub const SPEC_e7c41fa3bcea: BindingSpec = BindingSpec::new(
  ID_e7c41fa3bcea,
  BindingKind::Static,
  ABI_e7c41fa3bcea,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_e7c41fa3bcea {
  const SPEC: BindingSpec = SPEC_e7c41fa3bcea;
}

pub struct Binding_f9ab032d701c;
pub const ID_f9ab032d701c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "OnCastCancelled",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.OnCastCancelled"
);
pub const ABI_f9ab032d701c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xda, 0x85, 0xfc, 0x2a, 0x37, 0x5a, 0x9b, 0x20, 0x62, 0x79, 0x3c, 0xc3, 0x66, 0xd1, 0x43, 0xcf, 0xa8, 0x19, 0x95,
  0xe7, 0xfc, 0xcb, 0x01, 0xdc, 0xc2, 0xb6, 0x8d, 0x87, 0x8b, 0xca, 0xc8, 0x3a
]);
pub const SPEC_f9ab032d701c: BindingSpec = BindingSpec::new(
  ID_f9ab032d701c,
  BindingKind::Direct,
  ABI_f9ab032d701c,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_f9ab032d701c {
  const SPEC: BindingSpec = SPEC_f9ab032d701c;
}

pub struct Binding_886fbbd07561;
pub const ID_886fbbd07561: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "SetBlueMageActions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.SetBlueMageActions(System.UInt32*)~System.Boolean"
);
pub const ABI_886fbbd07561: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0x1c, 0x8e, 0xde, 0x84, 0x65, 0x88, 0x59, 0x23, 0x54, 0x5e, 0x19, 0xd9, 0xb8, 0xdc, 0xa2, 0xa6, 0x16, 0xfa,
  0xbc, 0x85, 0xfe, 0xb1, 0x1e, 0xfa, 0x99, 0x43, 0x24, 0xde, 0x26, 0x72, 0x00
]);
pub const SPEC_886fbbd07561: BindingSpec = BindingSpec::new(
  ID_886fbbd07561,
  BindingKind::Direct,
  ABI_886fbbd07561,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_886fbbd07561 {
  const SPEC: BindingSpec = SPEC_886fbbd07561;
}

pub struct Binding_224cc8cd94b4;
pub const ID_224cc8cd94b4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "SwapBlueMageActionSlots",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.SwapBlueMageActionSlots(System.Int32,System.Int32)"
);
pub const ABI_224cc8cd94b4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa4, 0xf4, 0xe0, 0x14, 0xf7, 0x32, 0x26, 0x35, 0x1c, 0xd0, 0xd7, 0xfe, 0x36, 0xe8, 0xca, 0xc6, 0xd6, 0x5c, 0xa2,
  0x1f, 0x84, 0x76, 0xeb, 0x36, 0xa8, 0x4b, 0xc5, 0x7d, 0x71, 0xcf, 0x63, 0xcf
]);
pub const SPEC_224cc8cd94b4: BindingSpec = BindingSpec::new(
  ID_224cc8cd94b4,
  BindingKind::Direct,
  ABI_224cc8cd94b4,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_224cc8cd94b4 {
  const SPEC: BindingSpec = SPEC_224cc8cd94b4;
}

pub struct Binding_0a5666853147;
pub const ID_0a5666853147: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "ActionManager",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.ActionManager.Update"
);
pub const ABI_0a5666853147: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0xf2, 0x6d, 0x85, 0x99, 0x52, 0xcd, 0x72, 0x9e, 0x5d, 0xae, 0x84, 0x71, 0xae, 0x8f, 0x54, 0x7e, 0x4f, 0xab,
  0x22, 0x75, 0xe2, 0x93, 0x9b, 0x3e, 0x5f, 0x87, 0x37, 0x9f, 0xa6, 0x94, 0x44
]);
pub const SPEC_0a5666853147: BindingSpec = BindingSpec::new(
  ID_0a5666853147,
  BindingKind::Direct,
  ABI_0a5666853147,
  super::layouts_000::Layout_67ee213ecdf2
);
impl Binding for Binding_0a5666853147 {
  const SPEC: BindingSpec = SPEC_0a5666853147;
}

pub struct Binding_904ac1753839;
pub const ID_904ac1753839: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BGMSystem",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BGMSystem.Instance~FFXIVClientStructs.FFXIV.Client.Game.BGMSystem*"
);
pub const ABI_904ac1753839: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xa2, 0x24, 0xce, 0xf5, 0x71, 0x45, 0xdf, 0xb1, 0xeb, 0x44, 0x16, 0x9e, 0x3a, 0x39, 0x08, 0x57, 0x71, 0x4e,
  0x27, 0xd7, 0xce, 0xdc, 0xfa, 0xd4, 0xeb, 0x80, 0xb0, 0x36, 0x5d, 0x62, 0x2d
]);
pub const SPEC_904ac1753839: BindingSpec = BindingSpec::new(
  ID_904ac1753839,
  BindingKind::Static,
  ABI_904ac1753839,
  super::layouts_000::Layout_74b75bba4588
);
impl Binding for Binding_904ac1753839 {
  const SPEC: BindingSpec = SPEC_904ac1753839;
}

pub struct Binding_d10e471dee15;
pub const ID_d10e471dee15: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BGMSystem",
  "ResetBGM",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BGMSystem.ResetBGM(System.UInt32)"
);
pub const ABI_d10e471dee15: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x3f, 0xa8, 0xbe, 0x95, 0x54, 0x11, 0xea, 0xd3, 0x80, 0x16, 0x71, 0x8f, 0x97, 0x3b, 0x08, 0xdc, 0x2d, 0xb7,
  0x09, 0xd0, 0xf2, 0xba, 0x82, 0xd9, 0xf7, 0xf0, 0xd4, 0xa2, 0x21, 0xb9, 0x3a
]);
pub const SPEC_d10e471dee15: BindingSpec = BindingSpec::new(
  ID_d10e471dee15,
  BindingKind::Direct,
  ABI_d10e471dee15,
  super::layouts_000::Layout_74b75bba4588
);
impl Binding for Binding_d10e471dee15 {
  const SPEC: BindingSpec = SPEC_d10e471dee15;
}

pub struct Binding_0c0ebad8b7c6;
pub const ID_0c0ebad8b7c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BGMSystem",
  "SetBGM",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BGMSystem.SetBGM(System.UInt16,System.UInt32,System.Byte,System.Boolean,System.UInt32,System.UInt32,System.UInt32,System.Byte,System.Byte,System.Single)"
);
pub const ABI_0c0ebad8b7c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x62, 0xad, 0xbb, 0xa5, 0xa6, 0x61, 0xcf, 0x57, 0xa2, 0x66, 0x90, 0xcb, 0xfc, 0xa0, 0x6b, 0x03, 0x56, 0xda,
  0xf5, 0xe7, 0x1c, 0x35, 0x09, 0xc1, 0x0d, 0x56, 0x0f, 0xd6, 0x39, 0x58, 0xb2
]);
pub const SPEC_0c0ebad8b7c6: BindingSpec = BindingSpec::new(
  ID_0c0ebad8b7c6,
  BindingKind::Direct,
  ABI_0c0ebad8b7c6,
  super::layouts_000::Layout_74b75bba4588
);
impl Binding for Binding_0c0ebad8b7c6 {
  const SPEC: BindingSpec = SPEC_0c0ebad8b7c6;
}

pub struct Binding_2535b25e6fe5;
pub const ID_2535b25e6fe5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BattleLog",
  "AddLogMessage",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BattleLog.AddLogMessage(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Int32,System.Int32,System.Int32,System.Int32,System.Single)"
);
pub const ABI_2535b25e6fe5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x99, 0x9c, 0x1d, 0x7e, 0x21, 0xdd, 0x45, 0xae, 0xcd, 0x52, 0x5a, 0xb8, 0xc9, 0x4d, 0x48, 0x9f, 0xe8, 0x33,
  0x92, 0x76, 0x41, 0xd8, 0x7e, 0xc5, 0x05, 0x36, 0x63, 0x03, 0xd9, 0xcd, 0x8e
]);
pub const SPEC_2535b25e6fe5: BindingSpec = BindingSpec::new(
  ID_2535b25e6fe5,
  BindingKind::Direct,
  ABI_2535b25e6fe5,
  super::layouts_000::Layout_c0fb55946213
);
impl Binding for Binding_2535b25e6fe5 {
  const SPEC: BindingSpec = SPEC_2535b25e6fe5;
}

pub struct Binding_7d0afdafd9a5;
pub const ID_7d0afdafd9a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BattleLog",
  "AddLogMessage3Params",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BattleLog.AddLogMessage3Params(System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Int32,System.Int32,System.Int32,System.Single)"
);
pub const ABI_7d0afdafd9a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Float(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0x5c, 0x02, 0xa4, 0x2d, 0x7c, 0xa1, 0x26, 0x39, 0xb5, 0x9e, 0xe4, 0x5c, 0x8e, 0x99, 0x03, 0xea, 0xcf, 0x94,
  0x92, 0x38, 0xa0, 0x05, 0x63, 0xe5, 0x44, 0x8b, 0xa1, 0xf0, 0x29, 0x13, 0xc6
]);
pub const SPEC_7d0afdafd9a5: BindingSpec = BindingSpec::new(
  ID_7d0afdafd9a5,
  BindingKind::Direct,
  ABI_7d0afdafd9a5,
  super::layouts_000::Layout_c0fb55946213
);
impl Binding for Binding_7d0afdafd9a5 {
  const SPEC: BindingSpec = SPEC_7d0afdafd9a5;
}

pub struct Binding_b4db93c8d1ea;
pub const ID_b4db93c8d1ea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BattleLog",
  "AddToScreenLogWithLogMessageId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BattleLog.AddToScreenLogWithLogMessageId(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Int32,System.Byte,System.UInt32,System.Int32,System.Int32,System.Int32)"
);
pub const ABI_b4db93c8d1ea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfa, 0xb9, 0x02, 0xec, 0xbf, 0x17, 0xa9, 0xca, 0x0c, 0x17, 0xf8, 0xa1, 0x83, 0x81, 0x4a, 0x91, 0x03, 0x6c, 0x24,
  0xfd, 0x03, 0xff, 0xd1, 0xab, 0xd1, 0x94, 0xea, 0x17, 0x81, 0xb9, 0xd9, 0xd7
]);
pub const SPEC_b4db93c8d1ea: BindingSpec = BindingSpec::new(
  ID_b4db93c8d1ea,
  BindingKind::Direct,
  ABI_b4db93c8d1ea,
  super::layouts_000::Layout_c0fb55946213
);
impl Binding for Binding_b4db93c8d1ea {
  const SPEC: BindingSpec = SPEC_b4db93c8d1ea;
}

pub struct Binding_b037f005f6c6;
pub const ID_b037f005f6c6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "BattleLog",
  "AddToScreenLogWithScreenLogKind",
  "M:FFXIVClientStructs.FFXIV.Client.Game.BattleLog.AddToScreenLogWithScreenLogKind(FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*,System.Int32,System.Byte,System.Byte,System.UInt32,System.Int32,System.Int32,System.Int32)"
);
pub const ABI_b037f005f6c6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0x53, 0x83, 0x71, 0xeb, 0x5a, 0xf3, 0xe6, 0xdf, 0x59, 0x4b, 0x00, 0xf6, 0xbc, 0xdb, 0x25, 0xe7, 0xd9, 0x12,
  0x70, 0x74, 0x58, 0x15, 0x41, 0x87, 0x7b, 0x52, 0xf0, 0xde, 0x00, 0x8a, 0x47
]);
pub const SPEC_b037f005f6c6: BindingSpec = BindingSpec::new(
  ID_b037f005f6c6,
  BindingKind::Direct,
  ABI_b037f005f6c6,
  super::layouts_000::Layout_c0fb55946213
);
impl Binding for Binding_b037f005f6c6 {
  const SPEC: BindingSpec = SPEC_b037f005f6c6;
}

pub struct Binding_1fa4a3b55dcf;
pub const ID_1fa4a3b55dcf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CSBonusManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CSBonusManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.CSBonusManager*"
);
pub const ABI_1fa4a3b55dcf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0x75, 0x2b, 0xf0, 0x77, 0xf7, 0x21, 0xaa, 0x6f, 0x79, 0xc2, 0x03, 0x4a, 0x79, 0x7a, 0xca, 0xb1, 0xae, 0x18,
  0x52, 0x66, 0x61, 0xec, 0x8e, 0x9d, 0x33, 0x86, 0xfa, 0x0c, 0x08, 0x94, 0xdb
]);
pub const SPEC_1fa4a3b55dcf: BindingSpec = BindingSpec::new(
  ID_1fa4a3b55dcf,
  BindingKind::Static,
  ABI_1fa4a3b55dcf,
  super::layouts_000::Layout_8b2f4fa5d7f0
);
impl Binding for Binding_1fa4a3b55dcf {
  const SPEC: BindingSpec = SPEC_1fa4a3b55dcf;
}

pub struct Binding_b80c83774417;
pub const ID_b80c83774417: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetCameraTargetObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetCameraTargetObject~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_b80c83774417: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0x65, 0x08, 0x34, 0x5e, 0x51, 0x4b, 0x52, 0xe2, 0xbd, 0x89, 0xa2, 0x97, 0x9b, 0x7d, 0x57, 0xb0, 0x41, 0xa3,
  0x31, 0xee, 0x3d, 0x7a, 0x3c, 0xcf, 0x7d, 0x14, 0xc9, 0xb8, 0xa7, 0x01, 0x6c
]);
pub const SPEC_b80c83774417: BindingSpec = BindingSpec::new(
  ID_b80c83774417,
  BindingKind::Virtual,
  ABI_b80c83774417,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_b80c83774417 {
  const SPEC: BindingSpec = SPEC_b80c83774417;
}

pub struct Binding_1a85528cb43f;
pub const ID_1a85528cb43f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetInputDeltaHMultiplier",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetInputDeltaHMultiplier~System.Single"
);
pub const ABI_1a85528cb43f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xa1, 0x6c, 0x47, 0x79, 0xfb, 0xec, 0xfb, 0xe3, 0xf9, 0x08, 0x99, 0xce, 0x8f, 0x11, 0x3c, 0xa5, 0x0b, 0xea,
  0x6f, 0x42, 0xf6, 0x89, 0xb4, 0x1f, 0x1d, 0x99, 0xa2, 0xcf, 0x19, 0xb3, 0xd5
]);
pub const SPEC_1a85528cb43f: BindingSpec = BindingSpec::new(
  ID_1a85528cb43f,
  BindingKind::Virtual,
  ABI_1a85528cb43f,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_1a85528cb43f {
  const SPEC: BindingSpec = SPEC_1a85528cb43f;
}

pub struct Binding_689d12130919;
pub const ID_689d12130919: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetInputDeltaVMultiplier",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetInputDeltaVMultiplier~System.Single"
);
pub const ABI_689d12130919: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x1a, 0x07, 0x4f, 0x59, 0x9a, 0xe6, 0xb4, 0xfc, 0x19, 0x9a, 0x23, 0x0e, 0x15, 0x6c, 0xd4, 0x56, 0x6c, 0xae,
  0x58, 0x4e, 0x0c, 0x86, 0x42, 0xbe, 0x9d, 0x0b, 0x06, 0x1a, 0x91, 0x0e, 0xad
]);
pub const SPEC_689d12130919: BindingSpec = BindingSpec::new(
  ID_689d12130919,
  BindingKind::Virtual,
  ABI_689d12130919,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_689d12130919 {
  const SPEC: BindingSpec = SPEC_689d12130919;
}

pub struct Binding_daf7c2889c01;
pub const ID_daf7c2889c01: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetTargetObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetTargetObject~FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*"
);
pub const ABI_daf7c2889c01: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc0, 0xbd, 0x93, 0x5f, 0xd1, 0xa2, 0x6c, 0x8a, 0xb2, 0x75, 0x16, 0x41, 0x50, 0x49, 0x08, 0xe4, 0x40, 0x99, 0x9d,
  0x39, 0xf3, 0x58, 0x88, 0x4f, 0x23, 0x7f, 0x61, 0x23, 0xd1, 0x16, 0x0f, 0x24
]);
pub const SPEC_daf7c2889c01: BindingSpec = BindingSpec::new(
  ID_daf7c2889c01,
  BindingKind::Virtual,
  ABI_daf7c2889c01,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_daf7c2889c01 {
  const SPEC: BindingSpec = SPEC_daf7c2889c01;
}

pub struct Binding_445d5c17e6e1;
pub const ID_445d5c17e6e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetTiltOffset",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetTiltOffset~System.Single"
);
pub const ABI_445d5c17e6e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8d, 0x21, 0xb3, 0xc2, 0xe9, 0xb7, 0xa5, 0x62, 0xd9, 0x6a, 0x33, 0x31, 0xef, 0xbd, 0x48, 0xbd, 0x91, 0x71, 0xac,
  0xc2, 0x8e, 0x45, 0x7f, 0x2f, 0x15, 0x07, 0xd3, 0x82, 0xd3, 0x9f, 0x7d, 0x35
]);
pub const SPEC_445d5c17e6e1: BindingSpec = BindingSpec::new(
  ID_445d5c17e6e1,
  BindingKind::Virtual,
  ABI_445d5c17e6e1,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_445d5c17e6e1 {
  const SPEC: BindingSpec = SPEC_445d5c17e6e1;
}

pub struct Binding_b2ac61dd9fea;
pub const ID_b2ac61dd9fea: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetZoomModeToggleSpeedMultiplier",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetZoomModeToggleSpeedMultiplier~System.Single"
);
pub const ABI_b2ac61dd9fea: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0xc4, 0x63, 0x6a, 0x5a, 0x4b, 0x79, 0x87, 0x75, 0x55, 0x96, 0xdb, 0xab, 0xbe, 0xb5, 0x06, 0x39, 0x31, 0xd5,
  0xc5, 0xa3, 0x34, 0xd1, 0xb2, 0x68, 0xfe, 0x46, 0x5f, 0xcd, 0x5d, 0x6f, 0x0d
]);
pub const SPEC_b2ac61dd9fea: BindingSpec = BindingSpec::new(
  ID_b2ac61dd9fea,
  BindingKind::Virtual,
  ABI_b2ac61dd9fea,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_b2ac61dd9fea {
  const SPEC: BindingSpec = SPEC_b2ac61dd9fea;
}

pub struct Binding_c91cc2e7fa00;
pub const ID_c91cc2e7fa00: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "GetZoomSpeed",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.GetZoomSpeed~System.Single"
);
pub const ABI_c91cc2e7fa00: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd1, 0xcc, 0x2b, 0x78, 0x2a, 0xb6, 0xc7, 0x48, 0xce, 0x6e, 0x9d, 0x53, 0x64, 0x1e, 0x0e, 0xef, 0x83, 0xa7, 0x9d,
  0xc8, 0x3b, 0x41, 0x9c, 0x86, 0x3d, 0x1b, 0x82, 0x8a, 0x4a, 0x60, 0xca, 0x60
]);
pub const SPEC_c91cc2e7fa00: BindingSpec = BindingSpec::new(
  ID_c91cc2e7fa00,
  BindingKind::Virtual,
  ABI_c91cc2e7fa00,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_c91cc2e7fa00 {
  const SPEC: BindingSpec = SPEC_c91cc2e7fa00;
}

pub struct Binding_59735356137e;
pub const ID_59735356137e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "LoadConfigOptions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.LoadConfigOptions"
);
pub const ABI_59735356137e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x6a, 0x88, 0xa0, 0xdf, 0x83, 0x07, 0x23, 0x8b, 0xce, 0x49, 0xdd, 0x1a, 0xd7, 0x15, 0x75, 0xf0, 0x42, 0x45,
  0x52, 0x7d, 0xd0, 0x35, 0x9a, 0xc3, 0xb7, 0xc1, 0x90, 0x84, 0xc4, 0x89, 0x0d
]);
pub const SPEC_59735356137e: BindingSpec = BindingSpec::new(
  ID_59735356137e,
  BindingKind::Virtual,
  ABI_59735356137e,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_59735356137e {
  const SPEC: BindingSpec = SPEC_59735356137e;
}

pub struct Binding_b29cae3b277e;
pub const ID_b29cae3b277e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "ResetConfigOptions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.ResetConfigOptions"
);
pub const ABI_b29cae3b277e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0x09, 0x57, 0xc3, 0x74, 0xbb, 0xec, 0xa9, 0x44, 0x46, 0x04, 0x6a, 0xfd, 0xbd, 0x52, 0x09, 0xcc, 0x04, 0x5d,
  0x1b, 0xde, 0x59, 0xbb, 0x12, 0xe7, 0xd7, 0xd4, 0xe7, 0x09, 0x19, 0x20, 0x98
]);
pub const SPEC_b29cae3b277e: BindingSpec = BindingSpec::new(
  ID_b29cae3b277e,
  BindingKind::Virtual,
  ABI_b29cae3b277e,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_b29cae3b277e {
  const SPEC: BindingSpec = SPEC_b29cae3b277e;
}

pub struct Binding_8820c3a240a4;
pub const ID_8820c3a240a4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "SaveConfigOptions",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.SaveConfigOptions"
);
pub const ABI_8820c3a240a4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x09, 0xd1, 0x7e, 0xd1, 0xa4, 0xfe, 0xab, 0x6d, 0x2b, 0x59, 0x09, 0x3b, 0x80, 0xf0, 0xc8, 0xef, 0xd6, 0x92,
  0xcc, 0x70, 0x25, 0xb9, 0xb1, 0x9a, 0xec, 0xff, 0xa0, 0xfd, 0x4c, 0x50, 0xda
]);
pub const SPEC_8820c3a240a4: BindingSpec = BindingSpec::new(
  ID_8820c3a240a4,
  BindingKind::Virtual,
  ABI_8820c3a240a4,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_8820c3a240a4 {
  const SPEC: BindingSpec = SPEC_8820c3a240a4;
}

pub struct Binding_97d653d420c3;
pub const ID_97d653d420c3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "SetTiltOffset",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.SetTiltOffset(System.Single)"
);
pub const ABI_97d653d420c3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdf, 0xf9, 0x6e, 0x71, 0x5a, 0x50, 0xa4, 0x52, 0x44, 0x0d, 0x8c, 0x7d, 0xa1, 0x2d, 0x71, 0xa7, 0xb0, 0x76, 0x69,
  0x64, 0x7f, 0xed, 0x85, 0x24, 0xb5, 0xd9, 0xd8, 0xa9, 0x42, 0xc7, 0x5a, 0xde
]);
pub const SPEC_97d653d420c3: BindingSpec = BindingSpec::new(
  ID_97d653d420c3,
  BindingKind::Virtual,
  ABI_97d653d420c3,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_97d653d420c3 {
  const SPEC: BindingSpec = SPEC_97d653d420c3;
}

pub struct Binding_0937642f4412;
pub const ID_0937642f4412: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "Camera",
  "UpdateTiltOffset",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Camera.UpdateTiltOffset~System.Boolean"
);
pub const ABI_0937642f4412: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xe3, 0x4d, 0xed, 0x82, 0x2d, 0x32, 0x2c, 0x96, 0x90, 0x91, 0x88, 0x62, 0xb9, 0x7c, 0xba, 0xc0, 0x6d, 0x3b,
  0x30, 0x32, 0x83, 0x09, 0x91, 0x73, 0x3b, 0x57, 0x92, 0xeb, 0xda, 0x01, 0xe8
]);
pub const SPEC_0937642f4412: BindingSpec = BindingSpec::new(
  ID_0937642f4412,
  BindingKind::Virtual,
  ABI_0937642f4412,
  super::layouts_000::Layout_32aa5b582f9d
);
impl Binding for Binding_0937642f4412 {
  const SPEC: BindingSpec = SPEC_0937642f4412;
}

pub struct Binding_4f86845d18f7;
pub const ID_4f86845d18f7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "CalculateSceneCameraPitch",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.CalculateSceneCameraPitch~System.Single"
);
pub const ABI_4f86845d18f7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x08, 0x4a, 0x66, 0xb0, 0x09, 0xa9, 0x7e, 0x2a, 0x5c, 0x2e, 0xe2, 0xbb, 0x11, 0x83, 0xfe, 0xb1, 0x50, 0xc2,
  0xd5, 0x8a, 0x76, 0x2c, 0x73, 0x59, 0x67, 0x69, 0x90, 0x92, 0xe0, 0xef, 0x59
]);
pub const SPEC_4f86845d18f7: BindingSpec = BindingSpec::new(
  ID_4f86845d18f7,
  BindingKind::Virtual,
  ABI_4f86845d18f7,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_4f86845d18f7 {
  const SPEC: BindingSpec = SPEC_4f86845d18f7;
}

pub struct Binding_66f098571a94;
pub const ID_66f098571a94: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "CalculateSceneCameraYaw",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.CalculateSceneCameraYaw~System.Single"
);
pub const ABI_66f098571a94: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Float(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3b, 0xcb, 0xd2, 0xf5, 0x01, 0x8b, 0x24, 0xd9, 0x85, 0x5a, 0xcb, 0x7f, 0xa4, 0x72, 0x5e, 0x8d, 0xce, 0x6a, 0x95,
  0x91, 0x97, 0x05, 0x43, 0x23, 0x15, 0x77, 0x6b, 0x16, 0x03, 0xbf, 0xd7, 0x06
]);
pub const SPEC_66f098571a94: BindingSpec = BindingSpec::new(
  ID_66f098571a94,
  BindingKind::Virtual,
  ABI_66f098571a94,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_66f098571a94 {
  const SPEC: BindingSpec = SPEC_66f098571a94;
}

pub struct Binding_7743d826fa63;
pub const ID_7743d826fa63: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "ResetAngles",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.ResetAngles"
);
pub const ABI_7743d826fa63: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x89, 0x1a, 0x12, 0x27, 0x71, 0x47, 0x4e, 0x12, 0x5f, 0x4b, 0x20, 0xa7, 0xcd, 0x82, 0x3f, 0x20, 0x64, 0x09, 0xae,
  0x7f, 0x67, 0x19, 0x47, 0xf8, 0xf8, 0xd8, 0x06, 0x7c, 0xa5, 0x8f, 0xc5, 0x1a
]);
pub const SPEC_7743d826fa63: BindingSpec = BindingSpec::new(
  ID_7743d826fa63,
  BindingKind::Virtual,
  ABI_7743d826fa63,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_7743d826fa63 {
  const SPEC: BindingSpec = SPEC_7743d826fa63;
}

pub struct Binding_4416ce20334b;
pub const ID_4416ce20334b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "ResetAngles2",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.ResetAngles2"
);
pub const ABI_4416ce20334b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xb0, 0x34, 0xf1, 0xbd, 0x9a, 0x91, 0xcd, 0x33, 0x26, 0xa2, 0x5b, 0x81, 0xaa, 0x44, 0x23, 0xe3, 0x9c, 0x55,
  0x1f, 0x83, 0x43, 0x1c, 0x1c, 0x60, 0x20, 0x28, 0x42, 0x95, 0x26, 0xae, 0xdb
]);
pub const SPEC_4416ce20334b: BindingSpec = BindingSpec::new(
  ID_4416ce20334b,
  BindingKind::Virtual,
  ABI_4416ce20334b,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_4416ce20334b {
  const SPEC: BindingSpec = SPEC_4416ce20334b;
}

pub struct Binding_1cee47285906;
pub const ID_1cee47285906: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "ShouldDrawGameObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.ShouldDrawGameObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,FFXIVClientStructs.FFXIV.Common.Math.Vector3*,FFXIVClientStructs.FFXIV.Common.Math.Vector3*)~System.Boolean"
);
pub const ABI_1cee47285906: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0xc7, 0xd9, 0xd4, 0x2d, 0x11, 0x0b, 0x89, 0xbf, 0xb3, 0x12, 0xda, 0x2c, 0x52, 0xec, 0xa8, 0xb1, 0x0d, 0xa7,
  0x8d, 0x9c, 0xad, 0x9f, 0x58, 0x74, 0x0a, 0x03, 0xce, 0x3f, 0x0a, 0xfc, 0xf2
]);
pub const SPEC_1cee47285906: BindingSpec = BindingSpec::new(
  ID_1cee47285906,
  BindingKind::Direct,
  ABI_1cee47285906,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_1cee47285906 {
  const SPEC: BindingSpec = SPEC_1cee47285906;
}

pub struct Binding_70a5a97179aa;
pub const ID_70a5a97179aa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CameraBase",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CameraBase.Update"
);
pub const ABI_70a5a97179aa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x57, 0x1c, 0x74, 0xdb, 0xe1, 0x19, 0x1f, 0xfb, 0x78, 0xb2, 0x22, 0x59, 0x4a, 0x75, 0x6c, 0x08, 0xbd, 0xa7, 0x9d,
  0x07, 0x84, 0x6c, 0xb9, 0xd6, 0xe7, 0x56, 0xab, 0xd5, 0x8c, 0x67, 0x68, 0x5c
]);
pub const SPEC_70a5a97179aa: BindingSpec = BindingSpec::new(
  ID_70a5a97179aa,
  BindingKind::Virtual,
  ABI_70a5a97179aa,
  super::layouts_000::Layout_79bfbd45ea8f
);
impl Binding for Binding_70a5a97179aa {
  const SPEC: BindingSpec = SPEC_70a5a97179aa;
}
