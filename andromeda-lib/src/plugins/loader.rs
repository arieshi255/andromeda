#[path = "parser.rs"]
mod parser;

mod catalog;
mod discovery;
mod dispatch;
mod interfaces;
mod model;
mod native_loader;
mod session;

pub use catalog::installed_plugins;
pub(crate) use catalog::notify_render_owner_change;
pub use discovery::{request_disable, stage_directory};
pub use dispatch::draw_plugins;
pub(crate) use session::{checked_session_id, session_access, session_runtime_access};

#[cfg(test)]
mod tests;
