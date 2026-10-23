use andromeda_common::exports::{D3D11CreateDeviceAndSwapChainFn, D3D11CreateDeviceFn};
use log::{error, info};
use once_cell::sync::Lazy;
use std::{
  cell::Cell,
  collections::{HashMap, HashSet},
  ffi::c_void,
  ptr::{NonNull, swap},
  sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicPtr, Ordering}
  }
};
use windows::{
  Win32::{
    Foundation::{HINSTANCE, HMODULE, HWND},
    Graphics::{
      Direct3D::{
        D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_REFERENCE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL, D3D_FEATURE_LEVEL_11_0
      },
      Direct3D11::{D3D11_CREATE_DEVICE_FLAG, ID3D11Device, ID3D11DeviceContext},
      Dxgi::{
        DXGI_ADAPTER_DESC, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FULLSCREEN_DESC, IDXGIAdapter,
        IDXGIDevice, IDXGIDevice1, IDXGIFactory, IDXGIFactory1, IDXGIFactory2, IDXGIOutput, IDXGISwapChain,
        IDXGISwapChain1
      }
    }
  },
  core::{GUID, HRESULT}
};
use windows_core::{IUnknown, Interface};

use crate::{
  exports::{
    CreateSwapChainFn, CreateSwapChainForHwndFn, DXGICreateFactory2Fn, DXGICreateFactoryFn, PresentFn, ResizeBuffersFn
  },
  hooks::{enable_vtable_method, hook_vtable_method},
  internal::{
    INTERFACES,
    interfaces::{render_on_present_thread, retire_thread_host},
    swapchain_util::{
      DX11Swapchain, ResizeBegin, ResizeGate, TargetMetadata, dx11_device_identity, find_dx11,
      mark_release_in_progress, next_swapchain_creation_ticket, register_swapchain, retire_swapchain,
      unmark_release_in_progress
    }
  },
  util::{get_module_symbol_address, hresult_to_string, log}
};

pub struct DX11Hooks {
  pub d3d11_create_device: OnceLock<D3D11CreateDeviceFn>,
  pub d3d11_create_device_and_sc: OnceLock<D3D11CreateDeviceAndSwapChainFn>,
  pub dxgi_create_factory: OnceLock<DXGICreateFactoryFn>,
  pub dxgi_create_factory1: OnceLock<DXGICreateFactoryFn>,
  pub dxgi_create_factory2: OnceLock<DXGICreateFactory2Fn>
}

impl DX11Hooks {
  pub const fn new() -> Self {
    Self {
      d3d11_create_device: OnceLock::new(),
      d3d11_create_device_and_sc: OnceLock::new(),
      dxgi_create_factory: OnceLock::new(),
      dxgi_create_factory1: OnceLock::new(),
      dxgi_create_factory2: OnceLock::new()
    }
  }
}

pub(crate) static DX11_HOOKS: DX11Hooks = DX11Hooks::new();

static HOOKED_PRESENT_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
static ORIGINAL_PRESENTS: Lazy<Mutex<HashMap<usize, PresentFn>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static ORIGINAL_RESIZES: Lazy<Mutex<HashMap<usize, ResizeBuffersFn>>> = Lazy::new(|| Mutex::new(HashMap::new()));
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
static ORIGINAL_RELEASES: Lazy<Mutex<HashMap<usize, ReleaseFn>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static ENABLED_RELEASES: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
static HOOKED_RELEASE_VTABLES: Lazy<Mutex<HashSet<(usize, usize)>>> = Lazy::new(|| Mutex::new(HashSet::new()));
static ORIGINAL_CREATE_SWAPCHAINS: Lazy<Mutex<HashMap<usize, CreateSwapChainFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
static ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND: Lazy<Mutex<HashMap<usize, CreateSwapChainForHwndFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
static ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS: Lazy<Mutex<HashMap<usize, CreateSwapChainFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
static ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS: Lazy<Mutex<HashMap<usize, CreateSwapChainForHwndFn>>> =
  Lazy::new(|| Mutex::new(HashMap::new()));
static ENABLED_RESIZE_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
static ENABLED_FACTORY_SLOTS: Lazy<Mutex<HashSet<usize>>> = Lazy::new(|| Mutex::new(HashSet::new()));
static HOOK_INSTALL_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

thread_local! {
  static G_IN_DXGI_RUNTIME: Cell<bool> = const { Cell::new(false) };
  static IN_OVERLAY_PRESENT: Cell<bool> = const { Cell::new(false) }
}

struct OverlayPresentGuard;

impl OverlayPresentGuard {
  fn enter() -> Option<Self> {
    IN_OVERLAY_PRESENT.with(|active| if active.replace(true) { None } else { Some(Self) })
  }
}

impl Drop for OverlayPresentGuard {
  fn drop(&mut self) {
    IN_OVERLAY_PRESENT.with(|active| active.set(false));
  }
}

