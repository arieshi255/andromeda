// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemCatalogContextEvent {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemCatalogContextEvent {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemCatalogContextEvent {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemCatalogContextEvent {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
