//! Native D3D12 backend for the ordinary runner.
//!
//! This is deliberately separate from the fixture host.  It owns its own
//! window, swap chain, geometry, shaders, depth buffer, and fence, and never
//! uses the fixture registration/query ABI.

use std::{
  ffi::{OsStr, c_void},
  mem::{self, ManuallyDrop},
  os::windows::ffi::OsStrExt,
  ptr, slice,
  time::{Duration, Instant}
};

use windows::{
  Win32::{
    Foundation::{CloseHandle, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::{
      Direct3D::{D3D_FEATURE_LEVEL_11_0, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, Fxc::D3DCompile, ID3DBlob},
      Direct3D12::*,
      Dxgi::{
        Common::{
          DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_D24_UNORM_S8_UINT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R32_UINT,
          DXGI_FORMAT_R32G32B32_FLOAT, DXGI_SAMPLE_DESC
        },
        CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, DXGI_SCALING_STRETCH,
        DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
        IDXGIAdapter1, IDXGIFactory4, IDXGISwapChain3
      }
    },
    System::{
      LibraryLoader::GetModuleHandleW,
      Threading::{CreateEventW, Sleep, WaitForSingleObject}
    },
    UI::WindowsAndMessaging::{
      AdjustWindowRectEx, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
      GetClientRect, IsIconic, IsWindow, MSG, PM_REMOVE, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassExW,
      ShowWindow, TranslateMessage, WM_CLOSE, WM_DESTROY, WM_QUIT, WNDCLASSEXW, WS_OVERLAPPEDWINDOW
    }
  },
  core::{BOOL, Error as WindowsError, Interface, PCSTR, PCWSTR, w}
};

use crate::{app::RunSummary, cli::Options, framework::Framework, scene};

const FRAME_COUNT: usize = 2;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const WAIT_FAILED: u32 = u32::MAX;
const FENCE_WAIT_TIMEOUT_MS: u32 = 5_000;
const VERTEX_STRIDE: u32 = mem::size_of::<Vertex>() as u32;
const CLEAR: [f32; 4] = scene::CLEAR_COLOR;

const VERTEX_SHADER: &[u8] = br#"
cbuffer Transform : register(b0) {
  float4x4 mvp;
};
struct VSIn {
  float3 position : POSITION;
  float3 color : COLOR;
};
struct VSOut {
  float4 position : SV_POSITION;
  float3 color : COLOR;
};
VSOut main(VSIn input) {
  VSOut output;
  output.position = mul(mvp, float4(input.position, 1.0));
  output.color = input.color;
  return output;
}
"#;

const PIXEL_SHADER: &[u8] = br#"
struct PSIn {
  float4 position : SV_POSITION;
  float3 color : COLOR;
};
float4 main(PSIn input) : SV_TARGET {
  return float4(input.color, 1.0);
}
"#;

#[derive(Debug)]
pub struct Dx12Error(pub String);

impl std::fmt::Display for Dx12Error {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&self.0)
  }
}

impl std::error::Error for Dx12Error {}

type Result<T> = std::result::Result<T, Dx12Error>;

fn windows_failure(stage: &str, error: WindowsError) -> Dx12Error {
  Dx12Error(format!(
    "{stage} failed HRESULT=0x{:08X}: {error:?}",
    error.code().0 as u32
  ))
}

