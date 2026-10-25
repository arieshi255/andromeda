#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_546dcf6084ae;
pub const ID_546dcf6084ae: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeNote",
  "OpenRecipeByRecipeIdInternal",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeNote.OpenRecipeByRecipeIdInternal(System.UInt32)"
);
pub const ABI_546dcf6084ae: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe6, 0x61, 0x69, 0x1f, 0xcf, 0xe6, 0x06, 0x74, 0x8b, 0x41, 0x63, 0x47, 0x25, 0x3d, 0xde, 0x5c, 0xe3, 0xa6, 0x53,
  0xda, 0xa3, 0x23, 0x19, 0xcb, 0x09, 0x7e, 0xe2, 0x25, 0x1d, 0x73, 0x66, 0xc7
]);
pub const SPEC_546dcf6084ae: BindingSpec = BindingSpec::new(
  ID_546dcf6084ae,
  BindingKind::Direct,
  ABI_546dcf6084ae,
  super::layouts_016::Layout_451b1aec951a
);
impl Binding for Binding_546dcf6084ae {
  const SPEC: BindingSpec = SPEC_546dcf6084ae;
}

pub struct Binding_c461092ff59c;
pub const ID_c461092ff59c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeNote",
  "SearchRecipe",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeNote.SearchRecipe(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Byte,System.Boolean)"
);
pub const ABI_c461092ff59c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0xef, 0x15, 0xea, 0xb4, 0x84, 0x14, 0x9c, 0x24, 0x78, 0xa1, 0x0f, 0x5f, 0xe4, 0x32, 0xdd, 0x07, 0x78, 0x10,
  0xd2, 0x21, 0x50, 0x5a, 0x88, 0xa5, 0xd4, 0xf7, 0xb0, 0xce, 0x4a, 0x17, 0xf4
]);
pub const SPEC_c461092ff59c: BindingSpec = BindingSpec::new(
  ID_c461092ff59c,
  BindingKind::Direct,
  ABI_c461092ff59c,
  super::layouts_016::Layout_451b1aec951a
);
impl Binding for Binding_c461092ff59c {
  const SPEC: BindingSpec = SPEC_c461092ff59c;
}

pub struct Binding_ae317ac8c167;
pub const ID_ae317ac8c167: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeNote",
  "SearchRecipeByItemId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeNote.SearchRecipeByItemId(System.UInt32,System.UInt32)"
);
pub const ABI_ae317ac8c167: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7d, 0xcd, 0xad, 0x42, 0xab, 0xd0, 0xa5, 0xeb, 0x09, 0x62, 0x95, 0x74, 0xe3, 0xef, 0x5f, 0x6e, 0x02, 0x95, 0xd4,
  0xe4, 0x2f, 0xa2, 0xde, 0x71, 0x18, 0x2b, 0x06, 0x86, 0x4b, 0x0b, 0x6d, 0x4e
]);
pub const SPEC_ae317ac8c167: BindingSpec = BindingSpec::new(
  ID_ae317ac8c167,
  BindingKind::Direct,
  ABI_ae317ac8c167,
  super::layouts_016::Layout_451b1aec951a
);
impl Binding for Binding_ae317ac8c167 {
  const SPEC: BindingSpec = SPEC_ae317ac8c167;
}

pub struct Binding_43b8724eb06e;
pub const ID_43b8724eb06e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRecipeProductList",
  "SearchForRecipesUsingItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRecipeProductList.SearchForRecipesUsingItem(System.UInt32)"
);
pub const ABI_43b8724eb06e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe0, 0x85, 0x4d, 0xed, 0xc0, 0x23, 0x5a, 0xb6, 0xe9, 0xcc, 0x6d, 0x7c, 0x8c, 0xdc, 0xda, 0x28, 0x1d, 0x85, 0x9a,
  0xcd, 0xe6, 0xcb, 0x72, 0x05, 0xc4, 0xa2, 0x8b, 0x0c, 0xf4, 0x24, 0xa6, 0xb3
]);
pub const SPEC_43b8724eb06e: BindingSpec = BindingSpec::new(
  ID_43b8724eb06e,
  BindingKind::Direct,
  ABI_43b8724eb06e,
  super::layouts_016::Layout_bdb8a82d7acb
);
impl Binding for Binding_43b8724eb06e {
  const SPEC: BindingSpec = SPEC_43b8724eb06e;
}

pub struct Binding_4aa24f5b2229;
pub const ID_4aa24f5b2229: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRepair",
  "ChangeRepairInventory",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRepair.ChangeRepairInventory(System.Boolean)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRepair.ItemEntry*"
);
pub const ABI_4aa24f5b2229: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x99, 0xf4, 0x75, 0x4c, 0x81, 0x4b, 0x1a, 0xb5, 0xd1, 0x9f, 0x20, 0x7d, 0x57, 0x10, 0xe0, 0x56, 0x2c, 0x2f, 0x00,
  0xc4, 0x7b, 0x5b, 0x64, 0xcc, 0xe7, 0xab, 0xf4, 0xad, 0xf5, 0x01, 0x82, 0x05
]);
pub const SPEC_4aa24f5b2229: BindingSpec = BindingSpec::new(
  ID_4aa24f5b2229,
  BindingKind::Direct,
  ABI_4aa24f5b2229,
  super::layouts_016::Layout_e91dd13b72fa
);
impl Binding for Binding_4aa24f5b2229 {
  const SPEC: BindingSpec = SPEC_4aa24f5b2229;
}

pub struct Binding_4af68388c269;
pub const ID_4af68388c269: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentRetainerTask",
  "OpenRetainerTaskResult",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRetainerTask.OpenRetainerTaskResult(FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface*,FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentRetainerTask.Data*)"
);
pub const ABI_4af68388c269: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x2e, 0x96, 0x89, 0x5c, 0x7d, 0x99, 0x90, 0x7d, 0xba, 0x17, 0x9a, 0x45, 0x48, 0xdb, 0xc9, 0x4e, 0xb1, 0x09,
  0x00, 0xf9, 0x90, 0xe7, 0x5e, 0xf4, 0xbd, 0xed, 0x46, 0xf9, 0xbd, 0x80, 0xfd
]);
pub const SPEC_4af68388c269: BindingSpec = BindingSpec::new(
  ID_4af68388c269,
  BindingKind::Direct,
  ABI_4af68388c269,
  super::layouts_016::Layout_e4a6cf1d6880
);
impl Binding for Binding_4af68388c269 {
  const SPEC: BindingSpec = SPEC_4af68388c269;
}

