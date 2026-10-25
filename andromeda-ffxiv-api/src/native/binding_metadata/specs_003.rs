#![allow(non_camel_case_types, non_upper_case_globals)]

use crate::native::support::{
  AbiContract, Binding, BindingId, BindingKind, BindingSpec, CallingConvention, HiddenReturn, ReceiverPlacement,
  ValueCarrier
};

pub struct Binding_d4c47ec153fa;
pub const ID_d4c47ec153fa: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "OpenObjectInteraction",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.OpenObjectInteraction(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_d4c47ec153fa: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xff, 0xe8, 0x17, 0xc4, 0xfb, 0xff, 0x08, 0x86, 0x44, 0xd0, 0x3c, 0x66, 0xed, 0x59, 0x63, 0x77, 0x57, 0x0d, 0xfd,
  0x0d, 0xba, 0x5a, 0xd5, 0x92, 0x8f, 0xa3, 0x49, 0x89, 0xa2, 0xad, 0x36, 0x37
]);
pub const SPEC_d4c47ec153fa: BindingSpec = BindingSpec::new(
  ID_d4c47ec153fa,
  BindingKind::Direct,
  ABI_d4c47ec153fa,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_d4c47ec153fa {
  const SPEC: BindingSpec = SPEC_d4c47ec153fa;
}

pub struct Binding_5aba1b5a359f;
pub const ID_5aba1b5a359f: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "SetHardTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.SetHardTarget(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.Boolean,System.Boolean,System.Int32)~System.Boolean"
);
pub const ABI_5aba1b5a359f: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3d, 0xdf, 0xa4, 0xae, 0x83, 0xb3, 0x27, 0x0d, 0xf6, 0x43, 0x11, 0x06, 0x11, 0x0f, 0x4d, 0xab, 0x8c, 0xf7, 0xcd,
  0xc7, 0xea, 0x88, 0x01, 0x51, 0x72, 0x13, 0xd8, 0xca, 0xa6, 0x84, 0x85, 0x67
]);
pub const SPEC_5aba1b5a359f: BindingSpec = BindingSpec::new(
  ID_5aba1b5a359f,
  BindingKind::Direct,
  ABI_5aba1b5a359f,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_5aba1b5a359f {
  const SPEC: BindingSpec = SPEC_5aba1b5a359f;
}

pub struct Binding_585fd9613560;
pub const ID_585fd9613560: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Control",
  "TargetSystem",
  "SetSoftTarget",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Control.TargetSystem.SetSoftTarget(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)~System.Boolean"
);
pub const ABI_585fd9613560: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0x60, 0x4e, 0x8c, 0x65, 0xa3, 0xa6, 0xf0, 0x45, 0x43, 0x50, 0x32, 0xc2, 0x47, 0xca, 0xf2, 0x30, 0x93, 0xfd,
  0xc4, 0xc6, 0xab, 0x59, 0x61, 0x94, 0x0b, 0xc2, 0x75, 0x06, 0xda, 0xad, 0x57
]);
pub const SPEC_585fd9613560: BindingSpec = BindingSpec::new(
  ID_585fd9613560,
  BindingKind::Direct,
  ABI_585fd9613560,
  super::layouts_001::Layout_fbef89cee8fe
);
impl Binding for Binding_585fd9613560 {
  const SPEC: BindingSpec = SPEC_585fd9613560;
}

