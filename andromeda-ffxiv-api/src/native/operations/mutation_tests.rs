use core::alloc::Layout;
use core::cell::Cell;
use core::ptr;

use super::mutation::Mutation;
use crate::native::std::{ElementOps, NativeAllocator, StdVector, TrivialElementOps, VectorError};

#[derive(Default)]
struct CountingAllocator {
  allocations: usize,
  deallocations: usize,
  fail: bool
}

unsafe impl NativeAllocator for CountingAllocator {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    if self.fail {
      return ptr::null_mut();
    }
    self.allocations += 1;
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { std::alloc::alloc(layout) }
  }

  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    self.deallocations += 1;
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { std::alloc::dealloc(pointer, layout) };
  }
}

fn values(vector: &StdVector<u32>) -> Vec<u32> {
  unsafe { vector.as_slice().unwrap().to_vec() }
}

#[test]
fn seeded_native_trace_matches_vec_for_fill_reverse_swap_sort_insert_and_remove() {
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  let mut allocator = CountingAllocator::default();
  let mut vector = StdVector::<u32>::new();
  let mut model = Vec::new();

  for value in [7, 2, 9, 2, 5, 1, 8, 3] {
    unsafe { vector.push_copy(&mut allocator, &ops, &value).unwrap() };
    model.push(value);
  }
  unsafe { Mutation::fill(&mut vector, &ops, 2, 2, &6).unwrap() };
  model[2..4].fill(6);
  assert_eq!(values(&vector), model);

  unsafe { Mutation::reverse_range(&mut vector, &ops, 1, 5).unwrap() };
  model[1..6].reverse();
  assert_eq!(values(&vector), model);

  unsafe { Mutation::swap(&mut vector, &ops, 0, 7).unwrap() };
  model.swap(0, 7);
  assert_eq!(values(&vector), model);

  unsafe { Mutation::sort_by(&mut vector, &ops, 1, 6, |left, right| left.cmp(right)).unwrap() };
  model[1..7].sort();
  assert_eq!(values(&vector), model);

  unsafe { vector.insert_range_copy(&mut allocator, &ops, 3, &[11, 12]).unwrap() };
  model.splice(3..3, [11, 12]);
  assert_eq!(values(&vector), model);

  let removed = unsafe { Mutation::remove_all_by(&mut vector, &ops, |value| *value == 6 || *value == 11).unwrap() };
  model.retain(|value| *value != 6 && *value != 11);
  assert_eq!(removed, 3);
  assert_eq!(values(&vector), model);

  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };
  assert_eq!(allocator.allocations, allocator.deallocations);

  let mut large = StdVector::<u32>::new();
  let mut large_model = Vec::new();
  for index in 0..128u32 {
    let value = (index.wrapping_mul(37).wrapping_add(11)) % 101;
    unsafe { large.push_copy(&mut allocator, &ops, &value).unwrap() };
    large_model.push(value);
  }
  unsafe { Mutation::sort_by(&mut large, &ops, 0, 128, |left, right| left.cmp(right)).unwrap() };
  large_model.sort();
  assert_eq!(values(&large), large_model);
  unsafe { large.dispose(&mut allocator, &ops).unwrap() };
}

#[test]
fn allocation_failure_and_disabled_capabilities_do_not_write_native_storage() {
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  let mut allocator = CountingAllocator::default();
  let mut vector = StdVector::<u32>::new();
  for value in [1, 2, 3] {
    unsafe { vector.push_copy(&mut allocator, &ops, &value).unwrap() };
  }
  let before = (vector.first, vector.last, vector.end, values(&vector));
  allocator.fail = true;
  assert!(matches!(
    unsafe { vector.insert_range_copy(&mut allocator, &ops, 1, &[8, 9, 10]) },
    Err(VectorError::AllocationFailed { .. })
  ));
  assert_eq!((vector.first, vector.last, vector.end, values(&vector)), before);

  let no_swap = NoSwapOps;
  assert_eq!(
    unsafe { Mutation::reverse(&mut vector, &no_swap) },
    Err(VectorError::UnsupportedOperation("swap"))
  );
  assert_eq!(values(&vector), before.3);
  allocator.fail = false;
  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };
}

#[test]
fn remove_all_nonmovable_preflights_to_a_suffix_without_partial_mutation() {
  let ops = NoMoveOps;
  let mut allocator = CountingAllocator::default();
  let mut vector = StdVector::<u32>::new();
  unsafe { vector.resize_default(&mut allocator, &ops, 4).unwrap() };
  unsafe { vector.as_mut_slice().unwrap().copy_from_slice(&[1, 2, 3, 3]) };

  assert_eq!(
    unsafe { Mutation::remove_all_by(&mut vector, &ops, |value| *value == 2) },
    Err(VectorError::UnsupportedOperation("move"))
  );
  assert_eq!(values(&vector), vec![1, 2, 3, 3]);
  assert_eq!(
    unsafe { Mutation::remove_all_by(&mut vector, &ops, |value| *value == 3) },
    Ok(2)
  );
  assert_eq!(values(&vector), vec![1, 2]);
  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };
}

