#ifndef ANDROMEDA_FFXIV_CLIENT_STATE_H
#define ANDROMEDA_FFXIV_CLIENT_STATE_H
#include "andromeda.h"
#include "andromeda_lifecycle.h"
#ifdef __cplusplus
extern "C" {
#endif
#define AN_FFXIV_CLIENT_STATE_NAMESPACE "ffxiv.client_state"
#define AN_FFXIV_CLIENT_STATE_MAJOR 1u
#define AN_FFXIV_CLIENT_STATE_MINOR 0u
#define AN_FFXIV_CLIENT_STATE_TAG UINT64_C(0x4646584956435331)
#define AN_FFXIV_UNKNOWN 0u
#define AN_FFXIV_LOGGED_OUT 1u
#define AN_FFXIV_LOGGED_IN 2u
#define AN_FFXIV_RESYNC 0u
#define AN_FFXIV_LOGIN 1u
#define AN_FFXIV_LOGOUT 2u
#define AN_FFXIV_SNAPSHOT_PRODUCER_READY 1u
#define AN_FFXIV_SNAPSHOT_STATE_KNOWN 2u
#define AN_FFXIV_TYPE_CODE_VALID 1u
#define AN_FFXIV_RESYNC_REQUIRED 2u
#define AN_FFXIV_STATE_KNOWN 4u
#define AN_FFXIV_PRODUCER_READY 8u
typedef struct AnFfxivClientStateSubscription {
  uint64_t interface_tag, owner_generation, session_generation;
  uint32_t slot, generation;
} AnFfxivClientStateSubscription;
typedef struct AnFfxivClientStateSnapshotV1 {
  AnHeader header;
  uint32_t flags;
  uint64_t owner_generation, sequence, retention_overwrites;
  uint32_t state, reserved;
} AnFfxivClientStateSnapshotV1;
typedef struct AnFfxivClientStateEventV1 {
  AnHeader header;
  uint32_t kind;
  uint64_t owner_generation, sequence, lost_count, lost_total;
  uint32_t state, flags;
  int32_t logout_type, logout_code;
} AnFfxivClientStateEventV1;
/* Packet pointers are borrowed through callback return; values may be copied
 * and retained. Other APIs retain their own thread/scope/lifetime rules.
 * Render-owner delivery is not game-thread affinity or an active UI frame. */
typedef AnStatus (AN_CALL *AnFfxivClientStateCallback)(void *, const AnFfxivClientStateEventV1 *);
typedef struct AnFfxivClientStateV1 {
  AnHeader header;
  AnStatus (AN_CALL *snapshot)(void *, AnFfxivClientStateSnapshotV1 *, uint32_t);
  AnStatus (AN_CALL *subscribe)(void *, AnFfxivClientStateCallback, void *, AnFfxivClientStateSubscription *, uint32_t, AnFfxivClientStateSnapshotV1 *, uint32_t);
  AnStatus (AN_CALL *unsubscribe)(void *, AnFfxivClientStateSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *quiescence)(void *, AnFfxivClientStateSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *release)(void *, AnFfxivClientStateSubscription);
} AnFfxivClientStateV1;
#ifdef __cplusplus
}
#endif
#endif
