use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_VERSION, AnFfxivPlayerV1, AnHeader, AnHostV1, AnMemoryV1,
  AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnRuntimeV1, AnScanV1, AnStatus, AnStr, AnUiV1
};
use serde::Deserialize;
use std::{
  collections::{HashMap, HashSet, VecDeque},
  ffi::c_void,
  fs,
  mem::{MaybeUninit, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  path::{Path, PathBuf},
  ptr,
  sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, AtomicU64, Ordering}
  },
  thread,
  thread::ThreadId
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW}
  },
  core::{PCSTR, PCWSTR}
};

use crate::{
  ui::plugin_api::{TABLE, with_scope},
  util::log
};

use super::inventory::{PluginState, PluginView};

#[path = "parser.rs"]
mod parser;
use parser::parse_plugin_descriptor;

type EntryFn = unsafe extern "C" fn(u32, *const AnHeader, *mut c_void, u32) -> AnStatus;

const PE_AMD64_MACHINE: u16 = 0x8664;
const PE32_PLUS_MAGIC: u16 = 0x20b;
const MAX_HOST_STRING: u64 = 64 * 1024;

#[derive(Clone, Debug, Deserialize)]
struct RequiredInterface {
  name: String,
  major: u32,
  min_minor: u32,
  min_size: u32
}

#[derive(Clone, Debug, Deserialize)]
struct GameConstraint {
  #[serde(default)]
  fingerprint: Option<String>
}

#[derive(Clone, Debug, Deserialize)]
struct PluginManifest {
  id: String,
  binary: PathBuf,
  abi_major: u32,
  #[serde(default)]
  name: Option<String>,
  #[serde(default)]
  required_interfaces: Vec<RequiredInterface>,
  #[serde(default)]
  games: Option<Vec<GameConstraint>>,
  #[serde(default)]
  fingerprint: Option<String>
}

struct LoadedModule {
  // HMODULE is retained as an integer because the manager is moved between the
  // loader worker and render owner; it is never passed to Rust or unloaded.
  _handle: usize,
  entry: EntryAddress
}

struct ModuleLoadError {
  detail: String,
  resident: bool,
  incompatible: bool
}

#[derive(Clone, Copy)]
struct EntryAddress(usize);

// The address is an OS-resolved code pointer from a resident module. It is
// invoked only after render-owner dispatch has serialized the callback, and the
// module handle is intentionally retained until process termination.

impl EntryAddress {
  unsafe fn invoke(self, requested_major: u32, host: *const AnHeader, output: *mut c_void, capacity: u32) -> AnStatus {
    let function: EntryFn = unsafe { std::mem::transmute(self.0) };
    unsafe { function(requested_major, host, output, capacity) }
  }
}

struct LoadedCandidate {
  manifest: PluginManifest,
  module: LoadedModule,
  session: Arc<Session>,
  inventory_key: String
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lifecycle {
  Loaded,
  Negotiated,
  Active,
  Draining,
  Disabled,
  Quarantined
}

#[derive(Clone, Copy, Debug)]
struct PluginDescriptor {
  context: usize,
  start: AnPluginStartFn,
  frame: AnPluginFrameFn,
  stop: AnPluginStopFn
}

struct PluginRecord {
  id: String,
  inventory_key: String,
  module: LoadedModule,
  session: Arc<Session>,
  descriptor: Option<PluginDescriptor>,
  lifecycle: Lifecycle,
  frame_calls: u64,
  stop_calls: u32,
  restart_required: bool,
  detail: Option<String>,
  inventory_state: Option<PluginState>
}

struct Manager {
  pending: VecDeque<LoadedCandidate>,
  plugins: HashMap<String, PluginRecord>,
  inventory: HashMap<String, PluginView>,
  disable_requests: VecDeque<String>,
  render_owner: Option<ThreadId>,
  restart_notice_pending: bool
}

impl Manager {
  fn new() -> Self {
    Self {
      pending: VecDeque::new(),
      plugins: HashMap::new(),
      inventory: HashMap::new(),
      disable_requests: VecDeque::new(),
      render_owner: None,
      restart_notice_pending: false
    }
  }
}

struct Session {
  id: u64,
  revoked: AtomicBool,
  context_addr: usize,
  host_addr: usize,
  runtime_addr: usize,
  owner: Mutex<Option<ThreadId>>
}

impl Session {
  fn context(&self) -> *mut c_void {
    self.context_addr as *mut c_void
  }

  fn host(&self) -> *const AnHostV1 {
    self.host_addr as *const AnHostV1
  }

  fn runtime(&self) -> *const AnRuntimeV1 {
    self.runtime_addr as *const AnRuntimeV1
  }

  fn revoke(&self) {
    self.revoked.store(true, Ordering::Release);
    super::common_api::revoke_session(self.id);
  }

  fn is_revoked(&self) -> bool {
    self.revoked.load(Ordering::Acquire)
  }

  fn bind_owner(&self, owner: ThreadId) {
    *self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(owner);
  }

  fn owned_by(&self, owner: ThreadId) -> bool {
    *self.owner.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) == Some(owner)
  }
}

#[repr(C)]
struct SessionContext {
  _session_id: u64
}

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);
static SESSIONS: OnceLock<Mutex<HashMap<usize, Arc<Session>>>> = OnceLock::new();
static MANAGER: OnceLock<Mutex<Manager>> = OnceLock::new();
static LOADER_STARTED: OnceLock<()> = OnceLock::new();

fn sessions() -> &'static Mutex<HashMap<usize, Arc<Session>>> {
  SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn manager() -> &'static Mutex<Manager> {
  MANAGER.get_or_init(|| Mutex::new(Manager::new()))
}

fn lock_sessions() -> std::sync::MutexGuard<'static, HashMap<usize, Arc<Session>>> {
  sessions().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn lock_manager() -> std::sync::MutexGuard<'static, Manager> {
  manager().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn installed_plugins() -> Vec<PluginView> {
  let mut views = lock_manager().inventory.values().cloned().collect::<Vec<_>>();
  views.sort_by(|left, right| left.id.cmp(&right.id).then_with(|| left.name.cmp(&right.name)));
  views
}

fn add_inventory(key: String, view: PluginView) {
  lock_manager().inventory.insert(key, view);
}

fn update_inventory(key: &str, state: PluginState, detail: Option<String>, resident: Option<bool>) {
  let mut manager = lock_manager();
  if let Some(view) = manager.inventory.get_mut(key) {
    view.state = state;
    view.detail = detail;
    if let Some(resident) = resident {
      view.resident = resident;
    }
  }
}

fn update_inventory_from_record(record: &PluginRecord) {
  let state = if let Some(state) = record.inventory_state.clone() {
    state
  } else if record.restart_required {
    PluginState::RestartRequired
  } else {
    match record.lifecycle {
      Lifecycle::Active => PluginState::Loaded,
      Lifecycle::Quarantined => PluginState::Quarantined,
      Lifecycle::Disabled | Lifecycle::Draining => PluginState::Unloaded,
      Lifecycle::Loaded | Lifecycle::Negotiated => PluginState::Loading
    }
  };
  update_inventory(
    &record.inventory_key,
    state,
    record.detail.clone(),
    Some(record.module._handle != 0)
  );
}

