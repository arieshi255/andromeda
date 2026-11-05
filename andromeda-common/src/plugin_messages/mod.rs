//! Host-owned, authenticated, bounded routes between neutral plugins.

mod ffi;

use crate::adapters::{InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND,
  AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_UNSUPPORTED, AnHeader, AnStatus,
  plugin_messages::*
};
use andromeda_native::support::Admission;
use std::{
  collections::{HashMap, VecDeque},
  ffi::c_void,
  path::{Component, Path, PathBuf},
  str,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering}
  },
  thread::ThreadId
};

static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);
static NEXT_PUBLISHER_ID: AtomicU64 = AtomicU64::new(1);

/// The immutable host-issued installation identity used by route authorization.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct InstallationKey {
  pub manifest_id: String,
  pub manifest_path: PathBuf,
  pub binary_path: PathBuf
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ReceiverKey {
  pub plugin_id: String,
  pub installation_key: InstallationKey
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RouteCapabilities {
  pub publish: bool,
  pub receive: bool,
  pub selected_receiver: Option<ReceiverKey>
}

/// Host-authenticated session data. Once bound, the service retains a private
/// clone and never consults caller-owned identity again.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionIdentity {
  pub session_id: u64,
  pub plugin_id: String,
  pub installation_key: InstallationKey,
  pub route_capabilities: RouteCapabilities,
  pub session_generation: u64
}

#[derive(Clone, Debug)]
struct MessageRecord {
  publisher_id: u64,
  publisher_generation: u64,
  avatar: Vec<u8>,
  message: Vec<u8>,
  sequence: u64
}

struct Inbox {
  mailbox_generation: u64,
  records: VecDeque<MessageRecord>,
  queued_bytes: usize,
  next_sequence: u64
}

struct Binding {
  context: usize,
  identity: SessionIdentity,
  receiver_key: ReceiverKey,
  publisher_id: Option<u64>,
  publisher_generation: Option<u64>,
  gate: Admission,
  active: AtomicBool,
  owner_thread: Mutex<Option<ThreadId>>,
  cursor: Mutex<u64>
}

/// Admission retained by an outer ABI callback. The FFI layer keeps this lease
/// through every caller-memory read/write, so close cannot detach backing state
/// while a callback is still using it.
struct FfiLease {
  _service: andromeda_native::support::AdmissionGuard,
  binding: Arc<Binding>,
  _binding: andromeda_native::support::AdmissionGuard
}

struct State {
  bindings: HashMap<u64, Arc<Binding>>,
  inboxes: HashMap<ReceiverKey, Inbox>,
  queued_bytes: usize
}

/// Neutral host publication for `plugin.messages`.
pub struct PluginMessagesService {
  access: Arc<dyn SessionAccess>,
  gate: Admission,
  state: Mutex<State>,
  owner: Weak<PluginMessagesService>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: PLUGIN_MESSAGES_ABI_MAJOR,
    minor: PLUGIN_MESSAGES_ABI_MINOR
  }
}

fn next_value(counter: &AtomicU64) -> Result<u64, AnStatus> {
  counter
    .fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| value.checked_add(1))
    .map_err(|_| AN_STATUS_FAULT)
}

fn valid_component_path(path: &Path) -> bool {
  if !path.is_absolute() {
    return false;
  }
  path.components().all(|component| {
    matches!(
      component,
      Component::RootDir | Component::Prefix(_) | Component::Normal(_)
    )
  })
}

