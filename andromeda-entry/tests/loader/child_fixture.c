#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>

#include "andromeda_entry.h"

typedef uint32_t(WINAPI *QueryStatusFn)(AndromedaStatus *status);
typedef LONG(WINAPI *CounterFn)(void);

void fixture_entry(void);

static wchar_t g_proof_path[1024];
static wchar_t g_image_path[1024];

static QueryStatusFn query_export(HMODULE module) {
  union {
    FARPROC raw;
    QueryStatusFn typed;
  } value;
  value.raw = GetProcAddress(module, "AndromedaQueryStatus");
  return value.typed;
}

static CounterFn counter_export(HMODULE module) {
  union {
    FARPROC raw;
    CounterFn typed;
  } value;
  value.raw = GetProcAddress(module, "entry_call_count");
  return value.typed;
}

static void append_marker(const char *marker) {
  HANDLE file;
  DWORD written;
  DWORD length = 0;
  while (marker[length] != '\0') {
    ++length;
  }
  if (g_proof_path[0] == L'\0') {
    return;
  }
  file = CreateFileW(g_proof_path, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS,
                     FILE_ATTRIBUTE_NORMAL, NULL);
  if (file == INVALID_HANDLE_VALUE) {
    return;
  }
  (void)WriteFile(file, marker, length, &written, NULL);
  (void)CloseHandle(file);
}

static void fail_marker(const char *marker) {
  append_marker(marker);
  ExitProcess(31);
}

static bool environment_value(const wchar_t *name, wchar_t *value, DWORD capacity) {
  DWORD length = GetEnvironmentVariableW(name, value, capacity);
  return length != 0 && length < capacity;
}

static uint16_t read_u16(const uint8_t *bytes) {
  return (uint16_t)bytes[0] | ((uint16_t)bytes[1] << 8);
}

static uint32_t read_u32(const uint8_t *bytes) {
  return (uint32_t)bytes[0] | ((uint32_t)bytes[1] << 8) | ((uint32_t)bytes[2] << 16) | ((uint32_t)bytes[3] << 24);
}

