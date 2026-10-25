// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DeathGauge {
  #[doc = "source-name: AddonJobHudGauge"]
  pub addon_job_hud_gauge: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge,
  #[doc = "source-name: Container"]
  pub container: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: _shroudStacks"]
  pub _shroud_stacks: [crate::native::client::ui::addon_job_hud_rrp1_members::death_gauge_members::ShroudStack; 5],
  pub __pad_0: [u8; 8],
  #[doc = "source-name: EnshroudTimerDisplay"]
  pub enshroud_timer_display: *mut crate::native::component::gui::AtkComponentTextNineGrid
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGauge {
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
pub struct DeathGaugeData {
  #[doc = "source-name: AddonJobHudGaugeData"]
  pub addon_job_hud_gauge_data: crate::native::client::ui::addon_job_hud_members::AddonJobHudGaugeData,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: Enshrouded"]
  pub enshrouded: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: LemureShroudStacks"]
  pub lemure_shroud_stacks: i32,
  #[doc = "source-name: VoidShroudStacks"]
  pub void_shroud_stacks: i32,
  #[doc = "source-name: EnshroudTimer"]
  pub enshroud_timer: i32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DeathGaugeSimple {
  pub __storage: [u8; 216]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge"]
  pub const ADDON_JOB_HUD_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: AddonJobHudGauge"]
  pub unsafe fn addon_job_hud_gauge(&self) -> crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_JOB_HUD_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: AddonJobHudGauge"]
  pub unsafe fn set_addon_job_hud_gauge(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_members::AddonJobHudGauge
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_JOB_HUD_GAUGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: Container"]
  pub const CONTAINER_OFFSET: usize = 16;
  #[doc = "source-name: Container"]
  pub unsafe fn container(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: Container"]
  pub unsafe fn set_container(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTAINER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: EnshroudIndicator"]
  pub const ENSHROUD_INDICATOR_OFFSET: usize = 24;
  #[doc = "source-name: EnshroudIndicator"]
  pub unsafe fn enshroud_indicator(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENSHROUD_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: EnshroudIndicator"]
  pub unsafe fn set_enshroud_indicator(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENSHROUD_INDICATOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: EnshroudTimerDisplay"]
  pub const ENSHROUD_TIMER_DISPLAY_OFFSET: usize = 208;
  #[doc = "source-name: EnshroudTimerDisplay"]
  pub unsafe fn enshroud_timer_display(&self) -> *mut crate::native::component::gui::AtkComponentTextNineGrid {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENSHROUD_TIMER_DISPLAY_OFFSET).cast())
  }
  #[doc = "source-name: EnshroudTimerDisplay"]
  pub unsafe fn set_enshroud_timer_display(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentTextNineGrid
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENSHROUD_TIMER_DISPLAY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: _shroudStacks"]
  pub const _SHROUD_STACKS_OFFSET: usize = 44;
  #[doc = "source-name: _shroudStacks"]
  pub unsafe fn _shroud_stacks(
    &self
  ) -> [crate::native::client::ui::addon_job_hud_rrp1_members::death_gauge_simple_members::ShroudStackSimple; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SHROUD_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: _shroudStacks"]
  pub unsafe fn set__shroud_stacks(
    &mut self,
    value: [crate::native::client::ui::addon_job_hud_rrp1_members::death_gauge_simple_members::ShroudStackSimple; 5]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SHROUD_STACKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeathGaugeSimple {
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub const BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET: usize = 8;
  #[doc = "source-name: AddonJobHudGauge.JobHud"]
  pub unsafe fn base_addon_job_hud_gauge_job_hud_ptr(&self) -> *const *mut crate::native::client::ui::AddonJobHud {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_JOB_HUD_GAUGE_JOB_HUD_OFFSET)
      .cast()
  }
}