thread_local! {
  static DISPATCHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct DispatchGuard;

impl DispatchGuard {
  fn enter() -> Option<Self> {
    DISPATCHING.with(|dispatching| if dispatching.replace(true) { None } else { Some(Self) })
  }
}

impl Drop for DispatchGuard {
  fn drop(&mut self) {
    DISPATCHING.with(|dispatching| dispatching.set(false));
  }
}

fn owns_render_thread() -> bool {
  let current = thread::current().id();
  let (accepted, owner) = {
    let mut manager = lock_manager();
    match manager.render_owner {
      Some(owner) => (owner == current, Some(owner)),
      None => {
        manager.render_owner = Some(current);
        (true, None)
      }
    }
  };
  if !accepted {
    log_message(format!(
      "render dispatch rejected on non-owner thread {current:?}; owner={owner:?}"
    ));
  }
  accepted
}

fn take_restart_notice() -> bool {
  let mut manager = lock_manager();
  let pending = manager.restart_notice_pending;
  manager.restart_notice_pending = false;
  pending
}

pub(crate) fn notify_render_owner_change(previous: ThreadId, replacement: ThreadId) {
  if previous == replacement {
    return;
  }

  let (accepted, revoked_sessions) = {
    let mut manager = lock_manager();
    if manager.render_owner != Some(previous) {
      (false, Vec::new())
    } else {
      manager.render_owner = Some(replacement);
      manager.restart_notice_pending = true;
      let mut sessions_to_revoke = Vec::new();
      let mut inventory_updates = Vec::new();
      for record in manager.plugins.values_mut() {
        if record.lifecycle == Lifecycle::Active || record.lifecycle == Lifecycle::Negotiated {
          record.lifecycle = Lifecycle::Quarantined;
          record.restart_required = true;
          record.detail = Some("render owner changed; restart required".to_string());
          inventory_updates.push((
            record.inventory_key.clone(),
            record.detail.clone(),
            record.module._handle != 0
          ));
          sessions_to_revoke.push(record.session.clone());
        }
      }
      for (key, detail, resident) in inventory_updates {
        if let Some(view) = manager.inventory.get_mut(&key) {
          view.state = PluginState::RestartRequired;
          view.detail = detail;
          view.resident = resident;
        }
      }
      let sessions = lock_sessions();
      for session in sessions.values() {
        if session.owned_by(previous) {
          sessions_to_revoke.push(session.clone());
        }
      }
      (true, sessions_to_revoke)
    }
  };

  let mut revoked_ids = std::collections::HashSet::new();
  for session in revoked_sessions {
    if revoked_ids.insert(session.id) {
      session.revoke();
    }
  }

  if !accepted {
    log_message(format!(
      "ignored render owner change from {previous:?}; current owner differs"
    ));
  }
}

fn log_message(message: impl AsRef<str>) {
  log(&format!("[plugins] {}", message.as_ref()));
}

fn create_session() -> Arc<Session> {
  let id = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
  let runtime = Box::leak(Box::new(AnRuntimeV1 {
    header: AnHeader {
      struct_size: size_of::<AnRuntimeV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_id: id,
    architecture: 0x8664,
    reserved: 0,
    game_fingerprint: AnStr::default(),
    human_version: AnStr::default()
  }));
  let context = Box::leak(Box::new(SessionContext { _session_id: id }));
  let host = Box::leak(Box::new(AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_context: context as *mut SessionContext as *mut c_void,
    log: Some(host_log),
    query_interface: Some(host_query)
  }));
  let runtime_metadata = super::game_api::runtime_metadata();
  runtime.game_fingerprint = AnStr {
    ptr: runtime_metadata.game_fingerprint_ptr as *const u8,
    len: runtime_metadata.game_fingerprint_len
  };
  runtime.human_version = AnStr {
    ptr: runtime_metadata.human_version_ptr as *const u8,
    len: runtime_metadata.human_version_len
  };
  let session = Arc::new(Session {
    id,
    revoked: AtomicBool::new(false),
    context_addr: context as *mut SessionContext as usize,
    host_addr: host as *mut AnHostV1 as usize,
    runtime_addr: runtime as *mut AnRuntimeV1 as usize,
    owner: Mutex::new(None)
  });
  lock_sessions().insert(session.context_addr, session.clone());
  session
}

fn lookup_session(context: *mut c_void) -> Option<Arc<Session>> {
  lock_sessions().get(&(context as usize)).cloned()
}

pub(super) fn checked_session_id(context: *mut c_void) -> Result<u64, AnStatus> {
  let Some(session) = lookup_session(context) else {
    return Err(AN_STATUS_REVOKED);
  };
  if session.is_revoked() {
    Err(AN_STATUS_REVOKED)
  } else {
    Ok(session.id)
  }
}

fn copy_host_string(value: AnStr) -> Result<String, AnStatus> {
  if value.ptr.is_null() {
    return if value.len == 0 {
      Ok(String::new())
    } else {
      Err(AN_STATUS_INVALID_ARGUMENT)
    };
  }
  if value.len > MAX_HOST_STRING || value.len > usize::MAX as u64 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let bytes = unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) };
  String::from_utf8(bytes.to_vec()).map_err(|_| AN_STATUS_INVALID_ARGUMENT)
}

fn compatible_table(header: &AnHeader, requested_major: u32, min_minor: u32, min_size: u32) -> bool {
  header.major == requested_major && header.minor >= min_minor && header.struct_size >= min_size
}

unsafe extern "C" fn host_log(context: *mut c_void, level: u32, message: AnStr) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe { host_log_impl(context, level, message) })).unwrap_or(AN_STATUS_FAULT)
}

unsafe fn host_log_impl(context: *mut c_void, level: u32, message: AnStr) -> AnStatus {
  let Some(session) = lookup_session(context) else {
    return AN_STATUS_REVOKED;
  };
  if session.is_revoked() {
    return AN_STATUS_REVOKED;
  }
  let Ok(message) = copy_host_string(message) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  match level {
    0 => log::error!("[plugin:{}] {}", session.id, message),
    1 => log::warn!("[plugin:{}] {}", session.id, message),
    _ => log::info!("[plugin:{}] {}", session.id, message)
  }
  AN_OK
}

unsafe extern "C" fn host_query(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe {
    host_query_impl(context, name, requested_major, min_minor, min_size, output)
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

unsafe fn host_query_impl(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *output = ptr::null() };
  let Some(session) = lookup_session(context) else {
    return AN_STATUS_REVOKED;
  };
  if session.is_revoked() {
    return AN_STATUS_REVOKED;
  }
  let Ok(name) = copy_host_string(name) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  if name == "common.runtime" {
    let runtime = unsafe { &*session.runtime() };
    if !compatible_table(&runtime.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = session.runtime().cast() };
    return AN_OK;
  }
  if name == "ui.immediate" {
    if !compatible_table(&TABLE.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = &TABLE as *const AnUiV1 as *const c_void };
    return AN_OK;
  }
  if name == "common.memory" {
    if !compatible_table(
      &super::common_api::MEMORY_TABLE.header,
      requested_major,
      min_minor,
      min_size
    ) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (&super::common_api::MEMORY_TABLE as *const AnMemoryV1).cast() };
    return AN_OK;
  }
  if name == "common.scan" {
    if !compatible_table(
      &super::common_api::SCAN_TABLE.header,
      requested_major,
      min_minor,
      min_size
    ) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (&super::common_api::SCAN_TABLE as *const AnScanV1).cast() };
    return AN_OK;
  }
  if name == "game.ffxiv.player" {
    let Some(table) = super::game_api::table() else {
      return AN_STATUS_NOT_FOUND;
    };
    if !compatible_table(&table.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (table as *const AnFfxivPlayerV1).cast() };
    return AN_OK;
  }
  AN_STATUS_NOT_FOUND
}

pub fn stage_directory(path: PathBuf) {
  if LOADER_STARTED.set(()).is_err() {
    log_message("loader worker already staged; ignoring duplicate directory request");
    return;
  }
  if let Err(error) = thread::Builder::new()
    .name("andromeda-plugin-loader".to_string())
    .spawn(move || load_worker(path))
  {
    log_message(format!("cannot start plugin loader worker: {error}"));
  }
}

