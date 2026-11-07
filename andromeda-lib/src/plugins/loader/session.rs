use std::{
  cell::RefCell,
  ffi::c_void,
  mem::size_of,
  panic::{catch_unwind, AssertUnwindSafe},
  path::PathBuf,
  sync::Arc
};

use andromeda_abi::{AnHeader, AnHostV1, AnRuntimeV1, AnStatus, AnStr, ABI_MAJOR, ABI_MINOR, AN_STATUS_REVOKED};
use andromeda_common::lifecycle::LifecycleRuntime;
use andromeda_common::{
  config::AndromedaConfig,
  plugin_messages::{InstallationKey, PluginMessagesService, RouteCapabilities, SessionIdentity}
};

use super::{
  interfaces::{host_log, host_query},
  model::*,
  policy::MessagePolicy
};

struct SessionBridge;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CallbackKind {
  Entry,
  Start,
  Frame,
  UiAction,
  Lifecycle,
  Adapter,
  Stop,
  Internal,
  NativeCommand
}

thread_local! {
  static CALLBACK_SCOPES: RefCell<Vec<(u64, CallbackKind)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn with_callback_scope<T>(session: u64, kind: CallbackKind, operation: impl FnOnce() -> T) -> T {
  CALLBACK_SCOPES.with(|scopes| scopes.borrow_mut().push((session, kind)));
  struct ScopeGuard;
  impl Drop for ScopeGuard {
    fn drop(&mut self) {
      CALLBACK_SCOPES.with(|scopes| {
        scopes.borrow_mut().pop();
      });
    }
  }
  let _guard = ScopeGuard;
  operation()
}

pub(crate) fn callback_scope_hook(session: u64, entering: bool) {
  callback_scope_hook_kind(session, entering, CallbackKind::Lifecycle);
}

pub(crate) fn adapter_callback_scope_hook(session: u64, entering: bool) {
  callback_scope_hook_kind(session, entering, CallbackKind::Adapter);
}

pub(crate) fn command_callback_scope_hook(session: u64, entering: bool) {
  callback_scope_hook_kind(session, entering, CallbackKind::NativeCommand);
}

fn callback_scope_hook_kind(session: u64, entering: bool, kind: CallbackKind) {
  if entering {
    CALLBACK_SCOPES.with(|scopes| scopes.borrow_mut().push((session, kind)));
  } else {
    CALLBACK_SCOPES.with(|scopes| {
      let _ = scopes.borrow_mut().pop();
    });
  }
}

pub(crate) fn install_callback_scope_hooks() {
  let _ = andromeda_common::lifecycle::install_callback_scope_hook(callback_scope_hook);
  let _ = andromeda_common::adapters::install_callback_scope_hook(adapter_callback_scope_hook);
  let _ = andromeda_common::adapters::install_command_scope_hook(command_callback_scope_hook);
}

pub(super) fn callback_authorized(session: u64) -> bool {
  CALLBACK_SCOPES.with(|scopes| {
    scopes
      .borrow()
      .last()
      .is_some_and(|(id, kind)| *id == session && *kind != CallbackKind::NativeCommand)
  })
}

pub(super) fn stop_callback_authorized(session: u64) -> bool {
  CALLBACK_SCOPES.with(|scopes| {
    scopes
      .borrow()
      .last()
      .is_some_and(|(id, kind)| *id == session && *kind == CallbackKind::Stop)
  })
}

/// UI tokens remain usable only while the same plugin is in a frame or
/// UI-action callback.  In particular, a synchronous native command may run
/// on the caller's thread while a cached UI table and tokens are still live;
/// that command scope must not inherit UI authority.
pub(crate) fn ui_callback_authorized(session: u64) -> bool {
  CALLBACK_SCOPES.with(|scopes| {
    scopes
      .borrow()
      .last()
      .is_some_and(|(id, kind)| *id == session && matches!(kind, CallbackKind::Frame | CallbackKind::UiAction))
  })
}

static PLUGIN_MESSAGES: OnceLock<Arc<PluginMessagesService>> = OnceLock::new();
static PLUGIN_MESSAGE_POLICY: OnceLock<MessagePolicy> = OnceLock::new();
static RETAINED_MESSAGE_CLOSES: OnceLock<Mutex<Vec<Arc<Session>>>> = OnceLock::new();
static RETAINED_OPTIONAL_ATTACHMENTS: OnceLock<
  Mutex<Vec<andromeda_common::adapters::SharedOptionalSessionAttachment>>
> = OnceLock::new();

fn retained_message_closes() -> &'static Mutex<Vec<Arc<Session>>> {
  RETAINED_MESSAGE_CLOSES.get_or_init(|| Mutex::new(Vec::new()))
}