pub struct Binding_5af77d0d0b81;
pub const ID_5af77d0d0b81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentReturn",
  "Return",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentReturn.Return"
);
pub const ABI_5af77d0d0b81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x6f, 0x98, 0xa8, 0x6e, 0x50, 0x0f, 0xaf, 0x47, 0x58, 0xe3, 0x1a, 0xa0, 0xdf, 0xe1, 0xe7, 0x7b, 0x45, 0x2f,
  0x2f, 0x30, 0x6e, 0x5a, 0xdb, 0x6c, 0xaf, 0x3d, 0x6b, 0xcb, 0x7f, 0xd4, 0xc3
]);
pub const SPEC_5af77d0d0b81: BindingSpec = BindingSpec::new(
  ID_5af77d0d0b81,
  BindingKind::Direct,
  ABI_5af77d0d0b81,
  super::layouts_016::Layout_19f84dea5284
);
impl Binding for Binding_5af77d0d0b81 {
  const SPEC: BindingSpec = SPEC_5af77d0d0b81;
}

pub struct Binding_6cf11644b05f;
pub const ID_6cf11644b05f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentSalvage",
  "ItemListRefresh",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentSalvage.ItemListRefresh(System.Boolean)"
);
pub const ABI_6cf11644b05f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x39, 0xf0, 0xa8, 0xe3, 0xb3, 0x87, 0x35, 0x4a, 0x4e, 0x21, 0xb4, 0xd0, 0x7c, 0xd0, 0x00, 0x9d, 0x8e, 0x75,
  0x41, 0x90, 0xe5, 0x13, 0xc8, 0x7e, 0x45, 0xc0, 0x42, 0x58, 0x1c, 0xc9, 0x0c
]);
pub const SPEC_6cf11644b05f: BindingSpec = BindingSpec::new(
  ID_6cf11644b05f,
  BindingKind::Direct,
  ABI_6cf11644b05f,
  super::layouts_016::Layout_119ca6e4afcf
);
impl Binding for Binding_6cf11644b05f {
  const SPEC: BindingSpec = SPEC_6cf11644b05f;
}

pub struct Binding_fb6c8b6ba7d4;
pub const ID_fb6c8b6ba7d4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentSalvage",
  "SalvageItem",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentSalvage.SalvageItem(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.Int32,System.Byte)"
);
pub const ABI_fb6c8b6ba7d4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xef, 0x88, 0x6b, 0xa9, 0x5b, 0x5e, 0x4d, 0xc7, 0xb9, 0xc7, 0x49, 0xa2, 0x8a, 0x81, 0x4e, 0xb9, 0xb0, 0x9a, 0x30,
  0xbb, 0x21, 0x0d, 0x18, 0xec, 0x1b, 0x9f, 0xb1, 0x3f, 0xd4, 0xf7, 0x3b, 0x9f
]);
pub const SPEC_fb6c8b6ba7d4: BindingSpec = BindingSpec::new(
  ID_fb6c8b6ba7d4,
  BindingKind::Direct,
  ABI_fb6c8b6ba7d4,
  super::layouts_016::Layout_119ca6e4afcf
);
impl Binding for Binding_fb6c8b6ba7d4 {
  const SPEC: BindingSpec = SPEC_fb6c8b6ba7d4;
}

pub struct Binding_177f77bd1d56;
pub const ID_177f77bd1d56: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTelepotTown",
  "TeleportToAetheryte",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTelepotTown.TeleportToAetheryte(System.Byte)"
);
pub const ABI_177f77bd1d56: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x2c, 0x40, 0x24, 0x2b, 0x05, 0x82, 0xbb, 0x81, 0x63, 0xbc, 0xc0, 0xc4, 0x74, 0x3a, 0x71, 0xde, 0x73, 0x4f,
  0x29, 0x81, 0x42, 0x47, 0x53, 0x8e, 0x66, 0xc6, 0xcc, 0xbb, 0x1a, 0xfc, 0xb6
]);
pub const SPEC_177f77bd1d56: BindingSpec = BindingSpec::new(
  ID_177f77bd1d56,
  BindingKind::Direct,
  ABI_177f77bd1d56,
  super::layouts_016::Layout_88b40a00dd48
);
impl Binding for Binding_177f77bd1d56 {
  const SPEC: BindingSpec = SPEC_177f77bd1d56;
}

pub struct Binding_54c5a9f29fe6;
pub const ID_54c5a9f29fe6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTofuList",
  "ContextMenuOptions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTofuList.ContextMenuOptions(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*,System.UInt32,System.UInt32)"
);
pub const ABI_54c5a9f29fe6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xfb, 0x37, 0x9c, 0x09, 0xe5, 0x44, 0x75, 0x1d, 0x2a, 0xd2, 0x50, 0xd7, 0x94, 0x75, 0x2a, 0x73, 0xbd, 0xea, 0x11,
  0x18, 0x7c, 0x21, 0x27, 0x30, 0x75, 0x98, 0x5d, 0x89, 0xeb, 0x5f, 0x5f, 0x4a
]);
pub const SPEC_54c5a9f29fe6: BindingSpec = BindingSpec::new(
  ID_54c5a9f29fe6,
  BindingKind::Direct,
  ABI_54c5a9f29fe6,
  super::layouts_016::Layout_ff483a2cbc95
);
impl Binding for Binding_54c5a9f29fe6 {
  const SPEC: BindingSpec = SPEC_54c5a9f29fe6;
}

