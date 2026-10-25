// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AuthSessionTicketResponse {
  #[doc = "source-name: HAuthTicket"]
  pub h_auth_ticket: u32,
  #[doc = "source-name: EResult"]
  pub e_result: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CSteamId {
  #[doc = "source-name: RawSteamId"]
  pub raw_steam_id: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct GamepadTextInputDismissedData {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadTextInputDismissedData {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GamepadTextInputDismissedDataBytes {
  pub __storage: [u8; 18]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadTextInputDismissedDataBytes {
  pub const SOURCE_EXTENT: usize = 18;
  pub const SOURCE_STRIDE: usize = 18;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadTextInputDismissedDataBytes {
  #[doc = "source-name: AppId"]
  pub const APP_ID_OFFSET: usize = 8;
  #[doc = "source-name: AppId"]
  pub fn app_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::APP_ID_OFFSET..Self::APP_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AppId"]
  pub fn set_app_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::APP_ID_OFFSET..Self::APP_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadTextInputDismissedDataBytes {
  #[doc = "source-name: Submitted"]
  pub const SUBMITTED_OFFSET: usize = 0;
  #[doc = "source-name: Submitted"]
  pub fn submitted(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::SUBMITTED_OFFSET..Self::SUBMITTED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Submitted"]
  pub fn set_submitted(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SUBMITTED_OFFSET..Self::SUBMITTED_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadTextInputDismissedDataBytes {
  #[doc = "source-name: SubmittedTextSize"]
  pub const SUBMITTED_TEXT_SIZE_OFFSET: usize = 4;
  #[doc = "source-name: SubmittedTextSize"]
  pub fn submitted_text_size(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::SUBMITTED_TEXT_SIZE_OFFSET..Self::SUBMITTED_TEXT_SIZE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SubmittedTextSize"]
  pub fn set_submitted_text_size(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SUBMITTED_TEXT_SIZE_OFFSET..Self::SUBMITTED_TEXT_SIZE_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
