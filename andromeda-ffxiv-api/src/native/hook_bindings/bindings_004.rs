//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_09054905370aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  i32,
  i32,
  *mut crate::native::client::game::control::GameObjectArray,
  *mut crate::native::client::game::Camera
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_09054905370a {
  type Function = Binding_09054905370aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_85315db80e10Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_85315db80e10 {
  type Function = Binding_85315db80e10Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_92ee26719f50Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_92ee26719f50 {
  type Function = Binding_92ee26719f50Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6bf4c46fef02Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::TargetSystem) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6bf4c46fef02 {
  type Function = Binding_6bf4c46fef02Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cca40b6461b9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject,
  u8
) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cca40b6461b9 {
  type Function = Binding_cca40b6461b9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7bf319022b9fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7bf319022b9f {
  type Function = Binding_7bf319022b9fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb3ffb18117aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb3ffb18117a {
  type Function = Binding_bb3ffb18117aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d4c47ec153faFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d4c47ec153fa {
  type Function = Binding_d4c47ec153faFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5aba1b5a359fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject,
  u8,
  u8,
  i32
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5aba1b5a359f {
  type Function = Binding_5aba1b5a359fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_585fd9613560Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem,
  *mut crate::native::client::game::object::GameObject
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_585fd9613560 {
  type Function = Binding_585fd9613560Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_39d7c65ca875Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_39d7c65ca875 {
  type Function = Binding_39d7c65ca875Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_45a1dfb447ddFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_45a1dfb447dd {
  type Function = Binding_45a1dfb447ddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e0c622ec0f59Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e0c622ec0f59 {
  type Function = Binding_e0c622ec0f59Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a272c7e6be8cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a272c7e6be8c {
  type Function = Binding_a272c7e6be8cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d1455b19691aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d1455b19691a {
  type Function = Binding_d1455b19691aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8c14d80bc4adFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8c14d80bc4ad {
  type Function = Binding_8c14d80bc4adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_edd37cfc2670Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::CurrencyManager, i8, u32, u32, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_edd37cfc2670 {
  type Function = Binding_edd37cfc2670Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c72a51fb20e7Fn = unsafe extern "win64" fn(u16) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c72a51fb20e7 {
  type Function = Binding_c72a51fb20e7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf474e84e8a8Fn = unsafe extern "win64" fn() -> *mut crate::native::client::game::DutyActionManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf474e84e8a8 {
  type Function = Binding_cf474e84e8a8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d33528d9e293Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
    u8
  ) -> *mut crate::native::client::game::event::ActionTimelineCallbackInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d33528d9e293 {
  type Function = Binding_d33528d9e293Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4271a6942beeFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
  *mut crate::native::client::game::character::Character,
  u16,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4271a6942bee {
  type Function = Binding_4271a6942beeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ad2ce6e24e8eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::event::CraftEventHandler) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ad2ce6e24e8e {
  type Function = Binding_ad2ce6e24e8eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af647c2bb841Fn = unsafe extern "win64" fn(*mut crate::native::client::game::event::DailyQuestMap, *mut crate::native::client::game::character::Character, *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede, u8, u8, u8, u8, *mut *mut crate::native::client::game::event::QuestEventHandler) -> i64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af647c2bb841 {
  type Function = Binding_af647c2bb841Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_33a37025e896Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::Director,
  u16,
  *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_33a37025e896 {
  type Function = Binding_33a37025e896Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a836f44d3248Fn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a836f44d3248 {
  type Function = Binding_a836f44d3248Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b414dad74a3aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventFramework,
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::client::game::object::GameObject,
  u8,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b414dad74a3a {
  type Function = Binding_b414dad74a3aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_428b462021cfFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::EventFramework
  ) -> *mut crate::native::client::game::instance_content::ContentDirector;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_428b462021cf {
  type Function = Binding_428b462021cfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5bbb88cb3ff3Fn = unsafe extern "win64" fn() -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5bbb88cb3ff3 {
  type Function = Binding_5bbb88cb3ff3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_beb9ae87f6ebFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventFramework,
  u32
) -> *mut crate::native::client::game::event::EventHandler;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_beb9ae87f6eb {
  type Function = Binding_beb9ae87f6ebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4ed5d82f4f4aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::event::EventFramework,
  u16,
  *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4ed5d82f4f4a {
  type Function = Binding_4ed5d82f4f4aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_94cad3a3772eFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::EventFramework
  ) -> *mut crate::native::client::game::instance_content::InstanceContentDirector;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_94cad3a3772e {
  type Function = Binding_94cad3a3772eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e93d5e271d91Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::event::EventFramework
  ) -> *mut crate::native::client::game::massive_pc_content::MassivePcContentDirector;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e93d5e271d91 {
  type Function = Binding_e93d5e271d91Fn;
}
