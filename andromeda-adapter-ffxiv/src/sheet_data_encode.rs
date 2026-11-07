//! Conversion of an admitted EXD row into the copied data ABI records.
//!
//! This module deliberately accepts only a requested EXH and the row already
//! checked by `sheet_reader`.  It does not discover sheets, open files, or
//! interpret SeStrings.  The generated descriptor catalog is paired with the
//! requested EXH again here so that this conversion cannot accidentally be
//! used as a schema bypass.

use std::mem::size_of;

use andromeda_ffxiv_api::data_abi::{
  AN_FFXIV_DERIVED_ORDINAL_BASE, AN_FFXIV_FIELD_DERIVED, AN_FFXIV_NO_SUBROW, AN_FFXIV_ROW_KEY_HAS_SUBROW,
  AN_FFXIV_VALUE_BOOL, AN_FFXIV_VALUE_F32_BITS, AN_FFXIV_VALUE_SESTRING_BYTES, AN_FFXIV_VALUE_SIGNED8,
  AN_FFXIV_VALUE_SIGNED16, AN_FFXIV_VALUE_SIGNED32, AN_FFXIV_VALUE_SIGNED64, AN_FFXIV_VALUE_UNSIGNED8,
  AN_FFXIV_VALUE_UNSIGNED16, AN_FFXIV_VALUE_UNSIGNED32, AN_FFXIV_VALUE_UNSIGNED64, AnFfxivFieldDescriptorV1,
  AnFfxivFieldValueV1, AnFfxivRowKeyV1, FFXIV_DATA_MAX_OUTPUT_BYTES
};
use ironworks::file::exh::{ColumnDefinition, ColumnKind, ExcelHeader, SheetKind};

use crate::{sheet_reader::RowRead, sheet_schema, sheet_schema_gate};

const MAX_OUTPUT_BYTES: usize = FFXIV_DATA_MAX_OUTPUT_BYTES as usize;

#[derive(Debug)]
pub(crate) enum SheetEncodeError {
  Invalid(String),
  TooLarge
}

impl SheetEncodeError {
  fn invalid(message: impl Into<String>) -> Self {
    Self::Invalid(message.into())
  }
}

/// Descriptor records and their copied UTF-8 field names.  All offsets point
/// into `bytes`; no pointer into generated metadata crosses the ABI boundary.
#[derive(Debug)]
pub(crate) struct EncodedFieldDescriptors {
  pub(crate) fields: Vec<AnFfxivFieldDescriptorV1>,
  pub(crate) bytes: Vec<u8>
}

/// One copied row key and its fixed-width values.  String values point into
/// `bytes`, while scalar values keep their bits in `value_u64`.
#[derive(Debug)]
pub(crate) struct EncodedRowValues {
  pub(crate) key: AnFfxivRowKeyV1,
  pub(crate) values: Vec<AnFfxivFieldValueV1>,
  pub(crate) bytes: Vec<u8>
}

/// Encode the generated field names for one requested, schema-gated EXH.
pub(crate) fn encode_field_descriptors(
  family: crate::sheet_families::SheetFamily,
  sheet: &str,
  header: &ExcelHeader
) -> Result<EncodedFieldDescriptors, SheetEncodeError> {
  validate_requested_schema(family, sheet, header)?;
  let columns = header.columns();
  let mut bytes_required = 0usize;
  for ordinal in 0..columns.len() {
    let descriptor = descriptor_at(family, sheet, ordinal, columns.len())?;
    bytes_required = bytes_required
      .checked_add(descriptor.path.len())
      .ok_or(SheetEncodeError::TooLarge)?;
  }
  let projections: Vec<_> = family.projections(sheet).collect();
  for projection in &projections {
    validate_projection(projection, header)?;
    bytes_required = bytes_required
      .checked_add(projection.path.len())
      .ok_or(SheetEncodeError::TooLarge)?;
  }
  let field_count = columns
    .len()
    .checked_add(projections.len())
    .ok_or(SheetEncodeError::TooLarge)?;
  let record_bytes = field_count
    .checked_mul(size_of::<AnFfxivFieldDescriptorV1>())
    .ok_or(SheetEncodeError::TooLarge)?;
  ensure_total_output(record_bytes, bytes_required)?;

  let mut fields = Vec::with_capacity(field_count);
  let mut bytes = Vec::with_capacity(bytes_required);
  for ordinal in 0..columns.len() {
    let column = &columns[ordinal];
    let descriptor = descriptor_at(family, sheet, ordinal, columns.len())?;
    let value_kind = abi_kind(column.kind()).ok_or_else(|| SheetEncodeError::invalid("unsupported EXH column kind"))?;
    let name_offset = bytes.len();
    bytes.extend_from_slice(descriptor.path.as_bytes());
    fields.push(AnFfxivFieldDescriptorV1 {
      ordinal: descriptor.ordinal,
      value_kind,
      flags: 0,
      reserved: 0,
      name_offset: u64::try_from(name_offset).map_err(|_| SheetEncodeError::TooLarge)?,
      name_len: u64::try_from(descriptor.path.len()).map_err(|_| SheetEncodeError::TooLarge)?
    });
  }
  for projection in projections {
    let name_offset = bytes.len() as u64;
    bytes.extend_from_slice(projection.path.as_bytes());
    fields.push(AnFfxivFieldDescriptorV1 {
      ordinal: projection.ordinal,
      value_kind: projection.value_kind,
      flags: AN_FFXIV_FIELD_DERIVED,
      reserved: 0,
      name_offset,
      name_len: projection.path.len() as u64
    });
  }
  Ok(EncodedFieldDescriptors { fields, bytes })
}

