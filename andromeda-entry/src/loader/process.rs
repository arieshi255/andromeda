use std::ffi::{OsStr, OsString, c_char, c_void};
use std::mem::{MaybeUninit, size_of};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
  CloseHandle, DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT
};
use windows::Win32::Globalization::WideCharToMultiByte;
use windows::Win32::Security::SECURITY_ATTRIBUTES;
use windows::Win32::System::Diagnostics::Debug::{FlushInstructionCache, ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Memory::{
  GetProcessHeap, HEAP_FLAGS, HeapFree, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READ,
  PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx, VirtualProtectEx,
  VirtualQueryEx
};
use windows::Win32::System::Threading::{
  CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateEventW, CreateProcessW, GetCurrentProcess, GetExitCodeProcess,
  PROCESS_INFORMATION, ResumeThread, STARTUPINFOW, TerminateProcess, WaitForSingleObject
};
use windows::core::{PCSTR, PCWSTR, PWSTR};

use super::cli::{Launch, quote_windows_arg_wide};
use super::pe;
use super::thunk::{self, Context};

const PEB_LDR_OFFSET: usize = 0x18;
const LDR_MEMORY_LIST_OFFSET: usize = 0x20;
const LDR_ENTRY_IN_MEMORY_LINKS: usize = 0x10;
const LDR_ENTRY_BASE: usize = 0x30;
const LDR_ENTRY_BASE_NAME: usize = 0x58;
const MAX_MODULES: usize = 128;
const MAX_EXPORTS: usize = 65_536;

#[repr(C)]
struct ProcessBasicInformation {
  reserved1: *mut c_void,
  peb_base_address: *mut c_void,
  reserved2: [*mut c_void; 2],
  unique_process_id: usize,
  reserved3: *mut c_void
}

#[link(name = "ntdll")]
unsafe extern "system" {
  fn NtQueryInformationProcess(
    process: HANDLE,
    class: u32,
    info: *mut c_void,
    info_size: u32,
    return_length: *mut u32
  ) -> i32;
}

struct Child {
  process: HANDLE,
  thread: HANDLE,
  owned: bool
}

impl Drop for Child {
  fn drop(&mut self) {
    unsafe {
      if self.thread != HANDLE::default() {
        let _ = CloseHandle(self.thread);
      }
      if self.process != HANDLE::default() {
        let _ = CloseHandle(self.process);
      }
    }
  }
}

struct Handle(HANDLE);

impl Drop for Handle {
  fn drop(&mut self) {
    if self.0 != HANDLE::default() {
      unsafe {
        let _ = CloseHandle(self.0);
      }
    }
  }
}

struct RemoteAllocation {
  process: HANDLE,
  address: *mut c_void
}

#[derive(Default)]
struct RemoteStorage {
  allocations: Vec<RemoteAllocation>,
  release_after_exit: bool
}

impl RemoteStorage {
  fn allocate(
    &mut self,
    process: HANDLE,
    size: usize,
    protection: PAGE_PROTECTION_FLAGS
  ) -> Result<*mut c_void, String> {
    let address = unsafe { VirtualAllocEx(process, None, size, MEM_COMMIT | MEM_RESERVE, protection) };
    if address.is_null() {
      return Err("VirtualAllocEx failed".into());
    }
    self.allocations.push(RemoteAllocation { process, address });
    Ok(address)
  }

  fn release_after_confirmed_exit(&mut self) {
    self.release_after_exit = true;
  }
}

impl Drop for RemoteStorage {
  fn drop(&mut self) {
    if !self.release_after_exit {
      for allocation in self.allocations.drain(..) {
        std::mem::forget(allocation);
      }
    }
  }
}

impl Drop for RemoteAllocation {
  fn drop(&mut self) {
    if !self.address.is_null() {
      unsafe {
        let _ = VirtualFreeEx(self.process, self.address, 0, MEM_RELEASE);
      }
    }
  }
}

#[derive(Clone)]
struct RemoteModule {
  base: usize,
  name: String
}

pub(crate) fn launch(spec: Launch) -> Result<i32, String> {
  let spec = if spec.unix_paths { convert_unix_paths(&spec)? } else { spec };
  validate_paths(&spec)?;
  let expected = pe::read_disk(&spec.executable)?;
  let _ = pe::read_disk(&spec.bootstrap)?;
  let completion = create_event()?;
  let release = create_event()?;
  let mut child = create_child(&spec)?;
  let mut storage = RemoteStorage::default();
  let result = (|| {
    let completion_target = duplicate_into_child(child.process, completion.0)?;
    let release_target = duplicate_into_child(child.process, release.0)?;
    launch_child(
      &spec,
      &expected,
      &mut child,
      &mut storage,
      completion_target,
      release_target,
      completion.0,
      release.0
    )
  })();
  if let Err(error) = result {
    let termination = terminate_owned(&mut child);
    return match termination {
      Ok(()) => {
        storage.release_after_confirmed_exit();
        Err(error)
      }
      Err(cleanup) => Err(format!("{error}; failed to terminate owned child: {cleanup}"))
    };
  }
  result
}

fn validate_paths(spec: &Launch) -> Result<(), String> {
  for (name, path) in [
    ("bootstrap", spec.bootstrap.as_path()),
    ("target", spec.executable.as_path())
  ] {
    if path.as_os_str().encode_wide().any(|unit| unit == 0) {
      return Err(format!("{name} contains an embedded NUL"));
    }
    if !path.is_absolute() || !path.is_file() {
      return Err(format!("{name} must be an existing absolute file"));
    }
  }
  if let Some(cwd) = &spec.cwd {
    if cwd.as_os_str().encode_wide().any(|unit| unit == 0) {
      return Err("cwd contains an embedded NUL".into());
    }
    if !cwd.is_absolute() || !cwd.is_dir() {
      return Err("cwd must be an existing absolute directory".into());
    }
  }
  Ok(())
}

trait UnixPathResolver {
  fn resolve(&mut self, path: &OsStr) -> Result<OsString, String>;
}

type WineGetDosFileName = unsafe extern "C" fn(*const c_char) -> *mut u16;

struct WinePathResolver {
  function: WineGetDosFileName
}

impl WinePathResolver {
  fn new() -> Result<Self, String> {
    let module = unsafe {
      GetModuleHandleA(PCSTR(b"KERNEL32.dll\0".as_ptr()))
        .map_err(|error| format!("Wine path conversion cannot load KERNEL32: {error}"))?
    };
    let address = unsafe { GetProcAddress(module, PCSTR(b"wine_get_dos_file_name\0".as_ptr())) }
      .ok_or_else(|| "--unix-paths requires Wine wine_get_dos_file_name".to_string())?;
    let function = unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, WineGetDosFileName>(address) };
    Ok(Self { function })
  }
}

