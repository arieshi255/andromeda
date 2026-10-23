use std::{
  ffi::c_void,
  mem::transmute,
  sync::atomic::{AtomicUsize, Ordering}
};

use windows::{
  Win32::{
    Foundation::{
      DUPLICATE_HANDLE_OPTIONS, DuplicateHandle, ERROR_ACCESS_DENIED, ERROR_NOT_SUPPORTED, HANDLE, HMODULE,
      SetLastError
    },
    System::{
      Diagnostics::Debug::SYMBOL_INFO,
      LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleHandleExW, GetModuleHandleW,
        GetProcAddress, LoadLibraryW
      },
      Memory::PAGE_PROTECTION_FLAGS,
      Threading::{GetCurrentProcess, GetCurrentProcessId}
    }
  },
  core::{BOOL, PCSTR, PCWSTR}
};

use crate::{pe, policy::PROCESS_VM_WRITE};

type OpenProcessFn = unsafe extern "system" fn(u32, BOOL, u32) -> HANDLE;

static ORIGINAL_SYM_FROM_ADDR: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_GLOBAL_OPEN_PROCESS: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_IAT_OPEN_PROCESS: AtomicUsize = AtomicUsize::new(0);

#[derive(Default)]
pub(crate) struct ResidentOwners {
  pinned_modules: Vec<usize>,
  hooks: Vec<HookOwner>,
  pub(crate) iat: Option<IatPatch>
}

#[allow(dead_code)]
struct HookOwner {
  target: usize,
  trampoline: usize
}

#[allow(dead_code)]
pub(crate) struct IatPatch {
  pub(crate) slot: usize,
  pub(crate) original: usize,
  pub(crate) original_protection: PAGE_PROTECTION_FLAGS,
  pub(crate) protection_restored: bool
}

pub(crate) fn install_all(owners: &mut ResidentOwners) -> Result<(), String> {
  pin_module_from_address(sym_from_addr_detour as *const () as usize, owners)?;
  let dbghelp = load_and_pin_system_module("dbghelp.dll", owners)?;
  let kernel32 = pin_named_module("kernel32.dll", owners)?;
  let _kernelbase = pin_named_module("kernelbase.dll", owners)?;

  let sym_from_addr = required_proc(dbghelp, PCSTR::from_raw(c"SymFromAddr".as_ptr().cast()))?;
  install_direct_hook(
    sym_from_addr,
    sym_from_addr_detour as *const () as usize,
    &mut owners.hooks,
    &ORIGINAL_SYM_FROM_ADDR
  )?;

  let open_process = required_proc(kernel32, PCSTR::from_raw(c"OpenProcess".as_ptr().cast()))?;
  install_direct_hook(
    open_process,
    global_open_process_detour as *const () as usize,
    &mut owners.hooks,
    &ORIGINAL_GLOBAL_OPEN_PROCESS
  )?;

  let patch = pe::find_main_open_process_iat()?;
  install_iat_patch(patch, owners)?;
  Ok(())
}

fn install_direct_hook(
  target: usize,
  detour: usize,
  owners: &mut Vec<HookOwner>,
  original: &AtomicUsize
) -> Result<(), String> {
  let trampoline = min_hook_rs::create_hook(target as *mut c_void, detour as *mut c_void)
    .map_err(|_| String::from("failed to create early bootstrap hook"))? as usize;
  original.store(trampoline, Ordering::Release);
  owners.push(HookOwner { target, trampoline });
  min_hook_rs::enable_hook(target as *mut c_void).map_err(|_| String::from("failed to enable early bootstrap hook"))?;
  Ok(())
}

fn install_iat_patch(patch: pe::IatTarget, owners: &mut ResidentOwners) -> Result<(), String> {
  let original = patch.original;
  ORIGINAL_IAT_OPEN_PROCESS.store(original, Ordering::Release);
  owners.iat = Some(IatPatch {
    slot: patch.slot,
    original,
    original_protection: PAGE_PROTECTION_FLAGS::default(),
    protection_restored: false
  });
  let Some(iat) = owners.iat.as_mut() else {
    return Err(String::from("IAT owner publication failed"));
  };
  pe::replace_iat_slot(
    patch.slot,
    original,
    global_iat_open_process_detour as *const () as usize,
    &mut iat.original_protection
  )?;
  iat.protection_restored = true;
  Ok(())
}

fn pin_module_from_address(address: usize, owners: &mut ResidentOwners) -> Result<HMODULE, String> {
  let mut module = HMODULE::default();
  let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN;
  unsafe {
    GetModuleHandleExW(flags, PCWSTR::from_raw(address as *const u16), &mut module)
      .map_err(|_| String::from("failed to pin bootstrap module"))?;
  }
  owners.pinned_modules.push(module.0 as usize);
  Ok(module)
}