/// Encode one row from the bytes copied by `RowRead`.  Validation is repeated
/// at this boundary: callers may only pass a requested EXH, and a malformed
/// field must fail before either output vector is allocated.
pub(crate) fn encode_row_values(
  family: crate::sheet_families::SheetFamily,
  sheet: &str,
  header: &ExcelHeader,
  row: &RowRead
) -> Result<EncodedRowValues, SheetEncodeError> {
  if row.sheet != sheet {
    return Err(SheetEncodeError::invalid("row sheet does not match requested EXH"));
  }
  validate_requested_schema(family, sheet, header)?;
  sheet_schema_gate::validate_row_body(header, &row.encoded).map_err(SheetEncodeError::Invalid)?;
  let key = row_key(header.kind(), row.row, row.subrow)?;
  let columns = header.columns();
  let mut bytes_required = 0usize;
  for column in columns {
    if matches!(column.kind(), ColumnKind::String) {
      let value = string_value(header, column, &row.encoded)?;
      bytes_required = bytes_required
        .checked_add(value.len())
        .ok_or(SheetEncodeError::TooLarge)?;
    }
  }
  let projections: Vec<_> = family.projections(sheet).collect();
  for projection in &projections {
    validate_projection(projection, header)?;
  }
  let field_count = columns
    .len()
    .checked_add(projections.len())
    .ok_or(SheetEncodeError::TooLarge)?;
  let record_bytes = field_count
    .checked_mul(size_of::<AnFfxivFieldValueV1>())
    .ok_or(SheetEncodeError::TooLarge)?;
  let record_bytes = record_bytes
    .checked_add(size_of::<AnFfxivRowKeyV1>())
    .ok_or(SheetEncodeError::TooLarge)?;
  ensure_total_output(record_bytes, bytes_required)?;

  let mut values = Vec::with_capacity(field_count);
  let mut bytes = Vec::with_capacity(bytes_required);
  for (ordinal, column) in columns.iter().enumerate() {
    let descriptor = descriptor_at(family, sheet, ordinal, columns.len())?;
    let value_kind = abi_kind(column.kind()).ok_or_else(|| SheetEncodeError::invalid("unsupported EXH column kind"))?;
    validate_descriptor_kind(descriptor.primitive, column.kind())?;
    let mut value = AnFfxivFieldValueV1 {
      ordinal: descriptor.ordinal,
      value_kind,
      flags: 0,
      reserved: 0,
      value_u64: 0,
      bytes_offset: 0,
      bytes_len: 0
    };
    if matches!(column.kind(), ColumnKind::String) {
      let string = string_value(header, column, &row.encoded)?;
      value.bytes_offset = u64::try_from(bytes.len()).map_err(|_| SheetEncodeError::TooLarge)?;
      value.bytes_len = u64::try_from(string.len()).map_err(|_| SheetEncodeError::TooLarge)?;
      bytes.extend_from_slice(string);
    } else {
      value.value_u64 = scalar_value(column, &row.encoded)?;
    }
    values.push(value);
  }
  for projection in projections {
    let source = scalar_value(&columns[projection.source_ordinal as usize], &row.encoded)?;
    let value = projection
      .cases
      .iter()
      .find(|(key, _)| *key == source)
      .map_or(projection.default, |(_, value)| *value);
    values.push(AnFfxivFieldValueV1 {
      ordinal: projection.ordinal,
      value_kind: projection.value_kind,
      flags: AN_FFXIV_FIELD_DERIVED,
      reserved: 0,
      value_u64: value,
      bytes_offset: 0,
      bytes_len: 0
    });
  }
  Ok(EncodedRowValues { key, values, bytes })
}

