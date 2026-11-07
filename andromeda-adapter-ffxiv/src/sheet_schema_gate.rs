//! Requested-sheet compatibility checks for generated Excel descriptors.
//!
//! The generated catalog describes source-level physical ordinals. It is
//! deliberately paired with the EXH that is actually requested at runtime;
//! no EXH signature is synthesized or trusted independently of its columns.

use ironworks::file::exh::{ColumnDefinition, ColumnKind, ExcelHeader, SheetKind};

use crate::sheet_families::SheetFamily;
use crate::sheet_schema::{self, PrimitiveFamily, SheetFieldDescriptor};

/// The generated catalog identity used by the data-local admission record.
pub(crate) const GENERATED_SCHEMA_INPUT_MANIFEST_SHA256: &str = sheet_schema::INPUT_MANIFEST_SHA256;

#[cfg(test)]
pub(crate) fn validate_sheet(sheet: &str, header: &ExcelHeader) -> Result<(), String> {
  validate_sheet_for(SheetFamily::Pinned, sheet, header)
}

pub(crate) fn validate_sheet_for(family: SheetFamily, sheet: &str, header: &ExcelHeader) -> Result<(), String> {
  if family == SheetFamily::Pinned {
    validate_manifest_binding()?;
  }
  family.validate_physical(sheet, header)?;

  let columns = header.columns();
  let mut descriptors: Vec<Option<&SheetFieldDescriptor>> = vec![None; columns.len()];
  let mut descriptor_count = 0usize;
  for descriptor in family.descriptors().filter(|descriptor| descriptor.sheet == sheet) {
    let ordinal = usize::try_from(descriptor.ordinal).map_err(|_| "descriptor ordinal overflow".to_owned())?;
    let Some(slot) = descriptors.get_mut(ordinal) else {
      return Err(format!(
        "{sheet}: schema incompatible: descriptor ordinal {ordinal} exceeds EXH column count {}",
        columns.len()
      ));
    };
    if slot.replace(descriptor).is_some() {
      return Err(format!(
        "{sheet}: schema incompatible: duplicate generated descriptor ordinal {ordinal}"
      ));
    }
    descriptor_count = descriptor_count
      .checked_add(1)
      .ok_or_else(|| "descriptor count overflow".to_owned())?;
  }

  if descriptor_count == 0 {
    return Err(format!("{sheet}: schema incompatible: no generated schema descriptor"));
  }
  if descriptor_count != columns.len() {
    return Err(format!(
      "{sheet}: schema incompatible: generated descriptor count {descriptor_count} != EXH column count {}",
      columns.len()
    ));
  }

  for (ordinal, (column, descriptor)) in columns.iter().zip(descriptors.into_iter()).enumerate() {
    let descriptor = descriptor
      .ok_or_else(|| format!("{sheet}: schema incompatible: missing generated descriptor ordinal {ordinal}"))?;
    validate_column(sheet, ordinal, column, descriptor, header.row_size())?;
  }

  if matches!(header.kind(), SheetKind::Subrows) &&
    columns.iter().any(|column| matches!(column.kind(), ColumnKind::String))
  {
    return Err(format!(
      "{sheet}: schema incompatible: subrow EXH contains string columns"
    ));
  }
  Ok(())
}

/// Check a copied EXD row span before it is retained by the reader.
pub(crate) fn validate_row_body(header: &ExcelHeader, row: &[u8]) -> Result<(), String> {
  let row_size = usize::from(header.row_size());
  if row.len() < row_size {
    return Err(format!(
      "schema incompatible: EXD row body is shorter than fixed row size {row_size}"
    ));
  }

  for column in header.columns() {
    if !matches!(column.kind(), ColumnKind::String) {
      continue;
    }
    let field_offset = usize::from(column.offset());
    let field_end = field_offset
      .checked_add(4)
      .ok_or_else(|| "schema incompatible: string field offset overflow".to_owned())?;
    let field = row
      .get(field_offset..field_end)
      .ok_or_else(|| "schema incompatible: string field is outside fixed row span".to_owned())?;
    let string_offset = usize::try_from(u32::from_be_bytes(field.try_into().unwrap()))
      .map_err(|_| "schema incompatible: string offset overflow".to_owned())?;
    let start = row_size
      .checked_add(string_offset)
      .ok_or_else(|| "schema incompatible: string offset exceeds row span".to_owned())?;
    let tail = row
      .get(start..)
      .ok_or_else(|| "schema incompatible: string offset is outside EXD row span".to_owned())?;
    if !tail.contains(&0) {
      return Err("schema incompatible: string field has no terminator in EXD row span".to_owned());
    }
  }
  Ok(())
}

