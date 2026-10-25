#ifndef ANDROMEDA_FFXIV_NATIVE_061_H
#define ANDROMEDA_FFXIV_NATIVE_061_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setowneraddon_ffxivclientstructs_ffxiv_component_gui_atkunitbase__system_int32_191978b4dd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x19, 0x19, 0x78, 0xb4, 0xdd, 0xcc, 0x38, 0xa0, 0x0f, 0x71, 0xa3, 0x65, 0xb4, 0xb0, 0x57, 0x6e } };
    const AnNativeHash contract = { { 0x95, 0x5f, 0x23, 0xab, 0x46, 0x8a, 0xa4, 0xf2, 0xd5, 0x51, 0xc8, 0x6e, 0x78, 0x58, 0x6a, 0x43, 0x2f, 0xa1, 0x01, 0x1f, 0x7b, 0x0f, 0x0b, 0x9d, 0x1f, 0x90, 0x32, 0x30, 0xe8, 0xe0, 0xbb, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setportraitcomponent_ffxivclientstructs_ffxiv_component_gui_atkresnode_7f760ce28e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x7f, 0x76, 0x0c, 0xe2, 0x8e, 0xc0, 0x33, 0xe3, 0x1b, 0x80, 0xb4, 0x9e, 0x40, 0xe7, 0xc6, 0xc8 } };
    const AnNativeHash contract = { { 0xb1, 0x8a, 0xf1, 0x46, 0xcb, 0xdd, 0x5a, 0x54, 0xe7, 0xe8, 0x5d, 0xf8, 0x5f, 0xc4, 0x76, 0x78, 0x46, 0xa2, 0x60, 0xf9, 0x24, 0xbb, 0xfa, 0x37, 0x2f, 0xd3, 0x17, 0xc1, 0xc3, 0x8e, 0x41, 0x56 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setpreviewcomponent_ffxivclientstructs_ffxiv_component_gui_atkresnode_27d40fff65(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x27, 0xd4, 0x0f, 0xff, 0x65, 0x2f, 0xad, 0x3e, 0x50, 0x62, 0x5a, 0x4e, 0x0f, 0x6f, 0x2c, 0xd4 } };
    const AnNativeHash contract = { { 0x0a, 0x7f, 0x3d, 0x41, 0x2f, 0x71, 0xa6, 0x17, 0x31, 0x4b, 0x8e, 0x24, 0x85, 0xd8, 0x27, 0x5c, 0x1a, 0x61, 0x68, 0x51, 0xfe, 0xba, 0x92, 0xde, 0x89, 0x2d, 0xf7, 0xeb, 0x95, 0x9f, 0xdf, 0xf7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setpreviewerrorvisibility_system_boolean_6dd8e487df(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x6d, 0xd8, 0xe4, 0x87, 0xdf, 0xfe, 0xc3, 0x61, 0x6f, 0xa3, 0x38, 0x5b, 0x9c, 0xa4, 0xee, 0x66 } };
    const AnNativeHash contract = { { 0xa5, 0x81, 0x4c, 0x0a, 0x18, 0xe7, 0xf1, 0x15, 0x61, 0xa0, 0x32, 0x07, 0x7c, 0x98, 0xbd, 0x1b, 0xdf, 0xe5, 0xaf, 0xe1, 0xac, 0x8f, 0xd0, 0x38, 0xff, 0xa0, 0x91, 0xd1, 0xfd, 0x5b, 0x3a, 0x69 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setpreviewtexture_ffxivclientstructs_ffxiv_client_graphics_kernel_texture_ea36b23746(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xea, 0x36, 0xb2, 0x37, 0x46, 0x5c, 0x19, 0xb1, 0x62, 0xbe, 0x2e, 0x28, 0x8b, 0x92, 0x37, 0x32 } };
    const AnNativeHash contract = { { 0x3e, 0x62, 0x81, 0xb4, 0x7c, 0x41, 0x34, 0x88, 0xd1, 0x25, 0x56, 0xc3, 0x3c, 0x38, 0xb5, 0xe4, 0xc2, 0x74, 0x59, 0x69, 0x6d, 0x79, 0x04, 0x16, 0xe4, 0x2d, 0x06, 0x60, 0x27, 0x4d, 0xf1, 0x12 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_previewcontroller_setresetbutton_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton__system_uint32_9333292855(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x93, 0x33, 0x29, 0x28, 0x55, 0xa1, 0x13, 0x57, 0xf7, 0xff, 0xd9, 0x13, 0x02, 0x02, 0x2b, 0x87 } };
    const AnNativeHash contract = { { 0x08, 0x5d, 0x8c, 0x7a, 0x4a, 0x3a, 0x6d, 0xe2, 0x04, 0x79, 0x5a, 0xa7, 0xc0, 0x95, 0xcf, 0x36, 0x39, 0x43, 0xb1, 0x6e, 0xf0, 0xaf, 0xdf, 0xcc, 0x49, 0x10, 0x8e, 0xff, 0x7d, 0x63, 0x55, 0x9c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkhistory_getcurrent2_ffxivclientstructs_ffxiv_client_system_string_utf8string_c00b4cafcf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xc0, 0x0b, 0x4c, 0xaf, 0xcf, 0x55, 0x08, 0x1f, 0x58, 0x11, 0xb5, 0x7c, 0x9f, 0x3c, 0x7d, 0x74 } };
    const AnNativeHash contract = { { 0xe9, 0x14, 0x73, 0xc0, 0x67, 0x09, 0xc5, 0xcc, 0x9e, 0xab, 0xc2, 0x95, 0x91, 0x07, 0x5a, 0xf8, 0xc3, 0x3c, 0x10, 0x9d, 0x24, 0xcb, 0xe5, 0x46, 0xaa, 0xcd, 0x34, 0xc1, 0xcb, 0xf7, 0x16, 0x71 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkhistory_getcurrent_ffxivclientstructs_ffxiv_client_system_string_utf8string_bec7e325e3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xbe, 0xc7, 0xe3, 0x25, 0xe3, 0x27, 0x19, 0xaa, 0x25, 0xe1, 0x4b, 0xfb, 0x0a, 0x18, 0x7b, 0xe0 } };
    const AnNativeHash contract = { { 0xe2, 0xd3, 0x39, 0x5c, 0x46, 0x42, 0x78, 0xf6, 0xb0, 0xe9, 0x09, 0x97, 0xd4, 0x70, 0x2b, 0xf5, 0x1e, 0xce, 0x11, 0x9f, 0xc2, 0xe5, 0x1d, 0x01, 0x50, 0xc8, 0xb0, 0x47, 0x5d, 0x0a, 0xe1, 0x4e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkhistory_next_system_boolean_9d04518659(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x9d, 0x04, 0x51, 0x86, 0x59, 0xce, 0xb7, 0xa7, 0x74, 0xd3, 0x62, 0xcd, 0xf6, 0x86, 0x19, 0xd5 } };
    const AnNativeHash contract = { { 0xb5, 0x0a, 0xd0, 0x8e, 0x9a, 0x85, 0x66, 0xe2, 0xa7, 0xb5, 0xb1, 0x98, 0xad, 0xfc, 0x33, 0xbc, 0x67, 0x92, 0x13, 0xde, 0x3a, 0x0a, 0x5f, 0x0f, 0x43, 0xa5, 0x10, 0xd4, 0x23, 0xe8, 0x3c, 0x66 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkhistory_previous_system_boolean_2c4a844d55(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x2c, 0x4a, 0x84, 0x4d, 0x55, 0x1c, 0xbe, 0x10, 0x85, 0xd6, 0x82, 0x12, 0x6d, 0x34, 0x90, 0xb4 } };
    const AnNativeHash contract = { { 0xb6, 0xf5, 0xc1, 0xfc, 0x36, 0xbe, 0x78, 0x70, 0x77, 0xa5, 0xc3, 0x43, 0xa9, 0x7b, 0x84, 0x75, 0x9e, 0x71, 0x16, 0x5a, 0x4f, 0xfb, 0xce, 0xb3, 0x3f, 0xb0, 0x41, 0x35, 0x06, 0x2e, 0x04, 0xd7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkhistory_reset_8f66d8d40f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x8f, 0x66, 0xd8, 0xd4, 0x0f, 0xea, 0x2a, 0x8c, 0x83, 0xbe, 0xc4, 0x0f, 0xe1, 0xe4, 0xc1, 0x2a } };
    const AnNativeHash contract = { { 0x65, 0x7b, 0x5e, 0x41, 0xfd, 0x35, 0x9c, 0xe9, 0x3b, 0x2f, 0x46, 0x15, 0x7c, 0xf2, 0x7e, 0x34, 0xcb, 0x0c, 0xa9, 0xc7, 0xf3, 0xc9, 0x43, 0xfc, 0x72, 0x59, 0x88, 0x77, 0x3c, 0xd9, 0xdb, 0x8c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache_clear_a754b88835(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa7, 0x54, 0xb8, 0x88, 0x35, 0xf6, 0xc4, 0xa7, 0xdc, 0xc4, 0x02, 0x49, 0xf5, 0xf0, 0x4c, 0xc5 } };
    const AnNativeHash contract = { { 0xdc, 0x32, 0x21, 0x20, 0x72, 0x79, 0xd2, 0x42, 0xa1, 0xbb, 0x58, 0x62, 0x47, 0x98, 0x7b, 0x35, 0x1d, 0x2b, 0x47, 0x66, 0x17, 0x22, 0x99, 0x82, 0xe3, 0x95, 0x07, 0xe6, 0xeb, 0x8c, 0x82, 0xf3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache_dtor_system_byte__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache_148a418399(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x14, 0x8a, 0x41, 0x83, 0x99, 0x85, 0x08, 0x02, 0x83, 0xe1, 0x67, 0x10, 0xeb, 0x83, 0xf2, 0xe0 } };
    const AnNativeHash contract = { { 0xe6, 0x90, 0x2d, 0x78, 0x6c, 0x00, 0xb5, 0xbe, 0xa3, 0xa2, 0xf5, 0xca, 0x23, 0xbc, 0x1b, 0x14, 0xca, 0xda, 0xfd, 0x40, 0xf0, 0xe4, 0xd9, 0xef, 0xbf, 0xa7, 0x3e, 0x72, 0x29, 0x1f, 0xac, 0x9c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache_setfrominventoryitem_ffxivclientstructs_ffxiv_client_game_inventoryitem___system_boolean_5431f7b5c4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x54, 0x31, 0xf7, 0xb5, 0xc4, 0x71, 0xf3, 0x35, 0xb4, 0x65, 0xde, 0x2a, 0xe2, 0x96, 0xa5, 0x9e } };
    const AnNativeHash contract = { { 0x5b, 0x64, 0xf3, 0x64, 0x16, 0xf0, 0x40, 0x80, 0x7b, 0x0c, 0xba, 0x88, 0xa8, 0x2c, 0x07, 0x10, 0xbf, 0x94, 0xf7, 0x6e, 0x84, 0x32, 0xce, 0xe9, 0xc2, 0xe3, 0xbb, 0x8c, 0x66, 0x16, 0x23, 0x02 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_itemcache_update_system_uint32_system_void__system_uint32_system_void_b49e47b465(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xb4, 0x9e, 0x47, 0xb4, 0x65, 0x99, 0xed, 0x2e, 0x53, 0x14, 0x04, 0xcd, 0x77, 0x1f, 0x17, 0xc2 } };
    const AnNativeHash contract = { { 0xd8, 0x01, 0x53, 0x5a, 0x3e, 0x3a, 0x46, 0x7f, 0x73, 0x16, 0xd0, 0x73, 0x20, 0x86, 0x67, 0x59, 0x60, 0x09, 0xf2, 0xae, 0x18, 0xf5, 0xe1, 0x3e, 0xc0, 0x72, 0x30, 0x47, 0xeb, 0xf4, 0xa6, 0x07 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_raptureatkunitmanager_getaddonbynamehash_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkunitbase_426b8f3bdb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x42, 0x6b, 0x8f, 0x3b, 0xdb, 0xb9, 0x96, 0x7f, 0x33, 0x6f, 0xe8, 0x9f, 0xa8, 0xb9, 0x65, 0x16 } };
    const AnNativeHash contract = { { 0x77, 0x3b, 0xce, 0x4e, 0xc5, 0x8c, 0x47, 0xf3, 0x66, 0x92, 0x25, 0xaa, 0xcc, 0x09, 0x46, 0xfd, 0x8e, 0x63, 0x7b, 0xa7, 0x64, 0x87, 0x2c, 0x99, 0xbb, 0xe8, 0x0f, 0x61, 0x71, 0xe7, 0x64, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_cancelmacro_702cd41e83(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x70, 0x2c, 0xd4, 0x1e, 0x83, 0xaa, 0x9c, 0x8c, 0x27, 0xb4, 0x1f, 0x51, 0xa1, 0xb7, 0x15, 0x82 } };
    const AnNativeHash contract = { { 0xef, 0xe9, 0x81, 0x38, 0xc6, 0x62, 0x82, 0x48, 0xdf, 0x33, 0xfc, 0x00, 0xad, 0x0e, 0x44, 0x72, 0x8c, 0xea, 0xd8, 0x03, 0x49, 0xd0, 0x8f, 0x9a, 0x7a, 0xdd, 0x53, 0xf6, 0x33, 0x64, 0x34, 0x77 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_changechatchannel_system_int32_system_uint32_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_boolean__system_boolean_bdda169ff1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint32_t arg1, AnNativeAddress arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0xbd, 0xda, 0x16, 0x9f, 0xf1, 0x9e, 0xb7, 0x68, 0xe3, 0x6d, 0x74, 0x12, 0xa7, 0x0b, 0x32, 0x37 } };
    const AnNativeHash contract = { { 0xbc, 0x40, 0x2d, 0x81, 0xe4, 0xe4, 0x4b, 0x9c, 0x3f, 0xc5, 0xc6, 0x80, 0xed, 0xeb, 0x3a, 0x71, 0x05, 0x26, 0x75, 0x61, 0xf2, 0x28, 0x21, 0x78, 0xe4, 0xd4, 0x8c, 0x2a, 0x9f, 0xd7, 0x94, 0xb1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_executemacro_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_66ea42f1e3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x66, 0xea, 0x42, 0xf1, 0xe3, 0x89, 0xf9, 0xff, 0x25, 0xbf, 0x86, 0x2e, 0x12, 0x73, 0x93, 0x24 } };
    const AnNativeHash contract = { { 0xf4, 0xb7, 0x78, 0xa1, 0x0e, 0xf9, 0x99, 0xf8, 0xbb, 0x83, 0x60, 0xe5, 0x8c, 0xc6, 0x49, 0xf8, 0x84, 0x61, 0x04, 0x74, 0xcb, 0x92, 0xac, 0x4e, 0x88, 0xab, 0x70, 0x18, 0x82, 0x92, 0x3b, 0x29 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_replyinselectedchatmode_96d408f2cd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x96, 0xd4, 0x08, 0xf2, 0xcd, 0x9c, 0x0d, 0x98, 0x10, 0xeb, 0x25, 0xd5, 0x3d, 0x1e, 0x25, 0xbf } };
    const AnNativeHash contract = { { 0xfe, 0xf6, 0x7a, 0xfe, 0xb2, 0xcd, 0xe7, 0x98, 0xf0, 0xcd, 0x55, 0xa2, 0x89, 0xd0, 0x7a, 0xb2, 0x71, 0xf5, 0xcb, 0xde, 0xc5, 0x00, 0x1c, 0x59, 0xbf, 0x62, 0x9f, 0x2a, 0x4c, 0x5f, 0x9b, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_setcontexttelltarget_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint16_system_uint64_system_uint64_system_uint16_system_boolean__system_boolean_810de1c750(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint16_t arg2, uint64_t arg3, uint64_t arg4, uint16_t arg5, uint8_t arg6, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[7];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    arguments[4] = andromeda_ffxiv_pack_u64(arg4);
    arguments[5] = andromeda_ffxiv_pack_u16(arg5);
    arguments[6] = andromeda_ffxiv_pack_u8(arg6);
    const AnNativeBindingId binding = { { 0x81, 0x0d, 0xe1, 0xc7, 0x50, 0x01, 0xa4, 0xfe, 0x85, 0x88, 0x6c, 0x96, 0x5a, 0x58, 0x31, 0x09 } };
    const AnNativeHash contract = { { 0x92, 0xaf, 0x08, 0x2f, 0xfb, 0xaf, 0xfb, 0x3b, 0x82, 0x3a, 0xde, 0xa1, 0x68, 0xd7, 0xe4, 0x75, 0xc9, 0x59, 0x97, 0x08, 0x6b, 0x1d, 0xb2, 0x75, 0x8d, 0x99, 0xe2, 0xc6, 0xc3, 0x25, 0x51, 0xef } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 7, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_setcontexttelltargetinforay_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint16_system_uint64_system_uint64_system_uint16_d8cce7b144(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint16_t arg2, uint64_t arg3, uint64_t arg4, uint16_t arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    arguments[4] = andromeda_ffxiv_pack_u64(arg4);
    arguments[5] = andromeda_ffxiv_pack_u16(arg5);
    const AnNativeBindingId binding = { { 0xd8, 0xcc, 0xe7, 0xb1, 0x44, 0x35, 0x41, 0xf0, 0xf0, 0x55, 0x9f, 0xc3, 0x6d, 0xe0, 0x8c, 0xad } };
    const AnNativeHash contract = { { 0xd7, 0x92, 0x9f, 0x0d, 0x31, 0x42, 0xb1, 0xf8, 0xbc, 0x16, 0x1c, 0x66, 0x7b, 0x4a, 0x79, 0x4f, 0x75, 0xe4, 0x5a, 0x41, 0xf0, 0x23, 0xc6, 0x10, 0x15, 0xd9, 0x24, 0x6c, 0xb6, 0x5b, 0xf6, 0x8c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_settelltargetinforay_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint16_system_uint64_system_uint64_system_uint16_system_boolean__system_boolean_cfd3990a85(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint16_t arg2, uint64_t arg3, uint64_t arg4, uint16_t arg5, uint8_t arg6, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[7];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    arguments[4] = andromeda_ffxiv_pack_u64(arg4);
    arguments[5] = andromeda_ffxiv_pack_u16(arg5);
    arguments[6] = andromeda_ffxiv_pack_u8(arg6);
    const AnNativeBindingId binding = { { 0xcf, 0xd3, 0x99, 0x0a, 0x85, 0xfe, 0x61, 0x53, 0x30, 0xc0, 0xff, 0x1f, 0x10, 0x9b, 0x55, 0xf7 } };
    const AnNativeHash contract = { { 0x88, 0xce, 0x8c, 0x2e, 0xab, 0x51, 0xfe, 0x57, 0xf2, 0x52, 0xab, 0x1f, 0x00, 0xdf, 0xac, 0xcc, 0x74, 0xa6, 0x42, 0x39, 0x6d, 0x2b, 0x3d, 0x69, 0xbf, 0x21, 0x84, 0xbb, 0xcf, 0x6d, 0x36, 0xba } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 7, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_shell_raptureshellmodule_trygetmacroiconcommand_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro__system_void___system_boolean_3f160c508d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x3f, 0x16, 0x0c, 0x50, 0x8d, 0x2f, 0x75, 0x22, 0x7a, 0x23, 0x74, 0x86, 0xf1, 0xf9, 0x4d, 0x91 } };
    const AnNativeHash contract = { { 0x98, 0x80, 0xd1, 0x3d, 0xf6, 0x9c, 0x2f, 0x4e, 0xa1, 0xea, 0x3a, 0x92, 0xb3, 0x12, 0x62, 0x06, 0x6b, 0xbc, 0x4b, 0xa8, 0xcd, 0x3d, 0x54, 0x24, 0x7b, 0x95, 0x81, 0x73, 0x11, 0x74, 0xff, 0x40 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_getfirstbutton_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton_7b173f4321(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x7b, 0x17, 0x3f, 0x43, 0x21, 0x35, 0x5b, 0x4b, 0x19, 0x07, 0xab, 0xbd, 0xd3, 0x57, 0x58, 0x3b } };
    const AnNativeHash contract = { { 0xd7, 0x5d, 0x35, 0x3b, 0xb4, 0xe4, 0x23, 0x41, 0x66, 0x8e, 0x0f, 0x44, 0x69, 0xfb, 0x71, 0xa7, 0x08, 0xa4, 0x13, 0x6c, 0xa7, 0xef, 0xfa, 0x60, 0x22, 0xe5, 0x7a, 0x11, 0x0d, 0x1d, 0xf0, 0xb5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_getlastbutton_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton_4d25a93164(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x4d, 0x25, 0xa9, 0x31, 0x64, 0x58, 0x3e, 0xa7, 0xe2, 0xab, 0xd1, 0x20, 0x98, 0x33, 0xe6, 0xf4 } };
    const AnNativeHash contract = { { 0x46, 0x26, 0xd6, 0x8b, 0xfe, 0x47, 0x50, 0xc7, 0x8e, 0xc1, 0xfa, 0xc1, 0x9a, 0xd9, 0x34, 0x0b, 0xbe, 0xa6, 0x92, 0x0d, 0x57, 0x09, 0x9d, 0xc5, 0x11, 0xe3, 0xf1, 0xb4, 0x11, 0x0b, 0x0e, 0xf4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_gettabindex_system_int32_afc6ec12b1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xaf, 0xc6, 0xec, 0x12, 0xb1, 0x89, 0x93, 0xd4, 0x51, 0x2c, 0xd1, 0xaa, 0x7d, 0xc3, 0x03, 0x07 } };
    const AnNativeHash contract = { { 0x9a, 0x81, 0xe7, 0x2c, 0x13, 0x7d, 0x26, 0x37, 0x84, 0x67, 0x5e, 0x52, 0x3d, 0xb8, 0x8e, 0xc0, 0xf8, 0xb3, 0x22, 0x83, 0x8c, 0x15, 0x8f, 0x9a, 0x3b, 0x04, 0x12, 0x1d, 0x17, 0xdd, 0x63, 0xfe } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_registerinputreceivedevent_ffxivclientstructs_ffxiv_component_gui_atkunitbase_d57a274bf7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xd5, 0x7a, 0x27, 0x4b, 0xf7, 0xba, 0x2a, 0x79, 0x7a, 0xa0, 0x23, 0x62, 0x2c, 0x56, 0x17, 0xc1 } };
    const AnNativeHash contract = { { 0xc0, 0x61, 0x7a, 0xfa, 0x43, 0xf0, 0xaf, 0xb0, 0x83, 0x70, 0x9b, 0x1f, 0xde, 0x09, 0x91, 0x60, 0x3a, 0xe3, 0x1b, 0xa4, 0x72, 0x28, 0xde, 0x3c, 0x5c, 0xe1, 0x21, 0xdd, 0x67, 0x0b, 0xb2, 0x2f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_settabcount_system_int32_7c7e6d5805(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x7c, 0x7e, 0x6d, 0x58, 0x05, 0xf3, 0x53, 0x28, 0x64, 0x1c, 0xbc, 0x98, 0x12, 0x29, 0x53, 0x9d } };
    const AnNativeHash contract = { { 0x72, 0x44, 0x86, 0x21, 0x6e, 0xbc, 0x5d, 0xc8, 0x92, 0x53, 0xe2, 0x5d, 0xa8, 0x0d, 0xeb, 0x64, 0x81, 0xa0, 0x76, 0x44, 0x4e, 0xb9, 0x93, 0x73, 0x72, 0xa9, 0xf7, 0xa2, 0xdf, 0xae, 0xc4, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_settabindex_system_int32_fbe5f9d266(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xfb, 0xe5, 0xf9, 0xd2, 0x66, 0xb8, 0x7f, 0xbc, 0xa7, 0x68, 0x56, 0x23, 0x71, 0xd6, 0xfd, 0x51 } };
    const AnNativeHash contract = { { 0x60, 0x90, 0x89, 0xd3, 0x0b, 0xa7, 0xc7, 0x39, 0x29, 0xc5, 0x95, 0x10, 0x65, 0x64, 0x3f, 0x29, 0x91, 0xaf, 0x44, 0xd1, 0x3f, 0xfd, 0xed, 0x3c, 0x75, 0x9d, 0x1f, 0x0f, 0x38, 0x54, 0x99, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_tabcontroller_settabindexandcallback_system_int32_c3bccc407f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xc3, 0xbc, 0xcc, 0x40, 0x7f, 0x94, 0x45, 0x9f, 0xa3, 0xe5, 0xb6, 0x16, 0xd0, 0xfb, 0x54, 0x84 } };
    const AnNativeHash contract = { { 0x35, 0xac, 0x00, 0x37, 0xdb, 0xc1, 0x3e, 0x8d, 0xa1, 0xd9, 0xa4, 0x15, 0xcf, 0xc7, 0xdc, 0xf7, 0xe1, 0xa7, 0x84, 0x62, 0x67, 0x37, 0x0e, 0x8b, 0x39, 0x28, 0x68, 0xec, 0x2f, 0x9b, 0xbe, 0xe8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

