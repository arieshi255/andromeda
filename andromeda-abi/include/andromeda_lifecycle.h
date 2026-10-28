#ifndef ANDROMEDA_LIFECYCLE_ABI_H
#define ANDROMEDA_LIFECYCLE_ABI_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

#define LIFECYCLE_ABI_MAJOR UINT32_C(1)
#define LIFECYCLE_ABI_MINOR UINT32_C(0)
#define AN_LIFECYCLE_HOST_INIT_COMPLETE UINT64_C(1)
#define AN_LIFECYCLE_RENDER_AVAILABLE UINT64_C(2)
#define AN_SUBSCRIPTION_CLOSED UINT32_C(1)
#define AN_SUBSCRIPTION_QUIESCENT UINT32_C(2)

typedef struct AnSubscription {
    uint64_t session_generation;
    uint32_t slot;
    uint32_t generation;
} AnSubscription;

typedef struct AnLifecycleStateV1 {
    AnHeader header;
    uint32_t reserved;
    uint64_t runtime_generation;
    uint64_t session_generation;
    uint64_t sequence;
    uint64_t readiness_bits;
    uint64_t capability_revision;
} AnLifecycleStateV1;

typedef struct AnSubscriptionStateV1 {
    AnHeader header;
    uint32_t flags;
} AnSubscriptionStateV1;

typedef AnStatus (AN_CALL *AnLifecycleCallbackFn)(
    void *userdata,
    const AnLifecycleStateV1 *state);
typedef AnStatus (AN_CALL *AnLifecycleSnapshotFn)(
    void *session,
    AnLifecycleStateV1 *out_state,
    uint32_t capacity);
typedef AnStatus (AN_CALL *AnLifecycleSubscribeFn)(
    void *session,
    AnLifecycleCallbackFn callback,
    void *userdata,
    AnSubscription *out_subscription,
    uint32_t capacity);
typedef AnStatus (AN_CALL *AnLifecycleUnsubscribeFn)(
    void *session,
    AnSubscription subscription,
    AnSubscriptionStateV1 *out_state,
    uint32_t capacity);
typedef AnStatus (AN_CALL *AnLifecycleQuiescenceFn)(
    void *session,
    AnSubscription subscription,
    AnSubscriptionStateV1 *out_state,
    uint32_t capacity);
typedef AnStatus (AN_CALL *AnLifecycleReleaseFn)(
    void *session,
    AnSubscription subscription);

typedef struct AnLifecycleV1 {
    AnHeader header;
    AnLifecycleSnapshotFn snapshot;
    AnLifecycleSubscribeFn subscribe;
    AnLifecycleUnsubscribeFn unsubscribe;
    AnLifecycleQuiescenceFn quiescence;
    AnLifecycleReleaseFn release;
} AnLifecycleV1;

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ANDROMEDA_LIFECYCLE_ABI_H */
