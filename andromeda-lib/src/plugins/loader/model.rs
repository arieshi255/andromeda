pub(super) use andromeda_abi::{
  AnHeader, AnHostV1, AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnRuntimeV1, AnStatus
};
use andromeda_common::lifecycle::LifecycleSession;
use semver::{Version, VersionReq};
pub(super) use std::{
  collections::{BTreeMap, HashMap, HashSet, VecDeque},
  ffi::c_void,
  path::PathBuf,
  sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex, OnceLock
  },
  thread::ThreadId
};

pub(super) use super::super::inventory::{PluginState, PluginView};

pub(super) type EntryFn = unsafe extern "C" fn(u32, *const AnHeader, *mut c_void, u32) -> AnStatus;

pub(super) const PE_AMD64_MACHINE: u16 = 0x8664;
pub(super) const PE32_PLUS_MAGIC: u16 = 0x20b;
pub(super) const MAX_HOST_STRING: u64 = 64 * 1024;

pub(super) use crate::plugins::packages::{GameConstraint, PluginManifest, RequiredInterface};

pub(super) struct LoadedModule {
  // HMODULE is retained as an integer because the manager is moved between the
  // loader worker and render owner; it is never passed to Rust or unloaded.
  pub(super) _handle: usize,
  pub(super) entry: EntryAddress
}

pub(super) struct ModuleLoadError {
  pub(super) detail: String,
  pub(super) resident: bool,
  pub(super) incompatible: bool
}

/// The immutable package identity used to create a fresh session for a
/// resident module.  The module itself is deliberately kept on PluginRecord;
/// this metadata is only the safe re-entry path after a cooperative disable.
#[derive(Clone)]
pub(super) struct ActivationSource {
  pub(super) manifest: PluginManifest,
  pub(super) manifest_path: PathBuf,
  pub(super) binary_path: PathBuf,
  /// Whether this source came from the repository-managed selection.  A
  /// resident DLL must never be replaced merely because an unmanaged manifest
  /// happens to use the same ID.
  pub(super) managed: bool
}

#[derive(Clone, Copy)]
pub(super) struct EntryAddress(pub(super) usize);

// The address is an OS-resolved code pointer from a resident module. It is
// invoked only after render-owner dispatch has serialized the callback, and the
// module handle is intentionally retained until process termination.

impl EntryAddress {
  pub(super) unsafe fn invoke(
    self,
    requested_major: u32,
    host: *const AnHeader,
    output: *mut c_void,
    capacity: u32
  ) -> AnStatus {
    let function: EntryFn = unsafe { std::mem::transmute(self.0) };
    unsafe { function(requested_major, host, output, capacity) }
  }
}