pub struct Binding_9809b2d8af30;
pub const ID_9809b2d8af30: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "AddItemQuantity",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.AddItemQuantity(FFXIVClientStructs.FFXIV.Client.Game.InventoryItem*,System.UInt32)"
);
pub const ABI_9809b2d8af30: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0x96, 0xc6, 0x1d, 0x73, 0x37, 0xbb, 0x38, 0xfa, 0x61, 0xb8, 0x94, 0x8a, 0x59, 0x69, 0x87, 0xa8, 0x3a, 0xf2,
  0x56, 0x01, 0xaf, 0x57, 0x55, 0x5a, 0xf8, 0x61, 0x30, 0xdc, 0x64, 0x98, 0x19
]);
pub const SPEC_9809b2d8af30: BindingSpec = BindingSpec::new(
  ID_9809b2d8af30,
  BindingKind::Direct,
  ABI_9809b2d8af30,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_9809b2d8af30 {
  const SPEC: BindingSpec = SPEC_9809b2d8af30;
}

pub struct Binding_32607ca43d91;
pub const ID_32607ca43d91: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "Confirm",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.Confirm~System.Boolean"
);
pub const ABI_32607ca43d91: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x50, 0x6c, 0xa4, 0xea, 0x7f, 0xf2, 0xb3, 0x6d, 0x57, 0x1b, 0x70, 0x39, 0xf1, 0x5f, 0xe5, 0x71, 0xf2, 0x18, 0xdc,
  0xeb, 0x0b, 0x36, 0x1c, 0x4b, 0x03, 0x01, 0x9b, 0xef, 0x98, 0x70, 0xfa, 0x4b
]);
pub const SPEC_32607ca43d91: BindingSpec = BindingSpec::new(
  ID_32607ca43d91,
  BindingKind::Direct,
  ABI_32607ca43d91,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_32607ca43d91 {
  const SPEC: BindingSpec = SPEC_32607ca43d91;
}

pub struct Binding_90a7b73d06fd;
pub const ID_90a7b73d06fd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "GetSlotsRemaining",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.GetSlotsRemaining~System.UInt32"
);
pub const ABI_90a7b73d06fd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xbe, 0x77, 0x3d, 0xaa, 0x9e, 0xbb, 0x9f, 0x96, 0xa6, 0x44, 0xe9, 0xe7, 0xb7, 0xe9, 0x04, 0x81, 0x7d, 0x03,
  0x5a, 0x22, 0x9e, 0xda, 0x22, 0xd5, 0x9d, 0xd5, 0x6e, 0x7d, 0xb5, 0x5a, 0x7a
]);
pub const SPEC_90a7b73d06fd: BindingSpec = BindingSpec::new(
  ID_90a7b73d06fd,
  BindingKind::Direct,
  ABI_90a7b73d06fd,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_90a7b73d06fd {
  const SPEC: BindingSpec = SPEC_90a7b73d06fd;
}

pub struct Binding_cb64d6ae5948;
pub const ID_cb64d6ae5948: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "Open",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.Open(System.Boolean,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkModuleInterface.AtkEventInterface*)"
);
pub const ABI_cb64d6ae5948: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbb, 0x90, 0x64, 0x38, 0x56, 0x99, 0xa7, 0x3b, 0x5e, 0x52, 0x61, 0x44, 0xc9, 0x01, 0x01, 0x83, 0xb1, 0x7f, 0x3a,
  0x63, 0x86, 0xff, 0x86, 0x37, 0x6c, 0x1f, 0xff, 0x75, 0x46, 0x25, 0xd7, 0x59
]);
pub const SPEC_cb64d6ae5948: BindingSpec = BindingSpec::new(
  ID_cb64d6ae5948,
  BindingKind::Direct,
  ABI_cb64d6ae5948,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_cb64d6ae5948 {
  const SPEC: BindingSpec = SPEC_cb64d6ae5948;
}

pub struct Binding_9e0130a14dfe;
pub const ID_9e0130a14dfe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "RefreshAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.RefreshAddon"
);
pub const ABI_9e0130a14dfe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xee, 0xce, 0xa3, 0xe5, 0x97, 0xe5, 0x0e, 0xdd, 0x37, 0x6f, 0x11, 0xe2, 0xe8, 0xfe, 0x55, 0xa6, 0x8e, 0xb4, 0x1d,
  0x3d, 0x47, 0xc8, 0xb4, 0xc1, 0x46, 0xcf, 0x59, 0x9c, 0x0e, 0x13, 0x2a, 0xf6
]);
pub const SPEC_9e0130a14dfe: BindingSpec = BindingSpec::new(
  ID_9e0130a14dfe,
  BindingKind::Direct,
  ABI_9e0130a14dfe,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_9e0130a14dfe {
  const SPEC: BindingSpec = SPEC_9e0130a14dfe;
}

pub struct Binding_6f4c9f5f207a;
pub const ID_6f4c9f5f207a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTradeMultiple",
  "RemoveSlot",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTradeMultiple.RemoveSlot(System.UInt32)"
);
pub const ABI_6f4c9f5f207a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x02, 0x52, 0xdb, 0xe5, 0xf5, 0x24, 0xa9, 0xa8, 0xc8, 0x72, 0x8e, 0xbe, 0x2b, 0x0e, 0x0c, 0x03, 0x6d, 0x86, 0xb8,
  0xe7, 0xfd, 0xbd, 0x02, 0x77, 0xa1, 0x57, 0x9c, 0xcc, 0x53, 0x3c, 0x9d, 0x34
]);
pub const SPEC_6f4c9f5f207a: BindingSpec = BindingSpec::new(
  ID_6f4c9f5f207a,
  BindingKind::Direct,
  ABI_6f4c9f5f207a,
  super::layouts_016::Layout_811263cf85ab
);
impl Binding for Binding_6f4c9f5f207a {
  const SPEC: BindingSpec = SPEC_6f4c9f5f207a;
}

pub struct Binding_b486360a640b;
pub const ID_b486360a640b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentTryon",
  "TryOn",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentTryon.TryOn(System.UInt32,System.UInt32,System.Byte,System.Byte,System.UInt32,System.Boolean)~System.Boolean"
);
pub const ABI_b486360a640b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0x52, 0x47, 0xc5, 0x4f, 0xdd, 0xbe, 0xc6, 0x5e, 0x6d, 0x2b, 0x7a, 0xb4, 0xfa, 0x84, 0x28, 0xe6, 0x7e, 0x80,
  0xda, 0xbc, 0xcf, 0x9f, 0x2d, 0xe5, 0x74, 0xd3, 0x78, 0xbb, 0x14, 0xb3, 0x17
]);
pub const SPEC_b486360a640b: BindingSpec = BindingSpec::new(
  ID_b486360a640b,
  BindingKind::Direct,
  ABI_b486360a640b,
  super::layouts_016::Layout_982d5cc63990
);
impl Binding for Binding_b486360a640b {
  const SPEC: BindingSpec = SPEC_b486360a640b;
}

