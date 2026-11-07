//! On-demand Excel access over retained, anchored SqPack handles.
//!
//! This is deliberately adapter-internal.  The stock `ironworks::SqPack` is
//! useful for decoding the published format, but its filesystem resource
//! reopens paths and its index loader silently falls back to index2.  The
//! resource below supplies only the EXD category, keeps all archive leaves
//! anchored to retained directory handles, and turns the fallback into an
//! explicit error instead of allowing the stock index2 panic.

use std::{
  collections::{HashMap, HashSet},
  io::{self, Read, Seek, SeekFrom},
  mem::size_of,
  path::Path,
  str,
  sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering}
  }
};

use ironworks::excel::Mapper;
use ironworks::file::File;
use ironworks::{Error as IronworksError, ErrorValue, Ironworks, Resource};
use ironworks::{excel, sqpack};

use crate::anchored_archive::{AnchoredArchive, AnchoredArchiveError, AnchoredDirectory};
use crate::archive_identity::{ArchiveHandle, ArchiveIdentityError};
use crate::sheet_schema_gate;

const EXD_CATEGORY: u8 = 0x0a;
const BASE_REPOSITORY: u8 = 0;
const MAX_INDEX_CHUNKS: u8 = 8;
const MAX_INDEX_BYTES_PER_CHUNK: usize = 16 * 1024 * 1024;
const MAX_RETAINED_LOGICAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_AGGREGATE_INDEX_CACHE_BYTES: usize = 128 * 1024 * 1024;
const MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
const MAX_CURSOR_READ_BYTES: usize = 1024 * 1024;
const MAX_ROW_VALIDATION_WORKSPACE_BYTES: usize = 64 * 1024 * 1024;
const ROW_VALIDATION_HASH_ENTRY_BYTES: usize = 64;

const SQPACK_DIRECTORY: &str = "sqpack";
const BASE_REPOSITORY_DIRECTORY: &str = "ffxiv";

#[derive(Debug)]
pub(crate) enum SheetReaderOpenError {
  InvalidGeneration,
  Anchor(AnchoredArchiveError)
}

#[derive(Debug)]
pub(crate) enum SheetReaderError {
  InvalidLogicalPath,
  TooLarge,
  MissingRow,
  Unsupported(String),
  Ironworks(IronworksError)
}

impl From<IronworksError> for SheetReaderError {
  fn from(error: IronworksError) -> Self {
    Self::Ironworks(error)
  }
}

#[derive(Debug)]
pub(crate) struct RowRead {
  pub(crate) generation: u64,
  pub(crate) sheet: String,
  pub(crate) language: u8,
  pub(crate) row: u32,
  pub(crate) subrow: Option<u16>,
  /// The bytes are copied directly from the logical EXD row span.  In
  /// particular, this is not the output of `SeString::to_string()`.
  pub(crate) encoded: Box<[u8]>
}

/// The EXH page selected by a data request.  `page_start_id` is also the
/// physical EXD page key; callers must select a page explicitly rather than
/// causing the reader to walk all pages.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SheetPageMetadata {
  pub(crate) page_start_id: u32,
  pub(crate) row_count: u32,
  pub(crate) row_size: u16,
  pub(crate) kind: ironworks::file::exh::SheetKind,
  pub(crate) language: u8
}

/// A row definition found in the requested EXD page.  Subrow IDs are read
/// from the EXD row headers; they are not inferred by probing integer IDs.
#[derive(Debug)]
pub(crate) struct RowDefinition {
  pub(crate) row: u32,
  pub(crate) subrows: Box<[u16]>
}

#[derive(Debug)]
pub(crate) struct EnumeratedPage {
  pub(crate) metadata: SheetPageMetadata,
  pub(crate) rows: Box<[RowDefinition]>
}

/// A production reader is opened only after the unchanged native profile gate
/// has selected the process generation.  This module does not select or relax
/// that profile; `generation` is retained solely to bind later adapter calls.
/// Calls are serialized by `operation`.  B1 has no logical-file byte cache,
/// eviction policy, or request queue; those are B2 service concerns.
pub(crate) struct OnDemandSheetReader {
  schema: crate::sheet_families::SheetFamily,
  generation: u64,
  ironworks: Arc<Ironworks>,
  operation: Mutex<()>,
  #[cfg(any(test, feature = "host-test-seam"))]
  marker_observation_override: Arc<Mutex<Option<String>>>
}

impl OnDemandSheetReader {
  #[cfg(test)]
  pub(crate) fn open(
    game_root: &Path,
    generation: u64,
    version: impl Into<String>
  ) -> Result<Self, SheetReaderOpenError> {
    if generation == 0 {
      return Err(SheetReaderOpenError::InvalidGeneration);
    }

    let root = AnchoredArchive::open_root(game_root).map_err(SheetReaderOpenError::Anchor)?;
    let marker = root.open_file("ffxivgame.ver").map_err(SheetReaderOpenError::Anchor)?;
    Self::open_from_root(
      root,
      marker,
      generation,
      version.into(),
      false,
      crate::sheet_families::SheetFamily::Pinned
    )
  }

  /// Construct from an already admitted root.  The admission marker and all
  /// SqPack descendants therefore share one retained root object; this seam
  /// intentionally does not accept a path and cannot silently reopen it.
  pub(crate) fn open_from_root(
    root: AnchoredArchive,
    marker: ArchiveHandle,
    generation: u64,
    version: String,
    wine_fixture: bool,
    schema: crate::sheet_families::SheetFamily
  ) -> Result<Self, SheetReaderOpenError> {
    let sqpack = root
      .open_directory(SQPACK_DIRECTORY)
      .map_err(SheetReaderOpenError::Anchor)?;
    let repository = sqpack
      .open_directory(BASE_REPOSITORY_DIRECTORY)
      .map_err(SheetReaderOpenError::Anchor)?;
    let marker_observation_override = Arc::new(Mutex::new(None));
    let resource = RetainedSqPackResource::new(
      root,
      sqpack,
      repository,
      marker,
      version,
      marker_observation_override.clone(),
      wine_fixture
    );
    let mut ironworks = Ironworks::new();
    ironworks.add_resource(LimitedResource::new(sqpack::SqPack::new(resource)));

    Ok(Self {
      schema,
      generation,
      ironworks: Arc::new(ironworks),
      operation: Mutex::new(()),
      #[cfg(any(test, feature = "host-test-seam"))]
      marker_observation_override
    })
  }

  #[cfg(test)]
  pub(crate) fn open_for_wine_fixture(
    game_root: &Path,
    generation: u64,
    version: impl Into<String>
  ) -> Result<Self, SheetReaderOpenError> {
    if generation == 0 {
      return Err(SheetReaderOpenError::InvalidGeneration);
    }
    let root = AnchoredArchive::open_root_for_wine_fixture(game_root).map_err(SheetReaderOpenError::Anchor)?;
    let marker = root
      .open_file_for_wine_fixture("ffxivgame.ver")
      .map_err(SheetReaderOpenError::Anchor)?;
    Self::open_from_root_for_wine_fixture(root, marker, generation, version.into())
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn open_from_root_for_wine_fixture(
    root: AnchoredArchive,
    marker: ArchiveHandle,
    generation: u64,
    version: String
  ) -> Result<Self, SheetReaderOpenError> {
    let sqpack = root
      .open_directory_for_wine_fixture(SQPACK_DIRECTORY)
      .map_err(SheetReaderOpenError::Anchor)?;
    let repository = sqpack
      .open_directory_for_wine_fixture(BASE_REPOSITORY_DIRECTORY)
      .map_err(SheetReaderOpenError::Anchor)?;
    let marker_observation_override = Arc::new(Mutex::new(None));
    let resource = RetainedSqPackResource::new(
      root,
      sqpack,
      repository,
      marker,
      version,
      marker_observation_override.clone(),
      true
    );
    let mut ironworks = Ironworks::new();
    ironworks.add_resource(LimitedResource::new(sqpack::SqPack::new(resource)));
    Ok(Self {
      schema: crate::sheet_families::SheetFamily::Pinned,
      generation,
      ironworks: Arc::new(ironworks),
      operation: Mutex::new(()),
      #[cfg(any(test, feature = "host-test-seam"))]
      marker_observation_override
    })
  }

  #[cfg(any(test, feature = "host-test-seam"))]
  pub(crate) fn set_marker_observation_for_test(&self, revision: &str) {
    *self
      .marker_observation_override
      .lock()
      .expect("marker observation control") = Some(revision.to_owned());
  }

  pub(crate) fn generation(&self) -> u64 {
    self.generation
  }

  pub(crate) fn schema(&self) -> crate::sheet_families::SheetFamily {
    self.schema
  }

  /// Read one approved logical path.  Only `exd/root.exl`, EXH, and EXD paths
  /// are admitted by the resource, so this cannot become an eager archive
  /// scan by accident.
  pub(crate) fn read_logical_file(&self, path: &str) -> Result<Vec<u8>, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    self.read_logical_file_unlocked(path)
  }

