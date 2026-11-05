//! Engine-neutral filtered lifecycle, driven only by synchronous adapter sources.
mod dispatch;
mod ffi;
#[cfg(test)]
mod tests;

use crate::{
  adapters::{AdapterEventDrain, InterfaceProvider, InterfaceTable, SessionAccess},
  callbacks::{CallbackInterest, Registry, SubscriptionKey}
};
use andromeda_abi::{lifecycle::AnSubscriptionStateV1, object_lifecycle::*, *};
use andromeda_native::support::Admission;
use std::{
  collections::BTreeMap,
  ffi::c_void,
  sync::{
    Arc, Weak,
    atomic::{AtomicU64, Ordering}
  }
};

const MAX_NAME: usize = 128;
type Handle = AnObjectLifecycleSubscription;
#[derive(Clone, Copy, Debug)]
pub struct ObjectLifecycleOperation {
  pub id: u64,
  pub payload_size: u32,
  pub capabilities: u32
}
/// Native caller owns validity through each advertised phase. No pointer is queued.
pub struct LifecycleObject<'a> {
  pub receiver: *mut c_void,
  pub id: u64,
  pub name: &'a [u8]
}
enum Filter {
  All,
  Id(u64),
  Name(Vec<u8>)
}
impl Filter {
  fn matches(&self, object: &LifecycleObject<'_>) -> bool {
    match self {
      Self::All => true,
      Self::Id(id) => *id == object.id,
      Self::Name(name) => name == object.name
    }
  }
}
struct Listener {
  operation: u64,
  phase: u32,
  filter: Filter,
  callback: AnObjectLifecycleCallback,
  userdata: usize
}
pub struct ObjectLifecycleService {
  registry: Registry<Listener>,
  operations: BTreeMap<u64, ObjectLifecycleOperation>,
  interests: BTreeMap<u64, Arc<CallbackInterest>>,
  owner: Weak<Self>,
  invocation: AtomicU64
}
fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: 1,
    minor: 0
  }
}
impl ObjectLifecycleService {
  pub fn new(
    operations: &[ObjectLifecycleOperation],
    gate: Admission,
    access: Arc<dyn SessionAccess>
  ) -> Result<Arc<Self>, AnStatus> {
    let mut selected = BTreeMap::new();
    for op in operations {
      if op.id == 0 ||
        op.payload_size > 4096 ||
        op.capabilities & !(RECEIVER_PRE | RECEIVER_POST | PRE_ONLY) != 0 ||
        (op.capabilities & PRE_ONLY != 0 && op.capabilities & RECEIVER_POST != 0) ||
        selected.insert(op.id, *op).is_some()
      {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
    }
    if selected.is_empty() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let registry = Registry::new(OBJECT_LIFECYCLE_TAG, gate, access)?;
    let interests = selected.keys().map(|id| (*id, CallbackInterest::new())).collect();
    Ok(Arc::new_cyclic(|owner| Self {
      registry,
      operations: selected,
      interests,
      owner: owner.clone(),
      invocation: AtomicU64::new(1)
    }))
  }
  /// Open registrations can need discovery before successful start activates
  /// delivery. Closed/unreleased handles and faulted sessions are not interest.
  /// Only a source hint: native authorization and normal admission still apply.
  pub fn has_interest(&self, operation: u64) -> bool {
    !self.registry.is_closed() && self.interests.get(&operation).is_some_and(|i| i.present())
  }
  pub fn has_any_interest(&self) -> bool {
    !self.registry.is_closed() && self.interests.values().any(|i| i.present())
  }
  fn describe(&self, context: *mut c_void, operation: u64) -> Result<AnObjectLifecycleOperationV1, AnStatus> {
    self.registry.validate(context)?;
    let op = self.operations.get(&operation).ok_or(AN_STATUS_NOT_FOUND)?;
    Ok(AnObjectLifecycleOperationV1 {
      header: header::<AnObjectLifecycleOperationV1>(),
      capabilities: op.capabilities,
      operation,
      payload_size: op.payload_size,
      reserved: 0
    })
  }
  fn subscribe(
    &self,
    context: *mut c_void,
    operation: u64,
    phase: u32,
    filter: Filter,
    callback: AnObjectLifecycleCallback,
    userdata: usize
  ) -> Result<Handle, AnStatus> {
    self.describe(context, operation)?;
    if phase != PRE && phase != POST {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if phase == POST && self.operations[&operation].capabilities & PRE_ONLY != 0 {
      return Err(AN_STATUS_UNSUPPORTED);
    }
    let key = self.registry.register_with_interest(
      context,
      Listener {
        operation,
        phase,
        filter,
        callback,
        userdata
      },
      self.interests[&operation].clone()
    )?;
    Ok(Handle {
      interface_tag: key.interface_tag,
      owner_generation: key.owner_generation,
      session_generation: key.session_generation,
      slot: key.slot,
      generation: key.generation
    })
  }
  fn cleanup(
    &self,
    context: *mut c_void,
    h: Handle,
    cancel: bool,
    release: bool
  ) -> Result<AnSubscriptionStateV1, AnStatus> {
    self.registry.cleanup(
      context,
      SubscriptionKey {
        interface_tag: h.interface_tag,
        owner_generation: h.owner_generation,
        session_generation: h.session_generation,
        slot: h.slot,
        generation: h.generation
      },
      cancel,
      release
    )
  }
  pub fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    self.registry.bind(id, context, || {
      ffi::bind(context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?)
    })
  }
  pub fn activate_session(&self, id: u64) -> AnStatus {
    self.registry.activate(id)
  }
  pub fn close_session(&self, id: u64) {
    self.registry.close_session(id);
  }
  pub fn session_quiescent(&self, id: u64) -> bool {
    self.registry.quiescent(id)
  }
  pub fn session_failure(&self, id: u64) -> Option<AnStatus> {
    self.registry.failure(id)
  }
}
impl InterfaceProvider for ObjectLifecycleService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.registry.validate(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnObjectLifecycleV1).cast()) }
  }
}
impl AdapterEventDrain for ObjectLifecycleService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    ObjectLifecycleService::bind_session(self, id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    ObjectLifecycleService::activate_session(self, id)
  }
  fn close_session(&self, id: u64) {
    ObjectLifecycleService::close_session(self, id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    ObjectLifecycleService::session_quiescent(self, id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    ObjectLifecycleService::session_failure(self, id)
  }
  /// Lifecycle registrations are admission-gated and contain no retained
  /// render-owner state; callbacks remain serialized by the host pass.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    AN_OK
  }
}