#[inline]
unsafe fn forward_present(original: PresentFn, this: *mut IDXGISwapChain, sync_interval: u32, flags: u32) -> HRESULT {
  original(this, sync_interval, flags)
}

#[inline]
unsafe fn forward_resize(
  original: ResizeBuffersFn,
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32
) -> HRESULT {
  original(this, count, width, height, format, flags)
}

unsafe fn immutable_present_continuation(this: *mut IDXGISwapChain) -> Option<PresentFn> {
  find_dx11(this as usize).map(|target| target.present).or_else(|| {
    let vtable = *(this as *mut *mut *mut c_void);
    let slot = *vtable.add(8) as usize;
    ORIGINAL_PRESENTS.lock().ok().and_then(|map| map.get(&slot).copied())
  })
}

unsafe fn immutable_resize_continuation(this: *mut IDXGISwapChain) -> Option<ResizeBuffersFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(13) as usize;
  ORIGINAL_RESIZES.lock().ok().and_then(|map| map.get(&slot).copied())
}

const E_FAIL_HRESULT: HRESULT = HRESULT(0x8000_4005u32 as i32);

unsafe fn immutable_create_swapchain_continuation(this: *mut IDXGIFactory) -> Option<CreateSwapChainFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(10) as usize;
  ORIGINAL_CREATE_SWAPCHAINS
    .lock()
    .ok()
    .and_then(|map| map.get(&(vtable as usize)).copied())
    .or_else(|| {
      ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .ok()
        .and_then(|map| map.get(&slot).copied())
    })
}

unsafe fn immutable_create_swapchain_for_hwnd_continuation(
  this: *mut IDXGIFactory2
) -> Option<CreateSwapChainForHwndFn> {
  let vtable = *(this as *mut *mut *mut c_void);
  let slot = *vtable.add(15) as usize;
  ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
    .lock()
    .ok()
    .and_then(|map| map.get(&(vtable as usize)).copied())
    .or_else(|| {
      ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
        .lock()
        .ok()
        .and_then(|map| map.get(&slot).copied())
    })
}

pub(crate) unsafe extern "system" fn dxgi_release_hook(this: *mut c_void) -> u32 {
  let vtable = *(this as *mut *mut *mut c_void);
  let release_slot = *vtable.add(2) as usize;
  let original = ORIGINAL_RELEASES
    .lock()
    .ok()
    .and_then(|originals| originals.get(&release_slot).copied());
  let Some(original) = original else {
    // There is no valid COM return value to synthesize.  This can only happen
    // if a detour was enabled before its immutable continuation was published.
    // Keep the failure explicit rather than pretending Release succeeded.
    panic!("missing original COM Release continuation");
  };
  let tracked = find_dx11(this as usize)
    .and_then(|target| (target.release_vtable == vtable as usize).then_some((target.key, target.generation)));
  if let Some((key, _generation)) = tracked {
    mark_release_in_progress(key, vtable as usize);
  }
  let references = original(this);
  if let Some((key, generation)) = tracked &&
    references == 0
  {
    // The original Release has reached zero; do not inspect or AddRef the
    // freed COM identity after this point.
    retire_swapchain(key, vtable as usize, generation);
  }
  if let Some((key, _generation)) = tracked {
    unmark_release_in_progress(key, vtable as usize);
  }
  references
}

pub(crate) unsafe extern "system" fn d3d11_create_device_hook(
  p_adapter: *mut IDXGIAdapter,
  driver_type: D3D_DRIVER_TYPE,
  software: HMODULE,
  flags: D3D11_CREATE_DEVICE_FLAG,
  p_feature_levels: *const D3D_FEATURE_LEVEL,
  feature_levels: u32,
  sdk_version: u32,
  pp_device: *mut *mut ID3D11Device,
  p_feature_level: *mut D3D_FEATURE_LEVEL,
  pp_immediate_context: *mut *mut ID3D11DeviceContext
) -> HRESULT {
  info!("[HOOK] Hooked D3D11CreateDevice called");

  // if G_IN_DXGI_RUNTIME.get() {
  // Forward to original
  let orig = DX11_HOOKS
    .d3d11_create_device
    .get()
    .expect("orig D3D11CreateDevice missing");
  return orig(
    p_adapter,
    driver_type,
    software,
    flags,
    p_feature_levels,
    feature_levels,
    sdk_version,
    pp_device,
    p_feature_level,
    pp_immediate_context
  );
  // }

  // hooked_d3d11_create_device_and_swapchain(
  //   p_adapter,
  //   driver_type,
  //   software,
  //   flags,
  //   p_feature_levels,
  //   feature_levels,
  //   sdk_version,
  //   std::ptr::null(),
  //   OnceLock::new(),
  //   pp_device,
  //   p_feature_level,
  //   pp_immediate_context
  // )
}

