use super::*;
use crate::services::{CommonServices, VerifiedNativeIdentity};
use andromeda_native::support::*;
use std::sync::atomic::AtomicUsize;
type Fn = unsafe extern "win64" fn(*mut u64) -> u32;
const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::FirstArgument,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const ENTRY: BindingEntry = BindingEntry::new(
  BindingId::new("fixture.vtable", "Object", "call", "() -> u32"),
  ABI,
  LayoutContract::new(901, 8, 8, 8),
  BindingRoute::Virtual(VirtualRoute {
    module_id: 11,
    slot: 3,
    receiver_adjustment: 0,
    domain: TargetDomain::MainExecutable
  })
);
static PROFILE: BindingProfile = BindingProfile::new(901, &[ENTRY]);
struct B;
impl Binding for B {
  const SPEC: BindingSpec = BindingSpec::new(ENTRY.id, BindingKind::Virtual, ABI, ENTRY.layout);
}
unsafe impl HookBinding for B {
  type Function = Fn;
}
struct Owner(AtomicUsize);
unsafe extern "win64" fn original(_: *mut u64) -> u32 {
  71
}
unsafe extern "win64" fn detour(this: *mut u64) -> u32 {
  let table = unsafe { lookup(this as u64) }.unwrap();
  let f = unsafe { table.original::<Fn>(3) };
  if let Ok(_lease) = table.admit() {
    table.owner::<Owner>().unwrap().0.fetch_add(1, Ordering::Relaxed);
  }
  unsafe { f(this) }
}
#[test]
fn resident_tables_publish_cache_preserve_calls_and_reject_foreign_context() {
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0x901, "").unwrap();
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: 901,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(0x901, module.clone(), identity, &PROFILE)
    .unwrap();
  let c = unsafe { NativeExecutionContext::new(&provider) };
  let source = vec![original as *const () as u64; 60].into_boxed_slice();
  let mut a = source.as_ptr() as u64;
  let mut b = a;
  let owner = Arc::new(Owner(AtomicUsize::new(0)));
  let gate = Admission::new();
  let slots = vec![prepare_slot::<B, _>(&c, &mut a as *mut _ as u64, detour).unwrap()];
  let table = unsafe {
    install(
      &c,
      &mut a as *mut _ as u64,
      60,
      slots,
      owner.clone(),
      gate.clone(),
      module.clone()
    )
  }
  .unwrap();
  assert_eq!(a, table.address());
  assert_ne!(a, source.as_ptr() as u64);
  assert_eq!(source[3], original as *const () as u64);
  assert_eq!(table.routed[40], source[40]);
  let slots = vec![prepare_slot::<B, _>(&c, &mut b as *mut _ as u64, detour).unwrap()];
  let cached = unsafe {
    install(
      &c,
      &mut b as *mut _ as u64,
      60,
      slots,
      owner.clone(),
      gate.clone(),
      module.clone()
    )
  }
  .unwrap();
  assert!(Arc::ptr_eq(&table, &cached));
  let slots = vec![prepare_slot::<B, _>(&c, &mut a as *mut _ as u64, detour).unwrap()];
  let idempotent = unsafe {
    install(
      &c,
      &mut a as *mut _ as u64,
      60,
      slots,
      owner.clone(),
      gate.clone(),
      module.clone()
    )
  }
  .unwrap();
  assert!(Arc::ptr_eq(&idempotent, &table));
  let f: Fn = unsafe { std::mem::transmute_copy(&table.routed[3]) };
  assert_eq!(unsafe { f(&mut a) }, 71);
  assert_eq!(owner.0.load(Ordering::Acquire), 1);
  let call = c.prepare::<B>(&mut a as *mut _ as u64).unwrap();
  let f: Fn = unsafe { std::mem::transmute_copy(&call.revalidate(&c).unwrap()) };
  assert_eq!(
    unsafe { f(&mut a) },
    71,
    "ordinary generated-call resolution still finds original code under unchanged domain checks"
  );
  let other = services
    .native_provider(0x901, module.clone(), identity, &PROFILE)
    .unwrap();
  assert!(original_table(&other, a).is_err());
  gate.close();
  let slots = vec![prepare_slot::<B, _>(&c, &mut a as *mut _ as u64, detour).unwrap()];
  assert!(matches!(
    unsafe {
      install(
        &c,
        &mut a as *mut _ as u64,
        60,
        slots,
        owner.clone(),
        Admission::new(),
        module.clone()
      )
    },
    Err(ContextError::Provider(ProviderError::NotReady))
  ));
  let f: Fn = unsafe { std::mem::transmute_copy(&table.routed[3]) };
  assert_eq!(unsafe { f(&mut b) }, 71);
  assert_eq!(owner.0.load(Ordering::Acquire), 1);
  // No stored object addresses: freeing callers before close does not cause a
  // later teardown write or revisit. Resident table owners alone survive.
  provider.admission().close();
  assert!(c.prepare::<B>(&mut a as *mut _ as u64).is_err());
  println!(
    "VIRTUAL_TABLE_NATIVE_BODY_DONE publication=complete cache=reused untouched_slot=preserved generated_original=valid foreign_context=rejected closed=original_only"
  );
}

