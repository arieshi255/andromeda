//! Generated two-ID lifecycle supplement; frozen profile is unchanged.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]
use crate::native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention,
  FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, TargetDomain, ValueCarrier, VirtualRoute
};
pub struct Binding_a307cf494866;
pub const ID_a307cf494866: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentInterface",
  "OnGameEvent",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface.OnGameEvent(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentGameEvent)"
);
pub const ABI_a307cf494866: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xdc, 0xbe, 0x95, 0xd5, 0x1d, 0x41, 0x30, 0xa3, 0xd4, 0x6d, 0x08, 0xc6, 0xee, 0x90, 0x5d, 0xbf, 0x8f, 0x99, 0x13,
  0x09, 0x2a, 0x61, 0xfa, 0x9e, 0xf3, 0xe6, 0xe5, 0xf5, 0x8b, 0x0d, 0x76, 0x10
]);
pub static LAYOUT_a307cf494866: LayoutContract = LayoutContract::new(12744645343101666872u64, 40u32, 8u32, 40u32)
  .with_fields(&[
    FieldContract::new(0, 8, 8, 8, FieldKind::Aggregate),
    FieldContract::new(0, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(16, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(24, 8, 8, 8, FieldKind::Pointer),
    FieldContract::new(32, 4, 4, 4, FieldKind::Integer)
  ]);
pub const SPEC_a307cf494866: BindingSpec = BindingSpec::new(
  ID_a307cf494866,
  BindingKind::Virtual,
  ABI_a307cf494866,
  LAYOUT_a307cf494866
);
impl Binding for Binding_a307cf494866 {
  const SPEC: BindingSpec = SPEC_a307cf494866;
}
pub static ENTRY_a307cf494866: BindingEntry = BindingEntry::new(
  ID_a307cf494866,
  ABI_a307cf494866,
  LAYOUT_a307cf494866,
  BindingRoute::Virtual(VirtualRoute {
    module_id: 0x4646_585f_4d41_494e,
    slot: 10,
    receiver_adjustment: 0,
    domain: TargetDomain::MainExecutable
  })
);
pub struct Binding_7d5cf48eaa6a;
pub const ID_7d5cf48eaa6a: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Component.GUI",
  "AtkEventListener",
  "ReceiveEvent",
  "M:FFXIVClientStructs.FFXIV.Component.GUI.AtkEventListener.ReceiveEvent(FFXIVClientStructs.FFXIV.Component.GUI.AtkEventType,System.Int32,FFXIVClientStructs.FFXIV.Component.GUI.AtkEvent*,FFXIVClientStructs.FFXIV.Component.GUI.AtkEventData*)"
);
pub const ABI_7d5cf48eaa6a: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(8),
    ValueCarrier::Integer(32),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer
  ],
  ValueCarrier::Void
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x6f, 0xff, 0xbe, 0xf4, 0x8f, 0x72, 0x3c, 0x49, 0xed, 0x07, 0x88, 0x54, 0x48, 0xdf, 0x0a, 0xcb, 0xba, 0x9e, 0x90,
  0x5d, 0x8e, 0x67, 0x35, 0x4b, 0xa9, 0xbe, 0xa2, 0x28, 0x90, 0x80, 0xde, 0xeb
]);
pub static LAYOUT_7d5cf48eaa6a: LayoutContract = LayoutContract::new(8191412091204335202u64, 8u32, 8u32, 8u32)
  .with_fields(&[FieldContract::new(0, 8, 8, 8, FieldKind::Pointer)]);
pub const SPEC_7d5cf48eaa6a: BindingSpec = BindingSpec::new(
  ID_7d5cf48eaa6a,
  BindingKind::Virtual,
  ABI_7d5cf48eaa6a,
  LAYOUT_7d5cf48eaa6a
);
impl Binding for Binding_7d5cf48eaa6a {
  const SPEC: BindingSpec = SPEC_7d5cf48eaa6a;
}
pub static ENTRY_7d5cf48eaa6a: BindingEntry = BindingEntry::new(
  ID_7d5cf48eaa6a,
  ABI_7d5cf48eaa6a,
  LAYOUT_7d5cf48eaa6a,
  BindingRoute::Virtual(VirtualRoute {
    module_id: 0x4646_585f_4d41_494e,
    slot: 2,
    receiver_adjustment: 0,
    domain: TargetDomain::MainExecutable
  })
);
pub static LIFECYCLE_ENTRIES: &[BindingEntry] = &[ENTRY_a307cf494866, ENTRY_7d5cf48eaa6a];