pub struct Binding_5757dbb78e17;
pub const ID_5757dbb78e17: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "GetBasicMissions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.GetBasicMissions(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.MissionEntry}*)~System.Boolean"
);
pub const ABI_5757dbb78e17: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x90, 0xd9, 0x57, 0xae, 0xbd, 0x3e, 0x7a, 0xfa, 0x54, 0xf0, 0x46, 0x8c, 0x7b, 0x8f, 0x3f, 0x2c, 0x62, 0x6d, 0x5b,
  0xdb, 0xe3, 0x34, 0x70, 0x22, 0xf0, 0xe3, 0x12, 0x9e, 0x31, 0x4b, 0x03, 0xd7
]);
pub const SPEC_5757dbb78e17: BindingSpec = BindingSpec::new(
  ID_5757dbb78e17,
  BindingKind::Direct,
  ABI_5757dbb78e17,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_5757dbb78e17 {
  const SPEC: BindingSpec = SPEC_5757dbb78e17;
}

pub struct Binding_0516f71b358b;
pub const ID_0516f71b358b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "GetCriticalMissions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.GetCriticalMissions(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.MissionEntry}*)~System.Boolean"
);
pub const ABI_0516f71b358b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x61, 0x96, 0x9c, 0x7f, 0xee, 0xb0, 0x3f, 0x02, 0xf6, 0xde, 0xcf, 0x0e, 0xc6, 0xda, 0xec, 0xe2, 0x8b, 0x1a, 0xfa,
  0x07, 0x69, 0xea, 0xbe, 0x9e, 0x05, 0xf1, 0x04, 0xbe, 0x91, 0x0c, 0x56, 0x53
]);
pub const SPEC_0516f71b358b: BindingSpec = BindingSpec::new(
  ID_0516f71b358b,
  BindingKind::Direct,
  ABI_0516f71b358b,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_0516f71b358b {
  const SPEC: BindingSpec = SPEC_0516f71b358b;
}

pub struct Binding_c1713defbc32;
pub const ID_c1713defbc32: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "GetMasterMissions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.GetMasterMissions(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.MissionEntry}*)~System.Boolean"
);
pub const ABI_c1713defbc32: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x66, 0xd3, 0xc3, 0xc0, 0x1f, 0xed, 0x67, 0x8f, 0xe6, 0x7a, 0x9c, 0xff, 0x47, 0xdf, 0x50, 0x65, 0x73, 0x1f, 0x8b,
  0x0c, 0xd5, 0xae, 0x4f, 0xd0, 0x3d, 0x23, 0x9b, 0xf6, 0xe4, 0xd9, 0xe9, 0x58
]);
pub const SPEC_c1713defbc32: BindingSpec = BindingSpec::new(
  ID_c1713defbc32,
  BindingKind::Direct,
  ABI_c1713defbc32,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_c1713defbc32 {
  const SPEC: BindingSpec = SPEC_c1713defbc32;
}

pub struct Binding_fd0a95b827b2;
pub const ID_fd0a95b827b2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "GetMissionLog",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.GetMissionLog(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.MissionEntry}*)~System.Boolean"
);
pub const ABI_fd0a95b827b2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xcd, 0x20, 0x20, 0x14, 0x0e, 0x11, 0xd9, 0xf7, 0x10, 0xb8, 0xaf, 0x82, 0xe2, 0x65, 0x31, 0xc0, 0x9a, 0x24, 0x08,
  0xb2, 0xc2, 0x93, 0x8c, 0x99, 0x48, 0xa2, 0x30, 0xfe, 0x83, 0xe3, 0x3e, 0xf2
]);
pub const SPEC_fd0a95b827b2: BindingSpec = BindingSpec::new(
  ID_fd0a95b827b2,
  BindingKind::Direct,
  ABI_fd0a95b827b2,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_fd0a95b827b2 {
  const SPEC: BindingSpec = SPEC_fd0a95b827b2;
}

pub struct Binding_98a2eeaeb6a1;
pub const ID_98a2eeaeb6a1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "GetProvisionalMissions",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.GetProvisionalMissions(FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.MissionEntry}*)~System.Boolean"
);
pub const ABI_98a2eeaeb6a1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0xe9, 0x52, 0x2d, 0xe7, 0x75, 0x18, 0xbe, 0x7a, 0x4d, 0xd7, 0x9f, 0x11, 0x40, 0x06, 0x85, 0xaa, 0x70, 0x24,
  0x53, 0x51, 0x22, 0x8b, 0x03, 0xf3, 0x00, 0x46, 0xe3, 0x40, 0x4a, 0xef, 0x01
]);
pub const SPEC_98a2eeaeb6a1: BindingSpec = BindingSpec::new(
  ID_98a2eeaeb6a1,
  BindingKind::Direct,
  ABI_98a2eeaeb6a1,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_98a2eeaeb6a1 {
  const SPEC: BindingSpec = SPEC_98a2eeaeb6a1;
}

pub struct Binding_084c3497fcfc;
pub const ID_084c3497fcfc: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "JobIndexToClassJobId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.JobIndexToClassJobId(System.Byte)~System.Byte"
);
pub const ABI_084c3497fcfc: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0x01, 0x9e, 0xac, 0x61, 0x7f, 0xaf, 0x19, 0x21, 0x36, 0xea, 0x68, 0x6c, 0x06, 0x2f, 0x6f, 0xc6, 0x7f, 0xd1,
  0x88, 0x8c, 0x11, 0xf3, 0x01, 0x46, 0xd8, 0xbf, 0x5c, 0x1b, 0x04, 0x1f, 0x41
]);
pub const SPEC_084c3497fcfc: BindingSpec = BindingSpec::new(
  ID_084c3497fcfc,
  BindingKind::Direct,
  ABI_084c3497fcfc,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_084c3497fcfc {
  const SPEC: BindingSpec = SPEC_084c3497fcfc;
}

pub struct Binding_8658a36fb67d;
pub const ID_8658a36fb67d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWKSMission",
  "StartMission",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWKSMission.StartMission(System.UInt16)"
);
pub const ABI_8658a36fb67d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0xb4, 0x94, 0x02, 0x94, 0x0f, 0x40, 0x64, 0xc1, 0x61, 0x5a, 0x37, 0x21, 0xc4, 0x34, 0x6c, 0xd5, 0xe8, 0xd9,
  0x5b, 0x28, 0x25, 0xb4, 0xeb, 0xfd, 0xd2, 0xc6, 0xa0, 0xfd, 0xa6, 0xf2, 0x91
]);
pub const SPEC_8658a36fb67d: BindingSpec = BindingSpec::new(
  ID_8658a36fb67d,
  BindingKind::Direct,
  ABI_8658a36fb67d,
  super::layouts_016::Layout_6dae1bb429df
);
impl Binding for Binding_8658a36fb67d {
  const SPEC: BindingSpec = SPEC_8658a36fb67d;
}

