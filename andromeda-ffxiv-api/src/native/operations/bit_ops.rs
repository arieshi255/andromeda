//! Checked, fixed-width equivalents of `InteropGenerator.Runtime.BitOps` and
//! `InteropGenerator.Runtime.BitArray` bit operations.
//!
//! The pinned implementation operates on `IBinaryInteger<T>`, which includes
//! signed integers even though native bit fields are normally unsigned.  The
//! [`BitValue`] conversion below deliberately works on the integer's fixed
//! width bit pattern, rather than on its mathematical value.  Consequently a
//! negative `i8` is represented as `0xff`, and setting or extracting a field
//! never changes the width or sign-extension rules of the source value.

use core::fmt;
use core::ops::Range;

use crate::native::support::{ContextError, NativeExecutionContext, NativeProvider, ProviderError};

/// A fixed-width integer bit pattern accepted by the runtime bit helpers.
pub trait BitValue: Copy + Eq {
  /// Width of the value in bits.
  const WIDTH: u32;

  /// Return the value as a zero-extended fixed-width bit pattern.
  fn to_bits(self) -> u128;

  /// Reconstruct a value from the low [`Self::WIDTH`] bits.
  fn from_bits(bits: u128) -> Self;
}

macro_rules! impl_bit_value {
  ($($type:ty => $width:expr),+ $(,)?) => {
    $(
      impl BitValue for $type {
        const WIDTH: u32 = $width;

        fn to_bits(self) -> u128 {
          self as u128
        }

        fn from_bits(bits: u128) -> Self {
          bits as Self
        }
      }
    )+
  };
}

impl_bit_value!(
  u8 => 8,
  u16 => 16,
  u32 => 32,
  u64 => 64,
  u128 => 128,
  usize => usize::BITS,
  i8 => 8,
  i16 => 16,
  i32 => 32,
  i64 => 64,
  i128 => 128,
  isize => isize::BITS
);

/// A range or shift that cannot be represented by a fixed-width value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BitError {
  InvalidIndex { index: i64, width: u32 },
  InvalidRange { start: i64, length: i64, width: u32 },
  RangeTooWide { length: i64 }
}

/// Errors from an owned, checked bit-array view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BitArrayError {
  LengthOverflow,
  AllocationFailed { bytes: usize },
  Index(BitError),
  Context(ContextError),
  Provider(ProviderError),
  NotReadable
}

impl From<BitError> for BitArrayError {
  fn from(error: BitError) -> Self {
    Self::Index(error)
  }
}

impl From<ContextError> for BitArrayError {
  fn from(error: ContextError) -> Self {
    Self::Context(error)
  }
}

impl From<ProviderError> for BitArrayError {
  fn from(error: ProviderError) -> Self {
    Self::Provider(error)
  }
}

impl fmt::Display for BitError {
  fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::InvalidIndex { index, width } => write!(output, "bit index {index} is outside 0..{width}"),
      Self::InvalidRange { start, length, width } => {
        write!(output, "bit range [{start}, {length}] is outside a {width}-bit value")
      }
      Self::RangeTooWide { length } => write!(output, "bit range length {length} exceeds 128 bits")
    }
  }
}

const fn low_mask(width: u32) -> u128 {
  if width == 128 { u128::MAX } else { (1u128 << width) - 1 }
}

fn checked_index<T: BitValue>(index: i64) -> Result<u32, BitError> {
  if index < 0 || index >= i64::from(T::WIDTH) {
    Err(BitError::InvalidIndex { index, width: T::WIDTH })
  } else {
    Ok(index as u32)
  }
}

fn checked_range<T: BitValue>(start: i64, length: i64) -> Result<(u32, u32), BitError> {
  if start < 0 || length < 0 || start > i64::from(T::WIDTH) || length > i64::from(T::WIDTH) - start {
    return Err(BitError::InvalidRange {
      start,
      length,
      width: T::WIDTH
    });
  }
  if length > 128 {
    return Err(BitError::RangeTooWide { length });
  }
  Ok((start as u32, length as u32))
}

fn checked_shift<T: BitValue>(shift: i64) -> Result<u32, BitError> {
  if shift < 0 || shift >= i64::from(T::WIDTH) {
    return Err(BitError::InvalidIndex {
      index: shift,
      width: T::WIDTH
    });
  }
  Ok(shift as u32)
}

