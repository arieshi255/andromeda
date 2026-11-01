#ifndef ANDROMEDA_FFXIV_CONDITION_H
#define ANDROMEDA_FFXIV_CONDITION_H
#include "andromeda.h"
#include "andromeda_lifecycle.h"
#ifdef __cplusplus
extern "C" {
#endif
#define AN_FFXIV_CONDITION_NAMESPACE "ffxiv.condition"
#define AN_FFXIV_CONDITION_MAJOR 1u
#define AN_FFXIV_CONDITION_MINOR 0u
#define AN_FFXIV_CONDITION_TAG UINT64_C(0x4646584956434E31)
#define AN_FFXIV_CONDITION_FLAG_COUNT 112u
#define AN_FFXIV_CONDITION_KIND_RESYNC 0u
#define AN_FFXIV_CONDITION_KIND_CHANGED 1u
#define AN_FFXIV_CONDITION_SNAPSHOT_PRODUCER_READY 1u
#define AN_FFXIV_CONDITION_SNAPSHOT_STATE_KNOWN 2u
#define AN_FFXIV_CONDITION_EVENT_PRODUCER_READY 1u
#define AN_FFXIV_CONDITION_EVENT_STATE_KNOWN 2u
#define AN_FFXIV_CONDITION_EVENT_RESYNC_REPLACEMENT 4u
#define AN_FFXIV_CONDITION_RESYNC_REASON_NONE 0u
#define AN_FFXIV_CONDITION_RESYNC_REASON_OVERRUN 1u
#define AN_FFXIV_CONDITION_RESYNC_REASON_MISSING_SAMPLE 2u
#define AN_FFXIV_CONDITION_RESYNC_REASON_CONTINUITY 3u
#define AN_FFXIV_CONDITION_RESYNC_REASON_RETIREMENT 4u
typedef struct AnFfxivConditionSubscription {
  uint64_t interface_tag, owner_generation, session_generation;
  uint32_t slot, generation;
} AnFfxivConditionSubscription;
typedef struct AnFfxivConditionSnapshotV1 {
  AnHeader header;
  uint32_t flags, reserved;
  uint64_t owner_generation, sequence, continuity_epoch, retention_overwrites;
  uint8_t condition_flags[AN_FFXIV_CONDITION_FLAG_COUNT];
} AnFfxivConditionSnapshotV1;
typedef struct AnFfxivConditionEventV1 {
  AnHeader header;
  uint32_t kind;
  uint64_t owner_generation, sequence, continuity_epoch, lost_count, lost_total;
  uint32_t flags, reason, changed_index;
  uint8_t changed_value, reserved[3];
  uint8_t condition_flags[AN_FFXIV_CONDITION_FLAG_COUNT];
} AnFfxivConditionEventV1;
/* The event pointer and copied values are borrowed through callback return.
 * Delivery is on the selected render owner, not necessarily Dalamud's main or
 * framework thread, and does not provide a native pointer or UI frame scope. */
typedef AnStatus (AN_CALL *AnFfxivConditionCallback)(void *, const AnFfxivConditionEventV1 *);
typedef struct AnFfxivConditionV1 {
  AnHeader header;
  AnStatus (AN_CALL *snapshot)(void *, AnFfxivConditionSnapshotV1 *, uint32_t);
  AnStatus (AN_CALL *subscribe)(void *, AnFfxivConditionCallback, void *, AnFfxivConditionSubscription *, uint32_t, AnFfxivConditionSnapshotV1 *, uint32_t);
  AnStatus (AN_CALL *unsubscribe)(void *, AnFfxivConditionSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *quiescence)(void *, AnFfxivConditionSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *release)(void *, AnFfxivConditionSubscription);
} AnFfxivConditionV1;
#ifdef __cplusplus
}
#endif
#endif
