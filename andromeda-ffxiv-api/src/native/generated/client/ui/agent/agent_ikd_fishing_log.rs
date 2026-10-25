// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentIKDFishingLog {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: DisplayOnlyCaught"]
  pub const DISPLAY_ONLY_CAUGHT_OFFSET: usize = 1116;
  #[doc = "source-name: DisplayOnlyCaught"]
  pub unsafe fn display_only_caught(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_ONLY_CAUGHT_OFFSET).cast())
  }
  #[doc = "source-name: DisplayOnlyCaught"]
  pub unsafe fn set_display_only_caught(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISPLAY_ONLY_CAUGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: Points"]
  pub const POINTS_OFFSET: usize = 64;
  #[doc = "source-name: Points"]
  pub unsafe fn points(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POINTS_OFFSET).cast())
  }
  #[doc = "source-name: Points"]
  pub unsafe fn set_points(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POINTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: RouteId"]
  pub const ROUTE_ID_OFFSET: usize = 40;
  #[doc = "source-name: RouteId"]
  pub unsafe fn route_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROUTE_ID_OFFSET).cast())
  }
  #[doc = "source-name: RouteId"]
  pub unsafe fn set_route_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROUTE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: SelectedSpotIndex"]
  pub const SELECTED_SPOT_INDEX_OFFSET: usize = 60;
  #[doc = "source-name: SelectedSpotIndex"]
  pub unsafe fn selected_spot_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_SPOT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedSpotIndex"]
  pub unsafe fn set_selected_spot_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_SPOT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: SpecialCurrent"]
  pub const SPECIAL_CURRENT_OFFSET: usize = 68;
  #[doc = "source-name: SpecialCurrent"]
  pub unsafe fn special_current(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPECIAL_CURRENT_OFFSET).cast())
  }
  #[doc = "source-name: SpecialCurrent"]
  pub unsafe fn set_special_current(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SPECIAL_CURRENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: SpotIndex"]
  pub const SPOT_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: SpotIndex"]
  pub unsafe fn spot_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPOT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SpotIndex"]
  pub unsafe fn set_spot_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPOT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_ikd_fishing_log_members::AgentIKDFishingLogVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_ikd_fishing_log_members::AgentIKDFishingLogVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: _logs"]
  pub const _LOGS_OFFSET: usize = 72;
  #[doc = "source-name: _logs"]
  pub unsafe fn _logs(&self) -> [crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LOGS_OFFSET).cast())
  }
  #[doc = "source-name: _logs"]
  pub unsafe fn set__logs(
    &mut self,
    value: [crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LOGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: _potentialCatchSpots"]
  pub const _POTENTIAL_CATCH_SPOTS_OFFSET: usize = 132;
  #[doc = "source-name: _potentialCatchSpots"]
  pub unsafe fn _potential_catch_spots(
    &self
  ) -> [crate::native::client::ui::agent::agent_ikd_fishing_log_members::PotentialCatchSpot; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_POTENTIAL_CATCH_SPOTS_OFFSET).cast())
  }
  #[doc = "source-name: _potentialCatchSpots"]
  pub unsafe fn set__potential_catch_spots(
    &mut self,
    value: [crate::native::client::ui::agent::agent_ikd_fishing_log_members::PotentialCatchSpot; 3]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_POTENTIAL_CATCH_SPOTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: _spotIds"]
  pub const _SPOT_IDS_OFFSET: usize = 44;
  #[doc = "source-name: _spotIds"]
  pub unsafe fn _spot_ids(&self) -> [u32; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SPOT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _spotIds"]
  pub unsafe fn set__spot_ids(&mut self, value: [u32; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SPOT_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentIKDFishingLog {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
