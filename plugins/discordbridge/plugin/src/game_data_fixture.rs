//! Test-only named lookup over the approved original-byte bundle.
//!
//! This module is included only by `game_data`'s `cfg(test)` path. It does not
//! participate in the plugin library, startup, or runtime game-data reader.

use std::{
  collections::{BTreeMap, BTreeSet},
  fs,
  path::{Path, PathBuf}
};

#[cfg(not(feature = "named-local-schema"))]
use std::panic::{AssertUnwindSafe, catch_unwind};

use physis::{
  ByteBuffer, Language,
  exd::EXD,
  exh::{ColumnDataType, EXH, ExcelDataPagination},
  resource::Resource
};

#[cfg(not(feature = "named-local-schema"))]
use physis::{Platform, ReadableFile};
use sha2::{Digest, Sha256};

use super::{AllowlistedSheet, GameDataError, RawRow, RawValue};

#[path = "game_data_fixture_layout.rs"]
mod layout;

const PREDECLARE_SHA256: &str = "1c47227acdf935ddcf26c14aed630fa22be8dc706ca20c2acbd99f506ae8f272";
const PUBLIC_VALUES_SOURCE_SHA256: &str = "130741154a398ca2592a51509da8acf61fea6e4de2fa2bdfd27abc36f54cfc9c";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

  fn label(self) -> &'static str {
    match self {
      Self::WorldName | Self::ItemName | Self::ContentName => "Name",
      Self::ItemIcon | Self::ContentIcon => "Icon",
      Self::ContentImage => "Image"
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Candidate {
  ordinal: usize,
  type_id: u16,
  offset: u16
}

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

#[derive(Clone, Debug, Eq, PartialEq)]
enum FixtureError {
  InvalidBundle,
  ManifestMismatch,
  HashMismatch,
  LayoutMismatch,
  CandidateMismatch,
  UnsupportedLanguage,
  MissingRow,
  Malformed,
  Parser
}

#[derive(Clone)]
pub(crate) struct FileEntry {
  pub(crate) sha256: String,
  pub(crate) length: usize
}

#[derive(Clone)]
pub(crate) struct Manifest {
  predeclare_sha256: String,
  pub(crate) files: BTreeMap<String, FileEntry>,
  sheets: BTreeMap<String, (String, String)>,
  rows: BTreeMap<String, String>
}

#[derive(Clone)]
pub(crate) struct BundleResource {
  root: PathBuf,
  pub(crate) manifest: Manifest,
  allowed: BTreeSet<String>,
  pub(crate) requests: Vec<String>,
  overrides: BTreeMap<String, Vec<u8>>
}

impl BundleResource {
  pub(crate) fn from_env() -> Self {
    let path = std::env::var_os("ANDROMEDA_DISCORDBRIDGE_FIXTURE_BUNDLE")
      .expect("ANDROMEDA_DISCORDBRIDGE_FIXTURE_BUNDLE must point to installed-run1/bundle; fixture tests do not skip");
    Self::from_path(Path::new(&path)).expect("approved original-byte bundle must validate")
  }

  fn from_path(root: &Path) -> Result<Self, FixtureError> {
    if !root.is_dir() {
      return Err(FixtureError::InvalidBundle);
    }
    let manifest =
      parse_manifest(&fs::read_to_string(root.join("manifest.tsv")).map_err(|_| FixtureError::InvalidBundle)?)?;
    if manifest.predeclare_sha256 != PREDECLARE_SHA256 {
      return Err(FixtureError::ManifestMismatch);
    }
    Ok(Self {
      root: root.to_owned(),
      manifest,
      allowed: BTreeSet::new(),
      requests: Vec::new(),
      overrides: BTreeMap::new()
    })
  }

  fn allow_only(&mut self, paths: BTreeSet<String>) {
    self.allowed = paths;
  }

  pub(crate) fn allow_all_manifest(&mut self) {
    self.allowed = self.manifest.files.keys().cloned().collect();
  }

  pub(crate) fn override_bytes(&mut self, path: &str, bytes: Vec<u8>) {
    self.overrides.insert(path.to_owned(), bytes);
  }
}

impl Resource for BundleResource {
  fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
    let path = path.to_ascii_lowercase();
    if !path.starts_with("exd/") || path.contains("..") || !self.allowed.contains(&path) {
      return Err(physis::Error::FileNotFound { path });
    }
    let expected = self
      .manifest
      .files
      .get(&path)
      .ok_or_else(|| physis::Error::FileNotFound { path: path.clone() })?;
    self.requests.push(path.clone());
    let bytes = match self.overrides.get(&path) {
      Some(bytes) => bytes.clone(),
      None => fs::read(self.root.join(&path)).map_err(physis::Error::Io)?
    };
    if bytes.len() != expected.length || sha256_hex(&bytes) != expected.sha256 {
      return Err(physis::Error::InvalidFile);
    }
    Ok(bytes)
  }

  fn exists(&mut self, path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    self.allowed.contains(&path) && self.manifest.files.contains_key(&path)
  }
}

