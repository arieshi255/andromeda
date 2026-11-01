//! Fixture-only payload exports for the DX12 Present contract.

use std::{ffi::c_void, ptr, sync::Mutex};
use windows::Win32::Graphics::Dxgi::{IDXGISwapChain, IDXGISwapChain3};
use windows_core::Interface;

#[path = "../../../tests/dx12-fixture/protocol.rs"]
mod protocol;

use super::present::Dx12Swapchain;

#[derive(Clone, Copy)]
struct Registration {
  observer: protocol::AndromedaDx12FixtureObserver,
  user_data: usize,
  expected_queue_identity: QueueIdentityRaw
}

#[derive(Clone, Copy)]
struct QueueIdentityRaw {
  canonical_iunknown: usize,
  device_canonical_iunknown: usize,
  adapter_luid_low: u32,
  adapter_luid_high: i32,
  queue_type: u32,
  node_mask: u32
}

static REGISTRATION: Mutex<Option<Registration>> = Mutex::new(None);
static STATUS: Mutex<protocol::AndromedaDx12FixtureStatus> = Mutex::new(protocol::AndromedaDx12FixtureStatus {
  abi: protocol::AndromedaDx12FixtureAbiHeader {
    size: protocol::STATUS_SIZE,
    version: protocol::ABI_VERSION
  },
  successful_overlay_frames: 0,
  original_present_returns: 0,
  fixture_errors: 0,
  suspended: 0,
  reserved0: 0,
  last_original_present_hresult: 0,
  last_fixture_error_hresult: 0,
  reserved1: 0
});

#[derive(Clone, Copy)]
pub(crate) struct PresentReport {
  pub(crate) width: u32,
  pub(crate) height: u32,
  pub(crate) buffer_index: u32,
  pub(crate) frame_sequence: u64,
  pub(crate) queue_identity: protocol::AndromedaDx12FixtureQueueIdentity
}

impl PresentReport {
  pub(crate) fn from_target(target: &Dx12Swapchain) -> Self {
    let desc = unsafe { target.swapchain.GetDesc().unwrap_or_default() };
    Self {
      width: desc.BufferDesc.Width,
      height: desc.BufferDesc.Height,
      buffer_index: target.buffer_index,
      frame_sequence: target.frame_sequence,
      queue_identity: queue_identity(target)
    }
  }
}

fn queue_identity(target: &Dx12Swapchain) -> protocol::AndromedaDx12FixtureQueueIdentity {
  protocol::AndromedaDx12FixtureQueueIdentity {
    canonical_iunknown: target.queue.queue_identity as *const c_void,
    device_canonical_iunknown: target.queue.device_identity as *const c_void,
    adapter_luid_low: target.queue.adapter_luid_low,
    adapter_luid_high: target.queue.adapter_luid_high,
    queue_type: target.queue.queue_type,
    node_mask: target.queue.node_mask
  }
}

fn record_error(hr: protocol::Hresult) {
  if let Ok(mut status) = STATUS.lock() {
    status.fixture_errors = status.fixture_errors.saturating_add(1);
    status.last_fixture_error_hresult = hr;
  }
}

pub(crate) fn record_overlay_success() {
  if let Ok(mut status) = STATUS.lock() {
    status.successful_overlay_frames = status.successful_overlay_frames.saturating_add(1);
  }
}

pub(crate) fn record_native_return(hr: windows_core::HRESULT) {
  if let Ok(mut status) = STATUS.lock() {
    status.original_present_returns = status.original_present_returns.saturating_add(1);
    status.last_original_present_hresult = hr.0;
  }
}

pub(crate) fn mark_suspended() {
  if let Ok(mut status) = STATUS.lock() {
    status.suspended = 1;
  }
}

fn identity_mismatch_reason(
  observed: &protocol::AndromedaDx12FixtureQueueIdentity,
  expected: &QueueIdentityRaw
) -> Option<&'static str> {
  if observed.canonical_iunknown as usize != expected.canonical_iunknown {
    Some("canonical_iunknown")
  } else if observed.device_canonical_iunknown as usize != expected.device_canonical_iunknown {
    Some("device_canonical_iunknown")
  } else if observed.adapter_luid_low != expected.adapter_luid_low {
    Some("adapter_luid_low")
  } else if observed.adapter_luid_high != expected.adapter_luid_high {
    Some("adapter_luid_high")
  } else if observed.queue_type != expected.queue_type {
    Some("queue_type")
  } else if observed.node_mask != expected.node_mask {
    Some("node_mask")
  } else {
    None
  }
}

fn log_identity_rejection(
  frame_sequence: u64,
  reason: &str,
  observed: &protocol::AndromedaDx12FixtureQueueIdentity,
  expected: &QueueIdentityRaw
) {
  if frame_sequence <= 2 {
    eprintln!(
      "DX12_FIXTURE notify_before identity_reject sequence={} reason={} \
       expected_queue=0x{:X} observed_queue=0x{:X} \
       expected_device=0x{:X} observed_device=0x{:X} \
       expected_luid=0x{:08X}{:08X} observed_luid=0x{:08X}{:08X} \
       expected_type={} observed_type={} expected_node_mask={} observed_node_mask={}",
      frame_sequence,
      reason,
      expected.canonical_iunknown,
      observed.canonical_iunknown as usize,
      expected.device_canonical_iunknown,
      observed.device_canonical_iunknown as usize,
      expected.adapter_luid_high as u32,
      expected.adapter_luid_low,
      observed.adapter_luid_high as u32,
      observed.adapter_luid_low,
      expected.queue_type,
      observed.queue_type,
      expected.node_mask,
      observed.node_mask
    );
  }
}

