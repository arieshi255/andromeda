use super::*;

static FIXTURE_INTERFACE_AVAILABLE: AtomicBool = AtomicBool::new(true);
static FIXTURE_INTERFACE_CALLS: AtomicU64 = AtomicU64::new(0);
static FIXTURE_FACTORY_PREPARES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
enum HookInstall {
  Succeed,
  ReturnError,
  Panic
}

#[repr(C)]
struct FixtureInterfaceV1 {
  header: AnHeader,
  callback: Option<unsafe extern "C" fn(*mut c_void, *mut u64) -> AnStatus>
}

unsafe extern "C" fn fixture_callback(context: *mut c_void, output: *mut u64) -> AnStatus {
  let Ok(session_id) = crate::plugins::loader::checked_session_id(context) else {
    return AN_STATUS_REVOKED;
  };
  if !FIXTURE_INTERFACE_AVAILABLE.load(Ordering::Acquire) {
    return AN_STATUS_NOT_READY;
  }
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *output = session_id + 7;
  }
  FIXTURE_INTERFACE_CALLS.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn fixture_callback_v2(context: *mut c_void, output: *mut u64) -> AnStatus {
  let Ok(session_id) = crate::plugins::loader::checked_session_id(context) else {
    return AN_STATUS_REVOKED;
  };
  if !FIXTURE_INTERFACE_AVAILABLE.load(Ordering::Acquire) {
    return AN_STATUS_NOT_READY;
  }
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *output = session_id + 8;
  }
  AN_OK
}

static FIXTURE_INTERFACE_TABLE: FixtureInterfaceV1 = FixtureInterfaceV1 {
  header: AnHeader {
    struct_size: size_of::<FixtureInterfaceV1>() as u32,
    major: 7,
    minor: 2
  },
  callback: Some(fixture_callback)
};

static FIXTURE_INTERFACE_TABLE_V2: FixtureInterfaceV1 = FixtureInterfaceV1 {
  header: AnHeader {
    struct_size: size_of::<FixtureInterfaceV1>() as u32,
    major: 8,
    minor: 1
  },
  callback: Some(fixture_callback_v2)
};

static FIXTURE_INTERFACE_TABLE_MALFORMED: FixtureInterfaceV1 = FixtureInterfaceV1 {
  header: AnHeader {
    struct_size: size_of::<FixtureInterfaceV1>() as u32,
    major: 99,
    minor: 0
  },
  callback: Some(fixture_callback_v2)
};

static FIXTURE_INTERFACE_TABLE_RACE: FixtureInterfaceV1 = FixtureInterfaceV1 {
  header: AnHeader {
    struct_size: size_of::<FixtureInterfaceV1>() as u32,
    major: 10,
    minor: 0
  },
  callback: Some(fixture_callback_v2)
};

struct FixtureInterfaceProvider {
  sessions: Arc<dyn SessionAccess>,
  pointer: usize,
  revoke_before_validation: bool
}

impl InterfaceProvider for FixtureInterfaceProvider {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    if self.revoke_before_validation {
      let session = crate::plugins::loader::session::lookup_session(context).ok_or(AN_STATUS_REVOKED)?;
      session.revoke();
    }
    self.sessions.validate(context)?;
    if !FIXTURE_INTERFACE_AVAILABLE.load(Ordering::Acquire) {
      return Err(AN_STATUS_NOT_READY);
    }
    unsafe { InterfaceTable::from_raw(self.pointer as *const c_void) }
  }
}

struct FixtureAdapter {
  identity: BuildIdentity,
  provider: Arc<FixtureInterfaceProvider>,
  provider_v2: Arc<FixtureInterfaceProvider>,
  malformed_provider: Arc<FixtureInterfaceProvider>,
  race_provider: Arc<FixtureInterfaceProvider>,
  hook_install: HookInstall,
  hook_calls: Arc<AtomicU64>,
  deactivate_calls: Arc<AtomicU64>
}

struct FixtureFactory {
  adapter: Arc<FixtureAdapter>
}

impl AdapterFactory for FixtureFactory {
  fn id(&self) -> &GameId {
    &self.adapter.identity.game_id
  }

  fn prepare(&self, _observation: &ProcessObservation, _services: &AdapterServices) -> ProbeResult {
    FIXTURE_FACTORY_PREPARES.fetch_add(1, Ordering::Relaxed);
    ProbeResult::Verified(self.adapter.clone())
  }
}

