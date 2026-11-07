/* Independent Windows x64 objects for the recovered adapter, never game data.
 * Literal extents/offsets intentionally do not include generated Rust headers. */
#include <stdint.h>
#include <string.h>
#include <limits.h>
#include <windows.h>

static _Alignas(8) uint8_t FRAMEWORK[0x2d48], UI[0x88fb8], LOBBY[0x9ef0];
static _Alignas(8) uint8_t PLAYER[0x27b0], GAME[0xab8];
static uintptr_t FRAMEWORK_SLOT, PLAYER_SLOT;
static uintptr_t FRAMEWORK_VTABLE[5], LOBBY_VTABLE[1];
/* Instruction-signature anchors live in PE .text; referenced slots/objects stay
 * in .data. These marker bodies are scanned, never invoked. */
__attribute__((naked, noinline, used)) static void FRAMEWORK_MARKER(void) {
  __asm__ volatile(".byte 0x33,0xf1,0xa9,0x71,0xb4,0x15,0x28,0x91\n\t.long 0\n\tret");
}
__attribute__((naked, noinline, used)) static void PLAYER_MARKER(void) {
  __asm__ volatile(".byte 0x33,0xf2,0xa9,0x71,0xb4,0x15,0x28,0x92\n\t.long 0\n\tret");
}
__attribute__((naked, noinline, used)) static void GAME_MARKER(void) {
  __asm__ volatile(".byte 0x33,0xf3,0xa9,0x71,0xb4,0x15,0x28,0x93\n\t.long 0\n\tret");
}
static uint64_t TICKS, BAD_RECEIVERS;
static uint8_t RESULT, NEST, NEST_RESULT;
static void (*ON_ORIGINAL)(void);

__declspec(dllexport) uint8_t recovered_run_tick(void);
static __attribute__((noinline)) uint8_t tick(void *self) {
  TICKS++;
  if (self != FRAMEWORK) BAD_RECEIVERS++;
  if (NEST) { NEST = 0; NEST_RESULT = recovered_run_tick(); }
  if (ON_ORIGINAL) { void (*callback)(void) = ON_ORIGINAL; ON_ORIGINAL = 0; callback(); }
  return RESULT;
}
static void pointer(void *address, uintptr_t value) { memcpy(address, &value, 8); }
static int relative(uint8_t *marker, uintptr_t target) {
  int64_t value = (int64_t)target - (int64_t)(uintptr_t)(marker + 12);
  if (value < INT32_MIN || value > INT32_MAX) return 0;
  int32_t displacement = (int32_t)value;
  DWORD previous, ignored;
  if (!VirtualProtect(marker, 12, PAGE_EXECUTE_READWRITE, &previous)) return 0;
  memcpy(marker + 8, &displacement, 4);
  return VirtualProtect(marker, 12, previous, &ignored) != 0;
}
__declspec(dllexport) int recovered_reset(void) {
  memset(FRAMEWORK, 0, sizeof FRAMEWORK);
  memset(UI, 0, sizeof UI); memset(LOBBY, 0, sizeof LOBBY);
  memset(PLAYER, 0, sizeof PLAYER); memset(GAME, 0, sizeof GAME);
  TICKS = BAD_RECEIVERS = NEST = NEST_RESULT = 0; RESULT = 0xa5; ON_ORIGINAL = 0;
  FRAMEWORK_VTABLE[4] = (uintptr_t)&tick;
  pointer(FRAMEWORK, (uintptr_t)FRAMEWORK_VTABLE);
  pointer(FRAMEWORK + 0x2c00, (uintptr_t)UI);
  pointer(UI + 0x88fb0, (uintptr_t)LOBBY);
  pointer(LOBBY, (uintptr_t)LOBBY_VTABLE); pointer(LOBBY + 8, (uintptr_t)UI);
  LOBBY[0x9ee9] = 1;
  memcpy(PLAYER + 0x30, "Fixture Player", 15);
  PLAYER[0x8a] = 1; PLAYER[0x1b0] = 10; PLAYER[0x14d8] = 21; PLAYER[0x14d9] = 60;
  uint32_t loaded = 2, territory = 132;
  memcpy(GAME + 0xa64, &loaded, 4); memcpy(GAME + 0xa6c, &territory, 4);
  FRAMEWORK_SLOT = (uintptr_t)FRAMEWORK; PLAYER_SLOT = (uintptr_t)PLAYER;
  return relative((uint8_t *)FRAMEWORK_MARKER, (uintptr_t)&FRAMEWORK_SLOT)
      && relative((uint8_t *)PLAYER_MARKER, (uintptr_t)&PLAYER_SLOT)
      && relative((uint8_t *)GAME_MARKER, (uintptr_t)GAME);
}
__declspec(dllexport) uintptr_t recovered_lobby_vtable(void) { return (uintptr_t)LOBBY_VTABLE; }
__declspec(dllexport) uint8_t recovered_run_tick(void) {
  return ((uint8_t (*)(void *))FRAMEWORK_VTABLE[4])(FRAMEWORK);
}
__declspec(dllexport) void recovered_state(uint8_t login, uint8_t player, uint8_t nest, uint8_t result) {
  LOBBY[0x9ee9] = login; PLAYER_SLOT = player ? (uintptr_t)PLAYER : 0; NEST = nest; RESULT = result;
}
__declspec(dllexport) void recovered_on_original(void (*callback)(void)) { ON_ORIGINAL = callback; }
__declspec(dllexport) void recovered_probe(uint64_t *out) {
  out[0] = TICKS; out[1] = BAD_RECEIVERS; out[2] = NEST_RESULT;
}
