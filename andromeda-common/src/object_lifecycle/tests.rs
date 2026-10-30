use super::*;
use andromeda_abi::lifecycle::AN_SUBSCRIPTION_CLOSED;
use std::sync::{
  Barrier, Mutex,
  atomic::{AtomicBool, AtomicUsize}
};
const OP: u64 = 0x301;
struct Access {
  contexts: [usize; 2],
  revoked: AtomicBool
}
impl SessionAccess for Access {
  fn validate(&self, c: *mut c_void) -> Result<u64, AnStatus> {
    if self.revoked.load(Ordering::Acquire) {
      return Err(AN_STATUS_REVOKED);
    }
    self
      .contexts
      .iter()
      .position(|x| *x == c as usize)
      .map(|n| n as u64 + 1)
      .ok_or(AN_STATUS_REVOKED)
  }
}
struct Fixture {
  service: Arc<ObjectLifecycleService>,
  access: Arc<Access>
}
impl Fixture {
  fn new(capabilities: u32) -> Self {
    let contexts = [
      Box::leak(Box::new(0u8)) as *mut u8 as usize,
      Box::leak(Box::new(0u8)) as *mut u8 as usize
    ];
    let access = Arc::new(Access {
      contexts,
      revoked: AtomicBool::new(false)
    });
    let service = ObjectLifecycleService::new(
      &[ObjectLifecycleOperation {
        id: OP,
        payload_size: 8,
        capabilities
      }],
      Admission::new(),
      access.clone()
    )
    .unwrap();
    for (n, c) in contexts.iter().enumerate() {
      service.bind_session(n as u64 + 1, *c).unwrap();
    }
    Self { service, access }
  }
  fn c(&self, id: u64) -> *mut c_void {
    self.access.contexts[id as usize - 1] as *mut _
  }
  fn sub(&self, id: u64, phase: u32, filter: Filter, callback: AnObjectLifecycleCallback, user: usize) -> Handle {
    self
      .service
      .subscribe(self.c(id), OP, phase, filter, callback, user)
      .unwrap()
  }
  fn activate(&self) {
    assert_eq!(self.service.activate_session(1), AN_OK);
    assert_eq!(self.service.activate_session(2), AN_OK);
  }
}
impl Drop for Fixture {
  fn drop(&mut self) {
    self.service.close_session(1);
    self.service.close_session(2);
  }
}
fn object(receiver: *mut c_void) -> LifecycleObject<'static> {
  LifecycleObject {
    receiver,
    id: 0,
    name: b"Window"
  }
}
struct Observe {
  log: Mutex<Vec<(u32, u64, u64, u32)>>,
  fail: bool
}
unsafe extern "C" fn observe(user: *mut c_void, event: *const AnObjectLifecycleEventV1) -> AnStatus {
  let state = unsafe { &*(user as *const Observe) };
  let e = unsafe { &*event };
  let value = unsafe { std::ptr::read_unaligned(e.payload.cast::<u64>()) };
  assert_eq!(
    unsafe { std::slice::from_raw_parts(e.name, e.name_len as usize) },
    b"Window"
  );
  assert!(!e.receiver.is_null());
  unsafe { e.receiver.cast::<u32>().write_unaligned(e.phase) };
  state.log.lock().unwrap().push((e.phase, e.invocation, value, e.flags));
  if state.fail { AN_STATUS_FAULT } else { AN_OK }
}
unsafe extern "C" fn count(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
  unsafe { &*(user as *const AtomicUsize) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

#[test]
fn source_interest_tracks_open_handles_not_activation_or_retained_snapshots() {
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  let calls = AtomicUsize::new(0);
  assert!(!f.service.has_any_interest());
  assert!(!f.service.has_interest(OP));
  assert!(!f.service.has_interest(OP + 1));
  let a = f.sub(1, PRE, Filter::All, count, &calls as *const _ as usize);
  let b = f.sub(2, POST, Filter::All, count, &calls as *const _ as usize);
  assert!(
    f.service.has_interest(OP),
    "dormant start registrations still need early discovery"
  );
  let mut receiver = 0u32;
  let mut payload = [0; 8];
  unsafe {
    f.service
      .invoke(OP, object((&mut receiver as *mut u32).cast()), &mut payload, |_| {})
  };
  assert_eq!(calls.load(Ordering::Relaxed), 0);
  f.activate();
  let retained = f
    .service
    .registry
    .snapshot(f.service.registry.cutoff(), |_| true)
    .unwrap();
  assert_eq!(retained.len(), 2);
  for _ in 0..2 {
    f.service.cleanup(f.c(1), a, true, false).unwrap();
  }
  assert!(f.service.has_interest(OP));
  f.service.cleanup(f.c(2), b, true, false).unwrap();
  assert!(
    !f.service.has_any_interest(),
    "closed, unreleased and captured handles must be idle"
  );
  f.service.cleanup(f.c(1), a, false, true).unwrap();
  f.service.cleanup(f.c(2), b, false, true).unwrap();
  drop(retained);
  assert!(!f.service.has_any_interest());
  println!(
    "OBJECT_LIFECYCLE_INTEREST_BODY_DONE dormant=discovered closed_unreleased=idle captured_arcs=not_interest double_close=once"
  );
}

#[test]
fn fault_and_owner_session_close_remove_interest_without_waiting_for_release() {
  unsafe extern "C" fn fail(_: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
    AN_STATUS_FAULT
  }
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  let calls = AtomicUsize::new(0);
  f.sub(1, PRE, Filter::All, fail, 0);
  f.sub(1, POST, Filter::All, count, &calls as *const _ as usize);
  f.sub(2, POST, Filter::All, count, &calls as *const _ as usize);
  f.activate();
  let mut receiver = 0u32;
  let mut payload = [0; 8];
  unsafe {
    f.service
      .invoke(OP, object((&mut receiver as *mut u32).cast()), &mut payload, |_| {})
  };
  assert_eq!(f.service.session_failure(1), Some(AN_STATUS_FAULT));
  assert_eq!(calls.load(Ordering::Relaxed), 1);
  assert!(f.service.has_interest(OP));
  f.service.close_session(2);
  assert!(!f.service.has_any_interest());
  let g = Fixture::new(RECEIVER_PRE);
  g.sub(1, PRE, Filter::All, count, &calls as *const _ as usize);
  assert!(g.service.has_any_interest());
  g.service.registry.close_owner();
  assert!(!g.service.has_any_interest());
}

#[test]
fn idle_original_keeps_reentry_exclusion_when_native_work_registers_a_listener() {
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  f.activate();
  let calls = AtomicUsize::new(0);
  let mut receiver = 0u32;
  let ptr = (&mut receiver as *mut u32).cast();
  let mut payload = [0; 8];
  unsafe {
    f.service.invoke(OP, object(ptr), &mut payload, |_| {
      f.sub(1, PRE, Filter::All, count, &calls as *const _ as usize);
      let mut nested = [0; 8];
      f.service.invoke(OP, object(ptr), &mut nested, |_| {});
    })
  };
  assert_eq!(calls.load(Ordering::Relaxed), 0);
  unsafe { f.service.invoke(OP, object(ptr), &mut payload, |_| {}) };
  assert_eq!(calls.load(Ordering::Relaxed), 1);
}

#[test]
fn concurrent_registration_and_cleanup_leave_no_phantom_interest() {
  let f = Arc::new(Fixture::new(RECEIVER_PRE));
  let calls = Arc::new(AtomicUsize::new(0));
  let start = Arc::new(Barrier::new(8));
  let mut workers = Vec::new();
  for _ in 0..8 {
    let (f, calls, start) = (f.clone(), calls.clone(), start.clone());
    workers.push(std::thread::spawn(move || {
      start.wait();
      for _ in 0..64 {
        let h = f.sub(1, PRE, Filter::All, count, Arc::as_ptr(&calls) as usize);
        assert!(f.service.has_interest(OP));
        f.service.cleanup(f.c(1), h, true, false).unwrap();
        f.service.cleanup(f.c(1), h, true, false).unwrap();
        f.service.cleanup(f.c(1), h, false, true).unwrap();
      }
    }));
  }
  for worker in workers {
    worker.join().unwrap();
  }
  assert!(!f.service.has_any_interest());
  println!("OBJECT_LIFECYCLE_INTEREST_RACE_BODY_DONE concurrent_registrations=512 final_interest=zero");
}
#[test]
fn filters_order_borrowed_receivers_and_post_observe_original() {
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  let state = Box::new(Observe {
    log: Mutex::new(Vec::new()),
    fail: false
  });
  let missed = AtomicUsize::new(0);
  f.sub(1, PRE, Filter::All, observe, state.as_ref() as *const _ as usize);
  f.sub(2, PRE, Filter::Id(0), observe, state.as_ref() as *const _ as usize);
  f.sub(
    1,
    POST,
    Filter::Name(b"Window".to_vec()),
    observe,
    state.as_ref() as *const _ as usize
  );
  f.sub(
    1,
    PRE,
    Filter::Name(b"window".to_vec()),
    count,
    &missed as *const _ as usize
  );
  f.sub(2, PRE, Filter::Id(1), count, &missed as *const _ as usize);
  let mut receiver = 0u32;
  let ptr = (&mut receiver as *mut u32).cast();
  let mut bytes = 1u64.to_le_bytes();
  unsafe { f.service.invoke(OP, object(ptr), &mut bytes, |_| {}) };
  assert!(state.log.lock().unwrap().is_empty());
  f.activate();
  let result = unsafe {
    f.service.invoke(OP, object(ptr), &mut bytes, |p| {
      assert_eq!(ptr.cast::<u32>().read_unaligned(), PRE);
      p.copy_from_slice(&7u64.to_le_bytes());
      55
    })
  };
  assert_eq!(result, 55);
  assert_eq!(receiver, POST);
  assert_eq!(missed.load(Ordering::Acquire), 0);
  let log = state.log.lock().unwrap();
  assert_eq!(log.len(), 3);
  assert_eq!((log[0].0, log[0].2), (PRE, 1));
  assert_eq!((log[1].0, log[1].2), (PRE, 1));
  assert_eq!(
    (log[2].0, log[2].2, log[2].3),
    (POST, 7, RECEIVER_VALID | ORIGINAL_RETURNED)
  );
  assert_eq!(log[0].1, log[2].1);
  println!(
    "OBJECT_LIFECYCLE_FILTER_BODY_DONE all=id_zero=name exact_case=verified borrowed_write=original post=updated"
  );
}
#[test]
fn cutoff_self_cleanup_and_failure_never_skip_or_retry_original() {
  struct Nested {
    service: Arc<ObjectLifecycleService>,
    context: usize,
    handle: Mutex<Option<Handle>>,
    calls: AtomicUsize,
    late: AtomicUsize
  }
  unsafe extern "C" fn pre(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
    let n = unsafe { &*(user as *const Nested) };
    n.calls.fetch_add(1, Ordering::Relaxed);
    n.service
      .subscribe(
        n.context as *mut _,
        OP,
        POST,
        Filter::All,
        count,
        &n.late as *const _ as usize
      )
      .unwrap();
    let h = n.handle.lock().unwrap().unwrap();
    let s = n.service.cleanup(n.context as *mut _, h, true, false).unwrap();
    assert_eq!(s.flags, AN_SUBSCRIPTION_CLOSED);
    assert_eq!(
      n.service.cleanup(n.context as *mut _, h, false, true).unwrap_err(),
      AN_STATUS_NOT_READY
    );
    AN_OK
  }
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  let n = Box::new(Nested {
    service: f.service.clone(),
    context: f.c(1) as usize,
    handle: Mutex::new(None),
    calls: AtomicUsize::new(0),
    late: AtomicUsize::new(0)
  });
  let h = f.sub(1, PRE, Filter::All, pre, n.as_ref() as *const _ as usize);
  *n.handle.lock().unwrap() = Some(h);
  let bad = Box::new(Observe {
    log: Mutex::new(Vec::new()),
    fail: true
  });
  let mut receiver = 0u32;
  f.sub(2, PRE, Filter::All, observe, bad.as_ref() as *const _ as usize);
  f.sub(2, POST, Filter::All, observe, bad.as_ref() as *const _ as usize);
  f.activate();
  let originals = AtomicUsize::new(0);
  let mut bytes = 0u64.to_le_bytes();
  for expected in [0, 1] {
    unsafe {
      f.service
        .invoke(OP, object((&mut receiver as *mut u32).cast()), &mut bytes, |_| {
          originals.fetch_add(1, Ordering::Relaxed);
        })
    };
    assert_eq!(n.late.load(Ordering::Acquire), expected);
  }
  assert_eq!(originals.load(Ordering::Acquire), 2);
  assert_eq!(n.calls.load(Ordering::Acquire), 1);
  assert_eq!(bad.log.lock().unwrap().len(), 1);
  assert_eq!(f.service.session_failure(2), Some(AN_STATUS_FAULT));
  f.service.cleanup(f.c(1), h, false, true).unwrap();
  println!(
    "OBJECT_LIFECYCLE_CUTOFF_BODY_DONE late_post=next_operation self_cleanup=physical fault=isolated original=once"
  );
}
#[test]
fn same_object_recursion_is_original_only_and_unwind_releases_scope() {
  struct Reenter {
    service: Arc<ObjectLifecycleService>,
    calls: AtomicUsize,
    originals: AtomicUsize
  }
  unsafe extern "C" fn pre(user: *mut c_void, event: *const AnObjectLifecycleEventV1) -> AnStatus {
    let n = unsafe { &*(user as *const Reenter) };
    n.calls.fetch_add(1, Ordering::Relaxed);
    let mut bytes = 0u64.to_le_bytes();
    unsafe {
      n.service.invoke(OP, object((*event).receiver), &mut bytes, |_| {
        n.originals.fetch_add(1, Ordering::Relaxed);
      })
    };
    AN_OK
  }
  let f = Fixture::new(RECEIVER_PRE);
  let n = Box::new(Reenter {
    service: f.service.clone(),
    calls: AtomicUsize::new(0),
    originals: AtomicUsize::new(0)
  });
  f.sub(1, PRE, Filter::All, pre, n.as_ref() as *const _ as usize);
  f.activate();
  let mut bytes = 0u64.to_le_bytes();
  let ptr = std::ptr::dangling_mut::<u32>().cast();
  let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
    f.service.invoke(OP, object(ptr), &mut bytes, |_| {
      n.originals.fetch_add(1, Ordering::Relaxed);
      panic!("original failure");
    })
  }));
  assert!(failed.is_err());
  unsafe {
    f.service.invoke(OP, object(ptr), &mut bytes, |_| {
      n.originals.fetch_add(1, Ordering::Relaxed);
    })
  };
  assert_eq!(n.originals.load(Ordering::Acquire), 4);
  assert_eq!(n.calls.load(Ordering::Acquire), 2);
}
#[test]
fn post_invalid_receiver_is_hidden_and_invalid_driver_falls_back() {
  unsafe extern "C" fn post(_: *mut c_void, event: *const AnObjectLifecycleEventV1) -> AnStatus {
    let e = unsafe { &*event };
    assert!(e.receiver.is_null());
    assert_eq!(e.flags, ORIGINAL_RETURNED);
    AN_OK
  }
  let f = Fixture::new(RECEIVER_PRE);
  f.sub(1, POST, Filter::All, post, 0);
  f.activate();
  let mut bytes = 0u64.to_le_bytes();
  let calls = AtomicUsize::new(0);
  for op in [OP, OP + 1] {
    unsafe {
      f.service
        .invoke(op, object(std::ptr::dangling_mut::<u8>().cast()), &mut bytes, |_| {
          calls.fetch_add(1, Ordering::Relaxed);
        })
    };
  }
  unsafe {
    f.service
      .invoke(OP, object(std::ptr::null_mut()), &mut bytes[..2], |_| {
        calls.fetch_add(1, Ordering::Relaxed);
      })
  };
  assert_eq!(calls.load(Ordering::Acquire), 3);
}

