use std::sync::Arc;

use andromeda_common::bootstrap::EarlyBootstrapAdapter;

pub(crate) fn factories() -> Vec<Arc<dyn EarlyBootstrapAdapter>> {
  #[cfg(feature = "ffxiv")]
  {
    vec![andromeda_bootstrap_ffxiv::factory()]
  }

  #[cfg(not(feature = "ffxiv"))]
  {
    Vec::new()
  }
}
