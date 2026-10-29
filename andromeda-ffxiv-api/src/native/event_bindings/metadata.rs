//! Generated additive event bindings; frozen binding metadata remains unchanged.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use crate::native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention,
  DirectRoute, FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, RelativeFollow, Signature,
  StaticIndirection, StaticRoute, TargetDomain, ValueCarrier, VirtualRoute
};

pub struct Binding_5798e28e9281;
pub const ID_5798e28e9281: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "Framework",
  "Instance",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.Instance~FFXIVClientStructs.FFXIV.Client.System.Framework.Framework*"
);
pub const ABI_5798e28e9281: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x69, 0xfd, 0xb1, 0xc0, 0x8e, 0x09, 0x8a, 0xc3, 0xf8, 0x56, 0x08, 0x04, 0xbf, 0x8b, 0xde, 0x0e, 0xfa, 0x37, 0x4c,
  0x11, 0xea, 0x2d, 0x79, 0xb3, 0x94, 0xbf, 0xd9, 0x8b, 0xff, 0x6b, 0x82, 0x5e
]);
pub static LAYOUT_5798e28e9281: LayoutContract = LayoutContract::new(10142166871076930500u64, 13784u32, 8u32, 13784u32)
  .with_fields(&[
    FieldContract::new(0u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(8u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(9u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(10u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(12u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(16u32, 1104u32, 8u32, 1104u32, FieldKind::Aggregate),
    FieldContract::new(1120u32, 272u32, 8u32, 272u32, FieldKind::Aggregate),
    FieldContract::new(1392u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1408u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(1409u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(1416u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1424u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(1432u32, 528u32, 8u32, 528u32, FieldKind::Aggregate),
    FieldContract::new(1960u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1968u32, 588u32, 4u32, 588u32, FieldKind::Aggregate),
    FieldContract::new(2556u32, 48u32, 4u32, 48u32, FieldKind::Aggregate),
    FieldContract::new(2604u32, 1172u32, 2u32, 1172u32, FieldKind::Aggregate),
    FieldContract::new(3776u32, 588u32, 4u32, 588u32, FieldKind::Aggregate),
    FieldContract::new(4364u32, 48u32, 4u32, 48u32, FieldKind::Aggregate),
    FieldContract::new(4412u32, 1172u32, 2u32, 1172u32, FieldKind::Aggregate),
    FieldContract::new(5752u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(5760u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(5761u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(5768u32, 24u32, 8u32, 24u32, FieldKind::Aggregate),
    FieldContract::new(5792u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(5800u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5808u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5824u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5828u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5832u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5836u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5840u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(5848u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5856u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5864u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5872u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5888u32, 112u32, 8u32, 112u32, FieldKind::Aggregate),
    FieldContract::new(6000u32, 64u32, 8u32, 64u32, FieldKind::Aggregate),
    FieldContract::new(6072u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6092u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6096u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6100u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6104u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(6116u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6120u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6644u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(7684u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(8724u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(11064u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11072u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11096u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11112u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11120u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11136u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11144u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11152u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11216u32, 40u32, 8u32, 40u32, FieldKind::Aggregate),
    FieldContract::new(11256u32, 256u32, 1u32, 256u32, FieldKind::Bytes),
    FieldContract::new(11512u32, 2048u32, 1u32, 2048u32, FieldKind::Bytes),
    FieldContract::new(13576u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13592u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(13756u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13760u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(13768u32, 8u32, 8u32, 8u32, FieldKind::Integer)
  ]);
pub const SPEC_5798e28e9281: BindingSpec = BindingSpec::new(
  ID_5798e28e9281,
  BindingKind::Static,
  ABI_5798e28e9281,
  LAYOUT_5798e28e9281
);
impl Binding for Binding_5798e28e9281 {
  const SPEC: BindingSpec = SPEC_5798e28e9281;
}
pub static ENTRY_5798e28e9281: BindingEntry = BindingEntry::new(
  ID_5798e28e9281,
  ABI_5798e28e9281,
  LAYOUT_5798e28e9281,
  BindingRoute::Static(StaticRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[0x48, 0x8b, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x8b, 0x7c, 0x24],
      &[0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Explicit { offsets: &[3u16] }),
    indirection: StaticIndirection::Pointer,
    length: 13784u64
  })
);

pub struct Binding_bd062a609896;
pub const ID_bd062a609896: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.System.Framework",
  "Framework",
  "Tick",
  "M:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.Tick~System.Boolean"
);
pub const ABI_bd062a609896: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(8)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x14, 0x3d, 0x51, 0xcf, 0xc2, 0x14, 0xdb, 0x22, 0xdd, 0x53, 0x59, 0xe4, 0x07, 0xb6, 0x0f, 0xba, 0x9c, 0x41, 0x45,
  0x76, 0x2d, 0xc5, 0x57, 0xac, 0x9f, 0x56, 0x8f, 0x08, 0x58, 0xa5, 0x03, 0x35
]);
pub static LAYOUT_bd062a609896: LayoutContract = LayoutContract::new(10142166871076930500u64, 13784u32, 8u32, 13784u32)
  .with_fields(&[
    FieldContract::new(0u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(8u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(9u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(10u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(12u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(16u32, 1104u32, 8u32, 1104u32, FieldKind::Aggregate),
    FieldContract::new(1120u32, 272u32, 8u32, 272u32, FieldKind::Aggregate),
    FieldContract::new(1392u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1408u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(1409u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(1416u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1424u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(1432u32, 528u32, 8u32, 528u32, FieldKind::Aggregate),
    FieldContract::new(1960u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1968u32, 588u32, 4u32, 588u32, FieldKind::Aggregate),
    FieldContract::new(2556u32, 48u32, 4u32, 48u32, FieldKind::Aggregate),
    FieldContract::new(2604u32, 1172u32, 2u32, 1172u32, FieldKind::Aggregate),
    FieldContract::new(3776u32, 588u32, 4u32, 588u32, FieldKind::Aggregate),
    FieldContract::new(4364u32, 48u32, 4u32, 48u32, FieldKind::Aggregate),
    FieldContract::new(4412u32, 1172u32, 2u32, 1172u32, FieldKind::Aggregate),
    FieldContract::new(5752u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(5760u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(5761u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(5768u32, 24u32, 8u32, 24u32, FieldKind::Aggregate),
    FieldContract::new(5792u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(5800u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5808u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5824u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5828u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5832u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5836u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5840u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(5848u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5856u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5864u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(5872u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(5888u32, 112u32, 8u32, 112u32, FieldKind::Aggregate),
    FieldContract::new(6000u32, 64u32, 8u32, 64u32, FieldKind::Aggregate),
    FieldContract::new(6072u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6092u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6096u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6100u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(6104u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(6116u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6120u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(6644u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(7684u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(8724u32, 520u32, 1u32, 520u32, FieldKind::Bytes),
    FieldContract::new(11064u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11072u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11096u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11112u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11120u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11136u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11144u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11152u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(11216u32, 40u32, 8u32, 40u32, FieldKind::Aggregate),
    FieldContract::new(11256u32, 256u32, 1u32, 256u32, FieldKind::Bytes),
    FieldContract::new(11512u32, 2048u32, 1u32, 2048u32, FieldKind::Bytes),
    FieldContract::new(13576u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13592u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(13756u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13760u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(13768u32, 8u32, 8u32, 8u32, FieldKind::Integer)
  ]);
pub const SPEC_bd062a609896: BindingSpec = BindingSpec::new(
  ID_bd062a609896,
  BindingKind::Virtual,
  ABI_bd062a609896,
  LAYOUT_bd062a609896
);
impl Binding for Binding_bd062a609896 {
  const SPEC: BindingSpec = SPEC_bd062a609896;
}
pub static ENTRY_bd062a609896: BindingEntry = BindingEntry::new(
  ID_bd062a609896,
  ABI_bd062a609896,
  LAYOUT_bd062a609896,
  BindingRoute::Virtual(VirtualRoute {
    module_id: 0x4646_585f_4d41_494e,
    slot: 4u32,
    receiver_adjustment: 0i64,
    domain: TargetDomain::MainExecutable
  })
);

pub struct Binding_21b1ff199ed6;
pub const ID_21b1ff199ed6: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Agent",
  "AgentModule",
  "GetAgentByInternalId",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentModule.GetAgentByInternalId(FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentId)~FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentInterface*"
);
pub const ABI_21b1ff199ed6: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[ValueCarrier::Integer(32)],
  ValueCarrier::Pointer
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0xf5, 0xab, 0xfd, 0xce, 0x77, 0xd9, 0xcc, 0xdd, 0x06, 0x17, 0x0b, 0xec, 0xbb, 0xad, 0x6b, 0xdf, 0x00, 0x0b, 0xc6,
  0x4b, 0x04, 0x1b, 0x2a, 0xe9, 0xe6, 0x00, 0x92, 0xbe, 0xa4, 0x92, 0x07, 0x33
]);
pub static LAYOUT_21b1ff199ed6: LayoutContract = LayoutContract::new(13228676366106920906u64, 4120u32, 8u32, 4120u32)
  .with_fields(&[
    FieldContract::new(8u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(16u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(20u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(24u32, 4u32, 4u32, 4u32, FieldKind::Float),
    FieldContract::new(32u32, 4072u32, 1u32, 4072u32, FieldKind::Bytes),
    FieldContract::new(4104u32, 16u32, 8u32, 16u32, FieldKind::Aggregate)
  ]);
pub const SPEC_21b1ff199ed6: BindingSpec = BindingSpec::new(
  ID_21b1ff199ed6,
  BindingKind::Direct,
  ABI_21b1ff199ed6,
  LAYOUT_21b1ff199ed6
);
impl Binding for Binding_21b1ff199ed6 {
  const SPEC: BindingSpec = SPEC_21b1ff199ed6;
}
pub static ENTRY_21b1ff199ed6: BindingEntry = BindingEntry::new(
  ID_21b1ff199ed6,
  ABI_21b1ff199ed6,
  LAYOUT_21b1ff199ed6,
  BindingRoute::Direct(DirectRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[0xe8, 0x00, 0x00, 0x00, 0x00, 0x83, 0x7b, 0x48, 0x00],
      &[0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static EVENT_ENTRIES: &[BindingEntry] = &[ENTRY_5798e28e9281, ENTRY_bd062a609896, ENTRY_21b1ff199ed6];
