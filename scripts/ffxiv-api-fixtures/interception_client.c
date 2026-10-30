/* Independent C consumer: mutation and suppression must change the actual C
 * native original, not only a Rust packet inspected inside a test. */
#include "andromeda_ffxiv_interception.h"
#include <windows.h>
#include <stdatomic.h>
#include <stddef.h>
#include <string.h>
_Static_assert(sizeof(AnInterceptionSubscription) == 32, "interception handle");
_Static_assert(sizeof(AnInterceptionOperationV1) == 32, "operation");
_Static_assert(sizeof(AnInterceptionEventV1) == 48, "event");
_Static_assert(sizeof(AnInterceptionDecisionV1) == 24, "decision");
_Static_assert(sizeof(AnInterceptionV1) == 56, "table");
_Static_assert(offsetof(AnInterceptionEventV1, payload) == 32, "payload offset");
_Static_assert(sizeof(AnFfxivClassChangePresentationV1) == 4, "game schema");
extern uint32_t producer_counter(uint32_t kind);
static const AnInterceptionV1 *API;
static void *CONTEXTS[2];
static AnInterceptionSubscription HANDLES[3];
static AnInterceptionSubscription CONTROL;
static _Atomic uint64_t A_CALLS, B_CALLS, POSTS, ERRORS;
static _Atomic uint32_t MODE;
static DWORD BIND_THREAD;
static uint64_t CURRENT_INVOCATION;
static uint32_t BEFORE_ORIGINAL, LAST_FLAGS, LAST_PAYLOAD;
static void check(const AnInterceptionEventV1 *event) {
  if (event->header.struct_size != 48 || event->header.major != 1 ||
      event->operation != AN_FFXIV_CLASS_CHANGE_PRESENTATION || event->payload_size != 4 ||
      GetCurrentThreadId() == BIND_THREAD || !event->invocation) atomic_fetch_add(&ERRORS, 1);
}
static AnStatus AN_CALL a(void *user, const AnInterceptionEventV1 *event, AnInterceptionDecisionV1 *decision) {
  (void)user; check(event); atomic_fetch_add(&A_CALLS, 1);
  AnFfxivClassChangePresentationV1 value;
  memcpy(&value, event->payload, sizeof(value));
  uint32_t mode = atomic_load(&MODE);
  value.class_job_id += mode == 2 ? 1000 : 10;
  memcpy(event->payload, &value, sizeof(value));
  if (mode == 1 || mode == 2) decision->action = AN_INTERCEPTION_SUPPRESS;
  return mode == 2 ? AN_STATUS_FAULT : AN_OK;
}
static AnStatus AN_CALL b(void *user, const AnInterceptionEventV1 *event, AnInterceptionDecisionV1 *decision) {
  (void)user; (void)decision; check(event); atomic_fetch_add(&B_CALLS, 1);
  /* This lookup must not deadlock on a registry lock held across callbacks. */
  AnInterceptionOperationV1 operation;
  if (API->describe(CONTEXTS[1], event->operation, &operation, sizeof(operation)) != AN_OK ||
      operation.payload_size != 4 || operation.capabilities != (AN_INTERCEPTION_MUTATE_PRE | AN_INTERCEPTION_CAN_SUPPRESS))
    atomic_fetch_add(&ERRORS, 1);
  BEFORE_ORIGINAL = producer_counter(5);
  CURRENT_INVOCATION = event->invocation;
  AnFfxivClassChangePresentationV1 value;
  memcpy(&value, event->payload, sizeof(value)); value.class_job_id++;
  memcpy(event->payload, &value, sizeof(value));
  return AN_OK;
}
static AnStatus AN_CALL post(void *user, const AnInterceptionEventV1 *event, AnInterceptionDecisionV1 *decision) {
  (void)user; (void)decision; check(event); atomic_fetch_add(&POSTS, 1);
  AnFfxivClassChangePresentationV1 value;
  memcpy(&value, event->payload, sizeof(value));
  LAST_PAYLOAD = value.class_job_id; LAST_FLAGS = event->flags;
  uint32_t original = !!(event->flags & AN_INTERCEPTION_ORIGINAL_CALLED);
  if (event->phase != AN_INTERCEPTION_POST || (event->flags & AN_INTERCEPTION_PAYLOAD_MUTABLE) ||
      CURRENT_INVOCATION != event->invocation || producer_counter(5) != BEFORE_ORIGINAL + original)
    atomic_fetch_add(&ERRORS, 1);
  if (original && producer_counter(6) != value.class_job_id) atomic_fetch_add(&ERRORS, 1);
  return AN_OK;
}
__declspec(dllexport) AnStatus interception_client_begin(const AnInterceptionV1 *api, void *first, void *second) {
  API = api; CONTEXTS[0] = first; CONTEXTS[1] = second; BIND_THREAD = GetCurrentThreadId();
  atomic_store(&A_CALLS,0); atomic_store(&B_CALLS,0); atomic_store(&POSTS,0); atomic_store(&ERRORS,0); atomic_store(&MODE,0);
  AnStatus status = api->subscribe(first, AN_FFXIV_CLASS_CHANGE_PRESENTATION, AN_INTERCEPTION_PRE, a, NULL, &HANDLES[0], sizeof(HANDLES[0]));
  if (status != AN_OK) return status;
  status = api->subscribe(second, AN_FFXIV_CLASS_CHANGE_PRESENTATION, AN_INTERCEPTION_PRE, b, NULL, &HANDLES[1], sizeof(HANDLES[1]));
  if (status != AN_OK) return status;
  return api->subscribe(second, AN_FFXIV_CLASS_CHANGE_PRESENTATION, AN_INTERCEPTION_POST, post, NULL, &HANDLES[2], sizeof(HANDLES[2]));
}
__declspec(dllexport) void interception_client_mode(uint32_t mode) { atomic_store(&MODE,mode); }
__declspec(dllexport) void interception_client_probe(uint64_t *out) {
  out[0]=atomic_load(&A_CALLS); out[1]=atomic_load(&B_CALLS); out[2]=atomic_load(&POSTS); out[3]=atomic_load(&ERRORS);
  out[4]=LAST_FLAGS; out[5]=LAST_PAYLOAD;
}
__declspec(dllexport) AnStatus interception_client_end(void) {
  for (unsigned i=0;i<3;i++) {
    AnSubscriptionStateV1 state;
    void *context = CONTEXTS[i ? 1 : 0];
    AnStatus status = API->unsubscribe(context,HANDLES[i],&state,sizeof(state));
    if (status != AN_OK || state.flags != (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) return AN_STATUS_FAULT;
    status=API->release(context,HANDLES[i]); if (status != AN_OK) return status;
  }
  return AN_OK;
}
/* A new, independent registration remains live after the original handles are
 * released. It proves the stopped consumer is quiet while the source is still
 * delivering, and later makes runtime/provider bypass controls non-vacuous. */
__declspec(dllexport) AnStatus interception_client_control_begin(void) {
  return API->subscribe(CONTEXTS[1], AN_FFXIV_CLASS_CHANGE_PRESENTATION, AN_INTERCEPTION_PRE,
                        b, NULL, &CONTROL, sizeof(CONTROL));
}
__declspec(dllexport) AnStatus interception_client_control_end(void) {
  AnSubscriptionStateV1 state;
  AnStatus status = API->unsubscribe(CONTEXTS[1], CONTROL, &state, sizeof(state));
  if (status != AN_OK || state.flags != (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) return AN_STATUS_FAULT;
  return API->release(CONTEXTS[1], CONTROL);
}
