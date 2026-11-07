//! FFXIV Rich Presence plugin.
//!
//! The render callback does exactly one native operation: copy the fixed-size
//! ABI 1.2 snapshot into an owned mailbox.  Configuration, Excel reads, policy,
//! Discord IPC, and all filesystem work live on the detached worker.
mod config;
mod data_client;
mod diagnostics;
mod hold;
mod mapping;
mod silence;
#[cfg(test)]
mod tests;
pub mod ui;
mod upstream;
use andromeda_abi::{AN_OK, AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE};
use andromeda_ffxiv_api::native::client::game::Conditions;
use andromeda_ffxiv_api::presence_state::{
  AnFfxivPresenceStateSnapshotFn, AnFfxivPresenceStateV1, AnFfxivPresenceStateV1Table, FLAG_CHARACTER_CONTINUITY,
  FLAG_LOCAL_CHARACTER_ABSENT, FLAG_PRODUCER_READY, FLAG_STATE_KNOWN, KNOWN_CHARACTER_NAME, KNOWN_CONDITIONS,
  KNOWN_CONTENT_ID, KNOWN_CURRENT_WORLD, KNOWN_CUTSCENE_CONDITIONS, KNOWN_DUTY_CONDITION, KNOWN_FREE_COMPANY_TAG,
  KNOWN_HOME_WORLD, KNOWN_HOUSING_WARD, KNOWN_JOB, KNOWN_LEVEL, KNOWN_LOADING, KNOWN_ONLINE, KNOWN_ONLINE_STATUS_ID,
  KNOWN_PARTY_COUNT, KNOWN_PUBLIC_INSTANCE, KNOWN_TERRITORY, LOADING_LOADED, OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT,
  OBSERVATION_KIND_READY, OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING,
  OBSERVATION_PROVENANCE_NATIVE_READY, ONLINE_ONLINE, PRESENCE_STATE_ABI_MAJOR, PRESENCE_STATE_ABI_MINOR,
  PRESENCE_STATE_NAMESPACE
};
use andromeda_richpresence_core::{
  ClearReason, Continuity, Field, PlayerSnapshot, Policy, PolicyError, PolicyReducer, PresenceSnapshot, SessionMode,
  StatusSnapshot, UnknownReason
};
use andromeda_richpresence_transport::{
  ActivityGeneration, DiscordIpc, EnqueueStatus, InputAdmissionTicket, PresenceSample, PublicationReceipt,
  RetainExistingObservation, RevocationHandle, SilenceIngress, SilencePermissionCandidate, TransportConfig,
  TransportError, TransportFailureStage, TransportSnapshot, TransportStage
};
use andromeda_sdk::{Host, Plugin, Result as SdkResult, Status, UiFrame, export_plugin};
use config::{AssetConfig, LoadResult, PluginConfig, config_path, load, parse_language, save};
use core::ffi::c_void;
use core::mem::size_of;
use data_client::{
  ClassJobInfo, DataCapability, DataClient, DataClientError, OnlineStatusInfo, TerritoryInfo, WorldInfo
};
use diagnostics::{ClearDiagnostics, MetadataErrorClass, MetadataFailure, MetadataStage, classify_data_error};
use mapping::{copied_text, known, map_state, snapshot_eligibility, valid_snapshot_header};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
pub use ui::{SettingsDraft, UiAction, ViewStatus, draw};
const SOURCE: &str = "andromeda-richpresence";
const WORKER_TICK: Duration = Duration::from_millis(25);
const TRANSPORT_LEASE: Duration = Duration::from_secs(2);
static COMMAND_OPEN_SETTINGS: AtomicBool = AtomicBool::new(false);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClearCause {
  InputLease,
  FrameNotReady,
  FrameRevoked,
  FrameInvalid,
  ConfigReload,
  Consent,
  MetadataUnavailable,
  MetadataError,
  PolicyClear,
  PolicyError,
  Stop
}
impl ClearCause {
  fn code(self) -> u8 {
    match self {
      Self::InputLease => 1,
      Self::FrameNotReady => 2,
      Self::FrameRevoked => 3,
      Self::FrameInvalid => 4,
      Self::ConfigReload => 5,
      Self::Consent => 6,
      Self::MetadataUnavailable => 7,
      Self::MetadataError => 8,
      Self::PolicyClear => 9,
      Self::PolicyError => 10,
      Self::Stop => 11
    }
  }
  fn from_code(code: u8) -> Self {
    match code {
      1 => Self::InputLease,
      2 => Self::FrameNotReady,
      3 => Self::FrameRevoked,
      5 => Self::ConfigReload,
      6 => Self::Consent,
      7 => Self::MetadataUnavailable,
      8 => Self::MetadataError,
      9 => Self::PolicyClear,
      10 => Self::PolicyError,
      11 => Self::Stop,
      _ => Self::FrameInvalid
    }
  }
  fn label(self) -> &'static str {
    match self {
      Self::InputLease => "input-lease",
      Self::FrameNotReady => "frame-not-ready",
      Self::FrameRevoked => "frame-revoked",
      Self::FrameInvalid => "frame-invalid",
      Self::ConfigReload => "config-reload",
      Self::Consent => "consent",
      Self::MetadataUnavailable => "metadata-unavailable",
      Self::MetadataError => "metadata-error",
      Self::PolicyClear => "policy-clear",
      Self::PolicyError => "policy-error",
      Self::Stop => "stop"
    }
  }
}
#[derive(Clone)]
struct OwnedState {
  value: AnFfxivPresenceStateV1,
  received_at: Instant,
  captured_at: i64,
  clear_epoch: u64
}
struct QueuedState {
  state: OwnedState,
  hold_epoch: u64,
  ingress: silence::PendingInput
}
#[derive(Clone, Eq, PartialEq)]
struct SourceIdentity {
  owner_generation: u64,
  continuity_epoch: u64
}
enum ControlRequest {
  Save(PluginConfig),
  TogglePublishing
}
struct Mailbox {
  upstream_policy: AtomicBool,
  state: Mutex<Option<QueuedState>>,
  ingress_revision: AtomicU64,
  absence_sender: SyncSender<QueuedState>,
  absence_receiver: Mutex<Receiver<QueuedState>>,
  deferred_absence: Mutex<Option<QueuedState>>,
  absence_handoff: AtomicBool,
  control_sender: Sender<ControlRequest>,
  control_receiver: Mutex<Receiver<ControlRequest>>,
  clear_epoch: AtomicU64,
  clear_pending: AtomicBool,
  hold_epoch: AtomicU64,
  clear_cause: AtomicU64,
  revocation_epoch: AtomicU64,
  revocation_clear_epoch: AtomicU64,
  revocation_handle: Mutex<Option<RevocationHandle>>,
  stopped: AtomicBool
}
impl Mailbox {
  fn new() -> Self {
    let (control_sender, control_receiver) = mpsc::channel();
    let (absence_sender, absence_receiver) = mpsc::sync_channel(1);
    Self {
      upstream_policy: AtomicBool::new(false),
      state: Mutex::new(None),
      ingress_revision: AtomicU64::new(0),
      absence_sender,
      absence_receiver: Mutex::new(absence_receiver),
      deferred_absence: Mutex::new(None),
      absence_handoff: AtomicBool::new(false),
      control_sender,
      control_receiver: Mutex::new(control_receiver),
      clear_epoch: AtomicU64::new(0),
      clear_pending: AtomicBool::new(false),
      hold_epoch: AtomicU64::new(0),
      clear_cause: AtomicU64::new(ClearCause::FrameInvalid.code() as u64),
      revocation_epoch: AtomicU64::new(0),
      revocation_clear_epoch: AtomicU64::new(0),
      revocation_handle: Mutex::new(None),
      stopped: AtomicBool::new(false)
    }
  }
  fn try_state_with_ingress(&self, state: OwnedState, ingress: silence::PendingInput) -> bool {
    if self.stopped.load(Ordering::Acquire) {
      return false;
    }
    if let Ok(mut slot) = self.state.try_lock() {
      *slot = Some(QueuedState {
        state,
        hold_epoch: self.hold_epoch.load(Ordering::Acquire),
        ingress
      });
      true
    } else {
      false
    }
  }
  fn try_absence_with_ingress(&self, state: OwnedState, ingress: silence::PendingInput) -> bool {
    if self.stopped.load(Ordering::Acquire) {
      return false;
    }
    if self
      .absence_handoff
      .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
      .is_err()
    {
      return false;
    }
    if self.stopped.load(Ordering::Acquire) {
      self.absence_handoff.store(false, Ordering::Release);
      return false;
    }
    let hold_epoch = self.hold_epoch.load(Ordering::Acquire).saturating_add(1);
    let accepted = match self.absence_sender.try_send(QueuedState {
      state,
      hold_epoch,
      ingress
    }) {
      Ok(()) => true,
      Err(mpsc::TrySendError::Full(state)) => self.replace_pending_absence(state),
      Err(mpsc::TrySendError::Disconnected(_)) => false
    };
    if accepted {
      self.hold_epoch.store(hold_epoch, Ordering::Release);
    }
    self.absence_handoff.store(false, Ordering::Release);
    accepted
  }
  fn request_clear_with(&self, cause: ClearCause) {
    if self.clear_pending.swap(true, Ordering::AcqRel) {
      return;
    }
    self.clear_cause.store(cause.code() as u64, Ordering::Release);
    let epoch = self.clear_epoch.fetch_add(1, Ordering::AcqRel).saturating_add(1);
    self.revoke_transport(epoch);
  }
  fn publish_revocation_handle(&self, handle: RevocationHandle, expected_clear_epoch: u64) -> bool {
    let epoch = self.revocation_epoch.load(Ordering::Acquire);
    let mut slot = self.revocation_handle.lock().expect("revocation handle lock");
    if self.stopped.load(Ordering::Acquire) ||
      self.clear_epoch.load(Ordering::Acquire) != expected_clear_epoch ||
      self.revocation_epoch.load(Ordering::Acquire) != epoch
    {
      drop(slot);
      let _ = handle.clear();
      return false;
    }
    *slot = Some(handle);
    self.revocation_clear_epoch.store(0, Ordering::Release);
    if self.stopped.load(Ordering::Acquire) ||
      self.clear_epoch.load(Ordering::Acquire) != expected_clear_epoch ||
      self.revocation_epoch.load(Ordering::Acquire) != epoch
    {
      let handle = slot.take();
      drop(slot);
      if let Some(handle) = handle {
        let _ = handle.clear();
      }
      return false;
    }
    true
  }
  fn revoke_transport(&self, clear_epoch: u64) {
    self.revocation_epoch.fetch_add(1, Ordering::AcqRel);
    if let Ok(mut slot) = self.revocation_handle.try_lock() {
      if let Some(handle) = slot.take() {
        self.revocation_clear_epoch.store(clear_epoch, Ordering::Release);
        let _ = handle.clear();
      }
    }
  }
  fn take_revocation_clear(&self, clear_epoch: u64) -> bool {
    let marker = self.revocation_clear_epoch.load(Ordering::Acquire);
    marker != 0 &&
      marker <= clear_epoch &&
      self
        .revocation_clear_epoch
        .compare_exchange(marker, 0, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
  }
  fn request_control(&self, request: ControlRequest) -> bool {
    let cause = match &request {
      ControlRequest::Save(_) => ClearCause::ConfigReload,
      ControlRequest::TogglePublishing => ClearCause::Consent
    };
    self.request_clear_with(cause);
    !self.stopped.load(Ordering::Acquire) && self.control_sender.send(request).is_ok()
  }
  fn take_state(&self) -> Option<QueuedState> {
    if self.absence_handoff.load(Ordering::Acquire) {
      return None;
    }
    let Ok(absence) = self.absence_receiver.try_lock() else {
      return None;
    };
    if self.absence_handoff.load(Ordering::Acquire) {
      return None;
    }
    if let Ok(state) = absence.try_recv() {
      if self.absence_handoff.load(Ordering::Acquire) {
        *self.deferred_absence.lock().expect("deferred absence lock") = Some(state);
        return None;
      }
      return Some(state);
    }
    drop(absence);
    if let Some(state) = self.deferred_absence.lock().expect("deferred absence lock").take() {
      return Some(state);
    }
    self.state.try_lock().ok().and_then(|mut slot| slot.take())
  }
  fn take_control(&self) -> Option<ControlRequest> {
    match self.control_receiver.try_lock().ok()?.try_recv() {
      Ok(request) => Some(request),
      Err(TryRecvError::Empty | TryRecvError::Disconnected) => None
    }
  }
}
#[derive(Clone)]
struct UiSnapshot {
  config: PluginConfig,
  view: ViewStatus
}
struct UiSync {
  snapshot: Mutex<UiSnapshot>
}
impl UiSync {
  fn new(config: PluginConfig) -> Self {
    Self {
      snapshot: Mutex::new(UiSnapshot {
        config,
        view: ViewStatus::default()
      })
    }
  }
  fn update(&self, config: PluginConfig, view: ViewStatus) {
    if let Ok(mut snapshot) = self.snapshot.lock() {
      snapshot.config = config;
      snapshot.view = view;
    }
  }
  fn try_read(&self) -> Option<UiSnapshot> {
    self.snapshot.try_lock().ok().map(|snapshot| snapshot.clone())
  }
}
struct WorkerHandle {
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  thread: Option<JoinHandle<()>>
}
impl WorkerHandle {
  fn start(capability: DataCapability) -> Self {
    let mailbox = Arc::new(Mailbox::new());
    let ui = Arc::new(UiSync::new(PluginConfig::default()));
    let worker_mailbox = Arc::clone(&mailbox);
    let worker_ui = Arc::clone(&ui);
    #[cfg(test)]
    let (backend, config_override, original): (Box<dyn WorkerBackend>, Option<PathBuf>, bool) = test_worker_setup()
      .map(|setup| (setup.backend, Some(setup.config_path), !setup.legacy_policy))
      .unwrap_or_else(|| (Box::new(ProductionBackend { capability }), None, true));
    #[cfg(not(test))]
    let (backend, config_override, original): (Box<dyn WorkerBackend>, Option<PathBuf>, bool) =
      (Box::new(ProductionBackend { capability }), None, true);
    mailbox.upstream_policy.store(original, Ordering::Release);
    let thread = thread::Builder::new()
      .name("andromeda-richpresence".to_owned())
      .spawn(move || {
        #[cfg(test)]
        if !original {
          return worker_loop(worker_mailbox, worker_ui, backend, config_override);
        }
        upstream::run(worker_mailbox, worker_ui, backend, config_override)
      })
      .ok();
    Self { mailbox, ui, thread }
  }
  fn stop(&mut self) {
    self.mailbox.stopped.store(true, Ordering::Release);
    self.mailbox.request_clear_with(ClearCause::Stop);
    let _ = self.thread.take();
  }
}
#[cfg(test)]
struct TestWorkerSetup {
  legacy_policy: bool,
  config_path: PathBuf,
  backend: Box<dyn WorkerBackend>
}
#[cfg(test)]
static TEST_WORKER_SETUP: std::sync::OnceLock<Mutex<Option<TestWorkerSetup>>> = std::sync::OnceLock::new();
#[cfg(test)]
fn test_worker_setup() -> Option<TestWorkerSetup> {
  TEST_WORKER_SETUP.get_or_init(|| Mutex::new(None)).lock().ok()?.take()
}
#[cfg(test)]
fn install_test_worker_setup(setup: TestWorkerSetup) {
  *TEST_WORKER_SETUP
    .get_or_init(|| Mutex::new(None))
    .lock()
    .expect("test worker setup lock") = Some(setup);
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MetadataOpenFailure {
  Unavailable(DataClientError)
}
impl MetadataOpenFailure {
  fn label(self) -> &'static str {
    match self {
      Self::Unavailable(DataClientError::Status(status)) if status == AN_STATUS_NOT_READY => "not-ready",
      Self::Unavailable(DataClientError::Status(status)) if status == AN_STATUS_REVOKED => "revoked",
      Self::Unavailable(DataClientError::Status(status)) if status == AN_STATUS_STALE => "stale",
      Self::Unavailable(_) => "unavailable"
    }
  }
  fn is_not_ready(self) -> bool {
    matches!(self, Self::Unavailable(DataClientError::Status(status)) if status == AN_STATUS_NOT_READY)
  }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TransportFailure {
  Configuration,
  Lifecycle,
  Activity,
  Payload,
  Json,
  Io,
  Protocol,
  Worker
}
impl TransportFailure {
  fn label(self) -> &'static str {
    match self {
      Self::Configuration => "configuration",
      Self::Lifecycle => "lifecycle",
      Self::Activity => "activity",
      Self::Payload => "payload",
      Self::Json => "json",
      Self::Io => "io",
      Self::Protocol => "protocol",
      Self::Worker => "worker"
    }
  }
}
fn classify_transport_error(error: &TransportError) -> TransportFailure {
  match error {
    TransportError::InvalidConfig(_) => TransportFailure::Configuration,
    TransportError::Lifecycle(_) => TransportFailure::Lifecycle,
    TransportError::InvalidActivity(_) => TransportFailure::Activity,
    TransportError::PayloadTooLarge { .. } => TransportFailure::Payload,
    TransportError::InvalidJson(_) => TransportFailure::Json,
    TransportError::Io(_) => TransportFailure::Io,
    TransportError::Protocol(_) => TransportFailure::Protocol,
    TransportError::WorkerSpawn(_) | TransportError::WorkerAlreadyRunning => TransportFailure::Worker
  }
}
trait WorkerBackend: Send {
  fn open_metadata(&mut self, language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure>;
  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure>;
}
struct ProductionBackend {
  capability: DataCapability
}
impl WorkerBackend for ProductionBackend {
  fn open_metadata(&mut self, language: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    DataClient::discover(self.capability, language)
      .map(|data| Box::new(data) as Box<dyn MetadataProvider>)
      .map_err(MetadataOpenFailure::Unavailable)
  }
  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    DiscordIpc::new(config)
      .map(|transport| Box::new(OwnedIpcSink { transport }) as Box<dyn PresenceSink>)
      .map_err(|error| classify_transport_error(&error))
  }
}
impl Drop for WorkerHandle {
  fn drop(&mut self) {
    self.stop();
  }
}
struct RichPresencePlugin {
  snapshot: Option<AnFfxivPresenceStateSnapshotFn>,
  context: *mut c_void,
  active: bool,
  command_registered: bool,
  worker: Option<WorkerHandle>,
  settings_open: bool,
  draft: SettingsDraft,
  view: ViewStatus,
  draft_dirty: bool
}
impl Default for RichPresencePlugin {
  fn default() -> Self {
    Self {
      snapshot: None,
      context: core::ptr::null_mut(),
      active: false,
      command_registered: false,
      worker: None,
      settings_open: false,
      draft: SettingsDraft::default(),
      view: ViewStatus::default(),
      draft_dirty: false
    }
  }
}
impl Plugin for RichPresencePlugin {
  fn start(&mut self, host: &Host<'_>) -> SdkResult<()> {
    self.active = false;
    self.snapshot = None;
    self.context = core::ptr::null_mut();
    self.settings_open = false;
    self.draft_dirty = false;
    let interface = host.query_interface(
      PRESENCE_STATE_NAMESPACE,
      PRESENCE_STATE_ABI_MAJOR,
      2, // ABI 1.2 baseline; 1.3 adds an optional verified logout marker.
      size_of::<AnFfxivPresenceStateV1Table>() as u32
    )?;
    let table: AnFfxivPresenceStateV1Table = unsafe { interface.read(0)? };
    let Some(snapshot) = table.snapshot else {
      return Err(Status(andromeda_abi::AN_STATUS_NOT_READY));
    };
    let capability = DataCapability::negotiate(host).map_err(|error| Status(error.status()))?;
    self.snapshot = Some(snapshot);
    self.context = interface.session_context();
    if self.worker.is_none() {
      self.worker = Some(WorkerHandle::start(capability));
    }
    self.active = true;
    if !self.command_registered {
      if let Ok(commands) = host.commands() {
        self.command_registered = commands.register_static("prp", &PRP_COMMAND).is_ok();
      }
    }
    Ok(())
  }
  fn frame(&mut self, ui: &mut UiFrame<'_>) -> SdkResult<()> {
    if COMMAND_OPEN_SETTINGS.swap(false, Ordering::AcqRel) {
      self.settings_open = !self.settings_open;
    }
    if let Some(worker) = &self.worker {
      if let Some(snapshot) = worker.ui.try_read() {
        self.view = snapshot.view;
        if !self.draft_dirty {
          self.draft = draft_from_config(&snapshot.config);
        }
      }
    }
    let before = self.draft.clone();
    if self.settings_open {
      match draw(ui, &mut self.draft, &self.view, &mut self.settings_open)? {
        UiAction::None => {}
        UiAction::Save => {
          if let Some(worker) = &self.worker {
            if worker
              .mailbox
              .request_control(ControlRequest::Save(config_from_draft(&self.draft)))
            {
              self.settings_open = false;
              self.draft_dirty = false;
            }
          }
        }
        UiAction::TogglePublishing => {
          if let Some(worker) = &self.worker {
            worker.mailbox.request_control(ControlRequest::TogglePublishing);
          }
        }
      }
    }
    self.draft_dirty |= self.draft != before;
    if !self.active {
      return Ok(());
    }
    let snapshot = self.snapshot.ok_or(Status(AN_STATUS_NOT_READY))?;
    let received_at = Instant::now();
    let Some(worker) = self.worker.as_ref() else {
      return Err(Status(andromeda_abi::AN_STATUS_NOT_READY));
    };
    let Some(ingress) = worker.mailbox.begin_ingress(received_at) else {
      return Ok(());
    };
    let mut value = AnFfxivPresenceStateV1::default();
    let status = unsafe { snapshot(self.context, &mut value, size_of::<AnFfxivPresenceStateV1>() as u32) };
    match status {
      AN_OK => {
        if !hold::valid_ready_observation(&value) {
          if worker.mailbox.upstream_policy.load(Ordering::Acquire) {
            return Ok(());
          }
          worker.mailbox.request_clear_with(ClearCause::FrameInvalid);
          return Err(Status(andromeda_abi::AN_STATUS_INVALID_ARGUMENT));
        }
        let clear_epoch = worker.mailbox.clear_epoch.load(Ordering::Acquire);
        let captured_at = unix_seconds().saturating_sub((value.sample_age_millis / 1000).min(i64::MAX as u64) as i64);
        if !worker.mailbox.try_state_with_ingress(
          OwnedState {
            value,
            received_at,
            captured_at,
            clear_epoch
          },
          ingress
        ) {
          if !worker.mailbox.upstream_policy.load(Ordering::Acquire) {
            worker.mailbox.request_clear_with(ClearCause::FrameInvalid);
          }
        }
        Ok(())
      }
      AN_STATUS_NOT_READY => {
        if worker.mailbox.upstream_policy.load(Ordering::Acquire) {
          if upstream::is_logged_out(&value) || hold::valid_absence_observation(&value) {
            let _ = worker.mailbox.try_state_with_ingress(
              OwnedState {
                value,
                received_at,
                captured_at: 0,
                clear_epoch: worker.mailbox.clear_epoch.load(Ordering::Acquire)
              },
              ingress
            );
          }
          return Ok(());
        }
        if hold::valid_absence_observation(&value) {
          let clear_epoch = worker.mailbox.clear_epoch.load(Ordering::Acquire);
          let accepted = worker.mailbox.try_absence_with_ingress(
            OwnedState {
              value,
              received_at,
              captured_at: 0,
              clear_epoch
            },
            ingress
          );
          if !accepted {
            worker.mailbox.request_clear_with(ClearCause::FrameInvalid);
          }
        } else {
          worker.mailbox.request_clear_with(ClearCause::FrameNotReady);
        }
        Ok(())
      }
      AN_STATUS_REVOKED => {
        self.active = false;
        worker.mailbox.request_clear_with(ClearCause::FrameRevoked);
        Ok(())
      }
      other => {
        if worker.mailbox.upstream_policy.load(Ordering::Acquire) {
          return Ok(());
        }
        self.active = false;
        worker.mailbox.request_clear_with(ClearCause::FrameInvalid);
        Err(Status(other))
      }
    }
  }
  fn stop(&mut self, _reason: u32) -> SdkResult<()> {
    self.active = false;
    if let Some(mut worker) = self.worker.take() {
      worker.stop();
    }
    self.snapshot = None;
    self.context = core::ptr::null_mut();
    Ok(())
  }
}
static PRP_COMMAND: fn(andromeda_sdk::CommandInvocation<'_>) -> SdkResult<()> = |invocation| {
  if invocation.token().eq_ignore_ascii_case("prp") {
    COMMAND_OPEN_SETTINGS.fetch_xor(true, Ordering::AcqRel);
  }
  Ok(())
};
#[cfg(test)]
fn worker_loop(
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  mut backend: Box<dyn WorkerBackend>,
  config_override: Option<PathBuf>
) {
  let path = config_override.or_else(config_path);
  let (mut config, mut writable, mut config_usable, mut status_text) = match path.as_deref() {
    Some(path) => match load(path) {
      LoadResult::Missing => {
        let config = PluginConfig::default();
        let writable = save(path, &config).is_ok();
        (
          config,
          writable,
          writable,
          if writable {
            "Default configuration created"
          } else {
            "Unable to create configuration"
          }
          .to_owned()
        )
      }
      LoadResult::Loaded(config) => (config, true, true, "Ready".to_owned()),
      LoadResult::Invalid(_) => (PluginConfig::default(), true, false, "Configuration invalid".to_owned()),
      LoadResult::FutureVersion(version) => (
        PluginConfig::default(),
        false,
        false,
        format!("Configuration version {version} is newer than this plugin")
      )
    },
    None => (
      PluginConfig::default(),
      false,
      false,
      "No platform configuration directory is available".to_owned()
    )
  };
  let mut config_stamp = path.as_deref().and_then(file_stamp);
  let mut reducer = PolicyReducer::new();
  let mut transport: Option<Box<dyn PresenceSink>> = None;
  let mut game_data: Option<Box<dyn MetadataProvider>> = None;
  let mut metadata_attempted = false;
  let mut metadata_status = "metadata not attempted".to_owned();
  let mut current_language: Option<u32> = None;
  let mut last_sequence = 0u64;
  let mut last_source: Option<SourceIdentity> = None;
  let mut last_input = Instant::now();
  let mut timestamp_anchor = silence::TimestampAnchor::default();
  let mut handled_clear_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
  let mut publish_gate = PublishGate::default();
  let mut clear_diagnostics = ClearDiagnostics::default();
  ui.update(config.clone(), view_status(&config, true, 0, &status_text));
  loop {
    if mailbox.stopped.load(Ordering::Acquire) {
      clear_and_stop(&mut transport, &mut publish_gate, &mut clear_diagnostics);
      return;
    }
    let changed_on_disk = path.as_deref().and_then(file_stamp) != config_stamp;
    if changed_on_disk {
      if let Some(path) = path.as_deref() {
        match load(path) {
          LoadResult::Loaded(new_config) => {
            let transport_changed = new_config.app_id != config.app_id;
            config = new_config;
            writable = true;
            config_usable = true;
            status_text = "Configuration reloaded".to_owned();
            if transport_changed {
              discard_transport(
                &mut transport,
                &mut publish_gate,
                ClearCause::ConfigReload,
                &mut clear_diagnostics
              );
            } else {
              clear_transport(
                &mut transport,
                &mut publish_gate,
                ClearCause::ConfigReload,
                &mut clear_diagnostics
              );
            }
          }
          LoadResult::Missing => {
            config = PluginConfig::default();
            writable = true;
            config_usable = false;
            status_text = "Configuration file was removed".to_owned();
          }
          LoadResult::Invalid(_) => {
            config = PluginConfig::default();
            writable = true;
            config_usable = false;
            status_text = "Configuration invalid".to_owned();
          }
          LoadResult::FutureVersion(version) => {
            config = PluginConfig::default();
            writable = false;
            config_usable = false;
            status_text = format!("Configuration version {version} is newer than this plugin")
          }
        }
      }
      reducer = PolicyReducer::new();
      game_data = None;
      metadata_attempted = false;
      metadata_status = "metadata not attempted".to_owned();
      current_language = None;
      if transport.is_some() {
        clear_transport(
          &mut transport,
          &mut publish_gate,
          ClearCause::ConfigReload,
          &mut clear_diagnostics
        );
      }
      last_input = Instant::now();
      config_stamp = path.as_deref().and_then(file_stamp);
    }
    if handled_clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
      handled_clear_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
      let cause = ClearCause::from_code(mailbox.clear_cause.load(Ordering::Acquire) as u8);
      if mailbox.take_revocation_clear(handled_clear_epoch) {
        mark_transport_revoked(&mut publish_gate, cause, &mut clear_diagnostics);
      } else {
        clear_transport(&mut transport, &mut publish_gate, cause, &mut clear_diagnostics);
      }
      mailbox.clear_pending.store(false, Ordering::Release);
      reducer = PolicyReducer::new();
      last_input = Instant::now();
      status_text = "Presence cleared".to_owned();
    }
    if let Some(control) = mailbox.take_control() {
      match control {
        ControlRequest::Save(new_config) => match new_config.validate() {
          Ok(()) if writable => {
            let transport_changed = new_config.app_id != config.app_id;
            let save_result = path.as_deref().map(|path| save(path, &new_config));
            if save_result.is_some_and(|result| result.is_ok()) {
              config = new_config;
              config_usable = true;
              config_stamp = path.as_deref().and_then(file_stamp);
              reducer = PolicyReducer::new();
              game_data = None;
              metadata_attempted = false;
              metadata_status = "metadata not attempted".to_owned();
              current_language = None;
              if transport_changed {
                discard_transport(
                  &mut transport,
                  &mut publish_gate,
                  ClearCause::ConfigReload,
                  &mut clear_diagnostics
                );
              } else {
                clear_transport(
                  &mut transport,
                  &mut publish_gate,
                  ClearCause::ConfigReload,
                  &mut clear_diagnostics
                );
              }
              status_text = "Configuration saved".to_owned();
            } else {
              status_text = "Configuration save failed".to_owned();
            }
          }
          Ok(()) => status_text = "Configuration is read-only".to_owned(),
          Err(_) => status_text = "Configuration invalid".to_owned()
        },
        ControlRequest::TogglePublishing if writable && config_usable => {
          config.policy.consent_granted = !config.policy.consent_granted;
          if let Some(path) = path.as_deref() {
            if save(path, &config).is_err() {
              status_text = "Publishing preference could not be saved".to_owned();
            } else {
              config_stamp = file_stamp(path);
              status_text = if config.policy.consent_granted {
                "Publishing enabled"
              } else {
                "Publishing disabled"
              }
              .to_owned();
            }
          }
          reducer = PolicyReducer::new();
          game_data = None;
          metadata_attempted = false;
          metadata_status = "metadata not attempted".to_owned();
          current_language = None;
          if !config.policy.consent_granted {
            clear_transport(
              &mut transport,
              &mut publish_gate,
              ClearCause::Consent,
              &mut clear_diagnostics
            );
          }
        }
        ControlRequest::TogglePublishing => status_text = "Configuration is read-only".to_owned()
      }
    }
    if let Some(queued) = mailbox.take_state() {
      let mut owned = queued.state;
      let input_elapsed_millis = owned.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64;
      clear_diagnostics.set_input(
        owned.value.sample_sequence,
        owned.value.sample_age_millis.saturating_add(input_elapsed_millis),
        publish_gate.hold_authorized()
      );
      #[cfg(test)]
      if owned.value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT {
        hold::pause_after_take();
      }
      if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
        let cause = ClearCause::from_code(mailbox.clear_cause.load(Ordering::Acquire) as u8);
        if mailbox.take_revocation_clear(owned.clear_epoch) {
          mark_transport_revoked(&mut publish_gate, cause, &mut clear_diagnostics);
        } else {
          clear_transport(&mut transport, &mut publish_gate, cause, &mut clear_diagnostics);
        }
        continue;
      }
      if queued.ingress.ingress.revision != mailbox.ingress_revision.load(Ordering::Acquire) {
        continue;
      }
      let pending = match silence::prepare_admission(
        &mut transport,
        &mut backend,
        &config,
        config_usable,
        queued.ingress,
        &mailbox
      ) {
        Ok(admission) => admission,
        Err(_) => {
          clear_transport(
            &mut transport,
            &mut publish_gate,
            ClearCause::PolicyClear,
            &mut clear_diagnostics
          );
          status_text = "policy clear: ingress admission failed".to_owned();
          continue;
        }
      };
      let source = SourceIdentity {
        owner_generation: owned.value.owner_generation,
        continuity_epoch: owned.value.continuity_epoch
      };
      timestamp_anchor.normalize(&mut owned, &source);
      if hold::published_source_changed(&publish_gate, &source) &&
        owned.value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT
      {
        clear_transport(
          &mut transport,
          &mut publish_gate,
          ClearCause::FrameInvalid,
          &mut clear_diagnostics
        );
        last_source = Some(source.clone());
        last_sequence = owned.value.sample_sequence;
        reducer = PolicyReducer::new();
        status_text = "snapshot invalid: absence source changed".to_owned();
        continue;
      }
      if last_source.as_ref().is_some_and(|previous| previous != &source) && publish_gate.published_source.is_some() {
        clear_transport(
          &mut transport,
          &mut publish_gate,
          ClearCause::FrameInvalid,
          &mut clear_diagnostics
        );
      }
      if last_source.as_ref() != Some(&source) {
        last_source = Some(source.clone());
        last_sequence = 0;
        reducer = PolicyReducer::new();
      }
      let max_age_millis = config.policy.snapshot_max_age_seconds.max(0).saturating_mul(1000) as u64;
      let admitted_revision = pending.is_some();
      if owned.value.sample_sequence == 0 ||
        owned.value.sample_sequence < last_sequence ||
        (!admitted_revision && owned.value.sample_sequence == last_sequence)
      {
        if owned.value.sample_age_millis > max_age_millis {
          clear_transport(
            &mut transport,
            &mut publish_gate,
            ClearCause::PolicyClear,
            &mut clear_diagnostics
          );
        }
      } else {
        if owned.value.sample_sequence > last_sequence {
          last_sequence = owned.value.sample_sequence;
        }
        if owned.value.sample_age_millis > max_age_millis {
          clear_transport(
            &mut transport,
            &mut publish_gate,
            ClearCause::PolicyClear,
            &mut clear_diagnostics
          );
        } else {
          if owned.value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT &&
            !hold::absence_age_valid(&config, &owned)
          {
            clear_transport(
              &mut transport,
              &mut publish_gate,
              ClearCause::PolicyClear,
              &mut clear_diagnostics
            );
            status_text = "policy clear: absence observation too old".to_owned();
            continue;
          }
          if owned.value.observation_kind == OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT {
            if !hold::valid_absence_observation(&owned.value) {
              clear_transport(
                &mut transport,
                &mut publish_gate,
                ClearCause::FrameInvalid,
                &mut clear_diagnostics
              );
              status_text = "snapshot invalid: absence discriminator".to_owned();
              continue;
            }
            last_input = owned.received_at;
            if queued.hold_epoch != mailbox.hold_epoch.load(Ordering::Acquire) {
              continue;
            }
            let status = hold::retain_existing_observation(
              &config,
              &owned,
              &mut transport,
              &mut publish_gate,
              &mut clear_diagnostics
            );
            status_text = status;
            continue;
          }
          if !hold::valid_ready_observation(&owned.value) {
            clear_transport(
              &mut transport,
              &mut publish_gate,
              ClearCause::FrameInvalid,
              &mut clear_diagnostics
            );
            status_text = "snapshot invalid: ready discriminator".to_owned();
            continue;
          }
          let language = parse_language(&config.language);
          if language != current_language {
            game_data = None;
            metadata_attempted = false;
            metadata_status = "metadata not attempted".to_owned();
            current_language = language;
          }
          let eligibility = snapshot_eligibility(&owned.value);
          if !config_usable {
            clear_transport(
              &mut transport,
              &mut publish_gate,
              ClearCause::ConfigReload,
              &mut clear_diagnostics
            );
            status_text = format!("{eligibility}; Configuration invalid; publication suppressed");
            thread::sleep(WORKER_TICK);
            continue;
          }
          if config.policy.consent_granted &&
            config.publishing_ready() &&
            game_data.is_none() &&
            !metadata_attempted &&
            language.is_some()
          {
            metadata_attempted = true;
            if let Some(language) = language {
              match backend.open_metadata(language) {
                Ok(metadata) => {
                  game_data = Some(metadata);
                  metadata_status = "metadata open: ready".to_owned();
                }
                Err(error) => {
                  if error.is_not_ready() {
                    metadata_attempted = false;
                  }
                  metadata_status = format!("metadata open failed: {}", error.label());
                }
              }
            }
          } else if config.policy.consent_granted && config.publishing_ready() && language.is_none() {
            metadata_status = "metadata language unsupported".to_owned();
          } else if game_data.is_some() {
            metadata_status = "metadata open: ready".to_owned();
          }
          let Some(metadata) = game_data.as_deref_mut() else {
            clear_transport(
              &mut transport,
              &mut publish_gate,
              ClearCause::MetadataUnavailable,
              &mut clear_diagnostics
            );
            status_text = format!("{eligibility}; {metadata_status}; metadata unavailable");
            thread::sleep(WORKER_TICK);
            continue;
          };
          let mapped = match map_state(&owned.value, Some(metadata), owned.captured_at) {
            Ok(mapped) => mapped,
            Err(error) => {
              if matches!(
                error.class,
                MetadataErrorClass::NotReady | MetadataErrorClass::Stale | MetadataErrorClass::Revoked
              ) {
                game_data = None;
                metadata_attempted = false;
              }
              let config_stamp_unchanged = match (path.as_deref(), config_stamp) {
                (Some(path), Some(accepted)) => file_stamp(path) == Some(accepted),
                _ => false
              };
              if error.is_typed_territory_row_missing() &&
                hold::can_defer_territory_missing_row(
                  &config,
                  config_usable,
                  &owned,
                  queued.hold_epoch,
                  &mailbox,
                  &source,
                  &publish_gate,
                  transport.as_deref(),
                  transport.as_deref().and_then(PresenceSink::current_hold_reason),
                  config_stamp_unchanged
                )
              {
                clear_diagnostics.record_held_territory_missing_row_deferred();
                status_text = format!("{eligibility}; {metadata_status}; held territory missing-row deferred");
                continue;
              }
              status_text = format!(
                "{eligibility}; {metadata_status}; metadata lookup failed: {}",
                error.class.label()
              );
              clear_diagnostics.set_metadata(error);
              clear_transport(
                &mut transport,
                &mut publish_gate,
                ClearCause::MetadataError,
                &mut clear_diagnostics
              );
              let display_status =
                worker_display_status(&status_text, transport.as_deref(), &publish_gate, &clear_diagnostics);
              ui.update(
                config.clone(),
                view_status(&config, true, last_sequence, &display_status)
              );
              thread::sleep(WORKER_TICK);
              continue;
            }
          };
          let elapsed_millis = owned.received_at.elapsed().as_millis().min(u64::MAX as u128) as u64;
          let too_old = owned.value.sample_age_millis.saturating_add(elapsed_millis) > max_age_millis;
          let config_changed_during_lookup = match (path.as_deref(), config_stamp) {
            (Some(path), Some(accepted)) => file_stamp(path) != Some(accepted),
            _ => true
          };
          if mailbox.stopped.load(Ordering::Acquire) ||
            owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) ||
            too_old ||
            config_changed_during_lookup
          {
            let cause = if mailbox.stopped.load(Ordering::Acquire) {
              ClearCause::Stop
            } else if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
              ClearCause::from_code(mailbox.clear_cause.load(Ordering::Acquire) as u8)
            } else if too_old {
              ClearCause::PolicyClear
            } else {
              ClearCause::ConfigReload
            };
            if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) &&
              mailbox.take_revocation_clear(mailbox.clear_epoch.load(Ordering::Acquire))
            {
              mark_transport_revoked(&mut publish_gate, cause, &mut clear_diagnostics);
            } else {
              clear_transport(&mut transport, &mut publish_gate, cause, &mut clear_diagnostics);
            }
            if too_old {
              status_text = format!("{eligibility}; {metadata_status}; metadata lookup stale");
            } else if config_changed_during_lookup {
              status_text = format!("{eligibility}; configuration changed during metadata lookup");
            }
            continue;
          }
          if mailbox.absence_handoff.load(Ordering::Acquire) ||
            queued.ingress.ingress.revision != mailbox.ingress_revision.load(Ordering::Acquire) ||
            queued.hold_epoch != mailbox.hold_epoch.load(Ordering::Acquire)
          {
            status_text = format!("{eligibility}; publication fenced by absence hold");
            continue;
          }
          last_input = owned.received_at;
          let admission = pending.as_ref().map(|pending| pending.ticket);
          let candidate = pending
            .as_ref()
            .and_then(|pending| silence::candidate(&owned, &config, pending.ingress));
          if let Some(candidate) = candidate {
            let Some(transport_sink) = transport.as_deref_mut() else {
              clear_transport(
                &mut transport,
                &mut publish_gate,
                ClearCause::PolicyClear,
                &mut clear_diagnostics
              );
              continue;
            };
            match transport_sink.record_silence_ingress(candidate.ingress) {
              Ok(status) if enqueue_accepted(status) => {}
              _ => {
                clear_transport(
                  &mut transport,
                  &mut publish_gate,
                  ClearCause::PolicyClear,
                  &mut clear_diagnostics
                );
                continue;
              }
            }
          }
          let publication_count_before = publish_gate.publication_count;
          let policy_status = publish_policy(
            &config,
            &mut reducer,
            &mapped.snapshot,
            unix_seconds(),
            &mailbox,
            owned.clear_epoch,
            &mut transport,
            &mut backend,
            &mut publish_gate,
            admission,
            candidate,
            &mut clear_diagnostics
          );
          if publish_gate.publication_count != publication_count_before {
            publish_gate.published_source = Some(source.clone());
          }
          status_text = format!("{eligibility}; {metadata_status}; {policy_status}");
        }
      }
    }
    if !publish_gate.hold_authorized() &&
      !silence::transport_owns_lease(&publish_gate, transport.as_deref()) &&
      last_input.elapsed() > TRANSPORT_LEASE
    {
      clear_transport(
        &mut transport,
        &mut publish_gate,
        ClearCause::InputLease,
        &mut clear_diagnostics
      );
    }
    let display_status = worker_display_status(&status_text, transport.as_deref(), &publish_gate, &clear_diagnostics);
    ui.update(
      config.clone(),
      view_status(&config, true, last_sequence, &display_status)
    );
    thread::sleep(WORKER_TICK);
  }
}
fn publish_policy(
  config: &PluginConfig,
  reducer: &mut PolicyReducer,
  snapshot: &PresenceSnapshot,
  now: i64,
  mailbox: &Mailbox,
  expected_clear_epoch: u64,
  transport: &mut Option<Box<dyn PresenceSink>>,
  backend: &mut Box<dyn WorkerBackend>,
  publish_gate: &mut PublishGate,
  admission: Option<InputAdmissionTicket>,
  candidate: Option<SilencePermissionCandidate>,
  clear_diagnostics: &mut ClearDiagnostics
) -> String {
  if !config.policy.consent_granted || !config.publishing_ready() {
    let transport_was_constructed = transport.is_some();
    let cause = if config.policy.consent_granted {
      ClearCause::PolicyError
    } else {
      ClearCause::Consent
    };
    let clear_status = clear_transport_result(transport, publish_gate, cause, clear_diagnostics);
    let clear_diagnostic = clear_status.map_or_else(
      || {
        format!(
          "transport clear: {}; last attempted sequence: none",
          if transport_was_constructed {
            "already-cleared"
          } else {
            "not-constructed"
          }
        )
      },
      |clear| enqueue_diagnostic("transport clear", clear, None)
    );
    return format!(
      "policy clear: {}; {}",
      if config.policy.consent_granted {
        "invalid-configuration"
      } else {
        "consent-required"
      },
      clear_diagnostic
    );
  }
  if transport.is_none() {
    if mailbox.stopped.load(Ordering::Acquire) {
      return "policy clear: stop requested before transport construction".to_owned();
    }
    let mut transport_config = TransportConfig::new(config.app_id.clone());
    transport_config.freshness_lease = TRANSPORT_LEASE;
    transport_config.max_payload_bytes = 16 * 1024;
    match backend.open_transport(transport_config) {
      Ok(new_transport) => *transport = Some(new_transport),
      Err(error) => {
        return format!(
          "policy activity; transport construction failed: {}; last attempted sequence: none",
          error.label()
        );
      }
    }
  }
  let Some(transport) = transport.as_mut() else {
    return "policy activity; transport construction failed: unavailable; last attempted sequence: none".to_owned();
  };
  let Some(revocation_handle) = transport.revocation_handle() else {
    return publish_policy_to_sink_with_admission(
      config,
      reducer,
      snapshot,
      now,
      transport.as_mut(),
      publish_gate,
      admission,
      candidate,
      clear_diagnostics
    );
  };
  if !mailbox.publish_revocation_handle(revocation_handle, expected_clear_epoch) {
    let clear = clear_sink_result(transport.as_mut(), publish_gate, ClearCause::Stop, clear_diagnostics);
    return format!("policy clear: stop requested; {}", clear_diagnostic(clear));
  }
  if mailbox.stopped.load(Ordering::Acquire) {
    let clear = clear_sink_result(transport.as_mut(), publish_gate, ClearCause::Stop, clear_diagnostics);
    return format!("policy clear: stop requested; {}", clear_diagnostic(clear));
  }
  publish_policy_to_sink_with_admission(
    config,
    reducer,
    snapshot,
    now,
    transport.as_mut(),
    publish_gate,
    admission,
    candidate,
    clear_diagnostics
  )
}
trait PresenceSink: Send {
  fn admit_presence_update(&mut self) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    Err(TransportFailure::Lifecycle)
  }
  fn supports_silence_admission(&self) -> bool {
    false
  }
  fn heartbeat(&mut self, sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    None
  }
  fn current_publication_receipt(&self) -> Option<PublicationReceipt> {
    None
  }
  fn current_hold_reason(&self) -> Option<andromeda_richpresence_transport::HoldReason> {
    None
  }
  fn record_silence_ingress(
    &mut self,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let _ = ingress;
    Err(TransportFailure::Lifecycle)
  }
  fn admit_input(&mut self, ingress: SilenceIngress) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    let _ = ingress;
    Err(TransportFailure::Lifecycle)
  }
  fn publish_with_admission_and_silence(
    &mut self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let _ = (ticket, sample, candidate);
    Err(TransportFailure::Lifecycle)
  }
  fn refresh_silence_permission(
    &mut self,
    generation: ActivityGeneration,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let _ = (generation, ingress);
    Err(TransportFailure::Lifecycle)
  }
  fn revocation_handle(&self) -> Option<RevocationHandle> {
    None
  }
  fn retain_existing(
    &mut self,
    observation: RetainExistingObservation
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let _ = observation;
    Err(TransportFailure::Lifecycle)
  }
  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    None
  }
  fn stop(&mut self) {}
}
struct OwnedIpcSink {
  transport: DiscordIpc
}
impl PresenceSink for OwnedIpcSink {
  fn admit_presence_update(&mut self) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    self
      .transport
      .admit_presence_update()
      .map_err(|error| classify_transport_error(&error))
  }
  fn supports_silence_admission(&self) -> bool {
    true
  }
  fn heartbeat(&mut self, sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .heartbeat(SOURCE, sequence)
      .map_err(|error| classify_transport_error(&error))
  }
  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .publish(sample)
      .map_err(|error| classify_transport_error(&error))
  }
  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self.transport.clear().map_err(|error| classify_transport_error(&error))
  }
  fn current_activity_generation(&self) -> Option<ActivityGeneration> {
    self.transport.current_activity_generation()
  }
  fn current_publication_receipt(&self) -> Option<PublicationReceipt> {
    self.transport.current_publication_receipt()
  }
  fn current_hold_reason(&self) -> Option<andromeda_richpresence_transport::HoldReason> {
    self.transport.current_hold_reason()
  }
  fn record_silence_ingress(
    &mut self,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .record_silence_ingress(ingress)
      .map_err(|error| classify_transport_error(&error))
  }
  fn admit_input(&mut self, ingress: SilenceIngress) -> core::result::Result<InputAdmissionTicket, TransportFailure> {
    self
      .transport
      .admit_input(ingress)
      .map_err(|error| classify_transport_error(&error))
  }
  fn publish_with_admission_and_silence(
    &mut self,
    ticket: InputAdmissionTicket,
    sample: PresenceSample,
    candidate: Option<SilencePermissionCandidate>
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .publish_with_admission_and_silence(ticket, sample, candidate)
      .map_err(|error| classify_transport_error(&error))
  }
  fn refresh_silence_permission(
    &mut self,
    generation: ActivityGeneration,
    ingress: SilenceIngress
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .refresh_silence_permission(generation, ingress)
      .map_err(|error| classify_transport_error(&error))
  }
  fn revocation_handle(&self) -> Option<RevocationHandle> {
    Some(self.transport.revocation_handle())
  }
  fn retain_existing(
    &mut self,
    observation: RetainExistingObservation
  ) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self
      .transport
      .retain_existing(observation)
      .map_err(|error| classify_transport_error(&error))
  }
  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    Some(self.transport.status_snapshot())
  }
  fn stop(&mut self) {
    let _ = self.transport.stop();
  }
}
#[derive(Clone)]
struct PublishGate {
  publication_receipt: Option<PublicationReceipt>,
  last_activity: Option<andromeda_richpresence_transport::Activity>,
  published_config: Option<PluginConfig>,
  published_source: Option<SourceIdentity>,
  held_generation: Option<ActivityGeneration>,
  last_sent: Option<Instant>,
  last_attempted_sequence: Option<u64>,
  publication_count: u64,
  clear_requested: bool
}
impl Default for PublishGate {
  fn default() -> Self {
    Self {
      publication_receipt: None,
      last_activity: None,
      published_config: None,
      published_source: None,
      held_generation: None,
      last_sent: None,
      last_attempted_sequence: None,
      publication_count: 0,
      clear_requested: true
    }
  }
}
impl PublishGate {
  fn mark_cleared(&mut self) {
    self.publication_receipt = None;
    self.last_activity = None;
    self.published_config = None;
    self.published_source = None;
    self.held_generation = None;
    self.last_sent = None;
    self.last_attempted_sequence = None;
    self.clear_requested = true;
  }
  fn should_send(&self, activity: &andromeda_richpresence_transport::Activity, now: Instant) -> bool {
    self.held_generation.is_some() ||
      self.last_activity.as_ref() != Some(activity) ||
      self
        .last_sent
        .is_none_or(|sent| now.duration_since(sent) >= Duration::from_secs(1))
  }
  fn record(&mut self, activity: andromeda_richpresence_transport::Activity, now: Instant, config: &PluginConfig) {
    self.last_activity = Some(activity);
    self.published_config = Some(config.clone());
    self.held_generation = None;
    self.last_sent = Some(now);
    self.clear_requested = false;
    self.publication_count = self.publication_count.saturating_add(1);
  }
  fn attempted(&mut self, sequence: u64) {
    self.last_attempted_sequence = Some(sequence);
    self.clear_requested = false;
  }
  fn authorize_hold(&mut self, generation: ActivityGeneration) {
    self.held_generation = Some(generation);
  }
  fn hold_authorized(&self) -> bool {
    self.held_generation.is_some()
  }
}
fn publish_policy_to_sink_with_admission<S: PresenceSink + ?Sized>(
  config: &PluginConfig,
  reducer: &mut PolicyReducer,
  snapshot: &PresenceSnapshot,
  now: i64,
  sink: &mut S,
  publish_gate: &mut PublishGate,
  admission: Option<InputAdmissionTicket>,
  candidate: Option<SilencePermissionCandidate>,
  clear_diagnostics: &mut ClearDiagnostics
) -> String {
  if !config.policy.consent_granted || !config.publishing_ready() {
    let cause = if config.policy.consent_granted {
      ClearCause::PolicyError
    } else {
      ClearCause::Consent
    };
    let clear = clear_sink_result(sink, publish_gate, cause, clear_diagnostics);
    return format!(
      "policy clear: {}; {}",
      if config.policy.consent_granted {
        "invalid-configuration"
      } else {
        "consent-required"
      },
      clear_diagnostic(clear)
    );
  }
  let policy_config = policy_with_optional_fields_omitted(config, snapshot);
  match reducer.reduce(&policy_config, snapshot, now) {
    Policy::Activity(mut activity) => {
      if let Some(assets) = activity.assets.as_mut() {
        if let Some(large_image) = &config.assets.large_image {
          assets.large_image = Some(large_image.clone());
        }
        if let Some(small_image) = &config.assets.small_image {
          assets.small_image = Some(small_image.clone());
        }
      }
      let now_instant = Instant::now();
      if publish_gate.should_send(&activity, now_instant) &&
        (admission.is_none() || publish_gate.last_attempted_sequence != Some(snapshot.sequence))
      {
        publish_gate.attempted(snapshot.sequence);
        let heartbeat = match sink.heartbeat(snapshot.sequence) {
          Ok(status) => status,
          Err(error) => {
            let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
            return format!(
              "policy activity; transport heartbeat failed: {}; {}; last attempted sequence: {}",
              error.label(),
              clear_diagnostic(clear),
              snapshot.sequence
            );
          }
        };
        if !enqueue_accepted(heartbeat) {
          let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
          return format!(
            "policy activity; transport heartbeat: {}; {}; last attempted sequence: {}",
            enqueue_label(heartbeat),
            clear_diagnostic(clear),
            snapshot.sequence
          );
        }
        let sample = PresenceSample::new(SOURCE, snapshot.sequence, activity.clone());
        let publish_result = match admission {
          Some(ticket) => sink.publish_with_admission_and_silence(ticket, sample, candidate),
          None => sink.publish(sample)
        };
        let published = match publish_result {
          Ok(status) => status,
          Err(error) => {
            let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
            return format!(
              "policy activity; transport publish failed: {}; {}; last attempted sequence: {}",
              error.label(),
              clear_diagnostic(clear),
              snapshot.sequence
            );
          }
        };
        if !enqueue_accepted(published) {
          let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
          return format!(
            "policy activity; transport publish: {}; {}; last attempted sequence: {}",
            enqueue_label(published),
            clear_diagnostic(clear),
            snapshot.sequence
          );
        }
        publish_gate.record(activity, now_instant, config);
        publish_gate.publication_receipt = sink.current_publication_receipt();
        return format!(
          "policy activity; transport heartbeat: {}; publish: {}; last attempted sequence: {}",
          enqueue_label(heartbeat),
          enqueue_label(published),
          snapshot.sequence
        );
      }
      if let (Some(generation), Some(candidate)) = (sink.current_activity_generation(), candidate) {
        let refreshed = sink.refresh_silence_permission(generation, candidate.ingress);
        if !matches!(refreshed, Ok(status) if enqueue_accepted(status)) {
          let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
          return format!(
            "policy clear: silence permission refresh {}; {}",
            enqueue_diagnostic("refresh", refreshed, Some(snapshot.sequence)),
            clear_diagnostic(clear)
          );
        }
        return format!(
          "policy activity; transport keepalive: silence permission refreshed; last attempted sequence: {}",
          publish_gate
            .last_attempted_sequence
            .map_or_else(|| "none".to_owned(), |sequence| sequence.to_string())
        );
      }
      return format!(
        "policy activity; transport keepalive: unchanged; last attempted sequence: {}",
        publish_gate
          .last_attempted_sequence
          .map_or_else(|| "none".to_owned(), |sequence| sequence.to_string())
      );
    }
    Policy::Clear(reason) => {
      let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyClear, clear_diagnostics);
      format!(
        "policy clear: {}; {}",
        clear_reason_label(&reason),
        clear_diagnostic(clear)
      )
    }
    Policy::Error(error) => {
      let clear = clear_sink_result(sink, publish_gate, ClearCause::PolicyError, clear_diagnostics);
      format!(
        "policy error: {}; {}",
        policy_error_label(&error),
        clear_diagnostic(clear)
      )
    }
  }
}
fn enqueue_accepted(status: EnqueueStatus) -> bool {
  matches!(status, EnqueueStatus::Queued | EnqueueStatus::Replaced)
}
fn enqueue_label(status: EnqueueStatus) -> &'static str {
  match status {
    EnqueueStatus::Queued => "queued",
    EnqueueStatus::Replaced => "replaced",
    EnqueueStatus::Busy => "busy",
    EnqueueStatus::Stale => "stale",
    EnqueueStatus::Stopped => "stopped"
  }
}
fn enqueue_diagnostic(
  prefix: &str,
  result: core::result::Result<EnqueueStatus, TransportFailure>,
  sequence: Option<u64>
) -> String {
  let suffix = sequence.map_or_else(|| "none".to_owned(), |value| value.to_string());
  match result {
    Ok(status) => format!("{prefix}: {}; last attempted sequence: {suffix}", enqueue_label(status)),
    Err(error) => format!("{prefix} failed: {}; last attempted sequence: {suffix}", error.label())
  }
}
fn transport_snapshot_diagnostic(snapshot: TransportSnapshot, last_attempted_sequence: Option<u64>) -> String {
  let stage = match snapshot.stage {
    TransportStage::Connecting => "connecting".to_owned(),
    TransportStage::Ready => "ready".to_owned(),
    TransportStage::CommandAck => "command-ack".to_owned(),
    TransportStage::ReconnectFailure { stage } => format!("reconnect-failure-{}", transport_failure_label(stage)),
    TransportStage::Stopped => "stopped".to_owned()
  };
  let heartbeat = snapshot.last_heartbeat.map_or("none", enqueue_label);
  let publish = snapshot.last_publish.map_or("none", enqueue_label);
  let ack_sequence = snapshot
    .last_ack_sequence
    .map_or_else(|| "none".to_owned(), |value| value.to_string());
  let attempted_sequence = last_attempted_sequence.map_or_else(|| "none".to_owned(), |value| value.to_string());
  format!(
    "transport stage: {stage}; counters: current transport instance; heartbeat enqueue: {heartbeat}; publish enqueue: {publish}; ack evidence count: {}; clear ACK count: {}; lease expiry count: {}; prior activity ACK sequence: {ack_sequence}; current last attempted sequence: {attempted_sequence}; clear delivery not inferred",
    snapshot.ack_count, snapshot.clear_ack_count, snapshot.lease_expiry_count
  )
}
fn worker_display_status(
  status_text: &str,
  transport: Option<&dyn PresenceSink>,
  publish_gate: &PublishGate,
  clear_diagnostics: &ClearDiagnostics
) -> String {
  let plugin_diagnostic = clear_diagnostics.status();
  transport.and_then(PresenceSink::status_snapshot).map_or_else(
    || format!("{status_text}; {plugin_diagnostic}"),
    |snapshot| {
      format!(
        "{status_text}; {plugin_diagnostic}; {}",
        transport_snapshot_diagnostic(snapshot, publish_gate.last_attempted_sequence)
      )
    }
  )
}
fn transport_failure_label(stage: TransportFailureStage) -> &'static str {
  match stage {
    TransportFailureStage::Connect => "connect",
    TransportFailureStage::Handshake => "handshake",
    TransportFailureStage::Send => "send"
  }
}
fn clear_reason_label(reason: &ClearReason) -> &'static str {
  match reason {
    ClearReason::ConsentRequired => "consent-required",
    ClearReason::NotReady => "not-ready",
    ClearReason::StaleSnapshot => "stale-snapshot",
    ClearReason::UnknownSnapshot => "unknown-snapshot",
    ClearReason::HiddenAfk => "hidden-afk",
    ClearReason::HiddenCutscene => "hidden-cutscene",
    ClearReason::InvalidConfiguration => "invalid-configuration"
  }
}
fn policy_error_label(error: &PolicyError) -> &'static str {
  match error {
    PolicyError::InvalidConfiguration => "invalid-configuration",
    PolicyError::Template(_) => "template",
    PolicyError::FieldLimitExceeded { .. } => "field-limit"
  }
}
fn policy_with_optional_fields_omitted(
  config: &PluginConfig,
  snapshot: &PresenceSnapshot
) -> andromeda_richpresence_core::Config {
  let mut policy = config.policy.clone();
  // Partial native families can publish character/location/job without world
  // or housing identity. Omit only unavailable display tags; keep the copied
  // observations unknown and retain the distinct in-duty FC-cache policy.
  for (tag, unavailable) in [
    ("ward", matches!(snapshot.player.ward, Field::Unknown(_))),
    ("instance", matches!(snapshot.player.instance, Field::Unknown(_))),
    ("world", matches!(snapshot.player.current_world, Field::Unknown(_))),
    ("homeworld", matches!(snapshot.player.home_world, Field::Unknown(_))),
    ("dc", matches!(snapshot.player.data_center, Field::Unknown(_))),
    (
      "fc",
      matches!(snapshot.player.fc_tag, Field::Unknown(UnknownReason::Unavailable))
    )
  ] {
    if !unavailable {
      continue;
    }
    for template in [
      &mut policy.detail_template,
      &mut policy.state_template,
      &mut policy.small_image_text_template,
      &mut policy.large_image_text_template
    ] {
      omit_template_tag(template, tag);
    }
  }
  policy
}
fn omit_template_tag(template: &mut String, tag: &str) {
  let lower = format!("{{{tag}}}");
  let mut chars = tag.chars();
  let title = chars
    .next()
    .map(|first| format!("{{{}{}}}", first.to_ascii_uppercase(), chars.collect::<String>()))
    .unwrap_or_default();
  let upper = format!("{{{}}}", tag.to_ascii_uppercase());
  *template = template.replace(&lower, "").replace(&title, "").replace(&upper, "");
}
fn draft_from_config(config: &PluginConfig) -> SettingsDraft {
  SettingsDraft {
    app_id: config.app_id.clone(),
    large_image: config.assets.large_image.clone().unwrap_or_default(),
    small_image: config.assets.small_image.clone().unwrap_or_default(),
    language: config.language.clone(),
    policy: config.policy.clone()
  }
}
fn config_from_draft(draft: &SettingsDraft) -> PluginConfig {
  PluginConfig {
    version: 1,
    app_id: draft.app_id.trim().to_owned(),
    assets: AssetConfig {
      large_image: (!draft.large_image.trim().is_empty()).then(|| draft.large_image.trim().to_owned()),
      small_image: (!draft.small_image.trim().is_empty()).then(|| draft.small_image.trim().to_owned())
    },
    game_path: String::new(),
    language: draft.language.trim().to_owned(),
    policy: draft.policy.clone()
  }
}
fn clear_transport(
  transport: &mut Option<Box<dyn PresenceSink>>,
  publish_gate: &mut PublishGate,
  cause: ClearCause,
  clear_diagnostics: &mut ClearDiagnostics
) {
  if !publish_gate.clear_requested {
    if let Some(transport) = transport.as_mut() {
      let _ = transport.clear();
    }
    clear_diagnostics.record(cause);
  }
  publish_gate.mark_cleared();
}
fn mark_transport_revoked(publish_gate: &mut PublishGate, cause: ClearCause, clear_diagnostics: &mut ClearDiagnostics) {
  if !publish_gate.clear_requested {
    clear_diagnostics.record(cause);
  }
  publish_gate.mark_cleared();
}
fn clear_transport_result(
  transport: &mut Option<Box<dyn PresenceSink>>,
  publish_gate: &mut PublishGate,
  cause: ClearCause,
  clear_diagnostics: &mut ClearDiagnostics
) -> Option<core::result::Result<EnqueueStatus, TransportFailure>> {
  if publish_gate.clear_requested {
    publish_gate.mark_cleared();
    None
  } else {
    let result = transport.as_mut().map(|sink| sink.clear());
    clear_diagnostics.record(cause);
    publish_gate.mark_cleared();
    result
  }
}
fn clear_sink_result<S: PresenceSink + ?Sized>(
  sink: &mut S,
  publish_gate: &mut PublishGate,
  cause: ClearCause,
  clear_diagnostics: &mut ClearDiagnostics
) -> Option<core::result::Result<EnqueueStatus, TransportFailure>> {
  if publish_gate.clear_requested {
    publish_gate.mark_cleared();
    None
  } else {
    let result = sink.clear();
    clear_diagnostics.record(cause);
    publish_gate.mark_cleared();
    Some(result)
  }
}
fn clear_diagnostic(clear: Option<core::result::Result<EnqueueStatus, TransportFailure>>) -> String {
  clear.map_or_else(
    || "transport clear: already-cleared; last attempted sequence: none".to_owned(),
    |result| enqueue_diagnostic("transport clear", result, None)
  )
}
fn discard_transport(
  transport: &mut Option<Box<dyn PresenceSink>>,
  publish_gate: &mut PublishGate,
  cause: ClearCause,
  clear_diagnostics: &mut ClearDiagnostics
) {
  if !publish_gate.clear_requested {
    clear_diagnostics.record(cause);
  }
  if let Some(mut transport) = transport.take() {
    transport.stop();
  }
  publish_gate.mark_cleared();
}
fn clear_and_stop(
  transport: &mut Option<Box<dyn PresenceSink>>,
  publish_gate: &mut PublishGate,
  clear_diagnostics: &mut ClearDiagnostics
) {
  clear_transport(transport, publish_gate, ClearCause::Stop, clear_diagnostics);
  if let Some(mut transport) = transport.take() {
    transport.stop();
  }
}
fn file_stamp(path: &std::path::Path) -> Option<std::time::SystemTime> {
  std::fs::metadata(path)
    .ok()
    .and_then(|metadata| metadata.modified().ok())
}
fn unix_seconds() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |duration| duration.as_secs() as i64)
}
fn view_status(config: &PluginConfig, running: bool, last_sequence: u64, status: &str) -> ViewStatus {
  let validity = if status.contains("Configuration invalid") ||
    status.contains("Configuration version") ||
    config.validate().is_err()
  {
    "config invalid"
  } else {
    "config valid"
  };
  let consent = if config.policy.consent_granted {
    "consent enabled"
  } else {
    "consent disabled"
  };
  let readiness = if config.publishing_ready() {
    "publishing ready"
  } else {
    "publishing not ready"
  };
  ViewStatus {
    running,
    publishing: config.policy.consent_granted,
    last_sequence,
    status: format!("{status}; {validity}; {consent}; {readiness}")
  }
}
trait MetadataProvider: Send {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError>;
  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError>;
  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError>;
  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError>;
}
impl MetadataProvider for DataClient {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    DataClient::world(self, id)
  }
  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    DataClient::territory(self, id)
  }
  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    DataClient::class_job(self, id)
  }
  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    DataClient::online_status(self, id)
  }
}
export_plugin!(RichPresencePlugin);
