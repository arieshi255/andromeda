use super::linked_list::StdList;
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
fn sentinel_insert_erase_and_dispose() {
  let ops = unsafe { TrivialElementOps::<u32>::new() };
  let mut allocator = TestAllocator;
  let mut list = StdList::new();
  unsafe {
    list.add_last_copy(&mut allocator, &ops, &10).unwrap();
    list.add_first_copy(&mut allocator, &ops, &5).unwrap();
    list.add_last_copy(&mut allocator, &ops, &20).unwrap();
    assert_eq!(list.len().unwrap(), 3);
    let first = list.first().unwrap();
    assert_eq!((*first).value, 5);
    list.erase(&mut allocator, &ops, first).unwrap();
    assert_eq!(list.len().unwrap(), 2);
    list.dispose(&mut allocator, &ops).unwrap();
  }
}

#[test]
fn allocator_identity_is_checked_before_splice() {
  let mut left: StdList<u32> = StdList::new();
  let mut right: StdList<u32> = StdList::new();
  let error = unsafe {
    left.splice_after(
      std::ptr::null_mut(),
      &mut right,
      std::ptr::null_mut(),
      std::ptr::null_mut(),
      1,
      2
    )
  };
  assert_eq!(error, Err(super::linked_list::ListError::AllocatorMismatch));
}
