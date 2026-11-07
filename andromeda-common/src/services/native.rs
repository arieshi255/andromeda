//! Game-neutral native provider and retained typed-hook bridge.

use super::{CommonServices, RetainedModuleHandle, scanner::ScanScope};
use andromeda_abi::{AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_NOT_FOUND};
use andromeda_native::support::{
  Admission, BindingProfile, BindingRoute, ModuleIdentity, NativeProvider, ProviderError, Signature, TargetDomain
};
use andromeda_native::{HookLifecycle, TeardownResult, lifecycle::EntryQuiescenceToken};
use std::collections::HashMap;
#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::sync::{
  Arc, Mutex,
  atomic::{AtomicBool, Ordering}
};
use std::{ffi::c_void, marker::PhantomData};
use windows::Win32::System::Memory::{
  MEM_COMMIT, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD,
  PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY
};

/// Exact-build authorization supplied by the owning adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VerifiedNativeIdentity {
  identity: ModuleIdentity
}

impl VerifiedNativeIdentity {
  /// # Safety
  ///
  /// The identity must have been selected by an exact, reviewed build
  /// verifier. This is intentionally an unsafe capability boundary rather
  /// than a public boolean that could bypass verification.
  pub unsafe fn from_verified_build(identity: ModuleIdentity) -> Self {
    Self { identity }
  }

  pub fn identity(self) -> ModuleIdentity {
    self.identity
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeServicesError {
  InvalidIdentity,
  InvalidProfile,
  ModuleNotRetained,
  SessionRevoked,
  StateUnavailable
}

/// NativeProvider backed by CommonServices and an Arc-retained module lease.
pub struct NativeServicesProvider<'profile> {
  services: CommonServices,
  session_id: u64,
  module: RetainedModuleHandle,
  identity: ModuleIdentity,
  profile: &'profile BindingProfile,
  admission: Admission,
  signature_cache: Arc<Mutex<HashMap<SignatureKey, u64>>>,
  #[cfg(test)]
  scan_count: Arc<AtomicUsize>
}

const SIGNATURE_CACHE_CAPACITY: usize = 4096;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct SignatureKey {
  scope: ScanScope,
  bytes: Vec<u8>,
  mask: Vec<u8>
}

enum ScanAttempt {
  Exact(Vec<u64>),
  Fewer(u32),
  More
}

impl<'profile> NativeServicesProvider<'profile> {
  pub(super) fn new(
    services: CommonServices,
    session_id: u64,
    module: RetainedModuleHandle,
    authorization: VerifiedNativeIdentity,
    profile: &'profile BindingProfile
  ) -> Result<Self, NativeServicesError> {
    if profile.validate().is_err() {
      return Err(NativeServicesError::InvalidProfile);
    }
    let identity = authorization.identity();
    let metadata = module.metadata();
    if identity.profile_id == 0 ||
      identity.module_id == 0 ||
      identity.image_base != metadata.base ||
      identity.image_size != metadata.size ||
      profile.profile_id != identity.profile_id
    {
      return Err(NativeServicesError::InvalidIdentity);
    }
    // The gate's Inner owns this Arc so every AdmissionGuard retains the
    // actual loader lease, even if this provider is dropped after revoke.
    let admission = Admission::with_owner(Arc::new(module.clone()));
    let mut state = services
      .inner
      .state
      .lock()
      .map_err(|_| NativeServicesError::StateUnavailable)?;
    if state.revoked.contains(&session_id) {
      return Err(NativeServicesError::SessionRevoked);
    }
    if state
      .sessions
      .get(&session_id)
      .and_then(|session| session.modules.get(&(module.handle(), module.generation())))
      .is_none()
    {
      return Err(NativeServicesError::ModuleNotRetained);
    }
    state.admissions.entry(session_id).or_default().push(admission.clone());
    drop(state);
    Ok(Self {
      services,
      session_id,
      module,
      identity,
      profile,
      admission,
      signature_cache: Arc::new(Mutex::new(HashMap::new())),
      #[cfg(test)]
      scan_count: Arc::new(AtomicUsize::new(0))
    })
  }

  pub fn module(&self) -> &RetainedModuleHandle {
    &self.module
  }