impl ActiveAdapter for FixtureAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id) &&
      requirement
        .version
        .as_ref()
        .is_none_or(|version| version == &self.identity.version) &&
      requirement
        .fingerprint
        .as_ref()
        .is_none_or(|fingerprint| fingerprint == &self.identity.fingerprint)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![
      InterfacePublication {
        namespace: "fixture.sandbox.table".to_string(),
        major: 7,
        provider: self.provider.clone()
      },
      InterfacePublication {
        namespace: "fixture.sandbox.table".to_string(),
        major: 8,
        provider: self.provider_v2.clone()
      },
      InterfacePublication {
        namespace: "fixture.sandbox.malformed".to_string(),
        major: 9,
        provider: self.malformed_provider.clone()
      },
      InterfacePublication {
        namespace: "fixture.sandbox.race".to_string(),
        major: 10,
        provider: self.race_provider.clone()
      },
    ]
  }

  fn deactivate(&self) {
    FIXTURE_INTERFACE_AVAILABLE.store(false, Ordering::Release);
    self.deactivate_calls.fetch_add(1, Ordering::AcqRel);
  }

  fn install_hooks(&self) -> Result<(), AnStatus> {
    self.hook_calls.fetch_add(1, Ordering::AcqRel);
    match self.hook_install {
      HookInstall::Succeed => Ok(()),
      HookInstall::ReturnError => Err(AN_STATUS_FAULT),
      HookInstall::Panic => panic!("fixture hook installer panic")
    }
  }
}

fn fixture_adapter(hook_install: HookInstall) -> (Arc<FixtureAdapter>, Arc<AtomicU64>, Arc<AtomicU64>) {
  let sessions = crate::plugins::session_access();
  let hook_calls = Arc::new(AtomicU64::new(0));
  let deactivate_calls = Arc::new(AtomicU64::new(0));
  let adapter = Arc::new(FixtureAdapter {
    identity: BuildIdentity {
      game_id: GameId::new("fixture.sandbox").unwrap(),
      version: String::from("season-blue"),
      fingerprint: String::from("fixture-digest")
    },
    provider: Arc::new(FixtureInterfaceProvider {
      sessions: sessions.clone(),
      pointer: (&FIXTURE_INTERFACE_TABLE as *const FixtureInterfaceV1) as usize,
      revoke_before_validation: false
    }),
    provider_v2: Arc::new(FixtureInterfaceProvider {
      sessions: sessions.clone(),
      pointer: (&FIXTURE_INTERFACE_TABLE_V2 as *const FixtureInterfaceV1) as usize,
      revoke_before_validation: false
    }),
    malformed_provider: Arc::new(FixtureInterfaceProvider {
      sessions: sessions.clone(),
      pointer: (&FIXTURE_INTERFACE_TABLE_MALFORMED as *const FixtureInterfaceV1) as usize,
      revoke_before_validation: false
    }),
    race_provider: Arc::new(FixtureInterfaceProvider {
      sessions,
      pointer: (&FIXTURE_INTERFACE_TABLE_RACE as *const FixtureInterfaceV1) as usize,
      revoke_before_validation: true
    }),
    hook_install,
    hook_calls: hook_calls.clone(),
    deactivate_calls: deactivate_calls.clone()
  });
  (adapter, hook_calls, deactivate_calls)
}

