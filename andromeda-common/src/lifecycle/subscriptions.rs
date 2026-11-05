use andromeda_abi::lifecycle::{
  AN_SUBSCRIPTION_CLOSED, AN_SUBSCRIPTION_QUIESCENT, AnLifecycleCallbackFn, AnLifecycleStateV1, AnLifecycleV1,
  AnSubscription, AnSubscriptionStateV1, LIFECYCLE_ABI_MAJOR, LIFECYCLE_ABI_MINOR
};
use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE, AnHeader, AnStatus
};
use andromeda_native::support::Admission;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::ThreadId;

/// Host-installed notification used to scope plugin callbacks.  The lifecycle
/// core remains generic: it only reports the session whose callback is about
/// to run and never interprets the host's authorization state.
pub type CallbackScopeHook = fn(u64, bool);
static CALLBACK_SCOPE_HOOK: OnceLock<CallbackScopeHook> = OnceLock::new();

pub fn install_callback_scope_hook(hook: CallbackScopeHook) -> bool {
  CALLBACK_SCOPE_HOOK.set(hook).is_ok()
}

const MAX_SUBSCRIPTIONS: usize = 128;

// The ABI owns these exact values.  Keep the aliases local to make validation
// and output initialization auditable without introducing a second contract.
const STATE_SIZE: u32 = size_of::<AnLifecycleStateV1>() as u32;
const SUBSCRIPTION_STATE_SIZE: u32 = size_of::<AnSubscriptionStateV1>() as u32;
const TABLE_SIZE: u32 = size_of::<AnLifecycleV1>() as u32;

#[derive(Clone, Copy, Debug)]
pub struct LifecycleError(pub AnStatus);

#[derive(Clone, Copy, Debug)]
pub struct LifecycleDispatchReport {
  pub delivered: u32,
  pub invocations: u32,
  pub failed: Option<AnStatus>,
  pub failed_session_generation: Option<u64>,
  pub failed_subscription: Option<AnSubscription>
}

#[derive(Clone, Copy, Debug)]
pub struct LifecycleDispatchOutcome {
  pub session_generation: u64,
  pub subscription: AnSubscription,
  pub sequence: u64,
  pub status: AnStatus
}

enum DispatchOneResult {
  Skipped,
  Invoked(LifecycleDispatchOutcome),
  Fault(AnStatus)
}

/// A Rust-only, bounded handoff between the lifecycle owner and its host.
/// The pass is deliberately !Send and retains the owner's global dispatch gate
/// until it is exhausted or dropped.
pub struct LifecycleDispatchPass {
  owner: &'static LifecycleOwner,
  candidates: Vec<(Arc<SessionInner>, Arc<Registration>)>,
  next: usize,
  invocations: u32,
  _gate: DispatchGateGuard,
  _not_send: Rc<()>
}

impl LifecycleDispatchPass {
  pub fn step(&mut self) -> Result<Option<LifecycleDispatchOutcome>, LifecycleError> {
    if self.owner.is_terminal() {
      return Err(LifecycleError(AN_STATUS_FAULT));
    }
    while self.next < self.candidates.len() {
      let (session, registration) = &self.candidates[self.next];
      self.next += 1;
      match self.owner.dispatch_one(session, registration) {
        DispatchOneResult::Skipped => continue,
        DispatchOneResult::Invoked(outcome) => {
          self.invocations += 1;
          return Ok(Some(outcome));
        }
        DispatchOneResult::Fault(status) => return Err(LifecycleError(status))
      }
    }
    Ok(None)
  }

  pub fn invocations(&self) -> u32 {
    self.invocations
  }
}

struct DispatchGateGuard {
  owner: &'static LifecycleOwner
}

impl Drop for DispatchGateGuard {
  fn drop(&mut self) {
    self.owner.dispatching.store(false, Ordering::Release);
  }
}

#[derive(Clone, Copy)]
pub struct LifecycleTableBridge {
  table: &'static AnLifecycleV1
}

impl LifecycleTableBridge {
  pub fn table(self) -> &'static AnLifecycleV1 {
    self.table
  }

  pub fn session_context(self, session: &LifecycleSession) -> *mut c_void {
    session.context()
  }
}

/// A handle to the one process-resident lifecycle owner.
#[derive(Clone, Copy)]
pub struct LifecycleRuntime {
  owner: &'static LifecycleOwner
}

impl LifecycleRuntime {
  pub fn new() -> Self {
    Self { owner: global_owner() }
  }

  pub fn bridge(self) -> LifecycleTableBridge {
    LifecycleTableBridge {
      table: lifecycle_table()
    }
  }