fn windows_call<T>(stage: &str, result: std::result::Result<T, WindowsError>) -> Result<T> {
  result.map_err(|error| windows_failure(stage, error))
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Vertex {
  position: [f32; 3],
  color: [f32; 3]
}

#[derive(Clone, Copy)]
struct Mat4([f32; 16]);

fn matrix_mul(left: Mat4, right: Mat4) -> Mat4 {
  let mut result = [0.0; 16];
  for column in 0..4 {
    for row in 0..4 {
      result[column * 4 + row] = (0..4)
        .map(|index| left.0[index * 4 + row] * right.0[column * 4 + index])
        .sum();
    }
  }
  Mat4(result)
}

fn rotation_x(radians: f32) -> Mat4 {
  let (sin, cos) = radians.sin_cos();
  Mat4([
    1.0, 0.0, 0.0, 0.0, 0.0, cos, sin, 0.0, 0.0, -sin, cos, 0.0, 0.0, 0.0, 0.0, 1.0
  ])
}

fn rotation_y(radians: f32) -> Mat4 {
  let (sin, cos) = radians.sin_cos();
  Mat4([
    cos, 0.0, -sin, 0.0, 0.0, 1.0, 0.0, 0.0, sin, 0.0, cos, 0.0, 0.0, 0.0, 0.0, 1.0
  ])
}

fn dot(left: [f32; 3], right: [f32; 3]) -> f32 {
  left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn cross(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
  [
    left[1] * right[2] - left[2] * right[1],
    left[2] * right[0] - left[0] * right[2],
    left[0] * right[1] - left[1] * right[0]
  ]
}

fn normalize(value: [f32; 3]) -> [f32; 3] {
  let length = dot(value, value).sqrt();
  [value[0] / length, value[1] / length, value[2] / length]
}

fn sub(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
  [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

fn view_matrix(pose: scene::Pose) -> Mat4 {
  let backward = normalize(sub(pose.eye, pose.target));
  let right = normalize(cross(pose.up, backward));
  let up = cross(backward, right);
  Mat4([
    right[0],
    up[0],
    backward[0],
    0.0,
    right[1],
    up[1],
    backward[1],
    0.0,
    right[2],
    up[2],
    backward[2],
    0.0,
    -dot(right, pose.eye),
    -dot(up, pose.eye),
    -dot(backward, pose.eye),
    1.0
  ])
}

fn projection_matrix(fov_degrees: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
  let y = 1.0 / (fov_degrees.to_radians() * 0.5).tan();
  let x = y / aspect;
  Mat4([
    x,
    0.0,
    0.0,
    0.0,
    0.0,
    y,
    0.0,
    0.0,
    0.0,
    0.0,
    far / (near - far),
    -1.0,
    0.0,
    0.0,
    near * far / (near - far),
    0.0
  ])
}

fn scene_geometry() -> (Vec<Vertex>, Vec<u32>) {
  let mut vertices = Vec::with_capacity(scene::FACES.len() * 4);
  let mut indices = Vec::with_capacity(scene::FACES.len() * 6);
  for face in scene::FACES {
    let base = vertices.len() as u32;
    for position in face.vertices {
      vertices.push(Vertex {
        position,
        color: face.color
      });
    }
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
  }
  (vertices, indices)
}

fn normalized_node_mask(mask: u32) -> u32 {
  if mask == 0 { 1 } else { mask }
}

fn create_window(width: u32, height: u32) -> Result<HWND> {
  let instance = windows_call("startup.GetModuleHandleW", unsafe { GetModuleHandleW(None) })?;
  let class = w!("AndromedaRunnerDx12");
  let class_info = WNDCLASSEXW {
    cbSize: mem::size_of::<WNDCLASSEXW>() as u32,
    style: CS_HREDRAW | CS_VREDRAW,
    lpfnWndProc: Some(window_proc),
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
    return Err(Dx12Error(String::from("RegisterClassExW returned zero")));
  }
  let title = scene::WINDOW_TITLE.replace("(D3D11)", "(D3D12)");
  let title: Vec<u16> = OsStr::new(&title).encode_wide().chain(std::iter::once(0)).collect();
  let mut window_rect = windows::Win32::Foundation::RECT {
    left: 0,
    top: 0,
    right: width as i32,
    bottom: height as i32
  };
  windows_call("startup.AdjustWindowRectEx", unsafe {
    AdjustWindowRectEx(&mut window_rect, WS_OVERLAPPEDWINDOW, false, Default::default())
  })?;
  let outer_width = window_rect.right - window_rect.left;
  let outer_height = window_rect.bottom - window_rect.top;
  let hwnd = windows_call("startup.CreateWindowExW", unsafe {
    CreateWindowExW(
      Default::default(),
      class,
      PCWSTR::from_raw(title.as_ptr()),
      WS_OVERLAPPEDWINDOW,
      0,
      0,
      outer_width,
      outer_height,
      None,
      None,
      Some(HINSTANCE(instance.0)),
      None
    )
  })?;
  unsafe {
    let _ = ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SW_SHOW);
  }
  Ok(hwnd)
}

extern "system" fn window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
  if message == WM_CLOSE {
    eprintln!("[dx12] WM_CLOSE received; DefWindowProcW will destroy HWND={hwnd:?}");
  }
  if message == WM_DESTROY {
    eprintln!("[dx12] WM_DESTROY received for HWND={hwnd:?}; posting WM_QUIT");
    unsafe { PostQuitMessage(0) };
    return LRESULT(0);
  }
  unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

fn select_adapter(factory: &IDXGIFactory4) -> Result<IDXGIAdapter1> {
  let mut index = 0;
  loop {
    let adapter = match unsafe { factory.EnumAdapters1(index) } {
      Ok(adapter) => adapter,
      Err(error) if error.code().0 as u32 == 0x887A0002 => break,
      Err(error) => return Err(windows_failure("startup.EnumAdapters1", error))
    };
    let desc = windows_call("startup.IDXGIAdapter1.GetDesc1", unsafe { adapter.GetDesc1() })?;
    if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
      return Ok(adapter);
    }
    index += 1;
  }
  Err(Dx12Error(String::from("no hardware D3D12 adapter available")))
}

fn resource_desc_buffer(size: usize) -> D3D12_RESOURCE_DESC {
  D3D12_RESOURCE_DESC {
    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
    Width: size as u64,
    Height: 1,
    DepthOrArraySize: 1,
    MipLevels: 1,
    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
    ..Default::default()
  }
}

fn upload_buffer<T: Copy>(
  device: &ID3D12Device,
  values: &[T],
  node_mask: u32,
  label: &str
) -> Result<(ID3D12Resource, u32)> {
  let size = mem::size_of_val(values);
  let heap = D3D12_HEAP_PROPERTIES {
    Type: D3D12_HEAP_TYPE_UPLOAD,
    CreationNodeMask: node_mask,
    VisibleNodeMask: node_mask,
    ..Default::default()
  };
  let desc = resource_desc_buffer(size);
  let mut resource = None;
  let resource_stage = format!("startup.{label}.CreateCommittedResource");
  windows_call(&resource_stage, unsafe {
    device.CreateCommittedResource::<ID3D12Resource>(
      &heap,
      D3D12_HEAP_FLAG_NONE,
      &desc,
      D3D12_RESOURCE_STATE_GENERIC_READ,
      None,
      &mut resource
    )
  })?;
  let resource = resource.ok_or_else(|| Dx12Error(String::from("upload buffer creation returned null")))?;
  let mut mapped = ptr::null_mut();
  let map_stage = format!("startup.{label}.Map");
  windows_call(&map_stage, unsafe { resource.Map(0, None, Some(&mut mapped)) })?;
  unsafe {
    ptr::copy_nonoverlapping(values.as_ptr() as *const u8, mapped as *mut u8, size);
    resource.Unmap(0, None);
  }
  Ok((resource, size as u32))
}

fn compile_shader(source: &[u8], entry: &[u8], target: &[u8], label: &str) -> Result<ID3DBlob> {
  let mut code: Option<ID3DBlob> = None;
  let mut errors: Option<ID3DBlob> = None;
  let result = unsafe {
    D3DCompile(
      source.as_ptr() as *const c_void,
      source.len(),
      PCSTR(b"andromeda-runner-dx12.hlsl\0".as_ptr()),
      None,
      None::<&windows::Win32::Graphics::Direct3D::ID3DInclude>,
      PCSTR(entry.as_ptr()),
      PCSTR(target.as_ptr()),
      0,
      0,
      &mut code,
      Some(&mut errors as *mut _)
    )
  };
  if let Err(error) = result {
    let detail = errors
      .as_ref()
      .map(|blob| unsafe {
        String::from_utf8_lossy(slice::from_raw_parts(
          blob.GetBufferPointer() as *const u8,
          blob.GetBufferSize()
        ))
        .into_owned()
      })
      .unwrap_or_default();
    return Err(Dx12Error(format!(
      "startup.{label}.D3DCompile failed HRESULT=0x{:08X}: {error:?} {detail}",
      error.code().0 as u32
    )));
  }
  code.ok_or_else(|| Dx12Error(String::from("D3DCompile returned no shader bytecode")))
}

fn make_root_signature(device: &ID3D12Device) -> Result<ID3D12RootSignature> {
  let parameter = D3D12_ROOT_PARAMETER {
    ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
    Anonymous: D3D12_ROOT_PARAMETER_0 {
      Constants: D3D12_ROOT_CONSTANTS {
        ShaderRegister: 0,
        RegisterSpace: 0,
        Num32BitValues: 16
      }
    },
    ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL
  };
  let desc = D3D12_ROOT_SIGNATURE_DESC {
    NumParameters: 1,
    pParameters: &parameter,
    NumStaticSamplers: 0,
    pStaticSamplers: ptr::null(),
    Flags: D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT
  };
  let mut blob = None;
  let mut errors = None;
  windows_call("startup.D3D12SerializeRootSignature", unsafe {
    D3D12SerializeRootSignature(
      &desc,
      D3D_ROOT_SIGNATURE_VERSION_1,
      &mut blob,
      Some(&mut errors as *mut _)
    )
  })?;
  let blob = blob.ok_or_else(|| Dx12Error(String::from("root signature serialization returned no blob")))?;
  let bytes = unsafe { slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize()) };
  windows_call("startup.CreateRootSignature", unsafe {
    device.CreateRootSignature::<ID3D12RootSignature>(0, bytes)
  })
}

fn make_pipeline(device: &ID3D12Device, root: &ID3D12RootSignature) -> Result<ID3D12PipelineState> {
  let vertex_shader = compile_shader(VERTEX_SHADER, b"main\0", b"vs_5_0\0", "vertex_shader")?;
  let pixel_shader = compile_shader(PIXEL_SHADER, b"main\0", b"ps_5_0\0", "pixel_shader")?;
  let input = [
    D3D12_INPUT_ELEMENT_DESC {
      SemanticName: PCSTR(b"POSITION\0".as_ptr()),
      SemanticIndex: 0,
      Format: DXGI_FORMAT_R32G32B32_FLOAT,
      InputSlot: 0,
      AlignedByteOffset: 0,
      InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
      InstanceDataStepRate: 0
    },
    D3D12_INPUT_ELEMENT_DESC {
      SemanticName: PCSTR(b"COLOR\0".as_ptr()),
      SemanticIndex: 0,
      Format: DXGI_FORMAT_R32G32B32_FLOAT,
      InputSlot: 0,
      AlignedByteOffset: 12,
      InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA,
      InstanceDataStepRate: 0
    }
  ];
  let mut rasterizer = D3D12_RASTERIZER_DESC::default();
  rasterizer.FillMode = D3D12_FILL_MODE_SOLID;
  rasterizer.CullMode = D3D12_CULL_MODE_BACK;
  rasterizer.FrontCounterClockwise = BOOL(1);
  rasterizer.DepthClipEnable = BOOL(1);
  let mut depth = D3D12_DEPTH_STENCIL_DESC::default();
  depth.DepthEnable = BOOL(1);
  depth.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ALL;
  depth.DepthFunc = D3D12_COMPARISON_FUNC_LESS_EQUAL;
  depth.StencilReadMask = D3D12_DEFAULT_STENCIL_READ_MASK as u8;
  depth.StencilWriteMask = D3D12_DEFAULT_STENCIL_WRITE_MASK as u8;
  let stencil = D3D12_DEPTH_STENCILOP_DESC {
    StencilFailOp: D3D12_STENCIL_OP_KEEP,
    StencilDepthFailOp: D3D12_STENCIL_OP_KEEP,
    StencilPassOp: D3D12_STENCIL_OP_KEEP,
    StencilFunc: D3D12_COMPARISON_FUNC_ALWAYS
  };
  depth.FrontFace = stencil;
  depth.BackFace = stencil;
  let mut blend = D3D12_BLEND_DESC::default();
  for target in &mut blend.RenderTarget {
    target.SrcBlend = D3D12_BLEND_ONE;
    target.DestBlend = D3D12_BLEND_ZERO;
    target.BlendOp = D3D12_BLEND_OP_ADD;
    target.SrcBlendAlpha = D3D12_BLEND_ONE;
    target.DestBlendAlpha = D3D12_BLEND_ZERO;
    target.BlendOpAlpha = D3D12_BLEND_OP_ADD;
    target.RenderTargetWriteMask = D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8;
  }
  let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC::default();
  desc.pRootSignature = ManuallyDrop::new(Some(root.clone()));
  desc.VS = D3D12_SHADER_BYTECODE {
    pShaderBytecode: unsafe { vertex_shader.GetBufferPointer() },
    BytecodeLength: unsafe { vertex_shader.GetBufferSize() }
  };
  desc.PS = D3D12_SHADER_BYTECODE {
    pShaderBytecode: unsafe { pixel_shader.GetBufferPointer() },
    BytecodeLength: unsafe { pixel_shader.GetBufferSize() }
  };
  desc.BlendState = blend;
  desc.SampleMask = D3D12_DEFAULT_SAMPLE_MASK;
  desc.RasterizerState = rasterizer;
  desc.DepthStencilState = depth;
  desc.InputLayout = D3D12_INPUT_LAYOUT_DESC {
    pInputElementDescs: input.as_ptr(),
    NumElements: input.len() as u32
  };
  desc.PrimitiveTopologyType = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
  desc.NumRenderTargets = 1;
  desc.RTVFormats[0] = DXGI_FORMAT_R8G8B8A8_UNORM;
  desc.DSVFormat = DXGI_FORMAT_D24_UNORM_S8_UINT;
  desc.SampleDesc = DXGI_SAMPLE_DESC { Count: 1, Quality: 0 };
  let result = windows_call("startup.CreateGraphicsPipelineState", unsafe {
    device.CreateGraphicsPipelineState(&desc)
  });
  unsafe {
    ManuallyDrop::drop(&mut desc.pRootSignature);
  }
  result
}

struct RendererInner {
  window: HWND,
  device: ID3D12Device,
  queue: ID3D12CommandQueue,
  swapchain: IDXGISwapChain3,
  width: u32,
  height: u32,
  minimized: bool,
  frame_index: usize,
  last_rendered_index: usize,
  draw_count: u64,
  rtv_heap: ID3D12DescriptorHeap,
  rtvs: Vec<D3D12_CPU_DESCRIPTOR_HANDLE>,
  targets: Vec<ID3D12Resource>,
  dsv_heap: ID3D12DescriptorHeap,
  dsv: D3D12_CPU_DESCRIPTOR_HANDLE,
  depth: Option<ID3D12Resource>,
  allocator: ID3D12CommandAllocator,
  list: ID3D12GraphicsCommandList,
  fence: ID3D12Fence,
  event: HANDLE,
  next_fence: u64,
  pending_resources: Vec<ID3D12Resource>,
  window_destroyed: bool,
  #[cfg(test)]
  client_rect_queries: u32,
  #[cfg(test)]
  destroy_window_calls: u32,
  root: ID3D12RootSignature,
  pipeline: ID3D12PipelineState,
  _vertex: ID3D12Resource,
  vertex_view: D3D12_VERTEX_BUFFER_VIEW,
  _index: ID3D12Resource,
  index_view: D3D12_INDEX_BUFFER_VIEW,
  index_count: u32,
  node_mask: u32,
  elapsed_seconds: f64,
  last_tick: Instant
}

impl RendererInner {
  fn new(width: u32, height: u32) -> Result<Self> {
    let window = create_window(width, height)?;
    match Self::new_with_window(window, width, height) {
      Ok(inner) => Ok(inner),
      Err(error) => {
        unsafe {
          let _ = DestroyWindow(window);
        }
        Err(error)
      }
    }
  }

  fn new_with_window(window: HWND, width: u32, height: u32) -> Result<Self> {
    let factory: IDXGIFactory4 = windows_call("startup.CreateDXGIFactory2", unsafe {
      CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0))
    })?;
    let adapter = select_adapter(&factory)?;
    let mut device: Option<ID3D12Device> = None;
    windows_call("startup.D3D12CreateDevice", unsafe {
      D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)
    })?;
    let device = device.ok_or_else(|| Dx12Error(String::from("D3D12CreateDevice returned null")))?;
    let queue_desc = D3D12_COMMAND_QUEUE_DESC {
      Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
      Flags: D3D12_COMMAND_QUEUE_FLAG_NONE,
      NodeMask: 0,
      ..Default::default()
    };
    let queue: ID3D12CommandQueue = windows_call("startup.ID3D12Device.CreateCommandQueue", unsafe {
      device.CreateCommandQueue(&queue_desc)
    })?;
    let actual_queue_desc = unsafe { queue.GetDesc() };
    let node_mask = normalized_node_mask(actual_queue_desc.NodeMask);
    let swapchain_desc = DXGI_SWAP_CHAIN_DESC1 {
      Width: width,
      Height: height,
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
    let swapchain_base = windows_call("startup.CreateSwapChainForHwnd", unsafe {
      factory.CreateSwapChainForHwnd(&queue, window, &swapchain_desc, None, None)
    })?;
    let swapchain: IDXGISwapChain3 =
      windows_call("startup.IDXGISwapChain.cast<IDXGISwapChain3>", swapchain_base.cast())?;
    let allocator: ID3D12CommandAllocator = windows_call("startup.ID3D12Device.CreateCommandAllocator", unsafe {
      device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
    })?;
    let list: ID3D12GraphicsCommandList = windows_call("startup.ID3D12Device.CreateCommandList", unsafe {
      device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
    })?;
    windows_call("startup.ID3D12GraphicsCommandList.Close", unsafe { list.Close() })?;
    let fence: ID3D12Fence = windows_call("startup.ID3D12Device.CreateFence", unsafe {
      device.CreateFence(0, D3D12_FENCE_FLAG_NONE)
    })?;
    let event = windows_call("startup.CreateEventW", unsafe {
      CreateEventW(None, false, false, None)
    })?;
    let root = make_root_signature(&device)?;
    let pipeline = make_pipeline(&device, &root)?;
    let (vertices, indices) = scene_geometry();
    let (vertex, vertex_size) = upload_buffer(&device, &vertices, node_mask, "vertex_upload")?;
    let (index, index_size) = upload_buffer(&device, &indices, node_mask, "index_upload")?;
    let vertex_view = D3D12_VERTEX_BUFFER_VIEW {
      BufferLocation: unsafe { vertex.GetGPUVirtualAddress() },
      SizeInBytes: vertex_size,
      StrideInBytes: VERTEX_STRIDE
    };
    let index_view = D3D12_INDEX_BUFFER_VIEW {
      BufferLocation: unsafe { index.GetGPUVirtualAddress() },
      SizeInBytes: index_size,
      Format: DXGI_FORMAT_R32_UINT
    };
    let rtv_heap = create_descriptor_heap(
      &device,
      D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
      FRAME_COUNT as u32,
      node_mask,
      "startup.RTV"
    )?;
    let dsv_heap = create_descriptor_heap(&device, D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 1, node_mask, "startup.DSV")?;
    let (targets, rtvs) = create_render_targets(&device, &swapchain, &rtv_heap, "startup")?;
    let (depth, dsv) = create_depth(&device, &dsv_heap, width, height, node_mask, "startup.depth")?;
    Ok(Self {
      window,
      device,
      queue,
      swapchain,
      width,
      height,
      minimized: false,
      frame_index: 0,
      last_rendered_index: 0,
      draw_count: 0,
      rtv_heap,
      rtvs,
      targets,
      dsv_heap,
      dsv,
      depth: Some(depth),
      allocator,
      list,
      fence,
      event,
      next_fence: 0,
      pending_resources: Vec::new(),
      window_destroyed: false,
      #[cfg(test)]
      client_rect_queries: 0,
      #[cfg(test)]
      destroy_window_calls: 0,
      root,
      pipeline,
      _vertex: vertex,
      vertex_view,
      _index: index,
      index_view,
      index_count: indices.len() as u32,
      node_mask,
      elapsed_seconds: 0.0,
      last_tick: Instant::now()
    })
  }

  fn device_healthy(&self) -> Result<()> {
    windows_call("fence.ID3D12Device.GetDeviceRemovedReason", unsafe {
      self.device.GetDeviceRemovedReason()
    })
    .map_err(|error| Dx12Error(format!("D3D12 device removed: {error}")))
  }

  fn wait_for_fence(&mut self, value: u64) -> Result<()> {
    self.device_healthy()?;
    let completed = unsafe { self.fence.GetCompletedValue() };
    if completed == u64::MAX {
      return Err(Dx12Error(String::from(
        "D3D12 fence reported an invalid completion sentinel"
      )));
    }
    if completed >= value {
      self.device_healthy()?;
      return Ok(());
    }
    windows_call("fence.ID3D12Fence.SetEventOnCompletion", unsafe {
      self.fence.SetEventOnCompletion(value, self.event)
    })?;
    let result = unsafe { WaitForSingleObject(self.event, FENCE_WAIT_TIMEOUT_MS) }.0;
    if result == WAIT_TIMEOUT || result == WAIT_FAILED || result != WAIT_OBJECT_0 {
      return Err(Dx12Error(format!("D3D12 fence wait failed: {result}")));
    }
    let completed = unsafe { self.fence.GetCompletedValue() };
    if completed == u64::MAX {
      return Err(Dx12Error(String::from(
        "D3D12 fence reported an invalid completion sentinel"
      )));
    }
    if completed < value {
      return Err(Dx12Error(format!(
        "D3D12 fence completed {completed}, requested {value}"
      )));
    }
    self.device_healthy()
  }

  fn submit_and_wait(&mut self) -> Result<()> {
    windows_call("fence.ID3D12GraphicsCommandList.Close", unsafe { self.list.Close() })?;
    let value = self
      .next_fence
      .checked_add(1)
      .ok_or_else(|| Dx12Error(String::from("D3D12 fence value overflow")))?;
    let list: ID3D12CommandList = windows_call(
      "fence.ID3D12GraphicsCommandList.cast<ID3D12CommandList>",
      self.list.clone().cast()
    )?;
    let lists = [Some(list)];
    unsafe {
      self.queue.ExecuteCommandLists(&lists);
    }
    self.next_fence = value;
    windows_call("fence.ID3D12CommandQueue.Signal", unsafe {
      self.queue.Signal(&self.fence, value)
    })?;
    self.wait_for_fence(value)
  }

  fn transition(&self, resource: &ID3D12Resource, before: D3D12_RESOURCE_STATES, after: D3D12_RESOURCE_STATES) {
    let mut barrier = D3D12_RESOURCE_BARRIER {
      Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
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

  fn resize(&mut self, width: u32, height: u32) -> Result<()> {
    if width == 0 || height == 0 {
      self.minimized = true;
      return Ok(());
    }
    if self.width == width && self.height == height {
      self.minimized = false;
      return Ok(());
    }
    eprintln!("[dx12] resize {}x{} -> {}x{}", self.width, self.height, width, height);
    self.wait_for_fence(self.next_fence)?;
    self.targets.clear();
    self.depth = None;
    windows_call("resize.IDXGISwapChain.ResizeBuffers", unsafe {
      self.swapchain.ResizeBuffers(
        FRAME_COUNT as u32,
        width,
        height,
        DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_SWAP_CHAIN_FLAG(0)
      )
    })?;
    let (targets, rtvs) = create_render_targets(&self.device, &self.swapchain, &self.rtv_heap, "resize")?;
    let (depth, dsv) = create_depth(
      &self.device,
      &self.dsv_heap,
      width,
      height,
      self.node_mask,
      "resize.depth"
    )?;
    self.targets = targets;
    self.rtvs = rtvs;
    self.depth = Some(depth);
    self.dsv = dsv;
    self.width = width;
    self.height = height;
    self.frame_index = unsafe { self.swapchain.GetCurrentBackBufferIndex() } as usize;
    self.minimized = false;
    Ok(())
  }

  fn draw(&mut self, dt: f64) -> Result<bool> {
    if self.minimized || self.width == 0 || self.height == 0 {
      return Ok(false);
    }
    if !dt.is_finite() || dt < 0.0 {
      return Err(Dx12Error(String::from("invalid frame duration")));
    }
    self.elapsed_seconds += dt;
    self.device_healthy()?;
    windows_call("frame.ID3D12CommandAllocator.Reset", unsafe { self.allocator.Reset() })?;
    windows_call("frame.ID3D12GraphicsCommandList.Reset", unsafe {
      self.list.Reset(&self.allocator, Some(&self.pipeline))
    })?;
    let rendered_index = self.frame_index;
    let target = &self.targets[rendered_index];
    self.transition(target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET);
    let pose = scene::pose(self.elapsed_seconds);
    let world = matrix_mul(
      rotation_x(pose.rotation_degrees[0].to_radians()),
      rotation_y(pose.rotation_degrees[1].to_radians())
    );
    let view = view_matrix(pose);
    let projection = projection_matrix(pose.fov_degrees, self.width as f32 / self.height as f32, 0.1, 100.0);
    let mvp = matrix_mul(projection, matrix_mul(view, world));
    let viewport = D3D12_VIEWPORT {
      TopLeftX: 0.0,
      TopLeftY: 0.0,
      Width: self.width as f32,
      Height: self.height as f32,
      MinDepth: 0.0,
      MaxDepth: 1.0
    };
    let scissor = windows::Win32::Foundation::RECT {
      left: 0,
      top: 0,
      right: self.width as i32,
      bottom: self.height as i32
    };
    unsafe {
      self.list.RSSetViewports(std::slice::from_ref(&viewport));
      self.list.RSSetScissorRects(std::slice::from_ref(&scissor));
      self
        .list
        .OMSetRenderTargets(1, Some(&self.rtvs[rendered_index]), false, Some(&self.dsv));
      self.list.ClearRenderTargetView(self.rtvs[rendered_index], &CLEAR, None);
      self
        .list
        .ClearDepthStencilView(self.dsv, D3D12_CLEAR_FLAG_DEPTH, 1.0, 0, None);
      self.list.SetGraphicsRootSignature(&self.root);
      self
        .list
        .SetGraphicsRoot32BitConstants(0, 16, mvp.0.as_ptr() as *const c_void, 0);
      self.list.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
      self
        .list
        .IASetVertexBuffers(0, Some(std::slice::from_ref(&self.vertex_view)));
      self.list.IASetIndexBuffer(Some(&self.index_view));
      self.list.DrawIndexedInstanced(self.index_count, 1, 0, 0, 0);
    }
    self.transition(target, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT);
    self.submit_and_wait()?;
    self.last_rendered_index = rendered_index;
    self.draw_count = self.draw_count.saturating_add(1);
    Ok(true)
  }

  fn present(&mut self) -> Result<()> {
    let present = unsafe { self.swapchain.Present(0, DXGI_PRESENT(0)) };
    if !present.is_ok() {
      return Err(Dx12Error(format!("D3D12 Present failed: 0x{:08X}", present.0 as u32)));
    }
    self.frame_index = unsafe { self.swapchain.GetCurrentBackBufferIndex() } as usize;
    Ok(())
  }

  fn render(&mut self, dt: f64) -> Result<bool> {
    let drawn = self.draw(dt)?;
    if drawn {
      self.present()?;
    }
    Ok(drawn)
  }

  #[cfg(test)]
  fn readback_rgba(&mut self) -> Result<Vec<u8>> {
    self.wait_for_fence(self.next_fence)?;
    let target = self.targets[self.last_rendered_index].clone();
    let desc = unsafe { target.GetDesc() };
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
      return Err(Dx12Error(String::from("D3D12 readback footprint mismatch")));
    }
    let heap = D3D12_HEAP_PROPERTIES {
      Type: D3D12_HEAP_TYPE_READBACK,
      CreationNodeMask: self.node_mask,
      VisibleNodeMask: self.node_mask,
      ..Default::default()
    };
    let readback_desc = resource_desc_buffer(total_bytes as usize);
    let mut readback = None;
    windows_call("readback.CreateCommittedResource", unsafe {
      self.device.CreateCommittedResource::<ID3D12Resource>(
        &heap,
        D3D12_HEAP_FLAG_NONE,
        &readback_desc,
        D3D12_RESOURCE_STATE_COPY_DEST,
        None,
        &mut readback
      )
    })?;
    let readback = readback.ok_or_else(|| Dx12Error(String::from("D3D12 readback resource was null")))?;
    self.pending_resources.push(target.clone());
    self.pending_resources.push(readback.clone());
    windows_call("readback.ID3D12CommandAllocator.Reset", unsafe {
      self.allocator.Reset()
    })?;
    windows_call("readback.ID3D12GraphicsCommandList.Reset", unsafe {
      self.list.Reset(&self.allocator, None)
    })?;
    self.transition(&target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
    let mut source = D3D12_TEXTURE_COPY_LOCATION {
      pResource: ManuallyDrop::new(Some(target.clone())),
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
    self.transition(&target, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT);
    self.submit_and_wait()?;
    self.pending_resources.clear();
    let range = D3D12_RANGE {
      Begin: 0,
      End: total_bytes as usize
    };
    let mut mapped = ptr::null_mut();
    windows_call("readback.ID3D12Resource.Map", unsafe {
      readback.Map(0, Some(&range), Some(&mut mapped))
    })?;
    let mut pixels = vec![0u8; (self.width * self.height * 4) as usize];
    let pitch = footprint.Footprint.RowPitch as usize;
    for row in 0..self.height as usize {
      let source = unsafe { slice::from_raw_parts((mapped as *const u8).add(row * pitch), (self.width * 4) as usize) };
      let destination = &mut pixels[row * self.width as usize * 4..(row + 1) * self.width as usize * 4];
      destination.copy_from_slice(source);
    }
    unsafe {
      readback.Unmap(0, Some(&range));
    }
    Ok(pixels)
  }

  fn pump_messages(&mut self) -> Result<bool> {
    let mut message = MSG::default();
    while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
      if message.message == WM_QUIT {
        if !unsafe { IsWindow(Some(self.window)) }.as_bool() {
          self.window_destroyed = true;
        }
        return Ok(false);
      }
      unsafe {
        let _ = TranslateMessage(&message);
        DispatchMessageW(&message);
      }
    }
    if !unsafe { IsWindow(Some(self.window)) }.as_bool() {
      self.window_destroyed = true;
      eprintln!("[dx12] message pump observed destroyed HWND; skipping IsIconic/GetClientRect");
      return Ok(false);
    }
    if unsafe { IsIconic(self.window) }.as_bool() {
      self.minimized = true;
      return Ok(true);
    }
    let mut client = RECT::default();
    #[cfg(test)]
    {
      self.client_rect_queries = self.client_rect_queries.saturating_add(1);
    }
    windows_call("frame.GetClientRect", unsafe {
      GetClientRect(self.window, &mut client)
    })?;
    let width = (client.right - client.left).max(0) as u32;
    let height = (client.bottom - client.top).max(0) as u32;
    self.resize(width, height)?;
    Ok(true)
  }

  fn shutdown(&mut self) -> Result<()> {
    eprintln!(
      "[dx12] shutdown begin fence={} window_destroyed={}",
      self.next_fence, self.window_destroyed
    );
    self.wait_for_fence(self.next_fence)?;
    self.targets.clear();
    if !self.window_destroyed && !unsafe { IsWindow(Some(self.window)) }.as_bool() {
      self.window_destroyed = true;
      eprintln!("[dx12] shutdown found HWND already destroyed; skipping DestroyWindow");
    } else if !self.window_destroyed {
      #[cfg(test)]
      {
        self.destroy_window_calls = self.destroy_window_calls.saturating_add(1);
      }
      windows_call("shutdown.DestroyWindow", unsafe { DestroyWindow(self.window) })?;
      self.window_destroyed = true;
    }
    eprintln!(
      "[dx12] shutdown complete fence={} window_destroyed={}",
      self.next_fence, self.window_destroyed
    );
    Ok(())
  }
}

impl Drop for RendererInner {
  fn drop(&mut self) {
    unsafe {
      let _ = CloseHandle(self.event);
    }
  }
}

fn create_descriptor_heap(
  device: &ID3D12Device,
  ty: D3D12_DESCRIPTOR_HEAP_TYPE,
  count: u32,
  node_mask: u32,
  stage: &str
) -> Result<ID3D12DescriptorHeap> {
  let desc = D3D12_DESCRIPTOR_HEAP_DESC {
    Type: ty,
    NumDescriptors: count,
    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
    NodeMask: node_mask
  };
  windows_call(&format!("{stage}.CreateDescriptorHeap"), unsafe {
    device.CreateDescriptorHeap(&desc)
  })
}

fn create_render_targets(
  device: &ID3D12Device,
  swapchain: &IDXGISwapChain3,
  heap: &ID3D12DescriptorHeap,
  stage: &str
) -> Result<(Vec<ID3D12Resource>, Vec<D3D12_CPU_DESCRIPTOR_HANDLE>)> {
  let start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() };
  let increment = unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) } as usize;
  let mut targets = Vec::with_capacity(FRAME_COUNT);
  let mut rtvs = Vec::with_capacity(FRAME_COUNT);
  for index in 0..FRAME_COUNT {
    let target: ID3D12Resource = windows_call(&format!("{stage}.GetBuffer[{index}]"), unsafe {
      swapchain.GetBuffer(index as u32)
    })?;
    let rtv = D3D12_CPU_DESCRIPTOR_HANDLE {
      ptr: start.ptr + increment * index
    };
    unsafe {
      device.CreateRenderTargetView(&target, None, rtv);
    }
    targets.push(target);
    rtvs.push(rtv);
  }
  Ok((targets, rtvs))
}

