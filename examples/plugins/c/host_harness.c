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

static AnStatus AN_CALL log_message(void *context, uint32_t level, AnStr message)
{
    (void)context;
    (void)level;
    (void)message;
    ++g_logs;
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

static const AnUiV1 UI = {
    { sizeof(AnUiV1), AN_ABI_MAJOR, AN_ABI_MINOR },
    panel,
    label,
    button,
    checkbox,
    slider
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
    if (out_table == NULL || requested_major != AN_ABI_MAJOR || min_minor > AN_ABI_MINOR || name.ptr == NULL ||
        name.len != strlen("ui.immediate") ||
        min_size > sizeof(UI) ||
        memcmp(name.ptr, "ui.immediate", name.len) != 0) {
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
    if (module == NULL) {
        fprintf(stderr, "cannot load %s\n", path);
        return 1;
    }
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
    if (plugin.start(plugin.plugin_context, host) != AN_OK ||
        plugin.frame(plugin.plugin_context, UINT64_C(11), UINT64_C(20)) != AN_OK ||
        plugin.stop(plugin.plugin_context, 0) != AN_OK || g_panels == 0 || g_labels == 0 || g_buttons == 0) {
        fprintf(stderr, "callback behavior failed for %s\n", path);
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
    result = run_plugin(argv[1]);
    if (result != 0) {
        return result;
    }
    return run_plugin(argv[2]);
}