#[test]
fn pre_only_rejects_post_and_retains_no_destroyed_receiver_view() {
  let f = Fixture::new(RECEIVER_PRE | PRE_ONLY);
  let calls = AtomicUsize::new(0);
  f.sub(1, PRE, Filter::All, count, &calls as *const _ as usize);
  assert_eq!(
    f.service
      .subscribe(f.c(1), OP, POST, Filter::All, count, 0)
      .unwrap_err(),
    AN_STATUS_UNSUPPORTED
  );
  f.activate();
  let receiver = Box::into_raw(Box::new(7u8));
  let mut p = [0u8; 8];
  let result = unsafe {
    f.service.invoke(OP, object(receiver.cast()), &mut p, |_| {
      drop(Box::from_raw(receiver));
      71
    })
  };
  assert_eq!(result, 71);
  assert_eq!(calls.load(Ordering::Acquire), 1);
  assert!(f.service.session_quiescent(1));
  println!("OBJECT_LIFECYCLE_FINALIZE_BODY_DONE post=unsupported original=once receiver=destroyed");
}
#[test]
fn close_is_nonblocking_through_original_and_concurrent_callbacks() {
  struct Block {
    entered: Barrier,
    finish: Barrier,
    original: Barrier,
    original_finish: Barrier
  }
  unsafe extern "C" fn blocked(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
    let b = unsafe { &*(user as *const Block) };
    b.entered.wait();
    b.finish.wait();
    AN_OK
  }
  let f = Fixture::new(RECEIVER_PRE | RECEIVER_POST);
  let b = Arc::new(Block {
    entered: Barrier::new(3),
    finish: Barrier::new(3),
    original: Barrier::new(3),
    original_finish: Barrier::new(3)
  });
  let h = f.sub(1, PRE, Filter::All, blocked, Arc::as_ptr(&b) as usize);
  let posts = Arc::new(AtomicUsize::new(0));
  f.sub(1, POST, Filter::All, count, Arc::as_ptr(&posts) as usize);
  f.activate();
  let workers = (0..2)
    .map(|_| {
      let s = f.service.clone();
      let b = b.clone();
      std::thread::spawn(move || {
        let mut p = 0u64.to_le_bytes();
        unsafe {
          s.invoke(OP, object(std::ptr::dangling_mut::<u8>().cast()), &mut p, |_| {
            b.original.wait();
            b.original_finish.wait();
          })
        };
      })
    })
    .collect::<Vec<_>>();
  b.entered.wait();
  f.service.close_session(1);
  f.access.revoked.store(true, Ordering::Release);
  assert!(!f.service.session_quiescent(1));
  assert_eq!(
    f.service.cleanup(f.c(1), h, false, true).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  b.finish.wait();
  b.original.wait();
  assert!(!f.service.session_quiescent(1));
  f.service.cleanup(f.c(1), h, false, true).unwrap();
  b.original_finish.wait();
  for w in workers {
    w.join().unwrap();
  }
  assert!(f.service.session_quiescent(1));
  assert_eq!(posts.load(Ordering::Acquire), 0);
  println!("OBJECT_LIFECYCLE_QUIESCENCE_BODY_DONE concurrent=2 close=nonblocking original=retained late_post=blocked");
}
#[test]
fn ffi_filter_copies_names_and_typed_cleanup_survives_revoke() {
  let f = Fixture::new(0);
  let mut name = b"Window".to_vec();
  let filter = AnObjectLifecycleFilterV1 {
    header: header::<AnObjectLifecycleFilterV1>(),
    kind: FILTER_NAME,
    object_id: 0,
    name: name.as_ptr(),
    name_len: 6,
    reserved: 0
  };
  let mut h = Handle::default();
  let calls = AtomicUsize::new(0);
  assert_eq!(
    unsafe {
      ffi::TABLE.subscribe.unwrap()(
        f.c(1),
        OP,
        PRE,
        &filter,
        Some(count),
        (&calls as *const AtomicUsize).cast_mut().cast(),
        &mut h,
        32
      )
    },
    AN_OK
  );
  name.fill(b'x');
  f.activate();
  let mut p = 0u64.to_le_bytes();
  unsafe { f.service.invoke(OP, object(std::ptr::null_mut()), &mut p, |_| {}) };
  assert_eq!(calls.load(Ordering::Acquire), 1);
  let mut wrong = h;
  wrong.interface_tag ^= 1;
  assert_eq!(
    f.service.cleanup(f.c(1), wrong, true, true).unwrap_err(),
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(f.service.cleanup(f.c(2), h, true, true).unwrap_err(), AN_STATUS_REVOKED);
  for mode in 0..10 {
    let mut bad = filter;
    match mode {
      0 => bad.reserved = 1,
      1 => bad.header.struct_size = 39,
      2 => bad.header.major = 2,
      3 => bad.header.minor = 1,
      4 => bad.kind = 99,
      5 => bad.object_id = 1,
      6 => bad.name = std::ptr::null(),
      7 => bad.name_len = 0,
      8 => bad.name_len = 129,
      _ => bad.kind = FILTER_ID
    }
    let mut out = Handle {
      interface_tag: 99,
      ..Default::default()
    };
    assert_eq!(
      unsafe { ffi::TABLE.subscribe.unwrap()(f.c(1), OP, PRE, &bad, Some(count), std::ptr::null_mut(), &mut out, 32) },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(out.interface_tag, 0);
  }
  for _ in 1..128 {
    f.sub(1, PRE, Filter::All, count, 0);
  }
  assert_eq!(
    f.service.subscribe(f.c(1), OP, PRE, Filter::All, count, 0).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  f.service.cleanup(f.c(1), h, true, true).unwrap();
  let replacement = f.sub(1, PRE, Filter::All, count, 0);
  assert_eq!((replacement.slot, replacement.generation), (h.slot, 2));
  assert_eq!(f.service.cleanup(f.c(1), h, false, false).unwrap_err(), AN_STATUS_STALE);
  f.service.close_session(1);
  f.access.revoked.store(true, Ordering::Release);
  f.service.cleanup(f.c(1), replacement, false, true).unwrap();
}

#[test]
fn descriptors_and_ffi_capacities_are_bounded() {
  let f = Fixture::new(0);
  let good = ObjectLifecycleOperation {
    id: OP,
    payload_size: 0,
    capabilities: 0
  };
  for ops in [
    vec![],
    vec![good, good],
    vec![ObjectLifecycleOperation { id: 0, ..good }],
    vec![ObjectLifecycleOperation {
      payload_size: 4097,
      ..good
    }],
    vec![ObjectLifecycleOperation {
      capabilities: 8,
      ..good
    }],
    vec![ObjectLifecycleOperation {
      capabilities: PRE_ONLY | RECEIVER_POST,
      ..good
    }]
  ] {
    assert!(matches!(
      ObjectLifecycleService::new(&ops, Admission::new(), f.access.clone()),
      Err(AN_STATUS_INVALID_ARGUMENT)
    ));
  }
  let filter = AnObjectLifecycleFilterV1 {
    header: header::<AnObjectLifecycleFilterV1>(),
    kind: FILTER_ALL,
    object_id: 0,
    name: std::ptr::null(),
    name_len: 0,
    reserved: 0
  };
  let mut h = Handle::default();
  let subscribe = ffi::TABLE.subscribe.unwrap();
  for (op, phase, callback, fp, n, status) in [
    (
      OP,
      PRE,
      Some(count as AnObjectLifecycleCallback),
      &filter as *const _,
      31,
      AN_STATUS_BUFFER_TOO_SMALL
    ),
    (OP, PRE, None, &filter as *const _, 32, AN_STATUS_INVALID_ARGUMENT),
    (
      OP,
      PRE,
      Some(count as AnObjectLifecycleCallback),
      std::ptr::null(),
      32,
      AN_STATUS_INVALID_ARGUMENT
    ),
    (
      OP,
      3,
      Some(count as AnObjectLifecycleCallback),
      &filter as *const _,
      32,
      AN_STATUS_INVALID_ARGUMENT
    ),
    (
      OP + 1,
      PRE,
      Some(count as AnObjectLifecycleCallback),
      &filter as *const _,
      32,
      AN_STATUS_NOT_FOUND
    )
  ] {
    assert_eq!(
      unsafe { subscribe(f.c(1), op, phase, fp, callback, std::ptr::null_mut(), &mut h, n) },
      status
    );
  }
  let mut described = AnObjectLifecycleOperationV1::default();
  assert_eq!(
    unsafe { ffi::TABLE.describe.unwrap()(f.c(1), OP, &mut described, 31) },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(
    unsafe { ffi::TABLE.describe.unwrap()(f.c(1), OP, &mut described, 32) },
    AN_OK
  );
  assert_eq!(described.payload_size, 8);
  println!("OBJECT_LIFECYCLE_VALIDATION_BODY_DONE descriptors=bounded filters=ten_malformed_cases capacities=checked");
}

#[test]
fn captured_post_release_reuse_and_original_registration_wait_for_next_invocation() {
  struct Replace {
    service: Arc<ObjectLifecycleService>,
    context: usize,
    post: Mutex<Option<Handle>>,
    old: Mutex<Option<Box<AtomicUsize>>>,
    new: AtomicUsize
  }
  unsafe extern "C" fn replace(user: *mut c_void, _: *const AnObjectLifecycleEventV1) -> AnStatus {
    let r = unsafe { &*(user as *const Replace) };
    if let Some(post) = r.post.lock().unwrap().take() {
      r.service.cleanup(r.context as *mut _, post, true, true).unwrap();
      r.old.lock().unwrap().take();
      let fresh = r
        .service
        .subscribe(
          r.context as *mut _,
          OP,
          POST,
          Filter::All,
          count,
          &r.new as *const _ as usize
        )
        .unwrap();
      assert_eq!((fresh.slot, fresh.generation), (post.slot, post.generation + 1));
    }
    AN_OK
  }
  let f = Fixture::new(0);
  let r = Box::new(Replace {
    service: f.service.clone(),
    context: f.c(1) as usize,
    post: Mutex::new(None),
    old: Mutex::new(Some(Box::new(AtomicUsize::new(0)))),
    new: AtomicUsize::new(0)
  });
  f.sub(1, PRE, Filter::All, replace, r.as_ref() as *const _ as usize);
  let old = r.old.lock().unwrap();
  let post = f.sub(
    1,
    POST,
    Filter::All,
    count,
    old.as_ref().unwrap().as_ref() as *const _ as usize
  );
  drop(old);
  *r.post.lock().unwrap() = Some(post);
  f.activate();
  let original_posts = AtomicUsize::new(0);
  let mut p = 0u64.to_le_bytes();
  unsafe {
    f.service.invoke(OP, object(std::ptr::null_mut()), &mut p, |_| {
      f.sub(1, POST, Filter::All, count, &original_posts as *const _ as usize);
    })
  };
  assert_eq!(r.new.load(Ordering::Acquire), 0);
  assert_eq!(original_posts.load(Ordering::Acquire), 0);
  unsafe { f.service.invoke(OP, object(std::ptr::null_mut()), &mut p, |_| {}) };
  assert_eq!(r.new.load(Ordering::Acquire), 1);
  assert_eq!(original_posts.load(Ordering::Acquire), 1);
  f.service.close_session(1);
  println!(
    "OBJECT_LIFECYCLE_REUSE_BODY_DONE captured_post=cancelled userdata=freed new_generation=next_invocation original_registration=cutoff"
  );
}