pub(crate) unsafe extern "system" fn d3d11_create_device_and_swapchain_hook(
  p_adapter: *mut IDXGIAdapter,
  driver_type: D3D_DRIVER_TYPE,
  software: HMODULE,
  flags: D3D11_CREATE_DEVICE_FLAG,
  p_feature_levels: *const D3D_FEATURE_LEVEL,
  feature_levels: u32,
  sdk_version: u32,
  p_swap_chain_desc: *const DXGI_SWAP_CHAIN_DESC,
  pp_swap_chain: *mut *mut IDXGISwapChain,
  pp_device: *mut *mut ID3D11Device,
  p_feature_level: *mut D3D_FEATURE_LEVEL,
  pp_immediate_context: *mut *mut ID3D11DeviceContext
) -> HRESULT {
  let orig = DX11_HOOKS
    .d3d11_create_device_and_sc
    .get()
    .expect("orig D3D11CreateDeviceAndSwapChain missing");
  let hr = orig(
    p_adapter,
    driver_type,
    software,
    flags,
    p_feature_levels,
    feature_levels,
    sdk_version,
    p_swap_chain_desc,
    pp_swap_chain,
    pp_device,
    p_feature_level,
    pp_immediate_context
  );
  if hr.is_ok() && !pp_swap_chain.is_null() && !(*pp_swap_chain).is_null() {
    let _ = on_swapchain_created(*pp_swap_chain, next_swapchain_creation_ticket());
  }
  hr
}
// ----------------- Hook Present -----------------
pub(crate) unsafe extern "system" fn dxgi_present_hook(
  this: *mut IDXGISwapChain,
  sync_interval: u32,
  flags: u32
) -> HRESULT {
  let Some(_present_guard) = OverlayPresentGuard::enter() else {
    // A nested registered Present forwards the immutable continuation only;
    // the outer guard remains active until its own original call returns.
    let original =
      immutable_present_continuation(this).unwrap_or_else(|| panic!("missing original Present continuation"));
    return forward_present(original, this, sync_interval, flags);
  };
  retire_thread_host();
  let metadata = find_dx11(this as usize);
  let target = metadata.and_then(|meta| DX11Swapchain::from_present(this, meta).map(Arc::new));
  if let Some(target) = target.as_ref() {
    // This catches Rust panics from host/plugin code before they can unwind
    // through the extern hook. Native exceptions are outside Rust's unwind
    // model and are intentionally not claimed to be caught here.
    let overlay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      if let Some(interfaces) = INTERFACES.get() {
        let (accepted, owner_change) = interfaces
          .lock()
          .ok()
          .map(|mut interfaces| {
            let accepted = interfaces.accept_target(target);
            let owner_change = accepted.then(|| interfaces.take_owner_change()).flatten();
            (accepted, owner_change)
          })
          .unwrap_or((false, None));
        if let Some((previous_thread, replacement_thread)) = owner_change {
          // This only updates the manager's lifecycle lane; it performs no
          // plugin callbacks while the Interfaces mutex is held.
          crate::plugins::notify_render_owner_change(previous_thread, replacement_thread);
        }
        if accepted {
          unsafe { render_on_present_thread(target.clone(), flags) };
        }
      }
    }));
    if overlay.is_err() {
      error!("recoverable Rust panic in overlay Present work; forwarding original Present");
    }
  }
  // The registry lock and Interfaces lock are both released before this immutable
  // continuation. It is the only normal exit from this hook.
  let original = target
    .as_ref()
    .map(|target| target.original_present)
    .or_else(|| unsafe { immutable_present_continuation(this) })
    .unwrap_or_else(|| panic!("missing original Present continuation"));
  // Release the frame lease and every frame-local COM reference before
  // entering the original Present. Holding it across Present can deadlock a
  // concurrent ResizeBuffers call inside the graphics runtime.
  drop(target);
  forward_present(original, this, sync_interval, flags)
}

pub(crate) unsafe extern "system" fn dxgi_resize_buffers_hook(
  this: *mut IDXGISwapChain,
  count: u32,
  width: u32,
  height: u32,
  format: u32,
  flags: u32
) -> HRESULT {
  let metadata = find_dx11(this as usize);
  let slot = unsafe { *(*(this as *mut *mut *mut c_void)).add(13) } as usize;
  let original = metadata
    .and_then(|target| target.resize)
    .or_else(|| ORIGINAL_RESIZES.lock().ok().and_then(|map| map.get(&slot).copied()))
    .or_else(|| unsafe { immutable_resize_continuation(this) });
  let Some(original) = original else {
    error!("ResizeBuffers hook invariant violated: immutable original continuation missing");
    panic!("missing original ResizeBuffers continuation")
  };
  let Some(target) = find_dx11(this as usize) else {
    return forward_resize(original, this, count, width, height, format, flags);
  };
  match target.gate.begin_resize() {
    ResizeBegin::Rejected => {
      error!("ResizeBuffers called re-entrantly by the Present owner; forwarding without overlay state mutation");
      forward_resize(original, this, count, width, height, format, flags)
    }
    ResizeBegin::Owned => {
      if let Some(interfaces) = INTERFACES.get() {
        if let Ok(mut interfaces) = interfaces.lock() {
          interfaces.invalidate_for(target.key);
        }
      }
      // UiHost retains only device/context; the frame-local RTV is dropped
      // before Present and the Present lease has drained before this point.
      let hr = forward_resize(original, this, count, width, height, format, flags);
      target.gate.finish_resize(hr.is_ok());
      hr
    }
  }
}

