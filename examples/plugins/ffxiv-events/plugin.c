#include <stddef.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdatomic.h>
#include <string.h>
#include "andromeda.h"
#include "andromeda_framework.h"
#include "andromeda_ffxiv_client_state.h"

_Static_assert(sizeof(AnFfxivClientStateSubscription) == 32, "typed handle ABI");
_Static_assert(sizeof(AnFfxivClientStateSnapshotV1) == 48, "snapshot ABI");
_Static_assert(sizeof(AnFfxivClientStateEventV1) == 64, "event ABI");
_Static_assert(sizeof(AnFfxivClientStateV1) == 56, "table ABI");
_Static_assert(offsetof(AnFfxivClientStateV1, snapshot) == 16, "snapshot offset");
_Static_assert(offsetof(AnFfxivClientStateEventV1, logout_type) == 56, "logout offset");
_Static_assert(sizeof(AnFrameworkSubscription) == 32, "framework handle ABI");
_Static_assert(sizeof(AnFrameworkTickV1) == 40, "framework tick ABI");
_Static_assert(sizeof(AnFrameworkV1) == 64, "framework table ABI");
_Static_assert(ATOMIC_LLONG_LOCK_FREE == 2, "Windows x64 counters must not use a shared render/game lock");

enum { UPDATE, START_TASK, DEFERRED_TASK, FRAMEWORK_HANDLES };

static struct {
  const AnHostV1 *host;
  const AnUiV1 *ui;
  const AnFfxivClientStateV1 *events;
  const AnFrameworkV1 *framework;
  AnFfxivClientStateSubscription subscription;
  AnFrameworkSubscription framework_handles[FRAMEWORK_HANDLES];
  uint64_t logins, logouts, resyncs, sequence, lost;
  uint32_t state, flags, started, events_owned;
  int32_t logout_type, logout_code;
} state;

/* Framework callbacks may overlap frame(). These are independent atomic
 * statistics, not a coherent game-state snapshot. Host/table pointers are
 * immutable from successful start until native callbacks have quiesced. */
static struct {
  _Atomic uint64_t updates, tasks, tick, delta_ns, elapsed_ns;
  _Atomic uint64_t startup_tick, queued_from_tick, deferred_tick, first_update_tick;
  _Atomic uint64_t tasks_before_first_update, affinity_checks;
  _Atomic uint32_t owned_handles;
} framework_stats;

static AnStr text(const char *s) { AnStr result = {(const uint8_t *)s, (uint64_t)strlen(s)}; return result; }

static AnStatus check_framework_tick(void *userdata, const AnFrameworkTickV1 *tick) {
  if (userdata != &state || tick == NULL || tick->header.major != AN_FRAMEWORK_MAJOR ||
      tick->header.struct_size < sizeof(*tick) || tick->reserved != 0) return AN_STATUS_INVALID_ARGUMENT;
  uint32_t on_thread = 0;
  AnStatus status = state.framework->is_framework_thread(state.host->session_context, &on_thread, sizeof(on_thread));
  if (status != AN_OK) return status;
  if (!on_thread) return AN_STATUS_FAULT;
  atomic_fetch_add_explicit(&framework_stats.affinity_checks, 1, memory_order_relaxed);
  return AN_OK;
}

static AnStatus AN_CALL startup_task(void *userdata, const AnFrameworkTickV1 *tick) {
  AnStatus status = check_framework_tick(userdata, tick);
  if (status != AN_OK) return status == AN_STATUS_REVOKED ? AN_OK : status;
  /* Runs once on the first eligible native tick, before update listeners.
   * Native APIs may be used here under their ordinary rules. No frame UI. */
  atomic_store_explicit(&framework_stats.startup_tick, tick->tick, memory_order_relaxed);
  atomic_fetch_add_explicit(&framework_stats.tasks, 1, memory_order_relaxed);
  return AN_OK;
}

