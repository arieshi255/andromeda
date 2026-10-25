#ifndef ANDROMEDA_FFXIV_NATIVE_087_H
#define ANDROMEDA_FFXIV_NATIVE_087_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_enforceskeletonconstraintsmodelspace_886e65c4e7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x88, 0x6e, 0x65, 0xc4, 0xe7, 0x79, 0x9c, 0xb4, 0x79, 0x03, 0x3a, 0x2b, 0xed, 0x00, 0xe0, 0xec } };
    const AnNativeHash contract = { { 0xc4, 0xff, 0x8f, 0x40, 0x53, 0x60, 0x0f, 0x6e, 0xfe, 0xc8, 0xa6, 0x8e, 0x5f, 0x7c, 0xaf, 0xad, 0x14, 0x3d, 0xb7, 0xbc, 0x26, 0xf8, 0xe4, 0x74, 0x25, 0x05, 0xe5, 0xc7, 0x78, 0xe2, 0xf2, 0xdb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_getmodelspaceaabb_ffxivclientstructs_havok_common_base_types_geometry_hkaabb_f8c2e4ca82(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xf8, 0xc2, 0xe4, 0xca, 0x82, 0x90, 0xf1, 0x21, 0x49, 0xe6, 0x74, 0x3e, 0x77, 0x7e, 0x20, 0xd9 } };
    const AnNativeHash contract = { { 0x8f, 0x43, 0xbc, 0x13, 0x1d, 0x7a, 0x7c, 0x64, 0x74, 0x82, 0xe7, 0xa8, 0x63, 0x7e, 0x3f, 0x68, 0xe9, 0x47, 0xeb, 0xbc, 0x2b, 0x0e, 0x2f, 0x6f, 0x56, 0x0a, 0x49, 0x54, 0x70, 0xd7, 0x8c, 0x38 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_getsyncedposelocalspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_52b802163c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x52, 0xb8, 0x02, 0x16, 0x3c, 0x63, 0x13, 0x2a, 0xcc, 0x6e, 0xc4, 0xe6, 0x5f, 0x19, 0xe0, 0x94 } };
    const AnNativeHash contract = { { 0x38, 0x4f, 0xcb, 0xa7, 0xea, 0xfb, 0x0b, 0x05, 0xc7, 0x23, 0x6a, 0x45, 0x96, 0x08, 0x75, 0x87, 0x9e, 0x9b, 0x2e, 0x4e, 0xaf, 0x8b, 0x2f, 0x95, 0x8a, 0x00, 0x10, 0x44, 0xe3, 0xfb, 0xa6, 0x0a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_getsyncedposemodelspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_4a45e31726(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x4a, 0x45, 0xe3, 0x17, 0x26, 0xff, 0x36, 0x35, 0x5c, 0xd1, 0x97, 0x32, 0x57, 0x2b, 0x5f, 0xf9 } };
    const AnNativeHash contract = { { 0xb1, 0x63, 0x8b, 0xab, 0x9a, 0x07, 0xa7, 0xd7, 0x9a, 0x30, 0x14, 0xff, 0x55, 0xe1, 0x7b, 0xe9, 0xfc, 0x52, 0x19, 0xce, 0x81, 0xfa, 0xef, 0xbc, 0x96, 0x18, 0x2d, 0x29, 0x14, 0x40, 0x18, 0x0f } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_setposelocalspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_73450403ec(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x73, 0x45, 0x04, 0x03, 0xec, 0xd8, 0xcf, 0x40, 0x55, 0x8d, 0xec, 0xb5, 0x25, 0xdf, 0xf8, 0x19 } };
    const AnNativeHash contract = { { 0xbb, 0xd6, 0x9b, 0xab, 0x51, 0x04, 0xad, 0x39, 0xc1, 0xaa, 0xb8, 0x53, 0x45, 0xb6, 0xae, 0x8b, 0x78, 0xe0, 0x72, 0x33, 0xb4, 0x7e, 0xaa, 0xad, 0x16, 0xe3, 0x13, 0xe0, 0x1b, 0xbd, 0x03, 0x5e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_setposemodelspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_30e4d66d1c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x30, 0xe4, 0xd6, 0x6d, 0x1c, 0xaa, 0x94, 0x48, 0x4d, 0x79, 0x06, 0x25, 0x6b, 0x12, 0x0c, 0xa4 } };
    const AnNativeHash contract = { { 0x60, 0xbe, 0x76, 0x1e, 0x23, 0x4d, 0x6a, 0x6d, 0x69, 0xd7, 0x59, 0x83, 0xa3, 0x68, 0xc0, 0x7d, 0x4b, 0xaf, 0x89, 0x9c, 0xb2, 0x5d, 0x13, 0xfd, 0x93, 0x0e, 0x56, 0x99, 0x34, 0x84, 0x90, 0xdc } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_settoreferencepose_00669fc7a3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x00, 0x66, 0x9f, 0xc7, 0xa3, 0x9b, 0xf9, 0x48, 0x55, 0xe1, 0xdd, 0xc4, 0x54, 0x27, 0x42, 0x29 } };
    const AnNativeHash contract = { { 0x1e, 0xbe, 0x58, 0x97, 0xbb, 0x27, 0x26, 0xd0, 0xed, 0x86, 0xdb, 0x3f, 0xf5, 0x60, 0x75, 0x4e, 0x28, 0xa7, 0xbd, 0xcd, 0x1e, 0x94, 0xf4, 0x70, 0xea, 0x01, 0xa9, 0x5f, 0xf8, 0x0e, 0xdb, 0x8e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_synclocalspace_4cdad16439(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x4c, 0xda, 0xd1, 0x64, 0x39, 0x6f, 0x92, 0x13, 0xe0, 0x00, 0x3c, 0xb2, 0xfb, 0x44, 0xc5, 0x32 } };
    const AnNativeHash contract = { { 0xc1, 0x19, 0xa2, 0xb2, 0x0b, 0x14, 0xe9, 0x46, 0x86, 0x04, 0xd2, 0x8e, 0x21, 0xf5, 0x53, 0x62, 0xbf, 0x9f, 0xca, 0xc6, 0xa5, 0xbd, 0x87, 0x2f, 0x08, 0xfc, 0x14, 0x70, 0x2d, 0x66, 0x1c, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_syncmodelspace_f7b98b7d93(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf7, 0xb9, 0x8b, 0x7d, 0x93, 0x06, 0xca, 0xd2, 0x87, 0xee, 0x25, 0x39, 0xed, 0x52, 0xb8, 0xbf } };
    const AnNativeHash contract = { { 0x10, 0x12, 0x7e, 0x99, 0x85, 0x87, 0xff, 0xab, 0xdd, 0x7c, 0x63, 0x68, 0x62, 0xdc, 0x1c, 0xb4, 0x81, 0xad, 0x0c, 0xac, 0x60, 0xce, 0x5c, 0x95, 0x9d, 0x78, 0x12, 0x61, 0x70, 0x64, 0x2a, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_calcaabb_system_uint32_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_types_geometry_hkaabb_6ed89513a3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    const AnNativeBindingId binding = { { 0x6e, 0xd8, 0x95, 0x13, 0xa3, 0xae, 0x72, 0x1b, 0x67, 0xef, 0x1d, 0x2e, 0x4f, 0xed, 0x2d, 0x81 } };
    const AnNativeHash contract = { { 0x9b, 0xa3, 0x29, 0x56, 0x6c, 0x3c, 0xc8, 0xb6, 0x7b, 0xbb, 0x0a, 0xa6, 0x93, 0xb3, 0x76, 0xe4, 0x83, 0xc3, 0x74, 0x6a, 0x88, 0xe6, 0x63, 0x36, 0x90, 0x5c, 0x6f, 0xd2, 0xb2, 0x10, 0x67, 0x76 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_enforceposeconstraintsmodelspace_ffxivclientstructs_havok_animation_rig_hkaskeleton__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_7ddafb6429(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x7d, 0xda, 0xfb, 0x64, 0x29, 0x36, 0x5e, 0xfc, 0xaf, 0x77, 0xfb, 0xc6, 0xc6, 0x2d, 0xe6, 0x57 } };
    const AnNativeHash contract = { { 0xdb, 0xc8, 0x5a, 0xc2, 0xe8, 0x42, 0x54, 0xe5, 0xe6, 0x68, 0xff, 0x92, 0x6c, 0x60, 0x10, 0x37, 0x50, 0x3d, 0x1d, 0x9f, 0x10, 0x8b, 0xf2, 0x1f, 0x95, 0xf9, 0x17, 0xd5, 0x49, 0xce, 0xd5, 0xea } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_getancestors_ffxivclientstructs_havok_animation_rig_hkaskeleton__system_int16_ffxivclientstructs_havok_common_base_container_array_hkarray_system_int16_eb1db7ce4c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int16_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xeb, 0x1d, 0xb7, 0xce, 0x4c, 0x35, 0xe0, 0x31, 0x90, 0xbd, 0xfa, 0x8e, 0xaf, 0x4b, 0xa8, 0x17 } };
    const AnNativeHash contract = { { 0xc7, 0xe9, 0xab, 0x07, 0x6f, 0xe8, 0x1f, 0xc6, 0x7b, 0x28, 0x0c, 0x72, 0x05, 0x58, 0xe3, 0xa1, 0x8c, 0xe7, 0xae, 0xba, 0x7c, 0xb3, 0x8a, 0x34, 0x29, 0xa3, 0x83, 0x26, 0xde, 0x68, 0xae, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_hasvalidpartitions_ffxivclientstructs_havok_animation_rig_hkaskeleton___system_byte_ef480ab82e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xef, 0x48, 0x0a, 0xb8, 0x2e, 0xc8, 0xd7, 0xcd, 0x93, 0x17, 0xf1, 0x16, 0x2c, 0xd0, 0x5c, 0x24 } };
    const AnNativeHash contract = { { 0x95, 0xd8, 0x77, 0x21, 0x37, 0x1d, 0xf0, 0xd9, 0xd1, 0x70, 0xa7, 0x4f, 0x58, 0x4f, 0x51, 0x2a, 0x9f, 0xd7, 0xcb, 0x5d, 0x24, 0x08, 0x2d, 0x79, 0xcc, 0x7e, 0x09, 0x1f, 0xe2, 0x42, 0xc8, 0xae } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_markdescendants_ffxivclientstructs_havok_animation_rig_hkaskeleton__system_int32_system_boolean__system_boolean_c3c932953e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeAddress arg2, uint8_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u8(arg3);
    const AnNativeBindingId binding = { { 0xc3, 0xc9, 0x32, 0x95, 0x3e, 0xb9, 0x95, 0xa0, 0xd1, 0x33, 0x6f, 0x3f, 0x2d, 0x5f, 0xdd, 0x41 } };
    const AnNativeHash contract = { { 0xda, 0x20, 0x6f, 0xb8, 0x70, 0xf8, 0x0d, 0x48, 0x9b, 0x01, 0xe0, 0x63, 0x97, 0x1d, 0x3d, 0xe9, 0x18, 0xe8, 0x26, 0x4c, 0x0a, 0xe1, 0xf1, 0x85, 0xa9, 0x5d, 0xbe, 0x54, 0xdf, 0x07, 0x84, 0x8b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_transformlocalposetomodelpose_system_int32_system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_cb9b9aa70a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xcb, 0x9b, 0x9a, 0xa7, 0x0a, 0x1d, 0xa7, 0x82, 0x0f, 0xb1, 0x37, 0x52, 0x0d, 0x7b, 0x32, 0x37 } };
    const AnNativeHash contract = { { 0x37, 0x55, 0x7c, 0xc9, 0xe3, 0x27, 0xba, 0x73, 0xec, 0xb3, 0x7e, 0xac, 0xc6, 0xbe, 0x4a, 0x90, 0x09, 0x59, 0xe0, 0xff, 0x78, 0x3f, 0xaa, 0x36, 0x21, 0xb6, 0xb4, 0xa1, 0xa4, 0xce, 0x05, 0x4c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_transformlocalposetoworldpose_system_int32_system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_09264dc9c7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    const AnNativeBindingId binding = { { 0x09, 0x26, 0x4d, 0xc9, 0xc7, 0x55, 0xdc, 0x2a, 0x69, 0x8d, 0x45, 0x6c, 0x9f, 0xce, 0x10, 0xa2 } };
    const AnNativeHash contract = { { 0xf9, 0x06, 0xfc, 0xa9, 0x85, 0xb5, 0x54, 0xa9, 0x8f, 0x65, 0x84, 0x19, 0x3f, 0x4b, 0x18, 0x5b, 0x2a, 0xd7, 0x1f, 0x30, 0xff, 0x75, 0xab, 0xb1, 0xd3, 0x04, 0x2c, 0xea, 0xd6, 0xc0, 0x12, 0x7d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_transformmodelposetolocalpose_system_int32_system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_31d1f72c16(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x31, 0xd1, 0xf7, 0x2c, 0x16, 0xeb, 0x90, 0xc9, 0xd7, 0x65, 0x46, 0x84, 0x77, 0x14, 0xe6, 0xe9 } };
    const AnNativeHash contract = { { 0x9e, 0x42, 0xf3, 0x73, 0x57, 0x89, 0xe7, 0x7d, 0xe9, 0xfb, 0xcf, 0xcc, 0x1f, 0x1a, 0x38, 0x99, 0x98, 0xc8, 0xc2, 0x4c, 0x05, 0xf0, 0x88, 0x5b, 0x5e, 0x37, 0x09, 0xa2, 0x9c, 0xb6, 0xd5, 0xc1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkaskeletonutils_transformworldposetolocalpose_system_int32_system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_d6736943d4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    const AnNativeBindingId binding = { { 0xd6, 0x73, 0x69, 0x43, 0xd4, 0xcb, 0x67, 0x17, 0xeb, 0x88, 0xd0, 0x67, 0x62, 0x9f, 0xb7, 0x0a } };
    const AnNativeHash contract = { { 0x3e, 0x11, 0xb8, 0xf0, 0x60, 0x89, 0xb2, 0xd1, 0x0e, 0x0c, 0xf4, 0xf4, 0x88, 0x94, 0xfc, 0xf3, 0x3e, 0x42, 0xb7, 0x71, 0x80, 0x6b, 0xcd, 0x4b, 0x92, 0xd5, 0x82, 0x99, 0xe6, 0xfd, 0x93, 0xc0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_fastrenormalizebatch1_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_single__system_uint32_fa01ec75b3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xfa, 0x01, 0xec, 0x75, 0xb3, 0x37, 0x3b, 0xe5, 0x52, 0x3a, 0x39, 0x6d, 0x37, 0xd6, 0x44, 0x15 } };
    const AnNativeHash contract = { { 0xaf, 0x95, 0x35, 0x5e, 0x0e, 0x73, 0x46, 0x38, 0xd8, 0x96, 0x68, 0xf0, 0x56, 0x34, 0x9d, 0xe6, 0x6f, 0x22, 0x7f, 0xd1, 0xfb, 0x97, 0x32, 0x3e, 0x33, 0xea, 0x3b, 0xe2, 0xe0, 0x43, 0x0c, 0x12 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_fastrenormalizebatch2_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_single_system_uint32_b6164f4626(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0xb6, 0x16, 0x4f, 0x46, 0x26, 0x9f, 0x13, 0xe9, 0xc8, 0x3c, 0x10, 0x5a, 0xa2, 0x25, 0xfa, 0x48 } };
    const AnNativeHash contract = { { 0xf2, 0xc1, 0x75, 0xd1, 0x1a, 0xcb, 0x8a, 0x54, 0x67, 0x55, 0xd5, 0x34, 0xce, 0xde, 0x87, 0xe6, 0x8a, 0x19, 0x11, 0x7a, 0x0e, 0x21, 0xa9, 0x54, 0x13, 0x77, 0x77, 0x66, 0xf3, 0x7f, 0xf6, 0x18 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_fastrenormalizequaternionbatch_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_uint32_1d4d74ae8d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    const AnNativeBindingId binding = { { 0x1d, 0x4d, 0x74, 0xae, 0x8d, 0xbd, 0xef, 0x3d, 0xc2, 0xa3, 0xa8, 0xc3, 0x8b, 0x80, 0x4b, 0xde } };
    const AnNativeHash contract = { { 0x38, 0x03, 0xb4, 0x38, 0xa6, 0x98, 0x99, 0xd4, 0x16, 0x99, 0x87, 0xbc, 0x1f, 0xce, 0x95, 0x46, 0x14, 0xab, 0x8f, 0xb2, 0x11, 0x58, 0x88, 0x07, 0x0e, 0x5f, 0x2e, 0xac, 0x4d, 0x74, 0x66, 0xff } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_get4x4columnmajor_system_single_e56cda70d0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xe5, 0x6c, 0xda, 0x70, 0xd0, 0xdd, 0x88, 0x0e, 0xa1, 0xae, 0xf9, 0x79, 0x3f, 0xa5, 0x6f, 0x71 } };
    const AnNativeHash contract = { { 0x51, 0xb4, 0x08, 0x42, 0x0d, 0x16, 0xa8, 0x9a, 0x25, 0x30, 0xce, 0x8c, 0x5e, 0xdb, 0x89, 0xd4, 0xdb, 0x75, 0xd3, 0x72, 0x9a, 0xba, 0xc8, 0x25, 0x63, 0x26, 0xcd, 0x13, 0xa0, 0x44, 0x6d, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_isok_system_single__system_boolean_b5bcb60768(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0xb5, 0xbc, 0xb6, 0x07, 0x68, 0xa1, 0x17, 0xd4, 0x59, 0xcd, 0x1f, 0x64, 0x76, 0xef, 0xfd, 0x81 } };
    const AnNativeHash contract = { { 0xa4, 0xb8, 0xaa, 0x86, 0x6e, 0xfa, 0xeb, 0x1a, 0x38, 0x3d, 0xcd, 0x94, 0x04, 0x89, 0x19, 0x44, 0xf3, 0xdd, 0x2e, 0xc8, 0x1e, 0xbf, 0x30, 0x0b, 0x4e, 0x5b, 0xd8, 0x43, 0xc6, 0xdd, 0xec, 0x50 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_set_ffxivclientstructs_havok_common_base_math_matrix_hkmatrix4f___system_boolean_f31e864d16(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xf3, 0x1e, 0x86, 0x4d, 0x16, 0xd8, 0x0d, 0xa8, 0x15, 0x27, 0x07, 0x79, 0x5f, 0x74, 0x70, 0xa3 } };
    const AnNativeHash contract = { { 0xa4, 0x59, 0xd4, 0x7d, 0xc3, 0xf9, 0x6c, 0xb4, 0xae, 0x01, 0x20, 0xc4, 0x6b, 0x84, 0x17, 0x9f, 0xb3, 0xba, 0x24, 0xd5, 0xa6, 0xab, 0x73, 0x9a, 0x4b, 0x44, 0x3e, 0x48, 0x7c, 0x8f, 0xa9, 0x9b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_set4x4columnmajor_system_single___system_boolean_91042b3117(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x91, 0x04, 0x2b, 0x31, 0x17, 0x67, 0xd2, 0x34, 0x68, 0x14, 0x4a, 0xa9, 0x4c, 0xcc, 0x2f, 0x65 } };
    const AnNativeHash contract = { { 0xa5, 0x4a, 0xed, 0x2b, 0xe2, 0xd9, 0x51, 0x20, 0x91, 0x58, 0x45, 0x96, 0xea, 0x40, 0xb8, 0x9f, 0x71, 0xd3, 0x76, 0xe2, 0x5f, 0xe9, 0x2f, 0x54, 0xc1, 0x9e, 0xd1, 0x4d, 0xff, 0x25, 0x4e, 0x3b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf_isok_system_single__system_byte_c0c69063ff(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0xc0, 0xc6, 0x90, 0x63, 0xff, 0xc2, 0x64, 0x65, 0x70, 0x2b, 0xa9, 0x37, 0xee, 0xda, 0x6b, 0x87 } };
    const AnNativeHash contract = { { 0x3a, 0x45, 0x1b, 0xa8, 0x0b, 0x9f, 0x67, 0xad, 0xa8, 0xd1, 0xe0, 0x7a, 0xc8, 0xaa, 0x9e, 0x14, 0xbe, 0x64, 0x43, 0x6b, 0xc3, 0xdf, 0x9d, 0x1c, 0x44, 0xfa, 0x45, 0xfb, 0x5f, 0x31, 0xca, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf_setaxisangle1_ffxivclientstructs_havok_common_base_math_vector_hkvector4f__system_single_9a715b9f82(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0x9a, 0x71, 0x5b, 0x9f, 0x82, 0x79, 0xde, 0x42, 0xd5, 0xfb, 0x82, 0x95, 0x3f, 0x2e, 0xdd, 0x42 } };
    const AnNativeHash contract = { { 0xdd, 0x47, 0xfe, 0xf1, 0x10, 0x4a, 0x05, 0xf1, 0x30, 0x24, 0xb9, 0xa8, 0x85, 0xeb, 0x72, 0xa6, 0x31, 0xda, 0x82, 0x5f, 0xb8, 0xd6, 0x88, 0x06, 0x96, 0x69, 0xb5, 0x4b, 0x23, 0x60, 0x6e, 0x91 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf_setfromeulerangles1_system_single_system_single_system_single_2d83ff4077(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, float arg1, float arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    arguments[2] = andromeda_ffxiv_pack_f32(arg2);
    const AnNativeBindingId binding = { { 0x2d, 0x83, 0xff, 0x40, 0x77, 0x0f, 0xa9, 0x83, 0xef, 0x37, 0x1e, 0x67, 0x91, 0xdb, 0xf1, 0x55 } };
    const AnNativeHash contract = { { 0xb6, 0x9e, 0x8e, 0x0c, 0xd6, 0xc0, 0xec, 0x59, 0x1d, 0x51, 0x7f, 0x1a, 0xde, 0x94, 0xa5, 0x07, 0x78, 0xc2, 0xcd, 0x7e, 0x57, 0xe7, 0x08, 0xd1, 0x94, 0xa6, 0x42, 0x07, 0x7d, 0xa2, 0x90, 0x23 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf_setfromeulerangles2_ffxivclientstructs_havok_common_base_math_vector_hksimdfloat32__ffxivclientstructs_havok_common_base_math_vector_hksimdfloat32__ffxivclientstructs_havok_common_base_math_vector_hksimdfloat32_c4307aeeaa(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xc4, 0x30, 0x7a, 0xee, 0xaa, 0xa1, 0x4e, 0xdd, 0x31, 0x23, 0xcf, 0x90, 0xc2, 0xdb, 0xc3, 0xce } };
    const AnNativeHash contract = { { 0xe7, 0xe9, 0x55, 0x5d, 0x3f, 0x64, 0x9b, 0x9a, 0x52, 0x4b, 0x8a, 0xc0, 0x3b, 0xde, 0x4a, 0x27, 0xfc, 0xa7, 0xd4, 0x18, 0x93, 0x37, 0x73, 0xc1, 0xd2, 0x28, 0x68, 0x8f, 0x0d, 0xc3, 0x87, 0x2a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf_setslerp_ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf__ffxivclientstructs_havok_common_base_math_quaternion_hkquaternionf__ffxivclientstructs_havok_common_base_math_vector_hksimdfloat32_700561b228(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x70, 0x05, 0x61, 0xb2, 0x28, 0xea, 0x2a, 0x03, 0x98, 0x5b, 0xe9, 0x92, 0xd0, 0x47, 0x13, 0x0e } };
    const AnNativeHash contract = { { 0x49, 0xac, 0xfb, 0xc9, 0xae, 0x27, 0x6a, 0x3e, 0x17, 0xc2, 0xf4, 0xef, 0x90, 0x4f, 0x6f, 0x1d, 0x18, 0x65, 0xe2, 0x5f, 0x9f, 0x94, 0xcd, 0x65, 0xa6, 0x76, 0x53, 0x02, 0xbb, 0xd3, 0x2d, 0xcf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_object_hkbaseobject_virtdtor_system_byte__ffxivclientstructs_havok_common_base_object_hkbaseobject_3929af4a2c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x39, 0x29, 0xaf, 0x4a, 0x2c, 0x34, 0x7e, 0xcc, 0x25, 0xae, 0x28, 0x5b, 0xba, 0x60, 0x60, 0xd4 } };
    const AnNativeHash contract = { { 0xca, 0x96, 0xb0, 0x55, 0xe1, 0x7f, 0x5a, 0xa3, 0x1a, 0x76, 0x9f, 0x22, 0x4c, 0xff, 0x90, 0xce, 0x41, 0x8f, 0x0a, 0x9a, 0xa2, 0xce, 0x98, 0x3a, 0x1a, 0xcc, 0xe7, 0x08, 0x32, 0x64, 0x6a, 0xbb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_object_hkreferencedobject_removereference_45e46b7907(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x45, 0xe4, 0x6b, 0x79, 0x07, 0x43, 0x18, 0x8d, 0xfb, 0x63, 0x6c, 0x6d, 0x34, 0xe4, 0xe3, 0xff } };
    const AnNativeHash contract = { { 0x5c, 0x20, 0xab, 0x24, 0x82, 0x52, 0xe5, 0xb4, 0x5a, 0x82, 0xce, 0x02, 0x23, 0x99, 0x78, 0x2f, 0x9a, 0x13, 0x3b, 0xa8, 0x59, 0xad, 0xe2, 0xc7, 0x2e, 0xd1, 0x69, 0xa1, 0x58, 0xd2, 0xb1, 0x35 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