  /// Return root.exl names supported by the selected family, in deterministic order. The
  /// output budget is charged from scalar counts and string lengths before
  /// any returned `String` or output vector is allocated.
  pub(crate) fn sheet_names(&self) -> Result<Box<[String]>, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    let bytes = self.read_logical_file_unlocked("exd/root.exl")?;
    let mut names = parse_sheet_names(&bytes)?.into_vec();
    names.retain(|name| self.schema.includes(name));
    Ok(names.into_boxed_slice())
  }

  /// Read one EXH page's metadata and validate the requested language before
  /// touching its EXD file.
  pub(crate) fn page_metadata(
    &self,
    sheet: &str,
    language: u8,
    page_start_id: u32
  ) -> Result<SheetPageMetadata, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    self.page_metadata_unlocked(sheet, language, page_start_id)
  }

  /// Enumerate actual row IDs and, for subrow sheets, actual subrow IDs in a
  /// single requested EXD page.  No other page or sheet is read.
  pub(crate) fn enumerate_page(
    &self,
    sheet: &str,
    language: u8,
    page_start_id: u32
  ) -> Result<EnumeratedPage, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    let metadata = self.page_metadata_unlocked(sheet, language, page_start_id)?;
    let path = exd_path(sheet, page_start_id, language)?;
    let bytes = self.read_logical_file_unlocked(&path)?;
    let scan = scan_page_rows(&bytes, metadata)?;
    if scan.output_bytes > MAX_OUTPUT_BYTES {
      return Err(SheetReaderError::TooLarge);
    }

    // The complete output charge was checked before allocating either the
    // outer result or any per-row subrow vector.
    let mut rows = Vec::with_capacity(scan.rows);
    for item in PageRowIterator::new(&bytes, metadata)? {
      let (row, layout) = item?;
      let subrows = match metadata.kind {
        ironworks::file::exh::SheetKind::Default => Vec::new(),
        ironworks::file::exh::SheetKind::Subrows => parse_subrow_keys(
          &bytes,
          layout.offset,
          layout.data_size,
          layout.row_count,
          metadata.row_size
        )?,
        ironworks::file::exh::SheetKind::Unknown => {
          return Err(SheetReaderError::Unsupported("unknown EXH sheet kind".into()));
        }
      };
      let mut keys = Vec::with_capacity(subrows.len());
      keys.extend(subrows);
      rows.push(RowDefinition {
        row,
        subrows: keys.into_boxed_slice()
      });
    }
    Ok(EnumeratedPage {
      metadata,
      rows: rows.into_boxed_slice()
    })
  }

  fn read_logical_file_unlocked(&self, path: &str) -> Result<Vec<u8>, SheetReaderError> {
    if !is_logical_excel_path(path) {
      return Err(SheetReaderError::InvalidLogicalPath);
    }
    let bytes = self.ironworks.file::<Vec<u8>>(path)?;
    Ok(bytes)
  }

  /// Fetch one row or subrow by an actual requested key.  The returned bytes
  /// remain the encoded logical row span and are capped before publication to
  /// the later adapter surface.
  pub(crate) fn read_row(
    &self,
    sheet: &str,
    language: u8,
    row: u32,
    subrow: Option<u16>
  ) -> Result<RowRead, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    let header = self.read_header_unlocked(sheet)?;
    require_language(&header, language)?;
    let page = select_page_for_row(&header, row)?;
    let path = exd_path(sheet, page.start_id(), language)?;
    let bytes = self.read_logical_file_unlocked(&path)?;
    let metadata = SheetPageMetadata {
      page_start_id: page.start_id(),
      row_count: page.row_count(),
      row_size: header.row_size(),
      kind: header.kind(),
      language
    };
    let row_bytes = read_row_span(&bytes, metadata, row, subrow)?;
    sheet_schema_gate::validate_row_body(&header, row_bytes).map_err(SheetReaderError::Unsupported)?;
    if row_bytes.len() > MAX_OUTPUT_BYTES {
      return Err(SheetReaderError::TooLarge);
    }
    Ok(RowRead {
      generation: self.generation,
      sheet: sheet.to_owned(),
      language,
      row,
      subrow,
      encoded: row_bytes.to_vec().into_boxed_slice()
    })
  }

  pub(crate) fn read_header(&self, sheet: &str) -> Result<ironworks::file::exh::ExcelHeader, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    self.read_header_unlocked(sheet)
  }

  fn read_header_unlocked(&self, sheet: &str) -> Result<ironworks::file::exh::ExcelHeader, SheetReaderError> {
    if !valid_sheet_name(sheet) {
      return Err(SheetReaderError::InvalidLogicalPath);
    }
    let root_names = parse_sheet_names(&self.read_logical_file_unlocked("exd/root.exl")?)?;
    if !root_names.iter().any(|name| name == sheet) {
      return Err(SheetReaderError::Unsupported("sheet is absent from root.exl".into()));
    }
    let path = format!("exd/{sheet}.exh");
    let bytes = self.read_logical_file_unlocked(&path)?;
    let header = parse_without_unwind::<ironworks::file::exh::ExcelHeader>(&bytes)?;
    sheet_schema_gate::validate_sheet_for(self.schema, sheet, &header).map_err(SheetReaderError::Unsupported)?;
    Ok(header)
  }

  fn page_metadata_unlocked(
    &self,
    sheet: &str,
    language: u8,
    page_start_id: u32
  ) -> Result<SheetPageMetadata, SheetReaderError> {
    let header = self.read_header_unlocked(sheet)?;
    require_language(&header, language)?;
    let page = select_page_for_start(&header, page_start_id)?;
    Ok(SheetPageMetadata {
      page_start_id: page.start_id(),
      row_count: page.row_count(),
      row_size: header.row_size(),
      kind: header.kind(),
      language
    })
  }

  #[cfg(test)]
  pub(crate) fn stock_string_field_for_test(
    &self,
    sheet: &str,
    language: u8,
    row: u32,
    column: usize
  ) -> Result<String, SheetReaderError> {
    let _operation = self
      .operation
      .lock()
      .map_err(|_| SheetReaderError::Unsupported("reader operation lock poisoned".into()))?;
    let excel = excel::Excel::with()
      .language(language)
      .build(self.ironworks.clone(), AdapterMapper);
    let sheet = excel.sheet(sheet.to_owned())?;
    let row = sheet.row(row)?;
    let field = row.field(column).map_err(SheetReaderError::Ironworks)?;
    let value = field
      .into_string()
      .map_err(|_| SheetReaderError::Unsupported("requested stock field is not a string".into()))?;
    Ok(value.to_string())
  }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum LeafKind {
  Index,
  Index2,
  Dat(u8)
}

struct LeafCache {
  leaves: HashMap<(LeafKind, u8), Arc<ArchiveHandle>>,
  index_bytes: usize,
  charged_index_bytes: HashMap<u8, usize>,
  index_failures: HashMap<u8, PreservedIndexFailure>
}

impl Default for LeafCache {
  fn default() -> Self {
    Self {
      leaves: HashMap::new(),
      index_bytes: 0,
      charged_index_bytes: HashMap::new(),
      index_failures: HashMap::new()
    }
  }
}

#[derive(Clone, Debug)]
enum PreservedIndexFailure {
  Invalid(String, String),
  Resource(String),
  Other(String)
}

impl PreservedIndexFailure {
  fn from_error(error: &IronworksError) -> Option<Self> {
    match error {
      IronworksError::NotFound(_) => None,
      IronworksError::Invalid(value, message) => Some(Self::Invalid(value.to_string(), message.clone())),
      IronworksError::Resource(source) => Some(Self::Resource(source.to_string())),
      _ => Some(Self::Other(error.to_string()))
    }
  }

