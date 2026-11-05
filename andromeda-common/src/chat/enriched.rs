//! Opt-in, game-neutral enriched chat transport.
//!
//! This service is intentionally independent of [`super::ChatService`].  The
//! latter remains the stable UTF-8 `game.chat` v1 stream; this module carries
//! bounded owned binary spans and is published only when a host composition
//! explicitly installs its interface publication.

use super::*;
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND,
  AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AnHeader, AnStatus,
  chat::{
    AN_CHAT_ENCODING_OPAQUE_SESTRING, AN_CHAT_ENCODING_UTF8, AN_CHAT_KIND_NAMESPACE_RESERVED,
    AN_CHAT_KIND_PROVENANCE_MAX, AN_ENRICHED_CHAT_PRESENCE_MESSAGE, AN_ENRICHED_CHAT_PRESENCE_SENDER,
    AnEnrichedChatEventV1, AnEnrichedChatKindV1, ENRICHED_CHAT_ABI_MAJOR, ENRICHED_CHAT_ABI_MINOR,
    ENRICHED_CHAT_MAX_BINARY_BYTES, ENRICHED_CHAT_MAX_RECORDS, ENRICHED_CHAT_MAX_SESSIONS, ENRICHED_CHAT_NAMESPACE
  }
};
use std::{
  collections::{HashMap, VecDeque},
  ffi::c_void,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering}
  },
  thread::ThreadId
};

mod ffi;

static NEXT_SERVICE_GENERATION: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Eq, PartialEq)]
struct EnrichedRecord {
  kind: AnEnrichedChatKindV1,
  presence: u32,
  sender_encoding: u32,
  sender: Vec<u8>,
  message_encoding: u32,
  message: Vec<u8>,
  sequence: u64
}

/// An owned enriched-chat record for adapter-side processing.
///
/// The byte spans are copied while the service ring lock is held. They are
/// intentionally left encoded; a decoder may inspect them after `drain`
/// returns without holding any service lock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnrichedChatSnapshot {
  pub kind: AnEnrichedChatKindV1,
  pub presence: u32,
  pub sender_encoding: u32,
  pub sender: Vec<u8>,
  pub message_encoding: u32,
  pub message: Vec<u8>,
  pub service_generation: u64,
  pub sequence: u64,
  pub skipped: u64
}

/// Adapter-owned reader independent from plugin session cursors.
///
/// Construction does not capture a thread. The owner must call
/// [`Self::activate_on_render`] from its render thread, after which `drain` is
/// restricted to that same thread. Deactivation stops this reader; reactivation
/// remains restricted to its owner thread, while service gate closure rejects
/// all future operations.
pub struct EnrichedChatReader {
  service: Arc<EnrichedChatService>,
  owner_thread: Mutex<Option<ThreadId>>,
  active: AtomicBool,
  cursor: Mutex<u64>
}

impl EnrichedChatReader {
  pub fn new(service: Arc<EnrichedChatService>) -> Self {
    Self {
      service,
      owner_thread: Mutex::new(None),
      active: AtomicBool::new(false),
      cursor: Mutex::new(0)
    }
  }

  /// Activates on the current (normally render) thread at the current tail.
  pub fn activate_on_render(&self) -> AnStatus {
    let Ok(_admitted) = self.service.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    let Ok(mut owner) = self.owner_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    let current_thread = std::thread::current().id();
    if let Some(existing) = *owner {
      if existing != current_thread {
        return AN_STATUS_REVOKED;
      }
      self.active.store(true, Ordering::Release);
      return AN_OK;
    }
    let Ok(records) = self.service.records.lock() else {
      return AN_STATUS_FAULT;
    };
    let next = records.back().map_or_else(
      || self.service.next_sequence.lock().ok().map_or(1, |sequence| *sequence),
      |record| record.sequence.saturating_add(1)
    );
    let Ok(mut cursor) = self.cursor.lock() else {
      return AN_STATUS_FAULT;
    };
    *cursor = next;
    *owner = Some(current_thread);
    self.active.store(true, Ordering::Release);
    AN_OK
  }

