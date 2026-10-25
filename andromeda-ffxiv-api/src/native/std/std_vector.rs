//! Native `std::vector` layout and bounded mutation operations.

use core::mem::{align_of, size_of};
use core::ptr;

use super::vector_ops::{ElementOps, NativeAllocator};

/// Errors from checked native vector operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VectorError {
  InvalidLayout,
  NullPointer,
  ArithmeticOverflow,
  AllocationFailed { bytes: usize, alignment: usize },
  OutOfBounds { index: usize, len: usize },
  InvalidRange,
  AliasedInput,
  UnsupportedOperation(&'static str)
}

impl core::fmt::Display for VectorError {
  fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "native StdVector operation failed: {self:?}")
  }
}

/// The physical game layout of `std::vector<T>` on the pinned target.
///
/// The three pointers are deliberately public because generated declarations
/// need field-compatible access.  This type has no allocator field and no
/// destructor: it can safely describe a vector embedded in borrowed game
/// memory.  Mutating or releasing it requires explicitly passing the matching
/// allocator and element operations.
#[repr(C)]
pub struct StdVector<T> {
  pub first: *mut T,
  pub last: *mut T,
  pub end: *mut T
}

impl<T> Copy for StdVector<T> {}

impl<T> Clone for StdVector<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T> Default for StdVector<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> StdVector<T> {
  pub const fn new() -> Self {
    Self {
      first: ptr::null_mut(),
      last: ptr::null_mut(),
      end: ptr::null_mut()
    }
  }

  /// Construct a view from native pointers.  The caller must guarantee that
  /// all three pointers belong to one allocation and that the initialized
  /// range is valid for `T`; subsequent checked methods still validate the
  /// pointer ordering and byte arithmetic.
  pub const unsafe fn from_raw_parts(first: *mut T, last: *mut T, end: *mut T) -> Self {
    Self { first, last, end }
  }

  pub fn len(&self) -> Result<usize, VectorError> {
    Ok(self.layout()?.0)
  }

  pub fn size(&self) -> Result<usize, VectorError> {
    self.len()
  }

  pub fn capacity(&self) -> Result<usize, VectorError> {
    Ok(self.layout()?.1)
  }

  pub fn is_empty(&self) -> Result<bool, VectorError> {
    Ok(self.len()? == 0)
  }

  pub fn as_ptr(&self) -> *const T {
    self.first.cast_const()
  }

  pub fn as_mut_ptr(&mut self) -> *mut T {
    self.first
  }

  /// Borrow initialized native elements as a Rust slice.
  ///
  /// # Safety
  /// The three pointers must describe one live native allocation containing
  /// `len()` initialized, immutable `T` values for the returned lifetime.
  /// Integer layout validation cannot prove allocation provenance, lifetime,
  /// or that native records are safe to expose as Rust references.
  pub unsafe fn as_slice(&self) -> Result<&[T], VectorError> {
    let (len, _) = self.layout()?;
    if len == 0 {
      return Ok(&[]);
    }
    // SAFETY: layout validated the pointer range and element count.
    Ok(unsafe { core::slice::from_raw_parts(self.first, len) })
  }

  /// Borrow initialized native elements mutably as a Rust slice.
  ///
  /// # Safety
  /// The vector must describe a live native allocation and initialized range;
  /// the caller must also uphold Rust's exclusive-reference rules for the
  /// native memory for the returned lifetime.
  pub unsafe fn as_mut_slice(&mut self) -> Result<&mut [T], VectorError> {
    let (len, _) = self.layout()?;
    if len == 0 {
      return Ok(&mut []);
    }
    // SAFETY: layout validated the pointer range and element count.
    Ok(unsafe { core::slice::from_raw_parts_mut(self.first, len) })
  }

