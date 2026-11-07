use super::*;

unsafe extern "C" fn mock_stop_failure(_context: *mut c_void, _reason: u32) -> AnStatus {
  MOCK_STOPS.fetch_add(1, Ordering::Relaxed);
  AN_STATUS_FAULT
}

unsafe extern "C" fn mock_entry_stop_failure(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      (*output.cast::<andromeda_abi::AnPluginV1>()).stop = Some(mock_stop_failure);
    }
  }
  status
}

#[test]
fn cooperative_disable_can_enable_with_a_fresh_session_and_resident_module() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let candidate = mock_candidate("mock.reenable", 0x91);
  let first_session = candidate.session.clone();
  lock_manager().activation_sources.insert(
    candidate.manifest.id.clone(),
    ActivationSource {
      manifest: candidate.manifest.clone(),
      manifest_path: PathBuf::from("mock.reenable.json"),
      binary_path: PathBuf::from("mock.reenable.dll"),
      managed: false
    }
  );
  lock_manager().pending.push_back(candidate);

  let context = egui::Context::default();
  draw_real_frame(&context);
  let first_session_id = lock_manager().plugins["mock.reenable"].session.id;
  assert_eq!(first_session_id, first_session.id);
  request_disable("mock.reenable");
  draw_real_frame(&context);
  assert_eq!(lock_manager().plugins["mock.reenable"].lifecycle, Lifecycle::Disabled);
  assert!(first_session.is_revoked());
  assert!(
    first_session.session_quiescent(),
    "old revoked session must quiesce before reenable"
  );
  assert!(can_enable("mock.reenable"));

  request_enable("mock.reenable");
  draw_real_frame(&context);
  let record = &lock_manager().plugins["mock.reenable"];
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert_ne!(
    record.session.id, first_session_id,
    "enable must allocate a fresh session"
  );
  assert_eq!(record.module._handle, 0x91, "enable must retain the resident module");
}

#[test]
fn stop_failure_is_not_enable_eligible() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut candidate = mock_candidate("mock.stop-failure", 0x93);
  candidate.module.entry = EntryAddress(mock_entry_stop_failure as usize);
  let first_session = candidate.session.clone();
  lock_manager().activation_sources.insert(
    candidate.manifest.id.clone(),
    ActivationSource {
      manifest: candidate.manifest.clone(),
      manifest_path: PathBuf::from("mock.stop-failure.json"),
      binary_path: PathBuf::from("mock.stop-failure.dll"),
      managed: false
    }
  );
  lock_manager().pending.push_back(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  request_disable("mock.stop-failure");
  draw_real_frame(&context);
  {
    let manager = lock_manager();
    let record = &manager.plugins["mock.stop-failure"];
    assert_eq!(record.lifecycle, Lifecycle::Disabled);
    assert!(record.restart_required, "failed stop requires restart");
    assert_eq!(record.session.id, first_session.id);
  }
  assert!(!can_enable("mock.stop-failure"));
  request_enable("mock.stop-failure");
  assert!(lock_manager().enable_requests.is_empty());
  draw_real_frame(&context);
  assert_eq!(
    lock_manager().plugins["mock.stop-failure"].lifecycle,
    Lifecycle::Disabled
  );
}

#[test]
fn enable_ignores_quarantined_records_and_stale_requests() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut candidate = mock_candidate("mock.no-reenable", 0x92);
  candidate.module.entry = EntryAddress(mock_entry_start_failure as usize);
  lock_manager().pending.push_back(candidate);
  let context = egui::Context::default();
  draw_real_frame(&context);
  assert_eq!(
    lock_manager().plugins["mock.no-reenable"].lifecycle,
    Lifecycle::Quarantined
  );
  assert!(!can_enable("mock.no-reenable"));
  request_enable("mock.no-reenable");
  assert!(
    lock_manager().enable_requests.is_empty(),
    "stale UI request must not be retained"
  );
  draw_real_frame(&context);
  assert_eq!(
    lock_manager().plugins["mock.no-reenable"].lifecycle,
    Lifecycle::Quarantined
  );
}
