use super::*;

#[test]
fn exhausted_ingress_revision_fails_closed() {
  let mailbox = Mailbox::new();
  mailbox.ingress_revision.store(u64::MAX, Ordering::Release);
  assert!(mailbox.begin_ingress(Instant::now()).is_none());
  assert_eq!(mailbox.clear_epoch.load(Ordering::Acquire), 1);
}

struct WorkerFixture {
  mailbox: Arc<Mailbox>,
  ui: Arc<UiSync>,
  commands: Arc<Mutex<Vec<Value>>>,
  gate: Arc<MetadataGate>,
  mode: Arc<AtomicI32>,
  ack_sets: Arc<AtomicBool>,
  worker: Option<JoinHandle<()>>,
  path: PathBuf
}

struct SilenceMetadata {
  blocking: BlockingMetadata,
  mode: Arc<AtomicI32>
}

impl MetadataProvider for SilenceMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    self.blocking.world(id)
  }
  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    match self.mode.load(Ordering::Acquire) {
      1 => Err(DataClientError::MissingRow),
      2 => Err(DataClientError::Schema),
      _ => self.blocking.territory(id)
    }
  }
  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    self.blocking.class_job(id)
  }
  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    self.blocking.online_status(id)
  }
}

struct SilenceBackend {
  gate: Arc<MetadataGate>,
  mode: Arc<AtomicI32>,
  commands: Arc<Mutex<Vec<Value>>>,
  ack_sets: Arc<AtomicBool>
}

struct AckControlledStream {
  inner: RevocationStream,
  ack_sets: Arc<AtomicBool>
}

impl Read for AckControlledStream {
  fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
    self.inner.read(bytes)
  }
}

impl Write for AckControlledStream {
  fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
    let previous_count = self.inner.commands.lock().unwrap().len();
    let result = self.inner.write(bytes);
    if !self.ack_sets.load(Ordering::Acquire) &&
      self.inner.commands.lock().unwrap().len() > previous_count &&
      self
        .inner
        .commands
        .lock()
        .unwrap()
        .last()
        .is_some_and(|c| c["args"]["activity"].is_object())
    {
      self.inner.inbound.clear();
    }
    result
  }
  fn flush(&mut self) -> io::Result<()> {
    self.inner.flush()
  }
}

impl WorkerBackend for SilenceBackend {
  fn open_metadata(&mut self, _: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(SilenceMetadata {
      blocking: BlockingMetadata {
        inner: FixtureMetadata,
        gate: Arc::clone(&self.gate)
      },
      mode: Arc::clone(&self.mode)
    }))
  }
  fn open_transport(
    &mut self,
    mut config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    let commands = Arc::clone(&self.commands);
    let ack_sets = Arc::clone(&self.ack_sets);
    config.io_timeout = Duration::from_millis(100);
    DiscordIpc::with_connector(config, move || {
      Ok(Box::new(AckControlledStream {
        inner: RevocationStream::new(Arc::clone(&commands)),
        ack_sets: Arc::clone(&ack_sets)
      }) as Box<dyn andromeda_richpresence_transport::IpcStream>)
    })
    .map(|transport| Box::new(OwnedIpcSink { transport }) as Box<dyn PresenceSink>)
    .map_err(|error| classify_transport_error(&error))
  }
}

impl WorkerFixture {
  fn new(name: &str, hide_afk: bool) -> Self {
    let path = std::env::temp_dir().join(format!("andromeda-silence-{name}-{}.json", std::process::id()));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.snapshot_max_age_seconds = 60;
    config.policy.hide_entirely_when_afk = hide_afk;
    config.policy.detail_template = "{playername}".to_owned();
    save(&path, &config).unwrap();
    Self {
      mailbox: Arc::new(Mailbox::new()),
      ui: Arc::new(UiSync::new(config)),
      commands: Arc::new(Mutex::new(Vec::new())),
      gate: Arc::new(MetadataGate {
        block_next: AtomicBool::new(false),
        started: Mutex::new(None),
        release: Mutex::new(None)
      }),
      mode: Arc::new(AtomicI32::new(0)),
      ack_sets: Arc::new(AtomicBool::new(true)),
      worker: None,
      path
    }
  }