  fn into_error(self) -> IronworksError {
    match self {
      Self::Invalid(value, message) => IronworksError::Invalid(ErrorValue::Other(value), message),
      Self::Resource(message) => resource_error(&message),
      Self::Other(message) => invalid_error(&format!("preserved index1 failure: {message}"))
    }
  }
}

fn dispatch_index2<T>(
  index1_failure: Option<PreservedIndexFailure>,
  index2: impl FnOnce() -> Result<T, IronworksError>
) -> Result<T, IronworksError> {
  match index1_failure {
    Some(failure) => Err(failure.into_error()),
    None => index2()
  }
}

/// Shared post-decode gate for every Ironworks Resource::file call.  This
/// catches both direct logical reads and stock Excel/SqPack reads.  It does
/// not bound stock inflater peak memory before decode.
struct LimitedResource<R> {
  inner: R
}

impl<R> LimitedResource<R> {
  fn new(inner: R) -> Self {
    Self { inner }
  }
}

impl<R: Resource> Resource for LimitedResource<R> {
  fn version(&self, path: &str) -> Result<String, IronworksError> {
    self.inner.version(path)
  }

  fn file(&self, path: &str) -> Result<Vec<u8>, IronworksError> {
    let bytes = self.inner.file(path)?;
    if bytes.len() > MAX_RETAINED_LOGICAL_BYTES {
      return Err(too_large_error("decoded logical file"));
    }
    Ok(bytes)
  }
}

/// The only `sqpack::Resource` used by this reader.  The directory handles
/// are retained for the lifetime of the generation; each returned cursor has
/// its own logical position while operations on a shared OS handle serialize
/// through `ArchiveHandle`.
struct RetainedSqPackResource {
  _root: AnchoredArchive,
  _sqpack: AnchoredDirectory,
  repository: AnchoredDirectory,
  marker: Arc<ArchiveHandle>,
  marker_identity: crate::archive_identity::ArchiveIdentity,
  marker_observation_override: Arc<Mutex<Option<String>>>,
  marker_revision: String,
  unavailable: AtomicBool,
  version: String,
  wine_fixture: bool,
  cache: Mutex<LeafCache>
}

// Windows kernel handles are process objects, not Rust-owned memory pointers.
// The retained directory is opened read-only, and every child-open operation
// is immutable; dat byte operations are serialized by ArchiveHandle's Mutex.
unsafe impl Send for RetainedSqPackResource {}
unsafe impl Sync for RetainedSqPackResource {}

impl RetainedSqPackResource {
  fn new(
    root: AnchoredArchive,
    sqpack: AnchoredDirectory,
    repository: AnchoredDirectory,
    marker: ArchiveHandle,
    version: String,
    marker_observation_override: Arc<Mutex<Option<String>>>,
    wine_fixture: bool
  ) -> Self {
    let marker_identity = marker.identity();
    Self {
      _root: root,
      _sqpack: sqpack,
      repository,
      marker: Arc::new(marker),
      marker_identity,
      marker_observation_override,
      marker_revision: version.clone(),
      unavailable: AtomicBool::new(false),
      version,
      wine_fixture,
      cache: Mutex::new(LeafCache::default())
    }
  }

  fn filename(kind: LeafKind, chunk: u8) -> String {
    match kind {
      LeafKind::Index => format!("{EXD_CATEGORY:02x}{BASE_REPOSITORY:02x}{chunk:02x}.win32.index"),
      LeafKind::Index2 => format!("{EXD_CATEGORY:02x}{BASE_REPOSITORY:02x}{chunk:02x}.win32.index2"),
      LeafKind::Dat(dat) => format!("{EXD_CATEGORY:02x}{BASE_REPOSITORY:02x}{chunk:02x}.win32.dat{dat}")
    }
  }

  /// Revalidate the retained marker before every index/dat child lookup.  A
  /// mismatch permanently retires this data generation; no old-generation
  /// child is reopened or refreshed.  This detects content changes observed
  /// through the same marker handle.  It does not claim that unrelated leaf
  /// bytes are immutable when an installation changes without changing its
  /// marker; that remains a trusted-installation assumption.
  fn ensure_generation(&self) -> Result<(), IronworksError> {
    if self.unavailable.load(Ordering::Acquire) {
      return Err(resource_error("sheet data generation is permanently unavailable"));
    }
    let identity_matches = self.marker.identity() == self.marker_identity;
    let override_observation = self
      .marker_observation_override
      .lock()
      .map_err(|_| resource_error("marker observation control poisoned"))?
      .clone();
    let observed = override_observation.or_else(|| {
      self
        .marker
        .read_bounded(4096)
        .ok()
        .and_then(|bytes| str::from_utf8(&bytes).ok().map(|value| value.trim().to_owned()))
    });
    if !identity_matches || observed.as_deref() != Some(self.marker_revision.as_str()) {
      self.unavailable.store(true, Ordering::Release);
      return Err(resource_error("retained marker changed; sheet data generation retired"));
    }
    Ok(())
  }

  fn open_leaf(&self, kind: LeafKind, chunk: u8) -> Result<Arc<ArchiveHandle>, IronworksError> {
    self.ensure_generation()?;
    let key = (kind, chunk);
    let mut cache = self
      .cache
      .lock()
      .map_err(|_| resource_error("retained SqPack cache poisoned"))?;
    if let Some(handle) = cache.leaves.get(&key) {
      return Ok(handle.clone());
    }
    self.ensure_generation()?;
    let name = Self::filename(kind, chunk);
    let handle = match self.open_leaf_handle(&name) {
      Ok(handle) => Arc::new(handle),
      Err(error) => return Err(anchor_error(error))
    };
    cache.leaves.insert(key, handle.clone());
    Ok(handle)
  }

  fn open_leaf_handle(&self, name: &str) -> Result<ArchiveHandle, AnchoredArchiveError> {
    #[cfg(any(test, feature = "host-test-seam"))]
    if self.wine_fixture {
      return self.repository.open_leaf_for_wine_fixture(name);
    }
    self.repository.open_leaf(name)
  }

  fn mark_index_size(&self, chunk: u8, bytes: usize) -> Result<(), IronworksError> {
    let mut cache = self
      .cache
      .lock()
      .map_err(|_| resource_error("retained SqPack cache poisoned"))?;
    if let Some(previous) = cache.charged_index_bytes.get(&chunk) {
      if *previous == bytes {
        return Ok(());
      }
      return Err(invalid_error("index1 size changed for retained chunk"));
    }
    if cache.index_bytes.saturating_add(bytes) > MAX_AGGREGATE_INDEX_CACHE_BYTES {
      return Err(too_large_error("aggregate index cache"));
    }
    cache.index_bytes = cache.index_bytes.saturating_add(bytes);
    cache.charged_index_bytes.insert(chunk, bytes);
    Ok(())
  }

  fn remember_index_failure(&self, chunk: u8, error: &IronworksError) -> Result<(), IronworksError> {
    let Some(failure) = PreservedIndexFailure::from_error(error) else {
      return Ok(());
    };
    let mut cache = self
      .cache
      .lock()
      .map_err(|_| resource_error("retained SqPack cache poisoned"))?;
    cache.index_failures.entry(chunk).or_insert(failure);
    Ok(())
  }

  fn remembered_index_failure(&self, chunk: u8) -> Result<Option<PreservedIndexFailure>, IronworksError> {
    let cache = self
      .cache
      .lock()
      .map_err(|_| resource_error("retained SqPack cache poisoned"))?;
    Ok(cache.index_failures.get(&chunk).cloned())
  }

  fn validate_index(&self, chunk: u8, handle: &ArchiveHandle, charge: bool) -> Result<(), IronworksError> {
    let length = usize::try_from(handle.length()).map_err(|_| too_large_error("index length"))?;
    if length > MAX_INDEX_BYTES_PER_CHUNK {
      return Err(too_large_error("index chunk"));
    }
    if charge {
      self.mark_index_size(chunk, length)?;
    }
    let prefix = handle.read_bounded_range(0, 16, 16).map_err(identity_error)?;
    if prefix.get(..8) != Some(b"SqPack\0\0") {
      return Err(invalid_error("index1 SqPack magic"));
    }
    let header_size = u32::from_le_bytes(prefix[12..16].try_into().unwrap()) as usize;
    if header_size < 16 || header_size > length {
      return Err(invalid_error("index1 header size"));
    }
    let index_header = handle
      .read_bounded_range(header_size as u64, 16, 16)
      .map_err(identity_error)?;
    let index_offset = u32::from_le_bytes(index_header[8..12].try_into().unwrap()) as usize;
    let index_size = u32::from_le_bytes(index_header[12..16].try_into().unwrap()) as usize;
    if index_size == 0 || index_size % 16 != 0 || index_size > MAX_INDEX_BYTES_PER_CHUNK {
      return Err(invalid_error("index1 entry section"));
    }
    if index_offset > length || index_size > length.saturating_sub(index_offset) {
      return Err(invalid_error("index1 entry bounds"));
    }
    Ok(())
  }

