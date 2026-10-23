use std::sync::Arc;

pub struct BootstrapObservation {
  pub executable_name: String,
  pub architecture: String
}

pub trait EarlyBootstrapPlan: Send + Sync {
  fn install(&self) -> Result<(), String>;
}

pub trait EarlyBootstrapAdapter: Send + Sync {
  fn id(&self) -> &str;
  fn prepare(&self, observation: &BootstrapObservation) -> Result<Option<Arc<dyn EarlyBootstrapPlan>>, String>;
}