pub(super) struct LoadedCandidate {
  pub(super) manifest: PluginManifest,
  pub(super) module: LoadedModule,
  pub(super) session: Arc<Session>,
  pub(super) inventory_key: String,
  pub(super) version: Option<Version>,
  pub(super) dependencies: BTreeMap<String, VersionReq>
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Lifecycle {
  Loaded,
  Negotiated,
  Active,
  Draining,
  Disabled,
  Quarantined
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PluginDescriptor {
  pub(super) context: usize,
  pub(super) start: AnPluginStartFn,
  pub(super) frame: AnPluginFrameFn,
  pub(super) stop: AnPluginStopFn
}

pub(super) struct PluginRecord {
  pub(super) id: String,
  pub(super) version: Option<Version>,
  pub(super) dependencies: BTreeMap<String, VersionReq>,
  pub(super) inventory_key: String,
  pub(super) module: LoadedModule,
  pub(super) session: Arc<Session>,
  pub(super) descriptor: Option<PluginDescriptor>,
  pub(super) lifecycle: Lifecycle,
  pub(super) frame_calls: u64,
  pub(super) stop_calls: u32,
  pub(super) enable_eligibility: EnableEligibility,
  pub(super) restart_required: bool,
  pub(super) detail: Option<String>,
  pub(super) inventory_state: Option<PluginState>,
  pub(super) has_main_ui: bool,
  pub(super) has_config_ui: bool
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EnableEligibility {
  NotEligible,
  NeverStarted,
  Stopped
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum UiAction {
  Main,
  Config
}

pub(super) struct HandoffProgress {
  pub(super) previous: ThreadId,
  pub(super) replacement: ThreadId,
  pub(super) lifecycle_rebound: bool,
  pub(super) rebound_sessions: HashSet<u64>
}

pub(super) struct Manager {
  pub(super) pending: VecDeque<LoadedCandidate>,
  pub(super) plugins: HashMap<String, PluginRecord>,
  /// Metadata failures are retained separately from resident records so a
  /// plugin whose DLL could not be loaded still blocks its dependents.
  pub(super) blocked_plugins: HashMap<String, String>,
  pub(super) activation_sources: HashMap<String, ActivationSource>,
  pub(super) inventory: HashMap<String, PluginView>,
  pub(super) discovery_error: Option<String>,
  pub(super) disable_requests: VecDeque<String>,
  pub(super) enable_requests: VecDeque<String>,
  pub(super) ui_requests: VecDeque<(String, UiAction, u64)>,
  pub(super) staging_ids: HashMap<String, ActivationSource>,
  /// Runtime replacements are intentionally a separate lane from ordinary
  /// discovery.  The package worker may enqueue a request, but only the
  /// render owner may stop the old session, create the new session, or invoke
  /// entry/start.
  pub(super) hot_updates: HashMap<String, HotUpdateTransition>,
  pub(super) hot_update_ready: VecDeque<HotUpdateArtifact>,
  /// Retired generations remain addressable by lifecycle/session cleanup but
  /// are never dispatched by ID.  This is also the residency anchor for the
  /// old HMODULE after a successful replacement.
  pub(super) tombstones: Vec<PluginRecord>,
  pub(super) render_owner: Option<ThreadId>,
  /// A partially applied owner transition fences all render callbacks until
  /// the queued transition is retried and committed consistently.
  pub(super) handoff_fence: Option<(ThreadId, ThreadId)>,
  pub(super) handoff_progress: Option<HandoffProgress>,
  pub(super) restart_notice_pending: bool
}

impl Manager {
  pub(super) fn new() -> Self {
    Self {
      pending: VecDeque::new(),
      plugins: HashMap::new(),
      blocked_plugins: HashMap::new(),
      activation_sources: HashMap::new(),
      inventory: HashMap::new(),
      discovery_error: None,
      disable_requests: VecDeque::new(),
      enable_requests: VecDeque::new(),
      ui_requests: VecDeque::new(),
      staging_ids: HashMap::new(),
      hot_updates: HashMap::new(),
      hot_update_ready: VecDeque::new(),
      tombstones: Vec::new(),
      render_owner: None,
      handoff_fence: None,
      handoff_progress: None,
      restart_notice_pending: false
    }
  }
}

pub(super) struct HotUpdateRequest {
  pub(super) id: String,
  pub(super) source: ActivationSource,
  pub(super) inventory_key: String,
  pub(super) old_session_id: u64,
  pub(super) selection_root: PathBuf
}

pub(super) enum HotUpdatePhase {
  StopPending,
  Quiescing,
  Staging,
  Ready(LoadedModule),
  Activating
}

pub(super) struct HotUpdateTransition {
  pub(super) request: HotUpdateRequest,
  pub(super) old: Option<PluginRecord>,
  pub(super) phase: HotUpdatePhase,
  pub(super) selection_invalid: bool
}

pub(super) struct HotUpdateArtifact {
  pub(super) id: String,
  pub(super) source: ActivationSource,
  pub(super) module: Result<LoadedModule, String>,
  pub(super) selection_current: bool
}

pub(super) struct Session {
  pub(super) id: u64,
  pub(super) revoked: AtomicBool,
  pub(super) context_addr: usize,
  pub(super) host_addr: usize,
  pub(super) runtime_addr: usize,
  pub(super) lifecycle: LifecycleSession,
  pub(super) event_drain: Option<andromeda_common::adapters::SharedEventDrain>,
  pub(super) optional_attachment: Option<andromeda_common::adapters::SharedOptionalSessionAttachment>,
  pub(super) lifecycle_interest: AtomicBool,
  pub(super) message_bound: AtomicBool,
  pub(super) message_closed: AtomicBool,
  pub(super) owner: Mutex<Option<ThreadId>>
}

impl Session {
  pub(super) fn context(&self) -> *mut c_void {
    self.context_addr as *mut c_void
  }

  pub(super) fn host(&self) -> *const AnHostV1 {
    self.host_addr as *const AnHostV1
  }

  pub(super) fn runtime(&self) -> *const AnRuntimeV1 {
    self.runtime_addr as *const AnRuntimeV1
  }

  pub(super) fn revoke(&self) {
    self.revoked.store(true, Ordering::Release);
    let close_result = self.close_message_endpoint();
    if let Err(status) = close_result {
      crate::plugins::loader::session::retain_failed_message_close(self.id);
      log::warn!(
        "[plugins] message route close failed while revoking session {}: status {status}",
        self.id
      );
    } else if !self.message_quiescent() {
      crate::plugins::loader::session::retain_failed_message_close(self.id);
      log::debug!(
        "[plugins] message route retirement deferred for revoked session {}",
        self.id
      );
    }
    match self.close_adapter_services() {
      Ok(()) => {
        if !self.optional_quiescent() {
          log::debug!(
            "[plugins] optional adapter attachment retirement deferred for revoked session {}",
            self.id
          );
        }
      }
      Err(status) => {
        log::warn!(
          "[plugins] optional adapter attachment close was not confirmed while revoking session {}: status {status}",
          self.id
        );
      }
    }
    crate::plugins::loader::ui_actions::service(crate::plugins::session_access()).close_session(self.id);
    self.lifecycle.revoke();
    crate::plugins::common_api::revoke_session(self.id);
  }

  pub(super) fn close_adapter_events(&self) {
    if let Some(drain) = &self.event_drain {
      drain.close_session(self.id);
    }
  }

  pub(super) fn close_optional_attachment(&self) -> Result<(), AnStatus> {
    let Some(attachment) = &self.optional_attachment else {
      return Ok(());
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| attachment.close_session(self.id))) {
      Ok(Ok(())) => Ok(()),
      Ok(Err(status)) => {
        crate::plugins::loader::session::retain_failed_optional_attachment(
          attachment.clone(),
          self.id,
          "close returned an error"
        );
        Err(status)
      }
      Err(_) => {
        crate::plugins::loader::session::retain_failed_optional_attachment(
          attachment.clone(),
          self.id,
          "close panicked"
        );
        Err(andromeda_abi::AN_STATUS_FAULT)
      }
    }
  }

  pub(super) fn close_adapter_services(&self) -> Result<(), AnStatus> {
    self.close_adapter_events();
    self.close_optional_attachment()
  }

  pub(super) fn close_common_services(&self) -> Result<(), AnStatus> {
    crate::plugins::common_api::close_session_admission(self.id)
  }

  pub(super) fn common_quiescent(&self) -> bool {
    crate::plugins::common_api::session_quiescent(self.id)
  }

  /// The host session coordinates retirement; each provider keeps its own
  /// admission authority. Close every lane even if an earlier close is pending.
  /// Never wait for another callback or drop a provider on an uncertain close.
  pub(super) fn begin_service_drain(&self) -> Result<(), AnStatus> {
    self.lifecycle.drain();
    let common = self.close_common_services();
    let messages = self.close_message_endpoint();
    let adapter = self.close_adapter_services();
    crate::plugins::loader::ui_actions::service(crate::plugins::session_access()).close_session(self.id);
    let mut pending = false;
    for outcome in [common, messages, adapter] {
      match outcome {
        Ok(()) => {}
        Err(andromeda_abi::AN_STATUS_NOT_READY) => pending = true,
        Err(status) => return Err(status)
      }
    }
    if pending {
      Err(andromeda_abi::AN_STATUS_NOT_READY)
    } else {
      Ok(())
    }
  }

  pub(super) fn rebind_services(&self, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    if let Some(drain) = &self.event_drain {
      let status = drain.rebind_session(self.id, previous, replacement);
      if status != andromeda_abi::AN_OK {
        return status;
      }
    }
    if self.message_bound.load(Ordering::Acquire) && !self.message_closed.load(Ordering::Acquire) {
      let Some(service) = crate::plugins::loader::session::plugin_messages_service() else {
        return andromeda_abi::AN_STATUS_REVOKED;
      };
      let status = service.rebind_session(self.id, previous, replacement);
      if status != andromeda_abi::AN_OK {
        if let Some(drain) = &self.event_drain {
          let _ = drain.rebind_session(self.id, replacement, previous);
        }
        return status;
      }
    }
    andromeda_abi::AN_OK
  }

  pub(super) fn is_revoked(&self) -> bool {
    self.revoked.load(Ordering::Acquire) || self.adapter_failure().is_some()
  }

  pub(super) fn adapter_failure(&self) -> Option<andromeda_abi::AnStatus> {
    self.event_drain.as_ref().and_then(|d| d.session_failure(self.id))
  }

  pub(super) fn adapter_quiescent(&self) -> bool {
    self.event_drain.as_ref().is_none_or(|d| d.session_quiescent(self.id))
  }

  pub(super) fn optional_quiescent(&self) -> bool {
    self.optional_attachment.as_ref().is_none_or(|attachment| {
      std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| attachment.session_quiescent(self.id))).unwrap_or(false)
    })
  }

  pub(super) fn close_message_endpoint(&self) -> Result<(), AnStatus> {
    if !self.message_bound.load(Ordering::Acquire) || self.message_closed.load(Ordering::Acquire) {
      return Ok(());
    }
    let Some(service) = crate::plugins::loader::session::plugin_messages_service() else {
      return Err(andromeda_abi::AN_STATUS_REVOKED);
    };
    service.close_session(self.id)?;
    self.message_closed.store(true, Ordering::Release);
    Ok(())
  }

  pub(super) fn activate_message_endpoint(&self) -> AnStatus {
    if !self.message_bound.load(Ordering::Acquire) || self.message_closed.load(Ordering::Acquire) {
      return andromeda_abi::AN_OK;
    }
    crate::plugins::loader::session::plugin_messages_service()
      .map(|service| service.activate_session(self.id))
      .unwrap_or(andromeda_abi::AN_STATUS_REVOKED)
  }

  pub(super) fn message_quiescent(&self) -> bool {
    if !self.message_bound.load(Ordering::Acquire) {
      return true;
    }
    if !self.message_closed.load(Ordering::Acquire) {
      return false;
    }
    crate::plugins::loader::session::plugin_messages_service().is_some_and(|service| service.session_quiescent(self.id))
  }

  pub(super) fn session_quiescent(&self) -> bool {
    // Poll every lane even when an earlier service is still busy.  In
    // particular, a closed optional provider must get a chance to retire its
    // own route while mandatory event callbacks drain.
    let adapter_quiescent = self.adapter_quiescent();
    let optional_quiescent = self.optional_quiescent();
    let message_quiescent = self.message_quiescent();
    let common_quiescent = self.common_quiescent();
    let ui_quiescent =
      crate::plugins::loader::ui_actions::service(crate::plugins::session_access()).session_quiescent(self.id);
    adapter_quiescent && optional_quiescent && message_quiescent && common_quiescent && ui_quiescent
  }

  pub(super) fn bind_owner(&self, owner: ThreadId) {
    *self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(owner);
  }

  pub(super) fn owned_by(&self, owner: ThreadId) -> bool {
    *self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) == Some(owner)
  }

