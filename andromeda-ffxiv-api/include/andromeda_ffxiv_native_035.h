#ifndef ANDROMEDA_FFXIV_NATIVE_035_H
#define ANDROMEDA_FFXIV_NATIVE_035_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_layoutengine_outdoorarealayoutdata_setfixturestain_system_uint32_system_uint32_system_byte_e8e747497b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xe8, 0xe7, 0x47, 0x49, 0x7b, 0x17, 0x0e, 0xdf, 0x04, 0xa6, 0xfa, 0x78, 0x23, 0x6f, 0x21, 0xcf } };
    const AnNativeHash contract = { { 0x44, 0xc4, 0x7d, 0xae, 0x86, 0x7a, 0x24, 0x5a, 0xa5, 0x32, 0x55, 0xf7, 0x5f, 0xc0, 0xd8, 0xb6, 0xc4, 0xb2, 0x56, 0x11, 0x9b, 0xfe, 0x6b, 0x63, 0x32, 0x07, 0x10, 0xc8, 0x9d, 0x59, 0x2d, 0x54 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotlayoutdata_setfixture_system_uint32_system_uint32_system_uint32_2abfd10aed(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x2a, 0xbf, 0xd1, 0x0a, 0xed, 0x6f, 0xa6, 0x8b, 0x57, 0x8c, 0xef, 0xf6, 0x74, 0xf3, 0x59, 0x38 } };
    const AnNativeHash contract = { { 0x99, 0xab, 0xf4, 0x36, 0x94, 0x69, 0xec, 0xa9, 0x9f, 0x2f, 0xcb, 0xb9, 0xaf, 0x12, 0xc2, 0x4a, 0x22, 0xf6, 0x17, 0x1a, 0xb9, 0x96, 0xa1, 0x37, 0x43, 0x22, 0xe4, 0xd2, 0xc2, 0x2f, 0xc2, 0x72 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotlayoutdata_setfixturestain_system_uint32_system_byte_1e66039098(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x1e, 0x66, 0x03, 0x90, 0x98, 0x81, 0x05, 0xa9, 0x65, 0xe1, 0x2c, 0xd5, 0x92, 0x62, 0x71, 0xab } };
    const AnNativeHash contract = { { 0x9a, 0xf0, 0x08, 0x97, 0x64, 0x61, 0xbe, 0x38, 0xa6, 0x19, 0x8d, 0x4b, 0xc9, 0xb7, 0xa8, 0xc7, 0x63, 0x0d, 0x85, 0x3f, 0x6c, 0x59, 0x7d, 0xf6, 0x46, 0x40, 0x51, 0x4b, 0x7f, 0xdb, 0x73, 0x9b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_networkmoduleproxy_getcurrentinstance_system_int16_043ae168ad(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x04, 0x3a, 0xe1, 0x68, 0xad, 0x73, 0xdc, 0x0d, 0x7d, 0xbf, 0xfc, 0x13, 0x9c, 0xa9, 0xff, 0x5e } };
    const AnNativeHash contract = { { 0x99, 0x99, 0x14, 0x93, 0x2e, 0xa0, 0xec, 0xaa, 0x8f, 0x05, 0xac, 0x57, 0xf8, 0xf1, 0x87, 0x43, 0xb4, 0xd1, 0x59, 0x14, 0x2c, 0x82, 0xc2, 0x49, 0x3a, 0x40, 0xd7, 0xc4, 0x76, 0xcf, 0xd4, 0x4b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_networkmoduleproxy_isincrossworldduty_system_boolean_e1e851b2b8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe1, 0xe8, 0x51, 0xb2, 0xb8, 0x32, 0xc4, 0x29, 0xaa, 0xf3, 0x10, 0x97, 0x53, 0xfd, 0xd4, 0x5d } };
    const AnNativeHash contract = { { 0xd7, 0x39, 0x85, 0x94, 0xf1, 0x43, 0xf7, 0x3c, 0x0f, 0x67, 0xc9, 0xa3, 0xff, 0xd0, 0x58, 0xd7, 0x94, 0xe4, 0x06, 0x59, 0x22, 0x75, 0xb6, 0x15, 0xf0, 0xec, 0xf2, 0x2b, 0x1b, 0xbb, 0x03, 0xb8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleachievementspacket_ffxivclientstructs_ffxiv_client_game_network_achievementspacket_2dc04b9517(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x2d, 0xc0, 0x4b, 0x95, 0x17, 0x60, 0x65, 0x68, 0x97, 0x27, 0x1d, 0x72, 0x2b, 0xe3, 0xda, 0x33 } };
    const AnNativeHash contract = { { 0x22, 0x2e, 0x16, 0x8c, 0x3b, 0xfa, 0xae, 0x9e, 0x31, 0xf4, 0x57, 0x65, 0xe1, 0xf9, 0x61, 0x6e, 0x88, 0x5c, 0x4b, 0x79, 0xd8, 0x04, 0xcf, 0x9d, 0x41, 0x7c, 0x4f, 0x4f, 0xe3, 0xc8, 0x41, 0xf4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleactorcastpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_actorcastpacket_69045ac4c3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x69, 0x04, 0x5a, 0xc4, 0xc3, 0x13, 0x21, 0xf6, 0x92, 0xbb, 0x8e, 0xfc, 0x1b, 0x10, 0xcd, 0xfd } };
    const AnNativeHash contract = { { 0xd8, 0xdb, 0x4e, 0xd2, 0x41, 0x6e, 0xc9, 0xfb, 0x41, 0xa7, 0xda, 0x4f, 0x47, 0x1d, 0xe3, 0x31, 0xc4, 0x23, 0x28, 0xcb, 0x83, 0xd7, 0x41, 0xc4, 0x5d, 0xbb, 0xb0, 0x27, 0xaa, 0x40, 0xf3, 0xd8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlecontentsfindernotificationpacket_ffxivclientstructs_ffxiv_client_game_network_contentsfindernotificationpacket_f619f72999(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xf6, 0x19, 0xf7, 0x29, 0x99, 0xf5, 0xa9, 0x0f, 0x93, 0x00, 0x1c, 0x0c, 0xe6, 0xd8, 0x0c, 0xac } };
    const AnNativeHash contract = { { 0x92, 0xa8, 0xf6, 0x98, 0xf5, 0x07, 0x29, 0x4b, 0xd6, 0x1b, 0x20, 0x2d, 0xbf, 0x34, 0xac, 0x3e, 0xfa, 0x22, 0xcd, 0x6b, 0x7f, 0x16, 0x8b, 0x6c, 0x04, 0x53, 0x03, 0xf5, 0xd7, 0x6c, 0xcd, 0x05 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleinventoryitemcurrencypacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_inventoryitemcurrencypacket_ab5c23b9f2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xab, 0x5c, 0x23, 0xb9, 0xf2, 0x82, 0xe1, 0x0c, 0xb5, 0xb3, 0x54, 0x9d, 0x39, 0x01, 0x94, 0x47 } };
    const AnNativeHash contract = { { 0x74, 0x66, 0xfc, 0x65, 0xce, 0xd5, 0x9e, 0x07, 0x92, 0xab, 0x61, 0x7b, 0x36, 0x72, 0xf2, 0xed, 0xa7, 0xdb, 0xc7, 0xda, 0x7e, 0x02, 0xbe, 0x7d, 0x7e, 0x9c, 0x9e, 0x5b, 0xc6, 0xd8, 0x0c, 0xb5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleinventoryitempacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_inventoryitempacket_435226e263(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x43, 0x52, 0x26, 0xe2, 0x63, 0x46, 0x1e, 0x83, 0x4f, 0x9d, 0xb6, 0x6f, 0x18, 0xfe, 0x33, 0xce } };
    const AnNativeHash contract = { { 0xf8, 0xca, 0x03, 0x45, 0x15, 0xff, 0x56, 0xa7, 0x14, 0x7c, 0xd8, 0x30, 0x59, 0xdf, 0x8b, 0xc5, 0x1b, 0x97, 0x55, 0xbd, 0x54, 0x37, 0x8d, 0x6c, 0x29, 0x39, 0x57, 0x4b, 0x6a, 0xa1, 0x31, 0xa5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleinventoryitemsymbolicpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_inventoryitemsymbolicpacket_0919ba96a4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x09, 0x19, 0xba, 0x96, 0xa4, 0x02, 0x36, 0xcb, 0xfe, 0x51, 0x82, 0xec, 0x8d, 0x06, 0x02, 0x5a } };
    const AnNativeHash contract = { { 0x8c, 0xaf, 0x19, 0x5e, 0x0a, 0x7d, 0x8c, 0xf7, 0x3a, 0x34, 0x72, 0x7a, 0x88, 0x66, 0x4e, 0x39, 0xdc, 0xb5, 0x0b, 0x91, 0x04, 0x1d, 0x1b, 0x73, 0x65, 0x22, 0xaa, 0xb2, 0xd3, 0x12, 0xa9, 0x17 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handleinventoryitemupdatepacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_inventoryitempacket_9465a31855(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x94, 0x65, 0xa3, 0x18, 0x55, 0x81, 0x7a, 0xf4, 0xfd, 0x1b, 0x39, 0xed, 0xc1, 0x7a, 0x55, 0x93 } };
    const AnNativeHash contract = { { 0x83, 0x9a, 0x29, 0x5b, 0x4d, 0x61, 0x1b, 0x48, 0xfa, 0xb5, 0x96, 0x3e, 0xe5, 0xe0, 0x90, 0xd1, 0x32, 0x88, 0x30, 0xf5, 0x8d, 0xb5, 0x5b, 0x98, 0xa2, 0xe3, 0xf7, 0xd3, 0x23, 0x65, 0xaf, 0xeb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlemapeffectpacket_ffxivclientstructs_ffxiv_client_game_network_mapeffectpacket_446705b523(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x44, 0x67, 0x05, 0xb5, 0x23, 0xb2, 0xc8, 0x44, 0xd0, 0xf7, 0x0d, 0xdb, 0x7e, 0xc0, 0x2b, 0x28 } };
    const AnNativeHash contract = { { 0xd6, 0x19, 0xff, 0x4a, 0x16, 0x6c, 0x62, 0xf3, 0x2f, 0x45, 0x6b, 0xcf, 0x07, 0x8b, 0x1a, 0x94, 0x09, 0xe9, 0xe6, 0x42, 0x75, 0xea, 0xfd, 0xa1, 0x5a, 0xa3, 0x95, 0x03, 0x85, 0xe3, 0x61, 0xad } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlemarketboarditemrequeststartpacket_system_uint32_system_intptr_e5b7f8291c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xe5, 0xb7, 0xf8, 0x29, 0x1c, 0xaf, 0x07, 0x11, 0x0f, 0x14, 0xf8, 0xc3, 0x6b, 0x2f, 0x78, 0xae } };
    const AnNativeHash contract = { { 0x15, 0x78, 0xc6, 0x8f, 0x34, 0x4e, 0x9f, 0x08, 0xc5, 0x0d, 0xf9, 0xf6, 0xa6, 0x02, 0xd7, 0x4f, 0x0f, 0xaf, 0xd0, 0xf9, 0xa6, 0x9d, 0x43, 0xb9, 0x66, 0x9a, 0x54, 0x87, 0xe5, 0x35, 0xf2, 0x47 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlemarketboardpurchasepacket_system_uint32_system_intptr_9c67d95179(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x9c, 0x67, 0xd9, 0x51, 0x79, 0x73, 0x8c, 0x32, 0x25, 0x1c, 0xb2, 0x05, 0xa7, 0xdc, 0xed, 0x06 } };
    const AnNativeHash contract = { { 0x2f, 0x0f, 0x92, 0x5a, 0x68, 0x06, 0xb0, 0xf2, 0x5e, 0xdb, 0x67, 0xc6, 0xc8, 0x93, 0x03, 0x20, 0x8d, 0x2a, 0xe4, 0xdd, 0x6e, 0x18, 0xd1, 0x63, 0x4c, 0x97, 0x61, 0x78, 0x91, 0x16, 0x8b, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlepreparezoningpacket_ffxivclientstructs_ffxiv_client_game_network_preparezoningpacket__system_byte_bb92e98d17(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xbb, 0x92, 0xe9, 0x8d, 0x17, 0x1e, 0xab, 0x87, 0x58, 0x11, 0x3d, 0xe5, 0xdd, 0xc4, 0x15, 0xbe } };
    const AnNativeHash contract = { { 0x46, 0x0f, 0xad, 0xe0, 0x94, 0xf2, 0x90, 0x88, 0x51, 0x14, 0x0c, 0x93, 0x6a, 0xf8, 0x70, 0xdf, 0x94, 0x4a, 0x5b, 0x4b, 0x6d, 0x1c, 0xb8, 0xc2, 0x7c, 0xd9, 0x28, 0xf5, 0x12, 0x01, 0x44, 0x0d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlequeueinfostatepacket_ffxivclientstructs_ffxiv_client_game_network_queueinfostatepacket_42ae46725d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x42, 0xae, 0x46, 0x72, 0x5d, 0x9a, 0xe7, 0x9c, 0x7b, 0x30, 0xfc, 0x85, 0x55, 0xe4, 0xb2, 0x02 } };
    const AnNativeHash contract = { { 0xe7, 0xe8, 0x02, 0xdf, 0x5e, 0x72, 0x81, 0x7f, 0x17, 0x02, 0xa0, 0xb4, 0xc3, 0xe5, 0xd6, 0xc6, 0xf0, 0x6c, 0xbc, 0x0c, 0x50, 0x38, 0xc1, 0x47, 0x8b, 0xd8, 0x79, 0xf3, 0xb1, 0xc9, 0xff, 0xc0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlequeueupdatepacket_ffxivclientstructs_ffxiv_client_game_network_queueupdatepacket_a3c68f009d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa3, 0xc6, 0x8f, 0x00, 0x9d, 0xc2, 0x07, 0xa1, 0xd5, 0xd3, 0x8d, 0x60, 0x5c, 0xdc, 0x13, 0xff } };
    const AnNativeHash contract = { { 0xd8, 0x52, 0xd1, 0x43, 0xdd, 0x2f, 0xe1, 0x22, 0x56, 0x4a, 0x89, 0x39, 0x7e, 0x89, 0x8c, 0x09, 0x65, 0x33, 0x3b, 0x17, 0x85, 0x5e, 0x9e, 0x0e, 0xf4, 0xf6, 0x10, 0x00, 0x0c, 0xd0, 0xa8, 0x0a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlesocialpacket_system_uint32_system_intptr_da2f01171a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xda, 0x2f, 0x01, 0x17, 0x1a, 0xa7, 0x39, 0xc6, 0x2b, 0x51, 0x3c, 0x47, 0x44, 0x9e, 0x05, 0xb2 } };
    const AnNativeHash contract = { { 0xcf, 0xc9, 0x27, 0xb0, 0xae, 0xf0, 0x8d, 0x0d, 0x0d, 0xb3, 0xba, 0xd3, 0xd5, 0x1a, 0x0d, 0x3d, 0xd2, 0xb1, 0xb1, 0xc7, 0x7d, 0xd1, 0xed, 0xb3, 0x12, 0x49, 0x5f, 0xd2, 0x27, 0x76, 0x20, 0xdd } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlespawnnpcpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_spawnnpcpacket_7e4134e761(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x7e, 0x41, 0x34, 0xe7, 0x61, 0x1b, 0xdd, 0x3c, 0x77, 0x44, 0xb4, 0x4b, 0x5f, 0x86, 0x63, 0x16 } };
    const AnNativeHash contract = { { 0x7b, 0x34, 0xcf, 0x14, 0x29, 0xc2, 0xc1, 0x59, 0xac, 0x19, 0xdb, 0xfc, 0x32, 0x17, 0xf6, 0xde, 0xd9, 0x5b, 0x51, 0xad, 0x88, 0xcb, 0xf7, 0x1a, 0xcc, 0xf6, 0xbe, 0x35, 0xdc, 0x35, 0x74, 0x92 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlespawnobjectpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_spawnobjectpacket_9ebd0b7b0d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x9e, 0xbd, 0x0b, 0x7b, 0x0d, 0xda, 0x5d, 0x46, 0x4e, 0x03, 0xce, 0x1c, 0x8a, 0x86, 0xd6, 0x44 } };
    const AnNativeHash contract = { { 0x51, 0x47, 0xb8, 0x46, 0x6d, 0xad, 0x29, 0xb6, 0xe5, 0xd6, 0xee, 0x43, 0x31, 0x91, 0xb6, 0xab, 0x1a, 0x3b, 0xc4, 0x2e, 0x2e, 0xfe, 0x15, 0xfe, 0x57, 0xe2, 0x7f, 0xac, 0xc0, 0xca, 0x19, 0xab } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlespawnplayerpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_spawnplayerpacket_8520a287d6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x85, 0x20, 0xa2, 0x87, 0xd6, 0x93, 0x2f, 0x70, 0xf3, 0x03, 0x7b, 0xeb, 0x11, 0xd1, 0x49, 0x18 } };
    const AnNativeHash contract = { { 0x05, 0x14, 0x64, 0xfb, 0xb4, 0xcb, 0x36, 0xde, 0x39, 0xc1, 0xb0, 0xa2, 0xb0, 0xd8, 0x1a, 0xd5, 0x3c, 0x4e, 0x75, 0x5f, 0x27, 0x07, 0x37, 0x7d, 0xd4, 0x1b, 0x31, 0x9e, 0x60, 0xf8, 0x3b, 0x4f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlespawntreasurepacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_spawntreasurepacket_0e301fe3b0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x0e, 0x30, 0x1f, 0xe3, 0xb0, 0xf4, 0x00, 0xf9, 0x33, 0x1c, 0x3d, 0xb1, 0x77, 0xcf, 0x81, 0xd8 } };
    const AnNativeHash contract = { { 0x59, 0x29, 0xcd, 0xff, 0x74, 0x9b, 0x47, 0x50, 0xa9, 0x6a, 0xe5, 0xff, 0x56, 0x15, 0xdb, 0x77, 0x94, 0x0b, 0x50, 0x55, 0xe9, 0x56, 0x51, 0x41, 0x22, 0x45, 0x02, 0xb9, 0x85, 0x49, 0x84, 0x60 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlespectatorlistpacket_ffxivclientstructs_ffxiv_client_game_network_spectatorlistpacket_66d8f1bdab(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x66, 0xd8, 0xf1, 0xbd, 0xab, 0x56, 0xb8, 0x89, 0x91, 0x1e, 0x38, 0xcc, 0x19, 0x37, 0x18, 0xdd } };
    const AnNativeHash contract = { { 0xdf, 0x72, 0xfc, 0x9e, 0x8a, 0xa2, 0x99, 0xb1, 0x47, 0x53, 0xf7, 0x3f, 0xb9, 0x68, 0x2c, 0x5d, 0x8c, 0x0b, 0x9e, 0x2d, 0x12, 0xd2, 0xdd, 0x23, 0x49, 0xa1, 0xff, 0xe0, 0xb7, 0x19, 0xc6, 0x8a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_handlezoneinitpacket_system_uint32_ffxivclientstructs_ffxiv_client_game_network_zoneinitpacket__system_byte_7e9045b45f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x7e, 0x90, 0x45, 0xb4, 0x5f, 0xc0, 0x43, 0x40, 0x24, 0xff, 0x02, 0x95, 0x6b, 0xc0, 0xc1, 0x9f } };
    const AnNativeHash contract = { { 0xdc, 0xeb, 0x6d, 0x2a, 0x56, 0x08, 0x5a, 0xfc, 0x6d, 0x41, 0x5e, 0xf1, 0xd3, 0xe2, 0xd0, 0x57, 0x5b, 0x63, 0x32, 0x88, 0x76, 0x5e, 0xd4, 0x5c, 0x22, 0xe4, 0x95, 0x5c, 0xca, 0xc1, 0xea, 0xad } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_network_packetdispatcher_onreceivepacket_system_uint32_system_intptr_4848d835d1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x48, 0x48, 0xd8, 0x35, 0xd1, 0x58, 0xf2, 0x62, 0x6d, 0xb7, 0x53, 0x97, 0x3c, 0x2b, 0x0c, 0xe9 } };
    const AnNativeHash contract = { { 0xfe, 0x21, 0xee, 0x49, 0x5c, 0x48, 0x54, 0x8d, 0x46, 0xc6, 0xea, 0xd5, 0x4f, 0xe4, 0x27, 0x35, 0x7b, 0xa5, 0x66, 0xf3, 0xd3, 0x2a, 0x35, 0x37, 0xe1, 0xa1, 0xa5, 0x1b, 0x08, 0x1c, 0xd5, 0xdb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getelapsedtime_system_single_a7ad0b3b57(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa7, 0xad, 0x0b, 0x3b, 0x57, 0x07, 0xed, 0xa2, 0xed, 0x7b, 0x98, 0x96, 0x36, 0xd0, 0x8e, 0xb6 } };
    const AnNativeHash contract = { { 0xcc, 0x59, 0x14, 0xae, 0x31, 0xce, 0xa3, 0x3f, 0xe7, 0xd5, 0x8d, 0x5c, 0xc7, 0x67, 0x09, 0xe5, 0xcf, 0x23, 0x0f, 0xba, 0xec, 0x9c, 0xc9, 0x0a, 0xd5, 0xd8, 0x77, 0x00, 0x8e, 0xd2, 0x6b, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getfadeinduration_system_uint32_fd348c043d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfd, 0x34, 0x8c, 0x04, 0x3d, 0x8f, 0x48, 0xb4, 0xfb, 0xb4, 0xec, 0xa3, 0x24, 0xf7, 0xa6, 0x18 } };
    const AnNativeHash contract = { { 0xc5, 0x00, 0xf7, 0x2a, 0x2e, 0xe7, 0xa6, 0x4a, 0x89, 0x87, 0x7b, 0x9d, 0x42, 0xe5, 0xa8, 0x31, 0x8c, 0x39, 0xdb, 0x28, 0x76, 0x11, 0x44, 0xfd, 0xad, 0x89, 0xf7, 0x90, 0xd8, 0xfc, 0xf4, 0x5b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getfadeinenabled_system_boolean_fdbba6a46d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfd, 0xbb, 0xa6, 0xa4, 0x6d, 0xea, 0x2f, 0xa3, 0xab, 0xa8, 0xbb, 0x3a, 0x80, 0xc1, 0x41, 0xb9 } };
    const AnNativeHash contract = { { 0x83, 0x26, 0xe9, 0x25, 0x9d, 0x39, 0xd8, 0x6c, 0xde, 0xe3, 0x59, 0x32, 0x94, 0x38, 0xe6, 0x99, 0xdb, 0x53, 0x35, 0x88, 0xeb, 0x6b, 0xdf, 0x17, 0x66, 0x1c, 0x77, 0x4c, 0x7f, 0x60, 0x13, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getisautoreleaseenabled_system_boolean_5f8ce0615a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5f, 0x8c, 0xe0, 0x61, 0x5a, 0xec, 0x7c, 0x97, 0xeb, 0xb3, 0xb6, 0x96, 0x3d, 0xa8, 0x15, 0x7e } };
    const AnNativeHash contract = { { 0x38, 0x6c, 0x6d, 0xa2, 0x84, 0x6d, 0x1d, 0x4e, 0x01, 0xbd, 0x05, 0x8a, 0x19, 0xfb, 0xee, 0xb4, 0xb2, 0x3b, 0xf9, 0x94, 0x21, 0x5e, 0xfa, 0xd4, 0x32, 0x82, 0x87, 0x77, 0x92, 0xf6, 0x9c, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getisfadingout_system_boolean_801d468030(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x80, 0x1d, 0x46, 0x80, 0x30, 0x09, 0xae, 0x2e, 0x09, 0x3a, 0x83, 0x2e, 0x8f, 0xa2, 0x6e, 0xeb } };
    const AnNativeHash contract = { { 0xaf, 0x99, 0x7e, 0x4f, 0x58, 0xaf, 0xac, 0x20, 0x82, 0xe3, 0xad, 0x08, 0x14, 0x0d, 0x9d, 0x96, 0xe6, 0x01, 0x10, 0x51, 0xd0, 0xc1, 0xda, 0x63, 0x78, 0x28, 0x7b, 0x21, 0x9e, 0x64, 0xf1, 0xb1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_sound_isounddata_getisloadingsoundresource_system_boolean_3f03c4e299(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x3f, 0x03, 0xc4, 0xe2, 0x99, 0xaa, 0xec, 0x22, 0xbb, 0xae, 0x4a, 0x21, 0xfe, 0x6e, 0x1e, 0x3a } };
    const AnNativeHash contract = { { 0x01, 0x0c, 0x14, 0xe2, 0xdb, 0x1f, 0xf5, 0x3c, 0xd9, 0xfa, 0x13, 0x05, 0xd4, 0x77, 0x92, 0xc3, 0x82, 0x09, 0x88, 0x74, 0x77, 0x7e, 0xc9, 0x9f, 0x76, 0xba, 0x09, 0x44, 0x23, 0xc7, 0x05, 0x98 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

