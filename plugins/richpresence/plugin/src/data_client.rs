//! Worker-side consumer for the copied `game.ffxiv.data` capability.
//!
//! This module intentionally contains no SDK objects.  `DataCapability` is the
//! small, owned hand-off made at plugin start; `DataClient` and all projection
//! values belong to the worker.

use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION, AnStatus, AnStr
};
use andromeda_ffxiv_api::data_abi::{
  AN_FFXIV_DERIVED_ORDINAL_BASE, AN_FFXIV_FIELD_DERIVED, AN_FFXIV_NO_SUBROW, AN_FFXIV_ROW_KEY_HAS_SUBROW,
  AN_FFXIV_VALUE_BOOL, AN_FFXIV_VALUE_F32_BITS, AN_FFXIV_VALUE_SESTRING_BYTES, AN_FFXIV_VALUE_SIGNED8,
  AN_FFXIV_VALUE_SIGNED16, AN_FFXIV_VALUE_SIGNED32, AN_FFXIV_VALUE_SIGNED64, AN_FFXIV_VALUE_UNSIGNED8,
  AN_FFXIV_VALUE_UNSIGNED16, AN_FFXIV_VALUE_UNSIGNED32, AN_FFXIV_VALUE_UNSIGNED64, AnFfxivDataFieldDescriptorsFn,
  AnFfxivDataMetadataV1, AnFfxivDataRowKeysFn, AnFfxivDataRowValuesFn, AnFfxivDataSheetInfoFn, AnFfxivDataSheetNamesFn,
  AnFfxivDataV1, AnFfxivFieldDescriptorV1, AnFfxivFieldValueV1, AnFfxivLanguage, AnFfxivRowKeyV1, AnFfxivSheetPageV1,
  FFXIV_DATA_MAJOR, FFXIV_DATA_MAX_OUTPUT_BYTES, FFXIV_DATA_MINOR, FFXIV_DATA_NAMESPACE
};
use andromeda_ffxiv_sdk::safety::{self, BoundedCountsPolicy, SafetyError};
use andromeda_sdk::{Host, Interface};
use core::ffi::c_void;
use core::mem::size_of;

