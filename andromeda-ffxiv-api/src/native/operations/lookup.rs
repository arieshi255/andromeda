//! Safe Rust equivalents for the pinned `STD.Helper.LookupHelper` search/copy family.
//!
//! The upstream owner is an unmanaged native container. This module deliberately accepts a
//! read-only view instead of a game address. `RandomElementReadable` is the narrow abstraction
//! needed by non-contiguous containers; its implementation must return references owned by the
//! caller, never references manufactured from native memory. Mutating `IStdRandomMutable` and
//! `IStdRandomElementModifiable` operations remain out of this bounded lane because Rust `Clone`
//! is not evidence that a native allocation can be copied or mutated safely.

use core::{cmp::Ordering, ops::Range};

/// A checked range failure. All public range-taking operations return this instead of panicking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeError {
  IndexOutOfBounds { index: u64, length: u64 },
  CountOutOfBounds { index: u64, count: u64, length: u64 },
  ReverseStartOutOfBounds { start: Option<u64>, length: u64 },
  LengthOverflow,
  ElementUnavailable { index: u64 },
  AllocationFailed { count: u64 }
}

/// A binary search result that keeps the insertion point meaningful without bitwise complement
/// arithmetic. `InsertAt` is the position at which the value could be inserted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinarySearchResult {
  Found(u64),
  InsertAt(u64)
}

/// Read-only random access required by the LookupHelper family.
///
/// A slice implements this directly. A native container adapter may implement it for a copied,
/// validated view, including a non-contiguous view, but must not turn a game address into a Rust
/// reference.
pub trait RandomElementReadable<T> {
  fn long_count(&self) -> u64;
  fn get(&self, index: u64) -> Option<&T>;
}

impl<T> RandomElementReadable<T> for [T] {
  fn long_count(&self) -> u64 {
    self.len() as u64
  }

  fn get(&self, index: u64) -> Option<&T> {
    usize::try_from(index).ok().and_then(|index| self.get(index))
  }
}

/// A safe read-only view over copied, possibly non-contiguous slices.
pub struct SegmentedReadable<'a, T> {
  segments: &'a [&'a [T]],
  length: u64
}

impl<'a, T> SegmentedReadable<'a, T> {
  pub fn new(segments: &'a [&'a [T]]) -> Result<Self, RangeError> {
    let mut length = 0u64;
    for segment in segments {
      length = length
        .checked_add(segment.len() as u64)
        .ok_or(RangeError::LengthOverflow)?;
    }
    Ok(Self { segments, length })
  }
}

impl<T> RandomElementReadable<T> for SegmentedReadable<'_, T> {
  fn long_count(&self) -> u64 {
    self.length
  }

  fn get(&self, mut index: u64) -> Option<&T> {
    for segment in self.segments {
      let segment_length = segment.len() as u64;
      if index < segment_length {
        return segment.get(usize::try_from(index).ok()?);
      }
      index = index.checked_sub(segment_length)?;
    }
    None
  }
}

/// Bounded equivalent of `FFXIVClientStructs.STD.Helper.LookupHelper<T, TOwner>`.
pub struct LookupHelper;

impl LookupHelper {
  /// `BinarySearch(ref readonly TOwner,long,long,T,IComparer<T>?)`.
  ///
  /// The Rust mapping requires an explicit comparator; the CLR null-comparer/default comparer is
  /// intentionally not inferred. The upstream bitwise-complement insertion result is `InsertAt`.
  pub fn binary_search<T, R, F>(
    owner: &R,
    index: u64,
    length: u64,
    value: &T,
    mut compare: F
  ) -> Result<BinarySearchResult, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> Ordering
  {
    let range = checked_range(owner.long_count(), index, length)?;
    let mut low = range.start as u64;
    let mut high = range.end as u64;
    while low < high {
      let middle = low + (high - low) / 2;
      let element = owner
        .get(middle)
        .ok_or(RangeError::ElementUnavailable { index: middle })?;
      match compare(element, value) {
        Ordering::Equal => return Ok(BinarySearchResult::Found(middle)),
        Ordering::Less => low = middle + 1,
        Ordering::Greater => high = middle
      }
    }
    Ok(BinarySearchResult::InsertAt(low))
  }

