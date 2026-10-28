use super::subscriptions::{LifecycleRuntime, LifecycleTableBridge};
use andromeda_abi::lifecycle::AN_SUBSCRIPTION_CLOSED;
use andromeda_abi::lifecycle::{AnLifecycleCallbackFn, AnLifecycleStateV1, AnSubscription, AnSubscriptionStateV1};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE
};
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::thread;

static NEXT_SESSION: AtomicU64 = AtomicU64::new(0x1000);

fn new_session() -> (
  LifecycleRuntime,
  super::subscriptions::LifecycleSession,
  LifecycleTableBridge
) {
  let runtime = super::subscriptions::test_runtime();
  let session = runtime
    .open_session(NEXT_SESSION.fetch_add(1, Ordering::Relaxed))
    .expect("unique session");
  let bridge = runtime.bridge();
  (runtime, session, bridge)
}

#[derive(Default)]
struct Recorder {
  count: AtomicUsize,
  sequences: Mutex<Vec<u64>>,
  userdata_seen: AtomicUsize
}

unsafe extern "C" fn record_callback(userdata: *mut c_void, state: *const AnLifecycleStateV1) -> i32 {
  let recorder = unsafe { &*(userdata as *const Recorder) };
  let state = unsafe { &*state };
  recorder.count.fetch_add(1, Ordering::Relaxed);
  recorder.userdata_seen.store(0xfeed, Ordering::Release);
  recorder.sequences.lock().expect("sequence lock").push(state.sequence);
  AN_OK
}

struct PublishingRecorder {
  session: Arc<super::subscriptions::LifecycleSession>,
  recorder: Arc<Recorder>,
  published: AtomicUsize
}

unsafe extern "C" fn publishing_callback(userdata: *mut c_void, state: *const AnLifecycleStateV1) -> i32 {
  let data = unsafe { &*(userdata as *const PublishingRecorder) };
  let state = unsafe { &*state };
  data.recorder.count.fetch_add(1, Ordering::Relaxed);
  data
    .recorder
    .sequences
    .lock()
    .expect("sequence lock")
    .push(state.sequence);
  if data.published.fetch_add(1, Ordering::AcqRel) == 0 {
    data.session.publish(2, 2);
  }
  AN_OK
}

