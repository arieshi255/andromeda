#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "andromeda.h"

static const AnHostV1 *g_host;
static const AnUiV1 *g_ui;
static void *g_plugin_context;
static uint8_t g_checked;
static uint8_t g_enabled;
static float g_slider = 0.5f;
static uint32_t g_successful_frames;

static AnStr an_literal(const char *text);

static AnStatus read_exact(const AnMemoryV1 *memory, void *context, uint64_t address, uint8_t *buffer, uint64_t length)
{
    uint64_t transferred = 0;
    AnStatus status = memory->read(context, address, buffer, length, &transferred);
    if (status != AN_OK) {
        return status;
    }
    return transferred == length ? AN_OK : AN_STATUS_FAULT;
}

static AnStatus write_exact(const AnMemoryV1 *memory, void *context, uint64_t address, const uint8_t *buffer, uint64_t length)
{
    uint64_t transferred = 0;
    AnStatus status = memory->write(context, address, buffer, length, &transferred);
    if (status != AN_OK) {
        return status;
    }
    return transferred == length ? AN_OK : AN_STATUS_FAULT;
}

static AnStatus exercise_memory(const AnHostV1 *host, const AnMemoryV1 *memory)
{
    uint8_t sentinel[8] = {0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48};
    uint8_t original[sizeof(sentinel)];
    uint8_t changed[sizeof(sentinel)];
    uint8_t observed[sizeof(sentinel)];
    uint64_t address = (uint64_t)(uintptr_t)sentinel;
    AnStatus status;

    if (memory->read == NULL || memory->write == NULL) {
        return AN_STATUS_UNSUPPORTED;
    }
    status = read_exact(memory, host->session_context, address, original, sizeof(original));
    if (status != AN_OK || memcmp(original, sentinel, sizeof(original)) != 0) {
        return status == AN_OK ? AN_STATUS_FAULT : status;
    }
    memcpy(changed, original, sizeof(changed));
    changed[0] ^= 0x5a;
    changed[7] ^= 0xa5;
    status = write_exact(memory, host->session_context, address, changed, sizeof(changed));
    if (status == AN_OK) {
        status = read_exact(memory, host->session_context, address, observed, sizeof(observed));
    }
    if (status == AN_OK && memcmp(observed, changed, sizeof(observed)) != 0) {
        status = AN_STATUS_FAULT;
    }
    /* Restore the plugin-owned bytes even when validation failed. */
    if (write_exact(memory, host->session_context, address, original, sizeof(original)) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    if (status == AN_OK) {
        status = read_exact(memory, host->session_context, address, observed, sizeof(observed));
        if (status == AN_OK && memcmp(observed, original, sizeof(observed)) != 0) {
            status = AN_STATUS_FAULT;
        }
    }
    return status;
}

static AnStatus exercise_scan(const AnHostV1 *host, const AnMemoryV1 *memory, const AnScanV1 *scan)
{
    AnModuleV1 module;
    uint8_t dos_header[64];
    const uint8_t pattern[2] = {'M', 'Z'};
    const uint8_t mask[2] = {1, 1};
    uint64_t results[1] = {0};
    uint32_t count = 0;
    AnStatus status;
    AnStatus close_status;

    if (memory->read == NULL || scan->module_open == NULL || scan->module_close == NULL || scan->scan == NULL) {
        return AN_STATUS_UNSUPPORTED;
    }
    memset(&module, 0, sizeof(module));
    status = scan->module_open(host->session_context, (AnStr){NULL, 0}, &module, sizeof(module));
    if (status != AN_OK) {
        return status;
    }
    status = read_exact(memory, host->session_context, module.base, dos_header, sizeof(dos_header));
    if (status == AN_OK && (dos_header[0] != 'M' || dos_header[1] != 'Z')) {
        status = AN_STATUS_FAULT;
    }
    if (status == AN_OK) {
        status = scan->scan(
            host->session_context,
            module.handle,
            module.generation,
            0,
            sizeof(dos_header),
            pattern,
            mask,
            2,
            1,
            results,
            1,
            &count);
        if (status == AN_OK && (count != 1 || results[0] != module.base)) {
            status = AN_STATUS_FAULT;
        }
    }
    close_status = scan->module_close(host->session_context, module.handle, module.generation);
    if (status != AN_OK) {
        return status;
    }
    if (close_status != AN_OK) {
        return close_status;
    }
    return scan->module_close(host->session_context, module.handle, module.generation) == AN_STATUS_STALE
        ? AN_OK
        : AN_STATUS_FAULT;
}

static AnStatus exercise_optional_common_services(const AnHostV1 *host)
{
    const void *table = NULL;
    AnStatus status = host->query_interface(host->session_context, an_literal("common.memory"), 1, 0, sizeof(AnHeader), &table);
    if (status == AN_STATUS_NOT_FOUND) {
        return AN_OK;
    }
    if (status != AN_OK || table == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    const AnMemoryV1 *memory = (const AnMemoryV1 *)table;
    if (!an_header_matches(&memory->header, UINT32_MAX, 1, 0) ||
        !an_field_present(memory->header.struct_size, offsetof(AnMemoryV1, read), sizeof(memory->read)) ||
        !an_field_present(memory->header.struct_size, offsetof(AnMemoryV1, write), sizeof(memory->write))) {
        return AN_STATUS_VERSION;
    }
    status = exercise_memory(host, memory);
    if (status != AN_OK) {
        return status;
    }

    table = NULL;
    status = host->query_interface(host->session_context, an_literal("common.scan"), 1, 0, sizeof(AnHeader), &table);
    if (status == AN_STATUS_NOT_FOUND) {
        return AN_OK;
    }
    if (status != AN_OK || table == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    const AnScanV1 *scan = (const AnScanV1 *)table;
    if (!an_header_matches(&scan->header, UINT32_MAX, 1, 0) ||
        !an_field_present(scan->header.struct_size, offsetof(AnScanV1, module_open), sizeof(scan->module_open)) ||
        !an_field_present(scan->header.struct_size, offsetof(AnScanV1, module_close), sizeof(scan->module_close)) ||
        !an_field_present(scan->header.struct_size, offsetof(AnScanV1, scan), sizeof(scan->scan))) {
        return AN_STATUS_VERSION;
    }
    return exercise_scan(host, memory, scan);
}

static AnStr an_literal(const char *text)
{
    AnStr result;
    result.ptr = (const uint8_t *)text;
    result.len = (uint64_t)strlen(text);
    return result;
}

static AnStatus AN_CALL draw_panel_body(uint64_t frame_token, uint64_t scope_token, void *user)
{
    uint8_t clicked = 0;
    (void)user;
    if (g_ui == NULL || g_ui->label == NULL || g_ui->button == NULL || g_ui->checkbox == NULL ||
        g_ui->slider_f32 == NULL) {
        return AN_STATUS_UNSUPPORTED;
    }
    if (g_ui->label(frame_token, scope_token, an_literal("C ABI plugin")) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    if (g_ui->button(frame_token, scope_token, UINT64_C(1), an_literal("Click"), &clicked) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    if (clicked != 0) {
        g_enabled = (uint8_t)(g_enabled == 0);
    }
    if (g_ui->checkbox(frame_token, scope_token, UINT64_C(2), an_literal("Enabled"), &g_enabled) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    if (g_ui->slider_f32(frame_token, scope_token, UINT64_C(3), an_literal("Amount"), &g_slider, 0.0f, 1.0f) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    return AN_OK;
}

static AnStatus AN_CALL plugin_start(void *plugin_context, const AnHostV1 *host)
{
    const void *table = NULL;
    AnStatus status;
    if (plugin_context != g_plugin_context || host == NULL ||
        !an_header_matches(&host->header, UINT32_MAX, AN_ABI_MAJOR, 0) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, session_context), sizeof(host->session_context)) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, log), sizeof(host->log)) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, query_interface), sizeof(host->query_interface)) ||
        host->log == NULL || host->query_interface == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    g_host = host;
    g_successful_frames = 0;
    status = host->query_interface(host->session_context, an_literal("ui.immediate"), 1, 0, sizeof(AnUiV1), &table);
    if (status != AN_OK || table == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    g_ui = (const AnUiV1 *)table;
    if (!an_header_matches(&g_ui->header, UINT32_MAX, 1, 0) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, panel), sizeof(g_ui->panel)) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, label), sizeof(g_ui->label)) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, button), sizeof(g_ui->button)) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, checkbox), sizeof(g_ui->checkbox)) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, slider_f32), sizeof(g_ui->slider_f32)) ||
        g_ui->panel == NULL) {
        return AN_STATUS_VERSION;
    }
    status = exercise_optional_common_services(host);
    if (status != AN_OK) {
        return status;
    }
    g_checked = 1;
    return AN_OK;
}

