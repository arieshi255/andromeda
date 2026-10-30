/* Independent native consumer of the game-neutral update ABI. */
#include "../../andromeda-abi/include/andromeda_framework.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>

_Static_assert(sizeof(AnFrameworkSubscription) == 32, "framework handle ABI");
_Static_assert(sizeof(AnFrameworkTickV1) == 40, "framework tick ABI");
_Static_assert(sizeof(AnFrameworkV1) == 64, "framework table ABI");
_Static_assert(offsetof(AnFrameworkTickV1, tick) == 16, "framework tick offset");
_Static_assert(offsetof(AnFrameworkV1, is_framework_thread) == 56, "framework table offset");

extern uint32_t producer_counter(uint32_t kind);
static const AnFrameworkV1 *API;
static void *SESSION_CONTEXT;
static AnFrameworkSubscription HANDLES[3];
static _Atomic uint64_t UPDATES, TASKS, ERRORS, LAST_THREAD;
static DWORD BIND_THREAD;
static uint64_t FIRST_KIND, FIRST_TASK_TICK, SECOND_TASK_TICK;

static void check(const AnFrameworkTickV1 *tick) {
  uint32_t on_thread = 0;
  if (tick->header.struct_size != 40 || tick->header.major != 1 || !tick->tick || tick->reserved ||
      API->is_framework_thread(SESSION_CONTEXT, &on_thread, sizeof(on_thread)) != AN_OK || !on_thread ||
      GetCurrentThreadId() == BIND_THREAD) atomic_fetch_add(&ERRORS, 1);
  atomic_store(&LAST_THREAD, GetCurrentThreadId());
}
static AnStatus AN_CALL task(void *user, const AnFrameworkTickV1 *tick) {
  (void)user;
  check(tick);
  uint64_t number = atomic_fetch_add(&TASKS, 1);
  if (!number) { FIRST_KIND = 1; FIRST_TASK_TICK = tick->tick; }
  else if (number == 1) SECOND_TASK_TICK = tick->tick;
  return AN_OK;
}
static AnStatus AN_CALL update(void *user, const AnFrameworkTickV1 *tick) {
  (void)user;
  check(tick);
  uint64_t number = atomic_fetch_add(&UPDATES, 1);
  if (!number && atomic_load(&TASKS) != 1) atomic_fetch_add(&ERRORS, 1);
  /* The callback must run before, not after, its original Tick. */
  if (producer_counter(0) != number) atomic_fetch_add(&ERRORS, 1);
  if (!number && API->run_on_next_tick(SESSION_CONTEXT, task, NULL, &HANDLES[2], sizeof(HANDLES[2])) != AN_OK)
    atomic_fetch_add(&ERRORS, 1);
  return AN_OK;
}
__declspec(dllexport) AnStatus framework_client_begin(const AnFrameworkV1 *api, void *context) {
  if (!api || api->header.struct_size != sizeof(*api) || api->header.major != 1) return AN_STATUS_VERSION;
  API = api; SESSION_CONTEXT = context; BIND_THREAD = GetCurrentThreadId();
  atomic_store(&UPDATES, 0); atomic_store(&TASKS, 0); atomic_store(&ERRORS, 0); atomic_store(&LAST_THREAD, 0);
  FIRST_KIND = FIRST_TASK_TICK = SECOND_TASK_TICK = 0;
  uint32_t affinity = 99;
  if (api->is_framework_thread(context, &affinity, sizeof(affinity)) != AN_OK || affinity) return AN_STATUS_FAULT;
  AnStatus status = api->subscribe_update(context, update, NULL, &HANDLES[0], sizeof(HANDLES[0]));
  if (status != AN_OK) return status;
  return api->run_on_next_tick(context, task, NULL, &HANDLES[1], sizeof(HANDLES[1]));
}
__declspec(dllexport) void framework_client_probe(uint64_t *out) {
  out[0] = atomic_load(&UPDATES); out[1] = atomic_load(&TASKS); out[2] = atomic_load(&ERRORS);
  out[3] = BIND_THREAD; out[4] = atomic_load(&LAST_THREAD); out[5] = FIRST_KIND;
  out[6] = FIRST_TASK_TICK; out[7] = SECOND_TASK_TICK;
}
__declspec(dllexport) AnStatus framework_client_end(void) {
  for (unsigned i = 0; i < 3; ++i) {
    AnSubscriptionStateV1 state;
    AnStatus status = API->unsubscribe(SESSION_CONTEXT, HANDLES[i], &state, sizeof(state));
    if (status != AN_OK || state.flags != (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) return AN_STATUS_FAULT;
    status = API->release(SESSION_CONTEXT, HANDLES[i]);
    if (status != AN_OK) return status;
  }
  return AN_OK;
}
