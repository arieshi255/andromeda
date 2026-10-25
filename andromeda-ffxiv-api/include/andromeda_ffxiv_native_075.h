#ifndef ANDROMEDA_FFXIV_NATIVE_075_H
#define ANDROMEDA_FFXIV_NATIVE_075_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkeventdispatcher_removeevent_ffxivclientstructs_ffxiv_component_gui_atkevent_302ad1ed65(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x30, 0x2a, 0xd1, 0xed, 0x65, 0x20, 0xff, 0xd0, 0x24, 0x82, 0x82, 0x8f, 0x37, 0x87, 0x0a, 0xac } };
    const AnNativeHash contract = { { 0x7d, 0xd9, 0x29, 0x8b, 0x32, 0x44, 0xfc, 0xca, 0xdf, 0x3a, 0x15, 0xae, 0x87, 0x3e, 0x4b, 0x4d, 0xaf, 0x21, 0x7c, 0xce, 0x36, 0x99, 0x5e, 0x2a, 0xa1, 0xb7, 0xf4, 0x2d, 0x85, 0xc9, 0xa7, 0xce } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkeventlistener_dtor_system_byte__ffxivclientstructs_ffxiv_component_gui_atkeventlistener_5cf5d919a4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x5c, 0xf5, 0xd9, 0x19, 0xa4, 0xc7, 0xef, 0x1d, 0xe9, 0xb7, 0x91, 0xcb, 0xf3, 0xa5, 0x01, 0x4e } };
    const AnNativeHash contract = { { 0x6c, 0xf1, 0x27, 0x46, 0xb3, 0xcd, 0xf1, 0x4f, 0x6c, 0x08, 0x76, 0xce, 0x6c, 0xf7, 0xf6, 0xef, 0x14, 0x66, 0xd5, 0x10, 0x66, 0xac, 0x36, 0xad, 0xd9, 0x55, 0xd1, 0xe9, 0xb5, 0x53, 0x55, 0x0c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkeventmanager_clearevents_f137ede4cc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf1, 0x37, 0xed, 0xe4, 0xcc, 0x41, 0x13, 0x21, 0xd3, 0x89, 0x55, 0x09, 0x04, 0xb8, 0xff, 0x3a } };
    const AnNativeHash contract = { { 0xcf, 0xc2, 0x30, 0x47, 0x20, 0xaa, 0xa2, 0x66, 0xaa, 0x80, 0x67, 0x85, 0xb5, 0xd3, 0x98, 0xa4, 0xea, 0xe1, 0x63, 0x09, 0x8c, 0x4c, 0x4f, 0xf8, 0x24, 0x4f, 0x94, 0x12, 0x68, 0x09, 0x6a, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkexternalinterface_callhandler_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_system_uint32_ffxivclientstructs_ffxiv_component_gui_atkvalue___ffxivclientstructs_ffxiv_component_gui_atkvalue_8e19d6f3a7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, uint32_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x8e, 0x19, 0xd6, 0xf3, 0xa7, 0xf6, 0x7f, 0x7f, 0x4e, 0xb9, 0x09, 0x15, 0x34, 0x26, 0xc8, 0xaa } };
    const AnNativeHash contract = { { 0x60, 0x69, 0xd1, 0x3b, 0xcb, 0xab, 0x98, 0x74, 0x3c, 0x63, 0x90, 0xa0, 0xc8, 0x8a, 0x23, 0xec, 0x15, 0x74, 0x97, 0x94, 0xc5, 0xfc, 0x8d, 0x4c, 0x81, 0xea, 0xf8, 0xc2, 0xcb, 0xb0, 0x41, 0xb2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkexternalinterface_playsoundeffect_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_int32_e9e6e4c105(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0xe9, 0xe6, 0xe4, 0xc1, 0x05, 0x48, 0x79, 0xb0, 0x31, 0x37, 0xdb, 0x9d, 0xcc, 0x93, 0x9f, 0xda } };
    const AnNativeHash contract = { { 0x4e, 0x89, 0x82, 0x66, 0x44, 0x42, 0x30, 0x59, 0xa5, 0xf8, 0x15, 0x65, 0x8b, 0x23, 0xc9, 0xd4, 0x10, 0x58, 0xcf, 0x29, 0xe4, 0x59, 0xcf, 0xf3, 0x14, 0x0c, 0x92, 0x67, 0x7a, 0x29, 0x8b, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontanalyzerbase_layoutcharacter_system_byte___ffxivclientstructs_ffxiv_component_gui_atkfontanalyzerstate___system_byte_48202c9ae8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x48, 0x20, 0x2c, 0x9a, 0xe8, 0x93, 0x18, 0xae, 0x4b, 0xb5, 0x71, 0xf4, 0x57, 0x57, 0x9e, 0xb8 } };
    const AnNativeHash contract = { { 0x1a, 0xe3, 0x92, 0x1c, 0xfd, 0xf9, 0xc9, 0x7d, 0x53, 0x8c, 0x28, 0xde, 0x81, 0x81, 0x57, 0x95, 0x59, 0x71, 0x13, 0xfc, 0x09, 0x15, 0x14, 0x3a, 0x61, 0x9d, 0x37, 0x52, 0x0f, 0xf7, 0xf6, 0x56 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontcodemodule_fitunits_system_byte__system_int32_system_int32_system_int32___system_int32_e78157cb1d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, int32_t arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xe7, 0x81, 0x57, 0xcb, 0x1d, 0xf3, 0xd8, 0x9f, 0x8e, 0x67, 0x2e, 0x1b, 0x87, 0x6b, 0x1b, 0x2b } };
    const AnNativeHash contract = { { 0x54, 0x0d, 0xb7, 0x00, 0xed, 0x2b, 0x6c, 0x55, 0xe5, 0xaf, 0x26, 0xbe, 0x69, 0x0a, 0x6d, 0xb8, 0x9c, 0xf6, 0x3f, 0x22, 0x57, 0x97, 0xc1, 0xcf, 0x34, 0x25, 0x53, 0x3e, 0xb7, 0x90, 0x8d, 0x0b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontcodemodule_splitword_system_int32_system_int32_system_byte__system_byte__system_boolean__system_uint32_bb2ffa28bc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, int32_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, uint8_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    const AnNativeBindingId binding = { { 0xbb, 0x2f, 0xfa, 0x28, 0xbc, 0x75, 0x65, 0x69, 0x70, 0xda, 0xd1, 0xf3, 0x16, 0x58, 0x0c, 0x61 } };
    const AnNativeHash contract = { { 0xfc, 0x09, 0xd9, 0x64, 0x0d, 0x29, 0x5c, 0x9c, 0x7b, 0xe4, 0x7a, 0x67, 0xd5, 0x95, 0x24, 0xb7, 0xf9, 0x19, 0x72, 0x10, 0x6a, 0x5e, 0x5a, 0xeb, 0x9c, 0x2b, 0x8a, 0x96, 0x9e, 0xcf, 0x3f, 0xd2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_buildfont_system_uint16__system_int32_71c2f3c9b2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x71, 0xc2, 0xf3, 0xc9, 0xb2, 0xb6, 0x0e, 0x19, 0xc4, 0x7b, 0x9b, 0x89, 0x89, 0x95, 0xb2, 0xb1 } };
    const AnNativeHash contract = { { 0xeb, 0x36, 0x2c, 0x7d, 0x86, 0x6a, 0x98, 0x8a, 0x4d, 0x36, 0x9a, 0xa5, 0xda, 0x83, 0xf9, 0x2d, 0x83, 0x66, 0x7f, 0x78, 0x9e, 0x9e, 0xf2, 0x82, 0x66, 0x6b, 0x70, 0x1a, 0xb4, 0xc9, 0x40, 0xa5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fontset_getglyph_system_uint32_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_font___ffxivclientstructs_ffxiv_component_gui_atkfontmanager_glyph_c955a61cfc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xc9, 0x55, 0xa6, 0x1c, 0xfc, 0xd2, 0x4f, 0x42, 0xcb, 0x91, 0x75, 0x1f, 0xe2, 0xee, 0x21, 0xf5 } };
    const AnNativeHash contract = { { 0xd8, 0xa0, 0xf0, 0x08, 0x7d, 0xc1, 0x07, 0x03, 0x42, 0x67, 0xf0, 0x8f, 0x2a, 0x0a, 0x69, 0xf2, 0x70, 0xf9, 0xc8, 0x68, 0xf6, 0x52, 0x58, 0x27, 0x06, 0x18, 0x5a, 0xc7, 0xc4, 0x95, 0x48, 0x3b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fontset_pickfont_system_boolean__ffxivclientstructs_ffxiv_component_gui_atkfontmanager_font_291eb4d27a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x29, 0x1e, 0xb4, 0xd2, 0x7a, 0x70, 0x74, 0x08, 0x7a, 0x10, 0xc0, 0xba, 0x3f, 0xa4, 0xa1, 0x5b } };
    const AnNativeHash contract = { { 0x88, 0xbf, 0x4b, 0x39, 0x58, 0xb1, 0xb6, 0xc3, 0xbd, 0x2a, 0x73, 0xe0, 0x2c, 0xff, 0xda, 0x96, 0x2e, 0x9c, 0xce, 0xe8, 0x72, 0x40, 0xe8, 0xf9, 0x8c, 0x47, 0xc6, 0xe9, 0xd2, 0x2a, 0xa3, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_gamefonttable_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fonttableentry_5cffd538c5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x5c, 0xff, 0xd5, 0x38, 0xc5, 0xd8, 0x37, 0x6a, 0x52, 0x92, 0x91, 0x3e, 0xf4, 0x22, 0xfe, 0xb6 } };
    const AnNativeHash contract = { { 0x90, 0xf4, 0x0c, 0x77, 0x84, 0x88, 0x43, 0x92, 0x71, 0x42, 0x67, 0x51, 0x9a, 0xf7, 0x78, 0x48, 0x2a, 0xbe, 0x2d, 0x81, 0x48, 0xb7, 0x82, 0x98, 0xf4, 0x50, 0xfa, 0xe1, 0x6f, 0x60, 0x9f, 0xaa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_lobbyfonttablehighresolution_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fonttableentry_76741cd3c8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x76, 0x74, 0x1c, 0xd3, 0xc8, 0x1d, 0xc4, 0x2c, 0xbd, 0x56, 0xc3, 0x72, 0xcd, 0xb2, 0xec, 0x4f } };
    const AnNativeHash contract = { { 0x57, 0xf1, 0x12, 0x7e, 0xa0, 0x2a, 0x41, 0xe0, 0xab, 0x2d, 0x0c, 0x58, 0x40, 0xe3, 0x0f, 0xca, 0xea, 0x63, 0xe4, 0xda, 0x12, 0xcc, 0x02, 0x05, 0x6b, 0x59, 0xd5, 0x48, 0x1b, 0x33, 0x4e, 0x92 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_lobbyfonttablestandardresolution_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_fonttableentry_07ae4059cf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x07, 0xae, 0x40, 0x59, 0xcf, 0xc0, 0xbc, 0x55, 0xd2, 0x09, 0x70, 0x56, 0xff, 0xa6, 0xb3, 0x49 } };
    const AnNativeHash contract = { { 0xe3, 0xe2, 0x15, 0x8d, 0x60, 0x92, 0x7d, 0xe7, 0x8f, 0xec, 0x74, 0x05, 0xc6, 0x87, 0x42, 0xf4, 0x6a, 0x89, 0xe6, 0x4c, 0xb8, 0xb7, 0x76, 0xe1, 0x36, 0x40, 0x3c, 0x30, 0x95, 0x58, 0xe5, 0x75 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_unloadfonts_system_int32_fb9b676ba8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfb, 0x9b, 0x67, 0x6b, 0xa8, 0xbb, 0x3f, 0x06, 0x5e, 0xe6, 0x21, 0xe4, 0xc0, 0x95, 0xd2, 0xdf } };
    const AnNativeHash contract = { { 0x60, 0x95, 0x12, 0x6e, 0x4d, 0x73, 0x29, 0xd9, 0x98, 0xc6, 0xcb, 0xe9, 0x9c, 0xa0, 0x5f, 0xdf, 0x51, 0xb7, 0x34, 0xd6, 0x11, 0x4a, 0x3a, 0x7c, 0x8f, 0x16, 0x92, 0x07, 0xc3, 0x05, 0x9d, 0xa1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkimagenode_loadicontexture_system_uint32_system_int32_c46d4df553(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0xc4, 0x6d, 0x4d, 0xf5, 0x53, 0xb3, 0x7d, 0x6c, 0x88, 0x6f, 0x48, 0xdf, 0x55, 0x11, 0x1f, 0x72 } };
    const AnNativeHash contract = { { 0x86, 0xbf, 0x3b, 0x6b, 0xcc, 0x6c, 0x4b, 0x45, 0xad, 0xd1, 0x74, 0x84, 0xed, 0xff, 0xd0, 0xe8, 0x56, 0xf2, 0xb2, 0x65, 0x98, 0xe2, 0x25, 0x70, 0x66, 0x53, 0x3d, 0xf8, 0x77, 0x39, 0x50, 0xa3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkimagenode_unloadtexture_17a31949fc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x17, 0xa3, 0x19, 0x49, 0xfc, 0xd4, 0x12, 0x30, 0xb9, 0x49, 0xd4, 0x9f, 0x6d, 0xa2, 0xaf, 0x41 } };
    const AnNativeHash contract = { { 0x1c, 0x03, 0x13, 0xc6, 0x0c, 0x46, 0x18, 0xa2, 0x37, 0xc5, 0xb2, 0xa0, 0x79, 0x1b, 0xf7, 0x82, 0x1e, 0x0c, 0x5c, 0xf9, 0xef, 0x20, 0xf5, 0x60, 0x18, 0x2d, 0xd5, 0xfd, 0x11, 0x90, 0xba, 0x3c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkinputmanager_handlefocus_ffxivclientstructs_ffxiv_client_ui_raptureatkunitmanager__ffxivclientstructs_ffxiv_component_gui_atkinputmanager_focusentry__ffxivclientstructs_ffxiv_component_gui_atkeventdispatcher_event___system_boolean_a3941c042e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xa3, 0x94, 0x1c, 0x04, 0x2e, 0xd9, 0xb7, 0xa4, 0x5a, 0x4a, 0xaf, 0xfe, 0x22, 0xc1, 0x6f, 0x38 } };
    const AnNativeHash contract = { { 0x8b, 0x4c, 0x72, 0x9a, 0x5c, 0x03, 0xfc, 0x16, 0xcb, 0x9d, 0x2b, 0x30, 0x04, 0xe9, 0xc1, 0x62, 0x90, 0xa9, 0xc4, 0xde, 0xc0, 0xc6, 0xcc, 0xd5, 0xfe, 0x2b, 0xcd, 0x9e, 0x6d, 0x9f, 0x47, 0x2e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkinputmanager_handleinput_ffxivclientstructs_ffxiv_component_gui_atkunitmanager__ffxivclientstructs_ffxiv_component_gui_atkcollisionmanager_78c3f3a5f6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x78, 0xc3, 0xf3, 0xa5, 0xf6, 0xfe, 0x35, 0x6b, 0x27, 0xaa, 0x71, 0xc6, 0xfc, 0xf5, 0xdf, 0x9c } };
    const AnNativeHash contract = { { 0xc9, 0x6e, 0x01, 0x24, 0x9d, 0x3e, 0xbd, 0x69, 0xe8, 0xc3, 0xf6, 0xf8, 0x9f, 0x97, 0x3c, 0x76, 0xff, 0x43, 0x34, 0x31, 0xa1, 0x59, 0xc4, 0x90, 0xae, 0xcd, 0x7d, 0x59, 0xa1, 0xc4, 0x95, 0x83 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkinputmanager_setfocus_ffxivclientstructs_ffxiv_component_gui_atkresnode__ffxivclientstructs_ffxiv_component_gui_atkunitbase__system_int32__system_boolean_d218e08f0b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    const AnNativeBindingId binding = { { 0xd2, 0x18, 0xe0, 0x8f, 0x0b, 0xde, 0x2f, 0x4c, 0x7f, 0x5f, 0x7c, 0xc0, 0xd0, 0xd8, 0xf3, 0xbf } };
    const AnNativeHash contract = { { 0x41, 0x3e, 0xc7, 0x60, 0x5b, 0x7c, 0xd2, 0x31, 0x0f, 0x12, 0xf4, 0x3b, 0x74, 0x39, 0x03, 0x42, 0x72, 0xb1, 0x5a, 0x70, 0x6a, 0xf6, 0xc1, 0x43, 0x52, 0x88, 0x2b, 0xc0, 0xa2, 0x94, 0x6c, 0xe7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface_getmanagedunitbase_ffxivclientstructs_ffxiv_component_gui_atkunitbase_445cde7d49(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x44, 0x5c, 0xde, 0x7d, 0x49, 0x47, 0x5f, 0x57, 0x78, 0x0c, 0x51, 0x8c, 0xaf, 0xed, 0x51, 0x57 } };
    const AnNativeHash contract = { { 0xe2, 0x2f, 0x56, 0x63, 0x72, 0x4b, 0xec, 0xd4, 0x34, 0xdd, 0xcf, 0x8e, 0x6b, 0xc6, 0x33, 0xb4, 0x10, 0x7b, 0xd1, 0xaf, 0x55, 0x51, 0xa9, 0x3d, 0xc4, 0xdf, 0xab, 0x9f, 0x67, 0x32, 0x5b, 0xac } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface_managedhide_dd02d60008(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdd, 0x02, 0xd6, 0x00, 0x08, 0xf3, 0xa1, 0x56, 0xa4, 0x29, 0x93, 0xda, 0x2a, 0x81, 0x5d, 0xb3 } };
    const AnNativeHash contract = { { 0x46, 0x6f, 0xe3, 0xbc, 0x8f, 0xba, 0x62, 0xab, 0xae, 0x97, 0x25, 0xf6, 0xd6, 0xb5, 0x01, 0x7e, 0xf3, 0x56, 0x71, 0x84, 0xca, 0xb9, 0x23, 0x40, 0x3c, 0x5b, 0x00, 0x82, 0xf2, 0x00, 0xca, 0xd9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface_managedinvoke_system_int32_system_void__ffxivclientstructs_ffxiv_component_gui_atkresnode___system_boolean_1243c5d1f4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x12, 0x43, 0xc5, 0xd1, 0xf4, 0xea, 0xed, 0x70, 0x45, 0xe1, 0x63, 0xff, 0xc8, 0x42, 0xe1, 0x62 } };
    const AnNativeHash contract = { { 0x28, 0x88, 0xa6, 0x79, 0xfa, 0xdd, 0x9e, 0x95, 0xe1, 0x60, 0x05, 0x18, 0xe6, 0x5f, 0xbf, 0x54, 0x52, 0x0b, 0xff, 0x4b, 0x3c, 0xda, 0x12, 0x34, 0x08, 0x43, 0x33, 0x2d, 0x53, 0xad, 0x34, 0x55 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_handleaddonagentcallback_ffxivclientstructs_ffxiv_component_gui_atkvalue__ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32__ffxivclientstructs_ffxiv_component_gui_atkvalue_74e34cb1cd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x74, 0xe3, 0x4c, 0xb1, 0xcd, 0xe8, 0x09, 0x1b, 0x85, 0x85, 0x58, 0x9b, 0xe2, 0xa3, 0xcf, 0xcb } };
    const AnNativeHash contract = { { 0x25, 0xd0, 0xca, 0xc6, 0x69, 0x62, 0x6a, 0x65, 0x9a, 0x44, 0x1f, 0xaf, 0xd0, 0x95, 0xf2, 0xc9, 0x76, 0x4b, 0x9c, 0x35, 0x47, 0xcc, 0x19, 0xfe, 0x08, 0x0e, 0x0a, 0x65, 0xc8, 0xe9, 0xd5, 0x33 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_handleinput_ffxivclientstructs_ffxiv_client_ui_uiinputdata__system_boolean__system_byte_f873051ad8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xf8, 0x73, 0x05, 0x1a, 0xd8, 0x5a, 0xf5, 0xce, 0x70, 0xf6, 0x0e, 0x2b, 0xf5, 0x68, 0xd9, 0x73 } };
    const AnNativeHash contract = { { 0x5f, 0x21, 0xc9, 0x0c, 0x82, 0x2b, 0xab, 0xc3, 0x18, 0x7b, 0xc0, 0x03, 0x33, 0x65, 0x92, 0xb5, 0x53, 0xa1, 0x44, 0x5a, 0x1f, 0x0e, 0x32, 0xf8, 0x68, 0xcf, 0xf8, 0x22, 0xca, 0xe0, 0x08, 0x08 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_isaddonfocused_system_uint32__system_boolean_01e3b0cfdf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x01, 0xe3, 0xb0, 0xcf, 0xdf, 0xe6, 0x92, 0x3c, 0xa0, 0x0f, 0x5f, 0x9f, 0x39, 0x24, 0xe7, 0xe0 } };
    const AnNativeHash contract = { { 0xb7, 0xba, 0x85, 0xbc, 0xce, 0xff, 0x07, 0x0a, 0x7d, 0x86, 0x08, 0xb9, 0xe4, 0x98, 0x0c, 0xea, 0xab, 0xc5, 0xf7, 0x93, 0x87, 0x60, 0xe7, 0x79, 0xff, 0x11, 0xcf, 0x2d, 0x1f, 0x09, 0x2a, 0xd7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_istextinputactive_system_boolean_e688e87390(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe6, 0x88, 0xe8, 0x73, 0x90, 0xe1, 0x96, 0xe1, 0x30, 0xbd, 0xcc, 0x8c, 0xc7, 0x9e, 0x43, 0xa1 } };
    const AnNativeHash contract = { { 0xfc, 0xa3, 0xf7, 0x02, 0x06, 0x06, 0x01, 0xd3, 0xfd, 0x91, 0xd0, 0xfd, 0x5e, 0x7b, 0x5b, 0x84, 0x5b, 0x60, 0x88, 0xd7, 0xf4, 0x2e, 0x76, 0xfa, 0xc6, 0x8d, 0x4a, 0xfa, 0x5f, 0xf7, 0xed, 0xb0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_setaddondepthlayer_system_uint32_system_uint32__system_boolean_6e17ecfe70(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x6e, 0x17, 0xec, 0xfe, 0x70, 0xa5, 0x21, 0x3e, 0x5c, 0x08, 0x93, 0x78, 0xe0, 0xc6, 0x4d, 0x5e } };
    const AnNativeHash contract = { { 0x3e, 0x9d, 0x09, 0x74, 0x1c, 0x4e, 0x19, 0xf2, 0xec, 0xbc, 0x7a, 0x9f, 0xe4, 0x85, 0xb5, 0xcd, 0x73, 0x16, 0x2c, 0xf2, 0x44, 0xdc, 0x6c, 0xae, 0x47, 0xee, 0xf3, 0x44, 0x16, 0x42, 0x60, 0x7e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmodule_update_system_single_0675bd500c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0x06, 0x75, 0xbd, 0x50, 0x0c, 0xa0, 0x52, 0x25, 0x79, 0x9a, 0x47, 0xaa, 0x42, 0x4d, 0x27, 0x56 } };
    const AnNativeHash contract = { { 0x81, 0x8e, 0xfc, 0xde, 0x0e, 0x03, 0x87, 0x12, 0x05, 0x0e, 0x97, 0x7c, 0x9b, 0x40, 0x1b, 0x0c, 0x19, 0x93, 0xd7, 0xf3, 0x07, 0x57, 0x09, 0x5c, 0xe2, 0x59, 0x44, 0x18, 0xc3, 0x98, 0xc7, 0x31 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmoduleevent_callhandler_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32__ffxivclientstructs_ffxiv_component_gui_atkvalue_b0b2b16ba2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, uint32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    const AnNativeBindingId binding = { { 0xb0, 0xb2, 0xb1, 0x6b, 0xa2, 0x11, 0xb8, 0x7d, 0xc7, 0x1c, 0x1e, 0xe2, 0x18, 0x3d, 0xf1, 0xea } };
    const AnNativeHash contract = { { 0x2b, 0xb5, 0x84, 0x75, 0x09, 0xa9, 0x09, 0xfb, 0x25, 0xd6, 0xf6, 0x89, 0x3e, 0xc8, 0x9b, 0xcf, 0x10, 0x4a, 0x09, 0x28, 0x12, 0x7a, 0x26, 0xd6, 0x5c, 0x52, 0x6c, 0xe9, 0xda, 0x28, 0xa5, 0x13 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface_receiveevent_ffxivclientstructs_ffxiv_component_gui_atkvalue__ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_system_uint64__ffxivclientstructs_ffxiv_component_gui_atkvalue_ddb6b8b77b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, uint64_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    const AnNativeBindingId binding = { { 0xdd, 0xb6, 0xb8, 0xb7, 0x7b, 0xf0, 0xaa, 0xfa, 0x81, 0x02, 0x34, 0xab, 0x21, 0x7b, 0xbf, 0xf9 } };
    const AnNativeHash contract = { { 0x86, 0x73, 0xb8, 0x68, 0xa6, 0x3d, 0xee, 0xe4, 0x9f, 0x7a, 0xd1, 0x77, 0xd4, 0xf4, 0xb6, 0x16, 0xdf, 0x38, 0x7b, 0x19, 0x23, 0xfa, 0x7c, 0xc9, 0x06, 0xcf, 0x8a, 0x59, 0x26, 0x07, 0x0e, 0x6c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface_receiveeventwithresult_ffxivclientstructs_ffxiv_component_gui_atkvalue__ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_system_uint64__ffxivclientstructs_ffxiv_component_gui_atkvalue_f4558cc479(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, uint64_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    arguments[3] = andromeda_ffxiv_pack_u64(arg3);
    const AnNativeBindingId binding = { { 0xf4, 0x55, 0x8c, 0xc4, 0x79, 0xa0, 0xbf, 0x47, 0x71, 0x67, 0x9a, 0xd4, 0x3b, 0x76, 0x83, 0x5f } };
    const AnNativeHash contract = { { 0xa0, 0x49, 0x95, 0xbd, 0xf8, 0x09, 0x6b, 0x45, 0x75, 0x19, 0xa5, 0x09, 0xae, 0x79, 0xd5, 0x19, 0x38, 0xb6, 0xa3, 0x13, 0x6f, 0x37, 0x63, 0x4c, 0x0d, 0x70, 0x3a, 0xae, 0xcd, 0x78, 0x06, 0x86 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

