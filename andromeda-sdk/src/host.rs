use andromeda_abi::{
  self as abi, ABI_MAJOR, AnFfxivPlayerV1, AnHeader, AnHostV1, AnMemoryV1, AnRuntimeV1, AnScanV1, AnUiV1
};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use core::ptr;
use std::rc::Rc;

use crate::game_ffxiv::FfxivPlayer;
use crate::interface::{UiTableRaw, borrowed_str, checked_table_header, read_field, require_field};
use crate::memory::Memory;
use crate::runtime::Runtime;
use crate::scan::Scan;
use crate::status::{Result, result_from_status, unsupported};
use crate::ui::UiTable;

/// A validated borrowed host table. It is not `Send` or `Sync`: the host session
/// and its callbacks have thread and revocation semantics.
pub struct Host<'a> {
  pub(crate) ptr: *const AnHostV1,
  size: u32,
  _lifetime: PhantomData<&'a AnHostV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Host<'a> {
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

  pub fn session_context(&self) -> Result<*mut c_void> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, session_context))
  }

  pub fn log(&self, level: u32, message: &str) -> Result<()> {
    let log = read_field::<Option<abi::AnLogFn>>(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, log))?;
    let log = log.ok_or(unsupported())?;
    result_from_status(unsafe { log(self.session_context()?, level, borrowed_str(message)) })
  }

  pub fn ui(&self) -> Result<UiTable<'a>> {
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
        borrowed_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output.cast::<AnUiV1>(), ABI_MAJOR, 0)?;
    Ok(UiTable::from_raw(UiTableRaw {
      ptr: output.cast::<AnUiV1>(),
      size
    }))
  }

  pub fn runtime(&self) -> Result<Runtime<'a>> {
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
        borrowed_str("common.runtime"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output.cast::<AnRuntimeV1>(), ABI_MAJOR, 0)?;
    Ok(Runtime {
      ptr: output.cast::<AnRuntimeV1>(),
      size,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  fn query_interface(&self, name: &str) -> Result<(*const c_void, u32)> {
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
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output, ABI_MAJOR, 0)?;
    Ok((output, size))
  }

  pub fn memory(&self) -> Result<Memory<'a>> {
    let (ptr, size) = self.query_interface("common.memory")?;
    Ok(Memory {
      ptr: ptr.cast::<AnMemoryV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn scan(&self) -> Result<Scan<'a>> {
    let (ptr, size) = self.query_interface("common.scan")?;
    Ok(Scan {
      ptr: ptr.cast::<AnScanV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn ffxiv_player(&self) -> Result<FfxivPlayer<'a>> {
    let (ptr, size) = self.query_interface("game.ffxiv.player")?;
    Ok(FfxivPlayer {
      ptr: ptr.cast::<AnFfxivPlayerV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }
}
