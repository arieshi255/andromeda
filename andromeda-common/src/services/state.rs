//! Shared CommonServices ownership and session/module lease state.

use andromeda_abi::AnModuleV1;
use andromeda_native::support::Admission;
use std::{
  collections::{HashMap, HashSet},
  path::{Path, PathBuf},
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
  pub(super) revoked: HashSet<u64>,
  pub(super) admissions: HashMap<u64, Vec<Admission>>,
  /// The gate used by every generic native context for this host session.
  /// It is deliberately separate from adapter-local gates: revocation must
  /// close the exact gate used by native admission.
  pub(super) session_gates: HashMap<u64, Admission>
}

pub(super) struct Session {
  pub(super) modules: HashMap<(u64, u64), Arc<ModuleLease>>
}

pub(super) struct ModuleLease {
  pub(super) module: HMODULE,
  pub(super) info: AnModuleV1,
  /// Captured from the loaded PE section table, retained with this generation.
  /// Missing or malformed .text rejects text scans, without a module fallback.
  pub(super) text: Option<super::pe::SectionRange>,
  /// The exact OS-native path returned by GetModuleFileNameW while this
  /// lease's image metadata and file hash were captured.  This is deliberately
  /// Rust-only state; it is not part of the plugin ABI.
  pub(super) path: PathBuf
}

/// Rust-only loader ownership. Metadata is a copied wire record; this token
/// retains the underlying loader reference across close and session revoke.
#[derive(Clone)]
pub struct RetainedModuleHandle {
  pub(super) lease: Arc<ModuleLease>
}

impl RetainedModuleHandle {
  pub fn metadata(&self) -> AnModuleV1 {
    self.lease.info
  }

  pub fn handle(&self) -> u64 {
    self.lease.info.handle
  }

  pub fn generation(&self) -> u64 {
    self.lease.info.generation
  }

  /// Returns the retained module's OS-native path.  The path is retained with
  /// the loader lease so callers do not rediscover a module through the CWD,
  /// a DLL name, or a later filesystem lookup.
  pub fn module_path(&self) -> &Path {
    &self.lease.path
  }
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
