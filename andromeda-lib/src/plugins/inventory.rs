//! Public, callback-free plugin inventory values for the host UI boundary.

/// Decoded once on the discovery worker, shared by inventory snapshots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginLogo {
  pub size: [usize; 2],
  pub rgba: Vec<u8>
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginState {
  Discovered,
  Loading,
  Loaded,
  Unloaded,
  Failed,
  Incompatible,
  Quarantined,
  RestartRequired
}

impl PluginState {
  pub fn is_loaded(&self) -> bool {
    matches!(self, Self::Loaded)
  }

  pub fn needs_attention(&self) -> bool {
    matches!(
      self,
      Self::Failed | Self::Incompatible | Self::Quarantined | Self::RestartRequired
    )
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginView {
  pub id: String,
  /// Selected managed version, or `None` for an unmanaged legacy manifest.
  pub version: Option<String>,
  /// Repository provenance for the selected managed package.
  pub repository_url: Option<String>,
  pub name: String,
  pub description: Option<String>,
  pub logo: Option<std::sync::Arc<PluginLogo>>,
  pub game_support: String,
  pub state: PluginState,
  pub detail: Option<String>,
  pub resident: bool,
  pub has_main_ui: bool,
  pub has_config_ui: bool
}
