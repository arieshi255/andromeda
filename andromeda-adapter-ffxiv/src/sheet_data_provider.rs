//! The copied `game.ffxiv.data` publication.
//!
//! This module is intentionally a thin, session-gated projector over the
//! already admitted data-local reader.  It does not own plugin memory and it
//! does not cache logical sheet or row output.

use std::{
  collections::BTreeMap,
  ffi::c_void,
  mem::{align_of, size_of},
  ptr, str,
  sync::{
    Arc, Mutex, Weak,
    atomic::{AtomicBool, AtomicUsize, Ordering}
  }
};

use andromeda_abi::{
  AN_OK, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND,
  AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION, AnHeader,
  AnStatus, AnStr
};
use andromeda_common::adapters::{
  AdapterEventDrain, AdapterEventPass, InterfaceProvider, InterfacePublication, InterfaceTable, SessionAccess
};
use andromeda_ffxiv_api::data_abi::{
  AN_FFXIV_NO_SUBROW, AN_FFXIV_ROW_KEY_HAS_SUBROW, AnFfxivDataFieldDescriptorsFn, AnFfxivDataMetadataFn,
  AnFfxivDataMetadataV1, AnFfxivDataRowKeysFn, AnFfxivDataRowValuesFn, AnFfxivDataSheetInfoFn, AnFfxivDataSheetNamesFn,
  AnFfxivDataV1, AnFfxivFieldDescriptorV1, AnFfxivFieldValueV1, AnFfxivLanguage, AnFfxivRowKeyV1, AnFfxivSheetPageV1,
  FFXIV_DATA_MAJOR, FFXIV_DATA_MAX_OUTPUT_BYTES, FFXIV_DATA_MINOR, FFXIV_DATA_NAMESPACE
};
use andromeda_native::support::Admission;
use ironworks::file::exh::SheetKind;

use crate::{sheet_admission::SheetDataLocal, sheet_data_encode, sheet_reader::SheetReaderError};

const MAX_ROUTES: usize = 128;
const MAX_IN_FLIGHT: usize = 16;
const MAX_SHEET_NAME_BYTES: usize = 128;
const SCHEMA_MAJOR: u32 = 1;
const SCHEMA_MINOR: u32 = 0;

struct Session {
  id: u64,
  context: usize,
  gate: Admission,
  active: AtomicBool
}

struct OperationGuard<'a> {
  count: &'a AtomicUsize
}

impl Drop for OperationGuard<'_> {
  fn drop(&mut self) {
    self.count.fetch_sub(1, Ordering::Release);
  }
}

/// A bounded copied-data provider for one admitted data generation.
pub(crate) struct SheetDataProvider {
  data: Arc<SheetDataLocal>,
  access: Arc<dyn SessionAccess>,
  gate: Admission,
  sessions: Mutex<BTreeMap<usize, Arc<Session>>>,
  operations: AtomicUsize,
  owner: Weak<SheetDataProvider>
}

impl SheetDataProvider {
  pub(crate) fn new(data: Arc<SheetDataLocal>, access: Arc<dyn SessionAccess>) -> Arc<Self> {
    Arc::new_cyclic(|owner| Self {
      data,
      access,
      gate: Admission::new(),
      sessions: Mutex::new(BTreeMap::new()),
      operations: AtomicUsize::new(0),
      owner: owner.clone()
    })
  }

  pub(crate) fn interface_publication(self: &Arc<Self>) -> InterfacePublication {
    InterfacePublication {
      namespace: FFXIV_DATA_NAMESPACE.to_owned(),
      major: FFXIV_DATA_MAJOR,
      provider: self.clone()
    }
  }

  pub(crate) fn deactivate(&self) {
    self.gate.close();
    if let Ok(sessions) = self.sessions.lock() {
      for session in sessions.values() {
        session.active.store(false, Ordering::Release);
        session.gate.close();
        if session.gate.is_quiescent() {
          ffi::unbind(session.context, self);
        }
      }
    }
  }

  fn begin_call(
    &self,
    context: *mut c_void,
    expected: u64,
    discover_generation: bool,
    require_active: bool
  ) -> Result<Call, AnStatus> {
    let _service = self.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    let session = self.session_for(context)?;
    let session_guard = session.gate.admit().map_err(|_| AN_STATUS_REVOKED)?;
    if require_active && !session.active.load(Ordering::Acquire) {
      return Err(AN_STATUS_NOT_READY);
    }
    let generation = self.data.identity().runtime_generation;
    if (!discover_generation && expected != generation) ||
      (discover_generation && expected != 0 && expected != generation)
    {
      return Err(AN_STATUS_STALE);
    }
    Ok(Call {
      _service,
      _session: session_guard,
      _session_info: session
    })
  }

  fn session_for(&self, context: *mut c_void) -> Result<Arc<Session>, AnStatus> {
    if context.is_null() {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let session = self
      .sessions
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?
      .get(&(context as usize))
      .cloned()
      .ok_or(AN_STATUS_REVOKED)?;
    if self.access.validate(context)? != session.id || self.gate.is_closed() || session.gate.is_closed() {
      return Err(AN_STATUS_REVOKED);
    }
    Ok(session)
  }

  fn operation(&self) -> Result<OperationGuard<'_>, AnStatus> {
    let mut current = self.operations.load(Ordering::Acquire);
    loop {
      if current >= MAX_IN_FLIGHT {
        return Err(AN_STATUS_NOT_READY);
      }
      match self
        .operations
        .compare_exchange_weak(current, current + 1, Ordering::Acquire, Ordering::Acquire)
      {
        Ok(_) => {
          return Ok(OperationGuard {
            count: &self.operations
          });
        }
        Err(next) => current = next
      }
    }
  }

