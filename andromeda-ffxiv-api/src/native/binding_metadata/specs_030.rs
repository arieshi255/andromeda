#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_1c1d0be0532c;
pub const ID_1c1d0be0532c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentGoldSaucer",
  "RefreshDeckEdit",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGoldSaucer.RefreshDeckEdit~System.Boolean"
);
pub const ABI_1c1d0be0532c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0xfe, 0x88, 0x4a, 0x95, 0xc4, 0xfa, 0x90, 0xbe, 0x8e, 0xbc, 0xaa, 0xee, 0x1d, 0x70, 0x5a, 0xd3, 0xe4, 0xd9,
  0x12, 0xdc, 0xa5, 0x7a, 0xe0, 0x91, 0x2f, 0xbd, 0x5e, 0xf7, 0x67, 0x6f, 0xaa
]);
pub const SPEC_1c1d0be0532c: BindingSpec = BindingSpec::new(
  ID_1c1d0be0532c,
  BindingKind::Direct,
  ABI_1c1d0be0532c,
  super::layouts_014::Layout_a82c6f676183
);
impl Binding for Binding_1c1d0be0532c {
  const SPEC: BindingSpec = SPEC_1c1d0be0532c;
}

pub struct Binding_718da1d2bbb7;
pub const ID_718da1d2bbb7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "IsMainCommandEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.IsMainCommandEnabled(System.UInt32)~System.Boolean"
);
pub const ABI_718da1d2bbb7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x3f, 0x67, 0x68, 0xfd, 0xe5, 0x1c, 0xb4, 0xe6, 0xe2, 0xe9, 0x56, 0xb4, 0xc5, 0x28, 0x09, 0x81, 0xac, 0x40,
  0x50, 0x8b, 0x0a, 0x27, 0x94, 0xe6, 0x6c, 0xf4, 0x56, 0x2f, 0x3e, 0x3e, 0x3d
]);
pub const SPEC_718da1d2bbb7: BindingSpec = BindingSpec::new(
  ID_718da1d2bbb7,
  BindingKind::Direct,
  ABI_718da1d2bbb7,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_718da1d2bbb7 {
  const SPEC: BindingSpec = SPEC_718da1d2bbb7;
}

pub struct Binding_a48b37b06faa;
pub const ID_a48b37b06faa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "OpenContextMenuFromPartyAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.OpenContextMenuFromPartyAddon(System.Int32,System.Int32)"
);
pub const ABI_a48b37b06faa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0x64, 0xd2, 0x01, 0x11, 0x73, 0xac, 0xa9, 0x31, 0x25, 0x21, 0x64, 0x7f, 0x2b, 0xdf, 0x25, 0x5f, 0x81, 0xec,
  0xf6, 0x44, 0xe8, 0x21, 0x52, 0x75, 0x8b, 0xfe, 0x39, 0x2e, 0x1f, 0x66, 0x5b
]);
pub const SPEC_a48b37b06faa: BindingSpec = BindingSpec::new(
  ID_a48b37b06faa,
  BindingKind::Direct,
  ABI_a48b37b06faa,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_a48b37b06faa {
  const SPEC: BindingSpec = SPEC_a48b37b06faa;
}

pub struct Binding_aacb4601ad9f;
pub const ID_aacb4601ad9f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "OpenContextMenuFromTarget",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.OpenContextMenuFromTarget(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_aacb4601ad9f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x67, 0xcb, 0x0e, 0xeb, 0xca, 0x7a, 0xf2, 0x2a, 0xa1, 0x1f, 0x75, 0x07, 0x6b, 0xeb, 0x76, 0x01, 0x19, 0x26, 0x5d,
  0x36, 0xcf, 0x47, 0x57, 0xdf, 0xa7, 0xe6, 0x49, 0xa9, 0x60, 0xb6, 0x87, 0xbf
]);
pub const SPEC_aacb4601ad9f: BindingSpec = BindingSpec::new(
  ID_aacb4601ad9f,
  BindingKind::Direct,
  ABI_aacb4601ad9f,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_aacb4601ad9f {
  const SPEC: BindingSpec = SPEC_aacb4601ad9f;
}

pub struct Binding_dc7d6f32d194;
pub const ID_dc7d6f32d194: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "OpenSystemMenu",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.OpenSystemMenu(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32)"
);
pub const ABI_dc7d6f32d194: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x40, 0xf4, 0x23, 0x26, 0x8b, 0x41, 0xcd, 0xea, 0x5e, 0x59, 0x03, 0x23, 0xff, 0xe2, 0x7d, 0xe4, 0xf3, 0x25, 0x1d,
  0xdc, 0x43, 0x74, 0x90, 0xf3, 0xc5, 0xe2, 0x27, 0x59, 0xe4, 0x26, 0x50, 0x42
]);
pub const SPEC_dc7d6f32d194: BindingSpec = BindingSpec::new(
  ID_dc7d6f32d194,
  BindingKind::Direct,
  ABI_dc7d6f32d194,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_dc7d6f32d194 {
  const SPEC: BindingSpec = SPEC_dc7d6f32d194;
}

pub struct Binding_273c61f2c77b;
pub const ID_273c61f2c77b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "SetMainCommandEnabledState",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.SetMainCommandEnabledState(System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_273c61f2c77b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0xb0, 0x0f, 0xf3, 0x7e, 0x56, 0xe0, 0x8a, 0xf1, 0x4d, 0xbe, 0xce, 0xd1, 0x85, 0x76, 0xa0, 0xd7, 0x0a, 0x96,
  0xf8, 0x48, 0x6b, 0x20, 0xb8, 0xdf, 0xf4, 0xfa, 0x7f, 0x1d, 0xc7, 0x9b, 0xf6
]);
pub const SPEC_273c61f2c77b: BindingSpec = BindingSpec::new(
  ID_273c61f2c77b,
  BindingKind::Direct,
  ABI_273c61f2c77b,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_273c61f2c77b {
  const SPEC: BindingSpec = SPEC_273c61f2c77b;
}

pub struct Binding_d0184880ff51;
pub const ID_d0184880ff51: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "UpdateExp",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.UpdateExp(FFXIVClientStructs.FFXIV.Component.GUI.NumberArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*)"
);
pub const ABI_d0184880ff51: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x8b, 0xc8, 0xee, 0x0f, 0xc0, 0xea, 0x38, 0x18, 0x9a, 0x5b, 0x85, 0x49, 0x37, 0x36, 0xdc, 0x22, 0x18, 0x57,
  0x56, 0xfb, 0xa0, 0xe5, 0x54, 0xa2, 0x88, 0xf1, 0x3c, 0xd9, 0x38, 0xc1, 0x24
]);
pub const SPEC_d0184880ff51: BindingSpec = BindingSpec::new(
  ID_d0184880ff51,
  BindingKind::Direct,
  ABI_d0184880ff51,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_d0184880ff51 {
  const SPEC: BindingSpec = SPEC_d0184880ff51;
}

pub struct Binding_d3576da40654;
pub const ID_d3576da40654: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "UpdateStatusDisplay",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.UpdateStatusDisplay(FFXIVClientStructs.FFXIV.Client.UI.Agent.HudStatus.DisplayStatus*,FFXIVClientStructs.FFXIV.Component.GUI.StringArrayData*,System.Int32,System.Int32,System.Int32,System.Byte,System.Boolean)"
);
pub const ABI_d3576da40654: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xca, 0x5e, 0xb1, 0x02, 0xa5, 0x04, 0xf9, 0xd7, 0x74, 0xc1, 0x6a, 0x62, 0xf4, 0xb2, 0xaa, 0xd5, 0xa4, 0xc4,
  0x9c, 0xbf, 0xd1, 0x15, 0x65, 0x1d, 0xd1, 0x19, 0x39, 0xd2, 0xb7, 0x48, 0x43
]);
pub const SPEC_d3576da40654: BindingSpec = BindingSpec::new(
  ID_d3576da40654,
  BindingKind::Direct,
  ABI_d3576da40654,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_d3576da40654 {
  const SPEC: BindingSpec = SPEC_d3576da40654;
}

pub struct Binding_15678b125f4d;
pub const ID_15678b125f4d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHUD",
  "UpdateTargetInfo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHUD.UpdateTargetInfo"
);
pub const ABI_15678b125f4d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0x65, 0xbf, 0x03, 0x57, 0xdf, 0xee, 0xc0, 0xf6, 0x87, 0x3e, 0x2a, 0xf1, 0x27, 0x69, 0x26, 0x9f, 0xa0, 0x2e,
  0x6d, 0xf0, 0xd5, 0x97, 0x75, 0xcf, 0xfa, 0xe2, 0x0f, 0x37, 0xad, 0x1e, 0x6c
]);
pub const SPEC_15678b125f4d: BindingSpec = BindingSpec::new(
  ID_15678b125f4d,
  BindingKind::Direct,
  ABI_15678b125f4d,
  super::layouts_014::Layout_dd2490303562
);
impl Binding for Binding_15678b125f4d {
  const SPEC: BindingSpec = SPEC_15678b125f4d;
}

