//! Reenter the real exported frame callback during worker metadata collection.
//! The callback lock models serialized render ownership, not native game access.
use super::*;
use std::sync::atomic::AtomicU8;

const NEW_FRAME: u8 = 0;
const REVOKE: u8 = 1;
const STOP: u8 = 2;
const DISABLE_CONSENT: u8 = 3;

unsafe extern "C" fn resolved_territory_snapshot(
  context: *mut c_void,
  output: *mut AnFfxivPresenceStateV1,
  capacity: u32
) -> AnStatus {
  let status = unsafe { fake_snapshot(context, output, capacity) };
  if status == AN_OK {
    // This regression models a publishable ready character, not a transition
    // whose absent territory intentionally keeps the last presence unchanged.
    unsafe { (*output).territory_id = 4 };
  }
  status
}

static OVERLAP_PRESENCE: AnFfxivPresenceStateV1Table = AnFfxivPresenceStateV1Table {
  header: AnHeader {
    struct_size: size_of::<AnFfxivPresenceStateV1Table>() as u32,
    major: PRESENCE_STATE_ABI_MAJOR,
    minor: PRESENCE_STATE_ABI_MINOR
  },
  snapshot: Some(resolved_territory_snapshot)
};

unsafe extern "C" fn overlap_query(
  context: *mut c_void,
  name: AnStr,
  major: u32,
  minor: u32,
  minimum_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  let status = unsafe { fake_query(context, name, major, minor, minimum_size, output) };
  if status == AN_OK &&
    unsafe { std::slice::from_raw_parts(name.ptr, name.len as usize) } == PRESENCE_STATE_NAMESPACE.as_bytes()
  {
    unsafe { *output = (&OVERLAP_PRESENCE as *const AnFfxivPresenceStateV1Table).cast() };
  }
  status
}

#[derive(Clone, Copy)]
struct Callbacks {
  frame: andromeda_abi::AnPluginFrameFn,
  stop: andromeda_abi::AnPluginStopFn,
  context: usize
}

struct FrameOverlap {
  callbacks: Mutex<Option<Callbacks>>,
  enabled: AtomicBool,
  action: AtomicU8,
  frames: AtomicU64,
  actions: AtomicU64,
  config_path: PathBuf,
  config: PluginConfig
}
impl FrameOverlap {
  fn during_mapping(&self) {
    if !self.enabled.load(Ordering::Acquire) {
      return;
    }
    // Every ABI frame/stop invocation, including the test driver's, holds this
    // same lock: never create concurrent &mut PluginSlot views through the ABI.
    let slot = self.callbacks.lock().unwrap();
    let Some(callbacks) = *slot else { return };
    let action = self.action.swap(NEW_FRAME, Ordering::AcqRel);
    if action == DISABLE_CONSENT {
      let mut disabled = self.config.clone();
      disabled.policy.consent_granted = false;
      save(&self.config_path, &disabled).unwrap();
    }
    if action == REVOKE {
      FAKE_STATUS.store(AN_STATUS_REVOKED, Ordering::Release);
    }
    let result = if action == STOP {
      unsafe { (callbacks.stop)(callbacks.context as *mut c_void, 0) }
    } else {
      unsafe { (callbacks.frame)(callbacks.context as *mut c_void, 7, 7) }
    };
    assert_eq!(result, AN_OK);
    self.frames.fetch_add(1, Ordering::AcqRel);
    if action != NEW_FRAME {
      self.actions.fetch_add(1, Ordering::AcqRel);
    }
  }
}

struct OverlappingMetadata(Arc<FrameOverlap>);
impl MetadataProvider for OverlappingMetadata {
  fn world(&mut self, id: u32) -> core::result::Result<WorldInfo, DataClientError> {
    self.0.during_mapping();
    FixtureMetadata.world(id)
  }
  fn territory(&mut self, id: u32) -> core::result::Result<TerritoryInfo, DataClientError> {
    FixtureMetadata.territory(id)
  }
  fn class_job(&mut self, id: u32) -> core::result::Result<ClassJobInfo, DataClientError> {
    FixtureMetadata.class_job(id)
  }
  fn online_status(&mut self, id: u32) -> core::result::Result<OnlineStatusInfo, DataClientError> {
    FixtureMetadata.online_status(id)
  }
}