unsafe fn install_dxgi_present_hook(
  swapchain: IDXGISwapChain,
  device: ID3D11Device,
  creation_ticket: u64
) -> Result<PresentFn, &'static str> {
  let _install = HOOK_INSTALL_LOCK.lock().map_err(|_| "hook install lock poisoned")?;
  // Get immediate context
  // Get Present vtable
  let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
  let present_addr = *vtable.add(8);

  let present_slot = present_addr as usize;
  let original_present = if let Some(original) = ORIGINAL_PRESENTS
    .lock()
    .map_err(|_| "Present original registry poisoned")?
    .get(&present_slot)
    .copied()
  {
    original
  } else {
    let original: PresentFn = std::mem::transmute(
      min_hook_rs::create_hook(present_addr as *mut _, dxgi_present_hook as *mut _)
        .map_err(|_| "Failed to create Present hook")?
    );
    ORIGINAL_PRESENTS
      .lock()
      .map_err(|_| "Present original registry poisoned")?
      .insert(present_slot, original);
    original
  };

  info!("My swapchain pointer is {:?}", swapchain.as_raw());

  let original_resize: Option<ResizeBuffersFn> = {
    let vtable = *(swapchain.as_raw() as *mut *mut *mut c_void);
    let slot = *vtable.add(13) as usize;
    let mut resize = ORIGINAL_RESIZES
      .lock()
      .map_err(|_| "Resize original registry poisoned")?
      .get(&slot)
      .copied();
    if resize.is_none() {
      let trampoline = hook_vtable_method(vtable, 13, dxgi_resize_buffers_hook as *mut c_void)
        .map_err(|_| "Failed to create ResizeBuffers hook")?;
      let original: ResizeBuffersFn = std::mem::transmute(trampoline);
      // Publish the immutable continuation before enabling the detour.
      ORIGINAL_RESIZES
        .lock()
        .map_err(|_| "Resize original registry poisoned")?
        .insert(slot, original);
      resize = Some(original);
    }
    if !ENABLED_RESIZE_SLOTS
      .lock()
      .map_err(|_| "Resize enabled registry poisoned")?
      .contains(&slot)
    {
      enable_vtable_method(vtable, 13).map_err(|_| "Failed to enable ResizeBuffers hook")?;
      ENABLED_RESIZE_SLOTS
        .lock()
        .map_err(|_| "Resize enabled registry poisoned")?
        .insert(slot);
    }
    resize
  };

  let release_slot = *vtable.add(2) as usize;
  let release_vtable_key = (vtable as usize, release_slot);
  if !HOOKED_RELEASE_VTABLES
    .lock()
    .map_err(|_| "Release vtable registry poisoned")?
    .contains(&release_vtable_key)
  {
    if !ORIGINAL_RELEASES
      .lock()
      .map_err(|_| "Release original registry poisoned")?
      .contains_key(&release_slot)
    {
      let trampoline = hook_vtable_method(vtable, 2, dxgi_release_hook as *mut c_void)
        .map_err(|_| "Failed to create COM Release hook")?;
      ORIGINAL_RELEASES
        .lock()
        .map_err(|_| "Release original registry poisoned")?
        .insert(release_slot, std::mem::transmute(trampoline));
    }
    HOOKED_RELEASE_VTABLES
      .lock()
      .map_err(|_| "Release vtable registry poisoned")?
      .insert(release_vtable_key);
  }
  if !ENABLED_RELEASES
    .lock()
    .map_err(|_| "Release enabled registry poisoned")?
    .contains(&release_slot)
  {
    // Publish ORIGINAL_RELEASES and the vtable identity before enabling the
    // detour.  MinHook enables a function address globally, so a shared COM
    // implementation is enabled once even when several vtables use it.
    enable_vtable_method(vtable, 2).map_err(|_| "Failed to enable COM Release hook")?;
    ENABLED_RELEASES
      .lock()
      .map_err(|_| "Release enabled registry poisoned")?
      .insert(release_slot);
  }

  let hwnd = swapchain
    .GetDesc()
    .map_err(|_| "Failed to read swapchain description")?
    .OutputWindow;
  // Push to renderer-independent registry. The original functions are immutable
  // prerequisites for a usable target; never invent a continuation.
  register_swapchain(TargetMetadata {
    key: swapchain.as_raw() as usize,
    hwnd: hwnd.0 as usize,
    generation: 0,
    device_identity: dx11_device_identity(&device),
    release_vtable: vtable as usize,
    creation_ticket,
    present: original_present,
    resize: original_resize,
    gate: Arc::new(ResizeGate::new())
  });

  if !HOOKED_PRESENT_SLOTS.lock().unwrap().contains(&present_slot) {
    min_hook_rs::enable_hook(present_addr as *mut _).map_err(|_| "Failed to enable Present hook")?;
    HOOKED_PRESENT_SLOTS.lock().unwrap().insert(present_slot);
  }

  // HOOKED_SWAPCHAINS.lock().unwrap().push(DX11Swapchain {
  //   swapchain,
  //   device,
  //   context,
  //   original_present: Some(original_present)
  // });

  Ok(original_present)
}