pub struct Binding_f6de144210fd;
pub const ID_f6de144210fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPlant",
  "ConfirmSeedAndSoilSelection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPlant.ConfirmSeedAndSoilSelection"
);
pub const ABI_f6de144210fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x76, 0xf3, 0x3b, 0xff, 0xd0, 0xae, 0xf3, 0xe5, 0x12, 0x38, 0x31, 0xa6, 0x4d, 0x9b, 0xf0, 0xe4, 0x22, 0x57,
  0x6b, 0x93, 0x57, 0x58, 0xc9, 0x54, 0x3d, 0x8b, 0xea, 0x82, 0x0f, 0x69, 0x6d
]);
pub const SPEC_f6de144210fd: BindingSpec = BindingSpec::new(
  ID_f6de144210fd,
  BindingKind::Direct,
  ABI_f6de144210fd,
  super::layouts_014::Layout_859c913d8f93
);
impl Binding for Binding_f6de144210fd {
  const SPEC: BindingSpec = SPEC_f6de144210fd;
}

pub struct Binding_da12b7d457e9;
pub const ID_da12b7d457e9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "ConfirmTeleport",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.ConfirmTeleport(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_da12b7d457e9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x58, 0xfa, 0x65, 0x14, 0xde, 0x2d, 0x23, 0x93, 0x97, 0x9f, 0x98, 0xe4, 0xf6, 0xfc, 0xa8, 0xef, 0xc1, 0x1e,
  0xa3, 0x94, 0xe6, 0xbe, 0xe9, 0x8e, 0xe3, 0x56, 0x71, 0x9e, 0x5b, 0xd3, 0x71
]);
pub const SPEC_da12b7d457e9: BindingSpec = BindingSpec::new(
  ID_da12b7d457e9,
  BindingKind::Direct,
  ABI_da12b7d457e9,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_da12b7d457e9 {
  const SPEC: BindingSpec = SPEC_da12b7d457e9;
}

pub struct Binding_a9f55127850d;
pub const ID_a9f55127850d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "OpenPortalMenu",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.OpenPortalMenu(System.UInt16,FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface*,System.UInt32)"
);
pub const ABI_a9f55127850d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x76, 0x55, 0x79, 0xc9, 0x36, 0xd3, 0x08, 0x54, 0xf9, 0x45, 0x58, 0x2a, 0xe8, 0x94, 0x7a, 0x00, 0x09, 0x02, 0x46,
  0x93, 0x2f, 0xc0, 0x28, 0x55, 0x2d, 0x7d, 0x13, 0x19, 0x9a, 0x7c, 0x25, 0x31
]);
pub const SPEC_a9f55127850d: BindingSpec = BindingSpec::new(
  ID_a9f55127850d,
  BindingKind::Direct,
  ABI_a9f55127850d,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_a9f55127850d {
  const SPEC: BindingSpec = SPEC_a9f55127850d;
}

pub struct Binding_fd1c0165291b;
pub const ID_fd1c0165291b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "ProcessAction",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.ProcessAction(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_fd1c0165291b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb7, 0x0a, 0x9b, 0xfc, 0x7f, 0x29, 0xcf, 0x1e, 0xc9, 0x04, 0xc9, 0xa0, 0x7f, 0x31, 0x12, 0xbf, 0xca, 0xcd, 0x0b,
  0xff, 0x9d, 0x86, 0x86, 0xb1, 0x07, 0xe5, 0x8c, 0x1e, 0xe1, 0x0d, 0x8b, 0x39
]);
pub const SPEC_fd1c0165291b: BindingSpec = BindingSpec::new(
  ID_fd1c0165291b,
  BindingKind::Direct,
  ABI_fd1c0165291b,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_fd1c0165291b {
  const SPEC: BindingSpec = SPEC_fd1c0165291b;
}

pub struct Binding_afadb0eed8d4;
pub const ID_afadb0eed8d4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "ProcessMenuConfirm",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.ProcessMenuConfirm(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_afadb0eed8d4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x1e, 0xd9, 0x11, 0x53, 0xc6, 0x6d, 0xbc, 0x04, 0x17, 0x4b, 0xc3, 0x53, 0xb8, 0xed, 0x84, 0x6f, 0xa0, 0x37,
  0xe2, 0xd4, 0xfb, 0x25, 0x5f, 0x2f, 0x38, 0x59, 0xa0, 0x3d, 0x17, 0xdc, 0xf8
]);
pub const SPEC_afadb0eed8d4: BindingSpec = BindingSpec::new(
  ID_afadb0eed8d4,
  BindingKind::Direct,
  ABI_afadb0eed8d4,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_afadb0eed8d4 {
  const SPEC: BindingSpec = SPEC_afadb0eed8d4;
}

pub struct Binding_bb510c4099c5;
pub const ID_bb510c4099c5: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "ProcessPortalMenuSelect",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.ProcessPortalMenuSelect(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_bb510c4099c5: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x10, 0xc9, 0xd1, 0xe8, 0x46, 0x55, 0x32, 0x68, 0xe0, 0x35, 0x9b, 0xef, 0xc2, 0xbb, 0xdc, 0x3e, 0xe9, 0x62, 0xea,
  0xde, 0x9f, 0x05, 0x49, 0xcf, 0x35, 0xcd, 0xdd, 0xaf, 0xa8, 0xce, 0x2f, 0xac
]);
pub const SPEC_bb510c4099c5: BindingSpec = BindingSpec::new(
  ID_bb510c4099c5,
  BindingKind::Direct,
  ABI_bb510c4099c5,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_bb510c4099c5 {
  const SPEC: BindingSpec = SPEC_bb510c4099c5;
}

pub struct Binding_e4113b09c574;
pub const ID_e4113b09c574: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "ReadPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.ReadPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.HousingPortalPacket*)"
);
pub const ABI_e4113b09c574: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x6a, 0x0d, 0x36, 0x2b, 0x14, 0xa4, 0x60, 0x5d, 0x4d, 0xdb, 0x34, 0x13, 0x96, 0x53, 0x01, 0x71, 0x20, 0x62,
  0xda, 0x75, 0xf3, 0xd4, 0x3b, 0x3b, 0xe3, 0x80, 0x90, 0x13, 0x19, 0xc5, 0x19
]);
pub const SPEC_e4113b09c574: BindingSpec = BindingSpec::new(
  ID_e4113b09c574,
  BindingKind::Direct,
  ABI_e4113b09c574,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_e4113b09c574 {
  const SPEC: BindingSpec = SPEC_e4113b09c574;
}

pub struct Binding_9aff05b65674;
pub const ID_9aff05b65674: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "SelectWard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.SelectWard(System.Int32)"
);
pub const ABI_9aff05b65674: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0x44, 0x03, 0x32, 0x81, 0x94, 0xd2, 0xf4, 0x18, 0x21, 0x3d, 0x60, 0xcb, 0xde, 0x45, 0xff, 0x76, 0x2f, 0x4d,
  0x66, 0xe9, 0x6f, 0x3e, 0x3a, 0x36, 0x97, 0x3d, 0x26, 0xfe, 0x12, 0xec, 0x4e
]);
pub const SPEC_9aff05b65674: BindingSpec = BindingSpec::new(
  ID_9aff05b65674,
  BindingKind::Direct,
  ABI_9aff05b65674,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_9aff05b65674 {
  const SPEC: BindingSpec = SPEC_9aff05b65674;
}

pub struct Binding_1130a52f3f75;
pub const ID_1130a52f3f75: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingPortal",
  "TeleportToOwnEstateWard",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingPortal.TeleportToOwnEstateWard~System.Boolean"
);
pub const ABI_1130a52f3f75: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0xf4, 0xbe, 0xab, 0x48, 0x04, 0xd1, 0xe5, 0xea, 0x92, 0xdd, 0xa8, 0x69, 0xd5, 0xf8, 0x66, 0xd4, 0xff, 0x2d,
  0x82, 0xd8, 0xfd, 0x70, 0x81, 0xab, 0x74, 0x42, 0x94, 0xfe, 0x3b, 0x77, 0x33
]);
pub const SPEC_1130a52f3f75: BindingSpec = BindingSpec::new(
  ID_1130a52f3f75,
  BindingKind::Direct,
  ABI_1130a52f3f75,
  super::layouts_014::Layout_b1df6a8498fb
);
impl Binding for Binding_1130a52f3f75 {
  const SPEC: BindingSpec = SPEC_1130a52f3f75;
}

