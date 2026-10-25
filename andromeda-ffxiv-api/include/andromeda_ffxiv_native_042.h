#ifndef ANDROMEDA_FFXIV_NATIVE_042_H
#define ANDROMEDA_FFXIV_NATIVE_042_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_clip_baseclip_publish_0c4af3039a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x0c, 0x4a, 0xf3, 0x03, 0x9a, 0xd3, 0x23, 0x35, 0xe6, 0x77, 0xab, 0xc0, 0x4c, 0x66, 0xe3, 0x56 } };
    const AnNativeHash contract = { { 0x98, 0x8c, 0x8c, 0x2b, 0xac, 0x45, 0xc8, 0x07, 0x16, 0x59, 0x45, 0xee, 0xe7, 0xd6, 0x82, 0xaa, 0x60, 0x70, 0x80, 0x5c, 0xa5, 0x19, 0xae, 0xc7, 0x3b, 0x82, 0xb3, 0xa4, 0x59, 0x06, 0x63, 0x3e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_clip_baseclip_resolvetext_system_boolean_6025031643(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x60, 0x25, 0x03, 0x16, 0x43, 0xc9, 0x51, 0x54, 0x86, 0xf7, 0x7e, 0x8f, 0xf9, 0xe8, 0x19, 0x6a } };
    const AnNativeHash contract = { { 0xf2, 0xa9, 0x64, 0x77, 0xd9, 0x4b, 0xea, 0xf3, 0xeb, 0xbc, 0xb9, 0x26, 0xef, 0xf8, 0xbb, 0x65, 0xf2, 0xd5, 0xdb, 0x87, 0xfe, 0x43, 0xb5, 0x6c, 0x2c, 0x3a, 0x3a, 0xe3, 0x84, 0x3a, 0x35, 0x6a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_clip_instancecontenttextclip_openorupdatetalksubtitle_system_int32_ffxivclientstructs_ffxiv_component_gui_atkvalue__system_uint32_80f5ce202c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, int32_t arg0, AnNativeAddress arg1, uint32_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_i32(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_u32(arg2);
    const AnNativeBindingId binding = { { 0x80, 0xf5, 0xce, 0x20, 0x2c, 0x55, 0x3d, 0xf5, 0xa6, 0x65, 0x99, 0xb6, 0x48, 0x8b, 0xfc, 0x11 } };
    const AnNativeHash contract = { { 0x8c, 0x3c, 0x29, 0x18, 0x60, 0x30, 0x28, 0xbe, 0x1d, 0xb7, 0x08, 0xed, 0x53, 0x1b, 0xc0, 0x62, 0x98, 0xf9, 0x39, 0xf6, 0xab, 0x98, 0x93, 0xc1, 0xed, 0xea, 0xb9, 0x8b, 0x04, 0x8d, 0xcf, 0x16 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_clip_instancecontenttextclip_updatetalksubtitlelayout_system_single__system_single__system_single__system_single___system_boolean_7c7900729d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0x7c, 0x79, 0x00, 0x72, 0x9d, 0x82, 0x5b, 0x51, 0x27, 0xb4, 0xc6, 0x42, 0x13, 0x41, 0x10, 0x73 } };
    const AnNativeHash contract = { { 0xa4, 0x03, 0xf5, 0x70, 0xca, 0x76, 0x2c, 0xd6, 0x45, 0xd4, 0x21, 0x5f, 0x09, 0x3a, 0xf3, 0xd8, 0xad, 0xcf, 0xee, 0x85, 0x2f, 0x81, 0xc9, 0xe4, 0x82, 0xaf, 0x0c, 0x82, 0x89, 0x69, 0xe8, 0xae } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject_getlayoutinstance1_ffxivclientstructs_ffxiv_client_layoutengine_ilayoutinstance_4fb94b3c14(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x4f, 0xb9, 0x4b, 0x3c, 0x14, 0x54, 0x3f, 0x99, 0xd5, 0x10, 0x62, 0xb7, 0x44, 0x27, 0x73, 0x0f } };
    const AnNativeHash contract = { { 0x20, 0xd1, 0xff, 0x55, 0x9c, 0xd3, 0x17, 0xd1, 0x42, 0x2a, 0xf4, 0x77, 0x04, 0x8e, 0x74, 0x33, 0xfc, 0xb9, 0x24, 0x21, 0x53, 0xc0, 0xe1, 0x32, 0xfa, 0x5c, 0x80, 0x63, 0x2d, 0xf7, 0xdf, 0xa7 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject_getlayoutinstance2_ffxivclientstructs_ffxiv_client_layoutengine_ilayoutinstance_de7b0fbbe8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xde, 0x7b, 0x0f, 0xbb, 0xe8, 0xef, 0x69, 0x75, 0x70, 0x1b, 0xd0, 0x6c, 0x70, 0x44, 0xee, 0xd2 } };
    const AnNativeHash contract = { { 0x73, 0x3f, 0x65, 0xcc, 0xec, 0x5c, 0x00, 0xf4, 0x27, 0xd8, 0x17, 0xce, 0x07, 0x0e, 0xfe, 0xa2, 0xc5, 0x8f, 0xc2, 0xe5, 0x0e, 0x62, 0xf5, 0x19, 0x2c, 0x56, 0xe9, 0xd1, 0x70, 0x38, 0x24, 0xf9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject_getparentinstance1_ffxivclientstructs_ffxiv_client_layoutengine_group_sharedgrouplayoutinstance_affb00c4f0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xaf, 0xfb, 0x00, 0xc4, 0xf0, 0x0d, 0x79, 0xd8, 0xeb, 0xd8, 0xad, 0x86, 0xfe, 0x5e, 0x51, 0x68 } };
    const AnNativeHash contract = { { 0x3e, 0x5e, 0xe6, 0x9d, 0x68, 0x69, 0x3d, 0xbe, 0x5d, 0x96, 0xc3, 0xa0, 0x06, 0x7b, 0x8d, 0x50, 0xe3, 0xbb, 0x66, 0x4b, 0xd0, 0x13, 0x9e, 0xae, 0xc1, 0x3d, 0xd7, 0xe6, 0xe5, 0x5b, 0xec, 0x77 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject_getparentinstance2_ffxivclientstructs_ffxiv_client_layoutengine_group_sharedgrouplayoutinstance_9cabd4f5f3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x9c, 0xab, 0xd4, 0xf5, 0xf3, 0x56, 0x5c, 0x72, 0xae, 0x2d, 0xf3, 0x17, 0xaf, 0x93, 0x8a, 0x73 } };
    const AnNativeHash contract = { { 0x32, 0xb8, 0x52, 0xd7, 0x87, 0x76, 0x19, 0x70, 0xf0, 0x26, 0xee, 0x9d, 0xed, 0xec, 0xf8, 0xb2, 0xc2, 0xd5, 0x29, 0x8b, 0x83, 0xed, 0xa8, 0xbd, 0xfa, 0x68, 0x06, 0x97, 0x41, 0x11, 0xb5, 0xa3 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutsharedgroupobject_insertobject_ffxivclientstructs_ffxiv_client_layoutengine_ilayoutinstance_35e6e8cff0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x35, 0xe6, 0xe8, 0xcf, 0xf0, 0xcb, 0x86, 0xf5, 0x84, 0xfc, 0x7c, 0x0a, 0xa8, 0x45, 0xb6, 0x2b } };
    const AnNativeHash contract = { { 0x24, 0xcc, 0x26, 0x93, 0x44, 0x82, 0xdf, 0xb5, 0x50, 0xa5, 0x97, 0x5d, 0x25, 0x10, 0xe5, 0x50, 0x31, 0x63, 0x48, 0xa8, 0xe2, 0xe0, 0x5f, 0x44, 0xf4, 0xb4, 0x3d, 0x5b, 0x77, 0xbd, 0x30, 0x74 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresource_getresourcedata_system_uint32___system_byte_67b3d7a2ee(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x67, 0xb3, 0xd7, 0xa2, 0xee, 0x67, 0xb7, 0x11, 0x64, 0x0e, 0x06, 0x3e, 0xc6, 0xe7, 0x2e, 0xfd } };
    const AnNativeHash contract = { { 0xe8, 0x13, 0x83, 0xb2, 0x4e, 0x6f, 0x39, 0xe3, 0xa8, 0xf0, 0x12, 0x81, 0x50, 0x80, 0x1d, 0x92, 0x75, 0xe5, 0x7d, 0x3e, 0xc1, 0x6b, 0xce, 0xed, 0xc1, 0xb0, 0xf9, 0x58, 0x49, 0x16, 0x3b, 0xfe } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresourcemanagement_instance_ffxivclientstructs_ffxiv_client_system_scheduler_resource_schedulerresourcemanagement_f90e635c9e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xf9, 0x0e, 0x63, 0x5c, 0x9e, 0xb8, 0xfb, 0xef, 0x68, 0x74, 0x46, 0xcd, 0xb7, 0xc4, 0x1e, 0xa4 } };
    const AnNativeHash contract = { { 0x1d, 0x8d, 0xfe, 0x10, 0x50, 0x57, 0xd2, 0x18, 0xea, 0x0b, 0xce, 0x87, 0xc2, 0x50, 0xe7, 0x39, 0x91, 0x1a, 0xe5, 0x4c, 0x66, 0x2b, 0xee, 0x71, 0x3a, 0xf6, 0x7c, 0xd2, 0x1c, 0x5f, 0x07, 0xc9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_schedulemanagement_createcutscenecontroller_system_byte__system_uint32_system_byte__ffxivclientstructs_ffxiv_client_system_scheduler_base_cutscenecontroller_d40a22d08e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint32_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u32(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xd4, 0x0a, 0x22, 0xd0, 0x8e, 0xab, 0x18, 0xe4, 0x5c, 0x4b, 0x57, 0x86, 0xc3, 0xf0, 0xfd, 0x4b } };
    const AnNativeHash contract = { { 0xb1, 0x50, 0x57, 0x33, 0x95, 0xdf, 0x2e, 0xa5, 0xb1, 0x0f, 0x9f, 0xdb, 0x72, 0x5a, 0xc9, 0x66, 0x24, 0x07, 0x8d, 0x57, 0xd5, 0x72, 0x9b, 0x55, 0x6a, 0x82, 0x4f, 0xd9, 0x2c, 0x0c, 0xfd, 0xbf } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_schedulemanagement_instance_ffxivclientstructs_ffxiv_client_system_scheduler_schedulemanagement_2ee570db3d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x2e, 0xe5, 0x70, 0xdb, 0x3d, 0x84, 0x53, 0x8b, 0x61, 0x80, 0x90, 0xc9, 0x29, 0xc6, 0x6e, 0x4b } };
    const AnNativeHash contract = { { 0x5d, 0xb0, 0x00, 0x71, 0xca, 0xe6, 0x3d, 0xc2, 0x25, 0x3f, 0x8a, 0x88, 0x8d, 0xf8, 0x29, 0xa4, 0xb2, 0xff, 0x05, 0x2f, 0x83, 0x01, 0x39, 0xfa, 0xdc, 0xd4, 0x3e, 0x2f, 0xd8, 0x06, 0x95, 0x8b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_scheduler_schedulemanagement_iscutsceneplaying_system_boolean_743bb7732e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x74, 0x3b, 0xb7, 0x73, 0x2e, 0x78, 0xfa, 0x65, 0x49, 0xf3, 0x29, 0x3b, 0xce, 0x74, 0xf6, 0x47 } };
    const AnNativeHash contract = { { 0x50, 0xbf, 0x2f, 0x64, 0xda, 0x62, 0x04, 0xe8, 0xbb, 0x5f, 0xa8, 0x3d, 0xa2, 0x62, 0x5a, 0xc3, 0xee, 0xb6, 0x6e, 0xea, 0x95, 0x85, 0x33, 0xe5, 0x99, 0xad, 0x76, 0xda, 0x27, 0x93, 0xa1, 0xac } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_streaming_streamingplayer_instance_ffxivclientstructs_ffxiv_client_system_streaming_streamingplayer_383a5de858(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x38, 0x3a, 0x5d, 0xe8, 0x58, 0x5f, 0x3e, 0x97, 0x04, 0x04, 0x9f, 0x19, 0xb5, 0x09, 0xa1, 0xe6 } };
    const AnNativeHash contract = { { 0x05, 0x19, 0xa8, 0x36, 0xf9, 0x1f, 0xd4, 0xb6, 0xb1, 0x06, 0x7c, 0xe5, 0x76, 0x85, 0xdd, 0x1e, 0x5c, 0x83, 0xa1, 0x1c, 0xa4, 0xaa, 0x5a, 0x8c, 0xfe, 0x2f, 0xf7, 0xf1, 0x99, 0xff, 0xae, 0x88 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_clear_46839fa3d7(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x46, 0x83, 0x9f, 0xa3, 0xd7, 0xf3, 0xbe, 0xef, 0xa3, 0xa4, 0x8b, 0xdc, 0x2e, 0x66, 0x1a, 0xcd } };
    const AnNativeHash contract = { { 0x01, 0x20, 0x6b, 0xde, 0x65, 0x7d, 0x8c, 0x95, 0x16, 0x61, 0x04, 0x6a, 0xdd, 0xa9, 0x93, 0xd7, 0xca, 0x29, 0x46, 0xb0, 0x68, 0x07, 0xce, 0x14, 0x26, 0xbc, 0xb6, 0xa9, 0x8f, 0xf5, 0x65, 0x00 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_concat_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string___ffxivclientstructs_ffxiv_client_system_string_utf8string_40bdb3575a(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x40, 0xbd, 0xb3, 0x57, 0x5a, 0xe2, 0xd3, 0x4b, 0x3c, 0x13, 0x08, 0x97, 0xea, 0xca, 0xa9, 0x63 } };
    const AnNativeHash contract = { { 0x22, 0xdc, 0x8b, 0xf6, 0x22, 0xbe, 0xaf, 0xb0, 0xea, 0x8e, 0xda, 0x96, 0x27, 0x9e, 0x7c, 0x81, 0x61, 0xd8, 0xe9, 0x6b, 0x3f, 0xb6, 0xbb, 0x8c, 0x89, 0x42, 0x4d, 0x4e, 0xe9, 0x95, 0x10, 0x74 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_copy_ffxivclientstructs_ffxiv_client_system_string_utf8string_2c5432945d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x2c, 0x54, 0x32, 0x94, 0x5d, 0xee, 0xd1, 0x8d, 0xe1, 0x2a, 0x71, 0x76, 0x9b, 0x57, 0x95, 0xc2 } };
    const AnNativeHash contract = { { 0x8d, 0x94, 0x0b, 0xbc, 0xad, 0xb1, 0x58, 0x28, 0x4b, 0x18, 0xdd, 0x7d, 0x42, 0x57, 0x3e, 0x8e, 0x3b, 0x37, 0x83, 0x38, 0x54, 0x2e, 0x19, 0x10, 0x74, 0x65, 0xd9, 0xf3, 0xa8, 0x81, 0x7f, 0xe6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_copysubstrto_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64_system_int64__ffxivclientstructs_ffxiv_client_system_string_utf8string_bb89511d77(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, int64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_i64(arg2);
    const AnNativeBindingId binding = { { 0xbb, 0x89, 0x51, 0x1d, 0x77, 0x5c, 0xa1, 0x97, 0xfb, 0xb6, 0x29, 0xd9, 0xf7, 0xa2, 0xc7, 0x04 } };
    const AnNativeHash contract = { { 0x6d, 0x7b, 0x10, 0x71, 0x7a, 0xc8, 0xd9, 0x78, 0xfa, 0xc6, 0x25, 0x43, 0x06, 0x74, 0x96, 0xbe, 0xc7, 0xbb, 0xb6, 0xa0, 0xb3, 0xf1, 0x8d, 0x78, 0xf0, 0xf0, 0x12, 0x94, 0x3d, 0x16, 0x14, 0xbe } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_ctor_fromsequence_system_byte__system_uintptr__ffxivclientstructs_ffxiv_client_system_string_utf8string_4683659746(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x46, 0x83, 0x65, 0x97, 0x46, 0x58, 0x36, 0xfd, 0x97, 0xb8, 0xdd, 0xe7, 0x30, 0x9b, 0x51, 0xd7 } };
    const AnNativeHash contract = { { 0xb7, 0xcb, 0x73, 0x47, 0xc9, 0x91, 0x2b, 0xb9, 0xd6, 0x14, 0x11, 0xd4, 0xfc, 0x6a, 0x0e, 0x0a, 0x33, 0xc2, 0xc5, 0x20, 0x8c, 0xb8, 0x2d, 0x1a, 0x23, 0x91, 0x19, 0x62, 0x5e, 0x1c, 0xba, 0x2d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_ctor_ffxivclientstructs_ffxiv_client_system_string_utf8string_173e5e4ab5(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x17, 0x3e, 0x5e, 0x4a, 0xb5, 0x84, 0xd5, 0x04, 0xa9, 0xbf, 0xb4, 0xf1, 0xc2, 0x28, 0xaf, 0x12 } };
    const AnNativeHash contract = { { 0x69, 0x13, 0xe5, 0x38, 0xb1, 0x39, 0xad, 0x8f, 0x2c, 0x5c, 0x1d, 0x98, 0x69, 0xd3, 0x82, 0x96, 0xe4, 0x07, 0x49, 0x7f, 0x21, 0xe4, 0x89, 0x0d, 0xa4, 0xa3, 0x57, 0xe4, 0x22, 0x1b, 0x7f, 0x6b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_dtor_4996d130d3(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x49, 0x96, 0xd1, 0x30, 0xd3, 0x51, 0xf8, 0xd2, 0xec, 0xdf, 0x6e, 0x62, 0xaa, 0x11, 0xad, 0xe3 } };
    const AnNativeHash contract = { { 0x08, 0x1d, 0xfd, 0x31, 0x5e, 0xd3, 0xab, 0xdd, 0xa3, 0xbf, 0x9e, 0xc6, 0xb0, 0x85, 0xc5, 0xf6, 0x5a, 0xcb, 0x1e, 0x95, 0x63, 0x15, 0x3a, 0x67, 0xd5, 0x5b, 0x84, 0x2d, 0xd4, 0xbb, 0xd4, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_equalto_ffxivclientstructs_ffxiv_client_system_string_utf8string___system_boolean_26fbae4aba(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x26, 0xfb, 0xae, 0x4a, 0xba, 0xf1, 0x3e, 0x83, 0x7b, 0x87, 0x11, 0xd3, 0x1b, 0x82, 0x37, 0xed } };
    const AnNativeHash contract = { { 0xbc, 0x00, 0x7e, 0xa3, 0x23, 0xae, 0x3f, 0x39, 0x59, 0xbe, 0x53, 0xb5, 0xc6, 0xd4, 0x15, 0x98, 0xf5, 0x12, 0x9e, 0x39, 0xb0, 0xe5, 0x30, 0x19, 0xd5, 0x06, 0x83, 0xb8, 0xe3, 0x43, 0x0b, 0x2b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_findfirstof_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64_system_boolean__system_int64_22c9ad3318(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0x22, 0xc9, 0xad, 0x33, 0x18, 0xeb, 0x09, 0x96, 0xac, 0x08, 0xde, 0xfe, 0x29, 0x9a, 0xe3, 0x74 } };
    const AnNativeHash contract = { { 0xfe, 0xd1, 0xdb, 0x7e, 0xde, 0x22, 0xc6, 0xaa, 0xe7, 0x2c, 0x8d, 0x67, 0xc7, 0x8e, 0xed, 0x0c, 0x56, 0xb7, 0x81, 0x70, 0x78, 0x9d, 0x1d, 0xeb, 0xc1, 0x43, 0x31, 0x34, 0xc7, 0x20, 0xe9, 0xfa } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_findlastof_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64_system_boolean__system_int64_b395dcdde0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, uint8_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_u8(arg2);
    const AnNativeBindingId binding = { { 0xb3, 0x95, 0xdc, 0xdd, 0xe0, 0x28, 0x33, 0x21, 0x63, 0xd1, 0x7d, 0xf6, 0x20, 0xba, 0x46, 0xdc } };
    const AnNativeHash contract = { { 0x8e, 0x46, 0x16, 0xe1, 0x9d, 0xed, 0xe2, 0x20, 0x0a, 0x06, 0x15, 0x21, 0x39, 0x52, 0xec, 0x03, 0xcb, 0xdc, 0x14, 0x6e, 0xf1, 0x77, 0xca, 0xa4, 0x68, 0xd3, 0x6b, 0xcf, 0x14, 0x7b, 0xa4, 0xda } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_getcharat_system_uint64__system_byte_e3838bd1db(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint64_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u64(arg0);
    const AnNativeBindingId binding = { { 0xe3, 0x83, 0x8b, 0xd1, 0xdb, 0xb0, 0x0d, 0xe9, 0x8a, 0x93, 0x57, 0xc4, 0x2d, 0x69, 0x68, 0xdc } };
    const AnNativeHash contract = { { 0xbe, 0xad, 0x41, 0x40, 0xd5, 0xe7, 0xa7, 0x37, 0x5f, 0x0b, 0xc3, 0x76, 0x99, 0x6a, 0xb8, 0x2b, 0x15, 0xe8, 0x0b, 0x0e, 0xa2, 0xa4, 0x53, 0x75, 0xe2, 0x60, 0x92, 0x55, 0xa4, 0xcb, 0x1d, 0x5c } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_getparts_ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_system_string_utf8stringpart_a08231c532(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xa0, 0x82, 0x31, 0xc5, 0x32, 0x2d, 0xce, 0xd0, 0x35, 0x3d, 0xb2, 0x19, 0x49, 0x62, 0x14, 0x35 } };
    const AnNativeHash contract = { { 0x36, 0x62, 0x95, 0x8f, 0x2d, 0x5d, 0x29, 0x9a, 0x90, 0x5a, 0xd8, 0xdd, 0x55, 0xba, 0x00, 0xca, 0x0b, 0xec, 0x4e, 0x36, 0xec, 0xc8, 0xa6, 0x73, 0xed, 0x7a, 0x68, 0x8b, 0x88, 0xf1, 0xb2, 0xe9 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_indexof_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_uint64__system_int64_94ab88040f(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    const AnNativeBindingId binding = { { 0x94, 0xab, 0x88, 0x04, 0x0f, 0x03, 0x7c, 0x7a, 0x70, 0xd8, 0x6b, 0xec, 0xf2, 0xba, 0xcc, 0x83 } };
    const AnNativeHash contract = { { 0xf7, 0x33, 0x12, 0xe9, 0x2f, 0x9f, 0xfd, 0x6f, 0x05, 0xb4, 0x1f, 0xac, 0x76, 0x8e, 0xe5, 0xa5, 0x07, 0xdc, 0x3d, 0xc2, 0x87, 0x34, 0x16, 0xbc, 0xa8, 0xf1, 0xc1, 0x9a, 0x88, 0xff, 0x68, 0xf6 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_replace_ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_client_system_string_utf8string___ffxivclientstructs_ffxiv_client_system_string_utf8string_6a0997adf0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x6a, 0x09, 0x97, 0xad, 0xf0, 0x87, 0x0e, 0xda, 0xff, 0x64, 0x4c, 0x5d, 0xdd, 0x78, 0x21, 0xdf } };
    const AnNativeHash contract = { { 0x9f, 0xed, 0x94, 0x84, 0x15, 0x79, 0xc3, 0x29, 0x4d, 0xf7, 0xbb, 0x3e, 0x0c, 0xc4, 0xbe, 0x4c, 0xca, 0x61, 0x35, 0xce, 0x05, 0xeb, 0xf3, 0x03, 0x67, 0x4f, 0x60, 0x20, 0x0d, 0xd0, 0x4d, 0x22 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_substr_system_intptr_system_uint64_system_int64__ffxivclientstructs_ffxiv_client_system_string_utf8string_1c5e8d7057(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, uint64_t arg1, int64_t arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_u64(arg1);
    arguments[2] = andromeda_ffxiv_pack_i64(arg2);
    const AnNativeBindingId binding = { { 0x1c, 0x5e, 0x8d, 0x70, 0x57, 0x10, 0x52, 0xf1, 0xe6, 0x7a, 0x62, 0x4d, 0x26, 0x3d, 0xf6, 0x37 } };
    const AnNativeHash contract = { { 0x0c, 0x3b, 0xbc, 0x25, 0xfb, 0xf3, 0xa0, 0x1f, 0xb5, 0xb5, 0xbb, 0xf6, 0x7f, 0x4b, 0xe7, 0xce, 0x92, 0x23, 0xa0, 0xc6, 0x20, 0xc9, 0xdc, 0x49, 0x9d, 0xef, 0x39, 0xc3, 0x7b, 0x25, 0x08, 0x53 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_tointeger_ffxivclientstructs_ffxiv_client_system_string_utf8string__system_int32__system_int32_9c6b1f37b1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x9c, 0x6b, 0x1f, 0x37, 0xb1, 0x29, 0x55, 0x03, 0x9d, 0xdb, 0xcc, 0x00, 0x7a, 0x57, 0x89, 0xae } };
    const AnNativeHash contract = { { 0x97, 0xc4, 0xae, 0xdb, 0x81, 0x68, 0xbc, 0x4a, 0x65, 0x44, 0xe3, 0xbb, 0x60, 0x1b, 0xe0, 0x82, 0xf8, 0x4e, 0xef, 0x26, 0x12, 0x00, 0x2f, 0x5d, 0x2f, 0xcc, 0x56, 0x53, 0xe6, 0x06, 0xaa, 0x8a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_ffxiv_client_system_string_utf8string_tolower_ffxivclientstructs_ffxiv_client_system_string_utf8string_7f37c0df76(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x7f, 0x37, 0xc0, 0xdf, 0x76, 0xed, 0x9f, 0x9c, 0x2d, 0x40, 0xc0, 0xfa, 0x12, 0x49, 0x4b, 0xa5 } };
    const AnNativeHash contract = { { 0x51, 0xc6, 0x5c, 0x91, 0x6d, 0x3d, 0xb6, 0x84, 0xef, 0xcb, 0xae, 0x15, 0x34, 0x0e, 0x37, 0x41, 0x99, 0x8f, 0x3a, 0x72, 0x4c, 0x73, 0x42, 0xf9, 0xca, 0x27, 0x8e, 0xfd, 0xa3, 0x13, 0xde, 0xe8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

