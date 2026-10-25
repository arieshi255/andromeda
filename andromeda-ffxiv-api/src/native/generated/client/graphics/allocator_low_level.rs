// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AllocatorLowLevel {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevel {
  #[doc = "source-name: IAllocator"]
  pub const I_ALLOCATOR_OFFSET: usize = 0;
  #[doc = "source-name: IAllocator"]
  pub unsafe fn i_allocator(&self) -> crate::native::client::graphics::IAllocator {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_ALLOCATOR_OFFSET).cast())
  }
  #[doc = "source-name: IAllocator"]
  pub unsafe fn set_i_allocator(&mut self, value: crate::native::client::graphics::IAllocator) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::I_ALLOCATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevel {
  #[doc = "source-name: MemorySpace"]
  pub const MEMORY_SPACE_OFFSET: usize = 8;
  #[doc = "source-name: MemorySpace"]
  pub unsafe fn memory_space(&self) -> *mut crate::native::client::system::memory::IMemorySpace {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMORY_SPACE_OFFSET).cast())
  }
  #[doc = "source-name: MemorySpace"]
  pub unsafe fn set_memory_space(&mut self, value: *mut crate::native::client::system::memory::IMemorySpace) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MEMORY_SPACE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevel {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 16;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevel {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorLowLevel {
  #[doc = "source-name: IAllocator.VirtualTable"]
  pub const BASE_I_ALLOCATOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IAllocator.VirtualTable"]
  pub unsafe fn base_i_allocator_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_ALLOCATOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
