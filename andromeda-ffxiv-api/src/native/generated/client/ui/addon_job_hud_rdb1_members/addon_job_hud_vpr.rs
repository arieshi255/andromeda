// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SerpentOfferingsGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: _offeringsBar"]
  pub _offerings_bar:
    *mut crate::native::client::ui::addon_job_hud_rdb1_members::serpent_offerings_gauge_members::OfferingsBar,
  #[doc = "source-name: _tributeCounter"]
  pub _tribute_counter:
    *mut crate::native::client::ui::addon_job_hud_rdb1_members::serpent_offerings_gauge_members::TributeCounter
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentOfferingsGauge {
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
pub struct SerpentOfferingsGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: GaugeValue"]
  pub gauge_value: i32,
  #[doc = "source-name: GaugeMid"]
  pub gauge_mid: i32,
  #[doc = "source-name: GaugeMax"]
  pub gauge_max: i32,
  #[doc = "source-name: TributesUnlocked"]
  pub tributes_unlocked: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: TributeStacks"]
  pub tribute_stacks: i32,
  #[doc = "source-name: TributeMax"]
  pub tribute_max: i32,
  #[doc = "source-name: TributeTimeLeft"]
  pub tribute_time_left: i32,
  #[doc = "source-name: TributeMaxTime"]
  pub tribute_max_time: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SerpentOfferingsGaugeSimple {
    #[doc = "source-name: AddonJobHudGauge"]
    pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
    #[doc = "source-name: _offeringsBar"]
    pub _offerings_bar: *mut crate::native::client::ui::addon_job_hud_rdb1_members::serpent_offerings_gauge_simple_members::OfferingsBarSimple,
    #[doc = "source-name: _tributeCounter"]
    pub _tribute_counter: *mut crate::native::client::ui::addon_job_hud_rdb1_members::serpent_offerings_gauge_simple_members::TributeCounterSimple,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentOfferingsGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
