//! Public, callback-free plugin inventory values for the host UI boundary.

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
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginView {
  pub id: String,
  pub name: String,
  pub state: PluginState,
  pub detail: Option<String>,
  pub resident: bool
}
