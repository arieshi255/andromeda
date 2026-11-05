//! DX11 swapchain leases and render-resource ownership.

use std::sync::{Arc, Condvar, Mutex};
use std::thread::ThreadId;
use windows::Win32::{
  Foundation::HWND,
  Graphics::{
    Direct3D11::{ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView},
    Dxgi::IDXGISwapChain
  }
};
use windows_core::Interface;
use windows_core::Result;

use super::{
  state_guard::Dx11StateGuard,
  targets::{TargetMetadata, dx11_device_identity}
};
use crate::exports::{PresentFn, ResizeBuffersFn};

/// Present-thread owner of the DX11 device/context and egui renderer.
/// `UiHost` keeps exactly one value of this type; RTV creation, renderer
/// lifetime, state backup/restoration, and resource reset stay behind this
/// graphics facade.
pub(crate) struct Dx11RenderResources {
  device: ID3D11Device,
  context: ID3D11DeviceContext,
  renderer: Option<egui_directx11::Renderer>
}

impl Dx11RenderResources {
  pub(crate) fn new(device: ID3D11Device, context: ID3D11DeviceContext) -> Self {
    Self {
      device,
      context,
      renderer: None
    }
  }

  pub(crate) fn device_identity(&self) -> usize {
    dx11_device_identity(&self.device)
  }

  pub(crate) fn reset(&mut self) {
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

  pub(crate) fn render(
    &mut self,
    egui: &egui::Context,
    rtv: &ID3D11RenderTargetView,
    output: egui_directx11::RendererOutput,
    pixels_per_point: f32
  ) -> Result<bool> {
    if Dx11StateGuard::has_backbuffer_conflict(&self.context, rtv) {
      return Ok(false);
    }
    let Some(renderer) = self.renderer.as_mut() else {
      return Ok(false);
    };
    let guard = Dx11StateGuard::capture(&self.context);
    guard.disable_renderer_conflicting_stages();
    let result = renderer.render(&self.context, rtv, egui, output, pixels_per_point);
    drop(guard);
    result.map(|_| true)
  }
}

pub(crate) struct ResizeGate {
  state: Mutex<ResizeState>,
  changed: Condvar
}

#[derive(Clone, Copy)]
enum ResizeState {
  Open {
    owner: Option<ThreadId>
  },
  Draining {
    present_owner: Option<ThreadId>,
    resize_owner: ThreadId
  },
  Resizing {
    owner: ThreadId
  },
  Suspended {
    present_owner: Option<ThreadId>
  },
  Disabled {
    present_owner: Option<ThreadId>
  }
}

impl ResizeGate {
  pub(crate) fn new() -> Self {
    Self {
      state: Mutex::new(ResizeState::Open { owner: None }),
      changed: Condvar::new()
    }
  }

  pub(crate) fn acquire_present(self: &Arc<Self>) -> Option<PresentLease> {
    let mut state = self.state.lock().ok()?;
    match *state {
      ResizeState::Open { owner: None } => {
        *state = ResizeState::Open {
          owner: Some(std::thread::current().id())
        };
        Some(PresentLease {
          gate: Arc::clone(self),
          owner_thread: std::marker::PhantomData
        })
      }
      ResizeState::Open { owner: Some(_) } |
      ResizeState::Draining { .. } |
      ResizeState::Resizing { .. } |
      ResizeState::Suspended { .. } |
      ResizeState::Disabled { .. } => None
    }
  }

