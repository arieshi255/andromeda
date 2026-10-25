#ifndef ANDROMEDA_FFXIV_NATIVE_006_H
#define ANDROMEDA_FFXIV_NATIVE_006_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventgposecontroller_togglemotionfreeze_system_boolean_6e36ae93c1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x6e, 0x36, 0xae, 0x93, 0xc1, 0x64, 0x97, 0x38, 0x9f, 0x62, 0xd4, 0x99, 0x6a, 0x56, 0x65, 0xb2 } };
    const AnNativeHash contract = { { 0x11, 0x34, 0x92, 0x9b, 0xe6, 0x6e, 0x9c, 0xc3, 0x8a, 0xa7, 0xb4, 0x4f, 0x04, 0xb9, 0x45, 0x2b, 0xa5, 0x56, 0x88, 0x33, 0xf5, 0xc1, 0x6a, 0xa4, 0x79, 0x4c, 0xaf, 0xc0, 0xf8, 0x33, 0x00, 0xb8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_cancelbyplayermovement_system_boolean_system_boolean_cecb24052e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xce, 0xcb, 0x24, 0x05, 0x2e, 0x60, 0xc2, 0x2d, 0x32, 0x5d, 0x4d, 0xa7, 0x03, 0xa9, 0x0d, 0x6a } };
    const AnNativeHash contract = { { 0x52, 0x30, 0x83, 0x78, 0x5a, 0x70, 0xbd, 0xf6, 0x2d, 0xc2, 0x3a, 0x79, 0x05, 0x28, 0xe7, 0x68, 0x45, 0x55, 0xe2, 0x22, 0x01, 0x66, 0x1f, 0x3f, 0xd7, 0x31, 0x87, 0x02, 0x15, 0xf0, 0x31, 0xec } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_cancelinteraction_310b3f848d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x31, 0x0b, 0x3f, 0x84, 0x8d, 0x86, 0xeb, 0xf6, 0x28, 0x0d, 0x85, 0xfd, 0xab, 0x8a, 0x92, 0xa3 } };
    const AnNativeHash contract = { { 0xc4, 0xde, 0x2f, 0x42, 0x3c, 0x0d, 0x6c, 0xb6, 0xd4, 0xc8, 0x45, 0x7d, 0x33, 0xe5, 0x23, 0x02, 0xe3, 0x23, 0x7d, 0xc0, 0x62, 0xf8, 0x55, 0x6a, 0x18, 0x41, 0x0f, 0x1c, 0x14, 0x76, 0x5a, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_dtor_system_byte__ffxivclientstructs_ffxiv_client_game_event_eventhandler_bd928eb6b2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xbd, 0x92, 0x8e, 0xb6, 0xb2, 0x41, 0x59, 0xeb, 0x7e, 0x57, 0x9c, 0x9b, 0x33, 0x5b, 0x4d, 0x0c } };
    const AnNativeHash contract = { { 0xbd, 0xd8, 0x32, 0x49, 0x6a, 0xd7, 0x10, 0x50, 0xf2, 0x26, 0x3f, 0x72, 0x91, 0x40, 0x7a, 0x8e, 0xbf, 0x18, 0xeb, 0x0e, 0x0e, 0xb9, 0xe6, 0x87, 0xfa, 0x71, 0x15, 0xba, 0x49, 0x35, 0xb4, 0x8c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_endevent_system_boolean_system_uint32_system_uint32_bfeaaf56ec(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xbf, 0xea, 0xaf, 0x56, 0xec, 0x33, 0x18, 0xe4, 0xc6, 0x39, 0x34, 0x81, 0x33, 0xd9, 0x74, 0x2e } };
    const AnNativeHash contract = { { 0x65, 0x33, 0xb6, 0x54, 0x6c, 0x31, 0x51, 0x6a, 0x45, 0x20, 0xb6, 0x5f, 0xa2, 0x41, 0x24, 0x3c, 0x14, 0xca, 0xa5, 0x5e, 0xc9, 0x93, 0x51, 0x5e, 0x16, 0x99, 0xc0, 0xf2, 0x71, 0x3c, 0x17, 0x9a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_enterevent_ffxivclientstructs_ffxiv_client_game_object_gameobject__system_byte_e3b0f08090(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xe3, 0xb0, 0xf0, 0x80, 0x90, 0x6e, 0xd1, 0xd5, 0xaf, 0x7e, 0xce, 0xc3, 0xf5, 0xda, 0xa3, 0xed } };
    const AnNativeHash contract = { { 0xbe, 0x61, 0x5e, 0x64, 0xe2, 0x21, 0x72, 0x0a, 0x5b, 0x61, 0x6b, 0xf2, 0xc2, 0x2d, 0xca, 0x5e, 0x13, 0xde, 0x71, 0xe7, 0x02, 0x0b, 0x31, 0x5a, 0x45, 0x88, 0xd0, 0x2f, 0xda, 0x0e, 0x83, 0x66 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getdescription_ffxivclientstructs_ffxiv_client_system_string_utf8string_515cc8d4b7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x51, 0x5c, 0xc8, 0xd4, 0xb7, 0x28, 0xff, 0xb5, 0x5c, 0xe9, 0xc9, 0x27, 0xab, 0x85, 0xd3, 0x44 } };
    const AnNativeHash contract = { { 0xc3, 0x35, 0x0c, 0xd4, 0x44, 0x0b, 0xae, 0xea, 0xd8, 0xed, 0x8f, 0xb3, 0x79, 0x56, 0x5b, 0xa7, 0xf0, 0x54, 0x66, 0xa2, 0x6d, 0xb4, 0xec, 0xe9, 0xe0, 0xc1, 0x85, 0x60, 0x58, 0xe3, 0x21, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getdirectortodos_ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_game_event_directortodo_cdc620da75(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xcd, 0xc6, 0x20, 0xda, 0x75, 0x59, 0xa6, 0x1d, 0x09, 0x0a, 0xdc, 0x55, 0xab, 0xd8, 0x3c, 0x71 } };
    const AnNativeHash contract = { { 0xa2, 0xab, 0x49, 0x08, 0x02, 0x2a, 0xee, 0x05, 0xe5, 0x31, 0x32, 0x57, 0x92, 0xc9, 0xc0, 0xb7, 0xe7, 0x95, 0x8d, 0xd9, 0xa6, 0x74, 0x9d, 0x08, 0xee, 0x60, 0xe2, 0x02, 0xff, 0xd0, 0x6f, 0xba } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_geteventitemid_system_uint32_acf0b23d40(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xac, 0xf0, 0xb2, 0x3d, 0x40, 0xad, 0x12, 0xb5, 0x79, 0x10, 0xc8, 0x6d, 0xac, 0xac, 0xaa, 0x26 } };
    const AnNativeHash contract = { { 0xa1, 0x03, 0x2d, 0x88, 0x33, 0xad, 0x50, 0x83, 0x9d, 0x69, 0xa4, 0x92, 0xf2, 0x7f, 0xdc, 0x43, 0xdb, 0x3f, 0xfc, 0x23, 0xc0, 0x51, 0x3f, 0x59, 0x58, 0x77, 0x78, 0x74, 0x5d, 0x20, 0xc8, 0x95 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getmassivepccontenttodos_system_int32__ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo_6357cdc396(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x63, 0x57, 0xcd, 0xc3, 0x96, 0x24, 0xce, 0x14, 0x4b, 0xd2, 0xd8, 0x79, 0xf6, 0xfb, 0x73, 0x6a } };
    const AnNativeHash contract = { { 0x03, 0x37, 0xe5, 0x1c, 0x7b, 0xe0, 0xc7, 0xa8, 0x30, 0x08, 0x5c, 0xc3, 0x3e, 0x68, 0x7e, 0x48, 0x9b, 0x71, 0xdb, 0xbd, 0xf9, 0x67, 0x04, 0xf1, 0x1d, 0x6d, 0xd0, 0x2b, 0x34, 0xa7, 0x23, 0xf1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getnameplateiconforobject_ffxivclientstructs_ffxiv_client_game_object_gameobject___system_uint32_666a64aa0f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x66, 0x6a, 0x64, 0xaa, 0x0f, 0x6e, 0x33, 0x17, 0x3d, 0x95, 0xeb, 0xdd, 0xd0, 0x2d, 0x1b, 0x04 } };
    const AnNativeHash contract = { { 0x86, 0xab, 0x9a, 0x61, 0xb6, 0x9f, 0x0e, 0xf7, 0x31, 0xc5, 0x5c, 0x44, 0xaf, 0xba, 0x64, 0xbd, 0x27, 0xd0, 0xce, 0xcc, 0xc6, 0xd1, 0x7c, 0x1d, 0x65, 0x92, 0xae, 0xa3, 0x7d, 0x91, 0xca, 0xce } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getrecommendedlevel_system_int32_bdd834f669(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xbd, 0xd8, 0x34, 0xf6, 0x69, 0xd9, 0xf6, 0x1c, 0xb5, 0x07, 0x82, 0x96, 0xc1, 0x96, 0x1c, 0x97 } };
    const AnNativeHash contract = { { 0x3f, 0x6a, 0x9d, 0x78, 0x9a, 0x91, 0xe4, 0x72, 0x48, 0x12, 0xf7, 0xee, 0xf0, 0x11, 0x3b, 0xf7, 0xfb, 0x91, 0xfe, 0xc8, 0x4a, 0x9d, 0x9e, 0x96, 0xa4, 0x60, 0xc5, 0xfa, 0xa8, 0x64, 0x99, 0x75 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_getrelieftext_ffxivclientstructs_ffxiv_client_system_string_utf8string_670a46a189(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x67, 0x0a, 0x46, 0xa1, 0x89, 0x20, 0xad, 0x2d, 0xc6, 0x4b, 0xd9, 0x2d, 0xd1, 0x24, 0x9f, 0xfa } };
    const AnNativeHash contract = { { 0xbd, 0x32, 0x67, 0x89, 0x40, 0xd6, 0xbf, 0x28, 0x23, 0xd6, 0x63, 0xa0, 0x5b, 0x84, 0x1c, 0x0a, 0x0c, 0xc0, 0xed, 0xe9, 0x4c, 0x3c, 0x2b, 0x82, 0x83, 0x75, 0x94, 0xd0, 0x20, 0x7e, 0x6c, 0x13 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_gettimeremaining_system_int32__system_int32_33957d9013(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x33, 0x95, 0x7d, 0x90, 0x13, 0x3d, 0x1e, 0xaa, 0x59, 0x07, 0x55, 0x65, 0xdb, 0xa4, 0x11, 0x42 } };
    const AnNativeHash contract = { { 0x64, 0xda, 0xe6, 0x3a, 0x52, 0x29, 0x56, 0x6e, 0xce, 0xe7, 0xf6, 0x66, 0xae, 0x88, 0x24, 0x48, 0xcd, 0x4f, 0x9c, 0xa5, 0x11, 0x19, 0x0d, 0x4a, 0x48, 0x04, 0x72, 0x63, 0x30, 0x07, 0xc0, 0x15 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_gettitle_ffxivclientstructs_ffxiv_client_system_string_utf8string_72c28d68fa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x72, 0xc2, 0x8d, 0x68, 0xfa, 0x12, 0x59, 0x74, 0x2c, 0x91, 0x82, 0x85, 0xc0, 0x66, 0x5b, 0x87 } };
    const AnNativeHash contract = { { 0xdf, 0x4d, 0x2f, 0x81, 0x9e, 0x13, 0xb3, 0x45, 0x9b, 0x50, 0x6b, 0xce, 0x6d, 0xd9, 0x98, 0x7a, 0xb1, 0x7a, 0x53, 0xea, 0xf2, 0x55, 0xee, 0x15, 0x8c, 0x19, 0x1f, 0xcb, 0xaf, 0xb3, 0x91, 0xb4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_handlemenuresult_system_int32_system_int32_2fee96bcb2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x2f, 0xee, 0x96, 0xbc, 0xb2, 0xef, 0x3d, 0xde, 0xb9, 0xd7, 0x52, 0xca, 0x8c, 0x78, 0x5e, 0x0d } };
    const AnNativeHash contract = { { 0x58, 0xc9, 0xe8, 0x7a, 0x94, 0x5d, 0x80, 0x42, 0xfc, 0xb0, 0x16, 0xb1, 0x98, 0x26, 0xea, 0xdb, 0x8d, 0x0b, 0x80, 0xe4, 0xaf, 0x6f, 0x45, 0x37, 0x20, 0x82, 0xbc, 0x04, 0x0c, 0x3f, 0xd4, 0x9e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_handlestartorendcommand_system_uint32_0833d91ae1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x08, 0x33, 0xd9, 0x1a, 0xe1, 0xf7, 0xad, 0xb4, 0xd8, 0xda, 0xcb, 0x9a, 0x3b, 0x88, 0xa6, 0x2d } };
    const AnNativeHash contract = { { 0x43, 0xb3, 0x2a, 0x35, 0x67, 0xf6, 0xb3, 0x47, 0xa9, 0xd5, 0x3d, 0x8d, 0xb8, 0x5e, 0x8a, 0xd5, 0xc0, 0x88, 0x09, 0xc4, 0x30, 0xff, 0xd0, 0x73, 0xc0, 0x20, 0xbf, 0x5d, 0xc3, 0xb4, 0xe8, 0x92 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_hastimer_system_boolean_51b405fc7c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x51, 0xb4, 0x05, 0xfc, 0x7c, 0x28, 0x43, 0x4d, 0xc5, 0xde, 0x31, 0x3e, 0xaf, 0x16, 0x98, 0x67 } };
    const AnNativeHash contract = { { 0x59, 0x03, 0x19, 0xa5, 0xa2, 0x38, 0x90, 0x43, 0x3d, 0xda, 0x01, 0xa4, 0x0a, 0xd3, 0xa2, 0x1e, 0xe8, 0xb9, 0xb5, 0x5d, 0x18, 0x6d, 0xb4, 0xdb, 0x61, 0x0d, 0x0e, 0x63, 0x50, 0x9b, 0xe9, 0x7e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_isactive_ffxivclientstructs_ffxiv_client_game_object_gameobject___system_boolean_8e175ef40d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x8e, 0x17, 0x5e, 0xf4, 0x0d, 0x66, 0x01, 0x1c, 0x2b, 0x20, 0x29, 0x48, 0xc9, 0x2b, 0xfa, 0x0e } };
    const AnNativeHash contract = { { 0xa9, 0x8c, 0x71, 0x4c, 0x20, 0x94, 0x2b, 0x35, 0xac, 0x6d, 0x0c, 0xea, 0x64, 0x68, 0xce, 0xe6, 0xb3, 0x0f, 0x68, 0x14, 0xc9, 0x67, 0x2f, 0x60, 0x09, 0x17, 0x9e, 0xdf, 0x3e, 0x20, 0x26, 0x31 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processactiontimelinecallback_ffxivclientstructs_ffxiv_client_game_character_character__system_uint16_system_uint64_5c6a22f39b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint16_t arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0x5c, 0x6a, 0x22, 0xf3, 0x9b, 0xd8, 0x7b, 0x70, 0xa6, 0xec, 0xc0, 0x94, 0x9f, 0xa4, 0x1c, 0x71 } };
    const AnNativeHash contract = { { 0x72, 0x31, 0x36, 0x5d, 0x93, 0x7a, 0x93, 0x81, 0xfb, 0xfb, 0x36, 0xc7, 0x01, 0xee, 0xf0, 0x9c, 0x20, 0x57, 0x25, 0xe1, 0xe8, 0x0a, 0x4a, 0x53, 0x83, 0xcb, 0x83, 0xba, 0xb0, 0x2e, 0x82, 0xcb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processdirectorupdate_system_uint32_efec87c4cf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xef, 0xec, 0x87, 0xc4, 0xcf, 0x61, 0x20, 0x83, 0x1b, 0xf1, 0xc3, 0x83, 0xb2, 0xaf, 0x9c, 0x37 } };
    const AnNativeHash contract = { { 0x65, 0x72, 0x9d, 0x33, 0xee, 0xf3, 0xdd, 0xd1, 0x53, 0x1b, 0xaa, 0xfd, 0x05, 0x5a, 0xbc, 0x0b, 0x9d, 0xa1, 0xf3, 0x40, 0x3f, 0xbe, 0x7a, 0xc5, 0xef, 0x0c, 0xbe, 0x78, 0xfc, 0x42, 0xd7, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processenterterritory_system_uint16_621d6a4b9c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x62, 0x1d, 0x6a, 0x4b, 0x9c, 0x04, 0xe9, 0x66, 0x65, 0x95, 0x66, 0x5a, 0x35, 0x8a, 0xbb, 0x28 } };
    const AnNativeHash contract = { { 0x9c, 0xa7, 0xa8, 0x2b, 0x0f, 0x8c, 0x5f, 0x15, 0xba, 0x1d, 0x1f, 0x12, 0x34, 0x5b, 0x63, 0x66, 0xd6, 0x47, 0xd7, 0x0b, 0x32, 0x94, 0x2e, 0x37, 0xba, 0xec, 0xf1, 0x7b, 0x18, 0xd1, 0x52, 0x15 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processeventscenetask_system_uint32__system_boolean_8802b929d9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x88, 0x02, 0xb9, 0x29, 0xd9, 0xe2, 0xa8, 0x4e, 0x9f, 0xa5, 0x7d, 0x20, 0xbf, 0xb6, 0xc0, 0x21 } };
    const AnNativeHash contract = { { 0x4b, 0x74, 0x58, 0x24, 0xc5, 0x62, 0x20, 0xfd, 0xe3, 0x19, 0x67, 0x7b, 0x76, 0x43, 0x36, 0xc7, 0xbd, 0x1c, 0x5c, 0x45, 0x88, 0x38, 0x8c, 0xc1, 0x23, 0x57, 0x3c, 0xad, 0x8e, 0xa5, 0x2d, 0xba } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processeventspecificdirectorupdate_system_uint32_system_uint32_system_uint32_system_uint32_system_uint32_7070c1bc57(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, uint32_t arg2, uint32_t arg3, uint32_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    arguments[4] = andromeda_ffxiv_pack_u32(arg4);
    const AnNativeBindingId binding = { { 0x70, 0x70, 0xc1, 0xbc, 0x57, 0xbf, 0x40, 0xdb, 0xac, 0xdc, 0xd2, 0x49, 0x19, 0x43, 0x38, 0xbc } };
    const AnNativeHash contract = { { 0x4b, 0xb9, 0xe0, 0x2c, 0x98, 0x0f, 0x3d, 0x5a, 0xe6, 0xe0, 0xb0, 0x6a, 0x79, 0x11, 0x5d, 0xa3, 0x74, 0x5d, 0x36, 0x0e, 0x24, 0x38, 0xda, 0x95, 0xda, 0xaf, 0x93, 0xbe, 0xd4, 0x4e, 0x3f, 0xa7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processformatstringcallback_system_boolean_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64_4e1e91c718(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeAddress arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0x4e, 0x1e, 0x91, 0xc7, 0x18, 0x0b, 0x38, 0xab, 0x39, 0xd7, 0x7d, 0x42, 0xf3, 0x48, 0x5c, 0xda } };
    const AnNativeHash contract = { { 0xfb, 0x60, 0x8d, 0xe6, 0xf6, 0x73, 0xe7, 0x1f, 0xe8, 0xaa, 0xd8, 0xce, 0x91, 0xa9, 0xbd, 0x01, 0x00, 0xb0, 0x0d, 0x29, 0xe6, 0x70, 0x1c, 0x97, 0x28, 0xaf, 0x70, 0xab, 0xa7, 0x13, 0xdb, 0x1e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_processyield_system_int16_system_byte_system_int32__system_byte_6e29494453(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, uint8_t arg1, AnNativeAddress arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0x6e, 0x29, 0x49, 0x44, 0x53, 0x36, 0xd7, 0x69, 0xc8, 0x53, 0x78, 0x1e, 0x31, 0x0b, 0x5a, 0x48 } };
    const AnNativeHash contract = { { 0xf6, 0xe1, 0x59, 0x0c, 0x0f, 0xc5, 0x33, 0x48, 0xa8, 0x71, 0x90, 0xbf, 0x08, 0x33, 0x8e, 0xb3, 0xee, 0x5f, 0x9e, 0x58, 0x58, 0xc3, 0xbf, 0x20, 0xc9, 0x68, 0x13, 0x3d, 0x27, 0xb8, 0xf3, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_queueactiontimelinecallback_ffxivclientstructs_ffxiv_client_game_character_character__system_uint16_system_uint64__system_boolean_d3ba786902(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint16_t arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0xd3, 0xba, 0x78, 0x69, 0x02, 0x2b, 0x98, 0xe4, 0xa4, 0x3d, 0x85, 0x30, 0x23, 0x0a, 0xd1, 0x90 } };
    const AnNativeHash contract = { { 0x1d, 0xa9, 0x2f, 0xad, 0x67, 0x30, 0xe7, 0xf9, 0x03, 0x71, 0x1e, 0xbc, 0x48, 0xe9, 0x32, 0x1e, 0x75, 0x48, 0xe8, 0x4b, 0xe9, 0xfa, 0xa6, 0xa0, 0xff, 0x4a, 0x07, 0x16, 0x3c, 0xdc, 0x35, 0xf5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_queueformatstringcallback_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_std_stddeque_ffxivclientstructs_ffxiv_component_text_textparameter___system_uint64__system_boolean_503c244805(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0x50, 0x3c, 0x24, 0x48, 0x05, 0x2b, 0x86, 0x7d, 0x54, 0x9d, 0x65, 0xa0, 0x05, 0x83, 0xd3, 0x79 } };
    const AnNativeHash contract = { { 0x4c, 0x32, 0x4c, 0x19, 0x23, 0x64, 0xc6, 0x33, 0xfb, 0x83, 0x04, 0xcb, 0x6d, 0x2d, 0xb5, 0xeb, 0xb0, 0x32, 0x91, 0xbb, 0xfc, 0x37, 0xe9, 0x23, 0xe7, 0x2a, 0x0a, 0x47, 0xe6, 0x97, 0x37, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_resetstate_ffxivclientstructs_ffxiv_client_game_object_gameobject_c8a3b79400(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xc8, 0xa3, 0xb7, 0x94, 0x00, 0xed, 0x26, 0xf5, 0xd8, 0xb4, 0xb4, 0xff, 0x98, 0xdf, 0x16, 0x98 } };
    const AnNativeHash contract = { { 0x6d, 0xa3, 0x42, 0xd0, 0x13, 0xd9, 0x9d, 0x15, 0xd1, 0x10, 0xb5, 0x55, 0x9a, 0x6a, 0xb6, 0xbb, 0x75, 0xed, 0x34, 0xf5, 0x68, 0xd9, 0x4f, 0x9d, 0x56, 0xe2, 0x6a, 0xb2, 0xf6, 0x8e, 0x58, 0xba } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_shoulddismissornament_system_boolean_e0f9f5a3c8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe0, 0xf9, 0xf5, 0xa3, 0xc8, 0xf2, 0x20, 0x16, 0x9e, 0x4a, 0x8d, 0xa4, 0x9b, 0xde, 0xf9, 0x13 } };
    const AnNativeHash contract = { { 0x34, 0xef, 0xf9, 0x13, 0x58, 0x0c, 0x95, 0xb2, 0xff, 0xac, 0x47, 0xb2, 0x8c, 0x38, 0x64, 0x0f, 0x01, 0x14, 0xed, 0x96, 0x54, 0x16, 0x7b, 0x0f, 0x92, 0x71, 0x44, 0x0d, 0xbc, 0xeb, 0x50, 0x14 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_updatesharedtimelinestate_ffxivclientstructs_ffxiv_client_game_object_gameobject__system_uint16_system_uint16_system_uint64_c9dbb07b15(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint16_t arg1, uint16_t arg2, uint64_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    const AnNativeBindingId binding = { { 0xc9, 0xdb, 0xb0, 0x7b, 0x15, 0x0c, 0x95, 0x07, 0x20, 0x0b, 0x72, 0xa1, 0xd9, 0xed, 0x43, 0xc1 } };
    const AnNativeHash contract = { { 0x9b, 0x6e, 0x1b, 0x60, 0x92, 0x64, 0xab, 0x1b, 0x01, 0x03, 0xe5, 0x34, 0x87, 0x99, 0xec, 0x9d, 0x22, 0xd6, 0x6e, 0x86, 0x4c, 0x19, 0x14, 0xf7, 0x55, 0x93, 0x38, 0x07, 0xca, 0xc4, 0xd8, 0x9f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_updatetargetablestatus_314a910ece(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x31, 0x4a, 0x91, 0x0e, 0xce, 0x0d, 0x7d, 0x66, 0xf2, 0x43, 0x55, 0x65, 0x2e, 0x79, 0xa3, 0x69 } };
    const AnNativeHash contract = { { 0xbd, 0x37, 0x09, 0x61, 0x38, 0x50, 0xd8, 0xa7, 0xfe, 0x51, 0x2a, 0x17, 0xcb, 0x40, 0x52, 0x46, 0x2b, 0x76, 0x49, 0xe0, 0xaf, 0x0d, 0xa4, 0xd4, 0x4b, 0x93, 0x46, 0x0e, 0x72, 0x13, 0xa2, 0x6d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

