//! DX11 export discovery and one-shot hook installation.
//!
//! This module deliberately keeps the arming decision separate from the
//! callback/vtable code.  The only state shared with a caller is a small
//! atomic state machine; no coordinator lock is held while a Windows loader
//! call or a MinHook operation is in progress.

use super::factory_hooks::{
  DX11_HOOKS, d3d11_create_device_and_swapchain_hook, d3d11_create_device_hook, dxgi_create_factory_hook,
  dxgi_create_factory1_hook, dxgi_create_factory2_hook
};
use andromeda_common::exports::{D3D11CreateDeviceAndSwapChainFn, D3D11CreateDeviceFn};
use log::{error, info};
use once_cell::sync::Lazy;
use std::{
  collections::HashSet,
  ffi::{CString, c_void},
  sync::Mutex,
  sync::atomic::{AtomicU8, AtomicUsize, Ordering}
};
use windows::{
  Win32::{
    Foundation::HMODULE,
    System::{
      LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GetModuleHandleExW, GetProcAddress, LoadLibraryW},
      Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE,
        PAGE_EXECUTE_WRITECOPY, VirtualQuery
      }
    }
  },
  core::{PCSTR, PCWSTR}
};

use crate::exports::{DXGICreateFactory2Fn, DXGICreateFactoryFn};

const IDLE: u8 = 0;
const INSTALLING: u8 = 1;
const ARMED: u8 = 2;
const FAILED_RESIDENT: u8 = 3;

struct ArmingCoordinator {
  state: AtomicU8,
  armed_hook_count: AtomicUsize
}

impl ArmingCoordinator {
  const fn new() -> Self {
    Self {
      state: AtomicU8::new(IDLE),
      armed_hook_count: AtomicUsize::new(0)
    }
  }

  fn state(&self) -> Dx11ArmingState {
    match self.state.load(Ordering::Acquire) {
      INSTALLING => Dx11ArmingState::Installing,
      ARMED => Dx11ArmingState::Armed,
      FAILED_RESIDENT => Dx11ArmingState::FailedResident,
      _ => Dx11ArmingState::Idle
    }
  }

  fn count(&self) -> usize {
    self.armed_hook_count.load(Ordering::Acquire)
  }

  fn begin(&self) -> Result<(), &'static str> {
    match self
      .state
      .compare_exchange(IDLE, INSTALLING, Ordering::AcqRel, Ordering::Acquire)
    {
      Ok(_) => Ok(()),
      Err(ARMED) => Err("DX11 capture is already armed"),
      Err(INSTALLING) => Err("DX11 capture arming is already in progress"),
      Err(FAILED_RESIDENT) => Err("DX11 capture arming is permanently failed-resident"),
      Err(_) => Err("invalid DX11 capture arming state")
    }
  }

  fn armed(&self, count: usize) {
    self.armed_hook_count.store(count, Ordering::Release);
    self.state.store(ARMED, Ordering::Release);
  }

  fn failed(&self) {
    self.state.store(FAILED_RESIDENT, Ordering::Release);
  }

  fn prepare<F>(&self, preparation: F) -> Result<PreparationClaim, String>
  where
    F: FnOnce() -> Result<(), String> + std::panic::UnwindSafe
  {
    if let Err(reason) = self.begin() {
      return if matches!(self.state(), Dx11ArmingState::Armed) {
        Ok(PreparationClaim::AlreadyArmed)
      } else {
        Err(reason.to_string())
      };
    }
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(preparation)) {
      Ok(Ok(())) => Ok(PreparationClaim::Owner),
      Ok(Err(error)) => {
        self.failed();
        Err(error)
      }
      Err(_) => {
        self.failed();
        Err("DX11 preparation panicked; failed-resident".to_string())
      }
    }
  }

  fn install<B: HookBackend>(&self, plan: CapturePlan, backend: &mut B) -> Result<usize, String> {
    if let Err(reason) = self.begin() {
      return if matches!(self.state(), Dx11ArmingState::Armed) {
        Ok(self.count())
      } else {
        Err(reason.to_string())
      };
    }
    self.install_reserved(plan, backend)
  }

  fn install_reserved<B: HookBackend>(&self, plan: CapturePlan, backend: &mut B) -> Result<usize, String> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| install_capture_plan(plan, backend)));
    match result {
      Ok(Ok(count)) if count != 0 => {
        self.armed(count);
        Ok(count)
      }
      Ok(Ok(_)) => {
        self.failed();
        Err("DX11 arming produced no enabled hooks".to_string())
      }
      Ok(Err(error)) => {
        self.failed();
        Err(error)
      }
      Err(_) => {
        self.failed();
        Err("DX11 capture arming panicked; failed-resident".to_string())
      }
    }
  }
}

