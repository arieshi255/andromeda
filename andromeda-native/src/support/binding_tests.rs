use super::{
  AbiContract, BindingEntry, BindingError, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
  CallingConvention, DirectRoute, HiddenReturn, LayoutContract, ReceiverPlacement, Signature, TargetDomain,
  ValueCarrier
};

const ID: BindingId = BindingId::new("fixture", "Thing", "value", "() -> u32");
const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const LAYOUT: LayoutContract = LayoutContract::new(7, 4, 4, 4);
const SPEC: BindingSpec = BindingSpec::new(ID, BindingKind::Direct, ABI, LAYOUT);
const ENTRY: BindingEntry = BindingEntry::new(
  ID,
  ABI,
  LAYOUT,
  BindingRoute::Direct(DirectRoute {
    module_id: 11,
    signature: Signature::new(b"\x90", b"\x01"),
    domain: TargetDomain::MainExecutable
  })
);

#[test]
fn profile_contract_is_immutable_and_exact() {
  static ENTRIES: &[BindingEntry] = &[ENTRY];
  let profile = BindingProfile::new(3, ENTRIES);
  assert!(profile.validate().is_ok());
  assert!(profile.entry(ID).unwrap().compatible_with(&SPEC));
}

#[test]
fn duplicate_or_missing_entries_fail_closed() {
  static DUPLICATES: &[BindingEntry] = &[ENTRY, ENTRY];
  let duplicate = BindingProfile::new(3, DUPLICATES);
  assert_eq!(duplicate.validate(), Err(BindingError::DuplicateEntry));
  assert!(matches!(
    duplicate.entry(BindingId::new("fixture", "Thing", "missing", "()")),
    Err(BindingError::MissingProfileEntry)
  ));
}