#[test]
fn resource_owning_elements_use_explicit_swap_assignment_and_destroy_once() {
  let ops = ResourceOps::default();
  let mut allocator = CountingAllocator::default();
  let mut vector = StdVector::<Resource>::new();
  for value in [4, 1, 3, 2] {
    let mut source = Resource::new(value);
    ops.live.set(ops.live.get() + 1);
    unsafe { vector.push_copy(&mut allocator, &ops, &source).unwrap() };
    unsafe { ops.destroy(&mut source) };
  }
  unsafe { Mutation::sort_by(&mut vector, &ops, 0, 4, |left, right| left.value.cmp(&right.value)).unwrap() };
  let replacement = Resource::new(9);
  ops.live.set(ops.live.get() + 1);
  unsafe { Mutation::fill(&mut vector, &ops, 1, 1, &replacement).unwrap() };
  unsafe { ops.destroy(&replacement as *const Resource as *mut Resource) };
  assert_eq!(
    unsafe {
      vector
        .as_slice()
        .unwrap()
        .iter()
        .map(|item| item.value)
        .collect::<Vec<_>>()
    },
    vec![1, 9, 3, 4]
  );
  unsafe { vector.dispose(&mut allocator, &ops).unwrap() };
  assert_eq!(allocator.allocations, allocator.deallocations);
  assert_eq!(ops.live.get(), 0);
  assert!(ops.moves.get() > 0);
}

struct NoSwapOps;

unsafe impl ElementOps<u32> for NoSwapOps {
  fn is_copyable(&self) -> bool {
    true
  }

  fn is_movable(&self) -> bool {
    true
  }

  fn is_copy_assignable(&self) -> bool {
    true
  }

  unsafe fn construct_default(&self, destination: *mut u32) {
    unsafe { destination.write(0) };
  }

  unsafe fn construct_copy(&self, source: *const u32, destination: *mut u32) {
    unsafe { destination.write(*source) };
  }

  unsafe fn construct_move(&self, source: *mut u32, destination: *mut u32) {
    unsafe { destination.write(ptr::read(source)) };
  }

  unsafe fn destroy(&self, _value: *mut u32) {}

  unsafe fn assign_copy(&self, source: *const u32, destination: *mut u32) {
    unsafe { destination.write(*source) };
  }
}

struct NoMoveOps;

unsafe impl ElementOps<u32> for NoMoveOps {
  fn has_default(&self) -> bool {
    true
  }

  fn is_copyable(&self) -> bool {
    true
  }

  fn is_copy_assignable(&self) -> bool {
    true
  }

  unsafe fn construct_default(&self, destination: *mut u32) {
    unsafe { destination.write(0) };
  }

  unsafe fn construct_copy(&self, source: *const u32, destination: *mut u32) {
    unsafe { destination.write(*source) };
  }

  unsafe fn construct_move(&self, _source: *mut u32, _destination: *mut u32) {
    panic!("move callback reached")
  }

  unsafe fn destroy(&self, _value: *mut u32) {}
}

struct Resource {
  value: u32,
  resource: *mut u32
}

impl Resource {
  fn new(value: u32) -> Self {
    Self {
      value,
      resource: Box::into_raw(Box::new(value))
    }
  }
}

#[derive(Default)]
struct ResourceOps {
  live: Cell<usize>,
  moves: Cell<usize>
}

unsafe impl ElementOps<Resource> for ResourceOps {
  fn has_default(&self) -> bool {
    false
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

  fn is_swappable(&self) -> bool {
    true
  }

  fn is_copy_assignable(&self) -> bool {
    true
  }

  unsafe fn construct_default(&self, _destination: *mut Resource) {
    panic!("default callback not used")
  }

  unsafe fn construct_copy(&self, source: *const Resource, destination: *mut Resource) {
    let source = unsafe { &*source };
    unsafe {
      destination.write(Resource::new(source.value));
    }
    self.live.set(self.live.get() + 1);
  }

  unsafe fn construct_move(&self, source: *mut Resource, destination: *mut Resource) {
    unsafe { destination.write(ptr::read(source)) };
    unsafe {
      source.write(Resource {
        value: u32::MAX,
        resource: ptr::null_mut()
      })
    };
    self.moves.set(self.moves.get() + 1);
  }

  unsafe fn destroy(&self, value: *mut Resource) {
    let value = unsafe { &mut *value };
    if !value.resource.is_null() {
      unsafe { drop(Box::from_raw(value.resource)) };
      value.resource = ptr::null_mut();
      self.live.set(self.live.get() - 1);
    }
  }

  unsafe fn assign_copy(&self, source: *const Resource, destination: *mut Resource) {
    unsafe { self.destroy(destination) };
    unsafe { self.construct_copy(source, destination) };
  }

  unsafe fn swap(&self, left: *mut Resource, right: *mut Resource) {
    std::mem::swap(unsafe { &mut *left }, unsafe { &mut *right });
  }
}
