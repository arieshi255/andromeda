// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CreditMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: Credit"]
  pub const CREDIT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: CreditCast"]
  pub const CREDIT_CAST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: CreditEnd"]
  pub const CREDIT_END: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: CreditPlayer"]
  pub const CREDIT_PLAYER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: CreditScroll"]
  pub const CREDIT_SCROLL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: CreditScroll2"]
  pub const CREDIT_SCROLL2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreditMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GameUIMode(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: ChocoboRace"]
  pub const CHOCOBO_RACE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: ContentsReplay"]
  pub const CONTENTS_REPLAY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: Emj"]
  pub const EMJ: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: EmjSolo"]
  pub const EMJ_SOLO: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: Lovm"]
  pub const LOVM: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: PvPSpectator"]
  pub const PV_P_SPECTATOR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: RideShooting"]
  pub const RIDE_SHOOTING: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIMode {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GameUIScene(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIScene {
  #[doc = "source-name: GameMain"]
  pub const GAME_MAIN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIScene {
  #[doc = "source-name: LobbyMain"]
  pub const LOBBY_MAIN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameUIScene {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct RaptureAtkModule;
pub struct RaptureAtkModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> RaptureAtkModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AddonCallbackMapping at source offset 29368; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn addon_callback_mapping(
    &self
  ) -> Option<crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_component_gui_atkmodule_addoncallbackentry> {
    let bytes = self.bytes.get(29368..29368 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonConfigPtr at source offset 74608; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn addon_config_ptr(&self) -> Option<*mut crate::native::client::ui::misc::AddonConfig> {
    let bytes = self.bytes.get(74608..74608 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonNames at source offset 74584; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn addon_names(
    &self
  ) -> Option<crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string> {
    let bytes = self.bytes.get(74584..74584 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonParamSheet at source offset 174384; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn addon_param_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(174384..174384 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonSheet at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn addon_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentModule at source offset 74808; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn agent_module(&self) -> Option<crate::native::client::ui::agent::AgentModule> {
    let bytes = self.bytes.get(74808..74808 + 4120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentUpdateFlag at source offset 34943; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field AtkArrayDataHolder at source offset 7080; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_array_data_holder(&self) -> Option<crate::native::component::gui::AtkArrayDataHolder> {
    let bytes = self.bytes.get(7080..7080 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkCollisionManager at source offset 7016; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_collision_manager(&self) -> Option<crate::native::component::gui::AtkCollisionManager> {
    let bytes = self.bytes.get(7016..7016 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkCrestManager at source offset 23584; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_crest_manager(&self) -> Option<crate::native::component::gui::AtkCrestManager> {
    let bytes = self.bytes.get(23584..23584 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkFontCodeModule at source offset 23832; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_font_code_module(&self) -> Option<crate::native::component::gui::AtkFontCodeModule> {
    let bytes = self.bytes.get(23832..23832 + 5504)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkFontManager at source offset 464; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_font_manager(&self) -> Option<crate::native::component::gui::AtkFontManager> {
    let bytes = self.bytes.get(464..464 + 144)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkInputManager at source offset 712; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_input_manager(&self) -> Option<crate::native::component::gui::AtkInputManager> {
    let bytes = self.bytes.get(712..712 + 6304)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkMessageBoxManager at source offset 29384; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_message_box_manager(&self) -> Option<*mut crate::native::component::gui::AtkMessageBoxManager> {
    let bytes = self.bytes.get(29384..29384 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkModule at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_module(&self) -> Option<crate::native::component::gui::AtkModule> {
    let bytes = self.bytes.get(0..0 + 33520)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkServer at source offset 304; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_server(&self) -> Option<*mut crate::native::component::gui::AtkServer> {
    let bytes = self.bytes.get(304..304 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkSimpleTweenHolder at source offset 7192; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_simple_tween_holder(&self) -> Option<crate::native::component::gui::AtkSimpleTweenHolder> {
    let bytes = self.bytes.get(7192..7192 + 16392)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkStage at source offset 296; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_stage(&self) -> Option<*mut crate::native::component::gui::AtkStage> {
    let bytes = self.bytes.get(296..296 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkTextureResourceManager at source offset 616; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_texture_resource_manager(&self) -> Option<crate::native::component::gui::AtkTextureResourceManager> {
    let bytes = self.bytes.get(616..616 + 88)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkTimerHolder at source offset 7160; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_timer_holder(&self) -> Option<crate::native::component::gui::AtkTimerHolder> {
    let bytes = self.bytes.get(7160..7160 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkUIColorHolder at source offset 23656; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_ui_color_holder(&self) -> Option<crate::native::component::gui::AtkUIColorHolder> {
    let bytes = self.bytes.get(23656..23656 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkUnitManager at source offset 704; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn atk_unit_manager(&self) -> Option<*mut crate::native::component::gui::AtkUnitManager> {
    let bytes = self.bytes.get(704..704 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AudioClientRpcTag at source offset 74784; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn audio_client_rpc_tag(&self) -> Option<*mut u16> {
    let bytes = self.bytes.get(74784..74784 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AudioClientRpcTagSize at source offset 74776; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn audio_client_rpc_tag_size(&self) -> Option<i32> {
    let bytes = self.bytes.get(74776..74776 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BoldOff at source offset 34768; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn bold_off(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(34768..34768 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BoldOn at source offset 34664; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn bold_on(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(34664..34664 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CallbackHandlerFunctions at source offset 29336; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn callback_handler_functions(&self) -> Option<crate::native::std::StdVector__nint> {
    let bytes = self.bytes.get(29336..29336 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ChangeEventInterface at source offset 33520; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn change_event_interface(
    &self
  ) -> Option<crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(33520..33520 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CharaViewDefaultBackgroundTexture at source offset 174392; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn chara_view_default_background_texture(&self) -> Option<crate::native::component::gui::AtkTexture> {
    let bytes = self.bytes.get(174392..174392 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CreditMode at source offset 174416; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field CursorType at source offset 74618; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field EnableUiDraw at source offset 33500; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn enable_ui_draw(&self) -> Option<u8> {
    let bytes = self.bytes.get(33500..33500 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EnableUiInput at source offset 33504; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn enable_ui_input(&self) -> Option<u8> {
    let bytes = self.bytes.get(33504..33504 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EquippedItemCache at source offset 152392; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn equipped_item_cache(&self) -> Option<*mut crate::native::client::ui::rapture_atk_module_members::ItemCache> {
    let bytes = self.bytes.get(152392..152392 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GilCap at source offset 174164; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn gil_cap(&self) -> Option<u32> {
    let bytes = self.bytes.get(174164..174164 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HourTimer at source offset 174428; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn hour_timer(&self) -> Option<f32> {
    let bytes = self.bytes.get(174428..174428 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HoursPlayed at source offset 174432; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn hours_played(&self) -> Option<i32> {
    let bytes = self.bytes.get(174432..174432 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InventoryItemCacheSlotCount at source offset 174160; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn inventory_item_cache_slot_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(174160..174160 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsHudInitialized at source offset 33505; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn is_hud_initialized(&self) -> Option<u8> {
    let bytes = self.bytes.get(33505..33505 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItalicOff at source offset 34560; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn italic_off(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(34560..34560 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItalicOn at source offset 34456; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn italic_on(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(34456..34456 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field KeyItemCache at source offset 152384; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn key_item_cache(&self) -> Option<*mut crate::native::client::ui::rapture_atk_module_members::ItemCache> {
    let bytes = self.bytes.get(152384..152384 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LocalPlayerClassJobId at source offset 174264; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn local_player_class_job_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(174264..174264 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LocalPlayerLevel at source offset 174268; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn local_player_level(&self) -> Option<u32> {
    let bytes = self.bytes.get(174268..174268 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LoginSummonCompanionCountdown at source offset 174424; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn login_summon_companion_countdown(&self) -> Option<f32> {
    let bytes = self.bytes.get(174424..174424 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LoginSummonCompanionId at source offset 174420; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn login_summon_companion_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(174420..174420 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NameplateInfoCount at source offset 119824; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn nameplate_info_count(&self) -> Option<i32> {
    let bytes = self.bytes.get(119824..119824 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextInterface at source offset 33528; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn next_interface(
    &self
  ) -> Option<*mut crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(33528..33528 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Owner at source offset 33536; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn owner(&self) -> Option<*mut crate::native::common::configuration::ConfigBase> {
    let bytes = self.bytes.get(33536..33536 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QTEActive at source offset 174283; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn qte_active(&self) -> Option<u8> {
    let bytes = self.bytes.get(174283..174283 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuickGatheringEnabled at source offset 174277; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn quick_gathering_enabled(&self) -> Option<u8> {
    let bytes = self.bytes.get(174277..174277 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureAtkColorDataManager at source offset 119184; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn rapture_atk_color_data_manager(&self) -> Option<crate::native::client::ui::RaptureAtkColorDataManager> {
    let bytes = self.bytes.get(119184..119184 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureAtkUnitManager at source offset 78944; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn rapture_atk_unit_manager(&self) -> Option<crate::native::client::ui::RaptureAtkUnitManager> {
    let bytes = self.bytes.get(78944..78944 + 40240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureHotbarModulePtr at source offset 78928; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn rapture_hotbar_module_ptr(&self) -> Option<*mut crate::native::client::ui::misc::RaptureHotbarModule> {
    let bytes = self.bytes.get(78928..78928 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureLogModulePtr at source offset 74800; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn rapture_log_module_ptr(&self) -> Option<*mut crate::native::client::ui::misc::RaptureLogModule> {
    let bytes = self.bytes.get(74800..74800 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShellCommands at source offset 174456; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn shell_commands(&self) -> Option<isize> {
    let bytes = self.bytes.get(174456..174456 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SoftKeyboardDevice at source offset 33176; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn soft_keyboard_device(
    &self
  ) -> Option<crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard> {
    let bytes = self.bytes.get(33176..33176 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TextInput at source offset 29440; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn text_input(&self) -> Option<crate::native::component::gui::AtkTextInput> {
    let bytes = self.bytes.get(29440..29440 + 3312)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TextService at source offset 29392; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn text_service(&self) -> Option<crate::native::client::system::input::TextService> {
    let bytes = self.bytes.get(29392..29392 + 48)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIMode at source offset 33554; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field UIModuleEvent at source offset 29360; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.Inheritance.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn ui_module_event(&self) -> Option<*mut crate::native::component::gui::AtkModuleEvent> {
    let bytes = self.bytes.get(29360..29360 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModulePtr at source offset 74792; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn ui_module_ptr(&self) -> Option<*mut crate::native::client::ui::UIModule> {
    let bytes = self.bytes.get(74792..74792 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIScene at source offset 33552; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field Unk8358 at source offset 33728; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn unk8358(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(33728..33728 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.RaptureAtkModule.InteropGenerator.g.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::rapture_atk_module_members::RaptureAtkModuleVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _addonFactories at source offset 34944; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn _addon_factories(
    &self
  ) -> Option<[crate::native::client::ui::rapture_atk_module_members::AddonFactoryInfo; 991]> {
    let bytes = self.bytes.get(34944..34944 + 39640)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _crystalItemCache at source offset 149648; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn _crystal_item_cache(
    &self
  ) -> Option<[crate::native::client::ui::rapture_atk_module_members::CrystalCache; 18]> {
    let bytes = self.bytes.get(149648..149648 + 2736)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _inventoryItemCache at source offset 152400; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn _inventory_item_cache(
    &self
  ) -> Option<[crate::native::client::ui::rapture_atk_module_members::ItemCache; 160]> {
    let bytes = self.bytes.get(152400..152400 + 21760)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _namePlateInfoEntries at source offset 119832; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn _name_plate_info_entries(
    &self
  ) -> Option<[crate::native::client::ui::rapture_atk_module_members::NamePlateInfo; 50]> {
    let bytes = self.bytes.get(119832..119832 + 29600)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unkArray at source offset 33832; provenance: FFXIVClientStructs/FFXIV/Client/UI/RaptureAtkModule.cs
impl<'a> RaptureAtkModuleView<'a> {
  pub fn _unk_array(&self) -> Option<[crate::native::client::system::string::Utf8String; 6]> {
    let bytes = self.bytes.get(33832..33832 + 624)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
