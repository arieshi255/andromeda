//! Operations for the pinned `STD.Helper.HashTable` representation.
//!
//! This is deliberately a native container view, not a Rust collection.  The
//! header has the eight fields present in `HashTable.cs`; the zero-sized marker
//! at the end exists only to keep the Rust generic parameters type checked and
//! is not a native field.  In particular, this module never uses
//! `std::collections::HashMap` to model the native object.

use core::marker::PhantomData;
use core::mem::{align_of, offset_of, size_of};
use core::ptr;

use crate::native::operations::hashing::StaticHasher;
use crate::native::operations::key_policy::StaticKeyExtractor;
use crate::native::std::{ElementOps, NativeAllocator};

/// Equality used by `StdOps<TKey>.ContentEquals`.
///
/// It is explicit because native content equality is not necessarily Rust
/// `PartialEq`.  An implementation must not unwind and may only inspect a
/// live key representation.
pub unsafe trait KeyEquivalence<K> {
  fn equals(&self, left: &K, right: &K) -> bool;
}

/// An adapter for a reviewed, non-unwinding equality callback.
pub struct ClosureKeyEquivalence<F>(pub F);

unsafe impl<K, F> KeyEquivalence<K> for ClosureKeyEquivalence<F>
where
  F: Fn(&K, &K) -> bool
{
  fn equals(&self, left: &K, right: &K) -> bool {
    (self.0)(left, right)
  }
}

/// A field descriptor used to prove a concrete native generic instantiation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeFieldDescriptor {
  pub offset: usize,
  pub size: usize,
  pub alignment: usize
}

/// Layout evidence for a concrete `HashTable<T, ...>` node and its value.
///
/// C#'s default packing is eight for the pinned Win64 target.  The witness
/// rejects zero-sized values and values whose alignment would change the
/// source node formula.  A generated pair descriptor should supply its exact
/// `Item1`/key field descriptor separately; this type never guesses it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeHashNodeWitness {
  pub node: NativeFieldDescriptor,
  pub value: NativeFieldDescriptor,
  pub key: Option<NativeFieldDescriptor>
}

impl NativeHashNodeWitness {
  /// Verify the source formula `Node = [next, prev, value]` under Pack=8.
  pub fn verify<T>() -> Result<Self, HashTableError> {
    let value_size = size_of::<T>();
    let value_alignment = align_of::<T>();
    let node_alignment = align_of::<HashNode<T>>();
    let expected_size = round_up(16, value_size, 8)?;
    if value_size == 0 || value_alignment == 0 || value_alignment > 8 {
      return Err(HashTableError::InvalidLayout);
    }
    if offset_of!(HashNode<T>, value) != 16 || node_alignment != 8 || size_of::<HashNode<T>>() != expected_size {
      return Err(HashTableError::InvalidLayout);
    }
    Ok(Self {
      node: NativeFieldDescriptor {
        offset: 0,
        size: size_of::<HashNode<T>>(),
        alignment: node_alignment
      },
      value: NativeFieldDescriptor {
        offset: 16,
        size: value_size,
        alignment: value_alignment
      },
      key: None
    })
  }

  /// Attach an exact source key-field descriptor.  No descriptor for a ZST is
  /// accepted, since it cannot describe an addressable native key field.
  pub fn with_key(self, key: NativeFieldDescriptor) -> Result<Self, HashTableError> {
    if key.size == 0 || key.alignment == 0 {
      return Err(HashTableError::InvalidLayout);
    }
    Ok(Self { key: Some(key), ..self })
  }
}

/// Calculate a Pack=8 field offset without relying on host C layout.
pub const fn pack8_offset(previous_end: usize, field_alignment: usize) -> Option<usize> {
  if field_alignment == 0 || field_alignment > 8 || !field_alignment.is_power_of_two() {
    return None;
  }
  let remainder = previous_end % field_alignment;
  if remainder == 0 {
    Some(previous_end)
  } else {
    previous_end.checked_add(field_alignment - remainder)
  }
}

const fn round_up(base: usize, size: usize, alignment: usize) -> Result<usize, HashTableError> {
  let end = match base.checked_add(size) {
    Some(value) => value,
    None => return Err(HashTableError::ArithmeticOverflow)
  };
  let offset = match pack8_offset(end, alignment) {
    Some(value) => value,
    None => return Err(HashTableError::InvalidLayout)
  };
  Ok(offset)
}

