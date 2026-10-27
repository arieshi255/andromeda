use std::sync::Arc;

use andromeda_common::bootstrap::EarlyBootstrapAdapter;

#[cfg(all(feature = "proxy-dinput8", feature = "ffxiv"))]
compile_error!("proxy-dinput8 cannot be combined with ffxiv");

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
