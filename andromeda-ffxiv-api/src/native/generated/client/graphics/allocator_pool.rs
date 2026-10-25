// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AllocatorPool {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: Backing"]
  pub const BACKING_OFFSET: usize = 264;
  #[doc = "source-name: Backing"]
  pub unsafe fn backing(&self) -> *mut crate::native::client::graphics::IAllocator {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACKING_OFFSET).cast())
  }
  #[doc = "source-name: Backing"]
  pub unsafe fn set_backing(&mut self, value: *mut crate::native::client::graphics::IAllocator) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BACKING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: ChunkCount"]
  pub const CHUNK_COUNT_OFFSET: usize = 304;
  #[doc = "source-name: ChunkCount"]
  pub unsafe fn chunk_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHUNK_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ChunkCount"]
  pub unsafe fn set_chunk_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHUNK_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: Chunks"]
  pub const CHUNKS_OFFSET: usize = 272;
  #[doc = "source-name: Chunks"]
  pub unsafe fn chunks(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHUNKS_OFFSET).cast())
  }
  #[doc = "source-name: Chunks"]
  pub unsafe fn set_chunks(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHUNKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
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
impl AllocatorPool {
  #[doc = "source-name: Lock"]
  pub const LOCK_OFFSET: usize = 344;
  #[doc = "source-name: Lock"]
  pub unsafe fn lock(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCK_OFFSET).cast())
  }
  #[doc = "source-name: Lock"]
  pub unsafe fn set_lock(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: ReservedBytes"]
  pub const RESERVED_BYTES_OFFSET: usize = 312;
  #[doc = "source-name: ReservedBytes"]
  pub unsafe fn reserved_bytes(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESERVED_BYTES_OFFSET).cast())
  }
  #[doc = "source-name: ReservedBytes"]
  pub unsafe fn set_reserved_bytes(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESERVED_BYTES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: UsedBytes"]
  pub const USED_BYTES_OFFSET: usize = 320;
  #[doc = "source-name: UsedBytes"]
  pub unsafe fn used_bytes(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USED_BYTES_OFFSET).cast())
  }
  #[doc = "source-name: UsedBytes"]
  pub unsafe fn set_used_bytes(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::USED_BYTES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllocatorPool {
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
