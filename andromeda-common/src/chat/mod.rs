//! Host-owned, bounded normalized chat event service.

pub mod enriched;
pub use enriched::EnrichedChatService;
mod ffi;

use crate::adapters::{AdapterEventDrain, InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess};
use andromeda_abi::{
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_REVOKED,
  AN_STATUS_STALE, AnHeader, AnStatus, chat::*
};
use andromeda_native::support::Admission;
use std::{
  collections::{HashMap, VecDeque},
  ffi::c_void,
  str,
  sync::{Arc, Mutex, Weak},
  thread::ThreadId
};

static NEXT_SERVICE_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Clone, Debug, Eq, PartialEq)]
struct ChatRecord {
  source: Vec<u8>,
  channel: Vec<u8>,
  sender: Vec<u8>,
  text: Vec<u8>,
  sequence: u64
}

struct ChatSession {
  id: u64,
  context: usize,
  lifecycle: Mutex<()>,
  owner_thread: Mutex<Option<ThreadId>>,
  active: std::sync::atomic::AtomicBool,
  gate: Admission,
  cursor: Mutex<u64>
}

pub struct ChatService {
  gate: Admission,
  access: Arc<dyn SessionAccess>,
  service_generation: u64,
  busy_publications: std::sync::atomic::AtomicU64,
  next_sequence: Mutex<u64>,
  records: Mutex<VecDeque<ChatRecord>>,
  sessions: Mutex<HashMap<u64, Arc<ChatSession>>>,
  owner: Weak<ChatService>
}

fn header<T>() -> AnHeader {
  AnHeader {
    struct_size: std::mem::size_of::<T>() as u32,
    major: CHAT_ABI_MAJOR,
    minor: CHAT_ABI_MINOR
  }
}

fn service_generation() -> Result<u64, AnStatus> {
  NEXT_SERVICE_GENERATION
    .fetch_update(
      std::sync::atomic::Ordering::AcqRel,
      std::sync::atomic::Ordering::Acquire,
      |value| value.checked_add(1)
    )
    .map_err(|_| AN_STATUS_FAULT)
}

fn validate_text(value: &[u8]) -> Result<(), AnStatus> {
  if str::from_utf8(value).is_err() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  Ok(())
}

impl ChatService {
  pub fn new(gate: Admission, access: Arc<dyn SessionAccess>) -> Result<Arc<Self>, AnStatus> {
    let service_generation = service_generation()?;
    Ok(Arc::new_cyclic(|owner| Self {
      gate,
      access,
      service_generation,
      busy_publications: std::sync::atomic::AtomicU64::new(0),
      next_sequence: Mutex::new(1),
      records: Mutex::new(VecDeque::with_capacity(CHAT_MAX_RECORDS)),
      sessions: Mutex::new(HashMap::new()),
      owner: owner.clone()
    }))
  }