fn create_depth(
  device: &ID3D12Device,
  heap: &ID3D12DescriptorHeap,
  width: u32,
  height: u32,
  node_mask: u32,
  stage: &str
) -> Result<(ID3D12Resource, D3D12_CPU_DESCRIPTOR_HANDLE)> {
  let properties = D3D12_HEAP_PROPERTIES {
    Type: D3D12_HEAP_TYPE_DEFAULT,
    CreationNodeMask: node_mask,
    VisibleNodeMask: node_mask,
    ..Default::default()
  };
  let desc = D3D12_RESOURCE_DESC {
    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
    Width: width as u64,
    Height: height,
    DepthOrArraySize: 1,
    MipLevels: 1,
    Format: DXGI_FORMAT_D24_UNORM_S8_UINT,
    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
    Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
    Flags: D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL,
    ..Default::default()
  };
  let clear = D3D12_CLEAR_VALUE {
    Format: DXGI_FORMAT_D24_UNORM_S8_UINT,
    Anonymous: D3D12_CLEAR_VALUE_0 {
      DepthStencil: D3D12_DEPTH_STENCIL_VALUE { Depth: 1.0, Stencil: 0 }
    }
  };
  let mut depth = None;
  windows_call(&format!("{stage}.CreateCommittedResource"), unsafe {
    device.CreateCommittedResource::<ID3D12Resource>(
      &properties,
      D3D12_HEAP_FLAG_NONE,
      &desc,
      D3D12_RESOURCE_STATE_DEPTH_WRITE,
      Some(&clear),
      &mut depth
    )
  })?;
  let depth = depth.ok_or_else(|| Dx12Error(String::from("depth resource creation returned null")))?;
  let dsv = unsafe { heap.GetCPUDescriptorHandleForHeapStart() };
  unsafe {
    device.CreateDepthStencilView(&depth, None, dsv);
  }
  Ok((depth, dsv))
}