unsafe extern "C" fn failing_callback(_userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> i32 {
  -11
}

unsafe extern "C" fn count_callback(userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> i32 {
  let calls = unsafe { &*(userdata as *const AtomicUsize) };
  calls.fetch_add(1, Ordering::AcqRel);
  AN_OK
}

#[test]
fn table_snapshot_and_output_contract_are_bounded() {
  let (_, session, bridge) = new_session();
  let table = bridge.table();
  assert_eq!(
    table.header.struct_size as usize,
    size_of::<andromeda_abi::lifecycle::AnLifecycleV1>()
  );
  assert!(table.snapshot.is_some() && table.subscribe.is_some() && table.unsubscribe.is_some());

  let snapshot = table.snapshot.expect("snapshot");
  let mut state = AnLifecycleStateV1 {
    header: andromeda_abi::AnHeader {
      struct_size: 0xaaaa_aaaa,
      major: 0xbbbb_bbbb,
      minor: 0xcccc_cccc
    },
    reserved: 0xdddd_dddd,
    runtime_generation: 0,
    session_generation: 0,
    sequence: 0,
    readiness_bits: 0,
    capability_revision: 0
  };
  let status = unsafe { snapshot(bridge.session_context(&session), &mut state, 4) };
  assert_eq!(status, AN_STATUS_BUFFER_TOO_SMALL);
  assert_eq!(state.header.struct_size, 0xaaaa_aaaa);

  let status = unsafe {
    snapshot(
      bridge.session_context(&session),
      &mut state,
      size_of::<AnLifecycleStateV1>() as u32
    )
  };
  assert_eq!(status, AN_OK);
  assert_eq!(state.header.struct_size as usize, size_of::<AnLifecycleStateV1>());
  assert_eq!(state.reserved, 0);
  assert_eq!(state.sequence, 1);

  let mut storage = [0xa5_u8; size_of::<AnLifecycleStateV1>() + 8];
  let status = unsafe {
    snapshot(
      bridge.session_context(&session),
      storage.as_mut_ptr().cast(),
      storage.len() as u32
    )
  };
  assert_eq!(status, AN_OK);
  assert!(
    storage[size_of::<AnLifecycleStateV1>()..]
      .iter()
      .all(|byte| *byte == 0xa5)
  );

  let mut short_subscription = AnSubscription {
    session_generation: 0xdead,
    slot: 0xbeef,
    generation: 0xcafe
  };
  assert_eq!(
    unsafe {
      table.subscribe.expect("subscribe")(
        bridge.session_context(&session),
        Some(record_callback),
        ptr::null_mut(),
        &mut short_subscription,
        (size_of::<AnSubscription>() - 1) as u32
      )
    },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(short_subscription.session_generation, 0xdead);

  let status = unsafe { snapshot(bridge.session_context(&session), ptr::null_mut(), u32::MAX) };
  assert_eq!(status, AN_STATUS_INVALID_ARGUMENT);
}

#[test]
fn activation_coalesces_initial_and_latest_state_without_inline_callback() {
  let (_, session, bridge) = new_session();
  let table = bridge.table();
  let snapshot = table.snapshot.expect("snapshot");
  let subscribe = table.subscribe.expect("subscribe");
  let recorder = Arc::new(Recorder::default());
  let userdata = Arc::as_ptr(&recorder) as *mut c_void;
  let mut handle = AnSubscription::default();

  let mut pre_activation = AnLifecycleStateV1::default();
  assert_eq!(
    unsafe { snapshot(bridge.session_context(&session), &mut pre_activation, 56) },
    AN_OK
  );
  assert_eq!(
    unsafe {
      subscribe(
        bridge.session_context(&session),
        Some(record_callback as AnLifecycleCallbackFn),
        userdata,
        &mut handle,
        size_of::<AnSubscription>() as u32
      )
    },
    AN_OK
  );
  assert_eq!(recorder.count.load(Ordering::Acquire), 0);
  assert_eq!(
    session.publish(andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE, 0),
    AN_OK
  );
  assert_eq!(session.activate(), AN_OK);
  assert_eq!(
    session.publish(andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE, 7),
    AN_OK
  );
  let report = session.dispatch_pass().expect("dispatch");
  assert_eq!(report.delivered, 1);
  assert_eq!(recorder.count.load(Ordering::Acquire), 1);
  assert_eq!(recorder.userdata_seen.load(Ordering::Acquire), 0xfeed);
  assert_eq!(*recorder.sequences.lock().expect("sequence lock"), vec![3]);
  session.revoke();
}

struct SelfCancel {
  bridge: LifecycleTableBridge,
  context: *mut c_void,
  handle: Mutex<AnSubscription>,
  unsubscribe_status: AtomicUsize,
  quiescence_status: AtomicUsize,
  quiescence_flags: AtomicUsize,
  release_status: AtomicUsize
}

unsafe extern "C" fn self_cancel_callback(userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> i32 {
  let data = unsafe { &*(userdata as *const SelfCancel) };
  let handle = *data.handle.lock().expect("handle lock");
  let unsubscribe = data.bridge.table().unsubscribe.expect("unsubscribe");
  let quiescence = data.bridge.table().quiescence.expect("quiescence");
  let release = data.bridge.table().release.expect("release");
  let mut output = AnSubscriptionStateV1::default();
  data.unsubscribe_status.store(
    unsafe {
      unsubscribe(
        data.context,
        handle,
        &mut output,
        size_of::<AnSubscriptionStateV1>() as u32
      )
    } as usize,
    Ordering::Release
  );
  data.quiescence_status.store(
    unsafe {
      quiescence(
        data.context,
        handle,
        &mut output,
        size_of::<AnSubscriptionStateV1>() as u32
      )
    } as usize,
    Ordering::Release
  );
  data.quiescence_flags.store(output.flags as usize, Ordering::Release);
  data
    .release_status
    .store(unsafe { release(data.context, handle) } as usize, Ordering::Release);
  AN_OK
}

#[test]
fn self_cancel_does_not_wait_and_quiescence_follows_callback_return() {
  let (_, session, bridge) = new_session();
  session.activate();
  let data = Arc::new(SelfCancel {
    bridge,
    context: bridge.session_context(&session),
    handle: Mutex::new(AnSubscription::default()),
    unsubscribe_status: AtomicUsize::new(0),
    quiescence_status: AtomicUsize::new(0),
    quiescence_flags: AtomicUsize::new(0),
    release_status: AtomicUsize::new(0)
  });
  let mut handle = AnSubscription::default();
  let subscribe = bridge.table().subscribe.expect("subscribe");
  assert_eq!(
    unsafe {
      subscribe(
        bridge.session_context(&session),
        Some(self_cancel_callback),
        Arc::as_ptr(&data) as *mut c_void,
        &mut handle,
        16
      )
    },
    AN_OK
  );
  *data.handle.lock().expect("handle lock") = handle;
  session.publish(1, 0);
  session.dispatch_pass().expect("dispatch");
  assert_eq!(data.unsubscribe_status.load(Ordering::Acquire) as i32, AN_OK);
  assert_eq!(data.quiescence_status.load(Ordering::Acquire) as i32, AN_OK);
  assert_eq!(
    data.quiescence_flags.load(Ordering::Acquire) as u32,
    AN_SUBSCRIPTION_CLOSED
  );
  assert_eq!(data.release_status.load(Ordering::Acquire) as i32, AN_STATUS_NOT_READY);

  let mut output = AnSubscriptionStateV1::default();
  let unsubscribe = bridge.table().unsubscribe.expect("unsubscribe");
  assert_eq!(
    unsafe { unsubscribe(bridge.session_context(&session), handle, &mut output, 16) },
    AN_OK
  );
  assert_eq!(output.flags, 3);
  let quiescence = bridge.table().quiescence.expect("quiescence");
  assert_eq!(
    unsafe { quiescence(bridge.session_context(&session), handle, &mut output, 16) },
    AN_OK
  );
  assert_eq!(output.flags, 3);
  assert_eq!(
    unsafe { bridge.table().release.expect("release")(bridge.session_context(&session), handle) },
    AN_OK
  );
  assert_eq!(
    unsafe { bridge.table().release.expect("release")(bridge.session_context(&session), handle) },
    AN_STATUS_STALE
  );
}

#[test]
fn bounded_quota_generation_and_revocation_cleanup_are_explicit() {
  let (_, session, bridge) = new_session();
  let context = bridge.session_context(&session);
  let table = bridge.table();
  let subscribe = table.subscribe.expect("subscribe");
  let unsubscribe = table.unsubscribe.expect("unsubscribe");
  let quiescence = table.quiescence.expect("quiescence");
  let release = table.release.expect("release");
  let recorder = Arc::new(Recorder::default());
  session.activate();
  let mut handles = Vec::new();
  for _ in 0..128 {
    let mut handle = AnSubscription::default();
    assert_eq!(
      unsafe {
        subscribe(
          context,
          Some(record_callback),
          Arc::as_ptr(&recorder) as *mut c_void,
          &mut handle,
          16
        )
      },
      AN_OK
    );
    handles.push(handle);
  }
  let mut extra = AnSubscription::default();
  assert_eq!(
    unsafe { subscribe(context, Some(record_callback), ptr::null_mut(), &mut extra, 16) },
    AN_STATUS_NOT_READY
  );

  let first = handles[0];
  let (_, foreign_session, foreign_bridge) = new_session();
  foreign_session.activate();
  let mut foreign_output = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe {
      foreign_bridge.table().unsubscribe.expect("unsubscribe")(
        foreign_bridge.session_context(&foreign_session),
        first,
        &mut foreign_output,
        16
      )
    },
    AN_STATUS_REVOKED
  );
  let mut output = AnSubscriptionStateV1::default();
  assert_eq!(unsafe { unsubscribe(context, first, &mut output, 16) }, AN_OK);
  assert_eq!(unsafe { quiescence(context, first, &mut output, 16) }, AN_OK);
  assert_eq!(unsafe { release(context, first) }, AN_OK);
  let mut replacement = AnSubscription::default();
  assert_eq!(
    unsafe { subscribe(context, Some(record_callback), ptr::null_mut(), &mut replacement, 16) },
    AN_OK
  );
  assert_eq!(replacement.slot, first.slot);
  assert_ne!(replacement.generation, first.generation);
  assert_eq!(unsafe { release(context, first) }, AN_STATUS_STALE);

  session.revoke();
  let mut state = AnLifecycleStateV1::default();
  assert_eq!(
    unsafe { table.snapshot.expect("snapshot")(context, &mut state, 56) },
    AN_STATUS_REVOKED
  );
  assert_eq!(
    unsafe { subscribe(context, Some(record_callback), ptr::null_mut(), &mut extra, 16) },
    AN_STATUS_REVOKED
  );
  assert_eq!(unsafe { release(context, replacement) }, AN_OK);
}

#[test]
fn publication_during_callback_remains_pending_for_next_pass_and_unknown_context_fails_closed() {
  let (_, session, bridge) = new_session();
  session.activate();
  let recorder = Arc::new(Recorder::default());
  let publishing = Arc::new(PublishingRecorder {
    session: Arc::new(session),
    recorder: Arc::clone(&recorder),
    published: AtomicUsize::new(0)
  });
  let session_ref = Arc::clone(&publishing.session);
  let context = bridge.session_context(&publishing.session);
  let mut handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        context,
        Some(publishing_callback),
        Arc::as_ptr(&publishing) as *mut c_void,
        &mut handle,
        16
      )
    },
    AN_OK
  );
  assert_eq!(session_ref.publish(1, 1), AN_OK);
  assert_eq!(session_ref.dispatch_pass().expect("first dispatch").delivered, 1);
  assert_eq!(session_ref.dispatch_pass().expect("second dispatch").delivered, 1);
  assert_eq!(*recorder.sequences.lock().expect("sequence lock"), vec![2, 3]);
  let mut state = AnLifecycleStateV1::default();
  assert_eq!(
    unsafe { bridge.table().snapshot.expect("snapshot")(1usize as *mut c_void, &mut state, 56) },
    AN_STATUS_REVOKED
  );
  session_ref.revoke();
}