  pub fn bind_selected_thread(self) -> AnStatus {
    self.owner.bind_selected_thread()
  }

  /// Rebind the render-owned lifecycle pass after the host has drained its
  /// exclusive render lane.  This is deliberately explicit; ordinary calls
  /// to `bind_selected_thread` remain thread-affine.
  pub fn rebind_selected_thread(self, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    self.owner.rebind_selected_thread(previous, replacement)
  }

  pub fn publish(self, readiness_bits: u64, capability_revision: u64) -> AnStatus {
    self.owner.publish(readiness_bits, capability_revision)
  }

  pub fn dispatch_pass(self) -> Result<LifecycleDispatchReport, LifecycleError> {
    self.owner.dispatch_pass()
  }

  pub fn begin_pass(self) -> Result<LifecycleDispatchPass, LifecycleError> {
    self.owner.begin_pass()
  }

  /// The caller supplies the already unique host session incarnation.  This
  /// core deliberately does not create a competing process-wide ID allocator.
  pub fn open_session(self, session_generation: u64) -> Result<LifecycleSession, LifecycleError> {
    self.owner.open_test_session(session_generation)
  }

  /// Bind the retained host session context already owned by the host ABI.
  /// The pointer is used only as an opaque map key and is never dereferenced.
  pub fn open_session_with_context(
    self,
    session_generation: u64,
    context: *mut c_void
  ) -> Result<LifecycleSession, LifecycleError> {
    self.owner.open_session_with_context(session_generation, context)
  }
}

impl Default for LifecycleRuntime {
  fn default() -> Self {
    Self::new()
  }
}

pub struct LifecycleSession {
  inner: Arc<SessionInner>,
  context: usize
}

impl LifecycleSession {
  pub fn session_generation(&self) -> u64 {
    self.inner.session_generation
  }

  pub fn context(&self) -> *mut c_void {
    self.context as *mut c_void
  }

  pub fn activate(&self) -> AnStatus {
    self.inner.activate()
  }

  pub fn fail_start(&self) -> AnStatus {
    self.inner.revoke()
  }

  pub fn publish(&self, readiness_bits: u64, capability_revision: u64) -> AnStatus {
    self.inner.owner.publish(readiness_bits, capability_revision)
  }

  pub fn dispatch_pass(&self) -> Result<LifecycleDispatchReport, LifecycleError> {
    self.inner.owner.dispatch_pass()
  }

  pub fn drain(&self) {
    self.inner.close_event_admission(false);
  }

  pub fn revoke(&self) {
    self.inner.revoke();
  }

  pub fn snapshot(&self) -> Result<AnLifecycleStateV1, LifecycleError> {
    self.inner.snapshot()
  }
}

struct LifecycleOwner {
  contexts: Mutex<OwnerState>,
  publication: Mutex<RuntimePublication>,
  terminal: AtomicBool,
  next_registration: AtomicU64,
  dispatching: AtomicBool,
  dispatch_cursor: Mutex<DispatchCursor>,
  selected_thread: Mutex<Option<ThreadId>>,
  #[cfg(test)]
  resolution_fault: AtomicBool,
  #[cfg(test)]
  construction_fault: AtomicBool,
  runtime_generation: u64
}

struct OwnerState {
  by_context: HashMap<usize, Arc<SessionInner>>,
  by_session: HashMap<u64, usize>,
  markers: Vec<Box<ContextMarker>>,
  order: Vec<usize>
}

struct RuntimePublication {
  sequence: u64,
  readiness_bits: u64,
  capability_revision: u64,
  terminal: bool
}

struct DispatchCursor {
  next_session: usize
}

struct ContextMarker {
  _marker: u64
}

struct SessionInner {
  owner: &'static LifecycleOwner,
  session_generation: u64,
  event_admission: Admission,
  state: Mutex<SessionState>
}

struct SessionState {
  active: bool,
  draining: bool,
  revoked: bool,
  cursor: usize,
  slots: Vec<Slot>
}

struct Slot {
  generation: u32,
  retired: bool,
  serial: u64,
  registration: Option<Arc<Registration>>
}

struct Registration {
  callback: AnLifecycleCallbackFn,
  userdata: usize,
  admission: Admission,
  delivered: AtomicU64,
  serial: u64,
  slot: u32,
  generation: u32
}

#[cfg(test)]
static TEST_CANCEL_BEFORE_ADMIT: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
struct TestAdmitPause {
  entered: std::sync::Arc<std::sync::Barrier>,
  release: std::sync::Arc<std::sync::Barrier>
}

#[cfg(test)]
static TEST_ADMIT_PAUSE: OnceLock<Mutex<Option<TestAdmitPause>>> = OnceLock::new();

