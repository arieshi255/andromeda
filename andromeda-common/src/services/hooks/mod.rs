//! Generic two-stage native hook installation.
//!
//! This service owns reservations and hook lifetime.  It never infers an ABI
//! from pointer size: the caller's `HookFn` type must be the exact reviewed
//! ABI for the binding, and that remains an explicit unsafe obligation.

mod typed;

pub use typed::install_binding;

use super::{CreateError, HookCreationBackend, HookFn, RetainedHook, RetainedModuleHandle};
use andromeda_native::TeardownResult;
use andromeda_native::support::{
  Admission, AdmissionGuard, Binding, ContextError, HookInstallIdentity, NativeExecutionContext, NativeProvider,
  PreparedHook
};
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

static NEXT_GROUP: AtomicU64 = AtomicU64::new(1);
static NEXT_RESERVATION: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstallError<BE, PE> {
  Context(ContextError),
  ModuleMismatch,
  TargetConflict,
  GroupContextConflict,
  ReservationExhausted,
  Cancelled,
  CreateNoChange(BE),
  CreateUncertain(BE),
  Publish(PE),
  PublishPanicked,
  Enable(BE),
  Revalidation(ContextError)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookGroupError {
  IdExhausted
}

impl<BE, PE> From<ContextError> for InstallError<BE, PE> {
  fn from(value: ContextError) -> Self {
    Self::Context(value)
  }
}

/// A cancellation token shared by all bindings installed as one logical
/// group. Cancellation is only atomic state change; it never waits for a
/// backend, registry, or callback.
#[derive(Clone)]
pub struct HookGroup {
  id: u64,
  cancelled: Arc<AtomicBool>,
  bound: Arc<Mutex<Option<HookInstallIdentity>>>,
  admission: Admission
}

impl HookGroup {
  pub fn new() -> Result<Self, HookGroupError> {
    Ok(Self {
      id: allocate_id(&NEXT_GROUP).ok_or(HookGroupError::IdExhausted)?,
      cancelled: Arc::new(AtomicBool::new(false)),
      bound: Arc::new(Mutex::new(None)),
      admission: Admission::new()
    })
  }

  pub fn id(&self) -> u64 {
    self.id
  }

  pub fn cancel(&self) {
    self.cancelled.store(true, Ordering::Release);
    self.admission.close();
  }

  pub fn is_cancelled(&self) -> bool {
    self.cancelled.load(Ordering::Acquire)
  }

  pub fn admit(&self) -> Result<AdmissionGuard, andromeda_native::support::AdmissionError> {
    self.admission.admit()
  }

  fn bind(&self, identity: HookInstallIdentity) -> Result<(), InstallError<(), ()>> {
    let mut bound = self.bound.lock().map_err(|_| InstallError::GroupContextConflict)?;
    match *bound {
      None => {
        *bound = Some(identity);
        Ok(())
      }
      Some(existing) if existing.same_context(&identity) => Ok(()),
      Some(_) => Err(InstallError::GroupContextConflict)
    }
  }
}

/// Callback-facing weak access. The service owns the strong state while a
/// reservation is live; callers may retain this handle in a static detour.
pub struct HookAccess<F: HookFn> {
  inner: Weak<dyn HookCore<F>>
}

impl<F: HookFn> Clone for HookAccess<F> {
  fn clone(&self) -> Self {
    Self {
      inner: self.inner.clone()
    }
  }
}

impl<F: HookFn> HookAccess<F> {
  pub fn enter(&self) -> Option<HookLease<F>> {
    let core = self.inner.upgrade()?;
    Some(core.lease(core.clone()))
  }
}

/// An admitted callback lease. `original` is always available while the lease
/// is alive; after cancellation `policy_allowed` becomes false and callers
/// must perform only the original fallback.
pub struct HookLease<F: HookFn> {
  original: F,
  policy: Arc<AtomicBool>,
  group_cancelled: Arc<AtomicBool>,
  _retention: Box<dyn Any + Send + Sync>
}

impl<F: HookFn> HookLease<F> {
  pub fn original(&self) -> F {
    self.original
  }

  pub fn policy_allowed(&self) -> bool {
    self.policy.load(Ordering::Acquire) && !self.group_cancelled.load(Ordering::Acquire)
  }
}

trait HookCore<F: HookFn>: Send + Sync + 'static {
  fn lease(&self, owner: Arc<dyn HookCore<F>>) -> HookLease<F>;
  fn cancel(&self);
  fn teardown(&self) -> TeardownResult;
}