#[test]
fn dispatch_budget_rotates_and_snapshot_admission_cancellation_is_deterministic() {
  let (_, session, bridge) = new_session();
  session.activate();
  let context = bridge.session_context(&session);
  let recorder = Arc::new(Recorder::default());
  let subscribe = bridge.table().subscribe.expect("subscribe");
  let mut handles = Vec::new();
  for _ in 0..65 {
    let mut handle = AnSubscription::default();
    assert_eq!(
      unsafe {
        subscribe(
          context,
          Some(record_callback),
          Arc::as_ptr(&recorder) as *mut c_void,
          &mut handle,
          16
        )
      },
      AN_OK
    );
    handles.push(handle);
  }
  session.publish(1, 0);
  let first_budget = session.dispatch_pass().expect("first budgeted pass");
  assert_eq!(first_budget.delivered, 64);
  assert_eq!(first_budget.invocations, 64);
  let second_budget = session.dispatch_pass().expect("rotated pass");
  assert_eq!(second_budget.delivered, 1);
  assert_eq!(second_budget.invocations, 1);

  let (_, cancelled, cancelled_bridge) = new_session();
  cancelled.activate();
  let cancelled_context = cancelled_bridge.session_context(&cancelled);
  let mut cancelled_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      cancelled_bridge.table().subscribe.expect("subscribe")(
        cancelled_context,
        Some(record_callback),
        Arc::as_ptr(&recorder) as *mut c_void,
        &mut cancelled_handle,
        16
      )
    },
    AN_OK
  );
  cancelled.publish(1, 0);
  super::subscriptions::arm_test_cancel_before_admit();
  assert_eq!(
    cancelled.dispatch_pass().expect("cancelled admission pass").delivered,
    0
  );
  let mut output = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe {
      cancelled_bridge.table().unsubscribe.expect("unsubscribe")(cancelled_context, cancelled_handle, &mut output, 16)
    },
    AN_OK
  );
  assert_eq!(
    unsafe {
      cancelled_bridge.table().quiescence.expect("quiescence")(cancelled_context, cancelled_handle, &mut output, 16)
    },
    AN_OK
  );
  assert_eq!(
    unsafe { cancelled_bridge.table().release.expect("release")(cancelled_context, cancelled_handle) },
    AN_OK
  );
  session.revoke();
  let _ = handles;
}

