//! Explicit native list operations for `StdList` and `StdLinkedList`.
//!
//! Nodes are allocated only through [`NativeAllocator`].  These headers are
//! borrowed views and have no destructor; callers must explicitly dispose an
//! owning list with the allocator that created its nodes.

use core::mem::{align_of, size_of};
use core::ptr;

use crate::native::std::{ElementOps, NativeAllocator};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListError {
  InvalidLayout,
  NullPointer,
  ArithmeticOverflow,
  AllocationFailed { bytes: usize, alignment: usize },
  OutOfBounds,
  AliasedInput,
  AllocatorMismatch,
  UnsupportedOperation(&'static str)
}

impl core::fmt::Display for ListError {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    write!(f, "native list operation failed: {self:?}")
  }
}

#[repr(C)]
pub struct StdListNode<T> {
  pub next: *mut StdListNode<T>,
  pub previous: *mut StdListNode<T>,
  pub value: T
}

/// The pinned `StdList<T,TMemorySpace>` header (`Head`, `Size`).
#[repr(C)]
pub struct StdList<T> {
  pub head: *mut StdListNode<T>,
  pub size: u64
}

impl<T> Default for StdList<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> StdList<T> {
  pub const fn new() -> Self {
    Self {
      head: ptr::null_mut(),
      size: 0
    }
  }

  fn layout() -> Result<(), ListError> {
    if size_of::<T>() == 0 {
      Err(ListError::InvalidLayout)
    } else {
      Ok(())
    }
  }

  pub fn len(&self) -> Result<usize, ListError> {
    usize::try_from(self.size).map_err(|_| ListError::ArithmeticOverflow)
  }

  pub unsafe fn init<A: NativeAllocator>(&mut self, allocator: &mut A) -> Result<(), ListError> {
    Self::layout()?;
    if !self.head.is_null() {
      return Ok(());
    }
    let node = unsafe { allocate_node::<T, A>(allocator) }?;
    unsafe {
      (*node).next = node;
      (*node).previous = node;
    }
    self.head = node;
    Ok(())
  }

  pub unsafe fn first(&self) -> Result<*mut StdListNode<T>, ListError> {
    let head = self.head;
    if head.is_null() {
      return Ok(ptr::null_mut());
    }
    Ok(unsafe { (*head).next })
  }

  pub unsafe fn last(&self) -> Result<*mut StdListNode<T>, ListError> {
    let head = self.head;
    if head.is_null() {
      return Ok(ptr::null_mut());
    }
    Ok(unsafe { (*head).previous })
  }

  unsafe fn allocate_value<A: NativeAllocator, O: ElementOps<T>>(
    allocator: &mut A,
    ops: &O,
    value: *const T,
    move_value: bool
  ) -> Result<*mut StdListNode<T>, ListError> {
    Self::layout()?;
    if move_value && !ops.is_movable() {
      return Err(ListError::UnsupportedOperation("move"));
    }
    if !move_value && !ops.is_copyable() {
      return Err(ListError::UnsupportedOperation("copy"));
    }
    let node = unsafe { allocate_node::<T, A>(allocator) }?;
    if move_value {
      unsafe { ops.construct_move(value.cast_mut(), ptr::addr_of_mut!((*node).value)) }
    } else {
      unsafe { ops.construct_copy(value, ptr::addr_of_mut!((*node).value)) }
    }
    Ok(node)
  }