#[cfg(test)]
struct TestInsertPause {
  entered: std::sync::Arc<std::sync::Barrier>,
  release: std::sync::Arc<std::sync::Barrier>
}

#[cfg(test)]
static TEST_INSERT_PAUSE: OnceLock<Mutex<Option<TestInsertPause>>> = OnceLock::new();

static OWNER: OnceLock<LifecycleOwner> = OnceLock::new();
static TABLE: OnceLock<AnLifecycleV1> = OnceLock::new();

#[cfg(test)]
static TEST_OWNERS: OnceLock<Mutex<Vec<&'static LifecycleOwner>>> = OnceLock::new();

fn global_owner() -> &'static LifecycleOwner {
  OWNER.get_or_init(new_owner)
}

fn new_owner() -> LifecycleOwner {
  LifecycleOwner {
    contexts: Mutex::new(OwnerState {
      by_context: HashMap::new(),
      by_session: HashMap::new(),
      markers: Vec::new(),
      order: Vec::new()
    }),
    publication: Mutex::new(RuntimePublication {
      sequence: 1,
      readiness_bits: 0,
      capability_revision: 0,
      terminal: false
    }),
    terminal: AtomicBool::new(false),
    next_registration: AtomicU64::new(1),
    dispatching: AtomicBool::new(false),
    dispatch_cursor: Mutex::new(DispatchCursor { next_session: 0 }),
    selected_thread: Mutex::new(None),
    #[cfg(test)]
    resolution_fault: AtomicBool::new(false),
    #[cfg(test)]
    construction_fault: AtomicBool::new(false),
    runtime_generation: 1
  }
}

#[cfg(test)]
pub(super) fn test_runtime() -> LifecycleRuntime {
  let owner = Box::leak(Box::new(new_owner()));
  TEST_OWNERS
    .get_or_init(|| Mutex::new(Vec::new()))
    .lock()
    .expect("test owner lock")
    .push(owner);
  LifecycleRuntime { owner }
}

fn lifecycle_table() -> &'static AnLifecycleV1 {
  TABLE.get_or_init(|| AnLifecycleV1 {
    header: AnHeader {
      struct_size: TABLE_SIZE,
      major: LIFECYCLE_ABI_MAJOR,
      minor: LIFECYCLE_ABI_MINOR
    },
    snapshot: Some(table_snapshot),
    subscribe: Some(table_subscribe),
    unsubscribe: Some(table_unsubscribe),
    quiescence: Some(table_quiescence),
    release: Some(table_release)
  })
}

impl LifecycleOwner {
  fn open_test_session(&'static self, session_generation: u64) -> Result<LifecycleSession, LifecycleError> {
    if session_generation == 0 {
      return Err(LifecycleError(AN_STATUS_INVALID_ARGUMENT));
    }
    let mut marker = Box::new(ContextMarker {
      _marker: session_generation
    });
    let context = (&mut *marker as *mut ContextMarker).cast::<c_void>() as usize;
    self.insert_session(session_generation, context, Some(marker))
  }

  fn open_session_with_context(
    &'static self,
    session_generation: u64,
    context: *mut c_void
  ) -> Result<LifecycleSession, LifecycleError> {
    if session_generation == 0 || context.is_null() {
      return Err(LifecycleError(AN_STATUS_INVALID_ARGUMENT));
    }
    self.insert_session(session_generation, context as usize, None)
  }

  fn insert_session(
    &'static self,
    session_generation: u64,
    context: usize,
    marker: Option<Box<ContextMarker>>
  ) -> Result<LifecycleSession, LifecycleError> {
    let mut owner = self.contexts.lock().map_err(|_| LifecycleError(AN_STATUS_FAULT))?;
    #[cfg(test)]
    test_pause_while_insert_locked();
    if self.is_terminal() {
      return Err(LifecycleError(AN_STATUS_FAULT));
    }
    if owner.by_session.contains_key(&session_generation) || owner.by_context.contains_key(&context) {
      return Err(LifecycleError(AN_STATUS_NOT_READY));
    }
    let session = Arc::new(SessionInner::new(self, session_generation));
    owner.by_session.insert(session_generation, context);
    owner.by_context.insert(context, Arc::clone(&session));
    owner.order.push(context);
    if let Some(marker) = marker {
      owner.markers.push(marker);
    }
    Ok(LifecycleSession {
      inner: session,
      context
    })
  }

  fn resolve(&self, context: *mut c_void) -> Result<Arc<SessionInner>, AnStatus> {
    #[cfg(test)]
    if self.resolution_fault.load(Ordering::Acquire) {
      return Err(AN_STATUS_FAULT);
    }
    let key = context as usize;
    self
      .contexts
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .by_context
      .get(&key)
      .cloned()
      .ok_or(AN_STATUS_REVOKED)
  }

