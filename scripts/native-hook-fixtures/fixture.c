#include <stdint.h>
#include <stdlib.h>

#ifndef FIXTURE_BUILD
#error FIXTURE_BUILD must be 1 or 2
#endif

#if FIXTURE_BUILD == 1
#define DIRECT_BASE 10000u
#define VIRTUAL_BASE 30000u
#define VIRTUAL_SLOT 0u
#else
#define DIRECT_BASE 20000u
#define VIRTUAL_BASE 40000u
#define VIRTUAL_SLOT 2u
#endif

typedef struct FixtureObject {
  void **vtable;
  uint32_t value;
} FixtureObject;

static uint32_t direct_calls;
static uint32_t virtual_calls;

uint32_t fixture_direct_body(uint32_t value);
uint32_t fixture_virtual_body(void *self, uint32_t value);

__attribute__((noinline)) uint32_t fixture_direct_body(uint32_t value) {
  ++direct_calls;
  return DIRECT_BASE + value + direct_calls;
}

__attribute__((noinline)) uint32_t fixture_virtual_body(void *self, uint32_t value) {
  FixtureObject *object = (FixtureObject *)self;
  ++virtual_calls;
  return VIRTUAL_BASE + value + object->value + virtual_calls;
}

static void *FIXTURE_VTABLE[3] = {0, 0, 0};

__declspec(dllexport) void fixture_reset(void) {
  direct_calls = 0;
  virtual_calls = 0;
  FIXTURE_VTABLE[0] = 0;
  FIXTURE_VTABLE[1] = 0;
  FIXTURE_VTABLE[2] = 0;
  FIXTURE_VTABLE[VIRTUAL_SLOT] = (void *)&fixture_virtual_body;
}

__declspec(dllexport) uint32_t fixture_invoke_direct(uint32_t value) {
  return fixture_direct_body(value);
}

__declspec(dllexport) FixtureObject *fixture_create_object(uint32_t value) {
  FixtureObject *object = (FixtureObject *)calloc(1, sizeof(FixtureObject));
  if (object == NULL) return NULL;
  object->vtable = FIXTURE_VTABLE;
  object->value = value;
  return object;
}

__declspec(dllexport) uint32_t fixture_invoke_virtual(FixtureObject *object, uint32_t value) {
  typedef uint32_t (*VirtualFn)(void *, uint32_t);
  return ((VirtualFn)object->vtable[VIRTUAL_SLOT])(object, value);
}

__declspec(dllexport) void fixture_free_object(FixtureObject *object) {
  free(object);
}

__declspec(dllexport) uint32_t fixture_direct_counter(void) { return direct_calls; }
__declspec(dllexport) uint32_t fixture_virtual_counter(void) { return virtual_calls; }