  pub fn session_id(&self) -> u64 {
    self.session_id
  }

  pub fn admission(&self) -> &Admission {
    &self.admission
  }

  fn module_range_contains(&self, address: u64, length: u64) -> bool {
    let metadata = self.module.metadata();
    let Some(end) = address.checked_add(length) else {
      return false;
    };
    let Some(module_end) = metadata.base.checked_add(metadata.size) else {
      return false;
    };
    address >= metadata.base && end <= module_end
  }

  fn ensure_current_membership(&self) -> Result<(), ProviderError> {
    let state = self
      .services
      .inner
      .state
      .lock()
      .map_err(|_| ProviderError::Unavailable)?;
    if state.revoked.contains(&self.session_id) ||
      state
        .sessions
        .get(&self.session_id)
        .and_then(|session| session.modules.get(&(self.module.handle(), self.module.generation())))
        .is_none()
    {
      return Err(ProviderError::Unavailable);
    }
    Ok(())
  }

  fn valid_signature(signature: &Signature<'_>) -> bool {
    let length = signature.bytes().len();
    length != 0 && length <= 256 && signature.mask().len() == length
  }

  fn profile_cache_eligible(&self, signature: &Signature<'_>) -> bool {
    self.profile.entries.iter().any(|entry| {
      let route_signature = match entry.route {
        BindingRoute::Direct(route) if route.module_id == self.identity.module_id => Some(route.signature),
        BindingRoute::Static(route) if route.module_id == self.identity.module_id => Some(route.signature),
        BindingRoute::Direct(_) | BindingRoute::Static(_) | BindingRoute::Virtual(_) => None
      };
      let Some(route_signature) = route_signature else {
        return false;
      };
      route_signature.bytes() == signature.bytes() && normalized_masks_equal(route_signature.mask(), signature.mask())
    })
  }

  fn cache_key(signature: &Signature<'_>, scope: ScanScope) -> SignatureKey {
    SignatureKey {
      scope,
      bytes: signature.bytes().to_vec(),
      mask: signature.mask().iter().map(|value| u8::from(*value != 0)).collect()
    }
  }

  fn validate_cached_target(
    &self,
    signature: &Signature<'_>,
    address: u64,
    scope: ScanScope
  ) -> Result<(), ProviderError> {
    let length = signature.bytes().len() as u64;
    if !self.module_range_contains(address, length) {
      return Err(ProviderError::ReadFailed);
    }
    if scope == ScanScope::Text {
      let text = self.module.lease.text.ok_or(ProviderError::ScanFailed)?;
      let start = self.module.metadata().base + text.offset;
      if address < start || address + length > start + text.length {
        return Err(ProviderError::ReadFailed);
      }
    }
    let mut actual = [0u8; 256];
    self.read_exact(address, &mut actual[..length as usize])?;
    if signature.matches(&actual[..length as usize]) {
      Ok(())
    } else {
      Err(ProviderError::ReadFailed)
    }
  }

  fn scan_expected(
    &self,
    signature: &Signature<'_>,
    expected: u32,
    scope: ScanScope
  ) -> Result<ScanAttempt, ProviderError> {
    let metadata = self.module.metadata();
    // Generated signatures use the native matcher convention where every
    // non-zero mask byte means an exact match.  The public C scan ABI remains
    // deliberately strict (0 = wildcard, 1 = literal); normalize only at
    // this typed-provider bridge into the shared scanner.
    let mask = signature
      .mask()
      .iter()
      .map(|value| u8::from(*value != 0))
      .collect::<Vec<_>>();
    #[cfg(test)]
    self.scan_count.fetch_add(1, Ordering::Relaxed);
    match super::scanner::scan(
      &self.services.inner,
      self.session_id,
      metadata.handle,
      metadata.generation,
      scope,
      signature.bytes(),
      &mask,
      expected
    ) {
      Ok(matches) => Ok(ScanAttempt::Exact(matches)),
      Err(error) if error.status == AN_STATUS_NOT_FOUND => Ok(ScanAttempt::Fewer(error.count)),
      Err(error) if error.status == AN_STATUS_AMBIGUOUS => {
        let _ = error.count;
        Ok(ScanAttempt::More)
      }
      Err(error) => {
        log::warn!(
          "Native signature scan failed: scope={scope:?} base={:#x} image_length={:#x} status={} observed_matches={}",
          metadata.base,
          metadata.size,
          error.status,
          error.count
        );
        Err(ProviderError::ScanFailed)
      }
    }
  }

