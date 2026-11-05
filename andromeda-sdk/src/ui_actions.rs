//! Optional render-owner dispatch for plugin-owned main/config UI actions.

use andromeda_abi::ui_actions::{
  AnUiActionFn, AnUiActionsRegisterFn, AnUiActionsV1, UI_ACTIONS_ABI_MAJOR, UI_ACTIONS_ABI_MINOR
};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::offset_of;
use std::rc::Rc;

use crate::interface::{checked_table_header, read_field, require_field};
use crate::status::{Result, result_from_status, unsupported};

/// A borrowed view of the optional `ui.actions` service.
pub struct UiActions<'a> {
  context: *mut c_void,
  register_actions: AnUiActionsRegisterFn,
  _lifetime: PhantomData<&'a AnUiActionsV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiActions<'a> {
  pub(crate) fn from_raw(ptr: *const AnUiActionsV1, size: u32, context: *mut c_void) -> Result<Self> {
    let checked_size = checked_table_header(ptr, UI_ACTIONS_ABI_MAJOR, UI_ACTIONS_ABI_MINOR)?;
    if checked_size != size {
      return Err(crate::status::table_version_error());
    }
    require_field::<Option<AnUiActionsRegisterFn>>(size, offset_of!(AnUiActionsV1, register_actions))?;
    Ok(Self {
      context,
      register_actions: read_field::<Option<AnUiActionsRegisterFn>>(
        ptr.cast::<u8>(),
        size,
        offset_of!(AnUiActionsV1, register_actions)
      )?
      .ok_or(unsupported())?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Registers the optional callbacks for this plugin's session.
  ///
  /// # Safety
  ///
  /// `user` and both callback functions must remain valid until the plugin has
  /// stopped and the host has revoked the session, including serialized calls
  /// delivered on different OS threads. The host never frees user data.
  /// Callbacks run synchronously on the render owner and receive valid
  /// frame/scope tokens only for that invocation. Userdata and callback-
  /// reachable state must support exclusive, non-reentrant access with the
  /// necessary synchronization and happens-before relationship across owner
  /// thread handoffs; this is not permission to share an `Rc` with owner TLS
  /// or other thread-affine state. The host does not detect or repair invalid
  /// userdata/thread-affinity use; violating these requirements may be
  /// undefined behavior.
  pub unsafe fn register_raw(
    &self,
    main: Option<AnUiActionFn>,
    config: Option<AnUiActionFn>,
    user: *mut c_void
  ) -> Result<()> {
    if main.is_none() && config.is_none() {
      return Err(crate::status::invalid());
    }
    result_from_status(unsafe { (self.register_actions)(self.context, main, config, user) })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::{AN_OK, AN_STATUS_INVALID_ARGUMENT, AnHeader, AnStatus};
  use std::sync::atomic::{AtomicUsize, Ordering};

  static REGISTERED: AtomicUsize = AtomicUsize::new(0);

  unsafe extern "C" fn register(
    session: *mut c_void,
    main: Option<AnUiActionFn>,
    config: Option<AnUiActionFn>,
    user: *mut c_void
  ) -> AnStatus {
    if session.is_null() || main.is_none() || config.is_some() || user.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    REGISTERED.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn callback(_: u64, _: u64, _: *mut c_void) -> AnStatus {
    AN_OK
  }

  #[test]
  fn raw_registration_forwards_optional_callbacks_and_userdata() {
    REGISTERED.store(0, Ordering::Relaxed);
    let table = AnUiActionsV1 {
      header: AnHeader {
        struct_size: size_of::<AnUiActionsV1>() as u32,
        major: UI_ACTIONS_ABI_MAJOR,
        minor: UI_ACTIONS_ABI_MINOR
      },
      register_actions: Some(register)
    };
    let actions = UiActions::from_raw(&table, size_of::<AnUiActionsV1>() as u32, 1usize as *mut c_void).unwrap();
    assert_eq!(
      unsafe { actions.register_raw(Some(callback), None, 2usize as *mut c_void) },
      Ok(())
    );
    assert_eq!(REGISTERED.load(Ordering::Relaxed), 1);
    assert_eq!(
      unsafe { actions.register_raw(None, None, 2usize as *mut c_void) }
        .unwrap_err()
        .raw(),
      AN_STATUS_INVALID_ARGUMENT
    );
  }
}
