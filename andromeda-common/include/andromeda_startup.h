#ifndef ANDROMEDA_STARTUP_H
#define ANDROMEDA_STARTUP_H
#include <stdint.h>
#include <stddef.h>

/* Natural x64 C layout. All storage is borrowed for the duration of the call.
 * Capacities describe actual accessible bytes. No allocation crosses the ABI.
 * See docs/design/startup-handshake.md for version and prefix rules. */
typedef struct { const uint8_t *ptr; size_t len; } AnStartupStr;
typedef struct {
    uint32_t struct_size, major, minor, bootstrap_results;
    AnStartupStr process_name, version;
} AnStartupRequest;
typedef struct {
    uint32_t struct_size, major, minor, bootstrap_results, payload_results;
} AnStartupAcknowledgement;
#define AN_STARTUP_MAJOR 1u
#define AN_STARTUP_MINOR 0u
#define AN_STARTUP_GATE_COMPLETE 1u
#define AN_STARTUP_PLAN_INSTALLED 2u
#define AN_STARTUP_PLAN_NOT_APPLICABLE 4u
#define AN_STARTUP_STRINGS_COPIED 1u
#define AN_STARTUP_PAYLOAD_READY 2u
#define AN_STARTUP_OK 0u
#define AN_STARTUP_INVALID 1u
#define AN_STARTUP_UNSUPPORTED 2u
#define AN_STARTUP_FAILED 3u
#endif
