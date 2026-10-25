#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_20a95b96744c;
pub const ID_20a95b96744c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "HudStatus",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.HudStatus.Update(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*)"
);
pub const ABI_20a95b96744c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0c, 0x88, 0x96, 0xa4, 0x41, 0xca, 0x38, 0xd3, 0xd7, 0x50, 0xa4, 0x9a, 0xd9, 0xe6, 0x26, 0x46, 0x2c, 0x40, 0x2c,
  0xac, 0x22, 0x67, 0xef, 0xc1, 0x7e, 0x8f, 0x65, 0xa0, 0x24, 0x8b, 0x9f, 0x30
]);
pub const SPEC_20a95b96744c: BindingSpec = BindingSpec::new(
  ID_20a95b96744c,
  BindingKind::Direct,
  ABI_20a95b96744c,
  super::layouts_016::Layout_36fcb15542d8
);
impl Binding for Binding_20a95b96744c {
  const SPEC: BindingSpec = SPEC_20a95b96744c;
}

pub struct Binding_b8dc8b4036d7;
pub const ID_b8dc8b4036d7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "HudStatus",
  "UpdateCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.HudStatus.UpdateCharacter(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*)"
);
pub const ABI_b8dc8b4036d7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x17, 0x15, 0xd7, 0x7a, 0x62, 0x9d, 0x69, 0xae, 0x73, 0xf3, 0x92, 0x0b, 0x10, 0x81, 0x63, 0xcc, 0xa4, 0x88, 0x89,
  0x7c, 0x59, 0xa4, 0xc6, 0x22, 0xde, 0x60, 0x0a, 0x7d, 0xae, 0x16, 0x52, 0xd0
]);
pub const SPEC_b8dc8b4036d7: BindingSpec = BindingSpec::new(
  ID_b8dc8b4036d7,
  BindingKind::Direct,
  ABI_b8dc8b4036d7,
  super::layouts_016::Layout_36fcb15542d8
);
impl Binding for Binding_b8dc8b4036d7 {
  const SPEC: BindingSpec = SPEC_b8dc8b4036d7;
}

pub struct Binding_d0eca833c106;
pub const ID_d0eca833c106: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "HudStatus",
  "UpdateCharacterRecorded",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.HudStatus.UpdateCharacterRecorded(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Client.Game.Character.BattleChara*)"
);
pub const ABI_d0eca833c106: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x16, 0xea, 0xdb, 0x2d, 0x84, 0x34, 0x6c, 0x43, 0x5a, 0xdd, 0xcd, 0x5f, 0x43, 0xb5, 0xae, 0x85, 0x87, 0xfd, 0x9d,
  0x20, 0x8b, 0x34, 0xe2, 0x6e, 0xe2, 0x09, 0x70, 0x93, 0x49, 0x1e, 0x0c, 0xf7
]);
pub const SPEC_d0eca833c106: BindingSpec = BindingSpec::new(
  ID_d0eca833c106,
  BindingKind::Direct,
  ABI_d0eca833c106,
  super::layouts_016::Layout_36fcb15542d8
);
impl Binding for Binding_d0eca833c106 {
  const SPEC: BindingSpec = SPEC_d0eca833c106;
}

pub struct Binding_098c7262686b;
pub const ID_098c7262686b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "LobbyData",
  "GetCharacterEntryByIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.LobbyData.GetCharacterEntryByIndex(System.Int32,System.Int32,System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterEntry*"
);
pub const ABI_098c7262686b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa9, 0x08, 0x8f, 0x70, 0xb0, 0xaa, 0x3a, 0xdf, 0xd4, 0xbc, 0x18, 0xfd, 0xf6, 0xf7, 0xd9, 0x07, 0xc5, 0x1f, 0x48,
  0xd1, 0x48, 0x8b, 0x00, 0xa4, 0xa9, 0x71, 0x75, 0xcb, 0x26, 0xe4, 0xc6, 0x78
]);
pub const SPEC_098c7262686b: BindingSpec = BindingSpec::new(
  ID_098c7262686b,
  BindingKind::Direct,
  ABI_098c7262686b,
  super::layouts_017::Layout_8442f7cbc6ed
);
impl Binding for Binding_098c7262686b {
  const SPEC: BindingSpec = SPEC_098c7262686b;
}

pub struct Binding_e717f84390a5;
pub const ID_e717f84390a5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "LobbyData",
  "GetCharacterEntryFromServer",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.LobbyData.GetCharacterEntryFromServer(System.Byte,System.UInt64)~FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterEntry*"
);
pub const ABI_e717f84390a5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0b, 0x45, 0xa5, 0x49, 0x45, 0x23, 0xa6, 0x87, 0xbf, 0x34, 0x20, 0x8f, 0x4a, 0xe6, 0x6b, 0x2f, 0xc7, 0x4a, 0xc5,
  0x4b, 0x91, 0xdc, 0xaf, 0x14, 0xc3, 0xb3, 0x03, 0x9b, 0xf1, 0xaf, 0x5e, 0x56
]);
pub const SPEC_e717f84390a5: BindingSpec = BindingSpec::new(
  ID_e717f84390a5,
  BindingKind::Direct,
  ABI_e717f84390a5,
  super::layouts_017::Layout_8442f7cbc6ed
);
impl Binding for Binding_e717f84390a5 {
  const SPEC: BindingSpec = SPEC_e717f84390a5;
}

pub struct Binding_d60310225dfe;
pub const ID_d60310225dfe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "RecipeSearchContext",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext*"
);
pub const ABI_d60310225dfe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0x83, 0xe1, 0x82, 0xe6, 0x88, 0x88, 0xaf, 0x57, 0x8b, 0xd9, 0x55, 0xa7, 0x23, 0x47, 0xcd, 0xe4, 0x02, 0x65,
  0x79, 0x15, 0x95, 0xd1, 0xeb, 0x59, 0x71, 0xee, 0x48, 0x3a, 0x18, 0x8d, 0x08
]);
pub const SPEC_d60310225dfe: BindingSpec = BindingSpec::new(
  ID_d60310225dfe,
  BindingKind::Virtual,
  ABI_d60310225dfe,
  super::layouts_017::Layout_239933c94264
);
impl Binding for Binding_d60310225dfe {
  const SPEC: BindingSpec = SPEC_d60310225dfe;
}

