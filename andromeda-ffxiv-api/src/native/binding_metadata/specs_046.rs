#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallbackContract, CallingConvention, HiddenReturn,
  ReceiverPlacement, ValueCarrier
};

pub struct Binding_ae1bed0c6c04;
pub const ID_ae1bed0c6c04: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleButtonPress",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleButtonPress(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkInputData*,System.Int32)~System.Boolean"
);
pub const ABI_ae1bed0c6c04: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xab, 0x9c, 0x4b, 0xa1, 0x90, 0xc9, 0xb4, 0x7f, 0x80, 0xa2, 0xe6, 0x4c, 0x1f, 0x1c, 0x84, 0x81, 0xf4, 0x8a, 0x26,
  0x82, 0xd3, 0x19, 0xb4, 0x4d, 0xac, 0xac, 0xdb, 0x0b, 0x98, 0xa2, 0xe4, 0x36
]);
pub const SPEC_ae1bed0c6c04: BindingSpec = BindingSpec::new(
  ID_ae1bed0c6c04,
  BindingKind::Direct,
  ABI_ae1bed0c6c04,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_ae1bed0c6c04 {
  const SPEC: BindingSpec = SPEC_ae1bed0c6c04;
}

pub struct Binding_c5d6a935a195;
pub const ID_c5d6a935a195: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleFocusStart",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleFocusStart(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkFocusData*)~System.Boolean"
);
pub const ABI_c5d6a935a195: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x64, 0x6b, 0xaa, 0x51, 0x6f, 0x46, 0xac, 0xe4, 0x8c, 0x36, 0xf2, 0xf0, 0xe4, 0x50, 0x4f, 0x42, 0x48, 0x2a, 0x24,
  0x5d, 0x9e, 0x2c, 0xe9, 0xc1, 0x1e, 0x41, 0x82, 0x67, 0x69, 0x87, 0x4b, 0x4c
]);
pub const SPEC_c5d6a935a195: BindingSpec = BindingSpec::new(
  ID_c5d6a935a195,
  BindingKind::Direct,
  ABI_c5d6a935a195,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_c5d6a935a195 {
  const SPEC: BindingSpec = SPEC_c5d6a935a195;
}

pub struct Binding_4a1d343152ff;
pub const ID_4a1d343152ff: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleFocusStop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleFocusStop(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkFocusData*)~System.Boolean"
);
pub const ABI_4a1d343152ff: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc5, 0xc3, 0x4c, 0x75, 0x50, 0x2e, 0x74, 0x2b, 0x97, 0xda, 0x22, 0xe2, 0xe6, 0xee, 0x30, 0x85, 0x6e, 0xb7, 0xe6,
  0xb9, 0x20, 0xad, 0x97, 0xf8, 0x07, 0x82, 0xb3, 0xee, 0x91, 0x16, 0x9a, 0xc9
]);
pub const SPEC_4a1d343152ff: BindingSpec = BindingSpec::new(
  ID_4a1d343152ff,
  BindingKind::Direct,
  ABI_4a1d343152ff,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_4a1d343152ff {
  const SPEC: BindingSpec = SPEC_4a1d343152ff;
}

pub struct Binding_b52e8f961fc0;
pub const ID_b52e8f961fc0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleInput",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleInput(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkInputData*,System.UInt32,FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*)~System.Boolean"
);
pub const ABI_b52e8f961fc0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x9c, 0x22, 0x97, 0xf9, 0x31, 0x4a, 0x23, 0xf4, 0x5f, 0x52, 0x01, 0x74, 0x8d, 0x50, 0x89, 0x30, 0x6a, 0xaa,
  0xbc, 0xd6, 0xc3, 0xc2, 0x2a, 0x7d, 0x95, 0x87, 0x35, 0x1b, 0x2b, 0x96, 0x2b
]);
pub const SPEC_b52e8f961fc0: BindingSpec = BindingSpec::new(
  ID_b52e8f961fc0,
  BindingKind::Direct,
  ABI_b52e8f961fc0,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_b52e8f961fc0 {
  const SPEC: BindingSpec = SPEC_b52e8f961fc0;
}

pub struct Binding_873ca67d3ceb;
pub const ID_873ca67d3ceb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleMouseDown",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleMouseDown(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*)~System.Boolean"
);
pub const ABI_873ca67d3ceb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa0, 0x9a, 0x23, 0xcf, 0xa8, 0x52, 0xe1, 0xdc, 0x49, 0xef, 0x0a, 0x88, 0xe3, 0x5b, 0xa5, 0x9c, 0x73, 0x69, 0x65,
  0x63, 0x2e, 0x01, 0x86, 0x35, 0xdf, 0x4b, 0x95, 0x85, 0x65, 0x5a, 0x0e, 0xc3
]);
pub const SPEC_873ca67d3ceb: BindingSpec = BindingSpec::new(
  ID_873ca67d3ceb,
  BindingKind::Direct,
  ABI_873ca67d3ceb,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_873ca67d3ceb {
  const SPEC: BindingSpec = SPEC_873ca67d3ceb;
}

pub struct Binding_5cc985de246b;
pub const ID_5cc985de246b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleMouseUp",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleMouseUp(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*,System.Int32,System.Int32)~System.Boolean"
);
pub const ABI_5cc985de246b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc8, 0x3c, 0x1b, 0x34, 0xc9, 0x6b, 0x7d, 0x34, 0x43, 0x66, 0x3a, 0xa3, 0x9e, 0x58, 0xeb, 0xec, 0x21, 0x07, 0x6a,
  0x4d, 0xf5, 0xb8, 0x06, 0x3b, 0x4c, 0xdb, 0xb1, 0xa9, 0x15, 0x87, 0x69, 0xc3
]);
pub const SPEC_5cc985de246b: BindingSpec = BindingSpec::new(
  ID_5cc985de246b,
  BindingKind::Direct,
  ABI_5cc985de246b,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_5cc985de246b {
  const SPEC: BindingSpec = SPEC_5cc985de246b;
}

pub struct Binding_2162ccb14229;
pub const ID_2162ccb14229: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "HandleMouseWheel",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.HandleMouseWheel(FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData.AtkMouseData*)~System.Boolean"
);
pub const ABI_2162ccb14229: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb1, 0x45, 0xd7, 0x9c, 0x24, 0x7c, 0x15, 0xdc, 0x05, 0x05, 0xdc, 0xff, 0x0c, 0x4c, 0x26, 0x81, 0x0a, 0x67, 0x9c,
  0x69, 0x08, 0xc3, 0xfe, 0xae, 0x09, 0x5c, 0x83, 0x73, 0x53, 0x4f, 0x7c, 0x9e
]);
pub const SPEC_2162ccb14229: BindingSpec = BindingSpec::new(
  ID_2162ccb14229,
  BindingKind::Direct,
  ABI_2162ccb14229,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_2162ccb14229 {
  const SPEC: BindingSpec = SPEC_2162ccb14229;
}

pub struct Binding_3b7d63d9ab9d;
pub const ID_3b7d63d9ab9d: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "IsItemVisible",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.IsItemVisible(System.Int32,System.Boolean)~System.Boolean"
);
pub const ABI_3b7d63d9ab9d: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x59, 0xd3, 0x38, 0x5a, 0xd5, 0x3a, 0xa3, 0xf5, 0x5f, 0x55, 0xab, 0x4a, 0x2b, 0x6d, 0xb2, 0xdf, 0x79, 0x29, 0x99,
  0x5a, 0x02, 0xf9, 0x59, 0x69, 0x39, 0xa1, 0xcf, 0x7f, 0x8f, 0x43, 0x68, 0x6a
]);
pub const SPEC_3b7d63d9ab9d: BindingSpec = BindingSpec::new(
  ID_3b7d63d9ab9d,
  BindingKind::Virtual,
  ABI_3b7d63d9ab9d,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_3b7d63d9ab9d {
  const SPEC: BindingSpec = SPEC_3b7d63d9ab9d;
}

pub struct Binding_6f3d22086411;
pub const ID_6f3d22086411: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "IsScrollBarBeingDragged",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.IsScrollBarBeingDragged~System.Boolean"
);
pub const ABI_6f3d22086411: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd9, 0x7a, 0xb5, 0xf0, 0xa0, 0x10, 0x40, 0xaf, 0x80, 0x86, 0xba, 0xc5, 0x64, 0x4e, 0x06, 0x4f, 0xa3, 0x98, 0xa6,
  0xe0, 0xf1, 0x96, 0x5d, 0x96, 0x7c, 0x70, 0x31, 0xde, 0x56, 0x67, 0xf6, 0x81
]);
pub const SPEC_6f3d22086411: BindingSpec = BindingSpec::new(
  ID_6f3d22086411,
  BindingKind::Direct,
  ABI_6f3d22086411,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_6f3d22086411 {
  const SPEC: BindingSpec = SPEC_6f3d22086411;
}

pub struct Binding_64af88bd60e4;
pub const ID_64af88bd60e4: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "RecalculateVisibleItems",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.RecalculateVisibleItems(System.Boolean)"
);
pub const ABI_64af88bd60e4: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x78, 0x62, 0xc8, 0x4f, 0x29, 0x35, 0x17, 0x42, 0xc2, 0xa5, 0x0a, 0xd2, 0x9d, 0x46, 0x38, 0x9f, 0xcf, 0xbb, 0xdd,
  0x31, 0x6c, 0xa0, 0x3d, 0xeb, 0x32, 0x7d, 0xd8, 0x3b, 0x7c, 0x49, 0x10, 0xb0
]);
pub const SPEC_64af88bd60e4: BindingSpec = BindingSpec::new(
  ID_64af88bd60e4,
  BindingKind::Virtual,
  ABI_64af88bd60e4,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_64af88bd60e4 {
  const SPEC: BindingSpec = SPEC_64af88bd60e4;
}

pub struct Binding_52e0c557ca81;
pub const ID_52e0c557ca81: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "ScrollToItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.ScrollToItem(System.Int16)"
);
pub const ABI_52e0c557ca81: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa1, 0x30, 0xe2, 0xef, 0x4c, 0x47, 0x0c, 0x61, 0x6b, 0x22, 0x7a, 0xad, 0x36, 0xc7, 0x66, 0xc3, 0x6f, 0x01, 0x35,
  0x88, 0x87, 0xe7, 0x81, 0x12, 0x5c, 0x27, 0xa4, 0xb8, 0x02, 0x6c, 0x0f, 0xf6
]);
pub const SPEC_52e0c557ca81: BindingSpec = BindingSpec::new(
  ID_52e0c557ca81,
  BindingKind::Virtual,
  ABI_52e0c557ca81,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_52e0c557ca81 {
  const SPEC: BindingSpec = SPEC_52e0c557ca81;
}

pub struct Binding_0fbc8288cad3;
pub const ID_0fbc8288cad3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SelectItem",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SelectItem(System.Int32,System.Boolean)"
);
pub const ABI_0fbc8288cad3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x36, 0x3c, 0x95, 0x3c, 0x6b, 0x31, 0xce, 0x0a, 0x5c, 0xc1, 0x30, 0x04, 0x3b, 0x4a, 0x56, 0x59, 0x4d, 0xf6, 0xdf,
  0xa1, 0xf4, 0x92, 0x33, 0xb2, 0x2f, 0xd4, 0x97, 0x9c, 0xde, 0x51, 0x5e, 0xf8
]);
pub const SPEC_0fbc8288cad3: BindingSpec = BindingSpec::new(
  ID_0fbc8288cad3,
  BindingKind::Virtual,
  ABI_0fbc8288cad3,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_0fbc8288cad3 {
  const SPEC: BindingSpec = SPEC_0fbc8288cad3;
}

pub struct Binding_f715dca22423;
pub const ID_f715dca22423: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetDragDropPayloadData",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetDragDropPayloadData(System.UInt32,System.Int32,System.Int32)"
);
pub const ABI_f715dca22423: AbiContract = AbiContract::new(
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
  0x41, 0x3f, 0x5a, 0xc1, 0x53, 0xdc, 0x43, 0x3c, 0x6d, 0xb2, 0x2a, 0xa0, 0x16, 0xaf, 0x49, 0x7d, 0xe1, 0xc7, 0xdf,
  0x1a, 0x7e, 0x03, 0x05, 0xa1, 0xf2, 0x1e, 0xd4, 0x92, 0x0c, 0xdf, 0xb3, 0x4a
]);
pub const SPEC_f715dca22423: BindingSpec = BindingSpec::new(
  ID_f715dca22423,
  BindingKind::Direct,
  ABI_f715dca22423,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_f715dca22423 {
  const SPEC: BindingSpec = SPEC_f715dca22423;
}

pub struct Binding_665236970452;
pub const ID_665236970452: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemCount(System.Int16)"
);
pub const ABI_665236970452: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x33, 0xf6, 0x98, 0xfd, 0x2c, 0x90, 0x94, 0x16, 0x70, 0x3c, 0x67, 0x55, 0xd2, 0x22, 0x2c, 0x8c, 0x86, 0x64, 0xcd,
  0x42, 0x80, 0x48, 0xba, 0xbc, 0x84, 0xb3, 0x53, 0xc1, 0xc0, 0xe5, 0xa5, 0x68
]);
pub const SPEC_665236970452: BindingSpec = BindingSpec::new(
  ID_665236970452,
  BindingKind::Direct,
  ABI_665236970452,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_665236970452 {
  const SPEC: BindingSpec = SPEC_665236970452;
}

pub struct Binding_8f35d3766dd7;
pub const ID_8f35d3766dd7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemDisabledState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemDisabledState(System.Int32,System.Boolean)"
);
pub const ABI_8f35d3766dd7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd0, 0x03, 0x51, 0x03, 0x8b, 0x28, 0xca, 0x10, 0x5e, 0xd0, 0x70, 0x12, 0xb0, 0xb9, 0x54, 0xe9, 0xc8, 0x8e, 0x93,
  0xe9, 0x0a, 0xe7, 0xce, 0xd9, 0xd3, 0xce, 0x93, 0x19, 0x57, 0x0d, 0xb5, 0xf4
]);
pub const SPEC_8f35d3766dd7: BindingSpec = BindingSpec::new(
  ID_8f35d3766dd7,
  BindingKind::Virtual,
  ABI_8f35d3766dd7,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_8f35d3766dd7 {
  const SPEC: BindingSpec = SPEC_8f35d3766dd7;
}

pub struct Binding_3f5908b164fe;
pub const ID_3f5908b164fe: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemHighlightedState",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemHighlightedState(System.Int32,System.Boolean,System.Boolean)"
);
pub const ABI_3f5908b164fe: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xad, 0xf3, 0xb4, 0xb2, 0x64, 0x9a, 0x96, 0x70, 0x8b, 0x2f, 0xfa, 0xdd, 0xda, 0x00, 0xe5, 0xa3, 0x04, 0xa7, 0xe2,
  0x9e, 0x3e, 0x4b, 0x3d, 0xfc, 0x2f, 0x58, 0xd3, 0xcb, 0xca, 0x8b, 0x3a, 0xb6
]);
pub const SPEC_3f5908b164fe: BindingSpec = BindingSpec::new(
  ID_3f5908b164fe,
  BindingKind::Virtual,
  ABI_3f5908b164fe,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_3f5908b164fe {
  const SPEC: BindingSpec = SPEC_3f5908b164fe;
}

pub struct Binding_32cb88d0ca2c;
pub const ID_32cb88d0ca2c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemIcon",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemIcon(System.Int32,System.UInt32)"
);
pub const ABI_32cb88d0ca2c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32), ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x19, 0xc3, 0x07, 0xf3, 0x5b, 0x58, 0x6b, 0xb7, 0x14, 0x3d, 0x56, 0xab, 0x09, 0x8d, 0x07, 0x28, 0x93, 0x98, 0xdb,
  0x82, 0xb4, 0x36, 0x7c, 0xeb, 0x4a, 0x0e, 0x74, 0xc6, 0xa5, 0x59, 0x4f, 0xb3
]);
pub const SPEC_32cb88d0ca2c: BindingSpec = BindingSpec::new(
  ID_32cb88d0ca2c,
  BindingKind::Direct,
  ABI_32cb88d0ca2c,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_32cb88d0ca2c {
  const SPEC: BindingSpec = SPEC_32cb88d0ca2c;
}

pub struct Binding_600df466b085;
pub const ID_600df466b085: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemLabels",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemLabels(System.Int16,InteropGenerator.Runtime.CStringPointer*,System.Boolean)"
);
pub const ABI_600df466b085: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x5e, 0xf1, 0x8d, 0x5a, 0x92, 0x17, 0xf7, 0x9c, 0x9a, 0xd6, 0xf5, 0x25, 0x7a, 0x2d, 0xcc, 0x38, 0x98, 0x04,
  0x6b, 0xf0, 0xbd, 0x65, 0x70, 0x40, 0x3a, 0x5d, 0xb4, 0x73, 0xce, 0x67, 0x1f
]);
pub const SPEC_600df466b085: BindingSpec = BindingSpec::new(
  ID_600df466b085,
  BindingKind::Direct,
  ABI_600df466b085,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_600df466b085 {
  const SPEC: BindingSpec = SPEC_600df466b085;
}

pub struct Binding_d68e8aa513ca;
pub const ID_d68e8aa513ca: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetItemRendererFlags",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetItemRendererFlags(System.UInt32,System.Boolean,System.UInt32)"
);
pub const ABI_d68e8aa513ca: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xe9, 0x60, 0x89, 0x3e, 0xcd, 0xc4, 0x89, 0x3b, 0x44, 0x00, 0x89, 0x49, 0xec, 0xd4, 0xd0, 0x41, 0x5d, 0xfe, 0xf6,
  0xb3, 0x8f, 0xda, 0x2f, 0x8c, 0x03, 0x1f, 0xe7, 0xbc, 0x39, 0x0d, 0xe7, 0xac
]);
pub const SPEC_d68e8aa513ca: BindingSpec = BindingSpec::new(
  ID_d68e8aa513ca,
  BindingKind::Direct,
  ABI_d68e8aa513ca,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_d68e8aa513ca {
  const SPEC: BindingSpec = SPEC_d68e8aa513ca;
}

pub struct Binding_700694fc2be1;
pub const ID_700694fc2be1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetSize(System.UInt16,System.UInt16)"
);
pub const ABI_700694fc2be1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x44, 0x07, 0xde, 0x4e, 0xbb, 0x9a, 0x10, 0xc7, 0x76, 0xf0, 0xc9, 0x3e, 0xf1, 0x6c, 0x98, 0x10, 0x22, 0x3e, 0x64,
  0x31, 0xe3, 0x24, 0x05, 0x77, 0xab, 0x15, 0x6d, 0x08, 0x40, 0x87, 0x5b, 0x82
]);
pub const SPEC_700694fc2be1: BindingSpec = BindingSpec::new(
  ID_700694fc2be1,
  BindingKind::Direct,
  ABI_700694fc2be1,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_700694fc2be1 {
  const SPEC: BindingSpec = SPEC_700694fc2be1;
}

pub struct Binding_e5ce2be61c3b;
pub const ID_e5ce2be61c3b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetVisibleColumnCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetVisibleColumnCount(System.Int16)"
);
pub const ABI_e5ce2be61c3b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd6, 0x05, 0xd1, 0x67, 0x1f, 0xcf, 0xed, 0x9b, 0x62, 0x62, 0x17, 0xce, 0x04, 0x1c, 0xd5, 0x6a, 0xe1, 0xed, 0x0c,
  0x02, 0x5b, 0x6e, 0xfc, 0xf6, 0xe0, 0x27, 0x96, 0x86, 0x20, 0x24, 0x6a, 0x64
]);
pub const SPEC_e5ce2be61c3b: BindingSpec = BindingSpec::new(
  ID_e5ce2be61c3b,
  BindingKind::Direct,
  ABI_e5ce2be61c3b,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_e5ce2be61c3b {
  const SPEC: BindingSpec = SPEC_e5ce2be61c3b;
}

pub struct Binding_68da08c6253c;
pub const ID_68da08c6253c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetVisibleRowCount",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetVisibleRowCount(System.Int16)"
);
pub const ABI_68da08c6253c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x08, 0x6e, 0xf9, 0xd1, 0xcf, 0xca, 0xb1, 0x0e, 0x44, 0xdb, 0x08, 0xb8, 0xc2, 0x0d, 0x77, 0x11, 0x21, 0x81, 0x9d,
  0xd0, 0x1f, 0xca, 0xba, 0xaf, 0xf8, 0xfa, 0x44, 0x0d, 0xda, 0xf2, 0xf6, 0x7a
]);
pub const SPEC_68da08c6253c: BindingSpec = BindingSpec::new(
  ID_68da08c6253c,
  BindingKind::Direct,
  ABI_68da08c6253c,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_68da08c6253c {
  const SPEC: BindingSpec = SPEC_68da08c6253c;
}

pub struct Binding_e8bd47b09dc0;
pub const ID_e8bd47b09dc0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "SetupRenderer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.SetupRenderer(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator*,FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.ColumnNodeInfo*,System.Byte,System.UInt32)"
);
pub const ABI_e8bd47b09dc0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x91, 0x3e, 0x16, 0x96, 0x6d, 0xa2, 0xc8, 0xec, 0x53, 0x99, 0xa4, 0xbf, 0x7c, 0x83, 0x66, 0x40, 0xf5, 0x75, 0xb3,
  0xfb, 0x4d, 0x88, 0x1d, 0xd4, 0xa9, 0xf2, 0x64, 0x06, 0x2b, 0x2e, 0x09, 0xa1
]);
pub const SPEC_e8bd47b09dc0: BindingSpec = BindingSpec::new(
  ID_e8bd47b09dc0,
  BindingKind::Direct,
  ABI_e8bd47b09dc0,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_e8bd47b09dc0 {
  const SPEC: BindingSpec = SPEC_e8bd47b09dc0;
}

pub struct Binding_b1f9c62e3166;
pub const ID_b1f9c62e3166: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "ToggleDroppingDisabled",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.ToggleDroppingDisabled(System.Boolean)"
);
pub const ABI_b1f9c62e3166: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0x6e, 0xcc, 0x8d, 0x20, 0x2e, 0x88, 0xfd, 0xb4, 0xc8, 0xfd, 0xce, 0x5a, 0x19, 0x3d, 0x91, 0x84, 0xf1, 0xc3,
  0xc6, 0x27, 0x05, 0x8d, 0x66, 0x0a, 0x54, 0x96, 0x1c, 0x70, 0xdc, 0x98, 0x9e
]);
pub const SPEC_b1f9c62e3166: BindingSpec = BindingSpec::new(
  ID_b1f9c62e3166,
  BindingKind::Direct,
  ABI_b1f9c62e3166,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_b1f9c62e3166 {
  const SPEC: BindingSpec = SPEC_b1f9c62e3166;
}

pub struct Binding_a25bbdbc8ceb;
pub const ID_a25bbdbc8ceb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "ToggleScrollBarVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.ToggleScrollBarVisibility(System.Boolean)"
);
pub const ABI_a25bbdbc8ceb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x85, 0x8d, 0xfd, 0x7f, 0xcb, 0x8a, 0xa7, 0xc5, 0x10, 0x0b, 0x93, 0x26, 0xe1, 0x65, 0x4e, 0x14, 0x04, 0x26, 0xfc,
  0xed, 0x4b, 0xf0, 0x21, 0x11, 0x61, 0xcc, 0x63, 0x0e, 0x47, 0x12, 0xc0, 0xe8
]);
pub const SPEC_a25bbdbc8ceb: BindingSpec = BindingSpec::new(
  ID_a25bbdbc8ceb,
  BindingKind::Direct,
  ABI_a25bbdbc8ceb,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_a25bbdbc8ceb {
  const SPEC: BindingSpec = SPEC_a25bbdbc8ceb;
}

pub struct Binding_d8650bb9c1d0;
pub const ID_d8650bb9c1d0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "ToggleScrollSnapping",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.ToggleScrollSnapping(System.Boolean)"
);
pub const ABI_d8650bb9c1d0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5e, 0x07, 0x70, 0x09, 0x10, 0xce, 0x12, 0x1b, 0x6f, 0xb2, 0x4c, 0x47, 0x32, 0x2e, 0xfc, 0x39, 0xae, 0x39, 0x72,
  0x09, 0x8d, 0xe3, 0x17, 0xe1, 0x24, 0x6e, 0xc2, 0x98, 0x0f, 0xc4, 0x61, 0xdb
]);
pub const SPEC_d8650bb9c1d0: BindingSpec = BindingSpec::new(
  ID_d8650bb9c1d0,
  BindingKind::Direct,
  ABI_d8650bb9c1d0,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_d8650bb9c1d0 {
  const SPEC: BindingSpec = SPEC_d8650bb9c1d0;
}

pub struct Binding_fcdf8deb1570;
pub const ID_fcdf8deb1570: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentList",
  "UpdateListItems",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentList.UpdateListItems"
);
pub const ABI_fcdf8deb1570: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2f, 0x5b, 0x91, 0xf9, 0x6b, 0xe6, 0x9a, 0xa8, 0x57, 0x40, 0x74, 0x74, 0x08, 0x84, 0xc3, 0x00, 0x15, 0x1b, 0x41,
  0xff, 0x19, 0xbb, 0xf3, 0xf3, 0xb0, 0xa3, 0x50, 0x37, 0x72, 0xde, 0x4c, 0x02
]);
pub const SPEC_fcdf8deb1570: BindingSpec = BindingSpec::new(
  ID_fcdf8deb1570,
  BindingKind::Virtual,
  ABI_fcdf8deb1570,
  super::layouts_021::Layout_34611b3a1dc7
);
impl Binding for Binding_fcdf8deb1570 {
  const SPEC: BindingSpec = SPEC_fcdf8deb1570;
}

