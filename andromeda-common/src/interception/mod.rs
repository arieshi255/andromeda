//! Game-neutral synchronous interception with transactional callback payloads.
mod dispatch;
mod ffi;
#[cfg(test)]
mod tests;

use crate::{
  adapters::{AdapterEventDrain, InterfaceProvider, InterfaceTable, SessionAccess},
  callbacks::{Registry, SubscriptionKey}
};
use andromeda_abi::{interception::*, lifecycle::AnSubscriptionStateV1, *};
use andromeda_native::support::Admission;
use std::{
  collections::BTreeMap,
  ffi::c_void,
  sync::{
    Arc, Weak,
    atomic::{AtomicU64, Ordering}
  }
};

const MAX_PAYLOAD: usize = 4096;
type Handle = AnInterceptionSubscription;
#[derive(Clone, Copy, Debug)]
pub struct InterceptionOperation {
  pub id: u64,
  pub payload_size: u32,
  pub capabilities: u32
}
pub struct InterceptionService {
  registry: Registry<Listener>,
  operations: BTreeMap<u64, InterceptionOperation>,
  owner: Weak<InterceptionService>,
  invocation: AtomicU64
}
struct Listener {
  operation: u64,
  phase: u32,
  callback: AnInterceptionCallback,
  userdata: usize
}
#[derive(Clone, Copy, Debug, Default)]
pub struct InterceptionOutcome {
  pub original_called: bool,
  pub suppressed: bool,
  pub callbacks: u32
}
fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: 1,
    minor: 0
  }
}

impl InterceptionService {
  pub fn new(
    operations: &[InterceptionOperation],
    gate: Admission,
    access: Arc<dyn SessionAccess>
  ) -> Result<Arc<Self>, AnStatus> {
    let mut selected = BTreeMap::new();
    for operation in operations {
      if operation.id == 0 ||
        operation.payload_size == 0 ||
        operation.payload_size as usize > MAX_PAYLOAD ||
        operation.capabilities & !(MUTATE_PRE | MUTATE_POST | CAN_SUPPRESS) != 0 ||
        selected.insert(operation.id, *operation).is_some()
      {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
    }
    if selected.is_empty() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let registry = Registry::new(INTERCEPTION_TAG, gate, access)?;
    Ok(Arc::new_cyclic(|owner| Self {
      registry,
      operations: selected,
      owner: owner.clone(),
      invocation: AtomicU64::new(1)
    }))
  }
  fn describe(&self, context: *mut c_void, operation: u64) -> Result<AnInterceptionOperationV1, AnStatus> {
    self.registry.validate(context)?;
    let spec = self.operations.get(&operation).ok_or(AN_STATUS_NOT_FOUND)?;
    Ok(AnInterceptionOperationV1 {
      header: header::<AnInterceptionOperationV1>(),
      operation,
      capabilities: spec.capabilities,
      payload_size: spec.payload_size,
      reserved: 0
    })
  }
  fn subscribe(
    &self,
    context: *mut c_void,
    operation: u64,
    phase: u32,
    callback: AnInterceptionCallback,
    userdata: usize
  ) -> Result<Handle, AnStatus> {
    self.describe(context, operation)?;
    if phase != PRE && phase != POST {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let key = self.registry.register(
      context,
      Listener {
        operation,
        phase,
        callback,
        userdata
      }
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
    handle: Handle,
    cancel: bool,
    release: bool
  ) -> Result<AnSubscriptionStateV1, AnStatus> {
    self.registry.cleanup(
      context,
      SubscriptionKey {
        interface_tag: handle.interface_tag,
        owner_generation: handle.owner_generation,
        session_generation: handle.session_generation,
        slot: handle.slot,
        generation: handle.generation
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
impl InterfaceProvider for InterceptionService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.registry.validate(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnInterceptionV1).cast()) }
  }
}
impl AdapterEventDrain for InterceptionService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    InterceptionService::bind_session(self, id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    InterceptionService::activate_session(self, id)
  }
  fn close_session(&self, id: u64) {
    InterceptionService::close_session(self, id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    InterceptionService::session_quiescent(self, id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    InterceptionService::session_failure(self, id)
  }
  /// Interception registrations retain no render-thread owner; the native
  /// interception boundary supplies the serialized callback invocation.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    AN_OK
  }
}
