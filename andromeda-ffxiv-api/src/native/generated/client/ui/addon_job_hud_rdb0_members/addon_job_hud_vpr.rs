// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VipersightGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: ViperBlades"]
  pub viper_blades:
    *mut crate::native::client::ui::addon_job_hud_rdb0_members::vipersight_gauge_members::ViperBladesStandard,
  #[doc = "source-name: RattlingCoil"]
  pub rattling_coil:
    *mut crate::native::client::ui::addon_job_hud_rdb0_members::vipersight_gauge_members::RattlingCoilStandard
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VipersightGauge {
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
pub struct VipersightGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: RattlingCoilsEnabled"]
  pub rattling_coils_enabled: u8,
  #[doc = "source-name: LeftGlow"]
  pub left_glow: u8,
  #[doc = "source-name: RightGlow"]
  pub right_glow: u8,
  #[doc = "source-name: ComboStep"]
  pub combo_step: i32,
  #[doc = "source-name: CoilStacks"]
  pub coil_stacks: i32,
  #[doc = "source-name: CoilMax"]
  pub coil_max: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VipersightGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: ViperBlades"]
  pub viper_blades:
    *mut crate::native::client::ui::addon_job_hud_rdb0_members::vipersight_gauge_simple_members::ViperBladesSimple,
  #[doc = "source-name: RattlingCoil"]
  pub rattling_coil:
    *mut crate::native::client::ui::addon_job_hud_rdb0_members::vipersight_gauge_simple_members::RattlingCoilSimple
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl VipersightGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
