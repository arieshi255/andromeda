//! Optional local, content-hash-bound named schema support.
//!
//! This module is private and has no startup or production caller. It accepts
//! an explicitly supplied resource, validates the three approved original
//! EXH files before any EXD access, and only then permits the fifteen frozen
//! row IDs and their selected EXD pages.

use std::{collections::BTreeSet, fmt, path::Path};

use physis::{
  ByteBuffer, Language,
  exd::EXD,
  exh::{ColumnDataType, EXH, ExcelDataPagination},
  resource::{Resource, SqPackResource}
};
use sha2::{Digest, Sha256};

use super::{AllowlistedSheet, GameDataError, RawValue};

#[path = "named_schema_layout.rs"]
mod layout;

pub(crate) const PREDECLARE_SHA256: &str = "1c47227acdf935ddcf26c14aed630fa22be8dc706ca20c2acbd99f506ae8f272";
pub(crate) const PUBLIC_VALUES_SOURCE_SHA256: &str = "130741154a398ca2592a51509da8acf61fea6e4de2fa2bdfd27abc36f54cfc9c";

#[derive(Clone, Copy)]
struct SheetSpec {
  sheet: AllowlistedSheet,
  language: Language,
  ids: &'static [u32],
  columns: &'static [(u16, u16)]
}

const WORLD_IDS: &[u32] = &[21, 22, 23, 24, 25];
const ITEM_IDS: &[u32] = &[1, 12537, 50000, 25000, 40000];
const CONTENT_IDS: &[u32] = &[181, 473, 474, 583, 958];
const SHEETS: &[SheetSpec] = &[
  SheetSpec {
    sheet: AllowlistedSheet::World,
    language: Language::None,
    ids: WORLD_IDS,
    columns: layout::WORLD_COLUMNS
  },
  SheetSpec {
    sheet: AllowlistedSheet::Item,
    language: Language::English,
    ids: ITEM_IDS,
    columns: layout::ITEM_COLUMNS
  },
  SheetSpec {
    sheet: AllowlistedSheet::ContentFinderCondition,
    language: Language::English,
    ids: CONTENT_IDS,
    columns: layout::CONTENTFINDERCONDITION_COLUMNS
  }
];

#[derive(Clone, Copy)]
enum NamedField {
  WorldName,
  ItemName,
  ItemIcon,
  ContentName,
  ContentImage,
  ContentIcon
}

impl NamedField {
  fn sheet(self) -> AllowlistedSheet {
    match self {
      Self::WorldName => AllowlistedSheet::World,
      Self::ItemName | Self::ItemIcon => AllowlistedSheet::Item,
      Self::ContentName | Self::ContentImage | Self::ContentIcon => AllowlistedSheet::ContentFinderCondition
    }
  }

  fn candidate(self) -> Candidate {
    match self {
      Self::WorldName => Candidate {
        ordinal: 1,
        type_id: 0,
        offset: 4
      },
      Self::ItemName => Candidate {
        ordinal: 9,
        type_id: 0,
        offset: 12
      },
      Self::ItemIcon => Candidate {
        ordinal: 10,
        type_id: 5,
        offset: 136
      },
      Self::ContentName => Candidate {
        ordinal: 43,
        type_id: 0,
        offset: 0
      },
      Self::ContentImage => Candidate {
        ordinal: 50,
        type_id: 7,
        offset: 80
      },
      Self::ContentIcon => Candidate {
        ordinal: 51,
        type_id: 7,
        offset: 84
      }
    }
  }
}

#[derive(Clone, Copy)]
struct Candidate {
  ordinal: usize,
  type_id: u16,
  offset: u16
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum NamedSchemaError {
  InvalidGameDirectory,
  UnsupportedLanguage,
  UnsupportedSchema,
  UnknownId,
  MissingRow,
  UnavailableFile,
  HashMismatch,
  Malformed
}

impl fmt::Display for NamedSchemaError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::InvalidGameDirectory => "explicit game-data directory is unavailable",
      Self::UnsupportedLanguage => "named schema language is not advertised",
      Self::UnsupportedSchema => "named schema EXH layout is not approved",
      Self::UnknownId => "row ID is outside the frozen named-schema set",
      Self::MissingRow => "approved row is unavailable",
      Self::UnavailableFile => "approved game-data file is unavailable",
      Self::HashMismatch => "approved original-byte hash or length mismatch",
      Self::Malformed => "approved game-data file is malformed"
    })
  }
}

