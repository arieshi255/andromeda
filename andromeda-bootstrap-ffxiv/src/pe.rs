use std::{
  ffi::c_void,
  mem::{align_of, size_of},
  sync::atomic::{AtomicUsize, Ordering}
};

use windows::{
  Win32::{
    Foundation::{HANDLE, HMODULE},
    System::{
      LibraryLoader::GetModuleHandleW,
      Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect,
        VirtualQuery
      },
      Threading::GetCurrentProcess
    }
  },
  core::PCWSTR
};

const DOS_HEADER_SIZE: usize = 64;
const NT_HEADERS_PREFIX_SIZE: usize = 24;
const OPTIONAL_HEADER64_SIZE: usize = 240;
const IMPORT_DESCRIPTOR_SIZE: usize = 20;
const IMAGE_DIRECTORY_ENTRY_IMPORT: usize = 1;
const IMAGE_NT_SIGNATURE: u32 = 0x0000_4550;
const IMAGE_DOS_SIGNATURE: u16 = 0x5a4d;
const IMAGE_NT_OPTIONAL_HDR64_MAGIC: u16 = 0x20b;
const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
const IMAGE_ORDINAL_FLAG64: u64 = 0x8000_0000_0000_0000;

unsafe extern "system" {
  fn ReadProcessMemory(
    process: HANDLE,
    base_address: *const c_void,
    buffer: *mut c_void,
    size: usize,
    bytes_read: *mut usize
  ) -> i32;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct IatTarget {
  pub(crate) slot: usize,
  pub(crate) original: usize
}

#[derive(Clone, Copy)]
struct ImageBounds {
  base: usize,
  size: usize
}

impl ImageBounds {
  fn address(self, rva: u64, length: usize) -> Result<usize, String> {
    let rva = usize::try_from(rva).map_err(|_| String::from("PE RVA does not fit in usize"))?;
    let end = rva
      .checked_add(length)
      .ok_or_else(|| String::from("PE RVA arithmetic overflow"))?;
    if end > self.size {
      return Err(String::from("PE RVA is outside SizeOfImage"));
    }
    self
      .base
      .checked_add(rva)
      .ok_or_else(|| String::from("PE address arithmetic overflow"))
  }
}

pub(crate) fn find_main_open_process_iat() -> Result<IatTarget, String> {
  let module =
    unsafe { GetModuleHandleW(PCWSTR::null()) }.map_err(|_| String::from("main executable module was not found"))?;
  find_open_process_iat(module)
}

fn find_open_process_iat(module: HMODULE) -> Result<IatTarget, String> {
  let bounds = parse_image_bounds(module)?;
  let (import_rva, import_size) = import_directory(bounds)?;
  if import_size < IMPORT_DESCRIPTOR_SIZE {
    return Err(String::from("PE import directory is shorter than one descriptor"));
  }

  let mut descriptor_rva = 0u64;
  loop {
    let descriptor_end = descriptor_rva
      .checked_add(IMPORT_DESCRIPTOR_SIZE as u64)
      .ok_or_else(|| String::from("PE import descriptor arithmetic overflow"))?;
    if descriptor_end > import_size as u64 {
      return Err(String::from(
        "PE import directory ended with an unterminated partial descriptor"
      ));
    }
    let descriptor = read_array::<IMPORT_DESCRIPTOR_SIZE>(
      bounds.address(import_rva as u64 + descriptor_rva, IMPORT_DESCRIPTOR_SIZE)?
    )?;
    if descriptor.iter().all(|byte| *byte == 0) {
      return Err(String::from("kernel32!OpenProcess import was not found"));
    }
    let name_rva = u32_at(&descriptor, 12) as u64;
    let dll_name = read_ascii_z(bounds, name_rva, 256)?;
    if !dll_name.eq_ignore_ascii_case("kernel32.dll") {
      descriptor_rva = descriptor_end;
      continue;
    }

    let original_first_thunk = u32_at(&descriptor, 0);
    if original_first_thunk == 0 {
      return Err(String::from("kernel32 import has no OriginalFirstThunk"));
    }
    let first_thunk = u32_at(&descriptor, 16);
    if first_thunk == 0 {
      return Err(String::from("kernel32 import has no FirstThunk"));
    }
    match find_import_in_thunks(bounds, original_first_thunk, first_thunk)? {
      Some(target) => return Ok(target),
      None => {
        descriptor_rva = descriptor_end;
      }
    }
  }
}

fn find_import_in_thunks(bounds: ImageBounds, original_rva: u32, iat_rva: u32) -> Result<Option<IatTarget>, String> {
  for index in 0..(bounds.size / size_of::<u64>()) {
    let offset = (index as u64)
      .checked_mul(size_of::<u64>() as u64)
      .ok_or_else(|| String::from("PE thunk arithmetic overflow"))?;
    let original_address = bounds.address(original_rva as u64 + offset, size_of::<u64>())?;
    let iat_address = bounds.address(iat_rva as u64 + offset, size_of::<u64>())?;
    let original_thunk = u64::from_le_bytes(read_array::<8>(original_address)?);
    if original_thunk == 0 {
      return Ok(None);
    }
    if original_thunk & IMAGE_ORDINAL_FLAG64 != 0 {
      continue;
    }

    let import_name_rva = original_thunk & !IMAGE_ORDINAL_FLAG64;
    let import_name = read_ascii_z(bounds, import_name_rva + 2, 256)?;
    if import_name != "OpenProcess" {
      continue;
    }

    let original = usize::try_from(u64::from_le_bytes(read_array::<8>(iat_address)?))
      .map_err(|_| String::from("IAT pointer does not fit in usize"))?;
    if original == 0 || !is_executable_address(original) {
      return Err(String::from("OpenProcess IAT slot did not contain a callable pointer"));
    }
    return Ok(Some(IatTarget {
      slot: iat_address,
      original
    }));
  }
  Err(String::from("kernel32!OpenProcess import thunk list was unterminated"))
}

fn parse_image_bounds(module: HMODULE) -> Result<ImageBounds, String> {
  let base = module.0 as usize;
  if base == 0 {
    return Err(String::from("main executable module was null"));
  }
  let dos = read_array::<DOS_HEADER_SIZE>(base)?;
  if u16_at(&dos, 0) != IMAGE_DOS_SIGNATURE {
    return Err(String::from("main executable has an invalid DOS signature"));
  }
  let nt_offset = i32_at(&dos, 60);
  if nt_offset < 0 {
    return Err(String::from("main executable has a negative PE offset"));
  }
  let nt = base
    .checked_add(nt_offset as usize)
    .ok_or_else(|| String::from("PE header address overflow"))?;
  let nt_end = (nt_offset as usize)
    .checked_add(NT_HEADERS_PREFIX_SIZE + OPTIONAL_HEADER64_SIZE)
    .ok_or_else(|| String::from("PE header range overflow"))?;
  let prefix = read_array::<NT_HEADERS_PREFIX_SIZE>(nt)?;
  if u32_at(&prefix, 0) != IMAGE_NT_SIGNATURE {
    return Err(String::from("main executable has an invalid PE signature"));
  }
  if u16_at(&prefix, 4) != IMAGE_FILE_MACHINE_AMD64 {
    return Err(String::from("main executable is not an AMD64 image"));
  }
  let optional_size = u16_at(&prefix, 20) as usize;
  if optional_size < OPTIONAL_HEADER64_SIZE {
    return Err(String::from("main executable is not a complete PE64 image"));
  }
  let optional = read_array::<OPTIONAL_HEADER64_SIZE>(nt + NT_HEADERS_PREFIX_SIZE)?;
  if u16_at(&optional, 0) != IMAGE_NT_OPTIONAL_HDR64_MAGIC {
    return Err(String::from("main executable is not a PE64 image"));
  }
  let number_of_rva_and_sizes = u32_at(&optional, 108);
  if number_of_rva_and_sizes <= IMAGE_DIRECTORY_ENTRY_IMPORT as u32 {
    return Err(String::from("PE optional header has no import directory entry"));
  }
  let size_of_image = u32_at(&optional, 56) as usize;
  if size_of_image == 0 {
    return Err(String::from("main executable has an empty SizeOfImage"));
  }
  if nt_end > size_of_image {
    return Err(String::from("PE headers are outside SizeOfImage"));
  }
  Ok(ImageBounds {
    base,
    size: size_of_image
  })
}

fn import_directory(bounds: ImageBounds) -> Result<(u32, usize), String> {
  let (_, optional) = {
    let dos = read_array::<DOS_HEADER_SIZE>(bounds.base)?;
    let nt_offset = i32_at(&dos, 60);
    if nt_offset < 0 {
      return Err(String::from("PE header offset was negative"));
    }
    let nt = bounds
      .base
      .checked_add(nt_offset as usize)
      .ok_or_else(|| String::from("PE header address overflow"))?;
    (nt, read_array::<OPTIONAL_HEADER64_SIZE>(nt + NT_HEADERS_PREFIX_SIZE)?)
  };
  let directory_offset = 112usize
    .checked_add(IMAGE_DIRECTORY_ENTRY_IMPORT * 8)
    .ok_or_else(|| String::from("PE directory arithmetic overflow"))?;
  let import_rva = u32_at(&optional, directory_offset);
  let import_size = u32_at(&optional, directory_offset + 4) as usize;
  if import_rva == 0 || import_size == 0 {
    return Err(String::from("main executable has no import directory"));
  }
  bounds.address(import_rva as u64, import_size)?;
  Ok((import_rva, import_size))
}

fn read_ascii_z(bounds: ImageBounds, rva: u64, maximum: usize) -> Result<String, String> {
  let mut bytes = Vec::new();
  for offset in 0..maximum {
    let address = bounds.address(rva + offset as u64, 1)?;
    let byte = read_array::<1>(address)?[0];
    if byte == 0 {
      return String::from_utf8(bytes).map_err(|_| String::from("PE import name was not ASCII"));
    }
    if !byte.is_ascii() {
      return Err(String::from("PE import name was not ASCII"));
    }
    bytes.push(byte);
  }
  Err(String::from("PE import name was unterminated"))
}

fn read_array<const N: usize>(address: usize) -> Result<[u8; N], String> {
  if !memory_is_readable(address, N) {
    return Err(String::from("PE memory range is not readable"));
  }
  let mut bytes = [0u8; N];
  let mut read = 0usize;
  let process = unsafe { GetCurrentProcess() };
  let result = unsafe {
    ReadProcessMemory(
      process,
      address as *const c_void,
      bytes.as_mut_ptr().cast(),
      N,
      &mut read
    )
  };
  if result == 0 || read != N {
    return Err(String::from("PE memory read failed"));
  }
  Ok(bytes)
}

fn memory_is_readable(address: usize, length: usize) -> bool {
  if length == 0 {
    return true;
  }
  let mut information = MEMORY_BASIC_INFORMATION::default();
  let queried = unsafe {
    VirtualQuery(
      Some(address as *const c_void),
      &mut information,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if queried == 0 || information.State != MEM_COMMIT {
    return false;
  }
  let Some(region_end) = (information.BaseAddress as usize).checked_add(information.RegionSize) else {
    return false;
  };
  let Some(request_end) = address.checked_add(length) else {
    return false;
  };
  request_end <= region_end && !information.Protect.contains(PAGE_NOACCESS) && !information.Protect.contains(PAGE_GUARD)
}

fn is_executable_address(address: usize) -> bool {
  let mut information = MEMORY_BASIC_INFORMATION::default();
  let queried = unsafe {
    VirtualQuery(
      Some(address as *const c_void),
      &mut information,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if queried == 0 || information.State != MEM_COMMIT {
    return false;
  }
  let executable = [
    PAGE_EXECUTE,
    PAGE_EXECUTE_READ,
    PAGE_EXECUTE_READWRITE,
    PAGE_EXECUTE_WRITECOPY
  ];
  executable.iter().any(|flag| information.Protect.contains(*flag)) && !information.Protect.contains(PAGE_GUARD)
}

pub(crate) fn replace_iat_slot(
  slot: usize,
  expected_original: usize,
  replacement: usize,
  original_protection: &mut PAGE_PROTECTION_FLAGS
) -> Result<(), String> {
  if slot % align_of::<AtomicUsize>() != 0 {
    return Err(String::from("OpenProcess IAT slot is not naturally aligned"));
  }
  if !memory_is_readable(slot, size_of::<usize>()) {
    return Err(String::from("OpenProcess IAT slot is not readable"));
  }
  let mut old_protection = PAGE_PROTECTION_FLAGS::default();
  unsafe {
    VirtualProtect(
      slot as *const c_void,
      size_of::<usize>(),
      PAGE_READWRITE,
      &mut old_protection
    )
    .map_err(|_| String::from("failed to make OpenProcess IAT writable"))?;
    *original_protection = old_protection;
    let observed = AtomicUsize::from_ptr(slot as *mut usize).compare_exchange(
      expected_original,
      replacement,
      Ordering::AcqRel,
      Ordering::Acquire
    );
    let mut ignored = PAGE_PROTECTION_FLAGS::default();
    let restored = VirtualProtect(slot as *const c_void, size_of::<usize>(), old_protection, &mut ignored);
    if let Err(error) = restored {
      return Err(format!("failed to restore OpenProcess IAT protection: {error}"));
    }
    if let Err(actual) = observed {
      return Err(format!(
        "OpenProcess IAT changed before replacement: observed {actual:#x}"
      ));
    }
  }
  Ok(())
}

fn u16_at<const N: usize>(bytes: &[u8; N], offset: usize) -> u16 {
  u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn i32_at<const N: usize>(bytes: &[u8; N], offset: usize) -> i32 {
  i32::from_le_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]])
}

fn u32_at<const N: usize>(bytes: &[u8; N], offset: usize) -> u32 {
  u32::from_le_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]])
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::slice;
  use windows::Win32::System::Memory::{
    MEM_RELEASE, MEM_RESERVE, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree
  };

  extern "system" fn fixture_original(value: u32) -> u32 {
    value + 7
  }

  extern "system" fn fixture_replacement(value: u32) -> u32 {
    value + 11
  }

  struct PeFixture {
    base: *mut u8,
    iat: usize,
    original: usize
  }

  impl PeFixture {
    fn new(original_first_thunk: u32, import_name: &[u8]) -> Self {
      let size = 0x4000;
      let base = unsafe { VirtualAlloc(None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as *mut u8;
      assert!(!base.is_null());
      let image = unsafe { slice::from_raw_parts_mut(base, size) };
      image[0..2].copy_from_slice(&IMAGE_DOS_SIGNATURE.to_le_bytes());
      image[0x3c..0x40].copy_from_slice(&0x80i32.to_le_bytes());
      image[0x80..0x84].copy_from_slice(&IMAGE_NT_SIGNATURE.to_le_bytes());
      image[0x84..0x86].copy_from_slice(&IMAGE_FILE_MACHINE_AMD64.to_le_bytes());
      image[0x94..0x96].copy_from_slice(&(OPTIONAL_HEADER64_SIZE as u16).to_le_bytes());
      let optional = 0x98;
      image[optional..optional + 2].copy_from_slice(&IMAGE_NT_OPTIONAL_HDR64_MAGIC.to_le_bytes());
      image[optional + 108..optional + 112].copy_from_slice(&16u32.to_le_bytes());
      image[optional + 56..optional + 60].copy_from_slice(&(size as u32).to_le_bytes());
      image[optional + 112 + 8..optional + 112 + 12].copy_from_slice(&0x1000u32.to_le_bytes());
      image[optional + 112 + 12..optional + 112 + 16].copy_from_slice(&0xa0u32.to_le_bytes());

      let descriptor = 0x1000;
      image[descriptor..descriptor + 4].copy_from_slice(&original_first_thunk.to_le_bytes());
      image[descriptor + 12..descriptor + 16].copy_from_slice(&0x1300u32.to_le_bytes());
      image[descriptor + 16..descriptor + 20].copy_from_slice(&0x1200u32.to_le_bytes());
      image[0x1300..0x1300 + 13].copy_from_slice(b"kernel32.dll\0");
      image[0x1100..0x1108].copy_from_slice(&0x1400u64.to_le_bytes());
      image[0x1200..0x1208].copy_from_slice(&(fixture_original as *const () as usize as u64).to_le_bytes());
      image[0x1400..0x1402].copy_from_slice(&0u16.to_le_bytes());
      let name_end = 0x1402 + import_name.len();
      image[0x1402..name_end].copy_from_slice(import_name);
      image[name_end] = 0;
      Self {
        base,
        iat: base as usize + 0x1200,
        original: fixture_original as *const () as usize
      }
    }

    fn module(&self) -> HMODULE {
      HMODULE(self.base.cast())
    }

    fn iat_value(&self) -> usize {
      unsafe { std::ptr::read_volatile(self.iat as *const usize) }
    }

    fn set_import_size(&self, size: u32) {
      unsafe {
        std::ptr::write_unaligned((self.base as usize + 0x98 + 112 + 12) as *mut u32, size);
      }
    }

    fn write_u32(&self, offset: usize, value: u32) {
      unsafe {
        std::ptr::write_unaligned((self.base as usize + offset) as *mut u32, value);
      }
    }

    fn write_u16(&self, offset: usize, value: u16) {
      unsafe {
        std::ptr::write_unaligned((self.base as usize + offset) as *mut u16, value);
      }
    }

    fn write_u64(&self, offset: usize, value: u64) {
      unsafe {
        std::ptr::write_unaligned((self.base as usize + offset) as *mut u64, value);
      }
    }

    fn write_bytes(&self, offset: usize, bytes: &[u8]) {
      unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), (self.base as usize + offset) as *mut u8, bytes.len());
      }
    }

    fn slot_value(&self, slot: usize) -> usize {
      unsafe { std::ptr::read_volatile(slot as *const usize) }
    }
  }

  impl Drop for PeFixture {
    fn drop(&mut self) {
      unsafe {
        let _ = VirtualFree(self.base.cast(), 0, MEM_RELEASE);
      }
    }
  }

  #[test]
  fn synthetic_pe64_iat_replacement_changes_actual_slot_and_restores_protection() {
    let fixture = PeFixture::new(0x1100, b"OpenProcess");
    let target = find_open_process_iat(fixture.module()).unwrap();
    assert_eq!(target.slot, fixture.iat);
    assert_eq!(target.original, fixture.original);
    let retained_original: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(target.original) };
    assert_eq!(retained_original(5), 12);
    unsafe {
      let mut ignored = PAGE_PROTECTION_FLAGS::default();
      VirtualProtect(
        fixture.iat as *const c_void,
        size_of::<usize>(),
        PAGE_READONLY,
        &mut ignored
      )
      .unwrap();
    }
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    replace_iat_slot(
      fixture.iat,
      fixture.original,
      fixture_replacement as *const () as usize,
      &mut original_protection
    )
    .unwrap();
    assert_eq!(fixture.iat_value(), fixture_replacement as *const () as usize);
    let called: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(fixture.iat_value()) };
    assert_eq!(called(5), 16);
    let mut information = MEMORY_BASIC_INFORMATION::default();
    unsafe {
      assert_ne!(
        VirtualQuery(
          Some(fixture.iat as *const c_void),
          &mut information,
          size_of::<MEMORY_BASIC_INFORMATION>()
        ),
        0
      );
    }
    assert!(information.Protect.contains(PAGE_READONLY));
  }

  #[test]
  fn trailing_import_directory_data_after_terminator_is_accepted() {
    let fixture = PeFixture::new(0x1100, b"OpenProcess");
    fixture.set_import_size(0x91);
    fixture.write_bytes(0x1080, b"trailing thunk and name data");
    let target = find_open_process_iat(fixture.module()).unwrap();
    assert_eq!(target.slot, fixture.iat);
    assert_eq!(target.original, fixture.original);
    unsafe {
      let mut ignored = PAGE_PROTECTION_FLAGS::default();
      VirtualProtect(
        fixture.iat as *const c_void,
        size_of::<usize>(),
        PAGE_READONLY,
        &mut ignored
      )
      .unwrap();
    }
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    replace_iat_slot(
      target.slot,
      target.original,
      fixture_replacement as *const () as usize,
      &mut original_protection
    )
    .unwrap();
    let replacement: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(fixture.slot_value(target.slot)) };
    assert_eq!(replacement(5), 16);
    assert_eq!(fixture.iat_value(), fixture_replacement as *const () as usize);
    let mut information = MEMORY_BASIC_INFORMATION::default();
    unsafe {
      assert_ne!(
        VirtualQuery(
          Some(fixture.iat as *const c_void),
          &mut information,
          size_of::<MEMORY_BASIC_INFORMATION>()
        ),
        0
      );
    }
    assert!(information.Protect.contains(PAGE_READONLY));
  }

  #[test]
  fn repeated_kernel32_descriptors_continue_until_open_process_is_found() {
    let fixture = PeFixture::new(0x1100, b"NotOpenProcess");
    fixture.write_u32(0x1014, 0x1600);
    fixture.write_u32(0x1014 + 12, 0x1300);
    fixture.write_u32(0x1014 + 16, 0x1700);
    fixture.write_u64(0x1600, 0x1800);
    fixture.write_u64(0x1600 + 8, 0);
    fixture.write_u64(0x1700, fixture.original as u64);
    fixture.write_u64(0x1700 + 8, 0);
    fixture.write_u16(0x1800, 0);
    fixture.write_bytes(0x1802, b"OpenProcess\0");

    let target = find_open_process_iat(fixture.module()).unwrap();
    let second_slot = fixture.base as usize + 0x1700;
    assert_eq!(target.slot, second_slot);
    assert_eq!(target.original, fixture.original);
    assert_eq!(fixture.iat_value(), fixture.original);
    let retained_original: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(target.original) };
    assert_eq!(retained_original(5), 12);

    unsafe {
      let mut ignored = PAGE_PROTECTION_FLAGS::default();
      VirtualProtect(
        second_slot as *const c_void,
        size_of::<usize>(),
        PAGE_READONLY,
        &mut ignored
      )
      .unwrap();
    }
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    replace_iat_slot(
      target.slot,
      target.original,
      fixture_replacement as *const () as usize,
      &mut original_protection
    )
    .unwrap();
    let replacement: extern "system" fn(u32) -> u32 = unsafe { std::mem::transmute(fixture.slot_value(target.slot)) };
    assert_eq!(replacement(5), 16);
    assert_eq!(fixture.iat_value(), fixture.original);
    let mut information = MEMORY_BASIC_INFORMATION::default();
    unsafe {
      assert_ne!(
        VirtualQuery(
          Some(second_slot as *const c_void),
          &mut information,
          size_of::<MEMORY_BASIC_INFORMATION>()
        ),
        0
      );
    }
    assert!(information.Protect.contains(PAGE_READONLY));
  }

  #[test]
  fn malformed_pe_and_missing_import_name_fail_before_any_iat_write() {
    let fixture = PeFixture::new(0x1100, b"NotOpenProcess");
    assert!(find_open_process_iat(fixture.module()).is_err());
    assert_eq!(fixture.iat_value(), fixture.original);

    let no_original = PeFixture::new(0, b"OpenProcess");
    assert!(find_open_process_iat(no_original.module()).is_err());
    assert_eq!(no_original.iat_value(), no_original.original);

    let partial_directory = PeFixture::new(0x1100, b"NotOpenProcess");
    partial_directory.set_import_size(0x1f);
    assert!(find_open_process_iat(partial_directory.module()).is_err());
    assert_eq!(partial_directory.iat_value(), partial_directory.original);

    let wrong_machine = PeFixture::new(0x1100, b"OpenProcess");
    unsafe { std::ptr::write_unaligned((wrong_machine.base as usize + 0x84) as *mut u16, 0x14c) };
    assert!(find_open_process_iat(wrong_machine.module()).is_err());
    assert_eq!(wrong_machine.iat_value(), wrong_machine.original);

    let short_directory_count = PeFixture::new(0x1100, b"OpenProcess");
    unsafe {
      std::ptr::write_unaligned((short_directory_count.base as usize + 0x98 + 108) as *mut u32, 1);
    }
    assert!(find_open_process_iat(short_directory_count.module()).is_err());
    assert_eq!(short_directory_count.iat_value(), short_directory_count.original);

    let misaligned = PeFixture::new(0x1100, b"OpenProcess");
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    assert!(
      replace_iat_slot(
        misaligned.iat + 1,
        misaligned.original,
        fixture_replacement as *const () as usize,
        &mut original_protection
      )
      .is_err()
    );
    assert_eq!(misaligned.iat_value(), misaligned.original);
  }

  #[test]
  fn competing_iat_replacement_is_not_overwritten_and_protection_is_restored() {
    let fixture = PeFixture::new(0x1100, b"OpenProcess");
    let competing = fixture_replacement as *const () as usize;
    unsafe {
      std::ptr::write_volatile(fixture.iat as *mut usize, competing);
      let mut ignored = PAGE_PROTECTION_FLAGS::default();
      VirtualProtect(
        fixture.iat as *const c_void,
        size_of::<usize>(),
        PAGE_READONLY,
        &mut ignored
      )
      .unwrap();
    }
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    assert!(
      replace_iat_slot(
        fixture.iat,
        fixture.original,
        fixture_original as *const () as usize,
        &mut original_protection
      )
      .is_err()
    );
    assert_eq!(fixture.iat_value(), competing);
    let mut information = MEMORY_BASIC_INFORMATION::default();
    unsafe {
      assert_ne!(
        VirtualQuery(
          Some(fixture.iat as *const c_void),
          &mut information,
          size_of::<MEMORY_BASIC_INFORMATION>()
        ),
        0
      );
    }
    assert!(information.Protect.contains(PAGE_READONLY));
  }
}
