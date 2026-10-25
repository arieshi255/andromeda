// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.UIModule: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct UIModule;
pub struct UIModuleView<'a> {
  bytes: &'a [u8]
}
impl<'a> UIModuleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AchievementListModule at source offset 622608; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn achievement_list_module(&self) -> Option<crate::native::client::ui::misc::AchievementListModule> {
    let bytes = self.bytes.get(622608..622608 + 144)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AcquaintanceModule at source offset 583584; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn acquaintance_module(&self) -> Option<crate::native::client::ui::misc::AcquaintanceModule> {
    let bytes = self.bytes.get(583584..583584 + 4504)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ActionModule at source offset 696808; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn action_module(&self) -> Option<crate::native::client::ui::misc::ActionModule> {
    let bytes = self.bytes.get(696808..696808 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonConfig at source offset 594984; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn addon_config(&self) -> Option<crate::native::client::ui::misc::AddonConfig> {
    let bytes = self.bytes.get(594984..594984 + 112)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AddonSheetName at source offset 1043672; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn addon_sheet_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1043672..1043672 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AdventureNoteModule at source offset 696000; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn adventure_note_module(&self) -> Option<crate::native::client::ui::misc::AdventureNoteModule> {
    let bytes = self.bytes.get(696000..696000 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AkatsukiNoteModule at source offset 696096; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn akatsuki_note_module(&self) -> Option<crate::native::client::ui::misc::AkatsukiNoteModule> {
    let bytes = self.bytes.get(696096..696096 + 232)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AozNoteModule at source offset 617704; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn aoz_note_module(&self) -> Option<crate::native::client::ui::misc::AozNoteModule> {
    let bytes = self.bytes.get(617704..617704 + 3376)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AtkModuleEvent at source offset 8; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn atk_module_event(&self) -> Option<crate::native::component::gui::AtkModuleEvent> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BannerModule at source offset 695920; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn banner_module(&self) -> Option<crate::native::client::ui::misc::BannerModule> {
    let bytes = self.bytes.get(695920..695920 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CatalogSearchBookmarkModule at source offset 697560; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn catalog_search_bookmark_module(&self) -> Option<crate::native::client::ui::misc::CatalogSearchBookmarkModule> {
    let bytes = self.bytes.get(697560..697560 + 480)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ChangeEventInterface at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn change_event_interface(
    &self
  ) -> Option<crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(24..24 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CompletionCloseIconMacro at source offset 1044112; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn completion_close_icon_macro(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1044112..1044112 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CompletionModule at source offset 5960; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn completion_module(&self) -> Option<crate::native::component::completion::CompletionModule> {
    let bytes = self.bytes.get(5960..5960 + 888)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CompletionOpenIconMacro at source offset 1044008; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn completion_open_icon_macro(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1044008..1044008 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CompletionSheetName at source offset 1043904; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn completion_sheet_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1043904..1043904 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ConfigModule at source offset 699968; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn config_module(&self) -> Option<crate::native::client::ui::misc::ConfigModule> {
    let bytes = self.bytes.get(699968..699968 + 60688)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CraftModule at source offset 600424; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn craft_module(&self) -> Option<crate::native::client::ui::misc::CraftModule> {
    let bytes = self.bytes.get(600424..600424 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrossWorldLinkShellModule at source offset 621080; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn cross_world_link_shell_module(&self) -> Option<crate::native::client::ui::misc::CrossWorldLinkShellModule> {
    let bytes = self.bytes.get(621080..621080 + 1528)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CrossWorldLinkshellCycle at source offset 2252; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn cross_world_linkshell_cycle(&self) -> Option<i32> {
    let bytes = self.bytes.get(2252..2252 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DataCenterHelper at source offset 615072; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn data_center_helper(&self) -> Option<crate::native::client::ui::misc::DataCenterHelper> {
    let bytes = self.bytes.get(615072..615072 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field DescriptionModule at source offset 698040; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn description_module(&self) -> Option<crate::native::client::ui::misc::DescriptionModule> {
    let bytes = self.bytes.get(698040..698040 + 88)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EmjModule at source offset 617496; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn emj_module(&self) -> Option<crate::native::client::ui::misc::EmjModule> {
    let bytes = self.bytes.get(617496..617496 + 208)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EmoteHistoryModule at source offset 616792; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn emote_history_module(&self) -> Option<crate::native::client::ui::misc::EmoteHistoryModule> {
    let bytes = self.bytes.get(616792..616792 + 384)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExcelLanguageEvent at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn excel_language_event(&self) -> Option<crate::native::component::excel::ExcelLanguageEvent> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExcelModuleInterface at source offset 2264; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn excel_module_interface(&self) -> Option<*mut crate::native::component::excel::ExcelModuleInterface> {
    let bytes = self.bytes.get(2264..2264 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ExtraCommandHelper at source offset 616760; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn extra_command_helper(&self) -> Option<crate::native::client::ui::misc::ExtraCommandHelper> {
    let bytes = self.bytes.get(616760..616760 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FieldMarkerModule at source offset 623072; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn field_marker_module(&self) -> Option<crate::native::client::ui::misc::FieldMarkerModule> {
    let bytes = self.bytes.get(623072..623072 + 3200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FishingModule at source offset 696616; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn fishing_module(&self) -> Option<crate::native::client::ui::misc::FishingModule> {
    let bytes = self.bytes.get(696616..696616 + 192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FlagStatusModule at source offset 599336; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn flag_status_module(&self) -> Option<crate::native::client::ui::misc::FlagStatusModule> {
    let bytes = self.bytes.get(599336..599336 + 688)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FrameCount at source offset 2260; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn frame_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(2260..2260 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GlassesModule at source offset 699432; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn glasses_module(&self) -> Option<crate::native::client::ui::misc::GlassesModule> {
    let bytes = self.bytes.get(699432..699432 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GoldSaucerModule at source offset 615184; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn gold_saucer_module(&self) -> Option<crate::native::client::ui::misc::GoldSaucerModule> {
    let bytes = self.bytes.get(615184..615184 + 720)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GroupPoseModule at source offset 622752; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn group_pose_module(&self) -> Option<crate::native::client::ui::misc::GroupPoseModule> {
    let bytes = self.bytes.get(622752..622752 + 320)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GroupPoseStampModule at source offset 626856; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field InfoModule at source offset 1036304; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn info_module(&self) -> Option<crate::native::client::ui::info::InfoModule> {
    let bytes = self.bytes.get(1036304..1036304 + 7288)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InputTimerModule at source offset 692488; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn input_timer_module(&self) -> Option<crate::native::client::ui::misc::InputTimerModule> {
    let bytes = self.bytes.get(692488..692488 + 1272)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemContextCustomizeModule at source offset 616104; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn item_context_customize_module(&self) -> Option<crate::native::client::ui::misc::ItemContextCustomizeModule> {
    let bytes = self.bytes.get(616104..616104 + 408)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemFinderModule at source offset 588312; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn item_finder_module(&self) -> Option<crate::native::client::ui::misc::ItemFinderModule> {
    let bytes = self.bytes.get(588312..588312 + 6672)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemOrderModule at source offset 588088; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn item_order_module(&self) -> Option<crate::native::client::ui::misc::ItemOrderModule> {
    let bytes = self.bytes.get(588088..588088 + 224)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field JobHudManualHelper at source offset 616776; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn job_hud_manual_helper(&self) -> Option<crate::native::client::ui::misc::JobHudManualHelper> {
    let bytes = self.bytes.get(616776..616776 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTalkName at source offset 1044320; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn last_talk_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1044320..1044320 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LastTalkText at source offset 1044424; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn last_talk_text(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1044424..1044424 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LetterDataModule at source offset 596512; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn letter_data_module(&self) -> Option<crate::native::client::ui::misc::LetterDataModule> {
    let bytes = self.bytes.get(596512..596512 + 2640)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LinkshellCycle at source offset 2248; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn linkshell_cycle(&self) -> Option<i32> {
    let bytes = self.bytes.get(2248..2248 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field LogFilterConfig at source offset 595096; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn log_filter_config(&self) -> Option<crate::native::client::ui::misc::LogFilterConfig> {
    let bytes = self.bytes.get(595096..595096 + 1328)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MJICraftworksPresetModule at source offset 698128; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mji_craftworks_preset_module(&self) -> Option<crate::native::client::ui::misc::MJICraftworksPresetModule> {
    let bytes = self.bytes.get(698128..698128 + 312)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MKDLoreModule at source offset 698616; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mkd_lore_module(&self) -> Option<crate::native::client::ui::misc::MKDLoreModule> {
    let bytes = self.bytes.get(698616..698616 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MKDSupportJobModule at source offset 698520; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mkd_support_job_module(&self) -> Option<crate::native::client::ui::misc::MKDSupportJobModule> {
    let bytes = self.bytes.get(698520..698520 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MKDSupportJobNoteModule at source offset 698712; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mkd_support_job_note_module(&self) -> Option<crate::native::client::ui::misc::MKDSupportJobNoteModule> {
    let bytes = self.bytes.get(698712..698712 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field McAggreModule at source offset 693760; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mc_aggre_module(&self) -> Option<crate::native::client::ui::misc::McAggreModule> {
    let bytes = self.bytes.get(693760..693760 + 712)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MinionListModule at source offset 617176; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn minion_list_module(&self) -> Option<crate::native::client::ui::misc::MinionListModule> {
    let bytes = self.bytes.get(617176..617176 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MountListModule at source offset 617336; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn mount_list_module(&self) -> Option<crate::native::client::ui::misc::MountListModule> {
    let bytes = self.bytes.get(617336..617336 + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MycItemModule at source offset 626568; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn myc_item_module(&self) -> Option<crate::native::client::ui::misc::MycItemModule> {
    let bytes = self.bytes.get(626568..626568 + 288)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MycNoteModule at source offset 626288; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn myc_note_module(&self) -> Option<crate::native::client::ui::misc::MycNoteModule> {
    let bytes = self.bytes.get(626288..626288 + 184)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NewLineMacro at source offset 1044216; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn new_line_macro(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1044216..1044216 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field NextInterface at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn next_interface(
    &self
  ) -> Option<*mut crate::native::common::configuration::config_base_members::ChangeEventInterface> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OrnamentListModule at source offset 626472; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ornament_list_module(&self) -> Option<crate::native::client::ui::misc::OrnamentListModule> {
    let bytes = self.bytes.get(626472..626472 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Owner at source offset 40; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn owner(&self) -> Option<*mut crate::native::common::configuration::ConfigBase> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PartyRoleListModule at source offset 697392; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn party_role_list_module(&self) -> Option<crate::native::client::ui::misc::PartyRoleListModule> {
    let bytes = self.bytes.get(697392..697392 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PerformanceModule at source offset 698440; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn performance_module(&self) -> Option<crate::native::client::ui::misc::PerformanceModule> {
    let bytes = self.bytes.get(698440..698440 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PronounModule at source offset 765344; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn pronoun_module(&self) -> Option<crate::native::client::ui::misc::PronounModule> {
    let bytes = self.bytes.get(765344..765344 + 944)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field PvpSetModule at source offset 616640; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn pvp_set_module(&self) -> Option<crate::native::client::ui::misc::PvpSetModule> {
    let bytes = self.bytes.get(616640..616640 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field QuickPanelModule at source offset 698808; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn quick_panel_module(&self) -> Option<crate::native::client::ui::misc::QuickPanelModule> {
    let bytes = self.bytes.get(698808..698808 + 624)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureAtkModule at source offset 861840; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field RaptureGearsetModule at source offset 536664; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn rapture_gearset_module(&self) -> Option<crate::native::client::ui::misc::RaptureGearsetModule> {
    let bytes = self.bytes.get(536664..536664 + 46920)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureHotbarModule at source offset 359520; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field RaptureLogModule at source offset 6848; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn rapture_log_module(&self) -> Option<crate::native::client::ui::misc::RaptureLogModule> {
    let bytes = self.bytes.get(6848..6848 + 18128)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureMacroModule at source offset 25008; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field RaptureShellModule at source offset 760656; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn rapture_shell_module(&self) -> Option<crate::native::client::ui::shell::RaptureShellModule> {
    let bytes = self.bytes.get(760656..760656 + 4688)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RaptureTextModule at source offset 2272; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn rapture_text_module(&self) -> Option<crate::native::client::ui::misc::RaptureTextModule> {
    let bytes = self.bytes.get(2272..2272 + 3688)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ReadyCheckModule at source offset 697312; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ready_check_module(&self) -> Option<crate::native::client::ui::misc::ReadyCheckModule> {
    let bytes = self.bytes.get(697312..697312 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RecipeFavoriteModule at source offset 600024; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn recipe_favorite_module(&self) -> Option<crate::native::client::ui::misc::RecipeFavoriteModule> {
    let bytes = self.bytes.get(600024..600024 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RecommendEquipModule at source offset 616512; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn recommend_equip_module(&self) -> Option<crate::native::client::ui::misc::RecommendEquipModule> {
    let bytes = self.bytes.get(616512..616512 + 128)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RetainerCommentModule at source offset 694472; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn retainer_comment_module(&self) -> Option<crate::native::client::ui::misc::RetainerCommentModule> {
    let bytes = self.bytes.get(694472..694472 + 1448)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field RetainerTaskDataModule at source offset 599152; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn retainer_task_data_module(&self) -> Option<crate::native::client::ui::misc::RetainerTaskDataModule> {
    let bytes = self.bytes.get(599152..599152 + 184)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShouldExitGame at source offset 2256; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn should_exit_game(&self) -> Option<u8> {
    let bytes = self.bytes.get(2256..2256 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TeleportHistoryModule at source offset 615904; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn teleport_history_module(&self) -> Option<crate::native::client::ui::misc::TeleportHistoryModule> {
    let bytes = self.bytes.get(615904..615904 + 200)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TermFilterModule at source offset 696912; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn term_filter_module(&self) -> Option<crate::native::client::ui::misc::TermFilterModule> {
    let bytes = self.bytes.get(696912..696912 + 400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TofuModule at source offset 696536; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn tofu_module(&self) -> Option<crate::native::client::ui::misc::TofuModule> {
    let bytes = self.bytes.get(696536..696536 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UI3DModule at source offset 766288; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field UIColorSheetName at source offset 1043784; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_color_sheet_name(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1043784..1043784 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIInputData at source offset 1044528; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_input_data(&self) -> Option<crate::native::client::ui::UIInputData> {
    let bytes = self.bytes.get(1044528..1044528 + 2608)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIInputModule at source offset 1047136; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_input_module(&self) -> Option<crate::native::client::ui::UIInputModule> {
    let bytes = self.bytes.get(1047136..1047136 + 240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModuleHelpers at source offset 1043592; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_module_helpers(&self) -> Option<crate::native::client::ui::misc::UIModuleHelpers> {
    let bytes = self.bytes.get(1043592..1043592 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModuleInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.Inheritance.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_module_interface(&self) -> Option<crate::native::client::ui::UIModuleInterface> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UiDataModule at source offset 600520; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_data_module(&self) -> Option<crate::native::client::ui::misc::UiDataModule> {
    let bytes = self.bytes.get(600520..600520 + 14552)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UiSavePackModule at source offset 596424; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn ui_save_pack_module(&self) -> Option<crate::native::client::ui::misc::UiSavePackModule> {
    let bytes = self.bytes.get(596424..596424 + 88)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserFileManager at source offset 24976; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn user_file_manager(&self) -> Option<crate::native::client::ui::misc::UserFileManager> {
    let bytes = self.bytes.get(24976..24976 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VVDActionModule at source offset 696456; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn vvd_action_module(&self) -> Option<crate::native::client::ui::misc::VVDActionModule> {
    let bytes = self.bytes.get(696456..696456 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VVDNotebookModule at source offset 696328; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn vvd_notebook_module(&self) -> Option<crate::native::client::ui::misc::VVDNotebookModule> {
    let bytes = self.bytes.get(696328..696328 + 128)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.UIModule.InteropGenerator.g.cs
impl<'a> UIModuleView<'a> {
  pub fn virtual_table(&self) -> Option<*mut crate::native::client::ui::ui_module_members::UIModuleVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WorldHelper at source offset 615104; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn world_helper(&self) -> Option<crate::native::client::ui::misc::WorldHelper> {
    let bytes = self.bytes.get(615104..615104 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field XBMModule at source offset 699648; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn xbm_module(&self) -> Option<crate::native::client::ui::misc::XBMModule> {
    let bytes = self.bytes.get(699648..699648 + 168)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field XBMNoteModule at source offset 699552; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn xbm_note_module(&self) -> Option<crate::native::client::ui::misc::XBMNoteModule> {
    let bytes = self.bytes.get(699552..699552 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _atkHistory at source offset 960; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn _atk_history(&self) -> Option<[crate::native::client::ui::RaptureAtkHistory; 23]> {
    let bytes = self.bytes.get(960..960 + 1288)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _uIModuleHandlers at source offset 48; provenance: FFXIVClientStructs/FFXIV/Client/UI/UIModule.cs
impl<'a> UIModuleView<'a> {
  pub fn _u_i_module_handlers(&self) -> Option<[crate::native::client::ui::ui_module_members::UIModuleHandler; 57]> {
    let bytes = self.bytes.get(48..48 + 912)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UiFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: ActionBars"]
  pub const ACTION_BARS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: Chat"]
  pub const CHAT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: Hud"]
  pub const HUD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: Nameplates"]
  pub const NAMEPLATES: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: Shortcuts"]
  pub const SHORTCUTS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: TargetInfo"]
  pub const TARGET_INFO: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  #[doc = "source-name: Unk32"]
  pub const UNK32: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UiFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
