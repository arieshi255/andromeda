//! Independent behavioral fixtures for `hash_table.rs`.
//!
//! These tests deliberately use a small allocator and a C-shaped node fixture;
//! they do not use generated game declarations as an oracle.  The seeded
//! `HashMap` is only a membership oracle for the operation trace, never the
//! implementation under test.

use core::alloc::Layout;
use core::mem::{offset_of, size_of};
use core::ptr;
use std::alloc::{alloc, dealloc};
use std::collections::HashMap;

use super::hash_table::{HashNode, HashTable, KeyEquivalence, NativeHashNodeWitness};
use crate::native::operations::hashing::StaticHasher;
use crate::native::operations::key_policy::StaticKeyExtractor;
use crate::native::std::{ElementOps, NativeAllocator, TrivialElementOps};

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct FixtureValue {
  key: u32,
  payload: u32
}

#[repr(C)]
struct CNodeFixture {
  next: *mut CNodeFixture,
  prev: *mut CNodeFixture,
  value: FixtureValue
}

struct FixtureExtractor;

impl StaticKeyExtractor<FixtureValue, u32> for FixtureExtractor {
  fn extract_key<'a>(&self, value: &'a FixtureValue) -> &'a u32 {
    &value.key
  }
}

struct SeededHasher;

impl StaticHasher<u32> for SeededHasher {
  fn hash(value: &u32) -> u64 {
    // Deliberately collide adjacent keys while still exercising every bucket
    // after rehashing.
    let mut x = (*value as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x
  }
}

struct FixtureEquality;

unsafe impl KeyEquivalence<u32> for FixtureEquality {
  fn equals(&self, left: &u32, right: &u32) -> bool {
    left == right
  }
}

#[derive(Default)]
struct CountingAllocator {
  allocations: usize,
  deallocations: usize,
  fail_after: Option<usize>
}

unsafe impl NativeAllocator for CountingAllocator {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    if self.fail_after == Some(0) {
      return ptr::null_mut();
    }
    if let Some(remaining) = &mut self.fail_after {
      *remaining -= 1;
    }
    self.allocations += 1;
    let layout = Layout::from_size_align(size, alignment).expect("fixture layout");
    unsafe { alloc(layout) }
  }

  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    self.deallocations += 1;
    let layout = Layout::from_size_align(size, alignment).expect("fixture layout");
    unsafe { dealloc(pointer, layout) };
  }
}

fn table() -> HashTable<FixtureValue, u32, FixtureExtractor, SeededHasher> {
  HashTable::new(0.75)
}

#[test]
fn c_fixture_and_pack8_witness_match() {
  assert_eq!(size_of::<CNodeFixture>(), size_of::<HashNode<FixtureValue>>());
  assert_eq!(offset_of!(CNodeFixture, value), 16);
  assert_eq!(offset_of!(HashNode<FixtureValue>, value), 16);
  assert_eq!(
    size_of::<HashTable<FixtureValue, u32, FixtureExtractor, SeededHasher>>(),
    64
  );
  assert_eq!(
    NativeHashNodeWitness::verify::<FixtureValue>().unwrap().value.offset,
    16
  );
}