  pub unsafe fn add_after_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    position: *mut StdListNode<T>,
    value: &T
  ) -> Result<*mut StdListNode<T>, ListError> {
    if self.head.is_null() {
      unsafe { self.init(allocator)? };
    }
    if position.is_null() {
      return Err(ListError::NullPointer);
    }
    if self.overlaps(value as *const T, 1) {
      return Err(ListError::AliasedInput);
    }
    let node = unsafe { Self::allocate_value(allocator, ops, value, false) }?;
    unsafe { link_after(position, node) };
    self.size = self.size.checked_add(1).ok_or(ListError::ArithmeticOverflow)?;
    Ok(node)
  }

  pub unsafe fn add_after_move<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    position: *mut StdListNode<T>,
    value: *mut T
  ) -> Result<*mut StdListNode<T>, ListError> {
    if value.is_null() || position.is_null() {
      return Err(ListError::NullPointer);
    }
    if self.overlaps(value.cast_const(), 1) {
      return Err(ListError::AliasedInput);
    }
    if self.head.is_null() {
      unsafe { self.init(allocator)? };
    }
    let node = unsafe { Self::allocate_value(allocator, ops, value, true) }?;
    unsafe { link_after(position, node) };
    self.size = self.size.checked_add(1).ok_or(ListError::ArithmeticOverflow)?;
    Ok(node)
  }

  pub unsafe fn add_first_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<*mut StdListNode<T>, ListError> {
    if self.head.is_null() {
      unsafe { self.init(allocator)? };
    }
    unsafe { self.add_after_copy(allocator, ops, self.head, value) }
  }

  pub unsafe fn add_last_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<*mut StdListNode<T>, ListError> {
    if self.head.is_null() {
      unsafe { self.init(allocator)? };
    }
    let last = unsafe { (*self.head).previous };
    unsafe { self.add_after_copy(allocator, ops, last, value) }
  }

  pub unsafe fn insert_after_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    position: *mut StdListNode<T>,
    value: &T
  ) -> Result<*mut StdListNode<T>, ListError> {
    unsafe { self.add_after_copy(allocator, ops, position, value) }
  }

  pub unsafe fn insert_before_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    position: *mut StdListNode<T>,
    value: &T
  ) -> Result<*mut StdListNode<T>, ListError> {
    if position.is_null() {
      return Err(ListError::NullPointer);
    }
    let previous = unsafe { (*position).previous };
    unsafe { self.add_after_copy(allocator, ops, previous, value) }
  }

  pub unsafe fn erase<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    node: *mut StdListNode<T>
  ) -> Result<(), ListError> {
    if self.head.is_null() || node.is_null() || node == self.head {
      return Err(ListError::OutOfBounds);
    }
    let prev = unsafe { (*node).previous };
    let next = unsafe { (*node).next };
    if prev.is_null() || next.is_null() {
      return Err(ListError::InvalidLayout);
    }
    unsafe {
      (*prev).next = next;
      (*next).previous = prev;
    }
    if ops.is_disposable() {
      unsafe { ops.destroy(ptr::addr_of_mut!((*node).value)) }
    };
    unsafe { deallocate_node(allocator, node) };
    self.size = self.size.checked_sub(1).ok_or(ListError::InvalidLayout)?;
    Ok(())
  }

  pub unsafe fn clear<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), ListError> {
    if self.head.is_null() {
      self.size = 0;
      return Ok(());
    }
    let head = self.head;
    let mut node = unsafe { (*head).next };
    while node != head {
      let next = unsafe { (*node).next };
      if ops.is_disposable() {
        unsafe { ops.destroy(ptr::addr_of_mut!((*node).value)) }
      };
      unsafe { deallocate_node(allocator, node) };
      node = next;
    }
    unsafe {
      (*head).next = head;
      (*head).previous = head;
    }
    self.size = 0;
    Ok(())
  }

  pub unsafe fn traverse<F: FnMut(&T)>(&self, mut callback: F) {
    if self.head.is_null() {
      return;
    }
    let head = self.head;
    let mut node = unsafe { (*head).next };
    while node != head && !node.is_null() {
      callback(unsafe { &(*node).value });
      node = unsafe { (*node).next };
    }
  }

  /// Move a half-open node range from `other` after `position`.  The explicit
  /// allocator identities prevent combining nodes owned by different native
  /// memory spaces; no allocator is inferred from a Rust type.
  pub unsafe fn splice_after(
    &mut self,
    position: *mut StdListNode<T>,
    other: &mut Self,
    first: *mut StdListNode<T>,
    last: *mut StdListNode<T>,
    allocator_identity: usize,
    other_allocator_identity: usize
  ) -> Result<(), ListError> {
    if allocator_identity != other_allocator_identity {
      return Err(ListError::AllocatorMismatch);
    }
    if self.head.is_null() || other.head.is_null() || position.is_null() || first.is_null() || last.is_null() {
      return Err(ListError::NullPointer);
    }
    if ptr::eq(self, other) {
      return Err(ListError::AliasedInput);
    }
    if first == other.head {
      return Err(ListError::OutOfBounds);
    }
    if !self.contains_node(position) ||
      !other.contains_node(first) ||
      (last != other.head && !other.contains_node(last))
    {
      return Err(ListError::OutOfBounds);
    }
    let before = unsafe { (*first).previous };
    let tail = unsafe { (*last).previous };
    if before.is_null() || tail.is_null() {
      return Err(ListError::InvalidLayout);
    }
    let mut moved = 0u64;
    let mut cursor = first;
    while cursor != last {
      moved = moved.checked_add(1).ok_or(ListError::ArithmeticOverflow)?;
      cursor = unsafe { (*cursor).next };
      if cursor.is_null() {
        return Err(ListError::InvalidLayout);
      }
    }
    let new_size = self.size.checked_add(moved).ok_or(ListError::ArithmeticOverflow)?;
    if other.size < moved {
      return Err(ListError::InvalidLayout);
    }
    unsafe {
      (*before).next = last;
      (*last).previous = before;
      let after = (*position).next;
      (*position).next = first;
      (*first).previous = position;
      (*tail).next = after;
      (*after).previous = tail;
    }
    other.size -= moved;
    self.size = new_size;
    Ok(())
  }

  pub unsafe fn copy_from<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    source: &Self
  ) -> Result<(), ListError> {
    if ptr::eq(self, source) {
      return Err(ListError::AliasedInput);
    }
    if !ops.is_copyable() {
      return Err(ListError::UnsupportedOperation("copy"));
    }
    let mut fresh = Self::new();
    unsafe { fresh.init(allocator)? };
    let mut node = unsafe { source.first()? };
    while !node.is_null() && node != source.head {
      let value = unsafe { &(*node).value };
      if let Err(error) = unsafe { fresh.add_last_copy(allocator, ops, value) } {
        unsafe { fresh.dispose(allocator, ops)? };
        return Err(error);
      }
      node = unsafe { (*node).next };
    }
    unsafe { self.dispose(allocator, ops)? };
    *self = fresh;
    Ok(())
  }

  pub unsafe fn move_from(&mut self, source: &mut Self) -> Result<(), ListError> {
    if ptr::eq(self, source) {
      return Err(ListError::AliasedInput);
    }
    *self = core::mem::replace(source, Self::new());
    Ok(())
  }

  pub unsafe fn dispose<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), ListError> {
    unsafe { self.clear(allocator, ops)? };
    if !self.head.is_null() {
      unsafe { deallocate_node(allocator, self.head) };
    }
    *self = Self::new();
    Ok(())
  }

  unsafe fn overlaps(&self, pointer: *const T, _count: usize) -> bool {
    if pointer.is_null() {
      return false;
    }
    let mut node = self.head;
    if node.is_null() {
      return false;
    }
    loop {
      if node != self.head && ptr::eq(unsafe { ptr::addr_of!((*node).value) }, pointer) {
        return true;
      }
      node = unsafe { (*node).next };
      if node == self.head || node.is_null() {
        return false;
      }
    }
  }

  unsafe fn contains_node(&self, wanted: *mut StdListNode<T>) -> bool {
    if self.head.is_null() || wanted.is_null() {
      return false;
    }
    let mut node = self.head;
    let mut remaining = self.size.saturating_add(1);
    while remaining != 0 {
      if node == wanted {
        return true;
      }
      node = unsafe { (*node).next };
      if node.is_null() || node == self.head {
        return node == wanted;
      }
      remaining -= 1;
    }
    false
  }
}

