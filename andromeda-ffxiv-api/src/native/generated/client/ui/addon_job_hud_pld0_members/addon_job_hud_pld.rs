// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OathGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container2"]
  pub container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OathGaugeBar"]
  pub oath_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: OathMarker"]
  pub oath_marker: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: OathValueText"]
  pub oath_value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: StanceSigilContainer"]
  pub stance_sigil_container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: StanceSigil"]
  pub stance_sigil: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StanceGemLowLevel"]
  pub stance_gem_low_level: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OathGauge {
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
pub struct OathGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: TankStance"]
  pub tank_stance: u8,
  #[doc = "source-name: BarEnabled"]
  pub bar_enabled: u8,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: OathValue"]
  pub oath_value: i32,
  #[doc = "source-name: OathMax"]
  pub oath_max: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OathGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OathGaugeBar"]
  pub oath_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: OathGaugeBarFill"]
  pub oath_gauge_bar_fill: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OathValueDisplay"]
  pub oath_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: StanceIcon"]
  pub stance_icon: *mut crate::native::component::gui::AtkComponentBase,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OathGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