pub struct Binding_39d7c65ca875;
pub const ID_39d7c65ca875: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "GetItemCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.GetItemCount(System.UInt32)~System.UInt32"
);
pub const ABI_39d7c65ca875: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x2c, 0x9c, 0x87, 0x30, 0x6a, 0x7d, 0x90, 0x8b, 0x57, 0xbd, 0x73, 0x57, 0xcb, 0x3e, 0x79, 0x70, 0x51, 0x5b, 0xe7,
  0x71, 0xa6, 0x50, 0xfd, 0xa1, 0x95, 0x73, 0xe3, 0x51, 0x9d, 0x9a, 0x78, 0x64
]);
pub const SPEC_39d7c65ca875: BindingSpec = BindingSpec::new(
  ID_39d7c65ca875,
  BindingKind::Direct,
  ABI_39d7c65ca875,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_39d7c65ca875 {
  const SPEC: BindingSpec = SPEC_39d7c65ca875;
}

pub struct Binding_45a1dfb447dd;
pub const ID_45a1dfb447dd: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "GetItemCountRemaining",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.GetItemCountRemaining(System.UInt32)~System.UInt32"
);
pub const ABI_45a1dfb447dd: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xd5, 0xb0, 0x3f, 0xbb, 0x58, 0x93, 0x24, 0xf9, 0x5b, 0xa4, 0x5c, 0x3b, 0xe7, 0x05, 0x0c, 0x9c, 0x8d, 0xc0, 0xe1,
  0xef, 0x65, 0xac, 0xfa, 0xed, 0x84, 0xdc, 0xde, 0x9e, 0xfd, 0x65, 0x8a, 0x01
]);
pub const SPEC_45a1dfb447dd: BindingSpec = BindingSpec::new(
  ID_45a1dfb447dd,
  BindingKind::Direct,
  ABI_45a1dfb447dd,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_45a1dfb447dd {
  const SPEC: BindingSpec = SPEC_45a1dfb447dd;
}

pub struct Binding_e0c622ec0f59;
pub const ID_e0c622ec0f59: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "GetItemIdBySpecialId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.GetItemIdBySpecialId(System.Byte)~System.UInt32"
);
pub const ABI_e0c622ec0f59: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x26, 0x7e, 0x36, 0x87, 0x17, 0x80, 0x14, 0x89, 0x2e, 0xc0, 0xb2, 0xb3, 0x0e, 0x28, 0x37, 0x70, 0xcb, 0x1b, 0x9f,
  0x1e, 0x89, 0xf8, 0x37, 0x34, 0x6e, 0xcf, 0xee, 0xd1, 0x76, 0x39, 0x21, 0x2a
]);
pub const SPEC_e0c622ec0f59: BindingSpec = BindingSpec::new(
  ID_e0c622ec0f59,
  BindingKind::Direct,
  ABI_e0c622ec0f59,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_e0c622ec0f59 {
  const SPEC: BindingSpec = SPEC_e0c622ec0f59;
}

pub struct Binding_a272c7e6be8c;
pub const ID_a272c7e6be8c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "GetItemMaxCount",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.GetItemMaxCount(System.UInt32)~System.UInt32"
);
pub const ABI_a272c7e6be8c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x97, 0x19, 0xf6, 0xe8, 0xfa, 0x3e, 0x87, 0x1f, 0xdf, 0xa9, 0xe9, 0xd8, 0xab, 0x2c, 0x2e, 0xcb, 0x6b, 0x8d, 0xd2,
  0xea, 0x29, 0xb0, 0x22, 0xfc, 0x7a, 0x18, 0x14, 0x44, 0xb8, 0xec, 0x62, 0x52
]);
pub const SPEC_a272c7e6be8c: BindingSpec = BindingSpec::new(
  ID_a272c7e6be8c,
  BindingKind::Direct,
  ABI_a272c7e6be8c,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_a272c7e6be8c {
  const SPEC: BindingSpec = SPEC_a272c7e6be8c;
}

pub struct Binding_d1455b19691a;
pub const ID_d1455b19691a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "HasItem",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.HasItem(System.UInt32)~System.Boolean"
);
pub const ABI_d1455b19691a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x23, 0x7a, 0x64, 0x91, 0xce, 0x54, 0x83, 0x05, 0x1b, 0x07, 0x9f, 0xa6, 0x42, 0xc1, 0x53, 0x15, 0x4b, 0x69, 0x1c,
  0x65, 0x13, 0x94, 0x19, 0x43, 0xd9, 0xaa, 0xd9, 0xa8, 0x6c, 0x84, 0xd3, 0xac
]);
pub const SPEC_d1455b19691a: BindingSpec = BindingSpec::new(
  ID_d1455b19691a,
  BindingKind::Direct,
  ABI_d1455b19691a,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_d1455b19691a {
  const SPEC: BindingSpec = SPEC_d1455b19691a;
}

pub struct Binding_70ce30b4a4ee;
pub const ID_70ce30b4a4ee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager*"
);
pub const ABI_70ce30b4a4ee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6c, 0xff, 0xea, 0xd9, 0x74, 0x61, 0x86, 0x83, 0xd9, 0x25, 0xa5, 0x33, 0x17, 0x27, 0x53, 0xcb, 0x46, 0xf1, 0x19,
  0x3f, 0x36, 0xb2, 0xc6, 0x91, 0x79, 0x12, 0x6c, 0xc2, 0x8f, 0x15, 0xd3, 0x70
]);
pub const SPEC_70ce30b4a4ee: BindingSpec = BindingSpec::new(
  ID_70ce30b4a4ee,
  BindingKind::Static,
  ABI_70ce30b4a4ee,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_70ce30b4a4ee {
  const SPEC: BindingSpec = SPEC_70ce30b4a4ee;
}

pub struct Binding_8c14d80bc4ad;
pub const ID_8c14d80bc4ad: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "IsItemLimited",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.IsItemLimited(System.UInt32)~System.Boolean"
);
pub const ABI_8c14d80bc4ad: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0x5c, 0xa9, 0x70, 0x9f, 0x07, 0x6e, 0x3f, 0x94, 0xe1, 0x11, 0xf2, 0xfe, 0xed, 0xc6, 0xd4, 0xe5, 0xb6, 0x71,
  0xe3, 0x8a, 0x17, 0x42, 0xde, 0x74, 0xd1, 0x93, 0x3d, 0x3c, 0xb7, 0xc8, 0xa7
]);
pub const SPEC_8c14d80bc4ad: BindingSpec = BindingSpec::new(
  ID_8c14d80bc4ad,
  BindingKind::Direct,
  ABI_8c14d80bc4ad,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_8c14d80bc4ad {
  const SPEC: BindingSpec = SPEC_8c14d80bc4ad;
}

pub struct Binding_edd37cfc2670;
pub const ID_edd37cfc2670: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "CurrencyManager",
  "SetItemData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.CurrencyManager.SetItemData(System.SByte,System.UInt32,System.UInt32,System.UInt32,System.Boolean)"
);
pub const ABI_edd37cfc2670: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x56, 0x8b, 0xc7, 0x99, 0x29, 0x6e, 0x75, 0xfe, 0x90, 0xcc, 0x08, 0x66, 0xc5, 0x17, 0x6b, 0x9b, 0xd8, 0xa7, 0xbd,
  0x20, 0x2f, 0x46, 0xa7, 0xe2, 0xc6, 0x05, 0x89, 0x3d, 0x5a, 0xe1, 0x67, 0x32
]);
pub const SPEC_edd37cfc2670: BindingSpec = BindingSpec::new(
  ID_edd37cfc2670,
  BindingKind::Direct,
  ABI_edd37cfc2670,
  super::layouts_001::Layout_60cf9bd3b371
);
impl Binding for Binding_edd37cfc2670 {
  const SPEC: BindingSpec = SPEC_edd37cfc2670;
}

pub struct Binding_7151d9a6c714;
pub const ID_7151d9a6c714: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "DomanEnclaveManager",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.DomanEnclaveManager.Instance~FFXIVClientStructs.FFXIV.Client.Game.DomanEnclaveManager*"
);
pub const ABI_7151d9a6c714: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x15, 0x46, 0x90, 0xb2, 0x43, 0x08, 0xe7, 0x9a, 0xe0, 0xfa, 0x86, 0x0a, 0x05, 0x2c, 0x88, 0x35, 0xca, 0x31, 0x29,
  0xd3, 0x02, 0xa8, 0xfd, 0x09, 0xb6, 0x0e, 0xcf, 0xbc, 0x5e, 0x01, 0x94, 0x2d
]);
pub const SPEC_7151d9a6c714: BindingSpec = BindingSpec::new(
  ID_7151d9a6c714,
  BindingKind::Static,
  ABI_7151d9a6c714,
  super::layouts_001::Layout_7e7dc658fcf0
);
impl Binding for Binding_7151d9a6c714 {
  const SPEC: BindingSpec = SPEC_7151d9a6c714;
}

pub struct Binding_c72a51fb20e7;
pub const ID_c72a51fb20e7: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "DutyActionManager",
  "GetDutyActionId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.DutyActionManager.GetDutyActionId(System.UInt16)~System.UInt32"
);
pub const ABI_c72a51fb20e7: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x49, 0x7d, 0x8a, 0xb1, 0xf5, 0x46, 0xa8, 0xfe, 0x96, 0x85, 0x4f, 0x4e, 0xcd, 0x71, 0xf9, 0x98, 0x18, 0x71,
  0x2a, 0xa5, 0xa4, 0xa7, 0x9a, 0xb0, 0x09, 0xf3, 0x91, 0xcb, 0x93, 0x4f, 0x7c
]);
pub const SPEC_c72a51fb20e7: BindingSpec = BindingSpec::new(
  ID_c72a51fb20e7,
  BindingKind::Direct,
  ABI_c72a51fb20e7,
  super::layouts_001::Layout_c019a2f3a26c
);
impl Binding for Binding_c72a51fb20e7 {
  const SPEC: BindingSpec = SPEC_c72a51fb20e7;
}