static AnStatus AN_CALL plugin_frame(void *plugin_context, uint64_t frame_token, uint64_t scope_token)
{
    AnStatus status;
    if (plugin_context != g_plugin_context || g_checked == 0 || g_host == NULL || g_ui == NULL || g_ui->panel == NULL) {
        return AN_STATUS_NOT_READY;
    }
    status = g_ui->panel(frame_token, scope_token, UINT64_C(100), an_literal("Andromeda C"), draw_panel_body, (void *)g_ui);
    if (status != AN_OK) {
        return status;
    }
    ++g_successful_frames;
    if (g_successful_frames == 1 || g_successful_frames == 120) {
        return g_host->log(
            g_host->session_context,
            2,
            g_successful_frames == 1
                ? an_literal("C plugin frame 1 completed")
                : an_literal("C plugin frame 120 completed"));
    }
    return AN_OK;
}

static AnStatus AN_CALL plugin_stop(void *plugin_context, uint32_t reason)
{
    (void)reason;
    if (plugin_context != g_plugin_context) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    g_host = NULL;
    g_ui = NULL;
    g_checked = 0;
    return AN_OK;
}

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(
    uint32_t requested_major,
    const AnHeader *host,
    void *out_plugin,
    uint32_t capacity)
{
    AnPluginV1 descriptor;
    if (host == NULL || out_plugin == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    if (requested_major != AN_ABI_MAJOR) {
        return AN_STATUS_VERSION;
    }
    if (capacity < sizeof(AnPluginV1)) {
        return AN_STATUS_BUFFER_TOO_SMALL;
    }
    if (!an_header_matches(host, UINT32_MAX, AN_ABI_MAJOR, 0)) {
        return AN_STATUS_VERSION;
    }
    memset(&descriptor, 0, sizeof(descriptor));
    descriptor.header.struct_size = sizeof(descriptor);
    descriptor.header.major = AN_ABI_MAJOR;
    descriptor.header.minor = AN_ABI_MINOR;
    descriptor.plugin_context = &g_plugin_context;
    g_plugin_context = descriptor.plugin_context;
    descriptor.start = plugin_start;
    descriptor.frame = plugin_frame;
    descriptor.stop = plugin_stop;
    memcpy(out_plugin, &descriptor, sizeof(descriptor));
    return AN_OK;
}
