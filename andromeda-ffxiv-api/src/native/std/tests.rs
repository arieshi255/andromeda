use core::alloc::Layout;
use core::ptr;

use super::{ElementOps, NativeAllocator, StdVector, TrivialElementOps, VectorError};

#[derive(Default)]
struct CountingAllocator {
  allocations: usize,
  deallocations: usize,
  bytes: usize,
  fail: bool
}

unsafe impl NativeAllocator for CountingAllocator {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    if self.fail {
      return ptr::null_mut();
    }
    self.allocations += 1;
    self.bytes += size;
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { std::alloc::alloc(layout) }
  }

  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    self.deallocations += 1;
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { std::alloc::dealloc(pointer, layout) };
  }
}

/// A resource-owning record.  The raw resource is intentionally managed only
/// by RecordOps, so a mistaken bytewise copy would double-free it.
struct Record {
  value: u32,
  resource: *mut u32
}

struct RecordOps {
  destroyed_resources: core::cell::Cell<usize>,
  trace: core::cell::RefCell<Vec<&'static str>>
}

unsafe impl ElementOps<Record> for RecordOps {
  fn has_default(&self) -> bool {
    true
  }

  fn is_copyable(&self) -> bool {
    true
  }

  fn is_movable(&self) -> bool {
    true
  }

  fn is_disposable(&self) -> bool {
    true
  }

  unsafe fn construct_default(&self, destination: *mut Record) {
    unsafe {
      destination.write(Record {
        value: 0,
        resource: ptr::null_mut()
      });
    }
  }

  unsafe fn construct_copy(&self, source: *const Record, destination: *mut Record) {
    self.trace.borrow_mut().push("copy");
    let source = unsafe { &*source };
    let resource = if source.resource.is_null() {
      ptr::null_mut()
    } else {
      Box::into_raw(Box::new(unsafe { *source.resource }))
    };
    unsafe {
      destination.write(Record {
        value: source.value,
        resource
      });
    }
  }

  unsafe fn construct_move(&self, source: *mut Record, destination: *mut Record) {
    self.trace.borrow_mut().push("move");
    let source_value = unsafe { ptr::read(source) };
    unsafe {
      destination.write(source_value);
      source.write(Record {
        value: u32::MAX,
        resource: ptr::null_mut()
      });
    }
  }

  unsafe fn destroy(&self, value: *mut Record) {
    self.trace.borrow_mut().push("destroy");
    let value = unsafe { &mut *value };
    if !value.resource.is_null() {
      self.destroyed_resources.set(self.destroyed_resources.get() + 1);
      unsafe { drop(Box::from_raw(value.resource)) };
      value.resource = ptr::null_mut();
    }
  }
}

fn record_ops() -> RecordOps {
  RecordOps {
    destroyed_resources: core::cell::Cell::new(0),
    trace: core::cell::RefCell::new(Vec::new())
  }
}

fn new_record(value: u32) -> Record {
  Record {
    value,
    resource: Box::into_raw(Box::new(value))
  }
}

unsafe fn push_record(vector: &mut StdVector<Record>, allocator: &mut CountingAllocator, ops: &RecordOps, value: u32) {
  let mut source = new_record(value);
  unsafe { vector.push_copy(allocator, ops, &source).unwrap() };
  unsafe { ops.destroy(&mut source) };
}

unsafe fn values(vector: &StdVector<Record>) -> Vec<u32> {
  unsafe { vector.as_slice().unwrap().iter().map(|record| record.value).collect() }
}

