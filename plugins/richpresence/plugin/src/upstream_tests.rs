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
      4 => Ok(TerritoryInfo {
        id,
        name: format!("Territory {id}"),
        place_name: format!("Place {id}"),
        loading_image_id: if id == 4 { 7 } else { 8 }
      }),
      5 => Err(DataClientError::Schema),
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
    Self::with_cutscene_policy(name, hide_afk, true)
  }

  fn with_cutscene_policy(name: &str, hide_afk: bool, hide_cutscene: bool) -> Self {
    let path = std::env::temp_dir().join(format!("andromeda-upstream-{name}-{}.json", std::process::id()));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.detail_template = "{playername} | {location} | {fc}".to_owned();
    config.policy.hide_entirely_when_afk = hide_afk;
    config.policy.hide_in_cutscene = hide_cutscene;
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
fn partial_conditions_publish_with_required_loading_image_and_unknown_identity() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::with_cutscene_policy("recovered33", false, false);
  fixture.wait("startup menu", || fixture.activities().len() == 1);
  let mut raw = player(1, 132);
  raw.known &= !(KNOWN_CONDITIONS | KNOWN_CONTENT_ID | KNOWN_CURRENT_WORLD | KNOWN_HOME_WORLD | KNOWN_FREE_COMPANY_TAG);
  raw.known |= KNOWN_DUTY_CONDITION | KNOWN_CUTSCENE_CONDITIONS;
  fixture.send(raw);
  fixture.wait("recovered activity", || fixture.activities().len() == 2);
  let activity = &fixture.activities()[1];
  assert_eq!(activity["assets"]["large_image"], "li_7");
  assert!(activity["details"].as_str().unwrap().contains("Alice | Fixture Place"));
  assert_eq!(fixture.clears(), 0);
  println!("RECOVERED_33_PLUGIN_ACTIVITY_BODY_DONE conditions=partial image=required unknown_identity=preserved");
}

#[test]
fn unavailable_initial_territory_keeps_menus_until_a_nonzero_row_resolves() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("territory", false);
  fixture.wait("startup menu", || fixture.activities().len() == 1);
  assert_eq!(fixture.activities()[0]["details"], "In Menus");
  fixture.send(player(1, 0));
  fixture.wait("territory-zero observation processed", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 1 && ui.view.status.contains("territory unavailable"))
  });
  assert_eq!(
    fixture.territory_calls.load(Ordering::Acquire),
    0,
    "territory zero must not be looked up"
  );
  assert_eq!(
    fixture.activities().len(),
    1,
    "no empty territory player activity on initial login"
  );
  fixture.mode.store(1, Ordering::Release);
  fixture.send(player(2, 777));
  fixture.wait("missing territory row processed", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 2 && ui.view.status.contains("territory unavailable"))
  });
  assert_eq!(fixture.activities().len(), 1, "no invented Unknown Territory activity");
  fixture.mode.store(4, Ordering::Release);
  fixture.send(player(3, 4));
  fixture.wait("resolved loading territory player", || fixture.activities().len() == 2);
  assert_eq!(fixture.activities()[1]["assets"]["large_image"], "li_7");
  assert!(
    fixture.activities()[1]["details"]
      .as_str()
      .unwrap()
      .contains("Alice | Place 4")
  );
  thread::sleep(Duration::from_millis(2_250));
  assert_eq!(fixture.activities().len(), 2);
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

