//! Same host session: real installed copied data, native C transport, common
//! memory, actual egui frames, local failure, generation change and retirement.
use super::*;
use andromeda_common::adapters::SharedOptionalSessionAttachment;

struct CombinedAdapter {
  native: Arc<NativeFixtureAdapter>,
  data: crate::composition::DataFixture
}

impl ActiveAdapter for CombinedAdapter {
  fn identity(&self) -> &BuildIdentity {
    self.native.identity()
  }
  fn matches_requirement(&self, requirement: &andromeda_common::adapters::GameRequirement) -> bool {
    self.native.matches_requirement(requirement)
  }
  fn interfaces(&self) -> Vec<InterfacePublication> {
    let mut publications = self.native.interfaces();
    publications.push(self.data.publication());
    publications
  }
  fn optional_attachment(&self) -> Option<SharedOptionalSessionAttachment> {
    Some(self.data.attachment())
  }
  fn deactivate(&self) {
    self.native.deactivate();
    self.data.deactivate();
  }
}

struct CombinedFactory(Arc<CombinedAdapter>);
impl AdapterFactory for CombinedFactory {
  fn id(&self) -> &GameId {
    &self.0.identity().game_id
  }
  fn prepare(&self, _: &ProcessObservation, _: &AdapterServices) -> ProbeResult {
    ProbeResult::Verified(self.0.clone())
  }
}

fn query(session: &Arc<Session>, name: &str, major: u32) -> *const c_void {
  let mut output = ptr::null();
  with_callback_scope(session.id, CallbackKind::Start, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str(name),
          major,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
  });
  assert!(!output.is_null());
  output
}

fn memory_round_trip(session: &Arc<Session>, table: &AnMemoryV1) {
  let source = [0x17, 0x42, 0xa3, 0xf0];
  let mut bytes = [0; 4];
  let mut count = 0;
  assert_eq!(
    unsafe {
      table.read.unwrap()(
        session.context(),
        source.as_ptr() as usize as u64,
        bytes.as_mut_ptr(),
        4,
        &mut count
      )
    },
    AN_OK
  );
  assert_eq!(bytes, source);
  assert_eq!(count, 4);
}

fn frame_advances(id: &str, context: &egui::Context) {
  let before = lock_manager().plugins[id].frame_calls;
  draw_real_frame(context);
  let manager = lock_manager();
  assert_eq!(manager.plugins[id].lifecycle, Lifecycle::Active);
  assert!(manager.plugins[id].frame_calls > before);
}

