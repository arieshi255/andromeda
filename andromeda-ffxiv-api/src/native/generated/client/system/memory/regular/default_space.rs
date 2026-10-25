// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DefaultSpace {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: IMemorySpace"]
  pub const I_MEMORY_SPACE_OFFSET: usize = 0;
  #[doc = "source-name: IMemorySpace"]
  pub unsafe fn i_memory_space(&self) -> crate::native::client::system::memory::IMemorySpace {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MEMORY_SPACE_OFFSET).cast())
  }
  #[doc = "source-name: IMemorySpace"]
  pub unsafe fn set_i_memory_space(&mut self, value: crate::native::client::system::memory::IMemorySpace) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_MEMORY_SPACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: MemoryModule"]
  pub const MEMORY_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: MemoryModule"]
  pub unsafe fn memory_module(&self) -> crate::native::client::system::memory::IMemoryModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMORY_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: MemoryModule"]
  pub unsafe fn set_memory_module(&mut self, value: crate::native::client::system::memory::IMemoryModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MEMORY_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: MinAlignment"]
  pub const MIN_ALIGNMENT_OFFSET: usize = 16;
  #[doc = "source-name: MinAlignment"]
  pub unsafe fn min_alignment(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_ALIGNMENT_OFFSET).cast())
  }
  #[doc = "source-name: MinAlignment"]
  pub unsafe fn set_min_alignment(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MIN_ALIGNMENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: Unk20"]
  pub const UNK20_OFFSET: usize = 32;
  #[doc = "source-name: Unk20"]
  pub unsafe fn unk20(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK20_OFFSET).cast())
  }
  #[doc = "source-name: Unk20"]
  pub unsafe fn set_unk20(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: Unk21"]
  pub const UNK21_OFFSET: usize = 33;
  #[doc = "source-name: Unk21"]
  pub unsafe fn unk21(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK21_OFFSET).cast())
  }
  #[doc = "source-name: Unk21"]
  pub unsafe fn set_unk21(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK21_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::memory::regular::default_space_members::DefaultSpaceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultSpace {
  #[doc = "source-name: IMemorySpace.VirtualTable"]
  pub const BASE_I_MEMORY_SPACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IMemorySpace.VirtualTable"]
  pub unsafe fn base_i_memory_space_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::memory::i_memory_space_members::IMemorySpaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MEMORY_SPACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
