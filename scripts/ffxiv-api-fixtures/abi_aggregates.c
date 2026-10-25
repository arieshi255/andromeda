#include <stdint.h>

struct Fixture {
  uint32_t value;
};

struct Small {
  uint16_t a;
  uint16_t b;
};

struct Large {
  uint32_t a;
  uint32_t b;
  uint32_t c;
};

struct Mode {
  uint8_t value;
};

typedef void (*LargeCallback)(struct Large *out, uint32_t value);

__declspec(dllexport) struct Small abi_small(struct Fixture *self, struct Small value) {
  value.a = (uint16_t)(value.a + self->value);
  value.b = (uint16_t)(value.b + self->value + 11);
  return value;
}

__declspec(dllexport) struct Small abi_small_free(struct Small value) {
  value.a = (uint16_t)(value.a + 10);
  value.b = (uint16_t)(value.b + 21);
  return value;
}

__declspec(dllexport) struct Large abi_large(struct Fixture *self, struct Large value) {
  value.a += self->value + 90;
  value.b += self->value + 190;
  value.c += self->value + 290;
  return value;
}

__declspec(dllexport) uint8_t abi_mode(struct Fixture *self, struct Mode value) {
  (void)self;
  return (uint8_t)(value.value + 2);
}

__declspec(dllexport) uint64_t abi_mixed(struct Fixture *self, uint32_t integer, float real, uint64_t tail) {
  return (uint64_t)self->value + integer + (uint64_t)real + tail;
}

__declspec(dllexport) uint8_t abi_callback(struct Fixture *self, LargeCallback callback) {
  if (!callback) {
    return 0;
  }
  struct Large result = {0, 0, 0};
  callback(&result, self->value);
  return (uint8_t)(result.a + result.b + result.c);
}
