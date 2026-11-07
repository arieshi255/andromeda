//! Generic game command registration and synchronous dispatch.
//!
//! This service owns the process-wide command-name reservation in addition to
//! the normal session/registration admission registry.  It never holds either
//! registry mutex while entering plugin code.
mod ffi;

use crate::{
  adapters::{AdapterEventDrain, InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess},
  callbacks::{Registration, Registry, SubscriptionKey}
};
use andromeda_abi::{commands::*, lifecycle::AnSubscriptionStateV1, *};
use andromeda_native::support::Admission;
use std::{
  collections::HashMap,
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::{Arc, Mutex, Weak}
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandDispatchOutcome {
  Consumed,
  Unhandled
}

struct CommandRegistration {
  name: String,
  callback: AnCommandCallback,
  userdata: usize
}

struct NameReservation {
  registration: Arc<Registration<CommandRegistration>>
}

pub struct CommandService {
  registry: Registry<CommandRegistration>,
  owner: Weak<CommandService>,
  names: Mutex<HashMap<String, NameReservation>>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: COMMANDS_ABI_MAJOR,
    minor: COMMANDS_ABI_MINOR
  }
}

pub(crate) fn canonical_token(token: &[u8]) -> Result<String, AnStatus> {
  if token.is_empty() || token.len() > COMMANDS_MAX_TOKEN_LEN {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let mut canonical = Vec::with_capacity(token.len());
  for byte in token {
    if !byte.is_ascii_alphanumeric() && *byte != b'_' && *byte != b'-' {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    canonical.push(byte.to_ascii_lowercase());
  }
  if canonical == COMMANDS_RESERVED_TOKEN.as_bytes() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  // The byte predicate above proves UTF-8 and avoids accepting a visually
  // equivalent but non-canonical spelling.
  Ok(String::from_utf8(canonical).expect("canonical command token is ASCII"))
}

fn key_for(handle: AnCommandSubscription) -> SubscriptionKey {
  SubscriptionKey {
    interface_tag: handle.interface_tag,
    owner_generation: handle.owner_generation,
    session_generation: handle.session_generation,
    slot: handle.slot,
    generation: handle.generation
  }
}

fn handle_for(key: SubscriptionKey) -> AnCommandSubscription {
  AnCommandSubscription {
    interface_tag: key.interface_tag,
    owner_generation: key.owner_generation,
    session_generation: key.session_generation,
    slot: key.slot,
    generation: key.generation
  }
}

impl CommandService {
  pub fn new(gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    let registry = Registry::new(COMMANDS_TAG, gate, access)?;
    Ok(Arc::new_cyclic(|owner| Self {
      registry,
      owner: owner.clone(),
      names: Mutex::new(HashMap::new())
    }))
  }

  pub fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: COMMANDS_NAMESPACE.to_string(),
      major: COMMANDS_ABI_MAJOR,
      provider: self.clone()
    }
  }

  fn prune_names(&self) {
    if let Ok(mut names) = self.names.lock() {
      names.retain(|_, reservation| {
        !(reservation.registration.gate.is_closed() && reservation.registration.gate.is_quiescent())
      });
    }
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
    self.prune_names();
  }

  /// Revoke the provider owner without closing any particular plugin session.
  /// Cached tables still point at this service, so the owner gate must be
  /// closed explicitly when the route which publishes the table fails.
  pub fn close_owner(&self) {
    self.registry.close_owner();
    self.prune_names();
  }

  pub fn session_quiescent(&self, id: u64) -> bool {
    let quiet = self.registry.quiescent(id);
    self.prune_names();
    quiet
  }

  pub fn session_failure(&self, id: u64) -> Option<AnStatus> {
    self.registry.failure(id)
  }

  fn register(
    &self,
    context: *mut c_void,
    name: String,
    callback: AnCommandCallback,
    userdata: usize
  ) -> Result<AnCommandSubscription, AnStatus> {
    let name = canonical_token(name.as_bytes())?;
    // The name lock is held only while reserving a name and inserting a Rust
    // registration.  No plugin callback can run on this path.
    self.prune_names();
    let mut names = self.names.lock().map_err(|_| AN_STATUS_FAULT)?;
    if names.contains_key(&name) {
      return Err(AN_STATUS_AMBIGUOUS);
    }
    let data = CommandRegistration {
      name: name.clone(),
      callback,
      userdata
    };
    let key = self.registry.register(context, data)?;
    let registration = match self.registry.registration(context, key) {
      Ok(registration) => registration,
      Err(status) => {
        // A concurrent owner cannot invoke plugin code here.  Best effort
        // cleanup preserves the no-leaked-name/no-leaked-slot guarantee.
        let _ = self.registry.cleanup(context, key, true, true);
        return Err(status);
      }
    };
    names.insert(name, NameReservation { registration });
    Ok(handle_for(key))
  }

  fn cleanup(
    &self,
    context: *mut c_void,
    handle: AnCommandSubscription,
    cancel: bool,
    release: bool
  ) -> Result<AnSubscriptionStateV1, AnStatus> {
    let state = self.registry.cleanup(context, key_for(handle), cancel, release)?;
    self.prune_names();
    Ok(state)
  }

  /// Dispatch a normalized command token synchronously on the caller's native
  /// thread.  Adapter-owned source-prefix parsing must happen before this call.
  pub fn dispatch(&self, token: &str, arguments: &str) -> CommandDispatchOutcome {
    let Ok(token) = canonical_token(token.as_bytes()) else {
      return CommandDispatchOutcome::Unhandled;
    };
    let cutoff = self.registry.cutoff();
    let candidates = match self.registry.snapshot(cutoff, |data| data.name == token) {
      Ok(candidates) => candidates,
      Err(_) => return CommandDispatchOutcome::Unhandled
    };
    let Some(candidate) = candidates.into_iter().next() else {
      return CommandDispatchOutcome::Unhandled;
    };
    let Ok(_lease) = self.registry.admit(&candidate) else {
      return CommandDispatchOutcome::Unhandled;
    };
    let invocation = AnCommandInvocationV1 {
      header: header::<AnCommandInvocationV1>(),
      reserved: 0,
      token: AnStr {
        ptr: token.as_ptr(),
        len: token.len() as u64
      },
      arguments: AnStr {
        ptr: arguments.as_ptr(),
        len: arguments.len() as u64
      }
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
      let _callback_scope = crate::adapters::command_callback_scope_guard(candidate.session_id);
      unsafe {
        (candidate.registration.data.callback)(candidate.registration.data.userdata as *mut c_void, &invocation)
      }
    }))
    .unwrap_or(AN_STATUS_FAULT);
    if result != AN_OK {
      self.registry.fault(&candidate, result);
      return CommandDispatchOutcome::Unhandled;
    }
    if !self.registry.can_commit(&candidate) {
      return CommandDispatchOutcome::Unhandled;
    }
    CommandDispatchOutcome::Consumed
  }

  pub fn dispatch_normalized(&self, token: &str, arguments: &str) -> CommandDispatchOutcome {
    self.dispatch(token, arguments)
  }
}

