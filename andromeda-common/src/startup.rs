//! Versioned, game-neutral bootstrap/payload handoff. See startup-handshake.md.
use crate::config::{StartupConfig, startup_config::StartupStr};
use std::mem::size_of;

pub const MAJOR: u32 = 1;
pub const MINOR: u32 = 0;
pub const GATE_COMPLETE: u32 = 1;
pub const PLAN_INSTALLED: u32 = 2;
pub const PLAN_NOT_APPLICABLE: u32 = 4;
pub const STRINGS_COPIED: u32 = 1;
pub const PAYLOAD_READY: u32 = 2;
pub const OK: u32 = 0;
pub const INVALID: u32 = 1;
pub const UNSUPPORTED: u32 = 2;
pub const FAILED: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Header {
  pub struct_size: u32,
  pub major: u32,
  pub minor: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Request {
  pub header: Header,
  pub bootstrap_results: u32,
  pub process_name: StartupStr,
  pub version: StartupStr
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Acknowledgement {
  pub struct_size: u32,
  pub major: u32,
  pub minor: u32,
  pub bootstrap_results: u32,
  pub payload_results: u32
}

pub type Entrypoint = unsafe extern "system" fn(*const Request, u32, *mut Acknowledgement, u32) -> u32;

impl Request {
  pub fn new(config: StartupConfig, bootstrap_results: u32) -> Self {
    Self {
      header: Header {
        struct_size: size_of::<Self>() as u32,
        major: MAJOR,
        minor: MINOR
      },
      bootstrap_results,
      process_name: config.process_name,
      version: config.version
    }
  }
}

pub fn valid_bootstrap_results(bits: u32) -> bool {
  bits == GATE_COMPLETE | PLAN_INSTALLED || bits == GATE_COMPLETE | PLAN_NOT_APPLICABLE
}

impl Acknowledgement {
  pub fn accepts(&self, request: &Request) -> bool {
    self.struct_size == size_of::<Self>() as u32 &&
      self.major == MAJOR &&
      self.minor == MINOR &&
      self.bootstrap_results == request.bootstrap_results &&
      valid_bootstrap_results(self.bootstrap_results) &&
      self.payload_results == STRINGS_COPIED | PAYLOAD_READY
  }
}

/// Validate and copy all borrowed input before invoking initialization.
///
/// # Safety
/// Non-null pointers must designate readable/writable storage for their supplied
/// capacities, respectively, with no overlap. Nonempty spans must be readable for
/// their lengths throughout this call. The callback must not unwind across FFI.
/// Unaligned wire storage is supported. No pointers are retained.
pub unsafe fn receive(
  request: *const Request,
  request_capacity: u32,
  acknowledgement: *mut Acknowledgement,
  acknowledgement_capacity: u32,
  initialize: impl FnOnce(String, String) -> bool
) -> u32 {
  if acknowledgement.is_null() || acknowledgement_capacity < size_of::<Acknowledgement>() as u32 {
    return INVALID;
  }
  unsafe { acknowledgement.write_unaligned(Acknowledgement::default()) };
  if request.is_null() || request_capacity < size_of::<Header>() as u32 {
    return INVALID;
  }
  let header = unsafe { request.cast::<Header>().read_unaligned() };
  if header.struct_size > request_capacity || header.struct_size < size_of::<Request>() as u32 {
    return INVALID;
  }
  if header.major != MAJOR || header.minor > MINOR {
    return UNSUPPORTED;
  }
  let request = unsafe { request.read_unaligned() };
  if !valid_bootstrap_results(request.bootstrap_results) {
    return INVALID;
  }
  let Ok(process_name) = (unsafe { request.process_name.to_owned() }) else {
    return INVALID;
  };
  let Ok(version) = (unsafe { request.version.to_owned() }) else {
    return INVALID;
  };
  let ready = initialize(process_name, version);
  unsafe {
    acknowledgement.write_unaligned(Acknowledgement {
      struct_size: size_of::<Acknowledgement>() as u32,
      major: MAJOR,
      minor: MINOR,
      bootstrap_results: request.bootstrap_results,
      payload_results: STRINGS_COPIED | if ready { PAYLOAD_READY } else { 0 }
    })
  };
  if ready { OK } else { FAILED }
}

#[cfg(test)]
#[path = "startup_tests.rs"]
mod tests;
