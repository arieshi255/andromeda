#include <stdint.h>
#include <windows.h>

typedef struct {
  const uint8_t *ptr;
  size_t len;
} StartupStr;

typedef struct {
  StartupStr process_name;
  StartupStr version;
} StartupConfig;

static volatile LONG g_load_saw_ready;
static volatile LONG g_entry_call_count;

static void record_bootstrap_ready(void) {
  WCHAR event_name[256];
  DWORD length = GetEnvironmentVariableW(
    L"ANDROMEDA_TEST_BOOTSTRAP_READY_EVENT",
    event_name,
    sizeof(event_name) / sizeof(event_name[0])
  );
  if (length == 0 || length >= sizeof(event_name) / sizeof(event_name[0])) {
    return;
  }

  HANDLE event = OpenEventW(SYNCHRONIZE, FALSE, event_name);
  if (event == NULL) {
    return;
  }
  if (WaitForSingleObject(event, 0) == WAIT_OBJECT_0) {
    InterlockedExchange(&g_load_saw_ready, 1);
  }
  CloseHandle(event);
}

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
  (void)instance;
  (void)reserved;
  if (reason == DLL_PROCESS_ATTACH) {
    record_bootstrap_ready();
  }
  return TRUE;
}

__declspec(dllexport) BOOL WINAPI inject_andromeda_entrypoint(StartupConfig config) {
  (void)config;
  InterlockedIncrement(&g_entry_call_count);
#ifdef FIXTURE_REJECT
  return FALSE;
#else
  return TRUE;
#endif
}

__declspec(dllexport) LONG WINAPI load_saw_ready(void) {
  return InterlockedCompareExchange(&g_load_saw_ready, 0, 0);
}

__declspec(dllexport) LONG WINAPI entry_call_count(void) {
  return InterlockedCompareExchange(&g_entry_call_count, 0, 0);
}
