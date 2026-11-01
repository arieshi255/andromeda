use std::ops::{Deref, DerefMut};
use std::{mem::ManuallyDrop, ptr, slice};

use super::bridge::{Dx12Bridge, TextureShape, WrappedTarget};
use egui::{Color32, Context, Pos2, RawInput, Rect, Vec2, ViewportId, ViewportInfo};
use windows::Win32::Graphics::{
  Direct3D::D3D_FEATURE_LEVEL_11_0,
  Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER,
    D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, D3D12_RESOURCE_FLAG_NONE,
    D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_TEXTURE_COPY_LOCATION,
    D3D12_TEXTURE_COPY_LOCATION_0, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
    D3D12_TEXTURE_LAYOUT_UNKNOWN, D3D12CreateDevice, ID3D12CommandQueue, ID3D12Device, ID3D12Resource
  },
  Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM,
  Dxgi::{CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS, IDXGIAdapter1, IDXGIFactory4}
};
use windows_core::{Error, HRESULT, Result};

const DXGI_ERROR_NOT_FOUND: HRESULT = HRESULT(0x887A0002u32 as i32);

struct NativeBridgeOwner(Option<Dx12Bridge>);

impl NativeBridgeOwner {
  fn new(bridge: Dx12Bridge) -> Self {
    Self(Some(bridge))
  }
}

impl Deref for NativeBridgeOwner {
  type Target = Dx12Bridge;

  fn deref(&self) -> &Self::Target {
    self.0.as_ref().expect("native bridge owner present")
  }
}

impl DerefMut for NativeBridgeOwner {
  fn deref_mut(&mut self) -> &mut Self::Target {
    self.0.as_mut().expect("native bridge owner present")
  }
}

impl Drop for NativeBridgeOwner {
  fn drop(&mut self) {
    if let Some(bridge) = self.0.take() {
      if bridge.has_uncertain_work() {
        // The native test must not drop a submitted owner after an uncertain
        // fence/transition failure while reporting the test error.
        let _leaked: &'static mut Dx12Bridge = Box::leak(Box::new(bridge));
      }
    }
  }
}

fn stage<T>(label: &str, result: Result<T>) -> Result<T> {
  result.map_err(|error| {
    eprintln!(
      "DX12_GATE stage={label} hresult=0x{:08X} error={error:?}",
      error.code().0 as u32
    );
    Error::new(error.code(), format!("{label}: {error:?}"))
  })
}

fn adapter_description(adapter: &IDXGIAdapter1) -> Result<windows::Win32::Graphics::Dxgi::DXGI_ADAPTER_DESC1> {
  stage("adapter description", unsafe { adapter.GetDesc1() })
}

fn adapter_name(desc: &windows::Win32::Graphics::Dxgi::DXGI_ADAPTER_DESC1) -> String {
  String::from_utf16_lossy(&desc.Description)
    .trim_end_matches('\0')
    .to_owned()
}

fn log_adapter(kind: &str, index: u32, desc: &windows::Win32::Graphics::Dxgi::DXGI_ADAPTER_DESC1) {
  eprintln!(
    "DX12_GATE adapter kind={kind} index={index} description={:?} vendor_id=0x{:04X} device_id=0x{:04X} luid_high=0x{:08X} luid_low=0x{:08X} flags=0x{:08X}",
    adapter_name(desc),
    desc.VendorId,
    desc.DeviceId,
    desc.AdapterLuid.HighPart as u32,
    desc.AdapterLuid.LowPart,
    desc.Flags
  );
}

fn select_hardware_adapter(factory: &IDXGIFactory4) -> Result<IDXGIAdapter1> {
  let mut index = 0;
  loop {
    let adapter = match unsafe { factory.EnumAdapters1(index) } {
      Ok(adapter) => adapter,
      Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
      Err(error) => return stage("hardware adapter enumeration", Err(error))
    };
    let desc = adapter_description(&adapter)?;
    log_adapter("enumerated", index, &desc);
    if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
      eprintln!(
        "DX12_GATE selected hardware adapter index={} description={:?} vendor_id=0x{:04X} device_id=0x{:04X} luid_high=0x{:08X} luid_low=0x{:08X}",
        index,
        adapter_name(&desc),
        desc.VendorId,
        desc.DeviceId,
        desc.AdapterLuid.HighPart as u32,
        desc.AdapterLuid.LowPart
      );
      return Ok(adapter);
    }
    index += 1;
  }
  Err(Error::new(
    HRESULT(0x80004005u32 as i32),
    "hardware adapter selection: no nonsoftware adapter was enumerated"
  ))
}

