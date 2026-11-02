//! FFXIV Rich Presence plugin.
//!
//! The render callback does exactly one native operation: copy the fixed-size
//! ABI 1.1 snapshot into an owned mailbox.  Configuration, Excel reads, policy,
//! Discord IPC, and all filesystem work live on the detached worker.

mod config;
#[cfg(test)]
mod tests;
pub mod ui;

use andromeda_abi::{AN_OK, AN_STATUS_NOT_READY, AN_STATUS_REVOKED};
use andromeda_ffxiv_api::native::client::game::Conditions;
use andromeda_ffxiv_api::presence_state::{
  AnFfxivPresenceStateSnapshotFn, AnFfxivPresenceStateV1, AnFfxivPresenceStateV1Table, FLAG_CHARACTER_CONTINUITY,
  FLAG_STATE_KNOWN, KNOWN_CHARACTER_NAME, KNOWN_CONDITIONS, KNOWN_CONTENT_ID, KNOWN_CURRENT_WORLD,
  KNOWN_FREE_COMPANY_TAG, KNOWN_HOME_WORLD, KNOWN_HOUSING_WARD, KNOWN_JOB, KNOWN_LEVEL, KNOWN_LOADING, KNOWN_ONLINE,
  KNOWN_ONLINE_STATUS_ID, KNOWN_PARTY_COUNT, KNOWN_PUBLIC_INSTANCE, KNOWN_TERRITORY, LOADING_LOADED, ONLINE_ONLINE,
  PRESENCE_STATE_ABI_MAJOR, PRESENCE_STATE_ABI_MINOR, PRESENCE_STATE_NAMESPACE
};
use andromeda_richpresence_core::{
  ClearReason, Continuity, Field, PlayerSnapshot, Policy, PolicyError, PolicyReducer, PresenceSnapshot, SessionMode,
  StatusSnapshot, UnknownReason
};
use andromeda_richpresence_game_data::{GameData, GameDataError};
use andromeda_richpresence_transport::{
  DiscordIpc, EnqueueStatus, PresenceSample, TransportConfig, TransportError, TransportFailureStage, TransportSnapshot,
  TransportStage
};
use andromeda_sdk::{Host, Plugin, Result as SdkResult, Status, UiFrame, export_plugin};
use config::{AssetConfig, LoadResult, PluginConfig, config_path, load, parse_language, save};
use core::ffi::c_void;
use core::mem::size_of;
use physis::Language;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use ui::{SettingsDraft, UiAction, ViewStatus, draw};

const SOURCE: &str = "andromeda-richpresence";
const WORKER_TICK: Duration = Duration::from_millis(25);
const TRANSPORT_LEASE: Duration = Duration::from_secs(2);

static COMMAND_OPEN_SETTINGS: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct OwnedState {
  value: AnFfxivPresenceStateV1,
  received_at: Instant,
  captured_at: i64,
  clear_epoch: u64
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
  state: Mutex<Option<OwnedState>>,
  control: Mutex<VecDeque<ControlRequest>>,
  clear_epoch: AtomicU64,
  stopped: AtomicBool
}

impl Mailbox {
  fn new() -> Self {
    Self {
      state: Mutex::new(None),
      control: Mutex::new(VecDeque::new()),
      clear_epoch: AtomicU64::new(0),
      stopped: AtomicBool::new(false)
    }
  }

  /// The callback never waits for the worker. A busy lock is itself a valid
  /// coalescing outcome; the transport lease still expires old state.
  fn current_epoch(&self) -> u64 {
    self.clear_epoch.load(Ordering::Acquire)
  }

  fn try_state(&self, state: OwnedState) {
    if self.stopped.load(Ordering::Acquire) {
      return;
    }
    if let Ok(mut slot) = self.state.try_lock() {
      *slot = Some(state);
    }
  }

  fn request_clear(&self) {
    self.clear_epoch.fetch_add(1, Ordering::AcqRel);
  }

  fn request_control(&self, request: ControlRequest) {
    if let Ok(mut slot) = self.control.try_lock() {
      slot.push_back(request);
    }
  }

  fn take_state(&self) -> Option<OwnedState> {
    self.state.try_lock().ok().and_then(|mut slot| slot.take())
  }

