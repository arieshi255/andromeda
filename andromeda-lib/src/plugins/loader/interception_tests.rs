//! Another engine using generic interception and shared host lifecycle mechanics.
use super::*;
use andromeda_abi::interception::*;
use andromeda_common::interception::{InterceptionOperation, InterceptionService};
use std::sync::Barrier;

const OP: u64 = 0x201;
struct Block {
  entered: Barrier,
  finish: Barrier,
  original_entered: Barrier,
  original_finish: Barrier,
  posts: AtomicU64
}
unsafe extern "C" fn blocked(
  user: *mut c_void,
  event: *const AnInterceptionEventV1,
  decision: *mut AnInterceptionDecisionV1
) -> AnStatus {
  let block = unsafe { &*(user as *const Block) };
  if unsafe { (*event).phase } == POST {
    block.posts.fetch_add(1, Ordering::Relaxed);
    return AN_OK;
  }
  block.entered.wait();
  block.finish.wait();
  unsafe {
    std::ptr::copy_nonoverlapping(999u32.to_le_bytes().as_ptr(), (*event).payload.cast(), 4);
    (*decision).action = SUPPRESS;
  }
  AN_OK
}
unsafe extern "C" fn fail(
  _: *mut c_void,
  _: *const AnInterceptionEventV1,
  _: *mut AnInterceptionDecisionV1
) -> AnStatus {
  AN_STATUS_FAULT
}
unsafe extern "C" fn tick_count(user: *mut c_void, _: *const andromeda_abi::framework::AnFrameworkTickV1) -> AnStatus {
  unsafe { &*(user as *const AtomicU64) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}
fn subscribe(session: &Session, phase: u32, callback: AnInterceptionCallback, user: usize) {
  let table = unsafe {
    &*(crate::adapters::query_interface(session.context(), INTERCEPTION_NAMESPACE, 1, 0, 56).unwrap()
      as *const AnInterceptionV1)
  };
  let mut handle = AnInterceptionSubscription::default();
  assert_eq!(
    unsafe {
      table.subscribe.unwrap()(
        session.context(),
        OP,
        phase,
        Some(callback),
        user as *mut _,
        &mut handle,
        32
      )
    },
    AN_OK
  );
}

#[test]
fn interception_uses_other_engine_registry_and_defers_stop_during_native_callback() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let service = InterceptionService::new(
    &[InterceptionOperation {
      id: OP,
      payload_size: 4,
      capabilities: MUTATE_PRE | CAN_SUPPRESS
    }],
    Default::default(),
    crate::plugins::session_access()
  )
  .unwrap();
  let framework = super::framework_tests::install_with_interception(Some(service.clone()));
  let a = mock_candidate("interception-a", 0xf101);
  let a_session = a.session.clone();
  let b = mock_candidate("interception-b", 0xf102);
  let b_session = b.session.clone();
  let block = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2),
    original_entered: Barrier::new(2),
    original_finish: Barrier::new(2),
    posts: AtomicU64::new(0)
  });
  subscribe(&a_session, PRE, blocked, Arc::as_ptr(&block) as usize);
  subscribe(&a_session, POST, blocked, Arc::as_ptr(&block) as usize);
  let healthy = Arc::new(AtomicU64::new(0));
  super::framework_tests::subscribe(&b_session, tick_count, Arc::as_ptr(&healthy) as usize);
  let mut bytes = 7u32.to_le_bytes();
  assert_eq!(
    unsafe { service.invoke(OP, &mut bytes, |_| {}) }.callbacks,
    0,
    "start gating applies to interception too"
  );
  lock_manager().pending.extend([a, b]);
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  let render_context = context.clone();
  let controller_block = block.clone();
  let controller = std::thread::spawn(move || {
    controller_block.entered.wait();
    crate::plugins::request_disable("interception-a");
    let before = MOCK_FRAMES.load(Ordering::Acquire);
    draw_lifecycle_frame(&render_context);
    assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 0);
    assert_eq!(lock_manager().plugins["interception-a"].lifecycle, Lifecycle::Draining);
    assert!(MOCK_FRAMES.load(Ordering::Acquire) > before);
    controller_block.finish.wait();
    controller_block.original_entered.wait();
    draw_lifecycle_frame(&render_context);
    assert_eq!(
      MOCK_STOPS.load(Ordering::Acquire),
      0,
      "normal stop must remain deferred while original consumes the operation payload"
    );
    assert_eq!(lock_manager().plugins["interception-a"].lifecycle, Lifecycle::Draining);
    controller_block.original_finish.wait();
  });
  let originals = AtomicU64::new(0);
  let outcome = unsafe {
    service.invoke(OP, &mut bytes, |bytes| {
      assert_eq!(
        u32::from_le_bytes(bytes.try_into().unwrap()),
        7,
        "closed session cannot commit pending mutation/suppression"
      );
      originals.fetch_add(1, Ordering::Relaxed);
      block.original_entered.wait();
      block.original_finish.wait();
    })
  };
  assert!(outcome.original_called && !outcome.suppressed);
  assert_eq!(originals.load(Ordering::Acquire), 1);
  controller.join().unwrap();
  assert_eq!(block.posts.load(Ordering::Acquire), 0);
  draw_lifecycle_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  assert_eq!(lock_manager().plugins["interception-a"].lifecycle, Lifecycle::Disabled);
  assert_eq!(unsafe { service.invoke(OP, &mut bytes, |_| {}) }.callbacks, 0);
  assert_eq!(unsafe { framework.tick() }.unwrap(), 1);
  subscribe(&b_session, PRE, fail, 0);
  let outcome = unsafe { service.invoke(OP, &mut bytes, |_| {}) };
  assert!(outcome.original_called && !outcome.suppressed);
  assert_eq!(checked_session_id(b_session.context()), Err(AN_STATUS_REVOKED));
  assert_eq!(
    unsafe { framework.tick() }.unwrap(),
    0,
    "interception failure closes ordinary access and peer framework delivery via shared session policy"
  );
  draw_lifecycle_frame(&context);
  assert_eq!(
    lock_manager().plugins["interception-b"].lifecycle,
    Lifecycle::Quarantined
  );
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  println!(
    "INTERCEPTION_HOST_BODY_DONE other_engine=verified stop=deferred_through_original pending_effects=discarded late_post=blocked original=once peer_service=fault_gated"
  );
  reset_test_state();
}
