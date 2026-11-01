//! Shared session/slot ownership for synchronous callback services.
use crate::adapters::SessionAccess;
use andromeda_abi::{lifecycle::*, *};
use andromeda_native::support::{Admission, AdmissionGuard};
use std::{
  collections::BTreeMap,
  ffi::c_void,
  marker::PhantomData,
  rc::Rc,
  sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering}
  }
};

const LIMIT: usize = 128;
static NEXT_OWNER: AtomicU64 = AtomicU64::new(1);

/// Cheap source hint: open registrations, including not-yet-activated starts.
/// This is not callback admission; the registry still checks session and cutoff.
pub(crate) struct CallbackInterest(AtomicUsize);
impl CallbackInterest {
  pub fn new() -> Arc<Self> {
    Arc::new(Self(AtomicUsize::new(0)))
  }
  pub fn present(&self) -> bool {
    self.0.load(Ordering::Acquire) != 0
  }
}
struct InterestMembership {
  interest: Arc<CallbackInterest>,
  open: AtomicBool
}
impl InterestMembership {
  fn new(interest: Arc<CallbackInterest>) -> Self {
    interest.0.fetch_add(1, Ordering::Release);
    Self {
      interest,
      open: AtomicBool::new(true)
    }
  }
  fn close(&self) {
    if self.open.swap(false, Ordering::AcqRel) {
      self.interest.0.fetch_sub(1, Ordering::Release);
    }
  }
}
impl Drop for InterestMembership {
  fn drop(&mut self) {
    self.close();
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SubscriptionKey {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}
pub(crate) struct Registry<T> {
  tag: u64,
  generation: u64,
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  sessions: Mutex<BTreeMap<u64, Arc<Session<T>>>>,
  serial: AtomicU64
}
struct Session<T> {
  id: u64,
  context: usize,
  gate: Admission,
  active: AtomicBool,
  failure: AtomicI32,
  slots: Mutex<Vec<Slot<T>>>
}
struct Slot<T> {
  generation: u32,
  retired: bool,
  registration: Option<Arc<Registration<T>>>
}
pub(crate) struct Registration<T> {
  pub data: T,
  pub serial: u64,
  pub gate: Admission,
  interest: Option<InterestMembership>
}
impl<T> Registration<T> {
  pub fn close(&self) {
    self.gate.close();
    if let Some(interest) = &self.interest {
      interest.close();
    }
  }
}
pub(crate) struct Candidate<T> {
  pub context: usize,
  pub session_id: u64,
  pub registration: Arc<Registration<T>>,
  session: Arc<Session<T>>
}
pub(crate) struct CallbackLease {
  _owner: AdmissionGuard,
  session: Option<AdmissionGuard>,
  _registration: AdmissionGuard,
  _not_send: PhantomData<Rc<()>>
}
impl CallbackLease {
  /// Keep normal plugin stop deferred through native work which may consume a
  /// committed payload, without holding registration admission after its callback.
  pub fn take_session(&mut self) -> Option<AdmissionGuard> {
    self.session.take()
  }
}

impl<T> Registry<T> {
  pub fn new(tag: u64, gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Self, AnStatus> {
    if tag == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let generation = NEXT_OWNER
      .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
      .map_err(|_| AN_STATUS_FAULT)?;
    Ok(Self {
      tag,
      generation,
      gate,
      access,
      sessions: Mutex::new(BTreeMap::new()),
      serial: AtomicU64::new(1)
    })
  }
  pub fn generation(&self) -> u64 {
    self.generation
  }
  pub fn cutoff(&self) -> u64 {
    self.serial.load(Ordering::Acquire)
  }
  pub fn is_closed(&self) -> bool {
    self.gate.is_closed()
  }
  pub fn close_owner(&self) {
    self.gate.close();
  }
  fn session(&self, context: *mut c_void) -> Result<Arc<Session<T>>, AnStatus> {
    self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .values()
      .find(|s| s.context == context as usize)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)
  }
  pub fn validate(&self, context: *mut c_void) -> Result<(), AnStatus> {
    let session = self.session(context)?;
    if self.gate.is_closed() {
      return Err(AN_STATUS_NOT_READY);
    }
    if session.gate.is_closed() || self.access.validate(context)? != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(())
  }
  pub fn bind(&self, id: u64, context: usize, route: impl FnOnce() -> Result<(), AnStatus>) -> Result<(), AnStatus> {
    if id == 0 || context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let mut sessions = self.sessions.lock().map_err(|_| AN_STATUS_FAULT)?;
    if let Some(old) = sessions.get(&id) {
      return if old.context == context && !old.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_REVOKED)
      };
    }
    if sessions.values().any(|s| s.context == context) {
      return Err(AN_STATUS_STALE);
    }
    route()?;
    sessions.insert(
      id,
      Arc::new(Session {
        id,
        context,
        gate: Admission::new(),
        active: AtomicBool::new(false),
        failure: AtomicI32::new(AN_OK),
        slots: Mutex::new(
          (0..LIMIT)
            .map(|_| Slot {
              generation: 1,
              retired: false,
              registration: None
            })
            .collect()
        )
      })
    );
    Ok(())
  }
  pub fn activate(&self, id: u64) -> AnStatus {
    let Ok(sessions) = self.sessions.lock() else {
      return AN_STATUS_FAULT;
    };
    let Some(session) = sessions.get(&id) else {
      return AN_STATUS_REVOKED;
    };
    if session.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    session.active.store(true, Ordering::Release);
    AN_OK
  }
  fn close(&self, session: &Session<T>) {
    session.gate.close();
    if let Ok(slots) = session.slots.lock() {
      for r in slots.iter().filter_map(|s| s.registration.as_ref()) {
        r.close();
      }
    }
  }
  pub fn close_session(&self, id: u64) {
    let session = self.sessions.lock().ok().and_then(|s| s.get(&id).cloned());
    if let Some(session) = session {
      self.close(&session);
    }
  }
  pub fn quiescent(&self, id: u64) -> bool {
    self
      .sessions
      .lock()
      .is_ok_and(|s| s.get(&id).is_none_or(|s| s.gate.is_quiescent()))
  }
  pub fn failure(&self, id: u64) -> Option<AnStatus> {
    let Ok(sessions) = self.sessions.lock() else {
      return Some(AN_STATUS_FAULT);
    };
    sessions.get(&id).and_then(|s| {
      let status = s.failure.load(Ordering::Acquire);
      (status != AN_OK).then_some(status)
    })
  }
  pub fn register(&self, context: *mut c_void, data: T) -> Result<SubscriptionKey, AnStatus> {
    self.register_inner(context, data, None)
  }
  pub fn register_with_interest(
    &self,
    context: *mut c_void,
    data: T,
    interest: Arc<CallbackInterest>
  ) -> Result<SubscriptionKey, AnStatus> {
    self.register_inner(context, data, Some(interest))
  }
  pub(crate) fn registration(
    &self,
    context: *mut c_void,
    key: SubscriptionKey
  ) -> Result<Arc<Registration<T>>, AnStatus> {
    let session = self.session(context)?;
    if key.interface_tag != self.tag ||
      key.generation == 0 ||
      key.owner_generation != self.generation ||
      key.session_generation != session.id ||
      key.slot as usize >= LIMIT
    {
      return Err(if key.owner_generation != self.generation {
        AN_STATUS_STALE
      } else {
        AN_STATUS_INVALID_ARGUMENT
      });
    }
    let slots = session.slots.lock().map_err(|_| AN_STATUS_FAULT)?;
    let slot = &slots[key.slot as usize];
    if slot.generation != key.generation {
      return Err(AN_STATUS_STALE);
    }
    slot.registration.as_ref().cloned().ok_or(AN_STATUS_STALE)
  }
  fn register_inner(
    &self,
    context: *mut c_void,
    data: T,
    interest: Option<Arc<CallbackInterest>>
  ) -> Result<SubscriptionKey, AnStatus> {
    self.validate(context)?;
    let session = self.session(context)?;
    let _owner = self.gate.admit().map_err(|_| AN_STATUS_NOT_READY)?;
    let _session = session.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    let mut slots = session.slots.lock().map_err(|_| AN_STATUS_FAULT)?;
    if session.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    let index = slots
      .iter()
      .position(|s| !s.retired && s.registration.is_none())
      .ok_or(AN_STATUS_NOT_READY)?;
    let serial = self
      .serial
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_add(1))
      .map_err(|_| AN_STATUS_FAULT)?;
    let slot = &mut slots[index];
    slot.registration = Some(Arc::new(Registration {
      data,
      serial,
      gate: Admission::new(),
      interest: interest.map(InterestMembership::new)
    }));
    Ok(SubscriptionKey {
      interface_tag: self.tag,
      owner_generation: self.generation,
      session_generation: session.id,
      slot: index as u32,
      generation: slot.generation
    })
  }
  pub fn cleanup(
    &self,
    context: *mut c_void,
    key: SubscriptionKey,
    cancel: bool,
    release: bool
  ) -> Result<AnSubscriptionStateV1, AnStatus> {
    let session = self.session(context)?;
    if key.interface_tag != self.tag ||
      key.generation == 0 ||
      key.owner_generation == 0 ||
      key.session_generation == 0 ||
      key.slot as usize >= LIMIT
    {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if key.session_generation != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    if key.owner_generation != self.generation {
      return Err(AN_STATUS_STALE);
    }
    let mut slots = session.slots.lock().map_err(|_| AN_STATUS_FAULT)?;
    let slot = &mut slots[key.slot as usize];
    if slot.generation != key.generation {
      return Err(AN_STATUS_STALE);
    }
    let registration = slot.registration.as_ref().ok_or(AN_STATUS_STALE)?;
    if cancel || self.gate.is_closed() || session.gate.is_closed() {
      registration.close();
    }
    let closed = registration.gate.is_closed();
    let quiet = registration.gate.is_quiescent();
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
    Ok(AnSubscriptionStateV1 {
      header: AnHeader {
        struct_size: std::mem::size_of::<AnSubscriptionStateV1>() as u32,
        major: 1,
        minor: 0
      },
      flags: if closed { AN_SUBSCRIPTION_CLOSED } else { 0 } | if quiet { AN_SUBSCRIPTION_QUIESCENT } else { 0 }
    })
  }
  pub fn snapshot(&self, cutoff: u64, include: impl Fn(&T) -> bool) -> Result<Vec<Candidate<T>>, AnStatus> {
    let sessions = self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .values()
      .cloned()
      .collect::<Vec<_>>();
    let mut candidates = Vec::new();
    for session in sessions {
      if !session.active.load(Ordering::Acquire) || session.gate.is_closed() {
        continue;
      }
      let slots = session.slots.lock().map_err(|_| AN_STATUS_FAULT)?;
      for r in slots.iter().filter_map(|s| s.registration.as_ref()) {
        if r.serial < cutoff && !r.gate.is_closed() && include(&r.data) {
          candidates.push(Candidate {
            context: session.context,
            session_id: session.id,
            session: session.clone(),
            registration: r.clone()
          });
        }
      }
    }
    candidates.sort_by_key(|c| c.registration.serial);
    Ok(candidates)
  }
  pub fn admit(&self, candidate: &Candidate<T>) -> Result<CallbackLease, AnStatus> {
    let owner = self.gate.admit().map_err(|_| AN_STATUS_NOT_READY)?;
    let session = candidate.session.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    let registration = candidate.registration.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    if !self.can_commit(candidate) {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(CallbackLease {
      _owner: owner,
      session: Some(session),
      _registration: registration,
      _not_send: PhantomData
    })
  }
  pub fn can_commit(&self, candidate: &Candidate<T>) -> bool {
    !self.gate.is_closed() &&
      !candidate.session.gate.is_closed() &&
      self.access.validate(candidate.context as *mut c_void).ok() == Some(candidate.session_id)
  }
  pub fn fault(&self, candidate: &Candidate<T>, status: AnStatus) {
    if status == AN_OK {
      return;
    }
    candidate
      .session
      .failure
      .compare_exchange(AN_OK, status, Ordering::AcqRel, Ordering::Acquire)
      .ok();
    self.close(&candidate.session);
  }
}
