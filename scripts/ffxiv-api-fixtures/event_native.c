/* Independent Win64 callees for the event producer's actual generated wrappers.
 * FFXIVClientStructs cbc865fb8a24b434db4437daa565e024e4285f7b:
 * Framework.Tick: bool(this), vslot 4; AgentModule.GetAgentByInternalId:
 * AgentInterface*(this, uint32); LogoutCallbackInterface.OnLogout:
 * void(this, { int32 Type; int32 Code; }*), vslot 1.
 * These are controlled owned objects, not a mock claim of game-object lifetime.
 */
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <limits.h>
#include <windows.h>

enum { FRAMEWORK_SIZE = 13784, AGENT_MODULE_SIZE = 4120, LOBBY_SIZE = 9176 };
typedef struct { int32_t type; int32_t code; } LogoutParams;
typedef struct {
  uintptr_t tick_receiver;
  uintptr_t agent_receiver;
  uintptr_t logout_receiver;
  uintptr_t params_address;
  uint32_t tick_calls;
  uint32_t agent_calls;
  uint32_t logout_calls;
  uint32_t invalid_calls;
  uint32_t agent_id;
  int32_t logout_type;
  int32_t logout_code;
  uint32_t null_params;
} Observed;

static _Alignas(8) uint8_t FRAMEWORKS[2][FRAMEWORK_SIZE];
static _Alignas(8) uint8_t AGENT_MODULE[AGENT_MODULE_SIZE];
static _Alignas(8) uint8_t LOBBY[LOBBY_SIZE];
static uintptr_t FRAMEWORK_SLOT;
static uint32_t CURRENT;
static uint32_t LIVE;
static uint32_t IN_CALLBACK;
static DWORD OWNER_THREAD;
static Observed OBSERVED;
static uint8_t STATIC_SIGNATURE[10] = {0x48, 0x8b, 0x1d, 0, 0, 0, 0, 0x8b, 0x7c, 0x24};
static uint8_t DIRECT_SIGNATURE[9] = {0xe8, 0, 0, 0, 0, 0x83, 0x7b, 0x48, 0};

static int admitted(void) {
  return LIVE && IN_CALLBACK && GetCurrentThreadId() == OWNER_THREAD;
}

static uint8_t tick(void *receiver) {
  OBSERVED.tick_calls++;
  OBSERVED.tick_receiver = (uintptr_t)receiver;
  if (!admitted() || receiver != FRAMEWORKS[CURRENT]) {
    OBSERVED.invalid_calls++;
    return 0;
  }
  return 1;
}

static void *get_agent(void *receiver, uint32_t agent_id) {
  OBSERVED.agent_calls++;
  OBSERVED.agent_receiver = (uintptr_t)receiver;
  OBSERVED.agent_id = agent_id;
  if (!admitted() || receiver != AGENT_MODULE) {
    OBSERVED.invalid_calls++;
    return NULL;
  }
  /* AgentId.Lobby is zero in the pinned authoritative declaration. */
  return agent_id == 0 ? LOBBY : NULL;
}

static void on_logout(void *receiver, LogoutParams *params) {
  OBSERVED.logout_calls++;
  OBSERVED.logout_receiver = (uintptr_t)receiver;
  OBSERVED.params_address = (uintptr_t)params;
  if (!admitted() || receiver != LOBBY + 48) {
    OBSERVED.invalid_calls++;
    return;
  }
  OBSERVED.null_params = params == NULL;
  OBSERVED.logout_type = params == NULL ? 0 : params->type;
  OBSERVED.logout_code = params == NULL ? 0 : params->code;
}

static uintptr_t FRAMEWORK_VTABLE[5];
static uintptr_t LOGOUT_VTABLE[2];

static int relative(uint8_t *instruction, uint32_t offset, uintptr_t target) {
  int64_t difference = (int64_t)target - (int64_t)(uintptr_t)(instruction + offset + 4);
  if (difference < INT32_MIN || difference > INT32_MAX) return 0;
  int32_t displacement = (int32_t)difference;
  memcpy(instruction + offset, &displacement, sizeof(displacement));
  return 1;
}

