// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RingBufferExcelPageRowResolver {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: First"]
  pub const FIRST_OFFSET: usize = 16;
  #[doc = "source-name: First"]
  pub unsafe fn first(&self) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRST_OFFSET).cast())
  }
  #[doc = "source-name: First"]
  pub unsafe fn set_first(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FIRST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: IExcelPageRowResolver"]
  pub const I_EXCEL_PAGE_ROW_RESOLVER_OFFSET: usize = 0;
  #[doc = "source-name: IExcelPageRowResolver"]
  pub unsafe fn i_excel_page_row_resolver(&self) -> crate::native::component::excel::IExcelPageRowResolver {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::I_EXCEL_PAGE_ROW_RESOLVER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IExcelPageRowResolver"]
  pub unsafe fn set_i_excel_page_row_resolver(
    &mut self,
    value: crate::native::component::excel::IExcelPageRowResolver
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::I_EXCEL_PAGE_ROW_RESOLVER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: Last"]
  pub const LAST_OFFSET: usize = 40;
  #[doc = "source-name: Last"]
  pub unsafe fn last(&self) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_OFFSET).cast())
  }
  #[doc = "source-name: Last"]
  pub unsafe fn set_last(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: RowsAllocated"]
  pub const ROWS_ALLOCATED_OFFSET: usize = 64;
  #[doc = "source-name: RowsAllocated"]
  pub unsafe fn rows_allocated(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROWS_ALLOCATED_OFFSET).cast())
  }
  #[doc = "source-name: RowsAllocated"]
  pub unsafe fn set_rows_allocated(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROWS_ALLOCATED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: RowsCapacity"]
  pub const ROWS_CAPACITY_OFFSET: usize = 72;
  #[doc = "source-name: RowsCapacity"]
  pub unsafe fn rows_capacity(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROWS_CAPACITY_OFFSET).cast())
  }
  #[doc = "source-name: RowsCapacity"]
  pub unsafe fn set_rows_capacity(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROWS_CAPACITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RingBufferExcelPageRowResolverVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RingBufferExcelPageRowResolver {
  #[doc = "source-name: IExcelPageRowResolver.VirtualTable"]
  pub const BASE_I_EXCEL_PAGE_ROW_RESOLVER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IExcelPageRowResolver.VirtualTable"]
  pub unsafe fn base_i_excel_page_row_resolver_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::excel::i_excel_page_row_resolver_members::IExcelPageRowResolverVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_PAGE_ROW_RESOLVER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