pub fn run(options: Options, framework: Option<Framework>) -> Result<RunSummary> {
  let framework_loaded = framework.is_some();
  eprintln!(
    "[dx12] backend=D3D12 payload={}",
    if framework_loaded {
      "loaded"
    } else {
      "standalone (no payload loaded)"
    }
  );
  let mut renderer = Dx12Renderer::new(options.width, options.height)?;
  let result = renderer.run(options.frames, options.fixed_dt);
  let frames = match result {
    Ok(frames) => frames,
    Err(error) => return Err(error)
  };
  renderer.shutdown()?;
  drop(framework);
  Ok(RunSummary {
    backend: "D3D12",
    frames,
    framework_loaded,
    cleanup: true,
    returned: true
  })
}

struct Dx12Renderer {
  inner: Option<Box<RendererInner>>,
  uncertain: bool
}

impl Dx12Renderer {
  fn new(width: u32, height: u32) -> Result<Self> {
    Ok(Self {
      inner: Some(Box::new(RendererInner::new(width, height)?)),
      uncertain: false
    })
  }

  fn run(&mut self, frame_limit: Option<u32>, fixed_dt: Option<f64>) -> Result<u32> {
    let mut frames: u32 = 0;
    let mut minimized_since = None;
    loop {
      let inner = self
        .inner
        .as_mut()
        .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?;
      let continue_loop = match inner.pump_messages() {
        Ok(value) => value,
        Err(error) => {
          self.uncertain = true;
          return Err(error);
        }
      };
      if !continue_loop {
        break;
      }
      let dt = fixed_dt.unwrap_or_else(|| {
        let now = Instant::now();
        let delta = now.duration_since(inner.last_tick).as_secs_f64();
        inner.last_tick = now;
        delta
      });
      match inner.render(dt) {
        Ok(true) => {
          frames = frames.saturating_add(1);
          if frame_limit.is_some_and(|limit| frames >= limit) {
            break;
          }
        }
        Ok(false) => {
          if inner.minimized {
            let started = minimized_since.get_or_insert_with(Instant::now);
            if frame_limit.is_some() && started.elapsed() >= Duration::from_secs(5) {
              return Err(Dx12Error(String::from(
                "window remained minimized before requested frame count"
              )));
            }
          } else {
            minimized_since = None;
          }
          unsafe {
            Sleep(16);
          }
        }
        Err(error) => {
          self.uncertain = true;
          return Err(error);
        }
      }
    }
    if frame_limit.is_some_and(|limit| frames < limit) {
      return Err(Dx12Error(format!(
        "window closed before requested frame count: {frames}"
      )));
    }
    if frames == 0 {
      return Err(Dx12Error(String::from("no D3D12 render frame was submitted")));
    }
    Ok(frames)
  }

