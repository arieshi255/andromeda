// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct PlayerStatusPrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStatusPrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 96;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const IS_RECEIVED_SOURCE_OFFSET: usize = 0;
  pub const ENTITY_ID_SOURCE_OFFSET: usize = 84;
  pub const CONTENT_ID_SOURCE_OFFSET: usize = 88;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct PlayerStatusPrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> PlayerStatusPrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 96;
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
pub struct PlayerStatusPrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStatusPrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 96;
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
impl<'a> PlayerStatusPrefixView<'a> {
  #[doc = "source-name: IsReceived"]
  pub fn is_received(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(0..0 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> PlayerStatusPrefixView<'a> {
  #[doc = "source-name: EntityId"]
  pub fn entity_id(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(84..84 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> PlayerStatusPrefixView<'a> {
  #[doc = "source-name: ContentId"]
  pub fn content_id(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerStatusPrefixBytes {
  pub __storage: [u8; 96],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStatusPrefixBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 96;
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
impl PlayerStatusPrefixBytes {
  pub fn is_received(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(0..0 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStatusPrefixBytes {
  pub fn entity_id(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(84..84 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlayerStatusPrefixBytes {
  pub fn content_id(&self) -> core::option::Option<u64> {
    let bytes = self.__storage.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::game::ui::PlayerStatusPrefix {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_a757f79e8a<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_a757f79e8a4e>()?;
    prepared.revalidate(context)
  }
}
