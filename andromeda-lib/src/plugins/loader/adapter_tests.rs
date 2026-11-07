use super::*;

static FIXTURE_INTERFACE_AVAILABLE: AtomicBool = AtomicBool::new(true);
static FIXTURE_INTERFACE_CALLS: AtomicU64 = AtomicU64::new(0);
static FIXTURE_FACTORY_PREPARES: AtomicU64 = AtomicU64::new(0);
static FIXTURE_OPTIONAL_CALLBACK_OWNER: AtomicUsize = AtomicUsize::new(0);

const TEST_ADMISSION_CLOSED: usize = 1usize << (usize::BITS - 1);
const TEST_ADMISSION_COUNT_MASK: usize = !TEST_ADMISSION_CLOSED;

#[derive(Clone)]
struct TestAdmission {
  state: Arc<AtomicUsize>
}

struct TestAdmissionGuard {
  state: Arc<AtomicUsize>
}

impl TestAdmission {
  fn new() -> Self {
    Self {
      state: Arc::new(AtomicUsize::new(0))
    }
  }

  fn admit(&self) -> Option<TestAdmissionGuard> {
    let mut state = self.state.load(Ordering::Acquire);
    loop {
      if state & TEST_ADMISSION_CLOSED != 0 {
        return None;
      }
      let count = state & TEST_ADMISSION_COUNT_MASK;
      if count == TEST_ADMISSION_COUNT_MASK {
        return None;
      }
      match self
        .state
        .compare_exchange_weak(state, state + 1, Ordering::Acquire, Ordering::Acquire)
      {
        Ok(_) => {
          return Some(TestAdmissionGuard {
            state: self.state.clone()
          });
        }
        Err(next) => state = next
      }
    }
  }

  fn close(&self) {
    self.state.fetch_or(TEST_ADMISSION_CLOSED, Ordering::AcqRel);
  }

  fn is_quiescent(&self) -> bool {
    self.state.load(Ordering::Acquire) & TEST_ADMISSION_COUNT_MASK == 0
  }
}

impl Drop for TestAdmissionGuard {
  fn drop(&mut self) {
    self.state.fetch_sub(1, Ordering::Release);
  }
}

#[repr(C)]
struct FixtureOptionalTable {
  header: AnHeader,
  cached_call: Option<unsafe extern "C" fn(*mut c_void, *mut u64) -> AnStatus>
}

unsafe extern "C" fn fixture_optional_cached_callback(context: *mut c_void, output: *mut u64) -> AnStatus {
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let owner = FIXTURE_OPTIONAL_CALLBACK_OWNER.load(Ordering::Acquire);
  if owner == 0 {
    return AN_STATUS_REVOKED;
  }
  let attachment = unsafe { &*(owner as *const FixtureOptionalAttachment) };
  attachment.cached_call(context, output)
}

static FIXTURE_OPTIONAL_TABLE: FixtureOptionalTable = FixtureOptionalTable {
  header: AnHeader {
    struct_size: size_of::<FixtureOptionalTable>() as u32,
    major: 1,
    minor: 0
  },
  cached_call: Some(fixture_optional_cached_callback)
};

struct FixtureOptionalAttachment {
  bind_failure: Option<AnStatus>,
  bind_panic: bool,
  activate_status: AnStatus,
  close_status: AnStatus,
  close_panic: bool,
  bound: AtomicBool,
  active: AtomicBool,
  quiescent: AtomicBool,
  gate: TestAdmission,
  held_bind_guard: std::sync::Mutex<Option<TestAdmissionGuard>>,
  hold_admission_on_bind: AtomicBool,
  session_id: AtomicU64,
  bound_context: AtomicUsize,
  bind_calls: AtomicU64,
  activate_calls: AtomicU64,
  close_calls: AtomicU64,
  revoke_target: std::sync::Mutex<Option<std::sync::Weak<Session>>>
}