  fn index_cursor(&self, chunk: u8) -> Result<RetainedCursor, IronworksError> {
    let handle = match self.open_leaf(LeafKind::Index, chunk) {
      Ok(handle) => handle,
      Err(error) => {
        if !is_not_found(&error) {
          let _ = self.remember_index_failure(chunk, &error);
        }
        return Err(error);
      }
    };
    if let Err(error) = self.validate_index(chunk, &handle, chunk < MAX_INDEX_CHUNKS) {
      let _ = self.remember_index_failure(chunk, &error);
      return Err(error);
    }
    if chunk >= MAX_INDEX_CHUNKS {
      return Err(unsupported_error("EXD index chunk cap exceeded"));
    }
    Ok(RetainedCursor::new(handle))
  }

  fn index2_error(&self, chunk: u8) -> Result<RetainedCursor, IronworksError> {
    dispatch_index2(self.remembered_index_failure(chunk)?, || {
      match self.open_leaf(LeafKind::Index, chunk) {
        Ok(handle) => {
          if chunk >= MAX_INDEX_CHUNKS {
            match self.validate_index(chunk, &handle, false) {
              Ok(()) => Err(unsupported_error("EXD index chunk cap exceeded")),
              Err(error) => {
                let _ = self.remember_index_failure(chunk, &error);
                Err(error)
              }
            }
          } else {
            Err(invalid_error("index1 parse failed; index2 fallback disabled"))
          }
        }
        Err(error) if is_not_found(&error) => match self.open_leaf(LeafKind::Index2, chunk) {
          Ok(_) if chunk >= MAX_INDEX_CHUNKS => Err(unsupported_error("index2-only EXD chunk at cap")),
          Ok(_) => Err(unsupported_error("index2-only SqPack chunk")),
          Err(error) => Err(error)
        },
        Err(error) => Err(error)
      }
    })
  }
}

impl sqpack::Resource for RetainedSqPackResource {
  type Index = RetainedCursor;
  type Index2 = RetainedCursor;
  type Dat = RetainedCursor;

  fn path_metadata(&self, path: &str) -> Option<(u8, u8)> {
    is_logical_excel_path(path).then_some((BASE_REPOSITORY, EXD_CATEGORY))
  }

  fn version(&self, repository: u8) -> Result<String, IronworksError> {
    if repository == BASE_REPOSITORY {
      Ok(self.version.clone())
    } else {
      Err(not_found_error(&format!("repository {repository}")))
    }
  }

  fn index(&self, repository: u8, category: u8, chunk: u8) -> Result<Self::Index, IronworksError> {
    if repository != BASE_REPOSITORY || category != EXD_CATEGORY {
      return Err(not_found_error("unsupported SqPack category"));
    }
    self.index_cursor(chunk)
  }

  fn index2(&self, repository: u8, category: u8, chunk: u8) -> Result<Self::Index2, IronworksError> {
    if repository != BASE_REPOSITORY || category != EXD_CATEGORY {
      return Err(not_found_error("unsupported SqPack category"));
    }
    self.index2_error(chunk)
  }

  fn dat(&self, repository: u8, category: u8, chunk: u8, dat: u8) -> Result<Self::Dat, IronworksError> {
    if repository != BASE_REPOSITORY || category != EXD_CATEGORY {
      return Err(not_found_error("unsupported SqPack category"));
    }
    Ok(RetainedCursor::new(self.open_leaf(LeafKind::Dat(dat), chunk)?))
  }
}

struct RetainedCursor {
  handle: Arc<ArchiveHandle>,
  position: u64
}

impl RetainedCursor {
  fn new(handle: Arc<ArchiveHandle>) -> Self {
    Self { handle, position: 0 }
  }
}

impl Read for RetainedCursor {
  fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
    if output.is_empty() || self.position >= self.handle.length() {
      return Ok(0);
    }
    let available = (self.handle.length() - self.position)
      .min(output.len() as u64)
      .min(MAX_CURSOR_READ_BYTES as u64) as usize;
    let bytes = self
      .handle
      .read_bounded_range(self.position, available, MAX_CURSOR_READ_BYTES)
      .map_err(identity_io_error)?;
    output[..bytes.len()].copy_from_slice(&bytes);
    self.position = self.position.saturating_add(bytes.len() as u64);
    Ok(bytes.len())
  }
}

impl Seek for RetainedCursor {
  fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
    let next = match from {
      SeekFrom::Start(value) => Some(value),
      SeekFrom::Current(value) => self.position.checked_add_signed(value),
      SeekFrom::End(value) => self.handle.length().checked_add_signed(value)
    };
    let Some(next) = next else {
      return Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "SqPack cursor seek overflow"
      ));
    };
    self.position = next;
    Ok(next)
  }
}

struct AdapterMapper;

impl excel::Mapper for AdapterMapper {
  fn exl(&self) -> String {
    "exd/root.exl".into()
  }

  fn exh(&self, sheet: &str) -> String {
    format!("exd/{sheet}.exh")
  }

  fn exd(&self, sheet: &str, start_id: u32, language_id: u8) -> String {
    let suffix = match language_id {
      0 => "",
      1 => "_ja",
      2 => "_en",
      3 => "_de",
      4 => "_fr",
      5 => "_chs",
      6 => "_cht",
      7 => "_kr",
      _ => ""
    };
    format!("exd/{sheet}_{start_id}{suffix}.exd")
  }
}

fn require_language(header: &ironworks::file::exh::ExcelHeader, language: u8) -> Result<(), SheetReaderError> {
  if header.languages().contains(&language) {
    Ok(())
  } else {
    Err(SheetReaderError::Unsupported(
      "requested EXH language is unavailable".into()
    ))
  }
}

fn page_bounds(page: &ironworks::file::exh::PageDefinition) -> Result<(u32, u32), SheetReaderError> {
  let end = page
    .start_id()
    .checked_add(page.row_count())
    .ok_or(SheetReaderError::TooLarge)?;
  Ok((page.start_id(), end))
}

fn page_ranges_overlap(left: (u32, u32), right: (u32, u32)) -> bool {
  left.0 < left.1 && right.0 < right.1 && left.0 < right.1 && right.0 < left.1
}

fn reject_selected_page_overlap(
  header: &ironworks::file::exh::ExcelHeader,
  selected: &ironworks::file::exh::PageDefinition
) -> Result<(), SheetReaderError> {
  let selected_bounds = page_bounds(selected)?;
  for page in header.pages() {
    if std::ptr::eq(page, selected) {
      continue;
    }
    if page_ranges_overlap(selected_bounds, page_bounds(page)?) {
      return Err(SheetReaderError::Unsupported("overlapping EXH page membership".into()));
    }
  }
  Ok(())
}

fn select_page_for_start(
  header: &ironworks::file::exh::ExcelHeader,
  page_start_id: u32
) -> Result<&ironworks::file::exh::PageDefinition, SheetReaderError> {
  let mut selected = None;
  for page in header.pages() {
    if page.start_id() == page_start_id {
      if selected.is_some() {
        return Err(SheetReaderError::Unsupported("duplicate EXH page membership".into()));
      }
      selected = Some(page);
    }
  }
  let selected = selected.ok_or_else(|| SheetReaderError::Unsupported("requested EXH page is absent".into()))?;
  reject_selected_page_overlap(header, selected)?;
  Ok(selected)
}

fn select_page_for_row(
  header: &ironworks::file::exh::ExcelHeader,
  row: u32
) -> Result<&ironworks::file::exh::PageDefinition, SheetReaderError> {
  let mut selected = None;
  for page in header.pages() {
    let (start, end) = page_bounds(page)?;
    if row >= start && row < end {
      if selected.is_some() {
        return Err(SheetReaderError::Unsupported(
          "requested row belongs to multiple EXH pages".into()
        ));
      }
      selected = Some(page);
    }
  }
  let selected = selected.ok_or(SheetReaderError::MissingRow)?;
  reject_selected_page_overlap(header, selected)?;
  Ok(selected)
}