  fn bind_selected_thread(&self) -> AnStatus {
    let current = std::thread::current().id();
    let Ok(mut selected) = self.selected_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    match *selected {
      None => {
        *selected = Some(current);
        AN_OK
      }
      Some(bound) if bound == current => AN_OK,
      Some(_) => AN_STATUS_NOT_READY
    }
  }

  fn rebind_selected_thread(&self, previous: ThreadId, replacement: ThreadId) -> AnStatus {
    let Ok(mut selected) = self.selected_thread.lock() else {
      return AN_STATUS_FAULT;
    };
    if self.dispatching.load(Ordering::Acquire) {
      return AN_STATUS_NOT_READY;
    }
    match *selected {
      Some(bound) if bound != previous => AN_STATUS_NOT_READY,
      _ => {
        *selected = Some(replacement);
        AN_OK
      }
    }
  }

  fn is_terminal(&self) -> bool {
    self.terminal.load(Ordering::Acquire)
  }

  fn publish(&'static self, readiness_bits: u64, capability_revision: u64) -> AnStatus {
    let _owner_guard = match self.contexts.lock() {
      Ok(owner) => owner,
      Err(_) => return AN_STATUS_FAULT
    };
    let Ok(mut publication) = self.publication.lock() else {
      return AN_STATUS_FAULT;
    };
    if self.is_terminal() || publication.terminal {
      return AN_STATUS_FAULT;
    }
    if capability_revision < publication.capability_revision {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let next_bits = publication.readiness_bits | readiness_bits;
    if next_bits == publication.readiness_bits && capability_revision == publication.capability_revision {
      return AN_OK;
    }
    if publication.sequence == u64::MAX {
      publication.terminal = true;
      self.terminal.store(true, Ordering::Release);
      drop(publication);
      drop(_owner_guard);
      self.close_all_sessions();
      return AN_STATUS_FAULT;
    }
    publication.sequence += 1;
    publication.readiness_bits = next_bits;
    publication.capability_revision = capability_revision;
    AN_OK
  }

  fn runtime_snapshot(&self) -> Result<RuntimePublication, LifecycleError> {
    self
      .publication
      .lock()
      .map(|publication| RuntimePublication {
        sequence: publication.sequence,
        readiness_bits: publication.readiness_bits,
        capability_revision: publication.capability_revision,
        terminal: publication.terminal
      })
      .map_err(|_| LifecycleError(AN_STATUS_FAULT))
  }

  fn snapshot_for(&self, session: &SessionInner) -> Result<AnLifecycleStateV1, LifecycleError> {
    let state = session.state.lock().map_err(|_| LifecycleError(AN_STATUS_FAULT))?;
    if state.revoked || state.draining {
      return Err(LifecycleError(AN_STATUS_REVOKED));
    }
    drop(state);
    let publication = self.runtime_snapshot()?;
    if publication.terminal {
      return Err(LifecycleError(AN_STATUS_FAULT));
    }
    Ok(AnLifecycleStateV1 {
      header: AnHeader {
        struct_size: STATE_SIZE,
        major: LIFECYCLE_ABI_MAJOR,
        minor: LIFECYCLE_ABI_MINOR
      },
      reserved: 0,
      runtime_generation: self.runtime_generation,
      session_generation: session.session_generation,
      sequence: publication.sequence,
      readiness_bits: publication.readiness_bits,
      capability_revision: publication.capability_revision
    })
  }

  fn close_all_sessions(&self) {
    let sessions = self
      .contexts
      .lock()
      .map(|owner| owner.by_context.values().cloned().collect::<Vec<_>>())
      .unwrap_or_default();
    for session in sessions {
      session.close_event_admission(true);
    }
  }

  fn begin_pass(&'static self) -> Result<LifecycleDispatchPass, LifecycleError> {
    let current = std::thread::current().id();
    let mut selected = self
      .selected_thread
      .lock()
      .map_err(|_| LifecycleError(AN_STATUS_FAULT))?;
    if self.dispatching.load(Ordering::Acquire) {
      return Err(LifecycleError(AN_STATUS_NOT_READY));
    }
    match *selected {
      None => *selected = Some(current),
      Some(bound) if bound == current => {}
      Some(_) => return Err(LifecycleError(AN_STATUS_NOT_READY))
    }
    if self.dispatching.swap(true, Ordering::AcqRel) {
      return Err(LifecycleError(AN_STATUS_NOT_READY));
    }
    drop(selected);
    let gate = DispatchGateGuard { owner: self };
    #[cfg(test)]
    if self.construction_fault.swap(false, Ordering::AcqRel) {
      return Err(LifecycleError(AN_STATUS_FAULT));
    }
    if self.is_terminal() {
      return Err(LifecycleError(AN_STATUS_FAULT));
    }
    let cutoff = self.next_registration.load(Ordering::Acquire);
    let (sessions, start) = {
      let owner = self.contexts.lock().map_err(|_| LifecycleError(AN_STATUS_FAULT))?;
      let sessions = owner
        .order
        .iter()
        .filter_map(|context| owner.by_context.get(context).cloned())
        .collect::<Vec<_>>();
      let cursor = self
        .dispatch_cursor
        .lock()
        .map_err(|_| LifecycleError(AN_STATUS_FAULT))?;
      (sessions, cursor.next_session)
    };
    if sessions.is_empty() {
      return Ok(LifecycleDispatchPass {
        owner: self,
        candidates: Vec::new(),
        next: 0,
        invocations: 0,
        _gate: gate,
        _not_send: Rc::new(())
      });
    }
    let sequence = self.runtime_snapshot()?.sequence;
    let mut candidates = Vec::new();
    let mut selected = HashSet::new();
    let mut cursor = start % sessions.len();
    let mut attempts = 0usize;
    while candidates.len() < 64 && attempts < sessions.len() * MAX_SUBSCRIPTIONS {
      if let Some(registration) = sessions[cursor].select_candidate(cutoff, sequence, &selected) {
        selected.insert(Arc::as_ptr(&registration) as usize);
        candidates.push((Arc::clone(&sessions[cursor]), registration));
      }
      cursor = (cursor + 1) % sessions.len();
      attempts += 1;
    }
    if let Ok(mut dispatch_cursor) = self.dispatch_cursor.lock() {
      dispatch_cursor.next_session = cursor;
    }

    Ok(LifecycleDispatchPass {
      owner: self,
      candidates,
      next: 0,
      invocations: 0,
      _gate: gate,
      _not_send: Rc::new(())
    })
  }

  fn dispatch_pass(&'static self) -> Result<LifecycleDispatchReport, LifecycleError> {
    let mut pass = self.begin_pass()?;
    let mut report = LifecycleDispatchReport {
      delivered: 0,
      invocations: 0,
      failed: None,
      failed_session_generation: None,
      failed_subscription: None
    };
    loop {
      match pass.step()? {
        Some(outcome) => {
          report.invocations += 1;
          if outcome.status == AN_OK {
            report.delivered += 1;
          } else {
            report.failed = Some(outcome.status);
            report.failed_session_generation = Some(outcome.session_generation);
            report.failed_subscription = Some(outcome.subscription);
          }
        }
        None => break
      }
    }
    Ok(report)
  }

  fn dispatch_one(&'static self, session: &Arc<SessionInner>, registration: &Arc<Registration>) -> DispatchOneResult {
    let Some(session_guard) = session.event_admission.admit().ok() else {
      return DispatchOneResult::Skipped;
    };
    #[cfg(test)]
    test_pause_after_session_admit();
    #[cfg(test)]
    if TEST_CANCEL_BEFORE_ADMIT.swap(false, Ordering::AcqRel) {
      registration.admission.close();
    }
    let Some(registration_guard) = registration.admission.admit().ok() else {
      drop(session_guard);
      return DispatchOneResult::Skipped;
    };
    let state = match self.snapshot_for(session) {
      Ok(state) => state,
      Err(error) if error.0 == AN_STATUS_REVOKED => {
        drop(registration_guard);
        drop(session_guard);
        return DispatchOneResult::Skipped;
      }
      Err(error) => {
        drop(registration_guard);
        drop(session_guard);
        return DispatchOneResult::Fault(error.0);
      }
    };
    if registration.delivered.load(Ordering::Acquire) >= state.sequence {
      drop(registration_guard);
      drop(session_guard);
      return DispatchOneResult::Skipped;
    }
    if self.is_terminal() {
      drop(registration_guard);
      drop(session_guard);
      return DispatchOneResult::Fault(AN_STATUS_FAULT);
    }
    let _callback_scope = CALLBACK_SCOPE_HOOK.get().copied().map(|hook| {
      hook(session.session_generation, true);
      CallbackScopeGuard {
        hook,
        session: session.session_generation
      }
    });
    let status = unsafe {
      (registration.callback)(
        registration.userdata as *mut c_void,
        &state as *const AnLifecycleStateV1
      )
    };
    if status != AN_OK {
      session.close_event_admission(false);
      drop(registration_guard);
      drop(session_guard);
      return DispatchOneResult::Invoked(LifecycleDispatchOutcome {
        session_generation: session.session_generation,
        subscription: AnSubscription {
          session_generation: session.session_generation,
          slot: registration.slot,
          generation: registration.generation
        },
        sequence: state.sequence,
        status
      });
    }
    registration.delivered.store(state.sequence, Ordering::Release);
    drop(registration_guard);
    drop(session_guard);
    DispatchOneResult::Invoked(LifecycleDispatchOutcome {
      session_generation: session.session_generation,
      subscription: AnSubscription {
        session_generation: session.session_generation,
        slot: registration.slot,
        generation: registration.generation
      },
      sequence: state.sequence,
      status: AN_OK
    })
  }
}

struct CallbackScopeGuard {
  hook: CallbackScopeHook,
  session: u64
}

impl Drop for CallbackScopeGuard {
  fn drop(&mut self) {
    (self.hook)(self.session, false);
  }
}

impl SessionInner {
  fn new(owner: &'static LifecycleOwner, session_generation: u64) -> Self {
    let mut slots = Vec::with_capacity(MAX_SUBSCRIPTIONS);
    for _ in 0..MAX_SUBSCRIPTIONS {
      slots.push(Slot {
        generation: 1,
        retired: false,
        serial: 0,
        registration: None
      });
    }
    Self {
      owner,
      session_generation,
      event_admission: Admission::new(),
      state: Mutex::new(SessionState {
        active: false,
        draining: false,
        revoked: false,
        cursor: 0,
        slots
      })
    }
  }

