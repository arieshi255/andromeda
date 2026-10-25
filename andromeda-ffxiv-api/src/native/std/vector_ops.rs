//! Explicit allocation and element-operation contracts for native containers.

use core::marker::PhantomData;
use core::ptr;

/// Allocation contract used by native containers.
///
/// Implementations must call the game's memory-space API (or an equivalent
/// test double), not Rust's global allocator.  `deallocate` receives the exact
/// byte count and alignment used by `allocate`.
///
/// # Safety
/// An implementation must return suitably aligned storage of the requested
/// size, or null.  It must not unwind from either callback.  A pointer may be
/// released only by the matching allocator with the exact size and alignment
/// supplied at allocation time.
pub unsafe trait NativeAllocator {
  /// Allocate `size` bytes with `alignment` alignment.  A null result means
  /// allocation failure.  `size` is always non-zero for a vector allocation.
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8;

  /// Release an allocation returned by this allocator.
  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize);
}

/// Operations for one native element type.
///
/// The vector deliberately does not infer these operations from `Copy` or
/// `Drop`.  Native records can have game-specific copy/move/destructor rules,
/// so callers select an operation table explicitly.  Move construction must
/// leave the source in a valid state for `destroy`; this is the contract used
/// by the upstream `StdOps<T>` implementation.
///
/// # Safety
/// Implementations must only read initialized values, construct into
/// suitably aligned uninitialized storage, and leave every moved-from source
/// valid for destruction.  Callbacks must not unwind.  The vector does not
/// catch panics or roll back a partially completed native operation.
pub unsafe trait ElementOps<T> {
  fn has_default(&self) -> bool {
    false
  }

  fn is_copyable(&self) -> bool {
    false
  }

  fn is_movable(&self) -> bool {
    false
  }

  fn is_disposable(&self) -> bool {
    false
  }

  /// Whether the element has an explicit native swap operation.
  ///
  /// Mutation algorithms never infer this capability from Rust `Copy` or
  /// `Clone`.  A swap may have to preserve native ownership invariants that a
  /// bytewise exchange cannot preserve.
  fn is_swappable(&self) -> bool {
    false
  }

  /// Whether an initialized slot can be replaced by an explicit copy
  /// assignment operation.
  fn is_copy_assignable(&self) -> bool {
    false
  }

  unsafe fn construct_default(&self, destination: *mut T);
  unsafe fn construct_copy(&self, source: *const T, destination: *mut T);
  unsafe fn construct_move(&self, source: *mut T, destination: *mut T);
  unsafe fn destroy(&self, value: *mut T);

  /// Copy a value into an already initialized destination, preserving the
  /// destination's native ownership rules.
  ///
  /// # Safety
  /// Both pointers must be initialized values governed by this operation
  /// table, and the callback must not unwind.
  unsafe fn assign_copy(&self, _source: *const T, _destination: *mut T) {
    panic!("ElementOps copy-assignment capability was not enabled")
  }

  /// Exchange two initialized elements in place.
  ///
  /// # Safety
  /// Both pointers must point to distinct initialized values governed by this
  /// operation table.  The callback must preserve ownership and must not
  /// unwind.
  unsafe fn swap(&self, _left: *mut T, _right: *mut T) {
    panic!("ElementOps swap capability was not enabled")
  }
}

/// Explicit opt-in operations for a trivially movable bytewise native record.
///
/// This is an adapter, not a blanket `ElementOps<T>` implementation.  It must
/// not be used for a type that owns a resource or needs a native destructor.
pub struct TrivialElementOps<T>(PhantomData<fn() -> T>);

impl<T> TrivialElementOps<T> {
  /// Opt into bytewise copy/move operations.
  ///
  /// # Safety
  /// `T` must be valid for bytewise duplication and movement, must not own a
  /// resource requiring destruction, and every bit pattern copied by this
  /// adapter must be a valid `T`.  This constructor does **not** grant a
  /// default/zero construction capability.
  pub const unsafe fn new() -> Self {
    Self(PhantomData)
  }
}

unsafe impl<T> ElementOps<T> for TrivialElementOps<T> {
  fn is_copyable(&self) -> bool {
    true
  }

  fn is_movable(&self) -> bool {
    true
  }

  fn is_swappable(&self) -> bool {
    true
  }

  fn is_copy_assignable(&self) -> bool {
    true
  }

  unsafe fn construct_default(&self, destination: *mut T) {
    let _ = destination;
    panic!("TrivialElementOps has no default/zero construction capability");
  }

  unsafe fn construct_copy(&self, source: *const T, destination: *mut T) {
    // SAFETY: the explicit adapter contract permits bytewise duplication.
    unsafe { ptr::copy_nonoverlapping(source, destination, 1) };
  }

  unsafe fn construct_move(&self, source: *mut T, destination: *mut T) {
    // SAFETY: the explicit adapter contract permits bytewise movement.
    unsafe { ptr::copy_nonoverlapping(source, destination, 1) };
  }

  unsafe fn destroy(&self, _value: *mut T) {}

  unsafe fn assign_copy(&self, source: *const T, destination: *mut T) {
    // SAFETY: the explicit adapter contract permits bytewise replacement.
    unsafe { ptr::copy_nonoverlapping(source, destination, 1) };
  }

  unsafe fn swap(&self, left: *mut T, right: *mut T) {
    // SAFETY: the explicit adapter contract permits bytewise exchange.
    unsafe { ptr::swap_nonoverlapping(left, right, 1) };
  }
}
