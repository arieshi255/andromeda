// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FormatStringCallback {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatStringCallback {
  #[doc = "source-name: FormatStringCallbackInterface"]
  pub const FORMAT_STRING_CALLBACK_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: FormatStringCallbackInterface"]
  pub unsafe fn format_string_callback_interface(
    &self
  ) -> crate::native::client::game::event::FormatStringCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FORMAT_STRING_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FormatStringCallbackInterface"]
  pub unsafe fn set_format_string_callback_interface(
    &mut self,
    value: crate::native::client::game::event::FormatStringCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FORMAT_STRING_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatStringCallback {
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
impl FormatStringCallback {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::format_string_callback_members::FormatStringCallbackVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::format_string_callback_members::FormatStringCallbackVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatStringCallback {
  #[doc = "source-name: FormatStringCallbackInterface.VirtualTable"]
  pub const BASE_FORMAT_STRING_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: FormatStringCallbackInterface.VirtualTable"]  pub unsafe fn base_format_string_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::event::format_string_callback_interface_members::FormatStringCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_FORMAT_STRING_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FormatStringCallbackInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::event::format_string_callback_interface_members::FormatStringCallbackInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::FormatStringCallbackInterface {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_28e5133343<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::event::FormatStringCallbackInterface, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_28e5133343dc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::client::game::event::FormatStringCallbackInterface = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::FormatStringCallbackInterface {
  /// source-name: HandleCallback
  /// Generated native callable for HandleCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_callback_0e8b8d9a7c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    success: u8,
    str: *mut crate::native::client::system::string::Utf8String,
    callback_param: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0e8b8d9a7cd5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        *mut crate::native::client::system::string::Utf8String,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, success, str, callback_param)
      });
    }
  }
}