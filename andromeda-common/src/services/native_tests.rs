use super::*;
use andromeda_native::TeardownResult;
use andromeda_native::support::{
  AbiContract, BindingEntry, BindingId, BindingProfile, BindingRoute, CallingConvention, DirectRoute, HiddenReturn,
  LayoutContract, ModuleIdentity, NativeProvider, ReceiverPlacement, Signature, TargetDomain, ValueCarrier
};
use std::sync::{
  Arc,
  atomic::{AtomicUsize, Ordering}
};

const ABI: AbiContract = AbiContract::new(
  CallingConvention::Win64,
  ReceiverPlacement::None,
  HiddenReturn::None,
  &[],
  ValueCarrier::Integer(32)
);
const LAYOUT: LayoutContract = LayoutContract::new(7, 4, 4, 4);
const ID_A: BindingId = BindingId::new("fixture-a", "Thing", "value", "() -> u32");
const ID_B: BindingId = BindingId::new("fixture-b", "Thing", "value", "() -> u32");
const ENTRY_A: BindingEntry = BindingEntry::new(
  ID_A,
  ABI,
  LAYOUT,
  BindingRoute::Direct(DirectRoute {
    module_id: 11,
    signature: Signature::new(b"MZ", b"\x01\x01"),
    domain: TargetDomain::MainExecutable
  })
);
const ENTRY_B: BindingEntry = BindingEntry::new(
  ID_B,
  ABI,
  LAYOUT,
  BindingRoute::Direct(DirectRoute {
    module_id: 22,
    signature: Signature::new(b"MZ", b"\x01\x01"),
    domain: TargetDomain::MainExecutable
  })
);
static PROFILE_A: BindingProfile = BindingProfile::new(101, &[ENTRY_A]);
static PROFILE_B: BindingProfile = BindingProfile::new(202, &[ENTRY_B]);

#[test]
fn provider_keeps_two_game_profiles_distinct_and_reads_real_module_memory() {
  let services = CommonServices::new();
  let (metadata_a, module_a) = services.open_module_retained(41, "").expect("module A");
  let (metadata_b, module_b) = services.open_module_retained(42, "").expect("module B");
  let auth_a = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_A.profile_id,
      module_id: 11,
      image_base: metadata_a.base,
      image_size: metadata_a.size
    })
  };
  let auth_b = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_B.profile_id,
      module_id: 22,
      image_base: metadata_b.base,
      image_size: metadata_b.size
    })
  };
  let provider_a = services
    .native_provider(41, module_a, auth_a, &PROFILE_A)
    .expect("provider A");
  let provider_b = services
    .native_provider(42, module_b, auth_b, &PROFILE_B)
    .expect("provider B");
  assert_ne!(provider_a.identity(), provider_b.identity());
  let mut mz = [0u8; 2];
  provider_a
    .read_exact(metadata_a.base, &mut mz)
    .expect("read DOS header");
  assert_eq!(mz, [b'M', b'Z']);
  let mut header = [0u8; 16];
  provider_a
    .read_exact(metadata_a.base, &mut header)
    .expect("read signature fixture");
  let matches = provider_a.find_signature(&Signature::new(&header, &[1; 16])).unwrap();
  assert_eq!(matches, vec![metadata_a.base]);
  let ambiguous = provider_a
    .find_signature(&Signature::new(b"MZ", b"\x01\x01"))
    .expect("bounded ambiguous scan");
  assert!(ambiguous.len() > 1, "fixture must exercise ambiguous matches");
}

#[test]
fn revocation_closes_new_admission_but_keeps_existing_guard() {
  let services = CommonServices::new();
  let (metadata, module) = services.open_module_retained(51, "").expect("module");
  let handle = module.handle();
  let identity = unsafe {
    VerifiedNativeIdentity::from_verified_build(ModuleIdentity {
      profile_id: PROFILE_A.profile_id,
      module_id: 11,
      image_base: metadata.base,
      image_size: metadata.size
    })
  };
  let provider = services
    .native_provider(51, module, identity, &PROFILE_A)
    .expect("provider");
  let guard = provider.admit().expect("admitted before revoke");
  assert_eq!(provider.admission().active(), 1);
  services.revoke_session(51);
  assert!(provider.admit().is_err());
  assert_eq!(provider.admission().active(), 1);
  drop(provider);
  assert!(super::modules::module_path(windows::Win32::Foundation::HMODULE(handle as *mut std::ffi::c_void)).is_some());
  drop(guard);
}