impl FixtureOptionalAttachment {
  fn new(
    bind_failure: Option<AnStatus>,
    bind_panic: bool,
    activate_status: AnStatus,
    close_status: AnStatus,
    close_panic: bool,
    quiescent: bool
  ) -> Arc<Self> {
    Arc::new(Self {
      bind_failure,
      bind_panic,
      activate_status,
      close_status,
      close_panic,
      bound: AtomicBool::new(false),
      active: AtomicBool::new(false),
      quiescent: AtomicBool::new(quiescent),
      gate: TestAdmission::new(),
      held_bind_guard: std::sync::Mutex::new(None),
      hold_admission_on_bind: AtomicBool::new(false),
      session_id: AtomicU64::new(0),
      bound_context: AtomicUsize::new(0),
      bind_calls: AtomicU64::new(0),
      activate_calls: AtomicU64::new(0),
      close_calls: AtomicU64::new(0),
      revoke_target: std::sync::Mutex::new(None)
    })
  }

  fn successful() -> Arc<Self> {
    Self::new(None, false, AN_OK, AN_OK, false, true)
  }

  fn cached_lookup(&self, context: *mut c_void) -> AnStatus {
    self.cached_c_call(context).0
  }

  fn cached_call(&self, context: *mut c_void, output: *mut u64) -> AnStatus {
    let Ok(session_id) = checked_session_id(context) else {
      return AN_STATUS_REVOKED;
    };
    if session_id != self.session_id.load(Ordering::Acquire) ||
      !self.bound.load(Ordering::Acquire) ||
      !self.active.load(Ordering::Acquire)
    {
      return AN_STATUS_REVOKED;
    }
    let Some(_admission) = self.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    unsafe {
      *output = session_id;
    }
    AN_OK
  }

  fn cached_c_call(&self, context: *mut c_void) -> (AnStatus, u64) {
    let mut output = 0;
    let status = unsafe { (FIXTURE_OPTIONAL_TABLE.cached_call.unwrap())(context, &mut output) };
    (status, output)
  }

  fn set_revoke_target(&self, session: &Arc<Session>) {
    *self.revoke_target.lock().unwrap() = Some(Arc::downgrade(session));
  }

  fn hold_admission_on_bind(&self) {
    self.hold_admission_on_bind.store(true, Ordering::Release);
  }

  fn release_held_admission(&self) {
    self.held_bind_guard.lock().unwrap().take();
  }

  fn begin_cached_call(&self, context: *mut c_void) -> Option<TestAdmissionGuard> {
    if self.cached_lookup(context) != AN_OK {
      return None;
    }
    self.gate.admit()
  }
}

impl OptionalSessionAttachment for FixtureOptionalAttachment {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    self.bind_calls.fetch_add(1, Ordering::Relaxed);
    if self.bind_panic {
      panic!("fixture optional bind panic");
    }
    if let Some(status) = self.bind_failure {
      return Err(status);
    }
    if context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let context_id = unsafe { (*(context as *const SessionContext))._session_id };
    if context_id != id {
      return Err(AN_STATUS_REVOKED);
    }
    self.session_id.store(id, Ordering::Release);
    self.bound_context.store(context, Ordering::Release);
    self.bound.store(true, Ordering::Release);
    FIXTURE_OPTIONAL_CALLBACK_OWNER.store(self as *const Self as usize, Ordering::Release);
    if self.hold_admission_on_bind.swap(false, Ordering::AcqRel) {
      *self.held_bind_guard.lock().unwrap() = Some(self.gate.admit().expect("open fixture admission"));
    }
    Ok(())
  }

  fn activate_session(&self, _id: u64) -> AnStatus {
    self.activate_calls.fetch_add(1, Ordering::Relaxed);
    if self.activate_status != AN_OK {
      return self.activate_status;
    }
    self.active.store(true, Ordering::Release);
    if let Some(session) = self
      .revoke_target
      .lock()
      .ok()
      .and_then(|target| target.as_ref().and_then(std::sync::Weak::upgrade))
    {
      session.revoke();
    }
    AN_OK
  }

  fn close_session(&self, _id: u64) -> Result<(), AnStatus> {
    self.close_calls.fetch_add(1, Ordering::Relaxed);
    if self.close_panic {
      panic!("fixture optional close panic");
    }
    self.active.store(false, Ordering::Release);
    self.bound.store(false, Ordering::Release);
    self.gate.close();
    if FIXTURE_OPTIONAL_CALLBACK_OWNER.load(Ordering::Acquire) == self as *const Self as usize {
      FIXTURE_OPTIONAL_CALLBACK_OWNER.store(0, Ordering::Release);
    }
    if self.close_status == AN_OK {
      Ok(())
    } else {
      Err(self.close_status)
    }
  }

  fn session_quiescent(&self, _id: u64) -> bool {
    self.quiescent.load(Ordering::Acquire) && self.gate.is_quiescent()
  }
}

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
  deactivate_calls: Arc<AtomicU64>,
  optional_attachment: Option<Arc<FixtureOptionalAttachment>>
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

  fn optional_attachment(&self) -> Option<andromeda_common::adapters::SharedOptionalSessionAttachment> {
    self
      .optional_attachment
      .as_ref()
      .map(|attachment| attachment.clone() as andromeda_common::adapters::SharedOptionalSessionAttachment)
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
  fixture_adapter_with_optional(hook_install, None)
}

