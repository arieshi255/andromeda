//! Process-local memory, module and bounded signature services.
//!
//! The facade preserves the public CommonServices API while responsibility
//! modules own state, memory, modules/PE identity, scanner, and scan budget.
//! Retained module leases also keep the exact native module path captured
//! during identity inspection for adapter-local process-tied discovery.

use andromeda_abi::{AN_STATUS_NOT_READY, AnMemoryRegionV1, AnModuleV1, AnStatus};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

pub use hash::sha256_bounded_bytes;
pub use hooks::{
  HookAccess, HookGroup, HookGroupError, HookLease, InstallError, InstalledHook, PublishError, install, install_binding
};
pub use native::{
  CreateError, HookBackend, HookCreationBackend, HookFn, HookInvocation, MinHookBackend, NativeServicesError,
  NativeServicesProvider, RetainedHook, VerifiedNativeIdentity
};
pub use state::RetainedModuleHandle;

mod budget;
mod hash;
mod hooks;
mod memory;
mod modules;
mod native;
mod pe;
mod scan_pattern;
mod scanner;
mod state;
pub mod virtual_tables;

const ABI_MAJOR: u32 = 1;
const ABI_MINOR: u32 = 0;
const MAX_READ_WRITE: u64 = 16 * 1024 * 1024;
const MAX_SCAN_RANGE: u64 = 64 * 1024 * 1024;
const SCAN_CHUNK: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanError {
  pub status: AnStatus,
  pub count: u32
}

/// Thread-safe implementation of the common runtime services.
#[derive(Clone)]
pub struct CommonServices {
  pub(crate) inner: Arc<state::Inner>
}

impl CommonServices {
  pub fn new() -> Self {
    Self {
      inner: Arc::new(state::Inner {
        state: Mutex::new(state::State {
          sessions: Default::default(),
          revoked: Default::default(),
          admissions: Default::default(),
          session_gates: Default::default()
        }),
        next_generation: AtomicU64::new(1),
        active_scan_bytes: AtomicU64::new(0)
      })
    }
  }

  pub fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
    memory::query_region(address)
  }

  pub unsafe fn read(&self, address: u64, buffer: *mut u8, len: u64) -> (AnStatus, u64) {
    unsafe { memory::transfer(address, buffer, len, false) }
  }

  /// Bounded native-to-plugin copy used by the generic native transport.
  /// Pointer validity remains the caller's ABI obligation; the transfer is
  /// bounded and protection-checked by the existing memory service.
  pub unsafe fn copy_from_native(&self, address: u64, output: *mut u8, len: u64) -> (AnStatus, u64) {
    unsafe { self.read(address, output, len) }
  }

  pub unsafe fn write(&self, address: u64, buffer: *const u8, len: u64) -> (AnStatus, u64) {
    unsafe { memory::transfer(address, buffer as *mut u8, len, true) }
  }

  pub fn open_module(&self, session_id: u64, name: &str) -> Result<AnModuleV1, AnStatus> {
    modules::open_module(&self.inner, session_id, name)
  }

  pub fn close_module(&self, session_id: u64, handle: u64, generation: u64) -> AnStatus {
    modules::close_module(&self.inner, session_id, handle, generation)
  }

  pub fn retain_module(&self, session_id: u64, handle: u64, generation: u64) -> Result<RetainedModuleHandle, AnStatus> {
    modules::retain_module(&self.inner, session_id, handle, generation)
  }

  pub fn open_module_retained(
    &self,
    session_id: u64,
    name: &str
  ) -> Result<(AnModuleV1, RetainedModuleHandle), AnStatus> {
    let metadata = self.open_module(session_id, name)?;
    let retained = self.retain_module(session_id, metadata.handle, metadata.generation)?;
    Ok((metadata, retained))
  }

  pub fn scan(
    &self,
    session_id: u64,
    handle: u64,
    generation: u64,
    start_offset: u64,
    length: u64,
    pattern: &[u8],
    mask: &[u8],
    expected_count: u32
  ) -> Result<Vec<u64>, ScanError> {
    scanner::scan(
      &self.inner,
      session_id,
      handle,
      generation,
      start_offset,
      length,
      pattern,
      mask,
      expected_count
    )
  }

  pub fn revoke_session(&self, session_id: u64) {
    modules::revoke_session(&self.inner, session_id);
  }

  /// Atomically joins a validated host session to the revocation gate used by
  /// native callbacks.  The lock is released before the atomic admission, so
  /// revocation and callbacks never wait on one another and an already
  /// admitted callback retains its owner until return.
  pub(crate) fn admit_session(&self, session_id: u64) -> Result<andromeda_native::support::AdmissionGuard, AnStatus> {
    let gate = {
      let mut state = self.inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
      if state.revoked.contains(&session_id) {
        return Err(andromeda_abi::AN_STATUS_REVOKED);
      }
      state.session_gates.entry(session_id).or_default().clone()
    };
    gate.admit().map_err(|_| andromeda_abi::AN_STATUS_REVOKED)
  }

  pub fn native_provider<'profile>(
    &self,
    session_id: u64,
    module: RetainedModuleHandle,
    identity: VerifiedNativeIdentity,
    profile: &'profile andromeda_native::support::BindingProfile
  ) -> Result<NativeServicesProvider<'profile>, NativeServicesError> {
    NativeServicesProvider::new(self.clone(), session_id, module, identity, profile)
  }
}

impl Default for CommonServices {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod native_tests;
