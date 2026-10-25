// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct CharaCardPacket {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacket {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CharaCardPacketBytes {
  pub __storage: [u8; 490]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacketBytes {
  pub const SOURCE_EXTENT: usize = 490;
  pub const SOURCE_STRIDE: usize = 490;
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
impl CharaCardPacketBytes {
  #[doc = "source-name: AccountId"]
  pub const ACCOUNT_ID_OFFSET: usize = 8;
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
impl CharaCardPacketBytes {
  #[doc = "source-name: CharaCardData"]
  pub const CHARA_CARD_DATA_OFFSET: usize = 40;
  #[doc = "source-name: CharaCardData"]
  pub fn chara_card_data(&self) -> Option<crate::native::client::game::ui::CharaCardData> {
    let bytes = self
      .__storage
      .get(Self::CHARA_CARD_DATA_OFFSET..Self::CHARA_CARD_DATA_OFFSET + 188)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: CharaCardData"]
  pub fn set_chara_card_data(&mut self, value: crate::native::client::game::ui::CharaCardData) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CHARA_CARD_DATA_OFFSET..Self::CHARA_CARD_DATA_OFFSET + 188)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: ClassJobId"]
  pub const CLASS_JOB_ID_OFFSET: usize = 36;
  #[doc = "source-name: ClassJobId"]
  pub fn class_job_id(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::CLASS_JOB_ID_OFFSET..Self::CLASS_JOB_ID_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ClassJobId"]
  pub fn set_class_job_id(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::CLASS_JOB_ID_OFFSET..Self::CLASS_JOB_ID_OFFSET + 1)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 16;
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
impl CharaCardPacketBytes {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 24;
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
impl CharaCardPacketBytes {
  #[doc = "source-name: FreeCompanyCrestData"]
  pub const FREE_COMPANY_CREST_DATA_OFFSET: usize = 0;
  #[doc = "source-name: FreeCompanyCrestData"]
  pub fn free_company_crest_data(&self) -> Option<crate::native::client::ui::agent::CrestData> {
    let bytes = self
      .__storage
      .get(Self::FREE_COMPANY_CREST_DATA_OFFSET..Self::FREE_COMPANY_CREST_DATA_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: FreeCompanyCrestData"]
  pub fn set_free_company_crest_data(&mut self, value: crate::native::client::ui::agent::CrestData) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::FREE_COMPANY_CREST_DATA_OFFSET..Self::FREE_COMPANY_CREST_DATA_OFFSET + 8)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: GcRank"]
  pub const GC_RANK_OFFSET: usize = 39;
  #[doc = "source-name: GcRank"]
  pub fn gc_rank(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::GC_RANK_OFFSET..Self::GC_RANK_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GcRank"]
  pub fn set_gc_rank(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::GC_RANK_OFFSET..Self::GC_RANK_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacketBytes {
  #[doc = "source-name: GrandCompany"]
  pub const GRAND_COMPANY_OFFSET: usize = 38;
  #[doc = "source-name: GrandCompany"]
  pub fn grand_company(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::GRAND_COMPANY_OFFSET..Self::GRAND_COMPANY_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: GrandCompany"]
  pub fn set_grand_company(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::GRAND_COMPANY_OFFSET..Self::GRAND_COMPANY_OFFSET + 1)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 34;
  #[doc = "source-name: Level"]
  pub fn level(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::LEVEL_OFFSET..Self::LEVEL_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Level"]
  pub fn set_level(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::LEVEL_OFFSET..Self::LEVEL_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacketBytes {
  #[doc = "source-name: Sex"]
  pub const SEX_OFFSET: usize = 37;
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
impl CharaCardPacketBytes {
  #[doc = "source-name: SomeState"]
  pub const SOME_STATE_OFFSET: usize = 28;
  #[doc = "source-name: SomeState"]
  pub fn some_state(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::SOME_STATE_OFFSET..Self::SOME_STATE_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SomeState"]
  pub fn set_some_state(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SOME_STATE_OFFSET..Self::SOME_STATE_OFFSET + 4)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: Timestamp"]
  pub const TIMESTAMP_OFFSET: usize = 228;
  #[doc = "source-name: Timestamp"]
  pub fn timestamp(&self) -> Option<i32> {
    let bytes = self.__storage.get(Self::TIMESTAMP_OFFSET..Self::TIMESTAMP_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Timestamp"]
  pub fn set_timestamp(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TIMESTAMP_OFFSET..Self::TIMESTAMP_OFFSET + 4)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: WorldId"]
  pub const WORLD_ID_OFFSET: usize = 32;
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
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacketBytes {
  #[doc = "source-name: _freeCompany"]
  pub const _FREE_COMPANY_OFFSET: usize = 457;
  #[doc = "source-name: _freeCompany"]
  pub fn _free_company(&self) -> Option<[u8; 22]> {
    let bytes = self
      .__storage
      .get(Self::_FREE_COMPANY_OFFSET..Self::_FREE_COMPANY_OFFSET + 22)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _freeCompany"]
  pub fn set__free_company(&mut self, value: [u8; 22]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_FREE_COMPANY_OFFSET..Self::_FREE_COMPANY_OFFSET + 22)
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
impl CharaCardPacketBytes {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 425;
  #[doc = "source-name: _name"]
  pub fn _name(&self) -> Option<[u8; 32]> {
    let bytes = self.__storage.get(Self::_NAME_OFFSET..Self::_NAME_OFFSET + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _name"]
  pub fn set__name(&mut self, value: [u8; 32]) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::_NAME_OFFSET..Self::_NAME_OFFSET + 32) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaCardPacketBytes {
  #[doc = "source-name: _searchComment"]
  pub const _SEARCH_COMMENT_OFFSET: usize = 232;
  #[doc = "source-name: _searchComment"]
  pub fn _search_comment(&self) -> Option<[u8; 193]> {
    let bytes = self
      .__storage
      .get(Self::_SEARCH_COMMENT_OFFSET..Self::_SEARCH_COMMENT_OFFSET + 193)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _searchComment"]
  pub fn set__search_comment(&mut self, value: [u8; 193]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_SEARCH_COMMENT_OFFSET..Self::_SEARCH_COMMENT_OFFSET + 193)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