  /// `DefaultToArray(ref readonly TOwner)`; owned output requires explicit `Clone`.
  pub fn default_to_array<T: Clone, R: RandomElementReadable<T> + ?Sized>(owner: &R) -> Result<Vec<T>, RangeError> {
    Self::default_to_array_range(owner, 0, owner.long_count())
  }

  /// `DefaultToArray(ref readonly TOwner,long)`.
  pub fn default_to_array_from<T: Clone, R: RandomElementReadable<T> + ?Sized>(
    owner: &R,
    index: u64
  ) -> Result<Vec<T>, RangeError> {
    let count = owner
      .long_count()
      .checked_sub(index)
      .ok_or(RangeError::IndexOutOfBounds {
        index,
        length: owner.long_count()
      })?;
    Self::default_to_array_range(owner, index, count)
  }

  /// `DefaultToArray(ref readonly TOwner,long,long)`.
  pub fn default_to_array_range<T: Clone, R: RandomElementReadable<T> + ?Sized>(
    owner: &R,
    index: u64,
    count: u64
  ) -> Result<Vec<T>, RangeError> {
    let range = checked_range(owner.long_count(), index, count)?;
    let capacity = usize::try_from(count).map_err(|_| RangeError::LengthOverflow)?;
    let mut output = Vec::new();
    output
      .try_reserve(capacity)
      .map_err(|_| RangeError::AllocationFailed { count })?;
    for current in range.start as u64..range.end as u64 {
      output.push(
        owner
          .get(current)
          .ok_or(RangeError::ElementUnavailable { index: current })?
          .clone()
      );
    }
    Ok(output)
  }