#[test]
fn territory_transition_preserves_activity_assets_and_timestamp_until_a_real_destination() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("territory-transition", false);
  fixture.mode.store(4, Ordering::Release);
  fixture.wait("startup menu", || fixture.activities().len() == 1);
  fixture.send(player(1, 4));
  fixture.wait("established territory", || fixture.activities().len() == 2);
  let previous = fixture.activities()[1].clone();
  assert!(previous["details"].as_str().unwrap().contains("Place 4"));
  assert_eq!(previous["assets"]["large_image"], "li_7");
  assert!(previous["timestamps"]["start"].is_number());
  // Make any accidental transition-time clock reset observable.
  thread::sleep(Duration::from_millis(1_100));

  let mut unknown = player(3, 999);
  unknown.known &= !KNOWN_TERRITORY;
  for raw in [player(2, 0), unknown, player(4, 0)] {
    let sequence = raw.sample_sequence;
    fixture.send(raw);
    fixture.wait("unavailable territory observation processed", || {
      fixture
        .ui
        .try_read()
        .is_some_and(|ui| ui.view.last_sequence == sequence)
    });
    thread::sleep(Duration::from_millis(50));
    assert_eq!(
      fixture.activities(),
      vec![fixture.activities()[0].clone(), previous.clone()]
    );
    assert_eq!(fixture.clears(), 0);
  }
  fixture.mode.store(1, Ordering::Release);
  fixture.send(player(5, 777));
  fixture.wait("missing territory row processed", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 5 && ui.view.status.contains("territory unavailable"))
  });
  thread::sleep(Duration::from_millis(2_100));
  assert_eq!(
    fixture.activities().len(),
    2,
    "no empty/unknown territory publication or lease expiry"
  );
  assert_eq!(fixture.activities()[1], previous);
  assert_eq!(fixture.clears(), 0);

  fixture.mode.store(4, Ordering::Release);
  fixture.send(player(6, 4));
  fixture.wait("same territory recovery", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 6 && ui.view.status.contains("unchanged presence"))
  });
  assert_eq!(
    fixture.activities().len(),
    2,
    "transient zero must not reset the zone timestamp"
  );
  fixture.send(player(7, 5));
  fixture.wait("real destination", || fixture.activities().len() == 3);
  let destination = fixture.activities()[2].clone();
  assert!(destination["details"].as_str().unwrap().contains("Place 5"));
  assert_eq!(destination["assets"]["large_image"], "li_8");
  assert!(destination["timestamps"]["start"].as_i64().unwrap() > previous["timestamps"]["start"].as_i64().unwrap());
  eprintln!(
    "TERRITORY_RETENTION_BODY_DONE A -> zero/unknown/missing-row -> A deduped -> B; assets/time stable until B"
  );
}

#[test]
fn unavailable_territory_does_not_bypass_afk_or_cutscene_hiding() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("territory-privacy", true);
  fixture.wait("startup", || fixture.activities().len() == 1);
  fixture.send(player(1, 4));
  fixture.wait("visible", || fixture.activities().len() == 2);
  let mut afk = player(2, 0);
  afk.online_status_id = 17;
  fixture.send(afk);
  fixture.wait("AFK still hides without territory", || fixture.clears() == 1);
  fixture.send(player(3, 0));
  fixture.wait("unavailable must not resurrect cleared activity", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 3 && ui.view.status.contains("territory unavailable"))
  });
  assert_eq!(fixture.activities().len(), 2);
  fixture.send(player(4, 4));
  fixture.wait("valid territory unhides", || fixture.activities().len() == 3);
  let mut cutscene = player(5, 0);
  cutscene.condition_flags[Conditions::WATCHING_CUTSCENE_OFFSET] = 1;
  fixture.send(cutscene);
  fixture.wait("cutscene still hides without territory", || fixture.clears() == 2);
}

#[test]
fn unavailable_territory_cannot_restore_old_location_after_logout_or_consent_revocation() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let fixture = OriginalFixture::new("territory-lifecycle", false);
  fixture.mode.store(4, Ordering::Release);
  fixture.wait("startup", || fixture.activities().len() == 1);
  fixture.send(player(1, 4));
  fixture.wait("territory A", || fixture.activities().len() == 2);
  let mut logout = AnFfxivPresenceStateV1::default();
  logout.header = player(2, 0).header;
  logout.owner_generation = 1;
  logout.continuity_epoch = 2;
  logout.sample_sequence = 2;
  logout.observation_kind = andromeda_ffxiv_api::presence_state::OBSERVATION_KIND_LOGGED_OUT;
  logout.observation_provenance = andromeda_ffxiv_api::presence_state::OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT;
  fixture.send(logout);
  fixture.wait("logout menus", || fixture.activities().len() == 3);
  fixture.send(player(3, 0));
  fixture.wait("unavailable after logout", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 3 && ui.view.status.contains("territory unavailable"))
  });
  assert_eq!(fixture.activities().len(), 3);
  assert_eq!(fixture.activities()[2]["details"], "In Menus");
  fixture.send(player(4, 5));
  fixture.wait("new session territory B", || fixture.activities().len() == 4);
  fixture.mailbox.request_control(ControlRequest::TogglePublishing);
  fixture.wait("consent revoked", || fixture.clears() >= 1);
  fixture.mailbox.request_control(ControlRequest::TogglePublishing);
  fixture.wait("consent restored to menus", || fixture.activities().len() == 5);
  fixture.send(player(5, 0));
  fixture.wait("unavailable after consent restore", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 5 && ui.view.status.contains("territory unavailable"))
  });
  assert_eq!(
    fixture.activities().len(),
    5,
    "no cached location is republished after clear"
  );
  assert_eq!(fixture.activities()[4]["details"], "In Menus");
}
