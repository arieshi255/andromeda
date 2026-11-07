// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct ConfigBasePrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 232;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const CONFIG_COUNT_SOURCE_OFFSET: usize = 20;
  pub const ENTRIES_SOURCE_OFFSET: usize = 24;
  pub const OVERRIDE0_SOURCE_OFFSET: usize = 200;
  pub const OVERRIDE1_SOURCE_OFFSET: usize = 208;
  pub const OVERRIDE2_SOURCE_OFFSET: usize = 216;
  pub const OVERRIDE3_SOURCE_OFFSET: usize = 224;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct ConfigBasePrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 232;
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
pub struct ConfigBasePrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 232;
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
impl ConfigBasePrefixAddressView {
  pub unsafe fn entries_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigEntry> {
    let field = self.field_address(24, 8)?;
    let value: *mut crate::native::recovered33::client::common::configuration::ConfigEntry = core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixAddressView {
  pub unsafe fn override0_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let field = self.field_address(200, 8)?;
    let value: *mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixAddressView {
  pub unsafe fn override1_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let field = self.field_address(208, 8)?;
    let value: *mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixAddressView {
  pub unsafe fn override2_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let field = self.field_address(216, 8)?;
    let value: *mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixAddressView {
  pub unsafe fn override3_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let field = self.field_address(224, 8)?;
    let value: *mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: ConfigCount"]
  pub fn config_count(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(20..20 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: Entries"]
  pub fn entries(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigEntry> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: Override0"]
  pub fn override0(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.bytes.get(200..200 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: Override1"]
  pub fn override1(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.bytes.get(208..208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: Override2"]
  pub fn override2(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.bytes.get(216..216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigBasePrefixView<'a> {
  #[doc = "source-name: Override3"]
  pub fn override3(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.bytes.get(224..224 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConfigBasePrefixBytes {
  pub __storage: [u8; 232],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 232;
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
impl ConfigBasePrefixBytes {
  pub fn config_count(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(20..20 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub fn entries(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigEntry> {
    let bytes = self.__storage.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub fn override0(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.__storage.get(200..200 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub fn override1(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.__storage.get(208..208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub fn override2(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.__storage.get(216..216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigBasePrefixBytes {
  pub fn override3(&self) -> core::option::Option<*mut crate::native::recovered33::client::common::configuration::ConfigBasePrefix> {
    let bytes = self.__storage.get(224..224 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct ConfigEntry {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigEntry {
  pub const SOURCE_DECLARED_EXTENT: usize = 56;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const TYPE__SOURCE_OFFSET: usize = 24;
  pub const U_INT_VALUE_SOURCE_OFFSET: usize = 32;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct ConfigEntryView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigEntryView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 56;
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
pub struct ConfigEntryAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigEntryAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 56;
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
impl<'a> ConfigEntryView<'a> {
  #[doc = "source-name: Type"]
  pub fn type_(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(24..24 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConfigEntryView<'a> {
  #[doc = "source-name: UIntValue"]
  pub fn u_int_value(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConfigEntryBytes {
  pub __storage: [u8; 56],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigEntryBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 56;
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
impl ConfigEntryBytes {
  pub fn type_(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(24..24 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigEntryBytes {
  pub fn u_int_value(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
