use super::ffi::TABLE;
use super::*;
use std::sync::atomic::{AtomicI32, AtomicUsize};

struct Access {
  context: usize,
  id: u64,
  revoked: AtomicBool
}
impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    if self.revoked.load(Ordering::Acquire) || context as usize != self.context {
      Err(AN_STATUS_REVOKED)
    } else {
      Ok(self.id)
    }
  }
}

struct Fixture {
  service: Arc<Service>,
  access: Arc<Access>,
  capture: Box<Mutex<Vec<AnFfxivConditionEventV1>>>
}
impl Fixture {
  fn new() -> Self {
    static IDS: AtomicUsize = AtomicUsize::new(0x71000);
    let context = IDS.fetch_add(16, Ordering::Relaxed);
    let access = Arc::new(Access {
      context,
      id: context as u64,
      revoked: AtomicBool::new(false)
    });
    let stream = Arc::new(ConditionStream::new(17));
    let service = Service::new(stream, Admission::new(), access.clone()).unwrap();
    service.bind_session(access.id, context).unwrap();
    Self {
      service,
      access,
      capture: Box::default()
    }
  }
  fn context(&self) -> *mut c_void {
    self.access.context as *mut c_void
  }
  fn subscribe(&self) -> Handle {
    let mut handle = Handle::default();
    let mut snapshot = AnFfxivConditionSnapshotV1::default();
    assert_eq!(
      unsafe {
        TABLE.subscribe.unwrap()(
          self.context(),
          Some(capture),
          self.capture.as_ref() as *const _ as *mut c_void,
          &mut handle,
          32,
          &mut snapshot,
          168
        )
      },
      AN_OK
    );
    handle
  }
  fn activate(&self) {
    assert_eq!(self.service.activate_session(self.access.id), AN_OK);
  }
  fn drain(&self) -> usize {
    let mut pass = self.service.begin_pass().unwrap();
    let mut count = 0;
    while pass.step().unwrap().is_some() {
      count += 1;
    }
    count
  }
}
impl Drop for Fixture {
  fn drop(&mut self) {
    self.service.close_session(self.access.id);
  }
}

unsafe extern "C" fn capture(userdata: *mut c_void, event: *const AnFfxivConditionEventV1) -> AnStatus {
  unsafe { &*(userdata as *const Mutex<Vec<AnFfxivConditionEventV1>>) }
    .lock()
    .unwrap()
    .push(unsafe { *event });
  AN_OK
}
fn sample(stream: &ConditionStream, value: u8) {
  let mut flags = [0; CONDITION_FLAG_COUNT];
  flags[3] = value;
  assert!(stream.observe_complete(flags.into()));
}

struct TaggedCapture {
  hits: Arc<Mutex<Vec<usize>>>,
  slot: usize
}
unsafe extern "C" fn tagged_capture(userdata: *mut c_void, _: *const AnFfxivConditionEventV1) -> AnStatus {
  let capture = unsafe { &*(userdata as *const TaggedCapture) };
  capture.hits.lock().unwrap().push(capture.slot);
  AN_OK
}

fn tagged_subscriptions(f: &Fixture, count: usize) -> (Arc<Mutex<Vec<usize>>>, Vec<Box<TaggedCapture>>) {
  let hits = Arc::new(Mutex::new(Vec::new()));
  let mut captures = Vec::with_capacity(count);
  for slot in 0..count {
    let capture = Box::new(TaggedCapture {
      hits: hits.clone(),
      slot
    });
    f.service
      .subscribe(f.context(), tagged_capture, &*capture as *const _ as usize)
      .unwrap();
    captures.push(capture);
  }
  (hits, captures)
}

#[test]
fn changed_callback_is_executed_from_service_and_ffi() {
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let _handle = f.subscribe();
  f.activate();
  sample(&f.service.stream, 1);
  assert_eq!(f.drain(), 1);
  let events = f.capture.lock().unwrap();
  assert_eq!(
    (
      events[0].kind,
      events[0].sequence,
      events[0].changed_index,
      events[0].changed_value
    ),
    (KIND_CHANGED, 1, 3, 1)
  );
  assert_eq!(events[0].condition_flags[3], 1);
  println!("FFXIV_CONDITION_DELIVERY_BODY_DONE changed=callback service_ffi=verified");
}

#[test]
fn overrun_delivers_replacement_with_complete_skipped_interval() {
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  f.subscribe();
  f.activate();
  for index in 0..260 {
    sample(&f.service.stream, ((index as u8).wrapping_add(1)) & 1);
  }
  assert_eq!(f.drain(), 1);
  let events = f.capture.lock().unwrap();
  assert_eq!(
    (
      events[0].kind,
      events[0].reason,
      events[0].lost_count,
      events[0].lost_total,
      events[0].sequence
    ),
    (KIND_RESYNC, RESYNC_REASON_OVERRUN, 260, 260, 260)
  );
  assert_ne!(events[0].flags & EVENT_RESYNC_REPLACEMENT, 0);
}

