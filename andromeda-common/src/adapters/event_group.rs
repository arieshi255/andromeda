//! Compose independently owned event services without game-specific host glue.
use super::{AdapterEventDrain, AdapterEventOutcome, AdapterEventPass, SharedEventDrain};
use andromeda_abi::{AN_OK, AnStatus};

pub struct EventDrainGroup {
  drains: Vec<SharedEventDrain>
}
impl EventDrainGroup {
  pub fn new(drains: Vec<SharedEventDrain>) -> Self {
    Self { drains }
  }
}
impl AdapterEventDrain for EventDrainGroup {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    for drain in &self.drains {
      if let Err(status) = drain.bind_session(id, context) {
        self.close_session(id);
        return Err(status);
      }
    }
    Ok(())
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    for drain in &self.drains {
      let status = drain.activate_session(id);
      if status != AN_OK {
        self.close_session(id);
        return status;
      }
    }
    AN_OK
  }
  fn close_session(&self, id: u64) {
    for drain in &self.drains {
      drain.close_session(id);
    }
  }
  fn session_quiescent(&self, id: u64) -> bool {
    let mut quiescent = true;
    for drain in &self.drains {
      quiescent &= drain.session_quiescent(id);
    }
    quiescent
  }
  fn session_failure(&self, id: u64) -> Option<AnStatus> {
    self.drains.iter().find_map(|d| d.session_failure(id))
  }
  fn rebind_session(&self, id: u64, previous: std::thread::ThreadId, replacement: std::thread::ThreadId) -> AnStatus {
    let mut rebound = 0;
    for drain in &self.drains {
      let status = drain.rebind_session(id, previous, replacement);
      if status != AN_OK {
        // A group is one serialized service boundary. Undo any earlier
        // service-local changes if a later service cannot rebind.
        for applied in self.drains[..rebound].iter().rev() {
          let _ = applied.rebind_session(id, replacement, previous);
        }
        return status;
      }
      rebound += 1;
    }
    AN_OK
  }
  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    let passes = self
      .drains
      .iter()
      .map(|d| d.begin_pass().map(|p| (p, false)))
      .collect::<Result<Vec<_>, _>>()?;
    Ok(Box::new(GroupPass { passes, cursor: 0 }))
  }
}
struct GroupPass<'a> {
  passes: Vec<(Box<dyn AdapterEventPass + 'a>, bool)>,
  cursor: usize
}
impl AdapterEventPass for GroupPass<'_> {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, AnStatus> {
    for _ in 0..self.passes.len() {
      let index = self.cursor % self.passes.len();
      self.cursor = (index + 1) % self.passes.len();
      let (pass, done) = &mut self.passes[index];
      if *done {
        continue;
      }
      match pass.step()? {
        Some(outcome) => return Ok(Some(outcome)),
        None => *done = true
      }
    }
    Ok(None)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering}
  };
  struct Drain {
    closed: AtomicBool,
    quiet: AtomicBool,
    quiescent_polls: AtomicUsize,
    cleanup_observed: AtomicBool,
    status: AnStatus
  }
  impl AdapterEventDrain for Drain {
    fn bind_session(&self, _: u64, _: usize) -> Result<(), AnStatus> {
      Ok(())
    }
    fn activate_session(&self, _: u64) -> AnStatus {
      self.status
    }
    fn close_session(&self, _: u64) {
      self.closed.store(true, Ordering::Release);
    }
    fn session_quiescent(&self, _: u64) -> bool {
      self.quiescent_polls.fetch_add(1, Ordering::Relaxed);
      let quiet = self.quiet.load(Ordering::Acquire);
      if self.closed.load(Ordering::Acquire) && quiet {
        self.cleanup_observed.store(true, Ordering::Release);
      }
      quiet
    }
    fn session_failure(&self, _: u64) -> Option<AnStatus> {
      (self.status != AN_OK).then_some(self.status)
    }
    fn rebind_session(&self, _: u64, _: std::thread::ThreadId, _: std::thread::ThreadId) -> AnStatus {
      // This fixture is deliberately stateless; production owner-affine
      // drains must implement real routing instead of inheriting this case.
      AN_OK
    }
    fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
      Ok(Box::new(GroupPass {
        passes: Vec::new(),
        cursor: 0
      }))
    }
  }
  #[test]
  fn group_requires_every_service_quiet_and_closes_partial_activation() {
    let a = Arc::new(Drain {
      closed: AtomicBool::new(false),
      quiet: AtomicBool::new(true),
      quiescent_polls: AtomicUsize::new(0),
      cleanup_observed: AtomicBool::new(false),
      status: AN_OK
    });
    let b = Arc::new(Drain {
      closed: AtomicBool::new(false),
      quiet: AtomicBool::new(false),
      quiescent_polls: AtomicUsize::new(0),
      cleanup_observed: AtomicBool::new(false),
      status: andromeda_abi::AN_STATUS_FAULT
    });
    let group = EventDrainGroup::new(vec![a.clone(), b.clone()]);
    group.bind_session(1, 1).unwrap();
    assert_eq!(group.activate_session(1), andromeda_abi::AN_STATUS_FAULT);
    assert!(a.closed.load(Ordering::Acquire) && b.closed.load(Ordering::Acquire));
    assert!(!group.session_quiescent(1));
    assert_eq!(group.session_failure(1), Some(andromeda_abi::AN_STATUS_FAULT));
    assert_eq!(
      group.rebind_session(1, std::thread::current().id(), std::thread::current().id()),
      AN_OK
    );
    b.quiet.store(true, Ordering::Release);
    assert!(group.session_quiescent(1));
    assert!(group.begin_pass().unwrap().step().unwrap().is_none());
    println!("EVENT_GROUP_BODY_DONE partial_activation=closed all_services=quiescent empty_pass=finite");
  }
  #[test]
  fn group_quiescence_polls_cleanup_after_busy_provider() {
    let first = Arc::new(Drain {
      closed: AtomicBool::new(false),
      quiet: AtomicBool::new(false),
      quiescent_polls: AtomicUsize::new(0),
      cleanup_observed: AtomicBool::new(false),
      status: AN_OK
    });
    let second = Arc::new(Drain {
      closed: AtomicBool::new(false),
      quiet: AtomicBool::new(true),
      quiescent_polls: AtomicUsize::new(0),
      cleanup_observed: AtomicBool::new(false),
      status: AN_OK
    });
    let group = EventDrainGroup::new(vec![first.clone(), second.clone()]);

    group.close_session(1);
    assert!(!group.session_quiescent(1));
    assert_eq!(first.quiescent_polls.load(Ordering::Acquire), 1);
    assert_eq!(second.quiescent_polls.load(Ordering::Acquire), 1);
    assert!(second.cleanup_observed.load(Ordering::Acquire));

    first.quiet.store(true, Ordering::Release);
    assert!(group.session_quiescent(1));
  }
}
