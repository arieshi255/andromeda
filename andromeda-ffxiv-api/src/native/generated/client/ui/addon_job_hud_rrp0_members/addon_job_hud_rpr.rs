// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoulGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container2"]
  pub container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulMarker"]
  pub soul_marker: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: SoulBarOutline"]
  pub soul_bar_outline: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulBarEffects"]
  pub soul_bar_effects: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulBarFill"]
  pub soul_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: SoulBarGain"]
  pub soul_bar_gain: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: SoulBarLoss"]
  pub soul_bar_loss: *mut crate::native::component::gui::AtkImageNode,
  pub __pad_0: [u8; 48],
  #[doc = "source-name: SoulTextContainer"]
  pub soul_text_container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ShroudMarker"]
  pub shroud_marker: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ShroudBarOutline"]
  pub shroud_bar_outline: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ShroudBarEffects"]
  pub shroud_bar_effects: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ShroudBarFill"]
  pub shroud_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: ShroudBarGain"]
  pub shroud_bar_gain: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: ShroudBarLoss"]
  pub shroud_bar_loss: *mut crate::native::component::gui::AtkImageNode,
  pub __pad_1: [u8; 48],
  #[doc = "source-name: ShroudTextContainer"]
  pub shroud_text_container: *mut crate::native::component::gui::AtkComponentBase,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoulGauge {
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
pub struct SoulGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: ShroudEnabled"]
  pub shroud_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: SoulValue"]
  pub soul_value: i32,
  #[doc = "source-name: ShroudValue"]
  pub shroud_value: i32,
  #[doc = "source-name: SoulMax"]
  pub soul_max: i32,
  #[doc = "source-name: ShroudMax"]
  pub shroud_max: i32,
  #[doc = "source-name: SoulMid"]
  pub soul_mid: i32,
  #[doc = "source-name: ShroudMid"]
  pub shroud_mid: i32,
  #[doc = "source-name: Enshrouded"]
  pub enshrouded: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoulGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ShroudContainer"]
  pub shroud_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SoulGaugeBar"]
  pub soul_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: SoulValueDisplay"]
  pub soul_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ShroudGaugeBar"]
  pub shroud_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: ShroudValueDisplay"]
  pub shroud_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoulGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