pub(crate) fn notify_before(target: &Dx12Swapchain, resource: &windows::Win32::Graphics::Direct3D12::ID3D12Resource) {
  let registration = REGISTRATION.lock().ok().and_then(|registration| *registration);
  let Some(registration) = registration else {
    if target.frame_sequence <= 2 {
      eprintln!(
        "DX12_FIXTURE notify_before missing_registration sequence={}",
        target.frame_sequence
      );
    }
    return;
  };
  let identity = queue_identity(target);
  if let Some(reason) = identity_mismatch_reason(&identity, &registration.expected_queue_identity) {
    log_identity_rejection(
      target.frame_sequence,
      reason,
      &identity,
      &registration.expected_queue_identity
    );
    record_error(protocol::E_INVALIDARG);
    mark_suspended();
    return;
  }
  let frame = protocol::AndromedaDx12FixturePresentFrame {
    abi: protocol::AndromedaDx12FixtureAbiHeader {
      size: protocol::PRESENT_FRAME_SIZE,
      version: protocol::ABI_VERSION
    },
    stage: protocol::PRESENT_STAGE_BEFORE_ORIGINAL,
    present_flags: 0,
    width: PresentReport::from_target(target).width,
    height: PresentReport::from_target(target).height,
    buffer_index: PresentReport::from_target(target).buffer_index,
    reserved0: 0,
    frame_sequence: target.frame_sequence,
    original_present_hresult: 0,
    reserved1: 0,
    resource: resource.as_raw() as *mut c_void,
    queue: target.queue.queue.as_raw() as *mut c_void,
    queue_identity: identity
  };
  let result = unsafe { (registration.observer)(&frame, registration.user_data as *mut c_void) };
  if result != protocol::S_OK {
    record_error(result);
  }
}

pub(crate) fn notify_after(report: PresentReport, original_present_hresult: windows_core::HRESULT) {
  let registration = REGISTRATION.lock().ok().and_then(|registration| *registration);
  let Some(registration) = registration else { return };
  let frame = protocol::AndromedaDx12FixturePresentFrame {
    abi: protocol::AndromedaDx12FixtureAbiHeader {
      size: protocol::PRESENT_FRAME_SIZE,
      version: protocol::ABI_VERSION
    },
    stage: protocol::PRESENT_STAGE_AFTER_ORIGINAL,
    present_flags: 0,
    width: report.width,
    height: report.height,
    buffer_index: report.buffer_index,
    reserved0: 0,
    frame_sequence: report.frame_sequence,
    original_present_hresult: original_present_hresult.0,
    reserved1: 0,
    resource: ptr::null_mut(),
    queue: ptr::null_mut(),
    queue_identity: report.queue_identity
  };
  let result = unsafe { (registration.observer)(&frame, registration.user_data as *mut c_void) };
  if result != protocol::S_OK {
    record_error(result);
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AndromedaDx12FixtureRegister(
  registration: *const protocol::AndromedaDx12FixtureRegistration
) -> protocol::Hresult {
  if registration.is_null() {
    return protocol::E_INVALIDARG;
  }
  let header = unsafe { ptr::read_unaligned(registration.cast::<protocol::AndromedaDx12FixtureAbiHeader>()) };
  if header.size != protocol::REGISTRATION_SIZE || header.version != protocol::ABI_VERSION {
    return protocol::E_INVALIDARG;
  }
  let registration = unsafe { ptr::read_unaligned(registration) };
  if protocol::validate_registration(&registration) != protocol::S_OK {
    return protocol::E_INVALIDARG;
  }
  let registration = Registration {
    observer: registration.observer.unwrap(),
    user_data: registration.user_data as usize,
    expected_queue_identity: QueueIdentityRaw {
      canonical_iunknown: registration.expected_queue_identity.canonical_iunknown as usize,
      device_canonical_iunknown: registration.expected_queue_identity.device_canonical_iunknown as usize,
      adapter_luid_low: registration.expected_queue_identity.adapter_luid_low,
      adapter_luid_high: registration.expected_queue_identity.adapter_luid_high,
      queue_type: registration.expected_queue_identity.queue_type,
      node_mask: registration.expected_queue_identity.node_mask
    }
  };
  if let Ok(mut current) = REGISTRATION.lock() {
    *current = Some(registration);
    protocol::S_OK
  } else {
    protocol::E_INVALIDARG
  }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn AndromedaDx12FixtureQuery(
  status: *mut protocol::AndromedaDx12FixtureStatus
) -> protocol::Hresult {
  if status.is_null() {
    return protocol::E_INVALIDARG;
  }
  let header = unsafe { ptr::read_unaligned(status.cast::<protocol::AndromedaDx12FixtureAbiHeader>()) };
  if header.size != protocol::STATUS_SIZE || header.version != protocol::ABI_VERSION {
    return protocol::E_INVALIDARG;
  }
  let snapshot = match STATUS.lock() {
    Ok(status) => *status,
    Err(_) => return protocol::E_INVALIDARG
  };
  unsafe {
    ptr::write_unaligned(status, snapshot);
  }
  protocol::S_OK
}
