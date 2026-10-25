// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaletteGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: PaletteBar"]
  pub palette_bar:
    *mut crate::native::client::ui::addon_job_hud_rpm1_members::palette_gauge_members::PaletteBarStandard,
  #[doc = "source-name: PaintStacks"]
  pub paint_stacks:
    *mut crate::native::client::ui::addon_job_hud_rpm1_members::palette_gauge_members::PaintStacksStandard
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaletteGauge {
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
pub struct PaletteGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: SubtractiveActive"]
  pub subtractive_active: u8,
  #[doc = "source-name: WhitePaintEnabled"]
  pub white_paint_enabled: u8,
  #[doc = "source-name: BlackPaintEnabled"]
  pub black_paint_enabled: u8,
  #[doc = "source-name: PaletteValue"]
  pub palette_value: i32,
  #[doc = "source-name: PaletteMax"]
  pub palette_max: i32,
  #[doc = "source-name: PaletteMid"]
  pub palette_mid: i32,
  #[doc = "source-name: WhitePaint"]
  pub white_paint: i32,
  #[doc = "source-name: BlackPaint"]
  pub black_paint: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaletteGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: PaletteBar"]
  pub palette_bar:
    *mut crate::native::client::ui::addon_job_hud_rpm1_members::palette_gauge_simple_members::PaletteBarSimple,
  #[doc = "source-name: PaintStacks"]
  pub paint_stacks:
    *mut crate::native::client::ui::addon_job_hud_rpm1_members::palette_gauge_simple_members::PaintStacksSimple
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaletteGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