  /// Stops this reader until it is explicitly activated again on its owner thread.
  pub fn deactivate(&self) {
    self.active.store(false, Ordering::Release);
  }

  /// Moves this existing serialized reader to a replacement render owner.
  /// Cursor and active state are deliberately untouched: migration must not
  /// replay activation or resurrect an inactive reader.
  pub fn rebind_session(&self, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    let Ok(mut owner) = self.owner_thread.try_lock() else {
      return AN_STATUS_NOT_READY;
    };
    if owner.is_some_and(|selected| selected != previous && selected != replacement) {
      return AN_STATUS_NOT_READY;
    }
    if owner.is_some() {
      *owner = Some(replacement);
    }
    AN_OK
  }

  /// Returns owned encoded records and advances only records returned.
  ///
  /// If the first pending record does not fit, `AN_STATUS_BUFFER_TOO_SMALL`
  /// leaves the cursor unchanged. A bounded ring overrun is reported as the
  /// `skipped` value on the first returned snapshot.
  pub fn drain(&self, max_records: usize, max_bytes: usize) -> Result<Vec<EnrichedChatSnapshot>, AnStatus> {
    if max_records == 0 || max_records > ENRICHED_CHAT_MAX_RECORDS {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let Ok(_admitted) = self.service.gate.admit() else {
      return Err(AN_STATUS_REVOKED);
    };
    if !self.active.load(Ordering::Acquire) {
      return Err(AN_STATUS_NOT_READY);
    }
    let Ok(owner) = self.owner_thread.lock() else {
      return Err(AN_STATUS_FAULT);
    };
    if *owner != Some(std::thread::current().id()) {
      return Err(AN_STATUS_REVOKED);
    }
    let Ok(records) = self.service.records.lock() else {
      return Err(AN_STATUS_FAULT);
    };
    let Ok(mut cursor) = self.cursor.lock() else {
      return Err(AN_STATUS_FAULT);
    };
    let Some(first) = records.front() else {
      return Ok(Vec::new());
    };
    let Some(start) = records.iter().position(|record| record.sequence >= *cursor) else {
      return Ok(Vec::new());
    };
    let skipped = first.sequence.saturating_sub(*cursor);
    let mut total_bytes = 0usize;
    let mut snapshots = Vec::new();
    for record in records.iter().skip(start).take(max_records) {
      let bytes = record
        .sender
        .len()
        .checked_add(record.message.len())
        .ok_or(AN_STATUS_FAULT)?;
      if snapshots.is_empty() && bytes > max_bytes {
        return Err(AN_STATUS_BUFFER_TOO_SMALL);
      }
      if total_bytes.checked_add(bytes).is_none_or(|total| total > max_bytes) {
        break;
      }
      total_bytes += bytes;
      snapshots.push(EnrichedChatSnapshot {
        kind: record.kind,
        presence: record.presence,
        sender_encoding: record.sender_encoding,
        sender: record.sender.clone(),
        message_encoding: record.message_encoding,
        message: record.message.clone(),
        service_generation: self.service.service_generation,
        sequence: record.sequence,
        skipped: if snapshots.is_empty() { skipped } else { 0 }
      });
    }
    if snapshots.is_empty() {
      return Ok(snapshots);
    }
    let next = snapshots
      .last()
      .and_then(|record| record.sequence.checked_add(1))
      .ok_or(AN_STATUS_FAULT)?;
    *cursor = next;
    Ok(snapshots)
  }
}

struct EnrichedSession {
  id: u64,
  context: usize,
  lifecycle: Mutex<()>,
  owner_thread: Mutex<Option<ThreadId>>,
  active: AtomicBool,
  gate: Admission,
  cursor: Mutex<u64>
}

/// A bounded, host-owned enriched chat stream.
pub struct EnrichedChatService {
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  service_generation: u64,
  busy_publications: AtomicU64,
  next_sequence: Mutex<u64>,
  records: Mutex<VecDeque<EnrichedRecord>>,
  sessions: Mutex<HashMap<u64, Arc<EnrichedSession>>>,
  owner: Weak<EnrichedChatService>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: ENRICHED_CHAT_ABI_MAJOR,
    minor: ENRICHED_CHAT_ABI_MINOR
  }
}

