//! Copied, session-scoped FFXIV sheet data ABI.
//!
//! The `game.ffxiv.data` publication is a versioned C table.  It is deliberately
//! independent of the generic ABI version and of the game profile, data
//! generation, and generated-schema identity reported by
//! [`AnFfxivDataMetadataV1`].
//! A provider must validate opaque `session_context` through `SessionAccess`
//! and check `expected_generation` on every
//! callback.  A call for an inactive session returns `AN_STATUS_REVOKED`; a
//! changed generation returns `AN_STATUS_STALE`; data which has not become
//! available returns `AN_STATUS_NOT_READY`.
//!
//! Every callback has an explicit output capacity probe.  The caller supplies
//! output records and, where needed, one byte buffer.  Records contain only
//! offsets and lengths into that caller-owned byte buffer; they never contain a
//! Rust or provider pointer.  On `AN_STATUS_BUFFER_TOO_SMALL`, the provider
//! writes only the required record and byte capacities and writes no output
//! records or bytes.  A successful call writes all requested output or returns
//! no success at all.  A null output pointer is valid only with a zero capacity
//! probe; required-count pointers are always required.  Lengths and offsets are
//! `u64`, and providers reject a combined copied-output request above
//! [`FFXIV_DATA_MAX_OUTPUT_BYTES`] with `AN_STATUS_UNSUPPORTED`.  The limit
//! includes fixed records and byte buffers for the call.  There is no
//! allocation-release callback: the caller owns every output buffer.
//!
//! `AnStr` inputs are borrowed for the duration of a synchronous callback and
//! must be valid UTF-8 only where the operation says so (sheet names are UTF-8;
//! encoded SeString values are not interpreted).  `language` is an adapter
//! defined numeric language identifier; unsupported languages return
//! `AN_STATUS_UNSUPPORTED`.  Missing sheets, pages, or rows return
//! `AN_STATUS_NOT_FOUND`.  Malformed arguments return
//! `AN_STATUS_INVALID_ARGUMENT`, an incompatible table/prefix returns
//! `AN_STATUS_VERSION`, and provider failures return `AN_STATUS_FAULT`.
//!
//! The row API intentionally has no row struct.  A row is identified by a
//! `(row_id, subrow_id)` key and its values are fixed-width tagged records.
//! `AN_FFXIV_VALUE_SIGNED*` values are sign-extended two's-complement bits in
//! `value_u64`; unsigned values are zero-extended, `F32_BITS` uses the low 32
//! bits, and `SESTRING_BYTES` points at raw encoded bytes in the caller's byte
//! buffer without rendering.

use andromeda_abi::{AnHeader, AnStatus, AnStr};
use core::ffi::c_void;

/// The independently negotiated interface namespace.
pub const FFXIV_DATA_NAMESPACE: &str = "game.ffxiv.data";
pub const FFXIV_DATA_NAMESPACE_BYTES: &[u8] = b"game.ffxiv.data";
pub const FFXIV_DATA_MAJOR: u32 = 1;
pub const FFXIV_DATA_MINOR: u32 = 2;

/// v1.2: adapter-derived semantic field, separate from physical EXH columns.
/// The flag is present on both its descriptor and every corresponding value.
pub const AN_FFXIV_FIELD_DERIVED: u32 = 1;
/// Derived ordinals occupy a separate namespace; physical ordinals stay intact.
pub const AN_FFXIV_DERIVED_ORDINAL_BASE: u32 = 0x8000_0000;

/// Maximum combined copied record and byte output permitted by one callback.
pub const FFXIV_DATA_MAX_OUTPUT_BYTES: u64 = 8 * 1024 * 1024;

/// A caller-selected language identifier.  The provider owns the mapping and
/// may reject values it does not support.
pub type AnFfxivLanguage = u32;

