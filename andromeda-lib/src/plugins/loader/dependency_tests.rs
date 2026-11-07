use super::super::discovery::{discover_manifests, preflight_manifests, resolve_binary, PreparedManifest};
use super::*;
use crate::plugins::packages::{ActiveEntry, ActiveMap, InstallReceipt};
use semver::{Version, VersionReq};
use std::{
  collections::BTreeMap,
  fs,
  path::{Path, PathBuf},
  sync::atomic::AtomicU64
};

static DEPENDENCY_ORDER: AtomicU64 = AtomicU64::new(0);
static DEPENDENCY_ENTRY_ORDER: AtomicU64 = AtomicU64::new(0);
static DEPENDENT_ENTRY_ORDER: AtomicU64 = AtomicU64::new(0);
static DEPENDENCY_START_ORDER: AtomicU64 = AtomicU64::new(0);
static DEPENDENT_START_ORDER: AtomicU64 = AtomicU64::new(0);
static DEPENDENT_ENTRY_SAW_ACTIVE: AtomicBool = AtomicBool::new(false);
static DEPENDENT_START_SAW_ACTIVE: AtomicBool = AtomicBool::new(false);
static DEPENDENCY_STARTS: AtomicU64 = AtomicU64::new(0);
static DEPENDENT_STARTS: AtomicU64 = AtomicU64::new(0);
static DEPENDENT_FRAMES: AtomicU64 = AtomicU64::new(0);
static TRANSITIVE_ROOT_FRAMES: AtomicU64 = AtomicU64::new(0);
static TRANSITIVE_MIDDLE_FRAMES: AtomicU64 = AtomicU64::new(0);
static TRANSITIVE_LEAF_FRAMES: AtomicU64 = AtomicU64::new(0);
static UI_DEPENDENCY_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static UI_DEPENDENT_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static UI_DEPENDENT_FRAMES: AtomicU64 = AtomicU64::new(0);
static LIFECYCLE_DEPENDENCY_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static LIFECYCLE_DEPENDENT_CALLBACKS: AtomicU64 = AtomicU64::new(0);

fn reset_dependency_counters() {
  for counter in [
    &DEPENDENCY_ORDER,
    &DEPENDENCY_ENTRY_ORDER,
    &DEPENDENT_ENTRY_ORDER,
    &DEPENDENCY_START_ORDER,
    &DEPENDENT_START_ORDER,
    &DEPENDENCY_STARTS,
    &DEPENDENT_STARTS,
    &DEPENDENT_FRAMES,
    &TRANSITIVE_ROOT_FRAMES,
    &TRANSITIVE_MIDDLE_FRAMES,
    &TRANSITIVE_LEAF_FRAMES,
    &UI_DEPENDENCY_CALLBACKS,
    &UI_DEPENDENT_CALLBACKS,
    &UI_DEPENDENT_FRAMES,
    &LIFECYCLE_DEPENDENCY_CALLBACKS,
    &LIFECYCLE_DEPENDENT_CALLBACKS
  ] {
    counter.store(0, Ordering::SeqCst);
  }
  DEPENDENT_ENTRY_SAW_ACTIVE.store(false, Ordering::SeqCst);
  DEPENDENT_START_SAW_ACTIVE.store(false, Ordering::SeqCst);
}

fn dependency_is_active() -> bool {
  lock_manager()
    .plugins
    .get("z.dependency")
    .is_some_and(|record| record.lifecycle == Lifecycle::Active)
}

unsafe extern "C" fn dependency_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  DEPENDENCY_STARTS.fetch_add(1, Ordering::SeqCst);
  DEPENDENCY_START_ORDER.store(DEPENDENCY_ORDER.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
  unsafe { mock_start(context, host) }
}

unsafe extern "C" fn dependent_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  DEPENDENT_STARTS.fetch_add(1, Ordering::SeqCst);
  DEPENDENT_START_ORDER.store(DEPENDENCY_ORDER.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
  DEPENDENT_START_SAW_ACTIVE.store(dependency_is_active(), Ordering::SeqCst);
  unsafe { mock_start(context, host) }
}

unsafe extern "C" fn dependency_start_failure(_context: *mut c_void, _host: *const AnHostV1) -> AnStatus {
  DEPENDENCY_STARTS.fetch_add(1, Ordering::SeqCst);
  andromeda_abi::AN_STATUS_FAULT
}