/// The source helper is a pure operation and deliberately clamps its length:
/// non-positive lengths produce zero and lengths at least the fixed width
/// produce all bits set.  This is not an allocation or native-memory range.
pub fn create_low_bit_mask<T: BitValue>(length: i64) -> T {
  if length <= 0 {
    T::from_bits(0)
  } else if length >= i64::from(T::WIDTH) {
    T::from_bits(low_mask(T::WIDTH))
  } else {
    T::from_bits(low_mask(length as u32))
  }
}

/// Get one bit with checked index semantics.
pub fn get_bit<T: BitValue>(value: T, index: i64) -> Result<bool, BitError> {
  let index = checked_index::<T>(index)?;
  Ok(((value.to_bits() >> index) & 1) != 0)
}

/// Set one bit with checked index semantics.
pub fn set_bit<T: BitValue>(value: T, index: i64, enable: bool) -> Result<T, BitError> {
  let index = checked_index::<T>(index)?;
  let bit = 1u128 << index;
  let bits = if enable { value.to_bits() | bit } else { value.to_bits() & !bit };
  Ok(T::from_bits(bits & low_mask(T::WIDTH)))
}

/// Clear one bit with checked index semantics.
pub fn clear_bit<T: BitValue>(value: T, index: i64) -> Result<T, BitError> {
  set_bit(value, index, false)
}

/// Extract a masked field. `mask` is in the source's low-bit field form.
pub fn get_bits<T: BitValue>(value: T, shift: i64, mask: T) -> Result<T, BitError> {
  let shift = checked_shift::<T>(shift)?;
  Ok(T::from_bits((value.to_bits() >> shift) & mask.to_bits()))
}

/// Replace a masked field. Bits shifted beyond the fixed width are discarded,
/// matching fixed-width CLR integer overflow rather than widening the value.
pub fn set_bits<T: BitValue>(value: T, shift: i64, mask: T, new_value: T) -> Result<T, BitError> {
  let shift = checked_shift::<T>(shift)?;
  let mask_bits = mask.to_bits() & low_mask(T::WIDTH);
  let shifted_mask = mask_bits.wrapping_shl(shift) & low_mask(T::WIDTH);
  let bits = (value.to_bits() & !shifted_mask) | (new_value.to_bits().wrapping_shl(shift) & shifted_mask);
  Ok(T::from_bits(bits & low_mask(T::WIDTH)))
}

/// Clear every bit selected by a low-bit mask at `shift`.
pub fn clear_bits<T: BitValue>(value: T, shift: i64, mask: T) -> Result<T, BitError> {
  set_bits(value, shift, mask, T::from_bits(0))
}

/// Extract a contiguous low-to-high field without requiring callers to build a
/// mask first. Bit zero is the least significant bit, as in the CLR source.
pub fn get_range<T: BitValue>(value: T, range: Range<i64>) -> Result<T, BitError> {
  let (start, length) = checked_range::<T>(range.start, range.end.checked_sub(range.start).unwrap_or(-1))?;
  Ok(T::from_bits((value.to_bits() >> start) & low_mask(length)))
}

/// Replace a contiguous field. `new_value` is truncated to the requested
/// field width, just as the source's masked cast is truncated.
pub fn set_range<T: BitValue>(value: T, range: Range<i64>, new_value: T) -> Result<T, BitError> {
  let (start, length) = checked_range::<T>(range.start, range.end.checked_sub(range.start).unwrap_or(-1))?;
  let mask = T::from_bits(low_mask(length));
  set_bits(value, i64::from(start), mask, new_value)
}

/// An owned byte boundary for native bit storage. It intentionally does not
/// expose a pointer or manufacture a reference into native memory.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OwnedByteView {
  bytes: Vec<u8>
}

impl OwnedByteView {
  pub fn from_bytes(bytes: Vec<u8>) -> Self {
    Self { bytes }
  }

  pub fn zeroed(length: usize) -> Result<Self, BitArrayError> {
    let mut bytes = Vec::new();
    bytes
      .try_reserve_exact(length)
      .map_err(|_| BitArrayError::AllocationFailed { bytes: length })?;
    bytes.resize(length, 0);
    Ok(Self { bytes })
  }

  pub fn len(&self) -> usize {
    self.bytes.len()
  }

