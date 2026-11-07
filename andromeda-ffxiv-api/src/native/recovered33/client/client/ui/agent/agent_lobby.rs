// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[doc = "Source explicit layout descriptor; not a measured Rust value layout"]
#[repr(C)]
pub struct AgentLobby {
  _descriptor: [u8; 0],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  pub const SOURCE_DECLARED_EXTENT: usize = 40752;
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
  pub const V_TABLE_SOURCE_OFFSET: usize = 0;
  pub const UI_MODULE_SOURCE_OFFSET: usize = 8;
  pub const LOGOUT_CALLBACK_V_TABLE_SOURCE_OFFSET: usize = 32;
  pub const ZONE_LOGIN_CALLBACK_V_TABLE_SOURCE_OFFSET: usize = 40;
  pub const IS_ZONE_LOGGED_IN_SOURCE_OFFSET: usize = 40681;
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
pub struct AgentLobbyView<'a> {
  bytes: &'a [u8],
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> AgentLobbyView<'a> {
  pub const SOURCE_DECLARED_EXTENT: usize = 40752;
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
pub struct AgentLobbyAddressView {
  address: *mut u8,
  available: usize,
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobbyAddressView {
  pub const SOURCE_DECLARED_EXTENT: usize = 40752;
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
impl<'a> AgentLobbyView<'a> {
  #[doc = "source-name: VTable"]
  pub fn v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> AgentLobbyView<'a> {
  #[doc = "source-name: UIModule"]
  pub fn ui_module(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(8..8 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> AgentLobbyView<'a> {
  #[doc = "source-name: LogoutCallbackVTable"]
  pub fn logout_callback_v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(32..32 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> AgentLobbyView<'a> {
  #[doc = "source-name: ZoneLoginCallbackVTable"]
  pub fn zone_login_callback_v_table(&self) -> core::option::Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(40..40 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl<'a> AgentLobbyView<'a> {
  #[doc = "source-name: IsZoneLoggedIn"]
  pub fn is_zone_logged_in(&self) -> core::option::Option<u8> {
    let bytes = self.bytes.get(40681..40681 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
