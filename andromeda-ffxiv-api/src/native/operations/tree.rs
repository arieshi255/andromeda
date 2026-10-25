//! Operations for the pinned MSVC `STD.Helper.RedBlackTree` representation.
//!
//! The C# declaration is a view of an MSVC tree, not an owning Rust collection.
//! Consequently this module keeps the header as a borrowed, layout-compatible
//! value and takes the native allocator and element operation table explicitly.
//! `from_raw` and every operation touching a native node are unsafe: the caller
//! must prove that the address is live, writable where required, and belongs to
//! the selected allocator.  No `Drop` implementation is provided, so a borrowed
//! game header can never accidentally free game memory.

use core::{
  cmp::Ordering,
  marker::PhantomData,
  mem::{align_of, offset_of, size_of},
  ptr
};

use crate::native::operations::key_policy::StaticKeyExtractor;
use crate::native::std::{ElementOps, NativeAllocator};

const NODE_ALLOCATION_ALIGNMENT: usize = 0x10;
const LEFT_OFFSET: usize = 0;
const PARENT_OFFSET: usize = size_of::<*mut u8>();
const RIGHT_OFFSET: usize = 2 * size_of::<*mut u8>();
const COLOR_OFFSET: usize = 3 * size_of::<*mut u8>();
const ISNIL_OFFSET: usize = COLOR_OFFSET + 1;
const FIXED_NODE_PREFIX: usize = ISNIL_OFFSET + 1;

const fn align_up(value: usize, alignment: usize) -> usize {
  (value + alignment - 1) & !(alignment - 1)
}

const fn min_usize(left: usize, right: usize) -> usize {
  if left < right {
    left
  } else {
    right
  }
}

/// The layout witness for the native MSVC node.  MSVC `Pack=8` caps a field's
/// alignment at eight; Rust's ordinary `repr(C)` does not, so the formula is
/// kept explicit instead of relying on a generic Rust node struct.
pub trait NativeNodeLayout<T> {
  const VALUE_OFFSET: usize;
  const NODE_SIZE: usize;
  const NODE_ALIGNMENT: usize;
  const ALLOCATION_ALIGNMENT: usize = NODE_ALLOCATION_ALIGNMENT;

  fn validate() -> Result<(), TreeError>;

  unsafe fn value_ptr(node: *mut u8) -> *mut T {
    // SAFETY: callers uphold the layout witness and node allocation contract.
    unsafe { node.add(Self::VALUE_OFFSET).cast() }
  }
}

/// The standard layout used by `RedBlackTree.Node` in the pinned source.
/// Values with an alignment greater than eight are rejected rather than being
/// silently placed at an address that is valid for Pack8 but invalid for Rust.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MsvcPack8Node<T>(PhantomData<fn() -> T>);

impl<T> NativeNodeLayout<T> for MsvcPack8Node<T> {
  const VALUE_OFFSET: usize = align_up(FIXED_NODE_PREFIX, min_usize(align_of::<T>(), 8));
  const NODE_SIZE: usize = align_up(Self::VALUE_OFFSET + size_of::<T>(), 8);
  const NODE_ALIGNMENT: usize = 8;

  fn validate() -> Result<(), TreeError> {
    if size_of::<T>() == 0 {
      return Err(TreeError::UnsupportedLayout(
        "zero-sized native values are not representable"
      ));
    }
    if align_of::<T>() > 8 {
      return Err(TreeError::UnsupportedLayout(
        "native Pack8 value alignment exceeds eight"
      ));
    }
    if Self::VALUE_OFFSET < FIXED_NODE_PREFIX || Self::NODE_SIZE < Self::VALUE_OFFSET + size_of::<T>() {
      return Err(TreeError::UnsupportedLayout("invalid node layout formula"));
    }
    Ok(())
  }
}

/// A layout-independent view of the two-field native tree header.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeTreeHeader {
  pub head: *mut u8,
  pub long_count: i64
}

impl NativeTreeHeader {
  pub const fn empty() -> Self {
    Self {
      head: ptr::null_mut(),
      long_count: 0
    }
  }
}

const _: () = assert!(size_of::<NativeTreeHeader>() == 16);
const _: () = assert!(align_of::<NativeTreeHeader>() == 8);
const _: () = assert!(offset_of!(NativeTreeHeader, head) == 0);
const _: () = assert!(offset_of!(NativeTreeHeader, long_count) == 8);

/// Stable offsets evidenced by the generated node fixtures and the pinned C#.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeNodeOffsets {
  pub left: usize,
  pub parent: usize,
  pub right: usize,
  pub color: usize,
  pub isnil: usize,
  pub value: usize
}

impl NativeNodeOffsets {
  pub const fn for_layout<T, L: NativeNodeLayout<T>>() -> Self {
    Self {
      left: LEFT_OFFSET,
      parent: PARENT_OFFSET,
      right: RIGHT_OFFSET,
      color: COLOR_OFFSET,
      isnil: ISNIL_OFFSET,
      value: L::VALUE_OFFSET
    }
  }
}

/// Red/black colors as stored by the source enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum NodeColor {
  Red = 0,
  Black = 1
}

impl NodeColor {
  fn from_raw(value: u8) -> Result<Self, TreeError> {
    match value {
      0 => Ok(Self::Red),
      1 => Ok(Self::Black),
      _ => Err(TreeError::InvalidNode("unknown node color"))
    }
  }
}