  pub fn is_empty(&self) -> bool {
    self.bytes.is_empty()
  }

  pub fn as_slice(&self) -> &[u8] {
    &self.bytes
  }

  pub fn as_mut_slice(&mut self) -> &mut [u8] {
    &mut self.bytes
  }

  pub fn into_bytes(self) -> Vec<u8> {
    self.bytes
  }
}

/// Safe owned storage equivalent of the native-memory `BitArray` helper.
/// Storage is little-endian within each byte: bit zero is byte zero's LSB.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BitArray {
  storage: OwnedByteView,
  bit_count: usize
}

impl BitArray {
  pub fn new(bit_count: u64) -> Result<Self, BitArrayError> {
    let bit_count = usize::try_from(bit_count).map_err(|_| BitArrayError::LengthOverflow)?;
    let byte_count = bit_count.checked_add(7).ok_or(BitArrayError::LengthOverflow)? / 8;
    Ok(Self {
      storage: OwnedByteView::zeroed(byte_count)?,
      bit_count
    })
  }

  /// Make a view from an exact owned native-byte copy. Extra bytes are
  /// rejected so a caller cannot accidentally claim a larger native extent.
  pub fn from_owned_bytes(bytes: Vec<u8>, bit_count: u64) -> Result<Self, BitArrayError> {
    let bit_count = usize::try_from(bit_count).map_err(|_| BitArrayError::LengthOverflow)?;
    let byte_count = bit_count.checked_add(7).ok_or(BitArrayError::LengthOverflow)? / 8;
    if bytes.len() != byte_count {
      return Err(BitArrayError::LengthOverflow);
    }
    Ok(Self {
      storage: OwnedByteView::from_bytes(bytes),
      bit_count
    })
  }

  pub fn from_bytes(bytes: Vec<u8>, bit_count: u64) -> Result<Self, BitArrayError> {
    Self::from_owned_bytes(bytes, bit_count)
  }

  /// Read exactly the bytes needed by a native bit array. This is a read-only
  /// copy through the existing provider and does not validate or mutate a live
  /// native object beyond the provider's ordinary readability checks.
  pub fn copy_from_native<P: NativeProvider>(
    context: &NativeExecutionContext<'_, P>,
    address: u64,
    bit_count: u64
  ) -> Result<Self, BitArrayError> {
    context.ensure_live()?;
    let bit_count_usize = usize::try_from(bit_count).map_err(|_| BitArrayError::LengthOverflow)?;
    let byte_count = bit_count_usize.checked_add(7).ok_or(BitArrayError::LengthOverflow)? / 8;
    if byte_count == 0 {
      return Self::from_owned_bytes(Vec::new(), bit_count);
    }
    if address == 0 {
      return Err(BitArrayError::NotReadable);
    }
    if !context.provider().is_readable(address, byte_count as u64) {
      return Err(BitArrayError::NotReadable);
    }
    let mut bytes = Vec::new();
    bytes
      .try_reserve_exact(byte_count)
      .map_err(|_| BitArrayError::AllocationFailed { bytes: byte_count })?;
    bytes.resize(byte_count, 0);
    context.provider().read_exact(address, &mut bytes)?;
    Self::from_owned_bytes(bytes, bit_count)
  }

  /// Read the pinned 16-byte `BitArray` wrapper (`byte*` at offset zero and
  /// `int bitCount` at offset eight), then copy its pointee. The wrapper and
  /// pointee are both provider-read operations; neither is turned into a Rust
  /// reference.
  pub fn copy_from_native_struct<P: NativeProvider>(
    context: &NativeExecutionContext<'_, P>,
    address: u64
  ) -> Result<Self, BitArrayError> {
    if address == 0 {
      return Err(BitArrayError::NotReadable);
    }
    context.ensure_live()?;
    if !context.provider().is_readable(address, 16) {
      return Err(BitArrayError::NotReadable);
    }
    let mut header = [0u8; 16];
    context.provider().read_exact(address, &mut header)?;
    let pointer = u64::from_le_bytes([
      header[0], header[1], header[2], header[3], header[4], header[5], header[6], header[7]
    ]);
    let bit_count = i32::from_le_bytes([header[8], header[9], header[10], header[11]]);
    if bit_count < 0 {
      return Err(BitArrayError::LengthOverflow);
    }
    Self::copy_from_native(context, pointer, bit_count as u64)
  }

