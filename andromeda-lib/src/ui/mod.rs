//! Host-owned egui execution. The closure is the insertion point for the ABI lane.

use std::num::NonZeroUsize;

use egui::{Context, RawInput};
use windows::Win32::{
  Foundation::RECT,
  Graphics::{
    Direct3D::{D3D_PRIMITIVE_TOPOLOGY, D3D_PRIMITIVE_TOPOLOGY_UNDEFINED},
    Direct3D11::{
      D3D11_VIEWPORT, ID3D11BlendState, ID3D11Buffer, ID3D11ClassInstance, ID3D11DepthStencilState,
      ID3D11DepthStencilView, ID3D11Device, ID3D11DeviceContext, ID3D11DeviceContext1, ID3D11DomainShader,
      ID3D11GeometryShader, ID3D11HullShader, ID3D11InputLayout, ID3D11PixelShader, ID3D11RasterizerState,
      ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11UnorderedAccessView,
      ID3D11VertexShader
    },
    Dxgi::{Common::DXGI_FORMAT, IDXGISwapChain}
  }
};
use windows_core::{Interface, Result};

pub(crate) mod control;
pub(crate) mod input;
pub(crate) mod main_window;
pub(crate) mod plugin_api;

pub(crate) struct UiHost {
  pub hwnd: windows::Win32::Foundation::HWND,
  pub swapchain_key: usize,
  pub generation: u64,
  pub device: ID3D11Device,
  pub context: ID3D11DeviceContext,
  pub egui: Context,
  pub renderer: Option<egui_directx11::Renderer>,
  in_frame: bool,
  frame_count: u64,
  draw_count: u64
}

impl UiHost {
  pub(crate) fn new(
    hwnd: windows::Win32::Foundation::HWND,
    swapchain: &IDXGISwapChain,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    generation: u64
  ) -> Self {
    let egui = Context::default();
    egui.options_mut(|options| options.max_passes = NonZeroUsize::new(1).unwrap());
    Self {
      hwnd,
      swapchain_key: swapchain.as_raw() as usize,
      generation,
      device,
      context,
      egui,
      renderer: None,
      in_frame: false,
      frame_count: 0,
      draw_count: 0
    }
  }

  pub(crate) fn invalidate_target(&mut self) {}
  pub(crate) fn reset_device(&mut self) {
    self.renderer = None;
  }

  pub(crate) fn ensure_target(&mut self, swapchain: &IDXGISwapChain) -> Result<Option<ID3D11RenderTargetView>> {
    let texture = unsafe { swapchain.GetBuffer::<windows::Win32::Graphics::Direct3D11::ID3D11Texture2D>(0)? };
    let mut view = None;
    unsafe {
      self.device.CreateRenderTargetView(&texture, None, Some(&mut view))?;
    }
    if self.renderer.is_none() {
      self.renderer = Some(egui_directx11::Renderer::new(&self.device)?);
    }
    Ok(view)
  }

  pub(crate) fn frame<F>(&mut self, raw_input: RawInput, mut rtv: Option<ID3D11RenderTargetView>, draw: F) -> Result<()>
  where
    F: FnOnce(&Context)
  {
    if self.in_frame {
      return Ok(());
    }
    // Capture the HWND lifecycle origin before plugin/UI code runs.  The
    // resulting platform output must never be retagged with a later window
    // generation after WM_NCDESTROY/rebind has happened.
    let origin_generation = crate::egui_backend::win32_backend::window_generation(self.hwnd);
    self.in_frame = true;
    let _frame_guard = InFrameGuard(&mut self.in_frame as *mut bool);
    self.frame_count += 1;
    self.egui.begin_pass(raw_input);
    input::begin_frame();
    draw(&self.egui);
    let full = self.egui.end_pass();
    let frame_input = input::finish_frame(&self.egui);
    if let Some(origin_generation) = origin_generation {
      crate::egui_backend::win32_backend::publish_interactive_snapshot(
        self.hwnd,
        origin_generation,
        crate::egui_backend::win32_backend::pixels_per_point(self.hwnd),
        &frame_input.regions,
        frame_input.wants_keyboard
      );
    }
    let (output, platform, _viewports) = egui_directx11::split_output(full);
    if let Some(origin_generation) = origin_generation {
      crate::egui_backend::win32_backend::marshal_platform_output(self.hwnd, origin_generation, platform);
    }
    if let (Some(renderer), Some(rtv_ref)) = (self.renderer.as_mut(), rtv.as_ref()) {
      if Dx11StateGuard::has_backbuffer_conflict(&self.context, rtv_ref) {
        let _ = rtv.take();
        return Ok(());
      }
      let guard = Dx11StateGuard::capture(&self.context);
      guard.disable_renderer_conflicting_stages();
      let result = renderer.render(
        &self.context,
        rtv_ref,
        &self.egui,
        output,
        crate::egui_backend::win32_backend::pixels_per_point(self.hwnd)
      );
      drop(guard); // restores even when renderer returns an error
      let _ = rtv.take();
      result?;
      self.draw_count += 1;
    }
    let _ = rtv.take();
    Ok(())
  }
}

