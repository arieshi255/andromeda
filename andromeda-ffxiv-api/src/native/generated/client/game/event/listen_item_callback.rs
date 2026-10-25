// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ListenItemCallback {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ListenItemCallback {
  #[doc = "source-name: Handler"]
  pub const HANDLER_OFFSET: usize = 8;
  #[doc = "source-name: Handler"]
  pub unsafe fn handler(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: Handler"]
  pub unsafe fn set_handler(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HANDLER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ListenItemCallback {
  #[doc = "source-name: ListenItemCallbackInterface"]
  pub const LISTEN_ITEM_CALLBACK_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ListenItemCallbackInterface"]
  pub unsafe fn listen_item_callback_interface(
    &self
  ) -> crate::native::client::game::event::ListenItemCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LISTEN_ITEM_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ListenItemCallbackInterface"]
  pub unsafe fn set_listen_item_callback_interface(
    &mut self,
    value: crate::native::client::game::event::ListenItemCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LISTEN_ITEM_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ListenItemCallback {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::listen_item_callback_members::ListenItemCallbackVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::listen_item_callback_members::ListenItemCallbackVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ListenItemCallback {
  #[doc = "source-name: ListenItemCallbackInterface.VirtualTable"]
  pub const BASE_LISTEN_ITEM_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ListenItemCallbackInterface.VirtualTable"]  pub unsafe fn base_listen_item_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::event::listen_item_callback_interface_members::ListenItemCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_LISTEN_ITEM_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ListenItemCallbackInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::event::listen_item_callback_interface_members::ListenItemCallbackInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::ListenItemCallbackInterface {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_2044d0d422<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::event::ListenItemCallbackInterface, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2044d0d422b7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::game::event::ListenItemCallbackInterface = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}