impl InterfaceProvider for CommandService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.registry.validate(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnCommandsV1).cast()) }
  }
}

impl AdapterEventDrain for CommandService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    CommandService::bind_session(self, id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    CommandService::activate_session(self, id)
  }
  fn close_session(&self, id: u64) {
    CommandService::close_session(self, id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    CommandService::session_quiescent(self, id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    CommandService::session_failure(self, id)
  }
  /// Command callbacks are synchronous on their native caller thread and do
  /// not retain render-thread state; migration does not queue or restart them.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    AN_OK
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{
    collections::HashMap,
    sync::{
      Condvar, OnceLock,
      atomic::{AtomicBool, AtomicUsize, Ordering}
    },
    thread
  };

  struct Access(Mutex<HashMap<usize, u64>>);
  impl SessionAccess for Access {
    fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
      self
        .0
        .lock()
        .unwrap()
        .get(&(context as usize))
        .copied()
        .ok_or(AN_STATUS_REVOKED)
    }
  }

  fn fixture() -> (Arc<CommandService>, Arc<Access>) {
    let access = Arc::new(Access(Mutex::new(HashMap::new())));
    let service = CommandService::new(Admission::new(), access.clone()).unwrap();
    (service, access)
  }

  fn bind(service: &CommandService, access: &Access, id: u64, context: usize) -> *mut c_void {
    access.0.lock().unwrap().insert(context, id);
    let pointer = context as *mut c_void;
    service.bind_session(id, context).unwrap();
    pointer
  }

  unsafe extern "C" fn ok_callback(_: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
    AN_OK
  }

  #[test]
  fn pending_sessions_share_one_atomic_name_reservation() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, 0x101);
    let second = bind(&service, &access, 2, 0x102);
    service.register(first, "pending".to_string(), ok_callback, 0).unwrap();
    assert_eq!(
      service
        .register(second, "PENDING".to_string(), ok_callback, 0)
        .unwrap_err(),
      AN_STATUS_AMBIGUOUS
    );
    for reserved in ["andromeda", "ANDROMEDA", "AnDrOmEdA"] {
      assert_eq!(
        service
          .register(second, reserved.to_string(), ok_callback, 0)
          .unwrap_err(),
        AN_STATUS_INVALID_ARGUMENT
      );
    }
  }

  #[test]
  fn owner_close_revokes_cached_table_without_closing_unrelated_service() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, 0x10f);
    let table = service.interface_publication().provider.resolve(context).unwrap();
    let table = unsafe { &*(table.as_ptr() as *const AnCommandsV1) };

    let calls = AtomicUsize::new(0);
    unsafe extern "C" fn count_call(userdata: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
      unsafe { &*userdata.cast::<AtomicUsize>() }.fetch_add(1, Ordering::AcqRel);
      AN_OK
    }
    service
      .register(context, "working".into(), count_call, &calls as *const _ as usize)
      .unwrap();
    assert_eq!(service.activate_session(1), AN_OK);
    assert_eq!(service.dispatch("working", ""), CommandDispatchOutcome::Consumed);
    assert_eq!(calls.load(Ordering::Acquire), 1);

    service.close_owner();
    assert_eq!(service.dispatch("working", ""), CommandDispatchOutcome::Unhandled);
    assert_eq!(
      calls.load(Ordering::Acquire),
      1,
      "closed owner cannot invoke a previously live callback"
    );
    let later = bind(&service, &access, 2, 0x11f);
    assert_eq!(
      service.activate_session(2),
      AN_OK,
      "local owner closure must not fail mandatory activation"
    );
    assert!(matches!(service.resolve(later), Err(AN_STATUS_NOT_READY)));
    assert!(matches!(
      service.interface_publication().provider.resolve(context),
      Err(AN_STATUS_NOT_READY)
    ));
    let token = b"closed";
    let mut subscription = AnCommandSubscription::default();
    assert_eq!(
      unsafe {
        (table.register_command.unwrap())(
          context,
          AnStr {
            ptr: token.as_ptr(),
            len: token.len() as u64
          },
          Some(ok_callback),
          std::ptr::null_mut(),
          &mut subscription,
          std::mem::size_of::<AnCommandSubscription>() as u32
        )
      },
      AN_STATUS_NOT_READY
    );
    assert_eq!(service.dispatch("closed", ""), CommandDispatchOutcome::Unhandled);

    let (other, other_access) = fixture();
    let other_context = bind(&other, &other_access, 1, 0x110);
    other.activate_session(1);
    let other_table = other.interface_publication().provider.resolve(other_context).unwrap();
    let other_table = unsafe { &*(other_table.as_ptr() as *const AnCommandsV1) };
    let token = b"other";
    let mut other_subscription = AnCommandSubscription::default();
    assert_eq!(
      unsafe {
        (other_table.register_command.unwrap())(
          other_context,
          AnStr {
            ptr: token.as_ptr(),
            len: token.len() as u64
          },
          Some(ok_callback),
          std::ptr::null_mut(),
          &mut other_subscription,
          std::mem::size_of::<AnCommandSubscription>() as u32
        )
      },
      AN_OK
    );
    assert_eq!(other.dispatch("other", ""), CommandDispatchOutcome::Consumed);
  }

  #[test]
  fn concurrent_duplicate_registration_has_one_winner() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, 0x111) as usize;
    let second = bind(&service, &access, 2, 0x112) as usize;
    let a = service.clone();
    let b = service.clone();
    let left = thread::spawn(move || {
      a.register(first as *mut c_void, "race".to_string(), ok_callback, 0)
        .is_ok()
    });
    let right = thread::spawn(move || {
      b.register(second as *mut c_void, "RACE".to_string(), ok_callback, 0)
        .is_ok()
    });
    assert_ne!(left.join().unwrap(), right.join().unwrap());
  }

  struct Blocking {
    entered: AtomicBool,
    release: AtomicBool,
    wake: Condvar,
    lock: Mutex<()>
  }

  unsafe extern "C" fn blocking_callback(user: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
    let state = unsafe { &*(user as *const Blocking) };
    state.entered.store(true, Ordering::Release);
    state.wake.notify_all();
    let mut guard = state.lock.lock().unwrap();
    while !state.release.load(Ordering::Acquire) {
      guard = state.wake.wait(guard).unwrap();
    }
    AN_OK
  }

  #[test]
  fn closed_busy_names_are_retained_then_reusable_before_release() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, 0x121);
    let second = bind(&service, &access, 2, 0x122);
    let blocker = Arc::new(Blocking {
      entered: AtomicBool::new(false),
      release: AtomicBool::new(false),
      wake: Condvar::new(),
      lock: Mutex::new(())
    });
    let blocker_pointer = Arc::as_ptr(&blocker) as *mut c_void;
    let old = service
      .register(first, "busy".to_string(), blocking_callback, blocker_pointer as usize)
      .unwrap();
    service.activate_session(1);
    let running = {
      let service = service.clone();
      thread::spawn(move || service.dispatch("busy", ""))
    };
    while !blocker.entered.load(Ordering::Acquire) {
      thread::yield_now();
    }
    service.close_session(1);
    assert_eq!(
      service
        .register(second, "busy".to_string(), ok_callback, 0)
        .unwrap_err(),
      AN_STATUS_AMBIGUOUS
    );
    blocker.release.store(true, Ordering::Release);
    blocker.wake.notify_all();
    assert_eq!(running.join().unwrap(), CommandDispatchOutcome::Unhandled);
    assert!(service.session_quiescent(1));
    let replacement = service.register(second, "busy".to_string(), ok_callback, 0).unwrap();
    assert_ne!(old.session_generation, replacement.session_generation);
  }

  struct Reentrant {
    service: OnceLock<Arc<CommandService>>,
    calls: AtomicUsize
  }

  unsafe extern "C" fn reentrant_callback(user: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
    let state = unsafe { &*(user as *const Reentrant) };
    if state.calls.fetch_add(1, Ordering::AcqRel) == 0 {
      assert_eq!(
        state.service.get().unwrap().dispatch("inner", "x"),
        CommandDispatchOutcome::Consumed
      );
    }
    AN_OK
  }

  #[test]
  fn dispatch_is_reentrant_and_faults_on_callback_failure() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, 0x131);
    service.activate_session(1);
    let reentrant = Box::new(Reentrant {
      service: OnceLock::new(),
      calls: AtomicUsize::new(0)
    });
    let pointer = (&*reentrant) as *const Reentrant as *mut c_void;
    service
      .register(context, "outer".to_string(), reentrant_callback, pointer as usize)
      .unwrap();
    service.register(context, "InNeR".to_string(), ok_callback, 0).unwrap();
    assert!(reentrant.service.set(service.clone()).is_ok());
    assert_eq!(
      service.dispatch_normalized("outer", "arg"),
      CommandDispatchOutcome::Consumed
    );
    assert_eq!(service.dispatch("INNER", "case"), CommandDispatchOutcome::Consumed);

    unsafe extern "C" fn fail_callback(_: *mut c_void, _: *const AnCommandInvocationV1) -> AnStatus {
      AN_STATUS_FAULT
    }
    service
      .register(context, "fails".to_string(), fail_callback, 0)
      .unwrap();
    assert_eq!(service.dispatch("fails", ""), CommandDispatchOutcome::Unhandled);
    assert_eq!(service.session_failure(1), Some(AN_STATUS_FAULT));
    assert_eq!(service.dispatch("outer", ""), CommandDispatchOutcome::Unhandled);
  }

  #[test]
  fn failed_or_stopped_session_does_not_permanently_leak_name() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, 0x141);
    let second = bind(&service, &access, 2, 0x142);
    let third = bind(&service, &access, 3, 0x143);
    let stale = service.register(first, "stale".to_string(), ok_callback, 0).unwrap();
    service.close_session(1);
    assert!(service.session_quiescent(1));
    let replacement = service.register(second, "stale".to_string(), ok_callback, 0).unwrap();
    assert_ne!(stale, replacement);
    assert!(service.cleanup(first, stale, false, true).is_ok());
    assert_eq!(
      service
        .register(third, "STALE".to_string(), ok_callback, 0)
        .unwrap_err(),
      AN_STATUS_AMBIGUOUS
    );
    let mut stale_handle = stale;
    stale_handle.generation = stale_handle.generation.saturating_add(1);
    assert!(matches!(
      service.cleanup(first, stale_handle, false, true),
      Err(AN_STATUS_STALE)
    ));
  }
}
