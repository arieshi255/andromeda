#ifndef ANDROMEDA_FFXIV_NATIVE_085_H
#define ANDROMEDA_FFXIV_NATIVE_085_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_log_logmodule_getlogmessagerawstring_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint32__ffxivclientstructs_ffxiv_client_system_string_utf8string_438946fd9b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x43, 0x89, 0x46, 0xfd, 0x9b, 0xae, 0x2c, 0x02, 0xfa, 0x06, 0x7d, 0x2e, 0x62, 0xe5, 0x1c, 0x43 } };
    const AnNativeHash contract = { { 0x33, 0xde, 0x13, 0xbc, 0x39, 0x91, 0x98, 0xda, 0x13, 0x45, 0xf0, 0x63, 0x87, 0xee, 0x8d, 0x8a, 0x6f, 0xe9, 0x34, 0x26, 0xe8, 0x45, 0xc5, 0x76, 0x5e, 0xf4, 0x7e, 0xfa, 0x8c, 0xa5, 0x8c, 0x72 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_log_logmodule_setcontentid_system_uint64_4ac7761326(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    const AnNativeBindingId binding = { { 0x4a, 0xc7, 0x76, 0x13, 0x26, 0x37, 0x4f, 0xe9, 0x1a, 0xe1, 0x6d, 0xd1, 0x54, 0x7f, 0x84, 0x54 } };
    const AnNativeHash contract = { { 0x4e, 0x3d, 0xea, 0x05, 0x40, 0x53, 0x2e, 0x0c, 0x26, 0x0a, 0x8c, 0xe5, 0xdf, 0x4c, 0x29, 0xb0, 0xbc, 0x96, 0xf4, 0x2f, 0x0b, 0x49, 0xd2, 0x9a, 0xb4, 0x0e, 0x6f, 0xdd, 0xc8, 0x55, 0xf4, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommandinterface_executecommand_ffxivclientstructs_ffxiv_component_shell_shellcommandinterface_commandcontext__system_void___system_int32_851bbc7dd7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x85, 0x1b, 0xbc, 0x7d, 0xd7, 0x85, 0x00, 0x34, 0x1a, 0x5b, 0x7b, 0x91, 0xa1, 0xfc, 0xf7, 0x4c } };
    const AnNativeHash contract = { { 0xfe, 0x9a, 0xd9, 0x88, 0x11, 0x2d, 0x71, 0x0d, 0xa2, 0x56, 0xcb, 0x22, 0xdc, 0x44, 0xe4, 0x0d, 0xb9, 0x37, 0xb6, 0x9a, 0x9f, 0x82, 0xa7, 0x10, 0x04, 0x5f, 0x81, 0xa5, 0xda, 0x55, 0x53, 0xb4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommandmodule_evaluatetextcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_component_shell_shellcommandinterface_commandcontext__system_int16__system_int32_80d338fa25(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int16_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i16(arg2);
    const AnNativeBindingId binding = { { 0x80, 0xd3, 0x38, 0xfa, 0x25, 0x42, 0x7e, 0x7a, 0x76, 0xd9, 0xd4, 0x7a, 0x68, 0x99, 0xb0, 0x5d } };
    const AnNativeHash contract = { { 0x72, 0xb9, 0x6b, 0x85, 0x6d, 0xeb, 0x58, 0x34, 0xd4, 0x36, 0x60, 0x91, 0x92, 0xba, 0x1b, 0x9d, 0x6b, 0xa1, 0x65, 0x6e, 0xd6, 0xe1, 0xb0, 0x56, 0xeb, 0x09, 0xa1, 0x02, 0xf2, 0x04, 0x72, 0xd6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommandmodule_executecommandinner_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule_d3421df55c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xd3, 0x42, 0x1d, 0xf5, 0x5c, 0xbf, 0x07, 0xff, 0x64, 0xf8, 0x82, 0x7d, 0x8b, 0x94, 0xe0, 0x4b } };
    const AnNativeHash contract = { { 0xa7, 0xea, 0x1f, 0x03, 0xfa, 0xfa, 0x3e, 0xd8, 0xc6, 0x6f, 0x47, 0x3e, 0x77, 0x92, 0xfc, 0xc7, 0x04, 0xc8, 0xb6, 0x00, 0x2e, 0x17, 0x0c, 0xfb, 0x8a, 0x57, 0x1d, 0x34, 0x71, 0x03, 0xf1, 0xc0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_shell_shellcommands_tryinvokedebugcommand_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_ui_uimodule___system_int32_6a5bf4ede9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x6a, 0x5b, 0xf4, 0xed, 0xe9, 0x11, 0x9b, 0x3e, 0x05, 0xc2, 0xc0, 0x41, 0x44, 0x28, 0xdc, 0x18 } };
    const AnNativeHash contract = { { 0xd4, 0x28, 0xca, 0x62, 0x28, 0x9e, 0xf4, 0x5c, 0x5d, 0x80, 0x05, 0xda, 0x5f, 0xaa, 0xc7, 0xab, 0x78, 0x03, 0x08, 0xe1, 0x67, 0x9d, 0x7c, 0xe3, 0x47, 0xbc, 0xa6, 0x19, 0x52, 0x75, 0xf0, 0xc6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamapps_instance_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamapps_5bd0fd7772(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5b, 0xd0, 0xfd, 0x77, 0x72, 0xc6, 0x12, 0xff, 0x9d, 0x3d, 0x24, 0xb7, 0xbd, 0x9a, 0x4e, 0x27 } };
    const AnNativeHash contract = { { 0xc2, 0xe6, 0x06, 0x82, 0x4b, 0x64, 0xfc, 0x09, 0x41, 0x39, 0xd4, 0x62, 0x11, 0x8b, 0x2d, 0x97, 0xcf, 0xb7, 0xa2, 0x9a, 0x09, 0x1e, 0xff, 0xd7, 0x43, 0x90, 0xb9, 0x49, 0x4f, 0x04, 0x2a, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamfriends_instance_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamfriends_2a30f54fca(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x2a, 0x30, 0xf5, 0x4f, 0xca, 0xd1, 0x5d, 0xc0, 0x67, 0x0f, 0xeb, 0x21, 0xe7, 0xd0, 0xb6, 0x1b } };
    const AnNativeHash contract = { { 0x4a, 0xa9, 0xc3, 0x17, 0xa7, 0x16, 0xcd, 0xf5, 0x81, 0x58, 0x8e, 0xcf, 0x6b, 0x64, 0xd8, 0x33, 0xa2, 0xdf, 0x0a, 0x82, 0x7f, 0x7d, 0xd3, 0x1e, 0xee, 0x0b, 0x67, 0x1a, 0x01, 0xf5, 0xf1, 0x91 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamuser_instance_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamuser_b5bc5c30a1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xb5, 0xbc, 0x5c, 0x30, 0xa1, 0xb5, 0x0f, 0x1a, 0x18, 0x7d, 0xca, 0x07, 0xf4, 0x51, 0xa8, 0x5f } };
    const AnNativeHash contract = { { 0x11, 0xdf, 0x45, 0x88, 0xca, 0x14, 0x17, 0x47, 0x9d, 0x7c, 0x9a, 0xb8, 0xf9, 0x7a, 0x35, 0xec, 0x9f, 0xae, 0xc4, 0x0b, 0x53, 0xd6, 0x1b, 0x00, 0xad, 0x0b, 0xca, 0xc3, 0xa9, 0xa1, 0x31, 0x30 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamutils_instance_ffxivclientstructs_ffxiv_component_steamapi_interface_isteamutils_a01957d5d1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa0, 0x19, 0x57, 0xd5, 0xd1, 0x4d, 0x0a, 0x54, 0xdc, 0x9b, 0x42, 0x43, 0x48, 0x49, 0x01, 0x65 } };
    const AnNativeHash contract = { { 0x11, 0xa7, 0xf6, 0x4b, 0xec, 0x77, 0x57, 0x1c, 0x70, 0x2c, 0x5d, 0xb9, 0x74, 0xc3, 0x6e, 0xe0, 0x67, 0x71, 0x91, 0x68, 0x84, 0x96, 0x96, 0xbd, 0xaa, 0x4d, 0x16, 0xed, 0x78, 0x57, 0xbd, 0xc4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_ctor_ffxivclientstructs_ffxiv_component_steamapi_steamapi_2d34c9cf01(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x2d, 0x34, 0xc9, 0xcf, 0x01, 0x94, 0x11, 0x21, 0x39, 0x65, 0xe1, 0xba, 0xe1, 0x19, 0xab, 0x79 } };
    const AnNativeHash contract = { { 0x83, 0x2b, 0x26, 0x16, 0xbc, 0xdb, 0x86, 0x2d, 0x7d, 0xce, 0x4b, 0xdc, 0xb0, 0x16, 0x60, 0x00, 0x96, 0x23, 0xab, 0xfe, 0x1d, 0xa3, 0xfc, 0xa8, 0x59, 0x5a, 0x8a, 0xd7, 0x59, 0xed, 0x8d, 0x93 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_dtor_a0593378ad(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa0, 0x59, 0x33, 0x78, 0xad, 0x66, 0x68, 0x1e, 0x98, 0x8d, 0xc6, 0x63, 0x6c, 0xdc, 0xd6, 0x02 } };
    const AnNativeHash contract = { { 0xb5, 0xb7, 0xdb, 0x39, 0x4d, 0xd8, 0xcc, 0xe0, 0x4f, 0xab, 0x67, 0x00, 0xe0, 0x0c, 0x6c, 0x84, 0x37, 0x10, 0xf4, 0x3b, 0xe9, 0x33, 0x9c, 0xc1, 0xa2, 0x3b, 0x86, 0x45, 0xec, 0xb2, 0xfc, 0xe9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_getsteamservertime_system_uint32_d0b8b7165a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xd0, 0xb8, 0xb7, 0x16, 0x5a, 0x7f, 0xa5, 0x6b, 0x60, 0x90, 0xd1, 0x24, 0x06, 0x77, 0x6a, 0x19 } };
    const AnNativeHash contract = { { 0xe8, 0xda, 0x88, 0x6e, 0xe0, 0xd5, 0xef, 0x8b, 0x1f, 0x98, 0xa6, 0x07, 0xaa, 0xf4, 0x8c, 0x09, 0x92, 0xcc, 0xe0, 0x5f, 0x1e, 0x48, 0x01, 0x1a, 0x38, 0x02, 0x82, 0x26, 0x09, 0x2f, 0x81, 0xa6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_isrunningonsteamdeck_system_boolean_fdec200197(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfd, 0xec, 0x20, 0x01, 0x97, 0x1f, 0x6d, 0xf7, 0xeb, 0xf9, 0x8f, 0x99, 0x94, 0x87, 0xc3, 0xa7 } };
    const AnNativeHash contract = { { 0xb0, 0x9d, 0x9f, 0x0a, 0x7f, 0x26, 0xab, 0x38, 0xc0, 0x68, 0x27, 0xcf, 0xe6, 0x1e, 0x74, 0x61, 0x44, 0xad, 0x8e, 0x61, 0x6f, 0xd1, 0xf8, 0x34, 0xa2, 0xd3, 0x51, 0x74, 0x46, 0x1e, 0xf4, 0x4b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_showfloatinggamepadtextinput_system_int32_system_int32_system_int32_system_int32__system_boolean_933cf445dc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, int32_t arg2, int32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    const AnNativeBindingId binding = { { 0x93, 0x3c, 0xf4, 0x45, 0xdc, 0xb4, 0xb1, 0xde, 0x48, 0xde, 0xae, 0x5d, 0xb5, 0xb0, 0xe7, 0x2b } };
    const AnNativeHash contract = { { 0xeb, 0xc6, 0x10, 0x3d, 0x6e, 0xb2, 0x62, 0xd6, 0x88, 0x13, 0x14, 0xcc, 0xd0, 0xb4, 0xf1, 0x14, 0xe1, 0xb9, 0xb0, 0xd9, 0x2b, 0x73, 0x87, 0xcc, 0x3c, 0x38, 0x74, 0x07, 0xe5, 0x25, 0x25, 0xda } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamapi_showgamepadtextinput_system_int32__system_boolean_f401bf5995(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xf4, 0x01, 0xbf, 0x59, 0x95, 0xda, 0x86, 0x18, 0xf7, 0x22, 0x21, 0xe7, 0x08, 0x0a, 0x98, 0xce } };
    const AnNativeHash contract = { { 0x21, 0xcc, 0x8a, 0x5c, 0x46, 0xc5, 0xd5, 0xca, 0x0b, 0x1a, 0x70, 0x89, 0xfe, 0x51, 0xc4, 0x8b, 0xf0, 0xf1, 0xdb, 0xc4, 0xba, 0x15, 0xc7, 0x28, 0x45, 0xa8, 0x77, 0x1d, 0x9e, 0x26, 0xdd, 0x91 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamcallbackbase_dtor_system_byte__ffxivclientstructs_ffxiv_component_steamapi_steamcallbackbase_e85d17135f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xe8, 0x5d, 0x17, 0x13, 0x5f, 0x96, 0x47, 0x7a, 0x14, 0xf7, 0xe4, 0x6e, 0x93, 0x5d, 0xac, 0xab } };
    const AnNativeHash contract = { { 0x52, 0xdf, 0xd0, 0x89, 0xae, 0x1e, 0xc0, 0xf7, 0x2a, 0x3d, 0x67, 0x64, 0x19, 0x84, 0x4f, 0xd7, 0xbb, 0xdc, 0x61, 0xd7, 0x65, 0x5e, 0x09, 0x6e, 0xf0, 0x5b, 0x2a, 0xd6, 0xff, 0x95, 0x88, 0x71 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamcallbackbase_getsize_system_intptr_6db5ce63e8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x6d, 0xb5, 0xce, 0x63, 0xe8, 0xec, 0x54, 0xce, 0x06, 0xc5, 0xb9, 0x68, 0x60, 0x6f, 0xd4, 0xf7 } };
    const AnNativeHash contract = { { 0xc4, 0x88, 0x43, 0xb8, 0x83, 0x10, 0x8c, 0xef, 0x84, 0xa3, 0xfb, 0x24, 0x00, 0xd1, 0xdf, 0xa4, 0x7a, 0xb8, 0x5d, 0x04, 0x01, 0xb3, 0x76, 0xea, 0xfd, 0xcc, 0x6c, 0x2c, 0x60, 0xfd, 0x2d, 0x4b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamcallbackbase_run_system_void_e7053c969a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xe7, 0x05, 0x3c, 0x96, 0x9a, 0x2b, 0xb5, 0xe6, 0x5b, 0xa4, 0x17, 0x79, 0x6c, 0x30, 0x89, 0x8a } };
    const AnNativeHash contract = { { 0x23, 0x60, 0xb1, 0x9f, 0xda, 0xb9, 0xab, 0x7c, 0xe1, 0xd2, 0x53, 0x8a, 0x25, 0x0d, 0xe8, 0x59, 0xa3, 0x24, 0x1f, 0x53, 0x5f, 0xa0, 0xac, 0x5d, 0x12, 0xa5, 0xd8, 0xb8, 0x90, 0xfd, 0x13, 0xc3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_steamapi_steamcallbackbase_runextended_system_void__system_boolean_system_int64_444392e9cf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, int64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_i64(arg2);
    const AnNativeBindingId binding = { { 0x44, 0x43, 0x92, 0xe9, 0xcf, 0x3e, 0x64, 0x2c, 0x6a, 0x88, 0x57, 0x02, 0xe7, 0xb4, 0x2c, 0xb0 } };
    const AnNativeHash contract = { { 0x21, 0x3c, 0xce, 0xfc, 0xbb, 0x5e, 0xcb, 0xd3, 0x68, 0x54, 0x49, 0xbe, 0x7b, 0xb0, 0x4e, 0x36, 0x0c, 0x29, 0xfd, 0x39, 0x65, 0xc0, 0x41, 0x15, 0xb6, 0xef, 0xae, 0xe5, 0xda, 0xd4, 0x26, 0xeb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_localize_noun_dtor_system_byte__ffxivclientstructs_ffxiv_component_text_localize_noun_fcb667bc91(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xfc, 0xb6, 0x67, 0xbc, 0x91, 0xdc, 0x5a, 0x69, 0x98, 0x0b, 0x5c, 0xfd, 0x54, 0xdb, 0xbd, 0x77 } };
    const AnNativeHash contract = { { 0xcf, 0x9d, 0x62, 0xf3, 0xc2, 0xd9, 0x84, 0xf5, 0x64, 0xea, 0x68, 0x85, 0x08, 0x85, 0xcd, 0x4c, 0x54, 0x3b, 0xd8, 0x27, 0xd0, 0x2a, 0x6f, 0x6f, 0x9a, 0x6d, 0x54, 0x1d, 0xf3, 0xae, 0xce, 0x74 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_localize_noun_getcolumnoffset_ffxivclientstructs_ffxiv_client_system_string_utf8string___system_int32_b9e338c350(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xb9, 0xe3, 0x38, 0xc3, 0x50, 0x6c, 0x1c, 0x1e, 0x16, 0x8a, 0x45, 0xa3, 0xa3, 0xb1, 0xf8, 0x83 } };
    const AnNativeHash contract = { { 0xc9, 0x87, 0x8a, 0x48, 0xbb, 0x57, 0x6f, 0x4e, 0xf0, 0x5c, 0x3a, 0x86, 0xe9, 0x4f, 0xc8, 0xde, 0x4e, 0x6c, 0xba, 0xc4, 0x05, 0xd5, 0xd5, 0x53, 0xf7, 0x8e, 0xd5, 0xa9, 0x20, 0xe2, 0xdd, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_localize_noun_resolve_ffxivclientstructs_ffxiv_component_text_localize_nounparams__ffxivclientstructs_ffxiv_client_system_string_utf8string___system_boolean_bdad795339(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xbd, 0xad, 0x79, 0x53, 0x39, 0xca, 0xbd, 0xa8, 0x81, 0xd9, 0x98, 0xff, 0xa5, 0x85, 0x7a, 0x05 } };
    const AnNativeHash contract = { { 0x16, 0x7a, 0xdf, 0x2c, 0x48, 0x16, 0xf5, 0x22, 0x60, 0xb1, 0x0f, 0x04, 0x8d, 0x53, 0x64, 0xb7, 0x4e, 0x0d, 0xa0, 0x94, 0xbc, 0xea, 0xad, 0x06, 0xd5, 0xb5, 0x72, 0x2d, 0x97, 0x72, 0x6d, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_localize_processnoun_ffxivclientstructs_ffxiv_component_text_localize_nounparams__ffxivclientstructs_ffxiv_client_system_string_utf8string___system_boolean_46c9f85388(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x46, 0xc9, 0xf8, 0x53, 0x88, 0x17, 0x2e, 0xa0, 0xf4, 0x0e, 0x69, 0x86, 0x99, 0x40, 0x48, 0x0c } };
    const AnNativeHash contract = { { 0x3a, 0x7d, 0xb1, 0x97, 0x34, 0x10, 0x90, 0x94, 0x30, 0xa1, 0x34, 0x50, 0x34, 0xba, 0x76, 0x84, 0x1b, 0x74, 0xdb, 0x3b, 0x77, 0xb9, 0xfa, 0x57, 0x44, 0x75, 0x13, 0x52, 0x61, 0x93, 0xfd, 0x85 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_macrodecoder_getmacrotime_ffxivclientstructs_std_tm_e061c7b55e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe0, 0x61, 0xc7, 0xb5, 0x5e, 0xad, 0x55, 0xf6, 0x90, 0xc4, 0xce, 0xe2, 0xeb, 0x9b, 0xb4, 0xfe } };
    const AnNativeHash contract = { { 0x88, 0x62, 0x7f, 0xd9, 0xc0, 0xb6, 0x51, 0x5a, 0xf4, 0x97, 0x7d, 0x5a, 0x46, 0x98, 0x32, 0xc8, 0xd1, 0xe0, 0xd2, 0xc9, 0xf1, 0x90, 0x05, 0x2e, 0xcf, 0xb9, 0x18, 0x63, 0x60, 0x91, 0xbc, 0x6e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_macroencoder_encodeparameter_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_byte_system_int32___system_int32_7bd5515290(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x7b, 0xd5, 0x51, 0x52, 0x90, 0x50, 0x6f, 0x00, 0xe5, 0xaa, 0x46, 0xb2, 0x8c, 0x46, 0x67, 0x42 } };
    const AnNativeHash contract = { { 0x97, 0x83, 0xb0, 0x43, 0x45, 0xd4, 0x12, 0x51, 0x78, 0xfe, 0xbc, 0xd1, 0x3b, 0xd8, 0x09, 0x7f, 0x94, 0x56, 0xb8, 0x6d, 0x7f, 0x81, 0xe0, 0x5a, 0x69, 0x82, 0x4f, 0xe7, 0x3b, 0xe1, 0xec, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textchecker_execnonmacrofunc_processstring_ffxivclientstructs_ffxiv_client_system_string_utf8string___ffxivclientstructs_ffxiv_client_system_string_utf8string_abca9d271b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xab, 0xca, 0x9d, 0x27, 0x1b, 0xe8, 0x36, 0x23, 0xa4, 0x60, 0x51, 0xf6, 0x3b, 0x6c, 0xf6, 0xd1 } };
    const AnNativeHash contract = { { 0x44, 0x9c, 0xca, 0xbe, 0x3c, 0xe5, 0xce, 0x00, 0x0e, 0xad, 0xd6, 0xb8, 0x51, 0xc5, 0xb2, 0x7c, 0xea, 0x03, 0x27, 0xe9, 0x19, 0x62, 0xab, 0xcf, 0x23, 0xc4, 0xc5, 0x01, 0xf7, 0xba, 0x0d, 0xe4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textmodule_formatsheetvalue_ffxivclientstructs_ffxiv_common_component_excel_excelsheet__system_int32_system_int32_ffxivclientstructs_std_stddeque_ffxivclientstructs_ffxiv_component_text_textparameter___ffxivclientstructs_ffxiv_client_system_string_utf8string__system_boolean__system_int32_7c5378c0c4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, int32_t arg2, AnNativeAddress arg3, AnNativeAddress arg4, uint8_t arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    arguments[5] = andromeda_ffxiv_pack_u8(arg5);
    const AnNativeBindingId binding = { { 0x7c, 0x53, 0x78, 0xc0, 0xc4, 0x33, 0xbe, 0x94, 0xf0, 0x89, 0xd7, 0x51, 0x65, 0xa1, 0x3f, 0x0d } };
    const AnNativeHash contract = { { 0x59, 0x99, 0xeb, 0x1e, 0x2b, 0x23, 0x6f, 0x56, 0x30, 0x21, 0x00, 0x0a, 0xe0, 0x90, 0xe7, 0x73, 0xcf, 0xf2, 0x2e, 0x21, 0xe9, 0x12, 0xe0, 0x2b, 0x33, 0xb7, 0x38, 0xe0, 0x3b, 0x84, 0x50, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textmoduleinterface_encodestring_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string___ffxivclientstructs_ffxiv_client_system_string_utf8string_2f24205a90(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x2f, 0x24, 0x20, 0x5a, 0x90, 0x7a, 0x84, 0x3a, 0xc3, 0x6b, 0x4a, 0x41, 0x69, 0x5b, 0xfd, 0xad } };
    const AnNativeHash contract = { { 0xd4, 0x51, 0x78, 0x71, 0x22, 0x4b, 0x3e, 0xef, 0xdb, 0x94, 0xe9, 0x3a, 0x28, 0xf9, 0x14, 0x50, 0x1b, 0x2c, 0x4e, 0xde, 0x1b, 0x83, 0x2d, 0x58, 0xe5, 0x7f, 0x03, 0x64, 0xa4, 0x61, 0x56, 0x41 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textmoduleinterface_formatutf8string_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_std_stddeque_ffxivclientstructs_ffxiv_component_text_textparameter___ffxivclientstructs_ffxiv_client_system_string_utf8string___system_boolean_5e0e947d6d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x5e, 0x0e, 0x94, 0x7d, 0x6d, 0x13, 0x27, 0x3c, 0xa9, 0x5c, 0x00, 0xc4, 0x72, 0x49, 0x84, 0xb5 } };
    const AnNativeHash contract = { { 0xb7, 0x50, 0xbd, 0xe8, 0x31, 0x7e, 0xd8, 0xa4, 0x2a, 0x2c, 0x56, 0x9a, 0x89, 0xa9, 0x24, 0x40, 0xce, 0x7e, 0x91, 0xc9, 0x2b, 0x65, 0x90, 0x94, 0xf6, 0xe3, 0xea, 0x62, 0xb4, 0x6b, 0x70, 0xb9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textmoduleinterface_getglobalparameters_ffxivclientstructs_std_stddeque_ffxivclientstructs_ffxiv_component_text_textparameter_b02b2ba1f8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xb0, 0x2b, 0x2b, 0xa1, 0xf8, 0xcb, 0x16, 0x15, 0xd7, 0xde, 0x71, 0x57, 0x28, 0x26, 0x73, 0xdb } };
    const AnNativeHash contract = { { 0x3a, 0x23, 0xec, 0xbd, 0x9e, 0xe2, 0x89, 0x84, 0x1d, 0xff, 0x72, 0x84, 0x3b, 0xfb, 0x54, 0xad, 0xf3, 0x96, 0x6c, 0xe7, 0x4f, 0xba, 0x93, 0x36, 0xe3, 0x21, 0xc7, 0x14, 0x7f, 0xbf, 0x46, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_text_textmoduleinterface_setfixedsheetinterface_ffxivclientstructs_ffxiv_component_text_textmoduleinterface_fixedsheetinterface_02447f235c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x02, 0x44, 0x7f, 0x23, 0x5c, 0x41, 0xc5, 0x05, 0x89, 0xe0, 0x73, 0xa6, 0x2f, 0xc6, 0x82, 0xd0 } };
    const AnNativeHash contract = { { 0x47, 0x01, 0xcc, 0x76, 0x4e, 0xb1, 0xc1, 0x6d, 0x6f, 0x79, 0xf4, 0xd1, 0x48, 0x0f, 0xf1, 0x84, 0x41, 0xeb, 0xb2, 0x32, 0x55, 0x72, 0xf3, 0x18, 0xa0, 0xe2, 0xfb, 0x56, 0xb1, 0xdd, 0x14, 0xec } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

