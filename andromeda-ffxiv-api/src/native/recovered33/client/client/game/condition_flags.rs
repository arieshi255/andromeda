// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct ConditionFlags {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlags {
  pub const SOURCE_DECLARED_EXTENT: usize = 80;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const _FLAGS_SOURCE_OFFSET: usize = 0;
  pub const BOUND_BY_DUTY_SOURCE_OFFSET: usize = 26;
  pub const OCCUPIED_IN_CUT_SCENE_EVENT_SOURCE_OFFSET: usize = 27;
  pub const WATCHING_CUTSCENE_SOURCE_OFFSET: usize = 50;
  pub const WATCHING_CUTSCENE70_SOURCE_OFFSET: usize = 70;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct ConditionFlagsView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConditionFlagsView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 80;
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
pub struct ConditionFlagsAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 80;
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
impl<'a> ConditionFlagsView<'a> {
  #[doc = "source-name: _flags"]
  pub fn _flags(&self) -> core::option::Option<[u8; 80]> {
    let bytes = self.bytes.get(0..0 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConditionFlagsView<'a> {
  #[doc = "source-name: BoundByDuty"]
  pub fn bound_by_duty(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(26..26 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConditionFlagsView<'a> {
  #[doc = "source-name: OccupiedInCutSceneEvent"]
  pub fn occupied_in_cut_scene_event(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(27..27 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConditionFlagsView<'a> {
  #[doc = "source-name: WatchingCutscene"]
  pub fn watching_cutscene(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(50..50 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> ConditionFlagsView<'a> {
  #[doc = "source-name: WatchingCutscene70"]
  pub fn watching_cutscene70(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(70..70 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ConditionFlagsBytes {
  pub __storage: [u8; 80],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsBytes {
  pub const SOURCE_DECLARED_EXTENT: usize = 80;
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
impl ConditionFlagsBytes {
  pub fn _flags(&self) -> core::option::Option<[u8; 80]> {
    let bytes = self.__storage.get(0..0 + 80)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsBytes {
  pub fn bound_by_duty(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(26..26 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsBytes {
  pub fn occupied_in_cut_scene_event(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(27..27 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsBytes {
  pub fn watching_cutscene(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(50..50 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConditionFlagsBytes {
  pub fn watching_cutscene70(&self) -> core::option::Option<u8> {
    let bytes = self.__storage.get(70..70 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::game::ConditionFlags {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_e9f1e868d0<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_e9f1e868d068>()?;
    prepared.revalidate(context)
  }
}