unsafe extern "C" fn dependent_frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  DEPENDENT_FRAMES.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe extern "C" fn dependency_entry(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  DEPENDENCY_ENTRY_ORDER.store(DEPENDENCY_ORDER.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe { (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(dependency_start) };
  }
  status
}

unsafe extern "C" fn dependency_entry_failure(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe { (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(dependency_start_failure) };
  }
  status
}

unsafe extern "C" fn dependency_entry_self_disable(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { dependency_entry(major, host, output, capacity) };
  request_disable("z.dependency");
  status
}

unsafe extern "C" fn dependency_start_self_disable(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let status = unsafe { dependency_start(context, host) };
  request_disable("z.dependency");
  status
}

unsafe extern "C" fn dependency_entry_with_self_disabling_start(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { dependency_entry(major, host, output, capacity) };
  if status == AN_OK {
    unsafe { (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(dependency_start_self_disable) };
  }
  status
}

unsafe extern "C" fn dependent_entry(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  DEPENDENT_ENTRY_ORDER.store(DEPENDENCY_ORDER.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
  DEPENDENT_ENTRY_SAW_ACTIVE.store(dependency_is_active(), Ordering::SeqCst);
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      let descriptor = &mut *output.cast::<andromeda_abi::AnPluginV1>();
      descriptor.start = Some(dependent_start);
      descriptor.frame = Some(dependent_frame);
    }
  }
  status
}

fn versioned_candidate(id: &str, version: &str) -> LoadedCandidate {
  let mut candidate = mock_candidate(id, 0x90);
  let version = Version::parse(version).unwrap();
  candidate.manifest.version = Some(version.clone());
  candidate.version = Some(version);
  candidate
}

fn dependent_candidate() -> LoadedCandidate {
  let mut candidate = versioned_candidate("a.dependent", "1.0.0");
  let requirement = VersionReq::parse("^1.0").unwrap();
  candidate
    .manifest
    .dependencies
    .insert("z.dependency".to_string(), requirement.clone());
  candidate.dependencies.insert("z.dependency".to_string(), requirement);
  candidate.module.entry = EntryAddress(dependent_entry as usize);
  candidate
}

fn dependency_candidate(entry: EntryFn) -> LoadedCandidate {
  let mut candidate = versioned_candidate("z.dependency", "1.2.0");
  candidate.module.entry = EntryAddress(entry as usize);
  candidate
}

fn candidate_with_dependency(id: &str, dependency: &str, entry: EntryFn) -> LoadedCandidate {
  let mut candidate = versioned_candidate(id, "1.0.0");
  let requirement = VersionReq::parse("^1.0").unwrap();
  candidate
    .manifest
    .dependencies
    .insert(dependency.to_string(), requirement.clone());
  candidate.dependencies.insert(dependency.to_string(), requirement);
  candidate.module.entry = EntryAddress(entry as usize);
  candidate
}

unsafe extern "C" fn transitive_root_frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  TRANSITIVE_ROOT_FRAMES.fetch_add(1, Ordering::SeqCst);
  andromeda_abi::AN_STATUS_FAULT
}

unsafe extern "C" fn transitive_middle_frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  TRANSITIVE_MIDDLE_FRAMES.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe extern "C" fn transitive_leaf_frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  TRANSITIVE_LEAF_FRAMES.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe fn entry_with_frame(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32,
  frame: AnPluginFrameFn
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe { (*output.cast::<andromeda_abi::AnPluginV1>()).frame = Some(frame) };
  }
  status
}

unsafe extern "C" fn transitive_root_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  unsafe { entry_with_frame(major, host, output, capacity, transitive_root_frame) }
}

unsafe extern "C" fn transitive_middle_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  unsafe { entry_with_frame(major, host, output, capacity, transitive_middle_frame) }
}

unsafe extern "C" fn transitive_leaf_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  unsafe { entry_with_frame(major, host, output, capacity, transitive_leaf_frame) }
}

unsafe extern "C" fn dependency_ui_action(_frame: u64, _scope: u64, _user: *mut c_void) -> AnStatus {
  UI_DEPENDENCY_CALLBACKS.fetch_add(1, Ordering::SeqCst);
  request_disable("z.ui.dependency");
  AN_OK
}

unsafe extern "C" fn dependent_ui_action(_frame: u64, _scope: u64, _user: *mut c_void) -> AnStatus {
  UI_DEPENDENT_CALLBACKS.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe extern "C" fn ui_start(
  context: *mut c_void,
  host: *const AnHostV1,
  callback: andromeda_abi::ui_actions::AnUiActionFn
) -> AnStatus {
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query UI actions")(
      host.session_context,
      an_str(andromeda_abi::ui_actions::UI_ACTIONS_NAMESPACE),
      andromeda_abi::ui_actions::UI_ACTIONS_ABI_MAJOR,
      andromeda_abi::ui_actions::UI_ACTIONS_ABI_MINOR,
      size_of::<andromeda_abi::ui_actions::AnUiActionsV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK || output.is_null() {
    return status;
  }
  let actions = unsafe { &*(output as *const andromeda_abi::ui_actions::AnUiActionsV1) };
  unsafe {
    actions.register_actions.expect("register UI actions")(
      host.session_context,
      Some(callback),
      Some(callback),
      context
    )
  }
}

unsafe extern "C" fn dependency_ui_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  unsafe { ui_start(context, host, dependency_ui_action) }
}