struct WinePathAllocation {
  heap: HANDLE,
  pointer: *mut u16
}

impl Drop for WinePathAllocation {
  fn drop(&mut self) {
    if !self.pointer.is_null() {
      unsafe {
        let _ = HeapFree(self.heap, HEAP_FLAGS(0), Some(self.pointer.cast()));
      }
    }
  }
}

impl UnixPathResolver for WinePathResolver {
  fn resolve(&mut self, path: &OsStr) -> Result<OsString, String> {
    let wide = path.encode_wide().collect::<Vec<_>>();
    let input = unix_path_input(&wide)?;
    let heap = unsafe { GetProcessHeap().map_err(|error| format!("Wine path conversion heap unavailable: {error}"))? };
    let pointer = unsafe { (self.function)(input.as_ptr().cast()) };
    if pointer.is_null() {
      return Err("Wine wine_get_dos_file_name failed".into());
    }
    let allocation = WinePathAllocation { heap, pointer };
    let mut length = 0usize;
    while length < 32 * 1024 {
      let unit = unsafe { *allocation.pointer.add(length) };
      if unit == 0 {
        let result = OsString::from_wide(unsafe { std::slice::from_raw_parts(allocation.pointer, length) });
        return Ok(result);
      }
      length += 1;
    }
    Err("Wine path conversion returned an unterminated path".into())
  }
}

fn unix_path_input(path: &[u16]) -> Result<Vec<u8>, String> {
  if path.first().copied() != Some(b'/' as u16) {
    return Err("--unix-paths paths must be POSIX absolute paths".into());
  }
  if path.iter().any(|unit| *unit == 0) {
    return Err("--unix-paths path contains an embedded NUL".into());
  }
  let mut wide = path.to_vec();
  wide.push(0);
  let required = unsafe { WideCharToMultiByte(65010, 0, &wide, None, PCSTR::null(), None) };
  if required <= 0 {
    return Err("Wine CP_UNIXCP path encoding failed".into());
  }
  let mut bytes = vec![0u8; required as usize];
  let written = unsafe { WideCharToMultiByte(65010, 0, &wide, Some(&mut bytes), PCSTR::null(), None) };
  if written != required || bytes.last().copied() != Some(0) {
    return Err("Wine CP_UNIXCP path encoding returned an invalid string".into());
  }
  Ok(bytes)
}

fn convert_unix_paths(spec: &Launch) -> Result<Launch, String> {
  let mut resolver = WinePathResolver::new()?;
  convert_unix_paths_with(spec, &mut resolver)
}

fn convert_unix_paths_with<R: UnixPathResolver>(spec: &Launch, resolver: &mut R) -> Result<Launch, String> {
  let bootstrap = resolve_role_path(resolver, "bootstrap", &spec.bootstrap)?;
  let executable = resolve_role_path(resolver, "target", &spec.executable)?;
  let cwd = spec
    .cwd
    .as_ref()
    .map(|path| resolve_role_path(resolver, "cwd", path))
    .transpose()?;
  Ok(Launch {
    bootstrap,
    cwd,
    timeout_ms: spec.timeout_ms,
    executable,
    args: spec.args.clone(),
    unix_paths: false
  })
}

fn resolve_role_path<R: UnixPathResolver>(resolver: &mut R, label: &str, path: &PathBuf) -> Result<PathBuf, String> {
  let units = path.as_os_str().encode_wide().collect::<Vec<_>>();
  unix_path_input(&units).map_err(|error| format!("{label}: {error}"))?;
  Ok(PathBuf::from(
    resolver
      .resolve(path.as_os_str())
      .map_err(|error| format!("{label}: {error}"))?
  ))
}

fn create_child(spec: &Launch) -> Result<Child, String> {
  let executable_wide: Vec<u16> = spec.executable.as_os_str().encode_wide().collect();
  let mut command_w = quote_windows_arg_wide(&executable_wide);
  for arg in &spec.args {
    let arg_wide: Vec<u16> = arg.encode_wide().collect();
    if arg_wide.iter().any(|unit| *unit == 0) {
      return Err("target argument contains an embedded NUL".into());
    }
    command_w.push(b' ' as u16);
    command_w.extend(quote_windows_arg_wide(&arg_wide));
  }
  command_w.push(0);
  let executable_wide = wide_null_units(spec.executable.as_os_str());
  let cwd: Vec<u16> = spec
    .cwd
    .as_ref()
    .map(|path| wide_null_units(path.as_os_str()))
    .unwrap_or_default();
  let attributes = SECURITY_ATTRIBUTES {
    nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
    lpSecurityDescriptor: std::ptr::null_mut(),
    bInheritHandle: true.into()
  };
  let mut startup = STARTUPINFOW::default();
  startup.cb = size_of::<STARTUPINFOW>() as u32;
  let mut info = PROCESS_INFORMATION::default();
  unsafe {
    CreateProcessW(
      PCWSTR(executable_wide.as_ptr()),
      Some(PWSTR(command_w.as_mut_ptr())),
      Some(&attributes),
      Some(&attributes),
      false,
      CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT,
      None,
      if cwd.is_empty() { PCWSTR::null() } else { PCWSTR(cwd.as_ptr()) },
      &startup,
      &mut info
    )
    .map_err(|error| format!("CreateProcessW failed: {error}"))?;
  }
  Ok(Child {
    process: info.hProcess,
    thread: info.hThread,
    owned: true
  })
}