#[test]
fn selected_fixture_adapter_publishes_and_revokes_a_real_plugin_interface() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  FIXTURE_INTERFACE_AVAILABLE.store(true, Ordering::Release);
  FIXTURE_INTERFACE_CALLS.store(0, Ordering::Release);
  FIXTURE_FACTORY_PREPARES.store(0, Ordering::Release);
  let (adapter, _, _) = fixture_adapter(HookInstall::Succeed);
  crate::adapters::install_test_factory(
    Arc::new(FixtureFactory { adapter }),
    ProcessObservation {
      executable_name: String::from("fixture.exe"),
      architecture: String::from("amd64"),
      fingerprint: Some(String::from("fixture-digest")),
      version_hint: Some(String::from("season-blue"))
    },
    crate::composition::adapter_services(),
    crate::plugins::session_runtime_access()
  );
  assert_eq!(FIXTURE_FACTORY_PREPARES.load(Ordering::Acquire), 1);

  let session = create_session().expect("session creation");
  with_callback_scope(session.id, CallbackKind::Start, || {
    let mut output = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("fixture.sandbox.table"),
          7,
          1,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
    assert!(!output.is_null());
    let table = unsafe { &*(output as *const FixtureInterfaceV1) };
    let mut value = 0;
    assert_eq!(
      unsafe { (table.callback.unwrap())(session.context(), &mut value) },
      AN_OK
    );
    assert_eq!(value, session.id + 7);
    assert_eq!(FIXTURE_INTERFACE_CALLS.load(Ordering::Acquire), 1);
    let mut output_v2 = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("fixture.sandbox.table"),
          8,
          0,
          size_of::<AnHeader>() as u32,
          &mut output_v2
        )
      },
      AN_OK
    );
    let table_v2 = unsafe { &*(output_v2 as *const FixtureInterfaceV1) };
    let mut value_v2 = 0;
    assert_eq!(
      unsafe { (table_v2.callback.unwrap())(session.context(), &mut value_v2) },
      AN_OK
    );
    assert_eq!(value_v2, session.id + 8);
    let mut bogus = 0;
    assert_eq!(
      unsafe { (table.callback.unwrap())(1usize as *mut c_void, &mut bogus) },
      AN_STATUS_REVOKED
    );
    let mut malformed = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("fixture.sandbox.malformed"),
          9,
          0,
          size_of::<AnHeader>() as u32,
          &mut malformed
        )
      },
      AN_STATUS_VERSION
    );
    assert!(malformed.is_null());

    let race_session = create_session().expect("session creation");
    let mut race_output = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          race_session.context(),
          an_str("fixture.sandbox.race"),
          10,
          0,
          size_of::<AnHeader>() as u32,
          &mut race_output
        )
      },
      AN_STATUS_REVOKED
    );
    assert!(race_output.is_null());
    let mut revoked_common = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          race_session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut revoked_common
        )
      },
      AN_STATUS_REVOKED
    );
    assert!(revoked_common.is_null());

    let id = format!("fixture.plugin.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
    let candidate = LoadedCandidate {
      manifest: PluginManifest {
        id: id.clone(),
        binary: PathBuf::from("fixture.dll"),
        abi_major: ABI_MAJOR,
        name: None,
        description: None,
        logo: None,
        required_interfaces: vec![RequiredInterface {
          name: String::from("fixture.sandbox.table"),
          major: 7,
          min_minor: 1,
          min_size: size_of::<AnHeader>() as u32
        }],
        games: Some(vec![GameConstraint {
          name: None,
          id: Some(String::from("fixture.sandbox")),
          version: Some(String::from("season-blue")),
          fingerprint: Some(String::from("fixture-digest"))
        }]),
        fingerprint: None,
        version: None,
        dependencies: std::collections::BTreeMap::new()
      },
      module: LoadedModule {
        _handle: 0x77,
        entry: EntryAddress(mock_entry as usize)
      },
      session: create_session().expect("session creation"),
      inventory_key: format!("test:{id}"),
      version: None,
      dependencies: std::collections::BTreeMap::new()
    };
    activate_candidate(candidate);
    assert_eq!(lock_manager().plugins.get(&id).unwrap().lifecycle, Lifecycle::Active);

    for (suffix, requirement) in [
      (
        "wrong-id",
        (Some("fixture.other"), Some("season-blue"), Some("fixture-digest"))
      ),
      (
        "wrong-version",
        (Some("fixture.sandbox"), Some("season-red"), Some("fixture-digest"))
      ),
      (
        "wrong-fingerprint",
        (Some("fixture.sandbox"), Some("season-blue"), Some("other-digest"))
      ),
      (
        "invalid-id",
        (Some("Fixture.sandbox"), Some("season-blue"), Some("fixture-digest"))
      )
    ] {
      let wrong_id = format!("fixture.plugin.{suffix}.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
      let mut wrong = mock_candidate(&wrong_id, 0x79);
      wrong.manifest.games = Some(vec![GameConstraint {
        name: None,
        id: requirement.0.map(str::to_owned),
        version: requirement.1.map(str::to_owned),
        fingerprint: requirement.2.map(str::to_owned)
      }]);
      activate_candidate(wrong);
      assert_eq!(
        lock_manager().plugins.get(&wrong_id).unwrap().lifecycle,
        Lifecycle::Disabled
      );
    }

    crate::adapters::disable_selected();
    let mut unavailable = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("fixture.sandbox.table"),
          7,
          1,
          size_of::<AnHeader>() as u32,
          &mut unavailable
        )
      },
      AN_STATUS_NOT_FOUND
    );
    assert!(unavailable.is_null());
    let mut after = 0;
    assert_eq!(
      unsafe { (table.callback.unwrap())(session.context(), &mut after) },
      AN_STATUS_NOT_READY
    );
    let mut common = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut common
        )
      },
      AN_OK
    );
    assert!(!common.is_null());
    let mut ui = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("ui.immediate"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut ui
        )
      },
      AN_OK
    );
    assert!(!ui.is_null());
    session.revoke();
    assert_eq!(
      unsafe { (table.callback.unwrap())(session.context(), &mut after) },
      AN_STATUS_REVOKED
    );

    let ordinary_id = format!("ordinary.plugin.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
    activate_candidate(mock_candidate(&ordinary_id, 0x78));
    let frames_before = MOCK_FRAMES.load(Ordering::Acquire);
    draw_real_frame(&egui::Context::default());
    assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
    assert_eq!(
      lock_manager().plugins.get(&ordinary_id).unwrap().lifecycle,
      Lifecycle::Active
    );
  });
}

