#ifndef ANDROMEDA_FFXIV_NATIVE_067_H
#define ANDROMEDA_FFXIV_NATIVE_067_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcolliderplanetwosided_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_colliderplane_076bd70669(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x07, 0x6b, 0xd7, 0x06, 0x69, 0x94, 0xcb, 0x2d, 0x87, 0x19, 0xa1, 0xbd, 0xb4, 0x48, 0x46, 0xfd } };
    const AnNativeHash contract = { { 0xcf, 0x7b, 0x79, 0x28, 0x78, 0x95, 0xa0, 0x26, 0x7c, 0x20, 0x4b, 0x58, 0x40, 0x03, 0xfa, 0x40, 0xfc, 0xa2, 0x0e, 0x33, 0xe0, 0x4e, 0xf4, 0x9e, 0x86, 0xe4, 0x83, 0x4e, 0xd1, 0xae, 0xd2, 0x82 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcollidersphere_system_uint64_system_numerics_vector3__system_numerics_vector3__system_numerics_vector3___ffxivclientstructs_ffxiv_common_component_bgcollision_collidersphere_b52efc2856(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xb5, 0x2e, 0xfc, 0x28, 0x56, 0x35, 0x0a, 0xae, 0x8a, 0xf9, 0x0b, 0x59, 0x10, 0x65, 0x0b, 0x6e } };
    const AnNativeHash contract = { { 0x34, 0x45, 0xb7, 0x2a, 0xfb, 0xf8, 0x58, 0xf9, 0x9c, 0x29, 0x81, 0xf1, 0x5d, 0xba, 0x31, 0xf5, 0xef, 0xe9, 0x20, 0xb6, 0xe3, 0xe7, 0x91, 0xad, 0x60, 0xd2, 0x4f, 0x9f, 0xa2, 0x4d, 0xf4, 0xc1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_addcolliderstreamed_system_uint64_system_byte__system_boolean__ffxivclientstructs_ffxiv_common_component_bgcollision_colliderstreamed_cd89716978(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeAddress arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xcd, 0x89, 0x71, 0x69, 0x78, 0x9e, 0x21, 0x9b, 0x83, 0xb2, 0x63, 0x34, 0x2d, 0x9e, 0x81, 0x2d } };
    const AnNativeHash contract = { { 0xd2, 0x93, 0xcd, 0xc5, 0x0b, 0x89, 0xf2, 0x2c, 0x49, 0xaa, 0xb2, 0xae, 0x20, 0xc7, 0xd9, 0x8b, 0xa1, 0x3a, 0x01, 0xc2, 0x59, 0x75, 0x5a, 0x24, 0xd7, 0x85, 0xad, 0xc8, 0x96, 0x77, 0x30, 0x86 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_clear_2752bd9898(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x27, 0x52, 0xbd, 0x98, 0x98, 0x57, 0xe9, 0x9d, 0x3f, 0x81, 0x81, 0x82, 0x89, 0x1e, 0x4c, 0xc0 } };
    const AnNativeHash contract = { { 0x67, 0xea, 0x1a, 0xa2, 0x40, 0x46, 0xef, 0x95, 0xcc, 0xbe, 0x72, 0x65, 0x03, 0x93, 0xa2, 0x77, 0x5c, 0x09, 0x5a, 0xbe, 0x9f, 0xc9, 0xd2, 0x79, 0xfe, 0xc9, 0x25, 0x34, 0x2b, 0x60, 0x66, 0xcd } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_executeforeachintersecting_system_void__system_uint64_ffxivclientstructs_ffxiv_common_component_bgcollision_raycastmaterialfilter__system_numerics_vector3__system_numerics_vector3__system_single__system_boolean_82da705de9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeAddress arg4, float arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    arguments[5] = andromeda_ffxiv_pack_f32(arg5);
    const AnNativeBindingId binding = { { 0x82, 0xda, 0x70, 0x5d, 0xe9, 0x74, 0x69, 0x2b, 0xe9, 0xd3, 0x93, 0xdb, 0x4e, 0x1e, 0xbf, 0x5f } };
    const AnNativeHash contract = { { 0xb2, 0x39, 0x66, 0xe0, 0x45, 0x67, 0xc7, 0x06, 0x74, 0x86, 0x6f, 0x50, 0xaa, 0xcf, 0x95, 0xb5, 0x1d, 0x75, 0xc5, 0xaa, 0xa5, 0x38, 0xeb, 0x4d, 0xbb, 0xec, 0x14, 0xd0, 0x0e, 0x75, 0x77, 0x96 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_findcontainingcolliders_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_colliderlist__system_numerics_vector3___system_boolean_84dd94b08e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x84, 0xdd, 0x94, 0xb0, 0x8e, 0x4c, 0x21, 0xb8, 0xe0, 0xe2, 0x14, 0x0c, 0xdf, 0xb2, 0x41, 0x50 } };
    const AnNativeHash contract = { { 0xc0, 0x64, 0x6d, 0x80, 0x7d, 0x7d, 0xb5, 0x6d, 0x01, 0x73, 0x28, 0x55, 0x5a, 0x89, 0x86, 0xf6, 0x33, 0x7d, 0x70, 0x67, 0xb8, 0x6a, 0x79, 0x16, 0xba, 0xc7, 0x17, 0x41, 0x47, 0x1b, 0xaf, 0x31 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_findcontainingcolliderschecklayer_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_colliderlist__system_uint64_system_numerics_vector3___system_boolean_f7b7225f44(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xf7, 0xb7, 0x22, 0x5f, 0x44, 0x41, 0x25, 0x83, 0x1a, 0xa7, 0x9e, 0xd4, 0xd1, 0x7d, 0xc7, 0x3a } };
    const AnNativeHash contract = { { 0x21, 0xc8, 0xe0, 0xb1, 0xbf, 0x44, 0xa0, 0xdf, 0xfd, 0xf4, 0x7c, 0x6c, 0x84, 0x43, 0x4f, 0xb6, 0x25, 0x24, 0xac, 0x2f, 0x1e, 0x01, 0x07, 0x29, 0xc0, 0x12, 0x42, 0xc3, 0x9e, 0xa7, 0x80, 0xad } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_hasloadingcolliders_system_boolean_a9dce6c5ab(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xa9, 0xdc, 0xe6, 0xc5, 0xab, 0xa3, 0x73, 0xde, 0xd7, 0xc1, 0xaa, 0x78, 0xfa, 0x92, 0x86, 0x9c } };
    const AnNativeHash contract = { { 0xbe, 0x61, 0x18, 0x4d, 0x6f, 0x7e, 0xbe, 0x0c, 0x7c, 0x3a, 0xc5, 0x8b, 0xb2, 0x41, 0x0d, 0x3c, 0xcb, 0x75, 0x08, 0x4d, 0xed, 0xf3, 0x8f, 0xec, 0x6b, 0x55, 0x0b, 0x65, 0xcb, 0xb0, 0x23, 0xa7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_raycast_ffxivclientstructs_ffxiv_common_component_bgcollision_raycasthit__system_uint64_ffxivclientstructs_ffxiv_common_component_bgcollision_raycastparams___system_boolean_cc5f7d43b0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0xcc, 0x5f, 0x7d, 0x43, 0xb0, 0x1d, 0x5f, 0x82, 0xdd, 0x00, 0x3d, 0x75, 0xf1, 0x59, 0x2d, 0x6b } };
    const AnNativeHash contract = { { 0x87, 0x39, 0xfe, 0x63, 0x88, 0xcb, 0xed, 0xa2, 0x7d, 0xd2, 0x28, 0x70, 0xfd, 0x45, 0x67, 0xbf, 0x8f, 0x20, 0xf0, 0x5d, 0x68, 0x73, 0x8d, 0xe1, 0x81, 0x9c, 0x3e, 0xac, 0x4e, 0xb2, 0xdc, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_removecollider_ffxivclientstructs_ffxiv_common_component_bgcollision_collider_acc51c13db(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xac, 0xc5, 0x1c, 0x13, 0xdb, 0x85, 0x15, 0x06, 0x74, 0xc3, 0xe3, 0x52, 0x70, 0xe1, 0xde, 0xd7 } };
    const AnNativeHash contract = { { 0x09, 0x08, 0x2c, 0x29, 0x49, 0x5a, 0xd2, 0x6f, 0xdd, 0x54, 0x56, 0xcb, 0xfb, 0xed, 0xd2, 0xf0, 0x08, 0x18, 0xd3, 0x13, 0xe3, 0xb2, 0x27, 0x4f, 0x08, 0x7e, 0x19, 0xda, 0x29, 0x7c, 0xd3, 0xca } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_setstreamingsphere_system_single_system_single_system_single_system_single_1c0e58eddd(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, float arg1, float arg2, float arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    arguments[2] = andromeda_ffxiv_pack_f32(arg2);
    arguments[3] = andromeda_ffxiv_pack_f32(arg3);
    const AnNativeBindingId binding = { { 0x1c, 0x0e, 0x58, 0xed, 0xdd, 0xbd, 0xdb, 0x72, 0xaf, 0x61, 0xc3, 0x95, 0x61, 0x6d, 0xd1, 0x20 } };
    const AnNativeHash contract = { { 0x15, 0x2c, 0x56, 0xcf, 0x7e, 0xa2, 0xf5, 0x7e, 0x93, 0x84, 0x40, 0xfb, 0x22, 0x8f, 0x51, 0xbe, 0x7c, 0x4f, 0xf2, 0xbe, 0xb7, 0x73, 0x33, 0xdb, 0x96, 0x34, 0xbc, 0x42, 0x7a, 0x24, 0x66, 0xd3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_bgcollision_scenewrapper_updatecolliders_6cc923504f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x6c, 0xc9, 0x23, 0x50, 0x4f, 0x38, 0x7c, 0x56, 0x6a, 0xf5, 0xed, 0x4a, 0xd7, 0x10, 0x97, 0x17 } };
    const AnNativeHash contract = { { 0x55, 0x97, 0x15, 0xa2, 0x25, 0x73, 0x82, 0x03, 0x4b, 0x26, 0xae, 0x4e, 0x64, 0x5d, 0x87, 0x80, 0x9f, 0x4a, 0xe1, 0xec, 0x09, 0xa6, 0xd5, 0xcf, 0xb5, 0x7d, 0x8c, 0x5d, 0x59, 0x22, 0x49, 0xfb } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_allocatorinterface_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_environment_allocatorinterface_6986368933(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x69, 0x86, 0x36, 0x89, 0x33, 0x64, 0xe6, 0xd8, 0x21, 0x0d, 0xdf, 0xed, 0x1d, 0xf5, 0x7e, 0x1a } };
    const AnNativeHash contract = { { 0x44, 0xf1, 0x3d, 0x3d, 0x22, 0x05, 0xd4, 0x26, 0x74, 0xba, 0x66, 0xc5, 0x68, 0x3f, 0xe9, 0x73, 0xef, 0x38, 0xc5, 0xb7, 0x46, 0x2a, 0x19, 0x33, 0xda, 0x10, 0xbe, 0x5a, 0x77, 0x6b, 0x09, 0x0c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_allocatorinterface_free__1___0_____0_2061579472(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x20, 0x61, 0x57, 0x94, 0x72, 0xd9, 0xf3, 0x7b, 0xc0, 0x2c, 0xbd, 0x6c, 0xa0, 0x44, 0xe3, 0x92 } };
    const AnNativeHash contract = { { 0xed, 0x53, 0x2d, 0xc7, 0x0f, 0x39, 0xa4, 0x1d, 0xa7, 0xee, 0xc7, 0xae, 0x50, 0x3e, 0x90, 0x4e, 0x36, 0x89, 0x27, 0x8d, 0xad, 0x0e, 0xcf, 0x28, 0x5e, 0xd4, 0x6f, 0xc7, 0x31, 0x0e, 0x56, 0x79 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_allocatorinterface_memalloc__1_system_uint64____0_f4686caec3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    const AnNativeBindingId binding = { { 0xf4, 0x68, 0x6c, 0xae, 0xc3, 0x3a, 0x2d, 0x15, 0xaa, 0x6f, 0xd7, 0x1b, 0xd8, 0x6e, 0xa3, 0x03 } };
    const AnNativeHash contract = { { 0x86, 0xf1, 0x1c, 0x08, 0x1b, 0xe1, 0xbb, 0xa9, 0x4f, 0xe0, 0xc9, 0x77, 0x26, 0xa1, 0x85, 0x1c, 0x71, 0x17, 0x3a, 0xa4, 0x13, 0xd5, 0xa5, 0xd2, 0xfd, 0x66, 0xf0, 0x9b, 0x0a, 0x28, 0x38, 0x94 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_debuginterface_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_environment_debuginterface_8889d61f54(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x88, 0x89, 0xd6, 0x1f, 0x54, 0x98, 0x73, 0x2e, 0xcb, 0xd8, 0xaa, 0xbc, 0xf0, 0x8c, 0x86, 0xee } };
    const AnNativeHash contract = { { 0x1a, 0x64, 0x80, 0x6a, 0xea, 0xb6, 0xf2, 0x24, 0x65, 0x03, 0xb2, 0x15, 0x2f, 0xf0, 0x28, 0xc7, 0xbc, 0xf9, 0xa5, 0x8e, 0xb4, 0xa4, 0x10, 0x6f, 0x0c, 0xa1, 0xe0, 0x81, 0x78, 0x33, 0xda, 0x62 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_9dcb27656a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x9d, 0xcb, 0x27, 0x65, 0x6a, 0xd5, 0x5e, 0xdc, 0x20, 0x3b, 0x82, 0x9f, 0x97, 0x80, 0xb0, 0xd3 } };
    const AnNativeHash contract = { { 0x33, 0x6f, 0xfc, 0x12, 0x14, 0xff, 0x96, 0xce, 0xe7, 0x54, 0xa5, 0x5b, 0x40, 0x7c, 0xab, 0x17, 0x2b, 0x7e, 0x7c, 0x7f, 0x66, 0x92, 0x95, 0xf4, 0xa4, 0xf6, 0x4a, 0x2d, 0x35, 0x3a, 0x8d, 0x57 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_49acafb5ff(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x49, 0xac, 0xaf, 0xb5, 0xff, 0x0b, 0xfa, 0x77, 0x14, 0x04, 0x76, 0xc0, 0x2d, 0x1e, 0x81, 0x55 } };
    const AnNativeHash contract = { { 0x35, 0x56, 0x29, 0xea, 0x0f, 0x0a, 0x26, 0x03, 0x65, 0xa9, 0x4b, 0x80, 0x7e, 0x95, 0xec, 0x99, 0x0f, 0x43, 0xd9, 0x85, 0x96, 0x15, 0xb3, 0xc8, 0x1e, 0xe5, 0x73, 0xf4, 0xa5, 0xf8, 0x9a, 0x79 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_getdata_system_byte_cf83084307(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xcf, 0x83, 0x08, 0x43, 0x07, 0x6e, 0x42, 0xcb, 0xc4, 0xae, 0x9a, 0x68, 0x99, 0x60, 0x45, 0xaf } };
    const AnNativeHash contract = { { 0xb2, 0xa9, 0xbc, 0x09, 0xf4, 0xc4, 0xb8, 0xf9, 0xc0, 0x36, 0x91, 0x03, 0x85, 0x01, 0x77, 0x0f, 0x3d, 0x04, 0x30, 0xeb, 0x60, 0x45, 0x95, 0x36, 0xf9, 0xd1, 0xd9, 0x8a, 0x20, 0xf0, 0xd2, 0xc0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_getsize_system_uint32_868fa73824(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x86, 0x8f, 0xa7, 0x38, 0x24, 0x87, 0x28, 0x41, 0x21, 0x31, 0x93, 0x4a, 0x04, 0xaa, 0x30, 0x7e } };
    const AnNativeHash contract = { { 0x6f, 0x70, 0x2a, 0x64, 0xe7, 0xd7, 0xb1, 0x25, 0x93, 0x28, 0xff, 0xa0, 0xae, 0x86, 0x8a, 0xeb, 0x53, 0x08, 0x34, 0xf5, 0xe0, 0x04, 0xff, 0xc6, 0xd5, 0x57, 0x87, 0xc5, 0xb7, 0xc8, 0x78, 0xc2 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_isloadfail_system_boolean_12f5d3f6a3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x12, 0xf5, 0xd3, 0xf6, 0xa3, 0x5f, 0x55, 0x1f, 0x0a, 0xb5, 0xc3, 0x11, 0x90, 0xbc, 0xc0, 0x8b } };
    const AnNativeHash contract = { { 0xab, 0x75, 0xb6, 0x07, 0x43, 0x7c, 0x55, 0xf5, 0x1d, 0x24, 0x79, 0x17, 0xc6, 0x93, 0x55, 0xc0, 0x10, 0x4c, 0x4a, 0x17, 0x8b, 0x9d, 0x2d, 0x5a, 0xfd, 0xf1, 0xe1, 0xaa, 0x97, 0x50, 0x2a, 0xbe } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_environment_resourceinterface_resourcehandleinterface_isloadsucceed_system_boolean_f16b96e5b4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf1, 0x6b, 0x96, 0xe5, 0xb4, 0xfa, 0xb4, 0x34, 0xed, 0xe6, 0x93, 0x57, 0x24, 0x34, 0xe2, 0xa8 } };
    const AnNativeHash contract = { { 0x24, 0xd2, 0x8c, 0x22, 0xc8, 0xdd, 0x92, 0x98, 0x11, 0xb5, 0x83, 0x85, 0xb2, 0x08, 0xda, 0xc6, 0xd7, 0xea, 0xc5, 0x77, 0x87, 0x47, 0xae, 0xce, 0xea, 0xaf, 0xc8, 0x04, 0x34, 0xc3, 0x41, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelresourcelistener_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_excel_excelresourcelistener_137a517170(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x13, 0x7a, 0x51, 0x71, 0x70, 0xec, 0xc1, 0x5f, 0x5a, 0xad, 0xa9, 0xcd, 0x99, 0x2b, 0xab, 0xf9 } };
    const AnNativeHash contract = { { 0xbf, 0xc3, 0xc5, 0x68, 0x0d, 0x0e, 0x35, 0xcc, 0xc2, 0x43, 0x38, 0x4b, 0x77, 0xc5, 0x7e, 0x8a, 0xb6, 0x62, 0x4f, 0xb3, 0x49, 0xf9, 0xb9, 0xab, 0xb3, 0x56, 0x90, 0x13, 0x5e, 0x20, 0x08, 0xdf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelresourcelistener_onresourceload_system_intptr_29ef8b8429(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x29, 0xef, 0x8b, 0x84, 0x29, 0xc8, 0xc3, 0x5f, 0xba, 0x5d, 0x5e, 0xd9, 0x3f, 0x74, 0x0b, 0xce } };
    const AnNativeHash contract = { { 0x2b, 0xd0, 0x5c, 0x97, 0xdf, 0xd1, 0x81, 0x27, 0x4b, 0x8f, 0xe2, 0x91, 0x9d, 0x2e, 0xd3, 0xb5, 0xff, 0xe2, 0x0d, 0xc6, 0x3f, 0x19, 0x93, 0xe3, 0x84, 0xc0, 0xda, 0xe0, 0x60, 0x18, 0x50, 0xff } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_addwaiter_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter___system_boolean_c06a808c64(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xc0, 0x6a, 0x80, 0x8c, 0x64, 0xc8, 0xbf, 0x96, 0x34, 0x62, 0x22, 0xfc, 0x63, 0xa5, 0xf6, 0x51 } };
    const AnNativeHash contract = { { 0xa7, 0xf2, 0xc7, 0xa7, 0xcd, 0x78, 0xf8, 0x53, 0xb6, 0x39, 0x52, 0x7e, 0xd0, 0x0e, 0xeb, 0xd0, 0x1e, 0x6d, 0x51, 0x00, 0xa3, 0xb0, 0xb5, 0x99, 0x21, 0x56, 0x1e, 0x84, 0x89, 0x5a, 0xe0, 0x2e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_getallocatedrowcount_system_uint32_e34373e3df(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xe3, 0x43, 0x73, 0xe3, 0xdf, 0x49, 0x23, 0x72, 0xc9, 0xa5, 0xa6, 0x33, 0x19, 0x2f, 0xe5, 0x14 } };
    const AnNativeHash contract = { { 0xd0, 0xd7, 0xbb, 0xfc, 0x8f, 0xe0, 0x14, 0xe0, 0xc0, 0xbd, 0xe4, 0xe8, 0x8e, 0xf4, 0x0e, 0x01, 0xb1, 0x33, 0x57, 0xa4, 0x4d, 0x3d, 0x24, 0x0d, 0xe5, 0x9c, 0xd3, 0xa5, 0x93, 0x9c, 0xd8, 0xb6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_getrowbydescriptor_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor__system_uint32___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_8d70b6c679(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x8d, 0x70, 0xb6, 0xc6, 0x79, 0x11, 0xd2, 0x9b, 0xcd, 0x49, 0x77, 0x1c, 0xba, 0x49, 0xf9, 0x5f } };
    const AnNativeHash contract = { { 0xac, 0xcc, 0x4f, 0x0d, 0x4a, 0x84, 0xa5, 0xf8, 0x2a, 0xf8, 0x7b, 0x26, 0x9a, 0x50, 0x40, 0x8d, 0x28, 0x8f, 0xfc, 0x5d, 0x2f, 0xbb, 0x2a, 0x20, 0x3c, 0x1a, 0x21, 0x0d, 0x1d, 0x5a, 0xb4, 0x98 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_getrowbyid_system_uint32_system_uint32___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_52a0373ad6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x52, 0xa0, 0x37, 0x3a, 0xd6, 0x61, 0x25, 0x15, 0x2d, 0x49, 0xda, 0x30, 0xf8, 0x9d, 0xc7, 0x40 } };
    const AnNativeHash contract = { { 0x34, 0x90, 0x54, 0x06, 0xa3, 0xf3, 0x2c, 0x41, 0xec, 0xbd, 0xec, 0x39, 0x22, 0xeb, 0x26, 0x85, 0x4a, 0x3e, 0xe2, 0xf3, 0x98, 0xac, 0x01, 0xf1, 0xc8, 0x80, 0x3e, 0x7d, 0x89, 0x21, 0xda, 0x78 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_getrowbyindex_system_uint32_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_02545cace1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x02, 0x54, 0x5c, 0xac, 0xe1, 0xf5, 0x4b, 0x0b, 0x4f, 0x94, 0x85, 0xf4, 0xa4, 0x8c, 0x01, 0x82 } };
    const AnNativeHash contract = { { 0xd2, 0x6e, 0xa2, 0x51, 0x5b, 0x5f, 0x08, 0x1e, 0x88, 0x6d, 0x29, 0xfa, 0x4d, 0x57, 0x89, 0x0d, 0xcd, 0x82, 0x48, 0x70, 0x50, 0x5f, 0x87, 0x2a, 0xdd, 0x7f, 0x96, 0x3f, 0x29, 0x6f, 0xac, 0xd8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_getsubrowbydescriptor_ffxivclientstructs_ffxiv_component_excel_excelrowdescriptor__system_uint32___ffxivclientstructs_ffxiv_component_excel_iexcelrowwrapper_284be1415f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x28, 0x4b, 0xe1, 0x41, 0x5f, 0x75, 0x38, 0xe8, 0x90, 0x5d, 0x2e, 0xbe, 0x0f, 0x47, 0x8d, 0xe3 } };
    const AnNativeHash contract = { { 0x8a, 0x9f, 0xee, 0x40, 0xe1, 0x78, 0x67, 0x40, 0xc3, 0xaa, 0x2c, 0x23, 0x85, 0xaa, 0x4e, 0x97, 0x03, 0x5b, 0xa0, 0xf0, 0xea, 0x4e, 0xd3, 0x63, 0xee, 0xac, 0x4e, 0x70, 0x16, 0x3c, 0x30, 0x8d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheet_removewaiter_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_cd5347871e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xcd, 0x53, 0x47, 0x87, 0x1e, 0x3e, 0xdb, 0x60, 0x7a, 0x6c, 0x47, 0x54, 0x59, 0xee, 0x87, 0x22 } };
    const AnNativeHash contract = { { 0x7c, 0xa6, 0x07, 0x46, 0x79, 0x45, 0xee, 0x60, 0xf8, 0x18, 0x48, 0xbd, 0xa3, 0x9c, 0x52, 0x8e, 0x57, 0xc5, 0xf4, 0xd3, 0xf7, 0x65, 0x2a, 0xb5, 0xf8, 0x05, 0xb3, 0xe0, 0x55, 0x38, 0xd2, 0xf1 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_dtor_system_byte__ffxivclientstructs_ffxiv_common_component_excel_excelsheetwaiter_6acde312f1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x6a, 0xcd, 0xe3, 0x12, 0xf1, 0x05, 0x75, 0xc6, 0xc1, 0x07, 0x86, 0xf0, 0xb6, 0xe8, 0x82, 0xbe } };
    const AnNativeHash contract = { { 0xda, 0xa0, 0x4a, 0x5f, 0x9e, 0x43, 0x9a, 0x97, 0x88, 0x86, 0x2b, 0xf0, 0x65, 0x17, 0x9d, 0xd5, 0x01, 0xa3, 0x82, 0x5d, 0x41, 0x75, 0x4b, 0xd8, 0x62, 0xc2, 0xa3, 0x35, 0xf6, 0xf2, 0x77, 0x3b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

