#include <stddef.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include "andromeda.h"
#include "andromeda_ffxiv_client_state.h"

_Static_assert(sizeof(AnFfxivClientStateSubscription) == 32, "typed handle ABI");
_Static_assert(sizeof(AnFfxivClientStateSnapshotV1) == 48, "snapshot ABI");
_Static_assert(sizeof(AnFfxivClientStateEventV1) == 64, "event ABI");
_Static_assert(sizeof(AnFfxivClientStateV1) == 56, "table ABI");
_Static_assert(offsetof(AnFfxivClientStateV1, snapshot) == 16, "snapshot offset");
_Static_assert(offsetof(AnFfxivClientStateEventV1, logout_type) == 56, "logout offset");

static struct {
  const AnHostV1 *host;
  const AnUiV1 *ui;
  const AnFfxivClientStateV1 *events;
  AnFfxivClientStateSubscription subscription;
  uint64_t logins, logouts, resyncs, sequence, lost;
  uint32_t state, flags, started;
  int32_t logout_type, logout_code;
} state;

static AnStr text(const char *s) { AnStr result = {(const uint8_t *)s, (uint64_t)strlen(s)}; return result; }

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
  AnFfxivClientStateSnapshotV1 initial;
  status = state.events->subscribe(host->session_context, observed, &state, &state.subscription, sizeof(state.subscription), &initial, sizeof(initial));
  if (status != AN_OK) return status;
  state.sequence = initial.sequence;
  state.state = initial.state;
  /* The initial snapshot is not a Login and is not counted as one. */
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
  return state.ui->label(frame, scope, text(line));
}
static AnStatus AN_CALL frame(void *context, uint64_t frame_token, uint64_t scope_token) {
  if (context != &state || !state.started) return AN_STATUS_NOT_READY;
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
  if (state.started) {
    AnSubscriptionStateV1 cleanup;
    AnStatus status = state.events->unsubscribe(state.host->session_context, state.subscription, &cleanup, sizeof(cleanup));
    if (status != AN_OK) return status;
    status = state.events->quiescence(state.host->session_context, state.subscription, &cleanup, sizeof(cleanup));
    if (status != AN_OK || !(cleanup.flags & AN_SUBSCRIPTION_QUIESCENT)) return status == AN_OK ? AN_STATUS_NOT_READY : status;
    status = state.events->release(state.host->session_context, state.subscription);
    if (status != AN_OK) return status;
  }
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

/* Read-only counters make the unchanged real example observable to the fixture. */
AN_EXPORT void AN_CALL andromeda_ffxiv_events_probe(uint64_t *values) {
  values[0] = state.logins; values[1] = state.logouts; values[2] = state.resyncs;
  values[3] = state.sequence; values[4] = state.lost;
  values[5] = (uint32_t)state.logout_type; values[6] = (uint32_t)state.logout_code;
}
