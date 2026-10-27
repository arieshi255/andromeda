use std::{
  collections::HashMap,
  ffi::c_void,
  path::PathBuf,
  sync::{
    Mutex, OnceLock,
    atomic::{AtomicUsize, Ordering}
  }
};

use windows::{
  Win32::{
    Foundation::{FreeLibrary, HMODULE, MAX_PATH},
    System::{
      LibraryLoader::{GetModuleFileNameW, LoadLibraryW},
      SystemInformation::GetSystemDirectoryW
    }
  },
  core::PCWSTR
};

use crate::{ENTRY_MODULE, utils::win32::get_module_symbol_address};

pub const ERROR_PROC_NOT_FOUND: u32 = 127;
const ERROR_MOD_NOT_FOUND: u32 = 126;
const ERROR_BAD_EXE_FORMAT: u32 = 193;
const ERROR_REENTRANT_LOAD: u32 = 0x8000_FFFF;

thread_local! {
  static LOADING_DLLS: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A permanently retained absolute system-DLL reference with an independent
/// address cache for each exported symbol.
pub struct RealDll {
  name: &'static str,
  handle: AtomicUsize,
  symbols: OnceLock<Mutex<HashMap<&'static str, usize>>>
}

impl RealDll {
  pub const fn new(name: &'static str) -> Self {
    Self {
      name,
      handle: AtomicUsize::new(0),
      symbols: OnceLock::new()
    }
  }

  fn load(&self) -> Result<usize, u32> {
    let identity = self as *const Self as usize;
    if let Some(handle) = self.published_handle() {
      return Ok(handle);
    }
    let _guard = LoadingGuard::enter(identity)?;
    if let Some(handle) = self.published_handle() {
      return Ok(handle);
    }

    // LoadLibraryW and all validation happen outside cache publication. A
    // competing caller may load the same module; the loser releases only its
    // duplicate reference while the canonical published owner is retained.
    let module = self.load_absolute_system_dll()?;
    let candidate = module.0 as usize;
    match self
      .handle
      .compare_exchange(0, candidate, Ordering::Release, Ordering::Acquire)
    {
      Ok(_) => Ok(candidate),
      Err(existing) => {
        unsafe {
          let _ = FreeLibrary(module);
        }
        Ok(existing)
      }
    }
  }

  fn published_handle(&self) -> Option<usize> {
    match self.handle.load(Ordering::Acquire) {
      0 => None,
      handle => Some(handle)
    }
  }

  fn load_absolute_system_dll(&self) -> Result<HMODULE, u32> {
    let path = system_dll_path(self.name).ok_or(ERROR_MOD_NOT_FOUND)?;
    let wide = path.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
    let module = unsafe { LoadLibraryW(PCWSTR::from_raw(wide.as_ptr())) }.map_err(|_| ERROR_MOD_NOT_FOUND)?;
    let handle = module.0 as usize;
    let entry_module = ENTRY_MODULE.load(std::sync::atomic::Ordering::Acquire) as usize;
    if entry_module != 0 {
      let entry_handle = HMODULE(entry_module as *mut c_void);
      let is_self = handle == entry_module ||
        module_path(entry_handle)
          .zip(module_path(module))
          .is_some_and(|(entry, loaded)| normalize_path(&entry) == normalize_path(&loaded));
      if is_self {
        unsafe {
          let _ = FreeLibrary(module);
        }
        return Err(ERROR_BAD_EXE_FORMAT);
      }
    }
    Ok(module)
  }

  pub fn try_get_orig_fn<T>(&self, symbol: &'static str) -> Result<T, u32> {
    let symbols = self.symbols.get_or_init(|| Mutex::new(HashMap::new()));
    let cached = symbols.lock().map_err(|_| ERROR_REENTRANT_LOAD)?.get(symbol).copied();
    let address = if let Some(address) = cached {
      address
    } else {
      // Loading and symbol resolution happen outside the cache mutex. This is
      // important when a loader callback re-enters a proxy export.
      let handle = self.load()?;
      let address = get_module_symbol_address(handle, symbol).ok_or(ERROR_PROC_NOT_FOUND)?;
      symbols
        .lock()
        .map_err(|_| ERROR_REENTRANT_LOAD)?
        .entry(symbol)
        .or_insert(address);
      address
    };
    Ok(unsafe { std::mem::transmute_copy(&address) })
  }

  /// Existing entrypoint wrappers retain their historical panic-on-missing
  /// continuation behavior. New proxy exports use `try_get_orig_fn` instead.
  pub fn get_orig_fn<T>(&self, symbol: &'static str) -> T {
    self
      .try_get_orig_fn(symbol)
      .unwrap_or_else(|error| panic!("Could not resolve '{}' from {}: error {}", symbol, self.name, error))
  }
}

struct LoadingGuard {
  identity: usize
}

impl LoadingGuard {
  fn enter(identity: usize) -> Result<Self, u32> {
    let already_loading = LOADING_DLLS.with(|loading| loading.borrow().contains(&identity));
    if already_loading {
      return Err(ERROR_REENTRANT_LOAD);
    }
    LOADING_DLLS.with(|loading| loading.borrow_mut().push(identity));
    Ok(Self { identity })
  }
}

impl Drop for LoadingGuard {
  fn drop(&mut self) {
    LOADING_DLLS.with(|loading| {
      let mut loading = loading.borrow_mut();
      if loading.last().is_some_and(|identity| *identity == self.identity) {
        loading.pop();
      } else {
        loading.retain(|identity| *identity != self.identity);
      }
    });
  }
}

fn system_dll_path(name: &str) -> Option<String> {
  let mut buffer = vec![0u16; MAX_PATH as usize];
  let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
  if length == 0 || length >= buffer.len() {
    return None;
  }
  let directory = String::from_utf16_lossy(&buffer[..length]);
  Some(PathBuf::from(directory).join(name).to_string_lossy().into_owned())
}

fn module_path(module: HMODULE) -> Option<String> {
  let mut buffer = vec![0u16; 32768];
  let length = unsafe { GetModuleFileNameW(Some(module), &mut buffer) } as usize;
  (length != 0 && length < buffer.len()).then(|| String::from_utf16_lossy(&buffer[..length]))
}

fn normalize_path(path: &str) -> String {
  path.replace('/', "\\").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
  use super::{ERROR_PROC_NOT_FOUND, ERROR_REENTRANT_LOAD, LOADING_DLLS, LoadingGuard, RealDll};
  use windows::Win32::Foundation::{GetLastError, HWND, SetLastError, WIN32_ERROR};
  use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
  use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

  type GetCurrentProcessIdFn = unsafe extern "system" fn() -> u32;
  type GetCurrentThreadIdFn = unsafe extern "system" fn() -> u32;
  type GetLastErrorFn = unsafe extern "system" fn() -> WIN32_ERROR;
  type GetDesktopWindowFn = unsafe extern "system" fn() -> HWND;

  #[test]
  fn symbols_are_cached_per_instance_and_per_name() {
    let first = RealDll::new("not-a-real-dinput8.dll");
    let second = RealDll::new("not-a-real-dinput8.dll");
    let first_symbols = first
      .symbols
      .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    first_symbols.lock().unwrap().insert("first", 11);
    first_symbols.lock().unwrap().insert("second", 22);
    let second_symbols = second
      .symbols
      .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    assert_eq!(first_symbols.lock().unwrap().get("first"), Some(&11));
    assert_eq!(first_symbols.lock().unwrap().get("second"), Some(&22));
    assert!(second_symbols.lock().unwrap().get("first").is_none());
    assert!(first.try_get_orig_fn::<usize>("missing").is_err());
    assert!(second.try_get_orig_fn::<usize>("missing").is_err());
    assert_ne!(ERROR_PROC_NOT_FOUND, 0);
  }

  #[test]
  fn recursive_first_load_fails_closed_without_entering_cache_publication() {
    let dll = RealDll::new("dinput8.dll");
    let identity = &dll as *const RealDll as usize;
    LOADING_DLLS.with(|loading| loading.borrow_mut().push(identity));
    assert_eq!(dll.load(), Err(ERROR_REENTRANT_LOAD));
    LOADING_DLLS.with(|loading| loading.borrow_mut().clear());
  }

  #[test]
  fn loading_guard_pops_when_a_load_path_panics() {
    let identity = 0x5a5ausize;
    let result = std::panic::catch_unwind(|| {
      let _guard = LoadingGuard::enter(identity).unwrap();
      panic!("synthetic load-path panic");
    });
    assert!(result.is_err());
    assert!(LoadingGuard::enter(identity).is_ok());
    LOADING_DLLS.with(|loading| loading.borrow_mut().clear());
  }

  #[test]
  fn native_symbol_replies_are_typed_and_not_cross_cached() {
    let kernel32 = RealDll::new("kernel32.dll");
    let process_id: GetCurrentProcessIdFn = kernel32.try_get_orig_fn("GetCurrentProcessId").unwrap();
    let thread_id: GetCurrentThreadIdFn = kernel32.try_get_orig_fn("GetCurrentThreadId").unwrap();
    assert_eq!(unsafe { process_id() }, unsafe { GetCurrentProcessId() });
    assert_eq!(unsafe { thread_id() }, unsafe { GetCurrentThreadId() });

    let get_last_error: GetLastErrorFn = kernel32.try_get_orig_fn("GetLastError").unwrap();
    unsafe { SetLastError(WIN32_ERROR(0x5a5a)) };
    assert_eq!(unsafe { get_last_error().0 }, 0x5a5a);
    assert_ne!(process_id as usize, thread_id as usize);

    let user32 = RealDll::new("user32.dll");
    let get_desktop_window: GetDesktopWindowFn = user32.try_get_orig_fn("GetDesktopWindow").unwrap();
    assert_eq!(unsafe { get_desktop_window().0 }, unsafe { GetDesktopWindow().0 });
  }
}
