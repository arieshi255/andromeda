use andromeda_abi::commands::{AnCommandsV1, COMMANDS_ABI_MAJOR, COMMANDS_ABI_MINOR, COMMANDS_NAMESPACE};
use andromeda_abi::ui_actions::{AnUiActionsV1, UI_ACTIONS_ABI_MAJOR, UI_ACTIONS_ABI_MINOR, UI_ACTIONS_NAMESPACE};
use andromeda_abi::{self as abi, ABI_MAJOR, AnHeader, AnHostV1, AnMemoryV1, AnRuntimeV1, AnScanV1, AnUiV1};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use core::ptr;
use std::rc::Rc;

use crate::commands::Commands;
use crate::interface::{Interface, UiTableRaw, borrowed_str, checked_table_header, read_field, require_field};
use crate::memory::Memory;
use crate::runtime::Runtime;
use crate::scan::Scan;
use crate::status::{Result, result_from_status, unsupported};
use crate::ui::UiTable;
use crate::ui_actions::UiActions;

/// A validated borrowed host table for one plugin session.
///
/// `Host` is a non-owning view and is neither `Send` nor `Sync`. Its interface
/// pointers, session context, and callback capabilities are valid only for the
/// lifetime carried by `'a`; the host may revoke them when the session ends.
/// Keep host work on the callback thread for which the host grants it, and do
/// not retain this value or any interface view after that lifetime.
pub struct Host<'a> {
  pub(crate) ptr: *const AnHostV1,
  size: u32,
  _lifetime: PhantomData<&'a AnHostV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Host<'a> {
  /// Constructs a host view from the host table supplied to plugin start.
  ///
  /// # Safety
  ///
  /// `ptr` must point to a host table readable for the prefix declared by its
  /// header and valid for `'a`. This is normally called from the SDK trampoline.
  pub unsafe fn from_raw(ptr: *const AnHostV1) -> Result<Self> {
    let size = checked_table_header(ptr, ABI_MAJOR, 0)?;
    require_field::<*mut c_void>(size, offset_of!(AnHostV1, session_context))?;
    require_field::<abi::AnQueryInterfaceFn>(size, offset_of!(AnHostV1, query_interface))?;
    Ok(Self {
      ptr,
      size,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Returns the opaque session context used by the ABI callbacks.
  ///
  /// The pointer is borrowed from the host; the SDK never frees or extends its
  /// lifetime. It is useful only with the matching interface callbacks.
  pub fn session_context(&self) -> Result<*mut c_void> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, session_context))
  }

  /// Sends a borrowed UTF-8 message to the host logger.
  ///
  /// The message bytes are borrowed for this call only. A non-OK host status
  /// is returned as [`crate::Status`].
  pub fn log(&self, level: u32, message: &str) -> Result<()> {
    let log = read_field::<Option<abi::AnLogFn>>(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, log))?;
    let log = log.ok_or(unsupported())?;
    result_from_status(unsafe { log(self.session_context()?, level, borrowed_str(message)) })
  }

  /// Returns the immediate UI interface for use by [`crate::UiFrame`].
  ///
  /// UI methods belong on the host's frame callback path. A command callback
  /// runs on a native command thread and must not call this method or otherwise
  /// issue UI calls from that thread.
  pub fn ui(&self) -> Result<UiTable<'a>> {
    let table = self.query_interface("ui.immediate", ABI_MAJOR, 0, size_of::<AnHeader>() as u32)?;
    let size = table.size();
    Ok(UiTable::from_raw(UiTableRaw {
      ptr: table.as_ptr().cast::<AnUiV1>(),
      size
    }))
  }

  /// Returns the optional, borrowed game-neutral command service.
  ///
  /// The service is named `game.commands`; it carries normalized command
  /// tokens and borrowed argument spans, not a game-specific chat or UI API.
  /// Hosts that do not provide it return an unsupported/not-found status. The
  /// returned view does not own registrations, callbacks, or userdata.
  pub fn commands(&self) -> Result<Commands<'a>> {
    let table = self.query_interface(
      COMMANDS_NAMESPACE,
      COMMANDS_ABI_MAJOR,
      COMMANDS_ABI_MINOR,
      size_of::<AnHeader>() as u32
    )?;
    Commands::from_raw(
      table.as_ptr().cast::<AnCommandsV1>(),
      table.size(),
      self.session_context()?
    )
  }

  /// Returns the optional render-owner action service. Older hosts may report
  /// unsupported/not-found; plugins should then simply omit the capability.
  pub fn ui_actions(&self) -> Result<UiActions<'a>> {
    let table = self.query_interface(
      UI_ACTIONS_NAMESPACE,
      UI_ACTIONS_ABI_MAJOR,
      UI_ACTIONS_ABI_MINOR,
      size_of::<AnHeader>() as u32
    )?;
    UiActions::from_raw(
      table.as_ptr().cast::<AnUiActionsV1>(),
      table.size(),
      self.session_context()?
    )
  }

  /// Returns the common runtime information interface for this session.
  pub fn runtime(&self) -> Result<Runtime<'a>> {
    let table = self.query_interface("common.runtime", ABI_MAJOR, 0, size_of::<AnHeader>() as u32)?;
    let size = table.size();
    Ok(Runtime {
      ptr: table.as_ptr().cast::<AnRuntimeV1>(),
      size,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Negotiates a versioned interface table from this host session.
  ///
  /// `name`, `requested_major`, and `min_minor` identify the capability; the
  /// host writes a table only when it can provide at least `min_size` bytes.
  /// The returned [`Interface`] is a borrowed view, not an owned table or a
  /// lease. Query during an active lifecycle callback (normally `Plugin::start`)
  /// and use the result only while this host/session lifetime is valid. Do not
  /// query the host from `Plugin::stop`: stop has no host argument and the
  /// session may already be revoking callbacks.
  ///
  /// A version, size, or capability mismatch is reported as a [`crate::Status`]
  /// rather than being guessed around. Callers should preserve that distinction
  /// between an optional interface being absent and a native fault.
  pub fn query_interface(
    &self,
    name: &str,
    requested_major: u32,
    min_minor: u32,
    min_size: u32
  ) -> Result<Interface<'a>> {
    let query = read_field::<Option<abi::AnQueryInterfaceFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnHostV1, query_interface)
    )?
    .ok_or(unsupported())?;
    let mut output = ptr::null();
    let status = unsafe {
      query(
        self.session_context()?,
        borrowed_str(name),
        requested_major,
        min_minor,
        min_size,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output, requested_major, min_minor)?;
    if size < min_size {
      return Err(crate::status::table_version_error());
    }
    Interface::from_query(output, size, self.session_context()?)
  }

  /// Returns the common memory interface for this session.
  pub fn memory(&self) -> Result<Memory<'a>> {
    let table = self.query_interface("common.memory", ABI_MAJOR, 0, size_of::<AnHeader>() as u32)?;
    let ptr = table.as_ptr();
    let size = table.size();
    Ok(Memory {
      ptr: ptr.cast::<AnMemoryV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Returns the common module/scan interface for this session.
  pub fn scan(&self) -> Result<Scan<'a>> {
    let table = self.query_interface("common.scan", ABI_MAJOR, 0, size_of::<AnHeader>() as u32)?;
    let ptr = table.as_ptr();
    let size = table.size();
    Ok(Scan {
      ptr: ptr.cast::<AnScanV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }
}
