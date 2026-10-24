//! DXGI Present, ResizeBuffers, Release, and swapchain creation hooks.

use log::{error, info};
use std::{ffi::c_void, sync::Arc};
use windows::{
  Win32::{
    Foundation::{HMODULE, HWND},
    Graphics::{
      Direct3D::{D3D_DRIVER_TYPE, D3D_FEATURE_LEVEL},
      Direct3D11::{D3D11_CREATE_DEVICE_FLAG, ID3D11Device, ID3D11DeviceContext},
      Dxgi::{
        DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FULLSCREEN_DESC, IDXGIAdapter, IDXGIFactory,
        IDXGIFactory2, IDXGIOutput, IDXGISwapChain, IDXGISwapChain1
      }
    }
  },
  core::HRESULT
};
use windows_core::{IUnknown, Interface};

use super::{
  continuations::*,
  factory_hooks::DX11_HOOKS,
  resources::{DX11Swapchain, ResizeBegin, ResizeGate},
  targets::{
    TargetMetadata, dx11_device_identity, find_dx11, mark_release_in_progress, next_swapchain_creation_ticket,
    register_swapchain, retire_swapchain, unmark_release_in_progress
  }
};
use crate::{
  exports::{CreateSwapChainFn, CreateSwapChainForHwndFn, PresentFn, ResizeBuffersFn},
  hooks::{enable_vtable_method, hook_vtable_method},
  internal::{
    INTERFACES,
    interfaces::{render_on_present_thread, retire_thread_host}
  },
  plugins,
  util::log
};

pub(crate) unsafe extern "system" fn dxgi_release_hook(this: *mut c_void) -> u32 {
  let vtable = *(this as *mut *mut *mut c_void);
  let release_slot = *vtable.add(2) as usize;
  let original = ORIGINAL_RELEASES
    .lock()
    .ok()
    .and_then(|originals| originals.get(&release_slot).copied());
  let Some(original) = original else {
    // There is no valid COM return value to synthesize.  This can only happen
    // if a detour was enabled before its immutable continuation was published.
    // Keep the failure explicit rather than pretending Release succeeded.
    panic!("missing original COM Release continuation");
  };
  let tracked = find_dx11(this as usize)
    .and_then(|target| (target.release_vtable == vtable as usize).then_some((target.key, target.generation)));
  if let Some((key, _generation)) = tracked {
    mark_release_in_progress(key, vtable as usize);
  }
  let references = original(this);
  if let Some((key, generation)) = tracked &&
    references == 0
  {
    // The original Release has reached zero; do not inspect or AddRef the
    // freed COM identity after this point.
    retire_swapchain(key, vtable as usize, generation);
  }
  if let Some((key, _generation)) = tracked {
    unmark_release_in_progress(key, vtable as usize);
  }
  references
}

// ----------------- Hook Present -----------------
pub(crate) unsafe extern "system" fn dxgi_present_hook(
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32
) -> HRESULT {
  let Some(_present_guard) = OverlayPresentGuard::enter() else {
    // A nested registered Present forwards the immutable continuation only;
    // the outer guard remains active until its own original call returns.
    let original =
      immutable_present_continuation(this).unwrap_or_else(|| panic!("missing original Present continuation"));
    return forward_present(original, this, sync_interval, flags);
  };
  retire_thread_host();
  let metadata = find_dx11(this as usize);
  let target = metadata.and_then(|meta| DX11Swapchain::from_present(this, meta).map(Arc::new));
  if let Some(target) = target.as_ref() {
    // This catches Rust panics from host/plugin code before they can unwind
    // through the extern hook. Native exceptions are outside Rust's unwind
    // model and are intentionally not claimed to be caught here.
    let overlay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      if let Some(interfaces) = INTERFACES.get() {
        let (accepted, owner_change) = interfaces
          .lock()
          .ok()
          .map(|mut interfaces| {
            let accepted = interfaces.accept_target(target);
            let owner_change = accepted.then(|| interfaces.take_owner_change()).flatten();
            (accepted, owner_change)
          })
          .unwrap_or((false, None));
        if let Some((previous_thread, replacement_thread)) = owner_change {
          // This only updates the manager's lifecycle lane; it performs no
          // plugin callbacks while the Interfaces mutex is held.
          crate::plugins::notify_render_owner_change(previous_thread, replacement_thread);
        }
        if accepted {
          unsafe { render_on_present_thread(target.clone(), flags) };
        }
      }
    }));
    if overlay.is_err() {
      error!("recoverable Rust panic in overlay Present work; forwarding original Present");
    }
  }
  // The registry lock and Interfaces lock are both released before this immutable
  // continuation. It is the only normal exit from this hook.
  let original = target
    .as_ref()
    .map(|target| target.original_present)
    .or_else(|| unsafe { immutable_present_continuation(this) })
    .unwrap_or_else(|| panic!("missing original Present continuation"));
  // Release the frame lease and every frame-local COM reference before
  // entering the original Present. Holding it across Present can deadlock a
  // concurrent ResizeBuffers call inside the graphics runtime.
  drop(target);
  forward_present(original, this, sync_interval, flags)
}