fn validate_projection(
  projection: &crate::sheet_families::ScalarProjection,
  header: &ExcelHeader
) -> Result<(), SheetEncodeError> {
  let source = header
    .columns()
    .get(projection.source_ordinal as usize)
    .ok_or_else(|| SheetEncodeError::invalid("projection source outside physical EXH"))?;
  if projection.ordinal < AN_FFXIV_DERIVED_ORDINAL_BASE ||
    abi_kind(source.kind()) != Some(projection.source_kind) ||
    projection.value_kind != AN_FFXIV_VALUE_UNSIGNED8 ||
    projection.default > 255 ||
    projection.cases.iter().any(|(_, value)| *value > 255)
  {
    return Err(SheetEncodeError::invalid("invalid compiled scalar projection"));
  }
  Ok(())
}

fn validate_requested_schema(
  family: crate::sheet_families::SheetFamily,
  sheet: &str,
  header: &ExcelHeader
) -> Result<(), SheetEncodeError> {
  sheet_schema_gate::validate_sheet_for(family, sheet, header).map_err(SheetEncodeError::Invalid)
}

fn ensure_total_output(record_bytes: usize, bytes_required: usize) -> Result<(), SheetEncodeError> {
  let total = record_bytes
    .checked_add(bytes_required)
    .ok_or(SheetEncodeError::TooLarge)?;
  if total > MAX_OUTPUT_BYTES || total > isize::MAX as usize {
    Err(SheetEncodeError::TooLarge)
  } else {
    Ok(())
  }
}

fn validate_descriptor_kind(
  primitive: sheet_schema::PrimitiveFamily,
  kind: ColumnKind
) -> Result<(), SheetEncodeError> {
  let Some(expected) = primitive_for(kind) else {
    return Err(SheetEncodeError::invalid("unsupported EXH column kind"));
  };
  if primitive == expected {
    Ok(())
  } else {
    Err(SheetEncodeError::invalid(
      "generated descriptor kind does not match EXH kind"
    ))
  }
}

fn descriptor_at(
  family: crate::sheet_families::SheetFamily,
  sheet: &str,
  ordinal: usize,
  column_count: usize
) -> Result<&'static sheet_schema::SheetFieldDescriptor, SheetEncodeError> {
  let mut found = None;
  let mut count = 0usize;
  for descriptor in family.descriptors().filter(|descriptor| descriptor.sheet == sheet) {
    count = count.checked_add(1).ok_or(SheetEncodeError::TooLarge)?;
    let descriptor_ordinal = usize::try_from(descriptor.ordinal).map_err(|_| SheetEncodeError::TooLarge)?;
    if descriptor_ordinal >= column_count {
      return Err(SheetEncodeError::invalid(
        "generated descriptor ordinal exceeds EXH columns"
      ));
    }
    if descriptor_ordinal == ordinal && found.replace(descriptor).is_some() {
      return Err(SheetEncodeError::invalid("duplicate generated descriptor ordinal"));
    }
  }
  if count != column_count {
    return Err(SheetEncodeError::invalid(
      "generated descriptor count does not match EXH columns"
    ));
  }
  found.ok_or_else(|| SheetEncodeError::invalid("missing generated descriptor ordinal"))
}

