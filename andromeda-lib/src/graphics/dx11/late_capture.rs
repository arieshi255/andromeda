//! Late DX11 capture readiness and the disposable address probe.
//!
//! The probe is deliberately not a target.  It is only used to discover the
//! public implementation addresses used by the application DXGI chain.

use log::{info, warn};
use once_cell::sync::Lazy;
#[cfg(test)]
use std::sync::{Arc, Barrier};
use std::{
  cell::Cell,
  collections::HashMap,
  ffi::c_void,
  marker::PhantomData,
  rc::Rc,
  sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU8, Ordering}
  }
};
use windows::{
  Win32::{
    Foundation::{HINSTANCE, HWND},
    Graphics::{
      Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL},
      Direct3D11::{D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION, ID3D11Device, ID3D11DeviceContext},
      Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC},
      Dxgi::{
        DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGISwapChain,
        IDXGISwapChain1
      }
    },
    System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GetModuleHandleExW},
    System::{
      LibraryLoader::GetModuleHandleW,
      Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, VirtualQuery
      }
    },
    UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, IsWindow, WS_OVERLAPPED}
  },
  core::w
};
use windows_core::Interface;

use super::{
  continuations::{ENABLED_PRESENT1_SLOTS, FAILED_PRESENT1_SLOTS, ORIGINAL_PRESENT1S, ORIGINAL_PRESENTS},
  factory_hooks::DX11_HOOKS,
  swapchain_hooks::{dxgi_present_hook, dxgi_present1_hook}
};
use crate::exports::{Present1Fn, PresentFn};
use crate::hooks::{enable_vtable_method_native, format_native_hook_error, hook_vtable_method};

const LATE_IDLE: u8 = 0;
const LATE_PROBING: u8 = 1;
const LATE_READY: u8 = 2;
const LATE_ELIGIBLE: u8 = 3;
const LATE_UNAVAILABLE: u8 = 4;
const LATE_FAILED_RESIDENT: u8 = 5;