pub struct Binding_cf474e84e8a8;
pub const ID_cf474e84e8a8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game",
  "DutyActionManager",
  "GetInstanceIfReady",
  "M:FFXIVClientStructs.FFXIV.Client.Game.DutyActionManager.GetInstanceIfReady~FFXIVClientStructs.FFXIV.Client.Game.DutyActionManager*"
);
pub const ABI_cf474e84e8a8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x68, 0xdf, 0xe3, 0xc7, 0xbd, 0xa3, 0xb3, 0x3b, 0xad, 0x6c, 0x86, 0x4a, 0xe3, 0xcf, 0xf4, 0xb3, 0x85, 0xf6, 0xb1,
  0x8a, 0x3f, 0xa2, 0x0e, 0x2e, 0xb9, 0xd6, 0x0b, 0x66, 0x07, 0xb0, 0x65, 0xa1
]);
pub const SPEC_cf474e84e8a8: BindingSpec = BindingSpec::new(
  ID_cf474e84e8a8,
  BindingKind::Direct,
  ABI_cf474e84e8a8,
  super::layouts_001::Layout_c019a2f3a26c
);
impl Binding for Binding_cf474e84e8a8 {
  const SPEC: BindingSpec = SPEC_cf474e84e8a8;
}

pub struct Binding_d33528d9e293;
pub const ID_d33528d9e293: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "ActionTimelineCallbackInterface",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface*"
);
pub const ABI_d33528d9e293: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb8, 0x13, 0x0e, 0xe0, 0x6f, 0xe3, 0x9a, 0xad, 0xc5, 0x11, 0xcf, 0x40, 0xc3, 0xe0, 0xee, 0xb3, 0xc6, 0xa2, 0x97,
  0x76, 0xb3, 0x85, 0x22, 0x57, 0x03, 0xe4, 0xfa, 0xcd, 0xe0, 0xb2, 0xe8, 0xb1
]);
pub const SPEC_d33528d9e293: BindingSpec = BindingSpec::new(
  ID_d33528d9e293,
  BindingKind::Virtual,
  ABI_d33528d9e293,
  super::layouts_001::Layout_6bbd8fd4d70d
);
impl Binding for Binding_d33528d9e293 {
  const SPEC: BindingSpec = SPEC_d33528d9e293;
}

pub struct Binding_4271a6942bee;
pub const ID_4271a6942bee: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "ActionTimelineCallbackInterface",
  "HandleCallback",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.ActionTimelineCallbackInterface.HandleCallback(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.UInt16,System.UInt64)"
);
pub const ABI_4271a6942bee: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Integer(16),
    ValueCarrier::Integer(64)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x72, 0x5d, 0x7d, 0xdf, 0xd3, 0x1e, 0x7b, 0x8f, 0x29, 0x6e, 0xc9, 0x70, 0x84, 0x99, 0x20, 0x95, 0x3d, 0x07, 0x9c,
  0xaa, 0x92, 0x30, 0x13, 0x06, 0x88, 0xed, 0x35, 0x41, 0x9c, 0x7c, 0xdd, 0x88
]);
pub const SPEC_4271a6942bee: BindingSpec = BindingSpec::new(
  ID_4271a6942bee,
  BindingKind::Virtual,
  ABI_4271a6942bee,
  super::layouts_001::Layout_6bbd8fd4d70d
);
impl Binding for Binding_4271a6942bee {
  const SPEC: BindingSpec = SPEC_4271a6942bee;
}

pub struct Binding_ad2ce6e24e8e;
pub const ID_ad2ce6e24e8e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "CraftEventHandler",
  "EndCraftingMode",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.CraftEventHandler.EndCraftingMode"
);
pub const ABI_ad2ce6e24e8e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x0a, 0x3b, 0x8c, 0x39, 0x2a, 0xb4, 0x72, 0xeb, 0x56, 0xd1, 0x5d, 0x81, 0x0e, 0xba, 0xfd, 0xb5, 0x56, 0x0f, 0xe6,
  0x2f, 0x26, 0xdb, 0x27, 0x61, 0xec, 0x86, 0xed, 0x5d, 0xe7, 0x11, 0xd7, 0x3b
]);
pub const SPEC_ad2ce6e24e8e: BindingSpec = BindingSpec::new(
  ID_ad2ce6e24e8e,
  BindingKind::Direct,
  ABI_ad2ce6e24e8e,
  super::layouts_001::Layout_ee8bd586ac42
);
impl Binding for Binding_ad2ce6e24e8e {
  const SPEC: BindingSpec = SPEC_ad2ce6e24e8e;
}

pub struct Binding_af647c2bb841;
pub const ID_af647c2bb841: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "DailyQuestMap",
  "CalculateAvailableQuests",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.DailyQuestMap.CalculateAvailableQuests(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,FFXIVClientStructs.STD.Helper.RedBlackTree{FFXIVClientStructs.STD.StdPair{System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Event.DailyQuestMap.Entry},System.UInt32,FFXIVClientStructs.STD.Helper.PairKeyExtractor{System.UInt32,FFXIVClientStructs.FFXIV.Client.Game.Event.DailyQuestMap.Entry}}.Node*,System.Byte,System.Boolean,System.Byte,System.Boolean,FFXIVClientStructs.FFXIV.Client.Game.Event.QuestEventHandler**)~System.Int64"
);
pub const ABI_af647c2bb841: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8),
    ValueCarrier::Pointer
  ],
  ValueCarrier::Integer(64)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x55, 0x2d, 0x0e, 0xc8, 0xf6, 0x83, 0xc1, 0x86, 0xa8, 0x6a, 0xcb, 0xb3, 0xf4, 0x3e, 0xcf, 0x8e, 0x67, 0xc0, 0x7c,
  0x36, 0x10, 0x9a, 0x81, 0x09, 0x2c, 0xbd, 0xa6, 0xdf, 0xd4, 0xc2, 0x92, 0xe0
]);
pub const SPEC_af647c2bb841: BindingSpec = BindingSpec::new(
  ID_af647c2bb841,
  BindingKind::Direct,
  ABI_af647c2bb841,
  super::layouts_001::Layout_a607d19f1518
);
impl Binding for Binding_af647c2bb841 {
  const SPEC: BindingSpec = SPEC_af647c2bb841;
}