/// Errors returned by checked tree operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TreeError {
  InvalidHeader(&'static str),
  NullSentinel,
  InvalidNode(&'static str),
  InvalidCount,
  CycleDetected,
  TraversalLimit,
  ArithmeticOverflow,
  AllocationFailed { bytes: usize, alignment: usize },
  UnsupportedOperation(&'static str),
  UnsupportedLayout(&'static str)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InsertResult<T, L> {
  Inserted(TreeNode<T, L>),
  Existing(TreeNode<T, L>)
}

/// A non-owning handle to a validated node.  It carries provenance only as a
/// type marker; dereferencing it remains unsafe because native storage can be
/// invalidated by erase or by the game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TreeNode<T, L> {
  ptr: *mut u8,
  marker: PhantomData<fn() -> (T, L)>
}

impl<T, L> TreeNode<T, L> {
  fn new(ptr: *mut u8) -> Self {
    Self {
      ptr,
      marker: PhantomData
    }
  }

  pub fn as_ptr(self) -> *mut u8 {
    self.ptr
  }

  /// Read the node's initialized value under the caller's native-lifetime proof.
  pub unsafe fn value<'a>(self) -> &'a T
  where
    L: NativeNodeLayout<T>
  {
    // SAFETY: promised by this function's contract.
    unsafe { &*L::value_ptr(self.ptr) }
  }

  /// Mutably access a node value under the caller's exclusivity proof.
  pub unsafe fn value_mut<'a>(self) -> &'a mut T
  where
    L: NativeNodeLayout<T>
  {
    // SAFETY: promised by this function's contract.
    unsafe { &mut *L::value_ptr(self.ptr) }
  }
}

/// A borrowed native tree view.  It intentionally has no destructor.
pub struct NativeRedBlackTree<'a, T, K, L = MsvcPack8Node<T>>
where
  L: NativeNodeLayout<T>
{
  header: &'a mut NativeTreeHeader,
  marker: PhantomData<fn() -> (T, K, L)>
}

impl<'a, T, K, L> NativeRedBlackTree<'a, T, K, L>
where
  L: NativeNodeLayout<T>
{
  pub fn from_header(header: &'a mut NativeTreeHeader) -> Result<Self, TreeError> {
    L::validate()?;
    if header.long_count < 0 {
      return Err(TreeError::InvalidCount);
    }
    Ok(Self {
      header,
      marker: PhantomData
    })
  }

  /// Construct a view over a generated MSVC-compatible header.
  ///
  /// # Safety
  /// `header` must point to a live, writable header with the same two-field
  /// layout as [`NativeTreeHeader`].  The referenced allocation is borrowed.
  pub unsafe fn from_raw(header: *mut NativeTreeHeader) -> Result<Self, TreeError> {
    if header.is_null() {
      return Err(TreeError::InvalidHeader("null header"));
    }
    // SAFETY: required by this function's contract.
    unsafe { Self::from_header(&mut *header) }
  }

  pub fn header(&self) -> &NativeTreeHeader {
    self.header
  }
  pub fn header_mut(&mut self) -> &mut NativeTreeHeader {
    self.header
  }
  pub fn long_count(&self) -> Result<u64, TreeError> {
    u64::try_from(self.header.long_count).map_err(|_| TreeError::InvalidCount)
  }

  pub unsafe fn validate<E, F>(&self, extractor: &E, compare: &mut F) -> Result<(), TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    validate_header::<T, K, L, E, F>(self.header, extractor, compare)
  }

  pub unsafe fn lower_bound<E, F>(
    &self,
    key: &K,
    extractor: &E,
    compare: &mut F
  ) -> Result<Option<TreeNode<T, L>>, TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    self.bound(key, extractor, compare, false)
  }

  pub unsafe fn upper_bound<E, F>(
    &self,
    key: &K,
    extractor: &E,
    compare: &mut F
  ) -> Result<Option<TreeNode<T, L>>, TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    self.bound(key, extractor, compare, true)
  }

  pub unsafe fn equal_range<E, F>(
    &self,
    key: &K,
    extractor: &E,
    compare: &mut F
  ) -> Result<(Option<TreeNode<T, L>>, Option<TreeNode<T, L>>), TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    // The comparator is allowed to be stateful, so perform a single validated
    // traversal for each bound in source order.
    let lower = unsafe { self.lower_bound(key, extractor, compare)? };
    let upper = unsafe { self.upper_bound(key, extractor, compare)? };
    Ok((lower, upper))
  }

  unsafe fn bound<E, F>(
    &self,
    key: &K,
    extractor: &E,
    compare: &mut F,
    upper: bool
  ) -> Result<Option<TreeNode<T, L>>, TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    unsafe { validate_header::<T, K, L, E, F>(self.header, extractor, compare)? };
    let head = self.header.head;
    if head.is_null() {
      return Ok(None);
    }
    let mut node = read_ptr(head, PARENT_OFFSET);
    let mut result = ptr::null_mut();
    let limit = traversal_limit(self.header.long_count)?;
    let mut steps = 0usize;
    while node != head {
      if node.is_null() {
        return Err(TreeError::NullSentinel);
      }
      steps = steps.checked_add(1).ok_or(TreeError::ArithmeticOverflow)?;
      if steps > limit {
        return Err(TreeError::CycleDetected);
      }
      // SAFETY: validated live node.
      let node_key = unsafe { &*L::value_ptr(node) };
      let ordering = compare(key, extractor.extract_key(node_key));
      let take_left = if upper {
        ordering == Ordering::Less
      } else {
        ordering != Ordering::Greater
      };
      if take_left {
        result = node;
        node = read_ptr(node, LEFT_OFFSET);
      } else {
        node = read_ptr(node, RIGHT_OFFSET);
      }
    }
    Ok((!result.is_null()).then(|| TreeNode::new(result)))
  }

  pub unsafe fn iter(&self, reverse: bool) -> Result<TreeIterator<T, L>, TreeError> {
    self.validate_structure()?;
    Ok(TreeIterator {
      header: self.header as *const NativeTreeHeader,
      current: ptr::null_mut(),
      reverse,
      remaining: traversal_limit(self.header.long_count)?,
      marker: PhantomData
    })
  }

  pub unsafe fn insert_copy<A, O, E, F>(
    &mut self,
    key: &K,
    value: &T,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    compare: &mut F
  ) -> Result<InsertResult<T, L>, TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    if !ops.is_copyable() {
      return Err(TreeError::UnsupportedOperation("copy"));
    }
    unsafe {
      self.insert_uninitialized(key, allocator, ops, extractor, compare, |destination| {
        ops.construct_copy(value, destination)
      })
    }
  }

  pub unsafe fn insert_move<A, O, E, F>(
    &mut self,
    key: &K,
    value: &mut T,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    compare: &mut F
  ) -> Result<InsertResult<T, L>, TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    if !ops.is_movable() {
      return Err(TreeError::UnsupportedOperation("move"));
    }
    unsafe {
      self.insert_uninitialized(key, allocator, ops, extractor, compare, |destination| {
        ops.construct_move(value, destination)
      })
    }
  }

  unsafe fn insert_uninitialized<A, O, E, F, C>(
    &mut self,
    key: &K,
    allocator: &mut A,
    _ops: &O,
    extractor: &E,
    compare: &mut F,
    construct: C
  ) -> Result<InsertResult<T, L>, TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering,
    C: FnOnce(*mut T)
  {
    unsafe { validate_header::<T, K, L, E, F>(self.header, extractor, compare)? };
    let (mut parent, mut right, existing) = unsafe { self.find_location(key, extractor, compare)? };
    if let Some(node) = existing {
      return Ok(InsertResult::Existing(node));
    }
    let created_sentinel = self.header.head.is_null();
    if created_sentinel {
      let sentinel = unsafe { allocate_node::<T, L, A>(allocator, ptr::null_mut())? };
      self.header.head = sentinel;
    }
    if parent.is_null() {
      parent = self.header.head;
      right = true;
    }
    let node = match unsafe { allocate_node::<T, L, A>(allocator, self.header.head) } {
      Ok(node) => node,
      Err(error) => {
        // The sentinel was newly allocated above, but is not published as a
        // tree node until the first data-node allocation succeeds.
        if created_sentinel {
          let sentinel = self.header.head;
          self.header.head = ptr::null_mut();
          unsafe { allocator.deallocate(sentinel, L::NODE_SIZE, L::ALLOCATION_ALIGNMENT) };
        }
        return Err(error);
      }
    };
    // No header link has changed; a failed allocation therefore leaves the
    // entire tree untouched.  ElementOps callbacks are non-unwinding by contract.
    unsafe { construct(L::value_ptr(node)) };
    write_ptr(node, LEFT_OFFSET, self.header.head);
    write_ptr(node, PARENT_OFFSET, parent);
    write_ptr(node, RIGHT_OFFSET, self.header.head);
    write_u8(node, COLOR_OFFSET, NodeColor::Red as u8);
    write_u8(node, ISNIL_OFFSET, 0);
    unsafe { link_new_node(self.header, node, parent, right) };
    unsafe { insert_fixup::<T, L>(self.header, node) };
    Ok(InsertResult::Inserted(TreeNode::new(node)))
  }

  unsafe fn find_location<E, F>(
    &self,
    key: &K,
    extractor: &E,
    compare: &mut F
  ) -> Result<(*mut u8, bool, Option<TreeNode<T, L>>), TreeError>
  where
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    if self.header.head.is_null() {
      // The caller will allocate the sentinel before a node.  This branch is
      // represented by a null parent and is handled by ensure_head below.
      return Ok((ptr::null_mut(), true, None));
    }
    let head = self.header.head;
    let mut parent = head;
    let mut node = read_ptr(head, PARENT_OFFSET);
    let mut right = true;
    let limit = traversal_limit(self.header.long_count)?;
    let mut steps = 0usize;
    while node != head {
      steps += 1;
      if steps > limit {
        return Err(TreeError::CycleDetected);
      }
      parent = node;
      let node_key = unsafe { &*L::value_ptr(node) };
      match compare(key, extractor.extract_key(node_key)) {
        Ordering::Less => {
          right = false;
          node = read_ptr(node, LEFT_OFFSET);
        }
        Ordering::Equal => return Ok((parent, right, Some(TreeNode::new(parent)))),
        Ordering::Greater => {
          right = true;
          node = read_ptr(node, RIGHT_OFFSET);
        }
      }
    }
    Ok((parent, right, None))
  }

  pub unsafe fn erase<A, O>(&mut self, node: TreeNode<T, L>, allocator: &mut A, ops: &O) -> Result<(), TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>
  {
    if self.header.head.is_null() || node.ptr.is_null() || node.ptr == self.header.head {
      return Err(TreeError::InvalidNode("cannot erase sentinel or empty tree"));
    }
    unsafe { self.validate_structure()? };
    let limit = traversal_limit(self.header.long_count)?;
    if !unsafe { belongs_to_tree::<T, L>(self.header, node.ptr, limit) } {
      return Err(TreeError::InvalidNode("node is not a member of this tree"));
    }
    let removed = unsafe { erase_link::<T, L>(self.header, node.ptr)? };
    // The value is destroyed exactly once, after it has been unlinked.
    if ops.is_disposable() {
      unsafe { ops.destroy(L::value_ptr(removed)) };
    }
    unsafe { allocator.deallocate(removed, L::NODE_SIZE, L::ALLOCATION_ALIGNMENT) };
    Ok(())
  }

  /// Erase all values and the sentinel.  This is explicit and must be called
  /// once for an owned tree; borrowed game headers may instead be left alone.
  pub unsafe fn dispose<A, O>(&mut self, allocator: &mut A, ops: &O) -> Result<(), TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>
  {
    if self.header.head.is_null() {
      if self.header.long_count != 0 {
        return Err(TreeError::InvalidHeader("null head with nonzero count"));
      }
      return Ok(());
    }
    unsafe { self.validate_structure()? };
    let head = self.header.head;
    let limit = traversal_limit(self.header.long_count)?;
    unsafe { free_subtree::<T, L, A, O>(head, read_ptr(head, PARENT_OFFSET), limit, allocator, ops)? };
    unsafe { allocator.deallocate(head, L::NODE_SIZE, L::ALLOCATION_ALIGNMENT) };
    self.header.head = ptr::null_mut();
    self.header.long_count = 0;
    Ok(())
  }

  /// Source-compatible clear operation.  The pinned implementation releases
  /// the sentinel as part of `EraseHead`, so clear and dispose intentionally
  /// share the same explicit ownership boundary.
  pub unsafe fn clear<A, O>(&mut self, allocator: &mut A, ops: &O) -> Result<(), TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>
  {
    unsafe { self.dispose(allocator, ops) }
  }

  /// Expose the source rotations for callers that have a separately proven
  /// native insertion/deletion trace.  Rotations preserve node values and do
  /// not allocate or destroy resources.
  pub unsafe fn rotate_left(&mut self, node: TreeNode<T, L>) -> Result<(), TreeError> {
    unsafe { self.validate_structure()? };
    let limit = traversal_limit(self.header.long_count)?;
    if !unsafe { belongs_to_tree::<T, L>(self.header, node.ptr, limit) } {
      return Err(TreeError::InvalidNode("node is not a member of this tree"));
    }
    if read_ptr(node.ptr, RIGHT_OFFSET) == self.header.head {
      return Err(TreeError::InvalidNode("left rotation has no right child"));
    }
    unsafe { rotate_left(self.header, node.ptr) };
    Ok(())
  }

  pub unsafe fn rotate_right(&mut self, node: TreeNode<T, L>) -> Result<(), TreeError> {
    unsafe { self.validate_structure()? };
    let limit = traversal_limit(self.header.long_count)?;
    if !unsafe { belongs_to_tree::<T, L>(self.header, node.ptr, limit) } {
      return Err(TreeError::InvalidNode("node is not a member of this tree"));
    }
    if read_ptr(node.ptr, LEFT_OFFSET) == self.header.head {
      return Err(TreeError::InvalidNode("right rotation has no left child"));
    }
    unsafe { rotate_right(self.header, node.ptr) };
    Ok(())
  }

  /// Re-apply the canonical insertion fix-up to a newly linked red node.
  /// This is primarily useful to a native adapter that performs allocation and
  /// linking in separate phases; ordinary callers should use `insert_copy` or
  /// `insert_move`, which invoke it atomically.
  pub unsafe fn rebalance_after_insert(&mut self, node: TreeNode<T, L>) -> Result<(), TreeError> {
    unsafe { self.validate_structure()? };
    let limit = traversal_limit(self.header.long_count)?;
    if !unsafe { belongs_to_tree::<T, L>(self.header, node.ptr, limit) } {
      return Err(TreeError::InvalidNode("node is not a member of this tree"));
    }
    unsafe { insert_fixup::<T, L>(self.header, node.ptr) };
    Ok(())
  }

  pub unsafe fn copy_from<A, O, E, F>(
    &mut self,
    source: &Self,
    allocator: &mut A,
    ops: &O,
    extractor: &E,
    compare: &mut F
  ) -> Result<(), TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>,
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    if !ops.is_copyable() {
      return Err(TreeError::UnsupportedOperation("copy"));
    }
    if core::ptr::eq(self.header, source.header) {
      return Err(TreeError::InvalidHeader("copy aliases source"));
    }
    // Build off to the side.  Allocation failure cannot mutate the target.
    let mut temporary_header = NativeTreeHeader::empty();
    let mut temporary = NativeRedBlackTree::<T, K, L>::from_header(&mut temporary_header)?;
    let mut iter = unsafe { source.iter(false)? };
    while let Some(node) = iter.next() {
      let value = unsafe { node.value() };
      let key = extractor.extract_key(value);
      if let Err(error) = unsafe { temporary.insert_copy(key, value, allocator, ops, extractor, compare) } {
        let _ = unsafe { temporary.dispose(allocator, ops) };
        return Err(error);
      }
    }
    unsafe { self.dispose(allocator, ops)? };
    self.header.head = temporary_header.head;
    self.header.long_count = temporary_header.long_count;
    Ok(())
  }

  pub unsafe fn move_from(&mut self, source: &mut Self) -> Result<(), TreeError> {
    if core::ptr::eq(self.header, source.header) {
      return Err(TreeError::InvalidHeader("move aliases source"));
    }
    if !self.header.head.is_null() || self.header.long_count != 0 {
      return Err(TreeError::InvalidHeader(
        "move destination must be empty; dispose it first"
      ));
    }
    *self.header = *source.header;
    *source.header = NativeTreeHeader::empty();
    Ok(())
  }

  /// Move into a possibly non-empty destination, disposing its old owned
  /// nodes before transferring the source header.  The source is reset to an
  /// empty borrowed header and no destructor is run by the Rust type itself.
  pub unsafe fn move_from_with_allocator<A, O>(
    &mut self,
    source: &mut Self,
    allocator: &mut A,
    ops: &O
  ) -> Result<(), TreeError>
  where
    A: NativeAllocator,
    O: ElementOps<T>
  {
    if core::ptr::eq(self.header, source.header) {
      return Err(TreeError::InvalidHeader("move aliases source"));
    }
    unsafe { self.dispose(allocator, ops)? };
    *self.header = *source.header;
    *source.header = NativeTreeHeader::empty();
    Ok(())
  }

  pub unsafe fn swap(left: &mut Self, right: &mut Self) -> Result<(), TreeError> {
    if core::ptr::eq(left.header, right.header) {
      return Ok(());
    }
    core::mem::swap(left.header, right.header);
    Ok(())
  }

  pub unsafe fn validate_structure(&self) -> Result<(), TreeError> {
    validate_structure::<T, L>(self.header)
  }
}

