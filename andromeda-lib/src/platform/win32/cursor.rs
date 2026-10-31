//! Bounded main-executable `user32!SetCursor` IAT ownership.
//!
//! PE inspection uses small checked `ReadProcessMemory` reads.  The detour is
//! deliberately allocation-free and lock-free: it validates a bounded claim
//! snapshot, checks the live binding/configuration atomics, and either returns
//! the real current cursor or calls the retained import target.

use std::{
  ffi::c_void,
  mem::size_of,
  sync::{
    OnceLock,
    atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU64, Ordering}
  }
};

use windows::Win32::{
  Foundation::{HANDLE, HMODULE, HWND},
  System::{
    LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GetModuleHandleExW, GetModuleHandleW},
    Memory::{
      MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
      PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect, VirtualQuery
    },
    Threading::GetCurrentProcess
  },
  UI::WindowsAndMessaging::{GetCursor, HCURSOR, SetCursor}
};
use windows_core::PCWSTR;

const STATUS_UNKNOWN: u8 = 0;
const STATUS_INSTALLED: u8 = 1;
const STATUS_FAILED: u8 = 2;
const STATUS_RESTORED: u8 = 4;
const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
const IMAGE_NT_SIGNATURE: u32 = 0x0000_4550;
const IMAGE_NT_OPTIONAL_HDR64_MAGIC: u16 = 0x20b;
const IMAGE_DIRECTORY_ENTRY_IMPORT: usize = 1;
const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS_VALUE: u32 = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS;
const MAX_IMPORT_DESCRIPTORS: usize = 4096;
const MAX_THUNKS: usize = 4096;
const MAX_NAME: usize = 256;
const MAX_IMAGE_SIZE: usize = 0x4000_0000;

static STATUS: AtomicU8 = AtomicU8::new(STATUS_UNKNOWN);
static ENABLED: AtomicBool = AtomicBool::new(true);
static INVALIDATION_EPOCH: AtomicU64 = AtomicU64::new(0);
static ELIGIBLE: AtomicBool = AtomicBool::new(false);
static ELIGIBLE_HWND: AtomicIsize = AtomicIsize::new(0);
static ELIGIBLE_GENERATION: AtomicU64 = AtomicU64::new(0);
static ELIGIBLE_EPOCH: AtomicU64 = AtomicU64::new(0);
static WINDOW_WRITER: AtomicBool = AtomicBool::new(false);
static CLAIMED: AtomicBool = AtomicBool::new(false);
static CLAIM_HWND: AtomicIsize = AtomicIsize::new(0);
static CLAIM_GENERATION: AtomicU64 = AtomicU64::new(0);
static CLAIM_EPOCH: AtomicU64 = AtomicU64::new(0);
static CLAIM_SEQUENCE: AtomicU64 = AtomicU64::new(0);
static SLOT: AtomicIsize = AtomicIsize::new(0);
static ORIGINAL: AtomicIsize = AtomicIsize::new(0);
static FORWARDING: OnceLock<ForwardingOwner> = OnceLock::new();
static INSTALL: OnceLock<Result<(), CursorInstallError>> = OnceLock::new();

#[link(name = "kernel32")]
unsafe extern "system" {
  fn ReadProcessMemory(
    process: HANDLE,
    address: *const c_void,
    buffer: *mut c_void,
    length: usize,
    read: *mut usize
  ) -> i32;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CursorInstallError {
  ModuleUnavailable,
  ReadFailed,
  BadPeHeaders,
  UnsupportedImage,
  MissingImports,
  ImportNotFound,
  DuplicateImport,
  InvalidSlot,
  PreviousNotExecutable,
  PreviousModuleUnavailable,
  PayloadModuleUnavailable,
  ProtectionFailed,
  CasFailed
}

impl std::fmt::Display for CursorInstallError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(match self {
      Self::ModuleUnavailable => "main executable unavailable",
      Self::ReadFailed => "checked process-memory read failed",
      Self::BadPeHeaders => "invalid AMD64 PE headers",
      Self::UnsupportedImage => "unsupported non-AMD64 PE image",
      Self::MissingImports => "bounded import directory unavailable or unterminated",
      Self::ImportNotFound => "unique user32!SetCursor import not found",
      Self::DuplicateImport => "user32!SetCursor import is not unique",
      Self::InvalidSlot => "SetCursor IAT slot is invalid",
      Self::PreviousNotExecutable => "SetCursor import target is not executable",
      Self::PreviousModuleUnavailable => "SetCursor import module could not be retained",
      Self::PayloadModuleUnavailable => "payload module could not be retained",
      Self::ProtectionFailed => "SetCursor IAT protection change failed",
      Self::CasFailed => "SetCursor IAT changed before replacement"
    })
  }
}

#[derive(Clone, Copy)]
struct ForwardingOwner {
  previous: usize,
  _previous_module: usize,
  _payload_module: usize
}

trait ReadAt {
  fn read_at(&self, offset: usize, buffer: &mut [u8]) -> Result<(), CursorInstallError>;
}

struct ProcessReader {
  base: usize,
  size: usize
}

impl ReadAt for ProcessReader {
  fn read_at(&self, offset: usize, buffer: &mut [u8]) -> Result<(), CursorInstallError> {
    let end = offset.checked_add(buffer.len()).ok_or(CursorInstallError::ReadFailed)?;
    if end > self.size {
      return Err(CursorInstallError::ReadFailed);
    }
    let address = self.base.checked_add(offset).ok_or(CursorInstallError::ReadFailed)? as *const c_void;
    let mut read = 0usize;
    let ok = unsafe {
      ReadProcessMemory(
        GetCurrentProcess(),
        address,
        buffer.as_mut_ptr().cast(),
        buffer.len(),
        &mut read
      )
    } != 0;
    (ok && read == buffer.len())
      .then_some(())
      .ok_or(CursorInstallError::ReadFailed)
  }
}