static AnStatus AN_CALL deferred_task(void *userdata, const AnFrameworkTickV1 *tick) {
  AnStatus status = check_framework_tick(userdata, tick);
  if (status != AN_OK) return status == AN_STATUS_REVOKED ? AN_OK : status;
  atomic_store_explicit(&framework_stats.deferred_tick, tick->tick, memory_order_relaxed);
  atomic_fetch_add_explicit(&framework_stats.tasks, 1, memory_order_relaxed);
  return AN_OK;
}

static AnStatus AN_CALL framework_update(void *userdata, const AnFrameworkTickV1 *tick) {
  AnStatus status = check_framework_tick(userdata, tick);
  if (status != AN_OK) return status == AN_STATUS_REVOKED ? AN_OK : status;
  atomic_store_explicit(&framework_stats.tick, tick->tick, memory_order_relaxed);
  atomic_store_explicit(&framework_stats.delta_ns, tick->delta_ns, memory_order_relaxed);
  atomic_store_explicit(&framework_stats.elapsed_ns, tick->elapsed_ns, memory_order_relaxed);
  if (atomic_fetch_add_explicit(&framework_stats.updates, 1, memory_order_relaxed) != 0) return AN_OK;

  atomic_store_explicit(&framework_stats.first_update_tick, tick->tick, memory_order_relaxed);
  atomic_store_explicit(&framework_stats.tasks_before_first_update,
    atomic_load_explicit(&framework_stats.tasks, memory_order_relaxed), memory_order_relaxed);
  atomic_store_explicit(&framework_stats.queued_from_tick, tick->tick, memory_order_relaxed);
  /* A task queued from this callback is deferred, never invoked inline or
   * during this tick. Keep its handle; do not release your own active callback. */
  status = state.framework->run_on_next_tick(state.host->session_context, deferred_task, &state,
    &state.framework_handles[DEFERRED_TASK], sizeof(state.framework_handles[DEFERRED_TASK]));
  if (status == AN_OK)
    atomic_fetch_or_explicit(&framework_stats.owned_handles, 1u << DEFERRED_TASK, memory_order_release);
  /* Closing admission during normal stop can reject a new registration. */
  return status == AN_STATUS_REVOKED ? AN_OK : status;
}

