#ifndef ANDROMEDA_LIFECYCLE_ABI_H
#define ANDROMEDA_LIFECYCLE_ABI_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/** @file @brief Session lifecycle state and callback subscription interface. */

#define LIFECYCLE_ABI_MAJOR UINT32_C(1)
#define LIFECYCLE_ABI_MINOR UINT32_C(0)
#define AN_LIFECYCLE_HOST_INIT_COMPLETE UINT64_C(1)
#define AN_LIFECYCLE_RENDER_AVAILABLE UINT64_C(2)
#define AN_SUBSCRIPTION_CLOSED UINT32_C(1)
#define AN_SUBSCRIPTION_QUIESCENT UINT32_C(2)

/**
 * @brief Generation-checked handle for one lifecycle subscription.
 *
 * The handle remains recognizable for nonblocking cleanup after callback
 * admission is closed, but its storage is not released until it is quiescent.
 */
typedef struct AnSubscription {
    uint64_t session_generation;
    uint32_t slot;
    uint32_t generation;
} AnSubscription;

/**
 * @brief Host-published latest lifecycle state snapshot.
 *
 * State passed to a callback is borrowed until callback return.  `reserved`
 * is zero in v1 and must be ignored by consumers.
 */
typedef struct AnLifecycleStateV1 {
    AnHeader header;
    uint32_t reserved;
    uint64_t runtime_generation;
    uint64_t session_generation;
    uint64_t sequence;
    uint64_t readiness_bits;
    uint64_t capability_revision;
} AnLifecycleStateV1;

/**
 * @brief Nonblocking cleanup state for a subscription.
 *
 * `AN_SUBSCRIPTION_CLOSED` means no new callback admission; an admitted
 * callback may still be running.  `AN_SUBSCRIPTION_QUIESCENT` means all
 * admitted callbacks have returned.  Release is valid only when both flags
 * are present.
 */
typedef struct AnSubscriptionStateV1 {
    AnHeader header;
    uint32_t flags;
} AnSubscriptionStateV1;

/**
 * @brief Receive a lifecycle state synchronously on the selected render owner.
 * @param userdata Opaque value supplied at subscription.
 * @param state Borrowed lifecycle state valid until callback return.
 * @return `AN_OK` on successful delivery; a non-OK status closes this
 *         callback admission and is reported by the host.
 */
typedef AnStatus (AN_CALL *AnLifecycleCallbackFn)(
    void *userdata,
    const AnLifecycleStateV1 *state);
/**
 * @brief Copy the latest lifecycle state into caller-owned storage.
 * @param session Session-owned opaque context.
 * @param[out] out_state Caller-owned output storage.
 * @param capacity Capacity of `out_state` in bytes.
 * @return `AN_OK` with a complete compatible prefix, or a status describing
 *         session, version, or capacity failure.
 */
typedef AnStatus (AN_CALL *AnLifecycleSnapshotFn)(
    void *session,
    AnLifecycleStateV1 *out_state,
    uint32_t capacity);
/**
 * @brief Register a lifecycle callback without waiting for delivery.
 * @param session Session-owned opaque context.
 * @param callback Callback to invoke on an eligible selected render pass.
 * @param userdata Opaque value passed to the callback; the host does not free it.
 * @param[out] out_subscription Caller-owned handle storage.
 * @param capacity Capacity of `out_subscription` in bytes.
 * @return `AN_OK` with a handle, or a status describing admission or capacity
 *         failure.
 */
typedef AnStatus (AN_CALL *AnLifecycleSubscribeFn)(
    void *session,
    AnLifecycleCallbackFn callback,
    void *userdata,
    AnSubscription *out_subscription,
    uint32_t capacity);
/**
 * @brief Close a lifecycle subscription without waiting for callbacks.
 * @param session Session-owned opaque context.
 * @param subscription Subscription handle.
 * @param[out] out_state Caller-owned cleanup-state output.
 * @param capacity Capacity of `out_state` in bytes.
 * @return `AN_OK` with current flags; callbacks already admitted may still be
 *         in flight, so callers must observe quiescence before release.
 */
typedef AnStatus (AN_CALL *AnLifecycleUnsubscribeFn)(
    void *session,
    AnSubscription subscription,
    AnSubscriptionStateV1 *out_state,
    uint32_t capacity);
/**
 * @brief Observe lifecycle callback quiescence without blocking.
 * @param session Session-owned opaque context.
 * @param subscription Subscription handle.
 * @param[out] out_state Caller-owned cleanup-state output.
 * @param capacity Capacity of `out_state` in bytes.
 * @return `AN_OK` with current flags; callers repeat until
 *         `AN_SUBSCRIPTION_QUIESCENT` is set.
 */
typedef AnStatus (AN_CALL *AnLifecycleQuiescenceFn)(
    void *session,
    AnSubscription subscription,
    AnSubscriptionStateV1 *out_state,
    uint32_t capacity);
/**
 * @brief Release subscription storage after close and quiescence.
 * @param session Session-owned opaque context.
 * @param subscription Subscription handle.
 * @return `AN_OK` only when both cleanup flags are set; otherwise
 *         `AN_STATUS_NOT_READY` or another handle/session status.
 */
typedef AnStatus (AN_CALL *AnLifecycleReleaseFn)(
    void *session,
    AnSubscription subscription);

/**
 * @brief Host-owned lifecycle service table.
 *
 * Callback delivery is serialized on the selected render owner and does not
 * occur while a host lock is held.  Snapshot, subscription, and cleanup calls
 * are synchronous operations; cleanup never waits for an admitted callback.
 */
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
