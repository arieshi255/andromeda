use super::*;

use andromeda_abi::native::{
  AnNativeApiV1, AnNativeBindingId, AnNativeBindingInfoV1, AnNativeHash, AnNativeValueV1, AN_NATIVE_KIND_U64
};
use andromeda_abi::AnMemoryV1;
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, InterfacePublication, ProbeResult,
  ProcessObservation
};
use andromeda_common::native_api::{NativeEndpoint, NativeInterfaceOwner};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;

const ALPHA_NAMESPACE: &str = "fixture.alpha.native";
const BETA_NAMESPACE: &str = "fixture.beta.native";
const BINDING: AnNativeBindingId = AnNativeBindingId { bytes: [0x11; 16] };
const SCHEMA: AnNativeHash = AnNativeHash { bytes: [0x22; 32] };
const CONTRACT: AnNativeHash = AnNativeHash { bytes: [0x33; 32] };

#[cfg(feature = "capability-fixture")]
#[path = "native_api/capability_matrix.rs"]
mod capability_matrix;

static STOP_CALLS: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" fn noop_start(_: *mut c_void, _: *const andromeda_abi::AnHostV1) -> AnStatus {
  AN_OK
}

unsafe extern "C" fn noop_frame(_: *mut c_void, _: u64, _: u64) -> AnStatus {
  AN_OK
}

unsafe extern "C" fn observed_stop(_: *mut c_void, _: u32) -> AnStatus {
  STOP_CALLS.fetch_add(1, Ordering::AcqRel);
  AN_OK
}

struct DispatchBarrier {
  entered: Mutex<bool>,
  released: Mutex<bool>,
  wake: Condvar
}

impl DispatchBarrier {
  fn new() -> Arc<Self> {
    Arc::new(Self {
      entered: Mutex::new(false),
      released: Mutex::new(false),
      wake: Condvar::new()
    })
  }

  fn wait(&self) {
    let mut entered = self.entered.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *entered = true;
    self.wake.notify_all();
    drop(entered);
    let mut released = self.released.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while !*released {
      released = self
        .wake
        .wait(released)
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
  }

  fn wait_until_entered(&self) {
    let mut entered = self.entered.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while !*entered {
      entered = self.wake.wait(entered).unwrap_or_else(|poisoned| poisoned.into_inner());
    }
  }

  fn release(&self) {
    let mut released = self.released.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *released = true;
    self.wake.notify_all();
  }
}

struct NativeFixtureEndpoint {
  bias: u64,
  generation: AtomicU64,
  calls: AtomicU64,
  barrier: Option<Arc<DispatchBarrier>>,
  reentrant: AtomicBool,
  callback_session: AtomicU64,
  callback_context: AtomicU64,
  owner: Mutex<Option<Weak<NativeInterfaceOwner>>>
}

impl NativeFixtureEndpoint {
  fn new(bias: u64, barrier: Option<Arc<DispatchBarrier>>) -> Arc<Self> {
    Arc::new(Self {
      bias,
      generation: AtomicU64::new(1),
      calls: AtomicU64::new(0),
      barrier,
      reentrant: AtomicBool::new(false),
      callback_session: AtomicU64::new(0),
      callback_context: AtomicU64::new(0),
      owner: Mutex::new(None)
    })
  }

  fn set_owner(&self, owner: Weak<NativeInterfaceOwner>) {
    *self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(owner);
  }

  fn arm_reentrant_close_revoke(&self, session: *mut c_void, context: u64) {
    self.callback_session.store(session as usize as u64, Ordering::Release);
    self.callback_context.store(context, Ordering::Release);
    self.reentrant.store(true, Ordering::Release);
  }
}

impl NativeEndpoint for NativeFixtureEndpoint {
  fn runtime_generation(&self) -> u64 {
    self.generation.load(Ordering::Acquire)
  }

  fn schema(&self) -> AnNativeHash {
    SCHEMA
  }

  fn build_digest(&self) -> AnNativeHash {
    AnNativeHash {
      bytes: [0x44 + self.bias as u8; 32]
    }
  }

  fn binding_count(&self) -> u32 {
    1
  }