static AnStatus cleanup_framework_handle(unsigned index, int cancel) {
  uint32_t bit = 1u << index;
  /* Acquire publishes a callback-created handle to the render owner. Only the
   * render owner reclaims handles; callbacks never read them after publishing. */
  if (!(atomic_load_explicit(&framework_stats.owned_handles, memory_order_acquire) & bit)) return AN_OK;
  AnSubscriptionStateV1 cleanup;
  AnStatus status;
  if (cancel) {
    status = state.framework->unsubscribe(state.host->session_context, state.framework_handles[index], &cleanup, sizeof(cleanup));
    if (status != AN_OK) return status;
  }
  status = state.framework->quiescence(state.host->session_context, state.framework_handles[index], &cleanup, sizeof(cleanup));
  if (status != AN_OK) return status;
  if ((cleanup.flags & (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) !=
      (AN_SUBSCRIPTION_CLOSED | AN_SUBSCRIPTION_QUIESCENT)) return cancel ? AN_STATUS_NOT_READY : AN_OK;
  status = state.framework->release(state.host->session_context, state.framework_handles[index]);
  if (status == AN_OK) atomic_fetch_and_explicit(&framework_stats.owned_handles, ~bit, memory_order_relaxed);
  return status;
}

static AnStatus cleanup_subscriptions(void) {
  for (unsigned i = 0; i < FRAMEWORK_HANDLES; i++) {
    AnStatus status = cleanup_framework_handle(i, 1);
    if (status != AN_OK) return status;
  }
  if (state.events_owned) {
    AnSubscriptionStateV1 cleanup;
    AnStatus status = state.events->unsubscribe(state.host->session_context, state.subscription, &cleanup, sizeof(cleanup));
    if (status != AN_OK) return status;
    status = state.events->quiescence(state.host->session_context, state.subscription, &cleanup, sizeof(cleanup));
    if (status != AN_OK || !(cleanup.flags & AN_SUBSCRIPTION_QUIESCENT)) return status == AN_OK ? AN_STATUS_NOT_READY : status;
    status = state.events->release(state.host->session_context, state.subscription);
    if (status != AN_OK) return status;
    state.events_owned = 0;
  }
  return AN_OK;
}

static AnStatus AN_CALL observed(void *userdata, const AnFfxivClientStateEventV1 *event) {
  if (userdata != &state || event == NULL || event->header.major != 1 || event->header.struct_size < sizeof(*event)) return AN_STATUS_INVALID_ARGUMENT;
  /* This example only copies values and draws in frame(). Other plugin APIs
   * remain usable under their own thread/scope/lifetime rules. Copy *event to
   * retain its values; the borrowed event pointer expires on return. */
  state.sequence = event->sequence;
  state.state = event->state;
  state.flags = event->flags;
  state.lost = event->lost_total;
  if (event->kind == AN_FFXIV_LOGIN) state.logins++;
  else if (event->kind == AN_FFXIV_LOGOUT) {
    state.logouts++;
    state.logout_type = event->logout_type;
    state.logout_code = event->logout_code;
  } else if (event->kind == AN_FFXIV_RESYNC) state.resyncs++;
  return AN_OK;
}

static AnStatus AN_CALL start(void *context, const AnHostV1 *host) {
  const void *table = NULL;
  if (context != &state || host == NULL || host->header.major != AN_ABI_MAJOR || host->header.struct_size < sizeof(*host) || host->query_interface == NULL) return AN_STATUS_INVALID_ARGUMENT;
  memset(&state, 0, sizeof(state));
  atomic_init(&framework_stats.updates, 0);
  atomic_init(&framework_stats.tasks, 0);
  atomic_init(&framework_stats.tick, 0);
  atomic_init(&framework_stats.delta_ns, 0);
  atomic_init(&framework_stats.elapsed_ns, 0);
  atomic_init(&framework_stats.startup_tick, 0);
  atomic_init(&framework_stats.queued_from_tick, 0);
  atomic_init(&framework_stats.deferred_tick, 0);
  atomic_init(&framework_stats.first_update_tick, 0);
  atomic_init(&framework_stats.tasks_before_first_update, 0);
  atomic_init(&framework_stats.affinity_checks, 0);
  atomic_init(&framework_stats.owned_handles, 0);
  state.host = host;
  AnStatus status = host->query_interface(host->session_context, text("ui.immediate"), 1, 0, sizeof(AnUiV1), &table);
  if (status != AN_OK || table == NULL) return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
  state.ui = (const AnUiV1 *)table;
  if (state.ui->header.struct_size < sizeof(*state.ui) || state.ui->panel == NULL || state.ui->label == NULL) return AN_STATUS_VERSION;
  table = NULL;
  status = host->query_interface(host->session_context, text(AN_FFXIV_CLIENT_STATE_NAMESPACE), 1, 0, sizeof(AnFfxivClientStateV1), &table);
  if (status != AN_OK || table == NULL) return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
  state.events = (const AnFfxivClientStateV1 *)table;
  if (state.events->header.major != 1 || state.events->header.struct_size < sizeof(*state.events) ||
       state.events->subscribe == NULL || state.events->snapshot == NULL || state.events->unsubscribe == NULL || state.events->quiescence == NULL || state.events->release == NULL) return AN_STATUS_VERSION;
  table = NULL;
  status = host->query_interface(host->session_context, text(AN_FRAMEWORK_NAMESPACE), AN_FRAMEWORK_MAJOR, AN_FRAMEWORK_MINOR, sizeof(AnFrameworkV1), &table);
  if (status != AN_OK || table == NULL) return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
  state.framework = (const AnFrameworkV1 *)table;
  if (state.framework->header.major != AN_FRAMEWORK_MAJOR || state.framework->header.struct_size < sizeof(*state.framework) ||
      state.framework->subscribe_update == NULL || state.framework->run_on_next_tick == NULL || state.framework->is_framework_thread == NULL ||
      state.framework->unsubscribe == NULL || state.framework->quiescence == NULL || state.framework->release == NULL) return AN_STATUS_VERSION;
  AnFfxivClientStateSnapshotV1 initial;
  status = state.events->subscribe(host->session_context, observed, &state, &state.subscription, sizeof(state.subscription), &initial, sizeof(initial));
  if (status != AN_OK) return status;
  state.events_owned = 1;
  state.sequence = initial.sequence;
  state.state = initial.state;
  /* The initial snapshot is not a Login and is not counted as one. */
  status = state.framework->subscribe_update(host->session_context, framework_update, &state,
    &state.framework_handles[UPDATE], sizeof(state.framework_handles[UPDATE]));
  if (status == AN_OK) {
    atomic_fetch_or_explicit(&framework_stats.owned_handles, 1u << UPDATE, memory_order_release);
    status = state.framework->run_on_next_tick(host->session_context, startup_task, &state,
      &state.framework_handles[START_TASK], sizeof(state.framework_handles[START_TASK]));
    if (status == AN_OK)
      atomic_fetch_or_explicit(&framework_stats.owned_handles, 1u << START_TASK, memory_order_release);
  }
  if (status != AN_OK) {
    /* Start failed: callbacks have never activated, but successful earlier
     * registrations still own handles. Roll them back without relying on stop. */
    AnStatus cleanup = cleanup_subscriptions();
    return cleanup == AN_OK ? status : cleanup;
  }
  state.started = 1;
  return AN_OK;
}

static AnStatus AN_CALL panel(uint64_t frame, uint64_t scope, void *userdata) {
  (void)userdata;
  char line[192];
  (void)snprintf(line, sizeof(line), "State: %s | Login: %" PRIu64 " | Logout: %" PRIu64,
    state.state == AN_FFXIV_LOGGED_IN ? "logged in" : state.state == AN_FFXIV_LOGGED_OUT ? "logged out" : "unknown", state.logins, state.logouts);
  AnStatus result = state.ui->label(frame, scope, text(line));
  if (result != AN_OK) return result;
  (void)snprintf(line, sizeof(line), "Logout type/code: %d / %d | Resync: %" PRIu64 " | Lost: %" PRIu64,
    (int)state.logout_type, (int)state.logout_code, state.resyncs, state.lost);
  result = state.ui->label(frame, scope, text(line));
  if (result != AN_OK) return result;
  (void)snprintf(line, sizeof(line), "Framework updates: %" PRIu64 " | Tick: %" PRIu64 " | Delta/elapsed: %.3f / %.3f ms",
    atomic_load_explicit(&framework_stats.updates, memory_order_relaxed),
    atomic_load_explicit(&framework_stats.tick, memory_order_relaxed),
    (double)atomic_load_explicit(&framework_stats.delta_ns, memory_order_relaxed) / 1000000.0,
    (double)atomic_load_explicit(&framework_stats.elapsed_ns, memory_order_relaxed) / 1000000.0);
  result = state.ui->label(frame, scope, text(line));
  if (result != AN_OK) return result;
  (void)snprintf(line, sizeof(line), "One-shots: %" PRIu64 "/2 | Startup tick: %" PRIu64 " | Queued/run: %" PRIu64 " / %" PRIu64,
    atomic_load_explicit(&framework_stats.tasks, memory_order_relaxed),
    atomic_load_explicit(&framework_stats.startup_tick, memory_order_relaxed),
    atomic_load_explicit(&framework_stats.queued_from_tick, memory_order_relaxed),
    atomic_load_explicit(&framework_stats.deferred_tick, memory_order_relaxed));
  return state.ui->label(frame, scope, text(line));
}
static AnStatus AN_CALL frame(void *context, uint64_t frame_token, uint64_t scope_token) {
  if (context != &state || !state.started) return AN_STATUS_NOT_READY;
  /* One-shots close automatically, but retain a quota slot until released.
   * Poll once per frame; an in-flight task is simply left for a later frame. */
  for (unsigned i = START_TASK; i < FRAMEWORK_HANDLES; i++) {
    AnStatus status = cleanup_framework_handle(i, 0);
    if (status != AN_OK) return status;
  }
  /* A producer becoming ready can establish a baseline without a transition.
   * Poll only its cached snapshot; this does not call or read the game. */
  AnFfxivClientStateSnapshotV1 current;
  if (state.events->snapshot(state.host->session_context, &current, sizeof(current)) == AN_OK) {
    state.state = current.state;
  } else {
    state.state = AN_FFXIV_UNKNOWN;
  }
  return state.ui->panel(frame_token, scope_token, 0x46465845564e5431ULL, text("FFXIV events"), panel, NULL);
}
static AnStatus AN_CALL stop(void *context, uint32_t reason) {
  (void)reason;
  if (context != &state) return AN_STATUS_INVALID_ARGUMENT;
  /* The host closes admission and defers stop until native callbacks quiesce.
   * Also cancel queued-but-never-run tasks; never spin or wait for a tick. */
  AnStatus status = cleanup_subscriptions();
  if (status != AN_OK) return status;
  state.started = 0;
  return AN_OK;
}

AN_EXPORT AnStatus AN_CALL andromeda_plugin_entry(uint32_t major, const AnHeader *host, void *output, uint32_t capacity) {
  if (major != AN_ABI_MAJOR) return AN_STATUS_VERSION;
  if (host == NULL || output == NULL) return AN_STATUS_INVALID_ARGUMENT;
  if (capacity < sizeof(AnPluginV1)) return AN_STATUS_BUFFER_TOO_SMALL;
  AnPluginV1 plugin = {{sizeof(AnPluginV1), AN_ABI_MAJOR, AN_ABI_MINOR}, &state, start, frame, stop};
  memcpy(output, &plugin, sizeof(plugin));
  return AN_OK;
}

/* Read-only counters make the actual example observable to the fixture. */
AN_EXPORT void AN_CALL andromeda_ffxiv_events_probe(uint64_t *values) {
  values[0] = state.logins; values[1] = state.logouts; values[2] = state.resyncs;
  values[3] = state.sequence; values[4] = state.lost;
  values[5] = (uint32_t)state.logout_type; values[6] = (uint32_t)state.logout_code;
}

#ifdef ANDROMEDA_EXAMPLE_FIXTURE
/* Test-only observability; normal plugin builds expose no framework probe. */
AN_EXPORT void AN_CALL andromeda_ffxiv_framework_probe(uint64_t *values) {
  values[0] = atomic_load_explicit(&framework_stats.updates, memory_order_relaxed);
  values[1] = atomic_load_explicit(&framework_stats.tasks, memory_order_relaxed);
  values[2] = atomic_load_explicit(&framework_stats.tick, memory_order_relaxed);
  values[3] = atomic_load_explicit(&framework_stats.delta_ns, memory_order_relaxed);
  values[4] = atomic_load_explicit(&framework_stats.elapsed_ns, memory_order_relaxed);
  values[5] = atomic_load_explicit(&framework_stats.startup_tick, memory_order_relaxed);
  values[6] = atomic_load_explicit(&framework_stats.queued_from_tick, memory_order_relaxed);
  values[7] = atomic_load_explicit(&framework_stats.deferred_tick, memory_order_relaxed);
  values[8] = atomic_load_explicit(&framework_stats.first_update_tick, memory_order_relaxed);
  values[9] = atomic_load_explicit(&framework_stats.tasks_before_first_update, memory_order_relaxed);
  values[10] = atomic_load_explicit(&framework_stats.affinity_checks, memory_order_relaxed);
  values[11] = atomic_load_explicit(&framework_stats.owned_handles, memory_order_acquire);
}
#endif