  /// Begin a resize, waiting for a frame on another thread to drain.  A
  /// resize called recursively by the Present owner cannot safely release the
  /// current frame's references, so it is rejected and the caller must still
  /// forward the original call unchanged. Plugin callbacks must not call
  /// ResizeBuffers/original ResizeBuffers during their frame callback.
  pub(crate) fn begin_resize(&self) -> ResizeBegin {
    let current = std::thread::current().id();
    let mut state = match self.state.lock() {
      Ok(state) => state,
      Err(_) => return ResizeBegin::Rejected
    };
    loop {
      match *state {
        ResizeState::Open { owner: None } | ResizeState::Suspended { .. } => {
          *state = ResizeState::Resizing { owner: current };
          return ResizeBegin::Owned;
        }
        ResizeState::Disabled { .. } => return ResizeBegin::Rejected,
        ResizeState::Open { owner: Some(owner) } if owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Open {
          owner: Some(present_owner)
        } => {
          *state = ResizeState::Draining {
            present_owner: Some(present_owner),
            resize_owner: current
          };
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Draining {
          present_owner: None,
          resize_owner
        } if resize_owner == current => {
          *state = ResizeState::Resizing { owner: resize_owner };
          return ResizeBegin::Owned;
        }
        ResizeState::Draining {
          present_owner: None, ..
        } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Draining {
          present_owner: Some(owner),
          resize_owner
        } if resize_owner == current || owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Draining { .. } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
        ResizeState::Resizing { owner } if owner == current => {
          return ResizeBegin::Rejected;
        }
        ResizeState::Resizing { .. } => {
          state = match self.changed.wait(state) {
            Ok(state) => state,
            Err(_) => return ResizeBegin::Rejected
          };
        }
      }
    }
  }

  pub(crate) fn finish_resize(&self, succeeded: bool) {
    if let Ok(mut state) = self.state.lock() {
      *state = match *state {
        // A nested ResizeBuffers1 may permanently disable the chain while
        // the ordinary outer resize is still forwarding.  The outer success
        // must never reopen that chain.
        ResizeState::Disabled { present_owner } => ResizeState::Disabled { present_owner },
        _ if succeeded => ResizeState::Open { owner: None },
        _ => ResizeState::Suspended { present_owner: None }
      };
      self.changed.notify_all();
    }
  }

  pub(crate) fn suspend(&self) {
    if let Ok(mut state) = self.state.lock() {
      let owner = match *state {
        ResizeState::Open { owner } => owner,
        ResizeState::Draining { present_owner, .. } => present_owner,
        // A resize owner is not a Present lease; it must not block the
        // permanently disabled forward-only path after the outer call drains.
        ResizeState::Resizing { .. } => None,
        ResizeState::Suspended { present_owner } | ResizeState::Disabled { present_owner } => present_owner
      };
      *state = ResizeState::Disabled { present_owner: owner };
      self.changed.notify_all();
    }
  }

  pub(crate) fn disable_permanently(&self) {
    if let Ok(mut state) = self.state.lock() {
      let owner = match *state {
        ResizeState::Open { owner } => owner,
        ResizeState::Draining { present_owner, .. } => present_owner,
        ResizeState::Resizing { .. } => None,
        ResizeState::Suspended { present_owner } | ResizeState::Disabled { present_owner } => present_owner
      };
      *state = ResizeState::Disabled { present_owner: owner };
      self.changed.notify_all();
    }
  }
}

pub(crate) enum ResizeBegin {
  Owned,
  Rejected
}

pub(crate) struct PresentLease {
  gate: Arc<ResizeGate>,
  // Selection uses this lease as proof that the calling thread owns the frame.
  // Neither the lease nor a reference to it may migrate to another thread.
  owner_thread: std::marker::PhantomData<std::rc::Rc<()>>
}

impl Drop for PresentLease {
  fn drop(&mut self) {
    if let Ok(mut state) = self.gate.state.lock() {
      match &mut *state {
        ResizeState::Open { owner } if owner.is_some() => {
          *owner = None;
          self.gate.changed.notify_all();
        }
        ResizeState::Draining { present_owner, .. } if present_owner.is_some() => {
          *present_owner = None;
          self.gate.changed.notify_all();
        }
        ResizeState::Suspended { present_owner } | ResizeState::Disabled { present_owner } => {
          *present_owner = None;
          self.gate.changed.notify_all();
        }
        _ => {}
      }
    }
  }
}

pub(crate) struct DX11Swapchain {
  pub swapchain: IDXGISwapChain,
  pub device: ID3D11Device,
  pub context: ID3D11DeviceContext,
  pub hwnd: HWND,
  pub generation: u64,
  pub device_identity: usize,
  pub original_present: PresentFn,
  pub original_resize: Option<ResizeBuffersFn>,
  pub(crate) lease: PresentLease
}
impl DX11Swapchain {
  pub unsafe fn from_present(this: *mut IDXGISwapChain, meta: TargetMetadata) -> Option<Self> {
    use super::diagnostics;
    let Some(lease) = meta.gate.acquire_present() else {
      diagnostics::detail(3, meta.key, "present-lease-unavailable", || {
        format!("generation={} resize gate blocked or suspended", meta.generation)
      });
      return None;
    };
    let sc = IDXGISwapChain::from_raw_borrowed(&(this as *mut _))?.clone();
    let device = sc
      .GetDevice::<ID3D11Device>()
      .map_err(|error| {
        diagnostics::detail(3, meta.key, "get-device-error", || format!("{error:?}"));
      })
      .ok()?;
    if dx11_device_identity(&device) != meta.device_identity {
      diagnostics::detail(3, meta.key, "device-identity-mismatch", || {
        format!("expected={:#x}", meta.device_identity)
      });
      return None;
    }
    let context = device
      .GetImmediateContext()
      .map_err(|error| {
        diagnostics::detail(3, meta.key, "get-context-error", || format!("{error:?}"));
      })
      .ok()?;
    diagnostics::detail(3, meta.key, "present-resources-ready", || {
      format!("generation={}", meta.generation)
    });
    Some(Self {
      swapchain: sc,
      device,
      context,
      hwnd: HWND(meta.hwnd as _),
      generation: meta.generation,
      device_identity: meta.device_identity,
      original_present: meta.present,
      original_resize: meta.resize,
      lease
    })
  }
  pub(crate) fn key(&self) -> usize {
    self.swapchain.as_raw() as usize
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::{
    sync::{Arc, Barrier, mpsc::channel},
    thread
  };
  #[test]
  fn resize_gate_rejects_owner_and_suspends_after_failed_resize() {
    let gate = Arc::new(ResizeGate::new());
    let lease = gate.acquire_present().expect("present lease");
    assert!(matches!(gate.begin_resize(), ResizeBegin::Rejected));
    drop(lease);

    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(false);
    assert!(gate.acquire_present().is_none());
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(true);
    assert!(gate.acquire_present().is_some());
  }

  #[test]
  fn permanent_suspend_retains_frame_owner_and_never_reopens() {
    let gate = Arc::new(ResizeGate::new());
    let lease = gate.acquire_present().expect("present lease");
    gate.suspend();
    assert!(gate.acquire_present().is_none());
    drop(lease);
    assert!(matches!(gate.begin_resize(), ResizeBegin::Rejected));
    assert!(gate.acquire_present().is_none());
  }

  #[test]
  fn failed_resize_suspend_can_recover_only_through_supported_resize() {
    let gate = Arc::new(ResizeGate::new());
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(false);
    assert!(gate.acquire_present().is_none());
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.finish_resize(true);
    assert!(gate.acquire_present().is_some());
  }

  #[test]
  fn nested_ordinary_resize_cannot_reopen_resize_buffers1_disabled_gate() {
    let gate = Arc::new(ResizeGate::new());
    assert!(matches!(gate.begin_resize(), ResizeBegin::Owned));
    gate.disable_permanently();
    gate.finish_resize(true);
    assert!(matches!(gate.begin_resize(), ResizeBegin::Rejected));
    assert!(gate.acquire_present().is_none());
  }

  #[test]
  fn resize_gate_rejects_overlapping_present_without_sleeping() {
    let gate = Arc::new(ResizeGate::new());
    let first = gate.acquire_present().expect("first Present owner");
    let barrier = Arc::new(Barrier::new(2));
    let other_gate = Arc::clone(&gate);
    let other_barrier = Arc::clone(&barrier);
    let other = thread::spawn(move || {
      other_barrier.wait();
      other_gate.acquire_present().is_none()
    });
    barrier.wait();
    assert!(other.join().expect("overlap worker"));
    drop(first);
  }

  #[test]
  fn resize_gate_drains_other_owner_without_polling() {
    let gate = Arc::new(ResizeGate::new());
    let first = gate.acquire_present().expect("first Present owner");
    let (started, ready) = channel();
    let other_gate = Arc::clone(&gate);
    let worker = thread::spawn(move || {
      started.send(()).expect("resize worker start");
      let result = other_gate.begin_resize();
      other_gate.finish_resize(true);
      result
    });
    ready.recv().expect("resize worker started");
    drop(first);
    assert!(matches!(worker.join().expect("resize worker"), ResizeBegin::Owned));
  }
}