pub struct Binding_33a37025e896;
pub const ID_33a37025e896: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "Director",
  "PopulateMapMarkers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.Director.PopulateMapMarkers(System.UInt16,FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.UI.MapMarkerData}*)"
);
pub const ABI_33a37025e896: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdb, 0xfe, 0x8e, 0x7e, 0x1a, 0x63, 0xea, 0x24, 0xd7, 0xb4, 0x15, 0x15, 0xfe, 0x6a, 0x96, 0x95, 0x4d, 0x8e, 0xaf,
  0x0e, 0xd2, 0xa1, 0x07, 0xe6, 0x77, 0xc5, 0x5e, 0x37, 0x18, 0xca, 0xc8, 0x5b
]);
pub const SPEC_33a37025e896: BindingSpec = BindingSpec::new(
  ID_33a37025e896,
  BindingKind::Virtual,
  ABI_33a37025e896,
  super::layouts_002::Layout_d37286b795cd
);
impl Binding for Binding_33a37025e896 {
  const SPEC: BindingSpec = SPEC_33a37025e896;
}

pub struct Binding_a836f44d3248;
pub const ID_a836f44d3248: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "CanLeaveCurrentContent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.CanLeaveCurrentContent~System.Boolean"
);
pub const ABI_a836f44d3248: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x31, 0xdc, 0x44, 0xc0, 0x71, 0xad, 0xea, 0x69, 0x27, 0x98, 0x85, 0x90, 0xb7, 0xb4, 0x52, 0x3c, 0x76, 0x2b, 0xdf,
  0xf8, 0xfe, 0xa3, 0x3d, 0xe4, 0x30, 0xba, 0xa8, 0xb8, 0x26, 0x81, 0x44, 0x63
]);
pub const SPEC_a836f44d3248: BindingSpec = BindingSpec::new(
  ID_a836f44d3248,
  BindingKind::Direct,
  ABI_a836f44d3248,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_a836f44d3248 {
  const SPEC: BindingSpec = SPEC_a836f44d3248;
}

pub struct Binding_b414dad74a3a;
pub const ID_b414dad74a3a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "CheckInteractRange",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.CheckInteractRange(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.Byte,System.Boolean)~System.Boolean"
);
pub const ABI_b414dad74a3a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb9, 0xbb, 0x9b, 0xbe, 0xa0, 0xd3, 0x77, 0xb0, 0xd6, 0xc6, 0x3a, 0x4b, 0x66, 0x5c, 0xbb, 0xbd, 0x4c, 0xb9, 0x4e,
  0x31, 0x88, 0x6c, 0xf1, 0x14, 0xda, 0x62, 0xfb, 0xc9, 0x3a, 0x75, 0x54, 0x38
]);
pub const SPEC_b414dad74a3a: BindingSpec = BindingSpec::new(
  ID_b414dad74a3a,
  BindingKind::Direct,
  ABI_b414dad74a3a,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_b414dad74a3a {
  const SPEC: BindingSpec = SPEC_b414dad74a3a;
}

pub struct Binding_428b462021cf;
pub const ID_428b462021cf: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetContentDirector",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetContentDirector~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.ContentDirector*"
);
pub const ABI_428b462021cf: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc2, 0xf1, 0x90, 0xb8, 0x2f, 0x2f, 0x00, 0xc5, 0x33, 0xfb, 0x01, 0x8d, 0x15, 0x40, 0xb8, 0x8d, 0x19, 0x32, 0x88,
  0x1f, 0xb1, 0xac, 0xd0, 0x92, 0xf0, 0x09, 0xe1, 0xf3, 0xf5, 0x79, 0xda, 0x79
]);
pub const SPEC_428b462021cf: BindingSpec = BindingSpec::new(
  ID_428b462021cf,
  BindingKind::Direct,
  ABI_428b462021cf,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_428b462021cf {
  const SPEC: BindingSpec = SPEC_428b462021cf;
}

pub struct Binding_5bbb88cb3ff3;
pub const ID_5bbb88cb3ff3: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetCurrentContentId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetCurrentContentId~System.UInt32"
);
pub const ABI_5bbb88cb3ff3: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf1, 0xd9, 0x74, 0xfe, 0x22, 0x49, 0xf2, 0x76, 0x9d, 0x6d, 0x7e, 0xc6, 0xfe, 0xf0, 0x32, 0x58, 0x61, 0x4c, 0xa4,
  0x4f, 0x49, 0x5d, 0xe3, 0xb9, 0x7a, 0xaa, 0xca, 0x03, 0x32, 0x78, 0x06, 0xed
]);
pub const SPEC_5bbb88cb3ff3: BindingSpec = BindingSpec::new(
  ID_5bbb88cb3ff3,
  BindingKind::Direct,
  ABI_5bbb88cb3ff3,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_5bbb88cb3ff3 {
  const SPEC: BindingSpec = SPEC_5bbb88cb3ff3;
}

pub struct Binding_beb9ae87f6eb;
pub const ID_beb9ae87f6eb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetEventHandlerById",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetEventHandlerById(System.UInt32)~FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler*"
);
pub const ABI_beb9ae87f6eb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9b, 0xe9, 0x0f, 0x31, 0x9d, 0xfd, 0xfe, 0x16, 0xb7, 0x8a, 0xcc, 0x3a, 0xad, 0x1a, 0x93, 0x70, 0x38, 0x08, 0x9d,
  0xad, 0x4d, 0x3d, 0xdf, 0xe5, 0xeb, 0xba, 0x91, 0x68, 0xa3, 0x1a, 0xc6, 0x4f
]);
pub const SPEC_beb9ae87f6eb: BindingSpec = BindingSpec::new(
  ID_beb9ae87f6eb,
  BindingKind::Direct,
  ABI_beb9ae87f6eb,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_beb9ae87f6eb {
  const SPEC: BindingSpec = SPEC_beb9ae87f6eb;
}

pub struct Binding_4ed5d82f4f4a;
pub const ID_4ed5d82f4f4a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetEventMapMarkers",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetEventMapMarkers(System.UInt16,FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.UI.MapMarkerData}*)"
);
pub const ABI_4ed5d82f4f4a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16), ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x48, 0x75, 0x1c, 0x79, 0xde, 0xa2, 0xc2, 0x04, 0xd7, 0xcb, 0x8b, 0xcf, 0x51, 0x18, 0x55, 0xe9, 0x1f, 0xe4, 0x61,
  0xf2, 0x08, 0x5b, 0x53, 0xf2, 0x80, 0x30, 0xa5, 0x3d, 0xa0, 0xf6, 0xb8, 0x8e
]);
pub const SPEC_4ed5d82f4f4a: BindingSpec = BindingSpec::new(
  ID_4ed5d82f4f4a,
  BindingKind::Direct,
  ABI_4ed5d82f4f4a,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_4ed5d82f4f4a {
  const SPEC: BindingSpec = SPEC_4ed5d82f4f4a;
}

pub struct Binding_2c5513dd877a;
pub const ID_2c5513dd877a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetInitializingSceneData",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetInitializingSceneData~FFXIVClientStructs.FFXIV.Client.Game.Event.SceneData*"
);
pub const ABI_2c5513dd877a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf3, 0x71, 0xad, 0xd8, 0x8f, 0x61, 0x87, 0xf0, 0xde, 0x74, 0xbc, 0xce, 0x83, 0xaf, 0x88, 0x17, 0x65, 0x0e, 0x28,
  0xa3, 0xc6, 0x47, 0x55, 0xb1, 0x0d, 0xc1, 0x16, 0x11, 0x80, 0x88, 0x58, 0x36
]);
pub const SPEC_2c5513dd877a: BindingSpec = BindingSpec::new(
  ID_2c5513dd877a,
  BindingKind::Static,
  ABI_2c5513dd877a,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_2c5513dd877a {
  const SPEC: BindingSpec = SPEC_2c5513dd877a;
}

pub struct Binding_94cad3a3772e;
pub const ID_94cad3a3772e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetInstanceContentDirector",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetInstanceContentDirector~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.InstanceContentDirector*"
);
pub const ABI_94cad3a3772e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x43, 0xde, 0xde, 0x18, 0x0a, 0xb0, 0x96, 0x5f, 0x07, 0x55, 0xf1, 0xe3, 0x3a, 0x7c, 0xf5, 0x60, 0x57, 0xb8, 0xdd,
  0x90, 0x34, 0xe3, 0x6b, 0x79, 0x0d, 0xab, 0x45, 0x0b, 0xef, 0x29, 0x49, 0xd7
]);
pub const SPEC_94cad3a3772e: BindingSpec = BindingSpec::new(
  ID_94cad3a3772e,
  BindingKind::Direct,
  ABI_94cad3a3772e,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_94cad3a3772e {
  const SPEC: BindingSpec = SPEC_94cad3a3772e;
}

pub struct Binding_e93d5e271d91;
pub const ID_e93d5e271d91: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetMassivePcContentDirector",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetMassivePcContentDirector~FFXIVClientStructs.FFXIV.Client.Game.MassivePcContent.MassivePcContentDirector*"
);
pub const ABI_e93d5e271d91: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x92, 0xc4, 0x07, 0x87, 0x1a, 0xb6, 0x84, 0xf8, 0x40, 0x05, 0x50, 0xd9, 0x76, 0xf2, 0x76, 0x2f, 0x4c, 0x0b, 0xae,
  0xae, 0x81, 0x59, 0x94, 0x94, 0xd6, 0x3e, 0x1f, 0x5d, 0xa6, 0xc2, 0x74, 0xbc
]);
pub const SPEC_e93d5e271d91: BindingSpec = BindingSpec::new(
  ID_e93d5e271d91,
  BindingKind::Direct,
  ABI_e93d5e271d91,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_e93d5e271d91 {
  const SPEC: BindingSpec = SPEC_e93d5e271d91;
}

pub struct Binding_c2ba6f4ccd21;
pub const ID_c2ba6f4ccd21: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "GetPublicContentDirector",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.GetPublicContentDirector~FFXIVClientStructs.FFXIV.Client.Game.InstanceContent.PublicContentDirector*"
);
pub const ABI_c2ba6f4ccd21: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xae, 0x48, 0x0c, 0x9a, 0xa1, 0x61, 0xef, 0xf9, 0x01, 0x25, 0x72, 0xaf, 0xb5, 0x67, 0xb5, 0xfc, 0x79, 0xc0, 0x4b,
  0x0b, 0xad, 0x53, 0x2d, 0xab, 0xfc, 0x13, 0x6f, 0xcb, 0xdc, 0xa1, 0x4e, 0x53
]);
pub const SPEC_c2ba6f4ccd21: BindingSpec = BindingSpec::new(
  ID_c2ba6f4ccd21,
  BindingKind::Direct,
  ABI_c2ba6f4ccd21,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_c2ba6f4ccd21 {
  const SPEC: BindingSpec = SPEC_c2ba6f4ccd21;
}

pub struct Binding_e0472ba73d1c;
pub const ID_e0472ba73d1c: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.Instance~FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework*"
);
pub const ABI_e0472ba73d1c: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf9, 0x11, 0xaf, 0xcd, 0x7c, 0x2f, 0x1a, 0x5e, 0x54, 0xd2, 0x97, 0x7b, 0xb4, 0xf7, 0x5a, 0x13, 0x15, 0x4f, 0x7a,
  0x1e, 0x2e, 0xe0, 0x2f, 0x4b, 0x72, 0x78, 0xc7, 0x41, 0xfc, 0xf2, 0x4f, 0x5f
]);
pub const SPEC_e0472ba73d1c: BindingSpec = BindingSpec::new(
  ID_e0472ba73d1c,
  BindingKind::Static,
  ABI_e0472ba73d1c,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_e0472ba73d1c {
  const SPEC: BindingSpec = SPEC_e0472ba73d1c;
}

pub struct Binding_905c87cc820b;
pub const ID_905c87cc820b: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "InteractWithHandlerFromSelector",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.InteractWithHandlerFromSelector(System.Int32)"
);
pub const ABI_905c87cc820b: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0xc9, 0x8f, 0xd6, 0x8c, 0x4f, 0x42, 0x55, 0x2c, 0xb5, 0xe3, 0x18, 0x21, 0x38, 0xad, 0x5d, 0x33, 0x07, 0xd0,
  0x69, 0x3d, 0x7d, 0x29, 0x11, 0x3e, 0xb8, 0x9f, 0xcb, 0x1d, 0x02, 0xf6, 0x53
]);
pub const SPEC_905c87cc820b: BindingSpec = BindingSpec::new(
  ID_905c87cc820b,
  BindingKind::Direct,
  ABI_905c87cc820b,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_905c87cc820b {
  const SPEC: BindingSpec = SPEC_905c87cc820b;
}

pub struct Binding_98d7c3c31440;
pub const ID_98d7c3c31440: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "InteractWithReactionEventObject",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.InteractWithReactionEventObject(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*)"
);
pub const ABI_98d7c3c31440: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbc, 0x6f, 0x34, 0x13, 0xc2, 0xe6, 0xf1, 0xcd, 0x14, 0xd2, 0x75, 0x11, 0xd6, 0x5f, 0x4c, 0x10, 0x32, 0x51, 0x23,
  0xfd, 0x68, 0xe2, 0x4b, 0x9d, 0x99, 0xea, 0xfe, 0xe4, 0xa8, 0x98, 0x1a, 0x07
]);
pub const SPEC_98d7c3c31440: BindingSpec = BindingSpec::new(
  ID_98d7c3c31440,
  BindingKind::Direct,
  ABI_98d7c3c31440,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_98d7c3c31440 {
  const SPEC: BindingSpec = SPEC_98d7c3c31440;
}

pub struct Binding_371748f48415;
pub const ID_371748f48415: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "LeaveCurrentContent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.LeaveCurrentContent(System.Boolean)"
);
pub const ABI_371748f48415: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x24, 0x4f, 0x61, 0xc8, 0x7f, 0x6e, 0x34, 0xaf, 0xe2, 0xaa, 0x00, 0xaa, 0x48, 0xf1, 0x9a, 0x22, 0x34, 0x87, 0xa4,
  0x7d, 0xf2, 0xf0, 0x53, 0x7a, 0x2a, 0x2a, 0xf8, 0x96, 0x53, 0x6c, 0x92, 0xab
]);
pub const SPEC_371748f48415: BindingSpec = BindingSpec::new(
  ID_371748f48415,
  BindingKind::Direct,
  ABI_371748f48415,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_371748f48415 {
  const SPEC: BindingSpec = SPEC_371748f48415;
}

pub struct Binding_69e2bd6b1bec;
pub const ID_69e2bd6b1bec: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventFramework",
  "SetTerritoryTypeId",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventFramework.SetTerritoryTypeId(System.UInt16)"
);
pub const ABI_69e2bd6b1bec: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(16)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4f, 0xc7, 0x77, 0x8a, 0x93, 0x65, 0x37, 0x16, 0x82, 0x71, 0x7a, 0xbf, 0x7b, 0x62, 0x2b, 0x36, 0x5d, 0x08, 0x8e,
  0xc9, 0x4d, 0x5d, 0xbe, 0x5f, 0x1a, 0xdb, 0x94, 0x09, 0xe5, 0x82, 0x42, 0x80
]);
pub const SPEC_69e2bd6b1bec: BindingSpec = BindingSpec::new(
  ID_69e2bd6b1bec,
  BindingKind::Direct,
  ABI_69e2bd6b1bec,
  super::layouts_002::Layout_ef1f464af96b
);
impl Binding for Binding_69e2bd6b1bec {
  const SPEC: BindingSpec = SPEC_69e2bd6b1bec;
}

