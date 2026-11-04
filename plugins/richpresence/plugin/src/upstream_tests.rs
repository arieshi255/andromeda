//! Source-derived acceptance tests for the replacement production worker.
//! Legacy lease-policy tests are intentionally not used as parity evidence.
use super::*;

struct OriginalMetadata {
  mode: Arc<AtomicI32>,
  territory_calls: Arc<AtomicU64>
}
impl MetadataProvider for OriginalMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    FixtureMetadata.world(id)
  }
  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    self.territory_calls.fetch_add(1, Ordering::AcqRel);
    match self.mode.load(Ordering::Acquire) {
      1 => Err(DataClientError::MissingRow),
      2 => Err(DataClientError::Schema),
      3 => Err(DataClientError::Status(andromeda_abi::AN_STATUS_NOT_FOUND)),
      _ => FixtureMetadata.territory(id)
    }
  }
  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    FixtureMetadata.class_job(id)
  }
  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    FixtureMetadata.online_status(id)
  }
}

struct OriginalBackend {
  mode: Arc<AtomicI32>,
  territory_calls: Arc<AtomicU64>,
  commands: Arc<Mutex<Vec<Value>>>
}
impl WorkerBackend for OriginalBackend {
  fn open_metadata(&mut self, _: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(OriginalMetadata {
      mode: Arc::clone(&self.mode),
      territory_calls: Arc::clone(&self.territory_calls)
    }))
  }
  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    assert!(
      config.persistent_presence,
      "production must use original persistent intent, not the custom lease"
    );
    let commands = Arc::clone(&self.commands);
    DiscordIpc::with_connector(config, move || {
      Ok(Box::new(RevocationStream::new(Arc::clone(&commands))) as Box<dyn andromeda_richpresence_transport::IpcStream>)
    })
    .map(|transport| Box::new(OwnedIpcSink { transport }) as Box<dyn PresenceSink>)
    .map_err(|error| classify_transport_error(&error))
  }
}

struct OriginalFixture {
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  commands: Arc<Mutex<Vec<Value>>>,
  mode: Arc<AtomicI32>,
  territory_calls: Arc<AtomicU64>,
  path: PathBuf,
  worker: Option<JoinHandle<()>>
}
impl OriginalFixture {
  fn new(name: &str, hide_afk: bool) -> Self {
    let path = std::env::temp_dir().join(format!("andromeda-upstream-{name}-{}.json", std::process::id()));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.detail_template = "{playername} | {location} | {fc}".to_owned();
    config.policy.hide_entirely_when_afk = hide_afk;
    config.policy.hide_in_cutscene = true;
    save(&path, &config).unwrap();
    let mailbox = Arc::new(Mailbox::new());
    mailbox.upstream_policy.store(true, Ordering::Release);
    let ui = Arc::new(UiSync::new(config));
    let commands = Arc::new(Mutex::new(Vec::new()));
    let mode = Arc::new(AtomicI32::new(0));
    let territory_calls = Arc::new(AtomicU64::new(0));
    let backend = OriginalBackend {
      mode: Arc::clone(&mode),
      territory_calls: Arc::clone(&territory_calls),
      commands: Arc::clone(&commands)
    };
    let worker = Some(thread::spawn({
      let mailbox = Arc::clone(&mailbox);
      let ui = Arc::clone(&ui);
      let path = path.clone();
      move || upstream::run(mailbox, ui, Box::new(backend), Some(path))
    }));
    Self {
      mailbox,
      ui,
      commands,
      mode,
      territory_calls,
      path,
      worker
    }
  }
  fn send(&self, raw: AnFfxivPresenceStateV1) {
    let state = OwnedState {
      value: raw,
      received_at: Instant::now(),
      captured_at: unix_seconds() - (raw.sample_age_millis / 1000) as i64,
      clear_epoch: self.mailbox.clear_epoch.load(Ordering::Acquire)
    };
    let deadline = Instant::now() + Duration::from_secs(1);
    while !self.mailbox.try_state(state.clone()) {
      assert!(Instant::now() < deadline);
      thread::yield_now();
    }
  }
  fn activities(&self) -> Vec<Value> {
    self
      .commands
      .lock()
      .unwrap()
      .iter()
      .filter(|c| c["args"]["activity"].is_object())
      .map(|c| c["args"]["activity"].clone())
      .collect()
  }
  fn clears(&self) -> usize {
    self
      .commands
      .lock()
      .unwrap()
      .iter()
      .filter(|c| c["args"]["activity"].is_null())
      .count()
  }
  fn wait(&self, why: &str, mut f: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
      if f() {
        return;
      }
      thread::sleep(Duration::from_millis(10));
    }
    panic!("{why}: {}", self.ui.try_read().unwrap().view.status);
  }
}
impl Drop for OriginalFixture {
  fn drop(&mut self) {
    self.mailbox.stopped.store(true, Ordering::Release);
    self.mailbox.request_clear_with(ClearCause::Stop);
    if let Some(worker) = self.worker.take() {
      worker.join().unwrap();
    }
    let _ = fs::remove_file(&self.path);
  }
}