  fn find_signature_bounded(&self, signature: &Signature<'_>, scope: ScanScope) -> Result<Vec<u64>, ProviderError> {
    let max = 8192u32;
    match self.scan_expected(signature, 1, scope)? {
      ScanAttempt::Exact(matches) => return Ok(matches),
      ScanAttempt::Fewer(0) => return Ok(Vec::new()),
      ScanAttempt::Fewer(_) | ScanAttempt::More => {}
    }
    let mut low = 2u32;
    let mut high = match self.scan_expected(signature, max, scope)? {
      ScanAttempt::Exact(matches) => return Ok(matches),
      ScanAttempt::Fewer(count) => count,
      ScanAttempt::More => return Err(ProviderError::ScanFailed)
    };
    while low <= high {
      let expected = low + (high - low) / 2;
      match self.scan_expected(signature, expected, scope)? {
        ScanAttempt::Exact(matches) => return Ok(matches),
        ScanAttempt::Fewer(count) => high = count,
        ScanAttempt::More => low = expected.saturating_add(1)
      }
    }
    Err(ProviderError::ScanFailed)
  }

  fn find_signature_in(&self, signature: &Signature<'_>, scope: ScanScope) -> Result<Vec<u64>, ProviderError> {
    if !Self::valid_signature(signature) {
      return Err(ProviderError::ScanFailed);
    }

    let _admission = self.admit()?;
    self.ensure_current_membership()?;
    if !self.profile_cache_eligible(signature) {
      let result = self.find_signature_bounded(signature, scope);
      self.ensure_current_membership()?;
      return result;
    }

    let key = NativeServicesProvider::cache_key(signature, scope);
    let mut cache = self.signature_cache.lock().map_err(|_| ProviderError::Unavailable)?;
    self.ensure_current_membership()?;
    if let Some(address) = cache.get(&key).copied() {
      self.validate_cached_target(signature, address, scope)?;
      self.ensure_current_membership()?;
      return Ok(vec![address]);
    }

    let result = self.find_signature_bounded(signature, scope);
    self.ensure_current_membership()?;
    let matches = result?;
    if matches.len() == 1 && cache.len() < SIGNATURE_CACHE_CAPACITY {
      cache.insert(key, matches[0]);
    }
    Ok(matches)
  }

  /// Explicit raw whole-module scan, including every mapped byte. No readable
  /// region filtering or fallback; its cache is separate from instruction scans.
  pub fn find_module_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    self.find_signature_in(signature, ScanScope::Module)
  }

  /// Instruction anchors for direct calls, hooks and static-address discovery.
  pub fn find_text_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    self.find_signature_in(signature, ScanScope::Text)
  }

  #[cfg(test)]
  pub(crate) fn test_scan_count(&self) -> usize {
    self.scan_count.load(Ordering::Relaxed)
  }
}