#[test]
fn callback_failure_closes_the_whole_event_session() {
  let (_, session, bridge) = new_session();
  session.activate();
  let context = bridge.session_context(&session);
  let mut handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(context, Some(failing_callback), ptr::null_mut(), &mut handle, 16)
    },
    AN_OK
  );
  session.publish(1, 0);
  let report = session.dispatch_pass().expect("failure report");
  assert_eq!(report.delivered, 0);
  assert_eq!(report.invocations, 1);
  assert_eq!(report.failed, Some(-11));
  assert_eq!(report.failed_session_generation, Some(session.session_generation()));
  assert_eq!(
    report.failed_subscription.as_ref().map(|value| value.slot),
    Some(handle.slot)
  );
  assert_eq!(session.dispatch_pass().expect("closed event pass").delivered, 0);
  let mut replacement = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        context,
        Some(record_callback),
        ptr::null_mut(),
        &mut replacement,
        16
      )
    },
    AN_STATUS_REVOKED
  );
}

struct NestedDispatch {
  session: Arc<super::subscriptions::LifecycleSession>,
  result: AtomicUsize
}

unsafe extern "C" fn nested_dispatch_callback(userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> i32 {
  let nested = unsafe { &*(userdata as *const NestedDispatch) };
  let status = nested
    .session
    .dispatch_pass()
    .expect_err("nested dispatch must be rejected")
    .0;
  nested.result.store(status as usize, Ordering::Release);
  AN_OK
}

struct CrossSessionRegistration {
  bridge: LifecycleTableBridge,
  target_context: usize,
  recorder: Arc<Recorder>,
  handle: Mutex<Option<AnSubscription>>
}

unsafe extern "C" fn cross_session_registration_callback(
  userdata: *mut c_void,
  _state: *const AnLifecycleStateV1
) -> i32 {
  let registration = unsafe { &*(userdata as *const CrossSessionRegistration) };
  let mut handle = AnSubscription::default();
  let status = unsafe {
    registration.bridge.table().subscribe.expect("subscribe")(
      registration.target_context as *mut c_void,
      Some(record_callback),
      Arc::as_ptr(&registration.recorder) as *mut c_void,
      &mut handle,
      16
    )
  };
  if status == AN_OK {
    *registration.handle.lock().expect("cross handle lock") = Some(handle);
  }
  status
}

#[test]
fn owner_publication_and_global_budget_cover_multiple_sessions() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let first = runtime.open_session(0x2001).expect("first session");
  let second = runtime.open_session(0x2002).expect("second session");
  assert_eq!(runtime.publish(1, 4), AN_OK);
  let first_state = first.snapshot().expect("first state");
  let second_state = second.snapshot().expect("second state");
  assert_eq!(first_state.runtime_generation, second_state.runtime_generation);
  assert_eq!(first_state.sequence, second_state.sequence);
  assert_eq!(first_state.readiness_bits, 1);
  assert_eq!(first_state.capability_revision, 4);
  assert_ne!(first_state.session_generation, second_state.session_generation);
  assert_eq!(runtime.publish(1, 3), AN_STATUS_INVALID_ARGUMENT);
  assert_eq!(first.activate(), AN_OK);
  assert_eq!(second.activate(), AN_OK);
  let first_recorder = Arc::new(Recorder::default());
  let second_recorder = Arc::new(Recorder::default());
  let subscribe = bridge.table().subscribe.expect("subscribe");
  let first_context = bridge.session_context(&first);
  let second_context = bridge.session_context(&second);
  for _ in 0..40 {
    let mut handle = AnSubscription::default();
    assert_eq!(
      unsafe {
        subscribe(
          first_context,
          Some(record_callback),
          Arc::as_ptr(&first_recorder) as *mut c_void,
          &mut handle,
          16
        )
      },
      AN_OK
    );
    let mut handle = AnSubscription::default();
    assert_eq!(
      unsafe {
        subscribe(
          second_context,
          Some(record_callback),
          Arc::as_ptr(&second_recorder) as *mut c_void,
          &mut handle,
          16
        )
      },
      AN_OK
    );
  }
  let first_pass = runtime.dispatch_pass().expect("global pass");
  assert_eq!(first_pass.delivered, 64);
  let second_pass = runtime.dispatch_pass().expect("second global pass");
  assert_eq!(second_pass.delivered, 16);
  assert!(first_recorder.count.load(Ordering::Acquire) > 0);
  assert!(second_recorder.count.load(Ordering::Acquire) > 0);
  first.revoke();
  second.revoke();
}

