#include "andromeda.h"
#include "andromeda_ffxiv_presence_state.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

typedef AnStatus (AN_CALL *AnEntryFn)(uint32_t, const AnHeader *, void *, uint32_t);

typedef struct FixtureContext {
    const char *scenario;
    uint32_t query_count;
    uint32_t presence_query_count;
    uint32_t ui_query_count;
    uint32_t command_query_count;
    uint32_t snapshot_count;
    uint32_t ui_table_valid;
    AnFfxivPresenceStateV1 last_state;
} FixtureContext;

static AnStatus AN_CALL fixture_log(void *context, uint32_t level, AnStr message) {
    (void)context;
    (void)level;
    (void)message;
    return AN_OK;
}

static int span_equals(AnStr value, const char *expected) {
    size_t length = strlen(expected);
    return value.ptr != NULL && value.len == (uint64_t)length && memcmp(value.ptr, expected, length) == 0;
}

static void fill_state(AnFfxivPresenceStateV1 *state, const char *scenario) {
    memset(state, 0, sizeof(*state));
    state->header.struct_size = (uint32_t)sizeof(*state);
    state->header.major = AN_FFXIV_PRESENCE_STATE_MAJOR;
    state->header.minor = AN_FFXIV_PRESENCE_STATE_MINOR;
    state->flags = AN_FFXIV_PRESENCE_FLAG_PRODUCER_READY |
                   AN_FFXIV_PRESENCE_FLAG_STATE_KNOWN |
                   AN_FFXIV_PRESENCE_FLAG_CHARACTER_CONTINUITY;
    state->owner_generation = 7;
    state->sample_sequence = 42;
    state->continuity_epoch = 3;
    state->sample_age_millis = strcmp(scenario, "stale") == 0 ? 6001 : 100;
    state->known = AN_FFXIV_PRESENCE_KNOWN_CHARACTER_NAME |
                  AN_FFXIV_PRESENCE_KNOWN_FREE_COMPANY_TAG |
                  AN_FFXIV_PRESENCE_KNOWN_CURRENT_WORLD |
                  AN_FFXIV_PRESENCE_KNOWN_HOME_WORLD |
                  AN_FFXIV_PRESENCE_KNOWN_JOB |
                  AN_FFXIV_PRESENCE_KNOWN_LEVEL |
                  AN_FFXIV_PRESENCE_KNOWN_ONLINE |
                  AN_FFXIV_PRESENCE_KNOWN_CONDITIONS |
                  AN_FFXIV_PRESENCE_KNOWN_LOADING |
                  AN_FFXIV_PRESENCE_KNOWN_TERRITORY |
                  AN_FFXIV_PRESENCE_KNOWN_ONLINE_STATUS_ID;
    state->content_id = UINT64_C(0x123456789abcdef0);
    memcpy(state->character_name, "Fixture Alice", sizeof("Fixture Alice") - 1);
    memcpy(state->free_company_tag, "FIX", sizeof("FIX") - 1);
    state->current_world_id = 42;
    state->home_world_id = 43;
    state->job_id = 19;
    state->level = 100;
    state->online_state = AN_FFXIV_PRESENCE_ONLINE_ONLINE;
    state->loading_state = AN_FFXIV_PRESENCE_LOADING_LOADED;
    state->online_status_id = 10;
    state->territory_id = 1187;
    state->map_id = 2;
}