pub struct Binding_3af31902914e;
pub const ID_3af31902914e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentWorldTravel",
  "SetupWorldTravelInfo",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentWorldTravel.SetupWorldTravelInfo(System.UInt16,System.UInt16)"
);
pub const ABI_3af31902914e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x5d, 0x24, 0x4c, 0x34, 0x6e, 0x0b, 0xe0, 0x1c, 0xc5, 0x95, 0xb8, 0xf4, 0x3b, 0xff, 0x4b, 0x4b, 0xa4, 0x71,
  0x14, 0xd8, 0x67, 0x1f, 0xa7, 0x48, 0x17, 0x7d, 0xfb, 0xaa, 0xe0, 0xbd, 0x9f
]);
pub const SPEC_3af31902914e: BindingSpec = BindingSpec::new(
  ID_3af31902914e,
  BindingKind::Direct,
  ABI_3af31902914e,
  super::layouts_016::Layout_2c5e4e4f7b4b
);
impl Binding for Binding_3af31902914e {
  const SPEC: BindingSpec = SPEC_3af31902914e;
}

pub struct Binding_9bd3e20bbb16;
pub const ID_9bd3e20bbb16: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "HandlePetListPacket",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.HandlePetListPacket(System.IntPtr)"
);
pub const ABI_9bd3e20bbb16: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd7, 0xec, 0xdc, 0x0b, 0x8e, 0x87, 0xf1, 0xe1, 0xf8, 0x18, 0x10, 0x54, 0xc7, 0x49, 0x42, 0x90, 0xeb, 0x8a, 0x21,
  0xd1, 0x6c, 0x1c, 0xde, 0x07, 0xb2, 0xd6, 0x6d, 0xd0, 0xce, 0x43, 0x1f, 0xd7
]);
pub const SPEC_9bd3e20bbb16: BindingSpec = BindingSpec::new(
  ID_9bd3e20bbb16,
  BindingKind::Direct,
  ABI_9bd3e20bbb16,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_9bd3e20bbb16 {
  const SPEC: BindingSpec = SPEC_9bd3e20bbb16;
}

pub struct Binding_ac6d509ce981;
pub const ID_ac6d509ce981: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "IsPetMirageUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.IsPetMirageUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_ac6d509ce981: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x49, 0xe2, 0x8f, 0x04, 0xb5, 0xa9, 0x1b, 0xd6, 0xfd, 0x1d, 0x24, 0x65, 0xb2, 0x47, 0x24, 0xa3, 0x74, 0x36, 0x2e,
  0xfb, 0xc0, 0xeb, 0x5e, 0x7a, 0x99, 0x85, 0xea, 0x90, 0xd1, 0x57, 0x18, 0xc2
]);
pub const SPEC_ac6d509ce981: BindingSpec = BindingSpec::new(
  ID_ac6d509ce981,
  BindingKind::Direct,
  ABI_ac6d509ce981,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_ac6d509ce981 {
  const SPEC: BindingSpec = SPEC_ac6d509ce981;
}

pub struct Binding_98f647298ee0;
pub const ID_98f647298ee0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "IsPetUnlocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.IsPetUnlocked(System.UInt32)~System.Boolean"
);
pub const ABI_98f647298ee0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x87, 0x44, 0xd5, 0x5c, 0xf4, 0x33, 0x0b, 0xe0, 0xd0, 0xaf, 0xc4, 0xe1, 0x97, 0x6d, 0xf0, 0x8d, 0x02, 0x31, 0x77,
  0x64, 0xba, 0x0d, 0xb2, 0x1b, 0xaf, 0xb0, 0x4b, 0xb5, 0x9b, 0x65, 0x3d, 0x71
]);
pub const SPEC_98f647298ee0: BindingSpec = BindingSpec::new(
  ID_98f647298ee0,
  BindingKind::Direct,
  ABI_98f647298ee0,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_98f647298ee0 {
  const SPEC: BindingSpec = SPEC_98f647298ee0;
}

pub struct Binding_fca734921cb6;
pub const ID_fca734921cb6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "OpenAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.OpenAddon(System.Int32)"
);
pub const ABI_fca734921cb6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x46, 0xa3, 0x99, 0xc9, 0xda, 0xb2, 0x50, 0x5e, 0x73, 0x49, 0x3d, 0x2e, 0x95, 0xa0, 0xb9, 0x20, 0x53, 0x6d, 0x5f,
  0x89, 0xe9, 0x0d, 0x73, 0xc6, 0x2d, 0x12, 0x21, 0x6f, 0x8a, 0x9e, 0x61, 0x2b
]);
pub const SPEC_fca734921cb6: BindingSpec = BindingSpec::new(
  ID_fca734921cb6,
  BindingKind::Direct,
  ABI_fca734921cb6,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_fca734921cb6 {
  const SPEC: BindingSpec = SPEC_fca734921cb6;
}

pub struct Binding_b55cae8ceb79;
pub const ID_b55cae8ceb79: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "RebuildPetList",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.RebuildPetList"
);
pub const ABI_b55cae8ceb79: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6d, 0x55, 0x96, 0x93, 0x87, 0x28, 0x0e, 0x54, 0xd8, 0xcb, 0xf4, 0x66, 0xca, 0xd4, 0xc3, 0xcc, 0x1b, 0x81, 0x98,
  0xb7, 0x29, 0x75, 0x29, 0xe1, 0xa3, 0xb2, 0x05, 0x72, 0x3b, 0xb6, 0xa4, 0xcf
]);
pub const SPEC_b55cae8ceb79: BindingSpec = BindingSpec::new(
  ID_b55cae8ceb79,
  BindingKind::Direct,
  ABI_b55cae8ceb79,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_b55cae8ceb79 {
  const SPEC: BindingSpec = SPEC_b55cae8ceb79;
}

pub struct Binding_4fe644dcdb31;
pub const ID_4fe644dcdb31: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMMonsterNotebook",
  "ToggleActivePetAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMMonsterNotebook.ToggleActivePetAddon"
);
pub const ABI_4fe644dcdb31: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0x51, 0x6c, 0x86, 0xa7, 0xb2, 0x24, 0x00, 0xf8, 0xf3, 0x12, 0x5f, 0xed, 0x18, 0xf6, 0x45, 0x18, 0x16, 0x55,
  0x69, 0x5a, 0xfc, 0x87, 0x77, 0x19, 0x2d, 0xe8, 0xba, 0x63, 0xe3, 0xec, 0xa4
]);
pub const SPEC_4fe644dcdb31: BindingSpec = BindingSpec::new(
  ID_4fe644dcdb31,
  BindingKind::Direct,
  ABI_4fe644dcdb31,
  super::layouts_016::Layout_3244e6b2b8fc
);
impl Binding for Binding_4fe644dcdb31 {
  const SPEC: BindingSpec = SPEC_4fe644dcdb31;
}