pub struct Binding_07c96d8cd7a3;
pub const ID_07c96d8cd7a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "RecipeSearchContext",
  "GetIsComplete",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext.GetIsComplete~System.Boolean"
);
pub const ABI_07c96d8cd7a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0x59, 0x90, 0x98, 0x8e, 0x9d, 0xf6, 0x19, 0x2a, 0x4a, 0xf1, 0xba, 0xb4, 0x2f, 0xf5, 0xfc, 0x93, 0xb8, 0xb7,
  0x84, 0x6d, 0x28, 0xfa, 0xd6, 0xc6, 0x35, 0xb1, 0xff, 0xf7, 0xe6, 0x35, 0xea
]);
pub const SPEC_07c96d8cd7a3: BindingSpec = BindingSpec::new(
  ID_07c96d8cd7a3,
  BindingKind::Virtual,
  ABI_07c96d8cd7a3,
  super::layouts_017::Layout_239933c94264
);
impl Binding for Binding_07c96d8cd7a3 {
  const SPEC: BindingSpec = SPEC_07c96d8cd7a3;
}

pub struct Binding_1e835d7a78b6;
pub const ID_1e835d7a78b6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "RecipeSearchContext",
  "Iterate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.RecipeSearchContext.Iterate"
);
pub const ABI_1e835d7a78b6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0xb0, 0xe3, 0xb6, 0xb7, 0x2f, 0x6d, 0x4a, 0xe5, 0x16, 0x64, 0x1a, 0xa7, 0x8c, 0x56, 0xf8, 0xd3, 0xbc, 0xa5,
  0xee, 0x6a, 0x1a, 0x69, 0x70, 0x0f, 0x89, 0x6d, 0xc5, 0xf4, 0xdf, 0x26, 0xa3
]);
pub const SPEC_1e835d7a78b6: BindingSpec = BindingSpec::new(
  ID_1e835d7a78b6,
  BindingKind::Virtual,
  ABI_1e835d7a78b6,
  super::layouts_017::Layout_239933c94264
);
impl Binding for Binding_1e835d7a78b6 {
  const SPEC: BindingSpec = SPEC_1e835d7a78b6;
}

pub struct Binding_e4b127940dc8;
pub const ID_e4b127940dc8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "TofuListData",
  "RenameItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.TofuListData.RenameItem(System.Int32,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_e4b127940dc8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfd, 0x82, 0xe9, 0x5a, 0x33, 0xf3, 0x75, 0x55, 0x97, 0x07, 0x31, 0x96, 0x29, 0x1d, 0xe9, 0x47, 0x05, 0x45, 0x7b,
  0x7e, 0x31, 0x35, 0x93, 0x9b, 0xb8, 0x00, 0x50, 0x05, 0xba, 0x0b, 0xc7, 0x2e
]);
pub const SPEC_e4b127940dc8: BindingSpec = BindingSpec::new(
  ID_e4b127940dc8,
  BindingKind::Direct,
  ABI_e4b127940dc8,
  super::layouts_017::Layout_1105eb4819b8
);
impl Binding for Binding_e4b127940dc8 {
  const SPEC: BindingSpec = SPEC_e4b127940dc8;
}

pub struct Binding_5d4f2c73583c;
pub const ID_5d4f2c73583c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "TofuListData",
  "ReviewSelectedBoard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.TofuListData.ReviewSelectedBoard"
);
pub const ABI_5d4f2c73583c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf2, 0x63, 0xaf, 0x57, 0x62, 0x59, 0xe7, 0x68, 0x69, 0x2a, 0x98, 0xd6, 0xa5, 0x76, 0x4f, 0xb7, 0x27, 0xef, 0x29,
  0x89, 0xee, 0xa6, 0x43, 0xdf, 0xa5, 0x6b, 0x46, 0xf7, 0x9f, 0x59, 0x86, 0x26
]);
pub const SPEC_5d4f2c73583c: BindingSpec = BindingSpec::new(
  ID_5d4f2c73583c,
  BindingKind::Direct,
  ABI_5d4f2c73583c,
  super::layouts_017::Layout_1105eb4819b8
);
impl Binding for Binding_5d4f2c73583c {
  const SPEC: BindingSpec = SPEC_5d4f2c73583c;
}

pub struct Binding_6df91f37f347;
pub const ID_6df91f37f347: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "TofuListData",
  "SwapBoards",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.TofuListData.SwapBoards(System.Int32,System.Int32)"
);
pub const ABI_6df91f37f347: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0xe6, 0xc3, 0x97, 0x3f, 0xbb, 0x44, 0xbd, 0x54, 0x79, 0x6c, 0x08, 0x31, 0x38, 0xf0, 0xf3, 0x9f, 0x01, 0x12,
  0x48, 0x11, 0x0f, 0xc5, 0x15, 0x41, 0x22, 0x1b, 0x48, 0xec, 0x53, 0x68, 0x19
]);
pub const SPEC_6df91f37f347: BindingSpec = BindingSpec::new(
  ID_6df91f37f347,
  BindingKind::Direct,
  ABI_6df91f37f347,
  super::layouts_017::Layout_1105eb4819b8
);
impl Binding for Binding_6df91f37f347 {
  const SPEC: BindingSpec = SPEC_6df91f37f347;
}

pub struct Binding_d894592da196;
pub const ID_d894592da196: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "TofuListData",
  "SwapFolders",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.TofuListData.SwapFolders(System.Int32,System.Int32)"
);
pub const ABI_d894592da196: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x93, 0x84, 0xf6, 0xc6, 0xf8, 0x05, 0x6a, 0x70, 0xc4, 0xbd, 0x23, 0x72, 0x11, 0x0a, 0x00, 0x47, 0xe4, 0x44, 0x02,
  0xb9, 0x0d, 0xea, 0xec, 0x80, 0x95, 0x0d, 0x33, 0xdb, 0x3c, 0x43, 0x3a, 0x42
]);
pub const SPEC_d894592da196: BindingSpec = BindingSpec::new(
  ID_d894592da196,
  BindingKind::Direct,
  ABI_d894592da196,
  super::layouts_017::Layout_1105eb4819b8
);
impl Binding for Binding_d894592da196 {
  const SPEC: BindingSpec = SPEC_d894592da196;
}

