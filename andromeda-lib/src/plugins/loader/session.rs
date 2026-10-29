use std::{ffi::c_void, mem::size_of, sync::Arc};

use andromeda_abi::{ABI_MAJOR, ABI_MINOR, AN_STATUS_REVOKED, AnHeader, AnHostV1, AnRuntimeV1, AnStatus, AnStr};
use andromeda_common::lifecycle::LifecycleRuntime;

use super::{
  interfaces::{host_log, host_query},
  model::*
};

struct SessionBridge;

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
  let session = Arc::new(Session {
    id,
    revoked: AtomicBool::new(false),
    context_addr: context as *mut SessionContext as usize,
    host_addr: host as *mut AnHostV1 as usize,
    runtime_addr: runtime as *mut AnRuntimeV1 as usize,
    lifecycle,
    event_drain,
    lifecycle_interest: AtomicBool::new(false),
    owner: Mutex::new(None)
  });
  lock_sessions().insert(session.context_addr, session.clone());
  Ok(session)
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