pub struct Binding_d9bacb44e94e;
pub const ID_d9bacb44e94e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "ApplyPetSelection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.ApplyPetSelection"
);
pub const ABI_d9bacb44e94e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x64, 0x9f, 0x2f, 0x4f, 0x74, 0xa0, 0x68, 0xef, 0xb5, 0xb2, 0xa9, 0xbf, 0x42, 0xaa, 0x62, 0x6d, 0x92, 0x1f,
  0xcc, 0x2b, 0xca, 0x10, 0xb4, 0x32, 0x79, 0x41, 0x79, 0x33, 0x1e, 0xf5, 0x6c
]);
pub const SPEC_d9bacb44e94e: BindingSpec = BindingSpec::new(
  ID_d9bacb44e94e,
  BindingKind::Direct,
  ABI_d9bacb44e94e,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_d9bacb44e94e {
  const SPEC: BindingSpec = SPEC_d9bacb44e94e;
}

pub struct Binding_62961fc0715f;
pub const ID_62961fc0715f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "ClosePetListAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.ClosePetListAddon"
);
pub const ABI_62961fc0715f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0x7b, 0xf9, 0x08, 0x69, 0xb4, 0x7d, 0xee, 0xcd, 0xfb, 0xb8, 0x3f, 0x90, 0x14, 0xf5, 0xef, 0x0c, 0xa4, 0xb3,
  0x76, 0xde, 0xbb, 0xd4, 0xfa, 0xc2, 0x9c, 0xee, 0x38, 0xb8, 0x65, 0x61, 0xbd
]);
pub const SPEC_62961fc0715f: BindingSpec = BindingSpec::new(
  ID_62961fc0715f,
  BindingKind::Direct,
  ABI_62961fc0715f,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_62961fc0715f {
  const SPEC: BindingSpec = SPEC_62961fc0715f;
}

pub struct Binding_0a6045a9a362;
pub const ID_0a6045a9a362: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "ConfirmSelection",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.ConfirmSelection(FFXIVClientStructs.FFXIV.Component.GUI.AtkValue*)~System.Boolean"
);
pub const ABI_0a6045a9a362: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x94, 0xfd, 0xd4, 0x63, 0x25, 0x0e, 0xcc, 0x22, 0xa9, 0x04, 0x4f, 0x69, 0x77, 0xb7, 0xde, 0x89, 0x66, 0xd3, 0x13,
  0xda, 0x77, 0x9d, 0xf4, 0x60, 0x6f, 0xe6, 0x6e, 0x1c, 0xe4, 0xbc, 0x9b, 0xef
]);
pub const SPEC_0a6045a9a362: BindingSpec = BindingSpec::new(
  ID_0a6045a9a362,
  BindingKind::Direct,
  ABI_0a6045a9a362,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_0a6045a9a362 {
  const SPEC: BindingSpec = SPEC_0a6045a9a362;
}

pub struct Binding_84e3790be9c4;
pub const ID_84e3790be9c4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "GetPetHealth",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.GetPetHealth(System.UInt32,System.Byte)~System.UInt32"
);
pub const ABI_84e3790be9c4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd5, 0xc9, 0xe5, 0x35, 0xf8, 0xe3, 0x80, 0x2e, 0xb8, 0x19, 0x7d, 0x43, 0xbf, 0x61, 0xe9, 0x25, 0xb1, 0x70, 0x42,
  0xa6, 0xd5, 0x76, 0x7d, 0xd5, 0xf8, 0x1a, 0x5c, 0xae, 0x69, 0xac, 0x34, 0x22
]);
pub const SPEC_84e3790be9c4: BindingSpec = BindingSpec::new(
  ID_84e3790be9c4,
  BindingKind::Direct,
  ABI_84e3790be9c4,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_84e3790be9c4 {
  const SPEC: BindingSpec = SPEC_84e3790be9c4;
}

pub struct Binding_e8fcb5192ce2;
pub const ID_e8fcb5192ce2: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "GetSyncedRank",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.GetSyncedRank(System.UInt32)~System.UInt32"
);
pub const ABI_e8fcb5192ce2: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3c, 0x1f, 0xba, 0xc4, 0x57, 0x43, 0xde, 0xd7, 0xce, 0x8c, 0xe9, 0xd1, 0xd1, 0x27, 0xef, 0x92, 0xba, 0xe0, 0x20,
  0x71, 0xa8, 0xcf, 0xfa, 0x13, 0x72, 0x29, 0xf6, 0xfd, 0x53, 0x7a, 0x80, 0x48
]);
pub const SPEC_e8fcb5192ce2: BindingSpec = BindingSpec::new(
  ID_e8fcb5192ce2,
  BindingKind::Direct,
  ABI_e8fcb5192ce2,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_e8fcb5192ce2 {
  const SPEC: BindingSpec = SPEC_e8fcb5192ce2;
}

pub struct Binding_fd90ca8afd9c;
pub const ID_fd90ca8afd9c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "GetTeamSize",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.GetTeamSize~System.UInt32"
);
pub const ABI_fd90ca8afd9c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6e, 0x99, 0x49, 0xd9, 0xd3, 0xd3, 0x4e, 0x55, 0xf8, 0x1a, 0xaa, 0x2d, 0x77, 0x68, 0x78, 0xd4, 0x82, 0xc1, 0xf2,
  0x7c, 0xfe, 0xb3, 0x01, 0x35, 0xb3, 0x01, 0xad, 0x33, 0xef, 0x3b, 0x35, 0x8f
]);
pub const SPEC_fd90ca8afd9c: BindingSpec = BindingSpec::new(
  ID_fd90ca8afd9c,
  BindingKind::Direct,
  ABI_fd90ca8afd9c,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_fd90ca8afd9c {
  const SPEC: BindingSpec = SPEC_fd90ca8afd9c;
}

pub struct Binding_70cf4f6db166;
pub const ID_70cf4f6db166: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "HasUnlockedPets",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.HasUnlockedPets~System.Boolean"
);
pub const ABI_70cf4f6db166: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x79, 0xb1, 0x92, 0x25, 0x6e, 0xd1, 0xb3, 0x18, 0x3b, 0x86, 0xc9, 0x3b, 0xdb, 0xfd, 0xac, 0xa7, 0x38, 0xa8, 0x79,
  0xd9, 0xe3, 0xd5, 0x26, 0xd6, 0xef, 0x9b, 0xfc, 0xaa, 0x91, 0xfb, 0xbc, 0x0a
]);
pub const SPEC_70cf4f6db166: BindingSpec = BindingSpec::new(
  ID_70cf4f6db166,
  BindingKind::Direct,
  ABI_70cf4f6db166,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_70cf4f6db166 {
  const SPEC: BindingSpec = SPEC_70cf4f6db166;
}

pub struct Binding_d66bbd736075;
pub const ID_d66bbd736075: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "IsPetAvailable",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.IsPetAvailable(System.UInt32)~System.Boolean"
);
pub const ABI_d66bbd736075: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x7b, 0x20, 0x54, 0x6e, 0x1d, 0xc9, 0x1c, 0xb7, 0xd2, 0x59, 0xaf, 0x4a, 0xb9, 0x99, 0xfb, 0x1f, 0x3f, 0xd1, 0xfc,
  0xee, 0x3a, 0x68, 0xf9, 0x1c, 0x44, 0x3e, 0xeb, 0xda, 0x66, 0x00, 0x7e, 0xda
]);
pub const SPEC_d66bbd736075: BindingSpec = BindingSpec::new(
  ID_d66bbd736075,
  BindingKind::Direct,
  ABI_d66bbd736075,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_d66bbd736075 {
  const SPEC: BindingSpec = SPEC_d66bbd736075;
}

pub struct Binding_996ae0c62867;
pub const ID_996ae0c62867: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "IsPetOverSyncedRank",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.IsPetOverSyncedRank(System.UInt32)~System.Boolean"
);
pub const ABI_996ae0c62867: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x86, 0xe6, 0x54, 0xdb, 0x7f, 0x20, 0x70, 0x84, 0xdf, 0xf7, 0xb7, 0xf5, 0x6e, 0x3f, 0xbb, 0x30, 0xcc, 0x8b, 0x86,
  0x2a, 0xc4, 0x22, 0x8f, 0xd3, 0xfd, 0xf6, 0x8d, 0x1f, 0xa1, 0xe9, 0x1b, 0x49
]);
pub const SPEC_996ae0c62867: BindingSpec = BindingSpec::new(
  ID_996ae0c62867,
  BindingKind::Direct,
  ABI_996ae0c62867,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_996ae0c62867 {
  const SPEC: BindingSpec = SPEC_996ae0c62867;
}

pub struct Binding_d9d868dc1291;
pub const ID_d9d868dc1291: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "OpenPetListAddon",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.OpenPetListAddon(System.Int32)"
);
pub const ABI_d9d868dc1291: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd4, 0x73, 0xdc, 0xf8, 0xaa, 0xe4, 0x68, 0x74, 0xb2, 0x61, 0xc7, 0x5a, 0x03, 0x7b, 0x73, 0xe5, 0xe2, 0x99, 0xfb,
  0x94, 0x06, 0x1f, 0xf6, 0x1c, 0x15, 0x05, 0x31, 0x78, 0xb0, 0x78, 0xca, 0x34
]);
pub const SPEC_d9d868dc1291: BindingSpec = BindingSpec::new(
  ID_d9d868dc1291,
  BindingKind::Direct,
  ABI_d9d868dc1291,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_d9d868dc1291 {
  const SPEC: BindingSpec = SPEC_d9d868dc1291;
}

pub struct Binding_d106031fd8a7;
pub const ID_d106031fd8a7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "TogglePet",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.TogglePet(System.UInt32)"
);
pub const ABI_d106031fd8a7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x8c, 0xca, 0xe5, 0xfa, 0x30, 0x33, 0x05, 0x59, 0xd3, 0xde, 0x9b, 0x8f, 0xb4, 0x74, 0x37, 0x5c, 0x3b, 0x03, 0x4a,
  0xc3, 0x10, 0xd3, 0x20, 0x00, 0x4d, 0xad, 0xd4, 0x5e, 0xe9, 0x4a, 0x67, 0xda
]);
pub const SPEC_d106031fd8a7: BindingSpec = BindingSpec::new(
  ID_d106031fd8a7,
  BindingKind::Direct,
  ABI_d106031fd8a7,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_d106031fd8a7 {
  const SPEC: BindingSpec = SPEC_d106031fd8a7;
}

pub struct Binding_5d9b71001704;
pub const ID_5d9b71001704: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentXBMPetParty",
  "UpdatePetsHealth",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentXBMPetParty.UpdatePetsHealth(System.Byte)"
);
pub const ABI_5d9b71001704: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0xc6, 0xbd, 0x29, 0xac, 0x86, 0xfc, 0xb5, 0x52, 0x50, 0xed, 0x74, 0x56, 0xbf, 0xc4, 0xdf, 0xa4, 0x45, 0x8a,
  0xbb, 0xf0, 0x61, 0x5c, 0x4c, 0x85, 0x51, 0x88, 0x5d, 0xe6, 0xea, 0x1d, 0x04
]);
pub const SPEC_5d9b71001704: BindingSpec = BindingSpec::new(
  ID_5d9b71001704,
  BindingKind::Direct,
  ABI_5d9b71001704,
  super::layouts_016::Layout_27707520eb1a
);
impl Binding for Binding_5d9b71001704 {
  const SPEC: BindingSpec = SPEC_5d9b71001704;
}

