// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ComparedItemData {
  pub __storage: [u8; 5712]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: LoadState"]
  pub const LOAD_STATE_OFFSET: usize = 5700;
  #[doc = "source-name: LoadState"]
  pub unsafe fn load_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOAD_STATE_OFFSET).cast())
  }
  #[doc = "source-name: LoadState"]
  pub unsafe fn set_load_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOAD_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: ParentAddonId"]
  pub const PARENT_ADDON_ID_OFFSET: usize = 5704;
  #[doc = "source-name: ParentAddonId"]
  pub unsafe fn parent_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ParentAddonId"]
  pub unsafe fn set_parent_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARENT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: ShowAlternateQuality"]
  pub const SHOW_ALTERNATE_QUALITY_OFFSET: usize = 5708;
  #[doc = "source-name: ShowAlternateQuality"]
  pub unsafe fn show_alternate_quality(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_ALTERNATE_QUALITY_OFFSET).cast())
  }
  #[doc = "source-name: ShowAlternateQuality"]
  pub unsafe fn set_show_alternate_quality(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_ALTERNATE_QUALITY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: UpdateState"]
  pub const UPDATE_STATE_OFFSET: usize = 5696;
  #[doc = "source-name: UpdateState"]
  pub unsafe fn update_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: UpdateState"]
  pub unsafe fn set_update_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: _itemData"]
  pub const _ITEM_DATA_OFFSET: usize = 320;
  #[doc = "source-name: _itemData"]
  pub unsafe fn _item_data(&self) -> [crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ComparedInventoryItemData; 4]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _itemData"]
  pub unsafe fn set__item_data(
    &mut self,
    value: [crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ComparedInventoryItemData;
      4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ComparedItemData {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(
    &self
  ) -> [crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ComparedInventoryItem; 4]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_item_comp_members::compared_item_data_members::ComparedInventoryItem;
      4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
