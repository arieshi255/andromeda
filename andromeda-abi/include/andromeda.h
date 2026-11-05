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

/** @file
 * @brief Dependency-free, versioned C ABI shared by the host and plugins.
 *
 * The ABI uses natural C alignment, caller-provided capacities, borrowed
 * pointer-and-length values, and status returns.  It does not transfer
 * allocation, ownership, or exception/unwind behavior across the boundary.
 */

#define AN_ABI_MAJOR UINT32_C(1)
#define AN_ABI_MINOR UINT32_C(0)
#define AN_COMMON_MEMORY "common.memory"
#define AN_COMMON_SCAN "common.scan"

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

/**
 * @brief Version and initialized-prefix descriptor for an extensible value or table.
 *
 * `struct_size` is the number of bytes actually initialized, including this
 * header, and is bounded by the caller's capacity for output values.  A
 * consumer may read only fields whose complete extent is within that prefix.
 * `major` changes incompatibly; additive fields use a larger `minor` within
 * the same major.  The ABI uses this prefix rule rather than packed layouts.
 */
typedef struct AnHeader {
    uint32_t struct_size;
    uint32_t major;
    uint32_t minor;
} AnHeader;

/**
 * @brief Borrowed byte span used for textual ABI values.
 *
 * Where a contract requires text, the bytes are UTF-8 and are not
 * NUL-terminated.  `ptr` may be null only when `len` is zero; a non-zero
 * length with a null pointer is invalid.  The span is borrowed for the
 * duration of the call unless its containing field explicitly documents a
 * longer host-session lifetime; consumers must copy data they retain.
 */
typedef struct AnStr {
    const uint8_t *ptr;
    uint64_t len;
} AnStr;

typedef struct AnInterfaceTable {
    AnHeader header;
} AnInterfaceTable;

/** @brief Log a borrowed message through the host session. */
typedef AnStatus (AN_CALL *AnLogFn)(void *session_context, uint32_t level, AnStr message);

/**
 * @brief Query an immutable, host-owned interface table for this session.
 * @param session_context Host-owned opaque session context.
 * @param name Exact UTF-8 interface namespace, borrowed for this call.
 * @param requested_major Required interface major.
 * @param min_minor Minimum compatible interface minor.
 * @param min_size Minimum table prefix size the caller will use.
 * @param[out] out_table Receives a host-owned table pointer on success.
 * @return `AN_OK` and a valid host-session table, or a status describing why
 *         the requested interface is unavailable or invalid.
 */
typedef AnStatus (AN_CALL *AnQueryInterfaceFn)(
    void *session_context,
    AnStr name,
    uint32_t requested_major,
    uint32_t min_minor,
    uint32_t min_size,
    const void **out_table);

/**
 * @brief Immutable host services and the session context supplied to a plugin.
 *
 * The table and `session_context` belong to the host and remain valid for the
 * host session, including while a plugin is disabled, subject to the normal
 * session/revocation checks.  The table grants no ownership; returned
 * interface tables are likewise host-resident and must not be freed.
 */
typedef struct AnHostV1 {
    AnHeader header;
    void *session_context;
    AnLogFn log;
    AnQueryInterfaceFn query_interface;
} AnHostV1;

/**
 * @brief Start a plugin on the host-selected render callback thread.
 * @param plugin_context Plugin-owned context returned to each plugin callback.
 * @param host Host table borrowed for the host session.
 * The serialized callback thread may change over the plugin lifetime; this
 * ABI does not provide a stable-thread or TLS-state guarantee.
 * @return `AN_OK` to activate the plugin; any other status prevents normal
 *         activation and is handled as a plugin failure by the host.
 */
typedef AnStatus (AN_CALL *AnPluginStartFn)(void *plugin_context, const AnHostV1 *host);

/**
 * @brief Deliver one serialized frame callback on the host-selected render thread.
 * @param plugin_context Plugin-owned context.
 * @param frame_token Opaque token valid only for the current frame callback.
 * @param scope_token Opaque UI scope token valid only for its documented scope.
 * The serialized callback thread may change between callbacks.
 * @return `AN_OK` on successful callback completion; a non-OK result is a
 *         callback failure handled by the host.
 */
typedef AnStatus (AN_CALL *AnPluginFrameFn)(void *plugin_context, uint64_t frame_token, uint64_t scope_token);

/**
 * @brief Request cooperative plugin stop on the host-selected render callback thread.
 * @param plugin_context Plugin-owned context.
 * @param reason Host-defined stop reason.
 * The serialized callback thread may change over the plugin lifetime.
 * @return Status from the plugin's bounded stop callback.
 */
typedef AnStatus (AN_CALL *AnPluginStopFn)(void *plugin_context, uint32_t reason);

