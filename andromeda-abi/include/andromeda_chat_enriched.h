#ifndef ANDROMEDA_CHAT_ENRICHED_H
#define ANDROMEDA_CHAT_ENRICHED_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Opt-in host-owned binary enriched-chat interface. */

#define AN_ENRICHED_CHAT_NAMESPACE "game.chat.enriched"
#define AN_ENRICHED_CHAT_MAJOR 1u
#define AN_ENRICHED_CHAT_MINOR 0u
#define AN_ENRICHED_CHAT_TAG UINT64_C(0x414e434841544531)
#define AN_ENRICHED_CHAT_MAX_RECORDS 128u
#define AN_ENRICHED_CHAT_MAX_SESSIONS 128u
#define AN_ENRICHED_CHAT_MAX_BINARY_BYTES (16u * 1024u)

/* These tags are explicit; opaque SeString bytes are not UTF-8. */
#define AN_CHAT_ENCODING_OPAQUE_SESTRING 1u
#define AN_CHAT_ENCODING_UTF8 2u

/* Namespace zero is reserved.  Nonzero numeric namespaces are extensible. */
#define AN_CHAT_KIND_NAMESPACE_RESERVED 0u
#define AN_CHAT_KIND_NAMESPACE_GENERIC 1u
#define AN_CHAT_KIND_PROVENANCE_UNKNOWN 0u
#define AN_CHAT_KIND_PROVENANCE_HOST 1u
#define AN_CHAT_KIND_PROVENANCE_ADAPTER 2u
#define AN_CHAT_KIND_PROVENANCE_MAX AN_CHAT_KIND_PROVENANCE_ADAPTER
#define AN_CHAT_KIND_PRESENCE_NONE 0u
#define AN_CHAT_KIND_PRESENCE_VALUE 1u

#define AN_ENRICHED_CHAT_PRESENCE_SENDER (1u << 0)
#define AN_ENRICHED_CHAT_PRESENCE_MESSAGE (1u << 1)

/** A namespaced numeric kind with explicit presence and provenance. */
typedef struct AnEnrichedChatKindV1 {
    uint32_t namespace_id;
    uint32_t value;
    uint32_t provenance;
    uint32_t presence;
} AnEnrichedChatKindV1;

/**
 * One event copied into caller-owned output storage.
 *
 * Sender and message offsets address the caller's pull buffer.  The host owns
 * the source bytes until a session consumes the event; the bytes are not
 * NUL-terminated and are not implicitly converted to UTF-8.
 */
typedef struct AnEnrichedChatEventV1 {
    AnHeader header;
    AnEnrichedChatKindV1 kind;
    uint64_t service_generation;
    uint64_t sequence;
    uint64_t skipped;
    uint32_t presence;
    uint32_t sender_encoding;
    uint32_t sender_offset;
    uint32_t sender_len;
    uint32_t message_encoding;
    uint32_t message_offset;
    uint32_t message_len;
    uint32_t buffer_len;
    uint32_t reserved;
} AnEnrichedChatEventV1;

typedef AnStatus (AN_CALL *AnEnrichedChatPullFn)(
    void *session,
    AnEnrichedChatEventV1 *out_event,
    uint32_t out_capacity,
    uint8_t *buffer,
    uint32_t buffer_capacity);

/** @brief Immutable host-owned opt-in enriched-chat service table. */
typedef struct AnEnrichedChatV1 {
    AnHeader header;
    AnEnrichedChatPullFn pull;
} AnEnrichedChatV1;

#ifdef __cplusplus
} /* extern "C" */
#endif
#endif /* ANDROMEDA_CHAT_ENRICHED_H */