pub struct TreeIterator<T, L> {
  header: *const NativeTreeHeader,
  current: *mut u8,
  reverse: bool,
  remaining: usize,
  marker: PhantomData<fn() -> (T, L)>
}

impl<T, L: NativeNodeLayout<T>> Iterator for TreeIterator<T, L> {
  type Item = TreeNode<T, L>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.remaining == 0 {
      return None;
    }
    self.remaining -= 1;
    // SAFETY: iterator construction validates the header and its lifetime is
    // an unsafe caller obligation.
    unsafe {
      let header = &*self.header;
      if header.head.is_null() {
        return None;
      }
      if self.current.is_null() {
        self.current = if self.reverse {
          read_ptr(header.head, RIGHT_OFFSET)
        } else {
          read_ptr(header.head, LEFT_OFFSET)
        };
      } else if self.current == header.head {
        return None;
      } else {
        self.current = if self.reverse {
          predecessor::<L>(self.current, header.head)
        } else {
          successor::<L>(self.current, header.head)
        };
      }
      if self.current.is_null() || self.current == header.head {
        None
      } else {
        Some(TreeNode::new(self.current))
      }
    }
  }
}

unsafe fn validate_header<T, K, L, E, F>(
  header: &NativeTreeHeader,
  extractor: &E,
  compare: &mut F
) -> Result<(), TreeError>
where
  L: NativeNodeLayout<T>,
  E: StaticKeyExtractor<T, K>,
  F: FnMut(&K, &K) -> Ordering
{
  validate_structure::<T, L>(header)?;
  if header.head.is_null() {
    return Ok(());
  }
  let root = read_ptr(header.head, PARENT_OFFSET);
  if root == header.head {
    return Ok(());
  }
  let limit = traversal_limit(header.long_count)?;
  let mut count = 0usize;
  unsafe fn visit<T, K, L, E, F>(
    node: *mut u8,
    head: *mut u8,
    parent: *mut u8,
    lower: Option<*mut u8>,
    upper: Option<*mut u8>,
    depth: usize,
    limit: usize,
    count: &mut usize,
    extractor: &E,
    compare: &mut F
  ) -> Result<usize, TreeError>
  where
    L: NativeNodeLayout<T>,
    E: StaticKeyExtractor<T, K>,
    F: FnMut(&K, &K) -> Ordering
  {
    if node == head {
      return Ok(1);
    }
    if node.is_null() {
      return Err(TreeError::NullSentinel);
    }
    if depth > limit {
      return Err(TreeError::CycleDetected);
    }
    *count = count.checked_add(1).ok_or(TreeError::ArithmeticOverflow)?;
    if *count > limit {
      return Err(TreeError::TraversalLimit);
    }
    if read_ptr(node, PARENT_OFFSET) != parent {
      return Err(TreeError::InvalidNode("parent link"));
    }
    if read_u8(node, ISNIL_OFFSET) != 0 {
      return Err(TreeError::InvalidNode("data node marked nil"));
    }
    let value = unsafe { &*L::value_ptr(node) };
    if let Some(bound) = lower {
      let bound_value = unsafe { &*L::value_ptr(bound) };
      if compare(extractor.extract_key(value), extractor.extract_key(bound_value)) != Ordering::Greater {
        return Err(TreeError::InvalidNode("ordering"));
      }
    }
    if let Some(bound) = upper {
      let bound_value = unsafe { &*L::value_ptr(bound) };
      if compare(extractor.extract_key(value), extractor.extract_key(bound_value)) != Ordering::Less {
        return Err(TreeError::InvalidNode("ordering"));
      }
    }
    let left = read_ptr(node, LEFT_OFFSET);
    let right = read_ptr(node, RIGHT_OFFSET);
    let left_black = unsafe {
      visit::<T, K, L, E, F>(
        left,
        head,
        node,
        lower,
        Some(node),
        depth + 1,
        limit,
        count,
        extractor,
        compare
      )?
    };
    let right_black = unsafe {
      visit::<T, K, L, E, F>(
        right,
        head,
        node,
        Some(node),
        upper,
        depth + 1,
        limit,
        count,
        extractor,
        compare
      )?
    };
    if left_black != right_black {
      return Err(TreeError::InvalidNode("black height"));
    }
    if read_u8(node, COLOR_OFFSET) == NodeColor::Red as u8 &&
      (read_u8(left, COLOR_OFFSET) == NodeColor::Red as u8 || read_u8(right, COLOR_OFFSET) == NodeColor::Red as u8)
    {
      return Err(TreeError::InvalidNode("red child"));
    }
    Ok(left_black + usize::from(read_u8(node, COLOR_OFFSET) == NodeColor::Black as u8))
  }
  let root_black = unsafe {
    visit::<T, K, L, E, F>(
      root,
      header.head,
      header.head,
      None,
      None,
      0,
      limit,
      &mut count,
      extractor,
      compare
    )?
  };
  if count != usize::try_from(header.long_count).map_err(|_| TreeError::InvalidCount)? {
    return Err(TreeError::InvalidCount);
  }
  if root_black == 0 || read_u8(root, COLOR_OFFSET) != NodeColor::Black as u8 {
    return Err(TreeError::InvalidNode("root color"));
  }
  Ok(())
}

