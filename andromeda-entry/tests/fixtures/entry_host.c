#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "andromeda_entry.h"

typedef uint32_t(WINAPI *InitializeFn)(void *reserved);
typedef uint32_t(WINAPI *QueryStatusFn)(AndromedaStatus *status);
typedef LONG(WINAPI *CounterFn)(void);

static void fail(const char *message) {
  fprintf(stderr, "entry fixture host: %s\n", message);
  exit(1);
}

static wchar_t *utf8_to_wide(const char *value) {
  int length;
  wchar_t *result;

  if (value == NULL) {
    fail("missing path");
  }
  length = MultiByteToWideChar(CP_UTF8, 0, value, -1, NULL, 0);
  if (length <= 0) {
    fail("invalid UTF-8 path");
  }
  result = (wchar_t *)calloc((size_t)length, sizeof(*result));
  if (result == NULL || MultiByteToWideChar(CP_UTF8, 0, value, -1, result, length) <= 0) {
    free(result);
    fail("could not convert path");
  }
  return result;
}

static HMODULE load_entry(const wchar_t *path, InitializeFn *initialize, QueryStatusFn *query) {
  HMODULE module = LoadLibraryW(path);
  if (module == NULL) {
    fail("LoadLibraryW(entry DLL) failed");
  }

  *initialize = (InitializeFn)GetProcAddress(module, "AndromedaInitialize");
  *query = (QueryStatusFn)GetProcAddress(module, "AndromedaQueryStatus");
  if (*initialize == NULL || *query == NULL) {
    fail("the entry DLL did not export the exact initialization symbols");
  }
  return module;
}

#ifndef SKIP_INITIALIZE
static const wchar_t *module_basename(const wchar_t *path) {
  const wchar_t *base = path;
  const wchar_t *cursor;
  for (cursor = path; *cursor != L'\0'; ++cursor) {
    if (*cursor == L'\\' || *cursor == L'/') {
      base = cursor + 1;
    }
  }
  return base;
}
#endif

static AndromedaStatus query_status(QueryStatusFn query) {
  AndromedaStatus status = {ANDROMEDA_STATUS_SIZE, ANDROMEDA_ABI_VERSION, UINT32_MAX, UINT32_MAX};
  if (query(&status) != ANDROMEDA_RESULT_OK) {
    fail("valid status query was rejected");
  }
  return status;
}

static void expect_status(QueryStatusFn query, uint32_t state, uint32_t error) {
  AndromedaStatus status = query_status(query);
  if (status.struct_size != ANDROMEDA_STATUS_SIZE || status.abi_version != ANDROMEDA_ABI_VERSION ||
      status.state != state || status.error_code != error) {
    fail("unexpected status snapshot");
  }
}

static void expect_unchanged(QueryStatusFn query, AndromedaStatus expected) {
  AndromedaStatus actual = expected;
  if (query(&actual) != ANDROMEDA_RESULT_ABI_MISMATCH || memcmp(&actual, &expected, sizeof(actual)) != 0) {
    fail("invalid query changed status or returned the wrong result");
  }
}