#[test]
fn nested_cross_session_dispatch_is_rejected_and_new_cross_session_registration_waits() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let first = Arc::new(runtime.open_session(0x2101).expect("first session"));
  let second = Arc::new(runtime.open_session(0x2102).expect("second session"));
  first.activate();
  second.activate();
  runtime.publish(1, 0);
  let nested = Arc::new(NestedDispatch {
    session: Arc::clone(&second),
    result: AtomicUsize::new(0)
  });
  let mut nested_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&first),
        Some(nested_dispatch_callback),
        Arc::as_ptr(&nested) as *mut c_void,
        &mut nested_handle,
        16
      )
    },
    AN_OK
  );
  assert_eq!(runtime.dispatch_pass().expect("outer pass").delivered, 1);
  assert_eq!(nested.result.load(Ordering::Acquire) as i32, AN_STATUS_NOT_READY);

  let target_recorder = Arc::new(Recorder::default());
  let registration = Arc::new(CrossSessionRegistration {
    bridge,
    target_context: bridge.session_context(&second) as usize,
    recorder: Arc::clone(&target_recorder),
    handle: Mutex::new(None)
  });
  let mut registration_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&first),
        Some(cross_session_registration_callback),
        Arc::as_ptr(&registration) as *mut c_void,
        &mut registration_handle,
        16
      )
    },
    AN_OK
  );
  assert_eq!(runtime.dispatch_pass().expect("cross registration pass").delivered, 1);
  assert_eq!(target_recorder.count.load(Ordering::Acquire), 0);
  assert_eq!(runtime.dispatch_pass().expect("deferred target pass").delivered, 1);
  assert_eq!(target_recorder.count.load(Ordering::Acquire), 1);
  first.revoke();
  second.revoke();
}