fn pin_named_module(name: &str, owners: &mut ResidentOwners) -> Result<HMODULE, String> {
  let wide = wide(name);
  let mut module = HMODULE::default();
  unsafe {
    GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_PIN, PCWSTR(wide.as_ptr()), &mut module)
      .map_err(|_| format!("failed to pin required module {name}"))?;
  }
  owners.pinned_modules.push(module.0 as usize);
  Ok(module)
}

fn load_and_pin_system_module(name: &str, owners: &mut ResidentOwners) -> Result<HMODULE, String> {
  let wide_name = wide(name);
  let existing = unsafe { GetModuleHandleW(PCWSTR(wide_name.as_ptr())).ok() };
  if existing.is_none() {
    let mut directory = [0u16; 32768];
    let length =
      unsafe { windows::Win32::System::SystemInformation::GetSystemDirectoryW(Some(&mut directory)) } as usize;
    if length == 0 || length >= directory.len() {
      return Err(format!("failed to locate system32 for {name}"));
    }
    let mut path = directory[..length].to_vec();
    path.push(b'\\' as u16);
    path.extend_from_slice(&wide_name[..wide_name.len().saturating_sub(1)]);
    path.push(0);
    unsafe {
      LoadLibraryW(PCWSTR(path.as_ptr())).map_err(|_| format!("failed to load required system module {name}"))?;
    }
  }
  pin_named_module(name, owners)
}

fn required_proc(module: HMODULE, name: PCSTR) -> Result<usize, String> {
  unsafe {
    GetProcAddress(module, name)
      .map(|proc| proc as usize)
      .ok_or_else(|| String::from("required bootstrap export was not found"))
  }
}

