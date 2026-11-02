#ifndef ANDROMEDA_CHAT_H
#define ANDROMEDA_CHAT_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Host-owned pull interface for normalized UTF-8 chat events. */

#define AN_CHAT_NAMESPACE "game.chat"
#define AN_CHAT_MAJOR 1u
#define AN_CHAT_MINOR 0u
#define AN_CHAT_TAG UINT64_C(0x414e434841543131)
#define AN_CHAT_MAX_RECORDS 128u
#define AN_CHAT_MAX_SESSIONS 128u
#define AN_CHAT_MAX_STRING_BYTES (16u * 1024u)

/**
 * @brief One event copied into caller-owned output storage.
 *
 * Each offset and length addresses the caller's `buffer` argument to
 * `AnChatPullFn`.  The four spans are independent UTF-8 byte strings and are
 * not NUL terminated.  `skipped` reports records discarded from this session's
 * cursor by ring overflow; it is exact for this pull attempt.
 */
typedef struct AnChatEventV1 {
    AnHeader header;
    uint32_t reserved;
    uint64_t service_generation;
    uint64_t sequence;
    uint64_t skipped;
    uint32_t source_offset;
    uint32_t source_len;
    uint32_t channel_offset;
    uint32_t channel_len;
    uint32_t sender_offset;
    uint32_t sender_len;
    uint32_t text_offset;
    uint32_t text_len;
    uint32_t buffer_len;
    uint32_t reserved2;
} AnChatEventV1;

/**
 * @brief Pull one event for the calling host session.
 *
 * `out_event` must be non-NULL, suitably aligned, and point to writable caller
 * storage of at least `out_capacity` bytes.  `buffer` must point to writable
 * caller storage of at least `buffer_capacity` bytes when that capacity is
 * nonzero; a NULL `buffer` with zero capacity is valid.  The caller retains
 * exclusive access to both ranges for the duration of the call, and the two
 * ranges must be disjoint.  The host checks nullness, alignment, checked
 * address arithmetic, and range overlap, but cannot validate that arbitrary
 * pointers refer to live allocations.
 *
 * Empty queues return `AN_STATUS_NOT_FOUND`; inactive sessions return
 * `AN_STATUS_NOT_READY`; revoked or foreign-thread sessions return
 * `AN_STATUS_REVOKED`.  Invalid output pointers and malformed capacities return
 * `AN_STATUS_INVALID_ARGUMENT`.  When the byte buffer is short, the metadata
 * (including the required `buffer_len` and `skipped`) is written, the cursor is
 * not advanced, and `AN_STATUS_BUFFER_TOO_SMALL` is returned.  The ring is not
 * pinned by a short pull: records may be overwritten before a retry, so the
 * retry is a fresh pull and may report a different sequence, required capacity,
 * or skipped count.  A successful call advances only that session's cursor.
 */
typedef AnStatus (AN_CALL *AnChatPullFn)(
    void *session,
    AnChatEventV1 *out_event,
    uint32_t out_capacity,
    uint8_t *buffer,
    uint32_t buffer_capacity);

/** @brief Immutable host-owned `game.chat` service table. */
typedef struct AnChatV1 {
    AnHeader header;
    AnChatPullFn pull;
} AnChatV1;

#ifdef __cplusplus
} /* extern "C" */
#endif
#endif /* ANDROMEDA_CHAT_H */
