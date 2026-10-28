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
pub(crate) mod main_window;
pub(crate) mod plugin_api;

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
  pub egui: Context,
  in_frame: bool,
  frame_count: u64,
  draw_count: u64
}

impl UiHost {
  pub(crate) fn new(
    hwnd: HWND,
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
      graphics: Dx11RenderResources::new(device, context),
      egui,
      in_frame: false,
      frame_count: 0,
      draw_count: 0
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
    if self.in_frame {
      return Ok(FrameCompletion::Skipped);
    }
    // Capture the HWND lifecycle origin before plugin/UI code runs.  The
    // resulting platform output must never be retagged with a later window
    // generation after WM_NCDESTROY/rebind has happened.
    let origin_generation = crate::platform::win32::window_generation(self.hwnd);
    self.in_frame = true;
    let _frame_guard = InFrameGuard(&mut self.in_frame as *mut bool);
    self.frame_count += 1;
    self.egui.begin_pass(raw_input);
    input::begin_frame();
    draw(&self.egui);
    let full = self.egui.end_pass();
    let frame_input = input::finish_frame(&self.egui);
    if let Some(origin_generation) = origin_generation {
      crate::platform::win32::publish_interactive_snapshot(
        self.hwnd,
        origin_generation,
        crate::platform::win32::pixels_per_point(self.hwnd),
        &frame_input.regions,
        frame_input.wants_keyboard
      );
    }
    let (output, platform, _viewports) = egui_directx11::split_output(full);
    if let Some(origin_generation) = origin_generation {
      crate::platform::win32::marshal_platform_output(self.hwnd, origin_generation, platform);
    }
    if let Some(rtv_ref) = rtv.as_ref() {
      let render_result = self.graphics.render(
        &self.egui,
        rtv_ref,
        output,
        crate::platform::win32::pixels_per_point(self.hwnd)
      );
      let _ = rtv.take();
      if render_result? {
        self.draw_count += 1;
      }
    }
    let _ = rtv.take();
    Ok(FrameCompletion::Completed)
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