  fn shutdown(&mut self) -> Result<()> {
    if let Some(inner) = self.inner.as_mut() {
      if let Err(error) = inner.shutdown() {
        self.uncertain = true;
        return Err(error);
      }
    }
    self.inner = None;
    Ok(())
  }

  #[cfg(test)]
  fn readback_rgba(&mut self) -> Result<Vec<u8>> {
    match self
      .inner
      .as_mut()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?
      .readback_rgba()
    {
      Ok(pixels) => Ok(pixels),
      Err(error) => {
        self.uncertain = true;
        Err(error)
      }
    }
  }

  #[cfg(test)]
  fn draw_one(&mut self, dt: f64) -> Result<bool> {
    match self
      .inner
      .as_mut()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?
      .draw(dt)
    {
      Ok(rendered) => Ok(rendered),
      Err(error) => {
        self.uncertain = true;
        Err(error)
      }
    }
  }

  #[cfg(test)]
  fn pump_for_test(&mut self) -> Result<bool> {
    match self
      .inner
      .as_mut()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?
      .pump_messages()
    {
      Ok(value) => Ok(value),
      Err(error) => {
        self.uncertain = true;
        Err(error)
      }
    }
  }

  #[cfg(test)]
  fn post_close_for_test(&self) -> Result<()> {
    let inner = self
      .inner
      .as_ref()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?;
    windows_call("test.PostMessageW(WM_CLOSE)", unsafe {
      PostMessageW(Some(inner.window), WM_CLOSE, WPARAM(0), LPARAM(0))
    })
  }

