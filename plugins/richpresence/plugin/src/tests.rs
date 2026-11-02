use super::*;
use andromeda_abi::{AnHeader, AnHostV1, AnPluginV1, AnStatus, AnStr, AnUiV1};
use core::ffi::c_void;
use core::mem::size_of;
use std::fs;
use std::sync::atomic::{AtomicI32, AtomicU64};
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Default)]
struct FixtureMetadata;

impl MetadataProvider for FixtureMetadata {
  fn world(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure> {
    Ok(Some(andromeda_richpresence_game_data::WorldInfo {
      id,
      name: "Fixture World".to_owned(),
      data_center_id: 1,
      data_center_name: "Fixture DC".to_owned()
    }))
  }

  fn territory(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure> {
    Ok(Some(andromeda_richpresence_game_data::TerritoryInfo {
      id,
      name: "Fixture Territory".to_owned(),
      place_name: "Fixture Place".to_owned(),
      loading_image_id: 7
    }))
  }

  fn class_job(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure> {
    Ok(Some(andromeda_richpresence_game_data::ClassJobInfo {
      id,
      name: "Fixture Job".to_owned(),
      abbreviation: "FJ".to_owned()
    }))
  }

  fn online_status(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure> {
    Ok(Some(andromeda_richpresence_game_data::OnlineStatusInfo {
      id,
      name: "Online".to_owned()
    }))
  }
}

struct RecordingSink {
  published: Vec<PresenceSample>,
  clears: usize
}

impl RecordingSink {
  fn new() -> Self {
    Self {
      published: Vec::new(),
      clears: 0
    }
  }
}

impl PresenceSink for RecordingSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    Ok(EnqueueStatus::Queued)
  }

  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self.published.push(sample);
    Ok(EnqueueStatus::Queued)
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    self.clears += 1;
    Ok(EnqueueStatus::Queued)
  }
}

struct FailingSink {
  fail_at: &'static str,
  published: usize
}

impl PresenceSink for FailingSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if self.fail_at == "heartbeat" {
      Err(TransportFailure::Io)
    } else {
      Ok(EnqueueStatus::Queued)
    }
  }

  fn publish(&mut self, _sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    if self.fail_at == "publish" {
      Err(TransportFailure::Io)
    } else {
      self.published += 1;
      Ok(EnqueueStatus::Queued)
    }
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    Ok(EnqueueStatus::Queued)
  }
}

struct SchemaFailureMetadata;

