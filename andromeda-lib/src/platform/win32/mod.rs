//! Canonical Win32 platform boundary for the payload UI.
//!
//! `state` owns the one queue, HWND generation, and snapshot/output handoff.
//! `window` owns subclassing and teardown; `input` is the bounded producer and
//! Present-thread consumer; the remaining modules own their native concern.

mod capture;
mod clipboard;
mod cursor;
mod ime;
mod input;
mod output;
mod shortcut;
mod state;
mod window;

pub(crate) use capture::publish_interactive_snapshot;
pub(crate) use cursor::{cursor_status, initialize_cursor_hook, set_override_host_cursor};
pub(crate) use input::{record_message, take_input};
pub(crate) use output::marshal_platform_output;
pub(crate) use window::{bind_target, pixels_per_point, request_wndproc_install, window_generation};

#[cfg(andromeda_cursor_fixture)]
pub(crate) use cursor::fixture_hook_installed;
#[cfg(andromeda_cursor_fixture)]
pub(crate) use output::apply_platform_output;
#[cfg(andromeda_cursor_fixture)]
pub(crate) use window::install_wndproc;

#[cfg(test)]
pub(crate) use capture::bind_test_target;
#[cfg(andromeda_cursor_fixture)]
pub(crate) use capture::clear_interactive_snapshot;

#[cfg(test)]
mod tests;
