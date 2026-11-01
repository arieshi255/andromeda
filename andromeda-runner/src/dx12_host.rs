//! Controlled, fixture-only D3D12 Present host.
//!
//! This binary is intentionally separate from the Sokol runner.  It creates a
//! small native flip-discard swap chain and only talks to an already loaded
//! payload through the two frozen fixture exports.  In particular, it never
//! calls the payload entrypoint or bridge initialization itself.

#[path = "../../andromeda-lib/tests/dx12-fixture/protocol.rs"]
mod protocol;

use std::{
  ffi::{OsString, c_void},
  mem::{self, ManuallyDrop},
  ops::{Deref, DerefMut},
  ptr, slice,
  sync::{
    Arc,
    atomic::{AtomicUsize, Ordering}
  }
};

use protocol::{
  AndromedaDx12FixtureObserver, AndromedaDx12FixturePresentFrame, AndromedaDx12FixtureQueueIdentity,
  AndromedaDx12FixtureRegistration, AndromedaDx12FixtureStatus, PRESENT_STAGE_AFTER_ORIGINAL,
  PRESENT_STAGE_BEFORE_ORIGINAL, S_OK, STATUS_SIZE
};
use windows::{
  Win32::{
    Foundation::{CloseHandle, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
    Graphics::{
      Direct3D::D3D_FEATURE_LEVEL_11_0,
      Direct3D12::{
        D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_COMMAND_QUEUE_FLAG_NONE,
        D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_DESCRIPTOR_HEAP_DESC, D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
        D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_FENCE_FLAG_NONE, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES,
        D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_0,
        D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, D3D12_RESOURCE_BARRIER_FLAGS, D3D12_RESOURCE_BARRIER_TYPE,
        D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE,
        D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_TRANSITION_BARRIER,
        D3D12_TEXTURE_COPY_LOCATION, D3D12_TEXTURE_COPY_LOCATION_0, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
        D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, D3D12CreateDevice,
        ID3D12CommandAllocator, ID3D12CommandList, ID3D12CommandQueue, ID3D12Device, ID3D12Fence,
        ID3D12GraphicsCommandList, ID3D12Resource
      },
      Dxgi::Common::{DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC},
      Dxgi::{
        CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, DXGI_SCALING_STRETCH,
        DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
        IDXGIAdapter1, IDXGIFactory4, IDXGISwapChain3
      }
    },
    System::{
      LibraryLoader::{GetModuleHandleW, GetProcAddress},
      Threading::{CreateEventW, WaitForSingleObject}
    },
    UI::WindowsAndMessaging::{
      CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, MSG, PM_REMOVE,
      PeekMessageW, RegisterClassExW, SW_SHOW, ShowWindow, TranslateMessage, WNDCLASSEXW, WS_OVERLAPPEDWINDOW
    }
  },
  core::{BOOL, Error, HRESULT, IUnknown, Interface, PCWSTR, Result as WinResult, w}
};

const E_FAIL: HRESULT = HRESULT(0x8000_4005u32 as i32);
const DXGI_ERROR_NOT_FOUND: HRESULT = HRESULT(0x887A_0002u32 as i32);
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const FRAME_COUNT: usize = 2;
const DEFAULT_WIDTH: u32 = 256;
const DEFAULT_HEIGHT: u32 = 160;
const DEFAULT_FRAMES: u32 = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
  Positive,
  QueueChange,
  ExpectNoMarker
}

#[derive(Clone, Copy, Debug)]
struct Options {
  mode: Mode,
  width: u32,
  height: u32,
  frames: u32
}

#[derive(Debug)]
pub struct HostError(String);

impl std::fmt::Display for HostError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for HostError {}

/// Print the Windows `dirs::config_dir()` result without touching payload or
/// graphics initialization.  The launch script uses this as an explicit
/// Roaming-AppData isolation proof before staging the fixture config.
pub fn print_config_root() -> std::result::Result<(), HostError> {
  let path = andromeda_common::config::andromeda_config::get_andromeda_config_path()
    .ok_or_else(|| error("dirs::config_dir() returned no Windows config path"))?;
  println!("DX12_CONFIG_ROOT_WINDOWS={}", path.display());
  Ok(())
}

fn error(label: impl Into<String>) -> HostError {
  HostError(label.into())
}

fn fixture_error(hr: HRESULT, message: impl AsRef<str>) -> Error {
  let message = message.as_ref();
  eprintln!(
    "DX12_FIXTURE error stage=host hresult=0x{:08X} message={message}",
    hr.0 as u32
  );
  Error::from_hresult(hr)
}

fn hresult(label: &str, hr: HRESULT) -> WinResult<()> {
  if hr.is_ok() { Ok(()) } else { Err(fixture_error(hr, label)) }
}

fn parse<I: IntoIterator<Item = OsString>>(args: I) -> std::result::Result<Options, HostError> {
  let mut mode = Mode::Positive;
  let mut width = DEFAULT_WIDTH;
  let mut height = DEFAULT_HEIGHT;
  let mut frames = DEFAULT_FRAMES;
  let mut it = args.into_iter();
  let _ = it.next();
  while let Some(arg) = it.next() {
    match arg.to_string_lossy().as_ref() {
      "--queue-change" => mode = Mode::QueueChange,
      "--expect-no-marker" => mode = Mode::ExpectNoMarker,
      "--width" => width = parse_dimension("--width", it.next())?,
      "--height" => height = parse_dimension("--height", it.next())?,
      "--frames" => frames = parse_positive("--frames", it.next())?,
      "--help" | "-h" => {
        println!(
          "Usage: andromeda-dx12-host [--queue-change|--expect-no-marker] [--width N] [--height N] [--frames N]"
        );
        std::process::exit(0);
      }
      unknown => return Err(error(format!("unknown argument: {unknown}")))
    }
  }
  Ok(Options {
    mode,
    width,
    height,
    frames
  })
}

fn parse_positive(name: &str, value: Option<OsString>) -> std::result::Result<u32, HostError> {
  let value = value.ok_or_else(|| error(format!("{name} requires a value")))?;
  let value = value
    .to_str()
    .ok_or_else(|| error(format!("{name} must be ASCII digits")))?;
  let parsed = value
    .parse()
    .map_err(|_| error(format!("{name} must be a positive integer")))?;
  if parsed == 0 {
    Err(error(format!("{name} must be greater than zero")))
  } else {
    Ok(parsed)
  }
}