static void exercise_invalid_arguments(InitializeFn initialize, QueryStatusFn query) {
  AndromedaStatus idle = query_status(query);
  if (idle.state != ANDROMEDA_STATE_IDLE || idle.error_code != ANDROMEDA_ERROR_NONE) {
    fail("entry DLL did not begin idle");
  }
  if (initialize((void *)(uintptr_t)1) != ANDROMEDA_RESULT_INVALID_ARGUMENT) {
    fail("non-null initialize argument was accepted");
  }
  expect_status(query, ANDROMEDA_STATE_IDLE, ANDROMEDA_ERROR_NONE);
  if (query(NULL) != ANDROMEDA_RESULT_INVALID_ARGUMENT) {
    fail("null status query was accepted");
  }
  expect_status(query, ANDROMEDA_STATE_IDLE, ANDROMEDA_ERROR_NONE);

  {
    AndromedaStatus invalid_size = {ANDROMEDA_STATUS_SIZE - 1, ANDROMEDA_ABI_VERSION, 0xaaaaaaaaU, 0xbbbbbbbbU};
    expect_unchanged(query, invalid_size);
  }
  {
    AndromedaStatus invalid_version = {ANDROMEDA_STATUS_SIZE, ANDROMEDA_ABI_VERSION + 1, 0xccccccccU, 0xddddddddU};
    expect_unchanged(query, invalid_version);
  }
  {
    struct {
      uint32_t aligned;
      unsigned char bytes[sizeof(AndromedaStatus) + 1];
    } storage = {0, {0}};
    AndromedaStatus invalid_alignment = {ANDROMEDA_STATUS_SIZE, ANDROMEDA_ABI_VERSION, 0xeeeeeeeeU, 0xffffffffU};
    memcpy(storage.bytes + 1, &invalid_alignment, sizeof(invalid_alignment));
    if (query((AndromedaStatus *)(storage.bytes + 1)) != ANDROMEDA_RESULT_ABI_MISMATCH ||
        memcmp(storage.bytes + 1, &invalid_alignment, sizeof(invalid_alignment)) != 0) {
      fail("unaligned status query was accepted or changed storage");
    }
  }
  expect_status(query, ANDROMEDA_STATE_IDLE, ANDROMEDA_ERROR_NONE);
}

static CounterFn loaded_payload_counter(void) {
  HMODULE payload = GetModuleHandleW(L"andromeda.dll");
  CounterFn counter;
  if (payload == NULL) {
    fail("payload was not resident after an accepted failure");
  }
  counter = (CounterFn)GetProcAddress(payload, "entry_call_count");
  if (counter == NULL) {
    fail("payload fixture counter export was not found");
  }
  return counter;
}

static void exercise_success(InitializeFn initialize, QueryStatusFn query, HMODULE entry, const wchar_t *entry_path) {
  CounterFn counter;
#ifdef SKIP_INITIALIZE
  AndromedaStatus status = query_status(query);
  (void)initialize;
  (void)entry;
  (void)entry_path;
  if (status.state != ANDROMEDA_STATE_READY || status.error_code != ANDROMEDA_ERROR_NONE) {
    fail("SKIP_INITIALIZE mutant: unexpected status (expected Ready/error None and payload count 1)");
  }
  counter = loaded_payload_counter();
  if (counter() != 1) {
    fail("SKIP_INITIALIZE mutant: unexpected payload count (expected 1)");
  }
  return;
#else
  if (initialize(NULL) != ANDROMEDA_RESULT_OK) {
    fail("successful payload initialization failed");
  }
  expect_status(query, ANDROMEDA_STATE_READY, ANDROMEDA_ERROR_NONE);
  counter = loaded_payload_counter();
  if (counter() != 1) {
    fail("payload entrypoint was not called exactly once");
  }
  if (initialize(NULL) != ANDROMEDA_RESULT_OK) {
    fail("duplicate successful initialization was not idempotent");
  }
  expect_status(query, ANDROMEDA_STATE_READY, ANDROMEDA_ERROR_NONE);
  if (counter() != 1) {
    fail("duplicate initialization called the payload again");
  }

  if (!FreeLibrary(entry)) {
    fail("FreeLibrary(entry DLL owner reference) failed");
  }
  {
    HMODULE resident = GetModuleHandleW(module_basename(entry_path));
    InitializeFn resident_initialize;
    QueryStatusFn resident_query;
    CounterFn resident_counter;
    if (resident == NULL) {
      fail("pinned entry DLL was not resident after FreeLibrary");
    }
    resident_initialize = (InitializeFn)GetProcAddress(resident, "AndromedaInitialize");
    resident_query = (QueryStatusFn)GetProcAddress(resident, "AndromedaQueryStatus");
    resident_counter = (CounterFn)GetProcAddress(GetModuleHandleW(L"andromeda.dll"), "entry_call_count");
    if (resident_initialize == NULL || resident_query == NULL || resident_counter == NULL) {
      fail("pinned entry/payload export was not available after FreeLibrary");
    }
    (void)resident_initialize;
    expect_status(resident_query, ANDROMEDA_STATE_READY, ANDROMEDA_ERROR_NONE);
    if (resident_counter() != 1) {
      fail("payload counter was not valid after pinned entry FreeLibrary");
    }
  }
#endif
}

