#ifndef ANDROMEDA_NATIVE_ABI_H
#define ANDROMEDA_NATIVE_ABI_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef uint64_t AnNativeContext;
typedef uint64_t AnNativeAddress;
typedef struct AnNativeBindingId { uint8_t bytes[16]; } AnNativeBindingId;
typedef struct AnNativeHash { uint8_t bytes[32]; } AnNativeHash;

typedef struct AnNativeValueV1 {
    uint32_t kind;
    uint32_t reserved;
    uint64_t bits;
} AnNativeValueV1;

enum {
    AN_NATIVE_KIND_VOID = 0,
    AN_NATIVE_KIND_U8 = 1,
    AN_NATIVE_KIND_I8 = 2,
    AN_NATIVE_KIND_U16 = 3,
    AN_NATIVE_KIND_I16 = 4,
    AN_NATIVE_KIND_U32 = 5,
    AN_NATIVE_KIND_I32 = 6,
    AN_NATIVE_KIND_U64 = 7,
    AN_NATIVE_KIND_I64 = 8,
    AN_NATIVE_KIND_F32 = 9,
    AN_NATIVE_KIND_F64 = 10,
    AN_NATIVE_KIND_ADDRESS = 11,
    AN_NATIVE_MAX_ARGUMENTS = 32
};
#define AN_NATIVE_MAX_COPY UINT64_C(16777216)

typedef struct AnNativeBindingInfoV1 {
    AnHeader header;
    AnNativeBindingId binding;
    AnNativeHash wire_contract;
    uint32_t argument_count;
    uint32_t result_kind;
    uint32_t flags;
    uint32_t reason;
    AnStatus marshal_status;
    uint32_t reserved;
} AnNativeBindingInfoV1;

typedef AnStatus (AN_CALL *AnNativeOpenFn)(
    void *session, uint64_t interface_token, const AnNativeHash *expected_schema,
    AnNativeContext *out_context);
typedef AnStatus (AN_CALL *AnNativeCloseFn)(
    void *session, uint64_t interface_token, AnNativeContext context);
typedef AnStatus (AN_CALL *AnNativeDescribeFn)(
    void *session, uint64_t interface_token, AnNativeContext context,
    const AnNativeBindingId *binding, AnNativeBindingInfoV1 *out_info, uint32_t capacity);
typedef AnStatus (AN_CALL *AnNativeInvokeFn)(
    void *session, uint64_t interface_token, AnNativeContext context,
    const AnNativeBindingId *binding, const AnNativeHash *expected_contract,
    AnNativeAddress receiver, const AnNativeValueV1 *arguments, uint32_t argument_count,
    AnNativeValueV1 *out_result);
typedef AnStatus (AN_CALL *AnNativeCopyFromNativeFn)(
    void *session, uint64_t interface_token, AnNativeContext context,
    AnNativeAddress address, void *output, uint64_t length, uint64_t *out_copied);

typedef struct AnNativeApiV1 {
    AnHeader header;
    uint32_t binding_count;
    uint32_t flags;
    uint32_t reserved;
    uint64_t interface_token;
    AnNativeHash schema;
    AnNativeHash build_digest;
    AnNativeOpenFn open;
    AnNativeCloseFn close;
    AnNativeDescribeFn describe;
    AnNativeInvokeFn invoke;
    AnNativeCopyFromNativeFn copy_from_native;
} AnNativeApiV1;

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* ANDROMEDA_NATIVE_ABI_H */
