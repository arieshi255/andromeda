// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RowWrapper {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapper {
  #[doc = "source-name: IExcelRowWrapper"]
  pub const I_EXCEL_ROW_WRAPPER_OFFSET: usize = 0;
  #[doc = "source-name: IExcelRowWrapper"]
  pub unsafe fn i_excel_row_wrapper(&self) -> crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_EXCEL_ROW_WRAPPER_OFFSET).cast())
  }
  #[doc = "source-name: IExcelRowWrapper"]
  pub unsafe fn set_i_excel_row_wrapper(&mut self, value: crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_EXCEL_ROW_WRAPPER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapper {
  #[doc = "source-name: RefCount"]
  pub const REF_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: RefCount"]
  pub unsafe fn ref_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REF_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RefCount"]
  pub unsafe fn set_ref_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REF_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapper {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::row_wrapper_members::RowWrapperVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapper {
  #[doc = "source-name: IExcelRowWrapper.Row"]
  pub const BASE_I_EXCEL_ROW_WRAPPER_ROW_OFFSET: usize = 8;
  #[doc = "source-name: IExcelRowWrapper.Row"]
  pub unsafe fn base_i_excel_row_wrapper_row_ptr(&self) -> *const *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_ROW_WRAPPER_ROW_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RowWrapper {
  #[doc = "source-name: IExcelRowWrapper.VirtualTable"]
  pub const BASE_I_EXCEL_ROW_WRAPPER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IExcelRowWrapper.VirtualTable"]
  pub unsafe fn base_i_excel_row_wrapper_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::excel::i_excel_row_wrapper_members::IExcelRowWrapperVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_ROW_WRAPPER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RowWrapperList {
    #[doc = "source-name: LinkedList"]
    pub linked_list: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist,
    #[doc = "source-name: RowDescriptor"]
    pub row_descriptor: crate::native::component::excel::ExcelRowDescriptor,
    #[doc = "source-name: RowWrapper"]
    pub row_wrapper: crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapper,
}
