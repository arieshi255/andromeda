use super::ffi::TABLE;
use super::*;
use std::sync::atomic::AtomicUsize;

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
  capture: Box<Mutex<Vec<AnFfxivClientStateEventV1>>>
}
impl Fixture {
  fn new() -> Self {
    static IDS: AtomicUsize = AtomicUsize::new(0x50000);
    let context = IDS.fetch_add(16, Ordering::Relaxed);
    let access = Arc::new(Access {
      context,
      id: context as u64,
      revoked: AtomicBool::new(false)
    });
    let stream = Arc::new(Stream::new());
    stream.baseline(0, false);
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
    let mut snapshot = AnFfxivClientStateSnapshotV1::default();
    assert_eq!(
      unsafe {
        TABLE.subscribe.unwrap()(
          self.context(),
          Some(capture),
          self.capture.as_ref() as *const _ as *mut c_void,
          &mut handle,
          32,
          &mut snapshot,
          48
        )
      },
      AN_OK
    );
    handle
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
unsafe extern "C" fn capture(userdata: *mut c_void, event: *const AnFfxivClientStateEventV1) -> AnStatus {
  unsafe { &*(userdata as *const Mutex<Vec<AnFfxivClientStateEventV1>>) }
    .lock()
    .unwrap()
    .push(unsafe { *event });
  AN_OK
}

#[test]
fn in_flight_callback_cannot_be_released_after_session_close() {
  use std::sync::Barrier;
  struct Block {
    entered: Barrier,
    finish: Barrier
  }
  unsafe extern "C" fn blocked(userdata: *mut c_void, _: *const AnFfxivClientStateEventV1) -> AnStatus {
    let block = unsafe { &*(userdata as *const Block) };
    block.entered.wait();
    block.finish.wait();
    AN_OK
  }
  let f = Fixture::new();
  let block = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2)
  });
  let (handle, _) = f
    .service
    .subscribe(f.context(), blocked, Arc::as_ptr(&block) as usize)
    .unwrap();
  f.service.activate_session(f.access.id);
  f.service.stream.logout(None);
  let service = f.service.clone();
  let worker = std::thread::spawn(move || {
    let mut pass = service.begin_pass().unwrap();
    assert!(pass.step().unwrap().is_some());
  });
  block.entered.wait();
  f.service.close_session(f.access.id);
  assert_eq!(
    unsafe { TABLE.release.unwrap()(f.context(), handle) },
    AN_STATUS_NOT_READY
  );
  block.finish.wait();
  worker.join().unwrap();
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handle) }, AN_OK);
  println!("FFXIV_DELIVERY_QUIESCENCE_BODY_DONE in_flight_release=blocked after_return=released");
}

#[test]
fn start_gating_no_replay_fifo_resync_and_dropped_pass() {
  let f = Fixture::new();
  f.service.stream.logout(Some((1, 7)));
  f.subscribe();
  assert_eq!(f.drain(), 0);
  f.service.activate_session(f.access.id);
  assert_eq!(f.drain(), 0, "no history replay or synthetic Login");
  f.service.stream.logout(Some((2, 8)));
  drop(f.service.begin_pass().unwrap());
  assert_eq!(f.drain(), 1, "dropping a pass must not consume a cursor");
  let events = f.capture.lock().unwrap();
  assert_eq!(
    (events[0].kind, events[0].sequence, events[0].logout_code),
    (LOGOUT, 2, 8)
  );
  drop(events);
  for code in 0..260 {
    f.service.stream.logout(Some((2, code)));
  }
  assert_eq!(f.drain(), 1);
  let events = f.capture.lock().unwrap();
  let last = events.last().unwrap();
  assert_eq!(
    (last.kind, last.lost_count, last.lost_total, last.sequence),
    (RESYNC, 260, 260, 262)
  );
  assert_eq!(last.flags & TYPE_CODE_VALID, 0);
  assert_eq!((last.logout_type, last.logout_code), (0, 0));
  println!("FFXIV_DELIVERY_FIFO_BODY_DONE no_replay=verified resync=260 dropped_pass=retained");
}

