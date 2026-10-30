use super::*;
use std::sync::{
  Barrier, Mutex,
  atomic::{AtomicBool, AtomicUsize}
};

const OP: u64 = 0x101;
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
  service: Arc<InterceptionService>,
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
    let service = InterceptionService::new(
      &[InterceptionOperation {
        id: OP,
        payload_size: 8,
        capabilities
      }],
      Admission::new(),
      access.clone()
    )
    .unwrap();
    for (n, context) in contexts.iter().enumerate() {
      service.bind_session(n as u64 + 1, *context).unwrap();
    }
    Self { service, access }
  }
  fn context(&self, id: u64) -> *mut c_void {
    self.access.contexts[id as usize - 1] as *mut c_void
  }
  fn subscribe(&self, id: u64, phase: u32, callback: AnInterceptionCallback, user: usize) -> Handle {
    let mut handle = Handle::default();
    assert_eq!(
      unsafe {
        ffi::TABLE.subscribe.unwrap()(
          self.context(id),
          OP,
          phase,
          Some(callback),
          user as *mut c_void,
          &mut handle,
          32
        )
      },
      AN_OK
    );
    handle
  }
  fn activate(&self) {
    self.service.activate_session(1);
    self.service.activate_session(2);
  }
}
impl Drop for Fixture {
  fn drop(&mut self) {
    self.service.close_session(1);
    self.service.close_session(2);
  }
}
fn packet(input: u32) -> [u8; 8] {
  let mut bytes = [0; 8];
  bytes[..4].copy_from_slice(&input.to_le_bytes());
  bytes
}
fn value(bytes: &[u8], index: usize) -> u32 {
  u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap())
}
fn put(bytes: &mut [u8], index: usize, n: u32) {
  bytes[index * 4..index * 4 + 4].copy_from_slice(&n.to_le_bytes());
}
struct Edit {
  amount: u32,
  action: u32,
  status: AnStatus,
  events: Arc<Mutex<Vec<(u32, u32, u32)>>>
}
unsafe extern "C" fn edit(
  user: *mut c_void,
  event: *const AnInterceptionEventV1,
  decision: *mut AnInterceptionDecisionV1
) -> AnStatus {
  let e = unsafe { &*(user as *const Edit) };
  let event = unsafe { &*event };
  let bytes = unsafe { std::slice::from_raw_parts_mut(event.payload.cast::<u8>(), event.payload_size as usize) };
  e.events
    .lock()
    .unwrap()
    .push((event.phase, value(bytes, 0), event.flags));
  let index = usize::from(event.phase == POST);
  let next = value(bytes, index) + e.amount;
  put(bytes, index, next);
  unsafe { (*decision).action = e.action };
  e.status
}

#[test]
fn mutations_order_suppression_and_truthful_post_flags() {
  let f = Fixture::new(MUTATE_PRE | MUTATE_POST | CAN_SUPPRESS);
  let events = Arc::new(Mutex::new(Vec::new()));
  let a = Box::new(Edit {
    amount: 3,
    action: CONTINUE,
    status: AN_OK,
    events: events.clone()
  });
  let b = Box::new(Edit {
    amount: 4,
    action: CONTINUE,
    status: AN_OK,
    events: events.clone()
  });
  let post = Box::new(Edit {
    amount: 5,
    action: CONTINUE,
    status: AN_OK,
    events: events.clone()
  });
  let ah = f.subscribe(1, PRE, edit, a.as_ref() as *const _ as usize);
  f.subscribe(2, PRE, edit, b.as_ref() as *const _ as usize);
  f.subscribe(2, POST, edit, post.as_ref() as *const _ as usize);
  let calls = AtomicUsize::new(0);
  let mut bytes = packet(1);
  let outcome = unsafe {
    f.service.invoke(OP, &mut bytes, |_| {
      calls.fetch_add(1, Ordering::Relaxed);
    })
  };
  assert_eq!(outcome.callbacks, 0);
  assert_eq!(calls.load(Ordering::Acquire), 1);
  f.activate();
  let outcome = unsafe {
    f.service.invoke(OP, &mut bytes, |bytes| {
      calls.fetch_add(1, Ordering::Relaxed);
      assert_eq!(value(bytes, 0), 8);
      put(bytes, 1, 16);
    })
  };
  assert_eq!(
    (outcome.original_called, outcome.suppressed, outcome.callbacks),
    (true, false, 3)
  );
  assert_eq!(value(&bytes, 1), 21);
  assert_eq!(
    events.lock().unwrap().iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(),
    [(PRE, 1), (PRE, 4), (POST, 8)]
  );
  assert_eq!(events.lock().unwrap()[2].2, ORIGINAL_CALLED | PAYLOAD_MUTABLE);
  f.service.cleanup(f.context(1), ah, true, true).unwrap();
  let suppress = Box::new(Edit {
    amount: 0,
    action: SUPPRESS,
    status: AN_OK,
    events: events.clone()
  });
  f.subscribe(1, PRE, edit, suppress.as_ref() as *const _ as usize);
  let mut bytes = packet(2);
  let outcome = unsafe {
    f.service
      .invoke(OP, &mut bytes, |_| panic!("suppressed original called"))
  };
  assert_eq!((outcome.original_called, outcome.suppressed), (false, true));
  assert_eq!(events.lock().unwrap().last().unwrap().2, SUPPRESSED | PAYLOAD_MUTABLE);
  f.service.close_session(1);
  f.service.close_session(2);
  println!(
    "INTERCEPTION_TRANSACTIONS_BODY_DONE mutation=ordered original=once suppression=zero_original post=truthful"
  );
}