/**
 * @brief Plugin callbacks and plugin-owned context returned by entry negotiation.
 *
 * `start`, `frame`, and normal `stop` are serialized and may be delivered on
 * different host-selected render callback threads over the plugin lifetime;
 * they are not invoked while a host lock is held.  Plugins relying on a
 * stable callback thread or thread-local persistent state retain that legacy
 * compatibility caveat, but new plugin state must not require initialization
 * on one old thread.  Plugin-owned state and callback userdata must support
 * serialized callbacks on different OS threads; affine resources must not be
 * used or destroyed incompatibly with those handoffs.  Invalid use may be
 * undefined behavior; the host does not detect or repair it, and this ABI does
 * not make existing unsafe legacy binaries safe.  Stop is cooperative: the
 * host does not preempt plugin workers.  A successfully loaded plugin DLL
 * remains resident until process termination; normal stop disables callbacks
 * but does not unload the DLL or free plugin code.
 */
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
/**
 * @brief Edit a caller-owned, bounded UTF-8 byte buffer.
 *
 * `*len` is the input and output byte length. `capacity` is the complete
 * caller-owned byte capacity and must be large enough for the initial value;
 * it is also the hard output bound. The host writes `*changed` as zero when
 * the value did not change and one only after committing a complete UTF-8
 * value. On an error, the host does not modify the buffer, length, or flag.
 */
typedef AnStatus (AN_CALL *AnUiInputTextFn)(
    uint64_t frame_token, uint64_t scope_token, uint64_t id, AnStr label,
    uint8_t *bytes, uint32_t *len, uint32_t capacity, uint8_t *changed);
typedef AnStatus (AN_CALL *AnUiCloseFn)(uint64_t frame_token, uint64_t scope_token, void *user);
typedef AnStatus (AN_CALL *AnUiPanelExFn)(
    uint64_t frame_token, uint64_t scope_token, uint64_t id, AnStr title,
    uint32_t options, uint8_t *is_open, AnUiScopeFn body, void *user,
    AnUiCloseFn on_close, void *close_user);
#define AN_UI_WINDOW_NO_CLOSE_BUTTON 1u
#define AN_UI_WINDOW_NO_TITLE_BAR 2u

typedef struct AnUiV1 {
    AnHeader header;
    AnUiPanelFn panel;
    AnUiLabelFn label;
    AnUiButtonFn button;
    AnUiCheckboxFn checkbox;
    AnUiSliderF32Fn slider_f32;
    AnUiPanelExFn panel_ex;
    /* Additive nullable field; callers must use an initialized-prefix check. */
    AnUiInputTextFn input_text;
} AnUiV1;

/**
 * @brief Test whether a complete field is present in an initialized prefix.
 * @param struct_size Initialized byte capacity declared by an `AnHeader`.
 * @param offset Byte offset of the field within the containing value.
 * @param field_size Complete size of the field.
 * @return Non-zero when the field fits wholly in the prefix; zero otherwise.
 */
static inline int an_field_present(uint32_t struct_size, size_t offset, size_t field_size)
{
    if (offset > UINT32_MAX || field_size > UINT32_MAX) {
        return 0;
    }
    return (uint32_t)offset <= struct_size && (uint32_t)field_size <= struct_size - (uint32_t)offset;
}

/**
 * @brief Validate and return an advertised header prefix size.
 * @param header Pointer to readable header storage.
 * @param available Caller-provided readable byte capacity, not `sizeof` of a
 *        possibly larger local object.
 * @return The declared prefix size when it is a complete header within
 *         `available`, or zero when the prefix is invalid.
 */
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

/**
 * @brief Validate a header prefix and compatible major/minor version.
 * @param header Pointer to readable header storage.
 * @param available Caller-provided readable byte capacity.
 * @param expected_major Required major version.
 * @param minimum_minor Minimum accepted minor version.
 * @return Non-zero when the complete header is readable and compatible.
 */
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

/**
 * @brief Negotiate the plugin descriptor into caller-owned storage.
 * @param requested_major Plugin ABI major requested by the host.
 * @param host Caller-owned readable host descriptor prefix.
 * @param[out] out_plugin Caller-owned storage for a complete `AnPluginV1`
 *        prefix; no bytes beyond `capacity` are written.
 * @param capacity Available bytes in `out_plugin`.
 * @return `AN_OK` on a complete compatible descriptor, or a canonical
 *         `AnStatus` such as `AN_STATUS_VERSION` or
 *         `AN_STATUS_BUFFER_TOO_SMALL`.
 */
AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(
    uint32_t requested_major,
    const AnHeader *host,
    void *out_plugin,
    uint32_t capacity);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ANDROMEDA_ABI_H */