  fn metadata(
    &self,
    out: *mut AnFfxivDataMetadataV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> Result<(), AnStatus> {
    let schema = crate::sheet_admission::GENERATED_SCHEMA_INPUT_MANIFEST_SHA256.as_bytes();
    let revision = self.data.identity().marker_revision.as_bytes();
    let profile = hex_digest(&self.data.identity().profile_digest);
    let required_bytes = checked_sum(&[schema.len(), revision.len(), profile.len()])?;
    let sheet_count = self.data.sheet_names().map_err(map_reader_error)?.len();
    let required_records = 1u32;
    unsafe {
      count.write(required_records);
      required.write(u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)?);
    }
    ensure_total_output(size_of::<AnFfxivDataMetadataV1>(), required_bytes)?;
    if capacity < required_records ||
      bytes_capacity < u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)?
    {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out.cast(), capacity, required_records)?;
    require_byte_output(bytes, bytes_capacity, required_bytes)?;
    ensure_disjoint(out.cast(), size_of::<AnFfxivDataMetadataV1>(), bytes, required_bytes)?;
    let mut offset = 0usize;
    let schema_offset = copy_output(bytes, bytes_capacity, &mut offset, schema)?;
    let revision_offset = copy_output(bytes, bytes_capacity, &mut offset, revision)?;
    let profile_offset = copy_output(bytes, bytes_capacity, &mut offset, &profile)?;
    unsafe {
      out.write(AnFfxivDataMetadataV1 {
        generation: self.data.identity().runtime_generation,
        schema_major: SCHEMA_MAJOR,
        schema_minor: SCHEMA_MINOR,
        flags: 0,
        reserved: 0,
        sheet_count: u32::try_from(sheet_count).map_err(|_| AN_STATUS_FAULT)?,
        schema_id_offset: schema_offset,
        schema_id_len: u64::try_from(schema.len()).map_err(|_| AN_STATUS_FAULT)?,
        data_revision_offset: revision_offset,
        data_revision_len: u64::try_from(revision.len()).map_err(|_| AN_STATUS_FAULT)?,
        profile_id_offset: profile_offset,
        profile_id_len: u64::try_from(profile.len()).map_err(|_| AN_STATUS_FAULT)?
      });
    }
    Ok(())
  }

  fn sheet_names(
    &self,
    page: u32,
    page_limit: u32,
    out: *mut andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> Result<(), AnStatus> {
    if page_limit == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let names = self.data.sheet_names().map_err(map_reader_error)?;
    let limit = usize::try_from(page_limit).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
    let start = if limit == 0 {
      0
    } else {
      usize::try_from(page)
        .ok()
        .and_then(|p| p.checked_mul(limit))
        .ok_or(AN_STATUS_INVALID_ARGUMENT)?
    };
    if start > names.len() {
      return Err(AN_STATUS_NOT_FOUND);
    }
    let end = start.saturating_add(limit).min(names.len());
    let selected = &names[start..end];
    let required_bytes = selected
      .iter()
      .try_fold(0usize, |sum, name| sum.checked_add(name.len()))
      .ok_or(AN_STATUS_UNSUPPORTED)?;
    let required_count = u32::try_from(selected.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    unsafe {
      count.write(required_count);
      required.write(u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)?);
    }
    ensure_total_output(
      selected
        .len()
        .checked_mul(size_of::<andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      required_bytes
    )?;
    if capacity < required_count || bytes_capacity < u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)? {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out.cast(), capacity, required_count)?;
    require_byte_output(bytes, bytes_capacity, required_bytes)?;
    ensure_disjoint(
      out.cast(),
      selected
        .len()
        .checked_mul(size_of::<andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      bytes,
      required_bytes
    )?;
    let mut offset = 0usize;
    for (index, name) in selected.iter().enumerate() {
      let name_offset = copy_output(bytes, bytes_capacity, &mut offset, name.as_bytes())?;
      unsafe {
        out.add(index).write(andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1 {
          name_offset,
          name_len: u64::try_from(name.len()).map_err(|_| AN_STATUS_FAULT)?
        });
      }
    }
    Ok(())
  }

  fn descriptors(
    &self,
    sheet: &str,
    out: *mut AnFfxivFieldDescriptorV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> Result<(), AnStatus> {
    let header = self.data.read_header(sheet).map_err(map_reader_error)?;
    let encoded = sheet_data_encode::encode_field_descriptors(sheet, &header).map_err(map_encode_error)?;
    let required_count = u32::try_from(encoded.fields.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    let required_bytes = encoded.bytes.len();
    unsafe {
      count.write(required_count);
      required.write(u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)?);
    }
    if capacity < required_count || bytes_capacity < u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)? {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out.cast(), capacity, required_count)?;
    require_byte_output(bytes, bytes_capacity, required_bytes)?;
    ensure_disjoint(
      out.cast(),
      encoded
        .fields
        .len()
        .checked_mul(size_of::<AnFfxivFieldDescriptorV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      bytes,
      required_bytes
    )?;
    if !encoded.fields.is_empty() {
      unsafe { ptr::copy_nonoverlapping(encoded.fields.as_ptr(), out, encoded.fields.len()) };
    }
    let mut offset = 0usize;
    let _ = copy_output(bytes, bytes_capacity, &mut offset, &encoded.bytes)?;
    Ok(())
  }

  fn row_keys(
    &self,
    sheet: &str,
    language: AnFfxivLanguage,
    page: u32,
    key_offset: u32,
    page_limit: u32,
    out: *mut AnFfxivRowKeyV1,
    capacity: u32,
    count: *mut u32
  ) -> Result<(), AnStatus> {
    if page_limit == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let language = language_u8(language)?;
    let page = self
      .data
      .enumerate_page(sheet, language, page)
      .map_err(map_reader_error)?;
    let mut keys = Vec::new();
    for row in page.rows.iter() {
      if row.subrows.is_empty() {
        keys.push(AnFfxivRowKeyV1 {
          row_id: row.row,
          subrow_id: AN_FFXIV_NO_SUBROW,
          flags: 0,
          reserved: 0
        });
      } else {
        for subrow in row.subrows.iter().copied() {
          keys.push(AnFfxivRowKeyV1 {
            row_id: row.row,
            subrow_id: u32::from(subrow),
            flags: AN_FFXIV_ROW_KEY_HAS_SUBROW,
            reserved: 0
          });
        }
      }
    }
    keys.sort_unstable_by_key(|key| (key.row_id, key.subrow_id));
    let start = usize::try_from(key_offset).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
    if start > keys.len() {
      return Err(AN_STATUS_NOT_FOUND);
    }
    let end = start
      .saturating_add(usize::try_from(page_limit).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?)
      .min(keys.len());
    let selected = &keys[start..end];
    let required = u32::try_from(selected.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    unsafe {
      count.write(required);
    }
    ensure_total_output(
      selected
        .len()
        .checked_mul(size_of::<AnFfxivRowKeyV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      0
    )?;
    if capacity < required {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out.cast(), capacity, required)?;
    if !selected.is_empty() {
      unsafe { ptr::copy_nonoverlapping(selected.as_ptr(), out, selected.len()) };
    }
    Ok(())
  }

  fn row_values(
    &self,
    sheet: &str,
    language: AnFfxivLanguage,
    row_id: u32,
    subrow_id: u32,
    out: *mut AnFfxivFieldValueV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> Result<(), AnStatus> {
    let language_u8 = language_u8(language)?;
    let header = self.data.read_header(sheet).map_err(map_reader_error)?;
    let subrow = match header.kind() {
      SheetKind::Default if subrow_id == AN_FFXIV_NO_SUBROW => None,
      SheetKind::Default => return Err(AN_STATUS_INVALID_ARGUMENT),
      SheetKind::Subrows if subrow_id != AN_FFXIV_NO_SUBROW && subrow_id <= u32::from(u16::MAX) => {
        Some(subrow_id as u16)
      }
      SheetKind::Subrows => return Err(AN_STATUS_INVALID_ARGUMENT),
      SheetKind::Unknown => return Err(AN_STATUS_VERSION)
    };
    let row = self
      .data
      .read_row(sheet, language_u8, row_id, subrow)
      .map_err(map_reader_error)?;
    if row.generation != self.data.identity().runtime_generation {
      return Err(AN_STATUS_STALE);
    }
    let encoded = sheet_data_encode::encode_row_values(sheet, &header, &row).map_err(map_encode_error)?;
    let required_count = u32::try_from(encoded.values.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    let required_bytes = encoded.bytes.len();
    unsafe {
      count.write(required_count);
      required.write(u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)?);
    }
    if capacity < required_count || bytes_capacity < u64::try_from(required_bytes).map_err(|_| AN_STATUS_UNSUPPORTED)? {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out.cast(), capacity, required_count)?;
    require_byte_output(bytes, bytes_capacity, required_bytes)?;
    ensure_disjoint(
      out.cast(),
      encoded
        .values
        .len()
        .checked_mul(size_of::<AnFfxivFieldValueV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      bytes,
      required_bytes
    )?;
    if !encoded.values.is_empty() {
      unsafe { ptr::copy_nonoverlapping(encoded.values.as_ptr(), out, encoded.values.len()) };
    }
    let mut offset = 0usize;
    let _ = copy_output(bytes, bytes_capacity, &mut offset, &encoded.bytes)?;
    Ok(())
  }

  fn sheet_info(
    &self,
    sheet: &str,
    page_offset: u32,
    page_limit: u32,
    out_pages: *mut AnFfxivSheetPageV1,
    pages_capacity: u32,
    out_languages: *mut u8,
    languages_capacity: u32,
    page_count: *mut u32,
    language_count: *mut u32,
    total_page_count: *mut u32
  ) -> Result<(), AnStatus> {
    if page_limit == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let header = self.data.read_header(sheet).map_err(map_reader_error)?;
    let mut languages = header.languages().iter().copied().collect::<Vec<_>>();
    languages.sort_unstable();
    languages.dedup();
    let pages = header.pages();
    let total = u32::try_from(pages.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    let start = usize::try_from(page_offset).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
    if start > pages.len() {
      return Err(AN_STATUS_NOT_FOUND);
    }
    let end = start
      .checked_add(usize::try_from(page_limit).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?)
      .ok_or(AN_STATUS_INVALID_ARGUMENT)?
      .min(pages.len());
    let selected = &pages[start..end];
    let required_pages = u32::try_from(selected.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    let required_languages = u32::try_from(languages.len()).map_err(|_| AN_STATUS_UNSUPPORTED)?;
    ensure_total_output(
      selected
        .len()
        .checked_mul(size_of::<AnFfxivSheetPageV1>())
        .ok_or(AN_STATUS_UNSUPPORTED)?,
      languages.len()
    )?;
    unsafe {
      page_count.write(required_pages);
      language_count.write(required_languages);
      total_page_count.write(total);
    }
    if pages_capacity < required_pages || languages_capacity < required_languages {
      return Err(AN_STATUS_BUFFER_TOO_SMALL);
    }
    require_record_output(out_pages.cast(), pages_capacity, required_pages)?;
    require_byte_output(out_languages, u64::from(languages_capacity), languages.len())?;
    if selected.len() > 0 {
      for (index, page) in selected.iter().enumerate() {
        unsafe {
          out_pages.add(index).write(AnFfxivSheetPageV1 {
            page_start: page.start_id(),
            page_count: page.row_count()
          });
        }
      }
    }
    if !languages.is_empty() {
      unsafe { ptr::copy_nonoverlapping(languages.as_ptr(), out_languages, languages.len()) };
    }
    Ok(())
  }
}

struct Call {
  _service: andromeda_native::support::AdmissionGuard,
  _session: andromeda_native::support::AdmissionGuard,
  _session_info: Arc<Session>
}

impl InterfaceProvider for SheetDataProvider {
  fn resolve(&self, context: *mut c_void) -> Result<InterfaceTable, AnStatus> {
    let _call = self.begin_call(context, 0, true, false)?;
    let _operation = self.operation()?;
    self.data.sheet_names().map_err(map_reader_error)?;
    unsafe { InterfaceTable::from_raw((&ffi::TABLE as *const AnFfxivDataV1).cast()) }
  }
}

impl AdapterEventDrain for SheetDataProvider {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    if id == 0 || context == 0 {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    let mut sessions = self.sessions.lock().map_err(|_| AN_STATUS_FAULT)?;
    let retired = sessions
      .iter()
      .filter(|(_, session)| session.gate.is_closed() && session.gate.is_quiescent())
      .map(|(context, _)| *context)
      .collect::<Vec<_>>();
    for old_context in retired {
      ffi::unbind(old_context, self);
      sessions.remove(&old_context);
    }
    if let Some(old) = sessions.get(&context) {
      return if old.id == id && !old.gate.is_closed() {
        Ok(())
      } else {
        Err(AN_STATUS_STALE)
      };
    }
    if sessions.values().any(|session| session.id == id) {
      return Err(AN_STATUS_REVOKED);
    }
    if sessions.len() >= MAX_ROUTES {
      return Err(AN_STATUS_NOT_READY);
    }
    let session = Arc::new(Session {
      id,
      context,
      gate: Admission::new(),
      active: AtomicBool::new(false)
    });
    ffi::bind(context, self.owner.upgrade().ok_or(AN_STATUS_REVOKED)?)?;
    sessions.insert(context, session);
    Ok(())
  }

  fn activate_session(&self, id: u64) -> AnStatus {
    let Ok(sessions) = self.sessions.lock() else {
      return AN_STATUS_FAULT;
    };
    let Some(session) = sessions.values().find(|session| session.id == id) else {
      return AN_STATUS_REVOKED;
    };
    if self.gate.is_closed() || session.gate.is_closed() {
      return AN_STATUS_REVOKED;
    }
    session.active.store(true, Ordering::Release);
    AN_OK
  }

  fn close_session(&self, id: u64) {
    let session = self
      .sessions
      .lock()
      .ok()
      .and_then(|sessions| sessions.values().find(|s| s.id == id).cloned());
    if let Some(session) = session {
      session.active.store(false, Ordering::Release);
      session.gate.close();
      if session.gate.is_quiescent() {
        ffi::unbind(session.context, self);
        if let Ok(mut sessions) = self.sessions.lock() {
          sessions.remove(&session.context);
        }
      }
    }
  }

  fn session_quiescent(&self, id: u64) -> bool {
    let Some(session) = self
      .sessions
      .lock()
      .ok()
      .and_then(|sessions| sessions.values().find(|s| s.id == id).cloned())
    else {
      return true;
    };
    let quiet = session.gate.is_quiescent();
    if quiet && session.gate.is_closed() {
      ffi::unbind(session.context, self);
      if let Ok(mut sessions) = self.sessions.lock() {
        sessions.remove(&session.context);
      }
    }
    quiet
  }

  /// Sheet reads use per-call admission and the data-local reader; this
  /// provider retains no render-owner thread or serialized cursor.
  fn rebind_session(
    &self,
    _id: u64,
    _previous: std::thread::ThreadId,
    _replacement: std::thread::ThreadId
  ) -> AnStatus {
    AN_OK
  }

  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    Ok(Box::new(EmptyPass))
  }
}

struct EmptyPass;
impl AdapterEventPass for EmptyPass {
  fn step(&mut self) -> Result<Option<andromeda_common::adapters::AdapterEventOutcome>, AnStatus> {
    Ok(None)
  }
}

fn language_u8(language: AnFfxivLanguage) -> Result<u8, AnStatus> {
  u8::try_from(language).map_err(|_| AN_STATUS_UNSUPPORTED)
}

fn checked_sum(parts: &[usize]) -> Result<usize, AnStatus> {
  parts
    .iter()
    .try_fold(0usize, |sum, part| sum.checked_add(*part))
    .ok_or(AN_STATUS_UNSUPPORTED)
}

fn ensure_total_output(records: usize, bytes: usize) -> Result<(), AnStatus> {
  let total = records.checked_add(bytes).ok_or(AN_STATUS_UNSUPPORTED)?;
  if total > FFXIV_DATA_MAX_OUTPUT_BYTES as usize || total > isize::MAX as usize {
    Err(AN_STATUS_UNSUPPORTED)
  } else {
    Ok(())
  }
}

#[derive(Clone, Copy)]
struct MemorySpan {
  start: usize,
  len: usize
}

fn checked_memory_span(pointer: *const u8, length: usize) -> Result<Option<MemorySpan>, AnStatus> {
  if length == 0 {
    return Ok(None);
  }
  let start = pointer as usize;
  let end = start.checked_add(length).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  if length > isize::MAX as usize || end < start {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  Ok(Some(MemorySpan { start, len: length }))
}

fn checked_output_span<T>(pointer: *mut T, capacity: u64) -> Result<Option<MemorySpan>, AnStatus> {
  if !pointer.is_null() && (pointer as usize) % align_of::<T>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let capacity = usize::try_from(capacity).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
  let length = capacity.checked_mul(size_of::<T>()).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  if length == 0 {
    return Ok(None);
  }
  if pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  checked_memory_span(pointer.cast(), length)
}

fn checked_counter_span<T>(pointer: *mut T) -> Result<MemorySpan, AnStatus> {
  if pointer.is_null() || (pointer as usize) % align_of::<T>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  checked_memory_span(pointer.cast(), size_of::<T>())?.ok_or(AN_STATUS_INVALID_ARGUMENT)
}

fn checked_input_span(input: AnStr) -> Result<Option<MemorySpan>, AnStatus> {
  if input.len > MAX_SHEET_NAME_BYTES as u64 || (input.ptr.is_null() && input.len != 0) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  checked_memory_span(
    input.ptr,
    usize::try_from(input.len).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?
  )
}

fn ensure_no_overlaps(spans: &[Option<MemorySpan>]) -> Result<(), AnStatus> {
  for (index, left) in spans.iter().enumerate() {
    let Some(left) = left else { continue };
    let left_end = left.start.checked_add(left.len).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
    for right in spans.iter().skip(index + 1).flatten() {
      let right_end = right.start.checked_add(right.len).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
      if left.start < right_end && right.start < left_end {
        return Err(AN_STATUS_INVALID_ARGUMENT);
      }
    }
  }
  Ok(())
}

fn preflight_record_bytes<T>(
  out: *mut T,
  capacity: u32,
  bytes: *mut u8,
  bytes_capacity: u64,
  count: *mut u32,
  required: *mut u64,
  input: Option<AnStr>
) -> Result<(), AnStatus> {
  let input = checked_input_span(input.unwrap_or_default())?;
  let spans = [
    checked_output_span(out, u64::from(capacity))?,
    checked_output_span(bytes, bytes_capacity)?,
    Some(checked_counter_span(count)?),
    Some(checked_counter_span(required)?),
    input
  ];
  ensure_no_overlaps(&spans)
}

fn preflight_record_count<T>(
  out: *mut T,
  capacity: u32,
  count: *mut u32,
  input: Option<AnStr>
) -> Result<(), AnStatus> {
  let input = checked_input_span(input.unwrap_or_default())?;
  let spans = [
    checked_output_span(out, u64::from(capacity))?,
    Some(checked_counter_span(count)?),
    input
  ];
  ensure_no_overlaps(&spans)
}

fn preflight_sheet_info(
  out_pages: *mut AnFfxivSheetPageV1,
  pages_capacity: u32,
  out_languages: *mut u8,
  languages_capacity: u32,
  page_count: *mut u32,
  language_count: *mut u32,
  total_page_count: *mut u32,
  input: AnStr
) -> Result<(), AnStatus> {
  let spans = [
    checked_output_span(out_pages, u64::from(pages_capacity))?,
    checked_output_span(out_languages, u64::from(languages_capacity))?,
    Some(checked_counter_span(page_count)?),
    Some(checked_counter_span(language_count)?),
    Some(checked_counter_span(total_page_count)?),
    checked_input_span(input)?
  ];
  ensure_no_overlaps(&spans)
}

fn ensure_disjoint(left: *const u8, left_len: usize, right: *const u8, right_len: usize) -> Result<(), AnStatus> {
  if left_len == 0 || right_len == 0 {
    return Ok(());
  }
  let left_start = left as usize;
  let right_start = right as usize;
  let left_end = left_start.checked_add(left_len).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  let right_end = right_start.checked_add(right_len).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  if left_start < right_end && right_start < left_end {
    Err(AN_STATUS_INVALID_ARGUMENT)
  } else {
    Ok(())
  }
}

fn require_record_output(pointer: *mut c_void, capacity: u32, required: u32) -> Result<(), AnStatus> {
  if required > 0 && pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity > 0 && pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  Ok(())
}

fn require_byte_output(pointer: *mut u8, capacity: u64, required: usize) -> Result<(), AnStatus> {
  if required > 0 && pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity > 0 && pointer.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if required > FFXIV_DATA_MAX_OUTPUT_BYTES as usize || required > isize::MAX as usize {
    return Err(AN_STATUS_UNSUPPORTED);
  }
  Ok(())
}

fn copy_output(pointer: *mut u8, capacity: u64, offset: &mut usize, bytes: &[u8]) -> Result<u64, AnStatus> {
  let end = (*offset).checked_add(bytes.len()).ok_or(AN_STATUS_UNSUPPORTED)?;
  if end > usize::try_from(capacity).map_err(|_| AN_STATUS_UNSUPPORTED)? ||
    end > FFXIV_DATA_MAX_OUTPUT_BYTES as usize ||
    end > isize::MAX as usize
  {
    return Err(AN_STATUS_UNSUPPORTED);
  }
  if !bytes.is_empty() {
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), pointer.add(*offset), bytes.len()) };
  }
  let result = u64::try_from(*offset).map_err(|_| AN_STATUS_UNSUPPORTED)?;
  *offset = end;
  Ok(result)
}

fn hex_digest(digest: &[u8; 32]) -> Vec<u8> {
  const HEX: &[u8; 16] = b"0123456789abcdef";
  let mut output = Vec::with_capacity(64);
  for byte in digest {
    output.push(HEX[(byte >> 4) as usize]);
    output.push(HEX[(byte & 0xf) as usize]);
  }
  output
}

fn map_reader_error(error: SheetReaderError) -> AnStatus {
  match error {
    SheetReaderError::InvalidLogicalPath => AN_STATUS_INVALID_ARGUMENT,
    SheetReaderError::MissingRow => AN_STATUS_NOT_FOUND,
    SheetReaderError::TooLarge => AN_STATUS_UNSUPPORTED,
    SheetReaderError::Unsupported(message) => {
      if message.contains("language") {
        AN_STATUS_UNSUPPORTED
      } else if message.contains("schema") {
        AN_STATUS_VERSION
      } else if message.contains("generation") || message.contains("marker") {
        AN_STATUS_NOT_READY
      } else if message.contains("absent") || message.contains("page") {
        AN_STATUS_NOT_FOUND
      } else {
        AN_STATUS_UNSUPPORTED
      }
    }
    SheetReaderError::Ironworks(error) => match error {
      ironworks::Error::NotFound(_) => AN_STATUS_NOT_FOUND,
      ironworks::Error::Resource(_) => AN_STATUS_NOT_READY,
      _ => AN_STATUS_FAULT
    }
  }
}

fn map_encode_error(error: sheet_data_encode::SheetEncodeError) -> AnStatus {
  match error {
    sheet_data_encode::SheetEncodeError::TooLarge => AN_STATUS_UNSUPPORTED,
    sheet_data_encode::SheetEncodeError::Invalid(message) if message.contains("schema") => AN_STATUS_VERSION,
    sheet_data_encode::SheetEncodeError::Invalid(_) => AN_STATUS_FAULT
  }
}

mod ffi {
  use super::*;
  use std::panic::{AssertUnwindSafe, catch_unwind};
  static ROUTES: std::sync::OnceLock<Mutex<BTreeMap<usize, Arc<SheetDataProvider>>>> = std::sync::OnceLock::new();

  pub(super) fn bind(context: usize, provider: Arc<SheetDataProvider>) -> Result<(), AnStatus> {
    let mut routes = ROUTES
      .get_or_init(|| Mutex::new(BTreeMap::new()))
      .lock()
      .map_err(|_| AN_STATUS_FAULT)?;
    if let Some(old) = routes.get(&context) {
      if !Arc::ptr_eq(old, &provider) {
        return Err(AN_STATUS_STALE);
      }
    }
    routes.insert(context, provider);
    Ok(())
  }

  pub(super) fn unbind(context: usize, provider: &SheetDataProvider) {
    if let Some(routes) = ROUTES.get() {
      if let Ok(mut routes) = routes.lock() {
        if routes
          .get(&context)
          .is_some_and(|current| std::ptr::eq(Arc::as_ptr(current), provider))
        {
          routes.remove(&context);
        }
      }
    }
  }

  fn owner(context: *mut c_void) -> Result<Arc<SheetDataProvider>, AnStatus> {
    ROUTES
      .get()
      .and_then(|routes| routes.lock().ok()?.get(&(context as usize)).cloned())
      .ok_or(AN_STATUS_REVOKED)
  }

  fn invoke(
    context: *mut c_void,
    expected: u64,
    discover_generation: bool,
    operation: impl FnOnce(&SheetDataProvider) -> Result<(), AnStatus>
  ) -> AnStatus {
    match catch_unwind(AssertUnwindSafe(|| {
      let provider = owner(context)?;
      let call = provider.begin_call(context, expected, discover_generation, true)?;
      let _operation = provider.operation()?;
      // Every callback revalidates the retained marker through the same
      // anchored reader before touching any copied-data output.
      provider.data.sheet_names().map_err(map_reader_error)?;
      operation(&provider)?;
      drop(call);
      Ok(())
    }))
    .unwrap_or(Err(AN_STATUS_FAULT))
    {
      Ok(()) => AN_OK,
      Err(status) => status
    }
  }

  unsafe extern "C" fn metadata(
    context: *mut c_void,
    expected: u64,
    out: *mut AnFfxivDataMetadataV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    if preflight_record_bytes(out, capacity, bytes, bytes_capacity, count, required, None).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, true, |provider| {
      provider.metadata(out, capacity, bytes, bytes_capacity, count, required)
    })
  }

  unsafe extern "C" fn sheet_names(
    context: *mut c_void,
    expected: u64,
    page: u32,
    limit: u32,
    out: *mut andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    if preflight_record_bytes(out, capacity, bytes, bytes_capacity, count, required, None).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, false, |provider| {
      provider.sheet_names(page, limit, out, capacity, bytes, bytes_capacity, count, required)
    })
  }

  unsafe extern "C" fn descriptors(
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
    if preflight_record_bytes(out, capacity, bytes, bytes_capacity, count, required, Some(sheet)).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, false, |provider| {
      let sheet = input_str(sheet)?;
      provider.descriptors(&sheet, out, capacity, bytes, bytes_capacity, count, required)
    })
  }

  unsafe extern "C" fn row_keys(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    language: AnFfxivLanguage,
    page: u32,
    offset: u32,
    limit: u32,
    out: *mut AnFfxivRowKeyV1,
    capacity: u32,
    count: *mut u32
  ) -> AnStatus {
    if preflight_record_count(out, capacity, count, Some(sheet)).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, false, |provider| {
      let sheet = input_str(sheet)?;
      provider.row_keys(&sheet, language, page, offset, limit, out, capacity, count)
    })
  }

  unsafe extern "C" fn row_values(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    language: AnFfxivLanguage,
    row: u32,
    subrow: u32,
    out: *mut AnFfxivFieldValueV1,
    capacity: u32,
    bytes: *mut u8,
    bytes_capacity: u64,
    count: *mut u32,
    required: *mut u64
  ) -> AnStatus {
    if preflight_record_bytes(out, capacity, bytes, bytes_capacity, count, required, Some(sheet)).is_err() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, false, |provider| {
      let sheet = input_str(sheet)?;
      provider.row_values(
        &sheet,
        language,
        row,
        subrow,
        out,
        capacity,
        bytes,
        bytes_capacity,
        count,
        required
      )
    })
  }

  unsafe extern "C" fn sheet_info(
    context: *mut c_void,
    expected: u64,
    sheet: AnStr,
    page_offset: u32,
    page_limit: u32,
    out_pages: *mut AnFfxivSheetPageV1,
    pages_capacity: u32,
    out_languages: *mut u8,
    languages_capacity: u32,
    page_count: *mut u32,
    language_count: *mut u32,
    total_page_count: *mut u32
  ) -> AnStatus {
    if preflight_sheet_info(
      out_pages,
      pages_capacity,
      out_languages,
      languages_capacity,
      page_count,
      language_count,
      total_page_count,
      sheet
    )
    .is_err()
    {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    invoke(context, expected, false, |provider| {
      let sheet = input_str(sheet)?;
      provider.sheet_info(
        &sheet,
        page_offset,
        page_limit,
        out_pages,
        pages_capacity,
        out_languages,
        languages_capacity,
        page_count,
        language_count,
        total_page_count
      )
    })
  }

  fn input_str(input: AnStr) -> Result<String, AnStatus> {
    if input.len > MAX_SHEET_NAME_BYTES as u64 || (input.ptr.is_null() && input.len != 0) {
      return Err(AN_STATUS_INVALID_ARGUMENT);
    }
    if input.len == 0 {
      return Ok(String::new());
    }
    let length = usize::try_from(input.len).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
    let bytes = unsafe { std::slice::from_raw_parts(input.ptr, length) };
    str::from_utf8(bytes)
      .map(str::to_owned)
      .map_err(|_| AN_STATUS_INVALID_ARGUMENT)
  }

  pub(super) static TABLE: AnFfxivDataV1 = AnFfxivDataV1 {
    header: AnHeader {
      struct_size: size_of::<AnFfxivDataV1>() as u32,
      major: FFXIV_DATA_MAJOR,
      minor: FFXIV_DATA_MINOR
    },
    metadata: Some(metadata as AnFfxivDataMetadataFn),
    sheet_names: Some(sheet_names as AnFfxivDataSheetNamesFn),
    field_descriptors: Some(descriptors as AnFfxivDataFieldDescriptorsFn),
    row_keys: Some(row_keys as AnFfxivDataRowKeysFn),
    row_values: Some(row_values as AnFfxivDataRowValuesFn),
    sheet_info: Some(sheet_info as AnFfxivDataSheetInfoFn)
  };
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{collections::HashMap, path::Path, sync::atomic::AtomicBool};

  struct Access {
    sessions: Mutex<HashMap<usize, u64>>,
    revoked: AtomicBool
  }

  impl SessionAccess for Access {
    fn validate(&self, context: *mut c_void) -> Result<u64, AnStatus> {
      if self.revoked.load(Ordering::Acquire) {
        return Err(AN_STATUS_REVOKED);
      }
      self
        .sessions
        .lock()
        .map_err(|_| AN_STATUS_FAULT)?
        .get(&(context as usize))
        .copied()
        .ok_or(AN_STATUS_REVOKED)
    }
  }

  struct Fixture {
    provider: Arc<SheetDataProvider>,
    data: Arc<SheetDataLocal>,
    _access: Arc<Access>,
    context: usize,
    generation: u64
  }

  impl Drop for Fixture {
    fn drop(&mut self) {
      self.provider.close_session(42);
      unsafe {
        drop(Box::from_raw(self.context as *mut u8));
      }
    }
  }

  fn fixture() -> Fixture {
    let fixture = bound_fixture();
    assert_eq!(fixture.provider.activate_session(42), AN_OK);
    fixture
  }

  fn bound_fixture() -> Fixture {
    let root = std::env::var_os("ANDROMEDA_FFXIV_SHEET_ROOT").expect("approved Wine sheet root");
    let data = Arc::new(
      crate::sheet_admission::admit_for_wine_fixture(Path::new(&root), 1).expect("approved Wine data admission")
    );
    let access = Arc::new(Access {
      sessions: Mutex::new(HashMap::new()),
      revoked: AtomicBool::new(false)
    });
    let context = Box::into_raw(Box::new(0u8)) as usize;
    access.sessions.lock().unwrap().insert(context, 42);
    let provider = SheetDataProvider::new(data.clone(), access.clone());
    provider.bind_session(42, context).expect("provider route bind");
    Fixture {
      generation: data.identity().runtime_generation,
      provider,
      data,
      _access: access,
      context
    }
  }

  fn context(fixture: &Fixture) -> *mut c_void {
    fixture.context as *mut c_void
  }

  fn table(fixture: &Fixture) -> &'static AnFfxivDataV1 {
    let view = fixture
      .provider
      .resolve(context(fixture))
      .expect("cached table resolve");
    assert_eq!(view.header().major, FFXIV_DATA_MAJOR);
    assert_eq!(view.header().minor, FFXIV_DATA_MINOR);
    assert_eq!(view.header().struct_size as usize, size_of::<AnFfxivDataV1>());
    let table = unsafe { &*view.as_ptr().cast::<AnFfxivDataV1>() };
    assert!(table.metadata.is_some() && table.sheet_names.is_some());
    assert!(
      table.field_descriptors.is_some() &&
        table.row_keys.is_some() &&
        table.row_values.is_some() &&
        table.sheet_info.is_some()
    );
    table
  }

  fn span<'a>(bytes: &'a [u8], offset: u64, length: u64) -> &'a [u8] {
    let start = usize::try_from(offset).expect("offset fits");
    let end = start
      .checked_add(usize::try_from(length).expect("length fits"))
      .expect("span fits");
    &bytes[start..end]
  }

  fn metadata(fixture: &Fixture, table: &AnFfxivDataV1) -> AnFfxivDataMetadataV1 {
    let callback = table.metadata.unwrap();
    let mut count = 0;
    let mut required = 0;
    assert_eq!(
      unsafe {
        callback(
          context(fixture),
          0,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(count, 1);
    assert!(required > 0);
    let mut metadata = AnFfxivDataMetadataV1::default();
    let mut bytes = vec![0u8; required as usize];
    assert_eq!(
      unsafe {
        callback(
          context(fixture),
          0,
          &mut metadata,
          1,
          bytes.as_mut_ptr(),
          bytes.len() as u64,
          &mut count,
          &mut required
        )
      },
      AN_OK
    );
    assert_eq!(metadata.generation, fixture.generation);
    assert_eq!(
      span(&bytes, metadata.data_revision_offset, metadata.data_revision_len),
      b"2026.10.16.0000.0000"
    );
    metadata
  }

  fn row_values(
    fixture: &Fixture,
    callback: AnFfxivDataRowValuesFn,
    sheet: &str,
    language: u32,
    row: u32,
    subrow: u32
  ) -> (Vec<AnFfxivFieldValueV1>, Vec<u8>) {
    let sheet = AnStr {
      ptr: sheet.as_ptr(),
      len: sheet.len() as u64
    };
    let mut count = 0;
    let mut required = 0;
    assert_eq!(
      unsafe {
        callback(
          context(fixture),
          fixture.generation,
          sheet,
          language,
          row,
          subrow,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert!(count > 0);
    let mut values = vec![AnFfxivFieldValueV1::default(); count as usize];
    let mut bytes = vec![0u8; required as usize];
    assert_eq!(
      unsafe {
        callback(
          context(fixture),
          fixture.generation,
          sheet,
          language,
          row,
          subrow,
          values.as_mut_ptr(),
          values.len() as u32,
          bytes.as_mut_ptr(),
          bytes.len() as u64,
          &mut count,
          &mut required
        )
      },
      AN_OK
    );
    (values, bytes)
  }

  #[test]
  #[ignore = "requires the approved installed Wine sheet root"]
  fn cached_table_copies_world_addon_and_map_marker_rows() {
    let fixture = fixture();
    let table = table(&fixture);
    let metadata = metadata(&fixture, table);
    assert_eq!(metadata.generation, fixture.generation);

    let sheet_names = table.sheet_names.unwrap();
    let mut sheet_count = 0;
    let mut sheet_bytes_required = 0;
    assert_eq!(
      unsafe {
        sheet_names(
          context(&fixture),
          fixture.generation,
          0,
          65535,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut sheet_count,
          &mut sheet_bytes_required
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert!(sheet_count > 0 && sheet_bytes_required > 0);
    let mut sheet_records = vec![andromeda_ffxiv_api::data_abi::AnFfxivSheetNameV1::default(); sheet_count as usize];
    let mut sheet_bytes = vec![0u8; sheet_bytes_required as usize];
    assert_eq!(
      unsafe {
        sheet_names(
          context(&fixture),
          fixture.generation,
          0,
          65535,
          sheet_records.as_mut_ptr(),
          sheet_records.len() as u32,
          sheet_bytes.as_mut_ptr(),
          sheet_bytes.len() as u64,
          &mut sheet_count,
          &mut sheet_bytes_required
        )
      },
      AN_OK
    );
    let names = sheet_records
      .iter()
      .map(|name| str::from_utf8(span(&sheet_bytes, name.name_offset, name.name_len)).expect("UTF-8 sheet name"))
      .collect::<Vec<_>>();
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(names.contains(&"World"));
    assert_eq!(metadata.sheet_count as usize, sheet_records.len());

    let descriptors = table.field_descriptors.unwrap();
    let world_name = AnStr {
      ptr: b"World".as_ptr(),
      len: 5
    };
    let mut field_count = 0;
    let mut field_bytes_required = 0;
    assert_eq!(
      unsafe {
        descriptors(
          context(&fixture),
          fixture.generation,
          world_name,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut field_count,
          &mut field_bytes_required
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    let mut fields = vec![AnFfxivFieldDescriptorV1::default(); field_count as usize];
    let mut field_bytes = vec![0u8; field_bytes_required as usize];
    assert_eq!(
      unsafe {
        descriptors(
          context(&fixture),
          fixture.generation,
          world_name,
          fields.as_mut_ptr(),
          fields.len() as u32,
          field_bytes.as_mut_ptr(),
          field_bytes.len() as u64,
          &mut field_count,
          &mut field_bytes_required
        )
      },
      AN_OK
    );
    let name_descriptor = fields
      .iter()
      .find(|field| field.ordinal == 1)
      .expect("World.Name descriptor");
    assert_eq!(
      span(&field_bytes, name_descriptor.name_offset, name_descriptor.name_len),
      b"name"
    );

    let values = table.row_values.unwrap();
    let (world_values, world_bytes) = row_values(&fixture, values, "World", 0, 21, AN_FFXIV_NO_SUBROW);
    let world_name_value = world_values
      .iter()
      .find(|value| value.ordinal == 1)
      .expect("World.Name value");
    assert_eq!(
      span(&world_bytes, world_name_value.bytes_offset, world_name_value.bytes_len),
      b"Ravana"
    );

    let (addon_values, addon_bytes) = row_values(&fixture, values, "Addon", 2, 1, AN_FFXIV_NO_SUBROW);
    let addon_text = addon_values
      .iter()
      .find(|value| value.value_kind == andromeda_ffxiv_api::data_abi::AN_FFXIV_VALUE_SESTRING_BYTES)
      .expect("Addon text value");
    assert!(!span(&addon_bytes, addon_text.bytes_offset, addon_text.bytes_len).is_empty());

    let sheet_info = table.sheet_info.unwrap();
    let map_sheet = AnStr {
      ptr: b"MapMarker".as_ptr(),
      len: 9
    };
    let mut map_page_count = 0;
    let mut map_language_count = 0;
    let mut map_total_page_count = 0;
    assert_eq!(
      unsafe {
        sheet_info(
          context(&fixture),
          fixture.generation,
          map_sheet,
          0,
          65535,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut map_page_count,
          &mut map_language_count,
          &mut map_total_page_count
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert!(map_page_count > 0 && map_language_count > 0 && map_total_page_count >= map_page_count);
    let mut map_pages = vec![AnFfxivSheetPageV1::default(); map_page_count as usize];
    let mut map_languages = vec![0u8; map_language_count as usize];
    assert_eq!(
      unsafe {
        sheet_info(
          context(&fixture),
          fixture.generation,
          map_sheet,
          0,
          65535,
          map_pages.as_mut_ptr(),
          map_pages.len() as u32,
          map_languages.as_mut_ptr(),
          map_languages.len() as u32,
          &mut map_page_count,
          &mut map_language_count,
          &mut map_total_page_count
        )
      },
      AN_OK
    );
    assert!(map_languages.windows(2).all(|pair| pair[0] < pair[1]));
    let map_language = map_languages[0];
    let map_page = map_pages
      .iter()
      .find(|page| page.page_start <= 2 && page.page_start.checked_add(page.page_count).is_some_and(|end| 2 < end))
      .expect("MapMarker page for row 2")
      .page_start;
    let keys_callback = table.row_keys.unwrap();
    let mut key_count = 0;
    assert_eq!(
      unsafe {
        keys_callback(
          context(&fixture),
          fixture.generation,
          map_sheet,
          map_language as u32,
          map_page,
          0,
          1024,
          ptr::null_mut(),
          0,
          &mut key_count
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert!(key_count > 0);
    let mut keys = vec![AnFfxivRowKeyV1::default(); key_count as usize];
    assert_eq!(
      unsafe {
        keys_callback(
          context(&fixture),
          fixture.generation,
          map_sheet,
          map_language as u32,
          map_page,
          0,
          1024,
          keys.as_mut_ptr(),
          keys.len() as u32,
          &mut key_count
        )
      },
      AN_OK
    );
    let map_key = keys
      .iter()
      .find(|key| key.row_id == 2 && key.flags == AN_FFXIV_ROW_KEY_HAS_SUBROW)
      .copied()
      .expect("MapMarker row 2 subrow key");
    let (map_values, map_bytes) = row_values(&fixture, values, "MapMarker", map_language as u32, 2, map_key.subrow_id);
    assert!(!map_values.is_empty());
    assert!(map_bytes.len() <= FFXIV_DATA_MAX_OUTPUT_BYTES as usize);

    let mut stale_count = 0;
    let mut stale_required = 0;
    assert_eq!(
      unsafe {
        values(
          context(&fixture),
          fixture.generation + 1,
          world_name,
          0,
          21,
          AN_FFXIV_NO_SUBROW,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut stale_count,
          &mut stale_required
        )
      },
      AN_STATUS_STALE
    );

    let mut wrong_language_count = 0;
    assert_eq!(
      unsafe {
        keys_callback(
          context(&fixture),
          fixture.generation,
          map_sheet,
          99,
          map_page,
          0,
          1,
          ptr::null_mut(),
          0,
          &mut wrong_language_count
        )
      },
      AN_STATUS_UNSUPPORTED
    );

    let mut short_values = vec![
      AnFfxivFieldValueV1 {
        ordinal: u32::MAX,
        ..Default::default()
      };
      world_values.len()
    ];
    let short_before = short_values.clone();
    let mut short_bytes = vec![0xa5u8; world_bytes.len()];
    let short_bytes_before = short_bytes.clone();
    let mut short_count = 0;
    let mut short_required = 0;
    assert_eq!(
      unsafe {
        values(
          context(&fixture),
          fixture.generation,
          world_name,
          0,
          21,
          AN_FFXIV_NO_SUBROW,
          short_values.as_mut_ptr(),
          (world_values.len() - 1) as u32,
          short_bytes.as_mut_ptr(),
          short_bytes.len() as u64,
          &mut short_count,
          &mut short_required
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(
      short_values
        .iter()
        .map(|value| (
          value.ordinal,
          value.value_kind,
          value.value_u64,
          value.bytes_offset,
          value.bytes_len
        ))
        .collect::<Vec<_>>(),
      short_before
        .iter()
        .map(|value| (
          value.ordinal,
          value.value_kind,
          value.value_u64,
          value.bytes_offset,
          value.bytes_len
        ))
        .collect::<Vec<_>>()
    );
    assert_eq!(short_bytes, short_bytes_before);

    // This is deliberately last: it proves the cached route cannot expose a
    // previously admitted archive after the marker retires the generation.
    fixture.data.set_marker_observation_for_test("retired-marker");
    let mut retired_count = 0;
    let mut retired_required = 0;
    assert_eq!(
      unsafe {
        values(
          context(&fixture),
          fixture.generation,
          world_name,
          0,
          21,
          AN_FFXIV_NO_SUBROW,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut retired_count,
          &mut retired_required
        )
      },
      AN_STATUS_NOT_READY
    );
  }

  #[test]
  #[ignore = "requires the approved installed Wine sheet root"]
  fn cached_table_preflights_ffi_regions_before_any_write() {
    let fixture = fixture();
    let table = table(&fixture);
    let metadata = table.metadata.unwrap();

    let mut aliased_record = AnFfxivDataMetadataV1 {
      generation: u64::MAX,
      ..Default::default()
    };
    let aliased_before = aliased_record;
    let mut aliased_bytes = vec![0xa5u8; 128];
    let aliased_bytes_before = aliased_bytes.clone();
    let mut aliased_required = u64::MAX;
    assert_eq!(
      unsafe {
        metadata(
          context(&fixture),
          fixture.generation,
          &mut aliased_record,
          1,
          aliased_bytes.as_mut_ptr(),
          aliased_bytes.len() as u64,
          (&mut aliased_record as *mut AnFfxivDataMetadataV1).cast::<u32>(),
          &mut aliased_required
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(aliased_record.generation, aliased_before.generation);
    assert_eq!(aliased_bytes, aliased_bytes_before);
    assert_eq!(aliased_required, u64::MAX);

    let mut misaligned_count_storage = [0u8; 16];
    let misaligned_count = unsafe { misaligned_count_storage.as_mut_ptr().add(1).cast::<u32>() };
    let mut valid_record = AnFfxivDataMetadataV1 {
      generation: u64::MAX - 1,
      ..Default::default()
    };
    let valid_record_before = valid_record;
    let mut valid_required = u64::MAX;
    assert_eq!(
      unsafe {
        metadata(
          context(&fixture),
          fixture.generation,
          &mut valid_record,
          1,
          ptr::null_mut(),
          0,
          misaligned_count,
          &mut valid_required
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(valid_record.generation, valid_record_before.generation);
    assert_eq!(valid_required, u64::MAX);

    let mut misaligned_storage = AnFfxivDataMetadataV1::default();
    let misaligned_record = unsafe {
      (&mut misaligned_storage as *mut AnFfxivDataMetadataV1)
        .cast::<u8>()
        .add(1)
    }
    .cast::<AnFfxivDataMetadataV1>();
    let mut valid_count = u32::MAX;
    let mut valid_bytes = vec![0x5au8; 128];
    let valid_bytes_before = valid_bytes.clone();
    let mut required = u64::MAX;
    assert_eq!(
      unsafe {
        metadata(
          context(&fixture),
          fixture.generation,
          misaligned_record,
          1,
          valid_bytes.as_mut_ptr(),
          valid_bytes.len() as u64,
          &mut valid_count,
          &mut required
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(valid_count, u32::MAX);
    assert_eq!(required, u64::MAX);
    assert_eq!(valid_bytes, valid_bytes_before);

    let descriptors = table.field_descriptors.unwrap();
    let oversized_sheet = vec![b'x'; MAX_SHEET_NAME_BYTES + 1];
    let mut descriptor_count = u32::MAX;
    let mut descriptor_required = u64::MAX;
    assert_eq!(
      unsafe {
        descriptors(
          context(&fixture),
          fixture.generation,
          AnStr {
            ptr: oversized_sheet.as_ptr(),
            len: oversized_sheet.len() as u64
          },
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut descriptor_count,
          &mut descriptor_required
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
    assert_eq!(descriptor_count, u32::MAX);
    assert_eq!(descriptor_required, u64::MAX);

    let sheet_info = table.sheet_info.unwrap();
    let map_sheet = AnStr {
      ptr: b"MapMarker".as_ptr(),
      len: 9
    };
    let mut page_count = 0;
    let mut language_count = 0;
    let mut total_page_count = 0;
    assert_eq!(
      unsafe {
        sheet_info(
          context(&fixture),
          fixture.generation,
          map_sheet,
          0,
          65535,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut page_count,
          &mut language_count,
          &mut total_page_count
        )
      },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    let mut pages = vec![AnFfxivSheetPageV1::default(); page_count as usize];
    let mut languages = vec![0u8; language_count as usize];
    assert_eq!(
      unsafe {
        sheet_info(
          context(&fixture),
          fixture.generation,
          map_sheet,
          0,
          65535,
          pages.as_mut_ptr(),
          pages.len() as u32,
          languages.as_mut_ptr(),
          languages.len() as u32,
          &mut page_count,
          &mut language_count,
          &mut total_page_count
        )
      },
      AN_OK
    );
    let keys = table.row_keys.unwrap();
    let mut key_count = u32::MAX;
    let page = pages.first().expect("MapMarker page").page_start;
    assert!(matches!(
      unsafe {
        keys(
          context(&fixture),
          fixture.generation,
          map_sheet,
          languages[0] as u32,
          page,
          0,
          1,
          ptr::null_mut(),
          0,
          &mut key_count
        )
      },
      AN_OK | AN_STATUS_BUFFER_TOO_SMALL
    ));
    assert!(key_count != u32::MAX);
  }

  #[test]
  #[ignore = "requires the approved installed Wine sheet root"]
  fn cached_table_resolves_before_activation_and_revokes_after_close() {
    let fixture = bound_fixture();
    let table = table(&fixture);
    let metadata_callback = table.metadata.unwrap();
    let mut count = u32::MAX;
    let mut required = u64::MAX;
    assert_eq!(
      unsafe {
        metadata_callback(
          context(&fixture),
          0,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_NOT_READY
    );
    assert_eq!(count, u32::MAX);
    assert_eq!(required, u64::MAX);

    assert_eq!(fixture.provider.activate_session(42), AN_OK);
    let _metadata = metadata(&fixture, table);
    fixture.provider.close_session(42);
    assert_eq!(
      unsafe {
        metadata_callback(
          context(&fixture),
          0,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_REVOKED
    );
  }

  #[test]
  #[ignore = "requires the approved installed Wine sheet root"]
  fn cached_table_callback_is_revoked_after_session_close_and_deactivate() {
    let closed_fixture = fixture();
    let closed_table = table(&closed_fixture);
    let metadata = closed_table.metadata.unwrap();
    closed_fixture.provider.close_session(42);
    let mut count = 0;
    let mut required = 0;
    assert_eq!(
      unsafe {
        metadata(
          context(&closed_fixture),
          0,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_REVOKED
    );

    let deactivated_fixture = fixture();
    let deactivated_table = table(&deactivated_fixture);
    let metadata = deactivated_table.metadata.unwrap();
    deactivated_fixture.provider.deactivate();
    assert_eq!(
      unsafe {
        metadata(
          context(&deactivated_fixture),
          0,
          ptr::null_mut(),
          0,
          ptr::null_mut(),
          0,
          &mut count,
          &mut required
        )
      },
      AN_STATUS_REVOKED
    );
  }
}
