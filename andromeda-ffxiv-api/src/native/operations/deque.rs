//! Checked operations for the pinned `STD.StdDeque<T>` representation.
//!
//! This is a borrowed native header.  The map and blocks are released only by
//! an explicit call with the matching allocator; the type deliberately has no
//! `Drop` implementation and never uses Rust's allocator for native storage.

use core::marker::PhantomData;
use core::mem::{align_of, size_of};
use core::ptr;

use crate::native::std::{ElementOps, NativeAllocator};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DequeError {
  InvalidLayout,
  NullPointer,
  ArithmeticOverflow,
  AllocationFailed { bytes: usize, alignment: usize },
  OutOfBounds { index: usize, len: usize },
  InvalidRange,
  AliasedInput,
  UnsupportedOperation(&'static str)
}

impl core::fmt::Display for DequeError {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(f, "native StdDeque operation failed: {self:?}")
  }
}

/// The five native fields observed in `StdDeque<T>`.
#[repr(C)]
pub struct StdDeque<T> {
  pub container_base: *mut (),
  pub map: *mut *mut T,
  pub map_size: u64,
  pub my_off: u64,
  pub my_size: u64
}

impl<T> Default for StdDeque<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> StdDeque<T> {
  pub const fn new() -> Self {
    Self {
      container_base: ptr::null_mut(),
      map: ptr::null_mut(),
      map_size: 0,
      my_off: 0,
      my_size: 0
    }
  }

  pub fn len(&self) -> Result<usize, DequeError> {
    usize::try_from(self.my_size).map_err(|_| DequeError::ArithmeticOverflow)
  }

  pub fn is_empty(&self) -> bool {
    self.my_size == 0
  }

  pub fn map_size(&self) -> u64 {
    self.map_size
  }

  /// The source's block-size formula.  Zero-sized native elements have no
  /// verified representation and are rejected rather than guessed.
  pub const fn block_size_for_size(element_size: usize) -> Result<usize, DequeError> {
    if element_size == 0 {
      return Err(DequeError::InvalidLayout);
    }
    Ok(if element_size <= 1 {
      16
    } else if element_size <= 2 {
      8
    } else if element_size <= 4 {
      4
    } else if element_size <= 8 {
      2
    } else {
      1
    })
  }

  pub fn block_size() -> Result<usize, DequeError> {
    Self::block_size_for_size(size_of::<T>())
  }

  fn validated(&self) -> Result<(usize, usize, usize), DequeError> {
    let block = Self::block_size()?;
    if self.map_size == 0 {
      if !self.map.is_null() || self.my_size != 0 {
        return Err(DequeError::InvalidLayout);
      }
      return Ok((block, 0, 0));
    }
    if self.map.is_null() || !self.map_size.is_power_of_two() {
      return Err(DequeError::InvalidLayout);
    }
    let slots = usize::try_from(self.map_size).map_err(|_| DequeError::ArithmeticOverflow)?;
    let capacity = slots.checked_mul(block).ok_or(DequeError::ArithmeticOverflow)?;
    let off = usize::try_from(self.my_off).map_err(|_| DequeError::ArithmeticOverflow)?;
    let len = self.len()?;
    if off >= capacity || len > capacity {
      return Err(DequeError::InvalidLayout);
    }
    Ok((block, capacity, len))
  }

  fn index(&self, index: usize) -> Result<*mut T, DequeError> {
    let (block, capacity, len) = self.validated()?;
    if index >= len {
      return Err(DequeError::OutOfBounds { index, len });
    }
    let actual = (usize::try_from(self.my_off).map_err(|_| DequeError::ArithmeticOverflow)? + index) % capacity;
    unsafe { self.slot(block, actual) }
  }

