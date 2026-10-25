//! Native mutation algorithms for the pinned `STD` vector family.
//!
//! These operations are intentionally separate from the vector layout.  They
//! require an explicit [`ElementOps`] table and never infer native ownership
//! behavior from Rust `Copy`, `Clone`, or the global allocator.  The vector is
//! a view of game memory; callers must uphold the allocation lifetime and
//! exclusivity obligations described on each `unsafe` function.

use core::cmp::Ordering;

use crate::native::std::{ElementOps, StdVector, VectorError};

/// Native equivalents of the finite `MutateHelper<T, TOwner>` family.
pub struct Mutation;

impl Mutation {
  /// `MutateHelper.DefaultReverse(ref TOwner)`.
  ///
  /// # Safety
  /// `vector` must be an exclusively mutable, initialized native vector and
  /// `ops` must govern every element.  The native allocation must remain live
  /// for the duration of the call.
  pub unsafe fn reverse<T, O: ElementOps<T>>(vector: &mut StdVector<T>, ops: &O) -> Result<(), VectorError> {
    let count = vector.len()?;
    unsafe { Self::reverse_range(vector, ops, 0, count) }
  }

  /// `MutateHelper.DefaultReverse(ref TOwner,long,long)`.
  ///
  /// # Safety
  /// Same as [`Self::reverse`].
  pub unsafe fn reverse_range<T, O: ElementOps<T>>(
    vector: &mut StdVector<T>,
    ops: &O,
    index: usize,
    count: usize
  ) -> Result<(), VectorError> {
    let len = checked_range(vector, index, count)?;
    if count < 2 {
      return Ok(());
    }
    if !ops.is_swappable() {
      return Err(VectorError::UnsupportedOperation("swap"));
    }
    for offset in 0..count / 2 {
      // SAFETY: both indices are initialized and distinct within the checked range.
      unsafe {
        ops.swap(
          vector.first.add(index + offset),
          vector.first.add(index + count - 1 - offset)
        )
      };
    }
    let _ = len;
    Ok(())
  }

  /// Explicit in-place exchange used by reverse, sort, and native callers.
  ///
  /// # Safety
  /// Same vector and element-operation requirements as [`Self::reverse`].
  pub unsafe fn swap<T, O: ElementOps<T>>(
    vector: &mut StdVector<T>,
    ops: &O,
    left: usize,
    right: usize
  ) -> Result<(), VectorError> {
    let len = vector.len()?;
    if left >= len {
      return Err(VectorError::OutOfBounds { index: left, len });
    }
    if right >= len {
      return Err(VectorError::OutOfBounds { index: right, len });
    }
    if left == right {
      return Ok(());
    }
    if !ops.is_swappable() {
      return Err(VectorError::UnsupportedOperation("swap"));
    }
    // SAFETY: both indices are initialized and distinct after validation.
    unsafe { ops.swap(vector.first.add(left), vector.first.add(right)) };
    Ok(())
  }