struct HookState<F: HookFn, C: HookCreationBackend<F>, O: Any + Send + Sync + 'static, S: Any + Send + Sync + 'static> {
  hook: RetainedHook<C>,
  original: F,
  group: HookGroup,
  policy: Arc<AtomicBool>,
  lifetime_owner: Arc<O>,
  user_state: OnceLock<Arc<S>>
}

impl<F, C, O, S> HookCore<F> for HookState<F, C, O, S>
where
  F: HookFn,
  C: HookCreationBackend<F>,
  O: Any + Send + Sync + 'static,
  S: Any + Send + Sync + 'static
{
  fn lease(&self, owner: Arc<dyn HookCore<F>>) -> HookLease<F> {
    let policy = self.policy.clone();
    match self.hook.admit() {
      Ok(invocation) => {
        let original = *invocation.trampoline();
        HookLease {
          original,
          policy,
          group_cancelled: self.group.cancelled.clone(),
          _retention: Box::new((owner, invocation, self.lifetime_owner.clone()))
        }
      }
      Err(_) => HookLease {
        original: self.original,
        policy,
        group_cancelled: self.group.cancelled.clone(),
        _retention: Box::new((owner, self.hook.clone(), self.lifetime_owner.clone()))
      }
    }
  }

  fn cancel(&self) {
    self.policy.store(false, Ordering::Release);
  }

  fn teardown(&self) -> TeardownResult {
    self.hook.disable_failed_resident()
  }
}

struct UncertainRetention<F: HookFn, C: HookCreationBackend<F>, O: Any + Send + Sync + 'static> {
  _detour: F,
  _backend: Arc<C>,
  _module: RetainedModuleHandle,
  _lifetime_owner: Arc<O>
}

struct CoreRetention<F: HookFn> {
  _core: Arc<dyn HookCore<F>>
}

struct Reservation {
  id: u64,
  identity: HookInstallIdentity,
  group_id: u64,
  retention: Arc<dyn Any + Send + Sync>
}

static RESERVATIONS: OnceLock<Mutex<HashMap<u64, Reservation>>> = OnceLock::new();

fn reservations() -> &'static Mutex<HashMap<u64, Reservation>> {
  RESERVATIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn allocate_id(counter: &AtomicU64) -> Option<u64> {
  let mut current = counter.load(Ordering::Relaxed);
  loop {
    if current == 0 || current == u64::MAX {
      return None;
    }
    match counter.compare_exchange_weak(current, current + 1, Ordering::Relaxed, Ordering::Relaxed) {
      Ok(_) => return Some(current),
      Err(next) => current = next
    }
  }
}

fn reserve(identity: HookInstallIdentity, group_id: u64) -> Result<u64, InstallError<(), ()>> {
  let id = allocate_id(&NEXT_RESERVATION).ok_or(InstallError::ReservationExhausted)?;
  let mut map = reservations().lock().map_err(|_| InstallError::TargetConflict)?;
  if let Some(existing) = map.get(&identity.address()) {
    if existing.identity == identity && existing.group_id == group_id {
      return Err(InstallError::TargetConflict);
    }
    return Err(InstallError::TargetConflict);
  }
  map.insert(
    identity.address(),
    Reservation {
      id,
      identity,
      group_id,
      retention: Arc::new(())
    }
  );
  Ok(id)
}

