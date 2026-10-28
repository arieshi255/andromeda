use std::sync::{Mutex, OnceLock};

use andromeda_abi::{AN_OK, AN_STATUS_FAULT, AnStatus};
use andromeda_common::lifecycle::LifecycleRuntime;

struct PublicationState {
  capability_revision: u64
}

pub(crate) struct HostPublicationCoordinator {
  state: Mutex<PublicationState>
}

impl HostPublicationCoordinator {
  fn new() -> Self {
    Self {
      state: Mutex::new(PublicationState { capability_revision: 0 })
    }
  }

  pub(crate) fn publish_capability_change(&self) -> Result<u64, AnStatus> {
    let mut state = self.state.lock().map_err(|_| AN_STATUS_FAULT)?;
    if state.capability_revision == u64::MAX {
      return Err(AN_STATUS_FAULT);
    }
    let next = state.capability_revision + 1;
    let status = LifecycleRuntime::new().publish(0, next);
    if status != AN_OK {
      return Err(status);
    }
    state.capability_revision = next;
    Ok(next)
  }

  pub(crate) fn publish_milestone(&self, readiness_bits: u64) -> AnStatus {
    let Ok(state) = self.state.lock() else {
      return AN_STATUS_FAULT;
    };
    LifecycleRuntime::new().publish(readiness_bits, state.capability_revision)
  }
}

static PRODUCTION: OnceLock<HostPublicationCoordinator> = OnceLock::new();

pub(crate) fn production() -> &'static HostPublicationCoordinator {
  PRODUCTION.get_or_init(HostPublicationCoordinator::new)
}

#[cfg(test)]
pub(crate) fn publish_test_capability_change() -> Result<u64, AnStatus> {
  production().publish_capability_change()
}

#[cfg(test)]
pub(crate) fn new_test_coordinator() -> HostPublicationCoordinator {
  HostPublicationCoordinator::new()
}