impl MetadataProvider for SchemaFailureMetadata {
  fn world(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure> {
    Err(MetadataLookupFailure::Schema)
  }

  fn territory(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure> {
    Err(MetadataLookupFailure::Schema)
  }

  fn class_job(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure> {
    Err(MetadataLookupFailure::Schema)
  }

  fn online_status(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure> {
    Err(MetadataLookupFailure::Schema)
  }
}

struct MissingRowMetadata;

impl MetadataProvider for MissingRowMetadata {
  fn world(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure> {
    Ok(None)
  }

  fn territory(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure> {
    Ok(None)
  }

  fn class_job(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure> {
    Ok(None)
  }

  fn online_status(
    &mut self,
    _id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure> {
    Ok(None)
  }
}

struct InjectedLog {
  published: Vec<PresenceSample>,
  clears: usize,
  transport: TransportSnapshot
}

struct InjectedSink {
  log: Arc<Mutex<InjectedLog>>
}

impl PresenceSink for InjectedSink {
  fn heartbeat(&mut self, _sequence: u64) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let mut log = self.log.lock().unwrap();
    log.transport.stage = TransportStage::Ready;
    log.transport.last_heartbeat = Some(EnqueueStatus::Queued);
    Ok(EnqueueStatus::Queued)
  }

  fn publish(&mut self, sample: PresenceSample) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let mut log = self.log.lock().unwrap();
    log.published.push(sample.clone());
    log.transport.stage = TransportStage::CommandAck;
    log.transport.last_publish = Some(EnqueueStatus::Queued);
    log.transport.last_ack_sequence = Some(sample.sequence);
    log.transport.ack_count += 1;
    Ok(EnqueueStatus::Queued)
  }

  fn clear(&mut self) -> core::result::Result<EnqueueStatus, TransportFailure> {
    let mut log = self.log.lock().unwrap();
    log.clears += 1;
    log.transport.stage = TransportStage::CommandAck;
    log.transport.ack_count += 1;
    Ok(EnqueueStatus::Queued)
  }

  fn status_snapshot(&self) -> Option<TransportSnapshot> {
    Some(self.log.lock().unwrap().transport)
  }
}

struct MetadataGate {
  block_next: AtomicBool,
  started: Mutex<Option<Sender<()>>>,
  release: Mutex<Option<Receiver<()>>>
}

struct BlockingMetadata {
  inner: FixtureMetadata,
  gate: Arc<MetadataGate>
}

impl MetadataProvider for BlockingMetadata {
  fn world(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::WorldInfo>, MetadataLookupFailure> {
    if self.gate.block_next.swap(false, Ordering::AcqRel) {
      if let Some(sender) = self.gate.started.lock().unwrap().take() {
        let _ = sender.send(());
      }
      if let Some(receiver) = self.gate.release.lock().unwrap().take() {
        let _ = receiver.recv_timeout(Duration::from_secs(5));
      }
    }
    self.inner.world(id)
  }

  fn territory(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::TerritoryInfo>, MetadataLookupFailure> {
    self.inner.territory(id)
  }

  fn class_job(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::ClassJobInfo>, MetadataLookupFailure> {
    self.inner.class_job(id)
  }

  fn online_status(
    &mut self,
    id: u32
  ) -> core::result::Result<Option<andromeda_richpresence_game_data::OnlineStatusInfo>, MetadataLookupFailure> {
    self.inner.online_status(id)
  }
}

struct InjectedBackend {
  log: Arc<Mutex<InjectedLog>>,
  gate: Arc<MetadataGate>
}

impl WorkerBackend for InjectedBackend {
  fn open_metadata(
    &mut self,
    _path: &str,
    _language: Language
  ) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(BlockingMetadata {
      inner: FixtureMetadata::default(),
      gate: Arc::clone(&self.gate)
    }))
  }

  fn open_transport(
    &mut self,
    _config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    Ok(Box::new(InjectedSink {
      log: Arc::clone(&self.log)
    }))
  }
}

fn injected_test_backend() -> Box<dyn WorkerBackend> {
  Box::new(InjectedBackend {
    log: Arc::new(Mutex::new(InjectedLog {
      published: Vec::new(),
      clears: 0,
      transport: TransportSnapshot {
        stage: TransportStage::Ready,
        last_ack_sequence: None,
        ack_count: 0,
        last_heartbeat: None,
        last_publish: None
      }
    })),
    gate: Arc::new(MetadataGate {
      block_next: AtomicBool::new(false),
      started: Mutex::new(None),
      release: Mutex::new(None)
    })
  })
}

static FAKE_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static FAKE_SEQUENCE: AtomicU64 = AtomicU64::new(1);
static FAKE_AGE: AtomicU64 = AtomicU64::new(0);
static E2E_LOCK: Mutex<()> = Mutex::new(());

unsafe extern "C" fn fake_snapshot(
  _context: *mut c_void,
  output: *mut AnFfxivPresenceStateV1,
  capacity: u32
) -> AnStatus {
  if output.is_null() || capacity < size_of::<AnFfxivPresenceStateV1>() as u32 {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  let mut state = AnFfxivPresenceStateV1::default();
  state.header = AnHeader {
    struct_size: size_of::<AnFfxivPresenceStateV1>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  };
  state.flags = FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  state.known = KNOWN_CHARACTER_NAME |
    KNOWN_TERRITORY |
    KNOWN_LEVEL |
    KNOWN_CURRENT_WORLD |
    KNOWN_HOME_WORLD |
    KNOWN_JOB |
    KNOWN_ONLINE_STATUS_ID |
    KNOWN_CONDITIONS |
    KNOWN_ONLINE |
    KNOWN_LOADING;
  state.sample_sequence = FAKE_SEQUENCE.load(Ordering::Acquire);
  state.sample_age_millis = FAKE_AGE.load(Ordering::Acquire);
  state.owner_generation = 4;
  state.continuity_epoch = 2;
  state.character_name[..5].copy_from_slice(b"Alice");
  state.level = 100;
  state.current_world_id = 1;
  state.home_world_id = 1;
  state.job_id = 1;
  state.online_status_id = 17;
  state.online_state = ONLINE_ONLINE;
  state.loading_state = LOADING_LOADED;
  unsafe { *output = state };
  FAKE_STATUS.load(Ordering::Acquire)
}

unsafe extern "C" fn positive_snapshot(
  context: *mut c_void,
  output: *mut AnFfxivPresenceStateV1,
  capacity: u32
) -> AnStatus {
  let _ = unsafe { fake_snapshot(context, output, capacity) };
  AN_OK
}

static FAKE_PRESENCE: AnFfxivPresenceStateV1Table = AnFfxivPresenceStateV1Table {
  header: AnHeader {
    struct_size: 24,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  },
  snapshot: Some(fake_snapshot)
};
static FAKE_UI: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: size_of::<AnHeader>() as u32,
    major: 1,
    minor: 0
  },
  panel: None,
  label: None,
  button: None,
  checkbox: None,
  slider_f32: None,
  panel_ex: None,
  input_text: None
};

unsafe extern "C" fn fake_query(
  _context: *mut c_void,
  name: AnStr,
  _major: u32,
  _minor: u32,
  _minimum_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() || name.ptr.is_null() {
    return andromeda_abi::AN_STATUS_INVALID_ARGUMENT;
  }
  let bytes = unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) };
  if bytes == PRESENCE_STATE_NAMESPACE.as_bytes() {
    unsafe { *output = (&FAKE_PRESENCE as *const AnFfxivPresenceStateV1Table).cast() };
    AN_OK
  } else if bytes == andromeda_abi::UI_IMMEDIATE {
    unsafe { *output = (&FAKE_UI as *const AnUiV1).cast() };
    AN_OK
  } else {
    andromeda_abi::AN_STATUS_NOT_FOUND
  }
}

#[test]
fn maps_authoritative_afk_and_duty_omitted_fc() {
  let mut raw = AnFfxivPresenceStateV1::default();
  raw.flags = FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  raw.known =
    KNOWN_CHARACTER_NAME | KNOWN_TERRITORY | KNOWN_ONLINE_STATUS_ID | KNOWN_CONDITIONS | KNOWN_ONLINE | KNOWN_LOADING;
  raw.sample_sequence = 4;
  raw.online_status_id = 17;
  raw.character_name[..4].copy_from_slice(b"Test");
  raw.condition_flags[Conditions::BOUND_BY_DUTY_OFFSET] = 1;
  let snapshot = map_state::<GameData>(&raw, None, 100).unwrap().snapshot;
  assert_eq!(snapshot.status.afk, Field::known(true));
  assert_eq!(snapshot.player.fc_tag, Field::unknown(UnknownReason::OmittedInDuty));
}

#[test]
fn config_round_trip_is_persistent_and_consent_defaults_off() {
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.assets.large_image = Some("large".to_owned());
  config.assets.small_image = Some("small".to_owned());
  save(&path, &config).unwrap();
  let loaded = match load(&path) {
    LoadResult::Loaded(config) => config,
    result => panic!("unexpected config load result: {result:?}")
  };
  assert!(!loaded.policy.consent_granted);
  assert_eq!(loaded.app_id, "12345678901234567");
  let _ = fs::remove_file(path);
}

#[test]
fn future_config_is_reported_without_replacement() {
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-future-{}.json", std::process::id()));
  let original = br#"{"version":99,"app_id":"12345678901234567"}"#;
  fs::write(&path, original).unwrap();
  assert_eq!(load(&path), LoadResult::FutureVersion(99));
  assert_eq!(fs::read(&path).unwrap(), original);
  let _ = fs::remove_file(path);
}

#[test]
fn settings_controls_survive_source_clear_and_incomplete_toggle_is_reported() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let path = std::env::temp_dir().join(format!("andromeda-richpresence-controls-{}.json", std::process::id()));
  let mut config = PluginConfig::default();
  config.game_path = "initial-game".to_owned();
  save(&path, &config).unwrap();

  let mut saved = config.clone();
  saved.game_path = "persisted-game".to_owned();
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  mailbox.request_control(ControlRequest::Save(saved.clone()));
  // This models an exported NOT_READY frame arriving before the worker has
  // consumed the settings request. It fences source state only.
  mailbox.request_clear();
  let worker_path = path.clone();
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker =
    thread::spawn(move || worker_loop(worker_mailbox, worker_ui, injected_test_backend(), Some(worker_path)));
  wait_until(|| matches!(load(&path), LoadResult::Loaded(value) if value.game_path == "persisted-game"));
  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear();
  worker.join().unwrap();

  let before_toggle = match load(&path) {
    LoadResult::Loaded(value) => value,
    result => panic!("unexpected config load result: {result:?}")
  };
  let before_view = view_status(&before_toggle, true, 0, "Ready");
  assert!(!before_view.publishing);
  assert!(before_view.status.contains("consent disabled"));

  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(before_toggle.clone()));
  mailbox.request_control(ControlRequest::TogglePublishing);
  mailbox.request_clear();
  let worker_path = path.clone();
  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker =
    thread::spawn(move || worker_loop(worker_mailbox, worker_ui, injected_test_backend(), Some(worker_path)));
  wait_until(|| matches!(load(&path), LoadResult::Loaded(value) if value.policy.consent_granted));
  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear();
  worker.join().unwrap();

  let after_toggle = match load(&path) {
    LoadResult::Loaded(value) => value,
    result => panic!("unexpected config load result: {result:?}")
  };
  assert!(after_toggle.policy.consent_granted);
  let after_view = view_status(&after_toggle, true, 0, "Publishing enabled");
  assert!(after_view.publishing);
  assert!(after_view.status.contains("publishing not ready"));
  let _ = fs::remove_file(path);
}

#[test]
fn policy_fixture_accepts_positive_state_then_clears_stale() {
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  raw.sample_sequence = 10;
  raw.online_status_id = 10;
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  let mut config = PluginConfig::default();
  config.policy.consent_granted = true;
  config.policy.detail_template = "{playername}".to_owned();
  config.policy.state_template = "Lv {level}".to_owned();
  config.policy.small_image_text_template = "job".to_owned();
  config.policy.large_image_text_template = "zone".to_owned();
  config.policy.show_job_icon = false;
  let mut reducer = PolicyReducer::new();
  let mut sink = RecordingSink::new();
  config.app_id = "12345678901234567".to_owned();
  let mut publish_gate = PublishGate::default();
  publish_policy_to_sink(&config, &mut reducer, &snapshot, 100, &mut sink, &mut publish_gate);
  assert_eq!(sink.published.len(), 1);
  assert_eq!(sink.published[0].sequence, 10);
  assert_eq!(sink.published[0].activity.details.as_deref(), Some("Alice"));
  assert_eq!(sink.published[0].activity.state.as_deref(), Some("Lv 100"));
  let mut stale = snapshot.clone();
  stale.captured_at = Field::known(0);
  publish_policy_to_sink(&config, &mut reducer, &stale, 100, &mut sink, &mut publish_gate);
  assert_eq!(sink.clears, 1);
}

#[test]
fn diagnostics_classify_config_and_metadata_without_sensitive_values() {
  let mut invalid = PluginConfig::default();
  invalid.app_id = "not-an-application-id".to_owned();
  let status = view_status(&invalid, true, 0, "ready");
  assert!(status.status.contains("config invalid"));
  assert!(status.status.contains("publishing not ready"));
  assert!(!status.status.contains(&invalid.app_id));

  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut schema = SchemaFailureMetadata;
  assert!(matches!(
    map_state(&raw, Some(&mut schema), 100),
    Err(MetadataLookupFailure::Schema)
  ));
  let mut missing = MissingRowMetadata;
  let mapped = map_state(&raw, Some(&mut missing), 100).unwrap();
  assert!(mapped.missing_row);
}

#[test]
fn failed_enqueue_does_not_record_activity_and_ack_is_not_clear_delivery() {
  let mut raw = AnFfxivPresenceStateV1::default();
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    );
  }
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.policy.consent_granted = true;