pub struct Binding_44a870653d0f;
pub const ID_44a870653d0f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "CharaSelectCharacterEntry",
  "IsInDifferentRegion",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterEntry.IsInDifferentRegion~System.Boolean"
);
pub const ABI_44a870653d0f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x83, 0x74, 0x67, 0xc9, 0x6a, 0x51, 0x1b, 0x92, 0x88, 0x8a, 0x8c, 0x4e, 0xb7, 0xc6, 0xe5, 0xf3, 0xeb, 0x2a, 0xa9,
  0xf0, 0x30, 0x84, 0xfc, 0xb3, 0xd5, 0xf2, 0xc2, 0x9e, 0x7d, 0x91, 0x29, 0x11
]);
pub const SPEC_44a870653d0f: BindingSpec = BindingSpec::new(
  ID_44a870653d0f,
  BindingKind::Direct,
  ABI_44a870653d0f,
  super::layouts_016::Layout_807634e23ae1
);
impl Binding for Binding_44a870653d0f {
  const SPEC: BindingSpec = SPEC_44a870653d0f;
}

pub struct Binding_456a497b851d;
pub const ID_456a497b851d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "CharaSelectCharacterEntry",
  "IsNotLocked",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterEntry.IsNotLocked~System.Boolean"
);
pub const ABI_456a497b851d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x39, 0x7d, 0x4d, 0x52, 0x6a, 0x72, 0x87, 0x34, 0xf1, 0xab, 0xb9, 0xf9, 0xe3, 0x48, 0x69, 0x64, 0x34, 0x8b, 0x7d,
  0xf2, 0x66, 0x77, 0x6f, 0xb1, 0xd1, 0x56, 0x5a, 0x18, 0x56, 0x94, 0x89, 0xac
]);
pub const SPEC_456a497b851d: BindingSpec = BindingSpec::new(
  ID_456a497b851d,
  BindingKind::Direct,
  ABI_456a497b851d,
  super::layouts_016::Layout_807634e23ae1
);
impl Binding for Binding_456a497b851d {
  const SPEC: BindingSpec = SPEC_456a497b851d;
}

