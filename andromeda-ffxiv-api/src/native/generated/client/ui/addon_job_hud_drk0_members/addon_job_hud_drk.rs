// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BloodGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StanceGemContainer"]
  pub stance_gem_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SwordGlow"]
  pub sword_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StanceGem"]
  pub stance_gem: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BloodValueText"]
  pub blood_value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: BloodGaugeBar"]
  pub blood_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BloodGauge {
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
pub struct BloodGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: BarEnabled"]
  pub bar_enabled: u8,
  #[doc = "source-name: TankStance"]
  pub tank_stance: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: BloodValue"]
  pub blood_value: i32,
  #[doc = "source-name: BloodMax"]
  pub blood_max: i32,
  #[doc = "source-name: BloodMid"]
  pub blood_mid: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BloodGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BarContainer"]
  pub bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StanceIcon"]
  pub stance_icon: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BloodValueDisplay"]
  pub blood_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: BloodGaugeBar"]
  pub blood_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BloodGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
