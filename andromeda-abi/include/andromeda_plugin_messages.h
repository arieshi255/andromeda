#ifndef ANDROMEDA_PLUGIN_MESSAGES_H
#define ANDROMEDA_PLUGIN_MESSAGES_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

#define AN_PLUGIN_MESSAGES_NAMESPACE "plugin.messages"
#define AN_PLUGIN_MESSAGES_MAJOR 1u
#define AN_PLUGIN_MESSAGES_MINOR 0u
#define AN_PLUGIN_MESSAGES_TAG UINT64_C(0x414e504d53473131)
#define AN_PLUGIN_MESSAGES_MAX_SESSIONS 128u
#define AN_PLUGIN_MESSAGES_MAX_RECORDS 128u
#define AN_PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES (16u * 1024u)
#define AN_PLUGIN_MESSAGES_MAX_QUEUED_BYTES (2u * 1024u * 1024u)

/** One copied message. Offsets address the caller-owned pull buffer. */
typedef struct AnPluginMessageV1 {
    AnHeader header;
    uint64_t publisher_id;
    uint64_t publisher_generation;
    uint64_t mailbox_generation;
    uint64_t inbox_sequence;
    uint64_t skipped;
    uint32_t avatar_offset;
    uint32_t avatar_len;
    uint32_t message_offset;
    uint32_t message_len;
    uint32_t buffer_len;
    uint32_t reserved;
} AnPluginMessageV1;

typedef AnStatus (AN_CALL *AnPluginMessagesSendFn)(
    void *session_context, AnStr avatar_url, AnStr message);
typedef AnStatus (AN_CALL *AnPluginMessagesPullFn)(
    void *session_context, AnPluginMessageV1 *out_record, uint32_t out_capacity,
    uint8_t *buffer, uint32_t buffer_capacity);

typedef struct AnPluginMessagesV1 {
    AnHeader header;
    AnPluginMessagesSendFn send;
    AnPluginMessagesPullFn pull;
} AnPluginMessagesV1;

#if defined(__cplusplus)
static_assert(sizeof(AnPluginMessageV1) == 80, "AnPluginMessageV1 size");
static_assert(offsetof(AnPluginMessageV1, publisher_id) == 16, "AnPluginMessageV1 publisher_id");
static_assert(offsetof(AnPluginMessageV1, mailbox_generation) == 32, "AnPluginMessageV1 mailbox_generation");
static_assert(offsetof(AnPluginMessageV1, skipped) == 48, "AnPluginMessageV1 skipped");
static_assert(offsetof(AnPluginMessageV1, avatar_offset) == 56, "AnPluginMessageV1 avatar_offset");
static_assert(offsetof(AnPluginMessageV1, buffer_len) == 72, "AnPluginMessageV1 buffer_len");
static_assert(sizeof(AnPluginMessagesV1) == 32, "AnPluginMessagesV1 size");
static_assert(offsetof(AnPluginMessagesV1, send) == 16, "AnPluginMessagesV1 send");
static_assert(offsetof(AnPluginMessagesV1, pull) == 24, "AnPluginMessagesV1 pull");
#else
_Static_assert(sizeof(AnPluginMessageV1) == 80, "AnPluginMessageV1 size");
_Static_assert(offsetof(AnPluginMessageV1, publisher_id) == 16, "AnPluginMessageV1 publisher_id");
_Static_assert(offsetof(AnPluginMessageV1, mailbox_generation) == 32, "AnPluginMessageV1 mailbox_generation");
_Static_assert(offsetof(AnPluginMessageV1, skipped) == 48, "AnPluginMessageV1 skipped");
_Static_assert(offsetof(AnPluginMessageV1, avatar_offset) == 56, "AnPluginMessageV1 avatar_offset");
_Static_assert(offsetof(AnPluginMessageV1, buffer_len) == 72, "AnPluginMessageV1 buffer_len");
_Static_assert(sizeof(AnPluginMessagesV1) == 32, "AnPluginMessagesV1 size");
_Static_assert(offsetof(AnPluginMessagesV1, send) == 16, "AnPluginMessagesV1 send");
_Static_assert(offsetof(AnPluginMessagesV1, pull) == 24, "AnPluginMessagesV1 pull");
#endif

#ifdef __cplusplus
} /* extern "C" */
#endif
#endif /* ANDROMEDA_PLUGIN_MESSAGES_H */
