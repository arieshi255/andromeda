#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "andromeda.h"

#if defined(_WIN32)
#include <windows.h>
typedef HMODULE AnModule;
static AnModule load_module(const char *path) { return LoadLibraryA(path); }
static void *load_symbol(AnModule module, const char *name) { return (void *)GetProcAddress(module, name); }
#else
#include <dlfcn.h>
typedef void *AnModule;
static AnModule load_module(const char *path) { return dlopen(path, RTLD_NOW | RTLD_LOCAL); }
static void *load_symbol(AnModule module, const char *name) { return dlsym(module, name); }
#endif

typedef int32_t (AN_CALL *AnEntryFn)(uint32_t, const AnHeader *, void *, uint32_t);

static uint32_t g_panels;
static uint32_t g_labels;
static uint32_t g_buttons;
static uint32_t g_logs;
static int g_common_enabled;
static int g_fail_for_plugin;
static int g_module_closed;

static uint64_t host_module_base(void)
{
#if defined(_WIN32)
    return (uint64_t)(uintptr_t)GetModuleHandleA(NULL);
#else
    return UINT64_C(0);
#endif
}

static AnStatus AN_CALL memory_query(void *context, uint64_t address, AnMemoryRegionV1 *output, uint32_t capacity)
{
    (void)context;
    (void)address;
    if (output == NULL || capacity < sizeof(*output)) {
        return AN_STATUS_BUFFER_TOO_SMALL;
    }
    memset(output, 0, sizeof(*output));
    output->header = (AnHeader){ sizeof(*output), AN_ABI_MAJOR, AN_ABI_MINOR };
    output->base = address;
    output->size = UINT64_C(8);
    output->protection = UINT32_C(4);
    output->state = UINT32_C(0x1000);
    output->kind = UINT32_C(0x20000);
    return AN_OK;
}

static AnStatus AN_CALL memory_read(void *context, uint64_t address, uint8_t *buffer, uint64_t len, uint64_t *transferred)
{
    (void)context;
    if (transferred == NULL || (len != 0 && buffer == NULL)) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    *transferred = 0;
    if (g_fail_for_plugin) {
        return AN_STATUS_FAULT;
    }
    memcpy(buffer, (const void *)(uintptr_t)address, (size_t)len);
    *transferred = len;
    return AN_OK;
}

static AnStatus AN_CALL memory_write(
    void *context,
    uint64_t address,
    const uint8_t *buffer,
    uint64_t len,
    uint64_t *transferred)
{
    (void)context;
    if (transferred == NULL || (len != 0 && buffer == NULL)) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    *transferred = 0;
    memcpy((void *)(uintptr_t)address, buffer, (size_t)len);
    *transferred = len;
    return AN_OK;
}

static AnStatus AN_CALL module_open(void *context, AnStr name, AnModuleV1 *output, uint32_t capacity)
{
    uint64_t base;
    (void)context;
    (void)name;
    if (output == NULL || capacity < sizeof(*output)) {
        return AN_STATUS_BUFFER_TOO_SMALL;
    }
    base = host_module_base();
    if (base == 0) {
        return AN_STATUS_NOT_FOUND;
    }
    memset(output, 0, sizeof(*output));
    output->header = (AnHeader){ sizeof(*output), AN_ABI_MAJOR, AN_ABI_MINOR };
    output->handle = base;
    output->generation = UINT64_C(1);
    output->base = base;
    output->size = UINT64_C(0x100000);
    output->machine = UINT32_C(0x8664);
    g_module_closed = 0;
    return AN_OK;
}

static AnStatus AN_CALL module_close(void *context, uint64_t handle, uint64_t generation)
{
    (void)context;
    (void)handle;
    (void)generation;
    if (g_module_closed) {
        return AN_STATUS_STALE;
    }
    g_module_closed = 1;
    return AN_OK;
}

static AnStatus AN_CALL scan_module(
    void *context,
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
    uint32_t *out_count)
{
    (void)context;
    (void)generation;
    (void)start_offset;
    (void)length;
    (void)pattern;
    (void)mask;
    (void)pattern_len;
    if (out_count == NULL || results == NULL || capacity < 1 || expected_count != 1) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    *out_count = 0;
    if (g_fail_for_plugin) {
        return AN_STATUS_NOT_FOUND;
    }
    results[0] = handle;
    *out_count = 1;
    return AN_OK;
}

