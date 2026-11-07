use std::{
  collections::HashMap,
  ffi::c_void,
  mem::size_of,
  panic::{catch_unwind, AssertUnwindSafe},
  sync::atomic::{AtomicBool, Ordering},
  sync::{Arc, Mutex, OnceLock}
};

use andromeda_abi::ui_actions::{
  AnUiActionFn, AnUiActionsV1, UI_ACTIONS_ABI_MAJOR, UI_ACTIONS_ABI_MINOR, UI_ACTIONS_NAMESPACE
};
use andromeda_abi::{
  AnHeader, AnStatus, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY, AN_STATUS_REVOKED
};
use andromeda_common::adapters::{InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess};

use super::model::Session;

struct Registration {
  context: usize,
  callbacks: Mutex<(Option<AnUiActionFn>, Option<AnUiActionFn>, usize)>,
  gate: ActionGate,
  active: AtomicBool
}

const ACTION_CLOSED: usize = 1usize << (usize::BITS - 1);
const ACTION_COUNT: usize = !ACTION_CLOSED;

#[derive(Default)]
struct ActionGate(std::sync::atomic::AtomicUsize);

struct ActionGuard<'a>(&'a ActionGate);

impl ActionGate {
  fn admit(&self) -> Result<ActionGuard<'_>, ()> {
    let mut state = self.0.load(Ordering::Acquire);
    loop {
      if state & ACTION_CLOSED != 0 || state & ACTION_COUNT == ACTION_COUNT {
        return Err(());
      }
      match self
        .0
        .compare_exchange_weak(state, state + 1, Ordering::Acquire, Ordering::Acquire)
      {
        Ok(_) => return Ok(ActionGuard(self)),
        Err(next) => state = next
      }
    }
  }
  fn close(&self) {
    self.0.fetch_or(ACTION_CLOSED, Ordering::AcqRel);
  }
  fn is_closed(&self) -> bool {
    self.0.load(Ordering::Acquire) & ACTION_CLOSED != 0
  }
  fn is_quiescent(&self) -> bool {
    self.0.load(Ordering::Acquire) & ACTION_COUNT == 0
  }
}

impl Drop for ActionGuard<'_> {
  fn drop(&mut self) {
    self.0 .0.fetch_sub(1, Ordering::Release);
  }
}

pub(crate) struct UiActionsService {
  access: Arc<dyn SessionAccess>,
  registrations: Mutex<HashMap<u64, Arc<Registration>>>
}

static SERVICE: OnceLock<Arc<UiActionsService>> = OnceLock::new();

#[cfg(test)]
static FAIL_NEXT_BIND: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
pub(crate) fn fail_next_bind_for_test() {
  FAIL_NEXT_BIND.store(true, Ordering::Release);
}

pub(crate) fn service(access: Arc<dyn SessionAccess>) -> Arc<UiActionsService> {
  SERVICE
    .get_or_init(|| {
      Arc::new(UiActionsService {
        access,
        registrations: Mutex::new(HashMap::new())
      })
    })
    .clone()
}

pub(crate) fn interface_publication() -> InterfacePublication {
  InterfacePublication {
    namespace: UI_ACTIONS_NAMESPACE.to_owned(),
    major: UI_ACTIONS_ABI_MAJOR,
    provider: service(super::session::session_access())
  }
}

impl UiActionsService {
  pub(crate) fn bind_session(&self, session: &Session) -> Result<(), AnStatus> {
    #[cfg(test)]
    if FAIL_NEXT_BIND.swap(false, Ordering::AcqRel) {
      return Err(AN_STATUS_FAULT);
    }
    let registration = Arc::new(Registration {
      context: session.context_addr,
      callbacks: Mutex::new((None, None, 0)),
      gate: ActionGate::default(),
      active: AtomicBool::new(false)
    });
    let mut registrations = self.registrations.lock().map_err(|_| AN_STATUS_FAULT)?;
    if registrations.contains_key(&session.id) {
      return Err(andromeda_abi::AN_STATUS_STALE);
    }
    registrations.insert(session.id, registration);
    Ok(())
  }

  pub(crate) fn activate_session(&self, id: u64) -> AnStatus {
    let Some(registration) = self.registrations.lock().ok().and_then(|items| items.get(&id).cloned()) else {
      return AN_STATUS_REVOKED;
    };
    registration.active.store(true, Ordering::Release);
    AN_OK
  }