fn player(sequence: u64, territory: u32) -> AnFfxivPresenceStateV1 {
  let mut raw = AnFfxivPresenceStateV1::default();
  FAKE_ABSENCE.store(false, Ordering::Release);
  unsafe {
    positive_snapshot(
      core::ptr::null_mut(),
      &mut raw,
      size_of::<AnFfxivPresenceStateV1>() as u32
    )
  };
  raw.owner_generation = 1;
  raw.continuity_epoch = 1;
  raw.sample_sequence = sequence;
  raw.sample_age_millis = 120_000; // Upstream does not impose a freshness lease.
  raw.online_status_id = 0;
  raw.loading_state = 1;
  raw.territory_id = territory;
  raw.character_name.fill(0);
  raw.character_name[..5].copy_from_slice(b"Alice");
  raw
}

#[test]
fn original_loading_zero_and_missing_territory_publish_without_a_prior_hold() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("territory", false);
  fixture.wait("startup menu", || fixture.activities().len() == 1);
  assert_eq!(fixture.activities()[0]["details"], "In Menus");
  fixture.send(player(1, 0));
  fixture.wait("loading territory-zero player", || fixture.activities().len() == 2);
  assert_eq!(
    fixture.territory_calls.load(Ordering::Acquire),
    0,
    "territory zero must not be looked up"
  );
  assert_eq!(fixture.activities()[1]["assets"]["large_image"], "li_1");
  assert!(
    fixture.activities()[1]["details"]
      .as_str()
      .unwrap()
      .starts_with("Alice")
  );
  fixture.mode.store(1, Ordering::Release);
  fixture.send(player(2, 777));
  fixture.wait("missing territory fallback", || fixture.activities().len() == 3);
  assert!(
    fixture.activities()[2]["details"]
      .as_str()
      .unwrap()
      .contains("Unknown Territory 777")
  );
  thread::sleep(Duration::from_millis(2_250));
  assert_eq!(fixture.activities().len(), 3);
  assert_eq!(fixture.clears(), 0, "no input/ACK lease or loading-based clear");
}

#[test]
fn original_missing_player_and_update_exceptions_leave_presence_unchanged() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("errors", false);
  fixture.wait("startup", || fixture.activities().len() == 1);
  fixture.send(player(1, 4));
  fixture.wait("visible player", || fixture.activities().len() == 2);
  for (index, mode) in [2, 3].into_iter().enumerate() {
    fixture.mode.store(mode, Ordering::Release);
    fixture.send(player(index as u64 + 2, 5));
    fixture.wait("exception classified", || {
      fixture.ui.try_read().is_some_and(|ui| {
        ui.view.last_sequence == index as u64 + 2 && ui.view.status.contains("last presence unchanged")
      })
    });
    assert_eq!(fixture.activities().len(), 2);
    assert_eq!(fixture.clears(), 0);
  }
  let mut absent = AnFfxivPresenceStateV1::default();
  absent.header = player(10, 0).header;
  absent.owner_generation = 1;
  absent.continuity_epoch = 1;
  absent.sample_sequence = 10;
  absent.observation_kind = OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT;
  absent.observation_provenance = OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING;
  absent.flags = FLAG_PRODUCER_READY | FLAG_LOCAL_CHARACTER_ABSENT;
  fixture.send(absent);
  fixture.wait("no local player", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.status.contains("no local player"))
  });
  thread::sleep(Duration::from_millis(2_200));
  assert_eq!(fixture.activities().len(), 2);
  assert_eq!(fixture.clears(), 0);
  fixture.mode.store(0, Ordering::Release);
  fixture.send(player(11, 6));
  fixture.wait("player recovered after absence", || fixture.activities().len() == 3);
  assert!(
    fixture.activities()[2]["details"]
      .as_str()
      .unwrap()
      .starts_with("Alice")
  );
  assert_eq!(
    fixture.clears(),
    0,
    "a recovered player replaces the held presence directly"
  );
}

