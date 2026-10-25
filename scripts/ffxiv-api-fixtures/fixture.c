#include <stdint.h>
#include <stdlib.h>

typedef struct Pair {
  int64_t integer;
  double real;
} Pair;

typedef struct Object {
  int64_t value;
} Object;

typedef int64_t (*RetainedCallback)(int64_t, void *);
static RetainedCallback RETAINED_CALLBACK = NULL;
static void *RETAINED_USERDATA = NULL;
static int RETAINED_ACTIVE = 0;
static int RETAINED_IN_FLIGHT = 0;

static uint64_t STATIC_DATA = UINT64_C(0x1122334455667788);
static uint64_t STATIC_SLOT = (uintptr_t)&STATIC_DATA;

__declspec(dllexport) int64_t fixture_mixed(int64_t a, double b, int64_t c, int64_t d, int64_t e, int64_t f) {
  return a + (int64_t)b + c + d + e + f;
}

__declspec(dllexport) int64_t fixture_member(Object *object, int64_t a, int64_t b) {
  return object->value + a + b;
}

__declspec(dllexport) int64_t fixture_generated_member(Object *object, int64_t a, int64_t b) {
  object->value += 100;
  return object->value + a + b;
}

__declspec(dllexport) int64_t fixture_scalar3(Object *object, int64_t a, double b, int64_t c) {
  return object->value + a + (int64_t)b + c;
}

__declspec(dllexport) uint8_t fixture_bool(uint8_t value, uint8_t other) {
  return (uint8_t)((value != 0) && (other != 0));
}

/* Width-specific enum projections: the native side intentionally uses the
   underlying integer widths rather than C enum's implementation-defined int. */
__declspec(dllexport) uint64_t fixture_enum_widths(uint8_t mode8, uint16_t mode16, uint32_t mode32, uint64_t mode64) {
  return (uint64_t)mode8 + (uint64_t)mode16 + (uint64_t)mode32 + mode64;
}

__declspec(dllexport) void *fixture_pointer_wrapper(void *pointer) {
  return pointer;
}

__declspec(dllexport) Pair fixture_pair(Pair value) {
  value.integer += 7;
  value.real *= 2.0;
  return value;
}

__declspec(dllexport) int64_t fixture_callback(int64_t (*callback)(int64_t), int64_t value) {
  return callback(value) + 3;
}

__declspec(dllexport) int64_t fixture_nullable_callback(int64_t (*callback)(int64_t), int64_t value) {
  return callback == NULL ? -1 : callback(value);
}

__declspec(dllexport) int64_t (*fixture_return_callback(int64_t (*callback)(int64_t)))(int64_t) {
  return callback;
}

/* Registration is intentionally a raw native contract. The caller owns the
   callback code, userdata, and backing module until unregister + quiescence. */
__declspec(dllexport) int64_t fixture_register_callback(RetainedCallback callback, void *userdata) {
  if (RETAINED_ACTIVE || callback == NULL || userdata == NULL) return 0;
  RETAINED_CALLBACK = callback;
  RETAINED_USERDATA = userdata;
  RETAINED_ACTIVE = 1;
  return 1;
}

__declspec(dllexport) int64_t fixture_invoke_registered(int64_t value) {
  if (!RETAINED_ACTIVE || RETAINED_CALLBACK == NULL) return -1;
  RETAINED_IN_FLIGHT++;
  int64_t result = RETAINED_CALLBACK(value, RETAINED_USERDATA);
  RETAINED_IN_FLIGHT--;
  return result;
}

__declspec(dllexport) int64_t fixture_unregister_callback(void) {
  RETAINED_ACTIVE = 0;
  RETAINED_CALLBACK = NULL;
  RETAINED_USERDATA = NULL;
  return 1;
}

__declspec(dllexport) int64_t fixture_quiesce_callback(void) {
  return RETAINED_IN_FLIGHT == 0 ? 1 : 0;
}

__declspec(dllexport) uintptr_t fixture_static_slot_address(void) { return (uintptr_t)&STATIC_SLOT; }
__declspec(dllexport) uintptr_t fixture_static_data_address(void) { return (uintptr_t)&STATIC_DATA; }

typedef int64_t (*VirtualFn)(void *, int64_t);