  fn describe(&self, binding: &AnNativeBindingId) -> Option<AnNativeBindingInfoV1> {
    (*binding == BINDING).then_some(AnNativeBindingInfoV1 {
      binding: BINDING,
      wire_contract: CONTRACT,
      argument_count: 1,
      result_kind: AN_NATIVE_KIND_U64,
      ..Default::default()
    })
  }

  unsafe fn typed_dispatch(
    &self,
    binding: &AnNativeBindingId,
    _receiver: u64,
    arguments: &[AnNativeValueV1],
    result: &mut AnNativeValueV1
  ) -> AnStatus {
    if let Some(barrier) = &self.barrier {
      barrier.wait();
    }
    if self.reentrant.swap(false, Ordering::AcqRel) {
      let session = self.callback_session.load(Ordering::Acquire) as usize as *mut c_void;
      let context = self.callback_context.load(Ordering::Acquire);
      if let Some(owner) = self
        .owner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .and_then(Weak::upgrade)
      {
        let _ = unsafe { owner.table().close.unwrap()(session, owner.interface_token(), context) };
        owner.deactivate();
      }
      if let Some(session) = crate::plugins::loader::session::lookup_session(session) {
        session.revoke();
      }
    }
    if *binding != BINDING || arguments.len() != 1 {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    self.calls.fetch_add(1, Ordering::AcqRel);
    *result = AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U64,
      reserved: 0,
      bits: arguments[0].bits + self.bias
    };
    AN_OK
  }
}

struct RetentionWitness {
  drops: Arc<AtomicU64>
}

impl Drop for RetentionWitness {
  fn drop(&mut self) {
    self.drops.fetch_add(1, Ordering::AcqRel);
  }
}

struct NativeFixtureAdapter {
  identity: BuildIdentity,
  alpha_endpoint: Arc<NativeFixtureEndpoint>,
  beta_endpoint: Arc<NativeFixtureEndpoint>,
  alpha_owner: Arc<NativeInterfaceOwner>,
  beta_owner: Arc<NativeInterfaceOwner>,
  witness: Arc<RetentionWitness>
}

impl NativeFixtureAdapter {
  fn new(services: &AdapterServices, barrier: Option<Arc<DispatchBarrier>>) -> Arc<Self> {
    let alpha_endpoint = NativeFixtureEndpoint::new(10, barrier);
    let beta_endpoint = NativeFixtureEndpoint::new(20, None);
    let sessions = services.sessions.clone();
    let alpha_owner = NativeInterfaceOwner::new(alpha_endpoint.clone(), services.memory.clone(), sessions.clone())
      .expect("alpha owner");
    let beta_owner =
      NativeInterfaceOwner::new(beta_endpoint.clone(), services.memory.clone(), sessions).expect("beta owner");
    alpha_endpoint.set_owner(Arc::downgrade(&alpha_owner));
    beta_endpoint.set_owner(Arc::downgrade(&beta_owner));
    Arc::new(Self {
      identity: BuildIdentity {
        game_id: GameId::new("fixture.native.host").expect("fixture game id"),
        version: String::from("host-session-test"),
        fingerprint: String::from("host-session-digest")
      },
      alpha_endpoint,
      beta_endpoint,
      alpha_owner,
      beta_owner,
      witness: Arc::new(RetentionWitness {
        drops: Arc::new(AtomicU64::new(0))
      })
    })
  }
}

impl ActiveAdapter for NativeFixtureAdapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, requirement: &andromeda_common::adapters::GameRequirement) -> bool {
    requirement
      .game_id
      .as_ref()
      .is_none_or(|id| id == &self.identity.game_id)
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![
      self.alpha_owner.publication(ALPHA_NAMESPACE, 1),
      self.beta_owner.publication(BETA_NAMESPACE, 1),
    ]
  }

  fn deactivate(&self) {
    self.alpha_owner.deactivate();
    self.beta_owner.deactivate();
  }
}

struct NativeFixtureFactory {
  id: GameId,
  barrier: Option<Arc<DispatchBarrier>>,
  created: Arc<Mutex<Option<Arc<NativeFixtureAdapter>>>>
}

impl NativeFixtureFactory {
  fn new(barrier: Option<Arc<DispatchBarrier>>) -> (Arc<Self>, Arc<Mutex<Option<Arc<NativeFixtureAdapter>>>>) {
    let created = Arc::new(Mutex::new(None));
    (
      Arc::new(Self {
        id: GameId::new("fixture.native.host").expect("fixture game id"),
        barrier,
        created: created.clone()
      }),
      created
    )
  }
}

