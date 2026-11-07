// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct UIModulePrefix {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModulePrefix {
  pub const SOURCE_DECLARED_EXTENT: usize = 561080;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const V_TABLE_SOURCE_OFFSET: usize = 0;
  pub const LOBBY_SOURCE_OFFSET: usize = 561072;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct UIModulePrefixView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIModulePrefixView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 561080;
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
pub struct UIModulePrefixAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIModulePrefixAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 561080;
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
impl UIModulePrefixAddressView {
  pub unsafe fn lobby_address(
    &self,
  ) -> core::option::Option<*mut crate::native::recovered33::client::client::ui::agent::AgentLobby> {
    let field = self.field_address(561072, 8)?;
    let value: *mut crate::native::recovered33::client::client::ui::agent::AgentLobby = core::ptr::read_unaligned(field.cast());
    if value.is_null() { None } else { Some(value) }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIModulePrefixView<'a> {
  #[doc = "source-name: VTable"]
  pub fn v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> UIModulePrefixView<'a> {
  #[doc = "source-name: Lobby"]
  pub fn lobby(&self) -> core::option::Option<*mut crate::native::recovered33::client::client::ui::agent::AgentLobby> {
    let bytes = self.bytes.get(561072..561072 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