/// Fixed-width value tags used by field descriptors and row values.
pub const AN_FFXIV_VALUE_BOOL: u32 = 1;
pub const AN_FFXIV_VALUE_SIGNED8: u32 = 2;
pub const AN_FFXIV_VALUE_SIGNED16: u32 = 3;
pub const AN_FFXIV_VALUE_SIGNED32: u32 = 4;
pub const AN_FFXIV_VALUE_SIGNED64: u32 = 5;
pub const AN_FFXIV_VALUE_UNSIGNED8: u32 = 6;
pub const AN_FFXIV_VALUE_UNSIGNED16: u32 = 7;
pub const AN_FFXIV_VALUE_UNSIGNED32: u32 = 8;
pub const AN_FFXIV_VALUE_UNSIGNED64: u32 = 9;
pub const AN_FFXIV_VALUE_F32_BITS: u32 = 10;
pub const AN_FFXIV_VALUE_SESTRING_BYTES: u32 = 11;
/// A default (non-subrow) row has no subrow key.
pub const AN_FFXIV_NO_SUBROW: u32 = u32::MAX;
pub const AN_FFXIV_ROW_KEY_HAS_SUBROW: u32 = 1;

/// Metadata for the currently retained data generation.
///
/// All three spans refer to the `out_bytes` supplied to the metadata callback.
/// They are not pointers and are valid only for the output copied by that call.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivDataMetadataV1 {
  pub generation: u64,
  pub schema_major: u32,
  pub schema_minor: u32,
  pub flags: u32,
  pub reserved: u32,
  pub sheet_count: u32,
  pub schema_id_offset: u64,
  pub schema_id_len: u64,
  pub data_revision_offset: u64,
  pub data_revision_len: u64,
  pub profile_id_offset: u64,
  pub profile_id_len: u64
}

/// One deterministically paginated sheet name.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivSheetNameV1 {
  pub name_offset: u64,
  pub name_len: u64
}

/// One EXH page descriptor for a requested sheet.  `page_start` and
/// `page_count` describe the page's row-id range; the separate language output
/// is the sorted set supported by that same sheet.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivSheetPageV1 {
  pub page_start: u32,
  pub page_count: u32
}

/// One generated field descriptor. With flags == 0, `ordinal` is the physical
/// EXH ordinal. v1.2 derived fields carry `AN_FFXIV_FIELD_DERIVED` and an ordinal
/// at or above `AN_FFXIV_DERIVED_ORDINAL_BASE`. Both identities are scoped to the
/// selected schema bundle. Derived fields do not change the physical EXH.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivFieldDescriptorV1 {
  pub ordinal: u32,
  pub value_kind: u32,
  pub flags: u32,
  pub reserved: u32,
  pub name_offset: u64,
  pub name_len: u64
}

/// A row and its actual subrow key on one requested page.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnFfxivRowKeyV1 {
  pub row_id: u32,
  pub subrow_id: u32,
  pub flags: u32,
  pub reserved: u32
}

/// One copied field value for a requested `(row_id, subrow_id)`.
///
/// `value_u64` is used for all scalar kinds.  Only encoded SeString values use
/// `bytes_offset` and `bytes_len`; scalar values have both set to zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivFieldValueV1 {
  pub ordinal: u32,
  pub value_kind: u32,
  pub flags: u32,
  pub reserved: u32,
  pub value_u64: u64,
  pub bytes_offset: u64,
  pub bytes_len: u64
}

/// Metadata callback.  `out_metadata_capacity` is a record count and is
/// normally one; `out_bytes_capacity` is the capacity of `out_bytes`.
pub type AnFfxivDataMetadataFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  out_metadata: *mut AnFfxivDataMetadataV1,
  out_metadata_capacity: u32,
  out_bytes: *mut u8,
  out_bytes_capacity: u64,
  out_metadata_count: *mut u32,
  out_bytes_required: *mut u64
) -> AnStatus;

/// Return one stateless page of sorted sheet names.  `page_limit` is the
/// requested maximum number of names and is independent of output capacity.
pub type AnFfxivDataSheetNamesFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  page: u32,
  page_limit: u32,
  out_names: *mut AnFfxivSheetNameV1,
  out_names_capacity: u32,
  out_bytes: *mut u8,
  out_bytes_capacity: u64,
  out_name_count: *mut u32,
  out_bytes_required: *mut u64
) -> AnStatus;