  pub fn bit_count(&self) -> usize {
    self.bit_count
  }

  pub fn byte_length(&self) -> usize {
    self.storage.len()
  }

  pub fn as_bytes(&self) -> &[u8] {
    self.storage.as_slice()
  }

  pub fn as_mut_bytes(&mut self) -> &mut [u8] {
    self.storage.as_mut_slice()
  }

  fn checked_index(&self, index: i64) -> Result<(usize, u8), BitArrayError> {
    if index < 0 || usize::try_from(index).ok().is_none_or(|index| index >= self.bit_count) {
      return Err(BitArrayError::Index(BitError::InvalidIndex {
        index,
        width: self.bit_count.min(u32::MAX as usize) as u32
      }));
    }
    let index = index as usize;
    Ok((index / 8, 1u8 << (index % 8)))
  }

  pub fn get(&self, index: i64) -> Result<bool, BitArrayError> {
    let (byte, mask) = self.checked_index(index)?;
    Ok(self.storage.as_slice()[byte] & mask != 0)
  }

  pub fn set(&mut self, index: i64, value: bool) -> Result<(), BitArrayError> {
    let (byte, mask) = self.checked_index(index)?;
    if value {
      self.storage.as_mut_slice()[byte] |= mask;
    } else {
      self.storage.as_mut_slice()[byte] &= !mask;
    }
    Ok(())
  }

  pub fn clear(&mut self, index: i64) -> Result<(), BitArrayError> {
    self.set(index, false)
  }

  pub fn try_get(&self, index: i64) -> Option<bool> {
    self.get(index).ok()
  }

  pub fn try_set(&mut self, index: i64, value: bool) -> bool {
    self.set(index, value).is_ok()
  }

  pub fn pop_count(&self) -> usize {
    let full_bytes = self.bit_count / 8;
    let mut count = self.storage.as_slice()[..full_bytes]
      .iter()
      .map(|byte| byte.count_ones() as usize)
      .sum();
    let remaining = self.bit_count % 8;
    if remaining != 0 {
      count += (self.storage.as_slice()[full_bytes] & ((1u8 << remaining) - 1)).count_ones() as usize;
    }
    count
  }

  pub fn get_range(&self, range: Range<i64>) -> Result<u128, BitArrayError> {
    let length = range
      .end
      .checked_sub(range.start)
      .ok_or(BitArrayError::LengthOverflow)?;
    if length > 128 {
      return Err(BitArrayError::Index(BitError::RangeTooWide { length }));
    }
    if range.start < 0 ||
      length < 0 ||
      range.start > self.bit_count as i64 ||
      length > self.bit_count as i64 - range.start
    {
      return Err(BitArrayError::Index(BitError::InvalidRange {
        start: range.start,
        length,
        width: self.bit_count.min(u32::MAX as usize) as u32
      }));
    }
    let mut result = 0u128;
    for offset in 0..length {
      if self.get(range.start + offset)? {
        result |= 1u128 << (offset as u32);
      }
    }
    Ok(result)
  }

  pub fn set_range(&mut self, range: Range<i64>, value: u128) -> Result<(), BitArrayError> {
    let length = range
      .end
      .checked_sub(range.start)
      .ok_or(BitArrayError::LengthOverflow)?;
    let _ = self.get_range(range.clone())?;
    for offset in 0..length {
      self.set(range.start + offset, ((value >> (offset as u32)) & 1) != 0)?;
    }
    Ok(())
  }

  pub fn clear_range(&mut self, range: Range<i64>) -> Result<(), BitArrayError> {
    self.set_range(range, 0)
  }

  pub fn clear_all(&mut self) {
    self.storage.as_mut_slice().fill(0);
  }

  pub fn set_all(&mut self) {
    self.storage.as_mut_slice().fill(u8::MAX);
    let remaining = self.bit_count % 8;
    if remaining != 0 {
      let last = self.storage.len() - 1;
      self.storage.as_mut_slice()[last] = (1u8 << remaining) - 1;
    }
  }

  pub fn unit_count(&self) -> usize {
    self.storage.len()
  }

