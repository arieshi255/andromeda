use super::{
  AbiContract, Admission, Binding, BindingEntry, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
  CallingConvention, ContextError, HiddenReturn, LayoutContract, ModuleIdentity, NativeExecutionContext,
  NativeProvider, ProviderError, ReceiverPlacement, Signature, StaticIndirection, StaticRoute, TargetDomain,
  ValueCarrier
};
use std::sync::atomic::{AtomicU64, Ordering};

const ID: BindingId = BindingId::new("fixture", "Nullable", "current", "*mut Record");
const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Pointer
);
const LAYOUT: LayoutContract = LayoutContract::new(17, 8, 8, 8);
const ENTRY: BindingEntry = BindingEntry::new(
  ID,
  ABI,
  LAYOUT,
  BindingRoute::Static(StaticRoute {
    module_id: 11,
    signature: Signature::new(b"\x94", b"\x01"),
    indirection: StaticIndirection::Pointer,
    length: 8
  })
);
static PROFILE: BindingProfile = BindingProfile::new(3, &[ENTRY]);

struct NullableBinding;
impl Binding for NullableBinding {
  const SPEC: BindingSpec = BindingSpec::new(ID, BindingKind::Static, ABI, LAYOUT);
}

struct FixtureProvider {
  generation: AtomicU64,
  slot_value: AtomicU64,
  admission: Admission
}

impl FixtureProvider {
  fn new(slot_value: u64) -> Self {
    Self {
      generation: AtomicU64::new(1),
      slot_value: AtomicU64::new(slot_value),
      admission: Admission::new()
    }
  }
}

impl NativeProvider for FixtureProvider {
  fn identity(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: 3,
      module_id: 11,
      image_base: 0x1000,
      image_size: 0x10000
    }
  }

  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if address != 0x4000 || output.len() != 8 {
      return Err(ProviderError::ReadFailed);
    }
    output.copy_from_slice(&self.slot_value.load(Ordering::Acquire).to_le_bytes());
    Ok(())
  }

  fn find_signature(&self, _signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    Ok(vec![0x4000])
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    if address == 0x4000 {
      return length == 8;
    }
    address == 0x5000 && length == 8
  }

  fn is_executable(&self, _address: u64, _domain: TargetDomain) -> bool {
    false
  }

  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(&PROFILE)
  }

  fn acquire_admission(&self) -> Result<super::AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

#[test]
fn nullable_static_access_retains_admission_and_observes_restore() {
  let provider = FixtureProvider::new(0);
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let prepared = context.prepare_data::<NullableBinding>().expect("nullable preparation");
  assert_eq!(provider.admission.active(), 1);
  assert_eq!(prepared.optional_data(), None);
  assert_eq!(prepared.revalidate(&context).unwrap(), None);

  provider.slot_value.store(0x5000, Ordering::Release);
  let current = prepared.revalidate(&context).unwrap().expect("restored record");
  assert_eq!(current.address(), 0x5000);
  assert_eq!(provider.admission.active(), 1);
  drop(prepared);
  assert!(provider.admission.is_quiescent());
}

#[test]
fn nullable_static_revalidation_rejects_revoked_context() {
  let provider = FixtureProvider::new(0);
  let context = unsafe { NativeExecutionContext::new(&provider) };
  let prepared = context.prepare_data::<NullableBinding>().expect("nullable preparation");
  provider.generation.store(2, Ordering::Release);
  assert_eq!(prepared.revalidate(&context), Err(ContextError::StaleGeneration));
  assert_eq!(provider.admission.active(), 1);
}