pub struct Binding_d5599ca38cf0;
pub const ID_d5599ca38cf0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHousingSignboard",
  "ReadPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHousingSignboard.ReadPacket(FFXIVClientStructs.FFXIV.Client.Game.Network.HousingSignboardPacket*)"
);
pub const ABI_d5599ca38cf0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0x9f, 0x05, 0xcf, 0x95, 0xb2, 0xe5, 0x49, 0x8e, 0x35, 0x36, 0x4d, 0x2f, 0xd5, 0xb8, 0xb6, 0x88, 0x3e, 0xaa,
  0x95, 0x1e, 0x97, 0x87, 0x87, 0xbf, 0xf2, 0xb9, 0x55, 0x04, 0x53, 0xcd, 0xe0
]);
pub const SPEC_d5599ca38cf0: BindingSpec = BindingSpec::new(
  ID_d5599ca38cf0,
  BindingKind::Direct,
  ABI_d5599ca38cf0,
  super::layouts_014::Layout_7fb5ec82ead4
);
impl Binding for Binding_d5599ca38cf0 {
  const SPEC: BindingSpec = SPEC_d5599ca38cf0;
}

pub struct Binding_b2840b21c70f;
pub const ID_b2840b21c70f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHowTo",
  "GetAdjustedHowToIconId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHowTo.GetAdjustedHowToIconId(System.Void*,System.Byte,System.Byte)~System.UInt32"
);
pub const ABI_b2840b21c70f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0x19, 0x05, 0xb3, 0x68, 0x03, 0x71, 0x3f, 0x8a, 0x0e, 0x56, 0x27, 0x2e, 0xc5, 0x10, 0x8b, 0x45, 0x07, 0x89,
  0xc4, 0x8f, 0x30, 0xb0, 0xe3, 0x7c, 0xb3, 0x59, 0x9c, 0x74, 0xa0, 0xb3, 0xc9
]);
pub const SPEC_b2840b21c70f: BindingSpec = BindingSpec::new(
  ID_b2840b21c70f,
  BindingKind::Direct,
  ABI_b2840b21c70f,
  super::layouts_014::Layout_fbad88b05be4
);
impl Binding for Binding_b2840b21c70f {
  const SPEC: BindingSpec = SPEC_b2840b21c70f;
}

