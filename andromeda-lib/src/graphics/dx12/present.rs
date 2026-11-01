//! DX12 swap-chain selection and the shared DXGI Present dispatch.

use std::{
  cell::Cell,
  ffi::c_void,
  sync::{
    Arc,
    atomic::{AtomicU64, Ordering}
  }
};
use windows::Win32::Graphics::{
  Direct3D12::{D3D12_COMMAND_LIST_TYPE_DIRECT, ID3D12CommandQueue, ID3D12Device, ID3D12Resource},
  Dxgi::{Common::DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SWAP_EFFECT_FLIP_DISCARD, IDXGISwapChain}
};
use windows_core::{Error, HRESULT, IUnknown, Interface, Result};

use crate::{
  exports::{PresentFn, ResizeBuffers1Fn, ResizeBuffersFn},
  graphics::dx11::{
    Backend, ResizeBegin, ResizeGate, TargetMetadata,
    continuations::{self, ReleaseFn},
    register_swapchain
  },
  hooks::{enable_vtable_method, hook_vtable_method}
};

const DXGI_PRESENT_TEST_FLAG: u32 = 0x1;
static NEXT_FRAME: AtomicU64 = AtomicU64::new(1);

thread_local! {
  static ORDINARY_RESIZE: Cell<Option<usize>> = const { Cell::new(None) };
}

struct OrdinaryResizeScope {
  key: usize
}

impl OrdinaryResizeScope {
  fn enter(key: usize) -> Self {
    ORDINARY_RESIZE.with(|scope| scope.set(Some(key)));
    Self { key }
  }

  fn active(key: usize) -> bool {
    ORDINARY_RESIZE.with(|scope| scope.get() == Some(key))
  }
}

impl Drop for OrdinaryResizeScope {
  fn drop(&mut self) {
    ORDINARY_RESIZE.with(|scope| {
      if scope.get() == Some(self.key) {
        scope.set(None);
      }
    });
  }
}

fn overlay_present_flags_supported(flags: u32) -> bool {
  flags == 0 && flags & DXGI_PRESENT_TEST_FLAG == 0
}

fn queue_lineage_matches(
  expected_queue: usize,
  expected_device: usize,
  actual_queue: usize,
  actual_device: usize
) -> bool {
  expected_queue == actual_queue && expected_device == actual_device
}

fn resize1_nested_delegation_allowed(
  scope_key: Option<usize>,
  target_key: usize,
  creation_node_masks: *const u32,
  present_queues: *const *mut c_void
) -> bool {
  scope_key == Some(target_key) && creation_node_masks.is_null() && present_queues.is_null()
}

unsafe fn forward_resize1_exact(
  original: ResizeBuffers1Fn,
  this: *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain3,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32,
  creation_node_masks: *const u32,
  present_queues: *const *mut c_void
) -> HRESULT {
  original(
    this,
    count,
    width,
    height,
    format,
    flags,
    creation_node_masks,
    present_queues
  )
}

pub(crate) struct QueueBinding {
  pub(crate) device: ID3D12Device,
  pub(crate) queue: ID3D12CommandQueue,
  pub(crate) device_identity: usize,
  pub(crate) queue_identity: usize,
  pub(crate) queue_type: u32,
  pub(crate) node_mask: u32,
  pub(crate) adapter_luid_low: u32,
  pub(crate) adapter_luid_high: i32
}

impl QueueBinding {
  pub(crate) fn from_factory_device(device: &IUnknown) -> Result<Arc<Self>> {
    let queue = device.cast::<ID3D12CommandQueue>()?;
    let desc = unsafe { queue.GetDesc() };
    if desc.Type != D3D12_COMMAND_LIST_TYPE_DIRECT {
      return Err(Error::new(
        HRESULT(0x8007_0057u32 as i32),
        "DX12 fixture requires a DIRECT queue"
      ));
    }
    let mut queue_device = None;
    unsafe {
      queue.GetDevice::<ID3D12Device>(&mut queue_device)?;
    }
    let device = queue_device.ok_or_else(|| Error::new(HRESULT(0x8000_4003u32 as i32), "queue returned no device"))?;
    let device_unknown = device.cast::<IUnknown>()?;
    let queue_unknown = queue.cast::<IUnknown>()?;
    let adapter_luid = unsafe { device.GetAdapterLuid() };
    Ok(Arc::new(Self {
      device,
      queue,
      device_identity: device_unknown.as_raw() as usize,
      queue_identity: queue_unknown.as_raw() as usize,
      queue_type: desc.Type.0 as u32,
      node_mask: desc.NodeMask,
      adapter_luid_low: adapter_luid.LowPart as u32,
      adapter_luid_high: adapter_luid.HighPart
    }))
  }
}

