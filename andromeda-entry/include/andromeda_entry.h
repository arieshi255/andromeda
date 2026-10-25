#ifndef ANDROMEDA_ENTRY_H
#define ANDROMEDA_ENTRY_H

#include <stdint.h>
#include <windows.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct AndromedaStatus {
  uint32_t struct_size;
  uint32_t abi_version;
  uint32_t state;
  uint32_t error_code;
} AndromedaStatus;

enum {
  ANDROMEDA_STATUS_SIZE = 16,
  ANDROMEDA_ABI_VERSION = 1,
  ANDROMEDA_RESULT_OK = 0,
  ANDROMEDA_RESULT_INVALID_ARGUMENT = 1,
  ANDROMEDA_RESULT_ABI_MISMATCH = 2,
  ANDROMEDA_RESULT_IN_PROGRESS = 3,
  ANDROMEDA_RESULT_FAILED_RESIDENT = 4,
  ANDROMEDA_RESULT_PIN_FAILED = 5,
  ANDROMEDA_STATE_IDLE = 0,
  ANDROMEDA_STATE_INITIALIZING = 1,
  ANDROMEDA_STATE_READY = 2,
  ANDROMEDA_STATE_FAILED_RESIDENT = 3,
  ANDROMEDA_ERROR_NONE = 0,
  ANDROMEDA_ERROR_PRELOAD_GATE = 1,
  ANDROMEDA_ERROR_PAYLOAD_LOAD = 2,
  ANDROMEDA_ERROR_MISSING_PAYLOAD_EXPORT = 3,
  ANDROMEDA_ERROR_PAYLOAD_REJECTED = 4,
  ANDROMEDA_ERROR_PANIC = 5,
  ANDROMEDA_ERROR_INTERNAL = 6
};

#ifdef __cplusplus
static_assert(sizeof(AndromedaStatus) == 16, "AndromedaStatus ABI size");
static_assert(alignof(AndromedaStatus) == 4, "AndromedaStatus ABI alignment");
#elif defined(_MSC_VER)
_Static_assert(sizeof(AndromedaStatus) == 16, "AndromedaStatus ABI size");
_Static_assert(__alignof(AndromedaStatus) == 4, "AndromedaStatus ABI alignment");
#else
_Static_assert(sizeof(AndromedaStatus) == 16, "AndromedaStatus ABI size");
_Static_assert(_Alignof(AndromedaStatus) == 4, "AndromedaStatus ABI alignment");
#endif

/* reserved must be NULL. Initialization is explicit, one-shot, and must be
   called outside the loader lock. No failed attempt is retried or unloaded;
   READY means startup completed, not capture/rendering readiness. */
uint32_t WINAPI AndromedaInitialize(void *reserved);
/* status must be NULL or writable aligned storage initialized only in its
   struct_size and abi_version header fields. Query never starts startup and
   never retains the pointer. */
uint32_t WINAPI AndromedaQueryStatus(AndromedaStatus *status);

#ifdef __cplusplus
}
#endif

#endif
