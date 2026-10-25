// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExdModuleResourceHandle {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: ExcelModule"]
  pub const EXCEL_MODULE_OFFSET: usize = 168;
  #[doc = "source-name: ExcelModule"]
  pub unsafe fn excel_module(&self) -> *mut crate::native::common::component::excel::ExcelModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: ExcelModule"]
  pub unsafe fn set_excel_module(&mut self, value: *mut crate::native::common::component::excel::ExcelModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXCEL_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: LinkedList"]
  pub const LINKED_LIST_OFFSET: usize = 8;
  #[doc = "source-name: LinkedList"]
  pub unsafe fn linked_list(
    &self
  ) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_LIST_OFFSET).cast())
  }
  #[doc = "source-name: LinkedList"]
  pub unsafe fn set_linked_list(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINKED_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: ResourceHandle"]
  pub const RESOURCE_HANDLE_OFFSET: usize = 32;
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: ResourceHandleInterface"]
  pub const RESOURCE_HANDLE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceHandleInterface"]
  pub unsafe fn resource_handle_interface(
    &self
  ) -> crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESOURCE_HANDLE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResourceHandleInterface"]
  pub unsafe fn set_resource_handle_interface(
    &mut self,
    value: crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_HANDLE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: UnkPtr"]
  pub const UNK_PTR_OFFSET: usize = 176;
  #[doc = "source-name: UnkPtr"]
  pub unsafe fn unk_ptr(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_PTR_OFFSET).cast())
  }
  #[doc = "source-name: UnkPtr"]
  pub unsafe fn set_unk_ptr(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_PTR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::exd::exd_module_resource_handle_members::ExdModuleResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: _sheetPath"]
  pub const _SHEET_PATH_OFFSET: usize = 40;
  #[doc = "source-name: _sheetPath"]
  pub unsafe fn _sheet_path(&self) -> [u8; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SHEET_PATH_OFFSET).cast())
  }
  #[doc = "source-name: _sheetPath"]
  pub unsafe fn set__sheet_path(&mut self, value: [u8; 128]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SHEET_PATH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdModuleResourceHandle {
  #[doc = "source-name: ResourceHandleInterface.VirtualTable"]
  pub const BASE_RESOURCE_HANDLE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceHandleInterface.VirtualTable"]  pub unsafe fn base_resource_handle_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::component::environment::resource_interface_members::resource_handle_interface_members::ResourceHandleInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
