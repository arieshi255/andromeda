#ifndef ANDROMEDA_FFXIV_NATIVE_000_H
#define ANDROMEDA_FFXIV_NATIVE_000_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbyrequestcallback_dtor_system_byte__ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbyrequestcallback_d008b05ce9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xd0, 0x08, 0xb0, 0x5c, 0xe9, 0x03, 0xa5, 0x3f, 0x98, 0x88, 0x5b, 0x03, 0x4f, 0xfe, 0x9e, 0x3b } };
    const AnNativeHash contract = { { 0x38, 0x28, 0x9a, 0x96, 0xd4, 0xce, 0xe7, 0xe7, 0x97, 0x1d, 0xcb, 0xeb, 0x0c, 0x0d, 0xee, 0x82, 0x66, 0x43, 0xc6, 0xe1, 0x5b, 0x8e, 0x0a, 0x5d, 0x92, 0x73, 0x91, 0x79, 0x96, 0x1f, 0x44, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbyrequestcallback_reporterror_ffxivclientstructs_ffxiv_application_network_lobbyclient_lobbystatuscode_a03f77a815(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa0, 0x3f, 0x77, 0xa8, 0x15, 0xe1, 0xed, 0x85, 0x7b, 0xe5, 0xe9, 0xe7, 0xfc, 0x8d, 0xf8, 0xe2 } };
    const AnNativeHash contract = { { 0xa9, 0xa7, 0xad, 0x64, 0x51, 0x8f, 0x5d, 0x70, 0xe8, 0xd2, 0x70, 0x20, 0x3e, 0xa3, 0xba, 0xa7, 0x5b, 0x16, 0xf0, 0x20, 0x7b, 0x63, 0x6e, 0x9d, 0x53, 0xf8, 0xa6, 0xf0, 0x65, 0x0f, 0x66, 0x5e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_logoutcallbackinterface_onlogout_ffxivclientstructs_ffxiv_application_network_logoutcallbackinterface_logoutparams_aaf5ef3508(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xaa, 0xf5, 0xef, 0x35, 0x08, 0x94, 0xaf, 0xa7, 0x0a, 0x2b, 0xd8, 0x42, 0x62, 0x98, 0xed, 0xd5 } };
    const AnNativeHash contract = { { 0xf1, 0xff, 0x1d, 0x93, 0x77, 0x67, 0xd4, 0xf2, 0xfe, 0xbf, 0x16, 0x8a, 0x45, 0x7e, 0xe6, 0x15, 0x39, 0xfa, 0x7b, 0x79, 0xaa, 0xd7, 0xa0, 0xde, 0xdd, 0x79, 0x7b, 0x0a, 0xdb, 0x34, 0xce, 0x37 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zoneclient_sendpacket_system_intptr_system_uint32_system_uint32_system_boolean__system_boolean_e518dca0fd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, uint32_t arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0xe5, 0x18, 0xdc, 0xa0, 0xfd, 0x1c, 0x04, 0xe8, 0x68, 0x5a, 0xd2, 0x63, 0x28, 0x22, 0x0e, 0x95 } };
    const AnNativeHash contract = { { 0xfc, 0x77, 0x2b, 0xaf, 0xc6, 0xc9, 0x44, 0xc1, 0xbf, 0x33, 0x02, 0x39, 0xe1, 0x78, 0xdd, 0xf7, 0x0d, 0x7e, 0x2b, 0x97, 0x92, 0xef, 0x2c, 0x7f, 0x11, 0xbc, 0x4e, 0x1c, 0xab, 0x7b, 0x07, 0xee } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_application_network_zonelogincallbackinterface_onzonelogin_1db594fa2b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x1d, 0xb5, 0x94, 0xfa, 0x2b, 0x27, 0xb5, 0xd7, 0x4b, 0xf8, 0x1d, 0x0d, 0x0c, 0xb1, 0x25, 0xf4 } };
    const AnNativeHash contract = { { 0x9a, 0xce, 0x28, 0x7b, 0x0b, 0x6a, 0x34, 0xa5, 0xfb, 0x37, 0x32, 0xbb, 0xfc, 0xe9, 0xaa, 0x3c, 0x6c, 0xd3, 0x91, 0x70, 0x00, 0x16, 0x2c, 0x37, 0x1f, 0xd8, 0xa0, 0xc0, 0x4c, 0x91, 0x6e, 0x65 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_assignbluemageactiontoslot_system_int32_system_uint32_a63edad403(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xa6, 0x3e, 0xda, 0xd4, 0x03, 0x60, 0x2c, 0x43, 0x40, 0xf5, 0x35, 0x97, 0x82, 0x8f, 0xc0, 0xa2 } };
    const AnNativeHash contract = { { 0x34, 0xc1, 0xf0, 0x71, 0x82, 0x62, 0xbb, 0x9c, 0x20, 0x34, 0x57, 0x74, 0x00, 0xfa, 0x7f, 0x90, 0x3c, 0xcc, 0x3f, 0xda, 0xbf, 0x9f, 0x84, 0x57, 0xe0, 0xc9, 0x51, 0x3e, 0x77, 0x08, 0x26, 0xee } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_autofacetargetposition_system_numerics_vector3__system_uint64_188bb0d426(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    const AnNativeBindingId binding = { { 0x18, 0x8b, 0xb0, 0xd4, 0x26, 0x5d, 0x61, 0xcd, 0x37, 0x15, 0xf9, 0xfc, 0x02, 0x05, 0xef, 0xbb } };
    const AnNativeHash contract = { { 0x11, 0xc8, 0x97, 0x79, 0x34, 0x65, 0xbf, 0x7e, 0x97, 0x88, 0x52, 0xf3, 0x80, 0x42, 0x5b, 0x17, 0xce, 0x67, 0xe4, 0x99, 0x8b, 0x54, 0xca, 0xb2, 0xda, 0x29, 0xe7, 0x6c, 0xb2, 0x11, 0xa2, 0x1a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_canuseactionontarget_system_uint32_ffxivclientstructs_ffxiv_client_game_object_gameobject___system_boolean_f8d74cc5fc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xf8, 0xd7, 0x4c, 0xc5, 0xfc, 0x2f, 0x9d, 0xe0, 0xd3, 0xf2, 0x5c, 0xb5, 0x90, 0xa3, 0xd3, 0xf9 } };
    const AnNativeHash contract = { { 0x91, 0xa4, 0xea, 0xb7, 0xb7, 0xd9, 0x75, 0x0f, 0x80, 0x6a, 0x6e, 0xfb, 0x57, 0x06, 0x09, 0x0d, 0x33, 0x41, 0x4b, 0x5c, 0x53, 0x6d, 0x39, 0x87, 0x37, 0x41, 0x72, 0x45, 0x51, 0xbf, 0x12, 0xd5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getactioninrangeorlos_system_uint32_ffxivclientstructs_ffxiv_client_game_object_gameobject__ffxivclientstructs_ffxiv_client_game_object_gameobject___system_uint32_35af922e13(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x35, 0xaf, 0x92, 0x2e, 0x13, 0x2c, 0x70, 0x8b, 0x9e, 0xcc, 0xb1, 0xd0, 0x52, 0x51, 0x23, 0xab } };
    const AnNativeHash contract = { { 0xb2, 0x62, 0x63, 0xc2, 0xc1, 0xae, 0x2e, 0x66, 0x03, 0x92, 0x0d, 0x3c, 0x80, 0xc1, 0x3c, 0xcc, 0x8e, 0xe0, 0x5d, 0xc4, 0xf3, 0x23, 0x4a, 0xf2, 0x7d, 0x33, 0x75, 0xf6, 0xae, 0x02, 0xd7, 0xc1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getactionrange_system_uint32__system_single_c47af653cb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xc4, 0x7a, 0xf6, 0x53, 0xcb, 0xea, 0xf8, 0xf5, 0x58, 0x1c, 0x3a, 0x0a, 0x16, 0x8e, 0x36, 0xb6 } };
    const AnNativeHash contract = { { 0xed, 0x56, 0xe5, 0x52, 0x0e, 0x2b, 0xbc, 0xa8, 0xcd, 0x0d, 0xe4, 0x81, 0x19, 0x1a, 0xdb, 0x16, 0x6b, 0xfe, 0x1d, 0x86, 0x36, 0x77, 0x73, 0x39, 0x07, 0x7c, 0x52, 0x9c, 0x36, 0x76, 0x4a, 0x85 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getactivebluemageactioninslot_system_int32__system_uint32_e42761e8d1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xe4, 0x27, 0x61, 0xe8, 0xd1, 0x8e, 0x2f, 0x9a, 0xef, 0xa7, 0xe6, 0x59, 0xa6, 0xda, 0x2c, 0x2d } };
    const AnNativeHash contract = { { 0xa8, 0x8a, 0x29, 0x6f, 0x76, 0xe8, 0x92, 0x56, 0x63, 0xa1, 0x31, 0xd3, 0xc1, 0x82, 0x35, 0x08, 0xb9, 0x79, 0x16, 0xee, 0xcc, 0xbb, 0x5c, 0x72, 0x25, 0x68, 0x80, 0xcd, 0x6b, 0x0a, 0xe0, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getadjustedactionid_system_uint32__system_uint32_21fb2f3969(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x21, 0xfb, 0x2f, 0x39, 0x69, 0xfd, 0xcf, 0x3a, 0x74, 0xc4, 0x3f, 0xab, 0xce, 0x25, 0x8e, 0xeb } };
    const AnNativeHash contract = { { 0xa0, 0x04, 0x49, 0x85, 0xff, 0xbd, 0x70, 0x6e, 0xc8, 0x49, 0x8f, 0x0a, 0xac, 0x65, 0x5e, 0x34, 0x36, 0x9e, 0xd5, 0xb6, 0x1b, 0x25, 0x0d, 0x3c, 0x63, 0x49, 0x04, 0xf9, 0xcf, 0x00, 0x3e, 0x7a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getcurrentcharges_system_uint32__system_uint32_a60f1f51f7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xa6, 0x0f, 0x1f, 0x51, 0xf7, 0xe2, 0x09, 0x47, 0xd1, 0xa2, 0x08, 0x39, 0x04, 0x55, 0x36, 0x3f } };
    const AnNativeHash contract = { { 0xf7, 0x23, 0x23, 0x17, 0x02, 0x67, 0x2b, 0x67, 0x1e, 0x55, 0xd5, 0xff, 0x28, 0x9d, 0xda, 0x89, 0xd6, 0x43, 0x8a, 0x8a, 0xf1, 0xcd, 0xb4, 0x0e, 0x25, 0x07, 0xb5, 0x2e, 0xc6, 0xec, 0x07, 0x36 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getextraparamforsummonaction_system_uint32__system_byte_6f18dc62b6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x6f, 0x18, 0xdc, 0x62, 0xb6, 0x2a, 0xc1, 0x07, 0x24, 0xf0, 0x51, 0x5f, 0x16, 0x7f, 0xdd, 0xbe } };
    const AnNativeHash contract = { { 0xf8, 0xe9, 0x87, 0x2e, 0xe9, 0x73, 0x60, 0x06, 0xb1, 0xfc, 0xf0, 0x7c, 0x8c, 0xa7, 0x62, 0xb4, 0x54, 0xd0, 0x78, 0xa5, 0x93, 0x6f, 0xa3, 0x6f, 0xba, 0xb0, 0x12, 0x1b, 0xa2, 0x92, 0xf8, 0x89 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getgroundpositionforcursor_system_numerics_vector3___system_boolean_18a1aebae5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x18, 0xa1, 0xae, 0xba, 0xe5, 0x62, 0x7f, 0xe8, 0xd9, 0x5d, 0x8e, 0xa8, 0x9c, 0xd5, 0xdd, 0x73 } };
    const AnNativeHash contract = { { 0x89, 0x2a, 0x56, 0x25, 0x14, 0x44, 0xea, 0x5c, 0xea, 0xca, 0x26, 0xa3, 0x8b, 0xb0, 0xdc, 0xca, 0x11, 0x3d, 0xa6, 0x61, 0x19, 0xb6, 0x1b, 0xf3, 0x94, 0x1e, 0xdc, 0xa3, 0x3d, 0x22, 0xa8, 0x14 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getmaxcharges_system_uint32_system_uint32__system_uint16_878755d64d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x87, 0x87, 0x55, 0xd6, 0x4d, 0x41, 0x46, 0xd3, 0x0f, 0x39, 0x0f, 0xaa, 0x7d, 0x98, 0x01, 0x3c } };
    const AnNativeHash contract = { { 0x60, 0x06, 0xee, 0xf2, 0x44, 0xc8, 0x51, 0xb3, 0x5b, 0x00, 0x27, 0x0f, 0xff, 0x07, 0x30, 0xcf, 0xd4, 0xac, 0x1e, 0x96, 0x46, 0x08, 0x6b, 0xfc, 0xf1, 0x4c, 0x81, 0x78, 0x1a, 0xb3, 0xf8, 0x66 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getrecastgroup_system_int32_system_uint32__system_int32_7102db5aa3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x71, 0x02, 0xdb, 0x5a, 0xa3, 0x17, 0x5e, 0x94, 0xb2, 0x22, 0x54, 0x54, 0x27, 0x9d, 0x51, 0x81 } };
    const AnNativeHash contract = { { 0x23, 0x3b, 0xce, 0x71, 0x8c, 0x00, 0x1d, 0xc0, 0xc8, 0xb3, 0xaf, 0x03, 0xc5, 0x9a, 0xd7, 0xc7, 0x89, 0x31, 0xb0, 0xb2, 0xd1, 0x3b, 0x11, 0xaf, 0x6b, 0x41, 0x30, 0xe6, 0xb8, 0x0a, 0x11, 0x9a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getrecastgroupdetail_system_int32__ffxivclientstructs_ffxiv_client_game_recastdetail_21be38c63a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x21, 0xbe, 0x38, 0xc6, 0x3a, 0x60, 0x28, 0xf5, 0x77, 0x97, 0xc4, 0x8b, 0xec, 0x3c, 0x63, 0x86 } };
    const AnNativeHash contract = { { 0xcc, 0xf8, 0xd9, 0x4c, 0xe9, 0x1c, 0x7e, 0x29, 0x5a, 0x8e, 0x8f, 0x40, 0x4e, 0x90, 0xb1, 0x1f, 0x30, 0xd8, 0xc4, 0x8d, 0xc3, 0xbf, 0x49, 0x20, 0x00, 0xbd, 0xf5, 0xae, 0x86, 0xa2, 0x4a, 0xd9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_getrecasttimeforgroup_system_int32__system_single_096e20ee48(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x09, 0x6e, 0x20, 0xee, 0x48, 0xb8, 0xa0, 0x97, 0x67, 0x30, 0x6a, 0x7d, 0x7d, 0x88, 0x23, 0x0a } };
    const AnNativeHash contract = { { 0x8d, 0xdc, 0x15, 0x76, 0x7e, 0x4a, 0xce, 0x47, 0xd5, 0x19, 0xf8, 0xfc, 0x54, 0x19, 0x93, 0x65, 0x52, 0xee, 0x75, 0x47, 0x12, 0xa8, 0xb1, 0x1d, 0xdc, 0x2c, 0xf7, 0xf8, 0x25, 0x74, 0x27, 0x29 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_instance_ffxivclientstructs_ffxiv_client_game_actionmanager_e7c41fa3bc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe7, 0xc4, 0x1f, 0xa3, 0xbc, 0xea, 0x9f, 0x36, 0x78, 0x5d, 0x88, 0x63, 0x41, 0x3b, 0xfd, 0xa2 } };
    const AnNativeHash contract = { { 0x39, 0x84, 0xc5, 0xc3, 0x48, 0x13, 0x94, 0xca, 0x73, 0xc2, 0xd6, 0xbd, 0x9f, 0xbc, 0x8b, 0x18, 0x27, 0x95, 0x26, 0x11, 0xf8, 0xd6, 0x84, 0x97, 0xca, 0x32, 0x7e, 0x16, 0xf3, 0x7d, 0xb0, 0x81 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_oncastcancelled_f9ab032d70(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf9, 0xab, 0x03, 0x2d, 0x70, 0x1c, 0x30, 0x45, 0xa1, 0xa3, 0x20, 0xba, 0xd6, 0x8e, 0x6a, 0x22 } };
    const AnNativeHash contract = { { 0xda, 0x85, 0xfc, 0x2a, 0x37, 0x5a, 0x9b, 0x20, 0x62, 0x79, 0x3c, 0xc3, 0x66, 0xd1, 0x43, 0xcf, 0xa8, 0x19, 0x95, 0xe7, 0xfc, 0xcb, 0x01, 0xdc, 0xc2, 0xb6, 0x8d, 0x87, 0x8b, 0xca, 0xc8, 0x3a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_setbluemageactions_system_uint32___system_boolean_886fbbd075(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x88, 0x6f, 0xbb, 0xd0, 0x75, 0x61, 0x9f, 0x29, 0xda, 0x11, 0x06, 0x5a, 0x5a, 0x8e, 0xde, 0xe2 } };
    const AnNativeHash contract = { { 0xff, 0x1c, 0x8e, 0xde, 0x84, 0x65, 0x88, 0x59, 0x23, 0x54, 0x5e, 0x19, 0xd9, 0xb8, 0xdc, 0xa2, 0xa6, 0x16, 0xfa, 0xbc, 0x85, 0xfe, 0xb1, 0x1e, 0xfa, 0x99, 0x43, 0x24, 0xde, 0x26, 0x72, 0x00 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_swapbluemageactionslots_system_int32_system_int32_224cc8cd94(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x22, 0x4c, 0xc8, 0xcd, 0x94, 0xb4, 0x8d, 0x18, 0x2f, 0xab, 0xf3, 0x1a, 0xcc, 0x31, 0xe6, 0xa6 } };
    const AnNativeHash contract = { { 0xa4, 0xf4, 0xe0, 0x14, 0xf7, 0x32, 0x26, 0x35, 0x1c, 0xd0, 0xd7, 0xfe, 0x36, 0xe8, 0xca, 0xc6, 0xd6, 0x5c, 0xa2, 0x1f, 0x84, 0x76, 0xeb, 0x36, 0xa8, 0x4b, 0xc5, 0x7d, 0x71, 0xcf, 0x63, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_actionmanager_update_0a56668531(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0a, 0x56, 0x66, 0x85, 0x31, 0x47, 0x56, 0x2e, 0xa7, 0x5e, 0xa0, 0xd6, 0x2c, 0x9f, 0xdf, 0xf4 } };
    const AnNativeHash contract = { { 0x9a, 0xf2, 0x6d, 0x85, 0x99, 0x52, 0xcd, 0x72, 0x9e, 0x5d, 0xae, 0x84, 0x71, 0xae, 0x8f, 0x54, 0x7e, 0x4f, 0xab, 0x22, 0x75, 0xe2, 0x93, 0x9b, 0x3e, 0x5f, 0x87, 0x37, 0x9f, 0xa6, 0x94, 0x44 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_bgmsystem_instance_ffxivclientstructs_ffxiv_client_game_bgmsystem_904ac17538(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x90, 0x4a, 0xc1, 0x75, 0x38, 0x39, 0xe0, 0x41, 0xb5, 0x58, 0x6b, 0x95, 0x4a, 0x1a, 0xad, 0xb3 } };
    const AnNativeHash contract = { { 0x7b, 0xa2, 0x24, 0xce, 0xf5, 0x71, 0x45, 0xdf, 0xb1, 0xeb, 0x44, 0x16, 0x9e, 0x3a, 0x39, 0x08, 0x57, 0x71, 0x4e, 0x27, 0xd7, 0xce, 0xdc, 0xfa, 0xd4, 0xeb, 0x80, 0xb0, 0x36, 0x5d, 0x62, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_bgmsystem_resetbgm_system_uint32_d10e471dee(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xd1, 0x0e, 0x47, 0x1d, 0xee, 0x15, 0x5d, 0x31, 0x4f, 0xec, 0x8a, 0xa3, 0xf9, 0x67, 0x5e, 0x24 } };
    const AnNativeHash contract = { { 0x50, 0x3f, 0xa8, 0xbe, 0x95, 0x54, 0x11, 0xea, 0xd3, 0x80, 0x16, 0x71, 0x8f, 0x97, 0x3b, 0x08, 0xdc, 0x2d, 0xb7, 0x09, 0xd0, 0xf2, 0xba, 0x82, 0xd9, 0xf7, 0xf0, 0xd4, 0xa2, 0x21, 0xb9, 0x3a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_bgmsystem_setbgm_system_uint16_system_uint32_system_byte_system_boolean_system_uint32_system_uint32_system_uint32_system_byte_system_byte_system_single_0c0ebad8b7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint32_t arg1, uint8_t arg2, uint8_t arg3, uint32_t arg4, uint32_t arg5, uint32_t arg6, uint8_t arg7, uint8_t arg8, float arg9, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[10];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u32(arg4);
    arguments[5] = andromeda_ffxiv_pack_u32(arg5);
    arguments[6] = andromeda_ffxiv_pack_u32(arg6);
    arguments[7] = andromeda_ffxiv_pack_u8(arg7);
    arguments[8] = andromeda_ffxiv_pack_u8(arg8);
    arguments[9] = andromeda_ffxiv_pack_f32(arg9);
    const AnNativeBindingId binding = { { 0x0c, 0x0e, 0xba, 0xd8, 0xb7, 0xc6, 0x68, 0x76, 0xc5, 0x56, 0x35, 0xfa, 0xa2, 0xe4, 0xda, 0x84 } };
    const AnNativeHash contract = { { 0x97, 0x62, 0xad, 0xbb, 0xa5, 0xa6, 0x61, 0xcf, 0x57, 0xa2, 0x66, 0x90, 0xcb, 0xfc, 0xa0, 0x6b, 0x03, 0x56, 0xda, 0xf5, 0xe7, 0x1c, 0x35, 0x09, 0xc1, 0x0d, 0x56, 0x0f, 0xd6, 0x39, 0x58, 0xb2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 10, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_battlelog_addlogmessage_system_uint32_ffxivclientstructs_ffxiv_client_game_character_battlechara__system_int32_system_int32_system_int32_system_int32_system_single_2535b25e6f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, int32_t arg2, int32_t arg3, int32_t arg4, int32_t arg5, float arg6, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[7];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    arguments[5] = andromeda_ffxiv_pack_i32(arg5);
    arguments[6] = andromeda_ffxiv_pack_f32(arg6);
    const AnNativeBindingId binding = { { 0x25, 0x35, 0xb2, 0x5e, 0x6f, 0xe5, 0xf9, 0x9f, 0x8a, 0xc6, 0xf0, 0x79, 0x86, 0x5b, 0xe1, 0xb6 } };
    const AnNativeHash contract = { { 0x57, 0x99, 0x9c, 0x1d, 0x7e, 0x21, 0xdd, 0x45, 0xae, 0xcd, 0x52, 0x5a, 0xb8, 0xc9, 0x4d, 0x48, 0x9f, 0xe8, 0x33, 0x92, 0x76, 0x41, 0xd8, 0x7e, 0xc5, 0x05, 0x36, 0x63, 0x03, 0xd9, 0xcd, 0x8e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 7, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_battlelog_addlogmessage3params_system_uint32_ffxivclientstructs_ffxiv_client_game_character_battlechara__system_int32_system_int32_system_int32_system_single_7d0afdafd9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, int32_t arg2, int32_t arg3, int32_t arg4, float arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    arguments[5] = andromeda_ffxiv_pack_f32(arg5);
    const AnNativeBindingId binding = { { 0x7d, 0x0a, 0xfd, 0xaf, 0xd9, 0xa5, 0x86, 0x8e, 0xbf, 0x04, 0x5b, 0x25, 0x4b, 0x91, 0xad, 0x83 } };
    const AnNativeHash contract = { { 0x6a, 0x5c, 0x02, 0xa4, 0x2d, 0x7c, 0xa1, 0x26, 0x39, 0xb5, 0x9e, 0xe4, 0x5c, 0x8e, 0x99, 0x03, 0xea, 0xcf, 0x94, 0x92, 0x38, 0xa0, 0x05, 0x63, 0xe5, 0x44, 0x8b, 0xa1, 0xf0, 0x29, 0x13, 0xc6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_battlelog_addtoscreenlogwithlogmessageid_ffxivclientstructs_ffxiv_client_game_character_battlechara__ffxivclientstructs_ffxiv_client_game_character_battlechara__system_int32_system_byte_system_uint32_system_int32_system_int32_system_int32_b4db93c8d1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int32_t arg2, uint8_t arg3, uint32_t arg4, int32_t arg5, int32_t arg6, int32_t arg7, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[8];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u32(arg4);
    arguments[5] = andromeda_ffxiv_pack_i32(arg5);
    arguments[6] = andromeda_ffxiv_pack_i32(arg6);
    arguments[7] = andromeda_ffxiv_pack_i32(arg7);
    const AnNativeBindingId binding = { { 0xb4, 0xdb, 0x93, 0xc8, 0xd1, 0xea, 0xc8, 0x09, 0x38, 0xf7, 0xa3, 0x40, 0x4d, 0x81, 0xe9, 0x37 } };
    const AnNativeHash contract = { { 0xfa, 0xb9, 0x02, 0xec, 0xbf, 0x17, 0xa9, 0xca, 0x0c, 0x17, 0xf8, 0xa1, 0x83, 0x81, 0x4a, 0x91, 0x03, 0x6c, 0x24, 0xfd, 0x03, 0xff, 0xd1, 0xab, 0xd1, 0x94, 0xea, 0x17, 0x81, 0xb9, 0xd9, 0xd7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 8, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_battlelog_addtoscreenlogwithscreenlogkind_ffxivclientstructs_ffxiv_client_game_character_battlechara__ffxivclientstructs_ffxiv_client_game_character_battlechara__system_int32_system_byte_system_byte_system_uint32_system_int32_system_int32_system_int32_b037f005f6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int32_t arg2, uint8_t arg3, uint8_t arg4, uint32_t arg5, int32_t arg6, int32_t arg7, int32_t arg8, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[9];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    arguments[5] = andromeda_ffxiv_pack_u32(arg5);
    arguments[6] = andromeda_ffxiv_pack_i32(arg6);
    arguments[7] = andromeda_ffxiv_pack_i32(arg7);
    arguments[8] = andromeda_ffxiv_pack_i32(arg8);
    const AnNativeBindingId binding = { { 0xb0, 0x37, 0xf0, 0x05, 0xf6, 0xc6, 0xba, 0xdc, 0x39, 0xbb, 0x2e, 0x66, 0x1b, 0xbf, 0x7c, 0x85 } };
    const AnNativeHash contract = { { 0xa2, 0x53, 0x83, 0x71, 0xeb, 0x5a, 0xf3, 0xe6, 0xdf, 0x59, 0x4b, 0x00, 0xf6, 0xbc, 0xdb, 0x25, 0xe7, 0xd9, 0x12, 0x70, 0x74, 0x58, 0x15, 0x41, 0x87, 0x7b, 0x52, 0xf0, 0xde, 0x00, 0x8a, 0x47 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 9, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_csbonusmanager_instance_ffxivclientstructs_ffxiv_client_game_csbonusmanager_1fa4a3b55d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x1f, 0xa4, 0xa3, 0xb5, 0x5d, 0xcf, 0x82, 0x44, 0xe5, 0x5a, 0x6f, 0x71, 0xea, 0x07, 0x6a, 0x4e } };
    const AnNativeHash contract = { { 0xf1, 0x75, 0x2b, 0xf0, 0x77, 0xf7, 0x21, 0xaa, 0x6f, 0x79, 0xc2, 0x03, 0x4a, 0x79, 0x7a, 0xca, 0xb1, 0xae, 0x18, 0x52, 0x66, 0x61, 0xec, 0x8e, 0x9d, 0x33, 0x86, 0xfa, 0x0c, 0x08, 0x94, 0xdb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