fn publish_reservation<F: HookFn>(
  id: u64,
  target: u64,
  core: Arc<dyn HookCore<F>>
) -> Result<(), InstallError<(), ()>> {
  let retention: Arc<dyn Any + Send + Sync> = Arc::new(CoreRetention { _core: core });
  let mut map = match reservations().lock() {
    Ok(map) => map,
    Err(_) => {
      // A poisoned registry cannot safely own the state. Leak the complete
      // core rather than dropping backend/module/provider ownership.
      let _ = Arc::into_raw(retention);
      return Err(InstallError::TargetConflict);
    }
  };
  let Some(slot) = map.get_mut(&target) else {
    let _ = Arc::into_raw(retention);
    return Err(InstallError::TargetConflict);
  };
  if slot.id != id {
    let _ = Arc::into_raw(retention);
    return Err(InstallError::TargetConflict);
  }
  slot.retention = retention;
  Ok(())
}

fn remove_reservation(target: u64, id: u64) {
  let removed = reservations().lock().ok().and_then(|mut map| {
    if map.get(&target).is_some_and(|slot| slot.id == id) {
      map.remove(&target)
    } else {
      None
    }
  });
  drop(removed);
}

fn module_matches<P: NativeProvider>(
  identity: HookInstallIdentity,
  context: &NativeExecutionContext<'_, P>,
  module: &RetainedModuleHandle
) -> bool {
  let provider = context.provider().identity();
  let metadata = module.metadata();
  identity.module_identity() == provider &&
    identity.generation() == context.generation() &&
    metadata.base == provider.image_base &&
    metadata.size == provider.image_size &&
    metadata.generation == context.generation()
}