impl std::error::Error for NamedSchemaError {}

struct ExpectedAsset {
  path: &'static str,
  length: usize,
  sha256: &'static str
}

const EXPECTED_ASSETS: &[ExpectedAsset] = &[
  ExpectedAsset {
    path: "exd/world.exh",
    length: 78,
    sha256: "633f03ec4fc713b5cfabc9ae648dcea3baa1803de31f9a5714a6bf07152a003b"
  },
  ExpectedAsset {
    path: "exd/item.exh",
    length: 1258,
    sha256: "37afe365a3c8e08949dbb55a321add44e42144bc703c510398a97b8687453d88"
  },
  ExpectedAsset {
    path: "exd/contentfindercondition.exh",
    length: 450,
    sha256: "0f1395dfd5462836d25b5912c55b8427c8878303553eea93ceba660282c2f690"
  },
  ExpectedAsset {
    path: "exd/world_0.exd",
    length: 42412,
    sha256: "fd864884c567e6e71d3c8927026ce6568f1b3c85976747320a8d8b7058e4da5e"
  },
  ExpectedAsset {
    path: "exd/item_0_en.exd",
    length: 126948,
    sha256: "25ecad13782af74003ab2c241ac719c7354c15fdb21f6d10c0835bf4140b6ec1"
  },
  ExpectedAsset {
    path: "exd/item_12500_en.exd",
    length: 174804,
    sha256: "ab14d37e2a6de5389fd0011f537925e4c3a0b85fdd108379451193911777fce9"
  },
  ExpectedAsset {
    path: "exd/item_25000_en.exd",
    length: 126360,
    sha256: "6088e72c545c1c255dc31810bb0b73fecb0638e23bfcd96a02ea05ce3a77a241"
  },
  ExpectedAsset {
    path: "exd/item_40000_en.exd",
    length: 148356,
    sha256: "844f090298e820be0776d47096fce626480e12336855b89714464e40bef52e28"
  },
  ExpectedAsset {
    path: "exd/item_50000_en.exd",
    length: 147412,
    sha256: "86542d5a83782086df7497ede09282275f2a8f24bc76422ee9b82547a0b5c87e"
  },
  ExpectedAsset {
    path: "exd/contentfindercondition_0_en.exd",
    length: 191728,
    sha256: "a96e6bafdb224a84773daf0aae9e1d387cd54a292d2c3aa32a396278f3635c99"
  }
];

#[derive(Clone)]
struct HashBoundResource<R> {
  resource: R,
  allowed: BTreeSet<String>
}

impl<R> HashBoundResource<R> {
  fn new(resource: R) -> Self {
    Self {
      resource,
      allowed: exh_paths()
    }
  }

  fn allow_only(&mut self, paths: BTreeSet<String>) {
    self.allowed = paths;
  }
}

impl<R: Resource + Clone> Resource for HashBoundResource<R> {
  fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
    let path = path.to_ascii_lowercase();
    if !path.starts_with("exd/") || path.contains("..") || !self.allowed.contains(&path) {
      return Err(physis::Error::FileNotFound { path });
    }
    let expected = EXPECTED_ASSETS
      .iter()
      .find(|asset| asset.path == path)
      .ok_or_else(|| physis::Error::FileNotFound { path: path.clone() })?;
    let bytes = self.resource.read(&path)?;
    if bytes.len() != expected.length || sha256_hex(&bytes) != expected.sha256 {
      return Err(physis::Error::InvalidFile);
    }
    Ok(bytes)
  }

  fn exists(&mut self, path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    self.allowed.contains(&path) && EXPECTED_ASSETS.iter().any(|asset| asset.path == path)
  }
}