pub(crate) struct Dx12Swapchain {
  pub(crate) swapchain: IDXGISwapChain,
  pub(crate) hwnd: windows::Win32::Foundation::HWND,
  pub(crate) generation: u64,
  pub(crate) queue: Arc<QueueBinding>,
  pub(crate) original_present: PresentFn,
  pub(crate) original_resize: Option<ResizeBuffersFn>,
  pub(crate) frame_sequence: u64,
  pub(crate) buffer_index: u32,
  pub(crate) lease: crate::graphics::dx11::resources::PresentLease
}

fn supported(swapchain: &IDXGISwapChain) -> windows_core::Result<windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_DESC> {
  let desc = unsafe { swapchain.GetDesc()? };
  if desc.BufferCount != 2 ||
    desc.BufferDesc.Format != DXGI_FORMAT_R8G8B8A8_UNORM ||
    desc.SampleDesc.Count != 1 ||
    desc.SampleDesc.Quality != 0 ||
    desc.SwapEffect != DXGI_SWAP_EFFECT_FLIP_DISCARD ||
    desc.OutputWindow.0.is_null()
  {
    return Err(Error::new(
      HRESULT(0x8007_0057u32 as i32),
      "unsupported DX12 swapchain contract"
    ));
  }
  Ok(desc)
}

