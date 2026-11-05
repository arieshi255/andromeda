use andromeda_abi::ui_actions::AnUiActionFn;
use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_NOT_READY, AN_STATUS_VERSION,
  AnHeader, AnHostV1, AnPluginV1, AnStatus
};
use core::ffi::c_void;
use core::mem::size_of;
use core::ptr;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::host::Host;
use crate::interface::checked_table_header;
use crate::status::{Result, Status, invalid, unsupported};
use crate::ui::UiFrame;

/// A plugin implemented entirely in Rust but exported only through the C ABI.
///
/// Lifecycle callbacks are serialized, but the host may deliver them on
/// different render callback threads over the plugin lifetime. This trait
/// intentionally has no `Send` or `Sync` bound and makes no promise that
/// persistent plugin state is `Send`. Implementing `Plugin` does not establish
/// portability across callback threads, and the SDK does not verify the
/// implementation's state, synchronization, happens-before, or reentrancy
/// properties. A plugin must not use this contract as permission to share an
/// `Rc` with owner-thread TLS or other thread-affine state. Borrowed
/// callback-local [`Host`] and [`UiFrame`] values remain scoped and are
/// neither `Send` nor `Sync`; their non-`Send` status does not make persistent
/// plugin state portable. Stable-thread/TLS-dependent legacy plugins retain
/// that compatibility caveat. The SDK provides no safe cross-thread runner;
/// cross-thread invocation occurs only through the unsafe FFI boundary.
pub trait Plugin: Default + 'static {
  /// Opt-in capability flags. Hosts that predate `ui.actions` simply leave
  /// these capabilities unavailable.
  const HAS_MAIN_UI: bool = false;
  const HAS_CONFIG_UI: bool = false;

  fn start(&mut self, _host: &Host<'_>) -> Result<()> {
    Ok(())
  }

  fn frame(&mut self, ui: &mut UiFrame<'_>) -> Result<()>;

  /// Opens the plugin-owned main window. The default is an absent capability.
  fn open_main_ui(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    Err(unsupported())
  }

  /// Opens the plugin-owned configuration window. The default is an absent capability.
  fn open_config_ui(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    Err(unsupported())
  }

  fn stop(&mut self, _reason: u32) -> Result<()> {
    Ok(())
  }
}

struct PluginSlot<P: Plugin> {
  plugin: P,
  host: *const AnHostV1
}

