#include <windows.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>

typedef struct StartupStr {
  const uint8_t *ptr;
  size_t len;
} StartupStr;

typedef struct StartupConfig {
  StartupStr process_name;
  StartupStr version;
} StartupConfig;

typedef uint8_t(WINAPI *InjectFn)(StartupConfig config);
typedef HRESULT(WINAPI *FactoryFn)(const GUID *riid, void **factory);
typedef HRESULT(WINAPI *Factory2Fn)(UINT flags, const GUID *riid, void **factory);
typedef HRESULT(WINAPI *DeviceFn)(void *adapter, int driver_type, HMODULE software, UINT flags,
                                  const int *levels, UINT level_count, UINT sdk, void **device,
                                  int *level, void **context);
typedef HRESULT(WINAPI *DeviceSwapChainFn)(void *adapter, int driver_type, HMODULE software, UINT flags,
                                           const int *levels, UINT level_count, UINT sdk, const void *desc,
                                           void **swap_chain, void **device, int *level, void **context);

static FactoryFn as_factory(FARPROC address) {
  FactoryFn function = NULL;
  memcpy(&function, &address, sizeof(function));
  return function;
}

static Factory2Fn as_factory2(FARPROC address) {
  Factory2Fn function = NULL;
  memcpy(&function, &address, sizeof(function));
  return function;
}

static DeviceFn as_device(FARPROC address) {
  DeviceFn function = NULL;
  memcpy(&function, &address, sizeof(function));
  return function;
}

static DeviceSwapChainFn as_device_swap_chain(FARPROC address) {
  DeviceSwapChainFn function = NULL;
  memcpy(&function, &address, sizeof(function));
  return function;
}

static InjectFn as_inject(FARPROC address) {
  InjectFn function = NULL;
  memcpy(&function, &address, sizeof(function));
  return function;
}

static int call_creator(HMODULE module, const char *name) {
  FARPROC address = GetProcAddress(module, name);
  if (!address) {
    if (strcmp(name, "CreateDXGIFactory2") == 0) {
      printf("creator %s absent=1 optional=1\n", name);
      return 0;
    }
    fprintf(stderr, "missing creator %s\n", name);
    return 1;
  }
  HRESULT hr;
  if (strcmp(name, "CreateDXGIFactory2") == 0) {
    hr = as_factory2(address)(0, NULL, NULL);
  } else if (strncmp(name, "CreateDXGIFactory", 18) == 0) {
    hr = as_factory(address)(NULL, NULL);
  } else if (strcmp(name, "D3D11CreateDeviceAndSwapChain") == 0) {
    hr = as_device_swap_chain(address)(NULL, 0, NULL, 0, NULL, 0, 7, NULL, NULL, NULL, NULL, NULL);
  } else {
    hr = as_device(address)(NULL, 0, NULL, 0, NULL, 0, 7, NULL, NULL, NULL);
  }
  printf("creator %s hr=0x%08lx null_out=1\n", name, (unsigned long)hr);
  return 0;
}

int main(void) {
  HMODULE payload = LoadLibraryW(L"andromeda.dll");
  if (!payload) {
    fprintf(stderr, "LoadLibraryW(andromeda.dll) failed: %lu\n", GetLastError());
    return 2;
  }
  InjectFn inject = as_inject(GetProcAddress(payload, "inject_andromeda_entrypoint"));
  if (!inject) {
    fprintf(stderr, "payload entry export missing\n");
    return 3;
  }
  static const uint8_t process[] = "dx11-arming-fixture.exe";
  static const uint8_t version[] = "fixture";
  StartupConfig config = {{process, sizeof(process) - 1}, {version, sizeof(version) - 1}};
  uint8_t accepted = inject(config);
  printf("payload accepted=%u\n", (unsigned)accepted);
  if (!accepted) {
    if (getenv("SECOND_CALL")) {
      uint8_t second = inject(config);
      printf("payload second-accepted=%u\n", (unsigned)second);
    }
    return 4;
  }
  HMODULE dxgi = LoadLibraryW(L"dxgi.dll");
  HMODULE d3d11 = LoadLibraryW(L"d3d11.dll");
  if (!dxgi || !d3d11) {
    fprintf(stderr, "stub graphics modules did not load\n");
    return 6;
  }
  if (call_creator(dxgi, "CreateDXGIFactory") ||
      call_creator(dxgi, "CreateDXGIFactory1") ||
      call_creator(dxgi, "CreateDXGIFactory2") ||
      call_creator(d3d11, "D3D11CreateDevice") ||
      call_creator(d3d11, "D3D11CreateDeviceAndSwapChain")) {
    return 5;
  }
  return 0;
}
