//! Ergonomic Rust wrappers over the canonical Andromeda C ABI.
//!
//! The SDK owns no host resources and defines no second ABI. References,
//! lifetimes, `NonZeroU64`, and closures are local Rust conveniences; every
//! call crossing a DLL boundary is made through `andromeda-abi` declarations.

use andromeda_abi::{
  self as abi, ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_AMBIGUOUS, AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT,
  AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY, AN_STATUS_REVOKED, AN_STATUS_STALE,
  AN_STATUS_UNSUPPORTED, AN_STATUS_VERSION, AnFfxivPlayerSnapshotV1, AnFfxivPlayerV1, AnHostV1, AnMemoryRegionV1,
  AnMemoryV1, AnModuleV1, AnPluginV1, AnRuntimeV1, AnScanV1, AnStr, AnUiV1, field_present, header_matches,
  header_prefix_size
};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use core::num::NonZeroU64;
use core::ptr;
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

const MEMORY_OPERATION_CAP: usize = 16 * 1024 * 1024;
const SCAN_LENGTH_CAP: u64 = 64 * 1024 * 1024;
const SCAN_PATTERN_CAP: usize = 256;
const SCAN_RESULT_CAP: u32 = 8192;

/// A status returned by the C ABI. Unknown numeric values remain errors and are
/// preserved for diagnostics rather than being guessed at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status(pub AnStatus);

impl Status {
  pub const fn raw(self) -> AnStatus {
    self.0
  }

  pub const fn is_known(self) -> bool {
    matches!(
      self.0,
      AN_OK |
        AN_STATUS_INVALID_ARGUMENT |
        AN_STATUS_UNSUPPORTED |
        AN_STATUS_VERSION |
        AN_STATUS_BUFFER_TOO_SMALL |
        AN_STATUS_STALE |
        AN_STATUS_REVOKED |
        AN_STATUS_NOT_READY |
        AN_STATUS_NOT_FOUND |
        AN_STATUS_AMBIGUOUS |
        abi::AN_STATUS_PARTIAL |
        AN_STATUS_FAULT
    )
  }
}

pub type Result<T> = core::result::Result<T, Status>;

fn result_from_status(status: AnStatus) -> Result<()> {
  if status == AN_OK { Ok(()) } else { Err(Status(status)) }
}

fn invalid() -> Status {
  Status(AN_STATUS_INVALID_ARGUMENT)
}

fn unsupported() -> Status {
  Status(AN_STATUS_UNSUPPORTED)
}

fn table_version_error() -> Status {
  Status(AN_STATUS_VERSION)
}

/// A borrowed, non-empty widget identifier. Zero is reserved and rejected.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Id(NonZeroU64);

impl Id {
  pub const fn new(value: u64) -> Option<Self> {
    match NonZeroU64::new(value) {
      Some(value) => Some(Self(value)),
      None => None
    }
  }

  pub const fn get(self) -> u64 {
    self.0.get()
  }
}

fn borrowed_str(value: &str) -> AnStr {
  AnStr {
    ptr: value.as_ptr(),
    len: value.len() as u64
  }
}

/// # Safety
///
/// The span must point to `len` readable bytes that remain valid for `'a`.
/// `u8` has alignment one; callers must still provide a valid allocation and
/// must not use a span larger than `isize::MAX` for `from_raw_parts`.
unsafe fn bytes_from_an_str<'a>(value: AnStr) -> Result<&'a [u8]> {
  if value.ptr.is_null() {
    if value.len == 0 {
      return Ok(&[]);
    }
    return Err(invalid());
  }
  if value.len > isize::MAX as u64 || value.len > usize::MAX as u64 {
    return Err(invalid());
  }
  // The host owns these bytes for the session. The returned lifetime is tied to
  // the borrowed table by callers, not to this local AnStr copy.
  Ok(unsafe { core::slice::from_raw_parts(value.ptr, value.len as usize) })
}

fn checked_table_header<T>(ptr: *const T, expected_major: u32, minimum_minor: u32) -> Result<u32> {
  if ptr.is_null() {
    return Err(invalid());
  }
  let header = ptr.cast::<AnHeader>();
  let size = unsafe { header_prefix_size(header, u32::MAX) }.ok_or(table_version_error())?;
  if !unsafe { header_matches(header, size, expected_major, minimum_minor) } {
    return Err(table_version_error());
  }
  Ok(size)
}

fn require_field<T>(table_size: u32, field: usize) -> Result<()> {
  if field_present(table_size, field, size_of::<T>()) {
    Ok(())
  } else {
    Err(unsupported())
  }
}

fn read_field<T: Copy>(ptr: *const u8, table_size: u32, field: usize) -> Result<T> {
  require_field::<T>(table_size, field)?;
  Ok(unsafe { ptr::read_unaligned(ptr.add(field).cast::<T>()) })
}

#[derive(Clone, Copy)]
struct UiTableRaw {
  ptr: *const AnUiV1,
  size: u32
}