/// Install a typed hook using the two-stage create-disabled/publish/enable
/// protocol. The caller must uphold that `F` exactly matches `B::SPEC`;
/// pointer size and the `HookFn` marker do not prove ABI correctness.
///
/// # Safety
///
/// The caller must keep `prepared`, `context`, and `module` valid for the
/// complete call; `F` must exactly match `B::SPEC`; the detour must be a valid
/// `unsafe extern "system"` function for that contract; and `C` must obey the
/// no-panic backend contract. Native pointer provenance, thread affinity,
/// receiver lifetime, and native exception behavior are caller obligations.
pub unsafe fn install<C, F, P, O, S, B>(
  group: &HookGroup,
  prepared: &PreparedHook,
  context: &NativeExecutionContext<'_, P>,
  module: RetainedModuleHandle,
  backend: Arc<C>,
  lifetime_owner: Arc<O>,
  detour: F,
  make_state: impl FnOnce(HookAccess<F>) -> Arc<S>,
  publish: impl FnOnce(Arc<S>) -> Result<(), PublishError>
) -> Result<InstalledHook<F>, InstallError<C::Error, PublishError>>
where
  C: HookCreationBackend<F>,
  F: HookFn,
  P: NativeProvider,
  O: Any + Send + Sync + 'static,
  S: Any + Send + Sync + 'static,
  B: Binding
{
  let identity = prepared.validate_for::<B>(context).map_err(InstallError::Context)?;
  if !module_matches(identity, context, &module) {
    return Err(InstallError::ModuleMismatch);
  }
  group.bind(identity).map_err(|_| InstallError::GroupContextConflict)?;
  if group.is_cancelled() {
    return Err(InstallError::Cancelled);
  }
  let reservation_id = reserve(identity, group.id()).map_err(|error| match error {
    InstallError::ReservationExhausted => InstallError::ReservationExhausted,
    _ => InstallError::TargetConflict
  })?;

  // This is the final validation before the first backend mutation.
  let target = match prepared.validate_for::<B>(context) {
    Ok(current) if current == identity && module_matches(current, context, &module) => current.address(),
    Ok(_) => {
      remove_reservation(identity.address(), reservation_id);
      return Err(InstallError::Revalidation(ContextError::StaleGeneration));
    }
    Err(error) => {
      remove_reservation(identity.address(), reservation_id);
      return Err(InstallError::Revalidation(error));
    }
  };
  if group.is_cancelled() {
    remove_reservation(target, reservation_id);
    return Err(InstallError::Cancelled);
  }
  let _group_guard = match group.admit() {
    Ok(guard) => guard,
    Err(_) => {
      // No backend call has happened; the placeholder is safe to remove.
      remove_reservation(target, reservation_id);
      return Err(InstallError::Cancelled);
    }
  };

  let created = unsafe { backend.create_disabled(target, detour) };
  let original = match created {
    Ok(original) => original,
    Err(CreateError::NoChange(error)) => {
      remove_reservation(target, reservation_id);
      return Err(InstallError::CreateNoChange(error));
    }
    Err(CreateError::Uncertain(error)) => {
      // Keep the actual target reservation and every owner alive when the
      // backend cannot prove that create left no mutation.
      let retention: Arc<dyn Any + Send + Sync> = Arc::new(UncertainRetention {
        _detour: detour,
        _backend: backend,
        _module: module,
        _lifetime_owner: lifetime_owner
      });
      let mut retained = false;
      if let Ok(mut map) = reservations().lock() {
        if let Some(slot) = map.get_mut(&target) {
          if slot.id == reservation_id {
            slot.retention = retention.clone();
            retained = true;
          }
        }
      }
      if !retained {
        // Poisoned/missing registry ownership is a conservative failed-
        // resident outcome, not permission to drop the backend or module.
        let _ = Arc::into_raw(retention);
      }
      return Err(InstallError::CreateUncertain(error));
    }
  };

  let retained = RetainedHook::new(backend.clone(), target, original, module);
  let policy = Arc::new(AtomicBool::new(true));
  let state = Arc::new(HookState {
    hook: retained,
    original,
    group: group.clone(),
    policy,
    lifetime_owner,
    user_state: OnceLock::new()
  });
  let erased: Arc<dyn HookCore<F>> = state.clone();
  let access = HookAccess {
    inner: Arc::downgrade(&erased)
  };
  // Retain the complete handler/original/provider/module/backend state before
  // invoking any caller closure. A panic while constructing state therefore
  // cannot strand a created target without an owner.
  if publish_reservation(reservation_id, target, erased.clone()).is_err() {
    state.cancel();
    return Err(InstallError::TargetConflict);
  }
  let user_state = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make_state(access))) {
    Ok(value) => value,
    Err(_) => {
      // State construction is outside the service's control. Keep the
      // created-disabled target and its complete owner barrier rather than
      // attempting a potentially unsafe rollback from a panic path.
      state.cancel();
      return Err(InstallError::PublishPanicked);
    }
  };
  let _ = state.user_state.set(user_state.clone());
  match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| publish(user_state))) {
    Ok(Ok(())) => {}
    Ok(Err(error)) => {
      state.cancel();
      return Err(InstallError::Publish(error));
    }
    Err(_) => {
      state.cancel();
      return Err(InstallError::PublishPanicked);
    }
  }

  if group.is_cancelled() {
    state.cancel();
    // Installation may be reached from a native callback. Never disable a
    // backend here; retain the target and trampoline for original-only fallback.
    return Err(InstallError::Cancelled);
  }
  if let Err(error) = prepared.validate_for::<B>(context) {
    state.cancel();
    return Err(InstallError::Revalidation(error));
  }

  if let Err(error) = backend.enable(target) {
    state.cancel();
    // Enable may be partially effective. Retain the published original and
    // reservation; a callback-reachable error cannot perform backend teardown.
    return Err(InstallError::Enable(error));
  }

  if group.is_cancelled() {
    state.cancel();
    return Err(InstallError::Cancelled);
  }
  if let Err(error) = prepared.validate_for::<B>(context) {
    state.cancel();
    return Err(InstallError::Revalidation(error));
  }

  Ok(InstalledHook {
    target,
    reservation_id,
    core: erased,
    _backend: backend,
    teardown_state: AtomicU8::new(0)
  })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublishError;

pub struct InstalledHook<F: HookFn> {
  target: u64,
  reservation_id: u64,
  core: Arc<dyn HookCore<F>>,
  _backend: Arc<dyn Any + Send + Sync>,
  teardown_state: AtomicU8
}