struct SliceReader<'a>(&'a [u8]);

impl ReadAt for SliceReader<'_> {
  fn read_at(&self, offset: usize, buffer: &mut [u8]) -> Result<(), CursorInstallError> {
    let end = offset.checked_add(buffer.len()).ok_or(CursorInstallError::ReadFailed)?;
    let source = self.0.get(offset..end).ok_or(CursorInstallError::ReadFailed)?;
    buffer.copy_from_slice(source);
    Ok(())
  }
}

fn read_u16<R: ReadAt>(reader: &R, offset: usize) -> Result<u16, CursorInstallError> {
  let mut bytes = [0u8; 2];
  reader.read_at(offset, &mut bytes)?;
  Ok(u16::from_le_bytes(bytes))
}

fn read_u32<R: ReadAt>(reader: &R, offset: usize) -> Result<u32, CursorInstallError> {
  let mut bytes = [0u8; 4];
  reader.read_at(offset, &mut bytes)?;
  Ok(u32::from_le_bytes(bytes))
}

fn read_u64<R: ReadAt>(reader: &R, offset: usize) -> Result<u64, CursorInstallError> {
  let mut bytes = [0u8; 8];
  reader.read_at(offset, &mut bytes)?;
  Ok(u64::from_le_bytes(bytes))
}

fn checked_rva(image_size: usize, rva: u32, length: usize) -> Result<usize, CursorInstallError> {
  let offset = usize::try_from(rva).map_err(|_| CursorInstallError::MissingImports)?;
  offset
    .checked_add(length)
    .filter(|end| *end <= image_size)
    .map(|_| offset)
    .ok_or(CursorInstallError::MissingImports)
}

fn read_string<R: ReadAt>(reader: &R, image_size: usize, rva: u32) -> Result<[u8; MAX_NAME], CursorInstallError> {
  let start = checked_rva(image_size, rva, 1)?;
  let mut bytes = [0u8; MAX_NAME];
  for (index, byte) in bytes.iter_mut().enumerate() {
    let offset = start.checked_add(index).ok_or(CursorInstallError::MissingImports)?;
    if offset >= image_size {
      return Err(CursorInstallError::MissingImports);
    }
    reader.read_at(offset, std::slice::from_mut(byte))?;
    if *byte == 0 {
      return Ok(bytes);
    }
  }
  Err(CursorInstallError::MissingImports)
}

fn string_is(value: &[u8; MAX_NAME], expected: &[u8]) -> bool {
  value.iter().position(|byte| *byte == 0).is_some_and(|length| {
    length == expected.len() &&
      value[..length]
        .iter()
        .zip(expected)
        .all(|(left, right)| left.to_ascii_lowercase() == right.to_ascii_lowercase())
  })
}

