#ifndef ANDROMEDA_FFXIV_NATIVE_007_H
#define ANDROMEDA_FFXIV_NATIVE_007_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandler_updatetimelinesbybitmask_ffxivclientstructs_ffxiv_client_game_object_gameobject__system_uint32_system_uint32_system_uint64_a3fd457ab0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, uint32_t arg2, uint64_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    const AnNativeBindingId binding = { { 0xa3, 0xfd, 0x45, 0x7a, 0xb0, 0xc0, 0xd8, 0xbd, 0xba, 0x59, 0x24, 0x23, 0x17, 0x43, 0xb5, 0x14 } };
    const AnNativeHash contract = { { 0xff, 0x74, 0x06, 0x78, 0xe1, 0x3d, 0xe4, 0x72, 0xb4, 0x34, 0x71, 0x6a, 0xa2, 0xfa, 0xd1, 0x75, 0x1f, 0xf7, 0x58, 0xb6, 0xb7, 0x31, 0x54, 0x14, 0xf2, 0x08, 0x69, 0x0f, 0x95, 0xc8, 0xdf, 0x57 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventhandlerselector_instance_ffxivclientstructs_ffxiv_client_game_event_eventhandlerselector_0cddee80ba(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0c, 0xdd, 0xee, 0x80, 0xba, 0x80, 0xe9, 0xa8, 0xb7, 0x32, 0xfa, 0xb3, 0x5e, 0x83, 0x12, 0x6f } };
    const AnNativeHash contract = { { 0xd9, 0xf2, 0xb3, 0x1a, 0x54, 0xa2, 0x58, 0x28, 0x0b, 0x19, 0xb7, 0x70, 0x68, 0x6b, 0xbb, 0x7a, 0xba, 0x15, 0x0c, 0xdf, 0xc6, 0xce, 0x2f, 0x75, 0x17, 0x7b, 0xc5, 0x6e, 0x46, 0xb4, 0xa8, 0xdf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventscenemoduletaskmanager_addgroupposetask_ffxivclientstructs_ffxiv_client_game_event_eventscenetaskinterface_a1943b5c9d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa1, 0x94, 0x3b, 0x5c, 0x9d, 0x1c, 0xd4, 0x01, 0xcb, 0x1d, 0x94, 0x54, 0x54, 0x0e, 0x2d, 0x1c } };
    const AnNativeHash contract = { { 0x8d, 0x94, 0xc3, 0x9b, 0x92, 0x34, 0x5a, 0x01, 0xc2, 0x3f, 0xe0, 0x7c, 0xf7, 0xbe, 0xb3, 0x2b, 0x30, 0x1f, 0x8d, 0x97, 0xc8, 0x6c, 0x2d, 0x98, 0x2e, 0x50, 0x00, 0xc2, 0x67, 0x87, 0xdf, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_eventscenemoduletaskmanager_addtask_ffxivclientstructs_ffxiv_client_game_event_eventscenetaskinterface_b5a7cbc0aa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xb5, 0xa7, 0xcb, 0xc0, 0xaa, 0xcf, 0xf5, 0xb2, 0x65, 0xf8, 0x1a, 0x36, 0xf8, 0xc2, 0x50, 0xf4 } };
    const AnNativeHash contract = { { 0x16, 0x0d, 0x54, 0x04, 0x3d, 0x27, 0x14, 0x78, 0x52, 0x0d, 0xaa, 0xb3, 0x9c, 0x2a, 0xc3, 0x95, 0x1d, 0x05, 0x23, 0xe7, 0x10, 0xd5, 0x9a, 0xab, 0x5c, 0x06, 0xa0, 0xd7, 0x61, 0x5c, 0x61, 0x1d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_fishingeventhandler_playanimation_ffxivclientstructs_ffxiv_client_game_character_character__system_uint16_system_uint64__system_boolean_5ec0c11af0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint16_t arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0x5e, 0xc0, 0xc1, 0x1a, 0xf0, 0x3f, 0x12, 0x2e, 0xe4, 0xb7, 0x6a, 0x3a, 0xb5, 0x6d, 0x9d, 0x8d } };
    const AnNativeHash contract = { { 0x32, 0x7f, 0x2e, 0x19, 0x5d, 0x3d, 0x07, 0x81, 0x43, 0x40, 0xb4, 0x96, 0x0b, 0xa8, 0xba, 0x64, 0x39, 0xbe, 0x7e, 0x74, 0xa9, 0xc1, 0x2d, 0x3a, 0x60, 0xdf, 0xda, 0x3e, 0x86, 0x2f, 0x19, 0xf0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_formatstringcallbackinterface_dtor_system_byte__ffxivclientstructs_ffxiv_client_game_event_formatstringcallbackinterface_28e5133343(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x28, 0xe5, 0x13, 0x33, 0x43, 0xdc, 0xcb, 0x9e, 0xe7, 0x2a, 0x64, 0xec, 0x8b, 0x9b, 0xa4, 0x34 } };
    const AnNativeHash contract = { { 0xd1, 0x34, 0xff, 0xe2, 0xc6, 0x3c, 0x70, 0x5b, 0x51, 0x07, 0x02, 0x9d, 0x9b, 0xc1, 0x98, 0x8a, 0xf7, 0x2f, 0xf0, 0x4c, 0x7f, 0x36, 0xd1, 0x03, 0x5f, 0x7a, 0xb7, 0x4b, 0x08, 0xbc, 0x3f, 0xbc } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_formatstringcallbackinterface_handlecallback_system_boolean_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64_0e8b8d9a7c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeAddress arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0x0e, 0x8b, 0x8d, 0x9a, 0x7c, 0xd5, 0xb6, 0x8d, 0x59, 0x4a, 0xc7, 0x11, 0xb2, 0xde, 0xa7, 0xef } };
    const AnNativeHash contract = { { 0xf3, 0x77, 0x66, 0xdc, 0x41, 0x63, 0xae, 0xc7, 0x6c, 0x79, 0x77, 0xb2, 0xee, 0x9b, 0x7f, 0x8e, 0x54, 0xab, 0x56, 0xeb, 0x28, 0x32, 0x01, 0x17, 0x2c, 0xb6, 0xe2, 0xf5, 0x53, 0xbd, 0x76, 0x07 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_gatheringeventhandler_setup_system_uint32_system_void__ffxivclientstructs_ffxiv_client_game_object_gatheringpointobject_e57ed33d5b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xe5, 0x7e, 0xd3, 0x3d, 0x5b, 0x04, 0x75, 0x39, 0x94, 0xa0, 0xee, 0xed, 0xf2, 0x19, 0x5c, 0xd0 } };
    const AnNativeHash contract = { { 0x53, 0x04, 0xf9, 0x49, 0xda, 0x6e, 0xb0, 0x3b, 0x72, 0xe1, 0x42, 0x1b, 0x6f, 0x1b, 0x01, 0x85, 0x27, 0x0f, 0x65, 0xe0, 0xda, 0x58, 0x1b, 0x63, 0x81, 0xaa, 0x1c, 0x2e, 0x36, 0xda, 0x23, 0x14 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_beginagentgame_520fe61583(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x52, 0x0f, 0xe6, 0x15, 0x83, 0x6c, 0xbe, 0x63, 0xa6, 0x77, 0x75, 0xe5, 0xbe, 0x05, 0x55, 0x73 } };
    const AnNativeHash contract = { { 0x2c, 0xd0, 0xa2, 0x60, 0xda, 0x01, 0xf1, 0x08, 0x88, 0x96, 0x6e, 0x76, 0xb8, 0x95, 0x7e, 0xf2, 0x96, 0xa2, 0xae, 0x5f, 0x68, 0x30, 0xd8, 0x57, 0xef, 0xbf, 0xbc, 0x7f, 0xf1, 0x6c, 0xc3, 0xdb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_cleareventscenetasks_b9ffa26db6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xb9, 0xff, 0xa2, 0x6d, 0xb6, 0xb3, 0x2e, 0xaf, 0x5a, 0x38, 0x93, 0xaf, 0xd3, 0xee, 0x58, 0xac } };
    const AnNativeHash contract = { { 0xf4, 0xd5, 0xf7, 0xf0, 0x8a, 0x9c, 0x58, 0xe8, 0x8d, 0xa0, 0xb9, 0x13, 0xb0, 0xea, 0xf3, 0x63, 0x9f, 0x1b, 0x81, 0xd7, 0x87, 0xb5, 0x3b, 0xbb, 0x0e, 0xee, 0x36, 0x7c, 0x88, 0x3d, 0x9a, 0xb7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_closegameui_14b976f5c5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x14, 0xb9, 0x76, 0xf5, 0xc5, 0xf3, 0xec, 0x5d, 0x71, 0x04, 0xb9, 0xec, 0xbc, 0xd1, 0xad, 0xa5 } };
    const AnNativeHash contract = { { 0x44, 0x9f, 0xd0, 0xac, 0x84, 0x9d, 0x2b, 0x79, 0x4e, 0x41, 0x01, 0xff, 0x31, 0x19, 0xed, 0x57, 0xcf, 0x00, 0x20, 0x3e, 0xe7, 0x5b, 0x07, 0x88, 0x88, 0x78, 0xdb, 0xba, 0xdc, 0xf8, 0x81, 0x71 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_create_system_uint16__ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_e9d897577e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0xe9, 0xd8, 0x97, 0x57, 0x7e, 0xe6, 0xfe, 0x71, 0xde, 0x47, 0x21, 0x7c, 0x10, 0x84, 0x57, 0x3e } };
    const AnNativeHash contract = { { 0x87, 0xa5, 0xdf, 0x1a, 0xd8, 0x0a, 0x7a, 0x01, 0xf5, 0x2b, 0x0a, 0x43, 0xf7, 0x01, 0x94, 0xee, 0xb9, 0xa5, 0xff, 0x04, 0xbe, 0xa8, 0x93, 0xfe, 0x6e, 0x9c, 0xcd, 0x62, 0x05, 0x49, 0x4d, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_ctor_system_uint16__ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_0669650be9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x06, 0x69, 0x65, 0x0b, 0xe9, 0xc9, 0x74, 0x3d, 0x01, 0xb6, 0x1e, 0x70, 0xfe, 0xe6, 0xea, 0x63 } };
    const AnNativeHash contract = { { 0xd1, 0xdf, 0x53, 0x04, 0x6c, 0x89, 0xb2, 0x17, 0xe0, 0x38, 0x84, 0x54, 0x81, 0xdf, 0xe9, 0xdb, 0xee, 0x1a, 0xdb, 0x6b, 0xb1, 0x73, 0x1c, 0xb2, 0x99, 0xf0, 0xe6, 0xab, 0xd7, 0x76, 0x44, 0xc3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_finalizegame_d8b81c61b4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xd8, 0xb8, 0x1c, 0x61, 0xb4, 0x68, 0xc5, 0xf1, 0x02, 0x1d, 0xb2, 0xfa, 0xc0, 0x04, 0xc1, 0x11 } };
    const AnNativeHash contract = { { 0xe0, 0x30, 0xa9, 0x68, 0x2c, 0xd6, 0x97, 0x6e, 0x8a, 0x88, 0xca, 0xc6, 0x97, 0xb2, 0x31, 0xb6, 0xd1, 0x17, 0x4b, 0x08, 0xdb, 0x87, 0x5d, 0x2b, 0x08, 0x13, 0xd2, 0x08, 0xe4, 0x92, 0xd0, 0xa0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_finalizer_42eed877e8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x42, 0xee, 0xd8, 0x77, 0xe8, 0x3c, 0xcf, 0x79, 0xaf, 0xa9, 0x80, 0x99, 0x85, 0xe4, 0xa2, 0x23 } };
    const AnNativeHash contract = { { 0x93, 0x1e, 0x01, 0x30, 0xe9, 0xd0, 0xdc, 0xda, 0x8a, 0x51, 0xb2, 0xac, 0xfa, 0x5c, 0x20, 0xcd, 0x5b, 0xdf, 0xa5, 0xb0, 0xc6, 0xf1, 0x45, 0xad, 0x2c, 0x79, 0x6f, 0x2f, 0xdf, 0x55, 0x82, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_getorcreatedirectortodo_system_uint32__ffxivclientstructs_ffxiv_client_game_event_directortodo_96d24e94b4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x96, 0xd2, 0x4e, 0x94, 0xb4, 0x8f, 0x8f, 0x8d, 0x88, 0xca, 0xf4, 0xcc, 0x98, 0x80, 0xe6, 0xbd } };
    const AnNativeHash contract = { { 0xc8, 0xa5, 0x77, 0x18, 0x31, 0x4d, 0xf1, 0xef, 0x52, 0xdd, 0xf1, 0xc7, 0x7e, 0xfc, 0x8c, 0xde, 0xe7, 0x9a, 0x9d, 0x2a, 0x57, 0x75, 0xbe, 0x6e, 0x27, 0x13, 0xd0, 0xab, 0xb0, 0x95, 0xec, 0xbd } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_onexcelsheetloaded_system_void__system_void____system_uint64_af538eaf16(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u64(arg2);
    const AnNativeBindingId binding = { { 0xaf, 0x53, 0x8e, 0xaf, 0x16, 0x06, 0xcb, 0x38, 0x13, 0x12, 0x8e, 0xb2, 0xab, 0x1c, 0x88, 0x0a } };
    const AnNativeHash contract = { { 0x57, 0x6d, 0x7a, 0xb0, 0x89, 0x4a, 0xad, 0x9f, 0xf6, 0xda, 0xa2, 0xa1, 0x9f, 0xed, 0x27, 0x51, 0xa6, 0xd4, 0xb0, 0x48, 0x3f, 0x55, 0x2e, 0xab, 0x1b, 0x88, 0xcc, 0x21, 0xe1, 0x07, 0x2f, 0x29 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_opengameui_725117c5fa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x72, 0x51, 0x17, 0xc5, 0xfa, 0x64, 0x3f, 0x2a, 0xca, 0x98, 0x1d, 0xca, 0xed, 0xca, 0x68, 0x3d } };
    const AnNativeHash contract = { { 0x08, 0xb1, 0x0e, 0x07, 0xdd, 0x31, 0xfb, 0x2f, 0x40, 0xac, 0xe5, 0x1c, 0xae, 0xac, 0x24, 0x46, 0x10, 0x6e, 0xab, 0xb9, 0xe2, 0xd9, 0x52, 0xc2, 0x73, 0x3f, 0xa0, 0xde, 0x4d, 0x21, 0xa5, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_pausetimer_f9fbe61486(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf9, 0xfb, 0xe6, 0x14, 0x86, 0xcb, 0x17, 0x53, 0x8c, 0xd4, 0x00, 0xd4, 0x47, 0x2b, 0x7d, 0x30 } };
    const AnNativeHash contract = { { 0xbe, 0x40, 0x09, 0xe0, 0xb7, 0xa7, 0xdb, 0x09, 0x0e, 0x98, 0x52, 0x6a, 0xe5, 0x51, 0x21, 0x49, 0xb1, 0x91, 0x5d, 0xa2, 0xf1, 0x87, 0x5b, 0x7c, 0x94, 0xb0, 0x78, 0x78, 0xb8, 0xc6, 0x9b, 0x37 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_preparenextround_7b9fcaaaf7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x7b, 0x9f, 0xca, 0xaa, 0xf7, 0x0b, 0x85, 0x7d, 0x55, 0x15, 0xe9, 0x42, 0xb4, 0x28, 0xb1, 0x73 } };
    const AnNativeHash contract = { { 0x8c, 0x71, 0x21, 0xce, 0x56, 0x78, 0xba, 0x23, 0xaf, 0x90, 0xc3, 0xb5, 0x79, 0x47, 0xf9, 0x72, 0x72, 0x57, 0x9f, 0xc5, 0xb5, 0x57, 0xc0, 0x65, 0x70, 0xc5, 0xcb, 0xb2, 0x6b, 0xd5, 0x2c, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_resetagentandsharedtimelines_dd358180bb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdd, 0x35, 0x81, 0x80, 0xbb, 0xf7, 0xd9, 0xfb, 0x15, 0x4c, 0x75, 0x5b, 0xa9, 0x39, 0x8d, 0x05 } };
    const AnNativeHash contract = { { 0x71, 0x94, 0xbf, 0x87, 0x7e, 0xab, 0xc8, 0x0b, 0xf7, 0x2e, 0x70, 0xbf, 0x67, 0xed, 0x3b, 0x4c, 0x09, 0x7c, 0x19, 0xd4, 0xb0, 0x90, 0x35, 0xa8, 0x57, 0x3d, 0x7b, 0x74, 0x0a, 0xd4, 0x60, 0x89 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_resetagentstatesexcept_system_uint32_2737afe781(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x27, 0x37, 0xaf, 0xe7, 0x81, 0xdd, 0x17, 0xc9, 0xcd, 0x09, 0xd6, 0x55, 0xe6, 0x27, 0x77, 0xfa } };
    const AnNativeHash contract = { { 0xca, 0x49, 0xf3, 0x9d, 0x9d, 0x6e, 0xb3, 0xea, 0xa0, 0x70, 0xb9, 0xc5, 0xe7, 0x17, 0x21, 0x4b, 0x1a, 0xc6, 0x8a, 0x75, 0x5c, 0x4e, 0x90, 0x99, 0x15, 0xa2, 0xe0, 0x81, 0x02, 0x2e, 0xb3, 0x21 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_sendagentphasemessage_system_int32_system_int32_system_int32_56c903f59c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, int32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    const AnNativeBindingId binding = { { 0x56, 0xc9, 0x03, 0xf5, 0x9c, 0x2f, 0x4a, 0x2c, 0x96, 0x68, 0x3c, 0xa8, 0xdf, 0x5e, 0x7a, 0x68 } };
    const AnNativeHash contract = { { 0x39, 0xff, 0x6f, 0xf2, 0x7f, 0xc8, 0x6e, 0xcf, 0x73, 0x11, 0xe6, 0x2f, 0x2e, 0xb3, 0xaf, 0xff, 0x1e, 0x1f, 0xf7, 0x3b, 0xb0, 0xac, 0x99, 0xaf, 0xac, 0x0d, 0xe1, 0x70, 0x8b, 0x57, 0x52, 0xb2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_sendagentresultupdate_system_int32_system_int32_system_uint32_21eeec6e22(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x21, 0xee, 0xec, 0x6e, 0x22, 0x89, 0x41, 0x71, 0xfe, 0x9c, 0x6b, 0x9c, 0x6a, 0x6a, 0xc2, 0xb9 } };
    const AnNativeHash contract = { { 0x92, 0xc8, 0x68, 0xec, 0x0d, 0x56, 0xac, 0x1d, 0x97, 0xc7, 0xc7, 0x9f, 0xdb, 0xe5, 0xdd, 0x8c, 0xee, 0x37, 0xb9, 0xb6, 0x0f, 0x24, 0xda, 0x52, 0x6e, 0x6b, 0x37, 0x4d, 0xe0, 0xcf, 0x1e, 0x9c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_sendmachineaction_system_uint32_a049b4c4a6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xa0, 0x49, 0xb4, 0xc4, 0xa6, 0xdb, 0x7f, 0xc3, 0x83, 0xc3, 0xbd, 0xb2, 0x73, 0x33, 0x75, 0x4a } };
    const AnNativeHash contract = { { 0xa5, 0x28, 0x9b, 0xca, 0xa2, 0x67, 0x60, 0x88, 0xda, 0x0a, 0xcc, 0x17, 0xe4, 0x83, 0x4a, 0xa1, 0x87, 0x99, 0x5e, 0x7f, 0xc8, 0x03, 0xd0, 0x10, 0xc3, 0x1c, 0xb9, 0xc3, 0x56, 0xfa, 0xb5, 0xdc } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_setprogress_system_uint16_6c93ebc24c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x6c, 0x93, 0xeb, 0xc2, 0x4c, 0xe7, 0x8c, 0xd3, 0x4e, 0xca, 0x3c, 0xf9, 0xbd, 0xd1, 0xaf, 0x0a } };
    const AnNativeHash contract = { { 0xf2, 0xa8, 0x36, 0x54, 0x6e, 0xa7, 0x8b, 0x1e, 0xfb, 0xb5, 0xec, 0xda, 0x24, 0x3c, 0xee, 0x5d, 0xc5, 0xa4, 0x0c, 0xfb, 0x85, 0x60, 0x4d, 0xd6, 0xa0, 0x8f, 0x88, 0x16, 0x22, 0x59, 0x18, 0xea } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_showballoonmessage_system_uint32_afefdd4067(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xaf, 0xef, 0xdd, 0x40, 0x67, 0xa5, 0x5f, 0xe3, 0xa3, 0x78, 0x73, 0xd0, 0x9f, 0x64, 0x56, 0x0e } };
    const AnNativeHash contract = { { 0x39, 0xa4, 0x2f, 0x94, 0xb6, 0x66, 0x72, 0x26, 0x95, 0xa4, 0x7f, 0x3b, 0xfa, 0x3e, 0xc6, 0x5d, 0xdc, 0xfb, 0x3e, 0x1a, 0xa5, 0x44, 0x58, 0x38, 0x3d, 0x95, 0x76, 0xcf, 0xeb, 0xab, 0x55, 0x9a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_showroundresult_e5c361a80f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe5, 0xc3, 0x61, 0xa8, 0x0f, 0xfe, 0x77, 0x0d, 0xfb, 0xb8, 0x72, 0x9d, 0x36, 0x03, 0x6b, 0x7d } };
    const AnNativeHash contract = { { 0x30, 0xf1, 0xd4, 0xd2, 0x3d, 0xea, 0x23, 0xc8, 0x09, 0x8a, 0x14, 0x0e, 0x96, 0x99, 0xda, 0xac, 0xd5, 0x11, 0xa8, 0x3e, 0x01, 0xff, 0x38, 0x6b, 0xc9, 0xff, 0xf5, 0xab, 0x74, 0x6b, 0xa7, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_startgame_ea8a901177(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xea, 0x8a, 0x90, 0x11, 0x77, 0xc6, 0xf5, 0x7f, 0x1e, 0x20, 0xa7, 0x09, 0xbf, 0x04, 0xd7, 0x70 } };
    const AnNativeHash contract = { { 0x87, 0x9d, 0x56, 0xf8, 0xf3, 0xcb, 0xb6, 0xae, 0x75, 0x38, 0xdb, 0x01, 0xe6, 0x1f, 0x17, 0x5e, 0x4e, 0x2b, 0x03, 0x0a, 0x71, 0x7b, 0xf6, 0x0d, 0xc8, 0xca, 0xd7, 0x8a, 0xd7, 0x25, 0x41, 0xdf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_goldsaucerarcademachineeventhandler_updateagentanddirectortodo_system_int32_system_int32_system_int32_system_int32_system_int32_system_int32_1f78d55235(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, int32_t arg2, int32_t arg3, int32_t arg4, int32_t arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    arguments[4] = andromeda_ffxiv_pack_i32(arg4);
    arguments[5] = andromeda_ffxiv_pack_i32(arg5);
    const AnNativeBindingId binding = { { 0x1f, 0x78, 0xd5, 0x52, 0x35, 0x6f, 0xe0, 0x6e, 0x87, 0xd6, 0x60, 0xc5, 0x12, 0x1d, 0x18, 0x66 } };
    const AnNativeHash contract = { { 0xa3, 0x8b, 0x0a, 0x29, 0x6e, 0xbf, 0x91, 0xe8, 0xf5, 0x57, 0x3e, 0x36, 0x1d, 0x67, 0x95, 0xeb, 0xc6, 0x86, 0x46, 0xa2, 0xd9, 0x6a, 0x20, 0x63, 0xd8, 0x63, 0x19, 0x9d, 0xc4, 0x8e, 0x54, 0xa9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_listenitemcallbackinterface_dtor_system_byte__ffxivclientstructs_ffxiv_client_game_event_listenitemcallbackinterface_2044d0d422(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x20, 0x44, 0xd0, 0xd4, 0x22, 0xb7, 0x58, 0x96, 0x2f, 0xca, 0xfd, 0x25, 0x23, 0xd3, 0x42, 0x25 } };
    const AnNativeHash contract = { { 0xf7, 0x2d, 0x58, 0x99, 0x3b, 0x7b, 0x64, 0xa5, 0x06, 0xed, 0xb2, 0xb0, 0x90, 0xc4, 0x74, 0x3b, 0xbd, 0x1c, 0x98, 0xa4, 0xd2, 0x0e, 0xc9, 0xd4, 0xf9, 0x56, 0xb2, 0xbc, 0xaf, 0xed, 0x4a, 0x2e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_game_event_questeventhandler_gettodoargs_ffxivclientstructs_ffxiv_client_game_character_battlechara__system_byte_system_uint32__system_uint32__system_uint32_55ce4bd6b2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    const AnNativeBindingId binding = { { 0x55, 0xce, 0x4b, 0xd6, 0xb2, 0x35, 0x15, 0x47, 0x94, 0x67, 0x1c, 0x5d, 0x9c, 0xc7, 0xae, 0xa6 } };
    const AnNativeHash contract = { { 0x20, 0xb1, 0x74, 0x2b, 0x48, 0x3a, 0x6e, 0x4c, 0x91, 0xb5, 0xef, 0x22, 0x71, 0xc3, 0x6c, 0x10, 0x1e, 0x1d, 0x8a, 0xcf, 0x8d, 0xb6, 0xd5, 0xc1, 0xd4, 0xaf, 0x46, 0xb7, 0xf7, 0x50, 0x6a, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

