use andromeda_abi::{self as abi, AN_OK, AN_STATUS_FAULT, AN_STATUS_STALE, AnModuleV1, AnScanV1};
use core::cell::Cell;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use std::rc::Rc;

use crate::interface::{borrowed_str, checked_output_header, read_field};
use crate::status::{Result, Status, invalid, result_from_status, unsupported};

const SCAN_LENGTH_CAP: u64 = 64 * 1024 * 1024;
const SCAN_PATTERN_CAP: usize = 256;
const SCAN_RESULT_CAP: u32 = 8192;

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
  pub(crate) ptr: *const AnScanV1,
  pub(crate) size: u32,
  pub(crate) context: *mut c_void,
  pub(crate) _lifetime: PhantomData<&'a AnScanV1>,
  pub(crate) _not_send: PhantomData<Rc<()>>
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
