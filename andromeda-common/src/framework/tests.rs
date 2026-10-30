use super::*;
use std::sync::{Barrier, atomic::AtomicUsize};

struct Access {
  contexts: [usize; 2],
  revoked: AtomicBool
}
impl SessionAccess for Access {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    if self.revoked.load(Ordering::Acquire) {
      return Err(AN_STATUS_REVOKED);
    }
    self
      .contexts
      .iter()
      .position(|c| *c == context as usize)
      .map(|n| n as u64 + 1)
      .ok_or(AN_STATUS_REVOKED)
  }
}
struct Fixture {
  service: Arc<FrameworkService>,
  access: Arc<Access>
}
impl Fixture {
  fn new() -> Self {
    let contexts = [
      Box::leak(Box::new(0u8)) as *mut u8 as usize,
      Box::leak(Box::new(0u8)) as *mut u8 as usize
    ];
    let access = Arc::new(Access {
      contexts,
      revoked: AtomicBool::new(false)
    });
    let service = FrameworkService::new(Admission::new(), access.clone()).unwrap();
    service.bind_session(1, contexts[0]).unwrap();
    service.bind_session(2, contexts[1]).unwrap();
    Self { service, access }
  }
  fn context(&self) -> *mut c_void {
    self.access.contexts[0] as *mut c_void
  }
}
impl Drop for Fixture {
  fn drop(&mut self) {
    self.service.close_session(1);
    self.service.close_session(2);
  }
}
unsafe extern "C" fn count(user: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
  unsafe { &*(user as *const AtomicUsize) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

#[test]
fn start_gating_tasks_before_updates_and_next_tick_cutoff() {
  struct Recorder {
    service: Arc<FrameworkService>,
    context: usize,
    records: Mutex<Vec<(u32, u64)>>,
    queued: Mutex<Option<Handle>>
  }
  unsafe extern "C" fn task(user: *mut c_void, packet: *const AnFrameworkTickV1) -> AnStatus {
    let r = unsafe { &*(user as *const Recorder) };
    r.records.lock().unwrap().push((1, unsafe { &*packet }.tick));
    assert_eq!(unsafe { r.service.tick() }, Err(AN_STATUS_NOT_READY));
    AN_OK
  }
  unsafe extern "C" fn update(user: *mut c_void, packet: *const AnFrameworkTickV1) -> AnStatus {
    let r = unsafe { &*(user as *const Recorder) };
    assert!(r.service.is_framework_thread(r.context as *mut c_void).unwrap());
    r.records.lock().unwrap().push((2, unsafe { &*packet }.tick));
    let mut queued = r.queued.lock().unwrap();
    if queued.is_none() {
      *queued = Some(
        r.service
          .subscribe(r.context as *mut c_void, task, user as usize, true)
          .unwrap()
      );
    }
    AN_OK
  }
  let f = Fixture::new();
  let r = Box::new(Recorder {
    service: f.service.clone(),
    context: f.context() as usize,
    records: Mutex::new(Vec::new()),
    queued: Mutex::new(None)
  });
  let user = r.as_ref() as *const _ as usize;
  assert!(!f.service.is_framework_thread(f.context()).unwrap());
  let update_handle = f.service.subscribe(f.context(), update, user, false).unwrap();
  let once = f.service.subscribe(f.context(), task, user, true).unwrap();
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 0);
  assert_eq!(f.service.activate_session(1), AN_OK);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 2);
  assert_eq!(*r.records.lock().unwrap(), [(1, 2), (2, 2)]);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 2);
  assert_eq!(*r.records.lock().unwrap(), [(1, 2), (2, 2), (1, 3), (2, 3)]);
  assert_eq!(
    f.service.cleanup(f.context(), once, false, false).unwrap().flags,
    AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT
  );
  f.service.cleanup(f.context(), once, false, true).unwrap();
  f.service.cleanup(f.context(), update_handle, true, false).unwrap();
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 0);
  println!("FRAMEWORK_CUTOFF_BODY_DONE start=gated tasks=before_updates reentry=blocked next_tick=verified");
}

#[test]
fn all_updates_run_without_render_budget_and_wrong_thread_is_rejected() {
  let f = Fixture::new();
  let calls = Box::new(AtomicUsize::new(0));
  for _ in 0..LIMIT {
    f.service
      .subscribe(f.context(), count, calls.as_ref() as *const _ as usize, false)
      .unwrap();
  }
  f.service.activate_session(1);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 128);
  let service = f.service.clone();
  assert_eq!(
    std::thread::spawn(move || unsafe { service.tick() }).join().unwrap(),
    Err(AN_STATUS_NOT_READY)
  );
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 128);
  assert_eq!(calls.load(Ordering::Acquire), 256);
  f.service.close_session(1);
  println!("FRAMEWORK_AFFINITY_BODY_DONE every_listener=128 wrong_thread=blocked render_budget=independent");
}