fn launch_child(
  spec: &Launch,
  expected: &pe::Identity,
  child: &mut Child,
  storage: &mut RemoteStorage,
  completion_target: HANDLE,
  release_target: HANDLE,
  completion: HANDLE,
  release: HANDLE
) -> Result<i32, String> {
  let peb = query_peb(child.process)?;
  let image_base = read_u64(child.process, peb.checked_add(0x10).ok_or("PEB address overflow")?)? as usize;
  if image_base == 0 {
    return Err("remote PEB image base is null".into());
  }
  let remote_header = read_process_pe_header(child.process, image_base, "main image header")?;
  let actual = pe::parse(&remote_header, expected.file_size)?;
  if actual.machine != expected.machine ||
    actual.timestamp != expected.timestamp ||
    actual.image_size != expected.image_size ||
    actual.entry_rva != expected.entry_rva ||
    actual.entry_section_rva != expected.entry_section_rva ||
    actual.entry_section_size != expected.entry_section_size ||
    actual.entry_section_characteristics != expected.entry_section_characteristics ||
    actual.entry_rva >= actual.image_size
  {
    return Err("remote image identity does not match the expected executable".into());
  }
  let entry = image_base
    .checked_add(expected.entry_rva as usize)
    .ok_or("entry address overflow")?;
  validate_entry_range(child.process, image_base, expected, entry)?;
  let original = read_remote_stage(child.process, entry, 14, "entrypoint original bytes")?;
  let original_protection = protect_remote(child.process, entry as *mut c_void, 14, PAGE_EXECUTE_READWRITE)?;
  let (xsave_mask, xsave_size) = xsave_capability()?;
  let context_memory = storage.allocate(child.process, thunk::context_size(), PAGE_READWRITE)?;
  let xsave_memory = storage.allocate(child.process, xsave_size, PAGE_READWRITE)?;
  let code_memory = storage.allocate(child.process, 4096, PAGE_READWRITE)?;
  let path_memory = storage.allocate(
    child.process,
    (spec.bootstrap.as_os_str().encode_wide().count() + 1) * 2,
    PAGE_READWRITE
  )?;
  let init_name = storage.allocate(child.process, b"AndromedaInitialize\0".len(), PAGE_READWRITE)?;
  let query_name = storage.allocate(child.process, b"AndromedaQueryStatus\0".len(), PAGE_READWRITE)?;
  let mut context = Context {
    magic: thunk::CONTEXT_MAGIC,
    version: thunk::CONTEXT_VERSION,
    size: size_of::<Context>() as u32,
    xsave_mask,
    xsave: xsave_memory as u64,
    entry: entry as u64,
    path: path_memory as u64,
    initialize_name: init_name as u64,
    query_name: query_name as u64,
    init_result: u32::MAX,
    query_result: u32::MAX,
    completion_signal_result: u32::MAX,
    release_wait_result: u32::MAX,
    ..Context::default()
  };
  write_remote_stage(
    child.process,
    path_memory as usize,
    &wide_null(spec.bootstrap.as_os_str()),
    "bootstrap UTF-16 path"
  )?;
  write_remote_stage(
    child.process,
    init_name as usize,
    b"AndromedaInitialize\0",
    "initialize export name"
  )?;
  write_remote_stage(
    child.process,
    query_name as usize,
    b"AndromedaQueryStatus\0",
    "query export name"
  )?;
  write_struct_stage(
    child.process,
    context_memory as usize,
    &context,
    "initial remote context"
  )?;
  let code = thunk::build(context_memory as usize, entry)?;
  write_remote_stage(child.process, code_memory as usize, &code, "thunk bytes")?;
  // Keep this allocation RX after it has been fully populated.
  let _ = protect_remote(child.process, code_memory, 4096, PAGE_EXECUTE_READ)?;
  flush(child.process, code_memory as usize, 4096)?;
  let patch = absolute_jump(code_memory as usize);
  write_remote_stage(child.process, entry, &patch, "entrypoint patch")?;
  restore_protection(child.process, entry as *mut c_void, 14, original_protection)?;
  flush(child.process, entry, 14)?;

  context.completion_event = completion_target.0 as usize as u64;
  context.release_event = release_target.0 as usize as u64;
  write_struct_stage(
    child.process,
    context_memory as usize,
    &context,
    "event handles in remote context"
  )?;
  unsafe {
    if ResumeThread(child.thread) == u32::MAX {
      return Err("ResumeThread failed".into());
    }
  }
  let startup_deadline = Instant::now() + Duration::from_millis(spec.timeout_ms as u64);
  wait_at_entry(child.process, context_memory as usize, startup_deadline)?;

  // The thunk is parked, so the controller can restore the exact bytes and
  // protection before any target-side API is authorized.
  let _restore_write_protection = protect_remote(child.process, entry as *mut c_void, 14, PAGE_EXECUTE_READWRITE)?;
  write_remote_stage(child.process, entry, &original, "entrypoint restoration")?;
  restore_protection(child.process, entry as *mut c_void, 14, original_protection)?;
  flush(child.process, entry, 14)?;

  let modules = enumerate_modules(child.process, peb)?;
  context.load_library_w = resolve_export(child.process, &modules, "kernel32.dll", "LoadLibraryW", 0)? as u64;
  context.get_proc_address = resolve_export(child.process, &modules, "kernel32.dll", "GetProcAddress", 0)? as u64;
  context.set_event = resolve_export(child.process, &modules, "kernel32.dll", "SetEvent", 0)? as u64;
  context.wait_for_single_object =
    resolve_export(child.process, &modules, "kernel32.dll", "WaitForSingleObject", 0)? as u64;
  write_u64_stage(
    child.process,
    context_memory as usize + std::mem::offset_of!(Context, load_library_w),
    context.load_library_w,
    "LoadLibraryW remote pointer"
  )?;
  write_u64_stage(
    child.process,
    context_memory as usize + std::mem::offset_of!(Context, get_proc_address),
    context.get_proc_address,
    "GetProcAddress remote pointer"
  )?;
  write_u64_stage(
    child.process,
    context_memory as usize + std::mem::offset_of!(Context, set_event),
    context.set_event,
    "SetEvent remote pointer"
  )?;
  write_u64_stage(
    child.process,
    context_memory as usize + std::mem::offset_of!(Context, wait_for_single_object),
    context.wait_for_single_object,
    "WaitForSingleObject remote pointer"
  )?;
  write_u32_stage(
    child.process,
    context_memory as usize + offset_of_control(),
    thunk::CONTROL_AUTHORIZE,
    "controller authorization"
  )?;

  let remaining = startup_deadline
    .saturating_duration_since(Instant::now())
    .as_millis()
    .min(u32::MAX as u128) as u32;
  if remaining == 0 {
    return Err("loader initialization timed out".into());
  }
  let wait = unsafe { WaitForSingleObject(completion, remaining) };
  if wait != WAIT_OBJECT_0 {
    return Err(
      if wait == WAIT_TIMEOUT {
        "loader initialization timed out"
      } else {
        "completion event wait failed"
      }
      .into()
    );
  }
  context = read_struct(child.process, context_memory as usize)?;
  if context.control != thunk::CONTROL_COMPLETE ||
    context.completion_signal_result == 0 ||
    context.init_result != 0 ||
    context.query_result != 0 ||
    context.status != [16, 1, 2, 0]
  {
    return Err("bootstrap did not report status Ready with error 0".into());
  }
  write_u32_stage(
    child.process,
    context_memory as usize + offset_of_control(),
    thunk::CONTROL_CONTINUE,
    "controller continue authorization"
  )?;
  unsafe {
    windows::Win32::System::Threading::SetEvent(release).map_err(|e| e.to_string())?;
  }
  let exit_code = wait_for_child(child.process)?;
  storage.release_after_confirmed_exit();
  Ok(exit_code)
}

