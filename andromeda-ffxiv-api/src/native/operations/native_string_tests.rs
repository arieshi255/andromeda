//! Independent host tests for the unregistered native string operation lane.

use core::alloc::Layout;
use core::mem::{align_of, offset_of, size_of};
use core::ptr;
use std::fs;
use std::process::Command;

use super::native_string::{
  DEFAULT_NATIVE_STRING_ALIGNMENT, NATIVE_STRING_SIZE, NativeString, NativeStringEncoding, NativeStringError,
  NativeStringHeader
};
use crate::native::std::NativeAllocator;

#[derive(Default)]
struct CountingAllocator {
  allocations: usize,
  deallocations: usize,
  bytes: Vec<(usize, usize)>,
  fail: bool
}

unsafe impl NativeAllocator for CountingAllocator {
  unsafe fn allocate(&mut self, size: usize, alignment: usize) -> *mut u8 {
    if self.fail {
      return ptr::null_mut();
    }
    self.allocations += 1;
    self.bytes.push((size, alignment));
    let layout = Layout::from_size_align(size, alignment).unwrap();
    let pointer = unsafe { std::alloc::alloc(layout) };
    if !pointer.is_null() {
      unsafe { ptr::write_bytes(pointer, 0xa5, size) };
    }
    pointer
  }

  unsafe fn deallocate(&mut self, pointer: *mut u8, size: usize, alignment: usize) {
    self.deallocations += 1;
    let layout = Layout::from_size_align(size, alignment).unwrap();
    unsafe { std::alloc::dealloc(pointer, layout) };
  }
}

fn bytes(value: &NativeString<u8>) -> Vec<u8> {
  unsafe { value.to_vec().unwrap() }
}

fn wide(value: &NativeString<u16>) -> Vec<u16> {
  unsafe { value.to_vec().unwrap() }
}

#[test]
fn win64_header_fixture_is_exact_and_unaligned_reads_are_explicit() {
  assert_eq!(size_of::<NativeString<u8>>(), NATIVE_STRING_SIZE);
  assert_eq!(size_of::<NativeString<u16>>(), NATIVE_STRING_SIZE);
  assert_eq!(align_of::<NativeString<u8>>(), 8);
  assert_eq!(offset_of!(NativeString<u8>, buffer_bytes), 0);
  assert_eq!(offset_of!(NativeString<u8>, length), 16);
  assert_eq!(offset_of!(NativeString<u8>, capacity), 24);

  let value = NativeString::<u8>::new();
  let mut fixture = [0u8; NATIVE_STRING_SIZE + 1];
  unsafe {
    ptr::copy_nonoverlapping(
      (&value as *const NativeString<u8>).cast::<u8>(),
      fixture.as_mut_ptr().add(1),
      NATIVE_STRING_SIZE
    )
  };
  let header: NativeStringHeader =
    unsafe { NativeString::<u8>::read_borrowed_header(fixture.as_ptr().add(1)) }.unwrap();
  assert_eq!(header.length, 0);
  assert_eq!(header.reported_capacity, 16);
  assert_eq!(header.usable_capacity, 15);
  assert!(!header.large);
}

#[test]
fn independent_c_header_fixture_checks_win64_offsets_and_inline_storage() {
  let source = r#"
#include <stdint.h>
#include <stddef.h>
#include <string.h>
typedef struct NativeStringHeaderFixture {
  unsigned char buffer[16];
  uint64_t length;
  uint64_t capacity;
} NativeStringHeaderFixture;
_Static_assert(sizeof(NativeStringHeaderFixture) == 32, "header size");
_Static_assert(offsetof(NativeStringHeaderFixture, buffer) == 0, "buffer offset");
_Static_assert(offsetof(NativeStringHeaderFixture, length) == 16, "length offset");
_Static_assert(offsetof(NativeStringHeaderFixture, capacity) == 24, "capacity offset");
int main(void) {
  NativeStringHeaderFixture value = {{0}, 0, 15};
  memcpy(value.buffer, "abc", 3);
  value.length = 3;
  value.buffer[value.length] = 0;
  return value.buffer[3] == 0 && value.capacity == 15 ? 0 : 1;
}
"#;
  let root = std::path::PathBuf::from("target/ffxiv-api-verification/native-string-v2");
  fs::create_dir_all(&root).unwrap();
  let stem = format!("c-header-{}", std::process::id());
  let source_path = root.join(format!("{stem}.c"));
  let binary_path = root.join(format!("{stem}.bin"));
  fs::write(&source_path, source).unwrap();
  let compiler = if Command::new("cc").arg("--version").output().is_ok() {
    "cc"
  } else if Command::new("clang").arg("--version").output().is_ok() {
    "clang"
  } else {
    let _ = fs::remove_file(&source_path);
    return;
  };
  let status = Command::new(compiler)
    .args(["-std=c11", "-Wall", "-Werror"])
    .arg(&source_path)
    .arg("-o")
    .arg(&binary_path)
    .status()
    .unwrap();
  assert!(status.success());
  if cfg!(not(target_os = "windows")) {
    assert!(Command::new(&binary_path).status().unwrap().success());
  }
  let _ = fs::remove_file(source_path);
  let _ = fs::remove_file(binary_path);
}