static void exercise_failure(InitializeFn initialize, QueryStatusFn query, const wchar_t *payload_path,
                             uint32_t expected_error, const wchar_t *replacement_path) {
  CounterFn counter = NULL;
  LONG before;
  if (initialize(NULL) != ANDROMEDA_RESULT_FAILED_RESIDENT) {
    fail("accepted failure did not return FAILED_RESIDENT");
  }
  expect_status(query, ANDROMEDA_STATE_FAILED_RESIDENT, expected_error);
  if (expected_error != ANDROMEDA_ERROR_PAYLOAD_LOAD) {
    counter = loaded_payload_counter();
    before = counter();
  }

  /* A loaded payload may keep its file locked. Either way, replacing/removing
     the path must not make a terminal coordinator retry its work. */
  if (replacement_path != NULL) {
    (void)DeleteFileW(payload_path);
    (void)CopyFileW(replacement_path, payload_path, FALSE);
  }
  if (initialize(NULL) != ANDROMEDA_RESULT_FAILED_RESIDENT) {
    fail("terminal failure was retried");
  }
  expect_status(query, ANDROMEDA_STATE_FAILED_RESIDENT, expected_error);
  if (counter != NULL && counter() != before) {
    fail("terminal duplicate initialization called the payload again");
  }
}

int main(int argc, char **argv) {
  wchar_t *entry_path;
  wchar_t *payload_path = NULL;
  wchar_t *replacement_path = NULL;
  InitializeFn initialize;
  QueryStatusFn query;
  HMODULE entry;

  if (argc < 3) {
    fail("usage: entry_host ENTRY_DLL MODE [PAYLOAD_DLL EXPECTED_ERROR [REPLACEMENT_DLL]]");
  }
  entry_path = utf8_to_wide(argv[1]);
  entry = load_entry(entry_path, &initialize, &query);

  if (strcmp(argv[2], "idle") == 0) {
    expect_status(query, ANDROMEDA_STATE_IDLE, ANDROMEDA_ERROR_NONE);
    if (GetModuleHandleW(L"andromeda.dll") != NULL) {
      fail("mere entry DLL loading loaded the payload");
    }
  } else if (strcmp(argv[2], "invalid") == 0) {
    exercise_invalid_arguments(initialize, query);
  } else if (strcmp(argv[2], "success") == 0) {
    if (argc < 4) {
      fail("success mode needs the payload path");
    }
    payload_path = utf8_to_wide(argv[3]);
    exercise_success(initialize, query, entry, entry_path);
  } else if (strcmp(argv[2], "failure") == 0) {
    char *end;
    unsigned long expected;
    if (argc < 5) {
      fail("failure mode needs payload path and expected error");
    }
    expected = strtoul(argv[4], &end, 10);
    if (*argv[4] == '\0' || *end != '\0' || expected > UINT32_MAX) {
      fail("invalid expected error");
    }
    payload_path = utf8_to_wide(argv[3]);
    if (argc >= 6 && strcmp(argv[5], "-") != 0) {
      replacement_path = utf8_to_wide(argv[5]);
    }
    exercise_failure(initialize, query, payload_path, (uint32_t)expected, replacement_path);
  } else {
    fail("unknown mode");
  }

  free(entry_path);
  free(payload_path);
  free(replacement_path);
  (void)entry; /* The module must remain resident for the duration of the calls. */
  return 0;
}