#[test]
fn publication_conflict_changes_no_pointer_and_shutdown_never_revisits_freed_objects() {
  use crate::services::NativeServicesProvider;
  use std::sync::atomic::AtomicBool;
  struct Conflict<'a> {
    inner: &'a NativeServicesProvider<'static>,
    receiver: u64,
    source: u64,
    replacement: u64,
    armed: AtomicBool
  }
  impl NativeProvider for Conflict<'_> {
    fn identity(&self) -> ModuleIdentity {
      self.inner.identity()
    }
    fn generation(&self) -> u64 {
      self.inner.generation()
    }
    fn read_exact(&self, address: u64, out: &mut [u8]) -> Result<(), ProviderError> {
      self.inner.read_exact(address, out)?;
      if address == self.source && out.len() == 480 && self.armed.swap(false, Ordering::AcqRel) {
        unsafe { &*(self.receiver as *const AtomicU64) }.store(self.replacement, Ordering::Release);
      }
      Ok(())
    }
    fn find_signature(&self, s: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
      self.inner.find_signature(s)
    }
    fn is_readable(&self, a: u64, n: u64) -> bool {
      self.inner.is_readable(a, n)
    }
    fn is_executable(&self, a: u64, d: TargetDomain) -> bool {
      self.inner.is_executable(a, d)
    }
    fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
      self.inner.binding_profile()
    }
    fn admit(&self) -> Result<AdmissionGuard, ProviderError> {
      self.inner.acquire_admission()
    }
  }
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(0x902, "").unwrap();
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: 901,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(0x902, module.clone(), identity, &PROFILE)
    .unwrap();
  let source = vec![original as *const () as u64; 60].into_boxed_slice();
  let replacement = source.clone();
  let mut object = Box::new(source.as_ptr() as u64);
  let conflict = Conflict {
    inner: &provider,
    receiver: object.as_mut() as *mut u64 as u64,
    source: source.as_ptr() as u64,
    replacement: replacement.as_ptr() as u64,
    armed: AtomicBool::new(true)
  };
  let c = unsafe { NativeExecutionContext::new(&conflict) };
  let owner = Arc::new(Owner(AtomicUsize::new(0)));
  let gate = Admission::new();
  let slots = vec![prepare_slot::<B, _>(&c, conflict.receiver, detour).unwrap()];
  assert!(matches!(
    unsafe {
      install(
        &c,
        conflict.receiver,
        60,
        slots,
        owner.clone(),
        gate.clone(),
        module.clone()
      )
    },
    Err(ContextError::InvalidVirtualObject)
  ));
  assert_eq!(
    *object,
    replacement.as_ptr() as u64,
    "failed pointer exchange cannot overwrite an intervening native/foreign pointer"
  );
  drop(object);
  gate.close();
  assert_eq!(owner.0.load(Ordering::Acquire), 0);
  println!("VIRTUAL_TABLE_CONFLICT_BODY_DONE cas=no_overwrite published_owner=retained freed_receiver=not_revisited");
}
