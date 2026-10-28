#include <stdint.h>
#include <windows.h>

#include "andromeda.h"
#include "andromeda_lifecycle.h"

static const AnHostV1 *g_host;
static const AnLifecycleV1 *g_lifecycle;
static const AnUiV1 *g_ui;
static void *g_context;
static AnSubscription g_subscription;
static uint32_t g_callbacks;
static uint32_t g_callback_entries;
static uint32_t g_forbidden_callback_entries;
static uint32_t g_forbidden_start_entries;
static uint32_t g_entry_calls;
static uint32_t g_start_calls;
static uint32_t g_event_before_frame;
static uint32_t g_order;
static uint32_t g_entry_order;
static uint32_t g_start_order;
static uint32_t g_event_order;
static uint32_t g_first_frame_order;
static uint64_t g_last_readiness;
static uint32_t g_ui_violation;
static uint32_t g_frames;
static uint32_t g_stops;
static DWORD g_callback_thread;
static DWORD g_frame_thread;
static uint64_t g_cached_frame;
static uint64_t g_cached_scope;
static uint32_t g_ui_callback_entries;
static AnStatus g_cached_ui_status;
static AnStatus g_stop_unsubscribe_status;
static AnStatus g_stop_quiescence_status;
static AnStatus g_stop_release_status;
static uint32_t g_stop_flags;
static DWORD g_entry_thread;
static DWORD g_start_thread;
static AnStatus g_entry_lifecycle_status;
static AnStatus g_start_subscription_status;

#if defined(PHASE2_FAIL_START)
#define PHASE2_ID "andromeda.phase2.failed.c"
#elif defined(PHASE2_FAIL_CALLBACK)
#define PHASE2_ID "andromeda.phase2.callback-fail.c"
#elif defined(PHASE2_CONTROL)
#define PHASE2_ID "andromeda.phase2.control.c"
#elif defined(PHASE2_BINDING)
#define PHASE2_ID "andromeda.phase2.binding.c"
#else
#define PHASE2_ID "andromeda.phase2.lifecycle.c"
#endif

static AnStatus AN_CALL cached_ui_body(uint64_t frame_token, uint64_t scope_token, void *user);

static AnStr literal(const char *value) {
    AnStr result = {(const uint8_t *)value, 0};
    while (value[result.len] != '\0') {
        result.len += 1;
    }
    return result;
}

static AnStatus AN_CALL on_lifecycle(void *userdata, const AnLifecycleStateV1 *state) {
    g_callback_entries += 1;
    if (userdata != &g_context || state == NULL || g_host == NULL) {
        g_forbidden_callback_entries += 1;
        return AN_STATUS_FAULT;
    }
    g_callbacks += 1;
    g_last_readiness = state->readiness_bits;
    g_callback_thread = GetCurrentThreadId();
    if (g_event_order == 0) {
        g_event_order = ++g_order;
    }
    if (g_frames == 0) {
        g_event_before_frame += 1;
    }
#if defined(PHASE2_FAIL_CALLBACK)
    return AN_STATUS_FAULT;
#endif
    if (g_ui == NULL) {
        g_ui_violation = 1;
        return AN_STATUS_FAULT;
    }
    if (g_cached_frame == 0 || g_cached_scope == 0) {
        return AN_OK;
    }
    g_cached_ui_status = g_ui->panel(g_cached_frame, g_cached_scope, 7, literal("cached"), cached_ui_body, NULL);
    if (g_cached_ui_status != AN_STATUS_STALE || g_ui_callback_entries != 0) {
        g_ui_violation = 1;
        return AN_STATUS_FAULT;
    }
    return AN_OK;
}

static AnStatus AN_CALL cached_ui_body(uint64_t frame_token, uint64_t scope_token, void *user) {
    (void)frame_token;
    (void)scope_token;
    (void)user;
    g_ui_callback_entries += 1;
    return AN_OK;
}

