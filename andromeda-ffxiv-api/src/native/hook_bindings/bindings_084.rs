//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1d4d74ae8dbdFn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1d4d74ae8dbd {
  type Function = Binding_1d4d74ae8dbdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e56cda70d0ddFn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, *mut f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e56cda70d0dd {
  type Function = Binding_e56cda70d0ddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b5bcb60768a1Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, f32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b5bcb60768a1 {
  type Function = Binding_b5bcb60768a1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f31e864d16d8Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  *mut crate::native::havok::common::base::math::matrix::hkMatrix4f
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f31e864d16d8 {
  type Function = Binding_f31e864d16d8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_91042b311767Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::qs_transform::hkQsTransformf, *mut f32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_91042b311767 {
  type Function = Binding_91042b311767Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c0c69063ffc2Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::math::quaternion::hkQuaternionf, f32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c0c69063ffc2 {
  type Function = Binding_c0c69063ffc2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9a715b9f8279Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  *mut crate::native::havok::common::base::math::vector::hkVector4f,
  f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9a715b9f8279 {
  type Function = Binding_9a715b9f8279Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2d83ff40770fFn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  f32,
  f32,
  f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2d83ff40770f {
  type Function = Binding_2d83ff40770fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c4307aeeaaa1Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
  *mut crate::native::havok::common::base::math::vector::hkSimdFloat32,
  *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c4307aeeaaa1 {
  type Function = Binding_c4307aeeaaa1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_700561b228eaFn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  *mut crate::native::havok::common::base::math::quaternion::hkQuaternionf,
  *mut crate::native::havok::common::base::math::vector::hkSimdFloat32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_700561b228ea {
  type Function = Binding_700561b228eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3929af4a2c34Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::base::object::hkBaseObject,
    u8
  ) -> *mut crate::native::havok::common::base::object::hkBaseObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3929af4a2c34 {
  type Function = Binding_3929af4a2c34Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_45e46b790743Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::object::hkReferencedObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_45e46b790743 {
  type Function = Binding_45e46b790743Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8c30c53586a2Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
    *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
  ) -> *mut crate::native::havok::common::base::system::io::i_stream::hkIstream;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8c30c53586a2 {
  type Function = Binding_8c30c53586a2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7efd61190c18Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::base::system::io::i_stream::hkIstream,
    *mut core::ffi::c_void,
    i32
  ) -> *mut crate::native::havok::common::base::system::io::i_stream::hkIstream;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7efd61190c18 {
  type Function = Binding_7efd61190c18Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4e8947526391Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::system::io::i_stream::hkIstream) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4e8947526391 {
  type Function = Binding_4e8947526391Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_073633536e73Fn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::system::io::i_stream::hkIstream) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_073633536e73 {
  type Function = Binding_073633536e73Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5886ac5ab0dfFn =
  unsafe extern "win64" fn(*mut crate::native::havok::common::base::system::io::o_stream::hkOstream) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5886ac5ab0df {
  type Function = Binding_5886ac5ab0dfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_98bb1d125cfeFn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::base::types::hkRefVariant
  ) -> *mut crate::native::havok::common::base::reflection::hkClass;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_98bb1d125cfe {
  type Function = Binding_98bb1d125cfeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_819395476e20Fn = unsafe extern "win64" fn(
  *mut crate::native::havok::common::base::types::hkRefVariant,
  *mut core::ffi::c_void,
  *mut crate::native::havok::common::base::reflection::hkClass
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_819395476e20 {
  type Function = Binding_819395476e20Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9500e2e8a984Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry
  ) -> *mut crate::native::havok::common::base::reflection::registry::hkClassNameRegistry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9500e2e8a984 {
  type Function = Binding_9500e2e8a984Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_02f1f0033db5Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::serialize::util::hkBuiltinTypeRegistry
  ) -> *mut crate::native::havok::common::base::reflection::registry::hkTypeInfoRegistry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_02f1f0033db5 {
  type Function = Binding_02f1f0033db5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de3e2c33306eFn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::serialize::util::hkLoader,
    *mut crate::native::havok::common::base::system::io::reader::hkStreamReader
  ) -> *mut crate::native::havok::common::serialize::util::hkRootLevelContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de3e2c33306e {
  type Function = Binding_de3e2c33306eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_19142839aed8Fn =
  unsafe extern "win64" fn(
    *mut crate::native::havok::common::base::system::io::reader::hkStreamReader,
    *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> *mut crate::native::havok::common::serialize::resource::hkResource;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_19142839aed8 {
  type Function = Binding_19142839aed8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d4b3fd93a1e9Fn =
  unsafe extern "win64" fn(
    *mut core::ffi::c_void,
    i32,
    *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> *mut crate::native::havok::common::serialize::resource::hkResource;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d4b3fd93a1e9 {
  type Function = Binding_d4b3fd93a1e9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c7646d0d29ebFn =
  unsafe extern "win64" fn(*mut crate::native::sqex::c_dev::engine::sd::driver::SoundController, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c7646d0d29eb {
  type Function = Binding_c7646d0d29ebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2a22fb2be863Fn = unsafe extern "win64" fn(
  *mut crate::native::sqex::c_dev::engine::sd::driver::SoundController,
  *mut crate::native::common::math::Vector4
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2a22fb2be863 {
  type Function = Binding_2a22fb2be863Fn;
}