impl AdapterFactory for NativeFixtureFactory {
  fn id(&self) -> &GameId {
    &self.id
  }

  fn prepare(&self, _observation: &ProcessObservation, services: &AdapterServices) -> ProbeResult {
    let adapter = NativeFixtureAdapter::new(services, self.barrier.clone());
    *self.created.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(adapter.clone());
    ProbeResult::Verified(adapter)
  }
}

fn install_native_fixture(barrier: Option<Arc<DispatchBarrier>>) -> Arc<NativeFixtureAdapter> {
  let (factory, created) = NativeFixtureFactory::new(barrier);
  crate::adapters::install_test_factory(
    factory,
    ProcessObservation {
      executable_name: String::from("fixture-host.exe"),
      architecture: String::from("amd64"),
      fingerprint: Some(String::from("host-session-digest")),
      version_hint: Some(String::from("host-session-test"))
    },
    crate::composition::adapter_services(),
    crate::plugins::session_runtime_access()
  );
  created
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .clone()
    .expect("fixture factory prepared an adapter")
}

fn query_native(session: &Arc<Session>, namespace: &str) -> &'static AnNativeApiV1 {
  let mut output = ptr::null();
  with_callback_scope(session.id, CallbackKind::Start, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str(namespace),
          1,
          0,
          size_of::<AnNativeApiV1>() as u32,
          &mut output
        )
      },
      AN_OK
    );
  });
  assert!(!output.is_null());
  unsafe { &*(output as *const AnNativeApiV1) }
}

fn open_native(table: &AnNativeApiV1, session: &Arc<Session>) -> u64 {
  let mut context = 0;
  assert_eq!(
    unsafe { table.open.unwrap()(session.context(), table.interface_token, &table.schema, &mut context) },
    AN_OK
  );
  assert_ne!(context, 0);
  context
}

fn invoke(
  table: &AnNativeApiV1,
  session: &Arc<Session>,
  context: u64,
  token: u64,
  contract: &AnNativeHash
) -> AnStatus {
  invoke_with_result(table, session, context, token, contract).0
}

fn invoke_with_result(
  table: &AnNativeApiV1,
  session: &Arc<Session>,
  context: u64,
  token: u64,
  contract: &AnNativeHash
) -> (AnStatus, AnNativeValueV1) {
  let argument = AnNativeValueV1 {
    kind: AN_NATIVE_KIND_U64,
    reserved: 0,
    bits: 7
  };
  let mut result = AnNativeValueV1::default();
  let status = unsafe {
    table.invoke.unwrap()(
      session.context(),
      token,
      context,
      &BINDING,
      contract,
      0,
      &argument,
      1,
      &mut result
    )
  };
  (status, result)
}