pub struct Binding_5618f9f3fad3;
pub const ID_5618f9f3fad3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentHowToNotice",
  "ShowNotice",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentHowToNotice.ShowNotice(System.UInt32)"
);
pub const ABI_5618f9f3fad3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x28, 0xb1, 0xad, 0xe8, 0xc6, 0x57, 0x07, 0xa3, 0x9d, 0x74, 0x70, 0x09, 0x91, 0x3e, 0x8a, 0x8e, 0x3f, 0xde, 0x8b,
  0x3a, 0x5e, 0xd9, 0x9a, 0x70, 0x6a, 0xf1, 0xf0, 0x92, 0x5b, 0x58, 0xe3, 0x77
]);
pub const SPEC_5618f9f3fad3: BindingSpec = BindingSpec::new(
  ID_5618f9f3fad3,
  BindingKind::Direct,
  ABI_5618f9f3fad3,
  super::layouts_014::Layout_e7fa65cbafa2
);
impl Binding for Binding_5618f9f3fad3 {
  const SPEC: BindingSpec = SPEC_5618f9f3fad3;
}

pub struct Binding_f91c9d607d27;
pub const ID_f91c9d607d27: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInclusionShop",
  "SelectCategory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInclusionShop.SelectCategory(System.Byte)"
);
pub const ABI_f91c9d607d27: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0xef, 0x87, 0xfa, 0x44, 0x6d, 0x85, 0x34, 0x4b, 0x62, 0x71, 0xda, 0x7a, 0xb9, 0xb2, 0x22, 0x81, 0x59, 0x10,
  0xc9, 0x95, 0x1a, 0xda, 0xe3, 0x34, 0xed, 0xc9, 0x73, 0x79, 0xb9, 0xef, 0x5f
]);
pub const SPEC_f91c9d607d27: BindingSpec = BindingSpec::new(
  ID_f91c9d607d27,
  BindingKind::Direct,
  ABI_f91c9d607d27,
  super::layouts_014::Layout_6b70860b8bce
);
impl Binding for Binding_f91c9d607d27 {
  const SPEC: BindingSpec = SPEC_f91c9d607d27;
}

pub struct Binding_cf1ecaa01c47;
pub const ID_cf1ecaa01c47: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInspect",
  "ExamineCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInspect.ExamineCharacter(System.UInt32,System.Boolean)"
);
pub const ABI_cf1ecaa01c47: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0xe9, 0xa8, 0xad, 0xa7, 0x4d, 0x6c, 0xab, 0x00, 0xd2, 0x7a, 0x69, 0x54, 0x74, 0xfa, 0x04, 0xc9, 0xc3, 0x44,
  0x14, 0x2e, 0x9a, 0xb0, 0xa3, 0xbe, 0x77, 0x04, 0x41, 0x93, 0x06, 0xfc, 0x46
]);
pub const SPEC_cf1ecaa01c47: BindingSpec = BindingSpec::new(
  ID_cf1ecaa01c47,
  BindingKind::Direct,
  ABI_cf1ecaa01c47,
  super::layouts_014::Layout_472ccd477f6c
);
impl Binding for Binding_cf1ecaa01c47 {
  const SPEC: BindingSpec = SPEC_cf1ecaa01c47;
}

pub struct Binding_2fdee5b38352;
pub const ID_2fdee5b38352: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInspect",
  "ReceiveSearchComment",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInspect.ReceiveSearchComment(System.UInt32,System.Byte*)"
);
pub const ABI_2fdee5b38352: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0x14, 0xf5, 0x1d, 0xce, 0x7a, 0x44, 0x1f, 0x3c, 0xc5, 0xee, 0x8b, 0x2c, 0x96, 0xfa, 0xb7, 0x17, 0x98, 0x35,
  0x06, 0x02, 0xb5, 0xc5, 0xd1, 0xfc, 0xdd, 0x46, 0xc4, 0xf4, 0x92, 0x5f, 0x0a
]);
pub const SPEC_2fdee5b38352: BindingSpec = BindingSpec::new(
  ID_2fdee5b38352,
  BindingKind::Direct,
  ABI_2fdee5b38352,
  super::layouts_014::Layout_472ccd477f6c
);
impl Binding for Binding_2fdee5b38352 {
  const SPEC: BindingSpec = SPEC_2fdee5b38352;
}

