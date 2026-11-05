//! Session-bound delivery for copied FFXIV condition observations.
mod ffi;
mod pass;
#[cfg(test)]
mod tests;

use super::condition_stream::{ConditionStream, ConditionSubscription, Poll, SubscribeError};
use andromeda_abi::{
  lifecycle::{AN_SUBSCRIPTION_CLOSED, AN_SUBSCRIPTION_QUIESCENT, AnSubscriptionStateV1},
  *
};
use andromeda_common::adapters::{
  AdapterEventDrain, AdapterEventPass, InterfaceProvider, InterfaceTable, SessionAccess
};
use andromeda_ffxiv_api::condition::*;
use andromeda_native::support::Admission;
use std::{
  collections::BTreeMap,
  ffi::c_void,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering}
  },
  thread::ThreadId
};

const LIMIT: usize = 128;
type Handle = AnFfxivConditionSubscription;

pub(crate) struct Service {
  generation: u64,
  stream: Arc<ConditionStream>,
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  owner: Weak<Service>,
  state: Mutex<Owner>,
  serial: AtomicU64,
  dispatching: AtomicBool,
  thread: Mutex<Option<ThreadId>>
}
struct Owner {
  sessions: BTreeMap<u64, Arc<Session>>,
  cursor: usize
}
struct Session {
  id: u64,
  context: usize,
  gate: Admission,
  state: Mutex<SessionState>
}
struct SessionState {
  active: bool,
  closed: bool,
  cursor: usize,
  slots: Vec<Slot>
}
struct Slot {
  generation: u32,
  retired: bool,
  registration: Option<Arc<Registration>>
}
struct Registration {
  callback: AnFfxivConditionCallback,
  userdata: usize,
  slot: u32,
  generation: u32,
  serial: u64,
  gate: Admission,
  subscription: Mutex<ConditionSubscription>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: CONDITION_ABI_MAJOR,
    minor: CONDITION_ABI_MINOR
  }
}

impl Service {
  pub(crate) fn new(
    stream: Arc<ConditionStream>,
    gate: Admission,
    access: Arc<dyn SessionAccess>
  ) -> Result<Arc<Self>, AnStatus> {
    // The producer owns the stream generation. Reusing it here keeps handle
    // identity and every copied event on the same owner boundary.
    let generation = stream.snapshot().owner_generation;
    if generation == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    Ok(Arc::new_cyclic(|owner| Self {
      generation,
      stream,
      gate,
      access,
      owner: owner.clone(),
      state: Mutex::new(Owner {
        sessions: BTreeMap::new(),
        cursor: 0
      }),
      serial: AtomicU64::new(1),
      dispatching: AtomicBool::new(false),
      thread: Mutex::new(None)
    }))
  }