  pub(crate) fn close_session(&self, id: u64) {
    if let Some(registration) = self.registrations.lock().ok().and_then(|items| items.get(&id).cloned()) {
      registration.active.store(false, Ordering::Release);
      registration.gate.close();
    }
  }

  pub(crate) fn session_quiescent(&self, id: u64) -> bool {
    self
      .registrations
      .lock()
      .ok()
      .and_then(|items| items.get(&id).cloned())
      .is_none_or(|registration| registration.gate.is_quiescent())
  }

  fn register(
    &self,
    context: *mut c_void,
    main: Option<AnUiActionFn>,
    config: Option<AnUiActionFn>,
    user: *mut c_void
  ) -> Result<(), AnStatus> {
    if main.is_none() && config.is_none() || user.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let session_id = self.access.validate(context)?;
    let registration = self
      .registrations
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .get(&session_id)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)?;
    if registration.context != context as usize || registration.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    if registration.active.load(Ordering::Acquire) {
      return Err(andromeda_abi::AN_STATUS_STALE);
    }
    // Registration happens once during start, before activation. Do not permit
    // a later call to replace callback userdata while a dispatch may exist.
    let mut callbacks = registration.callbacks.lock().map_err(|_| AN_STATUS_FAULT)?;
    if callbacks.0.is_some() || callbacks.1.is_some() {
      return Err(andromeda_abi::AN_STATUS_STALE);
    }
    *callbacks = (main, config, user as usize);
    Ok(())
  }

  pub(crate) fn capabilities(&self, id: u64) -> (bool, bool) {
    self
      .registrations
      .lock()
      .ok()
      .and_then(|items| items.get(&id).cloned())
      .map_or((false, false), |registration| {
        registration.callbacks.lock().map_or((false, false), |callbacks| {
          (callbacks.0.is_some(), callbacks.1.is_some())
        })
      })
  }

  pub(crate) fn dispatch(&self, id: u64, main: bool, frame: u64, scope: u64) -> AnStatus {
    let Some(registration) = self.registrations.lock().ok().and_then(|items| items.get(&id).cloned()) else {
      return AN_STATUS_REVOKED;
    };
    if !registration.active.load(Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(_admission) = registration.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    if !registration.active.load(Ordering::Acquire) {
      return AN_STATUS_REVOKED;
    }
    let callbacks = match registration.callbacks.lock() {
      Ok(callbacks) => *callbacks,
      Err(_) => return AN_STATUS_FAULT
    };
    let callback = if main { callbacks.0 } else { callbacks.1 };
    let Some(callback) = callback else {
      return AN_STATUS_NOT_READY;
    };
    catch_unwind(AssertUnwindSafe(|| unsafe {
      callback(frame, scope, callbacks.2 as *mut c_void)
    }))
    .unwrap_or(AN_STATUS_FAULT)
  }
}

impl InterfaceProvider for UiActionsService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.access.validate(context)?;
    unsafe { InterfaceTable::from_raw((&TABLE as *const AnUiActionsV1).cast()) }
  }
}

fn owner(context: *mut c_void) -> Result<Arc<UiActionsService>, AnStatus> {
  let service = SERVICE.get().cloned().ok_or(AN_STATUS_REVOKED)?;
  service.access.validate(context)?;
  Ok(service)
}

unsafe extern "C" fn register_actions(
  context: *mut c_void,
  main: Option<AnUiActionFn>,
  config: Option<AnUiActionFn>,
  user: *mut c_void
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    owner(context)?.register(context, main, config, user)
  }))
  .unwrap_or(Err(AN_STATUS_FAULT))
  .map_or_else(|status| status, |_| AN_OK)
}

