#include <stdint.h>
#include <windows.h>

typedef struct {
  uint32_t struct_size;
  uint32_t abi_version;
  uint32_t state;
  uint32_t error_code;
} AndromedaStatus;

#ifndef MISSING_QUERY
static void ready_status(AndromedaStatus *status) {
  status->struct_size = 16;
  status->abi_version = 1;
  status->state = 2;
  status->error_code = 0;
}
#endif

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
  (void)instance;
  (void)reason;
  (void)reserved;
  return TRUE;
}

#ifndef MISSING_INITIALIZE
__declspec(dllexport) uint32_t WINAPI AndromedaInitialize(void *reserved) {
  return reserved == NULL ? 0 : 1;
}
#endif

#ifndef MISSING_QUERY
__declspec(dllexport) uint32_t WINAPI AndromedaQueryStatus(AndromedaStatus *status) {
  if (status == NULL || status->struct_size != 16 || status->abi_version != 1) {
    return 1;
  }
  ready_status(status);
  return 0;
}
#endif
