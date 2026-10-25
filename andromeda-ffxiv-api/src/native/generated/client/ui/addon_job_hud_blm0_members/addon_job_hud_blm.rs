// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ElementalGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ElementalCrescent"]
  pub elemental_crescent: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ElementActive"]
  pub element_active: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: ElementStacks"]
  pub element_stacks: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _elementStack"]
  pub _element_stack: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: TimelineStartFrameId"]
  pub timeline_start_frame_id: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ElementOrbContainer"]
  pub element_orb_container: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: FireOrb"]
  pub fire_orb: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: IceOrb"]
  pub ice_orb: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _umbralHearts"]
  pub _umbral_hearts: [crate::native::client::ui::addon_job_hud_blm0_members::elemental_gauge_members::UmbralHeart; 3],
  #[doc = "source-name: UmbralHeartContainer"]
  pub umbral_heart_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: UmbralHeartTimelineFrameId"]
  pub umbral_heart_timeline_frame_id: i32,
  pub __pad_2: [u8; 12],
  #[doc = "source-name: EnochianBar"]
  pub enochian_bar: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EnochianBarFill"]
  pub enochian_bar_fill: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: EnochianDialContainer"]
  pub enochian_dial_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EnochianDial"]
  pub enochian_dial: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: EnochianActive"]
  pub enochian_active: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: EnochianTimePassed"]
  pub enochian_time_passed: i32,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: PolyglotContainer"]
  pub polyglot_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _polyglot"]
  pub _polyglot: [crate::native::client::ui::addon_job_hud_blm0_members::elemental_gauge_members::PolyglotStack; 3],
  #[doc = "source-name: PolyglotTimelineFrameId"]
  pub polyglot_timeline_frame_id: i32,
  #[doc = "source-name: PolyglotStacks"]
  pub polyglot_stacks: i32,
  #[doc = "source-name: PolyglotMax"]
  pub polyglot_max: i32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: ParadoxContainer"]
  pub paradox_container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ParadoxNeedle"]
  pub paradox_needle: *mut crate::native::component::gui::AtkImageNode,
  pub __pad_6: [u8; 8],
  #[doc = "source-name: ParadoxGem"]
  pub paradox_gem: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ParadoxGemGlow"]
  pub paradox_gem_glow: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ParadoxGemBase"]
  pub paradox_gem_base: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ElementalGauge {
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
pub struct ElementalGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: ElementActive"]
  pub element_active: u8,
  #[doc = "source-name: EnochianActive"]
  pub enochian_active: u8,
  #[doc = "source-name: PolyglotEnabled"]
  pub polyglot_enabled: u8,
  #[doc = "source-name: ParadoxEnabled"]
  pub paradox_enabled: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ElementStacks"]
  pub element_stacks: i32,
  #[doc = "source-name: ElementStackMax"]
  pub element_stack_max: i32,
  #[doc = "source-name: ElementTimeLeft"]
  pub element_time_left: i32,
  #[doc = "source-name: ElementMaxTime"]
  pub element_max_time: i32,
  #[doc = "source-name: UmbralHearts"]
  pub umbral_hearts: i32,
  #[doc = "source-name: EnochianTimer"]
  pub enochian_timer: i32,
  #[doc = "source-name: EnochianMaxTime"]
  pub enochian_max_time: i32,
  #[doc = "source-name: PolyglotStacks"]
  pub polyglot_stacks: i32,
  #[doc = "source-name: PolyglotMax"]
  pub polyglot_max: i32,
  #[doc = "source-name: ParadoxReady"]
  pub paradox_ready: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ElementalGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Container2"]
  pub container2: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _elementStack"]
  pub _element_stack: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: _umbralHearts"]
  pub _umbral_hearts: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: ElementalIcon"]
  pub elemental_icon: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: EnochianGauge"]
  pub enochian_gauge: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: EnochianGaugeBar"]
  pub enochian_gauge_bar: *mut crate::native::component::gui::AtkComponentGaugeBar,
  #[doc = "source-name: _polyglotGems"]
  pub _polyglot_gems: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase; 3],
  #[doc = "source-name: ParadoxGem"]
  pub paradox_gem: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ElementStacks"]
  pub element_stacks: i32,
  #[doc = "source-name: ElementStackMax"]
  pub element_stack_max: i32,
  #[doc = "source-name: UmbralHeartCount"]
  pub umbral_heart_count: i32,
  pub __pad_0: [u8; 5],
  #[doc = "source-name: ParadoxReady"]
  pub paradox_ready: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: PolyglotStacks"]
  pub polyglot_stacks: i32,
  #[doc = "source-name: TimelineFrameId"]
  pub timeline_frame_id: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ElementalGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
