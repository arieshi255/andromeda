// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentInventoryContainer {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer"]
  pub const INVENTORY_CONTAINER_OFFSET: usize = 0;
  #[doc = "source-name: InventoryContainer"]
  pub unsafe fn inventory_container(&self) -> crate::native::client::game::InventoryContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: InventoryContainer"]
  pub unsafe fn set_inventory_container(&mut self, value: crate::native::client::game::InventoryContainer) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryType"]
  pub const INVENTORY_TYPE_OFFSET: usize = 32;
  #[doc = "source-name: InventoryType"]
  pub unsafe fn inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: InventoryType"]
  pub unsafe fn set_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::content_inventory_container_members::ContentInventoryContainerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::content_inventory_container_members::ContentInventoryContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer.IsLoaded"]
  pub const BASE_INVENTORY_CONTAINER_IS_LOADED_OFFSET: usize = 24;
  #[doc = "source-name: InventoryContainer.IsLoaded"]
  pub unsafe fn base_inventory_container_is_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTAINER_IS_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer.Items"]
  pub const BASE_INVENTORY_CONTAINER_ITEMS_OFFSET: usize = 8;
  #[doc = "source-name: InventoryContainer.Items"]
  pub unsafe fn base_inventory_container_items_ptr(&self) -> *const *mut crate::native::client::game::InventoryItem {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTAINER_ITEMS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer.Size"]
  pub const BASE_INVENTORY_CONTAINER_SIZE_OFFSET: usize = 20;
  #[doc = "source-name: InventoryContainer.Size"]
  pub unsafe fn base_inventory_container_size_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTAINER_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer.Type"]
  pub const BASE_INVENTORY_CONTAINER_TYPE__OFFSET: usize = 16;
  #[doc = "source-name: InventoryContainer.Type"]
  pub unsafe fn base_inventory_container_type__ptr(&self) -> *const crate::native::client::game::InventoryType {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTAINER_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentInventoryContainer {
  #[doc = "source-name: InventoryContainer.VirtualTable"]
  pub const BASE_INVENTORY_CONTAINER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InventoryContainer.VirtualTable"]
  pub unsafe fn base_inventory_container_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::inventory_container_members::InventoryContainerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTAINER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