impl<F: HookFn> InstalledHook<F> {
  pub fn target(&self) -> u64 {
    self.target
  }

  pub fn cancel(&self) {
    self.core.cancel();
  }

  /// Disable and tear down this hook without waiting on callback work. The
  /// existing `RetainedHook` performs backend disable first and only releases
  /// the target reservation after an explicit entry-quiescence proof. This
  /// method is idempotent; dropping the handle invokes the same operation.
  pub fn teardown(&self) -> TeardownResult {
    self.core.cancel();
    if self
      .teardown_state
      .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
      .is_ok()
    {
      let result = self.core.teardown();
      self.teardown_state.store(
        if result == TeardownResult::Quiescent { 2 } else { 3 },
        Ordering::Release
      );
      if result == TeardownResult::Quiescent {
        remove_reservation(self.target, self.reservation_id);
      }
      return result;
    }
    loop {
      match self.teardown_state.load(Ordering::Acquire) {
        2 => return TeardownResult::Quiescent,
        3 => return TeardownResult::FailedResident,
        // A reentrant/concurrent teardown must not wait on the backend or
        // callback that is already performing teardown. The owner that won
        // the transition completes reservation release on return.
        1 => return TeardownResult::FailedResident,
        _ => std::thread::yield_now()
      }
    }
  }
}

impl<F: HookFn> Drop for InstalledHook<F> {
  fn drop(&mut self) {
    let _ = self.teardown();
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::services::{CommonServices, HookBackend};
  use andromeda_native::support::{
    AbiContract, Admission, BindingEntry, BindingId, BindingKind, BindingProfile, BindingRoute, BindingSpec,
    CallingConvention, DirectRoute, HiddenReturn, LayoutContract, ModuleIdentity, ProviderError, Signature,
    TargetDomain, ValueCarrier
  };
  use std::sync::atomic::AtomicUsize;

  const ABI: AbiContract = AbiContract::new(
    CallingConvention::Win64,
    andromeda_native::support::ReceiverPlacement::None,
    HiddenReturn::None,
    &[],
    ValueCarrier::Integer(32)
  );
  const ENTRY: BindingEntry = BindingEntry::new(
    BindingId::new("fixture.hooks", "Thing", "value", "() -> u32"),
    ABI,
    LayoutContract::new(700, 4, 4, 4),
    BindingRoute::Direct(DirectRoute {
      module_id: 700,
      signature: Signature::new(b"HOOK", b"\x01\x01\x01\x01"),
      domain: TargetDomain::MainExecutable
    })
  );
  static PROFILE: BindingProfile = BindingProfile::new(700, &[ENTRY]);

  struct Provider {
    identity: ModuleIdentity,
    generation: u64,
    target: u64,
    admission: Admission
  }

  impl NativeProvider for Provider {
    fn identity(&self) -> ModuleIdentity {
      self.identity
    }
    fn generation(&self) -> u64 {
      self.generation
    }
    fn read_exact(&self, _address: u64, _output: &mut [u8]) -> Result<(), ProviderError> {
      Ok(())
    }
    fn find_signature(&self, _signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
      Ok(vec![self.target])
    }
    fn is_readable(&self, _address: u64, _length: u64) -> bool {
      true
    }
    fn is_executable(&self, address: u64, _domain: TargetDomain) -> bool {
      address == self.target
    }
    fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
      Ok(&PROFILE)
    }
    fn admit(&self) -> Result<andromeda_native::support::AdmissionGuard, ProviderError> {
      self.admission.admit().map_err(|_| ProviderError::Unavailable)
    }
  }

  unsafe extern "system" fn original() -> u32 {
    41
  }
  unsafe extern "system" fn detour() -> u32 {
    99
  }

  #[derive(Clone, Copy)]
  enum CreateMode {
    Success,
    EnableError,
    NoChange,
    Uncertain
  }

  struct Backend {
    create: AtomicUsize,
    enable: AtomicUsize,
    disable: AtomicUsize,
    remove: AtomicUsize,
    cancel_on_enable: Option<HookGroup>,
    create_mode: CreateMode
  }