fn offset_of_control() -> usize {
  std::mem::offset_of!(Context, control)
}

fn validate_entry_range(
  process: HANDLE,
  image_base: usize,
  identity: &pe::Identity,
  entry: usize
) -> Result<(), String> {
  let image_end = image_base
    .checked_add(identity.image_size as usize)
    .ok_or("remote image bounds overflow")?;
  let entry_end = entry.checked_add(14).ok_or("entry range overflow")?;
  if entry < image_base || entry_end > image_end || (entry & 0xfff) + 14 > 0x1000 {
    return Err("entrypoint 14-byte patch range is invalid or crosses a page".into());
  }
  let section_start = image_base
    .checked_add(identity.entry_section_rva as usize)
    .ok_or("entry section overflow")?;
  let section_end = section_start
    .checked_add(identity.entry_section_size as usize)
    .ok_or("entry section overflow")?;
  if entry < section_start || entry_end > section_end || identity.entry_section_characteristics & 0x2000_0000 == 0 {
    return Err("entrypoint is outside its executable section".into());
  }
  let mut information = windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION::default();
  let queried = unsafe {
    VirtualQueryEx(
      process,
      Some(entry as *const c_void),
      &mut information,
      size_of::<windows::Win32::System::Memory::MEMORY_BASIC_INFORMATION>()
    )
  };
  if queried == 0 {
    return Err("VirtualQueryEx could not inspect the entry page".into());
  }
  let region_end = (information.BaseAddress as usize)
    .checked_add(information.RegionSize)
    .ok_or("entry page bounds overflow")?;
  if entry_end > region_end || information.State.0 != 0x1000 || information.Protect.0 & 0x100 == 0x100 {
    return Err("entry patch range is not committed and executable-safe".into());
  }
  match information.Protect.0 & 0xff {
    0x10 | 0x20 | 0x40 | 0x80 => Ok(()),
    _ => Err("entrypoint page is not executable".into())
  }
}

fn create_event() -> Result<Handle, String> {
  let event = unsafe { CreateEventW(None, true, false, PCWSTR::null()) }.map_err(|e| e.to_string())?;
  Ok(Handle(event))
}

fn duplicate_into_child(process: HANDLE, source: HANDLE) -> Result<HANDLE, String> {
  let mut target = HANDLE::default();
  unsafe {
    DuplicateHandle(
      GetCurrentProcess(),
      source,
      process,
      &mut target,
      0,
      false,
      DUPLICATE_SAME_ACCESS
    )
    .map_err(|e| e.to_string())?;
  }
  if target == HANDLE::default() {
    return Err("DuplicateHandle returned a null target handle".into());
  }
  Ok(target)
}