#[test]
fn actual_msvc_stl_header_compile_is_used_when_explicitly_available() {
  let Ok(include_root) = std::env::var("ANDROMEDA_MSVC_STL_INCLUDE") else {
    return;
  };
  let compiler = std::env::var("CXX").unwrap_or_else(|_| "clang++".to_owned());
  if Command::new(&compiler).arg("--version").output().is_err() {
    return;
  }
  let root = std::path::PathBuf::from("target/ffxiv-api-verification/native-string-v2");
  fs::create_dir_all(&root).unwrap();
  let source_path = root.join(format!("msvc-header-{}.cpp", std::process::id()));
  fs::write(&source_path, "#include <xstring>\nint main() { return 0; }\n").unwrap();
  let status = Command::new(&compiler)
    .args(["-std=c++20", "-fsyntax-only"])
    .arg(format!("-I{include_root}"))
    .arg(&source_path)
    .status()
    .unwrap();
  assert!(status.success());
  let _ = fs::remove_file(source_path);
}

#[test]
fn large_to_small_zeroes_poisoned_inline_tail_and_copies_only_initialized_units() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u8>::new();
  unsafe { value.append(&mut allocator, b"0123456789abcdef").unwrap() };
  assert!(value.is_large().unwrap());
  unsafe { value.resize(&mut allocator, 3).unwrap() };
  unsafe { value.set_capacity(&mut allocator, 8).unwrap() };
  assert!(!value.is_large().unwrap());
  assert_eq!(bytes(&value), b"012");
  assert!(value.buffer_bytes[4..].iter().all(|byte| *byte == 0));
  let mut exact = NativeString::<u8>::new();
  unsafe { exact.append(&mut allocator, b"0123456789abcdef").unwrap() };
  assert_eq!(unsafe { exact.trim_excess(&mut allocator).unwrap() }, 16);
  assert!(exact.is_large().unwrap());
  unsafe { exact.dispose(&mut allocator).unwrap() };
}

#[test]
fn byte_operation_trace_preserves_terminators_and_exact_native_allocation() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u8>::new();
  unsafe { value.append(&mut allocator, b"abc\0def").unwrap() };
  assert_eq!(bytes(&value), b"abc\0def");
  assert_eq!(value.len().unwrap(), 7);
  assert_eq!(value.capacity().unwrap(), 16);
  assert_eq!(value.usable_capacity().unwrap(), 15);

  unsafe { value.insert(&mut allocator, 3, b"XY").unwrap() };
  assert_eq!(bytes(&value), b"abcXY\0def");
  unsafe { value.erase(3, 2).unwrap() };
  assert_eq!(bytes(&value), b"abc\0def");
  assert_eq!(unsafe { value.index_of_slice(b"\0d").unwrap() }, Some(3));

  // Eight bytes plus seven existing bytes requires 15 data units, and nine
  // appended bytes requires 16 data units.  The pinned source's
  // doubling policy therefore chooses 16; the terminator invariant promotes
  // the request to a 17-unit allocation rather than overflowing the SSO area.
  unsafe { value.append(&mut allocator, b"012345678").unwrap() };
  assert!(value.is_large().unwrap());
  assert_eq!(value.capacity().unwrap(), 17);
  assert_eq!(allocator.bytes[0], (18, DEFAULT_NATIVE_STRING_ALIGNMENT));
  assert_eq!(bytes(&value).last(), Some(&b'8'));
  unsafe { value.dispose(&mut allocator).unwrap() };
  assert_eq!(allocator.allocations, allocator.deallocations);
}

