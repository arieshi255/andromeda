// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AchievementsPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementsPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AchievementsPacketBytes {
  pub __storage: [u8; 546]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementsPacketBytes {
  pub const SOURCE_EXTENT: usize = 546;
  pub const SOURCE_STRIDE: usize = 546;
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
impl AchievementsPacketBytes {
  #[doc = "source-name: Unk218"]
  pub const UNK218_OFFSET: usize = 536;
  #[doc = "source-name: Unk218"]
  pub fn unk218(&self) -> Option<u64> {
    let bytes = self.__storage.get(Self::UNK218_OFFSET..Self::UNK218_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk218"]
  pub fn set_unk218(&mut self, value: u64) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK218_OFFSET..Self::UNK218_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementsPacketBytes {
  #[doc = "source-name: Unk220"]
  pub const UNK220_OFFSET: usize = 544;
  #[doc = "source-name: Unk220"]
  pub fn unk220(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK220_OFFSET..Self::UNK220_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk220"]
  pub fn set_unk220(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK220_OFFSET..Self::UNK220_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementsPacketBytes {
  #[doc = "source-name: _completedAchievements"]
  pub const _COMPLETED_ACHIEVEMENTS_OFFSET: usize = 0;
  #[doc = "source-name: _completedAchievements"]
  pub fn _completed_achievements(&self) -> Option<[u8; 510]> {
    let bytes = self
      .__storage
      .get(Self::_COMPLETED_ACHIEVEMENTS_OFFSET..Self::_COMPLETED_ACHIEVEMENTS_OFFSET + 510)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _completedAchievements"]
  pub fn set__completed_achievements(&mut self, value: [u8; 510]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_COMPLETED_ACHIEVEMENTS_OFFSET..Self::_COMPLETED_ACHIEVEMENTS_OFFSET + 510)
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
impl AchievementsPacketBytes {
  #[doc = "source-name: _history"]
  pub const _HISTORY_OFFSET: usize = 510;
  #[doc = "source-name: _history"]
  pub fn _history(&self) -> Option<[u16; 5]> {
    let bytes = self.__storage.get(Self::_HISTORY_OFFSET..Self::_HISTORY_OFFSET + 10)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _history"]
  pub fn set__history(&mut self, value: [u16; 5]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_HISTORY_OFFSET..Self::_HISTORY_OFFSET + 10)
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
impl AchievementsPacketBytes {
  #[doc = "source-name: _unk208"]
  pub const _UNK208_OFFSET: usize = 520;
  #[doc = "source-name: _unk208"]
  pub fn _unk208(&self) -> Option<[u8; 16]> {
    let bytes = self.__storage.get(Self::_UNK208_OFFSET..Self::_UNK208_OFFSET + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _unk208"]
  pub fn set__unk208(&mut self, value: [u8; 16]) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::_UNK208_OFFSET..Self::_UNK208_OFFSET + 16) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