  #[cfg(test)]
  fn present_for_test(&mut self) -> Result<()> {
    match self
      .inner
      .as_mut()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?
      .present()
    {
      Ok(()) => Ok(()),
      Err(error) => {
        self.uncertain = true;
        Err(error)
      }
    }
  }

  #[cfg(test)]
  fn set_window_client_size(&mut self, width: u32, height: u32) -> Result<()> {
    let inner = self
      .inner
      .as_ref()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?;
    let mut rect = RECT {
      left: 0,
      top: 0,
      right: width as i32,
      bottom: height as i32
    };
    windows_call("test.AdjustWindowRectEx", unsafe {
      AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, false, Default::default())
    })?;
    windows_call("test.SetWindowPos", unsafe {
      windows::Win32::UI::WindowsAndMessaging::SetWindowPos(
        inner.window,
        None,
        0,
        0,
        rect.right - rect.left,
        rect.bottom - rect.top,
        windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE |
          windows::Win32::UI::WindowsAndMessaging::SWP_NOZORDER |
          windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE
      )
    })?;
    Ok(())
  }

  #[cfg(test)]
  fn show_for_test(&mut self, command: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) {
    if let Some(inner) = self.inner.as_ref() {
      unsafe {
        let _ = ShowWindow(inner.window, command);
      }
    }
  }

  #[cfg(test)]
  fn client_size(&self) -> Result<(u32, u32)> {
    let inner = self
      .inner
      .as_ref()
      .ok_or_else(|| Dx12Error(String::from("D3D12 renderer is unavailable")))?;
    let mut rect = RECT::default();
    windows_call("test.GetClientRect", unsafe { GetClientRect(inner.window, &mut rect) })?;
    Ok((
      (rect.right - rect.left).max(0) as u32,
      (rect.bottom - rect.top).max(0) as u32
    ))
  }
}

