// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct Framework {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Framework {
  pub const SOURCE_DECLARED_EXTENT: usize = 11592;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const VIRTUAL_TABLE_SOURCE_OFFSET: usize = 0;
  pub const SYSTEM_CONFIG_SOURCE_OFFSET: usize = 16;
  pub const NETWORK_MODULE_PROXY_SOURCE_OFFSET: usize = 5936;
  pub const NETWORK_MODULE_ENABLED_SOURCE_OFFSET: usize = 5944;
  pub const FRAME_DELTA_TIME_SOURCE_OFFSET: usize = 6008;
  pub const FRAME_COUNTER_SOURCE_OFFSET: usize = 6024;
  pub const EXCEL_MODULE_SOURCE_OFFSET: usize = 11224;
  pub const UI_MODULE_SOURCE_OFFSET: usize = 11264;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct FrameworkView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 11592;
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
pub struct FrameworkAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FrameworkAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 11592;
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
impl FrameworkAddressView {
  pub unsafe fn system_config_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let field = self.field_address(16, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FrameworkAddressView {
  pub unsafe fn ui_module_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::ui::UIModulePrefix> {
    let field = self.field_address(11264, 8)?;
    let value: *mut crate::native::recovered33::client::client::ui::UIModulePrefix = core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: VirtualTable"]
  pub fn virtual_table(
    &self,
  ) -> core::option::Option<
    *mut crate::native::recovered33::client::client::system::framework::framework_members::FrameworkVirtualTable,
  > {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: SystemConfig"]
  pub fn system_config(&self) -> core::option::Option<crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.bytes.get(16..16 + 232)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: NetworkModuleProxy"]
  pub fn network_module_proxy(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(5936..5936 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: NetworkModuleEnabled"]
  pub fn network_module_enabled(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(5944..5944 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: FrameDeltaTime"]
  pub fn frame_delta_time(&self) -> core::option::Option<f32> {
    let bytes = self.bytes.get(6008..6008 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: FrameCounter"]
  pub fn frame_counter(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(6024..6024 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: ExcelModule"]
  pub fn excel_module(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(11224..11224 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> FrameworkView<'a> {
  #[doc = "source-name: UIModule"]
  pub fn ui_module(&self) -> core::option::Option<*mut crate::native::recovered33::client::client::ui::UIModulePrefix> {
    let bytes = self.bytes.get(11264..11264 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::system::framework::Framework {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_e1ee960843<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_e1ee960843c3>()?;
    prepared.revalidate(context)
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::system::framework::Framework {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_d3e5ecf18e<P: crate::native::recovered33::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<u8, crate::native::recovered33::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::recovered33::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared =
        context.prepare::<crate::native::recovered33::binding_metadata::Binding_d3e5ecf18e2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared
        .adjusted_receiver()
        .ok_or(crate::native::recovered33::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) };
      return Ok(__andromeda_result);
    }
  }
}
