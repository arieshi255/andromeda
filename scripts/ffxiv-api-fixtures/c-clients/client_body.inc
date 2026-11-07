#include "client_protocol.h"

static const AnNativeBindingId callback_ids[7] = {
    {{0xb2, 0xd7, 0x2b, 0x07, 0x70, 0x29, 0x1c, 0x01, 0x5b, 0x5f, 0x49, 0x13, 0x3e, 0xf1, 0x33, 0x44}},
    {{0x50, 0x2f, 0x10, 0xc1, 0x1c, 0xe8, 0x8d, 0x0e, 0xf3, 0x1e, 0xe5, 0xff, 0xa8, 0x68, 0xce, 0xc7}},
    {{0x65, 0x67, 0x3e, 0xbd, 0xf9, 0x05, 0x18, 0xdf, 0x53, 0x66, 0x2c, 0x31, 0x85, 0x69, 0x66, 0x1d}},
    {{0xc3, 0xbe, 0xe0, 0x97, 0xf1, 0x18, 0xf8, 0xaa, 0x8e, 0xf2, 0xda, 0x92, 0x8c, 0xc1, 0x8d, 0xee}},
    {{0x35, 0x7f, 0x70, 0x20, 0x19, 0xa2, 0x1e, 0xc5, 0x21, 0x11, 0x8b, 0x34, 0xb0, 0x1e, 0x8d, 0x56}},
    {{0x8e, 0x5f, 0xeb, 0xea, 0x28, 0x65, 0x7c, 0x62, 0x03, 0x8a, 0x56, 0x88, 0xae, 0x05, 0x5e, 0x3e}},
    {{0x1c, 0xec, 0x16, 0x56, 0x66, 0x60, 0x6b, 0xf7, 0x49, 0xca, 0x48, 0xda, 0x56, 0xa7, 0x25, 0x0e}}
};

static const AnNativeHash zero_hash = {{0}};
/* The formerly shipped schema must be rejected by the promoted family. */
static const AnNativeHash bad_schema = {{
    0x57, 0xfc, 0x91, 0x00, 0x90, 0x7c, 0x63, 0xad, 0xdc, 0x9b, 0xdf, 0x7b, 0x07, 0x5b, 0x90, 0x39,
    0xd0, 0xd7, 0x45, 0xcb, 0x37, 0xa6, 0x30, 0x8c, 0x01, 0xbc, 0x57, 0xdf, 0x19, 0xe4, 0xfc, 0x34
}};
static const char native_name[] = "game.ffxiv.native";
static const char absent_name[] = "game.ffxiv.absent";

static AnStatus client_query(const AnHostV1 *host, AnStr name, uint32_t major, uint32_t minor,
                             uint32_t size, const void **out) {
    return host->query_interface(host->session_context, name, major, minor, size, out);
}

static AnStatus client_invoke_raw(const AnNativeApiV1 *api, void *session, uint64_t token,
                                  AnNativeContext context, const AnNativeBindingId *binding,
                                  const AnNativeHash *contract, AnNativeAddress receiver,
                                  const AnNativeValueV1 *args, uint32_t count, AnNativeValueV1 *out) {
    return api->invoke(session, token, context, binding, contract, receiver, args, count, out);
}

static void client_copy_record(const AnNativeApiV1 *api, void *session, uint64_t token,
                               AnNativeContext context, AnNativeValueV1 value, AnCClientResult *out) {
    out->copied = 0;
    out->copy_status = AN_STATUS_INVALID_ARGUMENT;
    if (value.bits != 0) {
        out->copy_status = api->copy_from_native(session, token, context, value.bits,
                                                  out->record, sizeof(out->record), &out->copied);
    } else {
        out->copy_status = AN_OK;
    }
}