fn row_key(kind: SheetKind, row_id: u32, subrow: Option<u16>) -> Result<AnFfxivRowKeyV1, SheetEncodeError> {
  match (kind, subrow) {
    (SheetKind::Default, None) => Ok(AnFfxivRowKeyV1 {
      row_id,
      subrow_id: AN_FFXIV_NO_SUBROW,
      flags: 0,
      reserved: 0
    }),
    (SheetKind::Default, Some(_)) => Err(SheetEncodeError::invalid("default EXH row has a subrow key")),
    (SheetKind::Subrows, Some(subrow)) => Ok(AnFfxivRowKeyV1 {
      row_id,
      subrow_id: u32::from(subrow),
      flags: AN_FFXIV_ROW_KEY_HAS_SUBROW,
      reserved: 0
    }),
    (SheetKind::Subrows, None) => Err(SheetEncodeError::invalid("subrow EXH row has no subrow key")),
    (SheetKind::Unknown, _) => Err(SheetEncodeError::invalid("unknown EXH sheet kind"))
  }
}

fn scalar_value(column: &ColumnDefinition, row: &[u8]) -> Result<u64, SheetEncodeError> {
  let offset = usize::from(column.offset());
  let kind = column.kind();
  let width = column_width(kind).ok_or_else(|| SheetEncodeError::invalid("unsupported EXH column kind"))?;
  let field = row
    .get(offset..offset.checked_add(width).ok_or(SheetEncodeError::TooLarge)?)
    .ok_or_else(|| SheetEncodeError::invalid("EXD scalar field is outside row span"))?;
  let value = match kind {
    ColumnKind::Bool => u64::from(field[0] != 0),
    ColumnKind::PackedBool0 |
    ColumnKind::PackedBool1 |
    ColumnKind::PackedBool2 |
    ColumnKind::PackedBool3 |
    ColumnKind::PackedBool4 |
    ColumnKind::PackedBool5 |
    ColumnKind::PackedBool6 |
    ColumnKind::PackedBool7 => u64::from(field[0] & packed_mask(kind) != 0),
    ColumnKind::Int8 => (field[0] as i8 as i64) as u64,
    ColumnKind::Int16 => i64::from(i16::from_be_bytes(field.try_into().unwrap())) as u64,
    ColumnKind::Int32 => i64::from(i32::from_be_bytes(field.try_into().unwrap())) as u64,
    ColumnKind::Int64 => i64::from_be_bytes(field.try_into().unwrap()) as u64,
    ColumnKind::UInt8 => u64::from(field[0]),
    ColumnKind::UInt16 => u64::from(u16::from_be_bytes(field.try_into().unwrap())),
    ColumnKind::UInt32 => u64::from(u32::from_be_bytes(field.try_into().unwrap())),
    ColumnKind::UInt64 => u64::from_be_bytes(field.try_into().unwrap()),
    ColumnKind::Float32 => u64::from(u32::from_be_bytes(field.try_into().unwrap())),
    ColumnKind::String => return Err(SheetEncodeError::invalid("string is not a scalar field"))
  };
  Ok(value)
}

fn string_value<'a>(
  header: &ExcelHeader,
  column: &ColumnDefinition,
  row: &'a [u8]
) -> Result<&'a [u8], SheetEncodeError> {
  let offset = usize::from(column.offset());
  let field = row
    .get(offset..offset.checked_add(4).ok_or(SheetEncodeError::TooLarge)?)
    .ok_or_else(|| SheetEncodeError::invalid("EXD string offset is outside row span"))?;
  let string_offset =
    usize::try_from(u32::from_be_bytes(field.try_into().unwrap())).map_err(|_| SheetEncodeError::TooLarge)?;
  let start = usize::from(header.row_size())
    .checked_add(string_offset)
    .ok_or(SheetEncodeError::TooLarge)?;
  let tail = row
    .get(start..)
    .ok_or_else(|| SheetEncodeError::invalid("EXD string offset is outside row span"))?;
  let end = tail
    .iter()
    .position(|byte| *byte == 0)
    .ok_or_else(|| SheetEncodeError::invalid("EXD SeString is not terminated"))?;
  Ok(&tail[..end])
}

fn column_width(kind: ColumnKind) -> Option<usize> {
  Some(match kind {
    ColumnKind::String => 4,
    ColumnKind::Bool |
    ColumnKind::Int8 |
    ColumnKind::UInt8 |
    ColumnKind::PackedBool0 |
    ColumnKind::PackedBool1 |
    ColumnKind::PackedBool2 |
    ColumnKind::PackedBool3 |
    ColumnKind::PackedBool4 |
    ColumnKind::PackedBool5 |
    ColumnKind::PackedBool6 |
    ColumnKind::PackedBool7 => 1,
    ColumnKind::Int16 | ColumnKind::UInt16 => 2,
    ColumnKind::Int32 | ColumnKind::UInt32 | ColumnKind::Float32 => 4,
    ColumnKind::Int64 | ColumnKind::UInt64 => 8
  })
}