const SCHEMA_MAJOR: u32 = 1;
const SCHEMA_MINOR: u32 = 0;
const MAX_SHEET_NAME_BYTES: usize = 256;
const MAX_SUPPORTED_LANGUAGE: AnFfxivLanguage = 7;
const MAX_RECORDS: usize = (FFXIV_DATA_MAX_OUTPUT_BYTES as usize) / size_of::<AnFfxivFieldValueV1>();
const MAX_KEY_RECORDS: usize = (FFXIV_DATA_MAX_OUTPUT_BYTES as usize) / size_of::<AnFfxivRowKeyV1>();
const MAX_PAGE_RECORDS: usize = (FFXIV_DATA_MAX_OUTPUT_BYTES as usize) / size_of::<AnFfxivSheetPageV1>();

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct WorldInfo {
  pub(super) id: u32,
  pub(super) name: String,
  pub(super) data_center_id: u32,
  pub(super) data_center_name: String
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct TerritoryInfo {
  pub(super) id: u32,
  pub(super) name: String,
  pub(super) place_name: String,
  pub(super) loading_image_id: u32
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ClassJobInfo {
  pub(super) id: u32,
  pub(super) name: String,
  pub(super) abbreviation: String
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct OnlineStatusInfo {
  pub(super) id: u32,
  pub(super) name: String
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DataClientError {
  Status(AnStatus),
  Schema,
  Malformed,
  MissingRow,
  MissingJoin,
  UnsupportedLanguage
}

impl DataClientError {
  pub(super) fn status(self) -> AnStatus {
    match self {
      Self::Status(status) => status,
      Self::Schema => AN_STATUS_VERSION,
      Self::Malformed => AN_STATUS_INVALID_ARGUMENT,
      Self::MissingRow | Self::MissingJoin => AN_STATUS_NOT_FOUND,
      Self::UnsupportedLanguage => AN_STATUS_UNSUPPORTED
    }
  }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct DataCapability {
  context: usize,
  metadata: andromeda_ffxiv_api::data_abi::AnFfxivDataMetadataFn,
  sheet_names: AnFfxivDataSheetNamesFn,
  field_descriptors: AnFfxivDataFieldDescriptorsFn,
  row_keys: AnFfxivDataRowKeysFn,
  row_values: AnFfxivDataRowValuesFn,
  sheet_info: AnFfxivDataSheetInfoFn
}

impl DataCapability {
  pub(super) fn negotiate(host: &Host<'_>) -> Result<Self, DataClientError> {
    let interface = host
      .query_interface(
        FFXIV_DATA_NAMESPACE,
        FFXIV_DATA_MAJOR,
        FFXIV_DATA_MINOR,
        size_of::<AnFfxivDataV1>() as u32
      )
      .map_err(|status| DataClientError::Status(status.raw()))?;
    Self::from_interface(&interface)
  }

  pub(super) fn from_interface(interface: &Interface<'_>) -> Result<Self, DataClientError> {
    if (interface.header().struct_size as usize) < size_of::<AnFfxivDataV1>() ||
      interface.header().major != FFXIV_DATA_MAJOR ||
      interface.header().minor < FFXIV_DATA_MINOR
    {
      return Err(DataClientError::Schema);
    }
    let table: AnFfxivDataV1 = unsafe { interface.read(0) }.map_err(|status| DataClientError::Status(status.raw()))?;
    Self::from_table(&table, interface.session_context() as usize)
  }

  pub(super) fn from_table(table: &AnFfxivDataV1, context: usize) -> Result<Self, DataClientError> {
    if (table.header.struct_size as usize) < size_of::<AnFfxivDataV1>() ||
      table.header.major != FFXIV_DATA_MAJOR ||
      table.header.minor < FFXIV_DATA_MINOR
    {
      return Err(DataClientError::Schema);
    }
    Ok(Self {
      context,
      metadata: table.metadata.ok_or(DataClientError::Schema)?,
      sheet_names: table.sheet_names.ok_or(DataClientError::Schema)?,
      field_descriptors: table.field_descriptors.ok_or(DataClientError::Schema)?,
      row_keys: table.row_keys.ok_or(DataClientError::Schema)?,
      row_values: table.row_values.ok_or(DataClientError::Schema)?,
      sheet_info: table.sheet_info.ok_or(DataClientError::Schema)?
    })
  }

  pub(super) fn context(&self) -> *mut c_void {
    self.context as *mut c_void
  }
}

#[derive(Debug, Eq, PartialEq)]
struct Metadata {
  generation: u64,
  schema_id: Vec<u8>,
  data_revision: Vec<u8>,
  profile_id: Vec<u8>
}

struct SheetInfo {
  pages: Vec<AnFfxivSheetPageV1>,
  languages: Vec<u8>
}

#[derive(Clone, Copy)]
struct FieldSpec {
  ordinal: u32,
  kind: u32,
  flags: u32
}

struct RowData {
  values: Vec<AnFfxivFieldValueV1>,
  bytes: Vec<u8>
}

/// A worker-only, no-cache client.  Each public lookup validates metadata and
/// re-reads descriptors, page/language information, keys, and values.
#[derive(Debug)]
pub(super) struct DataClient {
  capability: DataCapability,
  metadata: Metadata,
  requested_language: AnFfxivLanguage
}

impl DataClient {
  pub(super) fn discover(
    capability: DataCapability,
    requested_language: AnFfxivLanguage
  ) -> Result<Self, DataClientError> {
    if requested_language > MAX_SUPPORTED_LANGUAGE {
      return Err(DataClientError::UnsupportedLanguage);
    }
    let metadata = read_metadata(&capability, None)?;
    Ok(Self {
      capability,
      metadata,
      requested_language
    })
  }

  pub(super) fn generation(&self) -> u64 {
    self.metadata.generation
  }

  pub(super) fn begin_bundle(&self) -> Result<u64, DataClientError> {
    let metadata = read_metadata(&self.capability, Some(self.metadata.generation))?;
    if metadata.generation != self.metadata.generation ||
      metadata.schema_id != self.metadata.schema_id ||
      metadata.data_revision != self.metadata.data_revision ||
      metadata.profile_id != self.metadata.profile_id
    {
      return Err(DataClientError::Status(AN_STATUS_STALE));
    }
    Ok(metadata.generation)
  }

  pub(super) fn world(&self, id: u32) -> Result<WorldInfo, DataClientError> {
    let generation = self.begin_bundle()?;
    let world = self.fields(
      "World",
      &[
        ("name", AN_FFXIV_VALUE_SESTRING_BYTES),
        ("data_center", AN_FFXIV_VALUE_UNSIGNED8)
      ]
    )?;
    let dc = self.fields("WorldDCGroupType", &[("name", AN_FFXIV_VALUE_SESTRING_BYTES)])?;
    let world_row = self.row("World", id, &world, generation)?;
    let dc_id = scalar(&world_row.values, world[1])? as u32;
    let dc_row = self.row("WorldDCGroupType", dc_id, &dc, generation).map_err(|error| {
      if matches!(error, DataClientError::MissingRow) {
        DataClientError::MissingJoin
      } else {
        error
      }
    })?;
    Ok(WorldInfo {
      id,
      name: text(&world_row, world[0])?,
      data_center_id: dc_id,
      data_center_name: text(&dc_row, dc[0])?
    })
  }

  pub(super) fn territory(&self, id: u32) -> Result<TerritoryInfo, DataClientError> {
    let generation = self.begin_bundle()?;
    let expected = [
      ("name", AN_FFXIV_VALUE_SESTRING_BYTES),
      ("place_name", AN_FFXIV_VALUE_UNSIGNED16),
      ("loading_image", AN_FFXIV_VALUE_UNSIGNED8)
    ];
    let territory = self.fields("TerritoryType", &expected)?;
    let place = self.fields("PlaceName", &[("name", AN_FFXIV_VALUE_SESTRING_BYTES)])?;
    // Keep this row miss typed as `MissingRow`; the plugin's held-only
    // exception is allowed only for this exact TerritoryType lookup, never
    // for the generic NOT_FOUND status produced by the ABI boundary.
    let territory_row = self.row("TerritoryType", id, &territory, generation)?;
    let place_id = scalar(&territory_row.values, territory[1])? as u32;
    let place_row = self.row("PlaceName", place_id, &place, generation).map_err(|error| {
      if matches!(error, DataClientError::MissingRow) {
        DataClientError::MissingJoin
      } else {
        error
      }
    })?;
    Ok(TerritoryInfo {
      id,
      name: text(&territory_row, territory[0])?,
      place_name: text(&place_row, place[0])?,
      loading_image_id: scalar(&territory_row.values, territory[2])? as u32
    })
  }

  pub(super) fn class_job(&self, id: u32) -> Result<ClassJobInfo, DataClientError> {
    let generation = self.begin_bundle()?;
    let fields = self.fields(
      "ClassJob",
      &[
        ("name", AN_FFXIV_VALUE_SESTRING_BYTES),
        ("abbreviation", AN_FFXIV_VALUE_SESTRING_BYTES)
      ]
    )?;
    let row = self.row("ClassJob", id, &fields, generation)?;
    Ok(ClassJobInfo {
      id,
      name: text(&row, fields[0])?,
      abbreviation: text(&row, fields[1])?
    })
  }

  pub(super) fn online_status(&self, id: u32) -> Result<OnlineStatusInfo, DataClientError> {
    let generation = self.begin_bundle()?;
    let fields = self.fields("OnlineStatus", &[("name", AN_FFXIV_VALUE_SESTRING_BYTES)])?;
    let row = self.row("OnlineStatus", id, &fields, generation)?;
    Ok(OnlineStatusInfo {
      id,
      name: text(&row, fields[0])?
    })
  }

  fn fields(&self, sheet: &str, expected: &[(&str, u32)]) -> Result<Vec<FieldSpec>, DataClientError> {
    let bytes = sheet_bytes(sheet)?;
    let mut records = vec![AnFfxivFieldDescriptorV1::default(); MAX_RECORDS.min(1)];
    let mut output_bytes = Vec::new();
    let mut count = 0;
    let mut required = 0;
    let status = unsafe {
      (self.capability.field_descriptors)(
        self.capability.context(),
        self.metadata.generation,
        bytes,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        &mut count,
        &mut required
      )
    };
    safety::accept_probe(status).map_err(DataClientError::Status)?;
    let (record_count, byte_count) =
      safety::bounded_counts(count, required, size_of::<AnFfxivFieldDescriptorV1>(), bounds_policy())
        .map_err(map_safety_error)?;
    records.resize(record_count, AnFfxivFieldDescriptorV1::default());
    output_bytes.resize(byte_count, 0);
    let status = unsafe {
      (self.capability.field_descriptors)(
        self.capability.context(),
        self.metadata.generation,
        bytes,
        records.as_mut_ptr(),
        count,
        output_bytes.as_mut_ptr(),
        output_bytes.len() as u64,
        &mut count,
        &mut required
      )
    };
    safety::require_ok(status).map_err(DataClientError::Status)?;
    if count as usize != record_count || required as usize != byte_count {
      return Err(DataClientError::Malformed);
    }
    let mut found = Vec::with_capacity(expected.len());
    let mut selected_ordinals = Vec::with_capacity(expected.len());
    let mut ordinals = std::collections::HashSet::new();
    for descriptor in &records {
      if !valid_field_flags(descriptor.ordinal, descriptor.flags) ||
        descriptor.reserved != 0 ||
        !ordinals.insert(descriptor.ordinal)
      {
        return Err(DataClientError::Malformed);
      }
    }
    for (path, kind) in expected.iter().copied() {
      let mut match_value = None;
      for descriptor in records.iter() {
        let name =
          safety::bounded_span(&output_bytes, descriptor.name_offset, descriptor.name_len).map_err(map_safety_error)?;
        let name = core::str::from_utf8(name).map_err(|_| DataClientError::Malformed)?;
        if name == path {
          if descriptor.value_kind != kind || match_value.is_some() {
            return Err(DataClientError::Schema);
          }
          match_value = Some(FieldSpec {
            ordinal: descriptor.ordinal,
            kind,
            flags: descriptor.flags
          });
        }
      }
      let field = match_value.ok_or(DataClientError::Schema)?;
      if selected_ordinals.iter().any(|ordinal| *ordinal == field.ordinal) {
        return Err(DataClientError::Schema);
      }
      selected_ordinals.push(field.ordinal);
      found.push(field);
    }
    Ok(found)
  }

  fn sheet_info(&self, sheet: &str) -> Result<SheetInfo, DataClientError> {
    let bytes = sheet_bytes(sheet)?;
    let mut all_pages = Vec::new();
    let mut languages = None;
    let mut offset = 0u32;
    let mut total = None;
    loop {
      let (pages, page_languages, reported_total) = self.sheet_info_chunk(bytes, offset, MAX_PAGE_RECORDS as u32)?;
      if total.get_or_insert(reported_total) != &reported_total || reported_total as usize > MAX_PAGE_RECORDS {
        return Err(DataClientError::Malformed);
      }
      if languages.is_none() {
        languages = Some(page_languages);
      }
      if pages.is_empty() {
        break;
      }
      offset = offset
        .checked_add(pages.len() as u32)
        .ok_or(DataClientError::Malformed)?;
      all_pages.extend(pages);
      if all_pages.len() as u32 >= reported_total {
        break;
      }
    }
    if all_pages.len() as u32 != total.unwrap_or(0) {
      return Err(DataClientError::Malformed);
    }
    Ok(SheetInfo {
      pages: all_pages,
      languages: languages.unwrap_or_default()
    })
  }

  fn sheet_info_chunk(
    &self,
    sheet: AnStr,
    offset: u32,
    limit: u32
  ) -> Result<(Vec<AnFfxivSheetPageV1>, Vec<u8>, u32), DataClientError> {
    let mut page_count = 0;
    let mut language_count = 0;
    let mut total_page_count = 0;
    let status = unsafe {
      (self.capability.sheet_info)(
        self.capability.context(),
        self.metadata.generation,
        sheet,
        offset,
        limit,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        &mut page_count,
        &mut language_count,
        &mut total_page_count
      )
    };
    safety::accept_probe(status).map_err(DataClientError::Status)?;
    let page_bytes = (page_count as usize)
      .checked_mul(size_of::<AnFfxivSheetPageV1>())
      .ok_or(DataClientError::UnsupportedLanguage)?;
    if page_count as usize > MAX_PAGE_RECORDS ||
      language_count as usize > FFXIV_DATA_MAX_OUTPUT_BYTES as usize ||
      page_bytes
        .checked_add(language_count as usize)
        .ok_or(DataClientError::UnsupportedLanguage)? >
        FFXIV_DATA_MAX_OUTPUT_BYTES as usize
    {
      return Err(DataClientError::UnsupportedLanguage);
    }
    let mut pages = vec![AnFfxivSheetPageV1::default(); page_count as usize];
    let mut languages = vec![0u8; language_count as usize];
    let status = unsafe {
      (self.capability.sheet_info)(
        self.capability.context(),
        self.metadata.generation,
        sheet,
        offset,
        limit,
        pages.as_mut_ptr(),
        page_count,
        languages.as_mut_ptr(),
        language_count,
        &mut page_count,
        &mut language_count,
        &mut total_page_count
      )
    };
    safety::require_ok(status).map_err(DataClientError::Status)?;
    if page_count as usize != pages.len() || language_count as usize != languages.len() || total_page_count < page_count
    {
      return Err(DataClientError::Malformed);
    }
    Ok((pages, languages, total_page_count))
  }

  fn language(&self, sheet: &str) -> Result<(SheetInfo, AnFfxivLanguage), DataClientError> {
    let info = self.sheet_info(sheet)?;
    if info
      .languages
      .iter()
      .any(|language| u32::from(*language) == self.requested_language)
    {
      return Ok((info, self.requested_language));
    }
    if info.languages.contains(&0) {
      return Ok((info, 0));
    }
    Err(DataClientError::UnsupportedLanguage)
  }

  fn row(&self, sheet: &str, id: u32, fields: &[FieldSpec], generation: u64) -> Result<RowData, DataClientError> {
    let (info, language) = self.language(sheet)?;
    let subrow = find_row(
      &self.capability,
      self.metadata.generation,
      sheet,
      language,
      &info.pages,
      id
    )?;
    let sheet_bytes = sheet_bytes(sheet)?;
    let mut values = vec![AnFfxivFieldValueV1::default(); MAX_RECORDS.min(1)];
    let mut bytes = Vec::new();
    let mut count = 0;
    let mut required = 0;
    let status = unsafe {
      (self.capability.row_values)(
        self.capability.context(),
        generation,
        sheet_bytes,
        language,
        id,
        subrow,
        core::ptr::null_mut(),
        0,
        core::ptr::null_mut(),
        0,
        &mut count,
        &mut required
      )
    };
    safety::accept_probe(status).map_err(DataClientError::Status)?;
    let (record_count, byte_count) =
      safety::bounded_counts(count, required, size_of::<AnFfxivFieldValueV1>(), bounds_policy())
        .map_err(map_safety_error)?;
    values.resize(record_count, AnFfxivFieldValueV1::default());
    bytes.resize(byte_count, 0);
    let status = unsafe {
      (self.capability.row_values)(
        self.capability.context(),
        generation,
        sheet_bytes,
        language,
        id,
        subrow,
        values.as_mut_ptr(),
        count,
        bytes.as_mut_ptr(),
        bytes.len() as u64,
        &mut count,
        &mut required
      )
    };
    safety::require_ok(status).map_err(DataClientError::Status)?;
    if count as usize != record_count || required as usize != byte_count {
      return Err(DataClientError::Malformed);
    }
    validate_values(&values, &bytes)?;
    for field in fields {
      if values.iter().filter(|value| value.ordinal == field.ordinal).count() != 1 {
        return Err(DataClientError::Schema);
      }
      if values
        .iter()
        .any(|value| value.ordinal == field.ordinal && (value.value_kind != field.kind || value.flags != field.flags))
      {
        return Err(DataClientError::Schema);
      }
    }
    Ok(RowData { values, bytes })
  }
}

fn read_metadata(capability: &DataCapability, expected: Option<u64>) -> Result<Metadata, DataClientError> {
  let expected_generation = expected.unwrap_or(0);
  let mut metadata = AnFfxivDataMetadataV1::default();
  let mut count = 0;
  let mut required = 0;
  let status = unsafe {
    (capability.metadata)(
      capability.context(),
      expected_generation,
      core::ptr::null_mut(),
      0,
      core::ptr::null_mut(),
      0,
      &mut count,
      &mut required
    )
  };
  safety::accept_probe(status).map_err(DataClientError::Status)?;
  if count != 1 ||
    required as usize > FFXIV_DATA_MAX_OUTPUT_BYTES as usize ||
    size_of::<AnFfxivDataMetadataV1>() + required as usize > FFXIV_DATA_MAX_OUTPUT_BYTES as usize
  {
    return Err(DataClientError::Malformed);
  }
  let mut bytes = vec![0u8; required as usize];
  let status = unsafe {
    (capability.metadata)(
      capability.context(),
      expected_generation,
      &mut metadata,
      1,
      bytes.as_mut_ptr(),
      bytes.len() as u64,
      &mut count,
      &mut required
    )
  };
  safety::require_ok(status).map_err(DataClientError::Status)?;
  if count != 1 ||
    required as usize != bytes.len() ||
    metadata.flags != 0 ||
    metadata.reserved != 0 ||
    metadata.generation == 0 ||
    metadata.sheet_count as usize > MAX_PAGE_RECORDS
  {
    return Err(DataClientError::Malformed);
  }
  if metadata.schema_major != SCHEMA_MAJOR || metadata.schema_minor != SCHEMA_MINOR {
    return Err(DataClientError::Schema);
  }
  let schema = metadata_span(&bytes, metadata.schema_id_offset, metadata.schema_id_len)?;
  let revision = metadata_span(&bytes, metadata.data_revision_offset, metadata.data_revision_len)?;
  let profile = metadata_span(&bytes, metadata.profile_id_offset, metadata.profile_id_len)?;
  if schema.0 != 0 ||
    schema
      .1
      .len()
      .checked_add(revision.1.len())
      .and_then(|length| length.checked_add(profile.1.len())) !=
      Some(bytes.len()) ||
    schema.0.checked_add(schema.1.len()) != Some(revision.0) ||
    revision.0.checked_add(revision.1.len()) != Some(profile.0)
  {
    return Err(DataClientError::Malformed);
  }
  if core::str::from_utf8(schema.1).is_err() ||
    core::str::from_utf8(revision.1).is_err() ||
    core::str::from_utf8(profile.1).is_err()
  {
    return Err(DataClientError::Schema);
  }
  Ok(Metadata {
    generation: metadata.generation,
    schema_id: schema.1.to_vec(),
    data_revision: revision.1.to_vec(),
    profile_id: profile.1.to_vec()
  })
}

fn metadata_span<'a>(bytes: &'a [u8], offset: u64, len: u64) -> Result<(usize, &'a [u8]), DataClientError> {
  if len == 0 {
    return Err(DataClientError::Malformed);
  }
  let start = usize::try_from(offset).map_err(|_| DataClientError::Malformed)?;
  let span = safety::bounded_span(bytes, offset, len).map_err(map_safety_error)?;
  Ok((start, span))
}

fn find_row(
  capability: &DataCapability,
  generation: u64,
  sheet: &str,
  language: AnFfxivLanguage,
  pages: &[AnFfxivSheetPageV1],
  id: u32
) -> Result<u32, DataClientError> {
  let sheet = sheet_bytes(sheet)?;
  let mut scanned = 0usize;
  for page in pages {
    let end = page
      .page_start
      .checked_add(page.page_count)
      .ok_or(DataClientError::Malformed)?;
    if id < page.page_start || id >= end {
      continue;
    }
    let mut offset = 0u32;
    loop {
      if scanned >= MAX_KEY_RECORDS {
        return Err(DataClientError::Malformed);
      }
      let capacity = MAX_KEY_RECORDS.min(16_384);
      let mut keys = vec![AnFfxivRowKeyV1::default(); capacity];
      let mut count = 0;
      let status = unsafe {
        (capability.row_keys)(
          capability.context(),
          generation,
          sheet,
          language,
          page.page_start,
          offset,
          capacity as u32,
          keys.as_mut_ptr(),
          capacity as u32,
          &mut count
        )
      };
      if status == AN_STATUS_NOT_FOUND {
        break;
      }
      safety::require_ok(status).map_err(DataClientError::Status)?;
      if count as usize > capacity {
        return Err(DataClientError::Malformed);
      }
      if count == 0 {
        return Err(DataClientError::MissingRow);
      }
      for key in keys.iter().take(count as usize) {
        if key.reserved != 0 ||
          (key.subrow_id == AN_FFXIV_NO_SUBROW && key.flags != 0) ||
          (key.subrow_id != AN_FFXIV_NO_SUBROW && key.flags != AN_FFXIV_ROW_KEY_HAS_SUBROW)
        {
          return Err(DataClientError::Malformed);
        }
        if key.row_id == id {
          return Ok(key.subrow_id);
        }
      }
      scanned = scanned.checked_add(count as usize).ok_or(DataClientError::Malformed)?;
      if count < capacity as u32 {
        break;
      }
      offset = offset.checked_add(count).ok_or(DataClientError::Malformed)?;
    }
  }
  Err(DataClientError::MissingRow)
}

fn valid_field_flags(ordinal: u32, flags: u32) -> bool {
  if ordinal >= AN_FFXIV_DERIVED_ORDINAL_BASE {
    flags == AN_FFXIV_FIELD_DERIVED
  } else {
    flags == 0
  }
}

fn validate_values(values: &[AnFfxivFieldValueV1], bytes: &[u8]) -> Result<(), DataClientError> {
  let mut ordinals = Vec::new();
  for value in values {
    if !valid_field_flags(value.ordinal, value.flags) || value.reserved != 0 || ordinals.contains(&value.ordinal) {
      return Err(DataClientError::Malformed);
    }
    ordinals.push(value.ordinal);
    match value.value_kind {
      AN_FFXIV_VALUE_SESTRING_BYTES => {
        safety::bounded_span(bytes, value.bytes_offset, value.bytes_len).map_err(map_safety_error)?;
        if value.value_u64 != 0 {
          return Err(DataClientError::Malformed);
        }
      }
      AN_FFXIV_VALUE_BOOL |
      AN_FFXIV_VALUE_SIGNED8 |
      AN_FFXIV_VALUE_SIGNED16 |
      AN_FFXIV_VALUE_SIGNED32 |
      AN_FFXIV_VALUE_SIGNED64 |
      AN_FFXIV_VALUE_UNSIGNED8 |
      AN_FFXIV_VALUE_UNSIGNED16 |
      AN_FFXIV_VALUE_UNSIGNED32 |
      AN_FFXIV_VALUE_UNSIGNED64 |
      AN_FFXIV_VALUE_F32_BITS => {
        if value.bytes_offset != 0 || value.bytes_len != 0 {
          return Err(DataClientError::Malformed);
        }
        if (value.value_kind == AN_FFXIV_VALUE_BOOL && value.value_u64 > 1) ||
          (value.value_kind == AN_FFXIV_VALUE_UNSIGNED8 && value.value_u64 > u64::from(u8::MAX)) ||
          (value.value_kind == AN_FFXIV_VALUE_UNSIGNED16 && value.value_u64 > u64::from(u16::MAX)) ||
          (value.value_kind == AN_FFXIV_VALUE_UNSIGNED32 && value.value_u64 > u64::from(u32::MAX))
        {
          return Err(DataClientError::Malformed);
        }
      }
      _ => return Err(DataClientError::Schema)
    }
  }
  Ok(())
}

fn scalar(values: &[AnFfxivFieldValueV1], field: FieldSpec) -> Result<u64, DataClientError> {
  values
    .iter()
    .find(|value| value.ordinal == field.ordinal && value.value_kind == field.kind && value.flags == field.flags)
    .map(|value| value.value_u64)
    .ok_or(DataClientError::Schema)
}

fn text(row: &RowData, field: FieldSpec) -> Result<String, DataClientError> {
  let value = row
    .values
    .iter()
    .find(|value| value.ordinal == field.ordinal && value.value_kind == field.kind && value.flags == field.flags)
    .ok_or(DataClientError::Schema)?;
  let encoded = safety::bounded_span(&row.bytes, value.bytes_offset, value.bytes_len).map_err(map_safety_error)?;
  safety::decode_text(encoded).map_err(map_safety_error)
}

fn bounds_policy() -> BoundedCountsPolicy {
  BoundedCountsPolicy {
    max_output_bytes: FFXIV_DATA_MAX_OUTPUT_BYTES as usize,
    reject_zero_records: true
  }
}

fn map_safety_error(error: SafetyError) -> DataClientError {
  match error {
    SafetyError::Malformed => DataClientError::Malformed,
    SafetyError::LimitExceeded => DataClientError::UnsupportedLanguage
  }
}

fn sheet_bytes(sheet: &str) -> Result<AnStr, DataClientError> {
  if sheet.len() > MAX_SHEET_NAME_BYTES || sheet.as_bytes().contains(&0) {
    return Err(DataClientError::Malformed);
  }
  Ok(AnStr {
    ptr: sheet.as_ptr(),
    len: sheet.len() as u64
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use andromeda_abi::AnHeader;
  use core::ptr;
  use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU64, Ordering};
  const INPUT_MANIFEST_SHA256: &str = "f45417d85743fec614c95a398ce802bd437eaa90577c0a44f3a7aeca9259fa8f";

  struct FakeState {
    status: AtomicI32,
    generation: AtomicU64,
    no_none: AtomicBool,
    no_join: AtomicBool,
    malformed: AtomicBool,
    bad_schema: AtomicBool,
    recovered: AtomicBool,
    field_fault: AtomicU8,
    change_revision: AtomicBool,
    change_profile: AtomicBool,
    change_schema: AtomicBool,
    metadata_layout: AtomicU8,
    alias_class_job: AtomicBool,
    oversized_probe: AtomicBool,
    inconsistent_copy: AtomicBool,
    bad_descriptor_span: AtomicBool,
    bad_value_span: AtomicBool,
    row_values_error: AtomicBool,
    descriptor_copy_calls: AtomicU64,
    last_key_language: AtomicU64,
    last_value_language: AtomicU64
  }

  fn state(context: *mut c_void) -> &'static FakeState {
    unsafe { &*(context as *const FakeState) }
  }

  fn gate(context: *mut c_void, expected: u64) -> Result<&'static FakeState, AnStatus> {
    let state = state(context);
    let status = state.status.load(Ordering::Acquire);
    if status != AN_OK {
      return Err(status);
    }
    let generation = state.generation.load(Ordering::Acquire);
    if expected != 0 && expected != generation {
      return Err(AN_STATUS_STALE);
    }
    Ok(state)
  }

  unsafe extern "C" fn fake_metadata(
    context: *mut c_void,
    expected: u64,
    out: *mut AnFfxivDataMetadataV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    let state = match gate(context, expected) {
      Ok(state) => state,
      Err(status) => return status
    };
    let revision: &[u8] = if state.change_revision.load(Ordering::Acquire) {
      b"revision-new"
    } else {
      b"revision"
    };
    let profile: &[u8] = if state.change_profile.load(Ordering::Acquire) {
      b"profile-new"
    } else {
      b"profile"
    };
    let alternate_manifest = [b'0'; 64];
    let manifest = if state.change_schema.load(Ordering::Acquire) {
      &alternate_manifest[..]
    } else if state.recovered.load(Ordering::Acquire) {
      andromeda_ffxiv_api::data_abi::RECOVERED_33_SHEET_SCHEMA.as_bytes()
    } else {
      INPUT_MANIFEST_SHA256.as_bytes()
    };
    let total = manifest.len() + revision.len() + profile.len();
    let revision_offset = manifest.len();
    let profile_offset = manifest.len() + revision.len();
    unsafe {
      count.write(1);
      required.write(total as u64);
    }
    if capacity < 1 || bytes_capacity < total as u64 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    if out.is_null() || bytes.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe {
      ptr::copy_nonoverlapping(manifest.as_ptr(), bytes, manifest.len());
      ptr::copy_nonoverlapping(revision.as_ptr(), bytes.add(revision_offset), revision.len());
      ptr::copy_nonoverlapping(profile.as_ptr(), bytes.add(profile_offset), profile.len());
      let layout = state.metadata_layout.load(Ordering::Acquire);
      let (schema_id_offset, data_revision_offset, profile_id_offset) = match layout {
        1 => (0, revision_offset.saturating_sub(1), profile_offset),
        2 => (0, profile_offset, revision_offset),
        _ => (0, revision_offset, profile_offset)
      };
      out.write(AnFfxivDataMetadataV1 {
        generation: state.generation.load(Ordering::Acquire),
        schema_major: if state.bad_schema.load(Ordering::Acquire) {
          2
        } else {
          SCHEMA_MAJOR
        },
        schema_minor: SCHEMA_MINOR,
        flags: 0,
        reserved: 0,
        sheet_count: 6,
        schema_id_offset,
        schema_id_len: manifest.len() as u64,
        data_revision_offset: data_revision_offset as u64,
        data_revision_len: revision.len() as u64,
        profile_id_offset: profile_id_offset as u64,
        profile_id_len: profile.len() as u64
      });
    }
    AN_OK
  }

  fn sheet_name(sheet: AnStr) -> &'static str {
    let bytes = unsafe { core::slice::from_raw_parts(sheet.ptr, sheet.len as usize) };
    match bytes {
      b"World" => "World",
      b"WorldDCGroupType" => "WorldDCGroupType",
      b"TerritoryType" => "TerritoryType",
      b"PlaceName" => "PlaceName",
      b"ClassJob" => "ClassJob",
      b"OnlineStatus" => "OnlineStatus",
      _ => "unknown"
    }
  }

  fn descriptor_list(sheet: &str, alias_class_job: bool) -> Vec<(&'static str, u32, u32)> {
    match sheet {
      "World" => vec![
        ("name", 1, AN_FFXIV_VALUE_SESTRING_BYTES),
        ("data_center", 4, AN_FFXIV_VALUE_UNSIGNED8),
      ],
      "WorldDCGroupType" => vec![("name", 3, AN_FFXIV_VALUE_SESTRING_BYTES)],
      "TerritoryType" => vec![
        ("name", 2, AN_FFXIV_VALUE_SESTRING_BYTES),
        ("place_name", 5, AN_FFXIV_VALUE_UNSIGNED16),
        ("loading_image", 7, AN_FFXIV_VALUE_UNSIGNED8),
      ],
      "PlaceName" => vec![("name", 9, AN_FFXIV_VALUE_SESTRING_BYTES)],
      "ClassJob" => vec![
        ("name", 0, AN_FFXIV_VALUE_SESTRING_BYTES),
        (
          "abbreviation",
          if alias_class_job { 0 } else { 1 },
          AN_FFXIV_VALUE_SESTRING_BYTES
        ),
      ],
      "OnlineStatus" => vec![("name", 6, AN_FFXIV_VALUE_SESTRING_BYTES)],
      _ => vec![]
    }
  }

  unsafe extern "C" fn fake_descriptors(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    out: *mut AnFfxivFieldDescriptorV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    let state = match gate(context, expected) {
      Ok(state) => state,
      Err(status) => return status
    };
    if state.oversized_probe.load(Ordering::Acquire) {
      unsafe {
        count.write((FFXIV_DATA_MAX_OUTPUT_BYTES as usize / size_of::<AnFfxivFieldDescriptorV1>()) as u32 + 1);
        required.write(1);
      }
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let mut entries = descriptor_list(sheet_name(sheet), state.alias_class_job.load(Ordering::Acquire));
    if state.field_fault.load(Ordering::Acquire) == 6 {
      entries.retain(|(name, _, _)| *name != "loading_image");
    }
    if state.recovered.load(Ordering::Acquire) {
      for (_, ordinal, _) in &mut entries {
        *ordinal = recovered_ordinal(sheet_name(sheet), *ordinal);
      }
    }
    let byte_count: usize = entries.iter().map(|(name, _, _)| name.len()).sum();
    let copying = capacity != 0 || bytes_capacity != 0;
    if copying {
      state.descriptor_copy_calls.fetch_add(1, Ordering::AcqRel);
    }
    let reported_count = if copying && state.inconsistent_copy.load(Ordering::Acquire) {
      entries.len() as u32 + 1
    } else {
      entries.len() as u32
    };
    unsafe {
      count.write(reported_count);
      required.write(byte_count as u64);
    }
    if capacity < entries.len() as u32 || bytes_capacity < byte_count as u64 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let mut offset = 0usize;
    for (index, (name, ordinal, kind)) in entries.iter().enumerate() {
      unsafe {
        ptr::copy_nonoverlapping(name.as_ptr(), bytes.add(offset), name.len());
        out.add(index).write(AnFfxivFieldDescriptorV1 {
          ordinal: *ordinal,
          value_kind: *kind,
          flags: match state.field_fault.load(Ordering::Acquire) {
            1 => 2,
            2 => 0,
            3 => AN_FFXIV_FIELD_DERIVED,
            _ => {
              if *ordinal >= AN_FFXIV_DERIVED_ORDINAL_BASE {
                AN_FFXIV_FIELD_DERIVED
              } else {
                0
              }
            }
          },
          reserved: 0,
          name_offset: if state.bad_descriptor_span.load(Ordering::Acquire) && index == 0 {
            byte_count as u64 + 1
          } else {
            offset as u64
          },
          name_len: name.len() as u64
        });
      }
      offset += name.len();
    }
    AN_OK
  }

  unsafe extern "C" fn fake_sheet_info(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    _offset: u32,
    _limit: u32,
    pages: *mut AnFfxivSheetPageV1,
    page_capacity: u32,
    languages: *mut u8,
    language_capacity: u32,
    page_count: *mut u32,
    language_count: *mut u32,
    total: *mut u32
  ) -> AnStatus {
    let state = match gate(context, expected) {
      Ok(state) => state,
      Err(status) => return status
    };
    if sheet_name(sheet) == "unknown" {
      return AN_STATUS_NOT_FOUND;
    }
    let language_count_value = if state.no_none.load(Ordering::Acquire) { 1 } else { 2 };
    unsafe {
      page_count.write(1);
      language_count.write(language_count_value);
      total.write(1);
    }
    if page_capacity < 1 || language_capacity < language_count_value {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    unsafe {
      pages.write(AnFfxivSheetPageV1 {
        page_start: 1,
        page_count: 100
      });
      languages.write(1);
      if language_count_value == 2 {
        languages.add(1).write(0);
      }
    }
    AN_OK
  }

  fn key_id(sheet: &str) -> u32 {
    match sheet {
      "World" => 42,
      "WorldDCGroupType" => 7,
      "TerritoryType" => 77,
      "PlaceName" => 9,
      "ClassJob" => 3,
      "OnlineStatus" => 4,
      _ => 0
    }
  }

  unsafe extern "C" fn fake_keys(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    language: AnFfxivLanguage,
    _page: u32,
    offset: u32,
    limit: u32,
    out: *mut AnFfxivRowKeyV1,
    capacity: u32,
    count: *mut u32
  ) -> AnStatus {
    let state = match gate(context, expected) {
      Ok(state) => state,
      Err(status) => return status
    };
    state.last_key_language.store(u64::from(language), Ordering::Release);
    if state.no_join.load(Ordering::Acquire) && sheet_name(sheet) == "PlaceName" {
      unsafe {
        count.write(0);
      }
      return AN_OK;
    }
    let present = offset == 0 && limit > 0 && capacity > 0;
    unsafe {
      count.write(if present { 1 } else { 0 });
    }
    if !present {
      return AN_OK;
    }
    unsafe {
      out.write(AnFfxivRowKeyV1 {
        row_id: key_id(sheet_name(sheet)),
        subrow_id: AN_FFXIV_NO_SUBROW,
        flags: 0,
        reserved: 0
      });
    }
    AN_OK
  }

  fn string_value(
    ordinal: u32,
    bytes: &[u8],
    offset: &mut usize,
    output: &mut Vec<AnFfxivFieldValueV1>,
    copied: &mut Vec<u8>
  ) {
    let start = *offset;
    copied.extend_from_slice(bytes);
    *offset += bytes.len();
    output.push(AnFfxivFieldValueV1 {
      ordinal,
      value_kind: AN_FFXIV_VALUE_SESTRING_BYTES,
      flags: 0,
      reserved: 0,
      value_u64: 0,
      bytes_offset: start as u64,
      bytes_len: bytes.len() as u64
    });
  }

  unsafe extern "C" fn fake_values(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    language: AnFfxivLanguage,
    row: u32,
    _subrow: u32,
    out: *mut AnFfxivFieldValueV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    let state = match gate(context, expected) {
      Ok(state) => state,
      Err(status) => return status
    };
    state.last_value_language.store(u64::from(language), Ordering::Release);
    if state.row_values_error.load(Ordering::Acquire) {
      return AN_STATUS_REVOKED;
    }
    if row != key_id(sheet_name(sheet)) {
      return AN_STATUS_NOT_FOUND;
    }
    let malformed = state.malformed.load(Ordering::Acquire);
    let bad_name = if malformed { &[0x02][..] } else { b"World \x02\x55\x02\xaa\x03One" };
    let mut values = Vec::new();
    let mut copied = Vec::new();
    let mut offset = 0usize;
    match sheet_name(sheet) {
      "World" => {
        string_value(1, bad_name, &mut offset, &mut values, &mut copied);
        values.push(AnFfxivFieldValueV1 {
          ordinal: 4,
          value_kind: AN_FFXIV_VALUE_UNSIGNED8,
          value_u64: 7,
          ..Default::default()
        });
      }
      "WorldDCGroupType" => string_value(3, b"Crystal DC", &mut offset, &mut values, &mut copied),
      "TerritoryType" => {
        string_value(2, b"Territory", &mut offset, &mut values, &mut copied);
        values.push(AnFfxivFieldValueV1 {
          ordinal: 5,
          value_kind: AN_FFXIV_VALUE_UNSIGNED16,
          value_u64: 9,
          ..Default::default()
        });
        values.push(AnFfxivFieldValueV1 {
          ordinal: 7,
          value_kind: AN_FFXIV_VALUE_UNSIGNED8,
          value_u64: 23,
          ..Default::default()
        });
      }
      "PlaceName" => string_value(9, b"Place Nine", &mut offset, &mut values, &mut copied),
      "ClassJob" => {
        string_value(0, b"Paladin", &mut offset, &mut values, &mut copied);
        string_value(1, b"PLD", &mut offset, &mut values, &mut copied);
      }
      "OnlineStatus" => string_value(6, b"Online", &mut offset, &mut values, &mut copied),
      _ => return AN_STATUS_NOT_FOUND
    }
    if state.recovered.load(Ordering::Acquire) {
      for value in &mut values {
        value.ordinal = recovered_ordinal(sheet_name(sheet), value.ordinal);
        if value.ordinal >= AN_FFXIV_DERIVED_ORDINAL_BASE {
          value.flags = AN_FFXIV_FIELD_DERIVED;
        }
      }
    }
    if state.bad_value_span.load(Ordering::Acquire) {
      values[0].bytes_offset = copied.len() as u64 + 1;
      values[0].bytes_len = 1;
    }
    for value in &mut values {
      match state.field_fault.load(Ordering::Acquire) {
        4 => value.flags = 2,
        5 => value.flags = 0,
        7 if value.ordinal >= AN_FFXIV_DERIVED_ORDINAL_BASE => value.ordinal += 1,
        8 if value.value_kind == AN_FFXIV_VALUE_UNSIGNED8 => value.value_u64 = 256,
        _ => {}
      }
    }
    unsafe {
      count.write(values.len() as u32);
      required.write(copied.len() as u64);
    }
    if capacity < values.len() as u32 || bytes_capacity < copied.len() as u64 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    for (index, value) in values.iter().enumerate() {
      unsafe {
        out.add(index).write(*value);
      }
    }
    if !copied.is_empty() {
      unsafe {
        ptr::copy_nonoverlapping(copied.as_ptr(), bytes, copied.len());
      }
    }
    AN_OK
  }

  unsafe extern "C" fn fake_sheet_names(
    _context: *mut c_void,
    _expected: u64,
    _page: u32,
    _limit: u32,
    _out: *mut andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1,
    _capacity: u32,
    _bytes: *mut u8,
    _bytes_capacity: u64,
    _count: *mut u32,
    _required: *mut u64
  ) -> AnStatus {
    AN_STATUS_NOT_READY
  }

  fn table(row_values: Option<AnFfxivDataRowValuesFn>) -> AnFfxivDataV1 {
    AnFfxivDataV1 {
      header: AnHeader {
        struct_size: size_of::<AnFfxivDataV1>() as u32,
        major: FFXIV_DATA_MAJOR,
        minor: FFXIV_DATA_MINOR
      },
      metadata: Some(fake_metadata),
      sheet_names: Some(fake_sheet_names),
      field_descriptors: Some(fake_descriptors),
      row_keys: Some(fake_keys),
      row_values,
      sheet_info: Some(fake_sheet_info)
    }
  }

  fn make_client(state: &FakeState, requested_language: u32) -> DataClient {
    let capability = DataCapability::from_table(&table(Some(fake_values)), state as *const _ as usize).unwrap();
    DataClient::discover(capability, requested_language).unwrap()
  }

  fn fresh() -> FakeState {
    FakeState {
      status: AtomicI32::new(AN_OK),
      generation: AtomicU64::new(7),
      no_none: AtomicBool::new(false),
      no_join: AtomicBool::new(false),
      malformed: AtomicBool::new(false),
      bad_schema: AtomicBool::new(false),
      recovered: AtomicBool::new(false),
      field_fault: AtomicU8::new(0),
      change_revision: AtomicBool::new(false),
      change_profile: AtomicBool::new(false),
      change_schema: AtomicBool::new(false),
      metadata_layout: AtomicU8::new(0),
      alias_class_job: AtomicBool::new(false),
      oversized_probe: AtomicBool::new(false),
      inconsistent_copy: AtomicBool::new(false),
      bad_descriptor_span: AtomicBool::new(false),
      bad_value_span: AtomicBool::new(false),
      row_values_error: AtomicBool::new(false),
      descriptor_copy_calls: AtomicU64::new(0),
      last_key_language: AtomicU64::new(u64::MAX),
      last_value_language: AtomicU64::new(u64::MAX)
    }
  }

  #[test]
  fn recovered_schema_negotiates_physical_and_derived_semantics() {
    let state = fresh();
    state.recovered.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    let territory = client.territory(77).unwrap();
    assert_eq!(territory.place_name, "Place Nine");
    assert_eq!(territory.loading_image_id, 23);
    assert_eq!(client.world(42).unwrap().data_center_name, "Crystal DC");
    assert_eq!(client.class_job(3).unwrap().abbreviation, "PLD");
    assert_eq!(client.online_status(4).unwrap().name, "Online");
    state.recovered.store(false, Ordering::Release);
    assert_eq!(
      client.territory(77).unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );
    println!("RECOVERED_33_PLUGIN_DATA_BODY_DONE schema=negotiated loading_image=derived family_change=stale");
  }

  fn recovered_ordinal(sheet: &str, ordinal: u32) -> u32 {
    match (sheet, ordinal) {
      ("TerritoryType", 7) => AN_FFXIV_DERIVED_ORDINAL_BASE,
      ("World", 1) | ("WorldDCGroupType", 3) => 0,
      ("World", 4) => 2,
      ("TerritoryType", 2) | ("PlaceName", 9) => 0,
      ("OnlineStatus", 6) => 2,
      _ => ordinal
    }
  }

  #[test]
  fn semantic_fields_reject_missing_projection_and_malformed_flags_on_both_sides() {
    for fault in 1..=8 {
      let state = fresh();
      state.recovered.store(true, Ordering::Release);
      let client = make_client(&state, 1);
      assert_eq!(client.territory(77).unwrap().loading_image_id, 23);
      state.field_fault.store(fault, Ordering::Release);
      assert!(client.territory(77).is_err(), "fault {fault}");
    }
    let state = fresh();
    state.change_schema.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(
      client.territory(77).unwrap().loading_image_id,
      23,
      "opaque schema identity with valid semantic descriptors"
    );
    println!("DATA_SEMANTIC_BODY_DONE missing_flags_ordinals_ranges=rejected schema_identity=opaque");
  }

  #[test]
  fn fake_table_projects_all_families_and_both_joins() {
    let state = fresh();
    let client = make_client(&state, 1);
    assert_eq!(
      client.world(42).unwrap(),
      WorldInfo {
        id: 42,
        name: "World One".into(),
        data_center_id: 7,
        data_center_name: "Crystal DC".into()
      }
    );
    assert_eq!(
      client.territory(77).unwrap(),
      TerritoryInfo {
        id: 77,
        name: "Territory".into(),
        place_name: "Place Nine".into(),
        loading_image_id: 23
      }
    );
    assert_eq!(
      client.class_job(3).unwrap(),
      ClassJobInfo {
        id: 3,
        name: "Paladin".into(),
        abbreviation: "PLD".into()
      }
    );
    assert_eq!(
      client.online_status(4).unwrap(),
      OnlineStatusInfo {
        id: 4,
        name: "Online".into()
      }
    );
    assert_eq!(state.last_key_language.load(Ordering::Acquire), 1);
    assert_eq!(state.last_value_language.load(Ordering::Acquire), 1);
    assert_eq!(client.generation(), 7);
    println!("PHASE_B_POSITIVE_BODY: four families and both joins");
  }

  #[test]
  fn fake_table_rejects_header_callbacks_and_capacity_contract() {
    let state = fresh();
    let mut missing = table(None);
    assert!(matches!(
      DataCapability::from_table(&missing, &state as *const _ as usize),
      Err(DataClientError::Schema)
    ));
    missing.header.struct_size -= 1;
    assert!(matches!(
      DataCapability::from_table(&missing, &state as *const _ as usize),
      Err(DataClientError::Schema)
    ));
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap().data_center_id, 7);

    let state = fresh();
    state.oversized_probe.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap_err(), DataClientError::UnsupportedLanguage);
    assert_eq!(state.descriptor_copy_calls.load(Ordering::Acquire), 0);

    let state = fresh();
    state.inconsistent_copy.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap_err(), DataClientError::Malformed);

    let state = fresh();
    state.bad_descriptor_span.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap_err(), DataClientError::Malformed);

    let state = fresh();
    state.bad_value_span.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap_err(), DataClientError::Malformed);

    let state = fresh();
    let client = make_client(&state, 1);
    state.row_values_error.store(true, Ordering::Release);
    assert_eq!(
      client.online_status(4).unwrap_err(),
      DataClientError::Status(AN_STATUS_REVOKED)
    );

    let state = fresh();
    state.alias_class_job.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.class_job(3).unwrap_err(), DataClientError::Malformed);
  }

  #[test]
  fn fake_table_fails_closed_for_lifecycle_schema_language_join_and_payload() {
    let state = fresh();
    let client = make_client(&state, 1);
    state.status.store(AN_STATUS_STALE, Ordering::Release);
    assert_eq!(
      client.online_status(4).unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );
    state.status.store(AN_STATUS_REVOKED, Ordering::Release);
    assert_eq!(
      client.online_status(4).unwrap_err(),
      DataClientError::Status(AN_STATUS_REVOKED)
    );
    state.status.store(AN_OK, Ordering::Release);
    state.generation.store(8, Ordering::Release);
    assert_eq!(
      client.online_status(4).unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );

    let state = fresh();
    let client = make_client(&state, 1);
    state.change_revision.store(true, Ordering::Release);
    assert_eq!(
      client.begin_bundle().unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );

    let state = fresh();
    let client = make_client(&state, 1);
    state.change_profile.store(true, Ordering::Release);
    assert_eq!(
      client.begin_bundle().unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );

    let state = fresh();
    let client = make_client(&state, 1);
    state.change_schema.store(true, Ordering::Release);
    assert_eq!(
      client.begin_bundle().unwrap_err(),
      DataClientError::Status(AN_STATUS_STALE)
    );

    let state = fresh();
    state.metadata_layout.store(1, Ordering::Release);
    let capability = DataCapability::from_table(&table(Some(fake_values)), &state as *const _ as usize).unwrap();
    assert_eq!(
      DataClient::discover(capability, 1).unwrap_err(),
      DataClientError::Malformed
    );

    let state = fresh();
    state.metadata_layout.store(2, Ordering::Release);
    let capability = DataCapability::from_table(&table(Some(fake_values)), &state as *const _ as usize).unwrap();
    assert_eq!(
      DataClient::discover(capability, 1).unwrap_err(),
      DataClientError::Malformed
    );

    let state = fresh();
    state.bad_schema.store(true, Ordering::Release);
    let capability = DataCapability::from_table(&table(Some(fake_values)), &state as *const _ as usize).unwrap();
    assert_eq!(
      DataClient::discover(capability, 1).unwrap_err(),
      DataClientError::Schema
    );

    let state = fresh();
    state.no_none.store(true, Ordering::Release);
    let client = make_client(&state, 2);
    assert_eq!(
      client.online_status(4).unwrap_err(),
      DataClientError::UnsupportedLanguage
    );

    let state = fresh();
    let client = make_client(&state, 2);
    assert_eq!(client.online_status(4).unwrap().name, "Online");
    assert_eq!(state.last_key_language.load(Ordering::Acquire), 0);
    assert_eq!(state.last_value_language.load(Ordering::Acquire), 0);

    let state = fresh();
    state.bad_schema.store(true, Ordering::Release);
    let capability = DataCapability::from_table(&table(Some(fake_values)), &state as *const _ as usize).unwrap();
    assert_eq!(
      DataClient::discover(capability, 8).unwrap_err(),
      DataClientError::UnsupportedLanguage
    );

    let state = fresh();
    state.no_join.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.territory(77).unwrap_err(), DataClientError::MissingJoin);

    let state = fresh();
    state.malformed.store(true, Ordering::Release);
    let client = make_client(&state, 1);
    assert_eq!(client.world(42).unwrap_err(), DataClientError::Malformed);
  }

  #[test]
  fn se_string_decoder_skips_framed_payloads_and_rejects_controls() {
    assert_eq!(safety::decode_text(b"A\x02\x55\x02\xaa\x03B").unwrap(), "AB");
    assert!(safety::decode_text(b"\x02").is_err());
    assert!(safety::decode_text(b"A\x03B").is_err());
    assert!(safety::decode_text(&[b'A', 0]).is_err());
  }
}