fn wait_at_entry(process: HANDLE, context: usize, deadline: Instant) -> Result<(), String> {
  loop {
    let snapshot: Context = read_struct(process, context)?;
    if snapshot.magic != thunk::CONTEXT_MAGIC ||
      snapshot.version != thunk::CONTEXT_VERSION ||
      snapshot.size as usize != size_of::<Context>()
    {
      return Err("target handshake context is invalid".into());
    }
    if snapshot.control == thunk::CONTROL_AT_ENTRY && snapshot.at_entry == 1 {
      return Ok(());
    }
    if Instant::now() >= deadline {
      return Err("target did not reach entry handshake before timeout".into());
    }
    match unsafe { WaitForSingleObject(process, 0) } {
      WAIT_OBJECT_0 => return Err("target exited before entry handshake".into()),
      WAIT_FAILED => return Err("target process wait failed before entry handshake".into()),
      _ => {}
    }
    thread::sleep(Duration::from_millis(1));
  }
}

fn wait_for_child(process: HANDLE) -> Result<i32, String> {
  if unsafe { WaitForSingleObject(process, u32::MAX) } != WAIT_OBJECT_0 {
    return Err("child exit wait failed".into());
  }
  let mut code = 0;
  unsafe {
    GetExitCodeProcess(process, &mut code).map_err(|e| e.to_string())?;
  }
  Ok(code as i32)
}

fn terminate_owned(child: &mut Child) -> Result<(), String> {
  if !child.owned {
    return Err("refusing to terminate an unowned child".into());
  }
  unsafe {
    TerminateProcess(child.process, 0xE001).map_err(|e| e.to_string())?;
  }
  if unsafe { WaitForSingleObject(child.process, 5_000) } != WAIT_OBJECT_0 {
    return Err("owned child did not exit after termination".into());
  }
  Ok(())
}

fn query_peb(process: HANDLE) -> Result<usize, String> {
  let mut basic = ProcessBasicInformation {
    reserved1: std::ptr::null_mut(),
    peb_base_address: std::ptr::null_mut(),
    reserved2: [std::ptr::null_mut(); 2],
    unique_process_id: 0,
    reserved3: std::ptr::null_mut()
  };
  let mut length = 0;
  let status = unsafe {
    NtQueryInformationProcess(
      process,
      0,
      &mut basic as *mut _ as *mut c_void,
      size_of::<ProcessBasicInformation>() as u32,
      &mut length
    )
  };
  if status != 0 || basic.peb_base_address.is_null() {
    return Err("NtQueryInformationProcess did not return a PEB".into());
  }
  Ok(basic.peb_base_address as usize)
}

fn enumerate_modules(process: HANDLE, peb: usize) -> Result<Vec<RemoteModule>, String> {
  let ldr = read_u64(process, peb.checked_add(PEB_LDR_OFFSET).ok_or("PEB overflow")?)? as usize;
  if ldr == 0 {
    return Err("remote PEB loader is null".into());
  }
  let head = ldr.checked_add(LDR_MEMORY_LIST_OFFSET).ok_or("loader list overflow")?;
  let mut current = read_u64(process, head)? as usize;
  let mut modules = Vec::new();
  for _ in 0..MAX_MODULES {
    if current == 0 || current == head {
      return if modules.is_empty() {
        Err("remote module list is empty".into())
      } else {
        Ok(modules)
      };
    }
    let entry = current
      .checked_sub(LDR_ENTRY_IN_MEMORY_LINKS)
      .ok_or("loader entry underflow")?;
    let base = read_u64(
      process,
      entry.checked_add(LDR_ENTRY_BASE).ok_or("module base overflow")?
    )? as usize;
    let length = read_u16(
      process,
      entry.checked_add(LDR_ENTRY_BASE_NAME).ok_or("module name overflow")?
    )? as usize;
    let name_ptr = read_u64(
      process,
      entry
        .checked_add(LDR_ENTRY_BASE_NAME + 8)
        .ok_or("module name pointer overflow")?
    )? as usize;
    if length > 1024 || length % 2 != 0 || name_ptr == 0 {
      return Err("invalid remote module name".into());
    }
    let name_bytes = read_remote(process, name_ptr, length)?;
    let words: Vec<u16> = name_bytes
      .chunks_exact(2)
      .map(|b| u16::from_le_bytes([b[0], b[1]]))
      .collect();
    let name = String::from_utf16(&words).map_err(|_| "remote module name is not UTF-16")?;
    modules.push(RemoteModule { base, name });
    current = read_u64(process, current)? as usize;
  }
  Err("remote module list exceeded bound".into())
}

