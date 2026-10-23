//! Process-local memory, module and bounded signature services.
//!
//! The service owns only references acquired through `GetModuleHandleExW`.
//! Every operating-system call is made after the service mutex has been
//! released; an `Arc<ModuleLease>` pins a module while an operation is in
//! flight, so closing a token cannot unload code underneath a reader.

use std::{
  collections::HashMap,
  ffi::c_void,
  io::Read,
  mem::size_of,
  path::PathBuf,
  sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering}
  }
};

use andromeda_abi::{
  AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_PARTIAL, AN_STATUS_REVOKED, AN_STATUS_STALE, AnHeader, AnMemoryRegionV1, AnModuleV1, AnStatus
};
use windows::{
  Win32::{
    Foundation::{FreeLibrary, HMODULE},
    System::{
      Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory},
      LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW},
      Memory::{
        MEM_COMMIT, MEM_IMAGE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, PAGE_WRITECOPY, VirtualQuery
      },
      Threading::GetCurrentProcess
    }
  },
  core::PCWSTR
};

mod hash;

const ABI_MAJOR: u32 = 1;
const ABI_MINOR: u32 = 0;
const MAX_READ_WRITE: u64 = 16 * 1024 * 1024;
const MAX_SCAN_RANGE: u64 = 64 * 1024 * 1024;
const MAX_ACTIVE_SCAN_BYTES: u64 = 256 * 1024 * 1024;
const MAX_SESSION_MODULES: usize = 64;
const SCAN_CHUNK: usize = 64 * 1024;
const AMD64_MACHINE: u32 = 0x8664;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanError {
  pub status: AnStatus,
  pub count: u32
}

struct ModuleLease {
  module: HMODULE,
  info: AnModuleV1
}

struct ModuleHandleGuard(Option<HMODULE>);

impl Drop for ModuleHandleGuard {
  fn drop(&mut self) {
    if let Some(module) = self.0.take() {
      unsafe {
        let _ = FreeLibrary(module);
      }
    }
  }
}

impl ModuleHandleGuard {
  fn into_inner(mut self) -> HMODULE {
    self.0.take().expect("module handle guard already consumed")
  }
}

// HMODULE is a process loader handle, not a borrowed UI object or an external
// callback context.  The lease owns one GetModuleHandleExW reference and all
// operations use copied scalar metadata; sharing the lease only shares that
// loader reference across service workers.
unsafe impl Send for ModuleLease {}
unsafe impl Sync for ModuleLease {}

impl Drop for ModuleLease {
  fn drop(&mut self) {
    unsafe {
      let _ = FreeLibrary(self.module);
    }
  }
}

struct Session {
  modules: HashMap<(u64, u64), Arc<ModuleLease>>
}

struct State {
  sessions: HashMap<u64, Session>,
  revoked: std::collections::HashSet<u64>
}

struct Inner {
  state: Mutex<State>,
  next_generation: AtomicU64,
  active_scan_bytes: AtomicU64
}

/// Thread-safe implementation of the common runtime services.
#[derive(Clone)]
pub struct CommonServices {
  inner: Arc<Inner>
}

impl CommonServices {
  pub fn new() -> Self {
    Self {
      inner: Arc::new(Inner {
        state: Mutex::new(State {
          sessions: HashMap::new(),
          revoked: std::collections::HashSet::new()
        }),
        next_generation: AtomicU64::new(1),
        active_scan_bytes: AtomicU64::new(0)
      })
    }
  }

  pub fn query(&self, address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
    query_region(address)
  }

  pub unsafe fn read(&self, address: u64, buffer: *mut u8, len: u64) -> (AnStatus, u64) {
    unsafe { transfer(address, buffer, len, false) }
  }

  pub unsafe fn write(&self, address: u64, buffer: *const u8, len: u64) -> (AnStatus, u64) {
    unsafe { transfer(address, buffer as *mut u8, len, true) }
  }

  pub fn open_module(&self, session_id: u64, name: &str) -> Result<AnModuleV1, AnStatus> {
    {
      let state = self.inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
      if state.revoked.contains(&session_id) {
        return Err(AN_STATUS_REVOKED);
      }
      if state
        .sessions
        .get(&session_id)
        .map_or(false, |session| session.modules.len() >= MAX_SESSION_MODULES)
      {
        return Err(AN_STATUS_NOT_READY);
      }
    }

    let module = Arc::new(resolve_module(
      name,
      self.inner.next_generation.fetch_add(1, Ordering::Relaxed)
    )?);
    let info = module.info;
    let mut state = self.inner.state.lock().map_err(|_| AN_STATUS_NOT_READY)?;
    if state.revoked.contains(&session_id) {
      return Err(AN_STATUS_REVOKED);
    }
    let session = state.sessions.entry(session_id).or_insert_with(|| Session {
      modules: HashMap::new()
    });
    if session.modules.len() >= MAX_SESSION_MODULES {
      return Err(AN_STATUS_NOT_READY);
    }
    session.modules.insert((info.handle, info.generation), module);
    Ok(info)
  }

