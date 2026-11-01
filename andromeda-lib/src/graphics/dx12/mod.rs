//! Bounded, opt-in D3D12 support through D3D11On12.
//!
//! This module deliberately owns a private D3D11 immediate context and the
//! existing `egui_directx11::Renderer`.  It is a resource bridge and a test
//! gate, not a second hook/UI implementation.  In particular, acquiring a
//! wrapped resource does not insert a `PRESENT -> RENDER_TARGET` barrier.

mod bridge;
mod creation_scope;

mod present;

#[cfg(feature = "dx12-fixture")]
mod fixture;

pub(crate) use bridge::{Dx12Bridge, TextureShape, WrappedTarget};
pub(crate) use creation_scope::CreationScope;
pub(crate) use present::{
  Dx12Swapchain, QueueBinding, find_target, forward_native, install_swapchain, present_target, release_target,
  resize_target, resize_target1
};

pub(crate) fn current_frame_sequence() -> u64 {
  present::current_frame_sequence()
}

pub(crate) fn creation_scope_active() -> bool {
  CreationScope::active()
}

#[cfg(all(test, target_os = "windows"))]
mod native_tests;
