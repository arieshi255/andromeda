#include "andromeda_plugin_messages.h"

#include <stddef.h>
#include <string.h>

static void *consumer_context;
static const AnPluginMessagesV1 *consumer_messages;
static AnStatus consumer_query_status = AN_STATUS_NOT_READY;
static AnStatus consumer_pull_status = AN_STATUS_NOT_READY;
static uint64_t consumer_count_value;
static uint64_t consumer_publisher_id_value;
static uint64_t consumer_publisher_generation_value;
static uint8_t consumer_bytes_value[AN_PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES + 1];
static uint32_t consumer_bytes_length;

static AnStatus consumer_query(const AnHostV1 *host) {
    static const uint8_t name[] = "plugin.messages";
    const void *table = NULL;
    AnStr namespace_name = {name, sizeof(name) - 1};
    consumer_query_status = host->query_interface(
        host->session_context,
        namespace_name,
        AN_PLUGIN_MESSAGES_MAJOR,
        AN_PLUGIN_MESSAGES_MINOR,
        (uint32_t)sizeof(AnPluginMessagesV1),
        &table);
    if (consumer_query_status == AN_OK) {
        consumer_messages = (const AnPluginMessagesV1 *)table;
    }
    return consumer_query_status;
}

static AnStatus consumer_start(void *context, const AnHostV1 *host) {
    consumer_context = host->session_context;
    consumer_messages = NULL;
    consumer_query_status = AN_STATUS_NOT_READY;
    consumer_pull_status = AN_STATUS_NOT_READY;
    consumer_count_value = 0;
    consumer_publisher_id_value = 0;
    consumer_publisher_generation_value = 0;
    consumer_bytes_length = 0;
    (void)context;
    (void)consumer_query(host);
    return AN_OK;
}

static AnStatus consumer_frame(void *context, uint64_t frame_token, uint64_t scope_token) {
    AnPluginMessageV1 record;
    uint8_t bytes[AN_PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES];
    (void)context;
    (void)frame_token;
    (void)scope_token;
    if (consumer_count_value != 0 || consumer_messages == NULL || consumer_messages->pull == NULL) {
        return AN_OK;
    }
    memset(&record, 0, sizeof(record));
    consumer_pull_status = consumer_messages->pull(
        consumer_context,
        &record,
        (uint32_t)sizeof(record),
        bytes,
        (uint32_t)sizeof(bytes));
    if (consumer_pull_status != AN_OK) {
        return AN_OK;
    }
    if (record.avatar_offset > record.buffer_len || record.message_offset > record.buffer_len ||
        record.avatar_len > record.buffer_len - record.avatar_offset ||
        record.message_len > record.buffer_len - record.message_offset ||
        record.avatar_len + 1u + record.message_len > sizeof(consumer_bytes_value)) {
        consumer_pull_status = AN_STATUS_FAULT;
        return AN_OK;
    }
    memcpy(consumer_bytes_value, bytes + record.avatar_offset, record.avatar_len);
    consumer_bytes_value[record.avatar_len] = 0;
    memcpy(
        consumer_bytes_value + record.avatar_len + 1u,
        bytes + record.message_offset,
        record.message_len);
    consumer_bytes_length = record.avatar_len + 1u + record.message_len;
    consumer_publisher_id_value = record.publisher_id;
    consumer_publisher_generation_value = record.publisher_generation;
    consumer_count_value = 1;
    return AN_OK;
}

static AnStatus consumer_stop(void *context, uint32_t reason) {
    (void)context;
    (void)reason;
    return AN_OK;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_consumer_count(void) {
    return consumer_count_value;
}

AN_EXPORT uint32_t AN_CALL andromeda_plugin_messages_consumer_bytes(uint8_t *out, uint32_t capacity) {
    if (out == NULL || capacity == 0) {
        return consumer_bytes_length;
    }
    if (capacity < consumer_bytes_length) {
        return 0;
    }
    memcpy(out, consumer_bytes_value, consumer_bytes_length);
    return consumer_bytes_length;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_consumer_publisher_id(void) {
    return consumer_publisher_id_value;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_consumer_publisher_generation(void) {
    return consumer_publisher_generation_value;
}

AN_EXPORT uint64_t AN_CALL andromeda_plugin_messages_consumer_pull_status(void) {
    return (uint64_t)(int64_t)consumer_pull_status;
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
    descriptor.start = consumer_start;
    descriptor.frame = consumer_frame;
    descriptor.stop = consumer_stop;
    memcpy(out_plugin, &descriptor, sizeof(descriptor));
    return AN_OK;
}
