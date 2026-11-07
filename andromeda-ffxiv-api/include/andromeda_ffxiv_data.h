#ifndef ANDROMEDA_FFXIV_DATA_H
#define ANDROMEDA_FFXIV_DATA_H

#include "andromeda.h"

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Standalone C11 declarations for the versioned game.ffxiv.data table.
 *
 * The table is independent of the generic ABI version.  Consumers negotiate
 * the table with the AnHeader prefix: major must match, the requested minor
 * must be supported, and struct_size must cover every field the consumer reads.
 * Function pointers are nullable optional capabilities.  This header does not
 * transfer ownership and has no allocation-release operation.
 *
 * Every callback is synchronous and validates its opaque session_context and
 * expected_generation.  A caller owns every output record and byte buffer.
 * Each output buffer may be null only when its capacity is zero; a non-null
 * buffer is required for non-zero capacity.  Required-count pointers are
 * always required.  A capacity probe returns AN_STATUS_BUFFER_TOO_SMALL with
 * required capacities and writes no records or bytes.  Providers never return
 * partial success.  Total copied output per call, including fixed records and
 * byte buffers, is limited to FFXIV_DATA_MAX_OUTPUT_BYTES (8 MiB).
 *
 * Name and encoded-value offsets/lengths refer only to the caller's byte
 * buffer.  Encoded SeString values are copied raw and are never rendered.
 * AnStr inputs are borrowed for the call; sheet names are UTF-8 and are not
 * NUL-terminated.  `expected_generation == 0` on metadata is a discovery
 * request only when the provider explicitly supports generation discovery;
 * this header makes no availability claim for providers that do not.
 * Rejections use the explicit AnStatus values: invalid argument, version,
 * not found, unsupported, buffer too small, stale, revoked, not ready, or
 * fault as applicable.  AnFfxivDataV1 minor 1 appends sheet_info after the
 * minor 0 prefix; consumers of minor 0 must stop before that appended field.
 */

#define FFXIV_DATA_NAMESPACE "game.ffxiv.data"
#define FFXIV_DATA_NAMESPACE_BYTES "game.ffxiv.data"
#define FFXIV_DATA_MAJOR UINT32_C(1)
#define FFXIV_DATA_MINOR UINT32_C(2)
#define FFXIV_DATA_MAX_OUTPUT_BYTES UINT64_C(8388608)
/* v1.2: physical ordinals remain intact. Derived semantic fields occupy the
 * high-bit namespace and carry this flag on both descriptor and value. */
#define AN_FFXIV_FIELD_DERIVED UINT32_C(1)
#define AN_FFXIV_DERIVED_ORDINAL_BASE UINT32_C(0x80000000)

#define AN_FFXIV_VALUE_BOOL UINT32_C(1)
#define AN_FFXIV_VALUE_SIGNED8 UINT32_C(2)
#define AN_FFXIV_VALUE_SIGNED16 UINT32_C(3)
#define AN_FFXIV_VALUE_SIGNED32 UINT32_C(4)
#define AN_FFXIV_VALUE_SIGNED64 UINT32_C(5)
#define AN_FFXIV_VALUE_UNSIGNED8 UINT32_C(6)
#define AN_FFXIV_VALUE_UNSIGNED16 UINT32_C(7)
#define AN_FFXIV_VALUE_UNSIGNED32 UINT32_C(8)
#define AN_FFXIV_VALUE_UNSIGNED64 UINT32_C(9)
#define AN_FFXIV_VALUE_F32_BITS UINT32_C(10)
#define AN_FFXIV_VALUE_SESTRING_BYTES UINT32_C(11)

/** A default row has no subrow key. */
#define AN_FFXIV_NO_SUBROW UINT32_MAX
#define AN_FFXIV_ROW_KEY_HAS_SUBROW UINT32_C(1)

typedef struct AnFfxivDataMetadataV1 {
    uint64_t generation;
    uint32_t schema_major;
    uint32_t schema_minor;
    uint32_t flags;
    uint32_t reserved;
    uint32_t sheet_count;
    uint64_t schema_id_offset;
    uint64_t schema_id_len;
    uint64_t data_revision_offset;
    uint64_t data_revision_len;
    uint64_t profile_id_offset;
    uint64_t profile_id_len;
} AnFfxivDataMetadataV1;

typedef struct AnFfxivSheetNameV1 {
    uint64_t name_offset;
    uint64_t name_len;
} AnFfxivSheetNameV1;