fn exd_path(sheet: &str, start_id: u32, language: u8) -> Result<String, SheetReaderError> {
  if !valid_sheet_name(sheet) || language > 7 {
    return Err(SheetReaderError::InvalidLogicalPath);
  }
  Ok(AdapterMapper.exd(sheet, start_id, language))
}

fn valid_sheet_name(sheet: &str) -> bool {
  !sheet.is_empty() && sheet.len() <= 128 && sheet.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn parse_sheet_names(bytes: &[u8]) -> Result<Box<[String]>, SheetReaderError> {
  let text = std::str::from_utf8(bytes).map_err(|_| SheetReaderError::Unsupported("root.exl is not UTF-8".into()))?;
  let mut lines = text.split("\r\n");
  if !lines.next().is_some_and(|line| line.starts_with("EXLT")) {
    return Err(SheetReaderError::Unsupported("invalid root.exl magic".into()));
  }

  let mut count = 0usize;
  let mut string_bytes = 0usize;
  for (index, line) in lines.enumerate() {
    let record_index = index + 1;
    if line.is_empty() {
      if index + 1 == text.split("\r\n").count() - 1 {
        continue;
      }
      return Err(root_record_error("EMPTY_NONTERMINAL", record_index));
    }
    let Some((name, _id)) = line.split_once(',') else {
      return Err(root_record_error("NO_COMMA", record_index));
    };
    if name.is_empty() {
      return Err(root_record_error("EMPTY_NAME", record_index));
    }
    count = count.checked_add(1).ok_or(SheetReaderError::TooLarge)?;
    string_bytes = string_bytes.checked_add(name.len()).ok_or(SheetReaderError::TooLarge)?;
  }
  let output_bytes = count
    .checked_mul(size_of::<String>())
    .and_then(|value| value.checked_add(string_bytes))
    .ok_or(SheetReaderError::TooLarge)?;
  if output_bytes > MAX_OUTPUT_BYTES {
    return Err(SheetReaderError::TooLarge);
  }

  let mut names = Vec::with_capacity(count);
  for line in text.split("\r\n").skip(1) {
    if line.is_empty() {
      continue;
    }
    let (name, _) = line.split_once(',').expect("validated root.exl record");
    names.push(name.to_owned());
  }
  names.sort_unstable();
  if names.windows(2).any(|pair| pair[0] == pair[1]) {
    return Err(SheetReaderError::Unsupported("duplicate root.exl sheet name".into()));
  }
  Ok(names.into_boxed_slice())
}

fn root_record_error(reason: &str, record_index: usize) -> SheetReaderError {
  SheetReaderError::Unsupported(format!("root.exl {reason} at data record {record_index}"))
}

fn is_logical_excel_path(path: &str) -> bool {
  let Some(file) = path.strip_prefix("exd/") else {
    return false;
  };
  if file.contains('/') || file.contains('\\') || file.is_empty() {
    return false;
  }
  if file == "root.exl" {
    return true;
  }
  if let Some(stem) = file.strip_suffix(".exh") {
    return valid_sheet_name(stem);
  }
  let Some(stem) = file.strip_suffix(".exd") else {
    return false;
  };
  let stem = ["_ja", "_en", "_de", "_fr", "_chs", "_cht", "_kr"]
    .iter()
    .find_map(|suffix| stem.strip_suffix(suffix))
    .unwrap_or(stem);
  stem.rsplit_once('_').is_some_and(|(sheet, start)| {
    valid_sheet_name(sheet) && !start.is_empty() && start.bytes().all(|byte| byte.is_ascii_digit())
  })
}

struct PageScan {
  rows: usize,
  output_bytes: usize
}

struct RowLayout {
  offset: usize,
  data_size: u32,
  row_count: u16
}

struct RowValidationWorkspace {
  entry_count: usize
}

fn row_validation_workspace(bytes: &[u8]) -> Result<RowValidationWorkspace, SheetReaderError> {
  let (index_start, index_end) = exd_index_bounds(bytes)?;
  let index_bytes = index_end.checked_sub(index_start).ok_or(SheetReaderError::TooLarge)?;
  let entry_count = index_bytes / 8;
  let hash_entries = entry_count.checked_mul(2).ok_or(SheetReaderError::TooLarge)?;
  let workspace_bytes = hash_entries
    .checked_mul(ROW_VALIDATION_HASH_ENTRY_BYTES)
    .ok_or(SheetReaderError::TooLarge)?;
  if workspace_bytes > MAX_ROW_VALIDATION_WORKSPACE_BYTES {
    return Err(SheetReaderError::TooLarge);
  }
  Ok(RowValidationWorkspace { entry_count })
}

fn scan_page_rows(bytes: &[u8], metadata: SheetPageMetadata) -> Result<PageScan, SheetReaderError> {
  let workspace = row_validation_workspace(bytes)?;
  let (index_start, index_end) = exd_index_bounds(bytes)?;
  let mut rows = 0usize;
  let mut output_bytes = 0usize;
  for entry in bytes[index_start..index_end].chunks_exact(8) {
    let row = u32::from_be_bytes(entry[..4].try_into().unwrap());
    let offset =
      usize::try_from(u32::from_be_bytes(entry[4..8].try_into().unwrap())).map_err(|_| SheetReaderError::TooLarge)?;
    let layout = validate_row_layout(bytes, index_end, metadata, row, offset)?;
    rows = rows.checked_add(1).ok_or(SheetReaderError::TooLarge)?;
    let subrow_count = match metadata.kind {
      ironworks::file::exh::SheetKind::Subrows => usize::from(layout.row_count),
      ironworks::file::exh::SheetKind::Default => 0,
      ironworks::file::exh::SheetKind::Unknown => {
        return Err(SheetReaderError::Unsupported("unknown EXH sheet kind".into()));
      }
    };
    let row_bytes = size_of::<RowDefinition>()
      .checked_add(
        subrow_count
          .checked_mul(size_of::<u16>())
          .ok_or(SheetReaderError::TooLarge)?
      )
      .ok_or(SheetReaderError::TooLarge)?;
    output_bytes = output_bytes.checked_add(row_bytes).ok_or(SheetReaderError::TooLarge)?;
    if output_bytes > MAX_OUTPUT_BYTES {
      return Err(SheetReaderError::TooLarge);
    }
  }
  debug_assert_eq!(rows, workspace.entry_count);
  Ok(PageScan { rows, output_bytes })
}

fn validate_row_layout(
  bytes: &[u8],
  index_end: usize,
  metadata: SheetPageMetadata,
  row: u32,
  offset: usize
) -> Result<RowLayout, SheetReaderError> {
  if offset < index_end {
    return Err(SheetReaderError::Unsupported(
      "EXD row offset points into the row index".into()
    ));
  }
  let page_end = metadata
    .page_start_id
    .checked_add(metadata.row_count)
    .ok_or(SheetReaderError::TooLarge)?;
  if row < metadata.page_start_id || row >= page_end {
    return Err(SheetReaderError::Unsupported(
      "EXD row is outside the requested EXH page".into()
    ));
  }
  let (data_size, row_count) = row_header(bytes, offset)?;
  match metadata.kind {
    ironworks::file::exh::SheetKind::Default => {
      if row_count != 1 {
        return Err(SheetReaderError::Unsupported(
          "default-sheet row has a non-positional subrow layout".into()
        ));
      }
      if usize::try_from(data_size)
        .ok()
        .is_none_or(|size| size < usize::from(metadata.row_size))
      {
        return Err(SheetReaderError::Unsupported(
          "default-sheet row is shorter than the EXH fixed row size".into()
        ));
      }
    }
    ironworks::file::exh::SheetKind::Subrows => {
      validate_subrow_layout(bytes, offset, data_size, row_count, metadata.row_size)?;
    }
    ironworks::file::exh::SheetKind::Unknown => {
      return Err(SheetReaderError::Unsupported("unknown EXH sheet kind".into()));
    }
  }
  Ok(RowLayout {
    offset,
    data_size,
    row_count
  })
}

struct PageRowIterator<'a> {
  bytes: &'a [u8],
  metadata: SheetPageMetadata,
  index_end: usize,
  next: usize,
  seen_rows: HashSet<u32>,
  seen_offsets: HashSet<usize>
}