unsafe extern "C" fn dependent_ui_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  unsafe { ui_start(context, host, dependent_ui_action) }
}

unsafe extern "C" fn ui_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32,
  start: AnPluginStartFn,
  frame: AnPluginFrameFn
) -> AnStatus {
  let status = unsafe { mock_entry(major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      let descriptor = &mut *output.cast::<andromeda_abi::AnPluginV1>();
      descriptor.start = Some(start);
      descriptor.frame = Some(frame);
    }
  }
  status
}

unsafe extern "C" fn dependency_ui_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  unsafe { ui_entry(major, host, output, capacity, dependency_ui_start, mock_frame) }
}

unsafe extern "C" fn dependent_ui_frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  UI_DEPENDENT_FRAMES.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe extern "C" fn dependent_ui_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  unsafe { ui_entry(major, host, output, capacity, dependent_ui_start, dependent_ui_frame) }
}

unsafe extern "C" fn lifecycle_dependency_callback(
  _context: *mut c_void,
  _state: *const AnLifecycleStateV1
) -> AnStatus {
  LIFECYCLE_DEPENDENCY_CALLBACKS.fetch_add(1, Ordering::SeqCst);
  request_disable("z.lifecycle.dependency");
  AN_OK
}

unsafe extern "C" fn lifecycle_dependent_callback(
  _context: *mut c_void,
  _state: *const AnLifecycleStateV1
) -> AnStatus {
  LIFECYCLE_DEPENDENT_CALLBACKS.fetch_add(1, Ordering::SeqCst);
  AN_OK
}

unsafe fn lifecycle_start_with_callback(
  context: *mut c_void,
  host: *const AnHostV1,
  callback: andromeda_abi::lifecycle::AnLifecycleCallbackFn
) -> AnStatus {
  let status = unsafe { mock_start(context, host) };
  if status != AN_OK {
    return status;
  }
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query lifecycle")(
      host.session_context,
      an_str("common.lifecycle"),
      ABI_MAJOR,
      0,
      size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK || output.is_null() {
    return status;
  }
  let lifecycle = unsafe { &*(output as *const andromeda_abi::lifecycle::AnLifecycleV1) };
  let mut subscription = AnSubscription::default();
  unsafe {
    lifecycle.subscribe.expect("subscribe lifecycle")(
      host.session_context,
      Some(callback),
      context,
      &mut subscription,
      size_of::<AnSubscription>() as u32
    )
  }
}

unsafe extern "C" fn lifecycle_dependency_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  unsafe { lifecycle_start_with_callback(context, host, lifecycle_dependency_callback) }
}

unsafe extern "C" fn lifecycle_dependent_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  unsafe { lifecycle_start_with_callback(context, host, lifecycle_dependent_callback) }
}

fn lifecycle_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32,
  start: AnPluginStartFn
) -> AnStatus {
  let status = unsafe { mock_entry(major, host, output, capacity) };
  if status == AN_OK {
    unsafe { (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(start) };
  }
  status
}

unsafe extern "C" fn lifecycle_dependency_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  lifecycle_entry(major, host, output, capacity, lifecycle_dependency_start)
}

unsafe extern "C" fn lifecycle_dependent_entry(
  major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  lifecycle_entry(major, host, output, capacity, lifecycle_dependent_start)
}

fn require_lifecycle(candidate: &mut LoadedCandidate) {
  candidate.manifest.required_interfaces.push(RequiredInterface {
    name: "common.lifecycle".to_string(),
    major: andromeda_abi::lifecycle::LIFECYCLE_ABI_MAJOR,
    min_minor: 0,
    min_size: size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32
  });
}

fn manifest(id: &str, version: Option<&str>, dependencies: &[(&str, &str)]) -> PluginManifest {
  PluginManifest {
    id: id.to_string(),
    binary: PathBuf::from("plugin.dll"),
    abi_major: ABI_MAJOR,
    name: None,
    description: None,
    logo: None,
    required_interfaces: Vec::new(),
    games: None,
    fingerprint: None,
    version: version.map(|value| Version::parse(value).unwrap()),
    hot_update: false,
    dependencies: dependencies
      .iter()
      .map(|(id, requirement)| (id.to_string(), VersionReq::parse(requirement).unwrap()))
      .collect::<BTreeMap<_, _>>()
  }
}

fn prepared(manifest: PluginManifest, name: &str) -> PreparedManifest {
  PreparedManifest {
    path: PathBuf::from(format!("{name}.json")),
    root: PathBuf::from("."),
    managed: false,
    repository_url: None,
    manifest
  }
}

