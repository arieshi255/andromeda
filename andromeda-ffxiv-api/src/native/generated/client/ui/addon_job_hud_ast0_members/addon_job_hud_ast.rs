// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ArcanaCard {
  #[doc = "source-name: CardComponent"]
  pub card_component: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Symbol"]
  pub symbol: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Frame"]
  pub frame: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ArcanumId"]
  pub arcanum_id: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ArcanaGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: GaugePlate"]
  pub gauge_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CardI"]
  pub card_i: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: CardII"]
  pub card_ii: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: CardIII"]
  pub card_iii: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: MinorArcanaCard"]
  pub minor_arcana_card: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ArcanaGauge {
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
pub struct ArcanaGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: MinorArcanaEnabled"]
  pub minor_arcana_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ArcanumIdI"]
  pub arcanum_id_i: i32,
  #[doc = "source-name: ArcanumIdII"]
  pub arcanum_id_ii: i32,
  #[doc = "source-name: ArcanumIdIII"]
  pub arcanum_id_iii: i32,
  #[doc = "source-name: MinorArcanumId"]
  pub minor_arcanum_id: i32,
  #[doc = "source-name: FrameColor"]
  pub frame_color: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ArcanaGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: CardI"]
  pub card_i: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: CardII"]
  pub card_ii: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: CardIII"]
  pub card_iii: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard,
  #[doc = "source-name: MinorArcanaCard"]
  pub minor_arcana_card: crate::native::client::ui::addon_job_hud_ast0_members::ArcanaCard
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ArcanaGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
