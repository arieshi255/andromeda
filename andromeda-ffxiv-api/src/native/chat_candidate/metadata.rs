//! Generated candidate metadata for the selected `PrintMessage` member.
//!
//! This entry is intentionally separate from `binding_metadata`; it is not in
//! the canonical catalog or any reviewed production profile.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use crate::native::support::{
  AbiContract, Binding, BindingEntry, BindingId, BindingKind, BindingRoute, BindingSpec, CallingConvention,
  DirectRoute, FieldContract, FieldKind, HiddenReturn, LayoutContract, ReceiverPlacement, RelativeFollow, Signature,
  TargetDomain, ValueCarrier
};

pub struct Binding_bbac454dc957;
pub const ID_bbac454dc957: BindingId = BindingId::new(
  "FFXIVClientStructs.FFXIV.Client.UI.Misc",
  "RaptureLogModule",
  "PrintMessage",
  "M:FFXIVClientStructs.FFXIV.Client.UI.Misc.RaptureLogModule.PrintMessage(FFXIVClientStructs.FFXIV.Client.UI.Misc.LogInfo,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,FFXIVClientStructs.FFXIV.Client.System.String.Utf8String*,System.Int32,System.Boolean)~System.UInt32"
);
pub const ABI_bbac454dc957: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[
    ValueCarrier::Integer(16),
    ValueCarrier::Pointer,
    ValueCarrier::Pointer,
    ValueCarrier::Integer(32),
    ValueCarrier::Integer(8)
  ],
  ValueCarrier::Integer(32)
)
.with_callbacks(&[])
.with_compiled_contract_hash([
  0x84, 0x7c, 0x3e, 0x7e, 0x6a, 0x6f, 0x75, 0x9c, 0x08, 0x02, 0x09, 0x36, 0x2c, 0x99, 0x6e, 0x5a, 0x2c, 0x0d, 0x41,
  0xc8, 0x5e, 0x4f, 0xcc, 0xa4, 0xee, 0x53, 0xab, 0x31, 0x54, 0xfd, 0x55, 0x91
]);
pub static LAYOUT_bbac454dc957: LayoutContract = LayoutContract::new(8827081083105962850u64, 18128u32, 8u32, 18128u32)
  .with_fields(&[
    FieldContract::new(0u32, 128u32, 8u32, 128u32, FieldKind::Aggregate),
    FieldContract::new(0u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(8u32, 8u32, 8u32, 8u32, FieldKind::Integer),
    FieldContract::new(20u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(72u32, 24u32, 8u32, 24u32, FieldKind::Aggregate),
    FieldContract::new(96u32, 24u32, 8u32, 24u32, FieldKind::Aggregate),
    FieldContract::new(128u32, 104u32, 8u32, 104u32, FieldKind::Aggregate),
    FieldContract::new(232u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(240u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(248u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(256u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(264u32, 1040u32, 1u32, 1040u32, FieldKind::Bytes),
    FieldContract::new(1312u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(1328u32, 11720u32, 1u32, 11720u32, FieldKind::Bytes),
    FieldContract::new(13232u32, 40u32, 8u32, 40u32, FieldKind::Aggregate),
    FieldContract::new(13272u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(13288u32, 4u32, 1u32, 4u32, FieldKind::Bytes),
    FieldContract::new(13293u32, 4u32, 1u32, 4u32, FieldKind::Bytes),
    FieldContract::new(13298u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13299u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13300u32, 1u32, 1u32, 1u32, FieldKind::Integer),
    FieldContract::new(13432u32, 8u32, 8u32, 8u32, FieldKind::Pointer),
    FieldContract::new(13440u32, 4u32, 4u32, 4u32, FieldKind::Integer),
    FieldContract::new(13448u32, 42u32, 8u32, 42u32, FieldKind::Aggregate)
  ]);
pub const SPEC_bbac454dc957: BindingSpec = BindingSpec::new(
  ID_bbac454dc957,
  BindingKind::Direct,
  ABI_bbac454dc957,
  LAYOUT_bbac454dc957
);
impl Binding for Binding_bbac454dc957 {
  const SPEC: BindingSpec = SPEC_bbac454dc957;
}
pub static ENTRY_bbac454dc957: BindingEntry = BindingEntry::new(
  ID_bbac454dc957,
  ABI_bbac454dc957,
  LAYOUT_bbac454dc957,
  BindingRoute::Direct(DirectRoute {
    module_id: 0x4646_585f_4d41_494e,
    signature: Signature::new(
      &[
        0xe8, 0x00, 0x00, 0x00, 0x00, 0x44, 0x39, 0xae, 0x00, 0x00, 0x00, 0x00, 0x7e
      ],
      &[
        0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff
      ]
    )
    .with_follow(RelativeFollow::Auto),
    domain: TargetDomain::MainExecutable
  })
);

pub static CANDIDATE_ENTRIES: &[BindingEntry] = &[ENTRY_bbac454dc957];
