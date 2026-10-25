#ifndef ANDROMEDA_FFXIV_NATIVE_054_H
#define ANDROMEDA_FFXIV_NATIVE_054_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_achievementlistmodule_iswatchlistfull_system_boolean_00c6dd596d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x00, 0xc6, 0xdd, 0x59, 0x6d, 0xd4, 0xaa, 0x76, 0xf6, 0x7a, 0x43, 0x0e, 0xd6, 0xb2, 0xb3, 0x6d } };
    const AnNativeHash contract = { { 0xf4, 0x4e, 0xa2, 0xfa, 0x4c, 0xd7, 0x45, 0x00, 0x74, 0xcb, 0x6a, 0x75, 0xc1, 0xc0, 0x50, 0x9c, 0xb3, 0xe2, 0x37, 0x9f, 0x01, 0x1d, 0x98, 0x78, 0x93, 0x15, 0x41, 0xc7, 0x50, 0xca, 0x4e, 0x06 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_achievementlistmodule_removefromwatchlist_system_uint16__system_boolean_5bff1ffb94(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x5b, 0xff, 0x1f, 0xfb, 0x94, 0xe9, 0x9c, 0x02, 0x5d, 0x8b, 0x09, 0x87, 0x13, 0x77, 0x5d, 0xcd } };
    const AnNativeHash contract = { { 0x7c, 0xff, 0x9d, 0xae, 0x63, 0x0d, 0x6a, 0xd6, 0x2f, 0x49, 0x67, 0x08, 0x00, 0x00, 0x39, 0x4c, 0x45, 0xd6, 0x77, 0xba, 0xd1, 0x1e, 0x2b, 0xc5, 0xb7, 0x35, 0x8d, 0x3f, 0xa4, 0xd7, 0xa6, 0x4a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_achievementlistmodule_updatewatchlistcount_c24f07cb1e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xc2, 0x4f, 0x07, 0xcb, 0x1e, 0x83, 0x19, 0x3d, 0x27, 0xec, 0xc0, 0xa6, 0x11, 0x4a, 0xd6, 0x6c } };
    const AnNativeHash contract = { { 0xfb, 0x57, 0x17, 0x9a, 0x5a, 0xec, 0x8a, 0xc8, 0x8e, 0x3d, 0x71, 0x92, 0x01, 0xfb, 0xa3, 0xaa, 0x5c, 0xd9, 0x64, 0x8a, 0xb1, 0x9e, 0x1a, 0x24, 0x84, 0xe9, 0x94, 0xe4, 0x6b, 0xcd, 0xab, 0x91 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_acquaintancemodule_cleartellhistory_system_boolean_a8c399e765(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xa8, 0xc3, 0x99, 0xe7, 0x65, 0x35, 0x4d, 0xcb, 0x24, 0x16, 0x13, 0xb6, 0x74, 0xdd, 0x98, 0xfd } };
    const AnNativeHash contract = { { 0x35, 0xea, 0xd8, 0xe5, 0xae, 0xf8, 0x43, 0xaf, 0x8f, 0x24, 0x3a, 0xb4, 0x4d, 0x45, 0x38, 0xc6, 0xb6, 0xf9, 0xb8, 0x9d, 0x04, 0x82, 0x75, 0xaa, 0x9f, 0xb2, 0xf1, 0xde, 0x02, 0x4d, 0x6b, 0x5c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_acquaintancemodule_gettellhistory_system_int32__ffxivclientstructs_ffxiv_client_ui_misc_acquaintancemodule_acquaintance_e340f4e8e2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xe3, 0x40, 0xf4, 0xe8, 0xe2, 0x37, 0x8b, 0x6d, 0xb9, 0xb2, 0x1e, 0x69, 0x02, 0x94, 0x76, 0xbf } };
    const AnNativeHash contract = { { 0x42, 0x52, 0x2c, 0x1e, 0x0a, 0xfd, 0xa6, 0x40, 0xb3, 0x47, 0x71, 0x00, 0x2c, 0x5e, 0x6d, 0x4f, 0x1c, 0x98, 0x7f, 0x0d, 0xa3, 0x97, 0x6c, 0x77, 0xa4, 0x17, 0x87, 0xda, 0xdb, 0x84, 0x8d, 0x1d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_applyhudlayout_71c8959d89(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x71, 0xc8, 0x95, 0x9d, 0x89, 0xea, 0x48, 0x94, 0x62, 0xea, 0xb5, 0x20, 0x37, 0xa9, 0xbc, 0x78 } };
    const AnNativeHash contract = { { 0x36, 0x17, 0x5c, 0x7c, 0xe2, 0x55, 0x5b, 0x2c, 0x26, 0xa1, 0x4b, 0xb2, 0x25, 0x10, 0x51, 0x91, 0x3c, 0x75, 0xc3, 0x16, 0x77, 0x75, 0x98, 0xc6, 0xcd, 0x98, 0x9c, 0x20, 0xb8, 0x26, 0xaf, 0x16 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_changehudlayout_system_uint32_system_boolean_system_boolean_7dbb39db3e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x7d, 0xbb, 0x39, 0xdb, 0x3e, 0x7d, 0xb4, 0xd6, 0xd0, 0xe9, 0x16, 0x85, 0xe6, 0x51, 0x8d, 0xfb } };
    const AnNativeHash contract = { { 0x86, 0xe0, 0x1b, 0xa7, 0x5e, 0x56, 0x26, 0x25, 0x5a, 0x31, 0x3d, 0x36, 0x68, 0x1d, 0x49, 0x03, 0xc2, 0x92, 0x67, 0x99, 0xb8, 0xec, 0x78, 0x63, 0xab, 0x69, 0x49, 0x9f, 0x92, 0xe6, 0x7a, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_containsdataset_ffxivclientstructs_ffxiv_client_system_string_utf8string___system_boolean_95de1a8a6e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x95, 0xde, 0x1a, 0x8a, 0x6e, 0x06, 0xee, 0x59, 0x05, 0x57, 0x86, 0x88, 0x46, 0x59, 0x00, 0xe5 } };
    const AnNativeHash contract = { { 0x65, 0x6a, 0x87, 0xd4, 0xec, 0x61, 0x49, 0x31, 0x1f, 0xea, 0xfa, 0x99, 0x3f, 0xdd, 0xee, 0xae, 0xd7, 0x0a, 0x99, 0x10, 0x82, 0x94, 0xbc, 0x65, 0xfd, 0x69, 0x9b, 0x84, 0x2f, 0xa7, 0xde, 0x19 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_getorcreatedataset_ffxivclientstructs_ffxiv_client_system_string_utf8string___ffxivclientstructs_ffxiv_client_ui_misc_addonconfigdataset_298ff2a1f7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x29, 0x8f, 0xf2, 0xa1, 0xf7, 0x92, 0x3d, 0xcf, 0x1c, 0x14, 0x3c, 0x25, 0xca, 0x55, 0xaa, 0xdd } };
    const AnNativeHash contract = { { 0xac, 0xbb, 0xbc, 0x67, 0xda, 0x2e, 0xf6, 0x1f, 0xc8, 0x98, 0x89, 0x99, 0xde, 0x36, 0xf2, 0xeb, 0x98, 0xf0, 0xfd, 0x4a, 0x26, 0x48, 0x9b, 0xb4, 0xf9, 0x4a, 0x6f, 0x84, 0xc5, 0xb5, 0xaf, 0x90 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_switchtodataset_ffxivclientstructs_ffxiv_client_system_string_utf8string_4184966538(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x41, 0x84, 0x96, 0x65, 0x38, 0x88, 0x34, 0xfe, 0xa5, 0xac, 0xec, 0x4d, 0x02, 0xcb, 0xbe, 0x55 } };
    const AnNativeHash contract = { { 0xf2, 0x04, 0x08, 0xb9, 0xa5, 0x6e, 0x8a, 0xa4, 0xbb, 0xce, 0xe3, 0xbf, 0x5d, 0xd2, 0xa6, 0xae, 0x0b, 0x72, 0x95, 0x3e, 0xc6, 0xa1, 0x25, 0x72, 0xfe, 0xb3, 0x25, 0x16, 0x1e, 0xa9, 0xc5, 0x74 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_addonconfig_switchtodefaultset_e2ce65b716(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe2, 0xce, 0x65, 0xb7, 0x16, 0x3a, 0x21, 0xab, 0x72, 0x4f, 0xb8, 0xb8, 0x2a, 0xee, 0xa4, 0x5b } };
    const AnNativeHash contract = { { 0x6e, 0xfa, 0xac, 0x62, 0x5c, 0x18, 0x13, 0xb4, 0x23, 0xef, 0xcb, 0xe6, 0xbb, 0xd4, 0xaf, 0xbe, 0xc3, 0xb1, 0x6d, 0x01, 0xfb, 0xa2, 0xb9, 0x06, 0x18, 0x8b, 0x32, 0x9b, 0xa5, 0x7e, 0x84, 0x04 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_hasactivesetcustomname_system_int32__system_boolean_38adbe46bf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x38, 0xad, 0xbe, 0x46, 0xbf, 0x0b, 0x6b, 0x87, 0xa5, 0x95, 0x10, 0x16, 0x1a, 0xb3, 0x30, 0xd3 } };
    const AnNativeHash contract = { { 0x04, 0x8b, 0x32, 0x80, 0x12, 0x3a, 0xf1, 0x8e, 0x9f, 0x37, 0xfe, 0xd4, 0x41, 0x26, 0x16, 0xb1, 0xac, 0xda, 0xd7, 0x7e, 0x5f, 0x04, 0xb1, 0xaf, 0x59, 0xcc, 0xd1, 0xe6, 0x65, 0xb0, 0x75, 0x42 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_loadactivesethotbars_system_int32_03a17525a6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x03, 0xa1, 0x75, 0x25, 0xa6, 0x8f, 0xbf, 0x12, 0xd4, 0xc4, 0xc6, 0xcc, 0xf7, 0xa5, 0xe7, 0x19 } };
    const AnNativeHash contract = { { 0x4d, 0xbe, 0x3f, 0xf7, 0x8a, 0xd7, 0x0a, 0x15, 0xee, 0x1f, 0x6a, 0x01, 0xc1, 0x57, 0xe7, 0x6d, 0x74, 0x97, 0x17, 0x84, 0x36, 0xbe, 0x5b, 0x2e, 0xf7, 0xaa, 0x23, 0xe9, 0x4e, 0xf7, 0x66, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_saveactivesethotbars_system_int32_8f06d8cf9a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x8f, 0x06, 0xd8, 0xcf, 0x9a, 0x37, 0x0a, 0x0d, 0x8a, 0x09, 0x53, 0x88, 0x22, 0xf9, 0xe1, 0x83 } };
    const AnNativeHash contract = { { 0xb5, 0xea, 0xad, 0x6c, 0x41, 0x62, 0xcf, 0xba, 0x26, 0x4b, 0x4e, 0x71, 0x43, 0x38, 0xfa, 0xb1, 0x11, 0x30, 0x99, 0xfe, 0x69, 0xa6, 0x3e, 0x28, 0xa3, 0x2a, 0x0b, 0x97, 0x23, 0xf5, 0x00, 0x15 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannerdata_applybannermoduleentry_ffxivclientstructs_ffxiv_client_game_ui_bannerdata__ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry_2125677035(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x21, 0x25, 0x67, 0x70, 0x35, 0x40, 0x22, 0x00, 0xb4, 0x9c, 0x5e, 0x1a, 0x76, 0xa2, 0xe6, 0xc5 } };
    const AnNativeHash contract = { { 0x26, 0x36, 0x7d, 0x6e, 0x5f, 0x67, 0xaa, 0x4e, 0x6f, 0x12, 0xb9, 0x39, 0x6b, 0x67, 0x4c, 0x32, 0x38, 0xec, 0xe9, 0x8d, 0x02, 0xb7, 0xce, 0xc1, 0xf4, 0x60, 0x51, 0x5f, 0x09, 0x66, 0x34, 0x42 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannergeardata_applyclassjobidandgearvisibilityfromgearset_ffxivclientstructs_ffxiv_client_ui_misc_bannergeardata_d6c6771194(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xd6, 0xc6, 0x77, 0x11, 0x94, 0x84, 0xb5, 0x6a, 0xf3, 0xe5, 0x97, 0x83, 0xc1, 0x61, 0xb3, 0xb1 } };
    const AnNativeHash contract = { { 0x62, 0x5c, 0x6d, 0x40, 0xd2, 0x8b, 0x6b, 0xcf, 0x1c, 0x58, 0x5d, 0x85, 0x95, 0x50, 0x13, 0x9c, 0x1a, 0x26, 0xc8, 0x3a, 0xef, 0x5c, 0x22, 0x71, 0xe8, 0x8f, 0xc7, 0xc2, 0xdb, 0x36, 0xc5, 0x7b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannergeardata_applygearfromgearset_ffxivclientstructs_ffxiv_client_ui_misc_bannergeardata___system_boolean_8aff3fb0aa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x8a, 0xff, 0x3f, 0xb0, 0xaa, 0x66, 0xb6, 0xc4, 0x67, 0x5a, 0x3e, 0x8f, 0xf2, 0x51, 0x50, 0x86 } };
    const AnNativeHash contract = { { 0xd1, 0x88, 0x60, 0x51, 0x00, 0x44, 0x69, 0x46, 0xac, 0x4a, 0x7b, 0x2e, 0xcb, 0x9c, 0x5c, 0x92, 0xe7, 0x15, 0x31, 0x64, 0xb9, 0x17, 0x00, 0xe6, 0x0f, 0xd2, 0xf9, 0xd0, 0xcf, 0x76, 0xee, 0x7f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannergeardata_updategearsetchecksum_ffxivclientstructs_ffxiv_client_ui_misc_bannergeardata_fcad223da6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xfc, 0xad, 0x22, 0x3d, 0xa6, 0xf0, 0xcc, 0xd4, 0xf8, 0x0d, 0x9d, 0xd8, 0x9e, 0xd6, 0x17, 0x4f } };
    const AnNativeHash contract = { { 0x5b, 0x77, 0xba, 0xda, 0xc4, 0x62, 0x4e, 0x59, 0x61, 0xf9, 0x94, 0x26, 0xdc, 0xa5, 0x9a, 0x9d, 0xa3, 0x94, 0xc8, 0xdd, 0x9e, 0x7f, 0xdf, 0x0b, 0xa2, 0xf1, 0xea, 0x51, 0xad, 0x61, 0x35, 0x8b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_applybannerdata_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__ffxivclientstructs_ffxiv_client_game_ui_bannerdata_f747f0e99e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xf7, 0x47, 0xf0, 0xe9, 0x9e, 0xbf, 0x5b, 0x2d, 0x69, 0xca, 0x44, 0xc8, 0x0e, 0x99, 0xaf, 0x70 } };
    const AnNativeHash contract = { { 0x63, 0xda, 0xd0, 0x58, 0x6a, 0x05, 0x38, 0x46, 0xa2, 0xfc, 0x86, 0xfc, 0xd2, 0xbf, 0x5c, 0x59, 0x7e, 0xd4, 0x9e, 0x2e, 0x96, 0xaf, 0xbb, 0x53, 0x15, 0xed, 0xd4, 0xe9, 0x3d, 0xc8, 0x6a, 0x3d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_applycharacarddata_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__ffxivclientstructs_ffxiv_client_game_ui_characarddata_7c7ae9e26a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x7c, 0x7a, 0xe9, 0xe2, 0x6a, 0x13, 0x27, 0x15, 0x86, 0x52, 0x26, 0x35, 0x8c, 0x04, 0xa6, 0xf3 } };
    const AnNativeHash contract = { { 0x65, 0x07, 0x4d, 0xf8, 0x4c, 0xf5, 0x2b, 0xe8, 0x1f, 0x4f, 0x80, 0x27, 0xfd, 0x6c, 0x9d, 0xc9, 0xbe, 0x37, 0x05, 0x23, 0x31, 0x95, 0xc4, 0xd3, 0xf5, 0x9f, 0xfe, 0x1f, 0x17, 0x7b, 0xfa, 0x6d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_applydefaultbannerpreset_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__ffxivclientstructs_ffxiv_client_ui_misc_defaultbannerpreset_da64df9458(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xda, 0x64, 0xdf, 0x94, 0x58, 0x9e, 0x69, 0x65, 0x20, 0x23, 0x2e, 0x43, 0x98, 0x2e, 0x2b, 0x3f } };
    const AnNativeHash contract = { { 0xeb, 0xe2, 0x23, 0x0f, 0xb4, 0x43, 0xd3, 0x8b, 0xeb, 0xb3, 0xab, 0x1e, 0x74, 0x93, 0x8b, 0x9c, 0x98, 0x76, 0x04, 0x2a, 0xed, 0x9c, 0x38, 0xc8, 0x1b, 0xc5, 0x07, 0x0e, 0x58, 0xa8, 0x29, 0xee } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_applyracegenderheighttribe_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__ffxivclientstructs_ffxiv_client_game_character_character_85ddf49f39(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x85, 0xdd, 0xf4, 0x9f, 0x39, 0x44, 0x0a, 0x52, 0x2e, 0xcc, 0x19, 0x92, 0x9b, 0xc9, 0x57, 0x8b } };
    const AnNativeHash contract = { { 0xbd, 0xe9, 0x9c, 0x69, 0x1a, 0x5e, 0x56, 0x97, 0xf5, 0x92, 0xd1, 0x82, 0xf3, 0x52, 0x12, 0x8c, 0x21, 0x29, 0xf6, 0xcb, 0x9b, 0x77, 0xfc, 0xfb, 0x61, 0xce, 0x4f, 0xa8, 0xa7, 0x45, 0x88, 0x64 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_ischaracterdataoutdated_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__system_boolean__system_boolean_0f79162792(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x0f, 0x79, 0x16, 0x27, 0x92, 0xca, 0xa1, 0x74, 0x54, 0xda, 0x78, 0xac, 0x42, 0x0e, 0x22, 0x2d } };
    const AnNativeHash contract = { { 0x2c, 0xce, 0x9a, 0x45, 0x0f, 0xfa, 0xaf, 0x04, 0x12, 0x3a, 0x14, 0xc8, 0x8e, 0x03, 0x98, 0xc2, 0xde, 0x55, 0xd1, 0x4b, 0x91, 0xd2, 0x8d, 0x7e, 0x4d, 0x9d, 0x4b, 0xd8, 0xff, 0x75, 0xfa, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_bannermoduleentry_iscurrentcharacardbanneroutdated_ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry__system_boolean__system_boolean_e82661c731(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xe8, 0x26, 0x61, 0xc7, 0x31, 0x31, 0xd8, 0xe4, 0x6d, 0x75, 0x0d, 0x8a, 0x0c, 0x56, 0xcd, 0x90 } };
    const AnNativeHash contract = { { 0x5c, 0x1a, 0x22, 0xed, 0xbd, 0x25, 0x17, 0xc4, 0xfc, 0xb4, 0xb5, 0x54, 0x52, 0xd1, 0x36, 0x40, 0x31, 0xc5, 0x0c, 0xa2, 0xd5, 0x35, 0x9b, 0x39, 0x82, 0x8e, 0x5a, 0x6b, 0xa3, 0x98, 0x0e, 0x54 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_characarddata_applycharaviewcharacterdata_ffxivclientstructs_ffxiv_client_game_ui_characarddata__ffxivclientstructs_ffxiv_client_ui_misc_charaviewcharacterdata_5e7ead2097(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x5e, 0x7e, 0xad, 0x20, 0x97, 0xe4, 0xd5, 0xa9, 0x15, 0x32, 0x4b, 0x4e, 0xc4, 0x64, 0xbb, 0x07 } };
    const AnNativeHash contract = { { 0x67, 0x31, 0x84, 0xcc, 0x5f, 0xb4, 0x9f, 0x28, 0xe7, 0x88, 0x70, 0xff, 0x0e, 0x0e, 0x5b, 0x1e, 0xf4, 0x1b, 0xc6, 0x66, 0xf9, 0x83, 0x13, 0x5d, 0xce, 0xa8, 0xf4, 0x54, 0x1d, 0xde, 0x7a, 0x85 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_characarddata_applycharaviewcharacterdataandbannermoduleentry_ffxivclientstructs_ffxiv_client_game_ui_characarddata__ffxivclientstructs_ffxiv_client_ui_misc_charaviewcharacterdata__ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry_33dbf20642(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x33, 0xdb, 0xf2, 0x06, 0x42, 0x92, 0xc3, 0x4e, 0x0f, 0xc5, 0x9f, 0xbf, 0x09, 0xed, 0x4c, 0x6e } };
    const AnNativeHash contract = { { 0x44, 0x88, 0xc8, 0x3e, 0xb8, 0x78, 0x13, 0x44, 0xfb, 0x8b, 0x94, 0xe1, 0xd1, 0xf9, 0x35, 0xdb, 0xf3, 0x9d, 0xdd, 0x70, 0xf0, 0x1d, 0x4c, 0x1a, 0xf5, 0xf2, 0xd4, 0x45, 0x89, 0x44, 0x10, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_charaviewcharacterdata_applycharacarddata_ffxivclientstructs_ffxiv_client_ui_misc_charaviewcharacterdata__ffxivclientstructs_ffxiv_client_game_ui_characarddata_506aa5a0a7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x50, 0x6a, 0xa5, 0xa0, 0xa7, 0x58, 0xfd, 0xd6, 0xeb, 0x90, 0x97, 0xf1, 0x62, 0x80, 0xfd, 0x2d } };
    const AnNativeHash contract = { { 0x86, 0x03, 0xd9, 0xa5, 0x0c, 0x6f, 0xaf, 0xa0, 0x0a, 0x5e, 0x4f, 0x35, 0x44, 0x06, 0x9e, 0x66, 0x83, 0x56, 0x4a, 0xbf, 0x55, 0xb0, 0x06, 0x90, 0x34, 0xa2, 0xf0, 0xcd, 0xdd, 0x15, 0xf1, 0x51 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_exportedportraitdata_applybannermoduleentry_ffxivclientstructs_ffxiv_client_ui_misc_exportedportraitdata__ffxivclientstructs_ffxiv_client_ui_misc_bannermoduleentry_a96b17e7dd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xa9, 0x6b, 0x17, 0xe7, 0xdd, 0xe8, 0x0c, 0x5b, 0x51, 0x81, 0xcd, 0xbf, 0x92, 0x09, 0x70, 0x12 } };
    const AnNativeHash contract = { { 0xff, 0xa8, 0x3b, 0x52, 0x40, 0x46, 0xb7, 0x7e, 0xaf, 0x78, 0x5e, 0x48, 0xae, 0xbc, 0x30, 0xf9, 0x0c, 0x0a, 0x92, 0x22, 0xba, 0x97, 0x87, 0x64, 0x99, 0xec, 0xd4, 0x6d, 0xd9, 0x98, 0xa1, 0xf7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_hascharacardcreated_system_boolean_a175801c94(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa1, 0x75, 0x80, 0x1c, 0x94, 0x07, 0x6c, 0x08, 0xae, 0x22, 0x25, 0x67, 0x1b, 0xad, 0x41, 0x52 } };
    const AnNativeHash contract = { { 0x55, 0x06, 0x5d, 0xb1, 0x7c, 0x01, 0xd2, 0x0d, 0x4a, 0xb0, 0xec, 0x3a, 0xbd, 0xca, 0x4a, 0xa0, 0x18, 0xcc, 0x0f, 0x9f, 0x1e, 0x16, 0xba, 0xa5, 0x37, 0x98, 0x5e, 0x88, 0x76, 0x1f, 0x29, 0x51 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_hascurrentbannerdata_system_boolean_cdb03fbe3f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xcd, 0xb0, 0x3f, 0xbe, 0x3f, 0xa4, 0xa0, 0x76, 0xa1, 0xe8, 0x69, 0xf0, 0x94, 0x18, 0xf8, 0x7c } };
    const AnNativeHash contract = { { 0x2c, 0xf4, 0xad, 0x64, 0x1a, 0x6a, 0x0c, 0xd2, 0x71, 0x2f, 0x24, 0x14, 0xb6, 0x81, 0xd1, 0x14, 0x7a, 0x06, 0x06, 0x9f, 0x31, 0x2b, 0x3b, 0xea, 0xb0, 0x4c, 0x06, 0x55, 0xa4, 0xfe, 0xf8, 0xdd } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_hascurrentcharacard_system_boolean_ed70a233e0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xed, 0x70, 0xa2, 0x33, 0xe0, 0xbf, 0xf3, 0xad, 0x10, 0x21, 0x73, 0x91, 0xfc, 0x9d, 0xcb, 0xee } };
    const AnNativeHash contract = { { 0x8d, 0x35, 0x6b, 0x56, 0x2b, 0x66, 0x92, 0xb3, 0x83, 0xe5, 0x43, 0x73, 0x3c, 0xa5, 0x7b, 0x2c, 0xeb, 0x64, 0x6c, 0x9f, 0x47, 0x7e, 0xe5, 0x74, 0xe6, 0x7a, 0x8f, 0x96, 0x9f, 0x5d, 0x5b, 0x33 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_misc_bannerhelper_requestcurrentbannerdata_f77fb3525c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf7, 0x7f, 0xb3, 0x52, 0x5c, 0x66, 0x87, 0xec, 0x08, 0xdd, 0xd9, 0x60, 0x80, 0x79, 0x20, 0x79 } };
    const AnNativeHash contract = { { 0x05, 0x3a, 0x90, 0x22, 0x33, 0x16, 0xe4, 0xf9, 0xf6, 0xb0, 0xd8, 0x39, 0x52, 0xbb, 0x72, 0x92, 0xbe, 0xa9, 0x23, 0x1c, 0x7e, 0x2f, 0x20, 0x69, 0x1e, 0x77, 0xf6, 0x55, 0x00, 0x34, 0xaf, 0x3b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

