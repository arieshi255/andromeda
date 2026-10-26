#include <stdbool.h>
#include <stddef.h>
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

static volatile LONG g_entry_call_count;

static void append_marker(const char *marker);

static bool environment_value(const wchar_t *name, wchar_t *value, DWORD capacity) {
  DWORD length = GetEnvironmentVariableW(name, value, capacity);
  return length != 0 && length < capacity;
}

static void append_marker(const char *marker) {
  wchar_t path[1024];
  HANDLE file;
  DWORD written;
  DWORD length = 0;
  while (marker[length] != '\0') {
    ++length;
  }
  if (!environment_value(L"ANDROMEDA_FIXTURE_PROOF", path, sizeof(path) / sizeof(path[0]))) {
    return;
  }
  file = CreateFileW(path, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS,
                    FILE_ATTRIBUTE_NORMAL, NULL);
  if (file == INVALID_HANDLE_VALUE) {
    return;
  }
  (void)WriteFile(file, marker, length, &written, NULL);
  (void)CloseHandle(file);
}

#if defined(PAYLOAD_REJECT) || defined(PAYLOAD_HOLD_INIT)
static void append_pid_marker(const char *prefix, const char *suffix) {
  char marker[128];
  char digits[16];
  DWORD pid = GetCurrentProcessId();
  DWORD digit_count = 0;
  DWORD index = 0;
  DWORD length = 0;
  while (prefix[length] != '\0') {
    marker[length] = prefix[length];
    ++length;
  }
  if (pid == 0) {
    digits[digit_count++] = '0';
  } else {
    while (pid != 0) {
      digits[digit_count++] = (char)('0' + pid % 10);
      pid /= 10;
    }
  }
  while (digit_count != 0) {
    marker[length++] = digits[--digit_count];
  }
  while (suffix[index] != '\0') {
    marker[length++] = suffix[index++];
  }
  marker[length] = '\0';
  append_marker(marker);
}
#endif

#if !defined(PAYLOAD_REJECT) && !defined(PAYLOAD_HOLD_INIT)
static void signal_ready(void) {
  wchar_t name[256];
  HANDLE event;
  if (!environment_value(L"ANDROMEDA_FIXTURE_READY_EVENT", name, sizeof(name) / sizeof(name[0]))) {
    return;
  }
  event = CreateEventW(NULL, TRUE, FALSE, name);
  if (event != NULL) {
    (void)SetEvent(event);
    (void)CloseHandle(event);
  }
}
#endif

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID reserved) {
  (void)instance;
  (void)reason;
  (void)reserved;
  return TRUE;
}

__declspec(dllexport) bool WINAPI inject_andromeda_entrypoint(StartupConfig config) {
  (void)config;
  InterlockedIncrement(&g_entry_call_count);
#ifdef PAYLOAD_REJECT
  append_pid_marker("payload-reject pid=", " count=1\n");
  return false;
#elif defined(PAYLOAD_HOLD_INIT)
  wchar_t event_name[256];
  HANDLE event;
  append_pid_marker("payload-hold pid=", " waiting=1\n");
  if (!environment_value(L"ANDROMEDA_FIXTURE_HOLD_EVENT", event_name, sizeof(event_name) / sizeof(event_name[0]))) {
    return false;
  }
  event = CreateEventW(NULL, TRUE, FALSE, event_name);
  if (event == NULL) {
    return false;
  }
  (void)WaitForSingleObject(event, INFINITE);
  (void)CloseHandle(event);
  return false;
#else
  append_marker("payload-entry count=1\n");
  signal_ready();
  append_marker("payload-ready-event=1\n");
  return true;
#endif
}

__declspec(dllexport) LONG WINAPI entry_call_count(void) {
  return InterlockedCompareExchange(&g_entry_call_count, 0, 0);
}
