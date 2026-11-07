use super::*;

#[test]
fn original_lifecycle_subscription_publishes_and_queries_after_render_handoff() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();

  let mut candidate = mock_candidate("mock.lifecycle.migration", 0x79);
  candidate.module.entry = EntryAddress(mock_entry_lifecycle_migration as *const () as usize);
  let session = candidate.session.clone();
  lock_manager().pending.push_back(candidate);

  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  let owner_a = lifecycle_render_thread_id();
  let initial = {
    let record = LIFECYCLE_MIGRATION_RECORD
      .get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()))
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(record.sessions.len(), 1, "the original subscriber must publish on A");
    assert_eq!(record.threads[0], owner_a);
    assert_eq!(record.query_statuses[0], AN_OK);
    record.clone()
  };
  assert_eq!(MOCK_ENTRIES.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);

  let owner_b = std::thread::current().id();
  notify_render_owner_change(owner_a, owner_b);
  let runtime = LifecycleRuntime::new();
  assert_eq!(
    runtime.publish(initial.readiness_bits[0], initial.capability_revisions[0] + 1),
    AN_OK
  );
  draw_real_frame(&context);

  {
    let record = LIFECYCLE_MIGRATION_RECORD
      .get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()))
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());
    assert_eq!(record.sessions, vec![initial.sessions[0], initial.sessions[0]]);
    assert_eq!(record.threads, vec![owner_a, owner_b]);
    assert_eq!(record.sequences, vec![initial.sequences[0], initial.sequences[0] + 1]);
    assert_eq!(
      record.capability_revisions,
      vec![initial.capability_revisions[0], initial.capability_revisions[0] + 1]
    );
    assert_eq!(record.query_statuses, vec![AN_OK, AN_OK]);
  }
  assert_eq!(
    MOCK_ENTRIES.load(Ordering::Acquire),
    1,
    "handoff must not re-enter the plugin"
  );
  assert_eq!(
    MOCK_STARTS.load(Ordering::Acquire),
    1,
    "handoff must not restart the plugin"
  );

  let host_context = {
    let record = LIFECYCLE_MIGRATION_RECORD
      .get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()))
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());
    record.host_context
  };
  let host = unsafe { &*(host_context as *const AnHostV1) };
  let mut output = ptr::null();
  let outside_scope_status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str("common.runtime"),
      ABI_MAJOR,
      0,
      size_of::<AnHeader>() as u32,
      &mut output
    )
  };
  assert_eq!(outside_scope_status, AN_STATUS_REVOKED);
  assert!(output.is_null());
  assert!(!session.is_revoked(), "a scope denial must not revoke the subscriber");

  notify_render_owner_change(owner_b, owner_a);
  assert_eq!(
    runtime.publish(initial.readiness_bits[0], initial.capability_revisions[0] + 2),
    AN_OK
  );
  draw_lifecycle_frame(&context);
  let record = LIFECYCLE_MIGRATION_RECORD
    .get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  assert_eq!(record.sessions, vec![initial.sessions[0]; 3]);
  assert_eq!(record.threads, vec![owner_a, owner_b, owner_a]);
  assert_eq!(
    record.sequences,
    vec![initial.sequences[0], initial.sequences[0] + 1, initial.sequences[0] + 2]
  );
  assert_eq!(record.query_statuses, vec![AN_OK; 3]);
  assert_eq!(MOCK_ENTRIES.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);
  assert!(!session.is_revoked());
}

#[test]
fn render_owner_rejects_other_thread_before_pending_negotiation() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let first = mock_candidate("mock.owner.first", 0x60);
  lock_manager().pending.push_back(first);
  let context = egui::Context::default();
  draw_real_frame(&context);
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);

  lock_manager()
    .pending
    .push_back(mock_candidate("mock.owner.second", 0x61));
  let other_thread = std::thread::spawn(|| draw_real_frame(&egui::Context::default()));
  other_thread.join().unwrap();
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);
  assert_eq!(lock_manager().pending.len(), 1);

  draw_real_frame(&context);
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 2);
  assert!(lock_manager().pending.is_empty());
}

#[test]
fn render_owner_handoff_rebinds_checked_out_plugin_without_overlap() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let candidate = mock_candidate("mock.handoff", 0x63);
  let session = candidate.session.clone();
  lock_manager().pending.push_back(candidate);
  BLOCK_FRAME.store(true, Ordering::Release);
  let (owner_tx, owner_rx) = std::sync::mpsc::channel();
  let owner_thread = std::thread::spawn(move || {
    owner_tx.send(std::thread::current().id()).unwrap();
    draw_real_frame(&egui::Context::default());
  });
  let previous = owner_rx.recv().unwrap();
  let (state, wake) = FRAME_GATE.get().unwrap();
  let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  while !state.0 {
    state = wake.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
  }
  drop(state);

  let replacement = std::thread::current().id();
  notify_render_owner_change(previous, replacement);
  let (state, wake) = FRAME_GATE.get().unwrap();
  let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  state.1 = true;
  wake.notify_all();
  drop(state);
  owner_thread.join().unwrap();
  BLOCK_FRAME.store(false, Ordering::Release);

  draw_real_frame(&egui::Context::default());
  let manager = lock_manager();
  let record = manager.plugins.get("mock.handoff").unwrap();
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert!(!record.restart_required);
  assert_eq!(record.frame_calls, 2);
  assert_eq!(record.stop_calls, 0);
  assert_eq!(record.module._handle, 0x63);
  let view = manager
    .inventory
    .get("test:mock.handoff")
    .expect("handoff inventory row");
  assert_eq!(view.state, PluginState::Loaded);
  assert!(view.resident);
  assert!(!manager.restart_notice_pending);
  drop(manager);

  let mut output = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        session.context(),
        an_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_STATUS_REVOKED
  );
  assert_eq!(
    output, 1usize as *const c_void,
    "revoked query must not write plugin output"
  );
}