#[test]
fn preflight_accepts_matching_versions_and_rejects_legacy_without_one() {
  let graph = vec![
    prepared(manifest("dependent", None, &[("dependency", "^1.0")]), "dependent"),
    prepared(manifest("dependency", Some("1.2.0"), &[]), "dependency"),
  ];
  assert!(preflight_manifests(&graph).blocked_paths.is_empty());

  let legacy = vec![
    prepared(manifest("dependent", None, &[("legacy", "^1.0")]), "dependent"),
    prepared(manifest("legacy", None, &[]), "legacy"),
  ];
  let blocked = preflight_manifests(&legacy).blocked_paths;
  assert!(blocked[&PathBuf::from("dependent.json")].contains("does not satisfy"));
}

#[test]
fn preflight_reports_missing_incompatible_and_cyclic_graphs() {
  let missing = vec![prepared(manifest("root", Some("1.0.0"), &[("absent", "^1")]), "root")];
  assert!(preflight_manifests(&missing).blocked_paths[&PathBuf::from("root.json")].contains("missing dependency"));

  let mismatch = vec![
    prepared(manifest("root", Some("1.0.0"), &[("dep", "^2")]), "root"),
    prepared(manifest("dep", Some("1.0.0"), &[]), "dep"),
  ];
  assert!(preflight_manifests(&mismatch).blocked_paths[&PathBuf::from("root.json")].contains("does not satisfy"));

  let cycle = vec![
    prepared(manifest("a", Some("1.0.0"), &[("b", "^1")]), "a"),
    prepared(manifest("b", Some("1.0.0"), &[("a", "^1")]), "b"),
  ];
  let blocked = preflight_manifests(&cycle).blocked_paths;
  assert!(blocked[&PathBuf::from("a.json")].contains("cycle"));
  assert!(blocked[&PathBuf::from("b.json")].contains("cycle"));
}

#[test]
fn dependency_startup_is_dependency_first_even_when_ids_sort_the_other_way() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry);
  let dependent = dependent_candidate();
  lock_manager().pending.extend([dependent, dependency]);

  draw_real_frame(&egui::Context::default());

  assert!(DEPENDENCY_ENTRY_ORDER.load(Ordering::SeqCst) < DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst));
  assert!(DEPENDENCY_START_ORDER.load(Ordering::SeqCst) < DEPENDENT_START_ORDER.load(Ordering::SeqCst));
  assert!(
    DEPENDENT_ENTRY_SAW_ACTIVE.load(Ordering::SeqCst),
    "dependent entry requires Active dependency"
  );
  assert!(
    DEPENDENT_START_SAW_ACTIVE.load(Ordering::SeqCst),
    "dependent start requires Active dependency"
  );
  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 1);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 1);
  assert_eq!(lock_manager().plugins["z.dependency"].lifecycle, Lifecycle::Active);
  assert_eq!(lock_manager().plugins["a.dependent"].lifecycle, Lifecycle::Active);
}

#[test]
fn dependency_startup_keeps_dependency_first_for_normal_lexical_order() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry);
  let mut dependency = dependency;
  dependency.manifest.id = "a.normal.dependency".into();
  let dependent = candidate_with_dependency("z.normal.dependent", "a.normal.dependency", dependent_entry);
  lock_manager().pending.extend([dependency, dependent]);

  draw_real_frame(&egui::Context::default());

  assert!(DEPENDENCY_ENTRY_ORDER.load(Ordering::SeqCst) < DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst));
  assert!(DEPENDENCY_START_ORDER.load(Ordering::SeqCst) < DEPENDENT_START_ORDER.load(Ordering::SeqCst));
  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 1);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 1);
}

#[test]
fn prequeued_disable_survives_unrelated_startup_without_spinning_on_future_ids() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  lock_manager().pending.extend([
    versioned_candidate("0.unrelated", "1.0.0"),
    dependent_candidate(),
    dependency_candidate(dependency_entry)
  ]);
  request_disable("z.dependency");
  request_disable("future.plugin");

  draw_real_frame(&egui::Context::default());

  assert_eq!(DEPENDENCY_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 0);
  let manager = lock_manager();
  assert_eq!(manager.plugins["0.unrelated"].lifecycle, Lifecycle::Active);
  assert_eq!(manager.plugins["z.dependency"].lifecycle, Lifecycle::Disabled);
  assert_eq!(manager.plugins["z.dependency"].stop_calls, 0);
  assert_eq!(
    manager.disable_requests.iter().map(String::as_str).collect::<Vec<_>>(),
    ["future.plugin"]
  );
}

#[test]
fn self_disable_during_entry_prevents_start_and_dependent_admission() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  lock_manager().pending.extend([
    dependent_candidate(),
    dependency_candidate(dependency_entry_self_disable)
  ]);

  draw_real_frame(&egui::Context::default());

  assert!(DEPENDENCY_ENTRY_ORDER.load(Ordering::SeqCst) > 0);
  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 0);
  let manager = lock_manager();
  let record = &manager.plugins["z.dependency"];
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.stop_calls, 0, "entry-only plugin must not receive stop");
  assert_eq!(record.frame_calls, 0);
  assert!(!manager.disable_requests.iter().any(|id| id == "z.dependency"));
}