unsafe fn validate_structure<T, L: NativeNodeLayout<T>>(header: &NativeTreeHeader) -> Result<(), TreeError> {
  L::validate()?;
  if header.long_count < 0 {
    return Err(TreeError::InvalidCount);
  }
  if header.head.is_null() {
    return if header.long_count == 0 {
      Ok(())
    } else {
      Err(TreeError::NullSentinel)
    };
  }
  let head = header.head;
  if read_u8(head, ISNIL_OFFSET) == 0 {
    return Err(TreeError::NullSentinel);
  }
  if NodeColor::from_raw(read_u8(head, COLOR_OFFSET))? != NodeColor::Black {
    return Err(TreeError::InvalidNode("sentinel color"));
  }
  if read_ptr(head, LEFT_OFFSET).is_null() ||
    read_ptr(head, PARENT_OFFSET).is_null() ||
    read_ptr(head, RIGHT_OFFSET).is_null()
  {
    return Err(TreeError::NullSentinel);
  }
  let count = usize::try_from(header.long_count).map_err(|_| TreeError::InvalidCount)?;
  let limit = count.checked_add(1).ok_or(TreeError::TraversalLimit)?;
  if count == 0 {
    if read_ptr(head, LEFT_OFFSET) != head ||
      read_ptr(head, PARENT_OFFSET) != head ||
      read_ptr(head, RIGHT_OFFSET) != head
    {
      return Err(TreeError::InvalidHeader("empty sentinel links"));
    }
    return Ok(());
  }
  let root = read_ptr(head, PARENT_OFFSET);
  if root == head || read_ptr(root, PARENT_OFFSET) != head {
    return Err(TreeError::InvalidHeader("root link"));
  }
  let mut node = read_ptr(head, LEFT_OFFSET);
  let mut previous: *mut u8 = ptr::null_mut();
  for _ in 0..count {
    if node.is_null() || node == head {
      return Err(TreeError::CycleDetected);
    }
    if read_u8(node, ISNIL_OFFSET) != 0 ||
      read_ptr(node, LEFT_OFFSET).is_null() ||
      read_ptr(node, RIGHT_OFFSET).is_null()
    {
      return Err(TreeError::InvalidNode("node fields"));
    }
    if let Some(prev) = (!previous.is_null()).then_some(previous) {
      if unsafe { predecessor_bounded::<L>(node, head, limit)? } != prev {
        return Err(TreeError::InvalidNode("parent traversal"));
      }
    }
    previous = node;
    node = unsafe { successor_bounded::<L>(node, head, limit)? };
  }
  if !node.is_null() && node != head {
    return Err(TreeError::TraversalLimit);
  }
  let _ = limit;
  Ok(())
}

