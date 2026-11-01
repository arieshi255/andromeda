use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dxgi::{
  DXGI_PRESENT_PARAMETERS, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FULLSCREEN_DESC, IDXGIAdapter,
  IDXGIFactory, IDXGIFactory2, IDXGIOutput
};
use windows::core::{GUID, HRESULT};
use windows_core::IUnknown;

pub(crate) type PresentFn =
  unsafe extern "system" fn(*mut windows::Win32::Graphics::Dxgi::IDXGISwapChain, u32, u32) -> HRESULT;
pub(crate) type Present1Fn = unsafe extern "system" fn(
  *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain1,
  u32,
  u32,
  *const DXGI_PRESENT_PARAMETERS
) -> HRESULT;
pub(crate) type ResizeBuffersFn =
  unsafe extern "system" fn(*mut windows::Win32::Graphics::Dxgi::IDXGISwapChain, u32, u32, u32, u32, u32) -> HRESULT;
pub(crate) type ResizeBuffers1Fn = unsafe extern "system" fn(
  *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain3,
  u32,
  u32,
  u32,
  u32,
  u32,
  *const u32,
  *const *mut c_void
) -> HRESULT;
pub(crate) type CreateSwapChainFn = unsafe extern "system" fn(
  *mut IDXGIFactory,
  *mut IUnknown,
  *const DXGI_SWAP_CHAIN_DESC,
  *mut *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain
) -> HRESULT;
pub(crate) type CreateSwapChainForHwndFn = unsafe extern "system" fn(
  *mut IDXGIFactory2,
  *mut IUnknown,
  HWND,
  *const DXGI_SWAP_CHAIN_DESC1,
  *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
  *mut IDXGIOutput,
  *mut *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain1
) -> HRESULT;
pub(crate) type DXGICreateFactoryFn = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;
pub(crate) type DXGICreateFactory2Fn = unsafe extern "system" fn(u32, *const GUID, *mut *mut c_void) -> HRESULT;