#[test]
fn failures_rollback_only_their_edits_and_illegal_post_cannot_suppress() {
  let f = Fixture::new(MUTATE_PRE);
  let events = Arc::new(Mutex::new(Vec::new()));
  let failed = Box::new(Edit {
    amount: 100,
    action: CONTINUE,
    status: AN_STATUS_FAULT,
    events: events.clone()
  });
  let healthy = Box::new(Edit {
    amount: 7,
    action: CONTINUE,
    status: AN_OK,
    events: events.clone()
  });
  let illegal = Box::new(Edit {
    amount: 0,
    action: SUPPRESS,
    status: AN_OK,
    events: events.clone()
  });
  f.subscribe(1, PRE, edit, failed.as_ref() as *const _ as usize);
  f.subscribe(2, PRE, edit, healthy.as_ref() as *const _ as usize);
  f.subscribe(2, POST, edit, illegal.as_ref() as *const _ as usize);
  f.activate();
  let mut bytes = packet(1);
  let calls = AtomicUsize::new(0);
  let outcome = unsafe {
    f.service.invoke(OP, &mut bytes, |bytes| {
      assert_eq!(value(bytes, 0), 8);
      calls.fetch_add(1, Ordering::Relaxed);
    })
  };
  assert!(outcome.original_called && !outcome.suppressed);
  assert_eq!(calls.load(Ordering::Acquire), 1);
  assert_eq!(f.service.session_failure(1), Some(AN_STATUS_FAULT));
  assert_eq!(f.service.session_failure(2), Some(AN_STATUS_FAULT));
  println!("INTERCEPTION_ROLLBACK_BODY_DONE failed_edits=discarded healthy_edits=retained illegal_post=rejected");
}

#[test]
fn same_operation_reentry_and_registration_cutoff_preserve_original_once() {
  struct Nested {
    service: Arc<InterceptionService>,
    context: usize,
    registered: AtomicBool,
    posts: AtomicUsize,
    originals: AtomicUsize
  }
  unsafe extern "C" fn post(
    user: *mut c_void,
    _: *const AnInterceptionEventV1,
    _: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    unsafe { &*(user as *const Nested) }
      .posts
      .fetch_add(1, Ordering::Relaxed);
    AN_OK
  }
  unsafe extern "C" fn pre(
    user: *mut c_void,
    _: *const AnInterceptionEventV1,
    _: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    let n = unsafe { &*(user as *const Nested) };
    if !n.registered.swap(true, Ordering::AcqRel) {
      n.service
        .subscribe(n.context as *mut c_void, OP, POST, post, user as usize)
        .unwrap();
    }
    let mut bytes = packet(1);
    let outcome = unsafe {
      n.service.invoke(OP, &mut bytes, |_| {
        n.originals.fetch_add(1, Ordering::Relaxed);
      })
    };
    assert_eq!(outcome.callbacks, 0);
    AN_OK
  }
  let f = Fixture::new(MUTATE_PRE | CAN_SUPPRESS);
  let n = Box::new(Nested {
    service: f.service.clone(),
    context: f.context(1) as usize,
    registered: AtomicBool::new(false),
    posts: AtomicUsize::new(0),
    originals: AtomicUsize::new(0)
  });
  f.subscribe(1, PRE, pre, n.as_ref() as *const _ as usize);
  f.activate();
  for expected in [0, 1] {
    let mut bytes = packet(1);
    unsafe {
      f.service.invoke(OP, &mut bytes, |_| {
        n.originals.fetch_add(1, Ordering::Relaxed);
      })
    };
    assert_eq!(n.posts.load(Ordering::Acquire), expected);
  }
  assert_eq!(n.originals.load(Ordering::Acquire), 4);
  let originals = AtomicUsize::new(0);
  let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    let mut bytes = packet(1);
    unsafe {
      f.service.invoke(OP, &mut bytes, |_| {
        originals.fetch_add(1, Ordering::Relaxed);
        panic!("original failed");
      })
    };
  }));
  assert!(panic.is_err());
  assert_eq!(originals.load(Ordering::Acquire), 1);
  let mut bytes = packet(1);
  assert!(unsafe { f.service.invoke(OP, &mut bytes, |_| {}) }.original_called);
  f.service.close_session(1);
  println!("INTERCEPTION_CUTOFF_BODY_DONE recursive=original_only late_post=next_invocation original_panic=no_retry");
}