impl<'a> PageRowIterator<'a> {
  fn new(bytes: &'a [u8], metadata: SheetPageMetadata) -> Result<Self, SheetReaderError> {
    let workspace = row_validation_workspace(bytes)?;
    let (index_start, data_offset) = exd_index_bounds(bytes)?;
    Ok(Self {
      bytes,
      metadata,
      index_end: data_offset,
      next: index_start,
      seen_rows: HashSet::with_capacity(workspace.entry_count),
      seen_offsets: HashSet::with_capacity(workspace.entry_count)
    })
  }
}

impl Iterator for PageRowIterator<'_> {
  type Item = Result<(u32, RowLayout), SheetReaderError>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.next == self.index_end {
      return None;
    }
    let entry = &self.bytes[self.next..self.next + 8];
    self.next += 8;
    let row = u32::from_be_bytes(entry[..4].try_into().unwrap());
    let offset = match usize::try_from(u32::from_be_bytes(entry[4..8].try_into().unwrap())) {
      Ok(value) => value,
      Err(_) => return Some(Err(SheetReaderError::TooLarge))
    };
    if !self.seen_rows.insert(row) {
      return Some(Err(SheetReaderError::Unsupported(
        "duplicate EXD row definition".into()
      )));
    }
    if !self.seen_offsets.insert(offset) {
      return Some(Err(SheetReaderError::Unsupported(
        "ambiguous EXD row definition offset".into()
      )));
    }
    match validate_row_layout(self.bytes, self.index_end, self.metadata, row, offset) {
      Ok(layout) => Some(Ok((row, layout))),
      Err(error) => Some(Err(error))
    }
  }
}

fn parse_subrow_keys(
  bytes: &[u8],
  offset: usize,
  data_size: u32,
  row_count: u16,
  row_size: u16
) -> Result<Vec<u16>, SheetReaderError> {
  let size = validate_subrow_layout(bytes, offset, data_size, row_count, row_size)?;
  let mut keys = Vec::with_capacity(usize::from(row_count));
  for index in 0..row_count {
    let start = offset
      .checked_add(6)
      .and_then(|value| value.checked_add(size.saturating_mul(usize::from(index))))
      .ok_or(SheetReaderError::TooLarge)?;
    let key = u16_at(bytes, start)?;
    if key != index {
      return Err(SheetReaderError::Unsupported("non-positional EXD subrow IDs".into()));
    }
    keys.push(key);
  }
  Ok(keys)
}

fn validate_subrow_layout(
  bytes: &[u8],
  offset: usize,
  data_size: u32,
  row_count: u16,
  row_size: u16
) -> Result<usize, SheetReaderError> {
  if row_count == 0 {
    return Err(SheetReaderError::Unsupported("EXD subrow count is zero".into()));
  }
  // Each entry has a two-byte key and EXH row_size structured bytes. Padding
  // aligns the whole EXD row, not each subrow entry.
  let size = usize::from(row_size).checked_add(2).ok_or(SheetReaderError::TooLarge)?;
  let expected_size = size
    .checked_mul(usize::from(row_count))
    .and_then(|size| size.checked_add(3))
    .map(|size| size & !3)
    .ok_or(SheetReaderError::TooLarge)?;
  if usize::try_from(data_size).map_err(|_| SheetReaderError::TooLarge)? != expected_size {
    return Err(SheetReaderError::Unsupported(format!(
      "EXD subrow layout does not match the EXH fixed row size (data_size={data_size}, count={row_count}, fixed={row_size})"
    )));
  }
  for index in 0..row_count {
    let start = offset
      .checked_add(6)
      .and_then(|value| value.checked_add(size.saturating_mul(usize::from(index))))
      .ok_or(SheetReaderError::TooLarge)?;
    if u16_at(bytes, start)? != index {
      return Err(SheetReaderError::Unsupported("non-positional EXD subrow IDs".into()));
    }
  }
  Ok(size)
}

fn read_row_span(
  bytes: &[u8],
  metadata: SheetPageMetadata,
  requested_row: u32,
  requested_subrow: Option<u16>
) -> Result<&[u8], SheetReaderError> {
  let layout = find_row_layout(bytes, metadata, requested_row)?.ok_or(SheetReaderError::MissingRow)?;
  let offset = layout.offset;
  let data_size = layout.data_size;
  let row_count = layout.row_count;
  match metadata.kind {
    ironworks::file::exh::SheetKind::Subrows => {
      let Some(subrow) = requested_subrow else {
        return Err(SheetReaderError::Unsupported("subrow key is required".into()));
      };
      let size = validate_subrow_layout(bytes, offset, data_size, row_count, metadata.row_size)?;
      if subrow >= row_count {
        return Err(SheetReaderError::MissingRow);
      }
      let index = usize::from(subrow);
      let start = offset
        .checked_add(6)
        .and_then(|value| value.checked_add(size.saturating_mul(index)))
        .ok_or(SheetReaderError::TooLarge)?;
      let body_start = start.checked_add(2).ok_or(SheetReaderError::TooLarge)?;
      let end = body_start
        .checked_add(usize::from(metadata.row_size))
        .ok_or(SheetReaderError::TooLarge)?;
      bytes
        .get(body_start..end)
        .ok_or_else(|| SheetReaderError::Unsupported("EXD subrow exceeds page".into()))
    }
    ironworks::file::exh::SheetKind::Default => {
      if requested_subrow.is_some() || row_count != 1 {
        return Err(SheetReaderError::Unsupported(
          "default-sheet subrow is unavailable".into()
        ));
      }
      if usize::try_from(data_size).map_err(|_| SheetReaderError::TooLarge)? < usize::from(metadata.row_size) {
        return Err(SheetReaderError::Unsupported(
          "default-sheet row is shorter than the EXH fixed row size".into()
        ));
      }
      let start = offset.checked_add(6).ok_or(SheetReaderError::TooLarge)?;
      let end = start
        .checked_add(usize::try_from(data_size).map_err(|_| SheetReaderError::TooLarge)?)
        .ok_or(SheetReaderError::TooLarge)?;
      bytes
        .get(start..end)
        .ok_or_else(|| SheetReaderError::Unsupported("EXD row exceeds page".into()))
    }
    ironworks::file::exh::SheetKind::Unknown => Err(SheetReaderError::Unsupported("unknown EXH sheet kind".into()))
  }
}

fn exd_index_bounds(bytes: &[u8]) -> Result<(usize, usize), SheetReaderError> {
  if bytes.len() < 32 || &bytes[..4] != b"EXDF" {
    return Err(SheetReaderError::Unsupported("invalid EXD header".into()));
  }
  let index_size =
    usize::try_from(u32::from_be_bytes(bytes[8..12].try_into().unwrap())).map_err(|_| SheetReaderError::TooLarge)?;
  if index_size == 0 || index_size % 8 != 0 || index_size > bytes.len().saturating_sub(32) {
    return Err(SheetReaderError::Unsupported("invalid EXD row index".into()));
  }
  let data_offset = 32usize.checked_add(index_size).ok_or(SheetReaderError::TooLarge)?;
  Ok((32, data_offset))
}

fn find_row_layout(
  bytes: &[u8],
  metadata: SheetPageMetadata,
  requested_row: u32
) -> Result<Option<RowLayout>, SheetReaderError> {
  let mut found = None;
  for item in PageRowIterator::new(bytes, metadata)? {
    let (row, layout) = item?;
    if row == requested_row {
      if found.is_some() {
        return Err(SheetReaderError::Unsupported("ambiguous EXD row definition".into()));
      }
      found = Some(layout);
    }
  }
  Ok(found)
}

fn row_header(bytes: &[u8], offset: usize) -> Result<(u32, u16), SheetReaderError> {
  let data_size = u32::from_be_bytes(
    bytes
      .get(offset..offset + 4)
      .ok_or_else(|| SheetReaderError::Unsupported("EXD row header is truncated".into()))?
      .try_into()
      .unwrap()
  );
  let row_count = u16::from_be_bytes(
    bytes
      .get(offset + 4..offset + 6)
      .ok_or_else(|| SheetReaderError::Unsupported("EXD row header is truncated".into()))?
      .try_into()
      .unwrap()
  );
  let end = offset
    .checked_add(6)
    .and_then(|value| value.checked_add(usize::try_from(data_size).ok()?))
    .ok_or(SheetReaderError::TooLarge)?;
  if end > bytes.len() {
    return Err(SheetReaderError::Unsupported("EXD row data is out of bounds".into()));
  }
  Ok((data_size, row_count))
}

