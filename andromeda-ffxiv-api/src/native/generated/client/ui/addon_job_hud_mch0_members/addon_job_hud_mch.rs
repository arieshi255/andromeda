// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HeatGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: HeatContainer"]
  pub heat_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: HeatGaugeBar"]
  pub heat_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: HeatValueDisplay"]
  pub heat_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: OverheatTimer"]
  pub overheat_timer: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OverheatTimerText"]
  pub overheat_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: OverheatState"]
  pub overheat_state: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: BatteryContainer"]
  pub battery_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BatteryGaugeBar"]
  pub battery_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: BatteryValueDisplay"]
  pub battery_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: BatteryTimer"]
  pub battery_timer: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BatteryTimerTextContainer"]
  pub battery_timer_text_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BatteryTimerText"]
  pub battery_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: SummonState"]
  pub summon_state: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HeatGauge {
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
pub struct HeatGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: HeatEnabled"]
  pub heat_enabled: u8,
  #[doc = "source-name: BatteryEnabled"]
  pub battery_enabled: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: HeatValue"]
  pub heat_value: i32,
  #[doc = "source-name: HeatMax"]
  pub heat_max: i32,
  #[doc = "source-name: HeatMid"]
  pub heat_mid: i32,
  #[doc = "source-name: OverheatActive"]
  pub overheat_active: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: OverheatTimeLeft"]
  pub overheat_time_left: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: BatteryValue"]
  pub battery_value: i32,
  #[doc = "source-name: BatteryMax"]
  pub battery_max: i32,
  #[doc = "source-name: BatteryMid"]
  pub battery_mid: i32,
  #[doc = "source-name: SummonActive"]
  pub summon_active: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: SummonTimeLeft"]
  pub summon_time_left: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HeatGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: HeatContainer"]
  pub heat_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: HeatGaugeBar"]
  pub heat_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: HeatValueDisplay"]
  pub heat_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: OverheatTimerDisplay"]
  pub overheat_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: OverheatState"]
  pub overheat_state: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: BatteryContainer"]
  pub battery_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BatteryGaugeBar"]
  pub battery_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: BatteryValueDisplay"]
  pub battery_value_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  #[doc = "source-name: BarFillContainer"]
  pub bar_fill_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BatteryContainer2"]
  pub battery_container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SummonTimerDisplay"]
  pub summon_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HeatGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
