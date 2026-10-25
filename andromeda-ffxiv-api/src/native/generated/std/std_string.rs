// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StdString {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StdString {
  #[doc = "source-name: BasicString"]
  pub const BASIC_STRING_OFFSET: usize = 0;
  #[doc = "source-name: BasicString"]
  pub unsafe fn basic_string(&self) -> crate::native::std::StdBasicString__byte__ffxivclientstructs_std_helper_istaticencoding_system__ffxivclientstructs_std_helper_istaticmemoryspace_default{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASIC_STRING_OFFSET).cast())
  }
  #[doc = "source-name: BasicString"]
  pub unsafe fn set_basic_string(
    &mut self,
    value: crate::native::std::StdBasicString__byte__ffxivclientstructs_std_helper_istaticencoding_system__ffxivclientstructs_std_helper_istaticmemoryspace_default
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASIC_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StdString {
  #[doc = "source-name: Buffer"]
  pub const BUFFER_OFFSET: usize = 0;
  #[doc = "source-name: Buffer"]
  pub unsafe fn buffer(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: Buffer"]
  pub unsafe fn set_buffer(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUFFER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StdString {
  #[doc = "source-name: BufferPtr"]
  pub const BUFFER_PTR_OFFSET: usize = 0;
  #[doc = "source-name: BufferPtr"]
  pub unsafe fn buffer_ptr(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUFFER_PTR_OFFSET).cast())
  }
  #[doc = "source-name: BufferPtr"]
  pub unsafe fn set_buffer_ptr(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUFFER_PTR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StdString {
  #[doc = "source-name: Capacity"]
  pub const CAPACITY_OFFSET: usize = 24;
  #[doc = "source-name: Capacity"]
  pub unsafe fn capacity(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAPACITY_OFFSET).cast())
  }
  #[doc = "source-name: Capacity"]
  pub unsafe fn set_capacity(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAPACITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StdString {
  #[doc = "source-name: Length"]
  pub const LENGTH_OFFSET: usize = 16;
  #[doc = "source-name: Length"]
  pub unsafe fn length(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: Length"]
  pub unsafe fn set_length(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LENGTH_OFFSET).cast(), value);
  }
}