#[test]
fn original_dedup_privacy_and_verified_logout_menu_follow_source_branches() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("visibility", true);
  fixture.wait("startup", || fixture.activities().len() == 1);
  fixture.send(player(1, 4));
  fixture.wait("visible player", || fixture.activities().len() == 2);
  thread::sleep(Duration::from_millis(1_100));
  fixture.send(player(2, 4));
  fixture.wait("dedupe", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.status.contains("unchanged presence"))
  });
  assert_eq!(fixture.activities().len(), 2, "no periodic SET of unchanged presence");
  let mut afk = player(3, 4);
  afk.online_status_id = 17;
  fixture.send(afk);
  fixture.wait("AFK hide", || fixture.clears() == 1);
  fixture.send(player(4, 4));
  fixture.wait("unhide", || fixture.activities().len() == 3);
  let mut logout = AnFfxivPresenceStateV1::default();
  logout.header = player(5, 0).header;
  logout.owner_generation = 1;
  logout.continuity_epoch = 2;
  logout.sample_sequence = 5;
  logout.observation_kind = andromeda_ffxiv_api::presence_state::OBSERVATION_KIND_LOGGED_OUT;
  logout.observation_provenance = andromeda_ffxiv_api::presence_state::OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT;
  assert!(upstream::is_logged_out(&logout));
  fixture.send(logout);
  fixture.wait("logout menu", || fixture.activities().len() == 4);
  assert_eq!(fixture.activities()[3]["details"], "In Menus");
  assert_eq!(fixture.clears(), 1, "logout publishes menus rather than a null");
  fixture.mailbox.request_control(ControlRequest::TogglePublishing);
  fixture.wait("consent revoke", || fixture.clears() >= 2);
}

#[test]
fn original_fc_cache_updates_before_exceptions_and_clears_only_on_logout() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("fc-cache", false);
  fixture.wait("startup", || fixture.activities().len() == 1);
  let mut first = player(1, 4);
  first.known |= KNOWN_FREE_COMPANY_TAG;
  first.free_company_tag[..3].copy_from_slice(b"OLD");
  fixture.send(first);
  fixture.wait("FC visible", || fixture.activities().len() == 2);
  let mut failing = player(2, 5);
  failing.known |= KNOWN_FREE_COMPANY_TAG;
  failing.free_company_tag[..3].copy_from_slice(b"NEW");
  fixture.mode.store(2, Ordering::Release);
  fixture.send(failing);
  fixture.wait("FC collected before failed metadata", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 2 && ui.view.status.contains("last presence unchanged"))
  });
  fixture.mode.store(0, Ordering::Release);
  fixture.send(player(3, 5));
  fixture.wait("FC carried through empty projection", || {
    fixture.activities().len() == 3
  });
  assert!(fixture.activities()[2]["details"].as_str().unwrap().contains("«NEW»"));
  let mut logout = AnFfxivPresenceStateV1::default();
  logout.header = player(4, 0).header;
  logout.owner_generation = 1;
  logout.continuity_epoch = 2;
  logout.sample_sequence = 4;
  logout.observation_kind = andromeda_ffxiv_api::presence_state::OBSERVATION_KIND_LOGGED_OUT;
  logout.observation_provenance = andromeda_ffxiv_api::presence_state::OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT;
  fixture.send(logout);
  fixture.wait("logout", || fixture.activities().len() == 4);
  fixture.send(player(5, 4));
  fixture.wait("FC cleared at logout", || fixture.activities().len() == 5);
  assert!(!fixture.activities()[4]["details"].as_str().unwrap().contains("NEW"));
}