unsafe fn allocate_node<T, L: NativeNodeLayout<T>, A: NativeAllocator>(
  allocator: &mut A,
  head: *mut u8
) -> Result<*mut u8, TreeError> {
  if head.is_null() {
    let pointer = unsafe { allocator.allocate(L::NODE_SIZE, L::ALLOCATION_ALIGNMENT) };
    if pointer.is_null() {
      return Err(TreeError::AllocationFailed {
        bytes: L::NODE_SIZE,
        alignment: L::ALLOCATION_ALIGNMENT
      });
    }
    write_ptr(pointer, LEFT_OFFSET, pointer);
    write_ptr(pointer, PARENT_OFFSET, pointer);
    write_ptr(pointer, RIGHT_OFFSET, pointer);
    write_u8(pointer, COLOR_OFFSET, NodeColor::Black as u8);
    write_u8(pointer, ISNIL_OFFSET, 1);
    return Ok(pointer);
  }
  let pointer = unsafe { allocator.allocate(L::NODE_SIZE, L::ALLOCATION_ALIGNMENT) };
  if pointer.is_null() {
    return Err(TreeError::AllocationFailed {
      bytes: L::NODE_SIZE,
      alignment: L::ALLOCATION_ALIGNMENT
    });
  }
  write_ptr(pointer, LEFT_OFFSET, head);
  write_ptr(pointer, PARENT_OFFSET, head);
  write_ptr(pointer, RIGHT_OFFSET, head);
  write_u8(pointer, COLOR_OFFSET, NodeColor::Red as u8);
  write_u8(pointer, ISNIL_OFFSET, 0);
  Ok(pointer)
}