#[test]
fn canonical_context_binding_and_resolution_faults_do_not_alias() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let mut canonical = 0x1234_u64;
  let mut foreign = 0x5678_u64;
  let session = runtime
    .open_session_with_context(0x2201, (&mut canonical as *mut u64).cast())
    .expect("canonical binding");
  assert_eq!(bridge.session_context(&session), (&mut canonical as *mut u64).cast());
  assert!(
    runtime
      .open_session_with_context(0x2202, (&mut canonical as *mut u64).cast())
      .is_err()
  );
  let mut state = AnLifecycleStateV1::default();
  assert_eq!(
    unsafe { bridge.table().snapshot.expect("snapshot")((&mut foreign as *mut u64).cast(), &mut state, 56) },
    AN_STATUS_REVOKED
  );
  super::subscriptions::set_test_resolution_fault(runtime, true);
  assert_eq!(
    unsafe { bridge.table().snapshot.expect("snapshot")(bridge.session_context(&session), &mut state, 56) },
    andromeda_abi::AN_STATUS_FAULT
  );
  super::subscriptions::set_test_resolution_fault(runtime, false);
}

#[test]
fn drain_pause_closes_registration_before_the_next_callback_admission() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let session = Arc::new(runtime.open_session(0x2301).expect("session"));
  session.activate();
  let recorder = Arc::new(Recorder::default());
  let mut handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&session),
        Some(record_callback),
        Arc::as_ptr(&recorder) as *mut c_void,
        &mut handle,
        16
      )
    },
    AN_OK
  );
  runtime.publish(1, 0);
  let entered = Arc::new(Barrier::new(2));
  let release = Arc::new(Barrier::new(2));
  super::subscriptions::arm_test_admit_pause(Arc::clone(&entered), Arc::clone(&release));
  let draining = Arc::clone(&session);
  let worker = thread::spawn(move || {
    entered.wait();
    draining.drain();
    release.wait();
  });
  assert_eq!(session.dispatch_pass().expect("paused pass").delivered, 0);
  worker.join().expect("drain worker");
  assert_eq!(recorder.count.load(Ordering::Acquire), 0);
  let mut output = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe {
      bridge.table().unsubscribe.expect("unsubscribe")(bridge.session_context(&session), handle, &mut output, 16)
    },
    AN_OK
  );
  assert_eq!(output.flags, 3);
  assert_eq!(
    unsafe { bridge.table().release.expect("release")(bridge.session_context(&session), handle) },
    AN_OK
  );
}