/// The physical list node.  Its value starts at offset 0x10 in the pinned
/// source.  The sentinel owns no initialized `value` and is never dropped by
/// Rust.
#[repr(C, align(8))]
pub struct HashNode<T> {
  pub next: *mut HashNode<T>,
  pub prev: *mut HashNode<T>,
  pub value: T
}

/// Canonical header for `HashTable<T, TKey, TKeyExtractor, THasher>`.
///
/// `vec` contains two pointers per bucket: the inclusive first and last node.
/// Empty buckets contain the sentinel in both slots.  The object is borrowed
/// by default and has no `Drop`; ownership transitions are explicit through
/// [`HashTable::dispose`], [`HashTable::copy_from`], and
/// [`HashTable::move_from`].
#[repr(C, align(8))]
pub struct HashTable<T, K, E, H> {
  pub max_load_factor: f32,
  pub head: *mut HashNode<T>,
  pub count: u64,
  pub vec: *mut *mut HashNode<T>,
  pub vec_last: *mut *mut HashNode<T>,
  pub vec_end: *mut *mut HashNode<T>,
  pub mask: u64,
  pub max_index: u64,
  marker: PhantomData<fn() -> (T, K, E, H)>
}

impl<T, K, E, H> Copy for HashTable<T, K, E, H> {}

impl<T, K, E, H> Clone for HashTable<T, K, E, H> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T, K, E, H> Default for HashTable<T, K, E, H> {
  fn default() -> Self {
    Self::new(1.0)
  }
}

impl<T, K, E, H> HashTable<T, K, E, H> {
  pub const HEADER_SIZE: usize = 64;
  pub const NODE_ALIGNMENT: usize = 16;

  pub const fn new(max_load_factor: f32) -> Self {
    Self {
      max_load_factor,
      head: ptr::null_mut(),
      count: 0,
      vec: ptr::null_mut(),
      vec_last: ptr::null_mut(),
      vec_end: ptr::null_mut(),
      mask: 0,
      max_index: 0,
      marker: PhantomData
    }
  }

  pub fn layout_witness() -> Result<NativeHashNodeWitness, HashTableError> {
    if size_of::<Self>() != Self::HEADER_SIZE || align_of::<Self>() != 8 {
      return Err(HashTableError::InvalidLayout);
    }
    NativeHashNodeWitness::verify::<T>()
  }

  pub fn bucket_count(&self) -> Result<usize, HashTableError> {
    self.validate_header()?;
    usize::try_from(self.max_index).map_err(|_| HashTableError::ArithmeticOverflow)
  }

  pub fn len(&self) -> Result<usize, HashTableError> {
    self.validate_header()?;
    usize::try_from(self.count).map_err(|_| HashTableError::ArithmeticOverflow)
  }

  pub fn is_empty(&self) -> Result<bool, HashTableError> {
    Ok(self.len()? == 0)
  }

  pub fn load_factor(&self) -> Result<f32, HashTableError> {
    let buckets = self.bucket_count()?;
    if buckets == 0 {
      Ok(0.0)
    } else {
      Ok(self.count as f32 / buckets as f32)
    }
  }

  /// Read-only header validation.  It is intentionally conservative: a
  /// malformed borrowed header is rejected before any raw link is followed.
  pub fn validate_header(&self) -> Result<(), HashTableError> {
    if !self.max_load_factor.is_finite() || self.max_load_factor <= 0.0 {
      return Err(HashTableError::InvalidLayout);
    }
    Self::layout_witness()?;
    if self.max_index == 0 {
      if self.mask != 0 ||
        self.count != 0 ||
        !self.head.is_null() ||
        !self.vec.is_null() ||
        !self.vec_last.is_null() ||
        !self.vec_end.is_null()
      {
        return Err(HashTableError::InvalidLayout);
      }
      return Ok(());
    }
    if !self.max_index.is_power_of_two() || self.mask != self.max_index - 1 || self.head.is_null() {
      return Err(HashTableError::InvalidLayout);
    }
    if self.vec.is_null() || self.vec_last.is_null() || self.vec_end.is_null() {
      return Err(HashTableError::InvalidLayout);
    }
    if self.count > usize::MAX as u64 {
      return Err(HashTableError::ArithmeticOverflow);
    }
    let slots = self
      .max_index
      .checked_mul(2)
      .ok_or(HashTableError::ArithmeticOverflow)?;
    let slots = usize::try_from(slots).map_err(|_| HashTableError::ArithmeticOverflow)?;
    // These pointer additions are valid under the borrowed-header contract:
    // Vec/VecLast/VecEnd describe one live pointer allocation.
    let expected_last = unsafe { self.vec.add(slots) };
    if self.vec_last != expected_last || self.vec_end != expected_last {
      return Err(HashTableError::InvalidLayout);
    }
    Ok(())
  }
}

