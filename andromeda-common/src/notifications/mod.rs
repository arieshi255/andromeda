//! Host-owned, bounded game-neutral notification service.
//!
//! Notifications are fixed records rather than chat projections.  The service
//! keeps independent cursors for host sessions and never calls plugin code on
//! the publication path.

mod ffi;

use crate::adapters::{AdapterEventDrain, InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND,
  AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AnHeader, AnStatus,
  notifications::{
    AN_NOTIFICATION_KIND_NAMESPACE_RESERVED, AN_NOTIFICATION_KIND_PRESENCE_NONE, AN_NOTIFICATION_KIND_PRESENCE_VALUE,
    AN_NOTIFICATION_PRESENCE_SOURCE_CHAT, AnNotificationKindV1, AnNotificationV1, AnNotificationsV1,
    NOTIFICATIONS_ABI_MAJOR, NOTIFICATIONS_ABI_MINOR, NOTIFICATIONS_MAX_RECORDS, NOTIFICATIONS_MAX_SESSIONS,
    NOTIFICATIONS_NAMESPACE
  }
};
use andromeda_native::support::Admission;
use std::{
  collections::{HashMap, VecDeque},
  ffi::c_void,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering}
  },
  thread::ThreadId
};

static NEXT_SERVICE_GENERATION: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct NotificationRecord {
  kind: AnNotificationKindV1,
  subject_id: u32,
  presence: u32,
  source_chat_generation: u64,
  source_chat_sequence: u64,
  sequence: u64
}

struct NotificationSession {
  id: u64,
  context: usize,
  lifecycle: Mutex<()>,
  owner_thread: Mutex<Option<ThreadId>>,
  active: AtomicBool,
  gate: Admission,
  cursor: Mutex<u64>
}

/// Bounded notification publisher and pull provider.
pub struct NotificationService {
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  service_generation: u64,
  busy_publications: AtomicU64,
  next_sequence: Mutex<u64>,
  records: Mutex<VecDeque<NotificationRecord>>,
  sessions: Mutex<HashMap<u64, Arc<NotificationSession>>>,
  owner: Weak<NotificationService>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: NOTIFICATIONS_ABI_MAJOR,
    minor: NOTIFICATIONS_ABI_MINOR
  }
}

fn next_generation() -> Result<u64, AnStatus> {
  NEXT_SERVICE_GENERATION
    .fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| value.checked_add(1))
    .map_err(|_| AN_STATUS_FAULT)
}

impl NotificationService {
  pub fn new(gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    let service_generation = next_generation()?;
    Ok(Arc::new_cyclic(|owner| Self {
      gate,
      access,
      service_generation,
      busy_publications: AtomicU64::new(0),
      next_sequence: Mutex::new(1),
      records: Mutex::new(VecDeque::with_capacity(NOTIFICATIONS_MAX_RECORDS)),
      sessions: Mutex::new(HashMap::new()),
      owner: owner.clone()
    }))
  }

