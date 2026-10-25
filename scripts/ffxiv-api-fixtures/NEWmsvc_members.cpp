#include <stdint.h>

struct Small {
  uint16_t a;
  uint16_t b;
};

struct Large {
  uint32_t a;
  uint32_t b;
  uint32_t c;
};

struct Fixture {
  uint32_t value;

  Fixture() : value(10) {}

  __declspec(noinline) Small small_member(Small input) {
    return Small{static_cast<uint16_t>(input.a + value), static_cast<uint16_t>(input.b + value + 11)};
  }

  __declspec(noinline) Large large_member(Large input) {
    return Large{input.a + value + 90, input.b + value + 190, input.c + value + 290};
  }

  __declspec(noinline) virtual Large virtual_large() {
    return Large{value + 491, value + 592, value + 693};
  }
};

static Fixture GLOBAL_FIXTURE;

// These thunks are C-linkage entry points for the generated wrapper. Their
// bodies call real C++ members; the member return ABI itself is independently
// checked from clang's MSVC-target LLVM IR by the fixture script.
extern "C" __declspec(dllexport) void fixture_small_member(Fixture *self, Small *out, Small input) {
  *out = self->small_member(input);
}

extern "C" __declspec(dllexport) void fixture_large_member(Fixture *self, Large *out, Large input) {
  *out = self->large_member(input);
}

extern "C" __declspec(dllexport) void fixture_free_large(Large *out, Large input) {
  *out = Large{input.a + 1000, input.b + 2000, input.c + 3000};
}

extern "C" __declspec(dllexport) Fixture *fixture_object() {
  return &GLOBAL_FIXTURE;
}

extern "C" __declspec(dllexport) uintptr_t fixture_small_member_address() {
  return reinterpret_cast<uintptr_t>(&fixture_small_member);
}

extern "C" __declspec(dllexport) uintptr_t fixture_large_member_address() {
  return reinterpret_cast<uintptr_t>(&fixture_large_member);
}

extern "C" __declspec(dllexport) uintptr_t fixture_free_large_address() {
  return reinterpret_cast<uintptr_t>(&fixture_free_large);
}