  fn activate(&self) -> AnStatus {
    let Ok(mut state) = self.state.lock() else {
      return AN_STATUS_FAULT;
    };
    if self.owner.is_terminal() {
      return AN_STATUS_FAULT;
    }
    if state.revoked || state.draining {
      return AN_STATUS_REVOKED;
    }
    state.active = true;
    AN_OK
  }

  fn snapshot(&self) -> Result<AnLifecycleStateV1, LifecycleError> {
    self.owner.snapshot_for(self)
  }

  fn select_candidate(&self, cutoff: u64, sequence: u64, selected: &HashSet<usize>) -> Option<Arc<Registration>> {
    let mut state = self.state.lock().ok()?;
    if state.revoked || state.draining || !state.active {
      return None;
    }
    for offset in 0..MAX_SUBSCRIPTIONS {
      let index = (state.cursor + offset) % MAX_SUBSCRIPTIONS;
      let slot = &state.slots[index];
      let Some(registration) = &slot.registration else {
        continue;
      };
      if slot.serial >= cutoff || registration.serial >= cutoff || registration.admission.is_closed() {
        continue;
      }
      if selected.contains(&(Arc::as_ptr(registration) as usize)) {
        continue;
      }
      if registration.delivered.load(Ordering::Acquire) >= sequence {
        continue;
      }
      let registration = Arc::clone(registration);
      state.cursor = (index + 1) % MAX_SUBSCRIPTIONS;
      return Some(registration);
    }
    None
  }