/// A validated borrowed host table. It is not `Send` or `Sync`: the host session
/// and its callbacks have thread and revocation semantics.
pub struct Host<'a> {
  ptr: *const AnHostV1,
  size: u32,
  _lifetime: PhantomData<&'a AnHostV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Host<'a> {
  /// # Safety
  ///
  /// `ptr` must point to a host table readable for the prefix declared by its
  /// header and valid for `'a`. This is normally called from the SDK trampoline.
  pub unsafe fn from_raw(ptr: *const AnHostV1) -> Result<Self> {
    let size = checked_table_header(ptr, ABI_MAJOR, 0)?;
    require_field::<*mut c_void>(size, offset_of!(AnHostV1, session_context))?;
    require_field::<abi::AnQueryInterfaceFn>(size, offset_of!(AnHostV1, query_interface))?;
    Ok(Self {
      ptr,
      size,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn session_context(&self) -> Result<*mut c_void> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, session_context))
  }

  pub fn log(&self, level: u32, message: &str) -> Result<()> {
    let log = read_field::<Option<abi::AnLogFn>>(self.ptr.cast::<u8>(), self.size, offset_of!(AnHostV1, log))?;
    let log = log.ok_or(unsupported())?;
    result_from_status(unsafe { log(self.session_context()?, level, borrowed_str(message)) })
  }

  pub fn ui(&self) -> Result<UiTable<'a>> {
    let query = read_field::<Option<abi::AnQueryInterfaceFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnHostV1, query_interface)
    )?
    .ok_or(unsupported())?;
    let mut output = ptr::null();
    let status = unsafe {
      query(
        self.session_context()?,
        borrowed_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output.cast::<AnUiV1>(), ABI_MAJOR, 0)?;
    Ok(UiTable {
      raw: UiTableRaw {
        ptr: output.cast::<AnUiV1>(),
        size
      },
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn runtime(&self) -> Result<Runtime<'a>> {
    let query = read_field::<Option<abi::AnQueryInterfaceFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnHostV1, query_interface)
    )?
    .ok_or(unsupported())?;
    let mut output = ptr::null();
    let status = unsafe {
      query(
        self.session_context()?,
        borrowed_str("common.runtime"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output.cast::<AnRuntimeV1>(), ABI_MAJOR, 0)?;
    Ok(Runtime {
      ptr: output.cast::<AnRuntimeV1>(),
      size,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  fn query_interface(&self, name: &str) -> Result<(*const c_void, u32)> {
    let query = read_field::<Option<abi::AnQueryInterfaceFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnHostV1, query_interface)
    )?
    .ok_or(unsupported())?;
    let mut output = ptr::null();
    let status = unsafe {
      query(
        self.session_context()?,
        borrowed_str(name),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    };
    result_from_status(status)?;
    let size = checked_table_header(output, ABI_MAJOR, 0)?;
    Ok((output, size))
  }

  pub fn memory(&self) -> Result<Memory<'a>> {
    let (ptr, size) = self.query_interface("common.memory")?;
    Ok(Memory {
      ptr: ptr.cast::<AnMemoryV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn scan(&self) -> Result<Scan<'a>> {
    let (ptr, size) = self.query_interface("common.scan")?;
    Ok(Scan {
      ptr: ptr.cast::<AnScanV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  pub fn ffxiv_player(&self) -> Result<FfxivPlayer<'a>> {
    let (ptr, size) = self.query_interface("game.ffxiv.player")?;
    Ok(FfxivPlayer {
      ptr: ptr.cast::<AnFfxivPlayerV1>(),
      size,
      context: self.session_context()?,
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }
}

/// A validated, borrowed runtime metadata table.
pub struct Runtime<'a> {
  ptr: *const AnRuntimeV1,
  size: u32,
  _lifetime: PhantomData<&'a AnRuntimeV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Runtime<'a> {
  pub fn session_id(&self) -> Result<u64> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, session_id))
  }

  pub fn architecture(&self) -> Result<u32> {
    read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, architecture))
  }

  pub fn game_fingerprint(&self) -> Result<&'a [u8]> {
    let value: AnStr = read_field(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnRuntimeV1, game_fingerprint)
    )?;
    unsafe { bytes_from_an_str(value) }
  }

  pub fn human_version(&self) -> Result<&'a [u8]> {
    let value: AnStr = read_field(self.ptr.cast::<u8>(), self.size, offset_of!(AnRuntimeV1, human_version))?;
    unsafe { bytes_from_an_str(value) }
  }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayerSnapshot {
  pub sampled_at_ns: u64,
  pub sequence: u64,
  pub module_generation: u64,
  pub entity_id: u32,
  pub health: u32,
  pub max_health: u32,
  pub mana: u32,
  pub max_mana: u32,
  pub current_world: u16,
  pub home_world: u16,
  pub class_job: u8,
  pub level: u8,
  pub flags: u32,
  pub name: String
}

fn parse_player_snapshot(raw: *const AnFfxivPlayerSnapshotV1, capacity: u32) -> Result<PlayerSnapshot> {
  let size = checked_output_header(raw, capacity)?;
  let bytes = raw.cast::<u8>();
  let reserved: [u8; 2] = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, reserved))?;
  if reserved != [0; 2] {
    return Err(invalid());
  }
  let name_len: u32 = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, name_len))?;
  if name_len > 64 {
    return Err(invalid());
  }
  let name_utf8: [u8; 64] = read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, name_utf8))?;
  let name = core::str::from_utf8(&name_utf8[..name_len as usize])
    .map_err(|_| invalid())?
    .to_owned();
  Ok(PlayerSnapshot {
    sampled_at_ns: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, sampled_at_ns))?,
    sequence: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, sequence))?,
    module_generation: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, module_generation))?,
    entity_id: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, entity_id))?,
    health: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, health))?,
    max_health: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, max_health))?,
    mana: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, mana))?,
    max_mana: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, max_mana))?,
    current_world: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, current_world))?,
    home_world: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, home_world))?,
    class_job: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, class_job))?,
    level: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, level))?,
    flags: read_field(bytes, size, offset_of!(AnFfxivPlayerSnapshotV1, flags))?,
    name
  })
}

pub struct FfxivPlayer<'a> {
  ptr: *const AnFfxivPlayerV1,
  size: u32,
  context: *mut c_void,
  _lifetime: PhantomData<&'a AnFfxivPlayerV1>,
  _not_send: PhantomData<Rc<()>>
}