impl Drop for Dx12Renderer {
  fn drop(&mut self) {
    if self.uncertain {
      eprintln!("[dx12] drop retaining renderer owners after uncertain native failure");
      if let Some(inner) = self.inner.take() {
        Box::leak(inner);
      }
    } else if let Some(mut inner) = self.inner.take() {
      if let Err(error) = inner.shutdown() {
        eprintln!("[dx12] drop shutdown failed; retaining renderer owners: {error}");
        Box::leak(inner);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{matrix_mul, projection_matrix, rotation_x, rotation_y, scene_geometry};
  use crate::scene;

  #[test]
  fn native_scene_geometry_contains_colored_cube() {
    let (vertices, indices) = scene_geometry();
    assert_eq!(vertices.len(), 24);
    assert_eq!(indices.len(), 36);
    assert!(vertices.iter().any(|vertex| vertex.color != [0.0; 3]));
    assert!(indices.iter().copied().max().unwrap() < vertices.len() as u32);
  }

  #[test]
  fn projection_has_directx_clip_depth_and_rotation_changes_matrix() {
    let projection = projection_matrix(48.0, 16.0 / 9.0, 0.1, 100.0);
    assert!((projection.0[11] + 1.0).abs() < f32::EPSILON);
    assert!(projection.0[14] < 0.0);
    let first = matrix_mul(rotation_x(0.0), rotation_y(0.0));
    let second = matrix_mul(rotation_x(0.2), rotation_y(0.7));
    assert_ne!(first.0, second.0);
  }

  #[test]
  #[ignore = "parent-controlled native D3D12 acceptance"]
  fn native_renderer_hardware_path_renders_cube_and_resizes() {
    eprintln!("[dx12-test] entered native renderer acceptance");
    let mut renderer = super::Dx12Renderer::new(320, 240).expect("D3D12 setup must be supported");
    assert_eq!(renderer.client_size().expect("initial client size"), (320, 240));
    assert!(renderer.draw_one(0.0).expect("first D3D12 draw"));
    let first = renderer.readback_rgba().expect("first readback");
    let clear = [
      (scene::CLEAR_COLOR[0] * 255.0) as u8,
      (scene::CLEAR_COLOR[1] * 255.0) as u8,
      (scene::CLEAR_COLOR[2] * 255.0) as u8,
      255
    ];
    let background_offset = (232usize * 320 + 312) * 4;
    let background = &first[background_offset..background_offset + 4];
    assert!(
      background
        .iter()
        .zip(clear)
        .all(|(actual, expected)| actual.abs_diff(expected) < 8)
    );
    let changed_pixels = first
      .chunks_exact(4)
      .filter(|pixel| {
        pixel[0].abs_diff(clear[0]) > 35 || pixel[1].abs_diff(clear[1]) > 35 || pixel[2].abs_diff(clear[2]) > 35
      })
      .count();
    assert!(
      changed_pixels > 1_000,
      "cube must cover a substantial non-clear area: {changed_pixels}"
    );
    let first_draw_count = renderer.inner.as_ref().unwrap().draw_count;
    let first_frame_index = renderer.inner.as_ref().unwrap().frame_index;
    renderer.present_for_test().expect("first Present");
    let first_present_index = renderer.inner.as_ref().unwrap().frame_index;
    assert_eq!(first_draw_count, 1);
    assert_eq!(first_present_index, (first_frame_index + 1) % 2);
    eprintln!(
      "[dx12-test] first draw complete draw_count={} fence={} dimensions={}x{} pixels_changed={}",
      first_draw_count,
      renderer.inner.as_ref().unwrap().next_fence,
      renderer.inner.as_ref().unwrap().width,
      renderer.inner.as_ref().unwrap().height,
      changed_pixels
    );

    assert!(renderer.draw_one(1.0).expect("second D3D12 draw"));
    let second = renderer.readback_rgba().expect("second readback");
    assert_ne!(first, second, "distinct poses must change pixels");
    let pose_changed_pixels = first
      .chunks_exact(4)
      .zip(second.chunks_exact(4))
      .filter(|(left, right)| left != right)
      .count();
    assert!(
      pose_changed_pixels > 100,
      "distinct poses must change substantial pixels: {pose_changed_pixels}"
    );
    renderer.present_for_test().expect("second Present");

    renderer.show_for_test(windows::Win32::UI::WindowsAndMessaging::SW_MINIMIZE);
    assert!(renderer.pump_for_test().expect("pump minimized window"));
    assert!(renderer.inner.as_ref().unwrap().minimized);
    renderer.show_for_test(windows::Win32::UI::WindowsAndMessaging::SW_RESTORE);
    renderer
      .set_window_client_size(400, 260)
      .expect("request client resize");
    assert!(renderer.pump_for_test().expect("pump restored resized window"));
    assert_eq!(renderer.client_size().expect("restored client size"), (400, 260));
    assert_eq!(
      (
        renderer.inner.as_ref().unwrap().width,
        renderer.inner.as_ref().unwrap().height
      ),
      (400, 260)
    );
    assert!(!renderer.inner.as_ref().unwrap().minimized);

    assert!(renderer.draw_one(0.5).expect("post-resize D3D12 draw"));
    let resized = renderer.readback_rgba().expect("post-resize readback");
    assert_eq!(resized.len(), 400 * 260 * 4);
    let resized_changed_pixels = resized
      .chunks_exact(4)
      .filter(|pixel| {
        pixel[0].abs_diff(clear[0]) > 35 || pixel[1].abs_diff(clear[1]) > 35 || pixel[2].abs_diff(clear[2]) > 35
      })
      .count();
    assert!(
      resized_changed_pixels > 1_000,
      "resized cube must remain visible: {resized_changed_pixels}"
    );
    renderer.present_for_test().expect("post-resize Present");
    let (completed, next) = {
      let inner = renderer.inner.as_ref().unwrap();
      (unsafe { inner.fence.GetCompletedValue() }, inner.next_fence)
    };
    assert_eq!(completed, next, "all submitted D3D12 work must be complete");
    assert_eq!(renderer.inner.as_ref().unwrap().draw_count, 3);
    eprintln!(
      "[dx12-test] completed draw_count={} fence_completed={} fence_submitted={} dimensions={}x{} pixels_changed={}",
      renderer.inner.as_ref().unwrap().draw_count,
      completed,
      next,
      renderer.inner.as_ref().unwrap().width,
      renderer.inner.as_ref().unwrap().height,
      resized_changed_pixels
    );
    renderer.shutdown().expect("normal D3D12 cleanup");
    eprintln!("[dx12-test] completed native renderer acceptance");
  }

  #[test]
  #[ignore = "parent-controlled native D3D12 close-event acceptance"]
  fn native_renderer_close_event_destroys_window_once_before_shutdown() {
    eprintln!("[dx12-test] entered close-event regression");
    let mut renderer = super::Dx12Renderer::new(320, 240).expect("D3D12 setup must be supported");
    assert!(renderer.pump_for_test().expect("pump initial window messages"));
    assert!(renderer.draw_one(0.0).expect("real D3D12 draw before close"));
    renderer.present_for_test().expect("Present before close");
    let (client_queries_before_close, window) = {
      let inner = renderer.inner.as_ref().unwrap();
      (inner.client_rect_queries, inner.window)
    };
    let (completed_before_shutdown, submitted_before_shutdown) = {
      let inner = renderer.inner.as_ref().unwrap();
      (unsafe { inner.fence.GetCompletedValue() }, inner.next_fence)
    };
    assert_eq!(completed_before_shutdown, submitted_before_shutdown);

    renderer.post_close_for_test().expect("post WM_CLOSE");
    assert!(!renderer.pump_for_test().expect("pump WM_CLOSE and WM_QUIT"));
    let inner = renderer.inner.as_ref().unwrap();
    assert!(!unsafe { super::IsWindow(Some(window)) }.as_bool());
    assert!(inner.window_destroyed, "WM_DESTROY must be recorded before shutdown");
    assert_eq!(inner.client_rect_queries, client_queries_before_close);
    assert_eq!(
      inner.destroy_window_calls, 0,
      "shutdown must not destroy an already-dead HWND"
    );
    eprintln!(
      "[dx12-test] close-event quit=true is_window=false window_destroyed=true client_rect_queries={} destroy_calls_before_shutdown={} fence={}/{}",
      inner.client_rect_queries, inner.destroy_window_calls, completed_before_shutdown, submitted_before_shutdown
    );

    renderer.shutdown().expect("shutdown after WM_CLOSE");
    renderer.shutdown().expect("idempotent shutdown after owner release");
    eprintln!("[dx12-test] completed close-event regression");
  }
}