pub struct Binding_734c03d8a107;
pub const ID_734c03d8a107: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "CenterOnPlayer",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.CenterOnPlayer"
);
pub const ABI_734c03d8a107: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0xcf, 0xc4, 0xf9, 0x0c, 0x7b, 0xcb, 0x39, 0xc3, 0x60, 0x9b, 0xa9, 0x5b, 0x0f, 0x79, 0xe0, 0xfe, 0x7d, 0x21,
  0xcb, 0xf8, 0x7b, 0xf2, 0x5e, 0x5b, 0x3d, 0x9d, 0x10, 0x1e, 0x27, 0x6b, 0xaa
]);
pub const SPEC_734c03d8a107: BindingSpec = BindingSpec::new(
  ID_734c03d8a107,
  BindingKind::Direct,
  ABI_734c03d8a107,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_734c03d8a107 {
  const SPEC: BindingSpec = SPEC_734c03d8a107;
}

pub struct Binding_2375e776eb3a;
pub const ID_2375e776eb3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "ClampPosition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.ClampPosition~System.Boolean"
);
pub const ABI_2375e776eb3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6b, 0x36, 0x6d, 0x3b, 0x60, 0xac, 0xb4, 0xac, 0x79, 0x2a, 0x2b, 0xb6, 0xf0, 0xc6, 0x51, 0x5b, 0xfa, 0x85, 0x33,
  0x5c, 0x40, 0x2c, 0x53, 0xe6, 0x01, 0xf6, 0xb4, 0x8f, 0x46, 0xef, 0x77, 0xc6
]);
pub const SPEC_2375e776eb3a: BindingSpec = BindingSpec::new(
  ID_2375e776eb3a,
  BindingKind::Direct,
  ABI_2375e776eb3a,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_2375e776eb3a {
  const SPEC: BindingSpec = SPEC_2375e776eb3a;
}

pub struct Binding_b56a482e50b9;
pub const ID_b56a482e50b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "CreateMarkerArray",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.CreateMarkerArray(System.UInt32)"
);
pub const ABI_b56a482e50b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x80, 0x06, 0x1d, 0x47, 0xfb, 0x11, 0x43, 0xce, 0x8a, 0x0f, 0xe1, 0xf4, 0xc0, 0x6c, 0x8e, 0xcc, 0x6c, 0x6e, 0x75,
  0x59, 0xf0, 0x5b, 0x4b, 0x75, 0xe2, 0x9e, 0xe3, 0xea, 0xd3, 0x7c, 0xce, 0x3a
]);
pub const SPEC_b56a482e50b9: BindingSpec = BindingSpec::new(
  ID_b56a482e50b9,
  BindingKind::Direct,
  ABI_b56a482e50b9,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_b56a482e50b9 {
  const SPEC: BindingSpec = SPEC_b56a482e50b9;
}

pub struct Binding_c4d308fdf55d;
pub const ID_c4d308fdf55d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "GetMarker",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.GetMarker(System.UInt32)~FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.AreaMapMarker*"
);
pub const ABI_c4d308fdf55d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xaa, 0xf6, 0x39, 0x13, 0xb0, 0xfc, 0xf7, 0x44, 0x3d, 0x85, 0xc9, 0xef, 0x55, 0x0a, 0x9f, 0x02, 0x2c, 0xd3, 0xb2,
  0x72, 0xc6, 0xa3, 0x02, 0x52, 0x42, 0x14, 0x76, 0x13, 0xa7, 0x6a, 0x11, 0x31
]);
pub const SPEC_c4d308fdf55d: BindingSpec = BindingSpec::new(
  ID_c4d308fdf55d,
  BindingKind::Direct,
  ABI_c4d308fdf55d,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_c4d308fdf55d {
  const SPEC: BindingSpec = SPEC_c4d308fdf55d;
}

pub struct Binding_0bc26d98bd4a;
pub const ID_0bc26d98bd4a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "GetMarkerNodeContainer",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.GetMarkerNodeContainer(System.UInt32)~FFXIVClientStructs.FFXIV.Component.GUI.MapMarkerNodeContainer*"
);
pub const ABI_0bc26d98bd4a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x9d, 0x82, 0x86, 0x14, 0x3f, 0x8d, 0xf5, 0xd7, 0x8b, 0x2e, 0xbf, 0xaf, 0x87, 0x21, 0x69, 0x14, 0x00, 0x28,
  0x63, 0xbb, 0x9e, 0x47, 0x56, 0x38, 0x16, 0xfa, 0xbe, 0x32, 0x98, 0x9e, 0x0a
]);
pub const SPEC_0bc26d98bd4a: BindingSpec = BindingSpec::new(
  ID_0bc26d98bd4a,
  BindingKind::Direct,
  ABI_0bc26d98bd4a,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_0bc26d98bd4a {
  const SPEC: BindingSpec = SPEC_0bc26d98bd4a;
}

pub struct Binding_5efaad918787;
pub const ID_5efaad918787: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "HandleDragPosition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.HandleDragPosition(System.Single,System.Single)"
);
pub const ABI_5efaad918787: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xed, 0x25, 0xa1, 0xe5, 0x31, 0xb5, 0x5c, 0x9f, 0xba, 0x62, 0xd1, 0x56, 0xc0, 0xdf, 0x58, 0x75, 0x64, 0x78, 0x70,
  0x25, 0x01, 0xae, 0x05, 0x57, 0x88, 0x5a, 0xe0, 0x16, 0x94, 0x20, 0x95, 0xc8
]);
pub const SPEC_5efaad918787: BindingSpec = BindingSpec::new(
  ID_5efaad918787,
  BindingKind::Direct,
  ABI_5efaad918787,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_5efaad918787 {
  const SPEC: BindingSpec = SPEC_5efaad918787;
}

pub struct Binding_7536cef6cc97;
pub const ID_7536cef6cc97: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "SetComponentMap",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.SetComponentMap(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap*)"
);
pub const ABI_7536cef6cc97: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0x5f, 0x42, 0x50, 0xbd, 0xe1, 0x59, 0x93, 0xe9, 0x13, 0xfb, 0x9c, 0xb9, 0x87, 0xbb, 0x70, 0x98, 0xf8, 0x88,
  0x66, 0xaa, 0x28, 0x4f, 0xe2, 0x68, 0x70, 0xfd, 0x7a, 0x2a, 0x95, 0x0f, 0xf9
]);
pub const SPEC_7536cef6cc97: BindingSpec = BindingSpec::new(
  ID_7536cef6cc97,
  BindingKind::Direct,
  ABI_7536cef6cc97,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_7536cef6cc97 {
  const SPEC: BindingSpec = SPEC_7536cef6cc97;
}

pub struct Binding_717844c60cf3;
pub const ID_717844c60cf3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "SetMarkerRadiusScale",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.SetMarkerRadiusScale(System.Single)~System.Boolean"
);
pub const ABI_717844c60cf3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x51, 0x39, 0x94, 0xd6, 0x80, 0x88, 0xc2, 0x8b, 0x8e, 0x59, 0x91, 0x1f, 0x12, 0x7a, 0x73, 0x74, 0x41, 0x7c, 0x17,
  0x5d, 0xf7, 0xb7, 0x08, 0x8c, 0x6c, 0xa1, 0x79, 0x06, 0xb2, 0xe9, 0xe6, 0x72
]);
pub const SPEC_717844c60cf3: BindingSpec = BindingSpec::new(
  ID_717844c60cf3,
  BindingKind::Direct,
  ABI_717844c60cf3,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_717844c60cf3 {
  const SPEC: BindingSpec = SPEC_717844c60cf3;
}

pub struct Binding_fd8b8e760b2f;
pub const ID_fd8b8e760b2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI",
  "Atk2DAreaMap",
  "SetPosition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Atk2DAreaMap.SetPosition(System.Single,System.Single)"
);
pub const ABI_fd8b8e760b2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0x68, 0x26, 0x19, 0xdf, 0xd7, 0xda, 0xc5, 0x04, 0xee, 0x9f, 0x15, 0xe8, 0xa9, 0xdf, 0xed, 0x2d, 0x7e, 0x7b,
  0xb1, 0xa2, 0xa8, 0x78, 0x01, 0x4b, 0x2a, 0xa9, 0x45, 0x18, 0x0f, 0x56, 0xaf
]);
pub const SPEC_fd8b8e760b2f: BindingSpec = BindingSpec::new(
  ID_fd8b8e760b2f,
  BindingKind::Direct,
  ABI_fd8b8e760b2f,
  super::layouts_017::Layout_ab188b371e4e
);
impl Binding for Binding_fd8b8e760b2f {
  const SPEC: BindingSpec = SPEC_fd8b8e760b2f;
}