#[test]
fn dropped_partial_pass_does_not_mutate_selection_cursors() {
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let (hits, _captures) = tagged_subscriptions(&f, 128);
  f.activate();
  drop(f.service.begin_pass().unwrap());
  sample(&f.service.stream, 1);

  let mut pass = f.service.begin_pass().unwrap();
  for _ in 0..32 {
    assert!(pass.step().unwrap().is_some());
  }
  drop(pass);
  let hits = hits.lock().unwrap().clone();
  assert_eq!(hits, (0..32).collect::<Vec<_>>());
}

#[test]
fn partial_shared_budget_eventually_consumes_all_pending_subscriptions() {
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let (hits, _captures) = tagged_subscriptions(&f, 128);
  f.activate();
  sample(&f.service.stream, 1);

  for _ in 0..4 {
    let mut pass = f.service.begin_pass().unwrap();
    for _ in 0..32 {
      assert!(pass.step().unwrap().is_some());
    }
    drop(pass);
  }
  let mut hits = hits.lock().unwrap().clone();
  hits.sort_unstable();
  assert_eq!(hits, (0..128).collect::<Vec<_>>());
}

#[test]
fn examined_empty_candidates_make_progress_to_a_later_pending_event() {
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let hits = Arc::new(Mutex::new(Vec::new()));
  let mut captures = Vec::new();
  let first = Box::new(TaggedCapture {
    hits: hits.clone(),
    slot: 0
  });
  f.service
    .subscribe(f.context(), tagged_capture, &*first as *const _ as usize)
    .unwrap();
  captures.push(first);
  f.activate();

  // S0 has two pending changes before S1-S64 subscribe at the current head.
  sample(&f.service.stream, 1);
  sample(&f.service.stream, 0);
  for slot in 1..=64 {
    let capture = Box::new(TaggedCapture {
      hits: hits.clone(),
      slot
    });
    f.service
      .subscribe(f.context(), tagged_capture, &*capture as *const _ as usize)
      .unwrap();
    captures.push(capture);
  }

  // The shared host budget examines only one candidate per pass. The first
  // pass delivers S0's first event; subsequent passes must walk the empty
  // S1-S64 candidates far enough to reach S0's second event.
  let mut delivered_second = false;
  for pass_number in 0..128 {
    let mut pass = f.service.begin_pass().unwrap();
    let outcome = pass.step().unwrap();
    drop(pass);
    if pass_number == 0 {
      assert!(outcome.is_some());
      assert_eq!(hits.lock().unwrap().as_slice(), &[0]);
    }
    if hits.lock().unwrap().iter().filter(|slot| **slot == 0).count() == 2 {
      delivered_second = true;
      break;
    }
  }
  assert!(
    delivered_second,
    "S0 second pending event was stranded behind empty subscriptions"
  );
  assert_eq!(hits.lock().unwrap().iter().filter(|slot| **slot == 0).count(), 2);
  drop(captures);
}

#[test]
fn cleanup_survives_revocation_and_releases_slot() {
  let f = Fixture::new();
  let handle = f.subscribe();
  f.access.revoked.store(true, Ordering::Release);
  let mut state = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe { TABLE.unsubscribe.unwrap()(f.context(), handle, &mut state, 16) },
    AN_OK
  );
  assert_eq!(state.flags, AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT);
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handle) }, AN_OK);
  f.access.revoked.store(false, Ordering::Release);
  let reused = f.subscribe();
  assert_eq!((reused.slot, reused.generation), (handle.slot, 2));
}

