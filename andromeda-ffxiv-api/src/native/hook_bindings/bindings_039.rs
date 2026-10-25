//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de7b0fbbe8efFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) -> *mut crate::native::client::layout_engine::ILayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de7b0fbbe8ef {
  type Function = Binding_de7b0fbbe8efFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_affb00c4f00dFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_affb00c4f00d {
  type Function = Binding_affb00c4f00dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9cabd4f5f356Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9cabd4f5f356 {
  type Function = Binding_9cabd4f5f356Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35e6e8cff0cbFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::instance::LayoutSharedGroupObject,
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35e6e8cff0cb {
  type Function = Binding_35e6e8cff0cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_67b3d7a2ee67Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::scheduler::resource::SchedulerResource,
  *mut u32
) -> *mut u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_67b3d7a2ee67 {
  type Function = Binding_67b3d7a2ee67Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d40a22d08eabFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::scheduler::ScheduleManagement,
    *mut u8,
    u32,
    u8
  ) -> *mut crate::native::client::system::scheduler::base::CutSceneController;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d40a22d08eab {
  type Function = Binding_d40a22d08eabFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_743bb7732e78Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::scheduler::ScheduleManagement) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_743bb7732e78 {
  type Function = Binding_743bb7732e78Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_46839fa3d7f3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::string::Utf8String) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_46839fa3d7f3 {
  type Function = Binding_46839fa3d7f3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_40bdb3575ae2Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_40bdb3575ae2 {
  type Function = Binding_40bdb3575ae2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2c5432945deeFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2c5432945dee {
  type Function = Binding_2c5432945deeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb89511d775cFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u64,
  i64
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb89511d775c {
  type Function = Binding_bb89511d775cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_468365974658Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut u8,
  usize
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_468365974658 {
  type Function = Binding_468365974658Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_173e5e4ab584Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_173e5e4ab584 {
  type Function = Binding_173e5e4ab584Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4996d130d351Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::string::Utf8String) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4996d130d351 {
  type Function = Binding_4996d130d351Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_26fbae4abaf1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_26fbae4abaf1 {
  type Function = Binding_26fbae4abaf1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_22c9ad3318ebFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u64,
  u8
) -> i64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_22c9ad3318eb {
  type Function = Binding_22c9ad3318ebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b395dcdde028Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u64,
  u8
) -> i64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b395dcdde028 {
  type Function = Binding_b395dcdde028Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e3838bd1dbb0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::string::Utf8String, u64) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e3838bd1dbb0 {
  type Function = Binding_e3838bd1dbb0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a08231c5322dFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::string::Utf8String, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a08231c5322d {
  type Function = Binding_a08231c5322dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_94ab88040f03Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u64
) -> i64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_94ab88040f03 {
  type Function = Binding_94ab88040f03Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6a0997adf087Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6a0997adf087 {
  type Function = Binding_6a0997adf087Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c5e8d705710Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  isize,
  u64,
  i64
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c5e8d705710 {
  type Function = Binding_1c5e8d705710Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9c6b1f37b129Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::string::Utf8String, i32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9c6b1f37b129 {
  type Function = Binding_9c6b1f37b129Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7f37c0df76edFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7f37c0df76ed {
  type Function = Binding_7f37c0df76edFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2cf231a1569fFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::string::Utf8String,
  u8,
  u8,
  u8,
  *mut u8
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2cf231a1569f {
  type Function = Binding_2cf231a1569fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3eab5da7f7dcFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::threading::Thread,
  u8
) -> *mut crate::native::client::system::threading::Thread;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3eab5da7f7dc {
  type Function = Binding_3eab5da7f7dcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5a0f981ba6a4Fn = unsafe extern "win64" fn(*mut crate::native::client::system::threading::Thread) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5a0f981ba6a4 {
  type Function = Binding_5a0f981ba6a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7d03b82980d6Fn = unsafe extern "win64" fn(*mut crate::native::client::system::threading::Thread) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7d03b82980d6 {
  type Function = Binding_7d03b82980d6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_caf703468ce3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonAOZNotebook, i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_caf703468ce3 {
  type Function = Binding_caf703468ce3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4b32007dd96cFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonActionBarBase, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4b32007dd96c {
  type Function = Binding_4b32007dd96cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_98e2cdb91db2Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonActionBarBase,
  *mut crate::native::component::gui::AtkResNode,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::component::gui::StringArrayData,
  i32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_98e2cdb91db2 {
  type Function = Binding_98e2cdb91db2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_97c4ce9a9cf8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonActionBarBase,
  *mut crate::native::client::ui::ActionBarSlot,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::component::gui::StringArrayData,
  i32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_97c4ce9a9cf8 {
  type Function = Binding_97c4ce9a9cf8Fn;
}
