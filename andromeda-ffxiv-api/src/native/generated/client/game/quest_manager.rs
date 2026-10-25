// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct QuestManager {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManager {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct QuestManagerBytes {
  pub __storage: [u8; 4242]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  pub const SOURCE_EXTENT: usize = 4242;
  pub const SOURCE_STRIDE: usize = 4242;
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
impl QuestManagerBytes {
  #[doc = "source-name: DailyQuestSeed"]
  pub const DAILY_QUEST_SEED_OFFSET: usize = 1752;
  #[doc = "source-name: DailyQuestSeed"]
  pub fn daily_quest_seed(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::DAILY_QUEST_SEED_OFFSET..Self::DAILY_QUEST_SEED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: DailyQuestSeed"]
  pub fn set_daily_quest_seed(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::DAILY_QUEST_SEED_OFFSET..Self::DAILY_QUEST_SEED_OFFSET + 1)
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
impl QuestManagerBytes {
  #[doc = "source-name: NumLeveAllowances"]
  pub const NUM_LEVE_ALLOWANCES_OFFSET: usize = 4008;
  #[doc = "source-name: NumLeveAllowances"]
  pub fn num_leve_allowances(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::NUM_LEVE_ALLOWANCES_OFFSET..Self::NUM_LEVE_ALLOWANCES_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: NumLeveAllowances"]
  pub fn set_num_leve_allowances(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::NUM_LEVE_ALLOWANCES_OFFSET..Self::NUM_LEVE_ALLOWANCES_OFFSET + 1)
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
impl QuestManagerBytes {
  #[doc = "source-name: SuccessfulGatheringChainCount"]
  pub const SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET: usize = 2362;
  #[doc = "source-name: SuccessfulGatheringChainCount"]
  pub fn successful_gathering_chain_count(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET..Self::SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: SuccessfulGatheringChainCount"]
  pub fn set_successful_gathering_chain_count(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET..Self::SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET + 1)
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
impl QuestManagerBytes {
  #[doc = "source-name: Unk0"]
  pub const UNK0_OFFSET: usize = 0;
  #[doc = "source-name: Unk0"]
  pub fn unk0(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK0_OFFSET..Self::UNK0_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk0"]
  pub fn set_unk0(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK0_OFFSET..Self::UNK0_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: Unk2"]
  pub const UNK2_OFFSET: usize = 2;
  #[doc = "source-name: Unk2"]
  pub fn unk2(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK2_OFFSET..Self::UNK2_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk2"]
  pub fn set_unk2(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK2_OFFSET..Self::UNK2_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: Unk4"]
  pub const UNK4_OFFSET: usize = 4;
  #[doc = "source-name: Unk4"]
  pub fn unk4(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK4_OFFSET..Self::UNK4_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk4"]
  pub fn set_unk4(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK4_OFFSET..Self::UNK4_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: Unk6"]
  pub const UNK6_OFFSET: usize = 6;
  #[doc = "source-name: Unk6"]
  pub fn unk6(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK6_OFFSET..Self::UNK6_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk6"]
  pub fn set_unk6(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK6_OFFSET..Self::UNK6_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: Unk8"]
  pub const UNK8_OFFSET: usize = 8;
  #[doc = "source-name: Unk8"]
  pub fn unk8(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK8_OFFSET..Self::UNK8_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk8"]
  pub fn set_unk8(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK8_OFFSET..Self::UNK8_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: UnkCB8"]
  pub const UNK_CB8_OFFSET: usize = 3256;
  #[doc = "source-name: UnkCB8"]
  pub fn unk_cb8(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::UNK_CB8_OFFSET..Self::UNK_CB8_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkCB8"]
  pub fn set_unk_cb8(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK_CB8_OFFSET..Self::UNK_CB8_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: UnkFA9"]
  pub const UNK_FA9_OFFSET: usize = 4009;
  #[doc = "source-name: UnkFA9"]
  pub fn unk_fa9(&self) -> Option<u16> {
    let bytes = self.__storage.get(Self::UNK_FA9_OFFSET..Self::UNK_FA9_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkFA9"]
  pub fn set_unk_fa9(&mut self, value: u16) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK_FA9_OFFSET..Self::UNK_FA9_OFFSET + 2) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: UnkFAB"]
  pub const UNK_FAB_OFFSET: usize = 4011;
  #[doc = "source-name: UnkFAB"]
  pub fn unk_fab(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::UNK_FAB_OFFSET..Self::UNK_FAB_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkFAB"]
  pub fn set_unk_fab(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK_FAB_OFFSET..Self::UNK_FAB_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: UnkJournalByte"]
  pub const UNK_JOURNAL_BYTE_OFFSET: usize = 1960;
  #[doc = "source-name: UnkJournalByte"]
  pub fn unk_journal_byte(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::UNK_JOURNAL_BYTE_OFFSET..Self::UNK_JOURNAL_BYTE_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkJournalByte"]
  pub fn set_unk_journal_byte(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNK_JOURNAL_BYTE_OFFSET..Self::UNK_JOURNAL_BYTE_OFFSET + 1)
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
impl QuestManagerBytes {
  #[doc = "source-name: UnkJournalWord"]
  pub const UNK_JOURNAL_WORD_OFFSET: usize = 1961;
  #[doc = "source-name: UnkJournalWord"]
  pub fn unk_journal_word(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::UNK_JOURNAL_WORD_OFFSET..Self::UNK_JOURNAL_WORD_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkJournalWord"]
  pub fn set_unk_journal_word(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNK_JOURNAL_WORD_OFFSET..Self::UNK_JOURNAL_WORD_OFFSET + 1)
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
impl QuestManagerBytes {
  #[doc = "source-name: UnkStatusId"]
  pub const UNK_STATUS_ID_OFFSET: usize = 3252;
  #[doc = "source-name: UnkStatusId"]
  pub fn unk_status_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::UNK_STATUS_ID_OFFSET..Self::UNK_STATUS_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkStatusId"]
  pub fn set_unk_status_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNK_STATUS_ID_OFFSET..Self::UNK_STATUS_ID_OFFSET + 4)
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
impl QuestManagerBytes {
  #[doc = "source-name: UnkWarpEventId"]
  pub const UNK_WARP_EVENT_ID_OFFSET: usize = 3248;
  #[doc = "source-name: UnkWarpEventId"]
  pub fn unk_warp_event_id(&self) -> Option<crate::native::client::game::event::EventId> {
    let bytes = self
      .__storage
      .get(Self::UNK_WARP_EVENT_ID_OFFSET..Self::UNK_WARP_EVENT_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: UnkWarpEventId"]
  pub fn set_unk_warp_event_id(&mut self, value: crate::native::client::game::event::EventId) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::UNK_WARP_EVENT_ID_OFFSET..Self::UNK_WARP_EVENT_ID_OFFSET + 4)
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
impl QuestManagerBytes {
  #[doc = "source-name: _beastReputation"]
  pub const _BEAST_REPUTATION_OFFSET: usize = 3304;
  #[doc = "source-name: _beastReputation"]
  pub fn _beast_reputation(
    &self
  ) -> Option<[crate::native::application::network::work_definitions::BeastReputationWork; 20]> {
    let bytes = self
      .__storage
      .get(Self::_BEAST_REPUTATION_OFFSET..Self::_BEAST_REPUTATION_OFFSET + 320)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _beastReputation"]
  pub fn set__beast_reputation(
    &mut self,
    value: [crate::native::application::network::work_definitions::BeastReputationWork; 20]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_BEAST_REPUTATION_OFFSET..Self::_BEAST_REPUTATION_OFFSET + 320)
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
impl QuestManagerBytes {
  #[doc = "source-name: _completedLegacyQuests"]
  pub const _COMPLETED_LEGACY_QUESTS_OFFSET: usize = 1756;
  #[doc = "source-name: _completedLegacyQuests"]
  pub fn _completed_legacy_quests(&self) -> Option<[u8; 40]> {
    let bytes = self
      .__storage
      .get(Self::_COMPLETED_LEGACY_QUESTS_OFFSET..Self::_COMPLETED_LEGACY_QUESTS_OFFSET + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _completedLegacyQuests"]
  pub fn set__completed_legacy_quests(&mut self, value: [u8; 40]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_COMPLETED_LEGACY_QUESTS_OFFSET..Self::_COMPLETED_LEGACY_QUESTS_OFFSET + 40)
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
impl QuestManagerBytes {
  #[doc = "source-name: _completedLeveQuests"]
  pub const _COMPLETED_LEVE_QUESTS_OFFSET: usize = 4016;
  #[doc = "source-name: _completedLeveQuests"]
  pub fn _completed_leve_quests(&self) -> Option<[u8; 226]> {
    let bytes = self
      .__storage
      .get(Self::_COMPLETED_LEVE_QUESTS_OFFSET..Self::_COMPLETED_LEVE_QUESTS_OFFSET + 226)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _completedLeveQuests"]
  pub fn set__completed_leve_quests(&mut self, value: [u8; 226]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_COMPLETED_LEVE_QUESTS_OFFSET..Self::_COMPLETED_LEVE_QUESTS_OFFSET + 226)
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
impl QuestManagerBytes {
  #[doc = "source-name: _completedQuests"]
  pub const _COMPLETED_QUESTS_OFFSET: usize = 736;
  #[doc = "source-name: _completedQuests"]
  pub fn _completed_quests(&self) -> Option<[u8; 751]> {
    let bytes = self
      .__storage
      .get(Self::_COMPLETED_QUESTS_OFFSET..Self::_COMPLETED_QUESTS_OFFSET + 751)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _completedQuests"]
  pub fn set__completed_quests(&mut self, value: [u8; 751]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_COMPLETED_QUESTS_OFFSET..Self::_COMPLETED_QUESTS_OFFSET + 751)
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
impl QuestManagerBytes {
  #[doc = "source-name: _completedRecipes"]
  pub const _COMPLETED_RECIPES_OFFSET: usize = 2444;
  #[doc = "source-name: _completedRecipes"]
  pub fn _completed_recipes(&self) -> Option<[u8; 801]> {
    let bytes = self
      .__storage
      .get(Self::_COMPLETED_RECIPES_OFFSET..Self::_COMPLETED_RECIPES_OFFSET + 801)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _completedRecipes"]
  pub fn set__completed_recipes(&mut self, value: [u8; 801]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_COMPLETED_RECIPES_OFFSET..Self::_COMPLETED_RECIPES_OFFSET + 801)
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
impl QuestManagerBytes {
  #[doc = "source-name: _dailyQuests"]
  pub const _DAILY_QUESTS_OFFSET: usize = 1560;
  #[doc = "source-name: _dailyQuests"]
  pub fn _daily_quests(&self) -> Option<[crate::native::application::network::work_definitions::DailyQuestWork; 12]> {
    let bytes = self
      .__storage
      .get(Self::_DAILY_QUESTS_OFFSET..Self::_DAILY_QUESTS_OFFSET + 192)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _dailyQuests"]
  pub fn set__daily_quests(
    &mut self,
    value: [crate::native::application::network::work_definitions::DailyQuestWork; 12]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_DAILY_QUESTS_OFFSET..Self::_DAILY_QUESTS_OFFSET + 192)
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
impl QuestManagerBytes {
  #[doc = "source-name: _gatheredGatheringItems"]
  pub const _GATHERED_GATHERING_ITEMS_OFFSET: usize = 2260;
  #[doc = "source-name: _gatheredGatheringItems"]
  pub fn _gathered_gathering_items(&self) -> Option<[u8; 102]> {
    let bytes = self
      .__storage
      .get(Self::_GATHERED_GATHERING_ITEMS_OFFSET..Self::_GATHERED_GATHERING_ITEMS_OFFSET + 102)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _gatheredGatheringItems"]
  pub fn set__gathered_gathering_items(&mut self, value: [u8; 102]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_GATHERED_GATHERING_ITEMS_OFFSET..Self::_GATHERED_GATHERING_ITEMS_OFFSET + 102)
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
impl QuestManagerBytes {
  #[doc = "source-name: _leveQuests"]
  pub const _LEVE_QUESTS_OFFSET: usize = 3624;
  #[doc = "source-name: _leveQuests"]
  pub fn _leve_quests(&self) -> Option<[crate::native::application::network::work_definitions::LeveWork; 16]> {
    let bytes = self
      .__storage
      .get(Self::_LEVE_QUESTS_OFFSET..Self::_LEVE_QUESTS_OFFSET + 384)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _leveQuests"]
  pub fn set__leve_quests(
    &mut self,
    value: [crate::native::application::network::work_definitions::LeveWork; 16]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_LEVE_QUESTS_OFFSET..Self::_LEVE_QUESTS_OFFSET + 384)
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
impl QuestManagerBytes {
  #[doc = "source-name: _normalQuests"]
  pub const _NORMAL_QUESTS_OFFSET: usize = 16;
  #[doc = "source-name: _normalQuests"]
  pub fn _normal_quests(&self) -> Option<[crate::native::application::network::work_definitions::QuestWork; 30]> {
    let bytes = self
      .__storage
      .get(Self::_NORMAL_QUESTS_OFFSET..Self::_NORMAL_QUESTS_OFFSET + 720)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _normalQuests"]
  pub fn set__normal_quests(
    &mut self,
    value: [crate::native::application::network::work_definitions::QuestWork; 30]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_NORMAL_QUESTS_OFFSET..Self::_NORMAL_QUESTS_OFFSET + 720)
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
impl QuestManagerBytes {
  #[doc = "source-name: _questRepeatFlags"]
  pub const _QUEST_REPEAT_FLAGS_OFFSET: usize = 1551;
  #[doc = "source-name: _questRepeatFlags"]
  pub fn _quest_repeat_flags(&self) -> Option<[u8; 2]> {
    let bytes = self
      .__storage
      .get(Self::_QUEST_REPEAT_FLAGS_OFFSET..Self::_QUEST_REPEAT_FLAGS_OFFSET + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _questRepeatFlags"]
  pub fn set__quest_repeat_flags(&mut self, value: [u8; 2]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_QUEST_REPEAT_FLAGS_OFFSET..Self::_QUEST_REPEAT_FLAGS_OFFSET + 2)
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
impl QuestManagerBytes {
  #[doc = "source-name: _seenCraftingNotebookDivisionLevelRanges"]
  pub const _SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET: usize = 2364;
  #[doc = "source-name: _seenCraftingNotebookDivisionLevelRanges"]
  pub fn _seen_crafting_notebook_division_level_ranges(&self) -> Option<[u8; 72]> {
    let bytes = self.__storage.get(
      Self::_SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET..
        Self::_SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET + 72
    )?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _seenCraftingNotebookDivisionLevelRanges"]
  pub fn set__seen_crafting_notebook_division_level_ranges(&mut self, value: [u8; 72]) -> bool {
    let Some(bytes) = self.__storage.get_mut(
      Self::_SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET..
        Self::_SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET + 72
    ) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: _seenGatheringNotebookDivisionLevelRanges"]
  pub const _SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET: usize = 2220;
  #[doc = "source-name: _seenGatheringNotebookDivisionLevelRanges"]
  pub fn _seen_gathering_notebook_division_level_ranges(&self) -> Option<[u8; 40]> {
    let bytes = self.__storage.get(
      Self::_SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET..
        Self::_SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET + 40
    )?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _seenGatheringNotebookDivisionLevelRanges"]
  pub fn set__seen_gathering_notebook_division_level_ranges(&mut self, value: [u8; 40]) -> bool {
    let Some(bytes) = self.__storage.get_mut(
      Self::_SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET..
        Self::_SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET + 40
    ) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestManagerBytes {
  #[doc = "source-name: _trackedQuests"]
  pub const _TRACKED_QUESTS_OFFSET: usize = 1800;
  #[doc = "source-name: _trackedQuests"]
  pub fn _tracked_quests(&self) -> Option<[crate::native::application::network::work_definitions::TrackingWork; 10]> {
    let bytes = self
      .__storage
      .get(Self::_TRACKED_QUESTS_OFFSET..Self::_TRACKED_QUESTS_OFFSET + 160)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _trackedQuests"]
  pub fn set__tracked_quests(
    &mut self,
    value: [crate::native::application::network::work_definitions::TrackingWork; 10]
  ) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_TRACKED_QUESTS_OFFSET..Self::_TRACKED_QUESTS_OFFSET + 160)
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
impl QuestManagerBytes {
  #[doc = "source-name: _unkArray2"]
  pub const _UNK_ARRAY2_OFFSET: usize = 1964;
  #[doc = "source-name: _unkArray2"]
  pub fn _unk_array2(&self) -> Option<[u8; 158]> {
    let bytes = self
      .__storage
      .get(Self::_UNK_ARRAY2_OFFSET..Self::_UNK_ARRAY2_OFFSET + 158)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _unkArray2"]
  pub fn set__unk_array2(&mut self, value: [u8; 158]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_UNK_ARRAY2_OFFSET..Self::_UNK_ARRAY2_OFFSET + 158)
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
impl QuestManagerBytes {
  #[doc = "source-name: _unkArray3"]
  pub const _UNK_ARRAY3_OFFSET: usize = 2124;
  #[doc = "source-name: _unkArray3"]
  pub fn _unk_array3(&self) -> Option<[u8; 94]> {
    let bytes = self
      .__storage
      .get(Self::_UNK_ARRAY3_OFFSET..Self::_UNK_ARRAY3_OFFSET + 94)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _unkArray3"]
  pub fn set__unk_array3(&mut self, value: [u8; 94]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_UNK_ARRAY3_OFFSET..Self::_UNK_ARRAY3_OFFSET + 94)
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
impl QuestManagerBytes {
  #[doc = "source-name: _unlockedMapMarkers"]
  pub const _UNLOCKED_MAP_MARKERS_OFFSET: usize = 1487;
  #[doc = "source-name: _unlockedMapMarkers"]
  pub fn _unlocked_map_markers(&self) -> Option<[u8; 64]> {
    let bytes = self
      .__storage
      .get(Self::_UNLOCKED_MAP_MARKERS_OFFSET..Self::_UNLOCKED_MAP_MARKERS_OFFSET + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: _unlockedMapMarkers"]
  pub fn set__unlocked_map_markers(&mut self, value: [u8; 64]) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::_UNLOCKED_MAP_MARKERS_OFFSET..Self::_UNLOCKED_MAP_MARKERS_OFFSET + 64)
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
impl crate::native::client::game::QuestManager {
  /// source-name: GetBeastTribeAllowance
  /// Generated native callable for GetBeastTribeAllowance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_beast_tribe_allowance_38a1da9582<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_38a1da9582c6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: GetNextLeveAllowancesTimestamp
  /// Generated native callable for GetNextLeveAllowancesTimestamp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_next_leve_allowances_timestamp_555058c725<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_555058c72522>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: GetQuestSequence
  /// Generated native callable for GetQuestSequence.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_quest_sequence_34a68adcc5<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    quest_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_34a68adcc577>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(quest_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_3c0235a001<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_3c0235a001ef>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsGatheringItemGathered
  /// Generated native callable for IsGatheringItemGathered.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_gathering_item_gathered_0a4b39cfa3<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    gathering_item_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a4b39cfa3d8>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(gathering_item_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsLevequestComplete
  /// Generated native callable for IsLevequestComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_levequest_complete_bb8e3a9bd0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    levequest_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bb8e3a9bd0ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, levequest_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsQuestAccepted
  /// Generated native callable for IsQuestAccepted.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_quest_accepted_2c2bd44be8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    quest_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2c2bd44be899>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, quest_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsQuestComplete
  /// Generated native callable for IsQuestComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_quest_complete_2ff3c1e7ab<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    quest_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2ff3c1e7ab43>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(quest_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsQuestRepeatFlagSet
  /// Generated native callable for IsQuestRepeatFlagSet.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_quest_repeat_flag_set_7bc1e4d781<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    quest_repeat_flag: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7bc1e4d781e6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, quest_repeat_flag) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::QuestManager {
  /// source-name: IsRecipeComplete
  /// Generated native callable for IsRecipeComplete.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_recipe_complete_05d9025f79<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recipe_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_05d9025f7968>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(recipe_id) });
    }
  }
}