unsafe fn on_swapchain_created(swapchain: *mut IDXGISwapChain, creation_ticket: u64) -> Result<(), String> {
  if !swapchain.is_null() {
    let sc = IDXGISwapChain::from_raw_borrowed(&(swapchain as *mut c_void))
      .ok_or("invalid swapchain")?
      .clone();
    // Query the returned swap chain.  In particular, the factory's IUnknown
    // device argument may be D3D12 and must never be cast to ID3D11Device.
    let device = sc.GetDevice::<ID3D11Device>().map_err(|_| "swapchain is not DX11")?;
    info!("[HOOK] Swapchain created: {:?}", swapchain);
    install_dxgi_present_hook(sc, device, creation_ticket)?;
    return Ok(());
  }
  Err("swapchain or device was null".into())
}

// IDXGIFactory::CreateSwapChain
pub(crate) unsafe extern "system" fn create_swapchain_hook(
  this: *mut IDXGIFactory,
  device: *mut IUnknown,
  desc: *const DXGI_SWAP_CHAIN_DESC,
  swapchain: *mut *mut IDXGISwapChain
) -> HRESULT {
  info!("[HOOK] hooked create_swapchain called");

  // call original CreateSwapChain
  let Some(orig) = immutable_create_swapchain_continuation(this) else {
    error!("CreateSwapChain hook invariant violated: immutable original continuation missing");
    return E_FAIL_HRESULT;
  };
  let hr = unsafe { orig(this, device, desc, swapchain) };

  if hr.is_ok() && !swapchain.is_null() && !(*swapchain).is_null() {
    info!("swapchain is created");
    let sc = unsafe { *swapchain };
    let _ = on_swapchain_created(sc, next_swapchain_creation_ticket());
  }
  hr
}

pub(crate) unsafe extern "system" fn create_swapchain_for_hwnd_hook(
  this: *mut IDXGIFactory2,
  _device: *mut IUnknown,
  hwnd: HWND,
  desc: *const DXGI_SWAP_CHAIN_DESC1,
  fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
  restrict_to_output: *mut IDXGIOutput,
  swapchain: *mut *mut IDXGISwapChain1
) -> HRESULT {
  unsafe {
    let Some(orig) = immutable_create_swapchain_for_hwnd_continuation(this) else {
      error!("CreateSwapChainForHwnd hook invariant violated: immutable original continuation missing");
      return E_FAIL_HRESULT;
    };
    let hr = orig(
      this,
      _device,
      hwnd,
      desc,
      fullscreen_desc,
      restrict_to_output,
      swapchain
    );
    if hr.is_ok() && !swapchain.is_null() && !(*swapchain).is_null() {
      // Use the returned swap chain's QI rather than assuming the factory
      // input IUnknown is an ID3D11Device; D3D12 callers are valid here.
      let _ = on_swapchain_created(*swapchain as *mut IDXGISwapChain, next_swapchain_creation_ticket());
    }
    hr
  }
}

