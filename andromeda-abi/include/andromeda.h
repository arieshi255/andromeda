#ifndef ANDROMEDA_ABI_H
#define ANDROMEDA_ABI_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#if defined(_WIN32)
#  define AN_CALL __cdecl
#  define AN_EXPORT __declspec(dllexport)
#else
#  define AN_CALL
#  define AN_EXPORT
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define AN_ABI_MAJOR UINT32_C(1)
#define AN_ABI_MINOR UINT32_C(0)
#define AN_COMMON_MEMORY "common.memory"
#define AN_COMMON_SCAN "common.scan"
#define AN_GAME_FFXIV_PLAYER "game.ffxiv.player"

typedef int32_t AnStatus;

enum {
    AN_OK = 0,
    AN_STATUS_INVALID_ARGUMENT = -1,
    AN_STATUS_UNSUPPORTED = -2,
    AN_STATUS_VERSION = -3,
    AN_STATUS_BUFFER_TOO_SMALL = -4,
    AN_STATUS_STALE = -5,
    AN_STATUS_REVOKED = -6,
    AN_STATUS_NOT_READY = -7,
    AN_STATUS_NOT_FOUND = -8,
    AN_STATUS_AMBIGUOUS = -9,
    AN_STATUS_PARTIAL = -10,
    AN_STATUS_FAULT = -11
};

typedef struct AnHeader {
    uint32_t struct_size;
    uint32_t major;
    uint32_t minor;
} AnHeader;

typedef struct AnStr {
    const uint8_t *ptr;
    uint64_t len;
} AnStr;

typedef struct AnInterfaceTable {
    AnHeader header;
} AnInterfaceTable;

typedef AnStatus (AN_CALL *AnLogFn)(void *session_context, uint32_t level, AnStr message);
typedef AnStatus (AN_CALL *AnQueryInterfaceFn)(
    void *session_context,
    AnStr name,
    uint32_t requested_major,
    uint32_t min_minor,
    uint32_t min_size,
    const void **out_table);

typedef struct AnHostV1 {
    AnHeader header;
    void *session_context;
    AnLogFn log;
    AnQueryInterfaceFn query_interface;
} AnHostV1;

typedef AnStatus (AN_CALL *AnPluginStartFn)(void *plugin_context, const AnHostV1 *host);
typedef AnStatus (AN_CALL *AnPluginFrameFn)(void *plugin_context, uint64_t frame_token, uint64_t scope_token);
typedef AnStatus (AN_CALL *AnPluginStopFn)(void *plugin_context, uint32_t reason);

typedef struct AnPluginV1 {
    AnHeader header;
    void *plugin_context;
    AnPluginStartFn start;
    AnPluginFrameFn frame;
    AnPluginStopFn stop;
} AnPluginV1;

/* Runtime metadata is host-resident and its strings remain valid for the host session. */
typedef struct AnRuntimeV1 {
    AnHeader header;
    uint64_t session_id;
    uint32_t architecture;
    uint32_t reserved;
    AnStr game_fingerprint;
    AnStr human_version;
} AnRuntimeV1;

typedef struct AnMemoryRegionV1 {
    AnHeader header;
    uint64_t base;
    uint64_t size;
    uint32_t protection;
    uint32_t state;
    uint32_t kind;
    uint32_t reserved;
} AnMemoryRegionV1;

typedef struct AnModuleV1 {
    AnHeader header;
    uint64_t handle;
    uint64_t generation;
    uint64_t base;
    uint64_t size;
    uint32_t timestamp;
    uint32_t machine;
    uint8_t sha256[32];
} AnModuleV1;

typedef AnStatus (AN_CALL *AnMemoryQueryFn)(
    void *session_context,
    uint64_t address,
    AnMemoryRegionV1 *out_region,
    uint32_t out_capacity);
typedef AnStatus (AN_CALL *AnMemoryReadFn)(
    void *session_context,
    uint64_t address,
    uint8_t *buffer,
    uint64_t len,
    uint64_t *out_transferred);
typedef AnStatus (AN_CALL *AnMemoryWriteFn)(
    void *session_context,
    uint64_t address,
    const uint8_t *buffer,
    uint64_t len,
    uint64_t *out_transferred);

typedef struct AnMemoryV1 {
    AnHeader header;
    AnMemoryQueryFn query;
    AnMemoryReadFn read;
    AnMemoryWriteFn write;
} AnMemoryV1;

typedef AnStatus (AN_CALL *AnModuleOpenFn)(
    void *session_context,
    AnStr name,
    AnModuleV1 *out_module,
    uint32_t out_capacity);
