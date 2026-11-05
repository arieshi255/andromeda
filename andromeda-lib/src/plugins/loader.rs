#[path = "parser.rs"]
mod parser;

mod catalog;
mod discovery;
mod dispatch;
mod event_budget;
mod interfaces;
mod model;
mod native_loader;
mod policy;
mod presentation;
mod render_lane;
mod session;
mod ui_actions;

pub use catalog::installed_plugins;
pub(crate) use catalog::notify_render_owner_change;
pub use discovery::{request_disable, request_open_config_ui, request_open_main_ui, stage_directory};
pub use dispatch::draw_plugins;
#[cfg(test)]
pub(crate) use dispatch::initialize_test_host;
pub(crate) use dispatch::{lifecycle_event_active, publish_host_init_complete, publish_render_available};
pub(crate) use session::{CallbackKind, ui_callback_authorized, with_callback_scope};
pub(crate) use session::{checked_session_id, session_access, session_runtime_access};
pub(crate) use session::{
  close_plugin_messages, install_plugin_message_policy, install_plugin_messages, plugin_messages_interface_publication,
  plugin_messages_service
};
pub(crate) use ui_actions::interface_publication as ui_actions_interface_publication;

#[cfg(test)]
mod tests;