pub(super) fn retain_failed_optional_attachment(
  attachment: andromeda_common::adapters::SharedOptionalSessionAttachment,
  session: u64,
  reason: &str
) {
  let mut retained = RETAINED_OPTIONAL_ATTACHMENTS
    .get_or_init(|| Mutex::new(Vec::new()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  if !retained.iter().any(|old| Arc::ptr_eq(old, &attachment)) {
    retained.push(attachment);
  }
  log::warn!("[plugins] retaining failed optional adapter attachment for session {session}: {reason}");
}

#[cfg(test)]
pub(super) fn retained_optional_attachment_count() -> usize {
  RETAINED_OPTIONAL_ATTACHMENTS
    .get_or_init(|| Mutex::new(Vec::new()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .len()
}

pub(super) fn retain_failed_message_close(id: u64) {
  let session = lock_sessions().values().find(|session| session.id == id).cloned();
  let Some(session) = session else { return };
  let mut retained = retained_message_closes()
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  if !retained.iter().any(|old| old.id == id) {
    retained.push(session);
  }
}

/// Retry only one nonblocking close per retained session.  Failed closes stay
/// retained so a revoked session cannot silently leak an authorized route.
pub(super) fn sweep_retained_message_closes() {
  let pending = {
    let mut retained = retained_message_closes()
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());
    std::mem::take(&mut *retained)
  };
  for session in pending {
    let close_result = session.close_message_endpoint();
    let retired = close_result.is_ok() && session.message_quiescent();
    if !retired {
      if let Err(status) = close_result {
        log::warn!(
          "[plugins] message route close still pending for session {}: status {status}",
          session.id
        );
      } else {
        log::debug!(
          "[plugins] message route retirement still pending for session {}",
          session.id
        );
      }
      let mut retained = retained_message_closes()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
      if !retained.iter().any(|old| old.id == session.id) {
        retained.push(session);
      }
    }
  }
}

pub(crate) fn install_plugin_messages(service: Arc<PluginMessagesService>) -> bool {
  PLUGIN_MESSAGES.set(service).is_ok()
}

pub(crate) fn plugin_messages_service() -> Option<Arc<PluginMessagesService>> {
  PLUGIN_MESSAGES.get().cloned()
}

pub(crate) fn plugin_messages_interface_publication() -> Option<andromeda_common::adapters::InterfacePublication> {
  plugin_messages_service().map(|service| service.interface_publication())
}

pub(crate) fn install_plugin_message_policy(config: &AndromedaConfig) -> bool {
  PLUGIN_MESSAGE_POLICY.set(MessagePolicy::from_config(config)).is_ok()
}

pub(crate) fn close_plugin_messages() {
  if let Some(service) = plugin_messages_service() {
    service.close();
  }
}

fn plugin_message_policy() -> &'static MessagePolicy {
  PLUGIN_MESSAGE_POLICY.get_or_init(MessagePolicy::default)
}

impl andromeda_common::adapters::SessionAccess for SessionBridge {
  fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
    checked_session_id(context)
  }
}

impl crate::adapters::SessionRuntimeAccess for SessionBridge {
  fn runtime(&self, context: *mut c_void) -> Result<*const AnRuntimeV1, AnStatus> {
    let session = lookup_session(context).ok_or(AN_STATUS_REVOKED)?;
    if session.is_revoked() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session.runtime())
  }
}

