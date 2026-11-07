use super::*;
use andromeda_abi::ui_actions::{AnUiActionFn, AnUiActionsV1};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::{ffi::c_void, mem::size_of, ptr};

static UI_MAIN_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static UI_CONFIG_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static UI_EVENT_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static UI_MAIN_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static UI_CONFIG_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static UI_FRAME_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static UI_ACTION_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static UI_TRIGGER_DISABLE: AtomicBool = AtomicBool::new(false);
static UI_ACTION_REGISTRATION: Mutex<(Option<AnUiActionFn>, Option<AnUiActionFn>, usize)> = Mutex::new((None, None, 0));

fn reset_ui_action_state() {
  UI_MAIN_CALLBACKS.store(0, Ordering::Relaxed);
  UI_CONFIG_CALLBACKS.store(0, Ordering::Relaxed);
  UI_EVENT_SEQUENCE.store(0, Ordering::Relaxed);
  UI_MAIN_SEQUENCE.store(0, Ordering::Relaxed);
  UI_CONFIG_SEQUENCE.store(0, Ordering::Relaxed);
  UI_FRAME_SEQUENCE.store(0, Ordering::Relaxed);
  UI_ACTION_STATUS.store(AN_OK, Ordering::Relaxed);
  UI_TRIGGER_DISABLE.store(false, Ordering::Relaxed);
  *UI_ACTION_REGISTRATION
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner()) = (None, None, 0);
}

unsafe extern "C" fn mock_ui_main(_frame: u64, _scope: u64, _user: *mut c_void) -> AnStatus {
  UI_MAIN_CALLBACKS.fetch_add(1, Ordering::Relaxed);
  UI_MAIN_SEQUENCE.store(UI_EVENT_SEQUENCE.fetch_add(1, Ordering::AcqRel) + 1, Ordering::Release);
  if UI_TRIGGER_DISABLE.swap(false, Ordering::AcqRel) {
    request_disable("ui.action.target");
  }
  UI_ACTION_STATUS.load(Ordering::Acquire)
}

unsafe extern "C" fn mock_ui_config(_frame: u64, _scope: u64, _user: *mut c_void) -> AnStatus {
  UI_CONFIG_CALLBACKS.fetch_add(1, Ordering::Relaxed);
  UI_CONFIG_SEQUENCE.store(UI_EVENT_SEQUENCE.fetch_add(1, Ordering::AcqRel) + 1, Ordering::Release);
  UI_ACTION_STATUS.load(Ordering::Acquire)
}

unsafe extern "C" fn mock_ui_register(
  session: *mut c_void,
  main: Option<AnUiActionFn>,
  config: Option<AnUiActionFn>,
  user: *mut c_void
) -> AnStatus {
  if session.is_null() || user.is_null() || main.is_none() || config.is_none() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  *UI_ACTION_REGISTRATION
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner()) = (main, config, user as usize);
  AN_OK
}

static MOCK_UI_ACTIONS: AnUiActionsV1 = AnUiActionsV1 {
  header: AnHeader {
    struct_size: size_of::<AnUiActionsV1>() as u32,
    major: andromeda_abi::ui_actions::UI_ACTIONS_ABI_MAJOR,
    minor: andromeda_abi::ui_actions::UI_ACTIONS_ABI_MINOR
  },
  register_actions: Some(mock_ui_register)
};

unsafe extern "C" fn mock_start_ui_actions(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str(andromeda_abi::ui_actions::UI_ACTIONS_NAMESPACE),
      andromeda_abi::ui_actions::UI_ACTIONS_ABI_MAJOR,
      andromeda_abi::ui_actions::UI_ACTIONS_ABI_MINOR,
      size_of::<AnUiActionsV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK || output.is_null() {
    return status;
  }
  let actions = unsafe { &*(output as *const AnUiActionsV1) };
  unsafe {
    actions.register_actions.expect("register actions")(
      host.session_context,
      Some(mock_ui_main),
      Some(mock_ui_config),
      context
    )
  }
}

unsafe extern "C" fn mock_frame_ui_actions(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  MOCK_FRAMES.fetch_add(1, Ordering::Relaxed);
  UI_FRAME_SEQUENCE.store(UI_EVENT_SEQUENCE.fetch_add(1, Ordering::AcqRel) + 1, Ordering::Release);
  AN_OK
}

unsafe extern "C" fn mock_entry_ui_actions(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      let descriptor = &mut *output.cast::<andromeda_abi::AnPluginV1>();
      descriptor.start = Some(mock_start_ui_actions);
      descriptor.frame = Some(mock_frame_ui_actions);
    }
  }
  status
}

