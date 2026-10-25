// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AetherflowSMNGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: StackContainer1"]
  pub stack_container1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: StackContainer2"]
  pub stack_container2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Stack1"]
  pub stack1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Stack2"]
  pub stack2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Stack1Ready"]
  pub stack1_ready: u8,
  #[doc = "source-name: Stack2Ready"]
  pub stack2_ready: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherflowSMNGauge {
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
pub struct AetherflowSMNGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: AetherflowStacks"]
  pub aetherflow_stacks: i32,
  #[doc = "source-name: _prerequisites"]
  pub _prerequisites: [u8; 1],
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AetherflowSMNGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: StackContainer1"]
  pub stack_container1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: StackContainer2"]
  pub stack_container2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Stack1"]
  pub stack1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Stack2"]
  pub stack2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Stack1Ready"]
  pub stack1_ready: u8,
  #[doc = "source-name: Stack2Ready"]
  pub stack2_ready: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherflowSMNGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