pub(crate) fn session_access() -> Arc<dyn andromeda_common::adapters::SessionAccess> {
  Arc::new(SessionBridge)
}

pub(crate) fn session_runtime_access() -> Arc<dyn crate::adapters::SessionRuntimeAccess> {
  Arc::new(SessionBridge)
}

pub(super) fn create_session() -> Result<Arc<Session>, AnStatus> {
  create_session_inner(None)
}

pub(super) fn create_plugin_session(
  manifest: &PluginManifest,
  manifest_path: PathBuf,
  binary_path: PathBuf
) -> Result<Arc<Session>, AnStatus> {
  let route_capabilities =
    plugin_message_policy().capabilities_for(manifest, manifest_path.clone(), binary_path.clone());
  create_session_inner(Some((
    manifest.id.clone(),
    manifest_path,
    binary_path,
    route_capabilities
  )))
}

fn create_session_inner(
  binding: Option<(String, PathBuf, PathBuf, RouteCapabilities)>
) -> Result<Arc<Session>, AnStatus> {
  #[cfg(test)]
  if TEST_SESSION_CREATION_FAILURE.swap(false, Ordering::AcqRel) {
    return Err(andromeda_abi::AN_STATUS_FAULT);
  }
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
  let runtime_metadata = crate::composition::runtime_metadata();
  runtime.game_fingerprint = AnStr {
    ptr: runtime_metadata.game_fingerprint_ptr as *const u8,
    len: runtime_metadata.game_fingerprint_len
  };
  runtime.human_version = AnStr {
    ptr: runtime_metadata.human_version_ptr as *const u8,
    len: runtime_metadata.human_version_len
  };
  let lifecycle = LifecycleRuntime::new()
    .open_session_with_context(id, context as *mut SessionContext as *mut c_void)
    .map_err(|error| error.0)?;
  let event_drain = crate::adapters::event_drain();
  if let Some(drain) = &event_drain {
    if let Err(status) = drain.bind_session(id, context as *mut SessionContext as usize) {
      lifecycle.revoke();
      return Err(status);
    }
  }
  // Mandatory event services are bound first.  The optional data attachment
  // is deliberately independent and is completed before the session enters
  // the host lookup map, so plugin entry/start can never observe half-bound
  // capability state.
  let optional_attachment = if let Some(attachment) = crate::adapters::optional_attachment() {
    let result = catch_unwind(AssertUnwindSafe(|| {
      attachment.bind_session(id, context as *mut SessionContext as usize)
    }));
    match result {
      Ok(Ok(())) => Some(attachment),
      Ok(Err(status)) => match close_failed_optional_attachment(&attachment, id) {
        Ok(()) => {
          log::warn!(
            "[plugins] optional adapter attachment bind failed for session {id}: status {status}; continuing without it"
          );
          None
        }
        Err(cleanup_status) => {
          if let Some(drain) = &event_drain {
            drain.close_session(id);
          }
          lifecycle.revoke();
          log::warn!(
            "[plugins] optional adapter attachment cleanup failed for session {id}: status {cleanup_status}; session not published"
          );
          return Err(cleanup_status);
        }
      },
      Err(_) => match close_failed_optional_attachment(&attachment, id) {
        Ok(()) => {
          log::warn!(
            "[plugins] optional adapter attachment panicked while binding session {id}; continuing without it"
          );
          None
        }
        Err(cleanup_status) => {
          if let Some(drain) = &event_drain {
            drain.close_session(id);
          }
          lifecycle.revoke();
          log::warn!(
            "[plugins] optional adapter attachment cleanup failed for session {id}: status {cleanup_status}; session not published"
          );
          return Err(cleanup_status);
        }
      }
    }
  } else {
    None
  };
  let session = Arc::new(Session {
    id,
    revoked: AtomicBool::new(false),
    context_addr: context as *mut SessionContext as usize,
    host_addr: host as *mut AnHostV1 as usize,
    runtime_addr: runtime as *mut AnRuntimeV1 as usize,
    lifecycle,
    event_drain,
    optional_attachment,
    lifecycle_interest: AtomicBool::new(false),
    message_bound: AtomicBool::new(false),
    message_closed: AtomicBool::new(false),
    owner: Mutex::new(None)
  });
  lock_sessions().insert(session.context_addr, session.clone());
  if let Err(status) =
    crate::plugins::loader::ui_actions::service(crate::plugins::session_access()).bind_session(&session)
  {
    lock_sessions().remove(&session.context_addr);
    let _ = session.close_startup_adapter_services();
    session.lifecycle.revoke();
    return Err(status);
  }
  if let Some((plugin_id, manifest_path, binary_path, route_capabilities)) = binding {
    if let Some(service) = plugin_messages_service() {
      let identity = SessionIdentity {
        session_id: id,
        plugin_id: plugin_id.clone(),
        installation_key: InstallationKey {
          manifest_id: plugin_id,
          manifest_path,
          binary_path
        },
        route_capabilities,
        session_generation: id
      };
      if let Err(status) = service.bind_session(session.context(), identity) {
        lock_sessions().remove(&session.context_addr);
        let _ = session.close_startup_adapter_services();
        session.lifecycle.revoke();
        return Err(status);
      }
      session.message_bound.store(true, Ordering::Release);
    }
  }
  Ok(session)
}

