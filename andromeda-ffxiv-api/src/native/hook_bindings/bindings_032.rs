//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_75566dd82882Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::node::ChildNodeContainer,
    u8
  ) -> *mut crate::native::client::layout_engine::node::ChildNodeContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_75566dd82882 {
  type Function = Binding_75566dd82882Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1ad1ced1ae8cFn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::node::ChildNodeContainer, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1ad1ced1ae8c {
  type Function = Binding_1ad1ced1ae8cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c67f636f2b3Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::node::ChildNodeInstance,
    u8
  ) -> *mut crate::native::client::layout_engine::node::ChildNodeInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c67f636f2b3 {
  type Function = Binding_7c67f636f2b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3df26f5d7f7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::OutdoorAreaLayoutData, u32, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3df26f5d7f7 {
  type Function = Binding_d3df26f5d7f7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e8e747497b17Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::OutdoorAreaLayoutData, u32, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e8e747497b17 {
  type Function = Binding_e8e747497b17Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2abfd10aed6fFn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::OutdoorPlotLayoutData, u32, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2abfd10aed6f {
  type Function = Binding_2abfd10aed6fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1e6603909881Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::OutdoorPlotLayoutData, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1e6603909881 {
  type Function = Binding_1e6603909881Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_043ae168ad73Fn =
  unsafe extern "win64" fn(*mut crate::native::client::network::NetworkModuleProxy) -> i16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_043ae168ad73 {
  type Function = Binding_043ae168ad73Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e1e851b2b832Fn =
  unsafe extern "win64" fn(*mut crate::native::client::network::NetworkModuleProxy) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e1e851b2b832 {
  type Function = Binding_e1e851b2b832Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2dc04b951760Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::AchievementsPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2dc04b951760 {
  type Function = Binding_2dc04b951760Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_69045ac4c313Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::ActorCastPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_69045ac4c313 {
  type Function = Binding_69045ac4c313Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f619f72999f5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::ContentsFinderNotificationPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f619f72999f5 {
  type Function = Binding_f619f72999f5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ab5c23b9f282Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::InventoryItemCurrencyPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ab5c23b9f282 {
  type Function = Binding_ab5c23b9f282Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_435226e26346Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::InventoryItemPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_435226e26346 {
  type Function = Binding_435226e26346Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0919ba96a402Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::InventoryItemSymbolicPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0919ba96a402 {
  type Function = Binding_0919ba96a402Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9465a3185581Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::InventoryItemPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9465a3185581 {
  type Function = Binding_9465a3185581Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_446705b523b2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::MapEffectPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_446705b523b2 {
  type Function = Binding_446705b523b2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e5b7f8291cafFn = unsafe extern "win64" fn(u32, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e5b7f8291caf {
  type Function = Binding_e5b7f8291cafFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9c67d9517973Fn = unsafe extern "win64" fn(u32, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9c67d9517973 {
  type Function = Binding_9c67d9517973Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb92e98d171eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::PrepareZoningPacket, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb92e98d171e {
  type Function = Binding_bb92e98d171eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_42ae46725d9aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::QueueInfoStatePacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_42ae46725d9a {
  type Function = Binding_42ae46725d9aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3c68f009dc2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::QueueUpdatePacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3c68f009dc2 {
  type Function = Binding_a3c68f009dc2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_da2f01171aa7Fn = unsafe extern "win64" fn(u32, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_da2f01171aa7 {
  type Function = Binding_da2f01171aa7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7e4134e7611bFn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::SpawnNpcPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7e4134e7611b {
  type Function = Binding_7e4134e7611bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9ebd0b7b0ddaFn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::SpawnObjectPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9ebd0b7b0dda {
  type Function = Binding_9ebd0b7b0ddaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8520a287d693Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::SpawnPlayerPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8520a287d693 {
  type Function = Binding_8520a287d693Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0e301fe3b0f4Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::SpawnTreasurePacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0e301fe3b0f4 {
  type Function = Binding_0e301fe3b0f4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66d8f1bdab56Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::network::SpectatorListPacket) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66d8f1bdab56 {
  type Function = Binding_66d8f1bdab56Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7e9045b45fc0Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::network::ZoneInitPacket, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7e9045b45fc0 {
  type Function = Binding_7e9045b45fc0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4848d835d158Fn =
  unsafe extern "win64" fn(*mut crate::native::client::network::PacketDispatcher, u32, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4848d835d158 {
  type Function = Binding_4848d835d158Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7ad0b3b5707Fn = unsafe extern "win64" fn(*mut crate::native::client::sound::ISoundData) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7ad0b3b5707 {
  type Function = Binding_a7ad0b3b5707Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd348c043d8fFn = unsafe extern "win64" fn(*mut crate::native::client::sound::ISoundData) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd348c043d8f {
  type Function = Binding_fd348c043d8fFn;
}