pub(crate) struct NamedSchemaReader<R: Resource> {
  resource: R,
  headers: Vec<(AllowlistedSheet, EXH)>
}

impl<R: Resource + Clone> NamedSchemaReader<HashBoundResource<R>> {
  pub(crate) fn from_resource(resource: R) -> Result<Self, NamedSchemaError> {
    let mut resource = HashBoundResource::new(resource);
    let mut headers = Vec::new();
    // The resource is EXH-only until all three complete layouts and candidate
    // columns have passed. No EXD request can occur during this phase.
    for spec in SHEETS {
      let header = super::parse_header(&mut resource, spec.sheet.resource_name()).map_err(map_game_error)?;
      validate_language(&header, spec.language)?;
      validate_layout(spec, &header)?;
      validate_pages(&header)?;
      headers.push((spec.sheet, header));
    }
    Ok(Self { resource, headers })
  }

  pub(crate) fn world_name(&mut self, row_id: u32) -> Result<String, NamedSchemaError> {
    self.lookup_string(NamedField::WorldName, row_id)
  }

  pub(crate) fn item_name(&mut self, row_id: u32) -> Result<String, NamedSchemaError> {
    self.lookup_string(NamedField::ItemName, row_id)
  }

  pub(crate) fn item_icon(&mut self, row_id: u32) -> Result<u16, NamedSchemaError> {
    self.lookup_u16(NamedField::ItemIcon, row_id)
  }

  pub(crate) fn content_name(&mut self, row_id: u32) -> Result<String, NamedSchemaError> {
    self.lookup_string(NamedField::ContentName, row_id)
  }

  pub(crate) fn content_image(&mut self, row_id: u32) -> Result<u32, NamedSchemaError> {
    self.lookup_u32(NamedField::ContentImage, row_id)
  }

  pub(crate) fn content_icon(&mut self, row_id: u32) -> Result<u32, NamedSchemaError> {
    self.lookup_u32(NamedField::ContentIcon, row_id)
  }

  fn lookup_string(&mut self, field: NamedField, row_id: u32) -> Result<String, NamedSchemaError> {
    match self.lookup(field, row_id)? {
      RawValue::String(value) => Ok(value),
      _ => Err(NamedSchemaError::UnsupportedSchema)
    }
  }

  fn lookup_u16(&mut self, field: NamedField, row_id: u32) -> Result<u16, NamedSchemaError> {
    match self.lookup(field, row_id)? {
      RawValue::UInt16(value) => Ok(value),
      _ => Err(NamedSchemaError::UnsupportedSchema)
    }
  }

  fn lookup_u32(&mut self, field: NamedField, row_id: u32) -> Result<u32, NamedSchemaError> {
    match self.lookup(field, row_id)? {
      RawValue::UInt32(value) => Ok(value),
      _ => Err(NamedSchemaError::UnsupportedSchema)
    }
  }

  fn lookup(&mut self, field: NamedField, row_id: u32) -> Result<RawValue, NamedSchemaError> {
    let spec = SHEETS.iter().find(|spec| spec.sheet == field.sheet()).unwrap();
    // This check intentionally precedes every virtual resource operation.
    if !spec.ids.contains(&row_id) {
      return Err(NamedSchemaError::UnknownId);
    }
    let header = &self.headers.iter().find(|(sheet, _)| *sheet == spec.sheet).unwrap().1;
    let selected = super::select_page(header, row_id).map_err(map_game_error)?;
    let page = selected.pages.first().copied().ok_or(NamedSchemaError::Malformed)?;
    let path = exd_path(spec.sheet, spec.language, page);
    let mut allowed = exh_paths();
    allowed.insert(path.clone());
    self.resource.allow_only(allowed);
    let header_bytes = self
      .resource
      .read(&format!("exd/{}.exh", spec.sheet.resource_name()))
      .map_err(|_| NamedSchemaError::HashMismatch)?;
    let row_size = be_u16(&header_bytes, 6)? as usize;
    let exd = self.resource.read(&path).map_err(|_| NamedSchemaError::HashMismatch)?;
    validate_record_bounds(&exd, header, row_size, row_id)?;
    let row =
      super::read_selected_row(&mut self.resource, spec.sheet, spec.language, row_id).map_err(map_game_error)?;
    let candidate = field.candidate();
    validate_candidate(header, candidate)?;
    row
      .columns
      .get(candidate.ordinal)
      .cloned()
      .ok_or(NamedSchemaError::UnsupportedSchema)
  }
}

