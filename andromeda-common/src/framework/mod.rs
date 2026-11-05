//! Game-neutral update-loop callbacks. No lock is held across plugin code.
mod dispatch;
mod ffi;
#[cfg(test)]
mod tests;

use crate::{
  adapters::{AdapterEventDrain, InterfaceProvider, InterfaceTable, SessionAccess},
  callbacks::{Registry, SubscriptionKey}
};
use andromeda_abi::{framework::*, lifecycle::*, *};
use andromeda_native::support::Admission;
use std::{
  ffi::c_void,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, Ordering}
  },
  thread::ThreadId,
  time::Instant
};

#[cfg(test)]
const LIMIT: usize = 128;
type Handle = AnFrameworkSubscription;

pub struct FrameworkService {
  registry: Registry<Listener>,
  owner: Weak<FrameworkService>,
  dispatching: AtomicBool,
  clock: Mutex<Clock>
}
struct Listener {
  callback: AnFrameworkCallback,
  userdata: usize,
  once: bool
}
struct Clock {
  thread: Option<ThreadId>,
  tick: u64,
  first: Option<Instant>,
  previous: Option<Instant>
}
fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: 1,
    minor: 0
  }
}
impl FrameworkService {
  pub fn new(gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    let registry = Registry::new(FRAMEWORK_TAG, gate, access)?;
    Ok(Arc::new_cyclic(|owner| Self {
      registry,
      owner: owner.clone(),
      dispatching: AtomicBool::new(false),
      clock: Mutex::new(Clock {
        thread: None,
        tick: 0,
        first: None,
        previous: None
      })
    }))
  }
  fn live(&self, context: *mut c_void) -> Result<(), AnStatus> {
    self.registry.validate(context)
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
  fn subscribe(
    &self,
    context: *mut c_void,
    callback: AnFrameworkCallback,
    userdata: usize,
    once: bool
  ) -> Result<Handle, AnStatus> {
    let key = self.registry.register(
      context,
      Listener {
        callback,
        userdata,
        once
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
  fn is_framework_thread(&self, context: *mut c_void) -> Result<bool, AnStatus> {
    self.live(context)?;
    Ok(self.clock.lock().map_err(|_| AN_STATUS_FAULT)?.thread == Some(std::thread::current().id()))
  }
}
impl InterfaceProvider for FrameworkService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.live(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnFrameworkV1).cast()) }
  }
}
impl AdapterEventDrain for FrameworkService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    FrameworkService::bind_session(self, id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    FrameworkService::activate_session(self, id)
  }
  fn close_session(&self, id: u64) {
    FrameworkService::close_session(self, id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    FrameworkService::session_quiescent(self, id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    FrameworkService::session_failure(self, id)
  }
  /// Framework ticks retain the actual native engine update thread. Plugin
  /// render-owner migration is independent of that native affinity, so this
  /// service has no render owner to rebind and preserves its clock unchanged.
  fn rebind_session(&self, _id: u64, _previous: ThreadId, _replacement: ThreadId) -> AnStatus {
    AN_OK
  }
}