impl<T, K, E, H> HashTable<T, K, E, H>
where
  E: StaticKeyExtractor<T, K>,
  H: StaticHasher<K>
{
  /// Locate a key using the source's backward search through a bucket's
  /// inclusive list range.  The returned pointer is borrowed from the native
  /// table and is invalidated by mutation or disposal.
  pub unsafe fn find_node<Q>(&self, extractor: &E, equivalence: &Q, key: &K) -> Result<*mut HashNode<T>, HashTableError>
  where
    Q: KeyEquivalence<K>
  {
    self.validate_header()?;
    if self.count == 0 {
      return Ok(ptr::null_mut());
    }
    let bucket = (H::hash(key) & self.mask) as usize;
    let first = unsafe { ptr::read(self.vec.add(bucket * 2)) };
    let mut node = unsafe { ptr::read(self.vec.add(bucket * 2 + 1)) };
    // A borrowed foreign header may contain an unreadable bucket range even
    // when its list is usable.  Do not dereference an unaligned slot value;
    // use the same native list as a bounded defensive fallback.
    if node == self.head {
      return Ok(ptr::null_mut());
    }
    if !is_aligned_node(node) || !is_aligned_node(first) {
      return unsafe { self.find_node_linear(extractor, equivalence, key) };
    }
    loop {
      let value = unsafe { ptr::addr_of!((*node).value) };
      let node_key = unsafe { extractor.extract_key(&*value) };
      if equivalence.equals(node_key, key) {
        return Ok(node);
      }
      if node == first {
        return Ok(ptr::null_mut());
      }
      node = unsafe { ptr::read(ptr::addr_of!((*node).prev)) };
    }
  }

  unsafe fn find_node_linear<Q>(
    &self,
    extractor: &E,
    equivalence: &Q,
    key: &K
  ) -> Result<*mut HashNode<T>, HashTableError>
  where
    Q: KeyEquivalence<K>
  {
    let mut node = unsafe { ptr::read(ptr::addr_of!((*self.head).next)) };
    for _ in 0..self.count {
      if node.is_null() || node == self.head || !is_aligned_node(node) {
        return Err(HashTableError::InvalidLayout);
      }
      let value = unsafe { ptr::addr_of!((*node).value) };
      let node_key = unsafe { extractor.extract_key(&*value) };
      if equivalence.equals(node_key, key) {
        return Ok(node);
      }
      node = unsafe { ptr::read(ptr::addr_of!((*node).next)) };
    }
    Ok(ptr::null_mut())
  }

  pub unsafe fn contains_key<Q>(&self, extractor: &E, equivalence: &Q, key: &K) -> Result<bool, HashTableError>
  where
    Q: KeyEquivalence<K>
  {
    Ok(!unsafe { self.find_node(extractor, equivalence, key) }?.is_null())
  }

  /// Iterate nodes in native list order.  This iterator intentionally yields
  /// raw pointers rather than fabricating references into foreign memory.
  pub unsafe fn iter(&self) -> Result<HashTableIter<T>, HashTableError> {
    self.validate_header()?;
    Ok(HashTableIter {
      head: self.head,
      node: ptr::null_mut(),
      remaining: self.count
    })
  }

  /// Insert a copied value.  Duplicate keys return the existing node and do
  /// not allocate or mutate the table.
  pub unsafe fn insert_copy<A, O, Q>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    equivalence: &Q,
    value: &T
  ) -> Result<InsertResult<T>, HashTableError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    Q: KeyEquivalence<K>
  {
    if !ops.is_copyable() {
      return Err(HashTableError::UnsupportedOperation("copy"));
    }
    let key = extractor.extract_key(value);
    let hash = H::hash(key);
    let existing = unsafe { self.find_node(extractor, equivalence, key) }?;
    if !existing.is_null() {
      return Ok(InsertResult {
        node: existing,
        inserted: false
      });
    }
    unsafe {
      self.insert_unchecked(allocator, ops, extractor, hash, |destination| {
        ops.construct_copy(value, destination)
      })
    }
  }

  /// Insert by native move construction.  `value` must remain a valid,
  /// destructible moved-from value as required by `ElementOps`.
  pub unsafe fn insert_move<A, O, Q>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    equivalence: &Q,
    value: *mut T
  ) -> Result<InsertResult<T>, HashTableError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    Q: KeyEquivalence<K>
  {
    if !ops.is_movable() {
      return Err(HashTableError::UnsupportedOperation("move"));
    }
    if value.is_null() {
      return Err(HashTableError::NullPointer);
    }
    let key = extractor.extract_key(unsafe { &*value });
    let hash = H::hash(key);
    let existing = unsafe { self.find_node(extractor, equivalence, key) }?;
    if !existing.is_null() {
      return Ok(InsertResult {
        node: existing,
        inserted: false
      });
    }
    unsafe {
      self.insert_unchecked(allocator, ops, extractor, hash, |destination| {
        ops.construct_move(value, destination)
      })
    }
  }

  unsafe fn insert_unchecked<A, O, F>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    hash: u64,
    construct: F
  ) -> Result<InsertResult<T>, HashTableError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    F: FnOnce(*mut T)
  {
    let old_count = usize::try_from(self.count).map_err(|_| HashTableError::ArithmeticOverflow)?;
    let new_count = old_count.checked_add(1).ok_or(HashTableError::ArithmeticOverflow)?;
    let current_buckets = usize::try_from(self.max_index).map_err(|_| HashTableError::ArithmeticOverflow)?;
    let needed_buckets = if current_buckets == 0 || self.over_capacity(new_count, current_buckets) {
      next_bucket_count(new_count, self.max_load_factor, current_buckets.max(1))?
    } else {
      current_buckets
    };
    let new_vec_needed = needed_buckets != current_buckets;
    let new_head = if self.head.is_null() {
      allocate_node::<T, A>(allocator)?
    } else {
      ptr::null_mut()
    };
    let new_vec = if new_vec_needed {
      match allocate_bucket_vec::<T, A>(allocator, needed_buckets) {
        Ok(vector) => vector,
        Err(error) => {
          if !new_head.is_null() {
            unsafe { allocator.deallocate(new_head.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT) };
          }
          return Err(error);
        }
      }
    } else {
      ptr::null_mut()
    };
    let new_node = match allocate_node::<T, A>(allocator) {
      Ok(node) => node,
      Err(error) => {
        if !new_vec.is_null() {
          unsafe {
            allocator.deallocate(
              new_vec.cast(),
              bucket_bytes::<T>(needed_buckets)?,
              align_of::<*mut HashNode<T>>()
            )
          };
        }
        if !new_head.is_null() {
          unsafe { allocator.deallocate(new_head.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT) };
        }
        return Err(error);
      }
    };
    if !new_head.is_null() {
      unsafe {
        ptr::write(ptr::addr_of_mut!((*new_head).next), new_head);
        ptr::write(ptr::addr_of_mut!((*new_head).prev), new_head);
      }
    }
    let head = if new_head.is_null() { self.head } else { new_head };
    if !new_vec.is_null() {
      unsafe { fill_buckets(new_vec, needed_buckets, head) };
    }
    unsafe { construct(ptr::addr_of_mut!((*new_node).value)) };
    unsafe {
      ptr::write(ptr::addr_of_mut!((*new_node).next), ptr::null_mut());
      ptr::write(ptr::addr_of_mut!((*new_node).prev), ptr::null_mut());
    }

    let old_vec = self.vec;
    let old_bucket_count = current_buckets;
    if !new_head.is_null() {
      self.head = new_head;
    }
    if !new_vec.is_null() {
      self.vec = new_vec;
      self.vec_last = new_vec.add(needed_buckets * 2);
      self.vec_end = self.vec_last;
      self.max_index = needed_buckets as u64;
      self.mask = self.max_index - 1;
      if old_count != 0 {
        unsafe { rebuild_buckets(self, extractor) }?;
      }
    }
    unsafe { link_new_node(self, new_node, (hash & self.mask) as usize) }?;
    self.count = self.count.checked_add(1).ok_or(HashTableError::ArithmeticOverflow)?;
    // Re-establish the complete closed bucket ranges after insertion.  The
    // source representation permits bucket ranges to be rebuilt from the
    // native list; doing so also prevents stale empty-bucket sentinels when a
    // bucket is inserted before an existing range.
    unsafe { rebuild_buckets(self, extractor) }?;
    if !old_vec.is_null() && !new_vec.is_null() {
      unsafe {
        allocator.deallocate(
          old_vec.cast(),
          bucket_bytes::<T>(old_bucket_count)?,
          align_of::<*mut HashNode<T>>()
        )
      };
    }
    let _ = ops;
    Ok(InsertResult {
      node: new_node,
      inserted: true
    })
  }

  /// Rebuild the bucket pointer array and list ordering.  Allocation occurs
  /// before this method is entered, so bucket allocation failure is atomic.
  pub unsafe fn rehash<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    extractor: &E,
    requested: usize
  ) -> Result<(), HashTableError> {
    self.validate_header()?;
    let count = usize::try_from(self.count).map_err(|_| HashTableError::ArithmeticOverflow)?;
    let minimum = if count == 0 {
      0
    } else {
      next_bucket_count(count, self.max_load_factor, 1)?
    };
    let target = if requested == 0 && count == 0 {
      0
    } else {
      next_power_of_two(requested.max(minimum).max(1))?
    };
    if target == usize::try_from(self.max_index).map_err(|_| HashTableError::ArithmeticOverflow)? {
      return Ok(());
    }
    let new_head = if target != 0 && self.head.is_null() {
      Some(allocate_node::<T, A>(allocator)?)
    } else {
      None
    };
    let new_vec = if target == 0 {
      ptr::null_mut()
    } else {
      match allocate_bucket_vec::<T, A>(allocator, target) {
        Ok(vector) => vector,
        Err(error) => {
          if let Some(head) = new_head {
            unsafe { allocator.deallocate(head.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT) };
          }
          return Err(error);
        }
      }
    };
    let old_vec = self.vec;
    let old_buckets = usize::try_from(self.max_index).map_err(|_| HashTableError::ArithmeticOverflow)?;
    if target == 0 {
      if !self.head.is_null() {
        allocator.deallocate(self.head.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT);
      }
      self.vec = ptr::null_mut();
      self.vec_last = ptr::null_mut();
      self.vec_end = ptr::null_mut();
      self.max_index = 0;
      self.mask = 0;
      self.head = ptr::null_mut();
      if !old_vec.is_null() {
        unsafe {
          allocator.deallocate(
            old_vec.cast(),
            bucket_bytes::<T>(old_buckets)?,
            align_of::<*mut HashNode<T>>()
          )
        };
      }
      return Ok(());
    }
    if let Some(head) = new_head {
      unsafe {
        ptr::write(ptr::addr_of_mut!((*head).next), head);
        ptr::write(ptr::addr_of_mut!((*head).prev), head);
      }
      self.head = head;
    }
    unsafe { fill_buckets(new_vec, target, self.head) };
    self.vec = new_vec;
    self.vec_last = new_vec.add(target * 2);
    self.vec_end = self.vec_last;
    self.max_index = target as u64;
    self.mask = self.max_index - 1;
    if count != 0 {
      unsafe { rebuild_buckets(self, extractor) }?;
    }
    if !old_vec.is_null() {
      unsafe {
        allocator.deallocate(
          old_vec.cast(),
          bucket_bytes::<T>(old_buckets)?,
          align_of::<*mut HashNode<T>>()
        )
      };
    }
    Ok(())
  }

  pub unsafe fn reserve<A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    extractor: &E,
    elements: usize
  ) -> Result<(), HashTableError> {
    self.validate_header()?;
    let required = next_bucket_count(elements, self.max_load_factor, 1)?;
    let current = usize::try_from(self.max_index).map_err(|_| HashTableError::ArithmeticOverflow)?;
    if required > current {
      unsafe { self.rehash(allocator, extractor, required) }?;
    }
    Ok(())
  }

  /// Erase by key, destroying the value before releasing the node.
  pub unsafe fn erase<Q: KeyEquivalence<K>, O: ElementOps<T>, A: NativeAllocator>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    equivalence: &Q,
    key: &K
  ) -> Result<bool, HashTableError> {
    let node = unsafe { self.find_node(extractor, equivalence, key) }?;
    if node.is_null() {
      return Ok(false);
    }
    unsafe { self.unlink_node(node, ops, allocator, extractor) }?;
    Ok(true)
  }

  unsafe fn unlink_node<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    node: *mut HashNode<T>,
    ops: &O,
    allocator: &mut A,
    extractor: &E
  ) -> Result<(), HashTableError> {
    let previous = ptr::read(ptr::addr_of!((*node).prev));
    let next = ptr::read(ptr::addr_of!((*node).next));
    let key = extractor.extract_key(&*ptr::addr_of!((*node).value));
    let bucket = (H::hash(key) & self.mask) as usize;
    let first_slot = self.vec.add(bucket * 2);
    let last_slot = self.vec.add(bucket * 2 + 1);
    if ptr::read(first_slot) == node {
      ptr::write(first_slot, if ptr::read(last_slot) == node { self.head } else { next });
    }
    if ptr::read(last_slot) == node {
      ptr::write(
        last_slot,
        if ptr::read(first_slot) == node { self.head } else { previous }
      );
    }
    ptr::write(ptr::addr_of_mut!((*previous).next), next);
    ptr::write(ptr::addr_of_mut!((*next).prev), previous);
    if ops.is_disposable() {
      ops.destroy(ptr::addr_of_mut!((*node).value));
    }
    allocator.deallocate(node.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT);
    self.count -= 1;
    if self.count == 0 {
      unsafe { fill_buckets(self.vec, self.max_index as usize, self.head) };
      ptr::write(ptr::addr_of_mut!((*self.head).next), self.head);
      ptr::write(ptr::addr_of_mut!((*self.head).prev), self.head);
    } else {
      unsafe { rebuild_buckets(self, extractor) }?;
    }
    Ok(())
  }

  pub unsafe fn clear<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), HashTableError> {
    self.validate_header()?;
    if self.count == 0 {
      return Ok(());
    }
    let mut node = ptr::read(ptr::addr_of!((*self.head).next));
    for _ in 0..self.count {
      let next = ptr::read(ptr::addr_of!((*node).next));
      if ops.is_disposable() {
        ops.destroy(ptr::addr_of_mut!((*node).value));
      }
      allocator.deallocate(node.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT);
      node = next;
    }
    ptr::write(ptr::addr_of_mut!((*self.head).next), self.head);
    ptr::write(ptr::addr_of_mut!((*self.head).prev), self.head);
    self.count = 0;
    unsafe { fill_buckets(self.vec, self.max_index as usize, self.head) };
    Ok(())
  }

  /// Destroy all nodes, the sentinel and the bucket vector through the exact
  /// allocator that created them.  Borrowed game headers must never call this.
  pub unsafe fn dispose<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), HashTableError> {
    self.validate_header()?;
    if !self.head.is_null() {
      let mut node = ptr::read(ptr::addr_of!((*self.head).next));
      for _ in 0..self.count {
        let next = ptr::read(ptr::addr_of!((*node).next));
        if ops.is_disposable() {
          ops.destroy(ptr::addr_of_mut!((*node).value));
        }
        allocator.deallocate(node.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT);
        node = next;
      }
      allocator.deallocate(self.head.cast(), size_of::<HashNode<T>>(), Self::NODE_ALIGNMENT);
    }
    if !self.vec.is_null() {
      allocator.deallocate(
        self.vec.cast(),
        bucket_bytes::<T>(self.max_index as usize)?,
        align_of::<*mut HashNode<T>>()
      );
    }
    *self = Self::new(self.max_load_factor);
    Ok(())
  }

  /// Copy into an empty target.  The source and target are not mutated until
  /// every node and bucket allocation for the copy has succeeded.
  pub unsafe fn copy_from<A, O, Q>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    equivalence: &Q,
    source: &Self
  ) -> Result<(), HashTableError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    Q: KeyEquivalence<K>
  {
    if self.count != 0 || !self.head.is_null() || !self.vec.is_null() {
      return Err(HashTableError::UnsupportedOperation("copy target must be empty"));
    }
    if !ops.is_copyable() {
      return Err(HashTableError::UnsupportedOperation("copy"));
    }
    let mut temporary = Self::new(source.max_load_factor);
    if source.count != 0 {
      unsafe { temporary.reserve(allocator, extractor, source.count as usize) }?;
    }
    let mut it = unsafe { source.iter()? };
    while let Some(node) = it.next() {
      let value = unsafe { &*ptr::addr_of!((*node).value) };
      if let Err(error) = unsafe { temporary.insert_copy(allocator, ops, extractor, equivalence, value) } {
        unsafe { temporary.dispose(allocator, ops) }?;
        return Err(error);
      }
    }
    *self = temporary;
    Ok(())
  }

  /// Transfer ownership of a native header without allocating or dropping.
  pub unsafe fn move_from(&mut self, source: &mut Self) -> Result<(), HashTableError> {
    self.validate_header()?;
    source.validate_header()?;
    if !self.head.is_null() || !self.vec.is_null() || self.count != 0 {
      return Err(HashTableError::UnsupportedOperation("move target must be empty"));
    }
    let factor = source.max_load_factor;
    *self = *source;
    *source = Self::new(factor);
    Ok(())
  }

  pub fn swap(&mut self, other: &mut Self) {
    core::mem::swap(self, other);
  }

  fn over_capacity(&self, count: usize, buckets: usize) -> bool {
    count as f64 > self.max_load_factor as f64 * buckets as f64
  }
}

