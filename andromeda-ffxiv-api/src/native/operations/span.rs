//! Checked span views for the pinned `StdSpan<T>` and `StdSpanReadOnly<T>`
//! families.  A span is a view, never an owner: it has no `Drop` and does not
//! allocate.  The safe view constructors retain a Rust source borrow; native
//! pointer constructors and element access are explicitly unsafe.

use core::marker::PhantomData;
use core::ptr;

use crate::native::std::ElementOps;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanError {
  NegativeLength,
  InvalidRange,
  ArithmeticOverflow,
  OutOfBounds { index: usize, len: usize },
  DestinationTooSmall,
  AliasedInput,
  UnsupportedOperation(&'static str)
}

impl core::fmt::Display for SpanError {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(f, "native span operation failed: {self:?}")
  }
}

fn checked_range(source_len: usize, base_offset: usize, length: usize) -> Result<(), SpanError> {
  let end = base_offset.checked_add(length).ok_or(SpanError::ArithmeticOverflow)?;
  if end > source_len { Err(SpanError::InvalidRange) } else { Ok(()) }
}

/// An immutable, borrowed copied-source view.  `base_offset` and `source_len`
/// are retained rather than flattened so fixtures can verify source-specific
/// span metadata and subview arithmetic.
pub struct ReadOnlySpanView<'a, T> {
  source: &'a [T],
  base_offset: usize,
  length: usize
}

impl<'a, T> ReadOnlySpanView<'a, T> {
  pub fn from_source(source: &'a [T], base_offset: usize, length: usize) -> Result<Self, SpanError> {
    checked_range(source.len(), base_offset, length)?;
    Ok(Self {
      source,
      base_offset,
      length
    })
  }

  pub fn from_slice(source: &'a [T]) -> Self {
    Self {
      source,
      base_offset: 0,
      length: source.len()
    }
  }
  pub fn base_offset(&self) -> usize {
    self.base_offset
  }
  pub fn source_length(&self) -> usize {
    self.source.len()
  }
  pub fn len(&self) -> usize {
    self.length
  }
  pub fn is_empty(&self) -> bool {
    self.length == 0
  }
  pub fn get(&self, index: usize) -> Result<&T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(&self.source[self.base_offset + index])
  }
  pub fn as_slice(&self) -> &[T] {
    &self.source[self.base_offset..self.base_offset + self.length]
  }
  pub fn slice(&self, offset: usize, length: usize) -> Result<ReadOnlySpanView<'a, T>, SpanError> {
    if offset > self.length {
      return Err(SpanError::InvalidRange);
    }
    let end = offset.checked_add(length).ok_or(SpanError::ArithmeticOverflow)?;
    if end > self.length {
      return Err(SpanError::InvalidRange);
    }
    Self::from_source(self.source, self.base_offset + offset, length)
  }

  pub fn find_index<F: FnMut(&T) -> bool>(&self, mut predicate: F) -> Option<usize> {
    self.as_slice().iter().position(|value| predicate(value))
  }
  pub fn contains_by<F: FnMut(&T) -> bool>(&self, mut predicate: F) -> bool {
    self.find_index(|v| predicate(v)).is_some()
  }
  pub fn index_of_by<F: FnMut(&T, &T) -> bool>(&self, item: &T, mut equal: F) -> Option<usize> {
    self.as_slice().iter().position(|value| equal(value, item))
  }
  pub fn copy_to(&self, destination: &mut [T]) -> Result<(), SpanError>
  where
    T: Clone
  {
    if destination.len() < self.length {
      return Err(SpanError::DestinationTooSmall);
    }
    for (out, input) in destination.iter_mut().zip(self.as_slice()) {
      *out = input.clone();
    }
    Ok(())
  }
}

