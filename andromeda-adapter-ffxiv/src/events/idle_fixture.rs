//! No-plugin source cost and original input routing, in a fresh controlled process.
use super::{
  Producer,
  integration_tests::{export, native_fixture}
};
use andromeda_abi::{object_lifecycle::*, *};
use andromeda_common::{
  adapters::{InterfaceProvider, SessionAccess},
  object_lifecycle::ObjectLifecycleService
};
use andromeda_ffxiv_api::object_lifecycle::*;
use andromeda_native::support::Admission;
use std::{
  ffi::c_void,
  sync::{
    Arc,
    atomic::{AtomicUsize, Ordering}
  },
  time::{Duration, Instant}
};
struct Access(usize);
impl SessionAccess for Access {
  fn validate(&self, c: *mut c_void) -> Result<u64, AnStatus> {
    if c as usize == self.0 { Ok(1) } else { Err(AN_STATUS_REVOKED) }
  }
}
unsafe extern "C" fn observed(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
  unsafe { &*(user as *const AtomicUsize) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}
#[test]
#[ignore = "requires independent event producer DLL; run fresh-process idle fixture"]
fn no_subscribers_preserve_native_input_and_avoid_discovery_work() {
  let (_, metadata, runtime) = native_fixture();
  let context = Box::leak(Box::new(0u8)) as *mut u8 as usize;
  let service = ObjectLifecycleService::new(
    &super::lifecycle::OPERATIONS,
    Admission::new(),
    Arc::new(Access(context))
  )
  .unwrap();
  service.bind_session(1, context).unwrap();
  let producer = Producer::new(runtime.clone()).unwrap();
  producer.attach_lifecycle(service.clone()).unwrap();
  let snapshot = unsafe { export::<unsafe extern "C" fn(*mut u64)>(metadata.handle, b"producer_route_snapshot\0") };
  let counter = unsafe { export::<unsafe extern "system" fn(u32) -> u32>(metadata.handle, b"producer_counter\0") };
  let tick = unsafe { export::<unsafe extern "system" fn() -> u8>(metadata.handle, b"producer_run_tick\0") };
  let run = unsafe { export::<unsafe extern "C" fn(u32) -> u32>(metadata.handle, b"producer_idle_loop\0") };
  let mouse = unsafe { export::<unsafe extern "C" fn(u32) -> u32>(metadata.handle, b"addon_fixture_mouse\0") };
  let tables = || {
    let mut v = [0; 4];
    unsafe { snapshot(v.as_mut_ptr()) };
    v
  };
  let original = tables();
  unsafe { export::<unsafe extern "system" fn()>(metadata.handle, b"producer_publish_framework\0")() };
  let _ = min_hook_rs::initialize();
  producer.start().unwrap();
  let deadline = Instant::now() + Duration::from_secs(5);
  while producer.tick_hook.get().is_none() && Instant::now() < deadline {
    std::thread::sleep(Duration::from_millis(10));
  }
  assert!(producer.tick_hook.get().is_some());
  assert_eq!(unsafe { tick() }, 1);
  assert_eq!(
    unsafe { mouse(0) },
    1,
    "native mouse-down/up/click originals must execute"
  );
  let ui_before = unsafe { counter(2) };
  let started = Instant::now();
  assert_eq!(unsafe { run(5000) }, 1);
  let elapsed = started.elapsed();
  let route_getters = unsafe { counter(2) } - ui_before;
  let before = unsafe { counter(2) };
  for _ in 0..100 {
    assert_eq!(unsafe { tick() }, 1);
  }
  let discovery_getters = unsafe { counter(2) } - before;
  let rewritten = tables() != original;
  println!(
    "IDLE_LIFECYCLE_MEASURED calls=10000 elapsed_ms={:.3} route_getters={} discovery_getters={} vptr_rewritten={} mouse=forwarded",
    elapsed.as_secs_f64() * 1000.0,
    route_getters,
    discovery_getters,
    rewritten
  );
  if std::env::var_os("ANDROMEDA_IDLE_BASELINE").is_some() {
    producer.deactivate();
    return;
  }
  assert!(
    !rewritten,
    "no registration must mean no shadowing of original game objects"
  );
  assert_eq!(route_getters, 0);
  assert_eq!(discovery_getters, 0);
  let initialize = unsafe { export::<unsafe extern "C" fn(u32)>(metadata.handle, b"addon_fixture_initialize\0") };
  let object = unsafe { export::<unsafe extern "C" fn(u32) -> u64>(metadata.handle, b"addon_fixture_object\0") };
  unsafe { initialize(2) };
  assert_eq!(
    unsafe { std::ptr::read_unaligned(object(2) as *const u64) },
    original[3],
    "idle Initialize must not install a shadow table on a fresh object"
  );
  assert_eq!(unsafe { mouse(2) }, 1);
  let table = unsafe { &*(service.resolve(context as *mut _).unwrap().as_ptr() as *const AnObjectLifecycleV1) };
  let filter = AnObjectLifecycleFilterV1 {
    header: AnHeader {
      struct_size: 40,
      major: 1,
      minor: 0
    },
    kind: FILTER_ALL,
    object_id: 0,
    name: std::ptr::null(),
    name_len: 0,
    reserved: 0
  };
  let calls = Box::leak(Box::new(AtomicUsize::new(0)));
  let subscribe = |operation| {
    let mut h = AnObjectLifecycleSubscription::default();
    assert_eq!(
      unsafe {
        table.subscribe.unwrap()(
          context as *mut _,
          operation,
          PRE,
          &filter,
          Some(observed),
          calls as *const _ as *mut _,
          &mut h,
          32
        )
      },
      AN_OK
    );
    h
  };
  let show = subscribe(AGENT_SHOW);
  let draw = subscribe(ADDON_DRAW);
  assert_eq!(service.activate_session(1), AN_OK);
  assert_eq!(unsafe { tick() }, 1);
  assert_ne!(tables(), original);
  let before = unsafe { counter(2) };
  assert_eq!(unsafe { run(5000) }, 1);
  assert_eq!(
    unsafe { counter(2) },
    before,
    "unsubscribed agent Update must not resolve identity even while Show is subscribed"
  );
  assert_eq!(calls.load(Ordering::Relaxed), 5000);
  for h in [show, draw] {
    let mut out = andromeda_abi::lifecycle::AnSubscriptionStateV1::default();
    assert_eq!(
      unsafe { table.unsubscribe.unwrap()(context as *mut _, h, &mut out, 16) },
      AN_OK
    );
    assert_eq!(out.flags, 3);
  }
  // Handles deliberately remain unreleased: closed registrations cannot keep
  // observation/discovery work alive. Already published tables stay resident.
  let split = unsafe { export::<unsafe extern "C" fn(u32) -> u64>(metadata.handle, b"addon_fixture_split_receiver\0") };
  assert_ne!(unsafe { split(0) }, 0);
  let guard =
    unsafe { export::<unsafe extern "C" fn(u32, u32) -> i32>(metadata.handle, b"addon_fixture_guard_metadata\0") };
  assert_ne!(unsafe { guard(0, 1) }, 0);
  assert_eq!(
    unsafe { mouse(0) },
    1,
    "idle input must not need receiver name/ID memory"
  );
  assert_ne!(unsafe { guard(0, 0) }, 0);
  let before = unsafe { counter(2) };
  let started = Instant::now();
  assert_eq!(unsafe { run(5000) }, 1);
  println!(
    "IDLE_LIFECYCLE_RESIDENT_MEASURED calls=10000 elapsed_ms={:.3} callbacks=zero",
    started.elapsed().as_secs_f64() * 1000.0
  );
  assert_eq!(unsafe { counter(2) }, before);
  unsafe { initialize(2) };
  assert_eq!(
    unsafe { std::ptr::read_unaligned(object(2) as *const u64) },
    original[3]
  );
  assert_eq!(unsafe { mouse(2) }, 1);
  assert_eq!(calls.load(Ordering::Relaxed), 5000);
  assert_eq!(unsafe { tick() }, 1);
  assert_eq!(unsafe { counter(2) }, before);
  for h in [show, draw] {
    assert_eq!(unsafe { table.release.unwrap()(context as *mut _, h) }, AN_OK);
  }
  producer.deactivate();
  println!(
    "IDLE_LIFECYCLE_NO_SUBSCRIBER_BODY_DONE fresh_vptrs=unchanged idle_getters=zero per_operation=bypassed closed_handles=idle protected_metadata_mouse=forwarded originals=once"
  );
}
