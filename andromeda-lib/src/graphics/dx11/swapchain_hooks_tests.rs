use super::{
  OverlayPresentGuard, dxgi_present1_hook, forward_present, forward_resize, immutable_create_swapchain_continuation
};
use crate::graphics::dx11::{
  Backend, ResizeBegin, ResizeGate, TargetMetadata, dx11_device_identity, find_dx11, next_swapchain_creation_ticket,
  register_swapchain
};
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use windows::{
  Win32::{
    Foundation::{HINSTANCE, HWND},
    Graphics::{
      Direct3D::{D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL},
      Direct3D11::{D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION, D3D11CreateDeviceAndSwapChain},
      Dxgi::{
        Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC},
        DXGI_PRESENT_PARAMETERS, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
        IDXGIFactory, IDXGISwapChain, IDXGISwapChain1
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
static PRESENT1_FLAGS: AtomicU32 = AtomicU32::new(0);
static PRESENT1_PARAMETERS: AtomicUsize = AtomicUsize::new(0);
static PRESENT1_NESTED: AtomicBool = AtomicBool::new(false);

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

unsafe extern "system" fn test_present1(
  _this: *mut IDXGISwapChain1,
  _sync: u32,
  flags: u32,
  parameters: *const DXGI_PRESENT_PARAMETERS
) -> HRESULT {
  PRESENT1_FLAGS.store(flags, Ordering::Relaxed);
  PRESENT1_PARAMETERS.store(parameters as usize, Ordering::Relaxed);
  if !PRESENT1_NESTED.swap(true, Ordering::Relaxed) {
    let _ = unsafe { dxgi_present1_hook(_this, 4, flags, parameters) };
  }
  HRESULT(0x3456)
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

#[test]
fn unknown_vtable_present_forwards_immutable_address_continuation() {
  #[repr(C)]
  struct FakeSwapchain {
    vtable: *mut *mut c_void
  }

  let mut entries = [std::ptr::null_mut(); 9];
  entries[8] = test_present as *mut c_void;
  let mut fake = FakeSwapchain {
    vtable: entries.as_mut_ptr()
  };
  let this = &mut fake as *mut FakeSwapchain as *mut IDXGISwapChain;
  super::ORIGINAL_PRESENTS
    .lock()
    .expect("Present registry")
    .insert(entries[8] as usize, test_present);
  let result = unsafe { super::dxgi_present_hook(this, 6, 11) };
  assert_eq!(result, HRESULT(0x1234));
  assert_eq!(PRESENT_SYNC.load(Ordering::Relaxed), 6);
  assert_eq!(PRESENT_FLAGS.load(Ordering::Relaxed), 11);
  super::ORIGINAL_PRESENTS
    .lock()
    .expect("Present registry")
    .remove(&(entries[8] as usize));
}

#[test]
fn present1_nested_forward_preserves_exact_parameter_block() {
  #[repr(C)]
  struct FakeSwapchain {
    vtable: *mut *mut c_void
  }

  let mut entries = [std::ptr::null_mut(); 23];
  entries[8] = test_present as *mut c_void;
  entries[22] = test_present1 as *mut c_void;
  let mut fake = FakeSwapchain {
    vtable: entries.as_mut_ptr()
  };
  let this = &mut fake as *mut FakeSwapchain as *mut IDXGISwapChain1;
  super::ORIGINAL_PRESENT1S
    .lock()
    .expect("Present1 registry")
    .insert(entries[22] as usize, test_present1);
  let parameters = DXGI_PRESENT_PARAMETERS::default();
  PRESENT1_NESTED.store(false, Ordering::Relaxed);
  let result = unsafe { dxgi_present1_hook(this, 4, 9, &parameters) };
  assert_eq!(result, HRESULT(0x3456));
  assert_eq!(PRESENT1_FLAGS.load(Ordering::Relaxed), 9);
  assert_eq!(
    PRESENT1_PARAMETERS.load(Ordering::Relaxed),
    &parameters as *const _ as usize
  );
  super::ORIGINAL_PRESENT1S
    .lock()
    .expect("Present1 registry")
    .remove(&(entries[22] as usize));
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
      backend: Backend::DX11,
      key,
      hwnd: hwnd.0 as usize,
      generation: 0,
      device_identity: dx11_device_identity(&device),
      release_vtable: vtable as usize,
      creation_ticket: next_swapchain_creation_ticket(),
      present: original_present,
      resize: Some(original_resize),
      gate: Arc::new(ResizeGate::new()),
      #[cfg(feature = "dx12")]
      dx12_queue: None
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