fn find_set_cursor_slot<R: ReadAt>(reader: &R, image_size: usize) -> Result<usize, CursorInstallError> {
  if read_u16(reader, 0).map_err(|_| CursorInstallError::BadPeHeaders)? != 0x5a4d {
    return Err(CursorInstallError::BadPeHeaders);
  }
  let nt = usize::try_from(read_u32(reader, 0x3c).map_err(|_| CursorInstallError::BadPeHeaders)?)
    .map_err(|_| CursorInstallError::BadPeHeaders)?;
  if read_u32(reader, nt).map_err(|_| CursorInstallError::BadPeHeaders)? != IMAGE_NT_SIGNATURE {
    return Err(CursorInstallError::BadPeHeaders);
  }
  let file_header = nt.checked_add(4).ok_or(CursorInstallError::BadPeHeaders)?;
  if read_u16(reader, file_header).map_err(|_| CursorInstallError::BadPeHeaders)? != IMAGE_FILE_MACHINE_AMD64 {
    return Err(CursorInstallError::UnsupportedImage);
  }
  let optional = file_header.checked_add(20).ok_or(CursorInstallError::BadPeHeaders)?;
  let optional_size = usize::from(read_u16(reader, file_header + 16).map_err(|_| CursorInstallError::BadPeHeaders)?);
  if optional_size < 128 ||
    read_u16(reader, optional).map_err(|_| CursorInstallError::BadPeHeaders)? != IMAGE_NT_OPTIONAL_HDR64_MAGIC
  {
    return Err(CursorInstallError::UnsupportedImage);
  }
  if optional
    .checked_add(optional_size)
    .ok_or(CursorInstallError::BadPeHeaders)? >
    image_size
  {
    return Err(CursorInstallError::BadPeHeaders);
  }
  if read_u32(reader, optional + 108).map_err(|_| CursorInstallError::BadPeHeaders)? <=
    IMAGE_DIRECTORY_ENTRY_IMPORT as u32
  {
    return Err(CursorInstallError::MissingImports);
  }
  let directory = optional
    .checked_add(112 + IMAGE_DIRECTORY_ENTRY_IMPORT * 8)
    .ok_or(CursorInstallError::MissingImports)?;
  let import_rva = read_u32(reader, directory).map_err(|_| CursorInstallError::MissingImports)?;
  let import_size = usize::try_from(read_u32(reader, directory + 4).map_err(|_| CursorInstallError::MissingImports)?)
    .map_err(|_| CursorInstallError::MissingImports)?;
  if import_size < 20 {
    return Err(CursorInstallError::MissingImports);
  }
  let import_offset = checked_rva(image_size, import_rva, import_size)?;
  let descriptor_count = (import_size / 20).min(MAX_IMPORT_DESCRIPTORS);
  let mut found = None;
  let mut terminated = false;
  for descriptor_index in 0..descriptor_count {
    let descriptor = import_offset + descriptor_index * 20;
    let original_first_thunk = read_u32(reader, descriptor).map_err(|_| CursorInstallError::MissingImports)?;
    let name_rva = read_u32(reader, descriptor + 12).map_err(|_| CursorInstallError::MissingImports)?;
    let first_thunk = read_u32(reader, descriptor + 16).map_err(|_| CursorInstallError::MissingImports)?;
    if original_first_thunk == 0 && name_rva == 0 && first_thunk == 0 {
      terminated = true;
      break;
    }
    if original_first_thunk == 0 || first_thunk == 0 || name_rva == 0 {
      return Err(CursorInstallError::MissingImports);
    }
    let name = read_string(reader, image_size, name_rva)?;
    if !string_is(&name, b"user32.dll") {
      continue;
    }
    let original_offset = checked_rva(image_size, original_first_thunk, 8)?;
    let first_offset = checked_rva(image_size, first_thunk, 8)?;
    let mut thunk_terminated = false;
    for thunk_index in 0..MAX_THUNKS {
      let delta = thunk_index.checked_mul(8).ok_or(CursorInstallError::MissingImports)?;
      let original = read_u64(
        reader,
        original_offset
          .checked_add(delta)
          .ok_or(CursorInstallError::MissingImports)?
      )?;
      let slot = first_offset
        .checked_add(delta)
        .ok_or(CursorInstallError::MissingImports)?;
      if original == 0 {
        thunk_terminated = true;
        break;
      }
      if original & (1u64 << 63) != 0 {
        continue;
      }
      let name_rva = u32::try_from(original).map_err(|_| CursorInstallError::MissingImports)?;
      let name_rva = name_rva.checked_add(2).ok_or(CursorInstallError::MissingImports)?;
      let imported_name = read_string(reader, image_size, name_rva)?;
      if string_is(&imported_name, b"SetCursor") {
        if found.replace(slot).is_some() {
          return Err(CursorInstallError::DuplicateImport);
        }
      }
    }
    if !thunk_terminated {
      return Err(CursorInstallError::MissingImports);
    }
  }
  if !terminated {
    return Err(CursorInstallError::MissingImports);
  }
  found.ok_or(CursorInstallError::ImportNotFound)
}

