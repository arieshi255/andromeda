/* Controlled single-DLL ABI consumer for the two-version hot-update gate. */
#include <stdint.h>
#include <string.h>
#include "andromeda.h"

static unsigned entries;
static unsigned starts;
static unsigned frames;
static unsigned stops;
static unsigned context;

static AnStatus AN_CALL start(void *user, const AnHostV1 *host)
{
    if (user != &context || host == NULL) {
        return AN_STATUS_FAULT;
    }
    ++starts;
    return AN_OK;
}

static AnStatus AN_CALL frame(void *user, uint64_t frame_token, uint64_t scope_token)
{
    if (user != &context || frame_token == 0 || scope_token == 0 || starts != 1 || stops != 0) {
        return AN_STATUS_FAULT;
    }
    ++frames;
    return AN_OK;
}

static AnStatus AN_CALL stop(void *user, uint32_t reason)
{
    (void)reason;
    if (user != &context) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    ++stops;
    return AN_OK;
}

AN_EXPORT unsigned AN_CALL package_hot_update_entries(void) { return entries; }
AN_EXPORT unsigned AN_CALL package_hot_update_starts(void) { return starts; }
AN_EXPORT unsigned AN_CALL package_hot_update_frames(void) { return frames; }
AN_EXPORT unsigned AN_CALL package_hot_update_stops(void) { return stops; }

AN_EXPORT AnStatus AN_CALL andromeda_plugin_entry(
    uint32_t major, const AnHeader *host, void *output, uint32_t capacity)
{
    AnPluginV1 descriptor;
    if (major != AN_ABI_MAJOR || host == NULL || output == NULL || capacity < sizeof(descriptor)) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    memset(&descriptor, 0, sizeof(descriptor));
    descriptor.header.struct_size = sizeof(descriptor);
    descriptor.header.major = AN_ABI_MAJOR;
    descriptor.header.minor = AN_ABI_MINOR;
    descriptor.plugin_context = &context;
    descriptor.start = start;
    descriptor.frame = frame;
    descriptor.stop = stop;
    memcpy(output, &descriptor, sizeof(descriptor));
    ++entries;
    return AN_OK;
}