/// A mutable source-borrowed view.  Its methods delegate lookup to the same
/// checked range model as the immutable view and mutation to explicit native
/// `ElementOps`, never to Rust `Clone`/`Copy` inference.
pub struct MutableSpanView<'a, T> {
  source: &'a mut [T],
  base_offset: usize,
  length: usize
}

impl<'a, T> MutableSpanView<'a, T> {
  pub fn from_source(source: &'a mut [T], base_offset: usize, length: usize) -> Result<Self, SpanError> {
    checked_range(source.len(), base_offset, length)?;
    Ok(Self {
      source,
      base_offset,
      length
    })
  }
  pub fn from_slice(source: &'a mut [T]) -> Self {
    let length = source.len();
    Self {
      source,
      base_offset: 0,
      length
    }
  }
  pub fn base_offset(&self) -> usize {
    self.base_offset
  }
  pub fn source_length(&self) -> usize {
    self.source.len()
  }
  pub fn len(&self) -> usize {
    self.length
  }
  pub fn get(&self, index: usize) -> Result<&T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(&self.source[self.base_offset + index])
  }
  pub fn get_mut(&mut self, index: usize) -> Result<&mut T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(&mut self.source[self.base_offset + index])
  }
  pub fn as_slice(&self) -> &[T] {
    &self.source[self.base_offset..self.base_offset + self.length]
  }
  pub fn as_mut_slice(&mut self) -> &mut [T] {
    &mut self.source[self.base_offset..self.base_offset + self.length]
  }
  pub fn as_read_only(&self) -> ReadOnlySpanView<'_, T> {
    ReadOnlySpanView {
      source: self.as_slice(),
      base_offset: 0,
      length: self.length
    }
  }

  pub fn reverse<O: ElementOps<T>>(&mut self, ops: &O) -> Result<(), SpanError> {
    if !ops.is_swappable() {
      return Err(SpanError::UnsupportedOperation("swap"));
    }
    for i in 0..self.length / 2 {
      let left = &mut self.source[self.base_offset + i] as *mut T;
      let right = &mut self.source[self.base_offset + self.length - 1 - i] as *mut T;
      unsafe { ops.swap(left, right) };
    }
    Ok(())
  }

  pub fn assign_from<O: ElementOps<T>>(&mut self, ops: &O, source: &ReadOnlySpanView<'_, T>) -> Result<(), SpanError> {
    if source.length > self.length {
      return Err(SpanError::DestinationTooSmall);
    }
    if !ops.is_copy_assignable() {
      return Err(SpanError::UnsupportedOperation("copy assignment"));
    }
    if ptr::eq(self.source.as_ptr(), source.source.as_ptr()) {
      return Err(SpanError::AliasedInput);
    }
    for i in 0..source.length {
      let destination = &mut self.source[self.base_offset + i] as *mut T;
      unsafe { ops.assign_copy(source.get(i)? as *const T, destination) };
    }
    Ok(())
  }
}

/// Raw native mutable span header.  The source length and base offset are
/// explicit because a pointer and count alone cannot establish subview bounds.
#[repr(C)]
pub struct NativeSpan<T> {
  pub source: *mut T,
  pub source_length: usize,
  pub base_offset: usize,
  pub length: usize,
  marker: PhantomData<T>
}

impl<T> NativeSpan<T> {
  pub unsafe fn from_raw_parts(
    source: *mut T,
    source_length: usize,
    base_offset: usize,
    length: usize
  ) -> Result<Self, SpanError> {
    checked_range(source_length, base_offset, length)?;
    if length != 0 && source.is_null() {
      return Err(SpanError::InvalidRange);
    }
    Ok(Self {
      source,
      source_length,
      base_offset,
      length,
      marker: PhantomData
    })
  }
  pub fn is_empty(&self) -> bool {
    self.length == 0
  }
  pub unsafe fn get(&self, index: usize) -> Result<&T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(unsafe { &*self.source.add(self.base_offset + index) })
  }
  pub unsafe fn get_mut(&mut self, index: usize) -> Result<&mut T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(unsafe { &mut *self.source.add(self.base_offset + index) })
  }
  pub unsafe fn as_read_only(&self) -> NativeSpanReadOnly<T> {
    NativeSpanReadOnly {
      source: self.source.cast_const(),
      source_length: self.source_length,
      base_offset: self.base_offset,
      length: self.length,
      marker: PhantomData
    }
  }
}