/** EXH page row-id range for one requested sheet. */
typedef struct AnFfxivSheetPageV1 {
    uint32_t page_start;
    uint32_t page_count;
} AnFfxivSheetPageV1;

typedef struct AnFfxivFieldDescriptorV1 {
    uint32_t ordinal;
    uint32_t value_kind;
    uint32_t flags;
    uint32_t reserved;
    uint64_t name_offset;
    uint64_t name_len;
} AnFfxivFieldDescriptorV1;

typedef struct AnFfxivRowKeyV1 {
    uint32_t row_id;
    uint32_t subrow_id;
    uint32_t flags;
    uint32_t reserved;
} AnFfxivRowKeyV1;

typedef struct AnFfxivFieldValueV1 {
    uint32_t ordinal;
    uint32_t value_kind;
    uint32_t flags;
    uint32_t reserved;
    uint64_t value_u64;
    uint64_t bytes_offset;
    uint64_t bytes_len;
} AnFfxivFieldValueV1;

typedef AnStatus (AN_CALL *AnFfxivDataMetadataFn)(
    void *session_context,
    uint64_t expected_generation,
    AnFfxivDataMetadataV1 *out_metadata,
    uint32_t out_metadata_capacity,
    uint8_t *out_bytes,
    uint64_t out_bytes_capacity,
    uint32_t *out_metadata_count,
    uint64_t *out_bytes_required);

typedef AnStatus (AN_CALL *AnFfxivDataSheetNamesFn)(
    void *session_context,
    uint64_t expected_generation,
    uint32_t page,
    uint32_t page_limit,
    AnFfxivSheetNameV1 *out_names,
    uint32_t out_names_capacity,
    uint8_t *out_bytes,
    uint64_t out_bytes_capacity,
    uint32_t *out_name_count,
    uint64_t *out_bytes_required);

typedef AnStatus (AN_CALL *AnFfxivDataFieldDescriptorsFn)(
    void *session_context,
    uint64_t expected_generation,
    AnStr sheet,
    AnFfxivFieldDescriptorV1 *out_fields,
    uint32_t out_fields_capacity,
    uint8_t *out_bytes,
    uint64_t out_bytes_capacity,
    uint32_t *out_field_count,
    uint64_t *out_bytes_required);

typedef AnStatus (AN_CALL *AnFfxivDataRowKeysFn)(
    void *session_context,
    uint64_t expected_generation,
    AnStr sheet,
    uint32_t language,
    uint32_t page,
    uint32_t key_offset,
    uint32_t page_limit,
    AnFfxivRowKeyV1 *out_keys,
    uint32_t out_keys_capacity,
    uint32_t *out_key_count);

typedef AnStatus (AN_CALL *AnFfxivDataRowValuesFn)(
    void *session_context,
    uint64_t expected_generation,
    AnStr sheet,
    uint32_t language,
    uint32_t row_id,
    uint32_t subrow_id,
    AnFfxivFieldValueV1 *out_values,
    uint32_t out_values_capacity,
    uint8_t *out_bytes,
    uint64_t out_bytes_capacity,
    uint32_t *out_value_count,
    uint64_t *out_bytes_required);

/**
 * Return a stateless page slice and the complete ascending u8 language list
 * for one UTF-8 sheet.  On a probe or insufficient capacity, only the three
 * required/count outputs are written; records and language bytes are untouched.
 */
typedef AnStatus (AN_CALL *AnFfxivDataSheetInfoFn)(
    void *session_context,
    uint64_t expected_generation,
    AnStr sheet,
    uint32_t page_offset,
    uint32_t page_limit,
    AnFfxivSheetPageV1 *out_pages,
    uint32_t out_pages_capacity,
    uint8_t *out_languages,
    uint32_t out_languages_capacity,
    uint32_t *out_page_count,
    uint32_t *out_language_count,
    uint32_t *out_total_page_count);

typedef struct AnFfxivDataV1 {
    AnHeader header;
    AnFfxivDataMetadataFn metadata;
    AnFfxivDataSheetNamesFn sheet_names;
    AnFfxivDataFieldDescriptorsFn field_descriptors;
    AnFfxivDataRowKeysFn row_keys;
    AnFfxivDataRowValuesFn row_values;
    AnFfxivDataSheetInfoFn sheet_info;
} AnFfxivDataV1;

#ifdef __cplusplus
}
#endif

#endif /* ANDROMEDA_FFXIV_DATA_H */