typedef struct VirtualObject {
  void **primary_vtable;
  int64_t primary_value;
  uint8_t padding[16];
  void **secondary_vtable;
  int64_t secondary_value;
} VirtualObject;

static int64_t primary_call(void *object, int64_t value) {
  return ((VirtualObject *)object)->primary_value + value;
}

static int64_t secondary_call(void *object, int64_t value) {
  return *(int64_t *)((uint8_t *)object + 8) + value;
}

static int64_t switched_primary_call(void *object, int64_t value) {
  return ((VirtualObject *)object)->primary_value + value + 100;
}

static void *PRIMARY_VTABLE[1] = {(void *)&primary_call};
static void *SECONDARY_VTABLE[1] = {(void *)&secondary_call};
static void *SWITCHED_PRIMARY_VTABLE[1] = {(void *)&switched_primary_call};

__declspec(dllexport) VirtualObject *fixture_virtual_object(int64_t primary, int64_t secondary) {
  VirtualObject *object = (VirtualObject *)calloc(1, sizeof(VirtualObject));
  if (object == NULL) return NULL;
  object->primary_vtable = PRIMARY_VTABLE;
  object->primary_value = primary;
  object->secondary_vtable = SECONDARY_VTABLE;
  object->secondary_value = secondary;
  return object;
}

__declspec(dllexport) void fixture_free_virtual_object(VirtualObject *object) {
  free(object);
}

__declspec(dllexport) void fixture_switch_primary(VirtualObject *object) {
  object->primary_vtable = SWITCHED_PRIMARY_VTABLE;
}

/* The fixture provider uses this explicit allowlist as its executable domain. */
__declspec(dllexport) int fixture_is_executable(uintptr_t address) {
  void *candidate = (void *)address;
  return candidate == (void *)&fixture_mixed
    || candidate == (void *)&fixture_member
    || candidate == (void *)&fixture_generated_member
    || candidate == (void *)&fixture_scalar3
    || candidate == (void *)&fixture_bool
    || candidate == (void *)&fixture_enum_widths
    || candidate == (void *)&fixture_pointer_wrapper
    || candidate == (void *)&fixture_pair
    || candidate == (void *)&fixture_callback
    || candidate == (void *)&fixture_nullable_callback
    || candidate == (void *)&fixture_return_callback
    || candidate == (void *)&fixture_register_callback
    || candidate == (void *)&fixture_invoke_registered
    || candidate == (void *)&fixture_unregister_callback
    || candidate == (void *)&fixture_quiesce_callback
    || candidate == (void *)&primary_call
    || candidate == (void *)&secondary_call
    || candidate == (void *)&switched_primary_call;
}

__declspec(dllexport) uintptr_t fixture_mixed_address(void) { return (uintptr_t)&fixture_mixed; }
__declspec(dllexport) uintptr_t fixture_member_address(void) { return (uintptr_t)&fixture_member; }
__declspec(dllexport) uintptr_t fixture_generated_member_address(void) { return (uintptr_t)&fixture_generated_member; }
__declspec(dllexport) uintptr_t fixture_scalar3_address(void) { return (uintptr_t)&fixture_scalar3; }
__declspec(dllexport) uintptr_t fixture_bool_address(void) { return (uintptr_t)&fixture_bool; }
__declspec(dllexport) uintptr_t fixture_pair_address(void) { return (uintptr_t)&fixture_pair; }
__declspec(dllexport) uintptr_t fixture_callback_address(void) { return (uintptr_t)&fixture_callback; }
__declspec(dllexport) uintptr_t fixture_nullable_callback_address(void) { return (uintptr_t)&fixture_nullable_callback; }
__declspec(dllexport) uintptr_t fixture_return_callback_address(void) { return (uintptr_t)&fixture_return_callback; }
__declspec(dllexport) uintptr_t fixture_register_callback_address(void) { return (uintptr_t)&fixture_register_callback; }
__declspec(dllexport) uintptr_t fixture_invoke_registered_address(void) { return (uintptr_t)&fixture_invoke_registered; }
__declspec(dllexport) uintptr_t fixture_unregister_callback_address(void) { return (uintptr_t)&fixture_unregister_callback; }
__declspec(dllexport) uintptr_t fixture_quiesce_callback_address(void) { return (uintptr_t)&fixture_quiesce_callback; }