fn parse_dimension(name: &str, value: Option<OsString>) -> std::result::Result<u32, HostError> {
  let parsed = parse_positive(name, value)?;
  if parsed < 64 {
    Err(error(format!(
      "{name} must be at least 64 for the marker and baseline samples"
    )))
  } else if parsed > 8192 {
    Err(error(format!("{name} exceeds 8192")))
  } else {
    Ok(parsed)
  }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

fn create_window(width: u32, height: u32) -> WinResult<HWND> {
  let instance = unsafe { GetModuleHandleW(None) }?;
  let class = w!("AndromedaDx12FixtureHost");
  let class_info = WNDCLASSEXW {
    cbSize: mem::size_of::<WNDCLASSEXW>() as u32,
    style: CS_HREDRAW | CS_VREDRAW,
    lpfnWndProc: Some(wnd_proc),
    cbClsExtra: 0,
    cbWndExtra: 0,
    hInstance: HINSTANCE(instance.0),
    hIcon: Default::default(),
    hCursor: Default::default(),
    hbrBackground: Default::default(),
    lpszMenuName: PCWSTR::null(),
    lpszClassName: class,
    hIconSm: Default::default()
  };
  let atom = unsafe { RegisterClassExW(&class_info) };
  if atom == 0 {
    return Err(Error::from_win32());
  }
  unsafe {
    CreateWindowExW(
      Default::default(),
      class,
      w!("Andromeda DX12 Present Fixture"),
      WS_OVERLAPPEDWINDOW,
      0,
      0,
      width as i32,
      height as i32,
      None,
      None,
      Some(HINSTANCE(instance.0)),
      None
    )
  }
}

/// Probe only the Win32 window path used by the fixture.  This intentionally
/// stops before factory/device/payload setup so display-driver failures are
/// isolated without consuming a full-payload attempt.
pub fn window_self_test() -> std::result::Result<(), HostError> {
  let hwnd = create_window(256, 160).map_err(|win_error| error(format!("CreateWindowExW: {win_error:?}")))?;
  eprintln!("DX12_WINDOW_PREFLIGHT create=ok hwnd={:?}", hwnd.0);
  unsafe { DestroyWindow(hwnd) }.map_err(|win_error| error(format!("DestroyWindow: {win_error:?}")))?;
  eprintln!("DX12_WINDOW_PREFLIGHT destroy=ok");
  Ok(())
}

/// Exercise the host's HRESULT-only diagnostic path without entering the
/// window, device, swapchain, or payload paths.
pub fn diagnostic_self_test() -> std::result::Result<(), HostError> {
  let expected = HRESULT(0x8000_4005u32 as i32);
  let retained = fixture_error(expected, "deliberate diagnostic self-test failure");
  if retained.code() != expected {
    return Err(error(format!(
      "diagnostic HRESULT changed: expected=0x{:08X} actual=0x{:08X}",
      expected.0 as u32,
      retained.code().0 as u32
    )));
  }
  eprintln!(
    "DX12_DIAGNOSTIC_SELF_TEST status=PASS hresult=0x{:08X} error_message={}",
    retained.code().0 as u32,
    retained.message()
  );
  Ok(())
}

fn adapter_name(desc: &windows::Win32::Graphics::Dxgi::DXGI_ADAPTER_DESC1) -> String {
  String::from_utf16_lossy(&desc.Description)
    .trim_end_matches('\0')
    .to_owned()
}

fn select_adapter(factory: &IDXGIFactory4) -> WinResult<IDXGIAdapter1> {
  let mut index = 0;
  loop {
    let adapter = match unsafe { factory.EnumAdapters1(index) } {
      Ok(value) => value,
      Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
      Err(e) => return Err(e)
    };
    let desc = unsafe { adapter.GetDesc1() }?;
    eprintln!(
      "DX12_FIXTURE adapter index={index} description={:?} luid_low=0x{:08X} luid_high=0x{:08X} flags=0x{:08X}",
      adapter_name(&desc),
      desc.AdapterLuid.LowPart,
      desc.AdapterLuid.HighPart as u32,
      desc.Flags
    );
    if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
      return Ok(adapter);
    }
    index += 1;
  }
  Err(fixture_error(E_FAIL, "no hardware adapter"))
}

fn canonical_identity<T: Interface>(object: &T) -> WinResult<IUnknown> {
  object.cast::<IUnknown>()
}

fn identity_metadata(
  queue: &ID3D12CommandQueue,
  device: &ID3D12Device,
  luid: windows::Win32::Foundation::LUID
) -> WinResult<(IUnknown, IUnknown, AndromedaDx12FixtureQueueIdentity)> {
  let queue_identity = canonical_identity(queue)?;
  let device_identity = canonical_identity(device)?;
  let queue_desc = unsafe { queue.GetDesc() };
  let metadata = AndromedaDx12FixtureQueueIdentity {
    canonical_iunknown: queue_identity.as_raw() as *const c_void,
    device_canonical_iunknown: device_identity.as_raw() as *const c_void,
    adapter_luid_low: luid.LowPart,
    adapter_luid_high: luid.HighPart,
    queue_type: queue_desc.Type.0 as u32,
    node_mask: queue_desc.NodeMask
  };
  Ok((queue_identity, device_identity, metadata))
}

struct ObserverContext {
  device: ID3D12Device,
  queue: ID3D12CommandQueue,
  queue_identity: IUnknown,
  _device_identity: IUnknown,
  expected: AndromedaDx12FixtureQueueIdentity,
  allocator: ID3D12CommandAllocator,
  list: ID3D12GraphicsCommandList,
  fence: ID3D12Fence,
  event: HANDLE,
  next_fence: u64,
  uncertain: bool,
  pending_resources: Vec<ID3D12Resource>,
  pending_readback: Option<ID3D12Resource>,
  retained_resources: Vec<ID3D12Resource>,
  retained_readbacks: Vec<ID3D12Resource>,
  width: u32,
  height: u32
}

struct ObserverState {
  context: Box<ObserverContext>,
  mode: Mode,
  before_callbacks: u64,
  after_callbacks: u64,
  original_hresult: Vec<i32>,
  marker_failures: u64,
  callback_failures: u64,
  pixels: Vec<String>
}

unsafe impl Send for ObserverState {}
unsafe impl Sync for ObserverState {}

impl Deref for ObserverState {
  type Target = ObserverContext;

  fn deref(&self) -> &Self::Target {
    &self.context
  }
}

impl DerefMut for ObserverState {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.context
  }
}

/// The callback registration has no unregister export.  An incomplete owner
/// therefore becomes deliberately process-resident instead of dropping fields
/// while the payload can still forward Present or report a failure.
struct ResidentOwner<T> {
  value: Option<Box<T>>,
  completed: bool
}

struct OwnershipDropProbe(Arc<AtomicUsize>);

impl Drop for OwnershipDropProbe {
  fn drop(&mut self) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}

impl<T> ResidentOwner<T> {
  fn new(value: T) -> Self {
    Self {
      value: Some(Box::new(value)),
      completed: false
    }
  }

  fn value_mut(&mut self) -> &mut T {
    self.value.as_deref_mut().expect("resident owner value")
  }

  fn user_data(&mut self) -> *mut c_void {
    self.value_mut() as *mut T as *mut c_void
  }

  fn complete(&mut self) {
    self.completed = true;
  }
}