AN_EXPORT int32_t andromeda_c_client_run(const AnHostV1 *host, void *foreign_session,
                                         uint64_t receiver, uint64_t message, uint64_t ui,
                                         uint64_t virtual_receiver, AnCClientResult *out) {
    const void *raw = 0;
    AnNativeContext context = 0;
    AnNativeContext close_context = 0;
    AnNativeBindingInfoV1 direct_info = {};
    AnNativeValueV1 args[2];
    AnNativeValueV1 result = {};
    AnStatus status;
    uint32_t i;

    memset(out, 0, sizeof(*out));
    out->query_wrong_name = client_query(host, (AnStr){(const uint8_t *)absent_name, sizeof(absent_name) - 1},
                                         1, 0, sizeof(AnNativeApiV1), &raw);
    out->query_wrong_major = client_query(host, (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1},
                                          2, 0, sizeof(AnNativeApiV1), &raw);
    out->query_wrong_minor = client_query(host, (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1},
                                          1, 1, sizeof(AnNativeApiV1), &raw);
    out->query_short_table = client_query(host, (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1},
                                           1, 0, sizeof(AnNativeApiV1) + 1, &raw);
    status = client_query(host, (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1},
                          1, 0, sizeof(AnNativeApiV1), &raw);
    if (status != AN_OK || raw == 0) return -100;
    const AnNativeApiV1 *api = (const AnNativeApiV1 *)raw;

    out->open_wrong_schema = api->open(host->session_context, api->interface_token, &bad_schema, &close_context);
    if (api->binding_count != ANDROMEDA_FFXIV_BINDING_COUNT) return -112;
    status = api->open(host->session_context, api->interface_token, &ANDROMEDA_FFXIV_SCHEMA, &context);
    if (status != AN_OK || context == 0) return -101;

    AnNativeBindingId direct_binding = {{0x6a, 0x5b, 0xf4, 0xed, 0xe9, 0x11, 0x9b, 0x3e,
                                         0x05, 0xc2, 0xc0, 0x41, 0x44, 0x28, 0xdc, 0x18}};
    out->describe_status = api->describe(host->session_context, api->interface_token, context,
                                         &direct_binding, &direct_info, sizeof(direct_info));
    if (out->describe_status != AN_OK) return -102;

    out->direct.kind = AN_NATIVE_KIND_VOID;
#ifdef ANDROMEDA_C_CLIENT_SKIP_GENERATED_INVOKE
    status = AN_STATUS_UNSUPPORTED;
#else
    status = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommands_tryinvokedebugcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule___system_int32_6a5bf4ede9(
        api, host->session_context, api->interface_token, context, receiver, message, ui, &out->direct);
#endif
    if (status != AN_OK) return -103;
    out->bool_zero = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zoneclient_sendpacket_system_intptr_system_uint32_system_uint32_system_boolean__system_boolean_e518dca0fd(
        api, host->session_context, api->interface_token, context, receiver, message, 0x11, 0x22, 0, &out->bool_zero_result);
    out->bool_one = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zoneclient_sendpacket_system_intptr_system_uint32_system_uint32_system_boolean__system_boolean_e518dca0fd(
        api, host->session_context, api->interface_token, context, receiver, message, 0x11, 0x22, 1, &out->bool_one_result);
    out->bool_positive = out->bool_one;
    out->bool_result = out->bool_one_result;
    if (out->bool_zero != AN_OK || out->bool_one != AN_OK) return -111;
    out->bool_invalid = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zoneclient_sendpacket_system_intptr_system_uint32_system_uint32_system_boolean__system_boolean_e518dca0fd(
        api, host->session_context, api->interface_token, context, receiver, message, 0x11, 0x22, 2, &result);
    status = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbyrequestcallback_dtor_system_byte__ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbyrequestcallback_d008b05ce9(
        api, host->session_context, api->interface_token, context, virtual_receiver, 0xa0, &out->virtual_result);
    if (status != AN_OK) return -104;
    status = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_macrodecoder_getmacrotime_ffxivclientstructs_std_tm_e061c7b55e(
        api, host->session_context, api->interface_token, context, 0, &out->static_result);
    if (status != AN_OK) return -105;
    client_copy_record(api, host->session_context, api->interface_token, context, out->static_result, out);

    args[0] = andromeda_ffxiv_pack_address(message);
    args[1] = andromeda_ffxiv_pack_address(ui);
    AnNativeHash wrong_contract = direct_info.wire_contract;
    wrong_contract.bytes[0] ^= 0xff;
    out->wrong_contract = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                             &direct_binding, &wrong_contract, receiver, args, 2, &result);
    args[0].kind = AN_NATIVE_KIND_U64;
    out->wrong_tag = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                       &direct_binding, &direct_info.wire_contract, receiver, args, 2, &result);
    args[0] = andromeda_ffxiv_pack_address(message);
    out->wrong_count = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                         &direct_binding, &direct_info.wire_contract, receiver, args, 1, &result);
    args[0].reserved = 1;
    out->wrong_reserved = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                            &direct_binding, &direct_info.wire_contract, receiver, args, 2, &result);
    AnNativeBindingId unknown = {{0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                                  0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff}};
    out->unknown_binding = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                             &unknown, &zero_hash, receiver, 0, 0, &result);
    out->wrong_context = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommands_tryinvokedebugcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule___system_int32_6a5bf4ede9(
        api, host->session_context, api->interface_token, context + 1, receiver, message, ui, &result);
    out->cross_session = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommands_tryinvokedebugcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule___system_int32_6a5bf4ede9(
        api, foreign_session, api->interface_token, context, receiver, message, ui, &result);

    status = api->open(host->session_context, api->interface_token, &ANDROMEDA_FFXIV_SCHEMA, &close_context);
    if (status != AN_OK) return -106;
    api->close(host->session_context, api->interface_token, close_context);
    out->closed_context = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommands_tryinvokedebugcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule___system_int32_6a5bf4ede9(
        api, host->session_context, api->interface_token, close_context, receiver, message, ui, &result);

    for (i = 0; i != 7; ++i) {
        AnNativeBindingInfoV1 info = {};
        status = api->describe(host->session_context, api->interface_token, context, &callback_ids[i], &info, sizeof(info));
        if (status != AN_OK) return -107;
        out->callback_statuses[i] = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                                       &callback_ids[i], &info.wire_contract, 0, 0, 0, &result);
    }
    return 0;
}