pub struct Binding_db94b2578245;
pub const ID_db94b2578245: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*"
);
pub const ABI_db94b2578245: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0xd5, 0xe4, 0xb4, 0x8f, 0x13, 0xe6, 0x8b, 0xfa, 0x28, 0x93, 0x01, 0x3a, 0x5e, 0xbb, 0xd3, 0x05, 0xdb, 0x89,
  0x09, 0xd0, 0x79, 0x59, 0xa4, 0x71, 0x3b, 0xb6, 0xdc, 0x5b, 0x9c, 0x71, 0xb2
]);
pub const SPEC_db94b2578245: BindingSpec = BindingSpec::new(
  ID_db94b2578245,
  BindingKind::Virtual,
  ABI_db94b2578245,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_db94b2578245 {
  const SPEC: BindingSpec = SPEC_db94b2578245;
}

pub struct Binding_7a66f52f84fc;
pub const ID_7a66f52f84fc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "FocusAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.FocusAddon~System.Boolean"
);
pub const ABI_7a66f52f84fc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9a, 0x7d, 0x77, 0x5b, 0x22, 0xb1, 0xf4, 0x2c, 0x64, 0x91, 0xa9, 0x2e, 0x96, 0x56, 0x32, 0x18, 0x3b, 0xbf, 0xbe,
  0xd8, 0xf2, 0x78, 0x79, 0x7b, 0x6d, 0x61, 0xcc, 0x0d, 0xed, 0x29, 0xfc, 0x92
]);
pub const SPEC_7a66f52f84fc: BindingSpec = BindingSpec::new(
  ID_7a66f52f84fc,
  BindingKind::Direct,
  ABI_7a66f52f84fc,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_7a66f52f84fc {
  const SPEC: BindingSpec = SPEC_7a66f52f84fc;
}

pub struct Binding_10d32a5e951a;
pub const ID_10d32a5e951a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "GetAddonId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.GetAddonId~System.UInt32"
);
pub const ABI_10d32a5e951a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0x80, 0xd6, 0x7a, 0xfa, 0xdb, 0x2e, 0x51, 0xd8, 0x1e, 0x0c, 0xa1, 0xc8, 0xa9, 0xb2, 0x9c, 0xf8, 0x68, 0x51,
  0xf7, 0x89, 0x43, 0xaa, 0xfb, 0x95, 0x39, 0x66, 0x7f, 0x20, 0x24, 0xcf, 0x9e
]);
pub const SPEC_10d32a5e951a: BindingSpec = BindingSpec::new(
  ID_10d32a5e951a,
  BindingKind::Virtual,
  ABI_10d32a5e951a,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_10d32a5e951a {
  const SPEC: BindingSpec = SPEC_10d32a5e951a;
}

pub struct Binding_0c9a9c1605f0;
pub const ID_0c9a9c1605f0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "Hide",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.Hide"
);
pub const ABI_0c9a9c1605f0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x4f, 0x61, 0xb1, 0x7b, 0xf0, 0xcc, 0xbf, 0x66, 0x8e, 0xec, 0x24, 0x3d, 0x66, 0x70, 0xaf, 0x20, 0xbb, 0x32,
  0x7e, 0x79, 0x39, 0x38, 0x49, 0x13, 0x4a, 0x14, 0x78, 0x9c, 0xaa, 0x7c, 0x45
]);
pub const SPEC_0c9a9c1605f0: BindingSpec = BindingSpec::new(
  ID_0c9a9c1605f0,
  BindingKind::Virtual,
  ABI_0c9a9c1605f0,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_0c9a9c1605f0 {
  const SPEC: BindingSpec = SPEC_0c9a9c1605f0;
}

pub struct Binding_4e19b6b517bd;
pub const ID_4e19b6b517bd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "HideAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.HideAddon"
);
pub const ABI_4e19b6b517bd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x35, 0xaa, 0x85, 0x9b, 0xe4, 0xf8, 0x8b, 0xd7, 0xfe, 0x88, 0xea, 0x44, 0x02, 0xb8, 0x2b, 0x36, 0x8e, 0x03, 0xa8,
  0x3a, 0x09, 0x5a, 0xb4, 0xae, 0x07, 0x3c, 0x85, 0x22, 0xe0, 0x99, 0x9b, 0x14
]);
pub const SPEC_4e19b6b517bd: BindingSpec = BindingSpec::new(
  ID_4e19b6b517bd,
  BindingKind::Direct,
  ABI_4e19b6b517bd,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_4e19b6b517bd {
  const SPEC: BindingSpec = SPEC_4e19b6b517bd;
}

pub struct Binding_f87a55631dda;
pub const ID_f87a55631dda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "IsActivatable",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.IsActivatable~System.Boolean"
);
pub const ABI_f87a55631dda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0x6d, 0xc1, 0xaf, 0x63, 0x9a, 0x4b, 0xd6, 0x3e, 0xed, 0x66, 0x1c, 0x14, 0x22, 0x91, 0x54, 0x3d, 0x4e, 0xaa,
  0x3d, 0x6c, 0x1b, 0xc0, 0x9e, 0x5a, 0x24, 0xe3, 0x5e, 0x87, 0x9d, 0x83, 0x8c
]);
pub const SPEC_f87a55631dda: BindingSpec = BindingSpec::new(
  ID_f87a55631dda,
  BindingKind::Virtual,
  ABI_f87a55631dda,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_f87a55631dda {
  const SPEC: BindingSpec = SPEC_f87a55631dda;
}

pub struct Binding_4eb0e7719b6e;
pub const ID_4eb0e7719b6e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "IsAddonHidden",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.IsAddonHidden~System.Boolean"
);
pub const ABI_4eb0e7719b6e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2a, 0x69, 0xf2, 0x37, 0x63, 0x15, 0xdc, 0x45, 0x45, 0x63, 0x44, 0x44, 0x33, 0xdf, 0x2d, 0x87, 0x89, 0x27, 0xaa,
  0x43, 0xae, 0xc3, 0x12, 0xfc, 0x71, 0x33, 0xed, 0x43, 0xb0, 0x38, 0xeb, 0x5a
]);
pub const SPEC_4eb0e7719b6e: BindingSpec = BindingSpec::new(
  ID_4eb0e7719b6e,
  BindingKind::Direct,
  ABI_4eb0e7719b6e,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_4eb0e7719b6e {
  const SPEC: BindingSpec = SPEC_4eb0e7719b6e;
}

pub struct Binding_78999910e2b9;
pub const ID_78999910e2b9: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "IsAddonReady",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.IsAddonReady~System.Boolean"
);
pub const ABI_78999910e2b9: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0x63, 0x45, 0xbd, 0xd7, 0x0c, 0x81, 0xee, 0x5e, 0x04, 0x0f, 0x8c, 0xf6, 0xfc, 0x31, 0xf3, 0x98, 0x6e, 0x5b,
  0x2e, 0xdd, 0x43, 0xd5, 0xef, 0xcc, 0x88, 0xf0, 0x94, 0xcb, 0xf9, 0xfa, 0xf0
]);
pub const SPEC_78999910e2b9: BindingSpec = BindingSpec::new(
  ID_78999910e2b9,
  BindingKind::Direct,
  ABI_78999910e2b9,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_78999910e2b9 {
  const SPEC: BindingSpec = SPEC_78999910e2b9;
}

pub struct Binding_2eaaee723136;
pub const ID_2eaaee723136: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "IsAddonShown",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.IsAddonShown~System.Boolean"
);
pub const ABI_2eaaee723136: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0x46, 0x4f, 0xa5, 0xb8, 0xb6, 0x6a, 0xcd, 0xce, 0x0d, 0x9a, 0x28, 0xa1, 0x01, 0xc9, 0x60, 0xa9, 0xc4, 0xc3,
  0x2e, 0x02, 0x32, 0x87, 0x7b, 0xbe, 0xf4, 0xcc, 0x7e, 0x44, 0x67, 0x5a, 0x6b
]);
pub const SPEC_2eaaee723136: BindingSpec = BindingSpec::new(
  ID_2eaaee723136,
  BindingKind::Direct,
  ABI_2eaaee723136,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_2eaaee723136 {
  const SPEC: BindingSpec = SPEC_2eaaee723136;
}

pub struct Binding_7f5e845110e3;
pub const ID_7f5e845110e3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "IsAgentActive",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.IsAgentActive~System.Boolean"
);
pub const ABI_7f5e845110e3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4c, 0x45, 0x09, 0xf0, 0x47, 0x78, 0xc5, 0x1c, 0xd5, 0x69, 0x8a, 0x94, 0x51, 0xf6, 0x44, 0xc9, 0x58, 0xea, 0x7b,
  0x3b, 0xc1, 0x33, 0x28, 0x10, 0x39, 0x55, 0x5d, 0x15, 0x30, 0x00, 0xf9, 0xde
]);
pub const SPEC_7f5e845110e3: BindingSpec = BindingSpec::new(
  ID_7f5e845110e3,
  BindingKind::Virtual,
  ABI_7f5e845110e3,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_7f5e845110e3 {
  const SPEC: BindingSpec = SPEC_7f5e845110e3;
}

pub struct Binding_47971156325d;
pub const ID_47971156325d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "OnClassJobChange",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.OnClassJobChange(System.Byte)"
);
pub const ABI_47971156325d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xec, 0x5a, 0x4d, 0xa9, 0x62, 0xb3, 0x52, 0xaf, 0x1e, 0x0c, 0xdb, 0x75, 0xe1, 0xc4, 0x18, 0x9d, 0xf4, 0x2a, 0x53,
  0x76, 0xcf, 0xd5, 0xc5, 0x2f, 0xf3, 0x33, 0x3c, 0xb7, 0x7b, 0xbd, 0x5c, 0xc5
]);
pub const SPEC_47971156325d: BindingSpec = BindingSpec::new(
  ID_47971156325d,
  BindingKind::Virtual,
  ABI_47971156325d,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_47971156325d {
  const SPEC: BindingSpec = SPEC_47971156325d;
}

pub struct Binding_374cf77926ba;
pub const ID_374cf77926ba: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "OnLevelChange",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.OnLevelChange(System.Byte,System.UInt16)"
);
pub const ABI_374cf77926ba: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5a, 0x2e, 0xb5, 0x1d, 0xf5, 0xac, 0x34, 0x19, 0x01, 0x1d, 0x5a, 0xdd, 0x34, 0x8f, 0x69, 0x10, 0x28, 0x03, 0xcc,
  0x2e, 0x7b, 0x9b, 0x85, 0x0e, 0x2f, 0x93, 0x6b, 0x6d, 0x75, 0xd8, 0x5b, 0xa1
]);
pub const SPEC_374cf77926ba: BindingSpec = BindingSpec::new(
  ID_374cf77926ba,
  BindingKind::Virtual,
  ABI_374cf77926ba,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_374cf77926ba {
  const SPEC: BindingSpec = SPEC_374cf77926ba;
}

pub struct Binding_483bc17aed59;
pub const ID_483bc17aed59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "Show",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.Show"
);
pub const ABI_483bc17aed59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x56, 0x60, 0xe3, 0xd7, 0x98, 0xbe, 0xf8, 0xa7, 0x11, 0xcc, 0xb1, 0x9f, 0xd2, 0x48, 0x07, 0xee, 0xcd, 0x6e, 0xb2,
  0x94, 0xe3, 0xb3, 0x6d, 0xc9, 0xd4, 0xff, 0xba, 0x92, 0xc0, 0x29, 0xee, 0x26
]);
pub const SPEC_483bc17aed59: BindingSpec = BindingSpec::new(
  ID_483bc17aed59,
  BindingKind::Virtual,
  ABI_483bc17aed59,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_483bc17aed59 {
  const SPEC: BindingSpec = SPEC_483bc17aed59;
}

pub struct Binding_6a39d826cfcf;
pub const ID_6a39d826cfcf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "ShowAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.ShowAddon"
);
pub const ABI_6a39d826cfcf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x73, 0x54, 0x4b, 0x7e, 0x91, 0x44, 0xcd, 0xa9, 0x71, 0xa5, 0xb0, 0x99, 0xab, 0xb5, 0xf4, 0xec, 0xdd, 0x3f, 0x6f,
  0x33, 0xfe, 0x34, 0x91, 0x98, 0xe9, 0xd7, 0x39, 0xa5, 0x15, 0x32, 0x3f, 0xe3
]);
pub const SPEC_6a39d826cfcf: BindingSpec = BindingSpec::new(
  ID_6a39d826cfcf,
  BindingKind::Direct,
  ABI_6a39d826cfcf,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_6a39d826cfcf {
  const SPEC: BindingSpec = SPEC_6a39d826cfcf;
}

pub struct Binding_59213380c500;
pub const ID_59213380c500: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "ShowFromLua",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.ShowFromLua(System.Int32,System.Int32*,System.Int64)"
);
pub const ABI_59213380c500: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1d, 0xbf, 0x74, 0x48, 0xa6, 0xa9, 0x7e, 0xd7, 0x2a, 0x5c, 0xb2, 0xbe, 0xbf, 0x9c, 0x0f, 0x8f, 0x8a, 0x64, 0x0c,
  0x9d, 0xe7, 0x77, 0x41, 0x91, 0x33, 0xb4, 0x51, 0xa6, 0x00, 0xe0, 0x9a, 0x26
]);
pub const SPEC_59213380c500: BindingSpec = BindingSpec::new(
  ID_59213380c500,
  BindingKind::Virtual,
  ABI_59213380c500,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_59213380c500 {
  const SPEC: BindingSpec = SPEC_59213380c500;
}

pub struct Binding_8efd28160c46;
pub const ID_8efd28160c46: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "Update",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.Update(System.UInt32)"
);
pub const ABI_8efd28160c46: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0xea, 0xe9, 0x53, 0x9c, 0x6d, 0xa9, 0x73, 0x74, 0xf4, 0x68, 0xaa, 0xf2, 0xa4, 0x18, 0x6f, 0xdd, 0x34, 0x53,
  0x87, 0xfb, 0x1f, 0xd3, 0x68, 0x35, 0x9f, 0xa2, 0x55, 0xa0, 0xc7, 0x19, 0x01
]);
pub const SPEC_8efd28160c46: BindingSpec = BindingSpec::new(
  ID_8efd28160c46,
  BindingKind::Virtual,
  ABI_8efd28160c46,
  super::layouts_015::Layout_b822250d032e
);
impl Binding for Binding_8efd28160c46 {
  const SPEC: BindingSpec = SPEC_8efd28160c46;
}

