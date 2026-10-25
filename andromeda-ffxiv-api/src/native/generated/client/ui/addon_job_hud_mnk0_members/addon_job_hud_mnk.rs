// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BeastChakraGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: NadiContainer"]
  pub nadi_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakra1"]
  pub beast_chakra1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIcon1"]
  pub beast_chakra_icon1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId1"]
  pub beast_chakra_id1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakra2"]
  pub beast_chakra2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIcon2"]
  pub beast_chakra_icon2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId2"]
  pub beast_chakra_id2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakra3"]
  pub beast_chakra3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIcon3"]
  pub beast_chakra_icon3: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId3"]
  pub beast_chakra_id3: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: LunarNadi"]
  pub lunar_nadi: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: SolarNadi"]
  pub solar_nadi: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: NadiIcons"]
  pub nadi_icons: *mut crate::native::component::gui::AtkResNode,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: BlitzTimer"]
  pub blitz_timer: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BlitzTimerText"]
  pub blitz_timer_text: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: BlitzActive"]
  pub blitz_active: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: BlitzType"]
  pub blitz_type: i32,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: Nadi"]
  pub nadi: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraSlots"]
  pub beast_chakra_slots: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OpoOpoStack1"]
  pub opo_opo_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: RaptorStack1"]
  pub raptor_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoeurlStack1"]
  pub coeurl_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoeurlStack2"]
  pub coeurl_stack2: *mut crate::native::component::gui::AtkComponentBase
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraGauge {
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
pub struct BeastChakraGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: BeastChakraEnabled"]
  pub beast_chakra_enabled: u8,
  #[doc = "source-name: NadiEnabled"]
  pub nadi_enabled: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: BeastChakra1"]
  pub beast_chakra1: i32,
  #[doc = "source-name: BeastChakra2"]
  pub beast_chakra2: i32,
  #[doc = "source-name: BeastChakra3"]
  pub beast_chakra3: i32,
  #[doc = "source-name: LunarNadi"]
  pub lunar_nadi: u8,
  #[doc = "source-name: SolarNadi"]
  pub solar_nadi: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: BlitzTimeRemaining"]
  pub blitz_time_remaining: i32,
  #[doc = "source-name: BlitzType"]
  pub blitz_type: i32,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: OpoOpoEnabled"]
  pub opo_opo_enabled: u8,
  #[doc = "source-name: RaptorEnabled"]
  pub raptor_enabled: u8,
  #[doc = "source-name: CoeurlEnabled"]
  pub coeurl_enabled: u8,
  #[doc = "source-name: OpoOpoCount"]
  pub opo_opo_count: i32,
  #[doc = "source-name: RaptorCount"]
  pub raptor_count: i32,
  #[doc = "source-name: CoeurlCount"]
  pub coeurl_count: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BeastChakraGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: NadiContainer"]
  pub nadi_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakra1"]
  pub beast_chakra1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIconContainer1"]
  pub beast_chakra_icon_container1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraIcon1"]
  pub beast_chakra_icon1: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId1"]
  pub beast_chakra_id1: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: BeastChakra2"]
  pub beast_chakra2: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIconContainer2"]
  pub beast_chakra_icon_container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraIcon2"]
  pub beast_chakra_icon2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId2"]
  pub beast_chakra_id2: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: BeastChakra3"]
  pub beast_chakra3: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: BeastChakraIconContainer3"]
  pub beast_chakra_icon_container3: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraIcon3"]
  pub beast_chakra_icon3: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BeastChakraId3"]
  pub beast_chakra_id3: i32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: LunarNadi"]
  pub lunar_nadi: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: SolarNadi"]
  pub solar_nadi: *mut crate::native::component::gui::AtkComponentBase,
  pub __pad_3: [u8; 8],
  #[doc = "source-name: BlitzTimer"]
  pub blitz_timer: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: BlitzTimerDisplay"]
  pub blitz_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: LunarNadiFlash"]
  pub lunar_nadi_flash: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: SolarNadiFlash"]
  pub solar_nadi_flash: *mut crate::native::component::gui::AtkResNode,
  pub __pad_5: [u8; 8],
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: OpoOpoStack1"]
  pub opo_opo_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: RaptorStack1"]
  pub raptor_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoeurlStack1"]
  pub coeurl_stack1: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: CoeurlStack2"]
  pub coeurl_stack2: *mut crate::native::component::gui::AtkComponentBase
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