  pub(super) fn mark_lifecycle_interest(&self) {
    self.lifecycle_interest.store(true, Ordering::Release);
  }

  pub(super) fn lifecycle_interest(&self) -> bool {
    self.lifecycle_interest.load(Ordering::Acquire)
  }
}

#[repr(C)]
pub(super) struct SessionContext {
  pub(super) _session_id: u64
}

pub(super) static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);
pub(super) static SESSIONS: OnceLock<Mutex<HashMap<usize, Arc<Session>>>> = OnceLock::new();
pub(super) static MANAGER: OnceLock<Mutex<Manager>> = OnceLock::new();
/// Serializes package-selection admission with hot entry/start.  The guard is
/// never held while taking the manager lock in the opposite order, and package
/// callers fail closed rather than waiting behind render-owner callbacks.
pub(super) static HOT_UPDATE_ADMISSION: OnceLock<Mutex<()>> = OnceLock::new();
pub(super) static LOADER_STARTED: OnceLock<()> = OnceLock::new();

pub(super) fn sessions() -> &'static Mutex<HashMap<usize, Arc<Session>>> {
  SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(super) fn manager() -> &'static Mutex<Manager> {
  MANAGER.get_or_init(|| Mutex::new(Manager::new()))
}

pub(super) fn hot_update_admission() -> &'static Mutex<()> {
  HOT_UPDATE_ADMISSION.get_or_init(|| Mutex::new(()))
}

pub(super) fn lock_sessions() -> std::sync::MutexGuard<'static, HashMap<usize, Arc<Session>>> {
  sessions().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(super) fn lock_manager() -> std::sync::MutexGuard<'static, Manager> {
  manager().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}