pub(crate) unsafe fn install_swapchain(
  swapchain: IDXGISwapChain,
  factory_device: Option<IUnknown>,
  creation_ticket: u64
) -> std::result::Result<(), String> {
  let desc = supported(&swapchain).map_err(|e| format!("DX12 swapchain validation failed: {e}"))?;
  let device = factory_device.ok_or_else(|| "DX12 swapchain has no captured factory queue".to_string())?;
  let queue = QueueBinding::from_factory_device(&device).map_err(|e| format!("DX12 queue validation failed: {e}"))?;
  let swapchain_device = swapchain
    .GetDevice::<ID3D12Device>()
    .map_err(|error| format!("DX12 swapchain device query failed: {error}"))?;
  let swapchain_device_identity = swapchain_device
    .cast::<IUnknown>()
    .map_err(|error| format!("DX12 swapchain device canonicalization failed: {error}"))?
    .as_raw() as usize;
  if swapchain_device_identity != queue.device_identity {
    return Err("DX12 swapchain and captured queue belong to different devices".to_string());
  }
  // Complete all interface/vtable discovery before taking the named install
  // lock.  The lock only serializes reservations, publication, and enablement.
  let present1_vtable = swapchain
    .cast::<windows::Win32::Graphics::Dxgi::IDXGISwapChain1>()
    .ok()
    .map(|swapchain1| {
      let vtable1 = *(swapchain1.as_raw() as *mut *mut *mut c_void);
      (vtable1, *vtable1.add(22) as usize)
    });
  let resize1_vtable = swapchain
    .cast::<windows::Win32::Graphics::Dxgi::IDXGISwapChain3>()
    .ok()
    .map(|swapchain3| {
      let vtable3 = *(swapchain3.as_raw() as *mut *mut *mut c_void);
      (vtable3, *vtable3.add(continuations::RESIZE_BUFFERS1_SLOT) as usize)
    });
  let _install = continuations::HOOK_INSTALL_LOCK
    .lock()
    .map_err(|_| "shared hook install lock poisoned".to_string())?;
  let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
  let present_slot = *vtable.add(8) as usize;
  let resize_slot = *vtable.add(13) as usize;
  let release_slot = *vtable.add(2) as usize;
  if present1_vtable.is_some_and(|(_, address)| address == present_slot) {
    return Err("DX12 Present and Present1 implementation addresses collide across signatures".to_string());
  }
  let original_present = if let Some(original) = continuations::ORIGINAL_PRESENTS
    .lock()
    .ok()
    .and_then(|m| m.get(&present_slot).copied())
  {
    original
  } else {
    let trampoline =
      hook_vtable_method(vtable, 8, crate::graphics::dx11::dxgi_present_hook as *mut c_void).map_err(|error| {
        format!("failed to create shared DX12 Present hook address={present_slot:#x} slot=8: {error}")
      })?;
    let original: PresentFn = std::mem::transmute(trampoline);
    continuations::ORIGINAL_PRESENTS
      .lock()
      .map_err(|_| "Present registry poisoned".to_string())?
      .insert(present_slot, original);
    original
  };
  if !continuations::HOOKED_PRESENT_SLOTS
    .lock()
    .map_err(|_| "Present registry poisoned".to_string())?
    .contains(&present_slot)
  {
    enable_vtable_method(vtable, 8).map_err(|error| {
      format!("failed to enable shared DX12 Present hook address={present_slot:#x} slot=8: {error}")
    })?;
    continuations::HOOKED_PRESENT_SLOTS
      .lock()
      .map_err(|_| "Present registry poisoned".to_string())?
      .insert(present_slot);
  }
  let original_resize = if let Some(original) = continuations::ORIGINAL_RESIZES
    .lock()
    .ok()
    .and_then(|m| m.get(&resize_slot).copied())
  {
    Some(original)
  } else {
    let trampoline = hook_vtable_method(
      vtable,
      13,
      crate::graphics::dx11::dxgi_resize_buffers_hook as *mut c_void
    )
    .map_err(|error| {
      format!("failed to create shared DX12 ResizeBuffers hook address={resize_slot:#x} slot=13: {error}")
    })?;
    let original: ResizeBuffersFn = std::mem::transmute(trampoline);
    continuations::ORIGINAL_RESIZES
      .lock()
      .map_err(|_| "Resize registry poisoned".to_string())?
      .insert(resize_slot, original);
    if !continuations::ENABLED_RESIZE_SLOTS
      .lock()
      .map_err(|_| "Resize registry poisoned".to_string())?
      .contains(&resize_slot)
    {
      enable_vtable_method(vtable, 13).map_err(|error| {
        format!("failed to enable shared DX12 ResizeBuffers hook address={resize_slot:#x} slot=13: {error}")
      })?;
      continuations::ENABLED_RESIZE_SLOTS
        .lock()
        .map_err(|_| "Resize registry poisoned".to_string())?
        .insert(resize_slot);
    }
    Some(original)
  };
  if let Some((vtable1, present1_slot)) = present1_vtable {
    let install = crate::graphics::dx11::ensure_present1_hook(vtable1, present1_slot).map_err(|error| {
      format!("failed to install shared DX12 Present1 hook address={present1_slot:#x} slot=22: {error}")
    })?;
    log::debug!(
      "DX12 Present1 hook decision: address={present1_slot:#x} original={:#x} created={} enabled_registry=true",
      install.original as usize,
      install.trampoline.is_some()
    );
  }
  if let Some((vtable3, resize1_slot)) = resize1_vtable {
    if !continuations::ORIGINAL_RESIZE1S
      .lock()
      .map_err(|_| "ResizeBuffers1 registry poisoned".to_string())?
      .contains_key(&resize1_slot)
    {
      let trampoline = hook_vtable_method(
        vtable3,
        continuations::RESIZE_BUFFERS1_SLOT,
        crate::graphics::dx11::dxgi_resize_buffers1_hook as *mut c_void
      )
      .map_err(|error| {
        format!(
          "failed to create shared DX12 ResizeBuffers1 hook address={resize1_slot:#x} slot={}: {error}",
          continuations::RESIZE_BUFFERS1_SLOT
        )
      })?;
      let original: ResizeBuffers1Fn = std::mem::transmute(trampoline);
      continuations::ORIGINAL_RESIZE1S
        .lock()
        .map_err(|_| "ResizeBuffers1 registry poisoned".to_string())?
        .insert(resize1_slot, original);
    }
    if !continuations::ENABLED_RESIZE1_SLOTS
      .lock()
      .map_err(|_| "ResizeBuffers1 enabled registry poisoned".to_string())?
      .contains(&resize1_slot)
    {
      enable_vtable_method(vtable3, continuations::RESIZE_BUFFERS1_SLOT).map_err(|error| {
        format!(
          "failed to enable shared DX12 ResizeBuffers1 hook address={resize1_slot:#x} slot={}: {error}",
          continuations::RESIZE_BUFFERS1_SLOT
        )
      })?;
      continuations::ENABLED_RESIZE1_SLOTS
        .lock()
        .map_err(|_| "ResizeBuffers1 enabled registry poisoned".to_string())?
        .insert(resize1_slot);
    }
  }
  let release_key = (vtable as usize, release_slot);
  if !continuations::HOOKED_RELEASE_VTABLES
    .lock()
    .map_err(|_| "Release registry poisoned".to_string())?
    .contains(&release_key)
  {
    let original = if let Some(original) = continuations::ORIGINAL_RELEASES
      .lock()
      .ok()
      .and_then(|m| m.get(&release_slot).copied())
    {
      original
    } else {
      let trampoline =
        hook_vtable_method(vtable, 2, crate::graphics::dx11::dxgi_release_hook as *mut c_void).map_err(|error| {
          format!("failed to create shared DX12 Release hook address={release_slot:#x} slot=2: {error}")
        })?;
      let original: ReleaseFn = std::mem::transmute(trampoline);
      continuations::ORIGINAL_RELEASES
        .lock()
        .map_err(|_| "Release registry poisoned".to_string())?
        .insert(release_slot, original);
      original
    };
    if !continuations::ENABLED_RELEASES
      .lock()
      .map_err(|_| "Release registry poisoned".to_string())?
      .contains(&release_slot)
    {
      enable_vtable_method(vtable, 2).map_err(|error| {
        format!("failed to enable shared DX12 Release hook address={release_slot:#x} slot=2: {error}")
      })?;
      continuations::ENABLED_RELEASES
        .lock()
        .map_err(|_| "Release registry poisoned".to_string())?
        .insert(release_slot);
    }
    let _ = original;
    continuations::HOOKED_RELEASE_VTABLES
      .lock()
      .map_err(|_| "Release registry poisoned".to_string())?
      .insert(release_key);
  }
  // Replacing metadata can release its final queue/device owner.  Native COM
  // destruction must run after the hook-install mutex has been released.
  drop(_install);
  register_swapchain(TargetMetadata {
    backend: Backend::DX12,
    key: swapchain.as_raw() as usize,
    hwnd: desc.OutputWindow.0 as usize,
    generation: 0,
    device_identity: queue.device_identity,
    release_vtable: vtable as usize,
    creation_ticket,
    present: original_present,
    resize: original_resize,
    gate: Arc::new(ResizeGate::new()),
    dx12_queue: Some(queue)
  });
  Ok(())
}