static AnStatus AN_CALL start(void *context, const AnHostV1 *host) {
    const void *lifecycle = NULL;
    const void *runtime = NULL;
    const void *ui = NULL;
    AnStatus status;
    if (context != g_context || host == NULL || host->query_interface == NULL) {
        g_forbidden_start_entries += 1;
        return AN_STATUS_INVALID_ARGUMENT;
    }
    g_host = host;
    g_start_calls += 1;
    g_start_thread = GetCurrentThreadId();
    g_start_order = ++g_order;
    status = host->query_interface(host->session_context, literal("common.runtime"), 1, 0, sizeof(AnHeader), &runtime);
    if (status != AN_OK || runtime == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    status = host->query_interface(host->session_context, literal("common.lifecycle"), 1, 0,
        sizeof(AnLifecycleV1), &lifecycle);
    if (status != AN_OK || lifecycle == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    g_lifecycle = (const AnLifecycleV1 *)lifecycle;
    status = host->query_interface(host->session_context, literal("ui.immediate"), 1, 0,
        sizeof(AnUiV1), &ui);
    if (status != AN_OK || ui == NULL) {
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    g_ui = (const AnUiV1 *)ui;
    g_callbacks = 0;
    g_callback_entries = 0;
    g_forbidden_callback_entries = 0;
    g_event_before_frame = 0;
    g_event_order = 0;
    g_first_frame_order = 0;
    g_last_readiness = 0;
    g_ui_violation = 0;
    g_frames = 0;
    g_stops = 0;
    g_callback_thread = 0;
    g_frame_thread = 0;
    g_start_subscription_status = AN_STATUS_NOT_READY;
    g_cached_frame = 0;
    g_cached_scope = 0;
    g_ui_callback_entries = 0;
    g_cached_ui_status = AN_STATUS_NOT_READY;
    g_stop_unsubscribe_status = AN_STATUS_NOT_READY;
    g_stop_quiescence_status = AN_STATUS_NOT_READY;
    g_stop_release_status = AN_STATUS_NOT_READY;
    g_stop_flags = 0;
    status = g_lifecycle->subscribe(host->session_context, on_lifecycle, &g_context,
        &g_subscription, sizeof(g_subscription));
    g_start_subscription_status = status;
#if defined(PHASE2_FAIL_START)
    return status == AN_OK ? AN_STATUS_FAULT : status;
#else
    return status;
#endif
}

static AnStatus AN_CALL frame(void *context, uint64_t frame_token, uint64_t scope_token) {
    if (context != g_context || g_host == NULL) {
        return AN_STATUS_NOT_READY;
    }
    g_frames += 1;
    g_frame_thread = GetCurrentThreadId();
    if (g_first_frame_order == 0) {
        g_first_frame_order = ++g_order;
    }
    g_cached_frame = frame_token;
    g_cached_scope = scope_token;
    return AN_OK;
}

static AnStatus AN_CALL stop(void *context, uint32_t reason) {
    AnSubscriptionStateV1 state;
    (void)reason;
    if (context != g_context || g_lifecycle == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    g_stops += 1;
    g_stop_unsubscribe_status = g_lifecycle->unsubscribe(g_host->session_context, g_subscription, &state, sizeof(state));
    if (g_stop_unsubscribe_status == AN_OK) {
        g_stop_flags = state.flags;
        g_stop_quiescence_status = g_lifecycle->quiescence(g_host->session_context, g_subscription, &state, sizeof(state));
    }
    if (g_stop_quiescence_status == AN_OK) {
        g_stop_flags |= state.flags;
        g_stop_release_status = g_lifecycle->release(g_host->session_context, g_subscription);
    }
    g_host = NULL;
    g_lifecycle = NULL;
    return g_stop_release_status;
}

AN_EXPORT uint32_t phase2_fixture_callbacks(void) { return g_callbacks; }
AN_EXPORT uint32_t phase2_fixture_callback_entries(void) { return g_callback_entries; }
AN_EXPORT uint32_t phase2_fixture_forbidden_callback_entries(void) { return g_forbidden_callback_entries; }
AN_EXPORT uint32_t phase2_fixture_forbidden_start_entries(void) { return g_forbidden_start_entries; }
AN_EXPORT uint32_t phase2_fixture_entry_calls(void) { return g_entry_calls; }
AN_EXPORT uint32_t phase2_fixture_start_calls(void) { return g_start_calls; }
AN_EXPORT uint32_t phase2_fixture_event_before_frame(void) { return g_event_before_frame; }
AN_EXPORT uint32_t phase2_fixture_entry_order(void) { return g_entry_order; }
AN_EXPORT uint32_t phase2_fixture_start_order(void) { return g_start_order; }
AN_EXPORT uint32_t phase2_fixture_event_order(void) { return g_event_order; }
AN_EXPORT uint32_t phase2_fixture_first_frame_order(void) { return g_first_frame_order; }
AN_EXPORT uint64_t phase2_fixture_readiness(void) { return g_last_readiness; }
AN_EXPORT uint32_t phase2_fixture_ui_violation(void) { return g_ui_violation; }
AN_EXPORT uint32_t phase2_fixture_frames(void) { return g_frames; }
AN_EXPORT uint32_t phase2_fixture_stops(void) { return g_stops; }
AN_EXPORT DWORD phase2_fixture_callback_thread(void) { return g_callback_thread; }
AN_EXPORT DWORD phase2_fixture_frame_thread(void) { return g_frame_thread; }
AN_EXPORT DWORD phase2_fixture_entry_thread(void) { return g_entry_thread; }
AN_EXPORT DWORD phase2_fixture_start_thread(void) { return g_start_thread; }
AN_EXPORT AnStatus phase2_fixture_entry_lifecycle_status(void) { return g_entry_lifecycle_status; }
AN_EXPORT AnStatus phase2_fixture_start_subscription_status(void) { return g_start_subscription_status; }
AN_EXPORT AnStatus phase2_fixture_cached_ui_status(void) { return g_cached_ui_status; }
AN_EXPORT uint32_t phase2_fixture_ui_callback_entries(void) { return g_ui_callback_entries; }
AN_EXPORT AnStatus phase2_fixture_stop_unsubscribe_status(void) { return g_stop_unsubscribe_status; }
AN_EXPORT AnStatus phase2_fixture_stop_quiescence_status(void) { return g_stop_quiescence_status; }
AN_EXPORT AnStatus phase2_fixture_stop_release_status(void) { return g_stop_release_status; }
AN_EXPORT uint32_t phase2_fixture_stop_flags(void) { return g_stop_flags; }

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(uint32_t requested_major, const AnHeader *host,
    void *output, uint32_t capacity) {
    AnPluginV1 descriptor;
    if (requested_major != AN_ABI_MAJOR || host == NULL || output == NULL || capacity < sizeof(descriptor)) {
        return requested_major == AN_ABI_MAJOR ? AN_STATUS_INVALID_ARGUMENT : AN_STATUS_VERSION;
    }
    g_entry_calls += 1;
    g_entry_thread = GetCurrentThreadId();
    g_entry_order = ++g_order;
    {
        const AnHostV1 *entry_host = (const AnHostV1 *)host;
        const void *entry_lifecycle = NULL;
        g_entry_lifecycle_status = entry_host->query_interface(
            entry_host->session_context, literal("common.lifecycle"), 1, 0,
            sizeof(AnLifecycleV1), &entry_lifecycle);
    }
    g_context = &g_context;
    descriptor.header.struct_size = sizeof(descriptor);
    descriptor.header.major = AN_ABI_MAJOR;
    descriptor.header.minor = AN_ABI_MINOR;
    descriptor.plugin_context = g_context;
    descriptor.start = start;
    descriptor.frame = frame;
    descriptor.stop = stop;
    *(AnPluginV1 *)output = descriptor;
    return AN_OK;
}