  fn take_control(&self) -> Option<ControlRequest> {
    self.control.try_lock().ok().and_then(|mut slot| slot.pop_front())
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
  fn start() -> Self {
    let mailbox = Arc::new(Mailbox::new());
    let ui = Arc::new(UiSync::new(PluginConfig::default()));
    let worker_mailbox = Arc::clone(&mailbox);
    let worker_ui = Arc::clone(&ui);
    #[cfg(test)]
    let (backend, config_override): (Box<dyn WorkerBackend>, Option<PathBuf>) = test_worker_setup()
      .map(|setup| (setup.backend, Some(setup.config_path)))
      .unwrap_or_else(|| (Box::new(ProductionBackend), None));
    #[cfg(not(test))]
    let (backend, config_override): (Box<dyn WorkerBackend>, Option<PathBuf>) = (Box::new(ProductionBackend), None);
    let thread = thread::Builder::new()
      .name("andromeda-richpresence".to_owned())
      .spawn(move || worker_loop(worker_mailbox, worker_ui, backend, config_override))
      .ok();
    Self { mailbox, ui, thread }
  }

  fn stop(&mut self) {
    self.mailbox.stopped.store(true, Ordering::Release);
    self.mailbox.request_clear();
    // Deliberately no join: plugin stop is a callback boundary and the worker
    // may be inside bounded IPC or physis I/O. Drop detaches an active handle.
    let _ = self.thread.take();
  }
}

#[cfg(test)]
struct TestWorkerSetup {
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
  InvalidDirectory,
  Unavailable
}

impl MetadataOpenFailure {
  fn label(self) -> &'static str {
    match self {
      Self::InvalidDirectory => "invalid-directory",
      Self::Unavailable => "unavailable"
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MetadataLookupFailure {
  Schema,
  MissingSheet,
  Row,
  Malformed,
  Unsupported
}

impl MetadataLookupFailure {
  fn label(self) -> &'static str {
    match self {
      Self::Schema => "schema",
      Self::MissingSheet => "missing-sheet",
      Self::Row => "row",
      Self::Malformed => "malformed",
      Self::Unsupported => "unsupported"
    }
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

fn classify_game_data_error(error: &GameDataError) -> MetadataLookupFailure {
  match error {
    GameDataError::UnsupportedField { .. } | GameDataError::WrongField { .. } => MetadataLookupFailure::Schema,
    GameDataError::MissingSheet { .. } => MetadataLookupFailure::MissingSheet,
    GameDataError::RowUnavailable { .. } => MetadataLookupFailure::Row,
    GameDataError::Malformed { .. } => MetadataLookupFailure::Malformed,
    GameDataError::UnsupportedLanguage { .. } | GameDataError::InvalidGameDirectory => {
      MetadataLookupFailure::Unsupported
    }
    GameDataError::SchemaMismatch { .. } => MetadataLookupFailure::Schema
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
  fn open_metadata(
    &mut self,
    path: &str,
    language: Language
  ) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure>;
  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure>;
}

struct ProductionBackend;

impl WorkerBackend for ProductionBackend {
  fn open_metadata(
    &mut self,
    path: &str,
    language: Language
  ) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    GameData::open(path, language)
      .map(|data| Box::new(data) as Box<dyn MetadataProvider>)
      .map_err(|error| match error {
        GameDataError::InvalidGameDirectory => MetadataOpenFailure::InvalidDirectory,
        _ => MetadataOpenFailure::Unavailable
      })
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
  last_sequence: u64,
  last_source: Option<SourceIdentity>,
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
      last_sequence: 0,
      last_source: None,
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
    self.last_sequence = 0;
    self.last_source = None;
    self.settings_open = false;
    self.draft_dirty = false;
    let interface = host.query_interface(
      PRESENCE_STATE_NAMESPACE,
      PRESENCE_STATE_ABI_MAJOR,
      PRESENCE_STATE_ABI_MINOR,
      size_of::<AnFfxivPresenceStateV1Table>() as u32
    )?;
    let table: AnFfxivPresenceStateV1Table = unsafe { interface.read(0)? };
    let Some(snapshot) = table.snapshot else {
      return Err(Status(andromeda_abi::AN_STATUS_NOT_READY));
    };
    self.snapshot = Some(snapshot);
    self.context = interface.session_context();
    if self.worker.is_none() {
      self.worker = Some(WorkerHandle::start());
    }
    self.active = true;

    // `/prp` only flips an atomic. It never captures Host, Interface, or a
    // native callback pointer, and remains valid while native cleanup quiesces.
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
      match draw(ui, &mut self.draft, &self.view)? {
        UiAction::None => {}
        UiAction::Save => {
          if let Some(worker) = &self.worker {
            worker
              .mailbox
              .request_control(ControlRequest::Save(config_from_draft(&self.draft)));
          }
          self.settings_open = false;
          self.draft_dirty = false;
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
    let mut value = AnFfxivPresenceStateV1::default();
    let status = unsafe { snapshot(self.context, &mut value, size_of::<AnFfxivPresenceStateV1>() as u32) };
    match status {
      AN_OK => {
        if !valid_snapshot_header(&value) {
          if let Some(worker) = &self.worker {
            worker.mailbox.request_clear();
          }
          return Err(Status(andromeda_abi::AN_STATUS_INVALID_ARGUMENT));
        }
        self.last_sequence = value.sample_sequence;
        if let Some(worker) = &self.worker {
          let clear_epoch = worker.mailbox.current_epoch();
          let captured_at = unix_seconds().saturating_sub((value.sample_age_millis / 1000).min(i64::MAX as u64) as i64);
          worker.mailbox.try_state(OwnedState {
            value,
            received_at: Instant::now(),
            captured_at,
            clear_epoch
          });
        }
        Ok(())
      }
      AN_STATUS_NOT_READY => {
        if let Some(worker) = &self.worker {
          worker.mailbox.request_clear();
        }
        Ok(())
      }
      AN_STATUS_REVOKED => {
        self.active = false;
        if let Some(worker) = &self.worker {
          worker.mailbox.request_clear();
        }
        Ok(())
      }
      other => {
        self.active = false;
        if let Some(worker) = &self.worker {
          worker.mailbox.request_clear();
        }
        Err(Status(other))
      }
    }
  }

  fn stop(&mut self, _reason: u32) -> SdkResult<()> {
    self.active = false;
    self.snapshot = None;
    self.context = core::ptr::null_mut();
    if let Some(mut worker) = self.worker.take() {
      worker.stop();
    }
    Ok(())
  }
}

static PRP_COMMAND: fn(andromeda_sdk::CommandInvocation<'_>) -> SdkResult<()> = |invocation| {
  if invocation.token().eq_ignore_ascii_case("prp") {
    COMMAND_OPEN_SETTINGS.fetch_xor(true, Ordering::AcqRel);
  }
  Ok(())
};

fn worker_loop(
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  mut backend: Box<dyn WorkerBackend>,
  config_override: Option<PathBuf>
) {
  let path = config_override.or_else(config_path);
  let (mut config, mut writable, mut status_text) = match path.as_deref() {
    Some(path) => match load(path) {
      LoadResult::Missing => {
        let config = PluginConfig::default();
        let writable = save(path, &config).is_ok();
        (
          config,
          writable,
          if writable {
            "Default configuration created"
          } else {
            "Unable to create configuration"
          }
          .to_owned()
        )
      }
      LoadResult::Loaded(config) => (config, true, "Ready".to_owned()),
      // Invalid current-version files are preserved but may be repaired by an
      // explicit UI Save. Future-version files remain read-only.
      LoadResult::Invalid(_) => (PluginConfig::default(), true, "Configuration invalid".to_owned()),
      LoadResult::FutureVersion(version) => (
        PluginConfig::default(),
        false,
        format!("Configuration version {version} is newer than this plugin")
      )
    },
    None => (
      PluginConfig::default(),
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
  let mut current_language: Option<Language> = None;
  let mut last_sequence = 0u64;
  let mut last_source: Option<SourceIdentity> = None;
  let mut last_input = Instant::now();
  let mut handled_clear_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
  let mut publish_gate = PublishGate::default();
  ui.update(config.clone(), view_status(&config, true, 0, &status_text));

  loop {
    if mailbox.stopped.load(Ordering::Acquire) {
      clear_and_stop(&mut transport, &mut publish_gate);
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
            status_text = "Configuration reloaded".to_owned();
            if transport_changed {
              discard_transport(&mut transport, &mut publish_gate);
            } else {
              clear_transport(&mut transport, &mut publish_gate);
            }
          }
          LoadResult::Missing => {
            writable = true;
            status_text = "Configuration file was removed".to_owned();
          }
          LoadResult::Invalid(_) => {
            writable = true;
            status_text = "Configuration invalid".to_owned();
          }
          LoadResult::FutureVersion(version) => {
            writable = false;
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
        clear_transport(&mut transport, &mut publish_gate);
      }
      last_sequence = 0;
      last_source = None;
      last_input = Instant::now();
      config_stamp = path.as_deref().and_then(file_stamp);
    }

    if handled_clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
      handled_clear_epoch = mailbox.clear_epoch.load(Ordering::Acquire);
      clear_transport(&mut transport, &mut publish_gate);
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
              config_stamp = path.as_deref().and_then(file_stamp);
              reducer = PolicyReducer::new();
              game_data = None;
              metadata_attempted = false;
              metadata_status = "metadata not attempted".to_owned();
              current_language = None;
              if transport_changed {
                discard_transport(&mut transport, &mut publish_gate);
              } else {
                clear_transport(&mut transport, &mut publish_gate);
              }
              last_sequence = 0;
              last_source = None;
              status_text = "Configuration saved".to_owned();
            } else {
              status_text = "Configuration save failed".to_owned();
            }
          }
          Ok(()) => status_text = "Configuration is read-only".to_owned(),
          Err(_) => status_text = "Configuration invalid".to_owned()
        },
        ControlRequest::TogglePublishing if writable => {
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
          if !config.policy.consent_granted {
            clear_transport(&mut transport, &mut publish_gate);
          }
        }
        ControlRequest::TogglePublishing => status_text = "Configuration is read-only".to_owned()
      }
    }

    if let Some(owned) = mailbox.take_state() {
      if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
        clear_transport(&mut transport, &mut publish_gate);
        continue;
      }
      last_input = owned.received_at;
      let source = SourceIdentity {
        owner_generation: owned.value.owner_generation,
        continuity_epoch: owned.value.continuity_epoch
      };
      if last_source.as_ref() != Some(&source) {
        last_source = Some(source);
        last_sequence = 0;
        reducer = PolicyReducer::new();
      }
      let max_age_millis = config.policy.snapshot_max_age_seconds.max(0).saturating_mul(1000) as u64;
      if owned.value.sample_sequence == 0 || owned.value.sample_sequence <= last_sequence {
        if owned.value.sample_age_millis > max_age_millis {
          clear_transport(&mut transport, &mut publish_gate);
        }
      } else {
        last_sequence = owned.value.sample_sequence;
        if owned.value.sample_age_millis > max_age_millis {
          clear_transport(&mut transport, &mut publish_gate);
        } else {
          let language = parse_language(&config.language);
          if language != current_language {
            game_data = None;
            metadata_attempted = false;
            metadata_status = "metadata not attempted".to_owned();
            current_language = language;
          }
          let eligibility = snapshot_eligibility(&owned.value);
          if config.policy.consent_granted &&
            config.publishing_ready() &&
            game_data.is_none() &&
            !metadata_attempted &&
            !config.game_path.trim().is_empty()
          {
            metadata_attempted = true;
            if let Some(language) = language {
              match backend.open_metadata(&config.game_path, language) {
                Ok(metadata) => {
                  game_data = Some(metadata);
                  metadata_status = "metadata open: ready".to_owned();
                }
                Err(error) => {
                  metadata_status = format!("metadata open failed: {}", error.label());
                }
              }
            }
          } else if config.policy.consent_granted && config.publishing_ready() && config.game_path.trim().is_empty() {
            metadata_status = "metadata not configured".to_owned();
          } else if game_data.is_some() {
            metadata_status = "metadata open: ready".to_owned();
          }
          let mapped = match map_state(&owned.value, game_data.as_deref_mut(), owned.captured_at) {
            Ok(mapped) => mapped,
            Err(error) => {
              status_text = format!(
                "{eligibility}; {metadata_status}; metadata lookup failed: {}",
                error.label()
              );
              clear_transport(&mut transport, &mut publish_gate);
              let display_status = worker_display_status(&status_text, transport.as_deref(), &publish_gate);
              ui.update(
                config.clone(),
                view_status(&config, true, last_sequence, &display_status)
              );
              thread::sleep(WORKER_TICK);
              continue;
            }
          };
          if owned.clear_epoch != mailbox.clear_epoch.load(Ordering::Acquire) {
            clear_transport(&mut transport, &mut publish_gate);
            continue;
          }
          let policy_status = publish_policy(
            &config,
            &mut reducer,
            &mapped.snapshot,
            unix_seconds(),
            &mut transport,
            &mut backend,
            &mut publish_gate
          );
          if mapped.missing_row {
            metadata_status = "metadata row missing".to_owned();
          }
          status_text = format!("{eligibility}; {metadata_status}; {policy_status}");
        }
      }
    }

    // A render callback can stop arriving without sending a final frame. The
    // Discord transport lease is retained as the final, independent safety
    // fence; this local check also clears an unconfigured/reducer state.
    if last_input.elapsed() > TRANSPORT_LEASE {
      clear_transport(&mut transport, &mut publish_gate);
    }
    let display_status = worker_display_status(&status_text, transport.as_deref(), &publish_gate);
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
  transport: &mut Option<Box<dyn PresenceSink>>,
  backend: &mut Box<dyn WorkerBackend>,
  publish_gate: &mut PublishGate
) -> String {
  if !config.policy.consent_granted || !config.publishing_ready() {
    let clear_status = transport.as_mut().map(|sink| sink.clear());
    publish_gate.clear();
    let clear_diagnostic = clear_status.map_or_else(
      || "transport clear: not-constructed; last attempted sequence: none".to_owned(),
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
  publish_policy_to_sink(config, reducer, snapshot, now, transport.as_mut(), publish_gate)
}

trait PresenceSink: Send {
  fn heartbeat(&mut self, sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure>;
  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    None
  }
  fn stop(&mut self) {}
}

struct OwnedIpcSink {
  transport: DiscordIpc
}

impl PresenceSink for OwnedIpcSink {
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

  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    Some(self.transport.status_snapshot())
  }

  fn stop(&mut self) {
    let _ = self.transport.stop();
  }
}

#[derive(Default)]
struct PublishGate {
  last_activity: Option<andromeda_richpresence_transport::Activity>,
  last_sent: Option<Instant>,
  last_attempted_sequence: Option<u64>
}

impl PublishGate {
  fn clear(&mut self) {
    self.last_activity = None;
    self.last_sent = None;
    self.last_attempted_sequence = None;
  }

  fn should_send(&self, activity: &andromeda_richpresence_transport::Activity, now: Instant) -> bool {
    self.last_activity.as_ref() != Some(activity) ||
      self
        .last_sent
        .is_none_or(|sent| now.duration_since(sent) >= Duration::from_secs(1))
  }

  fn record(&mut self, activity: andromeda_richpresence_transport::Activity, now: Instant) {
    self.last_activity = Some(activity);
    self.last_sent = Some(now);
  }

  fn attempted(&mut self, sequence: u64) {
    self.last_attempted_sequence = Some(sequence);
  }
}

fn publish_policy_to_sink<S: PresenceSink + ?Sized>(
  config: &PluginConfig,
  reducer: &mut PolicyReducer,
  snapshot: &PresenceSnapshot,
  now: i64,
  sink: &mut S,
  publish_gate: &mut PublishGate
) -> String {
  if !config.policy.consent_granted || !config.publishing_ready() {
    let clear = sink.clear();
    publish_gate.clear();
    return format!(
      "policy clear: {}; {}",
      if config.policy.consent_granted {
        "invalid-configuration"
      } else {
        "consent-required"
      },
      enqueue_diagnostic("transport clear", clear, None)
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
      if publish_gate.should_send(&activity, now_instant) {
        publish_gate.attempted(snapshot.sequence);
        let heartbeat = match sink.heartbeat(snapshot.sequence) {
          Ok(status) => status,
          Err(error) => {
            return format!(
              "policy activity; transport heartbeat failed: {}; last attempted sequence: {}",
              error.label(),
              snapshot.sequence
            );
          }
        };
        if !enqueue_accepted(heartbeat) {
          return format!(
            "policy activity; transport heartbeat: {}; last attempted sequence: {}",
            enqueue_label(heartbeat),
            snapshot.sequence
          );
        }
        let published = match sink.publish(PresenceSample::new(SOURCE, snapshot.sequence, activity.clone())) {
          Ok(status) => status,
          Err(error) => {
            return format!(
              "policy activity; transport publish failed: {}; last attempted sequence: {}",
              error.label(),
              snapshot.sequence
            );
          }
        };
        if !enqueue_accepted(published) {
          return format!(
            "policy activity; transport publish: {}; last attempted sequence: {}",
            enqueue_label(published),
            snapshot.sequence
          );
        }
        publish_gate.record(activity, now_instant);
        return format!(
          "policy activity; transport heartbeat: {}; publish: {}; last attempted sequence: {}",
          enqueue_label(heartbeat),
          enqueue_label(published),
          snapshot.sequence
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
      let clear = sink.clear();
      publish_gate.clear();
      format!(
        "policy clear: {}; {}",
        clear_reason_label(&reason),
        enqueue_diagnostic("transport clear", clear, None)
      )
    }
    Policy::Error(error) => {
      let clear = sink.clear();
      publish_gate.clear();
      format!(
        "policy error: {}; {}",
        policy_error_label(&error),
        enqueue_diagnostic("transport clear", clear, None)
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
    "transport stage: {stage}; heartbeat enqueue: {heartbeat}; publish enqueue: {publish}; ack evidence count: {}; prior activity ACK sequence: {ack_sequence}; current last attempted sequence: {attempted_sequence}; clear delivery not inferred",
    snapshot.ack_count
  )
}

fn worker_display_status(
  status_text: &str,
  transport: Option<&dyn PresenceSink>,
  publish_gate: &PublishGate
) -> String {
  transport.and_then(PresenceSink::status_snapshot).map_or_else(
    || status_text.to_owned(),
    |snapshot| {
      format!(
        "{status_text}; {}",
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
  if matches!(snapshot.player.ward, Field::Unknown(_)) {
    for template in [
      &mut policy.detail_template,
      &mut policy.state_template,
      &mut policy.small_image_text_template,
      &mut policy.large_image_text_template
    ] {
      omit_template_tag(template, "ward");
    }
  }
  if matches!(snapshot.player.instance, Field::Unknown(_)) {
    for template in [
      &mut policy.detail_template,
      &mut policy.state_template,
      &mut policy.small_image_text_template,
      &mut policy.large_image_text_template
    ] {
      omit_template_tag(template, "instance");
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
    game_path: config.game_path.clone(),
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
    game_path: draft.game_path.trim().to_owned(),
    language: draft.language.trim().to_owned(),
    policy: draft.policy.clone()
  }
}

fn clear_transport(transport: &mut Option<Box<dyn PresenceSink>>, publish_gate: &mut PublishGate) {
  if let Some(transport) = transport.as_mut() {
    let _ = transport.clear();
  }
  publish_gate.clear();
}

fn discard_transport(transport: &mut Option<Box<dyn PresenceSink>>, publish_gate: &mut PublishGate) {
  if let Some(mut transport) = transport.take() {
    transport.stop();
  }
  publish_gate.clear();
}

fn clear_and_stop(transport: &mut Option<Box<dyn PresenceSink>>, publish_gate: &mut PublishGate) {
  if let Some(mut transport) = transport.take() {
    let _ = transport.clear();
    transport.stop();
  }
  publish_gate.clear();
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
  let validity = if status.contains("Configuration invalid") || config.validate().is_err() {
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

fn snapshot_eligibility(raw: &AnFfxivPresenceStateV1) -> &'static str {
  if raw.flags & FLAG_STATE_KNOWN == 0 {
    return "snapshot ineligible: state-unknown";
  }
  if raw.flags & FLAG_CHARACTER_CONTINUITY == 0 {
    return "snapshot ineligible: continuity-unknown";
  }
  if !known(raw.known, KNOWN_CHARACTER_NAME) || !known(raw.known, KNOWN_TERRITORY) {
    return "snapshot ineligible: required-flags-unknown";
  }
  if !known(raw.known, KNOWN_ONLINE) || raw.online_state != ONLINE_ONLINE {
    return "snapshot ineligible: offline-or-unknown";
  }
  if !known(raw.known, KNOWN_LOADING) || raw.loading_state != LOADING_LOADED {
    return "snapshot ineligible: loading";
  }
  "snapshot eligible"
}

fn valid_snapshot_header(value: &AnFfxivPresenceStateV1) -> bool {
  value.header.struct_size >= size_of::<AnFfxivPresenceStateV1>() as u32 &&
    value.header.major == PRESENCE_STATE_ABI_MAJOR &&
    value.header.minor >= PRESENCE_STATE_ABI_MINOR
}

fn known(known_bits: u64, bit: u64) -> bool {
  known_bits & bit != 0
}

fn copied_text(bytes: &[u8]) -> Option<String> {
  let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
  std::str::from_utf8(&bytes[..end])
    .ok()
    .filter(|text| !text.is_empty())
    .map(str::to_owned)
}

trait MetadataProvider: Send {
  fn world(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure>;
  fn territory(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure>;
  fn class_job(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure>;
  fn online_status(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure>;
}

impl MetadataProvider for GameData {
  fn world(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure> {
    GameData::world(self, id).map_err(|error| classify_game_data_error(&error))
  }

  fn territory(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure> {
    GameData::territory(self, id).map_err(|error| classify_game_data_error(&error))
  }

  fn class_job(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure> {
    GameData::class_job(self, id).map_err(|error| classify_game_data_error(&error))
  }

  fn online_status(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure> {
    GameData::online_status(self, id).map_err(|error| classify_game_data_error(&error))
  }
}

struct MappedState {
  snapshot: PresenceSnapshot,
  missing_row: bool
}

fn map_state<M: MetadataProvider + ?Sized>(
  raw: &AnFfxivPresenceStateV1,
  mut data: Option<&mut M>,
  captured_at: i64
) -> core::result::Result<MappedState, MetadataLookupFailure> {
  let unknown = UnknownReason::Unavailable;
  let mut missing_row = false;
  let in_duty = known(raw.known, KNOWN_CONDITIONS) && raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] != 0;
  let cutscene = known(raw.known, KNOWN_CONDITIONS) &&
    (raw.condition_flags[Conditions::WATCHING_CUTSCENE_OFFSET] != 0 ||
      raw.condition_flags[Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET] != 0 ||
      raw.condition_flags[Conditions::WATCHING_CUTSCENE78_OFFSET] != 0);
  let character = if known(raw.known, KNOWN_CONTENT_ID) {
    Field::known(raw.content_id)
  } else {
    Field::unknown(unknown)
  };
  let continuity = Continuity::new(raw.owner_generation, character);

  let player_name = if known(raw.known, KNOWN_CHARACTER_NAME) {
    copied_text(&raw.character_name).map_or_else(|| Field::unknown(UnknownReason::Invalid), Field::known)
  } else {
    Field::unknown(unknown)
  };
  let fc_tag = if known(raw.known, KNOWN_FREE_COMPANY_TAG) {
    match copied_text(&raw.free_company_tag) {
      Some(tag) => Field::known(Some(tag)),
      None if in_duty => Field::unknown(UnknownReason::OmittedInDuty),
      None => Field::known(None)
    }
  } else if in_duty {
    Field::unknown(UnknownReason::OmittedInDuty)
  } else {
    Field::known(None)
  };

  let (current_world, home_world, data_center) = match data.as_deref_mut() {
    Some(data) => {
      let current = if known(raw.known, KNOWN_CURRENT_WORLD) {
        let current = data.world(u32::from(raw.current_world_id))?;
        if current.is_none() {
          missing_row = true;
        }
        current
      } else {
        None
      };
      let home = if known(raw.known, KNOWN_HOME_WORLD) {
        let home = data.world(u32::from(raw.home_world_id))?;
        if home.is_none() {
          missing_row = true;
        }
        home
      } else {
        None
      };
      let dc = current.as_ref().map(|world| world.data_center_name.clone());
      (
        current.map_or_else(|| Field::unknown(unknown), |world| Field::known(world.name)),
        home.map_or_else(|| Field::unknown(unknown), |world| Field::known(world.name)),
        dc.map_or_else(|| Field::unknown(unknown), Field::known)
      )
    }
    None => (
      Field::unknown(unknown),
      Field::unknown(unknown),
      Field::unknown(unknown)
    )
  };

  let (territory, loading_image) = match data.as_deref_mut() {
    Some(data) if known(raw.known, KNOWN_TERRITORY) => match data.territory(raw.territory_id)? {
      Some(info) => (Field::known(info.place_name), Field::known(info.loading_image_id)),
      None => {
        missing_row = true;
        (Field::unknown(unknown), Field::unknown(unknown))
      }
    },
    _ => (Field::unknown(unknown), Field::unknown(unknown))
  };

  let (class_job, class_job_abbreviation) = match data.as_deref_mut() {
    Some(data) if known(raw.known, KNOWN_JOB) => match data.class_job(u32::from(raw.job_id))? {
      Some(info) => (Field::known(info.name), Field::known(info.abbreviation)),
      None => {
        missing_row = true;
        (Field::unknown(unknown), Field::unknown(unknown))
      }
    },
    _ => (Field::unknown(unknown), Field::unknown(unknown))
  };

  let status_name = if known(raw.known, KNOWN_ONLINE_STATUS_ID) {
    let status = if let Some(data) = data.as_deref_mut() {
      let status = data.online_status(u32::from(raw.online_status_id))?;
      if status.is_none() {
        missing_row = true;
      }
      status
    } else {
      None
    };
    status.map_or_else(|| Field::known(String::new()), |status| Field::known(status.name))
  } else {
    Field::known(String::new())
  };
  let afk = if known(raw.known, KNOWN_ONLINE_STATUS_ID) {
    // 17 is the upstream OnlineStatus row for AFK; it is resolved from the
    // pinned sheet above for display, while this semantic identity is stable.
    Field::known(raw.online_status_id == 17)
  } else {
    Field::unknown(unknown)
  };

  let mode = if raw.flags & FLAG_STATE_KNOWN != 0 &&
    raw.flags & FLAG_CHARACTER_CONTINUITY != 0 &&
    known(raw.known, KNOWN_CHARACTER_NAME) &&
    known(raw.known, KNOWN_TERRITORY) &&
    known(raw.known, KNOWN_ONLINE) &&
    known(raw.known, KNOWN_LOADING) &&
    raw.online_state == ONLINE_ONLINE &&
    raw.loading_state == LOADING_LOADED
  {
    Field::known(SessionMode::InGame)
  } else {
    // The state ABI intentionally has no menu/login assertion. Do not infer a
    // menu from missing native fields; logout is represented by NOT_READY.
    Field::unknown(UnknownReason::NotReady)
  };

  Ok(MappedState {
    snapshot: PresenceSnapshot {
      version: 1,
      sequence: raw.sample_sequence,
      captured_at: Field::known(captured_at),
      continuity,
      mode,
      player: PlayerSnapshot {
        player_name,
        fc_tag,
        current_world,
        home_world,
        data_center,
        territory,
        territory_loading_image_id: loading_image,
        ward: if known(raw.known, KNOWN_HOUSING_WARD) {
          Field::known(i32::from(raw.housing_ward))
        } else {
          Field::unknown(unknown)
        },
        instance: if known(raw.known, KNOWN_PUBLIC_INSTANCE) {
          Field::known(raw.public_instance_id)
        } else {
          Field::unknown(unknown)
        },
        class_job_id: if known(raw.known, KNOWN_JOB) {
          Field::known(u32::from(raw.job_id))
        } else {
          Field::unknown(unknown)
        },
        class_job,
        class_job_abbreviation,
        level: if known(raw.known, KNOWN_LEVEL) {
          Field::known(i32::from(raw.level))
        } else {
          Field::unknown(unknown)
        },
        zone_id: if known(raw.known, KNOWN_TERRITORY) {
          Field::known(raw.territory_id)
        } else {
          Field::unknown(unknown)
        }
      },
      status: StatusSnapshot {
        afk,
        watching_cutscene: if known(raw.known, KNOWN_CONDITIONS) {
          Field::known(cutscene)
        } else {
          Field::unknown(unknown)
        },
        status_name
      },
      party: andromeda_richpresence_core::PartySnapshot {
        // Count alone is not an authoritative party identifier. Do not hash or
        // send content IDs as a substitute for a party ID.
        in_party: Field::unknown(unknown),
        in_duty: if known(raw.known, KNOWN_CONDITIONS) {
          Field::known(in_duty)
        } else {
          Field::unknown(unknown)
        },
        cross_realm: Field::unknown(unknown),
        size: if known(raw.known, KNOWN_PARTY_COUNT) {
          Field::known(i32::from(raw.party_count))
        } else {
          Field::unknown(unknown)
        },
        max_size: Field::unknown(unknown),
        hashed_id: Field::unknown(unknown)
      }
    },
    missing_row
  })
}

export_plugin!(RichPresencePlugin);
