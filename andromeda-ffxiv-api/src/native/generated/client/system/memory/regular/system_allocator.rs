// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SystemAllocator {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemAllocator {
  #[doc = "source-name: IMemoryModule"]
  pub const I_MEMORY_MODULE_OFFSET: usize = 0;
  #[doc = "source-name: IMemoryModule"]
  pub unsafe fn i_memory_module(&self) -> crate::native::client::system::memory::IMemoryModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MEMORY_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: IMemoryModule"]
  pub unsafe fn set_i_memory_module(&mut self, value: crate::native::client::system::memory::IMemoryModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_MEMORY_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemAllocator {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::memory::regular::system_allocator_members::SystemAllocatorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SystemAllocator {
  #[doc = "source-name: IMemoryModule.VirtualTable"]
  pub const BASE_I_MEMORY_MODULE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IMemoryModule.VirtualTable"]
  pub unsafe fn base_i_memory_module_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::memory::i_memory_module_members::IMemoryModuleVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MEMORY_MODULE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
