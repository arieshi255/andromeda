// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigBase {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Listener"]
  pub listener: *mut crate::native::common::configuration::config_base_members::ChangeEventInterface,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ConfigCount"]
  pub config_count: u32,
  #[doc = "source-name: ConfigEntry"]
  pub config_entry: *mut crate::native::common::configuration::ConfigEntry,
  pub __pad_2: [u8; 48],
  #[doc = "source-name: UnkString"]
  pub unk_string: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 88]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Configuration.ConfigEntry: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Common.Configuration.ConfigProperties
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct ConfigEntry;
pub struct ConfigEntryView<'a> {
  bytes: &'a [u8]
}
impl<'a> ConfigEntryView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field Index at source offset 48; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn index(&self) -> Option<u32> {
    let bytes = self.bytes.get(48..48 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Name at source offset 16; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn name(&self) -> Option<*const core::ffi::c_char> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Owner at source offset 40; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn owner(&self) -> Option<*mut crate::native::common::configuration::ConfigBase> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Properties at source offset 0; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn properties(&self) -> Option<crate::native::common::configuration::ConfigPropertiesBytes> {
    let bytes = self.bytes.get(0..0 + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Type at source offset 24; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn type_(&self) -> Option<i32> {
    let bytes = self.bytes.get(24..24 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Value at source offset 32; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn value(&self) -> Option<crate::native::common::configuration::ConfigValue> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _Padding at source offset 52; provenance: FFXIVClientStructs/FFXIV/Common/Configuration/ConfigBase.cs
impl<'a> ConfigEntryView<'a> {
  pub fn _padding(&self) -> Option<u32> {
    let bytes = self.bytes.get(52..52 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ConfigProperties {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigProperties {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConfigPropertiesBytes {
  pub __storage: [u8; 12]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigPropertiesBytes {
  pub const SOURCE_EXTENT: usize = 12;
  pub const SOURCE_STRIDE: usize = 12;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigPropertiesBytes {
  #[doc = "source-name: Float"]
  pub const FLOAT_OFFSET: usize = 0;
  #[doc = "source-name: Float"]
  pub fn float(&self) -> Option<crate::native::common::configuration::config_properties_members::FloatProperties> {
    let bytes = self.__storage.get(Self::FLOAT_OFFSET..Self::FLOAT_OFFSET + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Float"]
  pub fn set_float(
    &mut self,
    value: crate::native::common::configuration::config_properties_members::FloatProperties
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::FLOAT_OFFSET..Self::FLOAT_OFFSET + 12) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigPropertiesBytes {
  #[doc = "source-name: String"]
  pub const STRING_OFFSET: usize = 0;
  #[doc = "source-name: String"]
  pub fn string(&self) -> Option<crate::native::common::configuration::config_properties_members::StringProperties> {
    let bytes = self.__storage.get(Self::STRING_OFFSET..Self::STRING_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: String"]
  pub fn set_string(
    &mut self,
    value: crate::native::common::configuration::config_properties_members::StringProperties
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::STRING_OFFSET..Self::STRING_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigPropertiesBytes {
  #[doc = "source-name: UInt"]
  pub const U_INT_OFFSET: usize = 0;
  #[doc = "source-name: UInt"]
  pub fn u_int(&self) -> Option<crate::native::common::configuration::config_properties_members::UIntProperties> {
    let bytes = self.__storage.get(Self::U_INT_OFFSET..Self::U_INT_OFFSET + 12)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UInt"]
  pub fn set_u_int(
    &mut self,
    value: crate::native::common::configuration::config_properties_members::UIntProperties
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::U_INT_OFFSET..Self::U_INT_OFFSET + 12) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ConfigType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  #[doc = "source-name: Category"]
  pub const CATEGORY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  #[doc = "source-name: Float"]
  pub const FLOAT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  #[doc = "source-name: String"]
  pub const STRING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  #[doc = "source-name: UInt"]
  pub const U_INT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  #[doc = "source-name: Unused"]
  pub const UNUSED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConfigValue {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigValue {
  #[doc = "source-name: Float"]
  pub const FLOAT_OFFSET: usize = 0;
  #[doc = "source-name: Float"]
  pub unsafe fn float(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT_OFFSET).cast())
  }
  #[doc = "source-name: Float"]
  pub unsafe fn set_float(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOAT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigValue {
  #[doc = "source-name: String"]
  pub const STRING_OFFSET: usize = 0;
  #[doc = "source-name: String"]
  pub unsafe fn string(&self) -> *mut crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_OFFSET).cast())
  }
  #[doc = "source-name: String"]
  pub unsafe fn set_string(&mut self, value: *mut crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigValue {
  #[doc = "source-name: UInt"]
  pub const U_INT_OFFSET: usize = 0;
  #[doc = "source-name: UInt"]
  pub unsafe fn u_int(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT_OFFSET).cast())
  }
  #[doc = "source-name: UInt"]
  pub unsafe fn set_u_int(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::configuration::ConfigBase {
  /// source-name: GetConfigOption
  /// Generated native callable for GetConfigOption.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_config_option_44857b4841<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::common::configuration::ConfigEntry, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_44857b4841b2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::common::configuration::ConfigEntry =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}