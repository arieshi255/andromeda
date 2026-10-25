// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyNoviceNetwork {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 24;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: InfoProxyInterface"]
  pub const INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn info_proxy_interface(&self) -> crate::native::client::ui::info::InfoProxyInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn set_info_proxy_interface(&mut self, value: crate::native::client::ui::info::InfoProxyInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_novice_network_members::InfoProxyNoviceNetworkVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_novice_network_members::InfoProxyNoviceNetworkVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub const BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub unsafe fn base_info_proxy_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub const BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub unsafe fn base_info_proxy_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyNoviceNetwork {
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_interface_members::InfoProxyInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyNoviceNetwork {
  /// source-name: Leave
  /// Generated native callable for Leave.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn leave_5e409dca66<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5e409dca667d>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyNoviceNetwork {
  /// source-name: SendJoinRequest
  /// Generated native callable for SendJoinRequest.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_join_request_d2d46973bc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d2d46973bc60>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}