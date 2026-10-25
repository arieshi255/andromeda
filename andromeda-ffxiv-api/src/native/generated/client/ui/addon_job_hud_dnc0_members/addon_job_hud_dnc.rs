// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StepGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: DanceStatus"]
  pub dance_status: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _stepIcons"]
  pub _step_icons: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: CompletedSteps"]
  pub completed_steps: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: StandardFinishTimerContainer"]
  pub standard_finish_timer_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StandardFinishTimerIcon"]
  pub standard_finish_timer_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StandardFinishTimerText"]
  pub standard_finish_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: StandardFinishActive"]
  pub standard_finish_active: i32,
  pub __tail: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StepGauge {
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
pub struct StepGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: Dancing"]
  pub dancing: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: DanceStatus"]
  pub dance_status: i32,
  #[doc = "source-name: CompletedSteps"]
  pub completed_steps: i32,
  #[doc = "source-name: _steps"]
  pub _steps: [i32; 4],
  #[doc = "source-name: StandardFinishActive"]
  pub standard_finish_active: i32,
  #[doc = "source-name: StandardFinishTimeLeft"]
  pub standard_finish_time_left: i32,
  #[doc = "source-name: FinishEffect"]
  pub finish_effect: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StepGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: DanceStatus"]
  pub dance_status: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _stepIcons"]
  pub _step_icons: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: CompletedSteps"]
  pub completed_steps: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: StandardFinishTimerContainer"]
  pub standard_finish_timer_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StandardFinishTimerIcon"]
  pub standard_finish_timer_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StandardFinishTimerText"]
  pub standard_finish_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: StandardFinishActive"]
  pub standard_finish_active: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StepGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
