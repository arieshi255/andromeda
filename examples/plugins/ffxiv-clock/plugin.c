/* SPDX-License-Identifier: MIT
 * A small, original example of consuming the generated FFXIV C surface.
 * The clock is deliberately a snapshot: it is not server UTC, Eorzea time,
 * or a thread-safe game-state observation.
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "andromeda.h"
#include "andromeda_ffxiv_native.h"
#include "ffxiv_clock_schema.h"

#define AN_FFXIV_NATIVE "game.ffxiv.native"
#define AN_FFXIV_NATIVE_MAJOR 1u
#define AN_FFXIV_NATIVE_MINOR 0u
#define TM_BYTES 36u

/* Pinned generated STD.Tm: nine sequential int32 values, Pack=4.  This is a
 * copy-format only; the example never treats it as a live native C object. */
typedef struct ClockTmCopy {
    int32_t sec, min, hour, mday, mon, year, wday, yday, isdst;
} ClockTmCopy;
_Static_assert(sizeof(ClockTmCopy) == TM_BYTES, "pinned STD.Tm copy is 36 bytes");

static const AnHostV1 *g_host;
static const AnUiV1 *g_ui;
static const AnNativeApiV1 *g_native;
static void *g_plugin_context;
static AnNativeContext g_native_context;
static uint64_t g_native_token;
static uint8_t g_started;
static uint8_t g_native_available;
static uint8_t g_have_clock;
static ClockTmCopy g_clock;
static char g_clock_text[32] = "--:--:--";
static char g_status_text[96] = "FFXIV time unavailable";
static char g_last_status[96];

static AnStr text(const char *value)
{
    AnStr result = {(const uint8_t *)value, (uint64_t)strlen(value)};
    return result;
}

static void status_text(const char *value)
{
    if (strcmp(g_last_status, value) != 0 && g_host != NULL && g_host->log != NULL) {
        (void)g_host->log(g_host->session_context, 2, text(value));
        (void)snprintf(g_last_status, sizeof(g_last_status), "%s", value);
    }
    (void)snprintf(g_status_text, sizeof(g_status_text), "%s", value);
}

static void drop_native_context(void)
{
    if (g_native_available != 0 && g_native != NULL && g_native->close != NULL && g_host != NULL) {
        (void)g_native->close(g_host->session_context, g_native_token, g_native_context);
    }
    g_native_available = 0;
    g_native = NULL;
    g_native_context = 0;
    g_native_token = 0;
}

static void clear_clock(const char *why)
{
    g_have_clock = 0;
    (void)snprintf(g_clock_text, sizeof(g_clock_text), "--:--:--");
    status_text(why);
}

static int terminal_context_status(AnStatus status)
{
    return status == AN_STATUS_REVOKED || status == AN_STATUS_STALE ||
           status == AN_STATUS_VERSION;
}

static void unavailable(const char *why)
{
    drop_native_context();
    clear_clock(why);
}

static int valid_clock(const ClockTmCopy *tm)
{
    return tm->sec >= 0 && tm->sec <= 60 && tm->min >= 0 && tm->min <= 59 &&
           tm->hour >= 0 && tm->hour <= 23;
}

static AnStatus refresh_clock(void)
{
    AnNativeValueV1 result;
    ClockTmCopy copy;
    uint64_t copied = 0;
    AnStatus status;

    if (g_native == NULL || g_native_available == 0 || g_native->invoke == NULL ||
        g_native->copy_from_native == NULL) {
        clear_clock("FFXIV time unavailable (no native profile)");
        return AN_STATUS_NOT_FOUND;
    }

    /* This generated helper supplies the pinned binding ID and wire contract.
     * GetMacroTime is a static-data route: no receiver, arguments, hooks, or
     * game-thread assumption are introduced by this example. */
    memset(&result, 0, sizeof(result));
    status = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_macrodecoder_getmacrotime_ffxivclientstructs_std_tm_e061c7b55e(
        g_native, g_host->session_context, g_native_token, g_native_context, 0, &result);
    if (status != AN_OK || result.kind != AN_NATIVE_KIND_ADDRESS || result.bits == 0) {
        if (terminal_context_status(status)) {
            unavailable("FFXIV time unavailable (native endpoint revoked)");
        } else {
            clear_clock("FFXIV time unavailable (snapshot read failed)");
        }
        return status == AN_OK ? AN_STATUS_FAULT : status;
    }
    memset(&copy, 0, sizeof(copy));
    status = g_native->copy_from_native(g_host->session_context, g_native_token,
        g_native_context, result.bits, &copy, TM_BYTES, &copied);
    if (status != AN_OK || copied != TM_BYTES || !valid_clock(&copy)) {
        if (terminal_context_status(status)) {
            unavailable("FFXIV time unavailable (native endpoint revoked)");
        } else {
            clear_clock("FFXIV time unavailable (invalid snapshot)");
        }
        return status == AN_OK ? AN_STATUS_FAULT : status;
    }
    memcpy(&g_clock, &copy, sizeof(g_clock));
    (void)snprintf(g_clock_text, sizeof(g_clock_text), "%02d:%02d:%02d",
        g_clock.hour, g_clock.min, g_clock.sec);
    g_have_clock = 1;
    status_text("FFXIV time snapshot ready");
    return AN_OK;
}

static AnStatus AN_CALL draw_panel(uint64_t frame_token, uint64_t scope_token, void *user)
{
    (void)user;
    if (g_ui == NULL || g_ui->label == NULL) {
        return AN_STATUS_UNSUPPORTED;
    }
    if (g_ui->label(frame_token, scope_token, text("MACRO CLOCK")) != AN_OK ||
        g_ui->label(frame_token, scope_token, text(g_clock_text)) != AN_OK ||
        g_ui->label(frame_token, scope_token, text(g_status_text)) != AN_OK) {
        return AN_STATUS_FAULT;
    }
    return AN_OK;
}

