// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct HousingModulePrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingModulePrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 24;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const OUTDOOR_TERRITORY_SOURCE_OFFSET: usize = 8;
  pub const INDOOR_TERRITORY_SOURCE_OFFSET: usize = 16;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct HousingModulePrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> HousingModulePrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 24;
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
pub struct HousingModulePrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingModulePrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 24;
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
impl HousingModulePrefixAddressView {
  pub unsafe fn outdoor_territory_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let field = self.field_address(8, 8)?;
    let value: *mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingModulePrefixAddressView {
  pub unsafe fn indoor_territory_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let field = self.field_address(16, 8)?;
    let value: *mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix =
      core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> HousingModulePrefixView<'a> {
  #[doc = "source-name: OutdoorTerritory"]
  pub fn outdoor_territory(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> HousingModulePrefixView<'a> {
  #[doc = "source-name: IndoorTerritory"]
  pub fn indoor_territory(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HousingModulePrefixBytes {
  pub __storage: [u8; 24],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingModulePrefixBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 24;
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
impl HousingModulePrefixBytes {
  pub fn outdoor_territory(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let bytes = self.__storage.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingModulePrefixBytes {
  pub fn indoor_territory(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::game::HousingTerritoryPrefix> {
    let bytes = self.__storage.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct HousingTerritoryPrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingTerritoryPrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 36824;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const LAND_ID_SOURCE_OFFSET: usize = 36816;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct HousingTerritoryPrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> HousingTerritoryPrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 36824;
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
pub struct HousingTerritoryPrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingTerritoryPrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 36824;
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
impl<'a> HousingTerritoryPrefixView<'a> {
  #[doc = "source-name: LandId"]
  pub fn land_id(&self) -> core::option::Option<u64> {
    let bytes = self.bytes.get(36816..36816 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::game::HousingModulePrefix {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_b6f31e1a22<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_b6f31e1a2248>()?;
    prepared.revalidate(context)
  }
}
