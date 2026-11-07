// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct GameMainPrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 2744;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const TERRITORY_LOAD_STATE_SOURCE_OFFSET: usize = 2660;
  pub const CURRENT_TERRITORY_TYPE_ID_SOURCE_OFFSET: usize = 2668;
  pub const TRANSITION_TERRITORY_TYPE_ID_SOURCE_OFFSET: usize = 2688;
  pub const MAP_ID_SOURCE_OFFSET: usize = 2696;
  pub const TERRITORY_TYPE_ROW_SOURCE_OFFSET: usize = 2728;
  pub const TERRITORY_INTENDED_USE_ROW_SOURCE_OFFSET: usize = 2736;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct GameMainPrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 2744;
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
pub struct GameMainPrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 2744;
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
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: TerritoryLoadState"]
  pub fn territory_load_state(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(2660..2660 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: CurrentTerritoryTypeId"]
  pub fn current_territory_type_id(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(2668..2668 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: TransitionTerritoryTypeId"]
  pub fn transition_territory_type_id(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(2688..2688 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: MapId"]
  pub fn map_id(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(2696..2696 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: TerritoryTypeRow"]
  pub fn territory_type_row(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(2728..2728 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GameMainPrefixView<'a> {
  #[doc = "source-name: TerritoryIntendedUseRow"]
  pub fn territory_intended_use_row(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(2736..2736 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameMainPrefixBytes {
  pub __storage: [u8; 2744],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 2744;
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
impl GameMainPrefixBytes {
  pub fn territory_load_state(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(2660..2660 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub fn current_territory_type_id(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(2668..2668 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub fn transition_territory_type_id(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(2688..2688 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub fn map_id(&self) -> core::option::Option<u32> {
    let bytes = self.__storage.get(2696..2696 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub fn territory_type_row(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.__storage.get(2728..2728 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameMainPrefixBytes {
  pub fn territory_intended_use_row(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.__storage.get(2736..2736 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::game::GameMainPrefix {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_bcbe98c135<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_bcbe98c13595>()?;
    prepared.revalidate(context)
  }
}