#[test]
#[ignore = "requires approved installed data root and explicit capability-fixture composition"]
fn same_host_session_keeps_independent_capabilities_through_local_failure() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let services = crate::composition::adapter_services();
  let data = crate::composition::DataFixture::from_env(services.sessions.clone(), 41).expect("approved data root");
  let adapter = Arc::new(CombinedAdapter {
    native: NativeFixtureAdapter::new(&services, None),
    data
  });
  let attachment = adapter.data.attachment();
  let weak_data = Arc::downgrade(&attachment);
  let publication = adapter.data.publication();
  let namespace = publication.namespace.clone();
  let major = publication.major;
  drop(publication);
  crate::adapters::install_test_factory(
    Arc::new(CombinedFactory(adapter.clone())),
    ProcessObservation {
      executable_name: "fixture-host.exe".into(),
      architecture: "amd64".into(),
      fingerprint: None,
      version_hint: None
    },
    services,
    crate::plugins::session_runtime_access()
  );
  let id = "fixture.capability.matrix";
  activate_candidate(mock_candidate(id, 0xc041));
  let session = lock_manager().plugins[id].session.clone();
  let render_thread = std::thread::current().id();
  let context = egui::Context::default();
  let data_table = query(&session, &namespace, major);
  let alpha = query_native(&session, ALPHA_NAMESPACE);
  let beta = query_native(&session, BETA_NAMESPACE);
  let alpha_context = open_native(alpha, &session);
  let beta_context = open_native(beta, &session);
  let memory = unsafe { &*query(&session, "common.memory", 1).cast::<AnMemoryV1>() };
  assert!(!query(&session, "ui.immediate", 1).is_null());
  let read_data = || unsafe { adapter.data.world_name(data_table, session.context(), 41) };
  assert_eq!(read_data().unwrap(), "Ravana");
  assert_eq!(
    invoke_with_result(alpha, &session, alpha_context, alpha.interface_token, &CONTRACT)
      .1
      .bits,
    17
  );
  assert_eq!(
    invoke_with_result(beta, &session, beta_context, beta.interface_token, &CONTRACT)
      .1
      .bits,
    27
  );
  memory_round_trip(&session, memory);
  frame_advances(id, &context);
  println!(
    "CAPABILITY_MATRIX session={} stage=positive data=Ravana native=17,27 common=4 frame=advanced thread={render_thread:?}",
    session.id
  );

  // Provider-owned close also denies a table already cached by this plugin.
  let alpha_calls = adapter.native.alpha_endpoint.calls.load(Ordering::Acquire);
  adapter.native.alpha_owner.deactivate();
  assert_eq!(
    invoke(alpha, &session, alpha_context, alpha.interface_token, &CONTRACT),
    andromeda_abi::AN_STATUS_STALE
  );
  assert_eq!(adapter.native.alpha_endpoint.calls.load(Ordering::Acquire), alpha_calls);
  assert_eq!(read_data().unwrap(), "Ravana");
  assert_eq!(
    invoke(beta, &session, beta_context, beta.interface_token, &CONTRACT),
    AN_OK
  );
  memory_round_trip(&session, memory);
  frame_advances(id, &context);
  println!(
    "CAPABILITY_MATRIX session={} stage=native-local-failure data=Ravana peer-native=ok common=ok frame=advanced",
    session.id
  );

  assert_eq!(
    unsafe { adapter.data.world_name(data_table, session.context(), 42) },
    Err(andromeda_abi::AN_STATUS_STALE)
  );
  assert_eq!(
    read_data().unwrap(),
    "Ravana",
    "wrong generation must not retire the valid provider"
  );
  adapter.data.retire_marker();
  assert_eq!(read_data(), Err(AN_STATUS_NOT_READY));
  assert_eq!(
    invoke(beta, &session, beta_context, beta.interface_token, &CONTRACT),
    AN_OK
  );
  memory_round_trip(&session, memory);
  frame_advances(id, &context);
  println!(
    "CAPABILITY_MATRIX session={} stage=data-local-failure peer-native=ok common=ok frame=advanced",
    session.id
  );

  adapter.native.beta_endpoint.generation.store(2, Ordering::Release);
  assert_eq!(
    invoke(beta, &session, beta_context, beta.interface_token, &CONTRACT),
    andromeda_abi::AN_STATUS_STALE
  );
  let next_context = open_native(beta, &session);
  assert_eq!(
    invoke(beta, &session, next_context, beta.interface_token, &CONTRACT),
    AN_OK
  );
  let peer = create_session().expect("peer session");
  assert_eq!(
    invoke(beta, &peer, next_context, beta.interface_token, &CONTRACT),
    AN_STATUS_REVOKED
  );
  peer.revoke();
  memory_round_trip(&session, memory);
  frame_advances(id, &context);

  let record = lock_manager().plugins.remove(id).unwrap();
  normal_stop(record);
  assert_eq!(lock_manager().plugins[id].stop_calls, 1);
  assert_eq!(lock_manager().plugins[id].lifecycle, Lifecycle::Disabled);
  assert!(session.is_revoked());
  assert_eq!(
    invoke(beta, &session, next_context, beta.interface_token, &CONTRACT),
    AN_STATUS_REVOKED
  );
  assert_eq!(read_data(), Err(AN_STATUS_REVOKED));
  let mut untouched = 0xab;
  let mut transferred = 99;
  assert_eq!(
    unsafe { memory.read.unwrap()(session.context(), 0, &mut untouched, 1, &mut transferred) },
    AN_STATUS_REVOKED
  );
  assert_eq!((untouched, transferred), (0xab, 99));
  drop(attachment);
  drop(adapter);
  assert!(
    weak_data.upgrade().is_some(),
    "resident host record retains capability owner after stop"
  );
  draw_real_frame(&context);
  assert_eq!(lock_manager().plugins[id].stop_calls, 1);
  println!(
    "CAPABILITY_MATRIX_BODY_DONE session={} old-generation=stale wrong-session=revoked stop=1 retained=true render={render_thread:?}",
    session.id
  );
}
