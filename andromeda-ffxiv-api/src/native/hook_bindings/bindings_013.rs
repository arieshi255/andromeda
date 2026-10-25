//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bfd21ffe6134Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::EventObject,
  *mut *mut crate::native::client::game::event::EventHandler
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bfd21ffe6134 {
  type Function = Binding_bfd21ffe6134Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4c85281431feFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::EventObject, u32, u32, u64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4c85281431fe {
  type Function = Binding_4c85281431feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dfa7e4189ad5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::EventObject, u16, u8, u64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dfa7e4189ad5 {
  type Function = Binding_dfa7e4189ad5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_14a362f316b3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::EventObject, u16, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_14a362f316b3 {
  type Function = Binding_14a362f316b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5514046f723Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5514046f723 {
  type Function = Binding_d5514046f723Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_223e27e7b886Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject,
  u8
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_223e27e7b886 {
  type Function = Binding_223e27e7b886Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e2bc2a151fe1Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e2bc2a151fe1 {
  type Function = Binding_e2bc2a151fe1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4e79abc36a14Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject
) -> *mut crate::native::client::game::character::Character;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4e79abc36a14 {
  type Function = Binding_4e79abc36a14Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7e13b8e29a7Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::common::math::Vector3
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7e13b8e29a7 {
  type Function = Binding_a7e13b8e29a7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_87f740aab8cbFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::object::GameObject
  ) -> *mut crate::native::client::graphics::scene::CharacterBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_87f740aab8cb {
  type Function = Binding_87f740aab8cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5ae9e9baa3ceFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject
) -> *mut crate::native::client::graphics::scene::DrawObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5ae9e9baa3ce {
  type Function = Binding_5ae9e9baa3ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8191fe7f7fd1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject,
  *mut *mut crate::native::client::game::event::EventHandler
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8191fe7f7fd1 {
  type Function = Binding_8191fe7f7fd1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7642c6ce548bFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7642c6ce548b {
  type Function = Binding_7642c6ce548bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e9215b3273beFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e9215b3273be {
  type Function = Binding_e9215b3273beFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c1db5a25c631Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c1db5a25c631 {
  type Function = Binding_c1db5a25c631Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d7da04b30392Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d7da04b30392 {
  type Function = Binding_d7da04b30392Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7addb16d031aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::common::math::Vector3
) -> *mut crate::native::common::math::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7addb16d031a {
  type Function = Binding_7addb16d031aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9179d54df536Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9179d54df536 {
  type Function = Binding_9179d54df536Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96d78e30c514Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject
) -> *mut crate::native::common::math::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96d78e30c514 {
  type Function = Binding_96d78e30c514Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a43c28590bc6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject, u8) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a43c28590bc6 {
  type Function = Binding_a43c28590bc6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_45d4d5df0afbFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_45d4d5df0afb {
  type Function = Binding_45d4d5df0afbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cec4b996dcb4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::client::graphics::Ray,
  *mut crate::native::common::math::Vector3,
  *mut u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cec4b996dcb4 {
  type Function = Binding_cec4b996dcb4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4cb4b3a54f94Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4cb4b3a54f94 {
  type Function = Binding_4cb4b3a54f94Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_608efeba16ebFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_608efeba16eb {
  type Function = Binding_608efeba16ebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ecb8de7def12Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ecb8de7def12 {
  type Function = Binding_ecb8de7def12Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_86d5d9d9fe1eFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_86d5d9d9fe1e {
  type Function = Binding_86d5d9d9fe1eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2ffde339cd02Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2ffde339cd02 {
  type Function = Binding_2ffde339cd02Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8bf7f04ec945Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8bf7f04ec945 {
  type Function = Binding_8bf7f04ec945Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_306ba1755b2eFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_306ba1755b2e {
  type Function = Binding_306ba1755b2eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ea5823727234Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject, u32, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ea5823727234 {
  type Function = Binding_ea5823727234Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d66bc1497465Fn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d66bc1497465 {
  type Function = Binding_d66bc1497465Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d4a9a7363a2dFn = unsafe extern "win64" fn(*mut crate::native::client::game::object::GameObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d4a9a7363a2d {
  type Function = Binding_d4a9a7363a2dFn;
}
