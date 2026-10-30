#ifndef ANDROMEDA_INTERCEPTION_H
#define ANDROMEDA_INTERCEPTION_H
#include "andromeda.h"
#include "andromeda_lifecycle.h"
#ifdef __cplusplus
extern "C" {
#endif
#define AN_INTERCEPTION_NAMESPACE "game.interception"
#define AN_INTERCEPTION_MAJOR 1u
#define AN_INTERCEPTION_MINOR 0u
#define AN_INTERCEPTION_TAG UINT64_C(0x414e494e54435031)
#define AN_INTERCEPTION_PRE 1u
#define AN_INTERCEPTION_POST 2u
#define AN_INTERCEPTION_MUTATE_PRE 1u
#define AN_INTERCEPTION_MUTATE_POST 2u
#define AN_INTERCEPTION_CAN_SUPPRESS 4u
#define AN_INTERCEPTION_SUPPRESSED 1u
#define AN_INTERCEPTION_ORIGINAL_CALLED 2u
#define AN_INTERCEPTION_PAYLOAD_MUTABLE 4u
#define AN_INTERCEPTION_CONTINUE 0u
#define AN_INTERCEPTION_SUPPRESS 1u
typedef struct AnInterceptionSubscription {
  uint64_t interface_tag, owner_generation, session_generation;
  uint32_t slot, generation;
} AnInterceptionSubscription;
typedef struct AnInterceptionOperationV1 {
  AnHeader header;
  uint32_t capabilities;
  uint64_t operation;
  uint32_t payload_size, reserved;
} AnInterceptionOperationV1;
typedef struct AnInterceptionEventV1 {
  AnHeader header;
  uint32_t phase;
  uint64_t operation, invocation;
  void *payload;
  uint32_t payload_size, flags;
} AnInterceptionEventV1;
typedef struct AnInterceptionDecisionV1 {
  AnHeader header;
  uint32_t action;
  uint64_t reserved;
} AnInterceptionDecisionV1;
typedef AnStatus (AN_CALL *AnInterceptionCallback)(void *, const AnInterceptionEventV1 *, AnInterceptionDecisionV1 *);
typedef struct AnInterceptionV1 {
  AnHeader header;
  AnStatus (AN_CALL *describe)(void *, uint64_t, AnInterceptionOperationV1 *, uint32_t);
  AnStatus (AN_CALL *subscribe)(void *, uint64_t, uint32_t, AnInterceptionCallback, void *, AnInterceptionSubscription *, uint32_t);
  AnStatus (AN_CALL *unsubscribe)(void *, AnInterceptionSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *quiescence)(void *, AnInterceptionSubscription, AnSubscriptionStateV1 *, uint32_t);
  AnStatus (AN_CALL *release)(void *, AnInterceptionSubscription);
} AnInterceptionV1;
/* Native-caller thread, synchronous PRE/original/POST, not render delivery.
 * Schema and capabilities belong to the selected adapter; describe before use.
 * Event/payload/decision pointers are borrowed only through callback return.
 * Payload storage is a bounded owned scratch copy, not game storage. Copy its
 * bytes to retain owned values; pointer-valued fields, if a schema defines any,
 * retain that operation's native thread/lifetime rules. Modify only when
 * PAYLOAD_MUTABLE is set. Successful,
 * valid, live callbacks commit edits in registration order; failed/invalid
 * callbacks lose their own edits and fault their session. PRE suppression is
 * sticky; POST cannot suppress and reports whether original actually ran.
 * New registrations wait for the next invocation. Same-operation recursion is
 * original-only; concurrent native callers may overlap callbacks. Synchronize
 * plugin state under normal API thread/scope/lifetime rules, without waiting
 * on future engine/render callbacks. Normal stop closes admission and waits
 * across render passes for physical quiescence, including the remainder of a
 * native operation in which that session participated. Handle quiescence only
 * reports callback admission; pointer lifetimes still belong to the schema.
 * Rollback covers scratch bytes, not side effects through other APIs/native
 * pointers. Owned cleanup survives revoke.
 */
#ifdef __cplusplus
}
#endif
#endif