pub fn request_disable(id: &str) {
  let mut manager = lock_manager();
  if !manager.disable_requests.iter().any(|requested| requested == id) {
    manager.disable_requests.push_back(id.to_string());
  }
}

pub fn draw_plugins(ctx: &egui::Context) {
  if !owns_render_thread() {
    return;
  }
  let Some(_dispatch_guard) = DispatchGuard::enter() else {
    log_message("reentrant plugin dispatch rejected");
    return;
  };
  if take_restart_notice() {
    log_message("render owner changed; resident plugin contexts quarantined, restart required");
  }
  let pending = {
    let mut manager = lock_manager();
    let mut pending = manager.pending.drain(..).collect::<Vec<_>>();
    pending.sort_by(|left, right| left.manifest.id.cmp(&right.manifest.id));
    pending
  };
  for candidate in pending {
    activate_candidate(candidate);
  }

  stop_requested_plugins();
  let active = take_active_plugins();
  for mut record in active {
    if record.session.is_revoked() {
      record.lifecycle = Lifecycle::Quarantined;
      record.restart_required = true;
      record.detail = Some("session revoked; restart required".to_string());
      insert_record(record);
      continue;
    }
    let status = with_scope(ctx, record.session.id, |frame_token, scope_token| unsafe {
      call_frame(&record, frame_token, scope_token)
    });
    record.frame_calls = record.frame_calls.saturating_add(1);
    if record.session.is_revoked() {
      record.lifecycle = Lifecycle::Quarantined;
      record.restart_required = true;
      record.detail = Some("session revoked during frame; restart required".to_string());
      insert_record(record);
    } else if status != AN_OK {
      quarantine(record, format!("frame returned status {status}"));
    } else if consume_disable_request(&record.id) {
      normal_stop(record);
    } else {
      record.lifecycle = Lifecycle::Active;
      lock_manager().plugins.insert(record.id.clone(), record);
    }
  }
}

unsafe fn call_frame(record: &PluginRecord, frame_token: u64, scope_token: u64) -> AnStatus {
  let Some(descriptor) = record.descriptor else {
    return AN_STATUS_NOT_READY;
  };
  unsafe { (descriptor.frame)(descriptor.context as *mut c_void, frame_token, scope_token) }
}

fn take_active_plugins() -> Vec<PluginRecord> {
  let mut manager = lock_manager();
  let active_ids = manager
    .plugins
    .iter()
    .filter_map(|(id, record)| (record.lifecycle == Lifecycle::Active).then_some(id.clone()))
    .collect::<Vec<_>>();
  let mut active_ids = active_ids;
  active_ids.sort();
  active_ids
    .into_iter()
    .filter_map(|id| manager.plugins.remove(&id))
    .collect()
}

fn stop_requested_plugins() {
  let requests = {
    let mut manager = lock_manager();
    manager.disable_requests.drain(..).collect::<Vec<_>>()
  };
  for id in requests {
    let record = lock_manager().plugins.remove(&id);
    if let Some(record) = record {
      if record.lifecycle == Lifecycle::Active || record.lifecycle == Lifecycle::Negotiated {
        normal_stop(record);
      } else {
        record.session.revoke();
        insert_record(PluginRecord {
          lifecycle: Lifecycle::Disabled,
          ..record
        });
      }
    }
  }
}

fn consume_disable_request(id: &str) -> bool {
  let mut manager = lock_manager();
  if let Some(index) = manager.disable_requests.iter().position(|requested| requested == id) {
    manager.disable_requests.remove(index);
    true
  } else {
    false
  }
}

fn normal_stop(mut record: PluginRecord) {
  record.lifecycle = Lifecycle::Draining;
  if let Some(descriptor) = record.descriptor {
    record.stop_calls = record.stop_calls.saturating_add(1);
    let status = unsafe { (descriptor.stop)(descriptor.context as *mut c_void, 0) };
    if status != AN_OK {
      log_message(format!("plugin {} stop returned status {status}", record.id));
    }
  }
  record.session.revoke();
  record.lifecycle = Lifecycle::Disabled;
  record.detail = Some("disabled; resident module retained".to_string());
  insert_record(record);
}

fn quarantine(mut record: PluginRecord, reason: String) {
  log_message(format!("plugin {} quarantined: {reason}", record.id));
  record.session.revoke();
  record.lifecycle = Lifecycle::Quarantined;
  record.detail = Some(reason);
  insert_record(record);
}

fn insert_record(record: PluginRecord) {
  let id = record.id.clone();
  let session = record.session.clone();
  update_inventory_from_record(&record);
  let duplicate = {
    let mut manager = lock_manager();
    if manager.plugins.contains_key(&id) {
      true
    } else {
      manager.plugins.insert(id.clone(), record);
      false
    }
  };
  if duplicate {
    session.revoke();
    log_message(format!("duplicate plugin id {id} rejected"));
  }
}

fn activate_candidate(candidate: LoadedCandidate) {
  let id = candidate.manifest.id.clone();
  let inventory_key = candidate.inventory_key.clone();
  if !lock_manager().inventory.contains_key(&inventory_key) {
    let name = candidate
      .manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| id.clone());
    add_inventory(
      inventory_key.clone(),
      discovery_view(Path::new("mock.dll"), id.clone(), name, PluginState::Loading, None)
    );
  }
  let mut record = PluginRecord {
    id: id.clone(),
    inventory_key,
    module: candidate.module,
    session: candidate.session,
    descriptor: None,
    lifecycle: Lifecycle::Loaded,
    frame_calls: 0,
    stop_calls: 0,
    restart_required: false,
    detail: None,
    inventory_state: None
  };
  record.session.bind_owner(thread::current().id());
  if has_game_constraint(&candidate.manifest) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("game requirement unavailable".to_string());
    record.inventory_state = Some(PluginState::Incompatible);
    record.session.revoke();
    log_message(format!("plugin {id} inactive: no game fingerprint is available"));
    insert_record(record);
    return;
  }
  if !required_interfaces_available(&record.session, &candidate.manifest.required_interfaces) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("required interface unavailable".to_string());
    record.inventory_state = Some(PluginState::Incompatible);
    record.session.revoke();
    log_message(format!("plugin {id} inactive: required interface unavailable"));
    insert_record(record);
    return;
  }
  if consume_disable_request(&id) {
    record.lifecycle = Lifecycle::Disabled;
    record.detail = Some("disabled before activation".to_string());
    record.session.revoke();
    insert_record(record);
    return;
  }
  record.lifecycle = Lifecycle::Negotiated;
  let mut output = MaybeUninit::<andromeda_abi::AnPluginV1>::uninit();
  let status = unsafe {
    record.module.entry.invoke(
      ABI_MAJOR,
      record.session.host() as *const AnHeader,
      output.as_mut_ptr().cast(),
      size_of::<andromeda_abi::AnPluginV1>() as u32
    )
  };
  if status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, format!("entry returned status {status}"));
    return;
  }
  let descriptor = match descriptor_from_raw(output.as_ptr().cast(), size_of::<andromeda_abi::AnPluginV1>() as u32) {
    Ok(descriptor) => descriptor,
    Err(status) => {
      record.inventory_state = Some(PluginState::Failed);
      quarantine(record, format!("invalid entry descriptor status {status}"));
      return;
    }
  };
  record.descriptor = Some(descriptor);
  let status = unsafe { (descriptor.start)(descriptor.context as *mut c_void, record.session.host()) };
  if status != AN_OK {
    record.inventory_state = Some(PluginState::Failed);
    quarantine(record, format!("start returned status {status}"));
    return;
  }
  record.lifecycle = Lifecycle::Active;
  log_message(format!("plugin {id} active"));
  insert_record(record);
}