pub struct Binding_8e5febea2865;
pub const ID_8e5febea2865: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentListItemPopulator",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.Ctor(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*,)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator*"
);
pub const ABI_8e5febea2865: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[CallbackContract::new(
  1,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0xa4, 0x8c, 0x1a, 0x90, 0x3f, 0x52, 0x1b, 0x9a, 0xeb, 0xec, 0x36, 0x3e, 0xce, 0x10, 0x7b, 0x2e, 0x4e, 0x57, 0xbd,
  0xce, 0xff, 0x62, 0x2f, 0x22, 0x04, 0xb0, 0x22, 0x23, 0x90, 0xfc, 0xa0, 0x9d
]);
pub const SPEC_8e5febea2865: BindingSpec = BindingSpec::new(
  ID_8e5febea2865,
  BindingKind::Direct,
  ABI_8e5febea2865,
  super::layouts_021::Layout_daa16d553aa4
);
impl Binding for Binding_8e5febea2865 {
  const SPEC: BindingSpec = SPEC_8e5febea2865;
}

pub struct Binding_1cec16566660;
pub const ID_1cec16566660: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentListItemPopulator",
  "CtorWithRenderer",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator.CtorWithRenderer(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener*,)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemPopulator*"
);
pub const ABI_1cec16566660: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer],
  ValueCarrier::Pointer
)
.with_callbacks(&[CallbackContract::new(
  1,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)])
