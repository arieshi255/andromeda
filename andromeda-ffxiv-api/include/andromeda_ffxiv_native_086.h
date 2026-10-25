#ifndef ANDROMEDA_FFXIV_NATIVE_086_H
#define ANDROMEDA_FFXIV_NATIVE_086_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_ctor1_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol___ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_b3bd18521b(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xb3, 0xbd, 0x18, 0x52, 0x1b, 0x9b, 0x1b, 0xcc, 0x28, 0x22, 0xa2, 0xe9, 0x7e, 0xca, 0xbb, 0xe5 } };
    const AnNativeHash contract = { { 0x9e, 0x27, 0xdc, 0x48, 0x2a, 0x3d, 0x4b, 0x5a, 0x31, 0x52, 0x04, 0x8a, 0xb9, 0xc2, 0x60, 0xdd, 0x07, 0xd3, 0xdc, 0xea, 0x4e, 0x27, 0xb3, 0x65, 0x7b, 0xca, 0x50, 0xf7, 0xe6, 0x8c, 0x61, 0x53 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_dtor_system_byte__ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_3c6ea70ac8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x3c, 0x6e, 0xa7, 0x0a, 0xc8, 0x9c, 0xe4, 0x4b, 0x97, 0x7f, 0x12, 0xe7, 0x41, 0xe0, 0x91, 0xde } };
    const AnNativeHash contract = { { 0x99, 0x5a, 0xd2, 0x0b, 0xfb, 0x32, 0xfe, 0xd0, 0x27, 0x54, 0x81, 0x76, 0x33, 0xbd, 0x03, 0x03, 0x2e, 0x6c, 0xf2, 0x76, 0xb0, 0xb9, 0xf4, 0xd8, 0xe5, 0xa4, 0xed, 0x7a, 0x20, 0xc6, 0x16, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_easedincallback_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol__system_single_b84ff3167f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0xb8, 0x4f, 0xf3, 0x16, 0x7f, 0xe1, 0x8b, 0x62, 0xbc, 0x38, 0xfb, 0xc5, 0xdd, 0xad, 0xd7, 0x0a } };
    const AnNativeHash contract = { { 0x7d, 0x77, 0xe6, 0xbf, 0x08, 0xe2, 0x16, 0xfc, 0x21, 0x03, 0x5c, 0xfc, 0x83, 0x55, 0xc6, 0x1a, 0xba, 0x0e, 0xb7, 0x0f, 0x24, 0x64, 0xb0, 0xec, 0x66, 0x30, 0xbd, 0x88, 0xca, 0x44, 0x51, 0x38 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_easedoutcallback_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol__system_single_b766d34543(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    const AnNativeBindingId binding = { { 0xb7, 0x66, 0xd3, 0x45, 0x43, 0xb5, 0x36, 0xd4, 0x76, 0xda, 0x2c, 0x44, 0x6b, 0x91, 0xac, 0x03 } };
    const AnNativeHash contract = { { 0xc7, 0x57, 0x8e, 0x9c, 0x71, 0x9d, 0xbf, 0x20, 0x80, 0xbf, 0x9f, 0xb9, 0xa0, 0x08, 0x0f, 0xd2, 0xdc, 0x6c, 0x31, 0x03, 0xbc, 0x3f, 0x38, 0x47, 0x6f, 0xab, 0x39, 0x93, 0x6f, 0x36, 0xd5, 0x7a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_loopoverflowcallback_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol__system_single_system_uint32_512f1b77d4(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x51, 0x2f, 0x1b, 0x77, 0xd4, 0x53, 0x8f, 0x94, 0x0d, 0x59, 0xd1, 0x76, 0xe1, 0x3c, 0xe0, 0x25 } };
    const AnNativeHash contract = { { 0x83, 0xa6, 0x08, 0x7c, 0xe2, 0xbd, 0xa4, 0x4e, 0xe8, 0x37, 0x97, 0xee, 0x55, 0x86, 0x34, 0x78, 0x3f, 0x06, 0xc0, 0x77, 0xe2, 0x43, 0xa7, 0xd4, 0x18, 0x22, 0x1a, 0xdc, 0x59, 0x33, 0xe9, 0x24 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol_hkadefaultanimationcontrollistener_loopunderflowcallback_ffxivclientstructs_havok_animation_playback_control_default_hkadefaultanimationcontrol__system_single_system_uint32_2b0cf05e17(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, float arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_f32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x2b, 0x0c, 0xf0, 0x5e, 0x17, 0x0b, 0xff, 0xb7, 0xc3, 0xb1, 0xa0, 0x06, 0xfd, 0xd7, 0x61, 0x46 } };
    const AnNativeHash contract = { { 0x19, 0xca, 0x36, 0x9c, 0xa8, 0xc5, 0x61, 0x87, 0x52, 0x48, 0x51, 0xa5, 0xb3, 0xbe, 0xba, 0x99, 0xa1, 0x76, 0x5d, 0xa4, 0x3b, 0x15, 0xc7, 0xce, 0x65, 0x3b, 0x65, 0x38, 0xc2, 0xfd, 0x73, 0x23 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_ctor1_ffxivclientstructs_havok_animation_animation_hkaanimationbinding___ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_d04adffd79(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xd0, 0x4a, 0xdf, 0xfd, 0x79, 0xa9, 0x5c, 0x7f, 0xb5, 0xad, 0xcc, 0x50, 0xc3, 0xd8, 0x70, 0x0a } };
    const AnNativeHash contract = { { 0x9a, 0xf9, 0xe7, 0x1b, 0x56, 0xa8, 0x3e, 0x97, 0xe1, 0xae, 0x12, 0xbf, 0xb3, 0xbc, 0xdd, 0x33, 0x2f, 0xb4, 0x79, 0x84, 0x51, 0xc2, 0xba, 0x76, 0x68, 0x6e, 0xca, 0xe8, 0x98, 0x03, 0xb5, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_removeanimationcontrollistener_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener_e283ae9360(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xe2, 0x83, 0xae, 0x93, 0x60, 0xe7, 0x17, 0x27, 0xd5, 0x3b, 0x95, 0x92, 0x4a, 0x34, 0xb4, 0x11 } };
    const AnNativeHash contract = { { 0x0e, 0xb0, 0x31, 0x1d, 0x80, 0x85, 0xb7, 0xe7, 0xa8, 0xb8, 0x16, 0x9c, 0x60, 0x5b, 0x28, 0x8a, 0x71, 0xcc, 0xd6, 0x28, 0x52, 0x12, 0xf1, 0x47, 0x4c, 0x82, 0x90, 0x44, 0x75, 0x05, 0x72, 0xd0 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener_controldeletedcallback_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_ceca6fb9ee(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xce, 0xca, 0x6f, 0xb9, 0xee, 0x88, 0x60, 0x33, 0xfc, 0xfe, 0x91, 0xa5, 0xfe, 0x7c, 0xaf, 0x9b } };
    const AnNativeHash contract = { { 0x64, 0xf6, 0x12, 0xc6, 0xd3, 0xfe, 0x40, 0xb3, 0x3e, 0x6d, 0x3f, 0x0d, 0x49, 0xc2, 0xaa, 0x56, 0x51, 0x34, 0xc8, 0xe5, 0xe8, 0xc2, 0x5a, 0x7b, 0xe3, 0x3e, 0x35, 0x48, 0x62, 0xbe, 0xfb, 0x5e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener_dtor_system_byte__ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrollistener_8cf8460903(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0x8c, 0xf8, 0x46, 0x09, 0x03, 0x43, 0x8b, 0xee, 0x21, 0x37, 0xcb, 0xc1, 0x33, 0x48, 0x75, 0xf2 } };
    const AnNativeHash contract = { { 0x0f, 0x61, 0x03, 0xe5, 0x2e, 0x20, 0xc6, 0x97, 0x41, 0x89, 0x17, 0x40, 0x89, 0x81, 0xdb, 0xa2, 0x13, 0xaa, 0x8d, 0x9a, 0x77, 0xa4, 0x13, 0x17, 0x00, 0x5f, 0xb8, 0xc5, 0x18, 0xf1, 0xc1, 0xb9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_ctor1_ffxivclientstructs_havok_animation_rig_hkaskeleton___ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_89f40c81f5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x89, 0xf4, 0x0c, 0x81, 0xf5, 0x64, 0xc3, 0xa0, 0x8e, 0x7c, 0x78, 0x07, 0x08, 0xee, 0xdf, 0x04 } };
    const AnNativeHash contract = { { 0x8c, 0xa7, 0xb3, 0x1f, 0x4d, 0x17, 0xb0, 0x9e, 0x88, 0x47, 0x70, 0x3a, 0x21, 0x31, 0x8d, 0xfb, 0xed, 0x27, 0x7c, 0xba, 0xea, 0x63, 0x30, 0x6c, 0xbd, 0xe5, 0x34, 0xce, 0xdd, 0x81, 0xe7, 0xe3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_dtor_580172d040(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x58, 0x01, 0x72, 0xd0, 0x40, 0x0d, 0xa3, 0xe7, 0x01, 0x7e, 0x06, 0x4e, 0xde, 0x23, 0x81, 0x04 } };
    const AnNativeHash contract = { { 0xd8, 0xe0, 0xb0, 0x55, 0x83, 0x11, 0x41, 0xac, 0xeb, 0x25, 0xd2, 0xa4, 0x90, 0x3c, 0x36, 0x2c, 0x17, 0x06, 0xac, 0xfc, 0x4a, 0x5d, 0x39, 0x84, 0x5a, 0xe5, 0x6e, 0x4f, 0x03, 0x2f, 0xa2, 0xae } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_addanimationcontrol_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_c240befbdc(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xc2, 0x40, 0xbe, 0xfb, 0xdc, 0x70, 0x58, 0xe6, 0x10, 0x14, 0xe8, 0x5a, 0x23, 0x05, 0x3b, 0x49 } };
    const AnNativeHash contract = { { 0x9f, 0x27, 0x6d, 0x08, 0x97, 0x60, 0x31, 0x9d, 0x5b, 0x98, 0x61, 0x4f, 0x78, 0x8f, 0xa2, 0x18, 0x4e, 0x52, 0xa7, 0x7b, 0x1b, 0xb1, 0x4e, 0x65, 0x4d, 0xf5, 0x3e, 0x20, 0xbc, 0xef, 0x6b, 0x91 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_getdeltareferenceframe_system_single_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_b2ac694439(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0xb2, 0xac, 0x69, 0x44, 0x39, 0x24, 0x6e, 0x59, 0xdf, 0x57, 0x46, 0x5c, 0x1d, 0xd2, 0x61, 0x81 } };
    const AnNativeHash contract = { { 0xa5, 0x01, 0xf7, 0xe3, 0x36, 0xe7, 0xa2, 0x16, 0x9c, 0x63, 0x95, 0x88, 0x99, 0x4b, 0xd7, 0x20, 0xcf, 0x44, 0xf6, 0xf2, 0xe8, 0xe4, 0x93, 0x6e, 0x8f, 0x26, 0x1f, 0xca, 0x1d, 0x8c, 0x6a, 0xe5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_removeanimationcontrol_ffxivclientstructs_havok_animation_playback_control_hkaanimationcontrol_307e8605b6(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x30, 0x7e, 0x86, 0x05, 0xb6, 0xc2, 0xd4, 0x45, 0x1e, 0x2c, 0x6d, 0xbb, 0x4a, 0x86, 0xe3, 0x38 } };
    const AnNativeHash contract = { { 0x64, 0x80, 0xac, 0xb4, 0x51, 0xdd, 0x1b, 0x26, 0xc8, 0x4e, 0x7c, 0xf6, 0x14, 0xbe, 0xf1, 0xad, 0xea, 0x6f, 0x48, 0x37, 0x22, 0xd9, 0x4a, 0x13, 0x8c, 0xa9, 0xf5, 0x7f, 0xb8, 0xbf, 0x12, 0x6e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombineanimations_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_single_294e4698ba(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x29, 0x4e, 0x46, 0x98, 0xba, 0xa0, 0x8c, 0x16, 0x54, 0x1e, 0x96, 0x5d, 0xe6, 0xdf, 0x4f, 0x7d } };
    const AnNativeHash contract = { { 0x31, 0xc9, 0x8c, 0x76, 0x9c, 0xff, 0xad, 0x70, 0x08, 0x5d, 0x1e, 0x48, 0x05, 0x40, 0x6d, 0x2b, 0xc9, 0x09, 0xe7, 0xd6, 0xc3, 0x8e, 0xe9, 0x43, 0xd9, 0xc9, 0x09, 0x51, 0xd3, 0xbb, 0xf4, 0x84 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombineindividual_system_uint32_system_int16__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_uint32_system_int16__system_single_ee44aee153(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint32_t arg0, AnNativeAddress arg1, AnNativeAddress arg2, uint32_t arg3, AnNativeAddress arg4, AnNativeAddress arg5, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[6];
    arguments[0] = andromeda_ffxiv_pack_u32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    arguments[4] = andromeda_ffxiv_pack_address(arg4);
    arguments[5] = andromeda_ffxiv_pack_address(arg5);
    const AnNativeBindingId binding = { { 0xee, 0x44, 0xae, 0xe1, 0x53, 0xee, 0xce, 0x65, 0xc7, 0x70, 0xac, 0x19, 0x34, 0x59, 0x72, 0x22 } };
    const AnNativeHash contract = { { 0x2d, 0xc1, 0x2b, 0x4d, 0xe9, 0x02, 0x96, 0x9a, 0x2f, 0xc2, 0x1b, 0xc2, 0x5e, 0xc6, 0xd4, 0x7d, 0x5a, 0x37, 0xed, 0x10, 0x94, 0x91, 0x18, 0xd5, 0x4b, 0xde, 0x88, 0xa6, 0x88, 0x4b, 0xbf, 0x5b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 6, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombineindividualbones_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_int16__system_uint32_7c2dbce869(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x7c, 0x2d, 0xbc, 0xe8, 0x69, 0x4c, 0xb9, 0xfb, 0xbb, 0xe6, 0x11, 0xaf, 0x51, 0x29, 0xb5, 0x02 } };
    const AnNativeHash contract = { { 0x28, 0xd1, 0x89, 0xab, 0x7b, 0xb3, 0x87, 0x8f, 0x99, 0xa7, 0xd9, 0x47, 0xfc, 0xd3, 0xa6, 0x37, 0x6c, 0x72, 0xe9, 0xe7, 0x06, 0x31, 0xd2, 0xaf, 0x67, 0xd5, 0x4e, 0x90, 0xed, 0x59, 0x3b, 0x76 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombineindividualslots_system_single__system_int16__system_uint32_419d827b60(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x41, 0x9d, 0x82, 0x7b, 0x60, 0x73, 0x46, 0xc9, 0xd4, 0x88, 0x71, 0xfe, 0xc4, 0x49, 0x42, 0x2c } };
    const AnNativeHash contract = { { 0xd9, 0xde, 0xeb, 0xc0, 0x8e, 0x32, 0xeb, 0x55, 0x6f, 0x58, 0x9d, 0x91, 0x48, 0xf1, 0x75, 0x90, 0xbf, 0x4c, 0xaf, 0x75, 0x1f, 0x79, 0xc8, 0xc3, 0x74, 0xc5, 0xc5, 0x6a, 0x24, 0xa8, 0x84, 0x65 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombineinternal_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_uint32_system_single__system_uint32_system_boolean_9b6107c544(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, uint32_t arg3, uint8_t arg4, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[5];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    arguments[4] = andromeda_ffxiv_pack_u8(arg4);
    const AnNativeBindingId binding = { { 0x9b, 0x61, 0x07, 0xc5, 0x44, 0x6d, 0x49, 0x40, 0x61, 0x4b, 0xd4, 0xd9, 0xf3, 0x35, 0x69, 0xf6 } };
    const AnNativeHash contract = { { 0x25, 0x38, 0x7d, 0x4d, 0xa2, 0xdb, 0xbf, 0x24, 0x8b, 0xb9, 0xad, 0xa4, 0xd9, 0x57, 0xa2, 0x19, 0x17, 0x85, 0x67, 0x86, 0xec, 0xe6, 0x2d, 0xf1, 0xbc, 0x77, 0x96, 0xf6, 0x4d, 0xc5, 0x3d, 0x0a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 5, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombinepartialanimations_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_uint32_system_single__system_uint32_92fdfcde4e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, AnNativeAddress arg2, uint32_t arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_u32(arg3);
    const AnNativeBindingId binding = { { 0x92, 0xfd, 0xfc, 0xde, 0x4e, 0x9f, 0xa8, 0xdc, 0x6c, 0x9a, 0x64, 0x4e, 0xfd, 0xdb, 0x42, 0x4f } };
    const AnNativeHash contract = { { 0x17, 0xfc, 0xea, 0x24, 0x30, 0x5f, 0xc6, 0xcb, 0x83, 0x3f, 0x62, 0xaf, 0x8f, 0x5e, 0xfa, 0xee, 0xb5, 0x95, 0x21, 0x6d, 0xcc, 0x98, 0x29, 0xf2, 0xdb, 0xb7, 0x1d, 0x43, 0xcc, 0x8c, 0x89, 0x21 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombinesinglebone_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf__system_int16_6cb54acdc3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    const AnNativeBindingId binding = { { 0x6c, 0xb5, 0x4a, 0xcd, 0xc3, 0x2c, 0x21, 0xde, 0xa8, 0xf5, 0xbf, 0x34, 0xd0, 0x85, 0xa4, 0x39 } };
    const AnNativeHash contract = { { 0x09, 0xfe, 0xaf, 0x25, 0x23, 0xf5, 0xe3, 0x4b, 0xbd, 0x93, 0xdd, 0xcb, 0x7a, 0xb6, 0xc9, 0xd1, 0xa2, 0x0e, 0x16, 0x47, 0x44, 0x3d, 0x9c, 0x15, 0xe0, 0x9a, 0x48, 0xb5, 0x55, 0x56, 0xd3, 0x4a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_sampleandcombinesingleslot_system_single__system_int16_7768e1b150(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int16_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i16(arg1);
    const AnNativeBindingId binding = { { 0x77, 0x68, 0xe1, 0xb1, 0x50, 0x8e, 0xe2, 0xa3, 0x58, 0x20, 0x34, 0xd0, 0x1c, 0xad, 0x1e, 0x0e } };
    const AnNativeHash contract = { { 0xf9, 0x7b, 0xd4, 0x8b, 0x8b, 0x80, 0x47, 0x34, 0x61, 0x17, 0x14, 0x3b, 0xfc, 0x03, 0xff, 0x38, 0x63, 0xb2, 0x46, 0x57, 0x24, 0xd6, 0xd4, 0xb0, 0x76, 0x7c, 0xee, 0xc4, 0x49, 0x14, 0xa4, 0x10 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_playback_hkaanimatedskeleton_stepdeltatime_system_single_87bb0fa093(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, float arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_f32(arg0);
    const AnNativeBindingId binding = { { 0x87, 0xbb, 0x0f, 0xa0, 0x93, 0x9e, 0xf1, 0x49, 0x45, 0x8c, 0xd1, 0xef, 0x49, 0x6e, 0x1d, 0x2d } };
    const AnNativeHash contract = { { 0x1a, 0x3d, 0xfa, 0x31, 0x66, 0x74, 0xbc, 0xbd, 0xc2, 0x2e, 0x59, 0xb9, 0x98, 0xf3, 0xa4, 0x3a, 0x50, 0xcf, 0x92, 0x25, 0x3c, 0x7e, 0xf0, 0x73, 0xe0, 0x91, 0xb1, 0x6e, 0x0d, 0x00, 0x05, 0xe9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_accessbonelocalspace_system_int32__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_b13c3fd10f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xb1, 0x3c, 0x3f, 0xd1, 0x0f, 0x64, 0x2f, 0xff, 0xc5, 0x36, 0xdd, 0x82, 0x9b, 0x72, 0x13, 0x43 } };
    const AnNativeHash contract = { { 0x20, 0x4f, 0xcc, 0x48, 0xff, 0xdd, 0x4c, 0x70, 0x38, 0x55, 0xd0, 0x31, 0xc3, 0x35, 0x14, 0x89, 0xe8, 0x47, 0xf9, 0x33, 0x15, 0x85, 0xd4, 0x9a, 0xa2, 0xf1, 0xf4, 0xc4, 0x9c, 0xa4, 0x83, 0xc4 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_accesssyncedposelocalspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_824feb5e15(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x82, 0x4f, 0xeb, 0x5e, 0x15, 0xb7, 0x65, 0x84, 0x51, 0xbf, 0x52, 0xff, 0x31, 0xca, 0x7e, 0xe1 } };
    const AnNativeHash contract = { { 0x08, 0x8e, 0x55, 0x55, 0xe1, 0x17, 0x03, 0x70, 0xaf, 0x42, 0xc2, 0x82, 0x1e, 0xbe, 0xd8, 0x47, 0x05, 0x8d, 0x12, 0xf5, 0x7e, 0x0c, 0x43, 0x5b, 0x68, 0xc1, 0x9c, 0x44, 0x02, 0x48, 0x2b, 0xd3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_accesssyncedposemodelspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_bb990af4bf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xbb, 0x99, 0x0a, 0xf4, 0xbf, 0xb2, 0x0d, 0xda, 0x38, 0xcf, 0x7d, 0xf0, 0xfc, 0x69, 0xa6, 0x40 } };
    const AnNativeHash contract = { { 0x01, 0xeb, 0xa1, 0x32, 0x25, 0xd2, 0xea, 0x71, 0x53, 0x3c, 0x54, 0xb2, 0x33, 0x5b, 0xd1, 0x3b, 0x06, 0x4c, 0x3c, 0x93, 0xda, 0x76, 0x07, 0x46, 0xcb, 0xc6, 0xcc, 0x8b, 0x04, 0x82, 0x0b, 0x52 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_accessunsyncedposelocalspace_ffxivclientstructs_havok_common_base_container_array_hkarray_ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_fd3da27759(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xfd, 0x3d, 0xa2, 0x77, 0x59, 0xe4, 0xf6, 0xaf, 0xd9, 0xcc, 0x33, 0x42, 0xfd, 0xfa, 0x20, 0x89 } };
    const AnNativeHash contract = { { 0xe9, 0x75, 0x0c, 0x50, 0x18, 0x97, 0x31, 0x48, 0x9e, 0x0d, 0xa4, 0xcb, 0x6c, 0xfa, 0x4e, 0x12, 0x49, 0x20, 0x5b, 0xc1, 0xd6, 0x5b, 0xa3, 0xb9, 0xff, 0x06, 0xab, 0x1a, 0xf7, 0x16, 0x75, 0x01 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_calculatebonemodelspace_system_int32__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf_dcffd844cf(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    const AnNativeBindingId binding = { { 0xdc, 0xff, 0xd8, 0x44, 0xcf, 0xde, 0x59, 0x4d, 0x2e, 0xb7, 0xb3, 0xf9, 0x78, 0x6f, 0x01, 0x74 } };
    const AnNativeHash contract = { { 0x95, 0xe6, 0x77, 0xfb, 0x97, 0x46, 0x0a, 0xfa, 0x17, 0xbf, 0x1a, 0x6e, 0xfd, 0xed, 0x6b, 0xc7, 0xcf, 0xc0, 0xf4, 0xb2, 0xd8, 0x3c, 0x6a, 0xfe, 0x4f, 0x75, 0x2b, 0x50, 0xb9, 0xab, 0x31, 0x68 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_checkposetransformsvalidity_system_byte_f39914ec58(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf3, 0x99, 0x14, 0xec, 0x58, 0x91, 0xae, 0x51, 0x63, 0x04, 0x7d, 0x99, 0x8f, 0x3c, 0xb0, 0x99 } };
    const AnNativeHash contract = { { 0xf7, 0xb5, 0x71, 0x7b, 0xa7, 0xcd, 0x16, 0x27, 0x30, 0x98, 0x7f, 0xa2, 0x51, 0xe6, 0x47, 0xe3, 0x03, 0x90, 0x50, 0x21, 0x3f, 0x6e, 0x10, 0x0d, 0xae, 0xbb, 0xce, 0xa6, 0xc8, 0x6d, 0x4e, 0x23 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_checkposevalidity_system_byte_df2b6060f0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xdf, 0x2b, 0x60, 0x60, 0xf0, 0x1b, 0x96, 0x9e, 0x3f, 0x53, 0xa5, 0x87, 0x53, 0xf5, 0xfe, 0x81 } };
    const AnNativeHash contract = { { 0x2a, 0x19, 0x77, 0x6f, 0xe9, 0xe4, 0x36, 0xea, 0x16, 0x13, 0xf3, 0x8a, 0xa4, 0x47, 0xba, 0x0a, 0x3a, 0x1b, 0x0b, 0xe1, 0x12, 0x01, 0xb3, 0x3c, 0x28, 0x46, 0x28, 0xf8, 0x38, 0xfa, 0x0a, 0x95 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_animation_rig_hkapose_enforceskeletonconstraintslocalspace_1c31f12a86(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x1c, 0x31, 0xf1, 0x2a, 0x86, 0x92, 0x58, 0x89, 0xf2, 0xff, 0xee, 0xb4, 0x7a, 0xe4, 0x8a, 0x57 } };
    const AnNativeHash contract = { { 0x29, 0xe5, 0x26, 0x10, 0xd9, 0x38, 0x28, 0x14, 0x8b, 0x41, 0x75, 0x39, 0x8f, 0x53, 0x7f, 0xcc, 0x78, 0xd3, 0x64, 0x6c, 0x44, 0xee, 0xa9, 0x6e, 0x24, 0x7f, 0x15, 0x80, 0x32, 0x44, 0x57, 0x07 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