#[derive(Clone)]
struct FixtureData {
  resource: BundleResource,
  headers: Vec<(AllowlistedSheet, EXH)>,
  rows: Vec<(AllowlistedSheet, u32, RawRow)>
}

impl FixtureData {
  fn open() -> Result<Self, FixtureError> {
    let mut resource = BundleResource::from_env();
    let exh_paths = SHEETS
      .iter()
      .map(|spec| format!("exd/{}.exh", spec.sheet.resource_name()))
      .collect();
    resource.allow_only(exh_paths);
    let mut headers = Vec::new();
    for spec in SHEETS {
      let header = super::parse_header(&mut resource, spec.sheet.resource_name()).map_err(map_game_error)?;
      if !header.languages.contains(&spec.language) {
        return Err(FixtureError::UnsupportedLanguage);
      }
      validate_layout(spec, &header)?;
      validate_page_ranges(&header)?;
      headers.push((spec.sheet, header));
    }

    let mut expected_files = SHEETS
      .iter()
      .map(|spec| format!("exd/{}.exh", spec.sheet.resource_name()))
      .collect::<BTreeSet<_>>();
    for spec in SHEETS {
      let header = &headers.iter().find(|(sheet, _)| *sheet == spec.sheet).unwrap().1;
      for &id in spec.ids {
        let selected = super::select_page(header, id).map_err(map_game_error)?;
        expected_files.insert(exd_path(spec.sheet, spec.language, selected.pages[0]));
      }
    }
    validate_manifest(&resource.manifest, &headers, &expected_files)?;
    resource.allow_only(expected_files);

    let mut rows = Vec::new();
    for spec in SHEETS {
      for &id in spec.ids {
        rows.push((
          spec.sheet,
          id,
          read_checked(&mut resource, spec.sheet, spec.language, id)?
        ));
      }
    }
    Ok(Self {
      resource,
      headers,
      rows
    })
  }

  fn header(&self, sheet: AllowlistedSheet) -> &EXH {
    &self
      .headers
      .iter()
      .find(|(candidate, _)| *candidate == sheet)
      .unwrap()
      .1
  }

  fn lookup(&self, field: NamedField, row_id: u32) -> Result<String, FixtureError> {
    self.lookup_with_candidate(field, row_id, field.candidate())
  }

  fn lookup_with_candidate(
    &self,
    field: NamedField,
    row_id: u32,
    candidate: Candidate
  ) -> Result<String, FixtureError> {
    validate_candidate(self.header(field.sheet()), candidate)?;
    let row = self
      .rows
      .iter()
      .find(|(sheet, id, _)| *sheet == field.sheet() && *id == row_id)
      .map(|(_, _, row)| row)
      .ok_or(FixtureError::MissingRow)?;
    let value = row
      .columns
      .get(candidate.ordinal)
      .ok_or(FixtureError::CandidateMismatch)?;
    match (candidate.type_id, value) {
      (0, RawValue::String(value)) => Ok(value.clone()),
      (5, RawValue::UInt16(value)) => Ok(value.to_string()),
      (7, RawValue::UInt32(value)) => Ok(value.to_string()),
      _ => Err(FixtureError::CandidateMismatch)
    }
  }
}