static const AnMemoryV1 MEMORY = {
    { sizeof(AnMemoryV1), AN_ABI_MAJOR, AN_ABI_MINOR },
    memory_query,
    memory_read,
    memory_write
};

static const AnScanV1 SCAN = {
    { sizeof(AnScanV1), AN_ABI_MAJOR, AN_ABI_MINOR },
    module_open,
    module_close,
    scan_module
};

static AnStatus AN_CALL log_message(void *context, uint32_t level, AnStr message)
{
    (void)context;
    (void)level;
    ++g_logs;
    printf("host-log[%u]: %.*s\n", level, (int)message.len, message.ptr == NULL ? "" : (const char *)message.ptr);
    return AN_OK;
}

static AnStatus AN_CALL panel(
    uint64_t frame,
    uint64_t scope,
    uint64_t id,
    AnStr title,
    AnUiScopeFn body,
    void *user)
{
    (void)id;
    (void)title;
    ++g_panels;
    return body(frame, scope + 1, user);
}

static AnStatus AN_CALL label(uint64_t frame, uint64_t scope, AnStr text)
{
    (void)frame;
    (void)scope;
    (void)text;
    ++g_labels;
    return AN_OK;
}

static AnStatus AN_CALL button(uint64_t frame, uint64_t scope, uint64_t id, AnStr text, uint8_t *clicked)
{
    (void)frame;
    (void)scope;
    (void)id;
    (void)text;
    if (clicked == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    ++g_buttons;
    *clicked = 1;
    return AN_OK;
}

static AnStatus AN_CALL checkbox(uint64_t frame, uint64_t scope, uint64_t id, AnStr text, uint8_t *value)
{
    (void)frame;
    (void)scope;
    (void)id;
    (void)text;
    if (value == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    *value = 1;
    return AN_OK;
}

static AnStatus AN_CALL slider(
    uint64_t frame,
    uint64_t scope,
    uint64_t id,
    AnStr text,
    float *value,
    float min,
    float max)
{
    (void)frame;
    (void)scope;
    (void)id;
    (void)text;
    if (value == NULL || min > max) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    *value = 0.75f;
    return AN_OK;
}

static AnStatus AN_CALL panel_ex(uint64_t frame, uint64_t scope, uint64_t id, AnStr title,
    uint32_t options, uint8_t *open, AnUiScopeFn body, void *user, AnUiCloseFn on_close, void *close_user)
{
    (void)on_close;
    (void)close_user;
    if (open == NULL || *open > 1 || (options & ~(AN_UI_WINDOW_NO_CLOSE_BUTTON | AN_UI_WINDOW_NO_TITLE_BAR)))
        return AN_STATUS_INVALID_ARGUMENT;
    return *open ? panel(frame, scope, id, title, body, user) : AN_OK;
}

static const AnUiV1 UI = {
    { sizeof(AnUiV1), AN_ABI_MAJOR, UINT32_C(1) },
    panel,
    label,
    button,
    checkbox,
    slider,
    panel_ex,
    NULL /* input_text is an optional, unsupported field in this fixture. */
};

static int canary_is_unchanged(const uint8_t *bytes, size_t count)
{
    size_t index;
    for (index = 0; index < count; ++index) {
        if (bytes[index] != UINT8_C(0xa5)) {
            return 0;
        }
    }
    return 1;
}

static AnStatus AN_CALL query_interface(
    void *context,
    AnStr name,
    uint32_t requested_major,
    uint32_t min_minor,
    uint32_t min_size,
    const void **out_table)
{
    (void)context;
    if (out_table == NULL || requested_major != AN_ABI_MAJOR || name.ptr == NULL ||
        name.len != strlen("ui.immediate") ||
        min_size > sizeof(UI) ||
        memcmp(name.ptr, "ui.immediate", name.len) != 0) {
        if (g_common_enabled && out_table != NULL && min_minor <= MEMORY.header.minor &&
            name.len == strlen("common.memory") && memcmp(name.ptr, "common.memory", name.len) == 0 &&
            min_size <= sizeof(MEMORY)) {
            *out_table = &MEMORY;
            return AN_OK;
        }
        if (g_common_enabled && out_table != NULL && min_minor <= SCAN.header.minor &&
            name.len == strlen("common.scan") && memcmp(name.ptr, "common.scan", name.len) == 0 &&
            min_size <= sizeof(SCAN)) {
            *out_table = &SCAN;
            return AN_OK;
        }
        return AN_STATUS_NOT_FOUND;
    }
    if (min_minor > UI.header.minor) {
        return AN_STATUS_NOT_FOUND;
    }
    *out_table = &UI;
    return AN_OK;
}

static int run_plugin(const char *path)
{
    AnModule module = load_module(path);
    AnEntryFn entry;
    struct HostWithTail {
        AnHostV1 table;
        uint8_t reserved[8];
    } host_storage = {
        {
            { sizeof(struct HostWithTail), AN_ABI_MAJOR, AN_ABI_MINOR },
            NULL,
            log_message,
            query_interface
        },
        { 0 }
    };
    AnHostV1 *host = &host_storage.table;
    AnPluginV1 plugin;
    AnHeader short_host_header = { sizeof(AnHeader) - 1, AN_ABI_MAJOR, AN_ABI_MINOR };
    uint8_t canary[sizeof(AnPluginV1)];
    AnStatus status;
    AnStatus start_status;
    AnStatus frame_status;
    AnStatus stop_status;
    if (module == NULL) {
        fprintf(stderr, "cannot load %s\n", path);
        return 1;
    }
    g_common_enabled = getenv("ANDROMEDA_ENABLE_COMMON_STUBS") != NULL;
    g_fail_for_plugin = strstr(path, "rust") != NULL && getenv("ANDROMEDA_FAIL_RUST_PROBE") != NULL;
    entry = (AnEntryFn)load_symbol(module, "andromeda_plugin_entry");
    if (entry == NULL) {
        fprintf(stderr, "missing entry export in %s\n", path);
        return 1;
    }
    memset(canary, UINT8_C(0xa5), sizeof(canary));
    if (entry(AN_ABI_MAJOR + 1, &host->header, canary, sizeof(canary)) != AN_STATUS_VERSION ||
        !canary_is_unchanged(canary, sizeof(canary))) {
        fprintf(stderr, "major rejection wrote output for %s\n", path);
        return 1;
    }
    if (entry(AN_ABI_MAJOR, &host->header, canary, sizeof(canary) - 1) != AN_STATUS_BUFFER_TOO_SMALL ||
        !canary_is_unchanged(canary, sizeof(canary))) {
        fprintf(stderr, "capacity rejection wrote output for %s\n", path);
        return 1;
    }
    if (entry(AN_ABI_MAJOR, &short_host_header, canary, sizeof(canary)) != AN_STATUS_VERSION ||
        !canary_is_unchanged(canary, sizeof(canary))) {
        fprintf(stderr, "prefix rejection wrote output for %s\n", path);
        return 1;
    }
    memset(&plugin, 0, sizeof(plugin));
    status = entry(AN_ABI_MAJOR, &host->header, &plugin, sizeof(plugin));
    if (status != AN_OK || plugin.start == NULL || plugin.frame == NULL || plugin.stop == NULL) {
        fprintf(stderr, "entry negotiation failed for %s: %d\n", path, status);
        return 1;
    }
    g_panels = 0;
    g_labels = 0;
    g_buttons = 0;
    g_logs = 0;
    start_status = plugin.start(plugin.plugin_context, host);
    frame_status = start_status == AN_OK
        ? plugin.frame(plugin.plugin_context, UINT64_C(11), UINT64_C(20))
        : AN_STATUS_NOT_READY;
    stop_status = plugin.stop(plugin.plugin_context, 0);
    if (start_status != AN_OK || frame_status != AN_OK || stop_status != AN_OK ||
        g_panels == 0 || g_labels == 0 || g_buttons == 0) {
        fprintf(stderr, "callback behavior failed for %s: start=%d frame=%d stop=%d\n",
                path, start_status, frame_status, stop_status);
        return 1;
    }
    printf("cross-language plugin passed: %s (panels=%u labels=%u buttons=%u logs=%u)\n",
           path, g_panels, g_labels, g_buttons, g_logs);
    return 0;
}

int main(int argc, char **argv)
{
    int result;
    if (argc != 3) {
        fprintf(stderr, "usage: %s C_PLUGIN RUST_PLUGIN\n", argv[0]);
        return 2;
    }
    if (getenv("ANDROMEDA_SKIP_C_PLUGIN") == NULL) {
        result = run_plugin(argv[1]);
        if (result != 0) {
            return result;
        }
    }
    return run_plugin(argv[2]);
}
