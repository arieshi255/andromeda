#ifndef ANDROMEDA_FRAMEWORK_H
#define ANDROMEDA_FRAMEWORK_H
#include "andromeda.h"
#include "andromeda_lifecycle.h"
#ifdef __cplusplus
extern "C" {
#endif

#define AN_FRAMEWORK_NAMESPACE "game.framework"
#define AN_FRAMEWORK_MAJOR 1u
#define AN_FRAMEWORK_MINOR 0u
#define AN_FRAMEWORK_TAG UINT64_C(0x414e4652414d4531)

typedef struct AnFrameworkSubscription {
  uint64_t interface_tag, owner_generation, session_generation;
  uint32_t slot, generation;
} AnFrameworkSubscription;
typedef struct AnFrameworkTickV1 {
  AnHeader header;
  uint32_t reserved;
  uint64_t tick, delta_ns, elapsed_ns;
} AnFrameworkTickV1;
typedef AnStatus (AN_CALL *AnFrameworkCallback)(void *, const AnFrameworkTickV1 *);
typedef AnStatus (AN_CALL *AnFrameworkSubscribeFn)(void *, AnFrameworkCallback, void *, AnFrameworkSubscription *, uint32_t);
typedef AnStatus (AN_CALL *AnFrameworkCleanupFn)(void *, AnFrameworkSubscription, AnSubscriptionStateV1 *, uint32_t);
typedef struct AnFrameworkV1 {
  AnHeader header;
  AnFrameworkSubscribeFn subscribe_update;
  AnFrameworkSubscribeFn run_on_next_tick;
  AnFrameworkCleanupFn unsubscribe;
  AnFrameworkCleanupFn quiescence;
  AnStatus (AN_CALL *release)(void *, AnFrameworkSubscription);
  AnStatus (AN_CALL *is_framework_thread)(void *, uint32_t *, uint32_t);
} AnFrameworkV1;

/* v1.0. Driven by the selected game's update loop, not a timer or renderer.
 * Callbacks run synchronously before the original engine update; queued
 * one-shot tasks run before update listeners. Registrations created during a
 * tick become eligible next tick. No immediate execution or blocking wait API.
 * This explicit opt-in may overlap render callbacks: synchronize shared plugin
 * state. Never wait for a render callback or a future tick from this callback.
 * Other APIs retain their normal thread/scope/lifetime rules; the tick pointer
 * is borrowed until return and its values may be copied. Start completes before
 * delivery; stop waits nonblockingly for admitted callbacks before being called.
 * A one-shot closes when admitted but must still be released after quiescence.
 * Up to 128 outstanding update/task handles per session; unreleased tasks count.
 * Unsubscribe/cleanup remain available for recognized owned revoked contexts.
 */
#ifdef __cplusplus
}
#endif
#endif