pub(crate) fn find_target(key: usize) -> Option<TargetMetadata> {
  crate::graphics::dx11::find_dx12(key)
}

pub(crate) fn current_frame_sequence() -> u64 {
  NEXT_FRAME.load(Ordering::Relaxed).saturating_sub(1)
}

pub(crate) unsafe fn forward_native(
  original: PresentFn,
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32
) -> HRESULT {
  let hr = original(this, sync_interval, flags);
  #[cfg(feature = "dx12-fixture")]
  crate::graphics::dx12::fixture::record_native_return(hr);
  hr
}

#[cfg(feature = "dx12-fixture")]
struct PreparedPresent {
  original: PresentFn,
  report: crate::graphics::dx12::fixture::PresentReport
}

#[cfg(not(feature = "dx12-fixture"))]
struct PreparedPresent {
  original: PresentFn
}

unsafe fn prepare_present_target(
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32,
  forwarding_original: PresentFn
) -> std::result::Result<PreparedPresent, String> {
  if !overlay_present_flags_supported(flags) {
    return Err("unsupported Present flags".to_string());
  }
  let meta = find_target(this as usize).ok_or_else(|| "DX12 target metadata disappeared".to_string())?;
  let queue = meta
    .dx12_queue
    .clone()
    .ok_or_else(|| "DX12 target has no queue binding".to_string())?;
  let lease = meta
    .gate
    .acquire_present()
    .ok_or_else(|| "DX12 target admission is suspended or busy".to_string())?;
  let frame_sequence = NEXT_FRAME.fetch_add(1, Ordering::Relaxed);
  let swapchain = IDXGISwapChain::from_raw_borrowed(&(this as *mut c_void))
    .map(|v| v.clone())
    .ok_or_else(|| "DX12 Present received an invalid swapchain pointer".to_string())?;
  let swapchain3 = swapchain
    .cast::<windows::Win32::Graphics::Dxgi::IDXGISwapChain3>()
    .map_err(|error| format!("DX12 SwapChain3 identity query failed: {error}"))?;
  let buffer_index = unsafe { swapchain3.GetCurrentBackBufferIndex() };
  let target = Dx12Swapchain {
    swapchain,
    hwnd: windows::Win32::Foundation::HWND(meta.hwnd as _),
    generation: meta.generation,
    queue,
    original_present: meta.present,
    original_resize: meta.resize,
    frame_sequence,
    buffer_index,
    lease
  };
  let render_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
    crate::internal::interfaces::render_on_dx12_present_thread(&target)
  }))
  .map_err(|_| "panic in DX12 UI frame".to_string())
  .and_then(|result| result);
  if let Err(error) = render_result {
    log::error!("DX12 Present overlay suspended: {error}");
    meta.gate.suspend();
    crate::internal::interfaces::retain_failed_dx12_ui_host(meta.key);
    #[cfg(feature = "dx12-fixture")]
    crate::graphics::dx12::fixture::mark_suspended();
    return Err(error);
  }
  #[cfg(feature = "dx12-fixture")]
  {
    let resource = target
      .swapchain
      .GetBuffer::<ID3D12Resource>(target.buffer_index)
      .map_err(|error| format!("DX12 known-PRESENT resource query failed: {error}"))?;
    crate::graphics::dx12::fixture::notify_before(&target, &resource);
    crate::graphics::dx12::fixture::record_overlay_success();
  }
  let original = target.original_present;
  #[cfg(feature = "dx12-fixture")]
  let report = crate::graphics::dx12::fixture::PresentReport::from_target(&target);
  drop(target);
  let _ = (sync_interval, forwarding_original);
  #[cfg(feature = "dx12-fixture")]
  return Ok(PreparedPresent { original, report });
  #[cfg(not(feature = "dx12-fixture"))]
  Ok(PreparedPresent { original })
}