  let mut heartbeat_failure = FailingSink {
    fail_at: "heartbeat",
    published: 0
  };
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let diagnostic = publish_policy_to_sink(&config, &mut reducer, &snapshot, 100, &mut heartbeat_failure, &mut gate);
  assert!(diagnostic.contains("heartbeat failed"));
  assert_eq!(heartbeat_failure.published, 0);
  assert!(gate.last_activity.is_none());
  assert_eq!(gate.last_attempted_sequence, Some(snapshot.sequence));

  let mut publish_failure = FailingSink {
    fail_at: "publish",
    published: 0
  };
  let mut reducer = PolicyReducer::new();
  let mut gate = PublishGate::default();
  let diagnostic = publish_policy_to_sink(&config, &mut reducer, &snapshot, 100, &mut publish_failure, &mut gate);
  assert!(diagnostic.contains("publish failed"));
  assert_eq!(publish_failure.published, 0);
  assert!(gate.last_activity.is_none());

  let ack = TransportSnapshot {
    stage: TransportStage::CommandAck,
    last_ack_sequence: Some(snapshot.sequence),
    ack_count: 2,
    last_heartbeat: Some(EnqueueStatus::Queued),
    last_publish: Some(EnqueueStatus::Queued)
  };
  let ack_text = transport_snapshot_diagnostic(ack, None);
  assert!(ack_text.contains("prior activity ACK sequence"));
  assert!(ack_text.contains("current last attempted sequence: none"));
  assert!(ack_text.contains("clear delivery not inferred"));
}