#[test]
fn ordinary_plugin_survives_serialized_a_to_b_to_a_handoff_and_stop() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut candidate = mock_candidate("mock.movable", 0x65);
  candidate.module.entry = EntryAddress(mock_entry as *const () as usize);
  activate_candidate(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  assert_eq!(MOCK_FRAMES.load(Ordering::Acquire), 1);
  let owner_a = std::thread::current().id();

  let context_b = context.clone();
  let (owner_b, frames_b) = std::thread::spawn(move || {
    let replacement = std::thread::current().id();
    notify_render_owner_change(owner_a, replacement);
    draw_real_frame(&context_b);
    (replacement, MOCK_FRAMES.load(Ordering::Acquire))
  })
  .join()
  .unwrap();
  assert_eq!(frames_b, 2);

  notify_render_owner_change(owner_b, owner_a);
  draw_real_frame(&context);
  assert_eq!(MOCK_FRAMES.load(Ordering::Acquire), 3);
  assert_eq!(
    lock_manager().plugins.get("mock.movable").unwrap().lifecycle,
    Lifecycle::Active
  );

  request_disable("mock.movable");
  draw_real_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
}

#[test]
fn deferred_owner_observations_preserve_fifo_a_to_b_to_c_and_return() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  activate_candidate(mock_candidate("mock.fifo", 0x66));
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner_a = std::thread::current().id();
  let owner_b = thread_id_from_short_lived_thread();
  let owner_c = thread_id_from_short_lived_thread();

  let lane = render_lane::try_enter().expect("test must hold the render lane");
  notify_render_owner_change(owner_a, owner_b);
  notify_render_owner_change(owner_b, owner_c);
  drop(lane);

  assert_eq!(render_lane::peek(), Some((owner_a, owner_b)));
  assert!(catalog::apply_pending_render_owner_changes());
  assert_eq!(lock_manager().render_owner, Some(owner_c));
  assert!(render_lane::peek().is_none());

  notify_render_owner_change(owner_c, owner_a);
  assert_eq!(lock_manager().render_owner, Some(owner_a));
  draw_real_frame(&context);
  assert_eq!(lock_manager().plugins["mock.fifo"].frame_calls, 2);
}

#[test]
fn render_entry_admits_reachable_fifo_destination_without_intermediate_owner() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner_a = std::thread::current().id();
  let candidate = mock_candidate("mock.fifo.render-entry", 0x68);
  lock_manager().pending.push_back(candidate);

  let (ready_tx, ready_rx) = std::sync::mpsc::channel();
  let (go_tx, go_rx) = std::sync::mpsc::channel();
  let context_c = context.clone();
  let owner_thread = std::thread::spawn(move || {
    let owner_c = std::thread::current().id();
    ready_tx.send(owner_c).unwrap();
    go_rx.recv().unwrap();
    draw_real_frame(&context_c);
  });
  let owner_c = ready_rx.recv().unwrap();
  let owner_b = thread_id_from_short_lived_thread();

  let lane = render_lane::try_enter().expect("test must hold the render lane");
  notify_render_owner_change(owner_a, owner_b);
  notify_render_owner_change(owner_b, owner_c);
  drop(lane);
  go_tx.send(()).unwrap();
  owner_thread.join().unwrap();

  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);
  let manager = lock_manager();
  let record = manager
    .plugins
    .get("mock.fifo.render-entry")
    .expect("reachable FIFO candidate admitted by real render entry");
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert_eq!(record.frame_calls, 1);
  assert_eq!(manager.render_owner, Some(owner_c));
  assert!(render_lane::peek().is_none());
}

#[test]
fn stale_pending_owner_observation_cannot_admit_or_replace_the_committed_owner() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  activate_candidate(mock_candidate("mock.stale-owner", 0x67));
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner = std::thread::current().id();
  let stale_previous = thread_id_from_short_lived_thread();
  let replacement = thread_id_from_short_lived_thread();

  let lane = render_lane::try_enter().expect("test must hold the render lane");
  notify_render_owner_change(stale_previous, replacement);
  drop(lane);
  draw_real_frame(&context);

  let manager = lock_manager();
  assert_eq!(manager.render_owner, Some(owner));
  assert!(manager.handoff_fence.is_none());
  assert_eq!(manager.plugins["mock.stale-owner"].frame_calls, 2);
}

#[test]
fn same_render_owner_notification_preserves_dispatch() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  activate_candidate(mock_candidate("mock.same-owner", 0x64));
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner = std::thread::current().id();
  notify_render_owner_change(owner, owner);
  draw_real_frame(&context);
  let manager = lock_manager();
  let record = manager.plugins.get("mock.same-owner").unwrap();
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert_eq!(record.frame_calls, 2);
  assert!(!manager.restart_notice_pending);
}