  fn start(&mut self) {
    let mailbox = Arc::clone(&self.mailbox);
    let ui = Arc::clone(&self.ui);
    let path = self.path.clone();
    let backend = SilenceBackend {
      gate: Arc::clone(&self.gate),
      mode: Arc::clone(&self.mode),
      commands: Arc::clone(&self.commands),
      ack_sets: Arc::clone(&self.ack_sets)
    };
    self.worker = Some(thread::spawn(move || {
      worker_loop(mailbox, ui, Box::new(backend), Some(path))
    }));
  }

  fn ready(&self, sequence: u64) {
    let mut value = AnFfxivPresenceStateV1::default();
    FAKE_ABSENCE.store(false, Ordering::Release);
    FAKE_SEQUENCE.store(sequence, Ordering::Release);
    unsafe {
      positive_snapshot(
        core::ptr::null_mut(),
        &mut value,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    };
    value.online_status_id = 0;
    value.sample_age_millis = 0;
    assert!(self.mailbox.try_state(OwnedState {
      value,
      received_at: Instant::now(),
      captured_at: unix_seconds(),
      clear_epoch: self.mailbox.clear_epoch.load(Ordering::Acquire)
    }));
  }

  fn counts(&self) -> (usize, usize) {
    let commands = self.commands.lock().unwrap();
    (
      commands.iter().filter(|c| c["args"]["activity"].is_object()).count(),
      commands.iter().filter(|c| c["args"]["activity"].is_null()).count()
    )
  }

  fn wait(&self, stage: &str, mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
      if predicate() {
        return;
      }
      thread::sleep(Duration::from_millis(10));
    }
    panic!(
      "{stage}: counts {:?}; status {}",
      self.counts(),
      self.ui.try_read().unwrap().view.status
    );
  }

  fn pause_next_mapping(&self) -> (Receiver<()>, Sender<()>) {
    let (entered_tx, entered_rx) = channel();
    let (release_tx, release_rx) = channel();
    *self.gate.started.lock().unwrap() = Some(entered_tx);
    *self.gate.release.lock().unwrap() = Some(release_rx);
    self.gate.block_next.store(true, Ordering::Release);
    (entered_rx, release_tx)
  }
}

impl Drop for WorkerFixture {
  fn drop(&mut self) {
    self.mailbox.stopped.store(true, Ordering::Release);
    self.mailbox.request_clear_with(ClearCause::Stop);
    if let Some(worker) = self.worker.take() {
      let _ = worker.join();
    }
    let _ = fs::remove_file(&self.path);
  }
}

#[test]
fn worker_silence_survives_receipt_deadline_recovers_and_reholds_without_absence() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("rehold", false);
  let (entered, release) = fixture.pause_next_mapping();
  fixture.ready(1);
  fixture.start();
  entered.recv_timeout(Duration::from_secs(2)).unwrap();
  // Publication is deliberately later than callback receipt: the plugin's
  // old input timer would clear before transport silence activation.
  thread::sleep(Duration::from_millis(450));
  release.send(()).unwrap();
  wait_until(|| fixture.counts().0 == 1);
  thread::sleep(Duration::from_millis(2_250));
  assert_eq!(fixture.counts(), (1, 0));
  assert!(
    !fixture
      .ui
      .try_read()
      .unwrap()
      .view
      .status
      .contains("cause: input-lease")
  );

  fixture.ready(2);
  wait_until(|| fixture.counts().0 == 2);
  thread::sleep(Duration::from_millis(2_250));
  assert_eq!(fixture.counts(), (2, 0));
  let commands = fixture.commands.lock().unwrap();
  assert_eq!(commands[0]["args"]["activity"], commands[1]["args"]["activity"]);
  drop(commands);
  fixture.mailbox.request_clear_with(ClearCause::FrameNotReady);
  wait_until(|| fixture.counts().1 == 1);
  assert_eq!(fixture.counts(), (2, 1));
}