#[test]
fn actual_host_query_negotiates_two_namespaces_and_enforces_session_wire_admission() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let adapter = install_native_fixture(None);
  let alpha_weak = Arc::downgrade(&adapter.alpha_owner);
  let alpha_endpoint_weak = Arc::downgrade(&adapter.alpha_endpoint);
  let beta_endpoint_weak = Arc::downgrade(&adapter.beta_endpoint);
  let witness_weak = Arc::downgrade(&adapter.witness);
  drop(adapter);
  assert!(alpha_weak.upgrade().is_some(), "published owner must be retained");
  assert!(
    alpha_endpoint_weak.upgrade().is_some(),
    "published endpoint must be retained"
  );
  assert!(
    beta_endpoint_weak.upgrade().is_some(),
    "second published endpoint must be retained"
  );
  assert!(
    witness_weak.upgrade().is_some(),
    "published provider code must be retained"
  );

  let session_a = create_session().expect("session creation");
  let session_b = create_session().expect("session creation");
  let alpha = query_native(&session_a, ALPHA_NAMESPACE);
  let beta = query_native(&session_a, BETA_NAMESPACE);
  assert_ne!(alpha.interface_token, beta.interface_token);
  let alpha_context = open_native(alpha, &session_a);
  let beta_context = open_native(beta, &session_b);

  let mut info = AnNativeBindingInfoV1::default();
  assert_eq!(
    unsafe {
      alpha.describe.unwrap()(
        session_a.context(),
        alpha.interface_token,
        alpha_context,
        &BINDING,
        &mut info,
        size_of::<AnNativeBindingInfoV1>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(info.binding, BINDING);
  assert_eq!(info.wire_contract, CONTRACT);
  assert_eq!(info.argument_count, 1);
  assert_eq!(info.result_kind, AN_NATIVE_KIND_U64);
  let (alpha_status, alpha_result) =
    invoke_with_result(alpha, &session_a, alpha_context, alpha.interface_token, &CONTRACT);
  assert_eq!(alpha_status, AN_OK);
  assert_eq!(alpha_result.kind, AN_NATIVE_KIND_U64);
  assert_eq!(alpha_result.bits, 17);
  let (beta_status, beta_result) = invoke_with_result(beta, &session_b, beta_context, beta.interface_token, &CONTRACT);
  assert_eq!(beta_status, AN_OK);
  assert_eq!(beta_result.kind, AN_NATIVE_KIND_U64);
  assert_eq!(beta_result.bits, 27);
  assert_eq!(alpha_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire), 1);
  assert_eq!(beta_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire), 1);

  let alpha_calls = alpha_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire);
  with_callback_scope(session_a.id, CallbackKind::Start, || {
    let mut output = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session_a.context(),
          an_str(ALPHA_NAMESPACE),
          2,
          0,
          size_of::<AnNativeApiV1>() as u32,
          &mut output
        )
      },
      AN_STATUS_VERSION
    );
    assert!(output.is_null());
    assert_eq!(
      unsafe {
        host_query(
          session_a.context(),
          an_str(ALPHA_NAMESPACE),
          1,
          1,
          size_of::<AnNativeApiV1>() as u32,
          &mut output
        )
      },
      AN_STATUS_VERSION
    );
    assert!(output.is_null());
    assert_eq!(
      unsafe {
        host_query(
          session_a.context(),
          an_str(ALPHA_NAMESPACE),
          1,
          0,
          size_of::<AnNativeApiV1>() as u32 + 1,
          &mut output
        )
      },
      AN_STATUS_VERSION
    );
    assert!(output.is_null());
  });

  let mut bad_context = 0;
  let mut wrong_schema = SCHEMA;
  wrong_schema.bytes[0] ^= 1;
  assert_eq!(
    unsafe {
      alpha.open.unwrap()(
        session_a.context(),
        alpha.interface_token,
        &wrong_schema,
        &mut bad_context
      )
    },
    AN_STATUS_VERSION
  );
  assert_eq!(bad_context, 0);
  let mut result = AnNativeValueV1::default();
  let wrong_contract = AnNativeHash { bytes: [0x99; 32] };
  assert_eq!(
    unsafe {
      alpha.invoke.unwrap()(
        session_a.context(),
        alpha.interface_token,
        alpha_context,
        &BINDING,
        &wrong_contract,
        0,
        ptr::null(),
        0,
        &mut result
      )
    },
    AN_STATUS_VERSION
  );
  assert_eq!(
    invoke(
      alpha,
      &session_a,
      alpha_context,
      alpha.interface_token + 1000,
      &CONTRACT
    ),
    AN_STATUS_STALE
  );
  assert_eq!(
    invoke(alpha, &session_a, alpha_context + 1, alpha.interface_token, &CONTRACT),
    AN_STATUS_STALE
  );
  assert_eq!(
    invoke(alpha, &session_b, alpha_context, alpha.interface_token, &CONTRACT),
    AN_STATUS_REVOKED
  );
  assert_eq!(
    alpha_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire),
    alpha_calls
  );

  session_a.revoke();
  assert_eq!(
    invoke(alpha, &session_a, alpha_context, alpha.interface_token, &CONTRACT),
    AN_STATUS_REVOKED
  );
  assert_eq!(
    invoke(beta, &session_b, beta_context, beta.interface_token, &CONTRACT),
    AN_OK
  );
  assert_eq!(
    alpha_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire),
    alpha_calls
  );
  assert_eq!(beta_endpoint_weak.upgrade().unwrap().calls.load(Ordering::Acquire), 2);

  let alpha_context_b = open_native(alpha, &session_b);
  alpha_weak.upgrade().unwrap().deactivate();
  assert_eq!(
    invoke(alpha, &session_b, alpha_context_b, alpha.interface_token, &CONTRACT),
    AN_STATUS_STALE
  );
}

