#ifndef ANDROMEDA_FFXIV_NATIVE_H
#define ANDROMEDA_FFXIV_NATIVE_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef AnNativeAddress AnFfxivAddress;
#define ANDROMEDA_FFXIV_BINDING_COUNT 2831u
/* Pass this client-compiled schema to open; do not echo the host's schema. */
static const AnNativeHash ANDROMEDA_FFXIV_SCHEMA = {{ 0x73, 0x1f, 0x09, 0x29, 0x7e, 0xfb, 0x99, 0xde, 0x93, 0x6d, 0xc8, 0x8e, 0x47, 0xe0, 0x36, 0x6f, 0xd6, 0xc8, 0x2f, 0x1e, 0xfa, 0xe2, 0x98, 0xa3, 0x42, 0x14, 0xab, 0x83, 0xb6, 0x84, 0xf2, 0xfb }};
static inline AnNativeValueV1 andromeda_ffxiv_pack_u8(uint8_t value) { AnNativeValueV1 result = { 1u, 0u, value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_i8(int8_t value) { AnNativeValueV1 result = { 2u, 0u, (uint8_t)value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_u16(uint16_t value) { AnNativeValueV1 result = { 3u, 0u, value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_i16(int16_t value) { AnNativeValueV1 result = { 4u, 0u, (uint16_t)value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_u32(uint32_t value) { AnNativeValueV1 result = { 5u, 0u, value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_i32(int32_t value) { AnNativeValueV1 result = { 6u, 0u, (uint32_t)value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_u64(uint64_t value) { AnNativeValueV1 result = { 7u, 0u, value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_i64(int64_t value) { AnNativeValueV1 result = { 8u, 0u, (uint64_t)value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_address(uint64_t value) { AnNativeValueV1 result = { 11u, 0u, value }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_f32(float value) { uint32_t bits; memcpy(&bits, &value, sizeof(bits)); AnNativeValueV1 result = { 9u, 0u, bits }; return result; }
static inline AnNativeValueV1 andromeda_ffxiv_pack_f64(double value) { uint64_t bits; memcpy(&bits, &value, sizeof(bits)); AnNativeValueV1 result = { 10u, 0u, bits }; return result; }
#include "andromeda_ffxiv_native_000.h"
#include "andromeda_ffxiv_native_001.h"
#include "andromeda_ffxiv_native_002.h"
#include "andromeda_ffxiv_native_003.h"
#include "andromeda_ffxiv_native_004.h"
#include "andromeda_ffxiv_native_005.h"
#include "andromeda_ffxiv_native_006.h"
#include "andromeda_ffxiv_native_007.h"
#include "andromeda_ffxiv_native_008.h"
#include "andromeda_ffxiv_native_009.h"
#include "andromeda_ffxiv_native_010.h"
#include "andromeda_ffxiv_native_011.h"
#include "andromeda_ffxiv_native_012.h"
#include "andromeda_ffxiv_native_013.h"
#include "andromeda_ffxiv_native_014.h"
#include "andromeda_ffxiv_native_015.h"
#include "andromeda_ffxiv_native_016.h"
#include "andromeda_ffxiv_native_017.h"
#include "andromeda_ffxiv_native_018.h"
#include "andromeda_ffxiv_native_019.h"
#include "andromeda_ffxiv_native_020.h"
#include "andromeda_ffxiv_native_021.h"
#include "andromeda_ffxiv_native_022.h"
#include "andromeda_ffxiv_native_023.h"
#include "andromeda_ffxiv_native_024.h"
#include "andromeda_ffxiv_native_025.h"
#include "andromeda_ffxiv_native_026.h"
#include "andromeda_ffxiv_native_027.h"
#include "andromeda_ffxiv_native_028.h"
#include "andromeda_ffxiv_native_029.h"
#include "andromeda_ffxiv_native_030.h"
#include "andromeda_ffxiv_native_031.h"
#include "andromeda_ffxiv_native_032.h"
#include "andromeda_ffxiv_native_033.h"
#include "andromeda_ffxiv_native_034.h"
#include "andromeda_ffxiv_native_035.h"
#include "andromeda_ffxiv_native_036.h"
#include "andromeda_ffxiv_native_037.h"
#include "andromeda_ffxiv_native_038.h"
#include "andromeda_ffxiv_native_039.h"
#include "andromeda_ffxiv_native_040.h"
#include "andromeda_ffxiv_native_041.h"
#include "andromeda_ffxiv_native_042.h"
#include "andromeda_ffxiv_native_043.h"
#include "andromeda_ffxiv_native_044.h"
#include "andromeda_ffxiv_native_045.h"
#include "andromeda_ffxiv_native_046.h"
#include "andromeda_ffxiv_native_047.h"
#include "andromeda_ffxiv_native_048.h"
#include "andromeda_ffxiv_native_049.h"
#include "andromeda_ffxiv_native_050.h"
#include "andromeda_ffxiv_native_051.h"
#include "andromeda_ffxiv_native_052.h"
#include "andromeda_ffxiv_native_053.h"
#include "andromeda_ffxiv_native_054.h"
#include "andromeda_ffxiv_native_055.h"
#include "andromeda_ffxiv_native_056.h"
#include "andromeda_ffxiv_native_057.h"
#include "andromeda_ffxiv_native_058.h"
#include "andromeda_ffxiv_native_059.h"
#include "andromeda_ffxiv_native_060.h"
#include "andromeda_ffxiv_native_061.h"
#include "andromeda_ffxiv_native_062.h"
#include "andromeda_ffxiv_native_063.h"
#include "andromeda_ffxiv_native_064.h"
#include "andromeda_ffxiv_native_065.h"
#include "andromeda_ffxiv_native_066.h"
#include "andromeda_ffxiv_native_067.h"
#include "andromeda_ffxiv_native_068.h"
#include "andromeda_ffxiv_native_069.h"
#include "andromeda_ffxiv_native_070.h"
#include "andromeda_ffxiv_native_071.h"
#include "andromeda_ffxiv_native_072.h"
#include "andromeda_ffxiv_native_073.h"
#include "andromeda_ffxiv_native_074.h"
#include "andromeda_ffxiv_native_075.h"
#include "andromeda_ffxiv_native_076.h"
#include "andromeda_ffxiv_native_077.h"
#include "andromeda_ffxiv_native_078.h"
#include "andromeda_ffxiv_native_079.h"
#include "andromeda_ffxiv_native_080.h"
#include "andromeda_ffxiv_native_081.h"
#include "andromeda_ffxiv_native_082.h"
#include "andromeda_ffxiv_native_083.h"
#include "andromeda_ffxiv_native_084.h"
#include "andromeda_ffxiv_native_085.h"
#include "andromeda_ffxiv_native_086.h"
#include "andromeda_ffxiv_native_087.h"
#include "andromeda_ffxiv_native_088.h"
#ifdef __cplusplus
}
#endif
#endif