.with_compiled_contract_hash([
  0x11, 0x1b, 0x0a, 0x88, 0x3a, 0xdd, 0x97, 0xb0, 0xc1, 0x98, 0x32, 0xfd, 0x3a, 0x20, 0x0c, 0x1a, 0x2f, 0xdb, 0x8d,
  0x78, 0xff, 0x1f, 0x1b, 0xdc, 0x8c, 0xa0, 0xd7, 0x9a, 0xce, 0x3f, 0xe1, 0x66
]);
pub const SPEC_1cec16566660: BindingSpec = BindingSpec::new(
  ID_1cec16566660,
  BindingKind::Direct,
  ABI_1cec16566660,
  super::layouts_021::Layout_daa16d553aa4
);
impl Binding for Binding_1cec16566660 {
  const SPEC: BindingSpec = SPEC_1cec16566660;
}

pub struct Binding_c2334dc53902;
pub const ID_c2334dc53902: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentListItemRenderer",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer*"
);
pub const ABI_c2334dc53902: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x61, 0x23, 0x04, 0x7c, 0xc2, 0xf6, 0x62, 0x3b, 0x12, 0x20, 0xec, 0xa8, 0xf9, 0x1c, 0xd3, 0xac, 0x59, 0xfe,
  0x86, 0x03, 0x80, 0x88, 0xae, 0x7f, 0xdd, 0xa8, 0xb3, 0xdb, 0xc6, 0x15, 0x4c
]);
pub const SPEC_c2334dc53902: BindingSpec = BindingSpec::new(
  ID_c2334dc53902,
  BindingKind::Direct,
  ABI_c2334dc53902,
  super::layouts_021::Layout_941b011dec49
);
impl Binding for Binding_c2334dc53902 {
  const SPEC: BindingSpec = SPEC_c2334dc53902;
}