fn packed_mask(kind: ColumnKind) -> u8 {
  match kind {
    ColumnKind::PackedBool0 => 1,
    ColumnKind::PackedBool1 => 1 << 1,
    ColumnKind::PackedBool2 => 1 << 2,
    ColumnKind::PackedBool3 => 1 << 3,
    ColumnKind::PackedBool4 => 1 << 4,
    ColumnKind::PackedBool5 => 1 << 5,
    ColumnKind::PackedBool6 => 1 << 6,
    ColumnKind::PackedBool7 => 1 << 7,
    _ => 0
  }
}

fn abi_kind(kind: ColumnKind) -> Option<u32> {
  Some(match kind {
    ColumnKind::Bool |
    ColumnKind::PackedBool0 |
    ColumnKind::PackedBool1 |
    ColumnKind::PackedBool2 |
    ColumnKind::PackedBool3 |
    ColumnKind::PackedBool4 |
    ColumnKind::PackedBool5 |
    ColumnKind::PackedBool6 |
    ColumnKind::PackedBool7 => AN_FFXIV_VALUE_BOOL,
    ColumnKind::Int8 => AN_FFXIV_VALUE_SIGNED8,
    ColumnKind::Int16 => AN_FFXIV_VALUE_SIGNED16,
    ColumnKind::Int32 => AN_FFXIV_VALUE_SIGNED32,
    ColumnKind::Int64 => AN_FFXIV_VALUE_SIGNED64,
    ColumnKind::UInt8 => AN_FFXIV_VALUE_UNSIGNED8,
    ColumnKind::UInt16 => AN_FFXIV_VALUE_UNSIGNED16,
    ColumnKind::UInt32 => AN_FFXIV_VALUE_UNSIGNED32,
    ColumnKind::UInt64 => AN_FFXIV_VALUE_UNSIGNED64,
    ColumnKind::Float32 => AN_FFXIV_VALUE_F32_BITS,
    ColumnKind::String => AN_FFXIV_VALUE_SESTRING_BYTES
  })
}