fn validate_manifest_binding() -> Result<(), String> {
  if GENERATED_SCHEMA_INPUT_MANIFEST_SHA256 != crate::sheet_admission::GENERATED_SCHEMA_INPUT_MANIFEST_SHA256 {
    return Err("schema incompatible: generated catalog is not bound to B2 admission manifest".to_owned());
  }
  Ok(())
}

fn validate_column(
  sheet: &str,
  ordinal: usize,
  column: &ColumnDefinition,
  descriptor: &SheetFieldDescriptor,
  row_size: u16
) -> Result<(), String> {
  let expected_kind = descriptor.primitive;
  let actual_kind = column.kind();
  let type_matches = match expected_kind {
    PrimitiveFamily::Bool => matches!(
      actual_kind,
      ColumnKind::Bool |
        ColumnKind::PackedBool0 |
        ColumnKind::PackedBool1 |
        ColumnKind::PackedBool2 |
        ColumnKind::PackedBool3 |
        ColumnKind::PackedBool4 |
        ColumnKind::PackedBool5 |
        ColumnKind::PackedBool6 |
        ColumnKind::PackedBool7
    ),
    PrimitiveFamily::I8 => matches!(actual_kind, ColumnKind::Int8),
    PrimitiveFamily::I16 => matches!(actual_kind, ColumnKind::Int16),
    PrimitiveFamily::I32 => matches!(actual_kind, ColumnKind::Int32),
    PrimitiveFamily::I64 => matches!(actual_kind, ColumnKind::Int64),
    PrimitiveFamily::U8 => matches!(actual_kind, ColumnKind::UInt8),
    PrimitiveFamily::U16 => matches!(actual_kind, ColumnKind::UInt16),
    PrimitiveFamily::U32 => matches!(actual_kind, ColumnKind::UInt32),
    PrimitiveFamily::U64 => matches!(actual_kind, ColumnKind::UInt64),
    PrimitiveFamily::F32 => matches!(actual_kind, ColumnKind::Float32),
    PrimitiveFamily::String => matches!(actual_kind, ColumnKind::String)
  };
  if !type_matches {
    return Err(format!(
      "{sheet}: schema incompatible: ordinal {ordinal} ({}) expected {:?}, EXH kind {:?}",
      descriptor.path, expected_kind, actual_kind
    ));
  }

  let width = column_width(actual_kind);
  let start = usize::from(column.offset());
  let end = start
    .checked_add(width)
    .ok_or_else(|| format!("{sheet}: schema incompatible: ordinal {ordinal} offset overflow"))?;
  if end > usize::from(row_size) {
    return Err(format!(
      "{sheet}: schema incompatible: ordinal {ordinal} offset {start} width {width} exceeds fixed row size {row_size}"
    ));
  }
  Ok(())
}

fn column_width(kind: ColumnKind) -> usize {
  match kind {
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
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use ironworks::file::File;

  fn addon_header(kind: u16, offset: u16) -> ExcelHeader {
    let mut bytes = vec![0u8; 44];
    bytes[..4].copy_from_slice(b"EXHF");
    bytes[4..6].copy_from_slice(&1u16.to_be_bytes());
    bytes[6..8].copy_from_slice(&4u16.to_be_bytes());
    bytes[8..10].copy_from_slice(&1u16.to_be_bytes());
    bytes[10..12].copy_from_slice(&0u16.to_be_bytes());
    bytes[12..14].copy_from_slice(&0u16.to_be_bytes());
    bytes[17] = 1;
    bytes[32..34].copy_from_slice(&kind.to_be_bytes());
    bytes[34..36].copy_from_slice(&offset.to_be_bytes());
    ExcelHeader::read(bytes).expect("synthetic Addon EXH")
  }

  #[test]
  fn wrong_column_kind_is_schema_incompatible() {
    let error = validate_sheet("Addon", &addon_header(ColumnKind::UInt32 as u16, 0)).expect_err("wrong kind");
    assert!(error.contains("schema incompatible"));
    assert!(error.contains("expected String"), "{error}");
  }

  #[test]
  fn column_shape_outside_fixed_row_is_schema_incompatible() {
    let error = validate_sheet("Addon", &addon_header(ColumnKind::String as u16, 1)).expect_err("wrong shape");
    assert!(error.contains("schema incompatible"));
    assert!(error.contains("exceeds fixed row size"), "{error}");
  }
}