  /// Reserve at least `additional` new elements, using the upstream doubling
  /// growth policy.  Existing elements are moved with `ops` into a fresh game
  /// allocation before the old allocation is released.
  /// # Safety
  /// `self` must be a valid vector whose initialized elements satisfy `ops`,
  /// and `allocator` must be the allocator that owns its current storage.
  /// The allocator and callbacks must satisfy their unsafe contracts.
  pub unsafe fn reserve<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    additional: usize
  ) -> Result<(), VectorError> {
    let (len, capacity) = self.layout()?;
    let required = len.checked_add(additional).ok_or(VectorError::ArithmeticOverflow)?;
    if required <= capacity {
      return Ok(());
    }
    let doubled = len.checked_mul(2).ok_or(VectorError::ArithmeticOverflow)?;
    unsafe { self.set_capacity(allocator, ops, required.max(doubled))? };
    Ok(())
  }

  /// # Safety
  /// Same requirements as [`Self::reserve`].
  pub unsafe fn grow<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    additional: usize
  ) -> Result<(), VectorError> {
    unsafe { self.reserve(allocator, ops, additional) }
  }

  /// Change capacity without changing the logical element count.
  ///
  /// # Safety
  /// `self` must describe a live vector allocation, `ops` must match the
  /// initialized element type, and `allocator` must be its matching native
  /// allocator.  Pointer ordering is only an integer sanity check.
  pub unsafe fn set_capacity<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    new_capacity: usize
  ) -> Result<(), VectorError> {
    let (len, old_capacity) = self.layout()?;
    if new_capacity < len {
      return Err(VectorError::InvalidRange);
    }
    if size_of::<T>() == 0 && new_capacity != 0 {
      return Err(VectorError::InvalidLayout);
    }
    if new_capacity == old_capacity {
      return Ok(());
    }
    if len != 0 && !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }

    let bytes = allocation_bytes::<T>(new_capacity)?;
    let alignment = allocation_alignment::<T>();
    let new_first = if new_capacity == 0 {
      ptr::null_mut()
    } else {
      // SAFETY: allocator contract is explicit and receives checked values.
      let raw = unsafe { allocator.allocate(bytes, alignment) };
      if raw.is_null() {
        return Err(VectorError::AllocationFailed { bytes, alignment });
      }
      raw.cast::<T>()
    };

    if len != 0 {
      for index in 0..len {
        // SAFETY: both ranges are allocated; destination slots are uninit and
        // the element operation contract makes each source destructible.
        unsafe {
          ops.construct_move(self.first.add(index), new_first.add(index));
          if ops.is_disposable() {
            ops.destroy(self.first.add(index));
          }
        }
      }
    }

    if !self.first.is_null() {
      // SAFETY: this is the allocation returned by the same allocator.
      unsafe { allocator.deallocate(self.first.cast(), allocation_bytes::<T>(old_capacity)?, alignment) };
    }
    self.first = new_first;
    self.last = if new_first.is_null() {
      ptr::null_mut()
    } else {
      unsafe { new_first.add(len) }
    };
    self.end = if new_first.is_null() {
      ptr::null_mut()
    } else {
      unsafe { new_first.add(new_capacity) }
    };
    Ok(())
  }

  /// # Safety
  /// `self` must contain a valid initialized range matching `ops`.  This
  /// method destroys native elements and writes the logical end pointer.
  pub unsafe fn clear<O: ElementOps<T>>(&mut self, ops: &O) -> Result<(), VectorError> {
    let (len, _) = self.layout()?;
    if ops.is_disposable() {
      for index in 0..len {
        // SAFETY: every index is inside the validated initialized range.
        unsafe { ops.destroy(self.first.add(index)) };
      }
    }
    self.last = self.first;
    Ok(())
  }

  /// Resize using the explicitly supplied default constructor.
  /// # Safety
  /// Same allocation, element, and callback requirements as [`Self::reserve`].
  pub unsafe fn resize_default<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    new_len: usize
  ) -> Result<(), VectorError> {
    let old_len = self.len()?;
    if new_len <= old_len {
      if ops.is_disposable() {
        for index in new_len..old_len {
          unsafe { ops.destroy(self.first.add(index)) };
        }
      }
      self.last = if self.first.is_null() {
        ptr::null_mut()
      } else {
        unsafe { self.first.add(new_len) }
      };
      return Ok(());
    }
    if !ops.has_default() {
      return Err(VectorError::UnsupportedOperation("default construction"));
    }
    unsafe { self.reserve(allocator, ops, new_len - old_len)? };
    for index in old_len..new_len {
      unsafe { ops.construct_default(self.first.add(index)) };
    }
    self.last = unsafe { self.first.add(new_len) };
    Ok(())
  }

  /// Resize by copy-constructing each new element from `value`.
  /// # Safety
  /// Same allocation, element, and callback requirements as [`Self::reserve`];
  /// `value` must point to a live value outside this vector allocation.
  pub unsafe fn resize_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    new_len: usize,
    value: &T
  ) -> Result<(), VectorError> {
    let old_len = self.len()?;
    if new_len <= old_len {
      if ops.is_disposable() {
        for index in new_len..old_len {
          unsafe { ops.destroy(self.first.add(index)) };
        }
      }
      self.last = if self.first.is_null() {
        ptr::null_mut()
      } else {
        unsafe { self.first.add(new_len) }
      };
      return Ok(());
    }
    if !ops.is_copyable() {
      return Err(VectorError::UnsupportedOperation("copy"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.reserve(allocator, ops, new_len - old_len)? };
    for index in old_len..new_len {
      unsafe { ops.construct_copy(value, self.first.add(index)) };
    }
    self.last = unsafe { self.first.add(new_len) };
    Ok(())
  }

  /// Destroy elements and release storage.  This must be called for an owning
  /// native vector; borrowed embedded vectors must not be disposed by Rust.
  /// # Safety
  /// This vector must own its storage through `allocator`; do not call this on
  /// a borrowed vector embedded in a game record.  Its elements must satisfy
  /// `ops` and all callbacks must uphold their unsafe contracts.
  pub unsafe fn dispose<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), VectorError> {
    let (_, capacity) = self.layout()?;
    unsafe { self.clear(ops)? };
    if !self.first.is_null() {
      let bytes = allocation_bytes::<T>(capacity)?;
      // SAFETY: release through the matching native allocator.
      unsafe { allocator.deallocate(self.first.cast(), bytes, allocation_alignment::<T>()) };
    }
    *self = Self::new();
    Ok(())
  }

  /// # Safety
  /// `self` and its allocation must be valid for mutation, `allocator` must
  /// match its storage, and `value` must point to an initialized value outside
  /// the vector allocation and remain live through the operation.
  pub unsafe fn push_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<(), VectorError> {
    if !ops.is_copyable() {
      return Err(VectorError::UnsupportedOperation("copy"));
    }
    self.len()?;
    if self.overlaps(value as *const T, 1)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.reserve(allocator, ops, 1)? };
    // SAFETY: reserve made one uninitialized slot available.
    unsafe { ops.construct_copy(value, self.last) };
    self.last = unsafe { self.last.add(1) };
    Ok(())
  }

  /// # Safety
  /// `self` and `value` must be valid initialized native storage, `value` must
  /// be outside this vector allocation, and `allocator`/`ops` must match the
  /// vector's native contracts.  The source is left in the moved-from state
  /// specified by `ops`.
  pub unsafe fn push_move<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: *mut T
  ) -> Result<(), VectorError> {
    if !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    if value.is_null() {
      return Err(VectorError::NullPointer);
    }
    if self.overlaps(value.cast_const(), 1)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.reserve(allocator, ops, 1)? };
    // SAFETY: caller supplied a valid initialized source and reserve supplied
    // uninitialized destination storage.
    unsafe { ops.construct_move(value, self.last) };
    self.last = unsafe { self.last.add(1) };
    Ok(())
  }

  /// Remove and destroy the last element.
  ///
  /// # Safety
  /// `self` must describe a live initialized native vector matching `ops`.
  pub unsafe fn pop<O: ElementOps<T>>(&mut self, ops: &O) -> Result<bool, VectorError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    let index = len - 1;
    if ops.is_disposable() {
      // SAFETY: index is in the initialized range.
      unsafe { ops.destroy(self.first.add(index)) };
    }
    self.last = unsafe { self.first.add(index) };
    Ok(true)
  }

  /// # Safety
  /// `self` must be a valid initialized vector matching `ops`; `destination`
  /// must be suitably aligned uninitialized storage outside the vector.
  pub unsafe fn pop_move<O: ElementOps<T>>(&mut self, ops: &O, destination: *mut T) -> Result<bool, VectorError> {
    let len = self.len()?;
    if len == 0 {
      return Ok(false);
    }
    if !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    if destination.is_null() {
      return Err(VectorError::NullPointer);
    }
    if self.overlaps(destination.cast_const(), 1)? {
      return Err(VectorError::AliasedInput);
    }
    let index = len - 1;
    // SAFETY: destination is uninitialized caller-owned storage.
    unsafe { ops.construct_move(self.first.add(index), destination) };
    if ops.is_disposable() {
      unsafe { ops.destroy(self.first.add(index)) };
    }
    self.last = unsafe { self.first.add(index) };
    Ok(true)
  }

  /// # Safety
  /// `self` must be valid mutable native storage, `allocator` must match its
  /// allocation, and `value` must be initialized, live, and outside the
  /// vector allocation for the duration of the operation.
  pub unsafe fn insert_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    index: usize,
    value: &T
  ) -> Result<(), VectorError> {
    let len = self.checked_index(index, true)?;
    if !ops.is_copyable() {
      return Err(VectorError::UnsupportedOperation("copy"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.make_hole(allocator, ops, index, 1)? };
    // SAFETY: make_hole created an uninitialized slot at index.
    unsafe { ops.construct_copy(value, self.first.add(index)) };
    self.last = unsafe { self.first.add(len + 1) };
    Ok(())
  }

  /// # Safety
  /// Same requirements as [`Self::insert_copy`], with `value` supplied as a
  /// valid initialized movable source outside the vector allocation.
  pub unsafe fn insert_move<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    index: usize,
    value: *mut T
  ) -> Result<(), VectorError> {
    let len = self.checked_index(index, true)?;
    if !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    if value.is_null() {
      return Err(VectorError::NullPointer);
    }
    if self.overlaps(value.cast_const(), 1)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.make_hole(allocator, ops, index, 1)? };
    unsafe { ops.construct_move(value, self.first.add(index)) };
    self.last = unsafe { self.first.add(len + 1) };
    Ok(())
  }

  /// # Safety
  /// `self` must be a valid initialized native vector matching `ops`.
  pub unsafe fn erase<O: ElementOps<T>>(&mut self, ops: &O, index: usize) -> Result<(), VectorError> {
    unsafe { self.erase_range(ops, index, 1) }
  }

  /// # Safety
  /// `self` must be a valid initialized native vector matching `ops`.
  pub unsafe fn erase_range<O: ElementOps<T>>(
    &mut self,
    ops: &O,
    index: usize,
    count: usize
  ) -> Result<(), VectorError> {
    let len = self.checked_range(index, count)?;
    if count == 0 {
      return Ok(());
    }
    let new_len = len - count;
    if new_len != index && !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    unsafe { self.shift_left(ops, index, count, len)? };
    self.last = unsafe { self.first.add(new_len) };
    Ok(())
  }

  /// Insert a copied range after validating all capabilities and aliasing
  /// before the vector is changed.  This is the native equivalent of the
  /// `InsertSpanCopy` family; the source is a Rust view only and is never
  /// inferred from a native allocation.
  ///
  /// # Safety
  /// `self` must be a valid mutable native vector matching `ops`, and `values`
  /// must remain initialized and live for the duration of the operation.
  pub unsafe fn insert_range_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    index: usize,
    values: &[T]
  ) -> Result<(), VectorError> {
    let len = self.checked_index(index, true)?;
    if values.is_empty() {
      return Ok(());
    }
    if !ops.is_copyable() {
      return Err(VectorError::UnsupportedOperation("copy"));
    }
    if index != len && !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    if self.overlaps(values.as_ptr(), values.len())? {
      return Err(VectorError::AliasedInput);
    }
    let new_len = len.checked_add(values.len()).ok_or(VectorError::ArithmeticOverflow)?;
    unsafe { self.make_hole(allocator, ops, index, values.len())? };
    for (offset, value) in values.iter().enumerate() {
      // SAFETY: make_hole created initialized-free slots at the insertion range.
      unsafe { ops.construct_copy(value, self.first.add(index + offset)) };
    }
    self.last = unsafe { self.first.add(new_len) };
    Ok(())
  }

  /// Replace every value in a checked range with an explicit native copy.
  ///
  /// # Safety
  /// `self` must be valid mutable native storage matching `ops`; `value` must
  /// be initialized, outside the vector allocation, and live for the call.
  pub unsafe fn fill_copy<O: ElementOps<T>>(
    &mut self,
    ops: &O,
    index: usize,
    count: usize,
    value: &T
  ) -> Result<(), VectorError> {
    self.checked_range(index, count)?;
    if count == 0 {
      return Ok(());
    }
    if !ops.is_copy_assignable() {
      return Err(VectorError::UnsupportedOperation("copy assignment"));
    }
    if self.overlaps(value as *const T, 1)? {
      return Err(VectorError::AliasedInput);
    }
    for current in index..index + count {
      // SAFETY: every slot is initialized and the explicit assignment callback
      // owns replacement/destruction semantics.
      unsafe { ops.assign_copy(value, self.first.add(current)) };
    }
    Ok(())
  }

  /// Copy `source` into this vector after clearing the current contents.
  /// Source ranges overlapping this vector are rejected rather than relying
  /// on invalidated references during a possible allocation.
  /// # Safety
  /// Both vectors must describe live initialized native storage.  `allocator`
  /// must own `self`'s allocation, and the source must not overlap `self`.
  pub unsafe fn copy_from<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    source: &StdVector<T>
  ) -> Result<(), VectorError> {
    let source_len = source.len()?;
    if !ops.is_copyable() {
      return Err(VectorError::UnsupportedOperation("copy"));
    }
    if source_len != 0 && self.overlaps(source.first.cast_const(), source_len)? {
      return Err(VectorError::AliasedInput);
    }
    unsafe { self.reserve(allocator, ops, source_len)? };
    // Reserve before destroying the current range so allocation failure leaves
    // the existing vector initialized and observable.
    unsafe { self.clear(ops)? };
    for index in 0..source_len {
      // SAFETY: source is validated initialized storage and destination is an
      // available uninitialized slot.
      unsafe { ops.construct_copy(source.first.add(index), self.first.add(index)) };
    }
    self.last = unsafe { self.first.add(source_len) };
    Ok(())
  }

  unsafe fn make_hole<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    index: usize,
    count: usize
  ) -> Result<(), VectorError> {
    let len = self.checked_index(index, true)?;
    if len != index && !ops.is_movable() {
      return Err(VectorError::UnsupportedOperation("move"));
    }
    if count == 0 || len == index {
      unsafe { self.reserve(allocator, ops, count)? };
      return Ok(());
    }
    unsafe { self.reserve(allocator, ops, count)? };
    unsafe { self.shift_right(ops, index, count, len)? };
    Ok(())
  }

  unsafe fn shift_right<O: ElementOps<T>>(
    &mut self,
    ops: &O,
    index: usize,
    count: usize,
    old_len: usize
  ) -> Result<(), VectorError> {
    for source_index in (index..old_len).rev() {
      let destination_index = source_index.checked_add(count).ok_or(VectorError::ArithmeticOverflow)?;
      if destination_index < old_len && ops.is_disposable() {
        // SAFETY: destination is an occupied slot which will be replaced.
        unsafe { ops.destroy(self.first.add(destination_index)) };
      }
      // SAFETY: reverse traversal keeps the source alive until read; the
      // element contract leaves it valid for destruction.
      unsafe { ops.construct_move(self.first.add(source_index), self.first.add(destination_index)) };
    }
    if ops.is_disposable() {
      // Every slot in the hole was a source of a move and is now moved-from.
      for hole in index..index + count {
        unsafe { ops.destroy(self.first.add(hole)) };
      }
    }
    Ok(())
  }

  unsafe fn shift_left<O: ElementOps<T>>(
    &mut self,
    ops: &O,
    index: usize,
    count: usize,
    old_len: usize
  ) -> Result<(), VectorError> {
    let new_len = old_len - count;
    for source_index in index + count..old_len {
      let destination_index = source_index - count;
      if ops.is_disposable() {
        // SAFETY: destination is occupied, including a moved-from slot.
        unsafe { ops.destroy(self.first.add(destination_index)) };
      }
      unsafe { ops.construct_move(self.first.add(source_index), self.first.add(destination_index)) };
    }
    if ops.is_disposable() {
      for tail in new_len..old_len {
        unsafe { ops.destroy(self.first.add(tail)) };
      }
    }
    Ok(())
  }

  fn checked_index(&self, index: usize, allow_end: bool) -> Result<usize, VectorError> {
    let len = self.len()?;
    if index > len || (!allow_end && index == len) {
      return Err(VectorError::OutOfBounds { index, len });
    }
    Ok(len)
  }

  fn checked_range(&self, index: usize, count: usize) -> Result<usize, VectorError> {
    let len = self.len()?;
    let end = index.checked_add(count).ok_or(VectorError::ArithmeticOverflow)?;
    if index > len || end > len {
      return Err(VectorError::InvalidRange);
    }
    Ok(len)
  }

  fn overlaps(&self, pointer: *const T, count: usize) -> Result<bool, VectorError> {
    if pointer.is_null() || count == 0 || self.first.is_null() {
      return Ok(false);
    }
    let (_, capacity) = self.layout()?;
    let size = size_of::<T>();
    let source_bytes = count.checked_mul(size).ok_or(VectorError::ArithmeticOverflow)?;
    let source_start = pointer as usize;
    let source_end = source_start
      .checked_add(source_bytes)
      .ok_or(VectorError::ArithmeticOverflow)?;
    let storage_start = self.first as usize;
    let storage_end = storage_start
      .checked_add(allocation_bytes::<T>(capacity)?)
      .ok_or(VectorError::ArithmeticOverflow)?;
    Ok(source_start < storage_end && storage_start < source_end)
  }

  fn layout(&self) -> Result<(usize, usize), VectorError> {
    if self.first.is_null() {
      return if self.last.is_null() && self.end.is_null() {
        Ok((0, 0))
      } else {
        Err(VectorError::InvalidLayout)
      };
    }
    if self.last.is_null() || self.end.is_null() || size_of::<T>() == 0 {
      return Err(VectorError::InvalidLayout);
    }
    let first = self.first as usize;
    let last = self.last as usize;
    let end = self.end as usize;
    let size = size_of::<T>();
    let alignment = align_of::<T>();
    if first % alignment != 0 || last % alignment != 0 || end % alignment != 0 {
      return Err(VectorError::InvalidLayout);
    }
    let len_bytes = last.checked_sub(first).ok_or(VectorError::InvalidLayout)?;
    let capacity_bytes = end.checked_sub(first).ok_or(VectorError::InvalidLayout)?;
    if len_bytes > isize::MAX as usize ||
      capacity_bytes > isize::MAX as usize ||
      len_bytes % size != 0 ||
      capacity_bytes % size != 0 ||
      len_bytes > capacity_bytes
    {
      return Err(VectorError::InvalidLayout);
    }
    Ok((len_bytes / size, capacity_bytes / size))
  }
}

fn allocation_bytes<T>(capacity: usize) -> Result<usize, VectorError> {
  if size_of::<T>() == 0 && capacity != 0 {
    return Err(VectorError::InvalidLayout);
  }
  let bytes = capacity
    .checked_mul(size_of::<T>())
    .ok_or(VectorError::ArithmeticOverflow)?;
  if bytes > isize::MAX as usize {
    return Err(VectorError::ArithmeticOverflow);
  }
  Ok(bytes)
}

fn allocation_alignment<T>() -> usize {
  // The pinned implementation requests 16-byte game allocations.  Increase
  // that only when Rust's element alignment requires it.
  align_of::<T>().max(16)
}