pub struct Binding_2f9a64cb795c;
pub const ID_2f9a64cb795c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoModule",
  "GetLocalContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoModule.GetLocalContentId~System.UInt64"
);
pub const ABI_2f9a64cb795c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0xc0, 0x49, 0xe4, 0x37, 0xcd, 0x0c, 0x73, 0x3b, 0xdc, 0xea, 0x30, 0x45, 0x6b, 0x7b, 0xea, 0x3a, 0xa7, 0xdf,
  0x1b, 0x3d, 0x32, 0xb9, 0x19, 0x78, 0x9c, 0x6f, 0xa3, 0xd0, 0x9b, 0xb4, 0xd1
]);
pub const SPEC_2f9a64cb795c: BindingSpec = BindingSpec::new(
  ID_2f9a64cb795c,
  BindingKind::Direct,
  ABI_2f9a64cb795c,
  super::layouts_017::Layout_eb5d52e62524
);
impl Binding for Binding_2f9a64cb795c {
  const SPEC: BindingSpec = SPEC_2f9a64cb795c;
}

pub struct Binding_5856d2ac940b;
pub const ID_5856d2ac940b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoModule",
  "IsInCrossWorldDuty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoModule.IsInCrossWorldDuty~System.Boolean"
);
pub const ABI_5856d2ac940b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x88, 0xab, 0xc1, 0xfe, 0x96, 0xf1, 0x36, 0xd0, 0x74, 0x8e, 0xa2, 0x58, 0x80, 0x90, 0xe9, 0xca, 0xb2, 0x4a, 0x70,
  0xb9, 0x3f, 0xdb, 0x63, 0xfa, 0xa8, 0x25, 0x27, 0x6d, 0xad, 0x87, 0x31, 0x86
]);
pub const SPEC_5856d2ac940b: BindingSpec = BindingSpec::new(
  ID_5856d2ac940b,
  BindingKind::Direct,
  ABI_5856d2ac940b,
  super::layouts_017::Layout_eb5d52e62524
);
impl Binding for Binding_5856d2ac940b {
  const SPEC: BindingSpec = SPEC_5856d2ac940b;
}

pub struct Binding_b2e7d13fc609;
pub const ID_b2e7d13fc609: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoModule",
  "IsOnlineStatusSet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoModule.IsOnlineStatusSet(System.Byte)~System.Boolean"
);
pub const ABI_b2e7d13fc609: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x0d, 0x30, 0xaa, 0xe9, 0xbe, 0xc8, 0x9f, 0xf3, 0x59, 0x67, 0x0c, 0xd4, 0x53, 0x6d, 0x5f, 0x0f, 0x5c, 0x59,
  0xf5, 0x94, 0x12, 0x9b, 0xf2, 0xbd, 0xc6, 0xb2, 0x6e, 0xc9, 0xfd, 0x12, 0x72
]);
pub const SPEC_b2e7d13fc609: BindingSpec = BindingSpec::new(
  ID_b2e7d13fc609,
  BindingKind::Direct,
  ABI_b2e7d13fc609,
  super::layouts_017::Layout_eb5d52e62524
);
impl Binding for Binding_b2e7d13fc609 {
  const SPEC: BindingSpec = SPEC_b2e7d13fc609;
}

pub struct Binding_378bd817ad39;
pub const ID_378bd817ad39: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoModule",
  "SetOnlineStatusFlags",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoModule.SetOnlineStatusFlags(System.UInt64)"
);
pub const ABI_378bd817ad39: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x47, 0x65, 0xab, 0xa7, 0x6d, 0xea, 0x1f, 0xf5, 0xe6, 0x20, 0xee, 0x0c, 0xf4, 0xcd, 0xbf, 0x41, 0x2f, 0xce, 0xe2,
  0xdc, 0xe8, 0x4c, 0x0a, 0xca, 0xc9, 0x7c, 0xc6, 0xb0, 0xb3, 0x91, 0xfd, 0x2c
]);
pub const SPEC_378bd817ad39: BindingSpec = BindingSpec::new(
  ID_378bd817ad39,
  BindingKind::Direct,
  ABI_378bd817ad39,
  super::layouts_017::Layout_eb5d52e62524
);
impl Binding for Binding_378bd817ad39 {
  const SPEC: BindingSpec = SPEC_378bd817ad39;
}