/// Return generated descriptors for one UTF-8 sheet name.
pub type AnFfxivDataFieldDescriptorsFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  sheet: AnStr,
  out_fields: *mut AnFfxivFieldDescriptorV1,
  out_fields_capacity: u32,
  out_bytes: *mut u8,
  out_bytes_capacity: u64,
  out_field_count: *mut u32,
  out_bytes_required: *mut u64
) -> AnStatus;

/// Return actual row/subrow keys from one language-specific EXH page. `page`
/// identifies the EXH page start, and `key_offset` paginates its flattened
/// row/subrow keys in ascending order; `page_limit` bounds this call's slice.
pub type AnFfxivDataRowKeysFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  sheet: AnStr,
  language: AnFfxivLanguage,
  page: u32,
  key_offset: u32,
  page_limit: u32,
  out_keys: *mut AnFfxivRowKeyV1,
  out_keys_capacity: u32,
  out_key_count: *mut u32
) -> AnStatus;

/// Return copied values for one actual row/subrow key.  The value records are
/// keyed by generated field ordinal; no Rust or generated row type crosses the
/// boundary.
pub type AnFfxivDataRowValuesFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  sheet: AnStr,
  language: AnFfxivLanguage,
  row_id: u32,
  subrow_id: u32,
  out_values: *mut AnFfxivFieldValueV1,
  out_values_capacity: u32,
  out_bytes: *mut u8,
  out_bytes_capacity: u64,
  out_value_count: *mut u32,
  out_bytes_required: *mut u64
) -> AnStatus;

/// Return a stateless slice of EXH pages and the complete supported-language
/// list for one UTF-8 sheet. `page_offset`/`page_limit` traverse pages without
/// retaining provider state. The language IDs are copied as `u8` values in
/// deterministic ascending order. On a capacity probe or insufficient output,
/// only required counts and total page count are written; no records or bytes
/// are written.
pub type AnFfxivDataSheetInfoFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  expected_generation: u64,
  sheet: AnStr,
  page_offset: u32,
  page_limit: u32,
  out_pages: *mut AnFfxivSheetPageV1,
  out_pages_capacity: u32,
  out_languages: *mut u8,
  out_languages_capacity: u32,
  out_page_count: *mut u32,
  out_language_count: *mut u32,
  out_total_page_count: *mut u32
) -> AnStatus;

/// Versioned `game.ffxiv.data` interface table.
///
/// The `AnHeader` prefix is negotiated exactly like every other ABI table:
/// consumers must check major/minor and `struct_size` before reading callbacks.
/// Provider state is retained by the publication owner; it is not represented
/// as a Rust pointer in this table.  The table has no release operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnFfxivDataV1 {
  pub header: AnHeader,
  pub metadata: Option<AnFfxivDataMetadataFn>,
  pub sheet_names: Option<AnFfxivDataSheetNamesFn>,
  pub field_descriptors: Option<AnFfxivDataFieldDescriptorsFn>,
  pub row_keys: Option<AnFfxivDataRowKeysFn>,
  pub row_values: Option<AnFfxivDataRowValuesFn>,
  pub sheet_info: Option<AnFfxivDataSheetInfoFn>
}