pub(crate) unsafe extern "system" fn dxgi_resize_buffers_hook(
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32
) -> HRESULT {
  let metadata = find_dx11(this as usize);
  let slot = unsafe { *(*(this as *mut *mut *mut c_void)).add(13) } as usize;
  let original = metadata
    .and_then(|target| target.resize)
    .or_else(|| ORIGINAL_RESIZES.lock().ok().and_then(|map| map.get(&slot).copied()))
    .or_else(|| unsafe { immutable_resize_continuation(this) });
  let Some(original) = original else {
    error!("ResizeBuffers hook invariant violated: immutable original continuation missing");
    panic!("missing original ResizeBuffers continuation")
  };
  let Some(target) = find_dx11(this as usize) else {
    return forward_resize(original, this, count, width, height, format, flags);
  };
  match target.gate.begin_resize() {
    ResizeBegin::Rejected => {
      error!("ResizeBuffers called re-entrantly by the Present owner; forwarding without overlay state mutation");
      forward_resize(original, this, count, width, height, format, flags)
    }
    ResizeBegin::Owned => {
      if let Some(interfaces) = INTERFACES.get() {
        if let Ok(mut interfaces) = interfaces.lock() {
          interfaces.invalidate_for(target.key);
        }
      }
      // UiHost retains only device/context; the frame-local RTV is dropped
      // before Present and the Present lease has drained before this point.
      let hr = forward_resize(original, this, count, width, height, format, flags);
      target.gate.finish_resize(hr.is_ok());
      hr
    }
  }
}

unsafe fn install_dxgi_present_hook(
  swapchain: IDXGISwapChain,
  device: ID3D11Device,
  creation_ticket: u64
) -> Result<PresentFn, &'static str> {
  let _install = HOOK_INSTALL_LOCK.lock().map_err(|_| "hook install lock poisoned")?;
  // Get immediate context
  // Get Present vtable
  let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
  let present_addr = *vtable.add(8);

  let present_slot = present_addr as usize;
  let original_present = if let Some(original) = ORIGINAL_PRESENTS
    .lock()
    .map_err(|_| "Present original registry poisoned")?
    .get(&present_slot)
    .copied()
  {
    original
  } else {
    let original: PresentFn = std::mem::transmute(
      min_hook_rs::create_hook(present_addr as *mut _, dxgi_present_hook as *mut _)
        .map_err(|_| "Failed to create Present hook")?
    );
    ORIGINAL_PRESENTS
      .lock()
      .map_err(|_| "Present original registry poisoned")?
      .insert(present_slot, original);
    original
  };

  info!("My swapchain pointer is {:?}", swapchain.as_raw());

  let original_resize: Option<ResizeBuffersFn> = {
    let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
    let slot = *vtable.add(13) as usize;
    let mut resize = ORIGINAL_RESIZES
      .lock()
      .map_err(|_| "Resize original registry poisoned")?
      .get(&slot)
      .copied();
    if resize.is_none() {
      let trampoline = hook_vtable_method(vtable, 13, dxgi_resize_buffers_hook as *mut c_void)
        .map_err(|_| "Failed to create ResizeBuffers hook")?;
      let original: ResizeBuffersFn = std::mem::transmute(trampoline);
      // Publish the immutable continuation before enabling the detour.
      ORIGINAL_RESIZES
        .lock()
        .map_err(|_| "Resize original registry poisoned")?
        .insert(slot, original);
      resize = Some(original);
    }
    if !ENABLED_RESIZE_SLOTS
      .lock()
      .map_err(|_| "Resize enabled registry poisoned")?
      .contains(&slot)
    {
      enable_vtable_method(vtable, 13).map_err(|_| "Failed to enable ResizeBuffers hook")?;
      ENABLED_RESIZE_SLOTS
        .lock()
        .map_err(|_| "Resize enabled registry poisoned")?
        .insert(slot);
    }
    resize
  };

  let release_slot = *vtable.add(2) as usize;
  let release_vtable_key = (vtable as usize, release_slot);
  if !HOOKED_RELEASE_VTABLES
    .lock()
    .map_err(|_| "Release vtable registry poisoned")?
    .contains(&release_vtable_key)
  {
    if !ORIGINAL_RELEASES
      .lock()
      .map_err(|_| "Release original registry poisoned")?
      .contains_key(&release_slot)
    {
      let trampoline = hook_vtable_method(vtable, 2, dxgi_release_hook as *mut c_void)
        .map_err(|_| "Failed to create COM Release hook")?;
      ORIGINAL_RELEASES
        .lock()
        .map_err(|_| "Release original registry poisoned")?
        .insert(release_slot, std::mem::transmute(trampoline));
    }
    HOOKED_RELEASE_VTABLES
      .lock()
      .map_err(|_| "Release vtable registry poisoned")?
      .insert(release_vtable_key);
  }
  if !ENABLED_RELEASES
    .lock()
    .map_err(|_| "Release enabled registry poisoned")?
    .contains(&release_slot)
  {
    // Publish ORIGINAL_RELEASES and the vtable identity before enabling the
    // detour.  MinHook enables a function address globally, so a shared COM
    // implementation is enabled once even when several vtables use it.
    enable_vtable_method(vtable, 2).map_err(|_| "Failed to enable COM Release hook")?;
    ENABLED_RELEASES
      .lock()
      .map_err(|_| "Release enabled registry poisoned")?
      .insert(release_slot);
  }

  let hwnd = swapchain
    .GetDesc()
    .map_err(|_| "Failed to read swapchain description")?
    .OutputWindow;
  // Push to renderer-independent registry. The original functions are immutable
  // prerequisites for a usable target; never invent a continuation.
  register_swapchain(TargetMetadata {
    key: swapchain.as_raw() as usize,
    hwnd: hwnd.0 as usize,
    generation: 0,
    device_identity: dx11_device_identity(&device),
    release_vtable: vtable as usize,
    creation_ticket,
    present: original_present,
    resize: original_resize,
    gate: Arc::new(ResizeGate::new())
  });

  if !HOOKED_PRESENT_SLOTS.lock().unwrap().contains(&present_slot) {
    min_hook_rs::enable_hook(present_addr as *mut _).map_err(|_| "Failed to enable Present hook")?;
    HOOKED_PRESENT_SLOTS.lock().unwrap().insert(present_slot);
  }

  // HOOKED_SWAPCHAINS.lock().unwrap().push(DX11Swapchain {
  //   swapchain,
  //   device,
  //   context,
  //   original_present: Some(original_present)
  // });

  Ok(original_present)
}