unsafe fn link_after<T>(position: *mut StdListNode<T>, node: *mut StdListNode<T>) {
  let next = unsafe { (*position).next };
  unsafe {
    (*node).previous = position;
    (*node).next = next;
    (*next).previous = node;
    (*position).next = node;
  }
}

unsafe fn allocate_node<T, A: NativeAllocator>(allocator: &mut A) -> Result<*mut StdListNode<T>, ListError> {
  let node = unsafe { allocate_raw::<StdListNode<T>, A>(allocator) }?;
  Ok(node)
}

unsafe fn allocate_raw<N, A: NativeAllocator>(allocator: &mut A) -> Result<*mut N, ListError> {
  let bytes = size_of::<N>();
  let alignment = align_of::<N>().max(16);
  let node = unsafe { allocator.allocate(bytes, alignment) }.cast::<N>();
  if node.is_null() {
    Err(ListError::AllocationFailed { bytes, alignment })
  } else {
    Ok(node)
  }
}

unsafe fn deallocate_node<T, A: NativeAllocator>(allocator: &mut A, node: *mut StdListNode<T>) {
  unsafe {
    allocator.deallocate(
      node.cast(),
      size_of::<StdListNode<T>>(),
      align_of::<StdListNode<T>>().max(16)
    )
  };
}