  impl HookBackend for Backend {
    type Trampoline = unsafe extern "system" fn() -> u32;
    type Error = &'static str;
    fn disable(&self, _target: u64) -> Result<(), Self::Error> {
      self.disable.fetch_add(1, Ordering::SeqCst);
      Ok(())
    }
    unsafe fn entry_quiescence(&self, _target: u64) -> Option<andromeda_native::lifecycle::EntryQuiescenceToken> {
      Some(unsafe { andromeda_native::lifecycle::EntryQuiescenceToken::from_backend_proof() })
    }
    fn remove(&self, _target: u64) -> Result<(), Self::Error> {
      self.remove.fetch_add(1, Ordering::SeqCst);
      Ok(())
    }
  }

  impl HookCreationBackend<unsafe extern "system" fn() -> u32> for Backend {
    unsafe fn create_disabled(
      &self,
      _target: u64,
      _detour: unsafe extern "system" fn() -> u32
    ) -> Result<unsafe extern "system" fn() -> u32, CreateError<Self::Error>> {
      self.create.fetch_add(1, Ordering::SeqCst);
      match self.create_mode {
        CreateMode::Success | CreateMode::EnableError => Ok(original),
        CreateMode::NoChange => Err(CreateError::NoChange("no-change")),
        CreateMode::Uncertain => Err(CreateError::Uncertain("uncertain"))
      }
    }
    fn enable(&self, _target: u64) -> Result<(), Self::Error> {
      self.enable.fetch_add(1, Ordering::SeqCst);
      if let Some(group) = &self.cancel_on_enable {
        group.cancel();
      }
      if matches!(self.create_mode, CreateMode::EnableError) {
        return Err("enable may have partially applied");
      }
      Ok(())
    }
  }