fn egui_output(context: &Context, shape: TextureShape, color: Color32) -> egui_directx11::RendererOutput {
  let screen_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(shape.width as f32, shape.height as f32));
  let input = RawInput {
    screen_rect: Some(screen_rect),
    viewports: [(
      ViewportId::ROOT,
      ViewportInfo {
        native_pixels_per_point: Some(1.0),
        inner_rect: Some(screen_rect),
        outer_rect: Some(screen_rect),
        ..Default::default()
      }
    )]
    .into_iter()
    .collect(),
    ..Default::default()
  };
  context.begin_pass(input);
  context.layer_painter(egui::LayerId::background()).rect_filled(
    Rect::from_min_size(Pos2::new(8.0, 8.0), Vec2::new(28.0, 20.0)),
    0.0,
    color
  );
  egui::Area::new("dx12-gate".into())
    .fixed_pos(Pos2::new(2.0, 30.0))
    .show(context, |ui| ui.label("DX12 gate"));
  let (output, _, _) = egui_directx11::split_output(context.end_pass());
  assert!(!output.shapes.is_empty(), "DX12_GATE egui output submitted no shapes");
  output
}

fn readback(bridge: &mut Dx12Bridge, target: &WrappedTarget) -> Result<Vec<u8>> {
  let source_desc = unsafe { target.resource.GetDesc() };
  let mut footprint = Default::default();
  let mut rows = 0;
  let mut row_size = 0;
  let mut total_size = 0;
  unsafe {
    bridge.device.GetCopyableFootprints(
      &source_desc,
      0,
      1,
      0,
      Some(&mut footprint as *mut _),
      Some(&mut rows as *mut _),
      Some(&mut row_size as *mut _),
      Some(&mut total_size as *mut _)
    );
  }
  let heap = D3D12_HEAP_PROPERTIES {
    Type: D3D12_HEAP_TYPE_READBACK,
    CreationNodeMask: 1,
    VisibleNodeMask: 1,
    ..Default::default()
  };
  let desc = D3D12_RESOURCE_DESC {
    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
    Width: total_size,
    Height: 1,
    DepthOrArraySize: 1,
    MipLevels: 1,
    SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
    Flags: D3D12_RESOURCE_FLAG_NONE,
    ..Default::default()
  };
  let mut readback = None;
  stage("readback resource creation", unsafe {
    bridge.device.CreateCommittedResource::<ID3D12Resource>(
      &heap,
      D3D12_HEAP_FLAG_NONE,
      &desc,
      D3D12_RESOURCE_STATE_COPY_DEST,
      None,
      &mut readback
    )
  })?;
  let readback = readback.ok_or_else(|| {
    Error::new(
      HRESULT(0x80004003u32 as i32),
      "readback resource creation: D3D12 returned no resource"
    )
  })?;
  let mut src = D3D12_TEXTURE_COPY_LOCATION {
    pResource: ManuallyDrop::new(Some(target.resource.clone())),
    Type: windows::Win32::Graphics::Direct3D12::D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 }
  };
  let mut dst = D3D12_TEXTURE_COPY_LOCATION {
    pResource: ManuallyDrop::new(Some(readback.clone())),
    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
      PlacedFootprint: footprint
    }
  };
  let copy_result = bridge.execute_copy_for_test(&src, &dst);
  unsafe {
    ManuallyDrop::drop(&mut src.pResource);
    ManuallyDrop::drop(&mut dst.pResource);
  }
  stage("readback copy submission", copy_result)?;
  let range = windows::Win32::Graphics::Direct3D12::D3D12_RANGE {
    Begin: 0,
    End: total_size as usize
  };
  let mut mapped = ptr::null_mut();
  stage("readback map", unsafe {
    readback.Map(0, Some(&range as *const _), Some(&mut mapped as *mut _))
  })?;
  let mut bytes = vec![0; (target.shape.width * target.shape.height * 4) as usize];
  let pitch = footprint.Footprint.RowPitch as usize;
  let row_bytes = (target.shape.width * 4) as usize;
  for y in 0..target.shape.height as usize {
    let source = unsafe {
      slice::from_raw_parts(
        (mapped as *const u8).add(footprint.Offset as usize + y * pitch),
        row_bytes
      )
    };
    bytes[y * row_bytes..(y + 1) * row_bytes].copy_from_slice(source);
  }
  unsafe {
    readback.Unmap(0, Some(&range as *const _));
  }
  assert_eq!(rows, target.shape.height);
  assert_eq!(row_size, row_bytes as u64);
  Ok(bytes)
}

