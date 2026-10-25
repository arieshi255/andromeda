// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddersgallGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: AdderstingContainer"]
  pub addersting_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _addersgallGem"]
  pub _addersgall_gem: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: _adderstingGem"]
  pub _addersting_gem: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: TimerBar"]
  pub timer_bar: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: TimerFill"]
  pub timer_fill: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Addersgall"]
  pub addersgall: i32,
  #[doc = "source-name: Addersting"]
  pub addersting: i32,
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddersgallGauge {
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
pub struct AddersgallGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: AdderstingEnabled"]
  pub addersting_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Addersgall"]
  pub addersgall: i32,
  #[doc = "source-name: Addersting"]
  pub addersting: i32,
  #[doc = "source-name: AddersgallTimer"]
  pub addersgall_timer: i32,
  #[doc = "source-name: AddersgallTimerMax"]
  pub addersgall_timer_max: i32,
  #[doc = "source-name: InCombat"]
  pub in_combat: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddersgallGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: AdderstingContainer"]
  pub addersting_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _addersgallGem"]
  pub _addersgall_gem: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: _adderstingGem"]
  pub _addersting_gem: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: TimerGaugeBar"]
  pub timer_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: Addersgall"]
  pub addersgall: i32,
  #[doc = "source-name: Addersting"]
  pub addersting: i32,
  #[doc = "source-name: AddersgallTimelineFrameId"]
  pub addersgall_timeline_frame_id: i32,
  #[doc = "source-name: AdderstingTimelineFrameId"]
  pub addersting_timeline_frame_id: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddersgallGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