fn next_generation() -> Result<u64, AnStatus> {
  NEXT_SERVICE_GENERATION
    .fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| value.checked_add(1))
    .map_err(|_| AN_STATUS_FAULT)
}

fn validate_span(presence: bool, encoding: u32, bytes: &[u8]) -> Result<(), AnStatus> {
  if !presence {
    return if bytes.is_empty() && encoding == 0 {
      Ok(())
    } else {
      Err(AN_STATUS_INVALID_ARGUMENT)
    };
  }
  match encoding {
    AN_CHAT_ENCODING_OPAQUE_SESTRING => Ok(()),
    AN_CHAT_ENCODING_UTF8 => std::str::from_utf8(bytes)
      .map(|_| ())
      .map_err(|_| AN_STATUS_INVALID_ARGUMENT),
    _ => Err(AN_STATUS_INVALID_ARGUMENT)
  }
}

impl EnrichedChatService {
  /// Constructing a service does not publish it.  Host composition must retain
  /// the returned service and explicitly use [`interface_publication`].
  pub fn new(gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    let service_generation = next_generation()?;
    Ok(Arc::new_cyclic(|owner| Self {
      gate,
      access,
      service_generation,
      busy_publications: AtomicU64::new(0),
      next_sequence: Mutex::new(1),
      records: Mutex::new(VecDeque::with_capacity(ENRICHED_CHAT_MAX_RECORDS)),
      sessions: Mutex::new(HashMap::new()),
      owner: owner.clone()
    }))
  }

