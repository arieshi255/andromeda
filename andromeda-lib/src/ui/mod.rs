//! Host-owned egui execution. The closure is the insertion point for the ABI lane.

use std::num::NonZeroUsize;

use egui::{Context, RawInput};
use windows::Win32::{
  Foundation::HWND,
  Graphics::{
    Direct3D11::{ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView},
    Dxgi::IDXGISwapChain
  }
};
use windows_core::{Interface, Result};

use crate::graphics::dx11::Dx11RenderResources;

pub(crate) mod control;
pub(crate) mod input;
mod log_view;
pub(crate) mod main_window;
pub(crate) mod plugin_api;
pub(crate) mod repository_view;
mod splash;
mod theme;

pub(crate) fn draw(context: &Context) {
  splash::draw(context);
  main_window::draw(context);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FrameCompletion {
  Completed,
  Skipped,
  Error
}

pub(crate) fn report_frame_completion(completion: FrameCompletion) {
  if completion == FrameCompletion::Completed {
    crate::plugins::publish_render_available();
  }
}

pub(crate) struct UiHost {
  pub hwnd: HWND,
  pub swapchain_key: usize,
  pub generation: u64,
  graphics: Dx11RenderResources,
  state: UiFrameState
}

pub(crate) struct UiFrameState {
  pub(crate) egui: Context,
  in_frame: bool,
  frame_count: u64,
  draw_count: u64
}

impl UiFrameState {
  pub(crate) fn new() -> Self {
    let egui = Context::default();
    theme::install_fonts(&egui);
    egui.options_mut(|options| options.max_passes = NonZeroUsize::new(1).unwrap());
    Self {
      egui,
      in_frame: false,
      frame_count: 0,
      draw_count: 0
    }
  }

  pub(crate) fn frame<F, R, E>(
    &mut self,
    hwnd: HWND,
    raw_input: RawInput,
    fixture_frame_sequence: Option<u64>,
    draw: F,
    render: R
  ) -> std::result::Result<FrameCompletion, E>
  where
    F: FnOnce(&Context),
    R: FnOnce(&Context, egui_directx11::RendererOutput, f32) -> std::result::Result<bool, E>
  {
    if self.in_frame {
      return Ok(FrameCompletion::Skipped);
    }
    let origin_generation = crate::platform::win32::window_generation(hwnd);
    self.in_frame = true;
    let _frame_guard = InFrameGuard(&mut self.in_frame as *mut bool);
    self.frame_count += 1;
    self.egui.begin_pass(raw_input);
    input::begin_frame();
    draw(&self.egui);
    #[cfg(feature = "dx12-fixture")]
    if let Some(frame_sequence) = fixture_frame_sequence {
      draw_dx12_fixture_marker(&self.egui, frame_sequence);
    }
    let full = self.egui.end_pass();
    let frame_input = input::finish_frame(&self.egui);
    if let Some(origin_generation) = origin_generation {
      crate::platform::win32::publish_interactive_snapshot(
        hwnd,
        origin_generation,
        crate::platform::win32::pixels_per_point(hwnd),
        &frame_input.regions,
        frame_input.wants_keyboard
      );
    }
    let (output, platform, _viewports) = egui_directx11::split_output(full);
    if let Some(origin_generation) = origin_generation {
      crate::platform::win32::marshal_platform_output(hwnd, origin_generation, platform);
    }
    let rendered = render(&self.egui, output, crate::platform::win32::pixels_per_point(hwnd))?;
    if rendered {
      self.draw_count += 1;
    }
    Ok(FrameCompletion::Completed)
  }
}

impl UiHost {
  pub(crate) fn new(
    hwnd: HWND,
    swapchain: &IDXGISwapChain,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    generation: u64
  ) -> Self {
    Self {
      hwnd,
      swapchain_key: swapchain.as_raw() as usize,
      generation,
      graphics: Dx11RenderResources::new(device, context),
      state: UiFrameState::new()
    }
  }

  pub(crate) fn invalidate_target(&mut self) {}
  pub(crate) fn device_identity(&self) -> usize {
    self.graphics.device_identity()
  }

  pub(crate) fn reset_device(&mut self) {
    self.graphics.reset();
  }

  pub(crate) fn ensure_target(&mut self, swapchain: &IDXGISwapChain) -> Result<Option<ID3D11RenderTargetView>> {
    self.graphics.ensure_target(swapchain)
  }

  pub(crate) fn frame<F>(
    &mut self,
    raw_input: RawInput,
    mut rtv: Option<ID3D11RenderTargetView>,
    draw: F
  ) -> Result<FrameCompletion>
  where
    F: FnOnce(&Context)
  {
    let (state, graphics) = (&mut self.state, &mut self.graphics);
    state.frame(self.hwnd, raw_input, None, draw, |egui, output, pixels_per_point| {
      if let Some(rtv_ref) = rtv.as_ref() {
        let result = graphics.render(egui, rtv_ref, output, pixels_per_point);
        let _ = rtv.take();
        result
      } else {
        Ok(false)
      }
    })
  }
}

#[cfg(feature = "dx12-fixture")]
pub(crate) fn draw_dx12_fixture_marker(context: &Context, frame_sequence: u64) {
  let pixels_per_point = context.pixels_per_point();
  let color = if frame_sequence % 2 == 1 {
    egui::Color32::from_rgb(230, 40, 60)
  } else {
    egui::Color32::from_rgb(30, 210, 70)
  };
  let min = egui::pos2(16.0 / pixels_per_point, 16.0 / pixels_per_point);
  let max = egui::pos2(48.0 / pixels_per_point, 48.0 / pixels_per_point);
  context
    .layer_painter(egui::LayerId::new(
      egui::Order::Foreground,
      egui::Id::new("andromeda-dx12-fixture")
    ))
    .rect_filled(egui::Rect::from_min_max(min, max), 0.0, color);
}

struct InFrameGuard(*mut bool);

impl Drop for InFrameGuard {
  fn drop(&mut self) {
    unsafe {
      *self.0 = false;
    }
  }
}