impl Default for AnFfxivDataV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      metadata: None,
      sheet_names: None,
      field_descriptors: None,
      row_keys: None,
      row_values: None,
      sheet_info: None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  unsafe extern "C" fn metadata(
    _session_context: *mut c_void,
    _expected_generation: u64,
    _out_metadata: *mut AnFfxivDataMetadataV1,
    _out_metadata_capacity: u32,
    _out_bytes: *mut u8,
    _out_bytes_capacity: u64,
    _out_metadata_count: *mut u32,
    _out_bytes_required: *mut u64
  ) -> AnStatus {
    andromeda_abi::AN_STATUS_NOT_READY
  }

  unsafe extern "C" fn sheet_info(
    _session_context: *mut c_void,
    _expected_generation: u64,
    _sheet: AnStr,
    _page_offset: u32,
    _page_limit: u32,
    _out_pages: *mut AnFfxivSheetPageV1,
    _out_pages_capacity: u32,
    _out_languages: *mut u8,
    _out_languages_capacity: u32,
    _out_page_count: *mut u32,
    _out_language_count: *mut u32,
    _out_total_page_count: *mut u32
  ) -> AnStatus {
    andromeda_abi::AN_STATUS_NOT_READY
  }

  #[test]
  fn namespace_and_version_are_independent_and_table_is_c_prefix_safe() {
    assert_eq!(FFXIV_DATA_NAMESPACE, "game.ffxiv.data");
    assert_eq!(FFXIV_DATA_MAJOR, 1);
    assert_eq!(FFXIV_DATA_MINOR, 2);
    assert_eq!(AN_FFXIV_FIELD_DERIVED, 1);
    assert_eq!(AN_FFXIV_DERIVED_ORDINAL_BASE, 0x80000000);
    assert_eq!(offset_of!(AnFfxivDataV1, header), 0);
    assert_eq!(offset_of!(AnFfxivDataV1, metadata), 16);
    assert_eq!(
      (size_of::<AnFfxivDataMetadataV1>(), align_of::<AnFfxivDataMetadataV1>()),
      (80, 8)
    );
    assert_eq!(
      (size_of::<AnFfxivSheetNameV1>(), align_of::<AnFfxivSheetNameV1>()),
      (16, 8)
    );
    assert_eq!(
      (size_of::<AnFfxivSheetPageV1>(), align_of::<AnFfxivSheetPageV1>()),
      (8, 4)
    );
    assert_eq!(
      (
        size_of::<AnFfxivFieldDescriptorV1>(),
        align_of::<AnFfxivFieldDescriptorV1>()
      ),
      (32, 8)
    );
    assert_eq!((size_of::<AnFfxivRowKeyV1>(), align_of::<AnFfxivRowKeyV1>()), (16, 4));
    assert_eq!(
      (size_of::<AnFfxivFieldValueV1>(), align_of::<AnFfxivFieldValueV1>()),
      (40, 8)
    );
    assert_eq!(offset_of!(AnFfxivDataV1, sheet_info), 56);
    assert_eq!((size_of::<AnFfxivDataV1>(), align_of::<AnFfxivDataV1>()), (64, 8));
    assert_eq!(offset_of!(AnFfxivDataV1, row_values), 48);

    let table = AnFfxivDataV1 {
      header: AnHeader {
        struct_size: size_of::<AnFfxivDataV1>() as u32,
        major: FFXIV_DATA_MAJOR,
        minor: FFXIV_DATA_MINOR
      },
      metadata: Some(metadata),
      sheet_info: Some(sheet_info),
      ..AnFfxivDataV1::default()
    };
    assert_eq!(table.header.struct_size as usize, size_of::<AnFfxivDataV1>());
    assert!(table.metadata.is_some());
    assert!(table.sheet_info.is_some());
  }

  #[test]
  fn copied_records_have_offsets_not_output_pointers() {
    assert_eq!(offset_of!(AnFfxivSheetNameV1, name_offset), 0);
    assert_eq!(offset_of!(AnFfxivFieldDescriptorV1, name_offset), 16);
    assert_eq!(offset_of!(AnFfxivFieldValueV1, bytes_offset), 24);
    assert_eq!(AN_FFXIV_VALUE_BOOL, 1);
    assert_eq!(AN_FFXIV_VALUE_SIGNED64, 5);
    assert_eq!(AN_FFXIV_VALUE_UNSIGNED64, 9);
    assert_eq!(AN_FFXIV_VALUE_F32_BITS, 10);
    assert_eq!(AN_FFXIV_VALUE_SESTRING_BYTES, 11);
    assert_eq!(FFXIV_DATA_MAX_OUTPUT_BYTES, 8 * 1024 * 1024);
  }
}
/// Reviewed physical sheet schema for the recovered 2016.07.05 client.
/// This is independent of executable identity and native layout family.
pub const RECOVERED_33_SHEET_SCHEMA: &str = "a7593590045cf21cac5f8e502002aaee416ae3ace9dde1c92d166e79d946a6ca";