fn map_game_error(error: GameDataError) -> FixtureError {
  match error {
    GameDataError::UnsupportedLanguage => FixtureError::UnsupportedLanguage,
    GameDataError::RowUnavailable => FixtureError::MissingRow,
    GameDataError::Malformed => FixtureError::Malformed,
    _ => FixtureError::Parser
  }
}

fn parse_manifest(text: &str) -> Result<Manifest, FixtureError> {
  let mut result = Manifest {
    predeclare_sha256: String::new(),
    files: BTreeMap::new(),
    sheets: BTreeMap::new(),
    rows: BTreeMap::new()
  };
  let mut version = false;
  for line in text.lines().filter(|line| !line.is_empty()) {
    let parts = line.split('\t').collect::<Vec<_>>();
    match parts.first().copied() {
      Some("BUNDLE_VERSION") if parts.get(1) == Some(&"discordbridge-lumina-g2.bundle.v1") => {
        if version {
          return Err(FixtureError::ManifestMismatch);
        }
        version = true;
      }
      Some("PREDECLARE_SHA256") if parts.len() == 2 => {
        if !result.predeclare_sha256.is_empty() {
          return Err(FixtureError::ManifestMismatch);
        }
        result.predeclare_sha256 = parts[1].to_owned();
      }
      Some("SHEET") if parts.len() == 4 => {
        if result
          .sheets
          .insert(parts[1].to_owned(), (parts[2].to_owned(), parts[3].to_owned()))
          .is_some()
        {
          return Err(FixtureError::ManifestMismatch);
        }
      }
      Some("ROWS") if parts.len() == 3 => {
        if result.rows.insert(parts[1].to_owned(), parts[2].to_owned()).is_some() {
          return Err(FixtureError::ManifestMismatch);
        }
      }
      Some("FILE") if parts.len() == 4 => {
        let length = parts[3].parse().map_err(|_| FixtureError::ManifestMismatch)?;
        if result
          .files
          .insert(
            parts[1].to_owned(),
            FileEntry {
              sha256: parts[2].to_owned(),
              length
            }
          )
          .is_some()
        {
          return Err(FixtureError::ManifestMismatch);
        }
      }
      _ => return Err(FixtureError::ManifestMismatch)
    }
  }
  if !version || result.predeclare_sha256.is_empty() {
    return Err(FixtureError::ManifestMismatch);
  }
  Ok(result)
}

fn validate_manifest(
  manifest: &Manifest,
  headers: &[(AllowlistedSheet, EXH)],
  expected_files: &BTreeSet<String>
) -> Result<(), FixtureError> {
  if manifest.files.keys().cloned().collect::<BTreeSet<_>>() != *expected_files {
    return Err(FixtureError::ManifestMismatch);
  }
  for spec in SHEETS {
    let header = &headers.iter().find(|(sheet, _)| *sheet == spec.sheet).unwrap().1;
    let language = match spec.language {
      Language::None => "None",
      Language::English => "English",
      _ => return Err(FixtureError::UnsupportedLanguage)
    };
    let pages = header
      .pages
      .iter()
      .map(|page| format!("{}:{}", page.start_id, page.row_count))
      .collect::<Vec<_>>()
      .join(",");
    if manifest.sheets.get(sheet_manifest_name(spec.sheet)) != Some(&(language.to_owned(), pages)) {
      return Err(FixtureError::ManifestMismatch);
    }
    let rows = spec.ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    if manifest.rows.get(sheet_manifest_name(spec.sheet)).map(String::as_str) != Some(rows.as_str()) {
      return Err(FixtureError::ManifestMismatch);
    }
  }
  Ok(())
}

