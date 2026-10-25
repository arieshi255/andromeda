#![cfg(all(target_arch = "x86_64", target_os = "windows"))]

//! Regression fixture for MinHook's signed RIP-relative displacement handling.
//!
//! The data word deliberately precedes the generated function, so the `mov` has
//! a negative i32 displacement. Keep the executable allocation alive until
//! process exit: this test owns the code buffer and does not depend on a
//! backend-specific code-page teardown order.

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};
use windows::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};

type FixtureFn = unsafe extern "win64" fn() -> u32;

const VALUE: u32 = 0x1357_9bdf;
const DETOUR_DELTA: u32 = 0x1020;

static ORIGINAL: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static DETOUR_CALLS: AtomicUsize = AtomicUsize::new(0);

unsafe extern "win64" fn detour() -> u32 {
  DETOUR_CALLS.fetch_add(1, Ordering::SeqCst);
  let original = ORIGINAL.load(Ordering::SeqCst);
  assert!(!original.is_null(), "MinHook did not publish the trampoline");
  let original: FixtureFn = unsafe { std::mem::transmute(original) };
  (unsafe { original() }) + DETOUR_DELTA
}

#[test]
fn negative_rip_relative_function_hooks_and_restores() {
  min_hook_rs::initialize().expect("MinHook initialize");

  // Data is before the function. This is the regression shape: the RIP
  // displacement is negative when decoded as i32, but was previously cast to
  // u64 before an overflow-checked addition in min_hook_rs 2.1.0.
  let allocation = unsafe { VirtualAlloc(None, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as *mut u8;
  assert!(!allocation.is_null(), "fixture allocation");
  let data = allocation as *mut u32;
  let function = unsafe { allocation.add(0x100) };
  let next_rip = unsafe { function.add(6) } as usize;
  let displacement = (data as usize as i64) - (next_rip as i64);
  assert!(displacement < 0, "fixture must use a negative RIP displacement");
  assert!(i32::try_from(displacement).is_ok(), "fixture displacement must fit i32");

  unsafe {
    data.write(VALUE);
    // mov eax, [rip + disp32]; ret
    function.write(0x8b);
    function.add(1).write(0x05);
    function
      .add(2)
      .copy_from_nonoverlapping((displacement as i32).to_le_bytes().as_ptr(), 4);
    function.add(6).write(0xc3);
  }

  let target: *mut c_void = function.cast();
  let target_fn: FixtureFn = unsafe { std::mem::transmute(target) };
  assert_eq!(unsafe { target_fn() }, VALUE, "unhooked fixture returned its data word");

  let trampoline = min_hook_rs::create_hook(target, detour as *mut c_void).expect("create negative-RIP hook");
  ORIGINAL.store(trampoline, Ordering::SeqCst);
  let original: FixtureFn = unsafe { std::mem::transmute(trampoline) };
  assert_eq!(unsafe { original() }, VALUE, "trampoline called the original fixture");

  min_hook_rs::enable_hook(target).expect("enable negative-RIP hook");
  assert_eq!(
    unsafe { target_fn() },
    VALUE + DETOUR_DELTA,
    "enabled target reached typed detour"
  );
  assert_eq!(DETOUR_CALLS.load(Ordering::SeqCst), 1, "detour was observably called");

  min_hook_rs::disable_hook(target).expect("disable negative-RIP hook");
  assert_eq!(unsafe { target_fn() }, VALUE, "disabled target returned to original");
  assert_eq!(
    DETOUR_CALLS.load(Ordering::SeqCst),
    1,
    "disabled target bypassed detour"
  );

  min_hook_rs::remove_hook(target).expect("remove negative-RIP hook");
  // Deliberately retain the owned executable buffer through process exit. This
  // avoids making test success depend on internal trampoline teardown timing.
  let _retained_allocation = allocation;
}