#[test]
fn optional_native_fields_and_all_cutscene_flags_are_not_fabricated() {
  let mut raw = AnFfxivPresenceStateV1::default();
  raw.flags = FLAG_STATE_KNOWN | FLAG_CHARACTER_CONTINUITY;
  raw.known = KNOWN_CHARACTER_NAME | KNOWN_TERRITORY | KNOWN_ONLINE | KNOWN_LOADING | KNOWN_CONDITIONS;
  raw.online_state = ONLINE_ONLINE;
  raw.character_name[..4].copy_from_slice(b"Test");
  raw.condition_flags[Conditions::OCCUPIED_IN_CUT_SCENE_EVENT_OFFSET] = 1;
  let snapshot = map_state::<GameData>(&raw, None, 100).unwrap().snapshot;
  assert_eq!(snapshot.status.watching_cutscene, Field::known(true));
  assert!(matches!(snapshot.player.ward, Field::Unknown(_)));
  assert!(matches!(snapshot.player.instance, Field::Unknown(_)));
}

#[test]
fn snapshot_header_requires_supported_size_and_version() {
  let mut value = AnFfxivPresenceStateV1::default();
  assert!(!valid_snapshot_header(&value));
  value.header = AnHeader {
    struct_size: size_of::<AnFfxivPresenceStateV1>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  };
  assert!(valid_snapshot_header(&value));
  value.header.major = PRESENCE_STATE_ABI_MAJOR + 1;
  assert!(!valid_snapshot_header(&value));
}

