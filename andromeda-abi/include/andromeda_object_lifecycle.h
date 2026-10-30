#ifndef ANDROMEDA_OBJECT_LIFECYCLE_H
#define ANDROMEDA_OBJECT_LIFECYCLE_H
#include "andromeda.h"
#include "andromeda_lifecycle.h"
#ifdef __cplusplus
extern "C" {
#endif
#define AN_OBJECT_LIFECYCLE_NAMESPACE "game.object_lifecycle"
#define AN_OBJECT_LIFECYCLE_MAJOR 1u
#define AN_OBJECT_LIFECYCLE_MINOR 0u
#define AN_OBJECT_LIFECYCLE_TAG UINT64_C(0x414e4f424a4c4331)
#define AN_OBJECT_LIFECYCLE_PRE 1u
#define AN_OBJECT_LIFECYCLE_POST 2u
#define AN_OBJECT_LIFECYCLE_RECEIVER_PRE 1u
#define AN_OBJECT_LIFECYCLE_RECEIVER_POST 2u
#define AN_OBJECT_LIFECYCLE_PRE_ONLY 4u
#define AN_OBJECT_LIFECYCLE_RECEIVER_VALID 1u
#define AN_OBJECT_LIFECYCLE_ORIGINAL_RETURNED 2u
#define AN_OBJECT_LIFECYCLE_FILTER_ALL 0u
#define AN_OBJECT_LIFECYCLE_FILTER_ID 1u
#define AN_OBJECT_LIFECYCLE_FILTER_NAME 2u
typedef struct AnObjectLifecycleSubscription {
  uint64_t interface_tag, owner_generation, session_generation;
  uint32_t slot, generation;
} AnObjectLifecycleSubscription;
typedef struct AnObjectLifecycleOperationV1 {
  AnHeader header;
  uint32_t capabilities;
  uint64_t operation;
  uint32_t payload_size, reserved;
} AnObjectLifecycleOperationV1;
typedef struct AnObjectLifecycleFilterV1 {
  AnHeader header;
  uint32_t kind;
  uint64_t object_id;
  const uint8_t *name;
  uint32_t name_len, reserved;
} AnObjectLifecycleFilterV1;
typedef struct AnObjectLifecycleEventV1 {
  AnHeader header;
  uint32_t phase;
  uint64_t operation, invocation;
  void *receiver;
  uint64_t object_id;
  const uint8_t *name;
  uint32_t name_len, payload_size;
  const void *payload;
  uint32_t flags, reserved;
} AnObjectLifecycleEventV1;
typedef AnStatus (AN_CALL *AnObjectLifecycleCallback)(void *, const AnObjectLifecycleEventV1 *);
typedef struct AnObjectLifecycleV1 {
  AnHeader header;
  AnStatus (AN_CALL *describe)(void *, uint64_t, AnObjectLifecycleOperationV1 *, uint32_t);
  AnStatus (AN_CALL *subscribe)(void *, uint64_t, uint32_t, const AnObjectLifecycleFilterV1 *, AnObjectLifecycleCallback, void *, AnObjectLifecycleSubscription *, uint32_t);
  AnStatus (AN_CALL *unsubscribe)(void *, AnObjectLifecycleSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *quiescence)(void *, AnObjectLifecycleSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *release)(void *, AnObjectLifecycleSubscription);
} AnObjectLifecycleV1;
/* Synchronous native-caller PRE/original/POST, never a deferred pointer queue.
 * Describe the adapter's operation/schema before using it. ALL matches any
 * object; ID matches numeric zero too; NAME matches exact case-sensitive bytes
 * (1..128, copied at subscription). Unused filter fields/reserved must be zero.
 * One registration cutoff spans both phases. Order is registration order.
 * Same-object/same-operation recursion is original-only. Other objects and
 * native threads can overlap. Plugins synchronize shared state themselves.
 * Event/name/payload/receiver borrows expire at callback return. A receiver is
 * exposed only when RECEIVER_VALID is set for the described phase; this is not
 * an object lifetime tracker. Normal game/native APIs and pointer writes remain
 * possible under their original caller/thread/scope rules. Const payload is a
 * view, not transactional interception: no suppression or automatic rollback of
 * native/API side effects. The original is called once even on callback fault.
 * Failed callbacks fault/close their session; healthy sessions continue.
 * PRE_ONLY operations reject POST subscriptions and never publish a POST view.
 * Stop closes admission and polls across render passes; participating sessions
 * stay admitted through original/POST, never freed while native work uses them.
 * Handle quiescence measures callbacks, not native object ownership. Owned
 * cleanup survives revoke. No callback lock spans plugins or originals.
 */
#ifdef __cplusplus
}
#endif
#endif
