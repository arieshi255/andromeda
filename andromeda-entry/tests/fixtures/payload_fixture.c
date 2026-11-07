#include <stdint.h>
#include <windows.h>
#include "../../../andromeda-common/include/andromeda_startup.h"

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

#ifndef FIXTURE_LEGACY_ONLY
__declspec(dllexport) uint32_t WINAPI andromeda_startup_v1(
    const AnStartupRequest *request, uint32_t capacity,
    AnStartupAcknowledgement *ack, uint32_t ack_capacity) {
  InterlockedIncrement(&g_entry_call_count);
  if (!request || capacity < sizeof(*request) || request->struct_size > capacity ||
      request->struct_size < sizeof(*request) || request->major != 1 || request->minor != 0 ||
      !ack || ack_capacity < sizeof(*ack)) return AN_STARTUP_INVALID;
  *ack = (AnStartupAcknowledgement){sizeof(*ack), 1, 0, request->bootstrap_results, 3};
#ifdef FIXTURE_BAD_ACK
  ack->bootstrap_results ^= AN_STARTUP_PLAN_INSTALLED;
#endif
#ifdef FIXTURE_REJECT
  ack->payload_results = AN_STARTUP_STRINGS_COPIED;
  return AN_STARTUP_FAILED;
#else
  return AN_STARTUP_OK;
#endif
}
#endif

__declspec(dllexport) LONG WINAPI entry_call_count(void) {
  return InterlockedCompareExchange(&g_entry_call_count, 0, 0);
}
