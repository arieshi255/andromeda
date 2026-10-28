#![cfg(all(target_arch = "x86_64", target_os = "windows"))]

use andromeda_abi::AN_OK;
use andromeda_abi::lifecycle::AnLifecycleV1;
use andromeda_common::lifecycle::LifecycleRuntime;
use std::ffi::{CString, c_void};
use std::mem::transmute;
use std::path::Path;
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
use windows::core::PCSTR;

type FixtureRun = unsafe extern "C" fn(*const AnLifecycleV1, *mut c_void) -> i32;
type FixtureObserve = unsafe extern "C" fn(*const AnLifecycleV1) -> u32;
type FixtureCleanup = unsafe extern "C" fn(*const AnLifecycleV1, *mut c_void) -> i32;

struct Fixture(HMODULE);

impl Fixture {
  unsafe fn load(path: &Path) -> Self {
    let path = CString::new(path.to_string_lossy().as_bytes()).expect("fixture path");
    let module = unsafe { LoadLibraryA(PCSTR(path.as_ptr() as *const u8)) }.expect("load lifecycle C DLL");
    Self(module)
  }

  unsafe fn symbol(&self, name: &str) -> unsafe extern "system" fn() -> isize {
    let name = CString::new(name).expect("symbol name");
    unsafe { GetProcAddress(self.0, PCSTR(name.as_ptr() as *const u8)) }.expect("fixture export")
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    unsafe {
      let _ = FreeLibrary(self.0);
    }
  }
}

#[test]
fn real_c_dll_uses_the_actual_core_table_and_retains_userdata_until_return() {
  let path = std::env::var_os("ANDROMEDA_LIFECYCLE_FIXTURE_DLL").expect("fixture DLL path");
  let fixture = unsafe { Fixture::load(Path::new(&path)) };
  let run: FixtureRun = unsafe { transmute(fixture.symbol("lifecycle_fixture_run")) };
  let observe: FixtureObserve = unsafe { transmute(fixture.symbol("lifecycle_fixture_observe")) };
  let cleanup: FixtureCleanup = unsafe { transmute(fixture.symbol("lifecycle_fixture_cleanup")) };

  let runtime = LifecycleRuntime::new();
  let mut host_context = 0x55aa_u64;
  let session = runtime
    .open_session_with_context(0xfeed_0001, (&mut host_context as *mut u64).cast())
    .expect("fixture session");
  assert_eq!(runtime.bind_selected_thread(), AN_OK);
  assert_eq!(session.activate(), AN_OK);
  assert_eq!(session.publish(1, 0), AN_OK);
  let bridge = runtime.bridge();
  let context = bridge.session_context(&session);
  assert_eq!(unsafe { run(bridge.table(), context) }, AN_OK);
  assert_eq!(session.dispatch_pass().expect("fixture dispatch").delivered, 1);
  assert_eq!(unsafe { observe(bridge.table()) }, 1);
  assert_eq!(unsafe { cleanup(bridge.table(), context) }, AN_OK);
  session.revoke();
}