fn ui_action_candidate(id: &str, handle: usize) -> LoadedCandidate {
  let mut candidate = mock_candidate(id, handle);
  candidate.module.entry = EntryAddress(mock_entry_ui_actions as *const () as usize);
  candidate
}

#[test]
fn ui_actions_queue_coalesces_dispatches_before_frame_and_rejects_absent_target() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_ui_action_state();
  let id = "ui.action.positive";
  let candidate = ui_action_candidate(id, 0x61);
  let session = candidate.session.clone();
  activate_candidate(candidate);
  let view = installed_plugins()
    .into_iter()
    .find(|view| view.id == id)
    .expect("UI action inventory row");
  assert!(view.has_main_ui);
  assert!(view.has_config_ui);

  request_open_main_ui(id);
  request_open_main_ui(id);
  request_open_config_ui(id);
  request_open_config_ui(id);
  request_open_main_ui("ui.action.absent");
  assert_eq!(lock_manager().ui_requests.len(), 2);
  draw_real_frame(&egui::Context::default());

  assert_eq!(UI_MAIN_CALLBACKS.load(Ordering::Acquire), 1);
  assert_eq!(UI_CONFIG_CALLBACKS.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_FRAMES.load(Ordering::Acquire), 1);
  assert!(UI_MAIN_SEQUENCE.load(Ordering::Acquire) < UI_FRAME_SEQUENCE.load(Ordering::Acquire));
  assert!(UI_CONFIG_SEQUENCE.load(Ordering::Acquire) < UI_FRAME_SEQUENCE.load(Ordering::Acquire));
  assert!(lock_manager().ui_requests.is_empty());
  assert!(!session.is_revoked());
}

#[test]
fn ordinary_ui_plugin_migrates_across_render_owner_changes() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_ui_action_state();
  let id = "ui.action.movable";
  activate_candidate(ui_action_candidate(id, 0x65));
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner_a = std::thread::current().id();

  request_open_main_ui(id);
  let context_b = context.clone();
  let owner_b = std::thread::spawn(move || {
    let replacement = std::thread::current().id();
    notify_render_owner_change(owner_a, replacement);
    draw_real_frame(&context_b);
    replacement
  })
  .join()
  .unwrap();
  assert_eq!(UI_MAIN_CALLBACKS.load(Ordering::Acquire), 1);

  notify_render_owner_change(owner_b, owner_a);
  request_open_main_ui(id);
  draw_real_frame(&context);
  assert_eq!(UI_MAIN_CALLBACKS.load(Ordering::Acquire), 2);

  request_disable(id);
  draw_real_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
}

#[test]
fn ui_action_cannot_fallback_after_an_action_queues_target_disable() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_ui_action_state();
  let source = ui_action_candidate("ui.action.source", 0x62);
  let target = ui_action_candidate("ui.action.target", 0x63);
  let target_session = target.session.clone();
  activate_candidate(source);
  activate_candidate(target);
  UI_TRIGGER_DISABLE.store(true, Ordering::Release);
  request_open_main_ui("ui.action.source");
  request_open_main_ui("ui.action.target");
  draw_real_frame(&egui::Context::default());

  assert_eq!(UI_MAIN_CALLBACKS.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_FRAMES.load(Ordering::Acquire), 1);
  assert!(target_session.is_revoked());
  let manager = lock_manager();
  assert_eq!(
    manager.plugins.get("ui.action.source").unwrap().lifecycle,
    Lifecycle::Active
  );
  assert_eq!(
    manager.plugins.get("ui.action.target").unwrap().lifecycle,
    Lifecycle::Disabled
  );
  assert_eq!(manager.plugins.get("ui.action.target").unwrap().frame_calls, 0);
}

#[test]
fn ui_action_fault_quarantines_before_normal_frame() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_ui_action_state();
  let id = "ui.action.fault";
  let candidate = ui_action_candidate(id, 0x64);
  let session = candidate.session.clone();
  activate_candidate(candidate);
  UI_ACTION_STATUS.store(AN_STATUS_FAULT, Ordering::Release);
  request_open_main_ui(id);
  draw_real_frame(&egui::Context::default());

  assert_eq!(UI_MAIN_CALLBACKS.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_FRAMES.load(Ordering::Acquire), 0);
  assert!(session.is_revoked());
  assert_eq!(
    lock_manager().plugins.get(id).unwrap().lifecycle,
    Lifecycle::Quarantined
  );
}
