mod native;
mod pe;
mod plan;
mod policy;

use std::sync::Arc;

use andromeda_common::bootstrap::{BootstrapObservation, EarlyBootstrapAdapter, EarlyBootstrapPlan};

const FFXIV_BOOTSTRAP_ID: &str = "ffxiv.bootstrap";

struct FfxivBootstrapAdapter;

impl EarlyBootstrapAdapter for FfxivBootstrapAdapter {
  fn id(&self) -> &str {
    FFXIV_BOOTSTRAP_ID
  }

  fn prepare(&self, observation: &BootstrapObservation) -> Result<Option<Arc<dyn EarlyBootstrapPlan>>, String> {
    if !observation
      .executable_name
      .eq_ignore_ascii_case(policy::FFXIV_EXECUTABLE)
    {
      return Ok(None);
    }
    if observation.architecture != "amd64" {
      return Err(format!(
        "FFXIV bootstrap requires amd64, observed {}",
        observation.architecture
      ));
    }
    Ok(Some(Arc::new(plan::FfxivBootstrapPlan::new())))
  }
}

pub fn factory() -> Arc<dyn EarlyBootstrapAdapter> {
  Arc::new(FfxivBootstrapAdapter)
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_common::bootstrap::BootstrapObservation;

  #[test]
  fn unknown_executable_is_fail_closed_before_any_native_plan() {
    let result = factory().prepare(&BootstrapObservation {
      executable_name: String::from("unknown.exe"),
      architecture: String::from("amd64")
    });
    assert!(matches!(result, Ok(None)));
  }

  #[test]
  fn known_executable_with_wrong_architecture_fails_closed() {
    let result = factory().prepare(&BootstrapObservation {
      executable_name: String::from(policy::FFXIV_EXECUTABLE),
      architecture: String::from("x86")
    });
    assert!(result.is_err());
  }

  #[test]
  fn known_executable_and_architecture_only_prepare_a_deferred_plan() {
    let result = factory().prepare(&BootstrapObservation {
      executable_name: String::from(policy::FFXIV_EXECUTABLE),
      architecture: String::from("amd64")
    });
    assert!(matches!(result, Ok(Some(_))));
  }
}