  pub fn get_unit(&self, index: i64) -> Result<u8, BitArrayError> {
    if index < 0 ||
      usize::try_from(index)
        .ok()
        .is_none_or(|index| index >= self.storage.len())
    {
      return Err(BitArrayError::Index(BitError::InvalidIndex {
        index,
        width: self.storage.len().min(u32::MAX as usize) as u32
      }));
    }
    Ok(self.storage.as_slice()[index as usize])
  }

  pub fn set_unit(&mut self, index: i64, value: u8) -> Result<(), BitArrayError> {
    if index < 0 ||
      usize::try_from(index)
        .ok()
        .is_none_or(|index| index >= self.storage.len())
    {
      return Err(BitArrayError::Index(BitError::InvalidIndex {
        index,
        width: self.storage.len().min(u32::MAX as usize) as u32
      }));
    }
    self.storage.as_mut_slice()[index as usize] = value;
    if index as usize == self.storage.len().saturating_sub(1) && self.bit_count % 8 != 0 {
      self.storage.as_mut_slice()[index as usize] &= (1u8 << (self.bit_count % 8)) - 1;
    }
    Ok(())
  }
}

/// A namespace matching the static C# `BitOps` class.
pub struct BitOps;

impl BitOps {
  pub fn create_low_bit_mask<T: BitValue>(length: i64) -> T {
    create_low_bit_mask(length)
  }

  pub fn get_bit<T: BitValue>(value: T, index: i64) -> Result<bool, BitError> {
    get_bit(value, index)
  }

  pub fn set_bit<T: BitValue>(value: T, index: i64, enable: bool) -> Result<T, BitError> {
    set_bit(value, index, enable)
  }

  pub fn clear_bit<T: BitValue>(value: T, index: i64) -> Result<T, BitError> {
    clear_bit(value, index)
  }

  pub fn get_bits<T: BitValue>(value: T, shift: i64, mask: T) -> Result<T, BitError> {
    get_bits(value, shift, mask)
  }

  pub fn set_bits<T: BitValue>(value: T, shift: i64, mask: T, new_value: T) -> Result<T, BitError> {
    set_bits(value, shift, mask, new_value)
  }

  pub fn clear_bits<T: BitValue>(value: T, shift: i64, mask: T) -> Result<T, BitError> {
    clear_bits(value, shift, mask)
  }

  pub fn get_range<T: BitValue>(value: T, range: Range<i64>) -> Result<T, BitError> {
    get_range(value, range)
  }

  pub fn set_range<T: BitValue>(value: T, range: Range<i64>, new_value: T) -> Result<T, BitError> {
    set_range(value, range, new_value)
  }
}

/// Adapter contract for enums whose underlying representation is a fixed-width
/// integer. Implementations must preserve the CLR underlying bit pattern; no
/// validity check is performed because native enums may contain unknown values.
pub trait EnumBitValue: Copy {
  type Repr: BitValue;

  fn to_repr(self) -> Self::Repr;
  fn from_repr(value: Self::Repr) -> Self;
}

pub fn get_enum_bits<E: EnumBitValue>(value: E, shift: i64, mask: E::Repr) -> Result<E::Repr, BitError> {
  get_bits(value.to_repr(), shift, mask)
}

pub fn set_enum_bits<E: EnumBitValue>(value: E, shift: i64, mask: E::Repr, new_value: E) -> Result<E, BitError> {
  set_bits(value.to_repr(), shift, mask, new_value.to_repr()).map(E::from_repr)
}

/// Resolve only through the already validated execution-context capabilities.
/// This is intentionally a forwarding helper, not a resolver cache or address
/// store. Address identity and generation remain owned by `NativeExecutionContext`.
pub fn resolve_signature<P: crate::native::support::NativeProvider>(
  context: &crate::native::support::NativeExecutionContext<'_, P>,
  signature: &crate::native::support::Signature<'_>,
  domain: crate::native::support::TargetDomain
) -> Result<crate::native::support::ValidatedTarget, crate::native::support::ContextError> {
  context.resolve_signature(signature, domain)
}

/// Resolve a readable data address through the existing context API. No
/// callable or overlapping-storage capability is inferred from this function.
pub fn resolve_data_signature<P: crate::native::support::NativeProvider>(
  context: &crate::native::support::NativeExecutionContext<'_, P>,
  signature: &crate::native::support::Signature<'_>,
  length: u64
) -> Result<crate::native::support::ValidatedDataAddress, crate::native::support::ContextError> {
  context.resolve_signature_data(signature, length)
}