impl<T> Drop for ResidentOwner<T> {
  fn drop(&mut self) {
    if !self.completed {
      if let Some(value) = self.value.take() {
        Box::leak(value);
      }
    }
  }
}

fn with_observer_state<T>(user_data: *mut c_void, operation: impl FnOnce(&mut ObserverState) -> T) -> T {
  // The boxed address is stable for the complete owner lifetime.  This borrow
  // is intentionally confined to the operation; no reference returned here
  // may span a Present/ResizeBuffers call that can synchronously invoke the
  // observer again.
  unsafe { operation(&mut *(user_data as *mut ObserverState)) }
}

/// Execute the ownership policy without creating a window, device, swapchain,
/// or loading a payload.  This is also exposed through the host binary so the
/// exact production owner path can be exercised under the cached Windows
/// runtime without accidentally entering the graphics body.
pub fn ownership_self_test() -> std::result::Result<(), HostError> {
  let drops = Arc::new(AtomicUsize::new(0));
  let user_data;
  {
    let mut owner = ResidentOwner::new(OwnershipDropProbe(drops.clone()));
    user_data = owner.user_data();
  }
  if drops.load(Ordering::SeqCst) != 0 || user_data.is_null() {
    return Err(error("incomplete owner was dropped or had no stable userdata"));
  }
  let drops_after_resident = drops.load(Ordering::SeqCst);
  unsafe {
    let _ = &*(user_data as *const OwnershipDropProbe);
  }
  {
    let mut owner = ResidentOwner::new(OwnershipDropProbe(drops.clone()));
    owner.complete();
  }
  if drops.load(Ordering::SeqCst) != drops_after_resident + 1 {
    return Err(error("verified owner did not clean up exactly once"));
  }
  println!(
    "DX12_OWNERSHIP_TEST status=PASS resident_drop_count={} cleanup_drop_count=1",
    drops_after_resident
  );
  Ok(())
}

