//! Narrow, read-only Excel access for the standalone AGPL plugin.
//!
//! This module has no startup call site and performs no path discovery. A
//! future caller must provide the game `game/` directory and an explicit
//! allowlisted sheet plus row. It exposes raw EXH metadata and raw selected
//! row values only; it does not claim a versioned semantic schema and cannot
//! fabricate names, icons, or images.

#![allow(dead_code)]

use std::{
  fmt,
  panic::{AssertUnwindSafe, catch_unwind},
  path::Path
};

use physis::{
  Language, Platform, ReadableFile, WritableFile,
  excel::Field,
  exh::{ColumnDataType, EXH},
  resource::{Resource, SqPackResource, generic_read_excel_sheet, generic_read_excel_sheet_header}
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AllowlistedSheet {
  World,
  Item,
  ContentFinderCondition
}

impl AllowlistedSheet {
  fn resource_name(self) -> &'static str {
    match self {
      Self::World => "world",
      Self::Item => "item",
      Self::ContentFinderCondition => "contentfindercondition"
    }
  }

  fn from_name(name: &str) -> Result<Self, GameDataError> {
    match name {
      "World" => Ok(Self::World),
      "Item" => Ok(Self::Item),
      "ContentFinderCondition" => Ok(Self::ContentFinderCondition),
      _ => Err(GameDataError::UnsupportedSheet)
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RawColumnType {
  String,
  Bool,
  Int8,
  UInt8,
  Int16,
  UInt16,
  Int32,
  UInt32,
  Float32,
  Int64,
  UInt64,
  PackedBool
}

impl From<ColumnDataType> for RawColumnType {
  fn from(value: ColumnDataType) -> Self {
    match value {
      ColumnDataType::String => Self::String,
      ColumnDataType::Bool => Self::Bool,
      ColumnDataType::Int8 => Self::Int8,
      ColumnDataType::UInt8 => Self::UInt8,
      ColumnDataType::Int16 => Self::Int16,
      ColumnDataType::UInt16 => Self::UInt16,
      ColumnDataType::Int32 => Self::Int32,
      ColumnDataType::UInt32 => Self::UInt32,
      ColumnDataType::Float32 => Self::Float32,
      ColumnDataType::Int64 => Self::Int64,
      ColumnDataType::UInt64 => Self::UInt64,
      ColumnDataType::PackedBool0 |
      ColumnDataType::PackedBool1 |
      ColumnDataType::PackedBool2 |
      ColumnDataType::PackedBool3 |
      ColumnDataType::PackedBool4 |
      ColumnDataType::PackedBool5 |
      ColumnDataType::PackedBool6 |
      ColumnDataType::PackedBool7 => Self::PackedBool
    }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ColumnMetadata {
  ordinal: usize,
  offset: u16,
  data_type: RawColumnType
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SheetMetadata {
  sheet: AllowlistedSheet,
  row_count: u32,
  page_count: usize,
  languages: Vec<Language>,
  columns: Vec<ColumnMetadata>
}

#[derive(Clone, Debug, PartialEq)]
enum RawValue {
  String(String),
  Bool(bool),
  Int8(i8),
  UInt8(u8),
  Int16(i16),
  UInt16(u16),
  Int32(i32),
  UInt32(u32),
  Float32(f32),
  Int64(i64),
  UInt64(u64)
}

#[derive(Clone, Debug, PartialEq)]
struct RawRow {
  id: u32,
  columns: Vec<RawValue>
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum GameDataError {
  InvalidGameDirectory,
  UnsupportedSheet,
  UnsupportedLanguage,
  AmbiguousPage,
  UnavailableFile,
  RowUnavailable,
  Malformed
}

impl fmt::Display for GameDataError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::InvalidGameDirectory => "configured game directory is unavailable",
      Self::UnsupportedSheet => "sheet is not allowlisted",
      Self::UnsupportedLanguage => "requested language is not advertised by the sheet",
      Self::AmbiguousPage => "row belongs to multiple sheet pages",
      Self::UnavailableFile => "requested game-data file is unavailable",
      Self::RowUnavailable => "requested row is unavailable",
      Self::Malformed => "game-data file is malformed or unsupported"
    })
  }
}

impl std::error::Error for GameDataError {}

/// Caller-owned, read-only game-directory reader. This remains private to
/// the plugin module and has no production startup or enrichment wiring.
struct GameDataReader {
  resource: SqPackResource
}

impl GameDataReader {
  fn from_game_directory(path: &Path) -> Result<Self, GameDataError> {
    if !path.is_dir() {
      return Err(GameDataError::InvalidGameDirectory);
    }
    let path = path.to_str().ok_or(GameDataError::InvalidGameDirectory)?;
    Ok(Self {
      resource: SqPackResource::from_existing(path)
    })
  }

  fn metadata(&mut self, sheet: AllowlistedSheet) -> Result<SheetMetadata, GameDataError> {
    let header = parse_header(&mut self.resource, sheet.resource_name())?;
    Ok(metadata_from_header(sheet, &header))
  }

  fn read_row(&mut self, sheet: AllowlistedSheet, language: Language, row_id: u32) -> Result<RawRow, GameDataError> {
    read_selected_row(&mut self.resource, sheet, language, row_id)
  }
}

fn parse_header<R: Resource + ?Sized>(resource: &mut R, name: &str) -> Result<EXH, GameDataError> {
  catch_unwind(AssertUnwindSafe(|| generic_read_excel_sheet_header(resource, name)))
    .map_err(|_| GameDataError::Malformed)?
    .map_err(|_| GameDataError::UnavailableFile)
}

fn metadata_from_header(sheet: AllowlistedSheet, header: &EXH) -> SheetMetadata {
  SheetMetadata {
    sheet,
    row_count: header.header.row_count,
    page_count: header.pages.len(),
    languages: header.languages.clone(),
    columns: header
      .column_definitions
      .iter()
      .enumerate()
      .map(|(ordinal, column)| ColumnMetadata {
        ordinal,
        offset: column.offset,
        data_type: column.data_type.into()
      })
      .collect()
  }
}

fn read_selected_row<R: Resource + ?Sized>(
  resource: &mut R,
  sheet: AllowlistedSheet,
  language: Language,
  row_id: u32
) -> Result<RawRow, GameDataError> {
  let header = parse_header(resource, sheet.resource_name())?;
  if !header.languages.contains(&language) {
    return Err(GameDataError::UnsupportedLanguage);
  }

  // generic_read_excel_sheet loops over EXH.header.page_count. Narrow the
  // cloned header first so one explicit row can cause exactly one EXD read.
  // Physis 0.7.1 keeps page_count private (u16), so the bounded, checked
  // serialization/reparse below is the safe way to set it without unsafe
  // access or a second dependency.
  let selected_header =
    catch_unwind(AssertUnwindSafe(|| select_page(&header, row_id))).map_err(|_| GameDataError::Malformed)?;
  let selected_header = selected_header?;

  // Physis owns the selected EXD page decoding. Parser panics become typed
  // failures, and no semantic column name is inferred here.
  let parsed = catch_unwind(AssertUnwindSafe(|| {
    generic_read_excel_sheet(resource, &selected_header, sheet.resource_name(), language)
  }))
  .map_err(|_| GameDataError::Malformed)?
  .map_err(|_| GameDataError::UnavailableFile)?;
  let row = parsed.row(row_id).ok_or(GameDataError::RowUnavailable)?;
  Ok(raw_row(row_id, row))
}

fn select_page(header: &EXH, row_id: u32) -> Result<EXH, GameDataError> {
  let mut selected = None;
  let mut ranges = Vec::with_capacity(header.pages.len());
  for page in &header.pages {
    let end = page
      .start_id
      .checked_add(page.row_count)
      .ok_or(GameDataError::Malformed)?;
    if ranges
      .iter()
      .any(|(start, prior_end)| page.start_id < *prior_end && *start < end)
    {
      return Err(GameDataError::AmbiguousPage);
    }
    ranges.push((page.start_id, end));
    if row_id >= page.start_id && row_id < end {
      if selected.is_some() {
        return Err(GameDataError::AmbiguousPage);
      }
      selected = Some(*page);
    }
  }
  let page = selected.ok_or(GameDataError::RowUnavailable)?;

  let mut narrowed = header.clone();
  narrowed.pages = vec![page];
  let mut bytes = narrowed
    .write_to_buffer(Platform::Win32)
    .map_err(|_| GameDataError::Malformed)?;
  // EXH is big-endian and the page_count u16 follows magic, version, row
  // size, and column count: bytes 10..12 in physis 0.7.1's EXHHeader.
  if bytes.len() < 12 || &bytes[..4] != b"EXHF" {
    return Err(GameDataError::Malformed);
  }
  bytes[10..12].copy_from_slice(&1u16.to_be_bytes());
  let reparsed = EXH::from_existing(Platform::Win32, &bytes).map_err(|_| GameDataError::Malformed)?;
  if reparsed.pages.len() != 1 {
    return Err(GameDataError::Malformed);
  }
  Ok(reparsed)
}

fn raw_row(id: u32, row: &physis::excel::Row) -> RawRow {
  RawRow {
    id,
    columns: row.columns.iter().map(raw_value).collect()
  }
}

fn raw_value(field: &Field) -> RawValue {
  match field {
    Field::String(value) => RawValue::String(value.to_string()),
    Field::Bool(value) => RawValue::Bool(*value),
    Field::Int8(value) => RawValue::Int8(*value),
    Field::UInt8(value) => RawValue::UInt8(*value),
    Field::Int16(value) => RawValue::Int16(*value),
    Field::UInt16(value) => RawValue::UInt16(*value),
    Field::Int32(value) => RawValue::Int32(*value),
    Field::UInt32(value) => RawValue::UInt32(*value),
    Field::Float32(value) => RawValue::Float32(*value),
    Field::Int64(value) => RawValue::Int64(*value),
    Field::UInt64(value) => RawValue::UInt64(*value)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use physis::exh::ExcelDataPagination;
  use physis::{ByteBuffer, Platform, ReadableFile, resource::Resource};

  const EXH_BYTES: &[u8] = include_bytes!("../tests/fixtures/gcshop.exh");
  const EXD_BYTES: &[u8] = include_bytes!("../tests/fixtures/gcshop_1441792.exd");

  #[derive(Clone)]
  struct FixtureResource;

  impl Resource for FixtureResource {
    fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
      // The genuine gcshop bytes are aliased under world only to exercise the
      // allowlist/parser path. This does not prove World sheet semantics.
      match path {
        "exd/gcshop.exh" | "exd/world.exh" => Ok(EXH_BYTES.to_vec()),
        "exd/gcshop_1441792.exd" | "exd/world_1441792.exd" => Ok(EXD_BYTES.to_vec()),
        _ => Err(physis::Error::Io(std::io::Error::from(std::io::ErrorKind::NotFound)))
      }
    }

    fn exists(&mut self, path: &str) -> bool {
      matches!(
        path,
        "exd/gcshop.exh" | "exd/gcshop_1441792.exd" | "exd/world.exh" | "exd/world_1441792.exd"
      )
    }
  }

  #[derive(Clone)]
  struct TwoPageFixtureResource {
    header: Vec<u8>,
    requests: Vec<String>
  }

  impl Resource for TwoPageFixtureResource {
    fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
      self.requests.push(path.to_owned());
      match path {
        "exd/world.exh" => Ok(self.header.clone()),
        "exd/world_1441792.exd" => Ok(EXD_BYTES.to_vec()),
        _ => Err(physis::Error::Io(std::io::Error::from(std::io::ErrorKind::NotFound)))
      }
    }

    fn exists(&mut self, path: &str) -> bool {
      matches!(path, "exd/world.exh" | "exd/world_1441792.exd")
    }
  }

  fn two_page_fixture() -> TwoPageFixtureResource {
    let mut header = EXH::from_existing(Platform::Win32, EXH_BYTES).expect("fixture EXH should parse");
    let first = header.pages[0];
    let second_start = first
      .start_id
      .checked_add(first.row_count)
      .expect("fixture range should fit");
    header.pages.push(ExcelDataPagination {
      start_id: second_start,
      row_count: 1
    });
    let mut bytes = header
      .write_to_buffer(Platform::Win32)
      .expect("fixture EXH should serialize");
    bytes[10..12].copy_from_slice(&2u16.to_be_bytes());
    let reparsed = EXH::from_existing(Platform::Win32, &bytes).expect("two-page EXH should parse");
    assert_eq!(reparsed.pages.len(), 2);
    TwoPageFixtureResource {
      header: bytes,
      requests: Vec::new()
    }
  }

  fn fixture_row(language: Language) -> Result<RawRow, GameDataError> {
    let mut resource = FixtureResource;
    // Both genuine fixture files are parsed through physis' ReadableFile
    // implementations before the selected-row helper is exercised.
    EXH::from_existing(Platform::Win32, EXH_BYTES).map_err(|_| GameDataError::Malformed)?;
    physis::exd::EXD::from_existing(Platform::Win32, EXD_BYTES).map_err(|_| GameDataError::Malformed)?;
    read_selected_row(&mut resource, AllowlistedSheet::World, language, 1_441_792)
  }

  #[test]
  fn genuine_exh_exd_fixture_reads_explicit_row() {
    let row = fixture_row(Language::None).expect("genuine fixture should parse");
    assert_eq!(row.id, 1_441_792);
    assert_eq!(row.columns, vec![RawValue::Int8(0)]);
  }

  #[test]
  fn genuine_exh_metadata_is_raw_and_allowlisted() {
    let mut resource = FixtureResource;
    let header = parse_header(&mut resource, AllowlistedSheet::World.resource_name()).expect("EXH should parse");
    let metadata = metadata_from_header(AllowlistedSheet::World, &header);
    assert_eq!(metadata.sheet, AllowlistedSheet::World);
    assert_eq!(metadata.page_count, 1);
    assert_eq!(metadata.languages, vec![Language::None]);
    assert_eq!(metadata.columns.len(), 1);
  }

  #[test]
  fn selected_page_does_not_read_unavailable_second_page() {
    let mut resource = two_page_fixture();
    let row = read_selected_row(&mut resource, AllowlistedSheet::World, Language::None, 1_441_792)
      .expect("matching first page should be sufficient");
    assert_eq!(row.columns, vec![RawValue::Int8(0)]);
    assert_eq!(resource.requests, vec!["exd/world.exh", "exd/world_1441792.exd"]);
  }

  #[test]
  fn full_header_counterexample_attempts_unavailable_second_page() {
    let mut resource = two_page_fixture();
    let header = parse_header(&mut resource, "world").expect("two-page EXH should parse");
    let result = catch_unwind(AssertUnwindSafe(|| {
      generic_read_excel_sheet(&mut resource, &header, "world", Language::None)
    }));
    assert!(matches!(result, Ok(Err(_))));
    assert_eq!(resource.requests.len(), 3);
    assert!(resource.requests[2].starts_with("exd/world_"));
  }

  #[test]
  fn missing_ambiguous_and_overflow_pages_fail_closed() {
    let mut header = EXH::from_existing(Platform::Win32, EXH_BYTES).expect("fixture EXH should parse");
    let first = header.pages[0];
    assert!(matches!(select_page(&header, 1), Err(GameDataError::RowUnavailable)));
    header.pages.push(first);
    assert!(matches!(
      select_page(&header, first.start_id),
      Err(GameDataError::AmbiguousPage)
    ));
    header.pages.clear();
    header.pages.push(ExcelDataPagination {
      start_id: u32::MAX,
      row_count: 1
    });
    assert!(matches!(select_page(&header, u32::MAX), Err(GameDataError::Malformed)));
  }

  #[test]
  fn unknown_language_disables_read() {
    assert_eq!(fixture_row(Language::English), Err(GameDataError::UnsupportedLanguage));
  }

  #[test]
  fn malformed_and_unallowlisted_inputs_fail_without_panic() {
    let mut malformed = EXH_BYTES.to_vec();
    malformed[0] ^= 0xff;
    let result = catch_unwind(AssertUnwindSafe(|| {
      EXH::from_existing(Platform::Win32, &malformed).map_err(|_| GameDataError::Malformed)
    }));
    assert!(result.is_ok());
    assert!(result.unwrap().is_err());
    assert_eq!(
      AllowlistedSheet::from_name("Other"),
      Err(GameDataError::UnsupportedSheet)
    );
  }
}

#[cfg(test)]
#[path = "game_data_fixture.rs"]
pub(crate) mod game_data_fixture;

#[cfg(feature = "named-local-schema")]
#[path = "named_schema.rs"]
pub(crate) mod named_schema;
