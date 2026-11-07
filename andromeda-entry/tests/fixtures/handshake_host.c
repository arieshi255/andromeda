#include <windows.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include "../../../andromeda-common/include/andromeda_startup.h"

_Static_assert(sizeof(AnStartupRequest) == 48, "request size");
_Static_assert(offsetof(AnStartupRequest, process_name) == 16, "span offset");
_Static_assert(offsetof(AnStartupRequest, version) == 32, "version offset");
_Static_assert(sizeof(AnStartupAcknowledgement) == 20, "ack size");
typedef uint32_t (WINAPI *StartupFn)(const AnStartupRequest *, uint32_t, AnStartupAcknowledgement *, uint32_t);
typedef struct { AnStartupStr process_name, version; } LegacyConfig;
typedef bool (WINAPI *LegacyFn)(LegacyConfig);

int main(int argc, char **argv) {
  if (argc != 3) return 2;
  HMODULE dll = LoadLibraryA(argv[1]);
  if (!dll) return 3;
  StartupFn start = (StartupFn)GetProcAddress(dll, "andromeda_startup_v1");
  LegacyFn legacy = (LegacyFn)GetProcAddress(dll, "inject_andromeda_entrypoint");
  if (!start || !legacy) return 4;
  int scenario = atoi(argv[2]);
  uint8_t invalid[] = {0xff};
  AnStartupRequest request = {48, 1, 0, 5, {NULL, 0}, {NULL, 0}};
  AnStartupAcknowledgement ack = {99, 99, 99, 99, 99};
  uint32_t capacity = 48, output_capacity = 20, expected = AN_STARTUP_INVALID;
  const AnStartupRequest *input = &request;
  switch (scenario) {
    case 0: input = NULL; break;
    case 1: capacity = 32; break;
    case 2: request.struct_size = 32; break;
    case 3: request.struct_size = 49; break;
    case 4: request.major = 2; expected = AN_STARTUP_UNSUPPORTED; break;
    case 5: request.minor = 1; expected = AN_STARTUP_UNSUPPORTED; break;
    case 6: request.process_name.len = 1; break;
    case 7: request.version = (AnStartupStr){invalid, 1}; break;
    case 8: request.bootstrap_results = 7; break;
    case 9: output_capacity = 19; break;
    case 10: {
      LegacyConfig old = {{NULL, 1}, {NULL, 0}};
      if (legacy(old)) return 5;
      puts("REAL_PAYLOAD_LEGACY_REJECTION_BODY_DONE");
      return 0;
    }
    default: return 6;
  }
  uint32_t result = start(input, capacity, &ack, output_capacity);
  if (result != expected || ack.payload_results != (scenario == 9 ? 99u : 0u)) return 7;
  printf("REAL_PAYLOAD_HANDSHAKE_BODY_DONE case=%d status=%u ack=%u\n", scenario, result, ack.payload_results);
  return 0;
}
