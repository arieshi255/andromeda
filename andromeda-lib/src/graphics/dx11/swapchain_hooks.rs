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
  creation_handoff::{CreationGuard, drain_creation_handoffs},
  diagnostics,
  factory_hooks::DX11_HOOKS,
  late_capture::{self, ProbeScope},
  resources::{DX11Swapchain, ResizeBegin, ResizeGate},
  targets::{
    TargetMetadata, dx11_device_identity, find_dx11, mark_release_in_progress, register_swapchain, retire_swapchain,
    unmark_release_in_progress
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

const DXGI_PRESENT_TEST_FLAG: u32 = 0x1;

unsafe fn render_present_overlay(target: Arc<DX11Swapchain>, flags: u32) {
  let Some(interfaces) = INTERFACES.get() else {
    return;
  };
  let (accepted, owner_change, owner_epoch) = interfaces
    .lock()
    .ok()
    .map(|mut interfaces| {
      let accepted = interfaces.accept_target(&target);
      let owner_change = accepted.then(|| interfaces.take_owner_change()).flatten();
      (accepted, owner_change, interfaces.render_owner_epoch())
    })
    .unwrap_or((false, None, 0));
  // No plugin or render callback is invoked while Interfaces is locked.
  if let Some((previous_thread, replacement_thread)) = owner_change {
    crate::plugins::notify_render_owner_change(previous_thread, replacement_thread);
  }
  if accepted {
    diagnostics::count(&diagnostics::ACCEPTED);
    render_on_present_thread(target, flags, owner_epoch);
  } else {
    diagnostics::count(&diagnostics::REJECTED);
  }
}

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
  #[cfg(feature = "dx12")]
  crate::graphics::dx12::release_target(this, references);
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
    let Some(original) = immutable_present_continuation(this) else {
      error!("missing original Present continuation on nested call");
      return E_FAIL_HRESULT;
    };
    return forward_present(original, this, sync_interval, flags);
  };
  // Resolve the immutable continuation before any late-adoption work can
  // inspect COM state or acquire registry locks.
  let Some(forwarding_original) = immutable_present_continuation(this) else {
    error!("missing original Present continuation");
    return E_FAIL_HRESULT;
  };
  #[cfg(feature = "dx12")]
  if crate::graphics::dx12::find_target(this as usize).is_some() {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
      crate::graphics::dx12::present_target(this, sync_interval, flags, forwarding_original)
    }));
    return match result {
      Ok(hr) => hr,
      Err(_) => {
        error!("panic in DX12 Present dispatch; forwarding original Present");
        crate::graphics::dx12::forward_native(forwarding_original, this, sync_interval, flags)
      }
    };
  }
  if ProbeScope::active() || flags & DXGI_PRESENT_TEST_FLAG != 0 {
    return forward_present(forwarding_original, this, sync_interval, flags);
  }
  let metadata = find_dx11(this as usize);
  diagnostics::count(&diagnostics::PRESENT);
  // Until plugin staging has published eligibility, an unknown chain must be
  // a zero-work forward.  In particular, do not wait on the render host or
  // attempt COM adoption on this callback.
  if metadata.is_none() && !late_capture::eligible() {
    return forward_present(forwarding_original, this, sync_interval, flags);
  }
  retire_thread_host();
  if metadata.is_none() && late_capture::eligible() {
    let outcome = late_capture::adopt_unknown_swapchain(this);
    // The adoption call itself is always forwarded unchanged.  Overlay work
    // starts on the next outer Present after metadata is committed.
    if outcome != late_capture::AdoptionOutcome::Rejected {
      return forward_present(forwarding_original, this, sync_interval, flags);
    }
  }
  let metadata = find_dx11(this as usize);
  let target = metadata.and_then(|meta| DX11Swapchain::from_present(this, meta).map(Arc::new));
  if let Some(target) = target.as_ref() {
    // This catches Rust panics from host/plugin code before they can unwind
    // through the extern hook. Native exceptions are outside Rust's unwind
    // model and are intentionally not claimed to be caught here.
    let overlay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      unsafe { render_present_overlay(target.clone(), flags) };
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
    .unwrap_or(forwarding_original);
  // Release the frame lease and every frame-local COM reference before
  // entering the original Present. Holding it across Present can deadlock a
  // concurrent ResizeBuffers call inside the graphics runtime.
  drop(target);
  forward_present(original, this, sync_interval, flags)
}