static DX11_COORDINATOR: ArmingCoordinator = ArmingCoordinator::new();

/// The module and trampoline references are intentionally never released.
/// A forwarded export can point outside the module named by GetProcAddress,
/// so both the loaded modules and the owner found from the resolved address
/// are retained for the lifetime of the process.
static RETAINED_MODULES: Lazy<Mutex<Vec<usize>>> = Lazy::new(|| Mutex::new(Vec::new()));
static RETAINED_HOOKS: Lazy<Mutex<Vec<HookReservation>>> = Lazy::new(|| Mutex::new(Vec::new()));

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub(crate) enum Dx11ArmingState {
  Idle = IDLE,
  Installing = INSTALLING,
  Armed = ARMED,
  FailedResident = FAILED_RESIDENT
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PreparationClaim {
  Owner,
  AlreadyArmed
}

#[derive(Clone, Copy)]
struct ResolvedExport {
  address: usize,
  owner: usize
}

#[derive(Clone, Copy)]
struct HookReservation {
  target: usize,
  trampoline: usize
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HookKind {
  D3D11CreateDevice,
  D3D11CreateDeviceAndSwapChain,
  CreateDXGIFactory,
  CreateDXGIFactory1,
  CreateDXGIFactory2
}

struct PlannedHook {
  kind: HookKind,
  export: &'static str,
  resolved: ResolvedExport,
  detour: *mut c_void
}

// A plan is constructed and completely validated before the first hook is
// enabled.  The raw detour pointers are function addresses in this module;
// this type never crosses a thread boundary.
struct CapturePlan {
  hooks: Vec<PlannedHook>
}

pub(crate) fn dx11_arming_state() -> Dx11ArmingState {
  DX11_COORDINATOR.state()
}

pub(crate) fn dx11_armed_hook_count() -> usize {
  DX11_COORDINATOR.count()
}

fn boxed_error(message: impl Into<String>) -> Box<dyn std::error::Error> {
  Box::new(std::io::Error::other(message.into()))
}

fn retain_module(handle: HMODULE) {
  let mut handles = RETAINED_MODULES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  handles.push(handle.0 as usize);
}

fn retain_hooks(hooks: &[HookReservation]) {
  let mut retained = RETAINED_HOOKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  retained.extend_from_slice(hooks);
}

unsafe fn load_application_module(name: &str) -> Result<HMODULE, String> {
  let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
  // LoadLibraryW uses the normal application DLL search order.  In
  // particular, this intentionally does not force System32 and therefore
  // preserves an application-local DXGI/D3D11 implementation.
  let module = LoadLibraryW(PCWSTR(wide.as_ptr())).map_err(|error| format!("LoadLibraryW({name}) failed: {error}"))?;
  retain_module(module);
  info!("DX11 retained application module {name}");
  Ok(module)
}

unsafe fn resolve_export(
  module: HMODULE,
  export: &'static str,
  required: bool
) -> Result<Option<ResolvedExport>, String> {
  let name = CString::new(export).map_err(|_| format!("invalid export name {export}"))?;
  let Some(function) = GetProcAddress(module, PCSTR(name.as_ptr() as *const u8)) else {
    if required {
      return Err(format!("required export {export} is missing"));
    }
    return Ok(None);
  };
  let address = function as usize;
  if address == 0 {
    return Err(format!("export {export} resolved to a null address"));
  }
  let mut memory = MEMORY_BASIC_INFORMATION::default();
  let queried = VirtualQuery(
    Some(address as *const c_void),
    &mut memory,
    std::mem::size_of::<MEMORY_BASIC_INFORMATION>()
  );
  let executable = memory.Protect.0 &
    (PAGE_EXECUTE.0 | PAGE_EXECUTE_READ.0 | PAGE_EXECUTE_READWRITE.0 | PAGE_EXECUTE_WRITECOPY.0) !=
    0;
  if queried != std::mem::size_of::<MEMORY_BASIC_INFORMATION>() || memory.State != MEM_COMMIT || !executable {
    return Err(format!(
      "export {export} did not resolve to committed executable memory"
    ));
  }

  // GetProcAddress may resolve an ordinary forwarded export to code owned by
  // another module.  FROM_ADDRESS takes an owned reference (we deliberately
  // do not use UNCHANGED_REFCOUNT), which remains in RETAINED_MODULES.
  let mut owner = HMODULE::default();
  GetModuleHandleExW(
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    PCWSTR(address as *const u16),
    &mut owner
  )
  .map_err(|error| format!("could not retain owner for {export}: {error}"))?;
  retain_module(owner);
  info!("DX11 retained resolved owner for {export}");
  Ok(Some(ResolvedExport {
    address,
    owner: owner.0 as usize
  }))
}

fn validate_no_aliases(hooks: &[PlannedHook]) -> Result<(), String> {
  let mut addresses = HashSet::new();
  for hook in hooks {
    let _retained_owner = hook.resolved.owner;
    if !addresses.insert(hook.resolved.address) {
      return Err(format!("incompatible export address alias at {}", hook.export));
    }
  }
  Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExportModule {
  Dxgi,
  D3d11
}

fn build_capture_plan_with<R>(mut resolve: R) -> Result<CapturePlan, String>
where
  R: FnMut(ExportModule, &'static str, bool) -> Result<Option<ResolvedExport>, String>
{
  let mut hooks = Vec::with_capacity(5);
  let mut add = |kind, export, resolved: ResolvedExport, detour| {
    hooks.push(PlannedHook {
      kind,
      export,
      resolved,
      detour
    });
  };

  add(
    HookKind::CreateDXGIFactory,
    "CreateDXGIFactory",
    resolve(ExportModule::Dxgi, "CreateDXGIFactory", true)?.ok_or("required export disappeared")?,
    dxgi_create_factory_hook as *mut c_void
  );
  add(
    HookKind::CreateDXGIFactory1,
    "CreateDXGIFactory1",
    resolve(ExportModule::Dxgi, "CreateDXGIFactory1", true)?.ok_or("required export disappeared")?,
    dxgi_create_factory1_hook as *mut c_void
  );
  if let Some(factory2) = resolve(ExportModule::Dxgi, "CreateDXGIFactory2", false)? {
    add(
      HookKind::CreateDXGIFactory2,
      "CreateDXGIFactory2",
      factory2,
      dxgi_create_factory2_hook as *mut c_void
    );
  }
  add(
    HookKind::D3D11CreateDevice,
    "D3D11CreateDevice",
    resolve(ExportModule::D3d11, "D3D11CreateDevice", true)?.ok_or("required export disappeared")?,
    d3d11_create_device_hook as *mut c_void
  );
  add(
    HookKind::D3D11CreateDeviceAndSwapChain,
    "D3D11CreateDeviceAndSwapChain",
    resolve(ExportModule::D3d11, "D3D11CreateDeviceAndSwapChain", true)?.ok_or("required export disappeared")?,
    d3d11_create_device_and_swapchain_hook as *mut c_void
  );

  validate_no_aliases(&hooks)?;
  Ok(CapturePlan { hooks })
}

unsafe fn publish_original(kind: HookKind, trampoline: *mut c_void) -> Result<(), String> {
  let result: Result<(), ()> = match kind {
    HookKind::D3D11CreateDevice => DX11_HOOKS
      .d3d11_create_device
      .set(std::mem::transmute::<*mut c_void, D3D11CreateDeviceFn>(trampoline))
      .map_err(|_| ()),
    HookKind::D3D11CreateDeviceAndSwapChain => DX11_HOOKS
      .d3d11_create_device_and_sc
      .set(std::mem::transmute::<*mut c_void, D3D11CreateDeviceAndSwapChainFn>(
        trampoline
      ))
      .map_err(|_| ()),
    HookKind::CreateDXGIFactory => DX11_HOOKS
      .dxgi_create_factory
      .set(std::mem::transmute::<*mut c_void, DXGICreateFactoryFn>(trampoline))
      .map_err(|_| ()),
    HookKind::CreateDXGIFactory1 => DX11_HOOKS
      .dxgi_create_factory1
      .set(std::mem::transmute::<*mut c_void, DXGICreateFactoryFn>(trampoline))
      .map_err(|_| ()),
    HookKind::CreateDXGIFactory2 => DX11_HOOKS
      .dxgi_create_factory2
      .set(std::mem::transmute::<*mut c_void, DXGICreateFactory2Fn>(trampoline))
      .map_err(|_| ())
  };
  result.map_err(|_| format!("original continuation for {kind:?} was already published"))
}

trait HookBackend {
  fn create(&mut self, hook: &PlannedHook) -> Result<HookReservation, String>;
  fn publish(&mut self, hook: &PlannedHook, reservation: HookReservation) -> Result<(), String>;
  fn retain_owner(&mut self, owner: usize);
  fn retain_hook(&mut self, reservation: HookReservation);
  fn enable(&mut self, hook: &PlannedHook, reservation: HookReservation) -> Result<(), String>;
}

struct MinHookBackend;

impl HookBackend for MinHookBackend {
  fn create(&mut self, hook: &PlannedHook) -> Result<HookReservation, String> {
    let target = hook.resolved.address as *mut c_void;
    let trampoline = unsafe { min_hook_rs::create_hook(target, hook.detour) }
      .map_err(|_| format!("failed to create disabled hook for {}", hook.export))?;
    Ok(HookReservation {
      target: hook.resolved.address,
      trampoline: trampoline as usize
    })
  }

  fn publish(&mut self, hook: &PlannedHook, reservation: HookReservation) -> Result<(), String> {
    unsafe { publish_original(hook.kind, reservation.trampoline as *mut c_void) }
  }

  fn retain_owner(&mut self, owner: usize) {
    let mut owners = RETAINED_MODULES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    owners.push(owner);
  }

  fn retain_hook(&mut self, reservation: HookReservation) {
    retain_hooks(&[reservation]);
  }

  fn enable(&mut self, hook: &PlannedHook, _reservation: HookReservation) -> Result<(), String> {
    unsafe { min_hook_rs::enable_hook(hook.resolved.address as *mut c_void) }
      .map_err(|_| format!("failed to enable required hook for {}", hook.export))
  }
}

fn install_capture_plan<B: HookBackend>(plan: CapturePlan, backend: &mut B) -> Result<usize, String> {
  // Retain every resolved owner before any backend operation can fail.  This
  // also covers forwarded exports and makes partial failures permanently
  // resident rather than dependent on a later retry.
  for hook in &plan.hooks {
    backend.retain_owner(hook.resolved.owner);
  }
  let mut reservations = Vec::with_capacity(plan.hooks.len());

  // MinHook creates disabled hooks.  Every original is published immediately
  // after creation and before any corresponding enable operation.
  for hook in &plan.hooks {
    let reservation = backend.create(hook)?;
    reservations.push(reservation);
    backend.retain_hook(reservation);
    backend.publish(hook, reservation)?;
  }

  let mut enabled = 0;
  for (hook, reservation) in plan.hooks.iter().zip(reservations.iter().copied()) {
    backend.enable(hook, reservation)?;
    enabled += 1;
  }
  Ok(enabled)
}

pub(crate) unsafe fn try_install_dx11_hooks_with_preparation<F>(
  preparation: F
) -> Result<(), Box<dyn std::error::Error>>
where
  F: FnOnce() -> Result<(), String> + std::panic::UnwindSafe
{
  let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    let work = || {
      if DX11_COORDINATOR.prepare(preparation).map_err(boxed_error)? == PreparationClaim::AlreadyArmed {
        return Ok(None);
      }
      let dxgi = load_application_module("dxgi.dll").map_err(boxed_error)?;
      let d3d11 = load_application_module("d3d11.dll").map_err(boxed_error)?;
      let plan = build_capture_plan_with(|module, export, required| unsafe {
        resolve_export(
          match module {
            ExportModule::Dxgi => dxgi,
            ExportModule::D3d11 => d3d11
          },
          export,
          required
        )
      })
      .map_err(boxed_error)?;
      let mut backend = MinHookBackend;
      DX11_COORDINATOR
        .install_reserved(plan, &mut backend)
        .map(Some)
        .map_err(boxed_error)
    };
    work()
  }));

  match result {
    Ok(Ok(None)) => Ok(()),
    Ok(Ok(Some(enabled))) => {
      info!("DX11 capture armed: {enabled} export hooks enabled (interception only; frame readiness is not claimed)");
      Ok(())
    }
    Ok(Err(error)) => {
      // No disable/remove/uninitialize path exists here.  Any successful
      // create operation, module reference, and MinHook reservation remains
      // resident until process exit, even when a later operation fails.
      if !matches!(DX11_COORDINATOR.state(), Dx11ArmingState::Installing) {
        DX11_COORDINATOR.failed();
        error!("DX11 capture arming failed-resident: {error}");
      }
      Err(error)
    }
    Err(_) => {
      DX11_COORDINATOR.failed();
      error!("DX11 capture arming panicked after entering the installation state; retained artifacts are resident");
      Err(boxed_error("DX11 capture arming panicked; failed-resident"))
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{
    sync::{
      Arc,
      atomic::{AtomicUsize, Ordering}
    },
    thread
  };

  fn fixture_plan(addresses: &[(&'static str, usize)]) -> Result<CapturePlan, String> {
    build_capture_plan_with(|_, name, required| {
      let value = addresses
        .iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, address)| ResolvedExport {
          address: *address,
          owner: *address + 0x1000
        });
      if value.is_none() && required {
        Err(format!("missing required export {name}"))
      } else {
        Ok(value)
      }
    })
  }

  #[derive(Default)]
  struct FixtureBackend {
    creates: usize,
    publishes: Vec<usize>,
    retained_owners: Vec<usize>,
    retained_hooks: Vec<HookReservation>,
    enables: Vec<usize>,
    fail_create_at: Option<usize>,
    fail_enable_at: Option<usize>,
    panic_enable_at: Option<usize>,
    skip_enable: bool,
    detour_observed: bool
  }

  impl HookBackend for FixtureBackend {
    fn create(&mut self, hook: &PlannedHook) -> Result<HookReservation, String> {
      self.creates += 1;
      if self.fail_create_at == Some(self.creates) {
        return Err(format!("fixture create failure at {}", hook.export));
      }
      Ok(HookReservation {
        target: hook.resolved.address,
        trampoline: 0x1000 + self.creates
      })
    }

    fn publish(&mut self, hook: &PlannedHook, reservation: HookReservation) -> Result<(), String> {
      assert!(
        !self.enables.contains(&reservation.target),
        "publish occurred after enable"
      );
      self.publishes.push(reservation.target);
      assert_eq!(hook.resolved.address, reservation.target);
      Ok(())
    }

    fn retain_owner(&mut self, owner: usize) {
      self.retained_owners.push(owner);
    }

    fn retain_hook(&mut self, reservation: HookReservation) {
      self.retained_hooks.push(reservation);
    }

    fn enable(&mut self, _hook: &PlannedHook, reservation: HookReservation) -> Result<(), String> {
      let next = self.enables.len() + 1;
      if self.panic_enable_at == Some(next) {
        panic!("fixture enable panic");
      }
      if self.skip_enable {
        return Err("fixture mutant skipped native enable".to_string());
      }
      self.detour_observed = true;
      self.enables.push(reservation.target);
      if self.fail_enable_at == Some(next) {
        return Err("fixture enable failure".to_string());
      }
      Ok(())
    }
  }

  fn required_addresses() -> Vec<(&'static str, usize)> {
    vec![
      ("CreateDXGIFactory", 1),
      ("CreateDXGIFactory1", 2),
      ("D3D11CreateDevice", 3),
      ("D3D11CreateDeviceAndSwapChain", 4),
    ]
  }

  #[test]
  fn production_plan_builder_handles_required_optional_and_aliases() {
    let required = required_addresses();
    let plan = fixture_plan(&required).expect("required plan");
    assert_eq!(plan.hooks.len(), 4);
    let mut with_optional = required.clone();
    with_optional.push(("CreateDXGIFactory2", 5));
    let optional_plan = fixture_plan(&with_optional).expect("optional plan");
    assert_eq!(optional_plan.hooks.len(), 5);
    let optional_coordinator = ArmingCoordinator::new();
    let mut optional_backend = FixtureBackend::default();
    assert_eq!(
      optional_coordinator.install(optional_plan, &mut optional_backend),
      Ok(5)
    );
    let mut missing = required.clone();
    missing.pop();
    let missing_result = fixture_plan(&missing);
    assert!(missing_result.is_err());
    let mut missing_backend = FixtureBackend::default();
    if let Ok(plan) = missing_result {
      let _ = ArmingCoordinator::new().install(plan, &mut missing_backend);
    }
    assert_eq!(
      missing_backend.creates, 0,
      "missing required export fails before backend creation"
    );
    let mut alias = required;
    alias[1].1 = alias[0].1;
    let alias_result = fixture_plan(&alias);
    assert!(alias_result.is_err());
    let mut alias_backend = FixtureBackend::default();
    if let Ok(plan) = alias_result {
      let _ = ArmingCoordinator::new().install(plan, &mut alias_backend);
    }
    assert_eq!(
      alias_backend.creates, 0,
      "alias rejection occurs before backend creation"
    );
  }

  #[test]
  fn preparation_is_owned_before_native_prep_and_duplicate_paths_do_zero_prep() {
    let calls = Arc::new(AtomicUsize::new(0));
    let coordinator = ArmingCoordinator::new();
    let first_calls = calls.clone();
    assert_eq!(
      coordinator.prepare(move || {
        first_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }),
      Ok(PreparationClaim::Owner)
    );
    let mut armed_backend = FixtureBackend::default();
    coordinator
      .install_reserved(fixture_plan(&required_addresses()).unwrap(), &mut armed_backend)
      .expect("complete armed transition");
    let second_calls = calls.clone();
    assert_eq!(
      coordinator.prepare(move || {
        second_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }),
      Ok(PreparationClaim::AlreadyArmed)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let installing = ArmingCoordinator::new();
    installing.begin().expect("installing state");
    let installing_calls = Arc::new(AtomicUsize::new(0));
    let installing_result = installing.prepare({
      let installing_calls = installing_calls.clone();
      move || {
        installing_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });
    assert_eq!(
      installing_result,
      Err("DX11 capture arming is already in progress".to_string())
    );
    assert_eq!(installing_calls.load(Ordering::SeqCst), 0);

    let failed = ArmingCoordinator::new();
    assert_eq!(
      failed.prepare(|| Err("preparation rejected".to_string())),
      Err("preparation rejected".to_string())
    );
    let failed_calls = Arc::new(AtomicUsize::new(0));
    let retry_result = failed.prepare({
      let failed_calls = failed_calls.clone();
      move || {
        failed_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
      }
    });
    assert_eq!(
      retry_result,
      Err("DX11 capture arming is permanently failed-resident".to_string())
    );
    assert_eq!(failed_calls.load(Ordering::SeqCst), 0);
  }

  #[test]
  fn preparation_failure_and_panic_are_terminal_before_backend_work() {
    let rejected = ArmingCoordinator::new();
    assert!(rejected.prepare(|| Err("MinHook init failed".to_string())).is_err());
    assert_eq!(rejected.state(), Dx11ArmingState::FailedResident);
    let mut rejected_backend = FixtureBackend::default();
    assert!(
      rejected
        .install(fixture_plan(&required_addresses()).unwrap(), &mut rejected_backend)
        .is_err()
    );
    assert_eq!(rejected_backend.creates, 0);

    let panicked = ArmingCoordinator::new();
    assert!(
      panicked
        .prepare(|| -> Result<(), String> { panic!("prep panic") })
        .is_err()
    );
    assert_eq!(panicked.state(), Dx11ArmingState::FailedResident);
    let mut panicked_backend = FixtureBackend::default();
    assert!(
      panicked
        .install(fixture_plan(&required_addresses()).unwrap(), &mut panicked_backend)
        .is_err()
    );
    assert_eq!(panicked_backend.creates, 0);
  }

  #[test]
  fn production_pipeline_retains_exact_partial_create_and_enable_reservations() {
    let coordinator = ArmingCoordinator::new();
    let mut backend = FixtureBackend {
      fail_enable_at: Some(3),
      ..Default::default()
    };
    let plan = fixture_plan(&required_addresses()).expect("plan");
    assert!(coordinator.install(plan, &mut backend).is_err());
    assert_eq!(coordinator.state(), Dx11ArmingState::FailedResident);
    assert_eq!(backend.creates, 4);
    assert_eq!(backend.retained_hooks.len(), 4);
    assert_eq!(backend.retained_owners.len(), 4);
    assert_eq!(backend.publishes.len(), 4);
    assert_eq!(backend.enables.len(), 3);
    assert_eq!(
      backend
        .retained_hooks
        .iter()
        .map(|hook| hook.target)
        .collect::<Vec<_>>(),
      vec![1, 2, 3, 4]
    );
    assert_eq!(
      backend
        .retained_hooks
        .iter()
        .map(|hook| hook.trampoline)
        .collect::<Vec<_>>(),
      vec![0x1001, 0x1002, 0x1003, 0x1004]
    );
    assert_eq!(backend.retained_owners, vec![0x1001, 0x1002, 0x1003, 0x1004]);
    let creates = backend.creates;
    assert!(
      coordinator
        .install(fixture_plan(&required_addresses()).unwrap(), &mut backend)
        .is_err()
    );
    assert_eq!(
      backend.creates, creates,
      "failed-resident coordinator does not retry backend"
    );
  }

  #[test]
  fn production_pipeline_retains_prior_hooks_when_create_fails() {
    let coordinator = ArmingCoordinator::new();
    let mut backend = FixtureBackend {
      fail_create_at: Some(3),
      ..Default::default()
    };
    assert!(
      coordinator
        .install(fixture_plan(&required_addresses()).unwrap(), &mut backend)
        .is_err()
    );
    assert_eq!(backend.creates, 3);
    assert_eq!(backend.retained_hooks.len(), 2);
    assert_eq!(backend.retained_owners.len(), 4);
    assert_eq!(backend.retained_hooks[0].target, 1);
    assert_eq!(backend.retained_hooks[0].trampoline, 0x1001);
    assert_eq!(backend.retained_hooks[1].target, 2);
    assert_eq!(backend.retained_hooks[1].trampoline, 0x1002);
  }

  #[test]
  fn coordinator_reentrant_call_reports_in_progress_and_query_stays_available() {
    let coordinator = Arc::new(ArmingCoordinator::new());
    coordinator.begin().expect("reserve coordinator");
    let query = coordinator.clone();
    let worker = thread::spawn(move || query.state());
    assert_eq!(worker.join().expect("query worker"), Dx11ArmingState::Installing);
    let mut backend = FixtureBackend::default();
    assert_eq!(
      coordinator.install(fixture_plan(&required_addresses()).unwrap(), &mut backend),
      Err("DX11 capture arming is already in progress".to_string())
    );
    coordinator.failed();
  }

  #[test]
  fn panic_in_partial_pipeline_is_failed_resident_and_does_not_retry() {
    let coordinator = ArmingCoordinator::new();
    let mut backend = FixtureBackend {
      panic_enable_at: Some(2),
      ..Default::default()
    };
    assert!(
      coordinator
        .install(fixture_plan(&required_addresses()).unwrap(), &mut backend)
        .is_err()
    );
    assert_eq!(coordinator.state(), Dx11ArmingState::FailedResident);
    assert_eq!(backend.retained_hooks.len(), 4);
    let creates = backend.creates;
    assert!(
      coordinator
        .install(fixture_plan(&required_addresses()).unwrap(), &mut backend)
        .is_err()
    );
    assert_eq!(backend.creates, creates);
  }

  #[test]
  fn compiled_skip_enable_mutant_cannot_report_positive_arming() {
    let coordinator = ArmingCoordinator::new();
    let mut backend = FixtureBackend {
      skip_enable: true,
      ..Default::default()
    };
    assert!(
      coordinator
        .install(fixture_plan(&required_addresses()).unwrap(), &mut backend)
        .is_err()
    );
    assert_eq!(coordinator.state(), Dx11ArmingState::FailedResident);
    assert_eq!(backend.retained_hooks.len(), 4);
    assert!(backend.enables.is_empty());
    assert!(
      !backend.detour_observed,
      "skip-enable mutant cannot claim positive interception"
    );
  }
}