/// Called once when you intercept CreateDXGIFactory[1/2]
unsafe fn install_dxgi_factory_hooks(factory_ptr: *mut IDXGIFactory) -> Result<(), String> {
  let _install = HOOK_INSTALL_LOCK.lock().map_err(|_| "hook install lock poisoned")?;

  let factory_ptr = factory_ptr as *mut c_void;
  let factory = IDXGIFactory::from_raw_borrowed(&factory_ptr).ok_or("Failed to borrow DXGIFactory")?;
  let vtable = *(factory_ptr as *mut *mut *mut c_void);
  info!("Factory vtable: {:?}", *vtable);

  // Always hook IDXGIFactory::CreateSwapChain (index 10).  The original is
  // keyed by this vtable, published before the disabled hook is enabled.
  let factory_key = vtable as usize;
  let factory_create_address = *vtable.add(10) as usize;
  if !ORIGINAL_CREATE_SWAPCHAINS
    .lock()
    .map_err(|_| "factory original registry poisoned")?
    .contains_key(&factory_key)
  {
    let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
      .lock()
      .map_err(|_| "factory original address registry poisoned")?
      .get(&factory_create_address)
      .copied()
    {
      original
    } else {
      let trampoline = hook_vtable_method(vtable, 10, create_swapchain_hook as *mut c_void)?;
      let original: CreateSwapChainFn = std::mem::transmute(trampoline);
      ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .insert(factory_create_address, original);
      original
    };
    ORIGINAL_CREATE_SWAPCHAINS
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .insert(factory_key, original);
    info!("created createswapchain hook");
  }
  if !ENABLED_FACTORY_SLOTS
    .lock()
    .map_err(|_| "factory enabled registry poisoned")?
    .contains(&factory_create_address)
  {
    enable_vtable_method(vtable, 10)?;
    ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .insert(factory_create_address);
    info!("enabled createswapchain hook");
  }

  // Try casting to newer factories and hook more if available
  if let Ok(_factory1) = factory.cast::<IDXGIFactory1>() {
    info!("Factory supports IDXGIFactory1");
    // Nothing new to hook here, but confirms runtime version
  }

  if let Ok(factory2) = factory.cast::<IDXGIFactory2>() {
    let vtable = *(factory2.as_raw() as *mut *mut *mut c_void);
    info!("Factory supports IDXGIFactory2");

    // IDXGIFactory2 has its own inherited CreateSwapChain slot.  It may use a
    // different implementation address from IDXGIFactory, so keep an
    // immutable continuation per returned interface vtable as well.
    let factory2_key = vtable as usize;
    let factory2_create_address = *vtable.add(10) as usize;
    if !ORIGINAL_CREATE_SWAPCHAINS
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .contains_key(&factory2_key)
    {
      let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .get(&factory2_create_address)
        .copied()
      {
        original
      } else {
        let trampoline = hook_vtable_method(vtable, 10, create_swapchain_hook as *mut c_void)?;
        let original: CreateSwapChainFn = std::mem::transmute(trampoline);
        ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
          .lock()
          .map_err(|_| "factory original address registry poisoned")?
          .insert(factory2_create_address, original);
        original
      };
      ORIGINAL_CREATE_SWAPCHAINS
        .lock()
        .map_err(|_| "factory original registry poisoned")?
        .insert(factory2_key, original);
    }
    if !ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .contains(&factory2_create_address)
    {
      enable_vtable_method(vtable, 10)?;
      ENABLED_FACTORY_SLOTS
        .lock()
        .map_err(|_| "factory enabled registry poisoned")?
        .insert(factory2_create_address);
    }

    // IDXGIFactory2::CreateSwapChainForHwnd (index 15)
    let factory2_hwnd_address = *vtable.add(15) as usize;
    if !ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
      .lock()
      .map_err(|_| "factory original registry poisoned")?
      .contains_key(&factory2_key)
    {
      let original = if let Some(original) = ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
        .lock()
        .map_err(|_| "factory original address registry poisoned")?
        .get(&factory2_hwnd_address)
        .copied()
      {
        original
      } else {
        let trampoline = hook_vtable_method(vtable, 15, create_swapchain_for_hwnd_hook as *mut c_void)?;
        let original: CreateSwapChainForHwndFn = std::mem::transmute(trampoline);
        ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND_BY_ADDRESS
          .lock()
          .map_err(|_| "factory original address registry poisoned")?
          .insert(factory2_hwnd_address, original);
        original
      };
      ORIGINAL_CREATE_SWAPCHAINS_FOR_HWND
        .lock()
        .map_err(|_| "factory original registry poisoned")?
        .insert(factory2_key, original);
    }
    if !ENABLED_FACTORY_SLOTS
      .lock()
      .map_err(|_| "factory enabled registry poisoned")?
      .contains(&factory2_hwnd_address)
    {
      enable_vtable_method(vtable, 15)?;
      ENABLED_FACTORY_SLOTS
        .lock()
        .map_err(|_| "factory enabled registry poisoned")?
        .insert(factory2_hwnd_address);
    }

    // // IDXGIFactory2::CreateSwapChainForCoreWindow (index 16)
    // hook_vtable_method(
    //   vtable,
    //   16,
    //   create_swapchain_for_corewindow_detour as *mut c_void
    // )?;

    // // IDXGIFactory2::CreateSwapChainForComposition (index 24)
    // hook_method(
    //   vtable,
    //   24,
    //   create_swapchain_for_composition_detour as *mut c_void
    // )?;
  }

  Ok(())
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory_hook(
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory called");

  let orig = DX11_HOOKS
    .dxgi_create_factory
    .get()
    .expect("orig CreateFactory not found");
  let hr = unsafe { orig(riid, pp_factory) };

  if hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory1_hook(
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory1 called");

  let orig = DX11_HOOKS
    .dxgi_create_factory1
    .get()
    .expect("orig CreateFactory1 not found");
  let hr = unsafe { orig(riid, pp_factory) };

  if hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}

#[unsafe(no_mangle)]
pub(crate) unsafe extern "system" fn dxgi_create_factory2_hook(
  flags: u32,
  riid: *const GUID,
  pp_factory: *mut *mut c_void
) -> HRESULT {
  info!("[HOOK] hooked DXGICreateFactory2 called");

  let orig = DX11_HOOKS
    .dxgi_create_factory2
    .get()
    .expect("orig CreateFactory2 not found");
  let hr = unsafe { orig(flags, riid, pp_factory) };

  if hr.is_ok() && !pp_factory.is_null() {
    let factory = *pp_factory as *mut IDXGIFactory;
    info!("[HOOK] Factory created - waiting for swapchain");
    match unsafe { install_dxgi_factory_hooks(factory) } {
      Ok(_) => info!("[HOOK] Installed DXGIFactory hooks successfully!"),
      Err(e) => error!("Error installing DXGIFactory hooks: {}", e)
    }
  }

  hr
}

#[cfg(test)]
mod tests {
  use super::{OverlayPresentGuard, forward_present, forward_resize, immutable_create_swapchain_continuation};
  use crate::internal::swapchain_util::{
    ResizeBegin, ResizeGate, TargetMetadata, dx11_device_identity, find_dx11, next_swapchain_creation_ticket,
    register_swapchain
  };
  use std::ffi::c_void;
  use std::sync::Arc;
  use std::sync::atomic::{AtomicU32, Ordering};
  use windows::{
    Win32::{
      Foundation::{HINSTANCE, HWND},
      Graphics::{
        Direct3D::{D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL},
        Direct3D11::{D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION, D3D11CreateDeviceAndSwapChain},
        Dxgi::{
          Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC},
          DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIFactory,
          IDXGISwapChain
        }
      },
      System::LibraryLoader::GetModuleHandleW,
      UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE, WS_OVERLAPPEDWINDOW}
    },
    core::HRESULT
  };
  use windows_core::{IUnknown, Interface, w};

  static PRESENT_SYNC: AtomicU32 = AtomicU32::new(0);
  static PRESENT_FLAGS: AtomicU32 = AtomicU32::new(0);
  static RESIZE_WIDTH: AtomicU32 = AtomicU32::new(0);

  unsafe extern "system" fn test_present(_this: *mut IDXGISwapChain, sync: u32, flags: u32) -> HRESULT {
    PRESENT_SYNC.store(sync, Ordering::Relaxed);
    PRESENT_FLAGS.store(flags, Ordering::Relaxed);
    HRESULT(0x1234)
  }

  unsafe extern "system" fn test_resize(
    _this: *mut IDXGISwapChain,
    _count: u32,
    width: u32,
    _height: u32,
    _format: u32,
    _flags: u32
  ) -> HRESULT {
    RESIZE_WIDTH.store(width, Ordering::Relaxed);
    HRESULT(0x2345)
  }

  #[test]
  fn present_reentry_guard_unregisters_each_nested_scope() {
    let outer = OverlayPresentGuard::enter().expect("outer Present scope");
    assert!(OverlayPresentGuard::enter().is_none());
    drop(outer);

    let next = OverlayPresentGuard::enter().expect("next Present scope");
    assert!(OverlayPresentGuard::enter().is_none());
    drop(next);
    assert!(OverlayPresentGuard::enter().is_some());
  }

  #[test]
  fn production_forward_helpers_preserve_original_arguments_and_hresult() {
    let present = unsafe { forward_present(test_present, std::ptr::null_mut(), 2, 7) };
    let resize = unsafe { forward_resize(test_resize, std::ptr::null_mut(), 3, 1920, 1080, 28, 0) };
    assert_eq!(present, HRESULT(0x1234));
    assert_eq!(resize, HRESULT(0x2345));
    assert_eq!(PRESENT_SYNC.load(Ordering::Relaxed), 2);
    assert_eq!(PRESENT_FLAGS.load(Ordering::Relaxed), 7);
    assert_eq!(RESIZE_WIDTH.load(Ordering::Relaxed), 1920);
  }

  unsafe extern "system" fn shared_factory_create(
    _this: *mut IDXGIFactory,
    _device: *mut IUnknown,
    _desc: *const DXGI_SWAP_CHAIN_DESC,
    _swapchain: *mut *mut IDXGISwapChain
  ) -> HRESULT {
    HRESULT(0)
  }

  #[test]
  fn factory_continuation_falls_back_to_shared_address_registry() {
    #[repr(C)]
    struct FakeFactory {
      vtable: *mut *mut c_void
    }

    let mut entries = [std::ptr::null_mut(); 16];
    entries[10] = shared_factory_create as *mut c_void;
    let mut fake = FakeFactory {
      vtable: entries.as_mut_ptr()
    };
    let factory = &mut fake as *mut FakeFactory as *mut IDXGIFactory;
    super::ORIGINAL_CREATE_SWAPCHAINS_BY_ADDRESS
      .lock()
      .expect("factory address registry")
      .insert(entries[10] as usize, shared_factory_create);

    let resolved = unsafe { immutable_create_swapchain_continuation(factory) }.expect("shared continuation");
    assert_eq!(resolved as usize, shared_factory_create as usize);
  }

  #[test]
  fn present_lease_is_released_before_original_forward() {
    let gate = Arc::new(ResizeGate::new());
    let lease = gate.acquire_present().expect("overlay Present lease");
    // This is the production hook's ordering: drop the target/lease before
    // entering the original Present so a nested resize can take the gate.
    drop(lease);
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    let result = unsafe { forward_present(test_present, std::ptr::null_mut(), 1, 0) };
    gate.finish_resize(result.is_ok());
    assert_eq!(result, HRESULT(0x1234));
  }

  #[test]
  fn warp_swapchain_resize_destroy_recreate_retires_metadata() {
    let instance = unsafe { GetModuleHandleW(None).expect("process module") };
    let hwnd = unsafe {
      CreateWindowExW(
        Default::default(),
        w!("STATIC"),
        w!("Andromeda lifecycle"),
        WS_OVERLAPPEDWINDOW,
        0,
        0,
        128,
        128,
        Some(HWND_MESSAGE),
        None,
        Some(HINSTANCE(instance.0)),
        None
      )
    }
    .expect("lifecycle test window");
    let desc = DXGI_SWAP_CHAIN_DESC {
      BufferDesc: DXGI_MODE_DESC {
        Width: 128,
        Height: 128,
        RefreshRate: DXGI_RATIONAL {
          Numerator: 60,
          Denominator: 1
        },
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        ..Default::default()
      },
      SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
      BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
      BufferCount: 2,
      OutputWindow: hwnd,
      Windowed: true.into(),
      SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
      ..Default::default()
    };

    let create_chain = || {
      let mut swapchain = None;
      let mut device = None;
      let mut context = None;
      let hr = unsafe {
        D3D11CreateDeviceAndSwapChain(
          None::<&windows::Win32::Graphics::Dxgi::IDXGIAdapter>,
          D3D_DRIVER_TYPE_WARP,
          Default::default(),
          D3D11_CREATE_DEVICE_FLAG(0),
          None::<&[D3D_FEATURE_LEVEL]>,
          D3D11_SDK_VERSION,
          Some(&desc as *const _),
          Some(&mut swapchain),
          Some(&mut device),
          None,
          Some(&mut context)
        )
      };
      assert!(hr.is_ok(), "WARP swapchain creation failed: {hr:?}");
      let swapchain = swapchain.expect("swapchain output");
      let device = device.expect("device output");
      let context = context.expect("context output");
      let key = swapchain.as_raw() as usize;
      let vtable = unsafe { *(swapchain.as_raw() as *mut *mut *mut c_void) };
      let original_present = unsafe { std::mem::transmute(*vtable.add(8)) };
      let original_resize = unsafe { std::mem::transmute(*vtable.add(13)) };
      let release_slot = unsafe { *vtable.add(2) as usize };
      let original_release: super::ReleaseFn = unsafe { std::mem::transmute(release_slot) };
      super::ORIGINAL_RELEASES
        .lock()
        .expect("release registry")
        .insert(release_slot, original_release);
      register_swapchain(TargetMetadata {
        key,
        hwnd: hwnd.0 as usize,
        generation: 0,
        device_identity: dx11_device_identity(&device),
        release_vtable: vtable as usize,
        creation_ticket: next_swapchain_creation_ticket(),
        present: original_present,
        resize: Some(original_resize),
        gate: Arc::new(ResizeGate::new())
      });
      let generation = find_dx11(key).expect("created swapchain metadata").generation;
      (swapchain, device, context, key, generation)
    };

    let (swapchain, device, context, first_key, first_generation) = create_chain();
    let resize = unsafe {
      super::dxgi_resize_buffers_hook(
        swapchain.as_raw() as *mut IDXGISwapChain,
        2,
        96,
        96,
        DXGI_FORMAT_R8G8B8A8_UNORM.0 as u32,
        0
      )
    };
    assert!(resize.is_ok(), "ResizeBuffers failed: {resize:?}");
    let raw = swapchain.as_raw() as *mut c_void;
    let release_count = unsafe { super::dxgi_release_hook(raw) };
    std::mem::forget(swapchain);
    assert_eq!(release_count, 0, "final Release destroys first swapchain");
    drop(context);
    drop(device);
    assert!(
      find_dx11(first_key).is_none(),
      "Release hook retired destroyed swapchain"
    );

    let (swapchain, device, context, second_key, second_generation) = create_chain();
    assert_ne!(
      first_generation, second_generation,
      "recreated swapchain generation must differ"
    );
    assert_eq!(
      find_dx11(second_key).map(|target| target.generation),
      Some(second_generation)
    );
    assert!(
      unsafe {
        super::dxgi_resize_buffers_hook(
          swapchain.as_raw() as *mut IDXGISwapChain,
          2,
          112,
          112,
          DXGI_FORMAT_R8G8B8A8_UNORM.0 as u32,
          0
        )
      }
      .is_ok()
    );
    let raw = swapchain.as_raw() as *mut c_void;
    let release_count = unsafe { super::dxgi_release_hook(raw) };
    std::mem::forget(swapchain);
    assert_eq!(release_count, 0, "final Release destroys recreated swapchain");
    drop(context);
    drop(device);
    unsafe {
      DestroyWindow(hwnd);
    }
    assert!(
      find_dx11(second_key).is_none(),
      "second Release retired recreated swapchain"
    );
  }
}