fn fixture_adapter_with_optional(
  hook_install: HookInstall,
  optional_attachment: Option<Arc<FixtureOptionalAttachment>>
) -> (Arc<FixtureAdapter>, Arc<AtomicU64>, Arc<AtomicU64>) {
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
    deactivate_calls: deactivate_calls.clone(),
    optional_attachment
  });
  (adapter, hook_calls, deactivate_calls)
}

fn install_optional_fixture(optional: Arc<FixtureOptionalAttachment>) {
  let (adapter, _, _) = fixture_adapter_with_optional(HookInstall::Succeed, Some(optional));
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
}

#[test]
fn optional_attachment_is_bound_before_session_lookup_and_supports_cached_lookup_after_activation() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let optional = FixtureOptionalAttachment::successful();
  install_optional_fixture(optional.clone());

  let session = create_session().expect("session creation");
  assert_eq!(optional.bind_calls.load(Ordering::Acquire), 1);
  assert!(lock_sessions().contains_key(&session.context_addr));
  assert_eq!(optional.cached_lookup(session.context()), AN_STATUS_REVOKED);

  assert_eq!(optional.activate_session(session.id), AN_OK);
  assert_eq!(optional.cached_c_call(session.context()), (AN_OK, session.id));
  session.revoke();
  assert_eq!(optional.cached_lookup(session.context()), AN_STATUS_REVOKED);
}

#[test]
fn optional_activation_failure_is_local_and_cached_calls_are_denied() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let optional = FixtureOptionalAttachment::new(None, false, AN_STATUS_FAULT, AN_OK, false, true);
  install_optional_fixture(optional.clone());

  let id = "fixture.optional.activation-failure";
  activate_candidate(mock_candidate(id, 0x91));
  let session_context = lock_manager().plugins.get(id).unwrap().session.context();
  assert_eq!(lock_manager().plugins.get(id).unwrap().lifecycle, Lifecycle::Active);
  assert_eq!(optional.activate_calls.load(Ordering::Acquire), 1);
  assert!(optional.close_calls.load(Ordering::Acquire) >= 1);
  assert_eq!(optional.cached_lookup(session_context), AN_STATUS_REVOKED);

  // The optional route is failed for this session, but common services and
  // ordinary frames remain usable. Native transport is a separate fixture.
  let session_id = lock_manager().plugins.get(id).unwrap().session.id;
  with_callback_scope(session_id, CallbackKind::Start, || {
    let mut common = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session_context,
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
  });

  let frames_before = MOCK_FRAMES.load(Ordering::Acquire);
  draw_real_frame(&egui::Context::default());
  assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
}

