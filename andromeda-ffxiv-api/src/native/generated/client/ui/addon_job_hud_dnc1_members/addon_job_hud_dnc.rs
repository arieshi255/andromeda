// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FeatherGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FeatherContainer"]
  pub feather_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _feathers"]
  pub _feathers: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: FeatherCount"]
  pub feather_count: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: EspritBar"]
  pub esprit_bar: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EspritValueContainer"]
  pub esprit_value_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EspritValueText"]
  pub esprit_value_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: EspritBarFill"]
  pub esprit_bar_fill: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: EspritBarGain"]
  pub esprit_bar_gain: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: EspritBarLoss"]
  pub esprit_bar_loss: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: SaberDanceState"]
  pub saber_dance_state: u8,
  pub __pad_1: [u8; 7],
  #[doc = "source-name: EspritBarTargetValue"]
  pub esprit_bar_target_value: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: EspritBarValue"]
  pub esprit_bar_value: i32,
  pub __tail: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FeatherGauge {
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
pub struct FeatherGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: EspritEnabled"]
  pub esprit_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: FeatherCount"]
  pub feather_count: i32,
  #[doc = "source-name: EspritValue"]
  pub esprit_value: i32,
  #[doc = "source-name: EspritMax"]
  pub esprit_max: i32,
  #[doc = "source-name: EspritMid"]
  pub esprit_mid: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FeatherGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: FeatherContainer"]
  pub feather_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _feathers"]
  pub _feathers: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 4],
  #[doc = "source-name: FeatherCount"]
  pub feather_count: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: EspritBarContainer"]
  pub esprit_bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EspritGaugeBar"]
  pub esprit_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: EspritBarFill"]
  pub esprit_bar_fill: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EspritValueDisplay"]
  pub esprit_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FeatherGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