fn pixel(bytes: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
  let index = ((y * width + x) * 4) as usize;
  bytes[index..index + 4].try_into().expect("pixel is four bytes")
}

fn caller_target_resource(bridge: &Dx12Bridge, shape: TextureShape) -> Result<ID3D12Resource> {
  let heap = D3D12_HEAP_PROPERTIES {
    Type: D3D12_HEAP_TYPE_DEFAULT,
    CreationNodeMask: 1,
    VisibleNodeMask: 1,
    ..Default::default()
  };
  let desc = D3D12_RESOURCE_DESC {
    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
    Width: shape.width as u64,
    Height: shape.height,
    DepthOrArraySize: 1,
    MipLevels: 1,
    Format: shape.format,
    SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
    Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
    ..Default::default()
  };
  let mut resource = None;
  stage("caller target resource creation", unsafe {
    bridge.device.CreateCommittedResource::<ID3D12Resource>(
      &heap,
      D3D12_HEAP_FLAG_NONE,
      &desc,
      D3D12_RESOURCE_STATE_RENDER_TARGET,
      None,
      &mut resource
    )
  })?;
  resource.ok_or_else(|| {
    Error::new(
      HRESULT(0x80004003u32 as i32),
      "caller target resource creation: D3D12 returned no resource"
    )
  })
}

