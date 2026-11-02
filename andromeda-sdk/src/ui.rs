use andromeda_abi::{
  self as abi, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_STALE, AnStatus, AnUiV1
};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::offset_of;
use core::num::NonZeroU64;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

const MAX_INPUT_TEXT_BYTES: usize = 64 * 1024;

use crate::interface::{UiTableRaw, borrowed_str, read_field};
use crate::status::{Result, invalid, result_from_status, unsupported};

/// Decorations for a shared host window. The close state remains plugin-owned.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowOptions {
  pub no_close_button: bool,
  pub no_title_bar: bool
}

impl WindowOptions {
  fn raw(self) -> u32 {
    (self.no_close_button as u32) | ((self.no_title_bar as u32) << 1)
  }
}

/// A borrowed, non-empty widget identifier. Zero is reserved and rejected.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Id(NonZeroU64);

impl Id {
  pub const fn new(value: u64) -> Option<Self> {
    match NonZeroU64::new(value) {
      Some(value) => Some(Self(value)),
      None => None
    }
  }

  pub const fn get(self) -> u64 {
    self.0.get()
  }
}

/// A validated, borrowed UI table. A table prefix may omit newer nullable
/// functions; each method checks its own field end before reading it.
pub struct UiTable<'a> {
  pub(crate) raw: UiTableRaw,
  pub(crate) _lifetime: PhantomData<&'a AnUiV1>,
  pub(crate) _not_send: PhantomData<Rc<()>>
}

impl<'a> UiTable<'a> {
  pub(crate) fn from_raw(raw: UiTableRaw) -> Self {
    Self {
      raw,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  fn function<F: Copy>(&self, field: usize) -> Result<Option<F>> {
    read_field(self.raw.ptr.cast::<u8>(), self.raw.size, field)
  }

  pub(crate) fn frame(self, frame_token: u64, scope_token: u64) -> UiFrame<'a> {
    // The only safe constructor for a frame is this host-validated table path;
    // the public raw constructor is deliberately absent.
    unsafe { UiFrame::from_validated(self.raw, frame_token, scope_token) }
  }
}

/// A frame-scoped UI facade. It is intentionally neither `Send` nor `Sync`, and
/// it cannot be constructed from safe application code or retained by the host.
pub struct UiFrame<'a> {
  raw: UiTableRaw,
  frame_token: u64,
  scope_token: u64,
  _lifetime: PhantomData<&'a mut ()>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiFrame<'a> {
  unsafe fn from_validated(raw: UiTableRaw, frame_token: u64, scope_token: u64) -> Self {
    Self {
      raw,
      frame_token,
      scope_token,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  fn panel_function(&self) -> Result<abi::AnUiPanelFn> {
    self
      .table()
      .function::<abi::AnUiPanelFn>(offset_of!(AnUiV1, panel))?
      .ok_or(unsupported())
  }

  fn table(&self) -> UiTable<'a> {
    UiTable {
      raw: self.raw,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  fn label_impl(&mut self, scope_token: u64, text: &str) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiLabelFn>(offset_of!(AnUiV1, label))?
      .ok_or(unsupported())?;
    result_from_status(unsafe { function(self.frame_token, scope_token, borrowed_str(text)) })
  }

  fn button_impl(&mut self, scope_token: u64, id: Id, text: &str) -> Result<bool> {
    let function = self
      .table()
      .function::<abi::AnUiButtonFn>(offset_of!(AnUiV1, button))?
      .ok_or(unsupported())?;
    let mut clicked = 0u8;
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        &mut clicked
      )
    })?;
    Ok(clicked != 0)
  }