struct OverlapBackend {
  overlap: Arc<FrameOverlap>,
  commands: Arc<Mutex<Vec<Value>>>,
  finished: Option<Sender<()>>
}
impl WorkerBackend for OverlapBackend {
  fn open_metadata(&mut self, _: u32) -> core::result::Result<Box<dyn MetadataProvider>, MetadataOpenFailure> {
    Ok(Box::new(OverlappingMetadata(self.overlap.clone())))
  }
  fn open_transport(
    &mut self,
    config: TransportConfig
  ) -> core::result::Result<Box<dyn PresenceSink>, TransportFailure> {
    assert!(config.persistent_presence);
    let commands = self.commands.clone();
    DiscordIpc::with_connector(config, move || {
      Ok(Box::new(RevocationStream::new(commands.clone())) as Box<dyn andromeda_richpresence_transport::IpcStream>)
    })
    .map(|transport| Box::new(OwnedIpcSink { transport }) as Box<dyn PresenceSink>)
    .map_err(|error| classify_transport_error(&error))
  }
}
impl Drop for OverlapBackend {
  fn drop(&mut self) {
    if let Some(done) = self.finished.take() {
      let _ = done.send(());
    }
  }
}

struct Fixture {
  // Keep the host address retained by PluginSlot alive through worker shutdown.
  _host: Box<AnHostV1>,
  overlap: Arc<FrameOverlap>,
  commands: Arc<Mutex<Vec<Value>>>,
  finished: Receiver<()>
}
impl Fixture {
  fn new(name: &str) -> Self {
    FAKE_STATUS.store(AN_OK, Ordering::Release);
    FAKE_ABSENCE.store(false, Ordering::Release);
    FAKE_SEQUENCE.store(1, Ordering::Release);
    FAKE_AGE.store(0, Ordering::Release);
    FAKE_OWNER.store(4, Ordering::Release);
    FAKE_CONTINUITY.store(2, Ordering::Release);
    FAKE_NAME_BOB.store(false, Ordering::Release);
    COMMAND_OPEN_SETTINGS.store(false, Ordering::Release);
    let config_path = std::env::temp_dir().join(format!("andromeda-frame-overlap-{name}-{}.json", std::process::id()));
    let mut config = PluginConfig::default();
    config.app_id = "12345678901234567".to_owned();
    config.policy.consent_granted = true;
    config.policy.detail_template = "{playername}".to_owned();
    config.policy.hide_entirely_when_afk = false;
    config.policy.hide_in_cutscene = false;
    save(&config_path, &config).unwrap();
    let overlap = Arc::new(FrameOverlap {
      callbacks: Mutex::new(None),
      enabled: AtomicBool::new(true),
      action: AtomicU8::new(NEW_FRAME),
      frames: AtomicU64::new(0),
      actions: AtomicU64::new(0),
      config_path: config_path.clone(),
      config
    });
    let commands = Arc::new(Mutex::new(Vec::new()));
    let (done_tx, finished) = channel();
    install_test_worker_setup(TestWorkerSetup {
      legacy_policy: false,
      config_path,
      backend: Box::new(OverlapBackend {
        overlap: overlap.clone(),
        commands: commands.clone(),
        finished: Some(done_tx)
      })
    });
    let host = Box::new(AnHostV1 {
      header: AnHeader {
        struct_size: size_of::<AnHostV1>() as u32,
        major: 1,
        minor: 0
      },
      session_context: core::ptr::null_mut(),
      log: None,
      query_interface: Some(overlap_query)
    });
    let mut descriptor = AnPluginV1::default();
    assert_eq!(
      unsafe {
        andromeda_plugin_entry(
          1,
          (&*host as *const AnHostV1).cast(),
          (&mut descriptor as *mut AnPluginV1).cast(),
          size_of::<AnPluginV1>() as u32
        )
      },
      AN_OK
    );
    assert_eq!(
      unsafe { descriptor.start.unwrap()(descriptor.plugin_context, &*host) },
      AN_OK
    );
    *overlap.callbacks.lock().unwrap() = Some(Callbacks {
      frame: descriptor.frame.unwrap(),
      stop: descriptor.stop.unwrap(),
      context: descriptor.plugin_context as usize
    });
    let fixture = Self {
      _host: host,
      overlap,
      commands,
      finished
    };
    fixture.wait("startup menu", || fixture.activities().len() == 1);
    fixture
  }
  fn frame(&self) {
    let slot = self.overlap.callbacks.lock().unwrap();
    let callbacks = slot.unwrap();
    assert_eq!(
      unsafe { (callbacks.frame)(callbacks.context as *mut c_void, 1, 1) },
      AN_OK
    );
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
  fn wait(&self, why: &str, mut predicate: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
      if predicate() {
        return;
      }
      thread::sleep(Duration::from_millis(5));
    }
    panic!(
      "{why}; overlapped frames={}, activities={:?}",
      self.overlap.frames.load(Ordering::Acquire),
      self.activities()
    );
  }
}
impl Drop for Fixture {
  fn drop(&mut self) {
    self.overlap.enabled.store(false, Ordering::Release);
    {
      let callbacks = self.overlap.callbacks.lock().unwrap_or_else(|error| error.into_inner());
      if let Some(callbacks) = *callbacks {
        unsafe { (callbacks.stop)(callbacks.context as *mut c_void, 0) };
      }
    }
    let completed = self.finished.recv_timeout(Duration::from_secs(4)).is_ok();
    if !thread::panicking() {
      assert!(completed, "worker must finish before the next test's fake host state");
    }
    let _ = fs::remove_file(&self.overlap.config_path);
  }
}