impl NativeProvider for NativeServicesProvider<'_> {
  fn original_virtual_table(&self, observed: u64) -> Result<u64, ProviderError> {
    self.ensure_current_membership()?;
    super::virtual_tables::original_table(self, observed)
  }
  fn identity(&self) -> ModuleIdentity {
    self.identity
  }
  fn generation(&self) -> u64 {
    self.module.generation()
  }

  fn read_exact(&self, address: u64, output: &mut [u8]) -> Result<(), ProviderError> {
    if output.is_empty() {
      return Ok(());
    }
    let (status, count) = unsafe { self.services.read(address, output.as_mut_ptr(), output.len() as u64) };
    if status == AN_OK && count == output.len() as u64 {
      Ok(())
    } else {
      Err(ProviderError::ReadFailed)
    }
  }

  fn find_signature(&self, signature: &Signature<'_>) -> Result<Vec<u64>, ProviderError> {
    self.find_text_signature(signature)
  }

  fn is_readable(&self, address: u64, length: u64) -> bool {
    if address == 0 || length == 0 {
      return false;
    }
    let Some(end) = address.checked_add(length) else {
      return false;
    };
    let Ok(region) = self.services.query(address) else {
      return false;
    };
    let Some(region_end) = region.base.checked_add(region.size) else {
      return false;
    };
    end <= region_end && region.state == MEM_COMMIT.0 && readable(region.protection)
  }

  fn is_executable(&self, address: u64, domain: TargetDomain) -> bool {
    if !self.module_range_contains(address, 1) {
      return false;
    }
    let Ok(region) = self.services.query(address) else {
      return false;
    };
    let domain_allowed = match domain {
      TargetDomain::MainExecutable | TargetDomain::RetainedModule | TargetDomain::Callback => true
    };
    domain_allowed && region.state == MEM_COMMIT.0 && executable(region.protection)
  }

  fn binding_profile(&self) -> Result<&BindingProfile, ProviderError> {
    Ok(self.profile)
  }

  fn admit(&self) -> Result<andromeda_native::support::AdmissionGuard, ProviderError> {
    self.admission.admit().map_err(|_| ProviderError::Unavailable)
  }
}

fn readable(protection: u32) -> bool {
  let base = protection & 0xff;
  protection & PAGE_GUARD.0 == 0 &&
    matches!(base, x if x == PAGE_READONLY.0 || x == PAGE_READWRITE.0 || x == PAGE_WRITECOPY.0 || x == PAGE_EXECUTE_READ.0 || x == PAGE_EXECUTE_READWRITE.0 || x == PAGE_EXECUTE_WRITECOPY.0)
}

fn normalized_masks_equal(left: &[u8], right: &[u8]) -> bool {
  left.len() == right.len() &&
    left
      .iter()
      .zip(right)
      .all(|(left, right)| (*left != 0) == (*right != 0))
}

fn executable(protection: u32) -> bool {
  let base = protection & 0xff;
  protection & PAGE_GUARD.0 == 0 &&
    matches!(base, x if x == PAGE_EXECUTE.0 || x == PAGE_EXECUTE_READ.0 || x == PAGE_EXECUTE_READWRITE.0 || x == PAGE_EXECUTE_WRITECOPY.0)
}

/// Operations needed by a typed hook owner. An adapter or the existing
/// MinHook integration can implement this without a C trait object.
pub trait HookBackend: Send + Sync + 'static {
  type Trampoline: Send + Sync + 'static;
  type Error: Send + Sync + 'static;

  fn disable(&self, target: u64) -> Result<(), Self::Error>;
  /// Return a backend-specific proof that no native thread can newly enter
  /// the disabled target. `None` is conservative failed-resident behavior.
  unsafe fn entry_quiescence(&self, target: u64) -> Option<EntryQuiescenceToken> {
    let _ = target;
    None
  }
  fn remove(&self, target: u64) -> Result<(), Self::Error>;
}

/// A typed function pointer whose address may be handed to the native hook
/// backend.  Implementations below intentionally cover only actual Win64
/// `unsafe extern "system"` and explicit `"win64"` function-pointer types; arbitrary `Copy` values
/// cannot be turned into callable native addresses.
pub unsafe trait HookFn: Copy + Send + Sync + 'static {
  fn address(self) -> u64;

  /// # Safety
  ///
  /// `address` must be the address of a callable function with exactly this
  /// function-pointer ABI. The caller is responsible for provenance, target
  /// lifetime, and the binding's receiver/return contract.
  unsafe fn from_address(address: u64) -> Self;
}

macro_rules! impl_hook_fn {
  ($(($($argument:ident),*)),* $(,)?) => {
    $(
      unsafe impl<R: 'static, $($argument: 'static),*> HookFn for unsafe extern "system" fn($($argument),*) -> R {
        fn address(self) -> u64 {
          self as usize as u64
        }

        unsafe fn from_address(address: u64) -> Self {
          // Function pointers and the address-sized native pointer are the
          // only representations admitted by this implementation.
          unsafe { std::mem::transmute_copy(&address) }
        }
      }
      #[cfg(target_arch = "x86_64")]
      unsafe impl<R: 'static, $($argument: 'static),*> HookFn for unsafe extern "win64" fn($($argument),*) -> R {
        fn address(self) -> u64 {
          self as usize as u64
        }

        unsafe fn from_address(address: u64) -> Self {
          // Explicit Win64 pointers are distinct Rust types from "system".
          unsafe { std::mem::transmute_copy(&address) }
        }
      }
    )*
  };
}