#[test]
fn worker_coalesces_callback_burst_and_does_not_treat_blocked_mapping_as_silence() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("burst", false);
  let (entered, release) = fixture.pause_next_mapping();
  fixture.ready(1);
  fixture.start();
  entered.recv_timeout(Duration::from_secs(2)).unwrap();
  // More callbacks than worker iterations must replace the pending envelope,
  // not fill a marker channel and request a clear on normal frame cadence.
  for sequence in 2..=40 {
    fixture.ready(sequence);
  }
  assert_eq!(fixture.mailbox.clear_epoch.load(Ordering::Acquire), 0);
  release.send(()).unwrap();
  fixture.wait("burst published", || fixture.counts().0 == 1);
  fixture.wait("burst consumed", || {
    fixture.ui.try_read().is_some_and(|ui| ui.view.last_sequence == 40)
  });
  assert_eq!(fixture.counts(), (1, 0));
  thread::sleep(Duration::from_millis(2_150));
  assert_eq!(fixture.counts(), (1, 0));

  let (entered, release) = fixture.pause_next_mapping();
  fixture.ready(41);
  entered.recv_timeout(Duration::from_secs(2)).unwrap();
  // This ingress must reach transport even though worker progress stopped.
  fixture.ready(42);
  fixture.wait("blocked recovery expires", || fixture.counts().1 >= 1);
  assert_eq!(fixture.counts().0, 1);
  fixture.mailbox.request_clear_with(ClearCause::FrameNotReady);
  release.send(()).unwrap();
  thread::sleep(Duration::from_millis(150));
  assert_eq!(
    fixture.counts().0,
    1,
    "hard clear must fence both queued and mapped work"
  );
}

#[test]
fn silence_never_bypasses_privacy_or_territory_error_clears() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  {
    let mut fixture = WorkerFixture::new("privacy", true);
    fixture.ready(1);
    fixture.start();
    fixture.wait("privacy visible ready", || fixture.counts().0 == 1);
    fixture.wait("privacy finite expiry", || fixture.counts().1 >= 1);
    assert_eq!(fixture.counts().0, 1);
  }
  for mode in [1, 2] {
    let mut fixture = WorkerFixture::new("metadata", false);
    fixture.ready(1);
    fixture.start();
    fixture.wait("metadata initial ready", || fixture.counts().0 == 1);
    thread::sleep(Duration::from_millis(2_150));
    assert_eq!(fixture.counts(), (1, 0));
    fixture.mode.store(mode, Ordering::Release);
    fixture.ready(2);
    fixture.wait("metadata hard clear", || fixture.counts().1 >= 1);
    assert_eq!(
      fixture.counts().0,
      1,
      "silence-only hold must not acquire territory deferral"
    );
  }
}

#[test]
fn duplicate_callbacks_refresh_without_fabricating_sequence_or_publication() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("duplicate", false);
  fixture.ready(1);
  fixture.start();
  fixture.wait("initial duplicate source", || fixture.counts().0 == 1);
  for _ in 0..7 {
    thread::sleep(Duration::from_millis(190));
    fixture.ready(1);
  }
  fixture.wait("duplicate validated", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.status.contains("silence permission refreshed"))
  });
  thread::sleep(Duration::from_millis(2_200));
  assert_eq!(fixture.counts(), (1, 0));
}

#[test]
fn unacknowledged_publication_expires_instead_of_silence_holding() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("no-ack", false);
  fixture.ack_sets.store(false, Ordering::Release);
  fixture.ready(1);
  fixture.start();
  fixture.wait("unacknowledged SET", || fixture.counts().0 >= 1);
  fixture.wait("unacknowledged null", || fixture.counts().1 >= 1);
  assert!(
    !fixture
      .ui
      .try_read()
      .unwrap()
      .view
      .status
      .contains("silence permission refreshed")
  );
}