  /// `DefaultLongFindIndex(ref readonly TOwner,Predicate<T>)`.
  pub fn default_long_find_index<T, R, F>(owner: &R, predicate: F) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    Self::default_long_find_index_range(owner, 0, owner.long_count(), predicate)
  }

  /// `DefaultLongFindIndex(ref readonly TOwner,long,Predicate<T>)`.
  pub fn default_long_find_index_from<T, R, F>(
    owner: &R,
    start_index: u64,
    predicate: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    let count = owner
      .long_count()
      .checked_sub(start_index)
      .ok_or(RangeError::IndexOutOfBounds {
        index: start_index,
        length: owner.long_count()
      })?;
    Self::default_long_find_index_range(owner, start_index, count, predicate)
  }

  /// `DefaultLongFindIndex(ref readonly TOwner,long,long,Predicate<T>)`.
  pub fn default_long_find_index_range<T, R, F>(
    owner: &R,
    start_index: u64,
    count: u64,
    mut predicate: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    let range = checked_range(owner.long_count(), start_index, count)?;
    for index in range.start as u64..range.end as u64 {
      if predicate(owner.get(index).ok_or(RangeError::ElementUnavailable { index })?) {
        return Ok(Some(index));
      }
    }
    Ok(None)
  }

  /// `DefaultLongFindLastIndex(ref readonly TOwner,Predicate<T>)`.
  pub fn default_long_find_last_index<T, R, F>(owner: &R, predicate: F) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    let start = owner.long_count().checked_sub(1);
    Self::default_long_find_last_index_range(owner, start, owner.long_count(), predicate)
  }

  /// `DefaultLongFindLastIndex(ref readonly TOwner,long,Predicate<T>)`; `None` represents CLR `-1`.
  pub fn default_long_find_last_index_from<T, R, F>(
    owner: &R,
    start_index: Option<u64>,
    predicate: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    let count = start_index
      .map(|index| index.checked_add(1).ok_or(RangeError::LengthOverflow))
      .transpose()?
      .unwrap_or(0);
    Self::default_long_find_last_index_range(owner, start_index, count, predicate)
  }

  /// `DefaultLongFindLastIndex(ref readonly TOwner,long,long,Predicate<T>)`.
  pub fn default_long_find_last_index_range<T, R, F>(
    owner: &R,
    start_index: Option<u64>,
    count: u64,
    mut predicate: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T) -> bool
  {
    let range = checked_reverse_range(owner.long_count(), start_index, count)?;
    for index in (range.start as u64..range.end as u64).rev() {
      if predicate(owner.get(index).ok_or(RangeError::ElementUnavailable { index })?) {
        return Ok(Some(index));
      }
    }
    Ok(None)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,in T,long,long)` with an explicit equality callback.
  pub fn default_long_index_of<T, R, F>(owner: &R, item: &T, equality: F) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    Self::default_long_index_of_range(owner, item, 0, owner.long_count(), equality)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,in T,long)`.
  pub fn default_long_index_of_from<T, R, F>(
    owner: &R,
    item: &T,
    index: u64,
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let count = owner
      .long_count()
      .checked_sub(index)
      .ok_or(RangeError::IndexOutOfBounds {
        index,
        length: owner.long_count()
      })?;
    Self::default_long_index_of_range(owner, item, index, count, equality)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,in T,long,long)`.
  pub fn default_long_index_of_range<T, R, F>(
    owner: &R,
    item: &T,
    index: u64,
    count: u64,
    mut equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let range = checked_range(owner.long_count(), index, count)?;
    for current in range.start as u64..range.end as u64 {
      if equality(
        owner
          .get(current)
          .ok_or(RangeError::ElementUnavailable { index: current })?,
        item
      ) {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long,long)` and its pointer overload.
  pub fn default_long_index_of_subsequence<T, R, F>(
    owner: &R,
    subsequence: &[T],
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    Self::default_long_index_of_subsequence_range(owner, subsequence, 0, owner.long_count(), equality)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long)`.
  pub fn default_long_index_of_subsequence_from<T, R, F>(
    owner: &R,
    subsequence: &[T],
    index: u64,
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let count = owner
      .long_count()
      .checked_sub(index)
      .ok_or(RangeError::IndexOutOfBounds {
        index,
        length: owner.long_count()
      })?;
    Self::default_long_index_of_subsequence_range(owner, subsequence, index, count, equality)
  }

  /// `DefaultLongIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long,long)`.
  pub fn default_long_index_of_subsequence_range<T, R, F>(
    owner: &R,
    subsequence: &[T],
    index: u64,
    count: u64,
    mut equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let range = checked_range(owner.long_count(), index, count)?;
    if subsequence.is_empty() {
      return Ok(Some(index));
    }
    if count < subsequence.len() as u64 {
      return Ok(None);
    }
    let last_start = range.end as u64 - subsequence.len() as u64;
    for candidate in range.start as u64..=last_start {
      if matches_at(owner, candidate, subsequence, &mut equality)? {
        return Ok(Some(candidate));
      }
    }
    Ok(None)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,in T,long,long)`.
  pub fn default_long_last_index_of<T, R, F>(owner: &R, item: &T, equality: F) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let start = owner.long_count().checked_sub(1);
    Self::default_long_last_index_of_range(owner, item, start, owner.long_count(), equality)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,in T,long)`; `None` represents CLR `-1`.
  pub fn default_long_last_index_of_from<T, R, F>(
    owner: &R,
    item: &T,
    index: Option<u64>,
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let count = index
      .map(|index| index.checked_add(1).ok_or(RangeError::LengthOverflow))
      .transpose()?
      .unwrap_or(0);
    Self::default_long_last_index_of_range(owner, item, index, count, equality)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,in T,long,long)`.
  pub fn default_long_last_index_of_range<T, R, F>(
    owner: &R,
    item: &T,
    index: Option<u64>,
    count: u64,
    mut equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let range = checked_reverse_range(owner.long_count(), index, count)?;
    for current in (range.start as u64..range.end as u64).rev() {
      if equality(
        owner
          .get(current)
          .ok_or(RangeError::ElementUnavailable { index: current })?,
        item
      ) {
        return Ok(Some(current));
      }
    }
    Ok(None)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long,long)` and pointer overload.
  pub fn default_long_last_index_of_subsequence<T, R, F>(
    owner: &R,
    subsequence: &[T],
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let start = owner.long_count().checked_sub(1);
    Self::default_long_last_index_of_subsequence_range(owner, subsequence, start, owner.long_count(), equality)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long)`.
  pub fn default_long_last_index_of_subsequence_from<T, R, F>(
    owner: &R,
    subsequence: &[T],
    index: Option<u64>,
    equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let count = index
      .map(|index| index.checked_add(1).ok_or(RangeError::LengthOverflow))
      .transpose()?
      .unwrap_or(0);
    Self::default_long_last_index_of_subsequence_range(owner, subsequence, index, count, equality)
  }

  /// `DefaultLongLastIndexOf(ref readonly TOwner,ReadOnlySpan<T>,long,long)`.
  pub fn default_long_last_index_of_subsequence_range<T, R, F>(
    owner: &R,
    subsequence: &[T],
    index: Option<u64>,
    count: u64,
    mut equality: F
  ) -> Result<Option<u64>, RangeError>
  where
    R: RandomElementReadable<T> + ?Sized,
    F: FnMut(&T, &T) -> bool
  {
    let range = checked_reverse_range(owner.long_count(), index, count)?;
    if subsequence.is_empty() {
      return Ok(index);
    }
    if count < subsequence.len() as u64 {
      return Ok(None);
    }
    let first = range.start as u64;
    let last = range.end as u64 - subsequence.len() as u64;
    for candidate in (first..=last).rev() {
      if matches_at(owner, candidate, subsequence, &mut equality)? {
        return Ok(Some(candidate));
      }
    }
    Ok(None)
  }
}