pub struct Binding_4b2ab2d9b089;
pub const ID_4b2ab2d9b089: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "CharaSelectCharacterList",
  "CleanupCharacters",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterList.CleanupCharacters"
);
pub const ABI_4b2ab2d9b089: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb6, 0xc3, 0xc1, 0x36, 0x1a, 0xcd, 0xa1, 0xd5, 0x70, 0x20, 0xf6, 0xe3, 0x8e, 0x32, 0x14, 0x0a, 0x59, 0x28, 0x24,
  0x7f, 0x5a, 0x37, 0xfe, 0x24, 0xff, 0xbb, 0xee, 0xaf, 0x7c, 0x32, 0x45, 0xbc
]);
pub const SPEC_4b2ab2d9b089: BindingSpec = BindingSpec::new(
  ID_4b2ab2d9b089,
  BindingKind::Direct,
  ABI_4b2ab2d9b089,
  super::layouts_016::Layout_0719ab01e995
);
impl Binding for Binding_4b2ab2d9b089 {
  const SPEC: BindingSpec = SPEC_4b2ab2d9b089;
}

pub struct Binding_5838613c1c74;
pub const ID_5838613c1c74: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "CharaSelectCharacterList",
  "GetCurrentCharacter",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterList.GetCurrentCharacter~FFXIVClientStructs.FFXIV.Client.Game.Character.Character*"
);
pub const ABI_5838613c1c74: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x53, 0x59, 0x15, 0x9b, 0x4c, 0xdf, 0x7a, 0xf0, 0x77, 0x04, 0xef, 0x6b, 0xa8, 0x39, 0xe0, 0xac, 0x96, 0x73, 0x34,
  0x37, 0x32, 0x51, 0xa7, 0x8c, 0xb9, 0x4a, 0x5c, 0x6e, 0xce, 0xb7, 0x9c, 0x76
]);
pub const SPEC_5838613c1c74: BindingSpec = BindingSpec::new(
  ID_5838613c1c74,
  BindingKind::Static,
  ABI_5838613c1c74,
  super::layouts_016::Layout_0719ab01e995
);
impl Binding for Binding_5838613c1c74 {
  const SPEC: BindingSpec = SPEC_5838613c1c74;
}

pub struct Binding_9941631c6de7;
pub const ID_9941631c6de7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "CharaSelectCharacterList",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterList.Instance~FFXIVClientStructs.FFXIV.Client.UI.Agent.CharaSelectCharacterList*"
);
pub const ABI_9941631c6de7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2e, 0x4c, 0xf2, 0x8d, 0x12, 0xf0, 0x33, 0xe1, 0x7d, 0xf2, 0xaa, 0x50, 0x5a, 0x62, 0x90, 0x0e, 0xc9, 0xbb, 0x91,
  0x6d, 0x48, 0x87, 0xce, 0x9f, 0xe3, 0x8d, 0xe7, 0xba, 0x9d, 0x89, 0x17, 0x28
]);
pub const SPEC_9941631c6de7: BindingSpec = BindingSpec::new(
  ID_9941631c6de7,
  BindingKind::Static,
  ABI_9941631c6de7,
  super::layouts_016::Layout_0719ab01e995
);
impl Binding for Binding_9941631c6de7 {
  const SPEC: BindingSpec = SPEC_9941631c6de7;
}

pub struct Binding_558dfd4d240a;
pub const ID_558dfd4d240a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "Status",
  "ProcessStatuses",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.HudStatus.Status.ProcessStatuses(System.Int32,System.Int32,System.Int32,FFXIVClientStructs.FFXIV.Client.Game.StatusManager*,FFXIVClientStructs.FFXIV.Client.Game.UI.PlayerState*,System.Char,System.Char,System.Char,System.IntPtr,System.Int32)~System.UInt32"
);
pub const ABI_558dfd4d240a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe1, 0xde, 0xc8, 0x22, 0xcb, 0x61, 0x5b, 0x19, 0x7c, 0xdf, 0x68, 0x26, 0x0d, 0x2f, 0x68, 0x9c, 0xb3, 0x18, 0xab,
  0x27, 0xf5, 0x04, 0x42, 0xb9, 0xd3, 0x34, 0x69, 0x3a, 0xa6, 0xfe, 0x76, 0xa3
]);
pub const SPEC_558dfd4d240a: BindingSpec = BindingSpec::new(
  ID_558dfd4d240a,
  BindingKind::Direct,
  ABI_558dfd4d240a,
  super::layouts_017::Layout_d687cf16633b
);
impl Binding for Binding_558dfd4d240a {
  const SPEC: BindingSpec = SPEC_558dfd4d240a;
}