#[test]
fn physical_quiescence_supports_concurrent_release_and_terminal_retirement() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let session = Arc::new(runtime.open_session(0x2401).expect("session"));
  session.activate();
  let context = bridge.session_context(&session) as usize;
  let mut handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        context as *mut c_void,
        Some(record_callback),
        ptr::null_mut(),
        &mut handle,
        16
      )
    },
    AN_OK
  );
  let mut output = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe { bridge.table().unsubscribe.expect("unsubscribe")(context as *mut c_void, handle, &mut output, 16) },
    AN_OK
  );
  assert_eq!(output.flags, 3);
  let table = bridge.table();
  let left = thread::spawn(move || unsafe { table.release.expect("release")(context as *mut c_void, handle) });
  let right = thread::spawn(move || unsafe { table.release.expect("release")(context as *mut c_void, handle) });
  let statuses = [left.join().expect("left release"), right.join().expect("right release")];
  assert!(statuses.contains(&AN_OK));
  assert!(statuses.contains(&AN_STATUS_STALE));

  let retired = runtime.open_session(0x2402).expect("retirement session");
  retired.activate();
  super::subscriptions::arm_test_slot_retirement(&retired);
  let mut retired_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      table.subscribe.expect("subscribe")(
        bridge.session_context(&retired),
        Some(record_callback),
        ptr::null_mut(),
        &mut retired_handle,
        16
      )
    },
    AN_OK
  );
  assert_eq!(retired_handle.generation, u32::MAX);
  assert_eq!(
    unsafe {
      table.unsubscribe.expect("unsubscribe")(bridge.session_context(&retired), retired_handle, &mut output, 16)
    },
    AN_OK
  );
  assert_eq!(
    unsafe { table.release.expect("release")(bridge.session_context(&retired), retired_handle) },
    AN_OK
  );
  let mut replacement = AnSubscription::default();
  assert_eq!(
    unsafe {
      table.subscribe.expect("subscribe")(
        bridge.session_context(&retired),
        Some(record_callback),
        ptr::null_mut(),
        &mut replacement,
        16
      )
    },
    AN_OK
  );
  assert_ne!(replacement.slot, retired_handle.slot);
  session.revoke();
  retired.revoke();
}

#[test]
fn owner_sequence_overflow_is_terminal_for_all_sessions() {
  let runtime = super::subscriptions::test_runtime();
  let first = runtime.open_session(0x2501).expect("first session");
  let second = runtime.open_session(0x2502).expect("second session");
  super::subscriptions::arm_test_publication_overflow(runtime);
  assert_eq!(runtime.publish(1, 0), andromeda_abi::AN_STATUS_FAULT);
  assert_eq!(
    first.snapshot().expect_err("terminal first snapshot").0,
    andromeda_abi::AN_STATUS_REVOKED
  );
  assert_eq!(
    second.snapshot().expect_err("terminal second snapshot").0,
    andromeda_abi::AN_STATUS_REVOKED
  );
  assert_eq!(runtime.publish(0, 0), andromeda_abi::AN_STATUS_FAULT);
}

#[test]
fn owner_dispatch_thread_binding_rejects_foreign_selected_threads() {
  let runtime = super::subscriptions::test_runtime();
  assert_eq!(runtime.bind_selected_thread(), AN_OK);
  let foreign = thread::spawn(move || runtime.dispatch_pass().expect_err("foreign dispatch thread").0);
  assert_eq!(foreign.join().expect("foreign thread"), AN_STATUS_NOT_READY);
}

#[test]
fn bounded_pass_reports_failed_identity_and_preserves_other_session() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let first = runtime.open_session(0x2601).expect("first session");
  let second = runtime.open_session(0x2602).expect("second session");
  first.activate();
  second.activate();
  runtime.publish(1, 0);
  let recorder = Arc::new(Recorder::default());
  let mut first_handle = AnSubscription::default();
  let mut second_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&first),
        Some(record_callback),
        Arc::as_ptr(&recorder) as *mut c_void,
        &mut first_handle,
        16
      )
    },
    AN_OK
  );
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&second),
        Some(failing_callback),
        ptr::null_mut(),
        &mut second_handle,
        16
      )
    },
    AN_OK
  );

  let mut pass = runtime.begin_pass().expect("begin bounded pass");
  assert_eq!(pass.step().expect("first step").expect("first outcome").status, AN_OK);
  let failure = pass.step().expect("failure step").expect("failure outcome");
  assert_eq!(failure.session_generation, second.session_generation());
  assert_eq!(failure.subscription.slot, second_handle.slot);
  assert_eq!(failure.subscription.generation, second_handle.generation);
  assert_eq!(failure.status, -11);
  assert_eq!(failure.sequence, 2);
  assert_eq!(pass.invocations(), 2);
  assert!(pass.step().expect("exhausted step").is_none());
  assert_eq!(recorder.count.load(Ordering::Acquire), 1);
  assert_eq!(second.activate(), AN_STATUS_REVOKED);
  let mut replacement = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&first),
        Some(record_callback),
        Arc::as_ptr(&recorder) as *mut c_void,
        &mut replacement,
        16
      )
    },
    AN_OK
  );
  first.revoke();
  second.revoke();
}

