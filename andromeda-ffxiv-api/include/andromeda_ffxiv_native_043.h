#ifndef ANDROMEDA_FFXIV_NATIVE_043_H
#define ANDROMEDA_FFXIV_NATIVE_043_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_toupper_system_boolean_system_boolean_system_boolean_system_byte___ffxivclientstructs_ffxiv_client_system_string_utf8string_2cf231a156(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, uint8_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x2c, 0xf2, 0x31, 0xa1, 0x56, 0x9f, 0x6b, 0x60, 0x7e, 0x90, 0x13, 0x8a, 0x76, 0x78, 0x3f, 0xe8 } };
    const AnNativeHash contract = { { 0xf8, 0xa1, 0xc0, 0x18, 0x75, 0xee, 0xe8, 0x3a, 0x42, 0x95, 0x16, 0xe4, 0x15, 0x82, 0x05, 0x99, 0xf5, 0x15, 0xd6, 0x2c, 0x6e, 0xbb, 0x00, 0x67, 0x69, 0x2e, 0x17, 0xf5, 0xfd, 0x6b, 0x7b, 0x13 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_threading_thread_dtor_system_byte__ffxivclientstructs_ffxiv_client_system_threading_thread_3eab5da7f7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x3e, 0xab, 0x5d, 0xa7, 0xf7, 0xdc, 0x05, 0xfd, 0x69, 0x61, 0x66, 0xac, 0xaa, 0xb8, 0xc9, 0xe3 } };
    const AnNativeHash contract = { { 0x65, 0x99, 0xb0, 0xaa, 0xfe, 0x62, 0x5f, 0x8d, 0x09, 0x61, 0x39, 0x56, 0x3d, 0x5b, 0xc4, 0x8a, 0xb6, 0x14, 0x5b, 0x0c, 0x0b, 0x51, 0x3e, 0xa4, 0xd2, 0xb3, 0xb9, 0xf4, 0xb7, 0xc9, 0x2d, 0x88 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_threading_thread_requeststop_5a0f981ba6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5a, 0x0f, 0x98, 0x1b, 0xa6, 0xa4, 0xe7, 0xcd, 0x04, 0x53, 0x13, 0xbb, 0xd8, 0x61, 0x8d, 0x7a } };
    const AnNativeHash contract = { { 0xf7, 0x6b, 0x63, 0xf7, 0x88, 0x11, 0x3d, 0xc9, 0x56, 0x27, 0x03, 0xa8, 0xf7, 0x8f, 0x31, 0x52, 0xbc, 0xd6, 0xd7, 0xcd, 0xa6, 0xaf, 0x34, 0xd6, 0x4b, 0x7a, 0x96, 0x72, 0xe7, 0xd5, 0x32, 0xf5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_threading_thread_run_7d03b82980(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x7d, 0x03, 0xb8, 0x29, 0x80, 0xd6, 0xa1, 0x47, 0x9e, 0xff, 0x43, 0x23, 0xe4, 0x10, 0xd2, 0xcb } };
    const AnNativeHash contract = { { 0xac, 0xfd, 0x99, 0x5c, 0x8b, 0x22, 0x8d, 0xc2, 0xf5, 0x29, 0x3a, 0xaf, 0x1f, 0x51, 0xed, 0x1a, 0x8c, 0xec, 0x85, 0x0b, 0x33, 0xe3, 0x7b, 0x1c, 0x04, 0xb1, 0x85, 0xf3, 0xa7, 0xd1, 0x8d, 0x28 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_threading_threadmanager_instance_ffxivclientstructs_ffxiv_client_system_threading_threadmanager_6ca76d7b1b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x6c, 0xa7, 0x6d, 0x7b, 0x1b, 0x69, 0x58, 0xd2, 0x03, 0x5b, 0xc1, 0x0e, 0xa5, 0x29, 0x94, 0x02 } };
    const AnNativeHash contract = { { 0x86, 0xa7, 0x43, 0x54, 0xf2, 0xb2, 0xfc, 0x36, 0xce, 0xa1, 0x65, 0xfc, 0xd0, 0xca, 0xba, 0x78, 0xfa, 0xd0, 0xa8, 0x48, 0xfb, 0x38, 0x06, 0x2c, 0x45, 0xa6, 0x9d, 0xd7, 0x22, 0xc6, 0x0e, 0x44 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonaoznotebook_settab_system_int32_system_boolean_caf703468c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xca, 0xf7, 0x03, 0x46, 0x8c, 0xe3, 0xaf, 0x31, 0x24, 0xfd, 0x93, 0x5d, 0xc1, 0xf9, 0x61, 0x2c } };
    const AnNativeHash contract = { { 0x56, 0x79, 0xe6, 0x96, 0x2a, 0x2f, 0x1d, 0x11, 0xfb, 0x85, 0x62, 0x8a, 0xb1, 0xe1, 0x24, 0xc9, 0x54, 0x8b, 0xd5, 0x88, 0xee, 0x99, 0x8d, 0xab, 0x55, 0x9f, 0x92, 0xb9, 0xb3, 0xdf, 0xb8, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonactionbarbase_pulseactionbarslot_system_int32_4b32007dd9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x4b, 0x32, 0x00, 0x7d, 0xd9, 0x6c, 0xb4, 0x10, 0x8f, 0xc4, 0x0f, 0x0b, 0x15, 0x33, 0x6e, 0x62 } };
    const AnNativeHash contract = { { 0xf9, 0xff, 0xa9, 0xe1, 0xd3, 0x75, 0xc7, 0xa5, 0xce, 0x29, 0xed, 0x52, 0xde, 0xa8, 0x0b, 0x99, 0xfc, 0x04, 0xe4, 0xa5, 0x44, 0x55, 0x76, 0x7a, 0x23, 0x9d, 0x27, 0x55, 0x9b, 0xe6, 0xc0, 0x23 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonactionbarbase_showtooltip_ffxivclientstructs_ffxiv_component_gui_atkresnode__ffxivclientstructs_ffxiv_component_gui_numberarraydata__ffxivclientstructs_ffxiv_component_gui_stringarraydata__system_int32_system_int32_98e2cdb91d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, int32_t arg3, int32_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    const AnNativeBindingId binding = { { 0x98, 0xe2, 0xcd, 0xb9, 0x1d, 0xb2, 0x80, 0x97, 0xaa, 0xc8, 0x7d, 0x73, 0x91, 0x65, 0x84, 0xc1 } };
    const AnNativeHash contract = { { 0xf2, 0x9e, 0x95, 0x2c, 0xa3, 0x5d, 0x25, 0x15, 0x78, 0xf8, 0x5f, 0x11, 0xfe, 0x6c, 0xba, 0xfa, 0x50, 0x8b, 0x4c, 0x4a, 0x8d, 0xc7, 0x72, 0x2a, 0x3b, 0x4b, 0xa5, 0x86, 0xe9, 0x85, 0x7d, 0x01 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonactionbarbase_updatehotbarslot_ffxivclientstructs_ffxiv_client_ui_actionbarslot__ffxivclientstructs_ffxiv_component_gui_numberarraydata__ffxivclientstructs_ffxiv_component_gui_stringarraydata__system_int32_system_int32_97c4ce9a9c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, int32_t arg3, int32_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    const AnNativeBindingId binding = { { 0x97, 0xc4, 0xce, 0x9a, 0x9c, 0xf8, 0xf9, 0x6f, 0x3f, 0x42, 0xd8, 0xf0, 0xd6, 0x9c, 0x70, 0x8a } };
    const AnNativeHash contract = { { 0x48, 0x31, 0x3a, 0xa8, 0x10, 0x97, 0x0e, 0xa9, 0x5a, 0x99, 0x6f, 0x6f, 0xd2, 0xfd, 0x0e, 0x6d, 0x99, 0x12, 0xb1, 0xfe, 0x25, 0x3a, 0xfb, 0x8f, 0x31, 0x1f, 0x1b, 0x28, 0x5a, 0xe2, 0x08, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonactioncross_getbartarget_system_uint32_system_boolean___system_uint32_ccb17e8940(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xcc, 0xb1, 0x7e, 0x89, 0x40, 0xb3, 0x22, 0x15, 0xeb, 0xbb, 0x27, 0x73, 0xf0, 0x85, 0x10, 0xb3 } };
    const AnNativeHash contract = { { 0xd8, 0x01, 0x90, 0xda, 0xc1, 0xca, 0xaa, 0x50, 0xb1, 0xc3, 0x71, 0x1f, 0x46, 0xce, 0xdc, 0x2a, 0xfd, 0xe8, 0xc2, 0x2f, 0x57, 0x36, 0xb2, 0x18, 0xd6, 0xf9, 0xc6, 0x9b, 0x4e, 0x9b, 0xf2, 0x01 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonaethercurrent_settab_system_int32__system_boolean_4ae29cab24(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x4a, 0xe2, 0x9c, 0xab, 0x24, 0xd3, 0x7f, 0x2d, 0xb1, 0x51, 0x6f, 0x60, 0xa8, 0x4d, 0x72, 0x66 } };
    const AnNativeHash contract = { { 0x1c, 0xcf, 0x21, 0xd1, 0x6f, 0xa0, 0xcd, 0x2a, 0xf3, 0x9e, 0x3b, 0x7a, 0xc7, 0xe3, 0x07, 0x5e, 0x6e, 0x9d, 0x5f, 0x33, 0xec, 0x59, 0x2b, 0x2a, 0x79, 0x21, 0x85, 0xf7, 0x5b, 0x9c, 0xa3, 0x04 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonarmouryboard_nexttab_system_byte_103e013f5d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x10, 0x3e, 0x01, 0x3f, 0x5d, 0x39, 0xae, 0x28, 0x80, 0x6d, 0x92, 0xef, 0xaa, 0xf7, 0x7f, 0xf7 } };
    const AnNativeHash contract = { { 0xc8, 0xe3, 0x42, 0xfb, 0x53, 0xfc, 0xb8, 0xc8, 0x85, 0x4d, 0xbe, 0x20, 0xc6, 0xf3, 0x69, 0x22, 0xd8, 0xde, 0x11, 0x16, 0xbb, 0x62, 0xaa, 0x8b, 0xf2, 0x81, 0x59, 0x40, 0x8e, 0x73, 0xb8, 0xf7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonarmouryboard_previoustab_system_byte_ee17f7a53b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xee, 0x17, 0xf7, 0xa5, 0x3b, 0xf5, 0x84, 0x29, 0x9a, 0x98, 0xfd, 0x49, 0x36, 0x3c, 0x25, 0x4b } };
    const AnNativeHash contract = { { 0x29, 0xe9, 0xdd, 0x11, 0xcf, 0x35, 0xcd, 0x2d, 0x0e, 0xfe, 0xa0, 0x19, 0xdd, 0x05, 0x40, 0x7c, 0x1b, 0x84, 0xbf, 0x04, 0xb5, 0xad, 0x55, 0x36, 0x0e, 0xbe, 0xca, 0x83, 0xe9, 0x20, 0x24, 0x2f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonbuddy_settab_system_int32_045d867183(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x04, 0x5d, 0x86, 0x71, 0x83, 0x53, 0x8e, 0x53, 0xc1, 0x59, 0xcf, 0x84, 0x7c, 0x49, 0x3d, 0x05 } };
    const AnNativeHash contract = { { 0xfd, 0x1d, 0x71, 0xc1, 0x7d, 0x9b, 0x09, 0xd6, 0x1f, 0x67, 0x14, 0x47, 0xf2, 0xcf, 0xf1, 0x2a, 0xe9, 0xc6, 0x06, 0x64, 0x73, 0x55, 0x29, 0x37, 0xda, 0x50, 0x38, 0x33, 0x79, 0x0d, 0x19, 0xf9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoncharaselectworldserver_onworldlistitempopulate_system_int32_ffxivclientstructs_ffxiv_component_gui_atkresnode___ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitemrenderer_27a65d92fc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x27, 0xa6, 0x5d, 0x92, 0xfc, 0x2f, 0x38, 0x93, 0xd5, 0xe5, 0x1e, 0x64, 0x8e, 0xc7, 0x99, 0x5e } };
    const AnNativeHash contract = { { 0x75, 0x6d, 0xab, 0xa7, 0xe8, 0xd0, 0x68, 0x75, 0xff, 0x7e, 0xb9, 0x28, 0x19, 0x69, 0x9e, 0xf3, 0xfb, 0x35, 0x3a, 0x6e, 0x5f, 0x94, 0xd8, 0x41, 0x78, 0xd1, 0xe2, 0x9a, 0xa7, 0x9d, 0xd3, 0xbf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoncharacter_settab_system_int32_71eab134ae(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x71, 0xea, 0xb1, 0x34, 0xae, 0x8e, 0xae, 0x51, 0x5e, 0x98, 0x68, 0x2d, 0x93, 0x77, 0x8c, 0xe7 } };
    const AnNativeHash contract = { { 0x16, 0x1a, 0x37, 0x9a, 0x4f, 0x91, 0x28, 0x15, 0x8a, 0xcb, 0x2f, 0x81, 0x2c, 0x3a, 0xa1, 0xaa, 0xb5, 0xdd, 0x13, 0xd2, 0x7f, 0x6a, 0xa4, 0x3d, 0x52, 0x4d, 0x65, 0xc4, 0x54, 0xab, 0xe9, 0x82 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoncharacterclass_settab_system_int32_d5ea7429a4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xd5, 0xea, 0x74, 0x29, 0xa4, 0x68, 0x1c, 0x56, 0xfa, 0x6d, 0x63, 0x67, 0x55, 0x5a, 0x0c, 0xab } };
    const AnNativeHash contract = { { 0xbf, 0x95, 0x5c, 0xb3, 0xf1, 0x2e, 0x50, 0x37, 0x96, 0x1c, 0xcf, 0x01, 0x63, 0xf8, 0xd5, 0x55, 0xe3, 0x22, 0x74, 0x8c, 0x71, 0xd1, 0xa3, 0x2e, 0x7f, 0xb9, 0x0a, 0x60, 0x7a, 0xd5, 0x49, 0x3f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonchatlog_changetab_system_int32_5cc0a7f40e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x5c, 0xc0, 0xa7, 0xf4, 0x0e, 0x9e, 0x7c, 0x3b, 0xba, 0xe3, 0x72, 0xb2, 0xd1, 0x54, 0x52, 0xa1 } };
    const AnNativeHash contract = { { 0xfe, 0x44, 0xc8, 0x19, 0xbc, 0x84, 0x47, 0xf8, 0xf3, 0x04, 0xa5, 0xf2, 0xea, 0xce, 0x09, 0x9c, 0xbe, 0x26, 0xff, 0x3f, 0x10, 0x58, 0x82, 0x8c, 0x3f, 0x76, 0x0b, 0xb4, 0x72, 0x0c, 0x14, 0xac } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonchatlog_iszoomed_system_boolean_5996c0ac53(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x59, 0x96, 0xc0, 0xac, 0x53, 0xd1, 0xd6, 0x2e, 0x2b, 0x41, 0x07, 0x60, 0x06, 0xd2, 0x4c, 0xab } };
    const AnNativeHash contract = { { 0x0e, 0xc3, 0x7e, 0xfd, 0xc0, 0x20, 0x3e, 0xd9, 0x80, 0xe4, 0x5f, 0x5e, 0x20, 0xf2, 0x31, 0x79, 0x07, 0x95, 0x1d, 0xdd, 0xac, 0x2a, 0xfd, 0x77, 0xff, 0x25, 0xcc, 0x81, 0x02, 0x35, 0x50, 0xd4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoncontextmenu_onmenuselected_system_int32_system_byte__system_boolean_3c6362ce13(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x3c, 0x63, 0x62, 0xce, 0x13, 0xde, 0xad, 0x1a, 0xc8, 0x92, 0xe8, 0xe3, 0x48, 0x79, 0x52, 0x7e } };
    const AnNativeHash contract = { { 0x7d, 0x76, 0xef, 0x87, 0x2d, 0x6d, 0x47, 0x2d, 0x9a, 0x0a, 0xb3, 0x37, 0xc6, 0x55, 0x98, 0xd0, 0x8e, 0x3a, 0xc7, 0x80, 0x77, 0xd9, 0x2d, 0x15, 0x34, 0xb5, 0x56, 0x76, 0xd2, 0x96, 0xc4, 0x9d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonfateprogress_settab_system_int32_ffxivclientstructs_ffxiv_component_gui_atkevent_9b86075137(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x9b, 0x86, 0x07, 0x51, 0x37, 0x59, 0xad, 0xc5, 0xbd, 0x59, 0x34, 0x14, 0x47, 0xda, 0xcc, 0xe7 } };
    const AnNativeHash contract = { { 0x38, 0xb1, 0x25, 0xcc, 0xe3, 0x5e, 0x73, 0x30, 0xcb, 0xb7, 0xd3, 0xd9, 0xf5, 0xc7, 0x50, 0xae, 0x6c, 0x81, 0x2d, 0xc8, 0xf4, 0x64, 0x14, 0x0c, 0xb5, 0x57, 0x3c, 0x65, 0xa7, 0x82, 0x1b, 0xe0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonflytext_addflytext_system_uint32_system_uint32_ffxivclientstructs_ffxiv_component_gui_numberarraydata__system_uint32_system_uint32_ffxivclientstructs_ffxiv_component_gui_stringarraydata__system_uint32_system_uint32_system_int32_dd9b861870(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeAddress arg2, uint32_t arg3, uint32_t arg4, AnNativeAddress arg5, uint32_t arg6, uint32_t arg7, int32_t arg8, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[9];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    arguments[4] = andromeda_ffxiv_pack_u32(arg4);
    arguments[5] = andromeda_ffxiv_pack_address(arg5);
    arguments[6] = andromeda_ffxiv_pack_u32(arg6);
    arguments[7] = andromeda_ffxiv_pack_u32(arg7);
    arguments[8] = andromeda_ffxiv_pack_i32(arg8);
    const AnNativeBindingId binding = { { 0xdd, 0x9b, 0x86, 0x18, 0x70, 0x06, 0x88, 0x13, 0xa0, 0xf2, 0x2f, 0x7d, 0x90, 0xbe, 0x9c, 0x0b } };
    const AnNativeHash contract = { { 0x3f, 0xff, 0x11, 0xa6, 0x1f, 0x95, 0xd8, 0xf6, 0x3e, 0xc6, 0xd7, 0x8c, 0x41, 0x95, 0x47, 0xea, 0x82, 0x80, 0x34, 0x8e, 0xb2, 0x80, 0x79, 0x8b, 0x36, 0x97, 0x9f, 0x42, 0x06, 0x46, 0xbd, 0xb9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 9, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addongsinfoeditdeck_setselectedcard_system_int32_5aa7b5b52c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x5a, 0xa7, 0xb5, 0xb5, 0x2c, 0xbb, 0x46, 0x52, 0x12, 0xc5, 0xac, 0xe3, 0x72, 0xe8, 0x41, 0x2f } };
    const AnNativeHash contract = { { 0x2e, 0x3b, 0x67, 0xc8, 0xbb, 0x0c, 0xfd, 0x27, 0x7e, 0x9b, 0x57, 0xd1, 0x8a, 0xcd, 0x40, 0x7b, 0xae, 0xd8, 0x8f, 0xb0, 0x40, 0xc2, 0x7b, 0xe1, 0x22, 0xfd, 0xa0, 0xf9, 0x07, 0x26, 0x2d, 0xff } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addongathering_notifyquickgatherstate_31fb2dc7f2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x31, 0xfb, 0x2d, 0xc7, 0xf2, 0xd8, 0x76, 0x5d, 0x67, 0xe4, 0x03, 0xae, 0xbc, 0x3f, 0x7c, 0xa2 } };
    const AnNativeHash contract = { { 0x26, 0xbc, 0x7c, 0x01, 0x3f, 0xca, 0x66, 0xda, 0xcd, 0x2c, 0xc6, 0xe1, 0x99, 0xff, 0x16, 0x9b, 0xeb, 0xe0, 0x31, 0xf5, 0x8a, 0x51, 0x9a, 0xfc, 0x28, 0x0b, 0xd3, 0x40, 0x1a, 0x5e, 0x4f, 0x69 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventory_settab_system_int32_403c16ecaa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x40, 0x3c, 0x16, 0xec, 0xaa, 0x4e, 0x50, 0x7c, 0xab, 0x2e, 0x58, 0xda, 0xde, 0x45, 0xb3, 0xf6 } };
    const AnNativeHash contract = { { 0xce, 0x27, 0x8c, 0x0e, 0x54, 0x8d, 0xc8, 0x5d, 0x91, 0xa4, 0x05, 0x5f, 0x24, 0xbe, 0x33, 0xbc, 0xdb, 0xd7, 0xb8, 0x7c, 0xa9, 0x95, 0x0a, 0xd8, 0xc2, 0x7e, 0x43, 0x23, 0xe7, 0x6d, 0x84, 0x05 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventorybuddy_settab_system_byte_2756382f86(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x27, 0x56, 0x38, 0x2f, 0x86, 0xe7, 0x8d, 0xf6, 0x04, 0xc5, 0xf1, 0xd3, 0xce, 0x2a, 0x28, 0xd8 } };
    const AnNativeHash contract = { { 0x94, 0x39, 0xf6, 0x4f, 0xff, 0xba, 0x17, 0x96, 0x06, 0x87, 0xd5, 0x30, 0x2a, 0x83, 0xec, 0x66, 0xcb, 0x63, 0x62, 0x37, 0x12, 0xab, 0x26, 0x1c, 0xa3, 0x40, 0x22, 0x03, 0x93, 0xbb, 0x75, 0xeb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventoryevent_settab_system_int32_3928afb505(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x39, 0x28, 0xaf, 0xb5, 0x05, 0x81, 0x1f, 0x1b, 0x1c, 0x75, 0xe3, 0x63, 0xa6, 0x3e, 0xec, 0xd6 } };
    const AnNativeHash contract = { { 0x96, 0xfd, 0xec, 0x7f, 0x6d, 0x5b, 0xa8, 0xf2, 0x91, 0x87, 0x91, 0x52, 0xbe, 0x96, 0xc9, 0x68, 0xc1, 0x27, 0xb0, 0xce, 0xa8, 0xaf, 0x6e, 0x57, 0x09, 0x53, 0xd5, 0x92, 0x0c, 0x3b, 0x40, 0x6f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventoryexpansion_settab_system_int32_system_boolean_d04c6494f0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xd0, 0x4c, 0x64, 0x94, 0xf0, 0x87, 0x4d, 0x22, 0x9b, 0xf9, 0x83, 0x93, 0xa5, 0x1c, 0x3f, 0x7d } };
    const AnNativeHash contract = { { 0x24, 0x72, 0x75, 0x4f, 0x2f, 0x7d, 0xbb, 0x97, 0x07, 0x99, 0x6a, 0x92, 0xba, 0xa9, 0xaf, 0x50, 0xc1, 0x5d, 0x09, 0xde, 0xf0, 0xb7, 0xda, 0x9b, 0xa6, 0x87, 0x47, 0xd8, 0x3c, 0x70, 0x41, 0x40 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventorylarge_settab_system_int32_8fca7fd5c7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x8f, 0xca, 0x7f, 0xd5, 0xc7, 0x52, 0x5d, 0x1e, 0x74, 0x65, 0xe7, 0x0e, 0x51, 0x6c, 0xab, 0x39 } };
    const AnNativeHash contract = { { 0x35, 0x5c, 0xec, 0xbf, 0x07, 0x41, 0xda, 0xe3, 0xd1, 0xe0, 0xab, 0xeb, 0x3c, 0x5c, 0x69, 0xbd, 0xb5, 0x26, 0x8a, 0xb3, 0x34, 0x9a, 0x5b, 0xbf, 0x1c, 0xf6, 0x73, 0x75, 0x8e, 0xc3, 0x85, 0x37 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventoryretainer_settab_system_int32_f1322b44f4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xf1, 0x32, 0x2b, 0x44, 0xf4, 0x7b, 0xea, 0xd0, 0x32, 0x71, 0x75, 0xa3, 0x3a, 0xfd, 0xde, 0x1f } };
    const AnNativeHash contract = { { 0x68, 0x1c, 0x5f, 0x51, 0x86, 0xe5, 0x2f, 0x2c, 0x9e, 0xfc, 0xed, 0xf8, 0x64, 0x32, 0x59, 0x44, 0x0e, 0x13, 0xf3, 0x5d, 0x2e, 0xca, 0x37, 0x73, 0x17, 0x33, 0x65, 0x06, 0x62, 0x58, 0x86, 0xc7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addoninventoryretainerlarge_settab_system_int32_a02d72818c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xa0, 0x2d, 0x72, 0x81, 0x8c, 0x47, 0x46, 0x0c, 0x5a, 0x51, 0x31, 0x0d, 0x05, 0x28, 0x97, 0x42 } };
    const AnNativeHash contract = { { 0xa9, 0x71, 0x10, 0x75, 0xa5, 0xbb, 0x7a, 0x6c, 0x01, 0x17, 0xba, 0x5d, 0x16, 0x54, 0xdb, 0xb0, 0x36, 0xbc, 0x7f, 0x1c, 0x5c, 0xcc, 0xbc, 0x16, 0xa7, 0xa8, 0x0b, 0x20, 0x60, 0x6d, 0x03, 0xbb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonitemdetail_generateitemtooltip_ffxivclientstructs_ffxiv_component_gui_numberarraydata__ffxivclientstructs_ffxiv_component_gui_stringarraydata_2a29225ca4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x2a, 0x29, 0x22, 0x5c, 0xa4, 0xbd, 0xf2, 0x50, 0x88, 0x66, 0xdb, 0xb1, 0x26, 0x09, 0x36, 0x98 } };
    const AnNativeHash contract = { { 0xc3, 0x3f, 0xe8, 0x6c, 0xc8, 0xd8, 0xd1, 0x1c, 0xf5, 0x89, 0x9f, 0x6f, 0xbe, 0xe4, 0xb2, 0x61, 0x87, 0x14, 0x8c, 0x4c, 0xd5, 0x22, 0xe1, 0x31, 0x70, 0x22, 0xa5, 0x84, 0x5d, 0x1a, 0x96, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