pub(crate) unsafe extern "system" fn dxgi_present1_hook(
  this: *mut IDXGISwapChain1,
  sync_interval: u32,
  flags: u32,
  parameters: *const windows::Win32::Graphics::Dxgi::DXGI_PRESENT_PARAMETERS
) -> HRESULT {
  let Some(_present_guard) = OverlayPresentGuard::enter() else {
    let original =
      immutable_present1_continuation(this).unwrap_or_else(|| panic!("missing original Present1 continuation"));
    return original(this, sync_interval, flags, parameters);
  };
  // Present1 has a distinct ABI and continuation registry.  It intentionally
  // forwards the caller's parameter block unchanged on every nested call.
  let original =
    immutable_present1_continuation(this).unwrap_or_else(|| panic!("missing original Present1 continuation"));
  if ProbeScope::active() || flags & DXGI_PRESENT_TEST_FLAG != 0 {
    return original(this, sync_interval, flags, parameters);
  }
  let metadata = find_dx11(this as usize);
  diagnostics::count(&diagnostics::PRESENT1);
  if metadata.is_none() && !late_capture::eligible() {
    return original(this, sync_interval, flags, parameters);
  }
  if metadata.is_none() && late_capture::eligible() {
    let outcome = late_capture::adopt_unknown_swapchain(this.cast());
    if outcome != late_capture::AdoptionOutcome::Rejected {
      return original(this, sync_interval, flags, parameters);
    }
  }
  retire_thread_host();
  // A Present1 call shares the target registry keyed by the COM identity.  The
  // common overlay path is only entered for a previously adopted chain.
  if let Some(meta) = find_dx11(this as usize) {
    if let Some(target) = DX11Swapchain::from_present(this.cast(), meta).map(Arc::new) {
      let overlay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        render_present_overlay(target.clone(), flags);
      }));
      if overlay.is_err() {
        error!("recoverable Rust panic in overlay Present1 work; forwarding original Present1");
      }
    }
  }
  original(this, sync_interval, flags, parameters)
}

pub(crate) unsafe extern "system" fn dxgi_resize_buffers_hook(
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32
) -> HRESULT {
  #[cfg(feature = "dx12")]
  if crate::graphics::dx12::find_target(this as usize).is_some() {
    let original = unsafe { immutable_resize_continuation(this) }
      .unwrap_or_else(|| panic!("missing DX12 ResizeBuffers continuation"));
    return crate::graphics::dx12::resize_target(this, count, width, height, format, flags, original);
  }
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
      log::debug!(
        "DX11 ResizeBuffers: chain={:#x} size={width}x{height} count={count} format={format} flags={flags:#x} result={hr:?} overlay_suspended={}",
        target.key,
        hr.is_err()
      );
      hr
    }
  }
}

pub(crate) unsafe extern "system" fn dxgi_resize_buffers1_hook(
  this: *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain3,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32,
  creation_node_masks: *const u32,
  present_queues: *const *mut c_void
) -> HRESULT {
  let slot = *(*(this as *mut *mut *mut c_void)).add(RESIZE_BUFFERS1_SLOT) as usize;
  let Some(original) = ORIGINAL_RESIZE1S.lock().ok().and_then(|map| map.get(&slot).copied()) else {
    error!("ResizeBuffers1 hook invariant violated: immutable original continuation missing");
    return E_FAIL_HRESULT;
  };
  #[cfg(feature = "dx12")]
  if crate::graphics::dx12::find_target(this as usize).is_some() {
    return crate::graphics::dx12::resize_target1(
      this,
      count,
      width,
      height,
      format,
      flags,
      creation_node_masks,
      present_queues,
      original
    );
  }
  original(
    this,
    count,
    width,
    height,
    format,
    flags,
    creation_node_masks,
    present_queues
  )
}