fn wide(value: &str) -> Vec<u16> {
  value.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn sym_from_addr_detour(
  _process: HANDLE,
  _address: u64,
  _displacement: *mut u64,
  _symbol: *mut SYMBOL_INFO
) -> BOOL {
  unsafe { SetLastError(ERROR_NOT_SUPPORTED) };
  false.into()
}

unsafe extern "system" fn global_open_process_detour(access: u32, inherit: BOOL, pid: u32) -> HANDLE {
  let original = ORIGINAL_GLOBAL_OPEN_PROCESS.load(Ordering::Acquire);
  if original == 0 {
    return HANDLE::default();
  }
  if crate::policy::is_self_process(pid, unsafe { GetCurrentProcessId() }) {
    let current = unsafe { GetCurrentProcess() };
    let mut duplicate = HANDLE::default();
    if unsafe {
      DuplicateHandle(
        current,
        current,
        current,
        &mut duplicate,
        access,
        inherit.as_bool(),
        DUPLICATE_HANDLE_OPTIONS(0)
      )
    }
    .is_ok()
    {
      return duplicate;
    }
    return HANDLE::default();
  }
  let original: OpenProcessFn = unsafe { transmute(original) };
  unsafe { original(access, inherit, pid) }
}

unsafe extern "system" fn global_iat_open_process_detour(access: u32, inherit: BOOL, pid: u32) -> HANDLE {
  let original = ORIGINAL_IAT_OPEN_PROCESS.load(Ordering::Acquire);
  if original == 0 {
    return HANDLE::default();
  }
  if pid == unsafe { GetCurrentProcessId() } && access & PROCESS_VM_WRITE != 0 {
    unsafe { SetLastError(ERROR_ACCESS_DENIED) };
    return HANDLE::default();
  }
  let original: OpenProcessFn = unsafe { transmute(original) };
  unsafe { original(access, inherit, pid) }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::sync::{
    Mutex, OnceLock,
    atomic::{AtomicU32, AtomicUsize}
  };
  use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, GetHandleInformation, GetLastError, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE
  };
  use windows::Win32::System::{
    Memory::{
      MEM_COMMIT, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
      PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualAlloc, VirtualProtect, VirtualQuery
    },
    Threading::{GetProcessId, PROCESS_QUERY_LIMITED_INFORMATION}
  };

  static TEST_LOCK: Mutex<()> = Mutex::new(());
  static FORWARD_CALLS: AtomicUsize = AtomicUsize::new(0);
  static IAT_FORWARD_CALLS: AtomicUsize = AtomicUsize::new(0);
  static IAT_FORWARD_ACCESS: AtomicU32 = AtomicU32::new(0);
  static IAT_FORWARD_INHERIT: AtomicU32 = AtomicU32::new(0);
  static IAT_FORWARD_PID: AtomicU32 = AtomicU32::new(0);
  static PROBE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
  static MINHOOK_INITIALIZED: OnceLock<()> = OnceLock::new();

  unsafe extern "system" fn fixture_open_process(access: u32, inherit: BOOL, pid: u32) -> HANDLE {
    FORWARD_CALLS.fetch_add(1, Ordering::AcqRel);
    assert_eq!(access, 0x1234);
    assert_eq!(inherit, BOOL(1));
    assert_eq!(pid, 0xfeed);
    unsafe { SetLastError(ERROR_ACCESS_DENIED) };
    HANDLE(0x1234usize as *mut c_void)
  }

  unsafe extern "system" fn fixture_iat_open_process(access: u32, inherit: BOOL, pid: u32) -> HANDLE {
    IAT_FORWARD_CALLS.fetch_add(1, Ordering::AcqRel);
    IAT_FORWARD_ACCESS.store(access, Ordering::Release);
    IAT_FORWARD_INHERIT.store(inherit.0 as u32, Ordering::Release);
    IAT_FORWARD_PID.store(pid, Ordering::Release);
    unsafe { SetLastError(ERROR_NOT_SUPPORTED) };
    HANDLE(0x5678usize as *mut c_void)
  }

  unsafe extern "system" fn probe_detour() -> u32 {
    let trampoline = PROBE_TRAMPOLINE.load(Ordering::Acquire);
    if trampoline == 0 {
      return 0;
    }
    let original: unsafe extern "system" fn() -> u32 = unsafe { transmute(trampoline) };
    unsafe { original() + 1 }
  }

  fn private_marker_target() -> usize {
    const MARKER: u32 = 0x1357;
    let target = unsafe { VirtualAlloc(None, 64, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as *mut u8;
    assert!(!target.is_null());
    let mut code = [0x90u8; 64];
    code[0] = 0xb8;
    code[1..5].copy_from_slice(&MARKER.to_le_bytes());
    code[5] = 0xc3;
    unsafe {
      std::ptr::copy_nonoverlapping(code.as_ptr(), target, code.len());
      let mut old = PAGE_PROTECTION_FLAGS::default();
      VirtualProtect(target.cast(), code.len(), PAGE_EXECUTE_READ, &mut old).unwrap();
    }
    target as usize
  }

  #[test]
  fn policy_constants_and_handlers_are_present() {
    let _lock = TEST_LOCK.lock().unwrap();
    assert_eq!(PROCESS_VM_WRITE, 0x20);
    assert_eq!(std::mem::size_of::<OpenProcessFn>(), std::mem::size_of::<usize>());
  }

  #[test]
  fn sym_from_addr_suppresses_call_and_reports_not_supported() {
    let _lock = TEST_LOCK.lock().unwrap();
    unsafe { SetLastError(ERROR_ACCESS_DENIED) };
    let result = unsafe { sym_from_addr_detour(HANDLE::default(), 0, std::ptr::null_mut(), std::ptr::null_mut()) };
    assert!(!result.as_bool());
    assert_eq!(unsafe { GetLastError() }, ERROR_NOT_SUPPORTED);
  }

  #[test]
  fn global_open_process_forwards_nonself_arguments_and_result_once() {
    let _lock = TEST_LOCK.lock().unwrap();
    FORWARD_CALLS.store(0, Ordering::Release);
    ORIGINAL_GLOBAL_OPEN_PROCESS.store(fixture_open_process as *const () as usize, Ordering::Release);
    let result = unsafe { global_open_process_detour(0x1234, BOOL(1), 0xfeed) };
    assert_eq!(result, HANDLE(0x1234usize as *mut c_void));
    assert_eq!(FORWARD_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(unsafe { GetLastError() }, ERROR_ACCESS_DENIED);
  }

  #[test]
  fn global_open_process_self_request_duplicates_a_real_current_process_handle() {
    let _lock = TEST_LOCK.lock().unwrap();
    ORIGINAL_GLOBAL_OPEN_PROCESS.store(1, Ordering::Release);
    let handle =
      unsafe { global_open_process_detour(PROCESS_QUERY_LIMITED_INFORMATION.0, BOOL(1), GetCurrentProcessId()) };
    assert!(!handle.is_invalid() && handle != INVALID_HANDLE_VALUE);
    assert_eq!(unsafe { GetProcessId(handle) }, unsafe { GetCurrentProcessId() });
    let mut handle_flags = 0;
    unsafe { GetHandleInformation(handle, &mut handle_flags).unwrap() };
    assert_ne!(handle_flags & HANDLE_FLAG_INHERIT.0, 0);
    unsafe { CloseHandle(handle).unwrap() };
  }

  #[test]
  fn main_iat_policy_denies_self_vm_write_and_sets_access_denied() {
    let _lock = TEST_LOCK.lock().unwrap();
    ORIGINAL_IAT_OPEN_PROCESS.store(1, Ordering::Release);
    unsafe { SetLastError(ERROR_NOT_SUPPORTED) };
    let handle =
      unsafe { global_iat_open_process_detour(crate::policy::PROCESS_VM_WRITE, BOOL(0), GetCurrentProcessId()) };
    assert!(handle.is_invalid());
    assert_eq!(unsafe { GetLastError() }, ERROR_ACCESS_DENIED);
  }

  #[test]
  fn main_iat_policy_forwards_non_vm_self_and_nonself_requests_once() {
    let _lock = TEST_LOCK.lock().unwrap();
    ORIGINAL_IAT_OPEN_PROCESS.store(fixture_iat_open_process as *const () as usize, Ordering::Release);
    IAT_FORWARD_CALLS.store(0, Ordering::Release);
    let self_pid = unsafe { GetCurrentProcessId() };
    let self_result = unsafe { global_iat_open_process_detour(PROCESS_QUERY_LIMITED_INFORMATION.0, BOOL(1), self_pid) };
    assert_eq!(self_result, HANDLE(0x5678usize as *mut c_void));
    assert_eq!(IAT_FORWARD_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(
      IAT_FORWARD_ACCESS.load(Ordering::Acquire),
      PROCESS_QUERY_LIMITED_INFORMATION.0
    );
    assert_eq!(IAT_FORWARD_INHERIT.load(Ordering::Acquire), 1);
    assert_eq!(IAT_FORWARD_PID.load(Ordering::Acquire), self_pid);
    assert_eq!(unsafe { GetLastError() }, ERROR_NOT_SUPPORTED);

    let nonself_result = unsafe { global_iat_open_process_detour(0x1000, BOOL(0), 0xfeed) };
    assert_eq!(nonself_result, HANDLE(0x5678usize as *mut c_void));
    assert_eq!(IAT_FORWARD_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(IAT_FORWARD_ACCESS.load(Ordering::Acquire), 0x1000);
    assert_eq!(IAT_FORWARD_INHERIT.load(Ordering::Acquire), 0);
    assert_eq!(IAT_FORWARD_PID.load(Ordering::Acquire), 0xfeed);
    assert_eq!(unsafe { GetLastError() }, ERROR_NOT_SUPPORTED);
  }

  #[test]
  fn actual_iat_slot_dispatches_through_policy_detour_and_preserves_chain() {
    let _lock = TEST_LOCK.lock().unwrap();
    let slot = unsafe {
      VirtualAlloc(
        None,
        std::mem::size_of::<usize>(),
        MEM_COMMIT | MEM_RESERVE,
        PAGE_READWRITE
      )
    } as usize;
    assert_ne!(slot, 0);
    unsafe {
      std::ptr::write_volatile(slot as *mut usize, fixture_iat_open_process as *const () as usize);
    }
    ORIGINAL_IAT_OPEN_PROCESS.store(fixture_iat_open_process as *const () as usize, Ordering::Release);
    IAT_FORWARD_CALLS.store(0, Ordering::Release);
    let mut original_protection = PAGE_PROTECTION_FLAGS::default();
    crate::pe::replace_iat_slot(
      slot,
      fixture_iat_open_process as *const () as usize,
      global_iat_open_process_detour as *const () as usize,
      &mut original_protection
    )
    .unwrap();
    let through_slot: OpenProcessFn = unsafe { transmute(std::ptr::read_volatile(slot as *const usize)) };
    let result = unsafe { through_slot(0x1000, BOOL(0), 0xfeed) };
    assert_eq!(result, HANDLE(0x5678usize as *mut c_void));
    assert_eq!(IAT_FORWARD_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(unsafe { GetLastError() }, ERROR_NOT_SUPPORTED);
    let mut information = MEMORY_BASIC_INFORMATION::default();
    unsafe {
      assert_ne!(
        VirtualQuery(
          Some(slot as *const c_void),
          &mut information,
          std::mem::size_of::<MEMORY_BASIC_INFORMATION>()
        ),
        0
      );
    }
    assert!(information.Protect.contains(PAGE_READWRITE));
  }

  #[test]
  fn minhook_fixture_publishes_trampoline_before_enabling_and_calls_through_it() {
    let _lock = TEST_LOCK.lock().unwrap();
    MINHOOK_INITIALIZED.get_or_init(|| {
      min_hook_rs::initialize().expect("MinHook fixture engine initialization failed");
    });
    PROBE_TRAMPOLINE.store(0, Ordering::Release);
    let target_address = private_marker_target();
    let target: unsafe extern "system" fn() -> u32 = unsafe { transmute(target_address) };
    assert_eq!(unsafe { target() }, 0x1357);
    let mut owners = Vec::new();
    install_direct_hook(
      target_address,
      probe_detour as *const () as usize,
      &mut owners,
      &PROBE_TRAMPOLINE
    )
    .unwrap();
    assert_ne!(PROBE_TRAMPOLINE.load(Ordering::Acquire), 0);
    assert_eq!(unsafe { target() }, 0x1358);
    std::mem::forget(owners);
  }
}