pub struct Binding_35f7f84f3b03;
pub const ID_35f7f84f3b03: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyBlacklist",
  "GetBlockResult",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyBlacklist.GetBlockResult(FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyBlacklist.BlockResult*,System.UInt64,System.UInt64)"
);
pub const ABI_35f7f84f3b03: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x03, 0x3c, 0x18, 0x1e, 0xcd, 0x1d, 0x7a, 0xc1, 0x18, 0xda, 0xfd, 0x25, 0xd8, 0xf1, 0xd3, 0x3b, 0x3b, 0x96, 0x74,
  0x47, 0x5a, 0x40, 0xa1, 0x94, 0x48, 0x5b, 0x77, 0xda, 0x6d, 0x1e, 0x2e, 0x18
]);
pub const SPEC_35f7f84f3b03: BindingSpec = BindingSpec::new(
  ID_35f7f84f3b03,
  BindingKind::Direct,
  ABI_35f7f84f3b03,
  super::layouts_017::Layout_c117b6c994f9
);
impl Binding for Binding_35f7f84f3b03 {
  const SPEC: BindingSpec = SPEC_35f7f84f3b03;
}

pub struct Binding_cd43093873cb;
pub const ID_cd43093873cb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCommonList",
  "ApplyFilters",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.ApplyFilters"
);
pub const ABI_cd43093873cb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x92, 0xe8, 0x79, 0xd1, 0x3d, 0xd5, 0xc0, 0xe8, 0x99, 0x7c, 0x95, 0xc9, 0xfc, 0xdc, 0xfb, 0xf8, 0x91, 0x8b,
  0x27, 0xea, 0xe7, 0xd1, 0xc3, 0xc6, 0x92, 0x47, 0xb2, 0xc6, 0xbe, 0x05, 0xde
]);
pub const SPEC_cd43093873cb: BindingSpec = BindingSpec::new(
  ID_cd43093873cb,
  BindingKind::Direct,
  ABI_cd43093873cb,
  super::layouts_017::Layout_2090a766ce50
);
impl Binding for Binding_cd43093873cb {
  const SPEC: BindingSpec = SPEC_cd43093873cb;
}

pub struct Binding_111247739f1a;
pub const ID_111247739f1a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCommonList",
  "ClearData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.ClearData"
);
pub const ABI_111247739f1a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x0b, 0x33, 0x39, 0x11, 0x2c, 0x11, 0x01, 0x98, 0x94, 0x98, 0x73, 0x68, 0x13, 0x95, 0x13, 0x11, 0xac, 0xb1,
  0xa3, 0x1d, 0xa2, 0xb8, 0xff, 0x5f, 0x72, 0x27, 0xca, 0x64, 0x60, 0x43, 0xc4
]);
pub const SPEC_111247739f1a: BindingSpec = BindingSpec::new(
  ID_111247739f1a,
  BindingKind::Virtual,
  ABI_111247739f1a,
  super::layouts_017::Layout_2090a766ce50
);
impl Binding for Binding_111247739f1a {
  const SPEC: BindingSpec = SPEC_111247739f1a;
}

pub struct Binding_aa5afd7d837a;
pub const ID_aa5afd7d837a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCommonList",
  "GetContentIdForEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.GetContentIdForEntry(System.UInt32)~System.UInt64"
);
pub const ABI_aa5afd7d837a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0x90, 0xa3, 0x52, 0xce, 0x0a, 0xbd, 0xd2, 0xf1, 0xe5, 0xb1, 0x98, 0xd9, 0xde, 0x4a, 0x63, 0xef, 0x57, 0xa5,
  0x5e, 0xc1, 0x6d, 0x7a, 0xe5, 0xbd, 0x3b, 0xc0, 0xe4, 0xac, 0xa0, 0x22, 0x1c
]);
pub const SPEC_aa5afd7d837a: BindingSpec = BindingSpec::new(
  ID_aa5afd7d837a,
  BindingKind::Direct,
  ABI_aa5afd7d837a,
  super::layouts_017::Layout_2090a766ce50
);
impl Binding for Binding_aa5afd7d837a {
  const SPEC: BindingSpec = SPEC_aa5afd7d837a;
}

pub struct Binding_335901dd15ba;
pub const ID_335901dd15ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCommonList",
  "GetEntry",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.GetEntry(System.UInt32)~FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.CharacterData*"
);
pub const ABI_335901dd15ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa8, 0x79, 0x50, 0xb5, 0xed, 0xb4, 0x3b, 0x80, 0xe3, 0xf7, 0xd3, 0xe6, 0x33, 0xe1, 0xd9, 0xa8, 0x4c, 0xb3, 0xd3,
  0x42, 0xa6, 0x1c, 0x50, 0x1f, 0x64, 0xbb, 0x1e, 0x53, 0xfc, 0xfa, 0x9d, 0x78
]);
pub const SPEC_335901dd15ba: BindingSpec = BindingSpec::new(
  ID_335901dd15ba,
  BindingKind::Direct,
  ABI_335901dd15ba,
  super::layouts_017::Layout_2090a766ce50
);
impl Binding for Binding_335901dd15ba {
  const SPEC: BindingSpec = SPEC_335901dd15ba;
}

pub struct Binding_ae95fddf2c14;
pub const ID_ae95fddf2c14: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCommonList",
  "GetEntryByContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.GetEntryByContentId(System.UInt64,System.UInt32,System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCommonList.CharacterData*"
);
pub const ABI_ae95fddf2c14: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(64),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x99, 0x36, 0x17, 0x7c, 0x0e, 0x85, 0x41, 0xd1, 0x7a, 0xc4, 0xe2, 0x4a, 0x1c, 0x12, 0xf5, 0x08, 0x12, 0x60,
  0xc9, 0x30, 0x5b, 0x64, 0x33, 0x00, 0xaf, 0xad, 0xd9, 0xa3, 0xfb, 0xf6, 0xcf
]);
pub const SPEC_ae95fddf2c14: BindingSpec = BindingSpec::new(
  ID_ae95fddf2c14,
  BindingKind::Direct,
  ABI_ae95fddf2c14,
  super::layouts_017::Layout_2090a766ce50
);
impl Binding for Binding_ae95fddf2c14 {
  const SPEC: BindingSpec = SPEC_ae95fddf2c14;
}