impl ObserverState {
  fn new(
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    luid: windows::Win32::Foundation::LUID,
    options: Options
  ) -> WinResult<Self> {
    let (queue_identity, device_identity, expected) = identity_metadata(&queue, &device, luid)?;
    let allocator: ID3D12CommandAllocator = unsafe { device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT) }?;
    let list: ID3D12GraphicsCommandList =
      unsafe { device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None) }?;
    unsafe {
      list.Close()?;
    }
    let fence: ID3D12Fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }?;
    // Auto-reset avoids carrying a stale signaled state into the next fence.
    let event = unsafe { CreateEventW(None, false, false, None) }?;
    Ok(Self {
      context: Box::new(ObserverContext {
        device,
        queue,
        queue_identity,
        _device_identity: device_identity,
        expected,
        allocator,
        list,
        fence,
        event,
        next_fence: 0,
        uncertain: false,
        pending_resources: Vec::new(),
        pending_readback: None,
        retained_resources: Vec::new(),
        retained_readbacks: Vec::new(),
        width: options.width,
        height: options.height
      }),
      mode: options.mode,
      before_callbacks: 0,
      after_callbacks: 0,
      original_hresult: Vec::new(),
      marker_failures: 0,
      callback_failures: 0,
      pixels: Vec::new()
    })
  }

  fn mark_uncertain(&mut self) {
    self.uncertain = true;
    let pending_resources = std::mem::take(&mut self.pending_resources);
    self.retained_resources.extend(pending_resources);
    if let Some(readback) = self.pending_readback.take() {
      self.retained_readbacks.push(readback);
    }
  }

  fn device_healthy(&self) -> WinResult<()> {
    if unsafe { self.device.GetDeviceRemovedReason() }.is_err() {
      return Err(fixture_error(E_FAIL, "device removal observed"));
    }
    Ok(())
  }

  fn wait(&mut self) -> WinResult<()> {
    if self.uncertain {
      return Err(fixture_error(E_FAIL, "DX12 fixture queue completion is uncertain"));
    }
    let value = self.next_fence;
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    let completed = unsafe { self.fence.GetCompletedValue() };
    if completed == u64::MAX {
      self.mark_uncertain();
      return Err(fixture_error(E_FAIL, "DX12 fixture fence reported device removal"));
    }
    if completed < value {
      let wait = unsafe { WaitForSingleObject(self.event, 5000) };
      if wait.0 == WAIT_TIMEOUT {
        self.mark_uncertain();
        return Err(fixture_error(E_FAIL, "DX12 fixture fence timeout"));
      }
      if wait.0 != WAIT_OBJECT_0 {
        self.mark_uncertain();
        return Err(Error::from_win32());
      }
    }
    let completed = unsafe { self.fence.GetCompletedValue() };
    if completed == u64::MAX || completed < value {
      self.mark_uncertain();
      return Err(fixture_error(
        E_FAIL,
        "DX12 fixture fence did not reach requested value"
      ));
    }
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    Ok(())
  }

  fn submit(&mut self) -> WinResult<()> {
    if self.uncertain {
      return Err(fixture_error(E_FAIL, "DX12 fixture queue completion is uncertain"));
    }
    if let Err(error) = unsafe { self.list.Close() } {
      self.mark_uncertain();
      return Err(error);
    }
    let command_list: ID3D12CommandList = match self.list.cast() {
      Ok(value) => value,
      Err(error) => {
        self.mark_uncertain();
        return Err(error);
      }
    };
    unsafe {
      self.queue.ExecuteCommandLists(&[Some(command_list)]);
    }
    self.next_fence += 1;
    if let Err(error) = unsafe { self.queue.Signal(&self.fence, self.next_fence) } {
      self.mark_uncertain();
      return Err(error);
    }
    if unsafe { self.fence.GetCompletedValue() } < self.next_fence {
      if let Err(error) = unsafe { self.fence.SetEventOnCompletion(self.next_fence, self.event) } {
        self.mark_uncertain();
        return Err(error);
      }
      let wait = unsafe { WaitForSingleObject(self.event, 5000) };
      if wait.0 == WAIT_TIMEOUT {
        self.mark_uncertain();
        return Err(fixture_error(E_FAIL, "DX12 fixture fence timeout"));
      }
      if wait.0 != WAIT_OBJECT_0 {
        self.mark_uncertain();
        return Err(Error::from_win32());
      }
    }
    if let Err(error) = self.wait() {
      return Err(error);
    }
    self.pending_resources.clear();
    Ok(())
  }

  fn begin_native_submission(&mut self, resource: &ID3D12Resource) -> WinResult<()> {
    if self.uncertain {
      return Err(fixture_error(E_FAIL, "DX12 fixture queue completion is uncertain"));
    }
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    self.pending_resources.push(resource.clone());
    Ok(())
  }

  fn begin_readback_submission(&mut self, source: &ID3D12Resource, readback: ID3D12Resource) -> WinResult<()> {
    if self.uncertain {
      return Err(fixture_error(E_FAIL, "DX12 fixture queue completion is uncertain"));
    }
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    // The callback pointer is borrowed.  The command list must nevertheless
    // have an owned source lease until completion, and the lease is moved to
    // the failed-resident vectors if completion becomes uncertain.
    self.pending_resources.push(source.clone());
    self.pending_readback = Some(readback);
    Ok(())
  }

  fn transition(
    &self,
    resource: &ID3D12Resource,
    before: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES,
    after: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES
  ) {
    let mut barrier = D3D12_RESOURCE_BARRIER {
      Type: D3D12_RESOURCE_BARRIER_TYPE(0),
      Flags: D3D12_RESOURCE_BARRIER_FLAGS(0),
      Anonymous: D3D12_RESOURCE_BARRIER_0 {
        Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
          pResource: ManuallyDrop::new(Some(resource.clone())),
          Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
          StateBefore: before,
          StateAfter: after
        })
      }
    };
    unsafe {
      self.list.ResourceBarrier(std::slice::from_ref(&barrier));
      let mut transition = ManuallyDrop::take(&mut barrier.Anonymous.Transition);
      ManuallyDrop::drop(&mut transition.pResource);
    }
  }

  fn readback(&mut self, frame: &AndromedaDx12FixturePresentFrame) -> WinResult<[u8; 4]> {
    if frame.resource.is_null() || frame.queue.is_null() {
      return Err(fixture_error(E_FAIL, "observer received null resource or queue"));
    }
    let raw_resource = frame.resource;
    let resource = unsafe { ID3D12Resource::from_raw_borrowed(&raw_resource) }
      .ok_or_else(|| fixture_error(E_FAIL, "borrowed resource unavailable"))?;
    let raw_queue = frame.queue;
    let queue = unsafe { ID3D12CommandQueue::from_raw_borrowed(&raw_queue) }
      .ok_or_else(|| fixture_error(E_FAIL, "borrowed queue unavailable"))?;
    let actual_queue_identity = canonical_identity(queue)?;
    if actual_queue_identity.as_raw() != self.queue_identity.as_raw() ||
      frame.queue_identity.canonical_iunknown != self.expected.canonical_iunknown ||
      frame.queue_identity.device_canonical_iunknown != self.expected.device_canonical_iunknown ||
      frame.queue_identity.adapter_luid_low != self.expected.adapter_luid_low ||
      frame.queue_identity.adapter_luid_high != self.expected.adapter_luid_high ||
      frame.queue_identity.queue_type != self.expected.queue_type ||
      frame.queue_identity.node_mask != self.expected.node_mask
    {
      return Err(fixture_error(E_FAIL, "Present queue/device identity mismatch"));
    }
    if queue.as_raw() != self.queue.as_raw() {
      return Err(fixture_error(E_FAIL, "Present queue is not queue A"));
    }
    let desc = unsafe { resource.GetDesc() };
    if desc.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D ||
      desc.Format != DXGI_FORMAT_R8G8B8A8_UNORM ||
      desc.SampleDesc.Count != 1 ||
      desc.Width != self.width as u64 ||
      desc.Height != self.height
    {
      return Err(fixture_error(E_FAIL, "unexpected back-buffer descriptor"));
    }
    let mut footprint = Default::default();
    let mut rows = 0;
    let mut row_bytes = 0;
    let mut total_bytes = 0;
    unsafe {
      self.device.GetCopyableFootprints(
        &desc,
        0,
        1,
        0,
        Some(&mut footprint),
        Some(&mut rows),
        Some(&mut row_bytes),
        Some(&mut total_bytes)
      );
    }
    if rows != self.height || row_bytes != (self.width * 4) as u64 {
      return Err(fixture_error(E_FAIL, "unexpected readback footprint"));
    }
    let heap = D3D12_HEAP_PROPERTIES {
      Type: D3D12_HEAP_TYPE_READBACK,
      CreationNodeMask: 1,
      VisibleNodeMask: 1,
      ..Default::default()
    };
    let readback_desc = D3D12_RESOURCE_DESC {
      Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
      Width: total_bytes,
      Height: 1,
      DepthOrArraySize: 1,
      MipLevels: 1,
      SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
      Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
      Flags: D3D12_RESOURCE_FLAG_NONE,
      ..Default::default()
    };
    let mut readback = None;
    unsafe {
      self.device.CreateCommittedResource::<ID3D12Resource>(
        &heap,
        D3D12_HEAP_FLAG_NONE,
        &readback_desc,
        D3D12_RESOURCE_STATE_COPY_DEST,
        None,
        &mut readback
      )?;
    }
    let readback = readback.ok_or_else(|| fixture_error(E_FAIL, "readback resource was null"))?;
    self.begin_readback_submission(resource, readback.clone())?;
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    if let Err(error) = unsafe { self.allocator.Reset() } {
      self.mark_uncertain();
      return Err(error);
    }
    if let Err(error) = unsafe { self.list.Reset(&self.allocator, None) } {
      self.mark_uncertain();
      return Err(error);
    }
    self.transition(resource, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
    let mut source = D3D12_TEXTURE_COPY_LOCATION {
      pResource: ManuallyDrop::new(Some(resource.clone())),
      Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
      Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 }
    };
    let mut destination = D3D12_TEXTURE_COPY_LOCATION {
      pResource: ManuallyDrop::new(Some(readback.clone())),
      Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
      Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
        PlacedFootprint: footprint
      }
    };
    unsafe {
      self.list.CopyTextureRegion(&destination, 0, 0, 0, &source, None);
      ManuallyDrop::drop(&mut source.pResource);
      ManuallyDrop::drop(&mut destination.pResource);
    }
    self.transition(resource, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT);
    self.submit()?;
    let range = windows::Win32::Graphics::Direct3D12::D3D12_RANGE {
      Begin: 0,
      End: total_bytes as usize
    };
    let mut mapped = ptr::null_mut();
    if let Err(error) = self.device_healthy() {
      self.mark_uncertain();
      return Err(error);
    }
    if let Err(error) = unsafe { readback.Map(0, Some(&range), Some(&mut mapped)) } {
      self.mark_uncertain();
      return Err(error);
    }
    let pitch = footprint.Footprint.RowPitch as usize;
    let x = 32usize;
    let y = 32usize;
    let bottom_x = (self.width - 8) as usize;
    let bottom_y = (self.height - 8) as usize;
    let marker_offset = footprint.Offset as usize + y * pitch + x * 4;
    let background_offset = footprint.Offset as usize + bottom_y * pitch + bottom_x * 4;
    let marker = unsafe { slice::from_raw_parts((mapped as *const u8).add(marker_offset), 4) };
    let background = unsafe { slice::from_raw_parts((mapped as *const u8).add(background_offset), 4) };
    let result = [marker[0], marker[1], marker[2], marker[3]];
    let background_pixel = [background[0], background[1], background[2], background[3]];
    self.pixels.push(format!(
      "seq={} index={} marker={:?} background={:?} row_pitch={} native_copy=ok",
      frame.frame_sequence, frame.buffer_index, result, background_pixel, pitch
    ));
    unsafe {
      readback.Unmap(0, Some(&range));
    }
    self.pending_readback = None;
    if background_pixel[0] > 80 || background_pixel[1] > 100 || background_pixel[2] > 110 || background_pixel[3] < 200 {
      return Err(fixture_error(E_FAIL, "baseline background was not preserved"));
    }
    Ok(result)
  }
}