pub(crate) unsafe fn present_target(
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32,
  forwarding_original: PresentFn
) -> HRESULT {
  let suspend_after_failure = || {
    if flags == 0 {
      if let Some(meta) = find_target(this as usize) {
        meta.gate.suspend();
        crate::internal::interfaces::retain_failed_dx12_ui_host(meta.key);
        #[cfg(feature = "dx12-fixture")]
        crate::graphics::dx12::fixture::mark_suspended();
      }
    }
  };
  let prepared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
    prepare_present_target(this, sync_interval, flags, forwarding_original)
  }));
  let prepared = match prepared {
    Ok(Ok(prepared)) => prepared,
    Ok(Err(error)) => {
      log::debug!("DX12 Present overlay skipped: {error}");
      suspend_after_failure();
      return forward_native(forwarding_original, this, sync_interval, flags);
    }
    Err(_) => {
      log::error!("panic in DX12 Present overlay work; forwarding original Present");
      suspend_after_failure();
      return forward_native(forwarding_original, this, sync_interval, flags);
    }
  };
  let hr = forward_native(prepared.original, this, sync_interval, flags);
  #[cfg(feature = "dx12-fixture")]
  {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      crate::graphics::dx12::fixture::notify_after(prepared.report, hr);
    }));
  }
  hr
}

pub(crate) unsafe fn resize_target(
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32,
  original: ResizeBuffersFn
) -> HRESULT {
  let Some(meta) = find_target(this as usize) else {
    return original(this, count, width, height, format, flags);
  };
  match meta.gate.begin_resize() {
    ResizeBegin::Rejected => original(this, count, width, height, format, flags),
    ResizeBegin::Owned => {
      crate::internal::interfaces::retire_dx12_ui_host(meta.key);
      let _ordinary_resize = OrdinaryResizeScope::enter(meta.key);
      let hr = original(this, count, width, height, format, flags);
      let supported_after = if hr.is_ok() {
        IDXGISwapChain::from_raw_borrowed(&(this as *mut _))
          .map(|swapchain| supported(&swapchain).is_ok())
          .unwrap_or(false)
      } else {
        false
      };
      if supported_after {
        let mut refreshed = meta.clone();
        refreshed.generation = crate::graphics::dx11::next_target_generation();
        crate::graphics::dx11::register_swapchain(refreshed);
      }
      meta.gate.finish_resize(supported_after);
      hr
    }
  }
}