fn entry_inner<P: Plugin>(
  requested_major: u32,
  host: *const AnHeader,
  out_plugin: *mut c_void,
  capacity: u32
) -> Result<()> {
  if requested_major != ABI_MAJOR {
    return Err(Status(AN_STATUS_VERSION));
  }
  if host.is_null() || out_plugin.is_null() {
    return Err(invalid());
  }
  if capacity < size_of::<AnPluginV1>() as u32 {
    return Err(Status(AN_STATUS_BUFFER_TOO_SMALL));
  }
  let host = host.cast::<AnHostV1>();
  let _host_header_size = checked_table_header(host, ABI_MAJOR, 0)?;
  let slot = Box::new(PluginSlot {
    plugin: P::default(),
    host: ptr::null()
  });
  let context = Box::into_raw(slot).cast::<c_void>();
  let descriptor = AnPluginV1 {
    header: AnHeader {
      struct_size: size_of::<AnPluginV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    plugin_context: context,
    start: Some(start_callback::<P>),
    frame: Some(frame_callback::<P>),
    stop: Some(stop_callback::<P>)
  };
  // All validation and fallible construction precede this bounded copy. The
  // descriptor is complete, so no caller bytes are touched on any error path.
  unsafe {
    ptr::copy_nonoverlapping(
      (&descriptor as *const AnPluginV1).cast::<u8>(),
      out_plugin.cast::<u8>(),
      size_of::<AnPluginV1>()
    )
  }
  Ok(())
}

/// C export implementation used by [`export_plugin!`].
///
/// # Safety
///
/// The caller must provide a readable `host` header and writable
/// `out_plugin` storage for `capacity` bytes, and must keep the host tables,
/// plugin context, callbacks, and every callback-reachable allocation valid
/// for their documented lifetimes. The host serializes callbacks but may
/// hand them to different OS threads, so `P` and its persistent state must
/// remain valid under that execution model. Mutable plugin state must have
/// exclusive, non-reentrant access, with synchronization and a happens-before
/// relationship across owner-thread handoffs. Worker and native command
/// callbacks must not access the plugin state in a way that violates that
/// exclusivity. This unsafe boundary does not establish those properties or
/// make a non-`Send` implementation portable.
pub unsafe fn entry<P: Plugin>(
  requested_major: u32,
  host: *const AnHeader,
  out_plugin: *mut c_void,
  capacity: u32
) -> AnStatus {
  match catch_unwind(AssertUnwindSafe(|| {
    entry_inner::<P>(requested_major, host, out_plugin, capacity)
  })) {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn start_callback<P: Plugin>(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    let host = unsafe { Host::from_raw(host) }?;
    slot.host = host.ptr;
    slot.plugin.start(&host)?;
    if P::HAS_MAIN_UI || P::HAS_CONFIG_UI {
      match host.ui_actions() {
        Ok(actions) => unsafe {
          actions.register_raw(
            P::HAS_MAIN_UI.then_some(main_action_callback::<P> as AnUiActionFn),
            P::HAS_CONFIG_UI.then_some(config_action_callback::<P> as AnUiActionFn),
            context
          )
        },
        Err(status)
          if status.raw() == andromeda_abi::AN_STATUS_NOT_FOUND ||
            status.raw() == andromeda_abi::AN_STATUS_UNSUPPORTED =>
        {
          Ok(())
        }
        Err(status) => Err(status)
      }
    } else {
      Ok(())
    }
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn main_action_callback<P: Plugin>(
  frame_token: u64,
  scope_token: u64,
  user: *mut c_void
) -> AnStatus {
  action_callback::<P>(user, frame_token, scope_token, |plugin, ui| plugin.open_main_ui(ui))
}

unsafe extern "C" fn config_action_callback<P: Plugin>(
  frame_token: u64,
  scope_token: u64,
  user: *mut c_void
) -> AnStatus {
  action_callback::<P>(user, frame_token, scope_token, |plugin, ui| plugin.open_config_ui(ui))
}

fn action_callback<P: Plugin>(
  user: *mut c_void,
  frame_token: u64,
  scope_token: u64,
  callback: impl FnOnce(&mut P, &mut UiFrame<'_>) -> Result<()>
) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if user.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(user.cast::<PluginSlot<P>>()) };
    if slot.host.is_null() {
      return Err(Status(AN_STATUS_NOT_READY));
    }
    let host = unsafe { Host::from_raw(slot.host) }?;
    let ui = host.ui()?;
    let mut frame = ui.frame(frame_token, scope_token);
    callback(&mut slot.plugin, &mut frame)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn frame_callback<P: Plugin>(context: *mut c_void, frame_token: u64, scope_token: u64) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    if slot.host.is_null() {
      return Err(Status(AN_STATUS_NOT_READY));
    }
    let host = unsafe { Host::from_raw(slot.host) }?;
    let ui = host.ui()?;
    // The only construction of the frame is at this validated callback boundary.
    let mut frame = ui.frame(frame_token, scope_token);
    slot.plugin.frame(&mut frame)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn stop_callback<P: Plugin>(context: *mut c_void, reason: u32) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    slot.plugin.stop(reason)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

/// Generate the sole C ABI export for a Rust plugin type.
///
/// The generated unsafe function has the same safety preconditions as
/// [`entry`]. The macro does not inspect or establish callback-thread
/// portability, state synchronization, userdata lifetime, or reentrancy
/// guarantees for the plugin type.
#[macro_export]
macro_rules! export_plugin {
  ($plugin:ty) => {
    #[unsafe(no_mangle)]
    /// # Safety
    ///
    /// The caller must uphold the safety contract documented on `entry`,
    /// including valid pointers/lifetimes and exclusive, synchronized plugin
    /// state across serialized callbacks that may run on different threads.
    pub unsafe extern "C" fn andromeda_plugin_entry(
      requested_major: u32,
      host: *const $crate::AnHeader,
      out_plugin: *mut ::core::ffi::c_void,
      capacity: u32
    ) -> $crate::AnStatus {
      unsafe { $crate::entry::<$plugin>(requested_major, host, out_plugin, capacity) }
    }
  };
}