#[test]
fn only_raw_loaded_territory_state_enters_game_mode() {
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  let config = PluginConfig::default();
  for loading_state in [0, 1, 3] {
    raw.loading_state = loading_state;
    let mut metadata = FixtureMetadata::default();
    let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
    assert!(matches!(snapshot.mode, Field::Unknown(_)));
    let mut reducer = PolicyReducer::new();
    assert!(matches!(
      reducer.reduce(&config.policy, &snapshot, 100),
      Policy::Clear(_)
    ));
  }
  raw.loading_state = LOADING_LOADED;
  let mut metadata = FixtureMetadata::default();
  let snapshot = map_state(&raw, Some(&mut metadata), 100).unwrap().snapshot;
  assert_eq!(snapshot.mode, Field::known(SessionMode::InGame));
}

#[test]
fn worker_activity_reports_fake_ready_set_ack_without_claiming_clear_delivery() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-worker-status-{}.json",
    std::process::id()
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.game_path = "fixture-game".to_owned();
  config.policy.consent_granted = true;
  save(&config_path, &config).unwrap();

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(None),
    release: Mutex::new(None)
  });
  let mailbox = Arc::new(Mailbox::new());
  let ui = Arc::new(UiSync::new(config.clone()));
  let mut raw = AnFfxivPresenceStateV1::default();
  assert_eq!(
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut raw,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    },
    AN_OK
  );
  raw.sample_sequence = 42;
  mailbox.try_state(OwnedState {
    value: raw,
    received_at: Instant::now(),
    captured_at: unix_seconds(),
    clear_epoch: mailbox.current_epoch()
  });

  let worker_mailbox = Arc::clone(&mailbox);
  let worker_ui = Arc::clone(&ui);
  let worker_log = Arc::clone(&log);
  let worker_gate = Arc::clone(&gate);
  let worker_path = config_path.clone();
  let worker = thread::spawn(move || {
    worker_loop(
      worker_mailbox,
      worker_ui,
      Box::new(InjectedBackend {
        log: worker_log,
        gate: worker_gate
      }),
      Some(worker_path)
    )
  });

  wait_until(|| {
    ui.try_read()
      .is_some_and(|snapshot| snapshot.view.status.contains("transport stage: command-ack"))
  });
  let status = ui.try_read().unwrap().view.status;
  assert!(status.contains("policy activity"));
  assert!(status.contains("prior activity ACK sequence: 42"));
  assert!(status.contains("current last attempted sequence: 42"));
  assert!(status.contains("clear delivery not inferred"));
  assert!(!status.contains(&config.app_id));
  assert!(!status.contains(&config.game_path));
  assert!(!status.contains("Alice"));

  mailbox.stopped.store(true, Ordering::Release);
  mailbox.request_clear();
  worker.join().unwrap();
  let _ = fs::remove_file(config_path);
}

