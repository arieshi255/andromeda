//! Shared CommonServices ownership and session/module lease state.

use andromeda_abi::AnModuleV1;
use std::{
  collections::{HashMap, HashSet},
  sync::atomic::AtomicU64,
  sync::{Arc, Mutex}
};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};

pub(super) struct Inner {
  pub(super) state: Mutex<State>,
  pub(super) next_generation: AtomicU64,
  pub(super) active_scan_bytes: AtomicU64
}

pub(super) struct State {
  pub(super) sessions: HashMap<u64, Session>,
  pub(super) revoked: HashSet<u64>
}

pub(super) struct Session {
  pub(super) modules: HashMap<(u64, u64), Arc<ModuleLease>>
}

pub(super) struct ModuleLease {
  pub(super) module: HMODULE,
  pub(super) info: AnModuleV1
}

pub(super) struct ModuleHandleGuard(pub(super) Option<HMODULE>);

impl Drop for ModuleHandleGuard {
  fn drop(&mut self) {
    if let Some(module) = self.0.take() {
      unsafe {
        let _ = FreeLibrary(module);
      }
    }
  }
}

impl ModuleHandleGuard {
  pub(super) fn into_inner(mut self) -> HMODULE {
    self.0.take().expect("module handle guard already consumed")
  }
}

// HMODULE is a process loader handle. Sharing this lease only shares the
// loader reference; all operation metadata is copied before the OS call.
unsafe impl Send for ModuleLease {}
unsafe impl Sync for ModuleLease {}

impl Drop for ModuleLease {
  fn drop(&mut self) {
    unsafe {
      let _ = FreeLibrary(self.module);
    }
  }
}
