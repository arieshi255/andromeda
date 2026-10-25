use super::tree::{MsvcPack8Node, NativeNodeLayout, NativeRedBlackTree, NativeTreeHeader, TreeError};
use crate::native::operations::key_policy::StaticKeyExtractor;
use crate::native::std::{ElementOps, NativeAllocator, TrivialElementOps};
use core::{alloc::Layout, cell::Cell, cmp::Ordering, ptr};

struct Alloc {
  allocations: usize,
  deallocations: usize,
  fail: bool
}
unsafe impl NativeAllocator for Alloc {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    if self.fail {
      return ptr::null_mut();
    }
    self.allocations += 1;
    unsafe { std::alloc::alloc(Layout::from_size_align(size, alignment).unwrap()) }
  }
  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    self.deallocations += 1;
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(size, alignment).unwrap()) }
  }
}

fn ops() -> TrivialElementOps<u32> {
  unsafe { TrivialElementOps::new() }
}
fn cmp(left: &u32, right: &u32) -> Ordering {
  left.cmp(right)
}

#[test]
fn pinned_pack8_formula_matches_node_witnesses() {
  assert_eq!(<MsvcPack8Node<u8> as NativeNodeLayout<u8>>::VALUE_OFFSET, 26);
  assert_eq!(<MsvcPack8Node<u8> as NativeNodeLayout<u8>>::NODE_SIZE, 32);
  assert_eq!(<MsvcPack8Node<u16> as NativeNodeLayout<u16>>::VALUE_OFFSET, 26);
  assert_eq!(<MsvcPack8Node<u32> as NativeNodeLayout<u32>>::VALUE_OFFSET, 28);
  assert_eq!(<MsvcPack8Node<u64> as NativeNodeLayout<u64>>::VALUE_OFFSET, 32);
  assert_eq!(<MsvcPack8Node<u64> as NativeNodeLayout<u64>>::NODE_SIZE, 40);
}

#[test]
fn multi_seed_trace_preserves_order_and_black_height() {
  for seed in 0..32u32 {
    let mut header = NativeTreeHeader::empty();
    let mut tree = NativeRedBlackTree::<u32, u32>::from_header(&mut header).unwrap();
    let mut allocator = Alloc {
      allocations: 0,
      deallocations: 0,
      fail: false
    };
    let element_ops = ops();
    let mut values = Vec::new();
    for i in 0..64u32 {
      let value = ((i.wrapping_mul(37)).wrapping_add(seed * 11)) % 97;
      let _ = unsafe {
        tree.insert_copy(
          &value,
          &value,
          &mut allocator,
          &element_ops,
          &crate::native::operations::key_policy::DefaultKeyExtractor,
          &mut cmp
        )
      };
      values.push(value);
    }
    values.sort_unstable();
    values.dedup();
    unsafe {
      tree
        .validate(&crate::native::operations::key_policy::DefaultKeyExtractor, &mut cmp)
        .unwrap();
    }
    let actual: Vec<u32> = unsafe { tree.iter(false).unwrap() }
      .map(|node| unsafe { *node.value() })
      .collect();
    assert_eq!(actual, values);
    unsafe {
      tree.dispose(&mut allocator, &element_ops).unwrap();
    }
    assert_eq!(allocator.allocations, allocator.deallocations);
  }
}

#[test]
fn bounds_and_allocation_failure_do_not_mutate_header() {
  let mut header = NativeTreeHeader::empty();
  let mut tree = NativeRedBlackTree::<u32, u32>::from_header(&mut header).unwrap();
  let element_ops = ops();
  let mut allocator = Alloc {
    allocations: 0,
    deallocations: 0,
    fail: true
  };
  let result = unsafe {
    tree.insert_copy(
      &4,
      &4,
      &mut allocator,
      &element_ops,
      &crate::native::operations::key_policy::DefaultKeyExtractor,
      &mut cmp
    )
  };
  assert_eq!(
    result,
    Err(TreeError::AllocationFailed {
      bytes: 32,
      alignment: 16
    })
  );
  assert_eq!(tree.header().head, ptr::null_mut());
  assert_eq!(tree.long_count().unwrap(), 0);
}