pub struct Binding_103725979fd2;
pub const ID_103725979fd2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetGroupIndex",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetGroupIndex(System.Byte)~System.Byte"
);
pub const ABI_103725979fd2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x9b, 0x10, 0x64, 0x2c, 0xb8, 0xf4, 0x40, 0x78, 0x77, 0x35, 0xec, 0x1c, 0x34, 0xfb, 0x48, 0x9a, 0x79, 0x14,
  0xda, 0x32, 0xbb, 0xf2, 0x3e, 0x4b, 0x53, 0xed, 0x2a, 0x18, 0x27, 0xa3, 0x92
]);
pub const SPEC_103725979fd2: BindingSpec = BindingSpec::new(
  ID_103725979fd2,
  BindingKind::Direct,
  ABI_103725979fd2,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_103725979fd2 {
  const SPEC: BindingSpec = SPEC_103725979fd2;
}

pub struct Binding_54327f0c43e1;
pub const ID_54327f0c43e1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetGroupMember",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetGroupMember(System.UInt32,System.Int32)~FFXIVClientStructs.FFXIV.Client.UI.Info.CrossRealmMember*"
);
pub const ABI_54327f0c43e1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x97, 0xaa, 0x00, 0x7b, 0x38, 0x45, 0xa4, 0x1c, 0xb3, 0x40, 0xfe, 0x29, 0xb2, 0x55, 0x61, 0x7e, 0xc0, 0x92,
  0xe8, 0x6b, 0x9a, 0x84, 0x98, 0x94, 0x6b, 0x5d, 0xae, 0x42, 0x48, 0xef, 0x15
]);
pub const SPEC_54327f0c43e1: BindingSpec = BindingSpec::new(
  ID_54327f0c43e1,
  BindingKind::Direct,
  ABI_54327f0c43e1,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_54327f0c43e1 {
  const SPEC: BindingSpec = SPEC_54327f0c43e1;
}

pub struct Binding_769bdea8fe47;
pub const ID_769bdea8fe47: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetGroupMemberCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetGroupMemberCount(System.Int32)~System.Byte"
);
pub const ABI_769bdea8fe47: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x05, 0x26, 0x21, 0x57, 0x09, 0x90, 0x93, 0xd8, 0xb5, 0x02, 0x61, 0x08, 0xa0, 0x9c, 0x64, 0xbf, 0xa8, 0x9f,
  0x04, 0xbe, 0x92, 0x50, 0x93, 0x4a, 0x73, 0x79, 0x24, 0xfb, 0xc8, 0x25, 0xa6
]);
pub const SPEC_769bdea8fe47: BindingSpec = BindingSpec::new(
  ID_769bdea8fe47,
  BindingKind::Direct,
  ABI_769bdea8fe47,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_769bdea8fe47 {
  const SPEC: BindingSpec = SPEC_769bdea8fe47;
}

pub struct Binding_d998f3c99179;
pub const ID_d998f3c99179: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetMemberByContentId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetMemberByContentId(System.UInt64)~FFXIVClientStructs.FFXIV.Client.UI.Info.CrossRealmMember*"
);
pub const ABI_d998f3c99179: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb3, 0xcc, 0xf4, 0xcd, 0x3f, 0xb8, 0xad, 0x7e, 0x78, 0x80, 0xf1, 0x19, 0x53, 0xe5, 0xe2, 0x81, 0xbb, 0xb8, 0x3f,
  0xfc, 0x89, 0xe7, 0x31, 0x7b, 0xa2, 0x36, 0xbc, 0x55, 0xad, 0xb3, 0x7c, 0xf6
]);
pub const SPEC_d998f3c99179: BindingSpec = BindingSpec::new(
  ID_d998f3c99179,
  BindingKind::Direct,
  ABI_d998f3c99179,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_d998f3c99179 {
  const SPEC: BindingSpec = SPEC_d998f3c99179;
}

pub struct Binding_116e945e6c1d;
pub const ID_116e945e6c1d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetMemberByEntityId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetMemberByEntityId(System.UInt32)~FFXIVClientStructs.FFXIV.Client.UI.Info.CrossRealmMember*"
);
pub const ABI_116e945e6c1d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5d, 0x6b, 0x8c, 0xdc, 0x34, 0x19, 0x0b, 0x6b, 0x02, 0x01, 0x89, 0x6a, 0xd7, 0x7f, 0xaa, 0x72, 0xdb, 0xc8, 0x3b,
  0x39, 0x9f, 0x53, 0xb5, 0xb5, 0x16, 0xbd, 0xed, 0x92, 0xc1, 0xc7, 0xaf, 0xc0
]);
pub const SPEC_116e945e6c1d: BindingSpec = BindingSpec::new(
  ID_116e945e6c1d,
  BindingKind::Direct,
  ABI_116e945e6c1d,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_116e945e6c1d {
  const SPEC: BindingSpec = SPEC_116e945e6c1d;
}

pub struct Binding_50f9c676df7a;
pub const ID_50f9c676df7a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "GetPartyMemberCount",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.GetPartyMemberCount~System.Byte"
);
pub const ABI_50f9c676df7a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd5, 0x70, 0x64, 0x0d, 0xb7, 0x9e, 0xdb, 0x30, 0xdf, 0xcc, 0xe7, 0xc6, 0x6d, 0xbb, 0x77, 0xe2, 0xa4, 0x77, 0x97,
  0xe0, 0x58, 0xad, 0x6a, 0x6a, 0x5a, 0xaf, 0x44, 0x19, 0x49, 0x00, 0x26, 0x3c
]);
pub const SPEC_50f9c676df7a: BindingSpec = BindingSpec::new(
  ID_50f9c676df7a,
  BindingKind::Direct,
  ABI_50f9c676df7a,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_50f9c676df7a {
  const SPEC: BindingSpec = SPEC_50f9c676df7a;
}

pub struct Binding_9e1d008e788d;
pub const ID_9e1d008e788d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "IsAllianceRaid",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.IsAllianceRaid~System.Boolean"
);
pub const ABI_9e1d008e788d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xde, 0x31, 0x9c, 0x89, 0x9e, 0xb8, 0x6a, 0x1b, 0xb0, 0xbe, 0xeb, 0x38, 0x70, 0x57, 0x6d, 0xdd, 0x5c, 0xa3, 0xc4,
  0x36, 0x06, 0x70, 0xde, 0xba, 0xb5, 0x76, 0x04, 0xdd, 0x11, 0xc4, 0x61, 0x18
]);
pub const SPEC_9e1d008e788d: BindingSpec = BindingSpec::new(
  ID_9e1d008e788d,
  BindingKind::Direct,
  ABI_9e1d008e788d,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_9e1d008e788d {
  const SPEC: BindingSpec = SPEC_9e1d008e788d;
}

pub struct Binding_66dbdc9d889f;
pub const ID_66dbdc9d889f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "IsContentIdInParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.IsContentIdInParty(System.UInt64)~System.Boolean"
);
pub const ABI_66dbdc9d889f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x2f, 0x9b, 0xb7, 0x06, 0xb3, 0xe7, 0x37, 0x80, 0xde, 0xc4, 0x41, 0xdc, 0xf7, 0x07, 0x28, 0x94, 0x5d, 0x83,
  0x00, 0xb9, 0x76, 0xb3, 0xdf, 0xc3, 0x93, 0x05, 0x86, 0x7e, 0x37, 0xb5, 0xbf
]);
pub const SPEC_66dbdc9d889f: BindingSpec = BindingSpec::new(
  ID_66dbdc9d889f,
  BindingKind::Direct,
  ABI_66dbdc9d889f,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_66dbdc9d889f {
  const SPEC: BindingSpec = SPEC_66dbdc9d889f;
}

pub struct Binding_7978c74c5472;
pub const ID_7978c74c5472: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "IsCrossRealmParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.IsCrossRealmParty~System.Boolean"
);
pub const ABI_7978c74c5472: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe4, 0xc1, 0x4a, 0x64, 0xc0, 0xcf, 0xaf, 0xec, 0x82, 0x9e, 0x39, 0xf0, 0x42, 0x80, 0x20, 0x3e, 0xac, 0xd3, 0x33,
  0x4c, 0xac, 0x31, 0x41, 0x07, 0x5e, 0x41, 0xc8, 0x82, 0x9f, 0x6b, 0x50, 0xc2
]);
pub const SPEC_7978c74c5472: BindingSpec = BindingSpec::new(
  ID_7978c74c5472,
  BindingKind::Direct,
  ABI_7978c74c5472,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_7978c74c5472 {
  const SPEC: BindingSpec = SPEC_7978c74c5472;
}

pub struct Binding_2c332682db06;
pub const ID_2c332682db06: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "IsLocalPlayerInParty",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.IsLocalPlayerInParty~System.Boolean"
);
pub const ABI_2c332682db06: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x27, 0x15, 0x24, 0x8a, 0x11, 0x79, 0x10, 0xd5, 0x40, 0x79, 0xd7, 0x21, 0x20, 0xc2, 0x11, 0xb6, 0x9b, 0x3c, 0x55,
  0x42, 0xb4, 0x66, 0xc3, 0x10, 0x36, 0x27, 0x59, 0x86, 0x28, 0x7b, 0x58, 0x2b
]);
pub const SPEC_2c332682db06: BindingSpec = BindingSpec::new(
  ID_2c332682db06,
  BindingKind::Direct,
  ABI_2c332682db06,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_2c332682db06 {
  const SPEC: BindingSpec = SPEC_2c332682db06;
}

pub struct Binding_1ab2dc6391f8;
pub const ID_1ab2dc6391f8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "IsLocalPlayerPartyLeader",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.IsLocalPlayerPartyLeader~System.Boolean"
);
pub const ABI_1ab2dc6391f8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x82, 0x50, 0x09, 0xe1, 0x2b, 0x2b, 0xff, 0x98, 0x45, 0x04, 0xf3, 0xab, 0x65, 0x33, 0x53, 0x11, 0xdc, 0xeb, 0xb6,
  0xdc, 0x2d, 0x8d, 0xcd, 0xa8, 0x5e, 0xb2, 0x67, 0x8b, 0x7a, 0x25, 0xb2, 0xf9
]);
pub const SPEC_1ab2dc6391f8: BindingSpec = BindingSpec::new(
  ID_1ab2dc6391f8,
  BindingKind::Direct,
  ABI_1ab2dc6391f8,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_1ab2dc6391f8 {
  const SPEC: BindingSpec = SPEC_1ab2dc6391f8;
}

pub struct Binding_e61db01e25ae;
pub const ID_e61db01e25ae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossRealm",
  "ReceiveListing",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossRealm.ReceiveListing(FFXIVClientStructs.FFXIV.Client.Game.Network.ServerIpcSegment{FFXIVClientStructs.FFXIV.Client.Game.Network.CrossRealmListingSegmentPacket}*)"
);
pub const ABI_e61db01e25ae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x1a, 0x9b, 0x2c, 0x75, 0x75, 0xf9, 0x6e, 0x5e, 0x0e, 0x74, 0x90, 0x42, 0x14, 0xba, 0x2a, 0xe2, 0xe1, 0xaa,
  0x4b, 0xd1, 0x5b, 0x82, 0xfe, 0x9f, 0x1d, 0xef, 0x31, 0x33, 0x37, 0x15, 0x10
]);
pub const SPEC_e61db01e25ae: BindingSpec = BindingSpec::new(
  ID_e61db01e25ae,
  BindingKind::Direct,
  ABI_e61db01e25ae,
  super::layouts_017::Layout_a06c7d26502c
);
impl Binding for Binding_e61db01e25ae {
  const SPEC: BindingSpec = SPEC_e61db01e25ae;
}

