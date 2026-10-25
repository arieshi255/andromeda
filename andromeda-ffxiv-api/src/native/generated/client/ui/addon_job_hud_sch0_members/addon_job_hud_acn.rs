// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FaerieGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeriePlateContainer"]
  pub faerie_plate_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SeraphTimerText"]
  pub seraph_timer_text: *mut crate::native::component::gui::AtkTextNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: FaeGaugeTextContainer"]
  pub fae_gauge_text_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeGaugeText"]
  pub fae_gauge_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: FaeBarFillAbsent"]
  pub fae_bar_fill_absent: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: FaeBarFillSeraph"]
  pub fae_bar_fill_seraph: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: FaeBarFillStandard"]
  pub fae_bar_fill_standard: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: FaeBarGain"]
  pub fae_bar_gain: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeBarLoss"]
  pub fae_bar_loss: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeriePlate"]
  pub faerie_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeBarMaxWidth"]
  pub fae_bar_max_width: i32,
  #[doc = "source-name: FaeBarWidth"]
  pub fae_bar_width: i32,
  #[doc = "source-name: FaeBarTargetWidth"]
  pub fae_bar_target_width: i32,
  #[doc = "source-name: FaeBarWidthChange"]
  pub fae_bar_width_change: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: FaeBarAnimating"]
  pub fae_bar_animating: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: HasFaerie"]
  pub has_faerie: u8,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FaerieGauge {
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
pub struct FaerieGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: FaeValue"]
  pub fae_value: i32,
  #[doc = "source-name: FaeMax"]
  pub fae_max: i32,
  #[doc = "source-name: Aetherpact"]
  pub aetherpact: u8,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: FaerieSummoned"]
  pub faerie_summoned: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: FaeMilestone"]
  pub fae_milestone: i32,
  #[doc = "source-name: SeraphTimeLeft"]
  pub seraph_time_left: i32,
  #[doc = "source-name: SeraphMaxTime"]
  pub seraph_max_time: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FaerieGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container2"]
  pub container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeGaugeBar"]
  pub fae_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: FaeGaugeBarFill"]
  pub fae_gauge_bar_fill: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FaeValueDisplay"]
  pub fae_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: FaeBarState"]
  pub fae_bar_state: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SeraphContainer"]
  pub seraph_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SeraphTimerDisplay"]
  pub seraph_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FaerieGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
