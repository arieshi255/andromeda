use super::*;
use andromeda_native::support::AdmissionGuard;
use std::cell::RefCell;

thread_local! { static ACTIVE:RefCell<Vec<(u64,u64,usize)>>=const { RefCell::new(Vec::new()) }; }
struct Scope((u64, u64, usize));
impl Scope {
  fn enter(key: (u64, u64, usize)) -> Option<Self> {
    ACTIVE.with(|active| {
      let mut active = active.borrow_mut();
      if active.contains(&key) {
        return None;
      }
      active.push(key);
      Some(Self(key))
    })
  }
}
impl Drop for Scope {
  fn drop(&mut self) {
    ACTIVE.with(|a| {
      let removed = a.borrow_mut().pop();
      debug_assert_eq!(removed, Some(self.0));
    });
  }
}

impl ObjectLifecycleService {
  /// Retain same-object/operation reentry exclusion on an idle resident route,
  /// without inspecting the object or taking any session/registry lock.
  pub fn original_only<R>(&self, operation: u64, receiver: *mut c_void, original: impl FnOnce() -> R) -> R {
    let _scope = Scope::enter((self.registry.generation(), operation, receiver as usize));
    original()
  }
  /// Deliver a synchronous native operation without suppressing or retrying it.
  /// # Safety
  /// Adapter verifies native ABI, schema, caller/thread and receiver validity
  /// through advertised phases. Payload bytes must be initialized and correctly
  /// aligned for the schema; pointer fields retain their native lifetime rules.
  /// Original must invoke the real operation once and refresh its POST payload.
  /// Native pointers are not retained or made safe by this service.
  pub unsafe fn invoke<R>(
    &self,
    operation: u64,
    object: LifecycleObject<'_>,
    payload: &mut [u8],
    original: impl FnOnce(&mut [u8]) -> R
  ) -> R {
    let Some(op) = self.operations.get(&operation) else {
      return original(payload);
    };
    if !self.has_interest(operation) {
      return self.original_only(operation, object.receiver, || original(payload));
    }
    if self.registry.is_closed() || payload.len() != op.payload_size as usize || object.name.len() > MAX_NAME {
      return original(payload);
    }
    let Some(_scope) = Scope::enter((self.registry.generation(), operation, object.receiver as usize)) else {
      return original(payload);
    };
    let Ok(invocation) = self
      .invocation
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_add(1))
    else {
      return original(payload);
    };
    let Ok(candidates) = self.registry.snapshot(self.registry.cutoff(), |l| {
      l.operation == operation && l.filter.matches(&object)
    }) else {
      return original(payload);
    };
    let mut participants: Vec<(u64, AdmissionGuard)> = Vec::new();
    self.phase(op, invocation, PRE, &object, payload, &candidates, &mut participants);
    let result = original(payload);
    if op.capabilities & PRE_ONLY == 0 {
      self.phase(op, invocation, POST, &object, payload, &candidates, &mut participants);
    }
    result
  }
  fn phase(
    &self,
    op: &ObjectLifecycleOperation,
    invocation: u64,
    phase: u32,
    object: &LifecycleObject<'_>,
    payload: &[u8],
    candidates: &[crate::callbacks::Candidate<Listener>],
    participants: &mut Vec<(u64, AdmissionGuard)>
  ) {
    for candidate in candidates.iter().filter(|c| c.registration.data.phase == phase) {
      let Ok(mut lease) = self.registry.admit(candidate) else {
        continue;
      };
      if !participants.iter().any(|(id, _)| *id == candidate.session_id) {
        if let Some(admission) = lease.take_session() {
          participants.push((candidate.session_id, admission));
        }
      }
      let valid =
        op.capabilities & if phase == PRE { RECEIVER_PRE } else { RECEIVER_POST } != 0 && !object.receiver.is_null();
      let event = AnObjectLifecycleEventV1 {
        header: header::<AnObjectLifecycleEventV1>(),
        phase,
        operation: op.id,
        invocation,
        receiver: if valid { object.receiver } else { std::ptr::null_mut() },
        object_id: object.id,
        name: if object.name.is_empty() {
          std::ptr::null()
        } else {
          object.name.as_ptr()
        },
        name_len: object.name.len() as u32,
        payload_size: payload.len() as u32,
        payload: if payload.is_empty() {
          std::ptr::null()
        } else {
          payload.as_ptr().cast()
        },
        flags: if valid { RECEIVER_VALID } else { 0 } | if phase == POST { ORIGINAL_RETURNED } else { 0 },
        reserved: 0
      };
      let l = &candidate.registration.data;
      let status = unsafe { (l.callback)(l.userdata as *mut c_void, &event) };
      if status != AN_OK {
        self.registry.fault(candidate, status);
      }
    }
  }
}