  pub fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: NOTIFICATIONS_NAMESPACE.to_owned(),
      major: NOTIFICATIONS_ABI_MAJOR,
      provider: self.clone()
    }
  }

  /// Permanently closes publication and all interface resolution for this service.
  pub fn close(&self) {
    self.gate.close();
  }

  pub fn service_generation(&self) -> u64 {
    self.service_generation
  }

  pub fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    if id == 0 || context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let mut sessions = self.sessions.lock().map_err(|_| AN_STATUS_FAULT)?;
    let retired = sessions
      .values()
      .filter(|session| session.gate.is_closed() && session.gate.is_quiescent())
      .map(|session| session.context)
      .collect::<Vec<_>>();
    for old_context in retired {
      ffi::unbind(old_context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?)?;
    }
    sessions.retain(|_, session| !session.gate.is_closed() || !session.gate.is_quiescent());
    if let Some(old) = sessions.get(&id) {
      return if old.context == context && !old.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_REVOKED)
      };
    }
    if sessions.values().any(|session| session.context == context) {
      return Err(AN_STATUS_STALE);
    }
    if sessions.len() >= NOTIFICATIONS_MAX_SESSIONS {
      return Err(AN_STATUS_NOT_READY);
    }
    let session = Arc::new(NotificationSession {
      id,
      context,
      lifecycle: Mutex::new(()),
      owner_thread: Mutex::new(None),
      active: AtomicBool::new(false),
      gate: Admission::new(),
      cursor: Mutex::new(0)
    });
    sessions.insert(id, session.clone());
    if let Err(status) = ffi::bind(context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?) {
      if sessions.get(&id).is_some_and(|current| Arc::ptr_eq(current, &session)) {
        sessions.remove(&id);
      }
      return Err(status);
    }
    Ok(())
  }

  /// Assigns the owner thread and starts this session at the current tail.
  pub fn activate_session(&self, id: u64) -> AnStatus {
    let session = match self
      .sessions
      .lock()
      .ok()
      .and_then(|sessions| sessions.get(&id).cloned())
    {
      Some(session) => session,
      None => return AN_STATUS_REVOKED
    };
    let Ok(_lifecycle) = session.lifecycle.lock() else {
      return AN_STATUS_FAULT;
    };
    if self.gate.is_closed() || session.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    let current_thread = std::thread::current().id();
    let Ok(mut owner_thread) = session.owner_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    if let Some(owner) = *owner_thread {
      return if owner == current_thread { AN_OK } else { AN_STATUS_REVOKED };
    }
    let Ok(records) = self.records.lock() else {
      return AN_STATUS_FAULT;
    };
    let Ok(mut cursor) = session.cursor.lock() else {
      return AN_STATUS_FAULT;
    };
    *cursor = records.back().map_or_else(
      || self.next_sequence.lock().ok().map_or(1, |next| *next),
      |record| record.sequence.saturating_add(1)
    );
    *owner_thread = Some(current_thread);
    session.active.store(true, Ordering::Release);
    AN_OK
  }

  /// Moves an existing cached-pull cursor to the replacement serialized
  /// owner. The cursor, admission gate, and active state are untouched; this
  /// is routing only and never performs activation or starts a worker.
  pub fn rebind_session(&self, id: u64, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    let session = match self.sessions.try_lock() {
      Ok(sessions) => sessions.get(&id).cloned(),
      Err(_) => return AN_STATUS_NOT_READY
    };
    let Some(session) = session else { return AN_OK };
    if session.gate.is_closed() {
      return AN_OK;
    }
    let Ok(mut owner) = session.owner_thread.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    if owner.is_some_and(|selected| selected != previous && selected != replacement) {
      return AN_STATUS_NOT_READY;
    }
    // A pending, never-activated session has no owner to migrate. Do not
    // assign one here: doing so would resurrect it without activation.
    if owner.is_some() {
      *owner = Some(replacement);
    }
    AN_OK
  }

  pub fn close_session(&self, id: u64) {
    let session = self
      .sessions
      .lock()
      .ok()
      .and_then(|sessions| sessions.get(&id).cloned());
    if let Some(session) = session {
      let Ok(_lifecycle) = session.lifecycle.lock() else {
        return;
      };
      session.active.store(false, Ordering::Release);
      session.gate.close();
      if session.gate.is_quiescent() {
        if let Ok(owner) = self.owner.upgrade().ok_or(AN_STATUS_REVOKED) {
          let _ = ffi::unbind(session.context, owner);
        }
      }
    }
  }

  pub fn session_quiescent(&self, id: u64) -> bool {
    let session = self
      .sessions
      .lock()
      .ok()
      .and_then(|sessions| sessions.get(&id).cloned());
    let Some(session) = session else { return true };
    let quiet = session.gate.is_quiescent();
    if quiet && session.gate.is_closed() {
      if let Ok(owner) = self.owner.upgrade().ok_or(AN_STATUS_REVOKED) {
        let _ = ffi::unbind(session.context, owner);
      }
    }
    quiet
  }

  pub fn session_failure(&self, _id: u64) -> Option<AnStatus> {
    None
  }

  /// Publishes one fixed record and returns its stream sequence.
  pub fn publish(
    &self,
    kind: AnNotificationKindV1,
    subject_id: u32,
    source_chat: Option<(u64, u64)>
  ) -> Result<u64, AnStatus> {
    let _admitted = self.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    if kind.presence == AN_NOTIFICATION_KIND_PRESENCE_NONE {
      if kind.namespace != 0 || kind.value != 0 || kind.reserved != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
    } else if kind.presence != AN_NOTIFICATION_KIND_PRESENCE_VALUE ||
      kind.namespace == AN_NOTIFICATION_KIND_NAMESPACE_RESERVED ||
      kind.reserved != 0
    {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let (presence, source_chat_generation, source_chat_sequence) = match source_chat {
      Some((generation, sequence)) if generation != 0 && sequence != 0 => {
        (AN_NOTIFICATION_PRESENCE_SOURCE_CHAT, generation, sequence)
      }
      Some(_) => return Err(AN_STATUS_INVALID_ARGUMENT),
      None => (0, 0, 0)
    };
    let mut records = match self.records.try_lock() {
      Ok(records) => records,
      Err(_) => {
        self
          .busy_publications
          .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
            Some(count.saturating_add(1))
          })
          .ok();
        return Err(AN_STATUS_NOT_READY);
      }
    };
    let mut next = match self.next_sequence.try_lock() {
      Ok(next) => next,
      Err(_) => {
        self
          .busy_publications
          .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
            Some(count.saturating_add(1))
          })
          .ok();
        return Err(AN_STATUS_NOT_READY);
      }
    };
    let sequence = *next;
    *next = next.checked_add(1).ok_or(AN_STATUS_FAULT)?;
    if records.len() == NOTIFICATIONS_MAX_RECORDS {
      records.pop_front();
    }
    records.push_back(NotificationRecord {
      kind,
      subject_id,
      presence,
      source_chat_generation,
      source_chat_sequence,
      sequence
    });
    Ok(sequence)
  }

  pub fn busy_publications(&self) -> u64 {
    self.busy_publications.load(Ordering::Acquire)
  }

  pub fn pull(&self, context: *mut c_void, out: &mut AnNotificationV1) -> AnStatus {
    *out = AnNotificationV1 {
      header: header::<AnNotificationV1>(),
      ..Default::default()
    };
    let Ok(_admitted) = self.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    let session = match self.session_for(context) {
      Ok(session) => session,
      Err(status) => return status
    };
    if !session.active.load(Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(owner_thread) = session.owner_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    if *owner_thread != Some(std::thread::current().id()) {
      return AN_STATUS_REVOKED;
    }
    let Ok(_session_admitted) = session.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    let Ok(records) = self.records.lock() else {
      return AN_STATUS_FAULT;
    };
    let Ok(mut cursor) = session.cursor.lock() else {
      return AN_STATUS_FAULT;
    };
    let Some(first) = records.front() else {
      return AN_STATUS_NOT_FOUND;
    };
    let Some(record) = records.iter().find(|record| record.sequence >= *cursor) else {
      return AN_STATUS_NOT_FOUND;
    };
    let skipped = first.sequence.saturating_sub(*cursor);
    *out = AnNotificationV1 {
      header: header::<AnNotificationV1>(),
      kind: record.kind,
      subject_id: record.subject_id,
      presence: record.presence,
      source_chat_generation: record.source_chat_generation,
      source_chat_sequence: record.source_chat_sequence,
      service_generation: self.service_generation,
      sequence: record.sequence,
      skipped
    };
    *cursor = match record.sequence.checked_add(1) {
      Some(next) => next,
      None => return AN_STATUS_FAULT
    };
    AN_OK
  }

  fn session_for(&self, context: *mut c_void) -> Result<Arc<NotificationSession>, AnStatus> {
    let session = self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .values()
      .find(|session| session.context == context as usize)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)?;
    if self.access.validate(context)? != session.id || self.gate.is_closed() || session.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session)
  }
}