#[test]
fn resource_owning_trace_matches_seeded_vec_model() {
  assert_eq!(
    core::mem::size_of::<StdVector<u32>>(),
    3 * core::mem::size_of::<usize>()
  );
  let mut allocator = CountingAllocator::default();
  let ops = record_ops();
  let mut vector = StdVector::<Record>::new();
  let mut model = Vec::new();

  unsafe { push_record(&mut vector, &mut allocator, &ops, 1) };
  model.push(1);
  assert_eq!(unsafe { values(&vector) }, model);
  unsafe { push_record(&mut vector, &mut allocator, &ops, 3) };
  model.push(3);
  assert_eq!(unsafe { values(&vector) }, model);
  let mut inserted = new_record(2);
  unsafe { vector.insert_copy(&mut allocator, &ops, 1, &inserted).unwrap() };
  unsafe { ops.destroy(&mut inserted) };
  model.insert(1, 2);
  assert_eq!(unsafe { values(&vector) }, model);

  unsafe { vector.erase(&ops, 1).unwrap() };
  model.remove(1);
  assert_eq!(unsafe { values(&vector) }, model);
  unsafe { vector.pop(&ops).unwrap() };
  model.pop();
  assert_eq!(unsafe { values(&vector) }, model);

  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };
  assert_eq!(ops.destroyed_resources.get(), 6);
  assert!(ops.trace.borrow().contains(&"copy"));
  assert!(ops.trace.borrow().contains(&"move"));
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn empty_slices_and_invalid_pointer_layouts_are_checked() {
  let mut empty = StdVector::<u32>::new();
  assert!(unsafe { empty.as_slice().unwrap() }.is_empty());
  assert!(unsafe { empty.as_mut_slice().unwrap() }.is_empty());

  let misaligned = unsafe { StdVector::<u32>::from_raw_parts(1 as *mut u32, 1 as *mut u32, 1 as *mut u32) };
  assert_eq!(misaligned.len(), Err(VectorError::InvalidLayout));

  let oversized = unsafe {
    StdVector::<u8>::from_raw_parts(
      0x1000 as *mut u8,
      0x1000 as *mut u8,
      (0x1000usize + isize::MAX as usize + 1) as *mut u8
    )
  };
  assert_eq!(oversized.capacity(), Err(VectorError::InvalidLayout));

  let mut zst = StdVector::<()>::new();
  let mut allocator = CountingAllocator::default();
  let ops = unsafe { TrivialElementOps::<()>::new() };
  assert_eq!(
    unsafe { zst.reserve(&mut allocator, &ops, 1) },
    Err(VectorError::InvalidLayout)
  );
  assert_eq!(allocator.allocations, 0);
}

#[test]
fn failure_and_unsupported_move_leave_storage_unchanged() {
  let mut allocator = CountingAllocator::default();
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  let mut vector = StdVector::<u32>::new();
  unsafe { vector.push_copy(&mut allocator, &ops, &7).unwrap() };
  let snapshot = (vector.first, vector.last, vector.end);
  allocator.fail = true;
  assert!(matches!(
    unsafe { vector.reserve(&mut allocator, &ops, 100) },
    Err(VectorError::AllocationFailed { .. })
  ));
  assert_eq!((vector.first, vector.last, vector.end), snapshot);
  assert_eq!(unsafe { vector.as_slice().unwrap() }, &[7]);
  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };

  let mut allocator = CountingAllocator::default();
  let ops = NoMoveOps;
  let mut no_move = StdVector::<u32>::new();
  unsafe { no_move.resize_default(&mut allocator, &ops, 2).unwrap() };
  unsafe { no_move.as_mut_slice().unwrap().copy_from_slice(&[10, 20]) };
  let before = unsafe { no_move.as_slice().unwrap().to_vec() };
  assert_eq!(
    unsafe { no_move.insert_copy(&mut allocator, &ops, 1, &99) },
    Err(VectorError::UnsupportedOperation("move"))
  );
  assert_eq!(unsafe { no_move.as_slice().unwrap() }, before.as_slice());
  unsafe { no_move.dispose(&mut allocator, &ops).unwrap() };
}

struct NoMoveOps;

unsafe impl ElementOps<u32> for NoMoveOps {
  fn has_default(&self) -> bool {
    true
  }
  fn is_copyable(&self) -> bool {
    true
  }
  fn is_movable(&self) -> bool {
    false
  }
  unsafe fn construct_default(&self, destination: *mut u32) {
    unsafe { destination.write(0) };
  }
  unsafe fn construct_copy(&self, source: *const u32, destination: *mut u32) {
    unsafe { destination.write(*source) };
  }
  unsafe fn construct_move(&self, _source: *mut u32, _destination: *mut u32) {
    panic!("move callback must not be reached when capability is disabled");
  }
  unsafe fn destroy(&self, _value: *mut u32) {}
}

#[test]
fn trivial_ops_require_unsafe_opt_in_and_do_not_claim_zero_default() {
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  assert!(!ops.has_default());
  assert!(ops.is_copyable());
}