pub(super) unsafe fn install_dxgi_present_hook(
  swapchain: IDXGISwapChain,
  device: ID3D11Device,
  creation_ticket: u64
) -> Result<PresentFn, String> {
  // Read and validate all COM metadata before entering the commit lock.  The
  // lock only protects hook/registry publication and enablement.
  let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
  let present_addr = *vtable.add(8);
  let present_slot = present_addr as usize;
  let release_slot = *vtable.add(2) as usize;
  let hwnd = swapchain
    .GetDesc()
    .map_err(|_| "Failed to read swapchain description".to_string())?
    .OutputWindow;
  if hwnd.0.is_null() {
    return Err("swapchain has no application window".to_string());
  }
  let present1_vtable = swapchain.cast::<IDXGISwapChain1>().ok().map(|swapchain1| {
    let vtable1 = *(swapchain1.as_raw() as *mut *mut *mut c_void);
    (vtable1, *vtable1.add(22) as usize)
  });
  let resize1_vtable = swapchain
    .cast::<windows::Win32::Graphics::Dxgi::IDXGISwapChain3>()
    .ok()
    .map(|swapchain3| {
      let vtable3 = *(swapchain3.as_raw() as *mut *mut *mut c_void);
      (vtable3, *vtable3.add(RESIZE_BUFFERS1_SLOT) as usize)
    });
  if present1_vtable.is_some_and(|(_, address)| address == present_slot) {
    return Err("Present and Present1 implementation addresses collide across signatures".to_string());
  }
  let device_identity = dx11_device_identity(&device);

  let _install = HOOK_INSTALL_LOCK
    .lock()
    .map_err(|_| "hook install lock poisoned".to_string())?;
  let original_present = if let Some(original) = ORIGINAL_PRESENTS
    .lock()
    .map_err(|_| "Present original registry poisoned".to_string())?
    .get(&present_slot)
    .copied()
  {
    original
  } else {
    let original: PresentFn = std::mem::transmute(
      min_hook_rs::create_hook(present_addr as *mut _, dxgi_present_hook as *mut _)
        .map_err(|_| "Failed to create Present hook".to_string())?
    );
    ORIGINAL_PRESENTS
      .lock()
      .map_err(|_| "Present original registry poisoned".to_string())?
      .insert(present_slot, original);
    original
  };

  info!("My swapchain pointer is {:?}", swapchain.as_raw());

  let original_resize: Option<ResizeBuffersFn> = {
    let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
    let slot = *vtable.add(13) as usize;
    let mut resize = ORIGINAL_RESIZES
      .lock()
      .map_err(|_| "Resize original registry poisoned".to_string())?
      .get(&slot)
      .copied();
    if resize.is_none() {
      let trampoline = hook_vtable_method(vtable, 13, dxgi_resize_buffers_hook as *mut c_void)
        .map_err(|_| "Failed to create ResizeBuffers hook".to_string())?;
      let original: ResizeBuffersFn = std::mem::transmute(trampoline);
      // Publish the immutable continuation before enabling the detour.
      ORIGINAL_RESIZES
        .lock()
        .map_err(|_| "Resize original registry poisoned".to_string())?
        .insert(slot, original);
      resize = Some(original);
    }
    if !ENABLED_RESIZE_SLOTS
      .lock()
      .map_err(|_| "Resize enabled registry poisoned".to_string())?
      .contains(&slot)
    {
      enable_vtable_method(vtable, 13).map_err(|error| format!("Failed to enable ResizeBuffers hook: {error}"))?;
      ENABLED_RESIZE_SLOTS
        .lock()
        .map_err(|_| "Resize enabled registry poisoned".to_string())?
        .insert(slot);
    }
    resize
  };

  // IDXGISwapChain3::ResizeBuffers1 is typed separately from ResizeBuffers.
  // Publish one continuation per implementation address before enabling the
  // shared detour; DX12 uses the same registry and installer lock.
  if let Some((vtable3, slot1)) = resize1_vtable {
    if !ORIGINAL_RESIZE1S
      .lock()
      .map_err(|_| "ResizeBuffers1 original registry poisoned".to_string())?
      .contains_key(&slot1)
    {
      let trampoline = hook_vtable_method(vtable3, RESIZE_BUFFERS1_SLOT, dxgi_resize_buffers1_hook as *mut c_void)
        .map_err(|_| "Failed to create ResizeBuffers1 hook".to_string())?;
      ORIGINAL_RESIZE1S
        .lock()
        .map_err(|_| "ResizeBuffers1 original registry poisoned".to_string())?
        .insert(slot1, std::mem::transmute(trampoline));
    }
    if !ENABLED_RESIZE1_SLOTS
      .lock()
      .map_err(|_| "ResizeBuffers1 enabled registry poisoned".to_string())?
      .contains(&slot1)
    {
      enable_vtable_method(vtable3, RESIZE_BUFFERS1_SLOT)
        .map_err(|error| format!("Failed to enable ResizeBuffers1 hook: {error}"))?;
      ENABLED_RESIZE1_SLOTS
        .lock()
        .map_err(|_| "ResizeBuffers1 enabled registry poisoned".to_string())?
        .insert(slot1);
    }
  }

  let release_vtable_key = (vtable as usize, release_slot);
  if !HOOKED_RELEASE_VTABLES
    .lock()
    .map_err(|_| "Release vtable registry poisoned".to_string())?
    .contains(&release_vtable_key)
  {
    if !ORIGINAL_RELEASES
      .lock()
      .map_err(|_| "Release original registry poisoned".to_string())?
      .contains_key(&release_slot)
    {
      let trampoline = hook_vtable_method(vtable, 2, dxgi_release_hook as *mut c_void)
        .map_err(|_| "Failed to create COM Release hook".to_string())?;
      ORIGINAL_RELEASES
        .lock()
        .map_err(|_| "Release original registry poisoned".to_string())?
        .insert(release_slot, std::mem::transmute(trampoline));
    }
    HOOKED_RELEASE_VTABLES
      .lock()
      .map_err(|_| "Release vtable registry poisoned".to_string())?
      .insert(release_vtable_key);
  }
  if !ENABLED_RELEASES
    .lock()
    .map_err(|_| "Release enabled registry poisoned".to_string())?
    .contains(&release_slot)
  {
    // Publish ORIGINAL_RELEASES and the vtable identity before enabling the
    // detour.  MinHook enables a function address globally, so a shared COM
    // implementation is enabled once even when several vtables use it.
    enable_vtable_method(vtable, 2).map_err(|error| format!("Failed to enable COM Release hook: {error}"))?;
    ENABLED_RELEASES
      .lock()
      .map_err(|_| "Release enabled registry poisoned")?
      .insert(release_slot);
  }

  if !HOOKED_PRESENT_SLOTS.lock().unwrap().contains(&present_slot) {
    min_hook_rs::enable_hook(present_addr as *mut _)
      .map_err(|error| format!("Failed to enable Present hook: {error:?}"))?;
    HOOKED_PRESENT_SLOTS.lock().unwrap().insert(present_slot);
  }

  // Present1 is optional and has an independent typed continuation map.
  if let Some((vtable1, address1)) = present1_vtable {
    super::late_capture::ensure_present1_hook(vtable1, address1)
      .map_err(|error| format!("Failed to install Present1 hook address={address1:#x} slot=22: {error}"))?;
  }

  // Publish the target only after every typed continuation and detour is
  // committed.  A failed Present1 candidate therefore cannot expose a target
  // that would render with an incomplete chain.
  register_swapchain(TargetMetadata {
    backend: super::targets::Backend::DX11,
    key: swapchain.as_raw() as usize,
    hwnd: hwnd.0 as usize,
    generation: 0,
    device_identity,
    release_vtable: vtable as usize,
    creation_ticket,
    present: original_present,
    resize: original_resize,
    gate: Arc::new(ResizeGate::new()),
    #[cfg(feature = "dx12")]
    dx12_queue: None
  });

  // HOOKED_SWAPCHAINS.lock().unwrap().push(DX11Swapchain {
  //   swapchain,
  //   device,
  //   context,
  //   original_present: Some(original_present)
  // });

  Ok(original_present)
}