fn checked_range(length: u64, index: u64, count: u64) -> Result<Range<usize>, RangeError> {
  if index > length {
    return Err(RangeError::IndexOutOfBounds { index, length });
  }
  if count > length - index {
    return Err(RangeError::CountOutOfBounds { index, count, length });
  }
  let end = index.checked_add(count).ok_or(RangeError::LengthOverflow)?;
  Ok(
    usize::try_from(index).map_err(|_| RangeError::LengthOverflow)?..
      usize::try_from(end).map_err(|_| RangeError::LengthOverflow)?
  )
}

fn checked_reverse_range(length: u64, start: Option<u64>, count: u64) -> Result<Range<usize>, RangeError> {
  let Some(start) = start else {
    if count == 0 {
      return Ok(0..0);
    }
    return Err(RangeError::ReverseStartOutOfBounds { start, length });
  };
  if start >= length {
    return Err(RangeError::ReverseStartOutOfBounds {
      start: Some(start),
      length
    });
  }
  let width = start.checked_add(1).ok_or(RangeError::LengthOverflow)?;
  if count > width {
    return Err(RangeError::CountOutOfBounds {
      index: start,
      count,
      length
    });
  }
  let begin = width - count;
  Ok(
    usize::try_from(begin).map_err(|_| RangeError::LengthOverflow)?..
      usize::try_from(width).map_err(|_| RangeError::LengthOverflow)?
  )
}

fn matches_at<T, R, F>(owner: &R, start: u64, subsequence: &[T], equality: &mut F) -> Result<bool, RangeError>
where
  R: RandomElementReadable<T> + ?Sized,
  F: FnMut(&T, &T) -> bool
{
  for (offset, expected) in subsequence.iter().enumerate() {
    let index = start.checked_add(offset as u64).ok_or(RangeError::LengthOverflow)?;
    let actual = owner.get(index).ok_or(RangeError::ElementUnavailable { index })?;
    if !equality(actual, expected) {
      return Ok(false);
    }
  }
  Ok(true)
}
