// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ColumnInfo {
  pub __storage: [u8; 6]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColumnInfo {
  #[doc = "source-name: ColumnType"]
  pub const COLUMN_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: ColumnType"]
  pub unsafe fn column_type(&self) -> crate::native::common::component::excel::ExcelColumnType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ColumnType"]
  pub unsafe fn set_column_type(&mut self, value: crate::native::common::component::excel::ExcelColumnType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColumnInfo {
  #[doc = "source-name: Index"]
  pub const INDEX_OFFSET: usize = 2;
  #[doc = "source-name: Index"]
  pub unsafe fn index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Index"]
  pub unsafe fn set_index(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColumnInfo {
  #[doc = "source-name: Offset"]
  pub const OFFSET_OFFSET: usize = 4;
  #[doc = "source-name: Offset"]
  pub unsafe fn offset(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: Offset"]
  pub unsafe fn set_offset(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ColumnInfo {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 0;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkedListContainer {
  #[doc = "source-name: List1"]
  pub list1: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_excelpage,
  #[doc = "source-name: List2"]
  pub list2: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_excelpage,
  #[doc = "source-name: NumCreatedExcelPages"]
  pub num_created_excel_pages: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WaiterContainer {
    #[doc = "source-name: Base"]
    pub base: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_common_component_excel_excelsheet_waitercontainer_waiterentry,
    #[doc = "source-name: Count"]
    pub count: i32,
    pub __tail: [u8; 4],
}