impl Drop for ObserverContext {
  fn drop(&mut self) {
    if !self.uncertain {
      unsafe {
        let _ = CloseHandle(self.event);
      }
    }
  }
}

unsafe extern "system" fn observer(frame: *const AndromedaDx12FixturePresentFrame, user_data: *mut c_void) -> i32 {
  if frame.is_null() || user_data.is_null() {
    return E_FAIL.0;
  }
  let state = unsafe { &mut *(user_data as *mut ObserverState) };
  let frame = unsafe { &*frame };
  if frame.abi.version != protocol::ABI_VERSION || frame.abi.size != protocol::PRESENT_FRAME_SIZE {
    state.callback_failures += 1;
    return E_FAIL.0;
  }
  match frame.stage {
    PRESENT_STAGE_BEFORE_ORIGINAL => {
      state.before_callbacks += 1;
      let marker = match state.readback(frame) {
        Ok(pixel) => pixel,
        Err(e) => {
          state.callback_failures += 1;
          eprintln!("DX12_FIXTURE callback=before error={e:?}");
          return E_FAIL.0;
        }
      };
      let odd = frame.frame_sequence & 1 != 0;
      let expected = if odd { [230, 40, 60, 255] } else { [30, 210, 70, 255] };
      let matches = marker[0].abs_diff(expected[0]) < 30 &&
        marker[1].abs_diff(expected[1]) < 30 &&
        marker[2].abs_diff(expected[2]) < 30 &&
        marker[3] > 200;
      let marker_ok = match state.mode {
        Mode::ExpectNoMarker => !matches,
        _ => matches
      };
      if !marker_ok {
        state.marker_failures += 1;
        eprintln!(
          "DX12_FIXTURE marker=FAIL sequence={} expected={:?} observed={:?} mode={:?}",
          frame.frame_sequence, expected, marker, state.mode
        );
      }
    }
    PRESENT_STAGE_AFTER_ORIGINAL => {
      state.after_callbacks += 1;
      if !frame.resource.is_null() || !frame.queue.is_null() {
        state.callback_failures += 1;
        eprintln!("DX12_FIXTURE callback=after error=borrowed pointers were non-null");
        return E_FAIL.0;
      }
      state.original_hresult.push(frame.original_present_hresult);
      eprintln!(
        "DX12_FIXTURE callback=after sequence={} hresult=0x{:08X} index={}",
        frame.frame_sequence, frame.original_present_hresult as u32, frame.buffer_index
      );
    }
    _ => {
      state.callback_failures += 1;
      return E_FAIL.0;
    }
  }
  S_OK
}

unsafe extern "system" fn retired_observer(
  _frame: *const AndromedaDx12FixturePresentFrame,
  _user_data: *mut c_void
) -> i32 {
  S_OK
}

struct NativeChain {
  swapchain: IDXGISwapChain3,
  buffers: Vec<ID3D12Resource>,
  rtv_heap: windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap,
  rtvs: Vec<D3D12_CPU_DESCRIPTOR_HANDLE>,
  width: u32,
  height: u32
}

impl NativeChain {
  fn new(swapchain: IDXGISwapChain3, device: &ID3D12Device, width: u32, height: u32) -> WinResult<Self> {
    let heap_desc = D3D12_DESCRIPTOR_HEAP_DESC {
      Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
      NumDescriptors: FRAME_COUNT as u32,
      Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
      NodeMask: 0
    };
    let heap =
      unsafe { device.CreateDescriptorHeap::<windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap>(&heap_desc) }?;
    let start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() };
    let increment = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) } as usize;
    let mut buffers = Vec::with_capacity(FRAME_COUNT);
    let mut rtvs = Vec::with_capacity(FRAME_COUNT);
    for index in 0..FRAME_COUNT {
      let buffer: ID3D12Resource = unsafe { swapchain.GetBuffer(index as u32) }?;
      let rtv = D3D12_CPU_DESCRIPTOR_HANDLE {
        ptr: start.ptr + increment * index
      };
      unsafe {
        device.CreateRenderTargetView(&buffer, None, rtv);
      }
      buffers.push(buffer);
      rtvs.push(rtv);
    }
    Ok(Self {
      swapchain,
      buffers,
      rtv_heap: heap,
      rtvs,
      width,
      height
    })
  }

  fn recreate(&mut self, device: &ID3D12Device, width: u32, height: u32) -> WinResult<()> {
    self.buffers.clear();
    self.rtvs.clear();
    unsafe {
      self.swapchain.ResizeBuffers(
        FRAME_COUNT as u32,
        width,
        height,
        DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_SWAP_CHAIN_FLAG(0)
      )?;
    }
    let start = unsafe { self.rtv_heap.GetCPUDescriptorHandleForHeapStart() };
    let increment = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) } as usize;
    for index in 0..FRAME_COUNT {
      let buffer: ID3D12Resource = unsafe { self.swapchain.GetBuffer(index as u32) }?;
      let rtv = D3D12_CPU_DESCRIPTOR_HANDLE {
        ptr: start.ptr + increment * index
      };
      unsafe {
        device.CreateRenderTargetView(&buffer, None, rtv);
      }
      self.buffers.push(buffer);
      self.rtvs.push(rtv);
    }
    self.width = width;
    self.height = height;
    Ok(())
  }
}

fn native_clear(observer: &mut ObserverState, chain: &NativeChain) -> WinResult<()> {
  for (resource, rtv) in chain.buffers.iter().zip(chain.rtvs.iter()) {
    observer.begin_native_submission(resource)?;
    if let Err(error) = unsafe { observer.allocator.Reset() } {
      observer.mark_uncertain();
      return Err(error);
    }
    if let Err(error) = unsafe { observer.list.Reset(&observer.allocator, None) } {
      observer.mark_uncertain();
      return Err(error);
    }
    observer.transition(
      resource,
      D3D12_RESOURCE_STATE_PRESENT,
      D3D12_RESOURCE_STATE_RENDER_TARGET
    );
    unsafe {
      observer
        .list
        .ClearRenderTargetView(*rtv, &[0.04, 0.06, 0.08, 1.0], None);
    }
    observer.transition(
      resource,
      D3D12_RESOURCE_STATE_RENDER_TARGET,
      D3D12_RESOURCE_STATE_PRESENT
    );
    observer.submit()?;
  }
  Ok(())
}