#[test]
fn self_disable_during_start_stops_once_without_admitting_dependents_or_frames() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  lock_manager().pending.extend([
    dependent_candidate(),
    dependency_candidate(dependency_entry_with_self_disabling_start)
  ]);

  let context = egui::Context::default();
  draw_real_frame(&context);
  draw_real_frame(&context);

  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 1);
  assert_eq!(DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 0);
  let manager = lock_manager();
  let record = &manager.plugins["z.dependency"];
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.stop_calls, 1);
  assert_eq!(record.frame_calls, 0);
  assert!(!record.restart_required);
  assert!(!manager.disable_requests.iter().any(|id| id == "z.dependency"));
}

#[test]
fn failed_dependency_start_blocks_dependent_entry_and_start() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry_failure);
  let dependent = dependent_candidate();
  let dependent_session = dependent.session.clone();
  lock_manager().pending.extend([dependent, dependency]);

  draw_real_frame(&egui::Context::default());

  assert_eq!(
    DEPENDENCY_ENTRY_ORDER.load(Ordering::SeqCst),
    0,
    "failure fixture does not record entry order"
  );
  assert_eq!(DEPENDENCY_STARTS.load(Ordering::SeqCst), 1);
  assert_eq!(DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert_eq!(DEPENDENT_STARTS.load(Ordering::SeqCst), 0);
  assert!(dependent_session.is_revoked());
  let dependent_view = installed_plugins()
    .into_iter()
    .find(|view| view.id == "a.dependent")
    .unwrap();
  assert_eq!(dependent_view.state, PluginState::Failed);
  assert!(dependent_view
    .detail
    .as_deref()
    .unwrap_or_default()
    .contains("dependency z.dependency"));
}

#[test]
fn transitive_frame_failure_suppresses_every_later_dependent_callback() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let root = dependency_candidate(mock_entry);
  let mut root = root;
  root.manifest.id = "z.transitive.root".into();
  root.module.entry = EntryAddress(transitive_root_entry as usize);
  let middle = candidate_with_dependency("y.transitive.middle", "z.transitive.root", transitive_middle_entry);
  let leaf = candidate_with_dependency("a.transitive.leaf", "y.transitive.middle", transitive_leaf_entry);
  lock_manager().pending.extend([leaf, middle, root]);

  draw_real_frame(&egui::Context::default());

  assert_eq!(TRANSITIVE_ROOT_FRAMES.load(Ordering::SeqCst), 1);
  assert_eq!(TRANSITIVE_MIDDLE_FRAMES.load(Ordering::SeqCst), 0);
  assert_eq!(TRANSITIVE_LEAF_FRAMES.load(Ordering::SeqCst), 0);
  for id in ["y.transitive.middle", "a.transitive.leaf"] {
    let manager = lock_manager();
    let record = &manager.plugins[id];
    assert_eq!(
      record.lifecycle,
      Lifecycle::Disabled,
      "{id} must stay cooperatively stopped"
    );
    assert_eq!(record.stop_calls, 1, "{id} must stop exactly once");
    assert!(
      !record.restart_required,
      "{id} must not be re-quarantined by a stale frame ID"
    );
  }
  draw_real_frame(&egui::Context::default());
  assert_eq!(TRANSITIVE_MIDDLE_FRAMES.load(Ordering::SeqCst), 0);
  assert_eq!(TRANSITIVE_LEAF_FRAMES.load(Ordering::SeqCst), 0);
}

#[test]
fn queued_dependency_ui_action_disables_transitive_frame_and_ui_callbacks() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_ui_entry);
  let mut dependent = candidate_with_dependency("a.ui.dependent", "z.ui.dependency", dependent_ui_entry);
  let mut dependency = dependency;
  dependency.manifest.id = "z.ui.dependency".into();
  dependency.module.entry = EntryAddress(dependency_ui_entry as usize);
  dependent.manifest.id = "a.ui.dependent".into();
  lock_manager().pending.extend([dependent, dependency]);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let dependent_frames_before = UI_DEPENDENT_FRAMES.load(Ordering::SeqCst);
  request_open_main_ui("z.ui.dependency");
  request_open_main_ui("a.ui.dependent");

  draw_real_frame(&context);

  assert_eq!(UI_DEPENDENCY_CALLBACKS.load(Ordering::SeqCst), 1);
  assert_eq!(UI_DEPENDENT_CALLBACKS.load(Ordering::SeqCst), 0);
  assert_eq!(UI_DEPENDENT_FRAMES.load(Ordering::SeqCst), dependent_frames_before);
  assert_eq!(lock_manager().plugins["a.ui.dependent"].lifecycle, Lifecycle::Disabled);
}