impl Session {
  fn close_startup_adapter_services(&self) -> Result<(), AnStatus> {
    self.close_adapter_events();
    let Some(attachment) = &self.optional_attachment else {
      return Ok(());
    };
    close_failed_optional_attachment(attachment, self.id)
  }
}

fn close_failed_optional_attachment(
  attachment: &andromeda_common::adapters::SharedOptionalSessionAttachment,
  id: u64
) -> Result<(), AnStatus> {
  let close_result = catch_unwind(AssertUnwindSafe(|| attachment.close_session(id)));
  let close_status = match close_result {
    Ok(Ok(())) => Ok(()),
    Ok(Err(status)) => Err(status),
    Err(_) => Err(andromeda_abi::AN_STATUS_FAULT)
  };
  if let Err(status) = close_status {
    retain_failed_optional_attachment(attachment.clone(), id, "close was not confirmed");
    return Err(status);
  }
  match catch_unwind(AssertUnwindSafe(|| attachment.session_quiescent(id))) {
    Ok(true) => Ok(()),
    Ok(false) => {
      retain_failed_optional_attachment(
        attachment.clone(),
        id,
        "close completed but attachment is not quiescent"
      );
      Err(andromeda_abi::AN_STATUS_NOT_READY)
    }
    Err(_) => {
      retain_failed_optional_attachment(attachment.clone(), id, "quiescence poll panicked");
      Err(andromeda_abi::AN_STATUS_FAULT)
    }
  }
}

#[cfg(test)]
static TEST_SESSION_CREATION_FAILURE: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
pub(super) fn fail_next_session_creation() {
  TEST_SESSION_CREATION_FAILURE.store(true, Ordering::Release);
}

pub(super) fn lookup_session(context: *mut c_void) -> Option<Arc<Session>> {
  lock_sessions().get(&(context as usize)).cloned()
}

pub(crate) fn checked_session_id(context: *mut c_void) -> Result<u64, AnStatus> {
  let Some(session) = lookup_session(context) else {
    return Err(AN_STATUS_REVOKED);
  };
  if session.is_revoked() {
    Err(AN_STATUS_REVOKED)
  } else {
    Ok(session.id)
  }
}