pub struct Binding_7a2cddd6a3de;
pub const ID_7a2cddd6a3de: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyCrossWorldLinkshell",
  "GetCrossworldLinkshellName",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyCrossWorldLinkshell.GetCrossworldLinkshellName(System.UInt32)~FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*"
);
pub const ABI_7a2cddd6a3de: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0x71, 0x2b, 0xac, 0xeb, 0x0c, 0x2c, 0x82, 0xf2, 0x34, 0x5d, 0xf9, 0x45, 0x60, 0x4f, 0xf6, 0x5d, 0x84, 0x7c,
  0xff, 0x1b, 0x8b, 0xe3, 0x0a, 0x83, 0x0a, 0x54, 0x83, 0x06, 0x30, 0x31, 0xb9
]);
pub const SPEC_7a2cddd6a3de: BindingSpec = BindingSpec::new(
  ID_7a2cddd6a3de,
  BindingKind::Direct,
  ABI_7a2cddd6a3de,
  super::layouts_017::Layout_b60155879b8b
);
impl Binding for Binding_7a2cddd6a3de {
  const SPEC: BindingSpec = SPEC_7a2cddd6a3de;
}

pub struct Binding_7c5ee3ce14c0;
pub const ID_7c5ee3ce14c0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyDetail",
  "RefreshOnlineStatus",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.RefreshOnlineStatus"
);
pub const ABI_7c5ee3ce14c0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xee, 0x10, 0x40, 0x2a, 0xb7, 0x65, 0x2b, 0x8b, 0x73, 0x3d, 0x59, 0x8a, 0x29, 0xe6, 0x50, 0x54, 0x6d, 0xe0,
  0x1b, 0x75, 0x15, 0xde, 0xac, 0x0f, 0xf4, 0xca, 0xea, 0x78, 0xfb, 0x18, 0xea
]);
pub const SPEC_7c5ee3ce14c0: BindingSpec = BindingSpec::new(
  ID_7c5ee3ce14c0,
  BindingKind::Direct,
  ABI_7c5ee3ce14c0,
  super::layouts_017::Layout_96f6f73b7e33
);
impl Binding for Binding_7c5ee3ce14c0 {
  const SPEC: BindingSpec = SPEC_7c5ee3ce14c0;
}