#[test]
fn lifecycle_dependency_disable_closes_dependent_same_pass() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let mut dependency = dependency_candidate(lifecycle_dependency_entry);
  dependency.manifest.id = "z.lifecycle.dependency".into();
  dependency.module.entry = EntryAddress(lifecycle_dependency_entry as usize);
  require_lifecycle(&mut dependency);
  let mut dependent = candidate_with_dependency(
    "a.lifecycle.dependent",
    "z.lifecycle.dependency",
    lifecycle_dependent_entry
  );
  require_lifecycle(&mut dependent);
  lock_manager().pending.extend([dependent, dependency]);

  draw_lifecycle_frame(&egui::Context::default());

  assert_eq!(LIFECYCLE_DEPENDENCY_CALLBACKS.load(Ordering::SeqCst), 1);
  assert_eq!(LIFECYCLE_DEPENDENT_CALLBACKS.load(Ordering::SeqCst), 0);
  assert_eq!(
    lock_manager().plugins["a.lifecycle.dependent"].lifecycle,
    Lifecycle::Disabled
  );
}

#[test]
fn disabling_dependency_stops_dependent_before_its_next_frame() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry);
  let dependent = dependent_candidate();
  lock_manager().pending.extend([dependent, dependency]);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let frames_before_disable = DEPENDENT_FRAMES.load(Ordering::SeqCst);
  assert_eq!(frames_before_disable, 1);

  request_disable("z.dependency");
  draw_real_frame(&context);

  assert_eq!(DEPENDENT_FRAMES.load(Ordering::SeqCst), frames_before_disable);
  assert_eq!(lock_manager().plugins["a.dependent"].lifecycle, Lifecycle::Disabled);
  assert!(lock_manager().plugins["a.dependent"]
    .detail
    .as_deref()
    .unwrap_or_default()
    .contains("dependency z.dependency"));
}

#[test]
fn revoked_dependency_stops_dependent_before_its_next_frame() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry);
  let dependency_session = dependency.session.clone();
  let dependent = dependent_candidate();
  lock_manager().pending.extend([dependent, dependency]);
  let context = egui::Context::default();
  draw_real_frame(&context);
  let frames_before_revoke = DEPENDENT_FRAMES.load(Ordering::SeqCst);
  assert_eq!(frames_before_revoke, 1);

  dependency_session.revoke();
  draw_real_frame(&context);

  assert_eq!(DEPENDENT_FRAMES.load(Ordering::SeqCst), frames_before_revoke);
  assert_eq!(lock_manager().plugins["a.dependent"].lifecycle, Lifecycle::Disabled);
  assert!(lock_manager().plugins["a.dependent"]
    .detail
    .as_deref()
    .unwrap_or_default()
    .contains("dependency z.dependency"));
}

#[test]
fn pending_dependency_defers_dependent_without_marking_it_failed() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  reset_dependency_counters();
  let dependency = dependency_candidate(dependency_entry);
  let dependent = dependent_candidate();
  lock_manager().pending.push_back(dependency);

  activate_candidate(dependent);

  assert_eq!(DEPENDENT_ENTRY_ORDER.load(Ordering::SeqCst), 0);
  assert!(lock_manager()
    .pending
    .iter()
    .any(|candidate| candidate.manifest.id == "a.dependent"));
  assert!(!lock_manager().blocked_plugins.contains_key("a.dependent"));
  assert!(!installed_plugins()
    .into_iter()
    .any(|view| view.id == "a.dependent" && view.state.needs_attention()));
}

