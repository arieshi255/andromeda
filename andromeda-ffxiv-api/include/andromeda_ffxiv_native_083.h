#ifndef ANDROMEDA_FFXIV_NATIVE_083_H
#define ANDROMEDA_FFXIV_NATIVE_083_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setdepthlayer_system_uint32__system_boolean_350cddcad8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x35, 0x0c, 0xdd, 0xca, 0xd8, 0xab, 0xf0, 0x29, 0x8d, 0x7e, 0x1a, 0x73, 0x10, 0xa1, 0xd6, 0xf9 } };
    const AnNativeHash contract = { { 0x53, 0x87, 0x70, 0x11, 0xcc, 0x14, 0xa4, 0x49, 0x9c, 0xf5, 0x2a, 0xc6, 0xb0, 0x1c, 0xe9, 0x1d, 0xbf, 0xf8, 0x5c, 0xef, 0xb0, 0x99, 0xe0, 0xd8, 0x6a, 0x80, 0x12, 0xda, 0x5c, 0x1d, 0x59, 0x48 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setfocusnode_ffxivclientstructs_ffxiv_component_gui_atkresnode__system_boolean_system_uint32__system_boolean_3bbe491114(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint8_t arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x3b, 0xbe, 0x49, 0x11, 0x14, 0x0d, 0x44, 0xdc, 0x24, 0x57, 0x63, 0x12, 0x1f, 0xc0, 0x86, 0x1e } };
    const AnNativeHash contract = { { 0xd7, 0x31, 0x6f, 0x04, 0x0e, 0xb3, 0xcf, 0x6b, 0x71, 0x00, 0xa1, 0x15, 0xad, 0x22, 0x6e, 0x89, 0xdc, 0x1d, 0x0f, 0xc8, 0xc9, 0x16, 0x06, 0x40, 0x77, 0x07, 0xc6, 0x90, 0x34, 0x7a, 0xa4, 0x0b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setopentransition_system_single_system_int16_system_int16_system_single_a8a6c51f83(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, int16_t arg1, int16_t arg2, float arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    arguments[2] = andromeda_ffxiv_pack_i16(arg2);
    arguments[3] = andromeda_ffxiv_pack_f32(arg3);
    const AnNativeBindingId binding = { { 0xa8, 0xa6, 0xc5, 0x1f, 0x83, 0xa3, 0xb4, 0x1b, 0xb0, 0xa1, 0xda, 0x3c, 0x49, 0x2c, 0xa2, 0x7a } };
    const AnNativeHash contract = { { 0xdb, 0xc2, 0xf5, 0x0f, 0x53, 0x09, 0xb3, 0x02, 0x9e, 0xfc, 0x53, 0x64, 0x89, 0xd7, 0xc1, 0x6f, 0x08, 0x81, 0x97, 0xa3, 0xef, 0x5d, 0xf3, 0x99, 0xf4, 0x34, 0x66, 0x68, 0x99, 0x2e, 0x47, 0x33 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setoperationguide_ffxivclientstructs_ffxiv_component_gui_operationguide___system_boolean_bb5f42df49(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xbb, 0x5f, 0x42, 0xdf, 0x49, 0x9e, 0x31, 0x73, 0x3d, 0xc6, 0xb3, 0x8b, 0x2b, 0x2e, 0x74, 0x58 } };
    const AnNativeHash contract = { { 0xeb, 0xcc, 0xf3, 0xf0, 0xa3, 0x97, 0xcb, 0xcf, 0xd1, 0x7b, 0x53, 0xae, 0x1e, 0xac, 0x73, 0xad, 0x26, 0xb1, 0x9e, 0x4d, 0x90, 0xd2, 0x3e, 0x36, 0xbf, 0x67, 0x19, 0x49, 0x73, 0xde, 0x71, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setposition_system_int16_system_int16_46a45a7593(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, int16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    const AnNativeBindingId binding = { { 0x46, 0xa4, 0x5a, 0x75, 0x93, 0xfb, 0x31, 0x10, 0xc9, 0x4c, 0xbb, 0x9e, 0x87, 0x11, 0x3d, 0x7d } };
    const AnNativeHash contract = { { 0x45, 0x74, 0x29, 0x2f, 0x14, 0x4f, 0x9c, 0x90, 0x75, 0x72, 0xef, 0x16, 0xe4, 0xf3, 0x33, 0xfe, 0x03, 0x7c, 0x2e, 0x99, 0xf2, 0xfb, 0xfa, 0xdb, 0x5d, 0x79, 0xef, 0x36, 0x5d, 0x82, 0xee, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setscale_system_single_system_boolean_b3dc08baba(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xb3, 0xdc, 0x08, 0xba, 0xba, 0x4b, 0xa2, 0x09, 0xf6, 0xb3, 0xdc, 0x46, 0x02, 0x97, 0x39, 0x84 } };
    const AnNativeHash contract = { { 0xbb, 0x02, 0xdc, 0x6f, 0xe2, 0x9a, 0x98, 0x58, 0xa0, 0xe7, 0x90, 0xb9, 0xb0, 0x69, 0x66, 0x28, 0xd5, 0x78, 0xe2, 0x1f, 0xdb, 0x83, 0x6b, 0x9c, 0x18, 0x1e, 0xdb, 0x86, 0x29, 0x50, 0x1e, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setscaletohudlayoutscale_system_sbyte_0f31d83b85(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0f, 0x31, 0xd8, 0x3b, 0x85, 0xd5, 0xaa, 0xe4, 0x1d, 0xad, 0xa7, 0x31, 0x7e, 0xaf, 0xc5, 0xe7 } };
    const AnNativeHash contract = { { 0x6c, 0x12, 0x83, 0xfd, 0x1f, 0x35, 0xce, 0xcd, 0x3d, 0x9e, 0x2c, 0xdc, 0x8e, 0xbe, 0x95, 0xda, 0x4d, 0x8d, 0xa7, 0x88, 0x12, 0x66, 0x5a, 0xd1, 0x0c, 0x12, 0x6f, 0x2b, 0xe8, 0x56, 0x50, 0xc5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setsize_system_uint16_system_uint16_d53b2499b5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u16(arg1);
    const AnNativeBindingId binding = { { 0xd5, 0x3b, 0x24, 0x99, 0xb5, 0xb3, 0xf7, 0xb2, 0x8e, 0x56, 0x8a, 0x32, 0x07, 0x05, 0x9c, 0x05 } };
    const AnNativeHash contract = { { 0xb8, 0x44, 0x77, 0xa5, 0xa9, 0x73, 0x86, 0x44, 0x9f, 0xfa, 0x82, 0x5d, 0x0f, 0x68, 0xea, 0x9c, 0x67, 0x50, 0xae, 0xf4, 0xac, 0x0b, 0x00, 0x94, 0x55, 0x7c, 0x44, 0x84, 0x30, 0x1f, 0xad, 0x3e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setsizefromconfig_system_single_system_single_74d0c79dfd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0x74, 0xd0, 0xc7, 0x9d, 0xfd, 0x20, 0xc8, 0xc0, 0xde, 0xa6, 0xe1, 0x3a, 0xcd, 0xe4, 0xbe, 0x4b } };
    const AnNativeHash contract = { { 0x13, 0xf5, 0x39, 0x2e, 0xe5, 0xa2, 0x05, 0xb7, 0xae, 0x20, 0x53, 0xba, 0x5d, 0x84, 0x8c, 0xff, 0x90, 0x5c, 0xd6, 0x09, 0xdd, 0xdb, 0x00, 0x33, 0xec, 0xfa, 0x2f, 0x4e, 0x65, 0xd6, 0x40, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_setx_system_int16_794f50d379(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0x79, 0x4f, 0x50, 0xd3, 0x79, 0x02, 0x0c, 0x9d, 0x3c, 0x13, 0xc7, 0xf8, 0x74, 0x05, 0x56, 0x11 } };
    const AnNativeHash contract = { { 0x8f, 0xa0, 0x44, 0x4a, 0x0c, 0xfd, 0x15, 0x0f, 0x9a, 0x8f, 0x0a, 0x06, 0xc0, 0x45, 0x2d, 0x2d, 0x32, 0xde, 0x40, 0x58, 0xe4, 0xf9, 0x74, 0xe8, 0xa7, 0xd9, 0xf1, 0x2a, 0xe1, 0x5b, 0x98, 0xae } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_sety_system_int16_9013c4d1bd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i16(arg0);
    const AnNativeBindingId binding = { { 0x90, 0x13, 0xc4, 0xd1, 0xbd, 0x90, 0x74, 0xeb, 0x81, 0x1b, 0xfe, 0xef, 0xc2, 0x29, 0x34, 0x69 } };
    const AnNativeHash contract = { { 0x20, 0xde, 0x84, 0x4f, 0x6b, 0x86, 0x9a, 0xfa, 0xd0, 0x41, 0x3b, 0xb1, 0x81, 0xf3, 0x08, 0x4d, 0x02, 0x2e, 0x74, 0x2d, 0xeb, 0x72, 0x07, 0xb2, 0xee, 0xef, 0xc5, 0x2d, 0xb0, 0x0c, 0xdc, 0x30 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_shouldallowcursorfocus_system_boolean_7809479aae(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x78, 0x09, 0x47, 0x9a, 0xae, 0x50, 0x4c, 0x5b, 0x39, 0x46, 0x03, 0xff, 0xb3, 0x45, 0xa9, 0x3a } };
    const AnNativeHash contract = { { 0xe0, 0xe5, 0x4f, 0xab, 0x72, 0x37, 0x0f, 0x9b, 0xd3, 0x34, 0xbf, 0x90, 0x62, 0xec, 0xd7, 0xf9, 0x5b, 0x1f, 0xca, 0xa4, 0x51, 0x6a, 0x93, 0x07, 0x3f, 0x49, 0xca, 0x4d, 0xbf, 0xbb, 0x28, 0xe5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_shouldcollidewithwindow_ffxivclientstructs_ffxiv_component_gui_atkcollisionnode___system_boolean_a6ccc6cc5a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa6, 0xcc, 0xc6, 0xcc, 0x5a, 0xa3, 0xf2, 0x39, 0x25, 0x8c, 0x14, 0x9c, 0xc7, 0x54, 0xa9, 0xb5 } };
    const AnNativeHash contract = { { 0x79, 0xa4, 0x27, 0x4e, 0x48, 0x6e, 0x6b, 0x41, 0x62, 0xfe, 0xf4, 0x97, 0xde, 0x38, 0x9c, 0x00, 0x92, 0x30, 0x04, 0xe9, 0x70, 0x2c, 0x09, 0x21, 0x79, 0xeb, 0x7e, 0x0d, 0xdb, 0x0c, 0x4e, 0xf4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_shouldignoreinputs_system_boolean_bb7c8853b3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xbb, 0x7c, 0x88, 0x53, 0xb3, 0xe5, 0xe4, 0xf7, 0xb6, 0x3f, 0x4a, 0xe8, 0xa3, 0xbf, 0xae, 0x6b } };
    const AnNativeHash contract = { { 0x51, 0x2f, 0xef, 0x86, 0x0a, 0xe7, 0xad, 0x39, 0xe8, 0x67, 0x03, 0x23, 0xd0, 0xc4, 0x15, 0x66, 0xa5, 0x5a, 0x6b, 0xff, 0xa3, 0xac, 0xc8, 0x13, 0xd6, 0x90, 0x3e, 0x62, 0x16, 0xde, 0xdc, 0x45 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_show_system_boolean_system_uint32_e3de768ee3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xe3, 0xde, 0x76, 0x8e, 0xe3, 0x7e, 0x2f, 0x5c, 0xdc, 0x3d, 0x3f, 0x20, 0x3e, 0x4b, 0xe8, 0x64 } };
    const AnNativeHash contract = { { 0x1a, 0x6b, 0x12, 0x41, 0x10, 0xa2, 0x89, 0xef, 0xb6, 0x73, 0xae, 0xa2, 0xf9, 0x4e, 0x8d, 0xdc, 0xd8, 0xc9, 0xb4, 0xe1, 0x14, 0xd3, 0x51, 0xcd, 0xe7, 0x53, 0x81, 0xf9, 0xc1, 0x2f, 0x72, 0x73 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_subscribeatkarraydata_system_byte_system_byte_fbd29e8f31(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xfb, 0xd2, 0x9e, 0x8f, 0x31, 0xac, 0x0e, 0x49, 0xd8, 0x0d, 0xa9, 0x83, 0xfd, 0x75, 0xf6, 0x35 } };
    const AnNativeHash contract = { { 0x75, 0x24, 0xe9, 0xe1, 0x12, 0x71, 0x2e, 0xf8, 0x8e, 0x75, 0xc9, 0x2c, 0x11, 0xa2, 0xf2, 0x70, 0x1b, 0x9a, 0xf1, 0xcd, 0x2a, 0xd5, 0x7b, 0xbd, 0xcf, 0x6a, 0x85, 0x6a, 0xdc, 0x2b, 0x82, 0x30 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_unsubscribeatkarraydata_system_byte_system_byte_system_boolean_930e0365d7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x93, 0x0e, 0x03, 0x65, 0xd7, 0xfa, 0x48, 0x90, 0x60, 0x90, 0x2b, 0xcf, 0x8a, 0x09, 0x4d, 0xd7 } };
    const AnNativeHash contract = { { 0x06, 0x05, 0xdc, 0xf6, 0xc1, 0xc5, 0x67, 0x92, 0x0b, 0xa5, 0x35, 0x71, 0x16, 0x36, 0x5f, 0x07, 0xc0, 0xcf, 0xb6, 0x55, 0x6e, 0x1d, 0x7b, 0xa7, 0xe1, 0xd6, 0x25, 0x07, 0xad, 0x32, 0x44, 0xff } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_update_system_single_1b5c86c313(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0x1b, 0x5c, 0x86, 0xc3, 0x13, 0xcb, 0x4f, 0x52, 0x02, 0xf4, 0x38, 0xbf, 0x24, 0x25, 0x52, 0xa0 } };
    const AnNativeHash contract = { { 0xf8, 0x4b, 0x7c, 0x60, 0xd7, 0x16, 0x0d, 0x23, 0x67, 0xd9, 0xee, 0x4f, 0x1d, 0xc7, 0xa5, 0x5b, 0x04, 0x81, 0xc9, 0x8f, 0x9f, 0x39, 0x1a, 0x6f, 0xa6, 0x03, 0xf2, 0x83, 0x64, 0x5d, 0x9b, 0x97 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_updateappliedvisibilitystate_system_boolean_0edf18c0d2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0e, 0xdf, 0x18, 0xc0, 0xd2, 0x83, 0x88, 0xdf, 0x58, 0x6e, 0xf5, 0xdd, 0xd1, 0x10, 0xe9, 0xb9 } };
    const AnNativeHash contract = { { 0x42, 0x38, 0xfd, 0x8d, 0x26, 0x3d, 0xf7, 0x9b, 0x4c, 0x60, 0x7d, 0xa2, 0x39, 0x58, 0xdf, 0xb6, 0x64, 0x1a, 0x7b, 0x05, 0x78, 0xbf, 0x66, 0xc3, 0xb0, 0xa4, 0x36, 0x2e, 0x92, 0x34, 0x11, 0x23 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitbase_updatecollisionnodelist_system_boolean_044583921f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x04, 0x45, 0x83, 0x92, 0x1f, 0x18, 0x5c, 0xff, 0x7f, 0x3f, 0xf8, 0xd7, 0x48, 0xcc, 0xee, 0xdc } };
    const AnNativeHash contract = { { 0xb0, 0x26, 0xa7, 0xf2, 0x00, 0xe8, 0xd5, 0x9a, 0x6a, 0x74, 0x19, 0xe7, 0x40, 0x7c, 0xc3, 0x19, 0xd0, 0xb5, 0x57, 0x66, 0x9a, 0x60, 0x1a, 0xde, 0x73, 0xc4, 0xf0, 0xae, 0x58, 0x4f, 0x50, 0x3c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_addonrequestupdatebyid_system_uint16_ffxivclientstructs_ffxiv_component_gui_numberarraydata___ffxivclientstructs_ffxiv_component_gui_stringarraydata___system_boolean_7372997d96(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0x73, 0x72, 0x99, 0x7d, 0x96, 0x67, 0xe5, 0x20, 0x20, 0x1f, 0xca, 0x92, 0xc8, 0xf4, 0x01, 0x01 } };
    const AnNativeHash contract = { { 0xb3, 0x4f, 0xa3, 0x54, 0x1e, 0x4c, 0x87, 0x4f, 0xc2, 0xbe, 0x44, 0x00, 0x7b, 0xff, 0xdd, 0xa9, 0xb1, 0x40, 0xce, 0xc6, 0x58, 0x8d, 0xe7, 0xae, 0x60, 0xbd, 0xc5, 0xab, 0xea, 0x1d, 0x81, 0x1c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_getaddonbyid_system_uint16__ffxivclientstructs_ffxiv_component_gui_atkunitbase_67252051c1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x67, 0x25, 0x20, 0x51, 0xc1, 0x98, 0xb4, 0x66, 0xdf, 0xa5, 0x94, 0x3b, 0x17, 0xc3, 0xd3, 0xa8 } };
    const AnNativeHash contract = { { 0xb9, 0xfe, 0x4d, 0x59, 0xb4, 0x98, 0x9d, 0x5e, 0x9e, 0xe1, 0x13, 0x68, 0x6a, 0xe6, 0x6e, 0x85, 0x1d, 0xe6, 0x8a, 0xa7, 0x48, 0xc7, 0x3a, 0x9e, 0xcd, 0x3d, 0xaf, 0xc3, 0x1e, 0xda, 0x5f, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_getaddonbynode_ffxivclientstructs_ffxiv_component_gui_atkresnode___ffxivclientstructs_ffxiv_component_gui_atkunitbase_3151eb11ed(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x31, 0x51, 0xeb, 0x11, 0xed, 0x0b, 0x96, 0xfc, 0x0e, 0x84, 0x7b, 0x50, 0x4b, 0xb2, 0x2a, 0xfd } };
    const AnNativeHash contract = { { 0x53, 0xa5, 0x24, 0x6f, 0x5c, 0xe0, 0xbe, 0x02, 0x95, 0x3c, 0x15, 0xac, 0x07, 0x2a, 0x69, 0xdb, 0x7f, 0xf4, 0x22, 0x31, 0x23, 0x67, 0xf8, 0x5f, 0x65, 0x15, 0x6e, 0x71, 0x89, 0x5d, 0x2c, 0xa9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_getaddoncollision_ffxivclientstructs_ffxiv_component_gui_addoncollision__system_int16_system_int16_e963c4cf4b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int16_t arg1, int16_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    arguments[2] = andromeda_ffxiv_pack_i16(arg2);
    const AnNativeBindingId binding = { { 0xe9, 0x63, 0xc4, 0xcf, 0x4b, 0xfd, 0x30, 0xa2, 0x78, 0xd4, 0xec, 0x84, 0xb9, 0x70, 0xfd, 0x63 } };
    const AnNativeHash contract = { { 0x17, 0x6d, 0xc2, 0xae, 0x00, 0x48, 0xf8, 0x3c, 0xcb, 0xab, 0xbb, 0x61, 0x90, 0x30, 0x6f, 0xe0, 0x65, 0xc5, 0x6f, 0x8c, 0xad, 0x8f, 0x67, 0x25, 0xde, 0xf4, 0xd0, 0x39, 0x7b, 0xce, 0xa9, 0xae } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_refreshaddon_ffxivclientstructs_ffxiv_component_gui_atkunitbase__system_uint32_ffxivclientstructs_ffxiv_component_gui_atkvalue___system_boolean_9050f3def7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x90, 0x50, 0xf3, 0xde, 0xf7, 0x96, 0xdc, 0x2a, 0x0d, 0x85, 0xfa, 0x66, 0xba, 0xb7, 0x84, 0xc0 } };
    const AnNativeHash contract = { { 0x17, 0x19, 0x9a, 0xed, 0x3f, 0x9d, 0x1f, 0xf7, 0x40, 0xb8, 0x4b, 0xc3, 0x92, 0x85, 0x18, 0xa6, 0x61, 0xd4, 0x78, 0x7b, 0x30, 0x5e, 0x25, 0x03, 0x05, 0x1f, 0x10, 0xd0, 0x14, 0xe7, 0x59, 0x1f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_setaddondepthlayer_system_uint16_system_uint32__system_boolean_ec0ea78ea9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xec, 0x0e, 0xa7, 0x8e, 0xa9, 0x7f, 0xa3, 0xe3, 0x48, 0xa1, 0x39, 0x21, 0x3d, 0xef, 0x4a, 0x14 } };
    const AnNativeHash contract = { { 0x59, 0x5e, 0x33, 0x77, 0x2b, 0x44, 0xc7, 0x9a, 0x17, 0x27, 0xbf, 0x2f, 0x8d, 0xe9, 0x18, 0x5f, 0xcf, 0xff, 0x7f, 0xfa, 0x8d, 0x70, 0xb8, 0x25, 0x4d, 0xb6, 0x66, 0xa7, 0x0d, 0xf8, 0xe2, 0x88 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_setaddondepthlayerandorder_ffxivclientstructs_ffxiv_component_gui_atkunitbase__system_uint32_system_uint16_system_uint16__system_boolean_aa8ddcd3e4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, uint16_t arg2, uint16_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u16(arg2);
    arguments[3] = andromeda_ffxiv_pack_u16(arg3);
    const AnNativeBindingId binding = { { 0xaa, 0x8d, 0xdc, 0xd3, 0xe4, 0x77, 0xd1, 0x1b, 0xbd, 0xcc, 0xac, 0xfc, 0x63, 0xb3, 0x05, 0xee } };
    const AnNativeHash contract = { { 0xad, 0x49, 0x0f, 0xde, 0xd0, 0x9d, 0x0e, 0x75, 0x6d, 0x98, 0xc5, 0xd9, 0x7d, 0x55, 0xa2, 0x1c, 0x39, 0xa7, 0x5f, 0x9b, 0x04, 0x33, 0xb8, 0x5d, 0xa4, 0x1b, 0xe2, 0xc2, 0xf1, 0xcd, 0x2d, 0x09 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_setaddonorderafter_ffxivclientstructs_ffxiv_component_gui_atkunitbase__ffxivclientstructs_ffxiv_component_gui_atkunitbase__system_boolean__system_boolean_c1534cd446(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xc1, 0x53, 0x4c, 0xd4, 0x46, 0xa0, 0x86, 0x21, 0x9e, 0xa8, 0xcc, 0x86, 0x98, 0x7f, 0xa5, 0x52 } };
    const AnNativeHash contract = { { 0x90, 0x3d, 0x99, 0x7a, 0xc8, 0x66, 0x75, 0x7a, 0xdf, 0x65, 0xe3, 0x05, 0x38, 0x8e, 0xe9, 0xca, 0x91, 0x5a, 0x31, 0x9d, 0x8b, 0x72, 0x53, 0x7f, 0xad, 0xa1, 0x7f, 0xd1, 0xf6, 0x67, 0xb4, 0x49 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_setaddonvisibility_system_uint16_system_boolean__system_boolean_c48073bc28(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xc4, 0x80, 0x73, 0xbc, 0x28, 0xbe, 0xd2, 0x32, 0xa9, 0x7e, 0x34, 0xc3, 0x30, 0x4e, 0x65, 0x3f } };
    const AnNativeHash contract = { { 0xee, 0x00, 0x93, 0x01, 0x5d, 0xb1, 0x83, 0x89, 0xa0, 0xe9, 0xfa, 0x03, 0x11, 0xd2, 0xa2, 0xbc, 0xce, 0xde, 0x1d, 0x63, 0xd3, 0xbb, 0x24, 0x22, 0x08, 0xc8, 0xf0, 0x31, 0x39, 0x3e, 0x72, 0xe5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_shouldapplyscreentextbasescale_ffxivclientstructs_ffxiv_component_gui_atkunitbase___system_boolean_db1d7081a1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xdb, 0x1d, 0x70, 0x81, 0xa1, 0x4f, 0xe8, 0x1c, 0x83, 0x0e, 0x6c, 0x5e, 0xe7, 0xf8, 0x2d, 0x26 } };
    const AnNativeHash contract = { { 0x50, 0xa8, 0xff, 0x36, 0x23, 0xb1, 0xa3, 0x56, 0xde, 0x0d, 0x6b, 0x0a, 0xb5, 0xc5, 0xaa, 0xa1, 0x40, 0x4f, 0xe4, 0x59, 0xf4, 0xa9, 0x7e, 0x67, 0xaf, 0xff, 0xa7, 0x4d, 0xe7, 0x5f, 0x1d, 0x8e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_shouldapplyuibasescale_ffxivclientstructs_ffxiv_component_gui_atkunitbase___system_boolean_a633b34b76(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa6, 0x33, 0xb3, 0x4b, 0x76, 0x56, 0x3d, 0xe0, 0xb6, 0x52, 0xb6, 0xaf, 0x6d, 0xff, 0x8f, 0xe9 } };
    const AnNativeHash contract = { { 0x12, 0x24, 0x14, 0x14, 0xfd, 0x45, 0xe9, 0x5d, 0xef, 0xff, 0x74, 0xf1, 0x48, 0x59, 0x3b, 0xc7, 0x84, 0x7e, 0xda, 0x7e, 0xb5, 0xf4, 0x36, 0x39, 0xde, 0xe9, 0x14, 0xc4, 0x44, 0xb7, 0xb4, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_gui_atkunitmanager_updatecursor_1f3b38d5ed(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x1f, 0x3b, 0x38, 0xd5, 0xed, 0xbc, 0xe6, 0x24, 0x59, 0xc4, 0xe2, 0xac, 0x0f, 0xba, 0x14, 0x38 } };
    const AnNativeHash contract = { { 0xb6, 0xf0, 0x82, 0x50, 0x82, 0x06, 0x9d, 0x36, 0xbb, 0xc9, 0x6a, 0x17, 0xd2, 0x1c, 0x07, 0xbc, 0x9b, 0xee, 0x3c, 0xbb, 0xb5, 0xf3, 0x60, 0x09, 0x95, 0x66, 0x70, 0x73, 0xbf, 0xed, 0x03, 0x83 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

