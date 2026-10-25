// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BalanceGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: BlackManaBar"]
  pub black_mana_bar: crate::native::client::ui::addon_job_hud_rdm0_members::balance_gauge_members::ManaBar,
  #[doc = "source-name: WhiteManaBar"]
  pub white_mana_bar: crate::native::client::ui::addon_job_hud_rdm0_members::balance_gauge_members::ManaBar,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EffectsContainer"]
  pub effects_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Effects"]
  pub effects: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BarContainer"]
  pub bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BarBackDrop"]
  pub bar_back_drop: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ManaStackContainer"]
  pub mana_stack_container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: _manaStacks"]
  pub _mana_stacks: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: ComboFlash"]
  pub combo_flash: u8,
  #[doc = "source-name: NoComboFlash"]
  pub no_combo_flash: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: EffectsPosition"]
  pub effects_position: i32,
  #[doc = "source-name: ComboReady"]
  pub combo_ready: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: CrystalState"]
  pub crystal_state: i32,
  #[doc = "source-name: ManaStackCount"]
  pub mana_stack_count: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalanceGauge {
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
pub struct BalanceGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: ManaStacksEnabled"]
  pub mana_stacks_enabled: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: BlackMana"]
  pub black_mana: i32,
  #[doc = "source-name: WhiteMana"]
  pub white_mana: i32,
  #[doc = "source-name: MaxMana"]
  pub max_mana: i32,
  #[doc = "source-name: BlackMidMana"]
  pub black_mid_mana: i32,
  #[doc = "source-name: WhiteMidMana"]
  pub white_mid_mana: i32,
  #[doc = "source-name: ManaStacks"]
  pub mana_stacks: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BalanceGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: BlackManaGaugeBar"]
  pub black_mana_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: WhiteManaGaugeBar"]
  pub white_mana_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: _manaValueDisplay"]
  pub _mana_value_display:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenttextninegrid; 2],
  pub __pad_0: [u8; 8],
  #[doc = "source-name: BarContainer"]
  pub bar_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Crystal"]
  pub crystal: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Crystal2"]
  pub crystal2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ManaStackContainer"]
  pub mana_stack_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ManaStackGlow"]
  pub mana_stack_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ManaStack1"]
  pub mana_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ManaStack2"]
  pub mana_stack2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ManaStack3"]
  pub mana_stack3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ComboReadyState"]
  pub combo_ready_state: i32,
  #[doc = "source-name: CrystalState"]
  pub crystal_state: i32,
  #[doc = "source-name: ComboReady"]
  pub combo_ready: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: ManaStackCount"]
  pub mana_stack_count: i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalanceGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
