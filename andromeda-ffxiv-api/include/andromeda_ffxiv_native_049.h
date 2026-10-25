#ifndef ANDROMEDA_FFXIV_NATIVE_049_H
#define ANDROMEDA_FFXIV_NATIVE_049_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmkdinfo_openmapfordynamicevent_system_uint32_e4b48a9fc6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xe4, 0xb4, 0x8a, 0x9f, 0xc6, 0x76, 0x7d, 0x0b, 0xa3, 0x20, 0x09, 0xed, 0xe6, 0x24, 0x7f, 0x66 } };
    const AnNativeHash contract = { { 0x95, 0x88, 0x6b, 0xa9, 0x56, 0x5b, 0x1f, 0xe0, 0xfc, 0x30, 0x24, 0x4d, 0x52, 0x6d, 0x8b, 0x2c, 0x68, 0xea, 0xfb, 0x70, 0x92, 0xd4, 0x10, 0x62, 0x25, 0xaa, 0xad, 0xe9, 0xe4, 0x86, 0xbe, 0x37 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmkdinfo_syncknowledgelevel_system_byte_0b187b8dc7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x0b, 0x18, 0x7b, 0x8d, 0xc7, 0x69, 0xa4, 0x2b, 0xb7, 0xc8, 0x04, 0x51, 0xa1, 0x3e, 0x8e, 0xb8 } };
    const AnNativeHash contract = { { 0x28, 0xa5, 0x6f, 0xa2, 0xcd, 0x24, 0xcb, 0x71, 0x63, 0xa4, 0xbb, 0x5a, 0x53, 0xbd, 0xcd, 0x7d, 0x87, 0x01, 0xa9, 0x33, 0xb7, 0x21, 0x99, 0x57, 0xf2, 0x62, 0x84, 0xef, 0x01, 0xc0, 0x02, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmkdsupportjob_getjobsettings_system_byte_system_byte__system_byte___system_boolean_b20ac80f0c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xb2, 0x0a, 0xc8, 0x0f, 0x0c, 0xba, 0x14, 0xdd, 0x0c, 0xeb, 0x8a, 0xbb, 0xed, 0xc6, 0xda, 0x88 } };
    const AnNativeHash contract = { { 0x3d, 0x27, 0xda, 0x82, 0xf5, 0x01, 0x8f, 0x32, 0x36, 0x74, 0xab, 0x7b, 0x0f, 0x77, 0x96, 0xef, 0x04, 0x87, 0x41, 0x78, 0xbc, 0x6d, 0x4d, 0x5d, 0xaa, 0x18, 0x4c, 0xb7, 0xc8, 0xb8, 0x06, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmkdsupportjob_updatejobsettings_system_byte_system_byte_system_byte_7ae8fd0ef7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x7a, 0xe8, 0xfd, 0x0e, 0xf7, 0x2f, 0x3f, 0xc9, 0xe8, 0x27, 0xdf, 0x16, 0x14, 0x25, 0x9f, 0x26 } };
    const AnNativeHash contract = { { 0x74, 0x67, 0x07, 0x2d, 0x1c, 0x01, 0x58, 0xb9, 0x87, 0x99, 0x25, 0xdb, 0xe5, 0xf5, 0xf6, 0x3f, 0x56, 0x74, 0x27, 0x4b, 0xa1, 0x87, 0x73, 0x73, 0x69, 0xde, 0xb2, 0x6c, 0x80, 0x04, 0x78, 0xc6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmkdsupportjoblist_changesupportjob_system_byte_64b6ed5541(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x64, 0xb6, 0xed, 0x55, 0x41, 0x10, 0x99, 0x67, 0x8c, 0xae, 0x5b, 0x40, 0x04, 0x80, 0x9b, 0x03 } };
    const AnNativeHash contract = { { 0xbe, 0x05, 0x3a, 0xd0, 0x9a, 0xef, 0x59, 0xc2, 0xb5, 0x97, 0xe2, 0xee, 0xa2, 0x4a, 0x1b, 0xbb, 0xf0, 0xf3, 0xe4, 0x96, 0x87, 0xf8, 0x8b, 0xc1, 0xfd, 0x38, 0x46, 0xdc, 0x4f, 0x06, 0xe7, 0x2c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmacro_openmacro_system_uint32_system_uint32_a802ffc9ab(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xa8, 0x02, 0xff, 0xc9, 0xab, 0xb3, 0x28, 0x70, 0xde, 0x5d, 0xc8, 0x77, 0x65, 0x78, 0x3c, 0x1f } };
    const AnNativeHash contract = { { 0xbc, 0xc7, 0xb4, 0xf9, 0x50, 0xe3, 0x99, 0x3a, 0x22, 0xfe, 0x35, 0x35, 0xa4, 0x3a, 0xfd, 0x4e, 0x5e, 0x4a, 0x33, 0xc7, 0x66, 0xcc, 0x27, 0x3f, 0x3f, 0xc1, 0xb6, 0x01, 0xff, 0x79, 0xfd, 0x5b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmcguffin_canopenmcguffin_system_uint32__system_boolean_0ae36f54f4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x0a, 0xe3, 0x6f, 0x54, 0xf4, 0x31, 0xab, 0x01, 0xda, 0x3a, 0x47, 0x29, 0xf8, 0x5a, 0x0b, 0x4f } };
    const AnNativeHash contract = { { 0xbc, 0xbe, 0x5a, 0x5a, 0xa2, 0xc9, 0x59, 0x9d, 0xd6, 0xdd, 0xed, 0x07, 0x2d, 0x9f, 0x8a, 0x35, 0x3d, 0xf9, 0x5f, 0xd3, 0x85, 0x7f, 0x89, 0x6c, 0x9b, 0x1a, 0x48, 0xce, 0x37, 0xb9, 0xb4, 0x0e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmcguffin_openmcguffin_system_uint32__system_boolean_05f2c0a846(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x05, 0xf2, 0xc0, 0xa8, 0x46, 0x2c, 0xb1, 0xcc, 0x8a, 0x03, 0xaf, 0x93, 0xf7, 0x4e, 0x1b, 0xbb } };
    const AnNativeHash contract = { { 0x54, 0x65, 0xcf, 0x4d, 0x9e, 0xe2, 0x21, 0x62, 0x88, 0xa4, 0xa4, 0x37, 0x11, 0x23, 0xf2, 0x41, 0x21, 0x31, 0xc4, 0x3b, 0x94, 0x9d, 0x27, 0x72, 0x25, 0x38, 0x51, 0xd5, 0xe5, 0x9c, 0xbc, 0x8f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplate_clearitemdata_system_uint32_d45476dc0c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xd4, 0x54, 0x76, 0xdc, 0x0c, 0x24, 0xdf, 0x6b, 0x76, 0xd4, 0xc4, 0x22, 0xfc, 0x8e, 0x6b, 0x91 } };
    const AnNativeHash contract = { { 0x40, 0x2e, 0x43, 0x80, 0x3b, 0x86, 0x00, 0x81, 0x6c, 0x11, 0xe0, 0xcf, 0x09, 0x5f, 0x83, 0x58, 0xe1, 0x50, 0xb0, 0x00, 0xaf, 0xfe, 0xf3, 0x5f, 0x83, 0xaf, 0x4a, 0x0f, 0x33, 0xb1, 0x2d, 0x44 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplate_openforgearset_system_int32_system_int32_system_uint16_5ce941fefa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, uint16_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    const AnNativeBindingId binding = { { 0x5c, 0xe9, 0x41, 0xfe, 0xfa, 0xba, 0x93, 0x9d, 0x10, 0x0d, 0x7c, 0x9e, 0x4f, 0xc2, 0x3a, 0x5f } };
    const AnNativeHash contract = { { 0x89, 0x5f, 0x12, 0xb3, 0x79, 0x23, 0x6a, 0x8a, 0xf5, 0x3f, 0xf7, 0x3b, 0x60, 0x86, 0x68, 0x8e, 0x2b, 0xf0, 0xe0, 0xad, 0x7e, 0x25, 0xbf, 0x06, 0xf5, 0x83, 0x64, 0xef, 0x86, 0x7b, 0x6d, 0x20 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplate_setitemstain_system_uint32_system_byte_ffxivclientstructs_ffxiv_client_game_inventoryitem__system_uint32_system_int32_42abfca949(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, AnNativeAddress arg2, uint32_t arg3, int32_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    const AnNativeBindingId binding = { { 0x42, 0xab, 0xfc, 0xa9, 0x49, 0x2c, 0xfe, 0xf3, 0xfe, 0x44, 0x8d, 0x5f, 0xc9, 0x5a, 0xa7, 0x31 } };
    const AnNativeHash contract = { { 0x7b, 0x43, 0x5f, 0xc5, 0x3a, 0x39, 0x6a, 0xfd, 0xc1, 0x69, 0xb2, 0xcf, 0x0c, 0x95, 0x5f, 0x6c, 0x83, 0xf5, 0x62, 0x16, 0x36, 0xb0, 0x7f, 0x1e, 0x66, 0xc1, 0x1c, 0xfa, 0x0a, 0xab, 0x04, 0x6b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismmirageplate_setselecteditemstains_ffxivclientstructs_ffxiv_client_game_inventoryitem__system_byte_system_uint32_ffxivclientstructs_ffxiv_client_game_inventoryitem__system_byte_system_uint32_5ad8c8f351(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, uint32_t arg2, AnNativeAddress arg3, uint8_t arg4, uint32_t arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    arguments[5] = andromeda_ffxiv_pack_u32(arg5);
    const AnNativeBindingId binding = { { 0x5a, 0xd8, 0xc8, 0xf3, 0x51, 0xd4, 0xac, 0xa6, 0xb0, 0x47, 0xfe, 0x53, 0xf6, 0xae, 0x43, 0xd3 } };
    const AnNativeHash contract = { { 0xef, 0x19, 0x9c, 0x4d, 0xd5, 0xbd, 0x90, 0xee, 0x1c, 0x0e, 0x90, 0x3a, 0xf9, 0x94, 0xfb, 0x72, 0xdb, 0xe8, 0x7b, 0x29, 0xd7, 0x2d, 0xd4, 0xd0, 0xb9, 0xe1, 0x99, 0x68, 0x10, 0x33, 0xb2, 0xdf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismprismbox_populatecrystallizeandfirerefresh_system_boolean_3f363c3483(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x3f, 0x36, 0x3c, 0x34, 0x83, 0xba, 0x7f, 0x5b, 0x68, 0xc1, 0xac, 0x83, 0x09, 0x3a, 0xac, 0xd4 } };
    const AnNativeHash contract = { { 0xf8, 0x2a, 0x89, 0x32, 0x3b, 0xe9, 0xff, 0xf3, 0xe6, 0xb1, 0x94, 0x65, 0x14, 0xa2, 0x08, 0xc8, 0x93, 0xeb, 0xf5, 0x2a, 0x2a, 0xb7, 0x68, 0x64, 0x3b, 0xba, 0x10, 0x86, 0xa0, 0x21, 0xf1, 0xe7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismprismbox_updateitems_system_boolean_system_boolean_d41d46ffaf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xd4, 0x1d, 0x46, 0xff, 0xaf, 0x52, 0xa0, 0xd0, 0x45, 0x7a, 0x0f, 0x00, 0x28, 0xdc, 0x82, 0x0d } };
    const AnNativeHash contract = { { 0x4e, 0xb6, 0xbd, 0xc0, 0x70, 0x85, 0x16, 0xce, 0xf1, 0x12, 0xba, 0x1e, 0xeb, 0x3c, 0xe3, 0x25, 0xd7, 0xab, 0xc7, 0x84, 0x2d, 0x65, 0x16, 0x2f, 0x60, 0xfe, 0xc0, 0xab, 0xb0, 0xcf, 0xc1, 0x55 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismprismsetconvert_validateitems_62528ec892(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x62, 0x52, 0x8e, 0xc8, 0x92, 0x24, 0x58, 0x5a, 0x4b, 0x5f, 0x86, 0x99, 0x0b, 0xd1, 0xca, 0x05 } };
    const AnNativeHash contract = { { 0x45, 0x8e, 0x31, 0xfd, 0xc0, 0xa5, 0xf3, 0xf7, 0x62, 0x5d, 0x4b, 0xd7, 0x8a, 0xb6, 0x76, 0x04, 0xbe, 0x0b, 0x9f, 0x69, 0x7f, 0x1e, 0x4a, 0x22, 0x8c, 0x7a, 0x0a, 0xa1, 0x9d, 0x05, 0xb1, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmodule_ctor_ffxivclientstructs_ffxiv_client_ui_uimodule___ffxivclientstructs_ffxiv_client_ui_agent_agentmodule_88bd0c8b2d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x88, 0xbd, 0x0c, 0x8b, 0x2d, 0xd7, 0xc9, 0xa3, 0xab, 0x53, 0x7e, 0xc8, 0x76, 0x84, 0x51, 0xf9 } };
    const AnNativeHash contract = { { 0x51, 0xda, 0xbe, 0xfe, 0xf3, 0x2d, 0xbe, 0x98, 0xe2, 0x8d, 0x61, 0x0b, 0xb2, 0x27, 0x97, 0xcf, 0xfb, 0x99, 0xb9, 0xd0, 0x9d, 0x52, 0x0f, 0x6e, 0x97, 0x19, 0x78, 0x1c, 0xe5, 0x3e, 0x52, 0xdc } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmonsternote_openwithdata_system_byte_system_byte_system_byte_system_byte_59db0bf2d5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, uint8_t arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0x59, 0xdb, 0x0b, 0xf2, 0xd5, 0x2f, 0x7b, 0x47, 0x54, 0x43, 0xfc, 0xb1, 0xa7, 0x4b, 0x01, 0x9b } };
    const AnNativeHash contract = { { 0xed, 0x52, 0x93, 0x9d, 0xe5, 0x08, 0x96, 0x83, 0x39, 0xb1, 0x01, 0xa0, 0x87, 0xa8, 0x14, 0xd6, 0xc0, 0x79, 0x7a, 0xa9, 0xf6, 0x5d, 0x08, 0xb4, 0x75, 0xb3, 0xee, 0xf2, 0x9f, 0xcf, 0x24, 0x15 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmutelist_ismuted_system_uint64__system_boolean_5899ce95ed(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    const AnNativeBindingId binding = { { 0x58, 0x99, 0xce, 0x95, 0xed, 0x75, 0x17, 0xe8, 0xea, 0xc9, 0x82, 0x86, 0xff, 0x7b, 0x1a, 0xf1 } };
    const AnNativeHash contract = { { 0xca, 0xbd, 0x56, 0x2f, 0xc4, 0x6f, 0x7a, 0xaa, 0x61, 0x56, 0x52, 0x47, 0x2f, 0xdd, 0x45, 0x1a, 0xdc, 0x0b, 0x10, 0x60, 0x5e, 0xf7, 0xba, 0xc6, 0x78, 0xa9, 0xa6, 0xdb, 0x73, 0x95, 0x11, 0xee } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentmutelist_remove_system_uint64_system_boolean__system_boolean_c08f3b3270(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xc0, 0x8f, 0x3b, 0x32, 0x70, 0xc2, 0x74, 0x6f, 0x6d, 0xd4, 0x8d, 0x2f, 0x88, 0xa5, 0x4c, 0x64 } };
    const AnNativeHash contract = { { 0xb5, 0x77, 0xe5, 0xb0, 0x46, 0xca, 0xe2, 0xf6, 0x2d, 0xb0, 0x11, 0xe4, 0x87, 0x2a, 0x19, 0x3f, 0x9d, 0x0d, 0x58, 0xa3, 0x74, 0x3e, 0xdc, 0x34, 0xcf, 0x5e, 0x61, 0x7e, 0xc2, 0x5d, 0xe4, 0x63 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentnpctrade_selectturninslot_system_uint16_system_uint32_system_uint32_ac913848f7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xac, 0x91, 0x38, 0x48, 0xf7, 0x98, 0xac, 0xf0, 0x13, 0xcc, 0x26, 0x5d, 0x50, 0x5a, 0xf9, 0x80 } };
    const AnNativeHash contract = { { 0xa9, 0xcd, 0xf7, 0xbf, 0xc8, 0x9c, 0x43, 0x64, 0x42, 0x9b, 0x2c, 0xe8, 0xd9, 0xfd, 0x45, 0xdf, 0x17, 0x7c, 0x9a, 0x68, 0xa9, 0x7a, 0x8f, 0x42, 0x54, 0xde, 0x9c, 0x95, 0xae, 0x04, 0x6f, 0x99 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentpointmenu_createcontext_system_int32_system_int32_db39830247(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0xdb, 0x39, 0x83, 0x02, 0x47, 0x29, 0x46, 0x7c, 0xd7, 0xcd, 0x36, 0x71, 0x9d, 0xfb, 0xc4, 0xed } };
    const AnNativeHash contract = { { 0x32, 0xa7, 0xdf, 0xa6, 0xb3, 0x83, 0x58, 0x69, 0x1e, 0x3e, 0x5b, 0x4f, 0xaa, 0xeb, 0x67, 0x42, 0xf7, 0x1e, 0x62, 0x56, 0x73, 0x59, 0x81, 0x61, 0xae, 0x3c, 0xe5, 0x86, 0xdd, 0x0f, 0x66, 0x53 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentpointmenu_sendentrytoaddon_system_uint32_99a067ebe4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x99, 0xa0, 0x67, 0xeb, 0xe4, 0xdc, 0x04, 0x84, 0x06, 0xaa, 0x51, 0xcd, 0xc8, 0x8a, 0x57, 0x06 } };
    const AnNativeHash contract = { { 0x2a, 0x11, 0xb9, 0x9c, 0x8c, 0xf8, 0x4a, 0xa3, 0xa0, 0x83, 0x0f, 0xc0, 0x85, 0xf5, 0x27, 0x67, 0x23, 0x1c, 0x1c, 0x44, 0x2a, 0x88, 0x03, 0x02, 0x87, 0xc7, 0x4d, 0x9c, 0xb7, 0x92, 0xcc, 0x31 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentpurify_reduceitem_ffxivclientstructs_ffxiv_client_game_inventoryitem_b3f5f569f9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xb3, 0xf5, 0xf5, 0x69, 0xf9, 0x6a, 0xa3, 0x24, 0x9a, 0xf4, 0x7a, 0xdf, 0x07, 0x13, 0x6e, 0x53 } };
    const AnNativeHash contract = { { 0x36, 0xbd, 0x4a, 0x1a, 0xaa, 0x7f, 0xac, 0xd9, 0x58, 0x6b, 0x8f, 0xa9, 0xe7, 0x7e, 0x35, 0x4b, 0xec, 0x09, 0x9f, 0x00, 0xe3, 0x45, 0xa8, 0x3d, 0xaf, 0x36, 0x2b, 0xcc, 0x3c, 0xeb, 0x4f, 0xd9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentpvpspectator_updateaddonvisibility_74c4a82db0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x74, 0xc4, 0xa8, 0x2d, 0xb0, 0x28, 0x87, 0x29, 0xd6, 0x1f, 0xd6, 0x8b, 0x82, 0x3a, 0x0d, 0x25 } };
    const AnNativeHash contract = { { 0x60, 0x94, 0xa7, 0xf7, 0xb7, 0xd1, 0x0e, 0xe7, 0x36, 0xe7, 0x07, 0xd6, 0x75, 0xe1, 0x72, 0xbe, 0x33, 0x2d, 0xa4, 0xba, 0x47, 0x07, 0x05, 0xb0, 0x12, 0x95, 0x7f, 0x3b, 0xf4, 0x5d, 0xca, 0x32 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentquestjournal_openforquest_system_uint32_system_uint32_system_uint16_system_boolean_881bb4e412(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, uint16_t arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0x88, 0x1b, 0xb4, 0xe4, 0x12, 0xf6, 0xb2, 0xae, 0x82, 0x1e, 0xac, 0x46, 0x9f, 0x29, 0x0f, 0xbf } };
    const AnNativeHash contract = { { 0xde, 0x72, 0x70, 0x29, 0xec, 0x32, 0x37, 0x07, 0xcd, 0x1f, 0x10, 0x05, 0x1f, 0x91, 0x7e, 0xee, 0x3e, 0x05, 0xf5, 0x4a, 0x48, 0x22, 0xbc, 0xc8, 0x36, 0x74, 0xbc, 0x91, 0xde, 0x82, 0x7f, 0x82 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentquestjournal_showonmap_system_int32_cdfdddb2a7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xcd, 0xfd, 0xdd, 0xb2, 0xa7, 0x26, 0xb5, 0x84, 0xec, 0xc3, 0xef, 0x34, 0x43, 0x88, 0xc0, 0xea } };
    const AnNativeHash contract = { { 0xa2, 0x31, 0xd3, 0x43, 0xdc, 0x90, 0x11, 0x78, 0xf1, 0x7d, 0x2d, 0xa7, 0x6c, 0xba, 0xe0, 0x78, 0x2c, 0x2d, 0x0b, 0x85, 0xf4, 0x37, 0x96, 0x16, 0xc9, 0xf9, 0x78, 0x62, 0x20, 0x69, 0xa5, 0xb7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentquickpanel_openpanel_system_uint32_system_boolean_system_boolean_4d73f30ad5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x4d, 0x73, 0xf3, 0x0a, 0xd5, 0x1c, 0xee, 0xd5, 0x7f, 0x4d, 0xe8, 0xd9, 0x04, 0x25, 0x02, 0x6c } };
    const AnNativeHash contract = { { 0xb7, 0x27, 0x4e, 0xc9, 0x6d, 0xf8, 0xf6, 0xd8, 0xf3, 0xff, 0x6a, 0xa9, 0x2c, 0xf7, 0xcd, 0x26, 0x9b, 0x0a, 0xd3, 0x4b, 0x86, 0x15, 0x44, 0x73, 0x47, 0x68, 0x93, 0xd4, 0xa7, 0x33, 0xda, 0xd6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentreadycheck_endreadycheck_b8c55cf589(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xb8, 0xc5, 0x5c, 0xf5, 0x89, 0x3e, 0xcd, 0xad, 0x5c, 0x8d, 0xd0, 0x8b, 0x92, 0xbe, 0x16, 0xa6 } };
    const AnNativeHash contract = { { 0xd2, 0x25, 0x5a, 0x17, 0x50, 0x77, 0x8f, 0x68, 0xe0, 0x71, 0xcb, 0xf6, 0xa5, 0x28, 0xfe, 0x48, 0xd8, 0xfa, 0xec, 0x0f, 0xa8, 0xee, 0x40, 0x99, 0xcb, 0x4f, 0xbe, 0xa5, 0x57, 0x20, 0xde, 0x5e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentreadycheck_initiatereadycheck_41214604c8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x41, 0x21, 0x46, 0x04, 0xc8, 0x73, 0x8f, 0xfe, 0x0e, 0xf8, 0x1f, 0xee, 0x61, 0x8f, 0x71, 0xe5 } };
    const AnNativeHash contract = { { 0xb7, 0xee, 0x33, 0xd5, 0x35, 0x65, 0xf6, 0x95, 0x09, 0xba, 0xcd, 0xf5, 0xcb, 0x76, 0x34, 0x0c, 0xc7, 0x06, 0x79, 0xba, 0xce, 0x31, 0xc7, 0x4b, 0xeb, 0xc1, 0x27, 0xe1, 0xe4, 0x0d, 0x82, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentrecipeitemcontext_additemcontextmenuentries_system_uint32_system_byte_system_byte__system_byte_system_byte_44da0091a5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, AnNativeAddress arg2, uint8_t arg3, uint8_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    const AnNativeBindingId binding = { { 0x44, 0xda, 0x00, 0x91, 0xa5, 0xea, 0xf1, 0xca, 0x01, 0x2c, 0x1e, 0x98, 0x2a, 0x94, 0xa6, 0x74 } };
    const AnNativeHash contract = { { 0xc4, 0x2b, 0x0a, 0x12, 0xfa, 0xae, 0x4e, 0xdf, 0x76, 0x54, 0x7f, 0x57, 0x1b, 0xaf, 0xf4, 0xa3, 0x90, 0x6e, 0x42, 0xc8, 0x47, 0xd6, 0x5e, 0xa5, 0x51, 0x43, 0x68, 0xc5, 0x0f, 0xec, 0xd9, 0x92 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentrecipemateriallist_openbyrecipeid_system_uint16_system_uint32_ce15371f76(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xce, 0x15, 0x37, 0x1f, 0x76, 0x4f, 0x4a, 0x7b, 0xce, 0x34, 0x1a, 0x04, 0xca, 0xec, 0x90, 0x7c } };
    const AnNativeHash contract = { { 0x66, 0x41, 0x12, 0xb3, 0x1a, 0x8e, 0xcc, 0x46, 0x1c, 0x15, 0x5f, 0x51, 0xbf, 0xf6, 0xb3, 0x34, 0x38, 0xdc, 0x14, 0xb7, 0xb2, 0x59, 0x3b, 0x79, 0xf9, 0x3f, 0xea, 0xda, 0x3c, 0x67, 0x64, 0xd5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentrecipenote_isnotebookdivisionunlocked_system_uint32_system_int32__system_boolean_31aec965b6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x31, 0xae, 0xc9, 0x65, 0xb6, 0x03, 0xac, 0x9c, 0x32, 0x54, 0x78, 0x47, 0x81, 0xe6, 0x9d, 0x0b } };
    const AnNativeHash contract = { { 0xbb, 0x58, 0xc8, 0x4d, 0xdc, 0x18, 0x7f, 0xe3, 0x6e, 0x39, 0x4b, 0xb1, 0x00, 0x9a, 0x41, 0x9a, 0x89, 0x22, 0xfe, 0x74, 0x0d, 0x27, 0x9f, 0xad, 0xcc, 0x0d, 0xc6, 0x6c, 0x02, 0xc5, 0xaf, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

