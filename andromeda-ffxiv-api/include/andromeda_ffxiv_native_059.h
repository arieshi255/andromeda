#ifndef ANDROMEDA_FFXIV_NATIVE_059_H
#define ANDROMEDA_FFXIV_NATIVE_059_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot_initialize_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot_5a0ac9f0f7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5a, 0x0a, 0xc9, 0xf0, 0xf7, 0xea, 0x19, 0xfc, 0x98, 0xef, 0x5e, 0xb0, 0x55, 0x01, 0x87, 0xd7 } };
    const AnNativeHash contract = { { 0x32, 0x7f, 0x86, 0x63, 0xfe, 0xf9, 0x63, 0xf2, 0xf3, 0xd4, 0x23, 0xc9, 0x20, 0xa5, 0x73, 0x6e, 0xc9, 0xcb, 0xec, 0x0b, 0xca, 0xa6, 0x6a, 0x71, 0xa9, 0x68, 0xa3, 0x47, 0x2c, 0xf2, 0xf9, 0x4b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot_isslotactiontargetinrange_system_boolean_9328766bfc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x93, 0x28, 0x76, 0x6b, 0xfc, 0x64, 0x77, 0x8b, 0xa3, 0xac, 0xfa, 0x5e, 0x33, 0x21, 0x19, 0x80 } };
    const AnNativeHash contract = { { 0x0e, 0xe8, 0x8b, 0x0f, 0x2f, 0xb1, 0x51, 0xa8, 0x26, 0x62, 0x9e, 0x62, 0x1f, 0x5e, 0x22, 0x11, 0xf5, 0x3c, 0xc1, 0x49, 0xc4, 0xd5, 0xf1, 0x0b, 0xe3, 0x39, 0xd5, 0x54, 0x1a, 0xd8, 0x11, 0x15 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot_loadcostdataforslot_system_boolean__system_boolean_fc08a86745(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xfc, 0x08, 0xa8, 0x67, 0x45, 0xe7, 0x05, 0xbb, 0x2f, 0x06, 0x39, 0x6a, 0x3e, 0xff, 0x3e, 0xae } };
    const AnNativeHash contract = { { 0x4a, 0x81, 0xf0, 0x44, 0xc4, 0xa7, 0x9f, 0x57, 0xa4, 0xce, 0x9c, 0x18, 0x9b, 0x61, 0xe4, 0xbd, 0xa9, 0x01, 0x4f, 0x49, 0xb9, 0xe6, 0xcd, 0x75, 0x3c, 0x32, 0xd0, 0x46, 0xe1, 0x07, 0x3a, 0x36 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbarslot_loadiconid_system_boolean_ddd334532a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdd, 0xd3, 0x34, 0x53, 0x2a, 0xfe, 0x9b, 0x92, 0xa8, 0xfe, 0xe7, 0xf3, 0x75, 0x23, 0xcb, 0xec } };
    const AnNativeHash contract = { { 0xa3, 0x4b, 0xeb, 0x3a, 0x5c, 0xcd, 0x41, 0xb8, 0x05, 0xed, 0xea, 0xc2, 0x0a, 0x03, 0x8e, 0x1b, 0xb2, 0x0a, 0x54, 0x63, 0x40, 0xe4, 0x7d, 0xc3, 0x88, 0xcd, 0x0f, 0x8b, 0x16, 0x34, 0x65, 0xe5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbaruiintermediate_ctor_ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_hotbaruiintermediate_a89feaa47f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa8, 0x9f, 0xea, 0xa4, 0x7f, 0xbd, 0xa7, 0xda, 0x0f, 0xba, 0x54, 0x33, 0x39, 0x45, 0x75, 0x9c } };
    const AnNativeHash contract = { { 0x94, 0xa6, 0x6e, 0x8a, 0xc9, 0x99, 0x63, 0x6e, 0xa0, 0x45, 0xf5, 0x20, 0xb7, 0xf6, 0x90, 0x64, 0x12, 0xa0, 0x1c, 0xcb, 0x1c, 0xa1, 0x4e, 0x53, 0xc8, 0x21, 0xc8, 0xc9, 0xe4, 0xad, 0xaa, 0xba } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_clear_56a126df60(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x56, 0xa1, 0x26, 0xdf, 0x60, 0x1f, 0x2e, 0x59, 0xe4, 0xd1, 0x5a, 0x0e, 0x38, 0xbe, 0xb1, 0x10 } };
    const AnNativeHash contract = { { 0x8b, 0x30, 0x82, 0x14, 0x3d, 0x6d, 0x11, 0xad, 0x76, 0xe5, 0x2d, 0xe4, 0xa8, 0xd3, 0x1f, 0xfa, 0x9e, 0xec, 0xfe, 0x4e, 0xce, 0xb1, 0x6d, 0xa1, 0x94, 0x24, 0xb8, 0xbc, 0x53, 0x42, 0x9b, 0xe8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_copy_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro___ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_ebac38a805(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xeb, 0xac, 0x38, 0xa8, 0x05, 0xbc, 0x22, 0x3c, 0x25, 0x0f, 0xdc, 0xd4, 0xe0, 0x5f, 0x73, 0x3a } };
    const AnNativeHash contract = { { 0x9e, 0xaf, 0x42, 0x06, 0x34, 0x6e, 0x93, 0x2b, 0xe0, 0xb7, 0x21, 0x50, 0x49, 0xcd, 0xa9, 0x48, 0xc8, 0xfc, 0x2d, 0x4d, 0xa8, 0xea, 0x27, 0xa3, 0x13, 0x79, 0x5b, 0xcd, 0xea, 0xb5, 0xde, 0xa4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_isnotempty_system_boolean_d247150d73(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xd2, 0x47, 0x15, 0x0d, 0x73, 0x30, 0xa7, 0xea, 0x3f, 0x75, 0x28, 0x3b, 0xc8, 0x39, 0xf0, 0x14 } };
    const AnNativeHash contract = { { 0xc5, 0xf2, 0xdd, 0xf1, 0x91, 0xf2, 0x5c, 0xa1, 0xc8, 0x04, 0xfc, 0x43, 0x11, 0xd3, 0x15, 0x36, 0xb6, 0x5b, 0x55, 0x93, 0x8f, 0xf5, 0xa8, 0x68, 0xcf, 0x7f, 0xb5, 0xf4, 0x8a, 0xc5, 0xc9, 0x59 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturemacromodule_macro_seticon_system_uint32_1b05587c64(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x1b, 0x05, 0x58, 0x7c, 0x64, 0xf2, 0x8f, 0xb4, 0x86, 0xd6, 0x66, 0xea, 0x7d, 0xf2, 0x43, 0xc8 } };
    const AnNativeHash contract = { { 0x69, 0x22, 0xe1, 0xdc, 0x2b, 0xee, 0xfa, 0xce, 0x2c, 0x6d, 0xbe, 0xf3, 0x74, 0x1f, 0x64, 0x6d, 0x68, 0x90, 0x38, 0xeb, 0xa3, 0xef, 0x99, 0x43, 0x40, 0xa1, 0x64, 0x7a, 0x60, 0x3f, 0x0a, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturetextmodule_createsheetlink_ffxivclientstructs_ffxiv_common_component_excel_excelsheet__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_int32_system_int32_c7b4681762(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int32_t arg2, int32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    const AnNativeBindingId binding = { { 0xc7, 0xb4, 0x68, 0x17, 0x62, 0x26, 0x46, 0xa7, 0x59, 0xee, 0xa6, 0x8e, 0xda, 0x29, 0x40, 0xd9 } };
    const AnNativeHash contract = { { 0x9a, 0x0d, 0x58, 0xc1, 0x90, 0xaf, 0xa8, 0x9a, 0x2b, 0x36, 0x04, 0x5d, 0x5a, 0x2a, 0xbf, 0xdc, 0x0f, 0xf8, 0x77, 0x55, 0xe3, 0xc1, 0x2f, 0x49, 0xfa, 0x86, 0x27, 0x04, 0x43, 0xf8, 0x9d, 0xce } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturetextmodule_setglobaltempentity1utf8_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_int32_system_uint32_70d531b285(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x70, 0xd5, 0x31, 0xb2, 0x85, 0x22, 0x94, 0x3f, 0x40, 0x3b, 0x06, 0xfe, 0x9b, 0x5c, 0x1c, 0x9e } };
    const AnNativeHash contract = { { 0x37, 0x03, 0x53, 0x96, 0x30, 0x92, 0xa6, 0x0c, 0xf1, 0xdf, 0x16, 0x68, 0x14, 0xeb, 0x65, 0x1b, 0x76, 0xf2, 0x87, 0xd4, 0x3a, 0x1a, 0xe7, 0xc1, 0xe5, 0x93, 0xd2, 0xef, 0x83, 0x05, 0x7b, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_rapturetextmodule_setglobaltempentity2utf8_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_int32_system_uint32_8b61610188(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x8b, 0x61, 0x61, 0x01, 0x88, 0x24, 0x88, 0x9e, 0xb2, 0xf2, 0x57, 0xc7, 0x17, 0x74, 0x92, 0xce } };
    const AnNativeHash contract = { { 0xdb, 0x88, 0x66, 0x08, 0x50, 0xa0, 0x1a, 0xeb, 0x4d, 0x20, 0xaa, 0x36, 0x0d, 0xac, 0xa2, 0x69, 0xda, 0x8b, 0x3c, 0xc5, 0x30, 0x18, 0x9b, 0x75, 0x88, 0xfc, 0x88, 0x8a, 0x4a, 0x49, 0xa6, 0x2b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_addtofavorites_system_byte_system_uint16__system_uint32_1e64c8a084(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0x1e, 0x64, 0xc8, 0xa0, 0x84, 0x81, 0xc5, 0x00, 0xd1, 0x4a, 0x0d, 0x16, 0xbd, 0x9e, 0x9d, 0xb4 } };
    const AnNativeHash contract = { { 0xcb, 0x0d, 0x75, 0xf0, 0x36, 0xa7, 0x12, 0x25, 0x5e, 0x20, 0xb8, 0x93, 0xc7, 0x9b, 0xbe, 0x1b, 0xa8, 0x42, 0x54, 0x97, 0x1d, 0x73, 0x31, 0x3e, 0xe3, 0x2f, 0x06, 0xfd, 0x09, 0x55, 0xfe, 0x9b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_getentry_system_byte_system_uint16__ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_recipeentry_599266a0a2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0x59, 0x92, 0x66, 0xa0, 0xa2, 0x7f, 0xf1, 0xf3, 0xd6, 0xe4, 0x8c, 0xfc, 0xe4, 0x71, 0x2d, 0x2c } };
    const AnNativeHash contract = { { 0x16, 0x49, 0xb9, 0x3f, 0xd2, 0xb8, 0xdc, 0xdd, 0x3c, 0x3a, 0x6a, 0x2a, 0x14, 0xd1, 0x1c, 0x4a, 0x93, 0x63, 0x55, 0x49, 0xa7, 0xf9, 0x33, 0x75, 0x82, 0x2f, 0xc5, 0xa5, 0x7b, 0x28, 0xa0, 0x58 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_isfavorited_system_byte_system_uint16__system_boolean_c60c23a2ce(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0xc6, 0x0c, 0x23, 0xa2, 0xce, 0xbf, 0x51, 0xd5, 0x3b, 0x94, 0x4c, 0x27, 0xe7, 0x72, 0x9b, 0x44 } };
    const AnNativeHash contract = { { 0xee, 0x65, 0x49, 0x01, 0xe3, 0x2a, 0x78, 0xc8, 0x5c, 0x5f, 0x53, 0x92, 0x81, 0x13, 0xf1, 0x16, 0x2f, 0xce, 0xba, 0x97, 0x8f, 0x25, 0x33, 0x20, 0x21, 0x1e, 0x8d, 0x11, 0x32, 0x3d, 0x87, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_removefromfavorites_system_byte_system_uint16__system_uint32_d89cc9068f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0xd8, 0x9c, 0xc9, 0x06, 0x8f, 0x3a, 0x91, 0x27, 0x4b, 0x01, 0xc9, 0x28, 0xd0, 0x16, 0x8c, 0x0a } };
    const AnNativeHash contract = { { 0xc7, 0x3a, 0x89, 0x72, 0x42, 0xef, 0xf0, 0x4f, 0x5b, 0xd5, 0x67, 0x55, 0x7e, 0xa2, 0xe2, 0xc5, 0x9b, 0xbd, 0xf4, 0x7f, 0x9f, 0x8d, 0x5e, 0xcb, 0xaf, 0x19, 0xee, 0x04, 0x68, 0xf8, 0xd9, 0xe4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recommendequipmodule_clear_1eb94c2ce6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x1e, 0xb9, 0x4c, 0x2c, 0xe6, 0x7d, 0x62, 0x3b, 0x36, 0xfd, 0x04, 0xed, 0x84, 0xaa, 0x9a, 0xe4 } };
    const AnNativeHash contract = { { 0x17, 0x3e, 0xc2, 0xc3, 0x05, 0x89, 0xda, 0xbe, 0xd6, 0x86, 0x69, 0xe9, 0x49, 0x1d, 0x47, 0x74, 0xbc, 0x6a, 0xf4, 0x48, 0xfe, 0xea, 0x23, 0x2c, 0x23, 0xbd, 0x5e, 0x5b, 0x34, 0x49, 0x07, 0x2f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recommendequipmodule_equiprecommendedgear_ad06e9ba95(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xad, 0x06, 0xe9, 0xba, 0x95, 0x29, 0x5c, 0x13, 0x27, 0x06, 0xe7, 0x70, 0x34, 0x0f, 0x62, 0xb4 } };
    const AnNativeHash contract = { { 0x85, 0xee, 0xf5, 0x74, 0xaa, 0x3a, 0xe8, 0x88, 0xca, 0x1c, 0x35, 0x4d, 0xe8, 0x09, 0x13, 0x98, 0xe4, 0x0f, 0x94, 0xb1, 0xd3, 0xb9, 0xb0, 0x16, 0xa6, 0x4a, 0x25, 0xbe, 0xa6, 0xbc, 0x16, 0x1f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recommendequipmodule_setup_system_byte_system_byte_system_uint16_system_byte_system_byte_system_byte__system_boolean_a3e3d999b9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, uint16_t arg2, uint8_t arg3, uint8_t arg4, uint8_t arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    arguments[5] = andromeda_ffxiv_pack_u8(arg5);
    const AnNativeBindingId binding = { { 0xa3, 0xe3, 0xd9, 0x99, 0xb9, 0xa9, 0x5c, 0x0e, 0x32, 0xe8, 0x6c, 0x43, 0x95, 0x66, 0x85, 0xa1 } };
    const AnNativeHash contract = { { 0x5b, 0x00, 0x09, 0x0c, 0xfb, 0x1b, 0x40, 0xe3, 0x8e, 0x23, 0x03, 0xfa, 0xcd, 0x10, 0xa9, 0x34, 0x98, 0xd1, 0x61, 0x40, 0xf6, 0xe0, 0x81, 0x71, 0x10, 0x02, 0x94, 0x90, 0x43, 0xa5, 0x65, 0x1d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_recommendequipmodule_setupforclassjob_system_byte__system_boolean_fed8612ef7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xfe, 0xd8, 0x61, 0x2e, 0xf7, 0x98, 0x46, 0x0c, 0x86, 0x49, 0x20, 0xbf, 0x1b, 0x09, 0x2e, 0xf4 } };
    const AnNativeHash contract = { { 0xc4, 0xce, 0x37, 0xf4, 0xa2, 0xa2, 0x96, 0x45, 0xdc, 0xb3, 0x86, 0xad, 0x41, 0x4b, 0x8f, 0xd7, 0x62, 0x99, 0x17, 0xb1, 0x31, 0xd2, 0x63, 0xc7, 0x6e, 0xd9, 0x76, 0xae, 0x68, 0xe0, 0x20, 0xde } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_screenlog_addlooteditemscreenlogmessage_system_uint32_system_uint32_cc62e5f5a9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xcc, 0x62, 0xe5, 0xf5, 0xa9, 0xf3, 0x0f, 0xc6, 0xba, 0x92, 0x6d, 0xb9, 0xdc, 0xf3, 0x73, 0x57 } };
    const AnNativeHash contract = { { 0x2d, 0x0e, 0xcc, 0x0f, 0x2a, 0xa5, 0x3a, 0x02, 0x09, 0x9d, 0x82, 0x58, 0x38, 0x74, 0x83, 0x6d, 0xdf, 0xba, 0x05, 0x56, 0x43, 0x25, 0xf1, 0x43, 0x33, 0x0a, 0x74, 0x43, 0xa7, 0x8f, 0xb6, 0x13 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_screenlog_addscreenlogentry_ffxivclientstructs_std_stddeque_ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry___ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry_2612b0e709(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x26, 0x12, 0xb0, 0xe7, 0x09, 0xe2, 0xf6, 0x81, 0x09, 0xf9, 0x47, 0xa4, 0x98, 0x76, 0x30, 0x80 } };
    const AnNativeHash contract = { { 0xd7, 0x8a, 0x3d, 0x51, 0x34, 0xf2, 0xa7, 0x09, 0x19, 0xa0, 0x75, 0xcb, 0xf0, 0xf8, 0x7a, 0x8d, 0x66, 0x05, 0x19, 0x90, 0x29, 0x42, 0xe4, 0x8a, 0xc0, 0xcc, 0x91, 0x7d, 0xf5, 0xa8, 0x00, 0xd3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_screenlog_addscreenlogmessage_ffxivclientstructs_ffxiv_client_game_character_character__system_int32_system_int32_1bed76da7e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, int32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    const AnNativeBindingId binding = { { 0x1b, 0xed, 0x76, 0xda, 0x7e, 0x0f, 0x37, 0xd5, 0x02, 0x74, 0x2d, 0x8b, 0x34, 0x04, 0x32, 0xdf } };
    const AnNativeHash contract = { { 0x2e, 0x48, 0x07, 0xbc, 0xa1, 0x62, 0x11, 0xc0, 0xe7, 0x72, 0x3e, 0x41, 0x0f, 0xc3, 0xcc, 0x18, 0x8f, 0xda, 0xa7, 0xbd, 0xad, 0x96, 0x49, 0xa4, 0x29, 0xa3, 0xaf, 0xc0, 0xe7, 0xd6, 0xcf, 0x34 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_screenlog_convertlogmessageidtoscreenlogkind_system_int32_system_int32___system_int32_d9e0b0029d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xd9, 0xe0, 0xb0, 0x02, 0x9d, 0x36, 0xce, 0x9c, 0xc3, 0x18, 0x49, 0xf3, 0xf1, 0x68, 0x35, 0x73 } };
    const AnNativeHash contract = { { 0xdd, 0xab, 0xf9, 0x39, 0xd3, 0x6a, 0x12, 0x3f, 0xb8, 0xce, 0x3c, 0x98, 0x6b, 0x8a, 0xef, 0xda, 0xa2, 0xcb, 0xcd, 0x25, 0x6d, 0x08, 0xe8, 0x8a, 0x11, 0xbf, 0x16, 0x03, 0x67, 0x27, 0x46, 0x8c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_teleporthistorymodule_addtohistory_system_uint16_system_boolean_system_byte_system_byte_system_byte__system_uint32_801146345b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint8_t arg1, uint8_t arg2, uint8_t arg3, uint8_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    const AnNativeBindingId binding = { { 0x80, 0x11, 0x46, 0x34, 0x5b, 0x5b, 0x93, 0x08, 0xde, 0x16, 0xe1, 0x9c, 0xdd, 0x41, 0x62, 0xb9 } };
    const AnNativeHash contract = { { 0x32, 0xfb, 0x75, 0xf5, 0x7b, 0x9d, 0x5c, 0xc4, 0xff, 0x0c, 0x30, 0x78, 0xf3, 0x59, 0xbd, 0xa1, 0x12, 0x32, 0x5f, 0x86, 0x20, 0xc7, 0xb5, 0x78, 0x55, 0x0d, 0x5b, 0xb7, 0x95, 0x3e, 0x59, 0x86 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_teleporthistorymodule_isinhistory_system_uint16_system_byte_system_byte_system_byte__system_boolean_caf5e1763a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint8_t arg1, uint8_t arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0xca, 0xf5, 0xe1, 0x76, 0x3a, 0xaf, 0x8a, 0x95, 0xa4, 0xbf, 0xe6, 0xab, 0x26, 0x8f, 0xb2, 0xc1 } };
    const AnNativeHash contract = { { 0x6e, 0x39, 0xdf, 0x4f, 0xda, 0xb2, 0xc8, 0x74, 0x4d, 0x2b, 0xf0, 0xbb, 0x8e, 0x92, 0xdc, 0x7d, 0xdf, 0x92, 0x0a, 0x88, 0xf9, 0x6b, 0x51, 0x19, 0x12, 0xd5, 0x7f, 0x60, 0x34, 0x9c, 0x5b, 0x5b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_termfiltermodule_clearentry_system_int32__system_int32_21b4eb96c9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x21, 0xb4, 0xeb, 0x96, 0xc9, 0x69, 0xa6, 0x07, 0xc1, 0x36, 0x2b, 0xe9, 0x56, 0x5a, 0x53, 0x06 } };
    const AnNativeHash contract = { { 0xcc, 0x11, 0xa7, 0x88, 0x87, 0xf2, 0x98, 0xfb, 0x1a, 0xf2, 0x34, 0xf6, 0x68, 0x01, 0xba, 0x30, 0x99, 0x30, 0x54, 0x04, 0xd7, 0xaf, 0xf0, 0x61, 0x9c, 0x82, 0x9c, 0xd4, 0x03, 0xb8, 0xe0, 0x77 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_termfiltermodule_setentry_ffxivclientstructs_ffxiv_client_ui_misc_termfiltermodule_termfilterentry__system_int32_system_boolean__system_int32_4af80eb103(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x4a, 0xf8, 0x0e, 0xb1, 0x03, 0x64, 0xee, 0x7b, 0x24, 0x50, 0xf1, 0x4e, 0x5b, 0xf3, 0x18, 0x25 } };
    const AnNativeHash contract = { { 0xcf, 0xf2, 0x90, 0x7d, 0xec, 0x20, 0xde, 0xe8, 0xb4, 0x1b, 0xc0, 0x29, 0x72, 0x57, 0xff, 0xe9, 0xda, 0xf5, 0x26, 0x79, 0x67, 0x58, 0xa3, 0x64, 0xa0, 0xc4, 0x1e, 0xd6, 0x69, 0x4c, 0xce, 0x3f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_tofuboardoverview_writetounpackedboard_ffxivclientstructs_ffxiv_client_ui_misc_tofuunpackedboard__system_int32_ffxivclientstructs_ffxiv_client_ui_raptureatkcolordatamanager___system_uint32_64c6891f26(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x64, 0xc6, 0x89, 0x1f, 0x26, 0x3c, 0x30, 0xf6, 0x3b, 0x0a, 0x06, 0x09, 0xa2, 0x0f, 0x23, 0x4c } };
    const AnNativeHash contract = { { 0x8e, 0xeb, 0xe4, 0x01, 0x88, 0x6b, 0xd1, 0x12, 0x8d, 0xf4, 0x8f, 0x41, 0xa4, 0xa9, 0xa8, 0xa0, 0x7c, 0x70, 0x39, 0x23, 0x7c, 0xdb, 0x42, 0x87, 0x0b, 0x80, 0x67, 0xa8, 0x62, 0x91, 0x9f, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_tofudata_deleteallemptyfolders_system_boolean_a0bb5bcb95(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa0, 0xbb, 0x5b, 0xcb, 0x95, 0x19, 0x77, 0x42, 0xd8, 0xa6, 0xb8, 0xdf, 0xe8, 0xeb, 0xe5, 0x78 } };
    const AnNativeHash contract = { { 0xe6, 0x5f, 0x49, 0x71, 0x77, 0xa3, 0x5a, 0xeb, 0xa4, 0x54, 0x4b, 0x67, 0x1a, 0xf4, 0xc5, 0x3a, 0xf7, 0x6a, 0x33, 0x0e, 0x24, 0xd0, 0x03, 0xd5, 0x7b, 0x00, 0xc5, 0x4d, 0x64, 0x0e, 0x14, 0xee } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_tofudata_deleteallitems_system_boolean_443b484d50(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x44, 0x3b, 0x48, 0x4d, 0x50, 0x89, 0x45, 0x71, 0xb4, 0xdc, 0xb0, 0x4e, 0x62, 0x6e, 0x9b, 0xed } };
    const AnNativeHash contract = { { 0xba, 0x04, 0xc8, 0x55, 0x46, 0x82, 0xe6, 0x42, 0xb3, 0xe4, 0xeb, 0x67, 0x6a, 0x1a, 0xb3, 0xa6, 0xcf, 0x76, 0x2e, 0x36, 0x43, 0xef, 0xea, 0xad, 0x11, 0xfe, 0x96, 0xf3, 0xef, 0x10, 0xdb, 0x2f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_tofudata_getitemorderindex_system_int32__system_uint32_b875fae7bb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xb8, 0x75, 0xfa, 0xe7, 0xbb, 0xff, 0x6c, 0xbf, 0xe3, 0x5c, 0xa4, 0x1a, 0x1d, 0xde, 0x0f, 0x50 } };
    const AnNativeHash contract = { { 0xa1, 0x12, 0x79, 0xa6, 0xc0, 0x36, 0xe8, 0x19, 0x48, 0x54, 0x5e, 0x63, 0x4b, 0x3f, 0xb1, 0xc2, 0xd0, 0xa3, 0xb9, 0xe0, 0x82, 0x07, 0x1f, 0x6a, 0x5a, 0x5f, 0xa2, 0x65, 0x4c, 0x48, 0x7d, 0x4c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