pub struct Binding_393f9c539523;
pub const ID_393f9c539523: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyDetail",
  "SendOnlineStatusUpdate",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.SendOnlineStatusUpdate(System.UInt32)"
);
pub const ABI_393f9c539523: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0xa8, 0x01, 0x0b, 0x7d, 0xd0, 0x8b, 0xdd, 0x28, 0xe8, 0x8a, 0x57, 0xd5, 0x68, 0x61, 0x44, 0xb0, 0x90, 0xe7,
  0x42, 0xe1, 0x51, 0x55, 0xec, 0x6e, 0x37, 0xac, 0x9f, 0xb0, 0x88, 0xb7, 0x9e
]);
pub const SPEC_393f9c539523: BindingSpec = BindingSpec::new(
  ID_393f9c539523,
  BindingKind::Direct,
  ABI_393f9c539523,
  super::layouts_017::Layout_96f6f73b7e33
);
impl Binding for Binding_393f9c539523 {
  const SPEC: BindingSpec = SPEC_393f9c539523;
}

pub struct Binding_e6e84cee59bf;
pub const ID_e6e84cee59bf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyDetail",
  "SendUpdateData",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.SendUpdateData(FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.DetailUpdateData*)"
);
pub const ABI_e6e84cee59bf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0x56, 0xad, 0x9d, 0x51, 0x5a, 0x66, 0xb6, 0x9d, 0x80, 0x67, 0x2b, 0xc1, 0xa4, 0x78, 0xf0, 0xf5, 0x39, 0x51,
  0xf0, 0x64, 0xf1, 0x07, 0xa2, 0xd6, 0x9a, 0x4d, 0x94, 0xae, 0xfb, 0x02, 0xe4
]);
pub const SPEC_e6e84cee59bf: BindingSpec = BindingSpec::new(
  ID_e6e84cee59bf,
  BindingKind::Direct,
  ABI_e6e84cee59bf,
  super::layouts_017::Layout_96f6f73b7e33
);
impl Binding for Binding_e6e84cee59bf {
  const SPEC: BindingSpec = SPEC_e6e84cee59bf;
}

pub struct Binding_99311c619e07;
pub const ID_99311c619e07: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyDetail",
  "SetUpdateClassJobId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.SetUpdateClassJobId(System.Byte)"
);
pub const ABI_99311c619e07: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4e, 0x7d, 0x69, 0x68, 0xda, 0x71, 0x33, 0xa7, 0x2e, 0xa1, 0x70, 0xe3, 0xd9, 0x75, 0x3f, 0xf4, 0xac, 0xf6, 0xf8,
  0x84, 0x36, 0x3e, 0xa2, 0xdd, 0x60, 0x38, 0x8e, 0xad, 0x57, 0x5d, 0x91, 0x6a
]);
pub const SPEC_99311c619e07: BindingSpec = BindingSpec::new(
  ID_99311c619e07,
  BindingKind::Direct,
  ABI_99311c619e07,
  super::layouts_017::Layout_96f6f73b7e33
);
impl Binding for Binding_99311c619e07 {
  const SPEC: BindingSpec = SPEC_99311c619e07;
}

pub struct Binding_bea0d1331b2f;
pub const ID_bea0d1331b2f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyDetail",
  "SetUpdateLookingForPartyClassJobIdMask",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyDetail.SetUpdateLookingForPartyClassJobIdMask(System.UInt64)"
);
pub const ABI_bea0d1331b2f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf8, 0x82, 0x1e, 0xe9, 0xbc, 0xad, 0x36, 0xf4, 0x54, 0xbd, 0x55, 0x78, 0xa7, 0x5a, 0x27, 0xf3, 0xbb, 0xdb, 0xb3,
  0x88, 0xc9, 0x66, 0xa5, 0x05, 0xc1, 0x00, 0x46, 0xbb, 0xee, 0xc9, 0x98, 0x97
]);
pub const SPEC_bea0d1331b2f: BindingSpec = BindingSpec::new(
  ID_bea0d1331b2f,
  BindingKind::Direct,
  ABI_bea0d1331b2f,
  super::layouts_017::Layout_96f6f73b7e33
);
impl Binding for Binding_bea0d1331b2f {
  const SPEC: BindingSpec = SPEC_bea0d1331b2f;
}

pub struct Binding_4e8d681ad991;
pub const ID_4e8d681ad991: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Info",
  "InfoProxyFreeCompany",
  "RequestDataForCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Info.InfoProxyFreeCompany.RequestDataForCharacter(System.UInt32)"
);
pub const ABI_4e8d681ad991: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0x65, 0xc1, 0x14, 0x8a, 0xa0, 0xc6, 0x19, 0xbe, 0xd7, 0x78, 0x4e, 0xe9, 0x46, 0x55, 0xe7, 0x12, 0x6b, 0x08,
  0xc2, 0xa8, 0xc6, 0xe1, 0x59, 0xc8, 0xc5, 0xc1, 0xa5, 0xb2, 0x1c, 0x35, 0xda
]);
pub const SPEC_4e8d681ad991: BindingSpec = BindingSpec::new(
  ID_4e8d681ad991,
  BindingKind::Direct,
  ABI_4e8d681ad991,
  super::layouts_017::Layout_f943c565169a
);
impl Binding for Binding_4e8d681ad991 {
  const SPEC: BindingSpec = SPEC_4e8d681ad991;
}