/// Result of an insertion.  `node` is null only on an error, never in a
/// successful result.
#[derive(Clone, Copy, Debug)]
pub struct InsertResult<T> {
  pub node: *mut HashNode<T>,
  pub inserted: bool
}

/// Raw-pointer native list iterator.
pub struct HashTableIter<T> {
  head: *mut HashNode<T>,
  node: *mut HashNode<T>,
  remaining: u64
}

impl<T> Iterator for HashTableIter<T> {
  type Item = *mut HashNode<T>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.head.is_null() || self.remaining == 0 {
      return None;
    }
    let next = unsafe {
      if self.node.is_null() {
        ptr::read(ptr::addr_of!((*self.head).next))
      } else {
        ptr::read(ptr::addr_of!((*self.node).next))
      }
    };
    if next == self.head {
      self.remaining = 0;
      return None;
    }
    self.node = next;
    self.remaining -= 1;
    Some(next)
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HashTableError {
  InvalidLayout,
  NullPointer,
  ArithmeticOverflow,
  AllocationFailed { bytes: usize, alignment: usize },
  UnsupportedOperation(&'static str),
  AliasedInput,
  InvalidBucket
}

impl core::fmt::Display for HashTableError {
  fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(formatter, "native HashTable operation failed: {self:?}")
  }
}

fn allocate_node<T, A: NativeAllocator>(allocator: &mut A) -> Result<*mut HashNode<T>, HashTableError> {
  let alignment = HashTable::<T, (), (), ()>::NODE_ALIGNMENT.max(align_of::<HashNode<T>>());
  if alignment > HashTable::<T, (), (), ()>::NODE_ALIGNMENT {
    return Err(HashTableError::InvalidLayout);
  }
  let bytes = size_of::<HashNode<T>>();
  let pointer = unsafe { allocator.allocate(bytes, HashTable::<T, (), (), ()>::NODE_ALIGNMENT) };
  if pointer.is_null() {
    Err(HashTableError::AllocationFailed {
      bytes,
      alignment: HashTable::<T, (), (), ()>::NODE_ALIGNMENT
    })
  } else {
    Ok(pointer.cast())
  }
}

fn bucket_bytes<T>(buckets: usize) -> Result<usize, HashTableError> {
  buckets
    .checked_mul(2)
    .and_then(|slots| slots.checked_mul(size_of::<*mut HashNode<T>>()))
    .filter(|bytes| *bytes != 0)
    .ok_or(HashTableError::ArithmeticOverflow)
}

fn allocate_bucket_vec<T, A: NativeAllocator>(
  allocator: &mut A,
  buckets: usize
) -> Result<*mut *mut HashNode<T>, HashTableError> {
  let bytes = bucket_bytes::<T>(buckets)?;
  let alignment = align_of::<*mut HashNode<T>>();
  let pointer = unsafe { allocator.allocate(bytes, alignment) };
  if pointer.is_null() {
    Err(HashTableError::AllocationFailed { bytes, alignment })
  } else {
    Ok(pointer.cast())
  }
}

unsafe fn fill_buckets<T>(vector: *mut *mut HashNode<T>, buckets: usize, head: *mut HashNode<T>) {
  for index in 0..buckets * 2 {
    unsafe { ptr::write(vector.add(index), head) };
  }
}

unsafe fn link_new_node<T, K, E, H>(
  table: &mut HashTable<T, K, E, H>,
  node: *mut HashNode<T>,
  bucket: usize
) -> Result<(), HashTableError> {
  if bucket >= table.max_index as usize {
    return Err(HashTableError::InvalidBucket);
  }
  let first_slot = unsafe { table.vec.add(bucket * 2) };
  let last_slot = unsafe { table.vec.add(bucket * 2 + 1) };
  let first = unsafe { ptr::read(first_slot) };
  let last = unsafe { ptr::read(last_slot) };
  let (previous, next) = if first == table.head {
    let mut following = table.head;
    for index in bucket + 1..table.max_index as usize {
      let candidate = unsafe { ptr::read(table.vec.add(index * 2)) };
      if candidate != table.head {
        following = candidate;
        break;
      }
    }
    (unsafe { ptr::read(ptr::addr_of!((*following).prev)) }, following)
  } else {
    (last, unsafe { ptr::read(ptr::addr_of!((*last).next)) })
  };
  unsafe {
    ptr::write(ptr::addr_of_mut!((*node).prev), previous);
    ptr::write(ptr::addr_of_mut!((*node).next), next);
    ptr::write(ptr::addr_of_mut!((*previous).next), node);
    ptr::write(ptr::addr_of_mut!((*next).prev), node);
  }
  if first == table.head {
    unsafe { ptr::write(first_slot, node) };
  }
  unsafe { ptr::write(last_slot, node) };
  Ok(())
}

unsafe fn rebuild_buckets<T, K, E, H>(table: &mut HashTable<T, K, E, H>, extractor: &E) -> Result<(), HashTableError>
where
  E: StaticKeyExtractor<T, K>,
  H: StaticHasher<K>
{
  let buckets = table.max_index as usize;
  unsafe { fill_buckets(table.vec, buckets, table.head) };
  let mut node = unsafe { ptr::read(ptr::addr_of!((*table.head).next)) };
  for _ in 0..table.count {
    if node == table.head || node.is_null() {
      return Err(HashTableError::InvalidLayout);
    }
    let next = unsafe { ptr::read(ptr::addr_of!((*node).next)) };
    let key = unsafe { extractor.extract_key(&*ptr::addr_of!((*node).value)) };
    let bucket = (H::hash(key) & table.mask) as usize;
    let first_slot = unsafe { table.vec.add(bucket * 2) };
    let last_slot = unsafe { table.vec.add(bucket * 2 + 1) };
    let first = unsafe { ptr::read(first_slot) };
    let last = unsafe { ptr::read(last_slot) };
    if first == table.head {
      unsafe {
        ptr::write(first_slot, node);
        ptr::write(last_slot, node);
        ptr::write(ptr::addr_of_mut!((*node).prev), table.head);
        ptr::write(ptr::addr_of_mut!((*node).next), table.head);
      }
    } else {
      unsafe {
        ptr::write(last_slot, node);
        ptr::write(ptr::addr_of_mut!((*node).prev), last);
        ptr::write(ptr::addr_of_mut!((*node).next), table.head);
        ptr::write(ptr::addr_of_mut!((*last).next), node);
        ptr::write(ptr::addr_of_mut!((*table.head).prev), node);
      }
    }
    node = next;
  }
  let mut previous = table.head;
  for index in 0..buckets {
    let first = unsafe { ptr::read(table.vec.add(index * 2)) };
    if first != table.head {
      let last = unsafe { ptr::read(table.vec.add(index * 2 + 1)) };
      unsafe {
        ptr::write(ptr::addr_of_mut!((*first).prev), previous);
        ptr::write(ptr::addr_of_mut!((*previous).next), first);
      }
      previous = last;
    }
  }
  unsafe {
    ptr::write(ptr::addr_of_mut!((*previous).next), table.head);
    ptr::write(ptr::addr_of_mut!((*table.head).prev), previous);
  }
  Ok(())
}

fn next_bucket_count(elements: usize, load_factor: f32, current: usize) -> Result<usize, HashTableError> {
  if elements == 0 {
    return Ok(0);
  }
  if !load_factor.is_finite() || load_factor <= 0.0 {
    return Err(HashTableError::InvalidLayout);
  }
  let required = ((elements as f64) / load_factor as f64).ceil();
  if required > usize::MAX as f64 {
    return Err(HashTableError::ArithmeticOverflow);
  }
  next_power_of_two((required as usize).max(current.max(1)))
}

fn next_power_of_two(value: usize) -> Result<usize, HashTableError> {
  if value == 0 {
    return Ok(0);
  }
  value
    .checked_next_power_of_two()
    .ok_or(HashTableError::ArithmeticOverflow)
}

fn is_aligned_node<T>(node: *mut HashNode<T>) -> bool {
  !node.is_null() && (node as usize) % align_of::<HashNode<T>>() == 0
}
