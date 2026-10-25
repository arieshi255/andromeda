// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct BlockResult {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResult {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BlockResultBytes {
  pub __storage: [u8; 20]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResultBytes {
  pub const SOURCE_EXTENT: usize = 20;
  pub const SOURCE_STRIDE: usize = 20;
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
impl BlockResultBytes {
  #[doc = "source-name: BlockedCharacterIndex"]
  pub const BLOCKED_CHARACTER_INDEX_OFFSET: usize = 16;
  #[doc = "source-name: BlockedCharacterIndex"]
  pub fn blocked_character_index(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::BLOCKED_CHARACTER_INDEX_OFFSET..Self::BLOCKED_CHARACTER_INDEX_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BlockedCharacterIndex"]
  pub fn set_blocked_character_index(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BLOCKED_CHARACTER_INDEX_OFFSET..Self::BLOCKED_CHARACTER_INDEX_OFFSET + 4)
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
impl BlockResultBytes {
  #[doc = "source-name: BlockedCharacterPtr"]
  pub const BLOCKED_CHARACTER_PTR_OFFSET: usize = 8;
  #[doc = "source-name: BlockedCharacterPtr"]
  pub fn blocked_character_ptr(
    &self
  ) -> Option<*mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockedCharacter> {
    let bytes = self
      .__storage
      .get(Self::BLOCKED_CHARACTER_PTR_OFFSET..Self::BLOCKED_CHARACTER_PTR_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: BlockedCharacterPtr"]
  pub fn set_blocked_character_ptr(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockedCharacter
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::BLOCKED_CHARACTER_PTR_OFFSET..Self::BLOCKED_CHARACTER_PTR_OFFSET + 8)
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
impl BlockResultBytes {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 0;
  #[doc = "source-name: Type"]
  pub fn type_(&self) -> Option<crate::native::client::ui::info::info_proxy_blacklist_members::BlockResultType> {
    let bytes = self.__storage.get(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Type"]
  pub fn set_type_(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_blacklist_members::BlockResultType
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlockResultType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResultType {
  #[doc = "source-name: BlockedByAccountId"]
  pub const BLOCKED_BY_ACCOUNT_ID: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResultType {
  #[doc = "source-name: BlockedByContentId"]
  pub const BLOCKED_BY_CONTENT_ID: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResultType {
  #[doc = "source-name: NotBlocked"]
  pub const NOT_BLOCKED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockResultType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BlockedCharacter {
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Id"]
  pub id: u64,
  #[doc = "source-name: Flag"]
  pub flag: u8,
  pub __tail: [u8; 7]
}