#[test]
fn exported_plugin_uses_fake_presence_callback_and_revocation_clears() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  let status = unsafe {
    andromeda_plugin_entry(
      1,
      (&host as *const AnHostV1).cast::<AnHeader>(),
      (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
      size_of::<AnPluginV1>() as u32
    )
  };
  assert_eq!(status, AN_OK);
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  FAKE_STATUS.store(AN_STATUS_REVOKED, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
}

#[test]
fn exported_frame_worker_metadata_sink_pipeline_dedupes_and_durably_clears() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_SEQUENCE.store(1, Ordering::Release);
  FAKE_AGE.store(0, Ordering::Release);

  let log = Arc::new(Mutex::new(InjectedLog {
    published: Vec::new(),
    clears: 0,
    transport: TransportSnapshot {
      stage: TransportStage::Ready,
      last_ack_sequence: None,
      ack_count: 0,
      last_heartbeat: None,
      last_publish: None
    }
  }));
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  let gate = Arc::new(MetadataGate {
    block_next: AtomicBool::new(false),
    started: Mutex::new(Some(started_tx)),
    release: Mutex::new(Some(release_rx))
  });

  let config_path = std::env::temp_dir().join(format!(
    "andromeda-richpresence-e2e-{}-{}.json",
    std::process::id(),
    FAKE_SEQUENCE.load(Ordering::Acquire)
  ));
  let mut config = PluginConfig::default();
  config.app_id = "12345678901234567".to_owned();
  config.game_path = "fixture-game".to_owned();
  config.policy.consent_granted = true;
  config.policy.snapshot_max_age_seconds = 1;
  config.policy.detail_template = "{playername}".to_owned();
  config.policy.state_template = "Lv {level}".to_owned();
  save(&config_path, &config).unwrap();
  install_test_worker_setup(TestWorkerSetup {
    config_path: config_path.clone(),
    backend: Box::new(InjectedBackend {
      log: Arc::clone(&log),
      gate: Arc::clone(&gate)
    })
  });

  let host = AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: 1,
      minor: 0
    },
    session_context: core::ptr::null_mut(),
    log: None,
    query_interface: Some(fake_query)
  };
  let mut descriptor = AnPluginV1::default();
  assert_eq!(
    unsafe {
      andromeda_plugin_entry(
        1,
        (&host as *const AnHostV1).cast::<AnHeader>(),
        (&mut descriptor as *mut AnPluginV1).cast::<c_void>(),
        size_of::<AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  let start = descriptor.start.unwrap();
  let frame = descriptor.frame.unwrap();
  let stop = descriptor.stop.unwrap();
  assert_eq!(unsafe { start(descriptor.plugin_context, &host) }, AN_OK);

  // This is the real exported ABI callback. It queues the fixed-size native
  // value; the worker then opens injected metadata, maps it, and records the
  // resulting transport payload.
  assert_eq!(unsafe { frame(descriptor.plugin_context, 1, 1) }, AN_OK);
  wait_until(|| log.lock().unwrap().published.len() == 1);
  {
    let log = log.lock().unwrap();
    assert_eq!(log.published[0].activity.details.as_deref(), Some("Alice"));
    assert!(log.published[0].activity.state.is_some());
    assert_eq!(
      log.published[0]
        .activity
        .assets
        .as_ref()
        .and_then(|assets| assets.large_image.as_deref()),
      Some("li_7")
    );
  }

  // Repeated native frames with the same mapped activity are not resent
  // immediately; the publish gate retains its one-second keepalive policy.
  FAKE_SEQUENCE.store(2, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 2, 2) }, AN_OK);
  std::thread::sleep(Duration::from_millis(100));
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // Metadata time counts against sample freshness. The sample is captured
  // before the blocking metadata operation and must clear rather than being
  // re-timestamped after the operation completes.
  gate.block_next.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(3, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 3, 3) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  std::thread::sleep(Duration::from_millis(2_200));
  let clears_before_metadata_expiry = log.lock().unwrap().clears;
  release_tx.send(()).unwrap();
  wait_until(|| log.lock().unwrap().clears > clears_before_metadata_expiry);
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // Block metadata I/O again, then revoke readiness. The queued sample must
  // be rejected after mapping rather than published after the clear epoch.
  let (started_tx, started_rx) = channel();
  let (release_tx, release_rx) = channel();
  *gate.started.lock().unwrap() = Some(started_tx);
  *gate.release.lock().unwrap() = Some(release_rx);
  gate.block_next.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(4, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 4, 4) }, AN_OK);
  started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
  let clears_before_epoch = log.lock().unwrap().clears;
  FAKE_STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 5, 5) }, AN_OK);
  release_tx.send(()).unwrap();
  wait_until(|| log.lock().unwrap().clears > clears_before_epoch);
  assert_eq!(log.lock().unwrap().published.len(), 1);

  // An old sample age clears even when its sequence is otherwise fresh.
  FAKE_STATUS.store(AN_OK, Ordering::Release);
  FAKE_AGE.store(60_000, Ordering::Release);
  FAKE_SEQUENCE.store(6, Ordering::Release);
  let clears_before_stale = log.lock().unwrap().clears;
  assert_eq!(unsafe { frame(descriptor.plugin_context, 6, 6) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears > clears_before_stale);
  let clears_after_stale = log.lock().unwrap().clears;

  // Revocation also crosses the exported callback boundary and leaves the
  // worker with no publishable state.
  FAKE_AGE.store(0, Ordering::Release);
  FAKE_STATUS.store(AN_STATUS_REVOKED, Ordering::Release);
  assert_eq!(unsafe { frame(descriptor.plugin_context, 7, 7) }, AN_OK);
  wait_until(|| log.lock().unwrap().clears > clears_after_stale);
  assert_eq!(unsafe { stop(descriptor.plugin_context, 0) }, AN_OK);
  let _ = fs::remove_file(config_path);
}

fn wait_until(mut predicate: impl FnMut() -> bool) {
  let deadline = Instant::now() + Duration::from_secs(3);
  while Instant::now() < deadline {
    if predicate() {
      return;
    }
    std::thread::sleep(Duration::from_millis(10));
  }
  assert!(predicate(), "timed out waiting for worker state");
}