#[test]
fn adapter_hook_failure_isolated_for_error_and_panic() {
  let _lock = TEST_LOCK.lock().unwrap();
  for hook_install in [HookInstall::ReturnError, HookInstall::Panic] {
    reset_test_state();
    FIXTURE_INTERFACE_AVAILABLE.store(true, Ordering::Release);
    let (adapter, hook_calls, deactivate_calls) = fixture_adapter(hook_install);
    crate::adapters::install_test_factory(
      Arc::new(FixtureFactory { adapter }),
      ProcessObservation {
        executable_name: String::from("fixture.exe"),
        architecture: String::from("amd64"),
        fingerprint: Some(String::from("fixture-digest")),
        version_hint: Some(String::from("season-blue"))
      },
      crate::composition::adapter_services(),
      crate::plugins::session_runtime_access()
    );

    let session = create_session().expect("session creation");
    with_callback_scope(session.id, CallbackKind::Start, || {
      let mut output = ptr::null();
      assert_eq!(
        unsafe {
          host_query(
            session.context(),
            an_str("fixture.sandbox.table"),
            7,
            1,
            size_of::<AnHeader>() as u32,
            &mut output
          )
        },
        AN_OK
      );
      let table = unsafe { &*(output as *const FixtureInterfaceV1) };
      let mut before = 0;
      assert_eq!(
        unsafe { (table.callback.unwrap())(session.context(), &mut before) },
        AN_OK
      );

      let install_status = crate::adapters::install_selected_hooks();
      assert_eq!(install_status, Err(AN_STATUS_FAULT));
      assert_eq!(crate::adapters::install_selected_hooks(), Ok(()));
      assert_eq!(hook_calls.load(Ordering::Acquire), 1);
      assert_eq!(deactivate_calls.load(Ordering::Acquire), 1);

      let mut after = 0;
      assert_eq!(
        unsafe { (table.callback.unwrap())(session.context(), &mut after) },
        AN_STATUS_NOT_READY
      );
      let mut unavailable = 1usize as *const c_void;
      assert_eq!(
        unsafe {
          host_query(
            session.context(),
            an_str("fixture.sandbox.table"),
            7,
            1,
            size_of::<AnHeader>() as u32,
            &mut unavailable
          )
        },
        AN_STATUS_NOT_FOUND
      );
      assert!(unavailable.is_null());

      for name in ["common.memory", "ui.immediate"] {
        let mut common = ptr::null();
        assert_eq!(
          unsafe {
            host_query(
              session.context(),
              an_str(name),
              ABI_MAJOR,
              0,
              size_of::<AnHeader>() as u32,
              &mut common
            )
          },
          AN_OK
        );
        assert!(!common.is_null());
      }

      let ordinary_id = format!("ordinary.failure.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
      activate_candidate(mock_candidate(&ordinary_id, 0x91));
      let frames_before = MOCK_FRAMES.load(Ordering::Acquire);
      draw_real_frame(&egui::Context::default());
      assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
      assert_eq!(
        lock_manager().plugins.get(&ordinary_id).unwrap().lifecycle,
        Lifecycle::Active
      );
    });
  }
}