unsafe fn deallocate_raw<N, A: NativeAllocator>(allocator: &mut A, node: *mut N) {
  unsafe { allocator.deallocate(node.cast(), size_of::<N>(), align_of::<N>().max(16)) };
}

/// The separate non-sentinel `StdLinkedList<T>` source layout.
#[repr(C)]
pub struct StdLinkedListNode<T> {
  pub value: T,
  pub next: *mut StdLinkedListNode<T>,
  pub previous: *mut StdLinkedListNode<T>
}

#[repr(C)]
pub struct StdLinkedList<T> {
  pub end: *mut StdLinkedListNode<T>,
  pub start: *mut StdLinkedListNode<T>,
  pub count: u32
}

impl<T> Default for StdLinkedList<T> {
  fn default() -> Self {
    Self::new()
  }
}

impl<T> StdLinkedList<T> {
  pub const fn new() -> Self {
    Self {
      end: ptr::null_mut(),
      start: ptr::null_mut(),
      count: 0
    }
  }
  pub fn len(&self) -> u32 {
    self.count
  }

  pub unsafe fn push_back_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<*mut StdLinkedListNode<T>, ListError> {
    if size_of::<T>() == 0 {
      return Err(ListError::InvalidLayout);
    }
    if !ops.is_copyable() {
      return Err(ListError::UnsupportedOperation("copy"));
    }
    let node = unsafe { allocate_raw::<StdLinkedListNode<T>, A>(allocator) }?;
    unsafe { ops.construct_copy(value, ptr::addr_of_mut!((*node).value)) };
    unsafe {
      (*node).next = ptr::null_mut();
      (*node).previous = self.end;
    }
    if self.end.is_null() {
      self.start = node;
    } else {
      unsafe { (*self.end).next = node }
    }
    self.end = node;
    self.count = self.count.checked_add(1).ok_or(ListError::ArithmeticOverflow)?;
    Ok(node)
  }

  pub unsafe fn push_front_copy<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    value: &T
  ) -> Result<*mut StdLinkedListNode<T>, ListError> {
    let node = unsafe { allocate_raw::<StdLinkedListNode<T>, A>(allocator) }?;
    if !ops.is_copyable() {
      unsafe { deallocate_raw(allocator, node) };
      return Err(ListError::UnsupportedOperation("copy"));
    }
    unsafe {
      ops.construct_copy(value, ptr::addr_of_mut!((*node).value));
      (*node).previous = ptr::null_mut();
      (*node).next = self.start;
    }
    if self.start.is_null() {
      self.end = node;
    } else {
      unsafe { (*self.start).previous = node }
    }
    self.start = node;
    self.count = self.count.checked_add(1).ok_or(ListError::ArithmeticOverflow)?;
    Ok(node)
  }

  pub unsafe fn erase<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O,
    node: *mut StdLinkedListNode<T>
  ) -> Result<(), ListError> {
    if node.is_null() {
      return Err(ListError::NullPointer);
    }
    let prev = unsafe { (*node).previous };
    let next = unsafe { (*node).next };
    if prev.is_null() {
      self.start = next;
    } else {
      unsafe { (*prev).next = next }
    }
    if next.is_null() {
      self.end = prev;
    } else {
      unsafe { (*next).previous = prev }
    }
    if ops.is_disposable() {
      unsafe { ops.destroy(ptr::addr_of_mut!((*node).value)) }
    };
    unsafe { deallocate_raw(allocator, node) };
    self.count = self.count.checked_sub(1).ok_or(ListError::InvalidLayout)?;
    Ok(())
  }

  pub unsafe fn traverse<F: FnMut(&T)>(&self, mut f: F) {
    let mut node = self.start;
    while !node.is_null() {
      f(unsafe { &(*node).value });
      node = unsafe { (*node).next };
    }
  }

  pub unsafe fn dispose<A: NativeAllocator, O: ElementOps<T>>(
    &mut self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), ListError> {
    let mut node = self.start;
    while !node.is_null() {
      let next = unsafe { (*node).next };
      if ops.is_disposable() {
        unsafe { ops.destroy(ptr::addr_of_mut!((*node).value)) }
      };
      unsafe { deallocate_raw(allocator, node) };
      node = next;
    }
    *self = Self::new();
    Ok(())
  }
}