  pub fn close_module(&self, session_id: u64, handle: u64, generation: u64) -> AnStatus {
    let lease = {
      let Ok(mut state) = self.inner.state.lock() else {
        return AN_STATUS_NOT_READY;
      };
      if state.revoked.contains(&session_id) {
        return AN_STATUS_REVOKED;
      }
      let Some(session) = state.sessions.get_mut(&session_id) else {
        return AN_STATUS_STALE;
      };
      let Some(lease) = session.modules.remove(&(handle, generation)) else {
        return AN_STATUS_STALE;
      };
      lease
    };
    drop(lease);
    AN_OK
  }

  pub fn scan(
    &self,
    session_id: u64,
    handle: u64,
    generation: u64,
    start_offset: u64,
    length: u64,
    pattern: &[u8],
    mask: &[u8],
    expected_count: u32
  ) -> Result<Vec<u64>, ScanError> {
    if pattern.is_empty() ||
      pattern.len() > 256 ||
      mask.len() != pattern.len() ||
      mask.iter().any(|value| *value > 1) ||
      expected_count == 0 ||
      expected_count > 8192 ||
      length == 0 ||
      length > MAX_SCAN_RANGE
    {
      return Err(ScanError {
        status: AN_STATUS_INVALID_ARGUMENT,
        count: 0
      });
    }
    let lease = {
      let state = self.inner.state.lock().map_err(|_| ScanError {
        status: AN_STATUS_NOT_READY,
        count: 0
      })?;
      if state.revoked.contains(&session_id) {
        return Err(ScanError {
          status: AN_STATUS_REVOKED,
          count: 0
        });
      }
      let Some(session) = state.sessions.get(&session_id) else {
        return Err(ScanError {
          status: AN_STATUS_STALE,
          count: 0
        });
      };
      session.modules.get(&(handle, generation)).cloned().ok_or(ScanError {
        status: AN_STATUS_STALE,
        count: 0
      })?
    };
    let end = start_offset.checked_add(length).ok_or(ScanError {
      status: AN_STATUS_INVALID_ARGUMENT,
      count: 0
    })?;
    if end > lease.info.size {
      return Err(ScanError {
        status: AN_STATUS_INVALID_ARGUMENT,
        count: 0
      });
    }
    let active = &self.inner.active_scan_bytes;
    reserve_scan_bytes(active, length).ok_or(ScanError {
      status: AN_STATUS_NOT_READY,
      count: 0
    })?;
    let _scan_guard = ScanBudget { active, length };
    let absolute_base = lease.info.base.checked_add(start_offset).ok_or(ScanError {
      status: AN_STATUS_INVALID_ARGUMENT,
      count: 0
    })?;
    absolute_base.checked_add(length).ok_or(ScanError {
      status: AN_STATUS_INVALID_ARGUMENT,
      count: 0
    })?;
    scan_memory(absolute_base, length, pattern, mask, expected_count)
  }

  pub fn revoke_session(&self, session_id: u64) {
    let session = if let Ok(mut state) = self.inner.state.lock() {
      let session = state.sessions.remove(&session_id);
      state.revoked.insert(session_id);
      session
    } else {
      None
    };
    // Do not run ModuleLease::drop/FreeLibrary while holding the state lock.
    drop(session);
  }
}

impl Default for CommonServices {
  fn default() -> Self {
    Self::new()
  }
}

struct ScanBudget<'a> {
  active: &'a AtomicU64,
  length: u64
}

impl Drop for ScanBudget<'_> {
  fn drop(&mut self) {
    self.active.fetch_sub(self.length, Ordering::AcqRel);
  }
}

fn reserve_scan_bytes(active: &AtomicU64, length: u64) -> Option<()> {
  let mut current = active.load(Ordering::Acquire);
  loop {
    let next = current.checked_add(length)?;
    if next > MAX_ACTIVE_SCAN_BYTES {
      return None;
    }
    match active.compare_exchange_weak(current, next, Ordering::AcqRel, Ordering::Acquire) {
      Ok(_) => return Some(()),
      Err(observed) => current = observed
    }
  }
}

fn header() -> AnHeader {
  AnHeader {
    struct_size: size_of::<AnMemoryRegionV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  }
}