unsafe fn link_new_node(header: &mut NativeTreeHeader, node: *mut u8, parent: *mut u8, right: bool) {
  if parent.is_null() {
    // A null head is replaced by the newly allocated node's sentinel by the
    // caller's allocation path; this path is never reached for a valid insert.
    return;
  }
  let head = header.head;
  if parent == head {
    write_ptr(head, LEFT_OFFSET, node);
    write_ptr(head, PARENT_OFFSET, node);
    write_ptr(head, RIGHT_OFFSET, node);
  } else if right {
    write_ptr(parent, RIGHT_OFFSET, node);
    if parent == read_ptr(head, RIGHT_OFFSET) {
      write_ptr(head, RIGHT_OFFSET, node);
    }
  } else {
    write_ptr(parent, LEFT_OFFSET, node);
    if parent == read_ptr(head, LEFT_OFFSET) {
      write_ptr(head, LEFT_OFFSET, node);
    }
  }
  header.long_count += 1;
}

unsafe fn insert_fixup<T, L: NativeNodeLayout<T>>(header: &mut NativeTreeHeader, mut node: *mut u8) {
  let head = header.head;
  while read_u8(read_ptr(node, PARENT_OFFSET), COLOR_OFFSET) == NodeColor::Red as u8 {
    let parent = read_ptr(node, PARENT_OFFSET);
    let grand = read_ptr(parent, PARENT_OFFSET);
    if parent == read_ptr(grand, LEFT_OFFSET) {
      let uncle = read_ptr(grand, RIGHT_OFFSET);
      if read_u8(uncle, COLOR_OFFSET) == NodeColor::Red as u8 {
        write_u8(parent, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(uncle, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(grand, COLOR_OFFSET, NodeColor::Red as u8);
        node = grand;
      } else {
        if node == read_ptr(parent, RIGHT_OFFSET) {
          node = parent;
          rotate_left(header, node);
        }
        write_u8(read_ptr(node, PARENT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(
          read_ptr(read_ptr(node, PARENT_OFFSET), PARENT_OFFSET),
          COLOR_OFFSET,
          NodeColor::Red as u8
        );
        rotate_right(header, read_ptr(read_ptr(node, PARENT_OFFSET), PARENT_OFFSET));
      }
    } else {
      let uncle = read_ptr(grand, LEFT_OFFSET);
      if read_u8(uncle, COLOR_OFFSET) == NodeColor::Red as u8 {
        write_u8(parent, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(uncle, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(grand, COLOR_OFFSET, NodeColor::Red as u8);
        node = grand;
      } else {
        if node == read_ptr(parent, LEFT_OFFSET) {
          node = parent;
          rotate_right(header, node);
        }
        write_u8(read_ptr(node, PARENT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(
          read_ptr(read_ptr(node, PARENT_OFFSET), PARENT_OFFSET),
          COLOR_OFFSET,
          NodeColor::Red as u8
        );
        rotate_left(header, read_ptr(read_ptr(node, PARENT_OFFSET), PARENT_OFFSET));
      }
    }
  }
  write_u8(read_ptr(head, PARENT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
}

unsafe fn rotate_left(header: &mut NativeTreeHeader, where_node: *mut u8) {
  let promote = read_ptr(where_node, RIGHT_OFFSET);
  write_ptr(where_node, RIGHT_OFFSET, read_ptr(promote, LEFT_OFFSET));
  if read_ptr(promote, LEFT_OFFSET) != header.head {
    write_ptr(read_ptr(promote, LEFT_OFFSET), PARENT_OFFSET, where_node);
  }
  write_ptr(promote, PARENT_OFFSET, read_ptr(where_node, PARENT_OFFSET));
  if where_node == read_ptr(header.head, PARENT_OFFSET) {
    write_ptr(header.head, PARENT_OFFSET, promote);
  } else if where_node == read_ptr(read_ptr(where_node, PARENT_OFFSET), LEFT_OFFSET) {
    write_ptr(read_ptr(where_node, PARENT_OFFSET), LEFT_OFFSET, promote);
  } else {
    write_ptr(read_ptr(where_node, PARENT_OFFSET), RIGHT_OFFSET, promote);
  }
  write_ptr(promote, LEFT_OFFSET, where_node);
  write_ptr(where_node, PARENT_OFFSET, promote);
}

unsafe fn rotate_right(header: &mut NativeTreeHeader, where_node: *mut u8) {
  let promote = read_ptr(where_node, LEFT_OFFSET);
  write_ptr(where_node, LEFT_OFFSET, read_ptr(promote, RIGHT_OFFSET));
  if read_ptr(promote, RIGHT_OFFSET) != header.head {
    write_ptr(read_ptr(promote, RIGHT_OFFSET), PARENT_OFFSET, where_node);
  }
  write_ptr(promote, PARENT_OFFSET, read_ptr(where_node, PARENT_OFFSET));
  if where_node == read_ptr(header.head, PARENT_OFFSET) {
    write_ptr(header.head, PARENT_OFFSET, promote);
  } else if where_node == read_ptr(read_ptr(where_node, PARENT_OFFSET), RIGHT_OFFSET) {
    write_ptr(read_ptr(where_node, PARENT_OFFSET), RIGHT_OFFSET, promote);
  } else {
    write_ptr(read_ptr(where_node, PARENT_OFFSET), LEFT_OFFSET, promote);
  }
  write_ptr(promote, RIGHT_OFFSET, where_node);
  write_ptr(where_node, PARENT_OFFSET, promote);
}

unsafe fn erase_link<T, L: NativeNodeLayout<T>>(
  header: &mut NativeTreeHeader,
  erased: *mut u8
) -> Result<*mut u8, TreeError> {
  let head = header.head;
  let mut pnode = erased;
  let fix_node;
  if read_ptr(pnode, LEFT_OFFSET) == head {
    fix_node = read_ptr(pnode, RIGHT_OFFSET);
  } else if read_ptr(pnode, RIGHT_OFFSET) == head {
    fix_node = read_ptr(pnode, LEFT_OFFSET);
  } else {
    pnode = successor::<L>(pnode, head);
    fix_node = read_ptr(pnode, RIGHT_OFFSET);
  }
  let parent;
  if pnode == erased {
    parent = read_ptr(erased, PARENT_OFFSET);
    if fix_node != head {
      write_ptr(fix_node, PARENT_OFFSET, parent);
    }
    if read_ptr(head, PARENT_OFFSET) == erased {
      write_ptr(head, PARENT_OFFSET, fix_node);
    } else if read_ptr(parent, LEFT_OFFSET) == erased {
      write_ptr(parent, LEFT_OFFSET, fix_node);
    } else {
      write_ptr(parent, RIGHT_OFFSET, fix_node);
    }
    if read_ptr(head, LEFT_OFFSET) == erased {
      write_ptr(
        head,
        LEFT_OFFSET,
        if fix_node == head { parent } else { minimum::<L>(fix_node, head) }
      );
    }
    if read_ptr(head, RIGHT_OFFSET) == erased {
      write_ptr(
        head,
        RIGHT_OFFSET,
        if fix_node == head { parent } else { maximum::<L>(fix_node, head) }
      );
    }
  } else {
    write_ptr(read_ptr(erased, LEFT_OFFSET), PARENT_OFFSET, pnode);
    write_ptr(pnode, LEFT_OFFSET, read_ptr(erased, LEFT_OFFSET));
    if pnode == read_ptr(erased, RIGHT_OFFSET) {
      parent = pnode;
    } else {
      parent = read_ptr(pnode, PARENT_OFFSET);
      if fix_node != head {
        write_ptr(fix_node, PARENT_OFFSET, parent);
      }
      write_ptr(parent, LEFT_OFFSET, fix_node);
      write_ptr(pnode, RIGHT_OFFSET, read_ptr(erased, RIGHT_OFFSET));
      write_ptr(read_ptr(erased, RIGHT_OFFSET), PARENT_OFFSET, pnode);
    }
    if read_ptr(head, PARENT_OFFSET) == erased {
      write_ptr(head, PARENT_OFFSET, pnode);
    } else if read_ptr(read_ptr(erased, PARENT_OFFSET), LEFT_OFFSET) == erased {
      write_ptr(read_ptr(erased, PARENT_OFFSET), LEFT_OFFSET, pnode);
    } else {
      write_ptr(read_ptr(erased, PARENT_OFFSET), RIGHT_OFFSET, pnode);
    }
    write_ptr(pnode, PARENT_OFFSET, read_ptr(erased, PARENT_OFFSET));
    if read_ptr(head, LEFT_OFFSET) == erased {
      write_ptr(head, LEFT_OFFSET, pnode);
    }
    if read_ptr(head, RIGHT_OFFSET) == erased {
      write_ptr(head, RIGHT_OFFSET, pnode);
    }
    let color = read_u8(erased, COLOR_OFFSET);
    write_u8(erased, COLOR_OFFSET, read_u8(pnode, COLOR_OFFSET));
    write_u8(pnode, COLOR_OFFSET, color);
  }
  if read_u8(erased, COLOR_OFFSET) == NodeColor::Black as u8 {
    erase_fixup(header, fix_node, parent);
  }
  header.long_count -= 1;
  Ok(erased)
}

unsafe fn erase_fixup(header: &mut NativeTreeHeader, mut node: *mut u8, mut parent: *mut u8) {
  let head = header.head;
  while node != read_ptr(head, PARENT_OFFSET) && read_u8(node, COLOR_OFFSET) == NodeColor::Black as u8 {
    if node == read_ptr(parent, LEFT_OFFSET) {
      let mut sibling = read_ptr(parent, RIGHT_OFFSET);
      if read_u8(sibling, COLOR_OFFSET) == NodeColor::Red as u8 {
        write_u8(sibling, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(parent, COLOR_OFFSET, NodeColor::Red as u8);
        rotate_left(header, parent);
        sibling = read_ptr(parent, RIGHT_OFFSET);
      }
      if read_u8(read_ptr(sibling, LEFT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8 &&
        read_u8(read_ptr(sibling, RIGHT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8
      {
        write_u8(sibling, COLOR_OFFSET, NodeColor::Red as u8);
        node = parent;
        parent = read_ptr(node, PARENT_OFFSET);
      } else {
        if read_u8(read_ptr(sibling, RIGHT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8 {
          write_u8(read_ptr(sibling, LEFT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
          write_u8(sibling, COLOR_OFFSET, NodeColor::Red as u8);
          rotate_right(header, sibling);
          sibling = read_ptr(parent, RIGHT_OFFSET);
        }
        write_u8(sibling, COLOR_OFFSET, read_u8(parent, COLOR_OFFSET));
        write_u8(parent, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(read_ptr(sibling, RIGHT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
        rotate_left(header, parent);
        break;
      }
    } else {
      let mut sibling = read_ptr(parent, LEFT_OFFSET);
      if read_u8(sibling, COLOR_OFFSET) == NodeColor::Red as u8 {
        write_u8(sibling, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(parent, COLOR_OFFSET, NodeColor::Red as u8);
        rotate_right(header, parent);
        sibling = read_ptr(parent, LEFT_OFFSET);
      }
      if read_u8(read_ptr(sibling, RIGHT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8 &&
        read_u8(read_ptr(sibling, LEFT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8
      {
        write_u8(sibling, COLOR_OFFSET, NodeColor::Red as u8);
        node = parent;
        parent = read_ptr(node, PARENT_OFFSET);
      } else {
        if read_u8(read_ptr(sibling, LEFT_OFFSET), COLOR_OFFSET) == NodeColor::Black as u8 {
          write_u8(read_ptr(sibling, RIGHT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
          write_u8(sibling, COLOR_OFFSET, NodeColor::Red as u8);
          rotate_left(header, sibling);
          sibling = read_ptr(parent, LEFT_OFFSET);
        }
        write_u8(sibling, COLOR_OFFSET, read_u8(parent, COLOR_OFFSET));
        write_u8(parent, COLOR_OFFSET, NodeColor::Black as u8);
        write_u8(read_ptr(sibling, LEFT_OFFSET), COLOR_OFFSET, NodeColor::Black as u8);
        rotate_right(header, parent);
        break;
      }
    }
  }
  write_u8(node, COLOR_OFFSET, NodeColor::Black as u8);
}

unsafe fn free_subtree<T, L: NativeNodeLayout<T>, A: NativeAllocator, O: ElementOps<T>>(
  head: *mut u8,
  root: *mut u8,
  limit: usize,
  allocator: &mut A,
  ops: &O
) -> Result<(), TreeError> {
  if root == head {
    return Ok(());
  }
  if limit == 0 {
    return Err(TreeError::TraversalLimit);
  }
  let left = read_ptr(root, LEFT_OFFSET);
  let right = read_ptr(root, RIGHT_OFFSET);
  unsafe {
    free_subtree::<T, L, A, O>(head, left, limit - 1, allocator, ops)?;
    free_subtree::<T, L, A, O>(head, right, limit - 1, allocator, ops)?;
    if ops.is_disposable() {
      ops.destroy(L::value_ptr(root));
    }
    allocator.deallocate(root, L::NODE_SIZE, L::ALLOCATION_ALIGNMENT);
  }
  Ok(())
}

unsafe fn belongs_to_tree<T, L: NativeNodeLayout<T>>(header: &NativeTreeHeader, node: *mut u8, limit: usize) -> bool {
  let mut current = node;
  for _ in 0..=limit {
    if current == header.head {
      return true;
    }
    if current.is_null() {
      return false;
    }
    current = read_ptr(current, PARENT_OFFSET);
  }
  false
}

unsafe fn successor<L>(node: *mut u8, head: *mut u8) -> *mut u8 {
  if read_ptr(node, RIGHT_OFFSET) != head {
    return minimum::<L>(read_ptr(node, RIGHT_OFFSET), head);
  }
  let mut current = node;
  let mut parent = read_ptr(current, PARENT_OFFSET);
  while parent != head && current == read_ptr(parent, RIGHT_OFFSET) {
    current = parent;
    parent = read_ptr(parent, PARENT_OFFSET);
  }
  parent
}

unsafe fn successor_bounded<L>(node: *mut u8, head: *mut u8, limit: usize) -> Result<*mut u8, TreeError> {
  if read_ptr(node, RIGHT_OFFSET) != head {
    return minimum_bounded::<L>(read_ptr(node, RIGHT_OFFSET), head, limit);
  }
  let mut current = node;
  let mut parent = read_ptr(current, PARENT_OFFSET);
  for _ in 0..=limit {
    if parent == head {
      return Ok(parent);
    }
    if current != read_ptr(parent, RIGHT_OFFSET) {
      return Ok(parent);
    }
    current = parent;
    parent = read_ptr(parent, PARENT_OFFSET);
  }
  Err(TreeError::CycleDetected)
}

unsafe fn predecessor<L>(node: *mut u8, head: *mut u8) -> *mut u8 {
  if read_ptr(node, LEFT_OFFSET) != head {
    return maximum::<L>(read_ptr(node, LEFT_OFFSET), head);
  }
  let mut current = node;
  let mut parent = read_ptr(current, PARENT_OFFSET);
  while parent != head && current == read_ptr(parent, LEFT_OFFSET) {
    current = parent;
    parent = read_ptr(parent, PARENT_OFFSET);
  }
  parent
}

unsafe fn predecessor_bounded<L>(node: *mut u8, head: *mut u8, limit: usize) -> Result<*mut u8, TreeError> {
  if read_ptr(node, LEFT_OFFSET) != head {
    return maximum_bounded::<L>(read_ptr(node, LEFT_OFFSET), head, limit);
  }
  let mut current = node;
  let mut parent = read_ptr(current, PARENT_OFFSET);
  for _ in 0..=limit {
    if parent == head {
      return Ok(parent);
    }
    if current != read_ptr(parent, LEFT_OFFSET) {
      return Ok(parent);
    }
    current = parent;
    parent = read_ptr(parent, PARENT_OFFSET);
  }
  Err(TreeError::CycleDetected)
}

unsafe fn minimum<L>(mut node: *mut u8, head: *mut u8) -> *mut u8 {
  while read_ptr(node, LEFT_OFFSET) != head {
    node = read_ptr(node, LEFT_OFFSET);
  }
  node
}
unsafe fn maximum<L>(mut node: *mut u8, head: *mut u8) -> *mut u8 {
  while read_ptr(node, RIGHT_OFFSET) != head {
    node = read_ptr(node, RIGHT_OFFSET);
  }
  node
}

unsafe fn minimum_bounded<L>(mut node: *mut u8, head: *mut u8, limit: usize) -> Result<*mut u8, TreeError> {
  for _ in 0..=limit {
    let left = read_ptr(node, LEFT_OFFSET);
    if left == head {
      return Ok(node);
    }
    if left.is_null() {
      return Err(TreeError::NullSentinel);
    }
    node = left;
  }
  Err(TreeError::CycleDetected)
}

unsafe fn maximum_bounded<L>(mut node: *mut u8, head: *mut u8, limit: usize) -> Result<*mut u8, TreeError> {
  for _ in 0..=limit {
    let right = read_ptr(node, RIGHT_OFFSET);
    if right == head {
      return Ok(node);
    }
    if right.is_null() {
      return Err(TreeError::NullSentinel);
    }
    node = right;
  }
  Err(TreeError::CycleDetected)
}

fn traversal_limit(count: i64) -> Result<usize, TreeError> {
  let count = usize::try_from(count).map_err(|_| TreeError::InvalidCount)?;
  count.checked_add(1).ok_or(TreeError::TraversalLimit)
}

unsafe fn read_ptr(base: *mut u8, offset: usize) -> *mut u8 {
  unsafe { ptr::read_unaligned(base.add(offset).cast()) }
}
unsafe fn write_ptr(base: *mut u8, offset: usize, value: *mut u8) {
  unsafe { ptr::write_unaligned(base.add(offset).cast(), value) }
}
unsafe fn read_u8(base: *mut u8, offset: usize) -> u8 {
  unsafe { ptr::read_unaligned(base.add(offset)) }
}
unsafe fn write_u8(base: *mut u8, offset: usize, value: u8) {
  unsafe { ptr::write_unaligned(base.add(offset), value) }
}
