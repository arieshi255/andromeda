// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HealingGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LilyContainer"]
  pub lily_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BloodLily"]
  pub blood_lily: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LiliesSpent"]
  pub lilies_spent: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _lily"]
  pub _lily: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: LilyCount"]
  pub lily_count: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Branch"]
  pub branch: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Shine"]
  pub shine: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BranchContainer"]
  pub branch_container: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HealingGauge {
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
pub struct HealingGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: BloodLilyEnabled"]
  pub blood_lily_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: LilyCount"]
  pub lily_count: i32,
  #[doc = "source-name: LiliesSpent"]
  pub lilies_spent: i32,
  #[doc = "source-name: LilyTimer"]
  pub lily_timer: i32,
  #[doc = "source-name: LilyTimerMax"]
  pub lily_timer_max: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HealingGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LilyGem1"]
  pub lily_gem1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LilyGem2"]
  pub lily_gem2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LilyGem3"]
  pub lily_gem3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LilyGemGlow1"]
  pub lily_gem_glow1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LilyGemGlow2"]
  pub lily_gem_glow2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LilyGemGlow3"]
  pub lily_gem_glow3: *mut crate::native::component::gui::AtkResNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: BloodLilyContainer"]
  pub blood_lily_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BloodGem1"]
  pub blood_gem1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BloodGem2"]
  pub blood_gem2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BloodGem3"]
  pub blood_gem3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BloodGemGlow1"]
  pub blood_gem_glow1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BloodGemGlow2"]
  pub blood_gem_glow2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BloodGemGlow3"]
  pub blood_gem_glow3: *mut crate::native::component::gui::AtkResNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: LilyTimerGaugeBar"]
  pub lily_timer_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HealingGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