fn resolve_export(
  process: HANDLE,
  modules: &[RemoteModule],
  module: &str,
  symbol: &str,
  depth: usize
) -> Result<usize, String> {
  if depth > 4 || module.to_ascii_lowercase().starts_with("api-") {
    return Err("unsupported API-set or forwarder depth".into());
  }
  let target = modules
    .iter()
    .find(|item| item.name.eq_ignore_ascii_case(module))
    .ok_or_else(|| format!("remote module not loaded: {module}"))?;
  let header = read_process_pe_header(process, target.base, "module export header")?;
  let identity = pe::parse(&header, 0)?;
  let nt = u32::from_le_bytes(header[0x3c..0x40].try_into().unwrap()) as usize;
  let optional = nt + 24;
  let export_rva = read_u32_slice(&header, optional + 112)?;
  let export_size = read_u32_slice(&header, optional + 116)?;
  if export_rva == 0 ||
    export_size < 40 ||
    export_rva.checked_add(export_size).ok_or("export bounds overflow")? > identity.image_size
  {
    return Err("remote export directory is invalid".into());
  }
  let directory = read_remote(
    process,
    remote_array(target.base, export_rva as usize, 0, 40, identity.image_size as usize)?,
    40
  )?;
  let functions = read_u32_slice(&directory, 28)? as usize;
  let names = read_u32_slice(&directory, 32)? as usize;
  let ordinals = read_u32_slice(&directory, 36)? as usize;
  let function_count = read_u32_slice(&directory, 20)? as usize;
  let name_count = read_u32_slice(&directory, 24)? as usize;
  if function_count == 0 || function_count > MAX_EXPORTS || name_count > function_count {
    return Err("remote export counts are invalid".into());
  }
  let names_bytes = read_remote(
    process,
    remote_span(target.base, names, name_count, 4, identity.image_size as usize)?,
    name_count.checked_mul(4).ok_or("remote name table size overflow")?
  )?;
  let ordinal_bytes = read_remote(
    process,
    remote_span(target.base, ordinals, name_count, 2, identity.image_size as usize)?,
    name_count.checked_mul(2).ok_or("remote ordinal table size overflow")?
  )?;
  for index in 0..name_count {
    let name_rva = u32::from_le_bytes(names_bytes[index * 4..index * 4 + 4].try_into().unwrap()) as usize;
    let name_address = remote_array(target.base, name_rva, 0, 1, identity.image_size as usize)?;
    let candidate = read_c_string(
      process,
      name_address,
      (identity.image_size as usize - name_rva).min(256)
    )?;
    if candidate == symbol {
      let ordinal = u16::from_le_bytes(ordinal_bytes[index * 2..index * 2 + 2].try_into().unwrap()) as usize;
      if ordinal >= function_count {
        return Err("remote export ordinal is invalid".into());
      }
      let function_address = remote_array(target.base, functions, ordinal, 4, identity.image_size as usize)?;
      let function_bytes = read_remote(process, function_address, 4)?;
      let rva = u32::from_le_bytes(function_bytes.try_into().unwrap()) as usize;
      return resolve_rva(
        process,
        modules,
        target.base,
        identity.image_size as usize,
        export_rva as usize,
        export_size as usize,
        rva,
        depth
      );
    }
  }
  Err(format!("remote export not found: {module}!{symbol}"))
}

fn remote_array(
  base: usize,
  rva: usize,
  index: usize,
  element_size: usize,
  image_size: usize
) -> Result<usize, String> {
  let offset = index.checked_mul(element_size).ok_or("remote export array overflow")?;
  let end = rva
    .checked_add(offset)
    .and_then(|v| v.checked_add(element_size))
    .ok_or("remote export array overflow")?;
  if rva == 0 || end > image_size {
    return Err("remote export array is outside the image".into());
  }
  base
    .checked_add(rva + offset)
    .ok_or_else(|| "remote export address overflow".into())
}

fn remote_span(base: usize, rva: usize, count: usize, element_size: usize, image_size: usize) -> Result<usize, String> {
  if count == 0 {
    return Err("remote export table is empty".into());
  }
  let bytes = count
    .checked_mul(element_size)
    .ok_or("remote export table size overflow")?;
  let end = rva.checked_add(bytes).ok_or("remote export table bounds overflow")?;
  if rva == 0 || end > image_size {
    return Err("remote export table is outside the image".into());
  }
  base
    .checked_add(rva)
    .ok_or_else(|| "remote export address overflow".into())
}

fn resolve_rva(
  process: HANDLE,
  modules: &[RemoteModule],
  base: usize,
  image_size: usize,
  export_rva: usize,
  export_size: usize,
  rva: usize,
  depth: usize
) -> Result<usize, String> {
  if rva == 0 || rva >= image_size {
    return Err("remote export address is outside the image".into());
  }
  if rva >= export_rva && rva < export_rva + export_size {
    let forwarder_address = remote_array(base, rva, 0, 1, image_size)?;
    let forwarder = read_c_string(process, forwarder_address, (image_size - rva).min(256))?;
    let (module, symbol) = forwarder.split_once('.').ok_or("malformed export forwarder")?;
    let module = if module.to_ascii_lowercase().ends_with(".dll") {
      module.to_string()
    } else {
      format!("{module}.dll")
    };
    if symbol.is_empty() {
      return Err("empty export forwarder symbol".into());
    }
    if let Some(ordinal) = symbol.strip_prefix('#') {
      let ordinal = ordinal.parse::<u32>().map_err(|_| "invalid export forwarder ordinal")?;
      return resolve_export_ordinal(process, modules, &module, ordinal, depth + 1);
    }
    return resolve_export(process, modules, &module, symbol, depth + 1);
  }
  base
    .checked_add(rva)
    .ok_or_else(|| "remote export address overflow".into())
}

fn resolve_export_ordinal(
  process: HANDLE,
  modules: &[RemoteModule],
  module: &str,
  ordinal: u32,
  depth: usize
) -> Result<usize, String> {
  if depth > 4 || module.to_ascii_lowercase().starts_with("api-") {
    return Err("unsupported API-set or forwarder depth".into());
  }
  let target = modules
    .iter()
    .find(|item| item.name.eq_ignore_ascii_case(module))
    .ok_or_else(|| format!("remote module not loaded: {module}"))?;
  let header = read_process_pe_header(process, target.base, "forwarded module export header")?;
  let identity = pe::parse(&header, 0)?;
  let nt = u32::from_le_bytes(header[0x3c..0x40].try_into().unwrap()) as usize;
  let optional = nt + 24;
  let export_rva = read_u32_slice(&header, optional + 112)? as usize;
  let export_size = read_u32_slice(&header, optional + 116)? as usize;
  if export_rva == 0 ||
    export_size < 40 ||
    export_rva.checked_add(export_size).ok_or("export bounds overflow")? > identity.image_size as usize
  {
    return Err("remote export directory is invalid".into());
  }
  let directory = read_remote(
    process,
    remote_array(target.base, export_rva, 0, 40, identity.image_size as usize)?,
    40
  )?;
  let ordinal_base = read_u32_slice(&directory, 16)?;
  let index = ordinal
    .checked_sub(ordinal_base)
    .ok_or("remote export ordinal precedes base")? as usize;
  let function_count = read_u32_slice(&directory, 20)? as usize;
  if index >= function_count {
    return Err("remote export ordinal is outside the function table".into());
  }
  let functions = read_u32_slice(&directory, 28)? as usize;
  let function_address = remote_array(target.base, functions, index, 4, identity.image_size as usize)?;
  let function_bytes = read_remote(process, function_address, 4)?;
  let rva = u32::from_le_bytes(function_bytes.try_into().unwrap()) as usize;
  resolve_rva(
    process,
    modules,
    target.base,
    identity.image_size as usize,
    export_rva,
    export_size,
    rva,
    depth
  )
}

