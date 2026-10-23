use andromeda_abi::{self as abi, AN_OK, AN_STATUS_FAULT, AnMemoryRegionV1, AnMemoryV1, AnStatus};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use std::rc::Rc;

use crate::interface::{checked_output_header, read_field};
use crate::status::{Result, Status, invalid, unsupported};

const MEMORY_OPERATION_CAP: usize = 16 * 1024 * 1024;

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
  pub(crate) ptr: *const AnMemoryV1,
  pub(crate) size: u32,
  pub(crate) context: *mut c_void,
  pub(crate) _lifetime: PhantomData<&'a AnMemoryV1>,
  pub(crate) _not_send: PhantomData<Rc<()>>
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