impl FfxivPlayer<'_> {
  pub fn snapshot(&self) -> Result<PlayerSnapshot> {
    let snapshot = read_field::<Option<abi::AnFfxivPlayerSnapshotFn>>(
      self.ptr.cast::<u8>(),
      self.size,
      offset_of!(AnFfxivPlayerV1, snapshot)
    )?
    .ok_or(unsupported())?;
    let mut output = core::mem::MaybeUninit::<AnFfxivPlayerSnapshotV1>::uninit();
    let status = unsafe {
      snapshot(
        self.context,
        output.as_mut_ptr(),
        size_of::<AnFfxivPlayerSnapshotV1>() as u32
      )
    };
    if status != AN_OK {
      return Err(Status(status));
    }
    parse_player_snapshot(output.as_ptr(), size_of::<AnFfxivPlayerSnapshotV1>() as u32)
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryRegion {
  pub base: u64,
  pub size: u64,
  pub protection: u32,
  pub state: u32,
  pub kind: u32
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryError {
  Status(Status),
  Partial { status: Status, transferred: u64 },
  Failed { status: Status, transferred: u64 }
}

impl MemoryError {
  pub const fn status(self) -> Status {
    match self {
      Self::Status(status) | Self::Partial { status, .. } | Self::Failed { status, .. } => status
    }
  }

  pub const fn transferred(self) -> Option<u64> {
    match self {
      Self::Status(_) => Some(0),
      Self::Partial { transferred, .. } | Self::Failed { transferred, .. } => Some(transferred)
    }
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScanError {
  Status(Status),
  Count { status: Status, observed: u32 }
}

impl ScanError {
  pub const fn status(self) -> Status {
    match self {
      Self::Status(status) | Self::Count { status, .. } => status
    }
  }

  pub const fn observed(self) -> Option<u32> {
    match self {
      Self::Status(_) => Some(0),
      Self::Count { observed, .. } => Some(observed)
    }
  }
}

fn checked_output_header<T>(ptr: *const T, capacity: u32) -> Result<u32> {
  if ptr.is_null() {
    return Err(invalid());
  }
  let header = ptr.cast::<AnHeader>();
  let size = unsafe { header_prefix_size(header, capacity) }.ok_or(table_version_error())?;
  if !unsafe { header_matches(header, size, ABI_MAJOR, 0) } {
    return Err(table_version_error());
  }
  Ok(size)
}

fn parse_memory_region(raw: *const AnMemoryRegionV1, capacity: u32) -> Result<MemoryRegion> {
  let size = checked_output_header(raw, capacity)?;
  let bytes = raw.cast::<u8>();
  Ok(MemoryRegion {
    base: read_field(bytes, size, offset_of!(AnMemoryRegionV1, base))?,
    size: read_field(bytes, size, offset_of!(AnMemoryRegionV1, size))?,
    protection: read_field(bytes, size, offset_of!(AnMemoryRegionV1, protection))?,
    state: read_field(bytes, size, offset_of!(AnMemoryRegionV1, state))?,
    kind: read_field(bytes, size, offset_of!(AnMemoryRegionV1, kind))?
  })
}

fn parse_module(raw: *const AnModuleV1, capacity: u32) -> Result<(u64, u64, u64, u64, u32, u32, [u8; 32])> {
  let size = checked_output_header(raw, capacity)?;
  let bytes = raw.cast::<u8>();
  Ok((
    read_field(bytes, size, offset_of!(AnModuleV1, handle))?,
    read_field(bytes, size, offset_of!(AnModuleV1, generation))?,
    read_field(bytes, size, offset_of!(AnModuleV1, base))?,
    read_field(bytes, size, offset_of!(AnModuleV1, size))?,
    read_field(bytes, size, offset_of!(AnModuleV1, timestamp))?,
    read_field(bytes, size, offset_of!(AnModuleV1, machine))?,
    read_field(bytes, size, offset_of!(AnModuleV1, sha256))?
  ))
}

fn memory_error(status: AnStatus, transferred: u64) -> MemoryError {
  if status == abi::AN_STATUS_PARTIAL {
    MemoryError::Partial {
      status: Status(status),
      transferred
    }
  } else {
    MemoryError::Failed {
      status: Status(status),
      transferred
    }
  }
}

fn validate_memory_success(len: u64, transferred: u64) -> core::result::Result<u64, MemoryError> {
  if transferred == len {
    Ok(transferred)
  } else {
    Err(MemoryError::Failed {
      status: Status(AN_STATUS_FAULT),
      transferred
    })
  }
}

/// Host memory operations. The wrapper is deliberately `!Send`; worker code
/// may use a separately obtained service table, but this lease does not cross
/// threads or hide raw-address validity requirements.
pub struct Memory<'a> {
  ptr: *const AnMemoryV1,
  size: u32,
  context: *mut c_void,
  _lifetime: PhantomData<&'a AnMemoryV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Memory<'a> {
  fn function<F: Copy>(&self, field: usize) -> core::result::Result<Option<F>, MemoryError> {
    read_field(self.ptr.cast::<u8>(), self.size, field).map_err(MemoryError::Status)
  }

  /// Queries the raw address. The address validity contract is supplied by the
  /// host and is intentionally unsafe at this SDK boundary.
  pub unsafe fn query(&self, address: u64) -> core::result::Result<MemoryRegion, MemoryError> {
    let query = self
      .function::<abi::AnMemoryQueryFn>(offset_of!(AnMemoryV1, query))
      .map_err(|error| error)?
      .ok_or(MemoryError::Status(unsupported()))?;
    let mut output = core::mem::MaybeUninit::<AnMemoryRegionV1>::uninit();
    let status = unsafe {
      query(
        self.context,
        address,
        output.as_mut_ptr(),
        size_of::<AnMemoryRegionV1>() as u32
      )
    };
    if status != AN_OK {
      return Err(MemoryError::Status(Status(status)));
    }
    parse_memory_region(output.as_ptr(), size_of::<AnMemoryRegionV1>() as u32).map_err(MemoryError::Status)
  }

  /// Reads into a caller-owned buffer from the raw address.
  pub unsafe fn read(&self, address: u64, buffer: &mut [u8]) -> core::result::Result<u64, MemoryError> {
    if buffer.len() > MEMORY_OPERATION_CAP {
      return Err(MemoryError::Status(invalid()));
    }
    let read = self
      .function::<abi::AnMemoryReadFn>(offset_of!(AnMemoryV1, read))
      .map_err(|error| error)?
      .ok_or(MemoryError::Status(unsupported()))?;
    let mut transferred = 0u64;
    let status = unsafe {
      read(
        self.context,
        address,
        buffer.as_mut_ptr(),
        buffer.len() as u64,
        &mut transferred
      )
    };
    if status == AN_OK {
      validate_memory_success(buffer.len() as u64, transferred)
    } else {
      Err(memory_error(status, transferred))
    }
  }

  /// Writes caller-owned bytes to the raw address without changing page
  /// protection. The host decides whether the current protection is writable.
  pub unsafe fn write(&self, address: u64, buffer: &[u8]) -> core::result::Result<u64, MemoryError> {
    if buffer.len() > MEMORY_OPERATION_CAP {
      return Err(MemoryError::Status(invalid()));
    }
    let write = self
      .function::<abi::AnMemoryWriteFn>(offset_of!(AnMemoryV1, write))
      .map_err(|error| error)?
      .ok_or(MemoryError::Status(unsupported()))?;
    let mut transferred = 0u64;
    let status = unsafe {
      write(
        self.context,
        address,
        buffer.as_ptr(),
        buffer.len() as u64,
        &mut transferred
      )
    };
    if status == AN_OK {
      validate_memory_success(buffer.len() as u64, transferred)
    } else {
      Err(memory_error(status, transferred))
    }
  }
}

/// A host-owned module lease. It is `!Send`, and Drop closes it through the
/// copied host callback exactly once; the host keeps the underlying module
/// resident while any operation is in flight.
pub struct Module<'a> {
  context: *mut c_void,
  close: abi::AnModuleCloseFn,
  handle: u64,
  generation: u64,
  base: u64,
  size: u64,
  timestamp: u32,
  machine: u32,
  sha256: [u8; 32],
  closed: Cell<bool>,
  _lifetime: PhantomData<&'a AnScanV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Module<'a> {
  pub fn handle(&self) -> u64 {
    self.handle
  }
  pub fn generation(&self) -> u64 {
    self.generation
  }
  pub fn base(&self) -> u64 {
    self.base
  }
  pub fn size(&self) -> u64 {
    self.size
  }
  pub fn timestamp(&self) -> u32 {
    self.timestamp
  }
  pub fn machine(&self) -> u32 {
    self.machine
  }
  pub fn sha256(&self) -> &[u8; 32] {
    &self.sha256
  }

  fn close_inner(&mut self) -> Result<()> {
    if self.closed.replace(true) {
      return Ok(());
    }
    result_from_status(unsafe { (self.close)(self.context, self.handle, self.generation) })
  }

  pub fn close(mut self) -> Result<()> {
    self.close_inner()
  }
}

impl Drop for Module<'_> {
  fn drop(&mut self) {
    let _ = self.close_inner();
  }
}

/// Host module scanning operations. Module leases and this wrapper remain on
/// the calling thread; returned matches are copied into local Rust storage.
pub struct Scan<'a> {
  ptr: *const AnScanV1,
  size: u32,
  context: *mut c_void,
  _lifetime: PhantomData<&'a AnScanV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> Scan<'a> {
  fn function<F: Copy>(&self, field: usize) -> core::result::Result<Option<F>, ScanError> {
    read_field(self.ptr.cast::<u8>(), self.size, field).map_err(ScanError::Status)
  }

  pub fn module_open(&self, name: &str) -> core::result::Result<Module<'a>, ScanError> {
    let open = self
      .function::<abi::AnModuleOpenFn>(offset_of!(AnScanV1, module_open))
      .map_err(|error| error)?
      .ok_or(ScanError::Status(unsupported()))?;
    let close = self
      .function::<abi::AnModuleCloseFn>(offset_of!(AnScanV1, module_close))
      .map_err(|error| error)?
      .ok_or(ScanError::Status(unsupported()))?;
    let mut output = core::mem::MaybeUninit::<AnModuleV1>::uninit();
    let status = unsafe {
      open(
        self.context,
        borrowed_str(name),
        output.as_mut_ptr(),
        size_of::<AnModuleV1>() as u32
      )
    };
    if status != AN_OK {
      return Err(ScanError::Status(Status(status)));
    }
    let (handle, generation, base, size, timestamp, machine, sha256) =
      parse_module(output.as_ptr(), size_of::<AnModuleV1>() as u32).map_err(ScanError::Status)?;
    Ok(Module {
      context: self.context,
      close,
      handle,
      generation,
      base,
      size,
      timestamp,
      machine,
      sha256,
      closed: Cell::new(false),
      _lifetime: PhantomData,
      _not_send: PhantomData
    })
  }

  /// Scans a leased module image. Raw host memory remains an unsafe contract;
  /// this method only validates bounded pattern and range arguments.
  pub unsafe fn scan(
    &self,
    module: &Module<'a>,
    start_offset: u64,
    length: u64,
    pattern: &[u8],
    mask: &[u8],
    expected_count: u32
  ) -> core::result::Result<Vec<u64>, ScanError> {
    if module.closed.get() {
      return Err(ScanError::Status(Status(AN_STATUS_STALE)));
    }
    if length > SCAN_LENGTH_CAP ||
      start_offset.checked_add(length).is_none() ||
      start_offset > module.size ||
      length > module.size.saturating_sub(start_offset) ||
      pattern.is_empty() ||
      pattern.len() > SCAN_PATTERN_CAP ||
      mask.len() != pattern.len() ||
      expected_count == 0 ||
      expected_count > SCAN_RESULT_CAP ||
      mask.iter().any(|value| *value > 1)
    {
      return Err(ScanError::Status(invalid()));
    }
    let scan = self
      .function::<abi::AnScanFn>(offset_of!(AnScanV1, scan))
      .map_err(|error| error)?
      .ok_or(ScanError::Status(unsupported()))?;
    let mut results = vec![0u64; expected_count as usize];
    let mut observed = 0u32;
    let status = unsafe {
      scan(
        self.context,
        module.handle,
        module.generation,
        start_offset,
        length,
        pattern.as_ptr(),
        mask.as_ptr(),
        pattern.len() as u32,
        expected_count,
        results.as_mut_ptr(),
        expected_count,
        &mut observed
      )
    };
    if status == AN_OK {
      if observed > expected_count || observed != expected_count {
        return Err(ScanError::Count {
          status: Status(AN_STATUS_FAULT),
          observed
        });
      }
      Ok(results)
    } else {
      Err(ScanError::Count {
        status: Status(status),
        observed
      })
    }
  }
}

/// A validated, borrowed UI table. A table prefix may omit newer nullable
/// functions; each method checks its own field end before reading it.
pub struct UiTable<'a> {
  raw: UiTableRaw,
  _lifetime: PhantomData<&'a AnUiV1>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiTable<'a> {
  fn function<F: Copy>(&self, field: usize) -> Result<Option<F>> {
    read_field(self.raw.ptr.cast::<u8>(), self.raw.size, field)
  }

  fn frame(self, frame_token: u64, scope_token: u64) -> UiFrame<'a> {
    // The only safe constructor for a frame is this host-validated table path;
    // the public raw constructor is deliberately absent.
    unsafe { UiFrame::from_validated(self.raw, frame_token, scope_token) }
  }
}

/// A frame-scoped UI facade. It is intentionally neither `Send` nor `Sync`, and
/// it cannot be constructed from safe application code or retained by the host.
pub struct UiFrame<'a> {
  raw: UiTableRaw,
  frame_token: u64,
  scope_token: u64,
  _lifetime: PhantomData<&'a mut ()>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiFrame<'a> {
  unsafe fn from_validated(raw: UiTableRaw, frame_token: u64, scope_token: u64) -> Self {
    Self {
      raw,
      frame_token,
      scope_token,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  fn panel_function(&self) -> Result<abi::AnUiPanelFn> {
    self
      .table()
      .function::<abi::AnUiPanelFn>(offset_of!(AnUiV1, panel))?
      .ok_or(unsupported())
  }

  fn table(&self) -> UiTable<'a> {
    UiTable {
      raw: self.raw,
      _lifetime: PhantomData,
      _not_send: PhantomData
    }
  }

  fn label_impl(&mut self, scope_token: u64, text: &str) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiLabelFn>(offset_of!(AnUiV1, label))?
      .ok_or(unsupported())?;
    result_from_status(unsafe { function(self.frame_token, scope_token, borrowed_str(text)) })
  }

  fn button_impl(&mut self, scope_token: u64, id: Id, text: &str) -> Result<bool> {
    let function = self
      .table()
      .function::<abi::AnUiButtonFn>(offset_of!(AnUiV1, button))?
      .ok_or(unsupported())?;
    let mut clicked = 0u8;
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        &mut clicked
      )
    })?;
    Ok(clicked != 0)
  }

  fn checkbox_impl(&mut self, scope_token: u64, id: Id, text: &str, value: &mut bool) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiCheckboxFn>(offset_of!(AnUiV1, checkbox))?
      .ok_or(unsupported())?;
    let mut raw_value = u8::from(*value);
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        &mut raw_value
      )
    })?;
    *value = raw_value != 0;
    Ok(())
  }

  fn slider_impl(&mut self, scope_token: u64, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    let function = self
      .table()
      .function::<abi::AnUiSliderF32Fn>(offset_of!(AnUiV1, slider_f32))?
      .ok_or(unsupported())?;
    result_from_status(unsafe {
      function(
        self.frame_token,
        scope_token,
        id.get(),
        borrowed_str(text),
        value,
        min,
        max
      )
    })
  }

  pub fn label(&mut self, text: &str) -> Result<()> {
    self.label_impl(self.scope_token, text)
  }

  pub fn button(&mut self, id: Id, text: &str) -> Result<bool> {
    self.button_impl(self.scope_token, id, text)
  }

  pub fn checkbox(&mut self, id: Id, text: &str, value: &mut bool) -> Result<()> {
    self.checkbox_impl(self.scope_token, id, text, value)
  }

  pub fn slider_f32(&mut self, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    if !min.is_finite() || !max.is_finite() || min > max {
      return Err(invalid());
    }
    self.slider_impl(self.scope_token, id, text, value, min, max)
  }

  pub fn panel<F>(&mut self, id: Id, title: &str, body: F) -> Result<()>
  where
    F: for<'scope> FnOnce(&mut UiScope<'scope>) -> Result<()>
  {
    let function = self.panel_function()?;
    let mut call = PanelCall {
      table: self.raw,
      callback: Some(body)
    };
    result_from_status(unsafe {
      function(
        self.frame_token,
        self.scope_token,
        id.get(),
        borrowed_str(title),
        Some(panel_trampoline::<F>),
        (&mut call as *mut PanelCall<F>).cast::<c_void>()
      )
    })
  }
}

