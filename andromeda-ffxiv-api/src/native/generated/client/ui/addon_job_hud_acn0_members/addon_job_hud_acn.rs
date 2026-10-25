// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AetherflowACNGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: _aetherflowStacks"]
  pub _aetherflow_stacks:
    [crate::native::client::ui::addon_job_hud_acn0_members::aetherflow_acn_gauge_members::AetherflowACNStack; 3],
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherflowACNGauge {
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
#[repr(C)]
pub struct AetherflowACNGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: AetherflowStacks"]
  pub aetherflow_stacks: u8,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AetherflowACNGaugeSimple {
    #[doc = "source-name: AddonJobHudGauge"]
    pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
    #[doc = "source-name: _aetherflowStacks"]
    pub _aetherflow_stacks: [crate::native::client::ui::addon_job_hud_acn0_members::aetherflow_acn_gauge_simple_members::AetherflowACNStackSimple; 3],
    #[doc = "source-name: TimelineFrameId"]
    pub timeline_frame_id: i32,
    pub __tail: [u8; 4],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherflowACNGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