#[test]
fn duplicate_insert_and_erase_destroy_once() {
  let mut header = NativeTreeHeader::empty();
  let mut tree = NativeRedBlackTree::<u32, u32>::from_header(&mut header).unwrap();
  let element_ops = ops();
  let mut allocator = Alloc {
    allocations: 0,
    deallocations: 0,
    fail: false
  };
  unsafe {
    tree
      .insert_copy(
        &7,
        &7,
        &mut allocator,
        &element_ops,
        &crate::native::operations::key_policy::DefaultKeyExtractor,
        &mut cmp
      )
      .unwrap();
  }
  let duplicate = unsafe {
    tree
      .insert_copy(
        &7,
        &7,
        &mut allocator,
        &element_ops,
        &crate::native::operations::key_policy::DefaultKeyExtractor,
        &mut cmp
      )
      .unwrap()
  };
  assert!(matches!(duplicate, super::tree::InsertResult::Existing(_)));
  let node = unsafe {
    tree
      .lower_bound(
        &7,
        &crate::native::operations::key_policy::DefaultKeyExtractor,
        &mut cmp
      )
      .unwrap()
      .unwrap()
  };
  unsafe {
    tree.erase(node, &mut allocator, &element_ops).unwrap();
  }
  assert_eq!(tree.long_count().unwrap(), 0);
  unsafe {
    tree.dispose(&mut allocator, &element_ops).unwrap();
  }
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn erase_trace_preserves_order_and_invariants() {
  for seed in 0..16u32 {
    let mut header = NativeTreeHeader::empty();
    let mut tree = NativeRedBlackTree::<u32, u32>::from_header(&mut header).unwrap();
    let element_ops = ops();
    let mut allocator = Alloc {
      allocations: 0,
      deallocations: 0,
      fail: false
    };
    for value in 0..48u32 {
      let value = (value * 19 + seed * 7) % 71;
      unsafe {
        tree
          .insert_copy(
            &value,
            &value,
            &mut allocator,
            &element_ops,
            &crate::native::operations::key_policy::DefaultKeyExtractor,
            &mut cmp
          )
          .unwrap();
      }
    }
    let mut removal = (0..71u32).collect::<Vec<_>>();
    removal.sort_by_key(|value| (value.wrapping_mul(29) + seed * 13) % 71);
    for key in removal {
      let node = unsafe {
        tree
          .lower_bound(
            &key,
            &crate::native::operations::key_policy::DefaultKeyExtractor,
            &mut cmp
          )
          .unwrap()
      };
      if let Some(node) = node {
        unsafe {
          tree.erase(node, &mut allocator, &element_ops).unwrap();
        }
        unsafe {
          tree
            .validate(&crate::native::operations::key_policy::DefaultKeyExtractor, &mut cmp)
            .unwrap();
        }
      }
    }
    unsafe {
      tree.dispose(&mut allocator, &element_ops).unwrap();
    }
    assert_eq!(allocator.allocations, allocator.deallocations);
  }
}

struct Resource {
  key: u32,
  resource: *mut u32
}

struct ResourceKey;
impl StaticKeyExtractor<Resource, u32> for ResourceKey {
  fn extract_key<'a>(&self, value: &'a Resource) -> &'a u32 {
    &value.key
  }
}

struct ResourceOps {
  destroyed: Cell<usize>
}

unsafe impl ElementOps<Resource> for ResourceOps {
  fn is_copyable(&self) -> bool {
    true
  }
  fn is_movable(&self) -> bool {
    true
  }
  fn is_disposable(&self) -> bool {
    true
  }
  unsafe fn construct_default(&self, destination: *mut Resource) {
    unsafe {
      destination.write(Resource {
        key: 0,
        resource: ptr::null_mut()
      })
    };
  }
  unsafe fn construct_copy(&self, source: *const Resource, destination: *mut Resource) {
    let source = unsafe { &*source };
    let resource = Box::into_raw(Box::new(source.key));
    unsafe {
      destination.write(Resource {
        key: source.key,
        resource
      })
    };
  }
  unsafe fn construct_move(&self, source: *mut Resource, destination: *mut Resource) {
    let value = unsafe { ptr::read(source) };
    unsafe {
      destination.write(value);
      source.write(Resource {
        key: u32::MAX,
        resource: ptr::null_mut()
      });
    }
  }
  unsafe fn destroy(&self, value: *mut Resource) {
    let value = unsafe { &mut *value };
    if !value.resource.is_null() {
      self.destroyed.set(self.destroyed.get() + 1);
      unsafe { drop(Box::from_raw(value.resource)) };
      value.resource = ptr::null_mut();
    }
  }
}

#[test]
fn resource_owning_values_are_destroyed_once() {
  let mut header = NativeTreeHeader::empty();
  let mut tree = NativeRedBlackTree::<Resource, u32>::from_header(&mut header).unwrap();
  let mut allocator = Alloc {
    allocations: 0,
    deallocations: 0,
    fail: false
  };
  let element_ops = ResourceOps {
    destroyed: Cell::new(0)
  };
  let extractor = ResourceKey;
  for key in [9, 2, 14, 5] {
    let source = Resource {
      key,
      resource: ptr::null_mut()
    };
    unsafe {
      tree
        .insert_copy(&key, &source, &mut allocator, &element_ops, &extractor, &mut cmp)
        .unwrap();
    }
  }
  let node = unsafe { tree.lower_bound(&5, &extractor, &mut cmp).unwrap().unwrap() };
  unsafe { tree.erase(node, &mut allocator, &element_ops).unwrap() };
  assert_eq!(element_ops.destroyed.get(), 1);
  unsafe { tree.dispose(&mut allocator, &element_ops).unwrap() };
  assert_eq!(element_ops.destroyed.get(), 4);
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn invalid_headers_fail_closed_before_native_mutation() {
  let mut negative = NativeTreeHeader {
    head: ptr::null_mut(),
    long_count: -1
  };
  assert!(matches!(
    NativeRedBlackTree::<u32, u32>::from_header(&mut negative),
    Err(TreeError::InvalidCount)
  ));

  let mut missing_sentinel = NativeTreeHeader {
    head: ptr::null_mut(),
    long_count: 1
  };
  let tree = NativeRedBlackTree::<u32, u32>::from_header(&mut missing_sentinel).unwrap();
  let mut compare = cmp;
  assert_eq!(
    unsafe {
      tree.validate(
        &crate::native::operations::key_policy::DefaultKeyExtractor,
        &mut compare
      )
    },
    Err(TreeError::NullSentinel)
  );
}