pub struct Binding_b28c8e199598;
pub const ID_b28c8e199598: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentListItemRenderer",
  "StartDragDrop",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentListItemRenderer.StartDragDrop(System.Int32,System.UInt32,System.Int32)~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentDragDrop*"
);
pub const ABI_b28c8e199598: AbiContract = AbiContract::new(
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
  0x71, 0xb2, 0xaa, 0x10, 0xad, 0x54, 0x87, 0x1d, 0x36, 0x17, 0x75, 0xe3, 0xff, 0xa1, 0x95, 0x5c, 0xe0, 0x4c, 0xed,
  0xef, 0x09, 0xfb, 0xa5, 0x60, 0x05, 0x49, 0x39, 0x7f, 0x49, 0x9a, 0x29, 0x40
]);
pub const SPEC_b28c8e199598: BindingSpec = BindingSpec::new(
  ID_b28c8e199598,
  BindingKind::Direct,
  ABI_b28c8e199598,
  super::layouts_021::Layout_941b011dec49
);
impl Binding for Binding_b28c8e199598 {
  const SPEC: BindingSpec = SPEC_b28c8e199598;
}

pub struct Binding_93d4d01ee1a3;
pub const ID_93d4d01ee1a3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentMap",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap*"
);
pub const ABI_93d4d01ee1a3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xce, 0xe6, 0x0b, 0xca, 0x7f, 0x43, 0xfe, 0xb2, 0xfc, 0x9f, 0xd3, 0xa1, 0x92, 0x02, 0xee, 0x09, 0xbc, 0xf5, 0xca,
  0x69, 0x81, 0x2c, 0x44, 0x16, 0x3b, 0x6d, 0x99, 0x61, 0xbd, 0xf2, 0xd6, 0x80
]);
pub const SPEC_93d4d01ee1a3: BindingSpec = BindingSpec::new(
  ID_93d4d01ee1a3,
  BindingKind::Direct,
  ABI_93d4d01ee1a3,
  super::layouts_021::Layout_03fc8ae9288c
);
impl Binding for Binding_93d4d01ee1a3 {
  const SPEC: BindingSpec = SPEC_93d4d01ee1a3;
}

