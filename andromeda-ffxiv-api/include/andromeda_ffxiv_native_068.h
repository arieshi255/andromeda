#ifndef ANDROMEDA_FFXIV_NATIVE_068_H
#define ANDROMEDA_FFXIV_NATIVE_068_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_enqueuerowlookup_system_uint32_system_uint32_af4e5bf1a2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xaf, 0x4e, 0x5b, 0xf1, 0xa2, 0x1c, 0x33, 0x46, 0xa6, 0x51, 0xa9, 0x6d, 0x15, 0xfb, 0x3a, 0xac } };
    const AnNativeHash contract = { { 0xd0, 0x67, 0xbe, 0x8a, 0x64, 0xd8, 0xaa, 0x67, 0xa1, 0xd3, 0xa4, 0x3b, 0xff, 0xca, 0x4c, 0x1d, 0x5a, 0x8f, 0xa0, 0x17, 0x33, 0x70, 0x10, 0xa3, 0x2a, 0x46, 0xcc, 0x6e, 0xae, 0xb2, 0x66, 0xb2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_prepare_system_uint32_system_uint32_f8044f547e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0xf8, 0x04, 0x4f, 0x54, 0x7e, 0x51, 0x5e, 0x5f, 0x65, 0x19, 0x79, 0x3f, 0xca, 0x8f, 0xfc, 0x76 } };
    const AnNativeHash contract = { { 0xfc, 0x9b, 0xca, 0xdc, 0xa9, 0x5f, 0x70, 0x6a, 0x18, 0x0a, 0xdc, 0xe6, 0xff, 0x8d, 0x25, 0x1e, 0x51, 0xd0, 0x90, 0xe4, 0xb4, 0x90, 0xb9, 0xc7, 0x59, 0xf9, 0xa6, 0xb7, 0x6e, 0x02, 0xd3, 0xa3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_reset_99ffd796ce(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x99, 0xff, 0xd7, 0x96, 0xce, 0x01, 0xf4, 0x30, 0x2f, 0xa2, 0x30, 0x5f, 0xfe, 0x9b, 0xf8, 0xdd } };
    const AnNativeHash contract = { { 0x5f, 0x7c, 0x39, 0x9d, 0x08, 0x96, 0x01, 0x74, 0x14, 0xe8, 0x22, 0x2d, 0xfa, 0x57, 0x85, 0xc6, 0x83, 0x75, 0x69, 0x61, 0xf4, 0x66, 0xff, 0x4d, 0x74, 0x37, 0x06, 0xcc, 0xe4, 0x5d, 0x65, 0xf8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_setrowdescriptor_system_uint32_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor_ffed31ec58(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xff, 0xed, 0x31, 0xec, 0x58, 0x8d, 0x70, 0x56, 0x11, 0x4b, 0x9a, 0x3f, 0x85, 0x86, 0xc4, 0x5c } };
    const AnNativeHash contract = { { 0x87, 0x44, 0x23, 0x65, 0x1d, 0xb6, 0x58, 0x61, 0x72, 0xcf, 0x38, 0xcd, 0xe4, 0x17, 0xc2, 0x08, 0x3c, 0xf4, 0xe7, 0x1a, 0xf4, 0x6e, 0xc0, 0xc8, 0xf4, 0x34, 0x52, 0x7c, 0xdb, 0x5b, 0xce, 0xfd } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_setsheetindex_system_int64_fab37a9ee3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i64(arg0);
    const AnNativeBindingId binding = { { 0xfa, 0xb3, 0x7a, 0x9e, 0xe3, 0x42, 0x3c, 0x51, 0x09, 0x52, 0x97, 0xa0, 0x17, 0x43, 0x7f, 0xd1 } };
    const AnNativeHash contract = { { 0x7d, 0x63, 0x54, 0x6c, 0x92, 0x46, 0xff, 0x50, 0x62, 0xa2, 0x68, 0x0b, 0xc3, 0xa6, 0x43, 0xa2, 0x04, 0xde, 0x30, 0x6d, 0x8d, 0xa0, 0xb7, 0x48, 0x41, 0x76, 0xb2, 0xbf, 0x08, 0x6c, 0x0f, 0x70 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_linklist_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_excel_linklist_1b10b7acc8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x1b, 0x10, 0xb7, 0xac, 0xc8, 0x82, 0xc2, 0xcd, 0x0c, 0x40, 0xae, 0x44, 0xba, 0xe9, 0xb1, 0xed } };
    const AnNativeHash contract = { { 0xd1, 0xba, 0x1e, 0x0c, 0xbb, 0xa8, 0x99, 0xc5, 0x2a, 0x2f, 0xeb, 0xe7, 0x41, 0x42, 0x61, 0x5f, 0x31, 0x15, 0x18, 0x88, 0xcf, 0x29, 0xa2, 0x91, 0x3f, 0xb4, 0x92, 0xa2, 0xe9, 0x94, 0xb4, 0x54 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_configuration_configbase_getconfigoption_system_uint32__ffxivclientstructs_ffxiv_common_configuration_configentry_44857b4841(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x44, 0x85, 0x7b, 0x48, 0x41, 0xb2, 0x85, 0x7e, 0x48, 0xd5, 0x23, 0x94, 0x6f, 0xce, 0x0c, 0xf2 } };
    const AnNativeHash contract = { { 0x42, 0x38, 0x0e, 0xb7, 0x36, 0xd3, 0x76, 0x78, 0x3b, 0x71, 0xf1, 0x74, 0x3c, 0x51, 0x9b, 0x3a, 0x5f, 0x5d, 0x4a, 0x4a, 0x0b, 0x27, 0x76, 0x25, 0xc9, 0xba, 0xc8, 0x46, 0xc7, 0xda, 0xe4, 0x46 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_lua_luathread_resumewithbool_system_boolean__system_int32_b4c77b009b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xb4, 0xc7, 0x7b, 0x00, 0x9b, 0xe0, 0x03, 0x42, 0x61, 0xbc, 0x55, 0x9f, 0x78, 0x5b, 0x93, 0x0f } };
    const AnNativeHash contract = { { 0x82, 0x80, 0x72, 0x52, 0x18, 0x4b, 0x9b, 0x27, 0x50, 0x8f, 0x2e, 0x70, 0xf4, 0x9d, 0xd1, 0xac, 0xc2, 0x1b, 0x62, 0xf4, 0xb7, 0xfd, 0x9b, 0xf5, 0x92, 0x07, 0x2d, 0x36, 0x10, 0x7c, 0xd5, 0x7f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_math_quantizedtransform_dequantize_ffxivclientstructs_ffxiv_common_math_quantizedtransform__ffxivclientstructs_ffxiv_client_graphics_transform_57864fc409(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x57, 0x86, 0x4f, 0xc4, 0x09, 0x02, 0x67, 0x4b, 0xcb, 0xcd, 0xdc, 0x8c, 0x62, 0xb2, 0xcf, 0xe5 } };
    const AnNativeHash contract = { { 0x88, 0x5c, 0x5d, 0x54, 0xb3, 0xd4, 0xc9, 0x1d, 0x3b, 0x06, 0x14, 0x39, 0xcd, 0x96, 0x76, 0xfe, 0xf8, 0x26, 0xfd, 0x07, 0xe9, 0xe5, 0x51, 0x35, 0x11, 0xef, 0xd2, 0x86, 0x72, 0xe5, 0x7a, 0x02 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_math_quantizedtransform_dequantizerotation_ffxivclientstructs_ffxiv_common_math_quantizedtransform__ffxivclientstructs_ffxiv_common_math_quaternion_de5b79a434(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xde, 0x5b, 0x79, 0xa4, 0x34, 0x38, 0x69, 0x9e, 0x1b, 0x59, 0xa2, 0xd3, 0x8d, 0x6c, 0xbd, 0x2d } };
    const AnNativeHash contract = { { 0x25, 0x2d, 0xe8, 0x0e, 0xdd, 0xe6, 0x85, 0x31, 0xbb, 0x41, 0x37, 0xdf, 0xa2, 0x15, 0xca, 0x6e, 0x5d, 0xe0, 0xb4, 0x77, 0x3c, 0xe9, 0xd9, 0xc7, 0x75, 0x5d, 0x34, 0x12, 0x16, 0x87, 0x98, 0x83 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_math_quantizedtransform_quantize_ffxivclientstructs_ffxiv_common_math_quantizedtransform__ffxivclientstructs_ffxiv_client_graphics_transform_e48306f44b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xe4, 0x83, 0x06, 0xf4, 0x4b, 0x25, 0x6a, 0x87, 0x56, 0xf4, 0xad, 0x82, 0x2d, 0x5c, 0xc8, 0x10 } };
    const AnNativeHash contract = { { 0x98, 0xa2, 0x5c, 0xad, 0x14, 0xba, 0x58, 0x9c, 0xb6, 0xd9, 0x52, 0xa3, 0xfc, 0x03, 0xd4, 0xa6, 0x83, 0x12, 0xd3, 0x28, 0x59, 0x09, 0xb9, 0x7f, 0xb3, 0xf4, 0xa7, 0x03, 0x26, 0x19, 0xdd, 0x10 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_math_quantizedvalue_dequantizeanglevalue_system_uint16__system_single_3858029aa8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x38, 0x58, 0x02, 0x9a, 0xa8, 0x17, 0xba, 0x46, 0x4d, 0xaa, 0x12, 0x45, 0x0b, 0x4b, 0x8c, 0x31 } };
    const AnNativeHash contract = { { 0xb4, 0x50, 0xbe, 0x76, 0xb8, 0x33, 0x9c, 0x2f, 0x8d, 0xfc, 0x89, 0xc5, 0xca, 0x1c, 0xf1, 0x6b, 0xd5, 0x7e, 0x79, 0x8a, 0xb2, 0x97, 0x91, 0x88, 0x69, 0x1b, 0xa2, 0xee, 0x45, 0xbf, 0xb4, 0x04 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_math_quantizedvalue_dequantizepositionvalue_system_uint16__system_single_2a0b44376c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint16_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u16(arg0);
    const AnNativeBindingId binding = { { 0x2a, 0x0b, 0x44, 0x37, 0x6c, 0x50, 0x09, 0x9a, 0x3b, 0xe3, 0x82, 0x95, 0x86, 0x2c, 0xf8, 0xdf } };
    const AnNativeHash contract = { { 0x13, 0x0b, 0x2d, 0x61, 0x7d, 0x23, 0xa3, 0x57, 0x56, 0xb4, 0xb8, 0x9c, 0xed, 0xcf, 0xf4, 0xaa, 0x34, 0x15, 0xd5, 0xd6, 0xbe, 0xe4, 0xe6, 0xe1, 0x35, 0x90, 0x69, 0xe4, 0xd2, 0x7d, 0xd8, 0x1f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_completion_categorydata_ctor_system_byte_system_byte__ffxivclientstructs_ffxiv_component_completion_categorydata_d9834c4d74(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, uint8_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    arguments[1] = andromeda_ffxiv_pack_u8(arg1);
    const AnNativeBindingId binding = { { 0xd9, 0x83, 0x4c, 0x4d, 0x74, 0xb5, 0x95, 0xf8, 0x54, 0xf0, 0x87, 0x08, 0x85, 0x63, 0xe3, 0x4f } };
    const AnNativeHash contract = { { 0x2d, 0x1a, 0xcd, 0x1c, 0x19, 0xe7, 0x04, 0x57, 0x82, 0x49, 0x3f, 0xe8, 0x43, 0xdd, 0xdc, 0xaa, 0x2e, 0x80, 0x35, 0x41, 0xbc, 0x76, 0x85, 0x67, 0x69, 0x9b, 0x7c, 0x49, 0xf5, 0xb6, 0x50, 0x07 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_completion_categorydata_sortentries_77c598e1b3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x77, 0xc5, 0x98, 0xe1, 0xb3, 0xc0, 0x00, 0x52, 0xcd, 0xf8, 0xfb, 0x0a, 0x30, 0xc1, 0xdd, 0xdb } };
    const AnNativeHash contract = { { 0xec, 0x31, 0xbf, 0xf0, 0xe2, 0xc2, 0xfc, 0x51, 0xaf, 0xb2, 0x04, 0x69, 0xb5, 0x6a, 0x9e, 0x08, 0xb3, 0x26, 0x0a, 0xec, 0x96, 0xbc, 0xb3, 0x48, 0xf2, 0x0e, 0x06, 0x4b, 0xc7, 0xb2, 0xb5, 0xa0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_completion_completionmodule_clearcompletiondata_bdec7bea75(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xbd, 0xec, 0x7b, 0xea, 0x75, 0x69, 0x17, 0xf0, 0xdd, 0x96, 0xf6, 0xa7, 0x50, 0xf1, 0x55, 0x2c } };
    const AnNativeHash contract = { { 0xc9, 0x56, 0x6c, 0x33, 0xbf, 0xf6, 0x0d, 0xc5, 0x8e, 0x5e, 0x4d, 0x5d, 0xfb, 0xe5, 0xd7, 0xae, 0x18, 0x9e, 0x81, 0x66, 0x15, 0xfe, 0xbb, 0x07, 0x88, 0xed, 0x80, 0xb8, 0x55, 0x60, 0xbe, 0x9b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_completion_completionmodule_getselection_ffxivclientstructs_ffxiv_component_completion_categorydata_completiondatastruct__system_int32_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string___system_int32_0c0e4b6158(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x0c, 0x0e, 0x4b, 0x61, 0x58, 0x99, 0x14, 0x1f, 0x41, 0xb2, 0x93, 0xc8, 0x47, 0x49, 0x09, 0x7e } };
    const AnNativeHash contract = { { 0x34, 0x29, 0x02, 0x59, 0x66, 0x58, 0xea, 0x0c, 0x38, 0x55, 0xd9, 0x5d, 0x6c, 0xcd, 0xba, 0x69, 0x4f, 0x33, 0xb2, 0x57, 0xd7, 0x87, 0x64, 0xb9, 0x9c, 0x8c, 0x24, 0x79, 0x3b, 0xfe, 0xf1, 0x58 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_completion_completionmodule_update_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__system_intptr_0f48881e07(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x0f, 0x48, 0x88, 0x1e, 0x07, 0x65, 0xa1, 0xc2, 0x08, 0x7e, 0x13, 0x67, 0x25, 0x71, 0x33, 0xac } };
    const AnNativeHash contract = { { 0x63, 0x2a, 0xad, 0x8a, 0x56, 0x4c, 0xd5, 0x32, 0x9e, 0xda, 0x02, 0x0f, 0x16, 0x90, 0x47, 0x21, 0x09, 0x14, 0xfd, 0x5b, 0xca, 0x81, 0x5a, 0x05, 0x2e, 0x04, 0xf4, 0xc7, 0x9c, 0x5a, 0x32, 0x1d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelmoduleinterface_getlanguage_ffxivclientstructs_ffxiv_component_excel_excelmoduleinterface_excellanguage_27614a49eb(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x27, 0x61, 0x4a, 0x49, 0xeb, 0x2c, 0x7f, 0x74, 0x3f, 0xf8, 0xb7, 0x12, 0x8e, 0x07, 0xdf, 0x24 } };
    const AnNativeHash contract = { { 0x31, 0xb7, 0x31, 0x93, 0xbc, 0x39, 0x9f, 0x2e, 0x0a, 0x33, 0x55, 0x8c, 0xc1, 0x83, 0x61, 0x43, 0xd0, 0x3e, 0x55, 0x4d, 0x3d, 0xf0, 0x2e, 0x1b, 0x98, 0xb9, 0xb2, 0x1d, 0x8c, 0x8f, 0xed, 0xed } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelpage_containsrowid_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor___system_boolean_f97fcfced0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xf9, 0x7f, 0xcf, 0xce, 0xd0, 0x08, 0x4a, 0xcb, 0xe8, 0x3f, 0x70, 0x53, 0x7d, 0x8e, 0xb4, 0xb6 } };
    const AnNativeHash contract = { { 0xee, 0xb3, 0xf9, 0x79, 0xa8, 0x78, 0xd1, 0xf7, 0x16, 0xe9, 0xe0, 0xcc, 0x11, 0x92, 0x72, 0xe6, 0xb1, 0x04, 0xc0, 0x33, 0x36, 0xc6, 0x1c, 0x85, 0x1e, 0x03, 0x51, 0xa4, 0xc1, 0x23, 0xc0, 0x39 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelrow_getcolumnptr_system_uint32__system_void_21ab737ee2(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0x21, 0xab, 0x73, 0x7e, 0xe2, 0x21, 0x5b, 0xfa, 0xa2, 0x65, 0x8a, 0x23, 0xba, 0x8f, 0xd7, 0x32 } };
    const AnNativeHash contract = { { 0xd9, 0x64, 0x37, 0xf4, 0xc7, 0x33, 0xc6, 0x14, 0xaa, 0xb4, 0x8e, 0xce, 0xe8, 0x22, 0x6a, 0x0d, 0xb3, 0x3d, 0xa0, 0xb7, 0xf9, 0xd9, 0xd9, 0x58, 0x76, 0x33, 0x9b, 0xc4, 0x05, 0x81, 0x9a, 0x76 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelrow_iscolumnrsv_system_uint32__system_boolean_fc1d06deb6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xfc, 0x1d, 0x06, 0xde, 0xb6, 0x75, 0xea, 0x90, 0x9f, 0x44, 0x20, 0x44, 0xf1, 0xe8, 0xf5, 0xba } };
    const AnNativeHash contract = { { 0x6e, 0xe0, 0x47, 0x4a, 0xa7, 0x92, 0xc7, 0xe4, 0xc7, 0xc5, 0x1a, 0xda, 0x8a, 0xc0, 0x92, 0x87, 0x4f, 0x33, 0xe6, 0xf9, 0x82, 0x3f, 0x84, 0x5f, 0x35, 0xa8, 0xa4, 0x78, 0xb7, 0x61, 0x2d, 0xc0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelrow_resolvestringcolumnindirection_system_void___system_void_ad5bb4bec9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xad, 0x5b, 0xb4, 0xbe, 0xc9, 0xdd, 0x12, 0xda, 0x58, 0x8c, 0xfb, 0xea, 0x45, 0x00, 0x52, 0x32 } };
    const AnNativeHash contract = { { 0x44, 0xff, 0x9d, 0x57, 0xfc, 0x85, 0xba, 0x0d, 0xb8, 0x95, 0x3d, 0x74, 0x40, 0x50, 0x72, 0xa6, 0x0e, 0x8b, 0x59, 0x0f, 0x55, 0x18, 0x4c, 0x7f, 0x0a, 0x17, 0x54, 0x21, 0xf2, 0x05, 0x12, 0x50 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor_assignindividual_system_int32_system_int16__system_int16_f9ae726c70(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, int16_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_i16(arg2);
    const AnNativeBindingId binding = { { 0xf9, 0xae, 0x72, 0x6c, 0x70, 0x8f, 0x08, 0xcb, 0x30, 0x76, 0x8f, 0xdb, 0x71, 0xca, 0xe3, 0x74 } };
    const AnNativeHash contract = { { 0x94, 0x7f, 0x13, 0xb6, 0x30, 0x4c, 0xba, 0x10, 0xc3, 0x33, 0x18, 0xbc, 0x19, 0xf9, 0x57, 0x7c, 0x00, 0x4c, 0x42, 0x80, 0x61, 0x4f, 0xda, 0x48, 0xb2, 0xbf, 0xb0, 0x02, 0x14, 0xe9, 0xc8, 0xb8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_clear_af45a24ab3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xaf, 0x45, 0xa2, 0x4a, 0xb3, 0x02, 0x35, 0xd6, 0x6a, 0x80, 0xc8, 0x0e, 0xe9, 0xa6, 0xfe, 0xc9 } };
    const AnNativeHash contract = { { 0x31, 0x5e, 0x7b, 0xcc, 0x48, 0x6d, 0x41, 0x09, 0xa5, 0x38, 0x38, 0x8a, 0x12, 0x84, 0x78, 0x09, 0x7a, 0x56, 0xae, 0xbd, 0x4a, 0x5b, 0xd2, 0x9e, 0xe9, 0xff, 0xf3, 0x18, 0xb4, 0xab, 0x9e, 0x65 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_dtor_system_byte__ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_8d85d02b44(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x8d, 0x85, 0xd0, 0x2b, 0x44, 0x8c, 0x52, 0x73, 0x1c, 0xfd, 0xf8, 0x04, 0x79, 0x5c, 0xee, 0x65 } };
    const AnNativeHash contract = { { 0xe6, 0xad, 0x78, 0x8e, 0x89, 0xcf, 0x24, 0x45, 0x39, 0x9d, 0x7b, 0x9c, 0x88, 0x98, 0x92, 0x16, 0x1a, 0xb3, 0x97, 0xa6, 0x6d, 0xd6, 0xdf, 0x40, 0xce, 0x24, 0xc6, 0xbf, 0x80, 0x0c, 0xa9, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_getallocatedrowcount_system_uint32_56f349dcc3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x56, 0xf3, 0x49, 0xdc, 0xc3, 0xc6, 0x89, 0x13, 0x89, 0xd3, 0xbc, 0xb5, 0xc9, 0x3a, 0x61, 0x1a } };
    const AnNativeHash contract = { { 0x94, 0x05, 0x77, 0x2b, 0x18, 0x67, 0x67, 0x29, 0xd7, 0x9c, 0xbc, 0x17, 0x5d, 0x12, 0x92, 0x36, 0x60, 0x0a, 0x56, 0xb7, 0xe6, 0xcd, 0x2c, 0xa0, 0x6c, 0x52, 0x47, 0x28, 0x81, 0x75, 0x33, 0x7c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_getrowbydescriptor_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_af4cc9908f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xaf, 0x4c, 0xc9, 0x90, 0x8f, 0x01, 0x17, 0x80, 0x78, 0x48, 0xaf, 0x9c, 0xd5, 0x84, 0x22, 0xfc } };
    const AnNativeHash contract = { { 0xe7, 0x73, 0x4a, 0x34, 0x2e, 0x57, 0x20, 0xbc, 0x08, 0x03, 0xb5, 0x8e, 0xb2, 0x6d, 0x07, 0xd5, 0x8e, 0xfe, 0x8c, 0x87, 0x88, 0xbf, 0x02, 0x08, 0xc0, 0x82, 0x3c, 0x73, 0x3f, 0x5a, 0x21, 0x64 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_getrowbyindex_system_uint32_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_3e9620c3de(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x3e, 0x96, 0x20, 0xc3, 0xde, 0x74, 0x77, 0x29, 0xd8, 0xa8, 0x48, 0x00, 0x6d, 0x79, 0xc3, 0x83 } };
    const AnNativeHash contract = { { 0x02, 0xd1, 0x33, 0xac, 0x9c, 0xec, 0xae, 0xab, 0xbd, 0x30, 0x61, 0x50, 0x35, 0xaa, 0x1b, 0xb1, 0xf7, 0x34, 0x12, 0x8b, 0x39, 0x21, 0x05, 0x5e, 0xa6, 0x89, 0x58, 0xa2, 0x64, 0xe0, 0x4f, 0xd9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_setdesiredcapacity_system_uint32_ebc17fc560(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    const AnNativeBindingId binding = { { 0xeb, 0xc1, 0x7f, 0xc5, 0x60, 0xab, 0x58, 0x76, 0x34, 0x13, 0x74, 0xca, 0xe1, 0xa3, 0xba, 0xc9 } };
    const AnNativeHash contract = { { 0x24, 0x50, 0x3e, 0x92, 0x6a, 0x9c, 0x13, 0x04, 0xc4, 0xb8, 0x8b, 0x0b, 0x43, 0x0f, 0x17, 0xaa, 0x9a, 0xd1, 0xa1, 0x5c, 0xb7, 0xbc, 0xca, 0x79, 0xda, 0xf9, 0x7b, 0x2d, 0xe6, 0x85, 0xdb, 0xfb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelpagerowresolver_storerow_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor__ffxivclientstructs_ffxiv_component_excel_excelrow___system_boolean_7a638ad36b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x7a, 0x63, 0x8a, 0xd3, 0x6b, 0x5b, 0x70, 0x5e, 0x63, 0xfc, 0xf1, 0xce, 0xf2, 0x1b, 0x79, 0xdf } };
    const AnNativeHash contract = { { 0x19, 0x39, 0xe4, 0xe0, 0x74, 0x75, 0x37, 0xd4, 0x63, 0xaa, 0xda, 0x90, 0xf3, 0x55, 0xb3, 0x99, 0xc8, 0x3c, 0x38, 0x63, 0xf6, 0x1e, 0xc6, 0x43, 0x4f, 0x7b, 0x07, 0xdd, 0x6a, 0xad, 0x5f, 0x6b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_decref_730bd41b3c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x73, 0x0b, 0xd4, 0x1b, 0x3c, 0xbc, 0x0c, 0xaa, 0x0f, 0x44, 0x90, 0xdf, 0x61, 0xbe, 0x93, 0x06 } };
    const AnNativeHash contract = { { 0xee, 0x36, 0x61, 0x7a, 0x85, 0x5f, 0x78, 0xbe, 0xa5, 0xaf, 0xe8, 0x48, 0xe0, 0xc8, 0xd1, 0x5c, 0x84, 0xb9, 0x2a, 0x27, 0x3c, 0x52, 0x7f, 0x20, 0x74, 0xa4, 0xaf, 0x20, 0xc8, 0xdc, 0xbf, 0x94 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