  /// `MutateHelper.Sort(ref TOwner,long,long,Comparison<T>)` with an explicit
  /// comparator.  The implementation uses the same bounded introspective
  /// strategy family as the source: insertion sort for short ranges and a
  /// heap-sort fallback for the depth limit.
  ///
  /// # Safety
  /// Same as [`Self::reverse`].  The comparator may be called many times and
  /// must not retain references to native elements after returning.
  pub unsafe fn sort_by<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
    vector: &mut StdVector<T>,
    ops: &O,
    index: usize,
    count: usize,
    mut compare: F
  ) -> Result<(), VectorError> {
    checked_range(vector, index, count)?;
    if count < 2 {
      return Ok(());
    }
    if !ops.is_swappable() {
      return Err(VectorError::UnsupportedOperation("swap"));
    }
    let mut depth = (usize::BITS - count.leading_zeros()) * 2;
    let mut partition_size = count;
    let mut offset = index;
    loop {
      if partition_size < 2 {
        return Ok(());
      }
      if partition_size <= 64 {
        unsafe { insertion_sort(vector, ops, offset, partition_size, &mut compare)? };
        return Ok(());
      }
      if depth == 0 {
        unsafe { heap_sort(vector, ops, offset, partition_size, &mut compare)? };
        return Ok(());
      }
      depth -= 1;
      let pivot = unsafe { partition(vector, ops, offset, partition_size, &mut compare)? };
      let right_offset = offset.checked_add(pivot + 1).ok_or(VectorError::ArithmeticOverflow)?;
      let right_length = partition_size - pivot - 1;
      // Recurse on the smaller side conceptually by sorting the right side in
      // this call and continuing with the left side.  The explicit stack is
      // avoided because this function has no allocation failure boundary.
      if right_length < pivot {
        if right_length > 1 {
          unsafe { introsort_small_side(vector, ops, right_offset, right_length, depth, &mut compare)? };
        }
        partition_size = pivot;
      } else {
        if pivot > 1 {
          unsafe { introsort_small_side(vector, ops, offset, pivot, depth, &mut compare)? };
        }
        offset = right_offset;
        partition_size = right_length;
      }
    }
  }

  /// Fill a checked range with a copied native value.
  ///
  /// # Safety
  /// Same as [`Self::reverse`]; `value` must be initialized, remain live for
  /// the operation, and not point into `vector`.
  pub unsafe fn fill<T, O: ElementOps<T>>(
    vector: &mut StdVector<T>,
    ops: &O,
    index: usize,
    count: usize,
    value: &T
  ) -> Result<(), VectorError> {
    unsafe { vector.fill_copy(ops, index, count, value) }
  }

  /// Remove every element satisfying `predicate`, preserving order.
  ///
  /// For movable elements the predicate is invoked once per current element
  /// while removals are performed from the end.  For non-movable elements the
  /// predicate is first evaluated once to prove that all matches form a
  /// suffix; only then is that suffix erased.  This preflight avoids partial
  /// mutation when the source contract cannot move an interior element.
  ///
  /// # Safety
  /// Same as [`Self::reverse`].  The predicate must not retain references to
  /// native elements after returning.
  pub unsafe fn remove_all_by<T, O: ElementOps<T>, F: FnMut(&T) -> bool>(
    vector: &mut StdVector<T>,
    ops: &O,
    mut predicate: F
  ) -> Result<usize, VectorError> {
    let len = vector.len()?;
    if len == 0 {
      return Ok(0);
    }
    if !ops.is_movable() {
      let mut suffix_start = len;
      let mut saw_nonmatch = false;
      for index in (0..len).rev() {
        // SAFETY: index is within the initialized vector range.
        let matches = predicate(unsafe { &*vector.first.add(index) });
        if matches {
          if saw_nonmatch {
            return Err(VectorError::UnsupportedOperation("move"));
          }
          suffix_start = index;
        } else {
          saw_nonmatch = true;
        }
      }
      let count = len - suffix_start;
      if count == 0 {
        return Ok(0);
      }
      unsafe { vector.erase_range(ops, suffix_start, count)? };
      return Ok(count);
    }

    let mut removed = 0usize;
    for index in (0..len).rev() {
      // Lower indices are unaffected by erasing higher indices.
      let matches = predicate(unsafe { &*vector.first.add(index) });
      if matches {
        unsafe { vector.erase_range(ops, index, 1)? };
        removed += 1;
      }
    }
    Ok(removed)
  }

  /// Remove the first element satisfying `predicate`.
  ///
  /// # Safety
  /// Same as [`Self::remove_all_by`].
  pub unsafe fn remove_first_by<T, O: ElementOps<T>, F: FnMut(&T) -> bool>(
    vector: &mut StdVector<T>,
    ops: &O,
    mut predicate: F
  ) -> Result<bool, VectorError> {
    let len = vector.len()?;
    for index in 0..len {
      let matches = predicate(unsafe { &*vector.first.add(index) });
      if !matches {
        continue;
      }
      if index + 1 != len && !ops.is_movable() {
        return Err(VectorError::UnsupportedOperation("move"));
      }
      unsafe { vector.erase_range(ops, index, 1)? };
      return Ok(true);
    }
    Ok(false)
  }
}

fn checked_range<T>(vector: &StdVector<T>, index: usize, count: usize) -> Result<usize, VectorError> {
  let len = vector.len()?;
  let end = index.checked_add(count).ok_or(VectorError::ArithmeticOverflow)?;
  if index > len || end > len {
    return Err(VectorError::InvalidRange);
  }
  Ok(len)
}

unsafe fn introsort_small_side<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  count: usize,
  depth: u32,
  compare: &mut F
) -> Result<(), VectorError> {
  if count < 2 {
    return Ok(());
  }
  if count <= 64 {
    unsafe { insertion_sort(vector, ops, offset, count, compare) }
  } else if depth == 0 {
    unsafe { heap_sort(vector, ops, offset, count, compare) }
  } else {
    let pivot = unsafe { partition(vector, ops, offset, count, compare)? };
    unsafe { introsort_small_side(vector, ops, offset, pivot, depth - 1, compare)? };
    let right = offset.checked_add(pivot + 1).ok_or(VectorError::ArithmeticOverflow)?;
    unsafe { introsort_small_side(vector, ops, right, count - pivot - 1, depth - 1, compare) }
  }
}

