#include "andromeda_plugin_messages.h"

#include <stddef.h>
#include <string.h>

static void *publisher_context;
static const AnPluginMessagesV1 *publisher_messages;
static AnStatus publisher_query_status = AN_STATUS_NOT_READY;
static AnStatus publisher_send_status = AN_STATUS_NOT_READY;
static AnStatus publisher_stop_send_status = AN_STATUS_NOT_READY;
static int publisher_sent;
static uint64_t publisher_stop_count;

static AnStatus publisher_query(const AnHostV1 *host) {
    static const uint8_t name[] = "plugin.messages";
    const void *table = NULL;
    AnStr namespace_name = {name, sizeof(name) - 1};
    publisher_query_status = host->query_interface(
        host->session_context,
        namespace_name,
        AN_PLUGIN_MESSAGES_MAJOR,
        AN_PLUGIN_MESSAGES_MINOR,
        (uint32_t)sizeof(AnPluginMessagesV1),
        &table);
    if (publisher_query_status == AN_OK) {
        publisher_messages = (const AnPluginMessagesV1 *)table;
    }
    return publisher_query_status;
}

static AnStatus publisher_start(void *context, const AnHostV1 *host) {
    publisher_context = host->session_context;
    publisher_messages = NULL;
    publisher_sent = 0;
    publisher_send_status = AN_STATUS_NOT_READY;
    publisher_stop_send_status = AN_STATUS_NOT_READY;
    publisher_stop_count = 0;
    (void)context;
    (void)publisher_query(host);
    /* Missing-grant runs must still activate both independently loaded DLLs. */
    return AN_OK;
}

static AnStatus publisher_frame(void *context, uint64_t frame_token, uint64_t scope_token) {
    (void)context;
    (void)frame_token;
    (void)scope_token;
    if (!publisher_sent && publisher_messages != NULL && publisher_messages->send != NULL) {
        const uint8_t avatar_bytes[] = "https://example.invalid/\xC3\xA9.png";
        const uint8_t message_bytes[] = "\xE3\x81\x93\xE3\x82\x93\xE3\x81\xAB\xE3\x81\xA1\xE3\x81\xAF \xF0\x9F\x8C\x99";
        AnStr avatar = {avatar_bytes, sizeof(avatar_bytes) - 1};
        AnStr message = {message_bytes, sizeof(message_bytes) - 1};
        publisher_send_status = publisher_messages->send(publisher_context, avatar, message);
        if (publisher_send_status == AN_OK) {
            publisher_sent = 1;
        }
    }
    return AN_OK;
}

static AnStatus publisher_stop(void *context, uint32_t reason) {
    const uint8_t avatar_bytes[] = "https://example.invalid/stop.png";
    const uint8_t message_bytes[] = "after stop";
    AnStr avatar = {avatar_bytes, sizeof(avatar_bytes) - 1};
    AnStr message = {message_bytes, sizeof(message_bytes) - 1};
    (void)context;
    (void)reason;
    publisher_stop_count++;
    if (publisher_messages != NULL && publisher_messages->send != NULL) {
        publisher_stop_send_status = publisher_messages->send(publisher_context, avatar, message);
    }
    return AN_OK;
}

AN_EXPORT AnStatus AN_CALL andromeda_plugin_messages_publisher_status(void) {
    return publisher_messages == NULL ? publisher_query_status : publisher_send_status;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_publisher_query_status(void) {
    return (uint64_t)(int64_t)publisher_query_status;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_publisher_stop_count(void) {
    return publisher_stop_count;
}

AN_EXPORT int32_t AN_CALL andromeda_plugin_messages_publisher_stop_send_status(void) {
    return publisher_stop_send_status;
}

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(
    uint32_t requested_major,
    const AnHeader *host,
    void *out_plugin,
    uint32_t capacity) {
    if (requested_major != AN_ABI_MAJOR || host == NULL || out_plugin == NULL ||
        capacity < (uint32_t)sizeof(AnPluginV1)) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    AnPluginV1 descriptor;
    memset(&descriptor, 0, sizeof(descriptor));
    descriptor.header.struct_size = (uint32_t)sizeof(descriptor);
    descriptor.header.major = AN_ABI_MAJOR;
    descriptor.header.minor = AN_ABI_MINOR;
    descriptor.plugin_context = NULL;
    descriptor.start = publisher_start;
    descriptor.frame = publisher_frame;
    descriptor.stop = publisher_stop;
    memcpy(out_plugin, &descriptor, sizeof(descriptor));
    return AN_OK;
}
