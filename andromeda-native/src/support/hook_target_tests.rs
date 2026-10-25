use super::{
  AbiContract, Admission, Binding, BindingEntry, BindingError, BindingId, BindingKind, BindingProfile, BindingRoute,
  BindingSpec, CallingConvention, ContextError, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity,
  NativeExecutionContext, NativeProvider, ProviderError, ReceiverPlacement, Signature, StaticIndirection, StaticRoute,
  TargetDomain, ValueCarrier, VirtualRoute
};
use std::sync::{
  Arc, Weak,
  atomic::{AtomicU64, AtomicUsize, Ordering}
};

const DIRECT_ID: BindingId = BindingId::new("fixture", "Thing", "direct", "() -> u32");
const MEMBER_ID: BindingId = BindingId::new("fixture", "Thing", "member", "() -> u32");
const VIRTUAL_ID: BindingId = BindingId::new("fixture", "Thing", "virtual", "() -> u32");
const STATIC_ID: BindingId = BindingId::new("fixture", "Thing", "static", "u32");
const MODULE_ID: BindingId = BindingId::new("fixture", "Thing", "wrong_module", "() -> u32");
const SAME_CONTRACT_ID: BindingId = BindingId::new("fixture", "OtherThing", "same_contract", "() -> u32");

const DIRECT_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const MEMBER_ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const LAYOUT: LayoutContract = LayoutContract::new(7, 4, 4, 4);
const WRONG_SCHEMA: LayoutContract = LayoutContract::new(8, 4, 4, 4);

const DIRECT_ROUTE: BindingRoute = BindingRoute::Direct(DirectRoute {
  module_id: 11,
  signature: Signature::new(b"\x90", b"\x01"),
  domain: TargetDomain::MainExecutable
});
const MEMBER_ROUTE: BindingRoute = BindingRoute::Direct(DirectRoute {
  module_id: 11,
  signature: Signature::new(b"\x91", b"\x01"),
  domain: TargetDomain::MainExecutable
});
const VIRTUAL_ROUTE: BindingRoute = BindingRoute::Virtual(VirtualRoute {
  module_id: 11,
  slot: 4,
  receiver_adjustment: 0x10,
  domain: TargetDomain::MainExecutable
});
const STATIC_ROUTE: BindingRoute = BindingRoute::Static(StaticRoute {
  module_id: 11,
  signature: Signature::new(b"\x92", b"\x01"),
  indirection: StaticIndirection::Pointer,
  length: 4
});
const WRONG_MODULE_ROUTE: BindingRoute = BindingRoute::Direct(DirectRoute {
  module_id: 99,
  signature: Signature::new(b"\x93", b"\x01"),
  domain: TargetDomain::MainExecutable
});

const DIRECT_ENTRY: BindingEntry = BindingEntry::new(DIRECT_ID, DIRECT_ABI, LAYOUT, DIRECT_ROUTE);
const MEMBER_ENTRY: BindingEntry = BindingEntry::new(MEMBER_ID, MEMBER_ABI, LAYOUT, MEMBER_ROUTE);
const VIRTUAL_ENTRY: BindingEntry = BindingEntry::new(VIRTUAL_ID, MEMBER_ABI, LAYOUT, VIRTUAL_ROUTE);
const STATIC_ENTRY: BindingEntry = BindingEntry::new(STATIC_ID, DIRECT_ABI, LAYOUT, STATIC_ROUTE);
const MODULE_ENTRY: BindingEntry = BindingEntry::new(MODULE_ID, DIRECT_ABI, LAYOUT, WRONG_MODULE_ROUTE);
const SAME_CONTRACT_ENTRY: BindingEntry = BindingEntry::new(SAME_CONTRACT_ID, DIRECT_ABI, LAYOUT, DIRECT_ROUTE);
static PROFILE: BindingProfile = BindingProfile::new(
  3,
  &[
    DIRECT_ENTRY,
    MEMBER_ENTRY,
    VIRTUAL_ENTRY,
    STATIC_ENTRY,
    MODULE_ENTRY,
    SAME_CONTRACT_ENTRY
  ]
);
static PROFILE_TWO: BindingProfile = BindingProfile::new(
  4,
  &[
    DIRECT_ENTRY,
    MEMBER_ENTRY,
    VIRTUAL_ENTRY,
    STATIC_ENTRY,
    MODULE_ENTRY,
    SAME_CONTRACT_ENTRY
  ]
);

struct DirectBinding;
impl Binding for DirectBinding {
  const SPEC: BindingSpec = BindingSpec::new(DIRECT_ID, BindingKind::Direct, DIRECT_ABI, LAYOUT);
}

struct MemberBinding;
impl Binding for MemberBinding {
  const SPEC: BindingSpec = BindingSpec::new(MEMBER_ID, BindingKind::Direct, MEMBER_ABI, LAYOUT);
}

struct VirtualBinding;
impl Binding for VirtualBinding {
  const SPEC: BindingSpec = BindingSpec::new(VIRTUAL_ID, BindingKind::Virtual, MEMBER_ABI, LAYOUT);
}