pub struct Binding_f5899b0a481f;
pub const ID_f5899b0a481f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentMap",
  "SetMapOffset",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap.SetMapOffset(System.Single,System.Single)"
);
pub const ABI_f5899b0a481f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0x15, 0xd8, 0xff, 0x91, 0x16, 0x3a, 0x54, 0xf7, 0x14, 0xce, 0x45, 0x51, 0x12, 0x02, 0xbd, 0x3b, 0x5f, 0x33,
  0x7a, 0xb1, 0x74, 0xe8, 0x54, 0xb8, 0x5c, 0x62, 0x03, 0x70, 0x39, 0xb6, 0x49
]);
pub const SPEC_f5899b0a481f: BindingSpec = BindingSpec::new(
  ID_f5899b0a481f,
  BindingKind::Direct,
  ABI_f5899b0a481f,
  super::layouts_021::Layout_03fc8ae9288c
);
impl Binding for Binding_f5899b0a481f {
  const SPEC: BindingSpec = SPEC_f5899b0a481f;
}

pub struct Binding_e740bb8e6ec6;
pub const ID_e740bb8e6ec6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentMap",
  "SetMapScale",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap.SetMapScale(System.Single)"
);
pub const ABI_e740bb8e6ec6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9d, 0xc1, 0x9e, 0x82, 0x87, 0x05, 0xac, 0x6b, 0xa1, 0xf9, 0x24, 0x20, 0xc2, 0x04, 0x6f, 0xaf, 0x08, 0x25, 0x4e,
  0xc9, 0xe9, 0xf1, 0xdf, 0xd1, 0x1f, 0x56, 0x01, 0x80, 0xd8, 0xa2, 0xd4, 0x50
]);
pub const SPEC_e740bb8e6ec6: BindingSpec = BindingSpec::new(
  ID_e740bb8e6ec6,
  BindingKind::Direct,
  ABI_e740bb8e6ec6,
  super::layouts_021::Layout_03fc8ae9288c
);
impl Binding for Binding_e740bb8e6ec6 {
  const SPEC: BindingSpec = SPEC_e740bb8e6ec6;
}

