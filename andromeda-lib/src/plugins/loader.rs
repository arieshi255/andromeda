#[path = "parser.rs"]
mod parser;

mod catalog;
mod discovery;
mod dispatch;
mod event_budget;
mod interfaces;
mod model;
mod native_loader;
mod session;

pub use catalog::installed_plugins;
pub(crate) use catalog::notify_render_owner_change;
pub use discovery::{request_disable, stage_directory};
pub use dispatch::draw_plugins;
#[cfg(test)]
pub(crate) use dispatch::initialize_test_host;
pub(crate) use dispatch::{lifecycle_event_active, publish_host_init_complete, publish_render_available};
pub(crate) use session::{checked_session_id, session_access, session_runtime_access};

#[cfg(test)]
mod tests;