impl InterfaceProvider for NotificationService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let _admitted = self.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    self.session_for(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnNotificationsV1).cast()) }
  }
}

impl AdapterEventDrain for NotificationService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    self.bind_session(id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    self.activate_session(id)
  }
  fn close_session(&self, id: u64) {
    self.close_session(id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    self.session_quiescent(id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    self.session_failure(id)
  }
  fn rebind_session(&self, id: u64, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    self.rebind_session(id, previous, replacement)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{collections::HashMap, mem::MaybeUninit, sync::atomic::AtomicUsize, thread};

  struct Access(Mutex<HashMap<usize, u64>>);
  static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0x7000);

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

  fn context() -> usize {
    NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed)
  }
  fn fixture() -> (Arc<NotificationService>, Arc<Access>) {
    let access = Arc::new(Access(Mutex::new(HashMap::new())));
    let service = NotificationService::new(Admission::new(), access.clone()).unwrap();
    (service, access)
  }
  fn kind(value: u32) -> AnNotificationKindV1 {
    AnNotificationKindV1 {
      namespace: 1,
      value,
      presence: AN_NOTIFICATION_KIND_PRESENCE_VALUE,
      reserved: 0
    }
  }
  fn bind(service: &NotificationService, access: &Access, id: u64, context: usize) -> *mut c_void {
    access.0.lock().unwrap().insert(context, id);
    service.bind_session(id, context).unwrap();
    assert_eq!(service.activate_session(id), AN_OK);
    context as *mut c_void
  }

  #[test]
  fn publish_pull_copies_metadata_and_source_chat_relationship() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    assert_eq!(service.publish(kind(3), 42, Some((9, 17))), Ok(1));
    let mut record = AnNotificationV1::default();
    assert_eq!(service.pull(context, &mut record), AN_OK);
    assert_eq!(record.kind.value, 3);
    assert_eq!(record.subject_id, 42);
    assert_eq!(record.presence, AN_NOTIFICATION_PRESENCE_SOURCE_CHAT);
    assert_eq!((record.source_chat_generation, record.source_chat_sequence), (9, 17));
    assert!(record.service_generation > 0);
    assert_eq!((record.sequence, record.skipped), (1, 0));
  }

  #[test]
  fn sessions_have_independent_cursors_and_tail_activation() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, context());
    service.publish(kind(1), 1, None).unwrap();
    let second = bind(&service, &access, 2, context());
    service.publish(kind(2), 2, None).unwrap();
    let mut record = AnNotificationV1::default();
    assert_eq!(service.pull(first, &mut record), AN_OK);
    assert_eq!(record.sequence, 1);
    assert_eq!(service.pull(first, &mut record), AN_OK);
    assert_eq!(record.sequence, 2);
    assert_eq!(service.pull(second, &mut record), AN_OK);
    assert_eq!(record.sequence, 2);
    assert_eq!(service.pull(second, &mut record), AN_STATUS_NOT_FOUND);
  }

  #[test]
  fn overrun_reports_raw_skipped_records_and_rejection_is_not_publication() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    for value in 0..(NOTIFICATIONS_MAX_RECORDS + 2) {
      service.publish(kind(value as u32), value as u32, None).unwrap();
    }
    let mut record = AnNotificationV1::default();
    assert_eq!(service.pull(context, &mut record), AN_OK);
    assert_eq!((record.sequence, record.skipped), (3, 2));
    assert_eq!(service.publish(kind(0), 7, Some((1, 2))), Ok(131));
  }

  #[test]
  fn wrong_thread_and_revocation_fail_closed() {
    let (service, access) = fixture();
    let raw = context();
    let bound_context = bind(&service, &access, 1, raw);
    let bound_context = bound_context as usize;
    service.publish(kind(1), 1, None).unwrap();
    let worker = {
      let service = service.clone();
      thread::spawn(move || service.pull(bound_context as *mut c_void, &mut AnNotificationV1::default()))
    };
    assert_eq!(worker.join().unwrap(), AN_STATUS_REVOKED);
    service.close_session(1);
    assert_eq!(
      service.pull(bound_context as *mut c_void, &mut AnNotificationV1::default()),
      AN_STATUS_REVOKED
    );
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    service.close();
    assert_eq!(
      service.pull(context, &mut AnNotificationV1::default()),
      AN_STATUS_REVOKED
    );
  }

  #[test]
  fn cached_pull_cursor_moves_across_render_owners_without_reactivation() {
    let (service, access) = fixture();
    let raw = context();
    let pointer = bind(&service, &access, 1, raw);
    let owner_a = thread::current().id();
    service.publish(kind(1), 1, None).unwrap();
    let mut record = AnNotificationV1::default();
    assert_eq!(service.pull(pointer, &mut record), AN_OK);
    assert_eq!(record.sequence, 1);
    service.publish(kind(2), 2, None).unwrap();

    let service_b = service.clone();
    let b = thread::spawn(move || {
      let owner_b = thread::current().id();
      assert_eq!(service_b.rebind_session(1, owner_a, owner_b), AN_OK);
      let mut record = AnNotificationV1::default();
      assert_eq!(service_b.pull(raw as *mut c_void, &mut record), AN_OK);
      assert_eq!(record.sequence, 2);
      service_b.publish(kind(3), 3, None).unwrap();
      assert_eq!(service_b.rebind_session(1, owner_b, owner_a), AN_OK);
    });
    b.join().unwrap();
    assert_eq!(service.pull(pointer, &mut record), AN_OK);
    assert_eq!(record.sequence, 3);
  }

  #[test]
  fn rebinding_pending_session_does_not_activate_it() {
    let (service, access) = fixture();
    let raw = context();
    access.0.lock().unwrap().insert(raw, 1);
    service.bind_session(1, raw).unwrap();
    let previous = thread::current().id();
    let replacement = thread::spawn(thread::current).join().unwrap().id();
    assert_eq!(service.rebind_session(1, previous, replacement), AN_OK);
    assert_eq!(
      service.pull(raw as *mut c_void, &mut AnNotificationV1::default()),
      AN_STATUS_NOT_READY
    );
  }

  #[test]
  fn invalid_source_and_kind_metadata_are_rejected() {
    let (service, access) = fixture();
    bind(&service, &access, 1, context());
    assert_eq!(service.publish(kind(1), 1, None), Ok(1));
    assert_eq!(
      service.publish(kind(1), 1, Some((0, 0))),
      Err(AN_STATUS_INVALID_ARGUMENT)
    );
    let invalid = AnNotificationKindV1 {
      namespace: 0,
      ..kind(1)
    };
    assert_eq!(service.publish(invalid, 1, None), Err(AN_STATUS_INVALID_ARGUMENT));
    let absent = AnNotificationKindV1::default();
    assert_eq!(service.publish(absent, 1, None), Ok(2));
  }

  #[test]
  fn ffi_initializes_output_for_empty_pull_and_checks_capacity() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    ffi::bind(context as usize, service.clone()).unwrap();
    let mut output = MaybeUninit::<AnNotificationV1>::uninit();
    let status = unsafe {
      (ffi::TABLE.pull.unwrap())(
        context,
        output.as_mut_ptr(),
        std::mem::size_of::<AnNotificationV1>() as u32
      )
    };
    assert_eq!(status, AN_STATUS_NOT_FOUND);
    let output = unsafe { output.assume_init() };
    assert_eq!(output.header.major, NOTIFICATIONS_ABI_MAJOR);
    assert_eq!(
      output.header.struct_size as usize,
      std::mem::size_of::<AnNotificationV1>()
    );
    let mut output = AnNotificationV1::default();
    assert_eq!(
      unsafe { (ffi::TABLE.pull.unwrap())(context, &mut output, 1) },
      AN_STATUS_BUFFER_TOO_SMALL
    );
  }
}
