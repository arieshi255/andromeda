// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentSubmersibleExploration {
  pub __storage: [u8; 136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface"]
  pub const AGENT_EXPLORATION_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationInterface"]
  pub unsafe fn agent_exploration_interface(&self) -> crate::native::client::ui::agent::AgentExplorationInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AGENT_EXPLORATION_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AgentExplorationInterface"]
  pub unsafe fn set_agent_exploration_interface(
    &mut self,
    value: crate::native::client::ui::agent::AgentExplorationInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_EXPLORATION_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: CeruleumTanks"]
  pub const CERULEUM_TANKS_OFFSET: usize = 96;
  #[doc = "source-name: CeruleumTanks"]
  pub unsafe fn ceruleum_tanks(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CERULEUM_TANKS_OFFSET).cast())
  }
  #[doc = "source-name: CeruleumTanks"]
  pub unsafe fn set_ceruleum_tanks(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CERULEUM_TANKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: CeruleumTanksInInventory"]
  pub const CERULEUM_TANKS_IN_INVENTORY_OFFSET: usize = 104;
  #[doc = "source-name: CeruleumTanksInInventory"]
  pub unsafe fn ceruleum_tanks_in_inventory(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CERULEUM_TANKS_IN_INVENTORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CeruleumTanksInInventory"]
  pub unsafe fn set_ceruleum_tanks_in_inventory(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CERULEUM_TANKS_IN_INVENTORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: Exp"]
  pub const EXP_OFFSET: usize = 100;
  #[doc = "source-name: Exp"]
  pub unsafe fn exp(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_OFFSET).cast())
  }
  #[doc = "source-name: Exp"]
  pub unsafe fn set_exp(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: MapId"]
  pub const MAP_ID_OFFSET: usize = 132;
  #[doc = "source-name: MapId"]
  pub unsafe fn map_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapId"]
  pub unsafe fn set_map_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: MapImageId"]
  pub const MAP_IMAGE_ID_OFFSET: usize = 128;
  #[doc = "source-name: MapImageId"]
  pub unsafe fn map_image_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_IMAGE_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapImageId"]
  pub unsafe fn set_map_image_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_IMAGE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: SelectedPointsCount"]
  pub const SELECTED_POINTS_COUNT_OFFSET: usize = 85;
  #[doc = "source-name: SelectedPointsCount"]
  pub unsafe fn selected_points_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_POINTS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPointsCount"]
  pub unsafe fn set_selected_points_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_POINTS_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: StartingPointId"]
  pub const STARTING_POINT_ID_OFFSET: usize = 120;
  #[doc = "source-name: StartingPointId"]
  pub unsafe fn starting_point_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STARTING_POINT_ID_OFFSET).cast())
  }
  #[doc = "source-name: StartingPointId"]
  pub unsafe fn set_starting_point_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STARTING_POINT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_submersible_exploration_members::AgentSubmersibleExplorationVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_submersible_exploration_members::AgentSubmersibleExplorationVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: VoyageDistance"]
  pub const VOYAGE_DISTANCE_OFFSET: usize = 92;
  #[doc = "source-name: VoyageDistance"]
  pub unsafe fn voyage_distance(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VOYAGE_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: VoyageDistance"]
  pub unsafe fn set_voyage_distance(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VOYAGE_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: VoyageDistanceMax"]
  pub const VOYAGE_DISTANCE_MAX_OFFSET: usize = 108;
  #[doc = "source-name: VoyageDistanceMax"]
  pub unsafe fn voyage_distance_max(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VOYAGE_DISTANCE_MAX_OFFSET).cast())
  }
  #[doc = "source-name: VoyageDistanceMax"]
  pub unsafe fn set_voyage_distance_max(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VOYAGE_DISTANCE_MAX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: _selectedPoints"]
  pub const _SELECTED_POINTS_OFFSET: usize = 80;
  #[doc = "source-name: _selectedPoints"]
  pub unsafe fn _selected_points(&self) -> [u8; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTED_POINTS_OFFSET).cast())
  }
  #[doc = "source-name: _selectedPoints"]
  pub unsafe fn set__selected_points(&mut self, value: [u8; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELECTED_POINTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface.AddonId"]
  pub const BASE_AGENT_EXPLORATION_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentExplorationInterface.AddonId"]
  pub unsafe fn base_agent_exploration_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface.AgentInterface"]
  pub const BASE_AGENT_EXPLORATION_INTERFACE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationInterface.AgentInterface"]
  pub unsafe fn base_agent_exploration_interface_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_INTERFACE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface.OpenerEventInterface"]
  pub const BASE_AGENT_EXPLORATION_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentExplorationInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_exploration_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface.UIModuleInterface"]
  pub const BASE_AGENT_EXPLORATION_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentExplorationInterface.UIModuleInterface"]
  pub unsafe fn base_agent_exploration_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExploration {
  #[doc = "source-name: AgentExplorationInterface.VirtualTable"]
  pub const BASE_AGENT_EXPLORATION_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationInterface.VirtualTable"]  pub unsafe fn base_agent_exploration_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_exploration_interface_members::AgentExplorationInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