impl_hook_fn! {
  (),
  (A1), (A1, A2), (A1, A2, A3), (A1, A2, A3, A4),
  (A1, A2, A3, A4, A5), (A1, A2, A3, A4, A5, A6),
  (A1, A2, A3, A4, A5, A6, A7), (A1, A2, A3, A4, A5, A6, A7, A8),
  (A1, A2, A3, A4, A5, A6, A7, A8, A9),
  (A1, A2, A3, A4, A5, A6, A7, A8, A9, A10),
  (A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11),
  (A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12),
  (A1, A2, A3, A4, A5, A6, A7, A8, A9, A10, A11, A12, A13)
}

#[derive(Debug)]
pub enum CreateError<E> {
  /// The backend guarantees that no target mutation occurred.
  NoChange(E),
  /// The backend cannot prove that the target remained untouched. Ownership
  /// and the reservation must be retained, even though no original exists.
  Uncertain(E)
}

/// Creation is separate from enable so the installer can publish state before
/// any native thread can enter the detour.
pub trait HookCreationBackend<F: HookFn>: HookBackend<Trampoline = F> {
  /// # Safety
  ///
  /// The backend must create the exact target/detour pair disabled. It must
  /// classify `NoChange` only when no target mutation occurred and use
  /// `Uncertain` otherwise. Backends must not panic across this service call;
  /// a panic cannot safely recover ownership of a partially-created hook.
  unsafe fn create_disabled(&self, target: u64, detour: F) -> Result<F, CreateError<Self::Error>>;

  /// The backend must not panic. Enable may be partially effective on error;
  /// the installer therefore retains all ownership after any error.
  fn enable(&self, target: u64) -> Result<(), Self::Error>;
}

/// Typed MinHook operations shared by game adapters. It only performs the
/// explicitly requested target disable/remove; it installs no hooks and
/// supplies no entry-quiescence proof, so teardown remains resident unless a
/// backend-specific proof is added by the owner.
#[derive(Clone, Copy, Default)]
pub struct MinHookBackend<T>(PhantomData<fn() -> T>);

impl<T> MinHookBackend<T> {
  pub const fn new() -> Self {
    Self(PhantomData)
  }
}

impl<T: Send + Sync + 'static> HookBackend for MinHookBackend<T> {
  type Trampoline = T;
  type Error = min_hook_rs::HookError;

  fn disable(&self, target: u64) -> Result<(), Self::Error> {
    min_hook_rs::disable_hook(target as *mut c_void)
  }

  fn remove(&self, target: u64) -> Result<(), Self::Error> {
    min_hook_rs::remove_hook(target as *mut c_void)
  }
}

impl<F: HookFn> HookCreationBackend<F> for MinHookBackend<F> {
  unsafe fn create_disabled(&self, target: u64, detour: F) -> Result<F, CreateError<Self::Error>> {
    let result = min_hook_rs::create_hook(target as *mut c_void, detour.address() as *mut c_void);
    match result {
      Ok(original) => Ok(unsafe { F::from_address(original as usize as u64) }),
      // MinHook's error does not prove that the target was untouched.  The
      // conservative default therefore retains a failed-resident reservation.
      Err(error) => Err(CreateError::Uncertain(error))
    }
  }

  fn enable(&self, target: u64) -> Result<(), Self::Error> {
    min_hook_rs::enable_hook(target as *mut c_void)
  }
}

struct HookInner<B: HookBackend> {
  backend: Arc<B>,
  target: u64,
  trampoline: Arc<B::Trampoline>,
  module: RetainedModuleHandle,
  lifecycle: HookLifecycle,
  backend_failed: AtomicBool
}

/// Typed hook owner. The generic lifecycle contract owns admission and
/// failed-resident state; this bridge only supplies retained module/trampoline
/// ownership and concrete backend operations.
pub struct RetainedHook<B: HookBackend> {
  inner: Arc<HookInner<B>>
}

