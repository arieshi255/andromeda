// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct CStringPointer {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CStringPointer {
  pub const SOURCE_DECLARED_EXTENT: usize = 8;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const VALUE_SOURCE_OFFSET: usize = 0;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct CStringPointerView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> CStringPointerView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 8;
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
pub struct CStringPointerAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CStringPointerAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 8;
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
impl<'a> CStringPointerView<'a> {
  #[doc = "source-name: Value"]
  pub fn value(&self) -> core::option::Option<*mut u8> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CStringPointerBytes {
  pub __storage: [u8; 8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CStringPointerBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 8;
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
impl CStringPointerBytes {
  pub fn value(&self) -> core::option::Option<*mut u8> {
    let bytes = self.__storage.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