fn is_executable(address: usize) -> bool {
  let mut info = MEMORY_BASIC_INFORMATION::default();
  let size = unsafe {
    VirtualQuery(
      Some(address as *const c_void),
      &mut info,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  size != 0 && info.State == MEM_COMMIT && is_executable_protection(info.Protect)
}

fn is_executable_protection(protection: PAGE_PROTECTION_FLAGS) -> bool {
  protection.0 & PAGE_GUARD.0 == 0 &&
    matches!(
      protection.0 & 0xff,
      value if value == PAGE_EXECUTE.0 || value == PAGE_EXECUTE_READ.0 || value == PAGE_EXECUTE_READWRITE.0 || value == PAGE_EXECUTE_WRITECOPY.0
    )
}

fn retain_module(address: usize) -> Option<usize> {
  let mut module = HMODULE::default();
  unsafe {
    GetModuleHandleExW(
      GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS_VALUE,
      PCWSTR(address as *const u16),
      &mut module
    )
    .ok()
    .is_some()
    .then_some(module.0 as usize)
  }
}

unsafe fn install() -> Result<(), CursorInstallError> {
  let module = unsafe { GetModuleHandleW(PCWSTR::null()) }.map_err(|_| CursorInstallError::ModuleUnavailable)?;
  let base = module.0 as usize;
  if base == 0 {
    return Err(CursorInstallError::ModuleUnavailable);
  }
  let mut header = [0u8; 4096];
  let mut read = 0usize;
  let header_ok = unsafe {
    ReadProcessMemory(
      GetCurrentProcess(),
      base as *const c_void,
      header.as_mut_ptr().cast(),
      header.len(),
      &mut read
    )
  } != 0;
  if !header_ok || read != header.len() {
    return Err(CursorInstallError::ReadFailed);
  }
  let header_reader = SliceReader(&header);
  if read_u16(&header_reader, 0).map_err(|_| CursorInstallError::BadPeHeaders)? != 0x5a4d {
    return Err(CursorInstallError::BadPeHeaders);
  }
  let nt = usize::try_from(read_u32(&header_reader, 0x3c).map_err(|_| CursorInstallError::BadPeHeaders)?)
    .map_err(|_| CursorInstallError::BadPeHeaders)?;
  let optional = nt.checked_add(4 + 20).ok_or(CursorInstallError::BadPeHeaders)?;
  if read_u16(&header_reader, nt + 4).map_err(|_| CursorInstallError::BadPeHeaders)? != IMAGE_FILE_MACHINE_AMD64 ||
    read_u16(&header_reader, optional).map_err(|_| CursorInstallError::BadPeHeaders)? !=
      IMAGE_NT_OPTIONAL_HDR64_MAGIC
  {
    return Err(CursorInstallError::UnsupportedImage);
  }
  let image_size =
    usize::try_from(read_u32(&header_reader, optional + 56).map_err(|_| CursorInstallError::BadPeHeaders)?)
      .map_err(|_| CursorInstallError::BadPeHeaders)?;
  let headers_size =
    usize::try_from(read_u32(&header_reader, optional + 60).map_err(|_| CursorInstallError::BadPeHeaders)?)
      .map_err(|_| CursorInstallError::BadPeHeaders)?;
  if !(4096..=MAX_IMAGE_SIZE).contains(&image_size) || headers_size < optional + 128 || headers_size > image_size {
    return Err(CursorInstallError::BadPeHeaders);
  }
  let reader = ProcessReader { base, size: image_size };
  let slot_offset = find_set_cursor_slot(&reader, image_size)?;
  let slot_address = base.checked_add(slot_offset).ok_or(CursorInstallError::InvalidSlot)?;
  let mut slot_info = MEMORY_BASIC_INFORMATION::default();
  let queried = unsafe {
    VirtualQuery(
      Some(slot_address as *const c_void),
      &mut slot_info,
      size_of::<MEMORY_BASIC_INFORMATION>()
    )
  };
  if slot_offset % size_of::<usize>() != 0 || queried == 0 || slot_info.State != MEM_COMMIT {
    return Err(CursorInstallError::InvalidSlot);
  }
  let original = read_u64(&reader, slot_offset)? as usize;
  if original == 0 || original == set_cursor_detour as *const () as usize || !is_executable(original) {
    return Err(CursorInstallError::PreviousNotExecutable);
  }
  let previous_module = retain_module(original).ok_or(CursorInstallError::PreviousModuleUnavailable)?;
  let payload_module =
    retain_module(set_cursor_detour as *const () as usize).ok_or(CursorInstallError::PayloadModuleUnavailable)?;
  let owner = ForwardingOwner {
    previous: original,
    _previous_module: previous_module,
    _payload_module: payload_module
  };
  FORWARDING.set(owner).map_err(|_| CursorInstallError::CasFailed)?;
  ORIGINAL.store(original as isize, Ordering::Release);
  SLOT.store(slot_address as isize, Ordering::Release);

  let mut old = PAGE_PROTECTION_FLAGS(0);
  let temporary = if is_executable_protection(slot_info.Protect) {
    PAGE_EXECUTE_READWRITE
  } else {
    PAGE_READWRITE
  };
  if unsafe { VirtualProtect(slot_address as *const c_void, size_of::<usize>(), temporary, &mut old) }.is_err() {
    return Err(CursorInstallError::ProtectionFailed);
  }
  let slot_atomic = unsafe { &*(slot_address as *const AtomicIsize) };
  let replaced = slot_atomic.compare_exchange(
    original as isize,
    set_cursor_detour as *const () as isize,
    Ordering::AcqRel,
    Ordering::Acquire
  );
  let mut ignored = PAGE_PROTECTION_FLAGS(0);
  let protection_ok =
    unsafe { VirtualProtect(slot_address as *const c_void, size_of::<usize>(), old, &mut ignored) }.is_ok();
  if replaced.is_err() || !protection_ok {
    STATUS.store(STATUS_FAILED, Ordering::Release);
    return if !protection_ok {
      Err(CursorInstallError::ProtectionFailed)
    } else {
      Err(CursorInstallError::CasFailed)
    };
  }
  STATUS.store(STATUS_INSTALLED, Ordering::Release);
  Ok(())
}

unsafe extern "system" fn set_cursor_detour(cursor: HCURSOR) -> HCURSOR {
  let sequence = CLAIM_SEQUENCE.load(Ordering::Acquire);
  if sequence & 1 == 0 {
    let claimed = CLAIMED.load(Ordering::Acquire);
    let claim_hwnd = CLAIM_HWND.load(Ordering::Acquire);
    let claim_generation = CLAIM_GENERATION.load(Ordering::Acquire);
    let claim_epoch = CLAIM_EPOCH.load(Ordering::Acquire);
    let invalidation_epoch = INVALIDATION_EPOCH.load(Ordering::Acquire);
    let enabled = ENABLED.load(Ordering::Acquire);
    let status = STATUS.load(Ordering::Acquire);
    let bound_hwnd = super::state::BOUND_HWND.load(Ordering::Acquire);
    let generation = super::state::WINDOW_GENERATION.load(Ordering::Acquire);
    let final_sequence = CLAIM_SEQUENCE.load(Ordering::Acquire);
    let final_epoch = INVALIDATION_EPOCH.load(Ordering::Acquire);
    let final_enabled = ENABLED.load(Ordering::Acquire);
    if sequence == final_sequence &&
      claimed &&
      enabled &&
      final_enabled &&
      status == STATUS_INSTALLED &&
      claim_hwnd != 0 &&
      claim_hwnd == bound_hwnd &&
      claim_generation != 0 &&
      claim_generation == generation &&
      claim_epoch == invalidation_epoch &&
      invalidation_epoch == final_epoch
    {
      return unsafe { GetCursor() };
    }
  }
  let Some(owner) = FORWARDING.get() else {
    return cursor;
  };
  let function: unsafe extern "system" fn(HCURSOR) -> HCURSOR = unsafe { std::mem::transmute(owner.previous) };
  unsafe { function(cursor) }
}

pub(crate) fn initialize_cursor_hook() {
  let result = INSTALL.get_or_init(|| unsafe { install() });
  if let Err(error) = result {
    STATUS.store(STATUS_FAILED, Ordering::Release);
    log::warn!("cursor interception disabled: {error}");
  }
}

#[cfg(andromeda_cursor_fixture)]
pub(crate) fn fixture_hook_installed() -> bool {
  STATUS.load(Ordering::Acquire) == STATUS_INSTALLED
}

pub(crate) fn set_override_host_cursor(enabled: bool) {
  if enabled {
    INVALIDATION_EPOCH.fetch_add(1, Ordering::AcqRel);
    ENABLED.store(true, Ordering::Release);
  } else {
    ENABLED.store(false, Ordering::Release);
    INVALIDATION_EPOCH.fetch_add(1, Ordering::AcqRel);
  }
  queue_cursor_refresh();
}

pub(crate) fn publish_eligibility(
  hwnd: HWND,
  generation: u64,
  observed_epoch: u64,
  focused: bool,
  hover: bool,
  drag: bool
) {
  if !acquire_window_writer() {
    invalidate_from_any_thread();
    return;
  }
  if INVALIDATION_EPOCH.load(Ordering::Acquire) != observed_epoch {
    release_window_writer();
    queue_cursor_refresh();
    return;
  }
  if super::window::window_generation(hwnd) != Some(generation) {
    clear_eligibility_locked();
    withdraw_claim_locked();
    release_window_writer();
    return;
  }
  let eligible = focused && (hover || drag);
  let unchanged = ELIGIBLE_HWND.load(Ordering::Relaxed) == hwnd.0 as isize &&
    ELIGIBLE_GENERATION.load(Ordering::Relaxed) == generation &&
    ELIGIBLE_EPOCH.load(Ordering::Relaxed) == observed_epoch &&
    ELIGIBLE.load(Ordering::Relaxed) == eligible;
  if unchanged {
    release_window_writer();
    return;
  }
  ELIGIBLE_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
  ELIGIBLE_GENERATION.store(generation, Ordering::Relaxed);
  ELIGIBLE_EPOCH.store(observed_epoch, Ordering::Relaxed);
  ELIGIBLE.store(eligible, Ordering::Release);
  let relinquished = !eligible && withdraw_claim_locked();
  release_window_writer();
  if relinquished {
    dispatch_host_cursor_if_current(hwnd);
  }
}

pub(crate) fn clear_eligibility() {
  if !acquire_window_writer() {
    invalidate_from_any_thread();
    return;
  }
  clear_eligibility_locked();
  let relinquished = withdraw_claim_locked();
  release_window_writer();
  if relinquished {
    let bound = super::state::BOUND_HWND.load(Ordering::Acquire);
    if bound != 0 {
      dispatch_host_cursor_if_current(HWND(bound as *mut c_void));
    }
  }
}

#[cfg(test)]
pub(crate) fn arm_claim(hwnd: HWND) {
  let _ = commit_claim(hwnd, invalidation_epoch());
}

fn eligibility_is_current(hwnd: HWND, observed_epoch: u64) -> bool {
  INVALIDATION_EPOCH.load(Ordering::Acquire) == observed_epoch &&
    ELIGIBLE.load(Ordering::Acquire) &&
    ELIGIBLE_HWND.load(Ordering::Acquire) == hwnd.0 as isize &&
    ELIGIBLE_GENERATION.load(Ordering::Acquire) == super::window::window_generation(hwnd).unwrap_or(0) &&
    ELIGIBLE_EPOCH.load(Ordering::Acquire) == observed_epoch &&
    ENABLED.load(Ordering::Acquire) &&
    STATUS.load(Ordering::Acquire) == STATUS_INSTALLED
}

fn validate_before_cursor_application(hwnd: HWND, observed_epoch: u64) -> bool {
  if !acquire_window_writer() {
    queue_cursor_refresh();
    return false;
  }
  let valid = eligibility_is_current(hwnd, observed_epoch);
  release_window_writer();
  valid
}

fn commit_claim(hwnd: HWND, observed_epoch: u64) -> bool {
  if !acquire_window_writer() {
    queue_cursor_refresh();
    return false;
  }
  if !eligibility_is_current(hwnd, observed_epoch) {
    release_window_writer();
    return false;
  }
  let eligible_generation = ELIGIBLE_GENERATION.load(Ordering::Relaxed);
  CLAIM_SEQUENCE.fetch_add(1, Ordering::AcqRel);
  CLAIM_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
  CLAIM_GENERATION.store(eligible_generation, Ordering::Relaxed);
  CLAIM_EPOCH.store(observed_epoch, Ordering::Relaxed);
  CLAIMED.store(true, Ordering::Release);
  CLAIM_SEQUENCE.fetch_add(1, Ordering::Release);
  release_window_writer();
  true
}

pub(crate) fn withdraw_claim() -> bool {
  if !acquire_window_writer() {
    invalidate_from_any_thread();
    return false;
  }
  let changed = withdraw_claim_locked();
  release_window_writer();
  changed
}

pub(crate) fn invalidate_from_any_thread() {
  INVALIDATION_EPOCH.fetch_add(1, Ordering::AcqRel);
  queue_cursor_refresh();
}

pub(super) fn refresh_after_invalidation(hwnd: HWND, request_generation: u64, request_epoch: u64) {
  if super::state::BOUND_HWND.load(Ordering::Acquire) != hwnd.0 as isize ||
    super::state::WINDOW_GENERATION.load(Ordering::Acquire) != request_generation ||
    INVALIDATION_EPOCH.load(Ordering::Acquire) != request_epoch
  {
    return;
  }
  if !acquire_window_writer() {
    return;
  }
  if super::state::BOUND_HWND.load(Ordering::Acquire) != hwnd.0 as isize ||
    super::state::WINDOW_GENERATION.load(Ordering::Acquire) != request_generation ||
    INVALIDATION_EPOCH.load(Ordering::Acquire) != request_epoch
  {
    release_window_writer();
    return;
  }
  let fresh_eligibility = ELIGIBLE_HWND.load(Ordering::Relaxed) == hwnd.0 as isize &&
    ELIGIBLE_GENERATION.load(Ordering::Relaxed) == request_generation &&
    ELIGIBLE_EPOCH.load(Ordering::Relaxed) == request_epoch;
  let fresh_claim = CLAIMED.load(Ordering::Relaxed) &&
    CLAIM_HWND.load(Ordering::Relaxed) == hwnd.0 as isize &&
    CLAIM_GENERATION.load(Ordering::Relaxed) == request_generation &&
    CLAIM_EPOCH.load(Ordering::Relaxed) == request_epoch;
  if fresh_eligibility || fresh_claim {
    release_window_writer();
    return;
  }
  let had_claim = CLAIMED.load(Ordering::Relaxed);
  clear_eligibility_locked();
  withdraw_claim_locked();
  release_window_writer();
  if had_claim {
    dispatch_host_cursor_if_current(hwnd);
  }
  if ENABLED.load(Ordering::Acquire) {
    super::capture::refresh_cursor_eligibility(hwnd);
  }
}

fn queue_cursor_refresh() {
  super::window::post_cursor_refresh(
    super::state::WINDOW_GENERATION.load(Ordering::Acquire),
    INVALIDATION_EPOCH.load(Ordering::Acquire)
  );
}

fn acquire_window_writer() -> bool {
  WINDOW_WRITER
    .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
    .is_ok()
}

fn release_window_writer() {
  WINDOW_WRITER.store(false, Ordering::Release);
}

fn clear_eligibility_locked() {
  ELIGIBLE.store(false, Ordering::Relaxed);
  ELIGIBLE_HWND.store(0, Ordering::Relaxed);
  ELIGIBLE_GENERATION.store(0, Ordering::Relaxed);
  ELIGIBLE_EPOCH.store(0, Ordering::Relaxed);
}

fn withdraw_claim_locked() -> bool {
  let changed = CLAIMED.load(Ordering::Relaxed);
  CLAIM_SEQUENCE.fetch_add(1, Ordering::AcqRel);
  CLAIMED.store(false, Ordering::Relaxed);
  CLAIM_HWND.store(0, Ordering::Relaxed);
  CLAIM_GENERATION.store(0, Ordering::Relaxed);
  CLAIM_EPOCH.store(0, Ordering::Relaxed);
  CLAIM_SEQUENCE.fetch_add(1, Ordering::Release);
  changed
}

fn dispatch_host_cursor_if_current(hwnd: HWND) {
  if super::window::window_generation(hwnd).is_some() && super::capture::host_cursor_dispatch_eligible(hwnd) {
    unsafe { super::window::dispatch_host_cursor(hwnd) };
  }
}

pub(crate) fn apply_cursor(hwnd: HWND, cursor: HCURSOR, observed_epoch: u64) {
  if !validate_before_cursor_application(hwnd, observed_epoch) {
    return;
  }
  unsafe {
    let _ = SetCursor(Some(cursor));
  }
  test_interleave_before_publication();
  let _ = commit_claim(hwnd, observed_epoch);
}

pub(crate) fn apply_no_cursor(hwnd: HWND, observed_epoch: u64) {
  if !validate_before_cursor_application(hwnd, observed_epoch) {
    return;
  }
  unsafe {
    let _ = SetCursor(None);
  }
  test_interleave_before_publication();
  let _ = commit_claim(hwnd, observed_epoch);
}

pub(crate) fn invalidation_epoch() -> u64 {
  INVALIDATION_EPOCH.load(Ordering::Acquire)
}

#[cfg(test)]
static TEST_INTERLEAVE_BEFORE_PUBLICATION: AtomicBool = AtomicBool::new(false);

#[cfg(test)]
fn test_interleave_before_publication() {
  if TEST_INTERLEAVE_BEFORE_PUBLICATION.swap(false, Ordering::AcqRel) {
    INVALIDATION_EPOCH.fetch_add(1, Ordering::AcqRel);
  }
}

#[cfg(not(test))]
fn test_interleave_before_publication() {}

pub(crate) fn request_host_cursor(hwnd: HWND) {
  if super::window::window_generation(hwnd).is_none() || !super::capture::host_cursor_dispatch_eligible(hwnd) {
    return;
  }
  if withdraw_claim() {
    dispatch_host_cursor_if_current(hwnd);
  }
}

pub(crate) fn claim_active(hwnd: HWND) -> bool {
  claim_is_current(Some(hwnd.0 as isize))
}

fn claim_is_current(expected_hwnd: Option<isize>) -> bool {
  let sequence = CLAIM_SEQUENCE.load(Ordering::Acquire);
  if sequence & 1 != 0 {
    return false;
  }
  let claimed = CLAIMED.load(Ordering::Acquire);
  let claim_hwnd = CLAIM_HWND.load(Ordering::Acquire);
  let claim_generation = CLAIM_GENERATION.load(Ordering::Acquire);
  let claim_epoch = CLAIM_EPOCH.load(Ordering::Acquire);
  let invalidation_epoch = INVALIDATION_EPOCH.load(Ordering::Acquire);
  let enabled = ENABLED.load(Ordering::Acquire);
  let status = STATUS.load(Ordering::Acquire);
  let bound_hwnd = super::state::BOUND_HWND.load(Ordering::Acquire);
  let generation = super::state::WINDOW_GENERATION.load(Ordering::Acquire);
  let final_sequence = CLAIM_SEQUENCE.load(Ordering::Acquire);
  let final_epoch = INVALIDATION_EPOCH.load(Ordering::Acquire);
  let final_enabled = ENABLED.load(Ordering::Acquire);
  sequence == final_sequence &&
    claimed &&
    enabled &&
    final_enabled &&
    status == STATUS_INSTALLED &&
    claim_hwnd != 0 &&
    expected_hwnd.is_none_or(|expected| claim_hwnd == expected) &&
    claim_hwnd == bound_hwnd &&
    claim_generation != 0 &&
    claim_generation == generation &&
    claim_epoch == invalidation_epoch &&
    invalidation_epoch == final_epoch
}

pub(crate) fn cursor_status() -> String {
  let configured = if ENABLED.load(Ordering::Acquire) { "enabled" } else { "disabled" };
  match STATUS.load(Ordering::Acquire) {
    STATUS_INSTALLED => format!("configured: {configured}; installed"),
    STATUS_FAILED => {
      let reason = INSTALL
        .get()
        .and_then(|result| result.as_ref().err())
        .map(ToString::to_string)
        .unwrap_or_else(|| "unsupported or unsafe import".to_string());
      format!("configured: {configured}; installed: disabled ({reason})")
    }
    STATUS_RESTORED => format!("configured: {configured}; installed: restored"),
    _ => format!("configured: {configured}; installed: not initialized")
  }
}

#[cfg(test)]
pub(crate) fn test_find_set_cursor_slot(image: &[u8]) -> Result<usize, String> {
  find_set_cursor_slot(&SliceReader(image), image.len()).map_err(|error| error.to_string())
}

#[cfg(test)]
pub(crate) fn test_claimed() -> bool {
  CLAIMED.load(Ordering::Acquire)
}

#[cfg(test)]
pub(crate) fn test_restore() -> bool {
  let slot = SLOT.load(Ordering::Acquire);
  let original = ORIGINAL.load(Ordering::Acquire);
  if slot == 0 || original == 0 {
    return false;
  }
  withdraw_claim();
  let slot = slot as *const c_void;
  let mut old = PAGE_PROTECTION_FLAGS(0);
  if unsafe { VirtualProtect(slot, size_of::<usize>(), PAGE_READWRITE, &mut old) }.is_err() {
    return false;
  }
  let slot_atomic = unsafe { &*(slot as *const AtomicIsize) };
  let restored = slot_atomic.compare_exchange(
    set_cursor_detour as *const () as isize,
    original,
    Ordering::AcqRel,
    Ordering::Acquire
  );
  let mut ignored = PAGE_PROTECTION_FLAGS(0);
  let protection_ok = unsafe { VirtualProtect(slot, size_of::<usize>(), old, &mut ignored) }.is_ok();
  if restored.is_ok() && protection_ok {
    STATUS.store(STATUS_RESTORED, Ordering::Release);
    true
  } else {
    STATUS.store(STATUS_FAILED, Ordering::Release);
    false
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn put_u16(image: &mut [u8], offset: usize, value: u16) {
    image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
  }
  fn put_u32(image: &mut [u8], offset: usize, value: u32) {
    image[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
  }
  fn put_u64(image: &mut [u8], offset: usize, value: u64) {
    image[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
  }

  fn fixture(duplicate: bool, terminate_imports: bool, terminate_thunks: bool) -> Vec<u8> {
    let mut image = vec![0u8; 0x600];
    put_u16(&mut image, 0, 0x5a4d);
    put_u32(&mut image, 0x3c, 0x80);
    put_u32(&mut image, 0x80, IMAGE_NT_SIGNATURE);
    put_u16(&mut image, 0x84, IMAGE_FILE_MACHINE_AMD64);
    put_u16(&mut image, 0x84 + 16, 0xf0);
    put_u16(&mut image, 0x98, IMAGE_NT_OPTIONAL_HDR64_MAGIC);
    put_u32(&mut image, 0x98 + 108, 16);
    put_u32(&mut image, 0x98 + 112 + 8, 0x300);
    put_u32(&mut image, 0x98 + 112 + 12, if duplicate { 60 } else { 40 });
    put_u32(&mut image, 0x300, 0x380);
    put_u32(&mut image, 0x30c, 0x360);
    put_u32(&mut image, 0x310, 0x3a0);
    image[0x360..0x36b].copy_from_slice(b"user32.dll\0");
    put_u64(&mut image, 0x380, 0x3c0);
    put_u64(&mut image, 0x388, if terminate_thunks { 0 } else { 0x3c0 });
    if !terminate_thunks {
      for offset in (0x390..0x600).step_by(8) {
        put_u64(&mut image, offset, 0x3c0);
      }
    }
    put_u64(&mut image, 0x3a0, 0x1234);
    put_u16(&mut image, 0x3c0, 0);
    image[0x3c2..0x3cc].copy_from_slice(b"SetCursor\0");
    if duplicate {
      put_u64(&mut image, 0x388, 0x3c0);
      put_u64(&mut image, 0x3a8, 0x1234);
    }
    if !terminate_imports {
      put_u32(&mut image, 0x314, 1);
    }
    image
  }

  #[test]
  fn checked_parser_rejects_bad_duplicate_and_unterminated_images() {
    assert_eq!(test_find_set_cursor_slot(&fixture(false, true, true)), Ok(0x3a0));
    assert!(test_find_set_cursor_slot(&fixture(true, true, true)).is_err());
    assert!(test_find_set_cursor_slot(&fixture(false, false, true)).is_err());
    assert!(test_find_set_cursor_slot(&fixture(false, true, false)).is_err());
    let mut bad = fixture(false, true, true);
    put_u16(&mut bad, 0x98, 0x10b);
    assert!(test_find_set_cursor_slot(&bad).is_err());
  }

  #[test]
  fn eligibility_requires_focus_or_ui_origin_drag_and_generation() {
    let _guard = crate::ui::control::test_lock();
    let (hwnd, generation) = super::super::capture::bind_test_target();
    STATUS.store(STATUS_INSTALLED, Ordering::Release);
    ENABLED.store(true, Ordering::Release);
    publish_eligibility(hwnd, generation, invalidation_epoch(), false, true, false);
    assert!(!test_claimed());
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, false, false);
    assert!(!test_claimed());
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, true, false);
    assert!(!test_claimed());
    arm_claim(hwnd);
    assert!(test_claimed());
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, false, true);
    assert!(test_claimed(), "unchanged UI eligibility must preserve ownership");
    set_override_host_cursor(false);
    refresh_after_invalidation(
      hwnd,
      super::super::state::WINDOW_GENERATION.load(Ordering::Acquire),
      invalidation_epoch()
    );
    assert!(!test_claimed());
    set_override_host_cursor(true);
    refresh_after_invalidation(
      hwnd,
      super::super::state::WINDOW_GENERATION.load(Ordering::Acquire),
      invalidation_epoch()
    );
    publish_eligibility(hwnd, generation + 1, invalidation_epoch(), true, true, false);
    assert!(!test_claimed());
    super::super::capture::publish_interactive_snapshot(
      hwnd,
      generation,
      1.0,
      &[egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(20.0, 20.0))],
      false
    );
    if let Ok(mut queue) = super::super::state::queue().lock() {
      queue.focused = true;
      queue.last_pos = egui::Pos2::new(100.0, 100.0);
      queue.pressed_buttons = vec![egui::PointerButton::Primary];
      queue.game_buttons = vec![egui::PointerButton::Primary];
    }
    super::super::capture::refresh_cursor_eligibility(hwnd);
    arm_claim(hwnd);
    assert!(!test_claimed(), "game-origin drag must not claim the cursor");
    if let Ok(mut queue) = super::super::state::queue().lock() {
      queue.game_buttons.clear();
    }
    super::super::capture::refresh_cursor_eligibility(hwnd);
    arm_claim(hwnd);
    assert!(test_claimed(), "UI-origin drag should claim the cursor outside hover");
    super::super::capture::clear_interactive_snapshot(hwnd);
    if let Ok(mut queue) = super::super::state::queue().lock() {
      queue.pressed_buttons.clear();
      queue.game_buttons.clear();
      queue.focused = false;
    }
    withdraw_claim();
    STATUS.store(STATUS_UNKNOWN, Ordering::Release);
  }

  #[test]
  fn epoch_change_after_validation_rejects_stale_publication_and_fresh_work_recovers() {
    let _guard = crate::ui::control::test_lock();
    let (hwnd, generation) = super::super::capture::bind_test_target();
    STATUS.store(STATUS_INSTALLED, Ordering::Release);
    ENABLED.store(true, Ordering::Release);
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, true, false);
    TEST_INTERLEAVE_BEFORE_PUBLICATION.store(true, Ordering::Release);
    let stale_epoch = invalidation_epoch();
    apply_cursor(
      hwnd,
      unsafe {
        windows::Win32::UI::WindowsAndMessaging::LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_ARROW)
      }
      .unwrap(),
      stale_epoch
    );
    assert!(
      !test_claimed(),
      "epoch changed after validation must not publish a stale claim"
    );
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, true, false);
    apply_cursor(
      hwnd,
      unsafe {
        windows::Win32::UI::WindowsAndMessaging::LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_ARROW)
      }
      .unwrap(),
      invalidation_epoch()
    );
    assert!(test_claimed(), "fresh eligibility and epoch must recover ownership");
    withdraw_claim();
    STATUS.store(STATUS_UNKNOWN, Ordering::Release);
  }

  #[test]
  fn production_main_executable_iat_forwards_and_suppresses_competing_set_cursor() {
    let _guard = crate::ui::control::test_lock();
    initialize_cursor_hook();
    assert_eq!(
      STATUS.load(Ordering::Acquire),
      STATUS_INSTALLED,
      "cursor hook readiness: {}",
      cursor_status()
    );
    let arrow = unsafe {
      windows::Win32::UI::WindowsAndMessaging::LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_ARROW)
        .unwrap()
    };
    let hand = unsafe {
      windows::Win32::UI::WindowsAndMessaging::LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_HAND)
        .unwrap()
    };
    let (hwnd, generation) = super::super::capture::bind_test_target();
    publish_eligibility(hwnd, generation, invalidation_epoch(), true, true, false);
    apply_cursor(hwnd, arrow, invalidation_epoch());
    assert!(test_claimed());
    let _ = unsafe { SetCursor(Some(hand)) };
    assert_eq!(unsafe { GetCursor() }, arrow);
    withdraw_claim();
    let _ = unsafe { SetCursor(Some(hand)) };
    assert_eq!(unsafe { GetCursor() }, hand);
    assert!(test_restore(), "cursor IAT restoration failed");
  }
}