pub struct Binding_e4905401f947;
pub const ID_e4905401f947: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentMap",
  "SetMapSize",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentMap.SetMapSize(System.Single,System.Single)"
);
pub const ABI_e4905401f947: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Float(32), ValueCarrier::Float(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3a, 0x51, 0x45, 0x4c, 0x98, 0x15, 0xe8, 0xe5, 0x23, 0x77, 0x07, 0x3b, 0xba, 0x81, 0xd9, 0x9e, 0x01, 0x04, 0x74,
  0xd9, 0x74, 0x04, 0xa1, 0x26, 0x69, 0xcb, 0xd3, 0xa9, 0xc4, 0x0d, 0xf6, 0x26
]);
pub const SPEC_e4905401f947: BindingSpec = BindingSpec::new(
  ID_e4905401f947,
  BindingKind::Direct,
  ABI_e4905401f947,
  super::layouts_021::Layout_03fc8ae9288c
);
impl Binding for Binding_e4905401f947 {
  const SPEC: BindingSpec = SPEC_e4905401f947;
}

pub struct Binding_ac89d0234cdf;
pub const ID_ac89d0234cdf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentNumericInput",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput*"
);
pub const ABI_ac89d0234cdf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x8d, 0x1a, 0xae, 0xc8, 0x35, 0x31, 0x56, 0xb7, 0xef, 0x20, 0x47, 0xd4, 0x49, 0x3d, 0xb6, 0x65, 0x76, 0x5c,
  0x9a, 0x02, 0xd5, 0x13, 0x3d, 0x66, 0x85, 0xef, 0x63, 0x5e, 0xf0, 0x61, 0x22
]);
pub const SPEC_ac89d0234cdf: BindingSpec = BindingSpec::new(
  ID_ac89d0234cdf,
  BindingKind::Direct,
  ABI_ac89d0234cdf,
  super::layouts_021::Layout_00a7447e6bd9
);
impl Binding for Binding_ac89d0234cdf {
  const SPEC: BindingSpec = SPEC_ac89d0234cdf;
}

pub struct Binding_12afee581e3a;
pub const ID_12afee581e3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentNumericInput",
  "InnerSetValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput.InnerSetValue(System.Int32,System.Boolean,System.Boolean)"
);
pub const ABI_12afee581e3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdd, 0xf2, 0x2c, 0x2a, 0x11, 0x29, 0xdf, 0x4a, 0x2c, 0x98, 0xa4, 0xc3, 0x9a, 0xb7, 0x61, 0xfb, 0xd1, 0x7a, 0xeb,
  0xe2, 0x17, 0xd8, 0x3f, 0xd5, 0x96, 0x15, 0x5b, 0xa6, 0xe1, 0x4d, 0x51, 0x96
]);
pub const SPEC_12afee581e3a: BindingSpec = BindingSpec::new(
  ID_12afee581e3a,
  BindingKind::Direct,
  ABI_12afee581e3a,
  super::layouts_021::Layout_00a7447e6bd9
);
impl Binding for Binding_12afee581e3a {
  const SPEC: BindingSpec = SPEC_12afee581e3a;
}

pub struct Binding_ed02e517dbdd;
pub const ID_ed02e517dbdd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentNumericInput",
  "SetValue",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput.SetValue(System.Int32)"
);
pub const ABI_ed02e517dbdd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x5f, 0x5a, 0xb9, 0xaa, 0xe9, 0x8b, 0x5e, 0xd9, 0xaa, 0xc6, 0x6a, 0xa4, 0xc3, 0xd4, 0x06, 0xc1, 0x24, 0xa6, 0x50,
  0xe2, 0x20, 0xc8, 0x3e, 0x02, 0xd4, 0xb5, 0xa8, 0x3f, 0x72, 0xa9, 0x08, 0xc5
]);
pub const SPEC_ed02e517dbdd: BindingSpec = BindingSpec::new(
  ID_ed02e517dbdd,
  BindingKind::Direct,
  ABI_ed02e517dbdd,
  super::layouts_021::Layout_00a7447e6bd9
);
impl Binding for Binding_ed02e517dbdd {
  const SPEC: BindingSpec = SPEC_ed02e517dbdd;
}