struct InFrameGuard(*mut bool);

impl Drop for InFrameGuard {
  fn drop(&mut self) {
    unsafe {
      *self.0 = false;
    }
  }
}

struct ShaderState<S> {
  shader: Option<S>,
  classes: Vec<Option<ID3D11ClassInstance>>
}

struct Dx11StateGuard<'a> {
  ctx: &'a ID3D11DeviceContext,
  rtvs: [Option<ID3D11RenderTargetView>; 8],
  depth_view: Option<ID3D11DepthStencilView>,
  viewports: Vec<D3D11_VIEWPORT>,
  scissors: Vec<RECT>,
  blend: Option<ID3D11BlendState>,
  blend_factor: [f32; 4],
  sample_mask: u32,
  depth_state: Option<ID3D11DepthStencilState>,
  stencil_ref: u32,
  rasterizer: Option<ID3D11RasterizerState>,
  input_layout: Option<ID3D11InputLayout>,
  vertex_buffer: Option<ID3D11Buffer>,
  vertex_stride: u32,
  vertex_offset: u32,
  index_buffer: Option<ID3D11Buffer>,
  index_format: DXGI_FORMAT,
  index_offset: u32,
  topology: D3D_PRIMITIVE_TOPOLOGY,
  vs_constants: [Option<ID3D11Buffer>; 1],
  ps_resources: [Option<ID3D11ShaderResourceView>; 1],
  ps_samplers: [Option<ID3D11SamplerState>; 1],
  vs: ShaderState<ID3D11VertexShader>,
  hs: ShaderState<ID3D11HullShader>,
  ds: ShaderState<ID3D11DomainShader>,
  gs: ShaderState<ID3D11GeometryShader>,
  ps: ShaderState<ID3D11PixelShader>
}

fn classes<S>(
  shader: &mut Option<S>,
  get: impl FnOnce(*mut Option<S>, *mut Option<ID3D11ClassInstance>, *mut u32)
) -> Vec<Option<ID3D11ClassInstance>> {
  let mut instances = vec![None; 256];
  let mut count = instances.len() as u32;
  get(shader, instances.as_mut_ptr(), &mut count);
  instances.truncate(count.min(256) as usize);
  instances
}