struct StaticBinding;
impl Binding for StaticBinding {
  const SPEC: BindingSpec = BindingSpec::new(STATIC_ID, BindingKind::Static, DIRECT_ABI, LAYOUT);
}

struct WrongAbiBinding;
impl Binding for WrongAbiBinding {
  const SPEC: BindingSpec = BindingSpec::new(DIRECT_ID, BindingKind::Direct, MEMBER_ABI, LAYOUT);
}

struct WrongSchemaBinding;
impl Binding for WrongSchemaBinding {
  const SPEC: BindingSpec = BindingSpec::new(DIRECT_ID, BindingKind::Direct, DIRECT_ABI, WRONG_SCHEMA);
}

struct WrongModuleBinding;
impl Binding for WrongModuleBinding {
  const SPEC: BindingSpec = BindingSpec::new(MODULE_ID, BindingKind::Direct, DIRECT_ABI, LAYOUT);
}

struct SameContractBinding;
impl Binding for SameContractBinding {
  const SPEC: BindingSpec = BindingSpec::new(SAME_CONTRACT_ID, BindingKind::Direct, DIRECT_ABI, LAYOUT);
}

fn direct_target() {}

fn direct_address() -> u64 {
  direct_target as *const () as usize as u64
}

struct FixtureProvider {
  profile_id: u64,
  module_id: AtomicU64,
  generation: AtomicU64,
  admission: Admission,
  code: AtomicU64,
  finds: AtomicUsize,
  reads: AtomicUsize
}

impl FixtureProvider {
  fn new(admission: Admission) -> Self {
    Self::with_profile(admission, 3)
  }

  fn with_profile(admission: Admission, profile_id: u64) -> Self {
    Self {
      profile_id,
      module_id: AtomicU64::new(11),
      generation: AtomicU64::new(1),
      admission,
      code: AtomicU64::new(direct_address()),
      finds: AtomicUsize::new(0),
      reads: AtomicUsize::new(0)
    }
  }

  fn identity_value(&self) -> ModuleIdentity {
    ModuleIdentity {
      profile_id: self.profile_id,
      module_id: self.module_id.load(Ordering::Acquire),
      image_base: 0x1000,
      image_size: 0x10000
    }
  }
}

impl NativeProvider for FixtureProvider {
  fn identity(&self) -> ModuleIdentity {
    self.identity_value()
  }

  fn generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    self.reads.fetch_add(1, Ordering::Relaxed);
    let value = if address == 0x2010 {
      0x3000
    } else if address == 0x3020 {
      self.code.load(Ordering::Acquire)
    } else {
      return Err(ProviderError::ReadFailed);
    };
    if output.len() != 8 {
      return Err(ProviderError::ReadFailed);
    }
    output.copy_from_slice(&value.to_le_bytes());
    Ok(())
  }

  fn find_signature(&self, _signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    self.finds.fetch_add(1, Ordering::Relaxed);
    Ok(vec![self.code.load(Ordering::Acquire)])
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    length == 8 && (address == 0x2010 || address == 0x3020)
  }

  fn is_executable(&self, address: u64, _domain: TargetDomain) -> bool {
    address == self.code.load(Ordering::Acquire)
  }

  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(if self.profile_id == 3 { &PROFILE } else { &PROFILE_TWO })
  }

  fn acquire_admission(&self) -> Result<super::AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

fn context(provider: &FixtureProvider) -> NativeExecutionContext<'_, FixtureProvider> {
  unsafe { NativeExecutionContext::new(provider) }
}

#[test]
fn direct_hook_resolves_actual_code_without_a_receiver() {
  let provider = FixtureProvider::new(Admission::new());
  let context = context(&provider);
  let hook = context.prepare_hook::<DirectBinding>(None).expect("direct hook");
  assert_eq!(hook.revalidate(&context).unwrap(), direct_address());
  assert_eq!(provider.finds.load(Ordering::Relaxed), 1);
}

#[test]
fn direct_member_hook_does_not_require_a_dummy_receiver() {
  let provider = FixtureProvider::new(Admission::new());
  let context = context(&provider);
  let hook = context.prepare_hook::<MemberBinding>(None).expect("member hook");
  assert_eq!(hook.revalidate(&context).unwrap(), direct_address());
}

#[test]
fn hook_identity_requires_the_originating_binding_contract() {
  let provider = FixtureProvider::new(Admission::new());
  let context = context(&provider);
  let hook = context.prepare_hook::<DirectBinding>(None).expect("direct hook");
  assert_eq!(
    hook.validate_for::<SameContractBinding>(&context),
    Err(ContextError::Binding(BindingError::ContractMismatch))
  );
}

