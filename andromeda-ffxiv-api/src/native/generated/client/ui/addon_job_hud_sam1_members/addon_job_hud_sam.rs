// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SenGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SetsuNode"]
  pub setsu_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GetsuNode"]
  pub getsu_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KaNode"]
  pub ka_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SetsuGlow"]
  pub setsu_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GetsuGlow"]
  pub getsu_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KaGlow"]
  pub ka_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: HasSetsu"]
  pub has_setsu: u8,
  #[doc = "source-name: HasGetsu"]
  pub has_getsu: u8,
  #[doc = "source-name: HasKa"]
  pub has_ka: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenGauge {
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
pub struct SenGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: HasSetsu"]
  pub has_setsu: u8,
  #[doc = "source-name: HasGetsu"]
  pub has_getsu: u8,
  #[doc = "source-name: HasKa"]
  pub has_ka: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SenGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Gems"]
  pub gems: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SetsuNode"]
  pub setsu_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GetsuNode"]
  pub getsu_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KaNode"]
  pub ka_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SetsuGlow"]
  pub setsu_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GetsuGlow"]
  pub getsu_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KaGlow"]
  pub ka_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: HasSetsu"]
  pub has_setsu: u8,
  #[doc = "source-name: HasGetsu"]
  pub has_getsu: u8,
  #[doc = "source-name: HasKa"]
  pub has_ka: u8,
  #[doc = "source-name: HasAll"]
  pub has_all: u8,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
