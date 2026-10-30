//! Default-game-free host proves borrowed lifecycle scopes and deferred stop.
use super::*;
use andromeda_abi::object_lifecycle::*;
use andromeda_common::object_lifecycle::{LifecycleObject, ObjectLifecycleOperation, ObjectLifecycleService};
use std::sync::Barrier;
const OP: u64 = 0x501;
struct Block {
  entered: Barrier,
  finish: Barrier,
  original: Barrier,
  original_finish: Barrier,
  posts: AtomicU64
}
unsafe extern "C" fn blocked(user: *mut c_void, event: *const AnObjectLifecycleEventV1) -> AnStatus {
  let b = unsafe { &*(user as *const Block) };
  let e = unsafe { &*event };
  if e.phase == POST {
    b.posts.fetch_add(1, Ordering::Relaxed);
    return AN_OK;
  }
  assert_eq!(e.flags, RECEIVER_VALID);
  unsafe { e.receiver.cast::<u32>().write_unaligned(91) };
  b.entered.wait();
  b.finish.wait();
  AN_OK
}
unsafe extern "C" fn healthy(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
  unsafe { &*(user as *const AtomicU64) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}
unsafe extern "C" fn tick_count(user: *mut c_void, _: *const andromeda_abi::framework::AnFrameworkTickV1) -> AnStatus {
  unsafe { &*(user as *const AtomicU64) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}
unsafe extern "C" fn fail(_: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
  AN_STATUS_FAULT
}
fn subscribe(s: &Session, phase: u32, callback: AnObjectLifecycleCallback, user: usize) {
  let table = unsafe {
    &*(crate::adapters::query_interface(s.context(), OBJECT_LIFECYCLE_NAMESPACE, 1, 0, 56).unwrap()
      as *const AnObjectLifecycleV1)
  };
  let filter = AnObjectLifecycleFilterV1 {
    header: AnHeader {
      struct_size: 40,
      major: 1,
      minor: 0
    },
    kind: FILTER_ID,
    object_id: 7,
    name: std::ptr::null(),
    name_len: 0,
    reserved: 0
  };
  let mut h = AnObjectLifecycleSubscription::default();
  assert_eq!(
    unsafe {
      table.subscribe.unwrap()(
        s.context(),
        OP,
        phase,
        &filter,
        Some(callback),
        user as *mut _,
        &mut h,
        32
      )
    },
    AN_OK
  );
}
#[test]
fn other_engine_lifecycle_holds_session_through_original_and_faults_peer_services() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let service = ObjectLifecycleService::new(
    &[ObjectLifecycleOperation {
      id: OP,
      payload_size: 0,
      capabilities: RECEIVER_PRE | RECEIVER_POST
    }],
    Default::default(),
    crate::plugins::session_access()
  )
  .unwrap();
  let framework = super::framework_tests::install_with_lifecycle(service.clone());
  let a = mock_candidate("lifecycle-a", 0xf201);
  let a_session = a.session.clone();
  let b = mock_candidate("lifecycle-b", 0xf202);
  let b_session = b.session.clone();
  let block = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2),
    original: Barrier::new(2),
    original_finish: Barrier::new(2),
    posts: AtomicU64::new(0)
  });
  subscribe(&a_session, PRE, blocked, Arc::as_ptr(&block) as usize);
  subscribe(&a_session, POST, blocked, Arc::as_ptr(&block) as usize);
  let calls = Arc::new(AtomicU64::new(0));
  subscribe(&b_session, POST, healthy, Arc::as_ptr(&calls) as usize);
  let ticks = Arc::new(AtomicU64::new(0));
  super::framework_tests::subscribe(&b_session, tick_count, Arc::as_ptr(&ticks) as usize);
  let mut receiver = 7u32;
  let ptr = (&mut receiver as *mut u32).cast();
  let object = || LifecycleObject {
    receiver: ptr,
    id: 7,
    name: b"OtherEngineObject"
  };
  unsafe { service.invoke(OP, object(), &mut [], |_| {}) };
  assert_eq!(receiver, 7, "start must complete before native lifecycle delivery");
  lock_manager().pending.extend([a, b]);
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  let render = context.clone();
  let controller_block = block.clone();
  let controller = std::thread::spawn(move || {
    controller_block.entered.wait();
    crate::plugins::request_disable("lifecycle-a");
    let before = MOCK_FRAMES.load(Ordering::Acquire);
    draw_lifecycle_frame(&render);
    assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 0);
    assert_eq!(lock_manager().plugins["lifecycle-a"].lifecycle, Lifecycle::Draining);
    assert!(MOCK_FRAMES.load(Ordering::Acquire) > before);
    controller_block.finish.wait();
    controller_block.original.wait();
    draw_lifecycle_frame(&render);
    assert_eq!(
      MOCK_STOPS.load(Ordering::Acquire),
      0,
      "a returned PRE is not the end of native consumption"
    );
    assert_eq!(lock_manager().plugins["lifecycle-a"].lifecycle, Lifecycle::Draining);
    controller_block.original_finish.wait();
  });
  let originals = AtomicU64::new(0);
  unsafe {
    service.invoke(OP, object(), &mut [], |_| {
      assert_eq!(
        ptr.cast::<u32>().read_unaligned(),
        91,
        "native API side effects persist; lifecycle is not scratch rollback"
      );
      originals.fetch_add(1, Ordering::Relaxed);
      block.original.wait();
      block.original_finish.wait();
    })
  };
  controller.join().unwrap();
  assert_eq!(originals.load(Ordering::Acquire), 1);
  assert_eq!(block.posts.load(Ordering::Acquire), 0);
  assert_eq!(calls.load(Ordering::Acquire), 1);
  draw_lifecycle_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  assert_eq!(lock_manager().plugins["lifecycle-a"].lifecycle, Lifecycle::Disabled);
  unsafe { service.invoke(OP, object(), &mut [], |_| {}) };
  assert_eq!(calls.load(Ordering::Acquire), 2);
  assert_eq!(block.posts.load(Ordering::Acquire), 0);
  assert_eq!(unsafe { framework.tick() }.unwrap(), 1);
  subscribe(&b_session, PRE, fail, 0);
  unsafe { service.invoke(OP, object(), &mut [], |_| {}) };
  assert_eq!(calls.load(Ordering::Acquire), 2, "fault closes captured POST");
  assert_eq!(checked_session_id(b_session.context()), Err(AN_STATUS_REVOKED));
  assert_eq!(unsafe { framework.tick() }.unwrap(), 0);
  draw_lifecycle_frame(&context);
  assert_eq!(lock_manager().plugins["lifecycle-b"].lifecycle, Lifecycle::Quarantined);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  println!(
    "OBJECT_LIFECYCLE_HOST_BODY_DONE other_engine=verified borrowed_write=native stop=deferred_through_original healthy=progressed late_post=blocked fault=peer_gated"
  );
  reset_test_state();
}