impl<B: HookBackend> Clone for RetainedHook<B> {
  fn clone(&self) -> Self {
    Self {
      inner: Arc::clone(&self.inner)
    }
  }
}

pub struct HookInvocation<T, B: HookBackend> {
  trampoline: Arc<T>,
  _module_owner: RetainedModuleHandle,
  _backend: Arc<B>,
  _admission: andromeda_native::support::AdmissionGuard
}

impl<T, B: HookBackend> HookInvocation<T, B> {
  pub fn trampoline(&self) -> &T {
    &self.trampoline
  }
}

impl<B: HookBackend> RetainedHook<B> {
  pub fn new(backend: Arc<B>, target: u64, trampoline: B::Trampoline, module: RetainedModuleHandle) -> Self {
    Self {
      inner: Arc::new(HookInner {
        backend,
        target,
        trampoline: Arc::new(trampoline),
        module,
        lifecycle: HookLifecycle::new(),
        backend_failed: AtomicBool::new(false)
      })
    }
  }

  pub fn module(&self) -> &RetainedModuleHandle {
    &self.inner.module
  }

  pub fn admit(&self) -> Result<HookInvocation<B::Trampoline, B>, andromeda_native::support::AdmissionError> {
    let admission = self.inner.lifecycle.admission().admit()?;
    Ok(HookInvocation {
      trampoline: Arc::clone(&self.inner.trampoline),
      _module_owner: self.inner.module.clone(),
      _backend: Arc::clone(&self.inner.backend),
      _admission: admission
    })
  }

  pub fn teardown(&self) -> TeardownResult {
    if self.inner.backend_failed.load(Ordering::Acquire) || self.inner.lifecycle.is_failed_resident() {
      return TeardownResult::FailedResident;
    }
    if !self.inner.lifecycle.begin_teardown() {
      return TeardownResult::FailedResident;
    }
    let backend = Arc::clone(&self.inner.backend);
    let target = self.inner.target;
    let failed = &self.inner.backend_failed;
    if backend.disable(target).is_err() {
      failed.store(true, Ordering::Release);
      self.inner.lifecycle.fail_resident();
      return TeardownResult::FailedResident;
    }
    let token = unsafe { backend.entry_quiescence(target) };
    let lifecycle_result = self.inner.lifecycle.finish_teardown(token, || {
      if backend.remove(target).is_err() {
        failed.store(true, Ordering::Release);
      }
    });
    if failed.load(Ordering::Acquire) || lifecycle_result == TeardownResult::FailedResident {
      TeardownResult::FailedResident
    } else {
      TeardownResult::Quiescent
    }
  }

  /// Disable this hook while deliberately retaining the trampoline and every
  /// owner.  The generic installer uses this policy because an original
  /// function pointer may have escaped through a callback lease: even a
  /// backend entry-quiescence proof does not prove that such a fallback
  /// pointer no longer exists in caller state.  This is intentionally
  /// separate from the legacy `teardown`, whose release contract is preserved
  /// for existing consumers.
  pub fn disable_failed_resident(&self) -> TeardownResult {
    if self.inner.backend_failed.load(Ordering::Acquire) || self.inner.lifecycle.is_failed_resident() {
      return TeardownResult::FailedResident;
    }
    if !self.inner.lifecycle.begin_teardown() {
      return TeardownResult::FailedResident;
    }
    if self.inner.backend.disable(self.inner.target).is_err() {
      self.inner.backend_failed.store(true, Ordering::Release);
    }
    self.inner.lifecycle.fail_resident();
    TeardownResult::FailedResident
  }
}

impl<B: HookBackend> Drop for RetainedHook<B> {
  fn drop(&mut self) {
    // Enabled or failed-resident hooks cannot be safely unloaded merely
    // because their Rust owner was dropped. Leak one owner intentionally so
    // the backend, trampoline, and module remain resident.
    if !self.inner.lifecycle.can_release() || self.inner.backend_failed.load(Ordering::Acquire) {
      let retained = Arc::clone(&self.inner);
      let _ = Arc::into_raw(retained);
    }
  }
}
