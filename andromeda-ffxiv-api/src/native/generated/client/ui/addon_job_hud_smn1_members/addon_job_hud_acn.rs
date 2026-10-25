// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TranceGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CarbunclePlate"]
  pub carbuncle_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CarbuncleBar"]
  pub carbuncle_bar: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: CarbuncleGaugeValue"]
  pub carbuncle_gauge_value: *mut crate::native::component::gui::AtkTextNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: SummonPlate"]
  pub summon_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SummonHead"]
  pub summon_head: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: TranceGaugeValue"]
  pub trance_gauge_value: *mut crate::native::component::gui::AtkTextNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: TranceBarFill"]
  pub trance_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: WingContainer"]
  pub wing_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Wing"]
  pub wing: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100SummonPlate"]
  pub lv100_summon_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100SummonHead"]
  pub lv100_summon_head: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100TranceGaugeValue"]
  pub lv100_trance_gauge_value: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: Lv100TranceBarFill"]
  pub lv100_trance_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: Lv100WingContainer"]
  pub lv100_wing_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100Wing"]
  pub lv100_wing: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100BladeContainer"]
  pub lv100_blade_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Lv100Blade"]
  pub lv100_blade: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EgiGems"]
  pub egi_gems: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EgiTimerDisplay"]
  pub egi_timer_display: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: IfritGauge"]
  pub ifrit_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_members::EgiGauge,
  #[doc = "source-name: TitanGauge"]
  pub titan_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_members::EgiGauge,
  #[doc = "source-name: GarudaGauge"]
  pub garuda_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_members::EgiGauge,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TranceGauge {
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
#[repr(C, align(4))]
pub struct TranceGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: BahamutPlateEnabled"]
  pub bahamut_plate_enabled: u8,
  #[doc = "source-name: SolarBahamutEnabled"]
  pub solar_bahamut_enabled: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Phase"]
  pub phase: i32,
  #[doc = "source-name: SummonTimeLeft"]
  pub summon_time_left: i32,
  #[doc = "source-name: SummonTimeMax"]
  pub summon_time_max: i32,
  #[doc = "source-name: EgiCount"]
  pub egi_count: i32,
  #[doc = "source-name: IfritReady"]
  pub ifrit_ready: u8,
  #[doc = "source-name: TitanReady"]
  pub titan_ready: u8,
  #[doc = "source-name: GarudaReady"]
  pub garuda_ready: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: int30"]
  pub int30: i32,
  #[doc = "source-name: int34"]
  pub int34: i32,
  #[doc = "source-name: int38"]
  pub int38: i32,
  #[doc = "source-name: CurrentEgi"]
  pub current_egi: i32,
  #[doc = "source-name: Attunement"]
  pub attunement: i32,
  #[doc = "source-name: EgiTimeLeft"]
  pub egi_time_left: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TranceGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: TranceGaugeBar"]
  pub trance_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: SummonIcon"]
  pub summon_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: TranceTimerDisplay"]
  pub trance_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EgiContainer"]
  pub egi_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EgiTimerDisplay"]
  pub egi_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: IfritGauge"]
  pub ifrit_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_simple_members::EgiGaugeSimple,
  #[doc = "source-name: TitanGauge"]
  pub titan_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_simple_members::EgiGaugeSimple,
  #[doc = "source-name: GarudaGauge"]
  pub garuda_gauge: crate::native::client::ui::addon_job_hud_smn1_members::trance_gauge_simple_members::EgiGaugeSimple,
  #[doc = "source-name: EgiIconContainer"]
  pub egi_icon_container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: EgiIcons"]
  pub egi_icons: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: IfritIcon"]
  pub ifrit_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: TitanIcon"]
  pub titan_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GarudaIcon"]
  pub garuda_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EgiActive"]
  pub egi_active: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TranceGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
