//! DXGI factory and D3D11 device hook installation/forwarding.

use log::{error, info};
use std::{
  ffi::c_void,
  sync::{Mutex, OnceLock}
};
use windows::{
  Win32::{
    Foundation::{HMODULE, HWND},
    Graphics::{
      Direct3D::{D3D_DRIVER_TYPE, D3D_FEATURE_LEVEL},
      Direct3D11::{D3D11_CREATE_DEVICE_FLAG, ID3D11Device, ID3D11DeviceContext},
      Dxgi::{
        DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FULLSCREEN_DESC, IDXGIAdapter, IDXGIFactory,
        IDXGIFactory1, IDXGIFactory2, IDXGIOutput, IDXGISwapChain, IDXGISwapChain1
      }
    }
  },
  core::{GUID, HRESULT}
};
use windows_core::{IUnknown, Interface};

use super::{
  continuations::*,
  creation_handoff::{CreationGuard, drain_creation_handoffs},
  late_capture::ProbeScope,
  swapchain_hooks
};
use crate::{
  exports::{CreateSwapChainFn, CreateSwapChainForHwndFn, DXGICreateFactory2Fn, DXGICreateFactoryFn},
  hooks::{enable_vtable_method, hook_vtable_method}
};
use andromeda_common::exports::{D3D11CreateDeviceAndSwapChainFn, D3D11CreateDeviceFn};

pub struct DX11Hooks {
  pub d3d11_create_device: OnceLock<D3D11CreateDeviceFn>,
  pub d3d11_create_device_and_sc: OnceLock<D3D11CreateDeviceAndSwapChainFn>,
  pub dxgi_create_factory: OnceLock<DXGICreateFactoryFn>,
  pub dxgi_create_factory1: OnceLock<DXGICreateFactoryFn>,
  pub dxgi_create_factory2: OnceLock<DXGICreateFactory2Fn>
}

impl DX11Hooks {
  pub const fn new() -> Self {
    Self {
      d3d11_create_device: OnceLock::new(),
      d3d11_create_device_and_sc: OnceLock::new(),
      dxgi_create_factory: OnceLock::new(),
      dxgi_create_factory1: OnceLock::new(),
      dxgi_create_factory2: OnceLock::new()
    }
  }
}

pub(crate) static DX11_HOOKS: DX11Hooks = DX11Hooks::new();

pub(crate) unsafe extern "system" fn d3d11_create_device_hook(
  p_adapter: *mut IDXGIAdapter,
  driver_type: D3D_DRIVER_TYPE,
  software: HMODULE,
  flags: D3D11_CREATE_DEVICE_FLAG,
  p_feature_levels: *const D3D_FEATURE_LEVEL,
  feature_levels: u32,
  sdk_version: u32,
  pp_device: *mut *mut ID3D11Device,
  p_feature_level: *mut D3D_FEATURE_LEVEL,
  pp_immediate_context: *mut *mut ID3D11DeviceContext
) -> HRESULT {
  info!("[HOOK] Hooked D3D11CreateDevice called");

  // if G_IN_DXGI_RUNTIME.get() {
  // Forward to original
  let orig = DX11_HOOKS
    .d3d11_create_device
    .get()
    .expect("orig D3D11CreateDevice missing");
  return orig(
    p_adapter,
    driver_type,
    software,
    flags,
    p_feature_levels,
    feature_levels,
    sdk_version,
    pp_device,
    p_feature_level,
    pp_immediate_context
  );
  // }

  // hooked_d3d11_create_device_and_swapchain(
  //   p_adapter,
  //   driver_type,
  //   software,
  //   flags,
  //   p_feature_levels,
  //   feature_levels,
  //   sdk_version,
  //   std::ptr::null(),
  //   OnceLock::new(),
  //   pp_device,
  //   p_feature_level,
  //   pp_immediate_context
  // )
}