#[test]
fn host_can_drain_after_step_and_drop_unfinished_pass_without_losing_the_next_pass() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let session = runtime.open_session(0x2701).expect("session");
  session.activate();
  runtime.publish(1, 0);
  let calls = Arc::new(AtomicUsize::new(0));
  let mut first = AnSubscription::default();
  let mut second = AnSubscription::default();
  for handle in [&mut first, &mut second] {
    assert_eq!(
      unsafe {
        bridge.table().subscribe.expect("subscribe")(
          bridge.session_context(&session),
          Some(count_callback),
          Arc::as_ptr(&calls) as *mut c_void,
          handle,
          16
        )
      },
      AN_OK
    );
  }
  let pass = runtime.begin_pass().expect("begin pass");
  assert!(
    runtime.dispatch_pass().is_err(),
    "nested dispatch between steps must be rejected"
  );
  drop(pass);
  let mut pass = runtime.begin_pass().expect("begin replacement pass");
  assert!(pass.step().expect("replacement step").is_some());
  drop(pass);
  assert_eq!(calls.load(Ordering::Acquire), 1);

  let mut pass = runtime.begin_pass().expect("begin drain pass");
  assert!(pass.step().expect("first callback").is_some());
  session.drain();
  assert!(pass.step().expect("drained second callback").is_none());
  assert_eq!(pass.invocations(), 1);
  drop(pass);
  session.revoke();
}

#[test]
fn terminal_publication_rejects_all_new_admission_but_keeps_existing_cleanup() {
  let runtime = super::subscriptions::test_runtime();
  let bridge = runtime.bridge();
  let session = runtime.open_session(0x2801).expect("existing session");
  session.activate();
  let mut handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&session),
        Some(record_callback),
        ptr::null_mut(),
        &mut handle,
        16
      )
    },
    AN_OK
  );
  super::subscriptions::arm_test_publication_overflow(runtime);
  assert_eq!(runtime.publish(1, 0), AN_STATUS_FAULT);
  assert_eq!(
    runtime
      .open_session(0x2802)
      .err()
      .expect("new session after terminal")
      .0,
    AN_STATUS_FAULT
  );
  assert_eq!(session.activate(), AN_STATUS_FAULT);
  let mut new_handle = AnSubscription::default();
  assert_eq!(
    unsafe {
      bridge.table().subscribe.expect("subscribe")(
        bridge.session_context(&session),
        Some(record_callback),
        ptr::null_mut(),
        &mut new_handle,
        16
      )
    },
    AN_STATUS_FAULT
  );
  assert_eq!(runtime.begin_pass().err().expect("terminal begin").0, AN_STATUS_FAULT);
  assert_eq!(runtime.dispatch_pass().expect_err("terminal batch").0, AN_STATUS_FAULT);
  let mut output = AnSubscriptionStateV1::default();
  assert_eq!(
    unsafe {
      bridge.table().quiescence.expect("quiescence")(bridge.session_context(&session), handle, &mut output, 16)
    },
    AN_OK
  );
  assert_eq!(output.flags, 3);
  assert_eq!(
    unsafe { bridge.table().release.expect("release")(bridge.session_context(&session), handle) },
    AN_OK
  );
}

#[test]
fn terminal_and_insertion_interleave_has_no_unclosed_escape() {
  let runtime = super::subscriptions::test_runtime();
  super::subscriptions::arm_test_publication_overflow(runtime);
  let entered = Arc::new(Barrier::new(2));
  let release = Arc::new(Barrier::new(2));
  super::subscriptions::arm_test_insert_pause(Arc::clone(&entered), Arc::clone(&release));
  let inserter = thread::spawn(move || runtime.open_session(0x2901));
  entered.wait();
  let publisher = thread::spawn(move || runtime.publish(1, 0));
  release.wait();
  let inserted = inserter
    .join()
    .expect("insertion thread")
    .expect("insertion precedes terminal");
  assert_eq!(publisher.join().expect("publisher thread"), AN_STATUS_FAULT);
  assert_eq!(inserted.activate(), AN_STATUS_FAULT);
  assert_eq!(
    runtime.open_session(0x2902).err().expect("post-terminal insertion").0,
    AN_STATUS_FAULT
  );
}

#[test]
fn construction_fault_releases_owner_gate_for_next_pass() {
  let runtime = super::subscriptions::test_runtime();
  super::subscriptions::arm_test_construction_fault(runtime);
  assert_eq!(
    runtime.begin_pass().err().expect("injected construction fault").0,
    AN_STATUS_FAULT
  );
  let unfinished = runtime.begin_pass().expect("gate released after construction fault");
  drop(unfinished);
  assert!(
    runtime.begin_pass().is_ok(),
    "dropping an unfinished pass retains future availability"
  );
}
