use super::super::stream::{Event, Pending};
use super::*;
use andromeda_common::adapters::AdapterEventOutcome;
use std::{collections::HashSet, rc::Rc};

struct Pass<'a> {
  owner: &'a Service,
  candidates: Vec<(Arc<Session>, Arc<Registration>)>,
  index: usize,
  _not_send: Rc<()>
}
impl Drop for Pass<'_> {
  fn drop(&mut self) {
    self.owner.dispatching.store(false, Ordering::Release);
  }
}

pub(super) fn begin(owner: &Service) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
  let current = std::thread::current().id();
  let mut thread = owner.thread.lock().map_err(|_| AN_STATUS_FAULT)?;
  if thread.is_some_and(|selected| selected != current) {
    return Err(AN_STATUS_NOT_READY);
  }
  if owner.dispatching.swap(true, Ordering::AcqRel) {
    return Err(AN_STATUS_NOT_READY);
  }
  *thread = Some(current);
  drop(thread);
  let mut pass = Pass {
    owner,
    candidates: Vec::new(),
    index: 0,
    _not_send: Rc::new(())
  };
  let cutoff = owner.serial.load(Ordering::Acquire);
  let head = owner.stream.snapshot().sequence;
  let mut state = owner.state.lock().map_err(|_| AN_STATUS_FAULT)?;
  let sessions = state.sessions.values().cloned().collect::<Vec<_>>();
  if !sessions.is_empty() && !owner.gate.is_closed() {
    let mut cursor = state.cursor % sessions.len();
    let mut selected = HashSet::new();
    for _ in 0..sessions.len().saturating_mul(LIMIT) {
      if pass.candidates.len() == 64 {
        break;
      }
      let session = &sessions[cursor];
      let mut state = session.state.lock().map_err(|_| AN_STATUS_FAULT)?;
      if state.active && !state.closed {
        for offset in 0..LIMIT {
          let index = (state.cursor + offset) % LIMIT;
          let Some(registration) = state.slots[index].registration.as_ref() else {
            continue;
          };
          if registration.serial >= cutoff ||
            registration.gate.is_closed() ||
            registration.next.load(Ordering::Acquire) > head ||
            !selected.insert(Arc::as_ptr(registration) as usize)
          {
            continue;
          }
          pass.candidates.push((Arc::clone(session), Arc::clone(registration)));
          state.cursor = (index + 1) % LIMIT;
          break;
        }
      }
      cursor = (cursor + 1) % sessions.len();
    }
    state.cursor = cursor;
  }
  drop(state);
  Ok(Box::new(pass))
}

pub(super) fn rebind(
  owner: &Service,
  id: u64,
  previous: std::thread::ThreadId,
  replacement: std::thread::ThreadId
) -> AnStatus {
  let mut thread = match owner.thread.try_lock() {
    Ok(thread) => thread,
    Err(_) => return AN_STATUS_NOT_READY
  };
  let has_session = match owner.state.try_lock() {
    Ok(state) => state.sessions.contains_key(&id),
    Err(_) => return AN_STATUS_NOT_READY
  };
  if !has_session {
    return AN_OK;
  }
  if owner.dispatching.load(Ordering::Acquire) {
    return AN_STATUS_NOT_READY;
  }
  if thread.is_some_and(|selected| selected != previous && selected != replacement) {
    return AN_STATUS_NOT_READY;
  }
  *thread = Some(replacement);
  AN_OK
}

impl AdapterEventPass for Pass<'_> {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, AnStatus> {
    while self.index < self.candidates.len() {
      let (session, registration) = &self.candidates[self.index];
      self.index += 1;
      let Ok(_owner) = self.owner.gate.admit() else { continue };
      let Ok(_session) = session.gate.admit() else { continue };
      let Ok(_registration) = registration.gate.admit() else {
        continue;
      };
      if self.owner.live(session.context as *mut c_void).is_err() {
        continue;
      }
      let pending = self.owner.stream.pending(registration.next.load(Ordering::Acquire));
      let mut packet = AnFfxivClientStateEventV1 {
        header: header::<AnFfxivClientStateEventV1>(),
        owner_generation: self.owner.generation,
        ..Default::default()
      };
      match pending {
        Pending::Empty => continue,
        Pending::Event(Event {
          sequence,
          logout,
          parameters,
          state
        }) => {
          packet.sequence = sequence;
          packet.kind = if logout { LOGOUT } else { LOGIN };
          packet.state = state_code(state);
          packet.flags = STATE_KNOWN | PRODUCER_READY;
          if let Some((kind, code)) = parameters {
            packet.logout_type = kind;
            packet.logout_code = code;
            packet.flags |= TYPE_CODE_VALID;
          }
          packet.lost_total = registration.lost.load(Ordering::Acquire);
        }
        Pending::Resync { snapshot, lost } => {
          packet.kind = RESYNC;
          packet.sequence = snapshot.sequence;
          packet.state = state_code(snapshot.state);
          packet.flags = RESYNC_REQUIRED |
            if snapshot.ready { PRODUCER_READY } else { 0 } |
            if snapshot.state != ClientState::Unknown { STATE_KNOWN } else { 0 };
          packet.lost_count = lost;
          let Some(total) = registration.lost.load(Ordering::Acquire).checked_add(lost) else {
            registration.gate.close();
            return Err(AN_STATUS_FAULT);
          };
          packet.lost_total = total;
        }
      }
      let Some(next) = packet.sequence.checked_add(1) else {
        registration.gate.close();
        return Err(AN_STATUS_FAULT);
      };
      registration.next.store(next, Ordering::Release);
      registration.lost.store(packet.lost_total, Ordering::Release);
      let _callback_scope = andromeda_common::adapters::callback_scope_guard(session.id);
      let status = unsafe { (registration.callback)(registration.userdata as *mut c_void, &packet) };
      if status != AN_OK {
        self.owner.close(session);
      }
      return Ok(Some(AdapterEventOutcome {
        session_generation: session.id,
        slot: registration.slot,
        generation: registration.generation,
        sequence: packet.sequence,
        status
      }));
    }
    Ok(None)
  }
}
