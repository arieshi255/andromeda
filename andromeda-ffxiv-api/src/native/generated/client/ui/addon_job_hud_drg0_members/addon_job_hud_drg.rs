// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DragonGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container2"]
  pub container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LotDStatus"]
  pub lot_d_status: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: LotDTimerText"]
  pub lot_d_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: LotDTimerGaugeBar"]
  pub lot_d_timer_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: FirstMindsFocusContainer"]
  pub first_minds_focus_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FirstMindsFocusContainer2"]
  pub first_minds_focus_container2: *mut crate::native::component::gui::AtkResNode
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragonGauge {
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
pub struct DragonGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: FirstMindsFocusEnabled"]
  pub first_minds_focus_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: LotDStatus"]
  pub lot_d_status: i32,
  #[doc = "source-name: LotDTimer"]
  pub lot_d_timer: i32,
  #[doc = "source-name: LotDMax"]
  pub lot_d_max: i32,
  #[doc = "source-name: FirstMindsFocusCount"]
  pub first_minds_focus_count: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DragonGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LotDTimerDisplay"]
  pub lot_d_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: LotDTimerGaugeBar"]
  pub lot_d_timer_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: FirstMindsFocusContainer"]
  pub first_minds_focus_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FirstMindsFocusContainer2"]
  pub first_minds_focus_container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FirstMindsFocusReady"]
  pub first_minds_focus_ready: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: FirstMindsFocus1"]
  pub first_minds_focus1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: FirstMindsFocusGlow1"]
  pub first_minds_focus_glow1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FirstMindsFocus2"]
  pub first_minds_focus2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: FirstMindsFocusGlow2"]
  pub first_minds_focus_glow2: *mut crate::native::component::gui::AtkResNode
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragonGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
