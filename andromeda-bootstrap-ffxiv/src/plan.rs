use std::sync::Mutex;

use andromeda_common::bootstrap::EarlyBootstrapPlan;

use crate::native::{self, ResidentOwners};

enum Attempt {
  Pending,
  Finished
}

pub struct FfxivBootstrapPlan {
  attempt: Mutex<Attempt>,
  owners: Mutex<ResidentOwners>
}

impl FfxivBootstrapPlan {
  pub(crate) fn new() -> Self {
    Self {
      attempt: Mutex::new(Attempt::Pending),
      owners: Mutex::new(ResidentOwners::default())
    }
  }
}

impl EarlyBootstrapPlan for FfxivBootstrapPlan {
  fn install(&self) -> Result<(), String> {
    let mut attempt = self
      .attempt
      .lock()
      .map_err(|_| String::from("FFXIV bootstrap attempt lock poisoned"))?;
    if !matches!(*attempt, Attempt::Pending) {
      return Err(String::from("FFXIV bootstrap installation was already attempted"));
    }
    let result = {
      let mut owners = self
        .owners
        .lock()
        .map_err(|_| String::from("FFXIV bootstrap owner lock poisoned"))?;
      native::install_all(&mut owners)
    };
    *attempt = Attempt::Finished;
    result
  }
}
