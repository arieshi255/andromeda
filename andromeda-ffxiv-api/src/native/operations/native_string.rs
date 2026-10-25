//! Bounded operations for the pinned FFXIV `STD.StdBasicString` family.
//!
//! The source type is the MSVC 32-byte string object: sixteen inline bytes,
//! followed by a `ulong` length and a `ulong` capacity.  The capacity field is
//! a data-unit capacity in large mode; in small mode the source exposes the
//! inline storage size (16 bytes for `byte`, 8 UTF-16 code units) even though
//! one slot is reserved for the terminator.  This slightly surprising source
//! convention is kept by [`capacity`].  Mutation uses [`usable_capacity`], so
//! it never writes the terminator past the inline buffer.
//!
//! This module is deliberately not registered by this lane.  The integration
//! owner registers it after reviewing the public surface.  It contains no
//! `Drop` implementation: a string embedded in a borrowed game record must
//! not release game memory when its Rust view leaves scope.
use crate::native::std::NativeAllocator;
use core::cmp::Ordering;
use core::marker::PhantomData;
use core::mem::{align_of, size_of};
use core::ptr;
use core::slice;
use core::str;
pub const NATIVE_STRING_SIZE: usize = 0x20;
pub const NATIVE_STRING_BUFFER_BYTES: usize = 16;
/// `IStaticMemorySpace.Default` is passed 16 by the pinned source.
pub const DEFAULT_NATIVE_STRING_ALIGNMENT: usize = 16;
/// Static encoding choices represented by the pinned source family. `System`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeStringEncoding {
  System,
  Unicode
}
/// A provider for the pinned `IStaticEncoding.System` conversion policy.
pub trait SystemEncodingProvider {
  /// Return the Windows code page used by this provider.
  fn code_page(&self) -> u32;
  /// Encode initialized UTF-16 code units as the provider's system-code-page
  /// bytes.  The provider owns replacement-fallback behavior for unpaired
  /// surrogates, matching `.NET Encoding` rather than Rust's strict decoder.
  fn encode_utf16(&self, value: &[u16]) -> Result<Vec<u8>, NativeStringError>;
  /// Encode UTF-8 Rust text as the provider's system-code-page bytes.
  fn encode(&self, value: &str) -> Result<Vec<u8>, NativeStringError> {
    let units: Vec<u16> = value.encode_utf16().collect();
    self.encode_utf16(&units)
  }
  /// Decode system-code-page bytes into a Rust UTF-8 string.
  fn decode(&self, value: &[u8]) -> Result<String, NativeStringError>;
}
/// ACP-backed provider used by the default factory.  On Windows, `default`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SystemEncoding {
  code_page: Option<u32>
}
impl SystemEncoding {
  /// Construct from the process ACP.  This never falls back to UTF-8.
  pub fn default_acp() -> Self {
    Self {
      code_page: default_acp_code_page()
    }
  }
  /// Construct an explicit code-page provider.  This is the portable entry
  /// point for Linux tests and callers that know the source ACP.
  pub fn for_code_page(code_page: u32) -> Result<Self, NativeStringError> {
    validate_code_page(code_page)?;
    Ok(Self {
      code_page: Some(code_page)
    })
  }
  pub fn code_page_option(&self) -> Option<u32> {
    self.code_page
  }
}
impl Default for SystemEncoding {
  fn default() -> Self {
    Self::default_acp()
  }
}
impl SystemEncodingProvider for SystemEncoding {
  fn code_page(&self) -> u32 {
    self.code_page.unwrap_or(0)
  }
  fn encode(&self, value: &str) -> Result<Vec<u8>, NativeStringError> {
    let code_page = self.code_page.ok_or(NativeStringError::SystemEncodingUnavailable)?;
    encode_code_page(code_page, value)
  }
  fn encode_utf16(&self, value: &[u16]) -> Result<Vec<u8>, NativeStringError> {
    let code_page = self.code_page.ok_or(NativeStringError::SystemEncodingUnavailable)?;
    encode_code_page_utf16(code_page, value)
  }
  fn decode(&self, value: &[u8]) -> Result<String, NativeStringError> {
    let code_page = self.code_page.ok_or(NativeStringError::SystemEncodingUnavailable)?;
    decode_code_page(code_page, value)
  }
}
mod sealed {
  pub trait NativeStringUnit {}
}
fn validate_code_page(code_page: u32) -> Result<(), NativeStringError> {
  if code_page == 0 {
    return Err(NativeStringError::InvalidCodePage(code_page));
  }
  #[cfg(not(windows))]
  if code_page != 1252 && code_page != 65001 {
    return Err(NativeStringError::InvalidCodePage(code_page));
  }
  Ok(())
}
#[cfg(windows)]
fn default_acp_code_page() -> Option<u32> {
  let code_page = unsafe { windows_encoding::get_acp() };
  (code_page != 0).then_some(code_page)
}
#[cfg(not(windows))]
fn default_acp_code_page() -> Option<u32> {
  None
}
#[cfg(windows)]
mod windows_encoding {
  use super::NativeStringError;
  use core::ffi::c_int;
  use core::ptr;
  unsafe extern "system" {
    fn GetACP() -> u32;
    fn WideCharToMultiByte(
      code_page: u32,
      flags: u32,
      wide: *const u16,
      wide_count: c_int,
      bytes: *mut u8,
      byte_count: c_int,
      default_char: *const u8,
      used_default: *mut c_int
    ) -> c_int;
    fn MultiByteToWideChar(
      code_page: u32,
      flags: u32,
      bytes: *const u8,
      byte_count: c_int,
      wide: *mut u16,
      wide_count: c_int
    ) -> c_int;
  }
  /// # Safety
  /// The process must be running on Windows with `kernel32` available.
  pub unsafe fn get_acp() -> u32 {
    // SAFETY: kernel32 GetACP has no pointer or lifetime arguments.
    unsafe { GetACP() }
  }
  /// # Safety
  /// `value` must remain initialized for the duration of the Windows API call.
  pub unsafe fn encode(code_page: u32, value: &[u16]) -> Result<Vec<u8>, NativeStringError> {
    if value.is_empty() {
      return Ok(Vec::new());
    }
    let wide_count = c_int::try_from(value.len()).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    // SAFETY: the sizing call receives a valid initialized UTF-16 span.
    let required = unsafe {
      WideCharToMultiByte(
        code_page,
        0,
        value.as_ptr(),
        wide_count,
        ptr::null_mut(),
        0,
        ptr::null(),
        ptr::null_mut()
      )
    };
    if required <= 0 {
      return Err(NativeStringError::EncodingFailed { code_page });
    }
    let required = usize::try_from(required).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    let mut output = Vec::new();
    output
      .try_reserve_exact(required)
      .map_err(|_| NativeStringError::RustAllocationFailed)?;
    unsafe { output.set_len(required) };
    let output_count = c_int::try_from(required).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    // SAFETY: output has exactly the sized writable capacity and the input is live.
    let written = unsafe {
      WideCharToMultiByte(
        code_page,
        0,
        value.as_ptr(),
        wide_count,
        output.as_mut_ptr(),
        output_count,
        ptr::null(),
        ptr::null_mut()
      )
    };
    if written <= 0 {
      return Err(NativeStringError::EncodingFailed { code_page });
    }
    output.truncate(usize::try_from(written).map_err(|_| NativeStringError::ArithmeticOverflow)?);
    Ok(output)
  }
  /// # Safety
  /// `value` must remain initialized for the duration of the Windows API call.
  pub unsafe fn decode(code_page: u32, value: &[u8]) -> Result<String, NativeStringError> {
    if value.is_empty() {
      return Ok(String::new());
    }
    let byte_count = c_int::try_from(value.len()).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    // SAFETY: the sizing call receives a valid initialized byte span.
    let required = unsafe { MultiByteToWideChar(code_page, 0, value.as_ptr(), byte_count, ptr::null_mut(), 0) };
    if required <= 0 {
      return Err(NativeStringError::EncodingFailed { code_page });
    }
    let required = usize::try_from(required).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    let mut wide = Vec::new();
    wide
      .try_reserve_exact(required)
      .map_err(|_| NativeStringError::RustAllocationFailed)?;
    unsafe { wide.set_len(required) };
    let wide_count = c_int::try_from(required).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    // SAFETY: wide has exactly the sized writable capacity and input is live.
    let written =
      unsafe { MultiByteToWideChar(code_page, 0, value.as_ptr(), byte_count, wide.as_mut_ptr(), wide_count) };
    if written <= 0 {
      return Err(NativeStringError::EncodingFailed { code_page });
    }
    wide.truncate(usize::try_from(written).map_err(|_| NativeStringError::ArithmeticOverflow)?);
    Ok(String::from_utf16_lossy(&wide))
  }
}
#[cfg(windows)]
fn encode_code_page_utf16(code_page: u32, value: &[u16]) -> Result<Vec<u8>, NativeStringError> {
  validate_code_page(code_page)?;
  // SAFETY: the Windows helper only reads the initialized UTF-16 input.
  unsafe { windows_encoding::encode(code_page, value) }
}
#[cfg(windows)]
fn encode_code_page(code_page: u32, value: &str) -> Result<Vec<u8>, NativeStringError> {
  let units: Vec<u16> = value.encode_utf16().collect();
  encode_code_page_utf16(code_page, &units)
}
#[cfg(windows)]
fn decode_code_page(code_page: u32, value: &[u8]) -> Result<String, NativeStringError> {
  validate_code_page(code_page)?;
  // SAFETY: the Windows helper only reads the initialized byte input.
  unsafe { windows_encoding::decode(code_page, value) }
}
#[cfg(not(windows))]
fn encode_code_page_utf16(code_page: u32, value: &[u16]) -> Result<Vec<u8>, NativeStringError> {
  validate_code_page(code_page)?;
  let mut output = Vec::new();
  for item in char::decode_utf16(value.iter().copied()) {
    let character = item.unwrap_or('\u{fffd}');
    if code_page == 65001 {
      let mut encoded = [0u8; 4];
      output.extend_from_slice(character.encode_utf8(&mut encoded).as_bytes());
    } else if let Some(byte) = encode_cp1252(character) {
      output.push(byte);
    } else {
      output.push(b'?');
    }
  }
  Ok(output)
}
#[cfg(not(windows))]
fn encode_code_page(code_page: u32, value: &str) -> Result<Vec<u8>, NativeStringError> {
  let units: Vec<u16> = value.encode_utf16().collect();
  encode_code_page_utf16(code_page, &units)
}
#[cfg(not(windows))]
fn decode_code_page(code_page: u32, value: &[u8]) -> Result<String, NativeStringError> {
  validate_code_page(code_page)?;
  if code_page == 65001 {
    return Ok(String::from_utf8_lossy(value).into_owned());
  }
  let mut output = String::new();
  output
    .try_reserve(value.len())
    .map_err(|_| NativeStringError::RustAllocationFailed)?;
  for byte in value {
    output.push(decode_cp1252(*byte));
  }
  Ok(output)
}
#[cfg(not(windows))]
const CP1252_SPECIAL: [char; 32] = [
  '\u{20ac}', '\u{0}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}',
  '\u{160}', '\u{2039}', '\u{152}', '\u{0}', '\u{17d}', '\u{0}', '\u{0}', '\u{2018}', '\u{2019}', '\u{201c}',
  '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{0}',
  '\u{17e}', '\u{178}'
];
#[cfg(not(windows))]
fn encode_cp1252(character: char) -> Option<u8> {
  if character as u32 <= 0x7f || (0xa0..=0xff).contains(&(character as u32)) {
    return Some(character as u8);
  }
  CP1252_SPECIAL
    .iter()
    .position(|mapped| *mapped == character)
    .map(|offset| 0x80 + offset as u8)
}
#[cfg(not(windows))]
fn decode_cp1252(byte: u8) -> char {
  if (0x80..=0x9f).contains(&byte) && CP1252_SPECIAL[(byte - 0x80) as usize] != '\u{0}' {
    return CP1252_SPECIAL[(byte - 0x80) as usize];
  }
  char::from_u32(byte as u32).unwrap_or('\u{fffd}')
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeStringError {
  InvalidLayout,
  NullPointer,
  InvalidCapacity,
  ArithmeticOverflow,
  UnsupportedAlignment,
  AllocationFailed { bytes: usize, alignment: usize },
  AliasedInput,
  OutOfBounds { index: usize, length: usize },
  InvalidUtf8,
  InvalidUtf16,
  RustAllocationFailed,
  UnsupportedEncoding(&'static str),
  InvalidCodePage(u32),
  SystemEncodingUnavailable,
  EncodingFailed { code_page: u32 },
  InvalidRange
}
impl core::fmt::Display for NativeStringError {
  fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "native StdBasicString operation failed: {self:?}")
  }
}
/// The two unit widths present in the pinned concrete family.
pub trait NativeStringUnit: sealed::NativeStringUnit + Copy + 'static {
  const BYTE_WIDTH: usize;
  const INLINE_UNITS: usize;
  fn zero() -> Self;
  fn from_u8(value: u8) -> Self;
  fn from_u16(value: u16) -> Self;
  fn to_u8(self) -> u8;
  fn to_u16(self) -> u16;
  /// # Safety
  /// `source` must point to one initialized native code unit.  It may be
  /// unaligned, and the caller must preserve the native allocation lifetime.
  unsafe fn read_unaligned(source: *const u8) -> Self;
  /// # Safety
  /// `destination` must point to writable storage for one native code unit;
  /// it may be unaligned and must belong to a live native allocation.
  unsafe fn write_unaligned(destination: *mut u8, value: Self);
}
impl sealed::NativeStringUnit for u8 {}
impl NativeStringUnit for u8 {
  const BYTE_WIDTH: usize = 1;
  const INLINE_UNITS: usize = 16;
  fn zero() -> Self {
    0
  }
  fn from_u8(value: u8) -> Self {
    value
  }
  fn from_u16(value: u16) -> Self {
    value as u8
  }
  fn to_u8(self) -> u8 {
    self
  }
  fn to_u16(self) -> u16 {
    self as u16
  }
  unsafe fn read_unaligned(source: *const u8) -> Self {
    // SAFETY: the caller supplies one initialized code-unit byte.
    unsafe { ptr::read_unaligned(source) }
  }
  unsafe fn write_unaligned(destination: *mut u8, value: Self) {
    // SAFETY: the caller supplies one writable code-unit byte.
    unsafe { ptr::write_unaligned(destination, value) };
  }
}
impl sealed::NativeStringUnit for u16 {}
impl NativeStringUnit for u16 {
  const BYTE_WIDTH: usize = 2;
  const INLINE_UNITS: usize = 8;
  fn zero() -> Self {
    0
  }
  fn from_u8(value: u8) -> Self {
    value as u16
  }
  fn from_u16(value: u16) -> Self {
    value
  }
  fn to_u8(self) -> u8 {
    self as u8
  }
  fn to_u16(self) -> u16 {
    self
  }
  unsafe fn read_unaligned(source: *const u8) -> Self {
    // SAFETY: the caller supplies two initialized little-endian native bytes.
    unsafe { ptr::read_unaligned(source.cast::<u16>()) }
  }
  unsafe fn write_unaligned(destination: *mut u8, value: Self) {
    // SAFETY: the caller supplies two writable little-endian native bytes.
    unsafe { ptr::write_unaligned(destination.cast::<u16>(), value) };
  }
}
/// The physical 32-byte object.  `marker` has zero size and does not change
#[repr(C)]
pub struct NativeString<T: NativeStringUnit> {
  pub buffer_bytes: [u8; NATIVE_STRING_BUFFER_BYTES],
  pub length: u64,
  pub capacity: u64,
  marker: PhantomData<T>
}
impl<T: NativeStringUnit> Default for NativeString<T> {
  fn default() -> Self {
    Self::new()
  }
}
impl<T: NativeStringUnit> NativeString<T> {
  pub const fn new() -> Self {
    Self {
      buffer_bytes: [0; NATIVE_STRING_BUFFER_BYTES],
      length: 0,
      capacity: 0,
      marker: PhantomData
    }
  }
  pub const fn inline_capacity() -> usize {
    T::INLINE_UNITS - 1
  }
  /// Read the unaligned header fields of a borrowed native object.  This is a
  /// byte-oriented operation on purpose: it does not manufacture a Rust
  /// reference to a possibly unaligned game header.
  ///
  /// # Safety
  /// `source` must point to at least 32 readable bytes containing the pinned
  /// little-endian Win64 object.  The bytes need not be aligned for this
  /// operation, but a large-mode pointer must be a valid native pointer.
  pub unsafe fn read_borrowed_header(source: *const u8) -> Result<NativeStringHeader, NativeStringError> {
    if T::BYTE_WIDTH == 0 ||
      T::INLINE_UNITS == 0 ||
      T::BYTE_WIDTH != size_of::<T>() ||
      T::BYTE_WIDTH.checked_mul(T::INLINE_UNITS) != Some(NATIVE_STRING_BUFFER_BYTES)
    {
      return Err(NativeStringError::InvalidLayout);
    }
    if source.is_null() {
      return Err(NativeStringError::NullPointer);
    }
    let length = unsafe { ptr::read_unaligned(source.add(16).cast::<u64>()) };
    let capacity = unsafe { ptr::read_unaligned(source.add(24).cast::<u64>()) };
    let large = capacity > T::INLINE_UNITS as u64 - 1;
    let data = if large {
      unsafe { ptr::read_unaligned(source.cast::<*const u8>()) }
    } else {
      source
    };
    if large && data.is_null() {
      return Err(NativeStringError::NullPointer);
    }
    if large && (data as usize) % align_of::<T>() != 0 {
      return Err(NativeStringError::InvalidLayout);
    }
    let reported_capacity = if large { capacity } else { T::INLINE_UNITS as u64 };
    let usable_capacity = if large { capacity } else { (T::INLINE_UNITS - 1) as u64 };
    if length > usable_capacity {
      return Err(NativeStringError::InvalidLayout);
    }
    Ok(NativeStringHeader {
      length,
      capacity,
      data,
      large,
      reported_capacity,
      usable_capacity
    })
  }
  /// Obtain the source's public `LongCount` without reading through a typed
  /// reference.  The object itself must be a valid, aligned Rust view.
  pub fn len(&self) -> Result<usize, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    usize::try_from(header.length).map_err(|_| NativeStringError::ArithmeticOverflow)
  }
  /// Source-compatible `LongCapacity`: inline strings report the inline byte
  /// storage in units, not the number of writable data units.
  pub fn capacity(&self) -> Result<usize, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    usize::try_from(header.reported_capacity).map_err(|_| NativeStringError::ArithmeticOverflow)
  }
  /// Capacity available for data while retaining a trailing zero unit.
  pub fn usable_capacity(&self) -> Result<usize, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    usize::try_from(header.usable_capacity).map_err(|_| NativeStringError::ArithmeticOverflow)
  }
  pub fn is_large(&self) -> Result<bool, NativeStringError> {
    Ok(unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?.large)
  }
  /// Return the source `First` pointer without manufacturing a Rust reference.
  ///
  /// # Safety
  /// `self` must be a live native string and the returned pointer is usable only
  /// while its native allocation remains live. The pointer may be unaligned for
  /// an intentionally unaligned borrowed header.
  pub unsafe fn first_ptr(&self) -> Result<*const T, NativeStringError> {
    Ok(
      unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?
        .data
        .cast::<T>()
    )
  }
  /// Return the source `Last` pointer.
  ///
  /// # Safety
  /// Same as [`Self::first_ptr`].
  pub unsafe fn last_ptr(&self) -> Result<*const T, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let length = usize::try_from(header.length).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    let offset = length
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    Ok(unsafe { header.data.add(offset).cast::<T>() })
  }
  /// Return the source `End` pointer using its reported capacity convention.
  ///
  /// # Safety
  /// Same as [`Self::first_ptr`].
  pub unsafe fn end_ptr(&self) -> Result<*const T, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let capacity = usize::try_from(header.reported_capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    let offset = capacity
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    Ok(unsafe { header.data.add(offset).cast::<T>() })
  }
  /// Copy initialized code units to Rust-owned storage.  The returned vector
  /// is not native storage and therefore intentionally uses Rust's allocator.
  ///
  /// # Safety
  /// `self` must be a live native string with a valid header and initialized
  /// data for `len()` code units; its allocation must remain live for the call.
  pub unsafe fn to_vec(&self) -> Result<Vec<T>, NativeStringError> {
    let length = self.len()?;
    let mut result = Vec::new();
    result
      .try_reserve_exact(length)
      .map_err(|_| NativeStringError::RustAllocationFailed)?;
    for index in 0..length {
      result.push(unsafe { self.read_unit(index)? });
    }
    Ok(result)
  }
  /// Borrow initialized units.  This is only available when the native object
  /// and its data are suitably aligned for `T`; callers must also uphold the
  /// native lifetime and exclusive-access rules.
  ///
  /// # Safety
  /// `self` must point to a live native string with initialized data, and no
  /// native mutation may occur while the returned slice remains borrowed.
  pub unsafe fn as_slice(&self) -> Result<&[T], NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    if (header.data as usize) % align_of::<T>() != 0 {
      return Err(NativeStringError::InvalidLayout);
    }
    let length = usize::try_from(header.length).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    // SAFETY: alignment, initialization and lifetime are obligations of this
    // unsafe API; the header check proves only the element count.
    Ok(unsafe { slice::from_raw_parts(header.data.cast::<T>(), length) })
  }
  /// Set the logical length and write the source-required null terminator.
  /// The caller must have already ensured that the requested length fits.
  unsafe fn set_length(&mut self, length: usize) -> Result<(), NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    if length > usize::try_from(header.usable_capacity).map_err(|_| NativeStringError::ArithmeticOverflow)? {
      return Err(NativeStringError::InvalidCapacity);
    }
    unsafe { Self::write_u64(self.as_bytes_ptr(), 16, length as u64) };
    unsafe { Self::write_unit_at(header.data.cast_mut(), length, T::zero())? };
    Ok(())
  }
  /// Clear the logical contents without releasing a large allocation.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage with a valid
  /// allocator-owned large allocation, if present.
  pub unsafe fn clear(&mut self) -> Result<(), NativeStringError> {
    unsafe { self.set_length(0) }
  }
  /// Reserve with the source's default memory-space alignment (16 bytes).
  ///
  /// # Safety
  /// `self` must be live native storage and `allocator` must match its current
  /// allocation. Allocator callbacks must not unwind and must preserve native
  /// pointer provenance.
  pub unsafe fn reserve<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    additional: usize
  ) -> Result<(), NativeStringError> {
    unsafe { self.reserve_with_alignment(allocator, additional, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Reserve using an explicitly selected static memory-space alignment.  The
  /// pinned Default policy passes 16; other policies must not silently inherit
  /// that value.
  ///
  /// # Safety
  /// `self` must be live native storage, `allocator` must match its current
  /// allocation, and `alignment` must be the exact alignment for this memory
  /// policy. Existing native code units must be initialized.
  pub unsafe fn reserve_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    additional: usize,
    alignment: usize
  ) -> Result<(), NativeStringError> {
    let length = self.len()?;
    let required = length
      .checked_add(additional)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if required <= self.usable_capacity()? {
      return Ok(());
    }
    let doubled = length.checked_mul(2).ok_or(NativeStringError::ArithmeticOverflow)?;
    let mut requested = required.max(doubled);
    // A request equal to the inline storage size cannot hold both all data
    // units and the terminator.  Promote it to a real allocation.
    if requested <= T::INLINE_UNITS {
      requested = T::INLINE_UNITS
        .checked_add(1)
        .ok_or(NativeStringError::ArithmeticOverflow)?;
    }
    unsafe { self.set_capacity_with_alignment(allocator, requested, alignment) }?;
    Ok(())
  }
  /// Ensure room for `additional` initialized code units and return the
  /// source-compatible reported capacity.
  ///
  /// # Safety
  /// Same as [`Self::reserve`].
  pub unsafe fn ensure_capacity<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    additional: usize
  ) -> Result<usize, NativeStringError> {
    unsafe { self.reserve(allocator, additional) }?;
    self.capacity()
  }
  /// Set capacity using the pinned Default memory-space alignment.
  ///
  /// # Safety
  /// Same as [`Self::set_capacity_with_alignment`], with the source Default
  /// alignment of 16 bytes.
  pub unsafe fn set_capacity<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    capacity: usize
  ) -> Result<usize, NativeStringError> {
    unsafe { self.set_capacity_with_alignment(allocator, capacity, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Change capacity using the exact `(capacity + 1) * sizeof(T)` source
  /// allocation formula.  Allocation is completed before any header change.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage. `allocator` must
  /// own the current large allocation and `alignment` must match the native
  /// allocation and selected memory-space policy. Callbacks must not unwind.
  pub unsafe fn set_capacity_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    new_capacity: usize,
    alignment: usize
  ) -> Result<usize, NativeStringError> {
    validate_alignment(alignment)?;
    let before = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let length = usize::try_from(before.length).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    if new_capacity < length {
      return Err(NativeStringError::InvalidCapacity);
    }
    if before.large &&
      new_capacity == usize::try_from(before.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?
    {
      return Ok(new_capacity);
    }
    if !before.large && new_capacity <= T::INLINE_UNITS {
      return Ok(T::INLINE_UNITS);
    }
    if before.large && new_capacity <= T::INLINE_UNITS && length < T::INLINE_UNITS {
      // Only length code units plus the initialized terminator may be read
      // from the old allocation.  The remaining inline bytes are explicitly
      // initialized to zero; the old source-sized copy would publish poison or
      // uninitialized heap tail bytes in the inline object.
      let mut inline = [0u8; NATIVE_STRING_BUFFER_BYTES];
      let initialized_bytes = length
        .checked_add(1)
        .and_then(|units| units.checked_mul(T::BYTE_WIDTH))
        .ok_or(NativeStringError::ArithmeticOverflow)?;
      unsafe { ptr::copy_nonoverlapping(before.data, inline.as_mut_ptr(), initialized_bytes) };
      unsafe { T::write_unaligned(inline.as_mut_ptr().add(length * T::BYTE_WIDTH), T::zero()) };
      let old_bytes =
        allocation_bytes::<T>(usize::try_from(before.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?)?;
      unsafe { allocator.deallocate(before.data.cast_mut(), old_bytes, alignment) };
      unsafe { ptr::copy_nonoverlapping(inline.as_ptr(), self.as_bytes_mut_ptr(), NATIVE_STRING_BUFFER_BYTES) };
      unsafe { Self::write_u64(self.as_bytes_ptr(), 24, T::INLINE_UNITS as u64 - 1) };
      return Ok(T::INLINE_UNITS);
    }
    let bytes = allocation_bytes_with_capacity::<T>(new_capacity)?;
    let new_data = unsafe { allocator.allocate(bytes, alignment) };
    if new_data.is_null() {
      return Err(NativeStringError::AllocationFailed { bytes, alignment });
    }
    if length != 0 {
      let copied = length
        .checked_mul(T::BYTE_WIDTH)
        .ok_or(NativeStringError::ArithmeticOverflow)?;
      unsafe { ptr::copy_nonoverlapping(before.data, new_data, copied) };
    }
    unsafe { T::write_unaligned(new_data.add(length * T::BYTE_WIDTH), T::zero()) };
    if before.large {
      let old_bytes =
        allocation_bytes::<T>(usize::try_from(before.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?)?;
      unsafe { allocator.deallocate(before.data.cast_mut(), old_bytes, alignment) };
    }
    unsafe {
      Self::write_pointer(self.as_bytes_mut_ptr(), new_data);
      Self::write_u64(self.as_bytes_ptr(), 24, new_capacity as u64);
    }
    Ok(new_capacity)
  }
  /// Trim native storage to the current initialized length, preserving SSO.
  ///
  /// # Safety
  /// Same as [`Self::set_capacity`].
  pub unsafe fn trim_excess<A: NativeAllocator>(&mut self, allocator: &mut A) -> Result<usize, NativeStringError> {
    let length = self.len()?;
    unsafe { self.set_capacity(allocator, length) }
  }
  /// Resize and zero-initialize newly exposed native code units.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage and `allocator`
  /// must match its allocation and native memory-space policy.
  pub unsafe fn resize<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    new_length: usize
  ) -> Result<(), NativeStringError> {
    unsafe { self.resize_with_alignment(allocator, new_length, T::zero(), DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Resize and initialize newly exposed units with `value`.
  ///
  /// # Safety
  /// Same as [`Self::resize`].
  pub unsafe fn resize_with_value<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    new_length: usize,
    value: T
  ) -> Result<(), NativeStringError> {
    unsafe { self.resize_with_alignment(allocator, new_length, value, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  unsafe fn resize_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    new_length: usize,
    value: T,
    alignment: usize
  ) -> Result<(), NativeStringError> {
    let old_length = self.len()?;
    if new_length > old_length {
      unsafe { self.reserve_with_alignment(allocator, new_length - old_length, alignment) }?;
      for index in old_length..new_length {
        unsafe { self.write_unit(index, value)? };
      }
    }
    unsafe { self.set_length(new_length) }
  }
  /// Append an initialized copied range.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage, `allocator` must
  /// match its allocation, and `values` must be initialized and non-aliased.
  pub unsafe fn append<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    values: &[T]
  ) -> Result<(), NativeStringError> {
    unsafe { self.insert(allocator, self.len()?, values) }
  }
  /// Append an initialized range using an explicit memory-space alignment.
  ///
  /// # Safety
  /// Same as [`Self::append`], with `alignment` matching the native policy.
  pub unsafe fn append_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    values: &[T],
    alignment: usize
  ) -> Result<(), NativeStringError> {
    let index = self.len()?;
    unsafe { self.insert_with_alignment(allocator, index, values, alignment) }
  }
  /// Insert an initialized copied range.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage, `allocator` must
  /// match its allocation, and `values` must be initialized and non-aliased.
  pub unsafe fn insert<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    index: usize,
    values: &[T]
  ) -> Result<(), NativeStringError> {
    unsafe { self.insert_with_alignment(allocator, index, values, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Insert an initialized range with an explicit memory-space alignment.
  ///
  /// # Safety
  /// Same as [`Self::insert`], with `alignment` matching the native policy.
  pub unsafe fn insert_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    index: usize,
    values: &[T],
    alignment: usize
  ) -> Result<(), NativeStringError> {
    let length = self.len()?;
    if index > length {
      return Err(NativeStringError::OutOfBounds { index, length });
    }
    if values.is_empty() {
      return Ok(());
    }
    let value_bytes = values
      .len()
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if unsafe { self.overlaps(values.as_ptr().cast::<u8>(), value_bytes)? } {
      return Err(NativeStringError::AliasedInput);
    }
    let new_length = length
      .checked_add(values.len())
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    unsafe { self.reserve_with_alignment(allocator, values.len(), alignment) }?;
    let data = unsafe { self.data_ptr()? };
    let index_bytes = index
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    let tail_bytes = (length - index)
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if tail_bytes != 0 {
      unsafe { ptr::copy(data.add(index_bytes), data.add(index_bytes + value_bytes), tail_bytes) };
    }
    unsafe { ptr::copy_nonoverlapping(values.as_ptr().cast::<u8>(), data.add(index_bytes), value_bytes) };
    unsafe { self.set_length(new_length) }
  }
  /// Erase a checked initialized range while preserving order.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage with initialized
  /// code units and a valid trailing terminator.
  pub unsafe fn erase(&mut self, index: usize, count: usize) -> Result<(), NativeStringError> {
    let length = self.len()?;
    let end = index.checked_add(count).ok_or(NativeStringError::ArithmeticOverflow)?;
    if index > length || end > length {
      return Err(NativeStringError::OutOfBounds { index, length });
    }
    if count == 0 {
      return Ok(());
    }
    let data = unsafe { self.data_ptr()? };
    let removed_bytes = count
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    let tail_bytes = (length - end)
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if tail_bytes != 0 {
      unsafe {
        ptr::copy(
          data.add(end * T::BYTE_WIDTH),
          data.add(index * T::BYTE_WIDTH),
          tail_bytes
        )
      };
    }
    let new_length = length - count;
    let _ = removed_bytes;
    unsafe { self.set_length(new_length) }
  }
  /// Destroy the native allocation and reset the header. This is explicit;
  /// Rust never calls it through `Drop`.
  ///
  /// # Safety
  /// `self` must own its large allocation through `allocator`; do not call on
  /// an embedded borrowed game string. `allocator` must receive the original
  /// allocation alignment and must not unwind.
  pub unsafe fn dispose<A: NativeAllocator>(&mut self, allocator: &mut A) -> Result<(), NativeStringError> {
    unsafe { self.dispose_with_alignment(allocator, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Dispose using an explicit native memory-space alignment.
  ///
  /// # Safety
  /// Same as [`Self::dispose`]; `alignment` must be the exact alignment used
  /// to allocate the large string.
  pub unsafe fn dispose_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    alignment: usize
  ) -> Result<(), NativeStringError> {
    validate_alignment(alignment)?;
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    if header.large {
      let bytes =
        allocation_bytes::<T>(usize::try_from(header.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?)?;
      unsafe { allocator.deallocate(header.data.cast_mut(), bytes, alignment) };
    }
    unsafe { ptr::write_bytes(self.as_bytes_mut_ptr(), 0, NATIVE_STRING_SIZE) };
    Ok(())
  }
  /// Copy initialized code units from another native string.
  ///
  /// # Safety
  /// Both strings must be live initialized native objects, `self` must own its
  /// allocation through `allocator`, and their initialized ranges must not
  /// alias.
  pub unsafe fn copy_from<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    source: &Self
  ) -> Result<(), NativeStringError> {
    unsafe { self.copy_from_with_alignment(allocator, source, DEFAULT_NATIVE_STRING_ALIGNMENT) }
  }
  /// Copy using an explicit native memory-space alignment.
  ///
  /// # Safety
  /// Same as [`Self::copy_from`], with `alignment` matching the allocation
  /// policy and existing native allocation.
  pub unsafe fn copy_from_with_alignment<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    source: &Self,
    alignment: usize
  ) -> Result<(), NativeStringError> {
    if core::ptr::eq(self, source) {
      return Err(NativeStringError::AliasedInput);
    }
    let source_header = unsafe { Self::read_borrowed_header(source.as_bytes_ptr()) }?;
    let source_length = usize::try_from(source_header.length).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    let source_bytes = source_length
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if unsafe { self.overlaps(source_header.data, source_bytes)? } {
      return Err(NativeStringError::AliasedInput);
    }
    unsafe { self.reserve_with_alignment(allocator, source_length, alignment) }?;
    let current = self.len()?;
    if current != 0 {
      unsafe { self.set_length(0)? };
    }
    if source_bytes != 0 {
      let destination = unsafe { self.data_ptr()? };
      unsafe { ptr::copy_nonoverlapping(source_header.data, destination, source_bytes) };
    }
    unsafe { self.set_length(source_length) }
  }
  /// Bytewise move construction used by the source's `ConstructMoveInPlace`.
  /// `target` must be default/uninitialized storage and both pointers may be
  /// unaligned; no Rust reference is created for either object.
  ///
  /// # Safety
  /// `source` and `target` must each point to at least 32 bytes of live native
  /// storage, must not overlap, and `target` must be default/uninitialized
  /// storage. The source header's allocation provenance is transferred as raw
  /// native bytes and must later be disposed by its new owner.
  pub unsafe fn construct_move(source: *mut Self, target: *mut Self) -> Result<(), NativeStringError> {
    if source.is_null() || target.is_null() {
      return Err(NativeStringError::NullPointer);
    }
    if source == target {
      return Err(NativeStringError::AliasedInput);
    }
    if ranges_overlap(source as usize, NATIVE_STRING_SIZE, target as usize, NATIVE_STRING_SIZE)? {
      return Err(NativeStringError::AliasedInput);
    }
    let mut bytes = [0u8; NATIVE_STRING_SIZE];
    unsafe { ptr::copy_nonoverlapping(source.cast::<u8>(), bytes.as_mut_ptr(), NATIVE_STRING_SIZE) };
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast::<u8>(), NATIVE_STRING_SIZE) };
    unsafe { ptr::write_bytes(source.cast::<u8>(), 0, NATIVE_STRING_SIZE) };
    Ok(())
  }
  /// Exchange two initialized native string objects bytewise.
  ///
  /// # Safety
  /// Both objects must be exclusively mutable live native strings. Their
  /// allocation provenance is exchanged and each later disposal must use its
  /// matching native allocator/alignment.
  pub unsafe fn swap(&mut self, other: &mut Self) -> Result<(), NativeStringError> {
    if core::ptr::eq(self, other) {
      return Ok(());
    }
    core::mem::swap(self, other);
    Ok(())
  }
  /// Compare initialized native code units lexicographically.
  ///
  /// # Safety
  /// Both strings must be live initialized native objects whose allocations
  /// remain live for the call.
  pub unsafe fn compare(&self, other: &Self) -> Result<Ordering, NativeStringError>
  where
    T: Ord
  {
    let left_length = self.len()?;
    let right_length = other.len()?;
    let common = left_length.min(right_length);
    for index in 0..common {
      let left = unsafe { self.read_unit(index)? };
      let right = unsafe { other.read_unit(index)? };
      match left.cmp(&right) {
        Ordering::Equal => {}
        ordering => return Ok(ordering)
      }
    }
    Ok(left_length.cmp(&right_length))
  }
  /// Compare initialized native code units for equality.
  ///
  /// # Safety
  /// Both strings must be live initialized native objects whose allocations
  /// remain live for the call.
  pub unsafe fn equals(&self, other: &Self) -> Result<bool, NativeStringError>
  where
    T: Ord
  {
    if self.len()? != other.len()? {
      return Ok(false);
    }
    let length = self.len()?;
    for index in 0..length {
      if unsafe { self.read_unit(index)? } != unsafe { other.read_unit(index)? } {
        return Ok(false);
      }
    }
    Ok(true)
  }
  /// Find the first copied code unit in the initialized range.
  ///
  /// # Safety
  /// The string must be a live initialized native object for the duration of
  /// the call.
  pub unsafe fn index_of(&self, value: T) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let length = self.len()?;
    for index in 0..length {
      if unsafe { self.read_unit(index)? } == value {
        return Ok(Some(index));
      }
    }
    Ok(None)
  }
  /// Find the last copied code unit in the initialized range.
  ///
  /// # Safety
  /// The string must be a live initialized native object for the duration of
  /// the call.
  pub unsafe fn last_index_of(&self, value: T) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    unsafe { self.last_index_of_range(value, 0, self.len()?) }
  }
  /// Find the first initialized subsequence.
  ///
  /// # Safety
  /// The string must be live initialized native storage and `needle` must
  /// remain initialized for the duration of the call.
  pub unsafe fn index_of_slice(&self, needle: &[T]) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let length = self.len()?;
    if needle.is_empty() {
      return Ok(Some(0));
    }
    if needle.len() > length {
      return Ok(None);
    }
    for start in 0..=length - needle.len() {
      let mut equal = true;
      for (offset, value) in needle.iter().enumerate() {
        if unsafe { self.read_unit(start + offset)? } != *value {
          equal = false;
          break;
        }
      }
      if equal {
        return Ok(Some(start));
      }
    }
    Ok(None)
  }
  /// Find the last initialized subsequence.
  ///
  /// # Safety
  /// The string must be live initialized native storage and `needle` must
  /// remain initialized for the duration of the call.
  pub unsafe fn last_index_of_slice(&self, needle: &[T]) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    unsafe { self.last_index_of_slice_range(needle, 0, self.len()?) }
  }
  /// Return whether one code unit occurs in the initialized range.
  ///
  /// # Safety
  /// The string must be a live initialized native object for the duration of
  /// the call.
  pub unsafe fn contains(&self, value: T) -> Result<bool, NativeStringError>
  where
    T: PartialEq
  {
    Ok(unsafe { self.index_of(value) }?.is_some())
  }
  /// Return whether a subsequence occurs in the initialized range.
  ///
  /// # Safety
  /// The string must be live initialized native storage and `needle` must
  /// remain initialized for the duration of the call.
  pub unsafe fn contains_slice(&self, needle: &[T]) -> Result<bool, NativeStringError>
  where
    T: PartialEq
  {
    Ok(unsafe { self.index_of_slice(needle) }?.is_some())
  }
  /// Remove the first copied code unit equal to `value`.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage with initialized
  /// code units.
  pub unsafe fn remove(&mut self, value: T) -> Result<bool, NativeStringError>
  where
    T: PartialEq
  {
    let Some(index) = unsafe { self.index_of(value) }? else {
      return Ok(false);
    };
    unsafe { self.erase(index, 1) }?;
    Ok(true)
  }
  /// Search UTF-8 text after applying the explicit `u8`/`u16` conversion policy.
  ///
  /// # Safety
  /// The string must be live initialized native storage for the duration of
  /// the call.
  pub unsafe fn index_of_utf8(&self, value: &str) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let mut encoded = Vec::new();
    if T::BYTE_WIDTH == 1 {
      encoded
        .try_reserve_exact(value.len())
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      encoded.extend(value.as_bytes().iter().copied().map(T::from_u8));
    } else {
      let units = value
        .chars()
        .map(char::len_utf16)
        .try_fold(0usize, |sum, count| sum.checked_add(count))
        .ok_or(NativeStringError::ArithmeticOverflow)?;
      encoded
        .try_reserve_exact(units)
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      for character in value.chars() {
        let mut pair = [0u16; 2];
        encoded.extend(character.encode_utf16(&mut pair).iter().copied().map(T::from_u16));
      }
    }
    unsafe { self.index_of_slice(&encoded) }
  }
  /// Search UTF-8 text backwards after applying the explicit conversion policy.
  ///
  /// # Safety
  /// The string must be live initialized native storage for the duration of
  /// the call.
  pub unsafe fn last_index_of_utf8(&self, value: &str) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let mut encoded = Vec::new();
    if T::BYTE_WIDTH == 1 {
      encoded
        .try_reserve_exact(value.len())
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      encoded.extend(value.as_bytes().iter().copied().map(T::from_u8));
    } else {
      let units = value
        .chars()
        .map(char::len_utf16)
        .try_fold(0usize, |sum, count| sum.checked_add(count))
        .ok_or(NativeStringError::ArithmeticOverflow)?;
      encoded
        .try_reserve_exact(units)
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      for character in value.chars() {
        let mut pair = [0u16; 2];
        encoded.extend(character.encode_utf16(&mut pair).iter().copied().map(T::from_u16));
      }
    }
    unsafe { self.last_index_of_slice(&encoded) }
  }
  /// Search one initialized code unit in a forward checked range.
  ///
  /// # Safety
  /// The string must be a live native object with initialized code units, and
  /// the native allocation must remain live for the call.
  pub unsafe fn index_of_range(&self, value: T, index: usize, count: usize) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let (start, end) = checked_range(self.len()?, index, count)?;
    for current in start..end {
      if unsafe { self.read_unit(current)? } == value {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }
  /// Search one initialized code unit backwards in a checked range.
  ///
  /// # Safety
  /// The string must be a live native object with initialized code units, and
  /// the native allocation must remain live for the call.
  pub unsafe fn last_index_of_range(
    &self,
    value: T,
    index: usize,
    count: usize
  ) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let (start, end) = checked_range(self.len()?, index, count)?;
    for current in (start..end).rev() {
      if unsafe { self.read_unit(current)? } == value {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }
  /// Search a subsequence forward in a checked range.
  ///
  /// # Safety
  /// The string must be a live native object with initialized code units, and
  /// the native allocation must remain live for the call. `needle` must remain
  /// initialized for the duration of the call.
  pub unsafe fn index_of_slice_range(
    &self,
    needle: &[T],
    index: usize,
    count: usize
  ) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let (start, end) = checked_range(self.len()?, index, count)?;
    if needle.is_empty() {
      return Ok(Some(start));
    }
    if needle.len() > end - start {
      return Ok(None);
    }
    for candidate in start..=end - needle.len() {
      let mut matches = true;
      for (offset, expected) in needle.iter().enumerate() {
        if unsafe { self.read_unit(candidate + offset)? } != *expected {
          matches = false;
          break;
        }
      }
      if matches {
        return Ok(Some(candidate));
      }
    }
    Ok(None)
  }
  /// Search a subsequence backwards in a checked range.
  ///
  /// # Safety
  /// The string must be a live native object with initialized code units, and
  /// the native allocation must remain live for the call. `needle` must remain
  /// initialized for the duration of the call.
  pub unsafe fn last_index_of_slice_range(
    &self,
    needle: &[T],
    index: usize,
    count: usize
  ) -> Result<Option<usize>, NativeStringError>
  where
    T: PartialEq
  {
    let (start, end) = checked_range(self.len()?, index, count)?;
    if needle.is_empty() {
      return Ok(Some(end));
    }
    if needle.len() > end - start {
      return Ok(None);
    }
    for candidate in (start..=end - needle.len()).rev() {
      let mut matches = true;
      for (offset, expected) in needle.iter().enumerate() {
        if unsafe { self.read_unit(candidate + offset)? } != *expected {
          matches = false;
          break;
        }
      }
      if matches {
        return Ok(Some(candidate));
      }
    }
    Ok(None)
  }
  /// Run a value predicate over a checked forward range and return its first
  /// matching index.
  ///
  /// # Safety
  /// The string must be live and initialized for the call. The predicate is
  /// passed copied code units and must not retain native pointers.
  pub unsafe fn find_index<F: FnMut(T) -> bool>(
    &self,
    index: usize,
    count: usize,
    mut predicate: F
  ) -> Result<Option<usize>, NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    for current in start..end {
      if predicate(unsafe { self.read_unit(current)? }) {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }
  /// Find the last matching index in a checked range.
  ///
  /// # Safety
  /// The string must be live and initialized for the call. The predicate is
  /// passed copied code units and must not retain native pointers.
  pub unsafe fn find_last_index<F: FnMut(T) -> bool>(
    &self,
    index: usize,
    count: usize,
    mut predicate: F
  ) -> Result<Option<usize>, NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    for current in (start..end).rev() {
      if predicate(unsafe { self.read_unit(current)? }) {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }
  /// Find the first matching copied code unit.
  ///
  /// # Safety
  /// The string must be live and initialized for the call. The predicate is
  /// passed copied code units and must not retain native pointers.
  pub unsafe fn find<F: FnMut(T) -> bool>(&self, mut predicate: F) -> Result<Option<T>, NativeStringError> {
    let length = self.len()?;
    for index in 0..length {
      let value = unsafe { self.read_unit(index)? };
      if predicate(value) {
        return Ok(Some(value));
      }
    }
    Ok(None)
  }
  /// Return whether any copied code unit satisfies `predicate`.
  ///
  /// # Safety
  /// The string must be live and initialized for the call. The predicate is
  /// passed copied code units and must not retain native pointers.
  pub unsafe fn exists<F: FnMut(T) -> bool>(&self, predicate: F) -> Result<bool, NativeStringError> {
    Ok(unsafe { self.find(predicate) }?.is_some())
  }
  /// Visit initialized code units by value in source order.
  ///
  /// # Safety
  /// The string must be live and initialized for the call. The callback is
  /// passed copied code units and must not retain native pointers.
  pub unsafe fn for_each<F: FnMut(T)>(&self, mut callback: F) -> Result<(), NativeStringError> {
    let length = self.len()?;
    for index in 0..length {
      callback(unsafe { self.read_unit(index)? });
    }
    Ok(())
  }
  /// Copy the complete initialized range to a Rust-owned destination slice.
  ///
  /// # Safety
  /// Same as [`Self::copy_to`]. The destination must be initialized, writable,
  /// and non-aliased.
  pub unsafe fn copy_to_all(&self, destination: &mut [T], destination_index: usize) -> Result<(), NativeStringError> {
    unsafe { self.copy_to(destination, destination_index, 0, self.len()?) }
  }
  /// Copy a checked native range into already initialized caller-owned slots.
  ///
  /// # Safety
  /// The string must be live and initialized. `destination` must be a valid
  /// writable Rust slice and must not alias the native allocation.
  pub unsafe fn copy_to(
    &self,
    destination: &mut [T],
    destination_index: usize,
    index: usize,
    count: usize
  ) -> Result<(), NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    let destination_end = destination_index
      .checked_add(count)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if destination_end > destination.len() {
      return Err(NativeStringError::OutOfBounds {
        index: destination_index,
        length: destination.len()
      });
    }
    let destination_bytes = count
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if unsafe { self.overlaps(destination.as_ptr().cast::<u8>(), destination_bytes)? } {
      return Err(NativeStringError::AliasedInput);
    }
    for offset in 0..end - start {
      destination[destination_index + offset] = unsafe { self.read_unit(start + offset)? };
    }
    Ok(())
  }
  /// Copy a checked native range to Rust-owned storage.
  ///
  /// # Safety
  /// The string must be live and initialized for the call.
  pub unsafe fn to_array(&self, index: usize, count: usize) -> Result<Vec<T>, NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    let mut output = Vec::new();
    output
      .try_reserve_exact(end - start)
      .map_err(|_| NativeStringError::RustAllocationFailed)?;
    for current in start..end {
      output.push(unsafe { self.read_unit(current)? });
    }
    Ok(output)
  }
  /// Copy all initialized native code units to Rust-owned storage.
  ///
  /// # Safety
  /// Same as [`Self::to_array`].
  pub unsafe fn to_array_all(&self) -> Result<Vec<T>, NativeStringError> {
    unsafe { self.to_array(0, self.len()?) }
  }
  /// Reverse a checked range in place.
  ///
  /// # Safety
  /// The string must be exclusively mutable live native storage with
  /// initialized code units. No Rust references are created for its elements.
  pub unsafe fn reverse_range(&mut self, index: usize, count: usize) -> Result<(), NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    let mut left = start;
    let mut right = end;
    while left < right {
      right -= 1;
      if left >= right {
        break;
      }
      unsafe { self.swap_units(left, right)? };
      left += 1;
    }
    Ok(())
  }
  /// Reverse all initialized code units in place.
  ///
  /// # Safety
  /// Same as [`Self::reverse_range`].
  pub unsafe fn reverse(&mut self) -> Result<(), NativeStringError> {
    unsafe { self.reverse_range(0, self.len()?) }
  }
  /// Sort a checked range using a copied-code-unit comparator.
  ///
  /// # Safety
  /// The string must be exclusively mutable live native storage with
  /// initialized code units. The comparator must not retain native pointers.
  pub unsafe fn sort_by<F: FnMut(T, T) -> Ordering>(
    &mut self,
    index: usize,
    count: usize,
    mut compare: F
  ) -> Result<(), NativeStringError> {
    let (start, end) = checked_range(self.len()?, index, count)?;
    for current in start + 1..end {
      let mut position = current;
      while position > start {
        let left = unsafe { self.read_unit(position - 1)? };
        let right = unsafe { self.read_unit(position)? };
        if compare(right, left) != Ordering::Less {
          break;
        }
        unsafe { self.swap_units(position - 1, position)? };
        position -= 1;
      }
    }
    Ok(())
  }
  /// Sort all initialized code units using their native scalar ordering.
  ///
  /// # Safety
  /// Same as [`Self::sort_by`].
  pub unsafe fn sort(&mut self) -> Result<(), NativeStringError>
  where
    T: Ord
  {
    unsafe { self.sort_by(0, self.len()?, |left, right| left.cmp(&right)) }
  }
  /// Remove all code units matching a predicate while preserving order.
  ///
  /// # Safety
  /// The string must be exclusively mutable live native storage with
  /// initialized code units. The predicate receives copies only.
  pub unsafe fn remove_all<F: FnMut(T) -> bool>(&mut self, mut predicate: F) -> Result<usize, NativeStringError> {
    let length = self.len()?;
    let mut write = 0;
    let mut removed = 0;
    for current in 0..length {
      let value = unsafe { self.read_unit(current)? };
      if predicate(value) {
        removed += 1;
      } else {
        if write != current {
          unsafe { self.write_unit(write, value)? };
        }
        write += 1;
      }
    }
    unsafe { self.set_length(write) }?;
    Ok(removed)
  }
  /// Remove the first code unit matching a predicate.
  ///
  /// # Safety
  /// Same as [`Self::remove_all`].
  pub unsafe fn remove_first<F: FnMut(T) -> bool>(&mut self, mut predicate: F) -> Result<bool, NativeStringError> {
    let length = self.len()?;
    let index = match unsafe { self.find_index(0, length, &mut predicate) }? {
      Some(index) => index,
      None => return Ok(false)
    };
    unsafe { self.erase(index, 1) }?;
    Ok(true)
  }
  /// Binary search a sorted checked range. `None` is the insertion position.
  ///
  /// # Safety
  /// The string must be live and initialized, and the selected range must be
  /// sorted according to `compare`. The comparator receives copied units.
  pub unsafe fn binary_search<F: FnMut(T, T) -> Ordering>(
    &self,
    index: usize,
    count: usize,
    value: T,
    mut compare: F
  ) -> Result<Result<usize, usize>, NativeStringError> {
    let (mut low, high) = checked_range(self.len()?, index, count)?;
    let mut high = high;
    while low < high {
      let middle = low + (high - low) / 2;
      let current = unsafe { self.read_unit(middle)? };
      match compare(current, value) {
        Ordering::Less => low = middle + 1,
        Ordering::Equal => return Ok(Ok(middle)),
        Ordering::Greater => high = middle
      }
    }
    Ok(Err(low))
  }
  /// Insert a copied initialized range. This named form mirrors the source's
  /// `InsertSpanCopy` family without CLR enumerable or boxing adapters.
  ///
  /// # Safety
  /// Same as [`Self::insert_with_alignment`]; `values` must be initialized and
  /// must not alias the string's native allocation.
  pub unsafe fn insert_copy_range<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    index: usize,
    values: &[T]
  ) -> Result<(), NativeStringError> {
    unsafe { self.insert(allocator, index, values) }
  }
  /// Insert an initialized movable range. Native code units are trivially
  /// movable, so this preserves the source's span-move byte semantics and
  /// leaves the caller's initialized span unchanged.
  ///
  /// # Safety
  /// Same as [`Self::insert_copy_range`].
  pub unsafe fn insert_move_range<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    index: usize,
    values: &mut [T]
  ) -> Result<(), NativeStringError> {
    unsafe { self.insert(allocator, index, values) }
  }
  /// Replace this string with an initialized range copied from another native
  /// string. The scratch vector is Rust-owned; native storage still uses only
  /// `allocator`.
  ///
  /// # Safety
  /// Both strings must be live initialized native objects, `self` must own its
  /// allocation through `allocator`, and the objects must not alias.
  pub unsafe fn copy_range_from<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    source: &Self,
    source_index: usize,
    source_count: usize
  ) -> Result<(), NativeStringError> {
    if core::ptr::eq(self, source) {
      return Err(NativeStringError::AliasedInput);
    }
    let source_header = unsafe { Self::read_borrowed_header(source.as_bytes_ptr()) }?;
    let source_storage_bytes = if source_header.large {
      allocation_bytes::<T>(
        usize::try_from(source_header.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?
      )?
    } else {
      NATIVE_STRING_BUFFER_BYTES
    };
    if unsafe { self.overlaps(source_header.data, source_storage_bytes)? } {
      return Err(NativeStringError::AliasedInput);
    }
    let source_bytes = source_count
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    if unsafe { self.overlaps(source_header.data, source_bytes)? } {
      return Err(NativeStringError::AliasedInput);
    }
    let values = unsafe { source.to_array(source_index, source_count)? };
    unsafe { self.reserve(allocator, source_count) }?;
    unsafe { self.set_length(0) }?;
    for (index, value) in values.into_iter().enumerate() {
      unsafe { self.write_unit(index, value)? };
    }
    unsafe { self.set_length(source_count) }
  }
  /// Replace this string with an initialized range moved from another native
  /// string. Native code units are trivially movable, so the source remains a
  /// valid native string just as the source's `InsertSpanMove` span overload
  /// leaves its caller-owned span initialized.
  ///
  /// # Safety
  /// Same as [`Self::copy_range_from`].
  pub unsafe fn move_range_from<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    source: &Self,
    source_index: usize,
    source_count: usize
  ) -> Result<(), NativeStringError> {
    unsafe { self.copy_range_from(allocator, source, source_index, source_count) }
  }
  unsafe fn swap_units(&mut self, left: usize, right: usize) -> Result<(), NativeStringError> {
    let left_value = unsafe { self.read_unit(left)? };
    let right_value = unsafe { self.read_unit(right)? };
    unsafe { self.write_unit(left, right_value)? };
    unsafe { self.write_unit(right, left_value)? };
    Ok(())
  }
  /// Append UTF-8 text, converting to UTF-16 code units for `NativeString<u16>`.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage and `allocator`
  /// must match its allocation and native memory-space policy.
  pub unsafe fn append_utf8<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    value: &str
  ) -> Result<(), NativeStringError> {
    if T::BYTE_WIDTH == 1 {
      unsafe { self.reserve(allocator, value.len()) }?;
      let mut index = self.len()?;
      for byte in value.as_bytes().iter().copied() {
        unsafe { self.write_unit(index, T::from_u8(byte))? };
        index += 1;
      }
      unsafe { self.set_length(index) }
    } else {
      let units = value
        .chars()
        .map(char::len_utf16)
        .try_fold(0usize, |sum, count| sum.checked_add(count))
        .ok_or(NativeStringError::ArithmeticOverflow)?;
      unsafe { self.reserve(allocator, units) }?;
      let start = self.len()?;
      let mut index = start;
      for character in value.chars() {
        let mut encoded = [0u16; 2];
        for unit in character.encode_utf16(&mut encoded).iter().copied() {
          unsafe { self.write_unit(index, T::from_u16(unit))? };
          index += 1;
        }
      }
      unsafe { self.set_length(index) }
    }
  }
  /// Append validated UTF-16 code units, converting to UTF-8 bytes for
  /// `NativeString<u8>`.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage and `allocator`
  /// must match its allocation and native memory-space policy. `value` must be
  /// initialized for its full slice lifetime.
  pub unsafe fn append_utf16<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    value: &[u16]
  ) -> Result<(), NativeStringError> {
    if T::BYTE_WIDTH == 2 {
      for result in char::decode_utf16(value.iter().copied()) {
        if result.is_err() {
          return Err(NativeStringError::InvalidUtf16);
        }
      }
      unsafe { self.reserve(allocator, value.len()) }?;
      let mut index = self.len()?;
      for unit in value.iter().copied() {
        unsafe { self.write_unit(index, T::from_u16(unit))? };
        index += 1;
      }
      unsafe { self.set_length(index) }
    } else {
      let mut bytes = 0usize;
      for result in char::decode_utf16(value.iter().copied()) {
        let character = result.map_err(|_| NativeStringError::InvalidUtf16)?;
        bytes = bytes
          .checked_add(character.len_utf8())
          .ok_or(NativeStringError::ArithmeticOverflow)?;
      }
      unsafe { self.reserve(allocator, bytes) }?;
      let mut index = self.len()?;
      for result in char::decode_utf16(value.iter().copied()) {
        let character = result.map_err(|_| NativeStringError::InvalidUtf16)?;
        let mut encoded = [0u8; 4];
        for byte in character.encode_utf8(&mut encoded).as_bytes().iter().copied() {
          unsafe { self.write_unit(index, T::from_u8(byte))? };
          index += 1;
        }
      }
      unsafe { self.set_length(index) }
    }
  }
  /// Convert the initialized native code units to a Rust UTF-8 string.
  ///
  /// # Safety
  /// `self` must be a live initialized native object and its allocation must
  /// remain live during conversion.
  pub unsafe fn to_utf8(&self) -> Result<String, NativeStringError> {
    if T::BYTE_WIDTH == 1 {
      let length = self.len()?;
      let mut bytes = Vec::new();
      bytes
        .try_reserve_exact(length)
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      for index in 0..length {
        bytes.push(unsafe { self.read_unit(index)? }.to_u8());
      }
      String::from_utf8(bytes).map_err(|_| NativeStringError::InvalidUtf8)
    } else {
      let units = unsafe { self.to_vec()? };
      let mut result = String::new();
      result
        .try_reserve(units.len())
        .map_err(|_| NativeStringError::RustAllocationFailed)?;
      for character in char::decode_utf16(units.iter().copied().map(NativeStringUnit::to_u16)) {
        result.push(character.map_err(|_| NativeStringError::InvalidUtf16)?);
      }
      Ok(result)
    }
  }
  /// Apply the pinned static encoding policy to UTF-8 Rust text. `Unicode`
  /// converts to UTF-16 code units; `System` requires the Windows ACP provider
  /// and is rejected rather than silently treating ACP bytes as UTF-8.
  ///
  /// # Safety
  /// `self` must be exclusively mutable live native storage and `allocator`
  /// must match its allocation and native memory-space policy.
  pub unsafe fn append_text_with_encoding<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    encoding: NativeStringEncoding,
    value: &str
  ) -> Result<(), NativeStringError> {
    match encoding {
      NativeStringEncoding::System => Err(NativeStringError::UnsupportedEncoding(
        "IStaticEncoding.System ACP conversion requires its Windows provider"
      )),
      NativeStringEncoding::Unicode => {
        if T::BYTE_WIDTH != 2 {
          return Err(NativeStringError::UnsupportedEncoding(
            "Unicode policy requires u16 code units"
          ));
        }
        unsafe { self.append_utf8(allocator, value) }
      }
    }
  }
  /// Append text through an explicit System ACP provider.  This is the native
  /// `StdString.AddString` equivalent; the provider decides the ACP and
  /// replacement fallback.  Unicode `StdWString` uses `append_utf8` instead.
  ///
  /// # Safety
  /// The string must be exclusively mutable live native storage, `allocator`
  /// must own any large allocation, and the provider must not retain native
  /// pointers supplied during conversion.
  pub unsafe fn append_system_text<A: NativeAllocator, P: SystemEncodingProvider>(
    &mut self,
    allocator: &mut A,
    provider: &P,
    value: &str
  ) -> Result<(), NativeStringError> {
    if T::BYTE_WIDTH != 1 {
      return Err(NativeStringError::UnsupportedEncoding(
        "System policy requires u8 code units"
      ));
    }
    let encoded = provider.encode(value)?;
    let mut index = self.len()?;
    unsafe { self.reserve(allocator, encoded.len()) }?;
    for byte in encoded {
      unsafe { self.write_unit(index, T::from_u8(byte))? };
      index += 1;
    }
    unsafe { self.set_length(index) }
  }
  /// Append initialized UTF-16 through an explicit System ACP provider.  It
  /// is exposed separately so unpaired-surrogate replacement behavior can be
  /// tested against the pinned `.NET Encoding.System` source behavior.
  ///
  /// # Safety
  /// The string must be exclusively mutable live native storage and the
  /// allocator/provider obligations of [`Self::append_system_text`] apply.
  pub unsafe fn append_system_utf16<A: NativeAllocator, P: SystemEncodingProvider>(
    &mut self,
    allocator: &mut A,
    provider: &P,
    value: &[u16]
  ) -> Result<(), NativeStringError> {
    if T::BYTE_WIDTH != 1 {
      return Err(NativeStringError::UnsupportedEncoding(
        "System policy requires u8 code units"
      ));
    }
    let encoded = provider.encode_utf16(value)?;
    let mut index = self.len()?;
    unsafe { self.reserve(allocator, encoded.len()) }?;
    for byte in encoded {
      unsafe { self.write_unit(index, T::from_u8(byte))? };
      index += 1;
    }
    unsafe { self.set_length(index) }
  }
  /// Decode a native System string through the explicit ACP provider.
  ///
  /// # Safety
  /// The string must be a live initialized native byte string and its
  /// allocation must remain live for the duration of the provider call.
  pub unsafe fn to_system_text<P: SystemEncodingProvider>(&self, provider: &P) -> Result<String, NativeStringError> {
    if T::BYTE_WIDTH != 1 {
      return Err(NativeStringError::UnsupportedEncoding(
        "System policy requires u8 code units"
      ));
    }
    let bytes = unsafe { self.to_vec()? };
    let mut raw = Vec::new();
    raw
      .try_reserve_exact(bytes.len())
      .map_err(|_| NativeStringError::RustAllocationFailed)?;
    raw.extend(bytes.into_iter().map(NativeStringUnit::to_u8));
    provider.decode(&raw)
  }
  unsafe fn read_unit(&self, index: usize) -> Result<T, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let length = usize::try_from(header.length).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    if index >= length {
      return Err(NativeStringError::OutOfBounds { index, length });
    }
    unsafe { Self::read_unit_at(header.data, index) }
  }
  unsafe fn write_unit(&mut self, index: usize, value: T) -> Result<(), NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let capacity = usize::try_from(header.usable_capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?;
    if index >= capacity {
      return Err(NativeStringError::OutOfBounds {
        index,
        length: capacity
      });
    }
    unsafe { Self::write_unit_at(header.data.cast_mut(), index, value) }
  }
  unsafe fn read_unit_at(data: *const u8, index: usize) -> Result<T, NativeStringError> {
    let offset = index
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    Ok(unsafe { T::read_unaligned(data.add(offset)) })
  }
  unsafe fn write_unit_at(data: *mut u8, index: usize, value: T) -> Result<(), NativeStringError> {
    let offset = index
      .checked_mul(T::BYTE_WIDTH)
      .ok_or(NativeStringError::ArithmeticOverflow)?;
    unsafe { T::write_unaligned(data.add(offset), value) };
    Ok(())
  }
  unsafe fn data_ptr(&self) -> Result<*mut u8, NativeStringError> {
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    Ok(header.data.cast_mut())
  }
  unsafe fn overlaps(&self, input: *const u8, input_bytes: usize) -> Result<bool, NativeStringError> {
    if input_bytes == 0 {
      return Ok(false);
    }
    if input.is_null() {
      return Err(NativeStringError::NullPointer);
    }
    let header = unsafe { Self::read_borrowed_header(self.as_bytes_ptr()) }?;
    let allocation_bytes = if header.large {
      allocation_bytes::<T>(usize::try_from(header.capacity).map_err(|_| NativeStringError::ArithmeticOverflow)?)?
    } else {
      NATIVE_STRING_BUFFER_BYTES
    };
    ranges_overlap(header.data as usize, allocation_bytes, input as usize, input_bytes)
  }
  fn as_bytes_ptr(&self) -> *const u8 {
    self as *const Self as *const u8
  }
  fn as_bytes_mut_ptr(&mut self) -> *mut u8 {
    self as *mut Self as *mut u8
  }
  unsafe fn write_u64(base: *const u8, offset: usize, value: u64) {
    // SAFETY: the caller has exclusive access to the 32-byte object.
    unsafe { ptr::write_unaligned(base.cast_mut().add(offset).cast::<u64>(), value) };
  }
  unsafe fn write_pointer(base: *mut u8, value: *mut u8) {
    // SAFETY: the caller has exclusive access to the first eight header bytes.
    unsafe { ptr::write_unaligned(base.cast::<*mut u8>(), value) };
  }
}
#[derive(Clone, Copy, Debug)]
pub struct NativeStringHeader {
  pub length: u64,
  pub capacity: u64,
  pub data: *const u8,
  pub large: bool,
  pub reported_capacity: u64,
  pub usable_capacity: u64
}
fn validate_alignment(alignment: usize) -> Result<(), NativeStringError> {
  if alignment == 0 || !alignment.is_power_of_two() || alignment > isize::MAX as usize {
    return Err(NativeStringError::UnsupportedAlignment);
  }
  Ok(())
}
fn allocation_bytes<T: NativeStringUnit>(capacity: usize) -> Result<usize, NativeStringError> {
  allocation_bytes_with_capacity::<T>(capacity)
}
fn allocation_bytes_with_capacity<T: NativeStringUnit>(capacity: usize) -> Result<usize, NativeStringError> {
  capacity
    .checked_add(1)
    .and_then(|units| units.checked_mul(T::BYTE_WIDTH))
    .filter(|bytes| *bytes <= isize::MAX as usize)
    .ok_or(NativeStringError::ArithmeticOverflow)
}
fn ranges_overlap(left: usize, left_len: usize, right: usize, right_len: usize) -> Result<bool, NativeStringError> {
  let left_end = left
    .checked_add(left_len)
    .ok_or(NativeStringError::ArithmeticOverflow)?;
  let right_end = right
    .checked_add(right_len)
    .ok_or(NativeStringError::ArithmeticOverflow)?;
  Ok(left < right_end && right < left_end)
}
fn checked_range(length: usize, index: usize, count: usize) -> Result<(usize, usize), NativeStringError> {
  let end = index.checked_add(count).ok_or(NativeStringError::ArithmeticOverflow)?;
  if index > length || end > length {
    return Err(NativeStringError::InvalidRange);
  }
  Ok((index, end))
}
const _: () = {
  assert!(size_of::<NativeString<u8>>() == NATIVE_STRING_SIZE);
  assert!(size_of::<NativeString<u16>>() == NATIVE_STRING_SIZE);
  assert!(align_of::<NativeString<u8>>() == 8);
  assert!(align_of::<NativeString<u16>>() == 8);
};
