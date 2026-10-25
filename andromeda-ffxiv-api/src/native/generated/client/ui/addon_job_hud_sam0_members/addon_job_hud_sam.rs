// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct KenkiGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: KenkiContainer"]
  pub kenki_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KenkiValueText"]
  pub kenki_value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: KenkiBarFill"]
  pub kenki_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: KenkiBarGain"]
  pub kenki_bar_gain: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: KenkiBarLoss"]
  pub kenki_bar_loss: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: KenkiMarker"]
  pub kenki_marker: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: MeditationContainer"]
  pub meditation_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _meditationGem"]
  pub _meditation_gem: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: _hasMeditationStack"]
  pub _has_meditation_stack: [u8; 3],
  #[doc = "source-name: MeditationStacksGlowing"]
  pub meditation_stacks_glowing: u8,
  #[doc = "source-name: MeditationStackCount"]
  pub meditation_stack_count: i32,
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32,
  #[doc = "source-name: MarkerPosition"]
  pub marker_position: i32,
  #[doc = "source-name: KenkiBarWidth"]
  pub kenki_bar_width: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: KenkiBarMaxWidth"]
  pub kenki_bar_max_width: i32,
  #[doc = "source-name: KenkiBarAnimating"]
  pub kenki_bar_animating: u8,
  #[doc = "source-name: MarkerVisible"]
  pub marker_visible: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: MarkerOffset"]
  pub marker_offset: i32,
  #[doc = "source-name: MarkerShift"]
  pub marker_shift: f32,
  #[doc = "source-name: KenkiCapped"]
  pub kenki_capped: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KenkiGauge {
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
pub struct KenkiGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: MeditationEnabled"]
  pub meditation_enabled: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: MeditationStackCount"]
  pub meditation_stack_count: i32,
  #[doc = "source-name: KenkiValue"]
  pub kenki_value: i32,
  #[doc = "source-name: KenkiMax"]
  pub kenki_max: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct KenkiGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KenkiContainer"]
  pub kenki_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: KenkiGaugeBar"]
  pub kenki_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: KenkiValueDisplay"]
  pub kenki_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: MeditationContainer"]
  pub meditation_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _meditationStacks"]
  pub _meditation_stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: _hasMeditationStack"]
  pub _has_meditation_stack: [u8; 3],
  #[doc = "source-name: MeditationStacksGlowing"]
  pub meditation_stacks_glowing: u8,
  #[doc = "source-name: MeditationStackCount"]
  pub meditation_stack_count: i32,
  #[doc = "source-name: GlowTimelineFrameId"]
  pub glow_timeline_frame_id: i32,
  #[doc = "source-name: KenkiCapped"]
  pub kenki_capped: u8,
  #[doc = "source-name: Visible"]
  pub visible: u8,
  pub __tail: [u8; 2]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KenkiGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
