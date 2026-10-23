pub(crate) mod common_api;
pub(crate) mod game_api;
mod inventory;
mod loader;

pub(crate) use game_api::verified_chat_target;
pub use inventory::{PluginState, PluginView};
pub(crate) use loader::notify_render_owner_change;
pub use loader::{draw_plugins, installed_plugins, request_disable, stage_directory};

pub(crate) fn common_services() -> &'static andromeda_common::services::CommonServices {
  common_api::services()
}

pub(crate) fn session_access() -> std::sync::Arc<dyn andromeda_common::adapters::SessionAccess> {
  loader::session_access()
}

pub(crate) fn session_runtime_access() -> std::sync::Arc<dyn crate::adapters::SessionRuntimeAccess> {
  loader::session_runtime_access()
}
