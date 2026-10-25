//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bf7ef1037698Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::resource::handle::ResourceHandle,
  *mut core::ffi::c_void,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bf7ef1037698 {
  type Function = Binding_bf7ef1037698Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dc16f46df2c1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::ResourceHandle, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dc16f46df2c1 {
  type Function = Binding_dc16f46df2c1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_090510351431Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::ResourceHandle) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_090510351431 {
  type Function = Binding_090510351431Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8c4911c38d42Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::resource::handle::ResourceHandle,
  *mut crate::native::client::system::file::FileDescriptor,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8c4911c38d42 {
  type Function = Binding_8c4911c38d42Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_624670d70bd8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::resource::handle::ResourceHandle,
  *mut crate::native::client::system::file::FileDescriptor,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_624670d70bd8 {
  type Function = Binding_624670d70bd8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_86550005a3c3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::TerrainResourceHandle) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_86550005a3c3 {
  type Function = Binding_86550005a3c3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4b78f263fcffFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::TerrainResourceHandle) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4b78f263fcff {
  type Function = Binding_4b78f263fcffFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_817adc0ab311Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::resource::handle::TerrainResourceHandle
  ) -> *mut crate::native::client::system::resource::handle::TerrainGridCoordinates;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_817adc0ab311 {
  type Function = Binding_817adc0ab311Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d737f67035aeFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::TerrainResourceHandle) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d737f67035ae {
  type Function = Binding_d737f67035aeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ed8285619db2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::TerrainResourceHandle) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ed8285619db2 {
  type Function = Binding_ed8285619db2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5db8166ecfdFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::resource::handle::TerrainResourceHandle) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5db8166ecfd {
  type Function = Binding_d5db8166ecfdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2605c2a5b66Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::resource::ResourceEventListener
  ) -> *mut crate::native::client::system::resource::ResourceEventListener;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2605c2a5b66 {
  type Function = Binding_c2605c2a5b66Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9b01a17ceb83Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::resource::ResourceEventListener,
  *mut crate::native::client::system::resource::handle::ResourceHandle
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9b01a17ceb83 {
  type Function = Binding_9b01a17ceb83Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e57b19d2b212Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::resource::ResourceGraph,
    *mut crate::native::client::system::resource::ResourceCategory,
    *mut u32,
    *mut u32
  ) -> *mut crate::native::client::system::resource::handle::ResourceHandle;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e57b19d2b212 {
  type Function = Binding_e57b19d2b212Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d90945417efeFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::ActionTimelineManager,
    *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
    *mut core::ffi::c_void,
    *mut core::ffi::c_void
  ) -> *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d90945417efe {
  type Function = Binding_d90945417efeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2ec71e0495efFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::ActionTimelineManager,
    i32
  ) -> *mut crate::native::client::system::scheduler::TimelineGroup;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2ec71e0495ef {
  type Function = Binding_2ec71e0495efFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6f5cef5d5e5bFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::ActionTimelineManager,
  *mut crate::native::client::system::scheduler::action_timeline_manager_members::PreloadActionTmbInfo
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6f5cef5d5e5b {
  type Function = Binding_6f5cef5d5e5bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1991fecf5a57Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::base::SchedulerState,
    u8
  ) -> *mut crate::native::client::system::scheduler::base::SchedulerState;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1991fecf5a57 {
  type Function = Binding_1991fecf5a57Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4a828d0e4ba9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::base::SchedulerTimeline) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4a828d0e4ba9 {
  type Function = Binding_4a828d0e4ba9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dedd406cb2f0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::base::SchedulerTimeline) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dedd406cb2f0 {
  type Function = Binding_dedd406cb2f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_734118410874Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::base::SchedulerTimeline, f32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_734118410874 {
  type Function = Binding_734118410874Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f76c7c306059Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::base::TimelineController, i32, *mut u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f76c7c306059 {
  type Function = Binding_f76c7c306059Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dda2c045323dFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dda2c045323d {
  type Function = Binding_dda2c045323dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2978af6b2ef3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2978af6b2ef3 {
  type Function = Binding_2978af6b2ef3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3d28aeaa6b6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3d28aeaa6b6 {
  type Function = Binding_d3d28aeaa6b6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dffd6f696c10Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dffd6f696c10 {
  type Function = Binding_dffd6f696c10Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d76d760a6a25Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::clip::BaseClip,
  i32,
  *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d76d760a6a25 {
  type Function = Binding_d76d760a6a25Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c4af3039ad3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c4af3039ad3 {
  type Function = Binding_0c4af3039ad3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6025031643c9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::clip::BaseClip) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6025031643c9 {
  type Function = Binding_6025031643c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_80f5ce202c55Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::clip::InstanceContentTextClip,
  i32,
  *mut crate::native::component::gui::AtkValue,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_80f5ce202c55 {
  type Function = Binding_80f5ce202c55Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c7900729d82Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::clip::InstanceContentTextClip,
  *mut f32,
  *mut f32,
  *mut f32,
  *mut f32
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c7900729d82 {
  type Function = Binding_7c7900729d82Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4fb94b3c1454Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) -> *mut crate::native::client::layout_engine::ILayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4fb94b3c1454 {
  type Function = Binding_4fb94b3c1454Fn;
}