static AnStatus AN_CALL fixture_snapshot(void *opaque, AnFfxivPresenceStateV1 *out, uint32_t capacity) {
    FixtureContext *context = (FixtureContext *)opaque;
    context->snapshot_count++;
    if (strcmp(context->scenario, "revoked") == 0) {
        printf("RICHPRESENCE_CALLBACK_BODY_DONE scenario=revoked status=revoked count=%u\n",
               context->snapshot_count);
        fflush(stdout);
        return AN_STATUS_REVOKED;
    }
    if (out == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    if (capacity < (uint32_t)sizeof(*out)) {
        return AN_STATUS_BUFFER_TOO_SMALL;
    }
    fill_state(out, context->scenario);
    context->last_state = *out;
    printf("RICHPRESENCE_CALLBACK_BODY_DONE scenario=%s status=ok sequence=%llu known=0x%llx age=%llu name=Fixture_Alice\n",
           context->scenario,
           (unsigned long long)out->sample_sequence,
           (unsigned long long)out->known,
           (unsigned long long)out->sample_age_millis);
    fflush(stdout);
    return AN_OK;
}

static AnStatus AN_CALL fixture_panel(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                      AnStr title, AnUiScopeFn body, void *user) {
    (void)frame_token; (void)scope_token; (void)id; (void)title; (void)body; (void)user;
    return AN_OK;
}

static AnStatus AN_CALL fixture_label(uint64_t frame_token, uint64_t scope_token, AnStr text) {
    (void)frame_token; (void)scope_token; (void)text;
    return AN_OK;
}

static AnStatus AN_CALL fixture_button(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                       AnStr text, uint8_t *clicked) {
    (void)frame_token; (void)scope_token; (void)id; (void)text;
    if (clicked == NULL) return AN_STATUS_INVALID_ARGUMENT;
    *clicked = 0;
    return AN_OK;
}

static AnStatus AN_CALL fixture_checkbox(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                         AnStr text, uint8_t *value) {
    (void)frame_token; (void)scope_token; (void)id; (void)text;
    if (value == NULL) return AN_STATUS_INVALID_ARGUMENT;
    return AN_OK;
}

static AnStatus AN_CALL fixture_slider(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                       AnStr text, float *value, float min, float max) {
    (void)frame_token; (void)scope_token; (void)id; (void)text; (void)min; (void)max;
    if (value == NULL) return AN_STATUS_INVALID_ARGUMENT;
    return AN_OK;
}

static AnStatus AN_CALL fixture_panel_ex(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                         AnStr title, uint32_t options, uint8_t *is_open,
                                         AnUiScopeFn body, void *user, AnUiCloseFn on_close,
                                         void *close_user) {
    (void)frame_token; (void)scope_token; (void)id; (void)title; (void)options;
    (void)body; (void)user; (void)on_close; (void)close_user;
    if (is_open == NULL) return AN_STATUS_INVALID_ARGUMENT;
    return AN_OK;
}

static AnStatus AN_CALL fixture_input_text(uint64_t frame_token, uint64_t scope_token, uint64_t id,
                                           AnStr label, uint8_t *bytes, uint32_t *length,
                                           uint32_t capacity, uint8_t *changed) {
    (void)frame_token; (void)scope_token; (void)id; (void)label; (void)bytes; (void)capacity;
    if (length == NULL || changed == NULL) return AN_STATUS_INVALID_ARGUMENT;
    *changed = 0;
    return AN_OK;
}

static AnUiV1 fixture_ui;
static AnFfxivPresenceStateV1Table fixture_presence;
static AnFfxivPresenceStateV1Table wrong_version_presence;

static AnStatus AN_CALL fixture_query(void *opaque, AnStr name, uint32_t major, uint32_t minor,
                                      uint32_t minimum_size, const void **output) {
    FixtureContext *context = (FixtureContext *)opaque;
    (void)major;
    (void)minor;
    (void)minimum_size;
    context->query_count++;
    if (output == NULL) return AN_STATUS_INVALID_ARGUMENT;
    *output = NULL;
    if (span_equals(name, AN_FFXIV_PRESENCE_STATE_NAMESPACE)) {
        context->presence_query_count++;
        if (strcmp(context->scenario, "absent") == 0) return AN_STATUS_NOT_FOUND;
        if (strcmp(context->scenario, "wrong-version") == 0) {
            *output = &wrong_version_presence;
        } else {
            *output = &fixture_presence;
        }
        return AN_OK;
    }
    if (span_equals(name, "ui.immediate")) {
        context->ui_query_count++;
        context->ui_table_valid = fixture_ui.panel != NULL && fixture_ui.label != NULL &&
                                  fixture_ui.button != NULL && fixture_ui.checkbox != NULL &&
                                  fixture_ui.slider_f32 != NULL && fixture_ui.panel_ex != NULL &&
                                  fixture_ui.input_text != NULL;
        *output = &fixture_ui;
        return AN_OK;
    }
    if (span_equals(name, "game.commands")) {
        context->command_query_count++;
        return AN_STATUS_NOT_FOUND;
    }
    return AN_STATUS_NOT_FOUND;
}

static int expected_start_status(const char *scenario) {
    if (strcmp(scenario, "absent") == 0) return AN_STATUS_NOT_FOUND;
    if (strcmp(scenario, "wrong-version") == 0) return AN_STATUS_VERSION;
    return AN_OK;
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: richpresence-host.exe DLL SCENARIO\n");
        return 2;
    }
    const char *dll_path = argv[1];
    const char *scenario = argv[2];
    if (strcmp(scenario, "positive") != 0 && strcmp(scenario, "stale") != 0 &&
        strcmp(scenario, "revoked") != 0 && strcmp(scenario, "absent") != 0 &&
        strcmp(scenario, "wrong-version") != 0) {
        fprintf(stderr, "unknown scenario: %s\n", scenario);
        return 2;
    }

    fixture_presence.header.struct_size = (uint32_t)sizeof(fixture_presence);
    fixture_presence.header.major = AN_FFXIV_PRESENCE_STATE_MAJOR;
    fixture_presence.header.minor = AN_FFXIV_PRESENCE_STATE_MINOR;
    fixture_presence.snapshot = fixture_snapshot;
    wrong_version_presence = fixture_presence;
    wrong_version_presence.header.major = 2;
    fixture_ui.header.struct_size = (uint32_t)sizeof(fixture_ui);
    fixture_ui.header.major = AN_ABI_MAJOR;
    fixture_ui.header.minor = AN_ABI_MINOR;
    fixture_ui.panel = fixture_panel;
    fixture_ui.label = fixture_label;
    fixture_ui.button = fixture_button;
    fixture_ui.checkbox = fixture_checkbox;
    fixture_ui.slider_f32 = fixture_slider;
    fixture_ui.panel_ex = fixture_panel_ex;
    fixture_ui.input_text = fixture_input_text;

    FixtureContext context;
    memset(&context, 0, sizeof(context));
    context.scenario = scenario;
    AnHostV1 host;
    memset(&host, 0, sizeof(host));
    host.header.struct_size = (uint32_t)sizeof(host);
    host.header.major = AN_ABI_MAJOR;
    host.header.minor = AN_ABI_MINOR;
    host.session_context = &context;
    host.log = fixture_log;
    host.query_interface = fixture_query;

    HMODULE module = LoadLibraryA(dll_path);
    if (module == NULL) {
        fprintf(stderr, "LoadLibraryA failed: %lu\n", (unsigned long)GetLastError());
        return 1;
    }
    FARPROC symbol = GetProcAddress(module, "andromeda_plugin_entry");
    if (symbol == NULL) {
        fprintf(stderr, "andromeda_plugin_entry export missing\n");
        return 1;
    }
    AnEntryFn entry;
    if (sizeof(entry) != sizeof(symbol)) {
        fprintf(stderr, "unexpected function pointer representation\n");
        return 1;
    }
    memcpy(&entry, &symbol, sizeof(entry));
    AnPluginV1 descriptor;
    memset(&descriptor, 0, sizeof(descriptor));
    AnStatus entry_status = entry(AN_ABI_MAJOR, &host.header, &descriptor, (uint32_t)sizeof(descriptor));
    if (entry_status != AN_OK) {
        fprintf(stderr, "entry failed: %d\n", (int)entry_status);
        return 1;
    }
    if (descriptor.start == NULL || descriptor.frame == NULL || descriptor.stop == NULL) {
        fprintf(stderr, "entry returned incomplete lifecycle descriptor\n");
        return 1;
    }

    AnStatus start_status = descriptor.start(descriptor.plugin_context, &host);
    int expected = expected_start_status(scenario);
    if (start_status != expected) {
        fprintf(stderr, "start status=%d expected=%d\n", (int)start_status, expected);
        return 1;
    }
    if (expected == AN_OK) {
        AnStatus frame_status = descriptor.frame(descriptor.plugin_context, 1001, 2002);
        if (frame_status != AN_OK) {
            fprintf(stderr, "frame status=%d\n", (int)frame_status);
            return 1;
        }
        if (strcmp(scenario, "revoked") == 0) {
            if (descriptor.frame(descriptor.plugin_context, 1002, 2003) != AN_OK || context.snapshot_count != 1) {
                fprintf(stderr, "revocation did not disable subsequent snapshot calls\n");
                return 1;
            }
        }
        /* Let the detached worker consume the copied mailbox state before the
         * cooperative stop; consent remains disabled, so no transport is made. */
        Sleep(150);
    }
    AnStatus stop_status = descriptor.stop(descriptor.plugin_context, 77);
    if (stop_status != AN_OK) {
        fprintf(stderr, "stop status=%d\n", (int)stop_status);
        return 1;
    }
    Sleep(100);
    int resident = GetModuleHandleA("andromeda_richpresence.dll") != NULL;
    if (!resident) {
        fprintf(stderr, "plugin DLL was unloaded before process exit\n");
        return 1;
    }
    printf("RICHPRESENCE_HOST_BODY_DONE scenario=%s entry=0 start=%d frame=%s stop=%d resident=%d queries=%u presence_queries=%u ui_queries=%u command_queries=%u snapshots=%u ui_valid=%u known=0x%llx age=%llu\n",
           scenario, (int)start_status, expected == AN_OK ? "ok" : "not-run", (int)stop_status, resident,
           context.query_count, context.presence_query_count, context.ui_query_count,
           context.command_query_count, context.snapshot_count, context.ui_table_valid,
           (unsigned long long)context.last_state.known,
           (unsigned long long)context.last_state.sample_age_millis);
    fflush(stdout);
    return 0;
}