thread_local! {
  static PROBE_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Suppresses creation observation while a probe is creating, inspecting, or
/// tearing down its disposable COM objects.  A depth counter is required: the
/// application DLL may re-enter a creation API while AddRef or QI runs.
pub(super) struct ProbeScope {
  _not_send: PhantomData<Rc<()>>
}

impl ProbeScope {
  pub(super) fn enter() -> Self {
    PROBE_DEPTH.with(|depth| depth.set(depth.get().saturating_add(1)));
    Self { _not_send: PhantomData }
  }

  pub(super) fn active() -> bool {
    PROBE_DEPTH.with(|depth| depth.get() != 0)
  }
}

impl Drop for ProbeScope {
  fn drop(&mut self) {
    PROBE_DEPTH.with(|depth| depth.set(depth.get().saturating_sub(1)));
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ProbeAddresses {
  pub(super) present: usize,
  pub(super) present1: Option<usize>
}

#[derive(Clone, Copy)]
struct CandidateReservation {
  address: usize,
  trampoline: usize
}

pub(crate) struct Present1HookInstall {
  pub(crate) original: Present1Fn,
  pub(crate) trampoline: Option<usize>
}

fn ensure_present1_registry<FCreate, FEnable>(
  address: usize,
  actual_address: usize,
  create: FCreate,
  enable: FEnable
) -> Result<Present1HookInstall, String>
where
  FCreate: FnOnce() -> Result<(Present1Fn, usize), String>,
  FEnable: FnOnce() -> Result<(), min_hook_rs::HookError>
{
  if FAILED_PRESENT1_SLOTS
    .lock()
    .map_err(|_| "Present1 failed registry poisoned".to_string())?
    .contains(&address)
  {
    return Err(format!(
      "Present1 implementation {address:#x} is permanently failed-resident"
    ));
  }
  if actual_address != address {
    return Err(format!(
      "Present1 vtable address mismatch: expected {address:#x}, observed {actual_address:#x}"
    ));
  }

  let existing = ORIGINAL_PRESENT1S
    .lock()
    .map_err(|_| "Present1 original registry poisoned".to_string())?
    .get(&address)
    .copied();
  let (original, trampoline) = if let Some(original) = existing {
    (original, None)
  } else {
    let (original, trampoline) = create()?;
    ORIGINAL_PRESENT1S
      .lock()
      .map_err(|_| "Present1 original registry poisoned".to_string())?
      .insert(address, original);
    (original, Some(trampoline))
  };

  let enabled = ENABLED_PRESENT1_SLOTS
    .lock()
    .map_err(|_| "Present1 enabled registry poisoned".to_string())?
    .contains(&address);
  if !enabled {
    let enable_result = enable();
    match enable_result {
      Ok(()) => {
        ENABLED_PRESENT1_SLOTS
          .lock()
          .map_err(|_| "Present1 enabled registry poisoned".to_string())?
          .insert(address);
      }
      Err(error) => {
        FAILED_PRESENT1_SLOTS
          .lock()
          .map_err(|_| "Present1 failed registry poisoned".to_string())?
          .insert(address);
        return Err(format_native_hook_error("enable", address, 22, error));
      }
    }
  }
  Ok(Present1HookInstall { original, trampoline })
}

/// Ensure the shared Present1 detour has one immutable continuation and one
/// published enable decision.  Callers hold HOOK_INSTALL_LOCK.
pub(crate) unsafe fn ensure_present1_hook(
  vtable: *mut *mut c_void,
  address: usize
) -> Result<Present1HookInstall, String> {
  let actual_address = *vtable.add(22) as usize;
  ensure_present1_registry(
    address,
    actual_address,
    || {
      let trampoline = unsafe { hook_vtable_method(vtable, 22, dxgi_present1_hook as *mut c_void) }?;
      let original: Present1Fn = unsafe { std::mem::transmute(trampoline) };
      Ok((original, trampoline as usize))
    },
    || unsafe { enable_vtable_method_native(vtable, 22) }
  )
}

static LATE_STATE: AtomicU8 = AtomicU8::new(LATE_IDLE);
static CANDIDATE_RESERVATIONS: Lazy<Mutex<Vec<CandidateReservation>>> = Lazy::new(|| Mutex::new(Vec::new()));
static CANDIDATE_MODULES: Lazy<Mutex<Vec<usize>>> = Lazy::new(|| Mutex::new(Vec::new()));
static ADOPTIONS: Lazy<Mutex<HashMap<(usize, usize), AdoptionState>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static PROBE_EVIDENCE_LOGGED: AtomicBool = AtomicBool::new(false);
static LATE_ADOPTION_EVIDENCE_LOGGED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
struct FailedAdoption {
  key: usize,
  vtable: usize,
  hwnd: usize,
  device_identity: usize,
  // This is an intentionally leaked AddRef held by the failed identity.  It
  // prevents allocator address reuse, making key/vtable a valid generation
  // proof for all subsequent Present callbacks.
  retained_identity: usize
}

#[derive(Clone, Copy)]
enum AdoptionState {
  InProgress,
  Failed(FailedAdoption)
}

enum AdoptionReservation {
  New((usize, usize)),
  AlreadyFailed,
  InProgress
}

#[cfg(test)]
static RESERVE_BEFORE_CLAIM: Lazy<Mutex<Option<(Arc<Barrier>, Arc<Barrier>)>>> = Lazy::new(|| Mutex::new(None));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AdoptionOutcome {
  Adopted,
  Rejected,
  ForwardOnly,
  FailedResident
}

pub(crate) fn eligible() -> bool {
  LATE_STATE.load(Ordering::Acquire) == LATE_ELIGIBLE
}

pub(crate) fn publish_eligible() {
  if LATE_STATE.load(Ordering::Acquire) == LATE_READY {
    LATE_STATE.store(LATE_ELIGIBLE, Ordering::Release);
    info!("DX11 late capture is eligible; waiting for an unsuppressed application Present");
  }
}

fn create_probe_window() -> Result<HWND, String> {
  let instance = unsafe { GetModuleHandleW(None) }.map_err(|error| format!("GetModuleHandleW failed: {error}"))?;
  unsafe {
    CreateWindowExW(
      Default::default(),
      w!("STATIC"),
      w!("Andromeda late DX11 probe"),
      WS_OVERLAPPED,
      0,
      0,
      1,
      1,
      None,
      None,
      Some(HINSTANCE(instance.0)),
      None
    )
  }
  .map_err(|error| format!("CreateWindowExW probe window failed: {error}"))
}

struct ProbeWindow {
  hwnd: HWND,
  _scope: ProbeScope
}

impl ProbeWindow {
  fn create() -> Result<Self, String> {
    let scope = ProbeScope::enter();
    let hwnd = match create_probe_window() {
      Ok(hwnd) => hwnd,
      Err(error) => {
        drop(scope);
        return Err(error);
      }
    };
    Ok(Self { hwnd, _scope: scope })
  }
}

impl Drop for ProbeWindow {
  fn drop(&mut self) {
    // The scope remains active for this owner-thread teardown.  COM locals in
    // run_probe are dropped before this guard's destructor runs.
    unsafe {
      DestroyWindow(self.hwnd).ok();
    }
  }
}

unsafe fn inspect_probe(swapchain: &IDXGISwapChain) -> Result<ProbeAddresses, String> {
  let raw = swapchain.as_raw();
  if raw.is_null() {
    return Err("probe returned a null swapchain".to_string());
  }
  let vtable = *(raw as *mut *mut *mut c_void);
  let present = *vtable.add(8) as usize;
  if present == 0 {
    return Err("probe returned a null Present implementation".to_string());
  }
  let present1 = swapchain
    .cast::<IDXGISwapChain1>()
    .ok()
    .map(|swapchain1| {
      let vtable = *(swapchain1.as_raw() as *mut *mut *mut c_void);
      let address = *vtable.add(22) as usize;
      (address != 0).then_some(address)
    })
    .flatten();
  Ok(ProbeAddresses { present, present1 })
}

/// Validate candidate code and retain each actual implementation owner before
/// any native candidate hook operation.  This intentionally runs while the
/// probe COM identity is still alive and does not take the hook-install lock.
fn preflight_candidate_owners(addresses: ProbeAddresses) -> Result<(), String> {
  if addresses.present1 == Some(addresses.present) {
    return Err("Present and Present1 candidate addresses collide across signatures".to_string());
  }
  let mut candidates = vec![addresses.present];
  if let Some(present1) = addresses.present1 {
    candidates.push(present1);
  }
  for address in candidates {
    let mut memory = MEMORY_BASIC_INFORMATION::default();
    let queried = unsafe {
      VirtualQuery(
        Some(address as *const c_void),
        &mut memory,
        std::mem::size_of::<MEMORY_BASIC_INFORMATION>()
      )
    };
    let executable = memory.Protect.0 &
      (PAGE_EXECUTE.0 | PAGE_EXECUTE_READ.0 | PAGE_EXECUTE_READWRITE.0 | PAGE_EXECUTE_WRITECOPY.0) !=
      0;
    if queried != std::mem::size_of::<MEMORY_BASIC_INFORMATION>() || memory.State != MEM_COMMIT || !executable {
      return Err(format!(
        "candidate implementation {address:#x} is not committed executable memory"
      ));
    }
    let mut owner = windows::Win32::Foundation::HMODULE::default();
    unsafe {
      GetModuleHandleExW(
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
        windows::core::PCWSTR(address as *const u16),
        &mut owner
      )
    }
    .map_err(|error| format!("could not retain candidate implementation owner: {error}"))?;
    // HMODULE is an owned process reference from GetModuleHandleExW.  Keep it
    // permanently; a callback/trampoline may still execute at any time.
    CANDIDATE_MODULES
      .lock()
      .map_err(|_| "candidate module registry poisoned".to_string())?
      .push(owner.0 as usize);
  }
  Ok(())
}

fn log_probe_evidence(swapchain: &IDXGISwapChain, hwnd: HWND, addresses: ProbeAddresses) {
  if !PROBE_EVIDENCE_LOGGED.swap(true, Ordering::AcqRel) {
    info!(
      "DX11 late probe excluded from target registry: identity={:#x} hwnd={:#x} candidate_present={:#x} candidate_present1={:?}",
      swapchain.as_raw() as usize,
      hwnd.0 as usize,
      addresses.present,
      addresses.present1
    );
  }
}

/// Execute one hardware-only probe.  The resolved continuation is the one
/// obtained while arming the application D3D11 export, rather than a fixed
/// System32 import, so proxy/application DLL chains remain intact.
unsafe fn run_probe() -> Result<ProbeAddresses, String> {
  let window = ProbeWindow::create()?;
  let hwnd = window.hwnd;
  let mut raw_swapchain: *mut IDXGISwapChain = std::ptr::null_mut();
  let mut raw_device: *mut ID3D11Device = std::ptr::null_mut();
  let mut raw_context: *mut ID3D11DeviceContext = std::ptr::null_mut();
  let desc = DXGI_SWAP_CHAIN_DESC {
    BufferDesc: DXGI_MODE_DESC {
      Width: 1,
      Height: 1,
      Format: DXGI_FORMAT_R8G8B8A8_UNORM,
      RefreshRate: DXGI_RATIONAL {
        Numerator: 60,
        Denominator: 1
      },
      ..Default::default()
    },
    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
    BufferCount: 1,
    OutputWindow: hwnd,
    Windowed: true.into(),
    SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
    ..Default::default()
  };
  let original = DX11_HOOKS
    .d3d11_create_device_and_sc
    .get()
    .copied()
    .ok_or_else(|| "D3D11CreateDeviceAndSwapChain continuation is unavailable".to_string());
  let result = match original {
    Ok(original) => {
      let hr = original(
        std::ptr::null_mut(),
        D3D_DRIVER_TYPE_HARDWARE,
        Default::default(),
        D3D11_CREATE_DEVICE_FLAG(0),
        std::ptr::null(),
        0,
        D3D11_SDK_VERSION,
        &desc,
        &mut raw_swapchain,
        &mut raw_device,
        std::ptr::null_mut::<D3D_FEATURE_LEVEL>(),
        &mut raw_context
      );
      let swapchain = (!raw_swapchain.is_null()).then(|| IDXGISwapChain::from_raw(raw_swapchain.cast()));
      let device = (!raw_device.is_null()).then(|| ID3D11Device::from_raw(raw_device.cast()));
      let context = (!raw_context.is_null()).then(|| ID3D11DeviceContext::from_raw(raw_context.cast()));
      let observed = if hr.is_ok() && swapchain.is_some() && device.is_some() {
        inspect_probe(swapchain.as_ref().unwrap()).and_then(|addresses| {
          preflight_candidate_owners(addresses)?;
          log_probe_evidence(swapchain.as_ref().unwrap(), hwnd, addresses);
          Ok(addresses)
        })
      } else {
        Err(format!("hardware probe creation failed: {hr:?}"))
      };
      // Every COM result, including partial failure outputs, is released
      // before the owner-thread window is gone.
      drop(context);
      drop(device);
      drop(swapchain);
      observed
    }
    Err(error) => Err(error)
  };
  // Keep the suppression scope over teardown, including the window destroy.
  drop(window);
  result
}

fn arm_candidate_hooks(addresses: ProbeAddresses) -> Result<(), String> {
  let _install = super::continuations::HOOK_INSTALL_LOCK
    .lock()
    .map_err(|_| "hook install lock poisoned".to_string())?;
  let mut reservations = CANDIDATE_RESERVATIONS
    .lock()
    .map_err(|_| "candidate registry poisoned".to_string())?;
  let present_already = ORIGINAL_PRESENTS
    .lock()
    .map_err(|_| "Present registry poisoned".to_string())?
    .contains_key(&addresses.present);
  if !present_already {
    let trampoline =
      unsafe { min_hook_rs::create_hook(addresses.present as *mut c_void, dxgi_present_hook as *mut c_void) }
        .map_err(|error| format_native_hook_error("create", addresses.present, 8, error))?;
    let original: PresentFn = unsafe { std::mem::transmute(trampoline) };
    ORIGINAL_PRESENTS
      .lock()
      .map_err(|_| "Present registry poisoned".to_string())?
      .insert(addresses.present, original);
    reservations.push(CandidateReservation {
      address: addresses.present,
      trampoline: trampoline as usize
    });
    unsafe { min_hook_rs::enable_hook(addresses.present as *mut c_void) }
      .map_err(|error| format_native_hook_error("enable", addresses.present, 8, error))?;
    super::continuations::HOOKED_PRESENT_SLOTS
      .lock()
      .map_err(|_| "Present hook registry poisoned".to_string())?
      .insert(addresses.present);
  }
  if let Some(address) = addresses.present1 {
    // The address was read from this exact IDXGISwapChain1 vtable while the
    // probe identity was alive. `arm_candidate_hooks` receives no interface,
    // so use the address-backed native hook path and let the shared registry
    // enforce identity.
    let install = ensure_present1_registry(
      address,
      address,
      || {
        let trampoline = unsafe { min_hook_rs::create_hook(address as *mut c_void, dxgi_present1_hook as *mut c_void) }
          .map_err(|error| format_native_hook_error("create", address, 22, error))?;
        let original: Present1Fn = unsafe { std::mem::transmute(trampoline) };
        Ok((original, trampoline as usize))
      },
      || unsafe { min_hook_rs::enable_hook(address as *mut c_void) }
    )?;
    if let Some(trampoline) = install.trampoline {
      reservations.push(CandidateReservation { address, trampoline });
    }
    info!(
      "DX11 late probe Present1 decision: address={address:#x} original={:#x} created={} enabled_registry=true",
      install.original as usize,
      install.trampoline.is_some()
    );
  }
  Ok(())
}

/// Probe and arm only once after the export hooks are resident.  A probe
/// failure is a normal late-unavailable result; a partially armed candidate
/// failure is permanently failed-resident and must fail startup.
pub(crate) unsafe fn probe_and_arm() -> Result<bool, String> {
  if LATE_STATE
    .compare_exchange(LATE_IDLE, LATE_PROBING, Ordering::AcqRel, Ordering::Acquire)
    .is_err()
  {
    return Ok(matches!(LATE_STATE.load(Ordering::Acquire), LATE_READY | LATE_ELIGIBLE));
  }
  let addresses = match run_probe() {
    Ok(addresses) => addresses,
    Err(error) => {
      warn!("late DX11 probe unavailable; early export capture remains usable: {error}");
      LATE_STATE.store(LATE_UNAVAILABLE, Ordering::Release);
      return Ok(false);
    }
  };
  if let Err(error) = arm_candidate_hooks(addresses) {
    LATE_STATE.store(LATE_FAILED_RESIDENT, Ordering::Release);
    return Err(error);
  }
  LATE_STATE.store(LATE_READY, Ordering::Release);
  Ok(true)
}

#[cfg(test)]
fn pause_before_claim_for_test() {
  let pause = RESERVE_BEFORE_CLAIM.lock().ok().and_then(|mut pause| pause.take());
  if let Some((entered, resume)) = pause {
    entered.wait();
    resume.wait();
  }
}

fn reserve_adoption(key: usize, vtable: usize) -> AdoptionReservation {
  #[cfg(test)]
  pause_before_claim_for_test();

  let Ok(mut adoptions) = ADOPTIONS.lock() else {
    // A poisoned state map is fail-closed: callers may forward, but nobody
    // may make a fresh native claim whose terminal state cannot be recorded.
    return AdoptionReservation::InProgress;
  };
  match adoptions.entry((key, vtable)) {
    std::collections::hash_map::Entry::Vacant(entry) => {
      entry.insert(AdoptionState::InProgress);
      AdoptionReservation::New((key, vtable))
    }
    std::collections::hash_map::Entry::Occupied(entry) => match entry.get() {
      AdoptionState::InProgress => AdoptionReservation::InProgress,
      AdoptionState::Failed(_) => AdoptionReservation::AlreadyFailed
    }
  }
}

fn release_adoption(reservation: AdoptionReservation) {
  if let AdoptionReservation::New(identity) = reservation {
    if let Ok(mut adoptions) = ADOPTIONS.lock() {
      if matches!(adoptions.get(&identity), Some(AdoptionState::InProgress)) {
        adoptions.remove(&identity);
      }
    }
  }
}

fn record_failed_adoption(
  reservation: AdoptionReservation,
  retained_identity: usize,
  hwnd: usize,
  device_identity: usize
) {
  let (key, vtable) = match reservation {
    AdoptionReservation::New(identity) => identity,
    AdoptionReservation::AlreadyFailed | AdoptionReservation::InProgress => return
  };
  if let Ok(mut adoptions) = ADOPTIONS.lock() {
    if let Some(state) = adoptions.get_mut(&(key, vtable)) {
      if matches!(state, AdoptionState::InProgress) {
        *state = AdoptionState::Failed(FailedAdoption {
          key,
          vtable,
          hwnd,
          device_identity,
          retained_identity
        });
      }
    }
  }
}

unsafe fn latch_failed_adoption(
  reservation: AdoptionReservation,
  swapchain: IDXGISwapChain,
  hwnd: usize,
  device_identity: usize
) {
  let retained_identity = swapchain.as_raw() as usize;
  // Transfer the AddRef held by this wrapper to the resident failure record.
  // It is intentionally never released, proving that this address cannot be
  // reused by a different COM identity after a failed native commit.
  std::mem::forget(swapchain);
  record_failed_adoption(reservation, retained_identity, hwnd, device_identity);
}

/// Adopt one real application swapchain after its first outer Present. Safe
/// validation rejection is distinct from a native commit failure: failed
/// native identities are retained and permanently forward-only.
pub(super) unsafe fn adopt_unknown_swapchain(this: *mut IDXGISwapChain) -> AdoptionOutcome {
  if this.is_null() {
    return AdoptionOutcome::Rejected;
  }
  let key = this as usize;
  if super::targets::find_dx11(key).is_some() {
    return AdoptionOutcome::Adopted;
  }
  let vtable = *(this as *mut *mut *mut c_void) as usize;
  let reservation = reserve_adoption(key, vtable);
  if matches!(reservation, AdoptionReservation::AlreadyFailed) {
    return AdoptionOutcome::FailedResident;
  }
  if matches!(reservation, AdoptionReservation::InProgress) {
    return AdoptionOutcome::ForwardOnly;
  }

  let raw = this.cast::<c_void>();
  let Some(swapchain) = IDXGISwapChain::from_raw_borrowed(&raw).map(|swapchain| swapchain.clone()) else {
    release_adoption(reservation);
    return AdoptionOutcome::Rejected;
  };
  let Ok(desc) = swapchain.GetDesc() else {
    release_adoption(reservation);
    return AdoptionOutcome::Rejected;
  };
  if desc.OutputWindow.0.is_null() || !IsWindow(Some(desc.OutputWindow)).as_bool() {
    release_adoption(reservation);
    return AdoptionOutcome::Rejected;
  }
  let Ok(device) = swapchain.GetDevice::<ID3D11Device>() else {
    release_adoption(reservation);
    return AdoptionOutcome::Rejected;
  };
  let device_identity = super::targets::dx11_device_identity(&device);
  match super::swapchain_hooks::install_dxgi_present_hook(
    swapchain.clone(),
    device,
    super::targets::next_swapchain_creation_ticket()
  ) {
    Ok(_) => {
      if !LATE_ADOPTION_EVIDENCE_LOGGED.swap(true, Ordering::AcqRel) {
        info!(
          "DX11 late-adopted swapchain: identity={:#x} hwnd={:#x} vtable={:#x} device={:#x}",
          swapchain.as_raw() as usize,
          desc.OutputWindow.0 as usize,
          vtable,
          device_identity
        );
      }
      release_adoption(reservation);
      AdoptionOutcome::Adopted
    }
    Err(_) => {
      latch_failed_adoption(reservation, swapchain, desc.OutputWindow.0 as usize, device_identity);
      AdoptionOutcome::FailedResident
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{
    ADOPTIONS, AdoptionOutcome, AdoptionReservation, AdoptionState, ENABLED_PRESENT1_SLOTS, FAILED_PRESENT1_SLOTS,
    FailedAdoption, ORIGINAL_PRESENT1S, ProbeScope, RESERVE_BEFORE_CLAIM, ensure_present1_registry,
    record_failed_adoption, release_adoption, reserve_adoption
  };
  use crate::exports::Present1Fn;
  use std::sync::{
    Arc, Barrier,
    atomic::{AtomicUsize, Ordering}
  };
  use windows::Win32::Graphics::Dxgi::{DXGI_PRESENT_PARAMETERS, IDXGISwapChain1};
  use windows_core::HRESULT;

  unsafe extern "system" fn test_present1(
    _this: *mut IDXGISwapChain1,
    _sync_interval: u32,
    _flags: u32,
    _parameters: *const DXGI_PRESENT_PARAMETERS
  ) -> HRESULT {
    HRESULT(0)
  }

  #[test]
  fn present1_probe_arm_and_dx12_reuse_publish_once() {
    let _install = super::super::continuations::HOOK_INSTALL_LOCK.lock().unwrap();
    let address = 0xE101usize;
    ORIGINAL_PRESENT1S.lock().unwrap().remove(&address);
    ENABLED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    FAILED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    let creates = Arc::new(AtomicUsize::new(0));
    let enables = Arc::new(AtomicUsize::new(0));
    let original: Present1Fn = test_present1;
    let first = ensure_present1_registry(
      address,
      address,
      {
        let creates = Arc::clone(&creates);
        move || {
          creates.fetch_add(1, Ordering::Relaxed);
          Ok((original, 0xE102))
        }
      },
      {
        let enables = Arc::clone(&enables);
        move || {
          enables.fetch_add(1, Ordering::Relaxed);
          Ok(())
        }
      }
    )
    .expect("probe Present1 arm");
    let second = ensure_present1_registry(
      address,
      address,
      || -> Result<(Present1Fn, usize), String> { panic!("DX12 reuse created a second Present1 hook") },
      || -> Result<(), min_hook_rs::HookError> { panic!("DX12 reuse enabled Present1 twice") }
    )
    .expect("DX12 Present1 reuse");
    assert_eq!(creates.load(Ordering::Relaxed), 1);
    assert_eq!(enables.load(Ordering::Relaxed), 1);
    assert_eq!(first.original as usize, original as usize);
    assert_eq!(second.original as usize, original as usize);
    assert!(ENABLED_PRESENT1_SLOTS.lock().unwrap().contains(&address));
    ORIGINAL_PRESENT1S.lock().unwrap().remove(&address);
    ENABLED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    FAILED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
  }

  #[test]
  fn present1_enabled_error_is_failed_resident_without_retry() {
    let _install = super::super::continuations::HOOK_INSTALL_LOCK.lock().unwrap();
    let address = 0xE201usize;
    let original: Present1Fn = test_present1;
    ORIGINAL_PRESENT1S.lock().unwrap().insert(address, original);
    ENABLED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    FAILED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    let result = ensure_present1_registry(
      address,
      address,
      || -> Result<(Present1Fn, usize), String> { panic!("owned Present1 original was recreated") },
      || Err(min_hook_rs::HookError::Enabled)
    );
    let error = result.err().expect("ambiguous enabled state must fail resident");
    assert!(error.contains("Enabled"));
    assert!(error.contains("code=5"));
    assert!(!ENABLED_PRESENT1_SLOTS.lock().unwrap().contains(&address));
    assert!(FAILED_PRESENT1_SLOTS.lock().unwrap().contains(&address));
    let retry = ensure_present1_registry(
      address,
      address,
      || -> Result<(Present1Fn, usize), String> { panic!("failed-resident Present1 hook was retried") },
      || -> Result<(), min_hook_rs::HookError> { panic!("failed-resident Present1 enable was retried") }
    );
    assert!(retry.err().is_some_and(|error| error.contains("failed-resident")));
    assert_eq!(
      ORIGINAL_PRESENT1S.lock().unwrap().get(&address).copied().unwrap() as usize,
      original as usize
    );
    ORIGINAL_PRESENT1S.lock().unwrap().remove(&address);
    ENABLED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
    FAILED_PRESENT1_SLOTS.lock().unwrap().remove(&address);
  }

  #[test]
  fn probe_scope_nested_and_unwind_cleanup() {
    assert!(!ProbeScope::active());
    let outer = ProbeScope::enter();
    assert!(ProbeScope::active());
    {
      let inner = ProbeScope::enter();
      assert!(ProbeScope::active());
      drop(inner);
      assert!(ProbeScope::active());
    }
    let unwind = std::panic::catch_unwind(|| {
      let _scope = ProbeScope::enter();
      panic!("probe test unwind");
    });
    assert!(unwind.is_err());
    assert!(ProbeScope::active());
    drop(outer);
    assert!(!ProbeScope::active());
  }

  #[test]
  fn failed_adoption_record_is_forward_only_without_retry() {
    let key = 0xF001;
    let vtable = 0xF002;
    ADOPTIONS.lock().unwrap().clear();
    let reservation = reserve_adoption(key, vtable);
    assert!(matches!(reservation, AdoptionReservation::New(_)));
    // This is a direct terminal-state transition test. Native enable-fault
    // injection is intentionally not implemented by this focused suite.
    record_failed_adoption(reservation, key, 0xF003, 0xF004);
    assert!(matches!(
      reserve_adoption(key, vtable),
      AdoptionReservation::AlreadyFailed
    ));
    release_adoption(AdoptionReservation::New((key, vtable)));
    assert!(matches!(
      reserve_adoption(key, vtable),
      AdoptionReservation::AlreadyFailed
    ));
    assert!(
      ADOPTIONS
        .lock()
        .unwrap()
        .get(&(key, vtable))
        .is_some_and(|state| matches!(state, AdoptionState::Failed(FailedAdoption { retained_identity, .. }) if *retained_identity == key))
    );
    ADOPTIONS.lock().unwrap().clear();
  }

  #[test]
  fn concurrent_reservation_cannot_claim_after_failed_transition() {
    let key = 0xF101;
    let vtable = 0xF102;
    ADOPTIONS.lock().unwrap().clear();

    let entered = Arc::new(Barrier::new(2));
    let resume = Arc::new(Barrier::new(2));
    *RESERVE_BEFORE_CLAIM.lock().unwrap() = Some((Arc::clone(&entered), Arc::clone(&resume)));
    let a = std::thread::spawn(move || reserve_adoption(key, vtable));
    entered.wait();

    let b = reserve_adoption(key, vtable);
    assert!(matches!(b, AdoptionReservation::New(_)));
    record_failed_adoption(b, key, 0xF103, 0xF104);

    let commit_invocations = AtomicUsize::new(0);
    resume.wait();
    let a = a.join().expect("reservation thread");
    let a_outcome = match a {
      AdoptionReservation::AlreadyFailed | AdoptionReservation::InProgress => AdoptionOutcome::ForwardOnly,
      AdoptionReservation::New(_) => {
        commit_invocations.fetch_add(1, Ordering::Relaxed);
        AdoptionOutcome::Adopted
      }
    };
    assert_eq!(a_outcome, AdoptionOutcome::ForwardOnly);
    assert_eq!(commit_invocations.load(Ordering::Relaxed), 0);
    assert!(matches!(
      ADOPTIONS.lock().unwrap().get(&(key, vtable)),
      Some(AdoptionState::Failed(_))
    ));
    ADOPTIONS.lock().unwrap().clear();
  }
}