  fn session(&self, context: *mut c_void) -> Result<Arc<Session>, AnStatus> {
    self
      .state
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .sessions
      .values()
      .find(|session| session.context == context as usize)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)
  }

  fn live(&self, context: *mut c_void) -> Result<Arc<Session>, AnStatus> {
    let session = self.session(context)?;
    if self.gate.is_closed() || self.stream.snapshot().flags & SNAPSHOT_PRODUCER_READY == 0 {
      return Err(AN_STATUS_NOT_READY);
    }
    if session.gate.is_closed() || self.access.validate(context)? != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session)
  }

  fn subscribe(
    &self,
    context: *mut c_void,
    callback: AnFfxivConditionCallback,
    userdata: usize
  ) -> Result<(Handle, AnFfxivConditionSnapshotV1), AnStatus> {
    let session = self.live(context)?;
    let _owner = self.gate.admit().map_err(|_| AN_STATUS_NOT_READY)?;
    let mut state = session.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    if state.closed {
      return Err(AN_STATUS_REVOKED);
    }
    let index = state
      .slots
      .iter()
      .position(|slot| !slot.retired && slot.registration.is_none())
      .ok_or(AN_STATUS_NOT_READY)?;
    // ConditionStream::subscribe captures its cursor and snapshot under one
    // stream lock. No producer sample can be placed between these values.
    let (subscription, snapshot) = self
      .stream
      .subscribe()
      .map_err(|SubscribeError::Closed| AN_STATUS_NOT_READY)?;
    let serial = self
      .serial
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| value.checked_add(1))
      .map_err(|_| AN_STATUS_FAULT)?;
    let slot = &mut state.slots[index];
    let generation = slot.generation;
    slot.registration = Some(Arc::new(Registration {
      callback,
      userdata,
      slot: index as u32,
      generation,
      serial,
      gate: Admission::new(),
      subscription: Mutex::new(subscription)
    }));
    Ok((
      Handle {
        interface_tag: CONDITION_TAG,
        owner_generation: self.generation,
        session_generation: session.id,
        slot: index as u32,
        generation
      },
      snapshot
    ))
  }

  fn validate_handle(&self, session: &Session, handle: Handle) -> Result<(), AnStatus> {
    if handle.interface_tag != CONDITION_TAG ||
      handle.generation == 0 ||
      handle.owner_generation == 0 ||
      handle.session_generation == 0 ||
      handle.slot as usize >= LIMIT
    {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if handle.session_generation != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    if handle.owner_generation != self.generation {
      return Err(AN_STATUS_STALE);
    }
    Ok(())
  }

  fn cleanup(
    &self,
    context: *mut c_void,
    handle: Handle,
    cancel: bool,
    release: bool
  ) -> Result<AnSubscriptionStateV1, AnStatus> {
    // Owned cleanup deliberately does not require SessionAccess/provider.
    let session = self.session(context)?;
    self.validate_handle(&session, handle)?;
    let mut state = session.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    let slot = &mut state.slots[handle.slot as usize];
    if slot.generation != handle.generation {
      return Err(AN_STATUS_STALE);
    }
    let registration = slot.registration.as_ref().ok_or(AN_STATUS_STALE)?;
    if cancel ||
      self.gate.is_closed() ||
      session.gate.is_closed() ||
      self.stream.snapshot().flags & SNAPSHOT_PRODUCER_READY == 0
    {
      registration.gate.close();
    }
    let closed = registration.gate.is_closed();
    let quiet = registration.gate.is_quiescent();
    let result = AnSubscriptionStateV1 {
      header: AnHeader {
        struct_size: std::mem::size_of::<AnSubscriptionStateV1>() as u32,
        major: 1,
        minor: 0
      },
      flags: if closed { AN_SUBSCRIPTION_CLOSED } else { 0 } | if quiet { AN_SUBSCRIPTION_QUIESCENT } else { 0 }
    };
    if release {
      if !closed || !quiet {
        return Err(AN_STATUS_NOT_READY);
      }
      slot.registration = None;
      if let Some(next) = slot.generation.checked_add(1) {
        slot.generation = next;
      } else {
        slot.retired = true;
      }
    }
    Ok(result)
  }

  fn close(&self, session: &Session) {
    session.gate.close();
    if let Ok(mut state) = session.state.lock() {
      state.closed = true;
      for slot in &state.slots {
        if let Some(registration) = &slot.registration {
          registration.gate.close();
        }
      }
    }
  }
}

impl InterfaceProvider for Service {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.live(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnFfxivConditionV1).cast()) }
  }
}

impl AdapterEventDrain for Service {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    if id == 0 || context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let mut owner = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    if let Some(session) = owner.sessions.get(&id) {
      return if session.context == context && !session.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_REVOKED)
      };
    }
    if owner.sessions.values().any(|session| session.context == context) {
      return Err(AN_STATUS_STALE);
    }
    ffi::bind(context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?)?;
    let slots = (0..LIMIT)
      .map(|_| Slot {
        generation: 1,
        retired: false,
        registration: None
      })
      .collect();
    owner.sessions.insert(
      id,
      Arc::new(Session {
        id,
        context,
        gate: Admission::new(),
        state: Mutex::new(SessionState {
          active: false,
          closed: false,
          cursor: 0,
          slots
        })
      })
    );
    Ok(())
  }

  fn activate_session(&self, id: u64) -> AnStatus {
    let Ok(owner) = self.state.lock() else {
      return AN_STATUS_FAULT;
    };
    let Some(session) = owner.sessions.get(&id) else {
      return AN_STATUS_REVOKED;
    };
    let Ok(mut state) = session.state.lock() else {
      return AN_STATUS_FAULT;
    };
    if state.closed {
      return AN_STATUS_REVOKED;
    }
    state.active = true;
    AN_OK
  }

  fn close_session(&self, id: u64) {
    let session = self
      .state
      .lock()
      .ok()
      .and_then(|state| state.sessions.get(&id).cloned());
    if let Some(session) = session {
      self.close(&session);
    }
  }

  fn session_quiescent(&self, id: u64) -> bool {
    self.state.lock().is_ok_and(|state| {
      state
        .sessions
        .get(&id)
        .is_none_or(|session| session.gate.is_quiescent())
    })
  }

  fn rebind_session(&self, id: u64, previous: std::thread::ThreadId, replacement: std::thread::ThreadId) -> AnStatus {
    pass::rebind(self, id, previous, replacement)
  }

  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    pass::begin(self)
  }
}