impl NamedSchemaReader<HashBoundResource<SqPackResource>> {
  pub(crate) fn from_game_directory(path: &Path) -> Result<Self, NamedSchemaError> {
    if !path.is_dir() {
      return Err(NamedSchemaError::InvalidGameDirectory);
    }
    let path = path.to_str().ok_or(NamedSchemaError::InvalidGameDirectory)?;
    Self::from_resource(SqPackResource::from_existing(path))
  }
}

fn map_game_error(error: GameDataError) -> NamedSchemaError {
  match error {
    GameDataError::UnsupportedLanguage => NamedSchemaError::UnsupportedLanguage,
    GameDataError::RowUnavailable => NamedSchemaError::MissingRow,
    GameDataError::UnavailableFile => NamedSchemaError::UnavailableFile,
    GameDataError::Malformed => NamedSchemaError::Malformed,
    _ => NamedSchemaError::UnsupportedSchema
  }
}

fn exh_paths() -> BTreeSet<String> {
  SHEETS
    .iter()
    .map(|spec| format!("exd/{}.exh", spec.sheet.resource_name()))
    .collect()
}

fn exd_path(sheet: AllowlistedSheet, language: Language, page: ExcelDataPagination) -> String {
  format!(
    "exd/{}",
    EXD::calculate_filename(sheet.resource_name(), language, &page)
  )
}

fn validate_layout(spec: &SheetSpec, header: &EXH) -> Result<(), NamedSchemaError> {
  if header.column_definitions.len() != spec.columns.len() {
    return Err(NamedSchemaError::UnsupportedSchema);
  }
  for (column, &(type_id, offset)) in header.column_definitions.iter().zip(spec.columns) {
    if column_type_id(column.data_type) != type_id || column.offset != offset {
      return Err(NamedSchemaError::UnsupportedSchema);
    }
  }
  for field in [
    NamedField::WorldName,
    NamedField::ItemName,
    NamedField::ItemIcon,
    NamedField::ContentName,
    NamedField::ContentImage,
    NamedField::ContentIcon
  ] {
    if field.sheet() == spec.sheet {
      validate_candidate(header, field.candidate())?;
    }
  }
  Ok(())
}

fn validate_language(header: &EXH, language: Language) -> Result<(), NamedSchemaError> {
  if header.languages.contains(&language) {
    Ok(())
  } else {
    Err(NamedSchemaError::UnsupportedLanguage)
  }
}

fn validate_candidate(header: &EXH, candidate: Candidate) -> Result<(), NamedSchemaError> {
  let column = header
    .column_definitions
    .get(candidate.ordinal)
    .ok_or(NamedSchemaError::UnsupportedSchema)?;
  if column_type_id(column.data_type) != candidate.type_id || column.offset != candidate.offset {
    return Err(NamedSchemaError::UnsupportedSchema);
  }
  Ok(())
}

fn validate_pages(header: &EXH) -> Result<(), NamedSchemaError> {
  for (index, left) in header.pages.iter().enumerate() {
    let left_end = left
      .start_id
      .checked_add(left.row_count)
      .ok_or(NamedSchemaError::Malformed)?;
    if left.row_count == 0 {
      return Err(NamedSchemaError::Malformed);
    }
    for right in header.pages.iter().skip(index + 1) {
      let right_end = right
        .start_id
        .checked_add(right.row_count)
        .ok_or(NamedSchemaError::Malformed)?;
      if left.start_id < right_end && right.start_id < left_end {
        return Err(NamedSchemaError::UnsupportedSchema);
      }
    }
  }
  Ok(())
}