/// The synchronous scope passed to a panel closure.
pub struct UiScope<'a> {
  frame_token: u64,
  scope_token: u64,
  table: UiTableRaw,
  _lifetime: PhantomData<&'a mut ()>,
  _not_send: PhantomData<Rc<()>>
}

impl<'a> UiScope<'a> {
  fn frame(&mut self) -> UiFrame<'a> {
    unsafe { UiFrame::from_validated(self.table, self.frame_token, self.scope_token) }
  }

  pub fn label(&mut self, text: &str) -> Result<()> {
    self.frame().label(text)
  }

  pub fn button(&mut self, id: Id, text: &str) -> Result<bool> {
    self.frame().button(id, text)
  }

  pub fn checkbox(&mut self, id: Id, text: &str, value: &mut bool) -> Result<()> {
    self.frame().checkbox(id, text, value)
  }

  pub fn slider_f32(&mut self, id: Id, text: &str, value: &mut f32, min: f32, max: f32) -> Result<()> {
    self.frame().slider_f32(id, text, value, min, max)
  }
}

struct PanelCall<F> {
  table: UiTableRaw,
  callback: Option<F>
}

unsafe extern "C" fn panel_trampoline<F>(frame_token: u64, scope_token: u64, user: *mut c_void) -> AnStatus
where
  F: for<'scope> FnOnce(&mut UiScope<'scope>) -> Result<()>
{
  if user.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let call = unsafe { &mut *(user.cast::<PanelCall<F>>()) };
  let Some(callback) = call.callback.take() else {
    return AN_STATUS_STALE;
  };
  let result = catch_unwind(AssertUnwindSafe(|| {
    let mut scope = UiScope {
      frame_token,
      scope_token,
      table: call.table,
      _lifetime: PhantomData,
      _not_send: PhantomData
    };
    callback(&mut scope)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

/// A plugin implemented entirely in Rust but exported only through the C ABI.
pub trait Plugin: Default + 'static {
  fn start(&mut self, _host: &Host<'_>) -> Result<()> {
    Ok(())
  }

  fn frame(&mut self, ui: &mut UiFrame<'_>) -> Result<()>;

  fn stop(&mut self, _reason: u32) -> Result<()> {
    Ok(())
  }
}

struct PluginSlot<P: Plugin> {
  plugin: P,
  host: *const AnHostV1
}

fn entry_inner<P: Plugin>(
  requested_major: u32,
  host: *const AnHeader,
  out_plugin: *mut c_void,
  capacity: u32
) -> Result<()> {
  if requested_major != ABI_MAJOR {
    return Err(Status(AN_STATUS_VERSION));
  }
  if host.is_null() || out_plugin.is_null() {
    return Err(invalid());
  }
  if capacity < size_of::<AnPluginV1>() as u32 {
    return Err(Status(AN_STATUS_BUFFER_TOO_SMALL));
  }
  let host = host.cast::<AnHostV1>();
  let _host_header_size = checked_table_header(host, ABI_MAJOR, 0)?;
  let slot = Box::new(PluginSlot {
    plugin: P::default(),
    host: ptr::null()
  });
  let context = Box::into_raw(slot).cast::<c_void>();
  let descriptor = AnPluginV1 {
    header: AnHeader {
      struct_size: size_of::<AnPluginV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    plugin_context: context,
    start: Some(start_callback::<P>),
    frame: Some(frame_callback::<P>),
    stop: Some(stop_callback::<P>)
  };
  // All validation and fallible construction precede this bounded copy. The
  // descriptor is complete, so no caller bytes are touched on any error path.
  unsafe {
    ptr::copy_nonoverlapping(
      (&descriptor as *const AnPluginV1).cast::<u8>(),
      out_plugin.cast::<u8>(),
      size_of::<AnPluginV1>()
    )
  }
  Ok(())
}

/// C export implementation used by [`export_plugin!`].
pub unsafe fn entry<P: Plugin>(
  requested_major: u32,
  host: *const AnHeader,
  out_plugin: *mut c_void,
  capacity: u32
) -> AnStatus {
  match catch_unwind(AssertUnwindSafe(|| {
    entry_inner::<P>(requested_major, host, out_plugin, capacity)
  })) {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn start_callback<P: Plugin>(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    let host = unsafe { Host::from_raw(host) }?;
    slot.host = host.ptr;
    slot.plugin.start(&host)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn frame_callback<P: Plugin>(context: *mut c_void, frame_token: u64, scope_token: u64) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    if slot.host.is_null() {
      return Err(Status(AN_STATUS_NOT_READY));
    }
    let host = unsafe { Host::from_raw(slot.host) }?;
    let ui = host.ui()?;
    // The only construction of the frame is at this validated callback boundary.
    let mut frame = ui.frame(frame_token, scope_token);
    slot.plugin.frame(&mut frame)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

unsafe extern "C" fn stop_callback<P: Plugin>(context: *mut c_void, reason: u32) -> AnStatus {
  let result = catch_unwind(AssertUnwindSafe(|| {
    if context.is_null() {
      return Err(invalid());
    }
    let slot = unsafe { &mut *(context.cast::<PluginSlot<P>>()) };
    slot.plugin.stop(reason)
  }));
  match result {
    Ok(Ok(())) => AN_OK,
    Ok(Err(status)) => status.raw(),
    Err(_) => AN_STATUS_FAULT
  }
}

/// Generate the sole C ABI export for a Rust plugin type.
#[macro_export]
macro_rules! export_plugin {
  ($plugin:ty) => {
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn andromeda_plugin_entry(
      requested_major: u32,
      host: *const $crate::AnHeader,
      out_plugin: *mut ::core::ffi::c_void,
      capacity: u32
    ) -> $crate::AnStatus {
      $crate::entry::<$plugin>(requested_major, host, out_plugin, capacity)
    }
  };
}

pub use abi::{AnHeader, AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnStatus};

#[cfg(test)]
mod tests {
  use super::*;
  use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
  use std::sync::Mutex;

  static LABELS: AtomicU32 = AtomicU32::new(0);
  static BUTTONS: AtomicU32 = AtomicU32::new(0);
  static PANELS: AtomicU32 = AtomicU32::new(0);
  static MODULE_CLOSES: AtomicU32 = AtomicU32::new(0);
  static MOCK_REVOKED: AtomicBool = AtomicBool::new(false);
  static MOCK_FFXIV_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
  static MOCK_FFXIV_EXTENDED: AtomicBool = AtomicBool::new(false);
  static MOCK_FFXIV_AVAILABLE: AtomicBool = AtomicBool::new(true);
  static MOCK_MEMORY_ERROR_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
  static MOCK_MEMORY_ERROR_COUNT: AtomicU32 = AtomicU32::new(0);
  static MOCK_MEMORY_FORCE_SUCCESS_COUNT: AtomicBool = AtomicBool::new(false);
  static MOCK_SCAN_ERROR_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
  static MOCK_SCAN_ERROR_COUNT: AtomicU32 = AtomicU32::new(0);
  static MOCK_SCAN_FORCE_SUCCESS_COUNT: AtomicBool = AtomicBool::new(false);
  static MOCK_SERVICES_LOCK: Mutex<()> = Mutex::new(());
  static MOCK_MEMORY: Mutex<[u8; 64]> = Mutex::new([1; 64]);

  unsafe extern "C" fn mock_panel(
    frame_token: u64,
    scope_token: u64,
    _id: u64,
    _title: AnStr,
    body: Option<abi::AnUiScopeFn>,
    user: *mut c_void
  ) -> AnStatus {
    PANELS.fetch_add(1, Ordering::Relaxed);
    unsafe { body.expect("panel body")(frame_token, scope_token + 1, user) }
  }

  unsafe extern "C" fn mock_label(_frame_token: u64, _scope_token: u64, _text: AnStr) -> AnStatus {
    LABELS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn mock_button(
    _frame_token: u64,
    _scope_token: u64,
    _id: u64,
    _text: AnStr,
    clicked: *mut u8
  ) -> AnStatus {
    BUTTONS.fetch_add(1, Ordering::Relaxed);
    if clicked.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe { *clicked = 1 };
    AN_OK
  }

  unsafe extern "C" fn mock_checkbox(
    _frame_token: u64,
    _scope_token: u64,
    _id: u64,
    _text: AnStr,
    value: *mut u8
  ) -> AnStatus {
    if value.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe { *value = 1 };
    AN_OK
  }

  unsafe extern "C" fn mock_slider(
    _frame_token: u64,
    _scope_token: u64,
    _id: u64,
    _text: AnStr,
    value: *mut f32,
    _min: f32,
    _max: f32
  ) -> AnStatus {
    if value.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe { *value = 0.75 };
    AN_OK
  }

  static MOCK_UI: AnUiV1 = AnUiV1 {
    header: AnHeader {
      struct_size: size_of::<AnUiV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    panel: Some(mock_panel),
    label: Some(mock_label),
    button: Some(mock_button),
    checkbox: Some(mock_checkbox),
    slider_f32: Some(mock_slider)
  };

  static MOCK_MEMORY_TABLE: AnMemoryV1 = AnMemoryV1 {
    header: AnHeader {
      struct_size: size_of::<AnMemoryV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    query: Some(mock_memory_query),
    read: Some(mock_memory_read),
    write: Some(mock_memory_write)
  };

  static MOCK_SCAN_TABLE: AnScanV1 = AnScanV1 {
    header: AnHeader {
      struct_size: size_of::<AnScanV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    module_open: Some(mock_module_open),
    module_close: Some(mock_module_close),
    scan: Some(mock_scan)
  };

  static MOCK_FFXIV_TABLE: AnFfxivPlayerV1 = AnFfxivPlayerV1 {
    header: AnHeader {
      struct_size: size_of::<AnFfxivPlayerV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    snapshot: Some(mock_ffxiv_snapshot)
  };

  #[repr(C)]
  struct ExtendedFfxivTable {
    table: AnFfxivPlayerV1,
    trailing: u64
  }

  static MOCK_FFXIV_EXTENDED_TABLE: ExtendedFfxivTable = ExtendedFfxivTable {
    table: AnFfxivPlayerV1 {
      header: AnHeader {
        struct_size: size_of::<ExtendedFfxivTable>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      snapshot: Some(mock_ffxiv_snapshot)
    },
    trailing: 0xC0DE
  };

  fn mock_revoked(context: *mut c_void) -> bool {
    context as usize == 1 && MOCK_REVOKED.load(Ordering::Acquire)
  }

  unsafe extern "C" fn mock_memory_query(
    context: *mut c_void,
    _address: u64,
    output: *mut AnMemoryRegionV1,
    capacity: u32
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if output.is_null() || capacity < size_of::<AnMemoryRegionV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    unsafe {
      ptr::write_unaligned(
        output,
        AnMemoryRegionV1 {
          header: AnHeader {
            struct_size: size_of::<AnMemoryRegionV1>() as u32,
            major: ABI_MAJOR,
            minor: ABI_MINOR
          },
          base: 0x1000,
          size: 64,
          protection: 4,
          state: 0x1000,
          kind: 0x20000,
          reserved: 0
        }
      );
    }
    AN_OK
  }

  unsafe extern "C" fn mock_memory_read(
    context: *mut c_void,
    _address: u64,
    buffer: *mut u8,
    len: u64,
    transferred: *mut u64
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if transferred.is_null() || (len != 0 && buffer.is_null()) {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let forced_status = MOCK_MEMORY_ERROR_STATUS.load(Ordering::Acquire);
    if forced_status != AN_OK {
      unsafe {
        *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
      }
      return forced_status;
    }
    if MOCK_MEMORY_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
      unsafe {
        *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
      }
      return AN_OK;
    }
    let count = len.min(4);
    unsafe {
      *transferred = count;
    }
    let memory = MOCK_MEMORY.lock().unwrap();
    unsafe {
      ptr::copy_nonoverlapping(memory.as_ptr(), buffer, count as usize);
    }
    if count < len { abi::AN_STATUS_PARTIAL } else { AN_OK }
  }

  unsafe extern "C" fn mock_memory_write(
    context: *mut c_void,
    _address: u64,
    buffer: *const u8,
    len: u64,
    transferred: *mut u64
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if transferred.is_null() || (len != 0 && buffer.is_null()) {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let forced_status = MOCK_MEMORY_ERROR_STATUS.load(Ordering::Acquire);
    if forced_status != AN_OK {
      unsafe {
        *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
      }
      return forced_status;
    }
    if MOCK_MEMORY_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
      unsafe {
        *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
      }
      return AN_OK;
    }
    let count = len.min(64);
    unsafe {
      *transferred = count;
    }
    let mut memory = MOCK_MEMORY.lock().unwrap();
    unsafe {
      ptr::copy_nonoverlapping(buffer, memory.as_mut_ptr(), count as usize);
    }
    if count < len { abi::AN_STATUS_PARTIAL } else { AN_OK }
  }

  unsafe extern "C" fn mock_module_open(
    context: *mut c_void,
    _name: AnStr,
    output: *mut AnModuleV1,
    capacity: u32
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if output.is_null() || capacity < size_of::<AnModuleV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    unsafe {
      ptr::write_unaligned(
        output,
        AnModuleV1 {
          header: AnHeader {
            struct_size: size_of::<AnModuleV1>() as u32,
            major: ABI_MAJOR,
            minor: ABI_MINOR
          },
          handle: 7,
          generation: 9,
          base: 0x400000,
          size: 0x1000,
          timestamp: 123,
          machine: 0x8664,
          sha256: [0xAB; 32]
        }
      );
    }
    AN_OK
  }

  unsafe extern "C" fn mock_module_close(context: *mut c_void, handle: u64, generation: u64) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if handle != 7 || generation != 9 {
      return AN_STATUS_STALE;
    }
    MODULE_CLOSES.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn mock_scan(
    context: *mut c_void,
    handle: u64,
    generation: u64,
    _start_offset: u64,
    _length: u64,
    pattern: *const u8,
    mask: *const u8,
    pattern_len: u32,
    expected_count: u32,
    results: *mut u64,
    capacity: u32,
    out_count: *mut u32
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    if handle != 7 || generation != 9 || out_count.is_null() || results.is_null() || capacity == 0 {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    unsafe {
      *out_count = 0;
    }
    let forced_status = MOCK_SCAN_ERROR_STATUS.load(Ordering::Acquire);
    if forced_status != AN_OK {
      unsafe {
        *out_count = MOCK_SCAN_ERROR_COUNT.load(Ordering::Acquire);
      }
      return forced_status;
    }
    if MOCK_SCAN_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
      unsafe {
        *out_count = MOCK_SCAN_ERROR_COUNT.load(Ordering::Acquire);
      }
      return AN_OK;
    }
    if pattern_len == 1 && unsafe { *pattern == 0 } && unsafe { *mask == 1 } {
      unsafe {
        *out_count = 1;
      }
      if expected_count != 1 || capacity < 1 {
        return AN_STATUS_AMBIGUOUS;
      }
      unsafe {
        *results = 0x400123;
      }
      AN_OK
    } else {
      AN_STATUS_NOT_FOUND
    }
  }

  unsafe extern "C" fn mock_ffxiv_snapshot(
    context: *mut c_void,
    output: *mut AnFfxivPlayerSnapshotV1,
    capacity: u32
  ) -> AnStatus {
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    let status = MOCK_FFXIV_STATUS.load(Ordering::Acquire);
    if status != AN_OK {
      return status;
    }
    if output.is_null() || capacity < size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let mut name = [0u8; 64];
    name[..7].copy_from_slice(b"Warrior");
    unsafe {
      ptr::write_unaligned(
        output,
        AnFfxivPlayerSnapshotV1 {
          header: AnHeader {
            struct_size: size_of::<AnFfxivPlayerSnapshotV1>() as u32,
            major: ABI_MAJOR,
            minor: ABI_MINOR
          },
          sampled_at_ns: 123_456,
          sequence: 9,
          module_generation: 17,
          entity_id: 0x1234,
          health: 80,
          max_health: 100,
          mana: 40,
          max_mana: 60,
          current_world: 42,
          home_world: 7,
          class_job: 19,
          level: 90,
          reserved: [0; 2],
          flags: abi::FFXIV_PLAYER_FLAG_BEST_EFFORT,
          name_len: 7,
          name_utf8: name
        }
      );
    }
    AN_OK
  }

  unsafe extern "C" fn mock_query(
    context: *mut c_void,
    name: AnStr,
    requested_major: u32,
    min_minor: u32,
    min_size: u32,
    output: *mut *const c_void
  ) -> AnStatus {
    if output.is_null() ||
      requested_major != ABI_MAJOR ||
      min_minor > ABI_MINOR ||
      min_size > size_of::<AnUiV1>() as u32
    {
      return AN_STATUS_VERSION;
    }
    if mock_revoked(context) {
      return AN_STATUS_REVOKED;
    }
    let Ok(name) = (unsafe { bytes_from_an_str(name) }) else {
      return AN_STATUS_INVALID_ARGUMENT;
    };
    if name == b"ui.immediate" {
      unsafe { *output = (&MOCK_UI as *const AnUiV1).cast() };
      AN_OK
    } else if name == b"common.memory" {
      unsafe { *output = (&MOCK_MEMORY_TABLE as *const AnMemoryV1).cast() };
      AN_OK
    } else if name == b"common.scan" {
      unsafe { *output = (&MOCK_SCAN_TABLE as *const AnScanV1).cast() };
      AN_OK
    } else if name == b"game.ffxiv.player" {
      if !MOCK_FFXIV_AVAILABLE.load(Ordering::Acquire) {
        return AN_STATUS_NOT_FOUND;
      }
      if MOCK_FFXIV_EXTENDED.load(Ordering::Acquire) {
        unsafe { *output = (&MOCK_FFXIV_EXTENDED_TABLE.table as *const AnFfxivPlayerV1).cast() };
      } else {
        unsafe { *output = (&MOCK_FFXIV_TABLE as *const AnFfxivPlayerV1).cast() };
      }
      AN_OK
    } else {
      AN_STATUS_NOT_FOUND
    }
  }

  fn mock_host() -> AnHostV1 {
    AnHostV1 {
      header: AnHeader {
        struct_size: size_of::<AnHostV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      session_context: ptr::null_mut(),
      log: None,
      query_interface: Some(mock_query)
    }
  }

  #[test]
  fn common_memory_and_scan_services_copy_results_and_preserve_counts() {
    let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
    MODULE_CLOSES.store(0, Ordering::Relaxed);
    MOCK_REVOKED.store(false, Ordering::Release);
    MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
    MOCK_MEMORY_ERROR_COUNT.store(0, Ordering::Release);
    MOCK_MEMORY_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
    MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
    MOCK_SCAN_ERROR_COUNT.store(0, Ordering::Release);
    MOCK_SCAN_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
    let mut host_raw = mock_host();
    host_raw.session_context = ptr::null_mut();
    let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
    let memory = host.memory().expect("memory service");
    let region = unsafe { memory.query(0x1000) }.expect("memory region");
    assert_eq!(region.base, 0x1000);
    assert_eq!(region.size, 64);

    let mut bytes = [0u8; 8];
    let partial = unsafe { memory.read(0x1000, &mut bytes) }.unwrap_err();
    assert_eq!(
      partial,
      MemoryError::Partial {
        status: Status(abi::AN_STATUS_PARTIAL),
        transferred: 4
      }
    );
    assert_eq!(&bytes[..4], &[1, 1, 1, 1]);
    assert_eq!(unsafe { memory.write(0x1000, &[9, 8]) }.unwrap(), 2);
    let mut persisted = [0u8; 2];
    assert_eq!(unsafe { memory.read(0x1000, &mut persisted) }.unwrap(), 2);
    assert_eq!(persisted, [9, 8]);

    let scan = host.scan().expect("scan service");
    let module = scan.module_open("mock.dll").expect("module lease");
    assert_eq!(module.handle(), 7);
    assert_eq!(module.generation(), 9);
    assert_eq!(module.sha256(), &[0xAB; 32]);
    let matches = unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.expect("literal zero scan");
    assert_eq!(matches, vec![0x400123]);
    let missing = unsafe { scan.scan(&module, 0, 64, &[1], &[1], 1) }.unwrap_err();
    assert_eq!(
      missing,
      ScanError::Count {
        status: Status(AN_STATUS_NOT_FOUND),
        observed: 0
      }
    );
    module.close().expect("explicit close");
    assert_eq!(MODULE_CLOSES.load(Ordering::Relaxed), 1);

    let mut revoked_host_raw = mock_host();
    revoked_host_raw.session_context = 1usize as *mut c_void;
    let revoked_host = unsafe { Host::from_raw(&revoked_host_raw) }.expect("valid revoked host");
    let revoked_memory = revoked_host.memory().expect("memory service before revoke");
    let revoked_scan = revoked_host.scan().expect("scan service before revoke");
    MOCK_REVOKED.store(true, Ordering::Release);
    let mut one = [0u8; 1];
    assert_eq!(
      unsafe { revoked_memory.read(0, &mut one) }.unwrap_err(),
      MemoryError::Failed {
        status: Status(AN_STATUS_REVOKED),
        transferred: 0
      }
    );
    assert!(matches!(
      revoked_scan.module_open("mock.dll"),
      Err(ScanError::Status(Status(AN_STATUS_REVOKED)))
    ));
    MOCK_REVOKED.store(false, Ordering::Release);
  }

  #[test]
  fn memory_and_scan_errors_preserve_nonzero_host_counts_without_results() {
    let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
    MOCK_REVOKED.store(false, Ordering::Release);
    assert_eq!(MemoryError::Status(Status(AN_STATUS_FAULT)).transferred(), Some(0));
    assert_eq!(ScanError::Status(Status(AN_STATUS_FAULT)).observed(), Some(0));
    let host_raw = mock_host();
    let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
    let memory = host.memory().expect("memory service");
    let mut bytes = [0u8; 8];

    MOCK_MEMORY_ERROR_STATUS.store(AN_STATUS_FAULT, Ordering::Release);
    MOCK_MEMORY_ERROR_COUNT.store(3, Ordering::Release);
    assert_eq!(
      unsafe { memory.read(0, &mut bytes) }.unwrap_err(),
      MemoryError::Failed {
        status: Status(AN_STATUS_FAULT),
        transferred: 3
      }
    );
    MOCK_MEMORY_ERROR_STATUS.store(-1234, Ordering::Release);
    MOCK_MEMORY_ERROR_COUNT.store(2, Ordering::Release);
    assert_eq!(
      unsafe { memory.write(0, &[1, 2, 3, 4]) }.unwrap_err(),
      MemoryError::Failed {
        status: Status(-1234),
        transferred: 2
      }
    );

    MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
    let scan = host.scan().expect("scan service");
    let module = scan.module_open("mock.dll").expect("module lease");
    MOCK_SCAN_ERROR_STATUS.store(abi::AN_STATUS_PARTIAL, Ordering::Release);
    MOCK_SCAN_ERROR_COUNT.store(1, Ordering::Release);
    assert_eq!(
      unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.unwrap_err(),
      ScanError::Count {
        status: Status(abi::AN_STATUS_PARTIAL),
        observed: 1
      }
    );
    MOCK_SCAN_ERROR_STATUS.store(-4321, Ordering::Release);
    MOCK_SCAN_ERROR_COUNT.store(2, Ordering::Release);
    assert_eq!(
      unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.unwrap_err(),
      ScanError::Count {
        status: Status(-4321),
        observed: 2
      }
    );
    MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
    MOCK_SCAN_ERROR_COUNT.store(0, Ordering::Release);
    module.close().expect("module close");
  }

  #[test]
  fn invalid_success_counts_become_faults_without_exposing_outputs() {
    let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
    MOCK_REVOKED.store(false, Ordering::Release);
    let host_raw = mock_host();
    let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
    let memory = host.memory().expect("memory service");
    MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
    MOCK_MEMORY_ERROR_COUNT.store(0, Ordering::Release);
    MOCK_MEMORY_FORCE_SUCCESS_COUNT.store(true, Ordering::Release);
    MOCK_MEMORY_ERROR_COUNT.store(4, Ordering::Release);
    let mut bytes = [0u8; 8];
    // The mock reports only four bytes for an eight-byte successful request.
    assert_eq!(
      unsafe { memory.read(0, &mut bytes) }.unwrap_err(),
      MemoryError::Failed {
        status: Status(AN_STATUS_FAULT),
        transferred: 4
      }
    );

    let scan = host.scan().expect("scan service");
    let module = scan.module_open("mock.dll").expect("module lease");
    MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
    MOCK_SCAN_FORCE_SUCCESS_COUNT.store(true, Ordering::Release);
    MOCK_SCAN_ERROR_COUNT.store(2, Ordering::Release);
    // The callback reports more results than the requested capacity with AN_OK.
    let result = unsafe { scan.scan(&module, 0, 64, &[1], &[1], 1) };
    assert_eq!(
      result.unwrap_err(),
      ScanError::Count {
        status: Status(AN_STATUS_FAULT),
        observed: 2
      }
    );
    MOCK_SCAN_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
    module.close().expect("module close");
  }

  #[test]
  fn ffxiv_player_snapshot_is_normalized_and_failures_are_preserved() {
    let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
    MOCK_REVOKED.store(false, Ordering::Release);
    MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
    MOCK_FFXIV_EXTENDED.store(true, Ordering::Release);
    MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
    let host_raw = mock_host();
    let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
    let player = host.ffxiv_player().expect("FFXIV player interface");
    let snapshot = player.snapshot().expect("player snapshot");
    assert_eq!(snapshot.sampled_at_ns, 123_456);
    assert_eq!(snapshot.sequence, 9);
    assert_eq!(snapshot.module_generation, 17);
    assert_eq!(snapshot.entity_id, 0x1234);
    assert_eq!(snapshot.health, 80);
    assert_eq!(snapshot.max_health, 100);
    assert_eq!(snapshot.mana, 40);
    assert_eq!(snapshot.max_mana, 60);
    assert_eq!(snapshot.current_world, 42);
    assert_eq!(snapshot.home_world, 7);
    assert_eq!(snapshot.class_job, 19);
    assert_eq!(snapshot.level, 90);
    assert_eq!(snapshot.flags, abi::FFXIV_PLAYER_FLAG_BEST_EFFORT);
    assert_eq!(snapshot.name, "Warrior");

    MOCK_FFXIV_STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
    assert_eq!(player.snapshot().unwrap_err(), Status(AN_STATUS_NOT_READY));

    MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
    let mut short = [0xA5u8; size_of::<AnFfxivPlayerSnapshotV1>() + 8];
    let before = short;
    let status = unsafe {
      (MOCK_FFXIV_TABLE.snapshot.unwrap())(
        ptr::null_mut(),
        short.as_mut_ptr().cast(),
        (size_of::<AnFfxivPlayerSnapshotV1>() - 1) as u32
      )
    };
    assert_eq!(status, AN_STATUS_BUFFER_TOO_SMALL);
    assert_eq!(short, before);

    let mut revoked_raw = mock_host();
    revoked_raw.session_context = 1usize as *mut c_void;
    let revoked_host = unsafe { Host::from_raw(&revoked_raw) }.expect("valid revoked host");
    let revoked_player = revoked_host.ffxiv_player().expect("cached player table");
    MOCK_REVOKED.store(true, Ordering::Release);
    assert_eq!(revoked_player.snapshot().unwrap_err(), Status(AN_STATUS_REVOKED));
    MOCK_REVOKED.store(false, Ordering::Release);
    MOCK_FFXIV_EXTENDED.store(false, Ordering::Release);
    MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
  }

  #[test]
  fn ffxiv_player_interface_can_be_unavailable_and_major_mismatch_fails() {
    let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
    MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
    MOCK_FFXIV_EXTENDED.store(false, Ordering::Release);
    MOCK_FFXIV_AVAILABLE.store(false, Ordering::Release);
    let host_raw = mock_host();
    let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
    assert!(matches!(host.ffxiv_player(), Err(Status(AN_STATUS_NOT_FOUND))));
    let mut output = ptr::null();
    assert_eq!(
      unsafe {
        (mock_query)(
          ptr::null_mut(),
          borrowed_str("game.missing"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_STATUS_NOT_FOUND
    );
    MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
    assert!(host.ffxiv_player().is_ok());
    assert_eq!(
      unsafe {
        (mock_query)(
          ptr::null_mut(),
          borrowed_str("game.ffxiv.player"),
          ABI_MAJOR + 1,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_STATUS_VERSION
    );
  }

  #[test]
  fn sdk_widgets_update_state_and_nested_scope() {
    LABELS.store(0, Ordering::Relaxed);
    BUTTONS.store(0, Ordering::Relaxed);
    PANELS.store(0, Ordering::Relaxed);
    let host = mock_host();
    let host = unsafe { Host::from_raw(&host) }.expect("valid host");
    let mut frame = host.ui().expect("UI table").frame(11, 20);
    let mut clicked = false;
    let mut enabled = false;
    let mut amount = 0.0;
    frame
      .panel(Id::new(100).unwrap(), "Panel", |scope| {
        scope.label("label")?;
        if scope.button(Id::new(1).unwrap(), "button")? {
          clicked = true;
        }
        scope.checkbox(Id::new(2).unwrap(), "enabled", &mut enabled)?;
        scope.slider_f32(Id::new(3).unwrap(), "amount", &mut amount, 0.0, 1.0)
      })
      .expect("nested panel");
    assert!(clicked);
    assert!(enabled);
    assert_eq!(amount, 0.75);
    assert!(LABELS.load(Ordering::Relaxed) >= 1);
    assert!(BUTTONS.load(Ordering::Relaxed) >= 1);
    assert!(PANELS.load(Ordering::Relaxed) >= 1);
    assert_eq!(Id::new(0), None);
  }

  #[test]
  fn panel_panic_becomes_fault_status() {
    let host = mock_host();
    let host = unsafe { Host::from_raw(&host) }.expect("valid host");
    let mut frame = host.ui().expect("UI table").frame(1, 2);
    let result = frame.panel(Id::new(1).unwrap(), "panic", |_scope| -> Result<()> {
      panic!("test panic must not cross C callback")
    });
    assert_eq!(result, Err(Status(AN_STATUS_FAULT)));
  }

  #[test]
  fn omitted_newer_ui_field_degrades_without_newest_size_dereference() {
    let mut allocation = vec![0u8; offset_of!(AnUiV1, label)];
    unsafe {
      ptr::write_unaligned(
        allocation.as_mut_ptr().cast::<AnHeader>(),
        AnHeader {
          struct_size: allocation.len() as u32,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        }
      );
      ptr::write_unaligned(
        allocation
          .as_mut_ptr()
          .add(offset_of!(AnUiV1, panel))
          .cast::<Option<abi::AnUiPanelFn>>(),
        Some(mock_panel)
      );
    }
    let table = UiTable {
      raw: UiTableRaw {
        ptr: allocation.as_ptr().cast(),
        size: allocation.len() as u32
      },
      _lifetime: PhantomData,
      _not_send: PhantomData
    };
    let mut frame = table.frame(3, 4);
    assert_eq!(frame.label("omitted"), Err(Status(AN_STATUS_UNSUPPORTED)));
    assert_eq!(
      frame.button(Id::new(1).unwrap(), "omitted"),
      Err(Status(AN_STATUS_UNSUPPORTED))
    );
  }

  #[derive(Default)]
  struct PanicPlugin;

  impl Plugin for PanicPlugin {
    fn frame(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
      panic!("test plugin panic")
    }
  }

  #[test]
  fn entry_rejects_major_prefix_and_capacity_without_writes() {
    let host = mock_host();
    let mut output = [0xa5u8; size_of::<AnPluginV1>()];
    let output_ptr = output.as_mut_ptr().cast::<c_void>();
    assert_eq!(
      unsafe { entry::<PanicPlugin>(ABI_MAJOR + 1, &host.header, output_ptr, output.len() as u32) },
      AN_STATUS_VERSION
    );
    assert!(output.iter().all(|value| *value == 0xa5));
    assert_eq!(
      unsafe { entry::<PanicPlugin>(ABI_MAJOR, &host.header, output_ptr, (output.len() - 1) as u32) },
      AN_STATUS_BUFFER_TOO_SMALL
    );
    assert!(output.iter().all(|value| *value == 0xa5));
    let mut short_host = host;
    short_host.header.struct_size = size_of::<AnHeader>() as u32 - 1;
    assert_eq!(
      unsafe { entry::<PanicPlugin>(ABI_MAJOR, &short_host.header, output_ptr, output.len() as u32) },
      AN_STATUS_VERSION
    );
    assert!(output.iter().all(|value| *value == 0xa5));
  }

  #[test]
  fn entry_callbacks_catch_plugin_panic() {
    let host = mock_host();
    let mut output = [0u8; size_of::<AnPluginV1>()];
    assert_eq!(
      unsafe { entry::<PanicPlugin>(ABI_MAJOR, &host.header, output.as_mut_ptr().cast(), output.len() as u32) },
      AN_OK
    );
    let descriptor = unsafe { ptr::read_unaligned(output.as_ptr().cast::<AnPluginV1>()) };
    assert_eq!(
      unsafe { descriptor.start.expect("start")(descriptor.plugin_context, &host) },
      AN_OK
    );
    assert_eq!(
      unsafe { descriptor.frame.expect("frame")(descriptor.plugin_context, 1, 2) },
      AN_STATUS_FAULT
    );
  }
}