fn required_interfaces_available(session: &Arc<Session>, required: &[RequiredInterface]) -> bool {
  required.iter().all(|interface| {
    let mut output = ptr::null();
    let status = unsafe {
      host_query(
        session.context(),
        an_str(&interface.name),
        interface.major,
        interface.min_minor,
        interface.min_size,
        &mut output
      )
    };
    status == AN_OK && !output.is_null()
  })
}

fn descriptor_from_raw(raw: *const u8, available: u32) -> Result<PluginDescriptor, AnStatus> {
  let parsed = unsafe { parse_plugin_descriptor(raw, available) }?;
  Ok(PluginDescriptor {
    context: parsed.context,
    start: parsed.start,
    frame: parsed.frame,
    stop: parsed.stop
  })
}

fn has_game_constraint(manifest: &PluginManifest) -> bool {
  manifest.fingerprint.is_some() ||
    manifest
      .games
      .as_ref()
      .is_some_and(|games| !games.is_empty() || games.iter().any(|game| game.fingerprint.is_some()))
}

fn an_str(value: &str) -> AnStr {
  AnStr {
    ptr: value.as_ptr(),
    len: value.len() as u64
  }
}

fn manifest_file_id(path: &Path) -> String {
  path
    .file_name()
    .map(|value| value.to_string_lossy().into_owned())
    .filter(|value| !value.is_empty())
    .unwrap_or_else(|| "unknown-plugin".to_string())
}

fn inventory_key(path: &Path) -> String {
  format!("manifest:{}", path.to_string_lossy())
}

fn discovery_view(_path: &Path, id: String, name: String, state: PluginState, detail: Option<String>) -> PluginView {
  PluginView {
    id,
    name,
    state,
    detail,
    resident: false
  }
}

fn path_error_state(detail: &str) -> PluginState {
  if detail.contains("Windows AMD64 PE32+") {
    PluginState::Incompatible
  } else {
    PluginState::Failed
  }
}

fn load_worker(path: PathBuf) {
  let Ok(root) = path.canonicalize() else {
    log_message(format!("plugin directory does not exist: {}", path.display()));
    return;
  };
  let mut manifests = match fs::read_dir(&root) {
    Ok(entries) => entries
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .filter(|path| {
        path
          .extension()
          .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
      })
      .collect::<Vec<_>>(),
    Err(error) => {
      log_message(format!("cannot scan plugin directory {}: {error}", root.display()));
      return;
    }
  };
  manifests.sort_by(|left, right| left.to_string_lossy().cmp(&right.to_string_lossy()));
  let mut ids = HashSet::new();
  for manifest_path in manifests {
    let key = inventory_key(&manifest_path);
    let fallback_id = manifest_file_id(&manifest_path);
    let contents = match fs::read_to_string(&manifest_path) {
      Ok(contents) => contents,
      Err(error) => {
        add_inventory(
          key,
          discovery_view(
            &manifest_path,
            fallback_id.clone(),
            fallback_id,
            PluginState::Failed,
            Some(format!("cannot read manifest: {error}"))
          )
        );
        continue;
      }
    };
    let manifest = match serde_json::from_str::<PluginManifest>(&contents) {
      Ok(manifest) => manifest,
      Err(error) => {
        add_inventory(
          key,
          discovery_view(
            &manifest_path,
            fallback_id.clone(),
            fallback_id,
            PluginState::Failed,
            Some(format!("invalid manifest: {error}"))
          )
        );
        continue;
      }
    };
    let display_id = if manifest.id.is_empty() {
      fallback_id.clone()
    } else {
      manifest.id.clone()
    };
    let display_name = manifest
      .name
      .clone()
      .filter(|name| !name.is_empty())
      .unwrap_or_else(|| display_id.clone());
    if manifest.id.is_empty() {
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          display_id,
          display_name,
          PluginState::Failed,
          Some("manifest id is empty".to_string())
        )
      );
      continue;
    }
    if manifest.abi_major != ABI_MAJOR {
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          display_id,
          display_name,
          PluginState::Incompatible,
          Some(format!("unsupported ABI major: {}", manifest.abi_major))
        )
      );
      continue;
    }
    if !ids.insert(manifest.id.clone()) {
      let duplicate_id = format!("{}#duplicate-{}", manifest.id, fallback_id);
      add_inventory(
        key,
        discovery_view(
          &manifest_path,
          duplicate_id,
          display_name,
          PluginState::Incompatible,
          Some(format!("duplicate plugin id: {}", manifest.id))
        )
      );
      continue;
    }
    add_inventory(
      key.clone(),
      discovery_view(&manifest_path, display_id, display_name, PluginState::Discovered, None)
    );
    update_inventory(&key, PluginState::Loading, None, None);
    let binary = match resolve_binary(&root, &manifest.binary) {
      Ok(binary) => binary,
      Err(error) => {
        update_inventory(&key, path_error_state(&error), Some(error.clone()), Some(false));
        log_message(format!("plugin {} binary rejected: {error}", manifest.id));
        continue;
      }
    };
    let module = match unsafe { load_module(&binary) } {
      Ok(module) => module,
      Err(error) => {
        update_inventory(
          &key,
          if error.incompatible {
            PluginState::Incompatible
          } else {
            PluginState::Failed
          },
          Some(error.detail.clone()),
          Some(error.resident)
        );
        log_message(format!("plugin {} failed to load: {}", manifest.id, error.detail));
        continue;
      }
    };
    update_inventory(&key, PluginState::Loading, None, Some(true));
    let session = create_session();
    lock_manager().pending.push_back(LoadedCandidate {
      manifest,
      module,
      session,
      inventory_key: key
    });
  }
}

fn resolve_binary(root: &Path, relative: &Path) -> Result<PathBuf, String> {
  if relative.is_absolute() {
    return Err("binary path must be relative".to_string());
  }
  let candidate = root.join(relative).canonicalize().map_err(|error| error.to_string())?;
  let root_string = root.to_string_lossy().to_ascii_lowercase();
  let candidate_string = candidate.to_string_lossy().to_ascii_lowercase();
  let root_prefix = format!("{}{}", root_string, std::path::MAIN_SEPARATOR);
  if candidate_string != root_string && !candidate_string.starts_with(&root_prefix) {
    return Err("binary escapes plugin directory".to_string());
  }
  validate_pe_amd64(&candidate)?;
  Ok(candidate)
}

unsafe fn load_module(path: &Path) -> Result<LoadedModule, ModuleLoadError> {
  use std::os::windows::ffi::OsStrExt;
  let wide = path.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
  let module: HMODULE = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.map_err(|error| ModuleLoadError {
    detail: error.to_string(),
    resident: false,
    incompatible: false
  })?;
  let Some(symbol) = (unsafe { GetProcAddress(module, PCSTR(b"andromeda_plugin_entry\0".as_ptr())) }) else {
    return Err(ModuleLoadError {
      detail: "andromeda_plugin_entry export not found".to_string(),
      resident: true,
      incompatible: true
    });
  };
  Ok(LoadedModule {
    _handle: module.0 as usize,
    entry: EntryAddress(symbol as usize)
  })
}