#[test]
fn actual_revoke_does_not_block_admitted_dispatch_and_cached_context_is_denied() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let barrier = DispatchBarrier::new();
  let adapter = install_native_fixture(Some(barrier.clone()));
  let session = create_session().expect("session creation");
  let alpha = query_native(&session, ALPHA_NAMESPACE);
  let context = open_native(alpha, &session);
  let table = *alpha;
  let session_address = session.context() as usize;
  let token = alpha.interface_token;
  let (tx, rx) = std::sync::mpsc::channel();
  let worker = std::thread::spawn(move || {
    let argument = AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U64,
      reserved: 0,
      bits: 9
    };
    let mut result = AnNativeValueV1::default();
    let status = unsafe {
      table.invoke.unwrap()(
        session_address as *mut c_void,
        token,
        context,
        &BINDING,
        &CONTRACT,
        0,
        &argument,
        1,
        &mut result
      )
    };
    tx.send((status, result.bits)).unwrap();
  });
  barrier.wait_until_entered();
  session.revoke();
  assert_eq!(invoke(alpha, &session, context, token, &CONTRACT), AN_STATUS_REVOKED);
  barrier.release();
  let (status, bits) = rx
    .recv_timeout(Duration::from_secs(2))
    .expect("admitted dispatch must be bounded");
  worker.join().unwrap();
  assert_eq!(status, AN_OK);
  assert_eq!(bits, 19);
  assert_eq!(adapter.alpha_endpoint.calls.load(Ordering::Acquire), 1);
  assert!(
    Arc::strong_count(&adapter.alpha_owner) >= 1,
    "owner remains retained during teardown"
  );
}

#[test]
fn normal_stop_waits_for_native_output_tail_and_then_stops_once() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  STOP_CALLS.store(0, Ordering::Release);
  let barrier = DispatchBarrier::new();
  let adapter = install_native_fixture(Some(barrier.clone()));
  let session = create_session().expect("session creation");
  let peer = create_session().expect("peer session creation");
  let alpha = query_native(&session, ALPHA_NAMESPACE);
  let context = open_native(alpha, &session);
  let beta = query_native(&peer, BETA_NAMESPACE);
  let beta_context = open_native(beta, &peer);
  let table = *alpha;
  let session_address = session.context() as usize;
  let token = alpha.interface_token;
  let (tx, rx) = std::sync::mpsc::channel();
  let worker = std::thread::spawn(move || {
    let argument = AnNativeValueV1 {
      kind: AN_NATIVE_KIND_U64,
      reserved: 0,
      bits: 11
    };
    let mut result = AnNativeValueV1::default();
    let status = unsafe {
      table.invoke.unwrap()(
        session_address as *mut c_void,
        token,
        context,
        &BINDING,
        &CONTRACT,
        0,
        &argument,
        1,
        &mut result
      )
    };
    tx.send((status, result.bits)).expect("native result receiver");
  });
  barrier.wait_until_entered();

  let plugin_id = String::from("fixture.native.stop-barrier");
  insert_record(PluginRecord {
    id: plugin_id.clone(),
    version: None,
    dependencies: BTreeMap::new(),
    inventory_key: plugin_id.clone(),
    module: LoadedModule {
      _handle: 0,
      entry: EntryAddress(0)
    },
    session: session.clone(),
    descriptor: Some(PluginDescriptor {
      context: 0,
      start: noop_start,
      frame: noop_frame,
      stop: observed_stop
    }),
    lifecycle: Lifecycle::Active,
    frame_calls: 0,
    stop_calls: 0,
    enable_eligibility: EnableEligibility::NotEligible,
    restart_required: false,
    detail: None,
    inventory_state: None,
    has_main_ui: false,
    has_config_ui: false
  });
  let record = lock_manager().plugins.remove(&plugin_id).expect("fixture stop record");
  normal_stop(record);
  assert_eq!(STOP_CALLS.load(Ordering::Acquire), 0, "stop waits for native output");
  {
    let manager = lock_manager();
    assert_eq!(manager.plugins[&plugin_id].lifecycle, Lifecycle::Draining);
    assert_eq!(manager.plugins[&plugin_id].stop_calls, 0);
  }

  barrier.release();
  assert_eq!(
    rx.recv_timeout(Duration::from_secs(2)).expect("held native dispatch").0,
    AN_OK
  );
  worker.join().expect("native worker");
  assert_eq!(STOP_CALLS.load(Ordering::Acquire), 0);

  let draining = lock_manager().plugins.remove(&plugin_id).expect("draining record");
  normal_stop(draining);
  let (stop_calls, lifecycle) = {
    let manager = lock_manager();
    let record = manager.plugins.get(&plugin_id).expect("stopped record");
    (record.stop_calls, record.lifecycle)
  };
  assert_eq!(stop_calls, 1, "native stop runs exactly once");
  assert_eq!(lifecycle, Lifecycle::Disabled);
  assert_eq!(STOP_CALLS.load(Ordering::Acquire), 1);
  assert_eq!(adapter.alpha_endpoint.calls.load(Ordering::Acquire), 1);
  assert_eq!(
    invoke(beta, &peer, beta_context, beta.interface_token, &CONTRACT),
    AN_OK,
    "closing one session must not revoke a peer"
  );
  peer.revoke();
  println!("NATIVE_STOP_BARRIER_BODY_DONE held_dispatch=admitted output_tail=drained stop_calls=1 peer_owner=retained");
}

