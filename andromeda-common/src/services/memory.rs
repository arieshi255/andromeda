//! Process memory transfer, protection validation, and region queries.

use super::{ABI_MAJOR, MAX_READ_WRITE};
use andromeda_abi::{
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_PARTIAL, AnHeader, AnMemoryRegionV1, AnStatus
};
use std::{ffi::c_void, mem::size_of};
use windows::Win32::System::{
  Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory},
  Memory::{
    MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
    PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery
  },
  Threading::GetCurrentProcess
};

fn header() -> AnHeader {
  AnHeader {
    struct_size: size_of::<AnMemoryRegionV1>() as u32,
    major: ABI_MAJOR,
    minor: super::ABI_MINOR
  }
}

pub(super) unsafe fn transfer(address: u64, buffer: *mut u8, len: u64, write: bool) -> (AnStatus, u64) {
  if len == 0 {
    return (AN_OK, 0);
  }
  if address == 0 ||
    buffer.is_null() ||
    len > MAX_READ_WRITE ||
    len > isize::MAX as u64 ||
    address.checked_add(len).is_none()
  {
    return (AN_STATUS_INVALID_ARGUMENT, 0);
  }
  let mut completed = 0u64;
  while completed < len {
    let Some(region) = query_region(address + completed).ok() else {
      return (
        if completed == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        completed
      );
    };
    if region.state != MEM_COMMIT.0 ||
      !if write {
        writable(region.protection)
      } else {
        readable(region.protection)
      }
    {
      return (
        if completed == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        completed
      );
    }
    let region_end = match region.base.checked_add(region.size) {
      Some(value) => value,
      None => return (AN_STATUS_FAULT, completed)
    };
    let available = region_end.saturating_sub(address + completed).min(len - completed) as usize;
    if available == 0 {
      return (
        if completed == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        completed
      );
    }
    let mut transferred = 0usize;
    let ok = unsafe {
      if write {
        WriteProcessMemory(
          GetCurrentProcess(),
          (address + completed) as *const c_void,
          buffer.add(completed as usize) as *const c_void,
          available,
          Some(&mut transferred)
        )
        .is_ok()
      } else {
        ReadProcessMemory(
          GetCurrentProcess(),
          (address + completed) as *const c_void,
          buffer.add(completed as usize) as *mut c_void,
          available,
          Some(&mut transferred)
        )
        .is_ok()
      }
    };
    completed += transferred as u64;
    if !ok || transferred != available {
      return (
        if completed == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        completed
      );
    }
  }
  (AN_OK, completed)
}

pub(super) fn query_region(address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
  if address == 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let mut mbi = unsafe { std::mem::zeroed::<MEMORY_BASIC_INFORMATION>() };
  let result = unsafe {
    VirtualQuery(
      Some(address as *const c_void),
      &mut mbi,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if result == 0 {
    return Err(AN_STATUS_FAULT);
  }
  Ok(AnMemoryRegionV1 {
    header: header(),
    base: mbi.BaseAddress as u64,
    size: mbi.RegionSize as u64,
    protection: mbi.Protect.0,
    state: mbi.State.0,
    kind: mbi.Type.0,
    reserved: 0
  })
}

fn readable(protection: u32) -> bool {
  let base = protection & 0xff;
  base != PAGE_NOACCESS.0 &&
    protection & PAGE_GUARD.0 == 0 &&
    matches!(base, x if x == PAGE_READONLY.0 || x == PAGE_READWRITE.0 || x == PAGE_WRITECOPY.0 || x == PAGE_EXECUTE_READ.0 || x == PAGE_EXECUTE_READWRITE.0 || x == PAGE_EXECUTE_WRITECOPY.0)
}

fn writable(protection: u32) -> bool {
  let base = protection & 0xff;
  protection & PAGE_GUARD.0 == 0 &&
    matches!(base, x if x == PAGE_READWRITE.0 || x == PAGE_WRITECOPY.0 || x == PAGE_EXECUTE_READWRITE.0 || x == PAGE_EXECUTE_WRITECOPY.0)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::services::CommonServices;
  use windows::Win32::System::Memory::{
    MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree, VirtualProtect
  };

  #[test]
  fn allocated_memory_read_write_and_protection_are_fail_closed() {
    let services = CommonServices::new();
    let page = unsafe { VirtualAlloc(None, 8192, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!page.is_null(), "test allocation");
    let address = page as u64;
    let source = [0x11u8, 0x00, 0x33, 0x44];
    let (status, count) = unsafe { services.write(address, source.as_ptr(), source.len() as u64) };
    assert_eq!((status, count), (AN_OK, source.len() as u64));
    let mut output = [0u8; 4];
    let (status, count) = unsafe { services.read(address, output.as_mut_ptr(), output.len() as u64) };
    assert_eq!((status, count), (AN_OK, output.len() as u64));
    assert_eq!(output, source);

    let mut old = PAGE_READWRITE;
    assert!(unsafe { VirtualProtect(page, 4096, PAGE_READONLY, &mut old) }.is_ok());
    let (status, count) = unsafe { services.write(address, source.as_ptr(), source.len() as u64) };
    assert_eq!((status, count), (AN_STATUS_FAULT, 0));
    unsafe {
      let _ = VirtualFree(page, 0, MEM_RELEASE);
    }
  }

  #[test]
  fn guarded_second_page_reports_partial_read() {
    let services = CommonServices::new();
    let page = unsafe { VirtualAlloc(None, 8192, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!page.is_null(), "test allocation");
    let second = unsafe { (page as *mut u8).add(4096) };
    let mut old = PAGE_READWRITE;
    assert!(unsafe { VirtualProtect(second as *const _, 4096, PAGE_NOACCESS, &mut old) }.is_ok());
    let mut output = vec![0u8; 8192];
    let (status, count) = unsafe { services.read(page as u64, output.as_mut_ptr(), output.len() as u64) };
    assert_eq!(status, AN_STATUS_PARTIAL);
    assert_eq!(count, 4096);
    unsafe {
      let _ = VirtualFree(page, 0, MEM_RELEASE);
    }
  }
}
