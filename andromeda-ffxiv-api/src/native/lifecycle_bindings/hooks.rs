//! Generated raw ABI hook associations for the lifecycle supplement.
#![allow(non_camel_case_types, dead_code)]
#![cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a307cf494866Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface, u32);
unsafe impl andromeda_native::support::HookBinding for super::metadata::Binding_a307cf494866 {
  type Function = Binding_a307cf494866Fn;
}
pub type Binding_7d5cf48eaa6aFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkEventListener,
  u8,
  u32,
  *mut core::ffi::c_void,
  *mut core::ffi::c_void
);
unsafe impl andromeda_native::support::HookBinding for super::metadata::Binding_7d5cf48eaa6a {
  type Function = Binding_7d5cf48eaa6aFn;
}