fn u16_at(bytes: &[u8], offset: usize) -> Result<u16, SheetReaderError> {
  bytes
    .get(offset..offset + 2)
    .ok_or_else(|| SheetReaderError::Unsupported("EXD subrow header is truncated".into()))
    .map(|value| u16::from_be_bytes(value.try_into().unwrap()))
}

fn parse_without_unwind<T: File>(bytes: &[u8]) -> Result<T, SheetReaderError> {
  std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| T::read(bytes.to_vec())))
    .map_err(|_| SheetReaderError::Unsupported("malformed Excel file".into()))?
    .map_err(SheetReaderError::Ironworks)
}

fn invalid_error(message: &str) -> IronworksError {
  IronworksError::Invalid(ErrorValue::Other("SqPack index1".into()), message.into())
}

fn unsupported_error(message: &str) -> IronworksError {
  IronworksError::Invalid(ErrorValue::Other("SqPack archive".into()), message.into())
}

fn too_large_error(message: &str) -> IronworksError {
  IronworksError::Invalid(
    ErrorValue::Other("SqPack resource".into()),
    format!("{message} exceeds policy")
  )
}

fn not_found_error(path: &str) -> IronworksError {
  IronworksError::NotFound(ErrorValue::Path(path.into()))
}

fn resource_error(message: &str) -> IronworksError {
  IronworksError::Resource(io::Error::other(message).into())
}

fn identity_error(error: ArchiveIdentityError) -> IronworksError {
  resource_error(&format!("retained archive read failed: {error:?}"))
}

fn anchor_error(error: AnchoredArchiveError) -> IronworksError {
  if matches!(error, AnchoredArchiveError::NtOpen(code) if code == 0xc0000034u32 as i32 || code == 0xc000003au32 as i32)
  {
    not_found_error("SqPack leaf")
  } else {
    resource_error(&format!("anchored SqPack open failed: {error:?}"))
  }
}

fn identity_io_error(error: ArchiveIdentityError) -> io::Error {
  io::Error::other(format!("retained archive read failed: {error:?}"))
}

fn is_not_found(error: &IronworksError) -> bool {
  matches!(error, IronworksError::NotFound(_))
}

#[cfg(test)]
mod index_dispatch_tests {
  use super::*;

  #[test]
  fn non_not_found_index1_failure_blocks_index2_fallback() {
    let failure = PreservedIndexFailure::from_error(&resource_error("controlled index1 open failure"))
      .expect("resource error is preserved");
    let mut fallback_called = false;
    let error = dispatch_index2(Some(failure), || {
      fallback_called = true;
      Ok::<u8, IronworksError>(7)
    })
    .expect_err("non-absence index1 failure must remain an error");
    assert!(
      !fallback_called,
      "index2 must not be probed after a non-absence failure"
    );
    assert!(matches!(error, IronworksError::Resource(_)));
  }

  #[test]
  fn missing_index1_allows_successful_index2_fallback() {
    let mut fallback_called = false;
    let value = dispatch_index2(None, || {
      fallback_called = true;
      Ok::<u8, IronworksError>(7)
    })
    .expect("genuine index1 absence permits index2 fallback");
    assert!(fallback_called);
    assert_eq!(value, 7);
  }
}

#[cfg(test)]
mod page_validation_tests {
  use super::*;

  fn put_u16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
  }

  fn put_u32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
  }

  fn parsed_header(pages: &[(u32, u32)]) -> ironworks::file::exh::ExcelHeader {
    let page_bytes = pages.len().checked_mul(8).expect("page test size");
    let mut bytes = vec![0u8; 32 + page_bytes + 2];
    bytes[..4].copy_from_slice(b"EXHF");
    put_u16(&mut bytes, 6, 0);
    put_u16(&mut bytes, 10, u16::try_from(pages.len()).expect("page count"));
    put_u16(&mut bytes, 12, 1);
    bytes[17] = ironworks::file::exh::SheetKind::Default as u8;
    for (index, (start, count)) in pages.iter().copied().enumerate() {
      let offset = 32 + index * 8;
      put_u32(&mut bytes, offset, start);
      put_u32(&mut bytes, offset + 4, count);
    }
    bytes[32 + page_bytes] = 0;
    parse_without_unwind::<ironworks::file::exh::ExcelHeader>(&bytes).expect("valid EXH page metadata")
  }

  fn exd_index_only(entry_count: usize) -> Vec<u8> {
    let index_size = entry_count.checked_mul(8).expect("index test size");
    let mut bytes = vec![0u8; 32 + index_size];
    bytes[..4].copy_from_slice(b"EXDF");
    put_u32(&mut bytes, 8, u32::try_from(index_size).expect("index size"));
    bytes
  }

  #[test]
  fn valid_explicit_page_is_selected_by_parser_path() {
    let header = parsed_header(&[(0, 100), (100, 100)]);
    let page = select_page_for_start(&header, 100).expect("valid EXH page");
    assert_eq!(page.start_id(), 100);
    assert_eq!(select_page_for_row(&header, 42).expect("valid row page").start_id(), 0);
  }

  #[test]
  fn overlapping_and_duplicate_page_membership_is_rejected() {
    let overlapping = parsed_header(&[(0, 100), (50, 100)]);
    assert!(matches!(
      select_page_for_start(&overlapping, 0),
      Err(SheetReaderError::Unsupported(_))
    ));
    assert!(matches!(
      select_page_for_row(&overlapping, 75),
      Err(SheetReaderError::Unsupported(_))
    ));
    assert!(matches!(
      select_page_for_row(&overlapping, 25),
      Err(SheetReaderError::Unsupported(_))
    ));

    let duplicate = parsed_header(&[(0, 100), (0, 100)]);
    assert!(matches!(
      select_page_for_start(&duplicate, 0),
      Err(SheetReaderError::Unsupported(_))
    ));
  }

  #[test]
  fn subrow_padding_is_applied_to_the_whole_row() {
    let mut bytes = vec![0u8; 6 + 68];
    for (index, start) in [6, 28, 50].into_iter().enumerate() {
      put_u16(&mut bytes, start, u16::try_from(index).expect("subrow id"));
    }
    assert_eq!(
      validate_subrow_layout(&bytes, 0, 68, 3, 20).expect("group-aligned row"),
      22
    );
    assert_eq!(parse_subrow_keys(&bytes, 0, 68, 3, 20).expect("actual keys"), [0, 1, 2]);
    assert!(matches!(
      validate_subrow_layout(&bytes, 0, 66, 3, 20),
      Err(SheetReaderError::Unsupported(_))
    ));
    put_u16(&mut bytes, 28, 9);
    assert!(matches!(
      parse_subrow_keys(&bytes, 0, 68, 3, 20),
      Err(SheetReaderError::Unsupported(_))
    ));
  }

  #[test]
  fn validation_workspace_is_rejected_before_hashset_growth() {
    let entries = MAX_ROW_VALIDATION_WORKSPACE_BYTES
      .checked_div(2 * ROW_VALIDATION_HASH_ENTRY_BYTES)
      .and_then(|value| value.checked_add(1))
      .expect("workspace test size");
    let bytes = exd_index_only(entries);
    assert!(matches!(
      row_validation_workspace(&bytes),
      Err(SheetReaderError::TooLarge)
    ));
    let valid = exd_index_only(1);
    assert_eq!(
      row_validation_workspace(&valid).expect("small workspace").entry_count,
      1
    );
  }

  #[test]
  fn enumeration_output_budget_is_checked_before_iterator_allocations() {
    let row_bytes = size_of::<RowDefinition>();
    let entries = MAX_OUTPUT_BYTES
      .checked_div(row_bytes)
      .and_then(|value| value.checked_add(1))
      .expect("output test size");
    let index_size = entries.checked_mul(8).expect("output index size");
    let data_size = entries.checked_mul(6).expect("output data size");
    let mut bytes = vec![0u8; 32 + index_size + data_size];
    bytes[..4].copy_from_slice(b"EXDF");
    put_u32(&mut bytes, 8, u32::try_from(index_size).expect("output index size"));
    let data_offset = 32 + index_size;
    for index in 0..entries {
      let index_offset = 32 + index * 8;
      put_u32(&mut bytes, index_offset, u32::try_from(index).expect("row ID"));
      put_u32(
        &mut bytes,
        index_offset + 4,
        u32::try_from(data_offset + index * 6).expect("row offset")
      );
      put_u32(&mut bytes, data_offset + index * 6, 0);
      put_u16(&mut bytes, data_offset + index * 6 + 4, 1);
    }
    let metadata = SheetPageMetadata {
      page_start_id: 0,
      row_count: u32::try_from(entries).expect("page rows"),
      row_size: 0,
      kind: ironworks::file::exh::SheetKind::Default,
      language: 0
    };
    assert!(matches!(
      scan_page_rows(&bytes, metadata),
      Err(SheetReaderError::TooLarge)
    ));
  }
}