pub(crate) unsafe fn resize_target1(
  this: *mut windows::Win32::Graphics::Dxgi::IDXGISwapChain3,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32,
  creation_node_masks: *const u32,
  present_queues: *const *mut c_void,
  original: ResizeBuffers1Fn
) -> HRESULT {
  let key = this as usize;
  if resize1_nested_delegation_allowed(Some(key), key, creation_node_masks, present_queues) &&
    OrdinaryResizeScope::active(key)
  {
    // DXVK's narrow nested delegation: preserve both null arrays and do not
    // change overlay admission state.
    return original(
      this,
      count,
      width,
      height,
      format,
      flags,
      creation_node_masks,
      present_queues
    );
  }
  if let Some(meta) = find_target(key) {
    // Any external ResizeBuffers1, including non-null arrays, is permanently
    // forward-only.  The pointers are never inspected or rewritten.
    meta.gate.disable_permanently();
    #[cfg(feature = "dx12-fixture")]
    crate::graphics::dx12::fixture::mark_suspended();
  }
  original(
    this,
    count,
    width,
    height,
    format,
    flags,
    creation_node_masks,
    present_queues
  )
}

pub(crate) fn release_target(this: *mut c_void, references: u32) {
  if references == 0 {
    if let Some(meta) = find_target(this as usize) {
      crate::graphics::dx11::retire_swapchain(meta.key, meta.release_vtable, meta.generation);
    }
  }
}

#[cfg(test)]
mod policy_tests {
  use super::{
    OrdinaryResizeScope, forward_resize1_exact, overlay_present_flags_supported, queue_lineage_matches,
    resize1_nested_delegation_allowed
  };
  use std::ffi::c_void;
  use std::sync::atomic::{AtomicUsize, Ordering};
  use windows::Win32::Graphics::Dxgi::IDXGISwapChain3;
  use windows_core::HRESULT;

  static LAST_RESIZE1_POINTER: AtomicUsize = AtomicUsize::new(0);

  unsafe extern "system" fn record_resize1(
    _this: *mut IDXGISwapChain3,
    _count: u32,
    _width: u32,
    _height: u32,
    _format: u32,
    _flags: u32,
    masks: *const u32,
    queues: *const *mut c_void
  ) -> HRESULT {
    LAST_RESIZE1_POINTER.store(masks as usize ^ queues as usize, Ordering::Relaxed);
    HRESULT(0)
  }

  #[test]
  fn only_normal_present_flags_are_overlay_eligible() {
    assert!(overlay_present_flags_supported(0));
    assert!(!overlay_present_flags_supported(1));
    assert!(!overlay_present_flags_supported(0x20));
  }

  #[test]
  fn conflicting_queue_lineage_is_rejected() {
    assert!(queue_lineage_matches(0xA, 0xD, 0xA, 0xD));
    assert!(!queue_lineage_matches(0xB, 0xD, 0xA, 0xD));
    assert!(!queue_lineage_matches(0xA, 0xE, 0xA, 0xD));
  }

  #[test]
  fn resize_buffers1_only_delegates_narrow_nested_null_case() {
    assert!(resize1_nested_delegation_allowed(
      Some(7),
      7,
      std::ptr::null(),
      std::ptr::null()
    ));
    assert!(!resize1_nested_delegation_allowed(
      Some(8),
      7,
      std::ptr::null(),
      std::ptr::null()
    ));
    assert!(!resize1_nested_delegation_allowed(
      Some(7),
      7,
      1usize as *const u32,
      std::ptr::null()
    ));
    assert!(!resize1_nested_delegation_allowed(
      Some(7),
      7,
      std::ptr::null(),
      1usize as *const *mut c_void
    ));
  }

  #[test]
  fn typed_resize_buffers1_forward_preserves_both_array_pointers() {
    let masks = 0x1234usize as *const u32;
    let queues = 0x5678usize as *const *mut c_void;
    unsafe {
      let _ = forward_resize1_exact(
        record_resize1,
        std::ptr::null_mut(),
        2,
        800,
        600,
        28,
        0x40,
        masks,
        queues
      );
    }
    assert_eq!(
      LAST_RESIZE1_POINTER.load(Ordering::Relaxed),
      masks as usize ^ queues as usize
    );
  }

  #[test]
  fn ordinary_resize_scope_is_thread_local_and_keyed() {
    let scope = OrdinaryResizeScope::enter(19);
    assert!(OrdinaryResizeScope::active(19));
    assert!(!OrdinaryResizeScope::active(20));
    drop(scope);
    assert!(!OrdinaryResizeScope::active(19));
  }
}