fn validate_identity(identity: &SessionIdentity) -> Result<(), AnStatus> {
  if identity.session_id == 0 ||
    identity.session_generation == 0 ||
    identity.plugin_id.is_empty() ||
    identity.plugin_id != identity.installation_key.manifest_id ||
    identity.installation_key.manifest_id.is_empty() ||
    !valid_component_path(&identity.installation_key.manifest_path) ||
    !valid_component_path(&identity.installation_key.binary_path)
  {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let capabilities = &identity.route_capabilities;
  if capabilities.publish && capabilities.selected_receiver.is_none() ||
    !capabilities.publish && capabilities.selected_receiver.is_some()
  {
    return Err(AN_STATUS_UNSUPPORTED);
  }
  if let Some(receiver) = &capabilities.selected_receiver {
    if receiver.plugin_id.is_empty() ||
      receiver.plugin_id != receiver.installation_key.manifest_id ||
      receiver.installation_key.manifest_id.is_empty() ||
      !valid_component_path(&receiver.installation_key.manifest_path) ||
      !valid_component_path(&receiver.installation_key.binary_path)
    {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
  }
  Ok(())
}

fn route_key(identity: &SessionIdentity) -> ReceiverKey {
  ReceiverKey {
    plugin_id: identity.plugin_id.clone(),
    installation_key: identity.installation_key.clone()
  }
}

impl PluginMessagesService {
  /// Creates the one host-owned service. There is intentionally no public
  /// registration or grant operation here; only host binding supplies identity.
  pub fn new(access: Arc<dyn SessionAccess>) -> Arc<Self> {
    Arc::new_cyclic(|owner| Self {
      access,
      gate: Admission::new(),
      state: Mutex::new(State {
        bindings: HashMap::new(),
        inboxes: HashMap::new(),
        queued_bytes: 0
      }),
      owner: owner.clone()
    })
  }

  pub fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: PLUGIN_MESSAGES_NAMESPACE.to_owned(),
      major: PLUGIN_MESSAGES_ABI_MAJOR,
      provider: self.clone()
    }
  }

  /// Reserves a host session and validates the host-issued identity before it
  /// becomes visible to either ABI operation.
  pub fn bind_session(&self, context: *mut c_void, identity: SessionIdentity) -> Result<(), AnStatus> {
    if context.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    validate_identity(&identity)?;
    let validated = self.access.validate(context)?;
    if validated != identity.session_id {
      return Err(AN_STATUS_REVOKED);
    }
    let mut state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    if let Some(existing) = state.bindings.get(&identity.session_id) {
      return if existing.context == context as usize && existing.identity == identity && !existing.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_REVOKED)
      };
    }
    if state
      .bindings
      .values()
      .any(|binding| binding.context == context as usize)
    {
      return Err(AN_STATUS_STALE);
    }
    if state
      .bindings
      .values()
      .any(|binding| binding.identity.route_capabilities.receive && binding.receiver_key == route_key(&identity)) &&
      identity.route_capabilities.receive
    {
      return Err(AN_STATUS_STALE);
    }
    if state.bindings.len() >= PLUGIN_MESSAGES_MAX_SESSIONS {
      return Err(AN_STATUS_NOT_READY);
    }
    let publisher_generation = identity
      .route_capabilities
      .publish
      .then(|| next_value(&NEXT_GENERATION))
      .transpose()?;
    let publisher_id = identity
      .route_capabilities
      .publish
      .then(|| next_value(&NEXT_PUBLISHER_ID))
      .transpose()?;
    let binding = Arc::new(Binding {
      context: context as usize,
      receiver_key: route_key(&identity),
      publisher_id,
      publisher_generation,
      identity,
      gate: Admission::new(),
      active: AtomicBool::new(false),
      owner_thread: Mutex::new(None),
      cursor: Mutex::new(0)
    });
    state.bindings.insert(binding.identity.session_id, binding.clone());
    if let Err(status) = ffi::bind(binding.context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?) {
      state.bindings.remove(&binding.identity.session_id);
      return Err(status);
    }
    Ok(())
  }

  /// Captures the caller as the render owner. Receiver activation starts at the
  /// current inbox tail and never replays pre-activation records.
  pub fn activate_session(&self, id: u64) -> AnStatus {
    let binding = match self.state.try_lock() {
      Ok(state) => state.bindings.get(&id).cloned(),
      Err(_) => return AN_STATUS_NOT_READY
    };
    let binding = match binding {
      Some(binding) => binding,
      None => return AN_STATUS_REVOKED
    };
    if self.gate.is_closed() || binding.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    let current = std::thread::current().id();
    let Ok(mut owner) = binding.owner_thread.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    if let Some(previous) = *owner {
      return if previous == current { AN_OK } else { AN_STATUS_REVOKED };
    }
    if binding.identity.route_capabilities.receive {
      let Ok(mut state) = self.state.try_lock() else {
        return AN_STATUS_NOT_READY;
      };
      if binding.gate.is_closed() {
        return AN_STATUS_REVOKED;
      }
      if !state.inboxes.contains_key(&binding.receiver_key) {
        let Ok(mailbox_generation) = next_value(&NEXT_GENERATION) else {
          return AN_STATUS_FAULT;
        };
        state.inboxes.insert(
          binding.receiver_key.clone(),
          Inbox {
            mailbox_generation,
            records: VecDeque::with_capacity(PLUGIN_MESSAGES_MAX_RECORDS),
            queued_bytes: 0,
            next_sequence: 1
          }
        );
      }
      let tail = state
        .inboxes
        .get_mut(&binding.receiver_key)
        .expect("inserted receiver inbox");
      let cursor = tail
        .records
        .back()
        .map_or(tail.next_sequence, |record| record.sequence.saturating_add(1));
      let Ok(mut binding_cursor) = binding.cursor.try_lock() else {
        return AN_STATUS_NOT_READY;
      };
      *binding_cursor = cursor;
    }
    *owner = Some(current);
    binding.active.store(true, Ordering::Release);
    AN_OK
  }

  /// Move an existing receiver's serialized pull authority without changing
  /// its mailbox cursor or route identity. The host calls this only while the
  /// render lane is exclusively held.
  pub fn rebind_session(&self, id: u64, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    let binding = match self.state.try_lock() {
      Ok(state) => state.bindings.get(&id).cloned(),
      Err(_) => return AN_STATUS_NOT_READY
    };
    let Some(binding) = binding else { return AN_OK };
    if binding.gate.is_closed() {
      return AN_OK;
    }
    let Ok(mut owner) = binding.owner_thread.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    if owner.is_some_and(|selected| selected != previous && selected != replacement) {
      return AN_STATUS_NOT_READY;
    }
    *owner = Some(replacement);
    AN_OK
  }

  pub fn close_session(&self, id: u64) -> Result<(), AnStatus> {
    let binding = match self.state.try_lock() {
      Ok(state) => state.bindings.get(&id).cloned(),
      Err(std::sync::TryLockError::WouldBlock) => return Err(AN_STATUS_NOT_READY),
      Err(std::sync::TryLockError::Poisoned(_)) => return Err(AN_STATUS_FAULT)
    };
    let Some(binding) = binding else { return Ok(()) };
    binding.active.store(false, Ordering::Release);
    binding.gate.close();
    Ok(())
  }

  pub fn session_quiescent(&self, id: u64) -> bool {
    let binding = match self.state.try_lock() {
      Ok(state) => state.bindings.get(&id).cloned(),
      Err(_) => return false
    };
    let Some(binding) = binding else { return true };
    if !binding.gate.is_closed() || !binding.gate.is_quiescent() {
      return false;
    }
    self.cleanup_if_quiescent(id, binding)
  }

  /// Cleanup is deliberately a second, nonblocking phase. Closing a binding
  /// revokes its gate first; inboxes and the FFI route remain retained until
  /// every admitted operation has dropped its guard.
  fn cleanup_if_quiescent(&self, id: u64, binding: Arc<Binding>) -> bool {
    if !binding.gate.is_closed() || !binding.gate.is_quiescent() {
      return false;
    }
    let Ok(mut state) = self.state.try_lock() else {
      return false;
    };
    if !state
      .bindings
      .get(&id)
      .is_some_and(|current| Arc::ptr_eq(current, &binding))
    {
      return false;
    }
    let Ok(owner) = self.owner.upgrade().ok_or(AN_STATUS_REVOKED) else {
      return false;
    };
    match ffi::try_unbind(binding.context, owner) {
      Ok(()) => {}
      Err(AN_STATUS_NOT_READY) | Err(AN_STATUS_FAULT) => return false,
      Err(_) => return false
    }
    if binding.identity.route_capabilities.receive {
      if let Some(inbox) = state.inboxes.remove(&binding.receiver_key) {
        state.queued_bytes = state.queued_bytes.saturating_sub(inbox.queued_bytes);
      }
    }
    state.bindings.remove(&id);
    true
  }

  /// Revokes all bindings. Admitted operations are allowed to finish; callers
  /// must observe `session_quiescent` before releasing their module state.
  pub fn close(&self) {
    self.gate.close();
    let ids = self
      .state
      .try_lock()
      .ok()
      .map_or_else(Vec::new, |state| state.bindings.keys().copied().collect::<Vec<_>>());
    for id in ids {
      let _ = self.close_session(id);
    }
  }

  /// Runs a host test control while the broker state mutex is held. This is
  /// intentionally feature-gated and has no plugin-facing or default-runtime
  /// availability; it exists solely to make loader stop contention deterministic.
  #[cfg(feature = "host-test-seam")]
  pub fn with_state_lock_for_host_test<R>(&self, operation: impl FnOnce() -> R) -> R {
    let _state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    operation()
  }

  fn binding_for(&self, context: *mut c_void) -> Result<Arc<Binding>, AnStatus> {
    let context = context as usize;
    let binding = self
      .state
      .try_lock()
      .map_err(|error| match error {
        std::sync::TryLockError::Poisoned(_) => AN_STATUS_FAULT,
        std::sync::TryLockError::WouldBlock => AN_STATUS_NOT_READY
      })?
      .bindings
      .values()
      .find(|binding| binding.context == context)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)?;
    if self.access.validate(context as *mut c_void)? != binding.identity.session_id || binding.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(binding)
  }

  fn admit_lease(&self, context: *mut c_void) -> Result<FfiLease, AnStatus> {
    let service_guard = self.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    let binding = self.binding_for(context)?;
    let binding_guard = binding.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    if self.access.validate(context)? != binding.identity.session_id || binding.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(FfiLease {
      _service: service_guard,
      binding,
      _binding: binding_guard
    })
  }

  pub fn send(&self, context: *mut c_void, avatar: &[u8], message: &[u8]) -> AnStatus {
    let lease = match self.admit_lease(context) {
      Ok(lease) => lease,
      Err(status) => return status
    };
    self.send_with_lease(&lease, avatar, message)
  }

  fn send_with_lease(&self, lease: &FfiLease, avatar: &[u8], message: &[u8]) -> AnStatus {
    let sender = &lease.binding;
    if !sender.active.load(Ordering::Acquire) || !sender.identity.route_capabilities.publish {
      return if sender.identity.route_capabilities.publish {
        AN_STATUS_NOT_READY
      } else {
        AN_STATUS_UNSUPPORTED
      };
    }
    let total = match avatar.len().checked_add(message.len()) {
      Some(total) if total <= PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES => total,
      _ => return AN_STATUS_INVALID_ARGUMENT
    };
    if str::from_utf8(avatar).is_err() || str::from_utf8(message).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let target_key = sender
      .identity
      .route_capabilities
      .selected_receiver
      .as_ref()
      .expect("validated publisher");
    let Ok(state) = self.state.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    let target = state
      .bindings
      .values()
      .find(|binding| {
        binding.identity.route_capabilities.receive &&
          binding.receiver_key == *target_key &&
          binding.active.load(Ordering::Acquire)
      })
      .cloned();
    let Some(target) = target else {
      return AN_STATUS_NOT_READY;
    };
    let target_id = target.identity.session_id;
    drop(state);
    let Ok(_target_admitted) = target.gate.admit() else {
      return AN_STATUS_NOT_READY;
    };
    if !target.active.load(Ordering::Acquire) || target.gate.is_closed() {
      return AN_STATUS_NOT_READY;
    }
    let Ok(mut state) = self.state.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    let Some(current_target) = state.bindings.get(&target_id) else {
      return AN_STATUS_NOT_READY;
    };
    if !Arc::ptr_eq(current_target, &target) ||
      !current_target.active.load(Ordering::Acquire) ||
      current_target.gate.is_closed() ||
      !current_target.identity.route_capabilities.receive ||
      current_target.receiver_key != *target_key
    {
      return AN_STATUS_NOT_READY;
    }
    let queued_bytes = state.queued_bytes;
    let Some(inbox) = state.inboxes.get_mut(target_key) else {
      return AN_STATUS_NOT_READY;
    };
    let old_bytes = if inbox.records.len() == PLUGIN_MESSAGES_MAX_RECORDS {
      inbox
        .records
        .front()
        .map_or(0, |record| record.avatar.len() + record.message.len())
    } else {
      0
    };
    let prospective = queued_bytes.saturating_sub(old_bytes).saturating_add(total);
    if prospective > PLUGIN_MESSAGES_MAX_QUEUED_BYTES {
      return AN_STATUS_NOT_READY;
    }
    let sequence = inbox.next_sequence;
    let Some(next_sequence) = sequence.checked_add(1) else {
      return AN_STATUS_FAULT;
    };
    if inbox.records.len() == PLUGIN_MESSAGES_MAX_RECORDS {
      inbox.records.pop_front();
      inbox.queued_bytes = inbox.queued_bytes.saturating_sub(old_bytes);
    }
    inbox.records.push_back(MessageRecord {
      publisher_id: sender.publisher_id.expect("validated publisher"),
      publisher_generation: sender.publisher_generation.expect("validated publisher"),
      avatar: avatar.to_vec(),
      message: message.to_vec(),
      sequence
    });
    inbox.queued_bytes = inbox.queued_bytes.saturating_add(total);
    inbox.next_sequence = next_sequence;
    state.queued_bytes = prospective;
    AN_OK
  }

  pub fn pull(&self, context: *mut c_void, out: &mut AnPluginMessageV1, buffer: &mut [u8]) -> AnStatus {
    *out = AnPluginMessageV1 {
      header: header::<AnPluginMessageV1>(),
      ..Default::default()
    };
    let lease = match self.admit_lease(context) {
      Ok(lease) => lease,
      Err(status) => return status
    };
    self.pull_with_lease(&lease, out, buffer)
  }

  fn pull_with_lease(&self, lease: &FfiLease, out: &mut AnPluginMessageV1, buffer: &mut [u8]) -> AnStatus {
    let receiver = &lease.binding;
    if !receiver.identity.route_capabilities.receive {
      return AN_STATUS_UNSUPPORTED;
    }
    if !receiver.active.load(Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(owner) = receiver.owner_thread.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    if owner.is_some_and(|selected| selected != std::thread::current().id()) {
      return AN_STATUS_REVOKED;
    }
    drop(owner);
    let Ok(mut cursor) = receiver.cursor.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    let Ok(state) = self.state.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    let (first_sequence, record, mailbox_generation) = {
      let Some(inbox) = state.inboxes.get(&receiver.receiver_key) else {
        return AN_STATUS_REVOKED;
      };
      let Some(first) = inbox.records.front() else {
        return AN_STATUS_NOT_FOUND;
      };
      let Some(record) = inbox.records.iter().find(|record| record.sequence >= *cursor).cloned() else {
        return AN_STATUS_NOT_FOUND;
      };
      (first.sequence, record, inbox.mailbox_generation)
    };
    drop(state);
    let skipped = first_sequence.saturating_sub(*cursor);
    let avatar_offset = 0u32;
    let message_offset = record.avatar.len() as u32;
    let total = record.avatar.len() + record.message.len();
    *out = AnPluginMessageV1 {
      header: header::<AnPluginMessageV1>(),
      publisher_id: record.publisher_id,
      publisher_generation: record.publisher_generation,
      mailbox_generation,
      inbox_sequence: record.sequence,
      skipped,
      avatar_offset,
      avatar_len: record.avatar.len() as u32,
      message_offset,
      message_len: record.message.len() as u32,
      buffer_len: total as u32,
      reserved: 0
    };
    if buffer.len() < total {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    buffer[..record.avatar.len()].copy_from_slice(&record.avatar);
    buffer[record.avatar.len()..total].copy_from_slice(&record.message);
    *cursor = match record.sequence.checked_add(1) {
      Some(next) => next,
      None => return AN_STATUS_FAULT
    };
    AN_OK
  }
}

impl InterfaceProvider for PluginMessagesService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let Ok(_admitted) = self.gate.admit() else {
      return Err(AN_STATUS_REVOKED);
    };
    let binding = self.binding_for(context)?;
    if !binding.identity.route_capabilities.publish && !binding.identity.route_capabilities.receive {
      return Err(AN_STATUS_UNSUPPORTED);
    }
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnPluginMessagesV1).cast()) }
  }
}

#[cfg(test)]
mod tests;