pub(crate) unsafe extern "system" fn d3d11_create_device_and_swapchain_hook(
  p_adapter: *mut IDXGIAdapter,
  driver_type: D3D_DRIVER_TYPE,
  software: HMODULE,
  flags: D3D11_CREATE_DEVICE_FLAG,
  p_feature_levels: *const D3D_FEATURE_LEVEL,
  feature_levels: u32,
  sdk_version: u32,
  p_swap_chain_desc: *const DXGI_SWAP_CHAIN_DESC,
  pp_swap_chain: *mut *mut IDXGISwapChain,
  pp_device: *mut *mut ID3D11Device,
  p_feature_level: *mut D3D_FEATURE_LEVEL,
  pp_immediate_context: *mut *mut ID3D11DeviceContext
) -> HRESULT {
  let orig = DX11_HOOKS
    .d3d11_create_device_and_sc
    .get()
    .expect("orig D3D11CreateDeviceAndSwapChain missing");
  if ProbeScope::active() || crate::graphics::creation_scope_active() {
    return orig(
      p_adapter,
      driver_type,
      software,
      flags,
      p_feature_levels,
      feature_levels,
      sdk_version,
      p_swap_chain_desc,
      pp_swap_chain,
      pp_device,
      p_feature_level,
      pp_immediate_context
    );
  }
  let handoff = CreationGuard::enter_with_device(pp_swap_chain.cast(), std::ptr::null_mut());
  let hr = orig(
    p_adapter,
    driver_type,
    software,
    flags,
    p_feature_levels,
    feature_levels,
    sdk_version,
    p_swap_chain_desc,
    pp_swap_chain,
    pp_device,
    p_feature_level,
    pp_immediate_context
  );
  unsafe { handoff.complete(hr) };
  unsafe { drain_creation_handoffs() };
  hr
}
/// Called once when you intercept CreateDXGIFactory[1/2]
unsafe fn install_dxgi_factory_hooks(factory_ptr: *mut IDXGIFactory) -> Result<(), String> {
  let _install = HOOK_INSTALL_LOCK.lock().map_err(|_| "hook install lock poisoned")?;

  let factory_ptr = factory_ptr as *mut c_void;
  let factory = IDXGIFactory::from_raw_borrowed(&factory_ptr).ok_or("Failed to borrow DXGIFactory")?;
  let vtable = *(factory_ptr as *mut *mut *mut c_void);
  info!("Factory vtable: {:?}", *vtable);

  // Always hook IDXGIFactory::CreateSwapChain (index 10).  The original is
  // keyed by this vtable, published before the disabled hook is enabled.
  let factory_key = vtable as usize;
  let factory_create_address = *vtable.add(10) as usize;
  if !ORIGINAL_CREATE_SWAPCHAINS
    .lock()
    .map_err(|_| "factory original registry poisoned")?
    .contains_key(&factory_key)
  {
    let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
      .lock()
      .map_err(|_| "factory original address registry poisoned")?
      .get(&factory_create_address)
      .copied()
    {
      original
    } else {
      let trampoline = hook_vtable_method(vtable, 10, swapchain_hooks::create_swapchain_hook as *mut c_void)?;
      let original: CreateSwapChainFn = std::mem::transmute(trampoline);
      ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .insert(factory_create_address, original);
      original
    };
    ORIGINAL_CREATE_SWAPCHAINS
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .insert(factory_key, original);
    info!("created createswapchain hook");
  }
  if !ENABLED_FACTORY_SLOTS
    .lock()
    .map_err(|_| "factory enabled registry poisoned")?
    .contains(&factory_create_address)
  {
    enable_vtable_method(vtable, 10)?;
    ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .insert(factory_create_address);
    info!("enabled createswapchain hook");
  }

  // Try casting to newer factories and hook more if available
  if let Ok(_factory1) = factory.cast::<IDXGIFactory1>() {
    info!("Factory supports IDXGIFactory1");
    // Nothing new to hook here, but confirms runtime version
  }

  if let Ok(factory2) = factory.cast::<IDXGIFactory2>() {
    let vtable = *(factory2.as_raw() as *mut *mut *mut c_void);
    info!("Factory supports IDXGIFactory2");

    // IDXGIFactory2 has its own inherited CreateSwapChain slot.  It may use a
    // different implementation address from IDXGIFactory, so keep an
    // immutable continuation per returned interface vtable as well.
    let factory2_key = vtable as usize;
    let factory2_create_address = *vtable.add(10) as usize;
    if !ORIGINAL_CREATE_SWAPCHAINS
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .contains_key(&factory2_key)
    {
      let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .get(&factory2_create_address)
        .copied()
      {
        original
      } else {
        let trampoline = hook_vtable_method(vtable, 10, swapchain_hooks::create_swapchain_hook as *mut c_void)?;
        let original: CreateSwapChainFn = std::mem::transmute(trampoline);
        ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
          .lock()
          .map_err(|_| "factory original address registry poisoned")?
          .insert(factory2_create_address, original);
        original
      };
      ORIGINAL_CREATE_SWAPCHAINS
        .lock()
        .map_err(|_| "factory original registry poisoned")?
        .insert(factory2_key, original);
    }
    if !ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .contains(&factory2_create_address)
    {
      enable_vtable_method(vtable, 10)?;
      ENABLED_FACTORY_SLOTS
        .lock()
        .map_err(|_| "factory enabled registry poisoned")?
        .insert(factory2_create_address);
    }

    // IDXGIFactory2::CreateSwapChainForHwnd (index 15)
    let factory2_hwnd_address = *vtable.add(15) as usize;
    if !ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .contains_key(&factory2_key)
    {
      let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .get(&factory2_hwnd_address)
        .copied()
      {
        original
      } else {
        let trampoline = hook_vtable_method(
          vtable,
          15,
          swapchain_hooks::create_swapchain_for_hwnd_hook as *mut c_void
        )?;
        let original: CreateSwapChainForHwndFn = std::mem::transmute(trampoline);
        ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
          .lock()
          .map_err(|_| "factory original address registry poisoned")?
          .insert(factory2_hwnd_address, original);
        original
      };
      ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
        .lock()
        .map_err(|_| "factory original registry poisoned")?
        .insert(factory2_key, original);
    }
    if !ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .contains(&factory2_hwnd_address)
    {
      enable_vtable_method(vtable, 15)?;
      ENABLED_FACTORY_SLOTS
        .lock()
        .map_err(|_| "factory enabled registry poisoned")?
        .insert(factory2_hwnd_address);
    }

    // // IDXGIFactory2::CreateSwapChainForCoreWindow (index 16)
    // hook_vtable_method(
    //   vtable,
    //   16,
    //   create_swapchain_for_corewindow_detour as *mut c_void
    // )?;

    // // IDXGIFactory2::CreateSwapChainForComposition (index 24)
    // hook_method(
    //   vtable,
    //   24,
    //   create_swapchain_for_composition_detour as *mut c_void
    // )?;
  }

  Ok(())
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory_hook(
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory called");

  let orig = DX11_HOOKS
    .dxgi_create_factory
    .get()
    .expect("orig CreateFactory not found");
  let hr = unsafe { orig(riid, pp_factory) };

  if !ProbeScope::active() && !crate::graphics::creation_scope_active() && hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory1_hook(
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory1 called");

  let orig = DX11_HOOKS
    .dxgi_create_factory1
    .get()
    .expect("orig CreateFactory1 not found");
  let hr = unsafe { orig(riid, pp_factory) };

  if !ProbeScope::active() && !crate::graphics::creation_scope_active() && hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory2_hook(
  flags: u32,
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory2 called");

  let orig = DX11_HOOKS
    .dxgi_create_factory2
    .get()
    .expect("orig CreateFactory2 not found");
  let hr = unsafe { orig(flags, riid, pp_factory) };

  if !ProbeScope::active() && !crate::graphics::creation_scope_active() && hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}