fn native_clear_current(observer: &mut ObserverState, chain: &NativeChain) -> WinResult<()> {
  let index = unsafe { chain.swapchain.GetCurrentBackBufferIndex() } as usize;
  let resource = chain
    .buffers
    .get(index)
    .ok_or_else(|| fixture_error(E_FAIL, "current back-buffer index was outside the native chain"))?;
  let rtv = *chain
    .rtvs
    .get(index)
    .ok_or_else(|| fixture_error(E_FAIL, "current RTV index was outside the native chain"))?;
  observer.begin_native_submission(resource)?;
  if let Err(error) = unsafe { observer.allocator.Reset() } {
    observer.mark_uncertain();
    return Err(error);
  }
  if let Err(error) = unsafe { observer.list.Reset(&observer.allocator, None) } {
    observer.mark_uncertain();
    return Err(error);
  }
  observer.transition(
    resource,
    D3D12_RESOURCE_STATE_PRESENT,
    D3D12_RESOURCE_STATE_RENDER_TARGET
  );
  unsafe {
    observer.list.ClearRenderTargetView(rtv, &[0.04, 0.06, 0.08, 1.0], None);
  }
  observer.transition(
    resource,
    D3D12_RESOURCE_STATE_RENDER_TARGET,
    D3D12_RESOURCE_STATE_PRESENT
  );
  observer.submit()
}

fn get_payload_exports() -> WinResult<(
  protocol::AndromedaDx12FixtureRegisterFn,
  protocol::AndromedaDx12FixtureQueryFn
)> {
  let module = unsafe { GetModuleHandleW(w!("andromeda.dll")) }?;
  let register = unsafe { GetProcAddress(module, windows::core::PCSTR(protocol::REGISTER_EXPORT_NAME.as_ptr())) }
    .ok_or_else(|| fixture_error(E_FAIL, "AndromedaDx12FixtureRegister is not exported"))?;
  let query = unsafe { GetProcAddress(module, windows::core::PCSTR(protocol::QUERY_EXPORT_NAME.as_ptr())) }
    .ok_or_else(|| fixture_error(E_FAIL, "AndromedaDx12FixtureQuery is not exported"))?;
  Ok((unsafe { mem::transmute(register) }, unsafe { mem::transmute(query) }))
}

fn query(query: protocol::AndromedaDx12FixtureQueryFn) -> WinResult<AndromedaDx12FixtureStatus> {
  let mut status = AndromedaDx12FixtureStatus {
    abi: protocol::status_header(),
    ..unsafe { mem::zeroed() }
  };
  hresult("fixture status query", HRESULT(unsafe { query(&mut status) }))?;
  Ok(status)
}

fn pump_messages() {
  let mut message = MSG::default();
  while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
    if message.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
      break;
    }
    unsafe {
      let _ = TranslateMessage(&message);
      DispatchMessageW(&message);
    }
  }
}

pub fn run<I: IntoIterator<Item = OsString>>(args: I) -> std::result::Result<(), HostError> {
  let options = parse(args)?;
  let result = run_inner(options).map_err(|e| error(format!("{e:?}")));
  match &result {
    Ok(()) => eprintln!("DX12_FIXTURE status=PASS"),
    Err(e) => eprintln!("DX12_FIXTURE status=FAIL error={e}")
  }
  result
}

