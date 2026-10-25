// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExcelSheetNameVar {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheetNameVar {
  #[doc = "source-name: SheetNameHash"]
  pub const SHEET_NAME_HASH_OFFSET: usize = 8;
  #[doc = "source-name: SheetNameHash"]
  pub unsafe fn sheet_name_hash(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_NAME_HASH_OFFSET).cast())
  }
  #[doc = "source-name: SheetNameHash"]
  pub unsafe fn set_sheet_name_hash(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEET_NAME_HASH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheetNameVar {
  #[doc = "source-name: SheetNamePtr"]
  pub const SHEET_NAME_PTR_OFFSET: usize = 0;
  #[doc = "source-name: SheetNamePtr"]
  pub unsafe fn sheet_name_ptr(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_NAME_PTR_OFFSET).cast())
  }
  #[doc = "source-name: SheetNamePtr"]
  pub unsafe fn set_sheet_name_ptr(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEET_NAME_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheetNameVar {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 10;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelSheetNameVar {
  #[doc = "source-name: _sheetName"]
  pub const _SHEET_NAME_OFFSET: usize = 0;
  #[doc = "source-name: _sheetName"]
  pub unsafe fn _sheet_name(&self) -> [u8; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SHEET_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _sheetName"]
  pub unsafe fn set__sheet_name(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SHEET_NAME_OFFSET).cast(), value);
  }
}