  fn close_event_admission(&self, revoke: bool) {
    self.event_admission.close();
    if let Ok(mut state) = self.state.lock() {
      if revoke {
        state.revoked = true;
      }
      state.draining = true;
      state.active = false;
      for slot in &mut state.slots {
        if let Some(registration) = &slot.registration {
          registration.admission.close();
        }
      }
    }
  }

  fn revoke(&self) -> AnStatus {
    self.close_event_admission(true);
    AN_OK
  }

  fn subscribe(&self, callback: AnLifecycleCallbackFn, userdata: *mut c_void) -> Result<AnSubscription, AnStatus> {
    let mut state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    if self.owner.is_terminal() {
      return Err(AN_STATUS_FAULT);
    }
    if state.revoked || state.draining {
      return Err(AN_STATUS_REVOKED);
    }
    let Some(slot_index) = state
      .slots
      .iter()
      .enumerate()
      .find(|(_, slot)| !slot.retired && slot.registration.is_none())
      .map(|(index, _)| index)
    else {
      return Err(AN_STATUS_NOT_READY);
    };
    let serial = self
      .owner
      .next_registration
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |value| value.checked_add(1))
      .map_err(|_| AN_STATUS_FAULT)?;
    let registration = Arc::new(Registration {
      callback,
      userdata: userdata as usize,
      admission: Admission::new(),
      delivered: AtomicU64::new(0),
      serial,
      slot: slot_index as u32,
      generation: state.slots[slot_index].generation
    });
    let slot = &mut state.slots[slot_index];
    slot.serial = serial;
    slot.registration = Some(registration);
    Ok(AnSubscription {
      session_generation: self.session_generation,
      slot: slot_index as u32,
      generation: slot.generation
    })
  }