  unsafe fn slot(&self, block: usize, actual: usize) -> Result<*mut T, DequeError> {
    let map_index =
      (actual / block) & (usize::try_from(self.map_size).map_err(|_| DequeError::ArithmeticOverflow)? - 1);
    let base = unsafe { *self.map.add(map_index) };
    if base.is_null() {
      return Err(DequeError::NullPointer);
    }
    Ok(unsafe { base.add(actual % block) })
  }

  /// Read an initialized element.  Pointer provenance and native lifetime are
  /// the caller's responsibility; integer metadata checks cannot establish it.
  pub unsafe fn get(&self, index: usize) -> Result<&T, DequeError> {
    let p = self.index(index)?;
    Ok(unsafe { &*p })
  }

  pub unsafe fn get_mut(&mut self, index: usize) -> Result<&mut T, DequeError> {
    let p = self.index(index)?;
    Ok(unsafe { &mut *p })
  }

  /// Iterate initialized elements in logical order.  Native provenance and
  /// lifetime remain the caller's responsibility.
  pub unsafe fn iter(&self) -> DequeIter<'_, T> {
    DequeIter {
      owner: self,
      index: 0,
      length: self.len().unwrap_or(0),
      marker: PhantomData
    }
  }

  pub unsafe fn reserve<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    additional: usize
  ) -> Result<(), DequeError> {
    let len = self.len()?;
    let required = len.checked_add(additional).ok_or(DequeError::ArithmeticOverflow)?;
    let (_, capacity, _) = self.validated()?;
    if required <= capacity && !self.map.is_null() {
      return Ok(());
    }
    let mut map_size = if self.map_size == 0 {
      8usize
    } else {
      usize::try_from(self.map_size).map_err(|_| DequeError::ArithmeticOverflow)?
    };
    let block = Self::block_size()?;
    while map_size.checked_mul(block).ok_or(DequeError::ArithmeticOverflow)? < required {
      map_size = map_size.checked_mul(2).ok_or(DequeError::ArithmeticOverflow)?;
    }
    unsafe { self.rebuild(allocator, ops, map_size, None) }
  }

  unsafe fn allocate_map<A: NativeAllocator>(
    allocator: &mut A,
    map_size: usize,
    block_bytes: usize
  ) -> Result<(*mut *mut T, usize), DequeError> {
    let map_bytes = map_size
      .checked_mul(size_of::<*mut T>())
      .ok_or(DequeError::ArithmeticOverflow)?;
    let map_align = align_of::<*mut T>();
    let map = unsafe { allocator.allocate(map_bytes, map_align) }.cast::<*mut T>();
    if map.is_null() {
      return Err(DequeError::AllocationFailed {
        bytes: map_bytes,
        alignment: map_align
      });
    }
    for i in 0..map_size {
      unsafe { map.add(i).write(ptr::null_mut()) };
    }
    let alignment = align_of::<T>().max(16);
    for i in 0..map_size {
      let block = unsafe { allocator.allocate(block_bytes, alignment) }.cast::<T>();
      if block.is_null() {
        for j in 0..i {
          let old = unsafe { *map.add(j) };
          unsafe { allocator.deallocate(old.cast(), block_bytes, alignment) };
        }
        unsafe { allocator.deallocate(map.cast(), map_bytes, map_align) };
        return Err(DequeError::AllocationFailed {
          bytes: block_bytes,
          alignment
        });
      }
      unsafe { map.add(i).write(block) };
    }
    Ok((map, map_bytes))
  }

  unsafe fn release_map<A: NativeAllocator>(allocator: &mut A, map: *mut *mut T, map_size: usize, block_bytes: usize) {
    if map.is_null() {
      return;
    }
    let alignment = align_of::<T>().max(16);
    for i in 0..map_size {
      let block = unsafe { *map.add(i) };
      if !block.is_null() {
        unsafe { allocator.deallocate(block.cast(), block_bytes, alignment) };
      }
    }
    let map_bytes = map_size * size_of::<*mut T>();
    unsafe { allocator.deallocate(map.cast(), map_bytes, align_of::<*mut T>()) };
  }

  /// Rebuilds into fully allocated blocks before moving anything.  Therefore
  /// an allocation failure cannot change initialized values or this header.
  unsafe fn rebuild<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    map_size: usize,
    insert: Option<(usize, *const T)>
  ) -> Result<(), DequeError> {
    let block = Self::block_size()?;
    let block_bytes = block
      .checked_mul(size_of::<T>())
      .ok_or(DequeError::ArithmeticOverflow)?;
    let (new_map, _) = unsafe { Self::allocate_map(allocator, map_size, block_bytes) }?;
    let old_len = self.len()?;
    let new_len = old_len + usize::from(insert.is_some());
    if old_len != 0 && !ops.is_movable() {
      unsafe { Self::release_map(allocator, new_map, map_size, block_bytes) };
      return Err(DequeError::UnsupportedOperation("move"));
    }
    if insert.is_some() && !ops.is_copyable() {
      unsafe { Self::release_map(allocator, new_map, map_size, block_bytes) };
      return Err(DequeError::UnsupportedOperation("copy"));
    }
    let new_cap = map_size.checked_mul(block).ok_or(DequeError::ArithmeticOverflow)?;
    let new_off = if new_len == 0 { 0 } else { (new_cap - new_len) / 2 };
    let result = (|| {
      for dst_index in 0..new_len {
        let source_index = match insert {
          Some((at, _)) if dst_index == at => None,
          Some((at, _)) if dst_index > at => Some(dst_index - 1),
          _ => Some(dst_index)
        };
        let dst_actual = (new_off + dst_index) % new_cap;
        let dst = unsafe { *new_map.add((dst_actual / block) & (map_size - 1)) }.add(dst_actual % block);
        if let Some(src_index) = source_index {
          let src = self.index(src_index)?;
          if !ops.is_movable() {
            return Err(DequeError::UnsupportedOperation("move"));
          }
          unsafe { ops.construct_move(src, dst) };
        } else {
          let value = insert.expect("insert marker").1;
          if !ops.is_copyable() {
            return Err(DequeError::UnsupportedOperation("copy"));
          }
          unsafe { ops.construct_copy(value, dst) };
        }
      }
      Ok::<(), DequeError>(())
    })();
    if let Err(error) = result {
      unsafe { Self::release_map(allocator, new_map, map_size, block_bytes) };
      return Err(error);
    }
    let old_map = self.map;
    let old_map_size = usize::try_from(self.map_size).unwrap_or(0);
    if !old_map.is_null() && ops.is_disposable() {
      for index in 0..old_len {
        let source = unsafe { self.index(index)? };
        unsafe { ops.destroy(source) };
      }
    }
    if !old_map.is_null() {
      unsafe { Self::release_map(allocator, old_map, old_map_size, block_bytes) };
    }
    self.map = new_map;
    self.map_size = map_size as u64;
    self.my_off = new_off as u64;
    self.my_size = new_len as u64;
    Ok(())
  }

  unsafe fn ensure_block<A: NativeAllocator>(&mut self, allocator: &mut A, actual: usize) -> Result<(), DequeError> {
    let block = Self::block_size()?;
    let map_size = usize::try_from(self.map_size).map_err(|_| DequeError::ArithmeticOverflow)?;
    let slot = (actual / block) & (map_size - 1);
    if unsafe { *self.map.add(slot) }.is_null() {
      let bytes = block
        .checked_mul(size_of::<T>())
        .ok_or(DequeError::ArithmeticOverflow)?;
      let block_ptr = unsafe { allocator.allocate(bytes, align_of::<T>().max(16)) }.cast::<T>();
      if block_ptr.is_null() {
        return Err(DequeError::AllocationFailed {
          bytes,
          alignment: align_of::<T>().max(16)
        });
      }
      unsafe { self.map.add(slot).write(block_ptr) };
    }
    Ok(())
  }

  pub unsafe fn push_back_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<(), DequeError> {
    if !ops.is_copyable() {
      return Err(DequeError::UnsupportedOperation("copy"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(DequeError::AliasedInput);
    }
    self.reserve(allocator, ops, 1)?;
    let (_, capacity, len) = self.validated()?;
    let actual = (self.my_off as usize + len) % capacity;
    self.ensure_block(allocator, actual)?;
    let dst = self.slot(Self::block_size()?, actual)?;
    unsafe { ops.construct_copy(value, dst) };
    self.my_size += 1;
    Ok(())
  }

  pub unsafe fn push_front_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<(), DequeError> {
    if !ops.is_copyable() {
      return Err(DequeError::UnsupportedOperation("copy"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(DequeError::AliasedInput);
    }
    self.reserve(allocator, ops, 1)?;
    let (_, capacity, _) = self.validated()?;
    let actual = (self.my_off as usize + capacity - 1) % capacity;
    self.ensure_block(allocator, actual)?;
    let dst = self.slot(Self::block_size()?, actual)?;
    unsafe { ops.construct_copy(value, dst) };
    self.my_off = actual as u64;
    self.my_size += 1;
    Ok(())
  }

  pub unsafe fn push_front_move<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: *mut T
  ) -> Result<(), DequeError> {
    if value.is_null() {
      return Err(DequeError::NullPointer);
    }
    if !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    if self.overlaps(value.cast_const(), 1)? {
      return Err(DequeError::AliasedInput);
    }
    self.reserve(allocator, ops, 1)?;
    let (_, capacity, _) = self.validated()?;
    let actual = (self.my_off as usize + capacity - 1) % capacity;
    self.ensure_block(allocator, actual)?;
    let dst = self.slot(Self::block_size()?, actual)?;
    unsafe { ops.construct_move(value, dst) };
    self.my_off = actual as u64;
    self.my_size += 1;
    Ok(())
  }

  pub unsafe fn push_back_move<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: *mut T
  ) -> Result<(), DequeError> {
    if value.is_null() {
      return Err(DequeError::NullPointer);
    }
    if !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    if self.overlaps(value.cast_const(), 1)? {
      return Err(DequeError::AliasedInput);
    }
    self.reserve(allocator, ops, 1)?;
    let (_, capacity, len) = self.validated()?;
    let actual = (self.my_off as usize + len) % capacity;
    self.ensure_block(allocator, actual)?;
    let dst = self.slot(Self::block_size()?, actual)?;
    unsafe { ops.construct_move(value, dst) };
    self.my_size += 1;
    Ok(())
  }

  pub unsafe fn pop_back<O: ElementOps<T>>(&mut self, ops: &O) -> Result<bool, DequeError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    let p = self.index(len - 1)?;
    if ops.is_disposable() {
      unsafe { ops.destroy(p) };
    }
    self.my_size -= 1;
    Ok(true)
  }

  pub unsafe fn pop_back_move<O: ElementOps<T>>(&mut self, ops: &O, destination: *mut T) -> Result<bool, DequeError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    if destination.is_null() || self.overlaps(destination.cast_const(), 1)? {
      return Err(DequeError::AliasedInput);
    }
    if !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    let p = self.index(len - 1)?;
    unsafe { ops.construct_move(p, destination) };
    if ops.is_disposable() {
      unsafe { ops.destroy(p) };
    }
    self.my_size -= 1;
    Ok(true)
  }

  pub unsafe fn pop_front<O: ElementOps<T>>(&mut self, ops: &O) -> Result<bool, DequeError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    let p = self.index(0)?;
    if ops.is_disposable() {
      unsafe { ops.destroy(p) };
    }
    let (_, capacity, _) = self.validated()?;
    self.my_off = ((self.my_off as usize + 1) % capacity) as u64;
    self.my_size -= 1;
    Ok(true)
  }

  pub unsafe fn pop_front_move<O: ElementOps<T>>(&mut self, ops: &O, destination: *mut T) -> Result<bool, DequeError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    if destination.is_null() || self.overlaps(destination.cast_const(), 1)? {
      return Err(DequeError::AliasedInput);
    }
    if !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    let p = self.index(0)?;
    unsafe { ops.construct_move(p, destination) };
    if ops.is_disposable() {
      unsafe { ops.destroy(p) };
    }
    let (_, capacity, _) = self.validated()?;
    self.my_off = ((self.my_off as usize + 1) % capacity) as u64;
    self.my_size -= 1;
    Ok(true)
  }

  pub unsafe fn insert_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    index: usize,
    value: &T
  ) -> Result<(), DequeError> {
    let len = self.len()?;
    if index > len {
      return Err(DequeError::OutOfBounds { index, len });
    }
    if !ops.is_copyable() {
      return Err(DequeError::UnsupportedOperation("copy"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(DequeError::AliasedInput);
    }
    if index == len {
      return unsafe { self.push_back_copy(allocator, ops, value) };
    }
    if !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    let map_size = usize::try_from(self.map_size).unwrap_or(8).max(8);
    unsafe { self.rebuild(allocator, ops, map_size, Some((index, value as *const T))) }
  }

  pub unsafe fn remove<O: ElementOps<T>>(&mut self, ops: &O, index: usize) -> Result<(), DequeError> {
    let len = self.len()?;
    if index >= len {
      return Err(DequeError::OutOfBounds { index, len });
    }
    if index + 1 < len && !ops.is_movable() {
      return Err(DequeError::UnsupportedOperation("move"));
    }
    for current in index..len - 1 {
      let src = self.index(current + 1)?;
      let dst = self.index(current)?;
      if ops.is_disposable() {
        unsafe { ops.destroy(dst) };
      }
      unsafe { ops.construct_move(src, dst) };
    }
    let tail = self.index(len - 1)?;
    if ops.is_disposable() {
      unsafe { ops.destroy(tail) };
    }
    self.my_size -= 1;
    Ok(())
  }

  pub unsafe fn clear<O: ElementOps<T>>(&mut self, ops: &O) -> Result<(), DequeError> {
    let len = self.len()?;
    if ops.is_disposable() {
      for i in 0..len {
        unsafe { ops.destroy(self.index(i)?) }
      }
    }
    self.my_size = 0;
    Ok(())
  }

  pub unsafe fn dispose<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), DequeError> {
    let (block, _, _) = self.validated()?;
    unsafe { self.clear(ops)? };
    if !self.map.is_null() {
      let bytes = block
        .checked_mul(size_of::<T>())
        .ok_or(DequeError::ArithmeticOverflow)?;
      let map_size = usize::try_from(self.map_size).map_err(|_| DequeError::ArithmeticOverflow)?;
      unsafe { Self::release_map(allocator, self.map, map_size, bytes) };
    }
    *self = Self::new();
    Ok(())
  }

  fn overlaps(&self, pointer: *const T, count: usize) -> Result<bool, DequeError> {
    if pointer.is_null() || count == 0 {
      return Ok(false);
    }
    let len = self.len()?;
    for i in 0..len {
      let p = unsafe { self.index(i)? } as usize;
      let q = pointer as usize;
      if p == q {
        return Ok(true);
      }
    }
    Ok(false)
  }
}

pub struct DequeIter<'a, T> {
  owner: *const StdDeque<T>,
  index: usize,
  length: usize,
  marker: PhantomData<&'a T>
}

impl<'a, T> Iterator for DequeIter<'a, T> {
  type Item = &'a T;

  fn next(&mut self) -> Option<Self::Item> {
    if self.index >= self.length {
      return None;
    }
    let index = self.index;
    self.index += 1;
    // SAFETY: the iterator creator guarantees native storage remains live.
    unsafe { (*self.owner).get(index).ok() }
  }
}