fn run_inner(options: Options) -> WinResult<()> {
  eprintln!(
    "DX12_FIXTURE setup width={} height={} frames={} mode={:?}",
    options.width, options.height, options.frames, options.mode
  );
  let hwnd = create_window(options.width, options.height)?;
  unsafe {
    let _ = ShowWindow(hwnd, SW_SHOW);
  }
  let factory: IDXGIFactory4 = unsafe { CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)) }?;
  let adapter = select_adapter(&factory)?;
  let adapter_desc = unsafe { adapter.GetDesc1() }?;
  let mut device = None;
  unsafe {
    D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
  }
  let device: ID3D12Device = device.ok_or_else(|| fixture_error(E_FAIL, "D3D12CreateDevice returned null"))?;
  let queue_desc = D3D12_COMMAND_QUEUE_DESC {
    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
    Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
    NodeMask: 0,
    ..Default::default()
  };
  let queue_a: ID3D12CommandQueue = unsafe { device.CreateCommandQueue(&queue_desc) }?;
  let queue_b: ID3D12CommandQueue = unsafe { device.CreateCommandQueue(&queue_desc) }?;
  let (_, _, expected) = identity_metadata(&queue_a, &device, adapter_desc.AdapterLuid)?;
  let b_identity = canonical_identity(&queue_b)?;
  let queue_a_desc = unsafe { queue_a.GetDesc() };
  eprintln!(
    "DX12_FIXTURE adapter_luid=0x{:08X}{:08X} queue_a_iunknown={:?} queue_b_iunknown={:?} device_iunknown={:?}",
    expected.adapter_luid_high as u32,
    expected.adapter_luid_low,
    expected.canonical_iunknown,
    b_identity.as_raw(),
    expected.device_canonical_iunknown
  );
  eprintln!(
    "DX12_FIXTURE queue_a_desc type={} priority={} flags=0x{:08X} node_mask={}",
    queue_a_desc.Type.0, queue_a_desc.Priority, queue_a_desc.Flags.0 as u32, queue_a_desc.NodeMask
  );
  let desc = DXGI_SWAP_CHAIN_DESC1 {
    Width: options.width,
    Height: options.height,
    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
    Stereo: BOOL(0),
    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
    BufferCount: FRAME_COUNT as u32,
    Scaling: DXGI_SCALING_STRETCH,
    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
    Flags: 0
  };
  let swapchain1 = unsafe { factory.CreateSwapChainForHwnd(&queue_a, hwnd, &desc, None, None) }?;
  let swapchain: IDXGISwapChain3 = swapchain1.cast()?;
  let mut observer_owner = ResidentOwner::new(ObserverState::new(
    device.clone(),
    queue_a.clone(),
    adapter_desc.AdapterLuid,
    options
  )?);
  let observer_data = observer_owner.user_data();
  // Keep a stable pointer independent of any later owner borrows.  On every
  // error path ResidentOwner leaks the boxed state, so the payload never sees
  // a dangling callback user-data pointer while the process remains alive.
  let register_fn;
  let query_fn;
  (register_fn, query_fn) = get_payload_exports()?;
  let registration = AndromedaDx12FixtureRegistration {
    abi: protocol::registration_header(),
    observer: Some(observer as AndromedaDx12FixtureObserver),
    user_data: observer_data,
    expected_queue_identity: expected,
    reserved0: 0
  };
  hresult("fixture registration", unsafe { HRESULT(register_fn(&registration)) })?;
  let mut chain = NativeChain::new(swapchain, &device, options.width, options.height)?;
  with_observer_state(observer_data, |state| native_clear(state, &chain))?;
  eprintln!("DX12_FIXTURE native baseline=clear restore_present queue=A");
  for frame in 0..options.frames {
    pump_messages();
    with_observer_state(observer_data, |state| native_clear_current(state, &chain))?;
    let status_before_present = query(query_fn)?;
    let before_callbacks = with_observer_state(observer_data, |state| state.before_callbacks);
    let after_callbacks = with_observer_state(observer_data, |state| state.after_callbacks);
    let before = unsafe { chain.swapchain.GetCurrentBackBufferIndex() };
    eprintln!(
      "DX12_FIXTURE callback_counts_before frame={} before={} after={} status_overlay_frames={} status_original_returns={} status_errors={} status_suspended={} status_last_original=0x{:08X} status_last_error=0x{:08X}",
      frame + 1,
      before_callbacks,
      after_callbacks,
      status_before_present.successful_overlay_frames,
      status_before_present.original_present_returns,
      status_before_present.fixture_errors,
      status_before_present.suspended,
      status_before_present.last_original_present_hresult as u32,
      status_before_present.last_fixture_error_hresult as u32
    );
    let present = unsafe { chain.swapchain.Present(0, DXGI_PRESENT(0)) };
    eprintln!(
      "DX12_FIXTURE present frame={} before_index={} hresult=0x{:08X} after_index={}",
      frame + 1,
      before,
      present.0 as u32,
      unsafe { chain.swapchain.GetCurrentBackBufferIndex() }
    );
    let status_after_present = query(query_fn)?;
    eprintln!(
      "DX12_FIXTURE callback_counts_after frame={} before={} after={} status_overlay_frames={} status_original_returns={} status_errors={} status_suspended={} status_last_original=0x{:08X} status_last_error=0x{:08X}",
      frame + 1,
      with_observer_state(observer_data, |state| state.before_callbacks),
      with_observer_state(observer_data, |state| state.after_callbacks),
      status_after_present.successful_overlay_frames,
      status_after_present.original_present_returns,
      status_after_present.fixture_errors,
      status_after_present.suspended,
      status_after_present.last_original_present_hresult as u32,
      status_after_present.last_fixture_error_hresult as u32
    );
    if present != HRESULT(S_OK) {
      return Err(fixture_error(present, "original Present failed"));
    }
    if with_observer_state(observer_data, |state| state.before_callbacks) != before_callbacks + 1 ||
      with_observer_state(observer_data, |state| state.after_callbacks) != after_callbacks + 1
    {
      return Err(fixture_error(
        E_FAIL,
        "Present did not produce exactly one before/after observer pair"
      ));
    }
    if with_observer_state(observer_data, |state| state.original_hresult.last().copied()) != Some(present.0) {
      return Err(fixture_error(
        E_FAIL,
        "after-original observer did not preserve exact Present HRESULT"
      ));
    }
    if unsafe { chain.swapchain.GetCurrentBackBufferIndex() } != (before + 1) % FRAME_COUNT as u32 {
      return Err(fixture_error(E_FAIL, "Present did not advance the back-buffer index"));
    }
    if status_after_present.original_present_returns != status_before_present.original_present_returns + 1 ||
      status_after_present.fixture_errors != 0 ||
      status_after_present.suspended != 0 ||
      status_after_present.last_original_present_hresult != present.0
    {
      return Err(fixture_error(
        E_FAIL,
        "positive Present status/callback evidence was not exact"
      ));
    }
  }
  let positive_before_resize = with_observer_state(observer_data, |state| state.before_callbacks);
  if positive_before_resize == 0 ||
    with_observer_state(observer_data, |state| state.after_callbacks) != positive_before_resize
  {
    return Err(fixture_error(E_FAIL, "observer did not see before/after pairs"));
  }
  if with_observer_state(observer_data, |state| state.marker_failures) != 0 {
    return Err(fixture_error(E_FAIL, "overlay marker assertion failed"));
  }
  let status_before_resize = query(query_fn)?;
  eprintln!(
    "DX12_FIXTURE status before_resize suspended={} overlay_frames={} original_returns={} errors={}",
    status_before_resize.suspended,
    status_before_resize.successful_overlay_frames,
    status_before_resize.original_present_returns,
    status_before_resize.fixture_errors
  );
  if status_before_resize.suspended != 0 ||
    status_before_resize.fixture_errors != 0 ||
    status_before_resize.original_present_returns != positive_before_resize
  {
    return Err(fixture_error(E_FAIL, "positive phase status counters were not exact"));
  }
  if options.mode == Mode::QueueChange {
    with_observer_state(observer_data, |state| state.wait())?;
    chain.buffers.clear();
    let queue_b_iunknown = b_identity.cast::<IUnknown>()?;
    let queues = [Some(queue_b_iunknown.clone()), Some(queue_b_iunknown)];
    let nodes = [0u32, 0u32];
    let resize1 = unsafe {
      chain.swapchain.ResizeBuffers1(
        FRAME_COUNT as u32,
        options.width,
        options.height,
        DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_SWAP_CHAIN_FLAG(0),
        nodes.as_ptr(),
        queues.as_ptr()
      )
    };
    eprintln!("DX12_FIXTURE resize1 queue=B result={resize1:?}");
    let status = query(query_fn)?;
    eprintln!(
      "DX12_FIXTURE status after_queue_change suspended={} overlay_frames={} original_returns={} errors={} last_hresult=0x{:08X} last_error=0x{:08X}",
      status.suspended,
      status.successful_overlay_frames,
      status.original_present_returns,
      status.fixture_errors,
      status.last_original_present_hresult as u32,
      status.last_fixture_error_hresult as u32
    );
    if status.suspended == 0 {
      return Err(fixture_error(
        E_FAIL,
        "queue-B ResizeBuffers1 did not permanently suspend overlay"
      ));
    }
    let resized_width = if options.width <= 8176 {
      options.width + 16
    } else {
      options.width - 16
    };
    let resized_height = if options.height <= 8176 {
      options.height + 16
    } else {
      options.height - 16
    };
    chain.recreate(&device, resized_width, resized_height)?;
    with_observer_state(observer_data, |state| native_clear(state, &chain))?;
    let before_callbacks = with_observer_state(observer_data, |state| state.before_callbacks);
    let after_callbacks = with_observer_state(observer_data, |state| state.after_callbacks);
    for _ in 0..2 {
      let status_before_present = query(query_fn)?;
      with_observer_state(observer_data, |state| native_clear_current(state, &chain))?;
      let before = unsafe { chain.swapchain.GetCurrentBackBufferIndex() };
      let present = unsafe { chain.swapchain.Present(0, DXGI_PRESENT(0)) };
      eprintln!(
        "DX12_FIXTURE post_suspend_present before_index={} hresult=0x{:08X} after_index={}",
        before,
        present.0 as u32,
        unsafe { chain.swapchain.GetCurrentBackBufferIndex() }
      );
      if present != HRESULT(S_OK) {
        return Err(fixture_error(present, "original Present failed after suspension"));
      }
      if with_observer_state(observer_data, |state| state.before_callbacks) != before_callbacks ||
        with_observer_state(observer_data, |state| state.after_callbacks) != after_callbacks
      {
        return Err(fixture_error(
          E_FAIL,
          "suspended fixture unexpectedly invoked observer callbacks"
        ));
      }
      let post_suspend = query(query_fn)?;
      if post_suspend.suspended == 0 ||
        post_suspend.original_present_returns != status_before_present.original_present_returns + 1 ||
        post_suspend.last_original_present_hresult != present.0
      {
        return Err(fixture_error(
          E_FAIL,
          "suspended fixture did not continue forwarding Present"
        ));
      }
    }
  } else {
    with_observer_state(observer_data, |state| state.wait())?;
    let before_resize_callbacks = with_observer_state(observer_data, |state| state.before_callbacks);
    let resized_width = if options.width <= 8176 {
      options.width + 16
    } else {
      options.width - 16
    };
    let resized_height = if options.height <= 8176 {
      options.height + 16
    } else {
      options.height - 16
    };
    chain.recreate(&device, resized_width, resized_height)?;
    with_observer_state(observer_data, |state| {
      state.width = chain.width;
      state.height = chain.height;
    });
    with_observer_state(observer_data, |state| native_clear(state, &chain))?;
    for _ in 0..2 {
      let before_callbacks = with_observer_state(observer_data, |state| state.before_callbacks);
      let after_callbacks = with_observer_state(observer_data, |state| state.after_callbacks);
      let status_before_present = query(query_fn)?;
      with_observer_state(observer_data, |state| native_clear_current(state, &chain))?;
      let before = unsafe { chain.swapchain.GetCurrentBackBufferIndex() };
      let present = unsafe { chain.swapchain.Present(0, DXGI_PRESENT(0)) };
      eprintln!(
        "DX12_FIXTURE resize_present before_index={} hresult=0x{:08X} after_index={}",
        before,
        present.0 as u32,
        unsafe { chain.swapchain.GetCurrentBackBufferIndex() }
      );
      if present != HRESULT(S_OK) {
        return Err(fixture_error(present, "original Present failed after ordinary resize"));
      }
      if with_observer_state(observer_data, |state| state.before_callbacks) != before_callbacks + 1 ||
        with_observer_state(observer_data, |state| state.after_callbacks) != after_callbacks + 1
      {
        return Err(fixture_error(
          E_FAIL,
          "post-resize Present did not produce exactly one observer pair"
        ));
      }
      if with_observer_state(observer_data, |state| state.original_hresult.last().copied()) != Some(present.0) {
        return Err(fixture_error(
          E_FAIL,
          "post-resize observer did not preserve exact Present HRESULT"
        ));
      }
      let status_after_present = query(query_fn)?;
      if status_after_present.original_present_returns != status_before_present.original_present_returns + 1 ||
        status_after_present.fixture_errors != 0 ||
        status_after_present.suspended != 0 ||
        status_after_present.last_original_present_hresult != present.0
      {
        return Err(fixture_error(
          E_FAIL,
          "post-resize Present status/callback evidence was not exact"
        ));
      }
    }
    if with_observer_state(observer_data, |state| state.before_callbacks) < before_resize_callbacks + 2 ||
      with_observer_state(observer_data, |state| state.after_callbacks) <
        with_observer_state(observer_data, |state| state.before_callbacks)
    {
      return Err(fixture_error(
        E_FAIL,
        "ordinary ResizeBuffers did not produce post-resize observer frames"
      ));
    }
  }
  let status = query(query_fn)?;
  eprintln!(
    "DX12_FIXTURE final status suspended={} overlay_frames={} original_returns={} errors={} callbacks_before={} callbacks_after={} marker_failures={} callback_failures={} pixels={:?}",
    status.suspended,
    status.successful_overlay_frames,
    status.original_present_returns,
    status.fixture_errors,
    with_observer_state(observer_data, |state| state.before_callbacks),
    with_observer_state(observer_data, |state| state.after_callbacks),
    with_observer_state(observer_data, |state| state.marker_failures),
    with_observer_state(observer_data, |state| state.callback_failures),
    with_observer_state(observer_data, |state| state.pixels.clone())
  );
  if status.abi.size != STATUS_SIZE ||
    status.original_present_returns < with_observer_state(observer_data, |state| state.after_callbacks)
  {
    return Err(fixture_error(E_FAIL, "fixture status counters are inconsistent"));
  }
  if options.mode == Mode::QueueChange && status.suspended == 0 {
    return Err(fixture_error(E_FAIL, "queue-change suspension was not permanent"));
  }
  if options.mode == Mode::QueueChange {
    if status.original_present_returns != status_before_resize.original_present_returns + 2 {
      return Err(fixture_error(E_FAIL, "queue-change forwarding count was not exact"));
    }
  } else if status.suspended != 0 ||
    status.fixture_errors != 0 ||
    status.original_present_returns != with_observer_state(observer_data, |state| state.after_callbacks)
  {
    return Err(fixture_error(E_FAIL, "positive resize status counters were not exact"));
  }
  if with_observer_state(observer_data, |state| state.callback_failures) != 0 ||
    with_observer_state(observer_data, |state| state.marker_failures) != 0
  {
    return Err(fixture_error(E_FAIL, "fixture callback assertions failed"));
  }
  // The payload has no unregister export.  Replace the callback while this
  // single-threaded host is quiescent, then and only then release the boxed
  // userdata owner.  Any registration failure takes the owner leak path.
  let retirement = AndromedaDx12FixtureRegistration {
    abi: protocol::registration_header(),
    observer: Some(retired_observer as AndromedaDx12FixtureObserver),
    user_data: ptr::null_mut(),
    expected_queue_identity: expected,
    reserved0: 0
  };
  hresult("fixture observer retirement", unsafe {
    HRESULT(register_fn(&retirement))
  })?;
  observer_owner.complete();
  Ok(())
}

#[cfg(test)]
mod tests {
  use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering}
  };

  use super::{OwnershipDropProbe, ResidentOwner};

  #[test]
  fn incomplete_owner_is_process_resident() {
    let drops = Arc::new(AtomicUsize::new(0));
    {
      let _owner = ResidentOwner::new(OwnershipDropProbe(drops.clone()));
    }
    assert_eq!(drops.load(Ordering::SeqCst), 0);
  }

  #[test]
  fn incomplete_owner_keeps_callback_storage_addressable() {
    let drops = Arc::new(AtomicUsize::new(0));
    let user_data;
    {
      let mut owner = ResidentOwner::new(OwnershipDropProbe(drops.clone()));
      user_data = owner.user_data();
    }
    let _probe = unsafe { &*(user_data as *const OwnershipDropProbe) };
    assert_eq!(drops.load(Ordering::SeqCst), 0);
  }

  #[test]
  fn verified_owner_completion_allows_cleanup() {
    let drops = Arc::new(AtomicUsize::new(0));
    {
      let mut owner = ResidentOwner::new(OwnershipDropProbe(drops.clone()));
      owner.complete();
    }
    assert_eq!(drops.load(Ordering::SeqCst), 1);
  }
}