fn sheet_manifest_name(sheet: AllowlistedSheet) -> &'static str {
  match sheet {
    AllowlistedSheet::World => "World",
    AllowlistedSheet::Item => "Item",
    AllowlistedSheet::ContentFinderCondition => "ContentFinderCondition"
  }
}

fn validate_layout(spec: &SheetSpec, header: &EXH) -> Result<(), FixtureError> {
  if header.column_definitions.len() != spec.columns.len() {
    return Err(FixtureError::LayoutMismatch);
  }
  for (column, &(type_id, offset)) in header.column_definitions.iter().zip(spec.columns) {
    if column_type_id(column.data_type) != type_id || column.offset != offset {
      return Err(FixtureError::LayoutMismatch);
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

fn validate_candidate(header: &EXH, candidate: Candidate) -> Result<(), FixtureError> {
  let column = header
    .column_definitions
    .get(candidate.ordinal)
    .ok_or(FixtureError::CandidateMismatch)?;
  if column_type_id(column.data_type) != candidate.type_id || column.offset != candidate.offset {
    return Err(FixtureError::CandidateMismatch);
  }
  Ok(())
}

fn validate_page_ranges(header: &EXH) -> Result<(), FixtureError> {
  for (index, left) in header.pages.iter().enumerate() {
    let left_end = left
      .start_id
      .checked_add(left.row_count)
      .ok_or(FixtureError::Malformed)?;
    if left.row_count == 0 {
      return Err(FixtureError::Malformed);
    }
    for right in header.pages.iter().skip(index + 1) {
      let right_end = right
        .start_id
        .checked_add(right.row_count)
        .ok_or(FixtureError::Malformed)?;
      if left.start_id < right_end && right.start_id < left_end {
        return Err(FixtureError::Malformed);
      }
    }
  }
  Ok(())
}

fn exd_path(sheet: AllowlistedSheet, language: Language, page: ExcelDataPagination) -> String {
  format!(
    "exd/{}",
    EXD::calculate_filename(sheet.resource_name(), language, &page)
  )
}

fn read_checked<R: Resource + ?Sized>(
  resource: &mut R,
  sheet: AllowlistedSheet,
  language: Language,
  row_id: u32
) -> Result<RawRow, FixtureError> {
  let header_bytes = resource
    .read(&format!("exd/{}.exh", sheet.resource_name()))
    .map_err(|_| FixtureError::HashMismatch)?;
  let row_size = be_u16(&header_bytes, 6)? as usize;
  let header = super::parse_header(resource, sheet.resource_name()).map_err(map_game_error)?;
  if !header.languages.contains(&language) {
    return Err(FixtureError::UnsupportedLanguage);
  }
  let selected = super::select_page(&header, row_id).map_err(map_game_error)?;
  let path = exd_path(sheet, language, selected.pages[0]);
  let bytes = resource.read(&path).map_err(|_| FixtureError::HashMismatch)?;
  validate_record_bounds(&bytes, &header, row_size, row_id)?;
  super::read_selected_row(resource, sheet, language, row_id).map_err(map_game_error)
}

// Physis remains the value decoder. This independent preflight only verifies
// that string pointers cannot escape the selected EXD record before physis is
// asked to decode it; this closes the bounds gap in physis 0.7.1.
fn validate_record_bounds(bytes: &[u8], header: &EXH, row_size: usize, row_id: u32) -> Result<(), FixtureError> {
  if bytes.len() < 32 || &bytes[..4] != b"EXDF" {
    return Err(FixtureError::Malformed);
  }
  let index_size = be_u32(bytes, 8)? as usize;
  if index_size % 8 != 0 || 32usize.checked_add(index_size).ok_or(FixtureError::Malformed)? > bytes.len() {
    return Err(FixtureError::Malformed);
  }
  let mut section = None;
  for offset in (32..32 + index_size).step_by(8) {
    if be_u32(bytes, offset)? == row_id {
      section = Some(be_u32(bytes, offset + 4)? as usize);
      break;
    }
  }
  let section = section.ok_or(FixtureError::MissingRow)?;
  let section_size = be_u32(bytes, section)? as usize;
  let row_start = section.checked_add(6).ok_or(FixtureError::Malformed)?;
  let row_end = row_start.checked_add(section_size).ok_or(FixtureError::Malformed)?;
  if row_end > bytes.len() || row_start.checked_add(row_size).ok_or(FixtureError::Malformed)? > row_end {
    return Err(FixtureError::Malformed);
  }
  for column in &header.column_definitions {
    let width = column_width(column.data_type);
    let end = (column.offset as usize)
      .checked_add(width)
      .ok_or(FixtureError::Malformed)?;
    if end > row_size {
      return Err(FixtureError::Malformed);
    }
    if column.data_type == ColumnDataType::String {
      let pointer = be_u32(bytes, row_start + column.offset as usize)? as usize;
      let string_start = row_start
        .checked_add(row_size)
        .and_then(|value| value.checked_add(pointer))
        .ok_or(FixtureError::Malformed)?;
      if string_start >= row_end ||
        bytes[string_start..row_end]
          .iter()
          .position(|byte| *byte == 0)
          .is_none()
      {
        return Err(FixtureError::Malformed);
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

fn be_u32(bytes: &[u8], offset: usize) -> Result<u32, FixtureError> {
  bytes
    .get(offset..offset + 4)
    .map(|value| u32::from_be_bytes([value[0], value[1], value[2], value[3]]))
    .ok_or(FixtureError::Malformed)
}

fn be_u16(bytes: &[u8], offset: usize) -> Result<u16, FixtureError> {
  bytes
    .get(offset..offset + 2)
    .map(|value| u16::from_be_bytes([value[0], value[1]]))
    .ok_or(FixtureError::Malformed)
}

fn sha256_hex(bytes: &[u8]) -> String {
  Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn public_values_source() -> String {
  let path = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("../../../target/discordbridge-physis-g2/evidence/g2-predeclare/g2-predeclare-manifest-v2.json");
  let bytes = fs::read(&path).expect("frozen public-values manifest must be present");
  assert_eq!(
    sha256_hex(&bytes),
    PUBLIC_VALUES_SOURCE_SHA256,
    "frozen public-values source hash changed"
  );
  String::from_utf8(bytes).expect("frozen public-values source must be UTF-8")
}

#[derive(Clone, Copy)]
struct Expected(NamedField, u32, &'static str);

const EXPECTED: &[Expected] = &[
  Expected(NamedField::WorldName, 21, "Ravana"),
  Expected(NamedField::WorldName, 22, "Bismarck"),
  Expected(NamedField::WorldName, 23, "Asura"),
  Expected(NamedField::WorldName, 24, "Belias"),
  Expected(NamedField::WorldName, 25, "Chaos"),
  Expected(NamedField::ItemName, 1, "Gil"),
  Expected(NamedField::ItemIcon, 1, "65002"),
  Expected(NamedField::ItemName, 12537, "Titanium Ore"),
  Expected(NamedField::ItemIcon, 12537, "21222"),
  Expected(NamedField::ItemName, 50000, "Microelastic Survey Putty"),
  Expected(NamedField::ItemIcon, 50000, "22607"),
  Expected(NamedField::ItemName, 25000, "Skirt of Light"),
  Expected(NamedField::ItemIcon, 25000, "47292"),
  Expected(NamedField::ItemName, 40000, "Anabaseios Necklace of Fending"),
  Expected(NamedField::ItemIcon, 40000, "55073"),
  Expected(NamedField::ContentName, 181, "the Haunted Manor"),
  Expected(NamedField::ContentImage, 181, "112196"),
  Expected(NamedField::ContentIcon, 181, "80103"),
  Expected(NamedField::ContentName, 473, "the Valentione's Ceremony"),
  Expected(NamedField::ContentImage, 473, "112262"),
  Expected(NamedField::ContentIcon, 473, "80108"),
  Expected(NamedField::ContentName, 474, "the Great Hunt"),
  Expected(NamedField::ContentImage, 474, "112289"),
  Expected(NamedField::ContentIcon, 474, "80121"),
  Expected(NamedField::ContentName, 583, "the Calamity Retold"),
  Expected(NamedField::ContentImage, 583, "112297"),
  Expected(NamedField::ContentIcon, 583, "80113"),
  Expected(NamedField::ContentName, 958, "Blunderville"),
  Expected(NamedField::ContentImage, 958, "112552"),
  Expected(NamedField::ContentIcon, 958, "80132")
];

#[derive(Clone)]
struct RawFixtureResource {
  header_path: String,
  header: Vec<u8>,
  exd_path: String,
  exd: Vec<u8>
}

impl Resource for RawFixtureResource {
  fn read(&mut self, path: &str) -> physis::Result<ByteBuffer> {
    match path {
      path if path == self.header_path => Ok(self.header.clone()),
      path if path == self.exd_path => Ok(self.exd.clone()),
      _ => Err(physis::Error::FileNotFound { path: path.to_owned() })
    }
  }

  fn exists(&mut self, path: &str) -> bool {
    path == self.header_path || path == self.exd_path
  }
}

#[cfg(all(test, not(feature = "named-local-schema")))]
mod tests {
  use super::*;

  #[test]
  fn all_frozen_named_values_flow_through_physis() {
    let source = public_values_source();
    let data = FixtureData::open().expect("approved bundle must validate");
    assert_eq!(EXPECTED.len(), 30);
    for Expected(field, row, expected) in EXPECTED {
      assert_eq!(
        data.lookup(*field, *row).unwrap(),
        *expected,
        "{} row {row}",
        field.label()
      );
      let start = source
        .find(&format!("\"row_id\": {row}"))
        .unwrap_or_else(|| panic!("public source lacks row {row}"));
      let end = source[start..]
        .find("\"by_ref\"")
        .map(|offset| start + offset)
        .unwrap_or(source.len());
      assert!(
        source[start..end].contains(&format!("\"{}\": \"{}\"", field.label(), expected)),
        "public source mapping missing for {} row {row}",
        field.label()
      );
    }
  }

  #[test]
  fn explicit_hq_world_and_duty_composition() {
    let data = FixtureData::open().expect("approved bundle must validate");
    // Independently asserted source-derived fixture only; no ItemPayload codec
    // or runtime PlayerPayload provenance is claimed here.
    let decoded_hq_fixture = (12537_u32, true);
    assert_eq!(decoded_hq_fixture, (12537, true));
    assert_eq!(data.lookup(NamedField::ItemName, 12537).unwrap(), "Titanium Ore");
    assert_eq!(data.lookup(NamedField::ItemIcon, 12537).unwrap(), "21222");
    assert_eq!(data.lookup(NamedField::WorldName, 21).unwrap(), "Ravana");
    assert_eq!(data.lookup(NamedField::ContentName, 474).unwrap(), "the Great Hunt");
    assert_eq!(data.lookup(NamedField::ContentImage, 474).unwrap(), "112289");
    assert_eq!(data.lookup(NamedField::ContentIcon, 474).unwrap(), "80121");
    assert_eq!(
      data.lookup(NamedField::WorldName, 999_999),
      Err(FixtureError::MissingRow)
    );
  }

  #[test]
  fn altered_hash_candidate_language_missing_and_extra_page_fail_closed() {
    let data = FixtureData::open().expect("approved bundle must validate");
    let mut altered = data.resource.clone();
    altered.allow_only([String::from("exd/world.exh")].into_iter().collect());
    altered.manifest.files.get_mut("exd/world.exh").unwrap().sha256 = "00".repeat(32);
    assert!(
      altered.read("exd/world.exh").is_err(),
      "altered asset hash must fail closed"
    );
    assert!(
      data
        .lookup_with_candidate(
          NamedField::ItemName,
          12537,
          Candidate {
            ordinal: 8,
            type_id: 0,
            offset: 12
          }
        )
        .is_err(),
      "swapped same-type candidate must fail closed"
    );
    let mut altered_item_header = data.resource.clone();
    altered_item_header.allow_only([String::from("exd/item.exh")].into_iter().collect());
    let mut altered_item_bytes = altered_item_header.read("exd/item.exh").unwrap();
    let item_name_offset = 32 + 9 * 4 + 2;
    altered_item_bytes[item_name_offset..item_name_offset + 2].copy_from_slice(&13u16.to_be_bytes());
    let altered_item = EXH::from_existing(Platform::Win32, &altered_item_bytes).unwrap();
    assert_eq!(
      validate_layout(&SHEETS[1], &altered_item),
      Err(FixtureError::LayoutMismatch),
      "mutated EXH offset must fail closed"
    );
    let mut language_resource = data.resource.clone();
    language_resource.allow_only([String::from("exd/world.exh")].into_iter().collect());
    assert_eq!(
      read_checked(&mut language_resource, AllowlistedSheet::World, Language::English, 21),
      Err(FixtureError::UnsupportedLanguage)
    );
    let mut missing_resource = data.resource.clone();
    assert_eq!(
      read_checked(&mut missing_resource, AllowlistedSheet::World, Language::None, 999_999),
      Err(FixtureError::MissingRow)
    );

    let mut extra_header = data.header(AllowlistedSheet::World).clone();
    let first = extra_header.pages[0];
    extra_header.pages.push(ExcelDataPagination {
      start_id: first.start_id + first.row_count,
      row_count: 1
    });
    let mut headers = data.headers.clone();
    headers[0].1 = extra_header;
    assert_eq!(
      validate_manifest(
        &data.resource.manifest,
        &headers,
        &data.resource.manifest.files.keys().cloned().collect()
      ),
      Err(FixtureError::ManifestMismatch)
    );
  }

  #[test]
  fn malformed_string_bounds_are_rejected_before_physis_value_decode() {
    let data = FixtureData::open().expect("approved bundle must validate");
    let mut resource = data.resource.clone();
    resource.allow_only(
      [String::from("exd/world.exh"), String::from("exd/world_0.exd")]
        .into_iter()
        .collect()
    );
    let header = resource.read("exd/world.exh").unwrap();
    let mut exd = resource.read("exd/world_0.exd").unwrap();
    let index_size = be_u32(&exd, 8).unwrap() as usize;
    let section = (0..index_size / 8)
      .map(|index| 32 + index * 8)
      .find_map(|offset| (be_u32(&exd, offset).ok() == Some(21)).then(|| be_u32(&exd, offset + 4).unwrap() as usize))
      .unwrap();
    let row_start = section + 6;
    exd[row_start + 4..row_start + 8].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut malformed = RawFixtureResource {
      header_path: String::from("exd/world.exh"),
      header,
      exd_path: String::from("exd/world_0.exd"),
      exd
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
      read_checked(&mut malformed, AllowlistedSheet::World, Language::None, 21)
    }));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), Err(FixtureError::Malformed));
  }

  #[test]
  fn root_extra_page_and_unselected_virtual_paths_are_denied_before_fs_read() {
    let data = FixtureData::open().expect("approved bundle must validate");
    let mut resource = data.resource.clone();
    resource.allow_only([String::from("exd/world.exh")].into_iter().collect());
    assert!(resource.read("exd/root.exl").is_err());
    assert!(resource.read("exd/item_1000_en.exd").is_err());
  }
}
