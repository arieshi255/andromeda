//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_daf7c2889c01Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::Camera
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_daf7c2889c01 {
  type Function = Binding_daf7c2889c01Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_445d5c17e6e1Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_445d5c17e6e1 {
  type Function = Binding_445d5c17e6e1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2ac61dd9feaFn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2ac61dd9fea {
  type Function = Binding_b2ac61dd9feaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c91cc2e7fa00Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c91cc2e7fa00 {
  type Function = Binding_c91cc2e7fa00Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_59735356137eFn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_59735356137e {
  type Function = Binding_59735356137eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b29cae3b277eFn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b29cae3b277e {
  type Function = Binding_b29cae3b277eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8820c3a240a4Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8820c3a240a4 {
  type Function = Binding_8820c3a240a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_97d653d420c3Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_97d653d420c3 {
  type Function = Binding_97d653d420c3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0937642f4412Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0937642f4412 {
  type Function = Binding_0937642f4412Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4f86845d18f7Fn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4f86845d18f7 {
  type Function = Binding_4f86845d18f7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66f098571a94Fn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66f098571a94 {
  type Function = Binding_66f098571a94Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7743d826fa63Fn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7743d826fa63 {
  type Function = Binding_7743d826fa63Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4416ce20334bFn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4416ce20334b {
  type Function = Binding_4416ce20334bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1cee47285906Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::CameraBase,
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::common::math::Vector3,
  *mut crate::native::common::math::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1cee47285906 {
  type Function = Binding_1cee47285906Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_70a5a97179aaFn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_70a5a97179aa {
  type Function = Binding_70a5a97179aaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a4aa2020476eFn = unsafe extern "win64" fn(*mut crate::native::client::game::CameraBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a4aa2020476e {
  type Function = Binding_a4aa2020476eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6902abffb848Fn = unsafe extern "win64" fn(
  u32,
  *mut crate::native::client::game::character::Character,
  *mut crate::native::interop::framework::Vector3,
  *mut crate::native::client::game::character::action_effect_handler_members::Header,
  *mut crate::native::client::game::character::action_effect_handler_members::TargetEffects,
  *mut crate::native::client::game::object::GameObjectId
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6902abffb848 {
  type Function = Binding_6902abffb848Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_662ba1f4bd6dFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::BattleChara, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_662ba1f4bd6d {
  type Function = Binding_662ba1f4bd6dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2050a71a1296Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::character::Character
  ) -> *mut crate::native::client::game::character::ActionEffectHandler;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2050a71a1296 {
  type Function = Binding_2050a71a1296Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7fb331a06148Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::character::CastInfo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7fb331a06148 {
  type Function = Binding_7fb331a06148Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_223a2652f056Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::character::CastInfo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_223a2652f056 {
  type Function = Binding_223a2652f056Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6d033ec0865cFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::character::ForayInfo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6d033ec0865c {
  type Function = Binding_6d033ec0865cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f0f1cb287737Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::character::ForayInfo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f0f1cb287737 {
  type Function = Binding_f0f1cb287737Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3371ce315e7aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::character::Character;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3371ce315e7a {
  type Function = Binding_3371ce315e7aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_389b3bc49bf2Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::character::Character
  )
    -> *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_client_ui_misc_screenlogentry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_389b3bc49bf2 {
  type Function = Binding_389b3bc49bf2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd93c62393ceFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::StatusManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd93c62393ce {
  type Function = Binding_fd93c62393ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5c4d2bfe670dFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character
) -> *mut crate::native::client::game::StatusManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5c4d2bfe670d {
  type Function = Binding_5c4d2bfe670dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7b0a2463129Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7b0a2463129 {
  type Function = Binding_a7b0a2463129Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6d7964f281a7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6d7964f281a7 {
  type Function = Binding_6d7964f281a7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8de216b1d139Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8de216b1d139 {
  type Function = Binding_8de216b1d139Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_42a4d1887fb1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_42a4d1887fb1 {
  type Function = Binding_42a4d1887fb1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_be2c063603ccFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_be2c063603cc {
  type Function = Binding_be2c063603ccFn;
}
