use super::deque::StdDeque;
use crate::native::std::{NativeAllocator, TrivialElementOps};

struct TestAllocator;

unsafe impl NativeAllocator for TestAllocator {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    std::alloc::alloc(std::alloc::Layout::from_size_align(size, alignment).unwrap())
  }
  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    std::alloc::dealloc(pointer, std::alloc::Layout::from_size_align(size, alignment).unwrap())
  }
}

#[test]
fn segmented_wraparound_preserves_order() {
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  let mut allocator = TestAllocator;
  let mut deque = StdDeque::new();
  unsafe {
    for value in 0..40 {
      deque.push_back_copy(&mut allocator, &ops, &value).unwrap();
    }
    for _ in 0..17 {
      deque.pop_back(&ops).unwrap();
    }
    for value in 100..130 {
      deque.push_front_copy(&mut allocator, &ops, &value).unwrap();
    }
    assert_eq!(deque.len().unwrap(), 53);
    assert_eq!(*deque.get(0).unwrap(), 129);
    assert_eq!(*deque.get(52).unwrap(), 22);
    deque.dispose(&mut allocator, &ops).unwrap();
  }
}

#[test]
fn block_formula_rejects_zst() {
  assert_eq!(
    StdDeque::<()>::block_size(),
    Err(super::deque::DequeError::InvalidLayout)
  );
  assert_eq!(StdDeque::<u8>::block_size().unwrap(), 16);
  assert_eq!(StdDeque::<u64>::block_size().unwrap(), 2);
}
