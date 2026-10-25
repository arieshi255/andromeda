// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SongGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongTitle"]
  pub song_title: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: SongTimerText"]
  pub song_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: StaffHighlight"]
  pub staff_highlight: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: RepertoireNotes"]
  pub repertoire_notes: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongBar"]
  pub song_bar: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StaffFlash"]
  pub staff_flash: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: HarpPlate"]
  pub harp_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulVoiceContainer"]
  pub soul_voice_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulVoiceValueDisplay"]
  pub soul_voice_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: SoulVoiceGaugeBar"]
  pub soul_voice_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: SoulVoiceTickmark"]
  pub soul_voice_tickmark: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ApexArrowStatus"]
  pub apex_arrow_status: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _armyRepertoireNote"]
  pub _army_repertoire_note:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: _wandererRepertoireArrow"]
  pub _wanderer_repertoire_arrow:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: SongBarContainer"]
  pub song_bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongBarFill"]
  pub song_bar_fill: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongsPlayedContainer"]
  pub songs_played_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongsPlayed"]
  pub songs_played: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _songIcon"]
  pub _song_icon: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  pub __tail: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongGauge {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SongGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: SongPlaying"]
  pub song_playing: u8,
  #[doc = "source-name: StaffHighlight"]
  pub staff_highlight: u8,
  #[doc = "source-name: SoulVoiceEnabled"]
  pub soul_voice_enabled: u8,
  #[doc = "source-name: SongIconsEnabled"]
  pub song_icons_enabled: u8,
  #[doc = "source-name: BlastArrowTick"]
  pub blast_arrow_tick: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: SoulVoiceValue"]
  pub soul_voice_value: i32,
  #[doc = "source-name: SoulVoiceMinimumNeeded"]
  pub soul_voice_minimum_needed: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SoulVoiceMax"]
  pub soul_voice_max: i32,
  #[doc = "source-name: Song"]
  pub song: i32,
  #[doc = "source-name: SongTimeLeft"]
  pub song_time_left: i32,
  #[doc = "source-name: SongTimerMax"]
  pub song_timer_max: i32,
  #[doc = "source-name: Repertoire"]
  pub repertoire: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: HasPlayedMage"]
  pub has_played_mage: u8,
  #[doc = "source-name: HasPlayedArmy"]
  pub has_played_army: u8,
  #[doc = "source-name: HasPlayedWanderer"]
  pub has_played_wanderer: u8,
  pub __pad_3: [u8; 1],
  #[doc = "source-name: SongTitle"]
  pub song_title: *const core::ffi::c_char
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SongGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongTitle"]
  pub song_title: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: SongTimerDisplay"]
  pub song_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: SongBarContainer"]
  pub song_bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Repertoire"]
  pub repertoire: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: RepertoireContainer"]
  pub repertoire_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongGaugeBar"]
  pub song_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: SoulVoiceContainer"]
  pub soul_voice_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulVoiceValueDisplay"]
  pub soul_voice_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: SoulVoiceGaugeBar"]
  pub soul_voice_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: SoulVoiceTickmark"]
  pub soul_voice_tickmark: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _armyRepertoireGem"]
  pub _army_repertoire_gem:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: _wandererRepertoireGem"]
  pub _wanderer_repertoire_gem:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: SongsPlayedContainer"]
  pub songs_played_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SongsPlayed"]
  pub songs_played: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _songIcon"]
  pub _song_icon: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: RadiantFinaleStatus"]
  pub radiant_finale_status: u8,
  pub __tail: [u8; 23]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
