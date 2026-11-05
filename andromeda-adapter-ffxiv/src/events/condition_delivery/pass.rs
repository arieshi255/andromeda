use super::*;
use andromeda_common::adapters::AdapterEventOutcome;
use std::{collections::HashSet, rc::Rc};

const PASS_LIMIT: usize = 64;

struct Pass<'a> {
  owner: &'a Service,
  candidates: Vec<Candidate>,
  index: usize,
  _not_send: Rc<()>
}

struct Candidate {
  session: Arc<Session>,
  registration: Arc<Registration>,
  next_owner_cursor: usize
}

impl Drop for Pass<'_> {
  fn drop(&mut self) {
    // Unstepped candidates are deliberately not committed here. A host may
    // drop this pass at any shared-budget boundary, so only candidates
    // examined by step are allowed to advance either scheduling cursor.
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

  let result = (|| {
    let cutoff = owner.serial.load(Ordering::Acquire);
    let mut pass = Pass {
      owner,
      candidates: Vec::new(),
      index: 0,
      _not_send: Rc::new(())
    };
    let mut state = owner.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    let sessions = state.sessions.values().cloned().collect::<Vec<_>>();
    if !sessions.is_empty() && !owner.gate.is_closed() {
      let mut cursor = state.cursor % sessions.len();
      let mut selected = HashSet::new();
      for _ in 0..sessions.len().saturating_mul(LIMIT) {
        if pass.candidates.len() == PASS_LIMIT {
          break;
        }
        let session = &sessions[cursor];
        let mut session_state = session.state.lock().map_err(|_| AN_STATUS_FAULT)?;
        if session_state.active && !session_state.closed {
          for offset in 0..LIMIT {
            let index = (session_state.cursor + offset) % LIMIT;
            let Some(registration) = session_state.slots[index].registration.as_ref() else {
              continue;
            };
            if registration.serial >= cutoff ||
              registration.gate.is_closed() ||
              !selected.insert(Arc::as_ptr(registration) as usize)
            {
              continue;
            }
            pass.candidates.push(Candidate {
              session: Arc::clone(session),
              registration: Arc::clone(registration),
              next_owner_cursor: (cursor + 1) % sessions.len()
            });
            break;
          }
        }
        cursor = (cursor + 1) % sessions.len();
      }
    }
    drop(state);
    Ok::<Pass<'_>, AnStatus>(pass)
  })();
  match result {
    Ok(pass) => Ok(Box::new(pass)),
    Err(error) => {
      owner.dispatching.store(false, Ordering::Release);
      Err(error)
    }
  }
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
      let candidate = &self.candidates[self.index];
      self.index += 1;
      let session = &candidate.session;
      let registration = &candidate.registration;

      // A candidate becomes scheduling-consumed when step examines it, not
      // when begin selects it. This includes rejected gates, failed live
      // validation, and Empty/Closed polls. The subscription cursor itself is
      // still advanced only by ConditionSubscription::poll.
      self.advance_scheduling(candidate)?;

      // All gates and the owner/session validity check happen before poll.
      // ConditionSubscription::poll advances eagerly, so nothing capable of
      // rejecting the callback may be placed between poll and invocation.
      let Ok(_owner_guard) = self.owner.gate.admit() else {
        continue;
      };
      let Ok(_session_guard) = session.gate.admit() else {
        continue;
      };
      let Ok(_registration_guard) = registration.gate.admit() else {
        continue;
      };
      if self.owner.live(session.context as *mut c_void).is_err() {
        continue;
      }
      let poll = registration.subscription.lock().map_err(|_| AN_STATUS_FAULT)?.poll();
      let event = match poll {
        Poll::Empty => continue,
        Poll::Closed => continue,
        Poll::Event(event) => event
      };
      let sequence = event.sequence;
      let _callback_scope = andromeda_common::adapters::callback_scope_guard(session.id);
      let status = unsafe { (registration.callback)(registration.userdata as *mut c_void, &event) };
      if status != AN_OK {
        self.owner.close(session);
      }
      return Ok(Some(AdapterEventOutcome {
        session_generation: session.id,
        slot: registration.slot,
        generation: registration.generation,
        sequence,
        status
      }));
    }
    Ok(None)
  }
}

impl Pass<'_> {
  fn advance_scheduling(&self, candidate: &Candidate) -> Result<(), AnStatus> {
    let mut owner_state = self.owner.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    owner_state.cursor = candidate.next_owner_cursor;
    let mut session_state = candidate.session.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    session_state.cursor = (candidate.registration.slot as usize + 1) % LIMIT;
    Ok(())
  }
}
