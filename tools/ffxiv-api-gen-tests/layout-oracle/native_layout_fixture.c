#include <stddef.h>
#include <stdint.h>

struct __attribute__((packed, aligned(1))) oracle_pack1 { uint8_t prefix; uint64_t value; };
struct __attribute__((packed, aligned(2))) oracle_pack2 { uint8_t prefix; uint64_t value __attribute__((aligned(2))); };
struct __attribute__((packed, aligned(4))) oracle_pack4 { uint8_t prefix; uint64_t value __attribute__((aligned(4))); };
struct oracle_natural { uint8_t prefix; uint64_t value; };
struct oracle_scalars { uint8_t flag; uint16_t character; float number; };
struct oracle_vector4 { float value[4]; };
struct oracle_overlap { union { uint8_t byte; uint64_t pointer; } value; uint8_t extent[8]; };
struct oracle_odd { uint8_t value[3]; };

_Static_assert(sizeof(struct oracle_pack1) == 9, "pack1 extent");
_Static_assert(_Alignof(struct oracle_pack1) == 1, "pack1 alignment");
_Static_assert(offsetof(struct oracle_pack1, value) == 1, "pack1 offset");
_Static_assert(sizeof(struct oracle_pack2) == 10, "pack2 extent");
_Static_assert(_Alignof(struct oracle_pack2) == 2, "pack2 alignment");
_Static_assert(offsetof(struct oracle_pack2, value) == 2, "pack2 offset");
_Static_assert(sizeof(struct oracle_pack4) == 12, "pack4 extent");
_Static_assert(_Alignof(struct oracle_pack4) == 4, "pack4 alignment");
_Static_assert(offsetof(struct oracle_pack4, value) == 4, "pack4 offset");
_Static_assert(sizeof(struct oracle_natural) == 16, "natural extent");
_Static_assert(_Alignof(struct oracle_natural) == 8, "natural alignment");
_Static_assert(sizeof(struct oracle_scalars) == 8, "scalar extent");
_Static_assert(_Alignof(struct oracle_scalars) == 4, "scalar alignment");
_Static_assert(offsetof(struct oracle_scalars, character) == 2, "scalar char offset");
_Static_assert(sizeof(struct oracle_vector4) == 16, "vector extent");
_Static_assert(_Alignof(struct oracle_vector4) == 4, "vector alignment");
_Static_assert(sizeof(struct oracle_overlap) == 16, "overlap extent");
_Static_assert(_Alignof(struct oracle_overlap) == 8, "overlap alignment");
_Static_assert(sizeof(struct oracle_odd) == 3, "odd extent");

int main(void) { return 0; }