#[test]
fn hook_identity_distinguishes_bindings_and_contexts_across_profiles() {
  let first = FixtureProvider::new(Admission::new());
  let first_context = context(&first);
  let direct = first_context.prepare_hook::<DirectBinding>(None).expect("direct hook");
  let direct_identity = direct
    .validate_for::<DirectBinding>(&first_context)
    .expect("direct identity");
  let virtual_hook = first_context
    .prepare_hook::<VirtualBinding>(Some(0x2000))
    .expect("virtual hook");
  let virtual_identity = virtual_hook
    .validate_for::<VirtualBinding>(&first_context)
    .expect("virtual identity");
  assert!(direct_identity.same_context(&virtual_identity));
  assert_ne!(direct_identity, virtual_identity);
  assert_eq!(direct_identity.module_identity().profile_id, 3);
  assert_eq!(direct_identity.generation(), 1);
  assert_eq!(direct_identity.address(), direct_address());
  assert_eq!(first.admission.active(), 2);

  let second = FixtureProvider::with_profile(Admission::new(), 4);
  let second_context = context(&second);
  let second_hook = second_context
    .prepare_hook::<DirectBinding>(None)
    .expect("second profile hook");
  let second_identity = second_hook
    .validate_for::<DirectBinding>(&second_context)
    .expect("second profile identity");
  assert_eq!(second_identity.module_identity().profile_id, 4);
  assert!(!direct_identity.same_context(&second_identity));
  assert_ne!(direct_identity, second_identity);
}

#[test]
fn hook_identity_rejects_target_change_generation_module_and_provider_context() {
  let provider = FixtureProvider::new(Admission::new());
  let execution_context = context(&provider);
  let hook = execution_context.prepare_hook::<DirectBinding>(None).expect("hook");
  provider.code.store(0xdead, Ordering::Release);
  assert_eq!(
    hook.validate_for::<DirectBinding>(&execution_context),
    Err(ContextError::TargetOutsideDomain)
  );
  provider.code.store(direct_address(), Ordering::Release);
  let generation_hook = execution_context
    .prepare_hook::<DirectBinding>(None)
    .expect("hook after restore");
  provider.generation.store(2, Ordering::Release);
  assert_eq!(
    generation_hook.validate_for::<DirectBinding>(&execution_context),
    Err(ContextError::StaleGeneration)
  );

  let module_provider = FixtureProvider::new(Admission::new());
  let module_context = context(&module_provider);
  let module_hook = module_context.prepare_hook::<DirectBinding>(None).expect("module hook");
  module_provider.module_id.store(12, Ordering::Release);
  assert_eq!(
    module_hook.validate_for::<DirectBinding>(&module_context),
    Err(ContextError::IdentityChanged)
  );

  let other_provider = FixtureProvider::with_profile(Admission::new(), 4);
  let other_context = context(&other_provider);
  assert_eq!(
    hook.validate_for::<DirectBinding>(&other_context),
    Err(ContextError::StaleGeneration)
  );
}

#[test]
fn virtual_hook_requires_receiver_and_uses_profile_adjustment() {
  let provider = FixtureProvider::new(Admission::new());
  let context = context(&provider);
  assert!(matches!(
    context.prepare_hook::<VirtualBinding>(None),
    Err(ContextError::InvalidVirtualObject)
  ));
  let hook = context
    .prepare_hook::<VirtualBinding>(Some(0x2000))
    .expect("virtual hook");
  assert_eq!(hook.revalidate(&context).unwrap(), direct_address());
  assert_eq!(provider.reads.load(Ordering::Relaxed), 2);
}

#[test]
fn compatibility_module_and_static_routes_fail_before_code_resolution() {
  let provider = FixtureProvider::new(Admission::new());
  let context = context(&provider);
  assert!(matches!(
    context.prepare_hook::<WrongAbiBinding>(None),
    Err(ContextError::Binding(BindingError::ContractMismatch))
  ));
  assert!(matches!(
    context.prepare_hook::<WrongSchemaBinding>(None),
    Err(ContextError::Binding(BindingError::ContractMismatch))
  ));
  assert!(matches!(
    context.prepare_hook::<WrongModuleBinding>(None),
    Err(ContextError::Binding(BindingError::ProfileMismatch))
  ));
  assert!(matches!(
    context.prepare_hook::<StaticBinding>(None),
    Err(ContextError::Binding(BindingError::WrongRoute))
  ));
  assert_eq!(provider.finds.load(Ordering::Relaxed), 0);
  assert_eq!(provider.reads.load(Ordering::Relaxed), 0);
}

#[test]
fn admitted_hook_survives_revocation_and_retains_owner_through_reentry() {
  let owner = Arc::new(());
  let weak: Weak<()> = Arc::downgrade(&owner);
  let provider = FixtureProvider::new(Admission::with_owner(owner));
  let context = context(&provider);
  let hook = context.prepare_hook::<DirectBinding>(None).expect("hook");
  let nested = context.prepare_hook::<DirectBinding>(None).expect("reentrant hook");
  assert_eq!(provider.admission.active(), 2);
  provider.admission.close();
  assert_eq!(hook.revalidate(&context).unwrap(), direct_address());
  assert!(context.prepare_hook::<DirectBinding>(None).is_err());
  drop(nested);
  drop(context);
  drop(provider);
  assert!(weak.upgrade().is_some());
  drop(hook);
  assert!(weak.upgrade().is_none());
}