#[test]
fn wide_trace_uses_code_units_and_rejects_ill_formed_utf16() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u16>::new();
  unsafe { value.append_utf8(&mut allocator, "A😀").unwrap() };
  assert_eq!(wide(&value), vec![b'A' as u16, 0xd83d, 0xde00]);
  assert_eq!(unsafe { value.to_utf8().unwrap() }, "A😀");
  assert_eq!(allocator.allocations, 0);

  let before = wide(&value);
  assert_eq!(
    unsafe { value.append_utf16(&mut allocator, &[0xd800]) },
    Err(NativeStringError::InvalidUtf16)
  );
  assert_eq!(wide(&value), before);
  unsafe { value.append_utf16(&mut allocator, &[0x0000, 0x0042]).unwrap() };
  assert_eq!(wide(&value), vec![b'A' as u16, 0xd83d, 0xde00, 0, b'B' as u16]);
  unsafe { value.dispose(&mut allocator).unwrap() };
}

#[test]
fn encoding_policy_is_not_silently_collapsed_to_utf8() {
  let mut allocator = CountingAllocator::default();
  let mut wide = NativeString::<u16>::new();
  unsafe {
    wide
      .append_text_with_encoding(&mut allocator, NativeStringEncoding::Unicode, "wide")
      .unwrap()
  };
  assert_eq!(unsafe { wide.to_utf8().unwrap() }, "wide");
  assert_eq!(
    unsafe { wide.append_text_with_encoding(&mut allocator, NativeStringEncoding::System, "ACP") },
    Err(NativeStringError::UnsupportedEncoding(
      "IStaticEncoding.System ACP conversion requires its Windows provider"
    ))
  );

  let mut raw = NativeString::<u8>::new();
  unsafe { raw.append(&mut allocator, &[0xff]).unwrap() };
  assert_eq!(unsafe { raw.to_utf8() }, Err(NativeStringError::InvalidUtf8));
}

#[test]
fn explicit_system_code_pages_and_unpaired_surrogate_fallbacks_match_provider_policy() {
  let mut allocator = CountingAllocator::default();
  let cp1252 = super::native_string::SystemEncoding::for_code_page(1252).unwrap();
  let cp65001 = super::native_string::SystemEncoding::for_code_page(65001).unwrap();
  assert_eq!(cp1252.code_page_option(), Some(1252));
  assert_eq!(cp65001.code_page_option(), Some(65001));

  let mut narrow = NativeString::<u8>::new();
  unsafe { narrow.append_system_text(&mut allocator, &cp1252, "€漢").unwrap() };
  assert_eq!(unsafe { narrow.to_system_text(&cp1252).unwrap() }, "€?");
  unsafe { narrow.clear().unwrap() };
  unsafe { narrow.append_system_text(&mut allocator, &cp65001, "€漢").unwrap() };
  assert_eq!(unsafe { narrow.to_system_text(&cp65001).unwrap() }, "€漢");

  unsafe { narrow.clear().unwrap() };
  unsafe { narrow.append_system_utf16(&mut allocator, &cp65001, &[0xd800]).unwrap() };
  assert_eq!(bytes(&narrow), vec![0xef, 0xbf, 0xbd]);
  unsafe { narrow.clear().unwrap() };
  unsafe { narrow.append_system_utf16(&mut allocator, &cp1252, &[0xd800]).unwrap() };
  assert_eq!(bytes(&narrow), vec![b'?']);
  unsafe { narrow.dispose(&mut allocator).unwrap() };
}

#[test]
fn default_system_factory_observes_acp_before_any_encoding_fallback() {
  let provider = super::native_string::SystemEncoding::default_acp();
  #[cfg(windows)]
  assert!(provider.code_page_option().is_some());
  #[cfg(not(windows))]
  assert_eq!(provider.code_page_option(), None);
}

#[test]
fn utf8_validation_and_input_aliasing_happen_before_mutation() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u8>::new();
  unsafe { value.append(&mut allocator, b"prefix").unwrap() };
  assert_eq!(
    unsafe { value.append_utf16(&mut allocator, &[0xd800]) },
    Err(NativeStringError::InvalidUtf16)
  );

  let length = value.len().unwrap();
  let pointer = unsafe { value.as_slice().unwrap().as_ptr() };
  let aliased = unsafe { core::slice::from_raw_parts(pointer, length) };
  let before = bytes(&value);
  assert_eq!(
    unsafe { value.append(&mut allocator, aliased) },
    Err(NativeStringError::AliasedInput)
  );
  assert_eq!(bytes(&value), before);
  unsafe { value.dispose(&mut allocator).unwrap() };
}