  pub fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: CHAT_NAMESPACE.to_owned(),
      major: CHAT_ABI_MAJOR,
      provider: self.clone()
    }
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
    if sessions.len() >= CHAT_MAX_SESSIONS {
      return Err(AN_STATUS_NOT_READY);
    }
    let session = Arc::new(ChatSession {
      id,
      context,
      lifecycle: Mutex::new(()),
      owner_thread: Mutex::new(None),
      active: std::sync::atomic::AtomicBool::new(false),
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
    session.active.store(true, std::sync::atomic::Ordering::Release);
    AN_OK
  }

  /// Rebind one existing cached-pull cursor to the replacement serialized
  /// owner. Cursor and subscription state are intentionally untouched.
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
    *owner = Some(replacement);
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
      session.active.store(false, std::sync::atomic::Ordering::Release);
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

  /// Number of publication attempts rejected because a bounded queue lock was
  /// busy. This counter saturates at `u64::MAX` rather than wrapping.
  pub fn busy_publications(&self) -> u64 {
    self.busy_publications.load(std::sync::atomic::Ordering::Acquire)
  }

  fn count_busy_publication(&self) {
    let _ = self.busy_publications.fetch_update(
      std::sync::atomic::Ordering::AcqRel,
      std::sync::atomic::Ordering::Acquire,
      |count| Some(count.saturating_add(1))
    );
  }

  /// Bounded, nonblocking publication. No plugin code is called here.
  pub fn publish(&self, source: &[u8], channel: &[u8], sender: &[u8], text: &[u8]) -> Result<u64, AnStatus> {
    let total = source
      .len()
      .checked_add(channel.len())
      .and_then(|n| n.checked_add(sender.len()))
      .and_then(|n| n.checked_add(text.len()))
      .ok_or(AN_STATUS_INVALID_ARGUMENT)?;
    if total > CHAT_MAX_STRING_BYTES {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    validate_text(source)?;
    validate_text(channel)?;
    validate_text(sender)?;
    validate_text(text)?;
    let source = source.to_vec();
    let channel = channel.to_vec();
    let sender = sender.to_vec();
    let text = text.to_vec();
    if self.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    let mut records = match self.records.try_lock() {
      Ok(records) => records,
      Err(_) => {
        self.count_busy_publication();
        return Err(AN_STATUS_NOT_READY);
      }
    };
    let mut next = match self.next_sequence.try_lock() {
      Ok(next) => next,
      Err(_) => {
        self.count_busy_publication();
        return Err(AN_STATUS_NOT_READY);
      }
    };
    let sequence = *next;
    *next = next.checked_add(1).ok_or(AN_STATUS_FAULT)?;
    if records.len() == CHAT_MAX_RECORDS {
      records.pop_front();
    }
    records.push_back(ChatRecord {
      source,
      channel,
      sender,
      text,
      sequence
    });
    Ok(sequence)
  }

  pub fn pull(&self, context: *mut c_void, out: &mut AnChatEventV1, buffer: &mut [u8]) -> AnStatus {
    *out = AnChatEventV1 {
      header: header::<AnChatEventV1>(),
      ..AnChatEventV1::default()
    };
    let session = match self.session_for(context) {
      Ok(session) => session,
      Err(status) => return status
    };
    if session.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    if !session.active.load(std::sync::atomic::Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(owner_thread) = session.owner_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    if owner_thread.is_some_and(|owner| owner != std::thread::current().id()) {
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
    let skipped = first.sequence.saturating_sub(*cursor);
    let Some(record) = records.iter().find(|record| record.sequence >= *cursor) else {
      return AN_STATUS_NOT_FOUND;
    };
    let total = record.source.len() + record.channel.len() + record.sender.len() + record.text.len();
    let source_offset = 0u32;
    let channel_offset = record.source.len() as u32;
    let sender_offset = channel_offset + record.channel.len() as u32;
    let text_offset = sender_offset + record.sender.len() as u32;
    *out = AnChatEventV1 {
      header: header::<AnChatEventV1>(),
      reserved: 0,
      service_generation: self.service_generation,
      sequence: record.sequence,
      skipped,
      source_offset,
      source_len: record.source.len() as u32,
      channel_offset,
      channel_len: record.channel.len() as u32,
      sender_offset,
      sender_len: record.sender.len() as u32,
      text_offset,
      text_len: record.text.len() as u32,
      buffer_len: total as u32,
      reserved2: 0
    };
    if buffer.len() < total {
      return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
    }
    let mut end = record.source.len();
    buffer[..end].copy_from_slice(&record.source);
    let start = end;
    end += record.channel.len();
    buffer[start..end].copy_from_slice(&record.channel);
    let start = end;
    end += record.sender.len();
    buffer[start..end].copy_from_slice(&record.sender);
    buffer[end..end + record.text.len()].copy_from_slice(&record.text);
    *cursor = match record.sequence.checked_add(1) {
      Some(next) => next,
      None => return AN_STATUS_FAULT
    };
    AN_OK
  }

  fn session_for(&self, context: *mut c_void) -> Result<Arc<ChatSession>, AnStatus> {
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

impl InterfaceProvider for ChatService {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    self.session_for(context)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnChatV1).cast()) }
  }
}

impl AdapterEventDrain for ChatService {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    ChatService::bind_session(self, id, context)
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    ChatService::activate_session(self, id)
  }
  fn close_session(&self, id: u64) {
    ChatService::close_session(self, id)
  }
  fn session_quiescent(&self, id: u64) -> bool {
    ChatService::session_quiescent(self, id)
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    ChatService::session_failure(self, id)
  }
  fn rebind_session(&self, id: u64, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    ChatService::rebind_session(self, id, previous, replacement)
  }
}

#[cfg(test)]
mod tests;