unsafe fn insertion_sort<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  count: usize,
  compare: &mut F
) -> Result<(), VectorError> {
  for index in 1..count {
    let mut current = index;
    while current > 0 {
      let left = unsafe { &*vector.first.add(offset + current - 1) };
      let right = unsafe { &*vector.first.add(offset + current) };
      if compare(right, left) != Ordering::Less {
        break;
      }
      unsafe {
        ops.swap(
          vector.first.add(offset + current - 1),
          vector.first.add(offset + current)
        )
      };
      current -= 1;
    }
  }
  Ok(())
}

unsafe fn partition<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  count: usize,
  compare: &mut F
) -> Result<usize, VectorError> {
  let high = count - 1;
  let middle = high / 2;
  swap_if_greater(vector, ops, offset, 0, middle, compare)?;
  swap_if_greater(vector, ops, offset, 0, high, compare)?;
  swap_if_greater(vector, ops, offset, middle, high, compare)?;
  unsafe { ops.swap(vector.first.add(offset + middle), vector.first.add(offset + high - 1)) };
  let pivot_index = high - 1;
  let mut left = 0usize;
  let mut right = pivot_index;
  loop {
    while left < right {
      left += 1;
      let candidate = unsafe { &*vector.first.add(offset + left) };
      let pivot = unsafe { &*vector.first.add(offset + pivot_index) };
      if compare(candidate, pivot) != Ordering::Less {
        break;
      }
    }
    while left < right {
      right -= 1;
      let pivot = unsafe { &*vector.first.add(offset + pivot_index) };
      let candidate = unsafe { &*vector.first.add(offset + right) };
      if compare(pivot, candidate) != Ordering::Less {
        break;
      }
    }
    if left >= right {
      break;
    }
    unsafe { ops.swap(vector.first.add(offset + left), vector.first.add(offset + right)) };
  }
  if left != pivot_index {
    unsafe { ops.swap(vector.first.add(offset + left), vector.first.add(offset + pivot_index)) };
  }
  Ok(left)
}

fn swap_if_greater<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  left: usize,
  right: usize,
  compare: &mut F
) -> Result<(), VectorError> {
  let left_value = unsafe { &*vector.first.add(offset + left) };
  let right_value = unsafe { &*vector.first.add(offset + right) };
  if compare(left_value, right_value) == Ordering::Greater {
    unsafe { ops.swap(vector.first.add(offset + left), vector.first.add(offset + right)) };
  }
  Ok(())
}

unsafe fn heap_sort<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  count: usize,
  compare: &mut F
) -> Result<(), VectorError> {
  for root in (0..count / 2).rev() {
    unsafe { sift_down(vector, ops, offset, root, count, compare)? };
  }
  for end in (1..count).rev() {
    unsafe { ops.swap(vector.first.add(offset), vector.first.add(offset + end)) };
    unsafe { sift_down(vector, ops, offset, 0, end, compare)? };
  }
  Ok(())
}

unsafe fn sift_down<T, O: ElementOps<T>, F: FnMut(&T, &T) -> Ordering>(
  vector: &mut StdVector<T>,
  ops: &O,
  offset: usize,
  mut root: usize,
  count: usize,
  compare: &mut F
) -> Result<(), VectorError> {
  loop {
    let child = root
      .checked_mul(2)
      .and_then(|value| value.checked_add(1))
      .ok_or(VectorError::ArithmeticOverflow)?;
    if child >= count {
      return Ok(());
    }
    let mut selected = child;
    if child + 1 < count {
      let left = unsafe { &*vector.first.add(offset + child) };
      let right = unsafe { &*vector.first.add(offset + child + 1) };
      if compare(left, right) == Ordering::Less {
        selected = child + 1;
      }
    }
    let root_value = unsafe { &*vector.first.add(offset + root) };
    let selected_value = unsafe { &*vector.first.add(offset + selected) };
    if compare(root_value, selected_value) != Ordering::Less {
      return Ok(());
    }
    unsafe { ops.swap(vector.first.add(offset + root), vector.first.add(offset + selected)) };
    root = selected;
  }
}
