//! ABI-only contract for the opt-in DX12 Present fixture.
//!
//! This file is deliberately not production wiring.  The future fixture host
//! and payload test use these declarations to load the two frozen payload
//! exports without depending on the bridge's Rust implementation details.

use core::{ffi::c_void, mem::size_of};

/// The only ABI version currently accepted by the fixture payload.
pub const ABI_VERSION: u32 = 1;

/// HRESULT values are kept as their Windows ABI representation so this file
/// does not make the fixture protocol depend on a particular `windows` crate.
pub type Hresult = i32;

pub const S_OK: Hresult = 0;
pub const E_INVALIDARG: Hresult = 0x8007_0057u32 as i32;

/// Common prefix of every size/version-checked protocol structure.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AndromedaDx12FixtureAbiHeader {
  pub size: u32,
  pub version: u32
}

impl AndromedaDx12FixtureAbiHeader {
  pub const fn for_size(size: usize) -> Self {
    Self {
      size: size as u32,
      version: ABI_VERSION
    }
  }
}

/// Metadata for the canonical COM identity of the selected direct queue and
/// its device.  The pointers are identity metadata borrowed from the host;
/// the payload never owns or releases them through this protocol.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AndromedaDx12FixtureQueueIdentity {
  pub canonical_iunknown: *const c_void,
  pub device_canonical_iunknown: *const c_void,
  pub adapter_luid_low: u32,
  pub adapter_luid_high: i32,
  pub queue_type: u32,
  pub node_mask: u32
}

/// The observer is called with a frame record whose D3D12 pointers are
/// borrowed for the duration of the callback.  It must not retain, release,
/// or use either pointer after returning.
pub type AndromedaDx12FixtureObserver =
  unsafe extern "system" fn(frame: *const AndromedaDx12FixturePresentFrame, user_data: *mut c_void) -> Hresult;

/// Frame lifecycle values passed to [`AndromedaDx12FixtureObserver`].
pub const PRESENT_STAGE_BEFORE_ORIGINAL: u32 = 1;
pub const PRESENT_STAGE_AFTER_ORIGINAL: u32 = 2;

/// A borrowed Present callback record.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AndromedaDx12FixturePresentFrame {
  pub abi: AndromedaDx12FixtureAbiHeader,
  pub stage: u32,
  pub present_flags: u32,
  pub width: u32,
  pub height: u32,
  pub buffer_index: u32,
  pub reserved0: u32,
  pub frame_sequence: u64,
  /// Exact HRESULT returned by the original Present for the after-original
  /// stage.  It is zero for the before-original stage.
  pub original_present_hresult: Hresult,
  pub reserved1: u32,
  /// Borrowed `ID3D12Resource*` for the current swap-chain back buffer.
  pub resource: *mut c_void,
  /// Borrowed `ID3D12CommandQueue*` selected by the hook.
  pub queue: *mut c_void,
  pub queue_identity: AndromedaDx12FixtureQueueIdentity
}

/// Registration sent to the fixture-only payload export.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AndromedaDx12FixtureRegistration {
  pub abi: AndromedaDx12FixtureAbiHeader,
  pub observer: Option<AndromedaDx12FixtureObserver>,
  pub user_data: *mut c_void,
  /// Queue A's identity.  The payload rejects a Present queue whose canonical
  /// identity does not match this metadata; queue B is intentionally unused.
  pub expected_queue_identity: AndromedaDx12FixtureQueueIdentity,
  pub reserved0: u64
}

/// Status returned by the fixture-only query export.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AndromedaDx12FixtureStatus {
  pub abi: AndromedaDx12FixtureAbiHeader,
  pub successful_overlay_frames: u64,
  pub original_present_returns: u64,
  pub fixture_errors: u64,
  pub suspended: u32,
  pub reserved0: u32,
  pub last_original_present_hresult: Hresult,
  pub last_fixture_error_hresult: Hresult,
  pub reserved1: u32
}

/// Signature of the frozen `AndromedaDx12FixtureRegister` payload export.
pub type AndromedaDx12FixtureRegisterFn =
  unsafe extern "system" fn(registration: *const AndromedaDx12FixtureRegistration) -> Hresult;

/// Signature of the frozen `AndromedaDx12FixtureQuery` payload export.
pub type AndromedaDx12FixtureQueryFn = unsafe extern "system" fn(status: *mut AndromedaDx12FixtureStatus) -> Hresult;

/// Export names are kept as NUL-terminated bytes for `GetProcAddress`.
pub const REGISTER_EXPORT_NAME: &[u8] = b"AndromedaDx12FixtureRegister\0";
pub const QUERY_EXPORT_NAME: &[u8] = b"AndromedaDx12FixtureQuery\0";

pub const REGISTRATION_SIZE: u32 = size_of::<AndromedaDx12FixtureRegistration>() as u32;
pub const PRESENT_FRAME_SIZE: u32 = size_of::<AndromedaDx12FixturePresentFrame>() as u32;
pub const STATUS_SIZE: u32 = size_of::<AndromedaDx12FixtureStatus>() as u32;

/// Validate the registration header before dereferencing any callback field.
pub fn validate_registration(registration: &AndromedaDx12FixtureRegistration) -> Hresult {
  if registration.abi.size != REGISTRATION_SIZE ||
    registration.abi.version != ABI_VERSION ||
    registration.observer.is_none()
  {
    return E_INVALIDARG;
  }
  S_OK
}

/// Validate a caller-provided status buffer before the query export writes it.
pub fn validate_status(status: &AndromedaDx12FixtureStatus) -> Hresult {
  if status.abi.size != STATUS_SIZE || status.abi.version != ABI_VERSION {
    return E_INVALIDARG;
  }
  S_OK
}

/// Construct a correctly sized registration header.
pub const fn registration_header() -> AndromedaDx12FixtureAbiHeader {
  AndromedaDx12FixtureAbiHeader::for_size(REGISTRATION_SIZE as usize)
}

/// Construct a correctly sized status header for a query buffer.
pub const fn status_header() -> AndromedaDx12FixtureAbiHeader {
  AndromedaDx12FixtureAbiHeader::for_size(STATUS_SIZE as usize)
}