#[test]
fn physical_quiescence_blocks_release_and_survives_revocation() {
  struct Block {
    entered: Barrier,
    finish: Barrier
  }
  unsafe extern "C" fn blocked(user: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
    let b = unsafe { &*(user as *const Block) };
    b.entered.wait();
    b.finish.wait();
    AN_OK
  }
  let f = Fixture::new();
  let b = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2)
  });
  let handle = f
    .service
    .subscribe(f.context(), blocked, Arc::as_ptr(&b) as usize, false)
    .unwrap();
  f.service.activate_session(1);
  let service = f.service.clone();
  let worker = std::thread::spawn(move || unsafe { service.tick() }.unwrap());
  b.entered.wait();
  f.service.close_session(1);
  f.access.revoked.store(true, Ordering::Release);
  assert!(!f.service.session_quiescent(1));
  assert_eq!(
    f.service.cleanup(f.context(), handle, false, true).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  assert_eq!(
    f.service.cleanup(f.context(), handle, false, false).unwrap().flags,
    AN_SUBSCRIPTION_CLOSED
  );
  b.finish.wait();
  assert_eq!(worker.join().unwrap(), 1);
  assert!(f.service.session_quiescent(1));
  f.service.cleanup(f.context(), handle, false, true).unwrap();
  println!("FRAMEWORK_QUIESCENCE_BODY_DONE close=nonblocking release=after_return revoked_cleanup=allowed");
}

#[test]
fn typed_handles_capacities_quota_and_reuse() {
  let f = Fixture::new();
  let mut handle = Handle {
    interface_tag: 99,
    ..Default::default()
  };
  let table = &ffi::TABLE;
  assert_eq!(
    unsafe { table.subscribe_update.unwrap()(f.context(), None, std::ptr::null_mut(), &mut handle, 32) },
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(handle.interface_tag, 0);
  assert_eq!(
    unsafe { table.subscribe_update.unwrap()(f.context(), Some(count), std::ptr::null_mut(), &mut handle, 31) },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  let calls = Box::new(AtomicUsize::new(0));
  let mut handles = Vec::new();
  for _ in 0..LIMIT {
    handles.push(
      f.service
        .subscribe(f.context(), count, calls.as_ref() as *const _ as usize, false)
        .unwrap()
    );
  }
  assert_eq!(
    f.service.subscribe(f.context(), count, 0, false).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  let mut wrong = handles[0];
  wrong.interface_tag ^= 1;
  assert_eq!(
    f.service.cleanup(f.context(), wrong, true, true).unwrap_err(),
    AN_STATUS_INVALID_ARGUMENT
  );
  wrong = handles[0];
  wrong.owner_generation += 1;
  assert_eq!(
    f.service.cleanup(f.context(), wrong, true, true).unwrap_err(),
    AN_STATUS_STALE
  );
  assert_eq!(
    f.service
      .cleanup(f.access.contexts[1] as *mut c_void, handles[0], true, true)
      .unwrap_err(),
    AN_STATUS_REVOKED
  );
  f.service.cleanup(f.context(), handles[0], true, true).unwrap();
  let replacement = f
    .service
    .subscribe(f.context(), count, calls.as_ref() as *const _ as usize, true)
    .unwrap();
  assert_eq!((replacement.slot, replacement.generation), (handles[0].slot, 2));
  assert_eq!(
    f.service.cleanup(f.context(), handles[0], false, false).unwrap_err(),
    AN_STATUS_STALE
  );
  f.service.close_session(1);
}

#[test]
fn callback_failure_closes_only_its_session_and_preserves_healthy_progress() {
  unsafe extern "C" fn fail(_: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
    AN_STATUS_FAULT
  }
  let f = Fixture::new();
  let calls = Box::new(AtomicUsize::new(0));
  f.service.subscribe(f.context(), fail, 0, false).unwrap();
  f.service
    .subscribe(f.context(), count, calls.as_ref() as *const _ as usize, false)
    .unwrap();
  f.service
    .subscribe(
      f.access.contexts[1] as *mut c_void,
      count,
      calls.as_ref() as *const _ as usize,
      false
    )
    .unwrap();
  f.service.activate_session(1);
  f.service.activate_session(2);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 2);
  assert_eq!(f.service.session_failure(1), Some(AN_STATUS_FAULT));
  assert_eq!(f.service.session_failure(2), None);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 1);
  assert_eq!(calls.load(Ordering::Acquire), 2);
  f.service.close_session(2);
}

#[test]
fn self_cancel_and_one_shot_release_require_callback_return() {
  struct SelfCancel {
    service: Arc<FrameworkService>,
    context: usize,
    handle: Mutex<Handle>
  }
  unsafe extern "C" fn cancel(user: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
    let s = unsafe { &*(user as *const SelfCancel) };
    let handle = *s.handle.lock().unwrap();
    assert_eq!(
      s.service
        .cleanup(s.context as *mut c_void, handle, true, false)
        .unwrap()
        .flags,
      AN_SUBSCRIPTION_CLOSED
    );
    assert_eq!(
      s.service
        .cleanup(s.context as *mut c_void, handle, false, true)
        .unwrap_err(),
      AN_STATUS_NOT_READY
    );
    AN_OK
  }
  let f = Fixture::new();
  let s = Box::new(SelfCancel {
    service: f.service.clone(),
    context: f.context() as usize,
    handle: Mutex::new(Handle::default())
  });
  let handle = f
    .service
    .subscribe(f.context(), cancel, s.as_ref() as *const _ as usize, true)
    .unwrap();
  *s.handle.lock().unwrap() = handle;
  f.service.activate_session(1);
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 1);
  f.service.cleanup(f.context(), handle, false, true).unwrap();
  assert_eq!(unsafe { f.service.tick() }.unwrap(), 0);
}