pub struct Binding_9614bf40a798;
pub const ID_9614bf40a798: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "AddCharacterToGPose",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.AddCharacterToGPose(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*,System.UInt64)"
);
pub const ABI_9614bf40a798: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(64)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x07, 0x67, 0xd1, 0x94, 0x7e, 0x97, 0x81, 0x60, 0x1f, 0x95, 0x22, 0xfe, 0x34, 0x60, 0x01, 0x34, 0x15, 0x7f, 0xa2,
  0x9c, 0x24, 0x1f, 0xfc, 0x6f, 0x2b, 0xd3, 0x47, 0xa7, 0x57, 0x49, 0xcf, 0xdc
]);
pub const SPEC_9614bf40a798: BindingSpec = BindingSpec::new(
  ID_9614bf40a798,
  BindingKind::Direct,
  ABI_9614bf40a798,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_9614bf40a798 {
  const SPEC: BindingSpec = SPEC_9614bf40a798;
}

pub struct Binding_2b7f43465896;
pub const ID_2b7f43465896: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "DisableCameraLight",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.DisableCameraLight(System.UInt32)"
);
pub const ABI_2b7f43465896: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x1c, 0x25, 0x54, 0x37, 0xca, 0x7e, 0x47, 0x13, 0x0a, 0x96, 0x88, 0x4d, 0x5c, 0xe8, 0x7b, 0x40, 0xf2, 0xfb, 0x0a,
  0x11, 0xd6, 0xaa, 0x66, 0x03, 0x52, 0x6f, 0x73, 0xed, 0xe6, 0x34, 0x50, 0x76
]);
pub const SPEC_2b7f43465896: BindingSpec = BindingSpec::new(
  ID_2b7f43465896,
  BindingKind::Direct,
  ABI_2b7f43465896,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_2b7f43465896 {
  const SPEC: BindingSpec = SPEC_2b7f43465896;
}

pub struct Binding_d9424c2e3ff1;
pub const ID_d9424c2e3ff1: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "EnableCameraLight",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.EnableCameraLight(System.UInt32)"
);
pub const ABI_d9424c2e3ff1: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x4d, 0xf1, 0x97, 0xa8, 0x0f, 0x4f, 0xe4, 0xa1, 0x5f, 0x58, 0xfc, 0xa5, 0x18, 0x04, 0x64, 0xbe, 0xae, 0x35, 0x4e,
  0x93, 0x98, 0x9e, 0x62, 0x4c, 0xbc, 0x02, 0xa2, 0x62, 0xd7, 0x98, 0x60, 0x48
]);
pub const SPEC_d9424c2e3ff1: BindingSpec = BindingSpec::new(
  ID_d9424c2e3ff1,
  BindingKind::Direct,
  ABI_d9424c2e3ff1,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_d9424c2e3ff1 {
  const SPEC: BindingSpec = SPEC_d9424c2e3ff1;
}

pub struct Binding_ecaff89f2f36;
pub const ID_ecaff89f2f36: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "IsFaceCameraEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.IsFaceCameraEnabled~System.Boolean"
);
pub const ABI_ecaff89f2f36: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x3f, 0xcf, 0xef, 0x10, 0x72, 0xbb, 0xc3, 0x37, 0xf2, 0x8d, 0xdc, 0xca, 0x55, 0x08, 0x82, 0x0e, 0x92, 0xc8, 0x4a,
  0xf3, 0x08, 0xc5, 0x16, 0x5c, 0x30, 0xea, 0x81, 0x15, 0xc0, 0x36, 0x1b, 0x7a
]);
pub const SPEC_ecaff89f2f36: BindingSpec = BindingSpec::new(
  ID_ecaff89f2f36,
  BindingKind::Direct,
  ABI_ecaff89f2f36,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_ecaff89f2f36 {
  const SPEC: BindingSpec = SPEC_ecaff89f2f36;
}

pub struct Binding_c83e170b9761;
pub const ID_c83e170b9761: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "IsGazeCameraEnabled",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.IsGazeCameraEnabled~System.Boolean"
);
pub const ABI_c83e170b9761: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xeb, 0x4f, 0x21, 0xd3, 0x87, 0xb1, 0x9c, 0xb4, 0xa4, 0x19, 0xc6, 0xe5, 0x8d, 0xa7, 0x6e, 0x6c, 0x70, 0xe9, 0x12,
  0x74, 0x59, 0x48, 0x07, 0xe4, 0xdf, 0x07, 0xcb, 0xdc, 0x54, 0x61, 0x04, 0xe0
]);
pub const SPEC_c83e170b9761: BindingSpec = BindingSpec::new(
  ID_c83e170b9761,
  BindingKind::Direct,
  ABI_c83e170b9761,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_c83e170b9761 {
  const SPEC: BindingSpec = SPEC_c83e170b9761;
}

pub struct Binding_5d32adb37f6e;
pub const ID_5d32adb37f6e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "RemoveCharacterFromGPose",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.RemoveCharacterFromGPose(FFXIVClientStructs.FFXIV.Client.Game.Character.Character*)"
);
pub const ABI_5d32adb37f6e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x9c, 0x75, 0x44, 0x45, 0x72, 0x60, 0x25, 0x96, 0xd9, 0xaf, 0xf4, 0xa9, 0x61, 0x2d, 0xb7, 0xa5, 0xdb, 0x91, 0x09,
  0x1d, 0x04, 0x13, 0x62, 0x2b, 0x19, 0xaa, 0xb5, 0x3c, 0xe2, 0x18, 0xdc, 0xb6
]);
pub const SPEC_5d32adb37f6e: BindingSpec = BindingSpec::new(
  ID_5d32adb37f6e,
  BindingKind::Direct,
  ABI_5d32adb37f6e,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_5d32adb37f6e {
  const SPEC: BindingSpec = SPEC_5d32adb37f6e;
}

pub struct Binding_c957760b2ebb;
pub const ID_c957760b2ebb: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "ToggleFaceCamera",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.ToggleFaceCamera"
);
pub const ABI_c957760b2ebb: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xb2, 0xfa, 0x45, 0x8b, 0x7d, 0xed, 0x7f, 0x81, 0xc9, 0x00, 0x2f, 0xd1, 0x72, 0xee, 0x53, 0xab, 0x63, 0x78, 0xe9,
  0x14, 0x75, 0x94, 0xb8, 0x07, 0xfc, 0x7d, 0x7a, 0xc6, 0x3a, 0x08, 0x0a, 0xf2
]);
pub const SPEC_c957760b2ebb: BindingSpec = BindingSpec::new(
  ID_c957760b2ebb,
  BindingKind::Direct,
  ABI_c957760b2ebb,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_c957760b2ebb {
  const SPEC: BindingSpec = SPEC_c957760b2ebb;
}

pub struct Binding_d96ca7c2b1e8;
pub const ID_d96ca7c2b1e8: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "ToggleGazeCamera",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.ToggleGazeCamera"
);
pub const ABI_d96ca7c2b1e8: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc7, 0xa5, 0x2b, 0x44, 0x02, 0xed, 0x98, 0x2d, 0x05, 0x0d, 0xb6, 0xe5, 0xf0, 0x39, 0x8a, 0xaa, 0xb0, 0xd8, 0x99,
  0x2e, 0xed, 0xc4, 0x29, 0x89, 0xa4, 0x79, 0x92, 0x37, 0x22, 0x16, 0x5e, 0x55
]);
pub const SPEC_d96ca7c2b1e8: BindingSpec = BindingSpec::new(
  ID_d96ca7c2b1e8,
  BindingKind::Direct,
  ABI_d96ca7c2b1e8,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_d96ca7c2b1e8 {
  const SPEC: BindingSpec = SPEC_d96ca7c2b1e8;
}

pub struct Binding_6e36ae93c164;
pub const ID_6e36ae93c164: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventGPoseController",
  "ToggleMotionFreeze",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventGPoseController.ToggleMotionFreeze(System.Boolean)"
);
pub const ABI_6e36ae93c164: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x11, 0x34, 0x92, 0x9b, 0xe6, 0x6e, 0x9c, 0xc3, 0x8a, 0xa7, 0xb4, 0x4f, 0x04, 0xb9, 0x45, 0x2b, 0xa5, 0x56, 0x88,
  0x33, 0xf5, 0xc1, 0x6a, 0xa4, 0x79, 0x4c, 0xaf, 0xc0, 0xf8, 0x33, 0x00, 0xb8
]);
pub const SPEC_6e36ae93c164: BindingSpec = BindingSpec::new(
  ID_6e36ae93c164,
  BindingKind::Direct,
  ABI_6e36ae93c164,
  super::layouts_002::Layout_bed470238a95
);
impl Binding for Binding_6e36ae93c164 {
  const SPEC: BindingSpec = SPEC_6e36ae93c164;
}

