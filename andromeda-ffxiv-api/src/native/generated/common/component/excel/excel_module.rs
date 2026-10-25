// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExcelModule {
  pub __storage: [u8; 2080]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModule {
  #[doc = "source-name: ExcelResourceListener"]
  pub const EXCEL_RESOURCE_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelResourceListener"]
  pub unsafe fn excel_resource_listener(&self) -> crate::native::common::component::excel::ExcelResourceListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_RESOURCE_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelResourceListener"]
  pub unsafe fn set_excel_resource_listener(
    &mut self,
    value: crate::native::common::component::excel::ExcelResourceListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_RESOURCE_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModule {
  #[doc = "source-name: Language"]
  pub const LANGUAGE_OFFSET: usize = 44;
  #[doc = "source-name: Language"]
  pub unsafe fn language(&self) -> crate::native::common::component::excel::ExcelLanguage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LANGUAGE_OFFSET).cast())
  }
  #[doc = "source-name: Language"]
  pub unsafe fn set_language(&mut self, value: crate::native::common::component::excel::ExcelLanguage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LANGUAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModule {
  #[doc = "source-name: SheetsByIndex"]
  pub const SHEETS_BY_INDEX_OFFSET: usize = 1960;
  #[doc = "source-name: SheetsByIndex"]
  pub unsafe fn sheets_by_index(&self) -> *mut *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEETS_BY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SheetsByIndex"]
  pub unsafe fn set_sheets_by_index(&mut self, value: *mut *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEETS_BY_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::excel::excel_module_members::ExcelModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::excel::excel_module_members::ExcelModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelModule {
  #[doc = "source-name: ExcelResourceListener.VirtualTable"]
  pub const BASE_EXCEL_RESOURCE_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelResourceListener.VirtualTable"]  pub unsafe fn base_excel_resource_listener_virtual_table_ptr(&self) -> *const *mut crate::native::common::component::excel::excel_resource_listener_members::ExcelResourceListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_RESOURCE_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