  #[test]
  fn protocol_publishes_before_enable_and_cancel_retains_without_backend_work() {
    let services = CommonServices::new();
    let (metadata, module) = services.open_module_retained(900, "").expect("module");
    let provider = Provider {
      identity: ModuleIdentity {
        profile_id: PROFILE.profile_id,
        module_id: 700,
        image_base: metadata.base,
        image_size: metadata.size
      },
      generation: metadata.generation,
      target: 0x1000_0000_0000,
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    let prepared = context.prepare_hook::<BindingMarker>(None).expect("prepared");
    let cancelled_before_create = HookGroup::new().expect("group");
    cancelled_before_create.cancel();
    let before_backend = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::Success
    });
    let before_create = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &cancelled_before_create,
        &prepared,
        &context,
        module.clone(),
        before_backend.clone(),
        Arc::new(()),
        detour,
        |_access| Arc::new(()),
        |_state| Ok(())
      )
    };
    assert!(matches!(before_create, Err(InstallError::Cancelled)));
    assert_eq!(before_backend.create.load(Ordering::SeqCst), 0);

    let no_change_group = HookGroup::new().expect("group");
    let no_change_backend = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::NoChange
    });
    let no_change = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &no_change_group,
        &prepared,
        &context,
        module.clone(),
        no_change_backend.clone(),
        Arc::new(()),
        detour,
        |_access| Arc::new(()),
        |_state| Ok(())
      )
    };
    assert!(matches!(no_change, Err(InstallError::CreateNoChange("no-change"))));
    assert_eq!(no_change_backend.create.load(Ordering::SeqCst), 1);
    assert_eq!(no_change_backend.enable.load(Ordering::SeqCst), 0);
    let provider2 = Provider {
      identity: ModuleIdentity {
        profile_id: PROFILE.profile_id,
        module_id: 700,
        image_base: metadata.base,
        image_size: metadata.size
      },
      generation: metadata.generation,
      target: 0x1000_0000_1000,
      admission: Admission::new()
    };
    let context2 = unsafe { NativeExecutionContext::new(&provider2) };
    let prepared2 = context2.prepare_hook::<BindingMarker>(None).expect("prepared");
    let group = HookGroup::new().expect("group");
    let backend = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: Some(group.clone()),
      create_mode: CreateMode::Success
    });
    let published = Arc::new(AtomicBool::new(false));
    let published_for_callback = published.clone();
    let installed = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &group,
        &prepared2,
        &context2,
        module.clone(),
        backend.clone(),
        Arc::new(()),
        detour,
        |_access| Arc::new(()),
        move |_state| {
          published_for_callback.store(true, Ordering::SeqCst);
          Ok(())
        }
      )
    };
    assert!(matches!(installed, Err(InstallError::Cancelled)));
    assert!(published.load(Ordering::SeqCst));
    assert_eq!(backend.create.load(Ordering::SeqCst), 1);
    assert_eq!(backend.enable.load(Ordering::SeqCst), 1);
    assert_eq!(
      backend.disable.load(Ordering::SeqCst),
      0,
      "callback-reachable cancellation must not disable backend"
    );
    assert_eq!(
      backend.remove.load(Ordering::SeqCst),
      0,
      "failed-resident trampoline must remain owned"
    );

    let provider3 = Provider {
      identity: ModuleIdentity {
        profile_id: PROFILE.profile_id,
        module_id: 700,
        image_base: metadata.base,
        image_size: metadata.size
      },
      generation: metadata.generation,
      target: 0x1000_0000_2000,
      admission: Admission::new()
    };
    let context3 = unsafe { NativeExecutionContext::new(&provider3) };
    let prepared3 = context3.prepare_hook::<BindingMarker>(None).expect("prepared");
    let group2 = HookGroup::new().expect("group");
    let observed = Arc::new(Mutex::new(None::<HookAccess<unsafe extern "system" fn() -> u32>>));
    let observed_for_state = observed.clone();
    let backend2 = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::Success
    });
    let installed2 = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &group2,
        &prepared3,
        &context3,
        module.clone(),
        backend2.clone(),
        Arc::new(()),
        detour,
        move |access| {
          *observed_for_state.lock().expect("state slot") = Some(access.clone());
          Arc::new(access)
        },
        |_state| Ok(())
      )
    }
    .expect("enabled hook");
    let access = observed.lock().expect("state slot").clone().expect("access");
    let lease = access.enter().expect("callback lease");
    assert!(lease.policy_allowed());
    assert_eq!(unsafe { (lease.original())() }, 41);
    group2.cancel();
    assert!(!lease.policy_allowed());
    assert_eq!(unsafe { (lease.original())() }, 41);
    drop(lease);
    let group3 = HookGroup::new().expect("group");
    let backend3 = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::Success
    });
    let conflict = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &group3,
        &prepared3,
        &context3,
        module,
        backend3.clone(),
        Arc::new(()),
        detour,
        |_access| Arc::new(()),
        |_state| Ok(())
      )
    };
    assert!(matches!(conflict, Err(InstallError::TargetConflict)));
    assert_eq!(backend3.create.load(Ordering::SeqCst), 0);
    assert_eq!(installed2.teardown(), TeardownResult::FailedResident);
    assert_eq!(installed2.teardown(), TeardownResult::FailedResident);
    drop(installed2);
    assert_eq!(backend2.disable.load(Ordering::SeqCst), 1);
    assert_eq!(backend2.remove.load(Ordering::SeqCst), 0);
    let late_lease = access.enter().expect("retained fallback lease");
    assert!(!late_lease.policy_allowed());
    assert_eq!(unsafe { (late_lease.original())() }, 41);

    let uncertain_group = HookGroup::new().expect("group");
    let uncertain_backend = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::Uncertain
    });
    let uncertain_services = CommonServices::new();
    let (uncertain_metadata, uncertain_module) = uncertain_services.open_module_retained(901, "").expect("module");
    let uncertain_provider = Provider {
      identity: ModuleIdentity {
        profile_id: PROFILE.profile_id,
        module_id: 700,
        image_base: uncertain_metadata.base,
        image_size: uncertain_metadata.size
      },
      generation: uncertain_metadata.generation,
      target: 0x1000_0000_1234,
      admission: Admission::new()
    };
    let uncertain_context = unsafe { NativeExecutionContext::new(&uncertain_provider) };
    let uncertain_prepared = uncertain_context.prepare_hook::<BindingMarker>(None).expect("prepared");
    let owner = Arc::new(());
    let owner_weak = Arc::downgrade(&owner);
    let uncertain = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &uncertain_group,
        &uncertain_prepared,
        &uncertain_context,
        uncertain_module,
        uncertain_backend,
        owner.clone(),
        detour,
        |_access| Arc::new(()),
        |_state| Ok(())
      )
    };
    assert!(matches!(uncertain, Err(InstallError::CreateUncertain("uncertain"))));
    drop(owner);
    assert!(owner_weak.upgrade().is_some());
  }

  #[test]
  fn enable_failure_keeps_original_owner_and_blocks_replacement_without_backend_work() {
    let services = CommonServices::new();
    let (metadata, module) = services.open_module_retained(901, "").unwrap();
    let provider = Provider {
      identity: ModuleIdentity {
        profile_id: PROFILE.profile_id,
        module_id: 700,
        image_base: metadata.base,
        image_size: metadata.size
      },
      generation: metadata.generation,
      target: 0x1000_0000_f100,
      admission: Admission::new()
    };
    let context = unsafe { NativeExecutionContext::new(&provider) };
    let prepared = context.prepare_hook::<BindingMarker>(None).unwrap();
    let group = HookGroup::new().unwrap();
    let backend = Arc::new(Backend {
      create: AtomicUsize::new(0),
      enable: AtomicUsize::new(0),
      disable: AtomicUsize::new(0),
      remove: AtomicUsize::new(0),
      cancel_on_enable: None,
      create_mode: CreateMode::EnableError
    });
    let observed = Arc::new(Mutex::new(None::<HookAccess<unsafe extern "system" fn() -> u32>>));
    let publish = observed.clone();
    let lifetime = Arc::new(AtomicUsize::new(41));
    let weak_owner = Arc::downgrade(&lifetime);
    let result = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &group,
        &prepared,
        &context,
        module.clone(),
        backend.clone(),
        lifetime,
        detour,
        move |access| {
          *publish.lock().unwrap() = Some(access.clone());
          Arc::new(access)
        },
        |_| Ok(())
      )
    };
    assert!(matches!(result, Err(InstallError::Enable(_))));
    let access = observed.lock().unwrap().clone().unwrap();
    let lease = access.enter().expect("late callback retains original");
    assert!(!lease.policy_allowed());
    assert_eq!(unsafe { (lease.original())() }, 41);
    assert!(weak_owner.upgrade().is_some());
    assert_eq!(backend.disable.load(Ordering::Acquire), 0);
    assert_eq!(backend.remove.load(Ordering::Acquire), 0);
    let replacement = HookGroup::new().unwrap();
    let retry = unsafe {
      install::<Backend, _, _, _, _, BindingMarker>(
        &replacement,
        &prepared,
        &context,
        module,
        backend.clone(),
        Arc::new(()),
        detour,
        |_| Arc::new(()),
        |_| Ok(())
      )
    };
    assert!(matches!(retry, Err(InstallError::TargetConflict)));
    assert_eq!(backend.create.load(Ordering::Acquire), 1);
    println!(
      "HOOK_ENABLE_FAILURE_BODY_DONE create=1 enable=1 disable=0 remove=0 original=41 owner=retained replacement=blocked"
    );
  }

  struct BindingMarker;
  impl Binding for BindingMarker {
    const SPEC: BindingSpec = BindingSpec::new(ENTRY.id, BindingKind::Direct, ENTRY.abi, ENTRY.layout);
  }

  #[test]
  fn group_cancel_is_nonblocking_and_id_stable() {
    let group = HookGroup::new().expect("group");
    let clone = group.clone();
    assert_eq!(group.id(), clone.id());
    group.cancel();
    assert!(clone.is_cancelled());
  }
}
