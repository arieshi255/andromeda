#ifndef ANDROMEDA_FFXIV_NATIVE_081_H
#define ANDROMEDA_FFXIV_NATIVE_081_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setupcomponentfromuldresourcehandle_system_byte__system_uint32_system_uint16__ffxivclientstructs_ffxiv_component_gui_atkuldasset__ffxivclientstructs_ffxiv_component_gui_atkuldpartslist__system_uint16_system_uint16_ffxivclientstructs_ffxiv_component_gui_atkresourcerenderermanager__system_boolean_system_boolean_52bd293637(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, uint16_t arg5, uint16_t arg6, AnNativeAddress arg7, uint8_t arg8, uint8_t arg9, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[10];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    arguments[5] = andromeda_ffxiv_pack_u16(arg5);
    arguments[6] = andromeda_ffxiv_pack_u16(arg6);
    arguments[7] = andromeda_ffxiv_pack_address(arg7);
    arguments[8] = andromeda_ffxiv_pack_u8(arg8);
    arguments[9] = andromeda_ffxiv_pack_u8(arg9);
    const AnNativeBindingId binding = { { 0x52, 0xbd, 0x29, 0x36, 0x37, 0xf1, 0xe7, 0xfb, 0xe0, 0x06, 0x82, 0x4d, 0xf9, 0x69, 0x16, 0x7e } };
    const AnNativeHash contract = { { 0x7b, 0x06, 0x54, 0x92, 0xd4, 0x0e, 0x54, 0xa8, 0x0b, 0x1e, 0xbc, 0x10, 0x6d, 0xb2, 0xbb, 0x20, 0x10, 0x07, 0x1e, 0x74, 0xc1, 0xe6, 0xea, 0x51, 0xc7, 0x81, 0x72, 0x76, 0xc7, 0xea, 0xf4, 0x18 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 10, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setupcomponenttimelinefromuldresourcehandle_system_byte__system_uint32_ffxivclientstructs_ffxiv_component_gui_atktimelinemanager__ffxivclientstructs_ffxiv_component_gui_atkresnode_eae8a9f794(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xea, 0xe8, 0xa9, 0xf7, 0x94, 0x16, 0xb8, 0x8d, 0x74, 0x02, 0x2d, 0xd2, 0xb7, 0x6c, 0xa0, 0xbb } };
    const AnNativeHash contract = { { 0xec, 0x7e, 0xe0, 0xf9, 0xef, 0x2d, 0xcb, 0xa4, 0xc9, 0xeb, 0x9f, 0x0a, 0x36, 0xbf, 0x90, 0xd4, 0x5d, 0x5f, 0xb8, 0x1c, 0xdb, 0xc8, 0xb4, 0x15, 0xab, 0x8e, 0x44, 0xdd, 0xff, 0xe1, 0xaf, 0x04 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setupfromuldresourcehandle_system_byte__system_byte_20a2e4cf0f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x20, 0xa2, 0xe4, 0xcf, 0x0f, 0x52, 0xca, 0xb9, 0xad, 0x3d, 0x35, 0x45, 0x63, 0xf9, 0x8d, 0x42 } };
    const AnNativeHash contract = { { 0x18, 0x0e, 0x9f, 0x38, 0xbc, 0x4a, 0x6e, 0xfa, 0x0f, 0x7e, 0xc6, 0x9b, 0x4a, 0x94, 0x0a, 0xd9, 0x56, 0x6c, 0xbb, 0xf1, 0x53, 0x01, 0x26, 0x0c, 0xe6, 0xe8, 0xd1, 0x82, 0xcd, 0x75, 0x8b, 0x26 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setuptext_ac4b4c3cd3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xac, 0x4b, 0x4c, 0x3c, 0xd3, 0x08, 0x59, 0xe8, 0xd7, 0x06, 0x21, 0xce, 0x3f, 0xcf, 0x87, 0xd7 } };
    const AnNativeHash contract = { { 0xc3, 0xfd, 0x6d, 0xf7, 0xbf, 0xd7, 0xfa, 0x58, 0xb2, 0x98, 0xba, 0x3c, 0x00, 0x01, 0xe0, 0x0b, 0x3e, 0x06, 0x9f, 0xa6, 0x00, 0xd9, 0xa3, 0x80, 0x7f, 0x31, 0x13, 0x2d, 0xe2, 0x67, 0x8e, 0x1d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setuptextrecursive_7dc7c17a40(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x7d, 0xc7, 0xc1, 0x7a, 0x40, 0x2d, 0x2a, 0x9d, 0x01, 0x5e, 0x1b, 0x35, 0xdf, 0x63, 0x5c, 0x16 } };
    const AnNativeHash contract = { { 0x3a, 0x69, 0xa8, 0xba, 0x50, 0x72, 0x58, 0x1a, 0x61, 0xb4, 0x5a, 0xbc, 0x2c, 0x2e, 0x6d, 0xbd, 0xf5, 0xbc, 0xbe, 0x8f, 0xb2, 0x9d, 0x7a, 0xa6, 0x5e, 0xe7, 0xbc, 0x66, 0x47, 0x55, 0x67, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setuptexture_ffxivclientstructs_ffxiv_client_system_memory_imemoryspace__ffxivclientstructs_ffxiv_component_gui_atkresnode__ffxivclientstructs_ffxiv_component_gui_atkuldpartslist___system_uint32_49e6cae5cd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, uint32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    const AnNativeBindingId binding = { { 0x49, 0xe6, 0xca, 0xe5, 0xcd, 0x9b, 0x2e, 0x4f, 0xd3, 0x37, 0xec, 0xe8, 0xb0, 0x5f, 0x36, 0xf8 } };
    const AnNativeHash contract = { { 0x1b, 0x2b, 0x8f, 0x73, 0xa8, 0x1d, 0x4f, 0x21, 0xc1, 0xe7, 0xaa, 0x85, 0x8c, 0xb5, 0x2e, 0x0e, 0x83, 0xfc, 0x24, 0x67, 0xc1, 0x71, 0xa8, 0xe0, 0x37, 0x33, 0x9a, 0x48, 0xa8, 0xe4, 0xfa, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_setuptimelinefromuldresourcehandle_ffxivclientstructs_ffxiv_client_system_memory_imemoryspace__system_byte__system_byte__system_uint16_ba6d0c5b89(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, uint16_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u16(arg3);
    const AnNativeBindingId binding = { { 0xba, 0x6d, 0x0c, 0x5b, 0x89, 0x94, 0x3f, 0x20, 0xcb, 0x83, 0xc2, 0xbf, 0xcd, 0x73, 0x9f, 0xb3 } };
    const AnNativeHash contract = { { 0xd1, 0xac, 0x12, 0xa7, 0x9b, 0xed, 0x85, 0x31, 0xb9, 0x63, 0x89, 0xa8, 0xf7, 0xe7, 0x5b, 0xb7, 0xe2, 0x86, 0x0b, 0xd2, 0xde, 0x89, 0x43, 0x71, 0x94, 0x15, 0xd4, 0x55, 0x18, 0xd9, 0xd2, 0xc1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkuldmanager_updatedrawnodelist_5a795c1b96(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5a, 0x79, 0x5c, 0x1b, 0x96, 0x10, 0x4f, 0x80, 0xb6, 0xa6, 0xa6, 0x7c, 0x99, 0x12, 0x5a, 0xd9 } };
    const AnNativeHash contract = { { 0x2f, 0xd9, 0x22, 0x76, 0x16, 0x04, 0xc1, 0x04, 0x0e, 0x00, 0xbd, 0x1a, 0x0f, 0x5b, 0x93, 0x18, 0x50, 0xd3, 0xc9, 0x79, 0x7f, 0x83, 0xc6, 0x8c, 0xcb, 0xb9, 0x54, 0xee, 0x19, 0xec, 0xc6, 0x0f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_checkwindowcollisionatcoords_system_int16_system_int16__system_boolean_a7241d8fed(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, int16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    const AnNativeBindingId binding = { { 0xa7, 0x24, 0x1d, 0x8f, 0xed, 0xce, 0x09, 0x4a, 0x4a, 0x13, 0x81, 0x80, 0x0a, 0x93, 0x59, 0xe9 } };
    const AnNativeHash contract = { { 0x36, 0xd8, 0xa4, 0x41, 0x75, 0x33, 0x74, 0x4e, 0x6f, 0x2e, 0x35, 0xd3, 0xc2, 0x18, 0x5a, 0x21, 0xe8, 0x4c, 0x67, 0x94, 0x29, 0x91, 0x08, 0x3a, 0x7e, 0xbf, 0x49, 0x79, 0x69, 0xea, 0x80, 0x67 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_clearoperationguide_system_int32__system_boolean_b28c33ed59(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xb2, 0x8c, 0x33, 0xed, 0x59, 0x9b, 0x13, 0xf3, 0x42, 0x7e, 0x19, 0x27, 0xf9, 0x51, 0x38, 0xd2 } };
    const AnNativeHash contract = { { 0x1f, 0x27, 0x88, 0x31, 0x73, 0x87, 0x3a, 0xce, 0xc6, 0x9d, 0xe5, 0xce, 0xe2, 0x66, 0x08, 0x71, 0x51, 0x2b, 0xa3, 0xf9, 0x28, 0x2a, 0x57, 0x85, 0xa6, 0xa1, 0x84, 0xb3, 0x5d, 0x62, 0x9e, 0x92 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_close_system_boolean__system_boolean_59c5b45945(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x59, 0xc5, 0xb4, 0x59, 0x45, 0x29, 0x93, 0x5e, 0x90, 0x89, 0xe8, 0x83, 0x7f, 0x15, 0x3c, 0xe1 } };
    const AnNativeHash contract = { { 0xb4, 0xea, 0x5a, 0x09, 0x30, 0xbc, 0x6c, 0x57, 0x6a, 0xe8, 0x0d, 0xa0, 0xee, 0x2e, 0xe7, 0xdc, 0x1d, 0xb8, 0xa0, 0x7e, 0x51, 0x09, 0x3d, 0xce, 0xf7, 0x27, 0x10, 0xc7, 0x83, 0xde, 0x14, 0x75 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_containsnode_ffxivclientstructs_ffxiv_component_gui_atkresnode___system_boolean_4570c70d95(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x45, 0x70, 0xc7, 0x0d, 0x95, 0x73, 0x70, 0x73, 0x34, 0x28, 0x14, 0x49, 0x00, 0x2b, 0x11, 0x22 } };
    const AnNativeHash contract = { { 0x22, 0x73, 0xf9, 0xe1, 0xc2, 0x99, 0xd6, 0x67, 0x89, 0x97, 0xe3, 0x4e, 0x14, 0xb0, 0x9d, 0xf2, 0xcc, 0x5f, 0x9d, 0xaa, 0x5f, 0x7c, 0x72, 0x5b, 0x0e, 0xb4, 0x67, 0xf6, 0xaf, 0xd9, 0x65, 0x63 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_ctor_ffxivclientstructs_ffxiv_component_gui_atkunitbase_0ed9c5c971(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0e, 0xd9, 0xc5, 0xc9, 0x71, 0xde, 0x0b, 0x0f, 0x6e, 0x4b, 0x26, 0x5e, 0x2b, 0x80, 0x41, 0xb1 } };
    const AnNativeHash contract = { { 0x8d, 0x76, 0xbd, 0xb8, 0xb3, 0x5a, 0xb7, 0x06, 0xac, 0x49, 0x83, 0x99, 0x37, 0xaf, 0x55, 0x70, 0xfc, 0x8e, 0x33, 0x68, 0x64, 0x66, 0x5e, 0x61, 0xa7, 0xfa, 0xea, 0x1c, 0x36, 0xcf, 0x5f, 0xf9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_destructor_d6f61f8757(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xd6, 0xf6, 0x1f, 0x87, 0x57, 0x13, 0xb5, 0x35, 0x9f, 0xf4, 0x0e, 0xe3, 0x38, 0xe2, 0x12, 0xcb } };
    const AnNativeHash contract = { { 0x7a, 0xac, 0xcf, 0x32, 0x88, 0xe7, 0xf1, 0x49, 0x46, 0xc4, 0xd7, 0x51, 0x5a, 0x93, 0x3d, 0x9e, 0x9a, 0x2f, 0x1a, 0xf9, 0xa8, 0x03, 0x7d, 0xc5, 0x08, 0x27, 0x84, 0x0b, 0xb4, 0x24, 0x60, 0x93 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_draw_f29b3bfa35(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf2, 0x9b, 0x3b, 0xfa, 0x35, 0x88, 0x8b, 0xa0, 0x38, 0x8a, 0xcd, 0xf9, 0x87, 0x91, 0x2f, 0xe5 } };
    const AnNativeHash contract = { { 0x3b, 0x57, 0x66, 0x67, 0x97, 0x43, 0x4f, 0x7c, 0x80, 0x2f, 0x55, 0x7a, 0x6a, 0xdd, 0x97, 0xaa, 0xf3, 0xea, 0x5a, 0x9d, 0xbb, 0x2a, 0x60, 0x4c, 0xb3, 0x3a, 0xeb, 0x3e, 0xfc, 0xc3, 0x95, 0x7a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_finalizer_007d01a8e9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x00, 0x7d, 0x01, 0xa8, 0xe9, 0xe5, 0x29, 0xc3, 0xf5, 0xf2, 0x4e, 0x73, 0x63, 0x7d, 0xea, 0xbf } };
    const AnNativeHash contract = { { 0x9e, 0xa6, 0xed, 0x9d, 0x92, 0x1f, 0xd2, 0x30, 0x14, 0x4f, 0x9e, 0xb1, 0x1b, 0x0e, 0x62, 0x36, 0x10, 0x4c, 0x25, 0x82, 0xae, 0x28, 0xf4, 0x02, 0x0a, 0x17, 0x16, 0x50, 0x47, 0xc6, 0xc1, 0x7d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_firecallback_system_uint32_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_boolean__system_boolean_3804b1774d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x38, 0x04, 0xb1, 0x77, 0x4d, 0x77, 0x2d, 0xdb, 0xf7, 0x50, 0x48, 0xae, 0x64, 0x9d, 0x65, 0x47 } };
    const AnNativeHash contract = { { 0x13, 0x65, 0x66, 0xdf, 0xa7, 0xe0, 0xc4, 0xa2, 0xdf, 0x44, 0x52, 0x3d, 0xc7, 0xc2, 0xce, 0xf3, 0xfb, 0xaa, 0x17, 0x7b, 0x92, 0x0c, 0xb4, 0x1c, 0x21, 0x93, 0xbb, 0x0d, 0xb0, 0x41, 0x4e, 0x79 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_firecallbackint_system_int32__system_boolean_f366ff23b2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xf3, 0x66, 0xff, 0x23, 0xb2, 0x3b, 0x0f, 0x70, 0xad, 0xea, 0xb3, 0xff, 0x04, 0xbc, 0x12, 0x46 } };
    const AnNativeHash contract = { { 0xc8, 0x79, 0x87, 0xfe, 0x26, 0x82, 0xc7, 0x6d, 0x66, 0x41, 0x81, 0xb1, 0x74, 0x7a, 0x95, 0x34, 0x32, 0x67, 0x2a, 0xac, 0xf1, 0x3a, 0x14, 0x01, 0x02, 0x61, 0xa3, 0x9b, 0xa9, 0x90, 0xd5, 0xf4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_firecallbackwithresult_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_ffxivclientstructs_ffxiv_component_gui_atkvalue___ffxivclientstructs_ffxiv_component_gui_atkvalue_25667c4a8c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x25, 0x66, 0x7c, 0x4a, 0x8c, 0x4a, 0x7e, 0xa4, 0xca, 0x62, 0xab, 0x1a, 0xda, 0x88, 0x35, 0x39 } };
    const AnNativeHash contract = { { 0x27, 0xc8, 0xd9, 0x52, 0x2b, 0xdb, 0x50, 0x14, 0x8e, 0x18, 0x19, 0xc8, 0xa0, 0x2d, 0x14, 0xb8, 0x2c, 0x4d, 0xe4, 0xb0, 0xe4, 0x7e, 0x11, 0xb8, 0x90, 0xb6, 0x3e, 0xf7, 0x95, 0x09, 0xaa, 0x82 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_fireclosecallback_cff959c8dd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xcf, 0xf9, 0x59, 0xc8, 0xdd, 0xe7, 0xba, 0x90, 0x57, 0xf3, 0x41, 0xac, 0x07, 0xba, 0x88, 0xb5 } };
    const AnNativeHash contract = { { 0x07, 0xfc, 0x73, 0xb6, 0x47, 0x15, 0x2d, 0xe3, 0x62, 0xce, 0x61, 0x82, 0x56, 0x1f, 0x3d, 0x65, 0x27, 0x2a, 0x88, 0x93, 0x5f, 0x8e, 0xaa, 0xc2, 0x54, 0x53, 0x03, 0xf1, 0x6c, 0x06, 0xca, 0x5d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_focus_a395fd1c7a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa3, 0x95, 0xfd, 0x1c, 0x7a, 0xbf, 0xe5, 0x6a, 0x29, 0x63, 0xfd, 0x18, 0x57, 0x5b, 0x45, 0x55 } };
    const AnNativeHash contract = { { 0xca, 0x47, 0x4e, 0xfa, 0xea, 0xa1, 0x2a, 0x29, 0x03, 0xe7, 0x8a, 0x92, 0xf6, 0x59, 0x28, 0x1a, 0x36, 0xeb, 0x90, 0x9c, 0x4c, 0x13, 0x50, 0x62, 0x05, 0xf5, 0xde, 0xcb, 0xfe, 0xfa, 0x4e, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getcomponentbuttonbyid_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton_d8821dce15(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xd8, 0x82, 0x1d, 0xce, 0x15, 0xbf, 0x8b, 0xb7, 0x31, 0x47, 0xe0, 0x7e, 0x15, 0x47, 0x2f, 0x8c } };
    const AnNativeHash contract = { { 0xa3, 0x14, 0x34, 0x21, 0xff, 0xaf, 0xb3, 0x8a, 0xde, 0x08, 0x2d, 0xe8, 0x23, 0xb0, 0x50, 0x25, 0x5b, 0x78, 0x57, 0xa9, 0xe5, 0x60, 0x9b, 0x84, 0xef, 0x00, 0x59, 0x72, 0x22, 0x32, 0x0f, 0x55 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getcomponentbynodeid_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase_a2fd53190a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xa2, 0xfd, 0x53, 0x19, 0x0a, 0xb4, 0xc2, 0x9e, 0x11, 0x2c, 0xe6, 0x2d, 0x76, 0xc6, 0x91, 0xe2 } };
    const AnNativeHash contract = { { 0x8f, 0xce, 0xe7, 0xda, 0x9f, 0x7a, 0xd8, 0x97, 0x57, 0xb0, 0xaf, 0xce, 0xde, 0x59, 0x36, 0x1d, 0x95, 0x73, 0x70, 0x95, 0x5b, 0x0b, 0xbe, 0xd4, 0x55, 0xcb, 0x36, 0x25, 0x00, 0x9a, 0xf2, 0x64 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getcomponentlistbyid_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_08c15f5bad(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x08, 0xc1, 0x5f, 0x5b, 0xad, 0x30, 0xe0, 0x0e, 0x20, 0x45, 0x68, 0x95, 0x81, 0x94, 0x1b, 0xa6 } };
    const AnNativeHash contract = { { 0xa7, 0xfe, 0x6c, 0x07, 0x38, 0x57, 0x2c, 0xb3, 0x29, 0x00, 0x2f, 0x71, 0x98, 0x45, 0x2e, 0x96, 0x84, 0x20, 0x27, 0x14, 0x3a, 0x32, 0xf1, 0x12, 0x78, 0xd8, 0x1a, 0xa1, 0x7f, 0x2f, 0x38, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getglobaluiscale_system_single_c079044cbc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xc0, 0x79, 0x04, 0x4c, 0xbc, 0x08, 0xcd, 0x55, 0x18, 0x22, 0xc4, 0xc6, 0x14, 0x13, 0x55, 0xf2 } };
    const AnNativeHash contract = { { 0xb1, 0xdc, 0x39, 0x79, 0x3e, 0x06, 0xba, 0x2b, 0x09, 0x80, 0x7f, 0xca, 0x78, 0xed, 0xfc, 0x63, 0xb3, 0x8a, 0x41, 0x93, 0xce, 0x42, 0x05, 0x03, 0x4c, 0x0b, 0xc6, 0x9e, 0xb6, 0x57, 0x79, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getimagenodebyid_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkimagenode_ca17546630(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xca, 0x17, 0x54, 0x66, 0x30, 0xce, 0x90, 0x4f, 0x4a, 0xbd, 0x73, 0x2b, 0x5d, 0xb7, 0x0f, 0xaf } };
    const AnNativeHash contract = { { 0xc0, 0x5c, 0x81, 0x6d, 0x3c, 0x39, 0xd3, 0x49, 0x25, 0x26, 0xe6, 0x11, 0x02, 0x23, 0x70, 0xc7, 0x7e, 0xfe, 0xbd, 0x13, 0x7b, 0x0e, 0x8c, 0x51, 0xf2, 0x99, 0x9c, 0x2f, 0x04, 0x86, 0x36, 0x8c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getnodebyid_system_uint32__ffxivclientstructs_ffxiv_component_gui_atkresnode_ba11987627(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xba, 0x11, 0x98, 0x76, 0x27, 0x85, 0xee, 0x59, 0x47, 0x5c, 0x04, 0x0c, 0xa9, 0xb0, 0x75, 0x65 } };
    const AnNativeHash contract = { { 0x38, 0xb4, 0x52, 0x36, 0x80, 0x0d, 0xd7, 0xb3, 0xc3, 0x43, 0x36, 0xd3, 0xda, 0x88, 0x84, 0x2c, 0x9e, 0x26, 0x27, 0x85, 0xfe, 0xee, 0x13, 0xa4, 0xcf, 0x7f, 0xd5, 0x61, 0xfd, 0x4b, 0x4e, 0xaa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getposition_system_int16__system_int16_7717da1a06(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x77, 0x17, 0xda, 0x1a, 0x06, 0xa3, 0xff, 0x01, 0x42, 0x2e, 0xd1, 0x43, 0x01, 0x5d, 0x1f, 0x16 } };
    const AnNativeHash contract = { { 0x93, 0xc4, 0x06, 0x52, 0x2c, 0xbf, 0xf0, 0x49, 0xa5, 0x5d, 0x28, 0x10, 0x68, 0x55, 0x92, 0xd7, 0x66, 0xc2, 0x0a, 0xd7, 0xf3, 0x86, 0x77, 0x95, 0xd3, 0xef, 0x76, 0xd9, 0x8a, 0x16, 0x03, 0x93 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getrootbounds_ffxivclientstructs_ffxiv_common_math_bounds_fc3340cbef(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xfc, 0x33, 0x40, 0xcb, 0xef, 0x9b, 0xac, 0x82, 0x72, 0xa8, 0x1b, 0x0d, 0x94, 0x6c, 0xd8, 0x31 } };
    const AnNativeHash contract = { { 0x6a, 0xed, 0x96, 0xa8, 0x52, 0xe3, 0x41, 0x4b, 0x03, 0x54, 0x62, 0x27, 0xeb, 0xc8, 0x14, 0x52, 0xa5, 0xde, 0xbc, 0x21, 0xa1, 0x7c, 0x5b, 0x2e, 0x30, 0x41, 0x68, 0x1d, 0xcb, 0xf1, 0xde, 0x10 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getrootnode_ffxivclientstructs_ffxiv_component_gui_atkresnode_6626206f47(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x66, 0x26, 0x20, 0x6f, 0x47, 0xaf, 0x34, 0x84, 0x95, 0x96, 0x12, 0xf7, 0x39, 0x13, 0x0f, 0x82 } };
    const AnNativeHash contract = { { 0xdc, 0x9b, 0x4f, 0x93, 0xfc, 0x72, 0xf1, 0x30, 0x25, 0x11, 0x5a, 0x34, 0x37, 0x98, 0x79, 0xac, 0x84, 0xca, 0x9b, 0x8d, 0xe4, 0x37, 0x4b, 0xf7, 0x9b, 0xd5, 0x1d, 0x8c, 0x99, 0x24, 0xbf, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getscaledheight_system_boolean__system_single_17f384a836(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x17, 0xf3, 0x84, 0xa8, 0x36, 0x03, 0xa1, 0xd1, 0xe8, 0xb5, 0x15, 0xad, 0x58, 0x3f, 0xad, 0xd5 } };
    const AnNativeHash contract = { { 0x55, 0x39, 0x4c, 0xd0, 0x48, 0xab, 0xa5, 0xda, 0xc6, 0x4a, 0xb0, 0x6d, 0x4a, 0x9c, 0x7d, 0x7c, 0xdb, 0xeb, 0xbc, 0xf9, 0x3e, 0x17, 0x2e, 0x9b, 0xb1, 0x4c, 0x1c, 0x30, 0xbb, 0x0d, 0x45, 0x93 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_getscaledwidth_system_boolean__system_single_ab0cf87f8a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xab, 0x0c, 0xf8, 0x7f, 0x8a, 0xac, 0x17, 0xbd, 0x87, 0xdc, 0xd5, 0xf6, 0x17, 0x69, 0x7f, 0x09 } };
    const AnNativeHash contract = { { 0x62, 0x38, 0xaa, 0xda, 0xda, 0x1f, 0x48, 0x35, 0x2a, 0x8e, 0xbf, 0x81, 0xa5, 0xcb, 0x3a, 0xc9, 0xc1, 0xf9, 0x50, 0x1f, 0x78, 0xed, 0x47, 0x16, 0xec, 0x6d, 0x8d, 0x68, 0x57, 0x4e, 0xe0, 0x3e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