#[test]
fn capacities_typed_handles_quota_reuse_and_revoked_cleanup() {
  let f = Fixture::new();
  let mut handle = Handle::default();
  let mut snapshot = AnFfxivClientStateSnapshotV1::default();
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        Some(capture),
        std::ptr::null_mut(),
        &mut handle,
        31,
        &mut snapshot,
        48
      )
    },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(
    unsafe {
      TABLE.subscribe.unwrap()(
        f.context(),
        None,
        std::ptr::null_mut(),
        &mut handle,
        32,
        &mut snapshot,
        48
      )
    },
    AN_STATUS_INVALID_ARGUMENT
  );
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
        48
      )
    },
    AN_STATUS_NOT_READY
  );
  let mut state = AnSubscriptionStateV1::default();
  let mut foreign = handles[0];
  foreign.interface_tag ^= 1;
  assert_eq!(
    unsafe { TABLE.unsubscribe.unwrap()(f.context(), foreign, &mut state, 16) },
    AN_STATUS_INVALID_ARGUMENT
  );
  foreign = handles[0];
  foreign.session_generation += 1;
  assert_eq!(
    unsafe { TABLE.quiescence.unwrap()(f.context(), foreign, &mut state, 16) },
    AN_STATUS_REVOKED
  );
  foreign = handles[0];
  foreign.owner_generation += 1;
  assert_eq!(
    unsafe { TABLE.quiescence.unwrap()(f.context(), foreign, &mut state, 16) },
    AN_STATUS_STALE
  );
  assert_eq!(
    unsafe { TABLE.release.unwrap()(f.context(), handles[0]) },
    AN_STATUS_NOT_READY
  );
  assert_eq!(
    unsafe { TABLE.unsubscribe.unwrap()(f.context(), handles[0], &mut state, 16) },
    AN_OK
  );
  assert_eq!(state.flags, 3);
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handles[0]) }, AN_OK);
  let reused = f.subscribe();
  assert_eq!((reused.slot, reused.generation), (handles[0].slot, 2));
  assert_eq!(
    unsafe { TABLE.release.unwrap()(f.context(), handles[0]) },
    AN_STATUS_STALE
  );
  f.access.revoked.store(true, Ordering::Release);
  assert_eq!(
    unsafe { TABLE.snapshot.unwrap()(f.context(), &mut snapshot, 48) },
    AN_STATUS_REVOKED
  );
  assert_eq!(snapshot.header.struct_size, 0);
  assert_eq!(
    unsafe { TABLE.unsubscribe.unwrap()(f.context(), reused, &mut state, 16) },
    AN_OK
  );
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), reused) }, AN_OK);
}

struct SelfCancel {
  context: usize,
  handle: Mutex<Handle>,
  release: std::sync::atomic::AtomicI32
}
unsafe extern "C" fn self_cancel(userdata: *mut c_void, _: *const AnFfxivClientStateEventV1) -> AnStatus {
  let data = unsafe { &*(userdata as *const SelfCancel) };
  let handle = *data.handle.lock().unwrap();
  let mut state = AnSubscriptionStateV1::default();
  let status = unsafe { TABLE.unsubscribe.unwrap()(data.context as *mut c_void, handle, &mut state, 16) };
  if status != AN_OK || state.flags != AN_SUBSCRIPTION_CLOSED {
    return AN_STATUS_FAULT;
  }
  data.release.store(
    unsafe { TABLE.release.unwrap()(data.context as *mut c_void, handle) },
    Ordering::Release
  );
  AN_OK
}
#[test]
fn self_cancel_requires_physical_quiescence_before_release() {
  let f = Fixture::new();
  let data = SelfCancel {
    context: f.access.context,
    handle: Mutex::new(Handle::default()),
    release: std::sync::atomic::AtomicI32::new(0)
  };
  let (handle, _) = f
    .service
    .subscribe(f.context(), self_cancel, &data as *const _ as usize)
    .unwrap();
  *data.handle.lock().unwrap() = handle;
  f.service.activate_session(f.access.id);
  f.service.stream.logout(None);
  assert_eq!(f.drain(), 1);
  assert_eq!(data.release.load(Ordering::Acquire), AN_STATUS_NOT_READY);
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handle) }, AN_OK);
  f.service.stream.logout(None);
  assert_eq!(f.drain(), 0);
}

#[test]
fn pass_cutoff_fairness_reentrancy_and_failure_close() {
  let f = Fixture::new();
  f.subscribe();
  f.service.activate_session(f.access.id);
  f.service.stream.logout(None);
  let mut pass = f.service.begin_pass().unwrap();
  assert!(f.service.begin_pass().is_err());
  f.subscribe();
  f.service.stream.logout(None);
  assert!(pass.step().unwrap().is_some());
  assert!(pass.step().unwrap().is_none());
  drop(pass);
  assert_eq!(f.drain(), 2);
  let f = Fixture::new();
  for _ in 0..128 {
    f.subscribe();
  }
  f.service.activate_session(f.access.id);
  f.service.stream.logout(None);
  assert_eq!(f.drain(), 64);
  assert_eq!(f.drain(), 64);
  assert_eq!(f.drain(), 0);
  unsafe extern "C" fn failure(_: *mut c_void, _: *const AnFfxivClientStateEventV1) -> AnStatus {
    AN_STATUS_FAULT
  }
  let f = Fixture::new();
  f.service.subscribe(f.context(), failure, 0).unwrap();
  f.subscribe();
  f.service.activate_session(f.access.id);
  f.service.stream.logout(None);
  assert_eq!(
    f.drain(),
    1,
    "one failing callback closes just its session before the next callback"
  );
}

#[test]
fn closed_owner_cleanup_and_wrong_thread_dispatch() {
  let f = Fixture::new();
  let handle = f.subscribe();
  f.service.activate_session(f.access.id);
  f.drain();
  let service = f.service.clone();
  std::thread::spawn(move || assert!(service.begin_pass().is_err()))
    .join()
    .unwrap();
  f.service.gate.close();
  f.service.stream.logout(None);
  assert_eq!(f.drain(), 0);
  let mut state = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe { TABLE.quiescence.unwrap()(f.context(), handle, &mut state, 16) },
    AN_OK
  );
  assert_eq!(state.flags, 3);
  assert_eq!(unsafe { TABLE.release.unwrap()(f.context(), handle) }, AN_OK);
}