  pub fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: ENRICHED_CHAT_NAMESPACE.to_owned(),
      major: ENRICHED_CHAT_ABI_MAJOR,
      provider: self.clone()
    }
  }

  pub fn close(&self) {
    self.gate.close();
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
    if sessions.len() >= ENRICHED_CHAT_MAX_SESSIONS {
      return Err(AN_STATUS_NOT_READY);
    }
    let session = Arc::new(EnrichedSession {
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
    if session.gate.is_closed() {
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
    // A never-activated session has no owner to migrate. Do not turn a
    // routing operation into an activation.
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
    let Some(session) = session else {
      return true;
    };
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

  /// Nonblocking publication.  The service copies both binary spans before
  /// returning, so callers may immediately release their source buffers.
  pub fn publish(
    &self,
    kind: AnEnrichedChatKindV1,
    presence: u32,
    sender_encoding: u32,
    sender: &[u8],
    message_encoding: u32,
    message: &[u8]
  ) -> Result<u64, AnStatus> {
    let Ok(_owner_admitted) = self.gate.admit() else {
      return Err(AN_STATUS_REVOKED);
    };
    if presence & !(AN_ENRICHED_CHAT_PRESENCE_SENDER | AN_ENRICHED_CHAT_PRESENCE_MESSAGE) != 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if kind.presence & !1 != 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if kind.presence == 0 {
      if kind.namespace != 0 || kind.value != 0 || kind.provenance != 0 {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
    } else if kind.namespace == AN_CHAT_KIND_NAMESPACE_RESERVED || kind.provenance > AN_CHAT_KIND_PROVENANCE_MAX {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let total = sender
      .len()
      .checked_add(message.len())
      .ok_or(AN_STATUS_INVALID_ARGUMENT)?;
    if total > ENRICHED_CHAT_MAX_BINARY_BYTES {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    validate_span(
      presence & AN_ENRICHED_CHAT_PRESENCE_SENDER != 0,
      sender_encoding,
      sender
    )?;
    validate_span(
      presence & AN_ENRICHED_CHAT_PRESENCE_MESSAGE != 0,
      message_encoding,
      message
    )?;
    let sender = sender.to_vec();
    let message = message.to_vec();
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
    if records.len() == ENRICHED_CHAT_MAX_RECORDS {
      records.pop_front();
    }
    records.push_back(EnrichedRecord {
      kind,
      presence,
      sender_encoding,
      sender,
      message_encoding,
      message,
      sequence
    });
    Ok(sequence)
  }

  pub fn busy_publications(&self) -> u64 {
    self.busy_publications.load(Ordering::Acquire)
  }

  pub fn pull(&self, context: *mut c_void, out: &mut AnEnrichedChatEventV1, buffer: &mut [u8]) -> AnStatus {
    *out = AnEnrichedChatEventV1 {
      header: header::<AnEnrichedChatEventV1>(),
      ..Default::default()
    };
    let Ok(_owner_admitted) = self.gate.admit() else {
      return AN_STATUS_REVOKED;
    };
    let session = match self.session_for(context) {
      Ok(session) => session,
      Err(status) => return status
    };
    if session.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    if !session.active.load(Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(owner_thread) = session.owner_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    if *owner_thread != Some(std::thread::current().id()) {
      return AN_STATUS_REVOKED;
    }
    let Ok(_admitted) = session.gate.admit() else {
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
    let total = record
      .sender
      .len()
      .checked_add(record.message.len())
      .unwrap_or(usize::MAX);
    let sender_offset = 0u32;
    let message_offset = record.sender.len() as u32;
    *out = AnEnrichedChatEventV1 {
      header: header::<AnEnrichedChatEventV1>(),
      kind: record.kind,
      service_generation: self.service_generation,
      sequence: record.sequence,
      skipped,
      presence: record.presence,
      sender_encoding: record.sender_encoding,
      sender_offset,
      sender_len: record.sender.len() as u32,
      message_encoding: record.message_encoding,
      message_offset,
      message_len: record.message.len() as u32,
      buffer_len: total as u32,
      reserved: 0
    };
    if buffer.len() < total {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let sender_end = record.sender.len();
    buffer[..sender_end].copy_from_slice(&record.sender);
    buffer[sender_end..total].copy_from_slice(&record.message);
    *cursor = match record.sequence.checked_add(1) {
      Some(next) => next,
      None => return AN_STATUS_FAULT
    };
    AN_OK
  }

  fn session_for(&self, context: *mut c_void) -> Result<Arc<EnrichedSession>, AnStatus> {
    let context = context as usize;
    let session = self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .values()
      .find(|session| session.context == context)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)?;
    if self.access.validate(context as *mut c_void)? != session.id {
      return Err(AN_STATUS_REVOKED);
    }
    if session.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session)
  }
}

impl InterfaceProvider for EnrichedChatService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let _owner_admitted = self.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    self.session_for(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnEnrichedChatV1).cast()) }
  }
}

impl AdapterEventDrain for EnrichedChatService {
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
  use andromeda_abi::chat::{
    AN_CHAT_KIND_NAMESPACE_GENERIC, AN_CHAT_KIND_PRESENCE_VALUE, AN_CHAT_KIND_PROVENANCE_ADAPTER
  };
  use std::{
    collections::HashMap,
    mem::MaybeUninit,
    sync::{
      Barrier, Mutex,
      atomic::{AtomicUsize, Ordering}
    },
    thread
  };

  struct Access(Mutex<HashMap<usize, u64>>);
  static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0x4000);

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

  fn fixture() -> (Arc<EnrichedChatService>, Arc<Access>) {
    let access = Arc::new(Access(Mutex::new(HashMap::new())));
    let service = EnrichedChatService::new(Admission::new(), access.clone()).unwrap();
    (service, access)
  }

  fn context() -> usize {
    NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed)
  }

  fn bind(service: &EnrichedChatService, access: &Access, id: u64, context: usize) -> *mut c_void {
    access.0.lock().unwrap().insert(context, id);
    service.bind_session(id, context).unwrap();
    assert_eq!(service.activate_session(id), AN_OK);
    context as *mut c_void
  }

  fn kind(value: u32) -> AnEnrichedChatKindV1 {
    AnEnrichedChatKindV1 {
      namespace: AN_CHAT_KIND_NAMESPACE_GENERIC,
      value,
      provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
      presence: AN_CHAT_KIND_PRESENCE_VALUE
    }
  }

  fn pull(service: &EnrichedChatService, context: *mut c_void, buffer: &mut [u8]) -> (AnStatus, AnEnrichedChatEventV1) {
    let mut event = AnEnrichedChatEventV1::default();
    let status = service.pull(context, &mut event, buffer);
    (status, event)
  }

  #[test]
  fn opaque_binary_is_owned_and_not_projected_to_utf8() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    let sender = vec![0xf3, 0xa5, 0x00, 0xff];
    let message = vec![0x02, 0x10, 0x01, 0x03, 0xff];
    service
      .publish(
        kind(7),
        AN_ENRICHED_CHAT_PRESENCE_SENDER | AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &sender,
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &message
      )
      .unwrap();
    drop((sender, message));
    let mut buffer = [0; 32];
    let (status, event) = pull(&service, context, &mut buffer);
    assert_eq!(status, AN_OK);
    assert_eq!(event.kind.value, 7);
    assert_eq!(event.kind.provenance, AN_CHAT_KIND_PROVENANCE_ADAPTER);
    assert_eq!(event.kind.presence, AN_CHAT_KIND_PRESENCE_VALUE);
    assert_eq!(event.sender_encoding, AN_CHAT_ENCODING_OPAQUE_SESTRING);
    assert_eq!(event.message_encoding, AN_CHAT_ENCODING_OPAQUE_SESTRING);
    assert_eq!(&buffer[..event.sender_len as usize], &[0xf3, 0xa5, 0x00, 0xff]);
    assert_eq!(
      &buffer[event.message_offset as usize..][..event.message_len as usize],
      &[0x02, 0x10, 0x01, 0x03, 0xff]
    );
    assert_eq!(event.service_generation > 0, true);
    assert_eq!(event.sequence, 1);
    println!(
      "ENRICHED_CHAT_BODY_DONE generation={} sequence={} bytes={}",
      event.service_generation, event.sequence, event.buffer_len
    );
  }

  #[test]
  fn short_buffer_does_not_advance_and_overflow_reports_loss() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    service
      .publish(
        kind(1),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"first"
      )
      .unwrap();
    let (status, first) = pull(&service, context, &mut [0; 1]);
    assert_eq!(status, AN_STATUS_BUFFER_TOO_SMALL);
    assert_eq!(first.sequence, 1);
    for index in 0..ENRICHED_CHAT_MAX_RECORDS {
      let byte = [index as u8];
      service
        .publish(
          kind(2),
          AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
          0,
          &[],
          AN_CHAT_ENCODING_OPAQUE_SESTRING,
          &byte
        )
        .unwrap();
    }
    let mut buffer = [0; 32];
    let (status, retry) = pull(&service, context, &mut buffer);
    assert_eq!(status, AN_OK);
    assert_eq!(retry.sequence, 2);
    assert_eq!(retry.skipped, 1);
  }

  #[test]
  fn sessions_are_independent_and_revocation_is_final() {
    let (service, access) = fixture();
    let first = bind(&service, &access, 1, context());
    service
      .publish(
        kind(9),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"one"
      )
      .unwrap();
    let second_context = context();
    let second = bind(&service, &access, 2, second_context);
    let mut buffer = [0; 16];
    assert_eq!(pull(&service, first, &mut buffer).0, AN_OK);
    assert_eq!(pull(&service, second, &mut buffer).0, AN_STATUS_NOT_FOUND);
    service.close_session(1);
    assert_eq!(
      service.pull(first, &mut AnEnrichedChatEventV1::default(), &mut buffer),
      AN_STATUS_REVOKED
    );
    let wrong_thread = {
      let service = service.clone();
      thread::spawn(move || {
        service.pull(
          second_context as *mut c_void,
          &mut AnEnrichedChatEventV1::default(),
          &mut buffer
        )
      })
    };
    assert_eq!(wrong_thread.join().unwrap(), AN_STATUS_REVOKED);
  }

  #[test]
  fn invalid_utf8_is_rejected_only_for_utf8_tag_and_publish_is_live() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    assert_eq!(
      service.publish(
        kind(1),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_UTF8,
        &[0xff]
      ),
      Err(AN_STATUS_INVALID_ARGUMENT)
    );
    assert_eq!(
      service.publish(
        kind(1),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &[0xff]
      ),
      Ok(1)
    );
    let mut buffer = [0; 4];
    assert_eq!(pull(&service, context, &mut buffer).0, AN_OK);
  }

  #[test]
  fn present_kind_rules_allow_zero_value_but_reject_reserved_or_unknown_metadata() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    let zero_value = AnEnrichedChatKindV1 {
      namespace: AN_CHAT_KIND_NAMESPACE_GENERIC,
      value: 0,
      provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER,
      presence: AN_CHAT_KIND_PRESENCE_VALUE
    };
    assert_eq!(
      service.publish(
        zero_value,
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"zero"
      ),
      Ok(1)
    );
    let reserved = AnEnrichedChatKindV1 {
      namespace: 0,
      ..zero_value
    };
    assert_eq!(
      service.publish(
        reserved,
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"bad"
      ),
      Err(AN_STATUS_INVALID_ARGUMENT)
    );
    let unknown_provenance = AnEnrichedChatKindV1 {
      provenance: AN_CHAT_KIND_PROVENANCE_ADAPTER + 1,
      ..zero_value
    };
    assert_eq!(
      service.publish(
        unknown_provenance,
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"bad"
      ),
      Err(AN_STATUS_INVALID_ARGUMENT)
    );
    let mut buffer = [0; 8];
    let (status, event) = pull(&service, context, &mut buffer);
    assert_eq!(status, AN_OK);
    assert_eq!(event.sequence, 1);
    assert_eq!(event.kind.value, 0);
  }

  #[test]
  fn owner_and_session_close_revoke_cached_pull_with_queued_records() {
    let (service, access) = fixture();
    let owner_context = bind(&service, &access, 1, context());
    service
      .publish(
        kind(4),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"queued"
      )
      .unwrap();
    service.interface_publication().provider.resolve(owner_context).unwrap();
    service.gate.close();
    assert_eq!(
      service.pull(owner_context, &mut AnEnrichedChatEventV1::default(), &mut [0; 16]),
      AN_STATUS_REVOKED
    );
    let mut cached_event = AnEnrichedChatEventV1::default();
    assert_eq!(
      unsafe {
        (ffi::TABLE.pull.unwrap())(
          owner_context,
          &mut cached_event,
          std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
          std::ptr::null_mut(),
          0
        )
      },
      AN_STATUS_REVOKED
    );
    assert!(matches!(
      service.interface_publication().provider.resolve(owner_context),
      Err(AN_STATUS_REVOKED)
    ));

    let (service, access) = fixture();
    let context_two = bind(&service, &access, 1, context());
    service
      .publish(
        kind(5),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"queued"
      )
      .unwrap();
    service.close_session(1);
    assert_eq!(
      service.pull(context_two, &mut AnEnrichedChatEventV1::default(), &mut [0; 16]),
      AN_STATUS_REVOKED
    );
  }

  #[test]
  fn enriched_publication_does_not_change_game_chat_v1_contract() {
    assert_eq!(CHAT_NAMESPACE, "game.chat");
    assert_eq!(CHAT_ABI_MAJOR, 1);
    assert_eq!(CHAT_ABI_MINOR, 0);
    assert_ne!(ENRICHED_CHAT_NAMESPACE, CHAT_NAMESPACE);
  }

  #[test]
  fn ffi_validates_ranges_and_writes_owned_event() {
    let (service, access) = fixture();
    let context = bind(&service, &access, 1, context());
    service
      .publish(
        kind(3),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"bytes"
      )
      .unwrap();
    ffi::bind(context as usize, service).unwrap();
    let mut event = MaybeUninit::<AnEnrichedChatEventV1>::uninit();
    let mut buffer = [0; 5];
    assert_eq!(
      unsafe {
        (ffi::TABLE.pull.unwrap())(
          context,
          event.as_mut_ptr(),
          std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
          buffer.as_mut_ptr(),
          buffer.len() as u32
        )
      },
      AN_OK
    );
    let event = unsafe { event.assume_init() };
    assert_eq!(&buffer[..], b"bytes");
    assert_eq!(event.message_len, 5);
    assert_eq!(
      unsafe {
        (ffi::TABLE.pull.unwrap())(
          context,
          std::ptr::null_mut(),
          std::mem::size_of::<AnEnrichedChatEventV1>() as u32,
          std::ptr::null_mut(),
          0
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
  }

  #[test]
  fn reader_activates_on_render_and_returns_owned_encoded_snapshots() {
    let (service, _access) = fixture();
    let reader = EnrichedChatReader::new(service.clone());
    assert_eq!(reader.activate_on_render(), AN_OK);
    service
      .publish(
        kind(11),
        AN_ENRICHED_CHAT_PRESENCE_SENDER | AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        &[0xf3, 0xa5],
        AN_CHAT_ENCODING_UTF8,
        "hello".as_bytes()
      )
      .unwrap();
    let snapshots = reader.drain(4, 32).unwrap();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].kind.value, 11);
    assert_eq!(
      snapshots[0].presence,
      AN_ENRICHED_CHAT_PRESENCE_SENDER | AN_ENRICHED_CHAT_PRESENCE_MESSAGE
    );
    assert_eq!(snapshots[0].sender, vec![0xf3, 0xa5]);
    assert_eq!(snapshots[0].message, b"hello");
    assert_eq!(
      (
        snapshots[0].service_generation > 0,
        snapshots[0].sequence,
        snapshots[0].skipped
      ),
      (true, 1, 0)
    );
  }

  #[test]
  fn reader_short_buffer_does_not_consume_and_reports_raw_overrun() {
    let (service, _access) = fixture();
    let reader = EnrichedChatReader::new(service.clone());
    assert_eq!(reader.activate_on_render(), AN_OK);
    service
      .publish(
        kind(1),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"long"
      )
      .unwrap();
    assert_eq!(reader.drain(4, 1), Err(AN_STATUS_BUFFER_TOO_SMALL));
    assert_eq!(reader.drain(4, 4).unwrap()[0].sequence, 1);
    for value in 0..ENRICHED_CHAT_MAX_RECORDS + 2 {
      service
        .publish(
          kind(value as u32),
          AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
          0,
          &[],
          AN_CHAT_ENCODING_OPAQUE_SESTRING,
          &[1]
        )
        .unwrap();
    }
    let snapshots = reader.drain(4, 32).unwrap();
    assert_eq!(snapshots[0].sequence, 4);
    assert_eq!(snapshots[0].skipped, 2);
  }

  #[test]
  fn reader_is_independent_from_plugin_cursor_and_fails_closed() {
    let (service, access) = fixture();
    let plugin_context = bind(&service, &access, 1, context());
    let reader = Arc::new(EnrichedChatReader::new(service.clone()));
    assert_eq!(reader.activate_on_render(), AN_OK);
    service
      .publish(
        kind(8),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"same"
      )
      .unwrap();
    let mut event = AnEnrichedChatEventV1::default();
    assert_eq!(service.pull(plugin_context, &mut event, &mut [0; 8]), AN_OK);
    let worker = {
      let reader = reader.clone();
      thread::spawn(move || reader.drain(1, 8))
    };
    assert_eq!(worker.join().unwrap(), Err(AN_STATUS_REVOKED));
    let first_sequence = reader.drain(1, 8).unwrap()[0].sequence;
    assert_eq!(first_sequence, event.sequence);
    service
      .publish(
        kind(9),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"next"
      )
      .unwrap();
    let second_sequence = reader.drain(1, 8).unwrap()[0].sequence;
    assert_eq!(second_sequence, first_sequence + 1);
    reader.deactivate();
    assert_eq!(reader.drain(1, 8), Err(AN_STATUS_NOT_READY));
    let reader = EnrichedChatReader::new(service.clone());
    service.close();
    assert_eq!(reader.activate_on_render(), AN_STATUS_REVOKED);
  }

  #[test]
  fn reader_activation_has_one_owner_and_reactivation_restores_active_state() {
    let (service, _access) = fixture();
    let reader = Arc::new(EnrichedChatReader::new(service.clone()));
    let barrier = Arc::new(Barrier::new(3));
    let first = {
      let reader = reader.clone();
      let barrier = barrier.clone();
      thread::spawn(move || {
        barrier.wait();
        reader.activate_on_render()
      })
    };
    let second = {
      let reader = reader.clone();
      let barrier = barrier.clone();
      thread::spawn(move || {
        barrier.wait();
        reader.activate_on_render()
      })
    };
    barrier.wait();
    let statuses = [first.join().unwrap(), second.join().unwrap()];
    assert_eq!(statuses.iter().filter(|status| **status == AN_OK).count(), 1);
    assert_eq!(
      statuses.iter().filter(|status| **status == AN_STATUS_REVOKED).count(),
      1
    );

    let reader = EnrichedChatReader::new(service.clone());
    assert_eq!(reader.activate_on_render(), AN_OK);
    reader.deactivate();
    assert_eq!(reader.activate_on_render(), AN_OK);
    service
      .publish(
        kind(13),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"active"
      )
      .unwrap();
    assert_eq!(reader.drain(1, 16).unwrap()[0].sequence, 1);
  }

  #[test]
  fn reader_rebind_preserves_cursor_and_active_state_across_a_b_a() {
    let (service, _access) = fixture();
    let reader = Arc::new(EnrichedChatReader::new(service.clone()));
    let owner_a = thread::current().id();
    assert_eq!(reader.activate_on_render(), AN_OK);
    service
      .publish(
        kind(20),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"a"
      )
      .unwrap();
    assert_eq!(reader.drain(1, 8).unwrap()[0].sequence, 1);
    service
      .publish(
        kind(21),
        AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
        0,
        &[],
        AN_CHAT_ENCODING_OPAQUE_SESTRING,
        b"b"
      )
      .unwrap();
    let reader_b = reader.clone();
    let service_b = service.clone();
    let b = thread::spawn(move || {
      let owner_b = thread::current().id();
      assert_eq!(reader_b.rebind_session(owner_a, owner_b), AN_OK);
      assert_eq!(reader_b.drain(1, 8).unwrap()[0].sequence, 2);
      service_b
        .publish(
          kind(22),
          AN_ENRICHED_CHAT_PRESENCE_MESSAGE,
          0,
          &[],
          AN_CHAT_ENCODING_OPAQUE_SESTRING,
          b"c"
        )
        .unwrap();
      assert_eq!(reader_b.rebind_session(owner_b, owner_a), AN_OK);
    });
    b.join().unwrap();
    assert_eq!(reader.drain(1, 8).unwrap()[0].sequence, 3);
    reader.deactivate();
    assert_eq!(reader.rebind_session(owner_a, owner_a), AN_OK);
    assert_eq!(reader.drain(1, 8), Err(AN_STATUS_NOT_READY));
  }

  #[test]
  fn reader_rebind_does_not_activate_an_unstarted_reader() {
    let (service, _access) = fixture();
    let reader = EnrichedChatReader::new(service);
    let previous = thread::current().id();
    let replacement = thread::spawn(thread::current).join().unwrap().id();
    assert_eq!(reader.rebind_session(previous, replacement), AN_OK);
    assert_eq!(reader.drain(1, 1), Err(AN_STATUS_NOT_READY));
  }
}