impl<'a> Dx11StateGuard<'a> {
  fn has_backbuffer_conflict(ctx: &ID3D11DeviceContext, backbuffer: &ID3D11RenderTargetView) -> bool {
    let Some(backbuffer) = (unsafe { backbuffer.GetResource().ok() }) else {
      return true;
    };
    let backbuffer = backbuffer.as_raw();

    let mut om_rtvs: [Option<ID3D11RenderTargetView>; 8] = std::array::from_fn(|_| None);
    let mut om_depth = None;
    // D3D11.1 exposes 64 UAV slots.  Older contexts are queried with the
    // D3D11.0 limit; a context that cannot identify its version is treated as
    // unsupported rather than allowing an unvalidated overlay draw.
    let uav_slots = if unsafe { ctx.cast::<ID3D11DeviceContext1>().is_ok() } {
      64
    } else {
      8
    };
    let mut om_uavs: [Option<ID3D11UnorderedAccessView>; 64] = std::array::from_fn(|_| None);
    let mut cs_uavs: [Option<ID3D11UnorderedAccessView>; 64] = std::array::from_fn(|_| None);
    unsafe {
      ctx.OMGetRenderTargetsAndUnorderedAccessViews(
        Some(&mut om_rtvs),
        Some(&mut om_depth as *mut _),
        0,
        Some(&mut om_uavs[..uav_slots])
      );
      ctx.CSGetUnorderedAccessViews(0, Some(&mut cs_uavs[..uav_slots]));
    }
    if om_uavs.iter().flatten().any(|uav| unsafe {
      uav
        .GetResource()
        .ok()
        .is_some_and(|resource| resource.as_raw() == backbuffer)
    }) || cs_uavs.iter().flatten().any(|uav| unsafe {
      uav
        .GetResource()
        .ok()
        .is_some_and(|resource| resource.as_raw() == backbuffer)
    }) {
      return true;
    }

    let mut resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    let mut vs_resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    let mut hs_resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    let mut ds_resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    let mut gs_resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    let mut ps_resources: [Option<ID3D11ShaderResourceView>; 128] = std::array::from_fn(|_| None);
    unsafe {
      ctx.VSGetShaderResources(0, Some(&mut vs_resources));
      ctx.HSGetShaderResources(0, Some(&mut hs_resources));
      ctx.DSGetShaderResources(0, Some(&mut ds_resources));
      ctx.GSGetShaderResources(0, Some(&mut gs_resources));
      ctx.PSGetShaderResources(0, Some(&mut ps_resources));
      ctx.CSGetShaderResources(0, Some(&mut resources));
    }
    [
      &vs_resources[..],
      &hs_resources[..],
      &ds_resources[..],
      &gs_resources[..],
      &ps_resources[..],
      &resources[..]
    ]
    .into_iter()
    .flatten()
    .flatten()
    .any(|srv| unsafe {
      srv
        .GetResource()
        .ok()
        .is_some_and(|resource| resource.as_raw() == backbuffer)
    })
  }

