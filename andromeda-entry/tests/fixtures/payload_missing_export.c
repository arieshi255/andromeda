#include <windows.h>

static volatile LONG g_entry_call_count;

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
  (void)instance;
  (void)reason;
  (void)reserved;
  return TRUE;
}

/* This deliberately omits inject_andromeda_entrypoint. */
__declspec(dllexport) LONG WINAPI entry_call_count(void) {
  return InterlockedCompareExchange(&g_entry_call_count, 0, 0);
}