#[test]
fn concurrent_native_calls_close_without_waiting_and_release_after_return() {
  struct Block {
    entered: Barrier,
    finish: Barrier
  }
  unsafe extern "C" fn blocked(
    user: *mut c_void,
    _: *const AnInterceptionEventV1,
    _: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    let b = unsafe { &*(user as *const Block) };
    b.entered.wait();
    b.finish.wait();
    AN_OK
  }
  let f = Fixture::new(MUTATE_PRE | CAN_SUPPRESS);
  let b = Arc::new(Block {
    entered: Barrier::new(3),
    finish: Barrier::new(3)
  });
  let handle = f.subscribe(1, PRE, blocked, Arc::as_ptr(&b) as usize);
  f.activate();
  let workers = (0..2)
    .map(|_| {
      let service = f.service.clone();
      std::thread::spawn(move || {
        let mut bytes = packet(1);
        unsafe { service.invoke(OP, &mut bytes, |_| {}) }
      })
    })
    .collect::<Vec<_>>();
  b.entered.wait();
  f.service.close_session(1);
  f.access.revoked.store(true, Ordering::Release);
  assert!(!f.service.session_quiescent(1));
  assert_eq!(
    f.service.cleanup(f.context(1), handle, false, true).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  b.finish.wait();
  for worker in workers {
    assert!(worker.join().unwrap().original_called);
  }
  assert!(f.service.session_quiescent(1));
  f.service.cleanup(f.context(1), handle, false, true).unwrap();
  println!("INTERCEPTION_QUIESCENCE_BODY_DONE concurrent=2 close=nonblocking revoked_release=after_return");
}

#[test]
fn typed_cleanup_capacities_and_quota_use_shared_registry() {
  unsafe extern "C" fn noop(
    _: *mut c_void,
    _: *const AnInterceptionEventV1,
    _: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    AN_OK
  }
  let f = Fixture::new(0);
  let mut out = Handle {
    interface_tag: 99,
    ..Default::default()
  };
  assert_eq!(
    unsafe { ffi::TABLE.subscribe.unwrap()(f.context(1), OP, PRE, None, std::ptr::null_mut(), &mut out, 32) },
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(out.interface_tag, 0);
  assert_eq!(
    unsafe { ffi::TABLE.subscribe.unwrap()(f.context(1), OP, PRE, Some(noop), std::ptr::null_mut(), &mut out, 31) },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(
    f.service.subscribe(f.context(1), OP + 1, PRE, noop, 0).unwrap_err(),
    AN_STATUS_NOT_FOUND
  );
  assert_eq!(
    f.service.subscribe(f.context(1), OP, 99, noop, 0).unwrap_err(),
    AN_STATUS_INVALID_ARGUMENT
  );
  let handles = (0..128).map(|_| f.subscribe(1, PRE, noop, 0)).collect::<Vec<_>>();
  assert_eq!(
    f.service.subscribe(f.context(1), OP, PRE, noop, 0).unwrap_err(),
    AN_STATUS_NOT_READY
  );
  let mut wrong = handles[0];
  wrong.interface_tag ^= 1;
  assert_eq!(
    f.service.cleanup(f.context(1), wrong, true, true).unwrap_err(),
    AN_STATUS_INVALID_ARGUMENT
  );
  assert_eq!(
    f.service.cleanup(f.context(2), handles[0], true, true).unwrap_err(),
    AN_STATUS_REVOKED
  );
  f.service.cleanup(f.context(1), handles[0], true, true).unwrap();
  let replacement = f.subscribe(1, PRE, noop, 0);
  assert_eq!((replacement.slot, replacement.generation), (handles[0].slot, 2));
  assert_eq!(
    f.service.cleanup(f.context(1), handles[0], false, false).unwrap_err(),
    AN_STATUS_STALE
  );
}

#[test]
fn owner_revocation_before_original_discards_pending_mutation_and_suppression() {
  unsafe extern "C" fn revoke(
    user: *mut c_void,
    event: *const AnInterceptionEventV1,
    decision: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    let service = unsafe { &*(user as *const InterceptionService) };
    let bytes = unsafe { std::slice::from_raw_parts_mut((*event).payload.cast::<u8>(), 8) };
    put(bytes, 0, 999);
    unsafe { (*decision).action = SUPPRESS };
    service.registry.close_owner();
    AN_OK
  }
  let f = Fixture::new(MUTATE_PRE | CAN_SUPPRESS);
  f.subscribe(1, PRE, revoke, Arc::as_ptr(&f.service) as usize);
  f.activate();
  let mut bytes = packet(7);
  let called = AtomicUsize::new(0);
  let outcome = unsafe {
    f.service.invoke(OP, &mut bytes, |bytes| {
      assert_eq!(value(bytes, 0), 7);
      called.fetch_add(1, Ordering::Relaxed);
    })
  };
  assert!(outcome.original_called && !outcome.suppressed);
  assert_eq!(called.load(Ordering::Acquire), 1);
}

#[test]
fn invalid_descriptors_and_callback_decisions_fail_without_committing() {
  let f = Fixture::new(0);
  for operation in [
    InterceptionOperation {
      id: 0,
      payload_size: 8,
      capabilities: 0
    },
    InterceptionOperation {
      id: OP,
      payload_size: 0,
      capabilities: 0
    },
    InterceptionOperation {
      id: OP,
      payload_size: 4097,
      capabilities: 0
    },
    InterceptionOperation {
      id: OP,
      payload_size: 8,
      capabilities: 8
    }
  ] {
    assert!(matches!(
      InterceptionService::new(&[operation], Admission::new(), f.access.clone()),
      Err(AN_STATUS_INVALID_ARGUMENT)
    ));
  }
  unsafe extern "C" fn invalid(
    user: *mut c_void,
    event: *const AnInterceptionEventV1,
    decision: *mut AnInterceptionDecisionV1
  ) -> AnStatus {
    unsafe {
      let bytes = std::slice::from_raw_parts_mut((*event).payload.cast::<u8>(), 8);
      put(bytes, 0, 999);
      match user as usize {
        0 => (*decision).action = 99,
        1 => (*decision).reserved = 1,
        2 => (*decision).header.struct_size = 0,
        3 => (*decision).header.major = 2,
        4 => (*decision).header.minor = 1,
        _ => {}
      }
    }
    AN_OK
  }
  for mode in 0..6 {
    let f = Fixture::new(if mode == 5 { 0 } else { MUTATE_PRE });
    f.subscribe(1, PRE, invalid, mode);
    f.activate();
    let mut bytes = packet(4);
    let calls = AtomicUsize::new(0);
    unsafe {
      f.service.invoke(OP, &mut bytes, |bytes| {
        assert_eq!(value(bytes, 0), 4);
        calls.fetch_add(1, Ordering::Relaxed);
      })
    };
    assert_eq!(calls.load(Ordering::Acquire), 1);
    assert_eq!(f.service.session_failure(1), Some(AN_STATUS_FAULT));
  }
  let mut bytes = packet(4);
  let calls = AtomicUsize::new(0);
  for operation in [OP, OP + 1] {
    let payload = if operation == OP { &mut bytes[..3] } else { &mut bytes[..] };
    let result = unsafe {
      f.service.invoke(operation, payload, |_| {
        calls.fetch_add(1, Ordering::Relaxed);
      })
    };
    assert_eq!(result.callbacks, 0);
    assert!(result.original_called);
  }
  assert_eq!(calls.load(Ordering::Acquire), 2);
  println!(
    "INTERCEPTION_VALIDATION_BODY_DONE descriptors=bounded decisions=validated readonly=guarded invalid_driver=original_only"
  );
}