fn validate_pe_amd64(path: &Path) -> Result<(), String> {
  let bytes = fs::read(path).map_err(|error| error.to_string())?;
  if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
    return Err("not a PE image".to_string());
  }
  let pe_offset = read_u32(&bytes, 0x3c).ok_or_else(|| "truncated DOS header".to_string())? as usize;
  if read_u32(&bytes, pe_offset).ok_or_else(|| "truncated PE header".to_string())? != 0x0000_4550 {
    return Err("invalid PE signature".to_string());
  }
  let machine = read_u16(&bytes, pe_offset + 4).ok_or_else(|| "truncated COFF header".to_string())?;
  let optional_magic = read_u16(&bytes, pe_offset + 24).ok_or_else(|| "truncated optional header".to_string())?;
  if machine != PE_AMD64_MACHINE || optional_magic != PE32_PLUS_MAGIC {
    return Err("plugin must be Windows AMD64 PE32+".to_string());
  }
  Ok(())
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
  Some(u16::from_le_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
  Some(u32::from_le_bytes([
    *bytes.get(offset)?,
    *bytes.get(offset + 1)?,
    *bytes.get(offset + 2)?,
    *bytes.get(offset + 3)?
  ]))
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::mem::offset_of;
  use std::sync::atomic::AtomicI32;
  use std::sync::{Condvar, OnceLock};

  static MOCK_STARTS: AtomicU64 = AtomicU64::new(0);
  static MOCK_FRAMES: AtomicU64 = AtomicU64::new(0);
  static MOCK_STOPS: AtomicU64 = AtomicU64::new(0);
  static MOCK_FRAME_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
  static MOCK_HOST_CALLS: AtomicU64 = AtomicU64::new(0);
  static MOCK_REENTRANT_DRAW: AtomicBool = AtomicBool::new(false);
  static BLOCK_FRAME: AtomicBool = AtomicBool::new(false);
  static TEST_LOCK: Mutex<()> = Mutex::new(());
  static FRAME_GATE: OnceLock<(Mutex<(bool, bool)>, Condvar)> = OnceLock::new();

  #[repr(C, align(8))]
  struct AlignedOutput {
    descriptor: MaybeUninit<andromeda_abi::AnPluginV1>,
    canary: [u8; 16]
  }

  fn reset_test_state() {
    let mut manager = lock_manager();
    manager.pending.clear();
    manager.plugins.clear();
    manager.inventory.clear();
    manager.disable_requests.clear();
    manager.render_owner = None;
    manager.restart_notice_pending = false;
    drop(manager);
    lock_sessions().clear();
    crate::plugins::common_api::reset_test_counters();
    // Session ids are process-lifetime identities. Do not reset this counter:
    // the common-services singleton retains revoked ids permanently.
    MOCK_STARTS.store(0, Ordering::Relaxed);
    MOCK_FRAMES.store(0, Ordering::Relaxed);
    MOCK_STOPS.store(0, Ordering::Relaxed);
    MOCK_HOST_CALLS.store(0, Ordering::Relaxed);
    MOCK_REENTRANT_DRAW.store(false, Ordering::Relaxed);
    BLOCK_FRAME.store(false, Ordering::Relaxed);
    MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
    let (state, _) = FRAME_GATE.get_or_init(|| (Mutex::new((false, false)), Condvar::new()));
    *state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = (false, false);
  }

  fn draw_real_frame(context: &egui::Context) {
    let _ = context.run(egui::RawInput::default(), |context| draw_plugins(context));
  }

  unsafe extern "C" fn mock_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
    MOCK_STARTS.fetch_add(1, Ordering::Relaxed);
    let host = unsafe { &*host };
    let message = AnStr {
      ptr: b"start".as_ptr(),
      len: 5
    };
    let log_status = host.log.map(|log| unsafe { log(host.session_context, 1, message) });
    let mut output = ptr::null();
    let query_status = host.query_interface.map(|query| unsafe {
      query(
        host.session_context,
        an_str("common.runtime"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    });
    if log_status != Some(AN_OK) || query_status != Some(AN_OK) || output.is_null() || context.is_null() {
      return AN_STATUS_FAULT;
    }
    MOCK_HOST_CALLS.fetch_add(2, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn mock_frame(context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
    MOCK_FRAMES.fetch_add(1, Ordering::Relaxed);
    let host = unsafe { &*(context as *const AnHostV1) };
    let message = AnStr {
      ptr: b"frame".as_ptr(),
      len: 5
    };
    let log_status = host.log.map(|log| unsafe { log(host.session_context, 2, message) });
    let mut output = ptr::null();
    let query_status = host.query_interface.map(|query| unsafe {
      query(
        host.session_context,
        an_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    });
    MOCK_HOST_CALLS.fetch_add(2, Ordering::Relaxed);
    if BLOCK_FRAME.load(Ordering::Acquire) {
      let (state, wake) = FRAME_GATE.get_or_init(|| (Mutex::new((false, false)), Condvar::new()));
      let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
      state.0 = true;
      wake.notify_all();
      while !state.1 {
        state = wake.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
      }
    }
    if MOCK_REENTRANT_DRAW.load(Ordering::Relaxed) {
      draw_plugins(&egui::Context::default());
    }
    if log_status != Some(AN_OK) || query_status != Some(AN_OK) || output.is_null() {
      return AN_STATUS_FAULT;
    }
    MOCK_FRAME_STATUS.load(Ordering::Relaxed)
  }

  unsafe extern "C" fn mock_stop(_context: *mut c_void, _reason: u32) -> AnStatus {
    MOCK_STOPS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn mock_entry(
    requested_major: u32,
    host: *const AnHeader,
    output: *mut c_void,
    capacity: u32
  ) -> AnStatus {
    if requested_major != ABI_MAJOR {
      return AN_STATUS_VERSION;
    }
    if output.is_null() || capacity < size_of::<andromeda_abi::AnPluginV1>() as u32 {
      return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
    }
    let raw = output.cast::<u8>();
    unsafe {
      ptr::write_unaligned(
        raw.cast::<AnHeader>(),
        AnHeader {
          struct_size: size_of::<andromeda_abi::AnPluginV1>() as u32,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        }
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, plugin_context))
          .cast::<*mut c_void>(),
        host as *mut c_void
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, start))
          .cast::<Option<AnPluginStartFn>>(),
        Some(mock_start as AnPluginStartFn)
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, frame))
          .cast::<Option<AnPluginFrameFn>>(),
        Some(mock_frame as AnPluginFrameFn)
      );
      ptr::write_unaligned(
        raw
          .add(offset_of!(andromeda_abi::AnPluginV1, stop))
          .cast::<Option<AnPluginStopFn>>(),
        Some(mock_stop as AnPluginStopFn)
      );
    }
    AN_OK
  }

  #[test]
  fn pe_probe_rejects_non_pe_and_wrong_architecture() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let path = std::env::temp_dir().join("andromeda-plugin-not-pe.bin");
    fs::write(&path, b"not a pe").unwrap();
    assert!(validate_pe_amd64(&path).is_err());
    let _ = fs::remove_file(path);
  }

  #[test]
  fn descriptor_prefix_rejects_truncated_callback_and_accepts_same_major_tail() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let mut output = AlignedOutput {
      descriptor: MaybeUninit::uninit(),
      canary: [0xA5; 16]
    };
    assert_eq!(
      unsafe {
        mock_entry(
          ABI_MAJOR,
          ptr::null(),
          output.descriptor.as_mut_ptr().cast(),
          size_of::<andromeda_abi::AnPluginV1>() as u32
        )
      },
      AN_OK
    );
    assert!(output.canary.iter().all(|byte| *byte == 0xA5));
    let raw = output.descriptor.as_mut_ptr().cast::<u8>();
    assert!(descriptor_from_raw(raw, size_of::<andromeda_abi::AnPluginV1>() as u32).is_ok());
    let short = offset_of!(andromeda_abi::AnPluginV1, stop) as u32;
    unsafe {
      ptr::write_unaligned(
        raw.cast::<AnHeader>(),
        AnHeader {
          struct_size: short,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        }
      );
    }
    assert_eq!(
      descriptor_from_raw(raw, short).unwrap_err(),
      andromeda_abi::AN_STATUS_UNSUPPORTED
    );
  }

  #[test]
  fn session_queries_revoke_and_game_requirements_fail_closed() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let session = create_session();
    let mut output = ptr::null();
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
      AN_OK
    );
    assert!(!output.is_null());
    assert!(!required_interfaces_available(
      &session,
      &[RequiredInterface {
        name: "game.ffxiv.player".to_string(),
        major: 1,
        min_minor: 0,
        min_size: size_of::<AnHeader>() as u32
      }]
    ));
    session.revoke();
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
    assert!(output.is_null());
  }

  #[test]
  fn host_strings_are_bounded_and_strict_utf8() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let session = create_session();
    let invalid = AnStr {
      ptr: [0xff].as_ptr(),
      len: 1
    };
    assert_eq!(
      unsafe { host_log(session.context(), 1, invalid) },
      AN_STATUS_INVALID_ARGUMENT
    );
    let too_large_bytes = vec![b'x'; MAX_HOST_STRING as usize + 1];
    let too_large = AnStr {
      ptr: too_large_bytes.as_ptr(),
      len: too_large_bytes.len() as u64
    };
    assert_eq!(
      unsafe { host_log(session.context(), 1, too_large) },
      AN_STATUS_INVALID_ARGUMENT
    );
    let mut output = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          invalid,
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert!(output.is_null());
  }

  #[test]
  fn inventory_retains_manifest_discovery_failures_and_game_gating() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let root = std::env::temp_dir().join(format!(
      "andromeda-inventory-{}",
      NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("00-invalid.json"), b"not json").unwrap();
    fs::write(
      root.join("10-missing.json"),
      br#"{"id":"missing.plugin","name":"Missing","binary":"missing.dll","abi_major":1}"#
    )
    .unwrap();
    fs::write(
      root.join("20-duplicate-a.json"),
      br#"{"id":"duplicate.plugin","binary":"a.dll","abi_major":1}"#
    )
    .unwrap();
    fs::write(
      root.join("21-duplicate-b.json"),
      br#"{"id":"duplicate.plugin","binary":"b.dll","abi_major":1}"#
    )
    .unwrap();
    fs::write(
      root.join("30-bad-abi.json"),
      br#"{"id":"old.plugin","binary":"old.dll","abi_major":99}"#
    )
    .unwrap();

    load_worker(root.clone());
    let views = installed_plugins();
    assert_eq!(views.len(), 5);
    assert!(views.windows(2).all(|pair| pair[0].id <= pair[1].id));
    let invalid = views.iter().find(|view| view.id == "00-invalid.json").unwrap();
    assert_eq!(invalid.state, PluginState::Failed);
    assert!(!invalid.resident);
    let missing = views.iter().find(|view| view.id == "missing.plugin").unwrap();
    assert_eq!(missing.name, "Missing");
    assert_eq!(missing.state, PluginState::Failed);
    assert!(missing.detail.is_some());
    let duplicate = views
      .iter()
      .find(|view| view.id.starts_with("duplicate.plugin#duplicate-"))
      .unwrap();
    assert_eq!(duplicate.state, PluginState::Incompatible);
    assert!(duplicate.detail.as_deref().unwrap().contains("duplicate plugin id"));
    let bad_abi = views.iter().find(|view| view.id == "old.plugin").unwrap();
    assert_eq!(bad_abi.state, PluginState::Incompatible);

    let gated_id = format!("gated.plugin.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
    let mut gated = mock_candidate(&gated_id, 0x70);
    gated.manifest.games = Some(vec![GameConstraint { fingerprint: None }]);
    activate_candidate(gated);
    let gated_view = installed_plugins()
      .into_iter()
      .find(|view| view.id == gated_id)
      .unwrap();
    assert_eq!(gated_view.state, PluginState::Incompatible);
    assert_eq!(gated_view.detail.as_deref(), Some("game requirement unavailable"));
    assert!(!gated_view.state.is_loaded());
    assert!(gated_view.resident);

    fs::remove_dir_all(root).unwrap();
  }

  #[test]
  fn active_frame_and_cooperative_disable_keep_module_and_stop_once() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    MOCK_STARTS.store(0, Ordering::Relaxed);
    MOCK_FRAMES.store(0, Ordering::Relaxed);
    MOCK_STOPS.store(0, Ordering::Relaxed);
    MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
    let id = format!("mock.lifecycle.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
    let session = create_session();
    activate_candidate(LoadedCandidate {
      manifest: PluginManifest {
        id: id.clone(),
        binary: PathBuf::from("mock.dll"),
        abi_major: ABI_MAJOR,
        name: None,
        required_interfaces: vec![RequiredInterface {
          name: "ui.immediate".to_string(),
          major: ABI_MAJOR,
          min_minor: 0,
          min_size: size_of::<AnHeader>() as u32
        }],
        games: None,
        fingerprint: None
      },
      module: LoadedModule {
        _handle: 0x55,
        entry: EntryAddress(mock_entry as usize)
      },
      session: session.clone(),
      inventory_key: format!("test:{id}")
    });
    assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);
    let context = egui::Context::default();
    draw_real_frame(&context);
    assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
    assert_eq!(MOCK_HOST_CALLS.load(Ordering::Relaxed), 4);
    let view = installed_plugins()
      .into_iter()
      .find(|view| view.id == id)
      .expect("active inventory row");
    assert_eq!(view.state, PluginState::Loaded);
    assert!(view.state.is_loaded());
    assert!(view.resident);
    request_disable(&id);
    draw_real_frame(&context);
    assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 1);
    assert!(session.is_revoked());
    let message = AnStr {
      ptr: b"after-stop".as_ptr(),
      len: 10
    };
    assert_eq!(unsafe { host_log(session.context(), 1, message) }, AN_STATUS_REVOKED);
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
    assert!(output.is_null());
    let manager = lock_manager();
    let record = manager.plugins.get(&id).expect("disabled record retained");
    assert_eq!(record.lifecycle, Lifecycle::Disabled);
    assert_eq!(record.module._handle, 0x55);
    let view = manager
      .inventory
      .get(&format!("test:{id}"))
      .expect("disabled inventory row");
    assert_eq!(view.state, PluginState::Unloaded);
    assert!(view.resident);
  }

  #[test]
  fn frame_failure_quarantines_without_stop() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    MOCK_STARTS.store(0, Ordering::Relaxed);
    MOCK_FRAMES.store(0, Ordering::Relaxed);
    MOCK_STOPS.store(0, Ordering::Relaxed);
    MOCK_FRAME_STATUS.store(AN_STATUS_FAULT, Ordering::Relaxed);
    let id = format!("mock.quarantine.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
    let session = create_session();
    activate_candidate(LoadedCandidate {
      manifest: PluginManifest {
        id: id.clone(),
        binary: PathBuf::from("mock.dll"),
        abi_major: ABI_MAJOR,
        name: None,
        required_interfaces: Vec::new(),
        games: None,
        fingerprint: None
      },
      module: LoadedModule {
        _handle: 0x56,
        entry: EntryAddress(mock_entry as usize)
      },
      session: session.clone(),
      inventory_key: format!("test:{id}")
    });
    draw_real_frame(&egui::Context::default());
    assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
    assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 0);
    assert!(session.is_revoked());
    let manager = lock_manager();
    assert_eq!(manager.plugins.get(&id).unwrap().lifecycle, Lifecycle::Quarantined);
    MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
  }

  fn mock_candidate(id: &str, handle: usize) -> LoadedCandidate {
    LoadedCandidate {
      manifest: PluginManifest {
        id: id.to_string(),
        binary: PathBuf::from("mock.dll"),
        abi_major: ABI_MAJOR,
        name: None,
        required_interfaces: Vec::new(),
        games: None,
        fingerprint: None
      },
      module: LoadedModule {
        _handle: handle,
        entry: EntryAddress(mock_entry as *const () as usize)
      },
      session: create_session(),
      inventory_key: format!("test:{id}")
    }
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
  fn reentrant_draw_is_rejected_while_dispatching() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    activate_candidate(mock_candidate("mock.reentrant", 0x62));
    MOCK_REENTRANT_DRAW.store(true, Ordering::Relaxed);
    draw_real_frame(&egui::Context::default());
    assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
    assert_eq!(
      lock_manager().plugins.get("mock.reentrant").unwrap().lifecycle,
      Lifecycle::Active
    );
  }

  #[test]
  fn render_owner_handoff_quarantines_checked_out_plugin_without_cleanup() {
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
    assert_eq!(record.lifecycle, Lifecycle::Quarantined);
    assert!(record.restart_required);
    assert_eq!(record.frame_calls, 1);
    assert_eq!(record.stop_calls, 0);
    assert_eq!(record.module._handle, 0x63);
    let view = manager
      .inventory
      .get("test:mock.handoff")
      .expect("handoff inventory row");
    assert_eq!(view.state, PluginState::RestartRequired);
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
    assert!(output.is_null());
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

  #[cfg(windows)]
  #[test]
  fn common_tables_operate_on_real_process_memory_and_module_image() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let session = create_session();
    let mut memory_ptr = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut memory_ptr
        )
      },
      AN_OK
    );
    let memory = unsafe { &*(memory_ptr as *const AnMemoryV1) };
    let mut short_memory = andromeda_abi::AnMemoryRegionV1 {
      header: AnHeader {
        struct_size: 0xA5A5_A5A5,
        major: 0xA5A5_A5A5,
        minor: 0xA5A5_A5A5
      },
      base: 0xA5A5_A5A5_A5A5_A5A5,
      size: 0xA5A5_A5A5_A5A5_A5A5,
      protection: 0xA5A5_A5A5,
      state: 0xA5A5_A5A5,
      kind: 0xA5A5_A5A5,
      reserved: 0xA5A5_A5A5
    };
    let short_memory_before = short_memory;
    assert_eq!(
      unsafe {
        (memory.query.unwrap())(
          session.context(),
          1,
          &mut short_memory,
          (size_of::<andromeda_abi::AnMemoryRegionV1>() - 1) as u32
        )
      },
      andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(short_memory.header.struct_size, short_memory_before.header.struct_size);
    assert_eq!(short_memory.header.major, short_memory_before.header.major);
    assert_eq!(short_memory.header.minor, short_memory_before.header.minor);
    assert_eq!(short_memory.base, short_memory_before.base);
    assert_eq!(short_memory.size, short_memory_before.size);
    assert_eq!(short_memory.protection, short_memory_before.protection);
    assert_eq!(short_memory.state, short_memory_before.state);
    assert_eq!(short_memory.kind, short_memory_before.kind);
    assert_eq!(short_memory.reserved, short_memory_before.reserved);
    let mut incompatible = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          (size_of::<AnMemoryV1>() + 1) as u32,
          &mut incompatible
        )
      },
      AN_STATUS_VERSION
    );
    assert!(incompatible.is_null());
    let mut target = [1u8; 8];
    let address = target.as_mut_ptr() as u64;
    let mut region = MaybeUninit::<andromeda_abi::AnMemoryRegionV1>::uninit();
    assert_eq!(
      unsafe {
        (memory.query.unwrap())(
          session.context(),
          address,
          region.as_mut_ptr(),
          size_of::<andromeda_abi::AnMemoryRegionV1>() as u32
        )
      },
      AN_OK
    );
    let mut read_back = [0u8; 4];
    let mut transferred = 0u64;
    assert_eq!(
      unsafe {
        (memory.read.unwrap())(
          session.context(),
          address,
          read_back.as_mut_ptr(),
          read_back.len() as u64,
          &mut transferred
        )
      },
      AN_OK
    );
    assert_eq!(transferred, 4);
    assert_eq!(read_back, [1; 4]);
    assert_eq!(
      unsafe { (memory.write.unwrap())(session.context(), address, [9u8, 8].as_ptr(), 2, &mut transferred) },
      AN_OK
    );
    assert_eq!(transferred, 2);
    assert_eq!(&target[..2], &[9, 8]);

    let mut scan_ptr = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.scan"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut scan_ptr
        )
      },
      AN_OK
    );
    let scan = unsafe { &*(scan_ptr as *const AnScanV1) };
    let mut module = MaybeUninit::<andromeda_abi::AnModuleV1>::uninit();
    assert_eq!(
      unsafe {
        (scan.module_open.unwrap())(
          session.context(),
          AnStr::default(),
          module.as_mut_ptr(),
          size_of::<andromeda_abi::AnModuleV1>() as u32
        )
      },
      AN_OK
    );
    let mut short_module = andromeda_abi::AnModuleV1 {
      header: AnHeader {
        struct_size: 0xA5A5_A5A5,
        major: 0xA5A5_A5A5,
        minor: 0xA5A5_A5A5
      },
      handle: 0xA5A5_A5A5_A5A5_A5A5,
      generation: 0xA5A5_A5A5_A5A5_A5A5,
      base: 0xA5A5_A5A5_A5A5_A5A5,
      size: 0xA5A5_A5A5_A5A5_A5A5,
      timestamp: 0xA5A5_A5A5,
      machine: 0xA5A5_A5A5,
      sha256: [0xA5; 32]
    };
    let short_module_before = short_module;
    assert_eq!(
      unsafe {
        (scan.module_open.unwrap())(
          session.context(),
          AnStr::default(),
          &mut short_module,
          (size_of::<andromeda_abi::AnModuleV1>() - 1) as u32
        )
      },
      andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(short_module.header.struct_size, short_module_before.header.struct_size);
    assert_eq!(short_module.header.major, short_module_before.header.major);
    assert_eq!(short_module.header.minor, short_module_before.header.minor);
    assert_eq!(short_module.handle, short_module_before.handle);
    assert_eq!(short_module.generation, short_module_before.generation);
    assert_eq!(short_module.base, short_module_before.base);
    assert_eq!(short_module.size, short_module_before.size);
    assert_eq!(short_module.timestamp, short_module_before.timestamp);
    assert_eq!(short_module.machine, short_module_before.machine);
    assert_eq!(short_module.sha256, short_module_before.sha256);
    let module_raw = module.as_ptr().cast::<u8>();
    let handle = unsafe {
      ptr::read_unaligned(
        module_raw
          .add(offset_of!(andromeda_abi::AnModuleV1, handle))
          .cast::<u64>()
      )
    };
    let generation = unsafe {
      ptr::read_unaligned(
        module_raw
          .add(offset_of!(andromeda_abi::AnModuleV1, generation))
          .cast::<u64>()
      )
    };
    let pattern = [b'M', b'Z'];
    let mask = [1u8, 1u8];
    let mut results = [0u64; 1];
    let mut count = 0u32;
    assert_eq!(
      unsafe {
        (scan.scan.unwrap())(
          session.context(),
          handle,
          generation,
          0,
          4096,
          pattern.as_ptr(),
          mask.as_ptr(),
          2,
          1,
          results.as_mut_ptr(),
          1,
          &mut count
        )
      },
      AN_OK
    );
    assert_eq!(count, 1);
    let mut count_error_results = [0xA5A5_A5A5_A5A5_A5A5_u64; 2];
    let count_error_before = count_error_results;
    let mut observed = 0u32;
    let count_status = unsafe {
      (scan.scan.unwrap())(
        session.context(),
        handle,
        generation,
        0,
        4096,
        pattern.as_ptr(),
        mask.as_ptr(),
        2,
        2,
        count_error_results.as_mut_ptr(),
        count_error_results.len() as u32,
        &mut observed
      )
    };
    assert_eq!(count_status, andromeda_abi::AN_STATUS_NOT_FOUND);
    assert_eq!(observed, 1);
    assert_eq!(count_error_results, count_error_before);
    assert_eq!(
      unsafe { (scan.module_close.unwrap())(session.context(), handle, generation) },
      AN_OK
    );
    assert_eq!(
      unsafe { (scan.module_close.unwrap())(session.context(), handle, generation) },
      AN_STATUS_STALE
    );
    session.revoke();
    assert_eq!(
      unsafe { (memory.read.unwrap())(session.context(), address, read_back.as_mut_ptr(), 1, &mut transferred) },
      AN_STATUS_REVOKED
    );
  }

  #[test]
  fn gated_ffxiv_table_exposes_typed_fixture_without_affecting_common_tables() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let snapshot = andromeda_abi::AnFfxivPlayerSnapshotV1 {
      header: AnHeader {
        struct_size: size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      sampled_at_ns: 1234,
      sequence: 7,
      module_generation: 11,
      entity_id: 22,
      health: 80,
      max_health: 100,
      mana: 40,
      max_mana: 60,
      current_world: 42,
      home_world: 7,
      class_job: 19,
      level: 90,
      reserved: [0; 2],
      flags: andromeda_abi::FFXIV_PLAYER_FLAG_BEST_EFFORT,
      name_len: 7,
      name_utf8: {
        let mut value = [0u8; 64];
        value[..7].copy_from_slice(b"Warrior");
        value
      }
    };
    crate::plugins::game_api::install_test_fixture(snapshot, AN_OK, true);
    let session = create_session();

    let mut output = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("game.ffxiv.player"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
    let table = unsafe { &*(output as *const AnFfxivPlayerV1) };
    let mut wrong_prefix = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("game.ffxiv.player"),
          ABI_MAJOR + 1,
          0,
          size_of::<AnHeader>() as u32,
          &mut wrong_prefix
        )
      },
      AN_STATUS_VERSION
    );
    assert!(wrong_prefix.is_null());
    let mut result = MaybeUninit::<andromeda_abi::AnFfxivPlayerSnapshotV1>::uninit();
    assert_eq!(
      unsafe {
        (table.snapshot.unwrap())(
          session.context(),
          result.as_mut_ptr(),
          size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
        )
      },
      AN_OK
    );
    let result = unsafe { result.assume_init() };
    assert_eq!(result.health, 80);
    assert_eq!(result.max_health, 100);
    assert_eq!(result.entity_id, 22);
    assert_eq!(result.name_len, 7);
    assert_eq!(&result.name_utf8[..7], b"Warrior");

    let mut short = [0xA5u8; size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() + 8];
    let short_before = short;
    assert_eq!(
      unsafe {
        (table.snapshot.unwrap())(
          session.context(),
          short.as_mut_ptr().cast(),
          (size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() - 1) as u32
        )
      },
      andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(short, short_before);

    let mut wrong_snapshot = snapshot;
    wrong_snapshot.header.major = ABI_MAJOR + 1;
    crate::plugins::game_api::install_test_fixture(wrong_snapshot, AN_OK, true);
    let mut wrong_output = [0xA5u8; size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() + 8];
    let wrong_before = wrong_output;
    assert_eq!(
      unsafe {
        (table.snapshot.unwrap())(
          session.context(),
          wrong_output.as_mut_ptr().cast(),
          size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
        )
      },
      AN_STATUS_VERSION
    );
    assert_eq!(wrong_output, wrong_before);

    for name in ["common.memory", "common.scan", "ui.immediate"] {
      let mut common_output = ptr::null();
      assert_eq!(
        unsafe {
          host_query(
            session.context(),
            an_str(name),
            ABI_MAJOR,
            0,
            size_of::<AnHeader>() as u32,
            &mut common_output
          )
        },
        AN_OK
      );
      assert!(!common_output.is_null());
    }

    session.revoke();
    let mut revoked_output = MaybeUninit::<andromeda_abi::AnFfxivPlayerSnapshotV1>::uninit();
    assert_eq!(
      unsafe {
        (table.snapshot.unwrap())(
          session.context(),
          revoked_output.as_mut_ptr(),
          size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
        )
      },
      AN_STATUS_REVOKED
    );

    crate::plugins::game_api::install_test_fixture(snapshot, AN_STATUS_NOT_READY, false);
    let replacement = create_session();
    let mut unavailable = 1usize as *const c_void;
    assert_eq!(
      unsafe {
        host_query(
          replacement.context(),
          an_str("game.ffxiv.player"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut unavailable
        )
      },
      AN_STATUS_NOT_FOUND
    );
    assert!(unavailable.is_null());
  }

  #[cfg(windows)]
  #[test]
  fn staged_example_dlls_negotiate_through_real_egui_frames() {
    let _lock = TEST_LOCK.lock().unwrap();
    reset_test_state();
    let Ok(directory) = std::env::var("ANDROMEDA_TEST_PLUGIN_DIR") else {
      return;
    };

    let loader_thread = std::thread::spawn(move || load_worker(PathBuf::from(directory)));
    loader_thread
      .join()
      .expect("plugin loader worker test thread must finish");

    let context = egui::Context::default();
    draw_real_frame(&context);
    {
      let manager = lock_manager();
      for id in ["andromeda.example.c", "andromeda.example.rust"] {
        let record = manager.plugins.get(id).expect("staged example plugin record");
        assert_eq!(record.lifecycle, Lifecycle::Active, "{id} should negotiate and start");
        assert_eq!(record.frame_calls, 1, "{id} should receive one real egui frame");
      }
    }
    let (reads, writes, opens, closes, scans) = crate::plugins::common_api::test_counters();
    assert!(reads >= 2, "both DLLs must perform common.memory reads; got {reads}");
    assert!(writes >= 2, "both DLLs must perform common.memory writes; got {writes}");
    assert!(opens >= 2, "both DLLs must open the main module; got {opens}");
    assert!(closes >= 2, "both DLLs must close the main module; got {closes}");
    assert!(scans >= 2, "both DLLs must scan the main module; got {scans}");
    for id in ["andromeda.example.c", "andromeda.example.rust"] {
      let view = installed_plugins()
        .into_iter()
        .find(|view| view.id == id)
        .expect("active inventory row");
      assert_eq!(view.state, PluginState::Loaded, "{id} inventory state");
      assert!(view.state.is_loaded());
      assert!(view.resident);
    }

    request_disable("andromeda.example.c");
    request_disable("andromeda.example.rust");
    draw_real_frame(&context);
    let stopped_frames = {
      let manager = lock_manager();
      ["andromeda.example.c", "andromeda.example.rust"].map(|id| {
        let record = manager.plugins.get(id).expect("disabled example plugin record");
        assert_eq!(record.lifecycle, Lifecycle::Disabled);
        assert_eq!(record.stop_calls, 1, "{id} should stop exactly once");
        record.frame_calls
      })
    };
    for id in ["andromeda.example.c", "andromeda.example.rust"] {
      let view = installed_plugins()
        .into_iter()
        .find(|view| view.id == id)
        .expect("disabled inventory row");
      assert_eq!(view.state, PluginState::Unloaded, "{id} inventory state");
      assert!(!view.state.is_loaded());
      assert!(view.resident);
    }
    draw_real_frame(&context);
    let manager = lock_manager();
    for (id, frame_calls) in [
      ("andromeda.example.c", stopped_frames[0]),
      ("andromeda.example.rust", stopped_frames[1])
    ] {
      assert_eq!(
        manager.plugins.get(id).unwrap().frame_calls,
        frame_calls,
        "{id} must not frame after disable"
      );
    }
  }
}