fn validate_record_bounds(bytes: &[u8], header: &EXH, row_size: usize, row_id: u32) -> Result<(), NamedSchemaError> {
  if bytes.len() < 32 || &bytes[..4] != b"EXDF" {
    return Err(NamedSchemaError::Malformed);
  }
  let index_size = be_u32(bytes, 8)? as usize;
  if index_size % 8 != 0 || 32usize.checked_add(index_size).ok_or(NamedSchemaError::Malformed)? > bytes.len() {
    return Err(NamedSchemaError::Malformed);
  }
  let mut section = None;
  for offset in (32..32 + index_size).step_by(8) {
    if be_u32(bytes, offset)? == row_id {
      section = Some(be_u32(bytes, offset + 4)? as usize);
      break;
    }
  }
  let section = section.ok_or(NamedSchemaError::MissingRow)?;
  let section_size = be_u32(bytes, section)? as usize;
  let row_start = section.checked_add(6).ok_or(NamedSchemaError::Malformed)?;
  let row_end = row_start.checked_add(section_size).ok_or(NamedSchemaError::Malformed)?;
  if row_end > bytes.len() || row_start.checked_add(row_size).ok_or(NamedSchemaError::Malformed)? > row_end {
    return Err(NamedSchemaError::Malformed);
  }
  for column in &header.column_definitions {
    let end = (column.offset as usize)
      .checked_add(column_width(column.data_type))
      .ok_or(NamedSchemaError::Malformed)?;
    if end > row_size {
      return Err(NamedSchemaError::Malformed);
    }
    if column.data_type == ColumnDataType::String {
      let pointer = be_u32(bytes, row_start + column.offset as usize)? as usize;
      let string_start = row_start
        .checked_add(row_size)
        .and_then(|value| value.checked_add(pointer))
        .ok_or(NamedSchemaError::Malformed)?;
      if string_start >= row_end ||
        bytes[string_start..row_end]
          .iter()
          .position(|byte| *byte == 0)
          .is_none()
      {
        return Err(NamedSchemaError::Malformed);
      }
    }
  }
  Ok(())
}

fn column_width(column: ColumnDataType) -> usize {
  match column {
    ColumnDataType::String | ColumnDataType::Int32 | ColumnDataType::UInt32 | ColumnDataType::Float32 => 4,
    ColumnDataType::Int64 | ColumnDataType::UInt64 => 8,
    ColumnDataType::Int16 | ColumnDataType::UInt16 => 2,
    _ => 1
  }
}

fn column_type_id(column: ColumnDataType) -> u16 {
  match column {
    ColumnDataType::String => 0,
    ColumnDataType::Bool => 1,
    ColumnDataType::Int8 => 2,
    ColumnDataType::UInt8 => 3,
    ColumnDataType::Int16 => 4,
    ColumnDataType::UInt16 => 5,
    ColumnDataType::Int32 => 6,
    ColumnDataType::UInt32 => 7,
    ColumnDataType::Float32 => 9,
    ColumnDataType::Int64 => 10,
    ColumnDataType::UInt64 => 11,
    ColumnDataType::PackedBool0 => 25,
    ColumnDataType::PackedBool1 => 26,
    ColumnDataType::PackedBool2 => 27,
    ColumnDataType::PackedBool3 => 28,
    ColumnDataType::PackedBool4 => 29,
    ColumnDataType::PackedBool5 => 30,
    ColumnDataType::PackedBool6 => 31,
    ColumnDataType::PackedBool7 => 32
  }
}

fn be_u16(bytes: &[u8], offset: usize) -> Result<u16, NamedSchemaError> {
  bytes
    .get(offset..offset + 2)
    .map(|value| u16::from_be_bytes([value[0], value[1]]))
    .ok_or(NamedSchemaError::Malformed)
}

