//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5c6a22f39bd8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::character::Character,
  u16,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5c6a22f39bd8 {
  type Function = Binding_5c6a22f39bd8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_efec87c4cf61Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, *mut u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_efec87c4cf61 {
  type Function = Binding_efec87c4cf61Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_621d6a4b9c04Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_621d6a4b9c04 {
  type Function = Binding_621d6a4b9c04Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8802b929d9e2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8802b929d9e2 {
  type Function = Binding_8802b929d9e2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7070c1bc57bfFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, u32, u32, u32, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7070c1bc57bf {
  type Function = Binding_7070c1bc57bfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4e1e91c7180bFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  u8,
  *mut crate::native::client::system::string::Utf8String,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4e1e91c7180b {
  type Function = Binding_4e1e91c7180bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6e2949445336Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler, i16, u8, *mut i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6e2949445336 {
  type Function = Binding_6e2949445336Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3ba7869022bFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::character::Character,
  u16,
  u64
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3ba7869022b {
  type Function = Binding_d3ba7869022bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_503c2448052bFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  u64
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_503c2448052b {
  type Function = Binding_503c2448052bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c8a3b79400edFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c8a3b79400ed {
  type Function = Binding_c8a3b79400edFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e0f9f5a3c8f2Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e0f9f5a3c8f2 {
  type Function = Binding_e0f9f5a3c8f2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c9dbb07b150cFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject,
  u16,
  u16,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c9dbb07b150c {
  type Function = Binding_c9dbb07b150cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_314a910ece0dFn = unsafe extern "win64" fn(*mut crate::native::client::game::event::EventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_314a910ece0d {
  type Function = Binding_314a910ece0dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3fd457ab0c0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventHandler,
  *mut crate::native::client::game::object::GameObject,
  u32,
  u32,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3fd457ab0c0 {
  type Function = Binding_a3fd457ab0c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a1943b5c9d1cFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventSceneModuleTaskManager,
  *mut crate::native::client::game::event::EventSceneTaskInterface
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a1943b5c9d1c {
  type Function = Binding_a1943b5c9d1cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b5a7cbc0aacfFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventSceneModuleTaskManager,
  *mut crate::native::client::game::event::EventSceneTaskInterface
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b5a7cbc0aacf {
  type Function = Binding_b5a7cbc0aacfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5ec0c11af03fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::FishingEventHandler,
  *mut crate::native::client::game::character::Character,
  u16,
  u64
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5ec0c11af03f {
  type Function = Binding_5ec0c11af03fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_28e5133343dcFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::FormatStringCallbackInterface,
    u8
  ) -> *mut crate::native::client::game::event::FormatStringCallbackInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_28e5133343dc {
  type Function = Binding_28e5133343dcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0e8b8d9a7cd5Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::FormatStringCallbackInterface,
  u8,
  *mut crate::native::client::system::string::Utf8String,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0e8b8d9a7cd5 {
  type Function = Binding_0e8b8d9a7cd5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e57ed33d5b04Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::GatheringEventHandler,
  u32,
  *mut core::ffi::c_void,
  *mut crate::native::client::game::object::GatheringPointObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e57ed33d5b04 {
  type Function = Binding_e57ed33d5b04Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_520fe615836cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_520fe615836c {
  type Function = Binding_520fe615836cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b9ffa26db6b3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b9ffa26db6b3 {
  type Function = Binding_b9ffa26db6b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_14b976f5c5f3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_14b976f5c5f3 {
  type Function = Binding_14b976f5c5f3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e9d897577ee6Fn =
  unsafe extern "win64" fn(u16) -> *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e9d897577ee6 {
  type Function = Binding_e9d897577ee6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0669650be9c9Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
    u16
  ) -> *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0669650be9c9 {
  type Function = Binding_0669650be9c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d8b81c61b468Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d8b81c61b468 {
  type Function = Binding_d8b81c61b468Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_42eed877e83cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_42eed877e83c {
  type Function = Binding_42eed877e83cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96d24e94b48fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
  u32
) -> *mut crate::native::client::game::event::DirectorTodo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96d24e94b48f {
  type Function = Binding_96d24e94b48fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af538eaf1606Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler,
  *mut core::ffi::c_void,
  *mut *mut *mut core::ffi::c_void,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af538eaf1606 {
  type Function = Binding_af538eaf1606Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_725117c5fa64Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_725117c5fa64 {
  type Function = Binding_725117c5fa64Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f9fbe61486cbFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f9fbe61486cb {
  type Function = Binding_f9fbe61486cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7b9fcaaaf70bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::GoldSaucerArcadeMachineEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7b9fcaaaf70b {
  type Function = Binding_7b9fcaaaf70bFn;
}
