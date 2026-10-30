use super::*;
use crate::callbacks::Candidate;
use andromeda_native::support::AdmissionGuard;
use std::cell::RefCell;

thread_local! { static ACTIVE: RefCell<Vec<(u64,u64)>> = const { RefCell::new(Vec::new()) }; }
struct Scope((u64, u64));
impl Scope {
  fn enter(owner: u64, operation: u64) -> Option<Self> {
    ACTIVE.with(|active| {
      let mut active = active.borrow_mut();
      if active.contains(&(owner, operation)) {
        return None;
      }
      active.push((owner, operation));
      Some(Self((owner, operation)))
    })
  }
}
impl Drop for Scope {
  fn drop(&mut self) {
    ACTIVE.with(|active| {
      let removed = active.borrow_mut().pop();
      debug_assert_eq!(removed, Some(self.0));
    });
  }
}
#[repr(align(8))]
struct Scratch([u8; MAX_PAYLOAD]);

impl InterceptionService {
  /// Invoke an adapter-described operation on its original native caller.
  /// # Safety
  /// The adapter must have verified the native source/ABI and own all receiver
  /// lifetimes through return. `payload` must exactly match the selected schema;
  /// `original` must invoke the actual original once, using the supplied bytes.
  /// Suppression must be meaningful/safe for the operation's advertised contract.
  pub unsafe fn invoke(
    &self,
    operation: u64,
    payload: &mut [u8],
    original: impl FnOnce(&mut [u8])
  ) -> InterceptionOutcome {
    let original_only = |payload: &mut [u8]| {
      original(payload);
      InterceptionOutcome {
        original_called: true,
        ..Default::default()
      }
    };
    let Some(spec) = self.operations.get(&operation) else {
      return original_only(payload);
    };
    if self.registry.is_closed() || payload.len() != spec.payload_size as usize {
      return original_only(payload);
    }
    let Some(_scope) = Scope::enter(self.registry.generation(), operation) else {
      return original_only(payload);
    };
    let Ok(invocation) = self
      .invocation
      .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_add(1))
    else {
      return original_only(payload);
    };
    let cutoff = self.registry.cutoff();
    let Ok(candidates) = self.registry.snapshot(cutoff, |l| l.operation == operation) else {
      return original_only(payload);
    };
    let mut baseline = Scratch([0; MAX_PAYLOAD]);
    baseline.0[..payload.len()].copy_from_slice(payload);
    let mut outcome = InterceptionOutcome::default();
    // A participant can supply data consumed by the original after PRE returns.
    // Retain session admission through the whole operation, so normal stop cannot
    // destroy plugin state while that native work is still in progress.
    let mut participants: Vec<(u64, AdmissionGuard)> = Vec::new();
    self.phase(
      spec,
      invocation,
      PRE,
      &candidates,
      payload,
      &mut outcome,
      &mut participants
    );
    if self.registry.is_closed() {
      payload.copy_from_slice(&baseline.0[..payload.len()]);
      outcome.suppressed = false;
    }
    if !outcome.suppressed {
      // Never catch/retry the original: a failure inside it must not cause a
      // second native invocation. The caller's normal unwind policy applies.
      original_only(payload);
      outcome.original_called = true;
    }
    self.phase(
      spec,
      invocation,
      POST,
      &candidates,
      payload,
      &mut outcome,
      &mut participants
    );
    outcome
  }

  fn phase(
    &self,
    spec: &InterceptionOperation,
    invocation: u64,
    phase: u32,
    candidates: &[Candidate<Listener>],
    payload: &mut [u8],
    outcome: &mut InterceptionOutcome,
    participants: &mut Vec<(u64, AdmissionGuard)>
  ) {
    let mutable = spec.capabilities & if phase == PRE { MUTATE_PRE } else { MUTATE_POST } != 0;
    for candidate in candidates.iter().filter(|c| c.registration.data.phase == phase) {
      let Ok(mut lease) = self.registry.admit(candidate) else {
        continue;
      };
      if !participants.iter().any(|(id, _)| *id == candidate.session_id) {
        if let Some(admission) = lease.take_session() {
          participants.push((candidate.session_id, admission));
        }
      }
      let mut scratch = Scratch([0; MAX_PAYLOAD]);
      scratch.0[..payload.len()].copy_from_slice(payload);
      let event = AnInterceptionEventV1 {
        header: header::<AnInterceptionEventV1>(),
        phase,
        operation: spec.id,
        invocation,
        payload: scratch.0.as_mut_ptr().cast(),
        payload_size: payload.len() as u32,
        flags: if mutable { PAYLOAD_MUTABLE } else { 0 } |
          if outcome.suppressed { SUPPRESSED } else { 0 } |
          if outcome.original_called { ORIGINAL_CALLED } else { 0 }
      };
      let mut decision = AnInterceptionDecisionV1 {
        header: header::<AnInterceptionDecisionV1>(),
        action: CONTINUE,
        reserved: 0
      };
      let listener = &candidate.registration.data;
      let status = unsafe { (listener.callback)(listener.userdata as *mut c_void, &event, &mut decision) };
      outcome.callbacks = outcome.callbacks.saturating_add(1);
      let invalid = decision.header.struct_size != std::mem::size_of::<AnInterceptionDecisionV1>() as u32 ||
        decision.header.major != 1 ||
        decision.header.minor != 0 ||
        decision.reserved != 0 ||
        (decision.action != CONTINUE && decision.action != SUPPRESS) ||
        (decision.action == SUPPRESS && (phase != PRE || spec.capabilities & CAN_SUPPRESS == 0)) ||
        (!mutable && scratch.0[..payload.len()] != *payload);
      if status != AN_OK || invalid {
        self
          .registry
          .fault(candidate, if status != AN_OK { status } else { AN_STATUS_FAULT });
        continue;
      }
      if !self.registry.can_commit(candidate) {
        continue;
      }
      payload.copy_from_slice(&scratch.0[..payload.len()]);
      outcome.suppressed |= decision.action == SUPPRESS;
    }
  }
}