fn run_egui_wrapped_texture_readback(adapter: IDXGIAdapter1, adapter_kind: &str) -> Result<()> {
  let adapter_desc = adapter_description(&adapter)?;
  log_adapter(adapter_kind, 0, &adapter_desc);
  let mut device = None;
  stage("D3D12 device creation", unsafe {
    D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)?;
    Ok(())
  })?;
  let device: ID3D12Device = device.ok_or_else(|| {
    Error::new(
      HRESULT(0x80004003u32 as i32),
      "D3D12 device creation: D3D12 returned no device"
    )
  })?;
  let queue_desc = D3D12_COMMAND_QUEUE_DESC {
    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
    ..Default::default()
  };
  let queue: ID3D12CommandQueue = stage("D3D12 direct queue creation", unsafe {
    device.CreateCommandQueue(&queue_desc)
  })?;
  let mut bridge = NativeBridgeOwner::new(stage("bridge creation", Dx12Bridge::new(device, queue))?);
  let shape = TextureShape {
    width: 73,
    height: 41,
    format: DXGI_FORMAT_R8G8B8A8_UNORM
  };
  eprintln!("DX12_GATE dimensions={}x{}", shape.width, shape.height);
  let caller_resource = stage("caller target resource", caller_target_resource(&bridge, shape))?;
  let mut target = stage("wrap", bridge.wrap_target(caller_resource, shape))?;
  let egui = Context::default();

  let fence = stage("clear", bridge.clear_target(&target, [0.06, 0.08, 0.12, 1.0]))?;
  eprintln!("DX12_GATE fence={} baseline", fence);
  stage(
    "egui render",
    bridge.render(
      &target,
      &egui,
      egui_output(&egui, shape, Color32::from_rgb(230, 40, 60)),
      1.0
    )
  )?;
  let fence = stage("egui render completion", bridge.wait_for_gpu())?;
  let first = stage("copy/readback", readback(&mut bridge, &target))?;
  let drawn = pixel(&first, shape.width, 20, 18);
  let background = pixel(&first, shape.width, 60, 35);
  eprintln!(
    "DX12_GATE fence={} pixels=drawn:{drawn:?},background:{background:?}",
    fence
  );
  assert!(
    drawn[0] > 180 && drawn[1] < 100,
    "egui rectangle was not rendered: {drawn:?}"
  );
  assert!(
    background[0] < 60 && background[1] < 70 && background[2] < 90,
    "clear background was not preserved: {background:?}"
  );

  stage("clear repeated", bridge.clear_target(&target, [0.06, 0.08, 0.12, 1.0]))?;
  stage(
    "egui render repeated",
    bridge.render(
      &target,
      &egui,
      egui_output(&egui, shape, Color32::from_rgb(30, 210, 70)),
      1.0
    )
  )?;
  let fence = stage("egui repeated render completion", bridge.wait_for_gpu())?;
  let second = stage("copy/readback repeated", readback(&mut bridge, &target))?;
  let second_pixel = pixel(&second, shape.width, 20, 18);
  eprintln!("DX12_GATE fence={} second_pixel={second_pixel:?}", fence);
  assert!(
    second_pixel[1] > 150 && second_pixel[0] < 100,
    "second egui frame did not change the wrapped target: {second_pixel:?}"
  );

  let drain_fence = stage("recreate drain", bridge.wait_for_gpu())?;
  eprintln!("DX12_GATE fence={} drain before recreate", drain_fence);
  drop(target);
  let shape = TextureShape {
    width: 41,
    height: 29,
    format: DXGI_FORMAT_R8G8B8A8_UNORM
  };
  eprintln!("DX12_GATE dimensions={}x{} recreated", shape.width, shape.height);
  let caller_resource = stage(
    "recreated caller target resource",
    caller_target_resource(&bridge, shape)
  )?;
  let target = stage("recreated wrap", bridge.wrap_target(caller_resource, shape))?;
  let recreated_egui = Context::default();
  stage("recreated clear", bridge.clear_target(&target, [0.02, 0.12, 0.04, 1.0]))?;
  stage(
    "recreated egui render",
    bridge.render(
      &target,
      &recreated_egui,
      egui_output(&recreated_egui, shape, Color32::from_rgb(40, 80, 230)),
      1.0
    )
  )?;
  let fence = stage("recreated render completion", bridge.wait_for_gpu())?;
  let recreated = stage("recreated copy/readback", readback(&mut bridge, &target))?;
  let recreated_pixel = pixel(&recreated, shape.width, 20, 18);
  eprintln!("DX12_GATE fence={} recreated_pixel={recreated_pixel:?}", fence);
  assert!(
    recreated_pixel[2] > 150 && recreated_pixel[0] < 100,
    "recreated target did not render: {recreated_pixel:?}"
  );
  eprintln!("DX12_GATE completed test body");
  Ok(())
}

#[test]
fn warp_egui_wrapped_texture_readback() -> Result<()> {
  eprintln!("DX12_GATE entered WARP test body");
  let factory: IDXGIFactory4 = stage("factory creation", unsafe {
    CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))
  })?;
  let adapter: IDXGIAdapter1 = stage("WARP adapter selection", unsafe { factory.EnumWarpAdapter() })?;
  let desc = adapter_description(&adapter)?;
  log_adapter("warp-selected", 0, &desc);
  if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
    panic!(
      "DX12_GATE stage=WARP software identity hresult=0x80070057: EnumWarpAdapter returned nonsoftware adapter {:?}",
      adapter_name(&desc)
    );
  }
  run_egui_wrapped_texture_readback(adapter, "warp")
}

#[test]
fn hardware_egui_wrapped_texture_readback() -> Result<()> {
  eprintln!("DX12_GATE entered hardware test body");
  let factory: IDXGIFactory4 = stage("factory creation", unsafe {
    CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))
  })?;
  let adapter = select_hardware_adapter(&factory)?;
  run_egui_wrapped_texture_readback(adapter, "hardware")
}
