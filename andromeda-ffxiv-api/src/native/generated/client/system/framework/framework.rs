// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ClientPlatform(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: Invalid"]
  pub const INVALID: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: Mac32"]
  pub const MAC32: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: Mac64"]
  pub const MAC64: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: PS3"]
  pub const PS3: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: PS4"]
  pub const PS4: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: PS5"]
  pub const PS5: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: Win32"]
  pub const WIN32: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: Win64"]
  pub const WIN64: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  #[doc = "source-name: XSX"]
  pub const XSX: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPlatform {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.System.Framework.Framework: by-value-dependency:by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct Framework;
pub struct FrameworkView<'a> {
  bytes: &'a [u8]
}
impl<'a> FrameworkView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field BGCollisionModule at source offset 11096; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn bg_collision_module(&self) -> Option<*mut crate::native::common::component::bg_collision::BGCollisionModule> {
    let bytes = self.bytes.get(11096..11096 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CallerWindow at source offset 1424; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn caller_window(&self) -> Option<isize> {
    let bytes = self.bytes.get(1424..1424 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CharamakeAvatarSaveData at source offset 1392; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn charamake_avatar_save_data(
    &self
  ) -> Option<*mut crate::native::client::game::CharamakeAvatarSaveDataContainer> {
    let bytes = self.bytes.get(1392..1392 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClientLanguage at source offset 1408; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn client_language(&self) -> Option<u8> {
    let bytes = self.bytes.get(1408..1408 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClientTime at source offset 6000; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn client_time(&self) -> Option<crate::native::client::system::timer::ClientTime> {
    let bytes = self.bytes.get(6000..6000 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ClipSoundManager at source offset 11152; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn clip_sound_manager(&self) -> Option<*mut crate::native::client::sound::ClipSoundManager> {
    let bytes = self.bytes.get(11152..11152 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ConfigPath at source offset 1432; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn config_path(&self) -> Option<crate::native::client::system::file::FileAccessPath> {
    let bytes = self.bytes.get(1432..1432 + 528)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Cursor at source offset 1416; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn cursor(&self) -> Option<*mut crate::native::client::system::input::Cursor> {
    let bytes = self.bytes.get(1416..1416 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CursorInputs at source offset 2556; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn cursor_inputs(&self) -> Option<crate::native::client::system::input::CursorInputData> {
    let bytes = self.bytes.get(2556..2556 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CursorInputs2 at source offset 4364; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn cursor_inputs2(&self) -> Option<crate::native::client::system::input::CursorInputData> {
    let bytes = self.bytes.get(4364..4364 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DataPathType at source offset 6120; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn data_path_type(&self) -> Option<i32> {
    let bytes = self.bytes.get(6120..6120 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DevConfig at source offset 1120; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn dev_config(&self) -> Option<crate::native::client::system::configuration::DevConfig> {
    let bytes = self.bytes.get(1120..1120 + 272)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EnableNetworking at source offset 5761; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn enable_networking(&self) -> Option<u8> {
    let bytes = self.bytes.get(5761..5761 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EnvironmentManager at source offset 11136; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn environment_manager(&self) -> Option<*mut crate::native::client::system::framework::EnvironmentManager> {
    let bytes = self.bytes.get(11136..11136 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExcelModuleInterface at source offset 11064; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn excel_module_interface(&self) -> Option<*mut crate::native::component::excel::ExcelModuleInterface> {
    let bytes = self.bytes.get(11064..11064 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExdModule at source offset 11072; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn exd_module(&self) -> Option<*mut crate::native::component::exd::ExdModule> {
    let bytes = self.bytes.get(11072..11072 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExitCode at source offset 12; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn exit_code(&self) -> Option<i32> {
    let bytes = self.bytes.get(12..12 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameCounter at source offset 5840; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_counter(&self) -> Option<u32> {
    let bytes = self.bytes.get(5840..5840 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaFactor at source offset 5836; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_factor(&self) -> Option<f32> {
    let bytes = self.bytes.get(5836..5836 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTime at source offset 5824; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time(&self) -> Option<f32> {
    let bytes = self.bytes.get(5824..5824 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTimeMSInt at source offset 5848; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time_ms_int(&self) -> Option<i64> {
    let bytes = self.bytes.get(5848..5848 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTimeMSRem at source offset 5856; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time_ms_rem(&self) -> Option<f32> {
    let bytes = self.bytes.get(5856..5856 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTimeOverride at source offset 5832; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time_override(&self) -> Option<f32> {
    let bytes = self.bytes.get(5832..5832 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTimeUSInt at source offset 5864; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time_us_int(&self) -> Option<i64> {
    let bytes = self.bytes.get(5864..5864 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameDeltaTimeUSRem at source offset 5872; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_delta_time_us_rem(&self) -> Option<f32> {
    let bytes = self.bytes.get(5872..5872 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameRate at source offset 6092; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frame_rate(&self) -> Option<f32> {
    let bytes = self.bytes.get(6092..6092 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FramesUntilDebugCheck at source offset 13592; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn frames_until_debug_check(&self) -> Option<i32> {
    let bytes = self.bytes.get(13592..13592 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GameSpeedMultiplier at source offset 6072; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn game_speed_multiplier(&self) -> Option<f32> {
    let bytes = self.bytes.get(6072..6072 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GameWindow at source offset 1960; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn game_window(&self) -> Option<*mut crate::native::client::system::framework::GameWindow> {
    let bytes = self.bytes.get(1960..1960 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GamepadInputs at source offset 1968; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn gamepad_inputs(&self) -> Option<crate::native::client::system::input::GamepadInputData> {
    let bytes = self.bytes.get(1968..1968 + 588)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GamepadInputs2 at source offset 3776; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn gamepad_inputs2(&self) -> Option<crate::native::client::system::input::GamepadInputData> {
    let bytes = self.bytes.get(3776..3776 + 588)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsDestroying at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn is_destroying(&self) -> Option<u8> {
    let bytes = self.bytes.get(8..8 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsExiting at source offset 9; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn is_exiting(&self) -> Option<u8> {
    let bytes = self.bytes.get(9..9 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsFreed at source offset 10; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn is_freed(&self) -> Option<u8> {
    let bytes = self.bytes.get(10..10 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsNetworkModuleInitialized at source offset 5760; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn is_network_module_initialized(&self) -> Option<u8> {
    let bytes = self.bytes.get(5760..5760 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsSteamGame at source offset 13756; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn is_steam_game(&self) -> Option<u8> {
    let bytes = self.bytes.get(13756..13756 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field KeyboardInputs at source offset 2604; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn keyboard_inputs(&self) -> Option<crate::native::client::system::input::KeyboardInputData> {
    let bytes = self.bytes.get(2604..2604 + 1172)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field KeyboardInputs2 at source offset 4412; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn keyboard_inputs2(&self) -> Option<crate::native::client::system::input::KeyboardInputData> {
    let bytes = self.bytes.get(4412..4412 + 1172)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LuaState at source offset 11216; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn lua_state(&self) -> Option<crate::native::common::lua::LuaState> {
    let bytes = self.bytes.get(11216..11216 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NetworkModuleProxy at source offset 5752; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn network_module_proxy(&self) -> Option<*mut crate::native::client::network::NetworkModuleProxy> {
    let bytes = self.bytes.get(5752..5752 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextFrameDeltaTimeOverride at source offset 6100; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn next_frame_delta_time_override(&self) -> Option<f32> {
    let bytes = self.bytes.get(6100..6100 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PauseFrameTicksCounter at source offset 6096; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn pause_frame_ticks_counter(&self) -> Option<i32> {
    let bytes = self.bytes.get(6096..6096 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PerformanceCounterFrequency at source offset 5800; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn performance_counter_frequency(&self) -> Option<i64> {
    let bytes = self.bytes.get(5800..5800 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PerformanceCounterValue at source offset 5808; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn performance_counter_value(&self) -> Option<i64> {
    let bytes = self.bytes.get(5808..5808 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RealFrameDeltaTime at source offset 5828; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn real_frame_delta_time(&self) -> Option<f32> {
    let bytes = self.bytes.get(5828..5828 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Region at source offset 1409; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn region(&self) -> Option<u8> {
    let bytes = self.bytes.get(1409..1409 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SoundManager at source offset 11144; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn sound_manager(&self) -> Option<*mut crate::native::client::sound::SoundManager> {
    let bytes = self.bytes.get(11144..11144 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SteamApi at source offset 13760; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn steam_api(&self) -> Option<*mut crate::native::component::steam_api::SteamApi> {
    let bytes = self.bytes.get(13760..13760 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SteamApiLibraryHandle at source offset 13768; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn steam_api_library_handle(&self) -> Option<isize> {
    let bytes = self.bytes.get(13768..13768 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SystemConfig at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn system_config(&self) -> Option<crate::native::client::system::configuration::SystemConfig> {
    let bytes = self.bytes.get(16..16 + 1104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TaskManager at source offset 5888; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn task_manager(&self) -> Option<crate::native::client::system::framework::TaskManager> {
    let bytes = self.bytes.get(5888..5888 + 112)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TimerResolutionMillis at source offset 5792; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn timer_resolution_millis(&self) -> Option<u32> {
    let bytes = self.bytes.get(5792..5792 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIClipboard at source offset 11120; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn ui_clipboard(&self) -> Option<*mut crate::native::client::ui::UIClipboard> {
    let bytes = self.bytes.get(11120..11120 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModule at source offset 11112; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn ui_module(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(11112..11112 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UseSqPack at source offset 6116; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn use_sq_pack(&self) -> Option<i32> {
    let bytes = self.bytes.get(6116..6116 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UseWatchDogThread at source offset 13576; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn use_watch_dog_thread(&self) -> Option<u8> {
    let bytes = self.bytes.get(13576..13576 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UtcTime at source offset 5768; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn utc_time(&self) -> Option<crate::native::common::TimePoint> {
    let bytes = self.bytes.get(5768..5768 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.System.Framework.Framework.InteropGenerator.g.cs
impl<'a> FrameworkView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::system::framework::framework_members::FrameworkVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WindowInactive at source offset 6104; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn window_inactive(&self) -> Option<u8> {
    let bytes = self.bytes.get(6104..6104 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _exVersions at source offset 11512; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn _ex_versions(
    &self
  ) -> Option<[crate::native::client::system::framework::framework_members::ExVersionString; 64]> {
    let bytes = self.bytes.get(11512..11512 + 2048)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _gamePath at source offset 6644; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn _game_path(&self) -> Option<[u16; 260]> {
    let bytes = self.bytes.get(6644..6644 + 520)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _gameVersion at source offset 11256; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn _game_version(&self) -> Option<[u8; 256]> {
    let bytes = self.bytes.get(11256..11256 + 256)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _sqPackPath at source offset 7684; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn _sq_pack_path(&self) -> Option<[u16; 260]> {
    let bytes = self.bytes.get(7684..7684 + 520)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _userPath at source offset 8724; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/Framework.cs
impl<'a> FrameworkView<'a> {
  pub fn _user_path(&self) -> Option<[u16; 260]> {
    let bytes = self.bytes.get(8724..8724 + 520)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