#[test]
fn seeded_collision_trace_matches_membership_oracle() {
  let extractor = FixtureExtractor;
  let equality = FixtureEquality;
  let ops = unsafe { TrivialElementOps::<FixtureValue>::new() };
  let mut allocator = CountingAllocator::default();
  let mut subject = table();
  let mut oracle = HashMap::new();

  for key in 0..257u32 {
    let value = FixtureValue {
      key,
      payload: key ^ 0x55AA_1234
    };
    let result = unsafe { subject.insert_copy(&mut allocator, &ops, &extractor, &equality, &value) }.unwrap();
    assert!(result.inserted);
    oracle.insert(key, value.payload);
  }
  assert_eq!(subject.len().unwrap(), oracle.len());
  for key in 0..257u32 {
    assert!(unsafe { subject.contains_key(&extractor, &equality, &key) }.unwrap());
  }

  for key in (0..257u32).step_by(3) {
    assert!(unsafe { subject.erase(&mut allocator, &ops, &extractor, &equality, &key) }.unwrap());
    oracle.remove(&key);
  }
  assert_eq!(subject.len().unwrap(), oracle.len());
  for key in 0..257u32 {
    assert_eq!(
      unsafe { subject.contains_key(&extractor, &equality, &key) }.unwrap(),
      oracle.contains_key(&key)
    );
  }
  unsafe { subject.dispose(&mut allocator, &ops) }.unwrap();
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn copy_move_swap_and_clear_preserve_ownership() {
  let extractor = FixtureExtractor;
  let equality = FixtureEquality;
  let ops = unsafe { TrivialElementOps::<FixtureValue>::new() };
  let mut allocator = CountingAllocator::default();
  let mut source = table();
  for key in 1..10u32 {
    let value = FixtureValue {
      key,
      payload: key + 100
    };
    unsafe { source.insert_copy(&mut allocator, &ops, &extractor, &equality, &value) }.unwrap();
  }

  let mut copied = table();
  unsafe { copied.copy_from(&mut allocator, &ops, &extractor, &equality, &source) }.unwrap();
  assert_eq!(copied.len().unwrap(), source.len().unwrap());

  let mut moved = table();
  unsafe { moved.move_from(&mut copied) }.unwrap();
  assert_eq!(copied.len().unwrap(), 0);
  assert_eq!(moved.len().unwrap(), source.len().unwrap());
  moved.swap(&mut source);
  assert_eq!(moved.len().unwrap(), 9);
  assert_eq!(source.len().unwrap(), 9);

  unsafe { moved.clear(&mut allocator, &ops) }.unwrap();
  assert_eq!(moved.len().unwrap(), 0);
  unsafe { moved.dispose(&mut allocator, &ops) }.unwrap();
  unsafe { source.dispose(&mut allocator, &ops) }.unwrap();
  unsafe { copied.dispose(&mut allocator, &ops) }.unwrap();
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn allocation_failure_does_not_change_header_or_side_effects() {
  let extractor = FixtureExtractor;
  let equality = FixtureEquality;
  let ops = unsafe { TrivialElementOps::<FixtureValue>::new() };
  let mut allocator = CountingAllocator {
    fail_after: Some(0),
    ..Default::default()
  };
  let mut subject = table();
  let before = subject;
  let value = FixtureValue { key: 7, payload: 9 };
  let result = unsafe { subject.insert_copy(&mut allocator, &ops, &extractor, &equality, &value) };
  assert!(matches!(
    result,
    Err(super::hash_table::HashTableError::AllocationFailed { .. })
  ));
  assert_eq!(subject.head, before.head);
  assert_eq!(subject.vec, before.vec);
  assert_eq!(subject.count, before.count);
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn rehash_failure_is_non_mutating() {
  let extractor = FixtureExtractor;
  let equality = FixtureEquality;
  let ops = unsafe { TrivialElementOps::<FixtureValue>::new() };
  let mut allocator = CountingAllocator::default();
  let mut subject = table();
  let value = FixtureValue { key: 11, payload: 12 };
  unsafe { subject.insert_copy(&mut allocator, &ops, &extractor, &equality, &value) }.unwrap();
  let before = subject;
  allocator.fail_after = Some(0);
  let result = unsafe { subject.rehash(&mut allocator, &extractor, 1024) };
  assert!(matches!(
    result,
    Err(super::hash_table::HashTableError::AllocationFailed { .. })
  ));
  assert_eq!(subject.head, before.head);
  assert_eq!(subject.vec, before.vec);
  assert_eq!(subject.vec_last, before.vec_last);
  assert_eq!(subject.count, before.count);
  allocator.fail_after = None;
  unsafe { subject.dispose(&mut allocator, &ops) }.unwrap();
  assert_eq!(allocator.allocations, allocator.deallocations);
}
