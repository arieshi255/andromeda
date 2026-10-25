// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DarksideGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: DarkArtsContainer"]
  pub dark_arts_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: DarkArts"]
  pub dark_arts: *mut crate::native::component::gui::AtkResNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: DarksideHelm"]
  pub darkside_helm: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: DarksideTimerText"]
  pub darkside_timer_text: *mut crate::native::component::gui::AtkTextNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: LivingShadowHelm"]
  pub living_shadow_helm: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LivingShadowTimerText"]
  pub living_shadow_timer_text: *mut crate::native::component::gui::AtkTextNode,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarksideGauge {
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
pub struct DarksideGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: DarkArtsEnabled"]
  pub dark_arts_enabled: u8,
  #[doc = "source-name: DarkArtsActive"]
  pub dark_arts_active: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: DarksideTimeLeft"]
  pub darkside_time_left: i32,
  #[doc = "source-name: DarksideTimeMax"]
  pub darkside_time_max: i32,
  #[doc = "source-name: LivingShadowTimeLeft"]
  pub living_shadow_time_left: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DarksideGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: DarkArtsGem"]
  pub dark_arts_gem: *mut crate::native::component::gui::AtkComponentBase,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: DarksideGaugeBar"]
  pub darkside_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: DarksideValueDisplay"]
  pub darkside_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: LivingShadow"]
  pub living_shadow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LivingShadowTimerDisplay"]
  pub living_shadow_timer_display: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarksideGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