#[test]
fn cached_common_table_is_denied_after_admission_close_without_touching_output() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let mut table_ptr = ptr::null();
  with_callback_scope(session.id, CallbackKind::Start, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          1,
          0,
          size_of::<AnMemoryV1>() as u32,
          &mut table_ptr
        )
      },
      AN_OK
    );
  });
  let table = unsafe { &*(table_ptr as *const AnMemoryV1) };
  let target = [0x19u8; 4];
  let mut read_back = [0u8; 4];
  let mut transferred = 0u64;
  assert_eq!(
    unsafe {
      table.read.unwrap()(
        session.context(),
        target.as_ptr() as usize as u64,
        read_back.as_mut_ptr(),
        read_back.len() as u64,
        &mut transferred
      )
    },
    AN_OK
  );
  assert_eq!(read_back, target);

  crate::plugins::common_api::close_session_admission(session.id).expect("close common admission");
  read_back.fill(0xA5);
  transferred = 0xA5A5_A5A5_A5A5_A5A5;
  assert_eq!(
    unsafe {
      table.read.unwrap()(
        session.context(),
        target.as_ptr() as usize as u64,
        read_back.as_mut_ptr(),
        read_back.len() as u64,
        &mut transferred
      )
    },
    AN_STATUS_REVOKED
  );
  assert_eq!(read_back, [0xA5; 4]);
  assert_eq!(transferred, 0xA5A5_A5A5_A5A5_A5A5);
  session.revoke();
}

#[test]
fn actual_host_log_pointer_worker_is_admitted_before_close_and_denied_after_close() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let host = unsafe { &*session.host() };
  let log = host.log.expect("host log pointer");
  let context = host.session_context as usize;

  let before_close = std::thread::spawn(move || unsafe {
    log(
      context as *mut c_void,
      1,
      AnStr {
        ptr: b"worker-before-close".as_ptr(),
        len: 19
      }
    )
  })
  .join()
  .expect("pre-close host log worker");
  assert_eq!(before_close, AN_OK);

  crate::plugins::common_api::close_session_admission(session.id).expect("close common admission");
  let after_close = std::thread::spawn(move || unsafe {
    log(
      context as *mut c_void,
      1,
      AnStr {
        ptr: b"worker-after-close".as_ptr(),
        len: 18
      }
    )
  })
  .join()
  .expect("post-close host log worker");
  assert_eq!(after_close, AN_STATUS_REVOKED);
  session.revoke();
  println!("HOST_LOG_WORKER_GUARD_BODY_DONE before_close=ok after_close=revoked");
}