int event_fixture_reset(void) {
  if (IN_CALLBACK) return 0;
  memset(&OBSERVED, 0, sizeof(OBSERVED));
  memset(FRAMEWORKS, 0, sizeof(FRAMEWORKS));
  FRAMEWORK_VTABLE[4] = (uintptr_t)&tick;
  LOGOUT_VTABLE[1] = (uintptr_t)&on_logout;
  for (uint32_t i = 0; i < 2; i++) {
    uintptr_t table = (uintptr_t)FRAMEWORK_VTABLE;
    memcpy(FRAMEWORKS[i], &table, sizeof(table));
  }
  uintptr_t logout_table = (uintptr_t)LOGOUT_VTABLE;
  memcpy(LOBBY + 48, &logout_table, sizeof(logout_table));
  CURRENT = 0;
  LIVE = 1;
  OWNER_THREAD = GetCurrentThreadId();
  FRAMEWORK_SLOT = (uintptr_t)FRAMEWORKS[CURRENT];
  return relative(STATIC_SIGNATURE, 3, (uintptr_t)&FRAMEWORK_SLOT)
      && relative(DIRECT_SIGNATURE, 1, (uintptr_t)&get_agent);
}

int event_fixture_enter(void) {
  if (!LIVE || IN_CALLBACK || GetCurrentThreadId() != OWNER_THREAD) return 0;
  IN_CALLBACK = 1;
  return 1;
}

void event_fixture_leave(void) { IN_CALLBACK = 0; }

int event_fixture_replace(void) {
  if (IN_CALLBACK || !LIVE) return 0;
  CURRENT ^= 1;
  FRAMEWORK_SLOT = (uintptr_t)FRAMEWORKS[CURRENT];
  return 1;
}

int event_fixture_retire(void) {
  if (IN_CALLBACK) return 0;
  LIVE = 0;
  /* Keep a stale, mapped pointer deliberately. Readability != object lifetime. */
  return 1;
}

void event_fixture_null_slot(void) { FRAMEWORK_SLOT = 0; }
uintptr_t event_fixture_framework(void) { return (uintptr_t)FRAMEWORKS[CURRENT]; }
uintptr_t event_fixture_agent_module(void) { return (uintptr_t)AGENT_MODULE; }
uintptr_t event_fixture_lobby(void) { return (uintptr_t)LOBBY; }
uintptr_t event_fixture_tick(void) { return (uintptr_t)&tick; }
uintptr_t event_fixture_get_agent(void) { return (uintptr_t)&get_agent; }
uintptr_t event_fixture_logout(void) { return (uintptr_t)&on_logout; }
uintptr_t event_fixture_signature(uint32_t kind) {
  return (uintptr_t)(kind == 0 ? STATIC_SIGNATURE : DIRECT_SIGNATURE);
}
void event_fixture_observed(Observed *out) { *out = OBSERVED; }
int event_fixture_callable_thread(void) { return admitted(); }

static int contains(uintptr_t base, size_t size, uintptr_t address, size_t length) {
  return address >= base && length <= size && address - base <= size - length;
}

int event_fixture_readable(uintptr_t address, size_t length) {
  if (contains((uintptr_t)STATIC_SIGNATURE, sizeof(STATIC_SIGNATURE), address, length)
      || contains((uintptr_t)DIRECT_SIGNATURE, sizeof(DIRECT_SIGNATURE), address, length)
      || contains((uintptr_t)&FRAMEWORK_SLOT, sizeof(FRAMEWORK_SLOT), address, length)) return 1;
  if (!admitted()) return 0;
  return contains((uintptr_t)FRAMEWORKS[CURRENT], FRAMEWORK_SIZE, address, length)
      || contains((uintptr_t)AGENT_MODULE, AGENT_MODULE_SIZE, address, length)
      || contains((uintptr_t)LOBBY, LOBBY_SIZE, address, length)
      || contains((uintptr_t)FRAMEWORK_VTABLE, sizeof(FRAMEWORK_VTABLE), address, length)
      || contains((uintptr_t)LOGOUT_VTABLE, sizeof(LOGOUT_VTABLE), address, length);
}

int event_fixture_executable(uintptr_t address) {
  return address == (uintptr_t)&tick || address == (uintptr_t)&get_agent || address == (uintptr_t)&on_logout;
}