pub struct Binding_00e0d44df752;
pub const ID_00e0d44df752: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "InventoryContextEvent",
  "HandleClose",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInventoryContext.InventoryContextEvent.HandleClose~System.Boolean"
);
pub const ABI_00e0d44df752: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x0b, 0x48, 0x7c, 0xbc, 0x76, 0x61, 0x40, 0xdc, 0xbb, 0xe6, 0x3d, 0x77, 0x87, 0x9c, 0xcd, 0x08, 0xb0, 0x3d,
  0x8f, 0x89, 0x8a, 0x2c, 0xca, 0x6c, 0xb0, 0xc4, 0xe0, 0x72, 0xfe, 0x71, 0x53
]);
pub const SPEC_00e0d44df752: BindingSpec = BindingSpec::new(
  ID_00e0d44df752,
  BindingKind::Virtual,
  ABI_00e0d44df752,
  super::layouts_015::Layout_273c8c0f462d
);
impl Binding for Binding_00e0d44df752 {
  const SPEC: BindingSpec = SPEC_00e0d44df752;
}

pub struct Binding_e53be4d12bee;
pub const ID_e53be4d12bee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentItemComp",
  "CompareItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentItemComp.CompareItem(System.UInt16,System.UInt32,System.Byte,System.Byte)"
);
pub const ABI_e53be4d12bee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x00, 0x39, 0x37, 0xe6, 0x2e, 0x0d, 0xeb, 0x71, 0x52, 0xb1, 0x08, 0x67, 0xb0, 0x37, 0x0a, 0x42, 0xec, 0x72, 0x57,
  0x21, 0x38, 0xda, 0x1a, 0x33, 0x06, 0xef, 0x57, 0x44, 0x3c, 0xf5, 0x0e, 0xb5
]);
pub const SPEC_e53be4d12bee: BindingSpec = BindingSpec::new(
  ID_e53be4d12bee,
  BindingKind::Direct,
  ABI_e53be4d12bee,
  super::layouts_015::Layout_bda5f1fc1d85
);
impl Binding for Binding_e53be4d12bee {
  const SPEC: BindingSpec = SPEC_e53be4d12bee;
}