fn primitive_for(kind: ColumnKind) -> Option<sheet_schema::PrimitiveFamily> {
  Some(match kind {
    ColumnKind::Bool |
    ColumnKind::PackedBool0 |
    ColumnKind::PackedBool1 |
    ColumnKind::PackedBool2 |
    ColumnKind::PackedBool3 |
    ColumnKind::PackedBool4 |
    ColumnKind::PackedBool5 |
    ColumnKind::PackedBool6 |
    ColumnKind::PackedBool7 => sheet_schema::PrimitiveFamily::Bool,
    ColumnKind::Int8 => sheet_schema::PrimitiveFamily::I8,
    ColumnKind::Int16 => sheet_schema::PrimitiveFamily::I16,
    ColumnKind::Int32 => sheet_schema::PrimitiveFamily::I32,
    ColumnKind::Int64 => sheet_schema::PrimitiveFamily::I64,
    ColumnKind::UInt8 => sheet_schema::PrimitiveFamily::U8,
    ColumnKind::UInt16 => sheet_schema::PrimitiveFamily::U16,
    ColumnKind::UInt32 => sheet_schema::PrimitiveFamily::U32,
    ColumnKind::UInt64 => sheet_schema::PrimitiveFamily::U64,
    ColumnKind::Float32 => sheet_schema::PrimitiveFamily::F32,
    ColumnKind::String => sheet_schema::PrimitiveFamily::String
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use ironworks::file::File;

  fn string_header() -> ExcelHeader {
    let mut bytes = vec![0u8; 44];
    bytes[..4].copy_from_slice(b"EXHF");
    bytes[4..6].copy_from_slice(&1u16.to_be_bytes());
    bytes[6..8].copy_from_slice(&4u16.to_be_bytes());
    bytes[8..10].copy_from_slice(&1u16.to_be_bytes());
    bytes[10..12].copy_from_slice(&0u16.to_be_bytes());
    bytes[12..14].copy_from_slice(&0u16.to_be_bytes());
    bytes[17] = SheetKind::Default as u8;
    bytes[32..34].copy_from_slice(&(ColumnKind::String as u16).to_be_bytes());
    ExcelHeader::read(bytes).expect("synthetic string EXH")
  }

  #[test]
  fn wrong_descriptor_kind_is_rejected_before_encoding() {
    let error = validate_descriptor_kind(sheet_schema::PrimitiveFamily::String, ColumnKind::UInt32)
      .expect_err("deliberate descriptor/EXH kind mismatch");
    assert!(matches!(error, SheetEncodeError::Invalid(_)));
  }

  #[test]
  fn malformed_string_offset_is_rejected_without_output() {
    let header = string_header();
    let column = header.columns().first().expect("string column");
    let row = [0u8, 0, 0, 8, 1, 2, 3, 0];
    let error = string_value(&header, column, &row).expect_err("out-of-bounds string offset");
    assert!(matches!(error, SheetEncodeError::Invalid(_)));
  }

  #[test]
  fn total_output_cap_is_checked_before_output_allocation() {
    assert!(ensure_total_output(MAX_OUTPUT_BYTES, 0).is_ok());
    assert!(ensure_total_output(MAX_OUTPUT_BYTES - 1, 1).is_ok());
    let error = ensure_total_output(MAX_OUTPUT_BYTES - 1, 2).expect_err("deliberate records-plus-bytes cap breach");
    assert!(matches!(error, SheetEncodeError::TooLarge));
  }

  // This is an on-demand product-path check, not a fixture campaign.  The
  // approved Wine root is supplied externally and the test remains ignored by
  // default, like the retained reader's existing product checks.
  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_rows_encode_world_addon_and_map_marker() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = crate::sheet_reader::OnDemandSheetReader::open_for_wine_fixture(
      std::path::Path::new(&root),
      1,
      "2026.10.16.0000.0000"
    )
    .expect("retained installed reader");

    let world_header = reader.read_header("World").expect("World EXH");
    let world_row = reader.read_row("World", 0, 21, None).expect("World row 21");
    let world = encode_row_values(
      crate::sheet_families::SheetFamily::Pinned,
      "World",
      &world_header,
      &world_row
    )
    .expect("encoded World row");
    let world_name = world
      .values
      .iter()
      .find(|value| value.ordinal == 1)
      .expect("World.Name value");
    let world_bytes =
      &world.bytes[world_name.bytes_offset as usize..(world_name.bytes_offset + world_name.bytes_len) as usize];
    assert_eq!(world_bytes, b"Ravana");
    assert_eq!(
      reader
        .stock_string_field_for_test("World", 0, 21, 1)
        .expect("stock World.Name"),
      "Ravana"
    );
    assert_eq!(world.key.subrow_id, AN_FFXIV_NO_SUBROW);

    let addon_header = reader.read_header("Addon").expect("Addon EXH");
    let addon_row = reader.read_row("Addon", 2, 1, None).expect("Addon English1 row 1");
    let addon = encode_row_values(
      crate::sheet_families::SheetFamily::Pinned,
      "Addon",
      &addon_header,
      &addon_row
    )
    .expect("encoded Addon row");
    let addon_value = addon.values.first().expect("Addon text value");
    let addon_bytes =
      &addon.bytes[addon_value.bytes_offset as usize..(addon_value.bytes_offset + addon_value.bytes_len) as usize];
    let addon_stock = reader
      .stock_string_field_for_test("Addon", 2, 1, 0)
      .expect("stock Addon text");
    assert!(!addon_bytes.is_empty());
    assert_eq!(std::str::from_utf8(addon_bytes).expect("Addon UTF-8"), addon_stock);

    let map_header = reader.read_header("MapMarker").expect("MapMarker EXH");
    let language = map_header
      .languages()
      .iter()
      .copied()
      .min()
      .expect("MapMarker language");
    let map_row = reader
      .read_row("MapMarker", language, 2, Some(0))
      .expect("MapMarker subrow");
    let map = encode_row_values(
      crate::sheet_families::SheetFamily::Pinned,
      "MapMarker",
      &map_header,
      &map_row
    )
    .expect("encoded MapMarker subrow");
    assert_eq!(map.key.row_id, 2);
    assert_eq!(map.key.subrow_id, 0);
    assert!(!map.values.is_empty());
    println!("C2A_ENCODER_POSITIVE world=Ravana addon=true map_marker=true");
  }
}