  fn handle_slot(&self, handle: AnSubscription) -> Result<(usize, Arc<Registration>), AnStatus> {
    if handle.session_generation == 0 || handle.generation == 0 || handle.slot as usize >= MAX_SUBSCRIPTIONS {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if handle.session_generation != self.session_generation {
      return Err(AN_STATUS_REVOKED);
    }
    let state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    let index = handle.slot as usize;
    let slot = &state.slots[index];
    if slot.generation != handle.generation || slot.registration.is_none() {
      return Err(AN_STATUS_STALE);
    }
    Ok((index, Arc::clone(slot.registration.as_ref().expect("checked"))))
  }

  fn unsubscribe(&self, handle: AnSubscription) -> Result<u32, AnStatus> {
    let (index, registration) = self.handle_slot(handle)?;
    registration.admission.close();
    let mut state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    let slot = &mut state.slots[index];
    if slot.generation != handle.generation || slot.registration.is_none() {
      return Err(AN_STATUS_STALE);
    }
    Ok(registration_flags(&registration))
  }

  fn quiescence(&self, handle: AnSubscription) -> Result<u32, AnStatus> {
    let (index, registration) = self.handle_slot(handle)?;
    let _ = index;
    Ok(registration_flags(&registration))
  }

  fn release(&self, handle: AnSubscription) -> AnStatus {
    let (index, registration) = match self.handle_slot(handle) {
      Ok(value) => value,
      Err(status) => return status
    };
    if registration_flags(&registration) != (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT) {
      return AN_STATUS_NOT_READY;
    }
    let Ok(mut state) = self.state.lock() else {
      return AN_STATUS_FAULT;
    };
    let slot = &mut state.slots[index];
    if slot.generation != handle.generation || slot.registration.is_none() {
      return AN_STATUS_STALE;
    }
    slot.registration = None;
    slot.serial = 0;
    if slot.generation == u32::MAX {
      slot.retired = true;
    } else {
      slot.generation += 1;
    }
    AN_OK
  }

  #[cfg(test)]
  fn arm_slot_retirement(&self) {
    if let Ok(mut state) = self.state.lock() {
      if let Some(slot) = state
        .slots
        .iter_mut()
        .find(|slot| slot.registration.is_none() && !slot.retired)
      {
        slot.generation = u32::MAX;
      }
    }
  }
}

#[cfg(test)]
pub(super) fn arm_test_cancel_before_admit() {
  TEST_CANCEL_BEFORE_ADMIT.store(true, Ordering::Release);
}

#[cfg(test)]
pub(super) fn arm_test_admit_pause(
  entered: std::sync::Arc<std::sync::Barrier>,
  release: std::sync::Arc<std::sync::Barrier>
) {
  *TEST_ADMIT_PAUSE
    .get_or_init(|| Mutex::new(None))
    .lock()
    .expect("pause lock") = Some(TestAdmitPause { entered, release });
}

#[cfg(test)]
pub(super) fn arm_test_insert_pause(
  entered: std::sync::Arc<std::sync::Barrier>,
  release: std::sync::Arc<std::sync::Barrier>
) {
  *TEST_INSERT_PAUSE
    .get_or_init(|| Mutex::new(None))
    .lock()
    .expect("insert pause lock") = Some(TestInsertPause { entered, release });
}

#[cfg(test)]
fn test_pause_after_session_admit() {
  let pause = TEST_ADMIT_PAUSE
    .get_or_init(|| Mutex::new(None))
    .lock()
    .expect("pause lock")
    .take();
  if let Some(pause) = pause {
    pause.entered.wait();
    pause.release.wait();
  }
}

#[cfg(test)]
fn test_pause_while_insert_locked() {
  let pause = TEST_INSERT_PAUSE
    .get_or_init(|| Mutex::new(None))
    .lock()
    .expect("insert pause lock")
    .take();
  if let Some(pause) = pause {
    pause.entered.wait();
    pause.release.wait();
  }
}

#[cfg(test)]
pub(super) fn set_test_resolution_fault(runtime: LifecycleRuntime, enabled: bool) {
  runtime.owner.resolution_fault.store(enabled, Ordering::Release);
}

#[cfg(test)]
pub(super) fn arm_test_slot_retirement(session: &LifecycleSession) {
  session.inner.arm_slot_retirement();
}

#[cfg(test)]
pub(super) fn arm_test_publication_overflow(runtime: LifecycleRuntime) {
  runtime.owner.publication.lock().expect("publication lock").sequence = u64::MAX;
}

#[cfg(test)]
pub(super) fn arm_test_construction_fault(runtime: LifecycleRuntime) {
  runtime.owner.construction_fault.store(true, Ordering::Release);
}

fn validate_output<T>(pointer: *mut T, capacity: u32) -> Result<(), AnStatus> {
  if pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity < size_of::<T>() as u32 {
    return Err(AN_STATUS_BUFFER_TOO_SMALL);
  }
  Ok(())
}

fn registration_flags(registration: &Registration) -> u32 {
  if !registration.admission.is_closed() {
    return 0;
  }
  if registration.admission.is_quiescent() {
    AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT
  } else {
    AN_SUBSCRIPTION_CLOSED
  }
}

unsafe fn zero_output<T>(pointer: *mut T) {
  unsafe { ptr::write_bytes(pointer, 0, 1) };
}

fn resolve_session(context: *mut c_void) -> Result<Arc<SessionInner>, AnStatus> {
  match global_owner().resolve(context) {
    Ok(session) => Ok(session),
    Err(AN_STATUS_FAULT) => Err(AN_STATUS_FAULT),
    Err(_) => {
      #[cfg(test)]
      {
        let owners = TEST_OWNERS
          .get_or_init(|| Mutex::new(Vec::new()))
          .lock()
          .map_err(|_| AN_STATUS_FAULT)?;
        for owner in owners.iter().copied() {
          match owner.resolve(context) {
            Ok(session) => return Ok(session),
            Err(AN_STATUS_FAULT) => return Err(AN_STATUS_FAULT),
            Err(_) => {}
          }
        }
      }
      Err(AN_STATUS_REVOKED)
    }
  }
}

unsafe extern "C" fn table_snapshot(
  session: *mut c_void,
  out_state: *mut AnLifecycleStateV1,
  capacity: u32
) -> AnStatus {
  if validate_output(out_state, capacity).is_err() {
    return validate_output(out_state, capacity).unwrap_err();
  }
  unsafe { zero_output(out_state) };
  let owner = match resolve_session(session) {
    Ok(owner) => owner,
    Err(status) => return status
  };
  let state = match owner.snapshot() {
    Ok(state) => state,
    Err(error) => return error.0
  };
  unsafe { *out_state = state };
  AN_OK
}

unsafe extern "C" fn table_subscribe(
  session: *mut c_void,
  callback: Option<AnLifecycleCallbackFn>,
  userdata: *mut c_void,
  out_subscription: *mut AnSubscription,
  capacity: u32
) -> AnStatus {
  let Some(callback) = callback else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  if validate_output(out_subscription, capacity).is_err() {
    return validate_output(out_subscription, capacity).unwrap_err();
  }
  unsafe { zero_output(out_subscription) };
  let owner = match resolve_session(session) {
    Ok(owner) => owner,
    Err(status) => return status
  };
  match owner.subscribe(callback, userdata) {
    Ok(subscription) => {
      unsafe { *out_subscription = subscription };
      AN_OK
    }
    Err(status) => status
  }
}

unsafe extern "C" fn table_unsubscribe(
  session: *mut c_void,
  subscription: AnSubscription,
  out_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  if validate_output(out_state, capacity).is_err() {
    return validate_output(out_state, capacity).unwrap_err();
  }
  unsafe { zero_output(out_state) };
  let owner = match resolve_session(session) {
    Ok(owner) => owner,
    Err(status) => return status
  };
  match owner.unsubscribe(subscription) {
    Ok(flags) => {
      unsafe {
        *out_state = subscription_state(flags);
      }
      AN_OK
    }
    Err(status) => status
  }
}

unsafe extern "C" fn table_quiescence(
  session: *mut c_void,
  subscription: AnSubscription,
  out_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  if validate_output(out_state, capacity).is_err() {
    return validate_output(out_state, capacity).unwrap_err();
  }
  unsafe { zero_output(out_state) };
  let owner = match resolve_session(session) {
    Ok(owner) => owner,
    Err(status) => return status
  };
  match owner.quiescence(subscription) {
    Ok(flags) => {
      unsafe {
        *out_state = subscription_state(flags);
      }
      AN_OK
    }
    Err(status) => status
  }
}

unsafe extern "C" fn table_release(session: *mut c_void, subscription: AnSubscription) -> AnStatus {
  let owner = match resolve_session(session) {
    Ok(owner) => owner,
    Err(status) => return status
  };
  owner.release(subscription)
}

fn subscription_state(flags: u32) -> AnSubscriptionStateV1 {
  AnSubscriptionStateV1 {
    header: AnHeader {
      struct_size: SUBSCRIPTION_STATE_SIZE,
      major: LIFECYCLE_ABI_MAJOR,
      minor: LIFECYCLE_ABI_MINOR
    },
    flags
  }
}
