#include <stdint.h>

#ifndef FIXTURE_BUILD
#error FIXTURE_BUILD must be 1 or 2
#endif

static int32_t direct_calls;
static int32_t bool_direct_calls;
static uint8_t last_bool_value;
static int32_t virtual_calls;
static uint32_t last_flags;
static uintptr_t last_message;
static uintptr_t last_ui;

#if FIXTURE_BUILD == 1
int32_t fixture_macro_record[9] = {100, 101, 102, 103, 104, 105, 106, 107, 108};
#else
int32_t fixture_macro_record[9] = {200, 201, 202, 203, 204, 205, 206, 207, 208};
#endif

/* Build B resolves a pointer slot; build A resolves the record address. */
uintptr_t fixture_macro_slot = (uintptr_t)&fixture_macro_record;

int32_t fixture_shell(void *self, void *message, void *ui);
uint8_t fixture_bool_shell(void *self, void *packet, uint32_t a2, uint32_t a3, uint8_t value);
void *fixture_dtor(void *self, uint8_t flags);

int32_t fixture_shell(void *self, void *message, void *ui) {
  ++direct_calls;
  last_message = (uintptr_t)message;
  last_ui = (uintptr_t)ui;
  ((uint8_t *)self)[0] = (uint8_t)FIXTURE_BUILD;
  ((uint8_t *)self)[4] = (uint8_t)direct_calls;
  fixture_macro_record[0] += 1000 + direct_calls;
  return 1000 * FIXTURE_BUILD + direct_calls;
}

uint8_t fixture_bool_shell(void *self, void *packet, uint32_t a2, uint32_t a3, uint8_t value) {
  (void)self;
  (void)packet;
  (void)a2;
  (void)a3;
  ++bool_direct_calls;
  last_bool_value = value;
  return value == 0 ? 0 : 1;
}

void *fixture_dtor(void *self, uint8_t flags) {
  ++virtual_calls;
  last_flags = flags;
  fixture_macro_record[1] += 2000 + (int32_t)flags;
  return self;
}

__declspec(dllexport) void fixture_reset(void) {
  direct_calls = 0;
  bool_direct_calls = 0;
  last_bool_value = 0;
  virtual_calls = 0;
  last_flags = 0;
  last_message = 0;
  last_ui = 0;
#if FIXTURE_BUILD == 1
  int32_t initial[9] = {100, 101, 102, 103, 104, 105, 106, 107, 108};
#else
  int32_t initial[9] = {200, 201, 202, 203, 204, 205, 206, 207, 208};
#endif
  for (int i = 0; i != 9; ++i) fixture_macro_record[i] = initial[i];
}

__declspec(dllexport) int32_t fixture_direct_counter(void) { return direct_calls; }
__declspec(dllexport) int32_t fixture_bool_direct_counter(void) { return bool_direct_calls; }
__declspec(dllexport) uint32_t fixture_last_bool_value(void) { return last_bool_value; }
__declspec(dllexport) int32_t fixture_virtual_counter(void) { return virtual_calls; }
__declspec(dllexport) uint32_t fixture_last_flags(void) { return last_flags; }
__declspec(dllexport) uintptr_t fixture_last_message(void) { return last_message; }
__declspec(dllexport) uintptr_t fixture_last_ui(void) { return last_ui; }
__declspec(dllexport) void fixture_set_macro_slot(uintptr_t value) { fixture_macro_slot = value; }

/* This setup helper writes the native function into a caller-owned vtable. */
__declspec(dllexport) void fixture_setup_vtable(uintptr_t *vtable, uint32_t slot) {
  vtable[slot] = (uintptr_t)&fixture_dtor;
}