pub(super) unsafe fn on_swapchain_created(swapchain: *mut IDXGISwapChain, creation_ticket: u64) -> Result<(), String> {
  if !swapchain.is_null() {
    let sc = IDXGISwapChain::from_raw_borrowed(&(swapchain as *mut c_void))
      .ok_or("invalid swapchain")?
      .clone();
    // Query the returned swap chain.  In particular, the factory's IUnknown
    // device argument may be D3D12 and must never be cast to ID3D11Device.
    let device = sc.GetDevice::<ID3D11Device>().map_err(|_| "swapchain is not DX11")?;
    info!("[HOOK] Swapchain created: {:?}", swapchain);
    install_dxgi_present_hook(sc, device, creation_ticket)?;
    return Ok(());
  }
  Err("swapchain or device was null".into())
}

// IDXGIFactory::CreateSwapChain
pub(crate) unsafe extern "system" fn create_swapchain_hook(
  this: *mut IDXGIFactory,
  device: *mut IUnknown,
  desc: *const DXGI_SWAP_CHAIN_DESC,
  swapchain: *mut *mut IDXGISwapChain
) -> HRESULT {
  info!("[HOOK] hooked create_swapchain called");

  // call original CreateSwapChain
  let Some(orig) = immutable_create_swapchain_continuation(this) else {
    error!("CreateSwapChain hook invariant violated: immutable original continuation missing");
    return E_FAIL_HRESULT;
  };
  let hr = unsafe { orig(this, device, desc, swapchain) };

  if hr.is_ok() && !swapchain.is_null() && !(*swapchain).is_null() {
    info!("swapchain is created");
    let sc = unsafe { *swapchain };
    let _ = on_swapchain_created(sc, next_swapchain_creation_ticket());
  }
  hr
}

pub(crate) unsafe extern "system" fn create_swapchain_for_hwnd_hook(
  this: *mut IDXGIFactory2,
  _device: *mut IUnknown,
  hwnd: HWND,
  desc: *const DXGI_SWAP_CHAIN_DESC1,
  fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
  restrict_to_output: *mut IDXGIOutput,
  swapchain: *mut *mut IDXGISwapChain1
) -> HRESULT {
  unsafe {
    let Some(orig) = immutable_create_swapchain_for_hwnd_continuation(this) else {
      error!("CreateSwapChainForHwnd hook invariant violated: immutable original continuation missing");
      return E_FAIL_HRESULT;
    };
    let hr = orig(
      this,
      _device,
      hwnd,
      desc,
      fullscreen_desc,
      restrict_to_output,
      swapchain
    );
    if hr.is_ok() && !swapchain.is_null() && !(*swapchain).is_null() {
      // Use the returned swap chain's QI rather than assuming the factory
      // input IUnknown is an ID3D11Device; D3D12 callers are valid here.
      let _ = on_swapchain_created(*swapchain as *mut IDXGISwapChain, next_swapchain_creation_ticket());
    }
    hr
  }
}

#[cfg(test)]
#[path = "swapchain_hooks_tests.rs"]
mod tests;
