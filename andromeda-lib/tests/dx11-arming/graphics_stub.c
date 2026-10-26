/* Minimal app-local DXGI/D3D11 fixture.  This is intentionally not a proxy:
 * each creator returns a distinct failure and does not manufacture COM
 * objects.  The controller uses the results to prove that MinHook forwarded
 * through the immutable original continuations. */
#include <windows.h>
#include <dxgi.h>
#include <d3d11.h>

__declspec(dllexport) volatile LONG stub_factory_calls;
__declspec(dllexport) volatile LONG stub_factory1_calls;
__declspec(dllexport) volatile LONG stub_factory2_calls;
__declspec(dllexport) volatile LONG stub_device_calls;
__declspec(dllexport) volatile LONG stub_device_swapchain_calls;

__declspec(dllexport) HRESULT WINAPI CreateDXGIFactory(REFIID riid, void **factory) {
  (void)riid;
  (void)factory;
  InterlockedIncrement(&stub_factory_calls);
  return HRESULT_FROM_WIN32(ERROR_NOT_SUPPORTED);
}

#ifndef OMIT_FACTORY1
__declspec(dllexport) HRESULT WINAPI CreateDXGIFactory1(REFIID riid, void **factory) {
  (void)riid;
  (void)factory;
  InterlockedIncrement(&stub_factory1_calls);
  return HRESULT_FROM_WIN32(ERROR_CALL_NOT_IMPLEMENTED);
}
#endif

#ifndef OMIT_FACTORY2
__declspec(dllexport) HRESULT WINAPI CreateDXGIFactory2(UINT flags, REFIID riid, void **factory) {
  (void)flags;
  (void)riid;
  (void)factory;
  InterlockedIncrement(&stub_factory2_calls);
  return HRESULT_FROM_WIN32(ERROR_NOT_SUPPORTED);
}
#endif

__declspec(dllexport) HRESULT WINAPI D3D11CreateDevice(
  IDXGIAdapter *adapter,
  D3D_DRIVER_TYPE driver_type,
  HMODULE software,
  UINT flags,
  const D3D_FEATURE_LEVEL *feature_levels,
  UINT feature_level_count,
  UINT sdk_version,
  ID3D11Device **device,
  D3D_FEATURE_LEVEL *feature_level,
  ID3D11DeviceContext **context
) {
  (void)adapter;
  (void)driver_type;
  (void)software;
  (void)flags;
  (void)feature_levels;
  (void)feature_level_count;
  (void)sdk_version;
  (void)device;
  (void)feature_level;
  (void)context;
  InterlockedIncrement(&stub_device_calls);
  return HRESULT_FROM_WIN32(ERROR_NOT_SUPPORTED);
}

__declspec(dllexport) HRESULT WINAPI D3D11CreateDeviceAndSwapChain(
  IDXGIAdapter *adapter,
  D3D_DRIVER_TYPE driver_type,
  HMODULE software,
  UINT flags,
  const D3D_FEATURE_LEVEL *feature_levels,
  UINT feature_level_count,
  UINT sdk_version,
  const DXGI_SWAP_CHAIN_DESC *swap_chain_desc,
  IDXGISwapChain **swap_chain,
  ID3D11Device **device,
  D3D_FEATURE_LEVEL *feature_level,
  ID3D11DeviceContext **context
) {
  (void)adapter;
  (void)driver_type;
  (void)software;
  (void)flags;
  (void)feature_levels;
  (void)feature_level_count;
  (void)sdk_version;
  (void)swap_chain_desc;
  (void)swap_chain;
  (void)device;
  (void)feature_level;
  (void)context;
  InterlockedIncrement(&stub_device_swapchain_calls);
  return HRESULT_FROM_WIN32(ERROR_CALL_NOT_IMPLEMENTED);
}