static bool verify_entry_bytes_and_protection(void) {
  HMODULE image = GetModuleHandleW(NULL);
  HANDLE file;
  DWORD size;
  DWORD read;
  uint8_t *disk;
  uint32_t nt_offset;
  uint16_t sections;
  uint16_t optional_size;
  uint32_t entry_rva;
  uint32_t raw_offset = 0;
  uint32_t raw_entry = 0;
  bool found = false;
  MEMORY_BASIC_INFORMATION information;
  uint8_t *mapped;
  uint16_t index;

  if (image == NULL || GetModuleFileNameW(NULL, g_image_path, sizeof(g_image_path) / sizeof(g_image_path[0])) == 0) {
    return false;
  }
  file = CreateFileW(g_image_path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL,
                     OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
  if (file == INVALID_HANDLE_VALUE) {
    return false;
  }
  size = GetFileSize(file, NULL);
  if (size == INVALID_FILE_SIZE || size < 0x40) {
    (void)CloseHandle(file);
    return false;
  }
  disk = (uint8_t *)HeapAlloc(GetProcessHeap(), 0, size);
  if (disk == NULL || !ReadFile(file, disk, size, &read, NULL) || read != size) {
    if (disk != NULL) {
      (void)HeapFree(GetProcessHeap(), 0, disk);
    }
    (void)CloseHandle(file);
    return false;
  }
  (void)CloseHandle(file);
  if (read_u16(disk) != 0x5a4d) {
    (void)HeapFree(GetProcessHeap(), 0, disk);
    return false;
  }
  nt_offset = read_u32(disk + 0x3c);
  if (nt_offset + 24 > size || read_u32(disk + nt_offset) != 0x00004550) {
    (void)HeapFree(GetProcessHeap(), 0, disk);
    return false;
  }
  sections = read_u16(disk + nt_offset + 6);
  optional_size = read_u16(disk + nt_offset + 20);
  if (sections == 0 || nt_offset + 24 + optional_size > size) {
    (void)HeapFree(GetProcessHeap(), 0, disk);
    return false;
  }
  entry_rva = read_u32(disk + nt_offset + 24 + 16);
  for (index = 0; index < sections; ++index) {
    uint32_t section = nt_offset + 24 + optional_size + (uint32_t)index * 40;
    uint32_t virtual_size;
    uint32_t virtual_address;
    uint32_t raw_size;
    uint32_t section_raw;
    uint32_t span;
    if (section + 40 > size) {
      break;
    }
    virtual_size = read_u32(disk + section + 8);
    virtual_address = read_u32(disk + section + 12);
    raw_size = read_u32(disk + section + 16);
    section_raw = read_u32(disk + section + 20);
    span = virtual_size > raw_size ? virtual_size : raw_size;
    if (entry_rva >= virtual_address && entry_rva + 14 <= virtual_address + span) {
      raw_offset = section_raw;
      raw_entry = section_raw + entry_rva - virtual_address;
      found = true;
      break;
    }
  }
  if (!found || raw_entry + 14 > size || (uintptr_t)&fixture_entry != (uintptr_t)image + entry_rva) {
    (void)HeapFree(GetProcessHeap(), 0, disk);
    return false;
  }
  (void)raw_offset;
  mapped = (uint8_t *)image + entry_rva;
  if (VirtualQuery(mapped, &information, sizeof(information)) == 0 || information.Protect != PAGE_EXECUTE_READ) {
    (void)HeapFree(GetProcessHeap(), 0, disk);
    return false;
  }
  for (index = 0; index < 14; ++index) {
    if (mapped[index] != disk[raw_entry + index]) {
      (void)HeapFree(GetProcessHeap(), 0, disk);
      return false;
    }
  }
  (void)HeapFree(GetProcessHeap(), 0, disk);
  return true;
}

void fixture_entry(void) {
  HMODULE entry;
  HMODULE payload;
  QueryStatusFn query;
  CounterFn counter;
  AndromedaStatus status;
  wchar_t payload_name[] = L"andromeda.dll";

  /* This is deliberately the first observable target-entry operation: a Ready
     snapshot proves that the loader released the entry only after bootstrap. */
  entry = GetModuleHandleW(L"andromeda_entry.dll");
  if (entry == NULL) {
    fail_marker("child-entry failed: bootstrap module missing\n");
  }
  query = query_export(entry);
  if (query == NULL) {
    fail_marker("child-entry failed: bootstrap query export missing\n");
  }
  status.struct_size = ANDROMEDA_STATUS_SIZE;
  status.abi_version = ANDROMEDA_ABI_VERSION;
  status.state = 0;
  status.error_code = 0;
  if (query(&status) != ANDROMEDA_RESULT_OK || status.state != ANDROMEDA_STATE_READY ||
      status.error_code != ANDROMEDA_ERROR_NONE) {
    fail_marker("child-entry failed: unexpected bootstrap status\n");
  }
  if (!environment_value(L"ANDROMEDA_FIXTURE_PROOF", g_proof_path, sizeof(g_proof_path) / sizeof(g_proof_path[0]))) {
    ExitProcess(31);
  }
  payload = GetModuleHandleW(payload_name);
  counter = payload == NULL ? NULL : counter_export(payload);
  if (counter == NULL) {
    fail_marker("child-entry failed: payload-count=0 (payload absent)\n");
  }
  if (counter() != 1) {
    fail_marker("child-entry failed: payload-count=0\n");
  }
  if (!verify_entry_bytes_and_protection()) {
    fail_marker("child-entry failed: entry bytes/protection were not restored\n");
  }
  append_marker("child-entry ready=2 error=0 payload-count=1 entry-rx=1 bytes-restored=1\n");
#ifdef FIXTURE_LIFECYCLE_DELAY_MS
  Sleep(FIXTURE_LIFECYCLE_DELAY_MS);
  append_marker("child-completed exit=23\n");
#endif
  ExitProcess(23);
}
