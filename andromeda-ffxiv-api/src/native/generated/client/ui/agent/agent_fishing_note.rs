// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFishingNote {
  pub __storage: [u8; 368]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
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
impl AgentFishingNote {
  #[doc = "source-name: CurrentTerritoryPlaceNameId"]
  pub const CURRENT_TERRITORY_PLACE_NAME_ID_OFFSET: usize = 348;
  #[doc = "source-name: CurrentTerritoryPlaceNameId"]
  pub unsafe fn current_territory_place_name_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_TERRITORY_PLACE_NAME_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentTerritoryPlaceNameId"]
  pub unsafe fn set_current_territory_place_name_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_TERRITORY_PLACE_NAME_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: CurrentTerritoryPlaceNameRegionId"]
  pub const CURRENT_TERRITORY_PLACE_NAME_REGION_ID_OFFSET: usize = 346;
  #[doc = "source-name: CurrentTerritoryPlaceNameRegionId"]
  pub unsafe fn current_territory_place_name_region_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_TERRITORY_PLACE_NAME_REGION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentTerritoryPlaceNameRegionId"]
  pub unsafe fn set_current_territory_place_name_region_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_TERRITORY_PLACE_NAME_REGION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: FishSlotCount"]
  pub const FISH_SLOT_COUNT_OFFSET: usize = 356;
  #[doc = "source-name: FishSlotCount"]
  pub unsafe fn fish_slot_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISH_SLOT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: FishSlotCount"]
  pub unsafe fn set_fish_slot_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FISH_SLOT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: FishSlotsDirty"]
  pub const FISH_SLOTS_DIRTY_OFFSET: usize = 357;
  #[doc = "source-name: FishSlotsDirty"]
  pub unsafe fn fish_slots_dirty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISH_SLOTS_DIRTY_OFFSET).cast())
  }
  #[doc = "source-name: FishSlotsDirty"]
  pub unsafe fn set_fish_slots_dirty(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FISH_SLOTS_DIRTY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: GameEventCallback"]
  pub const GAME_EVENT_CALLBACK_OFFSET: usize = 40;
  #[doc = "source-name: GameEventCallback"]
  pub unsafe fn game_event_callback(&self) -> crate::native::client::game::ui::GameEventCallback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAME_EVENT_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: GameEventCallback"]
  pub unsafe fn set_game_event_callback(&mut self, value: crate::native::client::game::ui::GameEventCallback) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GAME_EVENT_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: HasCurrentTerritoryInfo"]
  pub const HAS_CURRENT_TERRITORY_INFO_OFFSET: usize = 359;
  #[doc = "source-name: HasCurrentTerritoryInfo"]
  pub unsafe fn has_current_territory_info(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_CURRENT_TERRITORY_INFO_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasCurrentTerritoryInfo"]
  pub unsafe fn set_has_current_territory_info(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_CURRENT_TERRITORY_INFO_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: Mode"]
  pub const MODE_OFFSET: usize = 358;
  #[doc = "source-name: Mode"]
  pub unsafe fn mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_OFFSET).cast())
  }
  #[doc = "source-name: Mode"]
  pub unsafe fn set_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: RegionCount"]
  pub const REGION_COUNT_OFFSET: usize = 284;
  #[doc = "source-name: RegionCount"]
  pub unsafe fn region_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REGION_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RegionCount"]
  pub unsafe fn set_region_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REGION_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: SelectedRegionIndex"]
  pub const SELECTED_REGION_INDEX_OFFSET: usize = 352;
  #[doc = "source-name: SelectedRegionIndex"]
  pub unsafe fn selected_region_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_REGION_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedRegionIndex"]
  pub unsafe fn set_selected_region_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_REGION_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: SelectedRegionPlaceNameId"]
  pub const SELECTED_REGION_PLACE_NAME_ID_OFFSET: usize = 350;
  #[doc = "source-name: SelectedRegionPlaceNameId"]
  pub unsafe fn selected_region_place_name_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_REGION_PLACE_NAME_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedRegionPlaceNameId"]
  pub unsafe fn set_selected_region_place_name_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_REGION_PLACE_NAME_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: SelectedSpotIndex"]
  pub const SELECTED_SPOT_INDEX_OFFSET: usize = 354;
  #[doc = "source-name: SelectedSpotIndex"]
  pub unsafe fn selected_spot_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_SPOT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedSpotIndex"]
  pub unsafe fn set_selected_spot_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_SPOT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: UndiscoveredText"]
  pub const UNDISCOVERED_TEXT_OFFSET: usize = 328;
  #[doc = "source-name: UndiscoveredText"]
  pub unsafe fn undiscovered_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNDISCOVERED_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: UndiscoveredText"]
  pub unsafe fn set_undiscovered_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNDISCOVERED_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: Unk150"]
  pub const UNK150_OFFSET: usize = 336;
  #[doc = "source-name: Unk150"]
  pub unsafe fn unk150(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK150_OFFSET).cast())
  }
  #[doc = "source-name: Unk150"]
  pub unsafe fn set_unk150(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK150_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: Unk158"]
  pub const UNK158_OFFSET: usize = 344;
  #[doc = "source-name: Unk158"]
  pub unsafe fn unk158(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK158_OFFSET).cast())
  }
  #[doc = "source-name: Unk158"]
  pub unsafe fn set_unk158(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK158_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: ViewingPlaceNameId"]
  pub const VIEWING_PLACE_NAME_ID_OFFSET: usize = 342;
  #[doc = "source-name: ViewingPlaceNameId"]
  pub unsafe fn viewing_place_name_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEWING_PLACE_NAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: ViewingPlaceNameId"]
  pub unsafe fn set_viewing_place_name_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VIEWING_PLACE_NAME_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: ViewingPlaceNameRegionId"]
  pub const VIEWING_PLACE_NAME_REGION_ID_OFFSET: usize = 340;
  #[doc = "source-name: ViewingPlaceNameRegionId"]
  pub unsafe fn viewing_place_name_region_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::VIEWING_PLACE_NAME_REGION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ViewingPlaceNameRegionId"]
  pub unsafe fn set_viewing_place_name_region_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VIEWING_PLACE_NAME_REGION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_fishing_note_members::AgentFishingNoteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fishing_note_members::AgentFishingNoteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: _fishSlots"]
  pub const _FISH_SLOTS_OFFSET: usize = 48;
  #[doc = "source-name: _fishSlots"]
  pub unsafe fn _fish_slots(&self) -> [crate::native::client::ui::agent::agent_fishing_note_members::FishSlot; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FISH_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _fishSlots"]
  pub unsafe fn set__fish_slots(
    &mut self,
    value: [crate::native::client::ui::agent::agent_fishing_note_members::FishSlot; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FISH_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: _regionPlaceNameIds"]
  pub const _REGION_PLACE_NAME_IDS_OFFSET: usize = 288;
  #[doc = "source-name: _regionPlaceNameIds"]
  pub unsafe fn _region_place_name_ids(&self) -> [u16; 19] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REGION_PLACE_NAME_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _regionPlaceNameIds"]
  pub unsafe fn set__region_place_name_ids(&mut self, value: [u16; 19]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_REGION_PLACE_NAME_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
  #[doc = "source-name: _spots"]
  pub const _SPOTS_OFFSET: usize = 168;
  #[doc = "source-name: _spots"]
  pub unsafe fn _spots(&self) -> [crate::native::client::ui::agent::agent_fishing_note_members::SpotEntry; 19] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SPOTS_OFFSET).cast())
  }
  #[doc = "source-name: _spots"]
  pub unsafe fn set__spots(
    &mut self,
    value: [crate::native::client::ui::agent::agent_fishing_note_members::SpotEntry; 19]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SPOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishingNote {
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
impl AgentFishingNote {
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
impl AgentFishingNote {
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
impl AgentFishingNote {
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
impl AgentFishingNote {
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