#[test]
fn quota_and_invalid_arguments_are_rejected_without_extra_subscription() {
  let f = Fixture::new();
  let mut handle = Handle::default();
  let mut snapshot = AnFfxivConditionSnapshotV1::default();
  handle.interface_tag = 0x1111;
  handle.owner_generation = 0x2222;
  handle.session_generation = 0x3333;
  handle.slot = 44;
  handle.generation = 55;
  snapshot.flags = 0x1111;
  snapshot.owner_generation = 0x2222;
  snapshot.sequence = 0x3333;
  snapshot.continuity_epoch = 0x4444;
  snapshot.retention_overwrites = 0x5555;
  snapshot.condition_flags = [1; CONDITION_FLAG_COUNT];
  let before_handle = handle;
  let before_snapshot = snapshot;
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        Some(capture),
        std::ptr::null_mut(),
        &mut handle,
        31,
        &mut snapshot,
        168
      )
    },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(handle.interface_tag, before_handle.interface_tag);
  assert_eq!(handle.owner_generation, before_handle.owner_generation);
  assert_eq!(handle.session_generation, before_handle.session_generation);
  assert_eq!(handle.slot, before_handle.slot);
  assert_eq!(handle.generation, before_handle.generation);
  assert_eq!(snapshot.flags, before_snapshot.flags);
  assert_eq!(snapshot.owner_generation, before_snapshot.owner_generation);
  assert_eq!(snapshot.sequence, before_snapshot.sequence);
  assert_eq!(snapshot.continuity_epoch, before_snapshot.continuity_epoch);
  assert_eq!(snapshot.retention_overwrites, before_snapshot.retention_overwrites);
  assert_eq!(snapshot.condition_flags, before_snapshot.condition_flags);

  let before_handle = handle;
  let before_snapshot = snapshot;
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        None,
        std::ptr::null_mut(),
        &mut handle,
        32,
        &mut snapshot,
        168
      )
    },
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(handle.interface_tag, before_handle.interface_tag);
  assert_eq!(handle.owner_generation, before_handle.owner_generation);
  assert_eq!(handle.session_generation, before_handle.session_generation);
  assert_eq!(handle.slot, before_handle.slot);
  assert_eq!(handle.generation, before_handle.generation);
  assert_eq!(snapshot.flags, before_snapshot.flags);
  assert_eq!(snapshot.owner_generation, before_snapshot.owner_generation);
  assert_eq!(snapshot.sequence, before_snapshot.sequence);
  assert_eq!(snapshot.continuity_epoch, before_snapshot.continuity_epoch);
  assert_eq!(snapshot.retention_overwrites, before_snapshot.retention_overwrites);
  assert_eq!(snapshot.condition_flags, before_snapshot.condition_flags);

  // Valid output storage is cleared before a later service failure.
  f.access.revoked.store(true, Ordering::Release);
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        Some(capture),
        std::ptr::null_mut(),
        &mut handle,
        32,
        &mut snapshot,
        168
      )
    },
    AN_STATUS_REVOKED
  );
  assert_eq!(handle.interface_tag, 0);
  assert_eq!(handle.owner_generation, 0);
  assert_eq!(handle.session_generation, 0);
  assert_eq!(handle.slot, 0);
  assert_eq!(handle.generation, 0);
  assert_eq!(snapshot.flags, 0);
  assert_eq!(snapshot.owner_generation, 0);
  assert_eq!(snapshot.sequence, 0);
  assert_eq!(snapshot.continuity_epoch, 0);
  assert_eq!(snapshot.retention_overwrites, 0);
  assert_eq!(snapshot.condition_flags, [0; CONDITION_FLAG_COUNT]);
  f.access.revoked.store(false, Ordering::Release);

  let handles = (0..128).map(|_| f.subscribe()).collect::<Vec<_>>();
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        Some(capture),
        std::ptr::null_mut(),
        &mut handle,
        32,
        &mut snapshot,
        168
      )
    },
    AN_STATUS_NOT_READY
  );
  let mut invalid = handles[0];
  invalid.interface_tag ^= 1;
  let mut state = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe { TABLE.quiescence.unwrap()(f.context(), invalid, &mut state, 16) },
    AN_STATUS_INVALID_ARGUMENT
  );
  invalid = handles[0];
  invalid.owner_generation += 1;
  assert_eq!(
    unsafe { TABLE.quiescence.unwrap()(f.context(), invalid, &mut state, 16) },
    AN_STATUS_STALE
  );
}

#[test]
fn callback_failure_closes_session_and_has_no_post_close_delivery() {
  unsafe extern "C" fn fail(_: *mut c_void, _: *const AnFfxivConditionEventV1) -> AnStatus {
    AN_STATUS_FAULT
  }
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let mut handle = Handle::default();
  let mut snapshot = AnFfxivConditionSnapshotV1::default();
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        Some(fail),
        std::ptr::null_mut(),
        &mut handle,
        32,
        &mut snapshot,
        168
      )
    },
    AN_OK
  );
  f.activate();
  sample(&f.service.stream, 1);
  assert_eq!(f.drain(), 1);
  sample(&f.service.stream, 0);
  assert_eq!(f.drain(), 0);
  assert_eq!(
    unsafe { TABLE.snapshot.unwrap()(f.context(), &mut snapshot, 168) },
    AN_STATUS_REVOKED
  );
}

#[test]
fn self_unsubscribe_is_allowed_but_self_release_waits_for_callback() {
  struct SelfCancel {
    context: usize,
    handle: Mutex<Handle>,
    release: AtomicI32
  }
  unsafe extern "C" fn callback(userdata: *mut c_void, _: *const AnFfxivConditionEventV1) -> AnStatus {
    let data = unsafe { &*(userdata as *const SelfCancel) };
    let handle = *data.handle.lock().unwrap();
    let mut state = AnSubscriptionStateV1::default();
    let status = unsafe { TABLE.unsubscribe.unwrap()(data.context as *mut c_void, handle, &mut state, 16) };
    if status != AN_OK {
      return AN_STATUS_FAULT;
    }
    data.release.store(
      unsafe { TABLE.release.unwrap()(data.context as *mut c_void, handle) },
      Ordering::Release
    );
    AN_OK
  }
  let f = Fixture::new();
  sample(&f.service.stream, 0);
  let data = SelfCancel {
    context: f.access.context,
    handle: Mutex::new(Handle::default()),
    release: AtomicI32::new(0)
  };
  let handle = f
    .service
    .subscribe(f.context(), callback, &data as *const _ as usize)
    .unwrap()
    .0;
  *data.handle.lock().unwrap() = handle;
  f.activate();
  sample(&f.service.stream, 1);
  assert_eq!(f.drain(), 1);
  assert_eq!(data.release.load(Ordering::Acquire), AN_STATUS_NOT_READY);
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handle) }, AN_OK);
}