pub struct Binding_8bc1cc126ffa;
pub const ID_8bc1cc126ffa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentNumericInput",
  "UpdateTextNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNumericInput.UpdateTextNode"
);
pub const ABI_8bc1cc126ffa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf4, 0x78, 0x67, 0xfc, 0xd4, 0x65, 0x50, 0x19, 0x0f, 0x06, 0x20, 0x0a, 0xff, 0x36, 0x7b, 0xb4, 0xb4, 0xeb, 0x00,
  0xb6, 0xf4, 0xd3, 0x3f, 0x96, 0xb9, 0xee, 0xbb, 0x5c, 0xb6, 0x22, 0xf1, 0x8d
]);
pub const SPEC_8bc1cc126ffa: BindingSpec = BindingSpec::new(
  ID_8bc1cc126ffa,
  BindingKind::Direct,
  ABI_8bc1cc126ffa,
  super::layouts_021::Layout_00a7447e6bd9
);
impl Binding for Binding_8bc1cc126ffa {
  const SPEC: BindingSpec = SPEC_8bc1cc126ffa;
}

pub struct Binding_bc5cd20991e0;
pub const ID_bc5cd20991e0: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentPortrait",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPortrait.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPortrait*"
);
pub const ABI_bc5cd20991e0: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x18, 0xf1, 0x12, 0x4f, 0x73, 0xd7, 0xed, 0x1b, 0xf2, 0x4b, 0x3e, 0xff, 0x54, 0x51, 0x26, 0x80, 0xc9, 0x03, 0xf7,
  0x7e, 0xc3, 0x23, 0x96, 0x15, 0x98, 0x3b, 0x31, 0x5b, 0x9e, 0x8c, 0x6a, 0x0e
]);
pub const SPEC_bc5cd20991e0: BindingSpec = BindingSpec::new(
  ID_bc5cd20991e0,
  BindingKind::Direct,
  ABI_bc5cd20991e0,
  super::layouts_021::Layout_116a9dbe6c0f
);
impl Binding for Binding_bc5cd20991e0 {
  const SPEC: BindingSpec = SPEC_bc5cd20991e0;
}

pub struct Binding_0f2f1cf65d2a;
pub const ID_0f2f1cf65d2a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentPreview",
  "GetCollisionNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPreview.GetCollisionNode~FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionNode*"
);
pub const ABI_0f2f1cf65d2a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0x8a, 0x36, 0x49, 0x98, 0x8d, 0x88, 0xf0, 0x46, 0x90, 0x04, 0x65, 0x1a, 0x76, 0x07, 0xdd, 0x95, 0x6a, 0xf3,
  0xd6, 0xae, 0x8e, 0xfb, 0x03, 0xa1, 0xae, 0x04, 0x48, 0x99, 0x12, 0x29, 0x10
]);
pub const SPEC_0f2f1cf65d2a: BindingSpec = BindingSpec::new(
  ID_0f2f1cf65d2a,
  BindingKind::Direct,
  ABI_0f2f1cf65d2a,
  super::layouts_021::Layout_bd9b09579565
);
impl Binding for Binding_0f2f1cf65d2a {
  const SPEC: BindingSpec = SPEC_0f2f1cf65d2a;
}

pub struct Binding_2727df99df1f;
pub const ID_2727df99df1f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentPreview",
  "SetErrorVisibility",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPreview.SetErrorVisibility(System.Boolean)"
);
pub const ABI_2727df99df1f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x09, 0xbf, 0x3d, 0x56, 0x58, 0xbf, 0xfb, 0xda, 0x76, 0x00, 0x0a, 0x7f, 0xda, 0x19, 0x78, 0xa2, 0xf5, 0x6e, 0xe8,
  0xda, 0x06, 0x30, 0xa2, 0x41, 0xfa, 0x42, 0xe1, 0x00, 0xb0, 0xc7, 0xcc, 0x6c
]);
pub const SPEC_2727df99df1f: BindingSpec = BindingSpec::new(
  ID_2727df99df1f,
  BindingKind::Direct,
  ABI_2727df99df1f,
  super::layouts_021::Layout_bd9b09579565
);
impl Binding for Binding_2727df99df1f {
  const SPEC: BindingSpec = SPEC_2727df99df1f;
}

pub struct Binding_12840f029425;
pub const ID_12840f029425: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentPreview",
  "SetTexture",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentPreview.SetTexture(FFXIVClientStructs.FFXIV.Client.Graphics.Kernel.Texture*)~System.Boolean"
);
pub const ABI_12840f029425: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0x22, 0xa7, 0xa2, 0x6e, 0x95, 0x2b, 0x92, 0x9a, 0x9e, 0x41, 0x5e, 0x6d, 0x51, 0xdb, 0x56, 0x76, 0x8d, 0xea,
  0x58, 0xfd, 0xb9, 0xa6, 0xd1, 0xdd, 0x49, 0x81, 0x16, 0xfc, 0xea, 0xbf, 0x1a
]);
pub const SPEC_12840f029425: BindingSpec = BindingSpec::new(
  ID_12840f029425,
  BindingKind::Direct,
  ABI_12840f029425,
  super::layouts_021::Layout_bd9b09579565
);
impl Binding for Binding_12840f029425 {
  const SPEC: BindingSpec = SPEC_12840f029425;
}

pub struct Binding_eb29311d7583;
pub const ID_eb29311d7583: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentRadioButton",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentRadioButton.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentRadioButton*"
);
pub const ABI_eb29311d7583: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xf4, 0x6f, 0x08, 0x81, 0x38, 0xbb, 0x88, 0x5e, 0x3e, 0x47, 0xc0, 0x4a, 0x6e, 0x76, 0x4d, 0x54, 0x8a, 0x04,
  0xa2, 0x54, 0xaf, 0x25, 0x55, 0xbc, 0x58, 0x15, 0x7f, 0x91, 0xe9, 0xdf, 0x3b
]);
pub const SPEC_eb29311d7583: BindingSpec = BindingSpec::new(
  ID_eb29311d7583,
  BindingKind::Direct,
  ABI_eb29311d7583,
  super::layouts_022::Layout_8b2d05a3f43b
);
impl Binding for Binding_eb29311d7583 {
  const SPEC: BindingSpec = SPEC_eb29311d7583;
}