AN_EXPORT int32_t andromeda_c_client_missing_profile(const AnHostV1 *host, uint64_t receiver,
                                                     AnCClientResult *out) {
    const void *raw = 0;
    AnNativeContext context = 0;
    AnNativeValueV1 result = {};
    AnNativeBindingInfoV1 info = {};
    AnStatus status = client_query(host, (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1},
                                   1, 0, sizeof(AnNativeApiV1), &raw);
    if (status != AN_OK || raw == 0) return -120;
    const AnNativeApiV1 *api = (const AnNativeApiV1 *)raw;
    status = api->open(host->session_context, api->interface_token, &ANDROMEDA_FFXIV_SCHEMA, &context);
    if (status != AN_OK || context == 0) return -121;
    AnNativeBindingId bool_binding = {{0xe5, 0x18, 0xdc, 0xa0, 0xfd, 0x1c, 0x04, 0xe8,
                                       0x68, 0x5a, 0xd2, 0x63, 0x28, 0x22, 0x0e, 0x95}};
    status = api->describe(host->session_context, api->interface_token, context, &bool_binding, &info, sizeof(info));
    if (status != AN_OK) return -122;
    memset(out, 0, sizeof(*out));
    out->bool_positive = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zoneclient_sendpacket_system_intptr_system_uint32_system_uint32_system_boolean__system_boolean_e518dca0fd(
        api, host->session_context, api->interface_token, context, receiver, 0, 0, 0, 1, &out->bool_result);
    AnNativeBindingId unknown = {{0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                                  0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff}};
    out->unknown_binding = client_invoke_raw(api, host->session_context, api->interface_token, context,
                                              &unknown, &zero_hash, receiver, 0, 0, &result);
    api->close(host->session_context, api->interface_token, context);
    return 0;
}

static const AnNativeApiV1 *cached_api;
static void *cached_session;
static AnNativeContext cached_context;

AN_EXPORT int32_t andromeda_c_client_cache(const AnHostV1 *host, void *foreign_session,
                                            uint64_t receiver, uint64_t message, uint64_t ui,
                                            uint64_t virtual_receiver, AnCClientResult *out) {
    int32_t result = andromeda_c_client_run(host, foreign_session, receiver, message, ui, virtual_receiver, out);
    if (result == 0) {
        const void *raw = 0;
        if (host->query_interface(host->session_context,
                                   (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1}, 1, 0,
                                   sizeof(AnNativeApiV1), &raw) != AN_OK) return -108;
        cached_api = (const AnNativeApiV1 *)raw;
        cached_session = host->session_context;
        cached_context = 0;
        if (cached_api->open(cached_session, cached_api->interface_token, &ANDROMEDA_FFXIV_SCHEMA, &cached_context) != AN_OK) return -109;
    }
    return result;
}

AN_EXPORT int32_t andromeda_c_client_static_probe(AnCClientStaticResult *out) {
    memset(out, 0, sizeof(*out));
    if (cached_api == 0 || cached_context == 0) return -110;
    out->status = andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_macrodecoder_getmacrotime_ffxivclientstructs_std_tm_e061c7b55e(
        cached_api, cached_session, cached_api->interface_token, cached_context, 0, &out->value);
    if (out->status == AN_OK && out->value.bits != 0) {
        out->copy_status = cached_api->copy_from_native(cached_session, cached_api->interface_token, cached_context,
                                                        out->value.bits, out->record, sizeof(out->record), &out->copied);
    } else {
        out->copy_status = AN_OK;
    }
    return 0;
}

AN_EXPORT int32_t andromeda_c_client_after_deactivate(const AnHostV1 *host, AnStatus *query_status,
                                                       AnStatus *invoke_status) {
    const void *raw = 0;
    AnNativeValueV1 result = {};
    AnNativeBindingId binding = {{0x6a, 0x5b, 0xf4, 0xed, 0xe9, 0x11, 0x9b, 0x3e,
                                  0x05, 0xc2, 0xc0, 0x41, 0x44, 0x28, 0xdc, 0x18}};
    *query_status = host->query_interface(host->session_context,
                                           (AnStr){(const uint8_t *)native_name, sizeof(native_name) - 1}, 1, 0,
                                           sizeof(AnNativeApiV1), &raw);
    *invoke_status = cached_api->invoke(cached_session, cached_api->interface_token, cached_context,
                                        &binding, &zero_hash, 0, 0, 0, &result);
    return 0;
}

AN_EXPORT void andromeda_c_client_reset(void) {
    cached_api = 0;
    cached_session = 0;
    cached_context = 0;
}
