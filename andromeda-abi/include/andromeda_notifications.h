#ifndef ANDROMEDA_NOTIFICATIONS_H
#define ANDROMEDA_NOTIFICATIONS_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Fixed-record host-owned game notification interface. */

#define AN_NOTIFICATIONS_NAMESPACE "game.notifications"
#define AN_NOTIFICATIONS_MAJOR 1u
#define AN_NOTIFICATIONS_MINOR 0u
#define AN_NOTIFICATIONS_TAG UINT64_C(0x414e4e4f54494631)
#define AN_NOTIFICATIONS_MAX_RECORDS 128u
#define AN_NOTIFICATIONS_MAX_SESSIONS 128u

#define AN_NOTIFICATION_KIND_NAMESPACE_RESERVED 0u
#define AN_NOTIFICATION_KIND_NAMESPACE_GENERIC 1u
#define AN_NOTIFICATION_KIND_PRESENCE_NONE 0u
#define AN_NOTIFICATION_KIND_PRESENCE_VALUE 1u
#define AN_NOTIFICATION_PRESENCE_SOURCE_CHAT (1u << 0)

typedef struct AnNotificationKindV1 {
    uint32_t namespace_id;
    uint32_t value;
    uint32_t presence;
    uint32_t reserved;
} AnNotificationKindV1;

/**
 * One fixed-size notification. Source-chat fields are valid only when
 * AN_NOTIFICATION_PRESENCE_SOURCE_CHAT is set in presence.
 */
typedef struct AnNotificationV1 {
    AnHeader header;
    AnNotificationKindV1 kind;
    uint32_t subject_id;
    uint32_t presence;
    uint64_t source_chat_generation;
    uint64_t source_chat_sequence;
    uint64_t service_generation;
    uint64_t sequence;
    uint64_t skipped;
} AnNotificationV1;

typedef AnStatus (AN_CALL *AnNotificationPullFn)(
    void *session,
    AnNotificationV1 *out_record,
    uint32_t out_capacity);

/** @brief Immutable host-owned game notification service table. */
typedef struct AnNotificationsV1 {
    AnHeader header;
    AnNotificationPullFn pull;
} AnNotificationsV1;

#ifdef __cplusplus
} /* extern "C" */
#endif
#endif /* ANDROMEDA_NOTIFICATIONS_H */
