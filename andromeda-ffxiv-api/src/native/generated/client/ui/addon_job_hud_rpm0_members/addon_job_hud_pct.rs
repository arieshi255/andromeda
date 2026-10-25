// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CanvasGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CreaturePartBox"]
  pub creature_part_box: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CreaturePartPom"]
  pub creature_part_pom: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePartWing"]
  pub creature_part_wing: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePartClaw"]
  pub creature_part_claw: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePortrait"]
  pub creature_portrait: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: MooglePortrait"]
  pub moogle_portrait: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: MadeenPortrait"]
  pub madeen_portrait: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreatureCanvas"]
  pub creature_canvas: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CreaturePomPainting"]
  pub creature_pom_painting: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreatureWingPainting"]
  pub creature_wing_painting: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreatureClawPainting"]
  pub creature_claw_painting: *mut crate::native::component::gui::AtkComponentBase,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: WeaponPaintingHammer"]
  pub weapon_painting_hammer: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LandscapePaintingStarrySky"]
  pub landscape_painting_starry_sky: *mut crate::native::component::gui::AtkComponentBase,
  pub __tail: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasGauge {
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
pub struct CanvasGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: WeaponEnabled"]
  pub weapon_enabled: u8,
  #[doc = "source-name: LandscapeEnabled"]
  pub landscape_enabled: u8,
  #[doc = "source-name: MadeenEnabled"]
  pub madeen_enabled: u8,
  #[doc = "source-name: CreaturePortrait"]
  pub creature_portrait: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: CreaturePartFlags"]
  pub creature_part_flags: i32,
  #[doc = "source-name: CreatureMotif"]
  pub creature_motif: i32,
  #[doc = "source-name: WeaponMotif"]
  pub weapon_motif: u8,
  #[doc = "source-name: LandscapeMotif"]
  pub landscape_motif: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CanvasGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CreaturePartBox"]
  pub creature_part_box: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CreaturePartPom"]
  pub creature_part_pom: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePartWing"]
  pub creature_part_wing: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePartClaw"]
  pub creature_part_claw: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePortrait"]
  pub creature_portrait: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreatureCanvas"]
  pub creature_canvas: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: WeaponCanvas"]
  pub weapon_canvas: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: LandscapeCanvas"]
  pub landscape_canvas: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CreaturePartFlags"]
  pub creature_part_flags: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: CreatureMotif"]
  pub creature_motif: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: WeaponMotif"]
  pub weapon_motif: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