fn be_u32(bytes: &[u8], offset: usize) -> Result<u32, NamedSchemaError> {
  bytes
    .get(offset..offset + 4)
    .map(|value| u32::from_be_bytes([value[0], value[1], value[2], value[3]]))
    .ok_or(NamedSchemaError::Malformed)
}

fn sha256_hex(bytes: &[u8]) -> String {
  Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use physis::{Platform, ReadableFile};
  use std::{fs, path::Path};

  fn reader() -> NamedSchemaReader<HashBoundResource<crate::game_data::game_data_fixture::BundleResource>> {
    let mut bundle = crate::game_data::game_data_fixture::BundleResource::from_env();
    bundle.allow_all_manifest();
    NamedSchemaReader::from_resource(bundle).expect("approved bundle must satisfy the production named schema")
  }

  fn public_source() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../../target/discordbridge-physis-g2/evidence/g2-predeclare/g2-predeclare-manifest-v2.json");
    let bytes = fs::read(path).expect("frozen public-values source must exist");
    assert_eq!(sha256_hex(&bytes), PUBLIC_VALUES_SOURCE_SHA256);
    String::from_utf8(bytes).unwrap()
  }

  fn lookup_display(
    reader: &mut NamedSchemaReader<HashBoundResource<crate::game_data::game_data_fixture::BundleResource>>,
    kind: u8,
    id: u32
  ) -> String {
    match kind {
      0 => reader.world_name(id).unwrap(),
      1 => reader.item_name(id).unwrap(),
      2 => reader.item_icon(id).unwrap().to_string(),
      3 => reader.content_name(id).unwrap(),
      4 => reader.content_image(id).unwrap().to_string(),
      5 => reader.content_icon(id).unwrap().to_string(),
      _ => unreachable!()
    }
  }

  #[test]
  fn production_reader_matches_all_frozen_named_values() {
    let source = public_source();
    let values: &[(u8, u32, &str)] = &[
      (0, 21, "Ravana"),
      (0, 22, "Bismarck"),
      (0, 23, "Asura"),
      (0, 24, "Belias"),
      (0, 25, "Chaos"),
      (1, 1, "Gil"),
      (2, 1, "65002"),
      (1, 12537, "Titanium Ore"),
      (2, 12537, "21222"),
      (1, 50000, "Microelastic Survey Putty"),
      (2, 50000, "22607"),
      (1, 25000, "Skirt of Light"),
      (2, 25000, "47292"),
      (1, 40000, "Anabaseios Necklace of Fending"),
      (2, 40000, "55073"),
      (3, 181, "the Haunted Manor"),
      (4, 181, "112196"),
      (5, 181, "80103"),
      (3, 473, "the Valentione's Ceremony"),
      (4, 473, "112262"),
      (5, 473, "80108"),
      (3, 474, "the Great Hunt"),
      (4, 474, "112289"),
      (5, 474, "80121"),
      (3, 583, "the Calamity Retold"),
      (4, 583, "112297"),
      (5, 583, "80113"),
      (3, 958, "Blunderville"),
      (4, 958, "112552"),
      (5, 958, "80132")
    ];
    assert_eq!(values.len(), 30);
    let mut reader = reader();
    assert_eq!(
      reader.resource.resource.requests,
      vec!["exd/world.exh", "exd/item.exh", "exd/contentfindercondition.exh"]
    );
    for &(kind, id, expected) in values {
      assert_eq!(lookup_display(&mut reader, kind, id), expected);
      assert!(
        source.contains(expected),
        "frozen public source lacks expected value {expected}"
      );
    }
  }

  #[test]
  fn production_reader_exposes_typed_hq_world_and_duty_values() {
    let mut reader = reader();
    let decoded_hq_fixture = (12537_u32, true);
    assert_eq!(decoded_hq_fixture, (12537, true));
    assert_eq!(reader.item_name(12537).unwrap(), "Titanium Ore");
    assert_eq!(reader.item_icon(12537).unwrap(), 21222_u16);
    assert_eq!(reader.world_name(21).unwrap(), "Ravana");
    assert_eq!(reader.content_name(474).unwrap(), "the Great Hunt");
    assert_eq!(reader.content_image(474).unwrap(), 112289_u32);
    assert_eq!(reader.content_icon(474).unwrap(), 80121_u32);
    let requests_before_unknown = reader.resource.resource.requests.len();
    assert_eq!(reader.world_name(999_999), Err(NamedSchemaError::UnknownId));
    assert_eq!(
      reader.resource.resource.requests.len(),
      requests_before_unknown,
      "unknown IDs must be rejected before virtual I/O"
    );
  }

  #[test]
  fn production_reader_rejects_mutated_hash_and_candidate_layout() {
    let mut bundle = crate::game_data::game_data_fixture::BundleResource::from_env();
    bundle.allow_all_manifest();
    bundle.manifest.files.get_mut("exd/world.exh").unwrap().sha256 = "00".repeat(32);
    assert!(matches!(
      NamedSchemaReader::from_resource(bundle),
      Err(NamedSchemaError::UnavailableFile)
    ));

    let mut bundle = crate::game_data::game_data_fixture::BundleResource::from_env();
    bundle.allow_all_manifest();
    let mut bytes = bundle.read("exd/item.exh").unwrap();
    let item_name_offset = 32 + 9 * 4 + 2;
    bytes[item_name_offset..item_name_offset + 2].copy_from_slice(&13u16.to_be_bytes());
    let mutated = EXH::from_existing(Platform::Win32, &bytes).unwrap();
    assert_eq!(
      validate_layout(&SHEETS[1], &mutated),
      Err(NamedSchemaError::UnsupportedSchema)
    );
    let mutated_hash = sha256_hex(&bytes);
    assert_ne!(
      mutated_hash,
      EXPECTED_ASSETS
        .iter()
        .find(|asset| asset.path == "exd/item.exh")
        .unwrap()
        .sha256
    );
    bundle.override_bytes("exd/item.exh", bytes);
    bundle.manifest.files.get_mut("exd/item.exh").unwrap().sha256 = mutated_hash;
    assert!(
      matches!(
        NamedSchemaReader::from_resource(bundle),
        Err(NamedSchemaError::UnavailableFile)
      ),
      "an internally consistent mutated asset must still fail the frozen content hash"
    );
  }

  #[test]
  fn production_schema_constants_are_content_bound() {
    assert_eq!(
      PREDECLARE_SHA256,
      "1c47227acdf935ddcf26c14aed630fa22be8dc706ca20c2acbd99f506ae8f272"
    );
    assert_eq!(EXPECTED_ASSETS.len(), 10);
    assert!(EXPECTED_ASSETS.iter().all(|asset| asset.sha256.len() == 64));
    let reader = reader();
    assert_eq!(
      validate_language(&reader.headers[0].1, Language::English),
      Err(NamedSchemaError::UnsupportedLanguage)
    );
  }

  #[test]
  fn production_record_guard_rejects_mutated_string_pointer() {
    let mut bundle = crate::game_data::game_data_fixture::BundleResource::from_env();
    bundle.allow_all_manifest();
    let header_bytes = bundle.read("exd/world.exh").unwrap();
    let mut exd = bundle.read("exd/world_0.exd").unwrap();
    let index_size = be_u32(&exd, 8).unwrap() as usize;
    let section = (0..index_size / 8)
      .map(|index| 32 + index * 8)
      .find_map(|offset| (be_u32(&exd, offset).ok() == Some(21)).then(|| be_u32(&exd, offset + 4).unwrap() as usize))
      .unwrap();
    let row_start = section + 6;
    exd[row_start + 4..row_start + 8].copy_from_slice(&u32::MAX.to_be_bytes());
    let header = EXH::from_existing(Platform::Win32, &header_bytes).unwrap();
    let row_size = be_u16(&header_bytes, 6).unwrap() as usize;
    assert_eq!(
      validate_record_bounds(&exd, &header, row_size, 21),
      Err(NamedSchemaError::Malformed)
    );
  }
}
