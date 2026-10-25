// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InstanceContentExcelWrapper {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: ContentFinderConditionInterface"]
  pub const CONTENT_FINDER_CONDITION_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContentFinderConditionInterface"]
  pub unsafe fn content_finder_condition_interface(
    &self
  ) -> crate::native::client::game::ui::ContentFinderConditionInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentFinderConditionInterface"]
  pub unsafe fn set_content_finder_condition_interface(
    &mut self,
    value: crate::native::client::game::ui::ContentFinderConditionInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: InstanceContentId"]
  pub const INSTANCE_CONTENT_ID_OFFSET: usize = 16;
  #[doc = "source-name: InstanceContentId"]
  pub unsafe fn instance_content_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: InstanceContentId"]
  pub unsafe fn set_instance_content_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INSTANCE_CONTENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::ui::instance_content_excel_wrapper_members::InstanceContentExcelWrapperVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::instance_content_excel_wrapper_members::InstanceContentExcelWrapperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: ContentFinderConditionInterface.ContentFinderConditionRowId"]
  pub const BASE_CONTENT_FINDER_CONDITION_INTERFACE_CONTENT_FINDER_CONDITION_ROW_ID_OFFSET: usize = 8;
  #[doc = "source-name: ContentFinderConditionInterface.ContentFinderConditionRowId"]
  pub unsafe fn base_content_finder_condition_interface_content_finder_condition_row_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_FINDER_CONDITION_INTERFACE_CONTENT_FINDER_CONDITION_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: ContentFinderConditionInterface.ContentInterface"]
  pub const BASE_CONTENT_FINDER_CONDITION_INTERFACE_CONTENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ContentFinderConditionInterface.ContentInterface"]
  pub unsafe fn base_content_finder_condition_interface_content_interface_ptr(
    &self
  ) -> *const crate::native::client::game::ui::ContentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_FINDER_CONDITION_INTERFACE_CONTENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InstanceContentExcelWrapper {
  #[doc = "source-name: ContentFinderConditionInterface.VirtualTable"]
  pub const BASE_CONTENT_FINDER_CONDITION_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentFinderConditionInterface.VirtualTable"]  pub unsafe fn base_content_finder_condition_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_FINDER_CONDITION_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