pub struct Binding_fbd140dc9d35;
pub const ID_fbd140dc9d35: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentItemDetail",
  "OnItemHovered",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentItemDetail.OnItemHovered(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem**,FFXIVClientStructs.FFXIV.Client.Game.InventoryType*,System.Int16*,System.UInt32,System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)~System.Boolean"
);
pub const ABI_fbd140dc9d35: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc9, 0xbd, 0xd6, 0x8e, 0x02, 0xf2, 0x27, 0x73, 0xe7, 0x65, 0x3f, 0x83, 0x51, 0x08, 0x34, 0xea, 0x08, 0xc3, 0x7c,
  0x38, 0xdb, 0x7f, 0xad, 0x0c, 0x77, 0xef, 0x7a, 0x4c, 0x6c, 0xba, 0xe5, 0xe2
]);
pub const SPEC_fbd140dc9d35: BindingSpec = BindingSpec::new(
  ID_fbd140dc9d35,
  BindingKind::Direct,
  ABI_fbd140dc9d35,
  super::layouts_015::Layout_9d41b4356c8d
);
impl Binding for Binding_fbd140dc9d35 {
  const SPEC: BindingSpec = SPEC_fbd140dc9d35;
}

pub struct Binding_f889181aca6a;
pub const ID_f889181aca6a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentItemInspection",
  "OpenResult",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentItemInspection.OpenResult(System.Int32,FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*)"
);
pub const ABI_f889181aca6a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x04, 0xaa, 0xa5, 0xbf, 0xa4, 0xbe, 0x4e, 0xc9, 0x26, 0x01, 0x12, 0xa6, 0x65, 0xb6, 0x37, 0x20, 0xb9, 0xa4, 0x81,
  0x2b, 0xe9, 0xcc, 0xaf, 0x39, 0x6a, 0x52, 0x92, 0x53, 0x5d, 0xb4, 0xc4, 0x7f
]);
pub const SPEC_f889181aca6a: BindingSpec = BindingSpec::new(
  ID_f889181aca6a,
  BindingKind::Direct,
  ABI_f889181aca6a,
  super::layouts_015::Layout_be2ab78924f2
);
impl Binding for Binding_f889181aca6a {
  const SPEC: BindingSpec = SPEC_f889181aca6a;
}

