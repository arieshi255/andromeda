//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_09dd38439c9eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_09dd38439c9e {
  type Function = Binding_09dd38439c9eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_714c8c412ecfFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::Character,
  u16,
  *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_714c8c412ecf {
  type Function = Binding_714c8c412ecfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b9588de298c2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::CharacterData, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b9588de298c2 {
  type Function = Binding_b9588de298c2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_89679095c3bfFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::character::CharacterData,
    u8
  ) -> *mut crate::native::client::game::character::CharacterData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_89679095c3bf {
  type Function = Binding_89679095c3bfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f2b0d31805eeFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::CharacterManager,
  u32
) -> *mut crate::native::client::game::character::BattleChara;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f2b0d31805ee {
  type Function = Binding_f2b0d31805eeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_190f6f0badbcFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::CharacterManager,
  *mut crate::native::client::game::character::BattleChara
) -> *mut crate::native::client::game::character::BattleChara;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_190f6f0badbc {
  type Function = Binding_190f6f0badbcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6148e900c904Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::CharacterManager,
  *mut crate::native::client::game::character::BattleChara
) -> *mut crate::native::client::game::character::BattleChara;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6148e900c904 {
  type Function = Binding_6148e900c904Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4564ecd13d96Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::character::CharacterManagerInterface,
    u8
  ) -> *mut crate::native::client::game::character::CharacterManagerInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4564ecd13d96 {
  type Function = Binding_4564ecd13d96Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eefd38d6cba6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::CharacterSetupContainer, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eefd38d6cba6 {
  type Function = Binding_eefd38d6cba6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_902c052d6a86Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Companion) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_902c052d6a86 {
  type Function = Binding_902c052d6a86Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aeaa7b1a1490Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Companion) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aeaa7b1a1490 {
  type Function = Binding_aeaa7b1a1490Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5479f5955776Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::CompanionContainer, i16, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5479f5955776 {
  type Function = Binding_5479f5955776Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7aee83840f01Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::CustomizeData,
  *mut crate::native::client::game::character::CustomizeData
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7aee83840f01 {
  type Function = Binding_7aee83840f01Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9032f7c7ade4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::DrawDataContainer,
  *mut crate::native::client::game::network::GearsetDrawDataPacket
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9032f7c7ade4 {
  type Function = Binding_9032f7c7ade4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_215dd517071bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_215dd517071b {
  type Function = Binding_215dd517071bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b65ed7e67907Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b65ed7e67907 {
  type Function = Binding_b65ed7e67907Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ded9d01d3b4fFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ded9d01d3b4f {
  type Function = Binding_ded9d01d3b4fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9e9fa1fc651dFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9e9fa1fc651d {
  type Function = Binding_9e9fa1fc651dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4c8acda7884aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, i32, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4c8acda7884a {
  type Function = Binding_4c8acda7884aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_efb2520532a8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::DrawDataContainer, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_efb2520532a8 {
  type Function = Binding_efb2520532a8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e28ec0ada55dFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::EffectContainer) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e28ec0ada55d {
  type Function = Binding_e28ec0ada55dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b524f8bc39caFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::EffectContainer) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b524f8bc39ca {
  type Function = Binding_b524f8bc39caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_29af35d9dc2aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::ModelContainer) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_29af35d9dc2a {
  type Function = Binding_29af35d9dc2aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e9b4ab0b96baFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::MountContainer,
  i16,
  u32,
  u32,
  u32,
  u8,
  u8,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e9b4ab0b96ba {
  type Function = Binding_e9b4ab0b96baFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a8baefbd865aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::MountContainer, i16, u32, u32, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a8baefbd865a {
  type Function = Binding_a8baefbd865aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_efc52959e255Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::OrnamentContainer, i16, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_efc52959e255 {
  type Function = Binding_efc52959e255Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_82b12d6d07adFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::TimelineContainer) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_82b12d6d07ad {
  type Function = Binding_82b12d6d07adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4c9c2dd3951bFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::TimelineContainer,
  u16,
  u16,
  *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4c9c2dd3951b {
  type Function = Binding_4c9c2dd3951bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a1100c178ed7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::TimelineContainer, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a1100c178ed7 {
  type Function = Binding_a1100c178ed7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dc9cf568561cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::TransformationContainer, u32, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dc9cf568561c {
  type Function = Binding_dc9cf568561cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2d7e881c3f02Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::VfxContainer,
  i32,
  i32,
  isize,
  u64,
  i32,
  i32,
  u64
) -> isize;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2d7e881c3f02 {
  type Function = Binding_2d7e881c3f02Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1689b23e613cFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1689b23e613c {
  type Function = Binding_1689b23e613cFn;
}
