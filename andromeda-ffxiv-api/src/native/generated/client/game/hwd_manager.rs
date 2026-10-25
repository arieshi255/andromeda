// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HWDManager {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: DevelopmentLevel"]
  pub const DEVELOPMENT_LEVEL_OFFSET: usize = 17;
  #[doc = "source-name: DevelopmentLevel"]
  pub unsafe fn development_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEVELOPMENT_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: DevelopmentLevel"]
  pub unsafe fn set_development_level(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEVELOPMENT_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: HwdDevEventHandler"]
  pub const HWD_DEV_EVENT_HANDLER_OFFSET: usize = 64;
  #[doc = "source-name: HwdDevEventHandler"]
  pub unsafe fn hwd_dev_event_handler(&self) -> *mut crate::native::client::game::event::HwdDevEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HWD_DEV_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: HwdDevEventHandler"]
  pub unsafe fn set_hwd_dev_event_handler(
    &mut self,
    value: *mut crate::native::client::game::event::HwdDevEventHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HWD_DEV_EVENT_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub const SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn server_request_callback_interface(
    &self
  ) -> crate::native::client::game::ServerRequestCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn set_server_request_callback_interface(
    &mut self,
    value: crate::native::client::game::ServerRequestCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: TerritoryTypeId"]
  pub const TERRITORY_TYPE_ID_OFFSET: usize = 18;
  #[doc = "source-name: TerritoryTypeId"]
  pub unsafe fn territory_type_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_TYPE_ID_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryTypeId"]
  pub unsafe fn set_territory_type_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRITORY_TYPE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::hwd_manager_members::HWDManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::hwd_manager_members::HWDManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HWDManager {
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]
  pub const BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]  pub unsafe fn base_server_request_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::HWDManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_f34329bcd7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_f34329bcd7a6>()?;
    __andromeda_prepared.revalidate(context)
  }
}