#[cfg(test)]
mod installed_product_tests {
  use super::*;

  fn retained_string_field(header: &ironworks::file::exh::ExcelHeader, row: &RowRead, column: usize) -> Vec<u8> {
    let column = header.columns().get(column).expect("localized string column");
    let field_offset = usize::from(column.offset());
    let string_offset = u32::from_be_bytes(
      row.encoded[field_offset..field_offset + 4]
        .try_into()
        .expect("localized string offset")
    ) as usize;
    let start = usize::from(header.row_size()) + string_offset;
    let end = row.encoded[start..]
      .iter()
      .position(|byte| *byte == 0)
      .map_or(row.encoded.len(), |length| start + length);
    row.encoded[start..end].to_vec()
  }

  fn world_name_for_language(reader: &OnDemandSheetReader, language: u8) -> Vec<u8> {
    let header = reader.read_header("World").expect("World EXH");
    let row = reader.read_row("World", language, 21, None).expect("World row 21");
    retained_string_field(&header, &row, 1)
  }

  fn world_name(reader: &OnDemandSheetReader) -> Vec<u8> {
    world_name_for_language(reader, 0)
  }

  // This is an explicit product-path test, not a fixture campaign.  It is
  // ignored by default and is run only with the already-approved Wine
  // zero-serial route and an externally supplied installed-game root.
  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_world_row_21_name_is_ravana() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");
    assert_eq!(world_name(&reader), b"Ravana");
    assert_eq!(
      reader
        .stock_string_field_for_test("World", 0, 21, 1)
        .expect("stock ironworks World.Name field"),
      "Ravana"
    );
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  #[should_panic]
  fn installed_world_row_21_wrong_name_is_rejected() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");
    assert_eq!(world_name(&reader), b"deliberately-wrong-value");
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  #[should_panic]
  fn installed_stock_excel_wrong_name_is_rejected() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");
    assert_eq!(
      reader
        .stock_string_field_for_test("World", 0, 21, 1)
        .expect("stock ironworks World.Name field"),
      "deliberately-wrong-value"
    );
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_world_localized_row_uses_canonical_suffix() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");
    let mut localized = None;
    for (sheet, row_id, column) in [("Addon", 0, 0), ("Addon", 1, 0)] {
      let Ok(header) = reader.read_header(sheet) else {
        continue;
      };
      if !header.languages().contains(&2) {
        continue;
      }
      let Ok(row) = reader.read_row(sheet, 2, row_id, None) else {
        continue;
      };
      let Ok(stock) = reader.stock_string_field_for_test(sheet, 2, row_id, column) else {
        continue;
      };
      let retained =
        String::from_utf8(retained_string_field(&header, &row, column)).expect("localized retained string is UTF-8");
      if retained.is_empty() || stock.trim().is_empty() {
        continue;
      }
      localized = Some((retained, stock));
      break;
    }
    let Some((retained, stock)) = localized else {
      panic!("no targeted localized language-2 row was available");
    };
    assert!(!retained.is_empty(), "retained localized row field must be nonempty");
    assert!(!stock.trim().is_empty(), "stock localized field must be nonempty");
    assert_eq!(retained, stock, "retained and stock localized fields must agree");
    println!("LOCALIZED_ROW_POSITIVE");
  }

  #[test]
  #[ignore = "requires the approved installed Wine root"]
  fn installed_requested_pages_enumerate_rows_and_preserve_addon_value() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");

    let names = reader.sheet_names().expect("root.exl sheet names");
    assert!(names.iter().any(|name| name == "World"));
    assert!(names.iter().any(|name| name == "Addon"));
    assert!(
      names.windows(2).all(|pair| pair[0] < pair[1]),
      "sheet names must be sorted"
    );

    let world_metadata = reader.page_metadata("World", 0, 0).expect("World page metadata");
    let world_page = reader
      .enumerate_page("World", 0, world_metadata.page_start_id)
      .expect("World page enumeration");
    assert!(world_page.rows.iter().any(|definition| definition.row == 21));
    assert!(
      !reader
        .read_row("World", 0, 21, None)
        .expect("World row 21")
        .encoded
        .is_empty()
    );

    assert!(matches!(
      reader.page_metadata("Addon", 99, 0),
      Err(SheetReaderError::Unsupported(_))
    ));
    assert!(matches!(
      reader.page_metadata("Addon", 2, u32::MAX),
      Err(SheetReaderError::Unsupported(_))
    ));

    let addon_metadata = reader
      .page_metadata("Addon", 2, 0)
      .expect("Addon language-2 page metadata");
    let addon_page = reader
      .enumerate_page("Addon", 2, addon_metadata.page_start_id)
      .expect("Addon language-2 page enumeration");
    assert!(addon_page.rows.iter().any(|definition| definition.row == 1));
    let addon_row = reader.read_row("Addon", 2, 1, None).expect("Addon row 1");
    let addon_header = reader.read_header("Addon").expect("Addon EXH");
    let retained =
      String::from_utf8(retained_string_field(&addon_header, &addon_row, 0)).expect("Addon retained value is UTF-8");
    let stock = reader
      .stock_string_field_for_test("Addon", 2, 1, 0)
      .expect("stock Addon value");
    assert!(!retained.is_empty() && !stock.trim().is_empty());
    assert_eq!(retained, stock, "retained and stock Addon values must agree");
    println!("B2B_ENUMERATION_POSITIVE world_row=21 addon_row=1");
  }

  #[test]
  #[ignore = "requires the approved installed Wine root and targeted MapMarker subrow check"]
  fn installed_map_marker_row_2_reads_actual_subrow() {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("installed game root");
    let reader = OnDemandSheetReader::open_for_wine_fixture(Path::new(&root), 1, "2026.10.16.0000.0000")
      .expect("retained installed reader");
    let header = reader.read_header("MapMarker").expect("MapMarker EXH");
    assert_eq!(
      header.kind(),
      ironworks::file::exh::SheetKind::Subrows,
      "MAPMARKER_SUBROW_STATUS kind mismatch"
    );
    let language = header
      .languages()
      .iter()
      .copied()
      .min()
      .expect("MapMarker has a language");
    let page = select_page_for_row(&header, 2)
      .unwrap_or_else(|error| panic!("MAPMARKER_SUBROW_STATUS row=2 page unavailable: {error:?}"));
    let metadata = reader
      .page_metadata("MapMarker", language, page.start_id())
      .expect("MapMarker requested page metadata");
    assert_eq!(
      metadata.kind,
      ironworks::file::exh::SheetKind::Subrows,
      "MAPMARKER_SUBROW_STATUS requested page kind mismatch"
    );
    let page_data = reader
      .enumerate_page("MapMarker", language, metadata.page_start_id)
      .expect("MapMarker requested page enumeration");
    let definition = page_data
      .rows
      .iter()
      .find(|definition| definition.row == 2)
      .unwrap_or_else(|| panic!("MAPMARKER_SUBROW_STATUS row=2 absent"));
    let subrow = definition
      .subrows
      .first()
      .copied()
      .unwrap_or_else(|| panic!("MAPMARKER_SUBROW_STATUS row=2 has no actual subrow key"));
    let row = reader
      .read_row("MapMarker", language, 2, Some(subrow))
      .expect("MapMarker actual subrow read");
    assert!(!row.encoded.is_empty(), "MAPMARKER_SUBROW_STATUS empty row body");
    let stock_excel = excel::Excel::with()
      .language(language)
      .build(reader.ironworks.clone(), AdapterMapper);
    let stock_row = stock_excel
      .sheet("MapMarker".to_owned())
      .expect("stock MapMarker sheet")
      .subrow(2, subrow)
      .expect("stock MapMarker actual subrow");
    assert_eq!(*stock_row.row_id(), 2);
    assert_eq!(*stock_row.subrow_id(), subrow);
    stock_row.field(0).expect("stock MapMarker subrow field");
    println!("B2_SUBROW_POSITIVE sheet=MapMarker row=2");
  }
}
