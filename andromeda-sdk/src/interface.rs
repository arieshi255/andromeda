use andromeda_abi::{ABI_MAJOR, AnHeader, AnStr, AnUiV1, field_present, header_matches, header_prefix_size};
use core::mem::size_of;
use core::ptr;

use crate::status::{Result, invalid, table_version_error, unsupported};

pub(crate) fn borrowed_str(value: &str) -> AnStr {
  AnStr {
    ptr: value.as_ptr(),
    len: value.len() as u64
  }
}

/// # Safety
///
/// The span must point to `len` readable bytes that remain valid for `'a`.
/// `u8` has alignment one; callers must still provide a valid allocation and
/// must not use a span larger than `isize::MAX` for `from_raw_parts`.
pub(crate) unsafe fn bytes_from_an_str<'a>(value: AnStr) -> Result<&'a [u8]> {
  if value.ptr.is_null() {
    if value.len == 0 {
      return Ok(&[]);
    }
    return Err(invalid());
  }
  if value.len > isize::MAX as u64 || value.len > usize::MAX as u64 {
    return Err(invalid());
  }
  // The host owns these bytes for the session. The returned lifetime is tied to
  // the borrowed table by callers, not to this local AnStr copy.
  Ok(unsafe { core::slice::from_raw_parts(value.ptr, value.len as usize) })
}

pub(crate) fn checked_table_header<T>(ptr: *const T, expected_major: u32, minimum_minor: u32) -> Result<u32> {
  if ptr.is_null() {
    return Err(invalid());
  }
  let header = ptr.cast::<AnHeader>();
  let size = unsafe { header_prefix_size(header, u32::MAX) }.ok_or(table_version_error())?;
  if !unsafe { header_matches(header, size, expected_major, minimum_minor) } {
    return Err(table_version_error());
  }
  Ok(size)
}

pub(crate) fn require_field<T>(table_size: u32, field: usize) -> Result<()> {
  if field_present(table_size, field, size_of::<T>()) {
    Ok(())
  } else {
    Err(unsupported())
  }
}

pub(crate) fn read_field<T: Copy>(ptr: *const u8, table_size: u32, field: usize) -> Result<T> {
  require_field::<T>(table_size, field)?;
  Ok(unsafe { ptr::read_unaligned(ptr.add(field).cast::<T>()) })
}

pub(crate) fn checked_output_header<T>(ptr: *const T, capacity: u32) -> Result<u32> {
  if ptr.is_null() {
    return Err(invalid());
  }
  let header = ptr.cast::<AnHeader>();
  let size = unsafe { header_prefix_size(header, capacity) }.ok_or(table_version_error())?;
  if !unsafe { header_matches(header, size, ABI_MAJOR, 0) } {
    return Err(table_version_error());
  }
  Ok(size)
}

#[derive(Clone, Copy)]
pub(crate) struct UiTableRaw {
  pub(crate) ptr: *const AnUiV1,
  pub(crate) size: u32
}