typedef AnStatus (AN_CALL *AnModuleCloseFn)(void *session_context, uint64_t handle, uint64_t generation);
typedef AnStatus (AN_CALL *AnScanFn)(
    void *session_context,
    uint64_t handle,
    uint64_t generation,
    uint64_t start_offset,
    uint64_t length,
    const uint8_t *pattern,
    const uint8_t *mask,
    uint32_t pattern_len,
    uint32_t expected_count,
    uint64_t *results,
    uint32_t capacity,
    uint32_t *out_count);

typedef struct AnScanV1 {
    AnHeader header;
    AnModuleOpenFn module_open;
    AnModuleCloseFn module_close;
    AnScanFn scan;
} AnScanV1;

enum {
    AN_FFXIV_PLAYER_FLAG_BEST_EFFORT = UINT32_C(1)
};

typedef struct AnFfxivPlayerSnapshotV1 {
    AnHeader header;
    uint64_t sampled_at_ns;
    uint64_t sequence;
    uint64_t module_generation;
    uint32_t entity_id;
    uint32_t health;
    uint32_t max_health;
    uint32_t mana;
    uint32_t max_mana;
    uint16_t current_world;
    uint16_t home_world;
    uint8_t class_job;
    uint8_t level;
    uint8_t reserved[2];
    uint32_t flags;
    uint32_t name_len;
    uint8_t name_utf8[64];
} AnFfxivPlayerSnapshotV1;

typedef AnStatus (AN_CALL *AnFfxivPlayerSnapshotFn)(
    void *session_context,
    AnFfxivPlayerSnapshotV1 *output,
    uint32_t out_capacity);

typedef struct AnFfxivPlayerV1 {
    AnHeader header;
    AnFfxivPlayerSnapshotFn snapshot;
} AnFfxivPlayerV1;

typedef AnStatus (AN_CALL *AnUiScopeFn)(uint64_t frame_token, uint64_t scope_token, void *user);
typedef AnStatus (AN_CALL *AnUiPanelFn)(
    uint64_t frame_token,
    uint64_t scope_token,
    uint64_t id,
    AnStr title,
    AnUiScopeFn body,
    void *user);
typedef AnStatus (AN_CALL *AnUiLabelFn)(uint64_t frame_token, uint64_t scope_token, AnStr text);
typedef AnStatus (AN_CALL *AnUiButtonFn)(
    uint64_t frame_token,
    uint64_t scope_token,
    uint64_t id,
    AnStr text,
    uint8_t *clicked);
typedef AnStatus (AN_CALL *AnUiCheckboxFn)(
    uint64_t frame_token,
    uint64_t scope_token,
    uint64_t id,
    AnStr text,
    uint8_t *value);
typedef AnStatus (AN_CALL *AnUiSliderF32Fn)(
    uint64_t frame_token,
    uint64_t scope_token,
    uint64_t id,
    AnStr text,
    float *value,
    float min,
    float max);

typedef struct AnUiV1 {
    AnHeader header;
    AnUiPanelFn panel;
    AnUiLabelFn label;
    AnUiButtonFn button;
    AnUiCheckboxFn checkbox;
    AnUiSliderF32Fn slider_f32;
} AnUiV1;

/*
 * Prefix helpers read only struct_size before validating the complete header.
 * `available` is the caller-provided readable capacity. No packed layout is used.
 */
static inline int an_field_present(uint32_t struct_size, size_t offset, size_t field_size)
{
    if (offset > UINT32_MAX || field_size > UINT32_MAX) {
        return 0;
    }
    return (uint32_t)offset <= struct_size && (uint32_t)field_size <= struct_size - (uint32_t)offset;
}

static inline uint32_t an_header_prefix_size(const AnHeader *header, uint32_t available)
{
    uint32_t declared_size;
    if (header == NULL || available < sizeof(uint32_t)) {
        return 0;
    }
    memcpy(&declared_size, header, sizeof(declared_size));
    if (declared_size < sizeof(AnHeader) || declared_size > available) {
        return 0;
    }
    return declared_size;
}

static inline int an_header_matches(
    const AnHeader *header,
    uint32_t available,
    uint32_t expected_major,
    uint32_t minimum_minor)
{
    uint32_t declared_size = an_header_prefix_size(header, available);
    if (declared_size == 0 || !an_field_present(declared_size, 0, sizeof(AnHeader))) {
        return 0;
    }
    return header->major == expected_major && header->minor >= minimum_minor;
}

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(
    uint32_t requested_major,
    const AnHeader *host,
    void *out_plugin,
    uint32_t capacity);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ANDROMEDA_ABI_H */
