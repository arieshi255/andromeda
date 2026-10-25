#ifndef ANDROMEDA_FFXIV_NATIVE_044_H
#define ANDROMEDA_FFXIV_NATIVE_044_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonitemdetail_updategrouppositions_ffxivclientstructs_ffxiv_component_gui_numberarraydata__ffxivclientstructs_ffxiv_component_gui_stringarraydata_6795650fe5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x67, 0x95, 0x65, 0x0f, 0xe5, 0x48, 0xb5, 0x2c, 0xad, 0x8e, 0x29, 0xe2, 0x7d, 0x80, 0x2d, 0xd8 } };
    const AnNativeHash contract = { { 0xbe, 0x02, 0x92, 0xb6, 0x67, 0x1d, 0x6d, 0x15, 0x5e, 0xb4, 0x80, 0x30, 0xf2, 0xc5, 0xc8, 0x4a, 0x83, 0xe3, 0xe9, 0x9d, 0xca, 0xdb, 0x78, 0xb5, 0x40, 0xfd, 0x43, 0xf3, 0x91, 0xef, 0xcf, 0xe4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonitemsearch_runsearch_system_boolean_82c912d8c3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x82, 0xc9, 0x12, 0xd8, 0xc3, 0x3e, 0xd5, 0xba, 0x15, 0x58, 0xa0, 0x51, 0xcb, 0xa3, 0xc1, 0x79 } };
    const AnNativeHash contract = { { 0xff, 0xf8, 0x2b, 0x67, 0x84, 0x8e, 0xc1, 0x1e, 0x53, 0x90, 0xca, 0x7e, 0x4c, 0xcc, 0x8c, 0x40, 0xdc, 0x23, 0x68, 0xc8, 0xde, 0xeb, 0xbf, 0xbb, 0xf7, 0xe2, 0x17, 0x6c, 0xa0, 0xac, 0x36, 0x75 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonlisticon_setpage_system_int32_c1f0b0d570(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xc1, 0xf0, 0xb0, 0xd5, 0x70, 0x41, 0xcc, 0xf9, 0xb2, 0x8c, 0xcd, 0x49, 0x35, 0x78, 0xee, 0xb3 } };
    const AnNativeHash contract = { { 0x5a, 0xea, 0xb3, 0xad, 0x53, 0x48, 0xc4, 0x3a, 0x70, 0xf6, 0x0f, 0xbf, 0xa0, 0xcc, 0x74, 0x04, 0xb3, 0xa2, 0xf7, 0x9d, 0x95, 0x59, 0xf2, 0x8d, 0xd4, 0x37, 0x4d, 0xd6, 0x3f, 0xa6, 0xa0, 0xf7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonmaincross_refreshcurrentitemnodes_4055437403(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x40, 0x55, 0x43, 0x74, 0x03, 0x24, 0xf3, 0xb1, 0x1a, 0x61, 0x91, 0xa9, 0xcb, 0x53, 0xcb, 0xcc } };
    const AnNativeHash contract = { { 0xff, 0xd1, 0xfe, 0xf2, 0x34, 0xe6, 0xc4, 0xcd, 0xac, 0x64, 0xae, 0x26, 0x1f, 0xf7, 0x3c, 0x61, 0xd0, 0xf4, 0xcf, 0xd7, 0x5c, 0xc9, 0xfe, 0x74, 0xb4, 0x3c, 0x29, 0xa5, 0x92, 0x8f, 0x2b, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonmaincross_stdvectorcommanddatainsert_ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata___ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata_beef7949bf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xbe, 0xef, 0x79, 0x49, 0xbf, 0xcd, 0x58, 0xa6, 0x04, 0xa2, 0xe9, 0xfb, 0x71, 0x4d, 0xac, 0x53 } };
    const AnNativeHash contract = { { 0x96, 0x58, 0x3d, 0x58, 0x74, 0xf8, 0x24, 0x3a, 0x34, 0xe7, 0x97, 0x0a, 0x27, 0xd9, 0x7b, 0x2c, 0x44, 0x47, 0x55, 0x0b, 0x28, 0x73, 0xb8, 0x40, 0xaf, 0x0a, 0x2f, 0x2d, 0x35, 0x99, 0xf0, 0xb0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonmaincross_updatehelptext_system_boolean_f6648b2b6d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xf6, 0x64, 0x8b, 0x2b, 0x6d, 0x65, 0xdc, 0xbb, 0xd7, 0x9c, 0x0f, 0x5c, 0x57, 0xbc, 0xb5, 0x61 } };
    const AnNativeHash contract = { { 0xcf, 0x1d, 0x51, 0x38, 0xea, 0x82, 0xd0, 0xee, 0x35, 0x74, 0x5f, 0xd2, 0x81, 0x59, 0xae, 0x35, 0x6d, 0x83, 0x06, 0xce, 0xa5, 0x58, 0x0f, 0x1c, 0x58, 0x1a, 0x3a, 0x86, 0xef, 0x50, 0x02, 0x42 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonminionmountbase_switchtofavorites_db87edd0f5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdb, 0x87, 0xed, 0xd0, 0xf5, 0x83, 0x2c, 0x96, 0xbf, 0x27, 0xba, 0xb3, 0x51, 0x54, 0xe8, 0xff } };
    const AnNativeHash contract = { { 0x0e, 0x99, 0x19, 0x4c, 0xa4, 0x3a, 0x64, 0xc2, 0xcb, 0x06, 0x9b, 0xd7, 0x71, 0x99, 0x2f, 0xea, 0x24, 0xbb, 0x70, 0x7a, 0xf3, 0xf6, 0x11, 0xed, 0xf1, 0x34, 0xad, 0x72, 0x0c, 0xbe, 0x7c, 0x1b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonnameplate_bakeplaterenderer_allocatebake_ffxivclientstructs_ffxiv_client_ui_addonnameplate_nameplateobject___system_boolean_425fe13072(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x42, 0x5f, 0xe1, 0x30, 0x72, 0x65, 0x9a, 0x9c, 0x42, 0x50, 0x71, 0x4f, 0xa9, 0xf5, 0x02, 0xbb } };
    const AnNativeHash contract = { { 0x46, 0xdf, 0x00, 0x37, 0x26, 0xd6, 0xe9, 0x8d, 0x9d, 0xfd, 0xbe, 0x9a, 0xe1, 0xcd, 0x14, 0xfb, 0x71, 0xac, 0xee, 0x84, 0xc4, 0x60, 0x5e, 0x99, 0xce, 0x6e, 0x8e, 0xe0, 0x5e, 0x18, 0x67, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonnameplate_bakeplaterenderer_draw_ffxivclientstructs_ffxiv_component_gui_atktextnode_8d01675612(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x8d, 0x01, 0x67, 0x56, 0x12, 0xf7, 0xee, 0x9f, 0x7a, 0xa9, 0x5c, 0xc3, 0x3c, 0xcf, 0x87, 0x21 } };
    const AnNativeHash contract = { { 0x3e, 0x23, 0xb3, 0xc9, 0x5a, 0x73, 0x6b, 0x69, 0x0e, 0xa1, 0x70, 0x41, 0xb6, 0x8a, 0x0a, 0x28, 0x0f, 0x32, 0x06, 0x9d, 0x00, 0x93, 0xa1, 0x35, 0xb1, 0xb7, 0x52, 0x72, 0xac, 0x1d, 0x07, 0xaa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonnameplate_bakeplaterenderer_drawbaked_ffxivclientstructs_ffxiv_component_gui_atktextnode__ffxivclientstructs_ffxiv_client_ui_addonnameplate_bakedata_f080396966(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xf0, 0x80, 0x39, 0x69, 0x66, 0x13, 0x89, 0x0a, 0x66, 0xf1, 0xb8, 0x13, 0x3f, 0xc8, 0x23, 0xeb } };
    const AnNativeHash contract = { { 0x7b, 0x82, 0xd1, 0xf8, 0xf3, 0x55, 0xc3, 0x08, 0xd5, 0xac, 0x27, 0xd8, 0x84, 0x00, 0x3d, 0x12, 0x94, 0x77, 0x5d, 0x56, 0xda, 0x97, 0x7a, 0xcc, 0xe0, 0x24, 0x71, 0x4f, 0xe2, 0x00, 0xb1, 0x27 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonnameplate_bakeplaterenderer_preparenode_ffxivclientstructs_ffxiv_client_ui_addonnameplate_textdrawarea__ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fontset__ffxivclientstructs_ffxiv_component_gui_atktextnode_973f2fa640(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x97, 0x3f, 0x2f, 0xa6, 0x40, 0x00, 0x0c, 0x74, 0x58, 0x96, 0x48, 0xbc, 0x13, 0x6a, 0xa1, 0x73 } };
    const AnNativeHash contract = { { 0xa8, 0x76, 0x16, 0xa1, 0xf2, 0x97, 0xc0, 0x79, 0x18, 0x70, 0x6b, 0xa4, 0xb4, 0xa2, 0x54, 0x50, 0xbc, 0xc0, 0xda, 0x39, 0x52, 0xe1, 0x11, 0x92, 0x7b, 0xf4, 0xb2, 0x51, 0xaf, 0x38, 0xa0, 0x19 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonnameplate_updateallnameplates_953b271c23(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x95, 0x3b, 0x27, 0x1c, 0x23, 0x9a, 0x0f, 0x48, 0xe6, 0xe0, 0x24, 0x63, 0x0c, 0xed, 0x24, 0x27 } };
    const AnNativeHash contract = { { 0xfa, 0x4e, 0x93, 0x00, 0xc8, 0xb7, 0xd2, 0xa6, 0xe2, 0x3a, 0xdd, 0x87, 0x49, 0xc7, 0xb7, 0x2e, 0xaf, 0xc8, 0x2c, 0x4c, 0x8d, 0xd1, 0xc1, 0xed, 0x14, 0xa9, 0xa6, 0x1f, 0x45, 0x60, 0xb4, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonpvpcharacter_updateclasses_ffxivclientstructs_ffxiv_component_gui_numberarraydata___ffxivclientstructs_ffxiv_component_gui_stringarraydata_e662b8093b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xe6, 0x62, 0xb8, 0x09, 0x3b, 0x65, 0x32, 0x6d, 0xc9, 0xc1, 0xa6, 0x5d, 0x66, 0x72, 0xc4, 0x1f } };
    const AnNativeHash contract = { { 0xa0, 0x8f, 0x8b, 0x94, 0x50, 0xe2, 0xdc, 0xec, 0xd6, 0xa1, 0x79, 0x41, 0x94, 0x24, 0x62, 0x00, 0xc9, 0x1b, 0xbd, 0x17, 0x21, 0xd1, 0x41, 0x2b, 0x67, 0x89, 0xaf, 0x23, 0x74, 0xc0, 0x00, 0x8b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonrecipemateriallist_setwindowlock_system_boolean_d17baf0d44(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xd1, 0x7b, 0xaf, 0x0d, 0x44, 0x67, 0xe7, 0xb2, 0x15, 0xe7, 0x9c, 0x84, 0x77, 0xd5, 0x30, 0x05 } };
    const AnNativeHash contract = { { 0xbd, 0xee, 0x47, 0xf1, 0x66, 0xbb, 0xe8, 0x65, 0x1b, 0x88, 0x1f, 0x7f, 0x46, 0xbc, 0x4e, 0xc8, 0xfe, 0xbc, 0x88, 0xc4, 0xf9, 0x41, 0x6f, 0x18, 0x20, 0x64, 0x0f, 0x4e, 0x03, 0xbe, 0xa2, 0xa5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonsalvageitemselector_populatesalvageitemlistitem_system_int32_ffxivclientstructs_ffxiv_component_gui_atkresnode___ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitemrenderer_44e5eadc48(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x44, 0xe5, 0xea, 0xdc, 0x48, 0x73, 0xb9, 0x97, 0xe9, 0x4e, 0x8b, 0xf5, 0x9f, 0x8c, 0x20, 0x51 } };
    const AnNativeHash contract = { { 0xb4, 0xad, 0xea, 0x6c, 0x35, 0x5b, 0x33, 0x05, 0x84, 0x07, 0xdb, 0xb5, 0x08, 0xd6, 0x4a, 0x5b, 0x1a, 0xab, 0x57, 0x64, 0xb3, 0xb3, 0x67, 0x10, 0x3c, 0x41, 0x6e, 0xd7, 0xda, 0x68, 0xed, 0x70 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_addonsatisfactionlist_settab_system_int32_system_boolean_308eb5c70d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x30, 0x8e, 0xb5, 0xc7, 0x0d, 0x22, 0x90, 0xee, 0xdd, 0x92, 0xb9, 0x89, 0xd3, 0xe9, 0x2d, 0x4a } };
    const AnNativeHash contract = { { 0x35, 0x32, 0x74, 0x6b, 0xcc, 0x24, 0x92, 0xed, 0xe3, 0xef, 0x6a, 0xd9, 0xbe, 0x86, 0xee, 0xbf, 0x29, 0x2f, 0xff, 0x54, 0x18, 0xec, 0xe1, 0x3a, 0xf6, 0x17, 0x26, 0x85, 0x71, 0x31, 0xf3, 0x99 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentalarm_deletealarm_system_byte_system_boolean_ee58040b03(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xee, 0x58, 0x04, 0x0b, 0x03, 0x22, 0xc5, 0xdf, 0x5f, 0x54, 0xc7, 0x2c, 0xd4, 0xc0, 0x08, 0x47 } };
    const AnNativeHash contract = { { 0x4e, 0xd6, 0x39, 0x55, 0x45, 0x04, 0xd1, 0xd8, 0x81, 0x84, 0xd1, 0xb8, 0x3e, 0xcd, 0x15, 0x13, 0x89, 0x82, 0x00, 0x9b, 0xeb, 0xa8, 0x1a, 0x13, 0x81, 0x9c, 0x0a, 0xd7, 0x4a, 0x7c, 0x78, 0xe1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentalarm_deleteallalarms_c52bf449e1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xc5, 0x2b, 0xf4, 0x49, 0xe1, 0x86, 0xe9, 0x87, 0xb4, 0xc0, 0xfb, 0x5a, 0xae, 0x5e, 0x8f, 0x4d } };
    const AnNativeHash contract = { { 0x37, 0xc1, 0x0b, 0x65, 0x30, 0x19, 0xca, 0x84, 0x0a, 0xb4, 0xf3, 0x68, 0x24, 0xd6, 0x45, 0x76, 0xda, 0xba, 0xdc, 0x67, 0xee, 0x07, 0x2b, 0x71, 0x1b, 0x2d, 0x56, 0x6b, 0xd3, 0x75, 0x80, 0x9f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentaozcontentbriefing_isweeklychallengecomplete_system_byte__system_boolean_43a3d45989(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x43, 0xa3, 0xd4, 0x59, 0x89, 0x11, 0x46, 0x5d, 0x1f, 0x35, 0x3a, 0x04, 0x3d, 0x7d, 0xc5, 0xa6 } };
    const AnNativeHash contract = { { 0xb5, 0xf3, 0x4f, 0xe5, 0xb6, 0xb1, 0x85, 0x64, 0x99, 0x3d, 0x3a, 0x5b, 0xc9, 0xcd, 0x83, 0x8b, 0xc6, 0xdd, 0x46, 0x1d, 0x03, 0x02, 0x76, 0x78, 0xf9, 0x09, 0xb2, 0xf4, 0x2e, 0x45, 0x07, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentarchiveitem_viewarchiveitem_system_uint32_020fc133ba(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x02, 0x0f, 0xc1, 0x33, 0xba, 0xdf, 0x53, 0xa8, 0x89, 0xee, 0x38, 0x38, 0xd2, 0x42, 0x55, 0x31 } };
    const AnNativeHash contract = { { 0x75, 0xfd, 0x6d, 0x03, 0x33, 0x44, 0xd7, 0x81, 0x48, 0x8f, 0x21, 0x86, 0xf3, 0x13, 0x78, 0xcb, 0xa1, 0x19, 0x48, 0xf8, 0x63, 0x24, 0xea, 0xf7, 0x87, 0x26, 0xd1, 0xa5, 0x1f, 0x09, 0xc9, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditor_openforgearset_system_int32_3408cdb61b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x34, 0x08, 0xcd, 0xb6, 0x1b, 0xbc, 0x25, 0x34, 0x40, 0xc8, 0x6f, 0x98, 0x25, 0x10, 0x51, 0x7a } };
    const AnNativeHash contract = { { 0x19, 0x3a, 0x02, 0x08, 0xca, 0xfe, 0xb3, 0x5f, 0x8b, 0xbd, 0x75, 0x05, 0xf6, 0x14, 0xa1, 0xad, 0x8e, 0xf3, 0xc1, 0xbf, 0x5a, 0x59, 0x15, 0x5a, 0xd1, 0x2e, 0x94, 0x06, 0x2d, 0x90, 0xa6, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_getpresetindex_system_uint16_system_uint16_system_uint16__system_int32_7167d8a202(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint16_t arg1, uint16_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    const AnNativeBindingId binding = { { 0x71, 0x67, 0xd8, 0xa2, 0x02, 0x25, 0xe1, 0x12, 0x35, 0xa3, 0x7d, 0xe3, 0x6e, 0x76, 0x63, 0xa0 } };
    const AnNativeHash contract = { { 0x1c, 0xd7, 0x10, 0x60, 0x83, 0x46, 0x78, 0x61, 0xb9, 0x76, 0x9b, 0xcc, 0x68, 0x7c, 0x7f, 0x49, 0x8a, 0xe3, 0xc0, 0x6e, 0xc5, 0xd9, 0xd0, 0x28, 0x84, 0x39, 0x99, 0x5e, 0xb2, 0xbe, 0x30, 0x11 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_save_dba2c5c928(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdb, 0xa2, 0xc5, 0xc9, 0x28, 0x37, 0xdf, 0xf5, 0xa3, 0x02, 0x7c, 0x00, 0xe3, 0x0d, 0x86, 0xc1 } };
    const AnNativeHash contract = { { 0xd1, 0x35, 0x56, 0xff, 0x5c, 0xfc, 0xd1, 0x6b, 0x4f, 0xba, 0x08, 0xcf, 0x43, 0x84, 0x94, 0xac, 0xb9, 0x5a, 0xc5, 0xe3, 0x7a, 0xf1, 0x24, 0xef, 0xde, 0x29, 0xa2, 0x42, 0x3f, 0x17, 0x07, 0xb4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_setaccent_system_int32__system_boolean_4a33737442(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x4a, 0x33, 0x73, 0x74, 0x42, 0x1e, 0x05, 0xab, 0xe1, 0xbd, 0x56, 0x8a, 0xd9, 0x84, 0xeb, 0x0a } };
    const AnNativeHash contract = { { 0xcd, 0xf5, 0x8c, 0xce, 0xe4, 0x82, 0xe1, 0x0a, 0xe7, 0x51, 0x09, 0xc8, 0xc4, 0x8f, 0x5d, 0x03, 0xc8, 0xdb, 0xb3, 0x4c, 0xe9, 0x4f, 0x6b, 0x7c, 0x36, 0x9a, 0xaf, 0xf5, 0xca, 0x95, 0x32, 0x79 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_setframe_system_int32__system_boolean_725fb6c6d4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0x72, 0x5f, 0xb6, 0xc6, 0xd4, 0xe9, 0x86, 0xa6, 0x16, 0x38, 0xae, 0x13, 0x82, 0x0f, 0xe5, 0x29 } };
    const AnNativeHash contract = { { 0xad, 0x82, 0xe3, 0x6d, 0x93, 0xcd, 0x50, 0x8b, 0x08, 0x2f, 0xc1, 0x89, 0xc0, 0x05, 0x3b, 0x27, 0x53, 0xae, 0x09, 0xd7, 0x1a, 0x88, 0x26, 0xf4, 0x74, 0xb5, 0x86, 0x0a, 0x04, 0x5c, 0xd5, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentbannereditorstate_sethaschanged_system_boolean_793f07894b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x79, 0x3f, 0x07, 0x89, 0x4b, 0x86, 0x6a, 0x2a, 0xe6, 0x54, 0x7e, 0xd0, 0x2d, 0x8c, 0x87, 0x41 } };
    const AnNativeHash contract = { { 0xa7, 0xfd, 0xcc, 0xb8, 0xc9, 0x8b, 0xa0, 0xeb, 0x70, 0xd1, 0x48, 0xa0, 0xca, 0x31, 0x47, 0xf6, 0x51, 0x2f, 0x07, 0xfe, 0x5d, 0x0d, 0x56, 0x38, 0xc6, 0x19, 0x83, 0x4a, 0xd4, 0x15, 0x51, 0x8b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentcatch_updatecatch_system_uint32_system_boolean_system_uint16_system_byte_system_byte_system_byte_system_byte_system_boolean_system_boolean_system_byte_system_byte_3ba8989931(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, uint16_t arg2, uint8_t arg3, uint8_t arg4, uint8_t arg5, uint8_t arg6, uint8_t arg7, uint8_t arg8, uint8_t arg9, uint8_t arg10, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[11];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    arguments[5] = andromeda_ffxiv_pack_u8(arg5);
    arguments[6] = andromeda_ffxiv_pack_u8(arg6);
    arguments[7] = andromeda_ffxiv_pack_u8(arg7);
    arguments[8] = andromeda_ffxiv_pack_u8(arg8);
    arguments[9] = andromeda_ffxiv_pack_u8(arg9);
    arguments[10] = andromeda_ffxiv_pack_u8(arg10);
    const AnNativeBindingId binding = { { 0x3b, 0xa8, 0x98, 0x99, 0x31, 0x5a, 0xbe, 0x7b, 0x10, 0x82, 0x28, 0x54, 0x60, 0xe3, 0x30, 0x40 } };
    const AnNativeHash contract = { { 0x91, 0x9b, 0x3c, 0x1f, 0xbf, 0x12, 0x96, 0xa9, 0xfc, 0x88, 0xbf, 0x01, 0x2c, 0x3c, 0xa0, 0x86, 0x60, 0x1b, 0xb8, 0x4f, 0x01, 0xd7, 0x05, 0xcc, 0xc9, 0xbd, 0x87, 0xee, 0x4e, 0xe4, 0x0d, 0xa1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 11, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentcharacard_opencharacardforcontentid_system_uint64_4d2417a086(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    const AnNativeBindingId binding = { { 0x4d, 0x24, 0x17, 0xa0, 0x86, 0x55, 0xca, 0x55, 0xba, 0xf3, 0x3a, 0x9a, 0x5f, 0xf3, 0x7e, 0xc4 } };
    const AnNativeHash contract = { { 0xa2, 0x80, 0xca, 0x96, 0x0f, 0x90, 0xfc, 0x29, 0x0e, 0xe3, 0x11, 0xcc, 0x94, 0xcf, 0xfc, 0x5f, 0x7a, 0xa4, 0x0e, 0xec, 0x71, 0xe9, 0x7d, 0x9a, 0x74, 0x30, 0x10, 0x94, 0x0a, 0x4c, 0x9c, 0x0a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentcharacard_opencharacardforobject_ffxivclientstructs_ffxiv_client_game_object_gameobject_1cec028729(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x1c, 0xec, 0x02, 0x87, 0x29, 0xd9, 0x1b, 0x4d, 0x90, 0xab, 0x6f, 0xbe, 0xf7, 0x9c, 0xe4, 0xa8 } };
    const AnNativeHash contract = { { 0x64, 0x96, 0xe2, 0xee, 0xc1, 0xdd, 0x40, 0x74, 0xc8, 0x3d, 0x26, 0x90, 0xd5, 0x8d, 0xf5, 0x8e, 0xe5, 0xb8, 0xc8, 0xe3, 0xe8, 0xa1, 0x22, 0xcf, 0x24, 0x37, 0xca, 0xf1, 0xf2, 0x63, 0xbc, 0x7a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentcharacard_opencharacardforpacket_ffxivclientstructs_ffxiv_client_game_network_characardpacket__system_boolean_d00ec6f11a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xd0, 0x0e, 0xc6, 0xf1, 0x1a, 0x57, 0x19, 0xf1, 0x1d, 0x83, 0xd5, 0x0a, 0x75, 0x86, 0xbe, 0x6b } };
    const AnNativeHash contract = { { 0x09, 0x46, 0x3c, 0x08, 0xba, 0xb3, 0x5e, 0x18, 0x43, 0xe8, 0xbe, 0x32, 0xba, 0x4f, 0xeb, 0x41, 0x90, 0x53, 0xc2, 0x06, 0xe6, 0x9c, 0xf5, 0xbf, 0x2a, 0x80, 0xff, 0xab, 0xab, 0xb8, 0x62, 0x8a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentchatlog_hidelogwindow_3d93b185b8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x3d, 0x93, 0xb1, 0x85, 0xb8, 0x5f, 0x40, 0xf7, 0x67, 0x78, 0x63, 0x6d, 0x11, 0xb6, 0xad, 0x4a } };
    const AnNativeHash contract = { { 0x9c, 0x42, 0x7e, 0x20, 0xc5, 0xb6, 0x50, 0x5e, 0xfb, 0x18, 0x90, 0xa9, 0x79, 0xc9, 0x53, 0x2a, 0x0f, 0xce, 0xab, 0xed, 0xab, 0xc9, 0x4d, 0x3d, 0xe0, 0x0d, 0xe2, 0x93, 0x9c, 0x89, 0x04, 0x6f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_ui_agent_agentchatlog_inserttextcommandparam_system_uint32_system_boolean__system_boolean_ed657a9456(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xed, 0x65, 0x7a, 0x94, 0x56, 0x12, 0x96, 0x12, 0xc5, 0x1b, 0x9a, 0xf7, 0xfb, 0x3d, 0x6b, 0x8f } };
    const AnNativeHash contract = { { 0x47, 0xb8, 0xae, 0xb0, 0x37, 0x01, 0x7f, 0x03, 0xe5, 0x02, 0xcf, 0x66, 0x5c, 0x02, 0x90, 0x45, 0xf6, 0x7d, 0xb9, 0x22, 0x0b, 0x77, 0x5b, 0x3e, 0xa4, 0x82, 0x49, 0x4f, 0x51, 0x03, 0xd2, 0xe8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