  fn capture(ctx: &'a ID3D11DeviceContext) -> Self {
    let mut rtvs = std::array::from_fn(|_| None);
    let mut depth_view = None;
    unsafe {
      ctx.OMGetRenderTargets(Some(&mut rtvs), Some(&mut depth_view));
    }
    let mut viewport_count = 0;
    unsafe {
      ctx.RSGetViewports(&mut viewport_count, None);
    }
    let mut viewports = vec![D3D11_VIEWPORT::default(); viewport_count as usize];
    if viewport_count != 0 {
      unsafe {
        ctx.RSGetViewports(&mut viewport_count, Some(viewports.as_mut_ptr()));
      }
    }
    let mut scissor_count = 0;
    unsafe {
      ctx.RSGetScissorRects(&mut scissor_count, None);
    }
    let mut scissors = vec![RECT::default(); scissor_count as usize];
    if scissor_count != 0 {
      unsafe {
        ctx.RSGetScissorRects(&mut scissor_count, Some(scissors.as_mut_ptr()));
      }
    }
    let mut blend_factor = [0.0; 4];
    let mut sample_mask = 0;
    let mut blend = None;
    let mut depth_state = None;
    let mut stencil_ref = 0;
    unsafe {
      ctx.OMGetBlendState(Some(&mut blend), Some(&mut blend_factor), Some(&mut sample_mask));
      ctx.OMGetDepthStencilState(Some(&mut depth_state), Some(&mut stencil_ref));
    }
    let rasterizer = unsafe { ctx.RSGetState().ok() };
    let input_layout = unsafe { ctx.IAGetInputLayout().ok() };
    let mut vertex_buffer = None;
    let mut vertex_stride = 0;
    let mut vertex_offset = 0;
    unsafe {
      ctx.IAGetVertexBuffers(
        0,
        1,
        Some(&mut vertex_buffer),
        Some(&mut vertex_stride),
        Some(&mut vertex_offset)
      );
    }
    let mut index_buffer = None;
    let mut index_format = DXGI_FORMAT(0);
    let mut index_offset = 0;
    unsafe {
      ctx.IAGetIndexBuffer(
        Some(&mut index_buffer),
        Some(&mut index_format),
        Some(&mut index_offset)
      );
    }
    let topology = unsafe { ctx.IAGetPrimitiveTopology() };
    let mut vs_constants = [None];
    let mut ps_resources = [None];
    let mut ps_samplers = [None];
    unsafe {
      ctx.VSGetConstantBuffers(0, Some(&mut vs_constants));
      ctx.PSGetShaderResources(0, Some(&mut ps_resources));
      ctx.PSGetSamplers(0, Some(&mut ps_samplers));
    }
    let (mut vs, mut hs, mut ds, mut gs, mut ps) = (None, None, None, None, None);
    let vs_classes = unsafe { classes(&mut vs, |s, c, n| ctx.VSGetShader(s, Some(c), Some(n))) };
    let hs_classes = unsafe { classes(&mut hs, |s, c, n| ctx.HSGetShader(s, Some(c), Some(n))) };
    let ds_classes = unsafe { classes(&mut ds, |s, c, n| ctx.DSGetShader(s, Some(c), Some(n))) };
    let gs_classes = unsafe { classes(&mut gs, |s, c, n| ctx.GSGetShader(s, Some(c), Some(n))) };
    let ps_classes = unsafe { classes(&mut ps, |s, c, n| ctx.PSGetShader(s, Some(c), Some(n))) };
    Self {
      ctx,
      rtvs,
      depth_view,
      viewports,
      scissors,
      blend,
      blend_factor,
      sample_mask,
      depth_state,
      stencil_ref,
      rasterizer,
      input_layout,
      vertex_buffer,
      vertex_stride,
      vertex_offset,
      index_buffer,
      index_format,
      index_offset,
      topology,
      vs_constants,
      ps_resources,
      ps_samplers,
      vs: ShaderState {
        shader: vs,
        classes: vs_classes
      },
      hs: ShaderState {
        shader: hs,
        classes: hs_classes
      },
      ds: ShaderState {
        shader: ds,
        classes: ds_classes
      },
      gs: ShaderState {
        shader: gs,
        classes: gs_classes
      },
      ps: ShaderState {
        shader: ps,
        classes: ps_classes
      }
    }
  }

  fn disable_renderer_conflicting_stages(&self) {
    unsafe {
      self.ctx.HSSetShader(None::<&ID3D11HullShader>, None);
      self.ctx.DSSetShader(None::<&ID3D11DomainShader>, None);
      self.ctx.GSSetShader(None::<&ID3D11GeometryShader>, None);
      self.ctx.OMSetDepthStencilState(None, 0);
    }
  }
}

