use std::ffi::c_void;

use log::{error, info};
use windows::Win32::Foundation::{SetLastError, WIN32_ERROR};

#[cfg(feature = "proxy-dinput8")]
use crate::proxy_startup;
use crate::{DirectInput8CreateFn, GUID, HINSTANCE, HRESULT, IUnknown, entrypoint::DINPUT8};

#[cfg(feature = "proxy-dinput8")]
type DllCanUnloadNowFn = unsafe extern "system" fn() -> HRESULT;
#[cfg(feature = "proxy-dinput8")]
type DllGetClassObjectFn = unsafe extern "system" fn(*const GUID, *const GUID, *mut *mut c_void) -> HRESULT;
#[cfg(feature = "proxy-dinput8")]
type DllRegisterServerFn = unsafe extern "system" fn() -> HRESULT;
#[cfg(feature = "proxy-dinput8")]
type GetdfDIJoystickFn = unsafe extern "system" fn() -> *const c_void;

#[cfg(feature = "proxy-dinput8")]
const E_PROC_NOT_FOUND: HRESULT = HRESULT(0x8007_007Fu32 as i32);
#[cfg(feature = "proxy-dinput8")]
const S_FALSE: HRESULT = HRESULT(1);

#[cfg(feature = "proxy-dinput8")]
fn getdf_resolution_failure<F>(error_code: u32, diagnose: F) -> *const c_void
where
  F: FnOnce(u32)
{
  diagnose(error_code);
  unsafe { SetLastError(WIN32_ERROR(crate::utils::win32::dll::ERROR_PROC_NOT_FOUND)) };
  std::ptr::null()
}

#[cfg(feature = "proxy-dinput8")]
fn resolution_failure(symbol: &str, error_code: u32) -> HRESULT {
  error!("dinput8 proxy could not resolve {symbol} from the absolute system DLL; error={error_code}");
  if error_code & 0x8000_0000 != 0 {
    HRESULT(error_code as i32)
  } else {
    HRESULT(0x8007_0000u32 as i32 | (error_code & 0xffff) as i32)
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DirectInput8Create(
  hinst: HINSTANCE,
  dw_version: u32,
  riidltf: *const GUID,
  ppv_out: *mut *mut c_void,
  punk_outer: *mut IUnknown
) -> HRESULT {
  #[cfg(feature = "proxy-dinput8")]
  proxy_startup::schedule_once();
  info!("DirectInput8Create called (dw_version={dw_version})");
  #[cfg(feature = "proxy-dinput8")]
  {
    let real: DirectInput8CreateFn = match DINPUT8.try_get_orig_fn("DirectInput8Create") {
      Ok(real) => real,
      Err(error_code) => {
        if !ppv_out.is_null() {
          unsafe { *ppv_out = std::ptr::null_mut() };
        }
        return resolution_failure("DirectInput8Create", error_code);
      }
    };
    unsafe { real(hinst, dw_version, riidltf, ppv_out, punk_outer) }
  }
  #[cfg(not(feature = "proxy-dinput8"))]
  {
    let real: DirectInput8CreateFn = DINPUT8.get_orig_fn("DirectInput8Create");
    unsafe { real(hinst, dw_version, riidltf, ppv_out, punk_outer) }
  }
}

#[cfg(feature = "proxy-dinput8")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
  #[cfg(feature = "proxy-dinput8")]
  if proxy_startup::module_pinned() {
    return S_FALSE;
  }
  match DINPUT8.try_get_orig_fn::<DllCanUnloadNowFn>("DllCanUnloadNow") {
    Ok(real) => unsafe { real() },
    Err(error_code) => resolution_failure("DllCanUnloadNow", error_code)
  }
}

#[cfg(feature = "proxy-dinput8")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
  rclsid: *const GUID,
  riid: *const GUID,
  ppv: *mut *mut c_void
) -> HRESULT {
  match DINPUT8.try_get_orig_fn::<DllGetClassObjectFn>("DllGetClassObject") {
    Ok(real) => unsafe { real(rclsid, riid, ppv) },
    Err(error_code) => {
      if !ppv.is_null() {
        unsafe { *ppv = std::ptr::null_mut() };
      }
      resolution_failure("DllGetClassObject", error_code)
    }
  }
}

#[cfg(feature = "proxy-dinput8")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
  match DINPUT8.try_get_orig_fn::<DllRegisterServerFn>("DllRegisterServer") {
    Ok(real) => unsafe { real() },
    Err(error_code) => resolution_failure("DllRegisterServer", error_code)
  }
}

#[cfg(feature = "proxy-dinput8")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
  match DINPUT8.try_get_orig_fn::<DllRegisterServerFn>("DllUnregisterServer") {
    Ok(real) => unsafe { real() },
    Err(error_code) => resolution_failure("DllUnregisterServer", error_code)
  }
}

#[cfg(feature = "proxy-dinput8")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn GetdfDIJoystick() -> *const c_void {
  match DINPUT8.try_get_orig_fn::<GetdfDIJoystickFn>("GetdfDIJoystick") {
    Ok(real) => unsafe { real() },
    Err(error_code) => getdf_resolution_failure(error_code, |error_code| {
      error!("dinput8 proxy could not resolve GetdfDIJoystick from the absolute system DLL; error={error_code}");
    })
  }
}

#[cfg(feature = "proxy-dinput8")]
#[cfg(test)]
mod tests {
  use super::{E_PROC_NOT_FOUND, S_FALSE, getdf_resolution_failure};
  use std::cell::Cell;
  use windows::Win32::Foundation::{GetLastError, SetLastError, WIN32_ERROR};

  #[test]
  fn missing_proxy_hresult_is_explicit_and_unload_exception_is_s_false() {
    assert_eq!(E_PROC_NOT_FOUND.0 as u32, 0x8007_007F);
    assert_eq!(S_FALSE.0, 1);
  }

  #[test]
  fn getdf_failure_publishes_proc_not_found_after_diagnostic_overwrites_last_error() {
    let observed_diagnostic_error = Cell::new(0);
    unsafe { SetLastError(WIN32_ERROR(6)) };
    let result = getdf_resolution_failure(6, |error_code| {
      observed_diagnostic_error.set(unsafe { GetLastError().0 });
      assert_eq!(error_code, 6);
      unsafe { SetLastError(WIN32_ERROR(6)) };
    });
    assert!(result.is_null());
    assert_eq!(observed_diagnostic_error.get(), 6);
    assert_eq!(unsafe { GetLastError().0 }, 127);
  }
}