fn read_c_string(process: HANDLE, address: usize, max: usize) -> Result<String, String> {
  let bytes = read_remote(process, address, max)?;
  let end = bytes
    .iter()
    .position(|byte| *byte == 0)
    .ok_or("unterminated remote export string")?;
  String::from_utf8(bytes[..end].to_vec()).map_err(|_| "remote export string is not ASCII/UTF-8".into())
}

fn xsave_capability() -> Result<(u64, usize), String> {
  #[cfg(target_arch = "x86_64")]
  unsafe {
    use std::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv};
    let leaf1 = __cpuid(1);
    if leaf1.ecx & (1 << 26) == 0 || leaf1.ecx & (1 << 27) == 0 || leaf1.ecx & (1 << 28) == 0 {
      return Err("required XSAVE/OSXSAVE/AVX support is unavailable".into());
    }
    let mask = _xgetbv(0);
    if mask & 0x7 != 0x7 {
      return Err("x87/SSE/AVX are not enabled by the OS".into());
    }
    let max_leaf = __cpuid(0).eax;
    if max_leaf < 0xD {
      return Err("XSAVE CPUID leaves are unavailable".into());
    }
    let leafd = __cpuid_count(0xD, 0);
    let size = leafd.ebx as usize;
    if size < 832 || size > 64 * 1024 {
      return Err("invalid XSAVE area size".into());
    }
    Ok((mask, size))
  }
  #[cfg(not(target_arch = "x86_64"))]
  {
    Err("only Windows x64 is supported".into())
  }
}

fn absolute_jump(address: usize) -> [u8; 14] {
  let mut jump = [0u8; 14];
  jump[0] = 0xff;
  jump[1] = 0x25;
  jump[6..14].copy_from_slice(&(address as u64).to_le_bytes());
  jump
}

fn protect_remote(
  process: HANDLE,
  address: *mut c_void,
  size: usize,
  protection: PAGE_PROTECTION_FLAGS
) -> Result<PAGE_PROTECTION_FLAGS, String> {
  let mut old = PAGE_PROTECTION_FLAGS(0);
  unsafe {
    VirtualProtectEx(process, address, size, protection, &mut old).map_err(|e| e.to_string())?;
  }
  Ok(old)
}

fn restore_protection(
  process: HANDLE,
  address: *mut c_void,
  size: usize,
  protection: PAGE_PROTECTION_FLAGS
) -> Result<(), String> {
  let _ = protect_remote(process, address, size, protection)?;
  Ok(())
}

fn flush(process: HANDLE, address: usize, size: usize) -> Result<(), String> {
  unsafe { FlushInstructionCache(process, Some(address as *const c_void), size).map_err(|e| e.to_string()) }
}

fn write_struct_stage<T: Copy>(process: HANDLE, address: usize, value: &T, stage: &str) -> Result<(), String> {
  let bytes = unsafe { std::slice::from_raw_parts(value as *const T as *const u8, size_of::<T>()) };
  write_remote_stage(process, address, bytes, stage)
}

fn read_struct<T: Copy>(process: HANDLE, address: usize) -> Result<T, String> {
  let bytes = read_remote(process, address, size_of::<T>())?;
  let mut value = MaybeUninit::<T>::uninit();
  unsafe {
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), value.as_mut_ptr() as *mut u8, bytes.len());
    Ok(value.assume_init())
  }
}

fn wide_null(value: &std::ffi::OsStr) -> Vec<u8> {
  value.encode_wide().chain(Some(0)).flat_map(u16::to_le_bytes).collect()
}

fn wide_null_units(value: &OsStr) -> Vec<u16> {
  value.encode_wide().chain(Some(0)).collect()
}

fn write_u32_stage(process: HANDLE, address: usize, value: u32, stage: &str) -> Result<(), String> {
  write_remote_stage(process, address, &value.to_le_bytes(), stage)
}
fn read_u16(process: HANDLE, address: usize) -> Result<u16, String> {
  Ok(u16::from_le_bytes(
    read_remote(process, address, 2)?.try_into().unwrap()
  ))
}
fn read_u64(process: HANDLE, address: usize) -> Result<u64, String> {
  Ok(u64::from_le_bytes(
    read_remote(process, address, 8)?.try_into().unwrap()
  ))
}
fn write_u64_stage(process: HANDLE, address: usize, value: u64, stage: &str) -> Result<(), String> {
  write_remote_stage(process, address, &value.to_le_bytes(), stage)
}
fn read_u32_slice(bytes: &[u8], offset: usize) -> Result<u32, String> {
  let end = offset.checked_add(4).ok_or("PE export offset overflow")?;
  bytes
    .get(offset..end)
    .ok_or("truncated PE export data".into())
    .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
}

fn read_process_pe_header(process: HANDLE, base: usize, stage: &'static str) -> Result<Vec<u8>, String> {
  pe::staged_header(base, |address, size| read_remote_stage(process, address, size, stage))
}

fn read_remote(process: HANDLE, address: usize, size: usize) -> Result<Vec<u8>, String> {
  read_remote_stage(process, address, size, "remote memory read")
}

