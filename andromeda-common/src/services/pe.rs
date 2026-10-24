//! Loaded PE image validation and metadata extraction.

use super::modules::ImageInfo;
use std::{ffi::c_void, mem::size_of};
use windows::Win32::{
  Foundation::HMODULE,
  System::{
    Diagnostics::Debug::ReadProcessMemory,
    Memory::{MEM_COMMIT, MEM_IMAGE, MEMORY_BASIC_INFORMATION, VirtualQuery},
    Threading::GetCurrentProcess
  }
};

pub(super) const AMD64_MACHINE: u32 = 0x8664;

pub(super) fn parse_image(module: HMODULE) -> Option<ImageInfo> {
  let base = module.0 as u64;
  let mut mbi = unsafe { std::mem::zeroed::<MEMORY_BASIC_INFORMATION>() };
  let queried = unsafe {
    VirtualQuery(
      Some(base as *const c_void),
      &mut mbi,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if queried == 0 ||
    mbi.BaseAddress as u64 != base ||
    mbi.AllocationBase != module.0 ||
    mbi.State != MEM_COMMIT ||
    mbi.Type != MEM_IMAGE
  {
    return None;
  }
  let mut dos = [0u8; 64];
  read_loaded(base, &mut dos)?;
  if u16::from_le_bytes([dos[0], dos[1]]) != 0x5a4d {
    return None;
  }
  let pe_offset = i32::from_le_bytes([dos[0x3c], dos[0x3d], dos[0x3e], dos[0x3f]]);
  if pe_offset < 0 || pe_offset as u64 > mbi.RegionSize as u64 {
    return None;
  }
  let nt_size = 24usize.checked_add(112)?;
  let nt_offset = pe_offset as usize;
  let nt_end = nt_offset.checked_add(nt_size)?;
  if nt_end as u64 > mbi.RegionSize as u64 {
    return None;
  }
  let mut nt = vec![0u8; nt_size];
  read_loaded(base.checked_add(nt_offset as u64)?, &mut nt)?;
  if u32::from_le_bytes([nt[0], nt[1], nt[2], nt[3]]) != 0x0000_4550 {
    return None;
  }
  let machine = u16::from_le_bytes([nt[4], nt[5]]) as u32;
  let timestamp = u32::from_le_bytes([nt[8], nt[9], nt[10], nt[11]]);
  if u16::from_le_bytes([nt[24], nt[25]]) != 0x20b {
    return None;
  }
  let size = u32::from_le_bytes([nt[24 + 56], nt[24 + 57], nt[24 + 58], nt[24 + 59]]) as u64;
  if machine != AMD64_MACHINE || size == 0 || size > (1u64 << 32) || base.checked_add(size - 1).is_none() {
    return None;
  }
  let mut end_mbi = unsafe { std::mem::zeroed::<MEMORY_BASIC_INFORMATION>() };
  let end_query = unsafe {
    VirtualQuery(
      Some((base + size - 1) as *const c_void),
      &mut end_mbi,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if end_query == 0 || end_mbi.AllocationBase != module.0 || end_mbi.Type != MEM_IMAGE {
    return None;
  }
  Some(ImageInfo {
    size,
    timestamp,
    machine
  })
}

pub(super) fn read_loaded(address: u64, output: &mut [u8]) -> Option<()> {
  let mut read = 0usize;
  let ok = unsafe {
    ReadProcessMemory(
      GetCurrentProcess(),
      address as *const c_void,
      output.as_mut_ptr() as *mut c_void,
      output.len(),
      Some(&mut read)
    )
    .is_ok()
  };
  (ok && read == output.len()).then_some(())
}