#[test]
fn allocation_failure_and_disabled_append_write_restore_without_header_change() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u8>::new();
  unsafe { value.append(&mut allocator, b"0123456789abcdef").unwrap() };
  assert!(value.is_large().unwrap());
  let before = bytes(&value);
  let before_header = (value.len().unwrap(), value.capacity().unwrap());
  allocator.fail = true;
  assert!(matches!(
    unsafe { value.append(&mut allocator, b"blocked") },
    Err(NativeStringError::AllocationFailed { .. })
  ));
  assert_eq!(bytes(&value), before);
  assert_eq!((value.len().unwrap(), value.capacity().unwrap()), before_header);

  // Restoring the mutation/allocation lane resumes the same operation trace.
  allocator.fail = false;
  unsafe { value.append(&mut allocator, b"restored").unwrap() };
  assert_eq!(&bytes(&value)[..16], b"0123456789abcdef");
  unsafe { value.dispose(&mut allocator).unwrap() };
}

#[test]
fn copy_move_swap_compare_and_alignment_policy_are_explicit() {
  let mut allocator = CountingAllocator::default();
  let mut source = NativeString::<u8>::new();
  unsafe { source.append(&mut allocator, b"source").unwrap() };
  let mut copy = NativeString::<u8>::new();
  unsafe { copy.copy_from(&mut allocator, &source).unwrap() };
  assert_eq!(bytes(&copy), b"source");
  assert_eq!(unsafe { source.compare(&copy).unwrap() }, core::cmp::Ordering::Equal);

  let mut moved = NativeString::<u8>::new();
  unsafe { NativeString::construct_move(&mut copy, &mut moved).unwrap() };
  assert_eq!(bytes(&moved), b"source");
  assert_eq!(bytes(&copy), Vec::<u8>::new());
  unsafe { source.swap(&mut moved).unwrap() };
  assert_eq!(bytes(&source), b"source");
  assert_eq!(bytes(&moved), b"source");

  assert_eq!(
    unsafe { source.reserve_with_alignment(&mut allocator, 100, 3) },
    Err(NativeStringError::UnsupportedAlignment)
  );
  unsafe {
    source.dispose(&mut allocator).unwrap();
    moved.dispose(&mut allocator).unwrap();
    copy.dispose(&mut allocator).unwrap();
  }
}

#[test]
fn canonical_search_predicate_copy_and_mutation_trace_matches_rust_model() {
  let mut allocator = CountingAllocator::default();
  let mut value = NativeString::<u8>::new();
  unsafe { value.append(&mut allocator, &[4, 1, 3, 1, 2, 1]).unwrap() };
  assert_eq!(unsafe { value.index_of_range(1, 1, 4).unwrap() }, Some(1));
  assert_eq!(unsafe { value.last_index_of(1).unwrap() }, Some(5));
  assert_eq!(unsafe { value.last_index_of_slice(&[1, 2, 1]).unwrap() }, Some(3));
  assert_eq!(unsafe { value.index_of_utf8("\u{3}").unwrap() }, Some(2));
  assert_eq!(unsafe { value.last_index_of_utf8("\u{1}").unwrap() }, Some(5));
  assert!(unsafe { value.contains_slice(&[3, 1]) }.unwrap());
  assert_eq!(unsafe { value.find(|item| item == 3).unwrap() }, Some(3));
  assert_eq!(
    unsafe {
      value
        .find_last_index(0, value.len().unwrap(), |item| item == 1)
        .unwrap()
    },
    Some(5)
  );
  let mut visited = Vec::new();
  unsafe { value.for_each(|item| visited.push(item)).unwrap() };
  assert_eq!(visited, vec![4, 1, 3, 1, 2, 1]);

  let mut copied = [0u8; 3];
  unsafe { value.copy_to(&mut copied, 0, 1, 3).unwrap() };
  assert_eq!(copied, [1, 3, 1]);
  assert_eq!(unsafe { value.to_array(2, 3).unwrap() }, vec![3, 1, 2]);

  unsafe { value.reverse().unwrap() };
  assert_eq!(bytes(&value), vec![1, 2, 1, 3, 1, 4]);
  unsafe { value.sort().unwrap() };
  assert_eq!(bytes(&value), vec![1, 1, 1, 2, 3, 4]);
  assert_eq!(unsafe { value.remove_all(|item| item == 1).unwrap() }, 3);
  assert_eq!(bytes(&value), vec![2, 3, 4]);
  assert!(unsafe { value.remove(3).unwrap() });
  assert_eq!(bytes(&value), vec![2, 4]);

  let mut source = NativeString::<u8>::new();
  unsafe { source.append(&mut allocator, b"abcdef").unwrap() };
  unsafe { value.copy_range_from(&mut allocator, &source, 1, 3).unwrap() };
  assert_eq!(bytes(&value), b"bcd");
  unsafe { value.move_range_from(&mut allocator, &source, 3, 2).unwrap() };
  assert_eq!(bytes(&value), b"de");
  unsafe {
    value.dispose(&mut allocator).unwrap();
    source.dispose(&mut allocator).unwrap();
  }
}