pub(super) unsafe fn on_owned_swapchain_created(
  swapchain: IDXGISwapChain,
  creation_ticket: u64,
  factory_device: Option<IUnknown>
) -> Result<(), String> {
  if let Ok(device) = swapchain.GetDevice::<ID3D11Device>() {
    info!("[HOOK] DX11 swapchain created: {:?}", swapchain.as_raw());
    return install_dxgi_present_hook(swapchain, device, creation_ticket)
      .map(|_| ())
      .map_err(|error| error.to_string());
  }
  #[cfg(feature = "dx12")]
  {
    info!("[HOOK] DX12 swapchain created: {:?}", swapchain.as_raw());
    return crate::graphics::dx12::install_swapchain(swapchain, factory_device, creation_ticket)
      .map_err(|error| error.to_string());
  }
  #[cfg(not(feature = "dx12"))]
  Err("swapchain is neither supported DX11 nor enabled DX12".to_string())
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
  if ProbeScope::active() || crate::graphics::creation_scope_active() {
    return orig(this, device, desc, swapchain);
  }
  let handoff = CreationGuard::enter_with_device(swapchain.cast(), device);
  let hr = unsafe { orig(this, device, desc, swapchain) };
  unsafe { handoff.complete(hr) };
  unsafe { drain_creation_handoffs() };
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
    if ProbeScope::active() || crate::graphics::creation_scope_active() {
      return orig(
        this,
        _device,
        hwnd,
        desc,
        fullscreen_desc,
        restrict_to_output,
        swapchain
      );
    }
    let handoff = CreationGuard::enter_with_device(swapchain.cast(), _device);
    let hr = orig(
      this,
      _device,
      hwnd,
      desc,
      fullscreen_desc,
      restrict_to_output,
      swapchain
    );
    handoff.complete(hr);
    drain_creation_handoffs();
    hr
  }
}

#[cfg(test)]
#[path = "swapchain_hooks_tests.rs"]
mod tests;
