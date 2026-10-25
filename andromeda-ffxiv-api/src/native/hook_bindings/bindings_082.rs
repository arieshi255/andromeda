//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_444392e9cf3eFn = unsafe extern "win64" fn(
  *mut crate::native::component::steam_api::SteamCallbackBase,
  *mut core::ffi::c_void,
  u8,
  i64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_444392e9cf3e {
  type Function = Binding_444392e9cf3eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fcb667bc91dcFn =
  unsafe extern "win64" fn(
    *mut crate::native::component::text::localize_members::Noun,
    u8
  ) -> *mut crate::native::component::text::localize_members::Noun;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fcb667bc91dc {
  type Function = Binding_fcb667bc91dcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b9e338c3506cFn = unsafe extern "win64" fn(
  *mut crate::native::component::text::localize_members::Noun,
  *mut crate::native::client::system::string::Utf8String
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b9e338c3506c {
  type Function = Binding_b9e338c3506cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bdad795339caFn = unsafe extern "win64" fn(
  *mut crate::native::component::text::localize_members::Noun,
  *mut crate::native::component::text::localize_members::NounParams,
  *mut crate::native::client::system::string::Utf8String
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bdad795339ca {
  type Function = Binding_bdad795339caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_46c9f8538817Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::Localize,
  *mut crate::native::component::text::localize_members::NounParams,
  *mut crate::native::client::system::string::Utf8String
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_46c9f8538817 {
  type Function = Binding_46c9f8538817Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7bd551529050Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::MacroEncoder,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u8,
  *mut i32
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7bd551529050 {
  type Function = Binding_7bd551529050Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_abca9d271be8Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::text_checker_members::ExecNonMacroFunc,
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_abca9d271be8 {
  type Function = Binding_abca9d271be8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c5378c0c433Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::TextModule,
  *mut crate::native::common::component::excel::ExcelSheet,
  i32,
  i32,
  *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  *mut crate::native::client::system::string::Utf8String,
  u8
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c5378c0c433 {
  type Function = Binding_7c5378c0c433Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2f24205a907aFn = unsafe extern "win64" fn(
  *mut crate::native::component::text::TextModuleInterface,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2f24205a907a {
  type Function = Binding_2f24205a907aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5e0e947d6d13Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::TextModuleInterface,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  *mut crate::native::client::system::string::Utf8String
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5e0e947d6d13 {
  type Function = Binding_5e0e947d6d13Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b02b2ba1f8cbFn =
  unsafe extern "win64" fn(
    *mut crate::native::component::text::TextModuleInterface
  )
    -> *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b02b2ba1f8cb {
  type Function = Binding_b02b2ba1f8cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_02447f235c41Fn = unsafe extern "win64" fn(
  *mut crate::native::component::text::TextModuleInterface,
  *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_02447f235c41 {
  type Function = Binding_02447f235c41Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b3bd18521b9bFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl) -> *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b3bd18521b9b {
  type Function = Binding_b3bd18521b9bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3c6ea70ac89cFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, u8) -> *mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3c6ea70ac89c {
  type Function = Binding_3c6ea70ac89cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b84ff3167fe1Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b84ff3167fe1 {
  type Function = Binding_b84ff3167fe1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b766d34543b5Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b766d34543b5 {
  type Function = Binding_b766d34543b5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_512f1b77d453Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_512f1b77d453 {
  type Function = Binding_512f1b77d453Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2b0cf05e170bFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::control::default::hka_default_animation_control_members::hkaDefaultAnimationControlListener, *mut crate::native::havok::animation::playback::control::default::hkaDefaultAnimationControl, f32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2b0cf05e170b {
  type Function = Binding_2b0cf05e170bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d04adffd79a9Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::animation::playback::control::hkaAnimationControl,
    *mut crate::native::havok::animation::animation::hkaAnimationBinding
  ) -> *mut crate::native::havok::animation::playback::control::hkaAnimationControl;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d04adffd79a9 {
  type Function = Binding_d04adffd79a9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e283ae9360e7Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::control::hkaAnimationControl,
  *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e283ae9360e7 {
  type Function = Binding_e283ae9360e7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ceca6fb9ee88Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener,
  *mut crate::native::havok::animation::playback::control::hkaAnimationControl
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ceca6fb9ee88 {
  type Function = Binding_ceca6fb9ee88Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8cf846090343Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener,
    u8
  ) -> *mut crate::native::havok::animation::playback::control::hkaAnimationControlListener;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8cf846090343 {
  type Function = Binding_8cf846090343Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_89f40c81f564Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
    *mut crate::native::havok::animation::rig::hkaSkeleton
  ) -> *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_89f40c81f564 {
  type Function = Binding_89f40c81f564Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_580172d0400dFn =
  unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::hkaAnimatedSkeleton) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_580172d0400d {
  type Function = Binding_580172d0400dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c240befbdc70Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::animation::playback::control::hkaAnimationControl
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c240befbdc70 {
  type Function = Binding_c240befbdc70Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2ac69443924Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  f32,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2ac69443924 {
  type Function = Binding_b2ac69443924Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_307e8605b6c2Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::animation::playback::control::hkaAnimationControl
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_307e8605b6c2 {
  type Function = Binding_307e8605b6c2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_294e4698baa0Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_294e4698baa0 {
  type Function = Binding_294e4698baa0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee44aee153eeFn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  u32,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  u32,
  *mut i16,
  *mut f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee44aee153ee {
  type Function = Binding_ee44aee153eeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c2dbce8694cFn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut i16,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c2dbce8694c {
  type Function = Binding_7c2dbce8694cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_419d827b6073Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut f32,
  *mut i16,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_419d827b6073 {
  type Function = Binding_419d827b6073Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9b6107c5446dFn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  u32,
  *mut f32,
  u32,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9b6107c5446d {
  type Function = Binding_9b6107c5446dFn;
}