unsafe fn transfer(address: u64, buffer: *mut u8, len: u64, write: bool) -> (AnStatus, u64) {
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

fn query_region(address: u64) -> Result<AnMemoryRegionV1, AnStatus> {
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

fn scan_memory(base: u64, length: u64, pattern: &[u8], mask: &[u8], expected: u32) -> Result<Vec<u64>, ScanError> {
  let mut matches = Vec::new();
  let mut offset = 0u64;
  let mut previous_end = base;
  let mut tail = Vec::new();
  while offset < length {
    let chunk_len = (length - offset).min(SCAN_CHUNK as u64) as usize;
    let mut bytes = vec![0u8; chunk_len];
    let (status, actual) = unsafe { transfer(base + offset, bytes.as_mut_ptr(), chunk_len as u64, false) };
    if status != AN_OK || actual != chunk_len as u64 {
      return Err(ScanError {
        status: if actual == 0 { AN_STATUS_FAULT } else { AN_STATUS_PARTIAL },
        count: matches.len() as u32
      });
    }
    if base + offset != previous_end {
      tail.clear();
    }
    let tail_len = tail.len();
    let mut combined = tail;
    combined.extend_from_slice(&bytes);
    if combined.len() >= pattern.len() {
      for index in 0..=combined.len() - pattern.len() {
        let address = base + offset - tail_len as u64 + index as u64;
        if address + pattern.len() as u64 <= base + offset {
          continue;
        }
        if matcher(&combined[index..index + pattern.len()], pattern, mask) {
          matches.push(address);
          if matches.len() as u32 > expected {
            return Err(ScanError {
              status: AN_STATUS_AMBIGUOUS,
              count: matches.len() as u32
            });
          }
        }
      }
    }
    let keep = pattern.len().saturating_sub(1).min(combined.len());
    tail = combined[combined.len() - keep..].to_vec();
    offset += chunk_len as u64;
    previous_end = base + offset;
  }
  match matches.len() as u32 {
    count if count == expected => Ok(matches),
    count if count < expected => Err(ScanError {
      status: AN_STATUS_NOT_FOUND,
      count
    }),
    count => Err(ScanError {
      status: AN_STATUS_AMBIGUOUS,
      count
    })
  }
}

fn matcher(bytes: &[u8], pattern: &[u8], mask: &[u8]) -> bool {
  bytes
    .iter()
    .zip(pattern)
    .zip(mask)
    .all(|((byte, wanted), kind)| *kind == 0 || byte == wanted)
}

fn resolve_module(name: &str, generation: u64) -> Result<ModuleLease, AnStatus> {
  if name.bytes().any(|byte| byte == 0) || name.contains(['/', '\\']) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let mut module = HMODULE::default();
  let mut wide_name = name.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
  unsafe {
    let result = if name.is_empty() {
      // With flags zero and a null name Windows returns the current
      // executable, not the DLL containing this Rust helper.
      GetModuleHandleExW(0, PCWSTR::null(), &mut module)
    } else {
      GetModuleHandleExW(0, PCWSTR(wide_name.as_mut_ptr()), &mut module)
    };
    result.map_err(|_| AN_STATUS_NOT_FOUND)?;
  }
  let guard = ModuleHandleGuard(Some(module));
  let path = module_path(module).ok_or(AN_STATUS_NOT_FOUND)?;
  if !name.is_empty() && !module_name_matches(name, &path) {
    return Err(AN_STATUS_NOT_FOUND);
  }
  let image = parse_image(module).ok_or(AN_STATUS_FAULT)?;
  let (file_identity, sha256) = hash::inspect_file(&path).map_err(|_| AN_STATUS_FAULT)?;
  if file_identity != (image.machine, image.timestamp, image.size) {
    return Err(AN_STATUS_FAULT);
  }
  let module = guard.into_inner();
  Ok(ModuleLease {
    module,
    info: AnModuleV1 {
      header: AnHeader {
        struct_size: size_of::<AnModuleV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      handle: module.0 as usize as u64,
      generation,
      base: module.0 as usize as u64,
      size: image.size,
      timestamp: image.timestamp,
      machine: image.machine,
      sha256
    }
  })
}

struct ImageInfo {
  size: u64,
  timestamp: u32,
  machine: u32
}

fn parse_image(module: HMODULE) -> Option<ImageInfo> {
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

fn read_loaded(address: u64, output: &mut [u8]) -> Option<()> {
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

fn module_path(module: HMODULE) -> Option<PathBuf> {
  let mut path = vec![0u16; 512];
  loop {
    let length = unsafe { GetModuleFileNameW(Some(module), &mut path) } as usize;
    if length == 0 {
      return None;
    }
    if length < path.len() - 1 {
      path.truncate(length);
      return Some(PathBuf::from(String::from_utf16_lossy(&path)));
    }
    if path.len() >= 32768 {
      return None;
    }
    path.resize(path.len() * 2, 0);
  }
}

fn module_name_matches(requested: &str, path: &PathBuf) -> bool {
  let requested = requested.rsplit(['\\', '/']).next().unwrap_or(requested);
  path
    .file_name()
    .and_then(|name| name.to_str())
    .map_or(false, |actual| actual.eq_ignore_ascii_case(requested))
}

#[cfg(test)]
mod tests {
  use super::*;
  use windows::Win32::System::LibraryLoader::GetModuleHandleW;
  use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_NOACCESS, PAGE_READONLY, PAGE_READWRITE, VirtualAlloc, VirtualFree,
    VirtualProtect
  };

  #[test]
  fn matcher_distinguishes_zero_wildcard_from_one_literal() {
    assert!(matcher(&[0x90, 0x42], &[0, 0x42], &[0, 1]));
    assert!(!matcher(&[0x90, 0x41], &[0, 0x42], &[0, 1]));
    assert!(!matcher(&[0x90, 0x42], &[0, 0x42], &[1, 1]));
  }

  #[test]
  fn current_module_lease_reads_scans_hashes_and_revokes() {
    let services = CommonServices::new();
    let module = services.open_module(41, "").expect("current module lease");
    assert_eq!(module.machine, AMD64_MACHINE);
    assert_eq!(module.base, unsafe {
      GetModuleHandleW(None).expect("main executable").0 as u64
    });
    let mut mz = [0u8; 2];
    let (status, count) = unsafe { services.read(module.base, mz.as_mut_ptr(), mz.len() as u64) };
    assert_eq!((status, count), (AN_OK, 2));
    assert_eq!(mz, [b'M', b'Z']);
    let matches = services
      .scan(41, module.handle, module.generation, 0, 4096, &[b'M', b'Z'], &[1, 1], 1)
      .expect("unique DOS signature");
    assert_eq!(matches, vec![module.base]);
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[0; 256], &[1; 256], 1)
        .unwrap_err()
        .status,
      AN_STATUS_NOT_FOUND
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[b'M'], &[1], 0)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, 0, 1, &[b'M'], &[2], 1)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(
      services
        .scan(41, module.handle, module.generation, u64::MAX, 1, &[b'M'], &[1], 1)
        .unwrap_err()
        .status,
      AN_STATUS_INVALID_ARGUMENT
    );
    let pinned = {
      let state = services.inner.state.lock().unwrap();
      state
        .sessions
        .get(&41)
        .unwrap()
        .modules
        .get(&(module.handle, module.generation))
        .unwrap()
        .clone()
    };
    assert_eq!(services.close_module(41, module.handle, module.generation), AN_OK);
    assert!(
      module_path(pinned.module).is_some(),
      "in-flight Arc keeps module loaded"
    );
    drop(pinned);
    assert_eq!(
      services.close_module(41, module.handle, module.generation),
      AN_STATUS_STALE
    );
    assert_eq!(
      services.close_module(42, module.handle, module.generation),
      AN_STATUS_STALE
    );
    services.revoke_session(41);
    assert_eq!(services.open_module(41, "").unwrap_err(), AN_STATUS_REVOKED);
  }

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

  #[test]
  fn scanner_reports_repeated_matches_and_zero_literal_semantics() {
    let page = unsafe { VirtualAlloc(None, 131072, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) };
    assert!(!page.is_null(), "test allocation");
    let bytes = [0u8, 0x7f, 0, 0x7f];
    unsafe {
      std::ptr::copy_nonoverlapping(bytes.as_ptr(), page as *mut u8, bytes.len());
    }
    let base = page as u64;
    assert_eq!(
      scan_memory(base, bytes.len() as u64, &[0], &[1], 2).unwrap(),
      vec![base, base + 2]
    );
    assert_eq!(scan_memory(base, bytes.len() as u64, &[0], &[0], 4).unwrap().len(), 4);
    assert_eq!(
      scan_memory(base, bytes.len() as u64, &[0x7f], &[1], 1),
      Err(ScanError {
        status: AN_STATUS_AMBIGUOUS,
        count: 2
      })
    );
    let edge = unsafe { (page as *mut u8).add(SCAN_CHUNK - 1) };
    unsafe {
      std::ptr::copy_nonoverlapping([0xa5, 0x5a].as_ptr(), edge, 2);
    }
    assert_eq!(
      scan_memory(base, (SCAN_CHUNK + 2) as u64, &[0xa5, 0x5a], &[1, 1], 1).unwrap(),
      vec![base + (SCAN_CHUNK - 1) as u64]
    );
    unsafe {
      let _ = VirtualFree(page, 0, MEM_RELEASE);
    }
  }
}
