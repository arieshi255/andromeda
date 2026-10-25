// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentData {
  pub __storage: [u8; 6464]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: ConfirmationAddonId"]
  pub const CONFIRMATION_ADDON_ID_OFFSET: usize = 28;
  #[doc = "source-name: ConfirmationAddonId"]
  pub unsafe fn confirmation_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRMATION_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmationAddonId"]
  pub unsafe fn set_confirmation_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIRMATION_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: ContextMenuItemIndex"]
  pub const CONTEXT_MENU_ITEM_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ContextMenuItemIndex"]
  pub unsafe fn context_menu_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuItemIndex"]
  pub unsafe fn set_context_menu_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_ITEM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: CrystallizeAddonId"]
  pub const CRYSTALLIZE_ADDON_ID_OFFSET: usize = 12;
  #[doc = "source-name: CrystallizeAddonId"]
  pub unsafe fn crystallize_addon_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRYSTALLIZE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CrystallizeAddonId"]
  pub unsafe fn set_crystallize_addon_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRYSTALLIZE_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: EnableSorting"]
  pub const ENABLE_SORTING_OFFSET: usize = 44;
  #[doc = "source-name: EnableSorting"]
  pub unsafe fn enable_sorting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_SORTING_OFFSET).cast())
  }
  #[doc = "source-name: EnableSorting"]
  pub unsafe fn set_enable_sorting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_SORTING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: EnableStoring"]
  pub const ENABLE_STORING_OFFSET: usize = 44;
  #[doc = "source-name: EnableStoring"]
  pub unsafe fn enable_storing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_STORING_OFFSET).cast())
  }
  #[doc = "source-name: EnableStoring"]
  pub unsafe fn set_enable_storing(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_STORING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: GlamourPrismCount"]
  pub const GLAMOUR_PRISM_COUNT_OFFSET: usize = 36;
  #[doc = "source-name: GlamourPrismCount"]
  pub unsafe fn glamour_prism_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOUR_PRISM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: GlamourPrismCount"]
  pub unsafe fn set_glamour_prism_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOUR_PRISM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: HandInItemCount"]
  pub const HAND_IN_ITEM_COUNT_OFFSET: usize = 1032;
  #[doc = "source-name: HandInItemCount"]
  pub unsafe fn hand_in_item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAND_IN_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: HandInItemCount"]
  pub unsafe fn set_hand_in_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAND_IN_ITEM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: HandInItemName"]
  pub const HAND_IN_ITEM_NAME_OFFSET: usize = 6360;
  #[doc = "source-name: HandInItemName"]
  pub unsafe fn hand_in_item_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAND_IN_ITEM_NAME_OFFSET).cast())
  }
  #[doc = "source-name: HandInItemName"]
  pub unsafe fn set_hand_in_item_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAND_IN_ITEM_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: HandInItemValidCount"]
  pub const HAND_IN_ITEM_VALID_COUNT_OFFSET: usize = 1036;
  #[doc = "source-name: HandInItemValidCount"]
  pub unsafe fn hand_in_item_valid_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAND_IN_ITEM_VALID_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HandInItemValidCount"]
  pub unsafe fn set_hand_in_item_valid_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAND_IN_ITEM_VALID_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: ItemSetCount"]
  pub const ITEM_SET_COUNT_OFFSET: usize = 56;
  #[doc = "source-name: ItemSetCount"]
  pub unsafe fn item_set_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_SET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemSetCount"]
  pub unsafe fn set_item_set_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_SET_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: NumItemsInSet"]
  pub const NUM_ITEMS_IN_SET_OFFSET: usize = 704;
  #[doc = "source-name: NumItemsInSet"]
  pub unsafe fn num_items_in_set(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_ITEMS_IN_SET_OFFSET).cast())
  }
  #[doc = "source-name: NumItemsInSet"]
  pub unsafe fn set_num_items_in_set(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_ITEMS_IN_SET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: PrismBoxAddonId"]
  pub const PRISM_BOX_ADDON_ID_OFFSET: usize = 14;
  #[doc = "source-name: PrismBoxAddonId"]
  pub unsafe fn prism_box_addon_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRISM_BOX_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: PrismBoxAddonId"]
  pub unsafe fn set_prism_box_addon_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PRISM_BOX_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: PrismBoxIndex"]
  pub const PRISM_BOX_INDEX_OFFSET: usize = 40;
  #[doc = "source-name: PrismBoxIndex"]
  pub unsafe fn prism_box_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRISM_BOX_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PrismBoxIndex"]
  pub unsafe fn set_prism_box_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PRISM_BOX_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SelectedSetIndex"]
  pub const SELECTED_SET_INDEX_OFFSET: usize = 20;
  #[doc = "source-name: SelectedSetIndex"]
  pub unsafe fn selected_set_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_SET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedSetIndex"]
  pub unsafe fn set_selected_set_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_SET_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SourceContainer"]
  pub const SOURCE_CONTAINER_OFFSET: usize = 4;
  #[doc = "source-name: SourceContainer"]
  pub unsafe fn source_container(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOURCE_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: SourceContainer"]
  pub unsafe fn set_source_container(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOURCE_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SourceItemId"]
  pub const SOURCE_ITEM_ID_OFFSET: usize = 0;
  #[doc = "source-name: SourceItemId"]
  pub unsafe fn source_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOURCE_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: SourceItemId"]
  pub unsafe fn set_source_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOURCE_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: SourceSlot"]
  pub const SOURCE_SLOT_OFFSET: usize = 8;
  #[doc = "source-name: SourceSlot"]
  pub unsafe fn source_slot(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOURCE_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: SourceSlot"]
  pub unsafe fn set_source_slot(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOURCE_SLOT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 16;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::ui::agent::SetConvertAddonState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::ui::agent::SetConvertAddonState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: StoreInExistingOutfit"]
  pub const STORE_IN_EXISTING_OUTFIT_OFFSET: usize = 45;
  #[doc = "source-name: StoreInExistingOutfit"]
  pub unsafe fn store_in_existing_outfit(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::STORE_IN_EXISTING_OUTFIT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: StoreInExistingOutfit"]
  pub unsafe fn set_store_in_existing_outfit(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STORE_IN_EXISTING_OUTFIT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _handIns"]
  pub const _HAND_INS_OFFSET: usize = 1040;
  #[doc = "source-name: _handIns"]
  pub unsafe fn _hand_ins(&self) -> [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::HandInItem; 190]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HAND_INS_OFFSET).cast())
  }
  #[doc = "source-name: _handIns"]
  pub unsafe fn set__hand_ins(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::HandInItem;
      190]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HAND_INS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _itemSets"]
  pub const _ITEM_SETS_OFFSET: usize = 64;
  #[doc = "source-name: _itemSets"]
  pub unsafe fn _item_sets(
    &self
  ) -> [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSet; 5]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_SETS_OFFSET).cast())
  }
  #[doc = "source-name: _itemSets"]
  pub unsafe fn set__item_sets(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSet;
      5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_SETS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentData {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 708;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSetItem; 9]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSetItem;
      9]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