#[derive(Default)]
struct FixtureBackend {
  disabled: AtomicUsize,
  removed: AtomicUsize
}

impl HookBackend for FixtureBackend {
  type Trampoline = DropCounter;
  type Error = &'static str;

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    self.disabled.fetch_add(1, Ordering::SeqCst);
    Ok(())
  }

  unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
    Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    self.removed.fetch_add(1, Ordering::SeqCst);
    Ok(())
  }
}

struct DropCounter(Arc<AtomicUsize>);

impl Drop for DropCounter {
  fn drop(&mut self) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}

struct FailingBackend;

impl HookBackend for FailingBackend {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Err(())
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }
}

struct RemoveFailBackend;

impl HookBackend for RemoveFailBackend {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }

  unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
    Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Err(())
  }
}

#[test]
fn hook_teardown_closes_admission_before_backend_and_drops_after_invocation() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(61, "").expect("module");
  let dropped = Arc::new(AtomicUsize::new(0));
  let backend = Arc::new(FixtureBackend::default());
  let hook = RetainedHook::new(Arc::clone(&backend), 0x1000, DropCounter(Arc::clone(&dropped)), module);
  assert_eq!(hook.teardown(), TeardownResult::Quiescent);
  assert_eq!(backend.removed.load(Ordering::SeqCst), 1);
  assert_eq!(backend.disabled.load(Ordering::SeqCst), 1);
  assert_eq!(dropped.load(Ordering::SeqCst), 0);
  assert!(hook.admit().is_err());
  drop(hook);
  assert_eq!(dropped.load(Ordering::SeqCst), 1);
}

#[test]
fn failed_backend_remains_resident_and_rejects_replacement_admission() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(62, "").expect("module");
  let hook = RetainedHook::new(Arc::new(FailingBackend), 0x2000, (), module);
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
  assert!(hook.admit().is_err());
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
}

#[test]
fn remove_error_remains_resident_and_teardown_from_callback_is_bounded() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(63, "").expect("module");
  let hook = RetainedHook::new(Arc::new(RemoveFailBackend), 0x3000, (), module.clone());
  let invocation = hook.admit().expect("admitted callback");
  assert_eq!(hook.teardown(), TeardownResult::FailedResident);
  drop(invocation);
  assert!(hook.admit().is_err());

  let remove_error_hook = RetainedHook::new(Arc::new(RemoveFailBackend), 0x3001, (), module);
  assert_eq!(remove_error_hook.teardown(), TeardownResult::FailedResident);
  assert!(remove_error_hook.admit().is_err());
}

struct BackendDropCounter(Arc<AtomicUsize>);

impl Drop for BackendDropCounter {
  fn drop(&mut self) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}

impl HookBackend for BackendDropCounter {
  type Trampoline = ();
  type Error = ();

  fn disable(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }

  fn remove(&self, _target: u64) -> Result<(), Self::Error> {
    Ok(())
  }
}

#[test]
fn live_hook_drop_retains_backend_and_invocation_module_owner() {
  let services = CommonServices::new();
  let (_, module) = services.open_module_retained(64, "").expect("module");
  let drops = Arc::new(AtomicUsize::new(0));
  let hook = RetainedHook::new(Arc::new(BackendDropCounter(Arc::clone(&drops))), 0x4000, (), module);
  let invocation = hook.admit().expect("invocation");
  drop(hook);
  assert_eq!(drops.load(Ordering::SeqCst), 0);
  drop(invocation);
  assert_eq!(drops.load(Ordering::SeqCst), 0);
}

#[test]
fn minhook_backend_is_a_shared_typed_disable_remove_adapter() {
  let _backend: MinHookBackend<unsafe extern "system" fn()> = MinHookBackend::new();
}
