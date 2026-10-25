//! Bounded `CStringPointer` transport helpers.
//!
//! A native C string is an address, not a Rust lifetime.  This module keeps the
//! pointer-sized wire value separate from an owned byte copy.  Reading a live
//! pointer is therefore only possible through a `NativeExecutionContext` and
//! its provider; all decoding happens after the copy has completed.

use core::fmt;
use core::str::Utf8Error;

use crate::native::support::{ContextError, NativeExecutionContext, NativeProvider, ProviderError};

/// The pointer-sized representation of the pinned `CStringPointer` struct.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CStringPointer {
  /// Raw pointee address. Reading it is never implicit; use a bounded copy.
  pub value: u64
}

impl CStringPointer {
  pub const fn null() -> Self {
    Self { value: 0 }
  }

  /// Construct from the pointee address. This does not read the address.
  pub const fn from_address(value: u64) -> Self {
    Self { value }
  }

  /// Convert a raw pointer without dereferencing it. The caller must ensure
  /// the pointer is valid for the later explicit native-copy operation.
  pub unsafe fn from_raw(value: *const u8) -> Self {
    Self::from_address(value as usize as u64)
  }

  pub const fn address(self) -> u64 {
    self.value
  }

  pub const fn has_value(self) -> bool {
    self.value != 0
  }

  pub fn copy_bounded<P: NativeProvider>(
    self,
    context: &NativeExecutionContext<'_, P>,
    max_len: usize
  ) -> Result<Option<OwnedCString>, CStringError> {
    copy_pointee_bounded(context, self.value, max_len)
  }

  /// Read the native pointer field at `slot_address`, then copy its pointee.
  /// This is the explicit pointer-indirection contract of the native wrapper.
  pub fn copy_from_slot<P: NativeProvider>(
    context: &NativeExecutionContext<'_, P>,
    slot_address: u64,
    max_len: usize
  ) -> Result<Option<OwnedCString>, CStringError> {
    if slot_address == 0 {
      return Err(CStringError::NullAddress);
    }
    context.ensure_live()?;
    if !context.provider().is_readable(slot_address, 8) {
      return Err(CStringError::NotReadable);
    }
    let mut bytes = [0u8; 8];
    context.provider().read_exact(slot_address, &mut bytes)?;
    copy_pointee_bounded(context, u64::from_le_bytes(bytes), max_len)
  }
}

impl From<u64> for CStringPointer {
  fn from(value: u64) -> Self {
    Self::from_address(value)
  }
}

impl From<CStringPointer> for u64 {
  fn from(value: CStringPointer) -> Self {
    value.address()
  }
}

/// Owned UTF-8 bytes copied from native memory, excluding the terminating NUL.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OwnedCString {
  bytes: Vec<u8>
}

impl OwnedCString {
  pub fn from_bytes(bytes: Vec<u8>) -> Self {
    Self { bytes }
  }

  pub fn as_bytes(&self) -> &[u8] {
    &self.bytes
  }

  pub fn into_bytes(self) -> Vec<u8> {
    self.bytes
  }

  pub fn as_str(&self) -> Result<&str, CStringError> {
    core::str::from_utf8(&self.bytes).map_err(|_| CStringError::InvalidUtf8)
  }

  pub fn to_string(&self) -> Result<String, CStringError> {
    Ok(self.as_str()?.to_owned())
  }
}

/// Errors produced before or during an owned C-string copy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CStringError {
  NullAddress,
  NotReadable,
  Unterminated { max_len: usize },
  AddressOverflow,
  InvalidUtf8,
  Context(ContextError),
  Provider(ProviderError)
}

impl fmt::Display for CStringError {
  fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NullAddress => write!(output, "null C-string address"),
      Self::NotReadable => write!(output, "C-string address is not readable"),
      Self::Unterminated { max_len } => write!(output, "C-string has no NUL within {max_len} bytes"),
      Self::AddressOverflow => write!(output, "C-string address arithmetic overflowed"),
      Self::InvalidUtf8 => write!(output, "C-string bytes are not valid UTF-8"),
      Self::Context(error) => write!(output, "native context error: {error:?}"),
      Self::Provider(error) => write!(output, "native provider error: {error:?}")
    }
  }
}

impl From<ContextError> for CStringError {
  fn from(error: ContextError) -> Self {
    Self::Context(error)
  }
}

impl From<ProviderError> for CStringError {
  fn from(error: ProviderError) -> Self {
    Self::Provider(error)
  }
}

/// Scan an already copied byte span. The scan is always bounded and stops at
/// the first NUL, including support for embedded NULs in the original span.
pub fn scan_bounded(bytes: &[u8], max_len: usize) -> Result<OwnedCString, CStringError> {
  let limit = bytes.len().min(max_len);
  match bytes[..limit].iter().position(|byte| *byte == 0) {
    Some(end) => Ok(OwnedCString::from_bytes(bytes[..end].to_vec())),
    None => Err(CStringError::Unterminated { max_len })
  }
}

/// Copy one byte at a time through the provider until a NUL or the explicit
/// bound. No unbounded `strlen`, `CStr::from_ptr`, or Rust reference is used.
pub fn copy_pointee_bounded<P: NativeProvider>(
  context: &NativeExecutionContext<'_, P>,
  address: u64,
  max_len: usize
) -> Result<Option<OwnedCString>, CStringError> {
  if address == 0 {
    return Ok(None);
  }
  context.ensure_live()?;
  let mut copied = Vec::new();
  copied
    .try_reserve(max_len)
    .map_err(|_| CStringError::Provider(ProviderError::Unavailable))?;
  for offset in 0..max_len {
    let current = address
      .checked_add(offset as u64)
      .ok_or(CStringError::AddressOverflow)?;
    if !context.provider().is_readable(current, 1) {
      return Err(CStringError::NotReadable);
    }
    let mut byte = [0u8; 1];
    context.provider().read_exact(current, &mut byte)?;
    if byte[0] == 0 {
      return Ok(Some(OwnedCString::from_bytes(copied)));
    }
    copied.push(byte[0]);
  }
  Err(CStringError::Unterminated { max_len })
}

/// Decode copied bytes as UTF-8 without exposing a live native lifetime.
pub fn decode_utf8(bytes: &[u8]) -> Result<&str, Utf8Error> {
  core::str::from_utf8(bytes)
}