#[test]
fn exported_frames_during_each_metadata_mapping_do_not_starve_character_publication() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let fixture = Fixture::new("progress");
  assert_eq!(fixture.activities()[0]["details"], "In Menus");
  fixture.frame();
  fixture.wait("ready character must replace menus despite render overlap", || {
    fixture.activities().len() >= 2
  });
  assert_eq!(fixture.activities()[1]["details"], "Alice");
  fixture.wait("repeated overlap must continue", || {
    fixture.overlap.frames.load(Ordering::Acquire) >= 12
  });
  assert_eq!(
    FAKE_SEQUENCE.load(Ordering::Acquire),
    1,
    "new render frames need not be new native samples"
  );
  assert_eq!(
    fixture.activities().len(),
    2,
    "unchanged character activity still deduplicates"
  );
  assert_eq!(fixture.clears(), 0);
  eprintln!(
    "UPSTREAM_RENDER_OVERLAP_BODY_DONE exported-frame -> metadata-overlap -> IPC player SET; duplicate native sample deduped"
  );
}

#[test]
fn overlapping_mapping_keeps_host_revocation_and_stop_as_publication_fences() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  for (name, action) in [("revocation", REVOKE), ("stop", STOP)] {
    let fixture = Fixture::new(name);
    fixture.overlap.action.store(action, Ordering::Release);
    fixture.frame();
    fixture.wait("control must run inside metadata mapping", || {
      fixture.overlap.actions.load(Ordering::Acquire) == 1
    });
    fixture.wait("control must clear menus", || fixture.clears() >= 1);
    thread::sleep(Duration::from_millis(75));
    assert_eq!(
      fixture.activities().len(),
      1,
      "interrupted mapping must not publish a player"
    );
  }
}

#[test]
fn overlapping_mapping_keeps_on_disk_consent_revocation_as_a_publication_fence() {
  let _guard = E2E_LOCK.lock().unwrap_or_else(|error| error.into_inner());
  let fixture = Fixture::new("consent");
  fixture.overlap.action.store(DISABLE_CONSENT, Ordering::Release);
  fixture.frame();
  fixture.wait("consent revocation inside metadata", || {
    fixture.overlap.actions.load(Ordering::Acquire) == 1
  });
  fixture.wait("revocation must clear menus", || fixture.clears() >= 1);
  thread::sleep(Duration::from_millis(75));
  assert_eq!(
    fixture.activities().len(),
    1,
    "disabled consent must block the completed player mapping"
  );
}