impl Drop for Dx11StateGuard<'_> {
  fn drop(&mut self) {
    unsafe {
      self.ctx.OMSetRenderTargets(Some(&self.rtvs), self.depth_view.as_ref());
      self.ctx.RSSetViewports(Some(&self.viewports));
      self.ctx.RSSetScissorRects(Some(&self.scissors));
      self
        .ctx
        .OMSetBlendState(self.blend.as_ref(), Some(&self.blend_factor), self.sample_mask);
      self
        .ctx
        .OMSetDepthStencilState(self.depth_state.as_ref(), self.stencil_ref);
      self.ctx.RSSetState(self.rasterizer.as_ref());
      self.ctx.IASetInputLayout(self.input_layout.as_ref());
      self.ctx.IASetVertexBuffers(
        0,
        1,
        Some(&self.vertex_buffer),
        Some(&self.vertex_stride),
        Some(&self.vertex_offset)
      );
      self
        .ctx
        .IASetIndexBuffer(self.index_buffer.as_ref(), self.index_format, self.index_offset);
      self.ctx.IASetPrimitiveTopology(self.topology);
      self.ctx.VSSetConstantBuffers(0, Some(&self.vs_constants));
      self.ctx.PSSetShaderResources(0, Some(&self.ps_resources));
      self.ctx.PSSetSamplers(0, Some(&self.ps_samplers));
      self.ctx.VSSetShader(self.vs.shader.as_ref(), Some(&self.vs.classes));
      self.ctx.HSSetShader(self.hs.shader.as_ref(), Some(&self.hs.classes));
      self.ctx.DSSetShader(self.ds.shader.as_ref(), Some(&self.ds.classes));
      self.ctx.GSSetShader(self.gs.shader.as_ref(), Some(&self.gs.classes));
      self.ctx.PSSetShader(self.ps.shader.as_ref(), Some(&self.ps.classes));
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use egui::{Context, RawInput};
  use windows::Win32::Graphics::{
    Direct3D::{D3D_DRIVER_TYPE_WARP, D3D_PRIMITIVE_TOPOLOGY_LINELIST},
    Direct3D11::{
      D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_BLEND_DESC, D3D11_BLEND_ONE, D3D11_BLEND_OP_ADD,
      D3D11_BLEND_SRC_ALPHA, D3D11_COMPARISON_ALWAYS, D3D11_COMPARISON_LESS, D3D11_CREATE_DEVICE_FLAG, D3D11_CULL_NONE,
      D3D11_DEPTH_STENCIL_DESC, D3D11_DEPTH_WRITE_MASK_ALL, D3D11_FILL_SOLID, D3D11_FILTER_MIN_MAG_MIP_LINEAR,
      D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC, D3D11_SAMPLER_DESC, D3D11_SDK_VERSION,
      D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_TEXTURE2D_DESC, D3D11CreateDevice
    },
    Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC}
  };
  use windows_core::{BOOL, Interface};

  struct FrameHarness {
    context: Context,
    passes: u32,
    draws: u32
  }
  impl FrameHarness {
    fn run(&mut self, request_discard: bool) {
      self.context.begin_pass(RawInput::default());
      egui::Window::new("test").show(&self.context, |ui| {
        ui.label("one draw");
      });
      let output = self.context.end_pass();
      self.passes += 1;
      self.draws += u32::from(!output.shapes.is_empty());
      // A discarded platform output is still one egui pass.  In particular,
      // it must not cause the production helper to replay the draw.
      if request_discard {
        return;
      }
    }
  }

  #[test]
  fn single_pass_does_not_replay_discard() {
    let mut harness = FrameHarness {
      context: Context::default(),
      passes: 0,
      draws: 0
    };
    harness.run(true);
    assert_eq!(harness.passes, 1);
    assert_eq!(harness.draws, 1);
  }

  fn raw<T: Interface>(value: &Option<T>) -> usize {
    value.as_ref().map_or(0, |value| value.as_raw() as usize)
  }

  #[test]
  // Requires a Windows D3D11/WARP runtime; setup and rendering failures are
  // test failures rather than silently successful skips.
  fn warp_renderer_restores_real_pipeline_state() {
    let mut device = None;
    let mut context = None;
    let created = unsafe {
      D3D11CreateDevice(
        None::<&windows::Win32::Graphics::Dxgi::IDXGIAdapter>,
        D3D_DRIVER_TYPE_WARP,
        Default::default(),
        D3D11_CREATE_DEVICE_FLAG(0),
        None,
        D3D11_SDK_VERSION,
        Some(&mut device),
        None,
        Some(&mut context)
      )
    };
    assert!(created.is_ok(), "WARP D3D11 device creation failed: {created:?}");
    let device = device.expect("WARP device output missing");
    let context = context.expect("WARP context output missing");

    let desc = D3D11_TEXTURE2D_DESC {
      Width: 64,
      Height: 64,
      MipLevels: 1,
      ArraySize: 1,
      Format: DXGI_FORMAT_R8G8B8A8_UNORM,
      SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
      Usage: windows::Win32::Graphics::Direct3D11::D3D11_USAGE_DEFAULT,
      BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
      CPUAccessFlags: 0,
      MiscFlags: 0
    };
    let mut target_texture = None;
    let target_texture_result = unsafe { device.CreateTexture2D(&desc, None, Some(&mut target_texture)) };
    assert!(
      target_texture_result.is_ok(),
      "WARP texture creation failed: {target_texture_result:?}"
    );
    let target_texture = target_texture.expect("WARP texture output missing");
    let mut target_rtv = None;
    let target_result = unsafe { device.CreateRenderTargetView(&target_texture, None, Some(&mut target_rtv)) };
    assert!(
      target_result.is_ok(),
      "WARP render-target creation failed: {target_result:?}"
    );
    let target_rtv = target_rtv.expect("WARP render-target output missing");

    let srv_desc = D3D11_TEXTURE2D_DESC {
      BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
      ..desc
    };
    let mut srv_texture = None;
    let srv_texture_result = unsafe { device.CreateTexture2D(&srv_desc, None, Some(&mut srv_texture)) };
    assert!(
      srv_texture_result.is_ok(),
      "WARP shader texture creation failed: {srv_texture_result:?}"
    );
    let srv_texture = srv_texture.expect("WARP shader texture output missing");
    let mut srv = None;
    let srv_result = unsafe { device.CreateShaderResourceView(&srv_texture, None, Some(&mut srv)) };
    assert!(
      srv_result.is_ok(),
      "WARP shader-resource creation failed: {srv_result:?}"
    );
    let srv = srv.expect("WARP shader-resource output missing");

    let sampler_desc = D3D11_SAMPLER_DESC {
      Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
      AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
      AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
      AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
      ComparisonFunc: D3D11_COMPARISON_ALWAYS,
      MaxAnisotropy: 1,
      MaxLOD: f32::MAX,
      ..Default::default()
    };
    let mut sampler = None;
    let sampler_result = unsafe { device.CreateSamplerState(&sampler_desc, Some(&mut sampler)) };
    assert!(
      sampler_result.is_ok(),
      "WARP sampler creation failed: {sampler_result:?}"
    );
    let sampler = sampler.expect("WARP sampler output missing");

    let rasterizer_desc = D3D11_RASTERIZER_DESC {
      FillMode: D3D11_FILL_SOLID,
      CullMode: D3D11_CULL_NONE,
      FrontCounterClockwise: BOOL(1),
      DepthClipEnable: BOOL(1),
      ScissorEnable: BOOL(1),
      ..Default::default()
    };
    let mut rasterizer = None;
    let rasterizer_result = unsafe { device.CreateRasterizerState(&rasterizer_desc, Some(&mut rasterizer)) };
    assert!(
      rasterizer_result.is_ok(),
      "WARP rasterizer creation failed: {rasterizer_result:?}"
    );
    let rasterizer = rasterizer.expect("WARP rasterizer output missing");

    let mut blend_desc = D3D11_BLEND_DESC::default();
    blend_desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
      BlendEnable: BOOL(1),
      SrcBlend: D3D11_BLEND_SRC_ALPHA,
      DestBlend: D3D11_BLEND_ONE,
      BlendOp: D3D11_BLEND_OP_ADD,
      SrcBlendAlpha: D3D11_BLEND_ONE,
      DestBlendAlpha: D3D11_BLEND_ONE,
      BlendOpAlpha: D3D11_BLEND_OP_ADD,
      RenderTargetWriteMask: 0xF
    };
    let mut blend = None;
    let blend_result = unsafe { device.CreateBlendState(&blend_desc, Some(&mut blend)) };
    assert!(blend_result.is_ok(), "WARP blend creation failed: {blend_result:?}");
    let blend = blend.expect("WARP blend output missing");

    let depth_desc = D3D11_DEPTH_STENCIL_DESC {
      DepthEnable: BOOL(1),
      DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ALL,
      DepthFunc: D3D11_COMPARISON_LESS,
      ..Default::default()
    };
    let mut depth = None;
    let depth_result = unsafe { device.CreateDepthStencilState(&depth_desc, Some(&mut depth)) };
    assert!(
      depth_result.is_ok(),
      "WARP depth-state creation failed: {depth_result:?}"
    );
    let depth = depth.expect("WARP depth-state output missing");

    unsafe {
      context.OMSetRenderTargets(Some(&[Some(target_rtv.clone())]), None);
      context.PSSetShaderResources(0, Some(&[Some(srv.clone())]));
      context.PSSetSamplers(0, Some(&[Some(sampler.clone())]));
      context.RSSetState(Some(&rasterizer));
      context.OMSetBlendState(Some(&blend), Some(&[0.25, 0.5, 0.75, 1.0]), 0x0F0F0F0F);
      context.OMSetDepthStencilState(Some(&depth), 7);
      context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_LINELIST);
    }

    let egui = Context::default();
    let mut renderer = egui_directx11::Renderer::new(&device).expect("WARP egui renderer creation failed");
    let output = |egui: &Context| {
      egui.begin_pass(RawInput::default());
      egui::Window::new("warp").show(egui, |ui| ui.label("real renderer"));
      let (output, _, _) = egui_directx11::split_output(egui.end_pass());
      output
    };
    renderer
      .render(&context, &target_rtv, &egui, output(&egui), 1.0)
      .expect("WARP egui renderer initialization render failed");

    unsafe {
      context.PSSetShaderResources(0, Some(&[Some(srv.clone())]));
      context.PSSetSamplers(0, Some(&[Some(sampler.clone())]));
      context.RSSetState(Some(&rasterizer));
      context.OMSetBlendState(Some(&blend), Some(&[0.25, 0.5, 0.75, 1.0]), 0x0F0F0F0F);
      context.OMSetDepthStencilState(Some(&depth), 7);
      context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_LINELIST);
    }
    let mut before_shader = None;
    let mut before_resources = [None];
    let mut before_samplers = [None];
    let before_rasterizer = unsafe { context.RSGetState().ok() };
    let mut before_blend = None;
    let mut before_blend_factor = [0.0; 4];
    let mut before_mask = 0;
    let mut before_depth = None;
    let mut before_stencil = 0;
    unsafe {
      context.PSGetShader(&mut before_shader, None, None);
      context.PSGetShaderResources(0, Some(&mut before_resources));
      context.PSGetSamplers(0, Some(&mut before_samplers));
      context.OMGetBlendState(
        Some(&mut before_blend as *mut _),
        Some(&mut before_blend_factor),
        Some(&mut before_mask)
      );
      context.OMGetDepthStencilState(Some(&mut before_depth as *mut _), Some(&mut before_stencil));
    }
    let before_topology = unsafe { context.IAGetPrimitiveTopology() };

    let guard = Dx11StateGuard::capture(&context);
    guard.disable_renderer_conflicting_stages();
    let render_result = renderer.render(&context, &target_rtv, &egui, output(&egui), 1.0);
    drop(guard);

    let mut after_shader = None;
    let mut after_resources = [None];
    let mut after_samplers = [None];
    let after_rasterizer = unsafe { context.RSGetState().ok() };
    let mut after_blend = None;
    let mut after_blend_factor = [0.0; 4];
    let mut after_mask = 0;
    let mut after_depth = None;
    let mut after_stencil = 0;
    unsafe {
      context.PSGetShader(&mut after_shader, None, None);
      context.PSGetShaderResources(0, Some(&mut after_resources));
      context.PSGetSamplers(0, Some(&mut after_samplers));
      context.OMGetBlendState(
        Some(&mut after_blend as *mut _),
        Some(&mut after_blend_factor),
        Some(&mut after_mask)
      );
      context.OMGetDepthStencilState(Some(&mut after_depth as *mut _), Some(&mut after_stencil));
    }
    assert_eq!(raw(&before_shader), raw(&after_shader));
    assert_eq!(raw(&before_resources[0]), raw(&after_resources[0]));
    assert_eq!(raw(&before_samplers[0]), raw(&after_samplers[0]));
    assert_eq!(raw(&before_rasterizer), raw(&after_rasterizer));
    assert_eq!(raw(&before_blend), raw(&after_blend));
    assert_eq!(before_blend_factor, after_blend_factor);
    assert_eq!(before_mask, after_mask);
    assert_eq!(raw(&before_depth), raw(&after_depth));
    assert_eq!(before_stencil, after_stencil);
    assert_eq!(before_topology, unsafe { context.IAGetPrimitiveTopology() });
    render_result.expect("WARP renderer render failed after state-guard validation");
    drop(target_texture);
    drop(srv_texture);
  }
}
