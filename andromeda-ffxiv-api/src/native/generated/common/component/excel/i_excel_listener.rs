// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IExcelListener {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: AllocatorInterface"]
  pub const ALLOCATOR_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AllocatorInterface"]
  pub unsafe fn allocator_interface(&self) -> crate::native::common::component::environment::AllocatorInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALLOCATOR_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AllocatorInterface"]
  pub unsafe fn set_allocator_interface(
    &mut self,
    value: crate::native::common::component::environment::AllocatorInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ALLOCATOR_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: DebugInterface"]
  pub const DEBUG_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: DebugInterface"]
  pub unsafe fn debug_interface(&self) -> crate::native::common::component::environment::DebugInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEBUG_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: DebugInterface"]
  pub unsafe fn set_debug_interface(&mut self, value: crate::native::common::component::environment::DebugInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEBUG_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: ResourceInterface"]
  pub const RESOURCE_INTERFACE_OFFSET: usize = 8;
  #[doc = "source-name: ResourceInterface"]
  pub unsafe fn resource_interface(&self) -> crate::native::common::component::environment::ResourceInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceInterface"]
  pub unsafe fn set_resource_interface(
    &mut self,
    value: crate::native::common::component::environment::ResourceInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::common::component::excel::i_excel_listener_members::IExcelListenerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::common::component::excel::i_excel_listener_members::IExcelListenerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: AllocatorInterface.VirtualTable"]
  pub const BASE_ALLOCATOR_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AllocatorInterface.VirtualTable"]  pub unsafe fn base_allocator_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::component::environment::allocator_interface_members::AllocatorInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ALLOCATOR_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: ResourceInterface.VirtualTable"]
  pub const BASE_RESOURCE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: ResourceInterface.VirtualTable"]  pub unsafe fn base_resource_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::component::environment::resource_interface_members::ResourceInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IExcelListener {
  #[doc = "source-name: DebugInterface.VirtualTable"]
  pub const BASE_DEBUG_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 16;
  #[doc = "source-name: DebugInterface.VirtualTable"]
  pub unsafe fn base_debug_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::environment::debug_interface_members::DebugInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEBUG_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