pub struct Binding_cecb24052e60;
pub const ID_cecb24052e60: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "CancelByPlayerMovement",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.CancelByPlayerMovement(System.Boolean,System.Boolean)"
);
pub const ABI_cecb24052e60: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8), ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x52, 0x30, 0x83, 0x78, 0x5a, 0x70, 0xbd, 0xf6, 0x2d, 0xc2, 0x3a, 0x79, 0x05, 0x28, 0xe7, 0x68, 0x45, 0x55, 0xe2,
  0x22, 0x01, 0x66, 0x1f, 0x3f, 0xd7, 0x31, 0x87, 0x02, 0x15, 0xf0, 0x31, 0xec
]);
pub const SPEC_cecb24052e60: BindingSpec = BindingSpec::new(
  ID_cecb24052e60,
  BindingKind::Virtual,
  ABI_cecb24052e60,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_cecb24052e60 {
  const SPEC: BindingSpec = SPEC_cecb24052e60;
}

pub struct Binding_310b3f848d86;
pub const ID_310b3f848d86: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "CancelInteraction",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.CancelInteraction"
);
pub const ABI_310b3f848d86: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc4, 0xde, 0x2f, 0x42, 0x3c, 0x0d, 0x6c, 0xb6, 0xd4, 0xc8, 0x45, 0x7d, 0x33, 0xe5, 0x23, 0x02, 0xe3, 0x23, 0x7d,
  0xc0, 0x62, 0xf8, 0x55, 0x6a, 0x18, 0x41, 0x0f, 0x1c, 0x14, 0x76, 0x5a, 0x49
]);
pub const SPEC_310b3f848d86: BindingSpec = BindingSpec::new(
  ID_310b3f848d86,
  BindingKind::Virtual,
  ABI_310b3f848d86,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_310b3f848d86 {
  const SPEC: BindingSpec = SPEC_310b3f848d86;
}

pub struct Binding_bd928eb6b241;
pub const ID_bd928eb6b241: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "Dtor",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.Dtor(System.Byte)~FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler*"
);
pub const ABI_bd928eb6b241: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(8)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbd, 0xd8, 0x32, 0x49, 0x6a, 0xd7, 0x10, 0x50, 0xf2, 0x26, 0x3f, 0x72, 0x91, 0x40, 0x7a, 0x8e, 0xbf, 0x18, 0xeb,
  0x0e, 0x0e, 0xb9, 0xe6, 0x87, 0xfa, 0x71, 0x15, 0xba, 0x49, 0x35, 0xb4, 0x8c
]);
pub const SPEC_bd928eb6b241: BindingSpec = BindingSpec::new(
  ID_bd928eb6b241,
  BindingKind::Virtual,
  ABI_bd928eb6b241,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_bd928eb6b241 {
  const SPEC: BindingSpec = SPEC_bd928eb6b241;
}

pub struct Binding_bfeaaf56ec33;
pub const ID_bfeaaf56ec33: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "EndEvent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.EndEvent(System.Boolean,System.UInt32,System.UInt32)"
);
pub const ABI_bfeaaf56ec33: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(32)
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x65, 0x33, 0xb6, 0x54, 0x6c, 0x31, 0x51, 0x6a, 0x45, 0x20, 0xb6, 0x5f, 0xa2, 0x41, 0x24, 0x3c, 0x14, 0xca, 0xa5,
  0x5e, 0xc9, 0x93, 0x51, 0x5e, 0x16, 0x99, 0xc0, 0xf2, 0x71, 0x3c, 0x17, 0x9a
]);
pub const SPEC_bfeaaf56ec33: BindingSpec = BindingSpec::new(
  ID_bfeaaf56ec33,
  BindingKind::Virtual,
  ABI_bfeaaf56ec33,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_bfeaaf56ec33 {
  const SPEC: BindingSpec = SPEC_bfeaaf56ec33;
}

pub struct Binding_e3b0f080906e;
pub const ID_e3b0f080906e: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "EnterEvent",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.EnterEvent(FFXIVClientStructs.FFXIV.Client.Game.Object.GameObject*,System.Byte)"
);
pub const ABI_e3b0f080906e: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer, ValueCarrier::Integer(8)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xbe, 0x61, 0x5e, 0x64, 0xe2, 0x21, 0x72, 0x0a, 0x5b, 0x61, 0x6b, 0xf2, 0xc2, 0x2d, 0xca, 0x5e, 0x13, 0xde, 0x71,
  0xe7, 0x02, 0x0b, 0x31, 0x5a, 0x45, 0x88, 0xd0, 0x2f, 0xda, 0x0e, 0x83, 0x66
]);
pub const SPEC_e3b0f080906e: BindingSpec = BindingSpec::new(
  ID_e3b0f080906e,
  BindingKind::Virtual,
  ABI_e3b0f080906e,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_e3b0f080906e {
  const SPEC: BindingSpec = SPEC_e3b0f080906e;
}

pub struct Binding_515cc8d4b728;
pub const ID_515cc8d4b728: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetDescription",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetDescription(FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*)"
);
pub const ABI_515cc8d4b728: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Pointer],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xc3, 0x35, 0x0c, 0xd4, 0x44, 0x0b, 0xae, 0xea, 0xd8, 0xed, 0x8f, 0xb3, 0x79, 0x56, 0x5b, 0xa7, 0xf0, 0x54, 0x66,
  0xa2, 0x6d, 0xb4, 0xec, 0xe9, 0xe0, 0xc1, 0x85, 0x60, 0x58, 0xe3, 0x21, 0xb6
]);
pub const SPEC_515cc8d4b728: BindingSpec = BindingSpec::new(
  ID_515cc8d4b728,
  BindingKind::Virtual,
  ABI_515cc8d4b728,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_515cc8d4b728 {
  const SPEC: BindingSpec = SPEC_515cc8d4b728;
}

pub struct Binding_cdc620da7559;
pub const ID_cdc620da7559: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.Game.Event",
  "EventHandler",
  "GetDirectorTodos",
  "M:FFXIVClientStructs.FFXIV.Client.Game.Event.EventHandler.GetDirectorTodos~FFXIVClientStructs.STD.StdVector{FFXIVClientStructs.FFXIV.Client.Game.Event.DirectorTodo}*"
);
pub const ABI_cdc620da7559: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xa2, 0xab, 0x49, 0x08, 0x02, 0x2a, 0xee, 0x05, 0xe5, 0x31, 0x32, 0x57, 0x92, 0xc9, 0xc0, 0xb7, 0xe7, 0x95, 0x8d,
  0xd9, 0xa6, 0x74, 0x9d, 0x08, 0xee, 0x60, 0xe2, 0x02, 0xff, 0xd0, 0x6f, 0xba
]);
pub const SPEC_cdc620da7559: BindingSpec = BindingSpec::new(
  ID_cdc620da7559,
  BindingKind::Virtual,
  ABI_cdc620da7559,
  super::layouts_002::Layout_dd96d96185fd
);
impl Binding for Binding_cdc620da7559 {
  const SPEC: BindingSpec = SPEC_cdc620da7559;
}
