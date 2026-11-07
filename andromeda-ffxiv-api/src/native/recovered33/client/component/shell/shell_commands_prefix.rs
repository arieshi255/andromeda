// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct ShellCommandsPrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 64;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const V_TABLE_SOURCE_OFFSET: usize = 0;
  pub const TEXT_COMMAND_TREE_HEAD_SOURCE_OFFSET: usize = 16;
  pub const TEXT_COMMAND_COUNT_SOURCE_OFFSET: usize = 24;
  pub const DEBUG_COMMAND_TREE_HEAD_SOURCE_OFFSET: usize = 48;
  pub const DEBUG_COMMAND_COUNT_SOURCE_OFFSET: usize = 56;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct ShellCommandsPrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 64;
  pub fn new(bytes: &'a [u8]) -> core::option::Option<Self> {
    bytes.get(..Self::SOURCE_DECLARED_EXTENT).map(|_| Self { bytes })
  }
  pub fn from_slice(bytes: &'a [u8]) -> core::option::Option<Self> {
    Self::new(bytes)
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    &self.bytes[..Self::SOURCE_DECLARED_EXTENT]
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct ShellCommandsPrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 64;
  /// Constructed from the original native object address; no byte copy is made.
  pub unsafe fn from_address(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available < Self::SOURCE_DECLARED_EXTENT {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub unsafe fn from_address_range(address: *mut u8, available: usize) -> core::option::Option<Self> {
    if address.is_null() || available == 0 {
      None
    } else {
      Some(Self { address, available })
    }
  }
  pub fn address(&self) -> *mut u8 {
    self.address
  }
  fn field_address(&self, offset: usize, width: usize) -> core::option::Option<*mut u8> {
    if self.address.is_null() || offset > self.available || width > self.available - offset {
      None
    } else {
      Some(unsafe { self.address.add(offset) })
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  #[doc = "source-name: VTable"]
  pub fn v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  #[doc = "source-name: TextCommandTreeHead"]
  pub fn text_command_tree_head(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  #[doc = "source-name: TextCommandCount"]
  pub fn text_command_count(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  #[doc = "source-name: DebugCommandTreeHead"]
  pub fn debug_command_tree_head(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ShellCommandsPrefixView<'a> {
  #[doc = "source-name: DebugCommandCount"]
  pub fn debug_command_count(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ShellCommandsPrefixBytes {
  pub __storage: [u8; 64],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 64;
  pub fn from_slice(bytes: &[u8]) -> core::option::Option<Self> {
    let source = bytes.get(..Self::SOURCE_DECLARED_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_DECLARED_EXTENT],
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub fn v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.__storage.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub fn text_command_tree_head(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.__storage.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub fn text_command_count(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub fn debug_command_tree_head(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.__storage.get(48..48 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShellCommandsPrefixBytes {
  pub fn debug_command_count(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(56..56 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::component::shell::ShellCommandsPrefix {
  /// source-name: TryInvokeDebugCommand
  /// Generated native callable for TryInvokeDebugCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_invoke_debug_command_fba0b11602<P: crate::native::recovered33::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
    message: *mut crate::native::recovered33::client::client::system::string::Utf8String,
    ui_module: *mut core::ffi::c_void,
  ) -> core::result::Result<i32, crate::native::recovered33::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::recovered33::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared =
        context.prepare::<crate::native::recovered33::binding_metadata::Binding_fba0b11602ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::recovered33::client::client::system::string::Utf8String,
        *mut core::ffi::c_void,
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe { __andromeda_function(__andromeda_receiver, message, ui_module) };
      return Ok(__andromeda_result);
    }
  }
}
