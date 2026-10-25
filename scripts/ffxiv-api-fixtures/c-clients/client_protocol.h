#ifndef ANDROMEDA_FFXIV_C_CLIENT_PROTOCOL_H
#define ANDROMEDA_FFXIV_C_CLIENT_PROTOCOL_H

#include <andromeda_native.h>

typedef struct AnCClientResult {
    AnStatus query_wrong_name;
    AnStatus query_wrong_major;
    AnStatus query_wrong_minor;
    AnStatus query_short_table;
    AnStatus open_wrong_schema;
    AnStatus describe_status;
    AnStatus copy_status;
    uint64_t copied;
    AnNativeValueV1 direct;
    AnNativeValueV1 virtual_result;
    AnNativeValueV1 static_result;
    AnStatus bool_positive;
    AnStatus bool_zero;
    AnStatus bool_one;
    AnStatus bool_invalid;
    AnNativeValueV1 bool_zero_result;
    AnNativeValueV1 bool_one_result;
    AnNativeValueV1 bool_result;
    uint8_t record[36];
    AnStatus wrong_contract;
    AnStatus wrong_tag;
    AnStatus wrong_count;
    AnStatus wrong_reserved;
    AnStatus unknown_binding;
    AnStatus wrong_context;
    AnStatus cross_session;
    AnStatus closed_context;
    AnStatus callback_statuses[7];
} AnCClientResult;

typedef struct AnCClientStaticResult {
    AnStatus status;
    AnStatus copy_status;
    uint64_t copied;
    AnNativeValueV1 value;
    uint8_t record[36];
} AnCClientStaticResult;

#endif
