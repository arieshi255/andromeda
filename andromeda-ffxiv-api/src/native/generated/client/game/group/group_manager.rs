// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct GroupManager {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupManager {
  pub const SOURCE_DECLARED_EXTENT: usize = 65536;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const VIRTUAL_TABLE_SOURCE_OFFSET: usize = 0;
  pub const CHARACTER_MANAGER_INTERFACE_SOURCE_OFFSET: usize = 0;
  pub const VIRTUAL_TABLE_AT_0_SOURCE_OFFSET: usize = 0;
  pub const MAIN_GROUP_SOURCE_OFFSET: usize = 32;
  pub const REPLAY_GROUP_SOURCE_OFFSET: usize = 32784;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct GroupManagerView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 65536;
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
pub struct GroupManagerAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupManagerAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 65536;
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
impl GroupManagerAddressView {
  pub unsafe fn base_character_manager_interface(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::character::CharacterManagerInterface> {
    self.field_address(0, 1).map(|address| address.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupManagerAddressView {
  pub unsafe fn character_manager_interface_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::character::CharacterManagerInterface> {
    let field = self.field_address(0, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupManagerAddressView {
  pub unsafe fn main_group_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::group::group_manager_members::Group> {
    let field = self.field_address(32, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GroupManagerAddressView {
  pub unsafe fn replay_group_address(
    &self,
  ) -> core::option::Option<*mut crate::native::client::game::group::group_manager_members::Group> {
    let field = self.field_address(32784, 1)?;
    Some(field.cast())
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  #[doc = "source-name: VirtualTable"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn virtual_table_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(0..0 + 32)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  #[doc = "source-name: CharacterManagerInterface"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn character_manager_interface_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(0..0 + 32)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  #[doc = "source-name: VirtualTable"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn virtual_table_at_0_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(0..0 + 32)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  #[doc = "source-name: MainGroup"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn main_group_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(32..32 + 32752)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> GroupManagerView<'a> {
  #[doc = "source-name: ReplayGroup"]
  /// Bounded source bytes; this span is not the field extent and has no typed mapping.
  /// Evidence: bounded-source-bytes-not-field-extent; span-upper-bound-derived-from-next-known-offset-or-declared-extent
  pub fn replay_group_bytes(&self) -> core::option::Option<&'a [u8]> {
    self.bytes.get(32784..32784 + 32752)
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::group::GroupManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_158ec6b580<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
  ) -> core::result::Result<
    core::option::Option<crate::native::support::ValidatedDataAddress>,
    crate::native::support::ContextError,
  > {
    let prepared = context.prepare_data::<crate::native::presence_metadata::Binding_158ec6b58020>()?;
    prepared.revalidate(context)
  }
}