fn read_remote_stage(process: HANDLE, address: usize, size: usize, stage: &str) -> Result<Vec<u8>, String> {
  if size == 0 || size > 64 * 1024 {
    return Err(format!(
      "{stage}: ReadProcessMemory address=0x{address:x} size={size} exceeds bound"
    ));
  }
  let mut bytes = vec![0; size];
  let mut read = 0;
  unsafe {
    ReadProcessMemory(
      process,
      address as *const c_void,
      bytes.as_mut_ptr() as *mut c_void,
      size,
      Some(&mut read)
    )
    .map_err(|e| format!("{stage}: ReadProcessMemory address=0x{address:x} size={size} failed: {e}"))?;
  }
  if read != size {
    return Err(format!(
      "{stage}: ReadProcessMemory address=0x{address:x} size={size} returned {read} bytes"
    ));
  }
  Ok(bytes)
}

fn write_remote_stage(process: HANDLE, address: usize, bytes: &[u8], stage: &str) -> Result<(), String> {
  if bytes.is_empty() || bytes.len() > 64 * 1024 {
    return Err(format!(
      "{stage}: WriteProcessMemory address=0x{address:x} size={} exceeds bound",
      bytes.len()
    ));
  }
  let mut written = 0;
  unsafe {
    WriteProcessMemory(
      process,
      address as *mut c_void,
      bytes.as_ptr() as *const c_void,
      bytes.len(),
      Some(&mut written)
    )
    .map_err(|e| {
      format!(
        "{stage}: WriteProcessMemory address=0x{address:x} size={} failed: {e}",
        bytes.len()
      )
    })?;
  }
  if written != bytes.len() {
    return Err(format!(
      "{stage}: WriteProcessMemory address=0x{address:x} size={} returned {written} bytes",
      bytes.len()
    ));
  }
  Ok(())
}

#[cfg(test)]
mod path_tests {
  use super::*;

  struct FakeResolver {
    calls: Vec<String>,
    fail_at: Option<usize>,
    freed: usize
  }

  impl UnixPathResolver for FakeResolver {
    fn resolve(&mut self, path: &OsStr) -> Result<OsString, String> {
      let call = self.calls.len();
      self.calls.push(path.to_string_lossy().into_owned());
      self.freed += 1;
      if self.fail_at == Some(call) {
        Err("injected resolver failure".into())
      } else {
        Ok(OsString::from(format!("C:\\fixture\\{call}")))
      }
    }
  }

  fn unix_spec() -> Launch {
    Launch {
      bootstrap: PathBuf::from("/fixture/bootstrap.dll"),
      cwd: Some(PathBuf::from("/fixture")),
      timeout_ms: 1000,
      executable: PathBuf::from("/fixture/target.exe"),
      args: vec![OsString::from("/argument/untouched"), OsString::from("two words")],
      unix_paths: true
    }
  }

  #[test]
  fn unix_path_conversion_only_rewrites_role_paths() {
    let spec = unix_spec();
    let args = spec.args.clone();
    let mut resolver = FakeResolver {
      calls: Vec::new(),
      fail_at: None,
      freed: 0
    };
    let converted = convert_unix_paths_with(&spec, &mut resolver).unwrap();
    assert_eq!(
      resolver.calls,
      ["/fixture/bootstrap.dll", "/fixture/target.exe", "/fixture"]
    );
    assert_eq!(converted.args, args);
    assert!(!converted.unix_paths);
    assert_eq!(resolver.freed, 3);
  }

  #[test]
  fn unix_path_conversion_fails_closed_and_releases_each_resolver_result() {
    let mut resolver = FakeResolver {
      calls: Vec::new(),
      fail_at: Some(1),
      freed: 0
    };
    let error = convert_unix_paths_with(&unix_spec(), &mut resolver).unwrap_err();
    assert!(error.contains("target"));
    assert_eq!(resolver.freed, 2);
  }

  #[test]
  fn unix_path_conversion_rejects_non_absolute_or_nul_role_paths() {
    let mut resolver = FakeResolver {
      calls: Vec::new(),
      fail_at: None,
      freed: 0
    };
    let mut spec = unix_spec();
    spec.bootstrap = PathBuf::from("relative.dll");
    assert!(convert_unix_paths_with(&spec, &mut resolver).is_err());
    spec.bootstrap = PathBuf::from("/fixture/\0bootstrap.dll");
    assert!(convert_unix_paths_with(&spec, &mut resolver).is_err());
    assert!(resolver.calls.is_empty());
  }

  #[test]
  fn wine_conversion_helper_handles_existing_root_when_api_is_available() {
    let Ok(mut resolver) = WinePathResolver::new() else {
      return;
    };
    let converted = resolver.resolve(OsStr::new("/")).unwrap();
    let path = PathBuf::from(converted);
    assert!(path.is_absolute());
    assert!(path.is_dir());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn entry_jump_is_register_neutral_rip_indirect() {
    let target = 0x1234_5678_9abc_def0usize;
    let jump = absolute_jump(target);
    assert_eq!(&jump[..6], &[0xff, 0x25, 0, 0, 0, 0]);
    assert_eq!(u64::from_le_bytes(jump[6..14].try_into().unwrap()), target as u64);
  }

  #[test]
  fn remote_spans_start_at_the_table_rva() {
    assert_eq!(remote_span(0x1000, 0x200, 3, 4, 0x1000).unwrap(), 0x1200);
    assert!(remote_span(0x1000, 0x200, 3, 4, 0x205).is_err());
  }

  #[test]
  fn remote_storage_releases_only_after_confirmed_exit() {
    let mut storage = RemoteStorage::default();
    assert!(!storage.release_after_exit);
    storage.release_after_confirmed_exit();
    assert!(storage.release_after_exit);
  }
}
