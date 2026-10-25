#ifndef ANDROMEDA_FFXIV_NATIVE_088_H
#define ANDROMEDA_FFXIV_NATIVE_088_H
#include <andromeda_native.h>
#include <string.h>
#ifdef __cplusplus
extern "C" {
#endif

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_system_io_istream_hkistream_ctor1_ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader___ffxivclientstructs_havok_common_base_system_io_istream_hkistream_8c30c53586(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x8c, 0x30, 0xc5, 0x35, 0x86, 0xa2, 0xf6, 0x46, 0x14, 0x73, 0xbb, 0xf4, 0x37, 0x4b, 0xff, 0xe0 } };
    const AnNativeHash contract = { { 0xf0, 0x8d, 0xf7, 0xde, 0xd0, 0x6c, 0x80, 0x57, 0xa4, 0x15, 0x7d, 0xca, 0xd2, 0xd5, 0x17, 0x89, 0x84, 0xd2, 0x8c, 0x53, 0xee, 0x38, 0xc0, 0x64, 0x34, 0x1c, 0x93, 0x2d, 0x84, 0x91, 0x18, 0xef } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_system_io_istream_hkistream_ctor3_system_void__system_int32__ffxivclientstructs_havok_common_base_system_io_istream_hkistream_7efd61190c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    const AnNativeBindingId binding = { { 0x7e, 0xfd, 0x61, 0x19, 0x0c, 0x18, 0x9f, 0x2c, 0x6e, 0x3b, 0xe7, 0x6a, 0x6c, 0xc9, 0x1b, 0x99 } };
    const AnNativeHash contract = { { 0xb1, 0x70, 0xf7, 0xff, 0xa3, 0x2f, 0x75, 0xfa, 0xf7, 0xc2, 0xb6, 0x50, 0xc5, 0xe2, 0xb3, 0xde, 0x91, 0xb0, 0xc9, 0xcd, 0x2c, 0xb8, 0xf8, 0x52, 0x23, 0x25, 0xc0, 0xfe, 0x2b, 0x5f, 0x3e, 0x5d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_system_io_istream_hkistream_dtor_4e89475263(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x4e, 0x89, 0x47, 0x52, 0x63, 0x91, 0xc9, 0x9f, 0xbb, 0x4e, 0x73, 0x1a, 0x35, 0xa1, 0x15, 0xd5 } };
    const AnNativeHash contract = { { 0x7c, 0x7d, 0xa8, 0x4b, 0x20, 0x7d, 0x5b, 0xbe, 0x60, 0xd5, 0x55, 0xdf, 0x4b, 0x04, 0x08, 0x86, 0xa0, 0xce, 0xbc, 0x50, 0xc4, 0xe6, 0x39, 0xf0, 0x13, 0x43, 0xb8, 0x31, 0x92, 0x82, 0xda, 0x53 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_system_io_istream_hkistream_isok_system_byte_073633536e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x07, 0x36, 0x33, 0x53, 0x6e, 0x73, 0x14, 0x27, 0x9e, 0x02, 0xa0, 0x04, 0x66, 0x36, 0x25, 0x2b } };
    const AnNativeHash contract = { { 0xac, 0xf5, 0x07, 0xb4, 0x09, 0x8a, 0x54, 0xc1, 0xa5, 0x3e, 0xa9, 0x03, 0x4b, 0xb0, 0x34, 0xe6, 0x9a, 0xea, 0xac, 0x80, 0x2d, 0x1b, 0x90, 0x2c, 0x68, 0x4f, 0x7f, 0x06, 0x54, 0x4f, 0x35, 0x2b } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_system_io_ostream_hkostream_dtor_5886ac5ab0(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x58, 0x86, 0xac, 0x5a, 0xb0, 0xdf, 0xf2, 0x1b, 0xbb, 0xe8, 0x91, 0xe7, 0x64, 0x5a, 0x15, 0x83 } };
    const AnNativeHash contract = { { 0x75, 0xb3, 0xeb, 0xfa, 0x37, 0x15, 0xa3, 0x5e, 0xd9, 0xed, 0x12, 0xf1, 0x26, 0xda, 0xd7, 0xdd, 0xfa, 0x3f, 0x66, 0x7d, 0x86, 0x1e, 0x5b, 0xe5, 0xce, 0x82, 0xb6, 0xf8, 0xa6, 0xe7, 0x2e, 0x6e } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_types_hkrefvariant_getclass_ffxivclientstructs_havok_common_base_reflection_hkclass_98bb1d125c(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x98, 0xbb, 0x1d, 0x12, 0x5c, 0xfe, 0x70, 0x38, 0x20, 0x13, 0x4c, 0xc1, 0xeb, 0x47, 0x77, 0x4d } };
    const AnNativeHash contract = { { 0x71, 0x3c, 0xa7, 0x18, 0x5b, 0x8f, 0x59, 0x33, 0x80, 0x7a, 0xb9, 0x9b, 0xae, 0xf0, 0xd9, 0x8f, 0x4f, 0x8d, 0x34, 0x4a, 0x17, 0x6b, 0xa9, 0x58, 0x2e, 0xff, 0x28, 0x3c, 0x82, 0xd5, 0x2f, 0x25 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_base_types_hkrefvariant_set_system_void__ffxivclientstructs_havok_common_base_reflection_hkclass_819395476e(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[2];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    const AnNativeBindingId binding = { { 0x81, 0x93, 0x95, 0x47, 0x6e, 0x20, 0xec, 0xa3, 0x3c, 0x83, 0x26, 0x13, 0x26, 0x46, 0x5a, 0xc2 } };
    const AnNativeHash contract = { { 0xc8, 0x9c, 0x4b, 0x69, 0xb8, 0xd5, 0x61, 0xda, 0x1c, 0x87, 0xa4, 0xe9, 0xa9, 0xce, 0x3d, 0x4a, 0x48, 0x92, 0x1c, 0xd2, 0x41, 0x55, 0x78, 0x9c, 0x59, 0x7d, 0x0d, 0x97, 0x3f, 0x92, 0x06, 0xf8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 2, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkbuiltintyperegistry_getclassnameregistry_ffxivclientstructs_havok_common_base_reflection_registry_hkclassnameregistry_9500e2e8a9(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x95, 0x00, 0xe2, 0xe8, 0xa9, 0x84, 0xa6, 0x0b, 0x7d, 0x93, 0x61, 0x07, 0xe2, 0x02, 0xc4, 0x34 } };
    const AnNativeHash contract = { { 0x20, 0x53, 0xb9, 0x58, 0x7e, 0x16, 0xb0, 0xd4, 0x15, 0x22, 0xb5, 0x6b, 0xe6, 0xe0, 0x6b, 0xe1, 0xa6, 0xc2, 0x03, 0xcf, 0x01, 0xd8, 0x3e, 0x1a, 0x37, 0x72, 0x0b, 0x84, 0x4e, 0xd5, 0x4b, 0x80 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkbuiltintyperegistry_gettypeinforegistry_ffxivclientstructs_havok_common_base_reflection_registry_hktypeinforegistry_02f1f0033d(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0x02, 0xf1, 0xf0, 0x03, 0x3d, 0xb5, 0x9a, 0xe2, 0x64, 0xe7, 0xe3, 0xd0, 0xec, 0x8c, 0x63, 0xe5 } };
    const AnNativeHash contract = { { 0x8f, 0x05, 0x09, 0xef, 0x7a, 0xd5, 0xee, 0xcb, 0xe8, 0x9c, 0xad, 0xec, 0x7f, 0x8f, 0xe9, 0x02, 0x62, 0xbb, 0xd0, 0xd8, 0xc0, 0xd7, 0x65, 0x0d, 0xc2, 0x46, 0xf5, 0x5c, 0x56, 0x42, 0x88, 0x5a } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkbuiltintyperegistry_instance_ffxivclientstructs_havok_common_serialize_util_hkbuiltintyperegistry_adf29a3074(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeValueV1 *out_result) {
    const AnNativeValueV1 *arguments = NULL;
    const AnNativeBindingId binding = { { 0xad, 0xf2, 0x9a, 0x30, 0x74, 0xd8, 0x04, 0xeb, 0x29, 0xd4, 0xdc, 0x81, 0x6b, 0xa4, 0x38, 0x41 } };
    const AnNativeHash contract = { { 0xbe, 0x91, 0x81, 0x89, 0x9d, 0x7a, 0x5c, 0x2f, 0xc6, 0x50, 0xf3, 0xa2, 0xb2, 0x59, 0xe0, 0x3a, 0x25, 0xc7, 0x6d, 0x40, 0xeb, 0xda, 0x0a, 0xa1, 0x95, 0xe2, 0x7b, 0xd6, 0xb5, 0xaf, 0xf2, 0xa5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 0, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkloader_load_ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader___ffxivclientstructs_havok_common_serialize_util_hkrootlevelcontainer_de3e2c3330(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0xde, 0x3e, 0x2c, 0x33, 0x30, 0x6e, 0xf8, 0x58, 0xe4, 0x7f, 0x2f, 0x73, 0xd6, 0x23, 0x64, 0xbd } };
    const AnNativeHash contract = { { 0xb0, 0x1a, 0x9e, 0x0d, 0x8a, 0x93, 0x9b, 0x81, 0x03, 0x41, 0x61, 0xae, 0xe1, 0x92, 0xfe, 0x23, 0x0e, 0x5a, 0xba, 0xf8, 0xe3, 0xd6, 0xa1, 0xce, 0x58, 0x2b, 0xb6, 0xe8, 0x52, 0xd4, 0xee, 0x5d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkserializeutil_load_ffxivclientstructs_havok_common_base_system_io_reader_hkstreamreader__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptions___ffxivclientstructs_havok_common_serialize_resource_hkresource_19142839ae(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeAddress arg1, AnNativeAddress arg2, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[3];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_address(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    const AnNativeBindingId binding = { { 0x19, 0x14, 0x28, 0x39, 0xae, 0xd8, 0x74, 0xd7, 0x15, 0xd9, 0xfd, 0x1c, 0xfc, 0x43, 0x94, 0x7e } };
    const AnNativeHash contract = { { 0x49, 0xad, 0x9f, 0x20, 0xae, 0xbc, 0xf5, 0xc6, 0x28, 0x61, 0x60, 0x5d, 0xd8, 0x96, 0x45, 0x02, 0x94, 0xaa, 0x06, 0x2d, 0x3e, 0x8e, 0xd8, 0xd5, 0xcd, 0xc4, 0x1e, 0x13, 0x51, 0x21, 0x29, 0x43 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 3, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadfrombuffer_system_void__system_int32_ffxivclientstructs_havok_common_serialize_util_hkserializeutil_errordetails__ffxivclientstructs_havok_common_serialize_util_hkserializeutil_loadoptions___ffxivclientstructs_havok_common_serialize_resource_hkresource_d4b3fd93a1(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, int32_t arg1, AnNativeAddress arg2, AnNativeAddress arg3, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[4];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    arguments[1] = andromeda_ffxiv_pack_i32(arg1);
    arguments[2] = andromeda_ffxiv_pack_address(arg2);
    arguments[3] = andromeda_ffxiv_pack_address(arg3);
    const AnNativeBindingId binding = { { 0xd4, 0xb3, 0xfd, 0x93, 0xa1, 0xe9, 0x70, 0xd7, 0x20, 0x3e, 0xd2, 0xd1, 0x6b, 0x7e, 0xf9, 0xea } };
    const AnNativeHash contract = { { 0xb6, 0x03, 0x3b, 0x15, 0x45, 0x09, 0xed, 0x1d, 0x2c, 0x62, 0xb0, 0xe6, 0x4f, 0x91, 0xa1, 0x36, 0x87, 0x30, 0x99, 0xa9, 0xb3, 0x57, 0x5e, 0x2e, 0x6c, 0x9b, 0x82, 0x03, 0x76, 0xda, 0x3a, 0xe5 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 4, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_sqex_cdev_engine_sd_driver_soundcontroller_setisnonpositional_system_boolean_c7646d0d29(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, uint8_t arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_u8(arg0);
    const AnNativeBindingId binding = { { 0xc7, 0x64, 0x6d, 0x0d, 0x29, 0xeb, 0xad, 0x59, 0xd8, 0x58, 0xc5, 0xd2, 0x93, 0x78, 0x4f, 0x4c } };
    const AnNativeHash contract = { { 0xea, 0x63, 0x19, 0x79, 0xa6, 0xa8, 0xdb, 0x6f, 0xa9, 0xeb, 0x5e, 0x4d, 0x74, 0x5f, 0x9e, 0xc6, 0xf0, 0x63, 0x80, 0xab, 0x9b, 0x23, 0xf8, 0x32, 0xbe, 0x47, 0x67, 0x1b, 0x5d, 0xdd, 0x6c, 0xb8 } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

static inline AnStatus andromeda_ffxiv_m_ffxivclientstructs_sqex_cdev_engine_sd_driver_soundcontroller_setposition_ffxivclientstructs_ffxiv_common_math_vector4_2a22fb2be8(const AnNativeApiV1 *api, void *session, uint64_t interface_token, AnNativeContext context, AnNativeAddress receiver, AnNativeAddress arg0, AnNativeValueV1 *out_result) {
    AnNativeValueV1 arguments[1];
    arguments[0] = andromeda_ffxiv_pack_address(arg0);
    const AnNativeBindingId binding = { { 0x2a, 0x22, 0xfb, 0x2b, 0xe8, 0x63, 0x94, 0xa6, 0xf4, 0xbf, 0x47, 0xc5, 0x5f, 0x5d, 0xb8, 0x9b } };
    const AnNativeHash contract = { { 0x30, 0xe3, 0xc7, 0x94, 0x74, 0x2d, 0x5e, 0x9f, 0xcf, 0x3f, 0x65, 0x1a, 0x9e, 0x2d, 0x4d, 0x37, 0x51, 0xda, 0x95, 0xba, 0x1d, 0x64, 0xcb, 0xaf, 0x88, 0x05, 0xfe, 0xfc, 0x20, 0xd1, 0xeb, 0x7d } };
    return api->invoke(session, interface_token, context, &binding, &contract, receiver, arguments, 1, out_result);
}

#ifdef __cplusplus
}
#endif
#endif

