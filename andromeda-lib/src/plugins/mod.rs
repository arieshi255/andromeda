pub(crate) mod common_api;
mod inventory;
mod loader;
pub(crate) mod packages;
pub mod repositories;

pub use inventory::{PluginLogo, PluginState, PluginView};
pub(crate) use loader::ui_actions_interface_publication;
pub use loader::{
  can_enable, draw_plugins, installed_plugins, request_disable, request_enable, request_open_config_ui,
  request_open_main_ui, stage_directory, stage_installed, stage_installed_outcome, StageInstalledOutcome
};
pub(crate) use loader::{discovery_error, notify_render_owner_change};
pub(crate) use loader::{
  install_plugin_message_policy, install_plugin_messages, plugin_messages_interface_publication
};
pub(crate) use loader::{lifecycle_event_active, publish_host_init_complete, publish_render_available};
pub(crate) use loader::{ui_callback_authorized, with_callback_scope, CallbackKind};

pub(crate) fn common_services() -> &'static andromeda_common::services::CommonServices {
  common_api::services()
}

pub(crate) fn session_access() -> std::sync::Arc<dyn andromeda_common::adapters::SessionAccess> {
  loader::session_access()
}

pub(crate) fn session_runtime_access() -> std::sync::Arc<dyn crate::adapters::SessionRuntimeAccess> {
  loader::session_runtime_access()
}
