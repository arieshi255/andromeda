//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_92fdfcde4e9fFn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  u32,
  *mut f32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_92fdfcde4e9f {
  type Function = Binding_92fdfcde4e9fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6cb54acdc32cFn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::playback::hkaAnimatedSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  i16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6cb54acdc32c {
  type Function = Binding_6cb54acdc32cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7768e1b1508eFn =
  unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::hkaAnimatedSkeleton, *mut f32, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7768e1b1508e {
  type Function = Binding_7768e1b1508eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_87bb0fa0939eFn =
  unsafe extern "win64" fn(*mut crate::native::havok::animation::playback::hkaAnimatedSkeleton, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_87bb0fa0939e {
  type Function = Binding_87bb0fa0939eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b13c3fd10f64Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::animation::rig::hkaPose,
    i32
  ) -> *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b13c3fd10f64 {
  type Function = Binding_b13c3fd10f64Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_824feb5e15b7Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_824feb5e15b7 {
  type Function = Binding_824feb5e15b7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb990af4bfb2Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb990af4bfb2 {
  type Function = Binding_bb990af4bfb2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd3da27759e4Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd3da27759e4 {
  type Function = Binding_fd3da27759e4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dcffd844cfdeFn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::animation::rig::hkaPose,
    i32
  ) -> *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dcffd844cfde {
  type Function = Binding_dcffd844cfdeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f39914ec5891Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f39914ec5891 {
  type Function = Binding_f39914ec5891Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_df2b6060f01bFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_df2b6060f01b {
  type Function = Binding_df2b6060f01bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c31f12a8692Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c31f12a8692 {
  type Function = Binding_1c31f12a8692Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_886e65c4e779Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_886e65c4e779 {
  type Function = Binding_886e65c4e779Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f8c2e4ca8290Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::rig::hkaPose,
  *mut crate::native::havok::common::base::types::geometry::hkAabb
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f8c2e4ca8290 {
  type Function = Binding_f8c2e4ca8290Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_52b802163c63Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_52b802163c63 {
  type Function = Binding_52b802163c63Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4a45e31726ffFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4a45e31726ff {
  type Function = Binding_4a45e31726ffFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_73450403ecd8Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose, *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_73450403ecd8 {
  type Function = Binding_73450403ecd8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_30e4d66d1caaFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose, *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_30e4d66d1caa {
  type Function = Binding_30e4d66d1caaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_00669fc7a39bFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_00669fc7a39b {
  type Function = Binding_00669fc7a39bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4cdad164396fFn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4cdad164396f {
  type Function = Binding_4cdad164396fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f7b98b7d9306Fn = unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaPose) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f7b98b7d9306 {
  type Function = Binding_f7b98b7d9306Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6ed89513a3aeFn = unsafe extern "win64" fn(
  u32,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::types::geometry::hkAabb
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6ed89513a3ae {
  type Function = Binding_6ed89513a3aeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7ddafb642936Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::rig::hkaSkeleton,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7ddafb642936 {
  type Function = Binding_7ddafb642936Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eb1db7ce4c35Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::animation::rig::hkaSkeleton,
  i16,
  *mut crate::native::havok::common::base::container::array::hkArray__short
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eb1db7ce4c35 {
  type Function = Binding_eb1db7ce4c35Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ef480ab82ec8Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaSkeleton) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ef480ab82ec8 {
  type Function = Binding_ef480ab82ec8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c3c932953eb9Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::animation::rig::hkaSkeleton, i32, *mut u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c3c932953eb9 {
  type Function = Binding_c3c932953eb9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cb9b9aa70a1dFn = unsafe extern "win64" fn(
  i32,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cb9b9aa70a1d {
  type Function = Binding_cb9b9aa70a1dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_09264dc9c755Fn = unsafe extern "win64" fn(
  i32,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_09264dc9c755 {
  type Function = Binding_09264dc9c755Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_31d1f72c16ebFn = unsafe extern "win64" fn(
  i32,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_31d1f72c16eb {
  type Function = Binding_31d1f72c16ebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d6736943d4cbFn = unsafe extern "win64" fn(
  i32,
  *mut i16,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d6736943d4cb {
  type Function = Binding_d6736943d4cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fa01ec75b337Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut f32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fa01ec75b337 {
  type Function = Binding_fa01ec75b337Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b6164f46269fFn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, f32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b6164f46269f {
  type Function = Binding_b6164f46269fFn;
}