#[test]
fn failed_optional_bind_requires_confirmed_cleanup_and_denies_publication() {
  let _lock = TEST_LOCK.lock().unwrap();
  for (bind_failure, bind_panic, close_panic, quiescent, expected) in [
    (Some(AN_STATUS_FAULT), false, true, true, AN_STATUS_FAULT),
    (None, true, false, false, AN_STATUS_NOT_READY)
  ] {
    reset_test_state();
    let optional = FixtureOptionalAttachment::new(bind_failure, bind_panic, AN_OK, AN_OK, close_panic, quiescent);
    install_optional_fixture(optional.clone());
    let retained_before = retained_optional_attachment_count();
    assert!(matches!(create_session(), Err(status) if status == expected));
    assert!(lock_sessions().is_empty());
    assert_eq!(optional.bind_calls.load(Ordering::Acquire), 1);
    assert_eq!(optional.close_calls.load(Ordering::Acquire), 1);
    assert!(retained_optional_attachment_count() > retained_before);
  }
}

#[test]
fn late_startup_failure_removes_context_and_retains_busy_optional_owner() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let optional = FixtureOptionalAttachment::successful();
  optional.hold_admission_on_bind();
  install_optional_fixture(optional.clone());
  ui_actions::fail_next_bind_for_test();
  let retained_before = retained_optional_attachment_count();

  assert!(matches!(create_session(), Err(AN_STATUS_FAULT)));
  let context = optional.bound_context.load(Ordering::Acquire);
  assert_ne!(context, 0);
  assert!(lookup_session(context as *mut c_void).is_none());
  assert_eq!(optional.close_calls.load(Ordering::Acquire), 1);
  assert!(!optional.session_quiescent(optional.session_id.load(Ordering::Acquire)));
  assert!(retained_optional_attachment_count() > retained_before);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 0);

  optional.release_held_admission();
  assert!(optional.session_quiescent(optional.session_id.load(Ordering::Acquire)));
  assert!(retained_optional_attachment_count() > retained_before);
}

#[test]
fn admitted_optional_call_delays_plugin_stop_until_quiescent() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let optional = FixtureOptionalAttachment::successful();
  install_optional_fixture(optional.clone());

  let id = "fixture.optional.delayed-stop";
  let candidate = mock_candidate(id, 0x92);
  let session_context = candidate.session.context();
  activate_candidate(candidate);
  {
    let _admitted = optional
      .begin_cached_call(session_context)
      .expect("admitted optional callback");
    request_disable(id);
    stop_requested_plugins();
    let manager = lock_manager();
    let record = manager.plugins.get(id).expect("draining record");
    assert_eq!(record.lifecycle, Lifecycle::Draining);
    assert_eq!(record.stop_calls, 0);
  }
  assert_eq!(optional.close_calls.load(Ordering::Acquire), 1);

  draw_real_frame(&egui::Context::default());
  let manager = lock_manager();
  let record = manager.plugins.get(id).expect("disabled record");
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.stop_calls, 1);
}

#[test]
fn activation_triggered_revoke_never_commits_active() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let optional = FixtureOptionalAttachment::successful();
  install_optional_fixture(optional.clone());

  let id = "fixture.optional.activation-revoke";
  let candidate = mock_candidate(id, 0x93);
  optional.set_revoke_target(&candidate.session);
  activate_candidate(candidate);

  let manager = lock_manager();
  let record = manager.plugins.get(id).expect("quarantined record");
  assert_eq!(record.lifecycle, Lifecycle::Quarantined);
  assert_eq!(record.stop_calls, 0);
  assert_eq!(optional.cached_lookup(record.session.context()), AN_STATUS_REVOKED);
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
    assert_eq!(
      race_output, 1usize as *const c_void,
      "unauthorized query must not write plugin output"
    );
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
    assert_eq!(
      revoked_common, 1usize as *const c_void,
      "unauthorized query must not write plugin output"
    );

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
        hot_update: false,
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