/// Raw native immutable span header, matching `StdSpanReadOnly<T>`.
#[repr(C)]
pub struct NativeSpanReadOnly<T> {
  pub source: *const T,
  pub source_length: usize,
  pub base_offset: usize,
  pub length: usize,
  marker: PhantomData<T>
}

impl<T> NativeSpanReadOnly<T> {
  pub unsafe fn from_raw_parts(
    source: *const T,
    source_length: usize,
    base_offset: usize,
    length: usize
  ) -> Result<Self, SpanError> {
    checked_range(source_length, base_offset, length)?;
    if length != 0 && source.is_null() {
      return Err(SpanError::InvalidRange);
    }
    Ok(Self {
      source,
      source_length,
      base_offset,
      length,
      marker: PhantomData
    })
  }
  pub unsafe fn get(&self, index: usize) -> Result<&T, SpanError> {
    if index >= self.length {
      return Err(SpanError::OutOfBounds {
        index,
        len: self.length
      });
    }
    Ok(unsafe { &*self.source.add(self.base_offset + index) })
  }
}

pub type StdSpan<'a, T> = MutableSpanView<'a, T>;
pub type StdSpanReadOnly<'a, T> = ReadOnlySpanView<'a, T>;

/// Exact two-field native headers corresponding to the pinned span structs.
/// These are metadata views only; checked source-specific descriptors above
/// are preferred when the containing allocation's extent is available.
#[repr(C)]
pub struct NativeStdSpan<T> {
  pub begin: *mut T,
  pub count: isize
}

#[repr(C)]
pub struct NativeStdSpanReadOnly<T> {
  pub begin: *const T,
  pub count: isize
}

impl<T> NativeStdSpan<T> {
  pub unsafe fn from_raw_parts(begin: *mut T, count: isize) -> Result<Self, SpanError> {
    if count < 0 {
      return Err(SpanError::NegativeLength);
    }
    if count != 0 && begin.is_null() {
      return Err(SpanError::InvalidRange);
    }
    Ok(Self { begin, count })
  }

  pub unsafe fn get(&self, index: usize) -> Result<&T, SpanError> {
    let length = usize::try_from(self.count).map_err(|_| SpanError::ArithmeticOverflow)?;
    if index >= length {
      return Err(SpanError::OutOfBounds { index, len: length });
    }
    Ok(unsafe { &*self.begin.add(index) })
  }

  pub unsafe fn get_mut(&mut self, index: usize) -> Result<&mut T, SpanError> {
    let length = usize::try_from(self.count).map_err(|_| SpanError::ArithmeticOverflow)?;
    if index >= length {
      return Err(SpanError::OutOfBounds { index, len: length });
    }
    Ok(unsafe { &mut *self.begin.add(index) })
  }
}

impl<T> NativeStdSpanReadOnly<T> {
  pub unsafe fn from_raw_parts(begin: *const T, count: isize) -> Result<Self, SpanError> {
    if count < 0 {
      return Err(SpanError::NegativeLength);
    }
    if count != 0 && begin.is_null() {
      return Err(SpanError::InvalidRange);
    }
    Ok(Self { begin, count })
  }

  pub unsafe fn get(&self, index: usize) -> Result<&T, SpanError> {
    let length = usize::try_from(self.count).map_err(|_| SpanError::ArithmeticOverflow)?;
    if index >= length {
      return Err(SpanError::OutOfBounds { index, len: length });
    }
    Ok(unsafe { &*self.begin.add(index) })
  }
}
