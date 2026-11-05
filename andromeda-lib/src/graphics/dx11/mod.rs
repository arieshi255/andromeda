//! Canonical DX11 graphics ownership boundary.
//!
//! Discovery, immutable continuations, factory/swapchain hooks, target
//! lifetime, render resources, and state restoration stay behind this facade.

pub(crate) mod continuations;
mod creation_handoff;
pub(crate) mod diagnostics;
mod discovery;
mod factory_hooks;
mod late_capture;
pub(crate) mod resources;
mod state_guard;
mod swapchain_hooks;
mod targets;

pub(crate) use discovery::{dx11_armed_hook_count, dx11_arming_state, try_install_dx11_hooks_with_preparation};
pub(crate) use factory_hooks::{
  d3d11_create_device_and_swapchain_hook, d3d11_create_device_hook, dxgi_create_factory_hook,
  dxgi_create_factory1_hook, dxgi_create_factory2_hook
};
pub(crate) use late_capture::{
  eligible as late_capture_eligible, ensure_present1_hook, probe_and_arm, publish_eligible
};
pub(crate) use resources::{DX11Swapchain, Dx11RenderResources, PresentLease, ResizeBegin, ResizeGate};
pub(crate) use swapchain_hooks::{create_swapchain_for_hwnd_hook, create_swapchain_hook};
pub(crate) use swapchain_hooks::{
  dxgi_present_hook, dxgi_present1_hook, dxgi_release_hook, dxgi_resize_buffers_hook, dxgi_resize_buffers1_hook
};
pub(crate) use targets::{
  Backend, TargetMetadata, acknowledge_thread_host_retirement, candidate_dx11_target, candidate_target,
  dx11_device_identity, find_dx11, next_swapchain_creation_ticket, next_target_generation, register_swapchain,
  retire_swapchain, retire_window, thread_host_needs_retirement
};
#[cfg(feature = "dx12")]
pub(crate) use targets::{candidate_dx12_target, find_dx12};
