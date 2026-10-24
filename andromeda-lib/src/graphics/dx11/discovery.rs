//! DX11 export discovery and one-shot hook installation.

use super::factory_hooks::{
  DX11_HOOKS, d3d11_create_device_and_swapchain_hook, d3d11_create_device_hook, dxgi_create_factory_hook,
  dxgi_create_factory1_hook, dxgi_create_factory2_hook
};
use crate::util::get_module_symbol_address;
use andromeda_common::exports::{D3D11CreateDeviceAndSwapChainFn, D3D11CreateDeviceFn};
use log::info;
use std::{error::Error, ffi::c_void};

pub(crate) unsafe fn try_install_dx11_hooks() -> Result<(), Box<dyn Error>> {
  if DX11_HOOKS.dxgi_create_factory.get().is_none() {
    let dxgi_create_factory_address = get_module_symbol_address("dxgi.dll", "CreateDXGIFactory");
    if let Some(address) = dxgi_create_factory_address {
      info!("CreateDXGIFactory");
      let (trampoline, target) =
        min_hook_rs::create_hook_api_ex("dxgi.dll", "CreateDXGIFactory", dxgi_create_factory_hook as *mut c_void)
          .map_err(|e| "Failed to hook CreateDXGIFactory!")?;

      DX11_HOOKS
        .dxgi_create_factory
        .get_or_init(|| std::mem::transmute(trampoline));
      min_hook_rs::enable_hook(target)?;
    }
  }

  if DX11_HOOKS.dxgi_create_factory1.get().is_none() {
    let dxgi_create_factory1_address = get_module_symbol_address("dxgi.dll", "CreateDXGIFactory1");
    if let Some(address) = dxgi_create_factory1_address {
      info!("CreateDXGIFactory1");
      let (trampoline, target) = min_hook_rs::create_hook_api_ex(
        "dxgi.dll",
        "CreateDXGIFactory1",
        dxgi_create_factory1_hook as *mut c_void
      )
      .map_err(|e| "Failed to hook CreateDXGIFactory1!")?;

      DX11_HOOKS
        .dxgi_create_factory1
        .get_or_init(|| std::mem::transmute(trampoline));
      min_hook_rs::enable_hook(target)?;
    }
  }

  if DX11_HOOKS.dxgi_create_factory2.get().is_none() {
    let dxgi_create_factory2_address = get_module_symbol_address("dxgi.dll", "CreateDXGIFactory2");
    if let Some(address) = dxgi_create_factory2_address {
      info!("CreateDXGIFactory2");
      let (trampoline, target) = min_hook_rs::create_hook_api_ex(
        "dxgi.dll",
        "CreateDXGIFactory2",
        dxgi_create_factory2_hook as *mut c_void
      )
      .map_err(|e| "Failed to hook CreateDXGIFactory2!")?;

      DX11_HOOKS
        .dxgi_create_factory2
        .get_or_init(|| std::mem::transmute(trampoline));
      min_hook_rs::enable_hook(target)?;
    }
  }

  if DX11_HOOKS.d3d11_create_device.get().is_none() {
    let d3d11_create_device_address = get_module_symbol_address("d3d11.dll", "D3D11CreateDevice");
    if let Some(address) = d3d11_create_device_address {
      info!("Hooked D3D11CreateDevice");
      unsafe {
        let target: D3D11CreateDeviceFn = std::mem::transmute(address);
        let (trampoline, target) =
          min_hook_rs::create_hook_api_ex("d3d11.dll", "D3D11CreateDevice", d3d11_create_device_hook as *mut _)
            .map_err(|e| "Failed to hook D3D11CreateDevice!")?;

        DX11_HOOKS
          .d3d11_create_device
          .get_or_init(|| std::mem::transmute(trampoline));
        min_hook_rs::enable_hook(target)?;
      }
    }
  }

  if DX11_HOOKS.d3d11_create_device_and_sc.get().is_none() {
    let d3d11_create_device_and_sc_address = get_module_symbol_address("d3d11.dll", "D3D11CreateDeviceAndSwapChain");
    if let Some(address) = d3d11_create_device_and_sc_address {
      info!("Hooked D3D11CreateDeviceAndSwapChain");
      unsafe {
        let target: D3D11CreateDeviceAndSwapChainFn = std::mem::transmute(address);
        let (trampoline, target) = min_hook_rs::create_hook_api(
          "d3d11.dll",
          "D3D11CreateDeviceAndSwapChain",
          d3d11_create_device_and_swapchain_hook as *mut c_void
        )
        .map_err(|e| "Failed to hook D3D11CreateDeviceAndSwapChain!")?;

        DX11_HOOKS
          .d3d11_create_device_and_sc
          .get_or_init(|| std::mem::transmute(trampoline));
        min_hook_rs::enable_hook(target)?;
      }
    }
  }

  Ok(())
}
