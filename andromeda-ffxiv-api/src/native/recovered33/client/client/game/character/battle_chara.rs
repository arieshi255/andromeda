// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct BattleChara {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleChara {
  pub const SOURCE_DECLARED_EXTENT: usize = 10160;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const V_TABLE_SOURCE_OFFSET: usize = 0;
  pub const _NAME_SOURCE_OFFSET: usize = 48;
  pub const ENTITY_ID_SOURCE_OFFSET: usize = 116;
  pub const OBJECT_KIND_SOURCE_OFFSET: usize = 138;
  pub const ONLINE_STATUS_SOURCE_OFFSET: usize = 432;
  pub const _FREE_COMPANY_TAG_SOURCE_OFFSET: usize = 5304;
  pub const CLASS_JOB_SOURCE_OFFSET: usize = 5336;
  pub const LEVEL_SOURCE_OFFSET: usize = 5337;
  pub const CURRENT_HP_SOURCE_OFFSET: usize = 5344;
  pub const MAX_HP_SOURCE_OFFSET: usize = 5348;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct BattleCharaView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 10160;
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
pub struct BattleCharaAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleCharaAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 10160;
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
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: VTable"]
  pub fn v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: _name"]
  pub fn _name(&self) -> core::option::Option<[u8; 64]> {
    let bytes = self.bytes.get(48..48 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: EntityId"]
  pub fn entity_id(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(116..116 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: ObjectKind"]
  pub fn object_kind(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(138..138 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: OnlineStatus"]
  pub fn online_status(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(432..432 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: _freeCompanyTag"]
  pub fn _free_company_tag(&self) -> core::option::Option<[u8; 6]> {
    let bytes = self.bytes.get(5304..5304 + 6)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: ClassJob"]
  pub fn class_job(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(5336..5336 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: Level"]
  pub fn level(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(5337..5337 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: CurrentHp"]
  pub fn current_hp(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(5344..5344 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> BattleCharaView<'a> {
  #[doc = "source-name: MaxHp"]
  pub fn max_hp(&self) -> core::option::Option<u32> {
    let bytes = self.bytes.get(5348..5348 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::recovered33::client::client::game::character::BattleChara {
  /// source-name: GetLocalPlayer
  /// Generated static data accessor for GetLocalPlayer.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn get_local_player_3cab855d14<P: crate::native::recovered33::support::NativeProvider>(
    context: &crate::native::recovered33::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::recovered33::support::ValidatedDataAddress>,
    crate::native::recovered33::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::recovered33::binding_metadata::Binding_3cab855d1479>()?;
    prepared.revalidate(context)
  }
}