static TABLE: AnUiActionsV1 = AnUiActionsV1 {
  header: AnHeader {
    struct_size: size_of::<AnUiActionsV1>() as u32,
    major: UI_ACTIONS_ABI_MAJOR,
    minor: UI_ACTIONS_ABI_MINOR
  },
  register_actions: Some(register_actions)
};

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashMap;
  use std::sync::atomic::AtomicU32;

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

  static CALLS: AtomicU32 = AtomicU32::new(0);
  static MAIN_CALLS: AtomicU32 = AtomicU32::new(0);
  static CONFIG_CALLS: AtomicU32 = AtomicU32::new(0);
  static TEST_LOCK: Mutex<()> = Mutex::new(());
  unsafe extern "C" fn callback(_: u64, _: u64, _: *mut c_void) -> AnStatus {
    CALLS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }
  unsafe extern "C" fn failing_callback(_: u64, _: u64, _: *mut c_void) -> AnStatus {
    CALLS.fetch_add(1, Ordering::Relaxed);
    andromeda_abi::AN_STATUS_FAULT
  }
  unsafe extern "C" fn main_callback(_: u64, _: u64, _: *mut c_void) -> AnStatus {
    MAIN_CALLS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }
  unsafe extern "C" fn config_callback(_: u64, _: u64, _: *mut c_void) -> AnStatus {
    CONFIG_CALLS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  fn fixture() -> (UiActionsService, Arc<Access>, u64, *mut c_void) {
    let access = Arc::new(Access(Mutex::new(HashMap::new())));
    let context = 0x1234usize as *mut c_void;
    let id = 7;
    access.0.lock().unwrap().insert(context as usize, id);
    let service = UiActionsService {
      access: access.clone(),
      registrations: Mutex::new(HashMap::new())
    };
    service.registrations.lock().unwrap().insert(
      id,
      Arc::new(Registration {
        context: context as usize,
        callbacks: Mutex::new((None, None, 0)),
        gate: ActionGate::default(),
        active: AtomicBool::new(false)
      })
    );
    (service, access, id, context)
  }

  #[test]
  fn positive_dispatch_and_capability_inventory() {
    let _lock = TEST_LOCK.lock().unwrap();
    CALLS.store(0, Ordering::Relaxed);
    let (service, _access, id, context) = fixture();
    service
      .register(context, Some(callback), None, 1usize as *mut c_void)
      .unwrap();
    assert_eq!(service.capabilities(id), (true, false));
    assert_eq!(service.activate_session(id), AN_OK);
    assert_eq!(service.dispatch(id, true, 11, 22), AN_OK);
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(service.dispatch(id, false, 11, 22), AN_STATUS_NOT_READY);
  }

  #[test]
  fn main_and_config_callbacks_are_separate_capabilities() {
    let _lock = TEST_LOCK.lock().unwrap();
    MAIN_CALLS.store(0, Ordering::Relaxed);
    CONFIG_CALLS.store(0, Ordering::Relaxed);
    let (service, _access, id, context) = fixture();
    service
      .register(
        context,
        Some(main_callback),
        Some(config_callback),
        1usize as *mut c_void
      )
      .unwrap();
    assert_eq!(service.capabilities(id), (true, true));
    service.activate_session(id);
    assert_eq!(service.dispatch(id, true, 1, 2), AN_OK);
    assert_eq!(service.dispatch(id, false, 1, 2), AN_OK);
    assert_eq!(MAIN_CALLS.load(Ordering::Relaxed), 1);
    assert_eq!(CONFIG_CALLS.load(Ordering::Relaxed), 1);
  }

  #[test]
  fn absent_handler_and_revocation_do_not_call_plugin() {
    let _lock = TEST_LOCK.lock().unwrap();
    CALLS.store(0, Ordering::Relaxed);
    let (service, _access, id, context) = fixture();
    service
      .register(context, None, Some(callback), 1usize as *mut c_void)
      .unwrap();
    service.activate_session(id);
    assert_eq!(service.dispatch(id, true, 1, 2), AN_STATUS_NOT_READY);
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
    service.close_session(id);
    assert_eq!(service.dispatch(id, false, 1, 2), AN_STATUS_NOT_READY);
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
  }

  #[test]
  fn callback_fault_is_reported_and_quarantine_can_close_admission() {
    let _lock = TEST_LOCK.lock().unwrap();
    CALLS.store(0, Ordering::Relaxed);
    let (service, _access, id, context) = fixture();
    service
      .register(context, Some(failing_callback), None, 1usize as *mut c_void)
      .unwrap();
    service.activate_session(id);
    assert_eq!(service.dispatch(id, true, 1, 2), andromeda_abi::AN_STATUS_FAULT);
    service.close_session(id);
    assert_eq!(service.dispatch(id, true, 1, 2), AN_STATUS_NOT_READY);
    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
  }

  #[test]
  fn registration_after_activation_is_rejected() {
    let _lock = TEST_LOCK.lock().unwrap();
    let (service, _access, id, context) = fixture();
    service.activate_session(id);
    assert_eq!(
      service
        .register(context, Some(callback), None, 1usize as *mut c_void)
        .unwrap_err(),
      andromeda_abi::AN_STATUS_STALE
    );
  }
}
