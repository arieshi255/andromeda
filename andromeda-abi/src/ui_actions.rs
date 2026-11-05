//! Optional host-dispatched plugin UI actions.
//!
//! `ui.actions` is deliberately separate from `ui.immediate`: it only admits
//! plugin-owned callbacks which the host invokes on the render owner before
//! that plugin's normal frame callback.  The host owns registration admission;
//! the plugin owns the userdata and any window state.

use crate::{AnHeader, AnStatus};
use core::ffi::c_void;

pub const UI_ACTIONS_NAMESPACE: &str = "ui.actions";
pub const UI_ACTIONS_ABI_MAJOR: u32 = 1;
pub const UI_ACTIONS_ABI_MINOR: u32 = 0;
pub const UI_ACTIONS_TAG: u64 = 0x414e_5549_4143_5431;

/// A plugin-owned action callback. Frame and scope tokens are borrowed for the
/// duration of the call and are valid only for that serialized invocation. The
/// render owner may change OS threads between invocations; callback userdata
/// and reachable state must remain valid with exclusive synchronized access.
pub type AnUiActionFn = unsafe extern "C" fn(frame_token: u64, scope_token: u64, user: *mut c_void) -> AnStatus;

/// Registers the optional callbacks for the calling host session. A null
/// callback means that capability is absent. The host does not own `user` and
/// automatically closes admission when the session stops or is revoked.
/// Registered userdata must support serialized callbacks on different OS
/// threads; this API does not make thread-affine state portable or verify its
/// synchronization and lifetime preconditions. There is no stable old-thread
/// or thread-local initialization guarantee, and violating these requirements
/// may be undefined behavior.
pub type AnUiActionsRegisterFn = unsafe extern "C" fn(
  session: *mut c_void,
  main: Option<AnUiActionFn>,
  config: Option<AnUiActionFn>,
  user: *mut c_void
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnUiActionsV1 {
  pub header: AnHeader,
  pub register_actions: Option<AnUiActionsRegisterFn>
}

impl Default for AnUiActionsV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      register_actions: None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn ui_actions_layout_is_windows_x64_c_layout() {
    assert_eq!(size_of::<AnUiActionsV1>(), 24);
    assert_eq!(align_of::<AnUiActionsV1>(), 8);
    assert_eq!(offset_of!(AnUiActionsV1, register_actions), 16);
    println!("UI_ACTIONS_ABI_BODY_DONE table=24");
  }
}