#[test]
fn callback_admission_bounds_hold_before_worker_can_validate_the_input() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("before-validation", false);
  fixture.ready(1);
  fixture.start();
  fixture.wait("ready before paused validation", || fixture.counts().0 == 1);
  thread::sleep(Duration::from_millis(2_150));
  assert_eq!(fixture.counts(), (1, 0));

  let (entered, release) = hold::install_after_take_pause();
  let mut value = AnFfxivPresenceStateV1::default();
  FAKE_ABSENCE.store(true, Ordering::Release);
  FAKE_SEQUENCE.store(2, Ordering::Release);
  unsafe {
    fake_snapshot(
      core::ptr::null_mut(),
      &mut value,
      size_of::<AnFfxivPresenceStateV1>() as u32
    )
  };
  FAKE_ABSENCE.store(false, Ordering::Release);
  assert!(fixture.mailbox.try_absence(OwnedState {
    value,
    received_at: Instant::now(),
    captured_at: 0,
    clear_epoch: fixture.mailbox.clear_epoch.load(Ordering::Acquire)
  }));
  entered.recv_timeout(Duration::from_secs(1)).unwrap();
  // The worker has not validated or admitted this input itself. Callback-time
  // fencing alone must terminate indefinite hold and bound recovery.
  let deadline = Instant::now() + Duration::from_millis(2_600);
  while fixture.counts().1 == 0 && Instant::now() < deadline {
    thread::sleep(Duration::from_millis(10));
  }
  assert!(
    fixture.counts().1 >= 1,
    "callback must clear before the worker's pause times out"
  );
  release.send(()).unwrap();
  thread::sleep(Duration::from_millis(100));
  assert_eq!(fixture.counts().0, 1);
}

#[test]
fn missing_character_callback_burst_coalesces_without_clearing_prior_activity() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let mut fixture = WorkerFixture::new("absence-burst", false);
  fixture.ready(1);
  fixture.start();
  fixture.wait("ready before absence burst", || fixture.counts().0 == 1);
  fixture.wait("ACK before absence burst", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.status.contains("prior activity ACK sequence: 1"))
  });
  let (entered, release) = hold::install_after_take_pause();
  for sequence in 2..=25 {
    let mut value = AnFfxivPresenceStateV1::default();
    FAKE_ABSENCE.store(true, Ordering::Release);
    FAKE_SEQUENCE.store(sequence, Ordering::Release);
    unsafe {
      fake_snapshot(
        core::ptr::null_mut(),
        &mut value,
        size_of::<AnFfxivPresenceStateV1>() as u32
      )
    };
    FAKE_ABSENCE.store(false, Ordering::Release);
    value.sample_age_millis = 0;
    let accepted = fixture.mailbox.try_absence(OwnedState {
      value,
      received_at: Instant::now(),
      captured_at: 0,
      clear_epoch: fixture.mailbox.clear_epoch.load(Ordering::Acquire)
    });
    assert!(
      accepted,
      "absence sequence {sequence}, clear epoch {}",
      fixture.mailbox.clear_epoch.load(Ordering::Acquire)
    );
    if sequence == 2 {
      entered.recv_timeout(Duration::from_secs(1)).unwrap();
    }
  }
  assert_eq!(fixture.mailbox.clear_epoch.load(Ordering::Acquire), 0);
  release.send(()).unwrap();
  fixture.wait("latest absence retained", || {
    fixture
      .ui
      .try_read()
      .is_some_and(|ui| ui.view.last_sequence == 25 && ui.view.status.contains("retained existing activity"))
  });
  thread::sleep(Duration::from_millis(2_150));
  assert_eq!(fixture.counts(), (1, 0));
}
