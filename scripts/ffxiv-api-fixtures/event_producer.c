/* Real independently compiled native callees/objects for the producer hooks.
 * No game process or plugin is loaded. Sizes/offsets follow the pinned FCS API. */
#include <stdint.h>
#include <string.h>
#include <limits.h>

static _Alignas(8) uint8_t FRAMEWORK[13784];
static _Alignas(8) uint8_t UI[2][16];
static _Alignas(8) uint8_t AGENTS[4120];
static _Alignas(8) uint8_t LOBBY[9176];
static _Alignas(8) uint8_t CONDITIONS[116];
static _Alignas(8) uint8_t OBJECTS[19744];
static uintptr_t FRAMEWORK_SLOT, CONDITIONS_SLOT, OBJECTS_SLOT;
static uintptr_t FRAMEWORK_VTABLE[5], UI_VTABLE[38], LOGOUT_VTABLE[2];
static uint32_t TICKS, LOGOUTS, UI_CALLS, AGENT_CALLS, BAD_RECEIVERS, CURRENT_UI;
static uint8_t FRAMEWORK_MARKER[12] = {0xd1, 0x71, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x91};
static uint8_t CONDITIONS_MARKER[12] = {0xd2, 0x72, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x92};
static uint8_t OBJECTS_MARKER[12] = {0xd3, 0x73, 0xa9, 0x31, 0x22, 0xe7, 0x14, 0x93};
static uint8_t AGENT_MARKER[9] = {0xe8, 0, 0, 0, 0, 0x83, 0x7b, 0x48, 0};
/* No receiver/code lives here. The Rust test makes this entire owned page
 * unreadable after bootstrap: cold full-image scans must then fail, while
 * cached anchors and live object/relative-pointer validation remain usable. */
static _Alignas(4096) uint8_t SCAN_ONLY_PAGE[4096];
__declspec(dllexport) void *producer_scan_only_page(void) { return SCAN_ONLY_PAGE; }

typedef struct { int32_t type; int32_t code; } Params;
static __attribute__((noinline)) uint8_t tick(void *self) {
  TICKS++;
  if (self != FRAMEWORK) BAD_RECEIVERS++;
  return 1;
}
static __attribute__((noinline)) void *get_agent_module(void *self) {
  UI_CALLS++;
  if (self != UI[CURRENT_UI]) BAD_RECEIVERS++;
  return AGENTS;
}
static __attribute__((noinline)) void *get_agent(void *self, uint32_t id) {
  AGENT_CALLS++;
  if (self != AGENTS || id != 0) BAD_RECEIVERS++;
  return id == 0 ? LOBBY : 0;
}
static __attribute__((noinline)) void on_logout(void *self, Params *params) {
  LOGOUTS++;
  if (self != LOBBY + 48) BAD_RECEIVERS++;
  LOBBY[4824] = 0;
  /* Parameter observations must already have been copied by the detour. */
  if (params) { params->type = -123; params->code = -456; }
}
static void store_pointer(void *address, uintptr_t value) { memcpy(address, &value, 8); }
static int relative(uint8_t *marker, uint32_t offset, uintptr_t target) {
  int64_t value = (int64_t)target - (int64_t)(uintptr_t)(marker + offset + 4);
  if (value < INT32_MIN || value > INT32_MAX) return 0;
  int32_t displacement = (int32_t)value;
  memcpy(marker + offset, &displacement, 4);
  return 1;
}
__declspec(dllexport) int producer_reset(void) {
  TICKS = LOGOUTS = UI_CALLS = AGENT_CALLS = BAD_RECEIVERS = CURRENT_UI = 0;
  FRAMEWORK_VTABLE[4] = (uintptr_t)&tick;
  UI_VTABLE[37] = (uintptr_t)&get_agent_module;
  LOGOUT_VTABLE[1] = (uintptr_t)&on_logout;
  store_pointer(FRAMEWORK, (uintptr_t)FRAMEWORK_VTABLE);
  store_pointer(FRAMEWORK + 11112, (uintptr_t)UI[0]);
  store_pointer(UI[0], (uintptr_t)UI_VTABLE);
  store_pointer(UI[1], (uintptr_t)UI_VTABLE);
  store_pointer(LOBBY + 48, (uintptr_t)LOGOUT_VTABLE);
  FRAMEWORK_SLOT = 0; /* Exercise data-only bootstrap while singleton is absent. */
  CONDITIONS_SLOT = (uintptr_t)CONDITIONS;
  OBJECTS_SLOT = (uintptr_t)OBJECTS;
  LOBBY[4824] = 1; /* Late-loaded producer must establish a baseline, not Login. */
  return relative(FRAMEWORK_MARKER, 8, (uintptr_t)&FRAMEWORK_SLOT)
      && relative(CONDITIONS_MARKER, 8, (uintptr_t)&CONDITIONS_SLOT)
      && relative(OBJECTS_MARKER, 8, (uintptr_t)&OBJECTS_SLOT)
      && relative(AGENT_MARKER, 1, (uintptr_t)&get_agent);
}
__declspec(dllexport) void producer_publish_framework(void) { FRAMEWORK_SLOT = (uintptr_t)FRAMEWORK; }
__declspec(dllexport) uint8_t producer_run_tick(void) {
  return ((uint8_t (*)(void *))FRAMEWORK_VTABLE[4])(FRAMEWORK);
}
__declspec(dllexport) void producer_run_logout(int32_t type, int32_t code) {
  Params params = {type, code};
  ((void (*)(void *, Params *))LOGOUT_VTABLE[1])(LOBBY + 48, &params);
}
__declspec(dllexport) void producer_flags(int32_t flag, uint32_t player) {
  memset(CONDITIONS, 0, sizeof(CONDITIONS));
  if (flag >= 0 && flag < 112) CONDITIONS[flag] = 1;
  store_pointer(OBJECTS + 32, player ? (uintptr_t)LOBBY : 0);
}
__declspec(dllexport) void producer_switch_ui(void) {
  CURRENT_UI ^= 1;
  store_pointer(FRAMEWORK + 11112, (uintptr_t)UI[CURRENT_UI]);
}
__declspec(dllexport) uint32_t producer_counter(uint32_t kind) {
  switch (kind) {
    case 0: return TICKS;
    case 1: return LOGOUTS;
    case 2: return UI_CALLS;
    case 3: return AGENT_CALLS;
    default: return BAD_RECEIVERS;
  }
}