pub struct Binding_c47078dd2cef;
pub const ID_c47078dd2cef: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "HandleLogout",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.HandleLogout(System.Boolean,System.Byte)"
);
pub const ABI_c47078dd2cef: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x71, 0xe5, 0x87, 0xc3, 0x2f, 0x5a, 0x7f, 0x75, 0xc7, 0x25, 0xae, 0xf1, 0x77, 0x1e, 0x5e, 0xf3, 0xac, 0x61, 0x7d,
  0xda, 0xed, 0xf1, 0xfa, 0x45, 0x91, 0xdf, 0xfc, 0x11, 0xd5, 0xef, 0xcb, 0x9c
]);
pub const SPEC_c47078dd2cef: BindingSpec = BindingSpec::new(
  ID_c47078dd2cef,
  BindingKind::Direct,
  ABI_c47078dd2cef,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_c47078dd2cef {
  const SPEC: BindingSpec = SPEC_c47078dd2cef;
}

pub struct Binding_f26de4744d85;
pub const ID_f26de4744d85: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "OpenLoginWaitDialog",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.OpenLoginWaitDialog(System.Int32)"
);
pub const ABI_f26de4744d85: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5c, 0x82, 0xff, 0xb0, 0xaf, 0xe2, 0xa1, 0xdf, 0x9e, 0xc8, 0x24, 0x14, 0xd7, 0x3e, 0xfc, 0xc9, 0x32, 0x12, 0x61,
  0x12, 0xef, 0x59, 0xc5, 0xf8, 0x14, 0xf9, 0x5d, 0xa2, 0x0b, 0x49, 0x0b, 0x06
]);
pub const SPEC_f26de4744d85: BindingSpec = BindingSpec::new(
  ID_f26de4744d85,
  BindingKind::Direct,
  ABI_f26de4744d85,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_f26de4744d85 {
  const SPEC: BindingSpec = SPEC_f26de4744d85;
}

pub struct Binding_f50503974bda;
pub const ID_f50503974bda: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "SendLoginRequestPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.SendLoginRequestPacket(System.Int32)~System.Boolean"
);
pub const ABI_f50503974bda: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb4, 0xb7, 0xb2, 0x5b, 0x73, 0x8c, 0xaf, 0x1e, 0x7f, 0x0d, 0xcd, 0xe9, 0xa1, 0xff, 0xb3, 0xa5, 0xbd, 0xac, 0xa2,
  0xcf, 0x62, 0x0e, 0xc4, 0x25, 0x26, 0x7e, 0x1e, 0xe4, 0x6f, 0xef, 0x8a, 0x78
]);
pub const SPEC_f50503974bda: BindingSpec = BindingSpec::new(
  ID_f50503974bda,
  BindingKind::Direct,
  ABI_f50503974bda,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_f50503974bda {
  const SPEC: BindingSpec = SPEC_f50503974bda;
}

pub struct Binding_0d870091c9bc;
pub const ID_0d870091c9bc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "UpdateCharaSelectDisplay",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.UpdateCharaSelectDisplay(System.SByte,System.Boolean)~System.Boolean"
);
pub const ABI_0d870091c9bc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x96, 0xe1, 0x84, 0xf8, 0x2c, 0x35, 0xf9, 0x15, 0x4c, 0xec, 0x8b, 0x84, 0xc1, 0xff, 0x2c, 0x60, 0xae, 0x15, 0x78,
  0xef, 0xc6, 0x0b, 0x05, 0x1d, 0x31, 0xea, 0xab, 0x59, 0xb6, 0x57, 0x57, 0xa4
]);
pub const SPEC_0d870091c9bc: BindingSpec = BindingSpec::new(
  ID_0d870091c9bc,
  BindingKind::Direct,
  ABI_0d870091c9bc,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_0d870091c9bc {
  const SPEC: BindingSpec = SPEC_0d870091c9bc;
}

pub struct Binding_446f96ef901c;
pub const ID_446f96ef901c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "UpdateLobbyUIStage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.UpdateLobbyUIStage"
);
pub const ABI_446f96ef901c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x91, 0xc0, 0xf3, 0xf7, 0x43, 0x57, 0xad, 0x0e, 0x8f, 0xdf, 0x2c, 0xa6, 0x57, 0xe6, 0x0d, 0x81, 0x1f, 0xa9,
  0x54, 0xff, 0x60, 0x19, 0x7d, 0x5f, 0x29, 0x5f, 0xd5, 0x4e, 0x1d, 0x13, 0x4b
]);
pub const SPEC_446f96ef901c: BindingSpec = BindingSpec::new(
  ID_446f96ef901c,
  BindingKind::Direct,
  ABI_446f96ef901c,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_446f96ef901c {
  const SPEC: BindingSpec = SPEC_446f96ef901c;
}

pub struct Binding_6af35e5e21e2;
pub const ID_6af35e5e21e2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentLobby",
  "UpdateLoginPosition",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentLobby.UpdateLoginPosition(System.Int32)"
);
pub const ABI_6af35e5e21e2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xf3, 0xc4, 0xc5, 0xef, 0x07, 0x5f, 0x97, 0x11, 0xa1, 0xf6, 0x3b, 0xf5, 0xc6, 0xb0, 0x98, 0x8c, 0xbe, 0x96,
  0x58, 0x54, 0x06, 0xc8, 0x35, 0xe5, 0x80, 0xae, 0x21, 0xfb, 0xb1, 0xd7, 0xc7
]);
pub const SPEC_6af35e5e21e2: BindingSpec = BindingSpec::new(
  ID_6af35e5e21e2,
  BindingKind::Direct,
  ABI_6af35e5e21e2,
  super::layouts_015::Layout_86f8e61b7eb6
);
impl Binding for Binding_6af35e5e21e2 {
  const SPEC: BindingSpec = SPEC_6af35e5e21e2;
}