#[test]
fn actual_host_query_pointer_rejects_worker_without_changing_output() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let host = unsafe { &*session.host() };
  let query = host.query_interface.expect("host query pointer");
  let context = host.session_context as usize;
  let sentinel = 0xA5A5usize;
  let (status, output) = std::thread::spawn(move || {
    let mut output = sentinel as *const c_void;
    let status = unsafe {
      query(
        context as *mut c_void,
        an_str("common.runtime"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    (status, output as usize)
  })
  .join()
  .expect("unauthorized host query worker");
  assert_eq!(status, AN_STATUS_REVOKED);
  assert_eq!(output, sentinel as usize, "rejected query must not touch output");
  session.revoke();
  println!("HOST_QUERY_WORKER_GUARD_BODY_DONE status=revoked output=unchanged");
}

#[test]
fn actual_host_pointers_allow_scoped_calls_before_and_after_admission_close() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let host = unsafe { &*session.host() };
  let log = host.log.expect("host log pointer");
  let query = host.query_interface.expect("host query pointer");
  let context = host.session_context;

  with_callback_scope(session.id, CallbackKind::Start, || {
    assert_eq!(
      unsafe {
        log(
          context,
          1,
          AnStr {
            ptr: b"scoped-before-close".as_ptr(),
            len: 19
          }
        )
      },
      AN_OK
    );
    let mut output = ptr::null();
    assert_eq!(
      unsafe {
        query(
          context,
          an_str("common.runtime"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
    assert!(!output.is_null());
  });

  crate::plugins::common_api::close_session_admission(session.id).expect("close common admission");
  with_callback_scope(session.id, CallbackKind::Stop, || {
    assert_eq!(
      unsafe {
        log(
          context,
          1,
          AnStr {
            ptr: b"scoped-stop-after-close".as_ptr(),
            len: 23
          }
        )
      },
      AN_OK
    );
    let mut output = ptr::null();
    assert_eq!(
      unsafe {
        query(
          context,
          an_str("common.runtime"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
    assert!(!output.is_null());
  });
  session.revoke();
  println!("HOST_SCOPED_POINTER_GUARD_BODY_DONE pre_close=start post_close=stop admitted=ok");
}

#[test]
fn nested_callback_scope_does_not_inherit_stop_exception() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let host = unsafe { &*session.host() };
  let log = host.log.expect("host log pointer");
  let query = host.query_interface.expect("host query pointer");
  let context = host.session_context;
  crate::plugins::common_api::close_session_admission(session.id).expect("close common admission");

  with_callback_scope(session.id, CallbackKind::Stop, || {
    with_callback_scope(session.id, CallbackKind::Frame, || {
      assert_eq!(
        unsafe {
          log(
            context,
            1,
            AnStr {
              ptr: b"nested-frame".as_ptr(),
              len: 12
            }
          )
        },
        AN_STATUS_REVOKED
      );
      let sentinel = 0x5A5Ausize as *const c_void;
      let mut output = sentinel;
      assert_eq!(
        unsafe {
          query(
            context,
            an_str("common.runtime"),
            ABI_MAJOR,
            0,
            size_of::<AnHeader>() as u32,
            &mut output
          )
        },
        AN_STATUS_REVOKED
      );
      assert_eq!(output, sentinel, "nested rejected query must not touch output");
    });

    assert_eq!(
      unsafe {
        log(
          context,
          1,
          AnStr {
            ptr: b"outer-stop".as_ptr(),
            len: 10
          }
        )
      },
      AN_OK
    );
  });
  session.revoke();
  println!("NESTED_STOP_SCOPE_GUARD_BODY_DONE nested=revoked outer_stop=ok");
}

#[test]
fn endpoint_callback_can_reenter_close_and_revoke_without_deadlock() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let adapter = install_native_fixture(None);
  let session = create_session().expect("session creation");
  let alpha = query_native(&session, ALPHA_NAMESPACE);
  let context = open_native(alpha, &session);
  adapter
    .alpha_endpoint
    .arm_reentrant_close_revoke(session.context(), context);
  assert_eq!(
    invoke(alpha, &session, context, alpha.interface_token, &CONTRACT),
    AN_OK
  );
  assert!(session.is_revoked());
  assert_eq!(adapter.alpha_endpoint.calls.load(Ordering::Acquire), 1);
  assert_eq!(
    invoke(alpha, &session, context, alpha.interface_token, &CONTRACT),
    AN_STATUS_REVOKED
  );
}
