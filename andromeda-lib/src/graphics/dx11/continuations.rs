//! Immutable native continuation registries and lookup.

use once_cell::sync::Lazy;
use std::{
  cell::Cell,
  collections::{HashMap, HashSet},
  ffi::c_void,
  sync::Mutex
};
use windows::{
  Win32::Graphics::Dxgi::{
    IDXGIFactory, IDXGIFactory2, IDXGISwapChain, IDXGISwapChain1, IDXGISwapChain3, IDXGISwapChain3_Vtbl
  },
  core::HRESULT
};

use super::targets::find_dx11;
use crate::exports::{
  CreateSwapChainFn, CreateSwapChainForHwndFn, Present1Fn, PresentFn, ResizeBuffers1Fn, ResizeBuffersFn
};

/// Generated windows-rs layout-derived slot.  The field offset is the ABI
/// source of truth; the Windows x64 layout is slot 39.
pub(crate) const RESIZE_BUFFERS1_SLOT: usize =
  std::mem::offset_of!(IDXGISwapChain3_Vtbl, ResizeBuffers1) / std::mem::size_of::<usize>();
const _: () = assert!(RESIZE_BUFFERS1_SLOT == 39);

pub(crate) static HOOKED_PRESENT_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static ORIGINAL_PRESENTS: Lazy<Mutex<HashMap<usize, PresentFn>>> = Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) static ORIGINAL_PRESENT1S: Lazy<Mutex<HashMap<usize, Present1Fn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) static ENABLED_PRESENT1_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static FAILED_PRESENT1_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static ORIGINAL_RESIZES: Lazy<Mutex<HashMap<usize, ResizeBuffersFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) static ORIGINAL_RESIZE1S: Lazy<Mutex<HashMap<usize, ResizeBuffers1Fn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
pub(crate) static ORIGINAL_RELEASES: Lazy<Mutex<HashMap<usize, ReleaseFn>>> = Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) static ENABLED_RELEASES: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static HOOKED_RELEASE_VTABLES: Lazy<Mutex<HashSet<(usize, usize)>>> =
  Lazy::new(|| Mutex::new(HashSet::new()));
pub(super) static ORIGINAL_CREATE_SWAPCHAINS: Lazy<Mutex<HashMap<usize, CreateSwapChainFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(super) static ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND: Lazy<Mutex<HashMap<usize, CreateSwapChainForHwndFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(super) static ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS: Lazy<Mutex<HashMap<usize, CreateSwapChainFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
pub(super) static ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS: Lazy<
  Mutex<HashMap<usize, CreateSwapChainForHwndFn>>
> = Lazy::new(|| Mutex::new(HashMap::new()));
pub(crate) static ENABLED_RESIZE_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static ENABLED_RESIZE1_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(super) static ENABLED_FACTORY_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
pub(crate) static HOOK_INSTALL_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

#[cfg(test)]
mod tests {
  use super::{IDXGISwapChain3_Vtbl, RESIZE_BUFFERS1_SLOT};

  #[test]
  fn resize_buffers1_slot_uses_generated_vtable_layout() {
    let generated = std::mem::offset_of!(IDXGISwapChain3_Vtbl, ResizeBuffers1) / std::mem::size_of::<usize>();
    assert_eq!(generated, RESIZE_BUFFERS1_SLOT);
    assert_eq!(RESIZE_BUFFERS1_SLOT, 39);
  }
}

thread_local! {
  static G_IN_DXGI_RUNTIME: Cell<bool> = const { Cell::new(false) };
  static IN_OVERLAY_PRESENT: Cell<bool> = const { Cell::new(false) }
}

pub(super) struct OverlayPresentGuard;

impl OverlayPresentGuard {
  pub(super) fn enter() -> Option<Self> {
    IN_OVERLAY_PRESENT.with(|active| if active.replace(true) { None } else { Some(Self) })
  }
}

impl Drop for OverlayPresentGuard {
  fn drop(&mut self) {
    IN_OVERLAY_PRESENT.with(|active| active.set(false));
  }
}

#[inline]
pub(super) unsafe fn forward_present(
  original: PresentFn,
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32
) -> HRESULT {
  original(this, sync_interval, flags)
}

#[inline]
pub(super) unsafe fn forward_resize(
  original: ResizeBuffersFn,
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32
) -> HRESULT {
  original(this, count, width, height, format, flags)
}

pub(super) unsafe fn immutable_present_continuation(this: *mut IDXGISwapChain) -> Option<PresentFn> {
  find_dx11(this as usize).map(|target| target.present).or_else(|| {
    let vtable = *(this as *mut *mut *mut c_void);
    let slot = *vtable.add(8) as usize;
    original_present_address(slot)
  })
}

pub(super) unsafe fn immutable_present1_continuation(this: *mut IDXGISwapChain1) -> Option<Present1Fn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(22) as usize;
  original_present1_address(slot)
}

pub(super) fn original_present_address(address: usize) -> Option<PresentFn> {
  ORIGINAL_PRESENTS.lock().ok().and_then(|map| map.get(&address).copied())
}

pub(super) fn original_present1_address(address: usize) -> Option<Present1Fn> {
  ORIGINAL_PRESENT1S
    .lock()
    .ok()
    .and_then(|map| map.get(&address).copied())
}

pub(super) unsafe fn immutable_resize_continuation(this: *mut IDXGISwapChain) -> Option<ResizeBuffersFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(13) as usize;
  ORIGINAL_RESIZES.lock().ok().and_then(|map| map.get(&slot).copied())
}

pub(super) const E_FAIL_HRESULT: HRESULT = HRESULT(0x8000_4005u32 as i32);

pub(super) unsafe fn immutable_create_swapchain_continuation(this: *mut IDXGIFactory) -> Option<CreateSwapChainFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(10) as usize;
  ORIGINAL_CREATE_SWAPCHAINS
    .lock()
    .ok()
    .and_then(|map| map.get(&(vtable as usize)).copied())
    .or_else(|| {
      ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .ok()
        .and_then(|map| map.get(&slot).copied())
    })
}

pub(super) unsafe fn immutable_create_swapchain_for_hwnd_continuation(
  this: *mut IDXGIFactory2
) -> Option<CreateSwapChainForHwndFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(15) as usize;
  ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
    .lock()
    .ok()
    .and_then(|map| map.get(&(vtable as usize)).copied())
    .or_else(|| {
      ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
        .lock()
        .ok()
        .and_then(|map| map.get(&slot).copied())
    })
}