fn write_test_pe(path: &Path) {
  let mut bytes = vec![0u8; 0x100];
  bytes[0..2].copy_from_slice(b"MZ");
  bytes[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
  bytes[0x40..0x44].copy_from_slice(&0x0000_4550u32.to_le_bytes());
  bytes[0x44..0x46].copy_from_slice(&0x8664u16.to_le_bytes());
  bytes[0x58..0x5a].copy_from_slice(&0x20bu16.to_le_bytes());
  fs::write(path, bytes).unwrap();
}

fn managed_fixture_manifest(id: &str, version: &str) -> PluginManifest {
  let mut result = manifest(id, Some(version), &[]);
  result.binary = PathBuf::from("bin/plugin.dll");
  result.logo = Some(PathBuf::from("assets/logo.png"));
  result
}

fn write_managed_version(root: &Path, id: &str, version: &str, repository_url: &str, active: bool) {
  let version_root = root.join(id).join(version);
  fs::create_dir_all(version_root.join("bin")).unwrap();
  fs::create_dir_all(version_root.join("assets")).unwrap();
  let plugin = managed_fixture_manifest(id, version);
  fs::write(version_root.join("plugin.json"), serde_json::to_vec(&plugin).unwrap()).unwrap();
  write_test_pe(&version_root.join("bin/plugin.dll"));
  fs::write(
    version_root.join("assets/logo.png"),
    super::super::presentation::TEST_PNG
  )
  .unwrap();
  if active {
    fs::write(
      version_root.join(".installed.json"),
      serde_json::to_vec(&InstallReceipt {
        id: id.to_string(),
        version: Version::parse(version).unwrap(),
        sha256: "0".repeat(64),
        size: 1,
        download_url: "https://example.invalid/plugin.zip".into(),
        repository_url: repository_url.into()
      })
      .unwrap()
    )
    .unwrap();
  }
}

#[test]
fn managed_discovery_uses_only_active_version_and_selected_version_root() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let root = std::env::temp_dir().join(format!(
    "andromeda-loader-selection-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let id = "managed.example";
  fs::create_dir_all(&root).unwrap();
  write_managed_version(&root, id, "1.0.0", "https://example.invalid/repo.json", true);
  write_managed_version(&root, id, "2.0.0", "https://example.invalid/old.json", false);
  fs::create_dir_all(root.join(".staging").join(id).join("9.0.0").join("bin")).unwrap();
  fs::write(root.join(".staging").join(id).join("9.0.0/plugin.json"), b"staging").unwrap();
  let active = ActiveMap::new(BTreeMap::from([(
    id.to_string(),
    ActiveEntry {
      version: Version::parse("1.0.0").unwrap(),
      repository_url: "https://example.invalid/repo.json".into()
    }
  )]))
  .unwrap();
  fs::write(root.join("active.json"), serde_json::to_vec(&active).unwrap()).unwrap();

  let (inputs, blocked) = discover_manifests(&root);
  assert!(blocked.is_empty());
  let managed = inputs
    .iter()
    .find(|input| input.managed)
    .expect("selected managed manifest");
  assert_eq!(
    managed.manifest.as_ref().unwrap().version.as_ref().unwrap(),
    &Version::parse("1.0.0").unwrap()
  );
  assert_eq!(managed.root, root.join(id).join("1.0.0"));
  assert_eq!(
    managed.root.join("bin/plugin.dll").canonicalize().unwrap(),
    resolve_binary(&managed.root, &PathBuf::from("bin/plugin.dll")).unwrap()
  );
  assert_eq!(
    managed.root.join("assets/logo.png"),
    managed
      .root
      .join(managed.manifest.as_ref().unwrap().logo.as_ref().unwrap())
  );
  let logo = super::super::presentation::load_logo(&managed.root, managed.manifest.as_ref().unwrap().logo.as_deref())
    .expect("selected version directory roots nested logo");
  assert_eq!(logo.size, [2, 1]);
  assert!(!inputs
    .iter()
    .any(|input| input.path.to_string_lossy().contains("2.0.0")));
  assert!(!inputs
    .iter()
    .any(|input| input.path.to_string_lossy().contains(".staging")));
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn duplicate_legacy_and_managed_id_is_failed_closed() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let root = std::env::temp_dir().join(format!(
    "andromeda-loader-duplicate-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let id = "managed.duplicate";
  fs::create_dir_all(&root).unwrap();
  write_managed_version(&root, id, "1.0.0", "https://example.invalid/repo.json", true);
  let active = ActiveMap::new(BTreeMap::from([(
    id.to_string(),
    ActiveEntry {
      version: Version::parse("1.0.0").unwrap(),
      repository_url: "https://example.invalid/repo.json".into()
    }
  )]))
  .unwrap();
  fs::write(root.join("active.json"), serde_json::to_vec(&active).unwrap()).unwrap();
  fs::write(
    root.join("legacy.json"),
    serde_json::to_vec(&manifest(id, None, &[])).unwrap()
  )
  .unwrap();

  let (inputs, _) = discover_manifests(&root);
  let parsed = inputs
    .into_iter()
    .filter_map(|input| {
      input.manifest.ok().map(|manifest| PreparedManifest {
        path: input.path,
        root: input.root,
        managed: input.managed,
        repository_url: input.repository_url,
        manifest
      })
    })
    .collect::<Vec<_>>();
  let blocked = preflight_manifests(&parsed).blocked_paths;
  assert_eq!(blocked.len(), 2);
  assert!(blocked.values().all(|reason| reason.contains("duplicate plugin id")));
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn malformed_active_selection_blocks_legacy_before_native_load() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  NATIVE_LOAD_ATTEMPTS.store(0, Ordering::SeqCst);
  let root = std::env::temp_dir().join(format!(
    "andromeda-loader-malformed-active-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let _ = fs::remove_dir_all(&root);
  fs::create_dir_all(&root).unwrap();
  fs::write(root.join("active.json"), b"{ malformed active selection").unwrap();
  let legacy = manifest("legacy.duplicate", Some("1.0.0"), &[]);
  fs::write(root.join("legacy.json"), serde_json::to_vec(&legacy).unwrap()).unwrap();
  write_test_pe(&root.join("plugin.dll"));

  load_worker(root.clone());

  assert_eq!(NATIVE_LOAD_ATTEMPTS.load(Ordering::SeqCst), 0);
  assert!(lock_manager().pending.is_empty());
  let legacy_view = installed_plugins()
    .into_iter()
    .find(|view| view.id == "legacy.duplicate")
    .expect("blocked legacy inventory row");
  assert_eq!(legacy_view.state, PluginState::Failed);
  assert_eq!(installed_plugins().len(), 1, "discovery errors are not plugins");
  assert!(super::super::catalog::discovery_error()
    .unwrap()
    .contains("active selection JSON"));
  fs::write(root.join("active.json"), b"{}").unwrap();
  discover_manifests(&root);
  assert!(super::super::catalog::discovery_error().is_none());
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn unreadable_active_selection_blocks_legacy_before_native_load() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  NATIVE_LOAD_ATTEMPTS.store(0, Ordering::SeqCst);
  let root = std::env::temp_dir().join(format!(
    "andromeda-loader-unreadable-active-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let _ = fs::remove_dir_all(&root);
  fs::create_dir_all(root.join("active.json")).unwrap();
  let legacy = manifest("legacy.unreadable", Some("1.0.0"), &[]);
  fs::write(root.join("legacy.json"), serde_json::to_vec(&legacy).unwrap()).unwrap();
  write_test_pe(&root.join("plugin.dll"));

  load_worker(root.clone());

  assert_eq!(NATIVE_LOAD_ATTEMPTS.load(Ordering::SeqCst), 0);
  assert!(lock_manager().pending.is_empty());
  let legacy_view = installed_plugins()
    .into_iter()
    .find(|view| view.id == "legacy.unreadable")
    .expect("blocked legacy inventory row");
  assert_eq!(legacy_view.state, PluginState::Failed);
  assert_eq!(installed_plugins().len(), 1, "discovery errors are not plugins");
  assert!(super::super::catalog::discovery_error().is_some());
  fs::remove_dir_all(root).unwrap();
}

#[test]
fn absent_and_valid_empty_active_selection_keep_legacy_compatibility() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let root = std::env::temp_dir().join(format!(
    "andromeda-loader-empty-active-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  let _ = fs::remove_dir_all(&root);
  fs::create_dir_all(&root).unwrap();
  let legacy = manifest("legacy.compatible", Some("1.0.0"), &[]);
  fs::write(root.join("legacy.json"), serde_json::to_vec(&legacy).unwrap()).unwrap();

  let (absent, absent_blocked) = discover_manifests(&root);
  assert!(absent_blocked.is_empty());
  assert!(absent.iter().any(|input| !input.managed && input.manifest.is_ok()));

  let empty = ActiveMap::new(BTreeMap::new()).unwrap();
  fs::write(root.join("active.json"), serde_json::to_vec(&empty).unwrap()).unwrap();
  let (empty, empty_blocked) = discover_manifests(&root);
  assert!(empty_blocked.is_empty());
  assert!(empty.iter().any(|input| !input.managed && input.manifest.is_ok()));
  fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "read-only discovery in the installed Proton profile; no native plugin loading"]
fn proton_profile_discovers_installed_plugins_without_synthetic_entries() {
  use std::os::windows::ffi::OsStrExt;
  #[link(name = "kernel32")]
  unsafe extern "system" {
    fn GetFileAttributesW(path: *const u16) -> u32;
  }
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  NATIVE_LOAD_ATTEMPTS.store(0, Ordering::SeqCst);
  let profile = PathBuf::from(std::env::var("ANDROMEDA_PROTON_PROFILE").expect("installed steamuser alias"));
  // Use the path-based query that rejected this alias in production. Wine's
  // handle-based Rust metadata can describe its resolved target instead.
  let wide = profile.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
  let attributes = unsafe { GetFileAttributesW(wide.as_ptr()) };
  assert_ne!(attributes, u32::MAX, "profile attributes must be available");
  assert_ne!(
    attributes & 0x400,
    0,
    "profile must be a reparse point: {attributes:#x}"
  );
  let root = profile.join("AppData/Roaming/Andromeda/plugins");
  let (inputs, blocked) = discover_manifests(&root);
  assert!(blocked.is_empty(), "profile aliases must not block local plugins");
  assert!(super::super::catalog::discovery_error().is_none());
  assert!(inputs.iter().any(|input| {
    input
      .manifest
      .as_ref()
      .is_ok_and(|manifest| manifest.id == "andromeda.richpresence")
  }));
  assert!(
    installed_plugins().is_empty(),
    "discovery creates no synthetic plugin rows"
  );
  assert_eq!(NATIVE_LOAD_ATTEMPTS.load(Ordering::SeqCst), 0);
  println!("PROTON_PROFILE_DISCOVERY_BODY_DONE richpresence=discovered blocked=0 synthetic_plugins=0 native_loads=0");
}
