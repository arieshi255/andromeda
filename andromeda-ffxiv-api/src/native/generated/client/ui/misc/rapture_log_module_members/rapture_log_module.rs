// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AddonMessageSub {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMessageSub {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AddonMessageSubBytes {
  pub __storage: [u8; 42]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMessageSubBytes {
  pub const SOURCE_EXTENT: usize = 42;
  pub const SOURCE_STRIDE: usize = 42;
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
impl AddonMessageSubBytes {
  #[doc = "source-name: AccountId"]
  pub const ACCOUNT_ID_OFFSET: usize = 0;
  #[doc = "source-name: AccountId"]
  pub fn account_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::ACCOUNT_ID_OFFSET..Self::ACCOUNT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AccountId"]
  pub fn set_account_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ACCOUNT_ID_OFFSET..Self::ACCOUNT_ID_OFFSET + 8)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: ChatType"]
  pub const CHAT_TYPE_OFFSET: usize = 36;
  #[doc = "source-name: ChatType"]
  pub fn chat_type(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::CHAT_TYPE_OFFSET..Self::CHAT_TYPE_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ChatType"]
  pub fn set_chat_type(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CHAT_TYPE_OFFSET..Self::CHAT_TYPE_OFFSET + 2)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 8;
  #[doc = "source-name: ContentId"]
  pub fn content_id(&self) -> Option<u64> {
    let bytes = self
      .__storage
      .get(Self::CONTENT_ID_OFFSET..Self::CONTENT_ID_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ContentId"]
  pub fn set_content_id(&mut self, value: u64) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CONTENT_ID_OFFSET..Self::CONTENT_ID_OFFSET + 8)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 32;
  #[doc = "source-name: EntityId"]
  pub fn entity_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ENTITY_ID_OFFSET..Self::ENTITY_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: EntityId"]
  pub fn set_entity_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::ENTITY_ID_OFFSET..Self::ENTITY_ID_OFFSET + 4)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 41;
  #[doc = "source-name: Flags"]
  pub fn flags(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::FLAGS_OFFSET..Self::FLAGS_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Flags"]
  pub fn set_flags(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::FLAGS_OFFSET..Self::FLAGS_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMessageSubBytes {
  #[doc = "source-name: MessageText"]
  pub const MESSAGE_TEXT_OFFSET: usize = 24;
  #[doc = "source-name: MessageText"]
  pub fn message_text(&self) -> Option<*mut crate::native::client::system::string::Utf8String> {
    let bytes = self
      .__storage
      .get(Self::MESSAGE_TEXT_OFFSET..Self::MESSAGE_TEXT_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MessageText"]
  pub fn set_message_text(&mut self, value: *mut crate::native::client::system::string::Utf8String) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::MESSAGE_TEXT_OFFSET..Self::MESSAGE_TEXT_OFFSET + 8)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 16;
  #[doc = "source-name: Name"]
  pub fn name(&self) -> Option<*const core::ffi::c_char> {
    let bytes = self.__storage.get(Self::NAME_OFFSET..Self::NAME_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Name"]
  pub fn set_name(&mut self, value: *const core::ffi::c_char) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::NAME_OFFSET..Self::NAME_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMessageSubBytes {
  #[doc = "source-name: PartyOrAllianceMemberIdent"]
  pub const PARTY_OR_ALLIANCE_MEMBER_IDENT_OFFSET: usize = 40;
  #[doc = "source-name: PartyOrAllianceMemberIdent"]
  pub fn party_or_alliance_member_ident(&self) -> Option<i8> {
    let bytes = self
      .__storage
      .get(Self::PARTY_OR_ALLIANCE_MEMBER_IDENT_OFFSET..Self::PARTY_OR_ALLIANCE_MEMBER_IDENT_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PartyOrAllianceMemberIdent"]
  pub fn set_party_or_alliance_member_ident(&mut self, value: i8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PARTY_OR_ALLIANCE_MEMBER_IDENT_OFFSET..Self::PARTY_OR_ALLIANCE_MEMBER_IDENT_OFFSET + 1)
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
impl AddonMessageSubBytes {
  #[doc = "source-name: WorldId"]
  pub const WORLD_ID_OFFSET: usize = 38;
  #[doc = "source-name: WorldId"]
  pub fn world_id(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::WORLD_ID_OFFSET..Self::WORLD_ID_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: WorldId"]
  pub fn set_world_id(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::WORLD_ID_OFFSET..Self::WORLD_ID_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
