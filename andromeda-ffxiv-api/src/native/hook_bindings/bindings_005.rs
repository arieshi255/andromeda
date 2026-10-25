//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2ba6f4ccd21Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::EventFramework
  ) -> *mut crate::native::client::game::instance_content::PublicContentDirector;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2ba6f4ccd21 {
  type Function = Binding_c2ba6f4ccd21Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_905c87cc820bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventFramework, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_905c87cc820b {
  type Function = Binding_905c87cc820bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_98d7c3c31440Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventFramework,
  *mut crate::native::client::game::object::GameObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_98d7c3c31440 {
  type Function = Binding_98d7c3c31440Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_371748f48415Fn = unsafe extern "win64" fn(u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_371748f48415 {
  type Function = Binding_371748f48415Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_69e2bd6b1becFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventFramework, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_69e2bd6b1bec {
  type Function = Binding_69e2bd6b1becFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9614bf40a798Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventGPoseController,
  *mut crate::native::client::game::character::Character,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9614bf40a798 {
  type Function = Binding_9614bf40a798Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2b7f43465896Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2b7f43465896 {
  type Function = Binding_2b7f43465896Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d9424c2e3ff1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d9424c2e3ff1 {
  type Function = Binding_d9424c2e3ff1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ecaff89f2f36Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ecaff89f2f36 {
  type Function = Binding_ecaff89f2f36Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c83e170b9761Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c83e170b9761 {
  type Function = Binding_c83e170b9761Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5d32adb37f6eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventGPoseController,
  *mut crate::native::client::game::character::Character
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5d32adb37f6e {
  type Function = Binding_5d32adb37f6eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c957760b2ebbFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c957760b2ebb {
  type Function = Binding_c957760b2ebbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d96ca7c2b1e8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d96ca7c2b1e8 {
  type Function = Binding_d96ca7c2b1e8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6e36ae93c164Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventGPoseController, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6e36ae93c164 {
  type Function = Binding_6e36ae93c164Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cecb24052e60Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cecb24052e60 {
  type Function = Binding_cecb24052e60Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_310b3f848d86Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_310b3f848d86 {
  type Function = Binding_310b3f848d86Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bd928eb6b241Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  u8
) -> *mut crate::native::client::game::event::EventHandler;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bd928eb6b241 {
  type Function = Binding_bd928eb6b241Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bfeaaf56ec33Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u8, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bfeaaf56ec33 {
  type Function = Binding_bfeaaf56ec33Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e3b0f080906eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e3b0f080906e {
  type Function = Binding_e3b0f080906eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_515cc8d4b728Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_515cc8d4b728 {
  type Function = Binding_515cc8d4b728Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cdc620da7559Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cdc620da7559 {
  type Function = Binding_cdc620da7559Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_acf0b23d40adFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_acf0b23d40ad {
  type Function = Binding_acf0b23d40adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6357cdc39624Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, i32) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6357cdc39624 {
  type Function = Binding_6357cdc39624Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_666a64aa0f6eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_666a64aa0f6e {
  type Function = Binding_666a64aa0f6eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bdd834f669d9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bdd834f669d9 {
  type Function = Binding_bdd834f669d9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_670a46a18920Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_670a46a18920 {
  type Function = Binding_670a46a18920Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_33957d90133dFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, i32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_33957d90133d {
  type Function = Binding_33957d90133dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_72c28d68fa12Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_72c28d68fa12 {
  type Function = Binding_72c28d68fa12Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2fee96bcb2efFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2fee96bcb2ef {
  type Function = Binding_2fee96bcb2efFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0833d91ae1f7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0833d91ae1f7 {
  type Function = Binding_0833d91ae1f7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_51b405fc7c28Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_51b405fc7c28 {
  type Function = Binding_51b405fc7c28Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8e175ef40d66Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8e175ef40d66 {
  type Function = Binding_8e175ef40d66Fn;
}
