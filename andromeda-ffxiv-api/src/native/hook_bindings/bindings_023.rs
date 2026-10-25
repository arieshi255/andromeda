//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee86c8b0140eFn = unsafe extern "win64" fn(*mut crate::native::client::game::WeatherManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee86c8b0140e {
  type Function = Binding_ee86c8b0140eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a79c5c4a2ab6Fn = unsafe extern "win64" fn(*mut crate::native::client::game::WeatherManager, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a79c5c4a2ab6 {
  type Function = Binding_a79c5c4a2ab6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a34c57f47cdaFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::WeatherManager, u16, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a34c57f47cda {
  type Function = Binding_a34c57f47cdaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_44ea9f5b56e8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::WeatherManager, u16, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_44ea9f5b56e8 {
  type Function = Binding_44ea9f5b56e8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_14ae1429e34dFn = unsafe extern "win64" fn(*mut crate::native::client::game::WeatherManager, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_14ae1429e34d {
  type Function = Binding_14ae1429e34dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7f12456a2fa9Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::weather_manager_members::WeatherInterface,
    u8
  ) -> *mut crate::native::client::game::weather_manager_members::WeatherInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7f12456a2fa9 {
  type Function = Binding_7f12456a2fa9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_130f6f2862cdFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_130f6f2862cd {
  type Function = Binding_130f6f2862cdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_225284de26a5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_225284de26a5 {
  type Function = Binding_225284de26a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6962f3157a54Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6962f3157a54 {
  type Function = Binding_6962f3157a54Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0f8fa66a325cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0f8fa66a325c {
  type Function = Binding_0f8fa66a325cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0b715d7d0385Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0b715d7d0385 {
  type Function = Binding_0b715d7d0385Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0d16e1110250Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0d16e1110250 {
  type Function = Binding_0d16e1110250Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b1bd6cc72baeFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::weather_manager_members::WeatherInterface,
  u8,
  f32,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b1bd6cc72bae {
  type Function = Binding_b1bd6cc72baeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2b23e757335eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::weather_manager_members::WeatherInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2b23e757335e {
  type Function = Binding_2b23e757335eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4f6c3519fefbFn = unsafe extern "win64" fn(*mut crate::native::client::game::XBMManager, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4f6c3519fefb {
  type Function = Binding_4f6c3519fefbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8f7b12f21cf3Fn = unsafe extern "win64" fn(*mut crate::native::client::game::XBMManager, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8f7b12f21cf3 {
  type Function = Binding_8f7b12f21cf3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1b7be7df1b45Fn = unsafe extern "win64" fn(*mut crate::native::client::game::XBMManager, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1b7be7df1b45 {
  type Function = Binding_1b7be7df1b45Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_05549d8d1897Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ZoneSharedGroupManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_05549d8d1897 {
  type Function = Binding_05549d8d1897Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b1ed0dd0db3dFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::AllocatorManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b1ed0dd0db3d {
  type Function = Binding_b1ed0dd0db3dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fb1f5cc2a150Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::AllocatorManager,
  u8
) -> *mut crate::native::client::graphics::AllocatorManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fb1f5cc2a150 {
  type Function = Binding_fb1f5cc2a150Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1905aab17b45Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::AllocatorManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1905aab17b45 {
  type Function = Binding_1905aab17b45Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_684fa120ab68Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationController) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_684fa120ab68 {
  type Function = Binding_684fa120ab68Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_92f3ed80eefeFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationController,
  *mut crate::native::havok::animation::animation::hkaAnimationBinding,
  u8,
  i16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_92f3ed80eefe {
  type Function = Binding_92f3ed80eefeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd6996889bdfFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationController, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd6996889bdf {
  type Function = Binding_fd6996889bdfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_304a786466a1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationController,
  *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_304a786466a1 {
  type Function = Binding_304a786466a1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_338fbc27c06fFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationController,
  *mut crate::native::client::graphics::animation::PlayAnimationParams
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_338fbc27c06f {
  type Function = Binding_338fbc27c06fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_014190cdcab2Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationControllerHandle,
  *mut crate::native::client::graphics::animation::AnimationController
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_014190cdcab2 {
  type Function = Binding_014190cdcab2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_40ae04455849Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_40ae04455849 {
  type Function = Binding_40ae04455849Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ca968a578648Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ca968a578648 {
  type Function = Binding_ca968a578648Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9c00e6a061cbFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9c00e6a061cb {
  type Function = Binding_9c00e6a061cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_34869dce95caFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationControllerHandle,
  *mut crate::native::client::graphics::animation::AnimationController
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_34869dce95ca {
  type Function = Binding_34869dce95caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ab57622990fcFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ab57622990fc {
  type Function = Binding_ab57622990fcFn;
}
