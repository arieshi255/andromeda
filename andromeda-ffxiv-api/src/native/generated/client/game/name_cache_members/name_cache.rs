// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CharacterInfo {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterInfo {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CharacterInfoBytes {
  pub __storage: [u8; 11]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharacterInfoBytes {
  pub const SOURCE_EXTENT: usize = 11;
  pub const SOURCE_STRIDE: usize = 11;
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
impl CharacterInfoBytes {
  #[doc = "source-name: HomeWorldId"]
  pub const HOME_WORLD_ID_OFFSET: usize = 8;
  #[doc = "source-name: HomeWorldId"]
  pub fn home_world_id(&self) -> Option<u16> {
    let bytes = self
      .__storage
      .get(Self::HOME_WORLD_ID_OFFSET..Self::HOME_WORLD_ID_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: HomeWorldId"]
  pub fn set_home_world_id(&mut self, value: u16) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::HOME_WORLD_ID_OFFSET..Self::HOME_WORLD_ID_OFFSET + 2)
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
impl CharacterInfoBytes {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 0;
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
impl CharacterInfoBytes {
  #[doc = "source-name: Sex"]
  pub const SEX_OFFSET: usize = 10;
  #[doc = "source-name: Sex"]
  pub fn sex(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::SEX_OFFSET..Self::SEX_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Sex"]
  pub fn set_sex(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::SEX_OFFSET..Self::SEX_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentIdCacheEntry {
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: ContentId"]
  pub content_id: u64
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EntityCacheEntry {
  #[doc = "source-name: _name"]
  pub _name: [u8; 64],
  #[doc = "source-name: Sex"]
  pub sex: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: HomeWorldId"]
  pub home_world_id: u16,
  pub __tail: [u8; 2]
}
