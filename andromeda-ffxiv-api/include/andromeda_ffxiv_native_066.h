#ifndef ANDROMEDA_FFXIV_NATIVE_066_H
#define ANDROMEDA_FFXIV_NATIVE_066_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showfatereward_ffxivclientstructs_ffxiv_client_game_network_faterewardpacket__ffxivclientstructs_ffxiv_client_game_network_faterewardpacket_itemreward__system_uint32_fb50d28cd6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xfb, 0x50, 0xd2, 0x8c, 0xd6, 0xf0, 0xfd, 0x9b, 0xe6, 0x22, 0xda, 0x45, 0x08, 0x0c, 0x3c, 0x8c } };
    const AnNativeHash contract = { { 0x1e, 0xab, 0xf4, 0x79, 0xc9, 0x34, 0xae, 0x60, 0x04, 0xb9, 0x10, 0xff, 0x21, 0x89, 0x13, 0xf1, 0x8e, 0x07, 0x26, 0xf9, 0x19, 0xca, 0x90, 0x04, 0xac, 0x2f, 0x57, 0x20, 0xd3, 0x10, 0x2c, 0x2e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showgoldsaucerreward_system_byte_system_uint32_system_uint32_system_uint32_e40a973c14(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint32_t arg1, uint32_t arg2, uint32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    const AnNativeBindingId binding = { { 0xe4, 0x0a, 0x97, 0x3c, 0x14, 0x0b, 0xa1, 0x0a, 0xd0, 0x32, 0xb4, 0xc6, 0xef, 0xdc, 0x80, 0xce } };
    const AnNativeHash contract = { { 0x25, 0xa7, 0x09, 0xa9, 0x18, 0x39, 0xc2, 0xd2, 0x8e, 0xd7, 0x01, 0x80, 0xbe, 0x70, 0x28, 0xff, 0xfd, 0x54, 0xfb, 0xaf, 0xfb, 0x3a, 0x50, 0xac, 0x6d, 0x39, 0x7d, 0x51, 0x2a, 0x85, 0x9a, 0x66 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showgrandcompanyrankup_system_uint32_system_uint32_system_boolean_cd842ab94b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xcd, 0x84, 0x2a, 0xb9, 0x4b, 0x9f, 0xf1, 0x39, 0xa6, 0x2a, 0xd2, 0x56, 0x76, 0xa6, 0x5c, 0x0c } };
    const AnNativeHash contract = { { 0x83, 0xec, 0x51, 0x2f, 0xff, 0xf8, 0x3f, 0x8f, 0xdd, 0xdf, 0x12, 0xc4, 0x4c, 0x41, 0xa2, 0x1c, 0x0e, 0x4f, 0x2c, 0x2b, 0x57, 0xe2, 0x31, 0xa3, 0xed, 0x69, 0xcb, 0x86, 0xbf, 0x9f, 0x97, 0x2e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showhousingharvest_system_uint32_system_int32_system_uint32_d2a33d185c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, int32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xd2, 0xa3, 0x3d, 0x18, 0x5c, 0xe7, 0x29, 0xd0, 0x1f, 0xf4, 0x65, 0xad, 0x69, 0x72, 0x05, 0x4c } };
    const AnNativeHash contract = { { 0x21, 0x0a, 0x41, 0xe0, 0x51, 0x93, 0x6e, 0xe0, 0xfb, 0x20, 0xbe, 0xb3, 0x3f, 0xe2, 0xd5, 0x00, 0xa0, 0xf1, 0xfb, 0x57, 0x28, 0x0a, 0xe0, 0xb7, 0x63, 0xd6, 0x11, 0xbb, 0x03, 0xfa, 0xd9, 0xc5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showimage_system_uint32_system_boolean_system_int32_system_boolean_a881128cfc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, int32_t arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0xa8, 0x81, 0x12, 0x8c, 0xfc, 0x7b, 0x03, 0x57, 0x59, 0x39, 0x0c, 0x80, 0x68, 0x05, 0x1d, 0xec } };
    const AnNativeHash contract = { { 0xa0, 0xd0, 0x1f, 0x55, 0xb9, 0x7b, 0x71, 0x06, 0x1f, 0x2a, 0xc3, 0x01, 0x3b, 0x21, 0x64, 0xc0, 0x29, 0x6a, 0x39, 0x76, 0x54, 0x05, 0x24, 0xc2, 0x55, 0x1c, 0x38, 0x8c, 0x4b, 0x9d, 0x0b, 0x46 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showlocationtitle_system_uint32_system_boolean_system_boolean_system_int32_c97fcb4290(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, uint8_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xc9, 0x7f, 0xcb, 0x42, 0x90, 0x27, 0xfe, 0x1d, 0xdb, 0xd0, 0x8b, 0x70, 0x01, 0xac, 0x63, 0x09 } };
    const AnNativeHash contract = { { 0x67, 0x48, 0xd1, 0x21, 0x66, 0x00, 0xb4, 0xb5, 0x33, 0x56, 0x91, 0x58, 0xdc, 0x4b, 0xfd, 0x4a, 0x83, 0xc4, 0x6c, 0x0d, 0xd3, 0x70, 0xa0, 0x9f, 0xad, 0xce, 0x49, 0xe9, 0x47, 0x54, 0x48, 0x1b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showstreak_system_int32_system_int32_8ae247b832(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x8a, 0xe2, 0x47, 0xb8, 0x32, 0xf1, 0x72, 0x7b, 0x48, 0xbc, 0x12, 0xd9, 0x18, 0xd0, 0x06, 0xad } };
    const AnNativeHash contract = { { 0x3f, 0x0d, 0x2d, 0xcb, 0xfe, 0x8a, 0x12, 0x36, 0x2b, 0x73, 0xeb, 0xad, 0x90, 0xd6, 0xf7, 0x40, 0xd0, 0x69, 0x2d, 0x6a, 0x15, 0x86, 0xb2, 0xec, 0x2f, 0x38, 0xa5, 0x40, 0x44, 0x3a, 0x5f, 0x33 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showtalksubtitle_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_single_f62f441e05(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0xf6, 0x2f, 0x44, 0x1e, 0x05, 0x09, 0x77, 0xbd, 0xc0, 0x1b, 0xda, 0x70, 0x87, 0x8a, 0xfb, 0xd5 } };
    const AnNativeHash contract = { { 0x33, 0xbd, 0x0d, 0x21, 0x8d, 0xeb, 0x5f, 0x3a, 0xf8, 0x33, 0x9a, 0x12, 0xce, 0x8b, 0x0f, 0x9c, 0x07, 0xa6, 0x36, 0xc6, 0x3d, 0x3e, 0x0e, 0xd8, 0xc0, 0x63, 0xa9, 0x5f, 0xee, 0xa7, 0x45, 0x5f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showtextchain_system_int32_system_int32_859d1eebfa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x85, 0x9d, 0x1e, 0xeb, 0xfa, 0x25, 0x8d, 0x40, 0x4e, 0x58, 0xf9, 0x54, 0x18, 0x2c, 0xc8, 0xb3 } };
    const AnNativeHash contract = { { 0xaa, 0xba, 0x0d, 0x83, 0xfa, 0xc7, 0x07, 0x37, 0x1b, 0x9b, 0xeb, 0x3a, 0xfb, 0xb0, 0xec, 0x74, 0x08, 0x49, 0x02, 0x77, 0x19, 0x62, 0x57, 0x63, 0x6e, 0x2d, 0xb5, 0x34, 0x35, 0x5b, 0xe9, 0xc5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_uimoduleinterface_showtextclasschange_system_uint32_1f8ee15973(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x1f, 0x8e, 0xe1, 0x59, 0x73, 0x7b, 0x10, 0xab, 0x16, 0x08, 0x69, 0xc3, 0x76, 0x33, 0xa4, 0xda } };
    const AnNativeHash contract = { { 0xe1, 0xa6, 0x52, 0xba, 0xba, 0xca, 0xf8, 0x33, 0xb2, 0x6b, 0x56, 0xbf, 0x89, 0xb8, 0x56, 0x96, 0xee, 0xb3, 0x66, 0xb6, 0x98, 0x7e, 0x44, 0xcb, 0x60, 0xf8, 0xe6, 0x71, 0x22, 0xa4, 0x9c, 0x18 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_bgcollisionmodule_raycastmaterialfilter_ffxivclientstructs_ffxiv_common_component_bgcollision_raycasthit__system_numerics_vector3__system_numerics_vector3__system_single_system_int32_system_int32___system_boolean_87ad4a6bd3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, float arg3, int32_t arg4, AnNativeAddress arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_f32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    arguments[5] = andromeda_ffxiv_pack_address(arg5);
    const AnNativeBindingId binding = { { 0x87, 0xad, 0x4a, 0x6b, 0xd3, 0xd7, 0xd4, 0x92, 0xed, 0xbc, 0x1d, 0x32, 0xee, 0xf4, 0x4a, 0x88 } };
    const AnNativeHash contract = { { 0x48, 0xca, 0xbd, 0x8d, 0x2e, 0xc4, 0xd1, 0xc9, 0x27, 0x32, 0x4d, 0x56, 0x5a, 0x80, 0x3f, 0x31, 0x34, 0x65, 0x42, 0x54, 0xa3, 0xb0, 0xd5, 0xa8, 0x38, 0x91, 0x4c, 0xd9, 0x29, 0xe8, 0xf4, 0x90 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_bgcollisionmodule_sweepspherematerialfilter_ffxivclientstructs_ffxiv_common_component_bgcollision_raycasthit__system_numerics_vector3__system_numerics_vector3__system_single_system_int32_system_int32___system_boolean_da0cf19cb8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, float arg3, int32_t arg4, AnNativeAddress arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_f32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    arguments[5] = andromeda_ffxiv_pack_address(arg5);
    const AnNativeBindingId binding = { { 0xda, 0x0c, 0xf1, 0x9c, 0xb8, 0xe4, 0xcb, 0x90, 0x22, 0xa9, 0x23, 0x59, 0xf7, 0xa7, 0x75, 0x48 } };
    const AnNativeHash contract = { { 0xf1, 0x28, 0xed, 0x80, 0xe7, 0xfd, 0xe8, 0xdb, 0xea, 0xbf, 0xff, 0xc4, 0x64, 0xf1, 0x2c, 0x4d, 0xae, 0x31, 0x1f, 0x94, 0xf0, 0x93, 0xb6, 0x9b, 0x1b, 0x90, 0x17, 0x7c, 0x46, 0xa3, 0x5e, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_gathervertices_system_numerics_matrix4x4__system_numerics_vector3_2bbb8b775f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x2b, 0xbb, 0x8b, 0x77, 0x5f, 0x7c, 0xed, 0x58, 0xd4, 0x4c, 0xe4, 0xb0, 0x9b, 0x8e, 0xfb, 0x4b } };
    const AnNativeHash contract = { { 0x67, 0x54, 0xe3, 0xd2, 0x94, 0x16, 0x31, 0x8a, 0x0b, 0x8d, 0x08, 0x4d, 0x9a, 0x0a, 0x09, 0x9e, 0x8d, 0xef, 0xc3, 0xc9, 0x55, 0xf1, 0xbe, 0x5c, 0xea, 0x09, 0x8e, 0xa6, 0x0b, 0x19, 0xeb, 0x30 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getaabb_ffxivclientstructs_ffxiv_common_component_bgcollision_math_aabb_7bdd8da173(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x7b, 0xdd, 0x8d, 0xa1, 0x73, 0x70, 0x26, 0x19, 0x0b, 0x40, 0xf4, 0x38, 0xd0, 0xa2, 0x4b, 0x0e } };
    const AnNativeHash contract = { { 0xad, 0x46, 0x45, 0x47, 0xe0, 0x08, 0xf4, 0xd1, 0xef, 0x42, 0x82, 0x9b, 0x8c, 0x71, 0x53, 0x1e, 0x4a, 0x39, 0x38, 0xb0, 0x29, 0x96, 0xfb, 0x77, 0x9d, 0x92, 0x78, 0x55, 0x79, 0xaa, 0xb7, 0x80 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getboundsmax_system_numerics_vector3_2916dfa257(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x29, 0x16, 0xdf, 0xa2, 0x57, 0x47, 0x56, 0x7a, 0xf4, 0x66, 0x83, 0x1f, 0xe7, 0x44, 0xb5, 0xe5 } };
    const AnNativeHash contract = { { 0x4d, 0x37, 0xad, 0x8c, 0x2f, 0x7d, 0x71, 0x88, 0xbb, 0xb0, 0xb7, 0xe2, 0x8a, 0xa3, 0xf5, 0xc1, 0x4a, 0x4e, 0x68, 0xfe, 0x81, 0x87, 0x71, 0x97, 0xb2, 0x15, 0x95, 0x72, 0x2c, 0xa5, 0x80, 0xb4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getboundsmin_system_numerics_vector3_054cceb379(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x05, 0x4c, 0xce, 0xb3, 0x79, 0xa6, 0x21, 0xfb, 0x2e, 0x07, 0x15, 0x93, 0x0e, 0x2e, 0xb1, 0xb8 } };
    const AnNativeHash contract = { { 0x4a, 0xc1, 0x4e, 0x4e, 0xb4, 0xae, 0xa6, 0x00, 0x34, 0x6c, 0x27, 0xea, 0xe7, 0xba, 0x7c, 0x99, 0x02, 0x8e, 0x5e, 0xc6, 0xb8, 0x2e, 0x89, 0x66, 0x81, 0x98, 0xae, 0x00, 0xa6, 0x11, 0xe0, 0x32 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getnumprimitives_system_uint16_a12356001d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa1, 0x23, 0x56, 0x00, 0x1d, 0x8c, 0xa1, 0xe6, 0xd8, 0x5e, 0x6a, 0x79, 0x0b, 0x2a, 0xab, 0xbd } };
    const AnNativeHash contract = { { 0x98, 0x51, 0x41, 0x6c, 0x2b, 0x29, 0xe5, 0xa6, 0x6f, 0x7b, 0x52, 0x1d, 0xb8, 0x77, 0x68, 0x3c, 0xbd, 0x72, 0x83, 0x67, 0xbb, 0x27, 0x70, 0x8a, 0xf8, 0xae, 0x5d, 0x1a, 0xf7, 0x9c, 0x39, 0x44 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getnumvertices_system_uint32_e95810abd1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe9, 0x58, 0x10, 0xab, 0xd1, 0xad, 0x54, 0x91, 0x31, 0x0e, 0xf0, 0x36, 0x83, 0x36, 0xb7, 0x64 } };
    const AnNativeHash contract = { { 0x6c, 0xec, 0x84, 0xe0, 0x61, 0x88, 0x8f, 0xea, 0xe8, 0x9e, 0x06, 0x8c, 0x7e, 0x0f, 0x70, 0xa0, 0x54, 0xe1, 0x25, 0x42, 0x7b, 0xaa, 0xd9, 0x56, 0xbc, 0x2d, 0x57, 0xf4, 0x04, 0x6c, 0x25, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_getprimitives_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_primitive_e024378de4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe0, 0x24, 0x37, 0x8d, 0xe4, 0x2b, 0xe4, 0x17, 0xc7, 0xe7, 0xde, 0xdd, 0xa2, 0x79, 0x58, 0x42 } };
    const AnNativeHash contract = { { 0x59, 0xbd, 0xfb, 0x07, 0x6a, 0x0c, 0x27, 0x74, 0x1a, 0x59, 0xa2, 0x5b, 0x0b, 0x34, 0x9f, 0x87, 0x9b, 0x22, 0x78, 0x7f, 0xac, 0x31, 0x6a, 0x05, 0x1b, 0x59, 0x24, 0xf8, 0x00, 0x98, 0x2a, 0x90 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_mesh_intersect_system_numerics_matrix4x4__ffxivclientstructs_ffxiv_common_component_bgcollision_raycasthit__ffxivclientstructs_ffxiv_common_component_bgcollision_raycastparams___system_boolean_4cccd9e8eb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x4c, 0xcc, 0xd9, 0xe8, 0xeb, 0xb8, 0x3a, 0xf2, 0x3e, 0xd8, 0x0e, 0xb5, 0xb7, 0x37, 0xab, 0x77 } };
    const AnNativeHash contract = { { 0x58, 0xc6, 0x12, 0x24, 0x00, 0xdd, 0x7e, 0xc3, 0xec, 0x0a, 0x0c, 0x46, 0xd8, 0x88, 0x07, 0x53, 0xf9, 0x8b, 0xe7, 0xae, 0x26, 0x76, 0x0d, 0x32, 0x6c, 0xd5, 0x74, 0x37, 0xf1, 0xb7, 0x67, 0x73 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_object_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_bgcollision_object_28af7e1950(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x28, 0xaf, 0x7e, 0x19, 0x50, 0xca, 0x99, 0x9e, 0xa1, 0xf0, 0x0d, 0x72, 0xd1, 0x49, 0x71, 0xba } };
    const AnNativeHash contract = { { 0x72, 0x3b, 0xad, 0xf6, 0x40, 0x5a, 0x53, 0x64, 0x7f, 0x03, 0x50, 0x88, 0xae, 0xcd, 0x47, 0xbf, 0x3a, 0x03, 0xb9, 0x82, 0xfa, 0xc1, 0x7c, 0x48, 0xbe, 0x46, 0xfc, 0x3d, 0x0f, 0x5b, 0x08, 0xe7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_resource_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_bgcollision_resource_5f64c85938(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x5f, 0x64, 0xc8, 0x59, 0x38, 0xcd, 0x06, 0x79, 0xd3, 0xcc, 0x5b, 0x30, 0x6b, 0xcf, 0xc6, 0x58 } };
    const AnNativeHash contract = { { 0xa9, 0x2c, 0x7f, 0x95, 0x1e, 0xde, 0x7f, 0x23, 0x22, 0x26, 0x95, 0xf9, 0x2c, 0x1b, 0xba, 0x55, 0x5a, 0xf4, 0xfb, 0xfa, 0x63, 0x86, 0xf3, 0x12, 0x91, 0xf5, 0x3b, 0x8a, 0x5f, 0xff, 0xd7, 0xa1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_resource_getdata_system_byte_779f5477c5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x77, 0x9f, 0x54, 0x77, 0xc5, 0x0a, 0xac, 0x94, 0x07, 0x6f, 0x7f, 0xe8, 0x19, 0x4a, 0x94, 0x16 } };
    const AnNativeHash contract = { { 0xaf, 0x13, 0x40, 0x19, 0x63, 0xf1, 0xda, 0x1f, 0x8f, 0xa3, 0x16, 0xbf, 0x9c, 0x6f, 0x87, 0xa0, 0xcc, 0x40, 0x3c, 0xf6, 0xa7, 0xdb, 0x4f, 0xd8, 0x08, 0xba, 0x2e, 0x16, 0x2f, 0xd0, 0x49, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_resource_getsize_system_uint32_a3e6dbaa53(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa3, 0xe6, 0xdb, 0xaa, 0x53, 0xc4, 0x56, 0xbe, 0xbb, 0xa7, 0x57, 0xc9, 0x54, 0x99, 0x58, 0x7c } };
    const AnNativeHash contract = { { 0xc0, 0xa6, 0x82, 0xe4, 0xd4, 0x6a, 0xbd, 0xbc, 0xe1, 0xe5, 0x65, 0xae, 0xcd, 0xe1, 0xfb, 0x1d, 0xc9, 0xc6, 0x3a, 0x17, 0x8a, 0x8e, 0x84, 0xbc, 0x27, 0xd8, 0x04, 0xfa, 0x7d, 0x5b, 0x86, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_resource_loadfailed_system_boolean_0cb55a1007(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0c, 0xb5, 0x5a, 0x10, 0x07, 0xfe, 0xbc, 0x97, 0x2c, 0x77, 0xe6, 0xeb, 0x73, 0xa1, 0x9c, 0xc8 } };
    const AnNativeHash contract = { { 0x61, 0xfd, 0xba, 0x4f, 0xb6, 0xd8, 0xbf, 0x02, 0x97, 0x6c, 0xab, 0x42, 0x64, 0x88, 0x12, 0xcb, 0x49, 0x30, 0x72, 0x35, 0x4a, 0xb9, 0xbc, 0x5b, 0x2d, 0xfe, 0xcf, 0xc7, 0xd0, 0x93, 0x95, 0x40 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_resource_loadsucceeded_system_boolean_64bfef3619(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x64, 0xbf, 0xef, 0x36, 0x19, 0x2d, 0xfb, 0xcf, 0xea, 0x14, 0x8e, 0xfd, 0x3f, 0x80, 0xc3, 0xb2 } };
    const AnNativeHash contract = { { 0x30, 0xa0, 0xdb, 0x7f, 0x6c, 0x26, 0xee, 0x3d, 0x98, 0xaa, 0x7c, 0xc8, 0xb1, 0x50, 0xeb, 0xa9, 0x1c, 0xe5, 0x9b, 0xbc, 0x61, 0xdb, 0xd1, 0x3a, 0xce, 0xff, 0x81, 0xd5, 0x9c, 0xc3, 0x43, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenemanager_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_bgcollision_scenemanager_909fbf0ab3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x90, 0x9f, 0xbf, 0x0a, 0xb3, 0x5f, 0x06, 0xca, 0x7f, 0xb7, 0xf0, 0xad, 0x21, 0x72, 0x02, 0xd7 } };
    const AnNativeHash contract = { { 0xa1, 0x88, 0x89, 0xe1, 0x2d, 0x09, 0xb4, 0xc3, 0x92, 0x7d, 0x84, 0x14, 0xcc, 0x22, 0x1b, 0xad, 0xf2, 0x79, 0x81, 0xfc, 0xff, 0x13, 0x3e, 0xd0, 0xe5, 0x15, 0x8b, 0x74, 0x6b, 0x62, 0xe3, 0x7e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcolliderbox_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_colliderbox_277bd88c16(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x27, 0x7b, 0xd8, 0x8c, 0x16, 0x99, 0xae, 0x7b, 0x83, 0x79, 0xe6, 0x95, 0x8b, 0xf1, 0x77, 0x84 } };
    const AnNativeHash contract = { { 0x8d, 0xd4, 0xec, 0xa4, 0x4e, 0x60, 0x6d, 0xa0, 0x33, 0xde, 0x58, 0x87, 0x69, 0x97, 0x34, 0x40, 0xc2, 0xa7, 0x5f, 0xd6, 0x8b, 0x87, 0x6f, 0xa0, 0x65, 0x5e, 0x38, 0x9b, 0xa3, 0x2f, 0xeb, 0x55 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcollidercylinder_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_collidercylinder_09b28b62ac(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x09, 0xb2, 0x8b, 0x62, 0xac, 0xd2, 0x08, 0xac, 0x3f, 0x37, 0xd6, 0x08, 0xb2, 0xf1, 0xa7, 0xcc } };
    const AnNativeHash contract = { { 0x7f, 0x59, 0xbe, 0x2b, 0x8c, 0x4e, 0xa8, 0x02, 0x8c, 0xbd, 0xb4, 0xdf, 0x97, 0x24, 0x04, 0xa4, 0xab, 0x8a, 0x13, 0x42, 0x90, 0x52, 0x3c, 0x44, 0x08, 0xce, 0x98, 0x9e, 0x24, 0xed, 0xea, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcollidermesh_system_uint64_system_byte__system_boolean_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_collidermesh_cea4d491a8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeAddress arg3, AnNativeAddress arg4, AnNativeAddress arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    arguments[5] = andromeda_ffxiv_pack_address(arg5);
    const AnNativeBindingId binding = { { 0xce, 0xa4, 0xd4, 0x91, 0xa8, 0x90, 0xe3, 0xfa, 0xe8, 0x48, 0xf3, 0xe9, 0x3d, 0xba, 0x90, 0x38 } };
    const AnNativeHash contract = { { 0x59, 0xac, 0x03, 0xda, 0xa2, 0x9f, 0x15, 0x8f, 0xf5, 0xe9, 0x8f, 0x0d, 0xd1, 0xf8, 0x99, 0x3b, 0x76, 0xb7, 0xa0, 0x43, 0xc6, 0xca, 0xec, 0x5c, 0xb5, 0x47, 0xa4, 0xdd, 0x12, 0x4f, 0x0f, 0xa2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcollidermeshcylinder_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_collidermesh_0bb8fdc307(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x0b, 0xb8, 0xfd, 0xc3, 0x07, 0x77, 0x20, 0x0c, 0x0b, 0xd0, 0x40, 0x31, 0xbe, 0xa2, 0x8a, 0xc8 } };
    const AnNativeHash contract = { { 0x14, 0xd8, 0xd8, 0x1a, 0xdd, 0x53, 0xbb, 0x91, 0xff, 0xea, 0x04, 0x55, 0xfa, 0xa2, 0xec, 0x89, 0x46, 0xb8, 0xfe, 0x57, 0xe4, 0x38, 0x20, 0x90, 0x8b, 0xe0, 0x95, 0x25, 0x8d, 0x94, 0xc2, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcolliderplane_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_colliderplane_94c1a0bf20(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x94, 0xc1, 0xa0, 0xbf, 0x20, 0x3e, 0xcc, 0x47, 0x20, 0x83, 0x23, 0xb0, 0x02, 0xad, 0xa7, 0x2f } };
    const AnNativeHash contract = { { 0xb8, 0xfd, 0x59, 0x36, 0x32, 0x9f, 0x96, 0x83, 0xd0, 0x34, 0xdb, 0xbf, 0x13, 0x85, 0xab, 0xb8, 0x1b, 0x1a, 0xd3, 0xd5, 0x77, 0x74, 0xb3, 0xd2, 0x23, 0x0c, 0xe5, 0xf1, 0xd3, 0xc8, 0xa9, 0x60 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