  fn checkbox_impl(&mut self, scope_token: u64, id: Id, text: &str, value: &mut bool) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiCheckboxFn>(offset_of!(AnUiV1, checkbox))?
      .ok_or(unsupported())?;
    let mut raw_value = u8::from(*value);
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        &mut raw_value
      )
    })?;
    *value = raw_value != 0;
    Ok(())
  }

  fn slider_impl(&mut self, scope_token: u64, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiSliderF32Fn>(offset_of!(AnUiV1, slider_f32))?
      .ok_or(unsupported())?;
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        value,
        min,
        max
      )
    })
  }

  fn input_text_impl(
    &mut self,
    scope_token: u64,
    id: Id,
    label: &str,
    value: &mut String,
    max_bytes: usize
  ) -> Result<bool> {
    if max_bytes > MAX_INPUT_TEXT_BYTES || value.len() > max_bytes {
      return Err(invalid());
    }
    let function = self
      .table()
      .function::<abi::AnUiInputTextFn>(offset_of!(AnUiV1, input_text))?
      .ok_or(unsupported())?;

    // Use a transaction buffer so a malformed or failed host cannot partially
    // update the plugin's String. The host still edits caller-owned bytes.
    let mut bytes = vec![0u8; max_bytes];
    bytes[..value.len()].copy_from_slice(value.as_bytes());
    let mut len = value.len() as u32;
    let mut changed = 0u8;
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(label),
        bytes.as_mut_ptr(),
        &mut len,
        max_bytes as u32,
        &mut changed
      )
    })?;
    if changed > 1 || len as usize > max_bytes || len as usize > bytes.capacity() {
      return Err(invalid());
    }
    let output = std::str::from_utf8(&bytes[..len as usize]).map_err(|_| invalid())?;
    if changed != 0 {
      *value = output.to_owned();
    }
    Ok(changed != 0)
  }

  pub fn label(&mut self, text: &str) -> Result<()> {
    self.label_impl(self.scope_token, text)
  }

  pub fn button(&mut self, id: Id, text: &str) -> Result<bool> {
    self.button_impl(self.scope_token, id, text)
  }

  pub fn checkbox(&mut self, id: Id, text: &str, value: &mut bool) -> Result<()> {
    self.checkbox_impl(self.scope_token, id, text, value)
  }

  pub fn slider_f32(&mut self, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    if !min.is_finite() || !max.is_finite() || min > max {
      return Err(invalid());
    }
    self.slider_impl(self.scope_token, id, text, value, min, max)
  }

  /// Edits a bounded UTF-8 string and returns whether the host committed a change.
  /// The original string is unchanged when the call returns an error.
  pub fn input_text(&mut self, id: Id, label: &str, value: &mut String, max_bytes: usize) -> Result<bool> {
    self.input_text_impl(self.scope_token, id, label, value, max_bytes)
  }

  pub fn panel<F>(&mut self, id: Id, title: &str, body: F) -> Result<()>
  where
    F: for<'scope> FnOnce(&mut UiScope<'scope>) -> Result<()>
  {
    let function = self.panel_function()?;
    let mut call = PanelCall {
      table: self.raw,
      callback: Some(body)
    };
    result_from_status(unsafe {
      function(
        self.frame_token,
        self.scope_token,
        id.get(),
        borrowed_str(title),
        Some(panel_trampoline::<F>),
        (&mut call as *mut PanelCall<F>).cast::<c_void>()
      )
    })
  }

  /// Shows a shared window while preserving the caller's open/reopen state.
  /// A transition caused by the standard close control writes `false` to
  /// `is_open`; it never stops the plugin. Set it back to `true` to reopen.
  /// The value is synchronized even when the host returns an error, so callers
  /// must not discard it when handling the returned status.
  pub fn panel_with_options<F>(
    &mut self,
    id: Id,
    title: &str,
    options: WindowOptions,
    is_open: &mut bool,
    body: F
  ) -> Result<()>
  where
    F: for<'scope> FnOnce(&mut UiScope<'scope>) -> Result<()>
  {
    let function = self
      .table()
      .function::<abi::AnUiPanelExFn>(offset_of!(AnUiV1, panel_ex))?
      .ok_or(unsupported())?;
    let mut call = PanelCall {
      table: self.raw,
      callback: Some(body)
    };
    let mut raw_open = u8::from(*is_open);
    let result = result_from_status(unsafe {
      function(
        self.frame_token,
        self.scope_token,
        id.get(),
        borrowed_str(title),
        options.raw(),
        &mut raw_open,
        Some(panel_trampoline::<F>),
        (&mut call as *mut PanelCall<F>).cast::<c_void>(),
        None,
        std::ptr::null_mut()
      )
    });
    *is_open = raw_open != 0;
    result
  }
}

/// The synchronous scope passed to a panel closure.
pub struct UiScope<'a> {
  frame_token: u64,
  scope_token: u64,
  table: UiTableRaw,
  _lifetime: PhantomData<&'a mut ()>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiScope<'a> {
  fn frame(&mut self) -> UiFrame<'a> {
    unsafe { UiFrame::from_validated(self.table, self.frame_token, self.scope_token) }
  }

  pub fn label(&mut self, text: &str) -> Result<()> {
    self.frame().label(text)
  }

  pub fn button(&mut self, id: Id, text: &str) -> Result<bool> {
    self.frame().button(id, text)
  }

  pub fn checkbox(&mut self, id: Id, text: &str, value: &mut bool) -> Result<()> {
    self.frame().checkbox(id, text, value)
  }

  pub fn slider_f32(&mut self, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    self.frame().slider_f32(id, text, value, min, max)
  }

  pub fn input_text(&mut self, id: Id, label: &str, value: &mut String, max_bytes: usize) -> Result<bool> {
    self.frame().input_text(id, label, value, max_bytes)
  }
}

struct PanelCall<F> {
  table: UiTableRaw,
  callback: Option<F>
}

unsafe extern "C" fn panel_trampoline<F>(frame_token: u64, scope_token: u64, user: *mut c_void) -> AnStatus
where
  F: for<'scope> FnOnce(&mut UiScope<'scope>) -> Result<()>
{
  if user.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let call = unsafe { &mut *(user.cast::<PanelCall<F>>()) };
  let Some(callback) = call.callback.take() else {
    return AN_STATUS_STALE;
  };
  let result = catch_unwind(AssertUnwindSafe(|| {
    let mut scope = UiScope {
      frame_token,
      scope_token,
      table: call.table,
      _lifetime: PhantomData,
      _not_send: PhantomData
    };
    callback(&mut scope)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}
