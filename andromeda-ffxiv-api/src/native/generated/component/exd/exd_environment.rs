// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExdEnvironment {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: First"]
  pub const FIRST_OFFSET: usize = 304;
  #[doc = "source-name: First"]
  pub unsafe fn first(
    &self
  ) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRST_OFFSET).cast())
  }
  #[doc = "source-name: First"]
  pub unsafe fn set_first(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FIRST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: IExcelListener"]
  pub const I_EXCEL_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: IExcelListener"]
  pub unsafe fn i_excel_listener(&self) -> crate::native::common::component::excel::IExcelListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_EXCEL_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: IExcelListener"]
  pub unsafe fn set_i_excel_listener(&mut self, value: crate::native::common::component::excel::IExcelListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_EXCEL_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: Last"]
  pub const LAST_OFFSET: usize = 328;
  #[doc = "source-name: Last"]
  pub unsafe fn last(
    &self
  ) -> crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_OFFSET).cast())
  }
  #[doc = "source-name: Last"]
  pub unsafe fn set_last(
    &mut self,
    value: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: ResourceEventListener"]
  pub const RESOURCE_EVENT_LISTENER_OFFSET: usize = 24;
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn resource_event_listener(&self) -> crate::native::client::system::resource::ResourceEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: ResourceEventListener"]
  pub unsafe fn set_resource_event_listener(
    &mut self,
    value: crate::native::client::system::resource::ResourceEventListener
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESOURCE_EVENT_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::exd::exd_environment_members::ExdEnvironmentVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: IExcelListener.AllocatorInterface"]
  pub const BASE_I_EXCEL_LISTENER_ALLOCATOR_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: IExcelListener.AllocatorInterface"]
  pub unsafe fn base_i_excel_listener_allocator_interface_ptr(
    &self
  ) -> *const crate::native::common::component::environment::AllocatorInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_LISTENER_ALLOCATOR_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: IExcelListener.DebugInterface"]
  pub const BASE_I_EXCEL_LISTENER_DEBUG_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: IExcelListener.DebugInterface"]
  pub unsafe fn base_i_excel_listener_debug_interface_ptr(
    &self
  ) -> *const crate::native::common::component::environment::DebugInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_LISTENER_DEBUG_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: IExcelListener.ResourceInterface"]
  pub const BASE_I_EXCEL_LISTENER_RESOURCE_INTERFACE_OFFSET: usize = 8;
  #[doc = "source-name: IExcelListener.ResourceInterface"]
  pub unsafe fn base_i_excel_listener_resource_interface_ptr(
    &self
  ) -> *const crate::native::common::component::environment::ResourceInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_LISTENER_RESOURCE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: IExcelListener.VirtualTable"]
  pub const BASE_I_EXCEL_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IExcelListener.VirtualTable"]
  pub unsafe fn base_i_excel_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::i_excel_listener_members::IExcelListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_EXCEL_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExdEnvironment {
  #[doc = "source-name: ResourceEventListener.VirtualTable"]
  pub const BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 24;
  #[doc = "source-name: ResourceEventListener.VirtualTable"]  pub unsafe fn base_resource_event_listener_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::resource_event_listener_members::ResourceEventListenerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