static AnStatus AN_CALL plugin_start(void *plugin_context, const AnHostV1 *host)
{
    const void *table = NULL;
    AnStatus status;
    if (host == NULL || plugin_context != g_plugin_context ||
        !an_header_matches(&host->header, UINT32_MAX, AN_ABI_MAJOR, 0) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, session_context), sizeof(host->session_context)) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, log), sizeof(host->log)) ||
        !an_field_present(host->header.struct_size, offsetof(AnHostV1, query_interface), sizeof(host->query_interface)) ||
        host->query_interface == NULL) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    g_host = host;
    g_started = 1;
    g_have_clock = 0;
    g_native_available = 0;
    g_native = NULL;
    g_last_status[0] = '\0';
    (void)snprintf(g_clock_text, sizeof(g_clock_text), "--:--:--");
    status = host->query_interface(host->session_context, text("ui.immediate"), 1, 0,
        sizeof(AnUiV1), &table);
    if (status != AN_OK || table == NULL) {
        g_started = 0;
        g_host = NULL;
        return status == AN_OK ? AN_STATUS_NOT_FOUND : status;
    }
    g_ui = (const AnUiV1 *)table;
    if (!an_header_matches(&g_ui->header, UINT32_MAX, 1, 0) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, panel), sizeof(g_ui->panel)) ||
        !an_field_present(g_ui->header.struct_size, offsetof(AnUiV1, label), sizeof(g_ui->label)) ||
        g_ui->panel == NULL || g_ui->label == NULL) {
        g_ui = NULL;
        g_started = 0;
        g_host = NULL;
        return AN_STATUS_VERSION;
    }

    /* Native FFXIV is optional in the manifest so this example also runs on
     * hosts with the intentionally empty production profile catalog. */
    table = NULL;
    status = host->query_interface(host->session_context, text(AN_FFXIV_NATIVE),
        AN_FFXIV_NATIVE_MAJOR, AN_FFXIV_NATIVE_MINOR, sizeof(AnNativeApiV1), &table);
    if (status == AN_OK && table != NULL) {
        const AnNativeApiV1 *api = (const AnNativeApiV1 *)table;
        if (an_header_matches(&api->header, UINT32_MAX, 1, 0) &&
            an_field_present(api->header.struct_size, offsetof(AnNativeApiV1, open), sizeof(api->open)) &&
            an_field_present(api->header.struct_size, offsetof(AnNativeApiV1, close), sizeof(api->close)) &&
            an_field_present(api->header.struct_size, offsetof(AnNativeApiV1, invoke), sizeof(api->invoke)) &&
            an_field_present(api->header.struct_size, offsetof(AnNativeApiV1, copy_from_native), sizeof(api->copy_from_native)) &&
        api->open != NULL && api->close != NULL && api->invoke != NULL && api->copy_from_native != NULL) {
            status = api->open(host->session_context, api->interface_token,
                &ANDROMEDA_FFXIV_CLOCK_SCHEMA, &g_native_context);
            if (status == AN_OK) {
                g_native = api;
                g_native_token = api->interface_token;
                g_native_available = 1;
            }
        }
    }
    if (g_native_available == 0) {
        unavailable("FFXIV time unavailable (no native profile)");
    }
    return AN_OK;
}

static AnStatus AN_CALL plugin_frame(void *plugin_context, uint64_t frame_token, uint64_t scope_token)
{
    AnStatus status;
    if (!g_started || plugin_context != g_plugin_context || g_host == NULL || g_ui == NULL) {
        return AN_STATUS_NOT_READY;
    }
    (void)refresh_clock();
    status = g_ui->panel(frame_token, scope_token, UINT64_C(0x434c4f434b),
        text("Andromeda / FFXIV"), draw_panel, NULL);
    return status;
}

static AnStatus AN_CALL plugin_stop(void *plugin_context, uint32_t reason)
{
    (void)reason;
    if (!g_started || plugin_context != g_plugin_context) {
        return AN_STATUS_INVALID_ARGUMENT;
    }
    drop_native_context();
    g_ui = NULL;
    g_host = NULL;
    g_have_clock = 0;
    g_started = 0;
    (void)snprintf(g_clock_text, sizeof(g_clock_text), "--:--:--");
    return AN_OK;
}

AN_EXPORT int32_t AN_CALL andromeda_plugin_entry(uint32_t requested_major, const AnHeader *host,
    void *out_plugin, uint32_t capacity)
{
    static int plugin_cookie;
    AnPluginV1 descriptor;
    if (host == NULL || out_plugin == NULL || requested_major != AN_ABI_MAJOR ||
        capacity < sizeof(descriptor) || !an_header_matches(host, UINT32_MAX, AN_ABI_MAJOR, 0)) {
        return requested_major != AN_ABI_MAJOR ? AN_STATUS_VERSION : AN_STATUS_INVALID_ARGUMENT;
    }
    memset(&descriptor, 0, sizeof(descriptor));
    descriptor.header.struct_size = sizeof(descriptor);
    descriptor.header.major = AN_ABI_MAJOR;
    descriptor.header.minor = AN_ABI_MINOR;
    descriptor.plugin_context = &plugin_cookie;
    g_plugin_context = descriptor.plugin_context;
    descriptor.start = plugin_start;
    descriptor.frame = plugin_frame;
    descriptor.stop = plugin_stop;
    memcpy(out_plugin, &descriptor, sizeof(descriptor));
    return AN_OK;
}
