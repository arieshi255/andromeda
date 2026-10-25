// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PowderCartridge {
  #[doc = "source-name: State"]
  pub state: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Component"]
  pub component: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkResNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PowderGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: StanceIconFrame"]
  pub stance_icon_frame: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: AmmoContainer"]
  pub ammo_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: RecoilContainer"]
  pub recoil_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: StanceIcon"]
  pub stance_icon: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Cartridge3Enabled"]
  pub cartridge3_enabled: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: RecoilNode"]
  pub recoil_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: AmmoPlate"]
  pub ammo_plate: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _powderCartridges"]
  pub _powder_cartridges: [crate::native::client::ui::addon_job_hud_gnb0_members::PowderCartridge; 3],
  #[doc = "source-name: Bloodfest"]
  pub bloodfest: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PowderGauge {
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
pub struct PowderGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: CartridgesEnabled"]
  pub cartridges_enabled: u8,
  #[doc = "source-name: TankStance"]
  pub tank_stance: u8,
  #[doc = "source-name: Cartridge3Enabled"]
  pub cartridge3_enabled: u8,
  #[doc = "source-name: Bloodfest"]
  pub bloodfest: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Ammo"]
  pub ammo: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PowderGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: _powderCartridges"]
  pub _powder_cartridges: [crate::native::client::ui::addon_job_hud_gnb0_members::PowderCartridge; 3],
  #[doc = "source-name: StanceIcon"]
  pub stance_icon: *mut crate::native::component::gui::AtkComponentBase,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: TwoGems"]
  pub two_gems: *mut crate::native::component::gui::AtkResNode,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PowderGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
