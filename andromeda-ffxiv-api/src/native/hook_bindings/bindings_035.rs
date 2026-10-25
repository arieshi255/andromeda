//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3d48f4111f38Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::EnvironmentManager, i16, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3d48f4111f38 {
  type Function = Binding_3d48f4111f38Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_28ed21252f58Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::framework::JobListInterface,
    *mut crate::native::client::system::framework::job_list_interface_members::JobDescriptor
  )
    -> *mut crate::native::client::system::framework::job_list_interface_members::JobDescriptor;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_28ed21252f58 {
  type Function = Binding_28ed21252f58Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b5c623340d7bFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::JobListInterface) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b5c623340d7b {
  type Function = Binding_b5c623340d7bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_53760e04a5ceFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::JobListInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_53760e04a5ce {
  type Function = Binding_53760e04a5ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d7a69947e139Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::JobListInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d7a69947e139 {
  type Function = Binding_d7a69947e139Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_666452b7abc9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::Task, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_666452b7abc9 {
  type Function = Binding_666452b7abc9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_65f520cffb49Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::task_manager_members::JobPool) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_65f520cffb49 {
  type Function = Binding_65f520cffb49Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_11fe65a6ca10Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::ClipBoardInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_11fe65a6ca10 {
  type Function = Binding_11fe65a6ca10Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a9f3394074a1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::input::ClipBoardInterface
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a9f3394074a1 {
  type Function = Binding_a9f3394074a1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bbee8529342eFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::input::ClipBoardInterface,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bbee8529342e {
  type Function = Binding_bbee8529342eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_90db73b32b0fFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::input::ClipBoardInterface,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_90db73b32b0f {
  type Function = Binding_90db73b32b0fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d171493adbe0Fn = unsafe extern "win64" fn(isize, u32, isize, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d171493adbe0 {
  type Function = Binding_d171493adbe0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_08b81eaf5d0eFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::KeyboardDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_08b81eaf5d0e {
  type Function = Binding_08b81eaf5d0eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_73564559ef91Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::input::KeyboardDeviceInterface,
    u8
  ) -> *mut crate::native::client::system::input::KeyboardDeviceInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_73564559ef91 {
  type Function = Binding_73564559ef91Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b60bbc2b0171Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::input::KeyboardDeviceInterface
  ) -> *mut crate::native::client::system::input::KeyboardInputData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b60bbc2b0171 {
  type Function = Binding_b60bbc2b0171Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e56c1d4d5d4cFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::KeyboardDeviceInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e56c1d4d5d4c {
  type Function = Binding_e56c1d4d5d4cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1bac2a4a7e7fFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::KeyboardDeviceInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1bac2a4a7e7f {
  type Function = Binding_1bac2a4a7e7fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_145f62754c80Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::KeyboardDeviceInterface, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_145f62754c80 {
  type Function = Binding_145f62754c80Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b47617344538Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::KeyboardDeviceInterface, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b47617344538 {
  type Function = Binding_b47617344538Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_047581e92825Fn = unsafe extern "win64" fn(isize, u32, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_047581e92825 {
  type Function = Binding_047581e92825Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fcfe49a33ba5Fn = unsafe extern "win64" fn(i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fcfe49a33ba5 {
  type Function = Binding_fcfe49a33ba5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c09d247f9106Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::MouseDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c09d247f9106 {
  type Function = Binding_c09d247f9106Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e2c6566c5e28Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::input::MouseDeviceInterface,
    u8
  ) -> *mut crate::native::client::system::input::MouseDeviceInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e2c6566c5e28 {
  type Function = Binding_e2c6566c5e28Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aeea3ad76ba6Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::system::input::MouseDeviceInterface
  ) -> *mut crate::native::client::system::input::CursorInputData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aeea3ad76ba6 {
  type Function = Binding_aeea3ad76ba6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_106a7db8615fFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::MouseDeviceInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_106a7db8615f {
  type Function = Binding_106a7db8615fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f7c874eec46aFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::MouseDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f7c874eec46a {
  type Function = Binding_f7c874eec46aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1ad7ea27f02fFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::MouseDeviceInterface, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1ad7ea27f02f {
  type Function = Binding_1ad7ea27f02fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_57bdfc08e027Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::MouseDeviceInterface, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_57bdfc08e027 {
  type Function = Binding_57bdfc08e027Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a968adc729e1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::PadDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a968adc729e1 {
  type Function = Binding_a968adc729e1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_60924713e18cFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::PadDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_60924713e18c {
  type Function = Binding_60924713e18cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_80710d2432e9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::PadDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_80710d2432e9 {
  type Function = Binding_80710d2432e9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_81457e5f140bFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::input::PadDeviceInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_81457e5f140b {
  type Function = Binding_81457e5f140bFn;
}