pub struct Binding_24d25728009b;
pub const ID_24d25728009b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentRadioButton",
  "SetActive",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentRadioButton.SetActive~System.Boolean"
);
pub const ABI_24d25728009b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0xb4, 0xea, 0x9c, 0x85, 0xc3, 0xe8, 0x13, 0x7d, 0x47, 0x06, 0x9e, 0xed, 0x6e, 0xaf, 0xf4, 0x4e, 0xf9, 0x6f,
  0x53, 0x80, 0x29, 0xe1, 0x73, 0xd1, 0xce, 0x80, 0x10, 0x3e, 0x60, 0x92, 0xc9
]);
pub const SPEC_24d25728009b: BindingSpec = BindingSpec::new(
  ID_24d25728009b,
  BindingKind::Direct,
  ABI_24d25728009b,
  super::layouts_022::Layout_8b2d05a3f43b
);
impl Binding for Binding_24d25728009b {
  const SPEC: BindingSpec = SPEC_24d25728009b;
}

pub struct Binding_d4d48435949c;
pub const ID_d4d48435949c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentScrollBar",
  "Ctor",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar.Ctor~FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar*"
);
pub const ABI_d4d48435949c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6a, 0xdd, 0x6e, 0xcf, 0x3d, 0x1d, 0x13, 0xe6, 0x3d, 0x40, 0xd4, 0xfa, 0x3a, 0x29, 0xf5, 0x32, 0x60, 0xd8, 0xe8,
  0xfa, 0xe3, 0x44, 0xe4, 0x3c, 0xda, 0xf0, 0x8c, 0xa8, 0x51, 0xcd, 0xac, 0xd3
]);
pub const SPEC_d4d48435949c: BindingSpec = BindingSpec::new(
  ID_d4d48435949c,
  BindingKind::Direct,
  ABI_d4d48435949c,
  super::layouts_022::Layout_63d1d0a8baa8
);
impl Binding for Binding_d4d48435949c {
  const SPEC: BindingSpec = SPEC_d4d48435949c;
}

pub struct Binding_68e52fb55b60;
pub const ID_68e52fb55b60: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentScrollBar",
  "SetContentNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar.SetContentNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkResNode*,FFXIVClientStructs.FFXIV.Component.GUI.AtkCollisionNode*,System.UInt16)"
);
pub const ABI_68e52fb55b60: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Pointer, ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x98, 0x47, 0xd5, 0x75, 0x16, 0x02, 0x0a, 0xb6, 0x16, 0xbc, 0x2a, 0x2a, 0x29, 0x5d, 0x72, 0x12, 0xf3, 0xe9, 0xe9,
  0xdf, 0xa4, 0x38, 0xfb, 0xe2, 0xd1, 0x27, 0xf3, 0x8c, 0xd1, 0xca, 0x91, 0x67
]);
pub const SPEC_68e52fb55b60: BindingSpec = BindingSpec::new(
  ID_68e52fb55b60,
  BindingKind::Direct,
  ABI_68e52fb55b60,
  super::layouts_022::Layout_63d1d0a8baa8
);
impl Binding for Binding_68e52fb55b60 {
  const SPEC: BindingSpec = SPEC_68e52fb55b60;
}

pub struct Binding_1dcf34af0131;
pub const ID_1dcf34af0131: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentScrollBar",
  "SetFadeBottomNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar.SetFadeBottomNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode*)"
);
pub const ABI_1dcf34af0131: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1e, 0x27, 0x30, 0xef, 0xc0, 0x7f, 0x01, 0xe0, 0xff, 0xb8, 0x9d, 0x57, 0xa0, 0x44, 0x46, 0x19, 0x5a, 0x41, 0xea,
  0x2a, 0xb5, 0x19, 0x55, 0x16, 0x31, 0xfb, 0xc8, 0x7d, 0x58, 0xb1, 0xd5, 0xfe
]);
pub const SPEC_1dcf34af0131: BindingSpec = BindingSpec::new(
  ID_1dcf34af0131,
  BindingKind::Direct,
  ABI_1dcf34af0131,
  super::layouts_022::Layout_63d1d0a8baa8
);
impl Binding for Binding_1dcf34af0131 {
  const SPEC: BindingSpec = SPEC_1dcf34af0131;
}

pub struct Binding_0dbd6fe1b318;
pub const ID_0dbd6fe1b318: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentScrollBar",
  "SetFadeTopNode",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar.SetFadeTopNode(FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentNode*)"
);
pub const ABI_0dbd6fe1b318: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0x2d, 0x7c, 0x01, 0xf4, 0x00, 0xeb, 0x86, 0x4c, 0x2a, 0x33, 0x21, 0x0e, 0x2d, 0xba, 0xea, 0x73, 0x2f, 0xa5,
  0xb1, 0x97, 0xef, 0xc5, 0xd2, 0x33, 0xf7, 0x83, 0x5d, 0xf0, 0x1a, 0xa1, 0x0b
]);
pub const SPEC_0dbd6fe1b318: BindingSpec = BindingSpec::new(
  ID_0dbd6fe1b318,
  BindingKind::Direct,
  ABI_0dbd6fe1b318,
  super::layouts_022::Layout_63d1d0a8baa8
);
impl Binding for Binding_0dbd6fe1b318 {
  const SPEC: BindingSpec = SPEC_0dbd6fe1b318;
}

pub struct Binding_95ccdb2ddb87;
pub const ID_95ccdb2ddb87: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkComponentScrollBar",
  "SetScrollPosition",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkComponentScrollBar.SetScrollPosition(System.Int32,System.Boolean,System.Boolean)"
);
pub const ABI_95ccdb2ddb87: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0f, 0x65, 0x8a, 0xba, 0xd0, 0xa1, 0x88, 0x8a, 0xe1, 0x3d, 0x0b, 0xaa, 0xd8, 0x40, 0xf1, 0xf9, 0xf3, 0xb1, 0xf9,
  0x77, 0x71, 0x39, 0x5c, 0x88, 0xfc, 0xbe, 0x62, 0x4d, 0x74, 0x17, 0xf1, 0xa4
]);
pub const SPEC_95ccdb2ddb87: BindingSpec = BindingSpec::new(
  ID_95ccdb2ddb87,
  BindingKind::Direct,
  ABI_95ccdb2ddb87,
  super::layouts_022::Layout_63d1d0a8baa8
);
impl Binding for Binding_95ccdb2ddb87 {
  const SPEC: BindingSpec = SPEC_95ccdb2ddb87;
}
