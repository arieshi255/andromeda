#ifndef ANDROMEDA_FFXIV_NATIVE_072_H
#define ANDROMEDA_FFXIV_NATIVE_072_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_handlemousedown_ffxivclientstructs_ffxiv_component_gui_atkevent__ffxivclientstructs_ffxiv_component_gui_atkeventdata_atkmousedata___system_boolean_873ca67d3c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x87, 0x3c, 0xa6, 0x7d, 0x3c, 0xeb, 0x1c, 0xee, 0x9b, 0x3a, 0x98, 0xba, 0x01, 0xf1, 0x0f, 0x90 } };
    const AnNativeHash contract = { { 0xa0, 0x9a, 0x23, 0xcf, 0xa8, 0x52, 0xe1, 0xdc, 0x49, 0xef, 0x0a, 0x88, 0xe3, 0x5b, 0xa5, 0x9c, 0x73, 0x69, 0x65, 0x63, 0x2e, 0x01, 0x86, 0x35, 0xdf, 0x4b, 0x95, 0x85, 0x65, 0x5a, 0x0e, 0xc3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_handlemouseup_ffxivclientstructs_ffxiv_component_gui_atkevent__ffxivclientstructs_ffxiv_component_gui_atkeventdata_atkmousedata__system_int32_system_int32__system_boolean_5cc985de24(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, int32_t arg2, int32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    arguments[3] = andromeda_ffxiv_pack_i32(arg3);
    const AnNativeBindingId binding = { { 0x5c, 0xc9, 0x85, 0xde, 0x24, 0x6b, 0x06, 0xc5, 0xb0, 0x52, 0x31, 0x96, 0x29, 0xb7, 0xdc, 0x5e } };
    const AnNativeHash contract = { { 0xc8, 0x3c, 0x1b, 0x34, 0xc9, 0x6b, 0x7d, 0x34, 0x43, 0x66, 0x3a, 0xa3, 0x9e, 0x58, 0xeb, 0xec, 0x21, 0x07, 0x6a, 0x4d, 0xf5, 0xb8, 0x06, 0x3b, 0x4c, 0xdb, 0xb1, 0xa9, 0x15, 0x87, 0x69, 0xc3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_handlemousewheel_ffxivclientstructs_ffxiv_component_gui_atkevent__ffxivclientstructs_ffxiv_component_gui_atkeventdata_atkmousedata___system_boolean_2162ccb142(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x21, 0x62, 0xcc, 0xb1, 0x42, 0x29, 0x94, 0x08, 0xd2, 0x1f, 0xbe, 0xa6, 0x53, 0x9d, 0x8d, 0x02 } };
    const AnNativeHash contract = { { 0xb1, 0x45, 0xd7, 0x9c, 0x24, 0x7c, 0x15, 0xdc, 0x05, 0x05, 0xdc, 0xff, 0x0c, 0x4c, 0x26, 0x81, 0x0a, 0x67, 0x9c, 0x69, 0x08, 0xc3, 0xfe, 0xae, 0x09, 0x5c, 0x83, 0x73, 0x53, 0x4f, 0x7c, 0x9e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_isitemvisible_system_int32_system_boolean__system_boolean_3b7d63d9ab(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x3b, 0x7d, 0x63, 0xd9, 0xab, 0x9d, 0x31, 0xd0, 0xaf, 0x44, 0xe1, 0x02, 0xfe, 0xbc, 0xa0, 0x32 } };
    const AnNativeHash contract = { { 0x59, 0xd3, 0x38, 0x5a, 0xd5, 0x3a, 0xa3, 0xf5, 0x5f, 0x55, 0xab, 0x4a, 0x2b, 0x6d, 0xb2, 0xdf, 0x79, 0x29, 0x99, 0x5a, 0x02, 0xf9, 0x59, 0x69, 0x39, 0xa1, 0xcf, 0x7f, 0x8f, 0x43, 0x68, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_isscrollbarbeingdragged_system_boolean_6f3d220864(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x6f, 0x3d, 0x22, 0x08, 0x64, 0x11, 0xeb, 0x3e, 0x4f, 0x3d, 0x77, 0xe1, 0xdf, 0x5f, 0xcf, 0x26 } };
    const AnNativeHash contract = { { 0xd9, 0x7a, 0xb5, 0xf0, 0xa0, 0x10, 0x40, 0xaf, 0x80, 0x86, 0xba, 0xc5, 0x64, 0x4e, 0x06, 0x4f, 0xa3, 0x98, 0xa6, 0xe0, 0xf1, 0x96, 0x5d, 0x96, 0x7c, 0x70, 0x31, 0xde, 0x56, 0x67, 0xf6, 0x81 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_recalculatevisibleitems_system_boolean_64af88bd60(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x64, 0xaf, 0x88, 0xbd, 0x60, 0xe4, 0x3f, 0xd9, 0xa2, 0xc8, 0x1c, 0x69, 0xa1, 0xcd, 0x28, 0xd1 } };
    const AnNativeHash contract = { { 0x78, 0x62, 0xc8, 0x4f, 0x29, 0x35, 0x17, 0x42, 0xc2, 0xa5, 0x0a, 0xd2, 0x9d, 0x46, 0x38, 0x9f, 0xcf, 0xbb, 0xdd, 0x31, 0x6c, 0xa0, 0x3d, 0xeb, 0x32, 0x7d, 0xd8, 0x3b, 0x7c, 0x49, 0x10, 0xb0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_scrolltoitem_system_int16_52e0c557ca(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0x52, 0xe0, 0xc5, 0x57, 0xca, 0x81, 0x9c, 0x27, 0xad, 0x9c, 0x2d, 0x83, 0x90, 0x84, 0xf0, 0xef } };
    const AnNativeHash contract = { { 0xa1, 0x30, 0xe2, 0xef, 0x4c, 0x47, 0x0c, 0x61, 0x6b, 0x22, 0x7a, 0xad, 0x36, 0xc7, 0x66, 0xc3, 0x6f, 0x01, 0x35, 0x88, 0x87, 0xe7, 0x81, 0x12, 0x5c, 0x27, 0xa4, 0xb8, 0x02, 0x6c, 0x0f, 0xf6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_selectitem_system_int32_system_boolean_0fbc8288ca(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x0f, 0xbc, 0x82, 0x88, 0xca, 0xd3, 0x40, 0xd2, 0xc5, 0x78, 0x3f, 0x4e, 0xe6, 0x29, 0x6e, 0xa8 } };
    const AnNativeHash contract = { { 0x36, 0x3c, 0x95, 0x3c, 0x6b, 0x31, 0xce, 0x0a, 0x5c, 0xc1, 0x30, 0x04, 0x3b, 0x4a, 0x56, 0x59, 0x4d, 0xf6, 0xdf, 0xa1, 0xf4, 0x92, 0x33, 0xb2, 0x2f, 0xd4, 0x97, 0x9c, 0xde, 0x51, 0x5e, 0xf8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setdragdroppayloaddata_system_uint32_system_int32_system_int32_f715dca224(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, int32_t arg1, int32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    const AnNativeBindingId binding = { { 0xf7, 0x15, 0xdc, 0xa2, 0x24, 0x23, 0xd9, 0xb9, 0xd3, 0xae, 0x60, 0x3e, 0x80, 0x8c, 0xae, 0x19 } };
    const AnNativeHash contract = { { 0x41, 0x3f, 0x5a, 0xc1, 0x53, 0xdc, 0x43, 0x3c, 0x6d, 0xb2, 0x2a, 0xa0, 0x16, 0xaf, 0x49, 0x7d, 0xe1, 0xc7, 0xdf, 0x1a, 0x7e, 0x03, 0x05, 0xa1, 0xf2, 0x1e, 0xd4, 0x92, 0x0c, 0xdf, 0xb3, 0x4a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemcount_system_int16_6652369704(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0x66, 0x52, 0x36, 0x97, 0x04, 0x52, 0x22, 0x3a, 0xd0, 0xaa, 0x56, 0x09, 0xee, 0x35, 0x41, 0xac } };
    const AnNativeHash contract = { { 0x33, 0xf6, 0x98, 0xfd, 0x2c, 0x90, 0x94, 0x16, 0x70, 0x3c, 0x67, 0x55, 0xd2, 0x22, 0x2c, 0x8c, 0x86, 0x64, 0xcd, 0x42, 0x80, 0x48, 0xba, 0xbc, 0x84, 0xb3, 0x53, 0xc1, 0xc0, 0xe5, 0xa5, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemdisabledstate_system_int32_system_boolean_8f35d3766d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0x8f, 0x35, 0xd3, 0x76, 0x6d, 0xd7, 0xfe, 0xba, 0x68, 0xd5, 0x32, 0xc0, 0x4a, 0x45, 0xd1, 0xcf } };
    const AnNativeHash contract = { { 0xd0, 0x03, 0x51, 0x03, 0x8b, 0x28, 0xca, 0x10, 0x5e, 0xd0, 0x70, 0x12, 0xb0, 0xb9, 0x54, 0xe9, 0xc8, 0x8e, 0x93, 0xe9, 0x0a, 0xe7, 0xce, 0xd9, 0xd3, 0xce, 0x93, 0x19, 0x57, 0x0d, 0xb5, 0xf4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemhighlightedstate_system_int32_system_boolean_system_boolean_3f5908b164(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint8_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x3f, 0x59, 0x08, 0xb1, 0x64, 0xfe, 0x42, 0x33, 0x7b, 0x0b, 0x4d, 0xd8, 0x59, 0x49, 0x77, 0x57 } };
    const AnNativeHash contract = { { 0xad, 0xf3, 0xb4, 0xb2, 0x64, 0x9a, 0x96, 0x70, 0x8b, 0x2f, 0xfa, 0xdd, 0xda, 0x00, 0xe5, 0xa3, 0x04, 0xa7, 0xe2, 0x9e, 0x3e, 0x4b, 0x3d, 0xfc, 0x2f, 0x58, 0xd3, 0xcb, 0xca, 0x8b, 0x3a, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemicon_system_int32_system_uint32_32cb88d0ca(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x32, 0xcb, 0x88, 0xd0, 0xca, 0x2c, 0x6a, 0x6f, 0xc0, 0x2b, 0x50, 0xb8, 0x64, 0x7b, 0xe5, 0x04 } };
    const AnNativeHash contract = { { 0x19, 0xc3, 0x07, 0xf3, 0x5b, 0x58, 0x6b, 0xb7, 0x14, 0x3d, 0x56, 0xab, 0x09, 0x8d, 0x07, 0x28, 0x93, 0x98, 0xdb, 0x82, 0xb4, 0x36, 0x7c, 0xeb, 0x4a, 0x0e, 0x74, 0xc6, 0xa5, 0x59, 0x4f, 0xb3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemlabels_system_int16_interopgenerator_runtime_cstringpointer__system_boolean_600df466b0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x60, 0x0d, 0xf4, 0x66, 0xb0, 0x85, 0xaa, 0xc5, 0xb1, 0xa3, 0x59, 0x16, 0xe5, 0x31, 0x3f, 0xe7 } };
    const AnNativeHash contract = { { 0x23, 0x5e, 0xf1, 0x8d, 0x5a, 0x92, 0x17, 0xf7, 0x9c, 0x9a, 0xd6, 0xf5, 0x25, 0x7a, 0x2d, 0xcc, 0x38, 0x98, 0x04, 0x6b, 0xf0, 0xbd, 0x65, 0x70, 0x40, 0x3a, 0x5d, 0xb4, 0x73, 0xce, 0x67, 0x1f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setitemrendererflags_system_uint32_system_boolean_system_uint32_d68e8aa513(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint8_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xd6, 0x8e, 0x8a, 0xa5, 0x13, 0xca, 0x41, 0xc7, 0x37, 0x08, 0x79, 0xee, 0xcb, 0xd5, 0xed, 0x8e } };
    const AnNativeHash contract = { { 0xe9, 0x60, 0x89, 0x3e, 0xcd, 0xc4, 0x89, 0x3b, 0x44, 0x00, 0x89, 0x49, 0xec, 0xd4, 0xd0, 0x41, 0x5d, 0xfe, 0xf6, 0xb3, 0x8f, 0xda, 0x2f, 0x8c, 0x03, 0x1f, 0xe7, 0xbc, 0x39, 0x0d, 0xe7, 0xac } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setsize_system_uint16_system_uint16_700694fc2b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0x70, 0x06, 0x94, 0xfc, 0x2b, 0xe1, 0xf1, 0xcb, 0x26, 0x29, 0x53, 0xf2, 0xab, 0xde, 0xd2, 0xe7 } };
    const AnNativeHash contract = { { 0x44, 0x07, 0xde, 0x4e, 0xbb, 0x9a, 0x10, 0xc7, 0x76, 0xf0, 0xc9, 0x3e, 0xf1, 0x6c, 0x98, 0x10, 0x22, 0x3e, 0x64, 0x31, 0xe3, 0x24, 0x05, 0x77, 0xab, 0x15, 0x6d, 0x08, 0x40, 0x87, 0x5b, 0x82 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setvisiblecolumncount_system_int16_e5ce2be61c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0xe5, 0xce, 0x2b, 0xe6, 0x1c, 0x3b, 0x7b, 0xa6, 0x53, 0x88, 0x15, 0x51, 0x47, 0xda, 0x5b, 0x66 } };
    const AnNativeHash contract = { { 0xd6, 0x05, 0xd1, 0x67, 0x1f, 0xcf, 0xed, 0x9b, 0x62, 0x62, 0x17, 0xce, 0x04, 0x1c, 0xd5, 0x6a, 0xe1, 0xed, 0x0c, 0x02, 0x5b, 0x6e, 0xfc, 0xf6, 0xe0, 0x27, 0x96, 0x86, 0x20, 0x24, 0x6a, 0x64 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setvisiblerowcount_system_int16_68da08c625(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0x68, 0xda, 0x08, 0xc6, 0x25, 0x3c, 0xc2, 0xe1, 0x0a, 0xc4, 0x1b, 0xa6, 0xf8, 0xa5, 0x08, 0x3a } };
    const AnNativeHash contract = { { 0x08, 0x6e, 0xf9, 0xd1, 0xcf, 0xca, 0xb1, 0x0e, 0x44, 0xdb, 0x08, 0xb8, 0xc2, 0x0d, 0x77, 0x11, 0x21, 0x81, 0x9d, 0xd0, 0x1f, 0xca, 0xba, 0xaf, 0xf8, 0xfa, 0x44, 0x0d, 0xda, 0xf2, 0xf6, 0x7a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_setuprenderer_ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitempopulator__ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_columnnodeinfo__system_byte_system_uint32_e8bd47b09d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint8_t arg2, uint32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    const AnNativeBindingId binding = { { 0xe8, 0xbd, 0x47, 0xb0, 0x9d, 0xc0, 0x45, 0x6e, 0x85, 0x4c, 0x9b, 0x49, 0x39, 0xb3, 0xfe, 0x86 } };
    const AnNativeHash contract = { { 0x91, 0x3e, 0x16, 0x96, 0x6d, 0xa2, 0xc8, 0xec, 0x53, 0x99, 0xa4, 0xbf, 0x7c, 0x83, 0x66, 0x40, 0xf5, 0x75, 0xb3, 0xfb, 0x4d, 0x88, 0x1d, 0xd4, 0xa9, 0xf2, 0x64, 0x06, 0x2b, 0x2e, 0x09, 0xa1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_toggledroppingdisabled_system_boolean_b1f9c62e31(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xb1, 0xf9, 0xc6, 0x2e, 0x31, 0x66, 0x04, 0xab, 0x1c, 0xd4, 0xcb, 0xc4, 0x59, 0x77, 0xc0, 0x6d } };
    const AnNativeHash contract = { { 0x09, 0x6e, 0xcc, 0x8d, 0x20, 0x2e, 0x88, 0xfd, 0xb4, 0xc8, 0xfd, 0xce, 0x5a, 0x19, 0x3d, 0x91, 0x84, 0xf1, 0xc3, 0xc6, 0x27, 0x05, 0x8d, 0x66, 0x0a, 0x54, 0x96, 0x1c, 0x70, 0xdc, 0x98, 0x9e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_togglescrollbarvisibility_system_boolean_a25bbdbc8c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xa2, 0x5b, 0xbd, 0xbc, 0x8c, 0xeb, 0x03, 0x88, 0xb1, 0xd4, 0xcf, 0xd5, 0x53, 0xac, 0xe5, 0x9a } };
    const AnNativeHash contract = { { 0x85, 0x8d, 0xfd, 0x7f, 0xcb, 0x8a, 0xa7, 0xc5, 0x10, 0x0b, 0x93, 0x26, 0xe1, 0x65, 0x4e, 0x14, 0x04, 0x26, 0xfc, 0xed, 0x4b, 0xf0, 0x21, 0x11, 0x61, 0xcc, 0x63, 0x0e, 0x47, 0x12, 0xc0, 0xe8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_togglescrollsnapping_system_boolean_d8650bb9c1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xd8, 0x65, 0x0b, 0xb9, 0xc1, 0xd0, 0xfe, 0x97, 0x82, 0x8d, 0xde, 0x76, 0x73, 0xd5, 0xbd, 0xbf } };
    const AnNativeHash contract = { { 0x5e, 0x07, 0x70, 0x09, 0x10, 0xce, 0x12, 0x1b, 0x6f, 0xb2, 0x4c, 0x47, 0x32, 0x2e, 0xfc, 0x39, 0xae, 0x39, 0x72, 0x09, 0x8d, 0xe3, 0x17, 0xe1, 0x24, 0x6e, 0xc2, 0x98, 0x0f, 0xc4, 0x61, 0xdb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlist_updatelistitems_fcdf8deb15(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfc, 0xdf, 0x8d, 0xeb, 0x15, 0x70, 0xaa, 0xb2, 0xcf, 0x25, 0xa8, 0xdd, 0x37, 0x86, 0xa4, 0xcd } };
    const AnNativeHash contract = { { 0x2f, 0x5b, 0x91, 0xf9, 0x6b, 0xe6, 0x9a, 0xa8, 0x57, 0x40, 0x74, 0x74, 0x08, 0x84, 0xc3, 0x00, 0x15, 0x1b, 0x41, 0xff, 0x19, 0xbb, 0xf3, 0xf3, 0xb0, 0xa3, 0x50, 0x37, 0x72, 0xde, 0x4c, 0x02 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitemrenderer_ctor_ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitemrenderer_c2334dc539(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xc2, 0x33, 0x4d, 0xc5, 0x39, 0x02, 0x71, 0x15, 0xb7, 0x7c, 0x96, 0x5d, 0xbf, 0x86, 0x88, 0x74 } };
    const AnNativeHash contract = { { 0xf5, 0x61, 0x23, 0x04, 0x7c, 0xc2, 0xf6, 0x62, 0x3b, 0x12, 0x20, 0xec, 0xa8, 0xf9, 0x1c, 0xd3, 0xac, 0x59, 0xfe, 0x86, 0x03, 0x80, 0x88, 0xae, 0x7f, 0xdd, 0xa8, 0xb3, 0xdb, 0xc6, 0x15, 0x4c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentlistitemrenderer_startdragdrop_system_int32_system_uint32_system_int32__ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop_b28c8e1995(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, uint32_t arg1, int32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_i32(arg2);
    const AnNativeBindingId binding = { { 0xb2, 0x8c, 0x8e, 0x19, 0x95, 0x98, 0xef, 0x72, 0xbf, 0x06, 0xbe, 0xb8, 0xdf, 0xad, 0x00, 0x42 } };
    const AnNativeHash contract = { { 0x71, 0xb2, 0xaa, 0x10, 0xad, 0x54, 0x87, 0x1d, 0x36, 0x17, 0x75, 0xe3, 0xff, 0xa1, 0x95, 0x5c, 0xe0, 0x4c, 0xed, 0xef, 0x09, 0xfb, 0xa5, 0x60, 0x05, 0x49, 0x39, 0x7f, 0x49, 0x9a, 0x29, 0x40 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentmap_ctor_ffxivclientstructs_ffxiv_component_gui_atkcomponentmap_93d4d01ee1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x93, 0xd4, 0xd0, 0x1e, 0xe1, 0xa3, 0xff, 0x72, 0xc3, 0xb0, 0xd0, 0x83, 0x57, 0x9e, 0xd1, 0x1e } };
    const AnNativeHash contract = { { 0xce, 0xe6, 0x0b, 0xca, 0x7f, 0x43, 0xfe, 0xb2, 0xfc, 0x9f, 0xd3, 0xa1, 0x92, 0x02, 0xee, 0x09, 0xbc, 0xf5, 0xca, 0x69, 0x81, 0x2c, 0x44, 0x16, 0x3b, 0x6d, 0x99, 0x61, 0xbd, 0xf2, 0xd6, 0x80 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentmap_setmapoffset_system_single_system_single_f5899b0a48(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0xf5, 0x89, 0x9b, 0x0a, 0x48, 0x1f, 0x1e, 0xca, 0x90, 0x7c, 0x6d, 0x1a, 0xe6, 0x24, 0xde, 0x64 } };
    const AnNativeHash contract = { { 0xf5, 0x15, 0xd8, 0xff, 0x91, 0x16, 0x3a, 0x54, 0xf7, 0x14, 0xce, 0x45, 0x51, 0x12, 0x02, 0xbd, 0x3b, 0x5f, 0x33, 0x7a, 0xb1, 0x74, 0xe8, 0x54, 0xb8, 0x5c, 0x62, 0x03, 0x70, 0x39, 0xb6, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentmap_setmapscale_system_single_e740bb8e6e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0xe7, 0x40, 0xbb, 0x8e, 0x6e, 0xc6, 0xe2, 0x66, 0x3e, 0x77, 0xe2, 0xe0, 0x1f, 0x57, 0xc0, 0xab } };
    const AnNativeHash contract = { { 0x9d, 0xc1, 0x9e, 0x82, 0x87, 0x05, 0xac, 0x6b, 0xa1, 0xf9, 0x24, 0x20, 0xc2, 0x04, 0x6f, 0xaf, 0x08, 0x25, 0x4e, 0xc9, 0xe9, 0xf1, 0xdf, 0xd1, 0x1f, 0x56, 0x01, 0x80, 0xd8, 0xa2, 0xd4, 0x50 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentmap_setmapsize_system_single_system_single_e4905401f9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0xe4, 0x90, 0x54, 0x01, 0xf9, 0x47, 0x47, 0x19, 0xc5, 0x5c, 0x3a, 0xfe, 0xc4, 0x44, 0xd1, 0xcf } };
    const AnNativeHash contract = { { 0x3a, 0x51, 0x45, 0x4c, 0x98, 0x15, 0xe8, 0xe5, 0x23, 0x77, 0x07, 0x3b, 0xba, 0x81, 0xd9, 0x9e, 0x01, 0x04, 0x74, 0xd9, 0x74, 0x04, 0xa1, 0x26, 0x69, 0xcb, 0xd3, 0xa9, 0xc4, 0x0d, 0xf6, 0x26 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkcomponentnumericinput_ctor_ffxivclientstructs_ffxiv_component_gui_atkcomponentnumericinput_ac89d0234c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xac, 0x89, 0xd0, 0x23, 0x4c, 0xdf, 0x48, 0xc7, 0x1b, 0xe3, 0xa1, 0x72, 0xd1, 0xca, 0x55, 0xd3 } };
    const AnNativeHash contract = { { 0xbc, 0x8d, 0x1a, 0xae, 0xc8, 0x35, 0x31, 0x56, 0xb7, 0xef, 0x20, 0x47, 0xd4, 0x49, 0x3d, 0xb6, 0x65, 0x76, 0x5c, 0x9a, 0x02, 0xd5, 0x13, 0x3d, 0x66, 0x85, 0xef, 0x63, 0x5e, 0xf0, 0x61, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

